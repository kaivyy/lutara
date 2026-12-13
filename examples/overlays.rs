//! Renderer-free example of rich Dialog content, nested Select stacking, and Action::Dismiss.
use lutara::{Action, Checkbox, Column, MenuItem, Overlay, Rect, Role, TextInput, Ui};

fn settings_view(name: &str, dark: bool, preset: u64) -> Column {
    let name = name.to_string();
    Column::new("settings", Rect::new(0, 0, 400, 300))
        .spacing(12, 10)
        .overlay(
            Overlay::dialog("prefs", "Preferences", "Profile settings")
                .content(move || {
                    Column::nested("body")
                        .spacing(6, 8)
                        .text_input(TextInput::new("name", "Profile", name.clone()))
                        .checkbox(Checkbox::new("dark", "Dark surfaces", dark))
                        .overlay(
                            Overlay::select("preset", "Preset", Some(preset))
                                .option(MenuItem::new(1, "Balanced"))
                                .option(MenuItem::new(2, "Quiet"))
                                .option(MenuItem::new(3, "Performance")),
                        )
                })
                .option(MenuItem::new(10, "Cancel"))
                .option(MenuItem::new(11, "Save")),
        )
}

fn main() {
    let name = "Studio";
    let dark = true;
    let mut preset = 1u64;
    let mut ui = Ui::default();
    ui.set_view(settings_view(name, dark, preset));

    // Open the Dialog, then open the nested Select inside it.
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

    // Choose "Performance" inside the nested Select.
    let perf = ui
        .semantics()
        .find(|n| n.role == Role::MenuItem && n.option == Some(3))
        .unwrap()
        .target;
    let owner = ui.perform(perf, Action::Activate).unwrap();
    preset = ui.menu_change(owner).unwrap().key;
    ui.set_view(settings_view(name, dark, preset));

    // Dismiss the Dialog through ordinary semantic dispatch.
    let cancel = ui
        .semantics()
        .find(|n| n.role == Role::MenuItem && n.option == Some(10))
        .unwrap()
        .target;
    ui.perform(cancel, Action::Dismiss);
    assert!(ui.export_hierarchy().overlays.is_empty());
    println!("Selected preset key: {preset}");
}
