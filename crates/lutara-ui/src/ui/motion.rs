//! Controlled elapsed time. No clock, timers or background work in the UI core.
use super::{
    ElementId, Label, Spring, TextStyle, Ui,
    components::{Appearance, ButtonAppearance},
    layout::{Layout, Node},
    visual::Visual,
};
use crate::core::ButtonStyleExt;
use crate::core::RectExt;
#[cfg(feature = "text")]
use crate::core::{scene_motion, scene_paint_mut};
use crate::{Color, EffectDiagnostic, SpinnerVariant, core::Interaction};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(feature = "text"),
    allow(
        dead_code,
        reason = "spinner paint style is consumed under text feature"
    )
)]
pub(super) struct SpinnerSpec {
    pub(super) active: bool,
    pub(super) variant: SpinnerVariant,
    pub(super) size: u16,
    pub(super) stroke_q: u8,
    pub(super) color: Option<Color>,
    pub(super) track_color: Option<Color>,
    pub(super) secondary_color: Option<Color>,
}

impl Default for SpinnerSpec {
    fn default() -> Self {
        Self {
            active: true,
            variant: SpinnerVariant::Ring,
            size: 18,
            stroke_q: 0,
            color: None,
            track_color: None,
            secondary_color: None,
        }
    }
}

/// Animated activity indicator with anti-aliased SDF [`SpinnerVariant`] styles (`Ring` default,
/// `Dots`, `Bars`, `Orbit`, `DualRing`) and full geometry/color customization.
pub struct Spinner {
    pub(super) label: Label,
    pub(super) spec: SpinnerSpec,
}

impl Spinner {
    pub fn new(key: &'static str, label: impl Into<String>) -> Self {
        Self {
            label: Label::themed(key, label),
            spec: SpinnerSpec::default(),
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.spec.active = active;
        self
    }

    pub fn variant(mut self, variant: SpinnerVariant) -> Self {
        self.spec.variant = variant;
        self
    }

    /// Spinner icon box size in logical pixels (`10..=64`, default `18`).
    pub fn size(mut self, pixels: u16) -> Self {
        self.spec.size = pixels.clamp(10, 64);
        self
    }

    /// Stroke thickness override in logical pixels (`1.0..=8.0`).
    pub fn stroke_width(mut self, pixels: f32) -> Self {
        if pixels.is_finite() {
            self.spec.stroke_q = (pixels.clamp(1.0, 8.0) * 10.0).round() as u8;
        }
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.spec.color = Some(color);
        self
    }

    pub fn track_color(mut self, color: Color) -> Self {
        self.spec.track_color = Some(color);
        self
    }

    pub fn secondary_color(mut self, color: Color) -> Self {
        self.spec.secondary_color = Some(color);
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.label = self.label.text_style(style);
        self
    }
}

/// Interpolation curve for finite UI transitions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Easing {
    #[default]
    Linear,
    EaseOut,
    EaseInOut,
    /// Snappy arrival with long exponential settle (`cubic-bezier(0.16, 1.0, 0.3, 1.0)`).
    ExpoOut,
    /// Symmetric quartic acceleration and deceleration (`cubic-bezier(0.76, 0.0, 0.24, 1.0)`).
    QuartInOut,
    /// Crisp slight overshoot micro-pop (`cubic-bezier(0.34, 1.56, 0.64, 1.0)`).
    SpringPop,
    /// Custom cubic Bezier encoded as normalized thousandths `(x1, y1, x2, y2)` so `Eq` holds.
    CubicBezier([i16; 4]),
}

fn eval_cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let sample_x = |u: f32| {
        let inv = 1.0 - u;
        3.0 * inv * inv * u * x1 + 3.0 * inv * u * u * x2 + u * u * u
    };
    let sample_dx = |u: f32| {
        let inv = 1.0 - u;
        3.0 * inv * inv * x1 + 6.0 * inv * u * (x2 - x1) + 3.0 * u * u * (1.0 - x2)
    };
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    let mut u = t;
    for _ in 0..8 {
        let err = sample_x(u) - t;
        if err.abs() < 1e-5 {
            break;
        }
        if err < 0.0 {
            lo = u;
        } else {
            hi = u;
        }
        let dx = sample_dx(u);
        u = if dx.abs() > 1e-4 {
            let next = u - err / dx;
            if next > lo && next < hi {
                next
            } else {
                0.5 * (lo + hi)
            }
        } else {
            0.5 * (lo + hi)
        };
    }
    let inv = 1.0 - u;
    3.0 * inv * inv * u * y1 + 3.0 * inv * u * u * y2 + u * u * u
}

impl Easing {
    /// Construct a bounded cubic-Bezier curve (`x` clamped to `0..=1`, `y` clamped to `-2..=2`).
    pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        let qx =
            |v: f32| (if v.is_finite() { v } else { 0.0 }.clamp(0.0, 1.0) * 1000.0).round() as i16;
        let qy =
            |v: f32| (if v.is_finite() { v } else { 0.0 }.clamp(-2.0, 2.0) * 1000.0).round() as i16;
        Self::CubicBezier([qx(x1), qy(y1), qx(x2), qy(y2)])
    }

    /// Evaluate the normalized curve at progress `t` (`0.0..=1.0`). May exceed `0..=1` for overshoot curves.
    pub fn sample(self, t: f32) -> f32 {
        self.eval(t)
    }

    pub(super) fn eval(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseOut => {
                let u = 1.0 - t;
                1.0 - u * u * u
            }
            Self::EaseInOut => t * t * (3.0 - 2.0 * t),
            Self::ExpoOut => eval_cubic_bezier(0.16, 1.0, 0.3, 1.0, t),
            Self::QuartInOut => eval_cubic_bezier(0.76, 0.0, 0.24, 1.0, t),
            Self::SpringPop => eval_cubic_bezier(0.34, 1.56, 0.64, 1.0, t),
            Self::CubicBezier([x1, y1, x2, y2]) => eval_cubic_bezier(
                f32::from(x1) / 1000.0,
                f32::from(y1) / 1000.0,
                f32::from(x2) / 1000.0,
                f32::from(y2) / 1000.0,
                t,
            ),
        }
    }
}

const STEP: u64 = 80;
const SPIN_WRAP: u64 = 792_000;
const SHIMMER_PERIOD: u64 = 1600;
const PULSE_PERIOD: u64 = 1800;
const DEFAULT_FADE: u64 = 120;
const DEFAULT_TOOLTIP_GRACE: u16 = 400;

pub(super) struct Motion {
    pub(super) transitions: bool,
    pub(super) transition_ms: u64,
    pub(super) easing: Easing,
    pub(super) control_spring: Spring,
    pub(super) reduced: bool,
    pub(super) cards: Vec<usize>,
    pub(super) lit: bool,
    pub(super) accent_budget: u8,
    spinning: bool,
    phase: u64,
    shimmering: bool,
    shimmer_phase: u64,
    pulsing: bool,
    pulse_phase: u64,
    pub(super) clock_ms: u64,
    fades: Vec<Fade>,
    scalars: Vec<ScalarSpring>,
    overlay_fades: Vec<OverlayFade>,
    pub(super) exiting_overlays: Vec<ExitingOverlay>,
    tab_lenses: Vec<TabLens>,
    pub(super) tooltip_ms: u16,
    pub(super) tooltip_grace_ms: u16,
    pub(super) tooltip: Option<(ElementId, u64)>,
    pub(super) tooltip_warm_until: Option<u64>,
    pub(super) only_motion: bool,
    pub(super) diagnostics: Option<Vec<EffectDiagnostic>>,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            transitions: false,
            transition_ms: DEFAULT_FADE,
            easing: Easing::ExpoOut,
            control_spring: Spring::new(560.0, 0.94),
            reduced: false,
            cards: Vec::new(),
            lit: false,
            accent_budget: crate::Scene::MAX_ACCENTS as u8,
            spinning: false,
            phase: 0,
            shimmering: false,
            shimmer_phase: 0,
            pulsing: false,
            pulse_phase: 0,
            clock_ms: 0,
            fades: Vec::new(),
            scalars: Vec::new(),
            overlay_fades: Vec::new(),
            exiting_overlays: Vec::new(),
            tab_lenses: Vec::new(),
            tooltip_ms: 0,
            tooltip_grace_ms: DEFAULT_TOOLTIP_GRACE,
            tooltip: None,
            tooltip_warm_until: None,
            only_motion: false,
            diagnostics: None,
        }
    }
}

impl Motion {
    /// Returns `true` when the active motion clock is driven exclusively by infinite
    /// passive loops (spinner, skeleton shimmer, ambient pulse) with no user-driven
    /// finite transition, overlay fade, tab lens, accent, or tooltip timer active.
    pub(super) fn is_ambient_only(&self) -> bool {
        !self.reduced
            && (self.spinning || self.shimmering || self.pulsing)
            && !self.lit
            && self.fades.is_empty()
            && self.scalars.is_empty()
            && self.overlay_fades.is_empty()
            && self.exiting_overlays.is_empty()
            && !self.tab_lenses.iter().any(|t| t.animating)
            && self.tooltip.is_none()
    }
}

struct Fade {
    id: ElementId,
    from: Color,
    to: Color,
    elapsed: u64,
    duration: u64,
    easing: Easing,
}
impl Fade {
    fn color(&self) -> Color {
        let frac = self
            .easing
            .eval(self.elapsed as f32 / self.duration.max(1) as f32)
            .clamp(0.0, 1.0);
        let amt = (frac * 255.0) as u8;
        self.from.mix(self.to, amt)
    }
}

struct ScalarSpring {
    id: ElementId,
    value: f64,
    target: f64,
    velocity: f64,
}

struct OverlayFade {
    owner: ElementId,
    elapsed: u64,
    duration: u64,
    easing: Easing,
}
impl OverlayFade {
    fn alpha(&self) -> f32 {
        self.easing
            .eval(self.elapsed as f32 / self.duration.max(1) as f32)
            .clamp(0.0, 1.0)
    }
}

/// Visual-only ghost shell for a recently closed overlay so hit-testing, focus, and
/// semantics release immediately while the receding surface fades smoothly out.
#[cfg_attr(
    not(feature = "text"),
    allow(dead_code, reason = "ghost overlay exit is painted under text feature")
)]
#[derive(Clone, Copy)]
pub(super) struct ExitingOverlay {
    pub(super) panel: crate::Rect,
    pub(super) view: Option<crate::Rect>,
    pub(super) surface: super::overlay::OverlaySurface,
    pub(super) theme_radius: u8,
    pub(super) colors: crate::Palette,
    pub(super) is_dialog: bool,
    elapsed: u64,
    duration: u64,
    easing: Easing,
}

#[cfg(feature = "text")]
impl ExitingOverlay {
    /// Returns remaining visibility (`1.0` at close down to `0.0` once settled).
    pub(super) fn alpha(&self) -> f32 {
        let t = (self.elapsed as f32 / self.duration.max(1) as f32).clamp(0.0, 1.0);
        (1.0 - self.easing.eval(t)).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy)]
#[cfg_attr(
    not(feature = "text"),
    allow(
        dead_code,
        reason = "tab visual paint fields are consumed only by render profiles"
    )
)]
enum TabVisual {
    Liquid(crate::LiquidGlass),
    Blur(crate::BackdropBlur),
    Pill { fill: Color },
    Underline(Color),
}

/// Sliding indicator tracker for all `Role::TabList` groups (Liquid Glass capsules,
/// plain frosted `BackdropBlur` pills, solid/full-rounded segmented pills, panel tabs,
/// and underline tabs). Zero allocation when no tabs are mounted; snaps deterministically
/// to `animating = false` (`next_frame() == None`) once springs converge.
struct TabLens {
    key: (&'static str, Option<u64>, u64),
    selected: &'static str,
    cx: f64,
    target_cx: f64,
    vx: f64,
    w: f64,
    target_w: f64,
    vw: f64,
    swell: f64,
    swell_target: f64,
    v_swell: f64,
    wobble_x: f64,
    v_wobble_x: f64,
    wobble_y: f64,
    v_wobble_y: f64,
    tail_cx: f64,
    v_tail_cx: f64,
    left_edge: f64,
    v_left: f64,
    right_edge: f64,
    v_right: f64,
    stretch: bool,
    animating: bool,
    pressed: bool,
    cy: f64,
    h: f64,
    visual: TabVisual,
    border: Option<Color>,
    border_width: u8,
    radius: u8,
    shadow: Option<u8>,
    shadow_color: Option<Color>,
    shadow_offset: Option<(i8, i8)>,
    is_light: bool,
}

impl TabLens {
    fn is_liquid(&self) -> bool {
        matches!(self.visual, TabVisual::Liquid(_))
    }

    fn snap(&mut self) {
        self.cx = self.target_cx;
        self.vx = 0.0;
        self.w = self.target_w;
        self.vw = 0.0;
        self.tail_cx = self.target_cx;
        self.v_tail_cx = 0.0;
        self.left_edge = self.target_cx - self.target_w * 0.5;
        self.v_left = 0.0;
        self.right_edge = self.target_cx + self.target_w * 0.5;
        self.v_right = 0.0;
        self.swell = 0.0;
        self.swell_target = 0.0;
        self.v_swell = 0.0;
        self.wobble_x = 0.0;
        self.v_wobble_x = 0.0;
        self.wobble_y = 0.0;
        self.v_wobble_y = 0.0;
        self.animating = false;
    }

    fn step_slice(&mut self, dt_sec: f64) {
        let is_liquid = self.is_liquid();
        let (dx, vx, dw, vw) = if self.stretch && !is_liquid {
            let target_left = self.target_cx - self.target_w * 0.5;
            let target_right = self.target_cx + self.target_w * 0.5;
            let fast = Spring::new(620.0, 0.90);
            let slow = Spring::new(220.0, 0.88);
            let (left_sp, right_sp) = if self.target_cx >= self.cx {
                (slow, fast)
            } else {
                (fast, slow)
            };
            let (dl, vl) = left_sp.step_scalar(self.left_edge - target_left, self.v_left, dt_sec);
            let (dr, vr) =
                right_sp.step_scalar(self.right_edge - target_right, self.v_right, dt_sec);
            self.left_edge = target_left + dl;
            self.v_left = vl;
            self.right_edge = (target_right + dr).max(self.left_edge + 8.0);
            self.v_right = vr;
            self.cx = (self.left_edge + self.right_edge) * 0.5;
            self.vx = (self.v_left + self.v_right) * 0.5;
            self.w = (self.right_edge - self.left_edge).max(16.0);
            self.vw = self.v_right - self.v_left;
            (
                self.cx - self.target_cx,
                self.vx,
                self.w - self.target_w,
                self.vw,
            )
        } else {
            let slide = if is_liquid {
                Spring::new(260.0, 0.76)
            } else {
                Spring::new(360.0, 0.88)
            };
            let (dx, vx) = slide.step_scalar(self.cx - self.target_cx, self.vx, dt_sec);
            self.cx = self.target_cx + dx;
            self.vx = vx;

            let (dw, vw) = slide.step_scalar(self.w - self.target_w, self.vw, dt_sec);
            self.w = (self.target_w + dw).max(16.0);
            self.vw = vw;
            self.left_edge = self.cx - self.w * 0.5;
            self.right_edge = self.cx + self.w * 0.5;
            self.v_left = self.vx - self.vw * 0.5;
            self.v_right = self.vx + self.vw * 0.5;
            (dx, vx, dw, vw)
        };
        let _ = (dx, vx, dw, vw);

        if is_liquid {
            let cfg = match self.visual {
                TabVisual::Liquid(g) => g.motion_config(),
                _ => crate::LiquidMotion::none(),
            };
            let swell_sp = Spring::new(290.0, 0.58);
            let tail_sp = Spring::new(210.0, 0.90);
            let wx_sp = Spring::new(340.0, 0.50);
            let wy_sp = Spring::new(225.0, 0.46);

            if cfg.droplet_tail > 0 {
                let (dlag, v_tail) =
                    tail_sp.step_scalar(self.tail_cx - self.cx, self.v_tail_cx, dt_sec);
                self.tail_cx = self.cx + dlag;
                self.v_tail_cx = v_tail;
            } else {
                self.tail_cx = self.cx;
                self.v_tail_cx = 0.0;
            }

            let traveling = (self.cx - self.target_cx).abs() > (self.target_w * 0.14).max(6.0);
            let want_swell = if (cfg.swell_x > 0 || cfg.swell_y > 0) && (traveling || self.pressed)
            {
                1.0
            } else {
                0.0
            };
            if cfg.jelly > 0 && self.swell_target > 0.5 && want_swell < 0.5 {
                let jelly_k = f64::from(cfg.jelly) * 0.01;
                let imp = (self.vx.abs() / 1100.0).clamp(0.14, 0.50) * jelly_k;
                self.v_wobble_x += imp * 1.05;
                if cfg.swell_y > 0 {
                    self.v_wobble_y -= imp * 0.80;
                }
            }
            self.swell_target = want_swell;

            let (ds, vs) =
                swell_sp.step_scalar(self.swell - self.swell_target, self.v_swell, dt_sec);
            self.swell = self.swell_target + ds;
            self.v_swell = vs;

            let (wx, vwx) = wx_sp.step_scalar(self.wobble_x, self.v_wobble_x, dt_sec);
            self.wobble_x = wx;
            self.v_wobble_x = vwx;

            let (wy, vwy) = wy_sp.step_scalar(self.wobble_y, self.v_wobble_y, dt_sec);
            self.wobble_y = wy;
            self.v_wobble_y = vwy;
        } else {
            self.tail_cx = self.cx;
            self.v_tail_cx = 0.0;
            self.swell = 0.0;
            self.swell_target = 0.0;
            self.v_swell = 0.0;
            self.wobble_x = 0.0;
            self.v_wobble_x = 0.0;
            self.wobble_y = 0.0;
            self.v_wobble_y = 0.0;
        }

        let target_left = self.target_cx - self.target_w * 0.5;
        let target_right = self.target_cx + self.target_w * 0.5;
        let edges_done = !self.stretch
            || is_liquid
            || ((self.left_edge - target_left).abs() < 0.3
                && self.v_left.abs() < 2.0
                && (self.right_edge - target_right).abs() < 0.3
                && self.v_right.abs() < 2.0);
        let done = !(is_liquid && self.pressed)
            && edges_done
            && (self.cx - self.target_cx).abs() < 0.3
            && self.vx.abs() < 2.0
            && (self.w - self.target_w).abs() < 0.3
            && self.vw.abs() < 2.0
            && (!is_liquid
                || ((self.tail_cx - self.cx).abs() < 0.6
                    && self.v_tail_cx.abs() < 3.0
                    && self.swell.abs() < 0.01
                    && self.v_swell.abs() < 0.08
                    && self.wobble_x.abs() < 0.006
                    && self.v_wobble_x.abs() < 0.06
                    && self.wobble_y.abs() < 0.006
                    && self.v_wobble_y.abs() < 0.06));
        if done {
            self.snap();
        }
    }
}

#[cfg(feature = "text")]
#[derive(Clone, Copy)]
pub(super) struct TabLensFrame {
    pub bounds: crate::Rect,
    pub clip: crate::Rect,
    pub radius: u8,
    pub glass: crate::LiquidGlass,
    pub border: Option<Color>,
    pub border_width: u8,
    pub shadow_blur: u8,
    pub shadow_color: Option<Color>,
    pub shadow_offset: (i32, i32),
    pub is_light: bool,
}

#[cfg(feature = "text")]
#[derive(Clone, Copy)]
pub(super) struct TabSolidFrame {
    pub bounds: crate::Rect,
    pub clip: crate::Rect,
    pub radius: u8,
    pub fill: Color,
    pub blur: Option<crate::BackdropBlur>,
    pub border: Option<Color>,
    pub border_width: u8,
    pub shadow_blur: u8,
    pub shadow_color: Option<Color>,
    pub shadow_offset: Option<(i8, i8)>,
    pub is_light: bool,
}

#[cfg(feature = "text")]
#[derive(Clone, Copy)]
pub(super) enum TabIndicator {
    Over(TabLensFrame),
    Behind(TabSolidFrame),
}

fn fill(node: &Node, state: Interaction) -> Option<Color> {
    let Appearance::Button(
        ButtonAppearance::Themed {
            variant,
            style,
            states,
            extras,
            ..
        },
        selected,
    ) = &node.leaf.appearance
    else {
        return None;
    };
    let theme = node.leaf.theme;
    let is_loading = extras.as_deref().is_some_and(|ex| ex.loading);
    let disabled = node.leaf.disabled && !is_loading;
    if !disabled && let Some([hover, press]) = *states {
        if state.pressed {
            return Some(press);
        }
        if state.hovered {
            return Some(hover);
        }
    }
    let mut style = *style;
    if *selected && node.leaf.id.role == super::Role::NavigationItem {
        style.fill.get_or_insert(theme.colors.selected_surface());
    }
    let base = style.resolve(theme, *variant, disabled, state).fill;
    // Transparent ghost buttons need an opaque inside when the ring is painted.
    Some(if state.focused && base.3 == 0 && !disabled {
        theme.colors.surface
    } else {
        base
    })
}

fn control_scalar(node: &Node, layout: &Layout, hovered: bool, pressed: bool) -> Option<f64> {
    match &node.leaf.appearance {
        Appearance::Checkbox { checked: on, .. } | Appearance::Switch { on, .. } => {
            Some(if *on { 1.0 } else { 0.0 })
        }
        Appearance::RadioOption { .. } => {
            let selected = layout.radio_selected(node.group) == Some(node.leaf.id.key());
            Some(if selected { 1.0 } else { 0.0 })
        }
        Appearance::Slider { state, range, .. } => {
            let (vmin, vmax) = range.map_or((state.min, state.max), |r| (r.full_min, r.full_max));
            let span = (i64::from(vmax) - i64::from(vmin)).max(1) as f64;
            Some((i64::from(state.value) - i64::from(vmin)) as f64 / span)
        }
        Appearance::Visual(
            Visual::Progress { percent, .. } | Visual::RingProgress { percent, .. },
        ) => Some(f64::from(*percent) / 100.0),
        Appearance::Visual(Visual::Card {
            elevation, style, ..
        }) if style.elevation.unwrap_or(*elevation) > 0 => Some(if pressed {
            0.5
        } else if hovered {
            1.0
        } else {
            0.0
        }),
        _ => None,
    }
}

impl Ui {
    /// Delay pointer hints only. Keyboard hints remain immediate.
    pub fn set_tooltip_delay(&mut self, milliseconds: u16) {
        self.motion.tooltip_ms = milliseconds;
        self.motion.tooltip = None;
    }

    /// Configure the grace window during which moving to the next tooltip opens immediately
    /// without waiting for the full delay again (default `400` ms, `0` disables).
    pub fn set_tooltip_grace(&mut self, milliseconds: u16) {
        self.motion.tooltip_grace_ms = milliseconds;
        if milliseconds == 0 {
            self.motion.tooltip_warm_until = None;
        }
    }

    /// Configure finite transition duration in milliseconds (clamped to `40..=600`).
    pub fn set_transition_duration(&mut self, milliseconds: u16) {
        self.motion.transition_ms = u64::from(milliseconds.clamp(40, 600));
    }

    /// Configure interpolation curve for finite transitions.
    pub fn set_transition_easing(&mut self, easing: Easing) {
        self.motion.easing = easing;
    }

    /// Configure the analytic spring used for control glides (Switch, Slider, Card elevation).
    pub fn set_control_spring(&mut self, spring: Spring) {
        self.motion.control_spring = spring;
    }

    /// Demand-driven bounded diagnostics for UI-level effect limits (zero allocation when empty).
    pub fn effect_diagnostics(&self) -> &[EffectDiagnostic] {
        self.motion.diagnostics.as_deref().unwrap_or(&[])
    }

    pub(super) fn motion_state(&self) -> [Option<ElementId>; 4] {
        [
            self.hover,
            self.pointer.filter(|id| Some(*id) == self.hover),
            self.pressed_key.map(|(_, id)| id),
            self.focus,
        ]
    }
    pub(super) fn cancel_transitions(&mut self) {
        let had_lens = self.motion.tab_lenses.iter().any(|t| t.animating);
        if !self.motion.fades.is_empty()
            || !self.motion.scalars.is_empty()
            || !self.motion.overlay_fades.is_empty()
            || had_lens
        {
            self.motion.fades.clear();
            self.motion.scalars.clear();
            self.motion.overlay_fades.clear();
            self.motion.exiting_overlays.clear();
            for t in &mut self.motion.tab_lenses {
                t.snap();
            }
            self.invalidate();
        }
    }
    /// Opt in to smooth themed control transitions (buttons, switches, sliders, cards, overlays,
    /// and sliding liquid-glass tab capsules). Focus outlines remain immediate.
    pub fn set_transitions(&mut self, enabled: bool) {
        if self.motion.transitions != enabled {
            self.motion.transitions = enabled;
            self.motion.fades.clear();
            self.motion.scalars.clear();
            self.motion.overlay_fades.clear();
            self.motion.exiting_overlays.clear();
            for t in &mut self.motion.tab_lenses {
                t.snap();
            }
            self.invalidate();
        }
    }
    pub fn set_reduced_motion(&mut self, reduced: bool) {
        if self.motion.reduced != reduced {
            self.motion.reduced = reduced;
            self.point_accents();
            self.motion.fades.clear();
            self.motion.scalars.clear();
            self.motion.overlay_fades.clear();
            self.motion.exiting_overlays.clear();
            for t in &mut self.motion.tab_lenses {
                t.snap();
            }
            self.motion.phase = 0;
            self.motion.shimmer_phase = 0;
            self.motion.pulse_phase = 0;
            self.invalidate();
        }
    }
    /// Earliest useful wakeup. None means the host can sleep indefinitely.
    pub fn next_frame(&self) -> Option<Duration> {
        let m = &self.motion;
        let spin = (m.spinning && !m.reduced).then(|| {
            if m.transitions {
                16
            } else {
                STEP - m.phase % STEP
            }
        });
        let shimmer = (m.shimmering && !m.reduced).then_some(16);
        let pulse = (m.pulsing && !m.reduced).then_some(16);
        let fade = m
            .fades
            .iter()
            .map(|f| f.duration.saturating_sub(f.elapsed).min(16))
            .min();
        let scalar = (!m.scalars.is_empty() && !m.reduced).then_some(16);
        let tab_lens = (!m.reduced && m.tab_lenses.iter().any(|t| t.animating)).then_some(16);
        let overlay = m
            .overlay_fades
            .iter()
            .map(|f| f.duration.saturating_sub(f.elapsed).min(16))
            .min();
        let overlay_exit = m
            .exiting_overlays
            .iter()
            .map(|f| f.duration.saturating_sub(f.elapsed).min(16))
            .min();
        spin.into_iter()
            .chain(shimmer)
            .chain(pulse)
            .chain(fade)
            .chain(scalar)
            .chain(tab_lens)
            .chain(overlay)
            .chain(overlay_exit)
            .chain(m.lit.then_some(16))
            .chain(m.tooltip.map(|(_, remaining)| remaining))
            .min()
            .map(Duration::from_millis)
    }

    /// Supply elapsed active time in whole milliseconds. Late frames skip missed steps.
    pub fn advance_motion(&mut self, elapsed: Duration) -> bool {
        let dt = elapsed.as_millis().min(u128::from(u64::MAX)) as u64;
        if dt == 0 {
            return false;
        }
        self.motion.clock_ms = self.motion.clock_ms.saturating_add(dt);
        let mut changed = self.motion.lit;
        let mut repaint_geometry = false;
        if changed {
            self.step_accents(dt)
        }
        let m = &mut self.motion;
        if m.spinning && !m.reduced {
            let old = m.phase;
            m.phase = (old.saturating_add(dt)) % SPIN_WRAP;
            if m.transitions {
                changed = true;
            } else {
                changed |= dt >= STEP || old / STEP != m.phase / STEP;
            }
        }
        if m.shimmering && !m.reduced {
            let old = m.shimmer_phase;
            m.shimmer_phase = (old + dt) % SHIMMER_PERIOD;
            if m.shimmer_phase != old {
                changed = true;
                repaint_geometry = true;
            }
        } else {
            m.shimmer_phase = 0;
        }
        if m.pulsing && !m.reduced {
            let old = m.pulse_phase;
            m.pulse_phase = (old + dt) % PULSE_PERIOD;
            if m.pulse_phase != old {
                changed = true;
                repaint_geometry = true;
            }
        } else {
            m.pulse_phase = 0;
        }
        m.fades.retain_mut(|f| {
            let old = f.color();
            f.elapsed = f.elapsed.saturating_add(dt).min(f.duration);
            changed |= f.color() != old;
            f.elapsed < f.duration
        });
        let spring = m.control_spring;
        let dt_sec = dt as f64 / 1000.0;
        m.scalars.retain_mut(|s| {
            let old = s.value;
            let (x, v) = spring.step_scalar(s.value - s.target, s.velocity, dt_sec);
            let done = x.abs() < 0.002 && v.abs() < 0.01;
            if done {
                s.value = s.target;
                s.velocity = 0.0;
            } else {
                s.value = s.target + x;
                s.velocity = v;
            }
            if (s.value - old).abs() > 1e-4 {
                changed = true;
                repaint_geometry = true;
            }
            !done
        });
        m.overlay_fades.retain_mut(|f| {
            let old = f.alpha();
            f.elapsed = f.elapsed.saturating_add(dt).min(f.duration);
            if (f.alpha() - old).abs() > 1e-3 {
                changed = true;
                repaint_geometry = true;
            }
            f.elapsed < f.duration
        });
        m.exiting_overlays.retain_mut(|f| {
            f.elapsed = f.elapsed.saturating_add(dt).min(f.duration);
            changed = true;
            repaint_geometry = true;
            f.elapsed < f.duration
        });
        if !m.reduced {
            let mut rem = dt.min(4000);
            for t in &mut m.tab_lenses {
                if !t.animating {
                    continue;
                }
                let old = (
                    t.cx,
                    t.w,
                    t.left_edge,
                    t.right_edge,
                    t.swell,
                    t.tail_cx,
                    t.wobble_x,
                    t.wobble_y,
                );
                let mut left = rem;
                while left > 0 && t.animating {
                    let step_ms = left.min(16);
                    t.step_slice(step_ms as f64 / 1000.0);
                    left -= step_ms;
                }
                if dt > 4000 && t.animating && !t.pressed {
                    t.snap();
                }
                let now = (
                    t.cx,
                    t.w,
                    t.left_edge,
                    t.right_edge,
                    t.swell,
                    t.tail_cx,
                    t.wobble_x,
                    t.wobble_y,
                );
                if (now.0 - old.0).abs() > 1e-3
                    || (now.1 - old.1).abs() > 1e-3
                    || (now.2 - old.2).abs() > 1e-3
                    || (now.3 - old.3).abs() > 1e-3
                    || (now.4 - old.4).abs() > 1e-4
                    || (now.5 - old.5).abs() > 1e-3
                    || (now.6 - old.6).abs() > 1e-4
                    || (now.7 - old.7).abs() > 1e-4
                    || !t.animating
                {
                    changed = true;
                    repaint_geometry = true;
                }
                rem = dt.min(4000);
            }
        }
        if changed {
            if repaint_geometry {
                m.only_motion = false;
                self.pending = true;
            } else if !self.pending {
                m.only_motion = true;
                self.pending = true;
            }
        }
        if let Some((id, remaining)) = m.tooltip {
            if remaining > dt {
                m.tooltip = Some((id, remaining - dt))
            } else {
                m.tooltip = None;
                if self.hover == Some(id) && self.open.is_empty() {
                    self.show(id, None, None);
                    changed |= !self.open.is_empty();
                }
            }
        }
        changed
    }

    // Start once, on actual entry. Reconciliation and later pointer events
    // must not make a settled panel translucent again.
    // Distance-scaled defaults: tooltips feel crisp (150ms), menus/popovers balanced (180ms),
    // and modal dialogs deliberate (240ms) at the default 120ms control fade.
    pub(super) fn overlay_entered(&mut self, owner: ElementId) {
        let m = &mut self.motion;
        if m.transitions && !m.reduced {
            let base = m.transition_ms;
            let duration = match owner.role {
                super::Role::Tooltip => (base.saturating_mul(5) / 4).clamp(150, 600),
                super::Role::Dialog => base.saturating_mul(2).clamp(240, 600),
                _ => (base.saturating_mul(3) / 2).clamp(180, 600),
            };
            m.overlay_fades.retain(|f| f.owner != owner);
            m.overlay_fades.push(OverlayFade {
                owner,
                elapsed: 0,
                duration,
                easing: m.easing,
            });
        }
    }

    pub(super) fn overlay_exited(
        &mut self,
        role: super::Role,
        panel: crate::Rect,
        view: Option<crate::Rect>,
        surface: super::overlay::OverlaySurface,
        theme_radius: u8,
        colors: crate::Palette,
    ) {
        let m = &mut self.motion;
        if !m.transitions || m.reduced {
            return;
        }
        let base = m.transition_ms;
        // ~60% of entrance durations so dismissals feel crisp and unobtrusive.
        let duration = match role {
            super::Role::Tooltip => (base.saturating_mul(3) / 4).clamp(90, 360),
            super::Role::Dialog => (base.saturating_mul(5) / 4).clamp(150, 360),
            _ => base.clamp(110, 360),
        };
        if m.exiting_overlays.len() >= 4 {
            m.exiting_overlays.remove(0);
        }
        m.exiting_overlays.push(ExitingOverlay {
            panel,
            view,
            surface,
            theme_radius,
            colors,
            is_dialog: role == super::Role::Dialog,
            elapsed: 0,
            duration,
            easing: m.easing,
        });
    }

    pub(super) fn sync_motion(
        &mut self,
        previous: Option<&Layout>,
        before: [Option<ElementId>; 4],
    ) {
        if previous.is_some() || !self.open.is_empty() || !self.motion.cards.is_empty() {
            self.bind_accents(previous);
        }
        let m = &mut self.motion;
        if previous.is_some() || !self.open.is_empty() || m.spinning {
            m.spinning = self.layout.nodes.iter().any(|node| {
                let is_spinner = !node.leaf.disabled
                    && matches!(
                        node.leaf.appearance,
                        Appearance::Visual(Visual::Spinner(spec)) if spec.active
                    )
                    && node
                        .visible
                        .is_some_and(|v| v.intersect(spinner_bounds(node)).is_some());
                let is_loading_btn = matches!(
                    &node.leaf.appearance,
                    Appearance::Button(
                        ButtonAppearance::Themed {
                            extras: Some(ex), ..
                        },
                        _,
                    ) if ex.loading
                ) && node.visible.is_some();
                is_spinner || is_loading_btn
            });
            if !m.spinning {
                m.phase = 0
            }
        }
        m.shimmering = !m.reduced
            && self.layout.nodes.iter().any(|node| {
                node.visible.is_some()
                    && matches!(
                        node.leaf.appearance,
                        Appearance::Visual(Visual::Skeleton { shimmer: true, .. })
                    )
            });
        if !m.shimmering {
            m.shimmer_phase = 0;
        }
        m.pulsing = !m.reduced
            && self.layout.nodes.iter().any(|node| {
                node.visible.is_some()
                    && matches!(
                        node.leaf.appearance,
                        Appearance::Visual(Visual::Badge { pulse: true, .. })
                    )
            });
        if !m.pulsing {
            m.pulse_phase = 0;
        }
        m.fades.retain(|f| {
            self.layout
                .nodes
                .iter()
                .any(|n| n.leaf.id == f.id && n.visible.is_some())
        });
        m.scalars.retain(|s| {
            let base_id = ElementId {
                option: None,
                ..s.id
            };
            self.layout.nodes.iter().any(|n| {
                (n.leaf.id == s.id || (matches!(s.id.option, Some(1 | 2)) && n.leaf.id == base_id))
                    && n.visible.is_some()
            })
        });
        m.overlay_fades
            .retain(|f| self.open.iter().any(|o| o.owner == f.owner));
        self.sync_tab_lenses();
        let m = &mut self.motion;
        if m.reduced || !m.transitions {
            return;
        }
        let duration = m.transition_ms;
        let easing = m.easing;
        for node in self.layout.nodes.iter().filter(|n| n.visible.is_some()) {
            let id = node.leaf.id;
            let state = self.interaction(id);
            if id.role != super::Role::Tab
                && let Some(to) = fill(node, state)
            {
                let old = if let Some(layout) = previous {
                    let Some(old) = layout
                        .nodes
                        .iter()
                        .find(|n| n.leaf.id == id && n.visible.is_some())
                    else {
                        continue;
                    };
                    old
                } else {
                    node
                };
                if let Some(from) = fill(
                    old,
                    Interaction {
                        hovered: before[0] == Some(id),
                        pressed: before[1] == Some(id) || before[2] == Some(id),
                        focused: before[3] == Some(id),
                    },
                ) && from != to
                    && old.leaf.theme.colors.background == node.leaf.theme.colors.background
                {
                    let fades = &mut self.motion.fades;
                    let from = if let Some(i) = fades.iter().position(|f| f.id == id) {
                        fades.swap_remove(i).color()
                    } else {
                        from
                    };
                    if from != to {
                        fades.push(Fade {
                            id,
                            from,
                            to,
                            elapsed: 0,
                            duration,
                            easing,
                        });
                    }
                }
            }
            // Control scalar springs (Switch knob glide, Slider thumb glide, Card elevation lift).
            let card_hit = self
                .cursor
                .is_some_and(|(x, y)| node.visible.is_some_and(|v| v.contains(x, y)));
            let cur_hov = state.hovered || (node.leaf.id.role == super::Role::Card && card_hit);
            let cur_prs = state.pressed
                || (node.leaf.id.role == super::Role::Card && card_hit && self.pointer.is_some());
            if let Some(target) = control_scalar(node, &self.layout, cur_hov, cur_prs) {
                let old = previous.and_then(|l| {
                    l.nodes
                        .iter()
                        .find(|n| n.leaf.id == id && n.visible.is_some())
                        .map(|old_node| (old_node, l))
                });
                let old_val = if let Some((old_node, old_layout)) = old {
                    let prev_hov = before[0] == Some(id);
                    let prev_prs = before[1] == Some(id) || before[2] == Some(id);
                    control_scalar(old_node, old_layout, prev_hov, prev_prs)
                } else if node.leaf.id.role == super::Role::Card {
                    Some(if before[1].is_some() { 0.5 } else { 0.0 })
                } else {
                    None
                };
                if let Some(slot) = self.motion.scalars.iter_mut().find(|s| s.id == id) {
                    slot.target = target;
                } else if let Some(from) = old_val
                    && (from - target).abs() > 1e-4
                {
                    self.motion.scalars.push(ScalarSpring {
                        id,
                        value: from,
                        target,
                        velocity: 0.0,
                    });
                }
            }
            // Zero-RAM optional thumb press/drag swell spring on Slider / RangeSlider.
            if let Appearance::Slider { visual, .. } = &node.leaf.appearance {
                let (sw, sh) = super::slider::SliderVisual::press_swell_pct(visual.as_deref());
                if sw > 0 || sh > 0 {
                    let swell_id = ElementId {
                        option: Some(1),
                        ..id
                    };
                    let target = if !node.leaf.disabled && state.pressed {
                        1.0
                    } else {
                        0.0
                    };
                    let prev_pressed =
                        !node.leaf.disabled && (before[1] == Some(id) || before[2] == Some(id));
                    let from = if prev_pressed { 1.0 } else { 0.0 };
                    if let Some(slot) = self.motion.scalars.iter_mut().find(|s| s.id == swell_id) {
                        slot.target = target;
                    } else if (from - target).abs() > 1e-4 {
                        self.motion.scalars.push(ScalarSpring {
                            id: swell_id,
                            value: from,
                            target,
                            velocity: 0.0,
                        });
                    }
                }
            }
            // Switch knob elastic press stretch (`0.0` at rest -> zero overhead unless pressed).
            if matches!(node.leaf.appearance, Appearance::Switch { .. }) {
                let stretch_id = ElementId {
                    option: Some(1),
                    ..id
                };
                let target = if !node.leaf.disabled && state.pressed {
                    1.0
                } else {
                    0.0
                };
                let prev_pressed =
                    !node.leaf.disabled && (before[1] == Some(id) || before[2] == Some(id));
                let from = if prev_pressed { 1.0 } else { 0.0 };
                if let Some(slot) = self.motion.scalars.iter_mut().find(|s| s.id == stretch_id) {
                    slot.target = target;
                } else if (from - target).abs() > 1e-4 {
                    self.motion.scalars.push(ScalarSpring {
                        id: stretch_id,
                        value: from,
                        target,
                        velocity: 0.0,
                    });
                }
            }
            // Opt-in icon hover/focus micro-motion on themed buttons (`0 B` when IconMotion::None).
            if let Appearance::Button(
                ButtonAppearance::Themed {
                    extras: Some(ex), ..
                },
                _,
            ) = &node.leaf.appearance
                && ex.icon_motion != crate::IconMotion::None
            {
                let icon_id = ElementId {
                    option: Some(2),
                    ..id
                };
                let active_now = !node.leaf.disabled && (state.hovered || state.focused);
                let target = if active_now { 1.0 } else { 0.0 };
                let prev_active =
                    !node.leaf.disabled && (before[0] == Some(id) || before[3] == Some(id));
                let from = if prev_active { 1.0 } else { 0.0 };
                if let Some(slot) = self.motion.scalars.iter_mut().find(|s| s.id == icon_id) {
                    slot.target = target;
                } else if (from - target).abs() > 1e-4 {
                    self.motion.scalars.push(ScalarSpring {
                        id: icon_id,
                        value: from,
                        target,
                        velocity: 0.0,
                    });
                }
            }
        }
    }

    fn sync_tab_lenses(&mut self) {
        // Track active Role::Tab indicators across TabList groups (Liquid Glass, solid pill,
        // or underline). Zero allocation when no tabs are mounted.
        let mut seen = Vec::new();
        for node in self.layout.nodes.iter().filter(|n| n.visible.is_some()) {
            if node.leaf.id.role != super::Role::Tab {
                continue;
            }
            let Appearance::Button(
                ButtonAppearance::Themed {
                    variant,
                    style,
                    accents,
                    extras,
                    ..
                },
                true,
            ) = &node.leaf.appearance
            else {
                continue;
            };
            let state = self.interaction(node.leaf.id);
            let paint = style.resolve(node.leaf.theme, *variant, node.leaf.disabled, state);
            let visual = match accents
                .as_deref()
                .and_then(super::accents::Accents::surface_fx)
            {
                Some(super::accents::SurfaceFx::Liquid(glass)) => TabVisual::Liquid(glass),
                Some(super::accents::SurfaceFx::Blur(blur)) => TabVisual::Blur(blur),
                None if paint.fill.3 > 0 || paint.border.is_some() => {
                    TabVisual::Pill { fill: paint.fill }
                }
                None => TabVisual::Underline(style.focus.unwrap_or(node.leaf.theme.colors.accent)),
            };
            let pill_stretch = extras.as_deref().is_some_and(|ex| ex.tab_stretch);
            let stretch = matches!(visual, TabVisual::Underline(_))
                || (matches!(visual, TabVisual::Pill { .. }) && pill_stretch);
            let key = self.layout.groups[node.group].key();
            seen.push(key);
            let [l, t, r, b] = node.bounds.edges();
            let cx = f64::from(l.saturating_add(r)) * 0.5;
            let cy = f64::from(t.saturating_add(b)) * 0.5;
            let w = f64::from(r.saturating_sub(l).max(1));
            let h = f64::from(b.saturating_sub(t).max(1));
            let pressed = !node.leaf.disabled && state.pressed;
            let is_light = node.leaf.theme.colors.is_light();
            let is_liquid = matches!(visual, TabVisual::Liquid(_));
            let animated = self.motion.transitions && !self.motion.reduced;
            if let Some(lens) = self.motion.tab_lenses.iter_mut().find(|x| x.key == key) {
                lens.cy = cy;
                lens.h = h;
                lens.visual = visual;
                lens.stretch = stretch;
                lens.border = paint.border;
                lens.border_width = paint.border_width;
                lens.radius = paint.radius;
                lens.shadow = paint.shadow;
                lens.shadow_color = paint.shadow_color;
                lens.shadow_offset = paint.shadow_offset;
                lens.is_light = is_light;
                if lens.selected != node.leaf.id.key() {
                    lens.selected = node.leaf.id.key();
                    lens.target_cx = cx;
                    lens.target_w = w;
                    lens.pressed = pressed;
                    if animated {
                        if is_liquid {
                            lens.swell_target = 1.0;
                            lens.v_swell = lens.v_swell.max(5.2);
                        }
                        lens.animating = true;
                    } else {
                        lens.snap();
                    }
                } else if is_liquid && lens.pressed != pressed {
                    lens.pressed = pressed;
                    if animated {
                        lens.swell_target = if pressed { 1.0 } else { 0.0 };
                        if pressed {
                            lens.v_swell = lens.v_swell.max(3.5);
                        }
                        lens.animating = true;
                    } else {
                        lens.snap();
                    }
                } else if !lens.animating {
                    lens.pressed = pressed;
                    lens.target_cx = cx;
                    lens.target_w = w;
                    lens.snap();
                } else {
                    lens.pressed = pressed;
                    lens.target_cx = cx;
                    lens.target_w = w;
                }
            } else {
                self.motion.tab_lenses.push(TabLens {
                    key,
                    selected: node.leaf.id.key(),
                    cx,
                    target_cx: cx,
                    vx: 0.0,
                    w,
                    target_w: w,
                    vw: 0.0,
                    swell: 0.0,
                    swell_target: 0.0,
                    v_swell: 0.0,
                    wobble_x: 0.0,
                    v_wobble_x: 0.0,
                    wobble_y: 0.0,
                    v_wobble_y: 0.0,
                    tail_cx: cx,
                    v_tail_cx: 0.0,
                    left_edge: cx - w * 0.5,
                    v_left: 0.0,
                    right_edge: cx + w * 0.5,
                    v_right: 0.0,
                    stretch,
                    animating: false,
                    pressed,
                    cy,
                    h,
                    visual,
                    border: paint.border,
                    border_width: paint.border_width,
                    radius: paint.radius,
                    shadow: paint.shadow,
                    shadow_color: paint.shadow_color,
                    shadow_offset: paint.shadow_offset,
                    is_light,
                });
            }
        }
        self.motion.tab_lenses.retain(|t| seen.contains(&t.key));
    }

    #[cfg(feature = "text")]
    pub(super) fn tab_indicator(&self, group: usize) -> Option<TabIndicator> {
        if !self.motion.transitions || self.motion.reduced {
            return None;
        }
        let key = self.layout.groups[group].key();
        let t = self
            .motion
            .tab_lenses
            .iter()
            .find(|x| x.key == key && x.animating)?;
        match t.visual {
            TabVisual::Liquid(glass) => {
                let cfg = glass.motion_config();
                let clip = if cfg.swell_y > 0 {
                    self.layout.floating_clip(group)?
                } else {
                    self.layout.groups[group]
                        .geometry
                        .visible_bounds
                        .or_else(|| self.layout.floating_clip(group))?
                };
                let swell = t.swell.clamp(-0.08, 1.18) as f32;
                let vel_stretch = if cfg.swell_x > 0 {
                    (t.vx.abs() as f32 / 3400.0).clamp(0.0, 0.05)
                } else {
                    0.0
                };
                let sx = (1.0
                    + (f32::from(cfg.swell_x) * 0.01) * swell
                    + vel_stretch
                    + t.wobble_x as f32)
                    .clamp(0.88, 1.32);
                let sy = if cfg.swell_y > 0 {
                    (1.0 + (f32::from(cfg.swell_y) * 0.01) * swell - 0.22 * vel_stretch
                        + t.wobble_y as f32)
                        .clamp(0.88, 1.50)
                } else {
                    1.0
                };
                let draw_w = (t.w as f32 * sx).round().max(16.0);
                let draw_h = (t.h as f32 * sy).round().max(16.0);
                let left = (t.cx as f32 - draw_w * 0.5).round() as i32;
                let top = (t.cy as f32 - draw_h * 0.5).round() as i32;
                let bounds = crate::Rect::new(left, top, draw_w as i32, draw_h as i32);
                let pill_cap = (draw_h.min(draw_w) * 0.5).clamp(1.0, 255.0) as u8;
                let radius = t.radius.min(pill_cap);

                let max_tail = f32::from(cfg.droplet_tail);
                let (raw_lag, tail_blend) = if max_tail > 0.5 {
                    let lag_signed = (t.tail_cx - t.cx) as f32;
                    let clamped = lag_signed.clamp(-max_tail, max_tail);
                    let mag = clamped.abs();
                    if mag > 3.5 {
                        (
                            clamped.round() as i8,
                            (mag * 0.72).clamp(6.0, 16.0).round() as u8,
                        )
                    } else {
                        (0, 0)
                    }
                } else {
                    (0, 0)
                };
                let (blur, opt) = crate::core::liquid_parts(&glass);
                let (frost_r, tint, sat, con) = crate::core::backdrop_parts(blur);
                let s01 = swell.clamp(0.0, 1.0);
                let dyn_frost = (f32::from(frost_r) * (1.0 - 0.85 * s01)).round() as u8;
                let dyn_tint_a = ((f32::from(tint.3) * (1.0 - 0.58 * s01)).round() as u8).max(10);
                let dyn_glass = glass
                    .frost(dyn_frost)
                    .tint(Color(tint.0, tint.1, tint.2, dyn_tint_a))
                    .saturation(sat.saturating_add((14.0 * s01) as u8).min(175))
                    .contrast(con)
                    .refraction(opt.displacement.saturating_add((6.0 * s01) as u8).min(24))
                    .magnification(opt.magnification.saturating_add((7.0 * s01) as u8).min(122))
                    .dispersion(opt.dispersion.saturating_add((5.0 * s01) as u8).min(20))
                    .rim_light(opt.rim_light.saturating_add((22.0 * s01) as u8).min(150))
                    .specular(opt.specular.saturating_add((20.0 * s01) as u8).min(190))
                    .droplet_tail(if tail_blend > 0 { raw_lag } else { 0 }, 0, tail_blend);
                let base_shadow = match t.shadow {
                    Some(0) => 0,
                    Some(s) => s.saturating_add((5.0 * s01) as u8).min(24),
                    None => 6u8.saturating_add((5.0 * s01) as u8).min(18),
                };
                let shadow_offset = match t.shadow_offset {
                    Some((dx, dy)) => (i32::from(dx), i32::from(dy)),
                    None => (0, 2 + (3.0 * s01).round() as i32),
                };
                Some(TabIndicator::Over(TabLensFrame {
                    bounds,
                    clip,
                    radius,
                    glass: dyn_glass,
                    border: t.border,
                    border_width: t.border_width,
                    shadow_blur: base_shadow,
                    shadow_color: t.shadow_color,
                    shadow_offset,
                    is_light: t.is_light,
                }))
            }
            TabVisual::Blur(blur) => {
                let clip = self.layout.groups[group]
                    .geometry
                    .visible_bounds
                    .or_else(|| self.layout.floating_clip(group))?;
                let draw_w = (t.w as f32).round().max(12.0);
                let draw_h = (t.h as f32).round().max(12.0);
                let left = (t.cx as f32 - draw_w * 0.5).round() as i32;
                let top = (t.cy as f32 - draw_h * 0.5).round() as i32;
                let bounds = crate::Rect::new(left, top, draw_w as i32, draw_h as i32);
                let pill_cap = (draw_h.min(draw_w) * 0.5).clamp(1.0, 255.0) as u8;
                Some(TabIndicator::Behind(TabSolidFrame {
                    bounds,
                    clip,
                    radius: t.radius.min(pill_cap),
                    fill: Color(0, 0, 0, 0),
                    blur: Some(blur),
                    border: t.border,
                    border_width: t.border_width,
                    shadow_blur: t.shadow.unwrap_or(4),
                    shadow_color: t.shadow_color,
                    shadow_offset: t.shadow_offset,
                    is_light: t.is_light,
                }))
            }
            TabVisual::Pill { fill } => {
                let clip = self.layout.groups[group]
                    .geometry
                    .visible_bounds
                    .or_else(|| self.layout.floating_clip(group))?;
                let draw_w = (t.w as f32).round().max(12.0);
                let draw_h = (t.h as f32).round().max(12.0);
                let left = (t.cx as f32 - draw_w * 0.5).round() as i32;
                let top = (t.cy as f32 - draw_h * 0.5).round() as i32;
                let bounds = crate::Rect::new(left, top, draw_w as i32, draw_h as i32);
                let pill_cap = (draw_h.min(draw_w) * 0.5).clamp(1.0, 255.0) as u8;
                Some(TabIndicator::Behind(TabSolidFrame {
                    bounds,
                    clip,
                    radius: t.radius.min(pill_cap),
                    fill,
                    blur: None,
                    border: t.border,
                    border_width: t.border_width,
                    shadow_blur: t.shadow.unwrap_or(0),
                    shadow_color: t.shadow_color,
                    shadow_offset: t.shadow_offset,
                    is_light: t.is_light,
                }))
            }
            TabVisual::Underline(color) => {
                if self.layout.groups[group].vertical_axis {
                    return None;
                }
                let clip = self.layout.groups[group]
                    .geometry
                    .visible_bounds
                    .or_else(|| self.layout.floating_clip(group))?;
                let draw_w = (t.w as f32 - 12.0).round().max(8.0);
                let left = (t.cx as f32 - draw_w * 0.5).round() as i32;
                let bottom = (t.cy + t.h * 0.5).round() as i32;
                let bounds = crate::Rect::new(left, bottom.saturating_sub(3), draw_w as i32, 3);
                Some(TabIndicator::Behind(TabSolidFrame {
                    bounds,
                    clip,
                    radius: 2,
                    fill: color,
                    blur: None,
                    border: None,
                    border_width: 0,
                    shadow_blur: 0,
                    shadow_color: None,
                    shadow_offset: None,
                    is_light: t.is_light,
                }))
            }
        }
    }

    #[cfg(feature = "text")]
    pub(super) fn toggle_progress(&self, id: ElementId, on: bool) -> f32 {
        if !self.motion.transitions || self.motion.reduced {
            return if on { 1.0 } else { 0.0 };
        }
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == id)
            .map_or(if on { 1.0 } else { 0.0 }, |s| {
                s.value.clamp(0.0, 1.0) as f32
            })
    }

    #[cfg(feature = "text")]
    pub(super) fn slider_progress_with(
        &self,
        id: ElementId,
        state: super::SliderState,
        range: Option<super::slider::RangeTrack>,
    ) -> f32 {
        let (vmin, vmax) = range.map_or((state.min, state.max), |r| (r.full_min, r.full_max));
        let span = (i64::from(vmax) - i64::from(vmin)).max(1) as f32;
        let committed = (i64::from(state.value) - i64::from(vmin)) as f32 / span;
        if !self.motion.transitions || self.motion.reduced {
            return committed;
        }
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == id)
            .map_or(committed, |s| s.value.clamp(0.0, 1.0) as f32)
    }

    #[cfg(feature = "text")]
    pub(super) fn slider_swell(&self, id: ElementId, pressed: bool, enabled: bool) -> f32 {
        let target = if enabled && pressed { 1.0 } else { 0.0 };
        if !self.motion.transitions || self.motion.reduced {
            return target;
        }
        let swell_id = ElementId {
            option: Some(1),
            ..id
        };
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == swell_id)
            .map_or(target, |s| s.value.clamp(0.0, 1.35) as f32)
    }

    #[cfg(feature = "text")]
    pub(super) fn switch_stretch(&self, id: ElementId, pressed: bool, enabled: bool) -> f32 {
        let target = if enabled && pressed { 1.0 } else { 0.0 };
        if !self.motion.transitions || self.motion.reduced {
            return target;
        }
        let stretch_id = ElementId {
            option: Some(1),
            ..id
        };
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == stretch_id)
            .map_or(target, |s| s.value.clamp(0.0, 1.35) as f32)
    }

    #[cfg(feature = "text")]
    pub(super) fn button_icon_motion_t(&self, id: ElementId, active: bool) -> f32 {
        let target = if active { 1.0 } else { 0.0 };
        if !self.motion.transitions || self.motion.reduced {
            return target;
        }
        let icon_id = ElementId {
            option: Some(2),
            ..id
        };
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == icon_id)
            .map_or(target, |s| s.value.clamp(-0.35, 1.35) as f32)
    }

    #[cfg(feature = "text")]
    pub(super) fn shimmer_progress(&self) -> Option<f32> {
        if !self.motion.shimmering || self.motion.reduced {
            return None;
        }
        let u = (self.motion.shimmer_phase as f32 / SHIMMER_PERIOD as f32).clamp(0.0, 1.0);
        Some(Easing::ExpoOut.eval(u).clamp(0.0, 1.0))
    }

    #[cfg(feature = "text")]
    pub(super) fn pulse_progress(&self) -> Option<f32> {
        if !self.motion.pulsing || self.motion.reduced {
            return None;
        }
        let u = (self.motion.pulse_phase as f32 / PULSE_PERIOD as f32).clamp(0.0, 1.0);
        Some(Easing::ExpoOut.eval(u).clamp(0.0, 1.0))
    }

    #[cfg(feature = "text")]
    pub(super) fn progress_value(&self, id: ElementId, percent: u8) -> f32 {
        let committed = f32::from(percent.min(100)) / 100.0;
        if !self.motion.transitions || self.motion.reduced {
            return committed;
        }
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == id)
            .map_or(committed, |s| s.value.clamp(0.0, 1.0) as f32)
    }

    #[cfg(feature = "text")]
    pub(super) fn card_lift(&self, node: &Node) -> f32 {
        if node.leaf.id.role != super::Role::Card || !self.motion.transitions || self.motion.reduced
        {
            return 0.0;
        }
        self.motion
            .scalars
            .iter()
            .find(|s| s.id == node.leaf.id)
            .map_or_else(
                || {
                    let hit = self
                        .cursor
                        .is_some_and(|(x, y)| node.visible.is_some_and(|r| r.contains(x, y)));
                    control_scalar(node, &self.layout, hit, hit && self.pointer.is_some())
                        .unwrap_or_default() as f32
                },
                |s| s.value.clamp(0.0, 1.5) as f32,
            )
    }

    #[cfg(feature = "text")]
    pub(super) fn overlay_alpha(&self, owner: ElementId) -> f32 {
        if !self.motion.transitions || self.motion.reduced {
            return 1.0;
        }
        self.motion
            .overlay_fades
            .iter()
            .find(|f| f.owner == owner)
            .map_or(1.0, OverlayFade::alpha)
    }

    #[cfg(feature = "text")]
    pub(super) fn overlay_alpha_for_node(&self, index: usize) -> Option<f32> {
        if !self.motion.transitions || self.motion.reduced || self.motion.overlay_fades.is_empty() {
            return None;
        }
        let open = self.overlay_at(index)?;
        let alpha = self.overlay_alpha(open.owner);
        (alpha < 0.999).then_some(alpha)
    }

    #[cfg(feature = "text")]
    pub(super) fn overlay_offset_y(&self, open: &super::overlay::Open) -> i32 {
        if open.rich || !self.motion.transitions || self.motion.reduced {
            return 0;
        }
        let alpha = self.overlay_alpha(open.owner);
        if alpha >= 0.999 {
            return 0;
        }
        let rem = 1.0 - alpha;
        if open.owner.role == super::Role::Dialog {
            (rem * 8.0).round() as i32
        } else {
            let owner_y = self
                .layout
                .nodes
                .iter()
                .find(|n| n.leaf.id == open.owner)
                .map(|n| n.bounds.top());
            let dir = match owner_y {
                Some(top) if open.panel.top() < top => 1.0,
                _ => -1.0,
            };
            (rem * 4.0 * dir).round() as i32
        }
    }

    #[cfg(feature = "text")]
    pub(super) fn button_fill(&self, node: &Node, base: Color) -> Color {
        if !self.motion.transitions {
            return fill(node, self.interaction(node.leaf.id)).unwrap_or(base);
        }
        self.motion
            .fades
            .iter()
            .find(|f| f.id == node.leaf.id)
            .map(Fade::color)
            .unwrap_or_else(|| fill(node, self.interaction(node.leaf.id)).unwrap_or(base))
    }

    #[cfg(feature = "text")]
    pub(super) fn spinner_time_ms(&self, node: &Node) -> Option<u64> {
        let active = match &node.leaf.appearance {
            Appearance::Visual(Visual::Spinner(spec)) => spec.active && !node.leaf.disabled,
            Appearance::Button(
                ButtonAppearance::Themed {
                    extras: Some(ex), ..
                },
                _,
            ) => ex.loading,
            _ => false,
        };
        if !active || self.motion.reduced {
            None
        } else if self.motion.transitions {
            Some(self.motion.phase)
        } else {
            Some((self.motion.phase / STEP) * STEP)
        }
    }

    #[cfg(feature = "text")]
    pub(crate) fn refresh_motion(&self, scene: &mut crate::Scene) -> bool {
        use crate::core::Paint;
        let motion = scene_motion(scene);
        if !self.motion.only_motion || motion.is_empty() {
            return false;
        }
        for slot in 0..motion.len() {
            let (index, cmd, dot) = scene_motion(scene)[slot];
            let node = &self.layout.nodes[index];
            let paint = &mut scene_paint_mut(scene)[cmd];
            match paint {
                Paint::Effect {
                    effect: crate::core::Effect::Accent(field),
                    ..
                } => {
                    let Some(a) = super::accents::decorated(node) else {
                        return false;
                    };
                    a.apply(field, dot.expect("accent layer") as usize);
                }
                Paint::Mask {
                    bounds,
                    scale,
                    coverage,
                    ..
                } => {
                    let Some(layer) = dot else {
                        continue;
                    };
                    let (variant, stroke_q) = match &node.leaf.appearance {
                        Appearance::Visual(Visual::Spinner(spec)) => (spec.variant, spec.stroke_q),
                        Appearance::Button(
                            ButtonAppearance::Themed {
                                extras: Some(ex), ..
                            },
                            _,
                        ) => (ex.spinner_variant, 0),
                        _ => continue,
                    };
                    let px = bounds.right().saturating_sub(bounds.left()).max(1) as u16;
                    *coverage = super::visual_paint::rasterize_spinner_layer(
                        variant,
                        stroke_q,
                        *scale,
                        px,
                        self.spinner_time_ms(node),
                        layer,
                    );
                }
                Paint::Solid(_, c) | Paint::Rounded { color: c, .. } => {
                    *c = match dot {
                        Some(_) => *c,
                        None => self.button_fill(node, *c),
                    };
                }
                _ => {
                    unreachable!("only flat fills, accents, and spinner masks have motion bindings")
                }
            };
        }
        true
    }
}

pub(super) fn spinner_bounds(node: &Node) -> crate::Rect {
    let side = match &node.leaf.appearance {
        Appearance::Visual(Visual::Spinner(spec)) => i32::from(spec.size).clamp(10, 64),
        _ => 20,
    };
    let bw = node.bounds.right().saturating_sub(node.bounds.left());
    let bh = node
        .bounds
        .bottom()
        .saturating_sub(node.bounds.top())
        .max(side);
    let left = if node.leaf.text.is_empty() && bw > side {
        node.bounds.left().saturating_add((bw - side) / 2)
    } else {
        node.bounds.left()
    };
    let top = node.bounds.top().saturating_add((bh - side) / 2);
    crate::Rect::new(left, top, side, side)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn state_overrides_precede_variant_but_never_enable_a_disabled_button() {
        let mut ui = Ui::default();
        let hover = Color::rgb(20, 80, 100);
        let press = Color::rgb(10, 15, 25);
        for disabled in [false, true] {
            ui.set_view(
                Column::new("base", Rect::new(0, 0, 320, 80))
                    .theme(Theme::dark().compact())
                    .button(
                        Button::themed("play", "Play")
                            .state_fills(hover, press)
                            .variant(ButtonVariant::Outline)
                            .disabled(disabled),
                    ),
            );
            let n = &ui.layout.nodes[0];
            for pressed in [false, true] {
                let state = Interaction {
                    hovered: true,
                    pressed,
                    focused: false,
                };
                assert_eq!(
                    fill(n, state) == Some(if pressed { press } else { hover }),
                    !disabled
                );
            }
        }
    }
    #[test]
    fn settled_overlay_does_not_restart_on_pointer_motion() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        ui.set_view(
            Column::new("page", Rect::new(0, 0, 320, 210))
                .overlay(Overlay::dropdown("menu", "Open").option(MenuItem::new(1, "Track"))),
        );
        let owner = ui.layout.nodes[0].leaf.id;
        ui.show(owner, None, None);
        assert_eq!(ui.motion.overlay_fades.len(), 1);
        ui.advance_motion(Duration::from_secs(1));
        ui.dispatch(Input::PointerMove { x: 300, y: 200 });
        assert!(ui.motion.overlay_fades.is_empty());
        assert_eq!(ui.next_frame(), None);
    }
    #[test]
    fn checkbox_motion_retargets_without_changing_the_committed_semantics() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        let toggle = |on| {
            Column::new("p", Rect::new(0, 0, 240, 120)).checkbox(Checkbox::new("k", "Keep", on))
        };
        ui.set_view(toggle(false));
        ui.set_view(toggle(true));
        assert!(ui.advance_motion(Duration::from_millis(40)));
        let speed = ui.motion.scalars[0].velocity;
        assert!(speed > 0.);
        ui.set_view(toggle(false));
        assert_eq!(ui.motion.scalars[0].velocity, speed);
        ui.advance_motion(Duration::from_secs(2));
        assert_eq!(ui.next_frame(), None);
    }
    #[test]
    fn tooltip_deadline_cancels_without_periodic_redraw() {
        let mut ui = Ui::default();
        ui.set_tooltip_delay(300);
        ui.set_view(
            Column::new("tip", Rect::new(0, 0, 340, 240)).overlay(Overlay::tooltip(
                "hint",
                "Format",
                "Choose a format",
            )),
        );
        ui.dispatch(Input::PointerMove { x: 8, y: 8 });
        ui.take_redraw();
        assert!(!ui.advance_motion(Duration::from_millis(290)));
        assert!(!ui.take_redraw());
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(10)));
        ui.dispatch(Input::PointerLeave);
        assert_eq!(ui.next_frame(), None);
        ui.dispatch(Input::PointerMove { x: 8, y: 8 });
        assert!(ui.advance_motion(Duration::from_millis(300)));
        assert_eq!(ui.export_hierarchy().overlays.len(), 1);
        assert_eq!(ui.next_frame(), None);
        ui.dispatch(Input::Cancel);
        assert!(ui.export_hierarchy().overlays.is_empty());
    }
    fn view(active: bool, disabled: bool) -> Column {
        Column::new("load", Rect::new(0, 0, 280, 200))
            .disabled(disabled)
            .spinner(Spinner::new("busy", "Loading").active(active))
    }
    #[test]
    fn motion_deadlines_require_visible_enabled_content() {
        let mut ui = Ui::default();
        assert_eq!(ui.next_frame(), None);
        ui.set_view(view(true, false));
        ui.take_redraw();
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(80)));
        assert!(!ui.advance_motion(Duration::from_millis(79)));
        assert!(!ui.take_redraw());
        assert!(ui.advance_motion(Duration::from_millis(1)));
        assert!(ui.take_redraw());
        ui.set_reduced_motion(true);
        assert!(ui.next_frame().is_none());
        ui.set_reduced_motion(false);
        for v in [
            view(true, true),
            view(false, false),
            view(true, false).height(0),
            Column::new("none", Rect::new(0, 0, 1, 1)),
        ] {
            ui.set_view(view(true, false));
            ui.set_view(v);
            assert!(ui.next_frame().is_none());
        }
    }
    #[test]
    #[cfg(feature = "text")]
    fn motion_bindings_match_full_repaint_without_layout() {
        use crate::core::{Paint, scene_paint};
        let mut engine = crate::TextEngine::new(
            include_bytes!(
                "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
            ),
            "IBM Plex Sans",
        )
        .unwrap();
        let mut ui = Ui::default();
        ui.set_transitions(true);
        ui.set_view(view(true, false).button(Button::themed("go", "Open")));
        ui.dispatch(Input::PointerMove { x: 4, y: 34 });
        let mut scene = Scene::default();
        engine.append_ui(&mut scene, &ui).unwrap();
        ui.take_redraw();
        let revision = ui.revision;
        for elapsed in [40, 40, 40, 80] {
            assert!(ui.advance_motion(Duration::from_millis(elapsed)));
            assert!(ui.refresh_motion(&mut scene));
            assert!(ui.take_redraw());
            let mut full = Scene::default();
            engine.append_ui(&mut full, &ui).unwrap();
            let fills = |s: &Scene| {
                scene_paint(s)
                    .iter()
                    .filter_map(|p| {
                        if let Paint::Rounded { color, .. } = p {
                            Some(*color)
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>()
            };
            assert_eq!(fills(&scene), fills(&full));
            assert_eq!(ui.revision, revision);
        }
        ui.set_view(view(false, false));
        assert!(!ui.refresh_motion(&mut scene));
    }
    #[test]
    fn motion_retargets_and_settles() {
        let mut ui = Ui::default();
        let view = |disabled| {
            Column::new("root", Rect::new(0, 0, 200, 100))
                .button(Button::themed("go", "Open").disabled(disabled))
        };
        ui.set_transitions(true);
        ui.set_view(view(false));
        ui.dispatch(Input::PointerMove { x: 4, y: 4 });
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
        ui.advance_motion(Duration::from_millis(60));
        let middle = ui.motion.fades[0].color();
        ui.dispatch(Input::PointerDown { x: 4, y: 4 });
        assert_eq!(ui.motion.fades[0].from, middle);
        ui.advance_motion(Duration::from_millis(120));
        assert_eq!(ui.next_frame(), None);
        ui.set_view(view(true));
        assert!(ui.next_frame().is_some());
        ui.set_reduced_motion(true);
        assert_eq!(ui.next_frame(), None);
        ui.set_reduced_motion(false);
        ui.set_view(view(false));
        ui.set_view(Column::new("empty", Rect::new(0, 0, 100, 100)));
        ui.take_redraw();
        for _ in 0..1000 {
            assert_eq!(ui.next_frame(), None);
            assert!(!ui.advance_motion(Duration::from_secs(1)));
            assert!(!ui.take_redraw());
        }
    }

    #[test]
    fn generalized_switch_slider_and_overlay_motion_retarget_and_settle() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        ui.set_transition_easing(Easing::EaseOut);
        let mk = |on, val| {
            Column::new("root", Rect::new(0, 0, 320, 220))
                .switch(Switch::new("dark", "Dark mode", on))
                .slider(Slider::new("vol", "Volume", val, 0..=100, 10))
                .overlay(Overlay::dropdown("menu", "Menu").option(MenuItem::new(1, "One")))
        };
        ui.set_view(mk(false, 20));
        assert_eq!(ui.next_frame(), None);

        // Toggle switch + step slider -> spawns velocity-preserving springs.
        ui.set_view(mk(true, 80));
        assert!(ui.next_frame().is_some());
        assert!(ui.advance_motion(Duration::from_millis(32)));
        let mid_vel = ui.motion.scalars[0].velocity;
        assert!(mid_vel > 0.0);

        // Interrupt mid-flight back to OFF -> velocity is preserved, no discontinuity.
        ui.set_view(mk(false, 80));
        assert_eq!(ui.motion.scalars[0].velocity, mid_vel);
        assert_eq!(ui.motion.scalars[0].target, 0.0);

        // Settles cleanly back to zero idle deadlines.
        for _ in 0..40 {
            ui.advance_motion(Duration::from_millis(50));
        }
        assert_eq!(ui.next_frame(), None);

        // Reduced motion clears active springs immediately.
        ui.set_view(mk(true, 40));
        assert!(ui.next_frame().is_some());
        ui.set_reduced_motion(true);
        assert_eq!(ui.next_frame(), None);
    }

    #[test]
    fn liquid_glass_tab_capsule_slides_swells_trails_and_settles_to_zero_idle() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        let mk = |sel: &'static str| {
            Column::new("root", Rect::new(0, 0, 480, 120)).row(
                crate::Tabs::new("nav", sel)
                    .glass_pill()
                    .tab("day", "Day")
                    .tab("week", "Week")
                    .tab("month", "Month")
                    .tab("year", "Year")
                    .view(),
            )
        };
        ui.set_view(mk("day"));
        assert_eq!(ui.next_frame(), None);
        assert_eq!(ui.motion.tab_lenses.len(), 1);
        let start_cx = ui.motion.tab_lenses[0].cx;

        // Switching from Day -> Month starts the sliding liquid bubble + trailing drop.
        ui.set_view(mk("month"));
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
        assert!(ui.motion.tab_lenses[0].animating);
        assert!(ui.advance_motion(Duration::from_millis(64)));
        let mid = &ui.motion.tab_lenses[0];
        assert!(mid.cx > start_cx + 10.0, "bubble must advance rightward");
        assert!(
            mid.swell > 0.35,
            "bubble must swell mid-flight: {}",
            mid.swell
        );
        assert!(
            mid.tail_cx < mid.cx - 4.0,
            "trailing water droplet must lag behind moving bubble: tail={} cx={}",
            mid.tail_cx,
            mid.cx
        );

        // Retargeting mid-flight reverses smoothly without panic or NaN.
        ui.set_view(mk("day"));
        assert!(ui.advance_motion(Duration::from_millis(48)));
        assert!(ui.motion.tab_lenses[0].cx.is_finite());

        // Advancing long enough deterministically converges to zero idle redraws.
        for _ in 0..80 {
            ui.advance_motion(Duration::from_millis(16));
        }
        assert_eq!(ui.next_frame(), None);
        assert!(!ui.motion.tab_lenses[0].animating);

        // Reduced motion jumps immediately with zero animation frames.
        ui.set_reduced_motion(true);
        ui.set_view(mk("year"));
        assert_eq!(ui.next_frame(), None);
        assert!(!ui.motion.tab_lenses[0].animating);
    }

    #[test]
    fn ordinary_solid_rounded_and_underline_tabs_slide_without_bubble_and_settle() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        let mk = |sel: &'static str| {
            Column::new("root", Rect::new(0, 0, 480, 120)).row(
                crate::Tabs::new("plain", sel)
                    .tab_style(TabStyle::Segmented)
                    .size(ButtonSize::Medium)
                    .active_style(
                        ButtonStyle::default()
                            .fill(Color::rgb(24, 24, 27))
                            .foreground(Color::rgb(255, 255, 255))
                            .radius(24),
                    )
                    .tab("day", "Day")
                    .tab("week", "Week")
                    .tab("month", "Month")
                    .view(),
            )
        };
        ui.set_view(mk("day"));
        assert_eq!(ui.next_frame(), None);
        let start_cx = ui.motion.tab_lenses[0].cx;

        ui.set_view(mk("month"));
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
        assert!(ui.advance_motion(Duration::from_millis(48)));
        let mid = &ui.motion.tab_lenses[0];
        assert!(mid.cx > start_cx + 10.0);
        // Solid ordinary pills glide crisply without liquid bubble swell or droplet tail.
        assert_eq!(mid.swell, 0.0);
        assert_eq!(mid.tail_cx, mid.cx);

        for _ in 0..50 {
            ui.advance_motion(Duration::from_millis(16));
        }
        assert_eq!(ui.next_frame(), None);
    }

    #[test]
    fn liquid_motion_contained_keeps_capsule_flush_without_tail_and_settles() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        let mk = |sel: &'static str| {
            Column::new("root", Rect::new(0, 0, 480, 120)).row(
                crate::Tabs::new("contained", sel)
                    .glass_pill()
                    .liquid_motion(crate::LiquidMotion::contained())
                    .tab("day", "Day")
                    .tab("week", "Week")
                    .tab("month", "Month")
                    .view(),
            )
        };
        ui.set_view(mk("day"));
        let start_cx = ui.motion.tab_lenses[0].cx;
        ui.set_view(mk("month"));
        assert!(ui.advance_motion(Duration::from_millis(64)));
        let mid = &ui.motion.tab_lenses[0];
        assert!(mid.cx > start_cx + 10.0);
        // Contained mode keeps droplet tail strictly disabled (0 lag) and never overflows bar height.
        assert_eq!(mid.tail_cx, mid.cx);
        for _ in 0..80 {
            ui.advance_motion(Duration::from_millis(16));
        }
        assert_eq!(ui.next_frame(), None);
    }

    #[test]
    #[cfg(feature = "text")]
    fn spinner_mask_bindings_match_full_repaint_across_all_variants() {
        use crate::core::{Paint, scene_paint};
        let mut engine = crate::TextEngine::new(
            include_bytes!(
                "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
            ),
            "IBM Plex Sans",
        )
        .unwrap();
        let masks = |s: &Scene| {
            scene_paint(s)
                .iter()
                .filter_map(|p| {
                    if let Paint::Mask {
                        color, coverage, ..
                    } = p
                    {
                        Some((*color, coverage.as_ref().to_vec()))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };

        for variant in [
            SpinnerVariant::Ring,
            SpinnerVariant::Dots,
            SpinnerVariant::Bars,
            SpinnerVariant::Orbit,
            SpinnerVariant::DualRing,
        ] {
            let mut ui = Ui::default();
            ui.set_transitions(true);
            ui.set_view(
                Column::new("sp_root", Rect::new(0, 0, 260, 140))
                    .spinner(
                        Spinner::new("s", "Running")
                            .variant(variant)
                            .size(20)
                            .stroke_width(2.0),
                    )
                    .button(
                        Button::themed("b", "Save")
                            .loading(true)
                            .spinner_variant(variant),
                    ),
            );
            assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
            let mut scene = Scene::default();
            engine.append_ui(&mut scene, &ui).unwrap();
            ui.take_redraw();
            let initial_masks = masks(&scene);
            assert!(initial_masks.len() >= 2);
            let mut changed_at_least_once = false;
            for _ in 0..5 {
                assert!(ui.advance_motion(Duration::from_millis(48)));
                assert!(ui.refresh_motion(&mut scene));
                assert!(ui.take_redraw());
                let mut full = Scene::default();
                engine.append_ui(&mut full, &ui).unwrap();
                let updated = masks(&scene);
                assert_eq!(updated, masks(&full));
                if updated != initial_masks {
                    changed_at_least_once = true;
                }
            }
            assert!(changed_at_least_once);
        }
    }
}
