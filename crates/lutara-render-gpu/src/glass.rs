//! One ordered capture at a time. A strip is recycled only after reduction.
//! The second pass reads the original again for exact translucent edge coverage.
use super::{MAX_UPLOAD, w};
use lutara_core::internal::{BackdropOptics, Crop, backdrop_parts, rect_from_edges};
use lutara_core::{BackdropBlur, Color, Rect, ShrinkAction, StagedShrink};

const CAP: u64 = 16 * 1024 * 1024;
type GlassPrepareResult = Result<Option<(usize, [u32; 2], [u32; 2])>, String>;
const STRIP_PIXELS: u32 = 2 * 1024 * 1024;
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Size {
    w: u32,
    h: u32,
}
impl Size {
    fn include(self, [w, h]: [u32; 2]) -> Self {
        Self {
            w: self.w.max(w),
            h: self.h.max(h),
        }
    }
    fn bytes(self) -> u64 {
        4 * self.w as u64 * self.h as u64
    }
    fn extent(self) -> w::Extent3d {
        w::Extent3d {
            width: self.w,
            height: self.h,
            depth_or_array_layers: 1,
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
struct Sizes {
    capture: Size,
    grid: Size,
}
impl Sizes {
    fn bytes(self) -> u64 {
        self.capture.bytes() + self.grid.bytes()
    }
    fn fits(self, other: Self) -> bool {
        self.capture.w >= other.capture.w
            && self.capture.h >= other.capture.h
            && self.grid.w >= other.grid.w
            && self.grid.h >= other.grid.h
    }
}

enum JobKind {
    Backdrop { index: u32, strip: u32 },
    Layer { start: u32, end: u32 },
}

struct Job {
    kind: JobKind,
    params: u32,
    crop: Crop,
    clip: Rect,
}
#[derive(Default)]
pub(super) struct Plan {
    jobs: Vec<Job>,
    sizes: Sizes,
    fallback: usize,
}
impl Plan {
    pub fn reset(&mut self) {
        self.jobs.clear();
        self.sizes = Sizes::default();
        self.fallback = 0;
    }
    pub fn active(&self) -> bool {
        !self.jobs.is_empty()
    }
    pub fn fallback(&self) -> usize {
        self.fallback
    }
    pub fn push(
        &mut self,
        index: u32,
        stream: &mut Vec<u8>,
        area: (Rect, Rect, u8),
        material: (BackdropBlur, Option<BackdropOptics>),
        viewport: (u32, u32, f32),
    ) -> Result<(), String> {
        let (b, clip, r) = area;
        let (blur, optics) = material;
        let (width, height, scale) = viewport;
        let physical = |b: Rect| {
            let [left, top, right, bottom] = b.edges().map(|p| (p as f32 * scale).round() as i32);
            rect_from_edges(left, top, right, bottom)
        };
        let Some(clip) = physical(clip).intersect(Rect::new(0, 0, width as i32, height as i32))
        else {
            return Ok(());
        };
        let [l, t, rgt, btm] = physical(b).edges().map(|x| x as f32);
        let hx = (rgt - l) * 0.5;
        let hy = (btm - t) * 0.5;
        let (mode, p0, p1, p2, p3, p4, p5, p6, p7, margin) = match optics {
            None => (
                0u32,
                0.0f32,
                0.0f32,
                0u32,
                1.0f32,
                1.48f32,
                0.0f32,
                u32::from_le_bytes([100, 100, 115, 0]),
                0u32,
                0.0f32,
            ),
            Some(BackdropOptics::Liquid(g)) => {
                let disp = (g.displacement as f32 * scale).min(48.0);
                let mag = g.magnification as f32 * 0.01;
                let mag_margin = if mag > 1.001 {
                    (hx.hypot(hy) * (1.0 - 1.0 / mag)).min(20.0)
                } else {
                    0.0
                };
                let max_shift =
                    (disp + mag_margin).min(64.0) * (1. + f32::from(g.dispersion) * 0.01);
                let tx = (f32::from(g.tail_x) * scale).round().clamp(-127.0, 127.0) as i8;
                let ty = (f32::from(g.tail_y) * scale).round().clamp(-127.0, 127.0) as i8;
                let tb = (f32::from(g.tail_blend) * scale).round().clamp(0.0, 120.0) as u8;
                (
                    1u32,
                    g.bevel as f32 * scale,
                    disp,
                    g.dispersion as u32,
                    mag,
                    g.ior as f32 * 0.01,
                    g.rim_light as f32 * 0.01,
                    u32::from_le_bytes([g.specular, g.edge_absorption, g.rim_width, 0]),
                    u32::from_le_bytes([tx as u8, ty as u8, tb, 0]),
                    max_shift,
                )
            }
            Some(BackdropOptics::Fluted(f)) => {
                let rib_px = (f.rib as f32 * scale).max(2.0);
                let shift_px = (rib_px * 0.45 * (f.refraction as f32 * 0.01)).min(48.0);
                (
                    2u32,
                    rib_px,
                    shift_px,
                    f.dispersion as u32,
                    (f.angle_deg as f32).to_radians(),
                    f.highlight as f32 * 0.01,
                    f32::from(f.depth) * 0.01,
                    u32::from_le_bytes([100, 100, 115, 0]),
                    0u32,
                    shift_px * (1. + f32::from(f.dispersion) * 0.01),
                )
            }
        };
        let Some(crop) = Crop::new(
            clip,
            [width, height],
            (backdrop_parts(blur).0 as f32 * scale).round() as u32,
            (margin.ceil() as u32) + 1,
        ) else {
            self.fallback += 1;
            return Ok(());
        };
        let [w, h] = crop.size;
        let strip = (STRIP_PIXELS / w / crop.step * crop.step).min(h);
        let grid = if crop.step == 1 { [1, 1] } else { crop.grid };
        let sizes = Sizes {
            capture: self.sizes.capture.include([w, strip]),
            grid: self.sizes.grid.include(grid),
        };
        if strip == 0 || (strip < h && crop.step == 1) || sizes.bytes() > CAP {
            self.fallback += 1;
            return Ok(());
        }
        let (_, tint, saturation, contrast) = backdrop_parts(blur);
        let Color(red, green, blue, a) = tint;
        let params = (stream.len() / 4) as u32;
        let words = [
            crop.origin[0],
            crop.origin[1],
            w,
            h,
            crop.step,
            ((l + rgt) * 0.5).to_bits(),
            ((t + btm) * 0.5).to_bits(),
            hx.to_bits(),
            hy.to_bits(),
            (r as f32 * scale).to_bits(),
            u32::from_le_bytes([red, green, blue, a]),
            saturation as u32,
            contrast as u32,
            mode,
            p0.to_bits(),
            p1.to_bits(),
            p2,
            p3.to_bits(),
            p4.to_bits(),
            p5.to_bits(),
            p6,
            p7,
        ];
        if stream.len() + words.len() * 4 > MAX_UPLOAD {
            return Err("backdrop parameters exceed scene upload budget".into());
        }
        for word in words {
            stream.extend_from_slice(&word.to_le_bytes());
        }
        self.sizes = sizes;
        self.jobs.push(Job {
            kind: JobKind::Backdrop { index, strip },
            params,
            crop,
            clip,
        });
        Ok(())
    }

    /// Admit an isolated foreground blur layer inside the exact same 16 MiB pool.
    /// Returns the crop origin and size when admitted, or `None` for deterministic unblurred fallback.
    pub fn push_layer(
        &mut self,
        start: u32,
        stream: &mut Vec<u8>,
        area: (Rect, Rect, u8),
        blur: u8,
        viewport: (u32, u32, f32),
    ) -> GlassPrepareResult {
        let (b, clip, r) = area;
        let (width, height, scale) = viewport;
        let physical = |rect: Rect| {
            let [left, top, right, bottom] =
                rect.edges().map(|p| (p as f32 * scale).round() as i32);
            rect_from_edges(left, top, right, bottom)
        };
        let Some(clip) = physical(clip).intersect(Rect::new(0, 0, width as i32, height as i32))
        else {
            return Ok(None);
        };
        let step = ((f32::from(blur) * scale).round() as u32).clamp(2, 32);
        let Some(crop) = Crop::new(clip, [width, height], step, 0) else {
            self.fallback += 1;
            return Ok(None);
        };
        let [w, h] = crop.size;
        if w == 0 || h == 0 || u64::from(w) * u64::from(h) > u64::from(STRIP_PIXELS) {
            self.fallback += 1;
            return Ok(None);
        }
        let sizes = Sizes {
            capture: self.sizes.capture.include([w, h]),
            grid: self.sizes.grid.include(crop.grid),
        };
        if sizes.bytes() > CAP {
            self.fallback += 1;
            return Ok(None);
        }
        let [l, t, rgt, btm] = physical(b).edges().map(|x| x as f32);
        let hx = (rgt - l) * 0.5;
        let hy = (btm - t) * 0.5;
        let params = (stream.len() / 4) as u32;
        let words = [
            crop.origin[0],
            crop.origin[1],
            w,
            h,
            crop.step,
            ((l + rgt) * 0.5).to_bits(),
            ((t + btm) * 0.5).to_bits(),
            hx.to_bits(),
            hy.to_bits(),
            (r as f32 * scale).to_bits(),
            0u32,
            100u32,
            100u32,
            3u32, // mode 3 = foreground blur composite
            0u32,
            0u32,
            0u32,
            0u32,
            0u32,
            0u32,
            u32::from_le_bytes([100, 100, 115, 0]),
        ];
        if stream.len() + words.len() * 4 > MAX_UPLOAD {
            return Err("foreground blur parameters exceed scene upload budget".into());
        }
        for word in words {
            stream.extend_from_slice(&word.to_le_bytes());
        }
        self.sizes = sizes;
        let job_idx = self.jobs.len();
        self.jobs.push(Job {
            kind: JobKind::Layer { start, end: start },
            params,
            crop,
            clip,
        });
        Ok(Some((job_idx, crop.origin, crop.size)))
    }

    pub fn close_layer(&mut self, job_idx: usize, end: u32) {
        let mut discard = false;
        if let Some(Job {
            kind: JobKind::Layer { start, end: slot },
            ..
        }) = self.jobs.get_mut(job_idx)
        {
            if end <= *start {
                discard = true;
            } else {
                *slot = end;
            }
        }
        if discard {
            self.jobs.remove(job_idx);
            if self.jobs.is_empty() {
                self.sizes = Sizes::default();
            }
        }
    }
}

struct Pool {
    sizes: Sizes,
    capture: w::Texture,
    capture_view: w::TextureView,
    reduced: w::TextureView,
    masks: w::Buffer,
    down: w::BindGroup,
    glass: w::BindGroup,
    fg_blur: w::BindGroup,
}

pub(super) struct Compositor {
    format: w::TextureFormat,
    down: w::RenderPipeline,
    glass: w::RenderPipeline,
    fg_blur: w::RenderPipeline,
    pool: Option<Pool>,
    shrink: StagedShrink,
    pub(super) allocations: u64,
}
impl Compositor {
    pub fn new(device: &w::Device, format: w::TextureFormat) -> Self {
        let module = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Lutara backdrop"),
            source: w::ShaderSource::Wgsl(include_str!("glass.wgsl").into()),
        });
        let pipeline = |name: &str, blend: Option<w::BlendState>| {
            device.create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some(name),
                layout: None,
                vertex: w::VertexState {
                    module: &module,
                    entry_point: Some("glass_vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(w::FragmentState {
                    module: &module,
                    entry_point: Some(name),
                    compilation_options: Default::default(),
                    targets: &[Some(w::ColorTargetState {
                        format,
                        blend,
                        write_mask: w::ColorWrites::ALL,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let down = pipeline("glass_down", None);
        let glass = pipeline("glass_main", None);
        let fg_blur = pipeline(
            "glass_fg_blur",
            Some(w::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        );
        drop(module);
        Self {
            format,
            down,
            glass,
            fg_blur,
            pool: None,
            shrink: StagedShrink::default(),
            allocations: 0,
        }
    }
    fn prepare(&mut self, device: &w::Device, masks: &w::Buffer, need: Sizes) {
        if let Some(p) = self.pool.as_mut()
            && p.sizes.fits(need)
        {
            match self
                .shrink
                .evaluate(p.sizes.bytes() as usize, need.bytes() as usize)
            {
                ShrinkAction::Keep => {
                    if p.masks == *masks {
                        return;
                    }
                    // Textures still fit; rebind only the storage buffer without reallocating textures.
                    let entries = [
                        w::BindGroupEntry {
                            binding: 0,
                            resource: masks.as_entire_binding(),
                        },
                        w::BindGroupEntry {
                            binding: 1,
                            resource: w::BindingResource::TextureView(&p.capture_view),
                        },
                        w::BindGroupEntry {
                            binding: 2,
                            resource: w::BindingResource::TextureView(&p.reduced),
                        },
                    ];
                    let bind = |pipe: &w::RenderPipeline, count| {
                        device.create_bind_group(&w::BindGroupDescriptor {
                            label: Some("Lutara backdrop inputs"),
                            layout: &pipe.get_bind_group_layout(0),
                            entries: &entries[..count],
                        })
                    };
                    p.down = bind(&self.down, 2);
                    p.glass = bind(&self.glass, 3);
                    p.fg_blur = bind(&self.fg_blur, 3);
                    p.masks = masks.clone();
                    return;
                }
                ShrinkAction::Grow | ShrinkAction::Shrink => {}
            }
        } else {
            self.shrink.reset();
        }
        // Release both texture references and bindings before allocating replacements.
        self.pool = None;
        let texture = |size: Size, usage| {
            device.create_texture(&w::TextureDescriptor {
                label: Some("Lutara backdrop"),
                size: size.extent(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: w::TextureDimension::D2,
                texture_binding_view_dimension: None,
                format: self.format,
                usage: w::TextureUsages::TEXTURE_BINDING | usage,
                view_formats: &[],
            })
        };
        let capture = texture(
            need.capture,
            w::TextureUsages::COPY_DST | w::TextureUsages::RENDER_ATTACHMENT,
        );
        let capture_view = capture.create_view(&Default::default());
        let reduced = texture(need.grid, w::TextureUsages::RENDER_ATTACHMENT)
            .create_view(&Default::default());
        let entries = [
            w::BindGroupEntry {
                binding: 0,
                resource: masks.as_entire_binding(),
            },
            w::BindGroupEntry {
                binding: 1,
                resource: w::BindingResource::TextureView(&capture_view),
            },
            w::BindGroupEntry {
                binding: 2,
                resource: w::BindingResource::TextureView(&reduced),
            },
        ];
        let bind = |pipe: &w::RenderPipeline, count| {
            device.create_bind_group(&w::BindGroupDescriptor {
                label: Some("Lutara backdrop inputs"),
                layout: &pipe.get_bind_group_layout(0),
                entries: &entries[..count],
            })
        };
        self.pool = Some(Pool {
            sizes: need,
            down: bind(&self.down, 2),
            glass: bind(&self.glass, 3),
            fg_blur: bind(&self.fg_blur, 3),
            capture,
            capture_view,
            reduced,
            masks: masks.clone(),
        });
        self.allocations += 1;
    }
    pub fn trim(&mut self) {
        self.pool = None;
        self.shrink.reset();
    }
    pub fn bytes(&self) -> u64 {
        self.pool.as_ref().map_or(0, |p| p.sizes.bytes())
    }
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &mut self,
        device: &w::Device,
        masks: &w::Buffer,
        plan: &Plan,
        frame: (&w::Texture, &w::TextureView),
        encoder: &mut w::CommandEncoder,
        mut base: impl FnMut(
            &mut w::CommandEncoder,
            std::ops::Range<u32>,
            Option<(&w::TextureView, [u32; 2])>,
        ),
        count: u32,
        trace: bool,
    ) {
        self.prepare(device, masks, plan.sizes);
        let pool = self.pool.as_ref().unwrap();
        let mut start = 0;
        let mut passes = 0;
        let mut copies = 0;
        for job in &plan.jobs {
            match job.kind {
                JobKind::Backdrop { index, strip } => {
                    if start == 0 || start <= index {
                        base(encoder, start..index, None);
                        passes += 1;
                    }
                    start = index + 1;
                    let c = job.crop;
                    let [x, y] = c.origin;
                    let [w, h] = c.size;
                    for reduce in [true, false] {
                        if reduce && c.step == 1 {
                            continue;
                        }
                        for row in (0..h).step_by(strip as usize) {
                            let rows = strip.min(h - row);
                            let (pipe, group, target, scissor) = if reduce {
                                (
                                    &self.down,
                                    &pool.down,
                                    &pool.reduced,
                                    [0, row / c.step, c.grid[0], rows.div_ceil(c.step)],
                                )
                            } else {
                                let Some(a) = job.clip.intersect(Rect::new(
                                    x as i32,
                                    (row + y) as i32,
                                    w as i32,
                                    rows as i32,
                                )) else {
                                    continue;
                                };
                                let [al, at, ar, ab] = a.edges();
                                (
                                    &self.glass,
                                    &pool.glass,
                                    frame.1,
                                    [al as u32, at as u32, (ar - al) as u32, (ab - at) as u32],
                                )
                            };
                            if reduce || strip < h || c.step == 1 {
                                let mut src = frame.0.as_image_copy();
                                src.origin = w::Origin3d {
                                    x,
                                    y: y + row,
                                    z: 0,
                                };
                                encoder.copy_texture_to_texture(
                                    src,
                                    pool.capture.as_image_copy(),
                                    Size { w, h: rows }.extent(),
                                );
                                copies += 1;
                            }
                            let load = if reduce && row == 0 {
                                w::LoadOp::Clear(w::Color::TRANSPARENT)
                            } else {
                                w::LoadOp::Load
                            };
                            let mut pass = super::begin_pass(encoder, target, load);
                            pass.set_pipeline(pipe);
                            pass.set_bind_group(0, group, &[]);
                            let [sx, sy, sw, sh] = scissor;
                            pass.set_scissor_rect(sx, sy, sw, sh);
                            // first_vertex encodes the row origin, first_instance the parameter word.
                            pass.draw(row * 3..row * 3 + 3, job.params..job.params + 1);
                            passes += 1;
                        }
                    }
                }
                JobKind::Layer {
                    start: l_start,
                    end: l_end,
                } => {
                    if l_start >= l_end {
                        continue;
                    }
                    if start == 0 || start <= l_start {
                        base(encoder, start..l_start, None);
                        passes += 1;
                    }
                    start = l_end.min(count);
                    let c = job.crop;
                    // 1) Render isolated foreground commands into pool.capture (cleared transparent).
                    base(encoder, l_start..l_end, Some((&pool.capture_view, c.size)));
                    passes += 1;
                    // 2) Box-reduce pool.capture into pool.reduced.
                    {
                        let mut pass = super::begin_pass(
                            encoder,
                            &pool.reduced,
                            w::LoadOp::Clear(w::Color::TRANSPARENT),
                        );
                        pass.set_pipeline(&self.down);
                        pass.set_bind_group(0, &pool.down, &[]);
                        pass.set_scissor_rect(0, 0, c.grid[0], c.grid[1]);
                        pass.draw(0..3, job.params..job.params + 1);
                        passes += 1;
                    }
                    // 3) Composite blurred foreground over frame.1 with premultiplied alpha.
                    let [al, at, ar, ab] = job.clip.edges();
                    if ar > al && ab > at {
                        let mut pass = super::begin_pass(encoder, frame.1, w::LoadOp::Load);
                        pass.set_pipeline(&self.fg_blur);
                        pass.set_bind_group(0, &pool.fg_blur, &[]);
                        pass.set_scissor_rect(
                            al as u32,
                            at as u32,
                            (ar - al) as u32,
                            (ab - at) as u32,
                        );
                        pass.draw(0..3, job.params..job.params + 1);
                        passes += 1;
                    }
                }
            }
        }
        if start <= count {
            base(encoder, start..count, None);
            passes += 1;
        }
        if trace {
            eprintln!(
                "glass jobs={} passes={passes} copies={copies} pool_allocations={} backing_bytes={} fallback={}",
                plan.jobs.len(),
                self.allocations,
                self.bytes(),
                plan.fallback
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fx_reduces_large_backdrops_and_limits_cross_axis_growth() {
        let mut plan = Plan::default();
        let mut data = Vec::new();
        let size = Rect::new(0, 0, 3840, 2160);
        plan.push(
            0,
            &mut data,
            (size, size, 10),
            (BackdropBlur::new(2), None),
            (3840, 2160, 1.),
        )
        .unwrap();
        assert_eq!(plan.jobs[0].crop.step, 3);
        let JobKind::Backdrop { strip, .. } = plan.jobs[0].kind else {
            panic!();
        };
        assert!(strip < 2160 && plan.sizes.bytes() <= CAP);
        let before = data.len();
        let tall = Rect::new(0, 0, 100, 8192);
        plan.push(
            1,
            &mut data,
            (tall, tall, 10),
            (BackdropBlur::new(2), None),
            (3840, 8192, 1.),
        )
        .unwrap();
        assert_eq!(plan.fallback(), 1);
        assert_eq!(data.len(), before);
        assert!(plan.sizes.bytes() <= CAP);
        plan.reset();
        assert!(!plan.active());
    }

    #[test]
    fn close_layer_discards_empty_layer_and_preserves_non_empty() {
        let mut plan = Plan::default();
        let mut data = Vec::new();
        let rect = Rect::new(0, 0, 200, 120);
        let (job_empty, _, _) = plan
            .push_layer(0, &mut data, (rect, rect, 8), 4, (640, 480, 1.0))
            .unwrap()
            .expect("empty layer candidate admitted");
        assert!(plan.active());
        plan.close_layer(job_empty, 0);
        assert!(
            !plan.active(),
            "empty layer (start == end) must be discarded cleanly"
        );
        assert_eq!(plan.sizes.bytes(), 0);

        let (job_real, _, _) = plan
            .push_layer(0, &mut data, (rect, rect, 8), 4, (640, 480, 1.0))
            .unwrap()
            .expect("real layer admitted");
        plan.close_layer(job_real, 3);
        assert!(plan.active());
        assert_eq!(plan.jobs.len(), 1);
    }
}
