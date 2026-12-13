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
    pub fn tint(mut self, tint: Color) -> Self {
        self.tint = tint;
        self
    }
    /// Percent, from grayscale to double saturation.
    pub fn saturation(mut self, percent: u8) -> Self {
        self.saturation = percent.min(200);
        self
    }
    /// Percent, around mid-gray. 100 preserves the input.
    pub fn contrast(mut self, percent: u8) -> Self {
        self.contrast = percent.min(200);
        self
    }
}

/// A thin optical surface. CPU uses frost and edge lighting without refraction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiquidGlass {
    pub(crate) frost: BackdropBlur,
    pub(crate) optics: Optics,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Optics {
    pub bevel: u8,
    pub displacement: u8,
    pub dispersion: u8,
}
impl Default for LiquidGlass {
    fn default() -> Self {
        Self {
            frost: BackdropBlur::new(0).tint(Color(240, 248, 255, 32)),
            optics: Optics {
                bevel: 16,
                displacement: 10,
                dispersion: 0,
            },
        }
    }
}
impl LiquidGlass {
    pub fn frost(mut self, radius: u8) -> Self {
        self.frost.radius = radius.min(32);
        self
    }
    pub fn tint(mut self, tint: Color) -> Self {
        self.frost.tint = tint;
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
    /// Separation of red and blue as a percentage of displacement, up to 20.
    pub fn dispersion(mut self, percent: u8) -> Self {
        self.optics.dispersion = percent.min(20);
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
        assert_eq!(
            LiquidGlass::default()
                .bevel(0)
                .refraction(255)
                .dispersion(255)
                .optics
                .displacement,
            24
        );
    }
}
