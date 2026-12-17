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
for inspection and actions. Both run without a graphics backend. These are 4F
development examples. Existing dev.4 apps need no migration.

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
| Row::split_button | Button and caller overlay | Activate primary or focus menu independently | Two controls plus supplied menu |
| Row::search_field | TextInput query, Button clear | Edit via take_text_change or activate clear | Two controls plus query |
| Column::range_slider | Slider lower and upper | Tab, arrows, Home, End, slider_change | Two rails |
| List::checklist | Checkbox checked per item | Space, checkbox_change and id.item() | Mounted rows |
| Row::pagination | Button previous and next, Label page | Activate by key, clamp page in caller | Two actions |
| Row::stepper | Button back and continue, ProgressBar step | Activate by key, validate in caller | Current step only |
| Overlay::confirmation | Dialog and MenuItem | Escape dismisses, menu_change proposes 0 or 1 | Two options |
| Column::empty_state | Labels and supplied Button | Activate supplied key | Two labels and one button |
| Column::statistic | Label caption and value | Display only | Two labels |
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

Use `lutara::prelude::*` for these development APIs. Retain `Row::date_picker`,
`Row::time_picker` and `List::checklist` for numeric entry and large sources.
Each picker needs its own scope. Browse only changes the month. A range starts
with `DateRange::Anchor(day)`. Accept a selection with `range.select(day)`.
Date buttons use day numbers. Provide a separate readable selected-date summary
where the full date matters. These controls have no native calendar transport.
