//! Progressive 3-level customization example (logic-only, GPU-free).
//! Demonstrates: Level 1 defaults, Level 2 theme/tokens/overrides, Level 3 materials,
//! glass, electric effects, combined composition, generalized motion, and diagnostics.
use std::time::Duration;

use lutara::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle, Color,
    Column, Easing, Electric, FlutedGlass, Glow, Input, Key, KeyState, Label, LabelTone, Light,
    LiquidGlass, Material, Mesh, Rect, Row, Scene, Spring, Switch, Theme, Ui, Width,
};

fn build_workspace(dark: bool, active: bool) -> Column {
    // Level 2: Custom application theme with semantic tokens and radius hierarchy.
    let app_theme = (if dark { Theme::dark() } else { Theme::light() })
        .accent(Color::rgb(16, 118, 110), Color::rgb(250, 252, 252))
        .compact()
        .radii(8, 14, 12);

    // Scoped subtree theme override for a high-contrast accent card.
    let studio_theme = Theme::dark()
        .surfaces(
            Color::rgb(12, 16, 24),
            Color::rgb(20, 26, 38),
            Color::rgb(28, 36, 52),
        )
        .accent(Color::rgb(56, 189, 248), Color::rgb(12, 16, 24));

    let ordinary_card = Card::new(
        "Minimal controls",
        Column::nested("ordinary")
            .label(Label::themed("h1", "Default surface").tone(LabelTone::Subheading))
            .row(
                Row::new("actions")
                    .button(
                        Button::themed("save", "Save")
                            .state_fills(Color::rgb(13, 99, 91), Color::rgb(9, 78, 72))
                            .size(ButtonSize::Compact),
                    )
                    .width(Width::Content)
                    .button(
                        Button::themed("cancel", "Cancel")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Compact),
                    )
                    .width(Width::Content)
                    .button(
                        Button::themed("delete", "Delete")
                            .variant(ButtonVariant::Destructive)
                            .style(ButtonStyle::new().radius(12)),
                    )
                    .width(Width::Content),
            )
            .row(
                Row::new("badges")
                    .badge(Badge::new("ok", "Ready").variant(BadgeVariant::Success))
                    .badge(Badge::new("warn", "Review").variant(BadgeVariant::Warning)),
            )
            .switch(Switch::new("live", "Active motion", active)),
    )
    .style(CardStyle::new().elevation(6));

    let glass_card = Card::new(
        "Optical studio",
        Column::nested("optical")
            .theme(studio_theme)
            .label(Label::themed("title", "Selat Sunda").tone(LabelTone::Subheading))
            .label(
                Label::themed("note", "Clear liquid glass + rim + charged electric")
                    .tone(LabelTone::Muted),
            )
            .button(Button::themed("play", "Preview").variant(ButtonVariant::Outline)),
    )
    .liquid_glass(LiquidGlass::clear().dispersion(12).magnification(105))
    .accent(Light::rim(-0.6, -0.8).color(Color::rgb(220, 245, 255)))
    .accent(
        Electric::charged()
            .detail(0.7)
            .fork_energy(0.6)
            .animate(if active { 2.0 } else { 0.0 }),
    )
    .spring(Spring::new(420.0, 0.78));

    let material_card = Card::new(
        "Procedural materials",
        Column::nested("materials")
            .label(Label::themed("mat", "Anodized gold + frosted fluted").tone(LabelTone::Body)),
    )
    .fluted_glass(FlutedGlass::reeded().angle(12))
    .accent(Material::gold().border(3.0).iridescence(0.25))
    .accent(
        Glow::aura(Color::rgb(245, 158, 11))
            .third(Color::rgb(56, 189, 248))
            .animate(if active { 0.4 } else { 0.0 }),
    )
    .foreground_blur(0);

    Column::new("root", Rect::new(0, 0, 720, 480))
        .theme(app_theme)
        .spacing(16, 12)
        .label(Label::themed("app", "Lutara Customization").tone(LabelTone::Heading))
        .card(ordinary_card)
        .row(Row::new("showcase").card(glass_card).card(material_card))
}

fn main() {
    let mut ui = Ui::default();
    ui.set_transitions(true);
    ui.set_transition_duration(140);
    ui.set_transition_easing(Easing::EaseOut);
    ui.set_view(build_workspace(false, false));

    // Tree-first semantic inspection works completely GPU-free.
    let tree = ui.export_hierarchy();
    assert!(!tree.roots.is_empty());
    assert!(ui.effect_diagnostics().is_empty());
    assert_eq!(ui.next_frame(), None);

    // Activate motion and step deterministically through transitions.
    ui.set_view(build_workspace(true, true));
    assert!(ui.next_frame().is_some());
    ui.advance_motion(Duration::from_millis(80));
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));

    // Level 3: Low-level backend-neutral Scene composition with flexible OKLab mesh.
    let mut scene = Scene::default();
    let frame = Rect::new(0, 0, 720, 480);
    let mesh = Mesh::points(&[
        ([0.1, 0.1], Color::rgb(15, 23, 42)),
        ([0.85, 0.2], Color::rgb(29, 78, 216)),
        ([0.5, 0.9], Color::rgb(16, 118, 110)),
    ])
    .expect("valid 3-point OKLab mesh")
    .warp(0.45)
    .grain(0.03, 1.0, 42);
    assert!(scene.accent(frame, frame, 0, mesh));
    ui.set_accent_budget(scene.remaining_accents());
    assert!(scene.effect_diagnostics().is_empty());

    println!(
        "customize ok: semantic_nodes={} scene_accents={} diagnostics={}",
        tree.node_count(),
        scene.accent_count(),
        ui.effect_diagnostics().len() + scene.effect_diagnostics().len()
    );
}
