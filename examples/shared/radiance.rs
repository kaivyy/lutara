//! One local effects fixture. Only the button receives input.
use lutara::{Button, Card, Color, Column, Electric, Label, Light, Rect, Spring, TextStyle, Theme};
pub const FRAME: Rect = Rect::new(0, 0, 640, 400);
pub const SKY: Color = Color::rgb(87, 181, 255);
pub const ICE: Color = Color::rgb(226, 253, 255);

pub fn view(dark: bool, active: bool) -> Column {
    let mut theme = if dark { Theme::dark() } else { Theme::light() };
    theme.colors.background = if dark {
        Color::rgb(14, 22, 40)
    } else {
        Color::rgb(247, 251, 255)
    };
    theme.button_radius = 11;
    theme = theme.accent(
        if dark { ICE } else { Color::rgb(21, 50, 110) },
        theme.colors.background,
    );
    let caption = if dark { SKY } else { Color::rgb(36, 80, 174) };
    let content = Column::nested("signal")
        .margin(66)
        .spacing(28, 14)
        .label(Label::new(
            "band",
            "01    /    NIGHT SESSIONS",
            TextStyle::new(13, caption),
        ))
        .label(Label::new(
            "name",
            "Banda Sea",
            TextStyle::new(36, theme.colors.foreground),
        ))
        .label(Label::themed("type", "Ocean field recordings"))
        .button(Button::themed(
            "play",
            if active { "Pause" } else { "Listen" },
        ));
    Column::new("player", FRAME)
        .theme(theme)
        .spacing(0, 0)
        .card(
            Card::new("Soundscape", content)
                .accent(Light::pointer().color(SKY).radius(175.).intensity(0.17))
                .accent(
                    Electric::border()
                        .seed(17)
                        .amplitude(4.5)
                        .colors(ICE, SKY)
                        .animate(if active { 2.4 } else { 0. }),
                )
                .spring(Spring::default()),
        )
}

#[cfg(any(feature = "cpu-headless", feature = "desktop-gpu"))]
pub fn font() -> std::io::Result<lutara::TextEngine> {
    lutara::TextEngine::new(
        include_bytes!(
            "../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        ),
        "IBM Plex Sans",
    )
}
#[cfg(any(feature = "cpu-headless", feature = "desktop-gpu"))]
pub fn panel(
    ui: &lutara::Ui,
    text: &mut lutara::TextEngine,
    dark: bool,
) -> std::io::Result<lutara::Scene> {
    let mut scene = lutara::Scene::default();
    let palette = if dark {
        [
            Color::rgb(4, 10, 26),
            Color::rgb(27, 53, 88),
            Color::rgb(10, 15, 33),
            Color::rgb(12, 33, 50),
        ]
    } else {
        [
            ICE,
            Color::rgb(182, 210, 255),
            Color::rgb(236, 240, 255),
            Color::rgb(182, 220, 248),
        ]
    };
    scene.accent(
        FRAME,
        FRAME,
        0,
        lutara::Mesh::new(palette).grain(0.012, 1., 82),
    );
    text.append_ui(&mut scene, ui)?;
    Ok(scene)
}
