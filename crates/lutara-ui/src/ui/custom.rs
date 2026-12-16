//! Headless interaction, accessibility, and custom-painted component primitive.
//!
//! Enables applications to build arbitrary bespoke widgets (rotary knobs, color
//! wheels, custom traffic-light buttons, radial dials, custom status indicators,
//! tactile meters, custom cards) using ONLY Lutara's public APIs while retaining
//! first-class Taffy layout, hover/press/focus state, keyboard & pointer dispatch,
//! cursor feedback, semantic inspection, and AccessKit accessibility.
use super::{Label, Role};
use crate::{CursorIcon, SurfaceStyle, TextStyle};

#[cfg(feature = "text")]
use std::io;

#[cfg(feature = "text")]
use crate::{Interaction, Rect, Scene, TextEngine, Theme};

/// Drawing context passed to a [`Custom`] component's paint callback.
#[cfg(feature = "text")]
pub struct CustomPaint<'a> {
    pub scene: &'a mut Scene,
    pub text: &'a mut TextEngine,
    pub bounds: Rect,
    pub clip: Rect,
    pub theme: Theme,
    pub state: Interaction,
    pub disabled: bool,
    pub selected: Option<bool>,
    pub checked: Option<bool>,
    pub label: &'a str,
    pub value: Option<&'a str>,
    pub surface: SurfaceStyle,
}

#[cfg(feature = "text")]
pub(super) type CustomPainter = Box<dyn Fn(&mut CustomPaint<'_>) -> io::Result<()>>;

/// A headless or custom-painted interactive widget with full layout, input,
/// focus, cursor, and semantic participation.
pub struct Custom {
    pub(super) label: Label,
    pub(super) role: Role,
    pub(super) width: u16,
    pub(super) height: u16,
    pub(super) value: Option<String>,
    pub(super) checked: Option<bool>,
    pub(super) selected: Option<bool>,
    pub(super) disabled: bool,
    pub(super) focusable: bool,
    pub(super) actionable: bool,
    pub(super) sensitive: bool,
    pub(super) cursor: Option<CursorIcon>,
    pub(super) surface: SurfaceStyle,
    #[cfg(feature = "text")]
    pub(super) painter: Option<CustomPainter>,
}

impl Custom {
    /// Create a new custom interactive component with default `Role::Custom`,
    /// natural size `48×32`, focusable and actionable enabled.
    pub fn new(key: &'static str, label: impl Into<String>) -> Self {
        Self {
            label: Label::themed(key, label),
            role: Role::Custom,
            width: 48,
            height: 32,
            value: None,
            checked: None,
            selected: None,
            disabled: false,
            focusable: true,
            actionable: true,
            sensitive: false,
            cursor: None,
            surface: SurfaceStyle::default(),
            #[cfg(feature = "text")]
            painter: None,
        }
    }

    /// Create a passive (non-focusable, non-actionable) custom visual widget.
    pub fn graphic(key: &'static str, label: impl Into<String>, width: u16, height: u16) -> Self {
        Self::new(key, label)
            .size(width, height)
            .focusable(false)
            .actionable(false)
    }

    /// Override the semantic role exposed to agents and assistive technology
    /// (for example `Role::Button`, `Role::Switch`, `Role::Slider`, or `Role::Custom`).
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// Natural intrinsic size `(width, height)` in logical pixels.
    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.width = width.max(1);
        self.height = height.max(1);
        self
    }

    /// Expose a semantic string value (for example `"74%"`, `"-6.0 dB"`, `"#FF8800"`).
    /// Redacted automatically when [`Self::sensitive`] is enabled.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Expose a checked/toggled boolean semantic state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Expose a selected boolean semantic state.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Control whether Tab traversal and focus actions can focus this component.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Control whether pointer click and Space/Enter activate this component.
    pub fn actionable(mut self, actionable: bool) -> Self {
        self.actionable = actionable;
        self
    }

    /// Redact [`Self::value`] from semantic snapshots and accessibility trees.
    pub fn sensitive(mut self, sensitive: bool) -> Self {
        self.sensitive = sensitive;
        self
    }

    /// Override the cursor icon displayed while hovering this component.
    pub fn cursor(mut self, cursor: CursorIcon) -> Self {
        self.cursor = Some(cursor);
        self
    }

    #[cfg_attr(
        feature = "text",
        doc = "Optional shared surface style tokens forwarded into [`CustomPaint::surface`] and used by the default headless fallback painter."
    )]
    #[cfg_attr(
        not(feature = "text"),
        doc = "Optional shared surface style tokens forwarded into `CustomPaint::surface` (available when the `text` feature is enabled) and used by the default headless fallback painter."
    )]
    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = surface;
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.label = self.label.text_style(style);
        self
    }

    /// Attach a custom painting callback using Lutara's public [`Scene`] and [`TextEngine`] APIs.
    #[cfg(feature = "text")]
    pub fn paint(
        mut self,
        painter: impl Fn(&mut CustomPaint<'_>) -> io::Result<()> + 'static,
    ) -> Self {
        self.painter = Some(Box::new(painter));
        self
    }

    pub(super) fn into_node(self) -> (Role, Label, CustomNode, bool) {
        let cursor = self.cursor.unwrap_or(if self.actionable {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        });
        let node = CustomNode {
            width: self.width,
            height: self.height,
            value: self.value,
            checked: self.checked,
            selected: self.selected,
            focusable: self.focusable,
            actionable: self.actionable,
            sensitive: self.sensitive,
            cursor,
            surface: self.surface,
            #[cfg(feature = "text")]
            painter: self.painter,
        };
        (self.role, self.label, node, self.disabled)
    }
}

pub(super) struct CustomNode {
    pub(super) width: u16,
    pub(super) height: u16,
    pub(super) value: Option<String>,
    pub(super) checked: Option<bool>,
    pub(super) selected: Option<bool>,
    pub(super) focusable: bool,
    pub(super) actionable: bool,
    pub(super) sensitive: bool,
    pub(super) cursor: CursorIcon,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(super) surface: SurfaceStyle,
    #[cfg(feature = "text")]
    pub(super) painter: Option<CustomPainter>,
}
