use super::{
    Button, Column, Input, Key, KeyState, MenuItem, Overlay, ShortcutBinding, ShortcutChord,
    ShortcutKey, ShortcutMap, ShortcutScope, TextInput, Ui,
};
use crate::{Rect, TextStyle};

fn standard_app_shortcuts() -> ShortcutMap {
    ShortcutMap::new()
        .bind(ShortcutBinding::new(
            "open",
            "Open ROM",
            ShortcutChord::primary('o').unwrap(),
        ))
        .bind(ShortcutBinding::new(
            "import",
            "Import Definitions",
            ShortcutChord::primary_shift('o').unwrap(),
        ))
        .bind(ShortcutBinding::new(
            "save",
            "Save",
            ShortcutChord::primary('s').unwrap(),
        ))
        .bind(ShortcutBinding::new(
            "save_as",
            "Save As",
            ShortcutChord::primary_shift('s').unwrap(),
        ))
        .bind(ShortcutBinding::new(
            "search",
            "Search Maps",
            ShortcutChord::primary('f').unwrap(),
        ))
        .bind(
            ShortcutBinding::new(
                "palette",
                "Command Palette",
                ShortcutChord::primary('k').unwrap(),
            )
            .allow_while_editing(true)
            .allow_in_modal(true),
        )
        .bind(ShortcutBinding::new(
            "settings",
            "Preferences",
            ShortcutChord::primary(',').unwrap(),
        ))
        .bind(
            ShortcutBinding::new("help", "How To Use", ShortcutChord::fn_key(1).unwrap())
                .allow_in_modal(true),
        )
        .bind(
            ShortcutBinding::new("undo", "Undo", ShortcutChord::primary('z').unwrap())
                .allow_repeat(true),
        )
        .bind(
            ShortcutBinding::new("redo", "Redo", ShortcutChord::primary_shift('z').unwrap())
                .alt(ShortcutChord::primary('y').unwrap())
                .allow_repeat(true),
        )
        .bind(
            ShortcutBinding::new("escape", "Close / Cancel", ShortcutChord::escape())
                .scope(ShortcutScope::Modal)
                .allow_while_editing(true),
        )
        .bind(ShortcutBinding::new(
            "copy",
            "Copy",
            ShortcutChord::primary('c').unwrap(),
        ))
        .bind(ShortcutBinding::new(
            "paste",
            "Paste",
            ShortcutChord::primary('v').unwrap(),
        ))
}

#[test]
fn chord_labels_format_cross_platform_for_discovery() {
    let map = standard_app_shortcuts();
    assert_eq!(map.label_for("open", false).as_deref(), Some("Ctrl+O"));
    assert_eq!(map.label_for("open", true).as_deref(), Some("Cmd+O"));
    assert_eq!(
        map.label_for("import", false).as_deref(),
        Some("Ctrl+Shift+O")
    );
    assert_eq!(
        map.label_for("save_as", true).as_deref(),
        Some("Cmd+Shift+S")
    );
    assert_eq!(map.label_for("settings", false).as_deref(), Some("Ctrl+,"));
    assert_eq!(map.label_for("help", false).as_deref(), Some("F1"));
    assert_eq!(map.label_for("escape", true).as_deref(), Some("Esc"));
    assert!(ShortcutKey::char(' ').is_none());
}

#[test]
fn all_kivituner_commands_dispatch_exact_once_and_respect_repeat_and_disabled() {
    let mut ui = Ui::default();
    let mut map = standard_app_shortcuts();
    map.set_enabled("save", false);
    ui.set_shortcuts(map);
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 400, 200)).button(Button::new(
            "ok",
            "OK",
            TextStyle::new(14, crate::Color::rgb(255, 255, 255)),
        )),
    );

    for (chord, expected) in [
        (ShortcutChord::primary('o').unwrap(), "open"),
        (ShortcutChord::primary_shift('o').unwrap(), "import"),
        (ShortcutChord::primary_shift('s').unwrap(), "save_as"),
        (ShortcutChord::primary('f').unwrap(), "search"),
        (ShortcutChord::primary('k').unwrap(), "palette"),
        (ShortcutChord::primary(',').unwrap(), "settings"),
        (ShortcutChord::fn_key(1).unwrap(), "help"),
        (ShortcutChord::primary('z').unwrap(), "undo"),
        (ShortcutChord::primary_shift('z').unwrap(), "redo"),
        (ShortcutChord::primary('y').unwrap(), "redo"),
        (ShortcutChord::primary('c').unwrap(), "copy"),
        (ShortcutChord::primary('v').unwrap(), "paste"),
    ] {
        let act = ui.dispatch(Input::chord(chord, KeyState::Down));
        assert!(act.is_some(), "expected target for {expected}");
        assert_eq!(ui.take_command_shortcut(), Some(expected));
        // Exact-once drain
        assert_eq!(ui.take_command_shortcut(), None);
        // KeyState::Up never fires
        let _ = ui.dispatch(Input::chord(chord, KeyState::Up));
        assert_eq!(ui.take_command_shortcut(), None);
    }

    // Disabled command never fires
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('s').unwrap(),
        KeyState::Down,
    ));
    assert_eq!(ui.take_command_shortcut(), None);

    // Repeat blocked unless allow_repeat is true
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('o').unwrap(),
        KeyState::Repeat,
    ));
    assert_eq!(ui.take_command_shortcut(), None);
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('z').unwrap(),
        KeyState::Repeat,
    ));
    assert_eq!(ui.take_command_shortcut(), Some("undo"));
}

#[test]
fn editor_focus_ime_preedit_and_modal_priority_protect_conflicts() {
    let mut ui = Ui::default();
    ui.set_shortcuts(
        standard_app_shortcuts().bind(
            ShortcutBinding::new(
                "win_save",
                "Window Save",
                ShortcutChord::primary('s').unwrap(),
            )
            .scope(ShortcutScope::Window),
        ),
    );
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 400, 200))
            .text_input(TextInput::new("field", "Name", "abc"))
            .button(Button::new(
                "btn",
                "Run",
                TextStyle::new(14, crate::Color::rgb(255, 255, 255)),
            )),
    );

    // Window scope outranks Application scope
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('s').unwrap(),
        KeyState::Down,
    ));
    assert_eq!(ui.take_command_shortcut(), Some("win_save"));

    // Focus TextInput: editor-sensitive chords blocked, palette allowed
    let _ = ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('f').unwrap(),
        KeyState::Down,
    ));
    assert_eq!(ui.take_command_shortcut(), None);
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('k').unwrap(),
        KeyState::Down,
    ));
    assert_eq!(ui.take_command_shortcut(), Some("palette"));

    // Active IME preedit blocks ALL chords (even allow_while_editing)
    let _ = ui.dispatch(Input::Preedit("nihon"));
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('k').unwrap(),
        KeyState::Down,
    ));
    assert_eq!(ui.take_command_shortcut(), None);
    let _ = ui.dispatch(Input::Preedit(""));

    // Open blocking dialog: app/window shortcuts blocked unless allow_in_modal
    ui.set_view(Column::new("root", Rect::new(0, 0, 400, 200)).overlay(
        Overlay::dialog("dlg", "Confirm", "Apply change?").option(MenuItem::new(1, "OK")),
    ));
    let _ = ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    let _ = ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    let _ = ui.dispatch(Input::Key(Key::Enter, KeyState::Up));
    assert!(!ui.open.is_empty(), "dialog must be open");
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('o').unwrap(),
        KeyState::Down,
    ));
    assert_eq!(ui.take_command_shortcut(), None);
    let _ = ui.dispatch(Input::chord(ShortcutChord::escape(), KeyState::Down));
    assert_eq!(ui.take_command_shortcut(), Some("escape"));
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('k').unwrap(),
        KeyState::Down,
    ));
    assert_eq!(ui.take_command_shortcut(), Some("palette"));
}

#[test]
fn shortcut_maps_stay_isolated_across_windows() {
    let mut ui_a = Ui::default();
    let mut ui_b = Ui::default();
    ui_a.set_shortcuts(ShortcutMap::new().bind(ShortcutBinding::new(
        "a_open",
        "Open A",
        ShortcutChord::primary('o').unwrap(),
    )));
    ui_b.set_shortcuts(ShortcutMap::new().bind(ShortcutBinding::new(
        "b_open",
        "Open B",
        ShortcutChord::primary('o').unwrap(),
    )));
    ui_a.set_view(
        Column::new("a_root", Rect::new(0, 0, 200, 100)).button(Button::new(
            "a",
            "A",
            TextStyle::new(14, crate::Color::rgb(255, 255, 255)),
        )),
    );
    ui_b.set_view(
        Column::new("b_root", Rect::new(0, 0, 200, 100)).button(Button::new(
            "b",
            "B",
            TextStyle::new(14, crate::Color::rgb(255, 255, 255)),
        )),
    );
    let _ = ui_a.dispatch(Input::chord(
        ShortcutChord::primary('o').unwrap(),
        KeyState::Down,
    ));
    assert_eq!(ui_a.take_command_shortcut(), Some("a_open"));
    assert_eq!(ui_b.take_command_shortcut(), None);
}

#[test]
fn key_undo_redo_routes_exact_once_to_bound_command_or_falls_back_to_shortcut() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 200, 100)).button(Button::new(
            "btn",
            "Btn",
            TextStyle::new(14, crate::Color::rgb(255, 255, 255)),
        )),
    );

    // Unbound: preserves dev.7 Key::Undo / Key::Redo shortcut fallback.
    let _ = ui.dispatch(Input::Key(Key::Undo, KeyState::Down));
    assert_eq!(ui.take_command_shortcut(), None);
    assert_eq!(ui.take_shortcut(), Some(Key::Undo));

    // Bound: routes exact-once to ShortcutMap command without double-firing take_shortcut().
    ui.set_shortcuts(
        ShortcutMap::new()
            .bind(ShortcutBinding::new(
                "doc_undo",
                "Undo",
                ShortcutChord::primary('z').unwrap(),
            ))
            .bind(ShortcutBinding::new(
                "doc_redo",
                "Redo",
                ShortcutChord::primary_shift('z').unwrap(),
            ))
            .bind(ShortcutBinding::new(
                "close_esc",
                "Escape",
                ShortcutChord::escape(),
            )),
    );
    let _ = ui.dispatch(Input::Key(Key::Undo, KeyState::Down));
    assert_eq!(ui.take_command_shortcut(), Some("doc_undo"));
    assert_eq!(ui.take_shortcut(), None);

    let _ = ui.dispatch(Input::Key(Key::Redo, KeyState::Down));
    assert_eq!(ui.take_command_shortcut(), Some("doc_redo"));
    assert_eq!(ui.take_shortcut(), None);

    assert!(ui.has_escape_shortcut());
    ui.set_shortcuts(ShortcutMap::new());
    assert!(!ui.has_escape_shortcut());
}

#[test]
fn paste_and_inline_grid_hex_focus_do_not_duplicate_or_steal_shortcuts() {
    use std::sync::Arc;
    struct EditableGrid;
    impl crate::DataGridSource for EditableGrid {
        fn row_count(&self) -> usize {
            2
        }
        fn col_count(&self) -> usize {
            1
        }
        fn column(&self, _col: usize) -> crate::GridColumn {
            crate::GridColumn::new("Val", 100).editable()
        }
        fn cell(&self, _row: usize, _col: usize, out: &mut crate::CellContent<'_>) {
            out.set_text("12.0");
        }
    }

    let mut ui = Ui::default();
    ui.set_shortcuts(standard_app_shortcuts());
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 320, 260))
            .text_input(TextInput::new("ti", "Input", "abc"))
            .data_grid(crate::DataGrid::new("g", "Grid", Arc::new(EditableGrid)).height(100)),
    );

    // Focus TextInput and paste: arrives through Input::Paste without triggering ShortcutMap paste.
    let _ = ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    let _ = ui.dispatch(Input::Paste("XYZ"));
    assert_eq!(ui.take_command_shortcut(), None);
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('v').unwrap(),
        KeyState::Down,
    ));
    assert_eq!(
        ui.take_command_shortcut(),
        None,
        "focused editor must prevent global Ctrl+V double execution"
    );

    // Focus cancel (simulated window focus loss) preserves command map and emits nothing spurious.
    let _ = ui.dispatch(Input::Cancel);
    assert_eq!(ui.take_command_shortcut(), None);
    assert_eq!(ui.take_shortcut(), None);

    // After leaving text focus, global shortcut dispatches cleanly exact-once.
    let _ = ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    let _ = ui.dispatch(Input::chord(
        ShortcutChord::primary('o').unwrap(),
        KeyState::Down,
    ));
    assert_eq!(ui.take_command_shortcut(), Some("open"));
    assert_eq!(ui.take_command_shortcut(), None);
}
