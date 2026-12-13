//! Component appearance to shared scene commands.
use std::{io, sync::Arc};

use super::choice_paint::ChoicePaint;
use super::components::{Appearance, ButtonAppearance, CHECKBOX_SIZE};
use super::layout::Node;
use super::text_input::Field;
use super::{Slider, SliderState};
use crate::core::{
    ButtonStyleExt, Interaction, RectExt, SceneExt, TextStyleExt, interaction_fill, scene_paint,
    scene_push_motion,
};
use crate::{Rect, Scene, TextEngine, Ui};

impl TextEngine {
    /// Append the committed UI's paint commands in layout order.
    pub fn append_ui(&mut self, scene: &mut Scene, ui: &Ui) -> io::Result<()> {
        for (index, node) in ui.layout.nodes.iter().enumerate() {
            let colors = node.leaf.theme.colors;
            for open in &ui.open {
                if index == open.first {
                    if open.owner.role == super::Role::Dialog
                        && let Some(view) = ui.layout.groups[0].geometry.visible_bounds
                    {
                        scene.rect(view, view, crate::Color(0, 0, 0, 82));
                    }
                    let b = open.panel;
                    scene.rounded_rect(b, b, 10, colors.border);
                    scene.rounded_rect(b.inset(1), b, 9, colors.background);
                    if open.max_scroll > 0 {
                        let inner = b.inset(5);
                        let track_h = inner.bottom().saturating_sub(inner.top()).max(1);
                        let full_h = track_h.saturating_add(open.max_scroll);
                        let thumb_h = ((i64::from(track_h) * i64::from(track_h))
                            / i64::from(full_h))
                        .clamp(20, i64::from(track_h)) as i32;
                        let travel = track_h.saturating_sub(thumb_h);
                        let thumb_y = inner.top().saturating_add(
                            ((i64::from(open.scroll) * i64::from(travel))
                                / i64::from(open.max_scroll)) as i32,
                        );
                        let thumb = Rect::new(inner.right().saturating_sub(5), thumb_y, 4, thumb_h);
                        scene.rounded_rect(thumb, b, 2, colors.muted);
                    }
                }
            }
            let Some(clip) = node.visible else { continue };
            let state = ui.interaction(node.leaf.id);
            let mut style = node.leaf.text_style;
            let content = match &node.leaf.appearance {
                Appearance::Overlay(spec) => {
                    let b = node.bounds;
                    let ink = if state.focused {
                        colors.focus
                    } else {
                        colors.border
                    };
                    scene.rounded_rect(b, clip, 8, ink);
                    scene.rounded_rect(
                        b.inset(if state.focused { 2 } else { 1 }),
                        clip,
                        7,
                        if state.hovered || state.pressed || node.leaf.disabled {
                            colors.secondary
                        } else {
                            colors.background
                        },
                    );
                    let mut text = b.inset(8);
                    if node.leaf.disabled {
                        style.color = colors.muted;
                    }
                    if spec.role == super::Role::Select {
                        let current = spec.current().map_or("Choose", |i| i.text.as_str());
                        let mut value = style;
                        value.color = if node.leaf.disabled {
                            colors.muted
                        } else {
                            colors.primary
                        };
                        text.set_right(
                            self.append_readout(scene, current, value, text, clip)?
                                .saturating_sub(8),
                        );
                    }
                    text
                }
                Appearance::Entry(selected) => {
                    if *selected {
                        style.color = colors.primary
                    }
                    if node.leaf.disabled && node.leaf.id.option.is_some() {
                        style.color = colors.muted;
                    }
                    if state.focused || state.hovered {
                        scene.rounded_rect(
                            node.bounds,
                            clip,
                            5,
                            if state.focused {
                                colors.primary
                            } else {
                                colors.secondary
                            },
                        );
                        if state.focused {
                            style.color = colors.on_primary
                        }
                    }
                    node.bounds.inset(6)
                }
                Appearance::Scroll(scroll, header_h) => {
                    if !node.leaf.disabled && scroll.extent > scroll.viewport {
                        let colors = node.leaf.theme.colors;
                        let viewport = node
                            .bounds
                            .with_top(node.bounds.top().saturating_add(*header_h));
                        let thumb = scroll.thumb(viewport);
                        scene.rounded_rect(
                            thumb,
                            clip,
                            3,
                            if state.focused {
                                colors.focus
                            } else {
                                colors.muted
                            },
                        );
                    }
                    continue;
                }
                Appearance::Item { selected } => {
                    if state.focused {
                        scene.rounded_rect(node.bounds, clip, 6, colors.focus);
                        scene.rounded_rect(node.bounds.inset(2), clip, 4, colors.secondary);
                    } else if *selected == Some(true) {
                        scene.rounded_rect(node.bounds, clip, 6, colors.border);
                        scene.rounded_rect(node.bounds.inset(1), clip, 5, colors.secondary);
                    } else if state.hovered || state.pressed {
                        scene.rounded_rect(node.bounds, clip, 6, colors.secondary);
                    }
                    continue;
                }
                Appearance::Split(_) => {
                    let mut handle = node.bounds;
                    handle.set_left(handle.left() + 4);
                    handle.set_right(handle.right() - 4);
                    let colors = node.leaf.theme.colors;
                    scene.rounded_rect(
                        handle,
                        clip,
                        2,
                        if state.focused {
                            colors.focus
                        } else {
                            colors.border
                        },
                    );
                    continue;
                }
                Appearance::Visual(super::visual::Visual::Spinner(_)) => {
                    let b = node.bounds;
                    let cy = super::motion::spinner_bounds(node).top().saturating_add(10);
                    let dots = [
                        (0, -8),
                        (6, -6),
                        (8, 0),
                        (6, 6),
                        (0, 8),
                        (-6, 6),
                        (-8, 0),
                        (-6, -6),
                    ];
                    for (i, (x, y)) in dots.into_iter().enumerate() {
                        let mark = Rect::new(
                            b.left().saturating_add(8 + x),
                            cy.saturating_add(y - 2),
                            4,
                            4,
                        );
                        if mark.intersect(clip).is_some() {
                            scene_push_motion(
                                scene,
                                index,
                                scene_paint(scene).len(),
                                Some(i as u8),
                            );
                            scene.rounded_rect(mark, clip, 2, ui.dot(node, i as u8));
                        }
                    }
                    b.with_left(b.left().saturating_add(28))
                }
                Appearance::Visual(visual) => {
                    self.paint_visual(scene, node, clip, visual)?;
                    if matches!(
                        visual,
                        super::visual::Visual::Card {
                            accents: Some(_),
                            ..
                        }
                    ) {
                        ui.paint_accents(scene, index);
                    }
                    continue;
                }
                Appearance::Slider {
                    state: range,
                    accent,
                } => {
                    let colors = node.leaf.theme.colors;
                    let ink = if node.leaf.disabled {
                        style.color = colors.muted;
                        colors.muted
                    } else {
                        accent.unwrap_or(colors.primary)
                    };
                    paint_slider(scene, node, clip, state, *range, ink);
                    let mut caption = node.bounds;
                    caption.set_bottom(caption.top().saturating_add(style.line_height()));
                    let mut value_style = style;
                    value_style.color = ink;
                    let x = self.append_readout(
                        scene,
                        &range.value.to_string(),
                        value_style,
                        caption,
                        clip,
                    )?;
                    caption.set_right(x.saturating_sub(i32::from(node.leaf.theme.spacing.gap)));
                    caption
                }
                Appearance::Button(ButtonAppearance::Explicit { fill, focus }, _) => {
                    let (fill, focus) = if node.leaf.disabled {
                        let colors = node.leaf.theme.colors;
                        style.color = colors.muted;
                        (colors.secondary, colors.focus)
                    } else {
                        (*fill, *focus)
                    };
                    if state.focused {
                        scene.rect(node.bounds, clip, focus);
                        scene.rect(node.bounds.inset(2), clip, fill);
                    } else {
                        scene.rect(node.bounds, clip, fill);
                    }
                    node.bounds.inset(10)
                }
                Appearance::Button(
                    ButtonAppearance::Themed {
                        variant,
                        style: local,
                    },
                    active,
                ) => {
                    let theme = node.leaf.theme;
                    let paint = local.resolve(theme, *variant, node.leaf.disabled, state);
                    style.color = paint.foreground;
                    let mut bounds = node.bounds;
                    let mut radius = paint.radius;
                    if state.focused {
                        scene.rounded_rect(bounds, clip, radius, paint.focus);
                        bounds = bounds.inset(2);
                        radius = radius.saturating_sub(2);
                    }
                    if let Some(border) = paint.border {
                        scene.rounded_rect(bounds, clip, radius, border);
                        bounds = bounds.inset(1);
                        radius = radius.saturating_sub(1);
                    }
                    if ui.motion.transitions && bounds.intersect(clip).is_some() {
                        scene_push_motion(scene, index, scene_paint(scene).len(), None);
                    }
                    scene.rounded_rect(bounds, clip, radius, ui.button_fill(node, paint.fill));
                    let [l, t, r, b] = node.bounds.edges();
                    if node.leaf.id.role == super::Role::Collapsible {
                        let x = r.saturating_sub(20);
                        let y = t.saturating_add(b.saturating_sub(t) / 2);
                        scene.rect(Rect::new(x.saturating_sub(5), y, 11, 2), clip, style.color);
                        if !active {
                            scene.rect(Rect::new(x, y.saturating_sub(5), 2, 11), clip, style.color);
                        }
                    }
                    let x = i32::from(theme.spacing.button_x).saturating_add(l);
                    let y = i32::from(theme.spacing.button_y).saturating_add(t);
                    Rect::new(
                        x,
                        y,
                        r.saturating_sub(if node.leaf.id.role == super::Role::Collapsible {
                            24
                        } else {
                            0
                        })
                        .saturating_sub(x)
                        .saturating_sub(i32::from(theme.spacing.button_x)),
                        b.saturating_sub(y)
                            .saturating_sub(i32::from(theme.spacing.button_y)),
                    )
                }
                Appearance::Checkbox { checked, accent } => {
                    let theme = node.leaf.theme;
                    if node.leaf.disabled {
                        style.color = theme.colors.muted;
                    }
                    self.paint_checkbox(scene, node, clip, theme, state, *checked, *accent);
                    let [left, top, right, bottom] = node.bounds.edges();
                    let x = left.saturating_add(CHECKBOX_SIZE + 3 + i32::from(theme.spacing.gap));
                    let y = top.saturating_add(
                        (bottom.saturating_sub(top) - i32::from(style.size.max(1)) - 8) / 2,
                    );
                    Rect::new(x, y, right.saturating_sub(x), bottom.saturating_sub(y))
                }
                Appearance::Label { wrap: false } => node.bounds,
                Appearance::Label { wrap: true } => {
                    self.document(
                        scene,
                        &node.leaf.text,
                        style,
                        node.bounds,
                        clip,
                        None,
                        None,
                        0,
                        0..0,
                        0..0,
                        true,
                    )?;
                    continue;
                }
                Appearance::RadioCaption { .. } => {
                    if node.leaf.disabled {
                        style.color = node.leaf.theme.colors.muted;
                    }
                    node.bounds
                }
                Appearance::RadioOption { accent } => {
                    let paint = ChoicePaint {
                        bounds: node.bounds,
                        clip,
                        theme: node.leaf.theme,
                        state,
                        disabled: node.leaf.disabled,
                    };
                    if paint.disabled {
                        style.color = paint.theme.colors.muted;
                    }
                    let selected = ui.layout.radio_selected(node.group) == Some(node.leaf.id.key());
                    paint.radio(scene, style.line_height(), selected, *accent)
                }
                Appearance::Switch { on, accent } => {
                    let paint = ChoicePaint {
                        bounds: node.bounds,
                        clip,
                        theme: node.leaf.theme,
                        state,
                        disabled: node.leaf.disabled,
                    };
                    if paint.disabled {
                        style.color = paint.theme.colors.muted;
                    }
                    paint.switch(scene, style.line_height(), *on, *accent)
                }
                Appearance::TextInput(field) => {
                    self.paint_text_input(
                        scene,
                        node,
                        clip,
                        field,
                        state.focused.then_some(ui.editor.caret),
                        ui,
                    )?;
                    continue;
                }
            };
            self.append_text(scene, &node.leaf.text, style, content, clip)?;
        }
        Ok(())
    }

    fn paint_text_input(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        clip: Rect,
        field: &Field,
        caret: Option<usize>,
        ui: &Ui,
    ) -> io::Result<()> {
        let theme = node.leaf.theme;
        let colors = theme.colors;
        let frame = Field::frame(node.bounds, node.leaf.text_style);
        let label_bounds = Rect::new(
            node.bounds.left(),
            node.bounds.top(),
            node.bounds.right().saturating_sub(node.bounds.left()),
            frame.top().saturating_sub(node.bounds.top()),
        );
        let mut style = node.leaf.text_style;
        if node.leaf.disabled {
            style.color = colors.muted;
        }
        self.append_text(scene, &node.leaf.text, style, label_bounds, clip)?;
        let radius = theme.button_radius.min(12);
        let focus = field.focus_color.unwrap_or(colors.focus);
        let border = if caret.is_some() {
            focus
        } else {
            colors.border
        };
        let inset = if caret.is_some() { 2 } else { 1 };
        scene.rounded_rect(frame, clip, radius, border);
        let fill = if node.leaf.disabled {
            colors.secondary
        } else {
            colors.background
        };
        scene.rounded_rect(
            frame.inset(inset),
            clip,
            radius.saturating_sub(inset as u8),
            fill,
        );
        let content = Field::content(node.bounds, style);
        let mut value = field.display();
        let mut cursor = caret;
        let mut selection = ui.selection();
        let mut preedit_range = 0..0;
        if caret.is_none() {
            selection = 0..0;
        }
        if node.leaf.id.role == super::Role::PasswordInput {
            use unicode_segmentation::UnicodeSegmentation;
            let masked = |i| field.value[..i].graphemes(true).count();
            cursor = caret.map(masked);
            selection = masked(selection.start)..masked(selection.end);
        } else if let Some(offset) = caret
            && !ui.editor.preedit.is_empty()
        {
            value.to_mut().insert_str(offset, &ui.editor.preedit);
            let end = offset + ui.editor.preedit.len();
            preedit_range = offset..end;
            if let Some((a, b)) = ui.editor.preedit_cursor {
                selection = (offset + a)..(offset + b);
                cursor = Some(offset + b);
            } else {
                selection = offset..end;
                cursor = Some(end);
            }
        }
        let is_area = matches!(field.kind, super::forms::Kind::Area(_));
        if is_area || !selection.is_empty() || !preedit_range.is_empty() {
            let caret_xy = if preedit_range.is_empty() {
                caret.and_then(|c| field.caret_stop(c, ui.editor.affinity).map(|s| (s.x, s.y)))
            } else {
                None
            };
            let scroll_y = if is_area && caret.is_some() {
                ui.editor.scroll_y
            } else {
                0
            };
            return self.document(
                scene,
                &value,
                style,
                content,
                clip,
                cursor.map(|i| (i, focus)),
                caret_xy,
                scroll_y,
                selection,
                preedit_range,
                is_area,
            );
        }
        let value = if value.is_empty() {
            style.color = colors.muted;
            field.placeholder.as_str()
        } else {
            &value
        };
        self.append_field(
            scene,
            value,
            style,
            content,
            clip,
            cursor.map(|offset| (offset, focus)),
        )
    }

    fn paint_checkbox(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        clip: Rect,
        theme: crate::Theme,
        state: Interaction,
        checked: bool,
        accent: Option<(crate::Color, crate::Color)>,
    ) {
        let [left, top, _, bottom] = node.bounds.edges();
        let y = top.saturating_add((bottom.saturating_sub(top) - CHECKBOX_SIZE) / 2);
        let box_bounds = Rect::new(left.saturating_add(3), y, CHECKBOX_SIZE, CHECKBOX_SIZE);
        let colors = theme.colors;
        let radius = (theme.button_radius / 2).clamp(2, 6);
        if state.focused {
            scene.rounded_rect(box_bounds.inset(-3), clip, radius + 3, colors.focus);
            scene.rounded_rect(box_bounds.inset(-1), clip, radius + 1, colors.background);
        }
        if checked {
            let (fill, ink) = if node.leaf.disabled {
                (colors.muted, colors.background)
            } else {
                accent.unwrap_or((colors.primary, colors.on_primary))
            };
            scene.rounded_rect(box_bounds, clip, radius, interaction_fill(fill, ink, state));
            let mark_bounds = box_bounds.inset(3);
            if mark_bounds.intersect(clip).is_some() {
                let mark = self.checkmark.get_or_insert_with(checkmark_mask);
                scene.mask(mark_bounds, clip, ink, Arc::clone(mark));
            }
        } else {
            let (border, fill) = if node.leaf.disabled {
                (colors.border, colors.secondary)
            } else {
                let fill = if state.pressed {
                    colors.border
                } else if state.hovered {
                    colors.secondary
                } else {
                    colors.background
                };
                (colors.muted, fill)
            };
            scene.rounded_rect(box_bounds, clip, radius, border);
            scene.rounded_rect(box_bounds.inset(1), clip, radius - 1, fill);
        }
    }
}

fn paint_slider(
    scene: &mut Scene,
    node: &Node,
    clip: Rect,
    interaction: Interaction,
    state: SliderState,
    ink: crate::Color,
) {
    let colors = node.leaf.theme.colors;
    let (start, width) = Slider::track(node.bounds);
    let y = node
        .bounds
        .bottom()
        .saturating_sub(Slider::TRACK_HEIGHT / 2);
    let x = state.thumb(node.bounds);
    let track = Rect::new(start, y.saturating_sub(3), width, 6);
    scene.rounded_rect(track, clip, 3, colors.border);
    scene.rounded_rect(track.with_right(x), clip, 3, ink);
    let radius = Slider::RADIUS;
    let thumb = Rect::new(
        x.saturating_sub(radius),
        y.saturating_sub(radius),
        2 * radius,
        2 * radius,
    );
    let r = radius as u8;
    if interaction.focused {
        scene.rounded_rect(thumb.inset(-4), clip, r + 4, colors.focus);
        scene.rounded_rect(thumb.inset(-2), clip, r + 2, colors.background);
    }
    scene.rounded_rect(thumb, clip, r, ink);
    let center = if node.leaf.disabled {
        colors.secondary
    } else if interaction.pressed {
        ink
    } else {
        interaction_fill(colors.background, ink, interaction)
    };
    scene.rounded_rect(thumb.inset(2), clip, r - 2, center);
}

// Rasterize the union of two short round-ended strokes once per owner.
fn checkmark_mask() -> Arc<[u8]> {
    let hit = |x: f32, y: f32, (ax, ay): (f32, f32), (bx, by): (f32, f32)| {
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        (x - ax - t * dx).powi(2) + (y - ay - t * dy).powi(2) <= 1.0
    };
    let mut coverage = [0; 12 * 12];
    for y in 0..12 {
        for x in 0..12 {
            let mut hits = 0_u16;
            for row in 0..4 {
                for col in 0..4 {
                    let px = x as f32 + (col as f32 + 0.5) / 4.0;
                    let py = y as f32 + (row as f32 + 0.5) / 4.0;
                    if hit(px, py, (2.0, 6.0), (5.0, 9.0)) || hit(px, py, (5.0, 9.0), (10.0, 3.0)) {
                        hits += 1;
                    }
                }
            }
            coverage[y * 12 + x] = ((hits * 255 + 8) / 16) as u8;
        }
    }
    coverage.into()
}
