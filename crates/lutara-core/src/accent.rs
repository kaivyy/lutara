//! Local, source-over analytic paint and procedural materials. All distances are in logical pixels.
use crate::{
    Color, Rect, Scene,
    scene::{Effect, Paint},
};

/// One electric border or local arc with endpoints relative to the surface's top left.
/// Supports opt-in bounded multi-strand (1..=3), branching forks (0..=4), and flicker.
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
        a.colors[2] = Color::rgb(64, 148, 255);
        a.strands = 1;
        a.strand_gap = 3.0;
        a.forks = 0;
        a.fork_length = 22.0;
        a.inner = 1.;
        a.param_c = 0.7;
        Self(a)
    }
    /// Calm single-strand border with gentle plasma motion and refined glow.
    pub fn calm() -> Self {
        Self::border()
            .colors(Color::rgb(236, 248, 255), Color::rgb(78, 168, 255))
            .cool_color(Color::rgb(42, 92, 212))
            .thickness(0.75)
            .halo(8.0, 0.88)
            .amplitude(2.2)
            .strands(1)
            .forks(0)
            .flicker(0.1)
    }
    /// Energetic dual-strand border with branching forks and subtle flicker.
    pub fn charged() -> Self {
        Self::border()
            .colors(Color::rgb(244, 252, 255), Color::rgb(56, 189, 248))
            .cool_color(Color::rgb(99, 102, 241))
            .thickness(0.72)
            .halo(8.0, 0.85)
            .amplitude(5.0)
            .strands(2)
            .strand_gap(2.8)
            .forks(2)
            .fork_length(32.0)
            .flicker(0.2)
    }
    /// High-energy three-strand plasma border with four tapering forks.
    pub fn storm() -> Self {
        Self::border()
            .colors(Color::rgb(252, 250, 255), Color::rgb(139, 92, 246))
            .cool_color(Color::rgb(56, 189, 248))
            .thickness(0.86)
            .halo(13.5, 1.35)
            .amplitude(11.)
            .strands(3)
            .strand_gap(4.0)
            .forks(4)
            .fork_length(40.0)
            .flicker(0.5)
    }
    /// Coordinates clamp to ±16,384. Coincident endpoints produce no paint.
    pub fn arc(from: [i32; 2], to: [i32; 2]) -> Self {
        let mut a = Self::border();
        a.0.kind = Kind::Arc;
        a.0.points[0] = from.map(|x| x.clamp(-16384, 16384) as f32);
        a.0.points[1] = to.map(|x| x.clamp(-16384, 16384) as f32);
        a.0.amplitude = 10.;
        a
    }
    pub fn colors(mut self, core: Color, halo: Color) -> Self {
        self.0.colors[0] = halo;
        self.0.colors[1] = core;
        self.0.themed = false;
        self
    }
    /// Outer cooling tint blended along the halo and tapering forks.
    pub fn cool_color(mut self, cool: Color) -> Self {
        self.0.colors[2] = cool;
        self.0.flags |= FLAG_COOL_COLOR;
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
    /// Bounded parallel strand count (1..=3). Single strand is the lightweight default.
    pub fn strands(mut self, count: u8) -> Self {
        self.0.strands = count.clamp(1, 3);
        self
    }
    /// Lateral separation between additional strands in logical pixels (0..=12).
    pub fn strand_gap(mut self, pixels: f32) -> Self {
        self.0.strand_gap = bounded(pixels, 0., 12.);
        self
    }
    /// Opt-in tapering branch count (0..=4). Zero allocates no branch segments.
    pub fn forks(mut self, count: u8) -> Self {
        self.0.forks = count.min(4);
        self
    }
    /// Approximate fork reach in logical pixels (8..=64).
    pub fn fork_length(mut self, pixels: f32) -> Self {
        self.0.fork_length = bounded(pixels, 8., 64.);
        self
    }
    /// Fine detail in the periodic trace, from broad waves (0) to jagged plasma (1).
    pub fn detail(mut self, amount: f32) -> Self {
        self.0.param_c = bounded(amount, 0., 1.);
        self
    }

    /// Relative brightness of the tapered branches (0..=1).
    pub fn fork_energy(mut self, amount: f32) -> Self {
        self.0.inner = bounded(amount, 0., 1.);
        self
    }

    /// Bounded brightness shimmer while animating (0..=1). Frozen under reduced motion.
    pub fn flicker(mut self, amount: f32) -> Self {
        self.0.flicker = bounded(amount, 0., 1.);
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
        Self(Accent::new(Kind::Soft)).radius(11.).intensity(0.72)
    }
    pub fn neon() -> Self {
        Self(Accent::new(Kind::Neon))
    }
    /// Blend smoothly around the full rounded perimeter between accent colors.
    pub fn aura(second: Color) -> Self {
        let mut a = Accent::new(Kind::Aura);
        a.colors[1] = second;
        a.colors[2] = second;
        Self(a)
    }
    /// Supply an optional third cyclic color stop for `Glow::aura`.
    pub fn third(mut self, third: Color) -> Self {
        self.0.colors[2] = third;
        self.0.flags |= FLAG_THIRD_COLOR;
        self
    }
    /// Rotate a `Glow::aura` spectrum around the perimeter in cycles per second (-4..=4, negative reverses direction).
    /// Zero remains completely static.
    pub fn animate(mut self, speed: f32) -> Self {
        self.0.speed = bounded(speed, -4., 4.);
        self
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
        a.intensity = 0.42;
        Self(a)
    }
    /// Follow the pointer inside a visible card. Rest at top center with zero idle clock.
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
        a.0.radius = 48.;
        a.0.intensity = 0.72;
        a
    }
    /// Diagonal specular sheen clipped cleanly to rounded bounds. Static by default (0 idle redraws).
    pub fn sheen() -> Self {
        let mut a = Accent::new(Kind::Sheen);
        a.colors[0] = Color::WHITE;
        a.themed = false;
        a.points[0] = [0.35, 0.5];
        a.width = 0.16;
        a.amplitude = 0.38;
        a.intensity = 0.45;
        Self(a)
    }
    /// Pointer-responsive rounded border spotlight that also illuminates adjacent grid tiles.
    pub fn border_spot() -> Self {
        let mut a = Accent::new(Kind::BorderSpot);
        a.points[0] = [0.5, 0.5];
        a.radius = 140.;
        a.width = 1.5;
        a.inner = 0.18;
        a.intensity = 0.85;
        a.follow = true;
        Self(a)
    }
    /// Static rounded border spotlight pinned at fractional bounds coordinates.
    pub fn border_spot_at(x: f32, y: f32) -> Self {
        let mut a = Self::border_spot();
        a.0.follow = false;
        a.0.points[0] = [x, y].map(|v| bounded(v, -4., 5.));
        a
    }
    /// Specular sheen half-width as a fraction of card width (`0.04..=0.6`).
    pub fn band_width(mut self, fraction: f32) -> Self {
        self.0.width = bounded(fraction, 0.04, 0.6);
        self
    }
    /// Diagonal slope of the sheen streak (`-1.5..=1.5`).
    pub fn slant(mut self, skew: f32) -> Self {
        if skew.is_finite() {
            self.0.amplitude = skew.clamp(-1.5, 1.5);
        }
        self
    }
    /// Horizontal placement for a static `Light::sheen()` (`0.0..=1.0`).
    pub fn position(mut self, t: f32) -> Self {
        self.0.points[0][0] = bounded(t, 0., 1.);
        self
    }
    /// One-shot eased sweep across the surface (`100..=5000` ms), settling to zero idle redraws.
    pub fn sweep(mut self, ms: u16) -> Self {
        self.0.duration = ms.clamp(100, 5000);
        self.0.speed = 0.;
        self
    }
    /// Opt-in continuous sheen cadence (`0.0..=4.0` cycles/sec). Frozen under reduced motion.
    pub fn animate(mut self, cycles_per_sec: f32) -> Self {
        self.0.speed = bounded(cycles_per_sec, 0., 4.);
        self.0.duration = 0;
        self
    }
    /// Border highlight thickness in logical pixels for `Light::border_spot` (`0.75..=6.0`).
    pub fn thickness(mut self, pixels: f32) -> Self {
        self.0.width = bounded(pixels, 0.75, 6.);
        self
    }
    /// Soft interior wash factor inside `Light::border_spot` (`0.0..=1.0`).
    pub fn inner_wash(mut self, amount: f32) -> Self {
        self.0.inner = bounded(amount, 0., 1.);
        self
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

/// Perceptual OKLab mesh gradient with 2..=6 control points, aspect-correct weighting,
/// optional warp/drift, and triangular-PDF film grain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mesh(Accent);
impl Mesh {
    /// Four-corner mesh gradient, clockwise from top left.
    pub fn new(colors: [Color; 4]) -> Self {
        let mut a = Accent::new(Kind::Mesh);
        a.colors[0] = colors[0];
        a.colors[1] = colors[1];
        a.colors[2] = colors[2];
        a.colors[3] = colors[3];
        a.points[0] = [0.0, 0.0];
        a.points[1] = [1.0, 0.0];
        a.points[2] = [1.0, 1.0];
        a.points[3] = [0.0, 1.0];
        a.strands = 4; // point count
        a.themed = false;
        a.width = 1.;
        a.inner = 1.5; // IDW sharpness
        Self(a)
    }

    /// Flexible 2..=6 custom normalized `[0..=1, 0..=1]` control points blended in OKLab.
    pub fn points(stops: &[([f32; 2], Color)]) -> Result<Self, &'static str> {
        if !(2..=6).contains(&stops.len()) {
            return Err("mesh requires 2 to 6 control points");
        }
        let mut a = Accent::new(Kind::Mesh);
        a.themed = false;
        a.width = 1.;
        a.inner = 2.0;
        a.strands = stops.len() as u8;
        for (i, &(pos, color)) in stops.iter().enumerate() {
            a.points[i] = [bounded(pos[0], 0., 1.), bounded(pos[1], 0., 1.)];
            a.colors[i] = color;
        }
        Ok(Self(a))
    }

    /// Spatial locality exponent (1.0..=3.0). Higher values localize each point.
    pub fn sharpness(mut self, value: f32) -> Self {
        self.0.inner = bounded(value, 1.0, 3.0);
        self
    }

    /// Smooth organic domain warp (0..=1).
    pub fn warp(mut self, amount: f32) -> Self {
        self.0.param_c = bounded(amount, 0., 1.);
        self
    }

    /// Gentle orbital drift of control points (`amount`: 0..=0.25, `speed`: 0..=4 cycles/sec).
    /// Zero remains static.
    pub fn drift(mut self, amount: f32, speed: f32) -> Self {
        self.0.fork_length = bounded(amount, 0., 0.25);
        self.0.speed = bounded(speed, 0., 4.);
        self
    }

    /// Triangular-PDF film grain: peak brightness variation (0–0.25), physical pixel cell size (1–16), seed.
    pub fn grain(mut self, amount: f32, size: f32, seed: u32) -> Self {
        self.0.amplitude = bounded(amount, 0., 0.25);
        self.0.width = bounded(size, 1., 16.);
        self.0.seed = seed;
        self
    }

    /// Optional quantized film-grain update rate in Hz (0–24). Frozen under reduced motion.
    pub fn grain_animated(mut self, hz: f32) -> Self {
        self.0.flicker = bounded(hz, 0., 24.);
        self
    }
}

/// Independently authored analytic procedural materials with zero offscreen textures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material(Accent);
impl Material {
    /// Polished metal with broad studio reflections over a curved surface.
    pub fn liquid_metal() -> Self {
        Self::chrome()
    }
    pub fn chrome() -> Self {
        let mut a = Accent::new(Kind::LiquidMetal);
        a.themed = false;
        a.colors[0] = Color::rgb(218, 226, 238);
        a.colors[1] = Color::rgb(34, 42, 56);
        a.radius = 0.53; // roughness
        a.amplitude = 0.025; // iridescence
        a.inner = 4.0; // bevel width
        a.param_c = 0.22; // amplitude of the two surface waves
        Self(a)
    }
    pub fn gold() -> Self {
        let mut a = Self::chrome();
        a.0.colors[0] = Color::rgb(248, 202, 126);
        a.0.colors[1] = Color::rgb(82, 54, 18);
        a.0.radius = 0.50;
        a.0.amplitude = 0.04;
        a
    }
    pub fn rose_gold() -> Self {
        let mut a = Self::chrome();
        a.0.colors[0] = Color::rgb(238, 184, 174);
        a.0.colors[1] = Color::rgb(78, 44, 48);
        a.0.radius = 0.52;
        a.0.amplitude = 0.12;
        a
    }
    pub fn titanium() -> Self {
        let mut a = Self::chrome();
        a.0.colors[0] = Color::rgb(172, 180, 192);
        a.0.colors[1] = Color::rgb(28, 32, 40);
        a.0.radius = 0.62;
        a.0.amplitude = 0.06;
        a.0.param_c = 0.19;
        a
    }

    /// Thin-film spectral interference sheen over a smooth bevelled surface.
    pub fn iridescent() -> Self {
        Self::pearl()
    }
    pub fn pearl() -> Self {
        let mut a = Accent::new(Kind::Iridescent);
        a.themed = false;
        a.colors[0] = Color::rgb(238, 242, 248);
        a.colors[1] = Color::rgb(180, 205, 240);
        a.radius = 0.30; // spectral shift
        a.amplitude = 0.23; // iridescence strength
        a.inner = 4.0; // bevel width
        a.param_c = 0.26; // surface dome
        Self(a)
    }
    pub fn oil_slick() -> Self {
        let mut a = Self::pearl();
        a.0.colors[0] = Color::rgb(22, 26, 36);
        a.0.colors[1] = Color::rgb(52, 60, 82);
        a.0.amplitude = 0.85;
        a.0.radius = 0.65;
        a
    }
    pub fn prism() -> Self {
        let mut a = Self::pearl();
        a.0.colors[0] = Color::rgb(246, 248, 252);
        a.0.colors[1] = Color::rgb(220, 232, 252);
        a.0.amplitude = 0.78;
        a.0.radius = 0.95;
        a
    }

    /// Tactile molded polymer with dome/dished bevel, GGX highlight, and dielectric Fresnel.
    pub fn plastic(base: Color) -> Self {
        Self::matte(base)
    }
    pub fn glossy(base: Color) -> Self {
        let mut a = Accent::new(Kind::Plastic);
        a.themed = false;
        a.colors[0] = base;
        a.radius = 0.16; // roughness
        a.amplitude = 0.55; // dome curvature (-1..1)
        a.inner = 4.0; // bevel width
        a.param_c = 0.85; // specular strength
        Self(a)
    }
    pub fn matte(base: Color) -> Self {
        let mut a = Self::glossy(base);
        a.0.radius = 0.62;
        a.0.amplitude = 0.20;
        a.0.param_c = 0.30;
        a
    }
    pub fn dished(base: Color) -> Self {
        let mut a = Self::glossy(base);
        a.0.radius = 0.24;
        a.0.amplitude = -0.55; // concave inward dome
        a.0.param_c = 0.72;
        a
    }

    pub fn color(mut self, base: Color) -> Self {
        self.0.colors[0] = base;
        self.0.themed = false;
        self
    }
    pub fn shadow_color(mut self, deep: Color) -> Self {
        self.0.colors[1] = deep;
        self
    }
    /// Surface roughness (`0.06..=0.95`).
    pub fn roughness(mut self, value: f32) -> Self {
        self.0.radius = bounded(value, 0.06, 0.95);
        self
    }
    /// Render as a hollow border frame of the given logical pixel width (`0` = filled slab).
    pub fn border(mut self, pixels: f32) -> Self {
        self.0.width = bounded(pixels, 0., 24.);
        if self.0.width > 0.0 {
            self.0.flags |= FLAG_MATERIAL_BORDER;
        } else {
            self.0.flags &= !FLAG_MATERIAL_BORDER;
        }
        self
    }
    /// Thin-film iridescence intensity (`0..=1`) or dome curvature (`-1..=1` for Plastic).
    pub fn iridescence(mut self, amount: f32) -> Self {
        if self.0.kind == Kind::Plastic {
            self.0.amplitude = bounded(amount, -1., 1.);
        } else {
            self.0.amplitude = bounded(amount, 0., 1.);
        }
        self
    }
    /// Dome curvature (`-1..=1`, negative is dished) for `Material::plastic`.
    pub fn curvature(mut self, value: f32) -> Self {
        self.0.amplitude = bounded(value, -1., 1.);
        self
    }
    /// Bevel width in logical pixels (`2..=36`).
    pub fn bevel(mut self, pixels: f32) -> Self {
        self.0.inner = bounded(pixels, 2., 36.);
        self
    }
    /// Slow organic surface flow (`0..=4`). Ignored for static `Material::plastic`.
    pub fn animate(mut self, speed: f32) -> Self {
        if self.0.kind != Kind::Plastic {
            self.0.speed = bounded(speed, 0., 4.);
        }
        self
    }
    pub fn seed(mut self, seed: u32) -> Self {
        self.0.seed = seed;
        self
    }
    pub fn opacity(mut self, value: u8) -> Self {
        self.0.opacity = value;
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

pub const FLAG_COOL_COLOR: u8 = 1 << 0;
pub const FLAG_THIRD_COLOR: u8 = 1 << 1;
pub const FLAG_MATERIAL_BORDER: u8 = 1 << 2;

/// Typed decorative paint accepted by Card and Scene. No layout or input ownership.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accent {
    kind: Kind,
    colors: [Color; 6],
    themed: bool,
    points: [[f32; 2]; 6],
    radius: f32,
    width: f32,
    amplitude: f32,
    intensity: f32,
    inner: f32,
    param_c: f32,
    strand_gap: f32,
    fork_length: f32,
    flicker: f32,
    strands: u8,
    forks: u8,
    flags: u8,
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
impl From<Material> for Accent {
    fn from(a: Material) -> Self {
        a.0
    }
}
impl From<Ripple> for Accent {
    fn from(a: Ripple) -> Self {
        a.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Kind {
    Border = 0,
    Arc = 1,
    Soft = 2,
    Neon = 3,
    Aura = 4,
    Spot = 5,
    Rim = 6,
    Mesh = 7,
    Ripple = 8,
    LiquidMetal = 9,
    Iridescent = 10,
    Plastic = 11,
    Sheen = 12,
    BorderSpot = 13,
}

impl Accent {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            colors: [Color::rgb(255, 255, 255); 6],
            themed: true,
            points: [[0.; 2]; 6],
            radius: 16.,
            width: 0.,
            amplitude: 0.,
            intensity: 1.,
            inner: 0.18,
            param_c: 0.,
            strand_gap: 0.,
            fork_length: 0.,
            flicker: 0.,
            strands: 1,
            forks: 0,
            flags: 0,
            opacity: 255,
            seed: 1,
            speed: 0.,
            duration: 0,
            follow: false,
        }
    }
    fn padding(self) -> i32 {
        match self.kind {
            Kind::Border => {
                let strand_pad = if self.strands > 1 {
                    self.strand_gap * f32::from(self.strands - 1) * 0.75
                } else {
                    0.
                };
                let fork_pad = if self.forks > 0 {
                    self.fork_length * 0.55
                } else {
                    0.
                };
                (self.amplitude + strand_pad + fork_pad + 3.5 * self.radius + 2. * self.width)
                    .ceil() as i32
            }
            Kind::Soft | Kind::Neon | Kind::Aura => (self.width + 2. * self.radius).ceil() as i32,
            _ => 0,
        }
    }
}

/// Resolved parameters shared by rasterizers. Samples live only on electric and mesh paint.
pub struct Field {
    pub kind: Kind,
    pub colors: [Color; 6],
    pub points: [[f32; 2]; 2],
    pub radius: f32,
    pub width: f32,
    pub param_a: f32,
    pub param_b: f32,
    pub param_c: f32,
    pub param_d: f32,
    pub strength: f32,
    pub seed: u32,
    pub progress: f32,
    pub steps: u32,
    pub strands: u8,
    pub forks: u8,
    pub flags: u8,
    samples: Box<[f32]>,
    pose: f32,
    length_px: f32,
}

impl Field {
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }
    pub fn packed_flags(&self) -> u32 {
        u32::from(self.strands) | (u32::from(self.forks) << 8) | (u32::from(self.flags) << 16)
    }
    pub fn update(&mut self, a: &Accent, elapsed: u64, pointer: Option<[f32; 2]>, gain: f32) {
        self.points[0] = if a.follow {
            pointer.unwrap_or(a.points[0])
        } else {
            a.points[0]
        };
        let reduced = elapsed == u64::MAX;
        let u = if a.duration == 0 {
            0.
        } else if reduced {
            1.
        } else {
            (elapsed as f32 / a.duration as f32).min(1.)
        };
        let envelope = if a.duration == 0 {
            if (self.kind == Kind::Sheen && a.speed > 0. && reduced)
                || (self.kind == Kind::BorderSpot && a.follow && (pointer.is_none() || reduced))
            {
                0.
            } else {
                1.
            }
        } else {
            match self.kind {
                Kind::Border | Kind::Arc => (1. - u) * (1. - u),
                Kind::Ripple => 1. - u,
                Kind::Sheen => {
                    if reduced || u >= 1. {
                        0.
                    } else {
                        (u * std::f32::consts::PI).sin()
                    }
                }
                _ => 4. * u * (1. - u),
            }
        };
        let flow = if reduced || a.speed == 0. {
            0.
        } else {
            ((elapsed as f64 * f64::from(a.speed) / 1000.) % 65536.) as f32
        };
        let flicker_gain = if !reduced
            && a.flicker > 0.
            && (a.speed > 0. || a.duration > 0)
            && matches!(self.kind, Kind::Border | Kind::Arc)
        {
            let ph = (elapsed as f64 * 0.023 + f64::from(a.seed & 1023)) as f32;
            1.0 - 0.26 * a.flicker * (0.5 + 0.5 * ph.sin())
        } else {
            1.0
        };
        self.strength = a.intensity
            * (a.opacity as f32 / 255.)
            * envelope
            * flicker_gain
            * bounded(gain, 0., 2.);
        self.progress = match self.kind {
            Kind::Ripple => u,
            Kind::Sheen if a.duration > 0 => {
                if u <= 0. {
                    0.
                } else if u >= 1. {
                    1.
                } else {
                    let denom = 1.0 - (-10.0_f32).exp2();
                    ((1.0 - (-10.0 * u).exp2()) / denom).clamp(0., 1.)
                }
            }
            Kind::Sheen if a.speed > 0. => flow.rem_euclid(1.),
            Kind::Sheen => a.points[0][0],
            Kind::Aura => flow.rem_euclid(1.),
            Kind::LiquidMetal | Kind::Iridescent => flow,
            _ => u,
        };
        if self.kind == Kind::Mesh {
            let count = self.strands as usize;
            let frame_step = if !reduced && a.flicker > 0.0 {
                ((elapsed as f64 * f64::from(a.flicker) / 1000.0).floor() as u64 & 65535) as u32
            } else {
                0
            };
            self.seed = a.seed ^ frame_step.wrapping_mul(0x9e3779b9);
            let drift = if reduced { 0.0 } else { a.fork_length };
            let ang_base = flow * std::f32::consts::TAU;
            for i in 0..count {
                let [bx, by] = a.points[i];
                if drift > 0.0 && a.speed > 0.0 {
                    #[allow(clippy::approx_constant)]
                    let ph = ang_base + (i as f32 + 1.0) * 1.618_034 + (a.seed & 255) as f32 * 0.03;
                    let dx = ph.cos() * drift;
                    let dy = (ph * 0.77 + 1.1).sin() * drift;
                    self.samples[i * 2] = (bx + dx).clamp(0.0, 1.0);
                    self.samples[i * 2 + 1] = (by + dy).clamp(0.0, 1.0);
                } else {
                    self.samples[i * 2] = bx;
                    self.samples[i * 2 + 1] = by;
                }
            }
            return;
        }
        if !matches!(self.kind, Kind::Border | Kind::Arc) || self.samples.is_empty() {
            return;
        }
        let t = flow;
        if t == self.pose {
            return;
        }
        self.pose = t;
        let closed = self.kind == Kind::Border;
        let steps = self.steps as usize;
        let stride = steps + 1;
        let strands = self.strands as usize;
        let phase = t.floor() as u32;
        let f = t.fract();
        let blend = f * f * (3. - 2. * f);

        for s in 0..strands {
            let core_base = s * 2 * stride;
            let halo_base = core_base + stride;
            let strand_seed = a.seed ^ ((s as u32).wrapping_mul(0x85ebca6b));
            let amp_scale = match s {
                0 => 1.0,
                1 => 0.82,
                _ => 0.68,
            };
            let lateral_bias = match s {
                0 => 0.0,
                1 => a.strand_gap,
                _ => -a.strand_gap,
            };
            for i in 0..steps {
                let noise = |k: u32| {
                    let seed = strand_seed ^ (k & 65535).wrapping_mul(0x9e3779b9);
                    let knot = |span: usize| {
                        let span = span.min(steps).max(1);
                        let j = i / span;
                        let count = (steps / span).max(1);
                        let h = |idx: usize| {
                            hash(
                                seed ^ ((idx % count) as u32).wrapping_mul(31)
                                    ^ (span as u32 * 701),
                            )
                        };
                        h(j) + (h(j + 1) - h(j)) * (i % span) as f32 / span as f32
                    };
                    // Blend broad plasma waves with crisp micro-jags.
                    let fine = a.param_c;
                    (0.76 - 0.37 * fine) * knot(16)
                        + 0.24 * knot(8)
                        + fine * (0.22 * knot(4) + 0.15 * knot(1))
                };
                let w = if closed {
                    1.
                } else {
                    let edge = (i.min(steps - i) as f32 / (steps as f32 * 0.12).max(4.0)).min(1.);
                    edge * edge * (3. - 2. * edge)
                };
                let sep_wave = if s == 0 {
                    0.0
                } else {
                    let ph = i as f32 / steps as f32 * std::f32::consts::TAU * (1.0 + s as f32)
                        + t * 1.4;
                    lateral_bias * (0.4 + 0.6 * ph.sin())
                };
                let disp = a.amplitude
                    * amp_scale
                    * (noise(phase) * (1. - blend) + noise(phase + 1) * blend)
                    + sep_wave;
                self.samples[core_base + i] = w * disp;
            }
            self.samples[core_base + steps] = if closed { self.samples[core_base] } else { 0. };
            // Three-pass box blur produces a clean, spike-free halo curve decoupled from fine jags.
            self.samples
                .copy_within(core_base..core_base + stride, halo_base);
            let mut tmp = [0.0f32; 513];
            for _ in 0..3 {
                for i in 0..steps {
                    let prev = if i == 0 {
                        if closed {
                            self.samples[halo_base + steps - 1]
                        } else {
                            self.samples[halo_base]
                        }
                    } else {
                        self.samples[halo_base + i - 1]
                    };
                    let cur = self.samples[halo_base + i];
                    let next = self.samples[halo_base + i + 1];
                    tmp[i] = 0.25 * prev + 0.5 * cur + 0.25 * next;
                }
                tmp[steps] = if closed { tmp[0] } else { 0.0 };
                self.samples[halo_base..halo_base + stride].copy_from_slice(&tmp[..stride]);
            }
        }

        // Store a fork in six floats. Its lateral coordinate is monotone so
        // rasterizers can locate one of three bends in constant time.
        let fork_base = strands * 2 * stride;
        let len = self.length_px;
        for k in 0..self.forks as usize {
            let fseed = a.seed ^ ((k as u32 + 1).wrapping_mul(0x27d4eb2d));
            let h0 = hash(fseed ^ 11) * 0.5 + 0.5;
            let u0 = if closed {
                (k as f32 + 0.25 + 0.5 * h0) / (self.forks as f32).max(1.0)
            } else {
                0.15 + 0.70 * ((k as f32 + 0.5 * h0) / (self.forks as f32).max(1.0))
            }
            .clamp(0.05, 0.95);
            let idx = ((u0 * steps as f32).round() as usize).min(steps);
            let ax = idx as f32 * (len / steps as f32);
            let ay = self.samples[idx];
            let dir_x = if hash(fseed ^ 23) >= 0.0 { 1.0 } else { -1.0 };
            let dir_y = if hash(fseed ^ 37) > 0. { 1. } else { -1. };
            let reach = a.fork_length * (0.78 + 0.16 * hash(fseed ^ 53));
            let sway = 0.06 * (t * 1.7 + k as f32).sin();
            let out = fork_base + k * 6;
            self.samples[out..out + 6].copy_from_slice(&[
                ax,
                ay,
                dir_y * reach * (0.66 + 0.09 * hash(fseed ^ 79)),
                dir_x * reach * (0.36 + sway),
                dir_x * reach * (0.22 + 0.08 * hash(fseed ^ 89)),
                dir_x * reach * (0.67 + sway),
            ]);
        }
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
    a.follow && a.kind != Kind::BorderSpot
}
pub fn follows_nearby(a: &Accent) -> Option<f32> {
    (a.follow && a.kind == Kind::BorderSpot).then_some(a.radius)
}
pub fn running(a: &Accent, elapsed: u64) -> bool {
    let animated_grain = a.kind == Kind::Mesh && a.amplitude > 0.0 && a.flicker > 0.0;
    let animated_drift = a.kind == Kind::Mesh && a.fork_length > 0.0 && a.speed > 0.0;
    let continuous = match a.kind {
        Kind::Mesh => animated_grain || animated_drift,
        Kind::Plastic | Kind::Soft | Kind::Neon | Kind::BorderSpot => false,
        Kind::Aura => a.speed != 0.,
        _ => a.speed > 0.,
    };
    (continuous || elapsed < u64::from(a.duration))
        && a.intensity > 0.
        && a.opacity != 0
        && valid(a)
}
pub fn valid(a: &Accent) -> bool {
    a.intensity > 0. && a.opacity != 0 && (a.kind != Kind::Arc || a.points[0] != a.points[1])
}
// A clipped card can still have a visible arc. Conservatively cull only if
// even its maximum deviation, forks, and halo cannot reach the clip.
pub fn reaches(a: &Accent, b: Rect, clip: Rect) -> bool {
    if a.kind != Kind::Arc {
        return true;
    }
    let [[x, y], [u, v]] = [a.points[0], a.points[1]];
    let extra = if a.forks > 0 { a.fork_length } else { 0.0 }
        + if a.strands > 1 {
            a.strand_gap * f32::from(a.strands - 1)
        } else {
            0.0
        };
    let pad = (a.amplitude + extra + 4. * a.radius + 4. * a.width).ceil() as i32;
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
    if !valid(a) || b.intersect(b).is_none() {
        scene.record_diagnostic(crate::EffectDiagnostic {
            limit: crate::EffectLimit::AccentInvalid,
            outcome: crate::EffectOutcome::Rejected,
            requested: 1,
            capacity: Scene::MAX_ACCENTS as u32,
        });
        return false;
    }
    let Some(visible) = b.inset(-a.padding()).intersect(clip) else {
        return false;
    };
    if !reaches(a, b, visible) {
        return false;
    }
    if usize::from(scene.accents) >= Scene::MAX_ACCENTS {
        scene.record_diagnostic(crate::EffectDiagnostic {
            limit: crate::EffectLimit::SceneAccents,
            outcome: crate::EffectOutcome::Omitted,
            requested: u32::from(scene.accents) + 1,
            capacity: Scene::MAX_ACCENTS as u32,
        });
        return false;
    }
    let mut colors = a.colors;
    if a.themed {
        colors[0] = primary;
    }
    if matches!(a.kind, Kind::Border | Kind::Arc) {
        // Electric uses the unused fourth color alpha for branch gain.
        colors[3].3 = (a.inner * 255.).round() as u8;
    }
    let (steps, length_px, tail_len) = match a.kind {
        Kind::Border | Kind::Arc => {
            let len = if a.kind == Kind::Arc {
                let [[x, y], [u, v]] = [a.points[0], a.points[1]];
                (x - u).hypot(y - v)
            } else {
                let w = b.right.saturating_sub(b.left) as f32;
                let h = b.bottom.saturating_sub(b.top) as f32;
                let r = f32::from(radius).min(w * 0.5).min(h * 0.5);
                2. * (w + h) - (8. - std::f32::consts::TAU) * r
            };
            // About one knot per two logical pixels, aligned for cyclic octaves.
            let seg = ((len * 0.5).ceil() as usize)
                .clamp(32, 512)
                .next_multiple_of(16);
            let strands = usize::from(a.strands.clamp(1, 3));
            let forks = usize::from(a.forks.min(4));
            (
                seg as u32,
                len.max(1.0),
                strands * 2 * (seg + 1) + forks * 6,
            )
        }
        Kind::Mesh => {
            let count = usize::from(a.strands.clamp(2, 6));
            (count as u32, 1.0, count * 2)
        }
        _ => (0, 1.0, 0),
    };
    let px_per_knot = if steps > 0 && matches!(a.kind, Kind::Border | Kind::Arc) {
        (length_px / steps as f32).max(0.5)
    } else {
        a.param_c
    };
    let (param_a, param_b, param_c, param_d) = match a.kind {
        Kind::Border | Kind::Arc => (a.amplitude, a.strand_gap, px_per_knot, length_px),
        _ => (a.amplitude, a.inner, a.param_c, 0.0),
    };
    let mut field = Box::new(Field {
        kind: a.kind,
        colors,
        points: [a.points[0], a.points[1]],
        radius: a.radius,
        width: a.width,
        param_a,
        param_b,
        param_c,
        param_d,
        strength: 0.,
        seed: a.seed,
        progress: 0.,
        steps,
        strands: a.strands,
        forks: a.forks,
        flags: a.flags,
        samples: if tail_len == 0 {
            Box::default()
        } else {
            vec![0.; tail_len].into_boxed_slice()
        },
        pose: -1.,
        length_px,
    });
    field.update(a, 0, None, 1.);
    scene.accents += 1;
    scene.push_paint(Paint::Effect {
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
    fn field_for(a: impl Into<Accent>) -> Field {
        let b = Rect::new(0, 0, 4000, 500);
        let mut s = Scene::default();
        assert!(s.accent(b, b, 15, a));
        let Paint::Effect {
            effect: Effect::Accent(f),
            ..
        } = s.paint.pop().unwrap()
        else {
            panic!()
        };
        *f
    }
    #[test]
    fn reversed_aura_and_seeded_forks_are_bounded() {
        let aura = Glow::aura(Color::rgb(85, 156, 255)).animate(-1.);
        let mut wave = field_for(aura);
        assert!(running(&aura.0, 0));
        wave.update(&aura.0, 250, None, 1.);
        assert_eq!(wave.progress, 0.75);
        wave.update(&aura.0, u64::MAX, None, 1.);
        assert_eq!(wave.progress, 0.);
        let bolt = Electric::storm().seed(22).fork_energy(0.5);
        let path = field_for(bolt);
        assert_eq!(path.colors[3].3, 128);
        let stride = path.steps as usize + 1;
        for line in path.samples[..6 * stride].chunks_exact(stride) {
            assert_eq!(line.first(), line.last());
        }
        for fork in path.samples[6 * stride..].as_chunks::<6>().0 {
            let start = (fork[0] * path.steps as f32 / path.length_px).round() as usize;
            assert_eq!(fork[1], path.samples[start]);
            assert!((1.0..=64.).contains(&fork[2].abs()));
        }
        assert_ne!(path.samples, field_for(bolt.detail(0.)).samples);
    }

    #[test]
    fn periodic_seeds_endpoints_and_limits() {
        let b = Electric::border().seed(u32::MAX).amplitude(999.);
        let f = field_for(b);
        let steps = f.steps as usize;
        assert_eq!(steps, 512);
        let core = &f.samples[..=steps];
        let halo = &f.samples[steps + 1..2 * (steps + 1)];
        assert_eq!(core.first(), core.last());
        assert_eq!(halo.first(), halo.last());
        assert_eq!(f.samples, field_for(b).samples);
        assert_ne!(f.samples, field_for(b.seed(3)).samples);
        assert!(f.samples.iter().all(|x| x.is_finite() && x.abs() <= 24.));
        let mut s_deg = Scene::default();
        assert!(!s_deg.accent(
            Rect::new(0, 0, 200, 100),
            Rect::new(0, 0, 200, 100),
            8,
            Electric::arc([0; 2], [0; 2])
        ));
        let arc_f = field_for(Electric::arc([0, 0], [100, 12]));
        let a_steps = arc_f.steps as usize;
        assert_eq!(arc_f.samples[0], 0.);
        assert_eq!(arc_f.samples[a_steps], 0.);

        // Multi-strand & forks remain strictly bounded.
        let storm = field_for(Electric::storm());
        assert_eq!(storm.strands, 3);
        assert_eq!(storm.forks, 4);
        assert_eq!(
            storm.samples.len(),
            3 * 2 * (storm.steps as usize + 1) + 4 * 6
        );
        assert!(storm.samples.len() * 4 <= 12_500);

        let mut scene = Scene::default();
        let r = Rect::new(0, 0, 40, 80);
        assert!(!scene.accent(Rect::new(0, 0, 0, 1), r, 1, b));
        for i in 0..65 {
            assert_eq!(scene.accent(r, r, 20, b), i < 64);
        }
        assert!(!running(&b.animate(f32::NAN).0, 0));
        assert!(!running(
            &Material::plastic(Color::rgb(40, 80, 120)).animate(2.0).0,
            0
        ));
        assert!(running(
            &Glow::aura(Color::rgb(255, 0, 0)).animate(1.0).0,
            0
        ));
        assert!(!running(&Glow::aura(Color::rgb(255, 0, 0)).0, 0));
        assert!(Mesh::points(&[([0.0, 0.0], Color::rgb(0, 0, 0))]).is_err());
        assert!(Mesh::points(&[([0.0, 0.0], Color::rgb(0, 0, 0)); 7]).is_err());
        assert!(
            Mesh::points(&[
                ([0.1, 0.2], Color::rgb(20, 40, 200)),
                ([0.8, 0.3], Color::rgb(240, 90, 40)),
                ([0.5, 0.9], Color::rgb(30, 200, 140)),
            ])
            .is_ok()
        );
        assert_eq!(Glow::soft().radius(f32::INFINITY).0.radius, 1.);
        assert_eq!(Light::rim(f32::NAN, 1.).0.points[0], [-0.6, -0.8]);
    }

    #[test]
    fn sheen_and_border_spot_defaults_bounds_and_lifecycle() {
        let s = Light::sheen();
        assert_eq!(s.0.kind, Kind::Sheen);
        assert!(!running(&s.0, 0));
        assert!(!follows(&s.0));

        let swept = s.sweep(50).band_width(9.0).slant(9.0).position(9.0);
        assert_eq!(swept.0.duration, 100);
        assert!((swept.0.width - 0.6).abs() < 1e-6);
        assert!((swept.0.amplitude - 1.5).abs() < 1e-6);
        assert!((swept.0.points[0][0] - 1.0).abs() < 1e-6);
        assert!(running(&swept.0, 0));
        assert!(!running(&swept.0, 100));

        let mut sf = field_for(swept);
        sf.update(&swept.0, 100, None, 1.0);
        assert_eq!(sf.strength, 0.0);
        sf.update(&swept.0, u64::MAX, None, 1.0);
        assert_eq!(sf.strength, 0.0);

        let bs = Light::border_spot().thickness(99.0).inner_wash(9.0);
        assert_eq!(bs.0.kind, Kind::BorderSpot);
        assert!(!running(&bs.0, 0));
        assert!(follows_nearby(&bs.0).is_some());
        assert!(!follows(&bs.0));
        assert!((bs.0.width - 6.0).abs() < 1e-6);
        assert!((bs.0.inner - 1.0).abs() < 1e-6);

        let mut bsf = field_for(bs);
        bsf.update(&bs.0, 0, None, 1.0);
        assert_eq!(bsf.strength, 0.0);
        bsf.update(&bs.0, 0, Some([0.4, 0.6]), 1.0);
        assert!(bsf.strength > 0.0);
        bsf.update(&bs.0, u64::MAX, Some([0.4, 0.6]), 1.0);
        assert_eq!(bsf.strength, 0.0);

        let pinned = Light::border_spot_at(0.25, 0.75);
        assert!(follows_nearby(&pinned.0).is_none());
        let pf = field_for(pinned);
        assert!(pf.strength > 0.0);
    }
}
