#![forbid(unsafe_code)]

mod accent;
mod glass;
use std::io::{self, Write};

use lutara_core::internal::{
    Effect, Paint as Command, gradient_kind, gradient_sample, image_pixels, scene_paint,
};
use lutara_core::{Color, Gradient, Ramp, Rect, Scene};
use tiny_skia::{Paint, Pixmap, PremultipliedColorU8, Transform};

/// An owned premultiplied RGBA8 buffer. Reused on redraw and released on drop.
pub struct CpuSurface {
    pixels: Pixmap,
    scratch: Box<[[u8; 4]]>,
}

impl CpuSurface {
    pub fn new(width: u32, height: u32) -> io::Result<Self> {
        // Bound the initial headless surface to 16 MiB of pixel backing.
        if u64::from(width) * u64::from(height) > 4 * 1024 * 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "headless surface exceeds pixel budget",
            ));
        }
        let pixels = Pixmap::new(width, height).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "invalid headless dimensions")
        })?;
        Ok(Self {
            pixels,
            scratch: Box::default(),
        })
    }

    pub fn render(&mut self, scene: &Scene) {
        let width = self.pixels.width();
        let viewport = Rect::new(0, 0, width as i32, self.pixels.height() as i32);
        self.pixels.fill(tiny_skia::Color::TRANSPARENT);
        let mut had_backdrop = false;
        for cmd in scene_paint(scene) {
            match cmd {
                Command::Effect {
                    bounds,
                    visible,
                    radius,
                    color,
                    effect,
                } => {
                    let Some(area) = visible.intersect(viewport) else {
                        continue;
                    };
                    if let Effect::Backdrop(blur, liquid) = effect {
                        had_backdrop = true;
                        self.glass(*bounds, area, *radius, *blur, *liquid);
                        continue;
                    }
                    let [bl, bt, br, bb] = bounds.edges();
                    let [al, at, ar, ab] = area.edges();
                    let hx = (br as f32 - bl as f32) * 0.5;
                    let hy = (bb as f32 - bt as f32) * 0.5;
                    let radius = f32::from(*radius).min(hx).min(hy);
                    let pixels = self.pixels.pixels_mut();
                    for y in at..ab {
                        let v = y as f32 + 0.5 - bt as f32 - hy;
                        for x in al..ar {
                            let u = x as f32 + 0.5 - bl as f32 - hx;
                            let dx = u.abs() - hx + radius;
                            let dy = v.abs() - hy + radius;
                            let distance =
                                dx.max(0.).hypot(dy.max(0.)) + dx.max(dy).min(0.) - radius;
                            let (ink, coverage) = match effect {
                                Effect::Accent(field) => {
                                    accent::sample(field, u, v, hx, hy, radius, distance)
                                }
                                Effect::Backdrop(..) => unreachable!(),
                                Effect::Ramp(g) => {
                                    let t = match gradient_kind(g) {
                                        Ramp::Horizontal => 0.5 + 0.5 * u / hx,
                                        Ramp::Vertical => 0.5 + 0.5 * v / hy,
                                        Ramp::Radial => (u / hx).hypot(v / hy),
                                        Ramp::Conic => {
                                            (v.atan2(u) / std::f32::consts::TAU).rem_euclid(1.)
                                        }
                                    };
                                    (gradient_sample(g, t), (0.5 - distance).clamp(0., 1.))
                                }
                                Effect::Shadow(blur) => {
                                    let t = (0.5 - 0.5 * distance / f32::from(*blur)).clamp(0., 1.);
                                    (*color, t * t * (3. - 2. * t))
                                }
                                Effect::Gradient(g) => {
                                    let (t, end) = match *g {
                                        Gradient::Horizontal(_, c) => (0.5 + 0.5 * u / hx, c),
                                        Gradient::Vertical(_, c) => (0.5 + 0.5 * v / hy, c),
                                        Gradient::Radial(_, c) => ((u / hx).hypot(v / hy), c),
                                    };
                                    (
                                        color.mix(end, (255. * t.clamp(0., 1.)).round() as u8),
                                        (0.5 - distance).clamp(0., 1.),
                                    )
                                }
                            };
                            let dst = &mut pixels[y as usize * width as usize + x as usize];
                            *dst = over(*dst, ink, (255. * coverage).round() as u8);
                        }
                    }
                }
                Command::Solid(bounds, Color(r, g, b, a)) => {
                    if let Some(bounds) = bounds.intersect(viewport) {
                        let [l, t, r_edge, b_edge] = bounds.edges();
                        let shape = tiny_skia::Rect::from_ltrb(
                            l as f32,
                            t as f32,
                            r_edge as f32,
                            b_edge as f32,
                        )
                        .expect("positive rectangle");
                        let mut paint = Paint {
                            anti_alias: false,
                            ..Paint::default()
                        };
                        paint.set_color_rgba8(*r, *g, *b, *a);
                        self.pixels
                            .fill_rect(shape, &paint, Transform::identity(), None);
                    }
                }
                Command::Image {
                    bounds,
                    visible,
                    image,
                } => {
                    if let Some(area) = visible.intersect(viewport) {
                        let (img_width, _) = image.dimensions();
                        let img_data = image_pixels(image);
                        let [bl, bt, _, _] = bounds.edges();
                        let [al, at, ar, ab] = area.edges();
                        let pixels = self.pixels.pixels_mut();
                        for y in at..ab {
                            let row = (y - bt) as usize * img_width as usize;
                            let start = row + (al - bl) as usize;
                            let dst = y as usize * width as usize + al as usize;
                            let count = (ar - al) as usize;
                            for (pixel, rgba) in pixels[dst..dst + count]
                                .iter_mut()
                                .zip(img_data[start * 4..].chunks_exact(4))
                            {
                                *pixel =
                                    over(*pixel, Color(rgba[0], rgba[1], rgba[2], rgba[3]), 255);
                            }
                        }
                    }
                }
                Command::Rounded {
                    bounds,
                    visible,
                    radius,
                    color,
                } => {
                    if let Some(visible) = visible.intersect(viewport) {
                        let [bl, bt, br, bb] = bounds.edges();
                        let [vl, vt, vr, vb] = visible.edges();
                        let right = br as f32;
                        let bottom = bb as f32;
                        let half_x = (right - bl as f32) * 0.5;
                        let half_y = (bottom - bt as f32) * 0.5;
                        let radius = f32::from(*radius).min(half_x).min(half_y);
                        let center_x = right - half_x;
                        let center_y = bottom - half_y;
                        let pixels = self.pixels.pixels_mut();
                        for y in vt..vb {
                            let dy = ((y as f32 + 0.5 - center_y).abs() - half_y + radius).max(0.0);
                            let row = y as usize * width as usize;
                            for x in vl..vr {
                                let dx =
                                    ((x as f32 + 0.5 - center_x).abs() - half_x + radius).max(0.0);
                                let coverage = if dx > 0.0 && dy > 0.0 {
                                    (radius + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0)
                                } else {
                                    1.0
                                };
                                if coverage > 0.0 {
                                    let pixel = &mut pixels[row + x as usize];
                                    *pixel = over(*pixel, *color, (coverage * 255.0).round() as u8);
                                }
                            }
                        }
                    }
                }
                Command::Mask {
                    bounds,
                    clip,
                    color,
                    coverage,
                } => {
                    if let Some(visible) =
                        bounds.intersect(*clip).and_then(|r| r.intersect(viewport))
                    {
                        let [bl, bt, br, _] = bounds.edges();
                        let [vl, vt, vr, vb] = visible.edges();
                        let stride = (br - bl) as usize;
                        let pixels = self.pixels.pixels_mut();
                        for y in vt..vb {
                            let dst = y as usize * width as usize;
                            let src = (y - bt) as usize * stride;
                            for x in vl..vr {
                                let mask = coverage[src + (x - bl) as usize];
                                if mask != 0 {
                                    let pixel = &mut pixels[dst + x as usize];
                                    *pixel = over(*pixel, *color, mask);
                                }
                            }
                        }
                    }
                }
            }
        }
        if !had_backdrop && !self.scratch.is_empty() {
            self.trim_effects();
        }
    }

    pub fn rgba(&self) -> &[u8] {
        self.pixels.data()
    }

    /// Write P6 RGB over the opaque background supplied by the scene.
    pub fn write_ppm(&self, mut output: impl Write) -> io::Result<()> {
        if self
            .pixels
            .pixels()
            .iter()
            .any(|pixel| pixel.alpha() != 255)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "PPM requires an opaque scene",
            ));
        }
        writeln!(
            output,
            "P6\n{} {}\n255",
            self.pixels.width(),
            self.pixels.height()
        )?;
        let mut row = Vec::with_capacity(self.pixels.width() as usize * 3);
        for pixels in self.rgba().chunks_exact(self.pixels.width() as usize * 4) {
            row.clear();
            for pixel in pixels.chunks_exact(4) {
                row.extend_from_slice(&pixel[..3]);
            }
            output.write_all(&row)?;
        }
        Ok(())
    }
}

fn over(dst: PremultipliedColorU8, Color(r, g, b, a): Color, coverage: u8) -> PremultipliedColorU8 {
    let scale = |c: u8, a: u8| ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
    let alpha = scale(a, coverage);
    let remaining = 255 - alpha;
    PremultipliedColorU8::from_rgba(
        scale(r, alpha) + scale(dst.red(), remaining),
        scale(g, alpha) + scale(dst.green(), remaining),
        scale(b, alpha) + scale(dst.blue(), remaining),
        alpha + scale(dst.alpha(), remaining),
    )
    .expect("source-over preserves premultiplied alpha")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_fills_keep_origin_clipping_and_alpha() {
        let b = Rect::new(0, 0, 9, 9);
        let mut scene = Scene::default();
        scene.rect(b, b, Color::rgb(0, 0, 0));
        scene.gradient(
            b,
            Rect::new(4, 0, 5, 9),
            0,
            Gradient::Vertical(Color::rgb(0, 0, 0), Color::rgb(200, 100, 0)),
        );
        let mut surface = CpuSurface::new(9, 9).unwrap();
        surface.render(&scene);
        let at = |x: usize, y: usize| 4 * (9 * y + x);
        assert_eq!(surface.rgba()[at(2, 4)], 0);
        assert_eq!(surface.rgba()[at(5, 4)], 100);
        let mut scene = Scene::default();
        scene.shadow(
            Rect::new(3, 3, 3, 3),
            Rect::new(1, 1, 7, 7),
            1,
            3,
            Color(0, 0, 0, 100),
        );
        surface.render(&scene);
        assert_eq!(surface.rgba()[at(0, 4) + 3], 0);
        assert!(surface.rgba()[at(2, 4) + 3] > 0);
        assert!(surface.rgba()[at(2, 4) + 3] < surface.rgba()[at(4, 4) + 3]);
    }
    #[test]
    fn rgba_clips_keep_the_source_origin_and_blend_in_order() {
        let area = Rect::new(0, 0, 3, 1);
        let mut surface = CpuSurface::new(3, 1).unwrap();
        let mut scene = Scene::default();
        scene.rect(area, area, Color::rgb(20, 40, 60));
        let image = lutara_core::RgbaImage::new(
            4,
            1,
            &[
                0, 0, 0, 255, 200, 0, 0, 255, 200, 100, 20, 128, 0, 0, 255, 0,
            ],
        )
        .unwrap();
        scene.image(-1, 0, Rect::new(1, 0, 2, 1), &image).unwrap();
        surface.render(&scene);
        assert_eq!(
            surface.rgba(),
            &[20, 40, 60, 255, 110, 70, 40, 255, 20, 40, 60, 255]
        );
        scene.rect(Rect::new(1, 0, 1, 1), area, Color::rgb(1, 2, 3));
        surface.render(&scene);
        assert_eq!(&surface.rgba()[4..8], &[1, 2, 3, 255]);
    }

    #[test]
    fn rounded_coverage_keeps_clip_anchor_and_painter_order() {
        let area = Rect::new(0, 0, 12, 12);
        let bounds = Rect::new(1, 1, 10, 10);
        let clipped = Rect::new(2, 2, 7, 8);
        let base = Color::rgb(20, 40, 60);
        let red = Color(200, 80, 40, 160);
        let green = Color(60, 210, 210, 112);
        let render = |clip, overlay| {
            let mut scene = Scene::default();
            scene.rect(area, area, base);
            scene.rounded_rect(bounds, clip, 5, red);
            if overlay {
                scene.rounded_rect(Rect::new(3, 3, 8, 8), clip, 4, green);
            }
            let mut surface = CpuSurface::new(12, 12).unwrap();
            surface.render(&scene);
            surface
        };
        let full = render(area, false);
        let cut = render(clipped, false);
        let overlay = render(clipped, true);
        let pixel = |s: &CpuSurface, x: usize, y: usize| -> [u8; 4] {
            let offset = (y * 12 + x) * 4;
            s.rgba()[offset..offset + 4].try_into().unwrap()
        };
        assert_eq!(pixel(&full, 1, 1), [20, 40, 60, 255]);
        assert_eq!(pixel(&cut, 9, 6), [20, 40, 60, 255]);
        assert_eq!(pixel(&cut, 2, 2), pixel(&full, 2, 2));
        assert!((20..132).contains(&pixel(&cut, 2, 2)[0]));
        assert_eq!(pixel(&cut, 6, 6), [132, 65, 47, 255]);
        assert_eq!(pixel(&overlay, 6, 6), [100, 128, 118, 255]);
    }

    #[test]
    fn mask_multiplies_color_alpha_and_respects_clip() {
        let mut surface = CpuSurface::new(3, 1).unwrap();
        let mut scene = Scene::default();
        lutara_core::internal::scene_mask(
            &mut scene,
            Rect::new(0, 0, 3, 1),
            Rect::new(1, 0, 2, 1),
            Color(200, 100, 20, 128),
            [255, 0, 128].into(),
        );
        surface.render(&scene);
        assert_eq!(surface.rgba(), &[0, 0, 0, 0, 0, 0, 0, 0, 50, 25, 5, 64]);
        assert!(surface.write_ppm(Vec::new()).is_err());
    }
}
