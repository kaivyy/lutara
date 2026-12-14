//! A drag starts from the original object frame, independent of pointer sampling rate.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Corner { right: bool, bottom: bool },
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
    fn points(self) -> [(Handle, Point); 5] {
        let [w, h] = self.size;
        let top = self.transform.map([w * 0.5, 0.]);
        let [a, b, c, d, _, _] = self.transform.0;
        let k = (a * d - b * c).signum() * 22. / a.hypot(b);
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
            (Handle::Rotate, [top[0] + b * k, top[1] - a * k]),
        ]
    }
    pub fn hit(self, p: Point) -> Option<Handle> {
        self.points()
            .into_iter()
            .find(|(_, q)| (p[0] - q[0]).hypot(p[1] - q[1]) <= 6.)
            .map(|t| t.0)
    }
    /// Paint in view space after the transformed content scope has closed.
    pub fn draw(self, c: &mut Canvas<'_>, color: Color) -> DrawResult {
        let [a, b, d, e, r] = self.points().map(|(_, p)| p);
        let mut lines = Path::polyline(&[a, b, d, e]);
        lines
            .close()
            .move_to(self.transform.map([self.size[0] / 2., 0.]))
            .line_to(r);
        c.draw(&lines, Ink::Stroke(Stroke::new(1.25)), color)?;
        for p in [a, b, d, e, r] {
            c.draw(&Path::ellipse(p, [3.5; 2])?, Ink::Fill, color)?;
        }
        Ok(())
    }
    /// Return a new local-to-view transform. The opposite corner stays fixed.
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
            Handle::Rotate => {
                let [x, y] = self.transform.map([w / 2., h / 2.]);
                if (p[0] - x).hypot(p[1] - y) < 1. {
                    return None;
                }
                let [u, v] = self.points()[4].1;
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
