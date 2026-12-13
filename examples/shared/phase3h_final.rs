//! Deterministic Phase 3H final fixtures: multiline text/IME/redaction, nested rich overlays, and scrollable menus.
use super::SCREEN;
use lutara::*;
use std::io;

fn text_view(theme: Theme) -> Column {
    let notes = "The office flag banner renders ligatures cleanly across wrapped lines.\n\
                 Testing combining marks in cafe\u{0301} and multiline viewport scroll.\n\
                 Active composition shows an underline at the insertion point: ";
    Column::new("text-screen", SCREEN)
        .theme(theme)
        .spacing(28, 0)
        .align(Align::Center)
        .column(
            Column::nested("editor-card")
                .spacing(0, 14)
                .label(Label::themed("title", "Multiline editing and IME").tone(LabelTone::Heading))
                .label(
                    Label::themed(
                        "subtitle",
                        "Wrapped caret affinity, ligatures, preedit underline, and masked passwords.",
                    )
                    .tone(LabelTone::Muted)
                    .wrap(),
                )
                .separator(Separator::new("top-rule"))
                .text_area(TextArea::new("notes", "Release notes", notes, 6))
                .password_input(PasswordInput::new(
                    "token",
                    "Signing token",
                    "secret-sentinel-token",
                ))
                .separator(Separator::new("bottom-rule"))
                .label(
                    Label::themed(
                        "note",
                        "Cleartext passwords stay excluded from semantic snapshots and IME candidate rects.",
                    )
                    .tone(LabelTone::Caption)
                    .wrap(),
                ),
        )
        .width(Width::Fixed(468))
}

fn nested_overlay_view(theme: Theme) -> Column {
    Column::new("overlay-screen", SCREEN)
        .theme(theme)
        .spacing(28, 0)
        .align(Align::Center)
        .column(
            Column::nested("settings")
                .spacing(0, 14)
                .label(Label::themed("title", "Workspace preferences").tone(LabelTone::Heading))
                .label(
                    Label::themed(
                        "subtitle",
                        "Modal rich dialog with a nested select menu stacked above it.",
                    )
                    .tone(LabelTone::Muted)
                    .wrap(),
                )
                .separator(Separator::new("rule"))
                .overlay(
                    Overlay::dialog("prefs", "Open preferences", "Profile defaults")
                        .content(|| {
                            Column::nested("dlg-body")
                                .spacing(6, 10)
                                .text_input(TextInput::new(
                                    "profile",
                                    "Profile name",
                                    "Studio Desk",
                                ))
                                .checkbox(Checkbox::new("accel", "Hardware acceleration", true))
                                .overlay(
                                    Overlay::select("preset", "Audio preset", Some(2))
                                        .option(MenuItem::new(1, "Balanced"))
                                        .option(MenuItem::new(2, "Studio"))
                                        .option(MenuItem::new(3, "Quiet")),
                                )
                        })
                        .option(MenuItem::new(10, "Cancel"))
                        .option(MenuItem::new(11, "Save changes")),
                ),
        )
        .width(Width::Fixed(468))
}

fn scrollable_menu_view(theme: Theme) -> Column {
    let mut select = Overlay::select("tz", "Region timezone", Some(1));
    for i in 1..=24u64 {
        let region = match i % 4 {
            0 => "Asia/Jakarta",
            1 => "Europe/Berlin",
            2 => "America/Chicago",
            _ => "Pacific/Auckland",
        };
        select = select.option(MenuItem::new(i, format!("{i:02}. {region}")));
    }
    Column::new("scroll-menu-screen", SCREEN)
        .theme(theme)
        .spacing(28, 0)
        .align(Align::Center)
        .column(
            Column::nested("region-box")
                .spacing(0, 14)
                .label(Label::themed("title", "Oversized scrollable menu").tone(LabelTone::Heading))
                .label(
                    Label::themed(
                        "subtitle",
                        "Twenty-four options bounded inside the viewport with keyboard reveal and scroll.",
                    )
                    .tone(LabelTone::Muted)
                    .wrap(),
                )
                .separator(Separator::new("rule"))
                .overlay(select),
        )
        .width(Width::Fixed(468))
}

pub(super) fn capture(
    text: &mut TextEngine,
    paint: &mut impl FnMut(&str, &Scene, bool) -> io::Result<()>,
) -> io::Result<()> {
    let light = Theme::light().accent(Color::rgb(0, 100, 90), Color::rgb(255, 255, 255));
    let dark = Theme::dark().accent(Color::rgb(94, 224, 193), Color::rgb(12, 36, 32));

    // 1. Light wrapped TextArea with active IME preedit underline and masked PasswordInput.
    let mut ui = Ui::default();
    ui.set_measured_view(text_view(light), text);
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    ui.dispatch(Input::PreeditRange {
        text: "nihon",
        cursor: Some((0, 5)),
    });
    assert!(ui.ime_cursor_area().is_some());
    assert!(
        !ui.export_hierarchy()
            .to_text()
            .contains("secret-sentinel-token")
    );
    let mut scene = Scene::default();
    scene.rect(SCREEN, SCREEN, light.colors.background);
    text.append_ui(&mut scene, &ui)?;
    paint("text-ime-light", &scene, true)?;

    // 2. Dark rich modal Dialog with nested Select open on top (stack depth 2).
    let mut ui = Ui::default();
    ui.set_measured_view(nested_overlay_view(dark), text);
    let dlg = ui
        .semantics()
        .find(|n| n.role == Role::Dialog)
        .unwrap()
        .target;
    ui.perform(dlg, Action::Activate);
    let sel = ui
        .semantics()
        .find(|n| n.role == Role::Select)
        .unwrap()
        .target;
    ui.perform(sel, Action::Activate);
    let tree = ui.export_hierarchy();
    assert_eq!(tree.overlays.len(), 2);
    assert!(tree.overlays[0].modal && !tree.overlays[1].modal);
    let mut scene = Scene::default();
    scene.rect(SCREEN, SCREEN, dark.colors.background);
    text.append_ui(&mut scene, &ui)?;
    paint("overlay-nested-dark", &scene, true)?;

    // 3. Light oversized 24-item scrollable menu navigated to the end, plus unchanged repeat frame.
    let mut ui = Ui::default();
    ui.set_measured_view(scrollable_menu_view(light), text);
    let tz = ui
        .semantics()
        .find(|n| n.role == Role::Select)
        .unwrap()
        .target;
    ui.perform(tz, Action::Activate);
    ui.dispatch(Input::Key(Key::End, KeyState::Down));
    ui.dispatch(Input::Key(Key::ArrowUp, KeyState::Down));
    let tree = ui.export_hierarchy();
    assert_eq!(tree.overlays.len(), 1);
    assert!(tree.overlays[0].max_scroll > 0 && tree.overlays[0].scroll > 0);
    let mut scene = Scene::default();
    scene.rect(SCREEN, SCREEN, light.colors.background);
    text.append_ui(&mut scene, &ui)?;
    paint("overlay-scroll-light", &scene, true)?;
    paint("overlay-scroll-repeat", &scene, false)
}
