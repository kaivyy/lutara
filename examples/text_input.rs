//! A renderer-free example of accepting one TextInput change.
use lutara::{Column, Input, Key, KeyState, Rect, TextInput, Ui};

fn preferences(name: &str) -> Column {
    Column::new("preferences", Rect::new(0, 0, 320, 132))
        .spacing(16, 12)
        .text_input(TextInput::new("name", "Display name", name).placeholder("Your name"))
}

fn main() {
    let mut name = String::new();
    let mut ui = Ui::default();
    ui.set_view(preferences(&name));
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    if let Some(id) = ui.dispatch(Input::Text("Amira"))
        && let Some(change) = ui.take_text_change(id)
    {
        name = change.value;
        ui.set_view(preferences(&name));
    }
    let field = ui.semantics().next().unwrap().editable.unwrap();
    assert_eq!(field.value, "Amira");
    println!("Display name: {}", field.value);
}
