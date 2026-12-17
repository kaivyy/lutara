//! Application-owned month navigation and selection without a renderer.
use lutara::prelude::*;

fn main() {
    let start = Date::new(2028, 2, 14).unwrap();
    let mut range = DateRange::Anchor(start);
    let mut month = start;
    let mut ui = Ui::default();
    for action in ["next_month", "day"] {
        let picker = range.picker("review", month);
        let view = Column::new("app", Rect::new(0, 0, 520, 600)).column(picker.view());
        ui.set_view(view);
        let target = ui
            .semantics()
            .find(|node| node.id.key() == action)
            .unwrap()
            .target;
        let id = ui.perform(target, Action::Activate).unwrap();
        match picker.change(id).unwrap() {
            DateChange::Browse(date) => month = date,
            DateChange::Select(date) => range = range.select(date),
        }
    }
    assert_eq!(
        range,
        DateRange::Complete {
            start,
            end: Date::new(2028, 3, 1).unwrap()
        }
    );
}
