//! Vulkan presentation and shared ordered quad rendering.
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

use wgpu as w;
use winit::window::Window;

use crate::scene::Paint;
use crate::{Color, Rect, Scene};

const QUAD_BYTES: usize = 60;
const MAX_UPLOAD: usize = 4 * 1024 * 1024;
const ATTRIBUTES: [w::VertexAttribute; 5] = w::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Unorm8x4, 3 => Uint32x3, 4 => Float32x3];

#[cfg(test)]
mod offscreen;

pub(crate) struct Renderer {
    surface: w::Surface<'static>,
    instance: w::Instance,
    config: w::SurfaceConfiguration,
    target: w::TextureFormat,
    configured: bool,
    scene: SceneRenderer,
}

struct SceneRenderer {
    device: w::Device,
    queue: w::Queue,
    pipeline: w::RenderPipeline,
    quads: Option<w::Buffer>,
    masks: Option<w::Buffer>,
    mask_binding: Option<w::BindGroup>,
    batch: Batch,
    uploaded_viewport: Option<(u32, u32, f32)>,
    trace: bool,
}

impl Renderer {
    pub(crate) fn new(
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

    pub(crate) fn scene_changed(&mut self) {
        self.scene.uploaded_viewport = None;
    }
    pub(crate) fn motion_changed(&mut self, scene: &Scene) {
        self.scene.update_colors(scene);
    }

    pub(crate) fn surface_suspended(&mut self) {
        self.configured = false;
    }

    /// Returns whether commands were submitted and a texture was sent to presentation.
    pub(crate) fn draw(&mut self, window: &Arc<Window>, scene: &Scene) -> Result<bool, String> {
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
        self.scene.record(scene, viewport, &view, &mut encoder)?;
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
        let shader = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Lutara quads"),
            source: w::ShaderSource::Wgsl(include_str!("quad.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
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
                entry_point: Some("fs"),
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
        });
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
            quads: None,
            masks: None,
            mask_binding: None,
            batch: Batch::default(),
            uploaded_viewport: None,
            trace,
        })
    }

    /// One packed quad per admitted command. Only a color changes during motion.
    fn update_colors(&mut self, scene: &Scene) -> usize {
        if self.uploaded_viewport.is_none()
            || self.batch.quads.len() != scene.paint.len() * QUAD_BYTES
        {
            self.uploaded_viewport = None;
            return 0;
        }
        let data = &mut self.batch.quads;
        let mut first = data.len();
        let mut end = 0;
        for &(_, index, _) in &scene.motion {
            let Color(r, g, b, a) = match scene.paint[index] {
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
        if first >= end {
            return 0;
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
        end - first
    }

    fn record(
        &mut self,
        scene: &Scene,
        viewport: (u32, u32, f32),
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
                if upload(
                    &self.device,
                    &self.queue,
                    &mut self.masks,
                    &self.batch.masks,
                    w::BufferUsages::STORAGE,
                    skip,
                ) {
                    allocations += 1;
                    self.mask_binding = Some(
                        self.device.create_bind_group(&w::BindGroupDescriptor {
                            label: Some("Lutara coverage"),
                            layout: &self.pipeline.get_bind_group_layout(0),
                            entries: &[w::BindGroupEntry {
                                binding: 0,
                                resource: self
                                    .masks
                                    .as_ref()
                                    .expect("uploaded masks")
                                    .as_entire_binding(),
                            }],
                        }),
                    );
                }
                uploaded = self.batch.quads.len() + self.batch.masks.len() - skip;
                uploaded_images = self.batch.image_bytes.saturating_sub(skip);
            }
            self.uploaded_viewport = Some(viewport);
        }
        if self.trace {
            eprintln!(
                "resources repack={rebuilt} upload_bytes={uploaded} new_buffers={allocations} quads={} mask_bytes={} staging_capacity_bytes={} buffer_bytes={} pipelines=1 owned_textures=0 frame_bytes={} image_bytes={} image_upload_bytes={uploaded_images}",
                self.batch.quads.len() / QUAD_BYTES,
                self.batch
                    .masks
                    .len()
                    .saturating_sub(4 + self.batch.image_bytes),
                self.batch.quads.capacity() + self.batch.masks.capacity(),
                self.quads.as_ref().map_or(0, w::Buffer::size)
                    + self.masks.as_ref().map_or(0, w::Buffer::size),
                u64::from(width) * u64::from(height) * 4,
                self.batch.image_bytes,
            );
        }
        {
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                color_attachments: &[Some(w::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: w::Operations {
                        load: w::LoadOp::Clear(w::Color::BLACK),
                        store: w::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if !self.batch.quads.is_empty() {
                pass.set_pipeline(&self.pipeline);
                pass.set_vertex_buffer(0, self.quads.as_ref().expect("uploaded quads").slice(..));
                pass.set_bind_group(0, self.mask_binding.as_ref().expect("mask binding"), &[]);
                pass.draw(0..6, 0..(self.batch.quads.len() / QUAD_BYTES) as u32);
            }
        }
        Ok(())
    }
}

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

fn gpu_instance() -> w::Instance {
    let mut descriptor = w::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = target_backend();
    w::Instance::new(descriptor)
}

fn sanitized_scale(scale: f64) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale as f32
    } else {
        1.0
    }
}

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

pub(crate) fn drawable_size(width: u32, height: u32) -> bool {
    width != 0 && height != 0
}

#[derive(Debug, PartialEq, Eq)]
enum SurfaceRepair {
    Recreate,
    Reconfigure,
}

fn surface_repair(frame: &w::CurrentSurfaceTexture) -> Option<SurfaceRepair> {
    match frame {
        w::CurrentSurfaceTexture::Lost => Some(SurfaceRepair::Recreate),
        w::CurrentSurfaceTexture::Outdated => Some(SurfaceRepair::Reconfigure),
        _ => None,
    }
}

fn device_loss_diagnostic(reason: w::DeviceLostReason, detail: &str) -> Option<String> {
    (reason != w::DeviceLostReason::Destroyed).then(|| format!("Vulkan device lost: {detail}"))
}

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

#[derive(Default)]
struct Batch {
    quads: Vec<u8>,
    masks: Vec<u8>,
    image_bytes: usize,
}

impl Batch {
    fn pack(
        &mut self,
        scene: &Scene,
        (width, height, scale): (u32, u32, f32),
    ) -> Result<usize, String> {
        self.quads.clear();
        // Keep RGBA at the front of the storage buffer. A text-only change
        // can then upload just the suffix. Failed packs invalidate reuse.
        let previous = std::mem::take(&mut self.image_bytes);
        let mut reusable = 0;
        let mut image_offset = 0;
        // A solid-only batch also needs a nonempty storage binding.
        self.masks.resize(scene.image_bytes() + 4, 0);
        let physical = |value: i32| (value as f32 * scale).round();
        let x = |x: i32| 2.0 * physical(x) / width as f32 - 1.0;
        let y = |y: i32| 1.0 - 2.0 * physical(y) / height as f32;
        for cmd in &scene.paint {
            let (visible, color, uv, mask, corner) = match cmd {
                Paint::Solid(bounds, color) => (*bounds, *color, [0.0; 4], [0; 3], [0.0; 3]),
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
                    let radius = (f32::from(*radius) * scale).min(hx).min(hy);
                    // Analytic effects reuse the mask words of untextured quads.
                    let params = if let Paint::Effect { effect, .. } = cmd {
                        use crate::{Gradient, scene::Effect};
                        match effect {
                            Effect::Shadow(blur) => [(f32::from(*blur) * scale).to_bits(), 0, 4],
                            Effect::Gradient(g) => {
                                let (kind, Color(r, g, b, a)) = match *g {
                                    Gradient::Horizontal(_, c) => (1, c),
                                    Gradient::Vertical(_, c) => (2, c),
                                    Gradient::Radial(_, c) => (3, c),
                                };
                                [u32::from_le_bytes([r, g, b, a]), 0, kind]
                            }
                        }
                    } else {
                        [0; 3]
                    };
                    (*visible, *color, uv, params, [hx, hy, radius])
                }
                Paint::Image {
                    bounds,
                    visible,
                    image,
                } => {
                    let end = image_offset + image.byte_len();
                    let slot = &mut self.masks[image_offset..end];
                    if reusable == image_offset && end <= previous && slot == image.pixels.as_ref()
                    {
                        reusable = end;
                    } else {
                        slot.copy_from_slice(&image.pixels);
                    }
                    let mask = [image_offset as u32, image.width, image.height];
                    image_offset = end;
                    (
                        *visible,
                        Color::rgb(255, 255, 255),
                        source_rect(*visible, *bounds),
                        mask,
                        [0.0, 0.0, -1.0],
                    )
                }
                Paint::Mask {
                    bounds,
                    clip,
                    color,
                    coverage,
                } => {
                    let Some(visible) = bounds.intersect(*clip) else {
                        continue;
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
                    let mask = [
                        offset as u32,
                        (bounds.right - bounds.left) as u32,
                        (bounds.bottom - bounds.top) as u32,
                    ];
                    (visible, *color, uv, mask, [0.0; 3])
                }
            };
            if self.quads.len() + QUAD_BYTES > MAX_UPLOAD {
                return Err("scene exceeds 4 MiB quad upload budget".into());
            }
            let Rect {
                left,
                top,
                right,
                bottom,
            } = visible;
            for value in [x(left), y(top), x(right), y(bottom)].into_iter().chain(uv) {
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

fn source_rect(visible: Rect, bounds: Rect) -> [f32; 4] {
    [
        (visible.left - bounds.left) as f32,
        (visible.top - bounds.top) as f32,
        (visible.right - bounds.left) as f32,
        (visible.bottom - bounds.top) as f32,
    ]
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_prefix_reuses_storage_until_replaced_or_removed() {
        let area = Rect::new(0, 0, 2, 1);
        let frame = |red| {
            let mut scene = Scene::default();
            let image = crate::RgbaImage::new(2, 1, &[red, 0, 0, 255, 0, 20, 0, 128]).unwrap();
            scene.mask(area, area, Color::rgb(1, 2, 3), [20, 30].into());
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
