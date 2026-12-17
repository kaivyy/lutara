//! Non-interactive content. Geometry and inspection use the same values as paint.
use std::sync::Arc;

use super::{Column, Label, Role};
use crate::{BadgeVariant, CardStyle, IconProvider, IconStyle, LabelTone, VectorIcon};

#[cfg_attr(not(feature = "text"), allow(dead_code, reason = "paint only"))]
pub(super) enum Fill {
    Gradient(crate::Gradient),
    Ramp(crate::MultiGradient),
    Frosted,
    Blur(crate::BackdropBlur),
    Liquid(crate::LiquidGlass),
    Fluted(crate::FlutedGlass),
    Custom(Box<lutara_core::CustomMaterial>),
    External(Box<lutara_core::ExternalSurface>),
}

/// A labelled group. The nested column supplies its scope, content and theme.
/// Use Column::spacing to override the default inset and gap.
pub struct Card {
    pub(super) accents: Option<Box<super::accents::Accents>>,
    pub(super) fill: Option<Fill>,
    pub(super) elevation: u8,
    pub(super) foreground_blur: u8,
    pub(super) style: CardStyle,
    pub(super) label: String,
    pub(super) content: Column,
}

impl Card {
    pub fn new(label: impl Into<String>, content: Column) -> Self {
        Self {
            fill: None,
            accents: None,
            elevation: 0,
            foreground_blur: 0,
            style: CardStyle::default(),
            label: label.into(),
            content,
        }
    }
    /// Construct a card with a visible heading label above the caller's content column.
    pub fn titled(scope: &'static str, title: impl Into<String>, content: Column) -> Self {
        let heading = title.into();
        let wrapper = Column::nested(scope)
            .spacing(16, 10)
            .label(Label::themed("card_title", heading.clone()).tone(LabelTone::Subheading))
            .column(content);
        Self::new(heading, wrapper)
    }
    /// Replace the card's accessible label at any time.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
    /// Filter this card and its mounted children as an isolated foreground blur layer,
    /// capped at 32 logical pixels. Zero disables foreground blur.
    pub fn foreground_blur(mut self, radius: u8) -> Self {
        self.foreground_blur = radius.min(32);
        self
    }
    /// Apply local surface, border, radius, padding, or elevation overrides.
    pub fn style(mut self, style: CardStyle) -> Self {
        self.style = style;
        self
    }
    /// Apply shared [`crate::SurfaceStyle`] overrides to this card.
    pub fn surface(mut self, surface: crate::SurfaceStyle) -> Self {
        if let Some(fill) = surface.fill {
            self.style.fill = Some(fill);
        }
        if let Some(border) = surface.border {
            self.style.border = Some(border);
        }
        if let Some(bw) = surface.border_width {
            self.style.border_width = Some(bw);
        }
        if let Some(radius) = surface.radius {
            self.style.radius = Some(radius);
        }
        if let Some(elev) = surface.elevation {
            self.style.elevation = Some(elev);
            self.elevation = elev;
        }
        if let Some(sc) = surface.shadow_color {
            self.style.shadow_color = Some(sc);
        }
        if let Some(so) = surface.shadow_offset {
            self.style.shadow_offset = Some(so);
        }
        self
    }
    pub fn gradient(mut self, fill: crate::Gradient) -> Self {
        self.fill = Some(Fill::Gradient(fill));
        self
    }
    pub fn multi_gradient(mut self, fill: crate::MultiGradient) -> Self {
        self.fill = Some(Fill::Ramp(fill));
        self
    }
    /// Use the resolved theme background as a translucent tint.
    pub fn frosted(mut self) -> Self {
        self.fill = Some(Fill::Frosted);
        self
    }
    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.fill = Some(Fill::Blur(blur));
        self
    }
    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.fill = Some(Fill::Liquid(glass));
        self
    }
    pub fn fluted_glass(mut self, glass: crate::FlutedGlass) -> Self {
        self.fill = Some(Fill::Fluted(glass));
        self
    }
    /// Render a bounded custom WGSL fragment material (with deterministic CPU fallback) as this card's fill.
    pub fn custom_material(mut self, material: lutara_core::CustomMaterial) -> Self {
        self.fill = Some(Fill::Custom(Box::new(material)));
        self
    }
    /// Composite a capability-checked external engine surface inside this card's bounds.
    pub fn external_surface(mut self, surface: lutara_core::ExternalSurface) -> Self {
        self.fill = Some(Fill::External(Box::new(surface)));
        self
    }
    /// Downward shadow softness, capped at 32 logical pixels. Zero is flat.
    pub fn elevation(mut self, pixels: u8) -> Self {
        self.elevation = pixels.min(32);
        self
    }
}

/// A compact status label. Use variants for semantic status or accent emphasis.
pub struct Badge {
    label: Label,
    width: Option<u16>,
    fallback_width: u16,
    variant: BadgeVariant,
    fill: Option<crate::Color>,
    foreground: Option<crate::Color>,
    border: Option<crate::Color>,
    border_width: Option<u8>,
    radius: Option<u8>,
    shadow: Option<u8>,
    shadow_color: Option<crate::Color>,
    shadow_offset: Option<(i8, i8)>,
    blur: Option<crate::BackdropBlur>,
    glass: Option<crate::LiquidGlass>,
}

impl Badge {
    pub fn new(key: &'static str, text: impl Into<String>) -> Self {
        let text: String = text.into();
        let fallback_width = (text.chars().count() as u16)
            .saturating_mul(8)
            .saturating_add(20)
            .clamp(38, 360);
        Self {
            label: Label::themed(key, text).tone(LabelTone::Caption),
            width: None,
            fallback_width,
            variant: BadgeVariant::Neutral,
            fill: None,
            foreground: None,
            border: None,
            border_width: None,
            radius: None,
            shadow: None,
            shadow_color: None,
            shadow_offset: None,
            blur: None,
            glass: None,
        }
    }

    /// Replace the visible text on this badge and recompute its fallback width.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        let text: String = text.into();
        self.fallback_width = (text.chars().count() as u16)
            .saturating_mul(8)
            .saturating_add(20)
            .clamp(38, 360);
        self.label = self.label.text(text);
        self
    }

    /// Override the text style (font, size, color, weight) on this badge.
    pub fn text_style(mut self, style: crate::TextStyle) -> Self {
        self.label = self.label.text_style(style);
        self
    }

    /// Reserve a fixed width in logical pixels. Excess text clips.
    pub fn width(mut self, width: u16) -> Self {
        self.width = Some(width);
        self
    }

    pub fn accent(mut self, accent: bool) -> Self {
        self.variant = if accent {
            BadgeVariant::Accent
        } else {
            BadgeVariant::Neutral
        };
        self
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Override the badge background fill color.
    pub fn fill(mut self, color: crate::Color) -> Self {
        self.fill = Some(color);
        self
    }

    /// Override the badge text ink color.
    pub fn foreground(mut self, color: crate::Color) -> Self {
        self.foreground = Some(color);
        self
    }

    /// Override the badge hairline border color (also applies over `backdrop` / `liquid_glass`).
    pub fn border(mut self, color: crate::Color) -> Self {
        self.border = Some(color);
        self
    }

    /// Override the badge border stroke thickness in logical pixels (`1..=6`).
    pub fn border_width(mut self, pixels: u8) -> Self {
        self.border_width = Some(pixels.clamp(1, 6));
        self
    }

    /// Override the badge corner radius in logical pixels (defaults to full pill).
    pub fn radius(mut self, pixels: u8) -> Self {
        self.radius = Some(pixels);
        self
    }

    /// Add an optional drop-shadow softness (`0` disables, `1..=32` logical pixels).
    pub fn shadow(mut self, pixels: u8) -> Self {
        self.shadow = Some(pixels.min(32));
        self
    }

    /// Override the badge drop-shadow RGBA tint color.
    pub fn shadow_color(mut self, color: crate::Color) -> Self {
        self.shadow_color = Some(color);
        self
    }

    /// Override the badge drop-shadow `(dx, dy)` offset in logical pixels (`-32..=32`).
    pub fn shadow_offset(mut self, dx: i8, dy: i8) -> Self {
        self.shadow_offset = Some((dx.clamp(-32, 32), dy.clamp(-32, 32)));
        self
    }

    /// Render this badge with a plain frosted [`crate::BackdropBlur`] surface (no refraction).
    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.blur = Some(blur);
        self.glass = None;
        self
    }

    /// Render this badge as a real optical [`crate::LiquidGlass`] pill/chip.
    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.glass = Some(glass);
        self.blur = None;
        self
    }

    pub(super) fn parts(self) -> (Label, Visual) {
        (
            self.label,
            Visual::Badge {
                width: self.width,
                fallback_width: self.fallback_width,
                variant: self.variant,
                fill: self.fill,
                foreground: self.foreground,
                border: self.border,
                border_width: self.border_width.unwrap_or(1),
                radius: self.radius,
                shadow: self.shadow,
                shadow_color: self.shadow_color,
                shadow_offset: self.shadow_offset,
                blur: self.blur,
                glass: self.glass,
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
    not(feature = "text"),
    allow(
        dead_code,
        reason = "paint parameters are consumed only by render profiles"
    )
)]
pub(super) enum Visual {
    Region(Role),
    Progress {
        percent: u8,
        fill: Option<crate::Color>,
        track: Option<crate::Color>,
        radius: Option<u8>,
    },
    RingProgress {
        percent: u8,
        size: u16,
        thickness: u8,
        fill: Option<crate::Color>,
        track: Option<crate::Color>,
        show_percent: bool,
    },
    Skeleton(u16),
    Loading,
    Image(crate::RgbaImage),
    Avatar(Option<crate::RgbaImage>),
    Icon(IconSource),
    Card {
        accents: Option<Box<super::accents::Accents>>,
        fill: Option<Fill>,
        elevation: u8,
        foreground_blur: u8,
        style: CardStyle,
        ancestor: Option<crate::Rect>,
    },
    Spinner(bool),
    Badge {
        width: Option<u16>,
        fallback_width: u16,
        variant: BadgeVariant,
        fill: Option<crate::Color>,
        foreground: Option<crate::Color>,
        border: Option<crate::Color>,
        border_width: u8,
        radius: Option<u8>,
        shadow: Option<u8>,
        shadow_color: Option<crate::Color>,
        shadow_offset: Option<(i8, i8)>,
        blur: Option<crate::BackdropBlur>,
        glass: Option<crate::LiquidGlass>,
    },
    Separator,
}

impl Visual {
    pub(super) fn role(&self) -> Role {
        match self {
            Self::Region(role) => *role,
            Self::Progress { .. } | Self::RingProgress { .. } => Role::ProgressBar,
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
            Self::Progress { .. } => (available, line + 16),
            Self::RingProgress { size, .. } => {
                let d = i32::from(*size);
                (available.min(d), d)
            }
            Self::Skeleton(height) => (available, i32::from(*height)),
            Self::Loading | Self::Spinner(_) => (available, line.max(20)),
            Self::Image(image) => {
                let (w, h) = image.dimensions();
                (w as i32, h as i32)
            }
            Self::Avatar(_) => (available, line.max(Avatar::SIZE)),
            Self::Icon(source) => {
                let side = source.preferred_size(18);
                (available, line.max(side))
            }
            Self::Card { .. } | Self::Region(_) => unreachable!("uses group bounds"),
            Self::Badge {
                width,
                fallback_width,
                ..
            } => {
                let w = match width {
                    Some(explicit) => available.min(i32::from(*explicit)),
                    None => available.min(i32::from(*fallback_width).max(available)),
                };
                (w, line + 4)
            }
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

    #[cfg(any(test, feature = "text"))]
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

/// Geometric vector icons rasterized from analytic signed-distance strokes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconKind {
    Grid,
    Folder,
    File,
    Layers,
    Sliders,
    Cube,
    Nodes,
    Search,
    Eye,
    EyeOff,
    Lock,
    Unlock,
    Play,
    Pause,
    Plus,
    Minus,
    Close,
    Check,
    ChevronDown,
    ChevronRight,
    ChevronLeft,
    ChevronUp,
    Reset,
    Move,
    Rotate,
    Scale,
    Magnet,
    Spark,
    Star,
    StarOutline,
    Copy,
    Info,
    CheckCircle,
    AlertTriangle,
    AlertCircle,
    Calendar,
    Trash,
    Settings,
    Sun,
    Moon,
    Bell,
    User,
    Home,
    ArrowLeft,
    ArrowRight,
    MoreHorizontal,
    ExternalLink,
}

/// Universal icon source supporting built-in geometric symbols, application-owned
/// vector paths (including external icon providers), or caller RGBA bitmaps.
#[derive(Clone, Debug)]
pub enum IconSource {
    Builtin(IconKind),
    BuiltinStyled(IconKind, IconStyle),
    Vector(Arc<VectorIcon>, IconStyle),
    Image(crate::RgbaImage),
}

impl IconSource {
    pub fn vector(icon: impl Into<Arc<VectorIcon>>) -> Self {
        Self::Vector(icon.into(), IconStyle::default())
    }

    pub fn from_provider(provider: &dyn IconProvider, name: &str) -> Option<Self> {
        provider.resolve(name).map(Self::vector)
    }

    pub fn with_style(self, style: IconStyle) -> Self {
        match self {
            Self::Builtin(kind) | Self::BuiltinStyled(kind, _) => Self::BuiltinStyled(kind, style),
            Self::Vector(icon, _) => Self::Vector(icon, style),
            other => other,
        }
    }

    fn style_mut(&mut self) -> Option<&mut IconStyle> {
        if let Self::Builtin(kind) = *self {
            *self = Self::BuiltinStyled(kind, IconStyle::default());
        }
        match self {
            Self::BuiltinStyled(_, style) | Self::Vector(_, style) => Some(style),
            _ => None,
        }
    }

    pub(super) fn preferred_size(&self, default: i32) -> i32 {
        match self {
            Self::Builtin(_) => default,
            Self::BuiltinStyled(_, style) | Self::Vector(_, style) => {
                if style.size > 0 {
                    i32::from(style.size)
                } else {
                    default
                }
            }
            Self::Image(img) => {
                let (w, h) = img.dimensions();
                (w.max(h) as i32).max(1)
            }
        }
    }
}

impl From<IconKind> for IconSource {
    fn from(kind: IconKind) -> Self {
        Self::Builtin(kind)
    }
}

impl From<VectorIcon> for IconSource {
    fn from(icon: VectorIcon) -> Self {
        Self::vector(icon)
    }
}

impl From<Arc<VectorIcon>> for IconSource {
    fn from(icon: Arc<VectorIcon>) -> Self {
        Self::vector(icon)
    }
}

/// A small symbol with an optional visible caption. An empty caption is decorative.
pub struct Icon {
    pub(super) label: Label,
    pub(super) source: IconSource,
}

impl Icon {
    pub fn new(key: &'static str, caption: impl Into<String>, kind: IconKind) -> Self {
        Self {
            label: Label::themed(key, caption),
            source: IconSource::Builtin(kind),
        }
    }

    /// Construct an icon from an application-owned [`VectorIcon`].
    pub fn vector(
        key: &'static str,
        caption: impl Into<String>,
        icon: impl Into<Arc<VectorIcon>>,
    ) -> Self {
        Self {
            label: Label::themed(key, caption),
            source: IconSource::vector(icon),
        }
    }

    /// Resolve an icon by name from any application-owned [`IconProvider`].
    pub fn from_provider(
        key: &'static str,
        caption: impl Into<String>,
        provider: &dyn IconProvider,
        name: &str,
    ) -> Option<Self> {
        let icon = provider.resolve(name)?;
        Some(Self::vector(key, caption, icon))
    }

    /// Construct an icon from any [`IconSource`] (built-in, styled built-in, custom vector, or bitmap).
    pub fn from_source(key: &'static str, caption: impl Into<String>, source: IconSource) -> Self {
        Self {
            label: Label::themed(key, caption),
            source,
        }
    }

    /// Construct an icon from a caller-provided RGBA bitmap.
    pub fn image(key: &'static str, caption: impl Into<String>, image: crate::RgbaImage) -> Self {
        Self {
            label: Label::themed(key, caption),
            source: IconSource::Image(image),
        }
    }

    /// Apply per-instance size, color, stroke-width, rotation, or scale overrides.
    pub fn style(mut self, style: IconStyle) -> Self {
        self.source = self.source.with_style(style);
        self
    }

    pub fn size(mut self, pixels: u16) -> Self {
        if let Some(style) = self.source.style_mut() {
            style.size = pixels;
        }
        self
    }

    pub fn color(mut self, color: crate::Color) -> Self {
        if let Some(style) = self.source.style_mut() {
            style.color = Some(color);
        }
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        if let Some(style) = self.source.style_mut() {
            *style = style.stroke_width(width);
        }
        self
    }

    pub fn rotation(mut self, degrees: f32) -> Self {
        if let Some(style) = self.source.style_mut() {
            *style = style.rotation(degrees);
        }
        self
    }
}

/// Determinate progress. The label, bar and readout share one committed percent.
pub struct ProgressBar {
    pub(super) label: Label,
    pub(super) percent: u8,
    pub(super) fill: Option<crate::Color>,
    pub(super) track: Option<crate::Color>,
    pub(super) radius: Option<u8>,
}

impl ProgressBar {
    /// Clamp the app's integer percentage to 0..=100.
    pub fn new(key: &'static str, label: impl Into<String>, percent: i32) -> Self {
        Self {
            label: Label::themed(key, label),
            percent: percent.clamp(0, 100) as u8,
            fill: None,
            track: None,
            radius: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = self.label.text(label);
        self
    }

    pub fn text_style(mut self, style: crate::TextStyle) -> Self {
        self.label = self.label.text_style(style);
        self
    }

    /// Override the filled progress bar color.
    pub fn fill(mut self, color: crate::Color) -> Self {
        self.fill = Some(color);
        self
    }

    /// Override the background track color.
    pub fn track(mut self, color: crate::Color) -> Self {
        self.track = Some(color);
        self
    }

    /// Override the bar corner radius in logical pixels (default `3`).
    pub fn radius(mut self, pixels: u8) -> Self {
        self.radius = Some(pixels);
        self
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
