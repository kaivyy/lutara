use lutara::prelude::*;

fn view(doc: &RichDocument) -> Column {
    Column::new("notes", Rect::new(0, 0, 400, 260))
        .rich_text_editor(RichTextEditor::new("body", "Notes", doc, 4))
}
fn key(ui: &mut Ui, key: Key) {
    ui.dispatch(Input::Key(key, KeyState::Down));
    ui.dispatch(Input::Key(key, KeyState::Up));
}
const BLUE: RunStyle = RunStyle {
    color: Some(Color(24, 100, 180, 255)),
    weight: Some(650),
    italic: Some(true),
};

#[test]
fn edits_preserve_ranges_and_reject_stale_or_foreign_snapshots() {
    let mut doc = RichDocument::new("aab").unwrap();
    assert!(doc.format(0..1, BLUE));
    let mut ui = Ui::default();
    ui.set_view(view(&doc));
    let node = ui.semantics().next().unwrap();
    let (id, target) = (node.id, node.target);
    assert_eq!(id.role(), Role::TextArea);
    ui.perform(target, Action::Focus);
    key(&mut ui, Key::Home);
    key(&mut ui, Key::ArrowRight);
    ui.dispatch(Input::Preedit("a"));
    assert!(ui.take_rich_change(id).is_none());
    assert_eq!(ui.dispatch(Input::Text("a")), Some(id));
    let proposal = ui.take_rich_change(id).unwrap();
    assert!(doc.apply(proposal));
    assert_eq!(doc.text(), "aaab");
    assert_eq!(doc.runs()[0].range, 0..2);
    ui.set_view(view(&doc));
    ui.dispatch(Input::Shift(Key::ArrowRight));
    ui.dispatch(Input::Key(Key::Copy, KeyState::Down));
    assert_eq!(ui.take_copy().as_deref(), Some("a"));
    ui.dispatch(Input::Paste("x\ny"));
    let stale = ui.take_rich_change(id).unwrap();
    assert!(doc.undo() && doc.redo());
    assert!(!doc.apply(stale));
    ui.set_view(view(&doc));
    ui.dispatch(Input::Shift(Key::ArrowLeft));
    ui.dispatch(Input::Paste("x\ny"));
    let mut other = RichDocument::new(doc.text()).unwrap();
    assert!(!other.apply(ui.take_rich_change(id).unwrap()));
    ui.dispatch(Input::Paste("x\ny"));
    assert!(doc.apply(ui.take_rich_change(id).unwrap()));
    assert_eq!(doc.text(), "aax\nyb");
    assert_eq!(doc.runs()[1].style, RunStyle::default());
    assert!(doc.undo());
    assert_eq!(doc.text(), "aaab");
    assert!(doc.format(2..4, BLUE));
    assert_eq!(doc.runs().len(), 1);
    assert!(!doc.redo());
}

#[test]
fn bounded_history_graphemes_and_read_only() {
    assert!(RichDocument::new("a\rb").is_none());
    assert!(RichDocument::new(&"a".repeat(16385)).is_none());
    let mut doc = RichDocument::new("e\u{301}👩‍💻").unwrap();
    assert!(!doc.format(0..1, BLUE));
    for i in 0..20 {
        assert!(doc.format(
            0..3,
            if i % 2 == 0 {
                BLUE
            } else {
                RunStyle::default()
            }
        ));
    }
    assert_eq!(std::iter::from_fn(|| doc.undo().then_some(())).count(), 16);
    let mut ui = Ui::default();
    for disabled in [false, true] {
        ui.set_view(
            Column::new("notes", Rect::new(0, 0, 400, 260)).rich_text_editor(
                RichTextEditor::new("body", "Notes", &doc, 4)
                    .read_only(!disabled)
                    .disabled(disabled),
            ),
        );
        key(&mut ui, Key::Tab);
        key(&mut ui, Key::SelectAll);
        ui.dispatch(Input::Preedit("try"));
        let snapshot = ui.semantics().next().unwrap();
        assert!(snapshot.target.is_read_only() == !disabled);
        assert!(snapshot.preedit.is_none());
        assert!(ui.dispatch(Input::Text("x")).is_none());
        assert_eq!(ui.semantics().next().unwrap().focused, !disabled);
    }
}

#[test]
fn insertion_can_join_clusters_and_removes_interior_style_boundaries() {
    let mut doc = RichDocument::new("👩💻").unwrap();
    assert!(doc.format(0..4, BLUE));
    let mut ui = Ui::default();
    ui.set_view(view(&doc));
    key(&mut ui, Key::Tab);
    key(&mut ui, Key::Home);
    key(&mut ui, Key::ArrowRight);
    let id = ui.dispatch(Input::Text("\u{200d}")).unwrap();
    assert!(doc.apply(ui.take_rich_change(id).unwrap()));
    assert_eq!(
        doc.runs(),
        &[TextRun {
            range: 0..doc.text().len(),
            style: BLUE
        }]
    );
}

#[test]
fn run_limits_reject_fragmentation_without_changing_history() {
    let mut doc = RichDocument::new(&"x".repeat(258)).unwrap();
    for start in (0..256).step_by(2) {
        assert!(doc.format(start..start + 1, BLUE));
    }
    assert_eq!(doc.runs().len(), 256);
    assert!(!doc.format(256..257, BLUE));
    assert!(doc.undo());
    assert_eq!(doc.runs().len(), 254);
}

#[cfg(feature = "cpu-headless")]
#[test]
fn measured_rich_notes_wrap_and_reposition_the_ime_anchor() {
    let font =
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf");
    let mut text = TextEngine::new(font, "IBM Plex Sans").unwrap();
    let mut doc =
        RichDocument::new("First line with a long phrase that wraps in a narrow field.\nSecond")
            .unwrap();
    assert!(doc.format(0..5, BLUE));
    let mut ui = Ui::default();
    ui.set_measured_view(
        Column::new("notes", Rect::new(0, 0, 190, 360))
            .rich_text_editor(RichTextEditor::new("body", "Notes", &doc, 9)),
        &mut text,
    );
    key(&mut ui, Key::Tab);
    let end = ui.ime_cursor_area().unwrap().edges()[1];
    key(&mut ui, Key::ArrowUp);
    let wrapped = ui.ime_cursor_area().unwrap().edges()[1];
    key(&mut ui, Key::ArrowUp);
    assert!(end > wrapped && wrapped > ui.ime_cursor_area().unwrap().edges()[1]);
    ui.dispatch(Input::PreeditRange {
        text: "é",
        cursor: Some((0, 2)),
    });
    let mut scene = Scene::default();
    text.append_ui_sync(&mut scene, &mut ui).unwrap();
    assert!(ui.semantics().next().unwrap().preedit.is_some());
}
