//! General-purpose, fully customizable reusable kit components built strictly
//! on Lutara's shared layout, custom paint, overlay, input, and semantics engine
//! with zero external dependencies and zero background timers.

use crate::{Card, CardStyle, SurfaceStyle, VectorIcon};

pub(super) fn apply_card_surface(
    mut card: Card,
    style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
) -> Card {
    if let Some(st) = style {
        card = card.style(st);
    }
    if let Some(glass) = glass {
        card = card.liquid_glass(glass);
    } else if let Some(blur) = blur {
        card = card.backdrop(blur);
    }
    if let Some(sf) = surface {
        card = card.surface(sf);
    }
    card
}

pub(super) fn edit_pencil_icon() -> VectorIcon {
    VectorIcon::new(24.0, 24.0)
        .stroke(1.9)
        .move_to(16.5, 3.5)
        .line_to(20.5, 7.5)
        .line_to(8.0, 20.0)
        .line_to(3.0, 21.0)
        .line_to(4.0, 16.0)
        .close()
}

pub(super) const CITATION_KEYS: [&str; 16] = [
    "c0", "c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9", "c10", "c11", "c12", "c13", "c14",
    "c15",
];

mod files;
mod media;
mod meters;
mod workflow;

pub use files::{
    AutosaveIndicator, AutosaveState, FileCard, FileUpload, LoadingOverlay, SortableItem,
    SortableList, UploadFile, UploadStatus,
};
pub use media::{
    ActivityTimeline, Countdown, CountdownStyle, CountdownUnit, ImageCompare, TimelineEntry,
    TimelineEntryState,
};
pub use meters::{
    AvatarGroup, AvatarItem, AvatarStatus, ContextMeter, ContextSegment, InlineEdit, Meter,
    MeterSegment,
};
pub use workflow::{
    ButtonGroup, CitationSource, Citations, PasswordRule, PasswordStrength, ToolApproval, ToolRisk,
};
