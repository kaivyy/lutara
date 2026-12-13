//! Lutara widget builders, Taffy flex resolution, input dispatch, motion, and semantics.
#![forbid(unsafe_code)]

mod core;
#[cfg(feature = "text")]
mod text;
pub(crate) mod ui;

pub use lutara_core::{
    BackdropBlur, BadgeVariant, ButtonSize, ButtonStyle, ButtonVariant, CardStyle, Color,
    EffectDiagnostic, EffectLimit, EffectOutcome, FlutedGlass, Gradient, LabelTone, LiquidGlass,
    Material, MultiGradient, Palette, Ramp, Rect, RgbaImage, Scene, Spacing, TextStyle, Theme,
    Typography,
};
#[cfg(feature = "text")]
pub use text::TextEngine;
pub use ui::{
    Accordion, Action, Align, Avatar, Badge, Button, Card, Checkbox, CollectionItem,
    CollectionNavigation, CollectionStep, Column, Easing, EditableText, ElementId, Icon, IconKind,
    Image, Input, Justify, Key, KeyState, Label, LayoutGroup, List, LoadingIndicator, MenuChange,
    MenuItem, NumericInput, Overlay, OverlayLayer, PasswordInput, PreeditState, ProgressBar,
    RadioChange, RadioGroup, RadioOption, RadioState, Role, Row, ScrollArea, ScrollState,
    SemanticNode, SemanticTree, SemanticTreeNode, Separator, Skeleton, Slider, SliderState,
    Spinner, SplitPane, SplitState, Spring, Switch, Target, TextArea, TextChange, TextInput, Ui,
    Width,
};

#[doc(hidden)]
pub mod __platform {
    pub fn ime_allowed(ui: &crate::Ui) -> bool {
        ui.ime_allowed()
    }

    pub fn is_editing_text(ui: &crate::Ui) -> bool {
        ui.is_editing_text()
    }

    pub fn handles_escape(ui: &crate::Ui) -> bool {
        ui.handles_escape()
    }

    pub fn dragging_slider(ui: &crate::Ui) -> bool {
        ui.dragging_slider()
    }

    #[cfg(feature = "text")]
    pub fn refresh_motion(ui: &crate::Ui, scene: &mut crate::Scene) -> bool {
        ui.refresh_motion(scene)
    }

    #[cfg(feature = "text")]
    pub fn text_mask_usage(text: &crate::TextEngine) -> (usize, usize) {
        text.mask_usage()
    }

    #[cfg(feature = "text")]
    pub const fn text_mask_limits() -> (usize, usize) {
        (crate::text::MASK_ENTRIES, crate::text::MASK_BYTES)
    }
}
