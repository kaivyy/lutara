//! Press Listen to start the current, then Pause to return to idle.
#[path = "shared/radiance.rs"]
mod radiance;
use lutara::Ui;

#[cfg(not(any(feature = "desktop-gpu", feature = "desktop-cpu")))]
fn main() {
    let mut ui = Ui::default();
    ui.set_view(radiance::view(true, false));
    assert!(ui.next_frame().is_none());
    ui.set_view(radiance::view(true, true));
    assert!(ui.next_frame().is_some());
    #[cfg(feature = "cpu-headless")]
    {
        let mut surface = lutara::CpuSurface::new(640, 400).unwrap();
        surface.render(&radiance::panel(&ui, &mut radiance::font().unwrap(), true).unwrap());
        if let Some(path) = std::env::args_os().nth(1) {
            surface
                .write_ppm(std::fs::File::create_new(path).unwrap())
                .unwrap();
        }
    }
}

#[cfg(any(feature = "desktop-gpu", feature = "desktop-cpu"))]
fn main() -> std::io::Result<()> {
    #[cfg(not(feature = "desktop-gpu"))]
    use lutara::run_cpu_window as run_window;
    #[cfg(feature = "desktop-gpu")]
    use lutara::run_window;
    let mut ui = Ui::default();
    let mut active = false;
    ui.set_view(radiance::view(true, active));
    let mut text = radiance::font()?;
    run_window(
        "Lutara current",
        [640, 400],
        ui,
        move |_, ui| {
            active = !active;
            ui.set_view(radiance::view(true, active))
        },
        move |ui| radiance::panel(ui, &mut text, true),
        std::env::args().any(|arg| arg == "--trace"),
    )
}
