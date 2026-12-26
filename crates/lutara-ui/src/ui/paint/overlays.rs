//! Component appearance to shared scene commands.
use std::{io, sync::Arc};

use super::super::components::CHECKBOX_SIZE;
use super::super::layout::Node;
use super::super::text_input::Field;
use crate::core::{ButtonStyleExt, Interaction, RectExt, TextStyleExt, interaction_fill};
use crate::{IconMotion, IconSource, IconStyle, Rect, Scene, TextEngine, TextStyle, Ui};

use super::{paint_mark, paint_mark_partial};

impl TextEngine {
    #[inline(never)]
    pub(super) fn paint_exiting_overlays(&self, scene: &mut Scene, ui: &Ui) {
        for exit in &ui.motion.exiting_overlays {
            let alpha = exit.alpha();
            if alpha <= 0.01 {
                continue;
            }
            let fade = (alpha * 255.0).round() as u8;
            if exit.is_dialog
                && let Some(view) = exit.view
            {
                scene.rect(view, view, crate::Color(10, 12, 16, 110).opacity(fade));
            }
            let shrink = ((1.0 - alpha) * 4.0).round() as i32;
            let drift = ((1.0 - alpha) * 4.0).round() as i32;
            let base = if shrink > 0 {
                exit.panel.inset(shrink)
            } else {
                exit.panel
            };
            let b = Rect::new(
                base.left(),
                base.top().saturating_add(drift),
                base.right().saturating_sub(base.left()).max(2),
                base.bottom().saturating_sub(base.top()).max(2),
            );
            let radius = exit.surface.radius.unwrap_or(exit.theme_radius);
            let bw = exit.surface.border_width.unwrap_or(1).clamp(1, 6);
            let shadow_blur = exit.surface.shadow.unwrap_or(14);
            if shadow_blur > 0
                && let Some(outer) = exit.view
            {
                let amb_a = if exit.colors.is_light() { 26 } else { 72 };
                let drop = crate::core::rect_from_edges(
                    b.left(),
                    b.top().saturating_add(4),
                    b.right(),
                    b.bottom().saturating_add(4),
                );
                scene.shadow(
                    drop,
                    outer,
                    radius,
                    shadow_blur,
                    crate::Color(0, 0, 0, amb_a).opacity(fade),
                );
            }
            let border = exit.surface.border.unwrap_or(exit.colors.border_subtle);
            let fill = exit.surface.fill.unwrap_or(exit.colors.surface_elevated);
            scene.rounded_rect(b, b, radius, border.opacity(fade));
            scene.rounded_rect(
                b.inset(i32::from(bw)),
                b,
                radius.saturating_sub(bw),
                fill.opacity(fade),
            );
        }
    }

    #[inline(never)]
    pub(super) fn paint_open_overlays(
        &self,
        scene: &mut Scene,
        ui: &Ui,
        node: &Node,
        index: usize,
    ) {
        let colors = node.leaf.theme.colors;
        for open in &ui.open {
            if index == open.first {
                let alpha = ui.overlay_alpha(open.owner);
                let fade = (alpha * 255.0).round() as u8;
                let view = ui.layout.groups[0].geometry.visible_bounds;
                if open.owner.role == super::super::Role::Dialog
                    && let Some(view) = view
                {
                    scene.rect(view, view, crate::Color(10, 12, 16, 110).opacity(fade));
                }
                let expand_inset = if alpha < 0.999 {
                    ((1.0 - alpha) * 3.0).round() as i32
                } else {
                    0
                };
                let offset_y = ui.overlay_offset_y(open);
                let mut b = if expand_inset > 0 {
                    open.panel.inset(expand_inset)
                } else {
                    open.panel
                };
                if offset_y != 0 {
                    b = Rect::new(
                        b.left(),
                        b.top().saturating_add(offset_y),
                        b.right().saturating_sub(b.left()),
                        b.bottom().saturating_sub(b.top()),
                    );
                }
                let radius = open
                    .surface
                    .radius
                    .unwrap_or(node.leaf.theme.overlay_radius);
                let shadow_blur = open.surface.shadow.unwrap_or(14);
                if shadow_blur > 0
                    && let Some(outer) = view
                {
                    if open.surface.shadow_color.is_none() && open.surface.shadow_offset.is_none() {
                        // Dual contact + ambient shadow for crisp floating overlay depth.
                        let amb_drop = crate::core::rect_from_edges(
                            b.left(),
                            b.top().saturating_add(6),
                            b.right(),
                            b.bottom().saturating_add(6),
                        );
                        let amb_a = if colors.is_light() { 30 } else { 84 };
                        scene.shadow(
                            amb_drop,
                            outer,
                            radius,
                            shadow_blur,
                            crate::Color(0, 0, 0, amb_a).opacity(fade),
                        );
                        let con_drop = crate::core::rect_from_edges(
                            b.left(),
                            b.top().saturating_add(2),
                            b.right(),
                            b.bottom().saturating_add(2),
                        );
                        let con_a = if colors.is_light() { 18 } else { 52 };
                        scene.shadow(
                            con_drop,
                            outer,
                            radius,
                            (shadow_blur / 3).clamp(2, 6),
                            crate::Color(0, 0, 0, con_a).opacity(fade),
                        );
                    } else {
                        let (dx, dy) = open
                            .surface
                            .shadow_offset
                            .map_or((0, 4), |(x, y)| (i32::from(x), i32::from(y)));
                        let drop = crate::core::rect_from_edges(
                            b.left().saturating_add(dx),
                            b.top().saturating_add(dy),
                            b.right().saturating_add(dx),
                            b.bottom().saturating_add(dy),
                        );
                        let scol = open.surface.shadow_color.unwrap_or_else(|| {
                            let sa = if colors.is_light() { 44 } else { 112 };
                            crate::Color(0, 0, 0, sa)
                        });
                        scene.shadow(drop, outer, radius, shadow_blur, scol.opacity(fade));
                    }
                }
                let bw = open.surface.border_width.unwrap_or(1).clamp(1, 6);
                if let Some(glass) = open.surface.glass {
                    scene.liquid_glass(b, b, radius, glass);
                    if let Some(border) = open.surface.border {
                        scene.rounded_border(b, b, radius, bw, border.opacity(fade));
                    }
                } else if let Some(blur) = open.surface.blur {
                    scene.backdrop(b, b, radius, blur);
                    if let Some(border) = open.surface.border {
                        scene.rounded_border(b, b, radius, bw, border.opacity(fade));
                    }
                } else {
                    let border = open.surface.border.unwrap_or(colors.border_subtle);
                    let fill = open.surface.fill.unwrap_or(colors.surface_elevated);
                    let inner = b.inset(i32::from(bw));
                    scene.rounded_rect(b, b, radius, border.opacity(fade));
                    scene.rounded_rect(inner, b, radius.saturating_sub(bw), fill.opacity(fade));
                    if !colors.is_light() {
                        let inset_x = i32::from(radius.saturating_sub(bw).max(2));
                        let rw = inner
                            .right()
                            .saturating_sub(inner.left())
                            .saturating_sub(inset_x * 2);
                        if rw > 4 {
                            scene.rect(
                                Rect::new(inner.left().saturating_add(inset_x), inner.top(), rw, 1),
                                b,
                                colors.highlight().opacity(fade),
                            );
                        }
                    }
                }
                if open.max_scroll > 0 {
                    let inner = b.inset(5);
                    let track_h = inner.bottom().saturating_sub(inner.top()).max(1);
                    let full_h = track_h.saturating_add(open.max_scroll);
                    let thumb_h = ((i64::from(track_h) * i64::from(track_h)) / i64::from(full_h))
                        .clamp(20.min(i64::from(track_h)), i64::from(track_h))
                        as i32;
                    let travel = track_h.saturating_sub(thumb_h);
                    let thumb_y = inner.top().saturating_add(
                        ((i64::from(open.scroll) * i64::from(travel)) / i64::from(open.max_scroll))
                            as i32,
                    );
                    let thumb = Rect::new(inner.right().saturating_sub(5), thumb_y, 4, thumb_h);
                    scene.rounded_rect(thumb, b, 2, colors.muted);
                }
            }
        }
    }

    #[inline(never)]
    pub(super) fn paint_overlay_node(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        clip: Rect,
        spec: &super::super::overlay::Spec,
        state: Interaction,
        style: &mut TextStyle,
    ) -> io::Result<Rect> {
        let colors = node.leaf.theme.colors;
        let b = node.bounds;
        let radius = node.leaf.theme.button_radius;
        let ink = if state.focused {
            colors.focus
        } else if node.leaf.disabled {
            colors.border_subtle
        } else if state.hovered {
            colors.border.mix(colors.foreground, 72)
        } else {
            colors.border
        };
        let inset = if state.focused { 2 } else { 1 };
        scene.rounded_rect(b, clip, radius, ink);
        scene.rounded_rect(
            b.inset(inset),
            clip,
            radius.saturating_sub(inset as u8),
            if node.leaf.disabled {
                colors.secondary
            } else if state.hovered || state.pressed {
                interaction_fill(colors.input_surface(), colors.foreground, state)
            } else {
                colors.input_surface()
            },
        );
        let bh = b.bottom().saturating_sub(b.top());
        let lh = style.line_height();
        let ty = b.top().saturating_add((bh - lh) / 2);
        let mut text = Rect::new(
            b.left().saturating_add(10),
            ty,
            b.right().saturating_sub(b.left()).saturating_sub(20).max(1),
            lh.max(1),
        );
        if node.leaf.disabled {
            style.color = colors.muted;
        }
        if matches!(
            spec.role,
            super::super::Role::Select | super::super::Role::Dropdown
        ) && !spec.hide_chevron
        {
            let side = 14;
            let cy = b.top().saturating_add((bh - side) / 2);
            let mark = Rect::new(b.right().saturating_sub(side + 8), cy, side, side);
            if mark.intersect(clip).is_some() {
                self.paint_icon(
                    scene,
                    mark,
                    clip,
                    crate::IconKind::ChevronDown,
                    colors.muted,
                );
            }
            text.set_right(mark.left().saturating_sub(6));
        }
        if spec.role == super::super::Role::Select {
            let current = spec.current().map_or("Choose", |i| i.text.as_str());
            let mut value = *style;
            value.color = if node.leaf.disabled {
                colors.muted
            } else {
                colors.accent_ink()
            };
            text.set_right(
                self.append_readout(scene, current, value, text, clip)?
                    .saturating_sub(8),
            );
        }
        Ok(text)
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_entry_node(
        &self,
        scene: &mut Scene,
        ui: &Ui,
        node: &Node,
        index: usize,
        clip: Rect,
        selected: bool,
        state: Interaction,
        style: &mut TextStyle,
        centered: &mut bool,
    ) -> Rect {
        let colors = node.leaf.theme.colors;
        let overlay_fade = ui.overlay_alpha_for_node(index);
        let fade_u8 = overlay_fade.map(|a| (a * 255.0).round() as u8);
        let offset_y = ui
            .overlay_at(index)
            .map_or(0, |open| ui.overlay_offset_y(&open));
        let entry_bounds = if offset_y != 0 {
            let [l, t, r, b] = node.bounds.edges();
            Rect::new(l, t.saturating_add(offset_y), r - l, b - t)
        } else {
            node.bounds
        };
        if selected {
            style.color = colors.accent_ink();
        }
        if node.leaf.disabled && node.leaf.id.option.is_some() {
            style.color = colors.muted;
        }
        if let Some(open) = ui.open.iter().find(|o| {
            o.owner.role == super::super::Role::Dialog
                && index >= o.items_first
                && node.leaf.id.role == super::super::Role::MenuItem
                && node.leaf.id.key == o.owner.key
                && node.leaf.id.scope == o.owner.scope
        }) {
            let primary = index == open.items_first;
            let variant = if primary {
                crate::ButtonVariant::Primary
            } else {
                crate::ButtonVariant::Secondary
            };
            let paint = crate::ButtonStyle::default().resolve(
                node.leaf.theme,
                variant,
                node.leaf.disabled,
                state,
            );
            style.color = paint.foreground;
            let button = entry_bounds.inset(2);
            if state.focused {
                let fcol = fade_u8.map_or(paint.focus, |f| paint.focus.opacity(f));
                scene.rounded_rect(entry_bounds, clip, paint.radius.saturating_add(2), fcol);
            }
            let bfill = fade_u8.map_or(paint.fill, |f| paint.fill.opacity(f));
            scene.rounded_rect(button, clip, paint.radius, bfill);
            *centered = true;
        } else if state.focused || state.hovered {
            let base = if state.focused {
                colors.primary
            } else {
                colors.secondary
            };
            let hfill = fade_u8.map_or(base, |f| base.opacity(f));
            scene.rounded_rect(entry_bounds, clip, 6, hfill);
            if state.focused {
                style.color = colors.on_primary;
            }
        }
        if let Some(f) = fade_u8 {
            style.color = style.color.opacity(f);
        }
        let [l, t, r, b] = entry_bounds.edges();
        let lh = style.line_height();
        let ty = t.saturating_add((b.saturating_sub(t) - lh) / 2);
        Rect::new(
            l.saturating_add(8),
            ty,
            r.saturating_sub(l).saturating_sub(16).max(1),
            lh.max(1),
        )
    }

    #[inline(never)]
    pub(super) fn paint_custom_node(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        clip: Rect,
        custom: &super::super::custom::CustomNode,
        state: Interaction,
    ) -> io::Result<()> {
        let colors = node.leaf.theme.colors;
        if let Some(painter) = &custom.painter {
            let mut ctx = super::super::CustomPaint {
                scene,
                text: self,
                bounds: node.bounds,
                clip,
                theme: node.leaf.theme,
                state,
                disabled: node.leaf.disabled,
                selected: custom.selected,
                checked: custom.checked,
                label: &node.leaf.text,
                value: if custom.sensitive {
                    None
                } else {
                    custom.value.as_deref()
                },
                surface: custom.surface,
            };
            painter(&mut ctx)?;
        } else if custom.surface.fill.is_some() || custom.surface.border.is_some() {
            let b = node.bounds;
            let r = custom
                .surface
                .radius
                .unwrap_or(node.leaf.theme.button_radius);
            if let Some(elev) = custom.surface.elevation.filter(|&e| e > 0) {
                let drop = crate::core::rect_from_edges(
                    b.left(),
                    b.top().saturating_add(1),
                    b.right(),
                    b.bottom().saturating_add(1),
                );
                scene.shadow(drop, clip, r, elev, crate::Color(0, 0, 0, 48));
            }
            if state.focused {
                scene.rounded_rect(b, clip, r, custom.surface.focus.unwrap_or(colors.focus));
            }
            let inner = if state.focused { b.inset(2) } else { b };
            let ir = if state.focused {
                r.saturating_sub(2)
            } else {
                r
            };
            if let Some(border) = custom.surface.border {
                scene.rounded_rect(inner, clip, ir, border);
            }
            let fill = if state.pressed {
                custom.surface.pressed_fill.or(custom.surface.fill)
            } else if state.hovered {
                custom.surface.hover_fill.or(custom.surface.fill)
            } else {
                custom.surface.fill
            };
            if let Some(fill) = fill {
                let inset = if custom.surface.border.is_some() {
                    1
                } else {
                    0
                };
                scene.rounded_rect(
                    inner.inset(inset),
                    clip,
                    ir.saturating_sub(inset as u8),
                    fill,
                );
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_text_input(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        index: usize,
        clip: Rect,
        field: &Field,
        state: Interaction,
        caret: Option<usize>,
        ui: &Ui,
    ) -> io::Result<()> {
        let theme = node.leaf.theme;
        let colors = theme.colors;
        let frame = field.frame_for(node.bounds, node.leaf.text_style);
        let mut style = node.leaf.text_style;
        if node.leaf.disabled {
            style.color = colors.muted;
        }
        if !field.hides_label() {
            let label_bounds = Rect::new(
                node.bounds.left(),
                node.bounds.top(),
                node.bounds.right().saturating_sub(node.bounds.left()),
                frame.top().saturating_sub(node.bounds.top()),
            );
            let mut caption = style;
            caption.size = theme.typography.small.saturating_add(1).min(style.size);
            caption.color = colors.muted;
            let mut label_bounds = label_bounds;
            label_bounds.set_top(
                label_bounds
                    .top()
                    .saturating_add(i32::from(style.size.saturating_sub(caption.size))),
            );
            self.append_text(scene, &node.leaf.text, caption, label_bounds, clip)?;
        }
        let radius = field.surface.radius.unwrap_or(theme.button_radius.min(10));
        let focus = field
            .focus_color
            .or(field.surface.focus)
            .unwrap_or(colors.focus);
        let base_border = field.surface.border.unwrap_or(colors.border);
        let has_error = field
            .decor
            .as_deref()
            .and_then(|d| d.error.as_deref())
            .is_some();
        let has_success = !has_error
            && field
                .decor
                .as_deref()
                .and_then(|d| d.success.as_deref())
                .is_some();
        let border = if has_error {
            colors.danger
        } else if has_success {
            colors.success
        } else if caret.is_some() {
            focus
        } else if node.leaf.disabled {
            colors.border_subtle
        } else if state.hovered {
            base_border.mix(colors.foreground, 72)
        } else {
            base_border
        };
        if caret.is_some() && !node.leaf.disabled {
            let (outer_halo, inner_halo) = if has_error {
                (colors.danger.opacity(46), colors.danger.opacity(92))
            } else if has_success {
                (colors.success.opacity(42), colors.success.opacity(88))
            } else if colors.is_light() {
                (focus.opacity(38), focus.opacity(76))
            } else {
                (focus.opacity(48), focus.opacity(96))
            };
            scene.rounded_rect(frame.inset(-3), clip, radius.saturating_add(3), outer_halo);
            scene.rounded_rect(frame.inset(-1), clip, radius.saturating_add(1), inner_halo);
        }
        if let Some(elev) = field.surface.elevation.filter(|&e| e > 0) {
            let (dx, dy) = field
                .surface
                .shadow_offset
                .map_or((0, 2), |(x, y)| (i32::from(x), i32::from(y)));
            let scol = field.surface.shadow_color.unwrap_or_else(|| {
                let sa = if colors.background.luminance() > 0.4 {
                    32
                } else {
                    88
                };
                crate::Color(0, 0, 0, sa)
            });
            let drop = crate::core::rect_from_edges(
                frame.left().saturating_add(dx),
                frame.top().saturating_add(dy),
                frame.right().saturating_add(dx),
                frame.bottom().saturating_add(dy),
            );
            scene.shadow(drop, clip, radius, elev, scol);
        }
        let bw = field
            .surface
            .border_width
            .unwrap_or(if caret.is_some() { 2 } else { 1 })
            .clamp(1, 6);
        let input_fx = field
            .accents
            .as_deref()
            .and_then(super::super::accents::Accents::surface_fx);
        if let Some(fx) = input_fx {
            match fx {
                super::super::accents::SurfaceFx::Liquid(glass) => {
                    scene.liquid_glass(frame, clip, radius, glass);
                }
                super::super::accents::SurfaceFx::Blur(blur) => {
                    scene.backdrop(frame, clip, radius, blur);
                }
            }
            scene.rounded_border(frame, clip, radius, bw, border);
        } else {
            scene.rounded_rect(frame, clip, radius, border);
            let base_fill = field.surface.fill.unwrap_or_else(|| colors.input_surface());
            let fill = if node.leaf.disabled {
                colors.secondary
            } else if state.hovered {
                field.surface.hover_fill.unwrap_or(base_fill)
            } else {
                base_fill
            };
            scene.rounded_rect(
                frame.inset(i32::from(bw)),
                clip,
                radius.saturating_sub(bw),
                fill,
            );
        }
        if field.accents.is_some() {
            ui.paint_accents(scene, index);
        }
        let mut content = field.content_for(node.bounds, style);
        if let Some(decor) = field.decor.as_deref() {
            let mut affix_style = style;
            affix_style.color = colors.muted;
            if let Some(prefix) = &decor.prefix
                && !prefix.is_empty()
            {
                let (pw, _) = self.measure(prefix, affix_style, None);
                let pw = pw.min(content.right().saturating_sub(content.left()) / 3);
                let pbox = Rect::new(
                    content.left(),
                    content.top(),
                    pw,
                    content.bottom().saturating_sub(content.top()),
                );
                self.append_text(scene, prefix, affix_style, pbox, clip)?;
                content.set_left(content.left().saturating_add(pw + 6));
            }
            if let Some(suffix) = &decor.suffix
                && !suffix.is_empty()
            {
                let sx = self.append_readout(scene, suffix, affix_style, content, clip)?;
                content.set_right(sx.saturating_sub(6).max(content.left()));
            }
        }
        let mut value = field.display();
        let mut cursor = caret;
        let mut selection = ui.selection();
        let mut preedit_range = 0..0;
        if caret.is_none() {
            selection = 0..0;
        }
        if node.leaf.id.role == super::super::Role::PasswordInput {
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
        let is_area = matches!(field.kind, super::super::forms::Kind::Area(_));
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
            let preview;
            let runs = if !preedit_range.is_empty()
                && let Some(attrs) = field.decor.as_ref().and_then(|d| d.rich.as_ref())
            {
                let offset = preedit_range.start;
                preview = attrs
                    .edited(&value, offset..offset, preedit_range.len())
                    .unwrap_or_default();
                &preview[..]
            } else {
                field.runs()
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
                runs,
            );
        }
        let value = if value.is_empty() {
            style.color = colors.muted;
            field.placeholder.as_str()
        } else {
            &value
        };
        self.append_field_aligned(
            scene,
            value,
            style,
            content,
            clip,
            cursor.map(|offset| (offset, focus)),
            field.text_align(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_icon_with_motion(
        &mut self,
        scene: &mut Scene,
        mark: Rect,
        clip: Rect,
        source: &IconSource,
        fallback_ink: crate::Color,
        motion: IconMotion,
        t: f32,
    ) -> io::Result<()> {
        if motion == IconMotion::None || t.abs() < 1e-3 {
            return self.paint_icon_source(scene, mark, clip, source, fallback_ink);
        }
        let mut moved_mark = mark;
        let shift = (3.0 * t).round() as i32;
        match motion {
            IconMotion::NudgeRight => {
                moved_mark = Rect::new(
                    mark.left().saturating_add(shift),
                    mark.top(),
                    mark.right().saturating_sub(mark.left()),
                    mark.bottom().saturating_sub(mark.top()),
                );
            }
            IconMotion::NudgeLeft => {
                moved_mark = Rect::new(
                    mark.left().saturating_sub(shift),
                    mark.top(),
                    mark.right().saturating_sub(mark.left()),
                    mark.bottom().saturating_sub(mark.top()),
                );
            }
            IconMotion::NudgeUp => {
                moved_mark = Rect::new(
                    mark.left(),
                    mark.top().saturating_sub(shift),
                    mark.right().saturating_sub(mark.left()),
                    mark.bottom().saturating_sub(mark.top()),
                );
            }
            IconMotion::NudgeDown => {
                moved_mark = Rect::new(
                    mark.left(),
                    mark.top().saturating_add(shift),
                    mark.right().saturating_sub(mark.left()),
                    mark.bottom().saturating_sub(mark.top()),
                );
            }
            IconMotion::Spin90 | IconMotion::Tilt | IconMotion::Ring | IconMotion::Pop => {
                let (rot_delta, scale_delta) = match motion {
                    IconMotion::Spin90 => (((90.0 * t / 2.0).round() * 2.0), 1.0),
                    IconMotion::Tilt => (((-12.0 * t / 2.0).round() * 2.0), 1.0),
                    IconMotion::Ring => {
                        let swing = (t * std::f32::consts::TAU).sin() * 14.0;
                        ((swing / 2.0).round() * 2.0, 1.0)
                    }
                    IconMotion::Pop => (0.0, 1.0 + ((0.15 * t) * 50.0).round() / 50.0),
                    _ => (0.0, 1.0),
                };
                let adj = |mut st: IconStyle| -> IconStyle {
                    st.rotation_deg = (st.rotation_deg + rot_delta).rem_euclid(360.0);
                    st.scale = (st.scale * scale_delta).clamp(0.25, 2.0);
                    st
                };
                match source {
                    IconSource::Builtin(kind) => {
                        let styled = IconSource::BuiltinStyled(*kind, adj(IconStyle::default()));
                        return self.paint_icon_source(
                            scene,
                            moved_mark,
                            clip,
                            &styled,
                            fallback_ink,
                        );
                    }
                    IconSource::BuiltinStyled(kind, st) => {
                        let styled = IconSource::BuiltinStyled(*kind, adj(*st));
                        return self.paint_icon_source(
                            scene,
                            moved_mark,
                            clip,
                            &styled,
                            fallback_ink,
                        );
                    }
                    IconSource::Vector(vec_icon, st) => {
                        let styled = IconSource::Vector(Arc::clone(vec_icon), adj(*st));
                        return self.paint_icon_source(
                            scene,
                            moved_mark,
                            clip,
                            &styled,
                            fallback_ink,
                        );
                    }
                    IconSource::Image(_) => {}
                }
            }
            IconMotion::None => {}
        }
        self.paint_icon_source(scene, moved_mark, clip, source, fallback_ink)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_checkbox(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        clip: Rect,
        theme: crate::Theme,
        state: Interaction,
        progress: f32,
        indeterminate: bool,
        accent: Option<(crate::Color, crate::Color)>,
    ) {
        let [left, top, _, bottom] = node.bounds.edges();
        let y = top.saturating_add((bottom.saturating_sub(top) - CHECKBOX_SIZE) / 2);
        let focus_box = Rect::new(left.saturating_add(3), y, CHECKBOX_SIZE, CHECKBOX_SIZE);
        let colors = theme.colors;
        let radius = (theme.button_radius / 2).clamp(2, 6);
        if state.focused {
            scene.rounded_rect(focus_box.inset(-3), clip, radius + 3, colors.focus);
            scene.rounded_rect(focus_box.inset(-1), clip, radius + 1, colors.background);
        }
        let pressed = !node.leaf.disabled && state.pressed;
        let box_bounds = if pressed {
            focus_box.inset(1)
        } else {
            focus_box
        };
        let radius = if pressed {
            radius.saturating_sub(1)
        } else {
            radius
        };
        if progress > 0.0 {
            let (fill, ink) = if node.leaf.disabled {
                (colors.muted, colors.surface)
            } else {
                accent.unwrap_or((colors.accent, colors.on_accent))
            };
            let alpha = (progress * 255.).round() as u8;
            let fill = colors.border.mix(interaction_fill(fill, ink, state), alpha);
            scene.rounded_rect(box_bounds, clip, radius, fill);
            let ink = ink.opacity(alpha);
            let mark_bounds = box_bounds.inset(3);
            if mark_bounds.intersect(clip).is_some() {
                if progress >= 0.999 {
                    paint_mark(
                        scene,
                        mark_bounds,
                        clip,
                        ink,
                        self.scale(),
                        &mut self.checkmark,
                    );
                } else {
                    paint_mark_partial(scene, mark_bounds, clip, ink, self.scale(), progress);
                }
            }
        } else if indeterminate {
            let (fill, ink) = if node.leaf.disabled {
                (colors.muted, colors.surface)
            } else {
                accent.unwrap_or((colors.accent, colors.on_accent))
            };
            scene.rounded_rect(box_bounds, clip, radius, interaction_fill(fill, ink, state));
            let bw = box_bounds.right().saturating_sub(box_bounds.left());
            let bh = box_bounds.bottom().saturating_sub(box_bounds.top());
            let dash_w = (bw - 8).max(4);
            let dash = Rect::new(
                box_bounds.left().saturating_add((bw - dash_w) / 2),
                box_bounds.top().saturating_add((bh - 2) / 2),
                dash_w,
                2,
            );
            scene.rounded_rect(dash, clip, 1, ink);
        } else {
            let (border, fill) = if node.leaf.disabled {
                (colors.border_subtle, colors.secondary)
            } else {
                let fill = if state.pressed {
                    colors.border_subtle
                } else if state.hovered {
                    colors.secondary
                } else {
                    colors.surface
                };
                let border = if state.hovered {
                    colors.border.mix(colors.foreground, 72)
                } else {
                    colors.border
                };
                (border, fill)
            };
            scene.rounded_rect(box_bounds, clip, radius, border);
            scene.rounded_rect(box_bounds.inset(1), clip, radius - 1, fill);
        }
    }
}
