//! Card-local motion lives with the mounted card. Only visible, admitted slots
//! participate in the host clock. No additional hit targets or timers.
use super::{
    Card, Ui,
    components::Appearance,
    layout::{Layout, Node},
    visual::Visual,
};
use crate::core::{accent_reaches, accent_running, follows_pointer, valid_accent};
use lutara_core::Accent;

/// Damped unit-mass oscillator. Stiffness clamps to 25–2500 and damping
/// ratio to 0.2–3. Non-finite inputs use the default response.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    omega: f64,
    ratio: f64,
    velocity: f64,
}
impl Default for Spring {
    fn default() -> Self {
        Self::new(400., 0.72)
    }
}
impl Spring {
    pub fn new(stiffness: f64, damping_ratio: f64) -> Self {
        let safe = |x: f64, fallback| if x.is_finite() { x } else { fallback };
        Self {
            omega: safe(stiffness, 400.).clamp(25., 2500.).sqrt(),
            ratio: safe(damping_ratio, 0.72).clamp(0.2, 3.),
            velocity: 0.,
        }
    }
    /// Initial response in gain units per second, limited to ±10.
    pub fn velocity(mut self, value: f64) -> Self {
        self.velocity = if value.is_finite() {
            value.clamp(-10., 10.)
        } else {
            0.
        };
        self
    }
    // Propagate displacement around the *current* target and its derivative
    // exactly over dt. Retargeting therefore preserves both state variables.
    fn step(self, x: f64, v: f64, t: f64) -> (f64, f64) {
        let w = self.omega;
        let decay = w * self.ratio;
        let delta = decay * decay - w * w;
        let (c, s) = if delta.abs() < 1e-7 {
            let e = (-decay * t).exp();
            (e, t * e)
        } else if delta < 0. {
            let f = (-delta).sqrt();
            let e = (-decay * t).exp();
            let (sin, cos) = (f * t).sin_cos();
            (e * cos, e * sin / f)
        } else {
            // Two non-positive exponents avoid overflow in cosh for late frames.
            let f = delta.sqrt();
            let a = ((f - decay) * t).exp();
            let b = (-(f + decay) * t).exp();
            ((a + b) * 0.5, (a - b) / (2. * f))
        };
        (
            x * c + (v + decay * x) * s,
            v * c - (decay * v + w * w * x) * s,
        )
    }
}

#[derive(Clone, Copy)]
struct Pose {
    elapsed: u64,
    gain: f64,
    target: f64,
    speed: f64,
    point: Option<[f32; 2]>,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            elapsed: 0,
            gain: 1.,
            target: 1.,
            speed: 0.,
            point: None,
        }
    }
}
#[derive(Default)]
pub(super) struct Accents {
    layers: Vec<Accent>,
    spring: Option<Spring>,
    pose: Pose,
    admitted: usize,
    visible: u8,
}
impl Card {
    /// Layer up to four local accents after the fill and before children.
    /// Only the first 64 visible accents per scene are painted.
    pub fn accent(mut self, layer: impl Into<Accent>) -> Self {
        let layers = &mut self.accents.get_or_insert_with(Default::default).layers;
        let a = layer.into();
        if layers.len() < 4 && valid_accent(&a) {
            layers.push(a);
        }
        self
    }
    /// Opt in to a soft intensity lift on hover and press.
    pub fn spring(mut self, spring: Spring) -> Self {
        self.accents.get_or_insert_with(Default::default).spring = Some(spring);
        self
    }
}
impl Accents {
    fn visible_layers(&self) -> impl Iterator<Item = &Accent> {
        self.layers[..self.admitted]
            .iter()
            .enumerate()
            .filter(move |(i, _)| self.visible & (1 << i) != 0)
            .map(|(_, a)| a)
    }
    fn active(&self) -> bool {
        self.pose.gain != self.pose.target
            || self.pose.speed != 0.
            || self
                .visible_layers()
                .any(|a| accent_running(a, self.pose.elapsed))
    }
    fn advance(&mut self, dt: u64) {
        let p = &mut self.pose;
        p.elapsed = p.elapsed.saturating_add(dt);
        if let Some(s) = self.spring
            && (p.gain != p.target || p.speed != 0.)
        {
            let (x, v) = s.step(p.gain - p.target, p.speed, dt as f64 / 1000.);
            if x.abs() < 0.001 && v.abs() < 0.01 {
                p.gain = p.target;
                p.speed = 0.;
            } else {
                p.gain = p.target + x;
                p.speed = v;
            }
        }
    }
    #[cfg(feature = "text")]
    pub(super) fn apply(&self, f: &mut crate::core::Field, i: usize) {
        f.update(
            &self.layers[i],
            self.pose.elapsed,
            self.pose.point,
            self.pose.gain as f32,
        )
    }
}

fn decorated(node: &Node) -> Option<&Accents> {
    match &node.leaf.appearance {
        Appearance::Visual(Visual::Card { accents, .. }) => accents.as_deref(),
        _ => None,
    }
}
impl Ui {
    pub(super) fn bind_accents(&mut self, previous: Option<&Layout>) {
        let mut left = 64;
        self.motion.cards.clear();
        for (i, node) in self.layout.nodes.iter_mut().enumerate() {
            let Appearance::Visual(Visual::Card {
                accents: Some(a), ..
            }) = &mut node.leaf.appearance
            else {
                continue;
            };
            a.admitted = if node.visible.is_some() && !node.leaf.disabled {
                left.min(a.layers.len())
            } else {
                0
            };
            left -= a.admitted;
            if a.admitted == 0 {
                continue;
            }
            a.visible = 0;
            for (idx, x) in a.layers[..a.admitted].iter().enumerate() {
                if accent_reaches(x, node.bounds, node.visible.unwrap()) {
                    a.visible |= 1 << idx;
                }
            }
            if a.visible == 0 {
                continue;
            }
            if let Some(old) = previous
                .and_then(|l| l.nodes.iter().find(|n| n.leaf.id == node.leaf.id))
                .and_then(decorated)
                && old.layers == a.layers
                && old.spring == a.spring
                && old.admitted > 0
            {
                a.pose = old.pose;
            }
            if a.spring.is_some()
                || a.visible_layers()
                    .any(|x| accent_running(x, 0) || follows_pointer(x))
            {
                self.motion.cards.push(i);
            }
        }
        self.point_accents();
    }

    pub(super) fn point_accents(&mut self) {
        let mut changed = false;
        self.motion.lit = false;
        for &i in &self.motion.cards {
            let Some(node) = self.layout.nodes.get_mut(i) else {
                continue;
            };
            let Appearance::Visual(Visual::Card {
                accents: Some(a), ..
            }) = &mut node.leaf.appearance
            else {
                continue;
            };
            let follows = a.visible_layers().any(follows_pointer);
            let p = &mut a.pose;
            if self.motion.reduced {
                *p = Pose {
                    elapsed: u64::MAX,
                    ..Default::default()
                };
                continue;
            }
            if p.elapsed == u64::MAX {
                *p = Pose::default()
            }
            let point = self.cursor.filter(|&(x, y)| {
                node.visible.is_some_and(|v| v.contains(x, y))
                    && !self.open.iter().any(|o| {
                        i < o.first
                            && (o.panel.contains(x, y) || o.owner.role == super::Role::Dialog)
                    })
            });
            if follows {
                let [l, t, r, b] = node.bounds.edges();
                let local = point.map(|(x, y)| {
                    [
                        (x as i64 - l as i64) as f32 / (r as i64 - l as i64) as f32,
                        (y as i64 - t as i64) as f32 / (b as i64 - t as i64) as f32,
                    ]
                });
                changed |= local != p.point;
                p.point = local;
            }
            if let Some(s) = a.spring {
                let target = if point.is_none() {
                    1.
                } else if self.pointer.is_some() {
                    1.6
                } else {
                    1.25
                };
                if p.target != target {
                    if p.gain == p.target && p.speed == 0. {
                        p.speed = s.velocity;
                    }
                    p.target = target;
                }
            }
            self.motion.lit |= a.active();
        }
        if changed && !self.pending {
            self.motion.only_motion = true;
            self.pending = true;
        }
    }

    pub(super) fn step_accents(&mut self, dt: u64) {
        self.motion.lit = false;
        for &i in &self.motion.cards {
            if let Some(node) = self.layout.nodes.get_mut(i)
                && let Appearance::Visual(Visual::Card {
                    accents: Some(a), ..
                }) = &mut node.leaf.appearance
                && a.active()
            {
                a.advance(dt);
                self.motion.lit |= a.active();
            }
        }
    }

    #[cfg(feature = "text")]
    pub(super) fn paint_accents(&self, scene: &mut crate::Scene, index: usize) {
        use crate::core::{Effect, Paint, emit_accent, scene_paint_mut, scene_push_motion};
        let node = &self.layout.nodes[index];
        let Appearance::Visual(Visual::Card {
            accents: Some(a),
            ancestor: Some(outer),
            ..
        }) = &node.leaf.appearance
        else {
            return;
        };
        let theme = node.leaf.theme;
        for (i, layer) in a.layers[..a.admitted].iter().enumerate() {
            if emit_accent(
                scene,
                node.bounds,
                *outer,
                theme.button_radius.saturating_mul(2),
                layer,
                theme.colors.primary,
            ) {
                let paint = scene_paint_mut(scene);
                let cmd = paint.len() - 1;
                if let Paint::Effect {
                    effect: Effect::Accent(field),
                    ..
                } = &mut paint[cmd]
                {
                    a.apply(field, i);
                }
                if a.spring.is_some() || accent_running(layer, 0) || follows_pointer(layer) {
                    scene_push_motion(scene, index, cmd, Some(i as u8));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, Column, Input, Rect, Role};
    use lutara_core::{Color, Electric, Glow, Light, Mesh, Ripple};
    use std::time::Duration;
    fn view(a: impl Into<Accent>, disabled: bool) -> Column {
        Column::new("panel", Rect::new(0, 0, 240, 120)).card(
            Card::new(
                "Details",
                Column::nested("detail")
                    .height(90)
                    .disabled(disabled)
                    .button(Button::themed("send", "Send")),
            )
            .accent(a),
        )
    }
    #[test]
    fn three_damping_regimes_retarget_without_discontinuity() {
        for ratio in [0.3, 1., 2., f64::NAN, f64::INFINITY] {
            let s = Spring::new(325., ratio).velocity(3.);
            let (x, v) = s.step(-1., s.velocity, 0.08);
            let (y, w) = s.step(x - 0.2, v, 0.);
            assert!((x - 0.2 - y).abs() < 1e-10 && (v - w).abs() < 1e-10);
            let (a, b) = s.step(x, v, 0.09);
            let (c, d) = s.step(-1., s.velocity, 0.17);
            assert!((a - c).abs() < 1e-9 && (b - d).abs() < 1e-9);
            let (x, v) = s.step(x, v, 1e10);
            assert_eq!((x, v), (0., 0.));
        }
    }
    #[test]
    fn only_visible_motion_gets_deadlines() {
        let mut ui = Ui::default();
        let live = Electric::border().animate(2.);
        for a in [
            Glow::soft().into(),
            Accent::from(Mesh::new([Color::rgb(9, 8, 7); 4]).grain(0.1, 1., 7)),
            Electric::border().into(),
            Light::pointer().into(),
            live.animate(0.).into(),
        ] {
            ui.set_view(view(a, false));
            assert_eq!(ui.next_frame(), None);
        }
        ui.set_view(view(live, false));
        assert!(ui.next_frame().is_some());
        ui.set_reduced_motion(true);
        assert!(ui.next_frame().is_none());
        ui.set_reduced_motion(false);
        assert!(ui.next_frame().is_some());
        for hidden in [
            view(Electric::arc([600, 50], [720, 50]).animate(1.), false),
            view(live, true),
            view(live, false).height(0),
            Column::new("blank", Rect::new(0, 0, 1, 1)),
        ] {
            ui.set_view(view(live, false));
            ui.set_view(hidden);
            assert_eq!(ui.next_frame(), None);
        }
        for a in [
            Accent::from(live.zap(200)),
            Glow::neon().pulse(200).into(),
            Ripple::new(0.2, 0.6, 200).into(),
        ] {
            ui.set_view(view(a, false));
            assert!(ui.advance_motion(Duration::from_millis(120)));
            ui.set_view(view(a, false));
            assert!(ui.advance_motion(Duration::from_millis(80)));
            assert_eq!(ui.next_frame(), None);
            ui.take_redraw();
            assert!(!ui.advance_motion(Duration::MAX) && !ui.take_redraw());
        }
    }
    #[test]
    fn pointer_is_local_coalesced_and_instance_owned() {
        let mut ui = Ui::default();
        let mut other = Ui::default();
        for instance in [&mut ui, &mut other] {
            instance.set_view(view(Light::pointer(), false));
            assert_eq!(
                instance.semantics().map(|s| s.role).collect::<Vec<_>>(),
                [Role::Card, Role::Button]
            );
            instance.take_redraw();
        }
        let mov = |x| Input::PointerMove { x, y: 6 };
        ui.dispatch(mov(12));
        assert!(ui.take_redraw());
        assert!(!other.take_redraw());
        ui.dispatch(mov(12));
        assert!(!ui.take_redraw());
        ui.dispatch(mov(15));
        ui.dispatch(mov(18));
        assert!(ui.take_redraw() && !ui.take_redraw());
        ui.dispatch(Input::PointerLeave);
        assert!(ui.take_redraw());
        ui.dispatch(mov(400));
        assert!(!ui.take_redraw());
        ui.dispatch(mov(15));
        ui.take_redraw();
        ui.dispatch(Input::Cancel);
        assert!(ui.take_redraw());
        ui.set_reduced_motion(true);
        ui.take_redraw();
        ui.dispatch(mov(20));
        assert!(!ui.take_redraw());
    }
    #[test]
    fn relayout_reprojects_the_same_cursor() {
        let mut ui = Ui::default();
        ui.set_view(view(Light::pointer(), false));
        ui.dispatch(Input::PointerMove { x: 60, y: 30 });
        let x = |ui: &Ui| decorated(&ui.layout.nodes[0]).unwrap().pose.point.unwrap()[0];
        assert_eq!(x(&ui), 0.25);
        ui.set_view(Column::new("root", Rect::new(10, 0, 100, 100)).card(
            Card::new("Details", Column::nested("detail").height(80)).accent(Light::pointer()),
        ));
        assert_eq!(x(&ui), 0.5);
    }
    #[test]
    fn spring_follows_button_press_then_sleeps() {
        let mut ui = Ui::default();
        ui.set_view(
            Column::new("root", Rect::new(0, 0, 220, 100)).card(
                Card::new(
                    "Panel",
                    Column::nested("body").button(Button::themed("ok", "Go")),
                )
                .accent(Glow::neon())
                .spring(Spring::default()),
            ),
        );
        let pose = |ui: &Ui| decorated(&ui.layout.nodes[0]).unwrap().pose;
        ui.dispatch(Input::PointerMove { x: 25, y: 25 });
        ui.advance_motion(Duration::from_millis(30));
        let p = pose(&ui);
        ui.dispatch(Input::PointerDown { x: 25, y: 25 });
        assert_eq!(pose(&ui).speed, p.speed);
        assert!(pose(&ui).target > p.target);
        ui.dispatch(Input::PointerLeave);
        ui.advance_motion(Duration::from_secs(4));
        assert_eq!(pose(&ui).gain, 1.);
        assert!(ui.next_frame().is_none());
    }
}
