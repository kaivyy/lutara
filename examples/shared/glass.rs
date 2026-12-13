use lutara::{Button, Card, Column, Label, LabelTone, Rect, Theme};
#[cfg(any(feature = "desktop-gpu", feature = "cpu-headless"))]
use lutara::{Color, MultiGradient, Ramp, Scene, TextEngine, Ui};

pub fn view(saved: bool, dark: bool) -> Column {
    let detail = Column::nested("track")
        .spacing(24, 12)
        .label(Label::themed("series", "FIELD RECORDINGS     /     07").tone(LabelTone::Caption))
        .label(Label::themed("title", "Selat Sunda").tone(LabelTone::Heading))
        .label(Label::themed(
            "location",
            "Banten, Indonesia     ·     08:32",
        ))
        .button(Button::themed(
            "save",
            if saved {
                "Remove from library"
            } else {
                "Save to library"
            },
        ));
    Column::new("recording", Rect::new(52, 94, 306, 258))
        .theme(if dark { Theme::dark() } else { Theme::light() })
        .spacing(0, 0)
        .card(Card::new("Recording", detail).frosted())
}

#[cfg(any(feature = "desktop-gpu", feature = "cpu-headless"))]
pub fn font() -> std::io::Result<TextEngine> {
    TextEngine::new(
        include_bytes!(
            "../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        ),
        "IBM Plex Sans",
    )
}

#[cfg(any(feature = "desktop-gpu", feature = "cpu-headless"))]
pub fn panel(ui: &Ui, text: &mut TextEngine, lens: bool) -> std::io::Result<Scene> {
    let mut scene = Scene::default();
    let frame = Rect::new(0, 0, 640, 400);
    let sky = MultiGradient::new(
        Ramp::Vertical,
        &[
            (0, Color::rgb(37, 62, 101)),
            (35, Color::rgb(198, 126, 114)),
            (56, Color::rgb(255, 198, 128)),
            (57, Color::rgb(72, 108, 125)),
            (100, Color::rgb(11, 39, 55)),
        ],
    )
    .unwrap();
    scene.multi_gradient(frame, frame, 0, sky);
    scene.rounded_rect(
        Rect::new(425, 111, 100, 100),
        frame,
        50,
        Color::rgb(255, 238, 183),
    );
    for i in 0..40 {
        let w = 24 + (17 * i) % 73;
        scene.rect(
            Rect::new(475 - w / 2, 229 + 4 * i, w, 1),
            frame,
            Color(255, 205, 143, 155),
        );
    }
    // The bars remain sharp outside the card. Their edges make the filter visible.
    for i in 0i32..80 {
        let h = 4 + (i * 17 % 31 - 15).abs() * (i % 7 + 1);
        scene.rounded_rect(
            Rect::new(i * 8, 228 - h, 4, h * 2),
            frame,
            2,
            Color(255, 245, 230, 98),
        );
    }
    if lens {
        scene.liquid_glass(
            Rect::new(414, 100, 122, 122),
            frame,
            61,
            lutara::LiquidGlass::default()
                .refraction(20)
                .bevel(24)
                .dispersion(12),
        );
    }
    text.append_ui(&mut scene, ui)?;
    Ok(scene)
}
