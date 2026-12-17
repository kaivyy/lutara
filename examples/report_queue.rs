//! Drive a dashboard using the same semantic actions as inspection tools.
use lutara::{Action, Column, List, Rect, Row, Ui};

fn dashboard(page: usize) -> Column {
    let jobs = List::new("queue", "Report queue", 120, 20, 40, 0).properties(|i| {
        let id = (page - 1) * 20 + i;
        (id as u64, format!("Job {}", id + 1), "Pending".into())
    });
    Column::new("dashboard", Rect::new(0, 0, 480, 400))
        .column(Column::statistic("pending", "Scheduled reports", "80"))
        .scroll_area(jobs)
        .row(Row::pagination("pages", page, 4))
}
fn main() {
    let mut ui = Ui::default();
    ui.set_view(dashboard(1));
    let next = ui
        .semantics()
        .find(|n| n.label == "Next" && n.actions.contains(&Action::Activate))
        .unwrap()
        .target;
    if let Some(id) = ui.perform(next, Action::Activate)
        && id.key() == "next"
    {
        ui.set_view(dashboard(2));
    }
    assert!(ui.semantics().any(|n| n.label == "Job 21"));
    assert!(ui.perform(next, Action::Activate).is_none());
}
