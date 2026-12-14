//! Orbit a technical surface with the slider. Requires the Linux Vulkan profile.
use lutara::{viewport::*, *};
use std::cell::Cell;
fn main() -> std::io::Result<()> {
    let mesh = Geometry::surface(72, 72, |i, j| {
        let y = (i as f32 * 0.13).sin() * (j as f32 * 0.1).cos() * 0.35;
        (
            y,
            Color::rgb(32, 109, 173).mix(Color::rgb(75, 244, 180), ((y + 0.35) * 360.) as u8),
        )
    })
    .unwrap();
    let mut text = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;
    let angle = Cell::new(30);
    let size = Cell::new(Rect::new(0, 0, 800, 600));
    let update = |ui: &mut Ui| {
        ui.set_view(
            Column::new("plot", size.get())
                .theme(Theme::dark())
                .slider(Slider::new(
                    "orbit",
                    "Orbit (degrees)",
                    angle.get(),
                    -180..=180,
                    1,
                )),
        )
    };
    run_responsive_window(
        "Surface",
        [800, 600],
        Ui::default(),
        |id, ui| {
            if let Some(value) = ui.slider_change(id) {
                angle.set(value);
                update(ui)
            }
        },
        |bounds, ui| {
            size.set(bounds);
            update(ui)
        },
        |ui| {
            let mut s = Scene::default();
            s.rect(size.get(), size.get(), Theme::dark().colors.surface);
            let mut v = Viewport::new(mesh.clone());
            v.grid = 18;
            v.camera.yaw = (angle.get() as f32).to_radians();
            let [_, _, w, h] = size.get().edges();
            if w > 0 && h > 84 {
                s.viewport(
                    Rect::new(0, 84, w.min(512), (h - 84).min(512)),
                    size.get(),
                    v,
                )
                .map_err(std::io::Error::other)?;
            }
            text.append_ui(&mut s, ui)?;
            Ok(s)
        },
        std::env::args().any(|s| s == "--trace"),
    )
}
