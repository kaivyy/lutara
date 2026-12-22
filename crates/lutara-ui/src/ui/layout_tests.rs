use super::*;
use crate::core::RectExt;
use crate::{Color, Theme};

const BOX: Rect = Rect::new(10, 20, 103, 100);

fn view(bounds: Rect) -> Column {
    Column::new("root", bounds).spacing(5, 7).row(
        Row::new("split")
            .spacing(0, 4)
            .column(
                Column::nested("left")
                    .spacing(0, 3)
                    .checkbox(Checkbox::new("active", "First", false))
                    .button(Button::themed("last", "Partly visible")),
            )
            .row(
                Row::new("right")
                    .spacing(0, 2)
                    .button(Button::themed("active", "Second"))
                    .checkbox(Checkbox::new("disabled", "Unavailable", false).disabled(true)),
            ),
    )
}

#[test]
fn nested_slots_and_parent_links_are_visible_without_rendering() {
    let mut ui = Ui::default();
    ui.set_view(view(Rect::new(10, 20, 103, 68)));
    let groups: Vec<_> = ui.layout_groups().collect();
    assert_eq!(
        groups
            .iter()
            .map(|g| (g.scope, g.parent_scope))
            .collect::<Vec<_>>(),
        [
            ("root", None),
            ("split", Some("root")),
            ("left", Some("split")),
            ("right", Some("split")),
        ]
    );
    let leaves: Vec<_> = ui.semantics().collect();
    assert_eq!(leaves[0].id, ElementId::checkbox("left", "active"));
    assert_eq!(leaves[2].id, ElementId::button("right", "active"));
    assert_eq!(leaves[0].layout_bounds.edges(), [15, 25, 60, 57]);
    assert_eq!(leaves[2].layout_bounds.edges()[..3], [64, 25, 85]);
    assert_eq!(leaves[3].layout_bounds.edges()[..3], [87, 25, 108]);
    assert_eq!(leaves[1].layout_bounds.edges()[1], 60);
    assert_eq!(leaves[1].bounds.edges(), [15, 60, 60, 83]);
    assert_eq!(
        groups[1].layout_bounds.edges()[3],
        leaves[1].layout_bounds.edges()[3]
    );
    assert_eq!(groups[1].visible_bounds.unwrap().edges()[3], 83);
    ui.dispatch(Input::PointerDown { x: 20, y: 84 });
    assert_eq!(ui.dispatch(Input::PointerUp { x: 20, y: 84 }), None);
    ui.dispatch(Input::PointerDown { x: 62, y: 30 });
    assert_eq!(ui.dispatch(Input::PointerUp { x: 62, y: 30 }), None);
}

#[test]
fn tab_uses_nested_source_order_and_live_scope_survives_replacement() {
    let mut ui = Ui::default();
    ui.set_view(view(BOX));
    let first = ElementId::checkbox("left", "active");
    let last = ElementId::button("left", "last");
    let second = ElementId::button("right", "active");
    for expected in [first, last, second, first] {
        assert_eq!(ui.dispatch(Input::Key(Key::Tab, KeyState::Down)), None);
        assert!(ui.semantics().any(|n| n.id == expected && n.focused));
    }
    ui.dispatch(Input::Key(Key::Space, KeyState::Down));
    ui.set_view(view(BOX));
    assert_eq!(
        ui.dispatch(Input::Key(Key::Space, KeyState::Up)),
        Some(first)
    );
    assert_eq!(ui.checkbox_change(first), Some(true));
    assert!(ui.take_redraw());
    assert!(!ui.take_redraw());
    ui.dispatch(Input::Key(Key::Space, KeyState::Down));
    ui.set_view(view(Rect::new(10, 20, 103, 8)));
    assert_eq!(ui.layout_groups().count(), 4);
    assert!(
        ui.layout_groups()
            .skip(1)
            .all(|g| g.visible_bounds.is_none())
    );
    assert_eq!(ui.semantics().count(), 0);
    assert_eq!(ui.dispatch(Input::Key(Key::Space, KeyState::Up)), None);
}

#[test]
fn nested_theme_overrides_apply_only_in_their_group() {
    let mut ui = Ui::default();
    let mut local = Theme::dark();
    local.colors.foreground = Color::rgb(10, 20, 30);
    ui.set_view(
        Column::new("root", BOX).theme(Theme::light()).row(
            Row::new("row")
                .label(Label::themed("outside", "Outside"))
                .column(
                    Column::nested("nested")
                        .theme(local)
                        .label(Label::themed("inside", "Inside"))
                        .column(Column::nested("child").label(Label::themed("inside", "Child"))),
                ),
        ),
    );
    let nodes = &ui.layout.nodes;
    assert_eq!(
        nodes[0].leaf.text_style.color,
        Theme::light().colors.foreground
    );
    assert_eq!(nodes[1].leaf.text_style.color, local.colors.foreground);
    assert_eq!(nodes[2].leaf.text_style.color, local.colors.foreground);
}

#[test]
#[should_panic(expected = "duplicate group scope: repeated")]
fn duplicate_group_scope_cannot_alias_cross_branch_identity() {
    Ui::default().set_view(
        Column::new("root", BOX)
            .column(Column::nested("repeated"))
            .row(Row::new("other").column(Column::nested("repeated"))),
    );
}

#[test]
fn nested_intrinsic_and_vertical_redistribution() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("page", Rect::new(0, 0, 301, 240))
            .spacing(0, 10)
            .row(
                Row::new("header")
                    .spacing(4, 4)
                    .column(Column::nested("title").label(Label::themed("title", "Title")))
                    .width(Width::Content)
                    .label(Label::themed("nav", "Go"))
                    .width(Width::Content),
            )
            .width(Width::Content)
            .column(Column::nested("short").flex_height(20, 50))
            .column(Column::nested("body").flex_height(20, 200)),
    );
    let edges: Vec<_> = ui
        .layout_groups()
        .map(|g| g.layout_bounds.edges())
        .collect();
    eprintln!("geometry={edges:?} counts={:?}", ui.layout.solve_counts);
    assert_eq!(edges[1], [0, 0, 75, 32]);
    assert_eq!(edges[3], [0, 42, 301, 92]);
    assert_eq!(edges[4], [0, 102, 301, 240]);
    assert_eq!(ui.layout.solve_counts.measurements, 2);
    assert!(ui.layout.solve_counts.hits > 0);
}
#[test]
fn constrained_shrink_stretch_and_nested_wrap() {
    let mut ui = Ui::default();
    for (w, edge, lines) in [(400, 160, 1), (260, 100, 2), (161, 96, 2)] {
        ui.set_view(
            Column::new("page", Rect::new(0, 0, w, 160)).row(
                Row::new("body")
                    .spacing(0, 0)
                    .height(150)
                    .align(Align::Stretch)
                    .column(Column::nested("side"))
                    .width(Width::Shrink {
                        basis: 160,
                        min: 96,
                    })
                    .column(
                        Column::nested("main").row(
                            Row::new("wrap")
                                .wrap()
                                .spacing(0, 4)
                                .label(Label::themed("first", "A"))
                                .width(Width::Fixed(90))
                                .label(Label::themed("second", "B"))
                                .width(Width::Fixed(90)),
                        ),
                    )
                    .width(Width::flex(160)),
            ),
        );
        let g: Vec<_> = ui.layout_groups().collect();
        assert_eq!(g[2].layout_bounds.edges(), [0, 0, edge, 150]);
        assert_eq!(g[3].layout_bounds.left(), edge);
        assert_eq!(g[3].visible_bounds.unwrap().right(), w);
        assert_eq!(g[4].layout_bounds.bottom(), lines * 28 - 4);
        assert!(ui.semantics().all(|n| n.bounds.right() <= w));
    }
}
#[test]
fn odd_edges_redistribute_at_caps_and_saturate() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("page", Rect::new(0, 0, 101, 80)).row(
            Row::new("items")
                .spacing(0, 0)
                .label(Label::themed("a", "A"))
                .width(Width::Flex { min: 10, max: 20 })
                .label(Label::themed("b", "B"))
                .label(Label::themed("c", "C")),
        ),
    );
    let cells: Vec<_> = ui.semantics().map(|n| n.bounds.edges()).collect();
    assert_eq!(cells, [[0, 0, 20, 24], [20, 0, 61, 24], [61, 0, 101, 24]]);
    ui.set_view(
        Column::new(
            "page",
            Rect::new(i32::MAX - 8, i32::MAX - 4, i32::MAX, i32::MAX),
        )
        .row(
            Row::new("edge")
                .margin(u16::MAX)
                .spacing(i32::MAX, i32::MAX)
                .button(Button::themed("off", "Off")),
        ),
    );
    assert_eq!(ui.semantics().count(), 0);
}
#[test]
fn composite_keys_survive_reorder_and_reject_stale_targets() {
    let view = |keys: &[u64]| {
        keys.iter()
            .fold(Column::new("page", Rect::new(0, 0, 240, 300)), |c, &k| {
                c.column(
                    Column::nested("section").keyed(k).row(
                        Row::new("row")
                            .keyed(7)
                            .button(Button::themed("open", k.to_string())),
                    ),
                )
            })
    };
    let mut ui = Ui::default();
    ui.set_view(view(&[9, 8]));
    let (id, target) = {
        let n = ui.semantics().next().unwrap();
        (n.id, n.target)
    };
    assert_eq!(id.item(), Some(7));
    ui.perform(target, Action::Focus);
    ui.set_view(view(&[4, 8, 9]));
    assert_eq!(ui.focus, Some(id));
    assert_eq!(ui.perform(target, Action::Activate), None);
    let b = ui.semantics().find(|n| n.id == id).unwrap().bounds;
    ui.dispatch(Input::PointerDown {
        x: 1,
        y: b.top() + 1,
    });
    assert_eq!(
        ui.dispatch(Input::PointerUp {
            x: 1,
            y: b.top() + 1
        }),
        Some(id)
    );
    ui.set_view(view(&[8]));
    assert!(ui.focus.is_none());
}
#[test]
fn wrapping_reanchors_open_menu() {
    let mut ui = Ui::default();
    let view = |w| {
        Column::new("page", Rect::new(0, 0, w, 300))
            .label(Label::themed("note", "a".repeat(40)).wrap())
            .overlay(Overlay::dropdown("open", "Open").option(MenuItem::new(1, "One")))
    };
    ui.set_view(view(400));
    let target = ui.semantics().last().unwrap().target;
    ui.perform(target, Action::Activate);
    let top = ui.top_overlay().unwrap().panel.top();
    ui.set_view(view(180));
    assert_eq!(ui.semantics().next().unwrap().bounds.bottom(), 48);
    assert_eq!(ui.top_overlay().unwrap().panel.top(), top + 24);
    assert!(
        ui.semantics()
            .any(|n| n.role == Role::MenuItem && n.focused)
    );
}

#[test]
fn nested_work_and_secret_free_measurements() {
    let mut group = Column::nested("field")
        .password_input(PasswordInput::new("p", "Access", "sensitive"))
        .width(Width::Content);
    for k in 0..10 {
        group = Column::nested("layer").keyed(k).column(group);
    }
    let mut calls = 0;
    let layout = Layout::resolve(
        Column::new("page", Rect::new(0, 0, 280, 300)).column(group),
        &mut |s, _, _| {
            assert!(s == "Access");
            calls += 1;
            (60, 24)
        },
    );
    eprintln!("nested counts={:?}", layout.solve_counts);
    assert_eq!(calls, 1);
}

#[cfg(feature = "text")]
#[test]
fn measured_paragraph_reflows_and_releases_memo() {
    let mut ui = Ui::default();
    let mut text = crate::TextEngine::new(
        include_bytes!(
            "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        ),
        "IBM Plex Sans",
    )
    .unwrap();
    for (w, h) in [(448, 48), (220, 96), (148, 120), (448, 48)] {
        ui.set_measured_view(Column::new("page",Rect::new(0,0,w,300)).column(
         Column::nested("section").label(Label::themed("note","Review the account details before saving your preferences for this workspace.").wrap())),&mut text);
        let counts = ui.layout.solve_counts;
        eprintln!("paragraph width={w} counts={counts:?}");
        assert_eq!(ui.semantics().next().unwrap().bounds.bottom(), h);
        assert!(counts.measurements > 0 && counts.measurements <= 2);
        assert!(counts.hits > 0);
    }
}

#[test]
fn nested_row_can_size_from_unconstrained_children() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("p", Rect::new(0, 0, 300, 180))
            .align(Align::End)
            .row(
                Row::new("tools")
                    .spacing(2, 6)
                    .label(Label::themed("x", "ABC"))
                    .label(Label::themed("y", "More")),
            )
            .width(Width::Content),
    );
    let g = ui.layout_groups().last().unwrap();
    assert_eq!(g.layout_bounds.edges(), [227, 0, 300, 28]);
    let n: Vec<_> = ui.semantics().collect();
    assert_eq!(n[0].bounds.right(), 256);
    assert_eq!(n[1].bounds.left(), 262);
}

#[test]
fn capped_column_and_inset_fixed_cells_respect_alignment() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("page", Rect::new(0, 0, 320, 120))
            .align(Align::End)
            .label(Label::themed("end", "Right"))
            .width(Width::Flex { min: 40, max: 100 })
            .column(
                Column::nested("box")
                    .margin(5)
                    .label(Label::themed("inside", "Inset")),
            )
            .width(Width::Fixed(100)),
    );
    let cells: Vec<_> = ui.semantics().map(|n| n.bounds.edges()).collect();
    assert_eq!(cells, [[220, 0, 320, 24], [225, 29, 315, 53]]);
}

#[test]
fn flat_replacement_reuses_only_compatible_geometry() {
    let build = |width, gap, flipped| {
        let (a, b) = if flipped { ("b", "a") } else { ("a", "b") };
        Column::new("panel", Rect::new(4, 5, width, 50))
            .spacing(2, gap)
            .button(Button::themed(a, "First"))
            .button(Button::themed(b, "Second"))
    };
    let mut ui = Ui::default();
    for (w, g, flip, reused) in [
        (100, 2, false, false),
        (100, 2, true, true),
        (95, 2, true, false),
        (95, 8, false, false),
    ] {
        ui.set_view(build(w, g, flip));
        let mut fresh = Ui::default();
        fresh.set_view(build(w, g, flip));
        assert_eq!(ui.layout.solve_counts.mounted == 0, reused);
        for (n, m) in ui.layout.nodes.iter().zip(&fresh.layout.nodes) {
            assert_eq!(
                (n.bounds, n.visible, n.leaf.id),
                (m.bounds, m.visible, m.leaf.id)
            );
        }
    }
    ui.set_view(
        Column::new("panel", Rect::new(4, 5, 95, 50))
            .spacing(2, 8)
            .text_area(TextArea::new("a", "Text", "", 3))
            .button(Button::themed("b", "Second")),
    );
    assert_ne!(ui.layout.solve_counts.mounted, 0);
}
