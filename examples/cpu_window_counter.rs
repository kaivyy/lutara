use std::io;

#[path = "shared/counter.rs"]
mod counter;

use lutara::{Ui, run_cpu_window};

fn main() -> io::Result<()> {
    let mut ui = Ui::default();
    let mut counter = counter::Counter::default();
    counter.set_view(&mut ui);
    let mut text = counter::text_engine()?;
    run_cpu_window(
        "Lutara CPU counter",
        [counter::WIDTH, counter::HEIGHT],
        ui,
        move |id, ui| counter.activate(id, ui),
        move |ui| counter::scene(ui, &mut text),
        std::env::args().any(|arg| arg == "--trace"),
    )
}
