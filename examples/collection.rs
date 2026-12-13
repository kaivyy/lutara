//! Navigate a virtualized table with app-owned scroll and selection state.
use lutara::{
    CollectionItem, Column, Input, Key, KeyState, Label, List, Rect, Role, Row, Ui, Width,
};

const ROWS: usize = 10_000;

fn view(offset: i32, selected: Option<u64>) -> Column {
    let header = Row::new("columns")
        .spacing(4, 8)
        .label(Label::themed("no", "No."))
        .width(Width::Fixed(64))
        .label(Label::themed("name", "Track"));
    let table = List::new("library", "Tracks", 120, ROWS, 30, offset)
        .selected(selected)
        .header(header)
        .table(|i| {
            Row::new("track")
                .keyed(i as u64 + 1)
                .spacing(4, 8)
                .label(Label::themed("no", format!("{:05}", i + 1)))
                .width(Width::Fixed(64))
                .label(Label::themed("name", format!("Recording {}", i + 1)))
        });
    Column::new("page", Rect::new(0, 0, 320, 180)).scroll_area(table)
}

fn main() {
    let mut ui = Ui::default();
    let mut offset = 0;
    let mut selected = None;
    ui.set_view(view(offset, selected));

    // Tab enters the table at one active row; End jumps to the last unmounted record.
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    if let Some(owner) = ui.dispatch(Input::Key(Key::End, KeyState::Down))
        && let Some(next_offset) = ui.scroll_change(owner)
    {
        offset = next_offset;
        ui.set_view(view(offset, selected));
    }

    // Activate the revealed row with Enter and commit the application-owned key.
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    if let Some(row) = ui.dispatch(Input::Key(Key::Enter, KeyState::Up)) {
        selected = row.item();
        ui.set_view(view(offset, selected));
    }

    let table = ui.semantics().find(|n| n.role == Role::Table).unwrap();
    let scroll = table.scroll.unwrap();
    let headers: Vec<_> = ui
        .children(Some(table.id))
        .filter(|n| n.role == Role::ColumnHeader)
        .collect();
    let focused_row = ui
        .children(Some(table.id))
        .find(|n| n.role == Role::Row && n.focused)
        .unwrap();
    let first_cell = ui.children(Some(focused_row.id)).next().unwrap();
    assert_eq!(scroll.count, Some(ROWS));
    assert_eq!(scroll.mounted, 4);
    assert_eq!(selected, Some(ROWS as u64));
    assert_eq!(
        first_cell.collection,
        Some(CollectionItem {
            row: ROWS - 1,
            column: Some(0),
            header: Some(headers[0].id),
        })
    );
    println!("Revealed and selected row {} of {ROWS}", selected.unwrap());
}
