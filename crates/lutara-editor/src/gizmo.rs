//! Advanced canvas & editor interaction: alignment guides, magnetic snap,
//! 2D/3D transform gizmos, marquee selection, and logical pen pressure/tilt modulation.
use lutara_core::Rect;
use lutara_ui::{Input, PenPhase};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GizmoMode {
    Translate,
    Rotate,
    Scale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GizmoAxis {
    X,
    Y,
    Z,
    XY,
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlignmentGuide {
    pub vertical: bool,
    pub position: f64,
    pub span: [f64; 2],
}

/// Magnetic edge/center alignment snap engine against an artboard and sibling boxes.
#[derive(Clone, Debug)]
pub struct SnapGuides {
    pub threshold: f64,
    pub grid_step: f64,
}

impl Default for SnapGuides {
    fn default() -> Self {
        Self {
            threshold: 6.0,
            grid_step: 8.0,
        }
    }
}

impl SnapGuides {
    /// Snap `moving` against `targets` (artboard + sibling bounds), returning `(snapped_rect, active_guides)`.
    pub fn snap_rect(&self, moving: Rect, targets: &[Rect]) -> (Rect, Vec<AlignmentGuide>) {
        let [ml, mt, mr, mb] = moving.edges();
        let mw = (mr - ml) as f64;
        let mh = (mb - mt) as f64;
        let mxs = [ml as f64, ml as f64 + mw * 0.5, mr as f64];
        let mys = [mt as f64, mt as f64 + mh * 0.5, mb as f64];
        let mut best_dx = None::<(f64, AlignmentGuide)>;
        let mut best_dy = None::<(f64, AlignmentGuide)>;
        for t in targets {
            let [tl, tt, tr, tb] = t.edges();
            let txs = [tl as f64, (tl + tr) as f64 * 0.5, tr as f64];
            let tys = [tt as f64, (tt + tb) as f64 * 0.5, tb as f64];
            for mx in mxs {
                for tx in txs {
                    let dx = tx - mx;
                    if dx.abs() <= self.threshold
                        && best_dx.as_ref().is_none_or(|(b, _)| dx.abs() < b.abs())
                    {
                        best_dx = Some((
                            dx,
                            AlignmentGuide {
                                vertical: true,
                                position: tx,
                                span: [mt.min(tt) as f64, mb.max(tb) as f64],
                            },
                        ));
                    }
                }
            }
            for my in mys {
                for ty in tys {
                    let dy = ty - my;
                    if dy.abs() <= self.threshold
                        && best_dy.as_ref().is_none_or(|(b, _)| dy.abs() < b.abs())
                    {
                        best_dy = Some((
                            dy,
                            AlignmentGuide {
                                vertical: false,
                                position: ty,
                                span: [ml.min(tl) as f64, mr.max(tr) as f64],
                            },
                        ));
                    }
                }
            }
        }
        let mut guides = Vec::new();
        let nx = if let Some((dx, g)) = best_dx {
            guides.push(g);
            (ml as f64 + dx).round() as i32
        } else {
            ml
        };
        let ny = if let Some((dy, g)) = best_dy {
            guides.push(g);
            (mt as f64 + dy).round() as i32
        } else {
            mt
        };
        (Rect::new(nx, ny, mr - ml, mb - mt), guides)
    }
}

/// Reusable 2D transform gizmo (`Translate` X/Y arrows + XY plane, `Rotate` ring, `Scale` handles).
#[derive(Clone, Copy, Debug)]
pub struct TransformGizmo2D {
    pub origin: [f64; 2],
    pub radius: f64,
    pub mode: GizmoMode,
}

impl TransformGizmo2D {
    pub fn hit(self, p: [f64; 2]) -> Option<GizmoAxis> {
        let dx = p[0] - self.origin[0];
        let dy = p[1] - self.origin[1];
        let dist = dx.hypot(dy);
        match self.mode {
            GizmoMode::Translate | GizmoMode::Scale => {
                if (6.0..=22.0).contains(&dx) && (-22.0..=-6.0).contains(&dy) {
                    return Some(GizmoAxis::XY);
                }
                if dx >= 0.0 && dx <= self.radius + 10.0 && dy.abs() <= 8.0 {
                    return Some(GizmoAxis::X);
                }
                if dy <= 0.0 && -dy <= self.radius + 10.0 && dx.abs() <= 8.0 {
                    return Some(GizmoAxis::Y);
                }
                if dist <= 10.0 {
                    return Some(GizmoAxis::Free);
                }
                None
            }
            GizmoMode::Rotate => {
                if (dist - self.radius).abs() <= 8.0 {
                    Some(GizmoAxis::Z)
                } else {
                    None
                }
            }
        }
    }

    pub fn constrain_delta(axis: GizmoAxis, delta: [f64; 2]) -> [f64; 2] {
        match axis {
            GizmoAxis::X => [delta[0], 0.0],
            GizmoAxis::Y => [0.0, delta[1]],
            GizmoAxis::Z | GizmoAxis::XY | GizmoAxis::Free => delta,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GizmoState {
    pub mode: Option<GizmoMode>,
    pub active_axis: Option<GizmoAxis>,
}

/// Rectangular marquee drag helper with deterministic cancel support.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarqueeSelection {
    anchor: Option<[i32; 2]>,
    current: Option<[i32; 2]>,
}

impl MarqueeSelection {
    pub fn begin(&mut self, p: [i32; 2]) {
        self.anchor = Some(p);
        self.current = Some(p);
    }

    pub fn update(&mut self, p: [i32; 2]) -> Option<Rect> {
        if self.anchor.is_some() {
            self.current = Some(p);
        }
        self.rect()
    }

    pub fn finish(&mut self) -> Option<Rect> {
        let r = self.rect();
        self.cancel();
        r
    }

    pub fn cancel(&mut self) {
        self.anchor = None;
        self.current = None;
    }

    pub fn rect(&self) -> Option<Rect> {
        let (a, b) = (self.anchor?, self.current?);
        let l = a[0].min(b[0]);
        let t = a[1].min(b[1]);
        let w = (a[0] - b[0]).abs();
        let h = (a[1] - b[1]).abs();
        (w > 0 && h > 0).then(|| Rect::new(l, t, w, h))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenSample {
    pub position: [f64; 2],
    pub pressure: f32,
    pub tilt_deg: [f32; 2],
    pub phase: PenPhase,
}

/// Logical/synthetic pen pressure and tilt modulation helper.
/// Physical stylus/tablet delivery remains a separate platform qualification gate.
#[derive(Clone, Copy, Debug)]
pub struct PenStrokeMod {
    pub min_width: f32,
    pub max_width: f32,
    pub tilt_scale: f32,
}

impl Default for PenStrokeMod {
    fn default() -> Self {
        Self {
            min_width: 1.0,
            max_width: 14.0,
            tilt_scale: 0.35,
        }
    }
}

impl PenStrokeMod {
    pub fn from_input(input: Input<'_>) -> Option<PenSample> {
        if let Input::Pen {
            x,
            y,
            pressure_q16,
            tilt_x,
            tilt_y,
            phase,
        } = input
        {
            Some(PenSample {
                position: [x as f64, y as f64],
                pressure: f32::from(pressure_q16) / 65535.0,
                tilt_deg: [f32::from(tilt_x) * 0.1, f32::from(tilt_y) * 0.1],
                phase,
            })
        } else {
            None
        }
    }

    pub fn stroke_width(self, sample: PenSample) -> f32 {
        let base =
            self.min_width + (self.max_width - self.min_width) * sample.pressure.clamp(0.0, 1.0);
        let tilt = (sample.tilt_deg[0].hypot(sample.tilt_deg[1]) / 90.0).clamp(0.0, 1.0);
        base * (1.0 + tilt * self.tilt_scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_gizmo_marquee_and_synthetic_pen() {
        let guides = SnapGuides::default();
        let (snapped, active) =
            guides.snap_rect(Rect::new(103, 50, 80, 40), &[Rect::new(100, 10, 200, 100)]);
        assert_eq!(snapped.edges()[0], 100);
        assert_eq!(active.len(), 1);
        assert!(active[0].vertical);

        let gz = TransformGizmo2D {
            origin: [100.0, 100.0],
            radius: 48.0,
            mode: GizmoMode::Translate,
        };
        assert_eq!(gz.hit([132.0, 100.0]), Some(GizmoAxis::X));
        assert_eq!(gz.hit([100.0, 68.0]), Some(GizmoAxis::Y));
        assert_eq!(gz.hit([114.0, 86.0]), Some(GizmoAxis::XY));
        assert_eq!(
            TransformGizmo2D::constrain_delta(GizmoAxis::X, [12.0, -9.0]),
            [12.0, 0.0]
        );

        let mut mq = MarqueeSelection::default();
        mq.begin([20, 30]);
        assert_eq!(mq.update([50, 70]), Some(Rect::new(20, 30, 30, 40)));
        mq.cancel();
        assert_eq!(mq.rect(), None);

        let pen = Input::pen(42, 84, 0.5, 30.0, 0.0, PenPhase::Move);
        let sample = PenStrokeMod::from_input(pen).unwrap();
        let w = PenStrokeMod::default().stroke_width(sample);
        assert!(w > 7.5 && w < 9.5);
    }
}
