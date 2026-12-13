//! A recording archive. Generate only the rows that intersect the track list.
use super::SCREEN;
use lutara::*;
use std::io;

fn view(theme: Theme, width: i32, offset: i32) -> Column {
    let tracks = [
        "Hujan di Solo",
        "São Paulo",
        "Brume du matin",
        "Алтай",
        "Καβάλα",
        "Kota lama",
        "Café de nuit",
    ];
    let table = List::new(
        "tracks",
        "Recordings",
        if width < 360 { 152 } else { 190 },
        1_000_000,
        38,
        offset,
    )
    .table(|i| {
        Row::new("track")
            .keyed(i as u64)
            .spacing(0, 10)
            .align(Align::Center)
            .label(Label::themed("id", format!("{:04}", i + 1)).tone(LabelTone::Muted))
            .width(Width::Fixed(52))
            .label(Label::themed("title", tracks[i % tracks.len()]))
            .label(
                Label::themed("time", format!("{}:{:02}", i % 4 + 1, i * 17 % 60))
                    .tone(LabelTone::Muted),
            )
            .width(Width::Fixed(50))
    });
    let body = Column::nested("archive")
        .theme(theme)
        .spacing(0, if width < 360 { 8 } else { 12 })
        .label(Label::themed("title", "Field recordings").tone(LabelTone::Heading))
        .text_area(TextArea::new(
            "note",
            "Collection notes",
            "Ambience from Central Java.\nSolo, Semarang and Yogyakarta.",
            2,
        ))
        .row(
            Row::new("details")
                .wrap()
                .spacing(0, 12)
                .numeric_input(NumericInput::new("volume", "Volume", 4, 1..=99))
                .width(Width::flex(160))
                .password_input(PasswordInput::new("code", "Access code", "example"))
                .width(Width::flex(170)),
        )
        .label(Label::themed("files", "Recordings").tone(LabelTone::Muted))
        .separator(Separator::new("rule"))
        .scroll_area(table)
        .separator(Separator::new("bottom"))
        .overlay(
            Overlay::select("format", "Audio format", Some(1))
                .option(MenuItem::new(1, "WAV"))
                .option(MenuItem::new(2, "AIFF").disabled(true))
                .option(MenuItem::new(3, "FLAC")),
        )
        .overlay(
            Overlay::dialog("clear", "Clear notes", "Clear collection notes?")
                .option(MenuItem::new(1, "Keep notes"))
                .option(MenuItem::new(2, "Clear")),
        );
    Column::new("screen", SCREEN)
        .spacing(if width < 360 { 16 } else { 26 }, 0)
        .align(Align::Center)
        .column(body)
        .width(Width::Fixed(width as u16))
}
pub(super) fn capture(
    text: &mut TextEngine,
    paint: &mut impl FnMut(&str, &Scene, bool) -> io::Result<()>,
) -> io::Result<()> {
    let light = Theme::light().accent(Color::rgb(67, 56, 202), Color::rgb(255, 255, 255));
    let dark = Theme::dark().accent(Color::rgb(165, 180, 252), Color::rgb(24, 24, 60));
    let mut ui = Ui::default();
    let mut offset = 0;
    for (name, theme, w) in [
        ("archive-light", light, 448),
        ("archive-narrow", light, 312),
        ("archive-dark", dark, 448),
        ("archive-menu", dark, 448),
        ("archive-dialog", light, 448),
    ] {
        ui.set_measured_view(view(theme, w, offset), text);
        let target = |ui: &Ui, role| ui.semantics().find(|n| n.role == role).unwrap().target;
        match name {
            "archive-light" => {
                ui.perform(target(&ui, Role::TextArea), Action::Focus);
                ui.dispatch(Input::Key(Key::Home, KeyState::Down));
                for _ in 0..4 {
                    ui.dispatch(Input::Shift(Key::ArrowRight));
                }
            }
            "archive-narrow" => {
                ui.perform(target(&ui, Role::NumericInput), Action::Focus);
            }
            "archive-dark" => {
                let table = target(&ui, Role::Table);
                ui.perform(table, Action::Focus);
                let [x, y, _, _] = ui
                    .semantics()
                    .find(|n| n.target == table)
                    .unwrap()
                    .bounds
                    .edges();
                let id = ui.dispatch(Input::Wheel { x, y, delta: 38 }).unwrap();
                offset = ui.scroll_change(id).unwrap();
                ui.set_measured_view(view(theme, w, offset), text);
            }
            "archive-menu" => {
                ui.perform(target(&ui, Role::Select), Action::Activate);
                ui.dispatch(Input::Key(Key::ArrowDown, KeyState::Down));
            }
            _ => {
                ui.dispatch(Input::Key(Key::Escape, KeyState::Down));
                ui.perform(target(&ui, Role::Dialog), Action::Activate);
            }
        }
        assert!(ui.take_redraw());
        let mut scene = Scene::default();
        scene.rect(SCREEN, SCREEN, theme.colors.background);
        text.append_ui(&mut scene, &ui)?;
        paint(name, &scene, true)?;
        if name == "archive-menu" {
            paint("archive-repeat", &scene, false)?;
        }
    }
    Ok(())
}
