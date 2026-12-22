use lutara::prelude::*;
use lutara_ui::__platform::propose_dropped_file;
use std::path::PathBuf;

fn view(other: Option<bool>) -> Column {
    let mut view = Column::new("files", Rect::new(0, 0, 600, 450)).column(
        FileUpload::new("assets", "Assets")
            .native_drop(true)
            .browse_label("Browse assets")
            .view(),
    );
    if let Some(disabled) = other {
        view = view.column(
            FileUpload::new("documents", "Documents")
                .native_drop(true)
                .browse_label("Browse documents")
                .disabled(disabled)
                .view(),
        );
    }
    view.overlay(Overlay::dialog("confirm", "Confirm", "Continue?"))
}

#[test]
fn window_drop_proposes_one_path_without_opening_it_or_exposing_it_in_inspection() {
    let mut ui = Ui::default();
    ui.set_view(view(Some(true)));
    let path = PathBuf::from("nonexistent-test-asset.txt");
    let target = propose_dropped_file(&mut ui, path.clone()).unwrap();
    assert_eq!(target.key(), "browse");
    assert!(
        ui.semantics()
            .all(|node| !node.label.contains("nonexistent"))
    );
    assert_eq!(ui.take_dropped_file(target), Some(path.clone()));
    assert_eq!(ui.take_dropped_file(target), None);

    assert_eq!(propose_dropped_file(&mut ui, path), Some(target));
    ui.set_view(view(None));
    assert_eq!(ui.take_dropped_file(target), None);
}

#[test]
fn window_drop_requires_an_unambiguous_target_and_obeys_modal_blocking() {
    let mut ui = Ui::default();
    ui.set_view(view(Some(false)));
    let path = PathBuf::from("development-fixture.png");
    assert_eq!(propose_dropped_file(&mut ui, path.clone()), None);

    let documents = ui
        .semantics()
        .find(|node| node.label == "Browse documents")
        .unwrap();
    let id = documents.id;
    ui.dispatch(Input::Focus(documents.target));
    assert_eq!(propose_dropped_file(&mut ui, path.clone()), Some(id));

    let dialog = ui
        .semantics()
        .find(|node| node.id.key() == "confirm")
        .unwrap()
        .target;
    ui.perform(dialog, Action::Activate);
    assert_eq!(ui.take_dropped_file(id), None);
    assert_eq!(propose_dropped_file(&mut ui, path), None);
}

#[test]
fn same_key_in_two_windows_keeps_drop_proposals_separate() {
    let mut a = Ui::default();
    let mut b = Ui::default();
    a.set_view(view(None));
    b.set_view(view(None));
    let id = propose_dropped_file(&mut b, "second.txt".into()).unwrap();
    assert!(a.take_dropped_file(id).is_none());
    assert_eq!(propose_dropped_file(&mut a, "first.txt".into()), Some(id));
    a.dispatch(Input::Cancel);
    assert_eq!(b.take_dropped_file(id), Some("second.txt".into()));
    assert!(a.take_dropped_file(id).is_none());
}
