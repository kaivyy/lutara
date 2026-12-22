//! Generic application-owned property inspector model and typed proposals.
//!
//! Covers collapsible property groups, text, scrubbable numeric fields, booleans,
//! enums, Vec2/Vec3/Vec4 with axis badges, RGBA/HSV colors, ranges, mixed-value
//! multi-selection indicators, validation errors, read-only state, and reset actions.
use lutara_core::Color;
pub use lutara_core::parse_scrub_expression;
use lutara_ui::Key;

/// Precision multiplier preset for numeric property scrubbing (`0.1x`, `1x`, `10x`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrubPrecision {
    Fine,
    #[default]
    Normal,
    Coarse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PropertyId(pub u64);

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyValue {
    Text(String),
    Number {
        value: f64,
        min: f64,
        max: f64,
        step: f64,
        unit: &'static str,
    },
    Bool(bool),
    Enum {
        selected: usize,
        options: Vec<String>,
    },
    Vec2([f64; 2]),
    Vec3([f64; 3]),
    Vec4([f64; 4]),
    Color(Color),
    Range {
        lo: f64,
        hi: f64,
        min: f64,
        max: f64,
        unit: &'static str,
    },
    Mixed(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub struct InspectorRow {
    pub id: PropertyId,
    pub label: String,
    pub value: PropertyValue,
    pub read_only: bool,
    pub modified: bool,
    pub validation_error: Option<String>,
}

impl InspectorRow {
    pub fn new(id: PropertyId, label: impl Into<String>, value: PropertyValue) -> Self {
        Self {
            id,
            label: label.into(),
            value,
            read_only: false,
            modified: false,
            validation_error: None,
        }
    }

    pub fn read_only(mut self, ro: bool) -> Self {
        self.read_only = ro;
        self
    }

    pub fn modified(mut self, modified: bool) -> Self {
        self.modified = modified;
        self
    }

    pub fn error(mut self, err: impl Into<String>) -> Self {
        self.validation_error = Some(err.into());
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InspectorGroup {
    pub id: u64,
    pub title: String,
    pub collapsed: bool,
    pub rows: Vec<InspectorRow>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum InspectorProposal {
    ToggleGroup(u64),
    SetText(PropertyId, String),
    SetNumber(PropertyId, f64),
    SetBool(PropertyId, bool),
    SetEnum(PropertyId, usize),
    SetVecComponent {
        id: PropertyId,
        axis: usize,
        value: f64,
    },
    SetColor(PropertyId, Color),
    SetRange {
        id: PropertyId,
        lo: f64,
        hi: f64,
    },
    Reset(PropertyId),
}

#[derive(Clone, Debug, Default)]
pub struct InspectorState {
    pub revision: u64,
    pub focused: Option<PropertyId>,
    pub filter: String,
}

impl InspectorState {
    /// Scrub a numeric property cleanly by horizontal pointer displacement.
    pub fn scrub_number(
        row: &InspectorRow,
        origin_value: f64,
        delta_px: f64,
        fine: bool,
    ) -> Option<InspectorProposal> {
        Self::scrub_number_scaled(
            row,
            origin_value,
            delta_px,
            if fine {
                ScrubPrecision::Fine
            } else {
                ScrubPrecision::Normal
            },
        )
    }

    /// Scrub a numeric property with selectable precision (`Fine` 0.1x, `Normal` 1x, `Coarse` 10x).
    pub fn scrub_number_scaled(
        row: &InspectorRow,
        origin_value: f64,
        delta_px: f64,
        precision: ScrubPrecision,
    ) -> Option<InspectorProposal> {
        if row.read_only || !delta_px.is_finite() || !origin_value.is_finite() {
            return None;
        }
        if let PropertyValue::Number { min, max, step, .. } = row.value {
            if !min.is_finite() || !max.is_finite() || min > max || !step.is_finite() || step <= 0.
            {
                return None;
            }
            let mult = match precision {
                ScrubPrecision::Fine => 0.1,
                ScrubPrecision::Normal => 1.0,
                ScrubPrecision::Coarse => 10.0,
            };
            let raw = origin_value + delta_px * step * mult;
            let snapped = (raw / (step * mult).max(1e-9)).round() * (step * mult).max(1e-9);
            Some(InspectorProposal::SetNumber(
                row.id,
                snapped.clamp(min, max),
            ))
        } else {
            None
        }
    }

    /// Keyboard navigation and incremental adjustment across visible non-collapsed inspector rows.
    pub fn handle_key(&mut self, groups: &[InspectorGroup], key: Key) -> Option<InspectorProposal> {
        let filter = self.filter.to_lowercase();
        let visible: Vec<&InspectorRow> = groups
            .iter()
            .filter(|g| !g.collapsed)
            .flat_map(|g| g.rows.iter())
            .filter(|r| filter.is_empty() || r.label.to_lowercase().contains(&filter))
            .collect();
        if visible.is_empty() {
            return None;
        }
        match key {
            Key::ArrowDown | Key::Tab => {
                let idx = self
                    .focused
                    .and_then(|id| visible.iter().position(|r| r.id == id))
                    .map(|i| (i + 1) % visible.len())
                    .unwrap_or(0);
                self.focused = Some(visible[idx].id);
                None
            }
            Key::ArrowUp | Key::BackTab => {
                let idx = self
                    .focused
                    .and_then(|id| visible.iter().position(|r| r.id == id))
                    .map(|i| (i + visible.len() - 1) % visible.len())
                    .unwrap_or(visible.len() - 1);
                self.focused = Some(visible[idx].id);
                None
            }
            Key::ArrowLeft | Key::ArrowRight | Key::Space | Key::Enter => {
                let row = visible.iter().find(|r| Some(r.id) == self.focused)?;
                if row.read_only {
                    return None;
                }
                let dir = if key == Key::ArrowLeft { -1.0 } else { 1.0 };
                match &row.value {
                    PropertyValue::Bool(v) if matches!(key, Key::Space | Key::Enter) => {
                        Some(InspectorProposal::SetBool(row.id, !v))
                    }
                    PropertyValue::Number { value, .. }
                        if matches!(key, Key::ArrowLeft | Key::ArrowRight) =>
                    {
                        Self::scrub_number(row, *value, dir, false)
                    }
                    PropertyValue::Enum { selected, options }
                        if !options.is_empty()
                            && matches!(key, Key::ArrowLeft | Key::ArrowRight) =>
                    {
                        let next = ((*selected as isize + dir as isize)
                            .rem_euclid(options.len() as isize))
                            as usize;
                        Some(InspectorProposal::SetEnum(row.id, next))
                    }
                    _ => None,
                }
            }
            Key::Backspace => {
                let row = visible.iter().find(|r| Some(r.id) == self.focused)?;
                (!row.read_only && row.modified).then_some(InspectorProposal::Reset(row.id))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_numeric_metadata_never_proposes_or_panics() {
        for (min, max, step) in [
            (4., 1., 1.),
            (0., f64::NAN, 1.),
            (0., 1., 0.),
            (0., 1., f64::INFINITY),
        ] {
            let row = InspectorRow::new(
                PropertyId(1),
                "Scale",
                PropertyValue::Number {
                    value: 1.,
                    min,
                    max,
                    step,
                    unit: "",
                },
            );
            assert!(InspectorState::scrub_number(&row, 1., 1., false).is_none());
        }
    }
    #[test]
    fn inspector_scrub_keyboard_readonly_and_reset() {
        let groups = vec![InspectorGroup {
            id: 1,
            title: "Transform".into(),
            collapsed: false,
            rows: vec![
                InspectorRow::new(
                    PropertyId(1),
                    "Exposure",
                    PropertyValue::Number {
                        value: 1.0,
                        min: -4.0,
                        max: 4.0,
                        step: 0.25,
                        unit: "EV",
                    },
                )
                .modified(true),
                InspectorRow::new(PropertyId(2), "Locked", PropertyValue::Bool(true))
                    .read_only(true),
                InspectorRow::new(PropertyId(3), "Blend", PropertyValue::Mixed("Mixed")),
            ],
        }];
        let mut st = InspectorState::default();
        assert_eq!(
            InspectorState::scrub_number(&groups[0].rows[0], 1.0, 4.0, false),
            Some(InspectorProposal::SetNumber(PropertyId(1), 2.0))
        );
        assert_eq!(
            InspectorState::scrub_number(&groups[0].rows[1], 1.0, 4.0, false),
            None
        );
        st.handle_key(&groups, Key::ArrowDown);
        assert_eq!(st.focused, Some(PropertyId(1)));
        assert_eq!(
            st.handle_key(&groups, Key::ArrowRight),
            Some(InspectorProposal::SetNumber(PropertyId(1), 1.25))
        );
        assert_eq!(
            st.handle_key(&groups, Key::Backspace),
            Some(InspectorProposal::Reset(PropertyId(1)))
        );
        st.handle_key(&groups, Key::ArrowDown);
        assert_eq!(st.focused, Some(PropertyId(2)));
        assert_eq!(st.handle_key(&groups, Key::Space), None);
    }

    #[test]
    fn scrub_precision_and_expressions() {
        let row = InspectorRow::new(
            PropertyId(10),
            "Width",
            PropertyValue::Number {
                value: 16.0,
                min: 0.0,
                max: 400.0,
                step: 1.0,
                unit: "px",
            },
        );
        assert_eq!(
            InspectorState::scrub_number_scaled(&row, 16.0, 2.0, ScrubPrecision::Fine),
            Some(InspectorProposal::SetNumber(PropertyId(10), 16.2))
        );
        // Coarse snaps to multiples of `step * 10` (`36.0 -> 40.0`, `20.0 + 20.0 = 40.0`).
        assert_eq!(
            InspectorState::scrub_number_scaled(&row, 16.0, 2.0, ScrubPrecision::Coarse),
            Some(InspectorProposal::SetNumber(PropertyId(10), 40.0))
        );
        assert_eq!(
            InspectorState::scrub_number_scaled(&row, 20.0, 2.0, ScrubPrecision::Coarse),
            Some(InspectorProposal::SetNumber(PropertyId(10), 40.0))
        );
        assert_eq!(
            parse_scrub_expression("1.5rem", 16.0, Some("px")),
            Some(24.0)
        );
        assert_eq!(parse_scrub_expression("+8", 16.0, Some("px")), Some(24.0));
    }
}
