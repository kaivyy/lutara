//! Batched scene painter for [`super::hex::HexView`].
//! Performs ONE bounded contiguous `read_range` per visible viewport and places
//! every hex byte and ASCII character on fixed integer column coordinates for
//! laser-straight alignment with zero new font dependencies.
use std::io;

use super::hex::{HexHighlight, HexPane, HexViewNode, byte_to_hex, safe_ascii_byte};
use super::layout::Node;
use crate::core::{Interaction, RectExt, TextStyleExt};
use crate::{Color, Rect, Scene, TextEngine, TextStyle, Ui};

impl TextEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_hex_view(
        &mut self,
        scene: &mut Scene,
        node: &Node,
        index: usize,
        clip: Rect,
        hex: &HexViewNode,
        state: Interaction,
        ui: &Ui,
    ) -> io::Result<()> {
        let Some(visible) = node.bounds.intersect(clip) else {
            return Ok(());
        };
        let theme = node.leaf.theme;
        let colors = theme.colors;
        let style = hex.style;
        let is_light = colors.background.luminance() > 0.4;
        let radius = style.surface.radius.unwrap_or(theme.card_radius.min(10));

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

        let border_ink = if state.focused {
            style.surface.focus.unwrap_or(colors.focus)
        } else {
            style.surface.border.unwrap_or(colors.border)
        };
        let surface_fill = style.surface.fill.unwrap_or(colors.surface);
        let inner_r = radius.saturating_sub(1);
        scene.rounded_rect(node.bounds.inset(1), visible, inner_r, surface_fill);
        if hex.accents.is_some() {
            ui.paint_accents(scene, index);
        }

        let st = ui.hexes.get(node.leaf.id);
        let sr = st.map_or(0, |s| s.scroll_row);
        let g = hex.geometry(node.bounds, sr);

        let header_fill = style.header_fill.unwrap_or_else(|| {
            if is_light {
                colors.background.mix(colors.surface, 120)
            } else {
                colors.surface_elevated
            }
        });
        let divider = style.divider.unwrap_or(colors.border_subtle);
        let offset_ink = style.offset_ink.unwrap_or(colors.muted);
        let hex_ink = style.hex_ink.unwrap_or(colors.foreground);
        let zero_ink = style.zero_ink.unwrap_or_else(|| {
            if is_light {
                colors.muted.mix(surface_fill, 95)
            } else {
                colors.muted.mix(surface_fill, 110)
            }
        });
        let ascii_ink = style.ascii_ink.unwrap_or(colors.foreground);
        let sel_fill = style.selection_fill.unwrap_or_else(|| {
            if is_light {
                surface_fill.mix(colors.accent, 38)
            } else {
                surface_fill.mix(colors.accent, 60)
            }
        });
        let caret_ink = style.caret_color.unwrap_or(colors.accent);
        let zebra = if is_light {
            surface_fill.mix(colors.foreground, 6)
        } else {
            surface_fill.mix(colors.foreground, 8)
        };

        let text_size = if style.compact { 13 } else { 14 };
        let apply_font = |mut ts: TextStyle| -> TextStyle {
            if let Some(fam) = style.font_family {
                ts = ts.family(fam);
            }
            ts
        };
        let hdr_style = apply_font(TextStyle::new(12, offset_ink));
        let off_style = apply_font(TextStyle::new(text_size, offset_ink));
        let mut byte_style = apply_font(TextStyle::new(text_size, hex_ink));
        let mut asc_style = apply_font(TextStyle::new(text_size, ascii_ink));
        let bpr = usize::from(hex.bytes_per_row.max(1));

        // 1. Header strip (Offset | 00 01 ... 0F | ASCII)
        if let Some(hc) = g.header.intersect(visible) {
            scene.rounded_rect(g.inner, hc, inner_r, header_fill);
            let lh = hdr_style.line_height();
            let ty = g
                .header
                .top()
                .saturating_add(((g.header.bottom() - g.header.top()) - lh).max(0) / 2);
            self.append_text(
                scene,
                "OFFSET",
                hdr_style,
                Rect::new(g.offset_x + 8, ty, (g.offset_w - 12).max(1), lh),
                hc,
            )?;
            let mut hdr_pair = [0u8; 2];
            for col in 0..bpr {
                let p = byte_to_hex(col as u8);
                hdr_pair.copy_from_slice(&p);
                let s = std::str::from_utf8(&hdr_pair).unwrap_or("00");
                let cx = g.hex_cell_x(col);
                self.append_centered(
                    scene,
                    s,
                    hdr_style,
                    Rect::new(cx, ty, g.byte_cell_w, lh),
                    hc,
                )?;
            }
            if hex.show_ascii {
                let aw = g.header.right().saturating_sub(g.ascii_x).max(1);
                self.append_text(
                    scene,
                    "ASCII",
                    hdr_style,
                    Rect::new(g.ascii_x, ty, aw, lh),
                    hc,
                )?;
            }
            scene.rect(
                Rect::new(
                    g.header.left(),
                    g.header.bottom().saturating_sub(1),
                    g.header.right() - g.header.left(),
                    1,
                ),
                hc,
                divider,
            );
        }

        // 2. Column vertical dividers across body
        if let Some(bc) = g.body.intersect(visible) {
            // Subtle gutter backdrop for Offset column
            let gutter_bg = if is_light {
                surface_fill.mix(colors.background, 120)
            } else {
                surface_fill.mix(colors.background, 100)
            };
            if let Some(gc) = Rect::new(
                g.offset_x,
                g.body.top(),
                g.offset_w,
                g.body.bottom() - g.body.top(),
            )
            .intersect(bc)
            {
                scene.rounded_rect(g.inner, gc, inner_r, gutter_bg);
            }
            scene.rect(
                Rect::new(
                    g.offset_x + g.offset_w,
                    g.inner.top(),
                    1,
                    g.inner.bottom() - g.inner.top(),
                ),
                visible,
                divider,
            );
            if hex.show_ascii {
                scene.rect(
                    Rect::new(
                        g.ascii_x.saturating_sub(7),
                        g.inner.top(),
                        1,
                        g.inner.bottom() - g.inner.top(),
                    ),
                    visible,
                    divider,
                );
            }

            // 3. ONE bounded contiguous read for the entire visible viewport!
            let mut bytes = vec![0u8; g.visible_byte_count];
            let read_n = if g.visible_byte_count > 0 {
                hex.source.read_range(g.visible_start_byte, &mut bytes)
            } else {
                0
            };

            let rh = i32::from(hex.row_height.max(1));
            let lh = off_style.line_height();
            let caret_off = st.map_or(0, |s| s.caret);
            let caret_nib = st.map_or(0, |s| s.nibble);
            let active_pane = st.map_or(HexPane::Hex, |s| s.pane);
            let selection = st.and_then(|s| s.selection);
            let hover_off = st.and_then(|s| s.hover_offset);
            let pending = st.and_then(|s| s.pending);
            let has_bytes = !hex.source.is_empty();
            let mut off_buf = [0u8; 16];

            for r in 0..g.visible_rows {
                let Some(row_idx) = g.first_row.checked_add(r as u64) else {
                    break;
                };
                if row_idx >= g.total_rows {
                    break;
                }
                let row_start = row_idx.saturating_mul(bpr as u64);
                let y = g.body.top().saturating_add((r as i32).saturating_mul(rh));
                if y >= bc.bottom() {
                    break;
                }
                if row_idx % 2 == 1
                    && let Some(rc) = Rect::new(
                        g.offset_x + g.offset_w + 1,
                        y,
                        g.body.right().saturating_sub(g.offset_x + g.offset_w + 1),
                        rh,
                    )
                    .intersect(bc)
                {
                    scene.rounded_rect(g.inner, rc, inner_r, zebra);
                }

                // Format offset deterministically without heap allocation
                format_hex_offset(row_start, g.offset_digits, &mut off_buf);
                let off_str =
                    std::str::from_utf8(&off_buf[..g.offset_digits]).unwrap_or("00000000");
                let ty = y.saturating_add((rh - lh).max(0) / 2);
                self.append_readout(
                    scene,
                    off_str,
                    off_style,
                    Rect::new(g.offset_x + 4, ty, (g.offset_w - 12).max(1), lh),
                    bc,
                )?;

                for col in 0..bpr {
                    let byte_idx = r * bpr + col;
                    if byte_idx >= read_n {
                        break;
                    }
                    let offset = row_start.saturating_add(col as u64);
                    let raw = bytes[byte_idx];
                    let is_pending = pending.is_some_and(|p| p.offset == offset);
                    let display_byte = pending
                        .filter(|p| p.offset == offset)
                        .map_or(raw, |p| p.draft);
                    let selected = selection.is_some_and(|sel| sel.contains(offset));
                    let is_caret = has_bytes && offset == caret_off;
                    let is_hover = hover_off == Some(offset);
                    let hl = if is_pending {
                        HexHighlight::Modified
                    } else {
                        hex.source.highlight(offset)
                    };

                    let hx = g.hex_cell_x(col);
                    let hex_rect = Rect::new(hx, y + 1, g.byte_cell_w - 2, rh - 2);
                    let asc_rect = Rect::new(g.ascii_cell_x(col), y + 1, g.ascii_cell_w, rh - 2);

                    if selected {
                        scene.rounded_rect(hex_rect, bc, 3, sel_fill);
                        if hex.show_ascii {
                            scene.rect(asc_rect, bc, sel_fill);
                        }
                    } else if is_hover {
                        let hover_bg = if is_light {
                            surface_fill.mix(colors.foreground, 14)
                        } else {
                            surface_fill.mix(colors.foreground, 22)
                        };
                        scene.rounded_rect(hex_rect, bc, 3, hover_bg);
                        if hex.show_ascii {
                            scene.rect(asc_rect, bc, hover_bg);
                        }
                    }

                    // Highlight badge tint for modified/warning/danger bytes
                    let hl_bg = match hl {
                        HexHighlight::None => None,
                        HexHighlight::Modified => Some(if is_light {
                            surface_fill.mix(colors.warning, 42)
                        } else {
                            surface_fill.mix(colors.warning, 66)
                        }),
                        HexHighlight::Accent => Some(sel_fill),
                        HexHighlight::Success => Some(surface_fill.mix(colors.success, 44)),
                        HexHighlight::Warning => Some(surface_fill.mix(colors.warning, 44)),
                        HexHighlight::Danger => Some(surface_fill.mix(colors.danger, 48)),
                    };
                    if let Some(bg) = hl_bg
                        && !selected
                    {
                        scene.rounded_rect(hex_rect, bc, 3, bg);
                    }

                    // Active caret box & nibble underline
                    if is_caret {
                        let hex_active = active_pane == HexPane::Hex;
                        let primary_rect = if hex_active { hex_rect } else { asc_rect };
                        let ghost_rect = if hex_active { asc_rect } else { hex_rect };
                        // Outline active pane byte & show soft companion highlight in other pane
                        scene.rounded_rect(primary_rect, bc, 3, caret_ink);
                        scene.rounded_rect(
                            primary_rect.inset(1),
                            bc,
                            2,
                            if selected { sel_fill } else { surface_fill },
                        );
                        if hex_active {
                            let nib_w = (hex_rect.right() - hex_rect.left() - 4) / 2;
                            let nib_x = hex_rect.left() + 2 + i32::from(caret_nib) * nib_w;
                            scene.rect(
                                Rect::new(
                                    nib_x,
                                    hex_rect.bottom().saturating_sub(3),
                                    nib_w.max(4),
                                    2,
                                ),
                                bc,
                                caret_ink,
                            );
                        }
                        if hex.show_ascii {
                            let ghost_bg = caret_ink.opacity(45);
                            scene.rounded_rect(ghost_rect, bc, 2, ghost_bg);
                        }
                    }

                    // Choose readable ink for hex byte
                    byte_style.color = match hl {
                        HexHighlight::Modified => colors.warning,
                        HexHighlight::Accent => colors.accent_ink(),
                        HexHighlight::Success => colors.success,
                        HexHighlight::Warning => colors.warning,
                        HexHighlight::Danger => colors.danger,
                        HexHighlight::None => {
                            if display_byte == 0 {
                                zero_ink
                            } else {
                                hex_ink
                            }
                        }
                    };
                    let pair = byte_to_hex(display_byte);
                    let hstr = std::str::from_utf8(&pair).unwrap_or("00");
                    self.append_centered(
                        scene,
                        hstr,
                        byte_style,
                        Rect::new(hx, ty, g.byte_cell_w - 2, lh),
                        bc,
                    )?;

                    if hex.show_ascii {
                        let ch_byte = [safe_ascii_byte(display_byte)];
                        let printable = (0x20..=0x7E).contains(&display_byte);
                        asc_style.color = if is_pending {
                            colors.warning
                        } else if printable {
                            ascii_ink
                        } else {
                            zero_ink
                        };
                        let astr = std::str::from_utf8(&ch_byte).unwrap_or(".");
                        self.append_centered(
                            scene,
                            astr,
                            asc_style,
                            Rect::new(g.ascii_cell_x(col), ty, g.ascii_cell_w, lh),
                            bc,
                        )?;
                    }
                }
            }
        }

        // 4. Vertical scrollbar
        if let Some(sb) = g.scrollbar
            && let Some(sc) = sb.intersect(visible)
        {
            scene.rounded_rect(g.inner, sc, inner_r, colors.secondary);
            let track_h = sb.bottom().saturating_sub(sb.top()).max(1) as u64;
            let full_rows = (g.body.bottom().saturating_sub(g.body.top())
                / i32::from(hex.row_height.max(1)))
            .max(1) as u64;
            let th = ((track_h as u128 * full_rows as u128) / g.total_rows.max(1) as u128)
                .clamp(22, track_h as u128) as i32;
            let travel = (track_h as i32).saturating_sub(th).max(0) as u128;
            let ty = if g.max_first_row > 0 {
                ((g.first_row as u128 * travel) / g.max_first_row as u128) as i32
            } else {
                0
            };
            let thumb_ink = if state.focused {
                colors.muted.mix(colors.focus, 90)
            } else {
                colors.muted
            };
            scene.rounded_rect(
                Rect::new(
                    sb.left() + 2,
                    sb.top() + ty,
                    (sb.right() - sb.left() - 4).max(4),
                    th,
                ),
                sc,
                3,
                thumb_ink,
            );
        }

        // 5. Outer rounded frame drawn last so headers, gutters, and dividers never clip corners.
        scene.rounded_border(node.bounds, visible, radius, 1, border_ink);

        Ok(())
    }
}

fn format_hex_offset(mut value: u64, digits: usize, out: &mut [u8; 16]) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let d = digits.min(16);
    for i in (0..d).rev() {
        out[i] = HEX[(value & 0x0F) as usize];
        value >>= 4;
    }
}
