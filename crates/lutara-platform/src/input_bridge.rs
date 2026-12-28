//! Pure translation helpers mapping `winit` desktop events into platform-neutral Lutara inputs.
use std::time::{Duration, Instant};

use winit::dpi::PhysicalPosition;
use winit::event::{Force, MouseButton as WinitMouseButton, Touch, TouchPhase as WinitTouchPhase};
use winit::keyboard::{Key as NativeKey, ModifiersState, NamedKey};
use winit::window::{CursorIcon as WinitCursor, ResizeDirection, Window};

use lutara_core::{CursorIcon, ResizeEdge, WindowState};
use lutara_ui::{
    Input, Key, MouseButton, PenPhase, ShortcutChord, ShortcutKey, ShortcutModifiers, TouchPhase,
};

pub(super) fn map_cursor(icon: CursorIcon) -> WinitCursor {
    match icon {
        CursorIcon::Default => WinitCursor::Default,
        CursorIcon::Pointer => WinitCursor::Pointer,
        CursorIcon::Text => WinitCursor::Text,
        CursorIcon::Grab => WinitCursor::Grab,
        CursorIcon::Grabbing => WinitCursor::Grabbing,
        CursorIcon::EwResize => WinitCursor::EwResize,
        CursorIcon::NsResize => WinitCursor::NsResize,
        CursorIcon::NeswResize => WinitCursor::NeswResize,
        CursorIcon::NwseResize => WinitCursor::NwseResize,
        CursorIcon::Move => WinitCursor::Move,
        CursorIcon::Crosshair => WinitCursor::Crosshair,
        CursorIcon::NotAllowed => WinitCursor::NotAllowed,
        CursorIcon::Wait => WinitCursor::Wait,
        CursorIcon::Progress => WinitCursor::Progress,
    }
}

pub(super) fn map_resize_edge(edge: ResizeEdge) -> ResizeDirection {
    match edge {
        ResizeEdge::North => ResizeDirection::North,
        ResizeEdge::South => ResizeDirection::South,
        ResizeEdge::East => ResizeDirection::East,
        ResizeEdge::West => ResizeDirection::West,
        ResizeEdge::NorthWest => ResizeDirection::NorthWest,
        ResizeEdge::NorthEast => ResizeDirection::NorthEast,
        ResizeEdge::SouthWest => ResizeDirection::SouthWest,
        ResizeEdge::SouthEast => ResizeDirection::SouthEast,
    }
}

pub(super) fn drawable_size(width: u32, height: u32) -> bool {
    width > 0 && height > 0
}

pub(super) fn query_window_state(window: &Window, focused: bool) -> WindowState {
    WindowState {
        focused,
        maximized: window.is_maximized(),
        fullscreen: window.fullscreen().is_some(),
    }
}

pub(super) fn sanitized_scale_factor(scale: f64) -> f64 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

pub(super) fn primary_shortcut(modifiers: ModifiersState) -> bool {
    #[cfg(target_os = "macos")]
    {
        modifiers.super_key() && !modifiers.control_key() && !modifiers.alt_key()
    }
    #[cfg(not(target_os = "macos"))]
    {
        modifiers.control_key() && !modifiers.super_key() && !modifiers.alt_key()
    }
}

pub(super) fn map_primary_shortcut(
    ch: &str,
    editing: bool,
    shift: bool,
    is_macos: bool,
) -> Option<Key> {
    if ch.len() != 1 {
        return None;
    }
    match ch.as_bytes()[0].to_ascii_lowercase() {
        b'a' if editing => Some(Key::SelectAll),
        b'c' if editing => Some(Key::Copy),
        b'x' if editing => Some(Key::Cut),
        b'z' if shift => Some(Key::Redo),
        b'z' => Some(Key::Undo),
        b'y' if !is_macos => Some(Key::Redo),
        _ => None,
    }
}

pub(super) fn map_shortcut_chord(
    logical_key: &NativeKey,
    modifiers: ModifiersState,
    is_macos: bool,
) -> Option<ShortcutChord> {
    let primary = if is_macos {
        modifiers.super_key() && !modifiers.control_key() && !modifiers.alt_key()
    } else {
        modifiers.control_key() && !modifiers.super_key() && !modifiers.alt_key()
    };
    let mut flags = if primary {
        ShortcutModifiers::PRIMARY
    } else {
        ShortcutModifiers::NONE
    };
    if modifiers.shift_key() {
        flags = flags.with_shift();
    }
    if modifiers.alt_key() {
        flags = flags.with_alt();
    }
    match logical_key {
        NativeKey::Character(c) if primary => {
            let mut chars = c.chars();
            let ch = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            Some(ShortcutChord::new(flags, ShortcutKey::char(ch)?))
        }
        NativeKey::Named(NamedKey::F1) => Some(ShortcutChord::new(flags, ShortcutKey::F(1))),
        NativeKey::Named(NamedKey::F2) => Some(ShortcutChord::new(flags, ShortcutKey::F(2))),
        NativeKey::Named(NamedKey::F3) => Some(ShortcutChord::new(flags, ShortcutKey::F(3))),
        NativeKey::Named(NamedKey::F4) => Some(ShortcutChord::new(flags, ShortcutKey::F(4))),
        NativeKey::Named(NamedKey::F5) => Some(ShortcutChord::new(flags, ShortcutKey::F(5))),
        NativeKey::Named(NamedKey::F6) => Some(ShortcutChord::new(flags, ShortcutKey::F(6))),
        NativeKey::Named(NamedKey::F7) => Some(ShortcutChord::new(flags, ShortcutKey::F(7))),
        NativeKey::Named(NamedKey::F8) => Some(ShortcutChord::new(flags, ShortcutKey::F(8))),
        NativeKey::Named(NamedKey::F9) => Some(ShortcutChord::new(flags, ShortcutKey::F(9))),
        NativeKey::Named(NamedKey::F10) => Some(ShortcutChord::new(flags, ShortcutKey::F(10))),
        NativeKey::Named(NamedKey::F11) => Some(ShortcutChord::new(flags, ShortcutKey::F(11))),
        NativeKey::Named(NamedKey::F12) => Some(ShortcutChord::new(flags, ShortcutKey::F(12))),
        NativeKey::Named(NamedKey::Escape) => Some(ShortcutChord::escape()),
        _ => None,
    }
}

pub(super) fn is_function_key(key: &NamedKey) -> bool {
    matches!(
        key,
        NamedKey::F1
            | NamedKey::F2
            | NamedKey::F3
            | NamedKey::F4
            | NamedKey::F5
            | NamedKey::F6
            | NamedKey::F7
            | NamedKey::F8
            | NamedKey::F9
            | NamedKey::F10
            | NamedKey::F11
            | NamedKey::F12
    )
}

pub(super) fn fallback_chord_input(
    logical_key: &NativeKey,
    modifiers: ModifiersState,
    state: lutara_ui::KeyState,
) -> Option<Input<'static>> {
    map_shortcut_chord(logical_key, modifiers, cfg!(target_os = "macos"))
        .map(|ch| Input::chord(ch, state))
}

pub(super) fn is_titlebar_double_click(
    prev: Option<(Instant, (i32, i32))>,
    now: Instant,
    pos: (i32, i32),
) -> bool {
    prev.is_some_and(|(t, (px, py))| {
        now.saturating_duration_since(t) <= Duration::from_millis(400)
            && (pos.0 - px).abs() <= 6
            && (pos.1 - py).abs() <= 6
    })
}

pub(super) fn map_touch_phase(phase: WinitTouchPhase) -> TouchPhase {
    match phase {
        WinitTouchPhase::Started => TouchPhase::Start,
        WinitTouchPhase::Moved => TouchPhase::Move,
        WinitTouchPhase::Ended => TouchPhase::End,
        WinitTouchPhase::Cancelled => TouchPhase::Cancel,
    }
}

pub(super) fn map_pen_phase(phase: WinitTouchPhase) -> PenPhase {
    match phase {
        WinitTouchPhase::Started => PenPhase::Down,
        WinitTouchPhase::Moved => PenPhase::Move,
        WinitTouchPhase::Ended => PenPhase::Up,
        WinitTouchPhase::Cancelled => PenPhase::Cancel,
    }
}

pub(super) fn map_mouse_button(button: WinitMouseButton) -> MouseButton {
    match button {
        WinitMouseButton::Left => MouseButton::Left,
        WinitMouseButton::Right => MouseButton::Right,
        WinitMouseButton::Middle => MouseButton::Middle,
        WinitMouseButton::Back => MouseButton::Back,
        WinitMouseButton::Forward => MouseButton::Forward,
        WinitMouseButton::Other(code) => MouseButton::Other(code),
    }
}

pub(super) fn map_touch_to_input(touch: &Touch, scale: f64) -> Option<Input<'static>> {
    if !touch.location.x.is_finite() || !touch.location.y.is_finite() {
        return None;
    }
    let scale = sanitized_scale_factor(scale);
    let logical = touch.location.to_logical::<f64>(scale);
    let x = logical.x.round() as i32;
    let y = logical.y.round() as i32;
    if let Some(Force::Calibrated {
        force,
        max_possible_force,
        altitude_angle,
    }) = touch.force
    {
        let pressure = if force.is_finite() && max_possible_force.is_finite() {
            (force / max_possible_force.max(1e-6)).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let tilt_y = altitude_angle.filter(|a| a.is_finite()).map_or(0.0, |rad| {
            (std::f64::consts::FRAC_PI_2 - rad)
                .to_degrees()
                .clamp(-90.0, 90.0) as f32
        });
        return Some(Input::pen(
            x,
            y,
            pressure,
            0.0,
            tilt_y,
            map_pen_phase(touch.phase),
        ));
    }
    Some(Input::touch(touch.id, x, y, map_touch_phase(touch.phase)))
}

pub(super) fn map_pinch(x: i32, y: i32, delta: f64, phase: WinitTouchPhase) -> Input<'static> {
    let clean = if delta.is_finite() { delta as f32 } else { 0.0 };
    Input::pinch(x, y, clean, map_touch_phase(phase))
}

pub(super) fn map_rotation(x: i32, y: i32, delta: f32, phase: WinitTouchPhase) -> Input<'static> {
    Input::rotate(x, y, delta, map_touch_phase(phase))
}

pub(super) fn map_pan(
    x: i32,
    y: i32,
    delta: PhysicalPosition<f32>,
    scale: f64,
    phase: WinitTouchPhase,
) -> Input<'static> {
    let scale = sanitized_scale_factor(scale) as f32;
    let dx = if delta.x.is_finite() {
        (delta.x / scale).round() as i32
    } else {
        0
    };
    let dy = if delta.y.is_finite() {
        (delta.y / scale).round() as i32
    } else {
        0
    };
    Input::pan(x, y, dx, dy, map_touch_phase(phase))
}
