# Component contracts · unreleased Phase 4F

This is the source index. Run `python3 tools/components.py` to emit searchable JSON with
snake_case IDs, source locations, public signatures and links to tests. Import via
`lutara`. The names in the first column include search terms, recipes and variants.
They are **not** a count of independent widgets. Existing means present in dev.4,
not universal qualification. New and enhanced rows require the development tree.
Compositions share their children's dispatch, keyboard behavior, styling and roles.
For a recipe check `contract_version` too. Some recipes rely on 4F factories.
An enhanced API may exist in dev.4 with different bounds. The index marks the
new behavior as unreleased. Reference matches are lexical pointers to examples
and tests. A matching name alone cannot prove behavior or accessibility.
A dash means no supported entry point. The application owns committed state.

Use [API conventions](api-design-guidelines.md) and [profile limits](platforms-and-features.md).
With default features inspect the tree without a renderer. For ordinary UI pixels
choose cpu-headless, desktop-cpu or desktop-gpu. For visualization enable the
software canvas explicitly. Editor models have no implicit rendering. Use
`Ui::semantics` for scoped IDs, labels, bounds, focus, disabled flags and proposals.
Reacquire targets for `Ui::perform` after replacement. Never log secret values.
Keyboard actions on composites apply to their individual children.

## Forms

| Search term | Facade entry | Decision | Interaction and limits |
|---|---|---|---|
| Button | Button::themed | existing | Enter or Space activates. Primary, secondary, outline, ghost and destructive skins |
| IconButton | Button::icon | composed | Keep an accessible text label. Icon-only hiding is not implied |
| ToggleButton | Checkbox::new | composed | Boolean proposal with Space, checkbox semantics |
| SplitButton | SplitButton::new | new | Primary button and labelled menu have separate focus (`Row::split_button` also supported). Supply distinct keys |
| ButtonGroup | Row::toolbar | composed | Group commands without sharing pressed state |
| ToggleGroup | ToggleGroup::new | new | Single- or multi-choice toggle bar with customizable active/inactive variants |
| CopyButton | CopyButton::new | new | Stateful copy trigger with customizable idle/copied text and button style |
| Label | Label::themed | existing | Heading, subheading, body, muted or caption tone with `.text()`, `.color()`, `.font_size()`, `.text_style()` |
| TextInput | TextInput::new | existing | Editable single line, selection and app-approved text changes |
| TextArea | TextArea::new | existing | Form-sized multiline editing, no large document model |
| PasswordInput | PasswordInput::new | existing | Redacted semantics, no secure erasure guarantee |
| NumberInput | NumericInput::new | existing | Integer draft (`NumberInput` alias exported in `prelude`), read numeric_change on commit |
| SearchInput | SearchInput::new | new | Customizable placeholder and clear label (`Row::search_field` also supported), caller filters |
| InputGroup | InputGroup::new | new | Prefix/suffix badges and trailing action grouped with a `TextInput` |
| MaskedInput | MaskedInput::new | new | Deterministic `#`/`A`/`*` slot formatting and raw extraction (`format_masked`/`extract_raw`) with customizable placeholder/error |
| OTPInput | OtpInput::new | new | Bounded 4–8 slot passcode input with paste sanitization (`sanitize_paste`) and optional `PasswordInput` masking |
| Checkbox | Checkbox::new | existing | Space and pointer propose checked state |
| RadioButton | RadioOption::new | existing | Labelled group option, no separate standalone selection model |
| RadioGroup | RadioGroup::new | existing | Arrows navigate eligible options, app owns selection |
| Switch | Switch::new | existing | Space toggles a boolean proposal |
| Slider | Slider::new | existing | Positive step, Home and End, arrow or pointer changes |
| RangeSlider | RangeSlider::new | new | Shared interval indicator bar plus independently accessible lower/upper thumbs with customizable labels/step (`Column::range_slider` preserved) |
| Select | Select::new | new | Beginner-friendly builder over `Overlay::select` with customizable trigger label and `text_style` |
| MultiSelect | MultiSelect::new | new | Search, selection summary and removable checks up to 128 unique IDs (`SelectOption`, localized labels); use `List::checklist` for larger sources |
| ComboBox | ComboBox::new | new | Searchable `TextInput` paired with filtered `Overlay::select` menu up to 128 options, customizable placeholder/trigger |
| Autocomplete | Row::suggestions | composed | Local query and explicit results menu, no asynchronous completion or inline IME candidate list |
| DatePicker | DatePicker::new | new | Monday-first Gregorian month (years 1–9999) with customizable nav/month/weekday labels and variants; `Row::date_picker` preserved |
| DateFields | Row::date_picker | composed | Direct Gregorian numeric entry |
| TimeFields | Row::time_picker | composed | Direct 24-hour numeric entry |
| DateRangePicker | DateRange::picker | composed | Anchor and second date in either order. App commits proposals |
| TimePicker | Row::time_choices | new | 24-hour numeric fields plus one to six presets. No time zone conversion |
| Rating | Rating::new | new | Discrete 1–10 interactive rating buttons with customizable filled/empty symbols |
| TagInput | TagInput::new | new | Up to 16 removable tag chips plus add input with customizable placeholder and labels |
| ColorPicker | workspace::color_editor | existing | RGBA channels, HSV alternative via hsv_editor |
| FilePicker | Button::themed | composed | App opens authorized OS adapter, no built-in file access |
| FormField | FieldGroup::new | new | Wrapper adding customizable label, helper description, and inline error around any control |
| FormGroup | SettingsGroup::new | new | Heading and description with caller-supplied fields (`Column::settings_group` preserved) |
| ValidationMessage | TextInput::error | existing | Inline error, native announcement unverified |

## Navigation and feedback

| Search term | Facade entry | Decision | Interaction and limits |
|---|---|---|---|
| Tabs | Tabs::new | new | Selected key and arrow traversal (`Row::tabs` preserved) |
| SegmentedControl | Row::tabs | composed | Use only for page switching, use radio options for values |
| Sidebar | Column::sidebar | existing | Navigation item proposals |
| NavigationRail | Column::sidebar | composed | Narrow labelled navigation |
| NavigationMenu | Overlay::dropdown | composed | Command routing belongs to the application |
| Breadcrumb | Breadcrumb::new | new | Ancestor links and passive current page (`Row::breadcrumb` preserved) |
| MenuBar | Row::menu_bar | existing | Accepts dropdowns |
| DropdownMenu | Overlay::dropdown | existing | Arrow navigation, Enter and Escape |
| ContextMenu | Overlay::context_menu | existing | Shared menu stack |
| Submenu | Submenu::new | new | Nested menu groups flattened deterministically with customizable separator onto shared `Overlay::dropdown` |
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
| Tooltip | Overlay::tooltip | existing | Noninteractive hint |
| HoverCard | HoverCard::new | new | Rich preview popover with customizable trigger, body, and lazy content |
| Toast | Toast::new | new | App dismissal with customizable dismiss label (`Row::toast` preserved) |
| NotificationCenter | List::items | composed | App owns retained notifications and read state |
| Alert | Callout::new | new | Tone-styled callout card (`CalloutTone`) with customizable tag, title, body, and surface |
| Banner | Banner::new | new | Full-width status banner with tone badge, optional action, and customizable dismiss label |
| ProgressBar | ProgressBar::new | existing | Committed percent |
| CircularProgress | CircularProgress::new | new | Determinate 0–100% progress with customizable label and percentage badge readout |
| Spinner | Spinner::new | existing | Active-only motion |
| Skeleton | Skeleton::new | existing | Static placeholder |
| EmptyState | EmptyState::new | new | Optional icon, customizable heading/detail typography and action (`Column::empty_state` preserved) |
| LoadingOverlay | Stack::new | composed | Explicitly disable underlying controls when blocking |

## Display and composition

| Search term | Facade entry | Decision | Interaction and limits |
|---|---|---|---|
| Card | Card::new | existing | Nested column, opt-in material |
| Badge | Badge::new | existing | Compact status label |
| Chip | Checkbox::new | composed | Use checkboxes for selection, no token removal implied |
| Tag | Badge::new | composed | Label only |
| Avatar | Avatar::new | existing | Name or supplied pixels |
| AvatarGroup | Row::new | composed | Provide named avatars |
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
| Calendar | DatePicker::view | composed | Month navigation via buttons. No locale or grid role |
| Timeline | List::items | composed | Chronological event list, distinct from editor |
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
| Icon | Icon::vector | existing | Caller vectors, bounded paths |
| LoadingIndicator | LoadingIndicator::new | existing | Labelled feedback |
| Custom | Custom::new | existing | Application-defined behavior and semantics |

## Data and visualization

| Search term | Facade entry | Decision | Interaction and limits |
|---|---|---|---|
| DataGrid | DataGrid::new | existing | Pull cells, sparse heights and revision-scoped edit proposals |
| HexView | HexView::new | existing | Bounded byte windows and application changes |
| Canvas | Canvas | existing | CPU drawing with bounded masks |
| Waveform | plot::Stream | existing | Bounded ring and peak-preserving envelope |
| Heatmap | visual::Heatmap::new | existing | Viewport cells and hit testing |
| LineChart | visual::Chart::trace | existing | Trace breaks on missing samples |
| AreaChart | visual::Chart::band | existing | Explicit lower and upper bounds |
| BarChart | visual::Chart::bar | existing | Data-space rectangles |
| ScatterPlot | visual::Chart::scatter | existing | Caller supplies points |
| PieChart | visual::Chart::pie | new | Bounded up to 64 slices with polar `pie_hit_test` and customizable slice colors |
| DonutChart | visual::Chart::donut | new | Bounded ring chart (`inner_ratio` `0.0..0.92`) with center-hole exclusion in `pie_hit_test` |
| Histogram | visual::Chart::histogram_bins | enhanced | Finite ordered edges, 1–256 bins, saturating counts |
| CandlestickChart | visual::Chart::candle | new | One OHLC proposal per call, caller selects visible data and color |
| Sparkline | visual::Chart::trace | composed | Compact trace without axes |
| Gauge | ProgressBar::new | composed | Linear percentage only |
| RadarChart | visual::Chart::radar | new | Bounded 3–16 radial axes, 1–8 grid rings, and normalized polygon series with fill/stroke |
| StackedCharts | visual::Chart::bar | composed | Supply adjacent intervals |
| Legend | Label::themed | composed | App supplies series labels and visibility |
| Crosshair | visual::View::crosshair | existing | Local clipping |
| TooltipValue | visual::Chart::tooltip | existing | Caller supplies sample |
| Zoom | visual::Chart::zoom | existing | Return changed axes |
| Pan | visual::Chart::pan | existing | App owns viewport |
| Selection | visual::View::selection | existing | App owns region |
| Streaming | plot::Stream::append | existing | Caller drives updates |
| Decimation | plot::envelope | existing | Sample indices retained |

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
| RichTextEditor | - | deferred | Requires a document and selection model |
| CommandHistory | editor::HistoryStack | existing | Caller snapshots and validates |
| Viewport3D | viewport::Viewport | existing | Optional GPU, four slots and 40 MiB budget |
| Gizmo | editor::TransformGizmo2D | existing | App transform proposals |
| TransformControls | visual::Handles | existing | Bounded handles |
| CustomDrawing | CustomPaint | existing | Requires text-enabled rendering |
