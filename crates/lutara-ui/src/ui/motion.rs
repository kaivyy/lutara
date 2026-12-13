//! Controlled elapsed time. No clock, timers or background work in the UI core.
use super::{
    ElementId, Label, Spring, Ui,
    components::{Appearance, ButtonAppearance},
    layout::{Layout, Node},
    visual::Visual,
};
use crate::core::ButtonStyleExt;
use crate::core::RectExt;
use crate::core::TextStyleExt;
#[cfg(feature = "text")]
use crate::core::{scene_motion, scene_paint_mut};
use crate::{Color, EffectDiagnostic, core::Interaction};
use std::time::Duration;

pub struct Spinner {
    pub(super) label: Label,
    pub(super) active: bool,
}
impl Spinner {
    pub fn new(key: &'static str, label: impl Into<String>) -> Self {
        Self {
            label: Label::themed(key, label),
            active: true,
        }
    }
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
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
}

impl Easing {
    fn eval(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseOut => {
                let u = 1.0 - t;
                1.0 - u * u * u
            }
            Self::EaseInOut => t * t * (3.0 - 2.0 * t),
        }
    }
}

const STEP: u64 = 80;
const DEFAULT_FADE: u64 = 120;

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
    fades: Vec<Fade>,
    scalars: Vec<ScalarSpring>,
    overlay_fades: Vec<OverlayFade>,
    pub(super) tooltip_ms: u16,
    pub(super) tooltip: Option<(ElementId, u64)>,
    pub(super) only_motion: bool,
    pub(super) diagnostics: Option<Vec<EffectDiagnostic>>,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            transitions: false,
            transition_ms: DEFAULT_FADE,
            easing: Easing::EaseOut,
            control_spring: Spring::new(520.0, 0.82),
            reduced: false,
            cards: Vec::new(),
            lit: false,
            accent_budget: crate::Scene::MAX_ACCENTS as u8,
            spinning: false,
            phase: 0,
            fades: Vec::new(),
            scalars: Vec::new(),
            overlay_fades: Vec::new(),
            tooltip_ms: 0,
            tooltip: None,
            only_motion: false,
            diagnostics: None,
        }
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
            .eval(self.elapsed as f32 / self.duration.max(1) as f32);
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
    }
}

fn fill(node: &Node, state: Interaction) -> Option<Color> {
    let Appearance::Button(
        ButtonAppearance::Themed {
            variant,
            style,
            states,
            ..
        },
        selected,
    ) = node.leaf.appearance
    else {
        return None;
    };
    let theme = node.leaf.theme;
    if !node.leaf.disabled
        && let Some([hover, press]) = states
    {
        if state.pressed {
            return Some(press);
        }
        if state.hovered {
            return Some(hover);
        }
    }
    let mut style = style;
    if selected && node.leaf.id.role == super::Role::NavigationItem {
        style.fill.get_or_insert(theme.colors.selected_surface());
    }
    let base = style
        .resolve(theme, variant, node.leaf.disabled, state)
        .fill;
    // Transparent ghost buttons need an opaque inside when the ring is painted.
    Some(if state.focused && base.3 == 0 && !node.leaf.disabled {
        theme.colors.surface
    } else {
        base
    })
}

fn control_scalar(node: &Node, hovered: bool, pressed: bool) -> Option<f64> {
    match &node.leaf.appearance {
        Appearance::Checkbox { checked: on, .. } | Appearance::Switch { on, .. } => {
            Some(if *on { 1.0 } else { 0.0 })
        }
        Appearance::Slider { state, .. } => {
            let span = (i64::from(state.max) - i64::from(state.min)).max(1) as f64;
            Some((i64::from(state.value) - i64::from(state.min)) as f64 / span)
        }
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
        if !self.motion.fades.is_empty()
            || !self.motion.scalars.is_empty()
            || !self.motion.overlay_fades.is_empty()
        {
            self.motion.fades.clear();
            self.motion.scalars.clear();
            self.motion.overlay_fades.clear();
            self.invalidate();
        }
    }
    /// Opt in to smooth themed control transitions (buttons, switches, sliders, cards, overlays).
    /// Focus outlines remain immediate.
    pub fn set_transitions(&mut self, enabled: bool) {
        if self.motion.transitions != enabled {
            self.motion.transitions = enabled;
            self.motion.fades.clear();
            self.motion.scalars.clear();
            self.motion.overlay_fades.clear();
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
            self.motion.phase = 0;
            self.invalidate();
        }
    }
    /// Earliest useful wakeup. None means the host can sleep indefinitely.
    pub fn next_frame(&self) -> Option<Duration> {
        let m = &self.motion;
        let spin = (m.spinning && !m.reduced).then_some(STEP - m.phase % STEP);
        let fade = m
            .fades
            .iter()
            .map(|f| f.duration.saturating_sub(f.elapsed).min(16))
            .min();
        let scalar = (!m.scalars.is_empty() && !m.reduced).then_some(16);
        let overlay = m
            .overlay_fades
            .iter()
            .map(|f| f.duration.saturating_sub(f.elapsed).min(16))
            .min();
        spin.into_iter()
            .chain(fade)
            .chain(scalar)
            .chain(overlay)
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
        let mut changed = self.motion.lit;
        let mut repaint_geometry = false;
        if changed {
            self.step_accents(dt)
        }
        let m = &mut self.motion;
        if m.spinning && !m.reduced {
            let old = m.phase;
            m.phase = (old + dt % (8 * STEP)) % (8 * STEP);
            changed |= old / STEP != m.phase / STEP;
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
    pub(super) fn overlay_entered(&mut self, owner: ElementId) {
        let m = &mut self.motion;
        if m.transitions && !m.reduced {
            m.overlay_fades.retain(|f| f.owner != owner);
            m.overlay_fades.push(OverlayFade {
                owner,
                elapsed: 0,
                duration: m.transition_ms,
                easing: m.easing,
            });
        }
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
                !node.leaf.disabled
                    && matches!(
                        node.leaf.appearance,
                        Appearance::Visual(Visual::Spinner(true))
                    )
                    && node
                        .visible
                        .is_some_and(|v| v.intersect(spinner_bounds(node)).is_some())
            });
            if !m.spinning {
                m.phase = 0
            }
        }
        m.fades.retain(|f| {
            self.layout
                .nodes
                .iter()
                .any(|n| n.leaf.id == f.id && n.visible.is_some())
        });
        m.scalars.retain(|s| {
            self.layout
                .nodes
                .iter()
                .any(|n| n.leaf.id == s.id && n.visible.is_some())
        });
        m.overlay_fades
            .retain(|f| self.open.iter().any(|o| o.owner == f.owner));
        if m.reduced || !m.transitions {
            return;
        }
        let duration = m.transition_ms;
        let easing = m.easing;
        for node in self.layout.nodes.iter().filter(|n| n.visible.is_some()) {
            let id = node.leaf.id;
            let state = self.interaction(id);
            if let Some(to) = fill(node, state) {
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
            if let Some(target) = control_scalar(node, cur_hov, cur_prs) {
                let old = previous.and_then(|l| {
                    l.nodes
                        .iter()
                        .find(|n| n.leaf.id == id && n.visible.is_some())
                });
                let old_val = if let Some(old_node) = old {
                    let prev_hov = before[0] == Some(id);
                    let prev_prs = before[1] == Some(id) || before[2] == Some(id);
                    control_scalar(old_node, prev_hov, prev_prs)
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
    pub(super) fn slider_progress(&self, id: ElementId, state: super::SliderState) -> f32 {
        let span = (i64::from(state.max) - i64::from(state.min)).max(1) as f32;
        let committed = (i64::from(state.value) - i64::from(state.min)) as f32 / span;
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
                    control_scalar(node, hit, hit && self.pointer.is_some()).unwrap_or_default()
                        as f32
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
    pub(super) fn dot(&self, node: &Node, i: u8) -> Color {
        let colors = node.leaf.theme.colors;
        if self.motion.reduced
            || node.leaf.disabled
            || !matches!(
                node.leaf.appearance,
                Appearance::Visual(Visual::Spinner(true))
            )
        {
            return colors.muted;
        }
        colors
            .primary
            .opacity(255 - ((self.motion.phase / STEP) as u8 + 8 - i) % 8 * 28)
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
            let color = match paint {
                Paint::Effect {
                    effect: crate::core::Effect::Accent(field),
                    ..
                } => {
                    let Appearance::Visual(Visual::Card {
                        accents: Some(a), ..
                    }) = &node.leaf.appearance
                    else {
                        return false;
                    };
                    a.apply(field, dot.expect("accent layer") as usize);
                    continue;
                }
                Paint::Solid(_, c) | Paint::Rounded { color: c, .. } => c,
                _ => unreachable!("only flat fills have motion bindings"),
            };
            *color = match dot {
                Some(i) => self.dot(node, i),
                None => self.button_fill(node, *color),
            };
        }
        true
    }
}

pub(super) fn spinner_bounds(node: &Node) -> crate::Rect {
    let top = node
        .bounds
        .top()
        .saturating_add(node.leaf.text_style.line_height().max(20) / 2 - 10);
    crate::Rect::new(node.bounds.left(), top, 20, 20)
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
}
