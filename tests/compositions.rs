use lutara::{Action, Column, Input, Key, KeyState, List, Overlay, Rect, Row, Ui};
fn root() -> Column {
    Column::new("app", Rect::new(0, 0, 640, 700))
}
#[test]
fn date_and_time_reject_invalid_commits() {
    for y in [0, 1900, 2023, 10000] {
        assert!(Row::date_picker("date", y, 2, 29).is_none());
    }
    for y in [2000, 2024] {
        assert!(Row::date_picker("date", y, 2, 29).is_some());
    }
    for (m, d) in [(0, 1), (13, 1), (1, 0), (4, 31)] {
        assert!(Row::date_picker("date", 2024, m, d).is_none());
    }
    assert!(Row::time_picker("time", 24, 0).is_none());
    assert!(Row::time_picker("time", 0, 60).is_none());
    let mut ui = Ui::default();
    ui.set_view(root().row(Row::time_picker("time", 23, 59).unwrap()));
    assert_eq!(
        ui.semantics().filter_map(|n| n.number).collect::<Vec<_>>(),
        [23, 59]
    );
}
#[test]
fn range_proposes_without_crossing_or_mutating() {
    assert!(Column::range_slider("r", "Gain", 1..=2, 1..=1).is_none());
    let mut ui = Ui::default();
    let view = |a, b| root().column(Column::range_slider("r", "Gain", a..=b, 0..=100).unwrap());
    ui.set_view(view(39, 40));
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    let id = ui.dispatch(Input::Key(Key::End, KeyState::Down)).unwrap();
    assert_eq!(ui.slider_change(id), Some(40));
    let node = ui.semantics().find(|n| n.id == id).unwrap();
    let target = node.target;
    assert_eq!(node.slider.unwrap().value, 39);
    ui.set_view(view(40, 40));
    assert!(ui.semantics().any(|n| n.id == id && n.focused));
    assert_eq!(ui.perform(target, Action::Increment), None);
    ui.set_view(view(0, 0));
    assert!(ui.semantics().any(|n| n.id == id && n.disabled));
    ui.set_view(view(100, 100));
    assert!(ui.semantics().any(|n| n.id.key() == "upper" && n.disabled));
}
#[test]
fn pagination_edges_disable_and_reject_stale_actions() {
    let mut ui = Ui::default();
    ui.set_view(root().row(Row::pagination("p", 1, usize::MAX)));
    let next = ui
        .semantics()
        .find(|n| n.id.key() == "next")
        .unwrap()
        .target;
    assert_eq!(ui.perform(next, Action::Activate).unwrap().key(), "next");
    ui.set_view(root().row(Row::pagination("p", usize::MAX, 0)));
    assert_eq!(ui.perform(next, Action::Activate), None);
    assert_eq!(ui.semantics().filter(|n| n.disabled).count(), 2);
}
#[test]
fn confirmation_escape_never_proposes_confirmation() {
    let mut ui = Ui::default();
    ui.set_view(root().overlay(Overlay::confirmation(
        "remove",
        "Remove",
        "Remove file?",
        "Remove",
    )));
    for _ in 0..32 {
        let trigger = ui.semantics().find(|n| n.id.key() == "remove").unwrap();
        let id = trigger.id;
        ui.perform(trigger.target, Action::Activate);
        assert!(ui.semantics().any(|n| n.option == Some(1)));
        ui.dispatch(Input::Key(Key::Escape, KeyState::Down));
        assert!(ui.menu_change(id).is_none());
        assert!(ui.semantics().any(|n| n.id == id && n.focused));
    }
}
#[test]
fn virtual_choices_and_properties_only_request_visible_records() {
    let mut ui = Ui::default();
    let mut calls = 0;
    let choices = List::new("choices", "Tracks", 120, 1_000_000, 40, 20).checklist(|i| {
        calls += 1;
        (i as u64 + 1, format!("Track {i}"), false, i == 0)
    });
    assert_eq!(calls, 4);
    ui.set_view(root().scroll_area(choices));
    let target = ui
        .semantics()
        .find(|n| n.label == "Track 1")
        .unwrap()
        .target;
    let id = ui.perform(target, Action::Activate).unwrap();
    assert_eq!(id.item(), Some(2));
    assert_eq!(ui.checkbox_change(id), Some(true));
    let empty = List::new("props", "Fields", 100, 0, 30, 0).properties(|_| unreachable!());
    ui.set_view(root().scroll_area(empty));
    assert!(ui.perform(target, Action::Activate).is_none());
}
#[cfg(feature = "editor")]
#[test]
fn aligned_diff_only_mounts_visible_pairs() {
    use lutara::editor::{DiffRow, diff_view};
    let mut ui = Ui::default();
    let view = diff_view(List::new("d", "Diff", 120, 100000, 40, 0), |i| {
        (
            i as u64,
            match i {
                0 => DiffRow::Removed(""),
                1 => DiffRow::Added(""),
                2 => DiffRow::Pair("α", "β"),
                _ => unreachable!(),
            },
        )
    });
    ui.set_view(root().scroll_area(view));
    for label in ["Removed", "Added", "Changed", "α", "β"] {
        assert!(ui.semantics().any(|n| n.label == label));
    }
}
#[cfg(feature = "visualization")]
#[test]
fn tiny_and_extreme_histograms_and_invalid_quotes() {
    use lutara::{Color, Scene, plot::Axis, visual::Chart};
    for (lo, hi) in [(-f64::MAX, f64::MAX), (-1e-16, 1e-16)] {
        let bins = Chart::histogram_bins(&[lo, 0., hi, f64::NAN], lo, hi, 2);
        assert_eq!(bins, [(lo, 0., 1), (0., hi, 2)]);
    }
    assert!(Chart::histogram_bins(&[], 0., 0., 3).is_empty());
    let axis = Axis::new(0., 10.).unwrap();
    let chart = Chart::new(Rect::new(0, 0, 160, 100), axis, axis).unwrap();
    let mut scene = Scene::default();
    let color = Color::rgb(0, 0, 0);
    assert!(!chart.candle(&mut scene, 2., 1., [3., 1., 2., 4.], color));
    assert!(!chart.candle(&mut scene, 1e18, 1., [3., 5., 2., 4.], color));
    assert!(!chart.candle(&mut scene, 2., 2e8, [3., 5., 2., 4.], color));
    assert!(chart.candle(&mut scene, 2., 1., [3., 5., 2., 4.], color));
}
#[cfg(feature = "editor")]
#[test]
fn selected_stop_and_bounded_asset_queries() {
    use lutara::{Color, Ramp, editor::*};
    let stop = (42, Color::rgb(1, 2, 3));
    assert!(gradient_editor("r", Ramp::Vertical, &[stop, stop], usize::MAX).is_err());
    let (_, fields) = gradient_editor("r", Ramp::Horizontal, &[stop; 3], 1).unwrap();
    let mut ui = Ui::default();
    ui.set_view(root().column(fields));
    assert!(ui.semantics().any(|n| n.label == "Position fixed at 42%"));
    let model = AssetBrowserState {
        query: "ONE".into(),
        ..Default::default()
    };
    let assets = [AssetMeta {
        id: 7,
        revision: 1,
        name: "Stone".into(),
        kind: AssetKind::Image,
        dimensions: None,
        bytes: 0,
    }];
    assert_eq!(model.matches(&assets).next(), Some(&assets[0]));
    let mut commands = CommandRegistry::default();
    for key in ["old", "next", "best"] {
        commands.register(CommandSpec {
            id: CommandId(key),
            label: key.into(),
            category: "Files",
            shortcut: None,
            enabled: key == "best",
        });
    }
    assert_eq!(
        commands
            .search("", 2)
            .iter()
            .map(|c| c.id.0)
            .collect::<Vec<_>>(),
        ["best", "old"]
    );
}

#[test]
fn drafts_are_bounded_and_only_target_numeric_children() {
    for value in ["12\n", "１２", "123456789012", "9.0", "--2"] {
        assert!(
            Row::time_picker("time", 10, 0)
                .unwrap()
                .numeric_draft("minute", value.into())
                .is_none()
        );
    }
    assert!(
        Row::new("credentials")
            .password_input(lutara::PasswordInput::new("pw", "Password", ""))
            .numeric_draft("pw", "42".into())
            .is_none()
    );
    let mut ui = Ui::default();
    let time = Row::time_picker("time", 10, 5)
        .unwrap()
        .numeric_draft("minute", "06".into())
        .unwrap();
    ui.set_view(root().row(time));
    let minute = ui.semantics().find(|n| n.id.key() == "minute").unwrap();
    assert_eq!(minute.number, Some(5));
    assert_eq!(minute.editable.unwrap().value, "06");
}

#[test]
fn search_and_workflow_actions_follow_the_committed_snapshot() {
    assert!(Row::stepper("steps", &[], 0).is_none());
    assert!(Row::stepper("steps", &["Review"], 1).is_none());
    let view = |query: &str, step| {
        root()
            .row(Row::search_field("filter", "Recipients", query))
            .row(Row::stepper("steps", &["Prepare", "Review"], step).unwrap())
    };
    let mut ui = Ui::default();
    ui.set_view(view("", 0));
    for key in ["clear", "back"] {
        let node = ui.semantics().find(|n| n.id.key() == key).unwrap();
        assert!(node.disabled);
        assert!(ui.perform(node.target, Action::Activate).is_none());
    }
    assert!(ui.semantics().any(|n| n.progress == Some(50)));
    ui.set_view(view("Ayu", 1));
    assert!(ui.semantics().any(|n| n.progress == Some(100)));
    let clear = ui
        .semantics()
        .find(|n| n.id.key() == "clear")
        .unwrap()
        .target;
    assert_eq!(ui.perform(clear, Action::Activate).unwrap().key(), "clear");
    assert!(
        ui.semantics()
            .any(|n| n.editable.is_some_and(|v| v.value == "Ayu"))
    );
    ui.set_view(root().column(Column::empty_state(
        "none",
        "No matches",
        "Change filters",
        lutara::Button::themed("reset", "Reset"),
    )));
    assert!(ui.perform(clear, Action::Activate).is_none());
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    assert!(ui.semantics().any(|n| n.focused && n.id.key() == "reset"));
}
