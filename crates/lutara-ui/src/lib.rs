//! Lutara widget builders, Taffy flex resolution, input dispatch, motion, and semantics.
#![forbid(unsafe_code)]

pub mod charts;
mod components_ext;
mod components_kit;
mod core;
mod pickers;
pub use charts::{
    AreaChart, BarChart, BarMode, BarOrientation, ChartLegend, ChartSeries, ChartSlice, ChartStyle,
    DEFAULT_CHART_PALETTE, DonutChart, FunnelChart, HeatmapChart, LineChart, RadarChart,
    RadialBarChart, Sparkline,
};
pub use components_ext::{
    ActionBar, AgentPlan, AlertDialog, AspectRatioContainer, Banner, Breadcrumb, Callout,
    CalloutTone, CircularProgress, ComboBox, ConfirmButton, ConfirmStage, CopyButton, Dialog,
    DockTool, Drawer, DrawerSide, EmptyState, FieldGroup, HoverCard, InputGroup, Kbd, KeyValue,
    MaskedInput, NumberInput, OtpInput, Pagination, PlanStep, PlanStepStatus, PropertyList,
    RangeSlider, Rating, ScrubInput, SearchInput, SectionHeader, Select, SettingsGroup, Sheet,
    SplitButton, StatCard, Stepper, Submenu, Tabs, TagInput, Thinking, ThinkingStatus, Toast,
    ToggleGroup, ToolDock, TraceSpan, TraceSpanKind, TraceSpanStatus, TraceWaterfall,
};
pub use components_kit::{
    ActivityTimeline, AutosaveIndicator, AutosaveState, AvatarGroup, AvatarItem, AvatarStatus,
    ButtonGroup, CitationSource, Citations, ContextMeter, ContextSegment, Countdown,
    CountdownStyle, CountdownUnit, FileCard, FileUpload, ImageCompare, InlineEdit, LoadingOverlay,
    Meter, MeterSegment, PasswordRule, PasswordStrength, SortableItem, SortableList, TimelineEntry,
    TimelineEntryState, ToolApproval, ToolRisk, UploadFile, UploadStatus,
};
pub use pickers::{Date, DateChange, DatePicker, DateRange, MultiSelect, SelectOption};
pub mod plot;
#[cfg(feature = "text")]
mod text;
pub(crate) mod ui;
pub mod workspace;

pub use lutara_core::{
    BackdropBlur, BadgeVariant, ButtonSize, ButtonStyle, ButtonVariant, CardStyle,
    ChromeCapabilities, CircularSliderStyle, Color, ColorSpace, ControlsSide, CursorIcon,
    CustomMaterial, EffectDiagnostic, EffectLimit, EffectOutcome, ExternalSurface, FillRule,
    FlutedGlass, Gradient, IconMotion, IconProvider, IconRegistry, IconStyle, Interaction,
    InteropStatus, LabelTone, LineCap, LiquidGlass, LiquidMotion, MAX_SVG_PATH_BYTES,
    MAX_VECTOR_OPS, Material, MultiGradient, Palette, Ramp, Rect, ResizeEdge, RgbaImage, Scene,
    ScrollbarStyle, ShaderSpec, ShaderUniforms, SliderStyle, Spacing, SpinnerVariant,
    SurfaceCapabilities, SurfaceFormat, SurfaceStyle, TabStyle, TextAlign, TextStyle, Theme,
    Typography, VectorIcon, VectorOp, VectorPaint, WindowAction, WindowChrome, WindowDecorations,
    WindowState, color, palette,
};
#[cfg(feature = "text")]
pub use text::TextEngine;
#[cfg(feature = "text")]
pub use ui::CustomPaint;
pub use ui::{
    Accordion, Action, Align, Avatar, Badge, Button, BytesHexSource, Card, CellAlign, CellContent,
    CellCoord, CellRange, CellTone, Checkbox, CircularSlider, CollectionItem, CollectionNavigation,
    CollectionStep, Column, Custom, CustomLayout, DataGrid, DataGridSource, Drawing, DrawingItem,
    DrawingTarget, Easing, EditableText, ElementId, GRID_CLIPBOARD_MAX_BYTES,
    GRID_CLIPBOARD_MAX_CELLS, GRID_MAX_SELECTION_RANGES, GridColumn, GridEvent, GridRowHeights,
    GridSemantic, GridStyle, HEX_CLIPBOARD_MAX_BYTES, HEX_MAX_READ_BYTES, HexEvent, HexHighlight,
    HexPane, HexSelection, HexSemantic, HexSource, HexStyle, HexView, Icon, IconKind, IconSource,
    Image, Input, Justify, Key, KeyState, Label, LayoutGroup, List, LoadingIndicator, MenuChange,
    MenuItem, MouseButton, MouseButtonEvent, NumericInput, Overlay, OverlayLayer, PasswordInput,
    PenPhase, PenPoint, PreeditState, ProgressBar, RadioChange, RadioGroup, RadioOption,
    RadioState, RichChange, RichDocument, RichTextEditor, Role, Row, RunStyle, ScrollArea,
    ScrollState, SemanticNode, SemanticTree, SemanticTreeNode, Separator, ShortcutBinding,
    ShortcutChord, ShortcutKey, ShortcutMap, ShortcutModifiers, ShortcutScope, SimpleGridSource,
    Skeleton, Slider, SliderState, SortDirection, Spinner, SplitPane, SplitState, Spring, Stack,
    Subject, Switch, Target, TextArea, TextChange, TextInput, TextRun, TouchGesture, TouchPhase,
    TouchPoint, Ui, Width,
};

#[doc(hidden)]
pub mod __platform {
    pub fn propose_dropped_file(
        ui: &mut crate::Ui,
        path: std::path::PathBuf,
    ) -> Option<crate::ElementId> {
        ui.propose_dropped_file(path)
    }

    pub fn ime_allowed(ui: &crate::Ui) -> bool {
        ui.ime_allowed()
    }

    pub fn is_editing_text(ui: &crate::Ui) -> bool {
        ui.is_editing_text()
    }

    pub fn handles_escape(ui: &crate::Ui) -> bool {
        ui.handles_escape()
    }

    pub fn has_escape_shortcut(ui: &crate::Ui) -> bool {
        ui.has_escape_shortcut()
    }

    pub fn dragging_slider(ui: &crate::Ui) -> bool {
        ui.dragging_slider()
    }

    pub fn is_pointer_dragging(ui: &crate::Ui) -> bool {
        ui.is_pointer_dragging()
    }

    pub fn is_ambient_motion_only(ui: &crate::Ui) -> bool {
        ui.is_ambient_motion_only()
    }

    pub fn hit_test(ui: &crate::Ui, x: i32, y: i32) -> bool {
        ui.hit(x, y).is_some()
    }

    pub fn cursor(ui: &crate::Ui) -> crate::CursorIcon {
        ui.cursor()
    }

    pub fn take_window_action(ui: &mut crate::Ui) -> Option<crate::WindowAction> {
        ui.take_window_action()
    }

    pub fn set_window_state(ui: &mut crate::Ui, state: crate::WindowState) -> bool {
        ui.set_window_state(state)
    }

    pub fn set_window_position(ui: &mut crate::Ui, pos: Option<[i32; 2]>) -> bool {
        ui.set_window_position(pos)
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
