//! Optional native CPU window presenter (Linux & Windows) backed by stock `softbuffer`.
//! Reuses Lutara's shared `lutara_render_cpu::CpuSurface` without pulling any GPU dependencies.
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Instant;

use softbuffer::{Context, Surface};
use winit::window::Window;

use lutara_core::{RestTier, Scene};
use lutara_render_cpu::CpuSurface;

pub(crate) fn can_use_partial_blit(
    prev_ok: bool,
    rendered: bool,
    age: u8,
    buf_len: usize,
    expected_len: usize,
    is_partial: bool,
    dirty_count: usize,
) -> bool {
    prev_ok && rendered && age == 1 && buf_len == expected_len && is_partial && dirty_count <= 8
}

pub(crate) struct SoftPresenter {
    _context: Context<Arc<Window>>,
    surface: Surface<Arc<Window>, Arc<Window>>,
    cpu: Option<CpuSurface>,
    size: (u32, u32),
    scale_bits: u32,
    dirty: bool,
    last_present_ok: bool,
    trace: bool,
    allocations: u64,
}

impl SoftPresenter {
    pub(crate) fn new(window: Arc<Window>, trace: bool) -> Result<Self, String> {
        let context =
            Context::new(Arc::clone(&window)).map_err(|e| format!("softbuffer context: {e}"))?;
        let surface =
            Surface::new(&context, window).map_err(|e| format!("softbuffer surface: {e}"))?;
        Ok(Self {
            _context: context,
            surface,
            cpu: None,
            size: (0, 0),
            scale_bits: (1.0f32).to_bits(),
            dirty: true,
            last_present_ok: false,
            trace,
            allocations: 0,
        })
    }

    pub(crate) fn scene_changed(&mut self) {
        self.dirty = true;
    }

    pub(crate) fn motion_changed(&mut self, _scene: &Scene) {
        self.dirty = true;
    }

    pub(crate) fn apply_rest_tier(&mut self, tier: RestTier) {
        match tier {
            RestTier::Active => {}
            RestTier::TrimUnused | RestTier::GiveBackUnused => {
                if let Some(cpu) = &mut self.cpu {
                    cpu.apply_rest_tier(tier);
                }
            }
            RestTier::GiveBackAll => {
                self.cpu = None;
                self.size = (0, 0);
                self.dirty = true;
                self.last_present_ok = false;
            }
        }
    }

    /// Returns whether a frame was presented to the native window surface.
    #[allow(dead_code)]
    pub(crate) fn draw(&mut self, window: &Arc<Window>, scene: &Scene) -> Result<bool, String> {
        let size = window.inner_size();
        self.draw_sized(
            window,
            scene,
            (size.width, size.height),
            window.scale_factor(),
        )
    }

    /// Presents using caller-cached physical size and scale factor to avoid X11 `GetGeometry`
    /// queries against closing or destroyed drawables.
    pub(crate) fn draw_sized(
        &mut self,
        window: &Arc<Window>,
        scene: &Scene,
        size: (u32, u32),
        scale_factor: f64,
    ) -> Result<bool, String> {
        let (Some(width), Some(height)) = (NonZeroU32::new(size.0), NonZeroU32::new(size.1)) else {
            return Ok(false);
        };
        let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor as f32
        } else {
            1.0
        };
        let scale_bits = scale.to_bits();
        if self.size != size || self.cpu.is_none() {
            self.surface
                .resize(width, height)
                .map_err(|e| format!("softbuffer resize: {e}"))?;
            self.cpu = Some(
                CpuSurface::new(size.0, size.1).map_err(|e| format!("cpu window surface: {e}"))?,
            );
            self.size = size;
            self.scale_bits = scale_bits;
            self.dirty = true;
            self.last_present_ok = false;
            self.allocations += 1;
        } else if self.scale_bits != scale_bits {
            self.scale_bits = scale_bits;
            self.dirty = true;
            self.last_present_ok = false;
        }
        let cpu = self.cpu.as_mut().expect("allocated CpuSurface");
        let rendered = self.dirty;
        let (render_us, stats) = if rendered {
            let t0 = Instant::now();
            let stats = cpu.render_incremental(scene, scale);
            self.dirty = false;
            (t0.elapsed().as_micros(), Some(stats))
        } else {
            (0, None)
        };
        let t1 = Instant::now();
        let prev_ok = self.last_present_ok;
        self.last_present_ok = false;
        let mut buffer = self
            .surface
            .buffer_mut()
            .map_err(|e| format!("softbuffer buffer_mut: {e}"))?;
        let expected_len = (size.0 as usize).saturating_mul(size.1 as usize);
        let partial_rects = if can_use_partial_blit(
            prev_ok,
            rendered,
            buffer.age(),
            buffer.len(),
            expected_len,
            stats.is_some_and(|s| s.mode == lutara_render_cpu::RedrawMode::Partial),
            cpu.last_dirty_rects().len(),
        ) {
            cpu.last_dirty_rects()
        } else {
            &[]
        };
        let buffer_bytes = buffer.len() * std::mem::size_of::<u32>();
        let present_res = if !partial_rects.is_empty() {
            let mut sb_rects = [softbuffer::Rect {
                x: 0,
                y: 0,
                width: NonZeroU32::MIN,
                height: NonZeroU32::MIN,
            }; 8];
            let mut count = 0usize;
            for &r in partial_rects.iter().take(8) {
                let [l, t, ri, bo] = r.edges();
                let x0 = (l.max(0) as u32).min(size.0);
                let y0 = (t.max(0) as u32).min(size.1);
                let x1 = (ri.max(0) as u32).min(size.0);
                let y1 = (bo.max(0) as u32).min(size.1);
                if let (Some(w), Some(h)) = (
                    NonZeroU32::new(x1.saturating_sub(x0)),
                    NonZeroU32::new(y1.saturating_sub(y0)),
                ) {
                    convert_rgba_to_xrgb_rect(
                        cpu.rgba(),
                        &mut buffer,
                        size.0,
                        x0,
                        y0,
                        w.get(),
                        h.get(),
                    );
                    sb_rects[count] = softbuffer::Rect {
                        x: x0,
                        y: y0,
                        width: w,
                        height: h,
                    };
                    count += 1;
                }
            }
            let convert_us = t1.elapsed().as_micros();
            let t2 = Instant::now();
            window.pre_present_notify();
            let res = if count > 0 {
                buffer.present_with_damage(&sb_rects[..count])
            } else {
                buffer.present()
            };
            (convert_us, t2.elapsed().as_micros(), res)
        } else {
            convert_rgba_to_xrgb(cpu.rgba(), &mut buffer);
            let convert_us = t1.elapsed().as_micros();
            let t2 = Instant::now();
            window.pre_present_notify();
            let res = buffer.present();
            (convert_us, t2.elapsed().as_micros(), res)
        };
        let (convert_us, present_us, res) = present_res;
        res.map_err(|e| format!("softbuffer present: {e}"))?;
        self.last_present_ok = true;
        if self.trace {
            if let Some(s) = stats {
                eprintln!(
                    "cpu_presenter allocs={} buf_bytes={} rendered={} mode={:?} dirty_rects={} replayed={}/{} render_us={} convert_us={} present_us={}",
                    self.allocations,
                    buffer_bytes,
                    rendered,
                    s.mode,
                    s.dirty_rects,
                    s.commands_replayed,
                    s.commands_total,
                    render_us,
                    convert_us,
                    present_us
                );
            } else {
                eprintln!(
                    "cpu_presenter allocs={} buf_bytes={} rendered={} render_us={} convert_us={} present_us={}",
                    self.allocations, buffer_bytes, rendered, render_us, convert_us, present_us
                );
            }
        }
        Ok(true)
    }
}

/// Convert premultiplied opaque RGBA8 pixels from [`CpuSurface`] into softbuffer `0x00RRGGBB`.
pub(crate) fn convert_rgba_to_xrgb(rgba: &[u8], dst: &mut [u32]) {
    for (out, px) in dst.iter_mut().zip(rgba.as_chunks::<4>().0) {
        *out = (u32::from(px[0]) << 16) | (u32::from(px[1]) << 8) | u32::from(px[2]);
    }
}

/// Convert only a clipped rectangle from premultiplied RGBA8 into softbuffer `0x00RRGGBB`.
fn convert_rgba_to_xrgb_rect(
    rgba: &[u8],
    dst: &mut [u32],
    stride: u32,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
) {
    let sw = stride as usize;
    let rw = w as usize;
    let x0 = x as usize;
    for row in (y as usize)..((y + h) as usize) {
        let start = row * sw + x0;
        let src_off = start * 4;
        for (out, px) in dst[start..start + rw]
            .iter_mut()
            .zip(rgba[src_off..src_off + rw * 4].as_chunks::<4>().0)
        {
            *out = (u32::from(px[0]) << 16) | (u32::from(px[1]) << 8) | u32::from(px[2]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lutara_core::{Color, Rect};

    #[test]
    fn rgba_to_xrgb_packs_red_green_blue_without_alpha() {
        let mut out = [0u32; 2];
        convert_rgba_to_xrgb(&[0x12, 0x34, 0x56, 0xFF, 0xAB, 0xCD, 0xEF, 0x80], &mut out);
        assert_eq!(out, [0x0012_3456, 0x00AB_CDEF]);
    }

    #[test]
    fn cpu_surface_pixel_budget_rejects_oversized_dimensions_cleanly() {
        assert!(CpuSurface::new(0, 100).is_err());
        assert!(CpuSurface::new(100, 0).is_err());
        assert!(CpuSurface::new(4096, 4096).is_err());
        let mut surface = CpuSurface::new(8, 4).unwrap();
        let mut scene = Scene::default();
        scene.rect(
            Rect::new(0, 0, 8, 4),
            Rect::new(0, 0, 8, 4),
            Color::rgb(10, 20, 30),
        );
        surface.render(&scene);
        let mut xrgb = vec![0u32; 32];
        convert_rgba_to_xrgb(surface.rgba(), &mut xrgb);
        assert!(xrgb.iter().all(|&p| p == 0x000A_141E));
    }
}
