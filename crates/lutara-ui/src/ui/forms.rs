//! Field policies. All three builders share TextInput editing and painting.
use super::{Role, TextInput};
use std::ops::RangeInclusive;

pub struct TextArea(pub(super) TextInput);
pub struct NumericInput(pub(super) TextInput);
pub struct PasswordInput(pub(super) TextInput);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Line,
    Area(u8),
    Password,
    Number { value: i32, min: i32, max: i32 },
}
impl Kind {
    pub fn role(self) -> Role {
        match self {
            Self::Line => Role::TextInput,
            Self::Password => Role::PasswordInput,
            Self::Area(_) => Role::TextArea,
            Self::Number { .. } => Role::NumericInput,
        }
    }
    pub fn extra_lines(self) -> i32 {
        if let Self::Area(n) = self {
            i32::from(n) - 1
        } else {
            0
        }
    }
}
impl TextArea {
    /// Multiline document with LF separators. At least two visible lines.
    pub fn new(
        key: &'static str,
        label: impl Into<String>,
        value: impl Into<String>,
        rows: u8,
    ) -> Self {
        let mut field = TextInput::new(key, label, "");
        let mut value = value.into();
        value.retain(|c| c == '\n' || super::text_input::single_line_char(c));
        field.field.value = value;
        field.field.kind = Kind::Area(rows.max(2));
        Self(field)
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;
        self
    }
    pub fn surface(mut self, surface: crate::SurfaceStyle) -> Self {
        self.0 = self.0.surface(surface);
        self
    }
    pub fn accent(mut self, layer: impl Into<lutara_core::Accent>) -> Self {
        self.0 = self.0.accent(layer);
        self
    }
    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.0 = self.0.prefix(text);
        self
    }
    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.0 = self.0.suffix(text);
        self
    }
    pub fn error(mut self, message: impl Into<String>) -> Self {
        self.0 = self.0.error(message);
        self
    }
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.0 = self.0.read_only(read_only);
        self
    }
}
impl PasswordInput {
    pub fn new(key: &'static str, label: impl Into<String>, value: impl Into<String>) -> Self {
        let mut field = TextInput::new(key, label, value);
        field.field.kind = Kind::Password;
        Self(field)
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;
        self
    }
    pub fn surface(mut self, surface: crate::SurfaceStyle) -> Self {
        self.0 = self.0.surface(surface);
        self
    }
    pub fn accent(mut self, layer: impl Into<lutara_core::Accent>) -> Self {
        self.0 = self.0.accent(layer);
        self
    }
    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.0 = self.0.prefix(text);
        self
    }
    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.0 = self.0.suffix(text);
        self
    }
    pub fn error(mut self, message: impl Into<String>) -> Self {
        self.0 = self.0.error(message);
        self
    }
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.0 = self.0.read_only(read_only);
        self
    }
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.0 = self.0.hide_label(hide);
        self
    }
    pub fn text_align(mut self, align: crate::TextAlign) -> Self {
        self.0 = self.0.text_align(align);
        self
    }
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.0 = self.0.placeholder(text);
        self
    }
}
impl NumericInput {
    /// The application keeps a draft separately from the committed integer.
    pub fn new(
        key: &'static str,
        label: impl Into<String>,
        value: i32,
        range: RangeInclusive<i32>,
    ) -> Self {
        let (min, max) = range.into_inner();
        let value = value.clamp(min, max);
        let mut field = TextInput::new(key, label, value.to_string());
        field.field.kind = Kind::Number { value, min, max };
        Self(field)
    }
    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        let draft = draft.into();
        assert!(valid_draft(&draft), "invalid integer draft");
        self.0.field.value = draft;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;
        self
    }
    pub fn surface(mut self, surface: crate::SurfaceStyle) -> Self {
        self.0 = self.0.surface(surface);
        self
    }
    pub fn accent(mut self, layer: impl Into<lutara_core::Accent>) -> Self {
        self.0 = self.0.accent(layer);
        self
    }
    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.0 = self.0.prefix(text);
        self
    }
    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.0 = self.0.suffix(text);
        self
    }
    pub fn error(mut self, message: impl Into<String>) -> Self {
        self.0 = self.0.error(message);
        self
    }
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.0 = self.0.read_only(read_only);
        self
    }
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.0 = self.0.hide_label(hide);
        self
    }
    pub fn text_align(mut self, align: crate::TextAlign) -> Self {
        self.0 = self.0.text_align(align);
        self
    }
}
pub(super) fn valid_draft(s: &str) -> bool {
    s.len() <= 11
        && s.strip_prefix('-')
            .unwrap_or(s)
            .bytes()
            .all(|c| c.is_ascii_digit())
}
