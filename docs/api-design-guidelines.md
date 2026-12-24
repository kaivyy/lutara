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
| DatePicker::new | Month label and individual day buttons | Tab then Space or Enter, DateChange::Browse or Select. Development arrows propose a browse when crossing outside the displayed months. Home/End select the first or last available day of the current month for focus | At most three months with up to 31 day buttons each |
| DatePicker::view | Child buttons, no ARIA grid | Route activated buttons through `change`. Poll `navigation` after a dispatch. Accept by rebuilding with `month`, then call `focus_date` | One month by default, at most three |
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
| Submenu::new | Grouped Dropdown overlay, with nested branches in development | Right or activation opens branches, Left and Escape restore parent focus, leaf activation proposes `menu_change` | Mounts open panels only, up to four branch levels |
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
| ConfirmButton::new | Column wrapping `confirm` Button plus optional countdown bar | Activate `confirm` by Enter/Space/pointer; app advances `ConfirmStage` | One button plus optional 3px bar |
| ScrubInput::new | Optional `dec`/`inc` steppers plus hidden-label `value` TextInput | Step with buttons or parse expressions via `ScrubInput::parse_expression` | Input plus up to two stepper buttons |
| Thinking::new | Card with header status spinner/icon, `toggle` Button, and steps | Activate `toggle` to propose expand/collapse; zero idle redraw when settled | One header row plus mounted step rows when expanded |
| AgentPlan::new | Card with `counter` Badge and per-step status icon/title/detail | Display only; active spinner only while `PlanStepStatus::Running` is mounted | Header plus caller-supplied steps |
| TraceWaterfall::new | Card with total latency header and nested span timeline bars | Display only with depth indentation and proportional bar extents | Header plus caller-supplied spans |
| ToolDock::new | Floating Card over `Row::tabs` with icon buttons and passive dividers | Arrow navigation and Enter/Space on tool keys (`DockTool`); skips passive dividers | Supplied tools and dividers |
| Meter::new | Header labels, optional warning Badge, segmented Custom bar, legend badges | Display only; caller updates segment values and warning threshold | Single graphic leaf plus optional segment badges |
| ContextMeter::new | Card with CircularProgress ring, token label, Meter bar, optional `compact` Button | Activate `compact` button to trigger history compaction | Ring, meter bar, and optional button |
| AvatarGroup::new | Single Custom graphic circle stack with initials/images and `+N` overflow | Display only; bounded visible circles + overflow badge | Single graphic leaf |
| InlineEdit::new | Row toggling between `trigger` Button and `input` TextInput + `save`/`cancel` Buttons | Activate `trigger` to edit, commit on `save`, revert on `cancel` | One button when idle; input + two buttons when editing |
| Countdown::new | Column with `Boxed` unit Cards or `Inline` formatted readout | Display only; app owns `remaining_secs`, zero background timer | At most four unit cards or one label |
| ImageCompare::new | Custom split before/after canvas plus `split` Slider (`0..=100`) | Arrow/Home/End/pointer `slider_change` on `split` updates comparison position | One graphic canvas plus one slider |
| ActivityTimeline::new | Column of keyed event Rows with rail marker graphic, timestamp, detail | Display only; caller supplies ordered `TimelineEntry` records | Mounted entries plus rail graphics |
| FileCard::new | Card with thumbnail/icon, filename/meta, optional Badge, `star` and `action` Buttons | Activate `star` or `action` button keys | One card with up to two buttons |
| RichTextEditor::new | TextArea, visible text, focused UTF-8 caret and selection, Target::is_read_only | Select, type, compose or paste. Accept take_rich_change through RichDocument::apply and rebuild. Application commands call undo or redo | 16 KiB UTF-8, 256 merged runs, 16 history steps |
| FileUpload::new | Drop-zone Card (`browse`) plus keyed file queue Cards (`retry`/`remove`, progress) | Activate `browse`, `retry`, or `remove`. The opt-in desktop drop receiver proposes a path under the Browse ID. Consume it before dispatching or rebuilding. The application owns validation and I/O | Drop zone card plus mounted file cards |
| SortableList::new | Column of keyed item Cards (`rank`, label, `up`/`down`/`remove` Buttons) | Activate `up`/`down`/`remove` within item scope (`item = id`) | Mounted item cards |
| LoadingOverlay::new | Stack wrapping caller `Column`; active mode adds dim veil, `Spinner` Card, optional `cancel` | Activate `cancel` when shown; zero extra nodes or redraws when inactive | Zero overhead inactive; veil + spinner card when active |
| AutosaveIndicator::new | Row with status icon/label, active `Spinner` only in `Saving`, `retry` Button in `Error` | Activate `retry` on error; zero idle redraws in settled states | Single compact row; spinner mounted only in `Saving` |
| PasswordStrength::new | Redacted `password` PasswordInput, 4-segment bar graphic, level Badge, rule dots | Standard redacted PasswordInput editing; pure `PasswordStrength::score` helper | One password field, one bar graphic, and rule badges |
| ButtonGroup::new | Bordered Card wrapping `Row::toolbar` of related command/view Buttons | Arrow traversal across toolbar buttons, Enter/Space activates keys | One toolbar card wrapping supplied buttons |
| ToolApproval::new | Card with risk status Badge, summary/source/args box, `deny`/`once`/`always` Buttons | Activate `deny`, `once`, or `always` to authorize pending tool call | Single confirmation card with 2-3 action buttons |
| Citations::new | Header Badge, `toggle` Button, wrapped `[N] Domain` chips (`c0`..`c15`), preview Cards | Activate chip keys or `toggle` show-all/less; caller tracks `selected`/`expanded` | Header + up to 16 chips + visible source cards |

Use `lutara::prelude::*` for these development APIs. Retain `Row::date_picker`,
`Row::time_picker` and `List::checklist` for numeric entry and large sources.
Each picker needs its own scope. Browse only changes the month. A range starts
with `DateRange::Anchor(day)`. Accept a selection with `range.select(day)`.
Date buttons use day numbers. Provide a separate readable selected-date summary
where the full date matters. These controls have no native calendar transport.

## Beginner and agent quick reference

Follow these rules to write concise, predictable Lutara UI code on the first try:

| Convention | Rule | Example |
|---|---|---|
| Single import | Start with `use lutara::prelude::*;` | Exports core controls, kit builders, charts, pickers, themes, materials, and motion |
| `key` vs `scope` | Leaf widgets take `key`; composite builders and layout groups take `scope` | `Button::themed("save", "Save")` vs `Column::nested("form")` |
| `::themed` vs `::new` | Prefer `Button::themed`, `Label::themed`, and `Card::titled` for theme-aware defaults; use `::new` on `Button`/`Label` only when supplying an explicit `TextStyle` | `Button::themed("ok", "OK").variant(ButtonVariant::Primary)` |
| Universal `.view()` | All composite builders finalize with `.view()` (`Accordion::build()` remains as a compatibility alias) | `Accordion::new("faq", "FAQ", open).section(...).view()` |
| Progressive customization | Layer tokens, variants, `.surface(...)`, `.style(...)`, `.backdrop(...)`, `.liquid_glass(...)`, `.accent(...)`, or `Custom::graphic` | `Badge::new("live", "Live").dot(color!("#10b981")).pulse(true)` |
| Semantic verification | Query `ui.semantics()` or `ui.export_hierarchy()` instead of scraping pixels; discover component metadata with `python3 tools/components.py` | Every control exposes stable `ElementId`, `Role`, bounds, and available actions |
| Motion and efficiency | Transitions are opt-in (`ui.set_transitions(true)`), honor `ui.set_reduced_motion(true)`, and return `ui.next_frame() == None` once settled | Pulsing badges, shimmer skeletons, and ghost overlay exits allocate zero extra heap nodes |

New development customization helpers on the `dev` branch (unreleased after `0.1.0-dev.5`):

- `Accordion::view(self) -> Column` (compatibility alias `Accordion::build(self)` preserved).
- `Badge::pulse(bool)` for opt-in expanding sonar dot rings (auto-enables status dot, pauses under reduced motion).
- `AvatarItem::status(AvatarStatus)` (`Online`, `Away`, `Busy`, `Offline`) and `AvatarItem::status_color(Color)` for shape-encoded presence indicators without relying on hue alone.
- `TextInput::success(message)` paired with existing `TextInput::error(message)` and a layered `3px` outer focus halo.
- `Palette::highlight()` token plus automatic dual contact + ambient shadows on elevated `Card` and `Overlay` surfaces when custom shadow offsets/colors are omitted.
- Visual-only receding ghost exit shells for closed overlays when `ui.set_transitions(true)` and reduced motion is off (semantics, focus, and hit-testing release immediately).
- `CopyButton` ships with crisp `IconMotion::Pop` tactile icon feedback.

## Attributed notes (unreleased)

Start with [the runnable example](../examples/rich_text.rs). Use `RichDocument::new`
with LF text. Select an entire grapheme range in UTF-8 bytes and pass it to
`format` with a `RunStyle`. Color, weight (1–1000) and italic default to inheritance.
Use the focused node's selection from the current revision. Pass the document
to `RichTextEditor::new` and mount with `rich_text_editor`. Consume the proposal
once with `take_rich_change`, apply to the original document and resubmit the view.
Taking a plain text change first consumes the same event and loses formatting.
Use `read_only(true)` for selectable proofs and `disabled(true)` to skip focus.

### Replacing a form

Keep scoped IDs stable across reordering. Submit a new view after accepting a
proposal. Reacquire semantic targets even when positions are identical. Moving
a field does not require an application-side cache. See [layout reuse](architecture.md#development-layout-reuse-after-dev5).

### Backend independence and future lifecycle helpers (architecture continuity)

Public component builders, `Scene` commands, and semantic contracts remain
strictly independent of concrete GPU, shader-compiler, or windowing FFI types
(`ADR-004`). Future Phase 5 efficiency helpers (such as opt-in minimized GPU
release or three-tier idle trimming) must live on host/renderer lifecycle
boundaries without expanding ordinary widget signatures or breaking
`use lutara::prelude::*;` ergonomics.

## Touch, gestures, mouse buttons, stylus, and file hover (unreleased)

All new input types live in `lutara::prelude::*` with simple, self-explanatory
names and zero breaking changes to `0.1.0-dev.6` consumers:

- **Touchscreen:** `TouchPhase` (`Start`, `Move`, `End`, `Cancel`), `TouchPoint` (`id`, `x`, `y`), `Input::touch(id, x, y, phase)`, `ui.touch_count()`, `ui.touches()`. Single-finger drags past `6 px` slop automatically scroll `ScrollArea`, `List`, `Table`, `DataGrid`, `HexView`, `TextArea`, and scrollable open menus while canceling button taps on release. Sliders, splitters, custom canvases, and scrollbar thumbs keep direct drag ownership. Up to `10` simultaneous fingers are tracked inline with zero heap allocation.
- **Trackpad and multi-touch gestures:** `TouchGesture` (`Pinch`, `Rotate`, `Pan`, `DoubleTap`), `Input::pinch`, `Input::rotate`, `Input::pan`, `Input::double_tap`, and `ui.take_gesture()`. Two-finger touchscreen input cancels single-finger taps and emits `Pinch`/`Rotate`/`Pan`. `Input::pan` also scrolls scrollable containers directly.
- **Extra mouse buttons:** `MouseButton` (`Left`, `Right`, `Middle`, `Back`, `Forward`, `Other(u16)`), `MouseButtonEvent`, `Input::mouse_button(button, pressed, x, y)`, and `ui.take_mouse_button()`. Non-left/right buttons never trigger accidental button activations.
- **Stylus / pen:** `PenPoint` (`x`, `y`, normalized `pressure`, `tilt_x`, `tilt_y`, `phase`), `Input::pen(...)`, and `ui.take_pen()`. `lutara-platform` maps calibrated `winit` touch force into `Input::Pen` automatically.
- **File drag hover:** `Input::file_hover(path)`, `Input::FileHoverCancel`, `ui.hovered_file()`, and `ui.is_file_hovered()`. Drop-enabled `FileUpload::native_drop(true)` buttons automatically render an accent border while a file hovers over the window. Debug formatting redacts the hovered path.

```rust
use lutara::prelude::*;

fn handle_extra_input(ui: &mut Ui) {
    if let Some(gesture) = ui.take_gesture() {
        match gesture {
            TouchGesture::Pinch { delta, .. } => { /* zoom by delta */ let _ = delta; }
            TouchGesture::Rotate { degrees, .. } => { /* rotate by degrees */ let _ = degrees; }
            TouchGesture::Pan { dx, dy, .. } => { /* pan by (dx, dy) */ let _ = (dx, dy); }
            TouchGesture::DoubleTap { x, y } => { /* smart zoom at (x, y) */ let _ = (x, y); }
        }
    }
    if let Some(btn) = ui.take_mouse_button() {
        let _ = (btn.button, btn.pressed);
    }
    if let Some(pen) = ui.take_pen() {
        let _ = (pen.pressure, pen.tilt_x, pen.tilt_y);
    }
    if ui.is_file_hovered() {
        // FileUpload::native_drop(true) shows an accent border automatically.
    }
}
```

Physical touchscreen, trackpad gesture, stylus hardware, and OS file-drop
qualification remain open physical platform gates.
