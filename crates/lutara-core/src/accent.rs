//! Local, source-over paint. All distances are in logical pixels.
use crate::{
    Color, Rect, Scene,
    scene::{Effect, Paint},
};

/// One border or a segment with endpoints relative to the surface's top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Electric(Accent);
impl Electric {
    /// A still, seeded trace. The theme supplies the halo unless overridden.
    pub fn border() -> Self {
        let mut a = Accent::new(Kind::Border);
        a.radius = 7.;
        a.width = 0.85;
        a.amplitude = 3.;
        a.colors[1] = Color::rgb(238, 250, 255);
        Self(a)
    }
    /// Coordinates clamp to ±16,384. Coincident endpoints produce no paint.
    pub fn arc(from: [i32; 2], to: [i32; 2]) -> Self {
        let mut a = Self::border();
        a.0.kind = Kind::Arc;
        a.0.points = [from, to].map(|p| p.map(|x| x.clamp(-16384, 16384) as f32));
        a.0.amplitude = 10.;
        a
    }
    pub fn colors(mut self, core: Color, halo: Color) -> Self {
        self.0.colors[0] = halo;
        self.0.colors[1] = core;
        self.0.themed = false;
        self
    }
    /// Core half width (0.35–4).
    pub fn thickness(mut self, pixels: f32) -> Self {
        self.0.width = bounded(pixels, 0.35, 4.);
        self
    }
    /// Spread (1–24) and energy (0–2).
    pub fn halo(mut self, spread: f32, intensity: f32) -> Self {
        self.0.radius = bounded(spread, 1., 24.);
        self.0.intensity = bounded(intensity, 0., 2.);
        self
    }
    pub fn amplitude(mut self, pixels: f32) -> Self {
        self.0.amplitude = bounded(pixels, 0., 24.);
        self
    }
    pub fn seed(mut self, seed: u32) -> Self {
        self.0.seed = seed;
        self
    }
    /// Continuous morphs per second, 0–12. Zero freezes the initial pose.
    pub fn animate(mut self, speed: f32) -> Self {
        self.0.speed = bounded(speed, 0., 12.);
        self.0.duration = 0;
        self
    }
    /// One strike, fading to transparent. Duration clamps to 1–5000 ms.
    pub fn zap(mut self, ms: u16) -> Self {
        self.0.duration = ms.clamp(1, 5000);
        self.0.speed = 0.;
        self
    }
}

/// A rounded analytic halo. Defaults to the enclosing theme's primary color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow(Accent);
impl Glow {
    pub fn soft() -> Self {
        Self(Accent::new(Kind::Soft))
    }
    pub fn neon() -> Self {
        Self(Accent::new(Kind::Neon))
    }
    /// Blend from the accent color into a second hue around the edge.
    pub fn aura(second: Color) -> Self {
        let mut a = Self(Accent::new(Kind::Aura));
        a.0.colors[1] = second;
        a
    }
    pub fn color(mut self, color: Color) -> Self {
        self.0.colors[0] = color;
        self.0.themed = false;
        self
    }
    pub fn radius(mut self, pixels: f32) -> Self {
        self.0.radius = bounded(pixels, 1., 48.);
        self
    }
    pub fn spread(mut self, pixels: f32) -> Self {
        self.0.width = bounded(pixels, 0., 12.);
        self
    }
    pub fn intensity(mut self, value: f32) -> Self {
        self.0.intensity = bounded(value, 0., 2.);
        self
    }
    pub fn opacity(mut self, value: u8) -> Self {
        self.0.opacity = value;
        self
    }
    pub fn inner(mut self, value: f32) -> Self {
        self.0.inner = bounded(value, 0., 1.);
        self
    }
    /// One rise and fall. Ends transparent.
    pub fn pulse(mut self, ms: u16) -> Self {
        self.0.duration = ms.clamp(1, 5000);
        self
    }
}

/// A surface-local highlight. Positions are fractions of the card bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light(Accent);
impl Light {
    pub fn spot(x: f32, y: f32) -> Self {
        let mut a = Accent::new(Kind::Spot);
        a.points[0] = [x, y].map(|v| bounded(v, 0., 1.));
        a.radius = 110.;
        a.intensity = 0.35;
        Self(a)
    }
    /// Follow the pointer inside a visible card. Rest at top center.
    pub fn pointer() -> Self {
        let mut a = Self::spot(0.5, 0.);
        a.0.follow = true;
        a
    }
    /// Direction towards the light. A zero vector selects upper left.
    pub fn rim(dx: f32, dy: f32) -> Self {
        let mut a = Self::spot(0., 0.);
        a.0.kind = Kind::Rim;
        let n = dx.hypot(dy);
        a.0.points[0] = if n.is_finite() && n > 1e-5 {
            [dx / n, dy / n]
        } else {
            [-0.6, -0.8]
        };
        a.0.radius = 60.;
        a.0.intensity = 0.65;
        a
    }
    pub fn color(mut self, color: Color) -> Self {
        self.0.colors[0] = color;
        self.0.themed = false;
        self
    }
    pub fn radius(mut self, pixels: f32) -> Self {
        self.0.radius = bounded(pixels, 1., 1024.);
        self
    }
    pub fn intensity(mut self, value: f32) -> Self {
        self.0.intensity = bounded(value, 0., 2.);
        self
    }
}

/// Smooth four-corner paint, clockwise from top left. Grain is locked to the surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mesh(Accent);
impl Mesh {
    pub fn new(colors: [Color; 4]) -> Self {
        let mut a = Accent::new(Kind::Mesh);
        a.colors = colors;
        a.themed = false;
        a.width = 1.;
        Self(a)
    }
    /// Peak brightness variation (0–0.25), cell size (1–16), stable seed.
    pub fn grain(mut self, amount: f32, size: f32, seed: u32) -> Self {
        self.0.amplitude = bounded(amount, 0., 0.25);
        self.0.width = bounded(size, 1., 16.);
        self.0.seed = seed;
        self
    }
}

/// Finite expanding ring, clipped to the rounded surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ripple(Accent);
impl Ripple {
    /// Fractional origin, duration clamped to 1–5000 ms.
    pub fn new(x: f32, y: f32, ms: u16) -> Self {
        let mut a = Accent::new(Kind::Ripple);
        a.duration = ms.clamp(1, 5000);
        a.points[0] = [x, y].map(|v| bounded(v, 0., 1.));
        Self(a)
    }
    pub fn color(mut self, color: Color) -> Self {
        self.0.colors[0] = color;
        self.0.themed = false;
        self
    }
}

fn bounded(x: f32, low: f32, high: f32) -> f32 {
    if x.is_finite() {
        x.clamp(low, high)
    } else {
        low
    }
}

/// Typed decorative paint accepted by Card and Scene. No layout or input ownership.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accent {
    kind: Kind,
    colors: [Color; 4],
    themed: bool,
    points: [[f32; 2]; 2],
    radius: f32,
    width: f32,
    amplitude: f32,
    intensity: f32,
    inner: f32,
    opacity: u8,
    seed: u32,
    speed: f32,
    duration: u16,
    follow: bool,
}
impl From<Electric> for Accent {
    fn from(a: Electric) -> Self {
        a.0
    }
}
impl From<Glow> for Accent {
    fn from(a: Glow) -> Self {
        a.0
    }
}
impl From<Light> for Accent {
    fn from(a: Light) -> Self {
        a.0
    }
}
impl From<Mesh> for Accent {
    fn from(a: Mesh) -> Self {
        a.0
    }
}
impl From<Ripple> for Accent {
    fn from(a: Ripple) -> Self {
        a.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u32)]
pub enum Kind {
    Border,
    Arc,
    Soft,
    Neon,
    Aura,
    Spot,
    Rim,
    Mesh,
    Ripple,
}

impl Accent {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            colors: [Color::rgb(255, 255, 255); 4],
            themed: true,
            points: [[0.; 2]; 2],
            radius: 16.,
            width: 0.,
            amplitude: 0.,
            intensity: 1.,
            inner: 0.18,
            opacity: 255,
            seed: 1,
            speed: 0.,
            duration: 0,
            follow: false,
        }
    }
    fn padding(self) -> i32 {
        match self.kind {
            Kind::Border => (self.amplitude + 3. * self.radius + 2. * self.width).ceil() as i32,
            Kind::Soft | Kind::Neon | Kind::Aura => (self.width + 2. * self.radius).ceil() as i32,
            _ => 0,
        }
    }
}

/// Resolved parameters shared by rasterizers. Samples live only on electric paint.
pub struct Field {
    pub kind: Kind,
    pub colors: [Color; 4],
    pub points: [[f32; 2]; 2],
    pub radius: f32,
    pub width: f32,
    pub grain: f32,
    pub strength: f32,
    pub inner: f32,
    pub seed: u32,
    pub progress: f32,
    samples: Box<[f32]>,
    pose: f32,
}

impl Field {
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }
    pub fn update(&mut self, a: &Accent, elapsed: u64, pointer: Option<[f32; 2]>, gain: f32) {
        self.points[0] = if a.follow {
            pointer.unwrap_or(a.points[0])
        } else {
            a.points[0]
        };
        let u = if a.duration == 0 {
            0.
        } else {
            (elapsed as f32 / a.duration as f32).min(1.)
        };
        self.progress = u;
        let envelope = if a.duration == 0 {
            1.
        } else {
            match self.kind {
                Kind::Border | Kind::Arc => (1. - u) * (1. - u),
                Kind::Ripple => 1. - u,
                _ => 4. * u * (1. - u),
            }
        };
        self.strength = a.intensity * (a.opacity as f32 / 255.) * envelope * bounded(gain, 0., 2.);
        if self.samples.is_empty() {
            return;
        }
        // Keep fractional time accurate on long-running windows.
        let t = if elapsed == u64::MAX {
            0.
        } else {
            ((elapsed as f64 * f64::from(a.speed) / 1000.) % 65536.) as f32
        };
        if t == self.pose {
            return;
        }
        self.pose = t;
        let closed = self.kind == Kind::Border;
        let steps = self.samples.len() - 1;
        let phase = t.floor() as u32;
        let f = t.fract();
        let blend = f * f * (3. - 2. * f);
        for (i, value) in self.samples.iter_mut().take(steps).enumerate() {
            let noise = |k: u32| {
                let seed = a.seed ^ (k & 65535).wrapping_mul(0x9e3779b9);
                // Periodic linear knots at four wavelengths. Fine detail carries less energy.
                let knot = |span: usize| {
                    let j = i / span;
                    let h = |idx: usize| {
                        hash(
                            seed ^ ((idx % (steps / span)) as u32).wrapping_mul(31)
                                ^ (span as u32 * 701),
                        )
                    };
                    h(j) + (h(j + 1) - h(j)) * (i % span) as f32 / span as f32
                };
                0.48 * knot(16) + 0.27 * knot(8) + 0.16 * knot(4) + 0.09 * knot(1)
            };
            let w = if closed {
                1.
            } else {
                (i.min(steps - i) as f32 / 8.).min(1.)
            };
            *value = a.amplitude * w * (noise(phase) * (1. - blend) + noise(phase + 1) * blend);
        }
        self.samples[steps] = if closed { self.samples[0] } else { 0. };
    }
}
fn hash(mut n: u32) -> f32 {
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    n ^= n >> 16;
    (n & 65535) as f32 / 32767.5 - 1.
}

impl Scene {
    /// Paint a single decorative pose. Arc coordinates are local and clipped to bounds.
    /// Returns false for empty/degenerate shapes or after 64 accents in this scene.
    pub fn accent(
        &mut self,
        bounds: Rect,
        clip: Rect,
        radius: u8,
        effect: impl Into<Accent>,
    ) -> bool {
        let a = effect.into();
        emit(
            self,
            bounds,
            clip,
            radius,
            &a,
            crate::Theme::dark().colors.primary,
        )
    }
}

pub fn follows(a: &Accent) -> bool {
    a.follow
}
pub fn running(a: &Accent, elapsed: u64) -> bool {
    (a.speed > 0. || elapsed < u64::from(a.duration))
        && a.intensity > 0.
        && a.opacity != 0
        && valid(a)
}
pub fn valid(a: &Accent) -> bool {
    a.intensity > 0. && a.opacity != 0 && (a.kind != Kind::Arc || a.points[0] != a.points[1])
}
// A clipped card can still have a visible arc. Conservatively cull only if
// even its maximum deviation and halo cannot reach the clip.
pub fn reaches(a: &Accent, b: Rect, clip: Rect) -> bool {
    if a.kind != Kind::Arc {
        return true;
    }
    let [[x, y], [u, v]] = a.points;
    let pad = (a.amplitude + 4. * a.radius + 4. * a.width).ceil() as i32;
    let area = Rect::new(
        b.left.saturating_add(x.min(u) as i32 - pad),
        b.top.saturating_add(y.min(v) as i32 - pad),
        (x - u).abs() as i32 + 2 * pad,
        (y - v).abs() as i32 + 2 * pad,
    );
    area.intersect(clip).is_some()
}

pub fn emit(
    scene: &mut Scene,
    b: Rect,
    clip: Rect,
    radius: u8,
    a: &Accent,
    primary: Color,
) -> bool {
    if scene.accents >= 64 || !valid(a) || b.intersect(b).is_none() {
        return false;
    }
    let Some(visible) = b.inset(-a.padding()).intersect(clip) else {
        return false;
    };
    if !reaches(a, b, visible) {
        return false;
    }
    let mut colors = a.colors;
    if a.themed {
        colors[0] = primary
    }
    let segments = match a.kind {
        Kind::Border | Kind::Arc => {
            let len = if a.kind == Kind::Arc {
                let [[x, y], [u, v]] = a.points;
                (x - u).hypot(y - v)
            } else {
                2. * (b.right.saturating_sub(b.left) as f32 + b.bottom.saturating_sub(b.top) as f32)
            };
            // About one knot per two logical pixels, aligned for cyclic octaves.
            ((len * 0.5).ceil() as usize)
                .clamp(32, 512)
                .next_multiple_of(16)
        }
        _ => 0,
    };
    let mut field = Box::new(Field {
        kind: a.kind,
        colors,
        points: a.points,
        radius: a.radius,
        width: a.width,
        grain: a.amplitude,
        strength: 0.,
        inner: a.inner,
        seed: a.seed,
        progress: 0.,
        samples: if segments == 0 {
            Box::default()
        } else {
            vec![0.; segments + 1].into_boxed_slice()
        },
        pose: -1.,
    });
    field.update(a, 0, None, 1.);
    scene.accents += 1;
    scene.paint.push(Paint::Effect {
        bounds: b,
        visible,
        radius,
        color: colors[0],
        effect: Effect::Accent(field),
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn samples(a: Electric) -> Vec<f32> {
        let b = Rect::new(0, 0, 4000, 500);
        let mut s = Scene::default();
        if !s.accent(b, b, 15, a) {
            return vec![];
        }
        let Paint::Effect {
            effect: Effect::Accent(f),
            ..
        } = &s.paint[0]
        else {
            panic!()
        };
        f.samples.to_vec()
    }
    #[test]
    fn periodic_seeds_endpoints_and_limits() {
        let b = Electric::border().seed(u32::MAX).amplitude(999.);
        let v = samples(b);
        assert_eq!(v.len(), 513);
        assert_eq!(v.first(), v.last());
        assert_eq!(v, samples(b));
        assert_ne!(v, samples(b.seed(3)));
        assert!(v.iter().all(|x| x.is_finite() && x.abs() <= 24.));
        assert!(samples(Electric::arc([0; 2], [0; 2])).is_empty());
        let arc = samples(Electric::arc([0, 0], [100, 12]));
        assert_eq!(arc.first(), Some(&0.));
        assert_eq!(arc.last(), Some(&0.));
        let mut scene = Scene::default();
        let r = Rect::new(0, 0, 40, 80);
        assert!(!scene.accent(Rect::new(0, 0, 0, 1), r, 1, b));
        for i in 0..65 {
            assert_eq!(scene.accent(r, r, 20, b), i < 64);
        }
        assert!(!running(&b.animate(f32::NAN).0, 0));
        assert_eq!(Glow::soft().radius(f32::INFINITY).0.radius, 1.);
        assert_eq!(Light::rim(f32::NAN, 1.).0.points[0], [-0.6, -0.8]);
    }
}
