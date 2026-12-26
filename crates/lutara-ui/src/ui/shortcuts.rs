//! Generic application-level keyboard shortcut chords, scoping, discovery, and conflict resolution.
//!
//! All chord value types stay compact (`ShortcutChord` is 3 bytes) so `Input::Chord`
//! adds zero heap overhead and keeps `Input<'_>` within Lutara's compile-time size lock.

/// Platform-independent shortcut modifier flags.
///
/// `PRIMARY` maps to `Ctrl` on Linux/Windows and `Cmd` on macOS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShortcutModifiers(u8);

impl ShortcutModifiers {
    pub const NONE: Self = Self(0);
    pub const PRIMARY: Self = Self(1 << 0);
    pub const SHIFT: Self = Self(1 << 1);
    pub const ALT: Self = Self(1 << 2);
    pub const PRIMARY_SHIFT: Self = Self((1 << 0) | (1 << 1));
    pub const PRIMARY_ALT: Self = Self((1 << 0) | (1 << 2));

    pub const fn primary() -> Self {
        Self::PRIMARY
    }

    pub const fn shift() -> Self {
        Self::SHIFT
    }

    pub const fn alt() -> Self {
        Self::ALT
    }

    pub const fn with_shift(self) -> Self {
        Self(self.0 | Self::SHIFT.0)
    }

    pub const fn with_alt(self) -> Self {
        Self(self.0 | Self::ALT.0)
    }

    pub const fn has_primary(self) -> bool {
        (self.0 & Self::PRIMARY.0) != 0
    }

    pub const fn has_shift(self) -> bool {
        (self.0 & Self::SHIFT.0) != 0
    }

    pub const fn has_alt(self) -> bool {
        (self.0 & Self::ALT.0) != 0
    }

    pub fn format_prefix(self, is_macos: bool) -> String {
        let mut out = String::new();
        if self.has_primary() {
            out.push_str(if is_macos { "Cmd+" } else { "Ctrl+" });
        }
        if self.has_alt() {
            out.push_str(if is_macos { "Option+" } else { "Alt+" });
        }
        if self.has_shift() {
            out.push_str("Shift+");
        }
        out
    }
}

/// Key component of a semantic [`ShortcutChord`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShortcutKey {
    /// Lowercase printable ASCII byte (for example `b'o'`, `b's'`, `b','`).
    Char(u8),
    /// Function key `1..=12`.
    F(u8),
    Escape,
    Enter,
    Tab,
    Backspace,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Space,
}

impl ShortcutKey {
    /// Create a case-normalized printable ASCII shortcut key.
    pub const fn char(ch: char) -> Option<Self> {
        if ch.is_ascii() && (ch as u8) >= 0x21 && (ch as u8) <= 0x7E {
            Some(Self::Char((ch as u8).to_ascii_lowercase()))
        } else {
            None
        }
    }

    /// Create a function key (`1..=12`).
    pub const fn fn_key(n: u8) -> Option<Self> {
        if n >= 1 && n <= 12 {
            Some(Self::F(n))
        } else {
            None
        }
    }

    pub fn format_name(self) -> String {
        match self {
            Self::Char(b) => (b.to_ascii_uppercase() as char).to_string(),
            Self::F(n) => format!("F{n}"),
            Self::Escape => "Esc".to_owned(),
            Self::Enter => "Enter".to_owned(),
            Self::Tab => "Tab".to_owned(),
            Self::Backspace => "Backspace".to_owned(),
            Self::Delete => "Delete".to_owned(),
            Self::Home => "Home".to_owned(),
            Self::End => "End".to_owned(),
            Self::PageUp => "PgUp".to_owned(),
            Self::PageDown => "PgDn".to_owned(),
            Self::ArrowUp => "Up".to_owned(),
            Self::ArrowDown => "Down".to_owned(),
            Self::ArrowLeft => "Left".to_owned(),
            Self::ArrowRight => "Right".to_owned(),
            Self::Space => "Space".to_owned(),
        }
    }
}

/// Compact semantic keyboard chord (`modifiers + key`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShortcutChord {
    pub modifiers: ShortcutModifiers,
    pub key: ShortcutKey,
}

impl ShortcutChord {
    pub const fn new(modifiers: ShortcutModifiers, key: ShortcutKey) -> Self {
        Self { modifiers, key }
    }

    /// Primary modifier (`Ctrl` on Linux/Windows, `Cmd` on macOS) + ASCII character.
    pub const fn primary(ch: char) -> Option<Self> {
        match ShortcutKey::char(ch) {
            Some(key) => Some(Self::new(ShortcutModifiers::PRIMARY, key)),
            None => None,
        }
    }

    /// Primary modifier + `Shift` + ASCII character.
    pub const fn primary_shift(ch: char) -> Option<Self> {
        match ShortcutKey::char(ch) {
            Some(key) => Some(Self::new(ShortcutModifiers::PRIMARY_SHIFT, key)),
            None => None,
        }
    }

    /// `Alt`/`Option` + ASCII character.
    pub const fn alt(ch: char) -> Option<Self> {
        match ShortcutKey::char(ch) {
            Some(key) => Some(Self::new(ShortcutModifiers::ALT, key)),
            None => None,
        }
    }

    /// Function key (`F1..=F12`) with no modifiers.
    pub const fn fn_key(n: u8) -> Option<Self> {
        match ShortcutKey::fn_key(n) {
            Some(key) => Some(Self::new(ShortcutModifiers::NONE, key)),
            None => None,
        }
    }

    /// Standalone non-character key (such as `Escape`).
    pub const fn key(key: ShortcutKey) -> Self {
        Self::new(ShortcutModifiers::NONE, key)
    }

    /// Unmodified `Escape` chord.
    pub const fn escape() -> Self {
        Self::key(ShortcutKey::Escape)
    }

    /// Format this chord for menu labels and command palettes (`is_macos` picks `Cmd`/`Option`).
    pub fn format_label(self, is_macos: bool) -> String {
        let mut out = self.modifiers.format_prefix(is_macos);
        out.push_str(&self.key.format_name());
        out
    }
}

/// Priority scope for resolving shortcut bindings.
///
/// When a blocking modal is open, `Modal` outranks `Window` and `Application`;
/// otherwise `Window` outranks `Application`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ShortcutScope {
    #[default]
    Application,
    Window,
    Modal,
}

impl ShortcutScope {
    const fn priority(self) -> u8 {
        match self {
            Self::Application => 0,
            Self::Window => 1,
            Self::Modal => 2,
        }
    }
}

/// Application-defined command binding usable in [`ShortcutMap`] and menu discovery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutBinding {
    pub id: &'static str,
    pub label: &'static str,
    pub chord: ShortcutChord,
    pub alt_chord: Option<ShortcutChord>,
    pub scope: ShortcutScope,
    pub enabled: bool,
    pub allow_repeat: bool,
    pub allow_while_editing: bool,
    pub allow_in_modal: bool,
}

impl ShortcutBinding {
    pub const fn new(id: &'static str, label: &'static str, chord: ShortcutChord) -> Self {
        Self {
            id,
            label,
            chord,
            alt_chord: None,
            scope: ShortcutScope::Application,
            enabled: true,
            allow_repeat: false,
            allow_while_editing: false,
            allow_in_modal: false,
        }
    }

    pub const fn alt(mut self, alt_chord: ShortcutChord) -> Self {
        self.alt_chord = Some(alt_chord);
        self
    }

    pub const fn scope(mut self, scope: ShortcutScope) -> Self {
        self.scope = scope;
        self
    }

    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub const fn allow_repeat(mut self, allow: bool) -> Self {
        self.allow_repeat = allow;
        self
    }

    pub const fn allow_while_editing(mut self, allow: bool) -> Self {
        self.allow_while_editing = allow;
        self
    }

    pub const fn allow_in_modal(mut self, allow: bool) -> Self {
        self.allow_in_modal = allow;
        self
    }

    fn matches(&self, chord: ShortcutChord) -> bool {
        self.chord == chord || self.alt_chord == Some(chord)
    }
}

/// Window-local registry of semantic shortcut bindings with deterministic conflict resolution.
#[derive(Clone, Debug, Default)]
pub struct ShortcutMap {
    bindings: Vec<ShortcutBinding>,
}

impl ShortcutMap {
    pub const fn new() -> Self {
        Self {
            bindings: Vec::new(),
        }
    }

    /// Add or replace a binding with the same command `id`.
    pub fn bind(mut self, binding: ShortcutBinding) -> Self {
        if let Some(slot) = self.bindings.iter_mut().find(|b| b.id == binding.id) {
            *slot = binding;
        } else {
            self.bindings.push(binding);
        }
        self
    }

    /// Enable or disable a registered command without removing its discovery metadata.
    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> bool {
        if let Some(slot) = self.bindings.iter_mut().find(|b| b.id == id) {
            slot.enabled = enabled;
            true
        } else {
            false
        }
    }

    pub fn entries(&self) -> &[ShortcutBinding] {
        &self.bindings
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }

    /// Human-readable primary chord label for menus and command palettes.
    pub fn label_for(&self, id: &str, is_macos: bool) -> Option<String> {
        self.bindings
            .iter()
            .find(|b| b.id == id)
            .map(|b| b.chord.format_label(is_macos))
    }

    /// Resolve a pressed chord against active scope, modal state, editing state, and repeat state.
    pub fn resolve(
        &self,
        chord: ShortcutChord,
        modal_open: bool,
        editing: bool,
        repeat: bool,
    ) -> Option<&'static str> {
        let mut best: Option<(u8, &'static str)> = None;
        for b in &self.bindings {
            if !b.matches(chord) {
                continue;
            }
            if !b.enabled {
                continue;
            }
            if repeat && !b.allow_repeat {
                continue;
            }
            if editing && !b.allow_while_editing {
                continue;
            }
            if modal_open && b.scope != ShortcutScope::Modal && !b.allow_in_modal {
                continue;
            }
            let prio = b.scope.priority();
            if best.is_none_or(|(prev, _)| prio >= prev) {
                best = Some((prio, b.id));
            }
        }
        best.map(|(_, id)| id)
    }
}

const _: () = assert!(std::mem::size_of::<ShortcutChord>() <= 4);
