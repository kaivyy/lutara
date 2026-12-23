//! Component appearance to shared scene commands.
use std::{io, sync::Arc};

use super::super::Slider;
use super::super::layout::Node;
use crate::core::{Interaction, RectExt, SceneExt, TextStyleExt, interaction_fill};
use crate::{Rect, Scene, TextEngine};

impl TextEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_slider_visual(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        clip: Rect,
        float_clip: Rect,
        interaction: Interaction,
        value: i32,
        progress: f32,
        range_peer: Option<(f32, bool)>,
        ink: crate::Color,
        visual: Option<&super::super::slider::SliderVisual>,
        swell: f32,
    ) -> io::Result<()> {
        let colors = node.leaf.theme.colors;
        let is_light = colors.surface.luminance() > 0.4;
        let style = visual.map(|v| v.style).unwrap_or_default();
        let thumb_fx = visual.and_then(|v| v.thumb_fx);
        let (start, width) = Slider::track_for(node.bounds, visual);
        let row_h = super::super::slider::SliderVisual::row_height(visual);
        let has_ticks = style.ticks.is_some_and(|n| n >= 2);
        let track_center_offset = row_h / 2;
        let y = if range_peer.is_some() {
            let bh = node.bounds.bottom().saturating_sub(node.bounds.top());
            node.bounds.top().saturating_add(bh / 2)
        } else {
            node.bounds
                .bottom()
                .saturating_sub(track_center_offset)
                .saturating_sub(if has_ticks { 3 } else { 0 })
        };
        let x = start.saturating_add((width as f32 * progress.clamp(0.0, 1.0)).round() as i32);

        // Paint track once (single slider, or lower thumb of a paired range slider).
        let draw_track = range_peer.is_none_or(|(_, upper)| !upper);
        if draw_track {
            let track_h = super::super::slider::SliderVisual::track_height_px(visual);
            let max_tr = (track_h / 2).clamp(0, 255) as u8;
            let track_r = style.track_radius.map_or(max_tr, |r| r.min(max_tr));
            let track_top = y.saturating_sub(track_h / 2);
            let track = Rect::new(start, track_top, width, track_h);
            let track_bg = style.track_color.unwrap_or(colors.border_subtle);
            scene.rounded_rect(track, clip, track_r, track_bg);
            match range_peer {
                Some((peer_progress, _)) => {
                    let px = start.saturating_add(
                        (width as f32 * peer_progress.clamp(0.0, 1.0)).round() as i32,
                    );
                    let lo = x.min(px);
                    let hi = x.max(px);
                    if hi > lo {
                        scene.rounded_rect(
                            Rect::new(lo, track_top, hi - lo, track_h),
                            clip,
                            track_r,
                            ink,
                        );
                    }
                }
                None => {
                    if x > start {
                        scene.rounded_rect(track.with_right(x), clip, track_r, ink);
                    }
                }
            }
            if let Some(border) = style.track_border {
                scene.rounded_border(
                    track,
                    clip,
                    track_r,
                    style.track_border_width.unwrap_or(1),
                    border,
                );
            }
            if let Some(tick_count) = style.ticks.filter(|&n| n >= 2) {
                let tick_col = style.tick_color.unwrap_or(colors.border);
                let tick_y = track_top.saturating_add(track_h).saturating_add(4);
                let denom = i32::from(tick_count - 1);
                let span_px = width.saturating_sub(2).max(1);
                for idx in 0..i32::from(tick_count) {
                    let tx = start.saturating_add((span_px * idx + denom / 2) / denom);
                    scene.rounded_rect(Rect::new(tx, tick_y, 2, 4), clip, 1, tick_col);
                }
            }
        }

        // Thumb geometry + optional spring press/drag swell.
        let (base_w, base_h) = super::super::slider::SliderVisual::thumb_dims(visual);
        let (sw_pct, sh_pct) = super::super::slider::SliderVisual::press_swell_pct(visual);
        let s01 = swell.clamp(0.0, 1.0);
        let eff_w = (base_w as f32 * (1.0 + f32::from(sw_pct) * 0.01 * s01)).round() as i32;
        let eff_h = (base_h as f32 * (1.0 + f32::from(sh_pct) * 0.01 * s01)).round() as i32;
        let thumb = Rect::new(
            x.saturating_sub(eff_w / 2),
            y.saturating_sub(eff_h / 2),
            eff_w,
            eff_h,
        );
        let max_r = (eff_w.min(eff_h) / 2).clamp(0, 255) as u8;
        let thumb_r = style.thumb_radius.map_or(max_r, |r| r.min(max_r));
        let is_liquid = matches!(thumb_fx, Some(super::super::accents::SurfaceFx::Liquid(_)));
        let thumb_clip = if s01 > 0.001 || thumb_fx.is_some() || style.thumb_shadow.unwrap_or(0) > 4
        {
            float_clip
        } else {
            clip
        };

        if interaction.focused {
            if thumb_fx.is_some() {
                if !interaction.pressed {
                    scene.rounded_border(
                        thumb.inset(-3),
                        thumb_clip,
                        thumb_r.saturating_add(3),
                        2,
                        colors.focus,
                    );
                }
            } else {
                scene.rounded_rect(
                    thumb.inset(-4),
                    thumb_clip,
                    thumb_r.saturating_add(4),
                    colors.focus,
                );
                scene.rounded_rect(
                    thumb.inset(-2),
                    thumb_clip,
                    thumb_r.saturating_add(2),
                    colors.background,
                );
            }
        }

        if !node.leaf.disabled && (!interaction.focused || thumb_fx.is_some()) {
            let shadow_blur = match style.thumb_shadow {
                Some(0) => 0,
                Some(s) => s.saturating_add((4.0 * s01) as u8).min(32),
                None if is_liquid => 8u8.saturating_add((5.0 * s01) as u8).min(20),
                None => 3,
            };
            if shadow_blur > 0 {
                let (dx, dy) = match style.thumb_shadow_offset {
                    Some((ox, oy)) => (i32::from(ox), i32::from(oy)),
                    None if is_liquid => (0, 2 + (3.0 * s01).round() as i32),
                    None => (0, 0),
                };
                let drop = crate::core::rect_from_edges(
                    thumb.left().saturating_add(dx),
                    thumb.top().saturating_add(dy),
                    thumb.right().saturating_add(dx),
                    thumb.bottom().saturating_add(dy),
                );
                let scol = style.thumb_shadow_color.unwrap_or_else(|| {
                    if is_liquid {
                        crate::Color(0, 0, 0, if is_light { 30 } else { 64 })
                    } else {
                        crate::Color(0, 0, 0, 50)
                    }
                });
                scene.shadow(drop, thumb_clip, thumb_r, shadow_blur, scol);
                if is_liquid && style.thumb_shadow_color.is_none() {
                    let con = crate::core::rect_from_edges(
                        thumb.left(),
                        thumb.top().saturating_add(1),
                        thumb.right(),
                        thumb.bottom().saturating_add(1),
                    );
                    scene.shadow(
                        con,
                        thumb_clip,
                        thumb_r,
                        2,
                        crate::Color(0, 0, 0, if is_light { 18 } else { 42 }),
                    );
                }
            }
        }

        match thumb_fx {
            Some(super::super::accents::SurfaceFx::Liquid(glass)) => {
                let dyn_glass = if s01 > 0.001 {
                    let (blur, opt) = crate::core::liquid_parts(&glass);
                    let (frost_r, tint, sat, con) = crate::core::backdrop_parts(blur);
                    let dyn_frost = (f32::from(frost_r) * (1.0 - 0.85 * s01)).round() as u8;
                    let dyn_tint_a =
                        ((f32::from(tint.3) * (1.0 - 0.58 * s01)).round() as u8).max(8);
                    glass
                        .frost(dyn_frost)
                        .tint(crate::Color(tint.0, tint.1, tint.2, dyn_tint_a))
                        .saturation(sat.saturating_add((16.0 * s01) as u8).min(175))
                        .contrast(con)
                        .refraction(opt.displacement.saturating_add((6.0 * s01) as u8).min(24))
                        .magnification(opt.magnification.saturating_add((8.0 * s01) as u8).min(124))
                        .dispersion(opt.dispersion.saturating_add((5.0 * s01) as u8).min(20))
                        .rim_light(opt.rim_light.saturating_add((24.0 * s01) as u8).min(150))
                        .specular(opt.specular.saturating_add((20.0 * s01) as u8).min(190))
                } else {
                    glass
                };
                scene.liquid_glass(thumb, thumb_clip, thumb_r, dyn_glass);
                if let Some(border) = style.thumb_border
                    && style.thumb_border_width != Some(0)
                {
                    scene.rounded_border(
                        thumb,
                        thumb_clip,
                        thumb_r,
                        style.thumb_border_width.unwrap_or(1).max(1),
                        border,
                    );
                }
            }
            Some(super::super::accents::SurfaceFx::Blur(blur)) => {
                scene.backdrop(thumb, thumb_clip, thumb_r, blur);
                let bw = style.thumb_border_width.unwrap_or(1);
                if bw > 0 {
                    scene.rounded_border(
                        thumb,
                        thumb_clip,
                        thumb_r,
                        bw,
                        style.thumb_border.unwrap_or(colors.border),
                    );
                }
            }
            None => {
                let bw = style.thumb_border_width.unwrap_or(2);
                let border = style.thumb_border.unwrap_or(ink);
                let default_knob = if is_light {
                    colors.surface
                } else {
                    colors.foreground
                };
                let base_fill = style.thumb_fill.unwrap_or(default_knob);
                let center = if node.leaf.disabled {
                    colors.secondary
                } else if interaction.pressed {
                    ink.mix(base_fill, 190)
                } else {
                    interaction_fill(base_fill, ink, interaction)
                };
                if bw > 0 {
                    scene.rounded_rect(thumb, thumb_clip, thumb_r, border);
                    let inner = thumb.inset(i32::from(bw));
                    scene.rounded_rect(inner, thumb_clip, thumb_r.saturating_sub(bw), center);
                } else {
                    scene.rounded_rect(thumb, thumb_clip, thumb_r, center);
                }
            }
        }

        if style.show_value_bubble == Some(true)
            && (interaction.hovered || interaction.pressed || interaction.focused)
            && !node.leaf.disabled
        {
            let text = value.to_string();
            let mut bstyle = node.leaf.text_style;
            bstyle.size = 11;
            bstyle.weight = 600;
            bstyle.color = colors.on_primary;
            let (tw, _) = self.measure(&text, bstyle, None);
            let bw = tw.saturating_add(14).clamp(26, 96);
            let bh = 20;
            let min_bx = float_clip.left().saturating_add(2);
            let max_bx = float_clip.right().saturating_sub(bw + 2).max(min_bx);
            let bx = x.saturating_sub(bw / 2).clamp(min_bx, max_bx);
            let by = thumb
                .top()
                .saturating_sub(bh + 5)
                .max(float_clip.top().saturating_add(2));
            let bubble = Rect::new(bx, by, bw, bh);
            scene.shadow(
                Rect::new(bx, by.saturating_add(1), bw, bh),
                float_clip,
                6,
                6,
                crate::Color(0, 0, 0, if is_light { 34 } else { 72 }),
            );
            scene.rounded_rect(bubble, float_clip, 6, colors.primary);
            let lh = bstyle.line_height();
            let ty = by.saturating_add((bh - lh) / 2);
            self.append_centered(
                scene,
                &text,
                bstyle,
                Rect::new(bx, ty, bw, lh.max(1)),
                float_clip,
            )?;
        }
        Ok(())
    }
}

impl TextEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_circular_slider(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        clip: Rect,
        float_clip: Rect,
        interaction: Interaction,
        state: super::super::SliderState,
        progress: f32,
        ink: crate::Color,
        visual: &super::super::slider::SliderVisual,
        circ: &super::super::slider::CircularVisual,
        swell: f32,
    ) -> std::io::Result<()> {
        let colors = node.leaf.theme.colors;
        let is_light = colors.surface.luminance() > 0.4;
        let s = circ.style;
        let geom =
            super::super::slider::CircularGeom::from_visual(node.bounds, circ, visual.thumb_fx);
        let scale = self.scale();

        let emit_mask = |scene: &mut Scene,
                         ox: i32,
                         oy: i32,
                         px: u16,
                         mask_clip: Rect,
                         col: crate::Color,
                         cov: Arc<[u8]>| {
            let side = i32::from(px);
            if (scale - 1.0).abs() > f32::EPSILON {
                let left = (ox as f32 * scale).round() as i32;
                let top = (oy as f32 * scale).round() as i32;
                scene.scaled_mask(Rect::new(left, top, side, side), mask_clip, scale, col, cov);
            } else {
                scene.mask(Rect::new(ox, oy, side, side), mask_clip, col, cov);
            }
        };

        let start_deg10 = (geom.start_deg * 10.0).round() as u16 % 3600;
        let sweep_deg10 = (geom.sweep_deg * 10.0).round().clamp(300.0, 3600.0) as u16;

        // 1. Optional subtle radial ticks around the outer perimeter.
        let tick_count = s.ticks.unwrap_or(0);
        if tick_count >= 2 {
            let tick_logical = geom.diameter + 18;
            let t_px = ((tick_logical as f32 * scale).round() as u16).clamp(24, 280);
            let r_in_q = (((geom.diameter as f32 * 0.5 + 2.5) * scale) * 10.0).round() as u16;
            let r_out_q = (((geom.diameter as f32 * 0.5 + 7.5) * scale) * 10.0).round() as u16;
            let t_mask =
                self.cached_ticks_mask(t_px, r_in_q, r_out_q, start_deg10, sweep_deg10, tick_count);
            let tx = (geom.cx - tick_logical as f32 * 0.5).round() as i32;
            let ty = (geom.cy - tick_logical as f32 * 0.5).round() as i32;
            let tick_col = s.tick_color.unwrap_or_else(|| colors.muted.opacity(150));
            emit_mask(scene, tx, ty, t_px, float_clip, tick_col, t_mask);
        }

        // 2. Optional inner circular dial cap (solid, BackdropBlur, or LiquidGlass dome).
        let cap_d = (geom.diameter - 2 * geom.track_thickness - 8).max(20);
        let cap_r = (cap_d / 2).clamp(1, 255) as u8;
        let cap_rect = Rect::new(
            (geom.cx - cap_d as f32 * 0.5).round() as i32,
            (geom.cy - cap_d as f32 * 0.5).round() as i32,
            cap_d,
            cap_d,
        );
        match circ.center_fx {
            Some(super::super::accents::SurfaceFx::Liquid(glass)) => {
                let sh = s.center_shadow.unwrap_or(10);
                if sh > 0 && !node.leaf.disabled {
                    let drop = crate::core::rect_from_edges(
                        cap_rect.left(),
                        cap_rect.top().saturating_add(3),
                        cap_rect.right(),
                        cap_rect.bottom().saturating_add(3),
                    );
                    scene.shadow(
                        drop,
                        float_clip,
                        cap_r,
                        sh,
                        crate::Color(0, 0, 0, if is_light { 26 } else { 64 }),
                    );
                }
                scene.liquid_glass(cap_rect, float_clip, cap_r, glass);
                if let Some(border) = s.center_border
                    && s.center_border_width != Some(0)
                {
                    scene.rounded_border(
                        cap_rect,
                        float_clip,
                        cap_r,
                        s.center_border_width.unwrap_or(1).max(1),
                        border,
                    );
                }
            }
            Some(super::super::accents::SurfaceFx::Blur(blur)) => {
                scene.backdrop(cap_rect, float_clip, cap_r, blur);
                let bw = s.center_border_width.unwrap_or(1);
                if bw > 0 {
                    scene.rounded_border(
                        cap_rect,
                        float_clip,
                        cap_r,
                        bw,
                        s.center_border.unwrap_or(colors.border_subtle),
                    );
                }
            }
            None => {
                let fill = s.center_fill.unwrap_or(colors.surface_elevated);
                if fill.3 > 0 {
                    let sh = s.center_shadow.unwrap_or(6);
                    if sh > 0 && !node.leaf.disabled {
                        let drop = crate::core::rect_from_edges(
                            cap_rect.left(),
                            cap_rect.top().saturating_add(2),
                            cap_rect.right(),
                            cap_rect.bottom().saturating_add(2),
                        );
                        scene.shadow(
                            drop,
                            float_clip,
                            cap_r,
                            sh,
                            crate::Color(0, 0, 0, if is_light { 20 } else { 54 }),
                        );
                    }
                    scene.rounded_rect(cap_rect, clip, cap_r, fill);
                    let bw = s.center_border_width.unwrap_or(1);
                    if bw > 0 {
                        scene.rounded_border(
                            cap_rect,
                            clip,
                            cap_r,
                            bw,
                            s.center_border.unwrap_or(colors.border_subtle),
                        );
                    }
                } else if let Some(border) = s.center_border
                    && s.center_border_width != Some(0)
                {
                    scene.rounded_border(
                        cap_rect,
                        clip,
                        cap_r,
                        s.center_border_width.unwrap_or(1).max(1),
                        border,
                    );
                }
            }
        }

        // 3. Analytic anti-aliased track arc and active filled arc (1px padded box keeps
        //    outer AA edges sharp and aligns stroke centerline exactly to `geom.radius`).
        let arc_logical = geom.diameter + 2;
        let arc_px = ((arc_logical as f32 * scale).round() as u16).clamp(18, 256);
        let stroke_q = (geom.track_thickness as f32 * scale * 10.0).round() as u16;
        let ax = (geom.cx - arc_logical as f32 * 0.5).round() as i32;
        let ay = (geom.cy - arc_logical as f32 * 0.5).round() as i32;
        let track_mask = self.cached_arc_mask(arc_px, stroke_q, start_deg10, sweep_deg10, true);
        let track_col = s.track_color.unwrap_or(colors.border_subtle);
        emit_mask(scene, ax, ay, arc_px, clip, track_col, track_mask);

        let active_sweep = (progress.clamp(0.0, 1.0) * f32::from(sweep_deg10)).round() as u16;
        if active_sweep >= 4 {
            let active_mask =
                self.cached_arc_mask(arc_px, stroke_q, start_deg10, active_sweep, true);
            emit_mask(scene, ax, ay, arc_px, clip, ink, active_mask);
        }

        // 4. Crisp outer focus halo for keyboard navigation when not actively dragging.
        if interaction.focused && !interaction.pressed {
            let halo_d = geom.diameter + 8;
            let halo = Rect::new(
                (geom.cx - halo_d as f32 * 0.5).round() as i32,
                (geom.cy - halo_d as f32 * 0.5).round() as i32,
                halo_d,
                halo_d,
            );
            scene.rounded_border(
                halo,
                float_clip,
                (halo_d / 2).clamp(1, 255) as u8,
                2,
                colors.focus,
            );
        }

        // 5. Centered numeric value + unit readout inside the dial.
        if s.show_value.unwrap_or(true) {
            let mut val_style = circ.value_style.unwrap_or_else(|| {
                let sz = (geom.diameter / 5).clamp(12, 26) as u8;
                crate::TextStyle::new(
                    sz,
                    if node.leaf.disabled {
                        colors.muted
                    } else {
                        colors.foreground
                    },
                )
                .weight(600)
            });
            if node.leaf.disabled {
                val_style.color = colors.muted;
            }
            let lh = val_style.line_height();
            let text_str = if circ.unit.is_empty() {
                state.value.to_string()
            } else {
                format!("{}{}", state.value, circ.unit)
            };
            let val_w = (cap_d + 8).max(36);
            let val_rect = Rect::new(
                (geom.cx - val_w as f32 * 0.5).round() as i32,
                (geom.cy - lh as f32 * 0.5).round() as i32,
                val_w,
                lh.max(1),
            );
            self.append_centered(scene, &text_str, val_style, val_rect, clip)?;
        }

        // 6. Optional movable circular thumb gliding along the arc (solid, blur, or LiquidGlass).
        if s.show_thumb.unwrap_or(true) {
            let (tx_f, ty_f) = geom.thumb_center(progress);
            let (sw_pct, _) = super::super::slider::SliderVisual::press_swell_pct(Some(visual));
            let s01 = swell.clamp(0.0, 1.0);
            let eff_d = (geom.thumb_diameter as f32 * (1.0 + f32::from(sw_pct) * 0.01 * s01))
                .round() as i32;
            let thumb = Rect::new(
                (tx_f - eff_d as f32 * 0.5).round() as i32,
                (ty_f - eff_d as f32 * 0.5).round() as i32,
                eff_d,
                eff_d,
            );
            let thumb_r = (eff_d / 2).clamp(1, 255) as u8;
            let thumb_fx = visual.thumb_fx;
            let is_liquid = matches!(thumb_fx, Some(super::super::accents::SurfaceFx::Liquid(_)));

            if !node.leaf.disabled {
                let shadow_blur = match s.thumb_shadow {
                    Some(0) => 0,
                    Some(b) => b.saturating_add((4.0 * s01) as u8).min(32),
                    None if is_liquid => 8u8.saturating_add((5.0 * s01) as u8).min(20),
                    None => 4,
                };
                if shadow_blur > 0 {
                    let (dx, dy) = match s.thumb_shadow_offset {
                        Some((ox, oy)) => (i32::from(ox), i32::from(oy)),
                        None if is_liquid => (0, 2 + (3.0 * s01).round() as i32),
                        None => (0, 1),
                    };
                    let drop = crate::core::rect_from_edges(
                        thumb.left().saturating_add(dx),
                        thumb.top().saturating_add(dy),
                        thumb.right().saturating_add(dx),
                        thumb.bottom().saturating_add(dy),
                    );
                    let scol = s
                        .thumb_shadow_color
                        .unwrap_or_else(|| crate::Color(0, 0, 0, if is_light { 34 } else { 68 }));
                    scene.shadow(drop, float_clip, thumb_r, shadow_blur, scol);
                }
            }

            match thumb_fx {
                Some(super::super::accents::SurfaceFx::Liquid(glass)) => {
                    let dyn_glass = if s01 > 0.001 {
                        let (blur, opt) = crate::core::liquid_parts(&glass);
                        let (frost_r, tint, sat, con) = crate::core::backdrop_parts(blur);
                        let dyn_frost = (f32::from(frost_r) * (1.0 - 0.85 * s01)).round() as u8;
                        let dyn_tint_a =
                            ((f32::from(tint.3) * (1.0 - 0.55 * s01)).round() as u8).max(8);
                        glass
                            .frost(dyn_frost)
                            .tint(crate::Color(tint.0, tint.1, tint.2, dyn_tint_a))
                            .saturation(sat.saturating_add((16.0 * s01) as u8).min(175))
                            .contrast(con)
                            .refraction(opt.displacement.saturating_add((6.0 * s01) as u8).min(24))
                            .magnification(
                                opt.magnification.saturating_add((8.0 * s01) as u8).min(124),
                            )
                            .dispersion(opt.dispersion.saturating_add((5.0 * s01) as u8).min(20))
                            .rim_light(opt.rim_light.saturating_add((24.0 * s01) as u8).min(150))
                            .specular(opt.specular.saturating_add((20.0 * s01) as u8).min(190))
                    } else {
                        glass
                    };
                    scene.liquid_glass(thumb, float_clip, thumb_r, dyn_glass);
                    if let Some(border) = s.thumb_border
                        && s.thumb_border_width != Some(0)
                    {
                        scene.rounded_border(
                            thumb,
                            float_clip,
                            thumb_r,
                            s.thumb_border_width.unwrap_or(1).max(1),
                            border,
                        );
                    }
                }
                Some(super::super::accents::SurfaceFx::Blur(blur)) => {
                    scene.backdrop(thumb, float_clip, thumb_r, blur);
                    let bw = s.thumb_border_width.unwrap_or(1);
                    if bw > 0 {
                        scene.rounded_border(
                            thumb,
                            float_clip,
                            thumb_r,
                            bw,
                            s.thumb_border.unwrap_or(colors.border),
                        );
                    }
                }
                None => {
                    let bw = s.thumb_border_width.unwrap_or(2);
                    let border = s.thumb_border.unwrap_or(ink);
                    let default_knob = if is_light {
                        colors.surface
                    } else {
                        colors.foreground
                    };
                    let base_fill = s.thumb_fill.unwrap_or(default_knob);
                    let center = if node.leaf.disabled {
                        colors.secondary
                    } else if interaction.pressed {
                        ink.mix(base_fill, 190)
                    } else {
                        interaction_fill(base_fill, ink, interaction)
                    };
                    if bw > 0 {
                        scene.rounded_rect(thumb, float_clip, thumb_r, border);
                        let inner = thumb.inset(i32::from(bw));
                        scene.rounded_rect(inner, float_clip, thumb_r.saturating_sub(bw), center);
                    } else {
                        scene.rounded_rect(thumb, float_clip, thumb_r, center);
                    }
                }
            }
        }

        // 7. Optional centered caption below the dial.
        if s.show_label.unwrap_or(true) && !node.leaf.text.is_empty() {
            let mut lbl_style = node.leaf.text_style;
            if node.leaf.disabled {
                lbl_style.color = colors.muted;
            }
            let lh = lbl_style.line_height();
            let lbl_rect = Rect::new(
                node.bounds.left(),
                node.bounds.top().saturating_add(geom.dial_box + 2),
                node.bounds
                    .right()
                    .saturating_sub(node.bounds.left())
                    .max(1),
                lh.max(1),
            );
            self.append_centered(scene, &node.leaf.text, lbl_style, lbl_rect, clip)?;
        }
        Ok(())
    }
}
