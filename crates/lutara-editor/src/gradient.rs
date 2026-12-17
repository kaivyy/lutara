//! Editing controls for the selected stop of a bounded Lutara ramp.
use lutara_core::{Color, MultiGradient, Ramp};
use lutara_ui::{Column, Label, NumericInput, workspace};

/// Build a preview and controls for one stop. Supply a stable keyed parent
/// when switching selection. Accept the "position" numeric proposal and the
/// ordinary Red, Green, Blue and Alpha slider proposals in application state.
/// Duplicate positions are hard edges. Stops cannot cross their neighbours.
pub fn gradient_editor(
    scope: &'static str,
    kind: Ramp,
    stops: &[(u8, Color)],
    selected: usize,
) -> Result<(MultiGradient, Column), &'static str> {
    let preview = MultiGradient::new(kind, stops)?;
    let &(position, color) = stops.get(selected).ok_or("selected stop is out of range")?;
    let low = if selected == 0 {
        0
    } else {
        stops[selected - 1].0
    };
    let high = stops.get(selected + 1).map_or(100, |s| s.0);
    let fields = workspace::color_editor(scope, color);
    let fields = if low == high {
        fields.label(Label::themed(
            "position",
            format!("Position fixed at {low}%"),
        ))
    } else {
        fields.numeric_input(
            NumericInput::new(
                "position",
                "Position",
                position.into(),
                low.into()..=high.into(),
            )
            .suffix("%"),
        )
    };
    Ok((preview, fields))
}
