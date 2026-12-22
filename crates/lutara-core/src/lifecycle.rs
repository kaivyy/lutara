//! Backend-neutral resource lifecycle management (`EXP-1`), staged adaptive cache
//! shrinking (`EXP-2`), five-domain memory accounting (`P5-A`), and compile-time
//! structure-size locks (`ADR-004` Strategy B).
//!
//! All state machines in this module are pure, deterministic, zero-allocation,
//! and `#![forbid(unsafe_code)]`.

use std::time::{Duration, Instant};

/// Independent five-domain memory snapshot (`P5-A` / `ADR-004`).
///
/// Each field represents a distinct OS, framework, allocator, or driver accounting
/// domain. Consumers must report domains independently and never sum or conflate
/// process working set, framework logical bytes, suballocator reservations, and
/// kernel GPU residency.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemoryDomainSnapshot {
    /// OS process private working set (Windows) or proportional set size (Linux PSS), if sampled.
    pub process_private_bytes: Option<u64>,
    /// OS process resident set size (`VmRSS` on Linux, `WorkingSet` on Windows), if sampled.
    pub process_rss_bytes: Option<u64>,
    /// Framework-owned logical backing bytes (scene buffers, CPU scratch, caches).
    pub framework_logical_bytes: u64,
    /// GPU suballocator live allocated bytes (`AllocatorReport::total_allocated_bytes`), if available.
    pub gpu_allocator_allocated_bytes: Option<u64>,
    /// GPU suballocator reserved backing blocks (`AllocatorReport::total_reserved_bytes`), if available.
    pub gpu_allocator_reserved_bytes: Option<u64>,
    /// Driver/kernel reported GPU residency (Linux DRM `drm-resident-*`, Windows WDDM `SharedUsage`), if sampled.
    pub driver_residency_bytes: Option<u64>,
}

impl MemoryDomainSnapshot {
    /// Construct a snapshot containing only framework-owned logical bytes.
    pub const fn logical_only(framework_logical_bytes: u64) -> Self {
        Self {
            process_private_bytes: None,
            process_rss_bytes: None,
            framework_logical_bytes,
            gpu_allocator_allocated_bytes: None,
            gpu_allocator_reserved_bytes: None,
            driver_residency_bytes: None,
        }
    }
}

/// Three-tier resource reclamation level (`EXP-1`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum RestTier {
    /// Active interactive session; keep warm caches and pipelines.
    #[default]
    Active,
    /// Periodic trim during sustained drawing (`TrimUnused`): release oversized/unused pools.
    TrimUnused,
    /// User idle (`GiveBackUnused`): reclaim optional effect pipelines and staging capacity.
    GiveBackUnused,
    /// Window hidden, occluded, or minimized (`GiveBackAll`): release transient GPU/CPU surfaces.
    GiveBackAll,
}

/// Distinguishes real user/content activity from ambient animation (`EXP-1`).
///
/// Ambient animations (blinking carets, passive spinners, pulsing status dots)
/// must not prevent user-idle reclamation of unused heavy effect resources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityKind {
    /// Pointer, keyboard, scroll, focus, or accessibility user interaction.
    UserInput,
    /// Application content/layout mutation triggered outside ambient animation.
    ContentChange,
    /// Passive repeating animation (caret blink, spinner tick, ambient pulse).
    Ambient,
}

/// Configuration for three-tier resource lifecycle management and optional GPU release on minimize.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LifecyclePolicy {
    /// Cadence for [`RestTier::TrimUnused`] while continuously active (default `30 s`).
    pub active_trim_interval: Duration,
    /// User-idle delay before [`RestTier::GiveBackUnused`] (default `10 s`).
    pub idle_reclaim_delay: Duration,
    /// Optional delay after minimize/occlusion before releasing the GPU device/surface completely.
    ///
    /// Defaults to `None` (preserves warm GPU device while suspending transient pools).
    /// Set to `Some(Duration::from_secs(5))` or `Some(Duration::ZERO)` to allow the presenter
    /// to drop the GPU device/swapchain when minimized and recreate cleanly on restore.
    pub release_gpu_when_minimized: Option<Duration>,
}

impl Default for LifecyclePolicy {
    fn default() -> Self {
        Self {
            active_trim_interval: Duration::from_secs(30),
            idle_reclaim_delay: Duration::from_secs(10),
            release_gpu_when_minimized: None,
        }
    }
}

impl LifecyclePolicy {
    /// Opt into releasing the GPU device and swapchain after a window stays minimized
    /// or occluded for at least `after`.
    pub const fn with_release_gpu_when_minimized(mut self, after: Duration) -> Self {
        self.release_gpu_when_minimized = Some(after);
        self
    }

    /// Customize the user-idle delay before [`RestTier::GiveBackUnused`].
    pub const fn with_idle_reclaim_delay(mut self, delay: Duration) -> Self {
        self.idle_reclaim_delay = delay;
        self
    }

    /// Customize the periodic trim interval during sustained activity.
    pub const fn with_active_trim_interval(mut self, interval: Duration) -> Self {
        self.active_trim_interval = interval;
        self
    }
}

/// Action returned by [`ResourceLifecycle::poll`] for host/renderer execution.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LifecycleAction {
    /// New reclamation tier to apply to caches/renderers, if a transition occurred.
    pub trim_tier: Option<RestTier>,
    /// Whether the host should drop the GPU presenter/device now (only when opted in).
    pub release_gpu: bool,
    /// Monotonic lifecycle generation fencing restore operations against stale callbacks.
    pub generation: u64,
}

/// Deterministic, generation-fenced resource lifecycle controller (`EXP-1`).
///
/// Tracks user vs ambient activity, minimize/restore state, reclamation tiers, and
/// optional GPU device teardown without spawning background threads or polling timers.
#[derive(Clone, Copy, Debug)]
pub struct ResourceLifecycle {
    policy: LifecyclePolicy,
    tier: RestTier,
    generation: u64,
    last_user_activity: Instant,
    last_active_trim: Instant,
    minimized_since: Option<Instant>,
    gpu_released: bool,
    idle_reclaimed: bool,
}

impl ResourceLifecycle {
    pub fn new(policy: LifecyclePolicy, now: Instant) -> Self {
        Self {
            policy,
            tier: RestTier::Active,
            generation: 1,
            last_user_activity: now,
            last_active_trim: now,
            minimized_since: None,
            gpu_released: false,
            idle_reclaimed: false,
        }
    }

    pub const fn policy(&self) -> LifecyclePolicy {
        self.policy
    }

    pub const fn tier(&self) -> RestTier {
        self.tier
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub const fn is_minimized(&self) -> bool {
        self.minimized_since.is_some()
    }

    pub const fn is_gpu_released(&self) -> bool {
        self.gpu_released
    }

    /// Record activity without allowing [`ActivityKind::Ambient`] to postpone user-idle reclaim.
    pub fn record_activity(&mut self, kind: ActivityKind, now: Instant) {
        match kind {
            ActivityKind::UserInput | ActivityKind::ContentChange => {
                self.last_user_activity = now;
                self.idle_reclaimed = false;
                if self.minimized_since.is_none() {
                    self.tier = RestTier::Active;
                }
            }
            ActivityKind::Ambient => {
                // Deliberately preserve `last_user_activity` so blinking carets or passive
                // spinners never keep heavy unused FX caches pinned indefinitely.
            }
        }
    }

    /// Notify that the window became minimized, zero-sized, or occluded.
    pub fn on_minimized(&mut self, now: Instant) -> LifecycleAction {
        if self.minimized_since.is_none() {
            self.minimized_since = Some(now);
            self.tier = RestTier::GiveBackAll;
            let immediate_release = self
                .policy
                .release_gpu_when_minimized
                .is_some_and(|delay| delay.is_zero());
            if immediate_release && !self.gpu_released {
                self.gpu_released = true;
                self.generation = self.generation.saturating_add(1);
                return LifecycleAction {
                    trim_tier: Some(RestTier::GiveBackAll),
                    release_gpu: true,
                    generation: self.generation,
                };
            }
            return LifecycleAction {
                trim_tier: Some(RestTier::GiveBackAll),
                release_gpu: false,
                generation: self.generation,
            };
        }
        LifecycleAction {
            trim_tier: None,
            release_gpu: false,
            generation: self.generation,
        }
    }

    /// Notify that the window returned to a visible, drawable size.
    ///
    /// Returns `true` when the GPU presenter was released while minimized and must be
    /// recreated under the new monotonic [`Self::generation`].
    pub fn on_restored(&mut self, now: Instant) -> bool {
        let needs_recreate = self.gpu_released;
        if self.minimized_since.take().is_some() || needs_recreate {
            self.generation = self.generation.saturating_add(1);
        }
        self.gpu_released = false;
        self.tier = RestTier::Active;
        self.last_user_activity = now;
        self.last_active_trim = now;
        self.idle_reclaimed = false;
        needs_recreate
    }

    /// Evaluate pending lifecycle transitions at `now`.
    pub fn poll(&mut self, now: Instant) -> LifecycleAction {
        if let Some(since) = self.minimized_since {
            if !self.gpu_released
                && let Some(delay) = self.policy.release_gpu_when_minimized
                && now.saturating_duration_since(since) >= delay
            {
                self.gpu_released = true;
                self.tier = RestTier::GiveBackAll;
                self.generation = self.generation.saturating_add(1);
                return LifecycleAction {
                    trim_tier: Some(RestTier::GiveBackAll),
                    release_gpu: true,
                    generation: self.generation,
                };
            }
            return LifecycleAction {
                trim_tier: None,
                release_gpu: false,
                generation: self.generation,
            };
        }

        if !self.idle_reclaimed
            && now.saturating_duration_since(self.last_user_activity)
                >= self.policy.idle_reclaim_delay
        {
            self.idle_reclaimed = true;
            self.tier = RestTier::GiveBackUnused;
            self.last_active_trim = now;
            return LifecycleAction {
                trim_tier: Some(RestTier::GiveBackUnused),
                release_gpu: false,
                generation: self.generation,
            };
        }

        if !self.idle_reclaimed
            && now.saturating_duration_since(self.last_active_trim)
                >= self.policy.active_trim_interval
        {
            self.last_active_trim = now;
            self.tier = RestTier::TrimUnused;
            return LifecycleAction {
                trim_tier: Some(RestTier::TrimUnused),
                release_gpu: false,
                generation: self.generation,
            };
        }

        LifecycleAction {
            trim_tier: None,
            release_gpu: false,
            generation: self.generation,
        }
    }

    /// Optional next wait deadline for the host event loop.
    ///
    /// Returns `None` once the current state is settled (preserving `0/0/0` quiet idle wakeups!).
    pub fn next_deadline(&self, now: Instant) -> Option<Duration> {
        if let Some(since) = self.minimized_since {
            if self.gpu_released {
                return None;
            }
            let delay = self.policy.release_gpu_when_minimized?;
            let elapsed = now.saturating_duration_since(since);
            return Some(delay.saturating_sub(elapsed));
        }
        if self.idle_reclaimed {
            return None;
        }
        let until_idle = self
            .policy
            .idle_reclaim_delay
            .saturating_sub(now.saturating_duration_since(self.last_user_activity));
        let until_trim = self
            .policy
            .active_trim_interval
            .saturating_sub(now.saturating_duration_since(self.last_active_trim));
        Some(until_idle.min(until_trim))
    }
}

/// Decision emitted by [`StagedShrink`] (`EXP-2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShrinkAction {
    /// Keep current allocation unchanged (zero reallocation).
    Keep,
    /// Grow allocation to cover `need`.
    Grow,
    /// Reallocate down to `need`.
    Shrink,
}

/// Two-stage adaptive hysteresis state machine for scratch buffers and effect pools (`EXP-2`).
///
/// - Immediately grows when `capacity < need`.
/// - Immediately shrinks when `capacity > need * 4` (preserves 4x peak cap).
/// - When `2 * need < capacity <= 4 * need`, requires `sparse_streak` consecutive small frames
///   (default `8`) before shrinking, preventing oscillation/thrashing on alternating workloads
///   while reclaiming memory once a workload settles at a smaller size.
/// - On `need == 0` or [`Self::on_idle_rest`], shrinks immediately whenever `capacity > need * 2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StagedShrink {
    sparse_streak: u8,
    consecutive_small: u8,
}

impl Default for StagedShrink {
    fn default() -> Self {
        Self::new(8)
    }
}

impl StagedShrink {
    pub const fn new(sparse_streak: u8) -> Self {
        Self {
            sparse_streak: if sparse_streak == 0 { 1 } else { sparse_streak },
            consecutive_small: 0,
        }
    }

    pub const fn reset(&mut self) {
        self.consecutive_small = 0;
    }

    pub const fn evaluate(&mut self, capacity: usize, need: usize) -> ShrinkAction {
        if need == 0 {
            self.consecutive_small = 0;
            return if capacity > 0 {
                ShrinkAction::Shrink
            } else {
                ShrinkAction::Keep
            };
        }
        if capacity < need {
            self.consecutive_small = 0;
            return ShrinkAction::Grow;
        }
        if capacity > need.saturating_mul(4) {
            self.consecutive_small = 0;
            return ShrinkAction::Shrink;
        }
        if capacity > need.saturating_mul(2) {
            self.consecutive_small = self.consecutive_small.saturating_add(1);
            if self.consecutive_small >= self.sparse_streak {
                self.consecutive_small = 0;
                return ShrinkAction::Shrink;
            }
            return ShrinkAction::Keep;
        }
        self.consecutive_small = 0;
        ShrinkAction::Keep
    }

    /// Idle-rest evaluation: reclaims buffers exceeding `2x` current usage without waiting
    /// for additional active frames.
    pub const fn on_idle_rest(&mut self, capacity: usize, need: usize) -> ShrinkAction {
        self.consecutive_small = 0;
        if capacity > need.saturating_mul(2) {
            ShrinkAction::Shrink
        } else {
            ShrinkAction::Keep
        }
    }
}

// Compile-time structure-size regression guards (`ADR-004` / `EXP-5`).
const _: () = {
    use std::mem::size_of;
    assert!(size_of::<crate::Rect>() == 16);
    assert!(size_of::<crate::Color>() == 4);
    assert!(size_of::<crate::EffectDiagnostic>() == 12);
    assert!(size_of::<crate::LiquidGlass>() <= 24);
    assert!(size_of::<crate::FlutedGlass>() <= 24);
    assert!(size_of::<crate::SurfaceStyle>() <= 64);
    assert!(size_of::<crate::ButtonStyle>() <= 96);
    assert!(size_of::<crate::CardStyle>() <= 64);
    assert!(size_of::<crate::Palette>() <= 96);
    assert!(size_of::<crate::Theme>() <= 128);
    assert!(size_of::<crate::scene::Effect>() <= 32);
    assert!(size_of::<crate::scene::Paint>() <= 64);
    assert!(size_of::<StagedShrink>() <= 4);
    assert!(size_of::<MemoryDomainSnapshot>() <= 96);
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staged_shrink_eliminates_alternating_thrash_and_reclaims_settled_small() {
        // Canonical EXP-2 workload: 80 alternating 480px (115,200 B) / 180px (44,160 B),
        // followed by 16 settled 180px frames and 4 no-effect frames.
        const LARGE: usize = 115_200;
        const SMALL: usize = 44_160;
        let mut fsm = StagedShrink::default();
        let mut cap = 0usize;
        let mut changes = 0usize;

        for frame in 0..80 {
            let need = if frame % 2 == 0 { LARGE } else { SMALL };
            match fsm.evaluate(cap, need) {
                ShrinkAction::Grow | ShrinkAction::Shrink => {
                    cap = need;
                    changes += 1;
                }
                ShrinkAction::Keep => {}
            }
        }
        assert_eq!(changes, 1, "alternating frames must not thrash");
        assert_eq!(cap, LARGE);

        for _ in 0..16 {
            match fsm.evaluate(cap, SMALL) {
                ShrinkAction::Grow | ShrinkAction::Shrink => {
                    cap = SMALL;
                    changes += 1;
                }
                ShrinkAction::Keep => {}
            }
        }
        assert_eq!(cap, SMALL, "settled small workload must reclaim memory");
        assert_eq!(changes, 2);

        for _ in 0..4 {
            match fsm.evaluate(cap, 0) {
                ShrinkAction::Grow | ShrinkAction::Shrink => {
                    cap = 0;
                    changes += 1;
                }
                ShrinkAction::Keep => {}
            }
        }
        assert_eq!(cap, 0);
        assert_eq!(changes, 3);
        assert!(changes <= 4, "must meet <= 4 allocation-change target");
    }

    #[test]
    fn lifecycle_distinguishes_ambient_animation_from_user_activity() {
        let t0 = Instant::now();
        let policy = LifecyclePolicy::default()
            .with_idle_reclaim_delay(Duration::from_secs(10))
            .with_release_gpu_when_minimized(Duration::from_secs(2));
        let mut lc = ResourceLifecycle::new(policy, t0);
        assert_eq!(lc.tier(), RestTier::Active);
        assert_eq!(lc.generation(), 1);

        // Ambient spinner ticks at 5 s and 9 s do NOT postpone user-idle reclaim.
        lc.record_activity(ActivityKind::Ambient, t0 + Duration::from_secs(5));
        lc.record_activity(ActivityKind::Ambient, t0 + Duration::from_secs(9));
        let act = lc.poll(t0 + Duration::from_secs(10));
        assert_eq!(act.trim_tier, Some(RestTier::GiveBackUnused));
        assert!(!act.release_gpu);
        // Once settled in idle reclaim, next_deadline is None (0 wakeups!).
        assert_eq!(lc.next_deadline(t0 + Duration::from_secs(11)), None);

        // Minimize -> GiveBackAll immediately; GPU released after 2 s grace.
        let min_act = lc.on_minimized(t0 + Duration::from_secs(12));
        assert_eq!(min_act.trim_tier, Some(RestTier::GiveBackAll));
        assert!(!min_act.release_gpu);
        let rel_act = lc.poll(t0 + Duration::from_secs(14));
        assert!(rel_act.release_gpu);
        assert!(lc.is_gpu_released());
        assert_eq!(lc.next_deadline(t0 + Duration::from_secs(15)), None);

        // Restore -> signals recreate and increments generation fence.
        let g_before = lc.generation();
        assert!(lc.on_restored(t0 + Duration::from_secs(16)));
        assert!(!lc.is_gpu_released());
        assert!(lc.generation() > g_before);
        assert_eq!(lc.tier(), RestTier::Active);
    }

    #[test]
    fn lifecycle_20_minimize_restore_cycles_advance_generation_cleanly() {
        let base = Instant::now();
        let policy = LifecyclePolicy::default().with_release_gpu_when_minimized(Duration::ZERO);
        let mut lc = ResourceLifecycle::new(policy, base);
        let mut last_gen = lc.generation();
        for i in 0..20u64 {
            let t_min = base + Duration::from_secs(i * 4 + 1);
            let act = lc.on_minimized(t_min);
            assert!(act.release_gpu);
            assert!(act.generation > last_gen);
            last_gen = act.generation;

            let t_res = base + Duration::from_secs(i * 4 + 2);
            assert!(lc.on_restored(t_res));
            assert!(lc.generation() > last_gen);
            last_gen = lc.generation();
        }
    }
}
