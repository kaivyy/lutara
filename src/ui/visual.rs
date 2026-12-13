//! Non-interactive content. Geometry and inspection use the same values as paint.
use super::{Column, Label, Role};
use crate::LabelTone;

/// A labelled group. The nested column supplies its scope, content and theme.
/// Use Column::spacing to override the default inset and gap.
pub struct Card {
    pub(super) gradient: Option<crate::Gradient>,
    pub(super) elevation: u8,
    pub(super) label: String,
    pub(super) content: Column,
}

impl Card {
    pub fn new(label: impl Into<String>, content: Column) -> Self {
        Self {
            gradient: None,
            elevation: 0,
            label: label.into(),
            content,
        }
    }
    pub fn gradient(mut self, fill: crate::Gradient) -> Self {
        self.gradient = Some(fill);
        self
    }
    /// Downward shadow softness, capped at 32 logical pixels. Zero is flat.
    pub fn elevation(mut self, pixels: u8) -> Self {
        self.elevation = pixels.min(32);
        self
    }
}

/// A compact status label. Use the accent for the primary state.
pub struct Badge {
    label: Label,
    width: u16,
    accent: bool,
}

impl Badge {
    pub fn new(key: &'static str, text: impl Into<String>) -> Self {
        Self {
            label: Label::themed(key, text).tone(LabelTone::Caption),
            width: 96,
            accent: false,
        }
    }

    /// Reserve a fixed width in logical pixels. Excess text clips.
    pub fn width(mut self, width: u16) -> Self {
        self.width = width;
        self
    }

    pub fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }

    pub(super) fn parts(self) -> (Label, Visual) {
        (
            self.label,
            Visual::Badge {
                width: self.width,
                accent: self.accent,
            },
        )
    }
}

/// Horizontal rule. Decorative unless given a meaningful boundary label.
pub struct Separator(pub(super) Label);

impl Separator {
    pub fn new(key: &'static str) -> Self {
        Self(Label::themed(key, ""))
    }

    pub fn labelled(key: &'static str, label: impl Into<String>) -> Self {
        Self(Label::themed(key, label))
    }
}

#[cfg_attr(
    not(any(feature = "cpu-headless", feature = "desktop-gpu")),
    allow(
        dead_code,
        reason = "paint parameters are consumed only by render profiles"
    )
)]
pub(super) enum Visual {
    Region(Role),
    Progress(u8),
    Skeleton(u16),
    Loading,
    Image(crate::RgbaImage),
    Avatar(Option<crate::RgbaImage>),
    Icon(IconKind),
    Card {
        gradient: Option<crate::Gradient>,
        elevation: u8,
        ancestor: Option<crate::Rect>,
    },
    Spinner(bool),
    Badge {
        width: u16,
        accent: bool,
    },
    Separator,
}

impl Visual {
    pub(super) fn role(&self) -> Role {
        match self {
            Self::Region(role) => *role,
            Self::Progress(_) => Role::ProgressBar,
            Self::Skeleton(_) => Role::Skeleton,
            Self::Loading => Role::LoadingIndicator,
            Self::Image(_) => Role::Image,
            Self::Avatar(_) => Role::Avatar,
            Self::Icon(_) => Role::Icon,
            Self::Card { .. } => Role::Card,
            Self::Spinner(_) => Role::Spinner,
            Self::Badge { .. } => Role::Badge,
            Self::Separator => Role::Separator,
        }
    }

    pub(super) fn size(&self, available: i32, line: i32) -> (i32, i32) {
        match self {
            Self::Progress(_) => (available, line + 16),
            Self::Skeleton(height) => (available, i32::from(*height)),
            Self::Loading | Self::Spinner(_) => (available, line.max(20)),
            Self::Image(image) => (image.width as i32, image.height as i32),
            Self::Avatar(_) => (available, line.max(Avatar::SIZE)),
            Self::Icon(_) => (available, line.max(18)),
            Self::Card { .. } | Self::Region(_) => unreachable!("uses group bounds"),
            Self::Badge { width, .. } => (available.min(i32::from(*width)), line + 4),
            Self::Separator => (available, 1),
        }
    }
}

/// Display caller pixels at their original logical size. The label is alternative text.
pub struct Image {
    pub(super) label: Label,
    pub(super) pixels: crate::RgbaImage,
}

impl Image {
    pub fn new(key: &'static str, alt: impl Into<String>, pixels: crate::RgbaImage) -> Self {
        Self {
            label: Label::themed(key, alt),
            pixels,
        }
    }
}

/// A square identity mark and its visible name.
pub struct Avatar {
    pub(super) label: Label,
    pub(super) image: Option<crate::RgbaImage>,
}

impl Avatar {
    pub const SIZE: i32 = 40;

    pub fn new(key: &'static str, name: impl Into<String>) -> Self {
        Self {
            label: Label::themed(key, name),
            image: None,
        }
    }

    /// Supply a 40 × 40 image. Omit it to display initials.
    pub fn image(mut self, image: crate::RgbaImage) -> std::io::Result<Self> {
        if image.dimensions() != (Self::SIZE as u32, Self::SIZE as u32) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "avatar requires 40 by 40 pixels",
            ));
        }
        self.image = Some(image);
        Ok(self)
    }

    #[cfg(any(test, feature = "cpu-headless", feature = "desktop-gpu"))]
    pub(super) fn initials(name: &str) -> String {
        let mut words = name
            .split_whitespace()
            .filter_map(|word| word.chars().next());
        let first = words.next().unwrap_or('?');
        std::iter::once(first)
            .chain(words.next_back())
            .map(|ch| ch.to_uppercase().next().unwrap_or(ch))
            .collect()
    }
}

/// Geometric symbols assembled from the same fills as the controls.
#[derive(Clone, Copy, Debug)]
pub enum IconKind {
    Grid,
    Folder,
}

/// A small symbol with an optional visible caption. An empty caption is decorative.
pub struct Icon {
    pub(super) label: Label,
    pub(super) kind: IconKind,
}

impl Icon {
    pub fn new(key: &'static str, caption: impl Into<String>, kind: IconKind) -> Self {
        Self {
            label: Label::themed(key, caption),
            kind,
        }
    }
}

/// Determinate progress. The label, bar and readout share one committed percent.
pub struct ProgressBar {
    pub(super) label: Label,
    pub(super) percent: u8,
}

impl ProgressBar {
    /// Clamp the app's integer percentage to 0..=100.
    pub fn new(key: &'static str, label: impl Into<String>, percent: i32) -> Self {
        Self {
            label: Label::themed(key, label),
            percent: percent.clamp(0, 100) as u8,
        }
    }
}

/// A static block reserving space for pending content. Decorative by default.
pub struct Skeleton {
    pub(super) label: Label,
    pub(super) height: u16,
}

impl Skeleton {
    pub fn new(key: &'static str, height: u16) -> Self {
        Self {
            label: Label::themed(key, ""),
            height,
        }
    }

    /// Describe pending content when no separate status is present.
    pub fn labelled(key: &'static str, label: impl Into<String>, height: u16) -> Self {
        Self {
            label: Label::themed(key, label),
            height,
        }
    }
}

/// Static status with three dots. Remove it when the operation completes.
pub struct LoadingIndicator(pub(super) Label);

impl LoadingIndicator {
    pub fn new(key: &'static str, label: impl Into<String>) -> Self {
        Self(Label::themed(key, label).tone(LabelTone::Muted))
    }
}
