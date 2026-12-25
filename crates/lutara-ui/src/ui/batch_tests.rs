use super::*;
use crate::core::RectExt;
fn root(w: i32, h: i32) -> Column {
    Column::new("root", Rect::new(0, 0, w, h))
}
fn key(ui: &mut Ui, k: Key) -> Option<ElementId> {
    ui.dispatch(Input::Key(k, KeyState::Down))
}
#[test]
fn responsive_keyed_groups_reorder_and_clip() {
    let view = |w, items: &[u64]| {
        let mut row = Row::new("items").spacing(0, 10).wrap();
        for &i in items {
            row = row
                .column(
                    Column::nested("entry")
                        .keyed(i)
                        .button(Button::themed("open", i.to_string())),
                )
                .width(Width::Flex { min: 80, max: 110 });
        }
        root(w, 100).row(row)
    };
    let mut ui = Ui::default();
    ui.set_view(view(200, &[8, 2]));
    key(&mut ui, Key::Tab);
    let id = ElementId::button("entry", "open").keyed(8);
    assert_eq!(ui.focus, Some(id));
    assert_eq!(ui.semantics().nth(1).unwrap().bounds.left(), 105);
    ui.set_view(view(100, &[3, 8, 2]));
    assert_eq!(ui.focus, Some(id));
    assert_eq!(ui.semantics().nth(1).unwrap().bounds.top(), 52);
    ui.set_view(view(50, &[2]));
    assert_eq!(ui.focus, None);
    assert_eq!(ui.semantics().next().unwrap().bounds.right(), 50);
}
#[test]
fn content_constraints_and_alignment() {
    let mut ui = Ui::default();
    ui.set_view(
        root(240, 100).row(
            Row::new("r")
                .height(64)
                .margin(4)
                .align(Align::Center)
                .justify(Justify::Between)
                .label(Label::themed("title", "Title"))
                .width(Width::Content)
                .button(Button::themed("save", "Save"))
                .width(Width::Fixed(72)),
        ),
    );
    let v: Vec<_> = ui.semantics().collect();
    assert_eq!(v[0].bounds.edges(), [4, 24, 49, 48]);
    assert_eq!(v[1].bounds.right(), 236);
}
#[test]
fn selection_graphemes_clipboard_composition() {
    let mut ui = Ui::default();
    ui.set_view(root(260, 180).text_area(TextArea::new("doc", "Note", "one\ne\u{301}👨‍👩‍👦", 2)));
    key(&mut ui, Key::Tab);
    ui.dispatch(Input::Shift(Key::ArrowLeft));
    key(&mut ui, Key::Copy);
    assert_eq!(ui.take_copy().as_deref(), Some("👨‍👩‍👦"));
    let id = key(&mut ui, Key::Cut).unwrap();
    assert_eq!(ui.take_text_change(id).unwrap().value, "one\ne\u{301}");
    ui.dispatch(Input::Shift(Key::ArrowLeft));
    ui.dispatch(Input::Preedit("ka"));
    assert_eq!(ui.editor.preedit, "ka");
    ui.dispatch(Input::Text("é"));
    assert_eq!(ui.take_text_change(id).unwrap().value, "one\né");
    key(&mut ui, Key::SelectAll);
    ui.dispatch(Input::Paste("new\nline"));
    assert_eq!(ui.take_text_change(id).unwrap().value, "new\nline");
}
#[test]
fn sensitive_and_numeric_drafts() {
    let mut ui = Ui::default();
    ui.set_view(
        root(220, 180)
            .password_input(PasswordInput::new("pass", "Password", "sentinel"))
            .numeric_input(NumericInput::new("n", "Count", 3, 1..=12).draft("84")),
    );
    key(&mut ui, Key::Tab);
    key(&mut ui, Key::SelectAll);
    key(&mut ui, Key::Cut);
    assert!(ui.take_copy().is_none());
    assert!(ui.semantics().next().unwrap().editable.is_none());
    assert!(!format!("{:?}", ui.semantics().collect::<Vec<_>>()).contains("sentinel"));
    key(&mut ui, Key::End);
    let id = ui.dispatch(Input::Text("!")).unwrap();
    assert!(!format!("{:?}", ui.take_text_change(id)).contains("sentinel"));
    key(&mut ui, Key::Tab);
    let id = key(&mut ui, Key::Enter).unwrap();
    assert_eq!(ui.numeric_change(id), Some(12));
    key(&mut ui, Key::Escape);
    assert_eq!(ui.take_text_change(id).unwrap().value, "3");
    for draft in ["-", "", "2147483648"] {
        ui.set_view(
            root(220, 180).numeric_input(NumericInput::new("n", "Count", 3, 1..=12).draft(draft)),
        );
        assert!(key(&mut ui, Key::Enter).is_none());
        assert!(ui.dispatch(Input::Text("x")).is_none());
    }
}
#[test]
fn mount_only_intersecting_rows_and_scroll() {
    let mut ui = Ui::default();
    for (height, offset) in [(130, 0), (130, 19_000_007), (90, i32::MAX)] {
        let mut made = 0;
        let list = List::new("songs", "Songs", height, 1_000_000, 40, offset).table(|i| {
            made += 1;
            Row::new("track")
                .keyed(i as u64)
                .label(Label::themed("row", format!("Track {i}")))
                .label(Label::themed("time", "2:21"))
        });
        ui.set_view(root(300, 150).scroll_area(list));
        assert!(made <= 5);
        assert_eq!(ui.layout.nodes.len(), 1 + 3 * made);
        assert_eq!(
            ui.semantics().count(),
            1 + 3 * made - if offset == i32::MAX { 2 } else { 0 }
        );
        let s = ui.semantics().next().unwrap().scroll.unwrap();
        let id = ui.semantics().next().unwrap().id;
        ui.take_redraw();
        let changed = ui.dispatch(Input::Wheel {
            x: 10,
            y: 20,
            delta: 40,
        });
        if offset == i32::MAX {
            assert!(changed.is_none());
            assert_eq!(s.offset, 40_000_000 - 90)
        } else {
            assert_eq!(changed, Some(id));
            assert_eq!(ui.scroll_change(id), Some(s.offset + 40))
        }
        assert!(!ui.needs_redraw());
    }
}
#[test]
fn nested_scroll_hands_off_and_split_drag_cancels() {
    let mut ui = Ui::default();
    let inner = ScrollArea::new("inner", "Inside", 80, 200, 120, Column::nested("c"));
    ui.set_view(root(200, 200).scroll_area(ScrollArea::new(
        "outer",
        "Outside",
        150,
        300,
        0,
        Column::nested("b").scroll_area(inner),
    )));
    assert_eq!(
        ui.dispatch(Input::Wheel {
            x: 2,
            y: 2,
            delta: 20
        })
        .unwrap()
        .scope(),
        "outer"
    );
    assert_eq!(
        ui.dispatch(Input::Wheel {
            x: 2,
            y: 2,
            delta: -20
        })
        .unwrap()
        .scope(),
        "inner"
    );
    ui.dispatch(Input::PointerDown { x: 194, y: 10 });
    let id = ui.dispatch(Input::PointerMove { x: 210, y: 300 }).unwrap();
    assert_eq!(ui.scroll_change(id), Some(150));
    ui.dispatch(Input::Cancel);
    let pane = |p| {
        root(300, 100).split_pane(SplitPane::new(
            "both",
            90,
            p,
            60,
            Column::nested("l"),
            Column::nested("r"),
        ))
    };
    ui.set_view(pane(80));
    ui.dispatch(Input::PointerDown { x: 85, y: 4 });
    let id = ui.dispatch(Input::PointerMove { x: 400, y: 120 }).unwrap();
    assert_eq!(ui.split_change(id), Some(228));
    ui.set_view(pane(228));
    assert!(ui.dispatch(Input::PointerMove { x: 400, y: 120 }).is_none());
    ui.dispatch(Input::Cancel);
    assert!(ui.dispatch(Input::PointerMove { x: 1, y: 2 }).is_none());
    assert_eq!(key(&mut ui, Key::Home), Some(id));
    assert_eq!(ui.split_change(id), Some(60));
}
fn enter(ui: &mut Ui) -> Option<ElementId> {
    key(ui, Key::Enter);
    ui.dispatch(Input::Key(Key::Enter, KeyState::Up))
}
#[test]
fn select_flips_restores_and_proposes() {
    let view = |width, disabled| {
        root(width, 230)
            .skeleton(Skeleton::new("space", 170))
            .overlay(
                Overlay::select("type", "Type", Some(1))
                    .option(MenuItem::new(1, "One"))
                    .option(MenuItem::new(2, "Two").disabled(true))
                    .option(MenuItem::new(3, "Three"))
                    .disabled(disabled),
            )
    };
    let mut ui = Ui::default();
    ui.set_view(view(300, false));
    key(&mut ui, Key::Tab);
    let owner = ui.focus.unwrap();
    enter(&mut ui);
    assert!(ui.top_overlay().unwrap().panel.bottom() <= 170);
    key(&mut ui, Key::ArrowDown);
    assert_eq!(ui.focus.unwrap().option, Some(3));
    assert!(ui.menu_change(owner).is_none());
    ui.set_view(view(180, false));
    assert_eq!(ui.top_overlay().unwrap().panel.right(), 180);
    assert_eq!(ui.focus.unwrap().option, Some(3));
    assert_eq!(enter(&mut ui), Some(owner));
    assert_eq!(ui.menu_change(owner).unwrap().key, 3);
    assert_eq!(ui.focus, Some(owner));
    enter(&mut ui);
    ui.set_view(view(200, true));
    assert!(ui.focus.is_none() && ui.open.is_empty());
}
#[test]
fn modal_blocks_background_and_restores() {
    let mut ui = Ui::default();
    ui.set_view(
        root(320, 240)
            .overlay(
                Overlay::dialog("reset", "Reset", "Reset preferences?")
                    .option(MenuItem::new(5, "Cancel"))
                    .option(MenuItem::new(6, "Reset")),
            )
            .button(Button::themed("b", "Background")),
    );
    key(&mut ui, Key::Tab);
    let owner = ui.focus;
    enter(&mut ui);
    key(&mut ui, Key::BackTab);
    assert_eq!(ui.focus.unwrap().option, Some(6));
    ui.dispatch(Input::PointerDown { x: 1, y: 55 });
    assert!(ui.dispatch(Input::PointerUp { x: 1, y: 55 }).is_none());
    assert!(!ui.open.is_empty());
    key(&mut ui, Key::Escape);
    assert_eq!(ui.focus, owner);
}
#[test]
fn hint_context_commands_and_popover() {
    let mut ui = Ui::default();
    ui.set_view(
        root(320, 270)
            .overlay(Overlay::tooltip("tip", "Format", "Choose a format"))
            .overlay(Overlay::context_menu("ctx", "Track").option(MenuItem::new(1, "Open")))
            .overlay(Overlay::popover("help", "Details", "Local file"))
            .overlay(Overlay::dropdown("more", "More").option(MenuItem::new(7, "Save"))),
    );
    ui.dispatch(Input::PointerMove { x: 10, y: 10 });
    assert!(!ui.open.is_empty());
    ui.dispatch(Input::PointerLeave);
    assert!(ui.open.is_empty());
    ui.dispatch(Input::Context { x: 310, y: 60 });
    assert_eq!(ui.top_overlay().unwrap().panel.right(), 320);
    let id = enter(&mut ui).unwrap();
    assert_eq!(ui.menu_change(id).unwrap().key, 1);
    key(&mut ui, Key::Tab);
    enter(&mut ui);
    assert_eq!(ui.top_overlay().unwrap().owner.role, Role::Popover);
    ui.dispatch(Input::PointerDown { x: 12, y: 5 });
    assert!(ui.open.is_empty());
    key(&mut ui, Key::Tab);
    enter(&mut ui);
    let id = enter(&mut ui).unwrap();
    assert_eq!(ui.menu_change(id).unwrap().key, 7);
}
#[test]
fn hierarchy_rejects_stale_hidden_disabled_and_modal_targets() {
    let view = || {
        root(320, 225).card(Card::new(
            "Edit",
            Column::nested("form")
                .spacing(0, 0)
                .checkbox(Checkbox::new("yes", "Enabled", false))
                .button(Button::themed("off", "Disabled").disabled(true))
                .password_input(PasswordInput::new("secret", "Password", "sentinel"))
                .overlay(
                    Overlay::dialog("del", "Delete", "Delete file?")
                        .option(MenuItem::new(1, "Cancel")),
                )
                .skeleton(Skeleton::new("space", 300))
                .button(Button::themed("far", "Hidden")),
        ))
    };
    let mut ui = Ui::default();
    ui.set_view(view());
    let root = ui.children(None).next().unwrap().id;
    assert_eq!(ui.children(Some(root)).count(), 4);
    let target = ui.children(Some(root)).next().unwrap().target;
    let id = ui.perform(target, Action::Activate).unwrap();
    assert_eq!(ui.checkbox_change(id), Some(true));
    ui.set_view(view());
    ui.take_redraw();
    assert_eq!(ui.perform(target, Action::Activate), None);
    assert!(!ui.needs_redraw());
    let disabled = ui.semantics().find(|n| n.disabled).unwrap().target;
    ui.perform(disabled, Action::Focus);
    assert_ne!(ui.focus.unwrap().key(), "off");
    let dialog = ui
        .semantics()
        .find(|n| n.role == Role::Dialog)
        .unwrap()
        .target;
    ui.perform(dialog, Action::Activate);
    let snap = ui.semantics().collect::<Vec<_>>();
    assert_eq!(snap, ui.semantics().collect::<Vec<_>>());
    assert!(!format!("{snap:?}").contains("sentinel"));
    assert!(snap.iter().find(|n| n.id == id).unwrap().actions.is_empty());
    assert_eq!(snap.iter().filter(|n| !n.actions.is_empty()).count(), 1);
}

#[test]
fn semantic_targets_do_not_cross_ui_instances() {
    let view = || root(160, 100).button(Button::themed("run", "Run"));
    let mut a = Ui::default();
    let mut b = Ui::default();
    a.set_view(view());
    b.set_view(view());
    b.take_redraw();
    let target = a.semantics().next().unwrap().target;
    assert_eq!(b.perform(target, Action::Activate), None);
    assert_eq!(b.dispatch(Input::Focus(target)), None);
    assert_eq!(b.focus, None);
    assert!(!b.needs_redraw());
    assert_eq!(
        a.perform(target, Action::Activate),
        Some(ElementId::button("root", "run"))
    );
}

#[test]
fn empty_menu_is_unavailable_after_view_replacement() {
    let mut ui = Ui::default();
    ui.set_view(
        root(240, 140)
            .overlay(Overlay::dropdown("files", "Files").option(MenuItem::new(1, "Open"))),
    );
    let trigger = ui.semantics().next().unwrap().target;
    ui.perform(trigger, Action::Activate);
    let entry = ui
        .semantics()
        .find(|node| node.option == Some(1))
        .unwrap()
        .target;
    ui.set_view(root(240, 140).overlay(Overlay::dropdown("files", "Files")));
    assert!(ui.open.is_empty());
    assert!(ui.focus.is_none());
    assert_eq!(ui.perform(entry, Action::Activate), None);
    let trigger = ui.semantics().next().unwrap();
    assert!(trigger.disabled && trigger.actions.is_empty());
}

#[test]
fn extreme_padding_clips_fixed_height_row_without_overflow() {
    let mut ui = Ui::default();
    ui.set_view(
        root(240, 140).row(
            Row::new("padding")
                .spacing(i32::MAX, 0)
                .height(32)
                .align(Align::End)
                .button(Button::themed("hidden", "Hidden")),
        ),
    );
    assert_eq!(ui.semantics().count(), 0);
    assert_eq!(key(&mut ui, Key::Tab), None);
    assert!(ui.focus.is_none());
}

#[test]
fn scrollbar_without_thumb_travel_still_accepts_wheel() {
    let mut ui = Ui::default();
    ui.set_view(root(240, 140).scroll_area(ScrollArea::new(
        "short",
        "Short viewport",
        8,
        100,
        40,
        Column::nested("content"),
    )));
    let id = ui.semantics().next().unwrap().id;
    ui.dispatch(Input::PointerDown { x: 235, y: 4 });
    assert_eq!(ui.dispatch(Input::PointerMove { x: 235, y: 0 }), None);
    assert_eq!(ui.dispatch(Input::PointerUp { x: 235, y: 15 }), None);
    assert_eq!(
        ui.dispatch(Input::Wheel {
            x: 235,
            y: 4,
            delta: 5
        }),
        Some(id)
    );
    assert_eq!(ui.scroll_change(id), Some(45));
}

#[test]
fn repeated_menu_open_close_reuses_nodes_and_expires_targets() {
    let mut ui = Ui::default();
    ui.set_view(
        root(240, 140)
            .overlay(Overlay::dropdown("files", "Files").option(MenuItem::new(1, "Open"))),
    );
    let mut mounted_capacity = None;
    for _ in 0..32 {
        let trigger = ui.semantics().next().unwrap().target;
        ui.perform(trigger, Action::Activate);
        let entry = ui
            .semantics()
            .find(|node| node.option == Some(1))
            .unwrap()
            .target;
        let capacity = ui.layout.nodes.capacity();
        assert_eq!(*mounted_capacity.get_or_insert(capacity), capacity);
        key(&mut ui, Key::Escape);
        assert_eq!(ui.layout.nodes.len(), 1);
        assert_eq!(ui.perform(entry, Action::Activate), None);
        assert_eq!(ui.semantics().next().unwrap().expanded, Some(false));
    }
}

#[cfg(feature = "text")]
#[test]
fn shaped_stops_follow_grapheme_boundaries_and_caret_survives_bottom_clip() {
    use crate::core::{Paint, scene_paint};
    use unicode_segmentation::UnicodeSegmentation;
    let font = include_bytes!(
        "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    );
    let mut text = crate::TextEngine::new(font, "IBM Plex Sans").unwrap();
    let style = TextStyle::new(16, crate::Color::rgb(0, 0, 0));
    let mixed = "office e\u{301} 👨‍👩‍👦 שלום";
    let stops = text.positions(mixed, style, Some(76));
    assert!(stops.iter().any(|p| p.0 == 0));
    assert!(stops.iter().any(|p| p.2 > 0));
    assert!(stops.iter().all(|p| {
        p.0 == mixed.len() || mixed.grapheme_indices(true).any(|(byte, _)| byte == p.0)
    }));

    let mut ui = Ui::default();
    ui.set_measured_view(
        root(240, 81).text_area(TextArea::new("area", "Notes", "first\nsecond\nthird", 4)),
        &mut text,
    );
    key(&mut ui, Key::Tab);
    let style = ui.layout.nodes[0].leaf.text_style;
    let focus = crate::Theme::default().colors.focus;
    let mut scene = crate::Scene::default();
    text.append_ui(&mut scene, &ui).unwrap();
    let carets: Vec<_> = scene_paint(&scene)
        .iter()
        .filter_map(|p| match p {
            Paint::Solid(bounds, color) if *color == focus => Some(bounds.edges()),
            _ => None,
        })
        .collect();
    assert!(
        carets.iter().any(|b| b[2] - b[0] == 1 && b[3] == 81 - 3),
        "{carets:?}"
    );
    let x = carets.iter().find(|b| b[2] - b[0] == 1).unwrap()[0];
    ui.dispatch(Input::PointerDown {
        x,
        y: 81 - style.line_height() / 2,
    });
    assert_eq!(ui.editor.caret, "first\nsecond\nthird".len());
}

#[cfg(feature = "text")]
#[test]
fn shaped_positions_reuse_and_wrap() {
    let font = include_bytes!(
        "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    );
    let mut text = crate::TextEngine::new(font, "IBM Plex Sans").unwrap();
    assert!(crate::TextEngine::with_fallbacks(font, "IBM Plex Sans", &[&[1, 2, 3]]).is_err());
    let mut ui = Ui::default();
    let build = |w| {
        root(w, 240)
            .text_input(TextInput::new("t", "Title", "iWé"))
            .text_area(TextArea::new(
                "notes",
                "Notes",
                "one two three four five six seven eight nine ten\nline",
                2,
            ))
    };
    ui.set_measured_view(build(110), &mut text);
    let stops = &ui.layout.nodes[0].leaf.field().unwrap().stops;
    assert!(stops[1].x * 2 < stops[2].x);
    let addr = stops.as_ptr();
    let x = 8 + stops[1].x;
    let last = ui.layout.nodes[1]
        .leaf
        .field()
        .unwrap()
        .stops
        .last()
        .unwrap()
        .y;
    assert!(last > 48);
    ui.set_measured_view(build(110), &mut text);
    assert_eq!(
        ui.layout.nodes[0].leaf.field().unwrap().stops.as_ptr(),
        addr
    );
    ui.dispatch(Input::PointerDown { x, y: 42 });
    assert_eq!(ui.editor.caret, 1);
    ui.dispatch(Input::PointerMove { x: 90, y: 42 });
    assert_eq!(ui.selection(), 1..4);
    ui.dispatch(Input::PointerUp { x: 90, y: 42 });
    key(&mut ui, Key::Tab);
    key(&mut ui, Key::ArrowUp);
    assert!(ui.editor.caret < ui.text_value(ui.focus.unwrap()).unwrap().len());
    ui.set_measured_view(build(320), &mut text);
    assert!(
        ui.layout.nodes[1]
            .leaf
            .field()
            .unwrap()
            .stops
            .last()
            .unwrap()
            .y
            < last
    );
    let mut scene = crate::Scene::default();
    text.append_ui(&mut scene, &ui).unwrap();
    eprintln!("field stops reused for identical rebuild, wrapped y={last}");
}
#[cfg(feature = "text")]
#[test]
fn viewport_work_and_repeat_masks() {
    use crate::core::scene_paint;
    let font = include_bytes!(
        "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    );
    let mut text = crate::TextEngine::new(font, "IBM Plex Sans").unwrap();
    let mut ui = Ui::default();
    let mut baseline = None;
    for rows in [100usize, 1_000_000] {
        let mut counts = None;
        let mut peak_commands = 0;
        let mut peak_bytes = 0;
        for i in (0..64).chain((0..64).rev()) {
            let list = List::new("library", "Files", 150, rows, 30, i * 30).items(|j| {
                Column::nested("row")
                    .keyed(j as u64)
                    .label(Label::themed("id", format!("Recording {j:03}")))
            });
            ui.set_view(root(300, 150).scroll_area(list));
            assert_eq!(ui.layout.nodes.len(), 11);
            assert_eq!(
                *counts.get_or_insert(ui.layout.solve_counts),
                ui.layout.solve_counts
            );
            assert_eq!(ui.layout.solve_counts.mounted, 12);
            assert_eq!(ui.layout.solve_counts.memo_bytes, 0);
            let mut scene = crate::Scene::default();
            text.append_ui(&mut scene, &ui).unwrap();
            peak_commands = peak_commands.max(scene_paint(&scene).len());
            peak_bytes = peak_bytes.max(
                ui.layout.nodes.capacity() * std::mem::size_of::<layout::Node>()
                    + ui.layout.groups.capacity() * std::mem::size_of::<layout::GroupNode>()
                    + crate::core::scene_paint_capacity_bytes(&scene),
            );
        }
        eprintln!("viewport solver={counts:?}");
        let usage = (peak_commands, peak_bytes, text.mask_usage(), counts);
        eprintln!(
            "dataset={rows} views=128 visible=5 peak_commands={peak_commands} vector_capacity_bytes={peak_bytes} glyph_entries_bytes={:?}",
            text.mask_usage()
        );
        if let Some(first) = baseline {
            assert_eq!(first, usage);
        }
        baseline = Some(usage);
    }
}
#[test]
fn tiny_surfaces_and_stationary_scrollbar() {
    let mut ui = Ui::default();
    ui.set_view(
        root(210, 62).overlay(
            Overlay::dropdown("x", "File")
                .option(MenuItem::new(5, "Open"))
                .option(MenuItem::new(6, "New")),
        ),
    );
    assert!(ui.semantics().next().unwrap().actions.is_empty());
    ui.set_view(root(240, 140).scroll_area(ScrollArea::new(
        "v",
        "Viewport",
        100,
        99,
        5,
        Column::nested("content"),
    )));
    assert_eq!(ui.semantics().next().unwrap().scroll.unwrap().offset, 0);
    assert!(
        ui.dispatch(Input::Wheel {
            x: 45,
            y: 12,
            delta: 8
        })
        .is_none()
    );
    ui.set_view(root(240, 140).scroll_area(ScrollArea::new(
        "v",
        "Viewport",
        100,
        100000,
        7,
        Column::nested("content"),
    )));
    ui.dispatch(Input::PointerDown { x: 236, y: 5 });
    ui.take_redraw();
    for _ in 0..100 {
        assert!(ui.dispatch(Input::PointerMove { x: 236, y: 5 }).is_none())
    }
    assert!(ui.dispatch(Input::PointerUp { x: 236, y: 5 }).is_none());
    assert!(!ui.needs_redraw());
    for event in [
        Input::Text("sentinel"),
        Input::Paste("sentinel"),
        Input::Preedit("sentinel"),
    ] {
        assert!(!format!("{event:?}").contains("sentinel"))
    }
}

#[test]
fn nested_rich_dialog_and_select_stacking() {
    let build = |name: &str, notify: bool, theme: u64, enabled: bool| {
        let name = name.to_string();
        root(420, 340)
            .button(Button::themed("bg", "Background"))
            .overlay(
                Overlay::dialog("prefs", "Preferences", "Edit profile")
                    .disabled(!enabled)
                    .content(move || {
                        Column::nested("dlg-body")
                            .spacing(4, 6)
                            .text_input(TextInput::new("name", "Name", name.clone()))
                            .checkbox(Checkbox::new("notify", "Notifications", notify))
                            .overlay(
                                Overlay::select("theme", "Theme", Some(theme))
                                    .option(MenuItem::new(1, "Light"))
                                    .option(MenuItem::new(2, "Dark"))
                                    .option(MenuItem::new(3, "System")),
                            )
                    })
                    .option(MenuItem::new(10, "Cancel"))
                    .option(MenuItem::new(11, "Save")),
            )
    };

    let mut ui = Ui::default();
    let mut name = String::from("Ada");
    let notify = true;
    let mut theme = 1u64;
    ui.set_view(build(&name, notify, theme, true));

    // Lazy allocation: no rich dialog nodes exist before opening.
    let base_nodes = ui.layout.nodes.len();
    let base_groups = ui.layout.groups.len();
    assert!(!ui.semantics().any(|n| n.role == Role::TextInput));
    assert!(!ui.semantics().any(|n| n.role == Role::Select));

    let dialog_node = ui.semantics().find(|n| n.role == Role::Dialog).unwrap();
    let dialog_id = dialog_node.id;
    let bg_target = ui
        .semantics()
        .find(|n| n.role == Role::Button)
        .unwrap()
        .target;
    ui.perform(dialog_node.target, Action::Activate);
    assert_eq!(ui.open.len(), 1);
    assert!(ui.semantics().find(|n| n.id == dialog_id).unwrap().expanded == Some(true));

    // Background button is blocked by modal dialog; stale target rejected.
    assert!(
        ui.semantics()
            .find(|n| n.role == Role::Button)
            .unwrap()
            .actions
            .is_empty()
    );
    assert_eq!(ui.perform(bg_target, Action::Activate), None);

    // Rich children report Dialog as semantic parent and receive focus.
    let name_node = ui.semantics().find(|n| n.role == Role::TextInput).unwrap();
    assert_eq!(name_node.parent, Some(dialog_id));
    assert_eq!(ui.focus, Some(name_node.id));

    // Type inside dialog TextInput and rebuild view: dialog stays open, focus & caret preserved.
    let name_id = name_node.id;
    ui.dispatch(Input::Text("!"));
    if let Some(ch) = ui.take_text_change(name_id) {
        name = ch.value;
    }
    ui.set_view(build(&name, notify, theme, true));
    assert_eq!(ui.open.len(), 1);
    assert_eq!(ui.focus, Some(name_id));
    assert_eq!(
        ui.semantics()
            .find(|n| n.id == name_id)
            .unwrap()
            .editable
            .unwrap()
            .value,
        "Ada!"
    );

    // Tab through dialog controls to nested Select, verify modal focus trap wraps.
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus.unwrap().role(), Role::Checkbox);
    key(&mut ui, Key::Tab);
    let select_id = ui.focus.unwrap();
    assert_eq!(select_id.role(), Role::Select);
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus.unwrap().option, Some(10));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus.unwrap().option, Some(11));
    key(&mut ui, Key::Tab);
    assert_eq!(ui.focus, Some(name_id)); // wrapped inside modal!
    key(&mut ui, Key::BackTab);
    assert_eq!(ui.focus.unwrap().option, Some(11));

    // Open nested Select inside Dialog -> stack depth 2.
    let select_target = ui.semantics().find(|n| n.id == select_id).unwrap().target;
    ui.perform(select_target, Action::Activate);
    assert_eq!(ui.open.len(), 2);
    assert_eq!(
        ui.semantics().find(|n| n.id == select_id).unwrap().expanded,
        Some(true)
    );
    // Dialog rich controls are blocked while nested Select is active; Select items parented to Select.
    assert!(
        ui.semantics()
            .find(|n| n.id == name_id)
            .unwrap()
            .actions
            .is_empty()
    );
    let dark_item = ui
        .semantics()
        .find(|n| n.role == Role::MenuItem && n.option == Some(2))
        .unwrap();
    assert_eq!(dark_item.parent, Some(select_id));
    let cancel_item = ui
        .semantics()
        .find(|n| n.role == Role::MenuItem && n.option == Some(10))
        .unwrap();
    assert_eq!(cancel_item.parent, Some(dialog_id));

    // Escape closes ONLY nested Select and restores focus to Select trigger inside Dialog.
    key(&mut ui, Key::Escape);
    assert_eq!(ui.open.len(), 1);
    assert_eq!(ui.focus, Some(select_id));

    // Re-open nested Select and choose option 2 ("Dark").
    enter(&mut ui);
    assert_eq!(ui.open.len(), 2);
    key(&mut ui, Key::ArrowDown);
    assert_eq!(enter(&mut ui), Some(select_id));
    assert_eq!(ui.menu_change(select_id).unwrap().key, 2);
    theme = 2;
    assert_eq!(ui.open.len(), 1);
    assert_eq!(ui.focus, Some(select_id));
    ui.set_view(build(&name, notify, theme, true));
    assert_eq!(ui.open.len(), 1);

    // Owner disable unwinds stacked Dialog + nested Select cleanly.
    enter(&mut ui);
    assert_eq!(ui.open.len(), 2);
    ui.set_view(build(&name, notify, theme, false));
    assert!(ui.open.is_empty());
    assert!(ui.focus.is_none());
    assert_eq!(ui.layout.nodes.len(), base_nodes);
    assert_eq!(ui.layout.groups.len(), base_groups);

    // 32 open/close cycles of rich Dialog + nested Select keep capacity bounded and exact release.
    ui.set_view(build(&name, notify, theme, true));
    let mut cap_after_warmup = None;
    for cycle in 0..32 {
        let dlg = ui
            .semantics()
            .find(|n| n.role == Role::Dialog)
            .unwrap()
            .target;
        ui.perform(dlg, Action::Activate);
        let sel = ui
            .semantics()
            .find(|n| n.role == Role::Select)
            .unwrap()
            .target;
        ui.perform(sel, Action::Activate);
        assert_eq!(ui.open.len(), 2);
        key(&mut ui, Key::Escape);
        key(&mut ui, Key::Escape);
        assert!(ui.open.is_empty());
        assert_eq!(ui.layout.nodes.len(), base_nodes);
        assert_eq!(ui.layout.groups.len(), base_groups);
        let cap = (ui.layout.nodes.capacity(), ui.layout.groups.capacity());
        if cycle == 1 {
            cap_after_warmup = Some(cap);
        } else if let Some(expected) = cap_after_warmup {
            assert_eq!(cap, expected);
        }
    }
}

#[test]
fn oversized_scrollable_menu_and_rich_popover_dismissal() {
    let menu_view = || {
        let mut sel = Overlay::select("tz", "Timezone", Some(1));
        for i in 1..=24 {
            sel = sel.option(MenuItem::new(i, format!("Zone {i:02}")));
        }
        root(280, 160).overlay(sel)
    };
    let mut ui = Ui::default();
    ui.set_view(menu_view());
    let trigger = ui
        .semantics()
        .find(|n| n.role == Role::Select)
        .unwrap()
        .target;
    ui.perform(trigger, Action::Activate);
    let open = ui.top_overlay().unwrap();
    assert!(open.max_scroll > 0);
    assert!(open.panel.bottom() <= 160);
    assert_eq!(open.scroll, 0);

    // Not all 24 items are visible simultaneously.
    let visible_items = ui.semantics().filter(|n| n.role == Role::MenuItem).count();
    assert!(visible_items < 24 && visible_items >= 2);

    // End jumps to item 24 and scrolls to bottom; Home returns to top.
    key(&mut ui, Key::End);
    assert_eq!(ui.focus.unwrap().option, Some(24));
    assert_eq!(ui.top_overlay().unwrap().scroll, open.max_scroll);
    assert!(ui.semantics().any(|n| n.option == Some(24)));

    // Rebuild preserves menu scroll and focused item.
    ui.set_view(menu_view());
    assert_eq!(ui.top_overlay().unwrap().scroll, open.max_scroll);
    assert_eq!(ui.focus.unwrap().option, Some(24));

    key(&mut ui, Key::Home);
    assert_eq!(ui.focus.unwrap().option, Some(1));
    assert_eq!(ui.top_overlay().unwrap().scroll, 0);

    // PageDown and Wheel scroll cleanly within bounds.
    key(&mut ui, Key::PageDown);
    let after_page = ui.focus.unwrap().option.unwrap();
    assert!(after_page > 1);
    let panel = ui.top_overlay().unwrap().panel;
    ui.dispatch(Input::Wheel {
        x: panel.left() + 20,
        y: panel.top() + 20,
        delta: 60,
    });
    assert!(ui.top_overlay().unwrap().scroll > 0);

    // Stacked non-modal rich Popover + nested Dropdown dismiss together on outside click.
    ui.set_view(root(360, 260).overlay(
        Overlay::popover("info", "Inspector", "Layer options").content(|| {
            Column::nested("pop-body").spacing(4, 4).overlay(
                Overlay::dropdown("act", "Actions")
                    .option(MenuItem::new(1, "Copy"))
                    .option(MenuItem::new(2, "Reset")),
            )
        }),
    ));
    let pop = ui
        .semantics()
        .find(|n| n.role == Role::Popover)
        .unwrap()
        .target;
    ui.perform(pop, Action::Activate);
    let act = ui
        .semantics()
        .find(|n| n.role == Role::Dropdown)
        .unwrap()
        .target;
    ui.perform(act, Action::Activate);
    assert_eq!(ui.open.len(), 2);
    // Click far outside both panels dismisses both stacked non-modal overlays.
    ui.dispatch(Input::PointerDown { x: 350, y: 250 });
    assert!(ui.open.is_empty());
}

#[test]
fn hierarchy_export_actions_redaction_and_million_row_bounds() {
    let total_rows = 1_000_000usize;
    let build = |offset: i32, secret: &str| {
        let secret = secret.to_string();
        let header = Row::new("cols")
            .spacing(4, 8)
            .label(Label::themed("h0", "ID"))
            .width(Width::Fixed(72))
            .label(Label::themed("h1", "Name"));
        let table = List::new("records", "Records", 120, total_rows, 32, offset)
            .header(header)
            .table(|row| {
                Row::new("rec")
                    .keyed(row as u64 + 1)
                    .spacing(4, 8)
                    .label(Label::themed("c0", format!("#{row}")))
                    .width(Width::Fixed(72))
                    .label(Label::themed("c1", format!("Item {row}")))
            });
        root(460, 320)
            .spacing(8, 8)
            .password_input(PasswordInput::new("pw", "Passphrase", secret))
            .scroll_area(table)
            .overlay(
                Overlay::dialog("confirm", "Delete", "Delete item?")
                    .content(|| {
                        Column::nested("dlg").spacing(4, 4).overlay(
                            Overlay::select("scope", "Scope", Some(1))
                                .option(MenuItem::new(1, "Selected"))
                                .option(MenuItem::new(2, "All")),
                        )
                    })
                    .option(MenuItem::new(10, "Cancel"))
                    .option(MenuItem::new(11, "Confirm")),
            )
    };

    let mut ui = Ui::default();
    ui.set_view(build(0, "top-secret-password"));
    let tree = ui.export_hierarchy();
    assert_eq!(tree.overlays.len(), 0);
    // Bounded mounted node count: never fabricates 1,000,000 unmounted rows.
    assert!(
        tree.node_count() < 20,
        "unexpected mounted count: {}",
        tree.node_count()
    );
    let rendered = tree.to_text();
    assert!(rendered.contains("rows=1000000"), "{rendered}");
    assert!(!rendered.contains("top-secret-password"), "{rendered}");
    assert!(!format!("{tree:?}").contains("top-secret-password"));

    // Verify table node carries children (headers + mounted rows + cells) and PageDown action.
    let table = tree.roots.iter().find(|n| n.role == Role::Table).unwrap();
    assert_eq!(table.scroll.unwrap().count, Some(1_000_000));
    assert!(table.actions.contains(&Action::PageDown));
    assert!(table.children.iter().any(|c| c.role == Role::ColumnHeader));
    assert!(table.children.iter().any(|c| c.role == Role::Row));

    // Action::PageDown on Table dispatches through ordinary scroll proposal.
    let tbl_target = table.target;
    let moved = ui.perform(tbl_target, Action::PageDown);
    assert_eq!(moved, Some(ElementId::table("records")));
    assert!(ui.scroll_change(ElementId::table("records")).unwrap() > 0);

    // Open Dialog and nested Select, export hierarchy, verify modal_blocked + overlays + Action::Dismiss.
    let dlg_target = ui
        .semantics()
        .find(|n| n.role == Role::Dialog)
        .unwrap()
        .target;
    ui.perform(dlg_target, Action::Activate);
    let sel_target = ui
        .semantics()
        .find(|n| n.role == Role::Select)
        .unwrap()
        .target;
    ui.perform(sel_target, Action::Activate);

    let open_tree = ui.export_hierarchy();
    assert_eq!(open_tree.overlays.len(), 2);
    assert!(open_tree.overlays[0].modal);
    assert!(!open_tree.overlays[1].modal);
    let pw = open_tree
        .roots
        .iter()
        .find(|n| n.role == Role::PasswordInput)
        .unwrap();
    assert!(pw.modal_blocked && pw.actions.is_empty() && pw.value.is_none());

    // Dismiss top Select via semantic Action::Dismiss, then dismiss Dialog via Action::Dismiss.
    let opt = ui
        .semantics()
        .find(|n| n.role == Role::MenuItem && n.option == Some(1))
        .unwrap();
    assert!(opt.actions.contains(&Action::Dismiss));
    let opt_target = opt.target;
    ui.perform(opt_target, Action::Dismiss);
    assert_eq!(ui.open.len(), 1);

    let cancel = ui
        .semantics()
        .find(|n| n.role == Role::MenuItem && n.option == Some(10))
        .unwrap();
    assert!(cancel.actions.contains(&Action::Dismiss));
    let cancel_target = cancel.target;
    ui.perform(cancel_target, Action::Dismiss);
    assert!(ui.open.is_empty());

    // Stale target from before dismiss is rejected cleanly without redraw.
    ui.take_redraw();
    assert_eq!(ui.perform(opt_target, Action::Dismiss), None);
    assert!(!ui.needs_redraw());
}

#[test]
fn repeated_lifecycle_resize_theme_overlay_collection_text_and_motion_stay_bounded() {
    use std::time::Duration;

    let mut ui = Ui::default();
    ui.set_transitions(true);
    let mut offset = 0i32;
    let mut note = String::from("Initial");
    let mut settled_nodes_cap = None;
    let mut settled_groups_cap = None;

    for cycle in 0..16usize {
        let wide = cycle % 2 == 0;
        let width = if wide { 640 } else { 360 };
        let theme = if wide {
            crate::Theme::light()
        } else {
            crate::Theme::dark()
        };
        let active_spin = cycle < 8;
        let build = |offset: i32, note: &str, active_spin: bool| {
            let list = List::new("items", "Records", 120, 1_000_000, 30, offset).items(|i| {
                Column::nested("row")
                    .keyed(i as u64)
                    .label(Label::themed("name", format!("Record {i}")))
            });
            Column::new("root", Rect::new(0, 0, width, 360))
                .theme(theme)
                .text_input(TextInput::new("note", "Note", note))
                .spinner(Spinner::new("busy", "Syncing").active(active_spin))
                .overlay(
                    Overlay::dropdown("menu", "Actions")
                        .option(MenuItem::new(1, "Refresh"))
                        .option(MenuItem::new(2, "Export")),
                )
                .scroll_area(list)
        };
        ui.set_view(build(offset, &note, active_spin));
        // Open and close dropdown overlay cleanly every cycle.
        let trigger = ui
            .semantics()
            .find(|n| n.role == Role::Dropdown)
            .unwrap()
            .target;
        ui.perform(trigger, Action::Activate);
        assert_eq!(ui.open.len(), 1);
        key(&mut ui, Key::Escape);
        assert!(ui.open.is_empty());

        // Navigate 1,000,000-record collection via PageDown and commit offset.
        let list_target = ui
            .semantics()
            .find(|n| n.role == Role::List)
            .unwrap()
            .target;
        if let Some(id) = ui.perform(list_target, Action::PageDown)
            && let Some(next_off) = ui.scroll_change(id)
        {
            offset = next_off;
        }
        // Advance motion through completion.
        ui.advance_motion(Duration::from_millis(160));
        note = format!("Rev {cycle}");
        ui.set_view(build(offset, &note, active_spin));

        // After warmup cycles, capacities stay strictly bounded without runaway growth.
        if cycle >= 4 {
            let ncap = ui.layout.nodes.capacity();
            let gcap = ui.layout.groups.capacity();
            assert!(ncap <= 64, "unbounded node capacity: {ncap}");
            assert!(gcap <= 32, "unbounded group capacity: {gcap}");
            if let Some(prev) = settled_nodes_cap {
                assert_eq!(prev, ncap);
            } else {
                settled_nodes_cap = Some(ncap);
            }
            if let Some(prev) = settled_groups_cap {
                assert_eq!(prev, gcap);
            } else {
                settled_groups_cap = Some(gcap);
            }
        }
    }

    // With spinner stopped and reduced motion / transitions settled, idle loop schedules zero frames.
    ui.set_reduced_motion(true);
    ui.advance_motion(Duration::from_millis(200));
    ui.take_redraw();
    assert_eq!(ui.next_frame(), None);
    assert!(!ui.advance_motion(Duration::from_secs(5)));
    assert!(!ui.needs_redraw());
}

#[cfg(feature = "text")]
#[test]
fn measured_notes_reuse_local_positions_after_translation_and_reorder() {
    let font = include_bytes!(
        "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    );
    let mut text = crate::TextEngine::new(font, "IBM Plex Sans").unwrap();
    let mut ui = Ui::default();
    let area = || TextArea::new("a", "Title", "word one two three four five", 4);
    ui.set_measured_view(root(160, 400).text_area(area()), &mut text);
    let ptr = ui.layout.nodes[0].leaf.field().unwrap().stops.as_ptr();
    ui.set_measured_view(
        Column::new("root", Rect::new(20, 30, 160, 400))
            .button(Button::themed("b", "Go"))
            .text_area(area()),
        &mut text,
    );
    assert_eq!(ptr, ui.layout.nodes[1].leaf.field().unwrap().stops.as_ptr());
}

#[test]
fn window_state_reports_changes_and_stays_quiet_on_repeats() {
    let mut ui = Ui::default();
    let initial = ui.window_state();
    assert_eq!(initial, crate::WindowState::default());
    assert!(initial.focused && !initial.maximized && !initial.fullscreen);
    assert!(!ui.take_redraw());

    assert!(!ui.set_window_state(initial));
    assert!(!ui.take_redraw());

    let unfocused_max = crate::WindowState {
        focused: false,
        maximized: true,
        fullscreen: false,
    };
    assert!(ui.set_window_state(unfocused_max));
    assert_eq!(ui.window_state(), unfocused_max);
    assert!(ui.take_redraw());

    assert!(!ui.set_window_state(unfocused_max));
    assert!(!ui.take_redraw());
}

#[test]
fn window_position_tracks_outer_coords_without_forcing_redraw() {
    let mut ui = Ui::default();
    assert_eq!(ui.window_position(), None);
    assert!(!ui.set_window_position(None));
    assert!(ui.set_window_position(Some([120, 84])));
    assert_eq!(ui.window_position(), Some([120, 84]));
    assert!(!ui.take_redraw());
    assert!(!ui.set_window_position(Some([120, 84])));
    assert!(ui.set_window_position(Some([200, 140])));
    assert_eq!(ui.window_position(), Some([200, 140]));
}
