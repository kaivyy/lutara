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
    ) -> io::Result<()> {
        let bounds = node.bounds;
        let theme = node.leaf.theme;
        let colors = theme.colors;
        let mut style = node.leaf.text_style;
        match visual {
            Visual::Region(role) => {
                if *role == super::Role::Toast {
                    scene.rounded_rect(bounds, clip, theme.button_radius, colors.secondary);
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
                let track = Rect::new(bounds.left(), bounds.bottom().saturating_sub(8), width, 8);
                scene.rounded_rect(track, clip, 4, colors.border);
                scene.rounded_rect(
                    Rect::new(track.left(), track.top(), filled, 8),
                    clip,
                    4,
                    colors.primary,
                );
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
                        scene.rounded_rect(mark, clip, theme.button_radius, colors.secondary);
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
                ancestor,
                ..
            } => {
                let radius = theme.button_radius.saturating_mul(2);
                if *elevation > 0
                    && let Some(outer) = ancestor
                {
                    let offset = i32::from(*elevation) / 3;
                    let shadow = crate::core::rect_from_edges(
                        bounds.left(),
                        bounds.top().saturating_add(offset),
                        bounds.right(),
                        bounds.bottom().saturating_add(offset),
                    );
                    scene.shadow(
                        shadow,
                        *outer,
                        radius,
                        *elevation,
                        crate::Color(0, 0, 0, 64),
                    );
                }
                if let Some(fill) = fill {
                    use super::visual::Fill;
                    match fill {
                        Fill::Gradient(g) => scene.gradient(bounds, clip, radius, *g),
                        Fill::Ramp(g) => scene.multi_gradient(bounds, clip, radius, g.clone()),
                        Fill::Frosted => scene.backdrop(
                            bounds,
                            clip,
                            radius,
                            crate::BackdropBlur::new(12)
                                .tint(colors.background.opacity(172))
                                .saturation(115),
                        ),
                        Fill::Blur(b) => scene.backdrop(bounds, clip, radius, *b),
                        Fill::Liquid(g) => scene.liquid_glass(bounds, clip, radius, *g),
                    }
                    return Ok(());
                }
                scene.rounded_rect(bounds, clip, radius, colors.border);
                scene.rounded_rect(
                    bounds.inset(1),
                    clip,
                    radius.saturating_sub(1),
                    colors.background,
                );
            }
            Visual::Badge { accent, .. } => {
                let (fill, ink) = if *accent {
                    (colors.primary, colors.on_primary)
                } else {
                    (colors.secondary, colors.foreground)
                };
                scene.rounded_rect(bounds, clip, theme.button_radius.min(6), fill);
                style.color = ink;
                self.append_centered(scene, &node.leaf.text, style, bounds.inset(2), clip)?;
            }
            Visual::Separator => scene.rect(bounds, clip, colors.border),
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
