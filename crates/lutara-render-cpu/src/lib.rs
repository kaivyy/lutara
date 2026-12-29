#![forbid(unsafe_code)]
#[cfg(feature = "canvas")]
pub mod canvas;

mod accent;
pub mod damage;
mod glass;
mod shadow;
use std::io::{self, Write};

pub use damage::{FallbackReason, PartialRedrawStats, RedrawMode};

use lutara_core::internal::{
    Crop, Effect, Paint as Command, gradient_kind, gradient_sample, image_pixels, rect_from_edges,
    scene_paint, scene_paint_spatial_ids, scene_spatial_groups,
};
use lutara_core::{
    Color, Gradient, MemoryDomainSnapshot, Ramp, Rect, RestTier, Scene, ShrinkAction, SpatialGroup,
    StagedShrink,
};
use tiny_skia::{Paint, Pixmap, PremultipliedColorU8, Transform};

const CPU_FX_CAP_BYTES: usize = 4 * 1024 * 1024;

/// An owned premultiplied RGBA8 buffer. Reused on redraw and released on drop.
pub struct CpuSurface {
    pixels: Pixmap,
    scratch: Box<[[u8; 4]]>,
    scratch_shrink: StagedShrink,
    scratch_allocations: u64,
    layer_pixmap: Option<Pixmap>,
    last_dirty: ([Rect; 8], usize),
    damage: Option<damage::DamageState>,
}

impl CpuSurface {
    pub fn new(width: u32, height: u32) -> io::Result<Self> {
        // Bound the initial headless surface to 16 MiB of pixel backing.
        if u64::from(width) * u64::from(height) > 4 * 1024 * 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "headless surface exceeds pixel budget",
            ));
        }
        let pixels = Pixmap::new(width, height).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "invalid headless dimensions")
        })?;
        Ok(Self {
            pixels,
            scratch: Box::default(),
            scratch_shrink: StagedShrink::default(),
            scratch_allocations: 0,
            layer_pixmap: None,
            last_dirty: ([Rect::new(0, 0, 0, 0); 8], 0),
            damage: None,
        })
    }

    /// Disjoint physical dirty rectangles updated by the most recent [`Self::render_incremental`] call.
    pub fn last_dirty_rects(&self) -> &[Rect] {
        &self.last_dirty.0[..self.last_dirty.1]
    }

    pub fn capabilities() -> lutara_core::SurfaceCapabilities {
        lutara_core::SurfaceCapabilities::cpu_software()
    }

    /// Number of scratch buffer allocation/reallocation/release transitions (`EXP-2`).
    pub fn scratch_allocations(&self) -> u64 {
        self.scratch_allocations
    }

    /// Five-domain memory accounting snapshot for this CPU surface (`P5-A`).
    pub fn memory_domains(&self) -> MemoryDomainSnapshot {
        let layer_bytes = self
            .layer_pixmap
            .as_ref()
            .map_or(0, |p| p.data().len() as u64);
        let logical =
            self.pixels.data().len() as u64 + self.blur_scratch_bytes() as u64 + layer_bytes;
        MemoryDomainSnapshot::logical_only(logical)
    }

    /// Apply a three-tier resource reclamation level (`EXP-1` / `EXP-2`).
    pub fn apply_rest_tier(&mut self, tier: RestTier) {
        match tier {
            RestTier::Active => {}
            RestTier::TrimUnused => {
                self.layer_pixmap = None;
                if let Some(d) = &mut self.damage {
                    d.trim_to_fit();
                }
            }
            RestTier::GiveBackUnused => {
                self.trim_effects();
                self.layer_pixmap = None;
                if let Some(d) = &mut self.damage {
                    d.trim_to_fit();
                }
            }
            RestTier::GiveBackAll => {
                self.trim_effects();
                self.layer_pixmap = None;
                self.last_dirty.1 = 0;
                self.damage = None;
            }
        }
    }

    /// Clear retained partial-redraw command history (`EXP-4`).
    pub fn reset_damage_history(&mut self) {
        if let Some(d) = &mut self.damage {
            d.reset();
        }
    }

    pub(crate) fn ensure_scratch(&mut self, grid_count: usize) {
        match self.scratch_shrink.evaluate(self.scratch.len(), grid_count) {
            ShrinkAction::Keep => {}
            ShrinkAction::Grow | ShrinkAction::Shrink => {
                if grid_count == 0 {
                    if !self.scratch.is_empty() {
                        self.scratch = Box::default();
                        self.scratch_allocations += 1;
                    }
                } else {
                    self.scratch = Box::default();
                    self.scratch = vec![[0; 4]; grid_count].into_boxed_slice();
                    self.scratch_allocations += 1;
                }
            }
        }
    }

    pub fn render(&mut self, scene: &Scene) {
        self.render_scaled(scene, 1.0);
    }

    /// Render the scene at a physical DPI scale factor (clamped to `0.5..=4.0`).
    /// Logical coordinates scale by `scale`; masks rasterized at `scale` blit 1:1.
    pub fn render_scaled(&mut self, scene: &Scene, scale: f32) {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale.clamp(0.5, 4.0)
        } else {
            1.0
        };
        if let Some(d) = &mut self.damage {
            d.reset();
        }
        let width = self.pixels.width();
        let height = self.pixels.height();
        let viewport = Rect::new(0, 0, width as i32, height as i32);
        self.last_dirty = (
            [
                viewport,
                Rect::new(0, 0, 0, 0),
                Rect::new(0, 0, 0, 0),
                Rect::new(0, 0, 0, 0),
                Rect::new(0, 0, 0, 0),
                Rect::new(0, 0, 0, 0),
                Rect::new(0, 0, 0, 0),
                Rect::new(0, 0, 0, 0),
            ],
            1,
        );
        let cmds = scene_paint(scene);
        let spatial_groups = scene_spatial_groups(scene);
        let spatial_ids = scene_paint_spatial_ids(scene);
        let start_cmd =
            clear_or_collapse_first(&mut self.pixels, cmds, spatial_ids, viewport, scale);
        let mut fx_used = (false, false);
        self.render_commands(
            &cmds[start_cmd..],
            spatial_groups,
            &spatial_ids[start_cmd.min(spatial_ids.len())..],
            (0, 0),
            viewport,
            scale,
            &mut fx_used,
            None,
        );
        if !fx_used.0 && !self.scratch.is_empty() {
            self.trim_effects();
        }
        if !fx_used.1 {
            self.layer_pixmap = None;
        }
    }

    /// Conservative, formally sound partial redraw (`EXP-4`).
    ///
    /// Falls back automatically to a full redraw during 2-frame priming, on viewport/scale or
    /// spatial-group changes, when dirty area exceeds 45% of the viewport, or whenever any
    /// dirty region overlaps a `Backdrop` (`BackdropBlur`, `LiquidGlass`, `FlutedGlass`) or
    /// foreground-blur sampling halo. Always produces pixels byte-identical to
    /// [`Self::render_scaled`].
    pub fn render_incremental(&mut self, scene: &Scene, scale: f32) -> PartialRedrawStats {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale.clamp(0.5, 4.0)
        } else {
            1.0
        };
        let width = self.pixels.width();
        let height = self.pixels.height();
        let cmds = scene_paint(scene);
        let spatial_groups = scene_spatial_groups(scene);
        let spatial_ids = scene_paint_spatial_ids(scene);
        let decision = self
            .damage
            .get_or_insert_with(damage::DamageState::default)
            .plan(scene, width, height, scale);
        match decision {
            damage::DamageDecision::Unchanged {
                total_pixels,
                commands_total,
            } => {
                self.last_dirty.1 = 0;
                PartialRedrawStats {
                    mode: RedrawMode::Unchanged,
                    dirty_rects: 0,
                    dirty_pixels: 0,
                    total_pixels,
                    commands_replayed: 0,
                    commands_total,
                    fallback: None,
                }
            }
            damage::DamageDecision::Full {
                reason,
                total_pixels,
            } => {
                let viewport = Rect::new(0, 0, width as i32, height as i32);
                self.last_dirty.0[0] = viewport;
                self.last_dirty.1 = 1;
                let start_cmd =
                    clear_or_collapse_first(&mut self.pixels, cmds, spatial_ids, viewport, scale);
                let mut fx_used = (false, false);
                self.render_commands(
                    &cmds[start_cmd..],
                    spatial_groups,
                    &spatial_ids[start_cmd.min(spatial_ids.len())..],
                    (0, 0),
                    viewport,
                    scale,
                    &mut fx_used,
                    None,
                );
                if !fx_used.0 && !self.scratch.is_empty() {
                    self.trim_effects();
                }
                if !fx_used.1 {
                    self.layer_pixmap = None;
                }
                PartialRedrawStats {
                    mode: RedrawMode::Full,
                    dirty_rects: 1,
                    dirty_pixels: total_pixels,
                    total_pixels,
                    commands_replayed: cmds.len(),
                    commands_total: cmds.len(),
                    fallback: Some(reason),
                }
            }
            damage::DamageDecision::Partial {
                rects,
                rect_count,
                dirty_pixels,
                total_pixels,
            } => {
                self.last_dirty = (rects, rect_count);
                let mut replayed = 0usize;
                for &dirty_rect in &rects[..rect_count] {
                    clear_rect(&mut self.pixels, dirty_rect);
                    let mut fx_used = (false, false);
                    let count = self.render_commands(
                        cmds,
                        spatial_groups,
                        spatial_ids,
                        (0, 0),
                        dirty_rect,
                        scale,
                        &mut fx_used,
                        Some(dirty_rect),
                    );
                    replayed += count;
                }
                PartialRedrawStats {
                    mode: RedrawMode::Partial,
                    dirty_rects: rect_count,
                    dirty_pixels,
                    total_pixels,
                    commands_replayed: replayed,
                    commands_total: cmds.len(),
                    fallback: None,
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_commands(
        &mut self,
        cmds: &[Command],
        spatial_groups: &[SpatialGroup],
        spatial_ids: &[u8],
        origin_shift: (i32, i32),
        viewport: Rect,
        scale: f32,
        fx_used: &mut (bool, bool),
        partial_clip: Option<Rect>,
    ) -> usize {
        let unit = (scale - 1.0).abs() <= f32::EPSILON;
        let (sx_off, sy_off) = origin_shift;
        let width = self.pixels.width();
        let height = self.pixels.height();
        let mut replayed = 0usize;
        let mut i = 0;
        while i < cmds.len() {
            let cmd_idx = i;
            let cmd = &cmds[i];
            i += 1;
            let sid = spatial_ids.get(cmd_idx).copied().unwrap_or(0);
            let group = spatial_groups.get(usize::from(sid)).copied();
            let (gdx, gdy) = match group {
                Some(g) if g.offset != [0, 0] => {
                    if unit {
                        (g.offset[0], g.offset[1])
                    } else {
                        (
                            (g.offset[0] as f32 * scale).round() as i32,
                            (g.offset[1] as f32 * scale).round() as i32,
                        )
                    }
                }
                _ => (0, 0),
            };
            let phys = |r: Rect| -> Rect {
                if unit && sx_off == 0 && sy_off == 0 && gdx == 0 && gdy == 0 {
                    r
                } else {
                    let [l, t, ri, b] = r.edges().map(|v| {
                        if unit {
                            v
                        } else {
                            (v as f32 * scale).round() as i32
                        }
                    });
                    rect_from_edges(
                        l.saturating_add(gdx).saturating_sub(sx_off),
                        t.saturating_add(gdy).saturating_sub(sy_off),
                        ri.saturating_add(gdx).saturating_sub(sx_off),
                        b.saturating_add(gdy).saturating_sub(sy_off),
                    )
                }
            };
            let cmd_viewport = if let Some(gc) = group.and_then(|g| g.clip) {
                let [l, t, ri, b] = gc.edges().map(|v| {
                    if unit {
                        v
                    } else {
                        (v as f32 * scale).round() as i32
                    }
                });
                let gcr = rect_from_edges(
                    l.saturating_sub(sx_off),
                    t.saturating_sub(sy_off),
                    ri.saturating_sub(sx_off),
                    b.saturating_sub(sy_off),
                );
                let Some(iv) = viewport.intersect(gcr) else {
                    continue;
                };
                iv
            } else {
                viewport
            };
            if let Some(pclip) = partial_clip
                && let Some(d) = &self.damage
                && let Some(cb) = d.command_bounds(cmd_idx)
                && cb.intersect(pclip).is_none()
            {
                if matches!(
                    cmd,
                    Command::Effect {
                        effect: Effect::LayerBegin(_),
                        ..
                    }
                ) {
                    // Skip matching layer body when entire layer lies outside dirty rect.
                    let mut end = cmds.len();
                    for (j, next) in cmds[i..].iter().enumerate() {
                        if matches!(
                            next,
                            Command::Effect {
                                effect: Effect::LayerEnd,
                                ..
                            }
                        ) {
                            end = i + j;
                            break;
                        }
                    }
                    i = (end + 1).min(cmds.len());
                }
                continue;
            }
            replayed += 1;
            let viewport = cmd_viewport;
            match cmd {
                Command::Effect {
                    bounds,
                    visible,
                    radius,
                    color,
                    effect,
                } => {
                    if let Effect::LayerEnd = effect {
                        continue;
                    }
                    if let Effect::LayerBegin(blur) = effect {
                        // Find matching LayerEnd within cmds.
                        let start = i;
                        let mut end = cmds.len();
                        for (j, next) in cmds[start..].iter().enumerate() {
                            if matches!(
                                next,
                                Command::Effect {
                                    effect: Effect::LayerEnd,
                                    ..
                                }
                            ) {
                                end = start + j;
                                break;
                            }
                        }
                        let bounds_p = phys(*bounds);
                        let visible_p = phys(*visible);
                        let step = ((f32::from(*blur) * scale).round() as u32).clamp(2, 32);
                        if sx_off == 0
                            && sy_off == 0
                            && let Some(area) = visible_p.intersect(viewport)
                            && let Some(crop) = Crop::new(area, [width, height], step, 0)
                        {
                            let [cw, ch] = crop.size;
                            let layer_bytes =
                                (cw as usize).saturating_mul(ch as usize).saturating_mul(4);
                            let grid_count = (crop.grid[0] * crop.grid[1]) as usize;
                            let grid_bytes = grid_count.saturating_mul(4);
                            if cw > 0
                                && ch > 0
                                && layer_bytes.saturating_add(grid_bytes) <= CPU_FX_CAP_BYTES
                                && let Some(pooled) = self.take_layer_pixmap(cw, ch)
                            {
                                let pm_w = pooled.width();
                                let mut layer = CpuSurface {
                                    pixels: pooled,
                                    scratch: Box::default(),
                                    scratch_shrink: StagedShrink::default(),
                                    scratch_allocations: 0,
                                    layer_pixmap: None,
                                    last_dirty: ([Rect::new(0, 0, 0, 0); 8], 0),
                                    damage: None,
                                };
                                clear_rect(
                                    &mut layer.pixels,
                                    Rect::new(0, 0, cw as i32, ch as i32),
                                );
                                *fx_used = (true, true);
                                let mut nested_fx = (false, false);
                                let layer_vp = Rect::new(0, 0, cw as i32, ch as i32);
                                layer.render_commands(
                                    &cmds[start..end],
                                    spatial_groups,
                                    &spatial_ids
                                        [start.min(spatial_ids.len())..end.min(spatial_ids.len())],
                                    (crop.origin[0] as i32, crop.origin[1] as i32),
                                    layer_vp,
                                    scale,
                                    &mut nested_fx,
                                    None,
                                );
                                self.ensure_scratch(grid_count);
                                let local_crop = Crop {
                                    origin: [0, 0],
                                    size: crop.size,
                                    grid: crop.grid,
                                    step: crop.step,
                                };
                                glass::reduce(
                                    layer.pixels.data(),
                                    pm_w,
                                    local_crop,
                                    &mut self.scratch,
                                );
                                self.layer_pixmap = Some(layer.pixels);
                                let [bl, bt, br, bb] = bounds_p.edges();
                                let [al, at, ar, ab] = area.edges();
                                let hx = (br as f32 - bl as f32) * 0.5;
                                let hy = (bb as f32 - bt as f32) * 0.5;
                                let r_px = (f32::from(*radius) * scale).min(hx).min(hy);
                                let pixels = self.pixels.pixels_mut();
                                for y in at..ab {
                                    let v = y as f32 + 0.5 - bt as f32 - hy;
                                    let dy = v.abs() - hy + r_px;
                                    let row = y as usize * width as usize;
                                    let ly = (y as u32).saturating_sub(crop.origin[1]);
                                    for x in al..ar {
                                        let u = x as f32 + 0.5 - bl as f32 - hx;
                                        let dx = u.abs() - hx + r_px;
                                        let dist = if dx > 0.0 && dy > 0.0 {
                                            dx.hypot(dy) - r_px
                                        } else {
                                            dx.max(dy) - r_px
                                        };
                                        let cov = (0.5 - dist).clamp(0.0, 1.0);
                                        if cov <= 0.0 {
                                            continue;
                                        }
                                        let lx = (x as u32).saturating_sub(crop.origin[0]);
                                        let rgba =
                                            glass::reconstruct(&self.scratch, local_crop, lx, ly);
                                        let sa = (rgba[3] * cov).round().clamp(0.0, 255.0) as u8;
                                        if sa == 0 {
                                            continue;
                                        }
                                        let sr =
                                            (rgba[0] * cov).round().clamp(0.0, sa as f32) as u8;
                                        let sg =
                                            (rgba[1] * cov).round().clamp(0.0, sa as f32) as u8;
                                        let sb =
                                            (rgba[2] * cov).round().clamp(0.0, sa as f32) as u8;
                                        let dst = &mut pixels[row + x as usize];
                                        *dst = over_premul(*dst, sr, sg, sb, sa);
                                    }
                                }
                                i = (end + 1).min(cmds.len());
                                continue;
                            }
                        }
                        // Deterministic unblurred fallback when nested or over 4 MiB budget.
                        continue;
                    }
                    let bounds = phys(*bounds);
                    let visible = phys(*visible);
                    let Some(area) = visible.intersect(viewport) else {
                        continue;
                    };
                    if let Effect::Backdrop(blur, optics) = effect {
                        fx_used.0 = true;
                        let r_px = (f32::from(*radius) * scale).round().min(255.0) as u8;
                        self.glass(bounds, area, r_px, *blur, *optics, scale);
                        continue;
                    }
                    if let Effect::Shadow(softness) = effect {
                        shadow::paint(
                            &mut self.pixels,
                            bounds,
                            area,
                            *radius,
                            *softness,
                            *color,
                            scale,
                        );
                        continue;
                    }
                    if let Effect::ExternalSurface(surf) = effect
                        && let Some(img) = &surf.fallback
                    {
                        let (iw, ih) = img.dimensions();
                        let src = image_pixels(img);
                        let [bl, bt, br, bb] = bounds.edges();
                        let bw = (br - bl).max(1) as f32;
                        let bh = (bb - bt).max(1) as f32;
                        let hx = bw * 0.5;
                        let hy = bh * 0.5;
                        let r_px = (f32::from(*radius) * scale).min(hx).min(hy);
                        let cx_f = bl as f32 + hx;
                        let cy_f = bt as f32 + hy;
                        let [al, at, ar, ab] = area.edges();
                        let pixels = self.pixels.pixels_mut();
                        for y in at..ab {
                            let v_frac = ((y - bt) as f32 + 0.5) / bh;
                            let sy = if surf.origin_top_left {
                                ((v_frac * ih as f32).floor() as i32).clamp(0, ih as i32 - 1)
                                    as usize
                            } else {
                                (((1.0 - v_frac) * ih as f32).floor() as i32)
                                    .clamp(0, ih as i32 - 1)
                                    as usize
                            };
                            let v = y as f32 + 0.5 - cy_f;
                            let dy = v.abs() - (hy - r_px);
                            let row = y as usize * width as usize;
                            for x in al..ar {
                                let u = x as f32 + 0.5 - cx_f;
                                let dx = u.abs() - (hx - r_px);
                                let dist = if dx > 0.0 && dy > 0.0 {
                                    (dx * dx + dy * dy).sqrt() - r_px
                                } else {
                                    dx.max(dy) - r_px
                                };
                                let cov = (0.5 - dist).clamp(0.0, 1.0);
                                if cov <= 0.0 {
                                    continue;
                                }
                                let u_frac = ((x - bl) as f32 + 0.5) / bw;
                                let sx = ((u_frac * iw as f32).floor() as i32)
                                    .clamp(0, iw as i32 - 1)
                                    as usize;
                                let off = (sy * iw as usize + sx) * 4;
                                let col = Color(src[off], src[off + 1], src[off + 2], src[off + 3]);
                                let alpha = (255.0 * cov).round() as u8;
                                if alpha != 0 {
                                    let dst = &mut pixels[row + x as usize];
                                    *dst = over(*dst, col, alpha);
                                }
                            }
                        }
                        continue;
                    }
                    let [bl, bt, br, bb] = bounds.edges();
                    let hx = (br as f32 - bl as f32) * 0.5;
                    let hy = (bb as f32 - bt as f32) * 0.5;
                    let r_px = (f32::from(*radius) * scale).min(hx).min(hy);
                    let cx_f = bl as f32 + hx;
                    let cy_f = bt as f32 + hy;
                    let hx_r = hx - r_px;
                    let hy_r = hy - r_px;

                    if let Effect::Accent(field) = effect {
                        if field.strength <= 0.0 {
                            continue;
                        }
                        let inv_scale = 1.0 / scale;
                        let prep = accent::Prepared::new(
                            field,
                            hx * inv_scale,
                            hy * inv_scale,
                            r_px * inv_scale,
                            scale,
                        );
                        let Some(area) = prep.tight_area(bounds, area) else {
                            continue;
                        };
                        let [al, at, ar, ab] = area.edges();
                        let inner_skip_px = prep.interior_skip * scale;
                        let outer_skip_px = prep.exterior_skip * scale;
                        let pixels = self.pixels.pixels_mut();
                        for y in at..ab {
                            let v_px = y as f32 + 0.5 - cy_f;
                            let dy = v_px.abs() - hy_r;
                            if dy - r_px > outer_skip_px {
                                continue;
                            }
                            let row_deep_inside = dy - r_px < -inner_skip_px;
                            let v_log = v_px * inv_scale;
                            let row = y as usize * width as usize;
                            for x in al..ar {
                                let u_px = x as f32 + 0.5 - cx_f;
                                let dx = u_px.abs() - hx_r;
                                if row_deep_inside
                                    && (dx <= 0.0 || dy <= 0.0)
                                    && dx - r_px < -inner_skip_px
                                {
                                    continue;
                                }
                                let dist_px = if dx > 0.0 && dy > 0.0 {
                                    (dx * dx + dy * dy).sqrt() - r_px
                                } else {
                                    dx.max(dy) - r_px
                                };
                                if dist_px > outer_skip_px || -dist_px > inner_skip_px {
                                    continue;
                                }
                                let (ink, coverage) =
                                    prep.sample(u_px * inv_scale, v_log, dist_px * inv_scale);
                                if coverage <= 0.0 {
                                    continue;
                                }
                                let cov = (255.0 * coverage).round() as u8;
                                if cov != 0 {
                                    let dst = &mut pixels[row + x as usize];
                                    *dst = over(*dst, ink, cov);
                                }
                            }
                        }
                        continue;
                    }

                    let [al, at, ar, ab] = area.edges();
                    let inv_hx = 1.0 / hx.max(0.5);
                    let inv_hy = 1.0 / hy.max(0.5);
                    let pixels = self.pixels.pixels_mut();
                    for y in at..ab {
                        let v = y as f32 + 0.5 - cy_f;
                        let dy = v.abs() - hy_r;
                        let row = y as usize * width as usize;
                        for x in al..ar {
                            let u = x as f32 + 0.5 - cx_f;
                            let dx = u.abs() - hx_r;
                            let distance = if dx > 0.0 && dy > 0.0 {
                                (dx * dx + dy * dy).sqrt() - r_px
                            } else {
                                dx.max(dy) - r_px
                            };
                            let (ink, coverage) = match effect {
                                Effect::Accent(_)
                                | Effect::Backdrop(..)
                                | Effect::Shadow(_)
                                | Effect::LayerBegin(_)
                                | Effect::LayerEnd => unreachable!(),
                                Effect::CustomShader(mat) => {
                                    let cov = (0.5 - distance).clamp(0.0, 1.0);
                                    if cov <= 0.0 {
                                        continue;
                                    }
                                    let col = match mat.fallback_gradient {
                                        Some(Gradient::Horizontal(a, b)) => {
                                            let t = (0.5 + 0.5 * u * inv_hx).clamp(0.0, 1.0);
                                            a.mix(b, (255.0 * t).round() as u8)
                                        }
                                        Some(Gradient::Vertical(a, b)) => {
                                            let t = (0.5 + 0.5 * v * inv_hy).clamp(0.0, 1.0);
                                            a.mix(b, (255.0 * t).round() as u8)
                                        }
                                        Some(Gradient::Radial(a, b)) => {
                                            let t = (u * inv_hx).hypot(v * inv_hy).clamp(0.0, 1.0);
                                            a.mix(b, (255.0 * t).round() as u8)
                                        }
                                        None => mat.fallback,
                                    };
                                    (col, cov)
                                }
                                Effect::ExternalSurface(_) => {
                                    let cov = (0.5 - distance).clamp(0.0, 1.0);
                                    if cov <= 0.0 {
                                        continue;
                                    }
                                    let cell = (((x - bl) / 12) + ((y - bt) / 12)) & 1;
                                    let col = if cell == 0 {
                                        Color::rgb(26, 30, 38)
                                    } else {
                                        Color::rgb(34, 39, 49)
                                    };
                                    (col, cov)
                                }
                                Effect::Ramp(g) => {
                                    let cov = (0.5 - distance).clamp(0.0, 1.0);
                                    if cov <= 0.0 {
                                        continue;
                                    }
                                    let t = match gradient_kind(g) {
                                        Ramp::Horizontal => 0.5 + 0.5 * u * inv_hx,
                                        Ramp::Vertical => 0.5 + 0.5 * v * inv_hy,
                                        Ramp::Radial => (u * inv_hx).hypot(v * inv_hy),
                                        Ramp::Conic => {
                                            (v.atan2(u) / std::f32::consts::TAU).rem_euclid(1.)
                                        }
                                    };
                                    (gradient_sample(g, t), cov)
                                }
                                Effect::Border(width) => {
                                    let w_px = (f32::from(*width) * scale).max(0.5);
                                    let outer = (0.5 - distance).clamp(0.0, 1.0);
                                    let inner = (0.5 - (distance + w_px)).clamp(0.0, 1.0);
                                    let cov = (outer - inner).max(0.0);
                                    if cov <= 0.0 {
                                        continue;
                                    }
                                    (*color, cov)
                                }
                                Effect::Gradient(g) => {
                                    let cov = (0.5 - distance).clamp(0.0, 1.0);
                                    if cov <= 0.0 {
                                        continue;
                                    }
                                    let (t, end) = match *g {
                                        Gradient::Horizontal(_, c) => (0.5 + 0.5 * u * inv_hx, c),
                                        Gradient::Vertical(_, c) => (0.5 + 0.5 * v * inv_hy, c),
                                        Gradient::Radial(_, c) => {
                                            ((u * inv_hx).hypot(v * inv_hy), c)
                                        }
                                    };
                                    (color.mix(end, (255. * t.clamp(0., 1.)).round() as u8), cov)
                                }
                            };
                            let cov = (255. * coverage).round() as u8;
                            if cov != 0 {
                                let dst = &mut pixels[row + x as usize];
                                *dst = over(*dst, ink, cov);
                            }
                        }
                    }
                }
                Command::Solid(bounds, Color(r, g, b, a)) => {
                    if *a == 0 {
                        continue;
                    }
                    if let Some(bounds) = phys(*bounds).intersect(viewport) {
                        let [l, t, r_edge, b_edge] = bounds.edges();
                        if *a == 255 {
                            let premul = PremultipliedColorU8::from_rgba(*r, *g, *b, 255)
                                .expect("opaque color");
                            let x0 = l.max(0) as usize;
                            let y0 = t.max(0) as usize;
                            let x1 = (r_edge.max(0) as usize).min(width as usize);
                            let y1 = (b_edge.max(0) as usize).min(height as usize);
                            let dst = self.pixels.pixels_mut();
                            for y in y0..y1 {
                                let row = y * width as usize;
                                dst[row + x0..row + x1].fill(premul);
                            }
                        } else {
                            let shape = tiny_skia::Rect::from_ltrb(
                                l as f32,
                                t as f32,
                                r_edge as f32,
                                b_edge as f32,
                            )
                            .expect("positive rectangle");
                            let mut paint = Paint {
                                anti_alias: false,
                                ..Paint::default()
                            };
                            paint.set_color_rgba8(*r, *g, *b, *a);
                            self.pixels
                                .fill_rect(shape, &paint, Transform::identity(), None);
                        }
                    }
                }
                Command::Image {
                    bounds,
                    visible,
                    image,
                } => {
                    let dst_bounds = phys(*bounds);
                    if let Some(area) = phys(*visible).intersect(viewport) {
                        let (img_width, img_height) = image.dimensions();
                        let img_data = image_pixels(image);
                        let [bl, bt, _, _] = dst_bounds.edges();
                        let [al, at, ar, ab] = area.edges();
                        let pixels = self.pixels.pixels_mut();
                        if unit {
                            for y in at..ab {
                                let row = (y - bt) as usize * img_width as usize;
                                let start = row + (al - bl) as usize;
                                let dst = y as usize * width as usize + al as usize;
                                let count = (ar - al) as usize;
                                for (pixel, rgba) in pixels[dst..dst + count]
                                    .iter_mut()
                                    .zip(img_data[start * 4..].as_chunks::<4>().0)
                                {
                                    *pixel = over(
                                        *pixel,
                                        Color(rgba[0], rgba[1], rgba[2], rgba[3]),
                                        255,
                                    );
                                }
                            }
                        } else {
                            let inv = 1.0 / scale;
                            let max_x = img_width.saturating_sub(1) as usize;
                            let max_y = img_height.saturating_sub(1) as usize;
                            for y in at..ab {
                                let sy = ((((y - bt) as f32 + 0.5) * inv + 1.0 / 4096.0).max(0.0)
                                    as usize)
                                    .min(max_y);
                                let dst_row = y as usize * width as usize;
                                let src_row = sy * img_width as usize;
                                for x in al..ar {
                                    let sx = ((((x - bl) as f32 + 0.5) * inv + 1.0 / 4096.0)
                                        .max(0.0)
                                        as usize)
                                        .min(max_x);
                                    let off = (src_row + sx) * 4;
                                    let pixel = &mut pixels[dst_row + x as usize];
                                    *pixel = over(
                                        *pixel,
                                        Color(
                                            img_data[off],
                                            img_data[off + 1],
                                            img_data[off + 2],
                                            img_data[off + 3],
                                        ),
                                        255,
                                    );
                                }
                            }
                        }
                    }
                }
                Command::Rounded {
                    bounds,
                    visible,
                    radius,
                    color,
                } => {
                    let bounds = phys(*bounds);
                    if let Some(visible) = phys(*visible).intersect(viewport) {
                        let [bl, bt, br, bb] = bounds.edges();
                        let [vl, vt, vr, vb] = visible.edges();
                        let right = br as f32;
                        let bottom = bb as f32;
                        let half_x = (right - bl as f32) * 0.5;
                        let half_y = (bottom - bt as f32) * 0.5;
                        let radius = (f32::from(*radius) * scale).min(half_x).min(half_y);
                        let center_x = right - half_x;
                        let center_y = bottom - half_y;
                        let opaque = (color.3 == 255).then(|| {
                            PremultipliedColorU8::from_rgba(color.0, color.1, color.2, 255).unwrap()
                        });
                        let pixels = self.pixels.pixels_mut();
                        for y in vt..vb {
                            let dy = ((y as f32 + 0.5 - center_y).abs() - half_y + radius).max(0.0);
                            let row = y as usize * width as usize;
                            if dy == 0.0 {
                                if let Some(px) = opaque {
                                    pixels[row + vl as usize..row + vr as usize].fill(px);
                                } else {
                                    for pixel in &mut pixels[row + vl as usize..row + vr as usize] {
                                        *pixel = over(*pixel, *color, 255);
                                    }
                                }
                                continue;
                            }
                            for x in vl..vr {
                                let dx =
                                    ((x as f32 + 0.5 - center_x).abs() - half_x + radius).max(0.0);
                                if dx == 0.0 {
                                    let pixel = &mut pixels[row + x as usize];
                                    *pixel = opaque.unwrap_or_else(|| over(*pixel, *color, 255));
                                    continue;
                                }
                                let coverage =
                                    (radius + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
                                if coverage > 0.0 {
                                    let pixel = &mut pixels[row + x as usize];
                                    *pixel = over(*pixel, *color, (coverage * 255.0).round() as u8);
                                }
                            }
                        }
                    }
                }
                Command::Mask {
                    bounds,
                    clip,
                    scale: mask_scale,
                    color,
                    coverage,
                } => {
                    let phys_clip = phys(*clip);
                    if (*mask_scale - scale).abs() <= 1e-4 {
                        let [sbl, sbt, sbr, sbb] = bounds.edges();
                        let shifted = rect_from_edges(
                            sbl.saturating_add(gdx).saturating_sub(sx_off),
                            sbt.saturating_add(gdy).saturating_sub(sy_off),
                            sbr.saturating_add(gdx).saturating_sub(sx_off),
                            sbb.saturating_add(gdy).saturating_sub(sy_off),
                        );
                        if let Some(visible) = shifted
                            .intersect(phys_clip)
                            .and_then(|r| r.intersect(viewport))
                        {
                            let [bl, bt, br, _] = shifted.edges();
                            let [vl, vt, vr, vb] = visible.edges();
                            let stride = (br - bl) as usize;
                            let pixels = self.pixels.pixels_mut();
                            for y in vt..vb {
                                let dst = y as usize * width as usize;
                                let src = (y - bt) as usize * stride;
                                for x in vl..vr {
                                    let mask = coverage[src + (x - bl) as usize];
                                    if mask != 0 {
                                        let pixel = &mut pixels[dst + x as usize];
                                        *pixel = over(*pixel, *color, mask);
                                    }
                                }
                            }
                        }
                    } else {
                        let ratio = scale / *mask_scale;
                        let [sbl, sbt, sbr, sbb] = bounds.edges();
                        let mw = (sbr - sbl) as usize;
                        let mh = (sbb - sbt) as usize;
                        if mw == 0 || mh == 0 {
                            continue;
                        }
                        let dst_bounds = rect_from_edges(
                            (sbl as f32 * ratio).round() as i32 + gdx - sx_off,
                            (sbt as f32 * ratio).round() as i32 + gdy - sy_off,
                            (sbr as f32 * ratio).round() as i32 + gdx - sx_off,
                            (sbb as f32 * ratio).round() as i32 + gdy - sy_off,
                        );
                        if let Some(visible) = dst_bounds
                            .intersect(phys_clip)
                            .and_then(|r| r.intersect(viewport))
                        {
                            let [dl, dt, _, _] = dst_bounds.edges();
                            let [vl, vt, vr, vb] = visible.edges();
                            let inv = 1.0 / ratio;
                            let max_x = mw - 1;
                            let max_y = mh - 1;
                            let pixels = self.pixels.pixels_mut();
                            for y in vt..vb {
                                let sy = ((((y - dt) as f32 + 0.5) * inv + 1.0 / 4096.0).max(0.0)
                                    as usize)
                                    .min(max_y);
                                let dst_row = y as usize * width as usize;
                                let src_row = sy * mw;
                                for x in vl..vr {
                                    let sx = ((((x - dl) as f32 + 0.5) * inv + 1.0 / 4096.0)
                                        .max(0.0)
                                        as usize)
                                        .min(max_x);
                                    let mask = coverage[src_row + sx];
                                    if mask != 0 {
                                        let pixel = &mut pixels[dst_row + x as usize];
                                        *pixel = over(*pixel, *color, mask);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        replayed
    }

    pub fn rgba(&self) -> &[u8] {
        self.pixels.data()
    }

    /// Write P6 RGB over the opaque background supplied by the scene.
    pub fn write_ppm(&self, mut output: impl Write) -> io::Result<()> {
        if self
            .pixels
            .pixels()
            .iter()
            .any(|pixel| pixel.alpha() != 255)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "PPM requires an opaque scene",
            ));
        }
        writeln!(
            output,
            "P6\n{} {}\n255",
            self.pixels.width(),
            self.pixels.height()
        )?;
        let mut row = vec![0; self.pixels.width() as usize * 3];
        for pixels in self.rgba().chunks_exact(self.pixels.width() as usize * 4) {
            for (rgb, rgba) in row
                .as_chunks_mut::<3>()
                .0
                .iter_mut()
                .zip(pixels.as_chunks::<4>().0)
            {
                rgb.copy_from_slice(&rgba[..3]);
            }
            output.write_all(&row)?;
        }
        Ok(())
    }
}

fn clear_rect(pixels: &mut Pixmap, rect: Rect) {
    let width = pixels.width() as usize;
    let height = pixels.height() as usize;
    let [l, t, r, b] = rect.edges();
    let x0 = l.max(0) as usize;
    let y0 = t.max(0) as usize;
    let x1 = (r.max(0) as usize).min(width);
    let y1 = (b.max(0) as usize).min(height);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let zero = PremultipliedColorU8::TRANSPARENT;
    let slice = pixels.pixels_mut();
    for y in y0..y1 {
        let row = y * width;
        slice[row + x0..row + x1].fill(zero);
    }
}

fn clear_or_collapse_first(
    pixels: &mut Pixmap,
    cmds: &[Command],
    spatial_ids: &[u8],
    viewport: Rect,
    scale: f32,
) -> usize {
    if let Some(Command::Solid(bounds, Color(r, g, b, 255))) = cmds.first()
        && spatial_ids.first().copied().unwrap_or(0) == 0
    {
        let [l, t, ri, bo] = bounds.edges().map(|v| (v as f32 * scale).round() as i32);
        let [vl, vt, vr, vb] = viewport.edges();
        if l <= vl && t <= vt && ri >= vr && bo >= vb {
            let premul = PremultipliedColorU8::from_rgba(*r, *g, *b, 255).expect("opaque color");
            pixels.pixels_mut().fill(premul);
            return 1;
        }
    }
    pixels.fill(tiny_skia::Color::TRANSPARENT);
    0
}

#[inline(always)]
fn scale_u8_div255(c: u8, a: u8) -> u8 {
    let t = u32::from(c) * u32::from(a) + 128;
    ((t + (t >> 8)) >> 8) as u8
}

#[inline]
fn over(dst: PremultipliedColorU8, Color(r, g, b, a): Color, coverage: u8) -> PremultipliedColorU8 {
    if a == 0 || coverage == 0 {
        return dst;
    }
    let alpha = scale_u8_div255(a, coverage);
    if alpha == 0 {
        return dst;
    }
    if alpha == 255 {
        return PremultipliedColorU8::from_rgba(r, g, b, 255).expect("opaque pixel");
    }
    let remaining = 255 - alpha;
    PremultipliedColorU8::from_rgba(
        scale_u8_div255(r, alpha) + scale_u8_div255(dst.red(), remaining),
        scale_u8_div255(g, alpha) + scale_u8_div255(dst.green(), remaining),
        scale_u8_div255(b, alpha) + scale_u8_div255(dst.blue(), remaining),
        alpha + scale_u8_div255(dst.alpha(), remaining),
    )
    .expect("source-over preserves premultiplied alpha")
}

#[inline]
fn over_premul(dst: PremultipliedColorU8, sr: u8, sg: u8, sb: u8, sa: u8) -> PremultipliedColorU8 {
    if sa == 0 {
        return dst;
    }
    if sa == 255 {
        return PremultipliedColorU8::from_rgba(sr, sg, sb, 255).expect("opaque premul");
    }
    let rem = 255 - sa;
    let a = sa.saturating_add(scale_u8_div255(dst.alpha(), rem));
    PremultipliedColorU8::from_rgba(
        sr.saturating_add(scale_u8_div255(dst.red(), rem)).min(a),
        sg.saturating_add(scale_u8_div255(dst.green(), rem)).min(a),
        sb.saturating_add(scale_u8_div255(dst.blue(), rem)).min(a),
        a,
    )
    .expect("premultiplied source-over stays valid")
}

impl CpuSurface {
    fn take_layer_pixmap(&mut self, width: u32, height: u32) -> Option<Pixmap> {
        if let Some(pm) = self.layer_pixmap.take()
            && pm.width() == width
            && pm.height() == height
            && (pm.width() as usize)
                .saturating_mul(pm.height() as usize)
                .saturating_mul(4)
                <= CPU_FX_CAP_BYTES
        {
            return Some(pm);
        }
        Pixmap::new(width, height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_u8_div255_matches_exact_rounding_for_all_pairs() {
        for c in 0u8..=255 {
            for a in 0u8..=255 {
                let exact = ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
                assert_eq!(scale_u8_div255(c, a), exact, "c={c} a={a}");
            }
        }
    }

    #[test]
    fn motion_fills_keep_origin_clipping_and_alpha() {
        let b = Rect::new(0, 0, 9, 9);
        let mut scene = Scene::default();
        scene.rect(b, b, Color::rgb(0, 0, 0));
        scene.gradient(
            b,
            Rect::new(4, 0, 5, 9),
            0,
            Gradient::Vertical(Color::rgb(0, 0, 0), Color::rgb(200, 100, 0)),
        );
        let mut surface = CpuSurface::new(9, 9).unwrap();
        surface.render(&scene);
        let at = |x: usize, y: usize| 4 * (9 * y + x);
        assert_eq!(surface.rgba()[at(2, 4)], 0);
        assert_eq!(surface.rgba()[at(5, 4)], 100);
        let mut scene = Scene::default();
        scene.shadow(
            Rect::new(3, 3, 3, 3),
            Rect::new(1, 1, 7, 7),
            1,
            3,
            Color(0, 0, 0, 100),
        );
        surface.render(&scene);
        assert_eq!(surface.rgba()[at(0, 4) + 3], 0);
        assert!(surface.rgba()[at(2, 4) + 3] > 0);
        assert!(surface.rgba()[at(2, 4) + 3] < surface.rgba()[at(4, 4) + 3]);
    }
    #[test]
    fn rgba_clips_keep_the_source_origin_and_blend_in_order() {
        let area = Rect::new(0, 0, 3, 1);
        let mut surface = CpuSurface::new(3, 1).unwrap();
        let mut scene = Scene::default();
        scene.rect(area, area, Color::rgb(20, 40, 60));
        let image = lutara_core::RgbaImage::new(
            4,
            1,
            &[
                0, 0, 0, 255, 200, 0, 0, 255, 200, 100, 20, 128, 0, 0, 255, 0,
            ],
        )
        .unwrap();
        scene.image(-1, 0, Rect::new(1, 0, 2, 1), &image).unwrap();
        surface.render(&scene);
        assert_eq!(
            surface.rgba(),
            &[20, 40, 60, 255, 110, 70, 40, 255, 20, 40, 60, 255]
        );
        scene.rect(Rect::new(1, 0, 1, 1), area, Color::rgb(1, 2, 3));
        surface.render(&scene);
        assert_eq!(&surface.rgba()[4..8], &[1, 2, 3, 255]);
    }

    #[test]
    fn rounded_coverage_keeps_clip_anchor_and_painter_order() {
        let area = Rect::new(0, 0, 12, 12);
        let bounds = Rect::new(1, 1, 10, 10);
        let clipped = Rect::new(2, 2, 7, 8);
        let base = Color::rgb(20, 40, 60);
        let red = Color(200, 80, 40, 160);
        let green = Color(60, 210, 210, 112);
        let render = |clip, overlay| {
            let mut scene = Scene::default();
            scene.rect(area, area, base);
            scene.rounded_rect(bounds, clip, 5, red);
            if overlay {
                scene.rounded_rect(Rect::new(3, 3, 8, 8), clip, 4, green);
            }
            let mut surface = CpuSurface::new(12, 12).unwrap();
            surface.render(&scene);
            surface
        };
        let full = render(area, false);
        let cut = render(clipped, false);
        let overlay = render(clipped, true);
        let pixel = |s: &CpuSurface, x: usize, y: usize| -> [u8; 4] {
            let offset = (y * 12 + x) * 4;
            s.rgba()[offset..offset + 4].try_into().unwrap()
        };
        assert_eq!(pixel(&full, 1, 1), [20, 40, 60, 255]);
        assert_eq!(pixel(&cut, 9, 6), [20, 40, 60, 255]);
        assert_eq!(pixel(&cut, 2, 2), pixel(&full, 2, 2));
        assert!((20..132).contains(&pixel(&cut, 2, 2)[0]));
        assert_eq!(pixel(&cut, 6, 6), [132, 65, 47, 255]);
        assert_eq!(pixel(&overlay, 6, 6), [100, 128, 118, 255]);
    }

    #[test]
    fn mask_multiplies_color_alpha_and_respects_clip() {
        let mut surface = CpuSurface::new(3, 1).unwrap();
        let mut scene = Scene::default();
        lutara_core::internal::scene_mask(
            &mut scene,
            Rect::new(0, 0, 3, 1),
            Rect::new(1, 0, 2, 1),
            Color(200, 100, 20, 128),
            [255, 0, 128].into(),
        );
        surface.render(&scene);
        assert_eq!(surface.rgba(), &[0, 0, 0, 0, 0, 0, 0, 0, 50, 25, 5, 64]);
        assert!(surface.write_ppm(Vec::new()).is_err());
    }

    #[test]
    fn foreground_blur_isolates_only_selected_subject_and_preserves_backdrop() {
        let full = Rect::new(0, 0, 64, 64);
        let layer = Rect::new(12, 12, 40, 40);
        let mut scene = Scene::default();
        scene.rect(full, full, Color::rgb(16, 20, 28));
        // Sharp stripe outside the blurred layer must stay razor sharp.
        scene.rect(Rect::new(4, 0, 4, 64), full, Color::rgb(240, 40, 40));
        assert!(scene.begin_foreground_blur(layer, full, 8, 6));
        scene.rounded_rect(layer, full, 8, Color::rgb(40, 80, 160));
        scene.rect(Rect::new(28, 16, 8, 32), layer, Color::rgb(255, 255, 255));
        scene.end_foreground_blur();

        let mut surface = CpuSurface::new(64, 64).unwrap();
        surface.render(&scene);
        let px = |x: usize, y: usize| -> [u8; 4] {
            let o = (y * 64 + x) * 4;
            surface.rgba()[o..o + 4].try_into().unwrap()
        };
        // Outside stripe stays exact sharp red; adjacent pixel stays exact dark canvas.
        assert_eq!(px(5, 32), [240, 40, 40, 255]);
        assert_eq!(px(9, 32), [16, 20, 28, 255]);
        // Inside the blurred layer, the white stripe bleeds smoothly into neighboring blue pixels.
        assert!(px(26, 32)[0] > 45 && px(26, 32)[0] < 250);
        assert!(surface.blur_scratch_bytes() <= CPU_FX_CAP_BYTES);
    }
}
