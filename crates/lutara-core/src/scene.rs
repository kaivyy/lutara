/// Integer pixel coordinates at scale 1, with exclusive right and bottom edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) right: i32,
    pub(crate) bottom: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            left: x,
            top: y,
            right: x.saturating_add(if width > 0 { width } else { 0 }),
            bottom: y.saturating_add(if height > 0 { height } else { 0 }),
        }
    }

    /// Left, top, exclusive right, and exclusive bottom in scene coordinates.
    pub const fn edges(self) -> [i32; 4] {
        [self.left, self.top, self.right, self.bottom]
    }

    pub fn intersect(self, other: Self) -> Option<Self> {
        let result = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (result.left < result.right && result.top < result.bottom).then_some(result)
    }

    pub fn contains(self, x: i32, y: i32) -> bool {
        self.left <= x && x < self.right && self.top <= y && y < self.bottom
    }

    pub(crate) fn inset(self, padding: i32) -> Self {
        Self {
            left: self.left.saturating_add(padding),
            top: self.top.saturating_add(padding),
            right: self.right.saturating_sub(padding),
            bottom: self.bottom.saturating_sub(padding),
        }
    }
}

/// Straight-alpha RGBA in the screenshot's 8-bit color space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

impl Color {
    pub fn opacity(self, amount: u8) -> Self {
        Self(
            self.0,
            self.1,
            self.2,
            ((u16::from(self.3) * u16::from(amount) + 127) / 255) as u8,
        )
    }

    /// Straight RGBA interpolation in screenshot space. 255 reaches the target.
    pub fn mix(self, to: Self, amount: u8) -> Self {
        let t = u16::from(amount);
        let mix = |a: u8, b: u8| ((u16::from(a) * (255 - t) + u16::from(b) * t + 127) / 255) as u8;
        Self(
            mix(self.0, to.0),
            mix(self.1, to.1),
            mix(self.2, to.2),
            mix(self.3, to.3),
        )
    }
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self(r, g, b, 255)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gradient {
    Horizontal(Color, Color),
    Vertical(Color, Color),
    /// From the center to the inscribed ellipse.
    Radial(Color, Color),
}

pub enum Effect {
    Accent(Box<crate::accent::Field>),
    Gradient(Gradient),
    Shadow(u8),
    Ramp(crate::MultiGradient),
    Backdrop(crate::BackdropBlur, Option<crate::fx::Optics>),
}

pub enum Paint {
    Effect {
        bounds: Rect,
        visible: Rect,
        radius: u8,
        color: Color,
        effect: Effect,
    },
    Image {
        bounds: Rect,
        visible: Rect,
        image: crate::RgbaImage,
    },
    Solid(Rect, Color),
    Rounded {
        bounds: Rect,
        visible: Rect,
        radius: u8,
        color: Color,
    },
    Mask {
        bounds: Rect,
        clip: Rect,
        color: Color,
        coverage: std::sync::Arc<[u8]>,
    },
}

/// Commands are composited in insertion order. Glass filters prior pixels before tinting.
#[derive(Default)]
pub struct Scene {
    pub(crate) accents: u8,
    pub(crate) motion: Vec<(usize, usize, Option<u8>)>,
    image_bytes: usize,
    pub(crate) paint: Vec<Paint>,
}

impl Scene {
    pub fn multi_gradient(
        &mut self,
        bounds: Rect,
        clip: Rect,
        radius: u8,
        fill: crate::MultiGradient,
    ) {
        self.effect(bounds, clip, radius, fill.stops()[0].1, Effect::Ramp(fill));
    }
    pub fn backdrop(&mut self, bounds: Rect, clip: Rect, radius: u8, blur: crate::BackdropBlur) {
        if blur.radius == 0 && blur.contrast == 100 && blur.saturation == 100 {
            if blur.tint.3 != 0 {
                self.rounded_rect(bounds, clip, radius, blur.tint);
            }
            return;
        }
        self.effect(
            bounds,
            clip,
            radius,
            blur.tint,
            Effect::Backdrop(blur, None),
        );
    }
    pub fn liquid_glass(
        &mut self,
        bounds: Rect,
        clip: Rect,
        radius: u8,
        glass: crate::LiquidGlass,
    ) {
        self.effect(
            bounds,
            clip,
            radius,
            glass.frost.tint,
            Effect::Backdrop(glass.frost, Some(glass.optics)),
        );
    }
    fn effect(&mut self, bounds: Rect, clip: Rect, radius: u8, color: Color, effect: Effect) {
        if let Some(visible) = bounds.intersect(clip) {
            self.paint.push(Paint::Effect {
                bounds,
                visible,
                radius,
                color,
                effect,
            });
        }
    }
    pub fn gradient(&mut self, bounds: Rect, clip: Rect, radius: u8, gradient: Gradient) {
        let color = match gradient {
            Gradient::Horizontal(c, _) | Gradient::Vertical(c, _) | Gradient::Radial(c, _) => c,
        };
        self.effect(bounds, clip, radius, color, Effect::Gradient(gradient));
    }

    /// Soft edge falloff around a rounded silhouette, in logical pixels.
    pub fn shadow(&mut self, bounds: Rect, clip: Rect, radius: u8, softness: u8, color: Color) {
        if softness == 0 || color.3 == 0 || bounds.intersect(bounds).is_none() {
            return;
        }
        let blur = i32::from(softness);
        let outer = Rect {
            left: bounds.left.saturating_sub(blur),
            top: bounds.top.saturating_sub(blur),
            right: bounds.right.saturating_add(blur),
            bottom: bounds.bottom.saturating_add(blur),
        };
        if let Some(visible) = outer.intersect(clip) {
            self.paint.push(Paint::Effect {
                bounds,
                visible,
                radius,
                color,
                effect: Effect::Shadow(softness),
            });
        }
    }
    pub fn rect(&mut self, bounds: Rect, clip: Rect, color: Color) {
        if let Some(visible) = bounds.intersect(clip) {
            self.paint.push(Paint::Solid(visible, color));
        }
    }

    /// Composite a rounded rectangle using pixel-center coverage, a one-device-
    /// pixel transition and an axis-aligned clip. Clipping leaves the corners
    /// anchored to the original rectangle.
    pub fn rounded_rect(&mut self, bounds: Rect, clip: Rect, radius: u8, color: Color) {
        if radius == 0 {
            self.rect(bounds, clip, color);
        } else if let Some(visible) = bounds.intersect(clip) {
            self.paint.push(Paint::Rounded {
                bounds,
                visible,
                radius,
                color,
            });
        }
    }

    pub(crate) fn mask(
        &mut self,
        bounds: Rect,
        clip: Rect,
        color: Color,
        coverage: std::sync::Arc<[u8]>,
    ) {
        if bounds.intersect(clip).is_some() {
            self.paint.push(Paint::Mask {
                bounds,
                clip,
                color,
                coverage,
            });
        }
    }
}

impl Scene {
    /// Draw at one logical unit per pixel, with source-over alpha. Visible
    /// placements together may reference up to 2 MiB per scene, including repeats.
    pub fn image(
        &mut self,
        x: i32,
        y: i32,
        clip: Rect,
        image: &crate::RgbaImage,
    ) -> std::io::Result<()> {
        let bounds = Rect::new(x, y, image.width as i32, image.height as i32);
        if let Some(visible) = bounds.intersect(clip) {
            let bytes = self.image_bytes + image.byte_len();
            if bytes > 2 * 1024 * 1024 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "scene exceeds 2 MiB image budget",
                ));
            }
            self.paint.push(Paint::Image {
                bounds,
                visible,
                image: image.clone(),
            });
            self.image_bytes = bytes;
        }
        Ok(())
    }

    pub fn image_bytes(&self) -> usize {
        self.image_bytes
    }
}
