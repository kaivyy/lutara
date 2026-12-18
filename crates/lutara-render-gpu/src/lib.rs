//! GPU presentation (Linux Vulkan & Windows DX12) and shared ordered quad rendering.
#![forbid(unsafe_code)]

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
compile_error!(
    "lutara-render-gpu is currently supported on Linux (Vulkan) and Windows (DX12) only."
);

#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::future::Future;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::pin::pin;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::sync::Arc;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::task::{Context, Poll, Wake, Waker};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::thread;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::time::{Duration, Instant};

#[cfg(any(target_os = "linux", target_os = "windows"))]
use lutara_core::internal::{
    Effect, Paint, gradient_kind, gradient_stops, image_pixels, scene_motion, scene_paint,
};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use lutara_core::{Color, Gradient, Rect, Scene};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use wgpu as w;
#[cfg(all(any(target_os = "linux", target_os = "windows"), feature = "window"))]
use winit::window::Window;

#[cfg(any(target_os = "linux", target_os = "windows"))]
mod accent;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod custom;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod glass;
#[cfg(all(
    any(target_os = "linux", target_os = "windows"),
    feature = "viewport-3d"
))]
mod viewport;
#[cfg(any(target_os = "linux", target_os = "windows"))]
const QUAD_BYTES: usize = 60;
#[cfg(any(target_os = "linux", target_os = "windows"))]
const MAX_UPLOAD: usize = 4 * 1024 * 1024;
#[cfg(any(target_os = "linux", target_os = "windows"))]
const ATTRIBUTES: [w::VertexAttribute; 5] = w::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Unorm8x4, 3 => Uint32x3, 4 => Float32x3];
#[cfg(any(target_os = "linux", target_os = "windows"))]
const BACKEND_NAME: &str = if cfg!(target_os = "windows") {
    "DX12"
} else {
    "Vulkan"
};

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub const DEFAULT_DEVICE_BLOCK_MIN_BYTES: u64 = 4 * 1024 * 1024;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub const DEFAULT_DEVICE_BLOCK_MAX_BYTES: u64 = 8 * 1024 * 1024;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub const DEFAULT_MAX_NON_SAMPLER_BINDINGS: u32 = 16_384;

/// Effective startup GPU suballocation and descriptor-limit policy passed to `request_device`.
#[cfg(any(target_os = "linux", target_os = "windows"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)]
#[non_exhaustive]
pub struct DevicePolicyInfo {
    pub policy_id: &'static str,
    pub constructor_path: &'static str,
    pub block_min_bytes: u64,
    pub block_max_bytes: u64,
    pub max_non_sampler_bindings_cap: u32,
    pub effective_max_non_sampler_bindings: u32,
}

/// Compact summary of `wgpu::Device::generate_allocator_report()`.
#[cfg(any(target_os = "linux", target_os = "windows"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)]
#[non_exhaustive]
pub struct AllocatorReportSummary {
    pub total_allocated_bytes: u64,
    pub total_reserved_bytes: u64,
    pub blocks: usize,
    pub allocations: usize,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn build_device_policy(
    adapter_max_non_sampler_bindings: u32,
    constructor_path: &'static str,
) -> DevicePolicyInfo {
    DevicePolicyInfo {
        policy_id: "m3_16k",
        constructor_path,
        block_min_bytes: DEFAULT_DEVICE_BLOCK_MIN_BYTES,
        block_max_bytes: DEFAULT_DEVICE_BLOCK_MAX_BYTES,
        max_non_sampler_bindings_cap: DEFAULT_MAX_NON_SAMPLER_BINDINGS,
        effective_max_non_sampler_bindings: DEFAULT_MAX_NON_SAMPLER_BINDINGS
            .min(adapter_max_non_sampler_bindings),
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn device_descriptor_for_policy(
    label: &'static str,
    policy: &DevicePolicyInfo,
) -> w::DeviceDescriptor<'static> {
    w::DeviceDescriptor {
        label: Some(label),
        memory_hints: w::MemoryHints::Manual {
            suballocated_device_memory_block_size: policy.block_min_bytes..policy.block_max_bytes,
        },
        required_limits: w::Limits {
            max_non_sampler_bindings: policy.effective_max_non_sampler_bindings,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn allocator_report_summary(device: &w::Device) -> Option<AllocatorReportSummary> {
    device
        .generate_allocator_report()
        .map(|r| AllocatorReportSummary {
            total_allocated_bytes: r.total_allocated_bytes,
            total_reserved_bytes: r.total_reserved_bytes,
            blocks: r.blocks.len(),
            allocations: r.allocations.len(),
        })
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[doc(hidden)]
pub mod offscreen;

/// Shared GPU device/queue context allowing up to 16 native windows to present
/// independent `wgpu::Surface` instances without duplicating device creation.
#[cfg(all(any(target_os = "linux", target_os = "windows"), feature = "window"))]
#[derive(Clone)]
pub struct SharedGpuContext {
    instance: w::Instance,
    adapter: w::Adapter,
    device: w::Device,
    queue: w::Queue,
    policy: DevicePolicyInfo,
}

#[cfg(all(any(target_os = "linux", target_os = "windows"), feature = "window"))]
impl SharedGpuContext {
    pub fn new(
        compatible_window: Arc<Window>,
        report_loss: impl Fn(String) + Send + 'static,
        trace: bool,
    ) -> Result<(Self, Renderer), String> {
        let instance = gpu_instance();
        let surface = instance
            .create_surface(compatible_window)
            .map_err(|e| format!("create {BACKEND_NAME} surface: {e}"))?;
        let adapter = select_adapter(&instance, Some(&surface))
            .map_err(|err| surface_adapter_diagnostic(&instance, &err))?;
        let label = if cfg!(target_os = "windows") {
            "Lutara Shared DX12"
        } else {
            "Lutara Shared Vulkan"
        };
        let policy = build_device_policy(
            adapter.limits().max_non_sampler_bindings,
            "SharedGpuContext::new",
        );
        let descriptor = device_descriptor_for_policy(label, &policy);
        let (device, queue) = wait_for(adapter.request_device(&descriptor))?
            .map_err(|e| format!("request shared {BACKEND_NAME} device: {e}"))?;
        device.set_device_lost_callback(move |reason, detail| {
            if let Some(message) = device_loss_diagnostic(reason, &detail) {
                report_loss(message);
            }
        });
        let ctx = Self {
            instance,
            adapter,
            device,
            queue,
            policy,
        };
        let renderer = Renderer::from_shared_surface(&ctx, surface, trace)?;
        Ok((ctx, renderer))
    }

    pub fn capabilities(&self) -> lutara_core::SurfaceCapabilities {
        lutara_core::SurfaceCapabilities::gpu_srgb(self.device.limits().max_texture_dimension_2d)
    }

    #[doc(hidden)]
    pub fn device_policy(&self) -> DevicePolicyInfo {
        self.policy
    }

    #[doc(hidden)]
    pub fn allocator_report_summary(&self) -> Option<AllocatorReportSummary> {
        allocator_report_summary(&self.device)
    }
}

#[cfg(all(any(target_os = "linux", target_os = "windows"), feature = "window"))]
pub struct Renderer {
    surface: w::Surface<'static>,
    instance: w::Instance,
    config: w::SurfaceConfiguration,
    target: w::TextureFormat,
    configured: bool,
    scene: SceneRenderer,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
struct SceneRenderer {
    #[cfg(feature = "viewport-3d")]
    ports: Vec<viewport::Renderer>,
    device: w::Device,
    queue: w::Queue,
    policy: DevicePolicyInfo,
    pipeline: w::RenderPipeline,
    format: w::TextureFormat,
    fx: Option<Box<glass::Compositor>>,
    accents: Option<Box<accent::Pipeline>>,
    custom: Option<Box<custom::CustomCache>>,
    external: Option<Box<custom::ExternalCompositor>>,
    quads: Option<w::Buffer>,
    masks: Option<w::Buffer>,
    mask_binding: Option<w::BindGroup>,
    batch: Batch,
    uploaded_viewport: Option<(u32, u32, f32)>,
    trace: bool,
}

#[cfg(all(any(target_os = "linux", target_os = "windows"), feature = "window"))]
impl Renderer {
    pub fn new(
        window: Arc<Window>,
        report_loss: impl Fn(String) + Send + 'static,
        trace: bool,
    ) -> Result<Self, String> {
        let instance = gpu_instance();
        let surface = instance
            .create_surface(window)
            .map_err(|e| format!("create {BACKEND_NAME} surface: {e}"))?;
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

    pub fn from_shared(
        ctx: &SharedGpuContext,
        window: Arc<Window>,
        trace: bool,
    ) -> Result<Self, String> {
        let surface = ctx
            .instance
            .create_surface(window)
            .map_err(|e| format!("create shared {BACKEND_NAME} surface: {e}"))?;
        Self::from_shared_surface(ctx, surface, trace)
    }

    fn from_shared_surface(
        ctx: &SharedGpuContext,
        surface: w::Surface<'static>,
        trace: bool,
    ) -> Result<Self, String> {
        let caps = surface.get_capabilities(&ctx.adapter);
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
            .get_default_config(&ctx.adapter, 1, 1)
            .ok_or("shared adapter cannot present to window surface")?;
        config.format = format;
        if caps.usages.contains(w::TextureUsages::COPY_SRC) {
            config.usage |= w::TextureUsages::COPY_SRC;
        }
        config.present_mode = w::PresentMode::Fifo;
        if caps.alpha_modes.contains(&w::CompositeAlphaMode::Opaque) {
            config.alpha_mode = w::CompositeAlphaMode::Opaque;
        }
        if target != format {
            config.view_formats.push(target);
        }
        let scene = SceneRenderer::from_device(
            &ctx.adapter,
            ctx.device.clone(),
            ctx.queue.clone(),
            ctx.policy,
            target,
            trace,
        )?;
        Ok(Self {
            surface,
            instance: ctx.instance.clone(),
            config,
            target,
            configured: false,
            scene,
        })
    }

    pub fn capabilities(&self) -> lutara_core::SurfaceCapabilities {
        self.scene.capabilities()
    }

    #[doc(hidden)]
    pub fn device_policy(&self) -> DevicePolicyInfo {
        self.scene.policy
    }

    #[doc(hidden)]
    pub fn allocator_report_summary(&self) -> Option<AllocatorReportSummary> {
        self.scene.allocator_report_summary()
    }

    pub fn register_external_rgba(
        &mut self,
        id: u64,
        revision: u64,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        self.scene
            .register_external_rgba(id, revision, width, height, rgba)
    }

    pub fn unregister_external(&mut self, id: u64) {
        self.scene.unregister_external(id);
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
            self.scene.ports.clear();
        }
        self.scene.fx = None;
        self.scene.accents = None;
        self.scene.custom = None;
        self.scene.external = None;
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
                    .map_err(|e| format!("recreate {BACKEND_NAME} surface: {e}"))?;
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
                    "could not acquire {BACKEND_NAME} surface after recovery: {other:?}"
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

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl SceneRenderer {
    fn new(
        adapter: &w::Adapter,
        target: w::TextureFormat,
        report_loss: impl Fn(String) + Send + 'static,
        trace: bool,
    ) -> Result<Self, String> {
        let label = if cfg!(target_os = "windows") {
            "Lutara DX12"
        } else {
            "Lutara Vulkan"
        };
        let policy = build_device_policy(
            adapter.limits().max_non_sampler_bindings,
            "SceneRenderer::new",
        );
        let descriptor = device_descriptor_for_policy(label, &policy);
        let (device, queue) = wait_for(adapter.request_device(&descriptor))?
            .map_err(|e| format!("request {BACKEND_NAME} device: {e}"))?;
        device.set_device_lost_callback(move |reason, detail| {
            if let Some(message) = device_loss_diagnostic(reason, &detail) {
                report_loss(message);
            }
        });
        Self::from_device(adapter, device, queue, policy, target, trace)
    }

    fn from_device(
        adapter: &w::Adapter,
        device: w::Device,
        queue: w::Queue,
        policy: DevicePolicyInfo,
        target: w::TextureFormat,
        trace: bool,
    ) -> Result<Self, String> {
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
            policy,
            pipeline,
            format: target,
            #[cfg(feature = "viewport-3d")]
            ports: Vec::new(),
            fx: None,
            accents: None,
            custom: None,
            external: None,
            quads: None,
            masks: None,
            mask_binding: None,
            batch: Batch::default(),
            uploaded_viewport: None,
            trace,
        })
    }

    fn capabilities(&self) -> lutara_core::SurfaceCapabilities {
        lutara_core::SurfaceCapabilities::gpu_srgb(self.device.limits().max_texture_dimension_2d)
    }

    fn allocator_report_summary(&self) -> Option<AllocatorReportSummary> {
        allocator_report_summary(&self.device)
    }

    fn register_external_rgba(
        &mut self,
        id: u64,
        revision: u64,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        let ext = self.external.get_or_insert_with(|| {
            Box::new(custom::ExternalCompositor::new(&self.device, self.format))
        });
        ext.register_rgba(&self.device, &self.queue, id, revision, width, height, rgba)
    }

    #[cfg_attr(not(feature = "window"), allow(dead_code))]
    fn unregister_external(&mut self, id: u64) {
        if let Some(ext) = &mut self.external {
            ext.unregister(id);
        }
    }

    fn register_external_texture_view(
        &mut self,
        id: u64,
        revision: u64,
        view: Arc<w::TextureView>,
    ) {
        let ext = self.external.get_or_insert_with(|| {
            Box::new(custom::ExternalCompositor::new(&self.device, self.format))
        });
        ext.register_texture_view(&self.device, id, revision, view);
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
                Paint::Mask {
                    color,
                    ref coverage,
                    ..
                } => {
                    let word = index * QUAD_BYTES + 36;
                    let offset =
                        u32::from_le_bytes(data[word..word + 4].try_into().unwrap()) as usize;
                    let mask_w =
                        u32::from_le_bytes(data[word + 4..word + 8].try_into().unwrap()) as usize;
                    let mask_h =
                        u32::from_le_bytes(data[word + 8..word + 12].try_into().unwrap()) as usize;
                    let padded = coverage.len().next_multiple_of(4);
                    if mask_w.saturating_mul(mask_h) == coverage.len()
                        && offset.is_multiple_of(4)
                        && offset + padded <= self.batch.masks.len()
                        && let Some(masks_buf) = self.masks.as_ref()
                    {
                        let packed = &mut self.batch.masks[offset..offset + padded];
                        let (previous, padding) = packed.split_at_mut(coverage.len());
                        if previous != coverage.as_ref() {
                            previous.copy_from_slice(coverage);
                            padding.fill(0);
                            self.queue.write_buffer(masks_buf, offset as u64, packed);
                            extra += padded;
                        }
                        color
                    } else {
                        self.uploaded_viewport = None;
                        return 0;
                    }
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
            {
                let needed = self.batch.ports.len();
                if needed == 0 {
                    self.ports.clear();
                } else {
                    let placements = scene.placements();
                    let mut scratch = 0;
                    let bytes: u64 = self
                        .batch
                        .ports
                        .iter()
                        .map(|&(_, i, size)| {
                            let mesh = &placements[i].view.mesh;
                            // One packing vector is live at a time across all viewport uploads.
                            scratch = scratch.max(viewport::Renderer::packing_bytes(mesh));
                            viewport::Renderer::required(mesh, size)
                        })
                        .sum();
                    if bytes + scratch as u64 > 40 * 1024 * 1024 {
                        return Err(
                            "combined physical viewport targets and buffers exceed 40 MiB".into(),
                        );
                    }
                    self.ports.truncate(needed);
                    for (port, &(_, i, size)) in self.ports.iter_mut().zip(&self.batch.ports) {
                        port.trim(&placements[i].view.mesh, size);
                    }
                    while self.ports.len() < needed {
                        self.ports
                            .push(viewport::Renderer::new(&self.device, self.format));
                    }
                    for (slot_idx, &(_, placement_idx, size)) in self.batch.ports.iter().enumerate()
                    {
                        let p = &placements[placement_idx];
                        let port = &mut self.ports[slot_idx];
                        let before = port.stats;
                        port.prepare(&self.device, &self.queue, encoder, &p.view, size);
                        uploaded += (port.stats.mesh_upload - before.mesh_upload
                            + port.stats.uniform_upload
                            - before.uniform_upload) as usize;
                    }
                }
            }
            if !self.batch.customs.is_empty() {
                let cache = self.custom.get_or_insert_with(|| {
                    Box::new(custom::CustomCache::new(&self.device, self.format))
                });
                for slot in &self.batch.customs {
                    cache.ensure_pipeline(&self.device, &slot.material);
                }
            }
            if !self.batch.externals.is_empty() && self.external.is_none() {
                self.external = Some(Box::new(custom::ExternalCompositor::new(
                    &self.device,
                    self.format,
                )));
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
            let port_count = self.ports.len();
            #[cfg(not(feature = "viewport-3d"))]
            let port_count = 0;
            let custom_pipes = self.custom.as_ref().map_or(0, |c| c.pipeline_count());
            let ext_pipes = usize::from(self.external.is_some());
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
                    + port_count * 4
                    + custom_pipes
                    + ext_pipes,
                (if active { 2 } else { 0 }) + port_count * 2,
                u64::from(width) * u64::from(height) * 4,
                self.batch.image_bytes,
            );
        }
        let count = (self.batch.quads.len() / QUAD_BYTES) as u32;
        let device = &self.device;
        let queue = &self.queue;
        let base_pipeline = &self.pipeline;
        let quads_buf = self.quads.as_ref();
        let mask_binding = self.mask_binding.as_ref();
        let accents_pipe = self.accents.as_deref();
        #[cfg(feature = "viewport-3d")]
        let ports_slice = &self.ports;
        let batch = &self.batch;
        let trace = self.trace;
        let mut uniform_upload = 0;
        let mut custom_cache = self.custom.as_deref_mut();
        let mut external_comp = self.external.as_deref_mut();

        let mut base = |encoder: &mut w::CommandEncoder,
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
                pass.set_vertex_buffer(0, quads_buf.unwrap().slice(..));
                let mut first = range.start;
                let mut draws = 0;
                let mut draw_chunk =
                    |pass: &mut w::RenderPass<'_>, start: u32, end: u32, lit: bool| {
                        if start >= end {
                            return;
                        }
                        let (pipeline, binding) = if lit {
                            let p = accents_pipe.unwrap();
                            (&p.pipeline, &p.bind)
                        } else {
                            (base_pipeline, mask_binding.unwrap())
                        };
                        // Split around special slots (3D viewports, custom shaders, external surfaces)
                        // only when present in [start, end), keeping ordinary scenes on 1 draw call.
                        let mut cur = start;
                        while cur < end {
                            let mut next_special: Option<(u32, u8, usize)> = None;
                            #[cfg(feature = "viewport-3d")]
                            for (slot_idx, &(qidx, _, _)) in batch.ports.iter().enumerate() {
                                if qidx >= cur
                                    && qidx < end
                                    && next_special.is_none_or(|(best, _, _)| qidx < best)
                                {
                                    next_special = Some((qidx, 0, slot_idx));
                                }
                            }
                            if layer_size.is_none() {
                                for (cidx, slot) in batch.customs.iter().enumerate() {
                                    if slot.quad_index >= cur
                                        && slot.quad_index < end
                                        && next_special
                                            .is_none_or(|(best, _, _)| slot.quad_index < best)
                                    {
                                        next_special = Some((slot.quad_index, 1, cidx));
                                    }
                                }
                                for (eidx, slot) in batch.externals.iter().enumerate() {
                                    if slot.quad_index >= cur
                                        && slot.quad_index < end
                                        && next_special
                                            .is_none_or(|(best, _, _)| slot.quad_index < best)
                                    {
                                        next_special = Some((slot.quad_index, 2, eidx));
                                    }
                                }
                            }
                            if let Some((qidx, kind, idx)) = next_special {
                                if cur < qidx {
                                    pass.set_pipeline(pipeline);
                                    pass.set_bind_group(0, binding, &[]);
                                    pass.draw(0..6, cur..qidx);
                                    draws += 1;
                                }
                                match kind {
                                    #[cfg(feature = "viewport-3d")]
                                    0 => {
                                        ports_slice[idx].composite(pass, qidx);
                                        draws += 1;
                                    }
                                    1 => {
                                        let drawn = custom_cache.as_deref_mut().is_some_and(|c| {
                                            c.draw(
                                                device,
                                                queue,
                                                pass,
                                                &batch.customs[idx],
                                                idx,
                                                &mut uniform_upload,
                                                viewport,
                                            )
                                        });
                                        if !drawn {
                                            pass.set_pipeline(pipeline);
                                            pass.set_bind_group(0, binding, &[]);
                                            pass.draw(0..6, qidx..qidx + 1);
                                        }
                                        draws += 1;
                                    }
                                    2 => {
                                        let status = external_comp.as_deref_mut().map_or(
                                            lutara_core::InteropStatus::Unsupported,
                                            |e| {
                                                e.draw(
                                                    device,
                                                    queue,
                                                    pass,
                                                    &batch.externals[idx],
                                                    idx,
                                                    &mut uniform_upload,
                                                    viewport,
                                                )
                                            },
                                        );
                                        if status == lutara_core::InteropStatus::Unsupported {
                                            pass.set_pipeline(pipeline);
                                            pass.set_bind_group(0, binding, &[]);
                                            pass.draw(0..6, qidx..qidx + 1);
                                        }
                                        draws += 1;
                                    }
                                    _ => {}
                                }
                                cur = qidx + 1;
                            } else {
                                pass.set_pipeline(pipeline);
                                pass.set_bind_group(0, binding, &[]);
                                pass.draw(0..6, cur..end);
                                draws += 1;
                                break;
                            }
                        }
                    };
                for span in &batch.accents {
                    if span.end <= first {
                        continue;
                    }
                    if span.start >= range.end {
                        break;
                    }
                    draw_chunk(&mut pass, first, span.start, false);
                    draw_chunk(
                        &mut pass,
                        first.max(span.start),
                        span.end.min(range.end),
                        true,
                    );
                    first = span.end;
                }
                draw_chunk(&mut pass, first, range.end, false);
                if trace {
                    eprintln!(
                        "base_pass draws={draws} accent_runs={}",
                        batch.accents.len()
                    );
                }
            }
        };
        if active {
            let fx = self
                .fx
                .get_or_insert_with(|| Box::new(glass::Compositor::new(device, self.format)));
            fx.record(
                device,
                self.masks.as_ref().unwrap(),
                &batch.plan,
                (texture, view),
                encoder,
                base,
                count,
                trace,
            );
        } else {
            base(encoder, 0..count, None);
        }
        if trace && (!batch.customs.is_empty() || !batch.externals.is_empty()) {
            eprintln!("material_uniform_upload_bytes={uniform_upload}");
        }
        Ok(())
    }
}
#[cfg(any(target_os = "linux", target_os = "windows"))]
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
#[cfg(any(target_os = "linux", target_os = "windows"))]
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
#[cfg(any(target_os = "linux", target_os = "windows"))]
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

#[cfg(any(target_os = "linux", target_os = "windows"))]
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

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn gpu_instance() -> w::Instance {
    let mut descriptor = w::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = target_backend();
    #[cfg(target_os = "windows")]
    {
        // System d3dcompiler_47.dll (FXC) is standard on Windows; optional DXC DLLs are not required.
        descriptor.backend_options.dx12.shader_compiler = w::Dx12Compiler::Fxc;
    }
    w::Instance::new(descriptor)
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
fn sanitized_scale(scale: f64) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale as f32
    } else {
        1.0
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(feature = "window"), allow(dead_code))]
fn surface_adapter_diagnostic(instance: &w::Instance, surface_err: &str) -> String {
    match select_adapter(instance, None) {
        Ok(offscreen) => {
            let info = offscreen.get_info();
            format!(
                "{surface_err}; offscreen adapter {:?} ({:?}, {:?}) cannot present to this surface",
                info.name, info.device_type, info.backend
            )
        }
        Err(_) => surface_err.to_string(),
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn is_warp_adapter(info: &w::AdapterInfo) -> bool {
    info.device_type == w::DeviceType::Cpu || (info.vendor == 0x1414 && info.device == 0x008c)
}

#[cfg(target_os = "windows")]
pub(crate) fn deduplicated_dx12_adapters(instance: &w::Instance) -> Vec<w::AdapterInfo> {
    let mut seen = Vec::<w::AdapterInfo>::new();
    let Ok(adapters) = wait_for(instance.enumerate_adapters(w::Backends::DX12)) else {
        return seen;
    };
    for adapter in adapters {
        let info = adapter.get_info();
        if !seen
            .iter()
            .any(|s| s.vendor == info.vendor && s.device == info.device && s.name == info.name)
        {
            seen.push(info);
        }
    }
    seen
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn select_adapter(
    instance: &w::Instance,
    surface: Option<&w::Surface<'_>>,
) -> Result<w::Adapter, String> {
    let adapter = wait_for(instance.request_adapter(&w::RequestAdapterOptions {
        compatible_surface: surface,
        power_preference: w::PowerPreference::LowPower,
        ..Default::default()
    }))?
    .map_err(|e| format!("no compatible {BACKEND_NAME} adapter: {e}"))?;
    #[cfg(target_os = "windows")]
    {
        let info = adapter.get_info();
        if is_warp_adapter(&info) {
            let avail: Vec<String> = deduplicated_dx12_adapters(instance)
                .into_iter()
                .map(|a| {
                    format!(
                        "{:?} ({:#06x}:{:#06x}, {:?})",
                        a.name, a.vendor, a.device, a.device_type
                    )
                })
                .collect();
            return Err(format!(
                "refusing Microsoft Basic Render Driver / WARP software DX12 adapter {:?}; detected_dx12={avail:?}",
                info.name
            ));
        }
    }
    Ok(adapter)
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
pub(crate) fn drawable_size(width: u32, height: u32) -> bool {
    width != 0 && height != 0
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
#[derive(Debug, PartialEq, Eq)]
enum SurfaceRepair {
    Recreate,
    Reconfigure,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
fn surface_repair(frame: &w::CurrentSurfaceTexture) -> Option<SurfaceRepair> {
    match frame {
        w::CurrentSurfaceTexture::Lost => Some(SurfaceRepair::Recreate),
        w::CurrentSurfaceTexture::Outdated => Some(SurfaceRepair::Reconfigure),
        _ => None,
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
fn device_loss_diagnostic(reason: w::DeviceLostReason, detail: &str) -> Option<String> {
    (reason != w::DeviceLostReason::Destroyed)
        .then(|| format!("{BACKEND_NAME} device lost: {detail}"))
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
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

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[derive(Default)]
struct Batch {
    #[cfg(feature = "viewport-3d")]
    ports: Vec<(u32, usize, [u32; 2])>,
    plan: glass::Plan,
    quads: Vec<u8>,
    masks: Vec<u8>,
    image_bytes: usize,
    accents: Vec<std::ops::Range<u32>>,
    customs: Vec<custom::CustomDrawSlot>,
    externals: Vec<custom::ExternalDrawSlot>,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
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
            self.ports.clear();
        }
        self.accents.clear();
        self.customs.clear();
        self.externals.clear();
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
                            Effect::Border(width) => {
                                [(f32::from(*width) * scale).max(0.5).to_bits(), 0, 9]
                            }
                            Effect::Gradient(g) => {
                                let (kind, Color(r, g, b, a)) = match *g {
                                    Gradient::Horizontal(_, c) => (1, c),
                                    Gradient::Vertical(_, c) => (2, c),
                                    Gradient::Radial(_, c) => (3, c),
                                };
                                [u32::from_le_bytes([r, g, b, a]), 0, kind]
                            }
                            Effect::CustomShader(mat) => {
                                let qidx = (self.quads.len() / QUAD_BYTES) as u32;
                                self.customs.push(custom::CustomDrawSlot {
                                    quad_index: qidx,
                                    bounds: *bounds,
                                    visible: *visible,
                                    radius: *radius_input,
                                    material: (**mat).clone(),
                                });
                                if let Some(g) = mat.fallback_gradient {
                                    let (kind, Color(r, g, b, a)) = match g {
                                        Gradient::Horizontal(_, c) => (1, c),
                                        Gradient::Vertical(_, c) => (2, c),
                                        Gradient::Radial(_, c) => (3, c),
                                    };
                                    [u32::from_le_bytes([r, g, b, a]), 0, kind]
                                } else {
                                    [0; 3]
                                }
                            }
                            Effect::ExternalSurface(surf) => {
                                let qidx = (self.quads.len() / QUAD_BYTES) as u32;
                                self.externals.push(custom::ExternalDrawSlot {
                                    quad_index: qidx,
                                    bounds: *bounds,
                                    visible: *visible,
                                    radius: *radius_input,
                                    surface: (**surf).clone(),
                                });
                                [0; 3]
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
            let uv = if let Some((p_idx, p)) = scene
                .placements()
                .iter()
                .enumerate()
                .find(|(_, p)| p.index == slot)
            {
                let [l, t, r, b] = p.bounds.edges().map(physical);
                let size = [(r - l) as u32, (b - t) as u32];
                if size.iter().any(|n| *n > 2048) {
                    return Err("viewport exceeds 2048 physical pixels per side".into());
                }
                if !size.contains(&0) {
                    self.ports
                        .push(((self.quads.len() / QUAD_BYTES) as u32, p_idx, size));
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

#[cfg(any(target_os = "linux", target_os = "windows"))]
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

#[cfg(any(target_os = "linux", target_os = "windows"))]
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
                    return Err(format!("timed out initializing {BACKEND_NAME} renderer"));
                }
                thread::park_timeout(remaining);
            }
        }
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "windows")))]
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
            Some(if cfg!(target_os = "windows") {
                "DX12 device lost: simulated failure"
            } else {
                "Vulkan device lost: simulated failure"
            })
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
        assert_eq!(
            target_backend(),
            if cfg!(target_os = "windows") {
                w::Backends::DX12
            } else {
                w::Backends::VULKAN
            }
        );
    }

    #[test]
    fn device_policy_unifies_block_range_and_binding_clamp() {
        let clamped = build_device_policy(8_192, "SceneRenderer::new");
        assert_eq!(clamped.policy_id, "m3_16k");
        assert_eq!(clamped.constructor_path, "SceneRenderer::new");
        assert_eq!(clamped.block_min_bytes, 4 * 1024 * 1024);
        assert_eq!(clamped.block_max_bytes, 8 * 1024 * 1024);
        assert_eq!(clamped.max_non_sampler_bindings_cap, 16_384);
        assert_eq!(clamped.effective_max_non_sampler_bindings, 8_192);

        let capped = build_device_policy(1_000_000, "SharedGpuContext::new");
        assert_eq!(capped.effective_max_non_sampler_bindings, 16_384);
        let desc = device_descriptor_for_policy("Test Device", &capped);
        assert_eq!(desc.label, Some("Test Device"));
        assert_eq!(desc.required_limits.max_non_sampler_bindings, 16_384);
        assert_eq!(
            desc.memory_hints,
            w::MemoryHints::Manual {
                suballocated_device_memory_block_size: (4 * 1024 * 1024)..(8 * 1024 * 1024),
            }
        );
    }
}
