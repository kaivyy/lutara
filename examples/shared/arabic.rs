//! Shared external-fixture Arabic fallback scene reused by CPU and Vulkan offscreen tests.
//! Loads `NotoSansArabic-vf.ttf` lazily at runtime from `research/fixtures/arabic-font/`
//! so default Lutara binaries never embed multilingual font assets.
#![allow(dead_code)]

use std::io;
use std::path::Path;

use lutara::{
    Card, Column, Input, Key, KeyState, Label, LabelTone, PasswordInput, Rect, Row, Scene,
    TextArea, TextEngine, TextInput, Theme, Ui, Width,
};

pub const WIDTH: u32 = 620;
pub const PRIOR_HEIGHT: i32 = 460;
pub const HEIGHT: u32 = 500;

pub fn text_engine() -> io::Result<(TextEngine, usize)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ibm = std::fs::read(
        root.join("research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
    )?;
    let arabic = std::fs::read(root.join("research/fixtures/arabic-font/NotoSansArabic-vf.ttf"))?;
    let arabic_bytes = arabic.len();
    let engine = TextEngine::with_fallbacks(&ibm, "IBM Plex Sans", &[&arabic])?;
    Ok((engine, arabic_bytes))
}

pub fn build(theme: Theme, height: i32, title: &str, notes: &str) -> Column {
    // Preserve the original 32 px heading so the 460 px clipping probe and
    // the fitted 500 px view keep testing the same geometry across themes.
    let mut theme = theme;
    theme.typography.heading = 32;
    Column::new("arabic", Rect::new(0, 0, WIDTH as i32, height))
        .theme(theme)
        .spacing(20, 12)
        .label(Label::themed("head", "الواجهة العربية الحديثة").tone(LabelTone::Heading))
        .label(
            Label::themed("mixed", "Lutara 2026 — مرحبا 1234 — نظام العرض السريع")
                .tone(LabelTone::Body),
        )
        .card(Card::new(
            "Arabic Shaping",
            Column::nested("shaping")
                .spacing(14, 10)
                .row(
                    Row::new("forms")
                        .spacing(0, 12)
                        .label(Label::themed("join", "الترابط: لا · سلام · مرحبا"))
                        .width(Width::flex(180))
                        .label(Label::themed("marks", "التشكيل: مَرْحَبًا بِالْعَالَمِ"))
                        .width(Width::flex(180)),
                )
                .text_input(TextInput::new("field", "العنوان / Title", title))
                .text_area(TextArea::new("notes", "ملاحظات / Wrapped BiDi", notes, 3))
                .password_input(PasswordInput::new("secret", "كلمة المرور", "كلمةالسر123")),
        ))
}

pub struct ArabicFixtureResult {
    pub light: Scene,
    pub dark: Scene,
    pub prior_card_layout_bottom: i32,
    pub prior_card_visible_bottom: i32,
    pub fitted_card_layout_bottom: i32,
    pub fitted_card_visible_bottom: i32,
}

pub fn prepare_scenes(text: &mut TextEngine) -> io::Result<ArabicFixtureResult> {
    let press = |ui: &mut Ui, key: Key| ui.dispatch(Input::Key(key, KeyState::Down));

    // Confirm Hebrew & CJK still fail strict rendering without their respective fallback fonts.
    for (name, sample) in [("hebrew", "שלום"), ("cjk", "日本語")] {
        let mut ui = Ui::default();
        ui.set_measured_view(
            Column::new("miss", Rect::new(0, 0, 200, 60)).label(Label::themed("m", sample)),
            text,
        );
        let mut s = Scene::default();
        assert!(
            text.append_ui(&mut s, &ui).is_err(),
            "expected missing-glyph error for {name}"
        );
    }

    let mut title = String::from("مرحبا Lutara 42");
    let notes = "هذا نص عربي متصل مع كلمات Latin 2026 واختبار الالتفاف التلقائي للأسطر في محرر النصوص المتعدد.";

    // Measure Card bounds at the prior 460px height vs the fitted 500px height.
    let mut probe = Ui::default();
    probe.set_measured_view(build(Theme::light(), PRIOR_HEIGHT, &title, notes), text);
    let prior_card = probe
        .semantics()
        .find(|n| n.id.role() == lutara::Role::Card)
        .expect("card at 460px");
    let prior_card_layout_bottom = prior_card.layout_bounds.edges()[3];
    let prior_card_visible_bottom = prior_card.bounds.edges()[3];

    let mut ui = Ui::default();
    ui.set_measured_view(build(Theme::light(), HEIGHT as i32, &title, notes), text);
    let fitted_card = ui
        .semantics()
        .find(|n| n.id.role() == lutara::Role::Card)
        .expect("card at 500px");
    let fitted_card_layout_bottom = fitted_card.layout_bounds.edges()[3];
    let fitted_card_visible_bottom = fitted_card.bounds.edges()[3];

    // Exercise caret movement, Shift selection, Copy, logical Home/End, and Arabic text edit.
    press(&mut ui, Key::Tab);
    let field_id = ui
        .semantics()
        .find(|n| n.focused)
        .expect("focused Arabic TextInput")
        .id;
    press(&mut ui, Key::Home);
    assert_eq!(
        ui.semantics()
            .find(|n| n.id == field_id)
            .unwrap()
            .editable
            .and_then(|e| e.caret),
        Some(0)
    );
    press(&mut ui, Key::End);
    assert_eq!(
        ui.semantics()
            .find(|n| n.id == field_id)
            .unwrap()
            .editable
            .and_then(|e| e.caret),
        Some(title.len())
    );
    press(&mut ui, Key::ArrowLeft);
    ui.dispatch(Input::Shift(Key::ArrowLeft));
    ui.dispatch(Input::Shift(Key::ArrowLeft));
    press(&mut ui, Key::Copy);
    let copied = ui.take_copy().expect("copied Arabic/mixed selection");
    assert!(!copied.is_empty());

    press(&mut ui, Key::End);
    let edit_id = ui.dispatch(Input::Text(" سلام")).expect("Arabic text edit");
    assert_eq!(edit_id, field_id);
    title = ui.take_text_change(edit_id).unwrap().value;
    assert_eq!(title, "مرحبا Lutara 42 سلام");
    ui.set_measured_view(build(Theme::light(), HEIGHT as i32, &title, notes), text);

    // Verify PasswordInput redacts Arabic secret across semantics, hierarchy, and Copy/Cut.
    press(&mut ui, Key::Tab); // TextArea
    press(&mut ui, Key::Tab); // PasswordInput
    press(&mut ui, Key::SelectAll);
    press(&mut ui, Key::Copy);
    assert!(ui.take_copy().is_none());
    press(&mut ui, Key::Cut);
    assert!(ui.take_copy().is_none());
    assert!(!ui.export_hierarchy().to_text().contains("كلمةالسر123"));

    // Focus back to TextInput for deterministic light/dark scenes.
    press(&mut ui, Key::Tab);
    let viewport = Rect::new(0, 0, WIDTH as i32, HEIGHT as i32);

    ui.set_measured_view(build(Theme::light(), HEIGHT as i32, &title, notes), text);
    let mut light = Scene::default();
    light.rect(viewport, viewport, Theme::light().colors.background);
    text.append_ui(&mut light, &ui)?;

    ui.set_measured_view(build(Theme::dark(), HEIGHT as i32, &title, notes), text);
    let mut dark = Scene::default();
    dark.rect(viewport, viewport, Theme::dark().colors.background);
    text.append_ui(&mut dark, &ui)?;

    Ok(ArabicFixtureResult {
        light,
        dark,
        prior_card_layout_bottom,
        prior_card_visible_bottom,
        fitted_card_layout_bottom,
        fitted_card_visible_bottom,
    })
}
