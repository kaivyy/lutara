//! Bounded custom fragment-shader material cache and external engine texture interop.
use std::collections::HashMap;
use std::sync::Arc;

use lutara_core::{CustomMaterial, ExternalSurface, InteropStatus, Rect};

use super::{w, wait_for};

const MAX_CUSTOM_PIPELINES: usize = 16;
const MAX_EXTERNAL_ENTRIES: usize = 8;
const MAX_EXTERNAL_BYTES: u64 = 32 * 1024 * 1024;
const CUSTOM_UNIFORM_BYTES: usize = 288; // 2 * vec4f header + 16 * vec4f user
const CUSTOM_SLOT_STRIDE: u32 = 512; // >= 288 and aligned to 256
const MAX_CUSTOM_SLOTS: usize = lutara_core::MAX_CUSTOM_SHADERS_PER_SCENE;
const EXTERNAL_UNIFORM_BYTES: usize = 32;
const EXTERNAL_SLOT_STRIDE: u32 = 256; // aligned to 256
const MAX_EXTERNAL_SLOTS: usize = lutara_core::MAX_EXTERNAL_SURFACES;

const CUSTOM_PRELUDE: &str = r#"
struct LutaraCustom {
    rect: vec4f,
    info: vec4f,
    user: array<vec4f, 16>,
}
@group(0) @binding(0) var<uniform> lutara: LutaraCustom;
struct CustomVertex {
    @builtin(position) position: vec4f,
    @location(0) local: vec2f,
    @location(1) uv: vec2f,
}
@vertex fn lutara_custom_vs(@builtin(vertex_index) idx: u32) -> CustomVertex {
    let cx = select(0.0, 1.0, idx == 1u || idx == 3u || idx == 4u);
    let cy = select(0.0, 1.0, idx == 2u || idx == 4u || idx == 5u);
    let c = vec2f(cx, cy);
    let x = mix(lutara.rect.x, lutara.rect.z, c.x);
    let y = mix(lutara.rect.y, lutara.rect.w, c.y);
    let size = max(lutara.info.xy, vec2f(1.0, 1.0));
    return CustomVertex(vec4f(x, y, 0.0, 1.0), c * size, c);
}
fn lutara_rounded_alpha(uv: vec2f, size_px: vec2f, radius_px: f32) -> f32 {
    let half_sz = size_px * 0.5;
    let r = min(radius_px, min(half_sz.x, half_sz.y));
    let p = abs(uv * size_px - half_sz) - (half_sz - vec2f(r, r));
    let dist = length(max(p, vec2f(0.0, 0.0))) + min(max(p.x, p.y), 0.0) - r;
    return clamp(0.5 - dist, 0.0, 1.0);
}
"#;

const EXTERNAL_WGSL: &str = r#"
struct ExtUniform {
    ndc: vec4f,
    info: vec4f,
}
@group(0) @binding(0) var<uniform> ext: ExtUniform;
@group(0) @binding(1) var ext_tex: texture_2d<f32>;
@group(0) @binding(2) var ext_samp: sampler;
struct ExtVertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
}
@vertex fn ext_vs(@builtin(vertex_index) idx: u32) -> ExtVertex {
    let cx = select(0.0, 1.0, idx == 1u || idx == 3u || idx == 4u);
    let cy = select(0.0, 1.0, idx == 2u || idx == 4u || idx == 5u);
    let c = vec2f(cx, cy);
    let x = mix(ext.ndc.x, ext.ndc.z, c.x);
    let y = mix(ext.ndc.y, ext.ndc.w, c.y);
    let v = select(1.0 - c.y, c.y, ext.info.w > 0.5);
    return ExtVertex(vec4f(x, y, 0.0, 1.0), vec2f(c.x, v));
}
@fragment fn ext_fs(v: ExtVertex) -> @location(0) vec4f {
    let size = max(ext.info.xy, vec2f(1.0, 1.0));
    let half_sz = size * 0.5;
    let r = min(ext.info.z, min(half_sz.x, half_sz.y));
    let p = abs(v.uv * size - half_sz) - (half_sz - vec2f(r, r));
    let dist = length(max(p, vec2f(0.0, 0.0))) + min(max(p.x, p.y), 0.0) - r;
    let cov = clamp(0.5 - dist, 0.0, 1.0);
    let texel = textureSample(ext_tex, ext_samp, v.uv);
    let a = texel.a * cov;
    return vec4f(texel.rgb * a, a);
}
"#;

pub(super) struct CustomDrawSlot {
    pub quad_index: u32,
    pub bounds: Rect,
    pub visible: Rect,
    pub radius: u8,
    pub material: CustomMaterial,
}

pub(super) struct ExternalDrawSlot {
    pub quad_index: u32,
    pub bounds: Rect,
    pub visible: Rect,
    pub radius: u8,
    pub surface: ExternalSurface,
}

enum CachedPipeline {
    Ready(w::RenderPipeline),
    Invalid,
}

pub(super) struct CustomCache {
    format: w::TextureFormat,
    pipelines: HashMap<u64, CachedPipeline>,
    order: Vec<u64>,
    uniforms: [Option<[u8; CUSTOM_UNIFORM_BYTES]>; MAX_CUSTOM_SLOTS],
    uniform_buf: w::Buffer,
    bind_layout: w::BindGroupLayout,
    bind_group: w::BindGroup,
}

impl CustomCache {
    pub fn new(device: &w::Device, format: w::TextureFormat) -> Self {
        let bind_layout = device.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: Some("Lutara custom material layout"),
            entries: &[w::BindGroupLayoutEntry {
                binding: 0,
                visibility: w::ShaderStages::VERTEX_FRAGMENT,
                ty: w::BindingType::Buffer {
                    ty: w::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: std::num::NonZeroU64::new(CUSTOM_UNIFORM_BYTES as u64),
                },
                count: None,
            }],
        });
        let uniform_buf = device.create_buffer(&w::BufferDescriptor {
            label: Some("Lutara custom material uniform"),
            size: u64::from(CUSTOM_SLOT_STRIDE) * MAX_CUSTOM_SLOTS as u64,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Lutara custom material bind"),
            layout: &bind_layout,
            entries: &[w::BindGroupEntry {
                binding: 0,
                resource: w::BindingResource::Buffer(w::BufferBinding {
                    buffer: &uniform_buf,
                    offset: 0,
                    size: std::num::NonZeroU64::new(CUSTOM_UNIFORM_BYTES as u64),
                }),
            }],
        });
        Self {
            format,
            pipelines: HashMap::new(),
            order: Vec::new(),
            uniforms: [None; MAX_CUSTOM_SLOTS],
            uniform_buf,
            bind_layout,
            bind_group,
        }
    }

    pub fn pipeline_count(&self) -> usize {
        self.pipelines
            .values()
            .filter(|v| matches!(v, CachedPipeline::Ready(_)))
            .count()
    }

    pub fn bytes(&self) -> u64 {
        self.uniform_buf.size()
    }

    pub fn ensure_pipeline(
        &mut self,
        device: &w::Device,
        mat: &CustomMaterial,
    ) -> Option<&w::RenderPipeline> {
        let hash = mat.spec.content_hash();
        if !self.pipelines.contains_key(&hash) {
            if self.order.len() >= MAX_CUSTOM_PIPELINES {
                let oldest = self.order.remove(0);
                self.pipelines.remove(&oldest);
            }
            let full_wgsl = format!("{CUSTOM_PRELUDE}\n{}", mat.spec.source());
            let scope = device.push_error_scope(w::ErrorFilter::Validation);
            let module = device.create_shader_module(w::ShaderModuleDescriptor {
                label: Some("Lutara custom material shader"),
                source: w::ShaderSource::Wgsl(full_wgsl.into()),
            });
            let pipe_layout = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
                label: Some("Lutara custom material pipe layout"),
                bind_group_layouts: &[Some(&self.bind_layout)],
                immediate_size: 0,
            });
            let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some("Lutara custom material"),
                layout: Some(&pipe_layout),
                vertex: w::VertexState {
                    module: &module,
                    entry_point: Some("lutara_custom_vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(w::FragmentState {
                    module: &module,
                    entry_point: Some(mat.spec.entry_point()),
                    compilation_options: Default::default(),
                    targets: &[Some(w::ColorTargetState {
                        format: self.format,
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
            drop(module);
            let failed = !matches!(wait_for(scope.pop()), Ok(None));
            self.order.push(hash);
            self.pipelines.insert(
                hash,
                if failed {
                    CachedPipeline::Invalid
                } else {
                    CachedPipeline::Ready(pipeline)
                },
            );
        }
        match self.pipelines.get(&hash) {
            Some(CachedPipeline::Ready(p)) => Some(p),
            _ => None,
        }
    }

    #[allow(clippy::too_many_arguments)] // Internal GPU custom pass helper.
    pub fn draw(
        &mut self,
        device: &w::Device,
        queue: &w::Queue,
        pass: &mut w::RenderPass<'_>,
        slot: &CustomDrawSlot,
        slot_index: usize,
        uniform_upload: &mut usize,
        viewport: (u32, u32, f32),
    ) -> bool {
        if slot_index >= self.uniforms.len() {
            return false;
        }
        let (width, height, scale) = viewport;
        let [l, t, r, b] = slot.bounds.edges().map(|v| (v as f32 * scale).round());
        let [vl, vt, vr, vb] = slot.visible.edges().map(|v| (v as f32 * scale).round());
        let sx = (vl.max(0.0) as u32).min(width);
        let sy = (vt.max(0.0) as u32).min(height);
        let ex = (vr.max(0.0) as u32).min(width);
        let ey = (vb.max(0.0) as u32).min(height);
        if ex <= sx || ey <= sy {
            return false;
        }
        let bw = (r - l).max(1.0);
        let bh = (b - t).max(1.0);
        let ndc_l = 2.0 * l / width as f32 - 1.0;
        let ndc_t = 1.0 - 2.0 * t / height as f32;
        let ndc_r = 2.0 * r / width as f32 - 1.0;
        let ndc_b = 1.0 - 2.0 * b / height as f32;
        let mut bytes = [0u8; CUSTOM_UNIFORM_BYTES];
        let header = [
            ndc_l,
            ndc_t,
            ndc_r,
            ndc_b,
            bw,
            bh,
            f32::from(slot.radius) * scale,
            if slot.material.time.is_finite() {
                slot.material.time
            } else {
                0.0
            },
        ];
        for (i, val) in header.into_iter().enumerate() {
            bytes[i * 4..i * 4 + 4].copy_from_slice(&val.to_le_bytes());
        }
        for (s, vec) in slot.material.uniforms.slots().iter().enumerate() {
            for (c, &val) in vec.iter().enumerate() {
                let off = 32 + (s * 4 + c) * 4;
                bytes[off..off + 4].copy_from_slice(&val.to_le_bytes());
            }
        }
        if self.ensure_pipeline(device, &slot.material).is_none() {
            return false;
        }
        let dyn_off = (slot_index as u32) * CUSTOM_SLOT_STRIDE;
        if self.uniforms[slot_index].as_ref() != Some(&bytes) {
            queue.write_buffer(&self.uniform_buf, u64::from(dyn_off), &bytes);
            *uniform_upload += bytes.len();
            self.uniforms[slot_index] = Some(bytes);
        }
        let Some(CachedPipeline::Ready(pipeline)) =
            self.pipelines.get(&slot.material.spec.content_hash())
        else {
            return false;
        };
        pass.set_scissor_rect(sx, sy, ex - sx, ey - sy);
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.bind_group, &[dyn_off]);
        pass.draw(0..6, 0..1);
        pass.set_scissor_rect(0, 0, width, height);
        true
    }
}

struct RegisteredSurface {
    revision: u64,
    size: Option<[u32; 2]>,
    _texture: Option<w::Texture>,
    view: Arc<w::TextureView>,
    bind_group: w::BindGroup,
    zero_copy: bool,
}

pub(super) struct ExternalCompositor {
    device_generation: u64,
    pipeline: w::RenderPipeline,
    bind_layout: w::BindGroupLayout,
    sampler: w::Sampler,
    uniform_buf: w::Buffer,
    uniforms: [Option<[u8; EXTERNAL_UNIFORM_BYTES]>; MAX_EXTERNAL_SLOTS],
    entries: HashMap<u64, RegisteredSurface>,
    order: Vec<u64>,
}

impl ExternalCompositor {
    pub fn new(device: &w::Device, format: w::TextureFormat, device_generation: u64) -> Self {
        let bind_layout = device.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: Some("Lutara external surface layout"),
            entries: &[
                w::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: w::ShaderStages::VERTEX_FRAGMENT,
                    ty: w::BindingType::Buffer {
                        ty: w::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: std::num::NonZeroU64::new(EXTERNAL_UNIFORM_BYTES as u64),
                    },
                    count: None,
                },
                w::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: w::ShaderStages::FRAGMENT,
                    ty: w::BindingType::Texture {
                        sample_type: w::TextureSampleType::Float { filterable: true },
                        view_dimension: w::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                w::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: w::ShaderStages::FRAGMENT,
                    ty: w::BindingType::Sampler(w::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let module = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Lutara external surface"),
            source: w::ShaderSource::Wgsl(EXTERNAL_WGSL.into()),
        });
        let pipe_layout = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: Some("Lutara external surface pipe layout"),
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
            label: Some("Lutara external surface"),
            layout: Some(&pipe_layout),
            vertex: w::VertexState {
                module: &module,
                entry_point: Some("ext_vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(w::FragmentState {
                module: &module,
                entry_point: Some("ext_fs"),
                compilation_options: Default::default(),
                targets: &[Some(w::ColorTargetState {
                    format,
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
        drop(module);
        let sampler = device.create_sampler(&w::SamplerDescriptor {
            label: Some("Lutara external sampler"),
            mag_filter: w::FilterMode::Linear,
            min_filter: w::FilterMode::Linear,
            ..Default::default()
        });
        let uniform_buf = device.create_buffer(&w::BufferDescriptor {
            label: Some("Lutara external uniform"),
            size: u64::from(EXTERNAL_SLOT_STRIDE) * MAX_EXTERNAL_SLOTS as u64,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            device_generation,
            pipeline,
            bind_layout,
            sampler,
            uniforms: [None; MAX_EXTERNAL_SLOTS],
            uniform_buf,
            entries: HashMap::new(),
            order: Vec::new(),
        }
    }

    pub fn bytes(&self) -> u64 {
        self.uniform_buf.size() + self.texture_bytes()
    }

    pub fn texture_bytes(&self) -> u64 {
        self.entries
            .values()
            .filter_map(|e| e.size)
            .map(|[w, h]| u64::from(w) * u64::from(h) * 4)
            .sum()
    }

    pub fn register_texture_view(
        &mut self,
        device: &w::Device,
        device_generation: u64,
        id: u64,
        revision: u64,
        view: Arc<w::TextureView>,
    ) -> Result<(), String> {
        if device_generation != self.device_generation {
            return Err(format!(
                "stale external texture device generation {device_generation} (active {})",
                self.device_generation
            ));
        }
        self.evict_if_needed(id, 0);
        let bind_group = device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Lutara external texture bind"),
            layout: &self.bind_layout,
            entries: &[
                w::BindGroupEntry {
                    binding: 0,
                    resource: w::BindingResource::Buffer(w::BufferBinding {
                        buffer: &self.uniform_buf,
                        offset: 0,
                        size: std::num::NonZeroU64::new(EXTERNAL_UNIFORM_BYTES as u64),
                    }),
                },
                w::BindGroupEntry {
                    binding: 1,
                    resource: w::BindingResource::TextureView(&view),
                },
                w::BindGroupEntry {
                    binding: 2,
                    resource: w::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        self.entries.insert(
            id,
            RegisteredSurface {
                revision,
                size: None,
                _texture: None,
                view,
                bind_group,
                zero_copy: true,
            },
        );
        Ok(())
    }

    #[allow(clippy::too_many_arguments)] // Preserves existing public texture registration API.
    pub fn register_rgba(
        &mut self,
        device: &w::Device,
        queue: &w::Queue,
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
            return Err("invalid external RGBA dimensions or byte length".into());
        }
        if let Some(existing) = self.entries.get_mut(&id)
            && !existing.zero_copy
        {
            if existing.revision == revision && existing.size == Some([width, height]) {
                return Ok(());
            }
            if existing.size == Some([width, height])
                && let Some(tex) = existing._texture.as_ref()
            {
                queue.write_texture(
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
                existing.revision = revision;
                return Ok(());
            }
        }
        let incoming_bytes = u64::from(width) * u64::from(height) * 4;
        self.evict_if_needed(id, incoming_bytes);
        let tex = device.create_texture(&w::TextureDescriptor {
            label: Some("Lutara external uploaded texture"),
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
        queue.write_texture(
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
        let view = Arc::new(tex.create_view(&Default::default()));
        let bind_group = device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Lutara external rgba bind"),
            layout: &self.bind_layout,
            entries: &[
                w::BindGroupEntry {
                    binding: 0,
                    resource: w::BindingResource::Buffer(w::BufferBinding {
                        buffer: &self.uniform_buf,
                        offset: 0,
                        size: std::num::NonZeroU64::new(EXTERNAL_UNIFORM_BYTES as u64),
                    }),
                },
                w::BindGroupEntry {
                    binding: 1,
                    resource: w::BindingResource::TextureView(&view),
                },
                w::BindGroupEntry {
                    binding: 2,
                    resource: w::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        self.entries.insert(
            id,
            RegisteredSurface {
                revision,
                size: Some([width, height]),
                _texture: Some(tex),
                view,
                bind_group,
                zero_copy: false,
            },
        );
        Ok(())
    }

    pub fn unregister(&mut self, id: u64) {
        self.entries.remove(&id);
        self.order.retain(|&x| x != id);
    }

    fn evict_if_needed(&mut self, id: u64, incoming_bytes: u64) {
        let is_new = !self.entries.contains_key(&id);
        let mut tex_bytes = self
            .entries
            .iter()
            .filter(|(k, _)| **k != id)
            .filter_map(|(_, e)| e.size)
            .map(|[w, h]| u64::from(w) * u64::from(h) * 4)
            .sum::<u64>();
        let mut idx = 0;
        while idx < self.order.len()
            && ((is_new && self.order.len() >= MAX_EXTERNAL_ENTRIES)
                || tex_bytes.saturating_add(incoming_bytes) > MAX_EXTERNAL_BYTES)
        {
            let candidate = self.order[idx];
            if candidate == id {
                idx += 1;
                continue;
            }
            self.order.remove(idx);
            if let Some(evicted) = self.entries.remove(&candidate)
                && let Some([w, h]) = evicted.size
            {
                tex_bytes = tex_bytes.saturating_sub(u64::from(w) * u64::from(h) * 4);
            }
        }
        if is_new {
            self.order.push(id);
        }
    }

    #[allow(clippy::too_many_arguments)] // Internal GPU external-surface pass helper.
    pub fn draw(
        &mut self,
        device: &w::Device,
        queue: &w::Queue,
        pass: &mut w::RenderPass<'_>,
        slot: &ExternalDrawSlot,
        slot_index: usize,
        uniform_upload: &mut usize,
        viewport: (u32, u32, f32),
    ) -> InteropStatus {
        if slot_index >= self.uniforms.len() {
            return InteropStatus::Unsupported;
        }
        let (width, height, scale) = viewport;
        let [l, t, r, b] = slot.bounds.edges().map(|v| (v as f32 * scale).round());
        let [vl, vt, vr, vb] = slot.visible.edges().map(|v| (v as f32 * scale).round());
        let sx = (vl.max(0.0) as u32).min(width);
        let sy = (vt.max(0.0) as u32).min(height);
        let ex = (vr.max(0.0) as u32).min(width);
        let ey = (vb.max(0.0) as u32).min(height);
        if ex <= sx || ey <= sy {
            return InteropStatus::Unsupported;
        }
        if self.entries.get(&slot.surface.id).is_some_and(|e| {
            e.revision != slot.surface.revision && (e.zero_copy || slot.surface.fallback.is_none())
        }) {
            self.unregister(slot.surface.id);
        }
        let needs_rgba_upload = match self.entries.get(&slot.surface.id) {
            None => true,
            Some(e) => !e.zero_copy && e.revision != slot.surface.revision,
        };
        if needs_rgba_upload && let Some(img) = &slot.surface.fallback {
            let (iw, ih) = img.dimensions();
            if self
                .register_rgba(
                    device,
                    queue,
                    slot.surface.id,
                    slot.surface.revision,
                    iw,
                    ih,
                    lutara_core::internal::image_pixels(img),
                )
                .is_err()
            {
                self.unregister(slot.surface.id);
                return InteropStatus::Unsupported;
            }
        }
        let Some(entry) = self.entries.get(&slot.surface.id) else {
            return InteropStatus::Unsupported;
        };
        let _keep = &entry.view;
        let ndc = [
            2.0 * l / width as f32 - 1.0,
            1.0 - 2.0 * t / height as f32,
            2.0 * r / width as f32 - 1.0,
            1.0 - 2.0 * b / height as f32,
            (r - l).max(1.0),
            (b - t).max(1.0),
            f32::from(slot.radius) * scale,
            if slot.surface.origin_top_left {
                1.0
            } else {
                0.0
            },
        ];
        let mut bytes = [0u8; 32];
        for (i, val) in ndc.into_iter().enumerate() {
            bytes[i * 4..i * 4 + 4].copy_from_slice(&val.to_le_bytes());
        }
        let dyn_off = (slot_index as u32) * EXTERNAL_SLOT_STRIDE;
        if self.uniforms[slot_index].as_ref() != Some(&bytes) {
            queue.write_buffer(&self.uniform_buf, u64::from(dyn_off), &bytes);
            *uniform_upload += bytes.len();
            self.uniforms[slot_index] = Some(bytes);
        }
        pass.set_scissor_rect(sx, sy, ex - sx, ey - sy);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &entry.bind_group, &[dyn_off]);
        pass.draw(0..6, 0..1);
        pass.set_scissor_rect(0, 0, width, height);
        if entry.zero_copy {
            InteropStatus::ZeroCopyGpu
        } else {
            InteropStatus::CpuFallback
        }
    }
}
