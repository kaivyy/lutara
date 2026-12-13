use super::showcase::Studio;
use lutara::*;
use std::{io, time::Duration};

fn activate(app: &mut Studio, ui: &mut Ui, key: &str) {
    let target = ui
        .semantics()
        .find(|n| n.id.key() == key && n.actions.contains(&Action::Activate))
        .unwrap_or_else(|| panic!("missing action {key}\n{}", ui.export_hierarchy()))
        .target;
    if let Some(id) = ui.perform(target, Action::Activate) {
        app.activate(id, ui)
    }
}

pub fn capture_shell(
    mut paint: impl FnMut(&str, Rect, &Scene, bool) -> io::Result<()>,
) -> io::Result<()> {
    let mut app = Studio::new(Rect::new(0, 0, 928, 704))?;
    let mut ui = Ui::default();
    app.commit(&mut ui);
    let mut frame = |name: &str, app: &mut Studio, ui: &mut Ui| {
        ui.advance_motion(Duration::from_millis(120));
        assert!(ui.take_redraw());
        paint(name, app.bounds, &app.scene(ui)?, true)
    };
    frame("shell-light", &mut app, &mut ui)?;
    assert!(ui.next_frame().is_none());
    activate(&mut app, &mut ui, "info");
    activate(&mut app, &mut ui, "record");
    let id = ui
        .dispatch(Input::Key(Key::PageDown, KeyState::Down))
        .unwrap();
    app.activate(id, &mut ui);
    assert!(
        ui.semantics()
            .any(|n| n.scroll.is_some_and(|s| s.offset > 0))
    );
    activate(&mut app, &mut ui, "info");
    activate(&mut app, &mut ui, "view");
    frame("shell-menu", &mut app, &mut ui)?;
    ui.dispatch(Input::Key(Key::ArrowDown, KeyState::Down));
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    let id = ui.dispatch(Input::Key(Key::Enter, KeyState::Up)).unwrap();
    app.activate(id, &mut ui);
    let field = ui
        .semantics()
        .find(|n| n.role == Role::TextInput)
        .unwrap()
        .target;
    ui.perform(field, Action::SelectAll);
    let id = ui.dispatch(Input::Text("Lake study")).unwrap();
    app.activate(id, &mut ui);
    let slider = ui
        .semantics()
        .find(|n| n.role == Role::Slider)
        .unwrap()
        .target;
    let id = ui.perform(slider, Action::Increment).unwrap();
    app.activate(id, &mut ui);
    frame("shell-form", &mut app, &mut ui)?;
    activate(&mut app, &mut ui, "appearance");
    activate(&mut app, &mut ui, "dark");
    activate(&mut app, &mut ui, "details");
    activate(&mut app, &mut ui, "preferences");
    activate(&mut app, &mut ui, "preset");
    assert_eq!(ui.export_hierarchy().overlays.len(), 2);
    frame("shell-dialog", &mut app, &mut ui)?;
    ui.dispatch(Input::Key(Key::ArrowDown, KeyState::Down));
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    let id = ui.dispatch(Input::Key(Key::Enter, KeyState::Up)).unwrap();
    app.activate(id, &mut ui);
    ui.dispatch(Input::Key(Key::Escape, KeyState::Down));
    activate(&mut app, &mut ui, "reset");
    frame("shell-toast", &mut app, &mut ui)?;
    activate(&mut app, &mut ui, "dismiss");
    activate(&mut app, &mut ui, "home");
    activate(&mut app, &mut ui, "motion");
    frame("shell-effects", &mut app, &mut ui)?;
    assert!(ui.advance_motion(Duration::from_millis(80)));
    assert!(ui.take_redraw());
    let moving = app.scene(&ui)?;
    paint("shell-spin", app.bounds, &moving, true)?;
    paint("shell-repeat", app.bounds, &moving, false)?;
    activate(&mut app, &mut ui, "play");
    ui.advance_motion(Duration::from_millis(120));
    assert!(ui.next_frame().is_none());
    activate(&mut app, &mut ui, "play");
    activate(&mut app, &mut ui, "theme");
    activate(&mut app, &mut ui, "reduced");
    assert!(ui.next_frame().is_none());
    paint("shell-reduced", app.bounds, &app.scene(&ui)?, true)?;
    app.bounds = Rect::new(0, 0, 428, 760);
    app.commit(&mut ui);
    activate(&mut app, &mut ui, "library");
    assert!(
        ui.semantics()
            .any(|n| n.role == Role::Tab && n.selected == Some(true))
    );
    paint("shell-narrow", app.bounds, &app.scene(&ui)?, true)?;
    Ok(())
}
