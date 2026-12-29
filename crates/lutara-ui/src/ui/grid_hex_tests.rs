use std::sync::{
    Arc,
    atomic::{AtomicU64, AtomicUsize, Ordering},
};

use super::*;
use crate::{BadgeVariant, Color, Rect, SurfaceStyle, Theme};
use lutara_core::{Electric, Glow, Light};

struct ProceduralGrid {
    rows: usize,
    cols: usize,
    rev: AtomicU64,
    id_shift: AtomicU64,
    cell_calls: AtomicUsize,
}

impl ProceduralGrid {
    fn new(rows: usize, cols: usize) -> Arc<Self> {
        Arc::new(Self {
            rows,
            cols,
            rev: AtomicU64::new(1),
            id_shift: AtomicU64::new(0),
            cell_calls: AtomicUsize::new(0),
        })
    }
}

impl DataGridSource for ProceduralGrid {
    fn row_count(&self) -> usize {
        self.rows
    }

    fn col_count(&self) -> usize {
        self.cols
    }

    fn row_id(&self, row: usize) -> u64 {
        (row as u64).wrapping_add(self.id_shift.load(Ordering::Relaxed))
    }

    fn revision(&self) -> u64 {
        self.rev.load(Ordering::Relaxed)
    }

    fn column(&self, col: usize) -> GridColumn {
        let title = match col {
            0 => "ID".to_string(),
            1 => "Signal".to_string(),
            2 => "Status".to_string(),
            3 => "Load %".to_string(),
            _ => format!("C{col}"),
        };
        let mut meta = GridColumn::new(title, if col == 0 { 72 } else { 96 })
            .width_bounds(48, 260)
            .align(if col == 0 || col >= 3 {
                CellAlign::Right
            } else {
                CellAlign::Left
            })
            .sortable()
            .sort(if col == 0 {
                SortDirection::Ascending
            } else {
                SortDirection::None
            });
        if col == 1 || col == 4 {
            meta = meta.editable();
        }
        meta
    }

    fn cell(&self, row: usize, col: usize, out: &mut CellContent<'_>) {
        self.cell_calls.fetch_add(1, Ordering::Relaxed);
        match col {
            0 => {
                out.set_fmt(format_args!("R{:06}", row));
            }
            1 => {
                out.set_fmt(format_args!("SIG-{row}"));
            }
            2 => {
                out.set_text(if row.is_multiple_of(2) { "OK" } else { "WARN" });
                out.badge(if row.is_multiple_of(2) {
                    BadgeVariant::Success
                } else {
                    BadgeVariant::Warning
                });
            }
            3 => {
                let pct = ((row * 17) % 101) as u8;
                out.set_fmt(format_args!("{pct}%"));
                out.progress(pct);
            }
            _ => {
                out.set_fmt(format_args!("{}:{}", row, col));
            }
        }
    }
}

struct ProceduralHex {
    len: u64,
    rev: AtomicU64,
    read_calls: AtomicUsize,
    last_read_len: AtomicUsize,
}

impl ProceduralHex {
    fn new(len: u64) -> Arc<Self> {
        Arc::new(Self {
            len,
            rev: AtomicU64::new(1),
            read_calls: AtomicUsize::new(0),
            last_read_len: AtomicUsize::new(0),
        })
    }
}

impl HexSource for ProceduralHex {
    fn len(&self) -> u64 {
        self.len
    }

    fn revision(&self) -> u64 {
        self.rev.load(Ordering::Relaxed)
    }

    fn read_range(&self, offset: u64, out: &mut [u8]) -> usize {
        self.read_calls.fetch_add(1, Ordering::Relaxed);
        if offset >= self.len {
            self.last_read_len.store(0, Ordering::Relaxed);
            return 0;
        }
        let avail = (self.len - offset).min(out.len() as u64) as usize;
        for (i, slot) in out[..avail].iter_mut().enumerate() {
            let addr = offset + i as u64;
            *slot = ((addr.wrapping_mul(31) ^ (addr >> 8)) & 0xFF) as u8;
        }
        self.last_read_len.store(avail, Ordering::Relaxed);
        avail
    }

    fn highlight(&self, offset: u64) -> HexHighlight {
        if offset.is_multiple_of(16) {
            HexHighlight::Accent
        } else {
            HexHighlight::None
        }
    }
}

#[test]
fn universal_surface_style_and_accents_across_controls() {
    let custom = SurfaceStyle::new()
        .fill(Color::rgb(26, 30, 42))
        .border(Color::rgb(90, 120, 210))
        .focus(Color::rgb(130, 170, 255))
        .state_fills(Color::rgb(36, 42, 58), Color::rgb(20, 24, 34))
        .radius(10)
        .elevation(12);

    let grid_src = ProceduralGrid::new(10, 4);
    let hex_src = Arc::new(BytesHexSource::new(vec![0x41, 0x42, 0x00, 0xFF]));

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 960, 760))
            .spacing(12, 10)
            .theme(Theme::dark())
            .button(
                Button::themed("cta", "Apply")
                    .surface(custom)
                    .accent(Glow::soft())
                    .spring(Spring::default()),
            )
            .text_input(
                TextInput::new("filter", "Filter", "rpm > 3000")
                    .surface(custom)
                    .accent(Light::pointer()),
            )
            .card(
                Card::new(
                    "Panel",
                    Column::nested("panel")
                        .spacing(8, 6)
                        .label(Label::themed("lbl", "Reusable surface")),
                )
                .surface(custom)
                .accent(Electric::border()),
            )
            .data_grid(
                DataGrid::new("tbl", "Calibration", grid_src)
                    .height(160)
                    .surface(custom)
                    .accent(Glow::soft()),
            )
            .hex_view(
                HexView::new("rom", "Firmware", hex_src)
                    .height(160)
                    .surface(custom)
                    .accent(Glow::soft()),
            ),
    );

    assert!(ui.effect_diagnostics().is_empty());
    let tree = ui.export_hierarchy();
    assert!(tree.roots.iter().any(|n| n.role == Role::Button));
    assert!(tree.roots.iter().any(|n| n.role == Role::TextInput));
    assert!(tree.roots.iter().any(|n| n.role == Role::Card));
    assert!(tree.roots.iter().any(|n| n.role == Role::DataGrid));
    assert!(tree.roots.iter().any(|n| n.role == Role::HexView));
}

#[cfg(feature = "text")]
fn test_text() -> crate::TextEngine {
    crate::TextEngine::new(
        include_bytes!(
            "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        ),
        "IBM Plex Sans",
    )
    .unwrap()
}

#[cfg(feature = "text")]
#[test]
fn append_ui_sync_reconciles_manual_scene_accent_budget_automatically() {
    use crate::Scene;

    let mut text = test_text();
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 400, 200))
            .button(Button::themed("go", "Go").accent(Electric::charged().animate(1.0))),
    );
    assert!(ui.next_frame().is_some());

    // Fill all 64 slots manually BEFORE appending UI — append_ui_sync auto-syncs budget!
    let mut full = Scene::default();
    let b = Rect::new(0, 0, 40, 40);
    for _ in 0..Scene::MAX_ACCENTS {
        assert!(full.accent(b, b, 4, Glow::soft()));
    }
    assert_eq!(full.remaining_accents(), 0);
    text.append_ui_sync(&mut full, &mut ui).unwrap();
    assert_eq!(
        ui.next_frame(),
        None,
        "animated UI accent must not hold a clock deadline when manual scene used all 64 slots"
    );
    assert!(
        ui.effect_diagnostics()
            .iter()
            .any(|d| d.limit == crate::EffectLimit::SceneAccents && d.capacity == 0)
    );

    // Drop manual prefix to 63 slots -> append_ui_sync restores the 1 available slot automatically!
    let mut room = Scene::default();
    for _ in 0..(Scene::MAX_ACCENTS - 1) {
        assert!(room.accent(b, b, 4, Glow::soft()));
    }
    assert_eq!(room.remaining_accents(), 1);
    text.append_ui_sync(&mut room, &mut ui).unwrap();
    assert!(ui.effect_diagnostics().is_empty());
    assert!(ui.next_frame().is_some());
}

#[test]
fn data_grid_100k_by_128_virtualization_frozen_quadrants_and_selection() {
    let src = ProceduralGrid::new(100_000, 128);
    let mut ui = Ui::default();
    let id = ElementId::data_grid("root", "grid");

    ui.set_view(
        Column::new("root", Rect::new(0, 0, 900, 500)).data_grid(
            DataGrid::new("grid", "Big Matrix", src.clone())
                .height(460)
                .row_height(26)
                .header_height(30)
                .frozen(2, 2)
                .row_numbers(true)
                .scroll(1_200, 500_000),
        ),
    );

    // Hierarchy must stay O(1) — never materializes 12.8M cell nodes!
    let tree = ui.export_hierarchy();
    assert_eq!(tree.node_count(), 1);
    let gsem = tree.roots[0].grid.as_ref().expect("grid semantics");
    assert_eq!(gsem.total_rows, 100_000);
    assert_eq!(gsem.total_cols, 128);
    assert_eq!(gsem.frozen_rows, 2);
    assert_eq!(gsem.frozen_cols, 2);
    assert!(gsem.visible_rows.1 - gsem.visible_rows.0 <= 24);
    assert!(gsem.visible_cols.1 - gsem.visible_cols.0 <= 16);
    assert!(gsem.visible_rows.0 > 18_000);
    assert!(gsem.visible_cols.0 >= 10);
    assert!(tree.to_text().contains("grid=100000x128 frozen=(2,2)"));

    // Verify hit-testing in all 4 frozen/scrolled quadrants:
    // 1) Top-left frozen corner (row 0, col 0): x past 54px row header -> ~70, y past 30px col header -> ~42
    ui.dispatch(Input::PointerDown { x: 70, y: 42 });
    ui.dispatch(Input::PointerUp { x: 70, y: 42 });
    let ev = ui.take_grid_events(id);
    assert!(ev.iter().any(|e| matches!(
        e,
        GridEvent::SelectionChanged {
            focus: Some(CellCoord { row: 0, col: 0 }),
            ..
        }
    )));

    // 2) Top-right frozen row, scrolled col (row 1, col >= 10): x=450, y=68
    ui.dispatch(Input::PointerDown { x: 450, y: 68 });
    ui.dispatch(Input::PointerUp { x: 450, y: 68 });
    let ev = ui.take_grid_events(id);
    let tr = ev.iter().find_map(|e| match e {
        GridEvent::SelectionChanged { focus: Some(c), .. } => Some(*c),
        _ => None,
    });
    assert!(tr.is_some_and(|c| c.row == 1 && c.col >= 10));

    // 3) Bottom-left scrolled row, frozen col (row > 18_000, col 1): x=150, y=200
    ui.dispatch(Input::PointerDown { x: 150, y: 200 });
    ui.dispatch(Input::PointerUp { x: 150, y: 200 });
    let ev = ui.take_grid_events(id);
    let bl = ev.iter().find_map(|e| match e {
        GridEvent::SelectionChanged { focus: Some(c), .. } => Some(*c),
        _ => None,
    });
    assert!(bl.is_some_and(|c| c.row > 18_000 && c.col == 1));

    // 4) Bottom-right scrolled body (row > 18_000, col >= 10): x=450, y=200
    ui.dispatch(Input::PointerDown { x: 450, y: 200 });
    ui.dispatch(Input::PointerUp { x: 450, y: 200 });
    let ev = ui.take_grid_events(id);
    let br = ev.iter().find_map(|e| match e {
        GridEvent::SelectionChanged { focus: Some(c), .. } => Some(*c),
        _ => None,
    });
    assert!(br.is_some_and(|c| c.row > 18_000 && c.col >= 10));

    // SelectAll + Copy on 12.8M cells must stay strictly bounded!
    ui.dispatch(Input::Key(Key::SelectAll, KeyState::Down));
    ui.dispatch(Input::Key(Key::Copy, KeyState::Down));
    let copied = ui.take_copy().expect("bounded TSV clipboard");
    assert!(copied.len() <= GRID_CLIPBOARD_MAX_BYTES);
    let copy_ev = ui.take_grid_events(id);
    assert!(copy_ev.iter().any(|e| matches!(
        e,
        GridEvent::CopyRequested {
            truncated: true,
            ..
        }
    )));
}

#[test]
fn data_grid_variable_row_heights_resize_sort_edit_and_stale_guard() {
    // Sparse variable row height O(log K) round-trip and exact parity against reference search
    let heights = GridRowHeights::from_overrides(24, vec![(2, 60), (5, 48), (100, 96)]);
    assert_eq!(heights.height_of(0, 24), 24);
    assert_eq!(heights.height_of(2, 24), 60);
    assert_eq!(heights.top_of(3, 24), 24 + 24 + 60);
    assert_eq!(heights.row_at(24 + 24 + 59, 1000, 24), 2);
    assert_eq!(heights.row_at(24 + 24 + 60, 1000, 24), 3);
    assert_eq!(heights.row_at(heights.top_of(100, 24) + 95, 1000, 24), 100);
    assert_eq!(heights.row_at(heights.top_of(100, 24) + 96, 1000, 24), 101);
    for (def_h, pairs, rows) in [
        (24u16, vec![], 50usize),
        (24, vec![(0, 48)], 20),
        (24, vec![(0, 16), (1, 80), (2, 16), (19, 64)], 20),
        (28, vec![(3, 18), (4, 18), (7, 90), (15, 20), (49, 200)], 50),
        (48, vec![(1, 16), (5, 240), (12, 16)], 20),
    ] {
        let h = GridRowHeights::from_overrides(def_h, pairs);
        let total = h.total_height(rows, def_h);
        for y in (0..=total + 64).step_by(3) {
            assert_eq!(
                h.row_at(y, rows, def_h),
                h.row_at_reference(y, rows, def_h),
                "def={def_h} rows={rows} y={y}"
            );
        }
        assert_eq!(
            h.row_at(u64::MAX, rows, def_h),
            h.row_at_reference(u64::MAX, rows, def_h)
        );
    }

    let src = ProceduralGrid::new(20, 6);
    let mut ui = Ui::default();
    let id = ElementId::data_grid("root", "grid");
    let build = |s: &Arc<ProceduralGrid>| {
        Column::new("root", Rect::new(0, 0, 800, 400)).data_grid(
            DataGrid::new("grid", "Editable", s.clone())
                .height(360)
                .row_height(24)
                .row_heights(heights.clone()),
        )
    };
    ui.set_view(build(&src));

    // Header sort click on col 0 (x=30, y=15)
    ui.dispatch(Input::PointerDown { x: 30, y: 15 });
    ui.dispatch(Input::PointerUp { x: 30, y: 15 });
    let ev = ui.take_grid_events(id);
    assert!(ev.iter().any(|e| matches!(
        e,
        GridEvent::SortRequested {
            col: 0,
            direction: SortDirection::Descending
        }
    )));

    // Column resize drag on col 0 right boundary (x=72, y=15)
    ui.dispatch(Input::PointerDown { x: 72, y: 15 });
    ui.dispatch(Input::PointerMove { x: 112, y: 15 });
    let ev = ui.take_grid_events(id);
    assert!(
        ev.iter()
            .any(|e| matches!(e, GridEvent::ColumnResized { col: 0, width: 112 }))
    );
    ui.dispatch(Input::PointerUp { x: 112, y: 15 });

    // Agent semantic perform: SelectCell on editable col 1 -> StartEdit -> replace or append -> CommitEdit
    let target = ui.semantics().find(|n| n.id == id).unwrap().target;
    assert_eq!(
        ui.perform(target, Action::SelectCell { row: 2, col: 1 }),
        Some(id)
    );
    assert_eq!(ui.perform(target, Action::StartEdit), Some(id));
    assert!(ui.ime_cursor_area().is_some());
    // Collapse initial select-all to end of text, then append "_v2"
    ui.dispatch(Input::Key(Key::End, KeyState::Down));
    ui.dispatch(Input::Text("_v2"));
    assert_eq!(ui.perform(target, Action::CommitEdit), Some(id));
    let ev = ui.take_grid_events(id);
    assert!(ev.iter().any(|e| matches!(
        e,
        GridEvent::EditCommitted {
            coord: CellCoord { row: 2, col: 1 },
            row_id: 2,
            original,
            value,
        } if original == "SIG-2" && value == "SIG-2_v2"
    )));

    // Stale row_id/revision guard: start edit, mutate source revision & row_id, rebuild -> edit cancelled!
    assert_eq!(ui.perform(target, Action::StartEdit), Some(id));
    ui.dispatch(Input::Text("stale"));
    src.rev.fetch_add(1, Ordering::Relaxed);
    src.id_shift.store(99, Ordering::Relaxed);
    ui.set_view(build(&src));
    let tree = ui.export_hierarchy();
    assert!(
        tree.roots[0].grid.as_ref().unwrap().editing.is_none(),
        "stale edit session must cancel automatically when underlying row_id/revision changes"
    );

    // Stale target rejection after view rebuild
    assert_eq!(
        ui.perform(target, Action::SelectCell { row: 0, col: 0 }),
        None
    );

    // Non-editable col 0 rejects StartEdit cleanly
    let fresh = ui.semantics().find(|n| n.id == id).unwrap().target;
    assert_eq!(
        ui.perform(fresh, Action::SelectCell { row: 0, col: 0 }),
        Some(id)
    );
    assert_eq!(ui.perform(fresh, Action::StartEdit), None);
}

#[cfg(feature = "text")]
#[test]
fn data_grid_paint_bounds_provider_calls_for_12_8_million_cells() {
    use crate::Scene;

    let small = ProceduralGrid::new(50, 8);
    let large = ProceduralGrid::new(100_000, 128);
    let mut text = test_text();

    let mut ui_s = Ui::default();
    ui_s.set_measured_view(
        Column::new("root", Rect::new(0, 0, 1280, 720)).data_grid(
            DataGrid::new("g", "Small", small.clone())
                .height(680)
                .frozen(2, 2),
        ),
        &mut text,
    );
    let mut scene_s = Scene::default();
    text.append_ui_sync(&mut scene_s, &mut ui_s).unwrap();
    let calls_small = small.cell_calls.load(Ordering::Relaxed);

    let mut ui_l = Ui::default();
    ui_l.set_measured_view(
        Column::new("root", Rect::new(0, 0, 1280, 720)).data_grid(
            DataGrid::new("g", "Large", large.clone())
                .height(680)
                .frozen(2, 2)
                .scroll(3_200, 1_200_000),
        ),
        &mut text,
    );
    let mut scene_l = Scene::default();
    text.append_ui_sync(&mut scene_l, &mut ui_l).unwrap();
    let calls_large = large.cell_calls.load(Ordering::Relaxed);

    assert!(calls_small > 0 && calls_small < 600);
    assert!(
        calls_large > 0 && calls_large < 600,
        "12.8M logical cells must query only visible+frozen cells, got {calls_large}"
    );
}

#[test]
fn hex_view_1gib_virtualization_nibble_ascii_edit_and_semantics() {
    let one_gib: u64 = 1_073_741_824;
    let src = ProceduralHex::new(one_gib);
    let mut ui = Ui::default();
    let id = ElementId::hex_view("root", "hex");

    ui.set_view(
        Column::new("root", Rect::new(0, 0, 960, 520)).hex_view(
            HexView::new("hex", "1 GiB ROM", src.clone())
                .height(480)
                .bytes_per_row(16)
                .editable(true),
        ),
    );

    let tree = ui.export_hierarchy();
    assert_eq!(tree.node_count(), 1);
    let hsem = tree.roots[0].hex.expect("hex semantics");
    assert_eq!(hsem.total_bytes, one_gib);
    assert_eq!(hsem.bytes_per_row, 16);
    assert!(!hsem.read_only);
    assert_eq!(hsem.caret_offset, 0);
    assert!(tree.to_text().contains("hex=1073741824B"));

    // Jump to middle (512 MiB) and near end (1 GiB - 1) via agent semantic actions
    let target = ui.semantics().find(|n| n.id == id).unwrap().target;
    let mid = one_gib / 2 + 7;
    assert_eq!(ui.perform(target, Action::RevealOffset(mid)), Some(id));
    assert_eq!(
        ui.semantics()
            .find(|n| n.id == id)
            .unwrap()
            .hex
            .unwrap()
            .caret_offset,
        mid
    );
    assert_eq!(
        ui.perform(target, Action::RevealOffset(one_gib - 1)),
        Some(id)
    );
    assert_eq!(
        ui.semantics()
            .find(|n| n.id == id)
            .unwrap()
            .hex
            .unwrap()
            .caret_offset,
        one_gib - 1
    );

    // SelectAll + Copy on 1 GiB must cap strictly at HEX_CLIPBOARD_MAX_BYTES (4096 B)!
    ui.dispatch(Input::Key(Key::SelectAll, KeyState::Down));
    ui.dispatch(Input::Key(Key::Copy, KeyState::Down));
    let copied = ui.take_copy().expect("bounded hex copy");
    // 4096 bytes * 3 chars ("XX ") - 1 = 12287 chars
    assert!(copied.len() <= HEX_CLIPBOARD_MAX_BYTES * 3);
    assert!(ui.take_hex_events(id).iter().any(|e| matches!(
        e,
        HexEvent::CopyRequested {
            truncated: true,
            ..
        }
    )));

    // Replacing a 1 GiB source with a 5-byte source must clamp caret cleanly to valid range!
    let bytes = Arc::new(BytesHexSource::new(vec![0xAB, 0x00, 0x48, 0x7F, 0xFF]));
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 720, 260)).hex_view(
            HexView::new("hex", "Small", bytes.clone())
                .height(220)
                .editable(true),
        ),
    );
    assert_eq!(
        ui.semantics()
            .find(|n| n.id == id)
            .unwrap()
            .hex
            .unwrap()
            .caret_offset,
        4
    );
    let t = ui.semantics().find(|n| n.id == id).unwrap().target;
    assert_eq!(ui.perform(t, Action::RevealOffset(0)), Some(id));

    // High nibble '3' then Escape cancels cleanly without emitting ByteEdited
    ui.dispatch(Input::Text("3"));
    assert!(
        !ui.take_hex_events(id)
            .iter()
            .any(|e| matches!(e, HexEvent::ByteEdited { .. }))
    );
    ui.dispatch(Input::Key(Key::Escape, KeyState::Down));
    let cancel_ev = ui.take_hex_events(id);
    assert!(
        cancel_ev
            .iter()
            .any(|e| matches!(e, HexEvent::EditCancelled { offset: 0 }))
    );
    assert!(
        !cancel_ev
            .iter()
            .any(|e| matches!(e, HexEvent::ByteEdited { .. }))
    );

    // Single high-nibble edit + Enter preserves untouched low nibble (0xAB -> 0x3B)
    ui.dispatch(Input::Text("3"));
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    let single_ev = ui.take_hex_events(id);
    assert!(single_ev.iter().any(|e| matches!(
        e,
        HexEvent::ByteEdited {
            offset: 0,
            old: 0xAB,
            new: 0x3B
        }
    )));

    // High nibble '3' then low nibble '7' commits 0xAB -> 0x37 and advances caret to offset 1
    ui.dispatch(Input::Text("3"));
    ui.dispatch(Input::Text("7"));
    let ev = ui.take_hex_events(id);
    assert!(ev.iter().any(|e| matches!(
        e,
        HexEvent::ByteEdited {
            offset: 0,
            old: 0xAB,
            new: 0x37
        }
    )));
    assert_eq!(
        ui.semantics()
            .find(|n| n.id == id)
            .unwrap()
            .hex
            .unwrap()
            .caret_offset,
        1
    );

    // Enter toggles Hex -> Ascii pane; typing 'Z' edits offset 1 (0x00 -> 0x5A)
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    assert_eq!(
        ui.semantics()
            .find(|n| n.id == id)
            .unwrap()
            .hex
            .unwrap()
            .pane,
        HexPane::Ascii
    );
    ui.dispatch(Input::Text("Z"));
    let ev = ui.take_hex_events(id);
    assert!(ev.iter().any(|e| matches!(
        e,
        HexEvent::ByteEdited {
            offset: 1,
            old: 0x00,
            new: b'Z'
        }
    )));

    // Read-only view strictly rejects hex & ASCII edits
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 720, 260))
            .hex_view(HexView::new("hex", "RO", bytes).height(220).editable(false)),
    );
    let t_ro = ui.semantics().find(|n| n.id == id).unwrap().target;
    ui.perform(t_ro, Action::Focus);
    ui.dispatch(Input::Text("FF"));
    assert!(ui.take_hex_events(id).is_empty());
}

#[cfg(feature = "text")]
#[test]
fn hex_view_1gib_paint_reads_single_bounded_slice() {
    use crate::Scene;

    let one_gib: u64 = 1_073_741_824;
    let src = ProceduralHex::new(one_gib);
    let mut text = test_text();
    let mut ui = Ui::default();
    ui.set_measured_view(
        Column::new("root", Rect::new(0, 0, 1280, 720)).hex_view(
            HexView::new("hex", "1 GiB ROM", src.clone())
                .height(680)
                .bytes_per_row(16)
                .scroll_row(33_554_432), // 512 MiB offset
        ),
        &mut text,
    );
    let mut scene = Scene::default();
    text.append_ui_sync(&mut scene, &mut ui).unwrap();
    assert_eq!(
        src.read_calls.load(Ordering::Relaxed),
        1,
        "HexView paint must perform exactly ONE bounded contiguous read_range per viewport"
    );
    let read_len = src.last_read_len.load(Ordering::Relaxed);
    assert!(read_len > 0 && read_len <= HEX_MAX_READ_BYTES);
}

#[test]
fn data_grid_dispatch_returns_id_on_edit_commit() {
    let src = ProceduralGrid::new(6, 4);
    let mut ui = Ui::default();
    let id = ElementId::data_grid("root", "grid");
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 640, 320)).data_grid(
            DataGrid::new("grid", "Dispatch", src)
                .height(280)
                .row_height(24),
        ),
    );
    let target = ui.semantics().find(|n| n.id == id).unwrap().target;
    assert_eq!(
        ui.perform(target, Action::SelectCell { row: 1, col: 1 }),
        Some(id)
    );
    let _ = ui.take_grid_events(id);
    assert_eq!(ui.perform(target, Action::StartEdit), Some(id));
    ui.dispatch(Input::Text("NEW"));
    assert_eq!(
        ui.dispatch(Input::Key(Key::Enter, KeyState::Down)),
        Some(id)
    );
    let ev = ui.take_grid_events(id);
    assert!(ev.iter().any(|e| matches!(
        e,
        GridEvent::EditCommitted {
            coord,
            value,
            ..
        } if *coord == CellCoord::new(1, 1) && value == "NEW"
    )));
}

#[test]
fn hex_view_dispatch_returns_id_on_byte_edit() {
    let bytes = Arc::new(BytesHexSource::new(vec![0x10u8, 0x20, 0x30, 0x40]));
    let mut ui = Ui::default();
    let id = ElementId::hex_view("root", "hex");
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 720, 260)).hex_view(
            HexView::new("hex", "Dispatch", bytes)
                .height(220)
                .editable(true),
        ),
    );
    let target = ui.semantics().find(|n| n.id == id).unwrap().target;
    ui.perform(target, Action::Focus);
    let _ = ui.take_hex_events(id);
    assert_eq!(ui.dispatch(Input::Text("A")), None);
    assert_eq!(ui.dispatch(Input::Text("B")), Some(id));
    let ev = ui.take_hex_events(id);
    assert!(ev.iter().any(|e| matches!(
        e,
        HexEvent::ByteEdited {
            offset: 0,
            old: 0x10,
            new: 0xAB
        }
    )));
}

#[test]
fn data_grid_double_click_starts_inline_edit() {
    let src = ProceduralGrid::new(6, 4);
    let mut ui = Ui::default();
    let id = ElementId::data_grid("root", "grid");
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 640, 320)).data_grid(
            DataGrid::new("grid", "DblClick", src)
                .height(280)
                .row_height(24),
        ),
    );
    // Editable col 1 (col 0 width=72, col 1 starts at x=72), row 1 (header height ~28, y=68 inside row 1)
    let x = 110;
    let y = 68;
    assert_eq!(ui.dispatch(Input::PointerDown { x, y }), Some(id));
    ui.dispatch(Input::PointerUp { x, y });
    assert!(
        ui.ime_cursor_area().is_none(),
        "single click must not enter edit mode"
    );

    assert_eq!(ui.dispatch(Input::PointerDown { x, y }), Some(id));
    ui.dispatch(Input::PointerUp { x, y });
    assert!(
        ui.ime_cursor_area().is_some(),
        "double click on editable cell must enter inline edit mode"
    );
}

#[test]
fn data_grid_and_hex_view_exact_once_dispatch_and_readonly_disabled_guards() {
    let src = ProceduralGrid::new(6, 4);
    let mut ui = Ui::default();
    let id = ElementId::data_grid("root", "grid");
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 640, 320)).data_grid(
            DataGrid::new("grid", "ExactOnce", src)
                .height(280)
                .row_height(24),
        ),
    );
    // Single click queues SelectionChanged and returns Some(id) once.
    assert_eq!(ui.dispatch(Input::PointerDown { x: 110, y: 68 }), Some(id));
    // Intentionally DO NOT drain yet: PointerUp and KeyState::Up emit zero new events.
    assert_eq!(ui.dispatch(Input::PointerUp { x: 110, y: 68 }), None);
    assert_eq!(ui.dispatch(Input::Key(Key::Enter, KeyState::Up)), None);
    assert!(!ui.take_grid_events(id).is_empty());

    // Triple click while editing must not overwrite the user's in-progress draft.
    assert_eq!(ui.dispatch(Input::PointerDown { x: 110, y: 68 }), Some(id));
    ui.dispatch(Input::PointerUp { x: 110, y: 68 });
    assert_eq!(ui.dispatch(Input::PointerDown { x: 110, y: 68 }), Some(id));
    ui.dispatch(Input::PointerUp { x: 110, y: 68 });
    assert!(ui.ime_cursor_area().is_some());
    ui.dispatch(Input::Text("DRAFT"));
    let _ = ui.take_grid_events(id);
    // Rapid extra clicks during active edit keep editor open without replacing draft.
    let _ = ui.dispatch(Input::PointerDown { x: 110, y: 68 });
    ui.dispatch(Input::PointerUp { x: 110, y: 68 });
    let _ = ui.dispatch(Input::PointerDown { x: 110, y: 68 });
    ui.dispatch(Input::PointerUp { x: 110, y: 68 });
    assert!(ui.ime_cursor_area().is_some());
    ui.dispatch(Input::Key(Key::Escape, KeyState::Down));
    assert!(ui.ime_cursor_area().is_none());

    // Double-click on non-editable column 0 (x=30, y=68) must not enter edit mode.
    let _ = ui.dispatch(Input::PointerDown { x: 30, y: 68 });
    ui.dispatch(Input::PointerUp { x: 30, y: 68 });
    let _ = ui.dispatch(Input::PointerDown { x: 30, y: 68 });
    ui.dispatch(Input::PointerUp { x: 30, y: 68 });
    assert!(ui.ime_cursor_area().is_none());

    // Read-only HexView rejects edits and emits zero events.
    let bytes = Arc::new(BytesHexSource::new(vec![0xAAu8, 0xBB, 0xCC, 0xDD]));
    let hex_id = ElementId::hex_view("root", "ro_hex");
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 720, 260)).hex_view(
            HexView::new("ro_hex", "RO", bytes)
                .height(220)
                .editable(false),
        ),
    );
    let target = ui.semantics().find(|n| n.id == hex_id).unwrap().target;
    ui.perform(target, Action::Focus);
    let _ = ui.take_hex_events(hex_id);
    assert_eq!(ui.dispatch(Input::Text("1")), None);
    assert_eq!(ui.dispatch(Input::Text("2")), None);
    assert!(ui.take_hex_events(hex_id).is_empty());
}

#[test]
fn undo_redo_shortcuts_respect_editor_focus_and_isolate_windows() {
    let src = ProceduralGrid::new(4, 4);
    let mut ui_a = Ui::default();
    let mut ui_b = Ui::default();
    let grid_id = ElementId::data_grid("root", "grid");
    let build = || {
        Column::new("root", Rect::new(0, 0, 640, 320))
            .data_grid(
                DataGrid::new("grid", "Shortcuts", src.clone())
                    .height(220)
                    .row_height(24),
            )
            .text_input(TextInput::new("note", "Note", "hello"))
    };
    ui_a.set_view(build());
    ui_b.set_view(build());

    // DataGrid navigation focus (not editing): Undo/Redo fires on Down, ignored on Up.
    let grid_t = ui_a.semantics().find(|n| n.id == grid_id).unwrap().target;
    ui_a.perform(grid_t, Action::Focus);
    assert_eq!(
        ui_a.dispatch(Input::Key(Key::Undo, KeyState::Down)),
        Some(grid_id)
    );
    assert_eq!(ui_a.take_shortcut(), Some(Key::Undo));
    assert_eq!(ui_a.take_shortcut(), None);
    assert_eq!(ui_a.dispatch(Input::Key(Key::Undo, KeyState::Up)), None);
    assert_eq!(ui_a.take_shortcut(), None);
    assert_eq!(
        ui_a.dispatch(Input::Key(Key::Redo, KeyState::Repeat)),
        Some(grid_id)
    );
    assert_eq!(ui_a.take_shortcut(), Some(Key::Redo));

    // Second Ui instance stays completely isolated.
    assert_eq!(ui_b.take_shortcut(), None);

    // Inline DataGrid cell edit owns Undo locally (must not leak to take_shortcut).
    let _ = ui_a.perform(grid_t, Action::SelectCell { row: 1, col: 1 });
    let _ = ui_a.perform(grid_t, Action::StartEdit);
    assert_eq!(ui_a.dispatch(Input::Key(Key::Undo, KeyState::Down)), None);
    assert_eq!(ui_a.take_shortcut(), None);
    ui_a.dispatch(Input::Key(Key::Escape, KeyState::Down));

    // Focused TextInput also owns Undo/Redo locally.
    let note_t = ui_a
        .semantics()
        .find(|n| n.id.key() == "note")
        .unwrap()
        .target;
    ui_a.perform(note_t, Action::Focus);
    assert_eq!(ui_a.dispatch(Input::Key(Key::Undo, KeyState::Down)), None);
    assert_eq!(ui_a.take_shortcut(), None);
    assert_eq!(ui_a.dispatch(Input::Key(Key::Redo, KeyState::Down)), None);
    assert_eq!(ui_a.take_shortcut(), None);
}

#[test]
fn disabled_grid_textarea_undo_and_hex_paste_shift_exact_once() {
    let src = ProceduralGrid::new(4, 4);
    let mut ui = Ui::default();
    let grid_id = ElementId::data_grid("root", "dis_grid");
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 640, 360))
            .data_grid(
                DataGrid::new("dis_grid", "Disabled", src)
                    .height(180)
                    .row_height(24)
                    .disabled(true),
            )
            .text_area(TextArea::new("notes", "Notes", "line1\nline2", 3)),
    );
    // Disabled grid ignores double-click editing and Undo/Redo shortcuts.
    let _ = ui.dispatch(Input::PointerDown { x: 110, y: 68 });
    ui.dispatch(Input::PointerUp { x: 110, y: 68 });
    let _ = ui.dispatch(Input::PointerDown { x: 110, y: 68 });
    ui.dispatch(Input::PointerUp { x: 110, y: 68 });
    assert!(ui.ime_cursor_area().is_none());
    assert!(ui.take_grid_events(grid_id).is_empty());

    // Focused TextArea owns Undo/Redo locally without leaking to take_shortcut.
    let notes_t = ui
        .semantics()
        .find(|n| n.id.key() == "notes")
        .unwrap()
        .target;
    ui.perform(notes_t, Action::Focus);
    assert_eq!(ui.dispatch(Input::Key(Key::Undo, KeyState::Down)), None);
    assert_eq!(ui.take_shortcut(), None);
    assert_eq!(ui.dispatch(Input::Key(Key::Redo, KeyState::Down)), None);
    assert_eq!(ui.take_shortcut(), None);

    // Editable HexView dispatches Shift + Paste exact-once even with stale queue entries.
    let bytes = Arc::new(BytesHexSource::new(vec![0x10u8, 0x20, 0x30, 0x40]));
    let hex_id = ElementId::hex_view("root", "ed_hex");
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 720, 260)).hex_view(
            HexView::new("ed_hex", "EditableHex", bytes)
                .height(220)
                .editable(true),
        ),
    );
    let hex_t = ui.semantics().find(|n| n.id == hex_id).unwrap().target;
    ui.perform(hex_t, Action::Focus);
    let _ = ui.take_hex_events(hex_id);
    let _ = ui.dispatch(Input::Shift(Key::ArrowRight));
    assert_eq!(ui.dispatch(Input::Paste("FF EE")), Some(hex_id));
    // Leave queue populated: unrelated KeyState::Up must NOT re-emit hex_id.
    assert_eq!(ui.dispatch(Input::Key(Key::Enter, KeyState::Up)), None);
    let evs = ui.take_hex_events(hex_id);
    assert!(!evs.is_empty(), "paste must emit hex edit event");
}
