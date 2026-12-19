use super::*;
use crate::core::RectExt;

const FIELD: ElementId = ElementId::text_input("view", "field");

fn view(value: &str, disabled: bool, height: i32) -> Column {
    Column::new("view", Rect::new(0, 0, 132, height))
        .text_input(
            TextInput::new("field", "Name", value)
                .placeholder("Type here")
                .disabled(disabled),
        )
        .button(Button::themed("save", "Save"))
}

fn press(ui: &mut Ui, key: Key) -> Option<ElementId> {
    ui.dispatch(Input::Key(key, KeyState::Down))
}

fn state(ui: &Ui) -> EditableText<'_> {
    let node = ui.semantics().find(|node| node.id == FIELD).unwrap();
    assert_eq!(node.role, Role::TextInput);
    assert_eq!(node.label, "Name");
    node.editable.unwrap()
}

fn commit(ui: &mut Ui, result: Option<ElementId>, expected: &str, caret: usize) {
    let id = result.unwrap();
    assert_eq!(id, FIELD);
    let change = ui.take_text_change(id).unwrap();
    assert_eq!(
        change,
        TextChange {
            id: FIELD,
            value: expected.into()
        }
    );
    assert!(ui.take_text_change(id).is_none());
    ui.set_view(view(&change.value, false, 140));
    assert_eq!(
        state(ui),
        EditableText {
            value: expected,
            caret: Some(caret)
        }
    );
}

#[test]
fn typed_changes_keep_grapheme_boundaries_and_app_ownership() {
    let mut ui = Ui::default();
    ui.set_view(view("é中🙂", false, 140));
    press(&mut ui, Key::Tab);
    assert_eq!(state(&ui).caret, Some(9));
    press(&mut ui, Key::ArrowLeft);
    let result = ui.dispatch(Input::Text("a\u{301}"));
    assert_eq!(state(&ui).value, "é中🙂");
    commit(&mut ui, result, "é中a\u{301}🙂", 8);
    let result = press(&mut ui, Key::Backspace);
    commit(&mut ui, result, "é中🙂", 5);
    let result = press(&mut ui, Key::Delete);
    commit(&mut ui, result, "é中", 5);
    press(&mut ui, Key::Home);
    press(&mut ui, Key::ArrowRight);
    assert_eq!(state(&ui).caret, Some(2));
    let result = press(&mut ui, Key::Space);
    commit(&mut ui, result, "é 中", 3);
    press(&mut ui, Key::End);
    assert_eq!(state(&ui).caret, Some(6));
}

#[test]
fn rejected_and_noop_edits_are_clean_and_coalesced() {
    let mut ui = Ui::default();
    ui.set_view(view("x", false, 140));
    press(&mut ui, Key::Tab);
    assert!(ui.take_redraw());
    assert_eq!(press(&mut ui, Key::Delete), None);
    assert_eq!(ui.dispatch(Input::Text("two\nlines")), None);
    assert_eq!(ui.dispatch(Input::Text("text\u{2028}line")), None);
    assert!(!ui.needs_redraw());
    assert_eq!(ui.dispatch(Input::Text("ignored")), Some(FIELD));
    assert!(!ui.needs_redraw());
    press(&mut ui, Key::End);
    assert!(ui.take_text_change(FIELD).is_none());
    assert!(!ui.needs_redraw());
    press(&mut ui, Key::Home);
    press(&mut ui, Key::ArrowRight);
    assert!(ui.take_redraw());
    assert!(!ui.take_redraw());
}

#[test]
fn view_replacement_reconciles_caret_and_clears_incompatible_focus() {
    let mut ui = Ui::default();
    ui.set_view(view("abc", false, 140));
    press(&mut ui, Key::Tab);
    ui.set_view(view("é中", false, 140));
    assert_eq!(state(&ui).caret, Some(2));
    ui.set_view(view("é中", true, 140));
    assert_eq!(state(&ui).caret, None);
    press(&mut ui, Key::Tab);
    assert!(
        ui.semantics()
            .any(|node| node.id == ElementId::button("view", "save") && node.focused)
    );
    assert_eq!(ui.dispatch(Input::Text("ignored")), None);
    ui.set_view(view("a", false, 140));
    press(&mut ui, Key::BackTab);
    assert_eq!(state(&ui).caret, Some(1));
    ui.set_view(
        Column::new("view", Rect::new(0, 0, 132, 140))
            .button(Button::themed("field", "Different role")),
    );
    assert!(ui.semantics().all(|n| !n.focused && n.editable.is_none()));
}

#[test]
fn pointer_focus_and_basic_position_respect_clipping() {
    let mut ui = Ui::default();
    ui.set_view(view("aébc", false, 42));
    assert_eq!(ui.semantics().next().unwrap().bounds.edges()[3], 42);
    ui.dispatch(Input::PointerDown { x: 24, y: 55 });
    assert_eq!(state(&ui).caret, None);
    ui.dispatch(Input::PointerDown { x: 24, y: 34 });
    assert_eq!(state(&ui).caret, Some(3));
    assert_eq!(ui.dispatch(Input::PointerUp { x: 24, y: 34 }), None);
    ui.dispatch(Input::PointerDown { x: 4, y: 34 });
    assert_eq!(state(&ui).caret, Some(0));
    ui.dispatch(Input::PointerDown { x: 128, y: 34 });
    assert_eq!(state(&ui).caret, Some(5));
}

fn key(ui: &mut Ui, k: Key) -> Option<ElementId> {
    ui.dispatch(Input::Key(k, KeyState::Down))
}

#[test]
fn ime_preedit_range_candidate_geometry_and_password_redaction() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("ime", Rect::new(0, 0, 260, 180))
            .text_input(TextInput::new("note", "Note", "hello"))
            .password_input(PasswordInput::new("pass", "Secret", "topsecret")),
    );
    assert!(ui.ime_cursor_area().is_none());
    key(&mut ui, Key::Tab);
    let area0 = ui
        .ime_cursor_area()
        .expect("candidate anchor while editing");
    assert!(area0.bottom() > area0.top() && area0.right() > area0.left());

    // PreeditRange exposes composition text and clamped cursor range in semantics.
    ui.dispatch(Input::PreeditRange {
        text: "nihon",
        cursor: Some((2, 5)),
    });
    let node = ui.semantics().next().unwrap();
    assert_eq!(
        node.preedit,
        Some(PreeditState {
            text: "nihon",
            cursor: Some((2, 5))
        })
    );
    let area1 = ui.ime_cursor_area().unwrap();
    assert!(area1.left() > area0.left());

    // Escape cancels preedit cleanly without emitting a text change.
    assert_eq!(key(&mut ui, Key::Escape), None);
    assert_eq!(ui.semantics().next().unwrap().preedit, None);

    // Commit replaces preedit with final committed text.
    ui.dispatch(Input::PreeditRange {
        text: "ka",
        cursor: Some((0, 2)),
    });
    let id = ui.dispatch(Input::Text("か")).unwrap();
    assert_eq!(ui.semantics().next().unwrap().preedit, None);
    assert_eq!(ui.take_text_change(id).unwrap().value, "helloか");

    // PasswordInput strictly redacts preedit, editable text, and candidate anchor.
    key(&mut ui, Key::Tab);
    ui.dispatch(Input::PreeditRange {
        text: "leak",
        cursor: Some((0, 4)),
    });
    assert!(ui.ime_cursor_area().is_none());
    let pass = ui
        .semantics()
        .find(|n| n.role == Role::PasswordInput)
        .unwrap();
    assert!(pass.editable.is_none() && pass.preedit.is_none());
    assert!(!format!("{pass:?}").contains("topsecret"));
    assert!(!format!("{pass:?}").contains("leak"));
}

#[cfg(feature = "text")]
#[test]
fn wrapped_affinity_ligatures_bidi_multiline_scroll_and_long_text_bounds() {
    use crate::core::scene_paint;
    let font = include_bytes!(
        "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    );
    let mut text = crate::TextEngine::new(font, "IBM Plex Sans").unwrap();
    let style = TextStyle::new(16, crate::Color::rgb(0, 0, 0));

    // 1. Ligature caret stops ("fi" and "fl" in IBM Plex Sans).
    let lig = "office flag";
    let stops = text.positions(lig, style, None);
    let f1 = stops.iter().find(|s| s.0 == 2).unwrap();
    let i1 = stops.iter().find(|s| s.0 == 3).unwrap();
    let c1 = stops.iter().find(|s| s.0 == 4).unwrap();
    assert!(
        f1.1 < i1.1 && i1.1 < c1.1,
        "expected interior fi stop: {stops:?}"
    );

    // 2. Mixed BiDi / RTL shaping and visual ordering.
    let bidi = "Hello שלום 123";
    let bstops = text.positions(bidi, style, Some(220));
    assert!(bstops.iter().any(|s| s.0 == 0) && bstops.iter().any(|s| s.0 == bidi.len()));
    let mut rtl_scene = crate::Scene::default();
    let rtl_box = Rect::new(0, 0, 220, 32);
    text.append_field(
        &mut rtl_scene,
        "שלום",
        style,
        rtl_box,
        rtl_box,
        Some((0, crate::Color::rgb(0, 0, 0))),
    )
    .unwrap();

    // 3. Wrapped caret affinity & visual Home/End + Shift selection across wrapped lines.
    let mut ui = Ui::default();
    let wrapped = "alpha bravo charlie delta echo foxtrot";
    let build_area = |value: &str, rows: u8| {
        Column::new("doc", Rect::new(0, 0, 150, 180))
            .text_area(TextArea::new("body", "Notes", value, rows))
    };
    ui.set_measured_view(build_area(wrapped, 3), &mut text);
    key(&mut ui, Key::Tab);
    // Find a soft-wrap boundary byte that has both upstream (y_a) and downstream (y_b > y_a) stops.
    let field_stops = &ui.layout.nodes[0].leaf.field().unwrap().stops;
    let wrap_stop = field_stops
        .iter()
        .find(|s| s.upstream)
        .copied()
        .expect("expected soft-wrap boundary stop");
    let next_line_stop = field_stops
        .iter()
        .find(|s| s.byte == wrap_stop.byte && !s.upstream && s.y > wrap_stop.y)
        .copied()
        .expect("expected matching downstream stop on next wrapped line");

    // Jump to start of line 0, press End -> upstream stop at end of line 0.
    ui.dispatch(Input::PointerDown { x: 10, y: 38 });
    ui.dispatch(Input::PointerUp { x: 10, y: 38 });
    key(&mut ui, Key::End);
    assert_eq!(ui.editor.caret, wrap_stop.byte);
    assert!(
        ui.editor.affinity,
        "End on wrapped line 0 must keep upstream affinity"
    );
    let area_up = ui.ime_cursor_area().unwrap();
    // ArrowRight crosses to line 1, then Home returns to downstream stop at same byte on line 1.
    key(&mut ui, Key::ArrowRight);
    key(&mut ui, Key::Home);
    assert_eq!(ui.editor.caret, next_line_stop.byte);
    assert!(
        !ui.editor.affinity,
        "Home on wrapped line 1 must use downstream affinity"
    );
    let area_down = ui.ime_cursor_area().unwrap();
    assert!(
        area_down.top() > area_up.top(),
        "distinct visual lines for same byte"
    );

    // Shift+ArrowDown extends selection across wrapped lines.
    ui.dispatch(Input::Shift(Key::ArrowDown));
    let sel = ui.selection();
    assert!(sel.end > sel.start);

    // 4. Long multiline TextArea: PageDown / PageUp / wheel scrolling + bounded paint & mask cache.
    let mut ui = Ui::default();
    let long_doc: String = (0..240)
        .map(|i| format!("Line {i:03} e\u{301} recording note"))
        .collect::<Vec<_>>()
        .join("\n");
    ui.set_measured_view(build_area(&long_doc, 4), &mut text);
    key(&mut ui, Key::Tab);
    assert!(
        ui.editor.scroll_y > 0,
        "caret at end of long doc must scroll viewport down"
    );
    let bottom_scroll = ui.editor.scroll_y;
    key(&mut ui, Key::PageUp);
    assert!(ui.editor.scroll_y < bottom_scroll);
    key(&mut ui, Key::PageDown);
    assert_eq!(ui.editor.scroll_y, bottom_scroll);
    // Mouse wheel scrolls TextArea up without needing a separate ScrollArea.
    ui.dispatch(Input::Wheel {
        x: 40,
        y: 60,
        delta: -48,
    });
    assert!(ui.editor.scroll_y < bottom_scroll);

    let mut scene = crate::Scene::default();
    text.append_ui(&mut scene, &ui).unwrap();
    // Only visible lines are emitted (never all 240 lines -> well under 400 paint commands).
    assert!(
        scene_paint(&scene).len() < 400,
        "unexpected paint command count: {}",
        scene_paint(&scene).len()
    );
    let (entries, bytes) = text.mask_usage();
    assert!(entries <= 512 && bytes <= 256 * 1024);

    // 5. Fallback font validation: second valid font face loads cleanly; corrupt data rejected.
    assert!(crate::TextEngine::with_fallbacks(font, "IBM Plex Sans", &[font]).is_ok());
    assert!(crate::TextEngine::with_fallbacks(font, "IBM Plex Sans", &[&[0, 1, 2]]).is_err());
}

#[test]
fn multilingual_bidi_arabic_hebrew_cjk_editing_and_clipboard_semantics() {
    let mut ui = Ui::default();
    let sample = "Hello مرحبا 123 שלום 日本語テスト 中文 한국어 e\u{301} א\u{05B8}";
    ui.set_view(
        Column::new("i18n", Rect::new(0, 0, 360, 220))
            .text_area(TextArea::new("doc", "Multilingual", sample, 3))
            .password_input(PasswordInput::new("secret", "Secret", "مرحباسري")),
    );
    key(&mut ui, Key::Tab);
    let doc_id = ui.focus.unwrap();
    assert_eq!(doc_id.role(), Role::TextArea);

    // Select last grapheme cluster (Hebrew letter + combining qamats mark) and copy/cut.
    ui.dispatch(Input::Shift(Key::ArrowLeft));
    key(&mut ui, Key::Copy);
    assert_eq!(ui.take_copy().as_deref(), Some("א\u{05B8}"));
    let cut_id = key(&mut ui, Key::Cut).unwrap();
    let after_cut = ui.take_text_change(cut_id).unwrap().value;
    assert_eq!(
        after_cut,
        "Hello مرحبا 123 שלום 日本語テスト 中文 한국어 e\u{301} "
    );

    // Paste mixed Arabic + CJK multiline text and verify grapheme-safe commit.
    ui.set_view(
        Column::new("i18n", Rect::new(0, 0, 360, 220))
            .text_area(TextArea::new("doc", "Multilingual", &after_cut, 3))
            .password_input(PasswordInput::new("secret", "Secret", "مرحباسري")),
    );
    let paste_id = ui.dispatch(Input::Paste("عربي\n漢字")).unwrap();
    let after_paste = ui.take_text_change(paste_id).unwrap().value;
    assert!(after_paste.ends_with("عربي\n漢字"));

    // IME preedit range with multibyte CJK composition and candidate geometry.
    ui.dispatch(Input::PreeditRange {
        text: "にほんご",
        cursor: Some((3, 9)),
    });
    let tree = ui.export_hierarchy();
    let doc_node = tree.roots.iter().find(|n| n.id == doc_id).unwrap();
    assert_eq!(
        doc_node.preedit.as_ref().map(|(t, c)| (t.as_str(), *c)),
        Some(("にほんご", Some((3, 9))))
    );
    assert!(ui.ime_cursor_area().is_some());
    assert_eq!(key(&mut ui, Key::Escape), None);
    assert!(
        ui.semantics()
            .find(|n| n.id == doc_id)
            .unwrap()
            .preedit
            .is_none()
    );

    // Password field redacts multilingual secrets across copy, semantics, hierarchy and IME.
    key(&mut ui, Key::Tab);
    key(&mut ui, Key::SelectAll);
    key(&mut ui, Key::Copy);
    assert!(ui.take_copy().is_none());
    assert!(ui.ime_cursor_area().is_none());
    let exported = ui.export_hierarchy().to_text();
    assert!(!exported.contains("مرحباسري"));

    // RTL Home/End selects logical start (0) and logical end (len) even on RTL-leading text.
    let rtl = "مرحبا Lutara 42";
    let mut rtl_ui = Ui::default();
    rtl_ui.set_view(
        Column::new("rtl", Rect::new(0, 0, 260, 120))
            .text_input(TextInput::new("ar", "Arabic", rtl)),
    );
    key(&mut rtl_ui, Key::Tab);
    key(&mut rtl_ui, Key::Home);
    assert_eq!(
        rtl_ui.semantics().next().unwrap().editable.unwrap().caret,
        Some(0)
    );
    key(&mut rtl_ui, Key::End);
    assert_eq!(
        rtl_ui.semantics().next().unwrap().editable.unwrap().caret,
        Some(rtl.len())
    );
}

#[cfg(feature = "text")]
#[test]
fn multilingual_shaping_missing_glyph_crlf_and_unfocused_selection_safety() {
    use crate::core::scene_paint;
    use unicode_segmentation::UnicodeSegmentation;
    let font = include_bytes!(
        "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    );
    let mut text = crate::TextEngine::new(font, "IBM Plex Sans").unwrap();
    let style = TextStyle::new(16, crate::Color::rgb(0, 0, 0));
    let area = Rect::new(0, 0, 260, 96);

    // Strict label rendering rejects missing non-Latin glyphs explicitly when no fallback font is loaded.
    let mut strict_scene = crate::Scene::default();
    assert!(
        text.append_text(&mut strict_scene, "مرحبا 日本語", style, area, area)
            .is_err()
    );

    // Editable document rendering degrades gracefully without failing or panicking,
    // including non-empty selection when caret is None.
    let mixed = "Hello مرحبا\nשלום 日本語";
    let mut doc_scene = crate::Scene::default();
    text.document(
        &mut doc_scene,
        mixed,
        style,
        area,
        area,
        None,
        None,
        0,
        0..mixed.len(),
        0..0,
        true,
        &[],
    )
    .unwrap();
    assert!(!scene_paint(&doc_scene).is_empty());

    // CRLF line endings produce exact grapheme-aligned byte offsets in positions().
    let crlf = "alpha\r\nbravo\r\ncharlie";
    let stops = text.positions(crlf, style, Some(200));
    assert!(stops.iter().any(|s| s.0 == 0));
    assert!(stops.iter().any(|s| s.0 == 7));
    assert!(stops.iter().any(|s| s.0 == 14));
    assert!(stops.iter().any(|s| s.0 == crlf.len()));
    assert!(stops.iter().all(|s| {
        s.0 == crlf.len() || crlf.grapheme_indices(true).any(|(byte, _)| byte == s.0)
    }));

    // Measured RTL-leading line keeps Home at byte 0 and End at byte len.
    let rtl = "שלום Lutara 42";
    let mut rtl_ui = Ui::default();
    rtl_ui.set_measured_view(
        Column::new("rtl", Rect::new(0, 0, 260, 120)).text_input(TextInput::new("heb", "RTL", rtl)),
        &mut text,
    );
    key(&mut rtl_ui, Key::Tab);
    key(&mut rtl_ui, Key::Home);
    assert_eq!(
        rtl_ui.semantics().next().unwrap().editable.unwrap().caret,
        Some(0)
    );
    key(&mut rtl_ui, Key::End);
    assert_eq!(
        rtl_ui.semantics().next().unwrap().editable.unwrap().caret,
        Some(rtl.len())
    );
}
