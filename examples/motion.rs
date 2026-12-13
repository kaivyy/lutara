use lutara::{Column, Rect, Spinner, Ui};
use std::time::Duration;

fn main() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("files", Rect::new(0, 0, 320, 60))
            .spinner(Spinner::new("load", "Opening file")),
    );
    ui.take_redraw();
    assert!(ui.advance_motion(Duration::from_millis(80)));
    ui.set_reduced_motion(true);
    assert!(ui.next_frame().is_none());
}
