//! Embedded technical 3D viewports per ordered scene (up to 4 within the 40 MiB budget). Right handed, +Y up.
use crate::{Color, Rect, Scene};
use std::sync::Arc;

/// Maximum concurrent 3D viewports admitted in one ordered scene.
pub const MAX_VIEWPORTS: usize = 4;
const PICK_CHUNK_TRIS: usize = 64;
const PICK_ACCEL_MIN_TRIS: usize = 2048;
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
    /// Optional 64-triangle chunk AABBs populated only for meshes > 2048 triangles
    /// so simple meshes carry zero spatial-index overhead.
    chunk_bounds: Vec<(Vec3, Vec3)>,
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
        let chunk_bounds = Self::bounds(&vertices, &indices);
        Some(Arc::new(Self {
            vertices,
            indices,
            chunk_bounds,
        }))
    }
    fn bounds(vertices: &[Vertex], indices: &[u32]) -> Vec<(Vec3, Vec3)> {
        if indices.len() / 3 > PICK_ACCEL_MIN_TRIS {
            indices
                .chunks(PICK_CHUNK_TRIS * 3)
                .map(|chunk| {
                    let mut lo = [f32::INFINITY; 3];
                    let mut hi = [f32::NEG_INFINITY; 3];
                    for &idx in chunk {
                        let p = vertices[idx as usize].position;
                        for k in 0..3 {
                            lo[k] = lo[k].min(p[k]);
                            hi[k] = hi[k].max(p[k]);
                        }
                    }
                    (lo, hi)
                })
                .collect()
        } else {
            Vec::new()
        }
    }
    pub fn has_pick_acceleration(&self) -> bool {
        !self.chunk_bounds.is_empty()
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
    /// Optional wireframe overlay rendered over triangles using a LineList pass.
    pub wireframe: bool,
    /// Wireframe edge tint when `wireframe` is enabled.
    pub wireframe_color: Color,
    /// Optional picked/selected triangle index highlighted on the surface.
    pub selected_triangle: Option<usize>,
    /// Highlight color for `selected_triangle`.
    pub selection_color: Color,
}
impl Camera {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    /// Project unit world X, Y, Z axes into 2D screen direction `[dx, dy]` (Y down) and depth `z`
    /// for rendering a lightweight 3D orientation gizmo overlay.
    pub fn axis_gizmo_2d(self) -> [([f32; 2], f32); 3] {
        let [right, up, back] = self.basis();
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        axes.map(|axis| ([dot(axis, right), -dot(axis, up)], dot(axis, back)))
    }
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
            wireframe: false,
            wireframe_color: Color(148, 196, 255, 210),
            selected_triangle: None,
            selection_color: Color::rgb(251, 191, 36),
        }
    }
    pub fn wireframe(mut self, enabled: bool) -> Self {
        self.wireframe = enabled;
        self
    }
    pub fn selected_triangle(mut self, triangle: Option<usize>) -> Self {
        self.selected_triangle = triangle;
        self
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
        let near = f64::from(self.camera.near);
        let scale = f64::from(m.scale);
        let ray_hits_aabb = |lo: Vec3, hi: Vec3, max_t: f64| -> bool {
            let mut tmin = near;
            let mut tmax = max_t;
            for k in 0..3 {
                let bmin = f64::from(lo[k]) * scale - origin[k];
                let bmax = f64::from(hi[k]) * scale - origin[k];
                let d = ray[k];
                if d.abs() < 1e-12 {
                    if bmin > 0.0 || bmax < 0.0 {
                        return false;
                    }
                } else {
                    let inv_d = 1.0 / d;
                    let mut t0 = bmin * inv_d;
                    let mut t1 = bmax * inv_d;
                    if t0 > t1 {
                        std::mem::swap(&mut t0, &mut t1);
                    }
                    tmin = tmin.max(t0);
                    tmax = tmax.min(t1);
                    if tmax < tmin {
                        return false;
                    }
                }
            }
            true
        };
        if !self.mesh.chunk_bounds.is_empty() {
            for (chunk_idx, &(lo, hi)) in self.mesh.chunk_bounds.iter().enumerate() {
                if !ray_hits_aabb(lo, hi, best) {
                    continue;
                }
                let start_tri = chunk_idx * PICK_CHUNK_TRIS;
                let end_tri = ((chunk_idx + 1) * PICK_CHUNK_TRIS).min(self.mesh.indices.len() / 3);
                for i in start_tri..end_tri {
                    let tri = &self.mesh.indices[i * 3..i * 3 + 3];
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
                    if t >= near && t < best {
                        best = t;
                        found = Some(i);
                    }
                }
            }
        } else {
            for (i, tri) in self.mesh.indices.as_chunks::<3>().0.iter().enumerate() {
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
                if t >= near && t < best {
                    best = t;
                    found = Some(i)
                }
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
    /// Place up to [`MAX_VIEWPORTS`] (4) opaque 3D viewports per scene within the combined
    /// `2048 * 2048` physical pixel budget (`32 MiB` color+depth inside the `40 MiB` logical cap).
    /// CPU paint uses each viewport's background color.
    pub fn viewport(
        &mut self,
        bounds: Rect,
        clip: Rect,
        view: Viewport,
    ) -> Result<(), &'static str> {
        if self.viewports.len() >= MAX_VIEWPORTS || !view.valid() {
            return Err("invalid or excess viewport");
        }
        let [l, t, r, b] = bounds.edges();
        let w = r.saturating_sub(l);
        let h = b.saturating_sub(t);
        if !(1..=2048).contains(&w)
            || !(1..=2048).contains(&h)
            || [l, t].iter().any(|v| v.unsigned_abs() > 1_000_000)
        {
            return Err("viewport dimensions out of range");
        }
        if bounds.intersect(clip).is_some() {
            let existing_pixels: u64 = self
                .viewports
                .iter()
                .map(|p| {
                    let [pl, pt, pr, pb] = p.bounds.edges();
                    (pr - pl) as u64 * (pb - pt) as u64
                })
                .sum();
            let add_pixels = w as u64 * h as u64;
            if existing_pixels.saturating_add(add_pixels) > 2048_u64 * 2048_u64 {
                return Err("combined viewport pixels exceed 40 MiB logical budget");
            }
            let index = self.paint.len();
            self.rect(bounds, clip, view.background);
            self.viewports.push(Placement {
                index,
                bounds,
                view,
            });
        }
        Ok(())
    }
    #[doc(hidden)]
    pub fn placement(&self) -> Option<&Placement> {
        self.viewports.first()
    }
    #[doc(hidden)]
    pub fn placements(&self) -> &[Placement] {
        &self.viewports
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_picking_agrees_with_linear_at_edges_and_misses() {
        use std::time::Instant;
        let surface = || Geometry::surface(256, 256, |_, _| (0., Color::rgb(32, 68, 170))).unwrap();
        let mut mesh = surface();
        let t = Instant::now();
        let chunks = Geometry::bounds(&mesh.vertices, &mesh.indices);
        let build = t.elapsed();
        assert_eq!(chunks, mesh.chunk_bounds);
        let bytes = chunks.capacity() * std::mem::size_of::<(Vec3, Vec3)>();
        let rays = [
            [0., 0.],
            [0.5, 0.5],
            [0.3, 0.6],
            [0.5, 0.8],
            [0.7, 0.4],
            [0.1, 0.1],
            [0.4, 0.55],
            [0.65, 0.55],
            [1., 1.],
        ];
        let sweep = |v: &Viewport| {
            rays.map(|r| {
                let t = Instant::now();
                let hit = v.pick(r, 1.);
                (hit, t.elapsed().as_nanos())
            })
        };
        let mut viewport = Viewport::new(mesh.clone());
        let fast = sweep(&viewport);
        assert!(fast[1].0.is_some() && fast[0].0.is_none());
        let t = Instant::now();
        viewport.mesh = surface();
        let replacement = t.elapsed();
        Arc::get_mut(&mut mesh).unwrap().chunk_bounds.clear();
        viewport.mesh = mesh;
        let linear = sweep(&viewport);
        assert_eq!(fast.map(|r| r.0), linear.map(|r| r.0));
        eprintln!(
            "pick build_bounds={build:?} bytes={bytes} replace={replacement:?} indexed_ns={:?} linear_ns={:?}",
            fast.map(|r| r.1),
            linear.map(|r| r.1)
        );
    }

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
        // A second 2048x2048 viewport exceeds the combined pixel budget.
        assert!(scene.viewport(rect, rect, v.clone()).is_err());
        // Up to 4 smaller viewports fit within the 40 MiB budget.
        let mut multi = Scene::default();
        let quad = Rect::new(0, 0, 512, 512);
        for _ in 0..MAX_VIEWPORTS {
            multi.viewport(quad, quad, v.clone()).unwrap();
        }
        assert_eq!(multi.placements().len(), MAX_VIEWPORTS);
        assert!(multi.viewport(quad, quad, v).is_err());
        drop(multi);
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

    #[test]
    fn wireframe_selection_and_gizmo_projection() {
        let mesh = Geometry::surface(8, 8, |i, j| {
            let u = i as f32 / 7.0;
            let v = j as f32 / 7.0;
            ((u * 2.0).sin() * 0.2 + v * 0.1, Color::rgb(90, 160, 240))
        })
        .unwrap();
        let mut vp = Viewport::new(mesh);
        vp.wireframe = true;
        vp.wireframe_color = Color(230, 240, 255, 110);
        vp.selected_triangle = Some(12);
        vp.selection_color = Color::rgb(255, 196, 64);
        assert!(vp.wireframe);
        assert_eq!(vp.selected_triangle, Some(12));
        let axes = vp.camera.axis_gizmo_2d();
        for ([dx, dy], dz) in axes {
            assert!(dx.is_finite() && dy.is_finite() && dz.is_finite());
        }
        vp.camera.orbit(0.8, 0.25);
        vp.camera.reset();
        assert!((vp.camera.distance - 3.6).abs() < 1e-4);
    }
}
