use super::*;

const WIDE: Rect = Rect::new(0, 0, 240, 460);
const FIRST: ElementId = ElementId::radio_option("density", "first");
const THIRD: ElementId = ElementId::radio_option("density", "third");
const SECOND_GROUP: ElementId = ElementId::radio_option("color", "first");
const SWITCH: ElementId = ElementId::switch("prefs", "preview");

fn density(selected: Option<&'static str>) -> RadioGroup {
    RadioGroup::new("density", "Density", selected)
        .option(RadioOption::new("first", "First"))
        .option(RadioOption::new("blocked", "Unavailable").disabled(true))
        .option(RadioOption::new("third", "Third"))
}

fn view(bounds: Rect, radio: RadioGroup, on: bool, switch_disabled: bool) -> Column {
    Column::new("prefs", bounds)
        .radio_group(radio)
        .radio_group(
            RadioGroup::new("color", "Color", Some("first"))
                .option(RadioOption::new("first", "Shared key")),
        )
        .switch(Switch::new("preview", "Preview", on).disabled(switch_disabled))
}

fn key(ui: &mut Ui, key: Key) -> Option<ElementId> {
    ui.dispatch(Input::Key(key, KeyState::Down))
}

fn focused(ui: &Ui) -> Option<ElementId> {
    ui.semantics().find(|node| node.focused).map(|node| node.id)
}

fn selection(ui: &Ui, scope: &'static str) -> Option<&'static str> {
    let group = ui
        .semantics()
        .find(|node| node.id == ElementId::radio_group(scope))
        .unwrap();
    assert_eq!(group.role, Role::RadioGroup);
    let Some(RadioState::Group { selected }) = group.radio else {
        panic!("expected group")
    };
    selected
}

fn point(ui: &Ui, id: ElementId) -> (i32, i32) {
    let [l, t, r, b] = ui
        .semantics()
        .find(|node| node.id == id)
        .unwrap()
        .bounds
        .edges();
    (l + (r - l) / 2, t + (b - t) / 2)
}

#[test]
fn arrows_wrap_and_skip_unavailable_options_without_committing() {
    let mut ui = Ui::default();
    ui.set_view(view(WIDE, density(Some("third")), false, false));
    key(&mut ui, Key::Tab);
    assert_eq!(focused(&ui), Some(THIRD));
    let id = key(&mut ui, Key::ArrowDown).unwrap();
    assert_eq!(id, FIRST);
    assert_eq!(
        ui.radio_change(id),
        Some(RadioChange {
            group: ElementId::radio_group("density"),
            option: FIRST
        })
    );
    assert_eq!(selection(&ui, "density"), Some("third"));
    assert_eq!(selection(&ui, "color"), Some("first"));
    assert_eq!(focused(&ui), Some(FIRST));
    // Traversal exits even when focus differs from the group's tab entry.
    key(&mut ui, Key::Tab);
    assert_eq!(focused(&ui), Some(SECOND_GROUP));
    key(&mut ui, Key::BackTab);
    assert_eq!(focused(&ui), Some(THIRD));
    assert_eq!(key(&mut ui, Key::ArrowLeft), Some(FIRST));
    assert_eq!(key(&mut ui, Key::ArrowRight), None); // Already committed target.
    assert_eq!(focused(&ui), Some(THIRD));
}

#[test]
fn missing_disabled_and_clipped_selections_preserve_the_application_value() {
    let mut ui = Ui::default();
    for (height, selected) in [(460, "missing"), (460, "blocked"), (66, "third")] {
        ui.set_view(view(
            Rect::new(0, 0, 200, height),
            density(Some(selected)),
            false,
            false,
        ));
        key(&mut ui, Key::Tab);
        assert_eq!(focused(&ui), Some(FIRST));
        assert_eq!(selection(&ui, "density"), Some(selected));
        if height == 66 {
            assert_eq!(key(&mut ui, Key::ArrowDown), None);
            assert!(ui.radio_change(THIRD).is_none());
            assert!(!ui.semantics().any(|node| node.id == THIRD));
        }
        ui.dispatch(Input::PointerDown { x: 241, y: 0 });
    }
    ui.set_view(view(
        WIDE,
        density(Some("first")).disabled(true),
        false,
        false,
    ));
    key(&mut ui, Key::Tab);
    assert_eq!(focused(&ui), Some(SECOND_GROUP));
    assert_eq!(selection(&ui, "density"), Some("first"));
    assert!(
        ui.semantics()
            .filter(|node| node.id.scope() == "density")
            .all(|node| node.disabled)
    );
}

#[test]
fn reorder_keeps_option_identity_and_removed_press_is_cancelled() {
    let mut ui = Ui::default();
    ui.set_view(view(WIDE, density(None), false, false));
    key(&mut ui, Key::Tab);
    key(&mut ui, Key::Space);
    ui.set_view(view(
        WIDE,
        RadioGroup::new("density", "Density", None)
            .option(RadioOption::new("third", "Third"))
            .option(RadioOption::new("first", "First")),
        false,
        false,
    ));
    assert_eq!(focused(&ui), Some(FIRST));
    assert_eq!(
        ui.dispatch(Input::Key(Key::Space, KeyState::Up)),
        Some(FIRST)
    );
    let (x, y) = point(&ui, FIRST);
    ui.dispatch(Input::PointerDown { x, y });
    ui.set_view(view(
        WIDE,
        RadioGroup::new("density", "Density", Some("first"))
            .option(RadioOption::new("third", "Third")),
        false,
        false,
    ));
    assert_eq!(focused(&ui), None);
    assert_eq!(ui.dispatch(Input::PointerUp { x, y }), None);
    assert_eq!(selection(&ui, "density"), Some("first"));
}

#[test]
fn switch_reuses_pointer_and_space_without_changing_committed_state() {
    let mut ui = Ui::default();
    ui.set_view(view(WIDE, density(Some("third")), false, false));
    let (x, y) = point(&ui, SWITCH);
    assert!(ui.take_redraw());
    ui.dispatch(Input::PointerMove { x, y });
    assert!(ui.take_redraw());
    ui.dispatch(Input::PointerMove { x: x + 1, y });
    assert!(!ui.needs_redraw());
    ui.dispatch(Input::PointerDown { x, y });
    assert!(
        ui.semantics()
            .any(|node| node.id == SWITCH && node.pressed && node.checked == Some(false))
    );
    assert_eq!(ui.dispatch(Input::PointerUp { x, y }), Some(SWITCH));
    assert_eq!(ui.switch_change(SWITCH), Some(true));
    assert_eq!(ui.checkbox_change(SWITCH), None);
    assert!(
        ui.semantics()
            .any(|node| node.id == SWITCH && node.checked == Some(false))
    );
    ui.set_view(view(WIDE, density(Some("third")), true, false));
    key(&mut ui, Key::Space);
    ui.dispatch(Input::Key(Key::Space, KeyState::Repeat));
    assert_eq!(
        ui.dispatch(Input::Key(Key::Space, KeyState::Up)),
        Some(SWITCH)
    );
    assert_eq!(ui.switch_change(SWITCH), Some(false));
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Up)), None);
    key(&mut ui, Key::Space);
    ui.set_view(view(WIDE, density(Some("third")), true, true));
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Up)), None);
    assert!(ui.switch_change(SWITCH).is_none());
    assert_eq!(focused(&ui), None);
}

#[test]
fn pointer_radio_proposes_only_a_different_live_option() {
    let mut ui = Ui::default();
    ui.set_view(view(WIDE, density(Some("first")), false, false));
    for (id, expected) in [
        (FIRST, None),
        (THIRD, Some(THIRD)),
        (ElementId::radio_option("density", "blocked"), None),
    ] {
        let (x, y) = point(&ui, id);
        ui.dispatch(Input::PointerDown { x, y });
        assert_eq!(ui.dispatch(Input::PointerUp { x, y }), expected);
    }
    let group = ui
        .semantics()
        .find(|n| n.id == ElementId::radio_group("density"))
        .unwrap();
    let selected: Vec<_> = ui
        .semantics()
        .filter(|n| {
            n.id.scope() == "density"
                && matches!(n.radio, Some(RadioState::Option { selected: true, .. }))
        })
        .collect();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].id, FIRST);
    assert!(group.layout_bounds.edges()[3] > selected[0].layout_bounds.edges()[3]);
}
