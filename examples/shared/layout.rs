//! The nested preferences layout uses the ordinary dispatcher and scene path.
use std::io;

use lutara::{
    Button, ButtonVariant, Checkbox, Color, Column, ElementId, Input, Key, KeyState, Label,
    LabelTone, RadioGroup, RadioOption, Rect, Row, Scene, Slider, Switch, TextEngine, TextInput,
    Theme, Ui,
};

use super::SCREEN;

pub(super) fn capture(
    text: &mut TextEngine,
    paint: &mut impl FnMut(&str, &Scene, bool) -> io::Result<()>,
) -> io::Result<()> {
    let mut ui = Ui::default();
    let light = Theme::light().accent(Color::rgb(67, 56, 202), Color::rgb(255, 255, 255));
    let dark = Theme::dark().accent(Color::rgb(165, 180, 252), Color::rgb(24, 24, 60));
    let updates = ElementId::checkbox("messages", "updates");
    let apply = ElementId::button("actions", "apply");
    view(&mut ui, light, false, None, None);
    assert!(ui.take_redraw());
    let initial = scene(&ui, text, light, false, false)?;
    paint("layout-light", &initial, true)?;
    paint("layout-repeat", &initial, false)?;

    assert_eq!(ui.dispatch(Input::Key(Key::Tab, KeyState::Down)), None);
    assert!(
        ui.semantics()
            .any(|node| node.id == updates && node.focused)
    );
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Down)), None);
    let change = ui.dispatch(Input::Key(Key::Space, KeyState::Up)).unwrap();
    assert_eq!(change, updates);
    let checked = ui.checkbox_change(change).unwrap();
    assert!(checked);
    view(&mut ui, dark, checked, None, None);
    assert!(ui.take_redraw());
    assert!(
        ui.semantics()
            .any(|node| node.id == updates && node.focused && node.checked == Some(true))
    );
    paint("layout-dark", &scene(&ui, text, dark, false, false)?, true)?;

    assert_eq!(ui.dispatch(Input::Key(Key::Tab, KeyState::Down)), None);
    assert!(ui.semantics().any(|node| node.id == apply && node.focused));
    let name_id = ElementId::text_input("account", "name");
    let mut name = String::new();
    ui = Ui::default();
    view(&mut ui, light, false, Some(&name), None);
    paint("input-empty", &scene(&ui, text, light, true, false)?, true)?;
    assert!(ui.take_redraw());
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    assert!(ui.semantics().any(|n| n.id == name_id && n.focused));
    assert!(ui.take_redraw());
    paint(
        "input-focused",
        &scene(&ui, text, light, true, false)?,
        true,
    )?;

    let id = ui.dispatch(Input::Text("Amira")).unwrap();
    let change = ui.take_text_change(id).unwrap();
    assert_eq!(change.id, name_id);
    name = change.value;
    view(&mut ui, light, false, Some(&name), None);
    assert!(ui.semantics().any(|n| {
        n.id == name_id
            && n.editable
                .is_some_and(|e| e.value == name && e.caret == Some(5))
    }));
    assert!(ui.take_redraw());
    let edited = scene(&ui, text, light, true, false)?;
    paint("input-edited", &edited, true)?;
    paint("input-repeat", &edited, false)?;

    view(&mut ui, dark, true, Some(&name), None);
    assert!(ui.take_redraw());
    paint("input-dark", &scene(&ui, text, dark, true, false)?, true)?;
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    assert!(ui.semantics().any(|n| n.id == updates && n.focused));
    ui.dispatch(Input::Key(Key::BackTab, KeyState::Down));
    assert!(ui.semantics().any(|n| n.id == name_id && n.focused));

    let id = ui
        .dispatch(Input::Text(" Putri — Nusantara Workspace Profile"))
        .unwrap();
    name = ui.take_text_change(id).unwrap().value;
    view(&mut ui, dark, true, Some(&name), None);
    assert!(ui.take_redraw());
    paint(
        "input-overflow",
        &scene(&ui, text, dark, true, false)?,
        true,
    )?;
    capture_choices(text, paint, light, dark)?;
    capture_sliders(text, paint, light, dark)?;

    Ok(())
}

const AUDIO_CARD: Rect = Rect::new(38, 134, 452, 378);

fn audio(theme: Theme, volume: i32, alerts: bool) -> Column {
    Column::new("audio", Rect::new(66, 172, 396, 310))
        .theme(theme)
        .spacing(0, 22)
        .column(
            Column::nested("intro")
                .spacing(0, 6)
                .label(Label::themed("title", "Sound preferences").tone(LabelTone::Heading))
                .label(Label::themed("device", "Headphones").tone(LabelTone::Muted)),
        )
        .slider(Slider::new("volume", "Playback volume", volume, 0..=100, 5))
        .column(
            Column::nested("device-levels")
                .spacing(0, 4)
                .row(
                    Row::new("levels")
                        .spacing(0, 24)
                        .slider(
                            Slider::new("balance", "Balance", 0, -50..=50, 1)
                                .accent(theme.colors.foreground),
                        )
                        .slider(Slider::new("gain", "Mic gain", 12, 0..=12, 1).disabled(true)),
                )
                .label(
                    Label::themed("note", "Mic gain is fixed by the device.")
                        .tone(LabelTone::Caption),
                ),
        )
        .switch(Switch::new("alerts", "Play notification sounds", alerts))
}

fn capture_sliders(
    text: &mut TextEngine,
    paint: &mut impl FnMut(&str, &Scene, bool) -> io::Result<()>,
    light: Theme,
    dark: Theme,
) -> io::Result<()> {
    let mut ui = Ui::default();
    let volume = ElementId::slider("audio", "volume");
    let mut level = 0;
    ui.set_view(audio(light, level, true));
    let [left, _, right, bottom] = ui
        .semantics()
        .find(|n| n.id == volume)
        .unwrap()
        .bounds
        .edges();
    let x = (left + right) / 2;
    let y = bottom - 16;
    assert!(ui.take_redraw());
    paint(
        "slider-min",
        &card_scene(&ui, text, light, AUDIO_CARD)?,
        true,
    )?;
    ui.dispatch(Input::PointerMove { x: left + 13, y });
    assert!(ui.take_redraw());
    paint(
        "slider-hover",
        &card_scene(&ui, text, light, AUDIO_CARD)?,
        true,
    )?;
    assert_eq!(ui.dispatch(Input::PointerDown { x: left + 13, y }), None);
    for (event, expected, name, theme) in [
        (Input::PointerMove { x, y }, 50, "slider-drag", light),
        (
            Input::PointerUp { x: right + 10, y },
            100,
            "slider-max",
            light,
        ),
        (
            Input::Key(Key::ArrowLeft, KeyState::Down),
            95,
            "slider-dark",
            dark,
        ),
    ] {
        let id = ui.dispatch(event).unwrap();
        assert_eq!(id, volume);
        level = ui.slider_change(id).unwrap();
        assert_eq!(level, expected);
        ui.set_view(audio(theme, level, true));
        assert!(ui.take_redraw());
        let frame = card_scene(&ui, text, theme, AUDIO_CARD)?;
        paint(name, &frame, true)?;
        if name == "slider-dark" {
            paint("slider-repeat", &frame, false)?;
        }
    }
    assert!(!ui.needs_redraw());
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    let balance = ui
        .dispatch(Input::Key(Key::ArrowLeft, KeyState::Down))
        .unwrap();
    assert_eq!(ui.slider_change(balance), Some(-1));
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    ui.dispatch(Input::Key(Key::Space, KeyState::Down));
    let alerts = ui.dispatch(Input::Key(Key::Space, KeyState::Up)).unwrap();
    let enabled = ui.switch_change(alerts).unwrap();
    assert!(!enabled);
    ui.set_view(audio(dark, level, enabled));
    assert!(
        ui.semantics()
            .any(|n| n.id == alerts && n.checked == Some(false))
    );
    Ok(())
}

#[derive(Clone, Copy)]
struct PreferencesChoices {
    density: &'static str,
    previews: bool,
}

fn capture_choices(
    text: &mut TextEngine,
    paint: &mut impl FnMut(&str, &Scene, bool) -> io::Result<()>,
    light: Theme,
    dark: Theme,
) -> io::Result<()> {
    let mut ui = Ui::default();
    let mut choices = PreferencesChoices {
        density: "comfortable",
        previews: false,
    };
    let comfortable = ElementId::radio_option("density", "comfortable");
    let compact = ElementId::radio_option("density", "compact");
    let previews = ElementId::switch("features", "previews");
    view(&mut ui, light, false, Some("Amira"), Some(choices));
    assert!(ui.take_redraw());
    paint("choice-light", &scene(&ui, text, light, true, true)?, true)?;
    for _ in 0..3 {
        ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    }
    assert!(ui.semantics().any(|n| n.id == comfortable && n.focused));
    assert!(ui.take_redraw());
    paint("choice-focus", &scene(&ui, text, light, true, true)?, true)?;

    let result = ui
        .dispatch(Input::Key(Key::ArrowDown, KeyState::Down))
        .unwrap();
    let change = ui.radio_change(result).unwrap();
    assert_eq!(change.option, compact);
    assert_eq!(change.group, ElementId::radio_group("density"));
    choices.density = change.option.key();
    view(&mut ui, light, false, Some("Amira"), Some(choices));
    let bounds = ui
        .semantics()
        .find(|n| n.id == previews)
        .unwrap()
        .bounds
        .edges();
    let (x, y) = (bounds[0] + 16, bounds[1] + 12);
    ui.dispatch(Input::PointerMove { x, y });
    ui.dispatch(Input::PointerDown { x, y });
    assert!(ui.take_redraw());
    paint(
        "choice-pressed",
        &scene(&ui, text, light, true, true)?,
        true,
    )?;
    let id = ui.dispatch(Input::PointerUp { x, y }).unwrap();
    assert_eq!(id, previews);
    choices.previews = ui.switch_change(id).unwrap();
    ui.dispatch(Input::PointerLeave);
    view(&mut ui, dark, true, Some("Amira"), Some(choices));
    assert!(ui.take_redraw());
    let changed = scene(&ui, text, dark, true, true)?;
    paint("choice-dark", &changed, true)?;
    paint("choice-repeat", &changed, false)?;
    assert!(!ui.needs_redraw());
    ui.dispatch(Input::Key(Key::BackTab, KeyState::Down));
    assert!(ui.semantics().any(|n| n.id == compact && n.focused));
    Ok(())
}

fn view(
    ui: &mut Ui,
    theme: Theme,
    checked: bool,
    name: Option<&str>,
    choices: Option<PreferencesChoices>,
) {
    let heading = |key, title| {
        Label::themed(key, title).text_style(lutara::TextStyle::new(19, theme.colors.foreground))
    };
    let mut root = Column::new("preferences", Rect::new(66, 72, 396, 515))
        .theme(theme)
        .spacing(0, 22)
        .column(
            Column::nested("intro")
                .spacing(0, 6)
                .label(Label::themed("title", "Preferences").tone(LabelTone::Heading))
                .label(
                    Label::themed("subtitle", "Choose what appears in your workspace.")
                        .tone(LabelTone::Muted),
                ),
        );
    if let Some(name) = name {
        root = root.row(
            Row::new("account")
                .spacing(0, 24)
                .text_input(
                    TextInput::new("name", "Display name", name)
                        .placeholder("Your name")
                        .focus_color(theme.colors.primary),
                )
                .text_input(TextInput::new("team", "Workspace", "Nusantara").disabled(true)),
        );
    }
    root = root.row(
        Row::new("settings")
            .spacing(0, 24)
            .column(
                Column::nested("messages")
                    .spacing(0, 6)
                    .label(heading("title", "Notifications"))
                    .label(
                        Label::themed("description", "Updates and notices")
                            .tone(LabelTone::Caption),
                    )
                    .checkbox(Checkbox::new("updates", "Product updates", checked))
                    .checkbox(Checkbox::new("security", "Security alerts", true).disabled(true)),
            )
            .column(
                Column::nested("display")
                    .spacing(0, 6)
                    .label(heading("title", "Display"))
                    .label(
                        Label::themed("description", "Workspace appearance")
                            .tone(LabelTone::Caption),
                    )
                    .checkbox(Checkbox::new("updates", "Show details", true).disabled(true)),
            ),
    );
    if let Some(choices) = choices {
        root = root.row(
            Row::new("choice-settings")
                .spacing(0, 24)
                .radio_group(
                    RadioGroup::new("density", "Layout density", Some(choices.density))
                        .option(RadioOption::new("comfortable", "Comfortable"))
                        .option(RadioOption::new("spacious", "Spacious").disabled(true))
                        .option(RadioOption::new("compact", "Compact")),
                )
                .column(
                    Column::nested("features")
                        .spacing(0, 3)
                        .label(Label::themed("title", "Workspace features"))
                        .switch(Switch::new("previews", "Live previews", choices.previews))
                        .switch(Switch::new("sync", "Shared settings", true).disabled(true)),
                ),
        );
    }
    ui.set_view(
        root.row(
            Row::new("actions")
                .spacing(0, 12)
                .button(Button::themed("apply", "Save preferences"))
                .button(
                    Button::themed("reset", "Restore defaults").variant(ButtonVariant::Outline),
                ),
        ),
    );
}

fn scene(
    ui: &Ui,
    text: &mut TextEngine,
    theme: Theme,
    has_fields: bool,
    has_choices: bool,
) -> io::Result<Scene> {
    let height = if has_choices {
        585
    } else if has_fields {
        443
    } else {
        353
    };
    card_scene(ui, text, theme, Rect::new(38, 34, 452, height))
}

fn card_scene(ui: &Ui, text: &mut TextEngine, theme: Theme, card: Rect) -> io::Result<Scene> {
    let mut scene = Scene::default();
    scene.rect(SCREEN, SCREEN, theme.colors.secondary);
    let [l, t, r, b] = card.edges();
    scene.rounded_rect(card, SCREEN, 22, theme.colors.border);
    scene.rounded_rect(
        Rect::new(l + 1, t + 1, r - l - 2, b - t - 2),
        SCREEN,
        21,
        theme.colors.background,
    );
    text.append_ui(&mut scene, ui)?;
    Ok(scene)
}
