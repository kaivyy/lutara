//! Component appearance to shared scene commands.
use std::{io, sync::Arc};

use super::Slider;
use super::choice_paint::ChoicePaint;
use super::components::{Appearance, ButtonAppearance, CHECKBOX_SIZE};
use super::layout::Node;
use super::text_input::Field;
use crate::core::{
    ButtonStyleExt, Interaction, RectExt, SceneExt, TextStyleExt, interaction_fill, scene_paint,
    scene_push_motion,
};
use crate::{Rect, Scene, TextEngine, Ui};

impl TextEngine {
    /// Synchronize the UI's local-accent admission budget against `scene.remaining_accents()`
    /// before appending paint commands. Resolves manual `ui.set_accent_budget(...)`
    /// coordination when manual scene prefixes precede UI painting.
    pub fn append_ui_sync(&mut self, scene: &mut Scene, ui: &mut Ui) -> io::Result<()> {
        ui.set_accent_budget(scene.remaining_accents());
        self.append_ui(scene, ui)
    }

    /// Append the committed UI's paint commands in layout order.
    pub fn append_ui(&mut self, scene: &mut Scene, ui: &Ui) -> io::Result<()> {
        let mut blur_group: Option<usize> = None;
        let is_descendant = |mut group: usize, ancestor: usize| -> bool {
            loop {
                if group == ancestor {
                    return true;
                }
                match ui.layout.groups[group].parent {
                    Some(parent) => group = parent,
                    None => return false,
                }
            }
        };
        for (index, node) in ui.layout.nodes.iter().enumerate() {
            if let Some(bg) = blur_group
                && !is_descendant(node.group, bg)
            {
                scene.end_foreground_blur();
                blur_group = None;
            }
            let colors = node.leaf.theme.colors;
            for open in &ui.open {
                if index == open.first {
                    let fade = (ui.overlay_alpha(open.owner) * 255.0).round() as u8;
                    let view = ui.layout.groups[0].geometry.visible_bounds;
                    if open.owner.role == super::Role::Dialog
                        && let Some(view) = view
                    {
                        scene.rect(view, view, crate::Color(10, 12, 16, 110).opacity(fade));
                    }
                    let b = open.panel;
                    let radius = node.leaf.theme.overlay_radius;
                    let shadow_alpha = if colors.background.luminance() > 0.4 {
                        44
                    } else {
                        112
                    };
                    if let Some(outer) = view {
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
                            14,
                            crate::Color(0, 0, 0, shadow_alpha).opacity(fade),
                        );
                    }
                    scene.rounded_rect(b, b, radius, colors.border_subtle.opacity(fade));
                    scene.rounded_rect(
                        b.inset(1),
                        b,
                        radius.saturating_sub(1),
                        colors.surface_elevated.opacity(fade),
                    );
                    if open.max_scroll > 0 {
                        let inner = b.inset(5);
                        let track_h = inner.bottom().saturating_sub(inner.top()).max(1);
                        let full_h = track_h.saturating_add(open.max_scroll);
                        let thumb_h = ((i64::from(track_h) * i64::from(track_h))
                            / i64::from(full_h))
                        .clamp(20.min(i64::from(track_h)), i64::from(track_h))
                            as i32;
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
            let mut centered = false;
            let content = match &node.leaf.appearance {
                Appearance::Overlay(spec) => {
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
                    let mut text = b.inset(8);
                    if node.leaf.disabled {
                        style.color = colors.muted;
                    }
                    if matches!(spec.role, super::Role::Select | super::Role::Dropdown) {
                        let cy = b.top().saturating_add((b.bottom() - b.top() - 10) / 2);
                        let mark = Rect::new(b.right().saturating_sub(20), cy, 10, 10);
                        if mark.intersect(clip).is_some() {
                            paint_mark(
                                scene,
                                mark,
                                clip,
                                colors.muted,
                                self.scale(),
                                &mut self.chevron,
                            );
                        }
                        text.set_right(mark.left().saturating_sub(6));
                    }
                    if spec.role == super::Role::Select {
                        let current = spec.current().map_or("Choose", |i| i.text.as_str());
                        let mut value = style;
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
                    text
                }
                Appearance::Entry(selected) => {
                    if *selected {
                        style.color = colors.accent_ink();
                    }
                    if node.leaf.disabled && node.leaf.id.option.is_some() {
                        style.color = colors.muted;
                    }
                    if let Some(open) = ui.open.iter().find(|o| {
                        o.owner.role == super::Role::Dialog
                            && index >= o.items_first
                            && node.leaf.id.role == super::Role::MenuItem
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
                        let button = node.bounds.inset(2);
                        if state.focused {
                            scene.rounded_rect(
                                node.bounds,
                                clip,
                                paint.radius.saturating_add(2),
                                paint.focus,
                            );
                        }
                        scene.rounded_rect(button, clip, paint.radius, paint.fill);
                        centered = true;
                    } else if state.focused || state.hovered {
                        scene.rounded_rect(
                            node.bounds,
                            clip,
                            6,
                            if state.focused {
                                colors.primary
                            } else {
                                colors.secondary
                            },
                        );
                        if state.focused {
                            style.color = colors.on_primary;
                        }
                    }
                    node.bounds.inset(6)
                }
                Appearance::Scroll(scroll, header_h, sb_style) => {
                    if !sb_style.hidden && !node.leaf.disabled && scroll.extent > scroll.viewport {
                        let colors = node.leaf.theme.colors;
                        let viewport = node
                            .bounds
                            .with_top(node.bounds.top().saturating_add(*header_h));
                        if let Some(track_color) = sb_style.track {
                            let track_w = i32::from(sb_style.width.unwrap_or(6)).max(4);
                            let track = Rect::new(
                                viewport.right().saturating_sub(track_w + 3),
                                viewport.top(),
                                track_w + 2,
                                viewport.bottom().saturating_sub(viewport.top()).max(1),
                            );
                            scene.rounded_rect(
                                track,
                                clip,
                                sb_style.radius.unwrap_or(3),
                                track_color,
                            );
                        }
                        let thumb = scroll.thumb_styled(viewport, *sb_style);
                        let thumb_color = if state.focused {
                            sb_style.focused_thumb.unwrap_or(colors.focus)
                        } else if state.hovered || state.pressed {
                            sb_style
                                .hover_thumb
                                .or(sb_style.thumb)
                                .unwrap_or(colors.muted)
                        } else {
                            sb_style.thumb.unwrap_or(colors.muted)
                        };
                        scene.rounded_rect(thumb, clip, sb_style.radius.unwrap_or(3), thumb_color);
                    }
                    continue;
                }
                Appearance::Item { selected } => {
                    if state.focused {
                        scene.rounded_rect(node.bounds, clip, 6, colors.focus);
                        scene.rounded_rect(node.bounds.inset(2), clip, 4, colors.secondary);
                    } else if *selected == Some(true) {
                        scene.rounded_rect(node.bounds, clip, 6, colors.selected_surface());
                    } else if state.hovered || state.pressed {
                        scene.rounded_rect(
                            node.bounds,
                            clip,
                            6,
                            interaction_fill(colors.input_surface(), colors.foreground, state),
                        );
                    }
                    continue;
                }
                Appearance::Split(_) => {
                    let [l, t, r, b] = node.bounds.edges();
                    let w = r.saturating_sub(l);
                    let h = b.saturating_sub(t);
                    let colors = node.leaf.theme.colors;
                    let line_color = if state.focused {
                        colors.focus
                    } else if state.hovered || state.pressed {
                        colors.accent
                    } else {
                        colors.border_subtle
                    };
                    let grip_color = if state.focused {
                        colors.focus
                    } else if state.hovered || state.pressed {
                        colors.accent
                    } else {
                        colors.border.opacity(145)
                    };
                    if h >= w {
                        let cx = l.saturating_add(w / 2);
                        scene.rect(Rect::new(cx, t, 1, h), clip, line_color);
                        let gh = 24.min(h.saturating_sub(12));
                        if gh >= 8 {
                            let gy = t.saturating_add((h - gh) / 2);
                            scene.rounded_rect(Rect::new(cx - 1, gy, 3, gh), clip, 1, grip_color);
                        }
                    } else {
                        let cy = t.saturating_add(h / 2);
                        scene.rect(Rect::new(l, cy, w, 1), clip, line_color);
                        let gw = 24.min(w.saturating_sub(12));
                        if gw >= 8 {
                            let gx = l.saturating_add((w - gw) / 2);
                            scene.rounded_rect(Rect::new(gx, cy - 1, gw, 3), clip, 1, grip_color);
                        }
                    }
                    continue;
                }
                Appearance::DataGrid(grid) => {
                    self.paint_data_grid(scene, node, index, clip, grid, state, ui)?;
                    continue;
                }
                Appearance::HexView(hex) => {
                    self.paint_hex_view(scene, node, index, clip, hex, state, ui)?;
                    continue;
                }
                Appearance::Custom(custom) => {
                    if let Some(painter) = &custom.painter {
                        let mut ctx = super::CustomPaint {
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
                            scene.rounded_rect(
                                b,
                                clip,
                                r,
                                custom.surface.focus.unwrap_or(colors.focus),
                            );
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
                    if let super::visual::Visual::Card {
                        foreground_blur,
                        style: local,
                        ancestor,
                        ..
                    } = visual
                        && *foreground_blur > 0
                    {
                        let radius = local.radius.unwrap_or(node.leaf.theme.card_radius);
                        if scene.begin_foreground_blur(
                            node.bounds,
                            ancestor.unwrap_or(clip),
                            radius,
                            *foreground_blur,
                        ) {
                            blur_group = Some(node.group);
                        }
                    }
                    self.paint_visual(scene, node, clip, visual, ui.card_lift(node))?;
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
                        accent.unwrap_or(colors.accent)
                    };
                    let frac = ui.slider_progress(node.leaf.id, *range);
                    paint_slider(scene, node, clip, state, frac, ink);
                    let mut caption = node.bounds;
                    caption.set_bottom(caption.top().saturating_add(style.line_height()));
                    let mut value_style = style;
                    value_style.color = if node.leaf.disabled {
                        colors.muted
                    } else {
                        accent.unwrap_or(colors.foreground)
                    };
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
                        size,
                        style: local,
                        align,
                        icon,
                        accents,
                        ..
                    },
                    active,
                ) => {
                    let theme = node.leaf.theme;
                    let paint = local.resolve(theme, *variant, node.leaf.disabled, state);
                    style.color = paint.foreground;
                    let mut bounds = node.bounds;
                    let mut radius = paint.radius;
                    if state.pressed
                        && !node.leaf.disabled
                        && node.leaf.id.role == super::Role::Button
                    {
                        bounds = bounds.inset(1);
                        radius = radius.saturating_sub(1);
                    }
                    let solid_elevated = local.fill.is_none()
                        && local.shadow.is_none()
                        && accents.is_none()
                        && !node.leaf.disabled
                        && !state.pressed
                        && !state.focused
                        && node.leaf.id.role == super::Role::Button
                        && matches!(
                            variant,
                            crate::ButtonVariant::Primary | crate::ButtonVariant::Destructive
                        );
                    if let Some(shadow_blur) = paint.shadow.filter(|&s| s > 0) {
                        if !node.leaf.disabled && !state.pressed {
                            let drop = crate::core::rect_from_edges(
                                bounds.left(),
                                bounds
                                    .top()
                                    .saturating_add((i32::from(shadow_blur) / 3).max(1)),
                                bounds.right(),
                                bounds
                                    .bottom()
                                    .saturating_add((i32::from(shadow_blur) / 3).max(1)),
                            );
                            let sa = if colors.is_light() { 26 } else { 64 };
                            scene.shadow(
                                drop,
                                clip,
                                radius,
                                shadow_blur,
                                crate::Color(0, 0, 0, sa),
                            );
                        }
                    } else if solid_elevated {
                        let drop = crate::core::rect_from_edges(
                            bounds.left(),
                            bounds.top().saturating_add(1),
                            bounds.right(),
                            bounds.bottom().saturating_add(1),
                        );
                        let sa = if colors.is_light() { 16 } else { 40 };
                        scene.shadow(drop, clip, radius, 3, crate::Color(0, 0, 0, sa));
                    }
                    if state.focused {
                        scene.rounded_rect(bounds, clip, radius, paint.focus);
                        bounds = bounds.inset(2);
                        radius = radius.saturating_sub(2);
                    }
                    let explicit_state_border = (state.hovered && local.hover_border.is_some())
                        || (state.pressed && local.pressed_border.is_some());
                    let border_color = paint.border.map(|b| {
                        if !node.leaf.disabled && state.hovered && !explicit_state_border {
                            b.mix(colors.foreground, 56)
                        } else {
                            b
                        }
                    });
                    if let Some(border) = border_color {
                        let bw = i32::from(paint.border_width);
                        scene.rounded_rect(bounds, clip, radius, border);
                        bounds = bounds.inset(bw);
                        radius = radius.saturating_sub(paint.border_width);
                    }
                    let fill = ui.button_fill(node, paint.fill);
                    if ui.motion.transitions && bounds.intersect(clip).is_some() {
                        scene_push_motion(scene, index, scene_paint(scene).len(), None);
                        scene.rounded_rect(bounds, clip, radius, fill);
                    } else if fill.3 != 0 {
                        scene.rounded_rect(bounds, clip, radius, fill);
                    }
                    if solid_elevated && fill.3 != 0 {
                        let [bl, bt, br, bb] = bounds.edges();
                        let bh = bb.saturating_sub(bt);
                        if bh >= 10 {
                            let sheen_rect = Rect::new(bl, bt, br.saturating_sub(bl), 1);
                            if let Some(sclip) = sheen_rect.intersect(clip) {
                                scene.gradient(
                                    bounds,
                                    sclip,
                                    radius,
                                    crate::Gradient::Vertical(
                                        colors.top_sheen(fill),
                                        crate::Color(255, 255, 255, 0),
                                    ),
                                );
                            }
                        }
                    }
                    if accents.is_some() {
                        ui.paint_accents(scene, index);
                    }
                    let [l, t, r, b] = node.bounds.edges();
                    if node.leaf.id.role == super::Role::Link {
                        style.color = local.foreground.unwrap_or(colors.muted);
                        let separator = Rect::new(
                            r.saturating_sub(10),
                            t.saturating_add((b.saturating_sub(t) - style.line_height()) / 2),
                            10,
                            style.line_height(),
                        );
                        self.append_centered(scene, "/", style, separator, clip)?;
                    }
                    if *active
                        && !node.leaf.disabled
                        && matches!(
                            node.leaf.id.role,
                            super::Role::Tab | super::Role::NavigationItem
                        )
                    {
                        let line = if node.leaf.id.role == super::Role::Tab {
                            Rect::new(
                                l.saturating_add(6),
                                b.saturating_sub(3),
                                r.saturating_sub(l).saturating_sub(12),
                                3,
                            )
                        } else {
                            Rect::new(
                                l.saturating_add(4),
                                t.saturating_add(9),
                                3,
                                b.saturating_sub(t).saturating_sub(18),
                            )
                        };
                        scene.rounded_rect(line, clip, 2, local.focus.unwrap_or(colors.accent));
                    }
                    let bh = b.saturating_sub(t);
                    if node.leaf.id.role == super::Role::Collapsible {
                        let cside = 14;
                        let mark = Rect::new(
                            r.saturating_sub(24),
                            t.saturating_add((bh - cside) / 2),
                            cside,
                            cside,
                        );
                        let kind = if *active {
                            crate::IconKind::Minus
                        } else {
                            crate::IconKind::Plus
                        };
                        self.paint_icon(scene, mark, clip, kind, style.color);
                    }
                    centered = match align {
                        Some(crate::TextAlign::Center) => true,
                        Some(crate::TextAlign::Start | crate::TextAlign::End) => false,
                        None => matches!(
                            node.leaf.id.role,
                            super::Role::Button | super::Role::Tab | super::Role::DismissButton
                        ),
                    };
                    let (px, _) = local
                        .padding
                        .unwrap_or_else(|| crate::core::button_padding(*size, theme.spacing));
                    let pad_x = if centered {
                        px.min(6)
                    } else if node.leaf.id.role == super::Role::Link {
                        px.min(6)
                    } else {
                        px
                    };
                    let right_reserved = if node.leaf.id.role == super::Role::Collapsible {
                        24
                    } else {
                        0
                    };
                    let avail_r = r.saturating_sub(right_reserved);
                    let avail_w = avail_r.saturating_sub(l);
                    let line_h = style.line_height();
                    let y = t.saturating_add((bh - line_h) / 2);
                    if let Some(source) = icon {
                        let default_side = if bh <= 26 { 14 } else { 16 };
                        let side = source
                            .preferred_size(default_side)
                            .min(bh.saturating_sub(2).max(8));
                        let gap = 7;
                        let iy = t.saturating_add((bh - side) / 2);
                        if centered && node.leaf.text.is_empty() {
                            let ix = l.saturating_add((avail_w - side) / 2);
                            self.paint_icon_source(
                                scene,
                                Rect::new(ix, iy, side, side),
                                clip,
                                source,
                                style.color,
                            )?;
                            Rect::new(avail_r, y, 0, 0)
                        } else if centered {
                            let (tw, _) = self.measure(&node.leaf.text, style, None);
                            let group_w = side + gap + tw;
                            let min_x = l.saturating_add(i32::from(pad_x));
                            let ix = l.saturating_add((avail_w - group_w).max(0) / 2).max(min_x);
                            self.paint_icon_source(
                                scene,
                                Rect::new(ix, iy, side, side),
                                clip,
                                source,
                                style.color,
                            )?;
                            let tx = ix.saturating_add(side + gap);
                            centered = false;
                            Rect::new(
                                tx,
                                y,
                                avail_r
                                    .saturating_sub(tx)
                                    .saturating_sub(i32::from(pad_x))
                                    .max(0),
                                line_h.max(1),
                            )
                        } else {
                            let ix = l.saturating_add(i32::from(pad_x));
                            self.paint_icon_source(
                                scene,
                                Rect::new(ix, iy, side, side),
                                clip,
                                source,
                                style.color,
                            )?;
                            let tx = ix.saturating_add(side + gap);
                            Rect::new(
                                tx,
                                y,
                                avail_r
                                    .saturating_sub(tx)
                                    .saturating_sub(i32::from(pad_x))
                                    .max(0),
                                line_h.max(1),
                            )
                        }
                    } else {
                        let x = l.saturating_add(i32::from(pad_x));
                        Rect::new(
                            x,
                            y,
                            avail_r
                                .saturating_sub(x)
                                .saturating_sub(i32::from(pad_x))
                                .max(0),
                            line_h.max(1),
                        )
                    }
                }
                Appearance::Checkbox { checked, accent } => {
                    let theme = node.leaf.theme;
                    if node.leaf.disabled {
                        style.color = theme.colors.muted;
                    }
                    self.paint_checkbox(
                        scene,
                        node,
                        clip,
                        theme,
                        state,
                        ui.toggle_progress(node.leaf.id, *checked),
                        *accent,
                    );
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
                    let progress = ui.toggle_progress(node.leaf.id, *on);
                    paint.switch(scene, style.line_height(), progress, *accent)
                }
                Appearance::TextInput(field) => {
                    self.paint_text_input(
                        scene,
                        node,
                        index,
                        clip,
                        field,
                        state,
                        state.focused.then_some(ui.editor.caret),
                        ui,
                    )?;
                    continue;
                }
            };
            if centered {
                self.append_centered(scene, &node.leaf.text, style, content, clip)?;
            } else {
                self.append_text(scene, &node.leaf.text, style, content, clip)?;
            }
        }
        if blur_group.is_some() {
            scene.end_foreground_blur();
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_text_input(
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
        let border = if has_error {
            colors.danger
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
            let halo_color = if has_error {
                colors.danger.opacity(72)
            } else {
                focus.opacity(if colors.is_light() { 64 } else { 86 })
            };
            scene.rounded_rect(frame.inset(-2), clip, radius.saturating_add(2), halo_color);
        }
        if let Some(elev) = field.surface.elevation.filter(|&e| e > 0) {
            let shadow_alpha = if colors.background.luminance() > 0.4 {
                32
            } else {
                88
            };
            let drop = crate::core::rect_from_edges(
                frame.left(),
                frame.top().saturating_add(2),
                frame.right(),
                frame.bottom().saturating_add(2),
            );
            scene.shadow(
                drop,
                clip,
                radius,
                elev,
                crate::Color(0, 0, 0, shadow_alpha),
            );
        }
        let inset = if caret.is_some() { 2 } else { 1 };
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
            frame.inset(inset),
            clip,
            radius.saturating_sub(inset as u8),
            fill,
        );
        if field.accents.is_some() {
            ui.paint_accents(scene, index);
        }
        let mut content = Field::content(node.bounds, style);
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
        progress: f32,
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
                paint_mark(
                    scene,
                    mark_bounds,
                    clip,
                    ink,
                    self.scale(),
                    &mut self.checkmark,
                );
            }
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

fn paint_slider(
    scene: &mut Scene,
    node: &Node,
    clip: Rect,
    interaction: Interaction,
    progress: f32,
    ink: crate::Color,
) {
    let colors = node.leaf.theme.colors;
    let (start, width) = Slider::track(node.bounds);
    let y = node
        .bounds
        .bottom()
        .saturating_sub(Slider::TRACK_HEIGHT / 2);
    let x = start.saturating_add((width as f32 * progress.clamp(0.0, 1.0)).round() as i32);
    let track = Rect::new(start, y.saturating_sub(2), width, 4);
    scene.rounded_rect(track, clip, 2, colors.border_subtle);
    scene.rounded_rect(track.with_right(x), clip, 2, ink);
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
    if !node.leaf.disabled && !interaction.focused {
        scene.shadow(thumb, clip, r, 3, crate::Color(0, 0, 0, 50));
    }
    scene.rounded_rect(thumb, clip, r, ink);
    let light_knob = if colors.surface.luminance() > 0.4 {
        colors.surface
    } else {
        colors.foreground
    };
    let center = if node.leaf.disabled {
        colors.secondary
    } else if interaction.pressed {
        ink.mix(light_knob, 190)
    } else {
        interaction_fill(light_knob, ink, interaction)
    };
    scene.rounded_rect(thumb.inset(2), clip, r - 2, center);
}

// Both marks are the union of two round-ended strokes. Keep one physical
// mask per mark on the text owner. Old scenes retain their Arc across DPI changes.
fn paint_mark(
    scene: &mut Scene,
    bounds: Rect,
    clip: Rect,
    ink: crate::Color,
    scale: f32,
    slot: &mut Option<Arc<[u8]>>,
) {
    let logical = bounds.right() - bounds.left();
    let side = (logical as f32 * scale).round() as usize;
    if slot.as_ref().is_none_or(|mask| mask.len() != side * side) {
        let (a, b, c, r2) = if logical == 10 {
            ((2., 3.5), (5., 6.8), (8., 3.5), 0.72)
        } else {
            ((2., 6.), (5., 9.), (10., 3.), 1.)
        };
        let step = logical as f32 / side as f32;
        let hit = |x: f32, y: f32, (ax, ay): (f32, f32), (bx, by): (f32, f32)| {
            let (dx, dy) = (bx - ax, by - ay);
            let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            (x - ax - t * dx).powi(2) + (y - ay - t * dy).powi(2) <= r2
        };
        let mut coverage = vec![0; side * side];
        for (idx, pixel) in coverage.iter_mut().enumerate() {
            let mut hits = 0_u16;
            for row in 0..4 {
                for col in 0..4 {
                    let px = ((idx % side) as f32 + (col as f32 + 0.5) / 4.0) * step;
                    let py = ((idx / side) as f32 + (row as f32 + 0.5) / 4.0) * step;
                    if hit(px, py, a, b) || hit(px, py, b, c) {
                        hits += 1;
                    }
                }
            }
            *pixel = ((hits * 255 + 8) / 16) as u8;
        }
        *slot = Some(coverage.into());
    }
    let left = (bounds.left() as f32 * scale).round() as i32;
    let top = (bounds.top() as f32 * scale).round() as i32;
    scene.scaled_mask(
        Rect::new(left, top, side as i32, side as i32),
        clip,
        scale,
        ink,
        Arc::clone(slot.as_ref().unwrap()),
    );
}
