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
use crate::{Rect, Scene, TextEngine, TextStyle, Ui};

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
        let mut pending_lens: Option<(usize, super::motion::TabLensFrame)> = None;
        let mut tab_checked: Option<usize> = None;
        let mut suppressed_tab_group: Option<usize> = None;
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
            if let Some((lg, lens)) = pending_lens
                && node.group != lg
            {
                paint_tab_lens(scene, lens);
                pending_lens = None;
            }
            if suppressed_tab_group.is_some_and(|g| g != node.group) {
                suppressed_tab_group = None;
            }
            if let Some(bg) = blur_group
                && !is_descendant(node.group, bg)
            {
                scene.end_foreground_blur();
                blur_group = None;
            }
            if !ui.open.is_empty() {
                self.paint_open_overlays(scene, ui, node, index);
            }
            if node.leaf.id.role == super::Role::Tab && tab_checked != Some(node.group) {
                tab_checked = Some(node.group);
                match ui.tab_indicator(node.group) {
                    Some(super::motion::TabIndicator::Behind(solid)) => {
                        paint_tab_solid(scene, solid);
                        suppressed_tab_group = Some(node.group);
                    }
                    Some(super::motion::TabIndicator::Over(lens)) => {
                        pending_lens = Some((node.group, lens));
                        suppressed_tab_group = Some(node.group);
                    }
                    None => {}
                }
            }
            let Some(clip) = node.visible else { continue };
            let state = ui.interaction(node.leaf.id);
            let colors = node.leaf.theme.colors;
            let mut style = node.leaf.text_style;
            let mut centered = false;
            let content = match &node.leaf.appearance {
                Appearance::Overlay(spec) => {
                    self.paint_overlay_node(scene, node, clip, spec, state, &mut style)?
                }
                Appearance::Entry(selected) => self.paint_entry_node(
                    scene,
                    ui,
                    node,
                    index,
                    clip,
                    *selected,
                    state,
                    &mut style,
                    &mut centered,
                ),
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
                    self.paint_custom_node(scene, node, clip, custom, state)?;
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
                    self.paint_visual(scene, ui, node, clip, visual, ui.card_lift(node))?;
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
                    state: range_state,
                    range: paired,
                    accent,
                    visual,
                } => {
                    let colors = node.leaf.theme.colors;
                    let visual_ref = visual.as_deref();
                    let style_fill = visual_ref.and_then(|v| {
                        v.circular
                            .as_ref()
                            .and_then(|c| c.style.fill_color)
                            .or(v.style.fill_color)
                    });
                    let ink = if node.leaf.disabled {
                        style.color = colors.muted;
                        colors.muted
                    } else {
                        style_fill.or(*accent).unwrap_or(colors.accent)
                    };
                    let frac = ui.slider_progress_with(node.leaf.id, *range_state, *paired);
                    let (sw_pct, sh_pct) = super::slider::SliderVisual::press_swell_pct(visual_ref);
                    let swell = ui.slider_swell(
                        node.leaf.id,
                        state.pressed,
                        !node.leaf.disabled && (sw_pct > 0 || sh_pct > 0),
                    );
                    let float_clip = ui.layout.floating_clip(node.group).unwrap_or(clip);
                    if let Some(v) = visual_ref
                        && let Some(circ) = &v.circular
                    {
                        self.paint_circular_slider(
                            scene,
                            node,
                            clip,
                            float_clip,
                            state,
                            *range_state,
                            frac,
                            ink,
                            v,
                            circ,
                            swell,
                        )?;
                        continue;
                    }
                    if let Some(r) = *paired {
                        let peer_frac = if !r.upper
                            && let Some(next) = ui.layout.nodes.get(index + 1)
                            && next.group == node.group
                            && let Appearance::Slider {
                                state: peer_state,
                                range: Some(peer_r),
                                ..
                            } = next.leaf.appearance
                        {
                            ui.slider_progress_with(next.leaf.id, peer_state, Some(peer_r))
                        } else {
                            let span =
                                (i64::from(r.full_max) - i64::from(r.full_min)).max(1) as f32;
                            (i64::from(r.peer) - i64::from(r.full_min)) as f32 / span
                        };
                        paint_slider_visual(
                            scene,
                            node,
                            clip,
                            float_clip,
                            state,
                            frac,
                            Some((peer_frac, r.upper)),
                            ink,
                            visual_ref,
                            swell,
                        );
                        continue;
                    }
                    paint_slider_visual(
                        scene, node, clip, float_clip, state, frac, None, ink, visual_ref, swell,
                    );
                    let mut caption = node.bounds;
                    caption.set_bottom(caption.top().saturating_add(style.line_height()));
                    let mut value_style = style;
                    value_style.color = if node.leaf.disabled {
                        colors.muted
                    } else {
                        style_fill.or(*accent).unwrap_or(colors.foreground)
                    };
                    let x = self.append_readout(
                        scene,
                        &range_state.value.to_string(),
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
                    let raw_surface_fx = accents
                        .as_deref()
                        .and_then(super::accents::Accents::surface_fx);
                    let deferred_lens = *active
                        && node.leaf.id.role == super::Role::Tab
                        && suppressed_tab_group == Some(node.group);
                    let button_fx = if deferred_lens { None } else { raw_surface_fx };
                    let bw_full = bounds.right().saturating_sub(bounds.left());
                    let bh_full = bounds.bottom().saturating_sub(bounds.top());
                    let pill_cap = (bh_full.min(bw_full) / 2).clamp(1, 255) as u8;
                    if button_fx.is_some() {
                        radius = radius.min(pill_cap);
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
                    let shadow_disabled = paint.shadow == Some(0);
                    if !deferred_lens
                        && !shadow_disabled
                        && let Some(shadow_blur) = paint.shadow.filter(|&s| s > 0)
                    {
                        if !node.leaf.disabled && !state.pressed {
                            let (dx, dy) = paint
                                .shadow_offset
                                .map_or((0, (i32::from(shadow_blur) / 3).max(1)), |(x, y)| {
                                    (i32::from(x), i32::from(y))
                                });
                            let drop = crate::core::rect_from_edges(
                                bounds.left().saturating_add(dx),
                                bounds.top().saturating_add(dy),
                                bounds.right().saturating_add(dx),
                                bounds.bottom().saturating_add(dy),
                            );
                            let scol = paint.shadow_color.unwrap_or_else(|| {
                                crate::Color(0, 0, 0, if colors.is_light() { 20 } else { 52 })
                            });
                            scene.shadow(drop, clip, radius, shadow_blur, scol);
                            if button_fx.is_some()
                                && paint.shadow_color.is_none()
                                && paint.shadow_offset.is_none()
                            {
                                let con = crate::core::rect_from_edges(
                                    bounds.left(),
                                    bounds.top().saturating_add(1),
                                    bounds.right(),
                                    bounds.bottom().saturating_add(1),
                                );
                                let ca = if colors.is_light() { 14 } else { 36 };
                                scene.shadow(con, clip, radius, 2, crate::Color(0, 0, 0, ca));
                            }
                        }
                    } else if !shadow_disabled
                        && button_fx.is_some()
                        && !node.leaf.disabled
                        && !state.pressed
                    {
                        let (dx, dy) = paint
                            .shadow_offset
                            .map_or((0, 2), |(x, y)| (i32::from(x), i32::from(y)));
                        let drop = crate::core::rect_from_edges(
                            bounds.left().saturating_add(dx),
                            bounds.top().saturating_add(dy),
                            bounds.right().saturating_add(dx),
                            bounds.bottom().saturating_add(dy),
                        );
                        let scol = paint.shadow_color.unwrap_or_else(|| {
                            crate::Color(0, 0, 0, if colors.is_light() { 20 } else { 50 })
                        });
                        scene.shadow(drop, clip, radius, 6, scol);
                        if paint.shadow_color.is_none() && paint.shadow_offset.is_none() {
                            let con = crate::core::rect_from_edges(
                                bounds.left(),
                                bounds.top().saturating_add(1),
                                bounds.right(),
                                bounds.bottom().saturating_add(1),
                            );
                            let ca = if colors.is_light() { 14 } else { 34 };
                            scene.shadow(con, clip, radius, 2, crate::Color(0, 0, 0, ca));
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
                    if let Some(fx) = button_fx {
                        match fx {
                            super::accents::SurfaceFx::Liquid(glass) => {
                                scene.liquid_glass(bounds, clip, radius, glass);
                            }
                            super::accents::SurfaceFx::Blur(blur) => {
                                scene.backdrop(bounds, clip, radius, blur);
                            }
                        }
                        if !node.leaf.disabled && (state.hovered || state.pressed) {
                            let boost = if state.pressed { 34 } else { 18 };
                            scene.rounded_rect(
                                bounds,
                                clip,
                                radius,
                                crate::Color(255, 255, 255, boost),
                            );
                        }
                        if let Some(border) = paint.border {
                            scene.rounded_border(bounds, clip, radius, paint.border_width, border);
                        }
                    } else if !deferred_lens {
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
                        && !deferred_lens
                        && ((node.leaf.id.role == super::Role::Tab
                            && local.fill.is_none()
                            && raw_surface_fx.is_none())
                            || node.leaf.id.role == super::Role::NavigationItem)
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
                    let lh = style.line_height();
                    let y = top.saturating_add((bottom.saturating_sub(top) - lh) / 2);
                    Rect::new(x, y, right.saturating_sub(x), lh.max(1))
                }
                Appearance::Label { wrap: false, align } => match align {
                    crate::TextAlign::Start => node.bounds,
                    crate::TextAlign::Center => {
                        centered = true;
                        node.bounds
                    }
                    crate::TextAlign::End => {
                        self.append_readout(scene, &node.leaf.text, style, node.bounds, clip)?;
                        continue;
                    }
                },
                Appearance::Label { wrap: true, .. } => {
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
                    let progress = ui.toggle_progress(node.leaf.id, selected);
                    paint.radio(scene, style.line_height(), progress, *accent)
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
        if let Some((_, lens)) = pending_lens.take() {
            paint_tab_lens(scene, lens);
        }
        if blur_group.is_some() {
            scene.end_foreground_blur();
        }
        Ok(())
    }

    #[inline(never)]
    fn paint_open_overlays(&self, scene: &mut Scene, ui: &Ui, node: &Node, index: usize) {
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
                let radius = open
                    .surface
                    .radius
                    .unwrap_or(node.leaf.theme.overlay_radius);
                let shadow_blur = open.surface.shadow.unwrap_or(14);
                if shadow_blur > 0
                    && let Some(outer) = view
                {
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
                        let sa = if colors.background.luminance() > 0.4 {
                            44
                        } else {
                            112
                        };
                        crate::Color(0, 0, 0, sa)
                    });
                    scene.shadow(drop, outer, radius, shadow_blur, scol.opacity(fade));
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
                    scene.rounded_rect(b, b, radius, border.opacity(fade));
                    scene.rounded_rect(
                        b.inset(i32::from(bw)),
                        b,
                        radius.saturating_sub(bw),
                        fill.opacity(fade),
                    );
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
    fn paint_overlay_node(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        clip: Rect,
        spec: &super::overlay::Spec,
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
        if matches!(spec.role, super::Role::Select | super::Role::Dropdown) {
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
        if spec.role == super::Role::Select {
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
    fn paint_entry_node(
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
        if selected {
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
            *centered = true;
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
        let [l, t, r, b] = node.bounds.edges();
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
    fn paint_custom_node(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        clip: Rect,
        custom: &super::custom::CustomNode,
        state: Interaction,
    ) -> io::Result<()> {
        let colors = node.leaf.theme.colors;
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
            .and_then(super::accents::Accents::surface_fx);
        if let Some(fx) = input_fx {
            match fx {
                super::accents::SurfaceFx::Liquid(glass) => {
                    scene.liquid_glass(frame, clip, radius, glass);
                }
                super::accents::SurfaceFx::Blur(blur) => {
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

#[allow(clippy::too_many_arguments)]
fn paint_slider_visual(
    scene: &mut Scene,
    node: &Node,
    clip: Rect,
    float_clip: Rect,
    interaction: Interaction,
    progress: f32,
    range_peer: Option<(f32, bool)>,
    ink: crate::Color,
    visual: Option<&super::slider::SliderVisual>,
    swell: f32,
) {
    let colors = node.leaf.theme.colors;
    let is_light = colors.surface.luminance() > 0.4;
    let style = visual.map(|v| v.style).unwrap_or_default();
    let thumb_fx = visual.and_then(|v| v.thumb_fx);
    let (start, width) = Slider::track_for(node.bounds, visual);
    let row_h = super::slider::SliderVisual::row_height(visual);
    let y = if range_peer.is_some() {
        let bh = node.bounds.bottom().saturating_sub(node.bounds.top());
        node.bounds.top().saturating_add(bh / 2)
    } else {
        node.bounds.bottom().saturating_sub(row_h / 2)
    };
    let x = start.saturating_add((width as f32 * progress.clamp(0.0, 1.0)).round() as i32);

    // Paint track once (single slider, or lower thumb of a paired range slider).
    let draw_track = range_peer.is_none_or(|(_, upper)| !upper);
    if draw_track {
        let track_h = super::slider::SliderVisual::track_height_px(visual);
        let max_tr = (track_h / 2).clamp(0, 255) as u8;
        let track_r = style.track_radius.map_or(max_tr, |r| r.min(max_tr));
        let track_top = y.saturating_sub(track_h / 2);
        let track = Rect::new(start, track_top, width, track_h);
        let track_bg = style.track_color.unwrap_or(colors.border_subtle);
        scene.rounded_rect(track, clip, track_r, track_bg);
        match range_peer {
            Some((peer_progress, _)) => {
                let px = start
                    .saturating_add((width as f32 * peer_progress.clamp(0.0, 1.0)).round() as i32);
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
    }

    // Thumb geometry + optional spring press/drag swell.
    let (base_w, base_h) = super::slider::SliderVisual::thumb_dims(visual);
    let (sw_pct, sh_pct) = super::slider::SliderVisual::press_swell_pct(visual);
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
    let is_liquid = matches!(thumb_fx, Some(super::accents::SurfaceFx::Liquid(_)));
    let thumb_clip = if s01 > 0.001 || thumb_fx.is_some() || style.thumb_shadow.unwrap_or(0) > 4 {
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
        Some(super::accents::SurfaceFx::Liquid(glass)) => {
            let dyn_glass = if s01 > 0.001 {
                let (blur, opt) = crate::core::liquid_parts(&glass);
                let (frost_r, tint, sat, con) = crate::core::backdrop_parts(blur);
                let dyn_frost = (f32::from(frost_r) * (1.0 - 0.85 * s01)).round() as u8;
                let dyn_tint_a = ((f32::from(tint.3) * (1.0 - 0.58 * s01)).round() as u8).max(8);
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
        Some(super::accents::SurfaceFx::Blur(blur)) => {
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
}

impl TextEngine {
    #[allow(clippy::too_many_arguments)]
    fn paint_circular_slider(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        clip: Rect,
        float_clip: Rect,
        interaction: Interaction,
        state: super::SliderState,
        progress: f32,
        ink: crate::Color,
        visual: &super::slider::SliderVisual,
        circ: &super::slider::CircularVisual,
        swell: f32,
    ) -> std::io::Result<()> {
        let colors = node.leaf.theme.colors;
        let is_light = colors.surface.luminance() > 0.4;
        let s = circ.style;
        let geom = super::slider::CircularGeom::from_visual(node.bounds, circ, visual.thumb_fx);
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
            Some(super::accents::SurfaceFx::Liquid(glass)) => {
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
            Some(super::accents::SurfaceFx::Blur(blur)) => {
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
            let (sw_pct, _) = super::slider::SliderVisual::press_swell_pct(Some(visual));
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
            let is_liquid = matches!(thumb_fx, Some(super::accents::SurfaceFx::Liquid(_)));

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
                Some(super::accents::SurfaceFx::Liquid(glass)) => {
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
                Some(super::accents::SurfaceFx::Blur(blur)) => {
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

fn paint_tab_lens(scene: &mut Scene, lens: super::motion::TabLensFrame) {
    if lens.shadow_blur > 0 {
        let (dx, dy) = lens.shadow_offset;
        let drop = crate::core::rect_from_edges(
            lens.bounds.left().saturating_add(dx),
            lens.bounds.top().saturating_add(dy),
            lens.bounds.right().saturating_add(dx),
            lens.bounds.bottom().saturating_add(dy),
        );
        let scol = lens
            .shadow_color
            .unwrap_or_else(|| crate::Color(0, 0, 0, if lens.is_light { 24 } else { 58 }));
        scene.shadow(drop, lens.clip, lens.radius, lens.shadow_blur, scol);
        if lens.shadow_color.is_none() {
            let con = crate::core::rect_from_edges(
                lens.bounds.left(),
                lens.bounds.top().saturating_add(1),
                lens.bounds.right(),
                lens.bounds.bottom().saturating_add(1),
            );
            let ca = if lens.is_light { 16 } else { 38 };
            scene.shadow(con, lens.clip, lens.radius, 2, crate::Color(0, 0, 0, ca));
        }
    }
    scene.liquid_glass(lens.bounds, lens.clip, lens.radius, lens.glass);
    if let Some(border) = lens.border {
        scene.rounded_border(
            lens.bounds,
            lens.clip,
            lens.radius,
            lens.border_width.max(1),
            border,
        );
    }
}

fn paint_tab_solid(scene: &mut Scene, tab: super::motion::TabSolidFrame) {
    if tab.shadow_blur > 0 {
        let (dx, dy) = tab
            .shadow_offset
            .map_or((0, (i32::from(tab.shadow_blur) / 3).max(1)), |(x, y)| {
                (i32::from(x), i32::from(y))
            });
        let drop = crate::core::rect_from_edges(
            tab.bounds.left().saturating_add(dx),
            tab.bounds.top().saturating_add(dy),
            tab.bounds.right().saturating_add(dx),
            tab.bounds.bottom().saturating_add(dy),
        );
        let scol = tab
            .shadow_color
            .unwrap_or_else(|| crate::Color(0, 0, 0, if tab.is_light { 18 } else { 44 }));
        scene.shadow(drop, tab.clip, tab.radius, tab.shadow_blur, scol);
    }
    if let Some(blur) = tab.blur {
        scene.backdrop(tab.bounds, tab.clip, tab.radius, blur);
        if let Some(border) = tab.border {
            scene.rounded_border(
                tab.bounds,
                tab.clip,
                tab.radius,
                tab.border_width.max(1),
                border,
            );
        }
        return;
    }
    let mut inner = tab.bounds;
    let mut radius = tab.radius;
    if let Some(border) = tab.border {
        let bw = i32::from(tab.border_width.max(1));
        scene.rounded_rect(inner, tab.clip, radius, border);
        inner = inner.inset(bw);
        radius = radius.saturating_sub(tab.border_width.max(1));
    }
    if tab.fill.3 != 0 {
        scene.rounded_rect(inner, tab.clip, radius, tab.fill);
    }
}
