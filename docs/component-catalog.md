# Component contracts · Phase 4F source index

This is the source index. Run `python3 tools/components.py` to emit searchable JSON with
snake_case IDs, source locations, public signatures and links to tests. Import via
`lutara`. The names in the first column include search terms, recipes and variants.
They are **not** a count of independent widgets. Existing means present since `0.1.0-dev.4`
(not universal platform qualification). New and enhanced rows cover Phase 4F. The
public dev.5 tag has 161 indexed terms. This development index also includes 18
additional terms and four revised entry points marked unreleased. Individual
builders may have newer options on the development branch. Compositions share their children's dispatch, keyboard
behavior, styling and roles. For a recipe check `contract_version` too. Some recipes
rely on Phase 4F builders. Reference matches are lexical pointers to examples and tests.
A matching name alone cannot prove behavior or accessibility. A dash means no supported
entry point. The application owns committed state.

Use [API conventions](api-design-guidelines.md) and [profile limits](platforms-and-features.md).
With default features inspect the tree without a renderer. For ordinary UI pixels
choose cpu-headless, desktop-cpu or desktop-gpu. For visualization enable the
software canvas explicitly. Editor models have no implicit rendering. Use
`Ui::semantics` for scoped IDs, labels, bounds, focus, disabled flags and proposals.
Reacquire targets for `Ui::perform` after replacement. Never log secret values.
Keyboard actions on composites apply to their individual children.

## Forms

A moved editor may reuse measured positions. Always reacquire semantic action targets after submitting a view. These implementation changes add no catalog terms.

| Search term | Facade entry | Decision | Interaction and limits |
|---|---|---|---|
| Button | Button::themed | existing | Enter or Space activates. Primary, secondary, outline, ghost, destructive skins, `ButtonStyle` (including `border_width`, `shadow`, `shadow_color`, `shadow_offset`, `sheen`, `press_lip`, `tactile()`), plus `.trailing_icon()`, `.icon_motion(IconMotion)`, `.shortcut()`, `.loading(bool)`, `.backdrop(BackdropBlur)`, and `.liquid_glass(...)` |
| ConfirmButton | ConfirmButton::new | new | **Unreleased entry point.** Safe two-step destructive/confirm action (`ConfirmStage::{Idle, Confirming, Confirmed}`) with customizable `.labels()`, `.icons()`, `.variants()`, and optional draining `.progress()` bar |
| IconButton | Button::icon | composed | Keep an accessible text label. Icon-only hiding is not implied |
| ToggleButton | Checkbox::new | composed | Boolean proposal with Space, checkbox semantics |
| SplitButton | SplitButton::new | new | Primary button and labelled menu have separate focus (`Row::split_button` also supported). Supply distinct keys |
| ButtonGroup | ButtonGroup::new | new | **Unreleased entry point.** Bordered toolbar group of related command/view buttons (`Row::toolbar` preserved) with selected highlight, active/inactive `ButtonStyle`, and optional blur/glass surface |
| InlineEdit | InlineEdit::new | new | **Unreleased entry point.** Click-to-edit inline text field: compact `trigger` button expands into `input` `TextInput` plus `save`/`cancel` buttons; app owns committed string and editing flag |
| PasswordStrength | PasswordStrength::new | new | **Unreleased entry point.** Redacted `PasswordInput` (`password`) paired with 4-segment strength bar, localized level badge, rule checklist, and pure `PasswordStrength::score` helper |
| FileUpload | FileUpload::new | new | **Unreleased entry point.** Drop-zone card and keyed upload queue. Opt into desktop file proposals with `native_drop(true)` and consume the path with `Ui::take_dropped_file`. Zero filesystem I/O |
| ToggleGroup | ToggleGroup::new | new | Single- or multi-choice toggle bar with customizable active/inactive variants, `ButtonStyle`, and optional `.liquid_glass(...)` |
| CopyButton | CopyButton::new | new | Stateful copy trigger with crisp `Copy`/`Check` icons (`.icons(...)` / `.no_icon()`), customizable idle/copied text and button style |
| Label | Label::themed | existing | Heading (700), subheading (600), body, muted or caption tone with `.text()`, `.color()`, `.font_size()`, `.text_style()`, and `.align(TextAlign)` |
| TextInput | TextInput::new | existing | Editable single line, selection, app-approved text changes, `.hide_label(bool)`, `.text_align(TextAlign)`, `.backdrop(...)`, and `.liquid_glass(...)` |
| TextArea | TextArea::new | existing | Form-sized multiline editing, no large document model |
| PasswordInput | PasswordInput::new | existing | Redacted semantics, no secure erasure guarantee |
| NumberInput | NumericInput::new | existing | Integer draft (`NumberInput` alias exported in `prelude`), read numeric_change on commit |
| ScrubInput | ScrubInput::new | new | **Unreleased entry point.** Numeric field with safe zero-eval expression parsing (`ScrubInput::parse_expression` supporting `+8`, `*2`, `1.5rem`, `0.5turn`), `.prefix()`, `.unit()`, and optional `"dec"`/`"inc"` stepper buttons |
| SearchInput | SearchInput::new | new | Customizable placeholder and clear label (`Row::search_field` also supported), caller filters |
| InputGroup | InputGroup::new | new | Prefix/suffix badges and trailing action grouped with a `TextInput` |
| MaskedInput | MaskedInput::new | new | Deterministic `#`/`A`/`*` slot formatting and raw extraction (`format_masked`/`extract_raw`) with customizable placeholder/error |
| OTPInput | OtpInput::new | new | Bounded 4–8 centered square passcode slots (`.slot_width()`, `.show_labels()`) with paste sanitization (`sanitize_paste`) and optional `PasswordInput` masking |
| Checkbox | Checkbox::new | existing | Space and pointer propose checked state; supports `.indeterminate(bool)` mixed-state dash and stroke-draw transition |
| RadioButton | RadioOption::new | existing | Labelled group option, no separate standalone selection model |
| RadioGroup | RadioGroup::new | existing | Arrows navigate eligible options, app owns selection |
| Switch | Switch::new | existing | Space toggles a boolean proposal with elastic spring knob press stretch |
| Slider | Slider::new | existing | Positive step, Home/End, arrow/pointer input, plus zero-hardcoded `SliderStyle` track/thumb overrides (`track_height`, `track_radius`, `track_border`, `ticks`, `tick_color`, `show_value_bubble`, `thumb_size`, `thumb_radius`, `thumb_border_width(0)`, `thumb_shadow`, `press_swell`) and optional `thumb_backdrop` / `thumb_liquid_glass` / `liquid_thumb()` (`0 B` heap when default) |
| RangeSlider | RangeSlider::new | new | Unified single-track dual-thumb range slider with highlighted interval, midpoint hit-testing, spring motion, independently accessible lower/upper thumbs, and full `SliderStyle` + `thumb_backdrop` / `thumb_liquid_glass` / `liquid_thumb()` customization (`Column::range_slider` preserved) |
| CircularSlider | CircularSlider::new | new | Interactive 270-degree rotary dial (`::new`) and 360-degree ring (`::ring`) sharing `Role::Slider`, keyboard navigation, and `Ui::slider_change`, with direct polar arc dragging, vertical center-knob dragging, radial ticks, `CircularSliderStyle`, and optional `LiquidGlass` / `BackdropBlur` center domes and arc thumbs |
| Select | Select::new | new | Beginner-friendly builder over `Overlay::select` with customizable trigger label and `text_style` |
| MultiSelect | MultiSelect::new | new | Search, selection summary and removable checks up to 128 unique IDs (`SelectOption`, localized labels); use `List::checklist` for larger sources |
| ComboBox | ComboBox::new | new | Searchable `TextInput` paired with filtered `Overlay::select` menu up to 128 options, customizable placeholder/trigger |
| Autocomplete | Row::suggestions | composed | Local query and explicit results menu, no asynchronous completion or inline IME candidate list |
| DatePicker | DatePicker::new | new | Monday-first Gregorian month (years 1–9999) with crisp chevron nav icons (overridable via `.nav_labels()`), centered headers, and customizable month/weekday/variant styles. Development adds across-month arrow proposals, up to three displayed months, semantic date labels and inclusive limits. Numeric entry remains available via `Row::date_picker` |
| DateFields | Row::date_picker | composed | Direct Gregorian numeric entry |
| TimeFields | Row::time_picker | composed | Direct 24-hour numeric entry |
| DateRangePicker | DateRange::picker | composed | Anchor and second date in either order. App commits proposals |
| TimePicker | Row::time_choices | new | 24-hour numeric fields plus one to six presets. No time zone conversion |
| Rating | Rating::new | new | Discrete 1–10 interactive rating bar using centered vector star icons by default with customizable `.icons(...)`, `.active_color()`, `.empty_color()`, `.icon_size()`, or text `.symbols(...)` |
| TagInput | TagInput::new | new | Up to 16 removable tag chips plus add input with customizable placeholder and labels |
| ColorPicker | workspace::color_editor | existing | RGBA channels, HSV alternative via hsv_editor |
| FilePicker | Button::themed | composed | App opens authorized OS adapter, no built-in file access |
| FormField | FieldGroup::new | new | Wrapper adding customizable label, helper description, and inline error around any control |
| FormGroup | SettingsGroup::new | new | Heading and description with caller-supplied fields (`Column::settings_group` preserved) |
| ValidationMessage | TextInput::error | existing | Inline error, native announcement unverified |

## Navigation and feedback

| Search term | Facade entry | Decision | Interaction and limits |
|---|---|---|---|
| Tabs | Tabs::new | new | Selected key, horizontal (`::view`) or vertical (`::view_vertical`) arrow traversal, `.tab_style(...)`, `.glass_pill()`, `.liquid_glass(...)`, `.backdrop(...)`, `.liquid_motion(LiquidMotion)`, `.stretch_indicator(bool)`, `.track(...)`, `.glass_bar(...)`, `.blur_bar(...)`, `.size(...)`, `.padding(...)`, `.gap(...)`, and universal sliding spring indicators under `Ui::set_transitions(true)` (`Row::tabs` / `Column::tabs` preserved) |
| SegmentedControl | Row::tabs | composed | Use only for page switching, use radio options for values |
| Sidebar | Column::sidebar | existing | Navigation item proposals |
| NavigationRail | Column::sidebar | composed | Narrow labelled navigation |
| NavigationMenu | Overlay::dropdown | composed | Command routing belongs to the application |
| Breadcrumb | Breadcrumb::new | new | Ancestor links and passive current page (`Row::breadcrumb` preserved) |
| MenuBar | Row::menu_bar | existing | Accepts dropdowns |
| DropdownMenu | Overlay::dropdown | existing | Arrow navigation, Enter and Escape |
| ContextMenu | Overlay::context_menu | existing | Shared menu stack |
| Submenu | Submenu::new | new | Groups stay flat with customizable separators. Development adds real nested branches with `Submenu::branch` and `MenuItem::submenu` |
| Pagination | Pagination::new | new | One-based previous and next with customizable nav/of labels (`Row::pagination` preserved) |
| Stepper | Stepper::new | new | Back and continue with customizable step/nav labels (`Row::stepper` preserved) |
| CommandPalette | editor::CommandRegistry::search | enhanced | Stable top 12, pair with workspace::command_palette |
| Toolbar | Row::toolbar | existing | Wraps command children |
| ActionBar | ActionBar::new | new | Elevated contextual bulk-action bar with customizable summary and surface |
| TreeView | workspace::tree_view | existing | Caller supplies visible tree rows |
| Dialog | Dialog::new | new | Modal focus, Escape and menu_change (`Overlay::dialog` preserved) |
| AlertDialog | AlertDialog::new | new | Cancel key 0, confirm key 1, customizable button labels (`Overlay::confirmation` preserved) |
| Modal | Overlay::dialog | composed | Same modal stack |
| Drawer | Drawer::new | new | Edge-anchored (`DrawerSide`) modal overlay with lazy content and customizable close label |
| Sheet | Sheet::new | new | Anchored side/bottom modal sheet with title, description, lazy content and customizable close label |
| Popover | Overlay::popover | existing | Lazy child content |
| Tooltip | Overlay::tooltip | existing | Noninteractive hint with configurable warm-up grace window (`Ui::set_tooltip_grace`) |
| HoverCard | HoverCard::new | new | Rich preview popover with customizable trigger, body, and lazy content |
| Toast | Toast::new | new | App dismissal with customizable dismiss label (`Row::toast` preserved) |
| NotificationCenter | List::items | composed | App owns retained notifications and read state |
| Alert | Callout::new | new | Tone-styled callout card (`CalloutTone`) with semantic icon (`.icon()` / `.no_icon()`), tight badge, customizable title, body, and surface |
| Banner | Banner::new | new | Full-width status banner with semantic icon (`.icon()` / `.no_icon()`), tone badge, optional action, and customizable dismiss label |
| ProgressBar | ProgressBar::new | existing | Committed percent with spring transitions under `Ui::set_transitions(true)` and `.fill()`, `.track()`, `.radius()` overrides |
| CircularProgress | CircularProgress::new | new | Determinate 0–100% analytic anti-aliased radial ring with rounded caps, centered readout, spring transitions, and `.size()`, `.thickness()`, `.fill()`, `.track()` customization |
| Spinner | Spinner::new | existing | Active-only motion across five anti-aliased SDF `SpinnerVariant` styles (`Ring`, `Dots`, `Bars`, `Orbit`, `DualRing`) with `.size()`, `.stroke_width()`, `.color()`, `.track_color()`, `.secondary_color()` |
| AutosaveIndicator | AutosaveIndicator::new | new | **Unreleased entry point.** Compact sync status strip (`AutosaveState::{Idle, Saving, Saved, Error, Offline}`) with active spinner only during `Saving` (`0` idle wakeups when settled) and `retry` action on `Error` |
| Meter | Meter::new | new | **Unreleased entry point.** Multi-segment or single-value capacity bar with `MeterSegment` legend, `warn_at` threshold badge, and custom colors/dimensions |
| ContextMeter | ContextMeter::new | new | **Unreleased entry point.** AI token/context-window budget card pairing `CircularProgress` ring, `K`/`M` token readout, segmented meter, warning/critical badges, and optional `compact` action |
| Skeleton | Skeleton::new | existing | Static placeholder (`::line`, `::circle`) with opt-in `.shimmer(bool)` highlight sweep (`0` idle cost when disabled) |
| Thinking | Thinking::new | new | **Unreleased entry point.** Collapsible agent reasoning disclosure (`ThinkingStatus::{Thinking, Done, Stopped}`) with customizable `spinner_variant`, formatted duration, collapsed summary preview, and expandable step list |
| AgentPlan | AgentPlan::new | new | **Unreleased entry point.** Structured multi-step agent plan card (`PlanStep`, `PlanStepStatus::{Pending, Running, Done, Failed}`) with step status icons, segmented progress bar, `spinner_variant`, progress counter, and wrapped step details |
| ToolApproval | ToolApproval::new | new | **Unreleased entry point.** Structured AI tool-call permission card (`ToolRisk::{Read, Write, Destructive}`) with status-dot risk badge, target/args preview, and `deny` / `once` / `always` actions |
| Citations | Citations::new | new | **Unreleased entry point.** Numbered `[1] Domain` citation chips (`c0`..`c15`), `toggle` expand-all control, and source preview cards |
| EmptyState | EmptyState::new | new | Optional icon, customizable heading/detail typography and action (`Column::empty_state` preserved) |
| LoadingOverlay | LoadingOverlay::new | new | **Unreleased entry point.** Scoped `Stack` scrim wrapping caller `Column`: adds veil, elevated card, `DualRing`/custom `Spinner`, hint, and optional `cancel` only when active (`0` overhead when inactive) |

## Display and composition

| Search term | Facade entry | Decision | Interaction and limits |
|---|---|---|---|
| Card | Card::new | existing | Nested column, opt-in material |
| Badge | Badge::new | existing | Auto-measured compact status pill with `BadgeVariant` plus `.dot()`, `.status_dot()`, `.width()`, `.fill()`, `.foreground()`, `.border()`, `.border_width()`, `.radius()`, `.shadow()`, `.shadow_color()`, `.shadow_offset()`, `.backdrop()`, and `.liquid_glass(...)` |
| Chip | Checkbox::new | composed | Use checkboxes for selection, no token removal implied |
| Tag | Badge::new | composed | Label only |
| Avatar | Avatar::new | existing | Name or supplied pixels |
| AvatarGroup | AvatarGroup::new | new | **Unreleased entry point.** Overlapping circle avatar stack (`AvatarItem`) with ring cutouts, initials or RGBA images, `max_visible`, and `+N` overflow badge |
| Accordion | Accordion::new | existing | App commits one header key |
| Collapsible | Column::collapsible | existing | Closed content stays unmounted |
| Separator | Separator::new | existing | Passive divider |
| ListView | List::items | existing | Fixed extents and caller-supplied visible rows |
| VirtualList | List::new | composed | Same viewport engine |
| DescriptionList | List::properties | composed | Bounded two-column records |
| StatCard | StatCard::new | new | KPI card with customizable caption, value typography, optional trend badge and surface (`Column::statistic` preserved) |
| Kbd | Kbd::new | new | Keyboard shortcut keycap badge with customizable text and typography |
| KeyValue | KeyValue::new | new | Aligned key-value display row with customizable key/value typography |
| SectionHeader | SectionHeader::new | new | Section heading with optional subtitle and trailing action button |
| Calendar | DatePicker::view | composed | Month buttons and up to three consecutive months in development. Applications supply localized labels. Uses individual button roles |
| Countdown | Countdown::new | new | **Unreleased entry point.** Application-owned remaining-time tiles (`CountdownStyle::{Boxed, Inline}`), customizable unit labels, optional `completed_text`, zero background timers |
| Timeline | ActivityTimeline::new | new | **Unreleased entry point.** Chronological vertical event feed (`TimelineEntry`, `TimelineEntryState::{Done, Active, Pending}`) with rail connectors, status dots, timestamps, and details (distinct from `editor::TimelineState`) |
| ImageCompare | ImageCompare::new | new | **Unreleased entry point.** Interactive before/after split preview canvas (`RgbaImage` or swatches) paired with accessible `split` `Slider` (`0..=100%`) |
| FileCard | FileCard::new | new | **Unreleased entry point.** Attachment/asset card with icon or thumbnail, metadata, optional badge, `star` toggle, `action` button, and selection border |
| SortableList | SortableList::new | new | **Unreleased entry point.** Keyed reorderable item cards with optional rank badge and accessible `up`, `down`, and `remove` actions |
| DataTable | List::table | existing | Fixed row height |
| FilterBar | Row::search_field | composed | Add explicit filters alongside query |
| SearchableList | List::items | composed | Caller filters before supplying visible items |
| TransferList | List::checklist | composed | Two keyed lists and application transfer commands |
| SettingsGroup | Column::settings_group | composed | Heading, wrapped detail and ordinary children (see also `SettingsGroup::new`) |
| PropertyList | PropertyList::new | new | Pull only mounted name/value records (`List::properties` preserved) |
| ImageView | Image::new | existing | Validated RGBA, no file decoder |
| Carousel | Row::pagination | composed | App mounts a page and handles commands, no swipe guarantee |
| ResponsiveContainer | Row::wrap | existing | Flex sizing and wrapping |
| AspectRatioContainer | AspectRatioContainer::new | new | Deterministic coupled-axis container computing height from width and ratio |
| Column | Column::new | existing | Vertical keyed group |
| Row | Row::new | existing | Horizontal keyed group |
| Stack | Stack::new | existing | Ordered layers |
| ScrollArea | ScrollArea::new | existing | Wheel and scrollbar proposals |
| Icon | Icon::vector | existing | 47 centered built-in analytic SDF icons + caller `VectorIcon` SVG paths and `IconProvider`, all supporting `.size()`, `.color()`, `.stroke_width()`, and `.rotation()` |
| LoadingIndicator | LoadingIndicator::new | existing | Labelled feedback |
| Custom | Custom::new | existing | Application-defined behavior and semantics |

## Data and visualization

| Search term | Facade entry | Decision | Interaction and limits |
|---|---|---|---|
| DataGrid | DataGrid::new | existing | Pull cells, sparse heights and revision-scoped edit proposals |
| HexView | HexView::new | existing | Bounded byte windows and application changes |
| Canvas | Canvas | existing | CPU drawing with bounded masks |
| Waveform | plot::Stream | existing | Bounded ring and peak-preserving envelope |
| Heatmap | HeatmapChart::new | enhanced | Declarative 2D matrix with rounded cells, custom multi-stop color ramp, auto WCAG contrast values, and scale bar, plus low-level `visual::Heatmap` viewport cells |
| LineChart | LineChart::new | enhanced | Declarative smooth monotone cubic spline / straight / stepped multi-series line chart with crosshair + tooltip, plus low-level `visual::Chart::trace` |
| AreaChart | AreaChart::new | enhanced | Declarative smooth vertical-gradient and stacked area chart, plus low-level `visual::Chart::band` |
| BarChart | BarChart::new | enhanced | Declarative vertical/horizontal, grouped/stacked rounded bar chart with active tooltip and legend, plus low-level `visual::Chart::bar` |
| ScatterPlot | visual::Chart::scatter | existing | Caller supplies points |
| PieChart | DonutChart::pie | enhanced | Declarative analytic anti-aliased pie chart with radial slice gaps, active explode, `hit_test`, and legend, plus low-level `visual::Chart::pie` |
| DonutChart | DonutChart::new | enhanced | Declarative analytic anti-aliased donut chart with `pad_angle`, `rounded_caps`, active explode, center KPI label, optional `LiquidGlass`/`BackdropBlur` hub, and `hit_test` / `visual::Chart::donut_styled` |
| RadialBarChart | RadialBarChart::new | new | Declarative concentric multi-ring KPI / Activity progress chart with rounded analytic arcs, centered readout, and legend |
| FunnelChart | FunnelChart::new | new | Declarative conversion pipeline funnel with analytic anti-aliased rounded trapezoids and contrast-safe conversion rates |
| Histogram | visual::Chart::histogram_bins | enhanced | Finite ordered edges, 1–256 bins, saturating counts |
| CandlestickChart | visual::Chart::candle | new | One OHLC proposal per call, caller selects visible data and color |
| Sparkline | Sparkline::line | enhanced | Declarative inline trend sparkline (`Sparkline::line` spline, `Sparkline::area` gradient fill, or `Sparkline::bars` mini bars) for KPI cards and dense tables |
| Gauge | CircularSlider::new | composed | Interactive 270-degree/360-degree circular dial & ring gauge (pair with `CircularProgress::new` for read-only telemetry gauges) |
| RadarChart | RadarChart::new | enhanced | Declarative analytic anti-aliased spider/circular radar chart with translucent series polygons, ringed dots, perimeter axis labels, and legend, plus low-level `visual::Chart::radar` |
| StackedCharts | BarChart::mode | composed | First-class stacked bar (`BarChart::mode(BarMode::Stacked)`) and stacked smooth area (`AreaChart::stacked(true)`) chart modes |
| Legend | Label::themed | composed | App supplies series labels and visibility |
| Crosshair | visual::View::crosshair | existing | Local clipping |
| TooltipValue | visual::Chart::tooltip | existing | Caller supplies sample |
| Zoom | visual::Chart::zoom | existing | Return changed axes |
| Pan | visual::Chart::pan | existing | App owns viewport |
| Selection | visual::View::selection | existing | App owns region |
| Streaming | plot::Stream::append | existing | Caller drives updates |
| Decimation | plot::envelope | existing | Sample indices retained |
| TraceWaterfall | TraceWaterfall::new | new | **Unreleased entry point.** APM-style span waterfall (`TraceSpan`, `TraceSpanKind::{Agent, Model, Tool, Retrieval}`) with nested indentation, proportional timeline bars on auto-stepped axis, and latency/meta readouts |

## Workspace and creative tools

| Search term | Facade entry | Decision | Interaction and limits |
|---|---|---|---|
| SplitPane | SplitPane::new | existing | Minimum sizes and drag cancellation |
| ResizablePanel | SplitPane::new | composed | Reuse divider |
| DockPanel | workspace::Dock | existing | App-owned panel identity |
| DockWorkspace | workspace::WorkspaceLayout | existing | Typed layout proposal |
| FloatingPanel | workspace::FloatingPanel | existing | App-owned geometry |
| TabbedWorkspace | workspace::panel_tabs | existing | Active panel key |
| StatusBar | Row::status_bar | existing | Status text and controls |
| TitleBar | WindowChrome | existing | Capability dependent |
| WindowControls | WindowAction | existing | Dispatch only supported commands |
| Inspector | editor::InspectorState | existing | Property proposals and read-only policy |
| PropertyGrid | List::properties | composed | Read-only pairs, use InspectorState for changes |
| Hierarchy | editor::HierarchyState | existing | App validates reparenting |
| AssetBrowser | editor::AssetBrowserState::matches | enhanced | Lazy matching, preceding records still scanned |
| FileBrowser | List::items | composed | Caller supplies authorized entries, no filesystem operations |
| NodeGraph | editor::NodeGraphState | existing | Typed connections and proposals |
| TimelineEditor | editor::TimelineState | existing | Application tracks and clips |
| CurveEditor | visual::Timeline | composed | Timeline visualization, no general curve authoring UI |
| GradientEditor | editor::gradient_editor | new | Ordered stop editing, app owns selection |
| CodeEditor | TextArea::new | composed | Small plain documents only, no language server |
| DiffViewer | editor::diff_view | new | Virtual paired lines, caller aligns rows |
| RichTextEditor | RichTextEditor::new | new | **Unreleased entry point.** Form-sized attributed LF text. Use RichDocument and take_rich_change. Plain-text clipboard and application-owned history |
| CommandHistory | editor::HistoryStack | existing | Caller snapshots and validates |
| Viewport3D | viewport::Viewport | existing | Optional GPU, four slots and 40 MiB budget |
| Gizmo | editor::TransformGizmo2D | existing | App transform proposals |
| TransformControls | visual::Handles | existing | Bounded handles |
| CustomDrawing | CustomPaint | existing | Requires text-enabled rendering |
| ToolDock | ToolDock::new | new | **Unreleased entry point.** Floating toolbar over `Row::tabs` with icon buttons (`DockTool`), divider separators, shortcut hints, pop micro-motion, and solid/blur/glass surfaces |
