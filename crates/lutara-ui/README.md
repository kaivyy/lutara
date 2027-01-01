# lutara-ui

Components, private Taffy flex and custom layout, input dispatch, text editing, semantic inspection, plotting, docking, and optional text shaping for the [Lutara](https://github.com/kaivyy/lutara) GUI framework by KaivyLabs.

Most applications should depend on the [`lutara`](https://github.com/kaivyy/lutara) facade crate rather than importing internal workspace crates directly.

Status: development preview (`0.1.0-dev.10`). Dual-licensed under `MIT OR Apache-2.0`.

## Component conventions

Use the `lutara` facade (`use lutara::prelude::*;`) for universal text/style
customization on core widgets (`Button`, `Label`, `Card`, `Badge`, `Overlay`),
canonical named builders (`Tabs`, `Select`, `Dialog`, `AlertDialog`, `Pagination`,
`Stepper`, `EmptyState`, `StatCard`, `NumberInput`, `MaskedInput`, `OtpInput`,
`ComboBox`, `RangeSlider`, `Drawer`, `Sheet`, `HoverCard`, `ToggleGroup`, `Kbd`,
`Callout`, `Rating`, `TagInput`, `CopyButton`, `InputGroup`, `ActionBar`, `Banner`,
`SectionHeader`, `FieldGroup`, `KeyValue`), localized `DatePicker`/`DateRange` and
`MultiSelect`, and viewport list/property recipes. Keep drafts and committed values
in the application.

Unreleased attributed notes use `RichDocument` and `RichTextEditor`.
Keep the document in application state. Commit the result of
`Ui::take_rich_change` with `RichDocument::apply` before rebuilding.

In the development checkout, compatible flat forms reuse their last resolved
rectangles. Submit changes normally and reacquire semantic targets after each
replacement. The application still owns document revisions and history.
