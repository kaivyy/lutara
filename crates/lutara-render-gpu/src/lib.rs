//! Vulkan presentation and shared ordered quad rendering.
#![forbid(unsafe_code)]

#[cfg(not(target_os = "linux"))]
compile_error!("lutara-render-gpu is approved for Linux Vulkan only.");

#[cfg(target_os = "linux")]
use std::future::Future;
#[cfg(target_os = "linux")]
use std::pin::pin;
#[cfg(target_os = "linux")]
use std::sync::Arc;
#[cfg(target_os = "linux")]
use std::task::{Context, Poll, Wake, Waker};
#[cfg(target_os = "linux")]
use std::thread;
#[cfg(target_os = "linux")]
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
use lutara_core::internal::{
    Effect, Paint, gradient_kind, gradient_stops, image_pixels, scene_motion, scene_paint,
};
#[cfg(target_os = "linux")]
use lutara_core::{Color, Gradient, Rect, Scene};
#[cfg(target_os = "linux")]
use wgpu as w;
#[cfg(all(target_os = "linux", feature = "window"))]
use winit::window::Window;

#[cfg(target_os = "linux")]
mod accent;
#[cfg(target_os = "linux")]
mod glass;
#[cfg(feature = "viewport-3d")]
mod viewport;
#[cfg(target_os = "linux")]
const QUAD_BYTES: usize = 60;
#[cfg(target_os = "linux")]
const MAX_UPLOAD: usize = 4 * 1024 * 1024;
#[cfg(target_os = "linux")]
const ATTRIBUTES: [w::VertexAttribute; 5] = w::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Unorm8x4, 3 => Uint32x3, 4 => Float32x3];

#[cfg(target_os = "linux")]
#[doc(hidden)]
pub mod offscreen;

#[cfg(all(target_os = "linux", feature = "window"))]
pub struct Renderer {
    surface: w::Surface<'static>,
    instance: w::Instance,
    config: w::SurfaceConfiguration,
    target: w::TextureFormat,
    configured: bool,
    scene: SceneRenderer,
}

#[cfg(target_os = "linux")]
struct SceneRenderer {
    #[cfg(feature = "viewport-3d")]
    port: Option<Box<viewport::Renderer>>,
    device: w::Device,
    queue: w::Queue,
    pipeline: w::RenderPipeline,
    format: w::TextureFormat,
    fx: Option<Box<glass::Compositor>>,
    accents: Option<Box<accent::Pipeline>>,
    quads: Option<w::Buffer>,
    masks: Option<w::Buffer>,
    mask_binding: Option<w::BindGroup>,
    batch: Batch,
    uploaded_viewport: Option<(u32, u32, f32)>,
    trace: bool,
}

#[cfg(all(target_os = "linux", feature = "window"))]
impl Renderer {
    pub fn new(
        window: Arc<Window>,
        report_loss: impl Fn(String) + Send + 'static,
        trace: bool,
    ) -> Result<Self, String> {
        let instance = gpu_instance();
        let surface = instance
            .create_surface(window)
            .map_err(|e| format!("create Vulkan surface: {e}"))?;
        let adapter = select_adapter(&instance, Some(&surface))
            .map_err(|err| surface_adapter_diagnostic(&instance, &err))?;
        let caps = surface.get_capabilities(&adapter);
        let compatible = |format: w::TextureFormat| {
            matches!(
                format.remove_srgb_suffix(),
                w::TextureFormat::Bgra8Unorm | w::TextureFormat::Rgba8Unorm
            )
        };
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|&format| compatible(format) && format == format.remove_srgb_suffix())
            .or_else(|| {
                caps.formats
                    .iter()
                    .copied()
                    .find(|&format| compatible(format))
            })
            .ok_or("surface has no supported 8-bit RGBA or BGRA format")?;
        let target = format.remove_srgb_suffix();
        let mut config = surface
            .get_default_config(&adapter, 1, 1)
            .ok_or("adapter cannot present")?;
        config.format = format;
        if caps.usages.contains(w::TextureUsages::COPY_SRC) {
            config.usage |= w::TextureUsages::COPY_SRC;
        }
        if trace {
            eprintln!(
                "surface usages={:?} enabled={:?}",
                caps.usages, config.usage
            );
        }
        config.present_mode = w::PresentMode::Fifo;
        if caps.alpha_modes.contains(&w::CompositeAlphaMode::Opaque) {
            config.alpha_mode = w::CompositeAlphaMode::Opaque;
        }
        if target != format {
            config.view_formats.push(target);
        }
        let scene = SceneRenderer::new(&adapter, target, report_loss, trace)?;
        if trace {
            eprintln!("surface format={format:?} view={target:?}");
        }
        Ok(Self {
            surface,
            instance,
            config,
            target,
            configured: false,
            scene,
        })
    }

    pub fn scene_changed(&mut self) {
        self.scene.uploaded_viewport = None;
    }
    pub fn motion_changed(&mut self, scene: &Scene) {
        self.scene.update_colors(scene);
    }

    pub fn surface_suspended(&mut self) {
        #[cfg(feature = "viewport-3d")]
        {
            self.scene.port = None;
        }
        self.scene.fx = None;
        self.scene.accents = None;
        self.scene.uploaded_viewport = None;
        self.configured = false;
    }

    /// Returns whether commands were submitted and a texture was sent to presentation.
    pub fn draw(&mut self, window: &Arc<Window>, scene: &Scene) -> Result<bool, String> {
        let size = window.inner_size();
        if !drawable_size(size.width, size.height) {
            return Ok(false);
        }
        let limit = self.scene.device.limits().max_texture_dimension_2d;
        if size.width > limit || size.height > limit {
            return Err(format!("window surface exceeds device size limit {limit}"));
        }
        self.configure(size.width, size.height);
        // A surface transition gets one immediate repair attempt. No retry loop is scheduled.
        let mut acquired = self.surface.get_current_texture();
        if let Some(repair) = surface_repair(&acquired) {
            if repair == SurfaceRepair::Recreate {
                self.surface = self
                    .instance
                    .create_surface(Arc::clone(window))
                    .map_err(|e| format!("recreate Vulkan surface: {e}"))?;
            }
            self.configured = false;
            self.configure(size.width, size.height);
            acquired = self.surface.get_current_texture();
        }
        let frame = match acquired {
            w::CurrentSurfaceTexture::Success(frame) => frame,
            w::CurrentSurfaceTexture::Suboptimal(frame) => {
                self.configured = false;
                frame
            }
            w::CurrentSurfaceTexture::Timeout | w::CurrentSurfaceTexture::Occluded => {
                return Ok(false);
            }
            other => {
                return Err(format!(
                    "could not acquire Vulkan surface after recovery: {other:?}"
                ));
            }
        };
        let scale = sanitized_scale(window.scale_factor());
        let viewport = (size.width, size.height, scale);
        let view = frame.texture.create_view(&w::TextureViewDescriptor {
            format: Some(self.target),
            ..Default::default()
        });
        let mut encoder = self
            .scene
            .device
            .create_command_encoder(&w::CommandEncoderDescriptor::default());
        self.scene
            .record(scene, viewport, &frame.texture, &view, &mut encoder)?;
        self.scene.queue.submit([encoder.finish()]);
        window.pre_present_notify();
        self.scene.queue.present(frame);
        Ok(true)
    }

    fn configure(&mut self, width: u32, height: u32) {
        if !self.configured || self.config.width != width || self.config.height != height {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.scene.device, &self.config);
            self.configured = true;
            if self.scene.trace {
                eprintln!("surface configured size={width}x{height}");
            }
        }
    }
}

#[cfg(target_os = "linux")]
impl SceneRenderer {
    fn new(
        adapter: &w::Adapter,
        target: w::TextureFormat,
        report_loss: impl Fn(String) + Send + 'static,
        trace: bool,
    ) -> Result<Self, String> {
        let (device, queue) = wait_for(adapter.request_device(&w::DeviceDescriptor {
            label: Some("Lutara Vulkan"),
            ..Default::default()
        }))?
        .map_err(|e| format!("request Vulkan device: {e}"))?;
        device.set_device_lost_callback(move |reason, detail| {
            if let Some(message) = device_loss_diagnostic(reason, &detail) {
                report_loss(message);
            }
        });

        let validation = device.push_error_scope(w::ErrorFilter::Validation);
        let pipeline = quad_pipeline(
            &device,
            target,
            concat!(include_str!("vertex.wgsl"), include_str!("quad.wgsl")),
            "fs",
        );
        if let Some(error) = wait_for(validation.pop())? {
            return Err(format!("create ordered scene pipeline: {error}"));
        }
        if trace {
            let info = adapter.get_info();
            eprintln!(
                "adapter backend={:?} type={:?} name={:?} driver={:?} info={:?} view={target:?}",
                info.backend, info.device_type, info.name, info.driver, info.driver_info
            );
        }
        Ok(Self {
            device,
            queue,
            pipeline,
            format: target,
            #[cfg(feature = "viewport-3d")]
            port: None,
            fx: None,
            accents: None,
            quads: None,
            masks: None,
            mask_binding: None,
            batch: Batch::default(),
            uploaded_viewport: None,
            trace,
        })
    }

    /// One packed quad per admitted command. Patch colors and accent records in place.
    fn update_colors(&mut self, scene: &Scene) -> usize {
        let paint = scene_paint(scene);
        if self.uploaded_viewport.is_none() || self.batch.quads.len() != paint.len() * QUAD_BYTES {
            self.uploaded_viewport = None;
            return 0;
        }
        let data = &mut self.batch.quads;
        let mut extra = 0;
        let mut first = data.len();
        let mut end = 0;
        for &(_, index, _) in scene_motion(scene) {
            let Color(r, g, b, a) = match paint[index] {
                Paint::Effect {
                    effect: Effect::Accent(ref field),
                    ..
                } => {
                    let word = index * QUAD_BYTES + 36;
                    let offset =
                        u32::from_le_bytes(data[word..word + 4].try_into().unwrap()) as usize * 4;
                    extra += accent::patch(
                        &self.queue,
                        self.masks.as_ref().unwrap(),
                        &mut self.batch.masks,
                        offset,
                        field,
                    );
                    continue;
                }
                Paint::Solid(_, c) | Paint::Rounded { color: c, .. } => c,
                _ => unreachable!("flat fill binding"),
            };
            let offset = index * QUAD_BYTES + 32;
            if data[offset..offset + 4] != [r, g, b, a] {
                data[offset..offset + 4].copy_from_slice(&[r, g, b, a]);
                first = first.min(offset);
                end = end.max(offset + 4);
            }
        }
        if self.trace && extra > 0 {
            eprintln!("accent update_bytes={extra}");
        }
        if first >= end {
            return extra;
        }
        let Some(quads) = self.quads.as_ref() else {
            self.uploaded_viewport = None;
            return 0;
        };
        self.queue
            .write_buffer(quads, first as u64, &data[first..end]);
        if self.trace {
            eprintln!("motion upload_bytes={} mask_upload_bytes=0", end - first)
        }
        end - first + extra
    }

    fn record(
        &mut self,
        scene: &Scene,
        viewport: (u32, u32, f32),
        texture: &w::Texture,
        view: &w::TextureView,
        encoder: &mut w::CommandEncoder,
    ) -> Result<(), String> {
        let (width, height, _) = viewport;
        let rebuilt = self.uploaded_viewport != Some(viewport);
        let mut uploaded = 0;
        let mut uploaded_images = 0;
        let mut allocations = 0;
        if rebuilt {
            let reusable = self.batch.pack(scene, viewport)?;
            if !self.batch.quads.is_empty() {
                allocations += u32::from(upload(
                    &self.device,
                    &self.queue,
                    &mut self.quads,
                    &self.batch.quads,
                    w::BufferUsages::VERTEX,
                    0,
                ));
                let skip = if self
                    .masks
                    .as_ref()
                    .is_some_and(|b| b.size() >= self.batch.masks.len() as u64)
                {
                    reusable
                } else {
                    0
                };
                let grew = upload(
                    &self.device,
                    &self.queue,
                    &mut self.masks,
                    &self.batch.masks,
                    w::BufferUsages::STORAGE,
                    skip,
                );
                let storage = self.masks.as_ref().unwrap();
                if grew {
                    allocations += 1;
                    self.mask_binding = Some(bind(&self.device, &self.pipeline, storage));
                    if let Some(p) = &mut self.accents {
                        p.bind = bind(&self.device, &p.pipeline, storage);
                    }
                }
                if !self.batch.accents.is_empty() && self.accents.is_none() {
                    let validation = self.device.push_error_scope(w::ErrorFilter::Validation);
                    let pipeline = quad_pipeline(
                        &self.device,
                        self.format,
                        concat!(include_str!("vertex.wgsl"), include_str!("accent.wgsl")),
                        "accent",
                    );
                    if let Some(err) = wait_for(validation.pop())? {
                        return Err(format!("accent shader: {err}"));
                    }
                    self.accents = Some(Box::new(accent::Pipeline {
                        bind: bind(&self.device, &pipeline, storage),
                        pipeline,
                    }));
                }
                uploaded = self.batch.quads.len() + self.batch.masks.len() - skip;
                uploaded_images = self.batch.image_bytes.saturating_sub(skip);
            }
            #[cfg(feature = "viewport-3d")]
            if let (Some((_, size)), Some(p)) = (self.batch.port, scene.placement()) {
                let port = self.port.get_or_insert_with(|| {
                    Box::new(viewport::Renderer::new(&self.device, self.format))
                });
                let before = port.stats;
                port.prepare(&self.device, &self.queue, encoder, &p.view, size);
                uploaded += (port.stats.mesh_upload - before.mesh_upload
                    + port.stats.uniform_upload
                    - before.uniform_upload) as usize;
            } else {
                self.port = None;
            }
            self.uploaded_viewport = Some(viewport);
        }
        let supported = texture.usage().contains(w::TextureUsages::COPY_SRC)
            && texture.sample_count() == 1
            && texture.format().remove_srgb_suffix() == self.format;
        let active = self.batch.plan.active() && supported;
        if !active && let Some(fx) = &mut self.fx {
            fx.trim();
        }
        if self.trace {
            #[cfg(feature = "viewport-3d")]
            let extra = usize::from(self.port.is_some()) * 2;
            #[cfg(not(feature = "viewport-3d"))]
            let extra = 0;
            if self.batch.plan.fallback() > 0 || (!active && self.batch.plan.active()) {
                eprintln!(
                    "backdrop tint fallback budget={} unsupported_target={}",
                    self.batch.plan.fallback(),
                    !supported
                );
            }
            eprintln!(
                "resources repack={rebuilt} upload_bytes={uploaded} new_buffers={allocations} quads={} mask_bytes={} staging_capacity_bytes={} buffer_bytes={} pipelines={} owned_textures={} frame_bytes={} image_bytes={} image_upload_bytes={uploaded_images}",
                self.batch.quads.len() / QUAD_BYTES,
                self.batch
                    .masks
                    .len()
                    .saturating_sub(4 + self.batch.image_bytes),
                self.batch.quads.capacity() + self.batch.masks.capacity(),
                self.quads.as_ref().map_or(0, w::Buffer::size)
                    + self.masks.as_ref().map_or(0, w::Buffer::size),
                (if active || self.fx.is_some() { 4 } else { 1 })
                    + usize::from(self.accents.is_some())
                    + extra,
                (if active { 2 } else { 0 }) + extra,
                u64::from(width) * u64::from(height) * 4,
                self.batch.image_bytes,
            );
        }
        let count = (self.batch.quads.len() / QUAD_BYTES) as u32;
        let base = |encoder: &mut w::CommandEncoder,
                    range: std::ops::Range<u32>,
                    target: Option<(&w::TextureView, [u32; 2])>| {
            let (target_view, load, layer_size) = if let Some((tv, sz)) = target {
                (tv, w::LoadOp::Clear(w::Color::TRANSPARENT), Some(sz))
            } else {
                let load = if range.start == 0 {
                    w::LoadOp::Clear(w::Color::TRANSPARENT)
                } else {
                    w::LoadOp::Load
                };
                (view, load, None)
            };
            let mut pass = begin_pass(encoder, target_view, load);
            if let Some([lw, lh]) = layer_size {
                pass.set_viewport(0.0, 0.0, lw as f32, lh as f32, 0.0, 1.0);
                pass.set_scissor_rect(0, 0, lw, lh);
            }
            if !range.is_empty() {
                pass.set_vertex_buffer(0, self.quads.as_ref().unwrap().slice(..));
                let mut first = range.start;
                let mut draws = 0;
                let mut draw = |start, end, lit| {
                    if start >= end {
                        return;
                    }
                    let (pipeline, binding) = if lit {
                        let p = self.accents.as_ref().unwrap();
                        (&p.pipeline, &p.bind)
                    } else {
                        (&self.pipeline, self.mask_binding.as_ref().unwrap())
                    };
                    #[cfg(feature = "viewport-3d")]
                    if let Some((index, _)) =
                        self.batch.port.filter(|(i, _)| start <= *i && *i < end)
                    {
                        if start < index {
                            pass.set_pipeline(pipeline);
                            pass.set_bind_group(0, binding, &[]);
                            pass.draw(0..6, start..index);
                            draws += 1;
                        }
                        self.port.as_ref().unwrap().composite(&mut pass, index);
                        draws += 1;
                        if index + 1 < end {
                            pass.set_pipeline(pipeline);
                            pass.set_bind_group(0, binding, &[]);
                            pass.draw(0..6, index + 1..end);
                            draws += 1;
                        }
                        return;
                    }
                    pass.set_pipeline(pipeline);
                    pass.set_bind_group(0, binding, &[]);
                    pass.draw(0..6, start..end);
                    draws += 1;
                };
                for span in &self.batch.accents {
                    if span.end <= first {
                        continue;
                    }
                    if span.start >= range.end {
                        break;
                    }
                    draw(first, span.start, false);
                    draw(first.max(span.start), span.end.min(range.end), true);
                    first = span.end;
                }
                draw(first, range.end, false);
                if self.trace {
                    eprintln!(
                        "base_pass draws={draws} accent_runs={}",
                        self.batch.accents.len()
                    );
                }
            }
        };
        if active {
            let fx = self
                .fx
                .get_or_insert_with(|| Box::new(glass::Compositor::new(&self.device, self.format)));
            fx.record(
                &self.device,
                self.masks.as_ref().unwrap(),
                &self.batch.plan,
                (texture, view),
                encoder,
                base,
                count,
                self.trace,
            );
        } else {
            base(encoder, 0..count, None);
        }
        Ok(())
    }
}
#[cfg(target_os = "linux")]
fn quad_pipeline(
    device: &w::Device,
    target: w::TextureFormat,
    source: &'static str,
    fragment: &str,
) -> w::RenderPipeline {
    let shader = device.create_shader_module(w::ShaderModuleDescriptor {
        label: Some("Lutara quads"),
        source: w::ShaderSource::Wgsl(source.into()),
    });
    device.create_render_pipeline(&w::RenderPipelineDescriptor {
        label: Some("Lutara ordered scene"),
        layout: None,
        vertex: w::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[Some(w::VertexBufferLayout {
                array_stride: QUAD_BYTES as u64,
                step_mode: w::VertexStepMode::Instance,
                attributes: &ATTRIBUTES,
            })],
        },
        fragment: Some(w::FragmentState {
            module: &shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(w::ColorTargetState {
                format: target,
                blend: Some(w::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: w::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}
#[cfg(target_os = "linux")]
fn bind(device: &w::Device, pipeline: &w::RenderPipeline, storage: &w::Buffer) -> w::BindGroup {
    device.create_bind_group(&w::BindGroupDescriptor {
        label: Some("Lutara coverage"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[w::BindGroupEntry {
            binding: 0,
            resource: storage.as_entire_binding(),
        }],
    })
}
#[cfg(target_os = "linux")]
fn begin_pass<'a>(
    encoder: &'a mut w::CommandEncoder,
    view: &w::TextureView,
    load: w::LoadOp<w::Color>,
) -> w::RenderPass<'a> {
    encoder.begin_render_pass(&w::RenderPassDescriptor {
        color_attachments: &[Some(w::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: w::Operations {
                load,
                store: w::StoreOp::Store,
            },
        })],
        ..Default::default()
    })
}

#[cfg(target_os = "linux")]
fn target_backend() -> w::Backends {
    #[cfg(target_os = "windows")]
    {
        w::Backends::DX12
    }
    #[cfg(target_os = "macos")]
    {
        w::Backends::METAL
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        w::Backends::VULKAN
    }
}

#[cfg(target_os = "linux")]
fn gpu_instance() -> w::Instance {
    let mut descriptor = w::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = target_backend();
    w::Instance::new(descriptor)
}

#[cfg(target_os = "linux")]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
fn sanitized_scale(scale: f64) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale as f32
    } else {
        1.0
    }
}

#[cfg(target_os = "linux")]
#[cfg_attr(not(feature = "window"), allow(dead_code))]
fn surface_adapter_diagnostic(instance: &w::Instance, surface_err: &str) -> String {
    match select_adapter(instance, None) {
        Ok(offscreen) => {
            let info = offscreen.get_info();
            format!(
                "{surface_err}; offscreen adapter {:?} ({:?}, {:?}) cannot present to this surface (e.g. X11/Xvfb lacking DRI3)",
                info.name, info.device_type, info.backend
            )
        }
        Err(_) => surface_err.to_string(),
    }
}

#[cfg(target_os = "linux")]
fn select_adapter(
    instance: &w::Instance,
    surface: Option<&w::Surface<'_>>,
) -> Result<w::Adapter, String> {
    wait_for(instance.request_adapter(&w::RequestAdapterOptions {
        compatible_surface: surface,
        power_preference: w::PowerPreference::LowPower,
        ..Default::default()
    }))?
    .map_err(|e| format!("no compatible Vulkan adapter: {e}"))
}

#[cfg(target_os = "linux")]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
pub(crate) fn drawable_size(width: u32, height: u32) -> bool {
    width != 0 && height != 0
}

#[cfg(target_os = "linux")]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
#[derive(Debug, PartialEq, Eq)]
enum SurfaceRepair {
    Recreate,
    Reconfigure,
}

#[cfg(target_os = "linux")]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
fn surface_repair(frame: &w::CurrentSurfaceTexture) -> Option<SurfaceRepair> {
    match frame {
        w::CurrentSurfaceTexture::Lost => Some(SurfaceRepair::Recreate),
        w::CurrentSurfaceTexture::Outdated => Some(SurfaceRepair::Reconfigure),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
fn device_loss_diagnostic(reason: w::DeviceLostReason, detail: &str) -> Option<String> {
    (reason != w::DeviceLostReason::Destroyed).then(|| format!("Vulkan device lost: {detail}"))
}

#[cfg(target_os = "linux")]
fn upload(
    device: &w::Device,
    queue: &w::Queue,
    slot: &mut Option<w::Buffer>,
    data: &[u8],
    usage: w::BufferUsages,
    skip: usize,
) -> bool {
    let bytes = data.len() as u64;
    let grow = slot.as_ref().is_none_or(|buffer| buffer.size() < bytes);
    if grow {
        *slot = Some(device.create_buffer(&w::BufferDescriptor {
            label: Some("Lutara frame data"),
            size: bytes.next_power_of_two(),
            usage: usage | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }));
    }
    queue.write_buffer(
        slot.as_ref().expect("allocated frame buffer"),
        skip as u64,
        &data[skip..],
    );
    grow
}

#[cfg(target_os = "linux")]
#[derive(Default)]
struct Batch {
    #[cfg(feature = "viewport-3d")]
    port: Option<(u32, [u32; 2])>,
    plan: glass::Plan,
    quads: Vec<u8>,
    masks: Vec<u8>,
    image_bytes: usize,
    accents: Vec<std::ops::Range<u32>>,
}

#[cfg(target_os = "linux")]
impl Batch {
    fn pack(
        &mut self,
        scene: &Scene,
        (width, height, scale): (u32, u32, f32),
    ) -> Result<usize, String> {
        self.quads.clear();
        self.plan.reset();
        #[cfg(feature = "viewport-3d")]
        {
            self.port = None;
        }
        self.accents.clear();
        // Keep RGBA at the front of the storage buffer. A text-only change
        // can then upload just the suffix. Failed packs invalidate reuse.
        let previous = std::mem::take(&mut self.image_bytes);
        let mut reusable = 0;
        let mut image_offset = 0;
        // A solid-only batch also needs a nonempty storage binding.
        self.masks.resize(scene.image_bytes() + 4, 0);
        let physical = |value: i32| (value as f32 * scale).round();
        let mut active_layer: Option<(usize, [f32; 2], [f32; 2])> = None;
        for (slot, cmd) in scene_paint(scene).iter().enumerate() {
            #[cfg(not(feature = "viewport-3d"))]
            let _ = slot;
            let (ox, oy, target_w, target_h) = match active_layer {
                Some((_, [lx, ly], [lw, lh])) => (lx, ly, lw, lh),
                None => (0.0, 0.0, width as f32, height as f32),
            };
            let ndc_x = |px: f32| 2.0 * (px - ox) / target_w - 1.0;
            let ndc_y = |py: f32| 1.0 - 2.0 * (py - oy) / target_h;
            let logical_screen = |rect: Rect| {
                let [l, t, r, b] = rect.edges();
                [
                    ndc_x(physical(l)),
                    ndc_y(physical(t)),
                    ndc_x(physical(r)),
                    ndc_y(physical(b)),
                ]
            };
            let (screen, color, uv, mask, corner) = match cmd {
                Paint::Effect {
                    bounds,
                    visible,
                    radius,
                    effect: Effect::LayerBegin(blur),
                    ..
                } => {
                    let index = (self.quads.len() / QUAD_BYTES) as u32;
                    if active_layer.is_none()
                        && let Some((job_idx, origin, size)) = self.plan.push_layer(
                            index,
                            &mut self.masks,
                            (*bounds, *visible, *radius),
                            *blur,
                            (width, height, scale),
                        )?
                    {
                        active_layer = Some((
                            job_idx,
                            [origin[0] as f32, origin[1] as f32],
                            [size[0] as f32, size[1] as f32],
                        ));
                    }
                    ([0.0; 4], Color(0, 0, 0, 0), [0.0; 4], [0; 3], [0.0; 3])
                }
                Paint::Effect {
                    effect: Effect::LayerEnd,
                    ..
                } => {
                    let index = (self.quads.len() / QUAD_BYTES) as u32;
                    if let Some((job_idx, _, _)) = active_layer.take() {
                        self.plan.close_layer(job_idx, index);
                    }
                    ([0.0; 4], Color(0, 0, 0, 0), [0.0; 4], [0; 3], [0.0; 3])
                }
                Paint::Solid(bounds, color) => {
                    (logical_screen(*bounds), *color, [0.0; 4], [0; 3], [0.0; 3])
                }
                Paint::Effect {
                    bounds,
                    visible,
                    radius,
                    color,
                    ..
                }
                | Paint::Rounded {
                    bounds,
                    visible,
                    radius,
                    color,
                } => {
                    let [l, t, r, b] = bounds.edges().map(physical);
                    let [vl, vt, vr, vb] = visible.edges().map(physical);
                    let hx = (r - l) * 0.5;
                    let hy = (b - t) * 0.5;
                    let cx = r - hx;
                    let cy = b - hy;
                    let uv = [vl - cx, vt - cy, vr - cx, vb - cy];
                    let radius_input = radius;
                    let radius = (f32::from(*radius) * scale).min(hx).min(hy);
                    // Analytic effects reuse the mask words of untextured quads.
                    let params = if let Paint::Effect { effect, .. } = cmd {
                        match effect {
                            Effect::Accent(f) => {
                                let index = (self.quads.len() / QUAD_BYTES) as u32;
                                if let Some(last) = self.accents.last_mut()
                                    && last.end == index
                                {
                                    last.end += 1;
                                } else {
                                    self.accents.push(index..index + 1);
                                }
                                accent::pack(&mut self.masks, f, scale, cx - ox, cy - oy)?
                            }
                            Effect::Backdrop(blur, optics) => {
                                if active_layer.is_none() {
                                    self.plan.push(
                                        (self.quads.len() / QUAD_BYTES) as u32,
                                        &mut self.masks,
                                        (*bounds, *visible, *radius_input),
                                        (*blur, *optics),
                                        (width, height, scale),
                                    )?;
                                }
                                // Keep one quad per command for motion indexing and tint fallback.
                                [0; 3]
                            }
                            Effect::Ramp(g) => {
                                let stops = gradient_stops(g);
                                let offset = (self.masks.len() / 4) as u32;
                                if self.masks.len() + 12 + stops.len() * 8 > MAX_UPLOAD {
                                    return Err("gradient exceeds scene upload budget".into());
                                }
                                for v in
                                    [(cx - ox).to_bits(), (cy - oy).to_bits(), stops.len() as u32]
                                {
                                    self.masks.extend_from_slice(&v.to_le_bytes());
                                }
                                for &(p, Color(r, g, b, a)) in stops {
                                    self.masks.extend_from_slice(&u32::from(p).to_le_bytes());
                                    self.masks.extend_from_slice(&[r, g, b, a]);
                                }
                                [offset, 0, 5 + gradient_kind(g) as u32]
                            }
                            Effect::Shadow(blur) => [(f32::from(*blur) * scale).to_bits(), 0, 4],
                            Effect::Gradient(g) => {
                                let (kind, Color(r, g, b, a)) = match *g {
                                    Gradient::Horizontal(_, c) => (1, c),
                                    Gradient::Vertical(_, c) => (2, c),
                                    Gradient::Radial(_, c) => (3, c),
                                };
                                [u32::from_le_bytes([r, g, b, a]), 0, kind]
                            }
                            Effect::LayerBegin(_) | Effect::LayerEnd => unreachable!(),
                        }
                    } else {
                        [0; 3]
                    };
                    (
                        [ndc_x(vl), ndc_y(vt), ndc_x(vr), ndc_y(vb)],
                        *color,
                        uv,
                        params,
                        [hx, hy, radius],
                    )
                }
                Paint::Image {
                    bounds,
                    visible,
                    image,
                } => {
                    let end = image_offset + image.byte_len();
                    let slot = &mut self.masks[image_offset..end];
                    let pixels = image_pixels(image);
                    if reusable == image_offset && end <= previous && slot == pixels {
                        reusable = end;
                    } else {
                        slot.copy_from_slice(pixels);
                    }
                    let (img_width, img_height) = image.dimensions();
                    let mask = [image_offset as u32, img_width, img_height];
                    image_offset = end;
                    (
                        logical_screen(*visible),
                        Color::rgb(255, 255, 255),
                        source_rect(*visible, *bounds),
                        mask,
                        [0.0, 0.0, -1.0],
                    )
                }
                Paint::Mask {
                    bounds,
                    clip,
                    scale: mask_scale,
                    color,
                    coverage,
                } => {
                    let native = (*mask_scale - 1.0).abs() > f32::EPSILON;
                    let (visible, screen) = if native {
                        let [cl, ct, cr, cb] = clip
                            .edges()
                            .map(|e| (e as f32 * *mask_scale).round() as i32);
                        let phys_clip = lutara_core::internal::rect_from_edges(cl, ct, cr, cb);
                        let Some(visible) = bounds.intersect(phys_clip) else {
                            continue;
                        };
                        let ratio = scale / *mask_scale;
                        let [vl, vt, vr, vb] = visible.edges().map(|e| {
                            if (ratio - 1.0).abs() <= 1e-4 {
                                e as f32
                            } else {
                                (e as f32 * ratio).round()
                            }
                        });
                        (visible, [ndc_x(vl), ndc_y(vt), ndc_x(vr), ndc_y(vb)])
                    } else {
                        let Some(visible) = bounds.intersect(*clip) else {
                            continue;
                        };
                        (visible, logical_screen(visible))
                    };
                    let padded = coverage.len().next_multiple_of(4);
                    let offset = self.masks.len();
                    if offset + padded > MAX_UPLOAD {
                        return Err(
                            "scene exceeds 4 MiB combined glyph and image upload budget".into()
                        );
                    }
                    self.masks.extend_from_slice(coverage);
                    self.masks.resize(offset + padded, 0);
                    let uv = source_rect(visible, *bounds);
                    let [bl, bt, br, bb] = bounds.edges();
                    let mask = [offset as u32, (br - bl) as u32, (bb - bt) as u32];
                    (screen, *color, uv, mask, [0.0; 3])
                }
            };
            #[cfg(feature = "viewport-3d")]
            let uv = if let Some(p) = scene.placement().filter(|p| p.index == slot) {
                let [l, t, r, b] = p.bounds.edges().map(physical);
                let size = [(r - l) as u32, (b - t) as u32];
                if size.iter().any(|n| *n > 2048) {
                    return Err("viewport exceeds 2048 physical pixels per side".into());
                }
                if !size.contains(&0) {
                    self.port = Some(((self.quads.len() / QUAD_BYTES) as u32, size));
                    let Paint::Solid(visible, _) = cmd else {
                        return Err("invalid viewport slot".into());
                    };
                    let [x, y, u, v] = visible.edges().map(physical);
                    [x - l, y - t, u - l, v - t]
                } else {
                    uv
                }
            } else {
                uv
            };
            if self.quads.len() + QUAD_BYTES > MAX_UPLOAD {
                return Err("scene exceeds 4 MiB quad upload budget".into());
            }
            for value in screen.into_iter().chain(uv) {
                self.quads.extend_from_slice(&value.to_le_bytes());
            }
            let Color(r, g, b, a) = color;
            self.quads.extend_from_slice(&[r, g, b, a]);
            for value in mask {
                self.quads.extend_from_slice(&value.to_le_bytes());
            }
            for value in corner {
                self.quads.extend_from_slice(&value.to_le_bytes());
            }
        }
        self.image_bytes = image_offset;
        Ok(reusable)
    }
}

#[cfg(target_os = "linux")]
fn source_rect(visible: Rect, bounds: Rect) -> [f32; 4] {
    let [vl, vt, vr, vb] = visible.edges();
    let [bl, bt, _, _] = bounds.edges();
    [
        (vl - bl) as f32,
        (vt - bt) as f32,
        (vr - bl) as f32,
        (vb - bt) as f32,
    ]
}

#[cfg(target_os = "linux")]
/// Wait for bounded adapter and pipeline initialization.
fn wait_for<F: Future>(future: F) -> Result<F::Output, String> {
    struct Notify(thread::Thread);
    impl Wake for Notify {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(Notify(thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(result) => return Ok(result),
            Poll::Pending => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err("timed out initializing Vulkan renderer".into());
                }
                thread::park_timeout(remaining);
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn image_prefix_reuses_storage_until_replaced_or_removed() {
        let area = Rect::new(0, 0, 2, 1);
        let frame = |red| {
            let mut scene = Scene::default();
            let image =
                lutara_core::RgbaImage::new(2, 1, &[red, 0, 0, 255, 0, 20, 0, 128]).unwrap();
            lutara_core::internal::scene_mask(
                &mut scene,
                area,
                area,
                Color::rgb(1, 2, 3),
                [20, 30].into(),
            );
            scene.image(0, 0, area, &image).unwrap();
            scene
        };
        let mut batch = Batch::default();
        let size = (2, 1, 1.0);
        assert_eq!(batch.pack(&frame(200), size).unwrap(), 0);
        let ptr = batch.masks.as_ptr();
        assert_eq!(batch.pack(&frame(200), size).unwrap(), 8);
        assert_eq!(batch.pack(&frame(100), size).unwrap(), 0);
        assert_eq!(batch.masks[0], 100);
        assert_eq!(batch.masks.as_ptr(), ptr);
        assert_eq!(batch.pack(&Scene::default(), size).unwrap(), 0);
        assert_eq!(batch.image_bytes, 0);
        assert_eq!(batch.pack(&frame(100), size).unwrap(), 0);
    }

    #[test]
    fn simulated_surface_and_device_status_policies() {
        assert!(!drawable_size(0, 280));
        assert!(!drawable_size(440, 0));
        assert!(drawable_size(440, 280));
        assert_eq!(
            surface_repair(&w::CurrentSurfaceTexture::Lost),
            Some(SurfaceRepair::Recreate)
        );
        assert_eq!(
            surface_repair(&w::CurrentSurfaceTexture::Outdated),
            Some(SurfaceRepair::Reconfigure)
        );
        assert_eq!(surface_repair(&w::CurrentSurfaceTexture::Occluded), None);
        assert_eq!(surface_repair(&w::CurrentSurfaceTexture::Timeout), None);
        assert_eq!(
            device_loss_diagnostic(w::DeviceLostReason::Unknown, "simulated failure").as_deref(),
            Some("Vulkan device lost: simulated failure")
        );
        assert_eq!(
            device_loss_diagnostic(w::DeviceLostReason::Destroyed, "shutdown"),
            None
        );
        assert_eq!(sanitized_scale(2.0), 2.0);
        assert_eq!(sanitized_scale(0.0), 1.0);
        assert_eq!(sanitized_scale(-1.5), 1.0);
        assert_eq!(sanitized_scale(f64::NAN), 1.0);
        assert_eq!(sanitized_scale(f64::INFINITY), 1.0);
        assert_eq!(target_backend(), w::Backends::VULKAN);
    }
}
