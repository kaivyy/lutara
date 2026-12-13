use super::*;
use crate::{Color, LabelTone, Theme};

const VIEW: Rect = Rect::new(0, 0, 100, 120);
const STYLE: TextStyle = TextStyle::new(10, Color::rgb(0, 0, 0));
const A: ElementId = ElementId::button("root", "a");

#[test]
fn reorder_retains_focus_and_kind_change_disarms_stale_activation() {
    let mut ui = Ui::default();
    let button = |key| Button::new(key, key, STYLE);
    ui.set_view(
        Column::new("root", VIEW)
            .button(button("a"))
            .button(button("b")),
    );
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    ui.set_view(
        Column::new("root", VIEW)
            .button(button("b"))
            .button(button("a")),
    );
    assert_eq!(ui.dispatch(Input::Key(Key::Enter, KeyState::Up)), Some(A));
    assert!(ui.semantics().any(|node| node.id == A && node.focused));

    ui.dispatch(Input::Key(Key::Space, KeyState::Down));
    ui.set_view(Column::new("root", VIEW).label(Label::new("a", "a", STYLE)));
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Up)), None);
    assert!(ui.semantics().all(|node| !node.focused));
    ui.set_view(Column::new("other", VIEW).button(button("a")));
    ui.dispatch(Input::Key(Key::BackTab, KeyState::Down));
    assert_ne!(ui.semantics().find(|node| node.focused).unwrap().id, A);
}

#[test]
fn pointer_respects_clip_and_requires_press_and_release_on_the_same_target() {
    let mut ui = Ui::default();
    ui.set_view(Column::new("root", Rect::new(0, 0, 100, 22)).button(Button::new("a", "a", STYLE)));
    let down = |y| Input::PointerDown { x: 6, y };
    let up = |y| Input::PointerUp { x: 6, y };
    assert_eq!(ui.dispatch(down(22)), None);
    assert_eq!(ui.dispatch(up(10)), None);
    assert_eq!(ui.dispatch(down(10)), None);
    assert_eq!(ui.dispatch(up(22)), None);
    assert_eq!(ui.dispatch(down(10)), None);
    assert_eq!(ui.dispatch(up(10)), Some(A));
    assert_eq!(ui.dispatch(up(10)), None);
    ui.dispatch(down(10));
    ui.dispatch(Input::Cancel);
    assert_eq!(ui.dispatch(up(10)), None);
}

#[test]
fn redraw_requests_coalesce_and_idle_stays_empty() {
    let mut ui = Ui::default();
    assert!(!ui.take_redraw());
    assert!(ui.invalidate());
    assert!(!ui.invalidate());
    ui.set_view(Column::new("root", VIEW).button(Button::new("a", "a", STYLE)));
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    assert!(ui.take_redraw());
    for _ in 0..100 {
        assert!(!ui.take_redraw());
    }
}

#[test]
fn styled_states_coalesce_and_disabled_controls_leave_focus_order() {
    let mut ui = Ui::default();
    let b = ElementId::button("root", "b");
    let build = |theme, disabled| {
        Column::new("root", VIEW)
            .theme(theme)
            .button(Button::themed("a", "Unavailable").disabled(true))
            .button(Button::themed("b", "Action").disabled(disabled))
    };
    ui.set_view(build(Theme::light(), false));
    assert!(ui.take_redraw());
    let for_b = |ui: &Ui| {
        let node = ui.semantics().find(|node| node.id == b).unwrap();
        (
            node.bounds,
            node.hovered,
            node.pressed,
            node.focused,
            node.disabled,
        )
    };
    let bounds = for_b(&ui).0;
    let [_, top, _, _] = bounds.edges();
    let y = top + 5;
    ui.dispatch(Input::PointerMove { x: 4, y });
    assert_eq!(for_b(&ui), (bounds, true, false, false, false));
    assert!(ui.take_redraw());
    ui.dispatch(Input::PointerMove { x: 5, y });
    assert!(!ui.take_redraw());
    ui.dispatch(Input::PointerDown { x: 5, y });
    assert_eq!(for_b(&ui), (bounds, true, true, true, false));
    ui.dispatch(Input::PointerLeave);
    assert!(ui.take_redraw());
    assert_eq!(for_b(&ui), (bounds, false, false, true, false));
    assert_eq!(ui.dispatch(Input::PointerUp { x: 5, y: 5 }), None);
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    assert_eq!(for_b(&ui), (bounds, false, false, true, false));
    ui.dispatch(Input::Key(Key::Space, KeyState::Down));
    assert!(for_b(&ui).2);
    ui.set_view(build(Theme::dark(), false));
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Up)), Some(b));
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Up)), None);

    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    ui.set_view(build(Theme::dark(), true));
    assert_eq!(ui.dispatch(Input::Key(Key::Enter, KeyState::Up)), None);
    assert_eq!(ui.dispatch(Input::PointerDown { x: 5, y }), None);
    assert_eq!(ui.dispatch(Input::PointerUp { x: 5, y }), None);
    ui.dispatch(Input::Key(Key::BackTab, KeyState::Down));
    assert_eq!(for_b(&ui), (bounds, false, false, false, true));
}

#[test]
fn typed_label_style_and_spacing_resolve_before_layout() {
    let mut ui = Ui::default();
    let mut theme = Theme::dark();
    theme.typography.heading = 22;
    theme.spacing.gap = 3;
    ui.set_view(
        Column::new("root", VIEW)
            .theme(theme)
            .label(Label::themed("a", "Heading").tone(LabelTone::Heading))
            .label(
                Label::themed("b", "Local")
                    .tone(LabelTone::Heading)
                    .text_style(STYLE),
            ),
    );
    assert_eq!(ui.layout.nodes[0].leaf.text_style.size, 22);
    assert_eq!(
        ui.layout.nodes[0].leaf.text_style.color,
        theme.colors.foreground
    );
    assert_eq!(ui.layout.nodes[1].leaf.text_style.color, STYLE.color);
    assert_eq!(
        ui.semantics().nth(1).unwrap().bounds.edges(),
        [0, 33, 100, 51]
    );
}

#[test]
fn checkbox_space_requests_a_single_app_owned_change() {
    let mut ui = Ui::default();
    let id = ElementId::checkbox("root", "choice");
    let view = |checked| {
        Column::new("root", VIEW)
            .checkbox(Checkbox::new("off", "Disabled", false).disabled(true))
            .checkbox(Checkbox::new("choice", "Enable updates", checked))
            .button(Button::themed("done", "Done"))
    };
    ui.set_view(view(false));
    assert!(ui.take_redraw());
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    let item = ui.semantics().find(|node| node.focused).unwrap();
    assert_eq!(
        (item.id, item.role, item.label, item.checked),
        (id, Role::Checkbox, "Enable updates", Some(false))
    );
    assert!(ui.take_redraw());
    for state in [KeyState::Down, KeyState::Up] {
        assert_eq!(ui.dispatch(Input::Key(Key::Enter, state)), None);
    }
    assert!(!ui.take_redraw());
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Down)), None);
    assert!(ui.semantics().any(|node| node.id == id && node.pressed));
    assert!(ui.take_redraw());
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Repeat)), None);
    assert!(!ui.take_redraw());
    let activation = ui.dispatch(Input::Key(Key::Space, KeyState::Up)).unwrap();
    assert_eq!(activation, id);
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Up)), None);
    let checked = ui.checkbox_change(activation).unwrap();
    assert!(checked);
    assert_eq!(
        ui.semantics().find(|node| node.id == id).unwrap().checked,
        Some(false)
    );
    ui.set_view(view(checked));
    assert!(ui.take_redraw());
    assert!(!ui.take_redraw());
    let item = ui.semantics().find(|node| node.focused).unwrap();
    assert_eq!(
        (item.id, item.checked, item.pressed),
        (id, Some(true), false)
    );
    assert_eq!(ui.checkbox_change(ElementId::checkbox("root", "off")), None);
    assert_eq!(ui.checkbox_change(ElementId::button("root", "done")), None);
    ui.dispatch(Input::Key(Key::BackTab, KeyState::Down));
    assert_eq!(
        ui.semantics().find(|node| node.focused).unwrap().id,
        ElementId::button("root", "done")
    );
}

#[test]
fn checkbox_pointer_clips_and_cancels_when_removed_or_disabled() {
    let mut ui = Ui::default();
    let id = ElementId::checkbox("root", "check");
    let view = |disabled| {
        Column::new("root", Rect::new(0, 0, 100, 22))
            .checkbox(Checkbox::new("check", "Click the label", true).disabled(disabled))
    };
    let down = Input::PointerDown { x: 65, y: 12 };
    let up = Input::PointerUp { x: 65, y: 12 };
    ui.set_view(view(false));
    assert!(ui.take_redraw());
    ui.dispatch(Input::PointerMove { x: 60, y: 12 });
    assert!(ui.take_redraw());
    ui.dispatch(Input::PointerMove { x: 65, y: 12 });
    assert!(!ui.take_redraw());
    ui.dispatch(down);
    assert!(ui.semantics().any(|node| node.id == id && node.pressed));
    assert_eq!(ui.dispatch(Input::PointerUp { x: 65, y: 22 }), None);
    ui.dispatch(down);
    ui.dispatch(Input::Cancel);
    assert_eq!(ui.dispatch(up), None);
    ui.dispatch(down);
    ui.set_view(view(false));
    let activation = ui.dispatch(up).unwrap();
    assert_eq!(activation, id);
    assert_eq!(ui.checkbox_change(activation), Some(false));
    ui.dispatch(down);
    ui.set_view(view(true));
    assert_eq!(ui.dispatch(up), None);
    assert!(
        ui.semantics()
            .all(|node| node.disabled && !node.focused && !node.pressed)
    );
    ui.set_view(view(false));
    ui.dispatch(down);
    ui.dispatch(Input::Key(Key::Space, KeyState::Down));
    ui.set_view(Column::new("root", VIEW));
    assert_eq!(ui.dispatch(up), None);
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Up)), None);
    assert!(ui.semantics().next().is_none());
    ui.set_view(view(false));
    ui.dispatch(down);
    ui.dispatch(Input::Key(Key::Space, KeyState::Down));
    ui.set_view(Column::new("root", VIEW).button(Button::themed("check", "Replacement")));
    assert_eq!(ui.dispatch(up), None);
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Up)), None);
    assert!(
        ui.semantics()
            .all(|node| node.checked.is_none() && !node.focused)
    );
}

#[test]
#[should_panic(expected = "duplicate sibling key")]
fn duplicate_sibling_keys_are_diagnosed() {
    Ui::default().set_view(
        Column::new("root", VIEW)
            .button(Button::new("a", "a", STYLE))
            .label(Label::new("a", "a", STYLE)),
    );
}
#[test]
fn logic_only_inspection_reads_clipped_bounds_and_stable_identity() {
    let mut ui = Ui::default();
    let view = |label| {
        Column::new("inspect", Rect::new(5, 10, 60, 34))
            .button(Button::new(
                "button",
                label,
                TextStyle::new(16, Color::rgb(0, 0, 0)),
            ))
            .label(Label::new(
                "hidden",
                "outside clip",
                TextStyle::new(16, Color::rgb(0, 0, 0)),
            ))
    };
    ui.set_view(view("before"));
    assert!(ui.dispatch(Input::Key(Key::Tab, KeyState::Down)).is_none());
    let before = ui.semantics().next().unwrap();
    let id = before.id;
    assert_eq!((id.scope(), id.key()), ("inspect", "button"));
    assert_eq!(ui.semantics().count(), 1);
    assert_eq!(before.bounds.edges(), [5, 10, 65, 44]);
    assert_eq!(before.layout_bounds.edges(), [5, 10, 65, 54]);
    assert!(before.focused);
    ui.set_view(view("after"));
    let after = ui.semantics().next().unwrap();
    assert_eq!(after.id, id);
    assert_eq!(after.label, "after");
    assert!(after.focused);
}
