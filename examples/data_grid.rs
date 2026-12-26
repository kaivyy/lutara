//! Beginner-friendly virtualized DataGrid example (logic-only, GPU-free).
//! Demonstrates: basic SimpleGridSource, 100k x 128 lazy provider, styling,
//! inline cell editing, and agent-friendly semantic inspection.
use std::sync::Arc;

use lutara::{
    Action, BadgeVariant, CellAlign, CellContent, CellCoord, CellTone, Color, Column, DataGrid,
    DataGridSource, ElementId, GridColumn, GridEvent, GridStyle, Input, Key, KeyState, Label,
    LabelTone, Rect, SimpleGridSource, SortDirection, SurfaceStyle, Theme, Ui,
};

struct TelemetryMatrix {
    rows: usize,
    cols: usize,
}

impl DataGridSource for TelemetryMatrix {
    fn row_count(&self) -> usize {
        self.rows
    }

    fn col_count(&self) -> usize {
        self.cols
    }

    fn column(&self, col: usize) -> GridColumn {
        match col {
            0 => GridColumn::new("Row", 80)
                .align(CellAlign::Right)
                .sortable()
                .sort(SortDirection::Ascending),
            1 => GridColumn::new("Channel", 140).sortable().editable(),
            2 => GridColumn::new("Status", 96).align(CellAlign::Center),
            3 => GridColumn::new("Load %", 110).align(CellAlign::Right),
            _ => GridColumn::new(format!("Bin {}", col - 3), 88)
                .align(CellAlign::Right)
                .editable(),
        }
    }

    fn cell(&self, row: usize, col: usize, out: &mut CellContent<'_>) {
        match col {
            0 => {
                out.set_fmt(format_args!("#{row:06}"));
                out.tone(CellTone::Muted);
            }
            1 => {
                out.set_fmt(format_args!("CH-{:04}", row % 1024));
            }
            2 => {
                let ok = !row.is_multiple_of(7);
                out.set_text(if ok { "OK" } else { "WARN" });
                out.badge(if ok {
                    BadgeVariant::Success
                } else {
                    BadgeVariant::Warning
                });
            }
            3 => {
                let pct = ((row * 13 + 17) % 101) as u8;
                out.set_fmt(format_args!("{pct}%"));
                out.progress(pct);
            }
            _ => {
                let val = ((row + col * 19) % 997) as f32 * 0.1;
                out.set_fmt(format_args!("{val:.1}"));
            }
        }
    }
}

fn main() {
    // 1. Minimal beginner grid via SimpleGridSource
    let simple = Arc::new(SimpleGridSource::new(
        vec![
            GridColumn::new("Name", 140),
            GridColumn::new("Role", 120),
            GridColumn::new("Score", 80).align(CellAlign::Right),
        ],
        vec![
            vec!["Ayu".into(), "Lead".into(), "98".into()],
            vec!["Bima".into(), "Core".into(), "95".into()],
        ],
    ));

    // 2. Large 100,000 x 128 lazy virtualized grid (12.8M logical cells, zero per-cell widgets)
    let matrix = Arc::new(TelemetryMatrix {
        rows: 100_000,
        cols: 128,
    });
    let grid_style = GridStyle::new()
        .compact()
        .surface(SurfaceStyle::new().border(Color::rgb(52, 64, 84)).radius(8));

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 1280, 800))
            .theme(Theme::dark())
            .spacing(16, 12)
            .label(Label::themed("h1", "Lutara Virtualized DataGrid").tone(LabelTone::Heading))
            .data_grid(DataGrid::new("team", "Team Roster", simple).height(110))
            .data_grid(
                DataGrid::new("matrix", "100k x 128 Telemetry Matrix", matrix)
                    .height(520)
                    .frozen(2, 2)
                    .row_numbers(true)
                    .style(grid_style),
            ),
    );

    // 3. Agent-friendly semantic inspection + action dispatch
    let tree = ui.export_hierarchy();
    let grid_id = ElementId::data_grid("root", "matrix");
    let grid_node = tree
        .roots
        .iter()
        .find(|n| n.id == grid_id)
        .expect("matrix node");
    let sem = grid_node.grid.as_ref().expect("grid semantics");
    assert_eq!(sem.total_rows, 100_000);
    assert_eq!(sem.total_cols, 128);
    assert!(tree.node_count() <= 4);

    // Reveal a deep cell, start editing, update draft, and commit
    ui.perform(
        grid_node.target,
        Action::SelectCell {
            row: 48_000,
            col: 1,
        },
    );
    ui.perform(grid_node.target, Action::StartEdit);
    ui.dispatch(Input::Key(Key::End, KeyState::Down));
    ui.dispatch(Input::Text("_CAL"));
    ui.perform(grid_node.target, Action::CommitEdit);

    let events = ui.take_grid_events(grid_id);
    assert!(events.iter().any(|e| matches!(
        e,
        GridEvent::EditCommitted {
            coord: CellCoord { row: 48_000, col: 1 },
            value,
            ..
        } if value.ends_with("_CAL")
    )));
    println!(
        "data_grid example passed: {}x{} grid, semantic_nodes={}, events={}",
        sem.total_rows,
        sem.total_cols,
        tree.node_count(),
        events.len()
    );
}
