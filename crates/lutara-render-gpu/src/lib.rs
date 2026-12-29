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
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::sync::{Arc, Mutex};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::task::{Context, Poll, Wake, Waker};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::thread;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::time::{Duration, Instant};

#[cfg(any(target_os = "linux", target_os = "windows"))]
use lutara_core::internal::{
    Effect, Paint, gradient_kind, gradient_stops, image_pixels, scene_motion, scene_paint,
    scene_paint_spatial_ids, scene_spatial_groups,
};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use lutara_core::{
    Color, Gradient, MAX_SPATIAL_GROUPS, MemoryDomainSnapshot, Rect, RestTier, Scene,
};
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
pub const COMPACT_GLYPH_BYTES: usize = 28;
#[cfg(any(target_os = "linux", target_os = "windows"))]
const MAX_UPLOAD: usize = 4 * 1024 * 1024;
#[cfg(any(target_os = "linux", target_os = "windows"))]
const SPATIAL_TABLE_BYTES: usize = MAX_SPATIAL_GROUPS * 32;
#[cfg(any(target_os = "linux", target_os = "windows"))]
const STYLE_TABLE_SLOTS: usize = 64;
#[cfg(any(target_os = "linux", target_os = "windows"))]
const STYLE_TABLE_BYTES: usize = STYLE_TABLE_SLOTS * 16;
#[cfg(any(target_os = "linux", target_os = "windows"))]
const ATTRIBUTES: [w::VertexAttribute; 5] = w::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Unorm8x4, 3 => Uint32x3, 4 => Float32x3];
#[cfg(any(target_os = "linux", target_os = "windows"))]
const COMPACT_GLYPH_ATTRIBUTES: [w::VertexAttribute; 4] =
    w::vertex_attr_array![0 => Float32x4, 1 => Uint32, 2 => Uint32, 3 => Uint32];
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

#[cfg(any(target_os = "linux", target_os = "windows"))]
static NEXT_DEVICE_GENERATION: AtomicU64 = AtomicU64::new(1);

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn next_device_generation() -> u64 {
    NEXT_DEVICE_GENERATION.fetch_add(1, Ordering::Relaxed)
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
type LossCallback = Mutex<Box<dyn Fn(String) + Send + 'static>>;

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn attach_device_error_handlers(
    device: &w::Device,
    lost: Arc<AtomicBool>,
    report_loss: impl Fn(String) + Send + 'static,
) {
    let cb: Arc<LossCallback> = Arc::new(Mutex::new(Box::new(report_loss)));
    let lost_cb = Arc::clone(&lost);
    let cb_lost = Arc::clone(&cb);
    device.set_device_lost_callback(move |reason, detail| {
        lost_cb.store(true, Ordering::Release);
        if let Some(message) = device_loss_diagnostic(reason, &detail)
            && let Ok(guard) = cb_lost.lock()
        {
            guard(message);
        }
    });
    device.on_uncaptured_error(Arc::new(move |error: w::Error| {
        lost.store(true, Ordering::Release);
        if let Ok(guard) = cb.lock() {
            guard(format!("uncaptured {BACKEND_NAME} error: {error}"));
        }
    }));
}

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
    device_generation: u64,
    device_lost: Arc<AtomicBool>,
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
        let device_generation = next_device_generation();
        let device_lost = Arc::new(AtomicBool::new(false));
        attach_device_error_handlers(&device, Arc::clone(&device_lost), report_loss);
        let ctx = Self {
            instance,
            adapter,
            device,
            queue,
            policy,
            device_generation,
            device_lost,
        };
        let renderer = Renderer::from_shared_surface(&ctx, surface, trace)?;
        Ok((ctx, renderer))
    }

    pub fn capabilities(&self) -> lutara_core::SurfaceCapabilities {
        lutara_core::SurfaceCapabilities::gpu_srgb(self.device.limits().max_texture_dimension_2d)
    }

    pub fn device_generation(&self) -> u64 {
        self.device_generation
    }

    pub fn is_device_lost(&self) -> bool {
        self.device_lost.load(Ordering::Acquire)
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
struct GlyphPipeline {
    pipeline: w::RenderPipeline,
    bind: w::BindGroup,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[derive(Clone, Copy, Debug)]
struct GlyphRun {
    before_quad: u32,
    start: u32,
    end: u32,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
struct SceneRenderer {
    #[cfg(feature = "viewport-3d")]
    ports: Vec<viewport::Renderer>,
    #[cfg(feature = "viewport-3d")]
    viewport_pipelines: Option<Arc<viewport::ViewportPipelines>>,
    #[cfg(feature = "viewport-3d")]
    mesh_scratch: Vec<u8>,
    device: w::Device,
    queue: w::Queue,
    policy: DevicePolicyInfo,
    device_generation: u64,
    device_lost: Arc<AtomicBool>,
    pipeline: w::RenderPipeline,
    format: w::TextureFormat,
    fx: Option<Box<glass::Compositor>>,
    accents: Option<Box<accent::Pipeline>>,
    glyphs: Option<Box<GlyphPipeline>>,
    custom: Option<Box<custom::CustomCache>>,
    external: Option<Box<custom::ExternalCompositor>>,
    quads: Option<w::Buffer>,
    quads_shrink: lutara_core::StagedShrink,
    compact_glyphs: Option<w::Buffer>,
    glyphs_shrink: lutara_core::StagedShrink,
    masks: Option<w::Buffer>,
    masks_shrink: lutara_core::StagedShrink,
    spatial_buf: w::Buffer,
    spatial_cache: [u8; SPATIAL_TABLE_BYTES],
    style_buf: Option<w::Buffer>,
    style_cache: Vec<u8>,
    mask_binding: Option<w::BindGroup>,
    batch: Batch,
    uploaded_viewport: Option<(u32, u32, f32)>,
    last_upload_bytes: usize,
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
            ctx.device_generation,
            Arc::clone(&ctx.device_lost),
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

    pub fn device_generation(&self) -> u64 {
        self.scene.device_generation()
    }

    pub fn is_device_lost(&self) -> bool {
        self.scene.is_device_lost()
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
        let _ = self.scene.update_spatial_offsets(scene);
    }

    pub fn update_spatial_offsets(&mut self, scene: &Scene) -> usize {
        self.scene.update_spatial_offsets(scene)
    }

    pub fn apply_rest_tier(&mut self, tier: RestTier) {
        self.scene.apply_rest_tier(tier);
        if tier >= RestTier::GiveBackAll {
            self.configured = false;
        }
    }

    pub fn memory_domains(&self) -> MemoryDomainSnapshot {
        self.scene.memory_domains()
    }

    pub fn surface_suspended(&mut self) {
        self.scene.apply_rest_tier(RestTier::GiveBackAll);
        self.configured = false;
    }

    /// Returns whether commands were submitted and a texture was sent to presentation.
    pub fn draw(&mut self, window: &Arc<Window>, scene: &Scene) -> Result<bool, String> {
        let size = window.inner_size();
        self.draw_sized(
            window,
            scene,
            (size.width, size.height),
            window.scale_factor(),
        )
    }

    /// Presents using caller-cached physical size and scale factor to avoid synchronous
    /// X11 `GetGeometry` calls during teardown.
    pub fn draw_sized(
        &mut self,
        window: &Arc<Window>,
        scene: &Scene,
        size: (u32, u32),
        scale_factor: f64,
    ) -> Result<bool, String> {
        if !drawable_size(size.0, size.1) {
            return Ok(false);
        }
        let limit = self.scene.device.limits().max_texture_dimension_2d;
        if size.0 > limit || size.1 > limit {
            return Err(format!("window surface exceeds device size limit {limit}"));
        }
        self.configure(size.0, size.1);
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
            self.configure(size.0, size.1);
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
        let scale = sanitized_scale(scale_factor);
        let viewport = (size.0, size.1, scale);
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
mod batch;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod helpers;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod scene_pass;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use batch::{Batch, wait_for};
#[cfg(all(any(target_os = "linux", target_os = "windows"), feature = "window"))]
pub(crate) use helpers::surface_adapter_diagnostic;
#[cfg(all(
    any(target_os = "linux", target_os = "windows"),
    any(feature = "window", test)
))]
pub(crate) use helpers::{SurfaceRepair, drawable_size, sanitized_scale, surface_repair};
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) use helpers::{begin_pass, device_loss_diagnostic, gpu_instance, select_adapter};
#[cfg(all(
    any(target_os = "linux", target_os = "windows"),
    feature = "viewport-3d"
))]
pub(crate) use helpers::{quad_pipeline, upload};

#[cfg(all(test, any(target_os = "linux", target_os = "windows")))]
mod tests {
    use super::*;
    use crate::helpers::{diff_aligned_range, target_backend};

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

    #[test]
    fn all_wgsl_entry_points_are_descriptive_and_adreno_safe() {
        let sources: [(&str, &str); 6] = [
            ("vertex.wgsl", include_str!("vertex.wgsl")),
            ("quad.wgsl", include_str!("quad.wgsl")),
            ("glyph.wgsl", include_str!("glyph.wgsl")),
            ("glass.wgsl", include_str!("glass.wgsl")),
            ("accent.wgsl", include_str!("accent.wgsl")),
            ("surface.wgsl", include_str!("surface.wgsl")),
        ];
        let mut found = 0usize;
        for (file, src) in sources {
            for line in src.lines() {
                let trimmed = line.trim();
                if let Some(after) = trimmed
                    .strip_prefix("@vertex fn ")
                    .or_else(|| trimmed.strip_prefix("@fragment fn "))
                {
                    let name = after.split('(').next().unwrap_or("").trim();
                    assert!(
                        name.len() >= 4,
                        "WGSL entry point `{name}` in {file} must be >= 4 bytes (Adreno/driver safe)"
                    );
                    found += 1;
                }
            }
        }
        assert!(
            found >= 10,
            "expected >= 10 WGSL entry points, found {found}"
        );
    }

    #[test]
    fn compact_glyph_deduplication_and_partial_diff_reduce_uploads() {
        let mut scene = Scene::default();
        let cov: Arc<[u8]> = vec![200u8; 64].into();
        for i in 0..100 {
            let r = Rect::new((i % 20) * 10, (i / 20) * 16, 8, 8);
            lutara_core::internal::scene_mask(
                &mut scene,
                r,
                Rect::new(0, 0, 400, 200),
                Color::WHITE,
                Arc::clone(&cov),
            );
        }
        let mut batch = Batch::default();
        batch.pack(&scene, (400, 200, 1.0)).unwrap();
        assert_eq!(batch.compact_glyphs.len(), 100 * COMPACT_GLYPH_BYTES);
        assert_eq!(batch.quads.len(), 0);
        assert_eq!(batch.unique_masks, 1);
        assert_eq!(batch.styles.len(), 1);
        assert_eq!(batch.glyph_runs.len(), 1);
        // 100 glyphs * 28 B = 2800 B vs 100 * (60 B + 64 B) = 12400 B (>77% reduction!).
        let packed_bytes = batch.compact_glyphs.len() + batch.masks.len();
        let naive_bytes = 100 * (QUAD_BYTES + 64);
        assert!(
            packed_bytes * 100 <= naive_bytes * 30,
            "expected >=70% reduction: packed={packed_bytes}, naive={naive_bytes}"
        );
        // Identical frame yields zero dirty upload bytes.
        assert_eq!(
            diff_aligned_range(&batch.compact_glyphs, &batch.compact_glyphs),
            (batch.compact_glyphs.len(), batch.compact_glyphs.len())
        );
    }
}
