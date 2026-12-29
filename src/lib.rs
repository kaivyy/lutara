//! The Lutara UI and ordered 2D scene foundation.
#![forbid(unsafe_code)]
#[cfg(feature = "viewport-3d")]
pub use lutara_core::viewport;
pub use lutara_core::{Filter, ImageFit};
#[cfg(feature = "editor")]
pub use lutara_editor as editor;
#[cfg(feature = "visualization")]
pub use lutara_render_cpu::canvas::*;
pub use lutara_ui::plot;
pub use lutara_ui::workspace;
pub use lutara_ui::{
    ActionBar, ActivityTimeline, AgentPlan, AlertDialog, AreaChart, AspectRatioContainer,
    AutosaveIndicator, AutosaveState, AvatarGroup, AvatarItem, AvatarStatus, Banner, BarChart,
    BarMode, BarOrientation, Breadcrumb, ButtonGroup, Callout, CalloutTone, ChartLegend,
    ChartSeries, ChartSlice, ChartStyle, CircularProgress, CitationSource, Citations, ComboBox,
    ConfirmButton, ConfirmStage, ContextMeter, ContextSegment, CopyButton, Countdown,
    CountdownStyle, CountdownUnit, DEFAULT_CHART_PALETTE, Date, DateChange, DatePicker, DateRange,
    Dialog, DockTool, DonutChart, Drawer, DrawerSide, EmptyState, FieldGroup, FileCard, FileUpload,
    FunnelChart, HeatmapChart, HoverCard, ImageCompare, InlineEdit, InputGroup, Kbd, KeyValue,
    LineChart, LoadingOverlay, MaskedInput, Meter, MeterSegment, MultiSelect, NumberInput,
    OtpInput, Pagination, PasswordRule, PasswordStrength, PlanStep, PlanStepStatus, PropertyList,
    RadarChart, RadialBarChart, RangeSlider, Rating, ScrubInput, SearchInput, SectionHeader,
    Select, SelectOption, SettingsGroup, Sheet, SortableItem, SortableList, Sparkline, SplitButton,
    StatCard, Stepper, Submenu, Tabs, TagInput, Thinking, ThinkingStatus, TimelineEntry,
    TimelineEntryState, Toast, ToggleGroup, ToolApproval, ToolDock, ToolRisk, TraceSpan,
    TraceSpanKind, TraceSpanStatus, TraceWaterfall, UploadFile, UploadStatus,
};
#[cfg(feature = "visualization")]
pub mod visual;

// Allow qualification tests to import the same shared fixtures as examples.
#[cfg(test)]
extern crate self as lutara;

#[cfg(all(
    feature = "desktop-gpu",
    not(any(target_os = "linux", target_os = "windows"))
))]
compile_error!("The desktop-gpu profile is approved for Linux and Windows only.");
#[cfg(all(
    feature = "desktop-cpu",
    not(any(target_os = "linux", target_os = "windows"))
))]
compile_error!("The desktop-cpu profile is approved for Linux and Windows only.");
#[cfg(all(
    feature = "accessibility",
    not(any(target_os = "linux", target_os = "windows"))
))]
compile_error!("The accessibility profile is approved for Linux and Windows only.");

pub use lutara_core::{
    Accent, ActivityKind, BackdropBlur, BadgeVariant, ButtonSize, ButtonStyle, ButtonVariant,
    CardStyle, ChromeCapabilities, CircularSliderStyle, Color, ColorSpace, ControlsSide,
    CursorIcon, CustomMaterial, EffectDiagnostic, EffectLimit, EffectOutcome, Electric,
    ExternalSurface, FillRule, FlutedGlass, Glow, Gradient, IconMotion, IconProvider, IconRegistry,
    IconStyle, Interaction, InteropStatus, LabelTone, LifecycleAction, LifecyclePolicy, Light,
    LineCap, LiquidGlass, LiquidMotion, MAX_SPATIAL_GROUPS, MAX_SVG_PATH_BYTES, MAX_VECTOR_OPS,
    Material, MemoryDomainSnapshot, Mesh, MultiGradient, Palette, Ramp, Rect, ResizeEdge,
    ResourceLifecycle, RestTier, RgbaImage, Ripple, Scene, ScrollbarStyle, ShaderSpec,
    ShaderUniforms, ShrinkAction, SliderStyle, Spacing, SpatialGroup, SpinnerVariant, StagedShrink,
    SurfaceCapabilities, SurfaceFormat, SurfaceStyle, TabStyle, TextAlign, TextStyle, Theme,
    Typography, VectorIcon, VectorOp, VectorPaint, WindowAction, WindowChrome, WindowDecorations,
    WindowState, color, palette,
};
#[cfg(any(
    feature = "visualization",
    feature = "cpu-headless",
    all(
        any(feature = "desktop-gpu", feature = "desktop-cpu"),
        any(target_os = "linux", target_os = "windows")
    )
))]
pub use lutara_ui::CustomPaint;
pub use lutara_ui::{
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

#[cfg(all(
    feature = "desktop-cpu",
    any(target_os = "linux", target_os = "windows")
))]
pub use lutara_platform::{
    CpuWindow, run_cpu_window, run_cpu_window_with_chrome, run_cpu_window_with_lifecycle,
    run_cpu_windows, run_cpu_windows_with_decorations, run_cpu_windows_with_placement,
    run_cpu_windows_with_policy, run_responsive_cpu_window,
};
#[cfg(all(
    feature = "desktop-gpu",
    any(target_os = "linux", target_os = "windows")
))]
pub use lutara_platform::{
    GpuWindow, run_gpu_windows, run_gpu_windows_with_decorations, run_gpu_windows_with_placement,
    run_gpu_windows_with_policy, run_responsive_window, run_window, run_window_with_chrome,
    run_window_with_lifecycle,
};
#[cfg(all(
    any(feature = "desktop-cpu", feature = "desktop-gpu"),
    any(target_os = "linux", target_os = "windows")
))]
pub use lutara_platform::{
    MonitorWorkArea, WindowPlacement, WindowRequest, platform_chrome_capabilities,
};

/// Beginner-friendly prelude covering Lutara's everyday UI, theming, layout, input,
/// customization, and semantics API without importing third-party or backend types.
pub mod prelude {
    #[cfg(feature = "cpu-headless")]
    pub use crate::CpuSurface;
    #[cfg(feature = "editor")]
    pub use crate::editor;
    #[cfg(feature = "viewport-3d")]
    pub use crate::viewport;
    #[cfg(feature = "visualization")]
    pub use crate::visual;
    pub use crate::{
        Accent, Accordion, Action, Align, Avatar, BackdropBlur, Badge, BadgeVariant, Button,
        ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle, Checkbox, ChromeCapabilities,
        CircularSlider, CircularSliderStyle, Color, Column, ControlsSide, CursorIcon, Custom,
        CustomLayout, Easing, ElementId, FillRule, FlutedGlass, Gradient, Icon, IconKind,
        IconMotion, IconProvider, IconRegistry, IconSource, IconStyle, Input, Interaction, Justify,
        Key, KeyState, Label, LabelTone, LineCap, LiquidGlass, LiquidMotion, LoadingIndicator,
        Material, MouseButton, MouseButtonEvent, MultiGradient, NumericInput, Overlay, Palette,
        PenPhase, PenPoint, ProgressBar, RadioGroup, RadioOption, Ramp, Rect, ResizeEdge,
        RichChange, RichDocument, RichTextEditor, Role, Row, RunStyle, Scene, ScrollArea,
        ScrollbarStyle, Separator, ShortcutBinding, ShortcutChord, ShortcutKey, ShortcutMap,
        ShortcutModifiers, ShortcutScope, Skeleton, Slider, SliderStyle, Spacing, Spinner,
        SpinnerVariant, SplitPane, Spring, Stack, SurfaceStyle, Switch, TextAlign, TextArea,
        TextInput, TextRun, TextStyle, Theme, TouchGesture, TouchPhase, TouchPoint, Typography, Ui,
        VectorIcon, VectorOp, VectorPaint, Width, WindowAction, WindowChrome, WindowDecorations,
        WindowState, color, palette,
    };
    pub use crate::{
        ActionBar, ActivityTimeline, AgentPlan, AlertDialog, AreaChart, AspectRatioContainer,
        AutosaveIndicator, AutosaveState, AvatarGroup, AvatarItem, AvatarStatus, Banner, BarChart,
        BarMode, BarOrientation, Breadcrumb, ButtonGroup, Callout, CalloutTone, ChartLegend,
        ChartSeries, ChartSlice, ChartStyle, CircularProgress, CitationSource, Citations, ComboBox,
        ConfirmButton, ConfirmStage, ContextMeter, ContextSegment, CopyButton, Countdown,
        CountdownStyle, CountdownUnit, DEFAULT_CHART_PALETTE, Date, DateChange, DatePicker,
        DateRange, Dialog, DockTool, DonutChart, Drawer, DrawerSide, EmptyState, FieldGroup,
        FileCard, FileUpload, FunnelChart, HeatmapChart, HoverCard, ImageCompare, InlineEdit,
        InputGroup, Kbd, KeyValue, LineChart, List, LoadingOverlay, MaskedInput, MenuItem, Meter,
        MeterSegment, MultiSelect, NumberInput, OtpInput, Pagination, PasswordInput, PasswordRule,
        PasswordStrength, PlanStep, PlanStepStatus, PropertyList, RadarChart, RadialBarChart,
        RangeSlider, Rating, ScrubInput, SearchInput, SectionHeader, Select, SelectOption,
        SettingsGroup, Sheet, SortableItem, SortableList, Sparkline, SplitButton, StatCard,
        Stepper, Submenu, Tabs, TagInput, Thinking, ThinkingStatus, TimelineEntry,
        TimelineEntryState, Toast, ToggleGroup, ToolApproval, ToolDock, ToolRisk, TraceSpan,
        TraceSpanKind, TraceSpanStatus, TraceWaterfall, UploadFile, UploadStatus,
    };
    #[cfg(any(
        feature = "visualization",
        feature = "cpu-headless",
        all(
            any(feature = "desktop-gpu", feature = "desktop-cpu"),
            any(target_os = "linux", target_os = "windows")
        )
    ))]
    pub use crate::{CustomPaint, TextEngine};
}
// Forwarding clipboard/a11y flags activates `lutara-platform` for desktop consumers even when built alone.
#[cfg(all(
    any(feature = "native-clipboard", feature = "accessibility"),
    not(all(
        any(feature = "desktop-gpu", feature = "desktop-cpu"),
        any(target_os = "linux", target_os = "windows")
    ))
))]
use lutara_platform as _;
#[cfg(feature = "cpu-headless")]
pub use lutara_render_cpu::{CpuSurface, FallbackReason, PartialRedrawStats, RedrawMode};
#[cfg(any(
    feature = "visualization",
    feature = "cpu-headless",
    all(
        any(feature = "desktop-gpu", feature = "desktop-cpu"),
        any(target_os = "linux", target_os = "windows")
    )
))]
pub use lutara_ui::TextEngine;

#[cfg(all(test, any(feature = "cpu-headless", feature = "desktop-gpu")))]
#[path = "../examples/shared/fx_cases.rs"]
mod fx_cases;

#[cfg(all(
    test,
    any(
        feature = "cpu-headless",
        all(
            any(feature = "desktop-gpu", feature = "desktop-cpu"),
            any(target_os = "linux", target_os = "windows")
        )
    )
))]
#[path = "../examples/shared/arabic.rs"]
mod arabic_fixture;

#[cfg(all(
    test,
    feature = "desktop-gpu",
    any(target_os = "linux", target_os = "windows")
))]
mod gpu {
    mod offscreen;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facade_exports_logic_api() {
        let mut ui = Ui::default();
        ui.set_view(
            Column::new("root", Rect::new(0, 0, 200, 120))
                .label(Label::themed("title", "Lutara"))
                .button(Button::themed("go", "Go")),
        );
        let tree = ui.export_hierarchy();
        assert!(!tree.roots.is_empty());
        assert_eq!(ui.dispatch(Input::Key(Key::Tab, KeyState::Down)), None);
        assert_eq!(ui.dispatch(Input::Key(Key::Enter, KeyState::Down)), None);
        assert_eq!(
            ui.dispatch(Input::Key(Key::Enter, KeyState::Up)),
            Some(ElementId::button("root", "go"))
        );
    }

    #[cfg(feature = "cpu-headless")]
    #[test]
    fn fx_cases() {
        let output =
            crate::capture_isolation::isolated_capture_dir("LUTARA_FX_DIR", "cpu", "fx").unwrap();
        crate::fx_cases::cases(|name, w, h, scene| {
            let mut surface = CpuSurface::new(w, h).unwrap();
            let start = std::time::Instant::now();
            surface.render(scene);
            let initial = start.elapsed();
            let bytes = surface.blur_scratch_bytes();
            assert!(bytes <= 4 * 1024 * 1024);
            let mut ppm = vec![];
            surface.write_ppm(&mut ppm).unwrap();
            if let Some(p) = &output {
                std::fs::write(p.join(format!("{name}.ppm")), &ppm).unwrap();
            }
            let start = std::time::Instant::now();
            surface.render(scene);
            let repeat = start.elapsed();
            assert_eq!(bytes, surface.blur_scratch_bytes());
            let mut second = vec![];
            surface.write_ppm(&mut second).unwrap();
            assert!(ppm == second);
            eprintln!(
                "fx_case={name} scratch={bytes} initial_us={} repeat_us={}",
                initial.as_micros(),
                repeat.as_micros()
            );
        });
        if let Some(p) = &output {
            crate::capture_isolation::write_capture_manifest(p).unwrap();
        }
    }

    #[cfg(any(
        feature = "cpu-headless",
        all(
            any(feature = "desktop-gpu", feature = "desktop-cpu"),
            any(target_os = "linux", target_os = "windows")
        )
    ))]
    #[test]
    fn arabic_fallback_shaping_clipping_audit_and_memory_accounting() {
        use super::arabic_fixture as arabic;

        let proc_mem = || -> String {
            #[cfg(target_os = "linux")]
            {
                std::fs::read_to_string("/proc/self/status")
                    .unwrap_or_default()
                    .lines()
                    .filter(|l| l.starts_with("VmHWM:") || l.starts_with("VmRSS:"))
                    .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
                    .collect::<Vec<_>>()
                    .join(" | ")
            }
            #[cfg(not(target_os = "linux"))]
            {
                String::from("n/a")
            }
        };

        let mem_before = proc_mem();
        let (mut text, font_bytes) = arabic::text_engine().expect("external Arabic fixture font");
        assert_eq!(font_bytes, 844_676);
        let mem_loaded = proc_mem();

        let res = arabic::prepare_scenes(&mut text).expect("prepare Arabic fixture scenes");
        let (mask_entries, mask_bytes) = lutara_ui::__platform::text_mask_usage(&text);
        let (max_entries, max_bytes) = lutara_ui::__platform::text_mask_limits();
        assert!(mask_entries > 0 && mask_entries <= max_entries);
        assert!(mask_bytes > 0 && mask_bytes <= max_bytes);

        assert!(
            res.prior_card_layout_bottom > res.prior_card_visible_bottom,
            "expected prior 460px viewport content clip ({}) to clip Card bottom ({})",
            res.prior_card_visible_bottom,
            res.prior_card_layout_bottom
        );
        assert_eq!(res.prior_card_visible_bottom, arabic::PRIOR_HEIGHT - 20);
        assert!(
            res.fitted_card_layout_bottom <= arabic::HEIGHT as i32 - 20,
            "expected Card layout bottom ({}) to fit cleanly inside 500px padded content",
            res.fitted_card_layout_bottom
        );
        assert_eq!(
            res.fitted_card_visible_bottom,
            res.fitted_card_layout_bottom
        );

        #[cfg(feature = "cpu-headless")]
        {
            let mut surface = CpuSurface::new(arabic::WIDTH, arabic::HEIGHT).unwrap();
            surface.render(&res.light);
            let mut light_ppm = Vec::new();
            surface.write_ppm(&mut light_ppm).unwrap();

            surface.render(&res.light);
            let mut repeat_ppm = Vec::new();
            surface.write_ppm(&mut repeat_ppm).unwrap();
            assert_eq!(
                light_ppm, repeat_ppm,
                "Arabic CPU capture must be byte-deterministic"
            );

            surface.render(&res.dark);
            let mut dark_ppm = Vec::new();
            surface.write_ppm(&mut dark_ppm).unwrap();
            assert_ne!(light_ppm, dark_ppm);

            if let Some(dir) = crate::capture_isolation::isolated_capture_dir(
                "LUTARA_ARABIC_CAPTURE_DIR",
                "cpu",
                "arabic-fallback",
            )
            .unwrap()
            {
                std::fs::write(dir.join("arabic-fallback-light.ppm"), &light_ppm).unwrap();
                std::fs::write(dir.join("arabic-fallback-dark.ppm"), &dark_ppm).unwrap();
                crate::capture_isolation::write_capture_manifest(&dir).unwrap();
            }
        }

        let prior_bottom = res.prior_card_layout_bottom;
        let fitted_bottom = res.fitted_card_layout_bottom;
        let mem_rendered = proc_mem();
        drop((res, text));
        let mem_dropped = proc_mem();
        eprintln!(
            "arabic_audit font_bytes={font_bytes} glyph_entries={mask_entries} glyph_bytes={mask_bytes} prior_card_layout_bottom={prior_bottom} fitted_card_layout_bottom={fitted_bottom}"
        );
        eprintln!(
            "arabic_mem before=[{mem_before}] loaded=[{mem_loaded}] rendered=[{mem_rendered}] dropped=[{mem_dropped}]"
        );
    }
}

#[cfg(test)]
pub(crate) mod capture_isolation;

#[cfg(all(test, any(feature = "cpu-headless", feature = "desktop-gpu")))]
mod accents;

#[cfg(all(test, any(feature = "cpu-headless", feature = "desktop-gpu")))]
mod phase4c1;

#[cfg(all(test, any(feature = "cpu-headless", feature = "desktop-gpu")))]
mod phase4ea;

#[cfg(all(
    test,
    feature = "visualization",
    any(feature = "cpu-headless", feature = "viewport-3d")
))]
mod phase4ebc;

#[cfg(all(
    test,
    feature = "visualization",
    any(feature = "cpu-headless", feature = "viewport-3d")
))]
mod phase4ed;

#[cfg(all(test, any(feature = "cpu-headless", feature = "desktop-gpu")))]
mod phase4d0;
