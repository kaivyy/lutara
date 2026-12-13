//! Controlled elapsed time. No clock, timers or background work in the UI core.
use super::{
    ElementId, Label, Ui,
    components::{Appearance, ButtonAppearance},
    layout::{Layout, Node},
    visual::Visual,
};
use crate::core::ButtonStyleExt;
use crate::core::RectExt;
use crate::core::TextStyleExt;
#[cfg(feature = "text")]
use crate::core::{scene_motion, scene_paint_mut};
use crate::{Color, core::Interaction};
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

const STEP: u64 = 80;
const FADE: u64 = 120;
#[derive(Default)]
pub(super) struct Motion {
    pub(super) transitions: bool,
    pub(super) reduced: bool,
    pub(super) cards: Vec<usize>,
    pub(super) lit: bool,
    spinning: bool,
    phase: u64,
    fades: Vec<Fade>,
    pub(super) tooltip_ms: u16,
    pub(super) tooltip: Option<(ElementId, u64)>,
    pub(super) only_motion: bool,
}
struct Fade {
    id: ElementId,
    from: Color,
    to: Color,
    elapsed: u64,
}
impl Fade {
    fn color(&self) -> Color {
        self.from.mix(self.to, (self.elapsed * 255 / FADE) as u8)
    }
}

fn fill(node: &Node, state: Interaction) -> Option<Color> {
    let Appearance::Button(ButtonAppearance::Themed { variant, style }, _) = node.leaf.appearance
    else {
        return None;
    };
    let theme = node.leaf.theme;
    let base = style
        .resolve(theme, variant, node.leaf.disabled, state)
        .fill;
    Some(if state.focused && !node.leaf.disabled {
        base.mix(theme.colors.focus, 18)
    } else {
        base
    })
}

impl Ui {
    /// Delay pointer hints only. Keyboard hints remain immediate.
    pub fn set_tooltip_delay(&mut self, milliseconds: u16) {
        self.motion.tooltip_ms = milliseconds;
        self.motion.tooltip = None;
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
        if !self.motion.fades.is_empty() {
            self.motion.fades.clear();
            self.invalidate();
        }
    }
    /// Opt in to short themed button transitions. Focus outlines remain immediate.
    pub fn set_transitions(&mut self, enabled: bool) {
        if self.motion.transitions != enabled {
            self.motion.transitions = enabled;
            self.motion.fades.clear();
            self.invalidate();
        }
    }
    pub fn set_reduced_motion(&mut self, reduced: bool) {
        if self.motion.reduced != reduced {
            self.motion.reduced = reduced;
            self.point_accents();
            self.motion.fades.clear();
            self.motion.phase = 0;
            self.invalidate();
        }
    }
    /// Earliest useful wakeup. None means the host can sleep indefinitely.
    pub fn next_frame(&self) -> Option<Duration> {
        let m = &self.motion;
        let spin = (m.spinning && !m.reduced).then_some(STEP - m.phase % STEP);
        let fade = m.fades.iter().map(|f| (FADE - f.elapsed).min(16)).min();
        spin.into_iter()
            .chain(fade)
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
        if changed {
            self.step_accents(dt)
        }
        let m = &mut self.motion;
        if m.spinning && !m.reduced {
            let old = m.phase;
            m.phase = (old + dt % (8 * STEP)) % (8 * STEP);
            changed = old / STEP != m.phase / STEP;
        }
        m.fades.retain_mut(|f| {
            let old = f.color();
            f.elapsed = f.elapsed.saturating_add(dt).min(FADE);
            changed |= f.color() != old;
            f.elapsed < FADE
        });
        if changed && !self.pending {
            m.only_motion = true;
            self.pending = true;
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
        if m.reduced || !m.transitions {
            return;
        }
        for node in self.layout.nodes.iter().filter(|n| n.visible.is_some()) {
            let id = node.leaf.id;
            let Some(to) = fill(node, self.interaction(id)) else {
                continue;
            };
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
            let Some(from) = fill(
                old,
                Interaction {
                    hovered: before[0] == Some(id),
                    pressed: before[1] == Some(id) || before[2] == Some(id),
                    focused: before[3] == Some(id),
                },
            ) else {
                continue;
            };
            if from == to {
                continue;
            }
            let fades = &mut self.motion.fades;
            let from = if let Some(i) = fades.iter().position(|f| f.id == id) {
                fades.swap_remove(i).color()
            } else {
                from
            };
            if old.leaf.theme.colors.background != node.leaf.theme.colors.background {
                continue;
            }
            if from != to {
                fades.push(Fade {
                    id,
                    from,
                    to,
                    elapsed: 0,
                })
            }
        }
    }

    #[cfg(feature = "text")]
    pub(super) fn button_fill(&self, node: &Node, base: Color) -> Color {
        if !self.motion.transitions {
            return base;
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
}
