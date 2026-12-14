//! A drag starts from the original object frame, independent of pointer sampling rate.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Corner { right: bool, bottom: bool },
    Edge { horizontal: bool, positive: bool },
    Rotate,
}

/// A logical rectangle, transformed into view space. Handles keep their view size.
#[derive(Clone, Copy)]
pub struct Handles {
    size: Point,
    transform: Affine,
}

impl Handles {
    pub fn new(size: Point, transform: Affine) -> Option<Self> {
        transform.inverse()?;
        if !size.iter().all(|v| (0.001..=1e9).contains(v)) {
            return None;
        }
        let h = Self { size, transform };
        h.points()
            .into_iter()
            .all(|(_, p)| p.iter().all(|x| x.abs() < 1e7))
            .then_some(h)
    }
    pub fn pivot(self) -> Point {
        self.transform.map([self.size[0] * 0.5, self.size[1] * 0.5])
    }
    fn points(self) -> [(Handle, Point); 9] {
        let [w, h] = self.size;
        let top = self.transform.map([w * 0.5, 0.]);
        let [a, b, c, d, _, _] = self.transform.0;
        let k = (a * d - b * c).signum() * 24. / a.hypot(b);
        let corner = |right, bottom| {
            (
                Handle::Corner { right, bottom },
                self.transform
                    .map([if right { w } else { 0. }, if bottom { h } else { 0. }]),
            )
        };
        [
            corner(false, false),
            corner(true, false),
            corner(true, true),
            corner(false, true),
            (
                Handle::Edge {
                    horizontal: false,
                    positive: false,
                },
                top,
            ),
            (
                Handle::Edge {
                    horizontal: true,
                    positive: true,
                },
                self.transform.map([w, h * 0.5]),
            ),
            (
                Handle::Edge {
                    horizontal: false,
                    positive: true,
                },
                self.transform.map([w * 0.5, h]),
            ),
            (
                Handle::Edge {
                    horizontal: true,
                    positive: false,
                },
                self.transform.map([0., h * 0.5]),
            ),
            (Handle::Rotate, [top[0] + b * k, top[1] - a * k]),
        ]
    }
    pub fn hit(self, p: Point) -> Option<Handle> {
        self.points()
            .into_iter()
            .find(|(_, q)| (p[0] - q[0]).hypot(p[1] - q[1]) <= 7.)
            .map(|t| t.0)
    }
    /// Paint crisp white-filled, accent-stroked 8-point transform handles + rotation knob + pivot.
    pub fn draw(self, c: &mut Canvas<'_>, color: Color) -> DrawResult {
        let pts = self.points();
        let [a, b, d, e] = [pts[0].1, pts[1].1, pts[2].1, pts[3].1];
        let top = pts[4].1;
        let rot = pts[8].1;
        let mut lines = Path::polyline(&[a, b, d, e]);
        lines.close().move_to(top).line_to(rot);
        c.draw(&lines, Ink::Stroke(Stroke::new(1.4)), color)?;
        let white = Color::rgb(255, 255, 255);
        for (handle, p) in pts {
            if handle == Handle::Rotate {
                c.draw(&Path::ellipse(p, [5.0, 5.0])?, Ink::Fill, white)?;
                c.draw(
                    &Path::ellipse(p, [5.0, 5.0])?,
                    Ink::Stroke(Stroke::new(1.5)),
                    color,
                )?;
            } else {
                let s = if matches!(handle, Handle::Corner { .. }) {
                    4.0
                } else {
                    3.2
                };
                let sq = Path::rectangle([p[0] - s, p[1] - s], [s * 2.0, s * 2.0], 1.5)?;
                c.draw(&sq, Ink::Fill, white)?;
                c.draw(&sq, Ink::Stroke(Stroke::new(1.5)), color)?;
            }
        }
        // Subtle center pivot crosshair
        let piv = self.pivot();
        let mut cross = Path::new();
        cross
            .move_to([piv[0] - 4.0, piv[1]])
            .line_to([piv[0] + 4.0, piv[1]])
            .move_to([piv[0], piv[1] - 4.0])
            .line_to([piv[0], piv[1] + 4.0]);
        c.draw(&cross, Ink::Stroke(Stroke::new(1.2)), color.opacity(185))?;
        Ok(())
    }
    /// Return a new local-to-view transform. The opposite corner/edge stays fixed.
    /// Reject flips, singular scales and a rotation at the center.
    pub fn drag(self, handle: Handle, p: Point) -> Option<Affine> {
        let [w, h] = self.size;
        let t = match handle {
            Handle::Corner { right, bottom } => {
                let [x, y] = self.transform.inverse()?.map(p);
                let ax = if right { 0. } else { w };
                let ay = if bottom { 0. } else { h };
                let sx = (x - ax) / (w - 2. * ax);
                let sy = (y - ay) / (h - 2. * ay);
                if sx <= 0. || sy <= 0. {
                    return None;
                }
                Affine::default()
                    .translate(-ax, -ay)
                    .scale(sx, sy)
                    .translate(ax, ay)
                    .then(self.transform)
            }
            Handle::Edge {
                horizontal,
                positive,
            } => {
                let [x, y] = self.transform.inverse()?.map(p);
                if horizontal {
                    let ax = if positive { 0. } else { w };
                    let sx = (x - ax) / (w - 2. * ax);
                    if sx <= 0. {
                        return None;
                    }
                    Affine::default()
                        .translate(-ax, 0.)
                        .scale(sx, 1.)
                        .translate(ax, 0.)
                        .then(self.transform)
                } else {
                    let ay = if positive { 0. } else { h };
                    let sy = (y - ay) / (h - 2. * ay);
                    if sy <= 0. {
                        return None;
                    }
                    Affine::default()
                        .translate(0., -ay)
                        .scale(1., sy)
                        .translate(0., ay)
                        .then(self.transform)
                }
            }
            Handle::Rotate => {
                let [x, y] = self.transform.map([w / 2., h / 2.]);
                if (p[0] - x).hypot(p[1] - y) < 1. {
                    return None;
                }
                let [u, v] = self.points()[8].1;
                let a = (p[1] - y).atan2(p[0] - x) - (v - y).atan2(u - x);
                self.transform.translate(-x, -y).rotate(a).translate(x, y)
            }
        };
        Self::new(self.size, t).map(|h| h.transform)
    }
}
#[test]
fn anchored_drag() {
    let h = Handles::new([100., 50.], Affine::default().translate(20., 20.)).unwrap();
    let c = h.hit([120., 70.]).unwrap();
    let t = h.drag(c, [170., 120.]).unwrap();
    assert_eq!(t.map([100., 50.]), [170., 120.]);
    assert_eq!(t.map([0., 0.]), [20., 20.]);
    assert!(h.drag(c, [0., 0.]).is_none());
    let r = h.drag(Handle::Rotate, [120., 45.]).unwrap();
    assert!((r.map([50., 25.])[0] - 70.).abs() < 1e-9);
}
