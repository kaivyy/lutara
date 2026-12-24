//! Beginner-friendly canonical component builders, completed catalog components,
//! and customizable compositions built strictly on Lutara's shared layout, overlay,
//! input, and semantics engine with zero external dependencies.

use crate::NumericInput;

/// Canonical beginner-friendly alias for [`NumericInput`].
pub type NumberInput = NumericInput;

/// Deterministic non-zero scope item key so repeated instances of composite builders
/// (`StatCard`, `Callout`, `TagInput`, `Banner`, `ActionBar`, `SectionHeader`, etc.)
/// never collide on internal child group scopes.
pub(crate) fn scope_item(scope: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in scope.as_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h.max(1)
}

// ============================================================================
// 1. Canonical Beginner-Friendly Named Builders (Zero Duplication)
// ============================================================================

mod agent;
mod feedback;
mod inputs;
mod nav;
mod overlays;
mod trace;

pub use agent::{AgentPlan, PlanStep, PlanStepStatus, Thinking, ThinkingStatus};
pub use feedback::{Banner, ConfirmButton, ConfirmStage, FieldGroup, KeyValue, SectionHeader};
pub use inputs::{
    ActionBar, Callout, CalloutTone, CopyButton, InputGroup, Kbd, Rating, TagInput, ToggleGroup,
};
pub use nav::{
    AlertDialog, Breadcrumb, Dialog, EmptyState, Pagination, PropertyList, SearchInput, Select,
    SettingsGroup, SplitButton, StatCard, Stepper, Tabs, Toast,
};
pub use overlays::{
    AspectRatioContainer, CircularProgress, ComboBox, Drawer, DrawerSide, HoverCard, MaskedInput,
    OtpInput, RangeSlider, Sheet, Submenu,
};
pub use trace::{
    DockTool, ScrubInput, ToolDock, TraceSpan, TraceSpanKind, TraceSpanStatus, TraceWaterfall,
};
