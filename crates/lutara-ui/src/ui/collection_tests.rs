use super::*;
use crate::core::RectExt;

fn root(w: i32, h: i32) -> Column {
    Column::new("root", Rect::new(0, 0, w, h))
}

fn key(ui: &mut Ui, k: Key) -> Option<ElementId> {
    ui.dispatch(Input::Key(k, KeyState::Down))
}

fn press_enter(ui: &mut Ui) -> Option<ElementId> {
    key(ui, Key::Enter);
    ui.dispatch(Input::Key(Key::Enter, KeyState::Up))
}

fn table_view(
    rows: usize,
    height: u16,
    row_height: u16,
    offset: i32,
    selected: Option<u64>,
) -> Column {
    let mut list = List::new("tracks", "Recordings", height, rows, row_height, offset).header(
        Row::new("columns")
            .spacing(0, 8)
            .label(Label::themed("no", "No."))
            .width(Width::Fixed(48))
            .separator(Separator::new("hsep"))
            .label(Label::themed("title", "Title"))
            .label(Label::themed("len", "Time"))
            .width(Width::Fixed(48)),
    );
    if selected.is_some() {
        list = list.selected(selected);
    }
    let table = list.table(|i| {
        Row::new("track")
            .keyed(1000 + i as u64)
            .spacing(0, 8)
            .label(Label::themed("no", format!("{:04}", i + 1)))
            .width(Width::Fixed(48))
            .separator(Separator::new("rsep"))
            .label(Label::themed("title", format!("Track {i}")))
            .label(Label::themed("len", "2:30"))
            .width(Width::Fixed(48))
    });
    root(320, 260).scroll_area(table)
}

#[test]
fn empty_and_single_item_collections_are_bounded_noops() {
    let mut ui = Ui::default();
    let empty = List::new("empty", "Empty", 120, 0, 30, 0).items(|_| unreachable!());
    ui.set_view(
        root(240, 200)
            .button(Button::themed("before", "Before"))
            .scroll_area(empty)
            .button(Button::themed("after", "After")),
    );
    let empty_node = ui.semantics().find(|n| n.role == Role::List).unwrap();
    assert!(empty_node.disabled && empty_node.actions.is_empty());
    assert_eq!(empty_node.scroll.unwrap().count, Some(0));
    assert_eq!(empty_node.scroll.unwrap().mounted, 0);
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus, Some(ElementId::button("root", "before")));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus, Some(ElementId::button("root", "after")));

    let single = List::new("one", "Single", 120, 1, 30, 0).items(|i| {
        Column::nested("item")
            .keyed(42 + i as u64)
            .label(Label::themed("name", "Only record"))
    });
    ui.set_view(root(240, 200).scroll_area(single));
    key(&mut ui, Key::Tab);
    let only = ElementId::list_item("item").keyed(42);
    assert_eq!(ui.focus, Some(only));
    ui.take_redraw();
    for k in [
        Key::ArrowUp,
        Key::ArrowDown,
        Key::PageUp,
        Key::PageDown,
        Key::Home,
        Key::End,
    ] {
        assert_eq!(key(&mut ui, k), None);
        assert!(ui.collection_navigation(ElementId::list("one")).is_none());
        assert!(ui.scroll_change(ElementId::list("one")).is_none());
        assert!(!ui.needs_redraw());
        assert_eq!(ui.focus, Some(only));
    }
    assert_eq!(press_enter(&mut ui), Some(only));
}

#[test]
fn first_last_adjacent_page_navigation_across_million_unmounted_rows() {
    let mut ui = Ui::default();
    let mut offset = 0;
    let total = 1_000_000usize;
    let owner = ElementId::table("tracks");
    ui.set_view(table_view(total, 120, 30, offset, None));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus, Some(ElementId::row("track").keyed(1000)));
    ui.take_redraw();

    // Boundary no-op at first record: zero proposals and zero redraws.
    assert_eq!(key(&mut ui, Key::ArrowUp), None);
    assert_eq!(key(&mut ui, Key::PageUp), None);
    assert_eq!(key(&mut ui, Key::Home), None);
    assert!(ui.scroll_change(owner).is_none());
    assert!(!ui.needs_redraw());

    // Step across mounted rows 0 -> 1 -> 2 -> 3 without scrolling.
    for expected in [1001, 1002, 1003] {
        assert_eq!(key(&mut ui, Key::ArrowDown), None);
        assert!(ui.scroll_change(owner).is_none());
        assert_eq!(ui.focus, Some(ElementId::row("track").keyed(expected)));
    }

    // Step from row 3 -> unmounted row 4: minimal scroll reveal of +30px.
    assert_eq!(key(&mut ui, Key::ArrowDown), Some(owner));
    let nav = ui.collection_navigation(owner).unwrap();
    assert_eq!(nav.step, CollectionStep::Next);
    assert_eq!(nav.from_row, Some(3));
    assert_eq!(nav.target_row, 4);
    assert_eq!(nav.offset, 30);
    assert_eq!(ui.scroll_change(owner), Some(30));
    // Must not fabricate semantic node for row 4 before commit.
    assert!(!ui.semantics().any(|n| n.id.item() == Some(1004)));
    offset = nav.offset;
    ui.set_view(table_view(total, 120, 30, offset, None));
    assert_eq!(ui.focus, Some(ElementId::row("track").keyed(1004)));

    // PageDown (4 visible rows): target row 8 -> offset = 9*30 - 120 = 150.
    assert_eq!(key(&mut ui, Key::PageDown), Some(owner));
    let nav = ui.collection_navigation(owner).unwrap();
    assert_eq!(nav.step, CollectionStep::PageDown);
    assert_eq!(nav.target_row, 8);
    assert_eq!(nav.offset, 150);
    offset = nav.offset;
    ui.set_view(table_view(total, 120, 30, offset, None));
    assert_eq!(ui.focus, Some(ElementId::row("track").keyed(1008)));

    // End jumps directly to row 999,999 in O(1) without scanning.
    assert_eq!(key(&mut ui, Key::End), Some(owner));
    let nav = ui.collection_navigation(owner).unwrap();
    assert_eq!(nav.step, CollectionStep::Last);
    assert_eq!(nav.target_row, total - 1);
    assert_eq!(nav.offset, (total as i32) * 30 - 120);
    offset = nav.offset;
    ui.set_view(table_view(total, 120, 30, offset, None));
    assert_eq!(
        ui.focus,
        Some(ElementId::row("track").keyed(1000 + (total - 1) as u64))
    );
    // Semantic node count stays bounded to O(viewport), never O(total).
    assert!(ui.semantics().count() < 32);

    // Boundary no-op at last record.
    ui.take_redraw();
    assert_eq!(key(&mut ui, Key::ArrowDown), None);
    assert_eq!(key(&mut ui, Key::PageDown), None);
    assert_eq!(key(&mut ui, Key::End), None);
    assert!(!ui.needs_redraw());

    // PageUp from last record.
    assert_eq!(key(&mut ui, Key::PageUp), Some(owner));
    let nav = ui.collection_navigation(owner).unwrap();
    assert_eq!(nav.target_row, total - 5);
    offset = nav.offset;
    ui.set_view(table_view(total, 120, 30, offset, None));
    assert_eq!(
        ui.focus,
        Some(ElementId::row("track").keyed(1000 + (total - 5) as u64))
    );

    // Home returns to row 0.
    assert_eq!(key(&mut ui, Key::Home), Some(owner));
    offset = ui.scroll_change(owner).unwrap();
    assert_eq!(offset, 0);
    ui.set_view(table_view(total, 120, 30, offset, None));
    assert_eq!(ui.focus, Some(ElementId::row("track").keyed(1000)));
}

#[test]
fn reveal_near_clipping_boundaries_and_app_reject_cancel() {
    let mut ui = Ui::default();
    let owner = ElementId::list("clip");
    // Viewport 100px, row height 38px: rows 0 (0..38), 1 (38..76), 2 (76..114 clipped by 14px).
    let build = |offset, rows, disabled| {
        let list = List::new("clip", "Clipped", 100, rows, 38, offset)
            .disabled(disabled)
            .items(|i| {
                Column::nested("row")
                    .keyed(i as u64)
                    .label(Label::themed("t", format!("Row {i}")))
            });
        root(240, 140).scroll_area(list)
    };
    ui.set_view(build(0, 10, false));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(0)));
    assert_eq!(key(&mut ui, Key::ArrowDown), None);
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(1)));

    // Row 2 is clipped at bottom by 14px -> minimal scroll proposal is 14px.
    assert_eq!(key(&mut ui, Key::ArrowDown), Some(owner));
    assert_eq!(ui.scroll_change(owner), Some(14));

    // App rejects scroll (rebuilds with offset still 0) -> pending reveal cancels, focus stays on row 1.
    ui.set_view(build(0, 10, false));
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(1)));

    // Try again and accept scroll (offset = 14) -> row 2 receives focus unclipped.
    assert_eq!(key(&mut ui, Key::ArrowDown), Some(owner));
    ui.set_view(build(14, 10, false));
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(2)));
    let r2 = ui.semantics().find(|n| n.id == ui.focus.unwrap()).unwrap();
    assert_eq!(r2.bounds, r2.layout_bounds);

    // Now row 0 is clipped at top (0..38 at offset 14 -> top clipped by 14px).
    assert_eq!(key(&mut ui, Key::ArrowUp), None);
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(1)));
    assert_eq!(key(&mut ui, Key::ArrowUp), Some(owner));
    assert_eq!(ui.scroll_change(owner), Some(0));
    ui.set_view(build(0, 10, false));
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(0)));

    // Pending reveal cancelled if owner becomes disabled or target disappears.
    assert_eq!(key(&mut ui, Key::End), Some(owner));
    ui.set_view(build(280, 10, true));
    assert_eq!(ui.focus, None);

    ui.set_view(build(0, 10, false));
    key(&mut ui, Key::Tab);
    assert_eq!(key(&mut ui, Key::End), Some(owner));
    // Collection shrinks to 2 rows while scroll commits 0 -> target 9 disappeared, cancelled cleanly.
    ui.set_view(build(0, 2, false));
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(0)));
}

#[test]
fn stable_identity_reorder_removal_fallback_and_resize() {
    let mut ui = Ui::default();
    let build = |keys: &[u64], height: u16, offset: i32| {
        let list = List::new("items", "Items", height, keys.len(), 30, offset).items(|i| {
            Column::nested("row")
                .keyed(keys[i])
                .label(Label::themed("l", format!("Item {}", keys[i])))
        });
        root(240, 200).scroll_area(list)
    };
    ui.set_view(build(&[10, 20, 30, 40, 50], 150, 0));
    key(&mut ui, Key::Tab);
    key(&mut ui, Key::ArrowDown);
    key(&mut ui, Key::ArrowDown);
    let k30 = ElementId::list_item("row").keyed(30);
    assert_eq!(ui.focus, Some(k30));

    // Reorder and insert new head -> stable key 30 keeps focus.
    ui.set_view(build(&[5, 40, 10, 30, 20, 50], 150, 0));
    assert_eq!(ui.focus, Some(k30));

    // Resize shrinks viewport to 60px (only indices 0..2 visible: keys 5, 40).
    // Focused key 30 (index 3) falls out -> deterministic fallback to nearest visible index < 3 (key 40).
    ui.set_view(build(&[5, 40, 10, 30, 20, 50], 60, 0));
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(40)));

    // Restore full height, remove focused middle item 40 -> replacement at index 1 (key 10) receives focus.
    ui.set_view(build(&[5, 10, 30, 20, 50], 150, 0));
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(10)));

    // Move to last item (key 50), then remove it -> falls back deterministically to new last item (key 20).
    key(&mut ui, Key::End);
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(50)));
    ui.set_view(build(&[5, 10, 30, 20], 150, 0));
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(20)));

    // Remove owner completely -> focus clears cleanly.
    ui.set_view(root(240, 200));
    assert_eq!(ui.focus, None);
}

#[test]
fn disabled_rows_and_explicit_model_assisted_skip() {
    let mut ui = Ui::default();
    let owner = ElementId::list("mixed");
    let disabled = |i: usize| matches!(i, 1 | 2 | 4) || (10..999_990).contains(&i);
    let build = |rows: usize, offset: i32| {
        let list = List::new("mixed", "Mixed", 150, rows, 30, offset).items(|i| {
            Column::nested("row")
                .keyed(i as u64)
                .disabled(disabled(i))
                .label(Label::themed("l", format!("Row {i}")))
        });
        root(240, 160).scroll_area(list)
    };
    ui.set_view(build(5, 0));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(0)));
    // Skips mounted disabled rows 1 and 2, lands on 3.
    assert_eq!(key(&mut ui, Key::ArrowDown), None);
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(3)));
    // Row 4 is disabled and is the last row -> boundary no-op.
    ui.take_redraw();
    assert_eq!(key(&mut ui, Key::ArrowDown), None);
    assert_eq!(key(&mut ui, Key::End), None);
    assert!(!ui.needs_redraw());
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(3)));
    // ArrowUp skips 2 and 1 back to 0.
    assert_eq!(key(&mut ui, Key::ArrowUp), None);
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(0)));

    // 1,000,000-row dataset with an arbitrary off-screen disabled block [10..999_990):
    // App uses O(1) collection_navigation + reveal_collection_row without scanning.
    let total = 1_000_000usize;
    let mut offset = 9 * 30 - 120;
    ui.set_view(build(total, offset));
    let r9 = ui
        .semantics()
        .find(|n| n.id == ElementId::list_item("row").keyed(9))
        .unwrap()
        .target;
    ui.perform(r9, Action::Focus);
    assert_eq!(key(&mut ui, Key::ArrowDown), Some(owner));
    let nav = ui.collection_navigation(owner).unwrap();
    assert_eq!(nav.target_row, 10);
    // App resolves next enabled row in O(1) from its own domain rule: row 999_990.
    let scroll = ui
        .semantics()
        .find(|n| n.id == owner)
        .unwrap()
        .scroll
        .unwrap();
    let next_row = 999_990usize;
    offset = scroll.reveal_offset(next_row);
    assert!(ui.reveal_collection_row(owner, next_row, Some(next_row as u64)));
    ui.set_view(build(total, offset));
    assert_eq!(
        ui.focus,
        Some(ElementId::list_item("row").keyed(next_row as u64))
    );

    // Unmounted disabled End target without explicit model assist: once newly mounted rows
    // appear, install() steps deterministically backward across mounted rows (never focuses disabled).
    let end_disabled = |offset| {
        let list = List::new("enddis", "EndDisabled", 120, 20, 30, offset).items(|i| {
            Column::nested("row")
                .keyed(i as u64)
                .disabled(i == 19)
                .label(Label::themed("l", format!("Row {i}")))
        });
        root(240, 140).scroll_area(list)
    };
    let end_owner = ElementId::list("enddis");
    ui.set_view(end_disabled(0));
    key(&mut ui, Key::Tab);
    assert_eq!(key(&mut ui, Key::End), Some(end_owner));
    let end_offset = ui.scroll_change(end_owner).unwrap();
    ui.set_view(end_disabled(end_offset));
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(18)));
}

#[test]
fn container_focus_pointer_row_activation_and_select_arrow_priority() {
    let mut ui = Ui::default();
    let build = |offset| {
        let list = List::new("tracks", "Tracks", 120, 10, 40, offset).table(|i| {
            let mut r = Row::new("track")
                .keyed(i as u64)
                .spacing(0, 8)
                .label(Label::themed("name", format!("Track {i}")));
            if i == 0 {
                r = r.overlay(
                    Overlay::select("fmt", "Format", Some(1))
                        .option(MenuItem::new(1, "FLAC"))
                        .option(MenuItem::new(2, "WAV")),
                );
            }
            r
        });
        root(320, 200)
            .button(Button::themed("top", "Top"))
            .scroll_area(list)
    };
    ui.set_view(build(0));
    // Focusing the Table container directly via semantics lets ArrowDown enter row 0, and Tab enter row 0.
    let tbl = ui
        .semantics()
        .find(|n| n.role == Role::Table)
        .unwrap()
        .target;
    ui.perform(tbl, Action::Focus);
    assert_eq!(ui.focus, Some(ElementId::table("tracks")));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus, Some(ElementId::row("track").keyed(0)));
    // Tab to Select inside row 0; ArrowDown opens the Select menu instead of navigating to row 1.
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus.unwrap().role(), Role::Select);
    key(&mut ui, Key::ArrowDown);
    assert!(!ui.open.is_empty());
    assert_eq!(ui.focus.unwrap().role(), Role::MenuItem);
    key(&mut ui, Key::Escape);
    assert!(ui.open.is_empty());

    // Pointer click on row 1's label area activates row 1 directly.
    let r1 = ui
        .semantics()
        .find(|n| n.id == ElementId::row("track").keyed(1))
        .unwrap();
    let x = r1.bounds.left() + 8;
    let y = (r1.bounds.top() + r1.bounds.bottom()) / 2;
    assert_eq!(ui.dispatch(Input::PointerDown { x, y }), None);
    assert_eq!(
        ui.dispatch(Input::PointerUp { x, y }),
        Some(ElementId::row("track").keyed(1))
    );
    assert_eq!(ui.focus, Some(ElementId::row("track").keyed(1)));
}

#[test]
fn nested_controls_preserve_text_slider_radio_keys_and_roving_tab() {
    let mut ui = Ui::default();
    let list = List::new("controls", "Controls", 180, 3, 60, 0).items(|i| {
        let mut row = Row::new("row").spacing(0, 6);
        row = match i {
            0 => row
                .text_input(TextInput::new("name", "Name", "abc"))
                .button(Button::themed("go", "Go")),
            1 => row.slider(Slider::new("vol", "Vol", 50, 0..=100, 10)),
            _ => row.radio_group(
                RadioGroup::new("mode", "Mode", Some("a"))
                    .option(RadioOption::new("a", "A"))
                    .option(RadioOption::new("b", "B")),
            ),
        };
        Column::nested("item").keyed(i as u64).row(row)
    });
    ui.set_view(
        root(360, 260)
            .button(Button::themed("before", "Before"))
            .scroll_area(list)
            .button(Button::themed("after", "After")),
    );

    // Tab enters collection at single active row (row 0), visits row 0's controls, then exits directly to "after".
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus, Some(ElementId::button("root", "before")));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus, Some(ElementId::list_item("item").keyed(0)));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus.unwrap().role(), Role::TextInput);
    // Home/ArrowDown inside TextInput belong to editing, NOT collection navigation.
    key(&mut ui, Key::Home);
    assert_eq!(ui.editor.caret, 0);
    assert_eq!(ui.focus.unwrap().role(), Role::TextInput);
    key(&mut ui, Key::ArrowDown);
    assert_eq!(ui.focus.unwrap().role(), Role::TextInput);

    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus.unwrap().role(), Role::Button);
    assert_eq!(ui.focus.unwrap().key(), "go");
    // Tab leaves row 0 straight to "after" — NEVER visits row 1 or row 2!
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus, Some(ElementId::button("root", "after")));

    // BackTab returns to row 0's button; ArrowDown from Button navigates collection to row 1!
    key(&mut ui, Key::BackTab);
    assert_eq!(ui.focus.unwrap().key(), "go");
    key(&mut ui, Key::ArrowDown);
    assert_eq!(ui.focus, Some(ElementId::list_item("item").keyed(1)));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus.unwrap().role(), Role::Slider);
    // Slider owns ArrowUp/Down/Home/End!
    let slider_id = key(&mut ui, Key::ArrowDown).unwrap();
    assert_eq!(ui.slider_change(slider_id), Some(40));
    assert_eq!(ui.focus.unwrap().role(), Role::Slider);

    // BackTab to row 1, ArrowDown to row 2, Tab to RadioOption -> arrows belong to RadioGroup!
    key(&mut ui, Key::BackTab);
    assert_eq!(ui.focus, Some(ElementId::list_item("item").keyed(1)));
    key(&mut ui, Key::ArrowDown);
    assert_eq!(ui.focus, Some(ElementId::list_item("item").keyed(2)));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus.unwrap().role(), Role::RadioOption);
    assert_eq!(ui.focus.unwrap().key(), "a");
    key(&mut ui, Key::ArrowDown);
    assert_eq!(ui.focus.unwrap().role(), Role::RadioOption);
    assert_eq!(ui.focus.unwrap().key(), "b");
}

#[test]
fn nested_scroll_ownership_and_ancestor_clip_reveal() {
    let mut ui = Ui::default();
    let inner_id = ElementId::list("inner");
    let outer_id = ElementId {
        option: None,
        item: None,
        lineage: 0,
        scope: "outer",
        key: "outer",
        role: Role::ScrollArea,
    };
    let build = |outer_offset, inner_offset, inner_rows| {
        let inner = List::new("inner", "Inner", 120, inner_rows, 40, inner_offset).items(|i| {
            Column::nested("row")
                .keyed(i as u64)
                .label(Label::themed("l", format!("Inner {i}")))
        });
        let outer = ScrollArea::new(
            "outer",
            "Outer",
            80,
            240,
            outer_offset,
            Column::nested("body").scroll_area(inner),
        );
        root(240, 100).scroll_area(outer)
    };

    // Inner list is scrollable (6 rows = 240px > 120px) and clipped by outer (80px).
    // Navigating to row 2 (80..120) must scroll INNER (by 40px) so row 2 reveals inside outer's 0..80 clip!
    ui.set_view(build(0, 0, 6));
    let r1 = ui
        .semantics()
        .find(|n| n.id == ElementId::list_item("row").keyed(1))
        .unwrap()
        .target;
    ui.perform(r1, Action::Focus);
    assert_eq!(key(&mut ui, Key::ArrowDown), Some(inner_id));
    assert_eq!(ui.scroll_change(inner_id), Some(40));
    ui.set_view(build(0, 40, 6));
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(2)));

    // Non-scrollable inner list (3 rows = 120px == viewport 120px) clipped by outer (80px):
    // Row 2 (80..120) cannot be revealed by inner -> outer ScrollArea proposes +40px!
    ui.set_view(build(0, 0, 3));
    let r1 = ui
        .semantics()
        .find(|n| n.id == ElementId::list_item("row").keyed(1))
        .unwrap()
        .target;
    ui.perform(r1, Action::Focus);
    assert_eq!(key(&mut ui, Key::ArrowDown), Some(outer_id));
    assert_eq!(ui.scroll_change(outer_id), Some(40));
    ui.set_view(build(40, 0, 3));
    assert_eq!(ui.focus, Some(ElementId::list_item("row").keyed(2)));
}

#[test]
fn table_header_cell_semantics_and_stale_cross_instance_modal_guards() {
    let mut ui = Ui::default();
    ui.set_view(table_view(1_000_000, 120, 30, 60, Some(1003)));
    let table = ui.semantics().find(|n| n.role == Role::Table).unwrap();
    let scroll = table.scroll.unwrap();
    assert_eq!(scroll.count, Some(1_000_000));
    assert_eq!(scroll.mounted, 4);
    assert_eq!(scroll.first, 2);
    assert_eq!(scroll.columns, 3);

    let children: Vec<_> = ui.children(Some(table.id)).collect();
    let headers: Vec<_> = children
        .iter()
        .filter(|n| n.role == Role::ColumnHeader)
        .collect();
    let rows: Vec<_> = children.iter().filter(|n| n.role == Role::Row).collect();
    assert_eq!(headers.len(), 3);
    assert_eq!(rows.len(), 4);
    assert_eq!(
        headers.iter().map(|h| h.label).collect::<Vec<_>>(),
        ["No.", "Title", "Time"]
    );
    assert!(headers.iter().all(|h| h.actions.is_empty()));
    assert_eq!(
        rows[0].collection,
        Some(CollectionItem {
            row: 2,
            column: None,
            header: None
        })
    );
    assert_eq!(rows[1].selected, Some(true));
    assert_eq!(rows[0].selected, Some(false));

    // Decorative Separator must be excluded from semantics and not shift column indices.
    let cells: Vec<_> = ui.children(Some(rows[1].id)).collect();
    assert_eq!(cells.len(), 3);
    assert!(
        cells
            .iter()
            .all(|c| c.role == Role::Label && c.actions.is_empty())
    );
    for (col, cell) in cells.iter().enumerate() {
        assert_eq!(
            cell.collection,
            Some(CollectionItem {
                row: 3,
                column: Some(col),
                header: Some(headers[col].id),
            })
        );
    }

    // Ordinary semantic activation on a row target works; stale & cross-instance targets fail.
    let row_target = rows[1].target;
    let row_id = rows[1].id;
    assert_eq!(ui.perform(row_target, Action::Activate), Some(row_id));
    let mut other = Ui::default();
    other.set_view(table_view(1_000_000, 120, 30, 60, Some(1003)));
    assert_eq!(other.perform(row_target, Action::Activate), None);
    ui.set_view(table_view(1_000_000, 120, 30, 60, Some(1003)));
    assert_eq!(ui.perform(row_target, Action::Activate), None);

    // Modal dialog blocks collection navigation and row semantic actions.
    let with_modal = root(320, 260)
        .overlay(
            Overlay::dialog("confirm", "Confirm", "Continue?").option(MenuItem::new(1, "Close")),
        )
        .scroll_area(
            List::new("tracks", "Recordings", 120, 10, 30, 0).table(|i| {
                Row::new("track")
                    .keyed(i as u64)
                    .label(Label::themed("t", format!("Track {i}")))
            }),
        );
    ui.set_view(with_modal);
    let row_t = ui.semantics().find(|n| n.role == Role::Row).unwrap().target;
    let dlg = ui
        .semantics()
        .find(|n| n.role == Role::Dialog)
        .unwrap()
        .target;
    ui.perform(dlg, Action::Activate);
    assert_eq!(ui.perform(row_t, Action::Activate), None);
    assert_eq!(key(&mut ui, Key::ArrowDown), None);
    assert_eq!(ui.focus.unwrap().role(), Role::MenuItem);
}

#[cfg(feature = "text")]
#[test]
fn million_row_navigation_keeps_mounted_work_and_memory_constant() {
    use crate::core::{scene_paint, scene_paint_capacity_bytes};
    let font = include_bytes!(
        "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    );
    let mut text = crate::TextEngine::new(font, "IBM Plex Sans").unwrap();
    let mut ui = Ui::default();
    let mut baseline = None;
    for total in [100usize, 1_000_000] {
        let mut offset = 0;
        let owner = ElementId::table("tracks");
        let mut peak_nodes = 0;
        let mut peak_sem = 0;
        let mut peak_commands = 0;
        let mut peak_bytes = 0;
        ui.set_view(table_view(total, 120, 30, offset, None));
        key(&mut ui, Key::Tab);
        for step in [
            Key::ArrowDown,
            Key::ArrowDown,
            Key::ArrowDown,
            Key::ArrowDown,
            Key::PageDown,
            Key::End,
            Key::PageUp,
            Key::Home,
        ] {
            if let Some(id) = key(&mut ui, step)
                && let Some(next) = ui.scroll_change(id)
            {
                offset = next;
                ui.set_view(table_view(total, 120, 30, offset, None));
            }
            peak_nodes = peak_nodes.max(ui.layout.nodes.len());
            peak_sem = peak_sem.max(ui.semantics().count());
            let mut scene = crate::Scene::default();
            text.append_ui(&mut scene, &ui).unwrap();
            peak_commands = peak_commands.max(scene_paint(&scene).len());
            peak_bytes = peak_bytes.max(
                ui.layout.nodes.capacity() * std::mem::size_of::<layout::Node>()
                    + ui.layout.groups.capacity() * std::mem::size_of::<layout::GroupNode>()
                    + scene_paint_capacity_bytes(&scene),
            );
        }
        assert_eq!(ui.focus, Some(ElementId::row("track").keyed(1000)));
        assert_eq!(
            ui.semantics()
                .find(|n| n.id == owner)
                .unwrap()
                .scroll
                .unwrap()
                .count,
            Some(total)
        );
        eprintln!(
            "nav_scale total={total} peak_nodes={peak_nodes} peak_sem={peak_sem} peak_commands={peak_commands} vector_capacity_bytes={peak_bytes} glyph_entries_bytes={:?}",
            text.mask_usage()
        );
        let metrics = (peak_nodes, peak_sem, peak_bytes);
        if let Some(prev) = baseline {
            assert_eq!(prev, metrics);
        }
        baseline = Some(metrics);
    }
}
