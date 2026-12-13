use super::{Avatar, IconKind, layout::Node, visual::Visual};
use crate::core::{RectExt, TextStyleExt};
use crate::{Rect, Scene, TextEngine};
use std::io;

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
                let height = bounds.bottom().saturating_sub(bounds.top());
                let top = bounds.top().saturating_add((height - side) / 2);
                let mark = Rect::new(bounds.left(), top, side, side);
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
                    Visual::Icon(kind) => paint_icon(scene, mark, clip, *kind, colors.muted),
                    _ => unreachable!(),
                }
                let mut line = bounds;
                line.set_left(mark.right().saturating_add(i32::from(theme.spacing.gap)));
                line.set_top(
                    bounds
                        .top()
                        .saturating_add((height - style.line_height()) / 2),
                );
                self.append_text(scene, &node.leaf.text, style, line, clip)?;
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
                let pill = ((bounds.bottom().saturating_sub(bounds.top())) / 2).clamp(4, 24) as u8;
                if let Some(border) = border {
                    scene.rounded_rect(bounds, clip, pill, border);
                    scene.rounded_rect(bounds.inset(1), clip, pill.saturating_sub(1), fill);
                } else {
                    scene.rounded_rect(bounds, clip, pill, fill);
                }
                style.color = ink;
                self.append_centered(scene, &node.leaf.text, style, bounds.inset(2), clip)?;
            }
            Visual::Separator => scene.rect(bounds, clip, colors.border_subtle),
        }
        Ok(())
    }
}

fn paint_icon(scene: &mut Scene, mark: Rect, clip: Rect, kind: IconKind, ink: crate::Color) {
    let mut tile = |x, y, w, h| {
        scene.rounded_rect(
            Rect::new(
                mark.left().saturating_add(x),
                mark.top().saturating_add(y),
                w,
                h,
            ),
            clip,
            2,
            ink,
        )
    };
    match kind {
        IconKind::Grid => {
            for y in [1, 10] {
                for x in [1, 10] {
                    tile(x, y, 7, 7);
                }
            }
        }
        IconKind::Folder => {
            tile(0, 2, 8, 6);
            tile(0, 5, 18, 11);
        }
    }
}
