use super::*;

const ID: ElementId = ElementId::slider("audio", "level");
const DOWN: Input = Input::PointerDown { x: 113, y: 40 };

fn view(value: i32) -> Column {
    Column::new("audio", Rect::new(0, 0, 226, 110))
        .slider(Slider::new("level", "Volume", value, 0..=100, 5))
        .button(Button::themed("save", "Save"))
}

fn key(key: Key) -> Input<'static> {
    Input::Key(key, KeyState::Down)
}

fn proposal(ui: &mut Ui, input: Input<'_>) -> Option<i32> {
    let id = ui.dispatch(input)?;
    assert_eq!(id, ID);
    assert_eq!(ui.slider_change(ElementId::slider("other", "level")), None);
    Some(ui.slider_change(id).unwrap())
}

#[test]
fn snapped_snapshot_has_inclusive_endpoints_and_ties_go_up() {
    for (value, expected) in [
        (i32::MIN, -7),
        (-5, -3),
        (0, 1),
        (3, 5),
        (6, 7),
        (i32::MAX, 7),
    ] {
        let slider = Slider::new("level", "Volume", value, -7..=7, 4);
        assert_eq!(slider.state.value, expected);
    }
    assert_eq!(Slider::new("s", "", 5, 0..=10, 20).state.value, 10);
    for (min, max, step) in [(1, 1, 1), (3, 2, 1), (0, 1, 0), (0, 1, -1)] {
        assert!(std::panic::catch_unwind(|| Slider::new("s", "", 0, min..=max, step)).is_err());
    }
}

#[test]
fn pointer_rounds_once_even_for_fractional_positions_and_extreme_ranges() {
    let mut ui = Ui::default();
    let make = |value, max, width| {
        Column::new("audio", Rect::new(0, 0, width, 56)).slider(Slider::new(
            "level",
            "Volume",
            value,
            i32::MIN..=max,
            1,
        ))
    };
    ui.set_view(make(i32::MIN, i32::MAX, i32::MAX));
    assert_eq!(
        proposal(
            &mut ui,
            Input::PointerDown {
                x: i32::MAX - 13,
                y: 40
            }
        ),
        Some(i32::MAX)
    );
    ui.set_view(make(i32::MAX, i32::MAX, i32::MAX));
    assert_eq!(
        proposal(
            &mut ui,
            Input::PointerMove {
                x: i32::MIN,
                y: -50
            }
        ),
        Some(i32::MIN)
    );
    ui.dispatch(Input::Cancel);
    ui.set_view(make(0, i32::MAX, 226));
    // Picking up an off-center thumb must not resample a dense range.
    assert_eq!(ui.dispatch(Input::PointerDown { x: 117, y: 40 }), None);
    assert_eq!(ui.dispatch(Input::PointerUp { x: 117, y: 200 }), None);
    ui.set_view(
        Column::new("audio", Rect::new(0, 0, 126, 56)).slider(Slider::new(
            "level",
            "Volume",
            10,
            0..=10,
            4,
        )),
    );
    for (x, value) in [(32, 0), (33, 4), (72, 4), (73, 8), (103, 10)] {
        assert_eq!(
            proposal(&mut ui, Input::PointerDown { x, y: 40 }),
            (value != 10).then_some(value)
        );
        ui.dispatch(Input::Cancel);
    }
}

#[test]
fn keyboard_uses_commits_and_handles_short_final_steps() {
    let mut ui = Ui::default();
    let form = |value| {
        Column::new("audio", Rect::new(0, 0, 226, 56)).slider(Slider::new(
            "level",
            "Volume",
            value,
            0..=10,
            4,
        ))
    };
    ui.set_view(form(0));
    ui.dispatch(key(Key::Tab));
    assert!(ui.take_redraw());
    for k in [Key::Home, Key::ArrowLeft, Key::Space, Key::Enter] {
        assert_eq!(ui.dispatch(key(k)), None);
        assert_eq!(ui.dispatch(Input::Key(k, KeyState::Up)), None);
    }
    assert_eq!(proposal(&mut ui, key(Key::ArrowUp)), Some(4));
    assert_eq!(
        proposal(&mut ui, Input::Key(Key::ArrowRight, KeyState::Repeat)),
        Some(4)
    );
    assert!(!ui.take_redraw());
    for (k, value) in [
        (Key::End, 10),
        (Key::ArrowLeft, 8),
        (Key::ArrowRight, 10),
        (Key::ArrowDown, 8),
        (Key::Home, 0),
    ] {
        assert_eq!(proposal(&mut ui, key(k)), Some(value));
        assert!(!ui.take_redraw());
        ui.set_view(form(value));
        assert!(ui.take_redraw());
        assert_eq!(ui.slider_change(ID), None);
        let n = ui.semantics().next().unwrap();
        assert!(n.focused && !n.pressed);
        assert_eq!(
            n.slider,
            Some(SliderState {
                value,
                min: 0,
                max: 10,
                step: 4
            })
        );
    }
}

#[test]
fn ignored_pointer_proposals_do_not_move_or_repeat() {
    let mut ui = Ui::default();
    ui.set_view(view(0));
    assert_eq!(proposal(&mut ui, DOWN), Some(50));
    assert!(ui.take_redraw());
    for i in 0..1000 {
        assert_eq!(
            ui.dispatch(Input::PointerMove {
                x: 110 + i % 7,
                y: 40
            }),
            None
        );
        assert_eq!(ui.slider_change(ID), None);
        assert!(!ui.take_redraw());
    }
    ui.set_view(view(0));
    assert!(ui.take_redraw());
    assert_eq!(ui.dispatch(Input::PointerMove { x: 113, y: -15 }), None);
    let node = ui.semantics().next().unwrap();
    assert!(node.pressed && !node.hovered && node.focused);
    assert_eq!(node.slider.unwrap().value, 0);
    assert_eq!(
        proposal(&mut ui, Input::PointerMove { x: 999, y: -15 }),
        Some(100)
    );
    assert_eq!(ui.dispatch(Input::PointerMove { x: 1000, y: -15 }), None);
    assert!(!ui.take_redraw());
    assert_eq!(
        proposal(&mut ui, Input::PointerUp { x: 113, y: -15 }),
        Some(50)
    );
    assert!(ui.take_redraw());
    assert_eq!(ui.dispatch(Input::PointerMove { x: 999, y: -15 }), None);
    assert_eq!(proposal(&mut ui, DOWN), Some(50));
    assert_eq!(ui.dispatch(Input::PointerUp { x: 113, y: 40 }), None);
}

#[test]
fn drag_sweep_commits_only_changed_stops_and_coalesces_redraws() {
    let mut ui = Ui::default();
    ui.set_view(view(0));
    ui.dispatch(Input::PointerMove { x: 13, y: 40 });
    assert!(ui.semantics().next().unwrap().hovered);
    assert!(ui.take_redraw());
    assert_eq!(ui.dispatch(Input::PointerDown { x: 13, y: 40 }), None);
    assert!(ui.take_redraw());
    let mut updates = 0;
    for x in (13..=213).chain((13..=213).rev()) {
        if let Some(value) = proposal(&mut ui, Input::PointerMove { x, y: 40 }) {
            assert_eq!(value, ((x - 13 + 5) / 10) * 5);
            updates += 1;
            assert!(!ui.needs_redraw());
            ui.set_view(view(value));
            assert!(!ui.invalidate());
            assert!(ui.take_redraw());
        }
        assert!(!ui.needs_redraw());
        let n = ui.semantics().next().unwrap();
        assert!(n.focused && n.pressed);
        assert_eq!(n.slider.unwrap().value, ((x - 13 + 5) / 10) * 5);
    }
    assert_eq!(updates, 40);
    assert_eq!(ui.dispatch(Input::PointerUp { x: -50, y: -50 }), None);
    assert!(ui.take_redraw());
    assert!(!ui.take_redraw());
}

#[test]
fn cancel_leave_focus_transfer_and_replacement_end_the_drag() {
    let mut ui = Ui::default();
    for event in [Input::Cancel, Input::PointerLeave, key(Key::Tab)] {
        ui.set_view(view(50));
        ui.dispatch(DOWN);
        ui.dispatch(event);
        assert!(!ui.semantics().next().unwrap().pressed);
        assert_eq!(ui.dispatch(Input::PointerUp { x: 500, y: 20 }), None);
    }
    let root = |height| Column::new("audio", Rect::new(0, 0, 226, height));
    let slider = || Slider::new("level", "Volume", 50, 0..=100, 5);
    for replacement in [
        root(100),
        root(100).switch(Switch::new("level", "Switch", false)),
        root(100).slider(slider().disabled(true)),
        root(0).slider(slider()),
        root(20).slider(slider()),
        root(48).slider(slider()),
        root(100).slider(Slider::new("level", "Volume", 50, 0..=100, 10)),
        root(100).slider(Slider::new("level", "Volume", 50, -100..=100, 5)),
        root(100).spacing(1, 0).slider(slider()),
    ] {
        ui.set_view(view(50));
        ui.dispatch(DOWN);
        ui.set_view(replacement);
        assert!(!ui.semantics().any(|n| n.pressed));
        ui.set_view(view(50));
        assert_eq!(ui.dispatch(Input::PointerMove { x: -10, y: -10 }), None);
        assert_eq!(ui.dispatch(Input::PointerUp { x: 213, y: 40 }), None);
    }
}

#[test]
fn scoped_row_clips_input_and_skips_disabled_neighbors() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 460, 45)).row(
            Row::new("audio")
                .slider(Slider::new("level", "Volume", 50, 0..=100, 5))
                .column(
                    Column::nested("mic")
                        .slider(Slider::new("level", "Gain", 0, -5..=5, 1).disabled(true)),
                ),
        ),
    );
    let nodes: Vec<_> = ui.semantics().collect();
    assert_eq!(
        (nodes[0].role, nodes[0].label, nodes[0].id),
        (Role::Slider, "Volume", ID)
    );
    assert_eq!(nodes[0].bounds, Rect::new(0, 0, 226, 45));
    assert_eq!(nodes[0].layout_bounds, Rect::new(0, 0, 226, 56));
    assert_eq!(nodes[1].id, ElementId::slider("mic", "level"));
    assert!(nodes[1].disabled);
    for (x, y) in [(10, 45), (200, 12), (300, 40)] {
        assert_eq!(ui.dispatch(Input::PointerDown { x, y }), None);
        assert!(!ui.semantics().any(|n| n.focused || n.pressed));
    }
    ui.dispatch(key(Key::BackTab));
    assert!(ui.semantics().next().unwrap().focused);
    assert_eq!(
        proposal(&mut ui, Input::PointerDown { x: 10, y: 44 }),
        Some(0)
    );
}
