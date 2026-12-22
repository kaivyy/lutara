use super::{
    Avatar, Easing, IconKind, IconSource, Ui, layout::Node, motion::SpinnerSpec, visual::Visual,
};
use crate::core::{RectExt, SceneExt, TextStyleExt, scene_paint, scene_push_motion};
use crate::{
    Color, FillRule, IconStyle, LineCap, Rect, Scene, SpinnerVariant, TextEngine, VectorIcon,
    VectorOp, VectorPaint,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::io;
use std::sync::Arc;

const ICON_CACHE_CAP: usize = 64;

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

fn rasterize_vector_icon(icon: &VectorIcon, style: IconStyle, side: usize) -> Vec<u8> {
    let [vx, vy, vw, vh] = icon.view_box_rect();
    let v_max = vw.max(vh).max(1e-3);
    let cx = vx + vw * 0.5;
    let cy = vy + vh * 0.5;
    let (subpaths, prims) = flatten_vector_ops(icon.ops());

    let paint = match (icon.paint_mode(), style.stroke_width) {
        (VectorPaint::Stroke { cap, .. }, Some(w)) => VectorPaint::Stroke { width: w, cap },
        (VectorPaint::FillAndStroke { rule, cap, .. }, Some(w)) => VectorPaint::FillAndStroke {
            rule,
            width: w,
            cap,
        },
        (p, _) => p,
    };

    let (sin_r, cos_r) = (-style.rotation_deg.to_radians()).sin_cos();
    let inv_scale = 1.0 / style.scale.clamp(0.25, 2.0);
    let to_px = side as f32 / (v_max * inv_scale);
    let step = v_max / side as f32;

    let mut out = vec![0_u8; side * side];
    for row in 0..side {
        let dy_raw = ((row as f32 + 0.5) * step - v_max * 0.5) * inv_scale;
        for col in 0..side {
            let dx_raw = ((col as f32 + 0.5) * step - v_max * 0.5) * inv_scale;
            let p = (
                cx + dx_raw * cos_r - dy_raw * sin_r,
                cy + dx_raw * sin_r + dy_raw * cos_r,
            );
            let d = eval_vector_sdf(p, &subpaths, &prims, paint);
            let cov = (0.5 - d * to_px).clamp(0.0, 1.0);
            out[row * side + col] = (cov * 255.0 + 0.5) as u8;
        }
    }
    out
}

fn eval_vector_sdf(
    p: (f32, f32),
    subpaths: &[Subpath],
    prims: &[AnalyticPrim],
    paint: VectorPaint,
) -> f32 {
    let stroke_sdf = |half_w: f32, cap: LineCap| -> f32 {
        let mut d = f32::INFINITY;
        for sp in subpaths {
            if sp.pts.len() == 1 {
                d = d.min((p.0 - sp.pts[0].0).hypot(p.1 - sp.pts[0].1) - half_w);
                continue;
            }
            let seg_count = if sp.closed {
                sp.pts.len()
            } else {
                sp.pts.len().saturating_sub(1)
            };
            for i in 0..seg_count {
                let a = sp.pts[i];
                let b = sp.pts[(i + 1) % sp.pts.len()];
                let is_open_start = !sp.closed && i == 0;
                let is_open_end = !sp.closed && i + 1 == seg_count;
                let seg_d = match cap {
                    LineCap::Round => sd_seg(p, a, b) - half_w,
                    LineCap::Butt if is_open_start || is_open_end => {
                        sd_capsule_butt(p, a, b, half_w, is_open_start, is_open_end)
                    }
                    LineCap::Square if is_open_start || is_open_end => {
                        sd_capsule_square(p, a, b, half_w, is_open_start, is_open_end)
                    }
                    _ => sd_seg(p, a, b) - half_w,
                };
                d = d.min(seg_d);
            }
        }
        for prim in prims {
            let pd = match *prim {
                AnalyticPrim::Circle { cx, cy, r } => sd_ring(p, (cx, cy), r, half_w),
                AnalyticPrim::RRect { cx, cy, hx, hy, r } => {
                    sd_rbox(p, (cx, cy), (hx, hy), r).abs() - half_w
                }
            };
            d = d.min(pd);
        }
        d
    };

    let fill_sdf = |rule: FillRule| -> f32 {
        let mut min_dist = f32::INFINITY;
        let mut winding: i32 = 0;
        let mut even_odd = false;
        for sp in subpaths {
            if sp.pts.len() < 3 {
                continue;
            }
            for i in 0..sp.pts.len() {
                let a = sp.pts[i];
                let b = sp.pts[(i + 1) % sp.pts.len()];
                min_dist = min_dist.min(sd_seg(p, a, b));
                let cond_a = a.1 <= p.1;
                let cond_b = b.1 <= p.1;
                if cond_a != cond_b {
                    let cross = (b.0 - a.0) * (p.1 - a.1) - (p.0 - a.0) * (b.1 - a.1);
                    if cond_a && cross > 0.0 {
                        winding += 1;
                    } else if !cond_a && cross < 0.0 {
                        winding -= 1;
                    }
                    let ix = a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    if p.0 < ix {
                        even_odd = !even_odd;
                    }
                }
            }
        }
        let inside_path = match rule {
            FillRule::NonZero => winding != 0,
            FillRule::EvenOdd => even_odd,
        };
        let mut d = if min_dist.is_finite() {
            if inside_path { -min_dist } else { min_dist }
        } else {
            f32::INFINITY
        };
        for prim in prims {
            let pd = match *prim {
                AnalyticPrim::Circle { cx, cy, r } => sd_circle(p, (cx, cy), r),
                AnalyticPrim::RRect { cx, cy, hx, hy, r } => sd_rbox(p, (cx, cy), (hx, hy), r),
            };
            d = match rule {
                FillRule::NonZero => d.min(pd),
                FillRule::EvenOdd => {
                    if d < 0.0 && pd < 0.0 {
                        (-d).min(-pd)
                    } else {
                        d.min(pd)
                    }
                }
            };
        }
        d
    };

    match paint {
        VectorPaint::Stroke { width, cap } => stroke_sdf(width * 0.5, cap),
        VectorPaint::Fill(rule) => fill_sdf(rule),
        VectorPaint::FillAndStroke { rule, width, cap } => {
            fill_sdf(rule).min(stroke_sdf(width * 0.5, cap))
        }
    }
}

fn sd_capsule_butt(
    p: (f32, f32),
    a: (f32, f32),
    b: (f32, f32),
    half_w: f32,
    clip_a: bool,
    clip_b: bool,
) -> f32 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = dx.hypot(dy);
    if len <= 1e-5 {
        return (p.0 - a.0).hypot(p.1 - a.1) - half_w;
    }
    let ux = dx / len;
    let uy = dy / len;
    let rx = p.0 - a.0;
    let ry = p.1 - a.1;
    let along = rx * ux + ry * uy;
    let perp = (rx * -uy + ry * ux).abs();
    let d_round = sd_seg(p, a, b) - half_w;
    let mut d = d_round;
    if clip_a && along < 0.0 {
        d = (-along).hypot((perp - half_w).max(0.0));
    }
    if clip_b && along > len {
        d = (along - len).hypot((perp - half_w).max(0.0));
    }
    d
}

fn sd_capsule_square(
    p: (f32, f32),
    a: (f32, f32),
    b: (f32, f32),
    half_w: f32,
    ext_a: bool,
    ext_b: bool,
) -> f32 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = dx.hypot(dy);
    if len <= 1e-5 {
        return (p.0 - a.0).abs().max((p.1 - a.1).abs()) - half_w;
    }
    let ux = dx / len;
    let uy = dy / len;
    let na = if ext_a {
        (a.0 - ux * half_w, a.1 - uy * half_w)
    } else {
        a
    };
    let nb = if ext_b {
        (b.0 + ux * half_w, b.1 + uy * half_w)
    } else {
        b
    };
    sd_capsule_butt(p, na, nb, half_w, ext_a, ext_b)
}

fn flatten_vector_ops(ops: &[VectorOp]) -> (Vec<Subpath>, Vec<AnalyticPrim>) {
    let mut subpaths: Vec<Subpath> = Vec::new();
    let mut prims: Vec<AnalyticPrim> = Vec::new();
    let mut cur = (0.0_f32, 0.0_f32);

    let finish_subpath = |subpaths: &mut Vec<Subpath>, pts: &mut Vec<(f32, f32)>, closed: bool| {
        if !pts.is_empty() {
            subpaths.push(Subpath {
                pts: std::mem::take(pts),
                closed,
            });
        }
    };
    let mut pts: Vec<(f32, f32)> = Vec::new();

    for &op in ops {
        match op {
            VectorOp::MoveTo([x, y]) => {
                finish_subpath(&mut subpaths, &mut pts, false);
                cur = (x, y);
                pts.push(cur);
            }
            VectorOp::LineTo([x, y]) => {
                if pts.is_empty() {
                    pts.push(cur);
                }
                cur = (x, y);
                pts.push(cur);
            }
            VectorOp::QuadTo { ctrl, to } => {
                if pts.is_empty() {
                    pts.push(cur);
                }
                let p0 = cur;
                let p1 = (ctrl[0], ctrl[1]);
                let p2 = (to[0], to[1]);
                const N: usize = 10;
                for i in 1..=N {
                    let t = i as f32 / N as f32;
                    let mt = 1.0 - t;
                    let x = mt * mt * p0.0 + 2.0 * mt * t * p1.0 + t * t * p2.0;
                    let y = mt * mt * p0.1 + 2.0 * mt * t * p1.1 + t * t * p2.1;
                    pts.push((x, y));
                }
                cur = p2;
            }
            VectorOp::CubicTo { c1, c2, to } => {
                if pts.is_empty() {
                    pts.push(cur);
                }
                let p0 = cur;
                let p1 = (c1[0], c1[1]);
                let p2 = (c2[0], c2[1]);
                let p3 = (to[0], to[1]);
                const N: usize = 14;
                for i in 1..=N {
                    let t = i as f32 / N as f32;
                    let mt = 1.0 - t;
                    let mt2 = mt * mt;
                    let t2 = t * t;
                    let x = mt2 * mt * p0.0
                        + 3.0 * mt2 * t * p1.0
                        + 3.0 * mt * t2 * p2.0
                        + t2 * t * p3.0;
                    let y = mt2 * mt * p0.1
                        + 3.0 * mt2 * t * p1.1
                        + 3.0 * mt * t2 * p2.1
                        + t2 * t * p3.1;
                    pts.push((x, y));
                }
                cur = p3;
            }
            VectorOp::ArcTo {
                rx,
                ry,
                x_rot_deg,
                large_arc,
                sweep,
                to,
            } => {
                if pts.is_empty() {
                    pts.push(cur);
                }
                flatten_svg_arc(
                    cur,
                    (to[0], to[1]),
                    rx,
                    ry,
                    x_rot_deg,
                    large_arc,
                    sweep,
                    &mut pts,
                );
                cur = (to[0], to[1]);
            }
            VectorOp::Circle { cx, cy, r } => {
                prims.push(AnalyticPrim::Circle { cx, cy, r });
            }
            VectorOp::RoundedRect { x, y, w, h, r } => {
                let hx = w * 0.5;
                let hy = h * 0.5;
                prims.push(AnalyticPrim::RRect {
                    cx: x + hx,
                    cy: y + hy,
                    hx,
                    hy,
                    r: r.min(hx).min(hy),
                });
            }
            VectorOp::Close => {
                if let Some(&first) = pts.first() {
                    cur = first;
                }
                finish_subpath(&mut subpaths, &mut pts, true);
            }
        }
    }
    finish_subpath(&mut subpaths, &mut pts, false);
    (subpaths, prims)
}

#[allow(clippy::too_many_arguments)]
fn flatten_svg_arc(
    from: (f32, f32),
    to: (f32, f32),
    mut rx: f32,
    mut ry: f32,
    x_rot_deg: f32,
    large_arc: bool,
    sweep: bool,
    out: &mut Vec<(f32, f32)>,
) {
    if (from.0 - to.0).abs() < 1e-5 && (from.1 - to.1).abs() < 1e-5 {
        return;
    }
    rx = rx.abs();
    ry = ry.abs();
    if rx < 1e-5 || ry < 1e-5 {
        out.push(to);
        return;
    }
    let phi = x_rot_deg.to_radians();
    let (sin_p, cos_p) = phi.sin_cos();
    let dx = (from.0 - to.0) * 0.5;
    let dy = (from.1 - to.1) * 0.5;
    let x1p = cos_p * dx + sin_p * dy;
    let y1p = -sin_p * dx + cos_p * dy;

    let lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lam > 1.0 {
        let s = lam.sqrt();
        rx *= s;
        ry *= s;
    }

    let rx2 = rx * rx;
    let ry2 = ry * ry;
    let x1p2 = x1p * x1p;
    let y1p2 = y1p * y1p;
    let num = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
    let den = (rx2 * y1p2 + ry2 * x1p2).max(1e-8);
    let sign = if large_arc == sweep { -1.0 } else { 1.0 };
    let coef = sign * (num / den).sqrt();
    let cxp = coef * (rx * y1p / ry);
    let cyp = coef * (-ry * x1p / rx);

    let cx = cos_p * cxp - sin_p * cyp + (from.0 + to.0) * 0.5;
    let cy = sin_p * cxp + cos_p * cyp + (from.1 + to.1) * 0.5;

    let angle = |ux: f32, uy: f32, vx: f32, vy: f32| -> f32 {
        let dot = ux * vx + uy * vy;
        let det = ux * vy - uy * vx;
        det.atan2(dot)
    };
    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;
    let theta1 = angle(1.0, 0.0, ux, uy);
    let mut dtheta = angle(ux, uy, vx, vy);
    if !sweep && dtheta > 0.0 {
        dtheta -= TAU;
    } else if sweep && dtheta < 0.0 {
        dtheta += TAU;
    }

    let segs = ((dtheta.abs() / (PI / 8.0)).ceil() as usize).clamp(4, 24);
    for i in 1..=segs {
        let t = theta1 + dtheta * (i as f32 / segs as f32);
        let (st, ct) = t.sin_cos();
        let ex = rx * ct;
        let ey = ry * st;
        out.push((cx + cos_p * ex - sin_p * ey, cy + sin_p * ex + cos_p * ey));
    }
}

fn rasterize_icon(kind: IconKind, side: usize) -> Vec<u8> {
    let mut out = vec![0_u8; side * side];
    let step = 24.0 / side as f32;
    let to_px = side as f32 / 24.0;
    for row in 0..side {
        let v = (row as f32 + 0.5) * step;
        for col in 0..side {
            let u = (col as f32 + 0.5) * step;
            let d_vb = icon_sdf(kind, (u, v));
            let cov = (0.5 - d_vb * to_px).clamp(0.0, 1.0);
            out[row * side + col] = (cov * 255.0 + 0.5) as u8;
        }
    }
    out
}

fn rasterize_icon_styled(kind: IconKind, style: IconStyle, side: usize) -> Vec<u8> {
    let mut out = vec![0_u8; side * side];
    let step = 24.0 / side as f32;
    let inv_scale = 1.0 / style.scale.clamp(0.25, 2.0);
    let to_px = side as f32 / (24.0 * inv_scale);
    let (sin_r, cos_r) = (-style.rotation_deg.to_radians()).sin_cos();
    let stroke_delta = style
        .stroke_width
        .map_or(0.0, |w| (w.clamp(0.5, 6.0) - 2.3) * 0.5);
    for row in 0..side {
        let dy = ((row as f32 + 0.5) * step - 12.0) * inv_scale;
        for col in 0..side {
            let dx = ((col as f32 + 0.5) * step - 12.0) * inv_scale;
            let u = 12.0 + dx * cos_r - dy * sin_r;
            let v = 12.0 + dx * sin_r + dy * cos_r;
            let d_vb = icon_sdf(kind, (u, v)) - stroke_delta;
            let cov = (0.5 - d_vb * to_px).clamp(0.0, 1.0);
            out[row * side + col] = (cov * 255.0 + 0.5) as u8;
        }
    }
    out
}

fn sd_star5(p: (f32, f32), c: (f32, f32), outer_r: f32, inner_r: f32) -> f32 {
    let mut verts = [(0.0_f32, 0.0_f32); 10];
    for (i, v) in verts.iter_mut().enumerate() {
        let ang = -FRAC_PI_2 + (i as f32) * (TAU / 10.0);
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        *v = (c.0 + r * ang.cos(), c.1 + r * ang.sin());
    }
    let mut min_d = f32::INFINITY;
    let mut inside = false;
    for i in 0..10 {
        let a = verts[i];
        let b = verts[(i + 1) % 10];
        min_d = min_d.min(sd_seg(p, a, b));
        let cond_a = a.1 <= p.1;
        let cond_b = b.1 <= p.1;
        if cond_a != cond_b {
            let ix = a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1);
            if p.0 < ix {
                inside = !inside;
            }
        }
    }
    if inside { -min_d } else { min_d }
}

#[inline]
fn sd_seg(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 1e-6 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - (a.0 + dx * t)).hypot(p.1 - (a.1 + dy * t))
}

#[inline]
fn sd_circle(p: (f32, f32), c: (f32, f32), r: f32) -> f32 {
    (p.0 - c.0).hypot(p.1 - c.1) - r
}

#[inline]
fn sd_ring(p: (f32, f32), c: (f32, f32), r: f32, half_w: f32) -> f32 {
    ((p.0 - c.0).hypot(p.1 - c.1) - r).abs() - half_w
}

#[inline]
fn sd_arc(p: (f32, f32), c: (f32, f32), r: f32, a0: f32, a1: f32) -> f32 {
    let (dx, dy) = (p.0 - c.0, p.1 - c.1);
    let rel = (dy.atan2(dx) - a0).rem_euclid(TAU);
    if rel <= a1 - a0 {
        (dx.hypot(dy) - r).abs()
    } else {
        let p0 = (c.0 + r * a0.cos(), c.1 + r * a0.sin());
        let p1 = (c.0 + r * a1.cos(), c.1 + r * a1.sin());
        (p.0 - p0.0)
            .hypot(p.1 - p0.1)
            .min((p.0 - p1.0).hypot(p.1 - p1.1))
    }
}

#[inline]
fn sd_rbox(p: (f32, f32), c: (f32, f32), half: (f32, f32), rad: f32) -> f32 {
    let qx = (p.0 - c.0).abs() - (half.0 - rad);
    let qy = (p.1 - c.1).abs() - (half.1 - rad);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rad
}

#[inline]
fn sd_tri(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    let e0 = (b.0 - a.0, b.1 - a.1);
    let e1 = (c.0 - b.0, c.1 - b.1);
    let e2 = (a.0 - c.0, a.1 - c.1);
    let v0 = (p.0 - a.0, p.1 - a.1);
    let v1 = (p.0 - b.0, p.1 - b.1);
    let v2 = (p.0 - c.0, p.1 - c.1);
    let d = sd_seg(p, a, b).min(sd_seg(p, b, c)).min(sd_seg(p, c, a));
    let s = (e0.0 * e2.1 - e0.1 * e2.0).signum();
    let c0 = s * (v0.0 * e0.1 - v0.1 * e0.0);
    let c1 = s * (v1.0 * e1.1 - v1.1 * e1.0);
    let c2 = s * (v2.0 * e2.1 - v2.1 * e2.0);
    if c0 >= 0.0 && c1 >= 0.0 && c2 >= 0.0 {
        -d
    } else {
        d
    }
}

fn sd_poly(p: (f32, f32), pts: &[(f32, f32)], closed: bool) -> f32 {
    let mut d = f32::INFINITY;
    for w in pts.windows(2) {
        d = d.min(sd_seg(p, w[0], w[1]));
    }
    if closed && pts.len() >= 2 {
        d = d.min(sd_seg(p, pts[pts.len() - 1], pts[0]));
    }
    d
}

fn eye_sdf(p: (f32, f32)) -> f32 {
    // Symmetric almond formed by two circular arcs meeting at (2.5, 12) and (21.5, 12).
    const R: f32 = 10.5208;
    const DY: f32 = 4.5208;
    const HALF_ANG: f32 = 1.1268;
    let upper = sd_arc(
        p,
        (12.0, 12.0 + DY),
        R,
        -FRAC_PI_2 - HALF_ANG,
        -FRAC_PI_2 + HALF_ANG,
    );
    let lower = sd_arc(
        p,
        (12.0, 12.0 - DY),
        R,
        FRAC_PI_2 - HALF_ANG,
        FRAC_PI_2 + HALF_ANG,
    );
    let rim = upper.min(lower) - 1.15;
    let pupil = sd_circle(p, (12.0, 12.0), 2.75);
    rim.min(pupil)
}

fn reset_arc_sdf(p: (f32, f32)) -> f32 {
    // Counter-clockwise 265° open circular arrow with crisp top-left arrowhead.
    let c = (12.0, 12.4);
    let r = 6.7;
    let arc = sd_arc(p, c, r, -2.30, 2.25);
    let tip = (c.0 + r * (-2.30_f32).cos(), c.1 + r * (-2.30_f32).sin());
    let head = sd_seg(p, (tip.0, tip.1 - 3.9), tip).min(sd_seg(p, tip, (tip.0 + 3.9, tip.1)));
    arc.min(head) - 1.25
}

fn icon_sdf(kind: IconKind, p: (f32, f32)) -> f32 {
    match kind {
        IconKind::Close => {
            sd_seg(p, (5.8, 5.8), (18.2, 18.2)).min(sd_seg(p, (18.2, 5.8), (5.8, 18.2))) - 1.35
        }
        IconKind::Plus => {
            sd_seg(p, (12.0, 4.8), (12.0, 19.2)).min(sd_seg(p, (4.8, 12.0), (19.2, 12.0))) - 1.35
        }
        IconKind::Minus => sd_seg(p, (4.8, 12.0), (19.2, 12.0)) - 1.35,
        IconKind::Check => {
            sd_seg(p, (4.4, 12.6), (9.4, 17.6)).min(sd_seg(p, (9.4, 17.6), (19.6, 6.4))) - 1.35
        }
        IconKind::ChevronDown => {
            sd_seg(p, (5.5, 9.0), (12.0, 15.5)).min(sd_seg(p, (12.0, 15.5), (18.5, 9.0))) - 1.35
        }
        IconKind::ChevronRight => {
            sd_seg(p, (9.0, 5.5), (15.5, 12.0)).min(sd_seg(p, (15.5, 12.0), (9.0, 18.5))) - 1.35
        }
        IconKind::ChevronLeft => {
            sd_seg(p, (15.0, 5.5), (8.5, 12.0)).min(sd_seg(p, (8.5, 12.0), (15.0, 18.5))) - 1.35
        }
        IconKind::ChevronUp => {
            sd_seg(p, (5.5, 15.0), (12.0, 8.5)).min(sd_seg(p, (12.0, 8.5), (18.5, 15.0))) - 1.35
        }
        IconKind::Play => sd_tri(p, (7.4, 5.4), (18.8, 12.0), (7.4, 18.6)) - 0.9,
        IconKind::Pause => {
            sd_rbox(p, (8.0, 12.0), (2.2, 7.0), 1.1).min(sd_rbox(p, (16.0, 12.0), (2.2, 7.0), 1.1))
        }
        IconKind::Search => {
            sd_ring(p, (10.3, 10.3), 6.1, 1.25).min(sd_seg(p, (14.8, 14.8), (19.8, 19.8)) - 1.35)
        }
        IconKind::Eye => eye_sdf(p),
        IconKind::EyeOff => {
            let eye = eye_sdf(p);
            let slash = sd_seg(p, (3.6, 3.6), (20.4, 20.4));
            eye.max(2.35 - slash).min(slash - 1.25)
        }
        IconKind::Lock => {
            let body = sd_rbox(p, (12.0, 15.8), (7.1, 4.7), 2.0).abs() - 1.15;
            let shackle = sd_seg(p, (8.2, 11.1), (8.2, 7.4))
                .min(sd_seg(p, (15.8, 11.1), (15.8, 7.4)))
                .min(sd_arc(p, (12.0, 7.4), 3.8, -PI, 0.0))
                - 1.15;
            let keyhole = sd_circle(p, (12.0, 15.8), 1.5);
            body.min(shackle).min(keyhole)
        }
        IconKind::Unlock => {
            let body = sd_rbox(p, (12.0, 15.8), (7.1, 4.7), 2.0).abs() - 1.15;
            let shackle =
                sd_seg(p, (8.2, 11.1), (8.2, 7.4)).min(sd_arc(p, (12.0, 7.4), 3.8, -PI, -0.35))
                    - 1.15;
            let keyhole = sd_circle(p, (12.0, 15.8), 1.5);
            body.min(shackle).min(keyhole)
        }
        IconKind::Reset => reset_arc_sdf(p),
        IconKind::Rotate => reset_arc_sdf((24.0 - p.0, p.1)),
        IconKind::Move => {
            let shafts =
                sd_seg(p, (12.0, 3.8), (12.0, 20.2)).min(sd_seg(p, (3.8, 12.0), (20.2, 12.0)));
            let top = sd_poly(p, &[(9.2, 6.6), (12.0, 3.8), (14.8, 6.6)], false);
            let bot = sd_poly(p, &[(9.2, 17.4), (12.0, 20.2), (14.8, 17.4)], false);
            let left = sd_poly(p, &[(6.6, 9.2), (3.8, 12.0), (6.6, 14.8)], false);
            let right = sd_poly(p, &[(17.4, 9.2), (20.2, 12.0), (17.4, 14.8)], false);
            shafts.min(top).min(bot).min(left).min(right) - 1.12
        }
        IconKind::Scale => {
            let diag = sd_seg(p, (5.2, 18.8), (18.8, 5.2));
            let tr = sd_poly(p, &[(13.2, 5.2), (18.8, 5.2), (18.8, 10.8)], false);
            let bl = sd_poly(p, &[(10.8, 18.8), (5.2, 18.8), (5.2, 13.2)], false);
            diag.min(tr).min(bl) - 1.25
        }
        IconKind::Magnet => {
            let u = sd_seg(p, (6.2, 4.6), (6.2, 13.4))
                .min(sd_seg(p, (17.8, 4.6), (17.8, 13.4)))
                .min(sd_arc(p, (12.0, 13.4), 5.8, 0.0, PI))
                - 1.6;
            // Clean pole-tip notch separating magnet tips from the U body.
            let notch = (p.1 - 8.2).abs() - 0.85;
            u.max(-notch)
        }
        IconKind::Spark => {
            let ax = (p.0 - 12.0).abs();
            let ay = (p.1 - 12.0).abs();
            let r = 9.0;
            let star = (r - (ax - r).hypot(ay - r)).max(ax - r).max(ay - r) - 0.35;
            star
        }
        IconKind::Grid => {
            let mut d = f32::INFINITY;
            for cy in [7.2, 16.8] {
                for cx in [7.2, 16.8] {
                    d = d.min(sd_rbox(p, (cx, cy), (3.1, 3.1), 1.1).abs() - 1.1);
                }
            }
            d
        }
        IconKind::Folder => {
            sd_poly(
                p,
                &[
                    (3.5, 6.2),
                    (9.4, 6.2),
                    (11.6, 8.6),
                    (20.5, 8.6),
                    (20.5, 18.6),
                    (3.5, 18.6),
                ],
                true,
            ) - 1.18
        }
        IconKind::File => {
            let outer = sd_poly(
                p,
                &[
                    (5.5, 3.2),
                    (14.0, 3.2),
                    (18.5, 7.7),
                    (18.5, 20.8),
                    (5.5, 20.8),
                ],
                true,
            );
            let fold = sd_poly(p, &[(14.0, 3.2), (14.0, 7.7), (18.5, 7.7)], false);
            let l1 = sd_seg(p, (9.0, 12.6), (15.0, 12.6));
            let l2 = sd_seg(p, (9.0, 16.2), (13.6, 16.2));
            outer.min(fold).min(l1).min(l2) - 1.12
        }
        IconKind::Layers => {
            let top = sd_poly(
                p,
                &[(12.0, 3.6), (20.4, 8.0), (12.0, 12.4), (3.6, 8.0)],
                true,
            );
            let mid = sd_poly(p, &[(3.6, 12.2), (12.0, 16.6), (20.4, 12.2)], false);
            let bot = sd_poly(p, &[(3.6, 16.2), (12.0, 20.6), (20.4, 16.2)], false);
            top.min(mid).min(bot) - 1.1
        }
        IconKind::Sliders => {
            let top_track =
                sd_seg(p, (3.4, 7.5), (5.8, 7.5)).min(sd_seg(p, (11.2, 7.5), (20.6, 7.5))) - 1.1;
            let top_knob = sd_ring(p, (8.5, 7.5), 2.7, 1.15);
            let bot_track =
                sd_seg(p, (3.4, 16.5), (12.8, 16.5)).min(sd_seg(p, (18.2, 16.5), (20.6, 16.5)))
                    - 1.1;
            let bot_knob = sd_ring(p, (15.5, 16.5), 2.7, 1.15);
            top_track.min(top_knob).min(bot_track).min(bot_knob)
        }
        IconKind::Cube => {
            let top = (12.0, 3.2);
            let tr = (19.6, 7.6);
            let br = (19.6, 16.4);
            let bot = (12.0, 20.8);
            let bl = (4.4, 16.4);
            let tl = (4.4, 7.6);
            let hex = sd_poly(p, &[top, tr, br, bot, bl, tl], true);
            let inner = sd_seg(p, (12.0, 12.0), tr)
                .min(sd_seg(p, (12.0, 12.0), tl))
                .min(sd_seg(p, (12.0, 12.0), bot));
            hex.min(inner) - 1.12
        }
        IconKind::Nodes => {
            let n1 = (5.8, 6.2);
            let n2 = (5.8, 17.8);
            let n3 = (18.2, 12.0);
            let c1 = sd_ring(p, n1, 2.7, 1.12);
            let c2 = sd_ring(p, n2, 2.7, 1.12);
            let c3 = sd_ring(p, n3, 2.7, 1.12);
            let inside_nodes = sd_circle(p, n1, 2.7)
                .min(sd_circle(p, n2, 2.7))
                .min(sd_circle(p, n3, 2.7));
            let edges = (sd_seg(p, n1, n3).min(sd_seg(p, n2, n3)) - 1.1).max(-inside_nodes);
            c1.min(c2).min(c3).min(edges)
        }
        IconKind::Star => sd_star5(p, (12.0, 12.35), 8.2, 3.65) - 0.55,
        IconKind::StarOutline => sd_star5(p, (12.0, 12.35), 8.0, 3.55).abs() - 1.05,
        IconKind::Copy => {
            let front_fill = sd_rbox(p, (14.2, 14.2), (4.6, 5.0), 1.6);
            let front = front_fill.abs() - 1.12;
            let back =
                (sd_rbox(p, (9.8, 9.8), (4.6, 5.0), 1.6).abs() - 1.12).max(-(front_fill - 1.12));
            front.min(back)
        }
        IconKind::Info => {
            let ring = sd_ring(p, (12.0, 12.0), 8.4, 1.15);
            let stem = sd_seg(p, (12.0, 11.3), (12.0, 16.0)) - 1.15;
            let dot = sd_circle(p, (12.0, 8.1), 1.18);
            ring.min(stem).min(dot)
        }
        IconKind::CheckCircle => {
            let ring = sd_ring(p, (12.0, 12.0), 8.4, 1.15);
            let chk =
                sd_seg(p, (8.3, 12.2), (10.8, 14.7)).min(sd_seg(p, (10.8, 14.7), (15.8, 9.4)))
                    - 1.15;
            ring.min(chk)
        }
        IconKind::AlertTriangle => {
            let tri = (sd_tri(p, (12.0, 4.6), (20.0, 18.6), (4.0, 18.6)) - 1.0).abs() - 1.1;
            let stem = sd_seg(p, (12.0, 9.6), (12.0, 13.4)) - 1.05;
            let dot = sd_circle(p, (12.0, 16.0), 1.05);
            tri.min(stem).min(dot)
        }
        IconKind::AlertCircle => {
            let ring = sd_ring(p, (12.0, 12.0), 8.4, 1.15);
            let stem = sd_seg(p, (12.0, 7.8), (12.0, 12.6)) - 1.12;
            let dot = sd_circle(p, (12.0, 15.8), 1.12);
            ring.min(stem).min(dot)
        }
        IconKind::Calendar => {
            let frame = sd_rbox(p, (12.0, 13.2), (7.6, 6.5), 1.8).abs() - 1.12;
            let bar = sd_seg(p, (4.4, 10.6), (19.6, 10.6)) - 1.05;
            let pins =
                sd_seg(p, (8.4, 4.4), (8.4, 7.2)).min(sd_seg(p, (15.6, 4.4), (15.6, 7.2))) - 1.12;
            frame.min(bar).min(pins)
        }
        IconKind::Trash => {
            let lid = sd_seg(p, (4.6, 6.8), (19.4, 6.8));
            let handle = sd_poly(
                p,
                &[(9.2, 6.8), (9.2, 4.6), (14.8, 4.6), (14.8, 6.8)],
                false,
            );
            let can = sd_poly(
                p,
                &[(6.4, 6.8), (7.4, 19.2), (16.6, 19.2), (17.6, 6.8)],
                false,
            );
            let ribs =
                sd_seg(p, (10.2, 10.2), (10.2, 15.8)).min(sd_seg(p, (13.8, 10.2), (13.8, 15.8)));
            lid.min(handle).min(can).min(ribs) - 1.12
        }
        IconKind::Settings => {
            let outer = sd_ring(p, (12.0, 12.0), 5.4, 1.18);
            let hole = sd_ring(p, (12.0, 12.0), 2.3, 1.05);
            let mut teeth = f32::INFINITY;
            for k in 0..6 {
                let ang = (k as f32) * (TAU / 6.0);
                let (s, c) = ang.sin_cos();
                teeth = teeth.min(
                    sd_seg(
                        p,
                        (12.0 + 5.8 * c, 12.0 + 5.8 * s),
                        (12.0 + 8.4 * c, 12.0 + 8.4 * s),
                    ) - 1.32,
                );
            }
            outer.min(hole).min(teeth)
        }
        IconKind::Sun => {
            let core = sd_ring(p, (12.0, 12.0), 3.9, 1.15);
            let mut rays = f32::INFINITY;
            for k in 0..8 {
                let ang = (k as f32) * (TAU / 8.0);
                let (s, c) = ang.sin_cos();
                rays = rays.min(
                    sd_seg(
                        p,
                        (12.0 + 6.7 * c, 12.0 + 6.7 * s),
                        (12.0 + 8.9 * c, 12.0 + 8.9 * s),
                    ) - 1.08,
                );
            }
            core.min(rays)
        }
        IconKind::Moon => {
            let cres = sd_circle(p, (12.0, 12.2), 7.4).max(-sd_circle(p, (15.5, 9.2), 6.0));
            cres.abs() - 1.08
        }
        IconKind::Bell => {
            let dome = sd_arc(p, (12.0, 10.0), 5.2, -PI, 0.0);
            let body = sd_poly(
                p,
                &[
                    (6.8, 10.0),
                    (6.8, 14.3),
                    (4.8, 16.5),
                    (19.2, 16.5),
                    (17.2, 14.3),
                    (17.2, 10.0),
                ],
                false,
            );
            let clapper = sd_arc(p, (12.0, 17.2), 2.1, 0.25, PI - 0.25);
            dome.min(body).min(clapper) - 1.12
        }
        IconKind::User => {
            let head = sd_ring(p, (12.0, 8.2), 3.4, 1.15);
            let shoulders = sd_arc(p, (12.0, 20.6), 6.8, -PI + 0.36, -0.36) - 1.15;
            head.min(shoulders)
        }
        IconKind::Home => {
            let roof = sd_poly(p, &[(4.2, 11.4), (12.0, 4.4), (19.8, 11.4)], false);
            let walls = sd_poly(
                p,
                &[(6.2, 9.8), (6.2, 19.2), (17.8, 19.2), (17.8, 9.8)],
                false,
            );
            let door = sd_poly(
                p,
                &[(10.0, 19.2), (10.0, 14.2), (14.0, 14.2), (14.0, 19.2)],
                false,
            );
            roof.min(walls).min(door) - 1.12
        }
        IconKind::ArrowLeft => {
            let shaft = sd_seg(p, (5.2, 12.0), (18.8, 12.0));
            let head = sd_poly(p, &[(10.6, 6.6), (5.2, 12.0), (10.6, 17.4)], false);
            shaft.min(head) - 1.28
        }
        IconKind::ArrowRight => {
            let shaft = sd_seg(p, (5.2, 12.0), (18.8, 12.0));
            let head = sd_poly(p, &[(13.4, 6.6), (18.8, 12.0), (13.4, 17.4)], false);
            shaft.min(head) - 1.28
        }
        IconKind::MoreHorizontal => sd_circle(p, (6.2, 12.0), 1.6)
            .min(sd_circle(p, (12.0, 12.0), 1.6))
            .min(sd_circle(p, (17.8, 12.0), 1.6)),
        IconKind::ExternalLink => {
            let box_l = sd_poly(
                p,
                &[
                    (11.4, 5.8),
                    (5.6, 5.8),
                    (5.6, 18.4),
                    (18.2, 18.4),
                    (18.2, 12.6),
                ],
                false,
            );
            let shaft = sd_seg(p, (11.2, 12.8), (18.4, 5.6));
            let head = sd_poly(p, &[(13.8, 5.6), (18.4, 5.6), (18.4, 10.2)], false);
            box_l.min(shaft).min(head) - 1.15
        }
    }
}

/// Rasterize one SDF alpha layer (`0` = static track/core, `1` = primary moving shape,
/// `2` = secondary counter-moving shape) into a `px * px` subpixel anti-aliased mask.
pub(super) fn rasterize_spinner_layer(
    variant: SpinnerVariant,
    stroke_q: u8,
    scale: f32,
    px: u16,
    time_ms: Option<u64>,
    layer: u8,
) -> Arc<[u8]> {
    let side = usize::from(px.max(4));
    let s = side as f32;
    let c = (s * 0.5, s * 0.5);
    let mut out = vec![0_u8; side * side];

    let default_stroke = (s * 0.115).clamp(1.5, 4.0 * scale);
    let custom_stroke = if stroke_q > 0 {
        (f32::from(stroke_q) * 0.1 * scale).clamp(1.2, s * 0.30)
    } else {
        default_stroke
    };

    match variant {
        SpinnerVariant::Ring => {
            let half_w = custom_stroke * 0.5;
            let radius = (s * 0.5 - half_w - 1.0).max(2.0);
            let rot = time_ms.map_or(0.0, |t| ((t % 800) as f32 / 800.0) * TAU);
            let a0 = -FRAC_PI_2 + rot;
            let a1 = a0 + FRAC_PI_2;
            for row in 0..side {
                let y = row as f32 + 0.5;
                for col in 0..side {
                    let x = col as f32 + 0.5;
                    let d = if layer == 0 {
                        sd_ring((x, y), c, radius, half_w)
                    } else {
                        sd_arc((x, y), c, radius, a0, a1) - half_w
                    };
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        out[row * side + col] = (cov * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
        SpinnerVariant::Dots => {
            let base_r = (s * 0.125).clamp(1.2, s * 0.16);
            let step_x = (s * 0.30).max(base_r * 2.2);
            let xs = [c.0 - step_x, c.0, c.0 + step_x];
            let weights: [f32; 3] = match time_ms {
                None => [0.95, 0.55, 0.20],
                Some(t) => [0, 1, 2].map(|i| {
                    let phase = ((t + 1100 - i * 160) % 1100) as f32 / 1100.0;
                    if phase < 0.40 {
                        Easing::EaseInOut.sample(phase / 0.40).clamp(0.0, 1.0)
                    } else if phase < 0.80 {
                        (1.0 - Easing::EaseInOut.sample((phase - 0.40) / 0.40)).clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                }),
            };
            let specs = [
                (
                    xs[0],
                    base_r * (0.58 + 0.42 * weights[0]),
                    0.35 + 0.65 * weights[0],
                ),
                (
                    xs[1],
                    base_r * (0.58 + 0.42 * weights[1]),
                    0.35 + 0.65 * weights[1],
                ),
                (
                    xs[2],
                    base_r * (0.58 + 0.42 * weights[2]),
                    0.35 + 0.65 * weights[2],
                ),
            ];
            for row in 0..side {
                let y = row as f32 + 0.5;
                for col in 0..side {
                    let x = col as f32 + 0.5;
                    let mut best = 0.0_f32;
                    for (dx, rad, op) in specs {
                        let d = sd_circle((x, y), (dx, c.1), rad);
                        let cov = (0.5 - d).clamp(0.0, 1.0) * op;
                        best = best.max(cov);
                    }
                    if best > 0.0 {
                        out[row * side + col] = (best * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
        SpinnerVariant::Bars => {
            let bar_w = if stroke_q > 0 {
                custom_stroke.clamp(1.3, s * 0.17)
            } else {
                (s * 0.125).clamp(1.6, 3.6 * scale)
            };
            let half_w = bar_w * 0.5;
            let step_x = s * 0.22;
            let start_x = c.0 - 1.5 * step_x;
            let max_hh = (s * 0.38).max(2.5);
            let weights: [f32; 4] = match time_ms {
                None => [0.35, 0.92, 0.62, 0.42],
                Some(t) => [0, 1, 2, 3].map(|i| {
                    let phase = ((t + 900 - i * 120) % 900) as f32 / 900.0;
                    0.5 - 0.5 * (phase * TAU).cos()
                }),
            };
            for row in 0..side {
                let y = row as f32 + 0.5;
                for col in 0..side {
                    let x = col as f32 + 0.5;
                    let mut best = 0.0_f32;
                    for (i, w) in weights.into_iter().enumerate() {
                        let bx = start_x + (i as f32) * step_x;
                        let hh = max_hh * (0.35 + 0.65 * w);
                        let d = sd_rbox((x, y), (bx, c.1), (half_w, hh), half_w.min(hh));
                        let op = 0.55 + 0.45 * w;
                        best = best.max((0.5 - d).clamp(0.0, 1.0) * op);
                    }
                    if best > 0.0 {
                        out[row * side + col] = (best * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
        SpinnerVariant::Orbit => {
            let core_r = (s * 0.19).clamp(1.6, s * 0.22);
            let sat1_r = (s * 0.12).clamp(1.3, s * 0.15);
            let orbit1_r = (s * 0.5 - sat1_r - 1.0).max(core_r + sat1_r + 1.2);
            let sat2_r = (s * 0.095).clamp(1.1, s * 0.13);
            let orbit2_r = (orbit1_r * 0.80).max(core_r + sat2_r + 0.8);
            let (center, rad) = match layer {
                0 => (c, core_r),
                1 => {
                    let theta = match time_ms {
                        None => -FRAC_PI_2,
                        Some(t) => {
                            let u = (t % 1200) as f32 / 1200.0;
                            let curve = Easing::cubic_bezier(0.6, 0.1, 0.4, 0.9);
                            -FRAC_PI_2 + curve.sample(u) * TAU
                        }
                    };
                    (
                        (c.0 + orbit1_r * theta.cos(), c.1 + orbit1_r * theta.sin()),
                        sat1_r,
                    )
                }
                _ => {
                    let theta = match time_ms {
                        None => FRAC_PI_2,
                        Some(t) => FRAC_PI_2 - ((t % 1800) as f32 / 1800.0) * TAU,
                    };
                    (
                        (c.0 + orbit2_r * theta.cos(), c.1 + orbit2_r * theta.sin()),
                        sat2_r,
                    )
                }
            };
            for row in 0..side {
                let y = row as f32 + 0.5;
                for col in 0..side {
                    let x = col as f32 + 0.5;
                    let d = sd_circle((x, y), center, rad);
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        out[row * side + col] = (cov * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
        SpinnerVariant::DualRing => {
            let stroke_out = if stroke_q > 0 {
                custom_stroke
            } else {
                (s * 0.105).clamp(1.4, 3.2 * scale)
            };
            let hw_out = stroke_out * 0.5;
            let r_out = (s * 0.5 - hw_out - 1.0).max(3.5);
            let hw_in = ((stroke_out * 0.80).max(1.2)) * 0.5;
            let r_in = (r_out * 0.48).max(2.0);
            let rot_out = time_ms.map_or(0.0, |t| ((t % 1000) as f32 / 1000.0) * TAU);
            let a0_out = -FRAC_PI_2 + rot_out;
            let a1_out = a0_out + FRAC_PI_2;
            let swing = time_ms.map_or(0.0, |t| {
                let u = (t % 1600) as f32 / 1600.0;
                0.5 - 0.5 * (u * TAU).cos()
            });
            let a0_in = PI + swing.clamp(0.0, 1.0) * 140.0_f32.to_radians();
            let a1_in = a0_in + FRAC_PI_2;
            for row in 0..side {
                let y = row as f32 + 0.5;
                for col in 0..side {
                    let x = col as f32 + 0.5;
                    let d = match layer {
                        0 => sd_ring((x, y), c, r_out, hw_out),
                        1 => sd_arc((x, y), c, r_out, a0_out, a1_out) - hw_out,
                        _ => sd_arc((x, y), c, r_in, a0_in, a1_in) - hw_in,
                    };
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        out[row * side + col] = (cov * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
    }
    out.into()
}
