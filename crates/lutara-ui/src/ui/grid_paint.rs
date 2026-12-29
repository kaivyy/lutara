//! Batched scene painter for [`super::grid::DataGrid`].
//! Emits only visible + frozen cells directly into `Scene` with a single reused
//! scratch `String` (zero per-cell widgets and zero per-cell string allocations).
use std::io;

use super::grid::{
    CellAlign, CellContent, CellCoord, CellTone, DataGridNode, GridGeometry, SortDirection,
};
use super::layout::Node;
use crate::core::{Interaction, RectExt, TextStyleExt};
use crate::{Color, Rect, Scene, TextEngine, TextStyle, Ui};

impl TextEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_data_grid(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        index: usize,
        clip: Rect,
        grid: &DataGridNode,
        state: Interaction,
        ui: &Ui,
    ) -> io::Result<()> {
        let Some(visible) = node.bounds.intersect(clip) else {
            return Ok(());
        };
        let theme = node.leaf.theme;
        let colors = theme.colors;
        let style = grid.style;
        let is_light = colors.background.luminance() > 0.4;
        let radius = style.surface.radius.unwrap_or(theme.card_radius.min(10));

        // Optional outer container elevation shadow (never per cell)
        if let Some(elev) = style.surface.elevation.filter(|&e| e > 0) {
            let shadow_alpha = if is_light { 34 } else { 96 };
            let drop = crate::core::rect_from_edges(
                node.bounds.left(),
                node.bounds.top().saturating_add(3),
                node.bounds.right(),
                node.bounds.bottom().saturating_add(3),
            );
            scene.shadow(drop, clip, radius, elev, Color(0, 0, 0, shadow_alpha));
        }

        // Outer frame border + surface fill
        let border_ink = if state.focused {
            style.surface.focus.unwrap_or(colors.focus)
        } else {
            style.surface.border.unwrap_or(colors.border)
        };
        let surface_fill = style.surface.fill.unwrap_or(colors.surface);
        let inner_r = radius.saturating_sub(1);
        scene.rounded_rect(node.bounds.inset(1), visible, inner_r, surface_fill);
        if grid.accents.is_some() {
            ui.paint_accents(scene, index);
        }

        let st = ui.grids.get(node.leaf.id);
        let (sx, sy) = st.map_or((0, 0), |s| (s.scroll_x, s.scroll_y));
        let g = grid.geometry(node.bounds, sx, sy);

        let gridline = style.gridline.unwrap_or(colors.border_subtle);
        let frozen_div = style.frozen_divider.unwrap_or_else(|| {
            if is_light {
                colors.border.mix(colors.foreground, 48)
            } else {
                colors.border.mix(colors.foreground, 72)
            }
        });
        let header_fill = style.header_fill.unwrap_or_else(|| {
            if is_light {
                colors.background.mix(colors.surface, 120)
            } else {
                colors.surface_elevated
            }
        });
        let header_ink = style.header_text.unwrap_or(colors.foreground);
        let zebra_fill = style.zebra_fill.unwrap_or_else(|| {
            if is_light {
                surface_fill.mix(colors.foreground, 6)
            } else {
                surface_fill.mix(colors.foreground, 8)
            }
        });
        let row_hdr_fill = style.row_header_fill.unwrap_or(header_fill);
        let sel_fill = style.selection_fill.unwrap_or_else(|| {
            if is_light {
                surface_fill.mix(colors.accent, 34)
            } else {
                surface_fill.mix(colors.accent, 54)
            }
        });
        let sel_border = style.selection_border.unwrap_or(colors.accent);
        let hover_fill = style.hover_fill.unwrap_or_else(|| {
            if is_light {
                surface_fill.mix(colors.foreground, 12)
            } else {
                surface_fill.mix(colors.foreground, 18)
            }
        });

        let base_size = if style.compact {
            theme.typography.small.saturating_add(1)
        } else {
            theme.typography.body.saturating_sub(2).max(13)
        };
        let apply_font = |mut ts: TextStyle| -> TextStyle {
            if let Some(fam) = grid.font_family {
                ts = ts.family(fam);
            }
            ts
        };
        let cell_text = apply_font(TextStyle::new(base_size, colors.foreground));
        let header_text = apply_font(TextStyle::new(
            base_size.saturating_sub(1).max(12),
            header_ink,
        ));
        let muted_text = apply_font(TextStyle::new(
            base_size.saturating_sub(1).max(12),
            colors.muted,
        ));

        let mut scratch = String::with_capacity(64);

        // Helper closure-free pass for painting one non-overlapping quadrant of cells
        let mut paint_quadrant = |engine: &mut Self,
                                  rows: std::ops::Range<usize>,
                                  cols: std::ops::Range<usize>,
                                  region: Rect,
                                  frozen_tint: bool|
         -> io::Result<()> {
            let Some(q_clip) = region.intersect(visible) else {
                return Ok(());
            };
            let focus_cell = st.and_then(|s| s.focus);
            let hover_cell = st.and_then(|s| s.hover_cell);
            let edit = st.and_then(|s| s.edit.as_ref());

            let mut cur_top = if rows.start < rows.end {
                grid.row_heights.top_of(rows.start, grid.row_height)
            } else {
                0
            };
            for r in rows {
                let row_top = cur_top;
                let row_h = i32::from(grid.row_heights.height_of(r, grid.row_height));
                cur_top = cur_top.saturating_add(row_h.max(0) as u64);
                let y = if r < g.frozen_rows {
                    g.corner_cells.top().saturating_add(row_top as i32)
                } else {
                    let rel = row_top as i128 - g.frozen_h as i128 - g.scroll_y as i128;
                    g.body_cells.top().saturating_add(rel as i32)
                };
                let row_rect = Rect::new(q_clip.left(), y, q_clip.right() - q_clip.left(), row_h);
                if let Some(row_clip) = row_rect.intersect(q_clip) {
                    if frozen_tint {
                        let f_bg = if is_light {
                            surface_fill.mix(colors.accent, 10)
                        } else {
                            surface_fill.mix(colors.accent, 18)
                        };
                        scene.rounded_rect(g.inner, row_clip, inner_r, f_bg);
                    } else if r % 2 == 1 {
                        scene.rounded_rect(g.inner, row_clip, inner_r, zebra_fill);
                    }
                    if hover_cell.is_some_and(|h| h.row == r) {
                        scene.rounded_rect(g.inner, row_clip, inner_r, hover_fill);
                    }
                }
                // Horizontal hairline
                scene.rect(
                    Rect::new(
                        q_clip.left(),
                        y.saturating_add(row_h - 1),
                        q_clip.right() - q_clip.left(),
                        1,
                    ),
                    q_clip,
                    gridline,
                );

                for c in cols.clone() {
                    let col_left = grid.col_offsets[c];
                    let col_w = (grid.col_offsets[c + 1] - col_left) as i32;
                    let x = if c < g.frozen_cols {
                        g.corner_cells.left().saturating_add(col_left as i32)
                    } else {
                        let rel = col_left as i128 - g.frozen_w as i128 - g.scroll_x as i128;
                        g.body_cells.left().saturating_add(rel as i32)
                    };
                    let cell_rect = Rect::new(x, y, col_w, row_h);
                    let Some(cell_clip) = cell_rect.intersect(q_clip) else {
                        continue;
                    };
                    let coord = CellCoord::new(r, c);
                    let selected = st.is_some_and(|s| s.is_selected(coord));
                    let focused = focus_cell == Some(coord);
                    let is_editing = edit.is_some_and(|e| e.coord == coord);

                    let meta = &grid.columns[c];
                    let mut content = CellContent::new(&mut scratch, meta.align, meta.editable);
                    grid.source.cell(r, c, &mut content);

                    // Cell background tint (custom tone or selection)
                    if let CellTone::Custom { bg: Some(bg), .. } = content.tone {
                        scene.rect(
                            Rect::new(x, y, col_w.saturating_sub(1), row_h.saturating_sub(1)),
                            cell_clip,
                            bg,
                        );
                    }
                    if selected {
                        scene.rect(
                            Rect::new(x, y, col_w.saturating_sub(1), row_h.saturating_sub(1)),
                            cell_clip,
                            sel_fill,
                        );
                    }

                    // Vertical gridline
                    scene.rect(
                        Rect::new(x.saturating_add(col_w - 1), y, 1, row_h),
                        q_clip,
                        gridline,
                    );

                    // Active inline cell edit rendering
                    if is_editing && let Some(ed) = edit {
                        let edit_box = cell_rect.inset(1);
                        scene.rounded_rect(edit_box, cell_clip, 4, sel_border);
                        scene.rounded_rect(edit_box.inset(2), cell_clip, 2, colors.input_surface());
                        let pad = 6;
                        let line_h = cell_text.line_height();
                        let ty = y.saturating_add((row_h - line_h).max(0) / 2);
                        let tbox = Rect::new(
                            x.saturating_add(pad),
                            ty,
                            col_w.saturating_sub(pad * 2).max(1),
                            line_h,
                        );
                        engine.append_field(
                            scene,
                            &ed.draft,
                            cell_text,
                            tbox,
                            cell_clip,
                            Some((ed.caret, sel_border)),
                        )?;
                        continue;
                    }

                    // Optional inline progress bar (with right-aligned percentage readout when room permits)
                    if let Some(pct) = content.progress {
                        let pad = 8;
                        let show_label = col_w >= 96 && !content.as_str().is_empty();
                        let label_w = if show_label { 38 } else { 0 };
                        let bar_w = col_w.saturating_sub(pad * 2 + label_w).max(8);
                        let bar_y = y.saturating_add((row_h - 6) / 2);
                        let track = Rect::new(x.saturating_add(pad), bar_y, bar_w, 6);
                        scene.rounded_rect(track, cell_clip, 3, colors.secondary);
                        let fill_w = (i64::from(bar_w) * i64::from(pct) / 100) as i32;
                        if fill_w > 0 {
                            scene.rounded_rect(
                                Rect::new(track.left(), bar_y, fill_w.max(4).min(bar_w), 6),
                                cell_clip,
                                3,
                                colors.accent,
                            );
                        }
                        if show_label {
                            let ts =
                                TextStyle::new(base_size.saturating_sub(1).max(11), colors.muted);
                            let lh = ts.line_height();
                            let ty = y.saturating_add((row_h - lh).max(0) / 2);
                            let tbox = Rect::new(
                                x.saturating_add(col_w - pad - label_w + 4),
                                ty,
                                (label_w - 4).max(1),
                                lh,
                            );
                            engine.append_readout(scene, content.as_str(), ts, tbox, cell_clip)?;
                        }
                    } else if let Some(variant) = content.badge {
                        // Pill badge inside cell
                        let (bg, fg, brd) = crate::core::resolve_badge(variant, theme);
                        let bh = (row_h - 8).clamp(16, 22);
                        let bw = (col_w - 14).max(24);
                        let bx = x.saturating_add(7);
                        let by = y.saturating_add((row_h - bh) / 2);
                        let pill = Rect::new(bx, by, bw, bh);
                        let pr = (bh / 2) as u8;
                        if let Some(b) = brd {
                            scene.rounded_rect(pill, cell_clip, pr, b);
                            scene.rounded_rect(pill.inset(1), cell_clip, pr.saturating_sub(1), bg);
                        } else {
                            scene.rounded_rect(pill, cell_clip, pr, bg);
                        }
                        let bstyle = TextStyle::new(base_size.saturating_sub(2).max(11), fg);
                        let lh = bstyle.line_height();
                        let ty = by.saturating_add((bh - lh).max(0) / 2);
                        engine.append_centered(
                            scene,
                            content.as_str(),
                            bstyle,
                            Rect::new(bx + 4, ty, (bw - 8).max(1), lh),
                            cell_clip,
                        )?;
                    } else {
                        let ink = match content.tone {
                            CellTone::Default => colors.foreground,
                            CellTone::Muted => colors.muted,
                            CellTone::Accent => colors.accent_ink(),
                            CellTone::Success => colors.success,
                            CellTone::Warning => colors.warning,
                            CellTone::Danger => colors.danger,
                            CellTone::Custom { fg, .. } => fg,
                        };
                        let mut ts = cell_text;
                        ts.color = ink;
                        let pad = 8;
                        let lh = ts.line_height();
                        let ty = y.saturating_add((row_h - lh).max(0) / 2);
                        let tbox = Rect::new(
                            x.saturating_add(pad),
                            ty,
                            col_w.saturating_sub(pad * 2).max(1),
                            lh,
                        );
                        match content.align {
                            CellAlign::Left => {
                                engine.append_text(scene, content.as_str(), ts, tbox, cell_clip)?;
                            }
                            CellAlign::Right => {
                                engine.append_readout(
                                    scene,
                                    content.as_str(),
                                    ts,
                                    tbox,
                                    cell_clip,
                                )?;
                            }
                            CellAlign::Center => {
                                engine.append_centered(
                                    scene,
                                    content.as_str(),
                                    ts,
                                    tbox,
                                    cell_clip,
                                )?;
                            }
                        }
                    }

                    // Crisp focus ring on the active cell
                    if focused {
                        let r_edge = cell_rect.inset(1);
                        scene.rect(
                            Rect::new(
                                r_edge.left(),
                                r_edge.top(),
                                r_edge.right() - r_edge.left(),
                                2,
                            ),
                            cell_clip,
                            sel_border,
                        );
                        scene.rect(
                            Rect::new(
                                r_edge.left(),
                                r_edge.bottom().saturating_sub(2),
                                r_edge.right() - r_edge.left(),
                                2,
                            ),
                            cell_clip,
                            sel_border,
                        );
                        scene.rect(
                            Rect::new(
                                r_edge.left(),
                                r_edge.top(),
                                2,
                                r_edge.bottom() - r_edge.top(),
                            ),
                            cell_clip,
                            sel_border,
                        );
                        scene.rect(
                            Rect::new(
                                r_edge.right().saturating_sub(2),
                                r_edge.top(),
                                2,
                                r_edge.bottom() - r_edge.top(),
                            ),
                            cell_clip,
                            sel_border,
                        );
                    }
                }
            }
            Ok(())
        };

        // 1. Paint 4 cell quadrants in strict back-to-front painter order (zero duplicate cells!)
        paint_quadrant(
            self,
            g.scroll_rows.clone(),
            g.scroll_cols.clone(),
            g.body_cells,
            false,
        )?;
        if g.frozen_cols > 0 {
            paint_quadrant(
                self,
                g.scroll_rows.clone(),
                0..g.frozen_cols,
                g.frozen_col_cells,
                true,
            )?;
        }
        if g.frozen_rows > 0 {
            paint_quadrant(
                self,
                0..g.frozen_rows,
                g.scroll_cols.clone(),
                g.frozen_row_cells,
                true,
            )?;
        }
        if g.frozen_rows > 0 && g.frozen_cols > 0 {
            paint_quadrant(
                self,
                0..g.frozen_rows,
                0..g.frozen_cols,
                g.corner_cells,
                true,
            )?;
        }

        // 2. Row number headers (frozen + scrolling)
        if grid.show_row_numbers {
            for (rows, region) in [
                (g.scroll_rows.clone(), g.scroll_row_headers),
                (0..g.frozen_rows, g.frozen_row_headers),
            ] {
                if let Some(rc) = region.intersect(visible) {
                    scene.rounded_rect(g.inner, rc, inner_r, row_hdr_fill);
                    let mut cur_top = if rows.start < rows.end {
                        grid.row_heights.top_of(rows.start, grid.row_height)
                    } else {
                        0
                    };
                    for r in rows {
                        let row_top = cur_top;
                        let row_h = i32::from(grid.row_heights.height_of(r, grid.row_height));
                        cur_top = cur_top.saturating_add(row_h.max(0) as u64);
                        let y = if r < g.frozen_rows {
                            g.corner_cells.top().saturating_add(row_top as i32)
                        } else {
                            let rel = row_top as i128 - g.frozen_h as i128 - g.scroll_y as i128;
                            g.body_cells.top().saturating_add(rel as i32)
                        };
                        use std::fmt::Write as _;
                        scratch.clear();
                        let _ = write!(&mut scratch, "{}", r + 1);
                        let lh = muted_text.line_height();
                        let ty = y.saturating_add((row_h - lh).max(0) / 2);
                        let tbox = Rect::new(
                            region.left() + 4,
                            ty,
                            (region.right() - region.left() - 10).max(1),
                            lh,
                        );
                        self.append_readout(scene, &scratch, muted_text, tbox, rc)?;
                        scene.rect(
                            Rect::new(
                                region.left(),
                                y + row_h - 1,
                                region.right() - region.left(),
                                1,
                            ),
                            rc,
                            gridline,
                        );
                    }
                    scene.rect(
                        Rect::new(
                            region.right().saturating_sub(1),
                            region.top(),
                            1,
                            region.bottom() - region.top(),
                        ),
                        rc,
                        frozen_div,
                    );
                }
            }
        }

        // 3. Column headers (scrolling + frozen + corner)
        if grid.header_height > 0 {
            let mut paint_headers = |engine: &mut Self,
                                     cols: std::ops::Range<usize>,
                                     region: Rect|
             -> io::Result<()> {
                let Some(hc) = region.intersect(visible) else {
                    return Ok(());
                };
                scene.rounded_rect(g.inner, hc, inner_r, header_fill);
                let hover_h = st.and_then(|s| s.hover_header);
                for c in cols {
                    let col_left = grid.col_offsets[c];
                    let col_w = (grid.col_offsets[c + 1] - col_left) as i32;
                    let x = if c < g.frozen_cols {
                        g.frozen_col_headers.left().saturating_add(col_left as i32)
                    } else {
                        let rel = col_left as i128 - g.frozen_w as i128 - g.scroll_x as i128;
                        g.scroll_col_headers.left().saturating_add(rel as i32)
                    };
                    let hrect = Rect::new(x, region.top(), col_w, region.bottom() - region.top());
                    let Some(cclip) = hrect.intersect(hc) else {
                        continue;
                    };
                    if hover_h == Some(c) {
                        scene.rounded_rect(g.inner, cclip, inner_r, hover_fill);
                    }
                    let meta = &grid.columns[c];
                    scratch.clear();
                    scratch.push_str(&meta.title);
                    match meta.sort {
                        SortDirection::Ascending => scratch.push_str(" ^"),
                        SortDirection::Descending => scratch.push_str(" v"),
                        SortDirection::None => {}
                    }
                    if meta.filtered {
                        scratch.push_str(" *");
                    }
                    let lh = header_text.line_height();
                    let ty = region
                        .top()
                        .saturating_add(((region.bottom() - region.top()) - lh).max(0) / 2);
                    let tbox = Rect::new(x + 8, ty, (col_w - 16).max(1), lh);
                    match meta.align {
                        CellAlign::Right => {
                            engine.append_readout(scene, &scratch, header_text, tbox, cclip)?;
                        }
                        CellAlign::Center => {
                            engine.append_centered(scene, &scratch, header_text, tbox, cclip)?;
                        }
                        CellAlign::Left => {
                            engine.append_text(scene, &scratch, header_text, tbox, cclip)?;
                        }
                    }
                    scene.rect(
                        Rect::new(
                            x + col_w - 1,
                            region.top() + 5,
                            1,
                            (region.bottom() - region.top() - 10).max(1),
                        ),
                        hc,
                        gridline,
                    );
                }
                scene.rect(
                    Rect::new(
                        region.left(),
                        region.bottom().saturating_sub(1),
                        region.right() - region.left(),
                        1,
                    ),
                    hc,
                    frozen_div,
                );
                Ok(())
            };
            paint_headers(self, g.scroll_cols.clone(), g.scroll_col_headers)?;
            if g.frozen_cols > 0 {
                paint_headers(self, 0..g.frozen_cols, g.frozen_col_headers)?;
            }
            if let Some(cc) = g.corner_header.intersect(visible) {
                scene.rounded_rect(g.inner, cc, inner_r, header_fill);
                let lh = muted_text.line_height();
                let ty = g.corner_header.top().saturating_add(
                    ((g.corner_header.bottom() - g.corner_header.top()) - lh).max(0) / 2,
                );
                self.append_centered(
                    scene,
                    "#",
                    muted_text,
                    Rect::new(
                        g.corner_header.left(),
                        ty,
                        g.corner_header.right() - g.corner_header.left(),
                        lh,
                    ),
                    cc,
                )?;
                scene.rect(
                    Rect::new(
                        g.corner_header.left(),
                        g.corner_header.bottom().saturating_sub(1),
                        g.corner_header.right() - g.corner_header.left(),
                        1,
                    ),
                    cc,
                    frozen_div,
                );
                scene.rect(
                    Rect::new(
                        g.corner_header.right().saturating_sub(1),
                        g.corner_header.top(),
                        1,
                        g.corner_header.bottom() - g.corner_header.top(),
                    ),
                    cc,
                    frozen_div,
                );
            }
        }

        // 4. Crisp frozen pane dividers (with subtle 3px depth strip)
        paint_frozen_dividers(scene, &g, visible, frozen_div, is_light);

        // 5. Scrollbars (vertical & horizontal)
        paint_scrollbars(
            scene,
            &g,
            visible,
            inner_r,
            colors.secondary,
            colors.muted,
            state.focused,
            colors.focus,
        );

        // 6. Outer rounded frame drawn last so headers, cells, and dividers never clip corners.
        scene.rounded_border(node.bounds, visible, radius, 1, border_ink);

        Ok(())
    }
}

fn paint_frozen_dividers(
    scene: &mut Scene,
    g: &GridGeometry,
    visible: Rect,
    divider: Color,
    is_light: bool,
) {
    let shade = if is_light {
        Color(15, 23, 42, 16)
    } else {
        Color(0, 0, 0, 56)
    };
    if g.frozen_cols > 0 {
        let x = g.body_cells.left();
        let top = g.inner.top();
        let h = g.body_cells.bottom().saturating_sub(top).max(0);
        scene.rect(Rect::new(x.saturating_sub(1), top, 2, h), visible, divider);
        scene.rect(Rect::new(x + 1, top, 3, h), visible, shade);
    }
    if g.frozen_rows > 0 {
        let y = g.body_cells.top();
        let left = g.inner.left();
        let w = g.body_cells.right().saturating_sub(left).max(0);
        scene.rect(Rect::new(left, y.saturating_sub(1), w, 2), visible, divider);
        scene.rect(Rect::new(left, y + 1, w, 3), visible, shade);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_scrollbars(
    scene: &mut Scene,
    g: &GridGeometry,
    visible: Rect,
    inner_r: u8,
    track: Color,
    thumb_idle: Color,
    focused: bool,
    focus_ink: Color,
) {
    let thumb_color = if focused {
        thumb_idle.mix(focus_ink, 90)
    } else {
        thumb_idle
    };
    if let Some(v) = g.v_scrollbar
        && let Some(vc) = v.intersect(visible)
    {
        scene.rounded_rect(g.inner, vc, inner_r, track);
        let track_h = v.bottom().saturating_sub(v.top()).max(1) as u64;
        let view_h = g
            .body_cells
            .bottom()
            .saturating_sub(g.body_cells.top())
            .max(1) as u64;
        let total = g.scroll_content_h.max(view_h);
        let th =
            ((track_h as u128 * view_h as u128) / total as u128).clamp(22, track_h as u128) as i32;
        let travel = (track_h as i32).saturating_sub(th).max(0) as u128;
        let ty = if g.max_scroll_y > 0 {
            ((g.scroll_y as u128 * travel) / g.max_scroll_y as u128) as i32
        } else {
            0
        };
        scene.rounded_rect(
            Rect::new(
                v.left() + 2,
                v.top() + ty,
                (v.right() - v.left() - 4).max(4),
                th,
            ),
            vc,
            3,
            thumb_color,
        );
    }
    if let Some(h) = g.h_scrollbar
        && let Some(hc) = h.intersect(visible)
    {
        scene.rounded_rect(g.inner, hc, inner_r, track);
        let track_w = h.right().saturating_sub(h.left()).max(1) as u64;
        let view_w = g
            .body_cells
            .right()
            .saturating_sub(g.body_cells.left())
            .max(1) as u64;
        let total = g.scroll_content_w.max(view_w);
        let tw =
            ((track_w as u128 * view_w as u128) / total as u128).clamp(22, track_w as u128) as i32;
        let travel = (track_w as i32).saturating_sub(tw).max(0) as u128;
        let tx = if g.max_scroll_x > 0 {
            ((g.scroll_x as u128 * travel) / g.max_scroll_x as u128) as i32
        } else {
            0
        };
        scene.rounded_rect(
            Rect::new(
                h.left() + tx,
                h.top() + 2,
                tw,
                (h.bottom() - h.top() - 4).max(4),
            ),
            hc,
            3,
            thumb_color,
        );
    }
}
