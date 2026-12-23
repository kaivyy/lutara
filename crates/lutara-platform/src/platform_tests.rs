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
