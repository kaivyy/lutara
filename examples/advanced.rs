//! Choose a format without creating a window or renderer.
use lutara::{Action, Column, MenuItem, Overlay, Rect, Ui};

fn view(format: u64) -> Column {
    Column::new("export", Rect::new(0, 0, 320, 240)).overlay(
        Overlay::select("format", "Audio", Some(format))
            .option(MenuItem::new(1, "WAV"))
            .option(MenuItem::new(2, "FLAC")),
    )
}
fn main() {
    let mut ui = Ui::default();
    ui.set_view(view(1));
    let trigger = ui.semantics().next().unwrap().target;
    ui.perform(trigger, Action::Activate);
    let flac = ui.semantics().find(|n| n.option == Some(2)).unwrap().target;
    let id = ui.perform(flac, Action::Activate).unwrap();
    let format = ui.menu_change(id).unwrap().key;
    ui.set_view(view(format));
    assert_eq!(ui.semantics().next().unwrap().current, Some((2, "FLAC")));
}
