//! Run with desktop-cpu or desktop-gpu for a window. No features tests activation.
#[path = "shared/glass.rs"]
mod glass;

#[cfg(not(any(feature = "desktop-cpu", feature = "desktop-gpu")))]
fn main() {
    use lutara::{Action, Role, Ui};
    let mut ui = Ui::default();
    ui.set_view(glass::view(false, false));
    let button = ui
        .semantics()
        .find(|n| n.id.role() == Role::Button)
        .unwrap()
        .target;
    assert!(ui.perform(button, Action::Activate).is_some());
    ui.set_view(glass::view(true, false));
    assert!(ui.perform(button, Action::Activate).is_none());
    assert!(ui.next_frame().is_none());
    #[cfg(feature = "cpu-headless")]
    {
        let mut surface = lutara::CpuSurface::new(640, 400).unwrap();
        surface.render(&glass::panel(&ui, &mut glass::font().unwrap(), true).unwrap());
        assert!(surface.blur_scratch_bytes() > 0);
    }
}

#[cfg(any(feature = "desktop-cpu", feature = "desktop-gpu"))]
fn main() -> std::io::Result<()> {
    #[cfg(not(feature = "desktop-gpu"))]
    use lutara::run_cpu_window as run_window;
    #[cfg(feature = "desktop-gpu")]
    use lutara::run_window;
    let mut ui = lutara::Ui::default();
    let mut saved = false;
    ui.set_view(glass::view(saved, false));
    let mut text = glass::font()?;
    run_window(
        "Lutara glass",
        [640, 400],
        ui,
        move |_, ui| {
            saved = !saved;
            ui.set_view(glass::view(saved, false))
        },
        move |ui| glass::panel(ui, &mut text, true),
        std::env::args().any(|arg| arg == "--trace"),
    )
}
