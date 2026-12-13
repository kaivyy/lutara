use std::io;

#[path = "shared/counter.rs"]
mod counter;

use lutara::{Ui, run_window};

fn main() -> io::Result<()> {
    let mut ui = Ui::default();
    let mut counter = counter::Counter::default();
    counter.set_view(&mut ui);
    let mut text = counter::text_engine()?;
    run_window(
        "Lutara counter",
        [counter::WIDTH, counter::HEIGHT],
        ui,
        move |id, ui| counter.activate(id, ui),
        move |ui| counter::scene(ui, &mut text),
        std::env::args().any(|arg| arg == "--trace"),
    )
}
