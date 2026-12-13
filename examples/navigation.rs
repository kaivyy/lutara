use lutara::{Button, Column, Input, Key, KeyState, Rect, Row, Ui};

fn view(page: &str) -> Column {
    Column::shell("app", "Notes", Rect::new(0, 0, 360, 180)).row(Row::tabs(
        "views",
        "Notebook",
        page,
        [
            Button::themed("edit", "Edit"),
            Button::themed("read", "Read"),
        ],
    ))
}

fn main() {
    let mut ui = Ui::default();
    ui.set_view(view("edit"));
    for key in [Key::Tab, Key::ArrowRight, Key::Enter] {
        ui.dispatch(Input::Key(key, KeyState::Down));
    }
    if let Some(tab) = ui.dispatch(Input::Key(Key::Enter, KeyState::Up)) {
        ui.set_view(view(tab.key()));
    }
    assert!(
        ui.semantics()
            .any(|n| n.id.key() == "read" && n.selected == Some(true))
    );
}
