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
