//! Hidden GPU offscreen readback harness (Linux Vulkan & Windows DX12) so root qualification tests stay `wgpu`-free.
#[cfg(target_os = "linux")]
use std::fs;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use lutara_core::{MemoryDomainSnapshot, RestTier, Scene};

use super::{BACKEND_NAME, SceneRenderer, gpu_instance, select_adapter, w};

const FORMAT: w::TextureFormat = w::TextureFormat::Rgba8Unorm;
pub const QUAD_BYTES: usize = super::QUAD_BYTES;
pub const COMPACT_GLYPH_BYTES: usize = super::COMPACT_GLYPH_BYTES;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BufferSnapshot {
    quads: Option<w::Buffer>,
    masks: Option<w::Buffer>,
}

pub struct OffscreenRenderer(SceneRenderer);

impl OffscreenRenderer {
    pub fn qualification() -> Result<Self, Box<dyn std::error::Error>> {
        let instance = gpu_instance();
        #[cfg(target_os = "windows")]
        {
            let dedup = crate::helpers::deduplicated_dx12_adapters(&instance);
            let names: Vec<String> = dedup
                .iter()
                .map(|a| {
                    format!(
                        "{}({:#06x}:{:#06x},{:?})",
                        a.name, a.vendor, a.device, a.device_type
                    )
                })
                .collect();
            eprintln!("dx12_adapters_dedup={}", names.join("; "));
        }
        let adapter = select_adapter(&instance, None)?;
        let info = adapter.get_info();
        eprintln!(
            "adapter identity backend={:?} name={:?} vendor={:#06x} device={:#06x} driver={:?} type={:?}",
            info.backend, info.name, info.vendor, info.device, info.driver, info.device_type
        );
        #[cfg(target_os = "linux")]
        {
            assert_eq!(info.backend, w::Backend::Vulkan);
            match std::env::var("LUTARA_EXPECT_VULKAN_ADAPTER").as_deref() {
                Ok("intel-8086:3e91") => {
                    assert_eq!((info.vendor, info.device), (0x8086, 0x3e91));
                    assert_eq!(info.device_type, w::DeviceType::IntegratedGpu);
                }
                Ok("lavapipe") => {
                    assert_eq!(info.device_type, w::DeviceType::Cpu);
                    assert!(info.name.starts_with("llvmpipe"), "{info:?}");
                }
                Err(std::env::VarError::NotPresent) => {}
                other => panic!("unknown qualification adapter selection: {other:?}"),
            }
        }
        #[cfg(target_os = "windows")]
        {
            assert_eq!(info.backend, w::Backend::Dx12);
            assert!(
                !crate::helpers::is_warp_adapter(&info),
                "WARP/software DX12 adapter rejected: {info:?}"
            );
            match std::env::var("LUTARA_EXPECT_DX12_ADAPTER").as_deref() {
                Ok("intel-8086:3e91") => {
                    assert_eq!((info.vendor, info.device), (0x8086, 0x3e91));
                    assert_eq!(info.device_type, w::DeviceType::IntegratedGpu);
                }
                Err(std::env::VarError::NotPresent) => {}
                other => panic!("unknown DX12 qualification adapter selection: {other:?}"),
            }
        }
        Ok(Self(SceneRenderer::new(
            &adapter,
            FORMAT,
            |message| eprintln!("{message}"),
            true,
        )?))
    }

    pub fn capture(&self, width: u32, height: u32) -> OffscreenCapture {
        OffscreenCapture::new(&self.0.device, width, height)
    }

    pub fn has_buffers(&self) -> bool {
        self.0.quads.is_some() || self.0.masks.is_some()
    }

    pub fn buffer_snapshot(&self) -> BufferSnapshot {
        BufferSnapshot {
            quads: self.0.quads.clone(),
            masks: self.0.masks.clone(),
        }
    }

    pub fn invalidate_scene(&mut self) {
        self.0.uploaded_viewport = None;
    }

    pub fn update_colors(&mut self, scene: &Scene) -> usize {
        self.0.update_colors(scene)
    }

    pub fn update_spatial_offsets(&mut self, scene: &Scene) -> usize {
        self.0.update_spatial_offsets(scene)
    }

    pub fn apply_rest_tier(&mut self, tier: RestTier) {
        self.0.apply_rest_tier(tier);
    }

    pub fn memory_domains(&self) -> MemoryDomainSnapshot {
        self.0.memory_domains()
    }

    pub fn last_upload_bytes(&self) -> usize {
        self.0.last_upload_bytes
    }

    pub fn last_compact_glyph_count(&self) -> usize {
        self.0.batch.compact_glyphs.len() / COMPACT_GLYPH_BYTES
    }

    pub fn last_unique_mask_count(&self) -> usize {
        self.0.batch.unique_masks
    }

    pub fn fx_allocations(&self) -> Option<u64> {
        self.0.fx.as_ref().map(|f| f.allocations)
    }

    pub fn fx_bytes(&self) -> Option<u64> {
        self.0.fx.as_ref().map(|f| f.bytes())
    }

    pub fn fx_fallback_count(&self) -> usize {
        self.0.batch.plan.fallback()
    }

    pub fn trim_fx(&mut self) {
        self.0.fx = None;
    }

    pub fn capabilities(&self) -> lutara_core::SurfaceCapabilities {
        self.0.capabilities()
    }

    pub fn register_external_rgba(
        &mut self,
        id: u64,
        revision: u64,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        self.0
            .register_external_rgba(id, revision, width, height, rgba)
    }

    /// Create a device-local external GPU texture produced directly on the shared Vulkan
    /// device and bind its `TextureView` zero-copy without any GPU-to-CPU readback.
    pub fn register_zero_copy_demo_texture(
        &mut self,
        id: u64,
        revision: u64,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        if width == 0
            || height == 0
            || width > 2048
            || height > 2048
            || rgba.len() != width as usize * height as usize * 4
        {
            return Err("invalid zero-copy demo texture dimensions".into());
        }
        let tex = self.0.device.create_texture(&w::TextureDescriptor {
            label: Some("External engine producer texture"),
            size: w::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: w::TextureDimension::D2,
            texture_binding_view_dimension: None,
            format: w::TextureFormat::Rgba8Unorm,
            usage: w::TextureUsages::TEXTURE_BINDING | w::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.0.queue.write_texture(
            tex.as_image_copy(),
            rgba,
            w::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            w::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let view = std::sync::Arc::new(tex.create_view(&Default::default()));
        self.0.register_external_texture_view(id, revision, view);
        Ok(())
    }

    pub fn custom_pipeline_count(&self) -> usize {
        self.0.custom.as_ref().map_or(0, |c| c.pipeline_count())
    }

    pub fn device_generation(&self) -> u64 {
        self.0.device_generation()
    }

    pub fn is_device_lost(&self) -> bool {
        self.0.is_device_lost()
    }

    pub fn external_texture_bytes(&self) -> u64 {
        self.0.external.as_ref().map_or(0, |e| e.texture_bytes())
    }

    pub fn clear_color_collapsed(&self) -> Option<lutara_core::Color> {
        self.0.batch.clear_color
    }

    pub fn check_external_texture_generation(&mut self, generation: u64) -> Result<(), String> {
        let tex = self.0.device.create_texture(&super::w::TextureDescriptor {
            label: Some("Generation check"),
            size: super::w::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: super::w::TextureDimension::D2,
            texture_binding_view_dimension: None,
            format: super::w::TextureFormat::Rgba8Unorm,
            usage: super::w::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = std::sync::Arc::new(tex.create_view(&Default::default()));
        let res = self
            .0
            .register_external_texture_view_for_generation(generation, 999, 1, view);
        if res.is_ok() {
            self.0.unregister_external(999);
        }
        res
    }

    #[doc(hidden)]
    pub fn device_policy(&self) -> super::DevicePolicyInfo {
        self.0.policy
    }

    #[doc(hidden)]
    pub fn allocator_report_summary(&self) -> Option<super::AllocatorReportSummary> {
        self.0.allocator_report_summary()
    }
}

pub struct OffscreenCapture {
    scale: f32,
    alpha: Option<u8>,
    texture: w::Texture,
    view: w::TextureView,
    rgb: Vec<u8>,
    buffer: w::Buffer,
    size: w::Extent3d,
    padded_row: u32,
}

impl OffscreenCapture {
    fn new(device: &w::Device, width: u32, height: u32) -> Self {
        let size = w::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let row_bytes = width * 4;
        let padded_row = row_bytes.next_multiple_of(w::COPY_BYTES_PER_ROW_ALIGNMENT);
        let texture = device.create_texture(&w::TextureDescriptor {
            label: Some("Lutara offscreen color"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: w::TextureDimension::D2,
            texture_binding_view_dimension: None,
            format: FORMAT,
            usage: w::TextureUsages::RENDER_ATTACHMENT | w::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let buffer = device.create_buffer(&w::BufferDescriptor {
            label: Some("Lutara pixel readback"),
            size: u64::from(padded_row) * u64::from(height),
            usage: w::BufferUsages::COPY_DST | w::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        eprintln!(
            "capture allocated texture_bytes={} readback_bytes={} row_bytes={row_bytes} padded_row={padded_row}",
            u64::from(row_bytes) * u64::from(height),
            buffer.size(),
        );
        let view = texture.create_view(&Default::default());
        Self {
            alpha: None,
            scale: 1.,
            texture,
            view,
            rgb: vec![0; width as usize * 3],
            buffer,
            size,
            padded_row,
        }
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }

    pub fn set_alpha_check(&mut self, alpha: Option<u8>) {
        self.alpha = alpha;
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.size.width, self.size.height)
    }

    pub fn write_ppm(
        &mut self,
        renderer: &mut OffscreenRenderer,
        scene: &Scene,
        path: &Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.ppm(&mut renderer.0, scene, path, || {
            File::create(path).map(BufWriter::new)
        })
    }

    pub fn write_ppm_vec(
        &mut self,
        renderer: &mut OffscreenRenderer,
        scene: &Scene,
        label: &Path,
        out: &mut Vec<u8>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.ppm(&mut renderer.0, scene, label, || Ok(out))
    }

    fn ppm<W: Write>(
        &mut self,
        scene_renderer: &mut SceneRenderer,
        scene: &Scene,
        label: &Path,
        writer: impl FnOnce() -> std::io::Result<W>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let w::Extent3d { width, height, .. } = self.size;
        let mut encoder = scene_renderer
            .device
            .create_command_encoder(&Default::default());
        let prepare = Instant::now();
        scene_renderer.record(
            scene,
            (width, height, self.scale),
            &self.texture,
            &self.view,
            &mut encoder,
        )?;
        let record_time = prepare.elapsed();
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            w::TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout: w::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.padded_row),
                    rows_per_image: None,
                },
            },
            self.size,
        );
        let started = Instant::now();
        let submission = scene_renderer
            .queue
            .submit([encoder.finish()])
            .ok_or_else(|| format!("offscreen {BACKEND_NAME} submission failed"))?;
        let submit_time = started.elapsed();
        let (send, recv) = mpsc::channel();
        let slice = self.buffer.slice(..);
        slice.map_async(w::MapMode::Read, move |result| {
            let _ = send.send(result);
        });
        let readback = (|| -> Result<_, Box<dyn std::error::Error>> {
            scene_renderer.device.poll(w::PollType::Wait {
                submission_index: Some(submission),
                timeout: Some(Duration::from_secs(10)),
            })?;
            recv.try_recv()??;
            let ready = started.elapsed();
            let mapped = Instant::now();
            let bytes = slice.get_mapped_range().map_err(std::io::Error::other)?;
            let ppm_started = Instant::now();
            let mut writer = writer()?;
            write!(writer, "P6\n{} {}\n255\n", width, height)?;
            for padded_row in bytes.chunks_exact(self.padded_row as usize) {
                for (rgba, rgb) in padded_row[..width as usize * 4]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(self.rgb.as_chunks_mut::<3>().0.iter_mut())
                {
                    if let Some(alpha) = self.alpha
                        && rgba[3] != alpha
                    {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "unexpected alpha in GPU readback",
                        )
                        .into());
                    }
                    rgb.copy_from_slice(&rgba[..3]);
                }
                writer.write_all(&self.rgb)?;
            }
            writer.flush()?;
            Ok((ready, mapped.elapsed(), ppm_started.elapsed()))
        })();
        self.buffer.unmap();
        let (ready, mapped, ppm) = match readback {
            Ok(timing) => timing,
            Err(error) => {
                eprintln!("capture_error unmapped=true");
                return Err(error);
            }
        };
        eprintln!(
            "capture {} record_us={} finish_submit_us={} ready_us={} mapped_us={} ppm_us={} unmapped=true",
            label.display(),
            record_time.as_micros(),
            submit_time.as_micros(),
            ready.as_micros(),
            mapped.as_micros(),
            ppm.as_micros(),
        );
        Ok(())
    }
}

pub fn process_cpu_ticks() -> Result<u64, Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    {
        let stat = fs::read_to_string("/proc/self/stat")?;
        let (_, fields) = stat.rsplit_once(')').ok_or("missing process command")?;
        let mut ticks = fields.split_whitespace().skip(11);
        let user: u64 = ticks.next().ok_or("missing user ticks")?.parse()?;
        let system: u64 = ticks.next().ok_or("missing system ticks")?.parse()?;
        Ok(user + system)
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(0)
    }
}

pub fn report_process_usage(cpu_ticks: u64) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    {
        eprintln!(
            "test_process cpu_ticks_delta={}",
            process_cpu_ticks()? - cpu_ticks
        );
        for line in fs::read_to_string("/proc/self/status")?.lines() {
            if line.starts_with("VmRSS:") || line.starts_with("VmHWM:") {
                eprintln!("test_process {line}");
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = cpu_ticks;
        eprintln!("test_process procfs=unavailable_non_linux");
    }
    Ok(())
}

#[cfg(feature = "viewport-3d")]
impl OffscreenRenderer {
    pub fn viewport_stats(&self) -> Option<super::viewport::Stats> {
        self.0
            .ports
            .iter()
            .map(|p| p.stats)
            .reduce(|mut total, item| {
                total.bytes += item.bytes;
                total.mesh_upload += item.mesh_upload;
                total.uniform_upload += item.uniform_upload;
                total.renders += item.renders;
                total.resizes += item.resizes;
                total
            })
    }

    pub fn viewport_count(&self) -> usize {
        self.0.ports.len()
    }
}
