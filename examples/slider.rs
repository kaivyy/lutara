use lutara::{Column, Input, Key, KeyState, Rect, Slider, Ui};

fn view(volume: i32) -> Column {
    Column::new("audio", Rect::new(0, 0, 320, 80)).slider(Slider::new(
        "volume",
        "Volume",
        volume,
        0..=100,
        5,
    ))
}

fn main() {
    let mut volume = 40;
    let mut ui = Ui::default();
    ui.set_view(view(volume));
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    if let Some(id) = ui.dispatch(Input::Key(Key::ArrowRight, KeyState::Down))
        && let Some(next) = ui.slider_change(id)
    {
        volume = next;
        ui.set_view(view(volume));
    }
    assert_eq!(volume, 45);
    println!("Volume {volume}");
}
