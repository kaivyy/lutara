//! Typed surface parameters in logical pixels and encoded (display) RGBA.
use crate::Color;

/// Sample preceding in-window paint. Zero radius leaves the backdrop sharp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackdropBlur {
    pub(crate) radius: u8,
    pub(crate) tint: Color,
    pub(crate) saturation: u8,
    pub(crate) contrast: u8,
}

impl BackdropBlur {
    /// Filter scale in logical pixels, capped at 32.
    pub const fn new(radius: u8) -> Self {
        Self {
            radius: if radius > 32 { 32 } else { radius },
            tint: Color(0, 0, 0, 0),
            saturation: 100,
            contrast: 100,
        }
    }
    pub const fn tint(mut self, tint: Color) -> Self {
        self.tint = tint;
        self
    }
    /// Percent, from grayscale to double saturation.
    pub const fn saturation(mut self, percent: u8) -> Self {
        self.saturation = if percent > 200 { 200 } else { percent };
        self
    }
    /// Percent, around mid-gray. 100 preserves the input.
    pub const fn contrast(mut self, percent: u8) -> Self {
        self.contrast = if percent > 200 { 200 } else { percent };
        self
    }
}

/// Motion and morph physics for sliding [`LiquidGlass`] capsules/tabs when
/// `Ui::set_transitions(true)` is active. Defaults to [`Self::bubble`] (Apple iOS 26 /
/// Rune-inspired proportional swell). Use [`Self::contained`] to keep capsules strictly
/// flush inside the tab bar height, or customize each parameter independently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiquidMotion {
    /// Horizontal bubble swell while traveling, in percent (`0..=30`, default `12`).
    pub swell_x: u8,
    /// Vertical bubble swell while traveling, in percent (`0..=50`, default `30`).
    /// Set `0` to stay strictly inside the bar height.
    pub swell_y: u8,
    /// Max trailing smooth-minimum (`smin`) liquid droplet lag in logical pixels (`0..=32`, `0` disables).
    pub droplet_tail: u8,
    /// Landing elastic jelly wobble strength in percent (`0..=150`, `0` disables).
    pub jelly: u8,
}

impl Default for LiquidMotion {
    fn default() -> Self {
        Self::bubble()
    }
}

impl LiquidMotion {
    /// Proportional iOS-style floating bubble (`+12% W`, `+30% H`, subtle `12px` liquid pinch, `85%` landing jelly).
    pub const fn bubble() -> Self {
        Self {
            swell_x: 12,
            swell_y: 30,
            droplet_tail: 12,
            jelly: 85,
        }
    }

    /// Stays strictly flush inside the tab bar height (`0%` vertical overflow, `0px` droplet tail).
    pub const fn contained() -> Self {
        Self {
            swell_x: 4,
            swell_y: 0,
            droplet_tail: 0,
            jelly: 40,
        }
    }

    /// Expressive fluid droplet stretch with stronger swell and trailing `smin` water drop.
    pub const fn fluid() -> Self {
        Self {
            swell_x: 16,
            swell_y: 34,
            droplet_tail: 24,
            jelly: 115,
        }
    }

    /// Smooth spring glide with no swell, no droplet tail, and no landing wobble.
    pub const fn none() -> Self {
        Self {
            swell_x: 0,
            swell_y: 0,
            droplet_tail: 0,
            jelly: 0,
        }
    }

    /// Override horizontal (`0..=30%`) and vertical (`0..=50%`) travel swell percentages.
    pub const fn swell(mut self, width_percent: u8, height_percent: u8) -> Self {
        self.swell_x = if width_percent > 30 {
            30
        } else {
            width_percent
        };
        self.swell_y = if height_percent > 50 {
            50
        } else {
            height_percent
        };
        self
    }

    /// Override maximum trailing `smin` droplet tail reach in logical pixels (`0..=32`, `0` disables).
    pub const fn droplet_tail(mut self, max_pixels: u8) -> Self {
        self.droplet_tail = if max_pixels > 32 { 32 } else { max_pixels };
        self
    }

    /// Override out-of-phase landing jelly wobble strength in percent (`0..=150`, `0` disables).
    pub const fn jelly(mut self, percent: u8) -> Self {
        self.jelly = if percent > 150 { 150 } else { percent };
        self
    }
}

/// A thin optical surface with smooth superellipse bevel refraction, optional
/// subtle magnification, symmetric RGB dispersion, and directional Fresnel rim lighting.
/// CPU renders the frosted backdrop and rim lighting without optical refraction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiquidGlass {
    pub(crate) frost: BackdropBlur,
    pub(crate) optics: Optics,
    pub(crate) motion: LiquidMotion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Optics {
    pub bevel: u8,
    pub displacement: u8,
    pub dispersion: u8,
    pub magnification: u8,
    pub ior: u8,
    pub rim_light: u8,
    /// Independent specular shoulder glint intensity in percent (`0..=200`, default `100`).
    pub specular: u8,
    /// Independent grazing edge absorption/darkening in percent (`0..=200`, default `100`).
    pub edge_absorption: u8,
    /// Rim highlight thickness in hundredths of a logical pixel (`0..=250`, default `115` = `1.15px`).
    pub rim_width: u8,
    /// Optional trailing liquid-droplet horizontal offset in logical pixels (`-64..=64`, default `0`).
    pub tail_x: i8,
    /// Optional trailing liquid-droplet vertical offset in logical pixels (`-64..=64`, default `0`).
    pub tail_y: i8,
    /// Smooth-minimum (`smin`) liquid-neck blend radius in logical pixels (`0..=48`, `0` disables).
    pub tail_blend: u8,
}

/// Ribbed cylindrical optical glass sharing the bounded backdrop compositor.
/// CPU renders a frosted ribbed highlight fallback without backdrop refraction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlutedGlass {
    pub(crate) frost: BackdropBlur,
    pub(crate) optics: FlutedOptics,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlutedOptics {
    pub rib: u8,
    pub depth: u8,
    pub angle_deg: i16,
    pub refraction: u8,
    pub dispersion: u8,
    pub highlight: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackdropOptics {
    Liquid(Optics),
    Fluted(FlutedOptics),
}

impl Default for LiquidGlass {
    fn default() -> Self {
        Self {
            frost: BackdropBlur::new(0).tint(Color(240, 248, 255, 32)),
            optics: Optics {
                bevel: 7,
                displacement: 6,
                dispersion: 0,
                magnification: 100,
                ior: 148,
                rim_light: 72,
                specular: 100,
                edge_absorption: 100,
                rim_width: 115,
                tail_x: 0,
                tail_y: 0,
                tail_blend: 0,
            },
            motion: LiquidMotion::bubble(),
        }
    }
}

impl LiquidGlass {
    /// Crisp clear glass with smooth bevel refraction, subtle magnification, and delicate chromatic fringe.
    pub const fn clear() -> Self {
        Self {
            frost: BackdropBlur::new(0)
                .tint(Color(242, 248, 255, 12))
                .saturation(106),
            optics: Optics {
                bevel: 6,
                displacement: 7,
                dispersion: 2,
                magnification: 101,
                ior: 150,
                rim_light: 68,
                specular: 100,
                edge_absorption: 100,
                rim_width: 115,
                tail_x: 0,
                tail_y: 0,
                tail_blend: 0,
            },
            motion: LiquidMotion::bubble(),
        }
    }

    /// Refined architectural frosted glass tuned for readable foreground controls.
    pub const fn frosted() -> Self {
        Self {
            frost: BackdropBlur::new(10)
                .tint(Color(244, 248, 255, 52))
                .saturation(118)
                .contrast(96),
            optics: Optics {
                bevel: 7,
                displacement: 8,
                dispersion: 5,
                magnification: 102,
                ior: 146,
                rim_light: 60,
                specular: 100,
                edge_absorption: 100,
                rim_width: 115,
                tail_x: 0,
                tail_y: 0,
                tail_blend: 0,
            },
            motion: LiquidMotion::bubble(),
        }
    }

    /// Deep curved optical lens preset for focused highlight cards.
    pub const fn lens() -> Self {
        Self {
            frost: BackdropBlur::new(0)
                .tint(Color(246, 250, 255, 18))
                .saturation(108),
            optics: Optics {
                bevel: 26,
                displacement: 18,
                dispersion: 14,
                magnification: 108,
                ior: 154,
                rim_light: 80,
                specular: 105,
                edge_absorption: 100,
                rim_width: 100,
                tail_x: 0,
                tail_y: 0,
                tail_blend: 0,
            },
            motion: LiquidMotion::bubble(),
        }
    }

    /// Floating liquid-glass pill preset tuned for navigation bars, floating controls, and hero chips
    /// with a whisper-thin directional crystal rim, 7-tap spectral prism dispersion, and vibrant tint.
    pub const fn pill() -> Self {
        Self {
            frost: BackdropBlur::new(2)
                .tint(Color(250, 252, 255, 24))
                .saturation(136)
                .contrast(104),
            optics: Optics {
                bevel: 16,
                displacement: 18,
                dispersion: 9,
                magnification: 106,
                ior: 154,
                rim_light: 72,
                specular: 105,
                edge_absorption: 112,
                rim_width: 95,
                tail_x: 0,
                tail_y: 0,
                tail_blend: 0,
            },
            motion: LiquidMotion::bubble(),
        }
    }

    /// Sculpted liquid-glass capsule preset tuned for active tab lenses and floating glass buttons
    /// with convex bezel bending, lens magnification, crisp directional hairline rim, and prism edges.
    pub const fn capsule() -> Self {
        Self {
            frost: BackdropBlur::new(1)
                .tint(Color(255, 255, 255, 22))
                .saturation(138)
                .contrast(105),
            optics: Optics {
                bevel: 16,
                displacement: 22,
                dispersion: 12,
                magnification: 112,
                ior: 156,
                rim_light: 82,
                specular: 115,
                edge_absorption: 118,
                rim_width: 100,
                tail_x: 0,
                tail_y: 0,
                tail_blend: 0,
            },
            motion: LiquidMotion::bubble(),
        }
    }

    /// Readable light-mode architectural liquid glass card (bright white frost with vibrant backdrop
    /// saturation, convex bezel edge bend, and whisper-thin daylight edge definition).
    pub const fn card_light() -> Self {
        Self {
            frost: BackdropBlur::new(5)
                .tint(Color(255, 255, 255, 168))
                .saturation(145)
                .contrast(102),
            optics: Optics {
                bevel: 18,
                displacement: 18,
                dispersion: 6,
                magnification: 102,
                ior: 150,
                rim_light: 42,
                specular: 75,
                edge_absorption: 95,
                rim_width: 90,
                tail_x: 0,
                tail_y: 0,
                tail_blend: 0,
            },
            motion: LiquidMotion::bubble(),
        }
    }

    /// Readable dark-mode architectural liquid glass card (smoked charcoal frost with vibrant backdrop
    /// saturation, convex bezel edge bend, and crisp 0.95px directional rim highlight).
    pub const fn card_dark() -> Self {
        Self {
            frost: BackdropBlur::new(6)
                .tint(Color(26, 28, 34, 140))
                .saturation(148)
                .contrast(102),
            optics: Optics {
                bevel: 18,
                displacement: 18,
                dispersion: 7,
                magnification: 102,
                ior: 150,
                rim_light: 62,
                specular: 95,
                edge_absorption: 110,
                rim_width: 95,
                tail_x: 0,
                tail_y: 0,
                tail_blend: 0,
            },
            motion: LiquidMotion::bubble(),
        }
    }

    /// Thick heavy optical glass slab with prominent bevel, stronger dispersion, and deeper rim absorption.
    pub const fn thick() -> Self {
        Self {
            frost: BackdropBlur::new(2)
                .tint(Color(235, 246, 255, 26))
                .saturation(114)
                .contrast(104),
            optics: Optics {
                bevel: 22,
                displacement: 20,
                dispersion: 16,
                magnification: 107,
                ior: 162,
                rim_light: 88,
                specular: 120,
                edge_absorption: 145,
                rim_width: 130,
                tail_x: 0,
                tail_y: 0,
                tail_blend: 0,
            },
            motion: LiquidMotion::bubble(),
        }
    }

    pub fn frost(mut self, radius: u8) -> Self {
        self.frost.radius = radius.min(32);
        self
    }
    pub fn tint(mut self, tint: Color) -> Self {
        self.frost.tint = tint;
        self
    }
    pub fn saturation(mut self, percent: u8) -> Self {
        self.frost.saturation = percent.min(200);
        self
    }
    pub fn contrast(mut self, percent: u8) -> Self {
        self.frost.contrast = percent.min(200);
        self
    }
    /// Width of the curved edge, clamped to 1..=48 logical pixels.
    pub fn bevel(mut self, width: u8) -> Self {
        self.optics.bevel = width.clamp(1, 48);
        self
    }
    /// Maximum ray displacement in logical pixels (0..=24).
    pub fn refraction(mut self, pixels: u8) -> Self {
        self.optics.displacement = pixels.min(24);
        self
    }
    /// Symmetric red/blue separation as a percentage of displacement, up to 20.
    pub fn dispersion(mut self, percent: u8) -> Self {
        self.optics.dispersion = percent.min(20);
        self
    }
    /// Subtle optical magnification in percent (`100..=125`). 100 disables magnification.
    pub fn magnification(mut self, percent: u8) -> Self {
        self.optics.magnification = percent.clamp(100, 125);
        self
    }
    /// Effective index of refraction in hundredths (`110..=200`, e.g. `150` = 1.50).
    pub fn ior(mut self, hundredths: u8) -> Self {
        self.optics.ior = hundredths.clamp(110, 200);
        self
    }
    /// Intensity of directional Fresnel and rim specular highlights in percent (`0..=150`).
    pub fn rim_light(mut self, percent: u8) -> Self {
        self.optics.rim_light = percent.min(150);
        self
    }
    /// Independent specular shoulder glint intensity in percent (`0..=200`, default `100`).
    pub fn specular(mut self, percent: u8) -> Self {
        self.optics.specular = percent.min(200);
        self
    }
    /// Independent edge absorption/darkening strength in percent (`0..=200`, default `100`).
    pub fn edge_absorption(mut self, percent: u8) -> Self {
        self.optics.edge_absorption = percent.min(200);
        self
    }
    /// Rim edge highlight thickness in hundredths of a logical pixel (`0..=250`, default `115` = `1.15px`).
    pub fn rim_width(mut self, hundredths_px: u8) -> Self {
        self.optics.rim_width = hundredths_px.min(250);
        self
    }
    /// Optional trailing liquid droplet smoothly blended (`smin`) into the glass silhouette
    /// when sliding or morphing. `(dx, dy)` are logical-pixel offsets from the glass center
    /// (`-64..=64`), and `blend` is the smooth-minimum neck radius (`0..=48`, `0` disables).
    pub fn droplet_tail(mut self, dx: i8, dy: i8, blend: u8) -> Self {
        self.optics.tail_x = dx.clamp(-64, 64);
        self.optics.tail_y = dy.clamp(-64, 64);
        self.optics.tail_blend = blend.min(48);
        self
    }
    /// Configure sliding bubble swell, droplet tail, and landing jelly physics when used on tabs.
    pub const fn motion(mut self, motion: LiquidMotion) -> Self {
        self.motion = motion;
        self
    }
    /// Read the active sliding [`LiquidMotion`] configuration.
    pub const fn motion_config(&self) -> LiquidMotion {
        self.motion
    }
}

impl Default for FlutedGlass {
    fn default() -> Self {
        Self::reeded()
    }
}

impl FlutedGlass {
    /// Classic vertical architectural reeded glass.
    pub const fn reeded() -> Self {
        Self {
            frost: BackdropBlur::new(3)
                .tint(Color(236, 244, 255, 26))
                .saturation(108),
            optics: FlutedOptics {
                depth: 100,
                rib: 14,
                angle_deg: 0,
                refraction: 68,
                dispersion: 8,
                highlight: 65,
            },
        }
    }

    /// Fine high-frequency ribbed glass.
    pub const fn fine() -> Self {
        Self {
            frost: BackdropBlur::new(2)
                .tint(Color(240, 246, 255, 22))
                .saturation(105),
            optics: FlutedOptics {
                depth: 100,
                rib: 8,
                angle_deg: 0,
                refraction: 58,
                dispersion: 6,
                highlight: 55,
            },
        }
    }

    /// Soft privacy-diffusing frosted fluted glass.
    pub const fn frosted() -> Self {
        Self {
            frost: BackdropBlur::new(9)
                .tint(Color(244, 248, 255, 54))
                .saturation(114),
            optics: FlutedOptics {
                depth: 100,
                rib: 16,
                angle_deg: 0,
                refraction: 55,
                dispersion: 5,
                highlight: 50,
            },
        }
    }

    /// Broad architectural fluted ribs.
    pub const fn wide() -> Self {
        Self {
            frost: BackdropBlur::new(3)
                .tint(Color(238, 244, 255, 24))
                .saturation(108),
            optics: FlutedOptics {
                depth: 100,
                rib: 26,
                angle_deg: 0,
                refraction: 75,
                dispersion: 10,
                highlight: 72,
            },
        }
    }

    /// Relief in percent. Zero leaves tint and frost without directional ribs.
    pub fn depth(mut self, percent: u8) -> Self {
        self.optics.depth = percent.min(100);
        self
    }

    /// Rib spacing in logical pixels (`4..=48`).
    pub fn rib(mut self, width: u8) -> Self {
        self.optics.rib = width.clamp(4, 48);
        self
    }
    /// Rib orientation in degrees (`-90..=90`; `0` is vertical ribs).
    pub fn angle(mut self, degrees: i16) -> Self {
        self.optics.angle_deg = degrees.clamp(-90, 90);
        self
    }
    /// Rib optical refraction strength in percent (`0..=100`).
    pub fn refraction(mut self, percent: u8) -> Self {
        self.optics.refraction = percent.min(100);
        self
    }
    /// Backdrop frost radius in logical pixels (`0..=32`).
    pub fn frost(mut self, radius: u8) -> Self {
        self.frost.radius = radius.min(32);
        self
    }
    /// Symmetric chromatic spread in percent (`0..=20`).
    pub fn dispersion(mut self, percent: u8) -> Self {
        self.optics.dispersion = percent.min(20);
        self
    }
    /// Grazing rib highlight and groove contrast in percent (`0..=100`).
    pub fn highlight(mut self, percent: u8) -> Self {
        self.optics.highlight = percent.min(100);
        self
    }
    pub fn tint(mut self, tint: Color) -> Self {
        self.frost.tint = tint;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ramp {
    Horizontal,
    Vertical,
    Radial,
    /// Clockwise from the positive X axis. The center uses the first stop.
    Conic,
}

/// Two to eight stops, in nondecreasing percent order. Equal positions
/// form a hard edge. The last stop at that position wins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultiGradient(std::sync::Arc<Stops>);

// One bounded allocation only for ramps. Keep the scene command pointer-sized
// so ordinary solid and glyph commands do not pay for every possible stop.
#[derive(Debug, PartialEq, Eq)]
struct Stops {
    kind: Ramp,
    count: u8,
    colors: [(u8, Color); 8],
}
impl MultiGradient {
    pub fn new(kind: Ramp, stops: &[(u8, Color)]) -> Result<Self, &'static str> {
        if !(2..=8).contains(&stops.len())
            || stops.last().unwrap().0 > 100
            || stops.windows(2).any(|w| w[0].0 > w[1].0)
        {
            return Err("expected 2 to 8 ordered stops from 0 to 100 percent");
        }
        let mut colors = [stops[0]; 8];
        colors[..stops.len()].copy_from_slice(stops);
        Ok(Self(std::sync::Arc::new(Stops {
            kind,
            count: stops.len() as u8,
            colors,
        })))
    }
    pub(crate) fn stops(&self) -> &[(u8, Color)] {
        &self.0.colors[..self.0.count as usize]
    }
    pub(crate) fn kind(&self) -> Ramp {
        self.0.kind
    }
    pub(crate) fn sample(&self, t: f32) -> Color {
        let p = t * 100.;
        let mut prev = self.stops()[0];
        for &next in self.stops() {
            if p < f32::from(next.0) {
                if next.0 == prev.0 {
                    return prev.1;
                }
                return prev.1.mix(
                    next.1,
                    ((p - f32::from(prev.0)) * 255. / f32::from(next.0 - prev.0)).round() as u8,
                );
            }
            prev = next;
        }
        prev.1
    }
}

pub(crate) mod crop;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ramp_limits_and_hard_edges() {
        let a = Color::rgb(0, 0, 0);
        let b = Color::rgb(255, 255, 255);
        for bad in [
            &[(0, a)][..],
            &[(0, a); 9],
            &[(30, b), (10, a)],
            &[(0, b), (101, a)],
        ] {
            assert!(MultiGradient::new(Ramp::Horizontal, bad).is_err());
        }
        let g = MultiGradient::new(Ramp::Conic, &[(10, a), (50, a), (50, b), (90, b)]).unwrap();
        assert_eq!(g.sample(0.), a);
        assert_eq!(g.sample(0.499), a);
        assert_eq!(g.sample(0.5), b);
        assert_eq!(g.sample(1.), b);
        assert_eq!(
            BackdropBlur::new(255).saturation(255).contrast(255).radius,
            32
        );
        let lg = LiquidGlass::default()
            .bevel(0)
            .refraction(255)
            .dispersion(255)
            .magnification(255)
            .ior(255)
            .rim_light(255);
        assert_eq!(lg.optics.bevel, 1);
        assert_eq!(lg.optics.displacement, 24);
        assert_eq!(lg.optics.dispersion, 20);
        assert_eq!(lg.optics.magnification, 125);
        assert_eq!(lg.optics.ior, 200);
        assert_eq!(lg.optics.rim_light, 150);
        let fg = FlutedGlass::reeded()
            .rib(1)
            .angle(180)
            .refraction(255)
            .dispersion(255)
            .highlight(255);
        assert_eq!(fg.optics.rib, 4);
        assert_eq!(fg.optics.angle_deg, 90);
        assert_eq!(fg.optics.refraction, 100);
        assert_eq!(fg.optics.dispersion, 20);
        assert_eq!(fg.optics.highlight, 100);
    }
}
