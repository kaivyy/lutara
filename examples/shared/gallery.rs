use std::io;
#[path = "landscape.rs"]
mod landscape;
#[path = "showcase.rs"]
mod showcase;
#[path = "walkthrough.rs"]
mod walkthrough;
pub use walkthrough::capture_shell;

use lutara::{
    Button, ButtonStyle, ButtonVariant, Checkbox, Color, Column, ElementId, Input, Key, KeyState,
    Label, LabelTone, Rect, Scene, TextEngine, Theme, Ui,
};

#[path = "advanced.rs"]
mod advanced;
#[path = "collection.rs"]
mod collection;
#[path = "layout.rs"]
mod layout;
#[path = "phase3h_final.rs"]
mod phase3h_final;
#[path = "reflow.rs"]
mod reflow;
#[path = "visuals.rs"]
mod visuals;

pub const WIDTH: u32 = 528;
pub const HEIGHT: u32 = 646;
const SCREEN: Rect = Rect::new(0, 0, WIDTH as i32, HEIGHT as i32);
const CARD: Rect = Rect::new(38, 34, 452, 578);
const FONT: &[u8] =
    include_bytes!("../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf");

#[derive(Default)]
pub struct Gallery {
    ui: Ui,
    count: u32,
    dark: bool,
    updates: bool,
    account_notices: bool,
}

impl Gallery {
    fn theme(&self) -> Theme {
        if self.dark {
            Theme::dark().accent(Color::rgb(165, 180, 252), Color::rgb(24, 24, 60))
        } else {
            Theme::light().accent(Color::rgb(67, 56, 202), Color::rgb(255, 255, 255))
        }
    }

    fn view(&mut self) {
        let custom = if self.dark {
            Color::rgb(45, 57, 50)
        } else {
            Color::rgb(225, 245, 234)
        };
        self.ui.set_view(
            Column::new("gallery", Rect::new(66, 63, 396, 527))
                .theme(self.theme())
                .spacing(0, 10)
                .label(Label::themed("title", "Component gallery").tone(LabelTone::Heading))
                .label(
                    Label::themed(
                        "summary",
                        "An interactive counter and notification settings.",
                    )
                    .tone(LabelTone::Muted),
                )
                .label(
                    Label::themed(
                        "help",
                        "Use Tab to move, Space to toggle, or Enter on a button.",
                    )
                    .tone(LabelTone::Caption),
                )
                .button(Button::themed(
                    "increment",
                    format!("Add 1   /   Count: {}", self.count),
                ))
                .button(
                    Button::themed(
                        "theme",
                        if self.dark {
                            "Switch to light theme"
                        } else {
                            "Switch to dark theme"
                        },
                    )
                    .variant(ButtonVariant::Secondary),
                )
                .button(Button::themed("reset", "Reset count").variant(ButtonVariant::Outline))
                .button(
                    Button::themed("add-five", "Add 5")
                        .variant(ButtonVariant::Secondary)
                        .style(ButtonStyle {
                            fill: Some(custom),
                            radius: Some(14),
                            ..ButtonStyle::default()
                        }),
                )
                .button(
                    Button::themed("save", "Save   /   Unavailable")
                        .variant(ButtonVariant::Outline)
                        .disabled(true),
                )
                .label(Label::themed("preferences", "Notifications").tone(LabelTone::Muted))
                .checkbox(Checkbox::new("updates", "Product updates", self.updates))
                .checkbox(
                    Checkbox::new("notices", "Account notices", self.account_notices)
                        .accent(Color::rgb(16, 110, 76), Color::rgb(255, 255, 255)),
                )
                .checkbox(
                    Checkbox::new("required", "Security alerts (required)", true).disabled(true),
                ),
        );
    }

    fn input(&mut self, input: Input<'_>) {
        if let Some(id) = self.ui.dispatch(input) {
            match id.key() {
                "increment" => self.count += 1,
                "theme" => self.dark = !self.dark,
                "reset" => self.count = 0,
                "add-five" => self.count += 5,
                "updates" => self.updates = self.ui.checkbox_change(id).unwrap(),
                "notices" => self.account_notices = self.ui.checkbox_change(id).unwrap(),
                key => panic!("unexpected activation: {key}"),
            }
            self.view();
        }
    }

    fn scene(&self, text: &mut TextEngine) -> io::Result<Scene> {
        let theme = self.theme();
        let matte = if self.dark {
            Color::rgb(13, 15, 22)
        } else {
            Color::rgb(238, 240, 249)
        };
        let mut scene = Scene::default();
        scene.rect(SCREEN, SCREEN, matte);
        scene.rounded_rect(CARD, SCREEN, 22, theme.colors.border);
        scene.rounded_rect(
            Rect::new(39, 35, 450, 576),
            SCREEN,
            21,
            theme.colors.background,
        );
        text.append_ui(&mut scene, &self.ui)?;
        Ok(scene)
    }
}

pub fn capture(mut paint: impl FnMut(&str, &Scene, bool) -> io::Result<()>) -> io::Result<()> {
    let mut gallery = Gallery {
        account_notices: true,
        ..Gallery::default()
    };
    let mut text = TextEngine::new(FONT, "IBM Plex Sans")?;
    gallery.view();
    let increment = ElementId::button("gallery", "increment");
    let button = gallery.ui.semantics().find(|n| n.id == increment).unwrap();
    let [left, top, right, bottom] = button.bounds.edges();
    let x = (left + right) / 2;
    let y = (top + bottom) / 2;

    assert!(gallery.ui.take_redraw());
    let scene = gallery.scene(&mut text)?;
    paint("light", &scene, true)?;
    paint("repeat", &scene, false)?;
    gallery.input(Input::PointerMove { x, y });
    assert!(gallery.ui.take_redraw());
    paint("hover", &gallery.scene(&mut text)?, true)?;
    gallery.input(Input::PointerDown { x, y });
    assert!(gallery.ui.take_redraw());
    paint("pressed", &gallery.scene(&mut text)?, true)?;
    gallery.input(Input::PointerUp { x, y });
    gallery.input(Input::PointerLeave);
    assert_eq!(gallery.count, 1);
    assert!(gallery.ui.take_redraw());
    assert!(
        gallery
            .ui
            .semantics()
            .any(|n| n.id == increment && n.focused)
    );
    paint("after", &gallery.scene(&mut text)?, true)?;

    gallery.input(Input::Key(Key::Tab, KeyState::Down));
    gallery.input(Input::Key(Key::Enter, KeyState::Down));
    gallery.input(Input::Key(Key::Enter, KeyState::Up));
    assert!(gallery.dark && gallery.count == 1);
    for _ in 0..3 {
        gallery.input(Input::Key(Key::Tab, KeyState::Down));
    }
    let updates = ElementId::checkbox("gallery", "updates");
    assert!(
        gallery
            .ui
            .semantics()
            .any(|node| node.id == updates && node.focused)
    );
    assert!(gallery.ui.take_redraw());
    paint("dark", &gallery.scene(&mut text)?, true)?;

    gallery.input(Input::Key(Key::Space, KeyState::Down));
    gallery.input(Input::Key(Key::Space, KeyState::Repeat));
    gallery.input(Input::Key(Key::Space, KeyState::Up));
    assert!(gallery.updates);
    assert!(gallery.ui.take_redraw());
    paint("dark-checked", &gallery.scene(&mut text)?, true)?;

    // Return to light and clear the choice through ordinary keys before the
    // separate pointer sequence. The checkbox keeps its stable scope and key.
    gallery.input(Input::Key(Key::Space, KeyState::Down));
    gallery.input(Input::Key(Key::Space, KeyState::Up));
    for _ in 0..3 {
        gallery.input(Input::Key(Key::BackTab, KeyState::Down));
    }
    gallery.input(Input::Key(Key::Enter, KeyState::Down));
    gallery.input(Input::Key(Key::Enter, KeyState::Up));
    assert!(!gallery.dark && !gallery.updates);
    assert!(gallery.ui.take_redraw());

    let bounds = gallery
        .ui
        .semantics()
        .find(|node| node.id == updates)
        .unwrap()
        .bounds;
    let [left, top, _, bottom] = bounds.edges();
    let x = left + 100;
    let y = (top + bottom) / 2;
    gallery.input(Input::PointerMove { x, y });
    assert!(gallery.ui.take_redraw());
    paint("checkbox-hover", &gallery.scene(&mut text)?, true)?;
    gallery.input(Input::PointerDown { x, y });
    assert!(gallery.ui.take_redraw());
    paint("checkbox-pressed", &gallery.scene(&mut text)?, true)?;
    gallery.input(Input::PointerUp { x, y });
    gallery.input(Input::PointerLeave);
    assert!(gallery.updates);
    assert!(gallery.ui.take_redraw());
    paint("checked", &gallery.scene(&mut text)?, true)?;
    assert!(!gallery.ui.take_redraw());

    let mut edges = Scene::default();
    edges.rect(SCREEN, SCREEN, Color::rgb(20, 40, 60));
    edges.rounded_rect(
        Rect::new(20, 20, 50, 44),
        SCREEN,
        16,
        Color(200, 80, 40, 160),
    );
    edges.rounded_rect(
        Rect::new(50, 40, 54, 46),
        Rect::new(57, 45, 32, 32),
        15,
        Color(60, 210, 210, 112),
    );
    paint("edges", &edges, true)?;
    layout::capture(&mut text, &mut paint)?;
    visuals::capture(&mut text, &mut paint)?;
    advanced::capture(&mut text, &mut paint)?;
    reflow::capture(&mut text, &mut paint)?;
    collection::capture(&mut text, &mut paint)?;
    phase3h_final::capture(&mut text, &mut paint)
}
