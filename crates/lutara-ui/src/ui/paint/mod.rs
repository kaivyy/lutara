//! Component appearance to shared scene commands.
use std::{io, sync::Arc};

use super::choice_paint::ChoicePaint;
use super::components::{Appearance, ButtonAppearance, CHECKBOX_SIZE};
use crate::core::{
    ButtonStyleExt, RectExt, SceneExt, TextStyleExt, interaction_fill, scene_paint,
    scene_push_motion,
};
use crate::{IconMotion, Rect, Scene, TextEngine, TextStyle, Ui};

mod controls;
mod overlays;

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
                Appearance::Overlay(spec) if spec.role == super::Role::MenuItem => {
                    let mut text = self.paint_entry_node(
                        scene,
                        ui,
                        node,
                        index,
                        clip,
                        false,
                        state,
                        &mut style,
                        &mut centered,
                    );
                    let mark = Rect::new(
                        text.right().saturating_sub(12),
                        text.top().saturating_add((style.line_height() - 12) / 2),
                        12,
                        12,
                    );
                    self.paint_icon(
                        scene,
                        mark,
                        clip,
                        crate::IconKind::ChevronRight,
                        style.color,
                    );
                    text.set_right(mark.left().saturating_sub(4));
                    text
                }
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
                Appearance::Visual(super::visual::Visual::Spinner(spec)) => {
                    let b = node.bounds;
                    let mark = super::motion::spinner_bounds(node);
                    let ink = if !spec.active || node.leaf.disabled {
                        node.leaf.theme.colors.muted
                    } else {
                        node.leaf.theme.colors.accent
                    };
                    self.paint_spinner(scene, ui, node, index, mark, clip, *spec, ink);
                    let advance = mark.right().saturating_sub(b.left()).saturating_add(8);
                    b.with_left(b.left().saturating_add(advance))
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
                        self.paint_slider_visual(
                            scene,
                            node,
                            clip,
                            float_clip,
                            state,
                            range_state.value,
                            frac,
                            Some((peer_frac, r.upper)),
                            ink,
                            visual_ref,
                            swell,
                        )?;
                        continue;
                    }
                    self.paint_slider_visual(
                        scene,
                        node,
                        clip,
                        float_clip,
                        state,
                        range_state.value,
                        frac,
                        None,
                        ink,
                        visual_ref,
                        swell,
                    )?;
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
                        extras,
                        ..
                    },
                    active,
                ) => {
                    let theme = node.leaf.theme;
                    let is_loading = extras.as_deref().is_some_and(|ex| ex.loading);
                    let user_disabled = node.leaf.disabled && !is_loading;
                    let paint = local.resolve(theme, *variant, user_disabled, state);
                    style.color = paint.foreground;
                    let mut bounds = node.bounds;
                    let mut radius = paint.radius;
                    let raw_surface_fx = accents
                        .as_deref()
                        .and_then(super::accents::Accents::surface_fx);
                    let deferred_lens = *active
                        && node.leaf.id.role == super::Role::Tab
                        && suppressed_tab_group == Some(node.group);
                    let button_fx = if deferred_lens { None } else { raw_surface_fx };
                    let lip = if !user_disabled
                        && !deferred_lens
                        && button_fx.is_none()
                        && node.leaf.id.role == super::Role::Button
                    {
                        i32::from(paint.lift_lip.min(6))
                    } else {
                        0
                    };
                    if lip == 0
                        && state.pressed
                        && !node.leaf.disabled
                        && node.leaf.id.role == super::Role::Button
                    {
                        bounds = bounds.inset(1);
                        radius = radius.saturating_sub(1);
                    }
                    let bw_full = bounds.right().saturating_sub(bounds.left());
                    let bh_full = bounds.bottom().saturating_sub(bounds.top());
                    let pill_cap = (bh_full.min(bw_full) / 2).clamp(1, 255) as u8;
                    if button_fx.is_some() {
                        radius = radius.min(pill_cap);
                    }
                    let solid_elevated = local.fill.is_none()
                        && local.shadow.is_none()
                        && accents.is_none()
                        && !user_disabled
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
                        if !user_disabled && !state.pressed {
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
                        && !user_disabled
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
                    let content_box = if lip > 0 {
                        let bw = bounds.right().saturating_sub(bounds.left());
                        let bh = bounds.bottom().saturating_sub(bounds.top());
                        let face_h = bh.saturating_sub(lip).max(8);
                        if state.pressed {
                            bounds = Rect::new(
                                bounds.left(),
                                bounds.top().saturating_add(lip),
                                bw,
                                face_h,
                            );
                        } else {
                            let lip_color = if paint.fill.3 > 0 {
                                paint.fill.mix(
                                    crate::Color::BLACK,
                                    if colors.is_light() { 56 } else { 96 },
                                )
                            } else {
                                paint.border.unwrap_or(colors.border)
                            };
                            scene.rounded_rect(bounds, clip, radius, lip_color);
                            bounds = Rect::new(bounds.left(), bounds.top(), bw, face_h);
                        }
                        bounds
                    } else {
                        node.bounds
                    };
                    if let Some(fx) = button_fx {
                        match fx {
                            super::accents::SurfaceFx::Liquid(glass) => {
                                scene.liquid_glass(bounds, clip, radius, glass);
                            }
                            super::accents::SurfaceFx::Blur(blur) => {
                                scene.backdrop(bounds, clip, radius, blur);
                            }
                        }
                        if !user_disabled && (state.hovered || state.pressed) {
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
                            if !user_disabled && state.hovered && !explicit_state_border {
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
                        let fill = if is_loading {
                            paint.fill
                        } else {
                            ui.button_fill(node, paint.fill)
                        };
                        if ui.motion.transitions && !is_loading && bounds.intersect(clip).is_some()
                        {
                            scene_push_motion(scene, index, scene_paint(scene).len(), None);
                            scene.rounded_rect(bounds, clip, radius, fill);
                        } else if fill.3 != 0 {
                            scene.rounded_rect(bounds, clip, radius, fill);
                        }
                        if paint.sheen.unwrap_or(solid_elevated) && fill.3 != 0 {
                            let [bl, bt, br, bb] = bounds.edges();
                            let bh = bb.saturating_sub(bt);
                            let bw = br.saturating_sub(bl);
                            if bh >= 10 && bw >= 8 {
                                let is_light_fill = fill.luminance() > 0.55;
                                let face_h = (bh / 3).clamp(4, 14);
                                let face_rect = Rect::new(bl, bt, bw, face_h);
                                if let Some(fclip) = face_rect.intersect(clip) {
                                    let face_alpha = if paint.sheen == Some(true) {
                                        if is_light_fill { 48 } else { 26 }
                                    } else if is_light_fill {
                                        32
                                    } else {
                                        18
                                    };
                                    scene.gradient(
                                        bounds,
                                        fclip,
                                        radius,
                                        crate::Gradient::Vertical(
                                            crate::Color(255, 255, 255, face_alpha),
                                            crate::Color(255, 255, 255, 0),
                                        ),
                                    );
                                }
                                let rim_rect = Rect::new(bl, bt, bw, 1);
                                if let Some(sclip) = rim_rect.intersect(clip) {
                                    let rim_col = if paint.sheen == Some(true) {
                                        if is_light_fill {
                                            crate::Color(255, 255, 255, 76)
                                        } else {
                                            crate::Color(255, 255, 255, 30)
                                        }
                                    } else {
                                        colors.top_sheen(fill)
                                    };
                                    scene.gradient(
                                        bounds,
                                        sclip,
                                        radius,
                                        crate::Gradient::Vertical(
                                            rim_col,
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
                    if !user_disabled
                        && ui.hovered_file.is_some()
                        && index >= ui.blocking_overlay().map_or(0, |o| o.first)
                        && extras.as_deref().is_some_and(|ex| ex.accepts_file_drop)
                    {
                        scene.rounded_border(node.bounds, clip, paint.radius, 2, colors.accent);
                    }
                    if is_loading {
                        let ex_ref = extras.as_deref();
                        let [fl, ft, fr, fb] = content_box.edges();
                        let fw = fr.saturating_sub(fl);
                        let fh = fb.saturating_sub(ft);
                        let side = fh
                            .saturating_sub(8)
                            .clamp(12, 18)
                            .min(fw.saturating_sub(2).max(8))
                            .min(fh.saturating_sub(2).max(8));
                        let mx = fl.saturating_add((fw - side) / 2);
                        let my = ft.saturating_add((fh - side) / 2);
                        let spec = super::motion::SpinnerSpec {
                            active: true,
                            variant: ex_ref
                                .map_or(crate::SpinnerVariant::Ring, |ex| ex.spinner_variant),
                            size: side as u16,
                            stroke_q: 0,
                            color: ex_ref.and_then(|ex| ex.spinner_color),
                            track_color: None,
                            secondary_color: None,
                        };
                        self.paint_spinner(
                            scene,
                            ui,
                            node,
                            index,
                            Rect::new(mx, my, side, side),
                            clip,
                            spec,
                            paint.foreground,
                        );
                        continue;
                    }
                    let [l, t, r, b] = content_box.edges();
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
                            && paint.fill.3 == 0
                            && paint.border.is_none()
                            && raw_surface_fx.is_none())
                            || node.leaf.id.role == super::Role::NavigationItem)
                    {
                        let line = if node.leaf.id.role == super::Role::Tab {
                            if ui.layout.groups[node.group].vertical_axis {
                                Rect::new(
                                    l.saturating_add(2),
                                    t.saturating_add(7),
                                    3,
                                    b.saturating_sub(t).saturating_sub(14).max(4),
                                )
                            } else {
                                Rect::new(
                                    l.saturating_add(6),
                                    b.saturating_sub(3),
                                    r.saturating_sub(l).saturating_sub(12),
                                    3,
                                )
                            }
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
                    let trailing_icon = extras.as_deref().and_then(|ex| ex.trailing_icon.as_ref());
                    let shortcut = extras.as_deref().and_then(|ex| ex.shortcut.as_deref());
                    let icon_motion = extras
                        .as_deref()
                        .map_or(IconMotion::None, |ex| ex.icon_motion);
                    let motion_t = if icon_motion != IconMotion::None {
                        ui.button_icon_motion_t(
                            node.leaf.id,
                            !node.leaf.disabled && (state.hovered || state.focused),
                        )
                    } else {
                        0.0
                    };
                    let lead_motion = if trailing_icon.is_some() {
                        IconMotion::None
                    } else {
                        icon_motion
                    };
                    let trail_motion = if trailing_icon.is_some() {
                        icon_motion
                    } else {
                        IconMotion::None
                    };
                    if trailing_icon.is_none() && shortcut.is_none() {
                        if let Some(source) = icon {
                            let default_side = if bh <= 26 { 14 } else { 16 };
                            let side = source
                                .preferred_size(default_side)
                                .min(bh.saturating_sub(2).max(8));
                            let gap = 7;
                            let iy = t.saturating_add((bh - side) / 2);
                            if centered && node.leaf.text.is_empty() {
                                let ix = l.saturating_add((avail_w - side) / 2);
                                self.paint_icon_with_motion(
                                    scene,
                                    Rect::new(ix, iy, side, side),
                                    clip,
                                    source,
                                    style.color,
                                    lead_motion,
                                    motion_t,
                                )?;
                                Rect::new(avail_r, y, 0, 0)
                            } else if centered {
                                let (tw, _) = self.measure(&node.leaf.text, style, None);
                                let group_w = side + gap + tw;
                                let min_x = l.saturating_add(i32::from(pad_x));
                                let ix =
                                    l.saturating_add((avail_w - group_w).max(0) / 2).max(min_x);
                                self.paint_icon_with_motion(
                                    scene,
                                    Rect::new(ix, iy, side, side),
                                    clip,
                                    source,
                                    style.color,
                                    lead_motion,
                                    motion_t,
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
                                self.paint_icon_with_motion(
                                    scene,
                                    Rect::new(ix, iy, side, side),
                                    clip,
                                    source,
                                    style.color,
                                    lead_motion,
                                    motion_t,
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
                    } else {
                        let default_side = if bh <= 26 { 14 } else { 16 };
                        let gap = 7;
                        let kbd_gap = 6;
                        let lead_side = icon.as_ref().map(|s| {
                            s.preferred_size(default_side)
                                .min(bh.saturating_sub(2).max(8))
                        });
                        let trail_side = trailing_icon.map(|s| {
                            s.preferred_size(default_side)
                                .min(bh.saturating_sub(2).max(8))
                        });
                        let (tw, _) = if node.leaf.text.is_empty() {
                            (0, 0)
                        } else {
                            self.measure(&node.leaf.text, style, None)
                        };
                        let kbd_info = shortcut.map(|kbd| {
                            let mut ks = style;
                            ks.size = (style.size.saturating_sub(2)).clamp(10, 13);
                            ks.weight = 600;
                            let (kw, _) = self.measure(kbd, ks, None);
                            let chip_w = kw.saturating_add(10);
                            let chip_h = (ks.line_height() + 2).min(bh.saturating_sub(4).max(12));
                            (kbd, ks, chip_w, chip_h)
                        });
                        let lead_w = lead_side.map_or(0, |s| {
                            if node.leaf.text.is_empty()
                                && trail_side.is_none()
                                && kbd_info.is_none()
                            {
                                s
                            } else {
                                s + gap
                            }
                        });
                        let trail_w = trail_side.map_or(0, |s| {
                            if node.leaf.text.is_empty() && lead_side.is_none() {
                                s
                            } else {
                                gap + s
                            }
                        });
                        let kbd_w = kbd_info.map_or(0, |(_, _, cw, _)| kbd_gap + cw);
                        let total_w = lead_w + tw + trail_w + kbd_w;
                        let paint_kbd = |this: &mut Self,
                                         scene: &mut Scene,
                                         kx: i32,
                                         (kbd, ks, cw, ch): (&str, TextStyle, i32, i32)|
                         -> io::Result<()> {
                            let ky = t.saturating_add((bh - ch) / 2);
                            let kr = Rect::new(kx, ky, cw, ch);
                            scene.rounded_rect(kr, clip, 4, style.color.opacity(32));
                            scene.rounded_rect(kr.inset(1), clip, 3, style.color.opacity(14));
                            let mut k_text = ks;
                            k_text.color = style.color.opacity(225);
                            let klh = k_text.line_height();
                            let krect =
                                Rect::new(kx, ky.saturating_add((ch - klh) / 2), cw, klh.max(1));
                            this.append_centered(scene, kbd, k_text, krect, clip)
                        };
                        if centered {
                            let min_x = l.saturating_add(i32::from(pad_x));
                            let mut cursor =
                                l.saturating_add((avail_w - total_w).max(0) / 2).max(min_x);
                            if let (Some(src), Some(side)) = (icon.as_ref(), lead_side) {
                                let iy = t.saturating_add((bh - side) / 2);
                                self.paint_icon_with_motion(
                                    scene,
                                    Rect::new(cursor, iy, side, side),
                                    clip,
                                    src,
                                    style.color,
                                    lead_motion,
                                    motion_t,
                                )?;
                                cursor = cursor.saturating_add(lead_w);
                            }
                            let text_rect = if node.leaf.text.is_empty() {
                                Rect::new(cursor, y, 0, 0)
                            } else {
                                let max_tw = avail_r
                                    .saturating_sub(cursor)
                                    .saturating_sub(trail_w + kbd_w + i32::from(pad_x))
                                    .max(0);
                                let used_tw = tw.min(max_tw);
                                let tr = Rect::new(cursor, y, used_tw, line_h.max(1));
                                cursor = cursor.saturating_add(used_tw);
                                tr
                            };
                            if let (Some(src), Some(side)) = (trailing_icon, trail_side) {
                                let gap_x = if node.leaf.text.is_empty() && lead_side.is_none() {
                                    0
                                } else {
                                    gap
                                };
                                let tx = cursor.saturating_add(gap_x);
                                let iy = t.saturating_add((bh - side) / 2);
                                self.paint_icon_with_motion(
                                    scene,
                                    Rect::new(tx, iy, side, side),
                                    clip,
                                    src,
                                    style.color,
                                    trail_motion,
                                    motion_t,
                                )?;
                                cursor = tx.saturating_add(side);
                            }
                            if let Some(ki) = kbd_info {
                                paint_kbd(self, scene, cursor.saturating_add(kbd_gap), ki)?;
                            }
                            centered = false;
                            text_rect
                        } else {
                            let mut left_x = l.saturating_add(i32::from(pad_x));
                            if let (Some(src), Some(side)) = (icon.as_ref(), lead_side) {
                                let iy = t.saturating_add((bh - side) / 2);
                                self.paint_icon_with_motion(
                                    scene,
                                    Rect::new(left_x, iy, side, side),
                                    clip,
                                    src,
                                    style.color,
                                    lead_motion,
                                    motion_t,
                                )?;
                                left_x = left_x.saturating_add(side + gap);
                            }
                            let mut right_x = avail_r.saturating_sub(i32::from(pad_x));
                            if let Some(ki) = kbd_info {
                                let kx = right_x.saturating_sub(ki.2);
                                paint_kbd(self, scene, kx, ki)?;
                                right_x = kx.saturating_sub(kbd_gap);
                            }
                            if let (Some(src), Some(side)) = (trailing_icon, trail_side) {
                                let ix = right_x.saturating_sub(side);
                                let iy = t.saturating_add((bh - side) / 2);
                                self.paint_icon_with_motion(
                                    scene,
                                    Rect::new(ix, iy, side, side),
                                    clip,
                                    src,
                                    style.color,
                                    trail_motion,
                                    motion_t,
                                )?;
                                right_x = ix.saturating_sub(gap);
                            }
                            Rect::new(
                                left_x,
                                y,
                                right_x.saturating_sub(left_x).max(0),
                                line_h.max(1),
                            )
                        }
                    }
                }
                Appearance::Checkbox {
                    checked,
                    indeterminate,
                    accent,
                } => {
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
                        *indeterminate,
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
                        &[],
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
                    let stretch =
                        ui.switch_stretch(node.leaf.id, state.pressed, !node.leaf.disabled);
                    paint.switch(scene, style.line_height(), progress, stretch, *accent)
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
        if !ui.motion.exiting_overlays.is_empty() {
            self.paint_exiting_overlays(scene, ui);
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

fn paint_mark_partial(
    scene: &mut Scene,
    bounds: Rect,
    clip: Rect,
    ink: crate::Color,
    scale: f32,
    progress: f32,
) {
    let logical = bounds.right() - bounds.left();
    let side = (logical as f32 * scale).round().max(1.0) as usize;
    let (a, b, c, r2) = if logical == 10 {
        ((2., 3.5), (5., 6.8), (8., 3.5), 0.72)
    } else {
        ((2., 6.), (5., 9.), (10., 3.), 1.)
    };
    let t = progress.clamp(0.0, 1.0);
    let s1 = (t / 0.38).clamp(0.0, 1.0);
    let b1 = (a.0 + (b.0 - a.0) * s1, a.1 + (b.1 - a.1) * s1);
    let has_seg2 = t > 0.38;
    let s2 = ((t - 0.38) / 0.62).clamp(0.0, 1.0);
    let c1 = (b.0 + (c.0 - b.0) * s2, b.1 + (c.1 - b.1) * s2);
    let step = logical as f32 / side as f32;
    let hit = |x: f32, y: f32, (ax, ay): (f32, f32), (bx, by): (f32, f32)| {
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = dx * dx + dy * dy;
        let u = if len2 > 1e-6 {
            (((x - ax) * dx + (y - ay) * dy) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (x - ax - u * dx).powi(2) + (y - ay - u * dy).powi(2) <= r2
    };
    let mut coverage = vec![0_u8; side * side];
    for (idx, pixel) in coverage.iter_mut().enumerate() {
        let mut hits = 0_u16;
        for row in 0..4 {
            for col in 0..4 {
                let px = ((idx % side) as f32 + (col as f32 + 0.5) / 4.0) * step;
                let py = ((idx / side) as f32 + (row as f32 + 0.5) / 4.0) * step;
                if hit(px, py, a, b1) || (has_seg2 && hit(px, py, b, c1)) {
                    hits += 1;
                }
            }
        }
        *pixel = ((hits * 255 + 8) / 16) as u8;
    }
    let left = (bounds.left() as f32 * scale).round() as i32;
    let top = (bounds.top() as f32 * scale).round() as i32;
    scene.scaled_mask(
        Rect::new(left, top, side as i32, side as i32),
        clip,
        scale,
        ink,
        Arc::from(coverage),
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
