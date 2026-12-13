//! Fixed-extent recording table demonstrating keyboard navigation and automatic focus reveal.
use super::SCREEN;
use lutara::*;
use std::io;

const TOTAL: usize = 1_000_000;
const TRACKS: [&str; 9] = [
    "Hujan di Solo",
    "Pagi di Borobudur",
    "Angin Merapi",
    "Pelabuhan Sunda",
    "Pasar Beringharjo",
    "Sore di Toba",
    "Pantai Parangtritis",
    "Lembah Baliem",
    "Danau Kelimutu",
];

fn view(theme: Theme, offset: i32, selected: Option<u64>, active_row: usize) -> Column {
    let heading = Column::nested("heading")
        .spacing(0, 6)
        .row(
            Row::new("title")
                .align(Align::Center)
                .spacing(0, 12)
                .label(Label::themed("heading", "Field recordings").tone(LabelTone::Heading))
                .width(Width::Content)
                .badge(Badge::new("total", "1,000,000 rows").width(116))
                .width(Width::Content),
        )
        .width(Width::Content)
        .label(
            Label::themed(
                "hint",
                "Use arrows, Page Up/Down, Home, and End to reveal records.",
            )
            .tone(LabelTone::Muted)
            .wrap(),
        );

    let header = Row::new("columns")
        .spacing(6, 10)
        .label(Label::themed("no", "No.").tone(LabelTone::Caption))
        .width(Width::Fixed(72))
        .label(Label::themed("name", "Recording").tone(LabelTone::Caption))
        .label(Label::themed("len", "Length").tone(LabelTone::Caption))
        .width(Width::Fixed(64));

    let table = List::new("recordings", "Field recordings", 320, TOTAL, 40, offset)
        .selected(selected)
        .header(header)
        .table(|i| {
            let unavailable = i == 7;
            let tone = if unavailable {
                LabelTone::Muted
            } else {
                LabelTone::Body
            };
            let title = if unavailable {
                format!("{} (offline)", TRACKS[i % TRACKS.len()])
            } else {
                TRACKS[i % TRACKS.len()].to_string()
            };
            Row::new("track")
                .keyed(i as u64 + 1)
                .disabled(unavailable)
                .spacing(6, 10)
                .align(Align::Center)
                .label(Label::themed("no", format!("{:07}", i + 1)).tone(LabelTone::Muted))
                .width(Width::Fixed(72))
                .label(Label::themed("name", title).tone(tone))
                .label(
                    Label::themed("len", format!("{}:{:02}", i % 5 + 1, (i * 19 + 7) % 60))
                        .tone(LabelTone::Muted),
                )
                .width(Width::Fixed(64))
        });

    let footer = Row::new("status")
        .spacing(0, 8)
        .label(Label::themed("active", "Focused record").tone(LabelTone::Muted))
        .label(Label::themed(
            "index",
            format!("{} of 1,000,000", active_row + 1),
        ))
        .width(Width::Content);

    Column::new("screen", SCREEN)
        .theme(theme)
        .spacing(28, 0)
        .align(Align::Center)
        .column(
            Column::nested("collection")
                .spacing(0, 14)
                .column(heading)
                .separator(Separator::new("rule"))
                .scroll_area(table)
                .separator(Separator::new("bottom"))
                .row(footer),
        )
        .width(Width::Fixed(468))
}

pub(super) fn capture(
    text: &mut TextEngine,
    paint: &mut impl FnMut(&str, &Scene, bool) -> io::Result<()>,
) -> io::Result<()> {
    let light = Theme::light().accent(Color::rgb(0, 100, 90), Color::rgb(255, 255, 255));
    let dark = Theme::dark().accent(Color::rgb(94, 224, 193), Color::rgb(12, 36, 32));
    let mut ui = Ui::default();
    let mut offset = 0;
    let mut selected = Some(1u64);
    let mut active_row = 0usize;

    // Light capture: start at row 0, PageDown reveals unmounted row 8, then ArrowDown reveals row 9.
    ui.set_measured_view(view(light, offset, selected, active_row), text);
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    for step in [Key::PageDown, Key::ArrowDown] {
        if let Some(id) = ui.dispatch(Input::Key(step, KeyState::Down))
            && let Some(next) = ui.scroll_change(id)
        {
            let nav = ui.collection_navigation(id).unwrap();
            offset = next;
            active_row = nav.target_row;
            ui.set_measured_view(view(light, offset, selected, active_row), text);
        }
    }
    assert_eq!(active_row, 9);
    assert!(
        ui.semantics()
            .any(|n| n.role == Role::Row && n.focused && n.id.item() == Some(10))
    );
    assert!(ui.take_redraw());
    let mut scene = Scene::default();
    scene.rect(SCREEN, SCREEN, light.colors.background);
    text.append_ui(&mut scene, &ui)?;
    paint("collection-light", &scene, true)?;

    // Dark capture: End jumps across ~1M unmounted rows to the final record (1,000,000) and activates it.
    let id = ui.dispatch(Input::Key(Key::End, KeyState::Down)).unwrap();
    let nav = ui.collection_navigation(id).unwrap();
    assert_eq!(nav.target_row, TOTAL - 1);
    offset = ui.scroll_change(id).unwrap();
    active_row = nav.target_row;
    ui.set_measured_view(view(dark, offset, selected, active_row), text);
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    let activated = ui.dispatch(Input::Key(Key::Enter, KeyState::Up)).unwrap();
    selected = activated.item();
    assert_eq!(selected, Some(TOTAL as u64));
    ui.set_measured_view(view(dark, offset, selected, active_row), text);
    assert!(ui.semantics().any(|n| {
        n.role == Role::Row
            && n.focused
            && n.selected == Some(true)
            && n.id.item() == Some(TOTAL as u64)
    }));
    assert!(ui.take_redraw());
    let mut scene = Scene::default();
    scene.rect(SCREEN, SCREEN, dark.colors.background);
    text.append_ui(&mut scene, &ui)?;
    paint("collection-dark", &scene, true)?;
    paint("collection-repeat", &scene, false)
}
