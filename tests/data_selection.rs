use lutara::{
    Action, BytesHexSource, CellCoord, CellRange, Column, DataGrid, GridColumn, GridEvent, HexView,
    Rect, SimpleGridSource, Ui,
};
use std::sync::Arc;

#[test]
fn collapsing_a_range_at_the_same_focus_notifies_the_owner_once() {
    let rows = Arc::new(SimpleGridSource::new(
        vec![GridColumn::new("Name", 140)],
        vec![vec!["A".into()], vec!["B".into()]],
    ));
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("data", Rect::new(0, 0, 420, 300))
            .data_grid(DataGrid::new("table", "Team", rows)),
    );
    let node = ui.semantics().next().unwrap();
    let (id, target) = (node.id, node.target);
    ui.perform(
        target,
        Action::SelectRange {
            start_row: 0,
            start_col: 0,
            end_row: 1,
            end_col: 0,
        },
    );
    let collapse = Action::SelectCell { row: 1, col: 0 };
    ui.perform(target, collapse);
    let end = CellCoord::new(1, 0);
    assert_eq!(
        ui.grid_events(id),
        &[GridEvent::SelectionChanged {
            focus: Some(end),
            ranges: vec![CellRange::single(end)]
        }]
    );
    ui.perform(target, collapse);
    assert!(ui.grid_events(id).is_empty());
}

#[test]
fn hex_reveals_the_active_end_for_both_selection_directions() {
    let mut ui = Ui::default();
    let source = Arc::new(BytesHexSource::new(vec![0; 8192]));
    ui.set_view(
        Column::new("data", Rect::new(0, 0, 800, 300))
            .hex_view(HexView::new("bytes", "Buffer", source).height(180)),
    );
    for (start, end) in [(0, 8191), (8191, 0)] {
        let target = ui.semantics().next().unwrap().target;
        ui.perform(target, Action::SelectByteRange { start, end });
        let hex = ui.semantics().next().unwrap().hex.unwrap();
        assert_eq!(hex.caret_offset, end);
        assert!((hex.visible_range.0..hex.visible_range.1).contains(&end));
    }
}
