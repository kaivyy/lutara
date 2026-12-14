//! Viewport-local vector preparation. Both renderers consume ordinary coverage masks.
use lutara_core::{
    Color, Rect, Scene,
    internal::{rect_from_edges, scene_scaled_mask},
};
use std::sync::Arc;
use tiny_skia as sk;

pub type Point = [f64; 2];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine(pub [f64; 6]);
impl Default for Affine {
    fn default() -> Self {
        Self([1., 0., 0., 1., 0., 0.])
    }
}
impl Affine {
    pub fn map(self, [x, y]: Point) -> Point {
        let [a, b, c, d, e, f] = self.0;
        [a * x + c * y + e, b * x + d * y + f]
    }
    /// Apply this transform first, then the next, in view coordinates.
    pub fn then(self, next: Self) -> Self {
        let [a, b, c, d, e, f] = self.0;
        let [u, v, w, z, _, _] = next.0;
        let [x, y] = next.map([e, f]);
        Self([
            u * a + w * b,
            v * a + z * b,
            u * c + w * d,
            v * c + z * d,
            x,
            y,
        ])
    }
    pub fn translate(self, x: f64, y: f64) -> Self {
        self.then(Self([1., 0., 0., 1., x, y]))
    }
    pub fn scale(self, x: f64, y: f64) -> Self {
        self.then(Self([x, 0., 0., y, 0., 0.]))
    }
    pub fn rotate(self, radians: f64) -> Self {
        let (s, c) = radians.sin_cos();
        self.then(Self([c, s, -s, c, 0., 0.]))
    }
    pub fn inverse(self) -> Option<Self> {
        let [a, b, c, d, e, f] = self.0;
        let det = a * d - b * c;
        if !det.is_finite() || det.abs() < 1e-15 {
            return None;
        }
        let inv = Self([d, -b, -c, a, c * f - d * e, b * e - a * f].map(|x| x / det));
        inv.0.iter().all(|v| v.is_finite()).then_some(inv)
    }
    pub fn zoom(self, [x, y]: Point, factor: f64) -> Option<Self> {
        let t = self.translate(-x, -y).scale(factor, factor).translate(x, y);
        t.inverse().filter(|_| factor > 0.).map(|_| t)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawError {
    Invalid,
    Complexity,
    MaskBudget,
}
pub type DrawResult<T = ()> = Result<T, DrawError>;
#[derive(Clone, Copy, Default)]
pub enum Cap {
    #[default]
    Round,
    Butt,
    Square,
}
#[derive(Clone, Copy, Default)]
pub enum Join {
    #[default]
    Round,
    Bevel,
    Miter,
}
#[derive(Clone, Copy)]
pub struct Stroke {
    pub width: f32,
    pub cap: Cap,
    pub join: Join,
    pub dash: Option<[f32; 2]>,
}
impl Stroke {
    pub fn new(width: f32) -> Self {
        Self {
            width,
            cap: Cap::Round,
            join: Join::Round,
            dash: None,
        }
    }
}
#[derive(Clone, Copy)]
pub enum Ink {
    Fill,
    EvenOdd,
    Stroke(Stroke),
}

#[derive(Clone, Copy)]
enum Verb {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}
/// A single bounded compound path. Coordinates stay double precision until mapped.
#[derive(Default)]
pub struct Path {
    verbs: Vec<Verb>,
    overflow: bool,
}
impl Path {
    pub fn new() -> Self {
        Self::default()
    }
    fn push(&mut self, v: Verb) -> &mut Self {
        if self.verbs.len() >= 8192 {
            self.overflow = true
        } else {
            self.verbs.push(v)
        }
        self
    }
    pub fn move_to(&mut self, p: Point) -> &mut Self {
        self.push(Verb::Move(p))
    }
    pub fn line_to(&mut self, p: Point) -> &mut Self {
        self.push(Verb::Line(p))
    }
    pub fn quad(&mut self, c: Point, p: Point) -> &mut Self {
        self.push(Verb::Quad(c, p))
    }
    pub fn cubic(&mut self, c: Point, d: Point, p: Point) -> &mut Self {
        self.push(Verb::Cubic(c, d, p))
    }
    pub fn close(&mut self) -> &mut Self {
        self.push(Verb::Close)
    }
    pub fn polyline(points: &[Point]) -> Self {
        let mut path = Self::new();
        if let Some((p, rest)) = points.split_first() {
            path.move_to(*p);
            for q in rest.iter().take(8192) {
                path.line_to(*q);
            }
        }
        path
    }
    /// A circular corner radius in object space. Zero gives square corners.
    pub fn rectangle([x, y]: Point, [w, h]: Point, radius: f64) -> DrawResult<Self> {
        if ![x, y, x + w, y + h, radius].iter().all(|v| v.is_finite())
            || w <= 0.
            || h <= 0.
            || radius < 0.
        {
            return Err(DrawError::Invalid);
        }
        let r = radius.min(w.min(h) * 0.5);
        let (a, b) = (x + w, y + h);
        let mut p = Self::new();
        if r == 0. {
            p.move_to([x, y])
                .line_to([a, y])
                .line_to([a, b])
                .line_to([x, b]);
        } else {
            let d = r * (1. - 4. / 3. * std::f64::consts::FRAC_PI_8.tan());
            p.move_to([x + r, y])
                .line_to([a - r, y])
                .cubic([a - d, y], [a, y + d], [a, y + r])
                .line_to([a, b - r])
                .cubic([a, b - d], [a - d, b], [a - r, b])
                .line_to([x + r, b])
                .cubic([x + d, b], [x, b - d], [x, b - r])
                .line_to([x, y + r])
                .cubic([x, y + d], [x + d, y], [x + r, y]);
        }
        p.close();
        Ok(p)
    }
    /// Angles in radians, clockwise in screen coordinates.
    pub fn arc(center: Point, radii: Point, start: f64, sweep: f64) -> DrawResult<Self> {
        if !start.is_finite()
            || !(0.0..=std::f64::consts::TAU).contains(&sweep.abs())
            || sweep == 0.
            || !radii.iter().all(|r| r.is_finite() && *r > 0.)
        {
            return Err(DrawError::Invalid);
        }
        let n = (sweep.abs() / std::f64::consts::FRAC_PI_4).ceil() as usize;
        let step = sweep / n as f64;
        let k = 4. / 3. * (step / 4.).tan();
        let pos = |t: f64, h: f64| {
            let (s, c) = t.sin_cos();
            [
                center[0] + radii[0] * (c - h * s),
                center[1] + radii[1] * (s + h * c),
            ]
        };
        let mut p = Self::new();
        p.move_to(pos(start, 0.));
        for i in 0..n {
            let t = start + i as f64 * step;
            p.cubic(pos(t, k), pos(t + step, -k), pos(t + step, 0.));
        }
        Ok(p)
    }
    pub fn ellipse(center: Point, radii: Point) -> DrawResult<Self> {
        let mut p = Self::arc(center, radii, 0., std::f64::consts::TAU)?;
        p.close();
        Ok(p)
    }
}

/// Reusable immutable mask tied to the prepared physical scale and view transform.
#[derive(Clone)]
pub struct PreparedPath {
    bounds: Rect,
    coverage: Arc<[u8]>,
    scale: f32,
}
impl PreparedPath {
    pub fn bytes(&self) -> usize {
        self.coverage.len()
    }
    pub fn hit(&self, [x, y]: Point) -> bool {
        if !x.is_finite() || !y.is_finite() {
            return false;
        }
        let [l, t, r, _] = self.bounds.edges();
        let (x, y) = (
            (x * self.scale as f64).floor() as i32,
            (y * self.scale as f64).floor() as i32,
        );
        self.bounds.contains(x, y) && self.coverage[((y - t) * (r - l) + x - l) as usize] >= 128
    }
}

pub struct Canvas<'s> {
    scene: &'s mut Scene,
    clip: Rect,
    scale: f32,
    transform: Affine,
    opacity: u8,
    used: usize,
}
impl<'s> Canvas<'s> {
    pub const MAX_BYTES: usize = 3 * 1024 * 1024;
    pub fn new(scene: &'s mut Scene, clip: Rect, scale: f32) -> DrawResult<Self> {
        if !(0.5..=4.).contains(&scale) || clip.intersect(clip).is_none() {
            return Err(DrawError::Invalid);
        }
        let used = lutara_core::internal::scene_paint(scene)
            .iter()
            .filter_map(|p| match p {
                lutara_core::internal::Paint::Mask { coverage, .. } => {
                    Some(coverage.len().next_multiple_of(4))
                }
                _ => None,
            })
            .sum::<usize>()
            .min(Self::MAX_BYTES);
        Ok(Self {
            scene,
            clip,
            scale,
            transform: Affine::default(),
            opacity: 255,
            used,
        })
    }
    pub fn bytes(&self) -> usize {
        self.used
    }
    /// Clip is in logical view coordinates. Width and dashes are also view-space.
    pub fn scoped(
        &mut self,
        transform: Affine,
        clip: Rect,
        opacity: u8,
        draw: impl FnOnce(&mut Self) -> DrawResult,
    ) -> DrawResult {
        let old = (self.transform, self.clip, self.opacity);
        let Some(clip) = clip.intersect(self.clip) else {
            return Ok(());
        };
        let next = transform.then(self.transform);
        next.inverse().ok_or(DrawError::Invalid)?;
        self.transform = next;
        self.clip = clip;
        self.opacity = (opacity as u16 * self.opacity as u16 / 255) as u8;
        let result = draw(self);
        (self.transform, self.clip, self.opacity) = old;
        result
    }
    pub fn prepare(&self, path: &Path, ink: Ink) -> DrawResult<Option<PreparedPath>> {
        if path.overflow {
            return Err(DrawError::Complexity);
        }
        let s = self.scale;
        let mut builder = sk::PathBuilder::new();
        let map = |p| {
            let q = self.transform.map(p).map(|v| v as f32 * s);
            if !q.iter().all(|v| v.abs() <= 1_000_000.) {
                return Err(DrawError::Invalid);
            }
            Ok(q)
        };
        for &verb in &path.verbs {
            match verb {
                Verb::Move(p) => {
                    let [x, y] = map(p)?;
                    builder.move_to(x, y)
                }
                Verb::Line(p) => {
                    let [x, y] = map(p)?;
                    builder.line_to(x, y)
                }
                Verb::Quad(a, b) => {
                    let [x, y] = map(a)?;
                    let [u, v] = map(b)?;
                    builder.quad_to(x, y, u, v)
                }
                Verb::Cubic(a, b, c) => {
                    let [x, y] = map(a)?;
                    let [u, v] = map(b)?;
                    let [j, k] = map(c)?;
                    builder.cubic_to(x, y, u, v, j, k)
                }
                Verb::Close => builder.close(),
            }
        }
        let Some(mut shape) = builder.finish() else {
            return Ok(None);
        };
        let margin = if let Ink::Stroke(style) = ink {
            if !(0.05..=128.).contains(&style.width) {
                return Err(DrawError::Invalid);
            }
            style.width * s * 2. + 1.
        } else {
            1.
        };
        let b = shape.bounds();
        let bounds = rect_from_edges(
            (b.left() - margin).floor() as i32,
            (b.top() - margin).floor() as i32,
            (b.right() + margin).ceil() as i32,
            (b.bottom() + margin).ceil() as i32,
        );
        let [l, t, r, b] = self.clip.edges().map(|x| (x as f32 * s).round() as i32);
        let Some(bounds) = bounds.intersect(rect_from_edges(l, t, r, b)) else {
            return Ok(None);
        };
        let [l, t, r, b] = bounds.edges();
        let bytes = ((r - l) as usize)
            .checked_mul((b - t) as usize)
            .filter(|n| *n <= Self::MAX_BYTES)
            .ok_or(DrawError::MaskBudget)?;
        if bytes.next_multiple_of(4) > Self::MAX_BYTES - self.used {
            return Err(DrawError::MaskBudget);
        }
        if let Ink::Stroke(style) = ink {
            if let Some([on, off]) = style.dash {
                if ![on, off].iter().all(|v| (0.5..=4096.).contains(v)) {
                    return Err(DrawError::Invalid);
                }
                let length: f32 = shape
                    .points()
                    .windows(2)
                    .map(|w| (w[1].x - w[0].x).hypot(w[1].y - w[0].y))
                    .sum();
                if length / (s * (on + off)) > 8192. {
                    return Err(DrawError::Complexity);
                }
                shape = shape
                    .dash(
                        &sk::StrokeDash::new(vec![on * s, off * s], 0.)
                            .ok_or(DrawError::Invalid)?,
                        1.,
                    )
                    .ok_or(DrawError::Invalid)?;
            }
            let stroke = sk::Stroke {
                width: style.width * s,
                line_cap: match style.cap {
                    Cap::Round => sk::LineCap::Round,
                    Cap::Butt => sk::LineCap::Butt,
                    Cap::Square => sk::LineCap::Square,
                },
                line_join: match style.join {
                    Join::Round => sk::LineJoin::Round,
                    Join::Miter => sk::LineJoin::Miter,
                    Join::Bevel => sk::LineJoin::Bevel,
                },
                ..Default::default()
            };
            shape = shape.stroke(&stroke, 1.).ok_or(DrawError::Invalid)?;
        }
        let mut mask = sk::Mask::new((r - l) as u32, (b - t) as u32).ok_or(DrawError::Invalid)?;
        let rule = if matches!(ink, Ink::EvenOdd) {
            sk::FillRule::EvenOdd
        } else {
            sk::FillRule::Winding
        };
        mask.fill_path(
            &shape,
            rule,
            true,
            sk::Transform::from_translate(-l as f32, -t as f32),
        );
        Ok(Some(PreparedPath {
            bounds,
            coverage: mask.take().into(),
            scale: s,
        }))
    }
    pub fn paint(&mut self, m: &PreparedPath, color: Color) -> DrawResult {
        if m.scale != self.scale {
            return Err(DrawError::Invalid);
        }
        let bytes = m.bytes().next_multiple_of(4);
        if bytes > Self::MAX_BYTES - self.used {
            return Err(DrawError::MaskBudget);
        }
        self.used += bytes;
        scene_scaled_mask(
            self.scene,
            m.bounds,
            self.clip,
            self.scale,
            color.opacity(self.opacity),
            m.coverage.clone(),
        );
        Ok(())
    }
    pub fn draw(&mut self, path: &Path, ink: Ink, color: Color) -> DrawResult {
        if let Some(mask) = self.prepare(path, ink)? {
            self.paint(&mask, color)?
        }
        Ok(())
    }
    pub fn line(&mut self, points: &[Point], width: f32, color: Color) -> DrawResult {
        self.draw(
            &Path::polyline(points),
            Ink::Stroke(Stroke::new(width)),
            color,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transformed_mask() {
        let view = Rect::new(0, 0, 200, 200);
        let mut scene = Scene::default();
        let t = Affine::default().rotate(0.45).translate(95., 91.);
        let point = t.inverse().unwrap().map(t.map([7., 42.]));
        assert!((point[1] - 42.).abs() < 1e-10);
        let mut c = Canvas::new(&mut scene, view, 1.25).unwrap();
        let p = Path::ellipse([0., 0.], [20., 10.]).unwrap();
        c.scoped(t, Rect::new(92, 0, 50, 200), 200, |c| {
            let m = c.prepare(&p, Ink::Fill)?.unwrap();
            assert!(m.hit([95., 91.]));
            assert!(!m.hit([91., 91.]));
            c.paint(&m, Color::rgb(0, 0, 0))
        })
        .unwrap();
        assert!(c.scoped(t.scale(1., 0.), view, 255, |_| Ok(())).is_err());
        assert!(
            c.line(&[[0., 0.], [f64::NAN, 1.]], 1., Color::rgb(0, 0, 0))
                .is_err()
        );
    }
    #[test]
    fn dense_coverage_and_release() {
        let mut scene = Scene::default();
        let mut c = Canvas::new(&mut scene, Rect::new(0, 0, 1000, 400), 1.).unwrap();
        let p = Path::rectangle([0., 0.], [50., 50.], 12.).unwrap();
        let m = c.prepare(&p, Ink::Fill).unwrap().unwrap();
        assert!(m.hit([8., 8.]) && !m.hit([0., 0.]));
        let owner = Arc::downgrade(&m.coverage);
        c.paint(&m, Color::rgb(30, 40, 50)).unwrap();
        drop(m);
        for n in [32, 4096] {
            let mut p = Path::new();
            p.move_to([0., 200.]);
            for i in 1..n {
                let x = i as f64 / n as f64 * 999.;
                p.line_to([x, 200. + (x / 9.).sin() * 120.]);
            }
            for _ in 0..3 {
                let t = std::time::Instant::now();
                let m = c
                    .prepare(&p, Ink::Stroke(Stroke::new(2.)))
                    .unwrap()
                    .unwrap();
                eprintln!(
                    "path={n} bytes={} us={}",
                    m.bytes(),
                    t.elapsed().as_micros()
                );
            }
        }
        drop(scene);
        assert!(owner.upgrade().is_none());
    }
    #[test]
    fn bounded() {
        let mut scene = Scene::default();
        let c = Canvas::new(&mut scene, Rect::new(0, 0, 4000, 4000), 1.).unwrap();
        assert!(matches!(
            c.prepare(&Path::polyline(&[[0., 0.]; 8193]), Ink::Fill),
            Err(DrawError::Complexity)
        ));
        assert!(matches!(
            c.prepare(&Path::ellipse([2000.; 2], [1990.; 2]).unwrap(), Ink::Fill),
            Err(DrawError::MaskBudget)
        ));
    }
}
