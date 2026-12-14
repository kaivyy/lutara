use super::*;
#[derive(Clone, Copy)]
pub struct Chart {
    pub view: View,
    pub x: Axis,
    pub y: Axis,
}
impl Chart {
    pub fn new(rect: Rect, x: Axis, y: Axis) -> Option<Self> {
        Some(Self {
            view: View::new(rect)?,
            x,
            y,
        })
    }
    pub fn map(self, [x, y]: Point) -> Option<Point> {
        let v = self.view;
        Some([
            v.l as f64 + self.x.fraction(x)? * f64::from(v.w - 1),
            v.t as f64 + (1. - self.y.fraction(y)?) * f64::from(v.h - 1),
        ])
    }
    pub fn value(self, [x, y]: Point) -> Point {
        let v = self.view;
        [
            self.x.value((x - v.l as f64) / f64::from((v.w - 1).max(1))),
            self.y
                .value(1. - (y - v.t as f64) / f64::from((v.h - 1).max(1))),
        ]
    }
    pub fn axes(
        self,
        scene: &mut Scene,
        text: &mut TextEngine,
        grid: Color,
        labels: TextStyle,
        format: impl Fn(bool, f64) -> String,
    ) -> std::io::Result<()> {
        let v = self.view;
        for (i, t) in self.x.ticks((v.w / 105) as usize).enumerate() {
            let x = v.l + (v.w - 1) * i as i32 / (v.w / 105).max(1);
            scene.rect(Rect::new(x, v.t, 1, v.h), v.rect, grid);
            let b = Rect::new(x - 14, v.t + v.h + 7, 92, 24);
            text.append_text(scene, &format(true, t), labels, b, b)?;
        }
        for (i, t) in self.y.ticks((v.h / 75) as usize).enumerate() {
            let y = v.t + v.h - 1 - (v.h - 1) * i as i32 / (v.h / 75).max(1);
            scene.rect(Rect::new(v.l, y, v.w, 1), v.rect, grid);
            let b = Rect::new(v.l - 62, y - 12, 58, 24);
            text.append_text(scene, &format(false, t), labels, b, b)?;
        }
        Ok(())
    }
    /// Decimated series. Explicit gaps break the stroke. Use repeated calls for overlays.
    pub fn trace(
        self,
        canvas: &mut Canvas<'_>,
        samples: &(impl Samples + ?Sized),
        style: Trace,
    ) -> DrawResult<usize> {
        let pts = envelope(
            samples,
            self.x,
            (self.view.w as usize).min(if style.step { 950 } else { 1900 }),
        );
        let mut path = Path::new();
        let mut prev = None;
        for p in &pts {
            if p.start {
                prev = None
            }
            let Some(q) = self.map(p.xy) else {
                prev = None;
                continue;
            };
            if let Some(y) = prev {
                if style.step {
                    path.line_to([q[0], y]);
                }
                path.line_to(q);
            } else {
                path.move_to(q);
            }
            prev = Some(q[1])
        }
        // Keep the segments crossing the left and right edges even if the
        // visible interval lies entirely between two original samples.
        let visible = samples.visible(self.x);
        let mut bridge = false;
        for i in [visible.start, visible.end] {
            if i == 0 || i >= samples.len() {
                continue;
            }
            let (Some([x0, y0]), Some([x1, y1])) =
                (self.map(samples.sample(i - 1)), self.map(samples.sample(i)))
            else {
                continue;
            };
            let a = x0.max(self.view.l as f64);
            let b = x1.min((self.view.l + self.view.w - 1) as f64);
            if b <= a {
                continue;
            }
            let y = |x| {
                if style.step {
                    y0
                } else {
                    y0 + (y1 - y0) * ((x - x0) / (x1 - x0))
                }
            };
            path.move_to([a, y(a)]).line_to([b, y(b)]);
            if style.step && b == x1 {
                path.line_to([x1, y1]);
            }
            bridge = true;
            if visible.is_empty() {
                break;
            }
        }
        if pts.len() > 1 || bridge {
            canvas.scoped(Affine::default(), self.view.rect, 255, |c| {
                c.draw(&path, Ink::Stroke(Stroke::new(style.width)), style.color)
            })?
        }
        Ok(pts.len())
    }
    /// Upper/lower samples, in X order. Equal lower values give an area.
    pub fn band(self, c: &mut Canvas<'_>, points: &[[f64; 3]], color: Color) -> DrawResult {
        if points.len() > 4095 {
            return Err(DrawError::Complexity);
        }
        let mut path = Path::new();
        for (i, &[x, lo, hi]) in points.iter().enumerate() {
            if lo > hi {
                return Err(DrawError::Invalid);
            }
            let q = self.map([x, hi]).ok_or(DrawError::Invalid)?;
            if i == 0 {
                path.move_to(q);
            } else {
                path.line_to(q);
            }
        }
        for &[x, lo, _] in points.iter().rev() {
            path.line_to(self.map([x, lo]).ok_or(DrawError::Invalid)?);
        }
        c.scoped(Affine::default(), self.view.rect, 255, |c| {
            c.draw(path.close(), Ink::Fill, color)
        })
    }
    /// Data-space interval. Stack with adjacent Y limits or group by splitting X.
    pub fn bar(self, scene: &mut Scene, from: Point, to: Point, color: Color) {
        if let (Some(a), Some(b)) = (self.map(from), self.map(to)) {
            let [x, y] = a.map(|v| v.round() as i32);
            let [r, d] = b.map(|v| v.round() as i32);
            scene.rect(
                Rect::new(
                    x.min(r),
                    y.min(d),
                    r.max(x).saturating_sub(x.min(r)),
                    d.max(y).saturating_sub(y.min(d)),
                ),
                self.view.rect,
                color,
            )
        }
    }
    pub fn scatter(
        self,
        scene: &mut Scene,
        visible: &[Point],
        radius: u8,
        color: Color,
    ) -> DrawResult {
        if visible.len() > 8192 {
            return Err(DrawError::Complexity);
        }
        let r = i32::from(radius);
        for &p in visible {
            if let Some([x, y]) = self.map(p)
                && inside(self.view.rect, [x, y])
            {
                scene.rounded_rect(
                    Rect::new(x as i32 - r, y as i32 - r, 2 * r + 1, 2 * r + 1),
                    self.view.rect,
                    radius,
                    color,
                )
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct Trace {
    pub color: Color,
    pub width: f32,
    pub step: bool,
}
impl Trace {
    pub fn line(color: Color) -> Self {
        Self {
            color,
            width: 2.,
            step: false,
        }
    }
}

pub struct ColorMap<'a> {
    pub colors: &'a [Color],
    pub domain: Axis,
    pub discrete: bool,
    pub missing: Color,
}
impl ColorMap<'_> {
    pub fn color(&self, value: f64) -> Color {
        let Some(t) = self.domain.fraction(value) else {
            return self.missing;
        };
        let n = self.colors.len();
        if !(2..=256).contains(&n) {
            return self.missing;
        }
        let t = t.clamp(0., 1.);
        if self.discrete {
            return self.colors[((t * n as f64) as usize).min(n - 1)];
        }
        let u = t * (n - 1) as f64;
        let i = u as usize;
        self.colors[i].mix(
            self.colors[(i + 1).min(n - 1)],
            (255. * u.fract()).round() as u8,
        )
    }
}
pub struct Heatmap {
    view: View,
    rows: usize,
    cols: usize,
    cell: [i32; 2],
    pub origin: [usize; 2],
}
impl Heatmap {
    pub fn new(rect: Rect, rows: usize, cols: usize, cell: [i32; 2]) -> Option<Self> {
        if !cell.iter().all(|s| (1..=8192).contains(s)) {
            return None;
        }
        Some(Self {
            view: View::new(rect)?,
            rows,
            cols,
            cell,
            origin: [0; 2],
        })
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        let v = self.view;
        if !v.rect.contains(x, y) {
            return None;
        }
        let r = self.origin[0].checked_add(((y - v.t) / self.cell[1]) as usize)?;
        let c = self.origin[1].checked_add(((x - v.l) / self.cell[0]) as usize)?;
        (r < self.rows && c < self.cols).then_some((r, c))
    }
    pub fn cells(&self, mut visit: impl FnMut(usize, usize, Rect)) -> DrawResult<usize> {
        let v = self.view;
        let [w, h] = self.cell;
        let nr = self
            .rows
            .saturating_sub(self.origin[0])
            .min(((v.h + h - 1) / h) as usize);
        let nc = self
            .cols
            .saturating_sub(self.origin[1])
            .min(((v.w + w - 1) / w) as usize);
        if nr * nc > 16384 {
            return Err(DrawError::Complexity);
        }
        for i in 0..nr {
            for j in 0..nc {
                let b = Rect::new(v.l + j as i32 * w, v.t + i as i32 * h, w, h);
                visit(
                    self.origin[0] + i,
                    self.origin[1] + j,
                    b.intersect(v.rect).unwrap(),
                )
            }
        }
        Ok(nr * nc)
    }
}

impl Chart {
    /// Keep the data coordinate below the pointer fixed.
    pub fn zoom(self, at: Point, factor: f64) -> Option<Self> {
        if !inside(self.view.rect, at) || !factor.is_finite() || factor <= 0. {
            return None;
        }
        let [x, y] = self.value(at);
        let around = |a: Axis, value: f64| {
            let t = a.fraction(value)?;
            a.window(t - t / factor, t + (1. - t) / factor)
        };
        Some(Self {
            x: around(self.x, x)?,
            y: around(self.y, y)?,
            ..self
        })
    }
    pub fn pan(self, [dx, dy]: Point) -> Option<Self> {
        let x = -dx / f64::from((self.view.w - 1).max(1));
        let y = dy / f64::from((self.view.h - 1).max(1));
        Some(Self {
            x: self.x.window(x, 1. + x)?,
            y: self.y.window(y, 1. + y)?,
            ..self
        })
    }
    /// Return the nearest X sample without using display-reduced coordinates.
    pub fn inspect(self, data: &(impl Samples + ?Sized), pointer: Point) -> Option<SamplePoint> {
        if !inside(self.view.rect, pointer) {
            return None;
        }
        let range = data.visible(self.x);
        let mut lo = range.start;
        let mut hi = range.end;
        let x = self.value(pointer)[0];
        while lo < hi {
            let m = lo + (hi - lo) / 2;
            if data.sample(m)[0] < x {
                lo = m + 1
            } else {
                hi = m
            }
        }
        [lo, lo.saturating_sub(1)]
            .into_iter()
            .filter(|i| range.contains(i))
            .filter_map(|index| {
                let xy = data.sample(index);
                let p = self.map(xy)?;
                inside(self.view.rect, p).then_some((
                    SamplePoint {
                        xy,
                        index,
                        start: false,
                    },
                    (p[0] - pointer[0]).abs(),
                ))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|p| p.0)
    }
}
impl Heatmap {
    pub fn selection(&self, a: [i32; 2], b: [i32; 2]) -> Option<crate::CellRange> {
        let (r, c) = self.hit(a[0], a[1])?;
        let (u, v) = self.hit(b[0], b[1])?;
        Some(crate::CellRange::new(
            crate::CellCoord::new(r, c),
            crate::CellCoord::new(u, v),
        ))
    }
    pub fn draw(
        &self,
        s: &mut Scene,
        palette: &ColorMap<'_>,
        mut sample: impl FnMut(usize, usize) -> Option<f64>,
    ) -> DrawResult<usize> {
        self.cells(|r, c, b| {
            s.rect(
                b,
                self.view.rect,
                sample(r, c).map_or(palette.missing, |v| palette.color(v)),
            )
        })
    }
}
#[test]
fn deep_zoom() {
    let axis = Axis::new(0., 1.).unwrap();
    let c = Chart::new(Rect::new(0, 0, 801, 401), axis, axis).unwrap();
    let p = [200., 200.];
    let data = [[0., 0.], [0.25, 0.5], [1., 0.]];
    for i in 1..1000 {
        let z = c.zoom(p, i as f64).unwrap().pan([0., 0.]).unwrap();
        assert_eq!(z.inspect(&data[..], p).unwrap().index, 1);
        assert!((z.value(p)[0] - 0.25).abs() < 1e-10)
    }
    assert!(c.inspect(&[][..], p).is_none());
}

#[test]
fn sub_sample_view() {
    let chart = Chart::new(
        Rect::new(0, 0, 300, 100),
        Axis::new(48., 52.).unwrap(),
        Axis::new(-1., 1.).unwrap(),
    )
    .unwrap();
    let mut scene = Scene::default();
    let mut c = Canvas::new(&mut scene, chart.view.bounds(), 1.).unwrap();
    for (v, expected) in [(f64::NAN, false), (1., true)] {
        chart
            .trace(
                &mut c,
                &[[0., -1.], [100., v]][..],
                Trace::line(Color::rgb(0, 0, 0)),
            )
            .unwrap();
        assert_eq!(c.bytes() > 0, expected);
    }
}
