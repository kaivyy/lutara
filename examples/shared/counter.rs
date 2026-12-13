use std::io;

use lutara::{Button, Color, Column, ElementId, Label, Rect, Scene, TextEngine, TextStyle, Ui};

pub const WIDTH: u32 = 440;
pub const HEIGHT: u32 = 280;
const SCREEN: Rect = Rect::new(0, 0, WIDTH as i32, HEIGHT as i32);
const COUNTER: ElementId = ElementId::button("counter", "increment");
const FONT: &[u8] =
    include_bytes!("../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf");

#[derive(Default)]
pub struct Counter(pub u32);

impl Counter {
    pub fn set_view(&self, ui: &mut Ui) {
        ui.set_view(
            Column::new("counter", Rect::new(48, 76, 258, 156))
                .spacing(0, 8)
                .label(Label::new(
                    "title",
                    "Headless counter",
                    TextStyle::new(28, Color::rgb(239, 245, 252)),
                ))
                .label(Label::new(
                    "instructions",
                    "Click or press Enter to increment.",
                    TextStyle::new(15, Color::rgb(169, 190, 209)),
                ))
                .button(Button::new(
                    "increment",
                    format!("Count: {}", self.0),
                    TextStyle::new(19, Color::rgb(14, 41, 40)),
                )),
        );
    }

    pub fn activate(&mut self, id: ElementId, ui: &mut Ui) {
        if id == COUNTER {
            self.0 += 1;
            self.set_view(ui);
        }
    }
}

pub fn text_engine() -> io::Result<TextEngine> {
    TextEngine::new(FONT, "IBM Plex Sans")
}

pub fn scene(ui: &Ui, text: &mut TextEngine) -> io::Result<Scene> {
    let mut scene = Scene::default();
    scene.rect(SCREEN, SCREEN, Color::rgb(12, 19, 30));
    scene.rect(Rect::new(24, 24, 392, 232), SCREEN, Color::rgb(27, 41, 58));
    scene.rect(Rect::new(48, 53, 28, 3), SCREEN, Color::rgb(115, 226, 195));
    scene.rect(Rect::new(320, 61, 50, 45), SCREEN, Color::rgb(49, 128, 129));
    scene.rect(
        Rect::new(340, 78, 64, 48),
        Rect::new(320, 60, 72, 60),
        Color(143, 165, 255, 160),
    );
    text.append_ui(&mut scene, ui)?;
    Ok(scene)
}
