//! Accept app-owned choice changes without initializing a renderer.
use lutara::{Column, Input, Key, KeyState, RadioGroup, RadioOption, Rect, Switch, Ui};

fn preferences(density: &'static str, previews: bool) -> Column {
    Column::new("preferences", Rect::new(0, 0, 320, 220))
        .spacing(16, 12)
        .radio_group(
            RadioGroup::new("density", "Layout density", Some(density))
                .option(RadioOption::new("comfortable", "Comfortable"))
                .option(RadioOption::new("compact", "Compact")),
        )
        .switch(Switch::new("previews", "Live previews", previews))
}

fn main() {
    let mut density = "comfortable";
    let mut previews = false;
    let mut ui = Ui::default();
    ui.set_view(preferences(density, previews));

    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    if let Some(id) = ui.dispatch(Input::Key(Key::ArrowDown, KeyState::Down))
        && let Some(change) = ui.radio_change(id)
    {
        density = change.option.key();
        ui.set_view(preferences(density, previews));
    }

    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    ui.dispatch(Input::Key(Key::Space, KeyState::Down));
    if let Some(id) = ui.dispatch(Input::Key(Key::Space, KeyState::Up))
        && let Some(on) = ui.switch_change(id)
    {
        previews = on;
        ui.set_view(preferences(density, previews));
    }

    assert_eq!((density, previews), ("compact", true));
    println!("{density} layout, live previews on");
}
