//! Schedule a report with app-owned, validated numeric proposals.
use lutara::{Column, Input, Key, KeyState, Rect, Row, TextInput, Ui};

fn main() {
    let mut hour = 9;
    let mut ui = Ui::default();
    let view = |hour, draft: Option<String>| {
        let mut time = Row::time_picker("start", hour, 30).unwrap();
        if let Some(value) = draft {
            time = time.numeric_draft("hour", value).unwrap();
        }
        Column::new("schedule", Rect::new(0, 0, 480, 360))
            .row(time)
            .row(Row::date_picker("date", 2028, 2, 29).unwrap())
            .text_input(TextInput::search("filter", "Recipients", ""))
    };
    ui.set_view(view(hour, None));
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    ui.dispatch(Input::Key(Key::SelectAll, KeyState::Down));
    let id = ui.dispatch(Input::Text("11")).unwrap();
    let change = ui.take_text_change(id).unwrap();
    ui.set_view(view(hour, Some(change.value)));
    if let Some(id) = ui.dispatch(Input::Key(Key::Enter, KeyState::Down))
        && id.key() == "hour"
        && let Some(n) = ui.numeric_change(id)
    {
        hour = n as u8;
        ui.set_view(view(hour, None));
    }
    assert_eq!(hour, 11);
}
