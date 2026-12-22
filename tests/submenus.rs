use lutara::prelude::*;

fn view() -> Column {
    Column::new("tools", Rect::new(0, 0, 760, 360)).overlay(
        Submenu::new("export", "Export")
            .branch(
                10,
                "Image",
                vec![
                    MenuItem::new(2, "Unavailable").disabled(true),
                    MenuItem::submenu(10, "Formats", vec![MenuItem::new(3, "PNG")]),
                ],
            )
            .branch(11, "Document", vec![MenuItem::new(3, "PDF")])
            .view(),
    )
}

fn activate(ui: &mut Ui, label: &str) -> Option<ElementId> {
    let target = ui
        .semantics()
        .find(|node| node.label == label)
        .unwrap()
        .target;
    ui.perform(target, Action::Activate)
}

fn key(ui: &mut Ui, key: Key) -> Option<ElementId> {
    let down = ui.dispatch(Input::Key(key, KeyState::Down));
    let up = ui.dispatch(Input::Key(key, KeyState::Up));
    down.or(up)
}

fn focused(ui: &Ui) -> &str {
    ui.semantics().find(|node| node.focused).unwrap().label
}

#[test]
fn nested_menu_keyboard_dispatch_and_rebuild() {
    let mut ui = Ui::default();
    ui.set_view(view());
    assert!(ui.semantics().all(|node| node.label != "PNG"));
    activate(&mut ui, "Export");
    assert_eq!(focused(&ui), "Image");
    assert_eq!(key(&mut ui, Key::ArrowRight), None);
    assert_eq!(focused(&ui), "Formats");
    assert!(
        ui.semantics()
            .any(|node| node.label == "Image" && node.expanded == Some(true))
    );
    key(&mut ui, Key::ArrowRight);
    assert_eq!(focused(&ui), "PNG");
    ui.set_view(view());
    assert_eq!(focused(&ui), "PNG");
    key(&mut ui, Key::ArrowLeft);
    assert_eq!(focused(&ui), "Formats");
    key(&mut ui, Key::Escape);
    assert_eq!(focused(&ui), "Image");
    key(&mut ui, Key::ArrowDown);
    assert_eq!(focused(&ui), "Document");
    key(&mut ui, Key::Enter);
    assert_eq!(focused(&ui), "PDF");
    let command = key(&mut ui, Key::Space).unwrap();
    assert_eq!(ui.menu_change(command).unwrap().key, 3);
    assert_eq!(command.key(), "export");
    assert_eq!(focused(&ui), "Export");
    assert!(ui.semantics().all(|node| node.role != Role::MenuItem));
}

fn click(ui: &mut Ui, label: &str) -> Option<ElementId> {
    let [l, t, r, b] = ui
        .semantics()
        .find(|node| node.label == label)
        .unwrap()
        .bounds
        .edges();
    let (x, y) = ((l + r) / 2, (t + b) / 2);
    ui.dispatch(Input::PointerDown { x, y });
    ui.dispatch(Input::PointerUp { x, y })
}

#[test]
fn pointer_switches_branches_and_dismisses_the_chain() {
    let mut ui = Ui::default();
    ui.set_view(view());
    click(&mut ui, "Export");
    assert!(click(&mut ui, "Image").is_none());
    assert_eq!(focused(&ui), "Formats");
    click(&mut ui, "Document");
    assert_eq!(focused(&ui), "PDF");
    assert!(ui.semantics().all(|node| node.label != "Formats"));
    ui.dispatch(Input::PointerDown { x: 740, y: 340 });
    assert!(ui.semantics().all(|node| node.role != Role::MenuItem));
    assert_eq!(focused(&ui), "Export");
}
