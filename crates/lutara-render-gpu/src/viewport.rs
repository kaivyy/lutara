//! One lazy color/depth pair. The ordinary pass samples it at the scene slot.
use super::{quad_pipeline, upload, w};
use lutara_core::viewport::{Geometry, Viewport};
use std::sync::Arc;
const COLOR: w::TextureFormat = w::TextureFormat::Rgba8Unorm;
const DEPTH: w::TextureFormat = w::TextureFormat::Depth32Float;
struct Targets {
    size: [u32; 2],
    color: w::TextureView,
    depth: w::TextureView,
    bind: w::BindGroup,
}
pub(super) struct Renderer {
    pipeline: w::RenderPipeline,
    overlay: w::RenderPipeline,
    vertices: Option<w::Buffer>,
    indices: Option<w::Buffer>,
    params: w::Buffer,
    bind: w::BindGroup,
    targets: Option<Targets>,
    current: Option<Viewport>,
    pub stats: Stats,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Stats {
    pub bytes: u64,
    pub mesh_upload: u64,
    pub uniform_upload: u64,
    pub renders: u64,
    pub resizes: u64,
}
impl Renderer {
    pub fn new(device: &w::Device, format: w::TextureFormat) -> Self {
        let module = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Lutara surface"),
            source: w::ShaderSource::Wgsl(include_str!("surface.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
            label: Some("Lutara mesh"),
            layout: None,
            vertex: w::VertexState {
                module: &module,
                entry_point: Some("surface"),
                compilation_options: Default::default(),
                buffers: &[Some(w::VertexBufferLayout {
                    array_stride: 28,
                    step_mode: w::VertexStepMode::Vertex,
                    attributes: &w::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Unorm8x4],
                })],
            },
            fragment: Some(w::FragmentState {
                module: &module,
                entry_point: Some("shade"),
                compilation_options: Default::default(),
                targets: &[Some(w::ColorTargetState {
                    format: COLOR,
                    blend: None,
                    write_mask: w::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: Some(w::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(w::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let params = device.create_buffer(&w::BufferDescriptor {
            label: Some("Viewport transform"),
            size: 96,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = super::bind(device, &pipeline, &params);
        let overlay = quad_pipeline(
            device,
            format,
            concat!(
                include_str!("vertex.wgsl"),
                r#"
            @group(0) @binding(1) var surface_texture: texture_2d<f32>;
            @fragment fn composite(v: Vertex) -> @location(0) vec4f {
                return textureLoad(surface_texture,vec2i(v.mask_position),0);
            }"#
            ),
            "composite",
        );
        Self {
            pipeline,
            overlay,
            vertices: None,
            indices: None,
            params,
            bind,
            targets: None,
            current: None,
            stats: Stats::default(),
        }
    }
    fn mesh(&mut self, device: &w::Device, queue: &w::Queue, geo: &Geometry) {
        let mut bytes =
            Vec::with_capacity((geo.vertices().len() * 28).max(geo.indices().len() * 4));
        for v in geo.vertices() {
            for n in v.position.into_iter().chain(v.normal) {
                bytes.extend(n.to_le_bytes())
            }
            let lutara_core::Color(r, g, b, a) = v.color;
            bytes.extend([r, g, b, a])
        }
        upload(
            device,
            queue,
            &mut self.vertices,
            &bytes,
            w::BufferUsages::VERTEX,
            0,
        );
        self.stats.mesh_upload += bytes.len() as u64;
        bytes.clear();
        for i in geo.indices() {
            bytes.extend(i.to_le_bytes())
        }
        upload(
            device,
            queue,
            &mut self.indices,
            &bytes,
            w::BufferUsages::INDEX,
            0,
        );
        self.stats.mesh_upload += bytes.len() as u64;
    }
    pub fn prepare(
        &mut self,
        d: &w::Device,
        q: &w::Queue,
        encoder: &mut w::CommandEncoder,
        v: &Viewport,
        size: [u32; 2],
    ) {
        let resize = self.targets.as_ref().is_none_or(|t| t.size != size);
        let same = self
            .current
            .as_ref()
            .filter(|old| Arc::ptr_eq(&old.mesh, &v.mesh));
        if !resize
            && same.is_some_and(|o| {
                o.camera == v.camera
                    && o.model == v.model
                    && o.light == v.light
                    && o.ambient == v.ambient
                    && o.background == v.background
                    && o.grid == v.grid
            })
        {
            return;
        }
        if same.is_none() {
            self.mesh(d, q, &v.mesh)
        }
        let [width, height] = size;
        if resize {
            self.targets = None;
            let attachment = |format, usage| {
                d.create_texture(&w::TextureDescriptor {
                    label: Some("Embedded viewport"),
                    size: w::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: w::TextureDimension::D2,
                    texture_binding_view_dimension: None,
                    format,
                    usage: w::TextureUsages::RENDER_ATTACHMENT | usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
            };
            let color = attachment(COLOR, w::TextureUsages::TEXTURE_BINDING);
            let depth = attachment(DEPTH, w::TextureUsages::empty());
            let bind = d.create_bind_group(&w::BindGroupDescriptor {
                label: Some("Surface color"),
                layout: &self.overlay.get_bind_group_layout(0),
                entries: &[w::BindGroupEntry {
                    binding: 1,
                    resource: w::BindingResource::TextureView(&color),
                }],
            });
            self.targets = Some(Targets {
                size,
                color,
                depth,
                bind,
            });
            self.stats.resizes += 1;
        }
        let mut bytes = [0u8; 96];
        for (slot, n) in bytes.chunks_exact_mut(4).zip(
            v.uniforms(width as f32 / height as f32)
                .into_iter()
                .flatten(),
        ) {
            slot.copy_from_slice(&n.to_le_bytes())
        }
        q.write_buffer(&self.params, 0, &bytes);
        self.stats.uniform_upload += 96;
        self.stats.renders += 1;
        let targets = self.targets.as_ref().unwrap();
        let lutara_core::Color(r, g, b, _) = v.background;
        let clear = w::Color {
            r: r as f64 / 255.,
            g: g as f64 / 255.,
            b: b as f64 / 255.,
            a: 1.,
        };
        let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
            color_attachments: &[Some(w::RenderPassColorAttachment {
                view: &targets.color,
                depth_slice: None,
                resolve_target: None,
                ops: w::Operations {
                    load: w::LoadOp::Clear(clear),
                    store: w::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(w::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(w::Operations {
                    load: w::LoadOp::Clear(1.),
                    store: w::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        let vb = self.vertices.as_ref().unwrap();
        let ib = self.indices.as_ref().unwrap();
        self.stats.bytes = width as u64 * height as u64 * 8 + vb.size() + ib.size() + 96;
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, vb.slice(..));
        pass.set_index_buffer(ib.slice(..), w::IndexFormat::Uint32);
        pass.draw_indexed(0..v.mesh.indices().len() as u32, 0, 0..1);
        self.current = Some(v.clone());
    }
    pub fn composite(&self, pass: &mut w::RenderPass<'_>, index: u32) {
        pass.set_pipeline(&self.overlay);
        pass.set_bind_group(0, &self.targets.as_ref().unwrap().bind, &[]);
        pass.draw(0..6, index..index + 1);
    }
}
