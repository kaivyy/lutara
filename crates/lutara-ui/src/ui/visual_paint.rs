use super::{Avatar, IconKind, layout::Node, visual::Visual};
use crate::core::{RectExt, SceneExt, TextStyleExt};
use crate::{Rect, Scene, TextEngine};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::io;
use std::sync::Arc;

const ICON_CACHE_CAP: usize = 64;

impl TextEngine {
    pub(super) fn paint_visual(
        &mut self,
        scene: &mut Scene,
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
            Visual::Progress(percent) => {
                let mut caption = bounds;
                caption.set_bottom(caption.top().saturating_add(style.line_height()));
                let left =
                    self.append_readout(scene, &format!("{percent}%"), style, caption, clip)?;
                caption.set_right(left.saturating_sub(i32::from(theme.spacing.gap)));
                self.append_text(scene, &node.leaf.text, style, caption, clip)?;
                let width = bounds.right().saturating_sub(bounds.left());
                let filled = ((i64::from(width) * i64::from(*percent) + 50) / 100) as i32;
                let track = Rect::new(bounds.left(), bounds.bottom().saturating_sub(7), width, 6);
                scene.rounded_rect(track, clip, 3, colors.secondary);
                if filled > 0 {
                    scene.rounded_rect(
                        Rect::new(track.left(), track.top(), filled.max(6).min(width), 6),
                        clip,
                        3,
                        colors.accent,
                    );
                }
            }
            Visual::Skeleton(_) => {
                scene.rounded_rect(bounds, clip, theme.button_radius, colors.secondary)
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
                let side = if matches!(visual, Visual::Avatar(_)) {
                    Avatar::SIZE
                } else {
                    18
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
                    Visual::Icon(kind) => self.paint_icon(scene, mark, clip, *kind, colors.muted),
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
                    let offset = (i32::from(elev) / 3).max(1);
                    let shadow = crate::core::rect_from_edges(
                        bounds.left(),
                        bounds.top().saturating_add(offset),
                        bounds.right(),
                        bounds.bottom().saturating_add(offset),
                    );
                    let alpha = if colors.background.luminance() > 0.4 {
                        28
                    } else {
                        80
                    };
                    scene.shadow(shadow, *outer, radius, elev, crate::Color(0, 0, 0, alpha));
                }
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
                    return Ok(());
                }
                let border = local.border.unwrap_or(colors.border_subtle);
                let surface = local.fill.unwrap_or(colors.surface);
                scene.rounded_rect(bounds, clip, radius, border);
                scene.rounded_rect(bounds.inset(1), clip, radius.saturating_sub(1), surface);
            }
            Visual::Badge { variant, .. } => {
                let (fill, ink, border) = crate::core::resolve_badge(*variant, theme);
                let bh = bounds.bottom().saturating_sub(bounds.top());
                let pill = (bh / 2).clamp(4, 24) as u8;
                if let Some(border) = border {
                    scene.rounded_rect(bounds, clip, pill, border);
                    scene.rounded_rect(bounds.inset(1), clip, pill.saturating_sub(1), fill);
                } else {
                    scene.rounded_rect(bounds, clip, pill, fill);
                }
                style.color = ink;
                let lh = style.line_height();
                let top = bounds.top().saturating_add((bh - lh) / 2);
                let bw = bounds.right().saturating_sub(bounds.left());
                let inner = Rect::new(
                    bounds.left().saturating_add(4),
                    top,
                    bw.saturating_sub(8).max(1),
                    lh.max(1),
                );
                self.append_centered(scene, &node.leaf.text, style, inner, clip)?;
            }
            Visual::Separator => scene.rect(bounds, clip, colors.border_subtle),
        }
        Ok(())
    }

    /// Paint a crisp anti-aliased vector icon centered inside `mark`, scaled to the active DPI.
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
    }
}
