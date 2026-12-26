use super::*;
use std::time::Duration;

#[test]
fn input_bridge_maps_touch_stylus_gestures_and_mouse_buttons() {
    use winit::dpi::PhysicalPosition;
    use winit::event::{DeviceId, Force, MouseButton as WinitBtn, Touch, TouchPhase as WinitPhase};

    let dev = DeviceId::dummy();
    let finger = Touch {
        device_id: dev,
        phase: WinitPhase::Started,
        location: PhysicalPosition::new(150.0, 300.0),
        force: None,
        id: 42,
    };
    assert_eq!(
        input_bridge::map_touch_to_input(&finger, 1.5),
        Some(Input::touch(42, 100, 200, lutara_ui::TouchPhase::Start))
    );

    let bad = Touch {
        location: PhysicalPosition::new(f64::NAN, 10.0),
        ..finger
    };
    assert_eq!(input_bridge::map_touch_to_input(&bad, 1.0), None);

    let stylus = Touch {
        device_id: dev,
        phase: WinitPhase::Moved,
        location: PhysicalPosition::new(200.0, 100.0),
        force: Some(Force::Calibrated {
            force: 0.5,
            max_possible_force: 1.0,
            altitude_angle: Some(std::f64::consts::FRAC_PI_3),
        }),
        id: 9,
    };
    match input_bridge::map_touch_to_input(&stylus, 2.0) {
        Some(Input::Pen {
            x,
            y,
            pressure_q16,
            tilt_y,
            phase,
            ..
        }) => {
            assert_eq!((x, y), (100, 50));
            assert!((f32::from(pressure_q16) / 65535.0 - 0.5).abs() < 0.01);
            assert!((tilt_y - 300).abs() <= 2);
            assert_eq!(phase, lutara_ui::PenPhase::Move);
        }
        other => panic!("expected Input::Pen, got {other:?}"),
    }

    assert_eq!(
        input_bridge::map_mouse_button(WinitBtn::Middle),
        lutara_ui::MouseButton::Middle
    );
    assert_eq!(
        input_bridge::map_mouse_button(WinitBtn::Back),
        lutara_ui::MouseButton::Back
    );
    assert_eq!(
        input_bridge::map_mouse_button(WinitBtn::Forward),
        lutara_ui::MouseButton::Forward
    );
    assert_eq!(
        input_bridge::map_mouse_button(WinitBtn::Other(7)),
        lutara_ui::MouseButton::Other(7)
    );
    assert_eq!(
        input_bridge::map_pinch(10, 20, f64::NAN, WinitPhase::Moved),
        Input::pinch(10, 20, 0.0, lutara_ui::TouchPhase::Move)
    );
    assert_eq!(
        input_bridge::map_rotation(10, 20, 12.5, WinitPhase::Moved),
        Input::rotate(10, 20, 12.5, lutara_ui::TouchPhase::Move)
    );
    assert_eq!(
        input_bridge::map_pan(
            10,
            20,
            PhysicalPosition::new(30.0, -45.0),
            1.5,
            WinitPhase::Moved,
        ),
        Input::pan(10, 20, 20, -30, lutara_ui::TouchPhase::Move)
    );
}

#[test]
fn scale_factor_and_primary_shortcut_modifiers_are_guarded() {
    assert_eq!(sanitized_scale_factor(1.5), 1.5);
    assert_eq!(sanitized_scale_factor(0.0), 1.0);
    assert_eq!(sanitized_scale_factor(-2.0), 1.0);
    assert_eq!(sanitized_scale_factor(f64::NAN), 1.0);
    assert_eq!(sanitized_scale_factor(f64::INFINITY), 1.0);

    assert!(primary_shortcut(ModifiersState::CONTROL));
    assert!(primary_shortcut(
        ModifiersState::CONTROL | ModifiersState::SHIFT
    ));
    assert!(!primary_shortcut(ModifiersState::empty()));
    assert!(!primary_shortcut(
        ModifiersState::CONTROL | ModifiersState::ALT
    ));
    assert!(!primary_shortcut(
        ModifiersState::CONTROL | ModifiersState::SUPER
    ));
    assert!(!primary_shortcut(ModifiersState::SUPER));
}

#[test]
fn titlebar_double_click_respects_time_and_distance_thresholds() {
    let t0 = Instant::now();
    assert!(!is_titlebar_double_click(None, t0, (100, 12)));
    assert!(is_titlebar_double_click(
        Some((t0, (100, 12))),
        t0 + Duration::from_millis(250),
        (106, 18),
    ));
    assert!(!is_titlebar_double_click(
        Some((t0, (100, 12))),
        t0 + Duration::from_millis(450),
        (100, 12),
    ));
    assert!(!is_titlebar_double_click(
        Some((t0, (100, 12))),
        t0 + Duration::from_millis(120),
        (107, 12),
    ));
}

#[test]
fn primary_shortcut_maps_undo_redo_per_platform() {
    assert_eq!(
        map_primary_shortcut("z", false, false, false),
        Some(Key::Undo)
    );
    assert_eq!(
        map_primary_shortcut("Z", false, true, false),
        Some(Key::Redo)
    );
    assert_eq!(
        map_primary_shortcut("y", false, false, false),
        Some(Key::Redo)
    );
    assert_eq!(
        map_primary_shortcut("z", false, false, true),
        Some(Key::Undo)
    );
    assert_eq!(
        map_primary_shortcut("z", false, true, true),
        Some(Key::Redo)
    );
    assert_eq!(map_primary_shortcut("y", false, false, true), None);
    assert_eq!(map_primary_shortcut("a", false, false, false), None);
    assert_eq!(
        map_primary_shortcut("a", true, false, false),
        Some(Key::SelectAll)
    );
}

#[cfg(feature = "desktop-cpu")]
#[test]
fn cpu_window_dev6_struct_literal_and_with_decorations_api_compile() {
    let mut resize = |_b: Rect, _ui: &mut Ui| {};
    let win = super::multi_window::CpuWindow {
        id: 1,
        title: "Compat",
        size: [320, 200],
        ui: Ui::default(),
        open: false,
        resize: &mut resize,
        activate: Box::new(|_, _| None),
        pointer: None,
        paint: Box::new(|_| Ok(Scene::default())),
    };
    let _f1: fn(Vec<super::multi_window::CpuWindow<'_>>, bool) -> io::Result<()> =
        super::multi_window::run_cpu_windows;
    let _f2: fn(
        Vec<(super::multi_window::CpuWindow<'_>, WindowDecorations)>,
        bool,
    ) -> io::Result<()> = super::multi_window::run_cpu_windows_with_decorations;
    let _f3: fn(
        Vec<(
            super::multi_window::CpuWindow<'_>,
            super::multi_window::WindowPlacement,
        )>,
        bool,
    ) -> io::Result<()> = super::multi_window::run_cpu_windows_with_placement;
    let p = super::multi_window::WindowPlacement {
        decorations: WindowDecorations::Native,
        position: Some([64, 48]),
    };
    assert_eq!(p.position, Some([64, 48]));
    assert_eq!(win.id, 1);
    assert!(!win.open);
}

#[test]
fn shortcut_chord_mapping_covers_platform_modifiers_fn_keys_and_no_double_paste() {
    use lutara_ui::{ShortcutChord, ShortcutKey};
    use winit::keyboard::{Key as NativeKey, ModifiersState, NamedKey};

    let ctrl = ModifiersState::CONTROL;
    let ctrl_shift = ModifiersState::CONTROL | ModifiersState::SHIFT;
    let cmd = ModifiersState::SUPER;

    assert_eq!(
        super::input_bridge::map_shortcut_chord(&NativeKey::Character("o".into()), ctrl, false),
        ShortcutChord::primary('o')
    );
    assert_eq!(
        super::input_bridge::map_shortcut_chord(
            &NativeKey::Character("O".into()),
            ctrl_shift,
            false
        ),
        ShortcutChord::primary_shift('o')
    );
    assert_eq!(
        super::input_bridge::map_shortcut_chord(&NativeKey::Character(",".into()), cmd, true),
        ShortcutChord::primary(',')
    );
    // Ctrl on macOS must not map as Primary
    assert_eq!(
        super::input_bridge::map_shortcut_chord(&NativeKey::Character("o".into()), ctrl, true),
        None
    );
    assert_eq!(
        super::input_bridge::map_shortcut_chord(
            &NativeKey::Named(NamedKey::F1),
            ModifiersState::empty(),
            false
        ),
        ShortcutChord::fn_key(1)
    );
    assert_eq!(
        super::input_bridge::map_shortcut_chord(
            &NativeKey::Named(NamedKey::Escape),
            ModifiersState::empty(),
            false
        ),
        Some(ShortcutChord::key(ShortcutKey::Escape))
    );
    // Paste while editing is handled by Input::Paste (map_primary_shortcut returns None)
    assert_eq!(map_primary_shortcut("v", true, false, false), None);
    // Paste outside editing flows cleanly through Input::Chord once
    assert_eq!(
        super::input_bridge::map_shortcut_chord(&NativeKey::Character("v".into()), ctrl, false),
        ShortcutChord::primary('v')
    );
}
