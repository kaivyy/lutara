//! Renderer-free example of demand-driven semantic hierarchy export and agent inspection.
use lutara::{Action, Column, Label, List, PasswordInput, Rect, Role, Row, Ui, Width};

fn dashboard_view(scroll: i32) -> Column {
    let header = Row::new("columns")
        .spacing(4, 8)
        .label(Label::themed("h0", "ID"))
        .width(Width::Fixed(72))
        .label(Label::themed("h1", "Status"));
    let table = List::new("jobs", "Jobs", 128, 1_000_000, 32, scroll)
        .header(header)
        .table(|row| {
            Row::new("job")
                .keyed(row as u64 + 1)
                .spacing(4, 8)
                .label(Label::themed("c0", format!("#{row}")))
                .width(Width::Fixed(72))
                .label(Label::themed("c1", "Ready"))
        });
    Column::new("workspace", Rect::new(0, 0, 420, 260))
        .spacing(12, 8)
        .password_input(PasswordInput::new("key", "Secret key", "hidden-value"))
        .scroll_area(table)
}

fn main() {
    let mut scroll = 0;
    let mut ui = Ui::default();
    ui.set_view(dashboard_view(scroll));

    // Export structured hierarchy on demand without GPU, screenshots, or JSON crates.
    let tree = ui.export_hierarchy();
    let text = tree.to_text();
    assert!(!text.contains("hidden-value"));
    assert!(text.contains("rows=1000000"));
    assert!(tree.node_count() < 20);

    // Page down the virtualized table via ordinary revision-scoped semantic dispatch.
    let table = tree.roots.iter().find(|n| n.role == Role::Table).unwrap();
    if let Some(id) = ui.perform(table.target, Action::PageDown)
        && let Some(next) = ui.scroll_change(id)
    {
        scroll = next;
        ui.set_view(dashboard_view(scroll));
    }

    print!("{}", ui.export_hierarchy());
}
