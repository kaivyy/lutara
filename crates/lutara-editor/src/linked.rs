//! End-to-end linked interaction coordinator across visualization charts, heatmaps,
//! inspector panels, and workspace focus without duplicating application datasets.
use lutara_ui::{Action, Drawing, Subject, Target, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkedFocus {
    Chart,
    Heatmap,
    Inspector,
    Hierarchy,
}

/// Deterministic linked-interaction state implementing the Phase 4E-B/C/D cross-panel flow:
/// `Select series -> select time range -> inspect sample -> select heatmap cell/object -> update inspector -> focus related panel`.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkedInteraction {
    pub revision: u64,
    pub selected_series: Option<u64>,
    pub time_range: Option<[f64; 2]>,
    pub inspected_sample: Option<(u64, u64, [f64; 2])>,
    pub selected_cell: Option<(usize, usize)>,
    pub selected_object: Option<u64>,
    pub inspector_value: Option<f64>,
    pub focused_panel: LinkedFocus,
    pub invalid_rejections: u64,
}

impl Default for LinkedInteraction {
    fn default() -> Self {
        Self {
            revision: 1,
            selected_series: None,
            time_range: None,
            inspected_sample: None,
            selected_cell: None,
            selected_object: None,
            inspector_value: None,
            focused_panel: LinkedFocus::Chart,
            invalid_rejections: 0,
        }
    }
}

impl LinkedInteraction {
    pub fn select_series(&mut self, expected_rev: u64, series_id: u64, valid: bool) -> bool {
        if expected_rev != self.revision || !valid {
            self.invalid_rejections += 1;
            return false;
        }
        self.selected_series = Some(series_id);
        self.focused_panel = LinkedFocus::Chart;
        self.revision += 1;
        true
    }

    pub fn select_time_range(&mut self, expected_rev: u64, lo: f64, hi: f64) -> bool {
        if expected_rev != self.revision || !lo.is_finite() || !hi.is_finite() || lo >= hi {
            self.invalid_rejections += 1;
            return false;
        }
        self.time_range = Some([lo, hi]);
        self.revision += 1;
        true
    }

    pub fn inspect_sample(
        &mut self,
        expected_rev: u64,
        series_id: u64,
        index: u64,
        xy: [f64; 2],
    ) -> bool {
        if expected_rev != self.revision || !xy[0].is_finite() || !xy[1].is_finite() {
            self.invalid_rejections += 1;
            return false;
        }
        self.inspected_sample = Some((series_id, index, xy));
        self.inspector_value = Some(xy[1]);
        self.revision += 1;
        true
    }

    pub fn select_heatmap_cell(
        &mut self,
        expected_rev: u64,
        row: usize,
        col: usize,
        value: f64,
        max_rows: usize,
        max_cols: usize,
    ) -> bool {
        if expected_rev != self.revision || row >= max_rows || col >= max_cols || !value.is_finite()
        {
            self.invalid_rejections += 1;
            return false;
        }
        self.selected_cell = Some((row, col));
        self.inspector_value = Some(value);
        self.focused_panel = LinkedFocus::Inspector;
        self.revision += 1;
        true
    }

    pub fn apply_ui_drawing_action(
        &mut self,
        ui: &mut Ui,
        owner: Target,
        drawing: &Drawing,
        subject: Subject,
        value: f64,
    ) -> bool {
        if ui.perform(owner, Action::SelectSubject(subject)).is_none() {
            self.invalid_rejections += 1;
            return false;
        }
        let Some((t, s, _)) = ui.take_drawing_action() else {
            return false;
        };
        if t != owner || !drawing.items().iter().any(|i| i.subject == s) {
            self.invalid_rejections += 1;
            return false;
        }
        match s {
            Subject::Series(id) => self.select_series(self.revision, id, true),
            Subject::Sample { series, index } => {
                self.inspect_sample(self.revision, series, index, [index as f64, value])
            }
            Subject::Cell(r, c) => self.select_heatmap_cell(self.revision, r, c, value, 1024, 1024),
            Subject::Object(id) => {
                self.selected_object = Some(id);
                self.inspector_value = Some(value);
                self.focused_panel = LinkedFocus::Inspector;
                self.revision += 1;
                true
            }
            _ => false,
        }
    }

    pub fn cancel_active(&mut self) {
        self.time_range = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lutara_core::Rect;
    use lutara_ui::{Button, Card, Column, Role};

    #[test]
    fn linked_end_to_end_flow_with_stale_and_invalid_guards() {
        let mut ui = Ui::default();
        ui.set_view(
            Column::new("root", Rect::new(0, 0, 900, 600))
                .card(Card::new("Chart", Column::nested("chart").height(200)))
                .card(Card::new("Heatmap", Column::nested("heat").height(200)))
                .button(Button::themed("inspector_focus", "Inspector")),
        );
        let chart_t = ui
            .semantics()
            .find(|n| n.role == Role::Card && n.label == "Chart")
            .unwrap()
            .target;
        let heat_t = ui
            .semantics()
            .find(|n| n.role == Role::Card && n.label == "Heatmap")
            .unwrap()
            .target;
        let mut d_chart = ui.drawing(chart_t, 1).unwrap();
        d_chart
            .add_labelled(
                Subject::Series(1),
                Rect::new(10, 10, 100, 30),
                false,
                Some("Downstream"),
            )
            .unwrap();
        d_chart
            .add_labelled(
                Subject::Sample {
                    series: 1,
                    index: 42,
                },
                Rect::new(40, 40, 20, 20),
                false,
                Some("Sample 42"),
            )
            .unwrap();
        assert!(ui.attach_drawing(d_chart.clone()));

        let mut d_heat = ui.drawing(heat_t, 1).unwrap();
        d_heat
            .add_labelled(
                Subject::Cell(5, 8),
                Rect::new(10, 220, 40, 30),
                false,
                Some("F09"),
            )
            .unwrap();
        assert!(ui.attach_drawing(d_heat.clone()));

        let mut linked = LinkedInteraction::default();
        // 1. Select series via semantic action
        assert!(linked.apply_ui_drawing_action(
            &mut ui,
            chart_t,
            &d_chart,
            Subject::Series(1),
            0.0
        ));
        assert_eq!(linked.selected_series, Some(1));
        // 2. Stale revision rejected
        assert!(!linked.select_time_range(1, 0.2, 0.8));
        // 3. Valid time range accepted
        let r = linked.revision;
        assert!(linked.select_time_range(r, 0.2, 0.8));
        // 4. Inspect sample
        assert!(linked.apply_ui_drawing_action(
            &mut ui,
            chart_t,
            &d_chart,
            Subject::Sample {
                series: 1,
                index: 42
            },
            59.1
        ));
        assert_eq!(linked.inspector_value, Some(59.1));
        // 5. Select heatmap cell -> updates inspector & focuses Inspector panel
        assert!(linked.apply_ui_drawing_action(
            &mut ui,
            heat_t,
            &d_heat,
            Subject::Cell(5, 8),
            94.7
        ));
        assert_eq!(linked.selected_cell, Some((5, 8)));
        assert_eq!(linked.inspector_value, Some(94.7));
        assert_eq!(linked.focused_panel, LinkedFocus::Inspector);
        // 6. Focus related panel control via semantic Action::Focus
        let insp_btn = ui
            .semantics()
            .find(|n| n.label == "Inspector")
            .unwrap()
            .target;
        let _ = ui.perform(insp_btn, Action::Focus);
        assert!(ui.semantics().any(|n| n.label == "Inspector" && n.focused));
        // 7. Invalid ID rejected cleanly
        assert!(!linked.apply_ui_drawing_action(
            &mut ui,
            heat_t,
            &d_heat,
            Subject::Cell(99, 99),
            0.0
        ));
        assert_eq!(linked.invalid_rejections, 2);
    }
}
