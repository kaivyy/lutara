use super::helpers::{
    begin_pass, bind, bind_glyphs, glyph_pipeline, quad_pipeline, sample_os_memory_domains,
    upload_partial_with_prefix,
};
use super::*;

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl SceneRenderer {
    pub(crate) fn new(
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
        let device_generation = next_device_generation();
        let device_lost = Arc::new(AtomicBool::new(false));
        attach_device_error_handlers(&device, Arc::clone(&device_lost), report_loss);
        Self::from_device(
            adapter,
            device,
            queue,
            policy,
            device_generation,
            device_lost,
            target,
            trace,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_device(
        adapter: &w::Adapter,
        device: w::Device,
        queue: w::Queue,
        policy: DevicePolicyInfo,
        device_generation: u64,
        device_lost: Arc<AtomicBool>,
        target: w::TextureFormat,
        trace: bool,
    ) -> Result<Self, String> {
        let validation = device.push_error_scope(w::ErrorFilter::Validation);
        let pipeline = quad_pipeline(
            &device,
            target,
            concat!(include_str!("vertex.wgsl"), include_str!("quad.wgsl")),
            "fs_main",
        );
        if let Some(error) = wait_for(validation.pop())? {
            return Err(format!("create ordered scene pipeline: {error}"));
        }
        let spatial_buf = device.create_buffer(&w::BufferDescriptor {
            label: Some("Lutara spatial table"),
            size: SPATIAL_TABLE_BYTES as u64,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let spatial_cache = [0u8; SPATIAL_TABLE_BYTES];
        queue.write_buffer(&spatial_buf, 0, &spatial_cache);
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
            device_generation,
            device_lost,
            pipeline,
            format: target,
            #[cfg(feature = "viewport-3d")]
            ports: Vec::new(),
            #[cfg(feature = "viewport-3d")]
            viewport_pipelines: None,
            #[cfg(feature = "viewport-3d")]
            mesh_scratch: Vec::new(),
            fx: None,
            accents: None,
            glyphs: None,
            custom: None,
            external: None,
            quads: None,
            quads_shrink: lutara_core::StagedShrink::default(),
            compact_glyphs: None,
            glyphs_shrink: lutara_core::StagedShrink::default(),
            masks: None,
            masks_shrink: lutara_core::StagedShrink::default(),
            spatial_buf,
            spatial_cache,
            style_buf: None,
            style_cache: Vec::new(),
            mask_binding: None,
            batch: Batch::default(),
            uploaded_viewport: None,
            last_upload_bytes: 0,
            trace,
        })
    }

    pub(crate) fn apply_rest_tier(&mut self, tier: RestTier) {
        match tier {
            RestTier::Active => {}
            RestTier::TrimUnused => {
                if !self.batch.plan.active()
                    && let Some(fx) = &mut self.fx
                {
                    fx.trim();
                }
                self.batch.trim_diff_caches();
            }
            RestTier::GiveBackUnused => {
                self.fx = None;
                self.accents = None;
                self.custom = None;
                self.batch.trim_diff_caches();
                self.uploaded_viewport = None;
                let _ = self.device.poll(w::PollType::Poll);
            }
            RestTier::GiveBackAll => {
                #[cfg(feature = "viewport-3d")]
                {
                    self.ports.clear();
                    self.viewport_pipelines = None;
                    self.mesh_scratch.clear();
                    self.mesh_scratch.shrink_to_fit();
                }
                self.fx = None;
                self.accents = None;
                self.glyphs = None;
                self.custom = None;
                self.external = None;
                self.quads = None;
                self.quads_shrink.reset();
                self.compact_glyphs = None;
                self.glyphs_shrink.reset();
                self.masks = None;
                self.masks_shrink.reset();
                self.style_buf = None;
                self.style_cache.clear();
                self.style_cache.shrink_to_fit();
                self.mask_binding = None;
                self.batch.release_all();
                self.uploaded_viewport = None;
                let _ = self.device.poll(w::PollType::Poll);
            }
        }
    }

    pub(crate) fn memory_domains(&self) -> MemoryDomainSnapshot {
        #[cfg(feature = "viewport-3d")]
        let port_bytes: u64 = self.ports.iter().map(|p| p.stats.bytes).sum::<u64>()
            + self.mesh_scratch.capacity() as u64;
        #[cfg(not(feature = "viewport-3d"))]
        let port_bytes: u64 = 0;

        let logical = self.quads.as_ref().map_or(0, w::Buffer::size)
            + self.compact_glyphs.as_ref().map_or(0, w::Buffer::size)
            + self.masks.as_ref().map_or(0, w::Buffer::size)
            + self.spatial_buf.size()
            + self.style_buf.as_ref().map_or(0, w::Buffer::size)
            + self.fx.as_ref().map_or(0, |f| f.bytes())
            + self.custom.as_ref().map_or(0, |c| c.bytes())
            + self.external.as_ref().map_or(0, |e| e.bytes())
            + port_bytes
            + self.batch.staging_bytes() as u64
            + self.style_cache.capacity() as u64;
        let alloc = self.allocator_report_summary();
        let (process_private_bytes, process_rss_bytes, driver_residency_bytes) =
            sample_os_memory_domains();
        MemoryDomainSnapshot {
            process_private_bytes,
            process_rss_bytes,
            framework_logical_bytes: logical,
            gpu_allocator_allocated_bytes: alloc.map(|a| a.total_allocated_bytes),
            gpu_allocator_reserved_bytes: alloc.map(|a| a.total_reserved_bytes),
            driver_residency_bytes,
        }
    }

    pub(crate) fn sync_spatial_table(&mut self, scene: &Scene, viewport: (u32, u32, f32)) -> usize {
        let (width, height, scale) = viewport;
        let groups = scene_spatial_groups(scene);
        let w_f = (width.max(1)) as f32;
        let h_f = (height.max(1)) as f32;
        let mut uploaded = 0usize;
        let active_slots = groups.len().min(MAX_SPATIAL_GROUPS);
        let mut run_start: Option<usize> = None;
        for slot_idx in 1..MAX_SPATIAL_GROUPS {
            let mut entry = [0u8; 32];
            if slot_idx < active_slots
                && let Some(g) = groups.get(slot_idx)
            {
                let phys_dx = (g.offset[0] as f32 * scale).round();
                let phys_dy = (g.offset[1] as f32 * scale).round();
                let ndc_dx = 2.0 * phys_dx / w_f;
                let ndc_dy = -2.0 * phys_dy / h_f;
                let (cl, ct, cr, cb) = if let Some(clip) = g.clip {
                    let [l, t, r, b] = clip.edges().map(|v| (v as f32 * scale).round());
                    (l, t, r, b)
                } else {
                    (0.0, 0.0, -1.0, -1.0)
                };
                for (i, val) in [ndc_dx, ndc_dy, phys_dx, phys_dy, cl, ct, cr, cb]
                    .into_iter()
                    .enumerate()
                {
                    entry[i * 4..i * 4 + 4].copy_from_slice(&val.to_le_bytes());
                }
            }
            let base = slot_idx * 32;
            if self.spatial_cache[base..base + 32] != entry {
                self.spatial_cache[base..base + 32].copy_from_slice(&entry);
                run_start.get_or_insert(base);
            } else if let Some(start) = run_start.take() {
                let len = base - start;
                self.queue.write_buffer(
                    &self.spatial_buf,
                    start as u64,
                    &self.spatial_cache[start..base],
                );
                uploaded += len;
            }
        }
        if let Some(start) = run_start {
            let end = MAX_SPATIAL_GROUPS * 32;
            self.queue.write_buffer(
                &self.spatial_buf,
                start as u64,
                &self.spatial_cache[start..end],
            );
            uploaded += end - start;
        }
        uploaded
    }

    /// Update changed 32-byte spatial-group translation slots in place without rebuilding
    /// or re-uploading scene geometry or glyph masks (`EXP-3`).
    pub(crate) fn update_spatial_offsets(&mut self, scene: &Scene) -> usize {
        let Some(viewport) = self.uploaded_viewport else {
            return 0;
        };
        let bytes = self.sync_spatial_table(scene, viewport);
        self.last_upload_bytes = bytes;
        if self.trace && bytes > 0 {
            eprintln!("spatial update_bytes={bytes}");
        }
        bytes
    }

    pub(crate) fn capabilities(&self) -> lutara_core::SurfaceCapabilities {
        lutara_core::SurfaceCapabilities::gpu_srgb(self.device.limits().max_texture_dimension_2d)
    }

    pub(crate) fn device_generation(&self) -> u64 {
        self.device_generation
    }

    pub(crate) fn is_device_lost(&self) -> bool {
        self.device_lost.load(Ordering::Acquire)
    }

    pub(crate) fn allocator_report_summary(&self) -> Option<AllocatorReportSummary> {
        allocator_report_summary(&self.device)
    }

    pub(crate) fn register_external_rgba(
        &mut self,
        id: u64,
        revision: u64,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        if self.is_device_lost() {
            return Err("cannot register external RGBA texture on lost GPU device".into());
        }
        let ext = self.external.get_or_insert_with(|| {
            Box::new(custom::ExternalCompositor::new(
                &self.device,
                self.format,
                self.device_generation,
            ))
        });
        ext.register_rgba(&self.device, &self.queue, id, revision, width, height, rgba)
    }

    #[cfg_attr(not(feature = "window"), allow(dead_code))]
    pub(crate) fn unregister_external(&mut self, id: u64) {
        if let Some(ext) = &mut self.external {
            ext.unregister(id);
        }
    }

    pub(crate) fn register_external_texture_view(
        &mut self,
        id: u64,
        revision: u64,
        view: Arc<w::TextureView>,
    ) {
        let _ = self.register_external_texture_view_for_generation(
            self.device_generation,
            id,
            revision,
            view,
        );
    }

    pub(crate) fn register_external_texture_view_for_generation(
        &mut self,
        device_generation: u64,
        id: u64,
        revision: u64,
        view: Arc<w::TextureView>,
    ) -> Result<(), String> {
        if self.is_device_lost() {
            return Err("cannot register external texture view on lost GPU device".into());
        }
        if device_generation != self.device_generation {
            return Err(format!(
                "stale external texture device generation {device_generation} (active {})",
                self.device_generation
            ));
        }
        let ext = self.external.get_or_insert_with(|| {
            Box::new(custom::ExternalCompositor::new(
                &self.device,
                self.format,
                self.device_generation,
            ))
        });
        ext.register_texture_view(&self.device, device_generation, id, revision, view)
    }

    /// One packed quad per admitted command. Patch colors and accent records in place.
    pub(crate) fn update_colors(&mut self, scene: &Scene) -> usize {
        let paint = scene_paint(scene);
        let motion = scene_motion(scene);
        if self.uploaded_viewport.is_none()
            || self.batch.paint_count != paint.len()
            || (!motion.is_empty() && self.batch.quad_index_map.len() != paint.len())
        {
            self.uploaded_viewport = None;
            return 0;
        }
        let data = &mut self.batch.quads;
        let index_map = &self.batch.quad_index_map;
        let mut extra = 0;
        let mut first = data.len();
        let mut end = 0;
        for &(_, index, _) in motion {
            let qidx = if index_map.is_empty() {
                (index * QUAD_BYTES < data.len()).then_some(index)
            } else {
                index_map
                    .get(index)
                    .copied()
                    .filter(|&q| q != u32::MAX)
                    .map(|q| q as usize)
            };
            let Some(qidx) = qidx else {
                self.uploaded_viewport = None;
                return 0;
            };
            let Color(r, g, b, a) = match paint[index] {
                Paint::Effect {
                    effect: Effect::Accent(ref field),
                    ..
                } => {
                    let word = qidx * QUAD_BYTES + 36;
                    let offset =
                        u32::from_le_bytes(data[word..word + 4].try_into().unwrap()) as usize * 4;
                    extra += accent::patch(
                        &self.queue,
                        self.masks.as_ref().unwrap(),
                        &mut self.batch.masks,
                        &mut self.batch.prev_masks,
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
                    let word = qidx * QUAD_BYTES + 36;
                    let offset =
                        u32::from_le_bytes(data[word..word + 4].try_into().unwrap()) as usize;
                    let mask_w = (u32::from_le_bytes(data[word + 4..word + 8].try_into().unwrap())
                        & 0x00ff_ffff) as usize;
                    let mask_h =
                        u32::from_le_bytes(data[word + 8..word + 12].try_into().unwrap()) as usize;
                    let padded = coverage.len().next_multiple_of(4);
                    if mask_w.saturating_mul(mask_h) == coverage.len()
                        && offset.is_multiple_of(4)
                        && offset + padded <= self.batch.masks.len()
                        && let Some(masks_buf) = self.masks.as_ref()
                    {
                        let masks_len = self.batch.masks.len();
                        let packed = &mut self.batch.masks[offset..offset + padded];
                        let (previous, padding) = packed.split_at_mut(coverage.len());
                        if previous != coverage.as_ref() {
                            previous.copy_from_slice(coverage);
                            padding.fill(0);
                            self.queue.write_buffer(masks_buf, offset as u64, packed);
                            if self.batch.prev_masks.len() == masks_len {
                                self.batch.prev_masks[offset..offset + padded]
                                    .copy_from_slice(packed);
                            }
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
            let offset = qidx * QUAD_BYTES + 32;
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
        if self.batch.prev_quads.len() == data.len() {
            self.batch.prev_quads[first..end].copy_from_slice(&data[first..end]);
        }
        if self.trace {
            eprintln!("motion upload_bytes={} mask_upload_bytes=0", end - first)
        }
        end - first + extra
    }

    pub(crate) fn record(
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
            uploaded += self.sync_spatial_table(scene, viewport);
            if !self.batch.quads.is_empty()
                || !self.batch.compact_glyphs.is_empty()
                || self.batch.plan.active()
            {
                if !self.batch.quads.is_empty() {
                    let (grew_q, bytes_q, _) = upload_partial_with_prefix(
                        &self.device,
                        &self.queue,
                        &mut self.quads,
                        &self.batch.quads,
                        &mut self.batch.prev_quads,
                        w::BufferUsages::VERTEX,
                        0,
                        Some(&mut self.quads_shrink),
                    );
                    allocations += u32::from(grew_q);
                    uploaded += bytes_q;
                }
                if !self.batch.compact_glyphs.is_empty() {
                    let (grew_g, bytes_g, _) = upload_partial_with_prefix(
                        &self.device,
                        &self.queue,
                        &mut self.compact_glyphs,
                        &self.batch.compact_glyphs,
                        &mut self.batch.prev_compact_glyphs,
                        w::BufferUsages::VERTEX,
                        0,
                        Some(&mut self.glyphs_shrink),
                    );
                    allocations += u32::from(grew_g);
                    uploaded += bytes_g;
                }
                let (grew, bytes_m, first_m) = upload_partial_with_prefix(
                    &self.device,
                    &self.queue,
                    &mut self.masks,
                    &self.batch.masks,
                    &mut self.batch.prev_masks,
                    w::BufferUsages::STORAGE,
                    reusable,
                    Some(&mut self.masks_shrink),
                );
                let storage = self.masks.as_ref().unwrap();
                if grew || self.mask_binding.is_none() {
                    allocations += u32::from(grew);
                    self.mask_binding = Some(bind(
                        &self.device,
                        &self.pipeline,
                        storage,
                        &self.spatial_buf,
                    ));
                    if let Some(p) = &mut self.accents {
                        p.bind = bind(&self.device, &p.pipeline, storage, &self.spatial_buf);
                    }
                    if let (Some(g), Some(sb)) = (&mut self.glyphs, &self.style_buf) {
                        g.bind =
                            bind_glyphs(&self.device, &g.pipeline, storage, sb, &self.spatial_buf);
                    }
                }
                if !self.batch.accents.is_empty() && self.accents.is_none() {
                    let validation = self.device.push_error_scope(w::ErrorFilter::Validation);
                    let pipeline = quad_pipeline(
                        &self.device,
                        self.format,
                        concat!(include_str!("vertex.wgsl"), include_str!("accent.wgsl")),
                        "accent_main",
                    );
                    if let Some(err) = wait_for(validation.pop())? {
                        return Err(format!("accent shader: {err}"));
                    }
                    self.accents = Some(Box::new(accent::Pipeline {
                        bind: bind(&self.device, &pipeline, storage, &self.spatial_buf),
                        pipeline,
                    }));
                }
                if !self.batch.compact_glyphs.is_empty() {
                    let style_buf_created = self.style_buf.is_none();
                    let style_buf = self.style_buf.get_or_insert_with(|| {
                        self.device.create_buffer(&w::BufferDescriptor {
                            label: Some("Lutara glyph style table"),
                            size: STYLE_TABLE_BYTES as u64,
                            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
                            mapped_at_creation: false,
                        })
                    });
                    if self.style_cache.len() != STYLE_TABLE_BYTES {
                        self.style_cache.resize(STYLE_TABLE_BYTES, 0);
                    }
                    let mut style_lo = STYLE_TABLE_BYTES;
                    let mut style_hi = 0usize;
                    for (idx, &Color(r, g, b, a)) in self.batch.styles.iter().enumerate() {
                        let base = idx * 16;
                        let mut slot = [0u8; 16];
                        for (c, val) in [r, g, b, a].into_iter().enumerate() {
                            slot[c * 4..c * 4 + 4]
                                .copy_from_slice(&(f32::from(val) / 255.0).to_le_bytes());
                        }
                        if style_buf_created || self.style_cache[base..base + 16] != slot {
                            self.style_cache[base..base + 16].copy_from_slice(&slot);
                            style_lo = style_lo.min(base);
                            style_hi = style_hi.max(base + 16);
                        }
                    }
                    if style_lo < style_hi {
                        self.queue.write_buffer(
                            style_buf,
                            style_lo as u64,
                            &self.style_cache[style_lo..style_hi],
                        );
                        uploaded += style_hi - style_lo;
                    }
                    if self.glyphs.is_none() {
                        let validation = self.device.push_error_scope(w::ErrorFilter::Validation);
                        let pipeline = glyph_pipeline(&self.device, self.format);
                        if let Some(err) = wait_for(validation.pop())? {
                            return Err(format!("compact glyph shader: {err}"));
                        }
                        self.glyphs = Some(Box::new(GlyphPipeline {
                            bind: bind_glyphs(
                                &self.device,
                                &pipeline,
                                storage,
                                style_buf,
                                &self.spatial_buf,
                            ),
                            pipeline,
                        }));
                    }
                }
                uploaded += bytes_m;
                uploaded_images = if bytes_m > 0 && first_m < self.batch.image_bytes {
                    self.batch.image_bytes - first_m
                } else {
                    0
                };
            }
            #[cfg(feature = "viewport-3d")]
            {
                let needed = self.batch.ports.len();
                if needed == 0 {
                    self.ports.clear();
                    self.mesh_scratch.clear();
                } else {
                    const VIEWPORT_CAP_BYTES: u64 = 40 * 1024 * 1024;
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
                    if bytes + scratch as u64 > VIEWPORT_CAP_BYTES {
                        return Err(
                            "combined physical viewport targets and buffers exceed 40 MiB".into(),
                        );
                    }
                    self.ports.truncate(needed);
                    for (port, &(_, i, size)) in self.ports.iter_mut().zip(&self.batch.ports) {
                        port.trim(&placements[i].view.mesh, size);
                    }
                    let mut projected = scratch as u64;
                    for (slot_idx, &(_, i, size)) in self.batch.ports.iter().enumerate() {
                        projected += self.ports.get(slot_idx).map_or_else(
                            || viewport::Renderer::required(&placements[i].view.mesh, size),
                            |port| port.projected_bytes(&placements[i].view.mesh, size),
                        );
                    }
                    if projected > VIEWPORT_CAP_BYTES {
                        for (port, &(_, i, _)) in self.ports.iter_mut().zip(&self.batch.ports) {
                            port.force_trim(&placements[i].view.mesh);
                        }
                    }
                    while self.ports.len() < needed {
                        let shared = Arc::clone(self.viewport_pipelines.get_or_insert_with(|| {
                            Arc::new(viewport::ViewportPipelines::new(&self.device, self.format))
                        }));
                        self.ports
                            .push(viewport::Renderer::new(&self.device, shared));
                    }
                    for (slot_idx, &(_, placement_idx, size)) in self.batch.ports.iter().enumerate()
                    {
                        let p = &placements[placement_idx];
                        let port = &mut self.ports[slot_idx];
                        let before = port.stats;
                        port.prepare(
                            &self.device,
                            &self.queue,
                            &self.spatial_buf,
                            encoder,
                            &mut self.mesh_scratch,
                            &p.view,
                            size,
                        );
                        uploaded += (port.stats.mesh_upload - before.mesh_upload
                            + port.stats.uniform_upload
                            - before.uniform_upload) as usize;
                    }
                    if self.mesh_scratch.capacity() > scratch.saturating_mul(4).max(16 * 1024) {
                        self.mesh_scratch.shrink_to(scratch);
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
                    self.device_generation,
                )));
            }
            self.uploaded_viewport = Some(viewport);
            self.last_upload_bytes = uploaded;
        } else {
            self.last_upload_bytes = 0;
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
            let (port_count, viewport_pipes) = (
                self.ports.len(),
                usize::from(self.viewport_pipelines.is_some()) * 4,
            );
            #[cfg(not(feature = "viewport-3d"))]
            let (port_count, viewport_pipes) = (0, 0);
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
                "resources repack={rebuilt} upload_bytes={uploaded} new_buffers={allocations} quads={} compact_glyphs={} unique_masks={} mask_bytes={} staging_capacity_bytes={} buffer_bytes={} pipelines={} owned_textures={} frame_bytes={} image_bytes={} image_upload_bytes={uploaded_images}",
                self.batch.quads.len() / QUAD_BYTES,
                self.batch.compact_glyphs.len() / COMPACT_GLYPH_BYTES,
                self.batch.unique_masks,
                self.batch
                    .masks
                    .len()
                    .saturating_sub(4 + self.batch.image_bytes),
                self.batch.staging_bytes(),
                self.quads.as_ref().map_or(0, w::Buffer::size)
                    + self.compact_glyphs.as_ref().map_or(0, w::Buffer::size)
                    + self.masks.as_ref().map_or(0, w::Buffer::size)
                    + self.spatial_buf.size()
                    + self.style_buf.as_ref().map_or(0, w::Buffer::size),
                (if active || self.fx.is_some() { 4 } else { 1 })
                    + usize::from(self.accents.is_some())
                    + usize::from(self.glyphs.is_some())
                    + viewport_pipes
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
        let compact_glyphs_buf = self.compact_glyphs.as_ref();
        let mask_binding = self.mask_binding.as_ref();
        let accents_pipe = self.accents.as_deref();
        let glyphs_pipe = self.glyphs.as_deref();
        #[cfg(feature = "viewport-3d")]
        let ports_slice = &self.ports;
        let batch = &self.batch;
        let trace = self.trace;
        let mut uniform_upload = 0;
        let mut frame_cleared = false;
        let mut custom_cache = self.custom.as_deref_mut();
        let mut external_comp = self.external.as_deref_mut();

        let mut base = |encoder: &mut w::CommandEncoder,
                        range: std::ops::Range<u32>,
                        target: Option<(&w::TextureView, [u32; 2])>| {
            let has_glyphs = target.is_none() && batch.has_glyphs_in(range.start, range.end);
            if range.is_empty()
                && !has_glyphs
                && target.is_none()
                && (range.start > 0 || frame_cleared)
            {
                return;
            }
            let (target_view, load, layer_size) = if let Some((tv, sz)) = target {
                (tv, w::LoadOp::Clear(w::Color::TRANSPARENT), Some(sz))
            } else {
                let load = if range.start == 0 && !frame_cleared {
                    frame_cleared = true;
                    if let Some(Color(r, g, b, _)) = batch.clear_color {
                        let is_srgb = self.format != self.format.remove_srgb_suffix();
                        let ch = |c: u8| {
                            let s = f64::from(c) / 255.0;
                            if is_srgb {
                                if s <= 0.04045 {
                                    s / 12.92
                                } else {
                                    ((s + 0.055) / 1.055).powf(2.4)
                                }
                            } else {
                                s
                            }
                        };
                        w::LoadOp::Clear(w::Color {
                            r: ch(r),
                            g: ch(g),
                            b: ch(b),
                            a: 1.0,
                        })
                    } else {
                        w::LoadOp::Clear(w::Color::TRANSPARENT)
                    }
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
            if !range.is_empty() || has_glyphs {
                let mut bound_kind: u8 = 0;
                let mut bound_pipe_state: u8 = 0; // 0=none, 1=base, 2=accent, 3=glyph, 4=special
                let mut draws = 0u32;
                let mut draw_quad_span =
                    |pass: &mut w::RenderPass<'_>,
                     span_start: u32,
                     span_end: u32,
                     bound_kind: &mut u8,
                     bound_pipe_state: &mut u8,
                     draws: &mut u32| {
                        if span_start >= span_end {
                            return;
                        }
                        if *bound_kind != 1 {
                            pass.set_vertex_buffer(0, quads_buf.unwrap().slice(..));
                            *bound_kind = 1;
                        }
                        let mut first = span_start;
                        let mut draw_chunk =
                            |pass: &mut w::RenderPass<'_>, start: u32, end: u32, lit: bool| {
                                if start >= end {
                                    return;
                                }
                                let want_state = if lit { 2 } else { 1 };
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
                                    for (slot_idx, &(qidx, _, _)) in batch.ports.iter().enumerate()
                                    {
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
                                                && next_special.is_none_or(|(best, _, _)| {
                                                    slot.quad_index < best
                                                })
                                            {
                                                next_special = Some((slot.quad_index, 1, cidx));
                                            }
                                        }
                                        for (eidx, slot) in batch.externals.iter().enumerate() {
                                            if slot.quad_index >= cur
                                                && slot.quad_index < end
                                                && next_special.is_none_or(|(best, _, _)| {
                                                    slot.quad_index < best
                                                })
                                            {
                                                next_special = Some((slot.quad_index, 2, eidx));
                                            }
                                        }
                                    }
                                    if let Some((qidx, kind, idx)) = next_special {
                                        if cur < qidx {
                                            if *bound_pipe_state != want_state {
                                                pass.set_pipeline(pipeline);
                                                pass.set_bind_group(0, binding, &[]);
                                                *bound_pipe_state = want_state;
                                            }
                                            pass.draw(0..6, cur..qidx);
                                            *draws += 1;
                                        }
                                        match kind {
                                            #[cfg(feature = "viewport-3d")]
                                            0 => {
                                                ports_slice[idx].composite(pass, qidx);
                                                *bound_pipe_state = 4;
                                                *draws += 1;
                                            }
                                            1 => {
                                                let drawn =
                                                    custom_cache.as_deref_mut().is_some_and(|c| {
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
                                                    if *bound_pipe_state != want_state {
                                                        pass.set_pipeline(pipeline);
                                                        pass.set_bind_group(0, binding, &[]);
                                                        *bound_pipe_state = want_state;
                                                    }
                                                    pass.draw(0..6, qidx..qidx + 1);
                                                } else {
                                                    *bound_pipe_state = 4;
                                                }
                                                *draws += 1;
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
                                                if status == lutara_core::InteropStatus::Unsupported
                                                {
                                                    if *bound_pipe_state != want_state {
                                                        pass.set_pipeline(pipeline);
                                                        pass.set_bind_group(0, binding, &[]);
                                                        *bound_pipe_state = want_state;
                                                    }
                                                    pass.draw(0..6, qidx..qidx + 1);
                                                } else {
                                                    *bound_pipe_state = 4;
                                                }
                                                *draws += 1;
                                            }
                                            _ => {}
                                        }
                                        cur = qidx + 1;
                                    } else {
                                        if *bound_pipe_state != want_state {
                                            pass.set_pipeline(pipeline);
                                            pass.set_bind_group(0, binding, &[]);
                                            *bound_pipe_state = want_state;
                                        }
                                        pass.draw(0..6, cur..end);
                                        *draws += 1;
                                        break;
                                    }
                                }
                            };
                        for span in &batch.accents {
                            if span.end <= first {
                                continue;
                            }
                            if span.start >= span_end {
                                break;
                            }
                            draw_chunk(pass, first, span.start, false);
                            draw_chunk(pass, first.max(span.start), span.end.min(span_end), true);
                            first = span.end;
                        }
                        draw_chunk(pass, first, span_end, false);
                    };

                let mut cur_q = range.start;
                if has_glyphs {
                    let gp = glyphs_pipe.unwrap();
                    let gb = compact_glyphs_buf.unwrap();
                    for run in &batch.glyph_runs {
                        if run.before_quad < range.start {
                            continue;
                        }
                        if run.before_quad > range.end {
                            break;
                        }
                        if cur_q < run.before_quad {
                            draw_quad_span(
                                &mut pass,
                                cur_q,
                                run.before_quad,
                                &mut bound_kind,
                                &mut bound_pipe_state,
                                &mut draws,
                            );
                            cur_q = run.before_quad;
                        }
                        if bound_kind != 2 {
                            pass.set_vertex_buffer(0, gb.slice(..));
                            bound_kind = 2;
                        }
                        if bound_pipe_state != 3 {
                            pass.set_pipeline(&gp.pipeline);
                            pass.set_bind_group(0, &gp.bind, &[]);
                            bound_pipe_state = 3;
                        }
                        pass.draw(0..6, run.start..run.end);
                        draws += 1;
                    }
                }
                if cur_q < range.end {
                    draw_quad_span(
                        &mut pass,
                        cur_q,
                        range.end,
                        &mut bound_kind,
                        &mut bound_pipe_state,
                        &mut draws,
                    );
                }
                if trace {
                    eprintln!(
                        "base_pass draws={draws} accent_runs={} glyph_runs={}",
                        batch.accents.len(),
                        batch.glyph_runs.len()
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
