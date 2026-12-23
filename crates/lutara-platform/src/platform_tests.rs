use super::*;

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
    assert_eq!(win.id, 1);
    assert!(!win.open);
}
