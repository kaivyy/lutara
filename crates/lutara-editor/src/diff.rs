//! Viewport-only comparison of application-aligned rows. No parsing or edit script.
use lutara_ui::{Label, LabelTone, List, Row, ScrollArea, Width};

/// A paired display row. None means absent, distinct from an empty line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffRow<'a> {
    Added(&'a str),
    Removed(&'a str),
    Pair(&'a str, &'a str),
}

/// Render only mounted rows, using the calling list's scroll, selection and keys.
/// Delta labels remain readable without color. Long single lines clip to the cell.
/// The caller owns alignment, access decisions and any edits.
pub fn diff_view<'a>(
    list: List,
    mut source: impl FnMut(usize) -> (u64, DiffRow<'a>),
) -> ScrollArea {
    list.table(|index| {
        let (key, row) = source(index);
        let (label, left, right) = match row {
            DiffRow::Added(s) => ("Added", "", s),
            DiffRow::Removed(s) => ("Removed", s, ""),
            DiffRow::Pair(a, b) => (if a == b { "Same" } else { "Changed" }, a, b),
        };
        Row::new("diff")
            .keyed(key)
            .spacing(0, 8)
            .label(Label::themed("change", label).tone(if label == "Same" {
                LabelTone::Muted
            } else {
                LabelTone::Body
            }))
            .width(Width::Fixed(92))
            .label(Label::themed("before", left))
            .label(Label::themed("after", right))
    })
}
