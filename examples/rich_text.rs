//! Application-owned attributed notes. Run with cargo run --example rich_text.
use lutara::prelude::*;

fn view(notes: &RichDocument) -> Column {
    Column::new("review", Rect::new(0, 0, 460, 280)).rich_text_editor(RichTextEditor::new(
        "body",
        "Review notes",
        notes,
        5,
    ))
}

fn main() {
    let mut notes = RichDocument::new("Draft\nReview the proof.").unwrap();
    notes.format(
        0..5,
        RunStyle {
            weight: Some(700),
            color: Some(Color::rgb(25, 93, 149)),
            ..RunStyle::default()
        },
    );

    let mut ui = Ui::default();
    ui.set_view(view(&notes));
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    ui.dispatch(Input::Key(Key::SelectAll, KeyState::Down));
    if let Some(id) = ui.dispatch(Input::Text("Approved"))
        && let Some(change) = ui.take_rich_change(id)
        && notes.apply(change)
    {
        ui.set_view(view(&notes));
    }
    assert_eq!(notes.text(), "Approved");
    assert!(notes.undo());
    assert_eq!(notes.runs()[0].style.weight, Some(700));
}
