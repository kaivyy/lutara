use super::*;

/// Keys and clips are queried by the application using visible_time and tracks.
/// Local subtraction keeps long integer timestamps precise before scaling.
#[derive(Clone, Copy)]
pub struct Timeline {
    view: View,
    first: i64,
    scale: f64,
    row: i32,
    pub first_track: usize,
}
impl Timeline {
    pub fn new(bounds: Rect, first: i64, pixels_per_tick: f64, row_height: i32) -> Option<Self> {
        if !(1e-8..=4096.).contains(&pixels_per_tick) || !(4..=4096).contains(&row_height) {
            return None;
        }
        Some(Self {
            view: View::new(bounds)?,
            first,
            scale: pixels_per_tick,
            row: row_height,
            first_track: 0,
        })
    }
    pub fn x(self, t: i64) -> f64 {
        self.view.l as f64 + t.saturating_sub(self.first) as f64 * self.scale
    }
    pub fn time(self, x: f64, snap: u32) -> Option<i64> {
        if !x.is_finite() {
            return None;
        }
        let t = self
            .first
            .checked_add(((x - self.view.l as f64) / self.scale).round() as i64)?;
        let k = i64::from(snap.max(1));
        let rem = t.rem_euclid(k);
        t.checked_add(if rem * 2 >= k { k - rem } else { -rem })
    }
    pub fn visible_time(self) -> std::ops::RangeInclusive<i64> {
        self.first
            ..=self
                .first
                .saturating_add((self.view.w as f64 / self.scale).ceil() as i64)
    }
    pub fn tracks(self, count: usize) -> std::ops::Range<usize> {
        self.first_track.min(count)
            ..self
                .first_track
                .saturating_add(((self.view.h + self.row - 1) / self.row) as usize)
                .min(count)
    }
    pub fn block(self, track: usize, from: i64, to: i64) -> Option<Rect> {
        let v = self.view;
        if from >= to || !self.tracks(usize::MAX).contains(&track) {
            return None;
        }
        let x = (self.x(from).floor() as i32).max(v.l);
        let end = (self.x(to).ceil() as i32).min(v.l + v.w);
        if end <= x {
            return None;
        }
        Rect::new(
            x,
            v.t + (track - self.first_track) as i32 * self.row + 1,
            end - x,
            self.row - 2,
        )
        .intersect(v.rect)
    }
    pub fn marker(self, scene: &mut Scene, t: i64, color: Color) {
        let v = self.view;
        scene.rect(
            Rect::new(self.x(t).round() as i32, v.t, 2, v.h),
            v.rect,
            color,
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GraphNode {
    pub id: u64,
    pub rect: Rect,
}
impl GraphNode {
    pub fn port(self, output: bool) -> Point {
        let [x, y, r, b] = self.rect.edges();
        [
            if output { r } else { x } as f64,
            (y as f64 + b as f64) * 0.5,
        ]
    }
    pub fn hit(self, p: Point) -> Option<Subject> {
        for output in [false, true] {
            let q = self.port(output);
            if (p[0] - q[0]).hypot(p[1] - q[1]) <= 8. {
                return Some(Subject::Port {
                    node: self.id,
                    output,
                });
            }
        }
        inside(self.rect, p).then_some(Subject::Node(self.id))
    }
    pub fn connection(self, end: Point) -> Path {
        let p = self.port(true);
        let bend = ((end[0] - p[0]).abs() * 0.48).clamp(32., 250.);
        let mut path = Path::new();
        path.move_to(p)
            .cubic([p[0] + bend, p[1]], [end[0] - bend, end[1]], end);
        path
    }
}
/// Validate both endpoints against the current application snapshot.
pub fn connect(
    from: Subject,
    to: Subject,
    mut exists: impl FnMut(u64) -> bool,
) -> Option<(u64, u64)> {
    let (
        Subject::Port {
            node: a,
            output: true,
        },
        Subject::Port {
            node: b,
            output: false,
        },
    ) = (from, to)
    else {
        return None;
    };
    (a != b && exists(a) && exists(b)).then_some((a, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_timeline() {
        let t = Timeline::new(Rect::new(20, 0, 600, 120), 1 << 58, 2., 40).unwrap();
        assert_eq!(t.time(t.x((1 << 58) + 9), 1), Some((1 << 58) + 9));
        assert_eq!(t.tracks(1_000_000), 0..3);
        assert!(t.block(4, 0, i64::MAX).is_none());
        assert_eq!(
            t.block(0, i64::MIN, i64::MAX).unwrap().edges(),
            [20, 1, 620, 39]
        );
    }
    #[test]
    fn ports() {
        let n = GraphNode {
            id: 7,
            rect: Rect::new(5, 5, 100, 40),
        };
        let a = n.hit([105., 25.]).unwrap();
        let b = Subject::Port {
            node: 10,
            output: false,
        };
        assert_eq!(connect(a, b, |_| true), Some((7, 10)));
        assert_eq!(connect(a, b, |i| i == 7), None);
        assert_eq!(connect(b, a, |_| true), None);
    }
    #[test]
    fn clipping_and_capture() {
        let mut ptr = Pointer::default();
        let t = Affine::default().zoom([12., 4.], 2.).unwrap();
        let v = View::new(Rect::new(0, 0, 50, 50)).unwrap();
        assert_eq!(
            ptr.input(Input::PointerDown { x: 12, y: 4 }, v, t, |_| Some(
                Subject::Playhead
            )),
            Some(Gesture::Press(Some(Subject::Playhead), [12., 4.]))
        );
        assert!(matches!(
            ptr.input(Input::PointerMove { x: 150, y: 4 }, v, t, |_| None),
            Some(Gesture::Drag(..))
        ));
        assert_eq!(
            ptr.input(Input::Cancel, v, t, |_| None),
            Some(Gesture::Cancel)
        );
        assert_eq!(
            ptr.input(Input::PointerUp { x: 14, y: 4 }, v, t, |_| None),
            None
        );
    }
    #[test]
    fn visible_matrix() {
        let mut h = Heatmap::new(Rect::new(0, 0, 123, 77), 1_000_000, 1_000_000, [10, 8]).unwrap();
        h.origin = [1200, 7500];
        assert_eq!(
            h.cells(|r, c, b| {
                let [x, y, _, _] = b.edges();
                assert_eq!(h.hit(x, y), Some((r, c)))
            }),
            Ok(130)
        );
        let x = Axis::new(-3., 5.).unwrap();
        let c = Chart::new(Rect::new(0, 0, 123, 77), x, x).unwrap();
        assert_eq!(c.value(c.map([1., 1.]).unwrap()), [1., 1.]);
    }
}

/// The original range remains authoritative for the entire drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipDrag {
    Start,
    Move,
    End,
}

impl Timeline {
    pub fn edit(
        self,
        range: [i64; 2],
        part: ClipDrag,
        anchor_x: f64,
        x: f64,
        snap: u32,
    ) -> Option<[i64; 2]> {
        let [a, b] = range;
        if a >= b {
            return None;
        }
        let t = self.time(x, snap)?;
        match part {
            ClipDrag::Start => Some([t.min(b - 1), b]),
            ClipDrag::End => Some([a, t.max(a + 1)]),
            ClipDrag::Move => {
                let dx = t.checked_sub(self.time(anchor_x, snap)?)?;
                Some([a.checked_add(dx)?, b.checked_add(dx)?])
            }
        }
    }
    pub fn ruler(self, scene: &mut Scene, interval: u32, tick: i32, color: Color) -> DrawResult {
        let v = self.view;
        let spacing = i64::from(interval);
        if spacing == 0 || spacing as f64 * self.scale < 4. || tick < 1 {
            return Err(DrawError::Invalid);
        }
        let mut t = self.first;
        let rem = t.rem_euclid(spacing);
        if rem != 0 {
            let Some(next) = t.checked_add(spacing - rem) else {
                return Ok(());
            };
            t = next
        }
        while t <= *self.visible_time().end() {
            scene.rect(
                Rect::new(self.x(t).round() as i32, v.t, 1, tick),
                v.rect,
                color,
            );
            let Some(next) = t.checked_add(spacing) else {
                break;
            };
            t = next;
        }
        Ok(())
    }
}

impl GraphNode {
    /// Return a proposed position. Resolve the node ID in the current graph
    /// before applying a change. Coordinates are world units, after inversion.
    pub fn moved(self, delta: Point, snap: u16) -> Option<Self> {
        let [l, t, r, b] = self.rect.edges();
        let step = f64::from(snap.max(1));
        let pos = |v: f64| {
            let x = (v / step).round() * step;
            (x.abs() <= i32::MAX as f64).then_some(x as i32)
        };
        let x = pos(l as f64 + delta[0])?;
        let y = pos(t as f64 + delta[1])?;
        let w = r.checked_sub(l)?;
        let h = b.checked_sub(t)?;
        x.checked_add(w)?;
        y.checked_add(h)?;
        Some(Self {
            id: self.id,
            rect: Rect::new(x, y, w, h),
        })
    }
}

#[test]
fn snapping_and_clamping() {
    let tl = Timeline::new(Rect::new(0, 0, 800, 100), 0, 2., 40).unwrap();
    assert_eq!(
        tl.edit([10, 30], ClipDrag::Move, 10., 30., 5),
        Some([20, 40])
    );
    assert_eq!(tl.edit([10, 30], ClipDrag::End, 0., -1., 1), Some([10, 11]));
    assert_eq!(
        tl.edit([10, 30], ClipDrag::Start, 0., 100., 1),
        Some([29, 30])
    );
    let mut n = GraphNode {
        id: 22,
        rect: Rect::new(0, 0, 150, 90),
    };
    for _ in 0..1000 {
        n = n.moved([5., 3.], 8).unwrap()
    }
    assert_eq!(n.rect.edges(), [8000, 0, 8150, 90]);
}
