//! Conservative, formally sound intelligent partial redraw (`EXP-4`, `#![forbid(unsafe_code)]`).
//!
//! Tracks committed command fingerprints with 2-frame priming, computes old + new expanded
//! physical damage bounds (including shadows, accents, liquid glass tails, and nested clips),
//! enforces conservative full-redraw fallback whenever dirty bounds overlap any backdrop or
//! foreground-blur sampling halo or exceed the 45% area crossover threshold, and guarantees
//! byte-for-byte equivalence against [`super::CpuSurface::render_scaled`].

use lutara_core::internal::{
    BackdropOptics, Crop, Effect, Paint as Command, accent_reaches, backdrop_parts, gradient_kind,
    gradient_stops, image_content_id, rect_from_edges, scene_paint, scene_paint_spatial_ids,
    scene_spatial_groups,
};
use lutara_core::{Rect, Scene};

const MAX_DAMAGE_RECTS: usize = 8;
const DAMAGE_AREA_FALLBACK_PCT: u64 = 45;

/// Execution mode selected by [`super::CpuSurface::render_incremental`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedrawMode {
    /// Scene matched the previously committed frame identically (`0` pixels redrawn).
    Unchanged,
    /// Only disjoint dirty regions were cleared and replayed.
    Partial,
    /// Conservative full-surface redraw was performed.
    Full,
}

/// Explicit reason why [`super::CpuSurface::render_incremental`] chose a full redraw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FallbackReason {
    /// Retained history is still priming (first 2 frames at a given viewport/scale).
    Priming,
    /// Viewport dimensions or DPI scale changed.
    ViewportOrScaleChanged,
    /// Active spatial translation groups changed (full replay guarantees exact clipping).
    SpatialGroupChanged,
    /// Coalesced dirty rectangles exceeded the 45% area crossover threshold.
    AreaThreshold,
    /// One or more dirty rectangles overlapped a `Backdrop` (`BackdropBlur`, `LiquidGlass`,
    /// `FlutedGlass`) or `LayerBegin` foreground-blur sampling halo.
    BackdropOrLayerOverlap,
}

/// Observable per-frame partial-redraw telemetry (`EXP-4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartialRedrawStats {
    pub mode: RedrawMode,
    pub dirty_rects: usize,
    pub dirty_pixels: u64,
    pub total_pixels: u64,
    pub commands_replayed: usize,
    pub commands_total: usize,
    pub fallback: Option<FallbackReason>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PrimingState {
    Cold,
    Priming,
    Primed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CmdFingerprint {
    hash: u64,
    /// Physical bounds touched by this command (expanded for shadows/accents/tails).
    paint_bounds: Option<Rect>,
    /// Expanded sampling halo if this command is a `Backdrop` or `LayerBegin`.
    backdrop_halo: Option<Rect>,
    /// True if this command opens or closes a foreground blur layer.
    is_layer_boundary: bool,
}

pub(super) struct DamageState {
    priming: PrimingState,
    viewport: (u32, u32, u32), // (w, h, scale_bits)
    spatial_hash: u64,
    committed: Vec<CmdFingerprint>,
    scratch_next: Vec<CmdFingerprint>,
    /// Per-frame `(ptr, len) -> content hash` deduplicating repeated images/masks within one
    /// immutable frame without risking cross-frame allocator ABA collisions.
    blob_hashes: std::collections::HashMap<(usize, usize), u64>,
}

impl Default for DamageState {
    fn default() -> Self {
        Self {
            priming: PrimingState::Cold,
            viewport: (0, 0, 0),
            spatial_hash: 0,
            committed: Vec::new(),
            scratch_next: Vec::new(),
            blob_hashes: std::collections::HashMap::new(),
        }
    }
}

pub(super) enum DamageDecision {
    Unchanged {
        total_pixels: u64,
        commands_total: usize,
    },
    Partial {
        rects: [Rect; MAX_DAMAGE_RECTS],
        rect_count: usize,
        dirty_pixels: u64,
        total_pixels: u64,
    },
    Full {
        reason: FallbackReason,
        total_pixels: u64,
    },
}

impl DamageState {
    pub fn reset(&mut self) {
        self.priming = PrimingState::Cold;
        self.viewport = (0, 0, 0);
        self.spatial_hash = 0;
        self.committed.clear();
        self.scratch_next.clear();
        self.blob_hashes = std::collections::HashMap::new();
    }

    pub fn trim_to_fit(&mut self) {
        self.committed.shrink_to_fit();
        self.scratch_next.clear();
        self.scratch_next.shrink_to_fit();
        self.blob_hashes = std::collections::HashMap::new();
    }

    pub fn plan(&mut self, scene: &Scene, width: u32, height: u32, scale: f32) -> DamageDecision {
        let total_pixels = u64::from(width) * u64::from(height);
        let key = (width, height, scale.to_bits());
        let cmds = scene_paint(scene);
        let spatial_groups = scene_spatial_groups(scene);
        let spatial_ids = scene_paint_spatial_ids(scene);
        let spatial_hash = hash_spatial_groups(spatial_groups, spatial_ids);

        // Skip full command & blob fingerprinting on Frame 1 (`Cold -> Priming` or resize/DPI
        // change): Frame 2 (`Priming -> Primed`) unconditionally populates `committed`.
        if self.viewport != key {
            self.viewport = key;
            self.spatial_hash = spatial_hash;
            self.priming = PrimingState::Priming;
            self.committed.clear();
            self.scratch_next.clear();
            self.blob_hashes.clear();
            return DamageDecision::Full {
                reason: FallbackReason::ViewportOrScaleChanged,
                total_pixels,
            };
        }

        let vp = Rect::new(0, 0, width as i32, height as i32);
        self.blob_hashes.clear();
        self.scratch_next.clear();
        self.scratch_next.reserve(cmds.len());
        for (idx, cmd) in cmds.iter().enumerate() {
            let sid = spatial_ids.get(idx).copied().unwrap_or(0);
            let group = spatial_groups.get(usize::from(sid)).copied();
            self.scratch_next.push(fingerprint_command(
                cmd,
                group,
                vp,
                scale,
                &mut self.blob_hashes,
            ));
        }
        self.blob_hashes.clear();

        if self.priming != PrimingState::Primed {
            self.priming = match self.priming {
                PrimingState::Cold => PrimingState::Priming,
                PrimingState::Priming => PrimingState::Primed,
                PrimingState::Primed => PrimingState::Primed,
            };
            self.spatial_hash = spatial_hash;
            std::mem::swap(&mut self.committed, &mut self.scratch_next);
            return DamageDecision::Full {
                reason: FallbackReason::Priming,
                total_pixels,
            };
        }

        if self.spatial_hash != spatial_hash {
            self.spatial_hash = spatial_hash;
            std::mem::swap(&mut self.committed, &mut self.scratch_next);
            return DamageDecision::Full {
                reason: FallbackReason::SpatialGroupChanged,
                total_pixels,
            };
        }

        // Fast exact-equality check -> 0 work on unchanged scenes.
        if self.committed.len() == self.scratch_next.len()
            && self
                .committed
                .iter()
                .zip(&self.scratch_next)
                .all(|(a, b)| a == b)
        {
            return DamageDecision::Unchanged {
                total_pixels,
                commands_total: cmds.len(),
            };
        }

        // Collect all old + new modified command bounds (common prefix & suffix skipped).
        let old = &self.committed;
        let new = &self.scratch_next;
        let mut prefix = 0usize;
        let min_len = old.len().min(new.len());
        while prefix < min_len && old[prefix] == new[prefix] {
            prefix += 1;
        }
        let mut suffix = 0usize;
        while suffix < min_len - prefix
            && old[old.len() - 1 - suffix] == new[new.len() - 1 - suffix]
        {
            suffix += 1;
        }

        let mut dirty = [Rect::new(0, 0, 0, 0); MAX_DAMAGE_RECTS];
        let mut dirty_len = 0usize;
        let old_mid = &old[prefix..old.len() - suffix];
        let new_mid = &new[prefix..new.len() - suffix];

        // If any layer boundary changed or any command inside a layer changed, treat conservatively.
        let mut layer_touched = old_mid.iter().any(|c| c.is_layer_boundary)
            || new_mid.iter().any(|c| c.is_layer_boundary);
        if !layer_touched {
            // Check if the modified range sits inside an open LayerBegin..LayerEnd pair.
            let mut depth = 0i32;
            for item in &new[..prefix] {
                if item.is_layer_boundary {
                    depth = if item.backdrop_halo.is_some() {
                        depth + 1
                    } else {
                        (depth - 1).max(0)
                    };
                }
            }
            if depth > 0 {
                layer_touched = true;
            }
        }
        if layer_touched {
            std::mem::swap(&mut self.committed, &mut self.scratch_next);
            return DamageDecision::Full {
                reason: FallbackReason::BackdropOrLayerOverlap,
                total_pixels,
            };
        }

        if old_mid.len() == new_mid.len() {
            for (o, n) in old_mid.iter().zip(new_mid.iter()) {
                if o == n {
                    continue;
                }
                if let Some(r) = o.paint_bounds {
                    push_dirty_rect(&mut dirty, &mut dirty_len, r);
                }
                if let Some(r) = n.paint_bounds {
                    push_dirty_rect(&mut dirty, &mut dirty_len, r);
                }
            }
        } else {
            for item in old_mid.iter().chain(new_mid.iter()) {
                if let Some(r) = item.paint_bounds {
                    push_dirty_rect(&mut dirty, &mut dirty_len, r);
                }
            }
        }
        // Also compare unchanged positions inside the middle slice if lengths equal: already covered.
        if dirty_len == 0 {
            std::mem::swap(&mut self.committed, &mut self.scratch_next);
            return DamageDecision::Unchanged {
                total_pixels,
                commands_total: cmds.len(),
            };
        }

        // Ensure dirty rects are pairwise disjoint BEFORE halo soundness checks so merging
        // overlapping L-shaped rects cannot expand into a backdrop/layer halo afterwards.
        make_disjoint(&mut dirty, &mut dirty_len);

        // Enforce conservative backdrop/layer halo soundness: if any dirty rect intersects
        // the expanded sampling halo of ANY Backdrop or LayerBegin (old or new), fall back
        // to full redraw so cross-boundary blur/refraction sampling cannot read stale foreground.
        for item in old.iter().chain(new.iter()) {
            if let Some(halo) = item.backdrop_halo {
                for &d in &dirty[..dirty_len] {
                    if d.intersect(halo).is_some() {
                        std::mem::swap(&mut self.committed, &mut self.scratch_next);
                        return DamageDecision::Full {
                            reason: FallbackReason::BackdropOrLayerOverlap,
                            total_pixels,
                        };
                    }
                }
            }
        }

        let dirty_pixels: u64 = dirty[..dirty_len].iter().map(|r| rect_area(*r)).sum();
        if total_pixels == 0
            || dirty_pixels.saturating_mul(100) > total_pixels * DAMAGE_AREA_FALLBACK_PCT
        {
            std::mem::swap(&mut self.committed, &mut self.scratch_next);
            return DamageDecision::Full {
                reason: FallbackReason::AreaThreshold,
                total_pixels,
            };
        }

        std::mem::swap(&mut self.committed, &mut self.scratch_next);
        DamageDecision::Partial {
            rects: dirty,
            rect_count: dirty_len,
            dirty_pixels,
            total_pixels,
        }
    }

    pub fn command_bounds(&self, idx: usize) -> Option<Rect> {
        self.committed.get(idx).and_then(|c| c.paint_bounds)
    }
}

fn rect_area(r: Rect) -> u64 {
    let [l, t, ri, b] = r.edges();
    u64::from((ri - l).max(0) as u32) * u64::from((b - t).max(0) as u32)
}

fn rect_union(a: Rect, b: Rect) -> Rect {
    let [al, at, ar, ab] = a.edges();
    let [bl, bt, br, bb] = b.edges();
    rect_from_edges(al.min(bl), at.min(bt), ar.max(br), ab.max(bb))
}

fn push_dirty_rect(list: &mut [Rect; MAX_DAMAGE_RECTS], len: &mut usize, rect: Rect) {
    for existing in &mut list[..*len] {
        if existing.intersect(rect).is_some() {
            *existing = rect_union(*existing, rect);
            return;
        }
    }
    if *len < MAX_DAMAGE_RECTS {
        list[*len] = rect;
        *len += 1;
    } else {
        list[MAX_DAMAGE_RECTS - 1] = rect_union(list[MAX_DAMAGE_RECTS - 1], rect);
    }
}

fn make_disjoint(list: &mut [Rect; MAX_DAMAGE_RECTS], len: &mut usize) {
    let mut changed = true;
    while changed {
        changed = false;
        'outer: for i in 0..*len {
            for j in (i + 1)..*len {
                if list[i].intersect(list[j]).is_some() {
                    let merged = rect_union(list[i], list[j]);
                    list[i] = merged;
                    *len -= 1;
                    list[j] = list[*len];
                    changed = true;
                    break 'outer;
                }
            }
        }
    }
}

fn hash_spatial_groups(groups: &[lutara_core::SpatialGroup], ids: &[u8]) -> u64 {
    let mut h = Fnv::new();
    h.write_u64(groups.len() as u64);
    for g in groups {
        h.write_i32(g.offset[0]);
        h.write_i32(g.offset[1]);
        if let Some(c) = g.clip {
            h.write_u8(1);
            h.write_rect(c);
        } else {
            h.write_u8(0);
        }
    }
    h.write_bytes(ids);
    h.finish()
}

fn phys_rect(r: Rect, scale: f32, shift: [i32; 2]) -> Rect {
    let unit = (scale - 1.0).abs() <= f32::EPSILON;
    let [l, t, ri, b] = r.edges().map(|v| {
        if unit {
            v
        } else {
            (v as f32 * scale).round() as i32
        }
    });
    let dx = if unit {
        shift[0]
    } else {
        (shift[0] as f32 * scale).round() as i32
    };
    let dy = if unit {
        shift[1]
    } else {
        (shift[1] as f32 * scale).round() as i32
    };
    rect_from_edges(
        l.saturating_add(dx),
        t.saturating_add(dy),
        ri.saturating_add(dx),
        b.saturating_add(dy),
    )
}

fn expand_rect(r: Rect, pad: i32) -> Rect {
    let [l, t, ri, b] = r.edges();
    rect_from_edges(
        l.saturating_sub(pad),
        t.saturating_sub(pad),
        ri.saturating_add(pad),
        b.saturating_add(pad),
    )
}

fn content_hash(bytes: &[u8], cache: &mut std::collections::HashMap<(usize, usize), u64>) -> u64 {
    let key = (bytes.as_ptr() as usize, bytes.len());
    if let Some(&cached) = cache.get(&key) {
        return cached;
    }
    let mut h = Fnv::new();
    h.write_u64(bytes.len() as u64);
    h.write_bytes(bytes);
    let digest = h.finish();
    cache.insert(key, digest);
    digest
}

fn fingerprint_command(
    cmd: &Command,
    group: Option<lutara_core::SpatialGroup>,
    viewport: Rect,
    scale: f32,
    blob_hashes: &mut std::collections::HashMap<(usize, usize), u64>,
) -> CmdFingerprint {
    let shift = group.map_or([0, 0], |g| g.offset);
    let group_clip = group
        .and_then(|g| g.clip)
        .map(|c| phys_rect(c, scale, [0, 0]));
    let clamp_clip = |r: Rect| -> Option<Rect> {
        let r = if let Some(gc) = group_clip {
            r.intersect(gc)?
        } else {
            r
        };
        r.intersect(viewport)
    };
    let mut h = Fnv::new();
    h.write_i32(shift[0]);
    h.write_i32(shift[1]);
    let [vw, vh] = {
        let [l, t, r, b] = viewport.edges();
        [(r - l).max(0) as u32, (b - t).max(0) as u32]
    };

    match cmd {
        Command::Solid(bounds, color) => {
            h.write_u8(1);
            h.write_rect(*bounds);
            h.write_bytes(&[color.0, color.1, color.2, color.3]);
            CmdFingerprint {
                hash: h.finish(),
                paint_bounds: clamp_clip(phys_rect(*bounds, scale, shift)),
                backdrop_halo: None,
                is_layer_boundary: false,
            }
        }
        Command::Rounded {
            bounds,
            visible,
            radius,
            color,
        } => {
            h.write_u8(2);
            h.write_rect(*bounds);
            h.write_rect(*visible);
            h.write_u8(*radius);
            h.write_bytes(&[color.0, color.1, color.2, color.3]);
            CmdFingerprint {
                hash: h.finish(),
                paint_bounds: clamp_clip(phys_rect(*visible, scale, shift)),
                backdrop_halo: None,
                is_layer_boundary: false,
            }
        }
        Command::Image {
            bounds,
            visible,
            image,
        } => {
            h.write_u8(3);
            h.write_rect(*bounds);
            h.write_rect(*visible);
            let (iw, ih) = image.dimensions();
            h.write_u32(iw);
            h.write_u32(ih);
            h.write_u64(image_content_id(image));
            CmdFingerprint {
                hash: h.finish(),
                paint_bounds: clamp_clip(phys_rect(*visible, scale, shift)),
                backdrop_halo: None,
                is_layer_boundary: false,
            }
        }
        Command::Mask {
            bounds,
            clip,
            scale: mask_scale,
            color,
            coverage,
        } => {
            h.write_u8(4);
            h.write_rect(*bounds);
            h.write_rect(*clip);
            h.write_u32(mask_scale.to_bits());
            h.write_bytes(&[color.0, color.1, color.2, color.3]);
            h.write_u64(content_hash(coverage, blob_hashes));
            // Compute exact physical destination intersection.
            let phys_clip = phys_rect(*clip, scale, shift);
            let dx = (shift[0] as f32 * scale).round() as i32;
            let dy = (shift[1] as f32 * scale).round() as i32;
            let dst = if (*mask_scale - scale).abs() <= 1e-4 {
                let [l, t, r, b] = bounds.edges();
                rect_from_edges(
                    l.saturating_add(dx),
                    t.saturating_add(dy),
                    r.saturating_add(dx),
                    b.saturating_add(dy),
                )
            } else {
                let ratio = scale / *mask_scale;
                let [l, t, r, b] = bounds.edges();
                rect_from_edges(
                    (l as f32 * ratio).round() as i32 + dx,
                    (t as f32 * ratio).round() as i32 + dy,
                    (r as f32 * ratio).round() as i32 + dx,
                    (b as f32 * ratio).round() as i32 + dy,
                )
            };
            CmdFingerprint {
                hash: h.finish(),
                paint_bounds: dst.intersect(phys_clip).and_then(clamp_clip),
                backdrop_halo: None,
                is_layer_boundary: false,
            }
        }
        Command::Effect {
            bounds,
            visible,
            radius,
            color,
            effect,
        } => {
            h.write_u8(5);
            h.write_rect(*bounds);
            h.write_rect(*visible);
            h.write_u8(*radius);
            h.write_bytes(&[color.0, color.1, color.2, color.3]);
            let base_vis = clamp_clip(phys_rect(*visible, scale, shift));
            let mut halo = None;
            let mut layer_boundary = false;
            match effect {
                Effect::Shadow(softness) => {
                    h.write_u8(10);
                    h.write_u8(*softness);
                }
                Effect::Border(w) => {
                    h.write_u8(11);
                    h.write_u8(*w);
                }
                Effect::Gradient(g) => {
                    h.write_u8(12);
                    match *g {
                        lutara_core::Gradient::Horizontal(a, b) => {
                            h.write_u8(1);
                            h.write_bytes(&[a.0, a.1, a.2, a.3, b.0, b.1, b.2, b.3]);
                        }
                        lutara_core::Gradient::Vertical(a, b) => {
                            h.write_u8(2);
                            h.write_bytes(&[a.0, a.1, a.2, a.3, b.0, b.1, b.2, b.3]);
                        }
                        lutara_core::Gradient::Radial(a, b) => {
                            h.write_u8(3);
                            h.write_bytes(&[a.0, a.1, a.2, a.3, b.0, b.1, b.2, b.3]);
                        }
                    }
                }
                Effect::Ramp(g) => {
                    h.write_u8(13);
                    h.write_u8(gradient_kind(g) as u8);
                    for &(pos, c) in gradient_stops(g) {
                        h.write_bytes(&[pos, c.0, c.1, c.2, c.3]);
                    }
                }
                Effect::Backdrop(blur, optics) => {
                    h.write_u8(14);
                    let (rad, tint, sat, con) = backdrop_parts(*blur);
                    h.write_bytes(&[rad, tint.0, tint.1, tint.2, tint.3, sat, con]);
                    let extra_margin = match optics {
                        None => {
                            h.write_u8(0);
                            0i32
                        }
                        Some(BackdropOptics::Liquid(g)) => {
                            h.write_u8(1);
                            h.write_bytes(&[
                                g.bevel,
                                g.displacement,
                                g.dispersion,
                                g.magnification,
                                g.ior,
                                g.rim_light,
                                g.specular,
                                g.edge_absorption,
                                g.rim_width,
                                g.tail_x as u8,
                                g.tail_y as u8,
                                g.tail_blend,
                            ]);
                            ((f32::from(g.displacement) * scale).ceil() as i32)
                                .saturating_add((f32::from(g.tail_blend) * scale).ceil() as i32)
                                .saturating_add(16)
                        }
                        Some(BackdropOptics::Fluted(f)) => {
                            h.write_u8(2);
                            h.write_bytes(&[
                                f.rib,
                                f.refraction,
                                f.dispersion,
                                f.angle_deg as u8,
                                f.highlight,
                                f.depth,
                            ]);
                            ((f32::from(f.rib) * scale).ceil() as i32).saturating_add(16)
                        }
                    };
                    if let Some(area) = base_vis {
                        let step = ((f32::from(rad.max(5)) * scale).round() as u32).min(32);
                        let crop_halo = Crop::new(area, [vw, vh], step, extra_margin.max(0) as u32)
                            .map(|c| {
                                rect_from_edges(
                                    c.origin[0] as i32,
                                    c.origin[1] as i32,
                                    (c.origin[0] + c.size[0]) as i32,
                                    (c.origin[1] + c.size[1]) as i32,
                                )
                            })
                            .unwrap_or_else(|| {
                                expand_rect(area, (step as i32).saturating_mul(2) + extra_margin)
                            });
                        halo = expand_rect(crop_halo, (step as i32).saturating_add(2))
                            .intersect(viewport);
                    }
                }
                Effect::LayerBegin(blur) => {
                    h.write_u8(15);
                    h.write_u8(*blur);
                    layer_boundary = true;
                    if let Some(area) = base_vis {
                        let pad = ((f32::from(*blur) * scale).round() as i32).clamp(2, 32) * 2 + 2;
                        halo = expand_rect(area, pad).intersect(viewport);
                    }
                }
                Effect::LayerEnd => {
                    h.write_u8(16);
                    layer_boundary = true;
                }
                Effect::Accent(field) => {
                    h.write_u8(17);
                    h.write_u8(field.kind as u8);
                    h.write_u32(field.strength.to_bits());
                    h.write_u32(field.progress.to_bits());
                    h.write_u32(field.seed);
                    h.write_u32(field.radius.to_bits());
                    h.write_u32(field.width.to_bits());
                    for pt in field.points {
                        h.write_u32(pt[0].to_bits());
                        h.write_u32(pt[1].to_bits());
                    }
                    h.write_u32(field.param_a.to_bits());
                    h.write_u32(field.param_b.to_bits());
                    h.write_u32(field.param_c.to_bits());
                    h.write_u32(field.param_d.to_bits());
                    h.write_u32(field.steps);
                    h.write_u32(field.packed_flags());
                    for c in field.colors {
                        h.write_bytes(&[c.0, c.1, c.2, c.3]);
                    }
                    for &s in field.samples() {
                        h.write_u32(s.to_bits());
                    }
                    let _ = accent_reaches;
                }
                Effect::CustomShader(mat) => {
                    h.write_u8(18);
                    h.write_u64(mat.spec.content_hash());
                    h.write_u32(mat.time.to_bits());
                    h.write_bytes(&[
                        mat.fallback.0,
                        mat.fallback.1,
                        mat.fallback.2,
                        mat.fallback.3,
                    ]);
                    match mat.fallback_gradient {
                        None => h.write_u8(0),
                        Some(lutara_core::Gradient::Horizontal(a, b)) => {
                            h.write_u8(1);
                            h.write_bytes(&[a.0, a.1, a.2, a.3, b.0, b.1, b.2, b.3]);
                        }
                        Some(lutara_core::Gradient::Vertical(a, b)) => {
                            h.write_u8(2);
                            h.write_bytes(&[a.0, a.1, a.2, a.3, b.0, b.1, b.2, b.3]);
                        }
                        Some(lutara_core::Gradient::Radial(a, b)) => {
                            h.write_u8(3);
                            h.write_bytes(&[a.0, a.1, a.2, a.3, b.0, b.1, b.2, b.3]);
                        }
                    }
                    for slot in mat.uniforms.slots() {
                        for &v in slot {
                            h.write_u32(v.to_bits());
                        }
                    }
                }
                Effect::ExternalSurface(surf) => {
                    h.write_u8(19);
                    h.write_u64(surf.id);
                    h.write_u64(surf.revision);
                    h.write_u8(u8::from(surf.origin_top_left));
                    h.write_u64(surf.sync_epoch);
                    match &surf.fallback {
                        None => h.write_u8(0),
                        Some(img) => {
                            let (iw, ih) = img.dimensions();
                            h.write_u8(1);
                            h.write_u32(iw);
                            h.write_u32(ih);
                            h.write_u64(image_content_id(img));
                        }
                    }
                }
            }
            CmdFingerprint {
                hash: h.finish(),
                paint_bounds: base_vis,
                backdrop_halo: halo,
                is_layer_boundary: layer_boundary,
            }
        }
    }
}

struct Fnv(u64);
impl Fnv {
    const fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    fn write_bytes(&mut self, bytes: &[u8]) {
        // Fold 8-byte words in safe Rust so large image/mask ABA hashing avoids byte-at-a-time
        // loops while still hashing every single byte.
        let chunks = bytes.as_chunks::<8>().0;
        for chunk in chunks {
            let word = u64::from_le_bytes(*chunk);
            self.0 ^= word;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3).rotate_left(23);
        }
        for &b in bytes.as_chunks::<8>().1 {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    fn write_u8(&mut self, v: u8) {
        self.write_bytes(&[v]);
    }
    fn write_i32(&mut self, v: i32) {
        self.write_bytes(&v.to_le_bytes());
    }
    fn write_u32(&mut self, v: u32) {
        self.write_bytes(&v.to_le_bytes());
    }
    fn write_u64(&mut self, v: u64) {
        self.write_bytes(&v.to_le_bytes());
    }
    fn write_rect(&mut self, r: Rect) {
        for e in r.edges() {
            self.write_i32(e);
        }
    }
    const fn finish(self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CpuSurface;
    use lutara_core::{BackdropBlur, Color, FlutedGlass, Glow, LiquidGlass, Rect, Scene};

    fn assert_oracle_eq(surface: &CpuSurface, scene: &Scene, scale: f32, label: &str) {
        let mut oracle = CpuSurface::new(surface.pixels.width(), surface.pixels.height()).unwrap();
        oracle.render_scaled(scene, scale);
        assert_eq!(
            surface.rgba(),
            oracle.rgba(),
            "partial redraw diverged from full-redraw oracle on {label}"
        );
    }

    #[test]
    fn exp2_staged_shrink_canonical_480_180_workload_meets_budget() {
        let mut surface = CpuSurface::new(480, 240).unwrap();
        let bg = Rect::new(0, 0, 480, 240);
        let wide = Rect::new(0, 0, 480, 240);
        let narrow = Rect::new(0, 0, 180, 240);

        let make_scene = |rect: Option<Rect>| {
            let mut s = Scene::default();
            s.rect(bg, bg, Color::rgb(24, 30, 44));
            if let Some(r) = rect {
                s.backdrop(r, r, 6, BackdropBlur::new(2));
            }
            s
        };
        let s_wide = make_scene(Some(wide));
        let s_narrow = make_scene(Some(narrow));
        let s_plain = make_scene(None);

        // 80 alternating frames: 480 <-> 180 px.
        for i in 0..80 {
            surface.render(if i % 2 == 0 { &s_wide } else { &s_narrow });
        }
        assert_eq!(
            surface.scratch_allocations(),
            1,
            "alternating 480/180 workload must not thrash (was 81 in naive 2x)"
        );
        let peak_bytes = surface.blur_scratch_bytes();
        assert_eq!(peak_bytes, 115_200);

        // 16 settled narrow frames -> shrinks once and reclaims memory.
        for _ in 0..16 {
            surface.render(&s_narrow);
        }
        assert_eq!(surface.blur_scratch_bytes(), 44_160);
        assert_eq!(surface.scratch_allocations(), 2);

        // 4 no-effect frames -> releases completely.
        for _ in 0..4 {
            surface.render(&s_plain);
        }
        assert_eq!(surface.blur_scratch_bytes(), 0);
        assert_eq!(surface.scratch_allocations(), 3);
        assert!(surface.scratch_allocations() <= 4);
    }

    #[test]
    fn exp4_partial_redraw_oracle_equivalence_across_all_hazard_classes() {
        let vp = Rect::new(0, 0, 512, 320);
        let mut surface = CpuSurface::new(512, 320).unwrap();

        let base_scene = |btn_x: i32, btn_color: Color, overlay_alpha: u8, glass_x: i32| {
            let mut s = Scene::default();
            s.rect(vp, vp, Color::rgb(18, 22, 30));
            // 1. Nested clipped translucent cards
            let outer_clip = Rect::new(16, 16, 200, 120);
            s.rounded_rect(
                Rect::new(10, 10, 220, 140),
                outer_clip,
                10,
                Color(45, 70, 120, 200),
            );
            // 2. Shadow + Glow accent
            s.shadow(Rect::new(260, 24, 96, 48), vp, 8, 12, Color(0, 0, 0, 110));
            s.accent(Rect::new(260, 24, 96, 48), vp, 8, Glow::soft());
            // 3. Disjoint button that moves / changes color
            s.rounded_rect(Rect::new(btn_x, 220, 72, 32), vp, 6, btn_color);
            // 4. Translucent overlay over button
            if overlay_alpha > 0 {
                s.rounded_rect(
                    Rect::new(btn_x + 20, 210, 60, 44),
                    vp,
                    8,
                    Color(255, 255, 255, overlay_alpha),
                );
            }
            // 5. LiquidGlass + FlutedGlass + BackdropBlur at top-right (disjoint from y=220)
            let g_rect = Rect::new(glass_x, 20, 110, 80);
            s.liquid_glass(g_rect, vp, 12, LiquidGlass::clear());
            let f_rect = Rect::new(380, 115, 110, 60);
            s.fluted_glass(f_rect, vp, 8, FlutedGlass::reeded());
            // 6. Isolated foreground blur layer
            let fg_rect = Rect::new(24, 150, 96, 40);
            if s.begin_foreground_blur(fg_rect, vp, 6, 4) {
                s.rounded_rect(fg_rect, vp, 6, Color::rgb(90, 180, 255));
                s.end_foreground_blur();
            }
            s
        };

        // Prime 2 frames.
        let s0 = base_scene(30, Color::rgb(60, 130, 240), 0, 380);
        let st1 = surface.render_incremental(&s0, 1.0);
        assert_eq!(st1.mode, RedrawMode::Full);
        assert_eq!(st1.fallback, Some(FallbackReason::ViewportOrScaleChanged));
        assert_oracle_eq(&surface, &s0, 1.0, "frame 1");

        let st2 = surface.render_incremental(&s0, 1.0);
        assert_eq!(st2.mode, RedrawMode::Full);
        assert_eq!(st2.fallback, Some(FallbackReason::Priming));
        assert_oracle_eq(&surface, &s0, 1.0, "frame 2 priming");

        // Identical frame -> Unchanged (0 commands replayed).
        let st_same = surface.render_incremental(&s0, 1.0);
        assert_eq!(st_same.mode, RedrawMode::Unchanged);
        assert_eq!(st_same.commands_replayed, 0);
        assert_oracle_eq(&surface, &s0, 1.0, "unchanged");

        // Case A: Disjoint button color change + translucent overlay -> PARTIAL redraw (skips glass/fluted/fg blur!).
        let s_a = base_scene(30, Color::rgb(240, 80, 90), 96, 380);
        let st_a = surface.render_incremental(&s_a, 1.0);
        assert_eq!(st_a.mode, RedrawMode::Partial);
        assert!(st_a.dirty_pixels < st_a.total_pixels / 4);
        assert!(st_a.commands_replayed < st_a.commands_total);
        assert_oracle_eq(&surface, &s_a, 1.0, "disjoint button + translucent overlay");

        // Case B: Button moves (verifies BOTH old and new bounds are cleared cleanly!).
        let s_b = base_scene(160, Color::rgb(40, 200, 140), 64, 380);
        let st_b = surface.render_incremental(&s_b, 1.0);
        assert_eq!(st_b.mode, RedrawMode::Partial);
        assert_oracle_eq(&surface, &s_b, 1.0, "moved button old+new bounds");

        // Case C: Dirty region overlaps LiquidGlass halo -> conservative FULL fallback!
        let s_c = base_scene(160, Color::rgb(40, 200, 140), 64, 360);
        let st_c = surface.render_incremental(&s_c, 1.0);
        assert_eq!(st_c.mode, RedrawMode::Full);
        assert_eq!(st_c.fallback, Some(FallbackReason::BackdropOrLayerOverlap));
        assert_oracle_eq(&surface, &s_c, 1.0, "liquid glass overlap fallback");

        // Case D: Scale change -> FULL fallback, still exact.
        let st_d = surface.render_incremental(&s_c, 1.25);
        assert_eq!(st_d.mode, RedrawMode::Full);
        assert_eq!(st_d.fallback, Some(FallbackReason::ViewportOrScaleChanged));
        assert_oracle_eq(&surface, &s_c, 1.25, "scale change");

        // Case E: > 45% area change -> AreaThreshold FULL fallback.
        let mut s_big1 = Scene::default();
        s_big1.rect(vp, vp, Color::rgb(10, 10, 10));
        let mut s_big2 = Scene::default();
        s_big2.rect(vp, vp, Color::rgb(200, 50, 50));
        surface.render_incremental(&s_big1, 1.0);
        surface.render_incremental(&s_big1, 1.0);
        surface.render_incremental(&s_big1, 1.0);
        let st_e = surface.render_incremental(&s_big2, 1.0);
        assert_eq!(st_e.mode, RedrawMode::Full);
        assert_eq!(st_e.fallback, Some(FallbackReason::AreaThreshold));
        assert_oracle_eq(&surface, &s_big2, 1.0, "area threshold fallback");
    }

    #[test]
    fn disjoint_union_before_backdrop_halo_check_prevents_l_shape_stale_sample() {
        let vp = Rect::new(0, 0, 400, 400);
        // Backdrop sits at (220, 220, 40, 40) with halo expanding upward/leftward to ~[200..280].
        // Two overlapping dirty rects form an L-shape whose individual rects miss the halo
        // but whose merged bounding box [50..215, 50..215] intersects the halo!
        let make = |a: Rect, b: Rect, col_a: Color, col_b: Color| {
            let mut s = Scene::default();
            s.rect(vp, vp, Color::rgb(12, 14, 18));
            s.rect(a, vp, col_a);
            s.rect(b, vp, col_b);
            s.backdrop(
                Rect::new(210, 210, 40, 40),
                vp,
                4,
                lutara_core::BackdropBlur::new(8),
            );
            s
        };
        let r_a = Rect::new(50, 50, 170, 20); // right=220, bottom=70 (misses y>=202 halo)
        let r_b = Rect::new(50, 50, 20, 170); // right=70, bottom=220 (misses x>=202 halo)
        let mut surface = CpuSurface::new(400, 400).unwrap();
        let s0 = make(r_a, r_b, Color::rgb(40, 50, 60), Color::rgb(40, 50, 60));
        surface.render_incremental(&s0, 1.0);
        surface.render_incremental(&s0, 1.0);
        let s1 = make(r_a, r_b, Color::rgb(200, 50, 60), Color::rgb(40, 200, 60));
        let st = surface.render_incremental(&s1, 1.0);
        assert_eq!(st.mode, RedrawMode::Full);
        assert_eq!(st.fallback, Some(FallbackReason::BackdropOrLayerOverlap));
        assert_oracle_eq(&surface, &s1, 1.0, "L-shape merged dirty halo fallback");
    }

    #[test]
    fn custom_shader_and_external_surface_fallback_changes_invalidate_damage() {
        let vp = Rect::new(0, 0, 160, 120);
        let spec = lutara_core::ShaderSpec::new(
            "@fragment fn fs_main(in: CustomVertex) -> @location(0) vec4f { return vec4f(1.0); }",
        )
        .unwrap();
        let mut surface = CpuSurface::new(160, 120).unwrap();
        let mat_scene = |fb: Color, grad: Option<lutara_core::Gradient>| {
            let mut s = Scene::default();
            let mut m = lutara_core::CustomMaterial::new(spec.clone(), fb);
            if let Some(g) = grad {
                m = m.fallback_gradient(g);
            }
            s.custom_material(Rect::new(10, 10, 40, 40), vp, 0, m);
            s
        };
        let s0 = mat_scene(Color::rgb(10, 20, 30), None);
        surface.render_incremental(&s0, 1.0);
        surface.render_incremental(&s0, 1.0);
        let s1 = mat_scene(Color::rgb(200, 20, 30), None);
        assert_eq!(
            surface.render_incremental(&s1, 1.0).mode,
            RedrawMode::Partial
        );
        assert_oracle_eq(&surface, &s1, 1.0, "custom shader fallback color");
        let s2 = mat_scene(
            Color::rgb(200, 20, 30),
            Some(lutara_core::Gradient::Horizontal(
                Color::rgb(0, 0, 255),
                Color::rgb(255, 255, 0),
            )),
        );
        assert_eq!(
            surface.render_incremental(&s2, 1.0).mode,
            RedrawMode::Partial
        );
        assert_oracle_eq(&surface, &s2, 1.0, "custom shader fallback gradient");

        let ext_scene = |r: u8| {
            let mut s = Scene::default();
            let img = lutara_core::RgbaImage::new(2, 1, &[r, 0, 0, 255, r, 10, 20, 255]).unwrap();
            let surf = lutara_core::ExternalSurface::new(7, 2, 1)
                .unwrap()
                .fallback(img);
            s.external_surface(Rect::new(80, 10, 40, 40), vp, 0, surf);
            s
        };
        let e0 = ext_scene(10);
        surface.render_incremental(&e0, 1.0);
        surface.render_incremental(&e0, 1.0);
        let e1 = ext_scene(220);
        assert_eq!(
            surface.render_incremental(&e1, 1.0).mode,
            RedrawMode::Partial
        );
        assert_oracle_eq(&surface, &e1, 1.0, "external surface fallback change");
    }
}
