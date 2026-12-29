use super::*;

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[derive(Default)]
pub(crate) struct Batch {
    #[cfg(feature = "viewport-3d")]
    pub(crate) ports: Vec<(u32, usize, [u32; 2])>,
    pub(crate) plan: glass::Plan,
    pub(crate) quads: Vec<u8>,
    pub(crate) prev_quads: Vec<u8>,
    pub(crate) compact_glyphs: Vec<u8>,
    pub(crate) prev_compact_glyphs: Vec<u8>,
    pub(crate) glyph_runs: Vec<GlyphRun>,
    pub(crate) styles: Vec<Color>,
    pub(crate) masks: Vec<u8>,
    pub(crate) prev_masks: Vec<u8>,
    pub(crate) mask_dedup: std::collections::HashMap<(usize, usize), u32>,
    pub(crate) quad_index_map: Vec<u32>,
    pub(crate) motion_indices: Vec<usize>,
    pub(crate) paint_count: usize,
    pub(crate) unique_masks: usize,
    pub(crate) image_bytes: usize,
    pub(crate) clear_color: Option<Color>,
    pub(crate) accents: Vec<std::ops::Range<u32>>,
    pub(crate) customs: Vec<custom::CustomDrawSlot>,
    pub(crate) externals: Vec<custom::ExternalDrawSlot>,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl Batch {
    pub(crate) fn has_glyphs_in(&self, start: u32, end: u32) -> bool {
        self.glyph_runs
            .iter()
            .any(|r| r.before_quad >= start && r.before_quad <= end)
    }

    pub(crate) fn staging_bytes(&self) -> usize {
        self.quads.capacity()
            + self.prev_quads.capacity()
            + self.compact_glyphs.capacity()
            + self.prev_compact_glyphs.capacity()
            + self.masks.capacity()
            + self.prev_masks.capacity()
            + self.quad_index_map.capacity() * std::mem::size_of::<u32>()
            + self.glyph_runs.capacity() * std::mem::size_of::<GlyphRun>()
    }

    pub(crate) fn trim_diff_caches(&mut self) {
        self.prev_quads.clear();
        self.prev_quads.shrink_to_fit();
        self.prev_compact_glyphs.clear();
        self.prev_compact_glyphs.shrink_to_fit();
        self.prev_masks.clear();
        self.prev_masks.shrink_to_fit();
        self.mask_dedup.clear();
        self.mask_dedup.shrink_to_fit();
    }

    pub(crate) fn release_all(&mut self) {
        self.quads.clear();
        self.quads.shrink_to_fit();
        self.compact_glyphs.clear();
        self.compact_glyphs.shrink_to_fit();
        self.masks.clear();
        self.masks.shrink_to_fit();
        self.glyph_runs.clear();
        self.glyph_runs.shrink_to_fit();
        self.styles.clear();
        self.styles.shrink_to_fit();
        self.quad_index_map.clear();
        self.quad_index_map.shrink_to_fit();
        self.motion_indices.clear();
        self.motion_indices.shrink_to_fit();
        self.accents.clear();
        self.accents.shrink_to_fit();
        self.customs.clear();
        self.customs.shrink_to_fit();
        self.externals.clear();
        self.externals.shrink_to_fit();
        #[cfg(feature = "viewport-3d")]
        {
            self.ports.clear();
            self.ports.shrink_to_fit();
        }
        self.plan.reset();
        self.paint_count = 0;
        self.unique_masks = 0;
        self.image_bytes = 0;
        self.clear_color = None;
        self.trim_diff_caches();
    }

    pub(crate) fn style_index(&mut self, color: Color) -> Option<u32> {
        if let Some(pos) = self.styles.iter().position(|&c| c == color) {
            return Some(pos as u32);
        }
        if self.styles.len() >= STYLE_TABLE_SLOTS {
            return None;
        }
        let idx = self.styles.len() as u32;
        self.styles.push(color);
        Some(idx)
    }

    pub(crate) fn push_mask_dedup(
        &mut self,
        coverage: &Arc<[u8]>,
        allow_dedup: bool,
    ) -> Result<u32, String> {
        let key = (coverage.as_ptr() as usize, coverage.len());
        if allow_dedup && let Some(&existing) = self.mask_dedup.get(&key) {
            return Ok(existing);
        }
        let padded = coverage.len().next_multiple_of(4);
        let offset = self.masks.len();
        if offset + padded > MAX_UPLOAD {
            return Err("scene exceeds 4 MiB combined glyph and image upload budget".into());
        }
        self.masks.extend_from_slice(coverage);
        self.masks.resize(offset + padded, 0);
        let off_u32 = offset as u32;
        if allow_dedup {
            self.mask_dedup.insert(key, off_u32);
        }
        self.unique_masks += 1;
        Ok(off_u32)
    }

    pub(crate) fn pack(
        &mut self,
        scene: &Scene,
        (width, height, scale): (u32, u32, f32),
    ) -> Result<usize, String> {
        self.quads.clear();
        self.compact_glyphs.clear();
        self.glyph_runs.clear();
        self.styles.clear();
        self.mask_dedup.clear();
        self.quad_index_map.clear();
        self.motion_indices.clear();
        self.plan.reset();
        #[cfg(feature = "viewport-3d")]
        {
            self.ports.clear();
        }
        self.accents.clear();
        self.customs.clear();
        self.externals.clear();
        self.unique_masks = 0;
        self.clear_color = None;

        let cmds = scene_paint(scene);
        self.paint_count = cmds.len();
        let motion = scene_motion(scene);
        if !motion.is_empty() {
            self.motion_indices
                .extend(motion.iter().map(|&(_, i, _)| i));
            self.motion_indices.sort_unstable();
            self.motion_indices.dedup();
            self.quad_index_map.resize(cmds.len(), u32::MAX);
        }
        let spatial_ids = scene_paint_spatial_ids(scene);

        // Keep RGBA at the front of the storage buffer. A text-only change
        // can then upload just the suffix. Failed packs invalidate reuse.
        let previous = std::mem::take(&mut self.image_bytes);
        let mut reusable = 0;
        let mut image_offset = 0;
        // A solid-only batch also needs a nonempty storage binding.
        self.masks.resize(scene.image_bytes() + 4, 0);
        let physical = |value: i32| (value as f32 * scale).round();
        let mut active_layer: Option<(usize, [f32; 2], [f32; 2])> = None;
        for (slot, cmd) in cmds.iter().enumerate() {
            let sid = spatial_ids.get(slot).copied().unwrap_or(0) & 63;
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
            let (screen, color, uv, mut mask, corner) = match cmd {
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
                    continue;
                }
                Paint::Effect {
                    effect: Effect::LayerEnd,
                    ..
                } => {
                    let index = (self.quads.len() / QUAD_BYTES) as u32;
                    if let Some((job_idx, _, _)) = active_layer.take() {
                        self.plan.close_layer(job_idx, index);
                    }
                    continue;
                }
                Paint::Solid(bounds, color) => {
                    let is_motion = self.motion_indices.binary_search(&slot).is_ok();
                    #[cfg(feature = "viewport-3d")]
                    let is_port = scene.placements().iter().any(|p| p.index == slot);
                    #[cfg(not(feature = "viewport-3d"))]
                    let is_port = false;
                    if !is_port && !is_motion && active_layer.is_none() {
                        if color.3 == 0 {
                            continue;
                        }
                        if sid == 0 {
                            let [l, t, r, b] = bounds.edges().map(physical);
                            if r <= 0.0 || b <= 0.0 || l >= width as f32 || t >= height as f32 {
                                continue;
                            }
                            if slot == 0
                                && color.3 == 255
                                && l <= 0.0
                                && t <= 0.0
                                && r >= width as f32
                                && b >= height as f32
                            {
                                self.clear_color = Some(*color);
                                continue;
                            }
                        }
                    }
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
                    let is_motion = self.motion_indices.binary_search(&slot).is_ok();
                    if !is_motion && active_layer.is_none() && sid == 0 {
                        let [vl, vt, vr, vb] = visible.edges().map(physical);
                        if vr <= 0.0 || vb <= 0.0 || vl >= width as f32 || vt >= height as f32 {
                            match cmd {
                                Paint::Effect {
                                    effect: Effect::Backdrop(_, _),
                                    ..
                                } => {}
                                _ => continue,
                            }
                        }
                    }
                    if !is_motion && matches!(cmd, Paint::Rounded { .. }) && color.3 == 0 {
                        continue;
                    }
                    if !is_motion
                        && let Paint::Effect {
                            effect: Effect::Shadow(_) | Effect::Border(_),
                            ..
                        } = cmd
                        && color.3 == 0
                    {
                        continue;
                    }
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
                    let slot_slice = &mut self.masks[image_offset..end];
                    let pixels = image_pixels(image);
                    if reusable == image_offset && end <= previous && slot_slice == pixels {
                        reusable = end;
                    } else {
                        slot_slice.copy_from_slice(pixels);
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
                    let is_motion = self.motion_indices.binary_search(&slot).is_ok();
                    let [bl, bt, br, bb] = bounds.edges();
                    let mw = (br - bl) as u32;
                    let mh = (bb - bt) as u32;
                    let offset = self.push_mask_dedup(coverage, !is_motion)?;
                    if active_layer.is_none()
                        && !is_motion
                        && visible == *bounds
                        && mw > 0
                        && mh > 0
                        && mw <= 0xFFFF
                        && mh <= 0xFFFF
                        && let Some(style_idx) = self.style_index(*color)
                    {
                        if self.compact_glyphs.len() + COMPACT_GLYPH_BYTES > MAX_UPLOAD {
                            return Err("scene exceeds 4 MiB compact glyph upload budget".into());
                        }
                        let g_idx = (self.compact_glyphs.len() / COMPACT_GLYPH_BYTES) as u32;
                        let before_quad = (self.quads.len() / QUAD_BYTES) as u32;
                        let mut gbuf = [0u8; COMPACT_GLYPH_BYTES];
                        for (i, value) in screen.into_iter().enumerate() {
                            gbuf[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
                        }
                        gbuf[16..20].copy_from_slice(&offset.to_le_bytes());
                        let wh = (mw & 0xFFFF) | ((mh & 0xFFFF) << 16);
                        gbuf[20..24].copy_from_slice(&wh.to_le_bytes());
                        let style_spatial = (style_idx & 63) | (u32::from(sid) << 8);
                        gbuf[24..28].copy_from_slice(&style_spatial.to_le_bytes());
                        self.compact_glyphs.extend_from_slice(&gbuf);
                        if let Some(last) = self.glyph_runs.last_mut()
                            && last.before_quad == before_quad
                            && last.end == g_idx
                        {
                            last.end = g_idx + 1;
                        } else {
                            self.glyph_runs.push(GlyphRun {
                                before_quad,
                                start: g_idx,
                                end: g_idx + 1,
                            });
                        }
                        continue;
                    }
                    let uv = source_rect(visible, *bounds);
                    let mask = [offset, mw, mh];
                    (screen, *color, uv, mask, [0.0; 3])
                }
            };
            if sid != 0 {
                mask[1] = (mask[1] & 0x00ff_ffff) | (u32::from(sid) << 24);
            }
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
            let quad_idx = (self.quads.len() / QUAD_BYTES) as u32;
            if let Some(slot_ref) = self.quad_index_map.get_mut(slot) {
                *slot_ref = quad_idx;
            }
            let mut qbuf = [0u8; QUAD_BYTES];
            for (i, value) in screen.into_iter().chain(uv).enumerate() {
                qbuf[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
            }
            let Color(r, g, b, a) = color;
            qbuf[32..36].copy_from_slice(&[r, g, b, a]);
            for (i, value) in mask.into_iter().enumerate() {
                qbuf[36 + i * 4..40 + i * 4].copy_from_slice(&value.to_le_bytes());
            }
            for (i, value) in corner.into_iter().enumerate() {
                qbuf[48 + i * 4..52 + i * 4].copy_from_slice(&value.to_le_bytes());
            }
            self.quads.extend_from_slice(&qbuf);
        }
        if let Some((job_idx, _, _)) = active_layer.take() {
            let index = (self.quads.len() / QUAD_BYTES) as u32;
            self.plan.close_layer(job_idx, index);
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
pub(crate) fn wait_for<F: Future>(future: F) -> Result<F::Output, String> {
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
