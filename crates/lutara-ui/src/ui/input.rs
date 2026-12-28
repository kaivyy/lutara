use super::{ElementId, Role, Ui};
use crate::core::Interaction;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Tab,
    BackTab,
    Enter,
    Space,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Home,
    End,
    Backspace,
    Delete,
    SelectAll,
    Copy,
    Cut,
    Undo,
    Redo,
    Escape,
    PageUp,
    PageDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyState {
    Down,
    Repeat,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PenPhase {
    Down,
    Move,
    Up,
    Cancel,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Input<'a> {
    /// Committed single-line text, consumed during dispatch.
    Text(&'a str),
    Paste(&'a str),
    Preedit(&'a str),
    PreeditRange {
        text: &'a str,
        cursor: Option<(usize, usize)>,
    },
    Shift(Key),
    Focus(super::Target),
    Context {
        x: i32,
        y: i32,
    },
    Wheel {
        x: i32,
        y: i32,
        delta: i32,
    },
    WheelX {
        x: i32,
        y: i32,
        delta: i32,
    },
    PointerMove {
        x: i32,
        y: i32,
    },
    /// Pointer left the window. End slider drags without a final sample.
    PointerLeave,
    PointerDown {
        x: i32,
        y: i32,
    },
    PointerUp {
        x: i32,
        y: i32,
    },
    Key(Key, KeyState),
    /// Semantic shortcut chord resolved against [`Ui::shortcuts`] with focus, IME, and modal priority.
    Chord {
        chord: super::ShortcutChord,
        state: KeyState,
    },
    /// Logical or physical pen/stylus input with normalized pressure (`0..=65535`) and tilt (`-900..=900` tenths of a degree).
    Pen {
        x: i32,
        y: i32,
        pressure_q16: u16,
        tilt_x: i16,
        tilt_y: i16,
        phase: PenPhase,
    },
    /// Touchscreen finger contact in logical window coordinates.
    Touch {
        id: u64,
        x: i32,
        y: i32,
        phase: super::TouchPhase,
    },
    /// Trackpad or multi-touch pinch gesture (`delta_milli` = scale delta x 1000).
    Pinch {
        x: i32,
        y: i32,
        delta_milli: i32,
        phase: super::TouchPhase,
    },
    /// Trackpad or multi-touch rotation gesture (`degrees_tenths` = degrees x 10).
    Rotate {
        x: i32,
        y: i32,
        degrees_tenths: i32,
        phase: super::TouchPhase,
    },
    /// Trackpad or multi-touch two-finger pan gesture in logical pixels.
    Pan {
        x: i32,
        y: i32,
        dx: i32,
        dy: i32,
        phase: super::TouchPhase,
    },
    /// Smart magnify / double-tap gesture in logical pixels.
    DoubleTap {
        x: i32,
        y: i32,
    },
    /// Explicit mouse button press or release (including Middle, Back, Forward, and extra buttons).
    MouseButton {
        button: super::MouseButton,
        pressed: bool,
        x: i32,
        y: i32,
    },
    /// Native OS file hovering over the window during drag-and-drop.
    FileHover(&'a std::path::Path),
    /// Native OS file drag left the window or was cancelled.
    FileHoverCancel,
    /// Cancel gestures without rolling back committed values or moving focus.
    Cancel,
}

impl<'a> Input<'a> {
    /// Construct a semantic application/window/modal shortcut chord event.
    pub const fn chord(chord: super::ShortcutChord, state: KeyState) -> Self {
        Self::Chord { chord, state }
    }

    /// Construct a touchscreen finger event in logical window coordinates.
    pub const fn touch(id: u64, x: i32, y: i32, phase: super::TouchPhase) -> Self {
        Self::Touch { id, x, y, phase }
    }

    /// Construct a pinch zoom gesture (`delta > 0` zooms in, `< 0` zooms out).
    pub fn pinch(x: i32, y: i32, delta: f32, phase: super::TouchPhase) -> Self {
        let milli = if delta.is_finite() {
            (delta.clamp(-100.0, 100.0) * 1000.0).round() as i32
        } else {
            0
        };
        Self::Pinch {
            x,
            y,
            delta_milli: milli,
            phase,
        }
    }

    /// Construct a rotation gesture in clockwise degrees.
    pub fn rotate(x: i32, y: i32, degrees: f32, phase: super::TouchPhase) -> Self {
        let tenths = if degrees.is_finite() {
            (degrees.clamp(-3600.0, 3600.0) * 10.0).round() as i32
        } else {
            0
        };
        Self::Rotate {
            x,
            y,
            degrees_tenths: tenths,
            phase,
        }
    }

    /// Construct a two-finger pan gesture delta in logical pixels.
    pub const fn pan(x: i32, y: i32, dx: i32, dy: i32, phase: super::TouchPhase) -> Self {
        Self::Pan {
            x,
            y,
            dx,
            dy,
            phase,
        }
    }

    /// Construct a smart magnify / double-tap gesture.
    pub const fn double_tap(x: i32, y: i32) -> Self {
        Self::DoubleTap { x, y }
    }

    /// Construct an explicit mouse button press or release event.
    pub const fn mouse_button(button: super::MouseButton, pressed: bool, x: i32, y: i32) -> Self {
        Self::MouseButton {
            button,
            pressed,
            x,
            y,
        }
    }

    /// Construct a native drag-and-drop file hover event.
    pub const fn file_hover(path: &'a std::path::Path) -> Self {
        Self::FileHover(path)
    }

    /// Construct a bounded pen/stylus input from floating-point pressure (`0.0..=1.0`) and tilt degrees (`-90.0..=90.0`).
    pub fn pen(
        x: i32,
        y: i32,
        pressure: f32,
        tilt_x_deg: f32,
        tilt_y_deg: f32,
        phase: PenPhase,
    ) -> Self {
        let p = if pressure.is_finite() {
            (pressure.clamp(0.0, 1.0) * 65535.0).round() as u16
        } else {
            0
        };
        let tilt = |deg: f32| {
            if deg.is_finite() {
                (deg.clamp(-90.0, 90.0) * 10.0).round() as i16
            } else {
                0
            }
        };
        Self::Pen {
            x,
            y,
            pressure_q16: p,
            tilt_x: tilt(tilt_x_deg),
            tilt_y: tilt(tilt_y_deg),
            phase,
        }
    }
}

// Preserve Debug for diagnostics while keeping borrowed text out of logs.
impl std::fmt::Debug for Input<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(_) => f.write_str("Text(..)"),
            Self::Paste(_) => f.write_str("Paste(..)"),
            Self::Preedit(_) | Self::PreeditRange { .. } => f.write_str("Preedit(..)"),
            Self::Key(k, s) => f.debug_tuple("Key").field(k).field(s).finish(),
            Self::Chord { chord, state } => {
                f.debug_tuple("Chord").field(chord).field(state).finish()
            }
            Self::Shift(k) => f.debug_tuple("Shift").field(k).finish(),
            Self::PointerMove { x, y } => write!(f, "PointerMove({x}, {y})"),
            Self::PointerDown { x, y } => write!(f, "PointerDown({x}, {y})"),
            Self::PointerUp { x, y } => write!(f, "PointerUp({x}, {y})"),
            Self::Context { x, y } => write!(f, "Context({x}, {y})"),
            Self::Wheel { x, y, delta } => write!(f, "Wheel({x}, {y}, {delta})"),
            Self::WheelX { x, y, delta } => write!(f, "WheelX({x}, {y}, {delta})"),
            Self::Focus(t) => f.debug_tuple("Focus").field(t).finish(),
            Self::Pen {
                x,
                y,
                pressure_q16,
                tilt_x,
                tilt_y,
                phase,
            } => write!(
                f,
                "Pen({x}, {y}, p={:.2}, tilt=({tilt_x},{tilt_y}), {phase:?})",
                f32::from(*pressure_q16) / 65535.0
            ),
            Self::Touch { id, x, y, phase } => write!(f, "Touch({id}, {x}, {y}, {phase:?})"),
            Self::Pinch {
                x,
                y,
                delta_milli,
                phase,
            } => write!(f, "Pinch({x}, {y}, {delta_milli}m, {phase:?})"),
            Self::Rotate {
                x,
                y,
                degrees_tenths,
                phase,
            } => write!(
                f,
                "Rotate({x}, {y}, {}deg, {phase:?})",
                *degrees_tenths as f32 * 0.1
            ),
            Self::Pan {
                x,
                y,
                dx,
                dy,
                phase,
            } => write!(f, "Pan({x}, {y}, dx={dx}, dy={dy}, {phase:?})"),
            Self::DoubleTap { x, y } => write!(f, "DoubleTap({x}, {y})"),
            Self::MouseButton {
                button,
                pressed,
                x,
                y,
            } => write!(f, "MouseButton({button:?}, pressed={pressed}, {x}, {y})"),
            Self::FileHover(_) => f.write_str("FileHover(..)"),
            Self::FileHoverCancel => f.write_str("FileHoverCancel"),
            Self::Cancel => f.write_str("Cancel"),
            Self::PointerLeave => f.write_str("PointerLeave"),
        }
    }
}
impl Ui {
    /// Process one input and return the activated control, if any.
    ///
    /// Exact-once contract:
    /// - For [`Role::DataGrid`] and [`Role::HexView`], returns `Some(id)` only when
    ///   handling this input appended at least one *new* widget event (preventing
    ///   un-drained prior events from re-firing on `KeyState::Up`, `PointerUp`, or
    ///   ignored keys). Drain queued proposals via [`Self::take_grid_events`] or
    ///   [`Self::take_hex_events`].
    /// - For [`Key::Undo`] and [`Key::Redo`], ignores `KeyState::Up`; when a text
    ///   or inline cell editor is active, consumes the shortcut locally and returns
    ///   `None`; otherwise records it for [`Self::take_shortcut`].
    pub fn dispatch(&mut self, input: Input<'_>) -> Option<ElementId> {
        self.command = None;
        self.shortcut = None;
        self.command_shortcut = None;
        self.gesture = None;
        self.mouse_button = None;
        self.pen = None;
        self.calendar_navigation = None;
        self.dropped_file = None;
        self.resize.change = None;
        self.collection.navigation = None;
        self.slider_proposal = None;
        self.editor.clipboard = None;
        self.editor.number = None;
        self.editor.change = None;
        self.editor.proposed_runs = None;
        self.editor.proposed_caret = None;
        let before = self.visual_interaction();
        let previous = self.motion_state();
        let old_cursor = self.cursor;
        let revision = self.revision;
        let activation = if self.intercept(input) {
            None
        } else {
            self.handle_input(input).and_then(|id| self.activate(id))
        };
        self.tooltip(input);
        if revision != self.revision || previous != self.motion_state() {
            self.sync_motion(None, previous);
        } else if old_cursor != self.cursor && !self.motion.cards.is_empty() {
            self.point_accents();
        }
        if matches!(input, Input::Cancel) {
            self.cancel_transitions()
        }
        if before != self.visual_interaction() {
            self.invalidate();
        }
        activation
    }

    /// Consume the native file associated with this Browse activation.
    /// The application decides whether and how to open the path.
    pub fn take_dropped_file(&mut self, id: ElementId) -> Option<std::path::PathBuf> {
        if self
            .dropped_file
            .as_ref()
            .is_some_and(|(target, _)| *target == id)
        {
            self.dropped_file.take().map(|(_, path)| path)
        } else {
            None
        }
    }

    pub(crate) fn propose_dropped_file(&mut self, path: std::path::PathBuf) -> Option<ElementId> {
        self.dropped_file = None;
        self.command = None;
        if path.as_os_str().is_empty() {
            return None;
        }
        let first = self.blocking_overlay().map_or(0, |open| open.first);
        let targets = || {
            self.layout.nodes[first..].iter().filter_map(|node| {
                (node.available()
                    && node
                        .leaf
                        .button_extras()
                        .is_some_and(|extras| extras.accepts_file_drop))
                .then_some(node.leaf.id)
            })
        };
        let id = if let Some(focus) = self.focus.filter(|focus| targets().any(|id| id == *focus)) {
            focus
        } else {
            let mut eligible = targets();
            let one = eligible.next()?;
            if eligible.next().is_some() {
                return None;
            }
            one
        };
        self.dropped_file = Some((id, path));
        if self.hovered_file.take().is_some() {
            self.invalidate();
        }
        Some(id)
    }

    fn handle_input(&mut self, input: Input<'_>) -> Option<ElementId> {
        let editing = self
            .focus
            .is_some_and(|id| id.editing() && self.text_value(id).is_some());
        if let Input::Key(key, KeyState::Down | KeyState::Repeat) = input
            && self.navigate(key)
        {
            return None;
        }
        match input {
            Input::Key(Key::Escape, KeyState::Down) if self.pointer.is_some() => {
                self.pointer = None;
                self.pressed_key = None;
            }
            Input::Focus(target) => {
                let id = self
                    .semantics()
                    .find(|n| n.target == target && n.actions.contains(&super::Action::Focus))
                    .map(|n| n.id);
                if id.is_some() {
                    self.set_focus(id)
                }
            }
            Input::Context { x, y } => {
                if let Some(id) = self.hit(x, y).filter(|id| id.role == Role::ContextMenu) {
                    self.show(id, Some((x, y)), None)
                }
            }
            Input::Key(Key::ArrowDown | Key::ArrowUp, KeyState::Down)
                if self
                    .focus
                    .is_some_and(|id| matches!(id.role, Role::Select | Role::Dropdown)) =>
            {
                self.show(self.focus.unwrap(), None, None);
            }
            Input::Wheel { x, y, delta } => {
                return self.scroll_at(x, y, 0, delta);
            }
            Input::WheelX { x, y, delta } => {
                return self.scroll_at(x, y, delta, 0);
            }
            Input::Touch { id, x, y, phase } => {
                return self.handle_touch(id, x, y, phase);
            }
            Input::Pinch {
                x,
                y,
                delta_milli,
                phase,
            } => {
                self.gesture = Some(super::TouchGesture::Pinch {
                    x,
                    y,
                    delta: delta_milli as f32 * 0.001,
                    phase,
                });
                return None;
            }
            Input::Rotate {
                x,
                y,
                degrees_tenths,
                phase,
            } => {
                self.gesture = Some(super::TouchGesture::Rotate {
                    x,
                    y,
                    degrees: degrees_tenths as f32 * 0.1,
                    phase,
                });
                return None;
            }
            Input::Pan {
                x,
                y,
                dx,
                dy,
                phase,
            } => {
                return self.handle_pan(x, y, dx, dy, phase);
            }
            Input::DoubleTap { x, y } => {
                self.gesture = Some(super::TouchGesture::DoubleTap { x, y });
                return None;
            }
            Input::MouseButton {
                button,
                pressed,
                x,
                y,
            } => {
                self.mouse_button = Some(super::MouseButtonEvent {
                    button,
                    pressed,
                    x,
                    y,
                });
                match button {
                    super::MouseButton::Left if pressed => {
                        if self.intercept(Input::PointerDown { x, y }) {
                            return None;
                        }
                        return self.handle_pointer_down(x, y);
                    }
                    super::MouseButton::Left => return self.handle_pointer_up(x, y),
                    super::MouseButton::Right if pressed => {
                        if let Some(id) = self.hit(x, y).filter(|id| id.role == Role::ContextMenu) {
                            self.show(id, Some((x, y)), None);
                        }
                    }
                    _ => {}
                }
                return None;
            }
            Input::Pen {
                x,
                y,
                pressure_q16,
                tilt_x,
                tilt_y,
                phase,
            } => {
                return self.handle_pen(x, y, pressure_q16, tilt_x, tilt_y, phase);
            }
            Input::FileHover(path) => {
                if !path.as_os_str().is_empty() && self.hovered_file.as_deref() != Some(path) {
                    self.hovered_file = Some(path.to_path_buf());
                    self.invalidate();
                }
                return None;
            }
            Input::FileHoverCancel => {
                if self.hovered_file.take().is_some() {
                    self.invalidate();
                }
                return None;
            }
            Input::Key(
                key @ (Key::ArrowUp
                | Key::ArrowDown
                | Key::PageUp
                | Key::PageDown
                | Key::Home
                | Key::End),
                KeyState::Down | KeyState::Repeat,
            ) if self.focus.is_some_and(ElementId::is_collection) => {
                return self.collection_key(key);
            }
            Input::Key(key, KeyState::Down | KeyState::Repeat)
                if self.focus.is_some_and(ElementId::resizable)
                    && !matches!(key, Key::Tab | Key::BackTab) =>
            {
                return self.resize_key(key);
            }
            Input::Key(key, KeyState::Down | KeyState::Repeat)
                if self.is_focused_slider() && !matches!(key, Key::Tab | Key::BackTab) =>
            {
                return self.slider_key(key);
            }
            Input::Key(
                key @ (Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown),
                KeyState::Down | KeyState::Repeat,
            ) if self.focus.is_some_and(|id| id.role == Role::RadioOption) => {
                return self.move_radio_focus(matches!(key, Key::ArrowLeft | Key::ArrowUp));
            }
            Input::Key(
                key @ (Key::ArrowLeft
                | Key::ArrowRight
                | Key::ArrowUp
                | Key::ArrowDown
                | Key::Home
                | Key::End),
                KeyState::Down | KeyState::Repeat,
            ) if self.move_calendar_focus(key) => {}
            Input::Chord { chord, state } => {
                if state == KeyState::Up || !self.editor.preedit.is_empty() {
                    return None;
                }
                let modal_open = self.blocking_overlay().is_some();
                let editing_any = editing || self.is_editing_grid();
                let cmd_id = self.shortcuts.resolve(
                    chord,
                    modal_open,
                    editing_any,
                    state == KeyState::Repeat,
                )?;
                let first = self.blocking_overlay().map_or(0, |open| open.first);
                let target = self
                    .focus
                    .filter(|fid| {
                        self.layout.nodes[first..]
                            .iter()
                            .any(|n| n.leaf.id == *fid && n.available())
                    })
                    .or_else(|| {
                        self.layout.nodes[first..]
                            .iter()
                            .find(|n| n.available())
                            .map(|n| n.leaf.id)
                    });
                if target.is_some() {
                    self.command_shortcut = Some(cmd_id);
                }
                return target;
            }
            Input::Key(key @ (Key::Undo | Key::Redo), state) => {
                if state == KeyState::Up || editing || self.is_editing_grid() {
                    return None;
                }
                let first = self.blocking_overlay().map_or(0, |open| open.first);
                let target = self
                    .focus
                    .filter(|fid| {
                        self.layout.nodes[first..]
                            .iter()
                            .any(|n| n.leaf.id == *fid && n.available())
                    })
                    .or_else(|| {
                        self.layout.nodes[first..]
                            .iter()
                            .find(|n| n.available())
                            .map(|n| n.leaf.id)
                    });
                if target.is_some() {
                    let modal_open = self.blocking_overlay().is_some();
                    let repeat = state == KeyState::Repeat;
                    let bound_cmd = match key {
                        Key::Undo => super::shortcuts::ShortcutChord::primary('z')
                            .and_then(|c| self.shortcuts.resolve(c, modal_open, false, repeat)),
                        Key::Redo => super::shortcuts::ShortcutChord::primary_shift('z')
                            .and_then(|c| self.shortcuts.resolve(c, modal_open, false, repeat))
                            .or_else(|| {
                                super::shortcuts::ShortcutChord::primary('y').and_then(|c| {
                                    self.shortcuts.resolve(c, modal_open, false, repeat)
                                })
                            }),
                        _ => None,
                    };
                    if let Some(cmd_id) = bound_cmd {
                        self.command_shortcut = Some(cmd_id);
                    } else {
                        self.shortcut = Some(key);
                    }
                }
                return target;
            }
            Input::Text(text) | Input::Paste(text)
                if self.focus.is_some_and(|id| id.role == Role::DataGrid) =>
            {
                let id = self.focus.unwrap();
                let before = self.grids.get(id).map_or(0, |s| s.events.len());
                let _ = self.grid_text(id, text);
                return self
                    .grids
                    .get(id)
                    .is_some_and(|s| s.events.len() > before)
                    .then_some(id);
            }
            Input::Text(text) | Input::Paste(text)
                if self.focus.is_some_and(|id| id.role == Role::HexView) =>
            {
                let id = self.focus.unwrap();
                let before = self.hexes.get(id).map_or(0, |s| s.events.len());
                let _ = self.hex_text(id, text);
                return self
                    .hexes
                    .get(id)
                    .is_some_and(|s| s.events.len() > before)
                    .then_some(id);
            }
            Input::Shift(key) if self.focus.is_some_and(|id| id.role == Role::DataGrid) => {
                let id = self.focus.unwrap();
                let before = self.grids.get(id).map_or(0, |s| s.events.len());
                let _ = self.grid_key(id, key, true);
                return self
                    .grids
                    .get(id)
                    .is_some_and(|s| s.events.len() > before)
                    .then_some(id);
            }
            Input::Shift(key) if self.focus.is_some_and(|id| id.role == Role::HexView) => {
                let id = self.focus.unwrap();
                let before = self.hexes.get(id).map_or(0, |s| s.events.len());
                let _ = self.hex_key(id, key, true);
                return self
                    .hexes
                    .get(id)
                    .is_some_and(|s| s.events.len() > before)
                    .then_some(id);
            }
            Input::Key(key, state)
                if self.focus.is_some_and(|id| id.role == Role::DataGrid)
                    && !matches!(key, Key::Tab | Key::BackTab) =>
            {
                let id = self.focus.unwrap();
                let before = self.grids.get(id).map_or(0, |s| s.events.len());
                let _ = self.grid_key_state(id, key, state);
                return self
                    .grids
                    .get(id)
                    .is_some_and(|s| s.events.len() > before)
                    .then_some(id);
            }
            Input::Key(key, state)
                if self.focus.is_some_and(|id| id.role == Role::HexView)
                    && !matches!(key, Key::Tab | Key::BackTab) =>
            {
                let id = self.focus.unwrap();
                let before = self.hexes.get(id).map_or(0, |s| s.events.len());
                let _ = self.hex_key_state(id, key, state);
                return self
                    .hexes
                    .get(id)
                    .is_some_and(|s| s.events.len() > before)
                    .then_some(id);
            }
            Input::Text(text) | Input::Paste(text) if editing => {
                self.preedit("");
                return self.insert_text(text);
            }
            Input::Preedit(text) if editing => self.preedit(text),
            Input::PreeditRange { text, cursor } if editing => self.preedit_range(text, cursor),
            Input::Shift(key) if editing => return self.edit_key(key, true),
            Input::Key(key, KeyState::Down | KeyState::Repeat)
                if editing && !matches!(key, Key::Tab | Key::BackTab) =>
            {
                return self.edit_key(key, false);
            }
            Input::Key(
                key @ (Key::ArrowUp
                | Key::ArrowDown
                | Key::PageUp
                | Key::PageDown
                | Key::Home
                | Key::End),
                KeyState::Down | KeyState::Repeat,
            ) => {
                return self.collection_key(key);
            }
            Input::PointerMove { x, y } => return self.handle_pointer_move(x, y),
            Input::PointerLeave => {
                self.move_pointer(None);
                self.pointer = None;
            }
            Input::PointerDown { x, y } => return self.handle_pointer_down(x, y),
            Input::PointerUp { x, y } => return self.handle_pointer_up(x, y),
            Input::Key(key @ (Key::Tab | Key::BackTab), KeyState::Down) => {
                let has_collections = self
                    .layout
                    .groups
                    .iter()
                    .any(|g| g.collection_row.is_some());
                let mut controls: Vec<ElementId> =
                    Vec::with_capacity(self.layout.nodes.len().min(64));
                for node in self.layout.nodes.iter().filter(|node| node.available()) {
                    if matches!(
                        &node.leaf.appearance,
                        super::components::Appearance::Custom(c) if !c.focusable
                    ) {
                        continue;
                    }
                    if node.leaf.id.role == Role::Tab && !self.tab_entry(node) {
                        continue;
                    }
                    if node.leaf.id.role == Role::RadioOption
                        && self.layout.groups[node.group]
                            .radio
                            .as_ref()
                            .and_then(|radio| radio.entry)
                            != Some(node.leaf.id)
                    {
                        continue;
                    }
                    if has_collections
                        && node.leaf.id.is_collection()
                        && self.collection_entry_row(node.group).is_some()
                    {
                        continue;
                    }
                    // Keep ordinary Tab traversal O(1) per collection: only the active
                    // row (and its nested controls) participates in the Tab sequence.
                    let mut excluded = false;
                    if has_collections {
                        let mut cursor = Some(node.group);
                        let mut row_group = None;
                        while let Some(g_idx) = cursor {
                            let g = &self.layout.groups[g_idx];
                            if row_group.is_none() && g.collection_row.is_some() {
                                row_group = Some(g_idx);
                            }
                            if let Some(owner_idx) = g.owner
                                && self.layout.nodes[owner_idx].leaf.id.is_collection()
                            {
                                if let Some(rg) = row_group
                                    && self.collection_entry_row(g_idx) != Some(rg)
                                {
                                    excluded = true;
                                    break;
                                }
                                row_group = None;
                            }
                            cursor = g.parent;
                        }
                    }
                    if !excluded {
                        controls.push(node.leaf.id);
                    }
                }
                let focus_collection_entry = self.focus.and_then(|id| {
                    if !id.is_collection() {
                        return None;
                    }
                    let node = self.layout.nodes.iter().find(|n| n.leaf.id == id)?;
                    let row_g = self.collection_entry_row(node.group)?;
                    let owner = self.layout.groups[row_g].owner?;
                    Some(self.layout.nodes[owner].leaf.id)
                });
                let next = if let Some(entry) = focus_collection_entry {
                    if key == Key::Tab {
                        Some(entry)
                    } else {
                        let pos = controls.iter().position(|&id| id == entry);
                        pos.and_then(|i| i.checked_sub(1).map(|j| controls[j]))
                            .or_else(|| controls.last().copied())
                    }
                } else {
                    let current = self.focus.and_then(|id| {
                        if id.role == Role::RadioOption {
                            self.layout
                                .groups
                                .iter()
                                .find(|group| group.matches(id))
                                .and_then(|group| group.radio.as_ref()?.entry)
                        } else {
                            Some(id)
                        }
                    });
                    if key == Key::Tab {
                        let first = controls.first().copied();
                        let mut iter = controls.into_iter();
                        iter.find(|id| Some(*id) == current)
                            .and_then(|_| iter.next())
                            .or(first)
                    } else {
                        let last = controls.last().copied();
                        let mut iter = controls.into_iter();
                        iter.rfind(|id| Some(*id) == current)
                            .and_then(|_| iter.next_back())
                            .or(last)
                    }
                };
                self.set_focus(next);
            }
            Input::Key(key @ (Key::Enter | Key::Space), KeyState::Down)
                if self.pressed_key.is_none() =>
            {
                self.pressed_key = self
                    .focus
                    .filter(|focus| {
                        let custom_node = self
                            .layout
                            .nodes
                            .iter()
                            .find(|n| n.leaf.id == *focus)
                            .and_then(|n| match &n.leaf.appearance {
                                super::components::Appearance::Custom(c) => Some(c.actionable),
                                _ => None,
                            });
                        if let Some(actionable) = custom_node {
                            return actionable;
                        }
                        key == Key::Space
                            || matches!(
                                focus.role,
                                Role::Button
                                    | Role::Tab
                                    | Role::Link
                                    | Role::NavigationItem
                                    | Role::Collapsible
                                    | Role::DismissButton
                                    | Role::Select
                                    | Role::Dropdown
                                    | Role::ContextMenu
                                    | Role::MenuItem
                                    | Role::Dialog
                                    | Role::Popover
                                    | Role::Tooltip
                                    | Role::ListItem
                                    | Role::Row
                                    | Role::Custom
                            )
                    })
                    .map(|focus| (key, focus));
            }
            Input::Key(key @ (Key::Enter | Key::Space), KeyState::Up)
                if self.pressed_key.is_some_and(|(pressed, _)| key == pressed) =>
            {
                return self
                    .pressed_key
                    .take()
                    .map(|(_, id)| id)
                    .filter(|id| Some(*id) == self.focus);
            }
            Input::Cancel => {
                self.touch.clear();
                if self.hovered_file.take().is_some() {
                    self.invalidate();
                }
                self.cancel_active_pointer();
                self.preedit("");
                self.collection.pending = None;
                self.pressed_key = None;
            }
            _ => {}
        }
        None
    }

    pub(super) fn handle_pointer_move(&mut self, x: i32, y: i32) -> Option<ElementId> {
        if let Some(id) = self.pointer.filter(|id| id.editing()) {
            self.point_caret(id, x, y, true);
        }
        if let Some(id) = self.pointer.filter(|id| id.role == Role::DataGrid) {
            self.grid_pointer_move(id, x, y, true);
        } else if let Some(id) = self.pointer.filter(|id| id.role == Role::HexView) {
            self.hex_pointer_move(id, x, y, true);
        }
        self.move_pointer(Some((x, y)));
        if self.pointer.is_none() {
            if let Some(id) = self.hover.filter(|id| id.role == Role::DataGrid) {
                self.grid_pointer_move(id, x, y, false);
            } else if let Some(id) = self.hover.filter(|id| id.role == Role::HexView) {
                self.hex_pointer_move(id, x, y, false);
            }
        }
        if self.pointer.is_some_and(ElementId::resizable) {
            return self.resize_pointer(x, y, false);
        }
        if self.dragging_slider() {
            return self.slide(x, y, false);
        }
        None
    }

    pub(super) fn handle_pointer_down(&mut self, x: i32, y: i32) -> Option<ElementId> {
        self.move_pointer(Some((x, y)));
        let focus_target = self.hover.filter(|id| {
            !self.layout.nodes.iter().any(|n| {
                n.leaf.id == *id
                    && matches!(
                        &n.leaf.appearance,
                        super::components::Appearance::Custom(c) if !c.focusable
                    )
            })
        });
        self.set_focus(focus_target);
        self.pointer = self.hover;
        if self.pointer.is_some_and(ElementId::resizable) {
            return self.resize_pointer(x, y, true);
        }
        if self.dragging_slider() {
            return self.slide(x, y, true);
        }
        if let Some(id) = self.pointer.filter(|id| id.editing()) {
            self.point_caret(id, x, y, false);
        }
        if let Some(id) = self.pointer.filter(|id| id.role == Role::DataGrid) {
            let before = self.grids.get(id).map_or(0, |s| s.events.len());
            let _ = self.grid_pointer_down(id, x, y, false);
            return self
                .grids
                .get(id)
                .is_some_and(|s| s.events.len() > before)
                .then_some(id);
        }
        if let Some(id) = self.pointer.filter(|id| id.role == Role::HexView) {
            let before = self.hexes.get(id).map_or(0, |s| s.events.len());
            let _ = self.hex_pointer_down(id, x, y, false);
            return self
                .hexes
                .get(id)
                .is_some_and(|s| s.events.len() > before)
                .then_some(id);
        }
        None
    }

    pub(super) fn handle_pointer_up(&mut self, x: i32, y: i32) -> Option<ElementId> {
        self.move_pointer(Some((x, y)));
        if self.pointer.is_some_and(ElementId::resizable) {
            let change = self.resize_pointer(x, y, false);
            self.pointer = None;
            return change;
        }
        if self.dragging_slider() {
            let change = self.slide(x, y, false);
            self.pointer = None;
            return change;
        }
        if let Some(id) = self.pointer.filter(|id| id.role == Role::DataGrid) {
            let before = self.grids.get(id).map_or(0, |s| s.events.len());
            self.grid_pointer_up(id);
            self.pointer = None;
            return self
                .grids
                .get(id)
                .is_some_and(|s| s.events.len() > before)
                .then_some(id);
        }
        if let Some(id) = self.pointer.filter(|id| id.role == Role::HexView) {
            let before = self.hexes.get(id).map_or(0, |s| s.events.len());
            self.hex_pointer_up(id);
            self.pointer = None;
            return self
                .hexes
                .get(id)
                .is_some_and(|s| s.events.len() > before)
                .then_some(id);
        }
        self.pointer.take().filter(|id| {
            !id.editing()
                && Some(*id) == self.hover
                && !self.layout.nodes.iter().any(|n| {
                    n.leaf.id == *id
                        && matches!(
                            &n.leaf.appearance,
                            super::components::Appearance::Custom(c) if !c.actionable
                        )
                })
        })
    }

    pub(super) fn cancel_active_pointer(&mut self) {
        if let Some(id) = self.pointer.filter(|id| id.role == Role::DataGrid) {
            self.grid_pointer_up(id);
        }
        if let Some(id) = self.pointer.filter(|id| id.role == Role::HexView) {
            self.hex_pointer_up(id);
        }
        self.move_pointer(None);
        self.pointer = None;
    }

    pub(crate) fn hit(&self, x: i32, y: i32) -> Option<ElementId> {
        let first = self.blocking_overlay().map_or(0, |open| open.first);
        self.layout.nodes[first..]
            .iter()
            .rev()
            .filter(|node| !node.leaf.passive_display())
            .find(|node| node.hit_area().is_some_and(|bounds| bounds.contains(x, y)))
            .filter(|node| node.leaf.actionable())
            .map(|node| node.leaf.id)
    }

    fn move_calendar_focus(&mut self, key: Key) -> bool {
        let Some(focus) = self
            .focus
            .filter(|id| id.key() == "day" && id.role == Role::Button)
        else {
            return false;
        };
        // Each day belongs to a keyed column inside a week row.
        let calendar_group = |group: usize| {
            let row = self.layout.groups[group].parent?;
            self.layout.groups[row].parent
        };
        let first = self.blocking_overlay().map_or(0, |open| open.first);
        let nodes = &self.layout.nodes[first..];
        let Some(node) = nodes.iter().find(|node| node.leaf.id == focus) else {
            return false;
        };
        let Some((day, _)) = node
            .leaf
            .button_extras()
            .and_then(|extras| extras.calendar_day)
        else {
            return false;
        };
        let Some(group) = calendar_group(node.group) else {
            return false;
        };
        let direction: i16 = match key {
            Key::ArrowLeft => -1,
            Key::ArrowRight => 1,
            Key::ArrowUp => -7,
            Key::ArrowDown => 7,
            Key::Home | Key::End => 0,
            _ => return false,
        };
        let Some(date) = focus.item().and_then(crate::Date::from_code) else {
            return false;
        };
        let in_calendar = |node: &&super::layout::Node| {
            calendar_group(node.group) == Some(group)
                && node
                    .leaf
                    .button_extras()
                    .is_some_and(|extras| extras.calendar_day.is_some())
        };
        if direction != 0
            && let Some(target) = date
                .add_days(direction)
                .filter(|target| !target.same_month(date))
        {
            let mounted = nodes
                .iter()
                .filter(in_calendar)
                .find(|node| node.leaf.id.item().and_then(crate::Date::from_code) == Some(target));
            if let Some(node) = mounted {
                if node.available() {
                    self.set_focus(Some(node.leaf.id));
                }
            } else {
                self.calendar_navigation = Some((focus, target));
            }
            return true;
        }
        let next = nodes
            .iter()
            .filter_map(|node| {
                let (candidate, _) = node.leaf.button_extras()?.calendar_day?;
                if calendar_group(node.group) != Some(group)
                    || !node.available()
                    || !node
                        .leaf
                        .id
                        .item()
                        .and_then(crate::Date::from_code)?
                        .same_month(date)
                {
                    return None;
                }
                let delta = i16::from(candidate) - i16::from(day);
                let distance = match key {
                    Key::Home => candidate,
                    Key::End => 31 - candidate,
                    _ if delta.signum() == direction.signum() && delta % direction == 0 => {
                        delta.unsigned_abs() as u8
                    }
                    _ => return None,
                };
                Some((distance, node.leaf.id))
            })
            .min_by_key(|&(distance, _)| distance);
        if let Some((_, id)) = next {
            self.set_focus(Some(id));
        }
        true
    }

    pub(super) fn set_focus(&mut self, focus: Option<ElementId>) {
        self.collection.pending = None;
        if self.focus != focus {
            self.pointer = None;
            self.editor.anchor = None;
            self.editor.affinity = false;
            self.editor.preferred_x = None;
            self.editor.scroll_y = 0;
            self.editor.preedit.clear();
            self.editor.preedit_cursor = None;
            self.focus = focus;
            self.editor.caret = focus.and_then(|id| self.text_value(id)).map_or(0, str::len);
            self.pressed_key = None;
            if let Some(id) = focus.filter(|id| id.editing()) {
                self.reveal_caret_scroll(id);
            }
            self.invalidate();
        }
    }

    pub(super) fn move_pointer(&mut self, cursor: Option<(i32, i32)>) {
        if self.cursor != cursor {
            self.cursor = cursor;
            self.hover = cursor.and_then(|(x, y)| self.hit(x, y));
        }
    }

    pub(super) fn interaction(&self, id: ElementId) -> Interaction {
        Interaction {
            focused: self.focus == Some(id),
            hovered: self.hover == Some(id),
            pressed: (self.pointer == Some(id)
                && (id.role == Role::Slider || self.hover == Some(id)))
                || self.pressed_key.is_some_and(|(_, target)| target == id),
        }
    }

    fn visual_interaction(&self) -> [Option<ElementId>; 3] {
        let styled = |id: &ElementId| {
            self.layout
                .nodes
                .iter()
                .any(|node| node.leaf.id == *id && node.leaf.interactive_appearance())
        };
        [
            self.hover
                .filter(|id| Some(*id) != self.pointer || id.role != Role::Slider)
                .filter(styled),
            self.pointer
                .filter(|id| id.role == Role::Slider || Some(*id) == self.hover)
                .filter(styled),
            self.pressed_key.map(|(_, id)| id).filter(styled),
        ]
    }
}
