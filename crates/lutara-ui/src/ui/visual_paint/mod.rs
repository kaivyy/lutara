use super::{Avatar, IconKind, IconSource, Ui, layout::Node, motion::SpinnerSpec, visual::Visual};
use crate::core::{RectExt, SceneExt, TextStyleExt, scene_paint, scene_push_motion};
use crate::{Color, IconStyle, Rect, Scene, SpinnerVariant, TextEngine, VectorIcon};
use std::f32::consts::TAU;
use std::io;
use std::sync::Arc;

const ICON_CACHE_CAP: usize = 64;

mod icons;
mod spinner;
use icons::{
    rasterize_icon, rasterize_icon_styled, rasterize_vector_icon, sd_arc, sd_ring, sd_seg,
};
pub(in crate::ui) use spinner::rasterize_spinner_layer;

impl TextEngine {
    pub(super) fn paint_visual(
        &mut self,
        scene: &mut Scene,
        ui: &super::Ui,
        node: &Node,
        clip: Rect,
        visual: &Visual,
        lift: f32,
    ) -> io::Result<()> {
        let bounds = node.bounds;
        let theme = node.leaf.theme;
        let colors = theme.colors;
        let mut style = node.leaf.text_style;
        match visual {
            Visual::Region(role) => {
                if *role == super::Role::Toast {
                    let r = theme.overlay_radius;
                    scene.rounded_rect(bounds, clip, r, colors.border_subtle);
                    scene.rounded_rect(
                        bounds.inset(1),
                        clip,
                        r.saturating_sub(1),
                        colors.surface_elevated,
                    );
                }
            }
            Visual::Progress {
                percent,
                fill: custom_fill,
                track: custom_track,
                radius: custom_radius,
            } => {
                let frac = ui.progress_value(node.leaf.id, *percent);
                let mut caption = bounds;
                caption.set_bottom(caption.top().saturating_add(style.line_height()));
                let left =
                    self.append_readout(scene, &format!("{percent}%"), style, caption, clip)?;
                caption.set_right(left.saturating_sub(i32::from(theme.spacing.gap)));
                self.append_text(scene, &node.leaf.text, style, caption, clip)?;
                let width = bounds.right().saturating_sub(bounds.left());
                let filled = (width as f32 * frac).round() as i32;
                let track = Rect::new(bounds.left(), bounds.bottom().saturating_sub(7), width, 6);
                let r = custom_radius.unwrap_or(3).min(3);
                scene.rounded_rect(track, clip, r, custom_track.unwrap_or(colors.secondary));
                if filled > 0 {
                    scene.rounded_rect(
                        Rect::new(track.left(), track.top(), filled.max(6).min(width), 6),
                        clip,
                        r,
                        custom_fill.unwrap_or(colors.accent),
                    );
                }
            }
            Visual::RingProgress {
                percent,
                size,
                thickness,
                fill: custom_fill,
                track: custom_track,
                show_percent,
            } => {
                let frac = ui.progress_value(node.leaf.id, *percent);
                let bw = bounds.right().saturating_sub(bounds.left()).max(1);
                let bh = bounds.bottom().saturating_sub(bounds.top()).max(1);
                let d = i32::from(*size).min(bw).min(bh).max(16);
                let ox = bounds.left().saturating_add((bw - d) / 2);
                let oy = bounds.top().saturating_add((bh - d) / 2);
                let ring_rect = Rect::new(ox, oy, d, d);
                if ring_rect.intersect(clip).is_some() {
                    let scale = self.scale();
                    let px = ((d as f32 * scale).round() as u16).clamp(16, 256);
                    let stroke_px = (f32::from((*thickness).clamp(2, 16)) * scale).max(2.0);
                    let stroke_q = (stroke_px * 10.0).round() as u16;
                    let track_mask = self.cached_ring_mask(px, stroke_q, 3600);
                    let side = i32::from(px);
                    let emit_mask = |scene: &mut Scene, ink: crate::Color, cov: Arc<[u8]>| {
                        if (scale - 1.0).abs() > f32::EPSILON {
                            let left = (ox as f32 * scale).round() as i32;
                            let top = (oy as f32 * scale).round() as i32;
                            scene.scaled_mask(
                                Rect::new(left, top, side, side),
                                clip,
                                scale,
                                ink,
                                cov,
                            );
                        } else {
                            scene.mask(Rect::new(ox, oy, side, side), clip, ink, cov);
                        }
                    };
                    let track_col = custom_track.unwrap_or(colors.border_subtle);
                    emit_mask(scene, track_col, track_mask);
                    if frac > 0.002 {
                        let deg10 = (frac.clamp(0.0, 1.0) * 3600.0).round() as u16;
                        let arc_mask = self.cached_ring_mask(px, stroke_q, deg10.max(1));
                        let fill_col = custom_fill.unwrap_or(colors.accent);
                        emit_mask(scene, fill_col, arc_mask);
                    }
                    if *show_percent && d >= 36 {
                        let mut pct_style = style;
                        pct_style.size = ((d / 4).clamp(10, 18)) as u8;
                        pct_style.weight = 600;
                        pct_style.color = colors.foreground;
                        let lh = pct_style.line_height();
                        let ty = oy.saturating_add((d - lh) / 2);
                        let inner = Rect::new(ox, ty, d, lh.max(1));
                        self.append_centered(
                            scene,
                            &format!("{percent}%"),
                            pct_style,
                            inner,
                            clip,
                        )?;
                    }
                }
            }
            Visual::Skeleton {
                height: _,
                radius,
                shimmer,
                color,
                highlight,
            } => {
                let bw = bounds.right().saturating_sub(bounds.left()).max(1);
                let bh = bounds.bottom().saturating_sub(bounds.top()).max(1);
                let max_r = (bw.min(bh) / 2).clamp(0, 255) as u8;
                let r = radius.unwrap_or(theme.button_radius).min(max_r);
                let base = color.unwrap_or(colors.secondary);
                if *shimmer && let Some(t) = ui.shimmer_progress() {
                    let hi_col = highlight.unwrap_or_else(|| {
                        if colors.is_light() {
                            base.mix(colors.surface, 150)
                        } else {
                            base.mix(colors.foreground, 28)
                        }
                    });
                    let c = -25.0 + t * 150.0;
                    let band_fade =
                        (1.0 - ((c - 50.0).abs() - 50.0).max(0.0) / 25.0).clamp(0.0, 1.0);
                    let peak = base.mix(hi_col, (band_fade * 255.0).round() as u8);
                    let lo = (c - 26.0).clamp(0.0, 100.0).round() as u8;
                    let mid = (c.clamp(0.0, 100.0).round() as u8).max(lo);
                    let hi = (c + 26.0).clamp(0.0, 100.0).round() as u8;
                    let hi = hi.max(mid);
                    let stops = [(0, base), (lo, base), (mid, peak), (hi, base), (100, base)];
                    if let Ok(ramp) = crate::MultiGradient::new(crate::Ramp::Horizontal, &stops) {
                        scene.multi_gradient(bounds, clip, r, ramp);
                    } else {
                        scene.rounded_rect(bounds, clip, r, base);
                    }
                } else {
                    scene.rounded_rect(bounds, clip, r, base);
                }
            }
            Visual::Loading => {
                let top = bounds.top().saturating_add((style.line_height() - 4) / 2);
                for dx in [0, 7, 14] {
                    scene.rounded_rect(
                        Rect::new(bounds.left().saturating_add(dx), top, 4, 4),
                        clip,
                        2,
                        colors.muted,
                    );
                }
                let mut line = bounds;
                line.set_left(
                    line.left()
                        .saturating_add(18 + i32::from(theme.spacing.gap)),
                );
                self.append_text(scene, &node.leaf.text, style, line, clip)?;
            }
            Visual::Image(image) => scene.image(bounds.left(), bounds.top(), clip, image)?,
            Visual::Avatar(_) | Visual::Icon(_) => {
                let side = match visual {
                    Visual::Avatar(_) => Avatar::SIZE,
                    Visual::Icon(src) => src.preferred_size(18),
                    _ => unreachable!(),
                };
                let width = bounds.right().saturating_sub(bounds.left());
                let height = bounds.bottom().saturating_sub(bounds.top());
                let top = bounds.top().saturating_add((height - side) / 2);
                let left = if matches!(visual, Visual::Icon(_)) && node.leaf.text.is_empty() {
                    bounds.left().saturating_add((width - side) / 2)
                } else {
                    bounds.left()
                };
                let mark = Rect::new(left, top, side, side);
                match visual {
                    Visual::Avatar(Some(image)) => {
                        scene.image(mark.left(), mark.top(), clip, image)?
                    }
                    Visual::Avatar(None) => {
                        let r = (Avatar::SIZE / 2) as u8;
                        scene.rounded_rect(mark, clip, r, colors.border_subtle);
                        scene.rounded_rect(
                            mark.inset(1),
                            clip,
                            r.saturating_sub(1),
                            colors.secondary,
                        );
                        let mut line = mark;
                        line.set_top(top.saturating_add((side - style.line_height()) / 2));
                        self.append_centered(
                            scene,
                            &Avatar::initials(&node.leaf.text),
                            style,
                            line,
                            clip,
                        )?;
                    }
                    Visual::Icon(source) => {
                        self.paint_icon_source(scene, mark, clip, source, colors.muted)?
                    }
                    _ => unreachable!(),
                }
                if !node.leaf.text.is_empty() {
                    let mut line = bounds;
                    line.set_left(mark.right().saturating_add(i32::from(theme.spacing.gap)));
                    line.set_top(
                        bounds
                            .top()
                            .saturating_add((height - style.line_height()) / 2),
                    );
                    self.append_text(scene, &node.leaf.text, style, line, clip)?;
                }
            }
            Visual::Spinner(_) => unreachable!("animated paint is assembled by append_ui"),
            Visual::Card {
                fill,
                elevation,
                style: local,
                ancestor,
                ..
            } => {
                let radius = local.radius.unwrap_or(theme.card_radius);
                let base_elev = local.elevation.unwrap_or(*elevation).min(32);
                let elev = if base_elev > 0 {
                    (f32::from(base_elev) + lift * 4.0).round().clamp(0.0, 32.0) as u8
                } else {
                    0
                };
                if elev > 0
                    && let Some(outer) = ancestor
                {
                    let is_liquid = matches!(fill, Some(super::visual::Fill::Liquid(_)));
                    let (dx, default_dy) = match local.shadow_offset {
                        Some((ox, oy)) => (i32::from(ox), i32::from(oy)),
                        None => (
                            0,
                            if is_liquid {
                                (i32::from(elev) / 2).max(2)
                            } else {
                                (i32::from(elev) / 3).max(1)
                            },
                        ),
                    };
                    if local.shadow_color.is_none() && local.shadow_offset.is_none() {
                        // Dual contact + ambient elevation shadow for refined depth on floating cards.
                        let amb_rect = crate::core::rect_from_edges(
                            bounds.left().saturating_add(dx),
                            bounds.top().saturating_add(default_dy),
                            bounds.right().saturating_add(dx),
                            bounds.bottom().saturating_add(default_dy),
                        );
                        let amb_alpha = if colors.is_light() {
                            if is_liquid { 22 } else { 18 }
                        } else if is_liquid {
                            64
                        } else {
                            52
                        };
                        scene.shadow(
                            amb_rect,
                            *outer,
                            radius,
                            elev,
                            crate::Color(0, 0, 0, amb_alpha),
                        );
                        let con_blur = (elev / 3).clamp(2, 6);
                        let con_rect = crate::core::rect_from_edges(
                            bounds.left(),
                            bounds.top().saturating_add(2),
                            bounds.right(),
                            bounds.bottom().saturating_add(2),
                        );
                        let con_alpha = if colors.is_light() {
                            if is_liquid { 16 } else { 12 }
                        } else if is_liquid {
                            46
                        } else {
                            36
                        };
                        scene.shadow(
                            con_rect,
                            *outer,
                            radius,
                            con_blur,
                            crate::Color(0, 0, 0, con_alpha),
                        );
                    } else {
                        let shadow = crate::core::rect_from_edges(
                            bounds.left().saturating_add(dx),
                            bounds.top().saturating_add(default_dy),
                            bounds.right().saturating_add(dx),
                            bounds.bottom().saturating_add(default_dy),
                        );
                        let shadow_col = local.shadow_color.unwrap_or_else(|| {
                            let alpha = if colors.background.luminance() > 0.4 {
                                28
                            } else {
                                80
                            };
                            crate::Color(0, 0, 0, alpha)
                        });
                        scene.shadow(shadow, *outer, radius, elev, shadow_col);
                    }
                }
                let bw = local.border_width.unwrap_or(1).clamp(1, 6);
                if let Some(fill) = fill {
                    use super::visual::Fill;
                    match fill {
                        Fill::Gradient(g) => scene.gradient(bounds, clip, radius, *g),
                        Fill::Ramp(g) => scene.multi_gradient(bounds, clip, radius, g.clone()),
                        Fill::Frosted => {
                            scene.backdrop(
                                bounds,
                                clip,
                                radius,
                                crate::BackdropBlur::new(12)
                                    .tint(colors.surface.opacity(176))
                                    .saturation(118),
                            );
                        }
                        Fill::Blur(b) => scene.backdrop(bounds, clip, radius, *b),
                        Fill::Liquid(g) => scene.liquid_glass(bounds, clip, radius, *g),
                        Fill::Fluted(g) => scene.fluted_glass(bounds, clip, radius, *g),
                        Fill::Custom(m) => {
                            scene.custom_material(bounds, clip, radius, (**m).clone());
                        }
                        Fill::External(s) => {
                            scene.external_surface(bounds, clip, radius, (**s).clone());
                        }
                    }
                    if let Some(border) = local.border {
                        scene.rounded_border(bounds, clip, radius, bw, border);
                    }
                    return Ok(());
                }
                let border = local.border.unwrap_or(colors.border_subtle);
                let surface = local.fill.unwrap_or(colors.surface);
                let inner = bounds.inset(i32::from(bw));
                scene.rounded_rect(bounds, clip, radius, border);
                scene.rounded_rect(inner, clip, radius.saturating_sub(bw), surface);
                if elev > 0 && !colors.is_light() {
                    let inset_x = i32::from(radius.saturating_sub(bw).max(2));
                    let rw = inner
                        .right()
                        .saturating_sub(inner.left())
                        .saturating_sub(inset_x * 2);
                    if rw > 4 {
                        scene.rect(
                            Rect::new(inner.left().saturating_add(inset_x), inner.top(), rw, 1),
                            clip,
                            colors.highlight(),
                        );
                    }
                }
            }
            Visual::Badge {
                variant,
                dot,
                pulse,
                fill: custom_fill,
                foreground: custom_fg,
                border: custom_border,
                border_width,
                radius: custom_radius,
                shadow: custom_shadow,
                shadow_color,
                shadow_offset,
                blur,
                glass,
                ..
            } => {
                let (default_fill, default_ink, default_border) =
                    crate::core::resolve_badge(*variant, theme);
                let bh = bounds.bottom().saturating_sub(bounds.top());
                let max_pill = (bh / 2).clamp(1, 255) as u8;
                let pill = custom_radius
                    .unwrap_or_else(|| (bh / 2).clamp(4, 24) as u8)
                    .min(max_pill);
                if let Some(sb) = custom_shadow.filter(|&s| s > 0) {
                    let (dx, dy) = shadow_offset
                        .map_or((0, (i32::from(sb) / 3).max(1)), |(x, y)| {
                            (i32::from(x), i32::from(y))
                        });
                    let drop = crate::core::rect_from_edges(
                        bounds.left().saturating_add(dx),
                        bounds.top().saturating_add(dy),
                        bounds.right().saturating_add(dx),
                        bounds.bottom().saturating_add(dy),
                    );
                    let scol = shadow_color.unwrap_or_else(|| {
                        crate::Color(0, 0, 0, if colors.is_light() { 22 } else { 52 })
                    });
                    scene.shadow(drop, clip, pill, sb, scol);
                }
                let bw = (*border_width).clamp(1, 6);
                if let Some(glass) = glass {
                    scene.liquid_glass(bounds, clip, pill, *glass);
                    if let Some(border) = custom_border {
                        scene.rounded_border(bounds, clip, pill, bw, *border);
                    }
                    style.color = custom_fg.unwrap_or(colors.foreground);
                } else if let Some(blur) = blur {
                    scene.backdrop(bounds, clip, pill, *blur);
                    if let Some(border) = custom_border {
                        scene.rounded_border(bounds, clip, pill, bw, *border);
                    }
                    style.color = custom_fg.unwrap_or(colors.foreground);
                } else {
                    let fill = custom_fill.unwrap_or(default_fill);
                    let border = custom_border.or(default_border);
                    if let Some(border) = border {
                        scene.rounded_rect(bounds, clip, pill, border);
                        scene.rounded_rect(
                            bounds.inset(i32::from(bw)),
                            clip,
                            pill.saturating_sub(bw),
                            fill,
                        );
                    } else {
                        scene.rounded_rect(bounds, clip, pill, fill);
                    }
                    style.color = custom_fg.unwrap_or(default_ink);
                }
                let lh = style.line_height();
                let top = bounds.top().saturating_add((bh - lh) / 2);
                let bw = bounds.right().saturating_sub(bounds.left());
                if let Some(dot_opt) = dot {
                    let dot_col = dot_opt.unwrap_or(style.color);
                    let (tw, _) = self.measure(&node.leaf.text, style, None);
                    let group_w = 12_i32.saturating_add(tw);
                    let gx = bounds
                        .left()
                        .saturating_add((bw - group_w).max(0) / 2)
                        .max(bounds.left().saturating_add(8));
                    let dy = bounds.top().saturating_add((bh - 6) / 2);
                    if *pulse && let Some(p) = ui.pulse_progress() {
                        let expand = (p * 4.0).round() as i32;
                        let halo_d = 6 + expand * 2;
                        let alpha = ((1.0 - p) * 150.0).round().clamp(0.0, 255.0) as u8;
                        if alpha > 2 {
                            scene.rounded_rect(
                                Rect::new(
                                    gx.saturating_sub(expand),
                                    dy.saturating_sub(expand),
                                    halo_d,
                                    halo_d,
                                ),
                                clip,
                                (halo_d / 2).clamp(3, 12) as u8,
                                dot_col.opacity(alpha),
                            );
                        }
                    }
                    scene.rounded_rect(Rect::new(gx, dy, 6, 6), clip, 3, dot_col);
                    let text_left = gx.saturating_add(12);
                    let text_w = bounds
                        .right()
                        .saturating_sub(text_left)
                        .saturating_sub(6)
                        .max(1);
                    self.append_text(
                        scene,
                        &node.leaf.text,
                        style,
                        Rect::new(text_left, top, text_w, lh.max(1)),
                        clip,
                    )?;
                } else {
                    let inner = Rect::new(
                        bounds.left().saturating_add(4),
                        top,
                        bw.saturating_sub(8).max(1),
                        lh.max(1),
                    );
                    self.append_centered(scene, &node.leaf.text, style, inner, clip)?;
                }
            }
            Visual::Separator => scene.rect(bounds, clip, colors.border_subtle),
        }
        Ok(())
    }

    /// Paint a crisp anti-aliased vector icon centered inside `mark`, scaled to the active DPI.
    /// Paint an anti-aliased SDF [`SpinnerVariant`] centered inside `mark`, registering
    /// animated mask layers in `scene_motion` for zero-layout in-place CPU/GPU updates.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_spinner(
        &mut self,
        scene: &mut Scene,
        ui: &Ui,
        node: &Node,
        index: usize,
        mark: Rect,
        clip: Rect,
        spec: SpinnerSpec,
        fallback_ink: Color,
    ) {
        if mark.intersect(clip).is_none() {
            return;
        }
        let mw = mark.right().saturating_sub(mark.left()).max(1);
        let mh = mark.bottom().saturating_sub(mark.top()).max(1);
        let logical = mw.min(mh).max(1);
        let scale = self.scale();
        let px = ((logical as f32 * scale).round() as u16).clamp(8, 128);
        let side = i32::from(px);
        let ox = mark.left().saturating_add((mw - logical) / 2);
        let oy = mark.top().saturating_add((mh - logical) / 2);
        let native = (scale - 1.0).abs() > f32::EPSILON;
        let dest = if native {
            let left = (ox as f32 * scale).round() as i32;
            let top = (oy as f32 * scale).round() as i32;
            Rect::new(left, top, side, side)
        } else {
            Rect::new(ox, oy, side, side)
        };
        let ink = spec.color.unwrap_or(fallback_ink);
        let time_ms = ui.spinner_time_ms(node);

        let mut cached_static = |variant: SpinnerVariant, layer: u8| -> Arc<[u8]> {
            let vtag = match variant {
                SpinnerVariant::Ring => 1_u64,
                SpinnerVariant::Dots => 2,
                SpinnerVariant::Bars => 3,
                SpinnerVariant::Orbit => 4,
                SpinnerVariant::DualRing => 5,
            };
            let tag = 0x5350_494E_0000_0000_u64 | (vtag << 8) | u64::from(layer);
            let scale_q = (scale.clamp(0.5, 4.0) * 100.0).round() as u16;
            let key = (tag, px, u16::from(spec.stroke_q), scale_q, 0);
            if let Some(hit) = self.vector_icons.get(&key) {
                return Arc::clone(hit);
            }
            let mask: Arc<[u8]> =
                rasterize_spinner_layer(variant, spec.stroke_q, scale, px, None, layer);
            self.insert_cached_mask(key, Arc::clone(&mask));
            mask
        };

        let emit = |scene: &mut Scene, layer: Option<u8>, color: Color, coverage: Arc<[u8]>| {
            if let Some(l) = layer {
                scene_push_motion(scene, index, scene_paint(scene).len(), Some(l));
            }
            if native {
                scene.scaled_mask(dest, clip, scale, color, coverage);
            } else {
                scene.mask(dest, clip, color, coverage);
            }
        };

        match spec.variant {
            SpinnerVariant::Ring => {
                let track = spec.track_color.unwrap_or_else(|| ink.opacity(52));
                emit(scene, None, track, cached_static(SpinnerVariant::Ring, 0));
                let arc = rasterize_spinner_layer(
                    SpinnerVariant::Ring,
                    spec.stroke_q,
                    scale,
                    px,
                    time_ms,
                    1,
                );
                emit(scene, Some(1), ink, arc);
            }
            SpinnerVariant::Dots | SpinnerVariant::Bars => {
                let mask =
                    rasterize_spinner_layer(spec.variant, spec.stroke_q, scale, px, time_ms, 1);
                emit(scene, Some(1), ink, mask);
            }
            SpinnerVariant::Orbit => {
                let core = spec.track_color.unwrap_or_else(|| ink.opacity(64));
                let outer_sat = ink;
                let inner_sat = spec.secondary_color.unwrap_or_else(|| ink.opacity(153));
                emit(scene, None, core, cached_static(SpinnerVariant::Orbit, 0));
                let m1 = rasterize_spinner_layer(
                    SpinnerVariant::Orbit,
                    spec.stroke_q,
                    scale,
                    px,
                    time_ms,
                    1,
                );
                emit(scene, Some(1), outer_sat, m1);
                let m2 = rasterize_spinner_layer(
                    SpinnerVariant::Orbit,
                    spec.stroke_q,
                    scale,
                    px,
                    time_ms,
                    2,
                );
                emit(scene, Some(2), inner_sat, m2);
            }
            SpinnerVariant::DualRing => {
                let outer_col = spec.color.unwrap_or_else(|| {
                    if spec.active
                        && !node.leaf.disabled
                        && matches!(
                            node.leaf.appearance,
                            super::components::Appearance::Visual(_)
                        )
                    {
                        node.leaf.theme.colors.foreground
                    } else {
                        fallback_ink
                    }
                });
                let track = spec.track_color.unwrap_or_else(|| outer_col.opacity(34));
                let inner_col = spec.secondary_color.unwrap_or_else(|| {
                    if !spec.active || node.leaf.disabled {
                        outer_col.opacity(140)
                    } else {
                        node.leaf.theme.colors.accent
                    }
                });
                emit(
                    scene,
                    None,
                    track,
                    cached_static(SpinnerVariant::DualRing, 0),
                );
                let m1 = rasterize_spinner_layer(
                    SpinnerVariant::DualRing,
                    spec.stroke_q,
                    scale,
                    px,
                    time_ms,
                    1,
                );
                emit(scene, Some(1), outer_col, m1);
                let m2 = rasterize_spinner_layer(
                    SpinnerVariant::DualRing,
                    spec.stroke_q,
                    scale,
                    px,
                    time_ms,
                    2,
                );
                emit(scene, Some(2), inner_col, m2);
            }
        }
    }

    pub fn paint_icon(
        &mut self,
        scene: &mut Scene,
        mark: Rect,
        clip: Rect,
        kind: IconKind,
        ink: crate::Color,
    ) {
        if mark.intersect(clip).is_none() {
            return;
        }
        let mw = mark.right().saturating_sub(mark.left()).max(1);
        let mh = mark.bottom().saturating_sub(mark.top()).max(1);
        let logical = mw.min(mh).max(1);
        let scale = self.scale();
        let px = ((logical as f32 * scale).round() as u16).clamp(1, 128);
        let key = (kind, px);
        let coverage = if let Some(cached) = self.icons.get(&key) {
            Arc::clone(cached)
        } else {
            let mask: Arc<[u8]> = rasterize_icon(kind, usize::from(px)).into();
            if self.icons.len() >= ICON_CACHE_CAP {
                self.icons.clear();
            }
            self.icons.insert(key, Arc::clone(&mask));
            mask
        };
        let ox = mark.left().saturating_add((mw - logical) / 2);
        let oy = mark.top().saturating_add((mh - logical) / 2);
        let side = i32::from(px);
        if (scale - 1.0).abs() > f32::EPSILON {
            let left = (ox as f32 * scale).round() as i32;
            let top = (oy as f32 * scale).round() as i32;
            scene.scaled_mask(Rect::new(left, top, side, side), clip, scale, ink, coverage);
        } else {
            scene.mask(Rect::new(ox, oy, side, side), clip, ink, coverage);
        }
    }

    /// Paint any [`IconSource`] (built-in, application [`VectorIcon`], or caller bitmap)
    /// centered inside `mark`.
    pub fn paint_icon_source(
        &mut self,
        scene: &mut Scene,
        mark: Rect,
        clip: Rect,
        source: &IconSource,
        fallback_ink: crate::Color,
    ) -> io::Result<()> {
        match source {
            IconSource::Builtin(kind) => {
                self.paint_icon(scene, mark, clip, *kind, fallback_ink);
                Ok(())
            }
            IconSource::BuiltinStyled(kind, style) => {
                self.paint_styled_builtin_icon(scene, mark, clip, *kind, *style, fallback_ink);
                Ok(())
            }
            IconSource::Vector(icon, style) => {
                self.paint_vector_icon(scene, mark, clip, icon, *style, fallback_ink);
                Ok(())
            }
            IconSource::Image(img) => {
                if mark.intersect(clip).is_none() {
                    return Ok(());
                }
                let mw = mark.right().saturating_sub(mark.left()).max(1);
                let mh = mark.bottom().saturating_sub(mark.top()).max(1);
                let (iw, ih) = img.dimensions();
                let ox = mark.left().saturating_add((mw - iw as i32) / 2);
                let oy = mark.top().saturating_add((mh - ih as i32) / 2);
                scene.image(ox, oy, clip, img)
            }
        }
    }

    /// Paint an application-owned [`VectorIcon`] with crisp analytic anti-aliasing,
    /// DPI scaling, optional stroke/fill/rotation/scale overrides, and bounded mask caching.
    pub fn paint_vector_icon(
        &mut self,
        scene: &mut Scene,
        mark: Rect,
        clip: Rect,
        icon: &VectorIcon,
        style: IconStyle,
        fallback_ink: crate::Color,
    ) {
        if mark.intersect(clip).is_none() || icon.ops().is_empty() {
            return;
        }
        let mw = mark.right().saturating_sub(mark.left()).max(1);
        let mh = mark.bottom().saturating_sub(mark.top()).max(1);
        let logical = if style.size > 0 {
            i32::from(style.size)
        } else {
            mw.min(mh).max(1)
        };
        let scale = self.scale();
        let px = ((logical as f32 * scale).round() as u16).clamp(1, 128);
        let stroke_q = style
            .stroke_width
            .map_or(u16::MAX, |w| (w.clamp(0.25, 12.0) * 100.0).round() as u16);
        let rot_q = (style.rotation_deg.rem_euclid(360.0) * 10.0).round() as u16;
        let scale_q = (style.scale.clamp(0.25, 2.0) * 100.0).round() as u16;
        let key = (icon.content_hash(), px, stroke_q, rot_q, scale_q);
        let coverage = if let Some(cached) = self.vector_icons.get(&key) {
            Arc::clone(cached)
        } else {
            let mask: Arc<[u8]> = rasterize_vector_icon(icon, style, usize::from(px)).into();
            let bytes = mask.len();
            if bytes <= crate::text::VECTOR_ICON_MAX_BYTES {
                if self.vector_icons.len() >= crate::text::VECTOR_ICON_CACHE_CAP
                    || self.vector_icon_bytes + bytes > crate::text::VECTOR_ICON_MAX_BYTES
                {
                    self.vector_icons.clear();
                    self.vector_icon_bytes = 0;
                }
                self.vector_icons.insert(key, Arc::clone(&mask));
                self.vector_icon_bytes += bytes;
            }
            mask
        };
        let ink = style.color.unwrap_or(fallback_ink);
        let ox = mark.left().saturating_add((mw - logical) / 2);
        let oy = mark.top().saturating_add((mh - logical) / 2);
        let side = i32::from(px);
        if (scale - 1.0).abs() > f32::EPSILON {
            let left = (ox as f32 * scale).round() as i32;
            let top = (oy as f32 * scale).round() as i32;
            scene.scaled_mask(Rect::new(left, top, side, side), clip, scale, ink, coverage);
        } else {
            scene.mask(Rect::new(ox, oy, side, side), clip, ink, coverage);
        }
    }

    fn paint_styled_builtin_icon(
        &mut self,
        scene: &mut Scene,
        mark: Rect,
        clip: Rect,
        kind: IconKind,
        style: IconStyle,
        fallback_ink: crate::Color,
    ) {
        if mark.intersect(clip).is_none() {
            return;
        }
        let ink = style.color.unwrap_or(fallback_ink);
        let mw = mark.right().saturating_sub(mark.left()).max(1);
        let mh = mark.bottom().saturating_sub(mark.top()).max(1);
        let logical = if style.size > 0 {
            i32::from(style.size)
        } else {
            mw.min(mh).max(1)
        };
        let has_transform = style.stroke_width.is_some()
            || style.rotation_deg.abs() > 1e-3
            || (style.scale - 1.0).abs() > 1e-3;
        if !has_transform {
            let ox = mark.left().saturating_add((mw - logical) / 2);
            let oy = mark.top().saturating_add((mh - logical) / 2);
            self.paint_icon(scene, Rect::new(ox, oy, logical, logical), clip, kind, ink);
            return;
        }
        let scale = self.scale();
        let px = ((logical as f32 * scale).round() as u16).clamp(1, 128);
        let stroke_q = style
            .stroke_width
            .map_or(u16::MAX, |w| (w.clamp(0.25, 12.0) * 100.0).round() as u16);
        let rot_q = (style.rotation_deg.rem_euclid(360.0) * 10.0).round() as u16;
        let scale_q = (style.scale.clamp(0.25, 2.0) * 100.0).round() as u16;
        let key = (
            0x4249_434F_0000_0000_u64 | (kind as u64),
            px,
            stroke_q,
            rot_q,
            scale_q,
        );
        let coverage = if let Some(cached) = self.vector_icons.get(&key) {
            Arc::clone(cached)
        } else {
            let mask: Arc<[u8]> = rasterize_icon_styled(kind, style, usize::from(px)).into();
            self.insert_cached_mask(key, Arc::clone(&mask));
            mask
        };
        let ox = mark.left().saturating_add((mw - logical) / 2);
        let oy = mark.top().saturating_add((mh - logical) / 2);
        let side = i32::from(px);
        if (scale - 1.0).abs() > f32::EPSILON {
            let left = (ox as f32 * scale).round() as i32;
            let top = (oy as f32 * scale).round() as i32;
            scene.scaled_mask(Rect::new(left, top, side, side), clip, scale, ink, coverage);
        } else {
            scene.mask(Rect::new(ox, oy, side, side), clip, ink, coverage);
        }
    }

    fn cached_ring_mask(&mut self, px: u16, stroke_q: u16, deg10: u16) -> Arc<[u8]> {
        self.cached_arc_mask(px, stroke_q, 2700, deg10, false)
    }

    pub(super) fn cached_arc_mask(
        &mut self,
        px: u16,
        stroke_q: u16,
        start_deg10: u16,
        sweep_deg10: u16,
        padded_1px: bool,
    ) -> Arc<[u8]> {
        let start_norm = start_deg10 % 3600;
        let sweep_norm = sweep_deg10.min(3600);
        let tag = 0x5249_4E47_0000_0000_u64
            | (u64::from(start_norm) << 1)
            | u64::from(u8::from(padded_1px));
        let key = (tag, px, stroke_q, sweep_norm, 0);
        if let Some(cached) = self.vector_icons.get(&key) {
            return Arc::clone(cached);
        }
        let side = usize::from(px);
        let stroke = (f32::from(stroke_q) / 10.0).clamp(1.5, side as f32 * 0.45);
        let half_w = stroke * 0.5;
        let c = (side as f32 * 0.5, side as f32 * 0.5);
        let pad = if padded_1px { 1.0 } else { 1.0 };
        let radius = (side as f32 * 0.5 - half_w - pad).max(2.0);
        let full = sweep_norm >= 3599;
        let a0 = (f32::from(start_norm) * 0.1).to_radians();
        let sweep = (f32::from(sweep_norm) / 3600.0).clamp(0.0, 1.0) * TAU;
        let a1 = a0 + sweep;
        let mut out = vec![0_u8; side * side];
        for row in 0..side {
            let y = row as f32 + 0.5;
            for col in 0..side {
                let x = col as f32 + 0.5;
                let d = if full {
                    sd_ring((x, y), c, radius, half_w)
                } else {
                    sd_arc((x, y), c, radius, a0, a1) - half_w
                };
                let cov = (0.5 - d).clamp(0.0, 1.0);
                out[row * side + col] = (cov * 255.0 + 0.5) as u8;
            }
        }
        let mask: Arc<[u8]> = out.into();
        self.insert_cached_mask(key, Arc::clone(&mask));
        mask
    }

    pub(super) fn cached_ticks_mask(
        &mut self,
        px: u16,
        r_inner_q: u16,
        r_outer_q: u16,
        start_deg10: u16,
        sweep_deg10: u16,
        count: u8,
    ) -> Arc<[u8]> {
        let start_norm = start_deg10 % 3600;
        let sweep_norm = sweep_deg10.min(3600);
        let count = count.clamp(2, 36);
        let tag = 0x5449_434B_0000_0000_u64 | (u64::from(start_norm) << 8) | u64::from(count);
        let key = (tag, px, r_inner_q, r_outer_q, sweep_norm);
        if let Some(cached) = self.vector_icons.get(&key) {
            return Arc::clone(cached);
        }
        let side = usize::from(px);
        let c = (side as f32 * 0.5, side as f32 * 0.5);
        let r_in = f32::from(r_inner_q) * 0.1;
        let r_out = f32::from(r_outer_q) * 0.1;
        let half_w = 0.75_f32;
        let closed = sweep_norm >= 3599;
        let denom = if closed {
            f32::from(count)
        } else {
            f32::from(count.saturating_sub(1).max(1))
        };
        let a0 = (f32::from(start_norm) * 0.1).to_radians();
        let sweep = (f32::from(sweep_norm) / 3600.0).clamp(0.0, 1.0) * TAU;
        let mut segs = Vec::with_capacity(usize::from(count));
        for i in 0..count {
            let theta = a0 + (f32::from(i) / denom) * sweep;
            let (ca, sa) = (theta.cos(), theta.sin());
            segs.push((
                (c.0 + r_in * ca, c.1 + r_in * sa),
                (c.0 + r_out * ca, c.1 + r_out * sa),
            ));
        }
        let mut out = vec![0_u8; side * side];
        for row in 0..side {
            let y = row as f32 + 0.5;
            for col in 0..side {
                let x = col as f32 + 0.5;
                let dist_c = (x - c.0).hypot(y - c.1);
                if dist_c < r_in - 2.0 || dist_c > r_out + 2.0 {
                    continue;
                }
                let mut d = f32::INFINITY;
                for &(a, b) in &segs {
                    d = d.min(sd_seg((x, y), a, b) - half_w);
                }
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    out[row * side + col] = (cov * 255.0 + 0.5) as u8;
                }
            }
        }
        let mask: Arc<[u8]> = out.into();
        self.insert_cached_mask(key, Arc::clone(&mask));
        mask
    }

    fn insert_cached_mask(&mut self, key: (u64, u16, u16, u16, u16), mask: Arc<[u8]>) {
        let bytes = mask.len();
        if bytes <= crate::text::VECTOR_ICON_MAX_BYTES {
            if self.vector_icons.len() >= crate::text::VECTOR_ICON_CACHE_CAP
                || self.vector_icon_bytes + bytes > crate::text::VECTOR_ICON_MAX_BYTES
            {
                self.vector_icons.clear();
                self.vector_icon_bytes = 0;
            }
            self.vector_icons.insert(key, mask);
            self.vector_icon_bytes += bytes;
        }
    }
}

struct Subpath {
    pts: Vec<(f32, f32)>,
    closed: bool,
}

enum AnalyticPrim {
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
    },
    RRect {
        cx: f32,
        cy: f32,
        hx: f32,
        hy: f32,
        r: f32,
    },
}
