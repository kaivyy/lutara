//! The same export settings at two widths. Only the outer constraint changes.
use super::SCREEN;
use lutara::*;
use std::io;

fn view(theme: Theme, width: u16, normalize: bool) -> Column {
    let heading = Column::nested("heading")
        .spacing(0, 6)
        .row(
            Row::new("title")
                .align(Align::Center)
                .spacing(0, 12)
                .label(Label::themed("heading", "Export audio").tone(LabelTone::Heading))
                .width(Width::Content)
                .badge(Badge::new("count", "6 tracks").width(72))
                .width(Width::Content),
        )
        .width(Width::Content)
        .label(
            Label::themed(
                "description",
                "Save a lossless copy of your field recordings. The originals stay in the library.",
            )
            .tone(LabelTone::Muted)
            .wrap(),
        );
    let form = Column::nested("settings")
        .spacing(0, 16)
        .text_input(TextInput::new("folder", "Destination", "Recordings / Java"))
        .row(
            Row::new("audio")
                .spacing(0, 12)
                .wrap()
                .overlay(
                    Overlay::select("format", "Format", Some(1))
                        .option(MenuItem::new(1, "FLAC"))
                        .option(MenuItem::new(2, "WAV")),
                )
                .width(Width::flex(150))
                .overlay(
                    Overlay::select("rate", "Sample rate", Some(48))
                        .option(MenuItem::new(48, "48 kHz"))
                        .option(MenuItem::new(96, "96 kHz")),
                )
                .width(Width::flex(164)),
        )
        .switch(Switch::new("normalize", "Normalize volume", normalize))
        .separator(Separator::new("rule"))
        .row(
            Row::new("summary")
                .spacing(0, 8)
                .label(Label::themed("duration", "Total duration").tone(LabelTone::Muted))
                .label(Label::themed("length", "24 min 16 sec"))
                .width(Width::Content),
        )
        .row(
            Row::new("estimate")
                .spacing(0, 8)
                .label(Label::themed("size", "Estimated size").tone(LabelTone::Muted))
                .label(Label::themed("amount", "148 MB"))
                .width(Width::Content),
        );
    let footer = Row::new("actions")
        .spacing(0, 12)
        .justify(Justify::End)
        .button(Button::themed("cancel", "Cancel").variant(ButtonVariant::Outline))
        .width(Width::Content)
        .button(Button::themed("save", "Export tracks"))
        .width(Width::Content);
    Column::new("screen", SCREEN)
        .theme(theme)
        .spacing(28, 0)
        .align(Align::Center)
        .column(
            Column::nested("export")
                .flex_height(0, 600)
                .spacing(0, 24)
                .column(heading)
                .column(form.flex_height(0, 460))
                .row(footer),
        )
        .width(Width::Fixed(width))
}

pub(super) fn capture(
    text: &mut TextEngine,
    paint: &mut impl FnMut(&str, &Scene, bool) -> io::Result<()>,
) -> io::Result<()> {
    let mut ui = Ui::default();
    for (name, theme, width) in [
        (
            "reflow-wide",
            Theme::light().accent(Color::rgb(0, 100, 90), Color::rgb(255, 255, 255)),
            456,
        ),
        (
            "reflow-narrow",
            Theme::dark().accent(Color::rgb(94, 224, 193), Color::rgb(12, 36, 32)),
            300,
        ),
    ] {
        ui.set_measured_view(view(theme, width, false), text);
        let trigger = ui
            .semantics()
            .find(|n| n.role == Role::Switch)
            .unwrap()
            .target;
        let id = ui.perform(trigger, Action::Activate).unwrap();
        let value = ui.switch_change(id).unwrap();
        assert!(value);
        ui.set_measured_view(view(theme, width, value), text);
        assert!(ui.semantics().all(|n| n.bounds == n.layout_bounds));
        assert!(
            ui.semantics()
                .any(|n| n.id == id && n.focused && n.checked == Some(true))
        );
        let mut scene = Scene::default();
        scene.rect(SCREEN, SCREEN, theme.colors.background);
        text.append_ui(&mut scene, &ui)?;
        paint(name, &scene, true)?;
        if width == 300 {
            paint("reflow-repeat", &scene, false)?;
        }
    }
    Ok(())
}
