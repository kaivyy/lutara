# API design and component contracts

Use the public `lutara` facade. Keep required scope, accessible name and committed
value explicit in constructors. Use `new` for explicit inputs and `themed` where
the existing constructor takes text styles. Named factories on Row, Column and
Overlay compose ordinary children. Keep the same static scope and child keys
across replacement. Use keyed groups for repeated records.

Use PascalCase types and variants, snake_case modules, examples, contract IDs and
methods, SCREAMING_SNAKE_CASE constants and kebab-case packages and features.
Keep existing NumericInput, Overlay::select, Row::tabs and viewport names.
Use search synonyms for NumberInput and Select. Avoid aliases and renaming churn.

Prefer width, height, margin, spacing(padding, gap), align, justify, foreground,
background, accent, radius, text_style, placeholder, disabled and read_only when
the receiver supports them. Specify logical pixels, milliseconds or data units.
Prefer consuming builders, set_* for live mutations and plain queries for reads.
Never assume all widgets have the same methods. Use themed defaults, then tokens,
local style overrides, child composition and finally custom paint as needed.

Keep hover, press, release, focus and blur distinct from activation. Route keyboard,
pointer and semantic actions through Ui. Read *_change immediately and let the
application validate and commit. Reserve on_* for actual callback registration.
Reacquire semantic targets after replacement. Preserve focus by identity, expose
child semantics for compositions and redact sensitive fields. No background work
or renderer allocation at construction. Test keyboard, disabled, stale and invalid
input paths. Record unsupported native behavior separately.

## Composing a control

Run `cargo run --example schedule` for editing and `cargo run --example report_queue`
for inspection and actions. Both run without a graphics backend. These are Phase 4F
examples prepared for `0.1.0-dev.5`; existing `0.1.0-dev.4` apps need no migration.

```rust
use lutara::{Column, Rect, Row, Ui};
let mut ui = Ui::default();
let schedule = Row::time_picker("start", 9, 30).unwrap();
let view = Column::new("report", Rect::new(0, 0, 480, 320)).row(schedule);
ui.set_view(view);
assert_eq!(ui.semantics().filter(|n| n.number.is_some()).count(), 2);
```

Keep drafts separate from committed numbers. Use `Row::numeric_draft` on the
matching direct numeric child after `take_text_change`. Read `editable.value`
for its draft and `number` for the committed value. Never route a password
through draft logging. A key alone is not globally unique. Compare the scoped
ID when several groups share a key. Keep child roles and Tab order stable.

## Interaction map

The [catalog](component-catalog.md) supplies signatures and feature requirements
through `tools/components.py`. The map below describes the child roles or model,
the application boundary and the work per composition. Rows share the ordinary
theme. Change density with group spacing. For localized labels, per-child style,
disabled or read-only rules, compose the named children directly. For instance,
a pair of labelled Sliders can use distinct steps and accent colors. The upper
limit of the first and lower limit of the second must use the same committed
snapshot. Keep decorative marks out of the focus chain.

| API | Semantics | Keyboard and proposals | Cost |
|---|---|---|---|
| Row::date_picker | NumericInput year, month, day | Tab, edit and Enter for numeric_change. Revalidate the tuple | Three fields |
| Row::time_picker | NumericInput hour, minute | Tab, edit and Enter for numeric_change | Two fields |
| Row::search_field | TextInput query, Button clear | Edit via take_text_change or activate clear | Two controls plus query |
| List::checklist | Checkbox checked per item | Space, checkbox_change and id.item() | Mounted rows |
| Row::pagination | Button previous and next, Label page | Activate by key, clamp page in caller | Two actions |
| Column::settings_group | Label heading and detail | Tab traverses supplied children | Two labels plus children |
| List::properties | Table with labelled rows | Read only, app owns scroll | Mounted rows |
| visual::Chart::candle | Drawing, supply own accessible summary | Caller controls selection | Constant per visible quote |
| visual::Chart::histogram_bins | Data transform | Caller supplies data | Up to 256 bins, logarithmic lookup per sample |
| editor::diff_view | Table with change markers | Caller supplies aligned lines and scroll | Mounted rows |
| editor::gradient_editor | NumericInput or fixed Label plus color sliders | numeric_change and slider_change | One selected stop and bounded ramp |
| editor::AssetBrowserState::matches | Data iterator | Caller controls query and selection | Lazy linear scan |
| editor::CommandRegistry::search | Ranked results | Caller mounts command palette | Scans commands, keeps up to 12 |
| DatePicker::new | Month label and individual day buttons | Tab then Space or Enter, DateChange::Browse or Select | At most 31 day buttons |
| DatePicker::view | Child buttons, no ARIA grid | Route fresh activations through change | One month |
| DateRange::picker | Same buttons with highlighted interval | First click anchors, second completes, next restarts | Two dates |
| MultiSelect::new | Query, summary and checkbox rows | Clear query or uncheck with Space. Commit by item ID | Up to 128 options |
| Row::time_choices | Hour, minute and menu | Numeric edit or menu_change in minutes since midnight | Up to six presets |
| Row::suggestions | Query and explicit results trigger | Tab to matches, open and select via menu_change | Up to 128 candidates and six results |
| Tabs::new | Tab buttons in shared Row::tabs | Arrow keys, Enter/Space, app commits active tab | Supplied tab items |
| Select::new | Select overlay trigger and menu | Arrow keys, Enter, Escape, menu_change | Supplied menu options |
| Dialog::new | Modal dialog trigger and content | Escape dismisses, menu_change for actions | Lazy content while open |
| AlertDialog::new | Modal confirmation dialog | Cancel key 0, confirm key 1, Escape dismisses | Two customizable options |
| Pagination::new | Previous, page readout, next | Activate by key, customizable nav/of labels | Two buttons and one label |
| Stepper::new | Back, step progress, continue | Activate by key, customizable step/nav labels | Two buttons and progress bar |
| EmptyState::new | Optional icon, heading, detail, action | Activate supplied action button | Labels plus optional icon/action |
| StatCard::new | Card with caption, KPI value, optional trend | Display only, customizable typography/surface | One card and two to three leaves |
| Breadcrumb::new | Ancestor buttons and passive current label | Activate ancestor keys | Supplied ancestors plus current |
| Toast::new | Message and optional dismiss button | Activate dismiss key | Message plus optional dismiss |
| SplitButton::new | Primary button plus dropdown overlay | Independent focus on primary and menu | Two controls |
| SearchInput::new | Search TextInput plus clear button | take_text_change on query, activate clear | Two controls |
| SettingsGroup::new | Heading and wrapped detail column | Tab traverses caller children | Two labels plus children |
| PropertyList::new | Virtualized two-column table | Read-only pairs, app owns scroll | Mounted rows |
| MaskedInput::new | Formatted TextInput with mask helpers | Edit via take_text_change + extract_raw | Single input |
| OtpInput::new | 4–8 single-slot TextInput or PasswordInput | Tab across slots, sanitize_paste helper | 4–8 input slots |
| ComboBox::new | Query TextInput plus filtered Select overlay | take_text_change + menu_change on select | Input plus up to 32 mounted options |
| RangeSlider::new | Interval bar plus lower/upper Sliders | Arrows, Home, End, slider_change on lower/upper | One progress bar plus two rails |
| Submenu::new | Flattened grouped Dropdown overlay | Arrow keys, Enter, Escape, menu_change | Shared overlay menu |
| Drawer::new | Edge-anchored modal Dialog overlay | Escape or close action (key 0), lazy content | Mounted only while open |
| Sheet::new | Anchored sheet Dialog with title/description | Escape or close action (key 0), lazy content | Mounted only while open |
| HoverCard::new | Rich preview Popover overlay | Activate trigger, Escape dismisses, lazy content | Mounted only while open |
| CircularProgress::new | Determinate ProgressBar plus percent badge | Read-only progress semantics (0–100%) | One progress bar plus badge |
| AspectRatioContainer::new | Fixed ratio Column wrapper | Preserves child focus and semantics | One wrapper column |
| ToggleGroup::new | Toggle button row | Activate item keys, app commits active state | Supplied toggle buttons |
| Kbd::new | Keyboard shortcut Badge | Display only | Single badge |
| Callout::new | Tone badge, title, and message Card | Display only, customizable surface | One card |
| Rating::new | 1–10 discrete rating buttons | Activate r1..r10, app commits rating | Label plus 1–10 buttons |
| TagInput::new | Wrapped removable tag chips plus add input | Activate t0..t15 to remove, draft + add button | Up to 16 chips plus entry row |
| CopyButton::new | Stateful copy Button | Activate key, app toggles copied state | Single button |
| InputGroup::new | Prefix/suffix badges plus TextInput/action | Standard TextInput and optional action dispatch | One input plus optional adornments |
| ActionBar::new | Elevated summary and action buttons Card | Activate supplied action buttons | One card plus buttons |
| Banner::new | Full-width tone status Card with dismiss | Activate action or dismiss key | One card |
| SectionHeader::new | Title, optional subtitle, trailing action | Activate optional action button | Two labels plus optional button |
| FieldGroup::new | Label, description, control, inline error | Delegates focus/input to wrapped control | Wrapper column |
| KeyValue::new | Aligned key and value Labels | Display only | Two labels |
| CircularSlider::new | 270-degree dial (`::new`) or 360-degree ring (`::ring`) Slider semantics | Polar arc drag, vertical knob drag, arrows, Home/End, slider_change | Bounded ticks + radial strokes (`0 B` heap when default) |
| DonutChart::pie | Canvas drawing + optional legend Labels (`hit_test` helper) | Display + app hover/select hit-test (also `visual::Chart::pie`) | Up to 64 slices |
| DonutChart::new | Canvas drawing with center readout + optional LiquidGlass hub | Display + app hover/select hit-test (also `visual::Chart::donut` / `donut_styled`) | Up to 64 slices |
| RadialBarChart::new | Concentric multi-ring Canvas drawing + optional legend Labels | Display only, normalized percent rings (`0..=100%`) | Up to 24 rings |
| RadarChart::new | Multi-axis polar Canvas drawing + optional legend Labels | Display only, normalized 0–1 values (also `visual::Chart::radar`) | 3–16 axes, up to 16 series |
| FunnelChart::new | Stage trapezoid Canvas drawing with contrast-safe labels | Display only, conversion rates from stage totals | Up to 16 stages |
| BarChart::new | Grouped/stacked vertical or horizontal Canvas bars + legend | Display + active crosshair/tooltip sample (also `visual::Chart::bar`) | Caller-supplied bars |
| LineChart::new | Multi-series spline/linear/stepped Canvas drawing + legend | Display + active crosshair/tooltip sample (also `visual::Chart::trace`) | Caller-supplied series |
| AreaChart::new | Gradient/stacked smooth area Canvas drawing + legend | Display + active crosshair/tooltip sample (also `visual::Chart::band`) | Caller-supplied series |
| HeatmapChart::new | Bounded 2D matrix Canvas cells with optional color scale | Display only with auto WCAG cell contrast (also `visual::Heatmap::new`) | Caller-supplied cells |
| Sparkline::line | Compact Canvas trend (`::line`, `::area`, `::bars`) | Display only, zero axes chrome | Caller-supplied samples |

Use `lutara::prelude::*` for these development APIs. Retain `Row::date_picker`,
`Row::time_picker` and `List::checklist` for numeric entry and large sources.
Each picker needs its own scope. Browse only changes the month. A range starts
with `DateRange::Anchor(day)`. Accept a selection with `range.select(day)`.
Date buttons use day numbers. Provide a separate readable selected-date summary
where the full date matters. These controls have no native calendar transport.
