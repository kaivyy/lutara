//! Renderer-free example of multiline TextArea, IME preedit range, and PasswordInput redaction.
use lutara::{Column, Input, Key, KeyState, PasswordInput, Rect, TextArea, Ui};

fn editor_view(notes: &str, token: &str) -> Column {
    Column::new("editor", Rect::new(0, 0, 360, 260))
        .spacing(12, 10)
        .text_area(TextArea::new("notes", "Release notes", notes, 4))
        .password_input(PasswordInput::new("token", "API token", token))
}

fn main() {
    let mut notes = String::from("Line one\nLine two");
    let token = "super-secret-token";
    let mut ui = Ui::default();
    ui.set_view(editor_view(&notes, token));

    // Focus TextArea and send an IME preedit range before committing.
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    ui.dispatch(Input::PreeditRange {
        text: "nihon",
        cursor: Some((0, 5)),
    });
    let node = ui.semantics().next().unwrap();
    assert_eq!(node.preedit.unwrap().text, "nihon");
    let candidate = ui.ime_cursor_area().expect("IME candidate rect");

    // Commit composed text through ordinary application-owned state replacement.
    if let Some(id) = ui.dispatch(Input::Text(" 日本"))
        && let Some(change) = ui.take_text_change(id)
    {
        notes = change.value;
        ui.set_view(editor_view(&notes, token));
    }

    // PasswordInput stays redacted in semantics and never exposes candidate geometry.
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    let pw = ui.semantics().nth(1).unwrap();
    assert!(pw.editable.is_none() && pw.preedit.is_none());
    assert!(ui.ime_cursor_area().is_none());

    let [left, top, _, _] = candidate.edges();
    println!(
        "Notes committed ({} bytes), IME anchor=({}, {})",
        notes.len(),
        left,
        top
    );
}
