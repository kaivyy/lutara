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
pub(in crate::ui) struct SpinnerSpec {
    pub(in crate::ui) active: bool,
    pub(in crate::ui) variant: SpinnerVariant,
    pub(in crate::ui) size: u16,
    pub(in crate::ui) stroke_q: u8,
    pub(in crate::ui) color: Option<Color>,
    pub(in crate::ui) track_color: Option<Color>,
    pub(in crate::ui) secondary_color: Option<Color>,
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
    pub(in crate::ui) label: Label,
    pub(in crate::ui) spec: SpinnerSpec,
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

    pub(in crate::ui) fn eval(self, t: f32) -> f32 {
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

pub(in crate::ui) struct Motion {
    pub(in crate::ui) transitions: bool,
    pub(in crate::ui) transition_ms: u64,
    pub(in crate::ui) easing: Easing,
    pub(in crate::ui) control_spring: Spring,
    pub(in crate::ui) reduced: bool,
    pub(in crate::ui) cards: Vec<usize>,
    pub(in crate::ui) lit: bool,
    pub(in crate::ui) accent_budget: u8,
    spinning: bool,
    phase: u64,
    shimmering: bool,
    shimmer_phase: u64,
    pulsing: bool,
    pulse_phase: u64,
    pub(in crate::ui) clock_ms: u64,
    fades: Vec<Fade>,
    scalars: Vec<ScalarSpring>,
    overlay_fades: Vec<OverlayFade>,
    pub(in crate::ui) exiting_overlays: Vec<ExitingOverlay>,
    tab_lenses: Vec<TabLens>,
    pub(in crate::ui) tooltip_ms: u16,
    pub(in crate::ui) tooltip_grace_ms: u16,
    pub(in crate::ui) tooltip: Option<(ElementId, u64)>,
    pub(in crate::ui) tooltip_warm_until: Option<u64>,
    pub(in crate::ui) only_motion: bool,
    pub(in crate::ui) diagnostics: Option<Vec<EffectDiagnostic>>,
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
    pub(in crate::ui) fn is_ambient_only(&self) -> bool {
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
pub(in crate::ui) struct ExitingOverlay {
    pub(in crate::ui) panel: crate::Rect,
    pub(in crate::ui) view: Option<crate::Rect>,
    pub(in crate::ui) surface: super::overlay::OverlaySurface,
    pub(in crate::ui) theme_radius: u8,
    pub(in crate::ui) colors: crate::Palette,
    pub(in crate::ui) is_dialog: bool,
    elapsed: u64,
    duration: u64,
    easing: Easing,
}

#[cfg(feature = "text")]
impl ExitingOverlay {
    /// Returns remaining visibility (`1.0` at close down to `0.0` once settled).
    pub(in crate::ui) fn alpha(&self) -> f32 {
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
pub(in crate::ui) struct TabLensFrame {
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
pub(in crate::ui) struct TabSolidFrame {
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
pub(in crate::ui) enum TabIndicator {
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

mod engine;
#[cfg(feature = "text")]
pub(in crate::ui) use engine::spinner_bounds;
#[cfg(test)]
mod tests;
