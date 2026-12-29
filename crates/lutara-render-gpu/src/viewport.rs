//! Up to 4 lazy color/depth 3D viewports sharing one 40 MiB logical budget.
//! Supports shaded indexed triangles, optional analytic wireframe overlay,
//! and picked-triangle highlight without requiring POLYGON_MODE_LINE.
use super::{quad_pipeline, upload, w};
use lutara_core::viewport::{Geometry, Viewport};
use std::sync::Arc;

const COLOR: w::TextureFormat = w::TextureFormat::Rgba8Unorm;
const DEPTH: w::TextureFormat = w::TextureFormat::Depth32Float;

const WIRE_WGSL: &str = r#"
struct Frame {
    x: vec4f, y: vec4f, z: vec4f, w: vec4f, rotation: vec4f, sun: vec4f,
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<uniform> tint: vec4f;
@vertex fn select_vs(@location(0) p: vec3f) -> @builtin(position) vec4f {
    let h = vec4f(p, 1.0);
    var clip = vec4f(dot(frame.x, h), dot(frame.y, h), dot(frame.z, h), dot(frame.w, h));
    clip.z = max(clip.z - 0.00025 * clip.w, 0.0);
    return clip;
}
@fragment fn select_fs() -> @location(0) vec4f {
    return vec4f(tint.rgb * tint.a, tint.a);
}
// Pull the existing indexed positions without expanding the mesh or duplicating shared edges.
@group(0) @binding(2) var<storage,read> vertices: array<f32>;
@group(0) @binding(3) var<storage,read> indices: array<u32>;
struct Wire {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(linear) bary: vec3f,
}
@vertex fn wire_vs(@builtin(vertex_index) i: u32) -> Wire {
    let base = indices[i] * 7u;
    let h = vec4f(vertices[base], vertices[base+1u], vertices[base+2u], 1.);
    let clip = vec4f(dot(frame.x,h),dot(frame.y,h),dot(frame.z,h),dot(frame.w,h));
    let corner = i % 3u;
    let bary = vec3f(
        select(0.0, 1.0, corner == 0u),
        select(0.0, 1.0, corner == 1u),
        select(0.0, 1.0, corner == 2u),
    );
    return Wire(clip, bary);
}
@fragment fn wire_fs(v: Wire) -> @location(0) vec4f {
    // Screen-space distance to the nearest edge. Fade subpixel triangles.
    let dx = dpdx(v.bary);
    let dy = dpdy(v.bary);
    let slope = sqrt(max(dx*dx + dy*dy,vec3f(1e-12)));
    let d = v.bary / slope;
    let fade = 1.-smoothstep(0.25,1.,max(slope.x,max(slope.y,slope.z)));
    let a = tint.a * fade * (1.-smoothstep(0.,1.05,min(d.x,min(d.y,d.z))));
    return vec4f(tint.rgb*a,a);
}
"#;

struct Targets {
    size: [u32; 2],
    color: w::TextureView,
    depth: w::TextureView,
    bind: w::BindGroup,
}

pub(super) struct ViewportPipelines {
    pipeline: w::RenderPipeline,
    wire_pipeline: w::RenderPipeline,
    select_pipeline: w::RenderPipeline,
    overlay: w::RenderPipeline,
}

impl ViewportPipelines {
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
                entry_point: Some("surface_vs"),
                compilation_options: Default::default(),
                buffers: &[Some(w::VertexBufferLayout {
                    array_stride: 28,
                    step_mode: w::VertexStepMode::Vertex,
                    attributes: &w::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Unorm8x4],
                })],
            },
            fragment: Some(w::FragmentState {
                module: &module,
                entry_point: Some("surface_fs"),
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
        drop(module);

        let wire_mod = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Lutara wireframe"),
            source: w::ShaderSource::Wgsl(WIRE_WGSL.into()),
        });
        let make_overlay_pipe = |label: &str, wire: bool| {
            device.create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some(label),
                layout: None,
                vertex: w::VertexState {
                    module: &wire_mod,
                    entry_point: Some(if wire { "wire_vs" } else { "select_vs" }),
                    compilation_options: Default::default(),
                    buffers: if wire {
                        &[]
                    } else {
                        &[Some(w::VertexBufferLayout {
                            array_stride: 28,
                            step_mode: w::VertexStepMode::Vertex,
                            attributes: &w::vertex_attr_array![0=>Float32x3],
                        })]
                    },
                },
                fragment: Some(w::FragmentState {
                    module: &wire_mod,
                    entry_point: Some(if wire { "wire_fs" } else { "select_fs" }),
                    compilation_options: Default::default(),
                    targets: &[Some(w::ColorTargetState {
                        format: COLOR,
                        blend: Some(w::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: w::ColorWrites::ALL,
                    })],
                }),
                primitive: w::PrimitiveState {
                    topology: w::PrimitiveTopology::TriangleList,
                    ..Default::default()
                },
                depth_stencil: Some(w::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(w::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let wire_pipeline = make_overlay_pipe("Lutara wireframe", true);
        let select_pipeline = make_overlay_pipe("Lutara triangle pick", false);
        drop(wire_mod);

        let overlay = quad_pipeline(
            device,
            format,
            concat!(
                include_str!("vertex.wgsl"),
                r#"
            @group(0) @binding(1) var surface_texture: texture_2d<f32>;
            @fragment fn viewport_composite(v: Vertex) -> @location(0) vec4f {
                return textureLoad(surface_texture,vec2i(v.mask_position),0);
            }"#
            ),
            "viewport_composite",
        );
        Self {
            pipeline,
            wire_pipeline,
            select_pipeline,
            overlay,
        }
    }
}

pub(super) struct Renderer {
    shared: Arc<ViewportPipelines>,
    vertices: Option<w::Buffer>,
    indices: Option<w::Buffer>,
    vb_shrink: lutara_core::StagedShrink,
    ib_shrink: lutara_core::StagedShrink,
    params: w::Buffer,
    tint_buf: w::Buffer,
    select_tint_buf: w::Buffer,
    bind: w::BindGroup,
    wire_bind: Option<w::BindGroup>,
    select_bind: w::BindGroup,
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
    pub fn new(device: &w::Device, shared: Arc<ViewportPipelines>) -> Self {
        let params = device.create_buffer(&w::BufferDescriptor {
            label: Some("Viewport transform"),
            size: 96,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let tint_buf = device.create_buffer(&w::BufferDescriptor {
            label: Some("Viewport wireframe tint"),
            size: 16,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let select_tint_buf = device.create_buffer(&w::BufferDescriptor {
            label: Some("Viewport selection tint"),
            size: 16,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Viewport transform bind"),
            layout: &shared.pipeline.get_bind_group_layout(0),
            entries: &[w::BindGroupEntry {
                binding: 0,
                resource: params.as_entire_binding(),
            }],
        });
        let make_tint_bind = |pipe: &w::RenderPipeline, buf: &w::Buffer| {
            device.create_bind_group(&w::BindGroupDescriptor {
                label: Some("Viewport overlay bind"),
                layout: &pipe.get_bind_group_layout(0),
                entries: &[
                    w::BindGroupEntry {
                        binding: 0,
                        resource: params.as_entire_binding(),
                    },
                    w::BindGroupEntry {
                        binding: 1,
                        resource: buf.as_entire_binding(),
                    },
                ],
            })
        };
        let wire_bind = None;
        let select_bind = make_tint_bind(&shared.select_pipeline, &select_tint_buf);
        Self {
            shared,
            vertices: None,
            indices: None,
            vb_shrink: lutara_core::StagedShrink::default(),
            ib_shrink: lutara_core::StagedShrink::default(),
            params,
            tint_buf,
            select_tint_buf,
            bind,
            wire_bind,
            select_bind,
            targets: None,
            current: None,
            stats: Stats::default(),
        }
    }

    fn mesh(
        &mut self,
        device: &w::Device,
        queue: &w::Queue,
        scratch: &mut Vec<u8>,
        geo: &Geometry,
    ) {
        scratch.clear();
        scratch.reserve(Self::packing_bytes(geo));
        for v in geo.vertices() {
            for n in v.position.into_iter().chain(v.normal) {
                scratch.extend(n.to_le_bytes())
            }
            let lutara_core::Color(r, g, b, a) = v.color;
            scratch.extend([r, g, b, a])
        }
        upload(
            device,
            queue,
            &mut self.vertices,
            scratch,
            w::BufferUsages::VERTEX | w::BufferUsages::STORAGE,
            0,
        );
        self.stats.mesh_upload += scratch.len() as u64;
        scratch.clear();
        for i in geo.indices() {
            scratch.extend(i.to_le_bytes())
        }
        upload(
            device,
            queue,
            &mut self.indices,
            scratch,
            w::BufferUsages::INDEX | w::BufferUsages::STORAGE,
            0,
        );
        self.stats.mesh_upload += scratch.len() as u64;
        scratch.clear();
        self.wire_bind = None;
    }

    fn ensure_wireframe(&mut self, device: &w::Device) {
        if self.wire_bind.is_none() {
            let buffers = [
                &self.params,
                &self.tint_buf,
                self.vertices.as_ref().unwrap(),
                self.indices.as_ref().unwrap(),
            ];
            self.wire_bind = Some(device.create_bind_group(&w::BindGroupDescriptor {
                label: Some("Viewport wire positions"),
                layout: &self.shared.wire_pipeline.get_bind_group_layout(0),
                entries: &std::array::from_fn::<_, 4, _>(|i| w::BindGroupEntry {
                    binding: i as u32,
                    resource: buffers[i].as_entire_binding(),
                }),
            }));
        }
    }

    /// Rounded device allocations, including the two overlay colors.
    pub fn required(geo: &Geometry, size: [u32; 2]) -> u64 {
        let (vb, ib) = Self::capacities(geo);
        u64::from(size[0]) * u64::from(size[1]) * 8 + vb + ib + 128
    }

    pub fn packing_bytes(geo: &Geometry) -> usize {
        (geo.vertices().len() * 28).max(geo.indices().len() * 4)
    }

    fn capacities(geo: &Geometry) -> (u64, u64) {
        (
            (geo.vertices().len() as u64 * 28).next_power_of_two(),
            (geo.indices().len() as u64 * 4).next_power_of_two(),
        )
    }

    pub fn projected_bytes(&self, geo: &Geometry, size: [u32; 2]) -> u64 {
        let (req_vb, req_ib) = Self::capacities(geo);
        let target_bytes = u64::from(size[0]) * u64::from(size[1]) * 8;
        let vb = self
            .vertices
            .as_ref()
            .map_or(0, w::Buffer::size)
            .max(req_vb);
        let ib = self.indices.as_ref().map_or(0, w::Buffer::size).max(req_ib);
        target_bytes + vb + ib + 128
    }

    pub fn force_trim(&mut self, geo: &Geometry) {
        let (vb, ib) = Self::capacities(geo);
        let over_vb = self.vertices.as_ref().is_some_and(|b| b.size() > vb);
        let over_ib = self.indices.as_ref().is_some_and(|b| b.size() > ib);
        if over_vb || over_ib {
            self.wire_bind = None;
            self.vertices = None;
            self.indices = None;
            self.current = None;
            self.vb_shrink.reset();
            self.ib_shrink.reset();
        }
    }

    /// Release shrinking slots before another viewport grows into the budget.
    pub fn trim(&mut self, geo: &Geometry, size: [u32; 2]) {
        if self.targets.as_ref().is_some_and(|t| t.size != size) {
            self.targets = None;
        }
        let (vb, ib) = Self::capacities(geo);
        let shrink_vb = self.vertices.as_ref().is_some_and(|b| {
            self.vb_shrink.evaluate(b.size() as usize, vb as usize)
                == lutara_core::ShrinkAction::Shrink
        });
        let shrink_ib = self.indices.as_ref().is_some_and(|b| {
            self.ib_shrink.evaluate(b.size() as usize, ib as usize)
                == lutara_core::ShrinkAction::Shrink
        });
        if shrink_vb || shrink_ib {
            self.wire_bind = None;
            self.vertices = None;
            self.indices = None;
            self.current = None;
            self.vb_shrink.reset();
            self.ib_shrink.reset();
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        &mut self,
        d: &w::Device,
        q: &w::Queue,
        spatial: &w::Buffer,
        encoder: &mut w::CommandEncoder,
        mesh_scratch: &mut Vec<u8>,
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
                    && o.wireframe == v.wireframe
                    && o.wireframe_color == v.wireframe_color
                    && o.selected_triangle == v.selected_triangle
                    && o.selection_color == v.selection_color
            })
        {
            return;
        }
        if same.is_none() {
            self.mesh(d, q, mesh_scratch, &v.mesh)
        }
        if v.wireframe {
            self.ensure_wireframe(d);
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
                layout: &self.shared.overlay.get_bind_group_layout(0),
                entries: &[
                    w::BindGroupEntry {
                        binding: 1,
                        resource: w::BindingResource::TextureView(&color),
                    },
                    w::BindGroupEntry {
                        binding: 2,
                        resource: spatial.as_entire_binding(),
                    },
                ],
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
        for (slot, n) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(
            v.uniforms(width as f32 / height as f32)
                .into_iter()
                .flatten(),
        ) {
            slot.copy_from_slice(&n.to_le_bytes())
        }
        q.write_buffer(&self.params, 0, &bytes);
        self.stats.uniform_upload += 96;

        let write_color = |buf: &w::Buffer, c: lutara_core::Color| {
            let mut b = [0u8; 16];
            for (i, ch) in [c.0, c.1, c.2, c.3].into_iter().enumerate() {
                b[i * 4..i * 4 + 4].copy_from_slice(&(f32::from(ch) / 255.0).to_le_bytes());
            }
            q.write_buffer(buf, 0, &b);
        };
        if v.wireframe {
            write_color(&self.tint_buf, v.wireframe_color);
            self.stats.uniform_upload += 16;
        }
        if v.selected_triangle.is_some() {
            write_color(&self.select_tint_buf, v.selection_color);
            self.stats.uniform_upload += 16;
        }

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

        self.stats.bytes = width as u64 * height as u64 * 8 + vb.size() + ib.size() + 128;
        pass.set_pipeline(&self.shared.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, vb.slice(..));
        pass.set_index_buffer(ib.slice(..), w::IndexFormat::Uint32);
        pass.draw_indexed(0..v.mesh.indices().len() as u32, 0, 0..1);

        if v.wireframe
            && let Some(bind) = &self.wire_bind
        {
            pass.set_pipeline(&self.shared.wire_pipeline);
            pass.set_bind_group(0, bind, &[]);
            pass.draw(0..v.mesh.indices().len() as u32, 0..1);
        }

        if let Some(tri) = v.selected_triangle {
            let start = u32::try_from(tri.saturating_mul(3)).unwrap_or(u32::MAX);
            if start.saturating_add(3) <= v.mesh.indices().len() as u32 {
                pass.set_pipeline(&self.shared.select_pipeline);
                pass.set_bind_group(0, &self.select_bind, &[]);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_index_buffer(ib.slice(..), w::IndexFormat::Uint32);
                pass.draw_indexed(start..start + 3, 0, 0..1);
            }
        }
        self.current = Some(v.clone());
    }

    pub fn composite(&self, pass: &mut w::RenderPass<'_>, index: u32) {
        pass.set_pipeline(&self.shared.overlay);
        pass.set_bind_group(0, &self.targets.as_ref().unwrap().bind, &[]);
        pass.draw(0..6, index..index + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::WIRE_WGSL;

    #[test]
    fn viewport_wgsl_entry_points_are_descriptive() {
        let surface_wgsl = include_str!("surface.wgsl");
        let overlay_wgsl = concat!(
            include_str!("vertex.wgsl"),
            "\n@group(0) @binding(1) var surface_texture: texture_2d<f32>;\n@fragment fn viewport_composite(v: Vertex) -> @location(0) vec4f { return textureLoad(surface_texture,vec2i(v.mask_position),0); }"
        );
        for (name, src, expected) in [
            (
                "surface.wgsl",
                surface_wgsl,
                &["surface_vs", "surface_fs"][..],
            ),
            (
                "viewport.rs::WIRE_WGSL",
                WIRE_WGSL,
                &["wire_vs", "wire_fs", "select_vs", "select_fs"],
            ),
            (
                "viewport.rs::overlay",
                overlay_wgsl,
                &["viewport_composite"],
            ),
        ] {
            assert!(
                !src.contains("fn main(") && !src.contains("fn main ("),
                "{name} must not define an ambiguous `main` WGSL entry point"
            );
            for ep in expected {
                let needle = format!("fn {ep}(");
                assert!(src.contains(&needle), "{name} missing entry point `{ep}`");
            }
        }
    }
}
