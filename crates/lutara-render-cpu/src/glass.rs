//! Box reduction on the display grid followed by quadratic tent reconstruction.
use super::{CpuSurface, PremultipliedColorU8, over};
use lutara_core::internal::{BackdropOptics, Crop, backdrop_parts};
use lutara_core::{BackdropBlur, Color, Rect};

type Pixel = [u8; 4];

impl CpuSurface {
    /// Logical byte count of the reusable reduced backdrop, excluding the surface.
    pub fn blur_scratch_bytes(&self) -> usize {
        self.scratch.len() * 4
    }
    pub fn trim_effects(&mut self) {
        self.scratch = Box::default();
    }

    pub(super) fn glass(
        &mut self,
        b: Rect,
        area: Rect,
        radius: u8,
        blur: BackdropBlur,
        optics: Option<BackdropOptics>,
        scale: f32,
    ) {
        let w = self.pixels.width();
        let h = self.pixels.height();
        let (blur_radius, blur_tint, blur_sat, blur_contrast) = backdrop_parts(blur);
        let raw_step = match optics {
            Some(BackdropOptics::Liquid(_)) => blur_radius.max(5),
            Some(BackdropOptics::Fluted(_)) => blur_radius.max(2),
            None => blur_radius,
        };
        let step = ((f32::from(raw_step) * scale).round() as u32).min(32);
        let crop = Crop::new(area, [w, h], step, 0).expect("CPU surface fits reduced grid");
        if step != 0 {
            let count = (crop.grid[0] * crop.grid[1]) as usize;
            if self.scratch.len() < count || self.scratch.len() > count.saturating_mul(4) {
                self.trim_effects();
                self.scratch = vec![[0; 4]; count].into_boxed_slice();
            }
            reduce(self.pixels.data(), w, crop, &mut self.scratch);
        }
        let [bl, bt, br, bb] = b.edges();
        let [al, at, ar, ab] = area.edges();
        let hx = (br as f32 - bl as f32) * 0.5;
        let hy = (bb as f32 - bt as f32) * 0.5;
        let r = f32::from(radius).min(hx).min(hy);
        let rib_axis = if let Some(BackdropOptics::Fluted(f)) = optics {
            f32::from(f.angle_deg).to_radians().sin_cos()
        } else {
            (0., 1.)
        };
        let pixels = self.pixels.pixels_mut();
        for y in at..ab {
            let v = y as f32 + 0.5 - bt as f32 - hy;
            for x in al..ar {
                let u = x as f32 + 0.5 - bl as f32 - hx;
                let dx = u.abs() - hx + r;
                let dy = v.abs() - hy + r;
                let corner = dx.max(0.).hypot(dy.max(0.));
                let distance = corner + dx.max(dy).min(0.) - r;
                let cover = (0.5 - distance).clamp(0., 1.);
                if cover == 0. {
                    continue;
                }
                let dst = &mut pixels[(y as u32 * w + x as u32) as usize];
                let old = [dst.red(), dst.green(), dst.blue(), dst.alpha()];
                let mut rgba = if step == 0 {
                    old.map(f32::from)
                } else {
                    reconstruct(&self.scratch, crop, x as u32, y as u32)
                };
                let a = rgba[3];
                let luma = rgba[0] * 0.2126 + rgba[1] * 0.7152 + rgba[2] * 0.0722;
                for c in &mut rgba[..3] {
                    *c = ((luma + (*c - luma) * (blur_sat as f32 * 0.01) - a * 0.5)
                        * (blur_contrast as f32 * 0.01)
                        + a * 0.5)
                        .clamp(0., a);
                }
                let [r, g, b, a] = rgba.map(|c| c.round() as u8);
                let mut ink = over(
                    PremultipliedColorU8::from_rgba(r, g, b, a).unwrap(),
                    blur_tint,
                    255,
                );
                match optics {
                    Some(BackdropOptics::Liquid(glass)) => {
                        let normal = if corner > 0. {
                            (
                                dx.max(0.) * u.signum() / corner,
                                dy.max(0.) * v.signum() / corner,
                            )
                        } else if dx > dy {
                            (u.signum(), 0.)
                        } else {
                            (0., v.signum())
                        };
                        let bevel_px = (f32::from(glass.bevel) * scale).max(1.0);
                        let edge = (1.0 + distance / bevel_px).clamp(0.0, 1.0);
                        let dir1 = (-0.55 * normal.0 - 0.83 * normal.1).max(0.0);
                        let dir2 = (0.55 * normal.0 + 0.83 * normal.1).max(0.0);
                        let spec_mul = f32::from(glass.specular) * 0.01;
                        let abs_mul = f32::from(glass.edge_absorption) * 0.01;
                        let rim_w = f32::from(glass.rim_width) * 0.01;
                        let spec = (dir1.powi(4) * 0.34 + dir2.powi(3) * 0.12) * spec_mul;
                        let hairline = if rim_w > 0.001 {
                            (1.0 - ((-distance) / (rim_w * scale)).clamp(0.0, 1.0))
                                * (0.16 + 0.28 * dir1)
                        } else {
                            0.0
                        };
                        if (abs_mul - 1.0).abs() > 0.01 {
                            let edge_dark =
                                (edge * edge * 0.07 * (abs_mul - 1.0).max(0.0)).min(0.45);
                            if edge_dark > 0.004 {
                                ink = over(
                                    ink,
                                    Color(0, 0, 0, (255. * edge_dark).round() as u8),
                                    255,
                                );
                            }
                        }
                        let intensity = ((edge.powi(3) * (0.16 + spec) + hairline * 0.5)
                            * (f32::from(glass.rim_light) * 0.01))
                            .clamp(0.0, 0.82);
                        ink = over(
                            ink,
                            Color(255, 255, 255, (255. * intensity).round() as u8),
                            255,
                        );
                    }
                    Some(BackdropOptics::Fluted(fluted)) => {
                        let (sa, ca) = rib_axis;
                        let coord = u * ca - v * sa;
                        let rib_px = (f32::from(fluted.rib) * scale).max(2.0);
                        let phase = (coord / rib_px).rem_euclid(1.) * std::f32::consts::TAU
                            - std::f32::consts::PI;
                        let (slope, crest) = phase.sin_cos();
                        let k = ((rib_px - 2.) * 0.25).clamp(0., 1.);
                        let hl = f32::from(fluted.highlight)
                            * f32::from(fluted.depth)
                            * 0.0001
                            * k
                            * k
                            * (3. - 2. * k);
                        let groove = hl * (0.065 * (1. - crest) + 0.11 * slope.max(0.));
                        let sheen = hl * 0.33 * (-slope).max(0.).powi(4);
                        if groove > 0.004 {
                            ink = over(ink, Color(0, 0, 0, (255. * groove).round() as u8), 255);
                        }
                        if sheen > 0.004 {
                            ink =
                                over(ink, Color(255, 255, 255, (255. * sheen).round() as u8), 255);
                        }
                    }
                    None => {}
                }
                // Interpolate premultiplied results once. Source-over here would double alpha.
                let next = [ink.red(), ink.green(), ink.blue(), ink.alpha()];
                let [r, g, b, a] = std::array::from_fn(|i| {
                    (old[i] as f32 * (1. - cover) + next[i] as f32 * cover).round() as u8
                });
                *dst = PremultipliedColorU8::from_rgba(r, g, b, a).unwrap();
            }
        }
    }
}

pub(super) fn reduce(data: &[u8], width: u32, c: Crop, out: &mut [Pixel]) {
    let [w, h] = c.size;
    for (j, y) in (0..h).step_by(c.step as usize).enumerate() {
        for (i, x) in (0..w).step_by(c.step as usize).enumerate() {
            let mut sum = [0u32; 4];
            let cols = c.step.min(w - x);
            let rows = c.step.min(h - y);
            let n = rows * cols;
            for row in y..y + rows {
                let at = 4 * ((c.origin[1] + row) * width + c.origin[0] + x) as usize;
                for pixel in data[at..at + cols as usize * 4].chunks_exact(4) {
                    for k in 0..4 {
                        sum[k] += u32::from(pixel[k]);
                    }
                }
            }
            out[j * c.grid[0] as usize + i] = sum.map(|s| ((s + n / 2) / n) as u8);
        }
    }
}

pub(super) fn reconstruct(data: &[Pixel], c: Crop, x: u32, y: u32) -> [f32; 4] {
    let axis = |p: u32, limit: u32| {
        let i = p / c.step;
        let t = ((p % c.step) as f32 + 0.5) / c.step as f32;
        let a = 0.5 * (1. - t) * (1. - t);
        let b = 0.5 * t * t;
        [
            (i.saturating_sub(1), a),
            (i, 1. - a - b),
            ((i + 1).min(limit - 1), b),
        ]
    };
    let mut result = [0.; 4];
    let columns = axis(x - c.origin[0], c.grid[0]);
    for (j, v) in axis(y - c.origin[1], c.grid[1]) {
        for (i, u) in columns {
            let sample = data[(j * c.grid[0] + i) as usize];
            for k in 0..4 {
                result[k] += sample[k] as f32 * (u * v);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use lutara_core::Scene;
    #[test]
    fn fx_transparency_order_reuse_and_trim() {
        let b = Rect::new(0, 0, 40, 20);
        let mut scene = Scene::default();
        scene.rect(b, b, Color(255, 0, 0, 128));
        let mut surface = CpuSurface::new(40, 20).unwrap();
        surface.render(&scene);
        assert_eq!(surface.blur_scratch_bytes(), 0);
        let base = surface.rgba().to_vec();
        scene.backdrop(b, b, 5, BackdropBlur::new(0));
        surface.render(&scene);
        assert_eq!(surface.rgba(), base);
        scene.backdrop(b, b, 5, BackdropBlur::new(4));
        surface.render(&scene);
        assert_eq!(surface.rgba(), base);
        let addr = surface.scratch.as_ptr();
        scene.rect(Rect::new(20, 0, 20, 20), b, Color::rgb(0, 0, 255));
        scene.backdrop(b, Rect::new(10, 0, 20, 20), 5, BackdropBlur::new(4));
        scene.rect(Rect::new(20, 0, 1, 20), b, Color::rgb(255, 255, 255));
        surface.render(&scene);
        assert_eq!(addr, surface.scratch.as_ptr());
        assert!(surface.rgba()[19 * 4 + 2] > 0);
        assert_eq!(&surface.rgba()[80..84], &[255; 4]);
        assert_eq!(&surface.rgba()[..4], &base[..4]);
        surface.trim_effects();
        assert_eq!(surface.blur_scratch_bytes(), 0);
    }

    #[test]
    fn scratch_shrinks_after_fourfold_drop_and_clears_when_backdrop_removed() {
        let full = Rect::new(0, 0, 200, 100);
        let small = Rect::new(0, 0, 20, 20);
        let mut large_scene = Scene::default();
        large_scene.rect(full, full, Color::rgb(10, 20, 30));
        large_scene.backdrop(full, full, 4, BackdropBlur::new(2));

        let mut mid_scene = Scene::default();
        mid_scene.rect(full, full, Color::rgb(10, 20, 30));
        mid_scene.backdrop(
            Rect::new(0, 0, 120, 100),
            Rect::new(0, 0, 120, 100),
            4,
            BackdropBlur::new(2),
        );

        let mut tiny_scene = Scene::default();
        tiny_scene.rect(full, full, Color::rgb(10, 20, 30));
        tiny_scene.backdrop(small, small, 2, BackdropBlur::new(2));

        let mut plain_scene = Scene::default();
        plain_scene.rect(full, full, Color::rgb(10, 20, 30));

        let mut surface = CpuSurface::new(200, 100).unwrap();
        surface.render(&large_scene);
        let large_bytes = surface.blur_scratch_bytes();
        let large_ptr = surface.scratch.as_ptr();
        assert!(large_bytes > 0);

        // Within 4x shrink: reuse allocation.
        surface.render(&mid_scene);
        assert_eq!(surface.blur_scratch_bytes(), large_bytes);
        assert_eq!(surface.scratch.as_ptr(), large_ptr);

        // Beyond 4x shrink: release oversized scratch down to needed grid.
        surface.render(&tiny_scene);
        let tiny_bytes = surface.blur_scratch_bytes();
        assert!(tiny_bytes > 0 && tiny_bytes * 4 < large_bytes);

        // Scene without backdrop trims scratch automatically.
        surface.render(&plain_scene);
        assert_eq!(surface.blur_scratch_bytes(), 0);
    }
}
