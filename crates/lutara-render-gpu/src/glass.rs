//! One ordered capture at a time. A strip is recycled only after reduction.
//! The second pass reads the original again for exact translucent edge coverage.
use super::{MAX_UPLOAD, w};
use lutara_core::internal::{Crop, Optics, backdrop_parts, rect_from_edges};
use lutara_core::{BackdropBlur, Color, Rect};

const CAP: u64 = 16 * 1024 * 1024;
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

struct Job {
    index: u32,
    params: u32,
    crop: Crop,
    strip: u32,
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
        material: (BackdropBlur, Option<Optics>),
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
        let shift = optics
            .map_or(0., |m| m.displacement as f32 * scale)
            .min(64.);
        let Some(crop) = Crop::new(
            clip,
            [width, height],
            (backdrop_parts(blur).0 as f32 * scale).round() as u32,
            (shift.ceil() as u32) + 1,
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
        let [l, t, rgt, btm] = physical(b).edges().map(|x| x as f32);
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
            ((rgt - l) * 0.5).to_bits(),
            ((btm - t) * 0.5).to_bits(),
            (r as f32 * scale).to_bits(),
            u32::from_le_bytes([red, green, blue, a]),
            saturation as u32,
            contrast as u32,
            optics.map_or(0., |g| g.bevel as f32 * scale).to_bits(),
            shift.to_bits(),
            optics.map_or(0, |g| g.dispersion as u32),
        ];
        if stream.len() + words.len() * 4 > MAX_UPLOAD {
            return Err("backdrop parameters exceed scene upload budget".into());
        }
        for word in words {
            stream.extend_from_slice(&word.to_le_bytes());
        }
        self.sizes = sizes;
        self.jobs.push(Job {
            index,
            params,
            crop,
            strip,
            clip,
        });
        Ok(())
    }
}

struct Pool {
    sizes: Sizes,
    capture: w::Texture,
    reduced: w::TextureView,
    masks: w::Buffer,
    down: w::BindGroup,
    glass: w::BindGroup,
}

pub(super) struct Compositor {
    format: w::TextureFormat,
    down: w::RenderPipeline,
    glass: w::RenderPipeline,
    pool: Option<Pool>,
    pub(super) allocations: u64,
}
impl Compositor {
    pub fn new(device: &w::Device, format: w::TextureFormat) -> Self {
        let module = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Lutara backdrop"),
            source: w::ShaderSource::Wgsl(include_str!("glass.wgsl").into()),
        });
        let pipeline = |name: &str| {
            device.create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some(name),
                layout: None,
                vertex: w::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(w::FragmentState {
                    module: &module,
                    entry_point: Some(name),
                    compilation_options: Default::default(),
                    targets: &[Some(w::ColorTargetState {
                        format,
                        blend: None,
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
        Self {
            format,
            down: pipeline("down"),
            glass: pipeline("glass"),
            pool: None,
            allocations: 0,
        }
    }
    fn prepare(&mut self, device: &w::Device, masks: &w::Buffer, need: Sizes) {
        if self.pool.as_ref().is_some_and(|p| {
            p.masks == *masks && p.sizes.fits(need) && p.sizes.bytes() <= need.bytes() * 4
        }) {
            return;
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
        let capture = texture(need.capture, w::TextureUsages::COPY_DST);
        let view = capture.create_view(&Default::default());
        let reduced = texture(need.grid, w::TextureUsages::RENDER_ATTACHMENT)
            .create_view(&Default::default());
        let entries = [
            w::BindGroupEntry {
                binding: 0,
                resource: masks.as_entire_binding(),
            },
            w::BindGroupEntry {
                binding: 1,
                resource: w::BindingResource::TextureView(&view),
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
            capture,
            reduced,
            masks: masks.clone(),
        });
        self.allocations += 1;
    }
    pub fn trim(&mut self) {
        self.pool = None;
    }
    pub fn bytes(&self) -> u64 {
        self.pool.as_ref().map_or(0, |p| p.sizes.bytes())
    }
    pub fn record(
        &mut self,
        device: &w::Device,
        masks: &w::Buffer,
        plan: &Plan,
        frame: (&w::Texture, &w::TextureView),
        encoder: &mut w::CommandEncoder,
        base: impl Fn(&mut w::CommandEncoder, std::ops::Range<u32>),
        count: u32,
        trace: bool,
    ) {
        self.prepare(device, masks, plan.sizes);
        let pool = self.pool.as_ref().unwrap();
        let mut start = 0;
        let mut passes = 0;
        let mut copies = 0;
        for job in &plan.jobs {
            if start == 0 || start < job.index {
                base(encoder, start..job.index);
                passes += 1;
            }
            start = job.index + 1;
            let c = job.crop;
            let [x, y] = c.origin;
            let [w, h] = c.size;
            for reduce in [true, false] {
                if reduce && c.step == 1 {
                    continue;
                }
                for row in (0..h).step_by(job.strip as usize) {
                    let rows = job.strip.min(h - row);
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
                    if reduce || job.strip < h || c.step == 1 {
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
        if start < count {
            base(encoder, start..count);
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
        assert!(plan.jobs[0].strip < 2160 && plan.sizes.bytes() <= CAP);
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
}
