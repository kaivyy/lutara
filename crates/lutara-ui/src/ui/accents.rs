//! Card-local motion lives with the mounted card. Only visible, admitted slots
//! participate in the host clock. No additional hit targets or timers.
use super::{
    Card, Ui,
    components::Appearance,
    layout::{Layout, Node},
    visual::Visual,
};
use crate::core::{accent_reaches, accent_running, follows_nearby, follows_pointer, valid_accent};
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
    /// Pointer-tied immediate settle without hand lag.
    pub fn instant() -> Self {
        Self::new(1600., 1.0)
    }
    /// Crisp control response for switches, tabs, and indicators.
    pub fn snap() -> Self {
        Self::new(620., 0.92)
    }
    /// Calm critically damped default state transition.
    pub fn settle() -> Self {
        Self::new(420., 0.96)
    }
    /// Measured container reflow and panel resize motion.
    pub fn reflow() -> Self {
        Self::new(260., 0.95)
    }
    /// Smooth sheet and drawer glide.
    pub fn glide() -> Self {
        Self::new(340., 0.90)
    }
    /// Tactile slight-bounce confirmation pop.
    pub fn pop() -> Self {
        Self::new(560., 0.68)
    }
    /// Balanced tactile micro-interaction spring for presses, stretches, and icon nudges.
    pub fn tactile() -> Self {
        Self::new(480., 0.78)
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
    pub(super) fn step_scalar(self, x: f64, v: f64, t: f64) -> (f64, f64) {
        self.step(x, v, t)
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SurfaceFx {
    Liquid(crate::LiquidGlass),
    Blur(crate::BackdropBlur),
}

#[derive(Default)]
pub(super) struct Accents {
    layers: Vec<Accent>,
    spring: Option<Spring>,
    surface_fx: Option<SurfaceFx>,
    pose: Pose,
    admitted: usize,
    visible: u8,
    overflow: u8,
    invalid: u8,
}
impl Accents {
    pub(super) fn push(&mut self, a: Accent) {
        if !valid_accent(&a) {
            self.invalid = self.invalid.saturating_add(1);
        } else if self.layers.len() < 4 {
            self.layers.push(a);
        } else {
            self.overflow = self.overflow.saturating_add(1);
        }
    }
    pub(super) fn set_spring(&mut self, spring: Spring) {
        self.spring = Some(spring);
    }
    pub(super) fn set_glass(&mut self, glass: crate::LiquidGlass) {
        self.surface_fx = Some(SurfaceFx::Liquid(glass));
    }
    pub(super) fn set_backdrop(&mut self, blur: crate::BackdropBlur) {
        self.surface_fx = Some(SurfaceFx::Blur(blur));
    }
    pub(super) fn surface_fx(&self) -> Option<SurfaceFx> {
        self.surface_fx
    }
}

impl Card {
    /// Layer up to four local accents after the fill and before children.
    /// Only the first 64 visible accents per scene are painted.
    pub fn accent(mut self, layer: impl Into<Accent>) -> Self {
        self.accents
            .get_or_insert_with(Default::default)
            .push(layer.into());
        self
    }
    /// Opt in to a soft intensity lift on hover and press.
    pub fn spring(mut self, spring: Spring) -> Self {
        self.accents
            .get_or_insert_with(Default::default)
            .set_spring(spring);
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

pub(super) fn decorated(node: &Node) -> Option<&Accents> {
    match &node.leaf.appearance {
        Appearance::Visual(Visual::Card { accents, .. }) => accents.as_deref(),
        Appearance::Button(super::components::ButtonAppearance::Themed { accents, .. }, _) => {
            accents.as_deref()
        }
        Appearance::TextInput(field) => field.accents.as_deref(),
        Appearance::DataGrid(grid) => grid.accents.as_deref(),
        Appearance::HexView(hex) => hex.accents.as_deref(),
        _ => None,
    }
}

fn decorated_mut(node: &mut Node) -> Option<&mut Accents> {
    match &mut node.leaf.appearance {
        Appearance::Visual(Visual::Card { accents, .. }) => accents.as_deref_mut(),
        Appearance::Button(super::components::ButtonAppearance::Themed { accents, .. }, _) => {
            accents.as_deref_mut()
        }
        Appearance::TextInput(field) => field.accents.as_deref_mut(),
        Appearance::DataGrid(grid) => grid.accents.as_deref_mut(),
        Appearance::HexView(hex) => hex.accents.as_deref_mut(),
        _ => None,
    }
}

#[cfg(feature = "text")]
fn accent_geometry(node: &Node) -> Option<(crate::Rect, crate::Rect, u8)> {
    let theme = node.leaf.theme;
    match &node.leaf.appearance {
        Appearance::Visual(Visual::Card {
            style: local,
            ancestor: Some(outer),
            ..
        }) => Some((
            node.bounds,
            *outer,
            local.radius.unwrap_or(theme.card_radius),
        )),
        Appearance::Button(super::components::ButtonAppearance::Themed { style: local, .. }, _) => {
            let clip = node.visible?;
            Some((
                node.bounds,
                clip,
                local.radius.unwrap_or(theme.button_radius),
            ))
        }
        Appearance::TextInput(field) => {
            let clip = node.visible?;
            let frame = field.frame_for(node.bounds, node.leaf.text_style);
            let radius = field.surface.radius.unwrap_or(theme.button_radius.min(10));
            Some((frame, clip, radius))
        }
        Appearance::DataGrid(grid) => {
            let clip = node.visible?;
            let radius = grid
                .style
                .surface
                .radius
                .unwrap_or(theme.card_radius.min(10));
            Some((node.bounds, clip, radius))
        }
        Appearance::HexView(hex) => {
            let clip = node.visible?;
            let radius = hex
                .style
                .surface
                .radius
                .unwrap_or(theme.card_radius.min(10));
            Some((node.bounds, clip, radius))
        }
        _ => None,
    }
}
impl Ui {
    /// Reserve the local effect slots available after manual painting.
    /// Pass `scene.remaining_accents()` before appending this UI, and update
    /// it when the manual prefix changes. The default is a full scene.
    pub fn set_accent_budget(&mut self, remaining: usize) {
        let slots = remaining.min(crate::Scene::MAX_ACCENTS) as u8;
        if slots != self.motion.accent_budget {
            self.motion.accent_budget = slots;
            self.bind_accents(None);
            self.invalidate();
        }
    }

    pub(super) fn bind_accents(&mut self, previous: Option<&Layout>) {
        use crate::{EffectDiagnostic, EffectLimit, EffectOutcome};
        let capacity = self.motion.accent_budget;
        let mut left = usize::from(capacity);
        self.motion.cards.clear();
        if let Some(log) = &mut self.motion.diagnostics {
            log.clear();
        }
        let mut record = |diag: EffectDiagnostic| {
            let log = self.motion.diagnostics.get_or_insert_with(Vec::new);
            if log.len() < 32 {
                log.push(diag);
            }
        };
        for (i, node) in self.layout.nodes.iter_mut().enumerate() {
            let bounds = match &node.leaf.appearance {
                Appearance::TextInput(field) => field.frame_for(node.bounds, node.leaf.text_style),
                _ => node.bounds,
            };
            let visible = node.visible;
            let disabled = node.leaf.disabled;
            let id = node.leaf.id;
            let Some(a) = decorated_mut(node) else {
                continue;
            };
            if a.invalid > 0 {
                record(EffectDiagnostic {
                    limit: EffectLimit::AccentInvalid,
                    outcome: EffectOutcome::Rejected,
                    requested: u32::from(a.invalid),
                    capacity: 4,
                });
            }
            if a.overflow > 0 {
                record(EffectDiagnostic {
                    limit: EffectLimit::CardAccentLayers,
                    outcome: EffectOutcome::Omitted,
                    requested: 4 + u32::from(a.overflow),
                    capacity: 4,
                });
            }
            let Some(visible_rect) = visible else {
                a.admitted = 0;
                a.visible = 0;
                continue;
            };
            if disabled {
                a.admitted = 0;
                a.visible = 0;
                continue;
            }
            // Cull offscreen/clipped layers BEFORE consuming from the 64-slot scene budget.
            a.visible = 0;
            let mut admitted_count = 0usize;
            let mut omitted_for_budget = 0u32;
            for (idx, x) in a.layers.iter().enumerate() {
                if !accent_reaches(x, bounds, visible_rect) {
                    continue;
                }
                if left > 0 {
                    a.visible |= 1 << idx;
                    admitted_count = idx + 1;
                    left -= 1;
                } else {
                    omitted_for_budget += 1;
                }
            }
            a.admitted = admitted_count;
            if omitted_for_budget > 0 {
                record(EffectDiagnostic {
                    limit: EffectLimit::SceneAccents,
                    outcome: EffectOutcome::Omitted,
                    requested: u32::from(capacity) + omitted_for_budget,
                    capacity: u32::from(capacity),
                });
            }
            if a.visible == 0 {
                continue;
            }
            if let Some(old) = previous
                .and_then(|l| l.nodes.iter().find(|n| n.leaf.id == id))
                .and_then(decorated)
                && old.layers == a.layers
                && old.spring == a.spring
                && old.admitted > 0
            {
                a.pose = old.pose;
            }
            if a.spring.is_some()
                || a.visible_layers().any(|x| {
                    accent_running(x, 0) || follows_pointer(x) || follows_nearby(x).is_some()
                })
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
            let bounds = node.bounds;
            let visible = node.visible;
            let Some(a) = decorated_mut(node) else {
                continue;
            };
            let follows = a.visible_layers().any(follows_pointer);
            let nearby_r = a
                .visible_layers()
                .filter_map(follows_nearby)
                .fold(0.0_f32, f32::max);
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
            let blocked = |x: i32, y: i32| {
                self.open.iter().any(|o| {
                    i < o.first && (o.panel.contains(x, y) || o.owner.role == super::Role::Dialog)
                })
            };
            let point = self
                .cursor
                .filter(|&(x, y)| visible.is_some_and(|v| v.contains(x, y)) && !blocked(x, y));
            let active_point = if nearby_r > 0.0 {
                let reach = nearby_r.ceil() as i32;
                let expanded = crate::core::rect_from_edges(
                    bounds.edges()[0].saturating_sub(reach),
                    bounds.edges()[1].saturating_sub(reach),
                    bounds.edges()[2].saturating_add(reach),
                    bounds.edges()[3].saturating_add(reach),
                );
                self.cursor.filter(|&(x, y)| {
                    visible.is_some() && expanded.contains(x, y) && !blocked(x, y)
                })
            } else {
                point
            };
            if follows || nearby_r > 0.0 {
                let [l, t, r, b] = bounds.edges();
                let local = active_point.map(|(x, y)| {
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
                && let Some(a) = decorated_mut(node)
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
        let Some(a) = decorated(node) else {
            return;
        };
        let Some((bounds, outer, radius)) = accent_geometry(node) else {
            return;
        };
        let theme = node.leaf.theme;
        for (i, layer) in a.layers[..a.admitted].iter().enumerate() {
            if a.visible & (1 << i) == 0 {
                continue;
            }
            if emit_accent(scene, bounds, outer, radius, layer, theme.colors.primary) {
                let paint = scene_paint_mut(scene);
                let cmd = paint.len() - 1;
                if let Paint::Effect {
                    effect: Effect::Accent(field),
                    ..
                } = &mut paint[cmd]
                {
                    a.apply(field, i);
                }
                if a.spring.is_some()
                    || accent_running(layer, 0)
                    || follows_pointer(layer)
                    || follows_nearby(layer).is_some()
                {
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

    #[test]
    fn admission_culls_offscreen_cards_and_reports_bounded_diagnostics() {
        use crate::{EffectLimit, EffectOutcome, Scene};
        let mut ui = Ui::default();
        // 1) Over 4 accents on one card records CardAccentLayers diagnostic cleanly.
        let mut crowded = Card::new("C", Column::nested("c").height(40));
        for _ in 0..6 {
            crowded = crowded.accent(Glow::soft());
        }
        ui.set_view(Column::new("root", Rect::new(0, 0, 200, 100)).card(crowded));
        assert!(ui.effect_diagnostics().iter().any(|d| {
            d.limit == EffectLimit::CardAccentLayers
                && d.outcome == EffectOutcome::Omitted
                && d.capacity == 4
        }));

        // 2) Offscreen/clipped cards must not steal budget from visible cards.
        let mut col = Column::new("many", Rect::new(0, 0, 200, 60)).spacing(0, 0);
        // First 64 cards live inside a zero-height clipped group -> 0 slots consumed!
        let mut hidden = Column::nested("hidden").height(0).spacing(0, 0);
        for k in 0..64u64 {
            hidden = hidden.card(
                Card::new("H", Column::nested("h").keyed(k).height(20)).accent(Electric::border()),
            );
        }
        col = col.column(hidden).card(
            Card::new("Visible", Column::nested("vis").height(40)).accent(Electric::border()),
        );
        ui.set_view(col);
        assert!(ui.effect_diagnostics().is_empty());
        let vis_node = ui
            .layout
            .nodes
            .iter()
            .find(|n| n.leaf.text == "Visible")
            .unwrap();
        assert_eq!(decorated(vis_node).unwrap().admitted, 1);

        // 3) 16, 32, 64 visible cards fit cleanly; 68 visible cards record SceneAccents overflow.
        for count in [16usize, 32, 64, 68] {
            let mut root = Column::new("grid", Rect::new(0, 0, 400, 2000)).spacing(0, 0);
            for k in 0..count as u64 {
                root = root.card(
                    Card::new("Tile", Column::nested("tile").keyed(k).height(16))
                        .accent(Glow::soft()),
                );
            }
            ui.set_view(root);
            let overflowed = ui
                .effect_diagnostics()
                .iter()
                .any(|d| d.limit == EffectLimit::SceneAccents);
            assert_eq!(overflowed, count > Scene::MAX_ACCENTS);
        }

        // 4) Manual Scene::accent shares the exact 64-slot budget and reports overflow.
        let mut scene = Scene::default();
        let b = Rect::new(0, 0, 40, 40);
        for _ in 0..64 {
            assert!(scene.accent(b, b, 6, Glow::soft()));
        }
        assert_eq!(scene.remaining_accents(), 0);
        ui.set_view(view(Electric::charged().animate(1.), false));
        assert!(ui.next_frame().is_some());
        ui.set_accent_budget(scene.remaining_accents());
        assert_eq!(ui.next_frame(), None);
        assert_eq!(ui.effect_diagnostics()[0].capacity, 0);
        ui.set_accent_budget(1);
        assert!(ui.effect_diagnostics().is_empty());
        assert!(ui.next_frame().is_some());
        assert!(!scene.accent(b, b, 6, Glow::soft()));
        assert!(scene.effect_diagnostics().iter().any(|d| {
            d.limit == EffectLimit::SceneAccents && d.outcome == EffectOutcome::Omitted
        }));
    }
}
