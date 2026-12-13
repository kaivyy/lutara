use lutara::{Rect, Ui, run_responsive_cpu_window};
use std::{cell::RefCell, io};

#[path = "shared/landscape.rs"]
mod landscape;
#[path = "shared/showcase.rs"]
mod showcase;

fn main() -> io::Result<()> {
    let app = RefCell::new(showcase::Studio::new(Rect::new(0, 0, 928, 704))?);
    run_responsive_cpu_window(
        "Lutara CPU gallery",
        [928, 704],
        Ui::default(),
        |id, ui| app.borrow_mut().activate(id, ui),
        |bounds, ui| {
            let mut app = app.borrow_mut();
            app.bounds = bounds;
            app.commit(ui);
        },
        |ui| app.borrow_mut().scene(ui),
        std::env::args().any(|arg| arg == "--trace"),
    )
}
