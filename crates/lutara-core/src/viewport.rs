//! A single embedded technical viewport per ordered scene. Right handed, +Y up.
use crate::{Color, Rect, Scene};
use std::sync::Arc;
pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] + b[i])
}
fn mul(a: Vec3, k: f32) -> Vec3 {
    a.map(|x| x * k)
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    add(a, mul(b, -1.))
}
fn cross([x, y, z]: Vec3, [a, b, c]: Vec3) -> Vec3 {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(v: Vec3) -> Vec3 {
    mul(v, 1. / dot(v, v).sqrt())
}
fn finite(v: Vec3) -> bool {
    v.iter().all(|x| x.abs() <= 10000.)
}
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub color: Color,
}
#[derive(Debug)]
pub struct Geometry {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}
impl Geometry {
    pub fn new(vertices: Vec<Vertex>, indices: Vec<u32>) -> Option<Arc<Self>> {
        if !(3..=65536).contains(&vertices.capacity())
            || vertices.len() < 3
            || indices.capacity() > 393216
            || indices.is_empty()
            || !indices.len().is_multiple_of(3)
            || indices.iter().any(|&i| i as usize >= vertices.len())
            || vertices.iter().any(|v| {
                !finite(v.position)
                    || !finite(v.normal)
                    || dot(v.normal, v.normal) < 1e-10
                    || v.color.3 != 255
            })
        {
            return None;
        }
        Some(Arc::new(Self { vertices, indices }))
    }
    pub fn vertices(&self) -> &[Vertex] {
        &self.vertices
    }
    pub fn indices(&self) -> &[u32] {
        &self.indices
    }
    /// A regular XZ grid in [-1,1]. The provider owns height normalization.
    pub fn surface(
        cols: usize,
        rows: usize,
        mut value: impl FnMut(usize, usize) -> (f32, Color),
    ) -> Option<Arc<Self>> {
        if !(2..=256).contains(&cols) || !(2..=256).contains(&rows) {
            return None;
        }
        let mut v = Vec::with_capacity(cols * rows);
        let mut ix = Vec::with_capacity((cols - 1) * (rows - 1) * 6);
        let dx = 2. / (cols - 1) as f32;
        let dz = 2. / (rows - 1) as f32;
        for z in 0..rows {
            for x in 0..cols {
                let (y, color) = value(x, z);
                v.push(Vertex {
                    position: [-1. + x as f32 * dx, y, -1. + z as f32 * dz],
                    normal: [0., 1., 0.],
                    color,
                });
                if x + 1 < cols && z + 1 < rows {
                    let i = (z * cols + x) as u32;
                    let j = i + cols as u32;
                    ix.extend_from_slice(&[i, j, i + 1, i + 1, j, j + 1])
                }
            }
        }
        for z in 0..rows {
            for x in 0..cols {
                let i = z * cols + x;
                let a = sub(
                    v[i + usize::from(x + 1 < cols)].position,
                    v[i - usize::from(x > 0)].position,
                );
                let b = sub(
                    v[i + cols * usize::from(z + 1 < rows)].position,
                    v[i - cols * usize::from(z > 0)].position,
                );
                v[i].normal = unit(cross(b, a))
            }
        }
        Self::new(v, ix)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Projection {
    Perspective(f32),
    Orthographic(f32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub target: Vec3,
    pub yaw: f32,
    pub elevation: f32,
    pub distance: f32,
    pub near: f32,
    pub far: f32,
    pub projection: Projection,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            target: [0.; 3],
            yaw: 0.64,
            elevation: 0.56,
            distance: 3.6,
            near: 0.05,
            far: 100.,
            projection: Projection::Perspective(0.84),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Model {
    pub offset: Vec3,
    pub scale: f32,
    pub yaw: f32,
}
impl Default for Model {
    fn default() -> Self {
        Self {
            offset: [0.; 3],
            scale: 1.,
            yaw: 0.,
        }
    }
}
impl Model {
    fn rotate(self, [x, y, z]: Vec3) -> Vec3 {
        let (s, c) = self.yaw.sin_cos();
        [c * x + s * z, y, c * z - s * x]
    }
}
#[derive(Clone, Debug)]
pub struct Viewport {
    pub mesh: Arc<Geometry>,
    pub camera: Camera,
    pub model: Model,
    pub background: Color,
    pub light: Vec3,
    pub ambient: f32,
    /// XZ grid intervals across a two-unit surface. Zero disables the overlay.
    pub grid: u8,
}
impl Camera {
    fn basis(self) -> [Vec3; 3] {
        let (s, c) = self.yaw.sin_cos();
        let (h, k) = self.elevation.sin_cos();
        let right = [c, 0., -s];
        let back = [s * k, h, c * k];
        [right, cross(back, right), back]
    }
    pub fn orbit(&mut self, x: f32, y: f32) {
        if x.is_finite() && y.is_finite() {
            self.yaw = (self.yaw + x).rem_euclid(std::f32::consts::TAU);
            self.elevation = (self.elevation + y).clamp(-1.56, 1.56)
        }
    }
    pub fn pan(&mut self, x: f32, y: f32) {
        let [r, u, _] = self.basis();
        let p = add(self.target, add(mul(r, x), mul(u, y)));
        if finite(p) {
            self.target = p
        }
    }
    pub fn zoom(&mut self, k: f32) {
        if k > 0. && k.is_finite() {
            let d = match &mut self.projection {
                Projection::Perspective(_) => &mut self.distance,
                Projection::Orthographic(h) => h,
            };
            *d = (*d / k).clamp(0.01, 10000.)
        }
    }
}
impl Viewport {
    pub fn new(mesh: Arc<Geometry>) -> Self {
        Self {
            mesh,
            camera: Camera::default(),
            model: Model::default(),
            background: Color::rgb(24, 28, 36),
            light: [-0.4, 1., 0.25],
            ambient: 0.38,
            grid: 0,
        }
    }
    fn valid(&self) -> bool {
        let c = self.camera;
        finite(c.target)
            && c.yaw.is_finite()
            && c.elevation.abs() <= 1.57
            && (0.01..=10000.).contains(&c.distance)
            && c.near >= 0.0001
            && c.near < c.far
            && c.far <= 100000.
            && self.background.3 == 255
            && finite(self.model.offset)
            && self.model.yaw.is_finite()
            && (0.0001..=10000.).contains(&self.model.scale)
            && finite(self.light)
            && dot(self.light, self.light) > 1e-8
            && (0.0..=1.).contains(&self.ambient)
            && match c.projection {
                Projection::Perspective(f) => (0.05..=3.).contains(&f),
                Projection::Orthographic(h) => (0.01..=10000.).contains(&h),
            }
    }
    /// Combined clip transform rows followed by rotation and lighting.
    #[doc(hidden)]
    pub fn uniforms(&self, aspect: f32) -> [[f32; 4]; 6] {
        let c = self.camera;
        let m = self.model;
        let [right, up, back] = c.basis();
        let eye = add(c.target, mul(back, c.distance));
        let n = c.near;
        let f = c.far;
        let (k, z, w) = match c.projection {
            Projection::Perspective(a) => (1. / (a * 0.5).tan(), f / (f - n), 1.),
            Projection::Orthographic(h) => (2. / h, 1. / (f - n), 0.),
        };
        let row = |axis: Vec3, scale: f32, offset: f32| {
            let [x, y, z] = mul(Model { yaw: -m.yaw, ..m }.rotate(axis), scale * m.scale);
            [x, y, z, scale * dot(sub(m.offset, eye), axis) + offset]
        };
        let [x, y, l] = unit(self.light);
        let (s, cos) = m.yaw.sin_cos();
        [
            row(right, k / aspect, 0.),
            row(up, k, 0.),
            row(back, -z, -n * z),
            row(back, -w, 1. - w),
            [cos, s, self.grid as f32, 0.],
            [x, y, l, self.ambient],
        ]
    }
    /// Normalized top-left pointer. Return nearest triangle, no readback.
    pub fn pick(&self, [x, y]: [f32; 2], aspect: f32) -> Option<usize> {
        if !self.valid()
            || !(0.001..=1000.).contains(&aspect)
            || ![x, y].iter().all(|v| (0.0..=1.).contains(v))
        {
            return None;
        }
        let c = self.camera;
        let [r, u, b] = c.basis();
        let eye = add(c.target, mul(b, c.distance));
        let offset = add(mul(r, (2. * x - 1.) * aspect), mul(u, 1. - 2. * y));
        let (origin, dir) = match c.projection {
            Projection::Perspective(a) => (eye, sub(mul(offset, (a * 0.5).tan()), b)),
            Projection::Orthographic(h) => (add(eye, mul(offset, h * 0.5)), mul(b, -1.)),
        };
        // Transform one ray to object space. Project along its dominant axis
        // so a shared edge has exactly opposite signs in adjacent triangles.
        // Keep depth in camera units for near/far rejection.
        let m = self.model;
        let inv = Model { yaw: -m.yaw, ..m };
        let origin = inv.rotate(sub(origin, m.offset)).map(f64::from);
        let ray = inv.rotate(dir).map(f64::from);
        let z = (0..3).max_by(|&i, &j| ray[i].abs().total_cmp(&ray[j].abs()))?;
        let (x, y) = ((z + 1) % 3, (z + 2) % 3);
        let project = |index: u32| {
            let p = self.mesh.vertices[index as usize].position;
            let local = |i: usize| f64::from(p[i]) * f64::from(m.scale) - origin[i];
            let depth = local(z) / ray[z];
            [local(x) - ray[x] * depth, local(y) - ray[y] * depth, depth]
        };
        let edge = |a: [f64; 3], b: [f64; 3]| a[0] * b[1] - b[0] * a[1];
        let mut best = f64::from(c.far);
        let mut found = None;
        for (i, tri) in self.mesh.indices.chunks_exact(3).enumerate() {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(project);
            let (u, v, w) = (edge(b, c), edge(c, a), edge(a, b));
            if (u < 0. || v < 0. || w < 0.) && (u > 0. || v > 0. || w > 0.) {
                continue;
            }
            let area = u + v + w;
            if area == 0. {
                continue;
            }
            let t = (a[2] * u + b[2] * v + c[2] * w) / area;
            if t >= f64::from(self.camera.near) && t < best {
                best = t;
                found = Some(i)
            }
        }
        found
    }
}
#[doc(hidden)]
pub struct Placement {
    pub index: usize,
    pub bounds: Rect,
    pub view: Viewport,
}
impl Scene {
    /// One opaque viewport, at most 2048² physical pixels. CPU paint uses its background.
    pub fn viewport(
        &mut self,
        bounds: Rect,
        clip: Rect,
        view: Viewport,
    ) -> Result<(), &'static str> {
        if self.viewport.is_some() || !view.valid() {
            return Err("invalid or duplicate viewport");
        }
        let [l, t, r, b] = bounds.edges();
        if !(1..=2048).contains(&r.saturating_sub(l))
            || !(1..=2048).contains(&b.saturating_sub(t))
            || [l, t].iter().any(|v| v.unsigned_abs() > 1_000_000)
        {
            return Err("viewport dimensions out of range");
        }
        if bounds.intersect(clip).is_some() {
            let index = self.paint.len();
            self.rect(bounds, clip, view.background);
            self.viewport = Some(Box::new(Placement {
                index,
                bounds,
                view,
            }));
        }
        Ok(())
    }
    #[doc(hidden)]
    pub fn placement(&self) -> Option<&Placement> {
        self.viewport.as_deref()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn largest_surface_and_owner_lifecycle() {
        let start = std::time::Instant::now();
        let mesh = Geometry::surface(256, 256, |_, _| (0., Color::rgb(70, 100, 220))).unwrap();
        assert_eq!((mesh.vertices.len(), mesh.indices.len()), (65536, 390150));
        let weak = Arc::downgrade(&mesh);
        let mut v = Viewport::new(mesh);
        let built = start.elapsed();
        let mut times = Vec::new();
        for _ in 0..3 {
            v.camera.orbit(0.1, 0.);
            let t = std::time::Instant::now();
            assert!(v.pick([0.5; 2], 1.).is_some());
            times.push(t.elapsed());
        }
        eprintln!("largest mesh built={built:?} picks={times:?}");
        let mut scene = Scene::default();
        let rect = Rect::new(0, 0, 2048, 2048);
        assert!(
            scene
                .viewport(Rect::new(0, 0, 2049, 20), rect, v.clone())
                .is_err()
        );
        scene
            .viewport(rect, Rect::new(3000, 0, 50, 50), v.clone())
            .unwrap();
        assert!(scene.placement().is_none());
        scene.viewport(rect, rect, v.clone()).unwrap();
        assert!(scene.viewport(rect, rect, v).is_err());
        assert!(weak.upgrade().is_some());
        drop(scene);
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn surface_and_pick() {
        let f = |_, _| (0., Color::rgb(20, 80, 100));
        assert!(Geometry::surface(usize::MAX, 2, f).is_none());
        assert!(Geometry::surface(2, 2, |_, _| (f32::NAN, Color::rgb(0, 0, 0))).is_none());
        let mut v = Viewport::new(Geometry::surface(8, 8, f).unwrap());
        assert!(Geometry::new(v.mesh.vertices.clone(), vec![1, 2, 64]).is_none());
        for p in [Projection::Perspective(0.7), Projection::Orthographic(4.)] {
            v.camera.projection = p;
            v.camera.orbit(0.2, 0.1);
            v.camera.zoom(1.1);
            assert!(v.pick([0.5; 2], 1.).is_some());
            assert!(v.pick([0., 0.], 1.).is_none());
        }
        v.model.yaw = 1.3;
        v.model.offset = [0.1, 0.3, -0.7];
        v.camera.target = v.model.offset;
        v.model.scale = 0.5;
        assert!(v.pick([0.5; 2], 1.).is_some());
        v.camera.near = v.camera.far;
        assert!(!v.valid());
    }
}
