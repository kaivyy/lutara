//! Virtualized native hex viewer and editor over 64-bit logical byte offsets.
//! Reads only the visible viewport slice via a single bounded contiguous read
//! per frame, supporting logical sources up to and beyond 1 GiB without loading
//! the binary into framework memory.
use std::sync::Arc;

use super::{
    ElementId, Key, KeyState, Role, Ui, accents::Accents, components::Appearance, layout::Node,
};
use crate::core::RectExt;
use crate::{Color, Rect, SurfaceStyle};

pub const HEX_CLIPBOARD_MAX_BYTES: usize = 4_096;
pub const HEX_MAX_READ_BYTES: usize = 8_192;
const SCROLLBAR_W: i32 = 10;

/// Active sub-pane within a unified [`HexView`]. Both panes share one document
/// and one logical byte selection range.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HexPane {
    #[default]
    Hex,
    Ascii,
}

/// Optional semantic highlight tag returned per byte by [`HexSource::highlight`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HexHighlight {
    #[default]
    None,
    Modified,
    Accent,
    Success,
    Warning,
    Danger,
}

/// Application-owned lazy byte source for [`HexView`].
pub trait HexSource: Send + Sync {
    fn len(&self) -> u64;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Fill `dst` with bytes starting at logical `offset`, returning bytes read.
    /// Called with one bounded contiguous slice per visible viewport.
    fn read_range(&self, offset: u64, dst: &mut [u8]) -> usize;
    fn revision(&self) -> u64 {
        0
    }
    fn highlight(&self, _offset: u64) -> HexHighlight {
        HexHighlight::None
    }
}

/// Beginner-friendly owned byte buffer implementing [`HexSource`].
#[derive(Clone, Debug)]
pub struct BytesHexSource {
    bytes: Vec<u8>,
    revision: u64,
}

impl BytesHexSource {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { bytes, revision: 0 }
    }

    pub fn with_revision(mut self, revision: u64) -> Self {
        self.revision = revision;
        self
    }
}

impl HexSource for BytesHexSource {
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read_range(&self, offset: u64, dst: &mut [u8]) -> usize {
        let Ok(start) = usize::try_from(offset) else {
            return 0;
        };
        if start >= self.bytes.len() {
            return 0;
        }
        let avail = &self.bytes[start..];
        let n = avail.len().min(dst.len());
        dst[..n].copy_from_slice(&avail[..n]);
        n
    }

    fn revision(&self) -> u64 {
        self.revision
    }
}

/// Compact logical byte selection range `[start, end]` (inclusive).
/// Selecting 100 MiB occupies 16 bytes with zero per-byte allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HexSelection {
    pub anchor: u64,
    pub focus: u64,
}

impl HexSelection {
    pub const fn single(offset: u64) -> Self {
        Self {
            anchor: offset,
            focus: offset,
        }
    }

    pub const fn range(start: u64, end: u64) -> Self {
        Self {
            anchor: start,
            focus: end,
        }
    }

    pub const fn bounds(self) -> (u64, u64) {
        if self.anchor <= self.focus {
            (self.anchor, self.focus)
        } else {
            (self.focus, self.anchor)
        }
    }

    pub const fn contains(self, offset: u64) -> bool {
        let (lo, hi) = self.bounds();
        offset >= lo && offset <= hi
    }
}

/// Visual styling overrides for [`HexView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HexStyle {
    pub surface: SurfaceStyle,
    pub header_fill: Option<Color>,
    pub offset_ink: Option<Color>,
    pub hex_ink: Option<Color>,
    pub zero_ink: Option<Color>,
    pub ascii_ink: Option<Color>,
    pub selection_fill: Option<Color>,
    pub caret_color: Option<Color>,
    pub divider: Option<Color>,
    pub compact: bool,
}

impl HexStyle {
    pub const fn new() -> Self {
        Self {
            surface: SurfaceStyle::new(),
            header_fill: None,
            offset_ink: None,
            hex_ink: None,
            zero_ink: None,
            ascii_ink: None,
            selection_fill: None,
            caret_color: None,
            divider: None,
            compact: false,
        }
    }

    pub const fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub const fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = surface;
        self
    }

    pub const fn inks(mut self, offset: Color, hex: Color, zero: Color, ascii: Color) -> Self {
        self.offset_ink = Some(offset);
        self.hex_ink = Some(hex);
        self.zero_ink = Some(zero);
        self.ascii_ink = Some(ascii);
        self
    }

    pub const fn selection(mut self, fill: Color, caret: Color) -> Self {
        self.selection_fill = Some(fill);
        self.caret_color = Some(caret);
        self
    }
}

/// Application proposals emitted by [`HexView`] interactions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HexEvent {
    ScrollChanged {
        first_row: u64,
    },
    CaretMoved {
        offset: u64,
        nibble: u8,
        pane: HexPane,
    },
    SelectionChanged {
        range: Option<(u64, u64)>,
    },
    ByteEdited {
        offset: u64,
        old: u8,
        new: u8,
    },
    EditCancelled {
        offset: u64,
    },
    CopyRequested {
        text: String,
        truncated: bool,
    },
}

/// Demand-driven semantic snapshot for a [`HexView`] (never dumps arbitrary binary payloads).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HexSemantic {
    pub total_bytes: u64,
    pub bytes_per_row: u8,
    pub visible_range: (u64, u64),
    pub caret_offset: u64,
    pub nibble: u8,
    pub pane: HexPane,
    pub selection: Option<(u64, u64)>,
    pub read_only: bool,
    pub editing: Option<u64>,
}

/// Virtualized native hex viewer and editor component builder.
pub struct HexView {
    pub(super) key: &'static str,
    pub(super) label: String,
    pub(super) source: Arc<dyn HexSource>,
    pub(super) height: u16,
    pub(super) row_height: u16,
    pub(super) bytes_per_row: u8,
    pub(super) editable: bool,
    pub(super) show_header: bool,
    pub(super) show_ascii: bool,
    pub(super) scroll_row: Option<u64>,
    pub(super) caret: Option<u64>,
    pub(super) selection: Option<HexSelection>,
    pub(super) pane: Option<HexPane>,
    pub(super) style: HexStyle,
    pub(super) font_family: Option<&'static str>,
    pub(super) accents: Option<Box<Accents>>,
    pub(super) disabled: bool,
}

impl HexView {
    pub fn new(key: &'static str, label: impl Into<String>, source: Arc<dyn HexSource>) -> Self {
        Self {
            key,
            label: label.into(),
            source,
            height: 320,
            row_height: 22,
            bytes_per_row: 16,
            editable: false,
            show_header: true,
            show_ascii: true,
            scroll_row: None,
            caret: None,
            selection: None,
            pane: None,
            style: HexStyle::new(),
            font_family: None,
            accents: None,
            disabled: false,
        }
    }

    pub fn height(mut self, pixels: u16) -> Self {
        self.height = pixels.max(64);
        self
    }

    pub fn row_height(mut self, pixels: u16) -> Self {
        self.row_height = pixels.clamp(18, 48);
        self
    }

    pub fn bytes_per_row(mut self, count: u8) -> Self {
        self.bytes_per_row = count.clamp(1, 32);
        self
    }

    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    pub fn show_header(mut self, show: bool) -> Self {
        self.show_header = show;
        self
    }

    pub fn show_ascii(mut self, show: bool) -> Self {
        self.show_ascii = show;
        self
    }

    pub fn scroll_row(mut self, first_row: u64) -> Self {
        self.scroll_row = Some(first_row);
        self
    }

    pub fn caret(mut self, offset: u64) -> Self {
        self.caret = Some(offset);
        self
    }

    pub fn selection(mut self, selection: HexSelection) -> Self {
        self.selection = Some(selection);
        self
    }

    pub fn pane(mut self, pane: HexPane) -> Self {
        self.pane = Some(pane);
        self
    }

    pub fn style(mut self, style: HexStyle) -> Self {
        if style.compact && self.row_height == 22 {
            self.row_height = 20;
        }
        self.style = style;
        self
    }

    /// Set a custom font family for offsets, hex bytes, and ASCII columns without breaking `HexStyle` literals.
    pub fn font_family(mut self, family: &'static str) -> Self {
        self.font_family = Some(family);
        self
    }

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.style.surface = surface;
        self
    }

    pub fn accent(mut self, layer: impl Into<lutara_core::Accent>) -> Self {
        self.accents
            .get_or_insert_with(Default::default)
            .push(layer.into());
        self
    }

    pub fn spring(mut self, spring: super::Spring) -> Self {
        self.accents
            .get_or_insert_with(Default::default)
            .set_spring(spring);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(super) fn into_node(self) -> HexViewNode {
        HexViewNode {
            source: self.source,
            height: self.height,
            row_height: self.row_height,
            bytes_per_row: self.bytes_per_row,
            editable: self.editable,
            show_header: self.show_header,
            show_ascii: self.show_ascii,
            committed_scroll_row: self.scroll_row,
            committed_caret: self.caret,
            committed_selection: self.selection,
            committed_pane: self.pane,
            style: self.style,
            font_family: self.font_family,
            accents: self.accents,
        }
    }
}

pub(super) struct HexViewNode {
    pub(super) source: Arc<dyn HexSource>,
    pub(super) height: u16,
    pub(super) row_height: u16,
    pub(super) bytes_per_row: u8,
    pub(super) editable: bool,
    pub(super) show_header: bool,
    pub(super) show_ascii: bool,
    pub(super) committed_scroll_row: Option<u64>,
    pub(super) committed_caret: Option<u64>,
    pub(super) committed_selection: Option<HexSelection>,
    pub(super) committed_pane: Option<HexPane>,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(super) style: HexStyle,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(super) font_family: Option<&'static str>,
    pub(super) accents: Option<Box<Accents>>,
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(not(feature = "text"), allow(dead_code))]
pub(super) struct HexGeometry {
    pub inner: Rect,
    pub header: Rect,
    pub body: Rect,
    pub scrollbar: Option<Rect>,
    pub offset_x: i32,
    pub offset_w: i32,
    pub hex_x: i32,
    pub byte_cell_w: i32,
    pub group_gap: i32,
    pub ascii_x: i32,
    pub ascii_cell_w: i32,
    pub offset_digits: usize,
    pub total_rows: u64,
    pub visible_rows: usize,
    pub first_row: u64,
    pub max_first_row: u64,
    pub visible_start_byte: u64,
    pub visible_byte_count: usize,
}

impl HexGeometry {
    pub(super) fn hex_cell_x(&self, col: usize) -> i32 {
        let groups = (col / 8) as i32;
        self.hex_x
            .saturating_add((col as i32).saturating_mul(self.byte_cell_w))
            .saturating_add(groups.saturating_mul(self.group_gap))
    }

    pub(super) fn ascii_cell_x(&self, col: usize) -> i32 {
        self.ascii_x
            .saturating_add((col as i32).saturating_mul(self.ascii_cell_w))
    }
}

impl HexViewNode {
    pub(super) fn total_rows(&self) -> u64 {
        let len = self.source.len();
        let bpr = u64::from(self.bytes_per_row.max(1));
        len.div_ceil(bpr)
    }

    pub(super) fn geometry(&self, bounds: Rect, scroll_row: u64) -> HexGeometry {
        let inner = bounds.inset(1);
        let inner_w = inner.right().saturating_sub(inner.left()).max(0);
        let inner_h = inner.bottom().saturating_sub(inner.top()).max(0);
        let header_h = if self.show_header {
            (i32::from(self.row_height) + 6).min(inner_h)
        } else {
            0
        };
        let body_h = inner_h.saturating_sub(header_h).max(0);
        let rh = i32::from(self.row_height.max(1));
        let vis_rows = ((body_h + rh - 1) / rh).max(0) as usize;
        let full_rows = (body_h / rh).max(1) as u64;
        let total_rows = self.total_rows();
        let max_first_row = total_rows.saturating_sub(full_rows);
        let first_row = scroll_row.min(max_first_row);
        let need_sb = total_rows > full_rows;
        let sb_w = if need_sb { SCROLLBAR_W } else { 0 };
        let usable_w = inner_w.saturating_sub(sb_w).max(0);

        let len = self.source.len();
        let offset_digits = if len > 0xFFFF_FFFF { 12 } else { 8 };
        let offset_w = (offset_digits as i32 * 8 + 20).min(usable_w / 3);
        let byte_cell_w = if self.style.compact { 22 } else { 25 };
        let group_gap = if self.bytes_per_row > 8 { 8 } else { 0 };
        let ascii_cell_w = if self.style.compact { 9 } else { 10 };

        let offset_x = inner.left();
        let hex_x = offset_x.saturating_add(offset_w + 10);
        let bpr = usize::from(self.bytes_per_row.max(1));
        let groups = (bpr.saturating_sub(1) / 8) as i32;
        let hex_w = (bpr as i32)
            .saturating_mul(byte_cell_w)
            .saturating_add(groups.saturating_mul(group_gap));
        let ascii_x = hex_x.saturating_add(hex_w + 14);

        let header = Rect::new(inner.left(), inner.top(), usable_w, header_h);
        let body = Rect::new(
            inner.left(),
            inner.top().saturating_add(header_h),
            usable_w,
            body_h,
        );
        let scrollbar = need_sb.then(|| {
            Rect::new(
                inner.left().saturating_add(usable_w),
                body.top(),
                sb_w,
                body_h,
            )
        });

        let start_byte = first_row
            .checked_mul(u64::from(self.bytes_per_row))
            .unwrap_or(len);
        let max_bytes = (vis_rows as u64)
            .checked_mul(u64::from(self.bytes_per_row))
            .unwrap_or(HEX_MAX_READ_BYTES as u64);
        let byte_count = len
            .saturating_sub(start_byte)
            .min(max_bytes)
            .min(HEX_MAX_READ_BYTES as u64) as usize;

        HexGeometry {
            inner,
            header,
            body,
            scrollbar,
            offset_x,
            offset_w,
            hex_x,
            byte_cell_w,
            group_gap,
            ascii_x,
            ascii_cell_w,
            offset_digits,
            total_rows,
            visible_rows: vis_rows,
            first_row,
            max_first_row,
            visible_start_byte: start_byte,
            visible_byte_count: byte_count,
        }
    }

    pub(super) fn reveal_row(&self, g: &HexGeometry, offset: u64) -> u64 {
        let bpr = u64::from(self.bytes_per_row.max(1));
        let row = offset / bpr;
        let full_rows = (g.body.bottom().saturating_sub(g.body.top())
            / i32::from(self.row_height.max(1)))
        .max(1) as u64;
        if row < g.first_row {
            row
        } else if row >= g.first_row.saturating_add(full_rows) {
            row.saturating_add(1).saturating_sub(full_rows)
        } else {
            g.first_row
        }
        .min(g.max_first_row)
    }

    pub(super) fn hit_test(&self, g: &HexGeometry, x: i32, y: i32) -> HexHit {
        if g.scrollbar.is_some_and(|r| r.contains(x, y)) {
            return HexHit::Scrollbar;
        }
        if !g.body.contains(x, y) || self.source.is_empty() {
            return HexHit::None;
        }
        let rh = i32::from(self.row_height.max(1));
        let rel_row = ((y - g.body.top()) / rh).max(0) as u64;
        let Some(row) = g.first_row.checked_add(rel_row) else {
            return HexHit::None;
        };
        let bpr = usize::from(self.bytes_per_row.max(1));
        let Some(row_start) = row.checked_mul(bpr as u64) else {
            return HexHit::None;
        };
        if row_start >= self.source.len() {
            return HexHit::None;
        }
        // Check hex columns
        for col in 0..bpr {
            let cx = g.hex_cell_x(col);
            if x >= cx && x < cx + g.byte_cell_w {
                let offset = row_start.saturating_add(col as u64);
                if offset < self.source.len() {
                    let nibble = u8::from(x >= cx + g.byte_cell_w / 2);
                    return HexHit::Byte {
                        offset,
                        nibble,
                        pane: HexPane::Hex,
                    };
                }
            }
        }
        // Check ASCII columns
        if self.show_ascii {
            for col in 0..bpr {
                let ax = g.ascii_cell_x(col);
                if x >= ax && x < ax + g.ascii_cell_w {
                    let offset = row_start.saturating_add(col as u64);
                    if offset < self.source.len() {
                        return HexHit::Byte {
                            offset,
                            nibble: 0,
                            pane: HexPane::Ascii,
                        };
                    }
                }
            }
        }
        HexHit::None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HexHit {
    None,
    Scrollbar,
    Byte {
        offset: u64,
        nibble: u8,
        pane: HexPane,
    },
}

/// Partial high-nibble edit before committing the low nibble or cancelling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct HexPendingByte {
    pub offset: u64,
    pub original: u8,
    pub draft: u8,
    pub source_revision: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum HexDrag {
    #[default]
    None,
    Selecting,
    Scrollbar,
}

#[derive(Default)]
pub(super) struct HexState {
    pub id: Option<ElementId>,
    pub scroll_row: u64,
    pub caret: u64,
    pub nibble: u8,
    pub pane: HexPane,
    pub selection: Option<HexSelection>,
    pub hover_offset: Option<u64>,
    drag: HexDrag,
    pub pending: Option<HexPendingByte>,
    pub events: Vec<HexEvent>,
}

#[derive(Default)]
pub(super) struct HexTracker {
    states: Vec<HexState>,
}

impl HexTracker {
    pub(super) fn get(&self, id: ElementId) -> Option<&HexState> {
        self.states.iter().find(|s| s.id == Some(id))
    }

    pub(super) fn get_mut(&mut self, id: ElementId) -> &mut HexState {
        if let Some(pos) = self.states.iter().position(|s| s.id == Some(id)) {
            return &mut self.states[pos];
        }
        self.states.push(HexState {
            id: Some(id),
            ..Default::default()
        });
        self.states.last_mut().unwrap()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn clear_events(&mut self) {
        for s in &mut self.states {
            s.events.clear();
        }
    }

    pub(super) fn reconcile(&mut self, nodes: &[Node]) {
        self.states.retain(|s| {
            s.id.is_some_and(|id| {
                nodes
                    .iter()
                    .any(|n| n.leaf.id == id && matches!(n.leaf.appearance, Appearance::HexView(_)))
            })
        });
        for node in nodes {
            let Appearance::HexView(hex) = &node.leaf.appearance else {
                continue;
            };
            let st = self.get_mut(node.leaf.id);
            if let Some(sr) = hex.committed_scroll_row {
                st.scroll_row = sr;
            }
            if let Some(c) = hex.committed_caret {
                st.caret = c;
            }
            if let Some(sel) = hex.committed_selection {
                st.selection = Some(sel);
            }
            if let Some(p) = hex.committed_pane {
                st.pane = p;
            }
            let len = hex.source.len();
            let g = hex.geometry(node.bounds, st.scroll_row);
            st.scroll_row = g.first_row;
            if len == 0 {
                st.caret = 0;
                st.nibble = 0;
                st.selection = None;
                if let Some(p) = st.pending.take() {
                    st.events.push(HexEvent::EditCancelled { offset: p.offset });
                }
                continue;
            }
            let max_off = len - 1;
            st.caret = st.caret.min(max_off);
            if let Some(sel) = &mut st.selection {
                sel.anchor = sel.anchor.min(max_off);
                sel.focus = sel.focus.min(max_off);
            }
            if let Some(p) = st.pending
                && (p.offset > max_off
                    || p.source_revision != hex.source.revision()
                    || !hex.editable)
            {
                st.pending = None;
                st.events.push(HexEvent::EditCancelled { offset: p.offset });
            }
        }
    }
}

/// Safe ASCII projection: printable `0x20..=0x7E` stay literal, all other bytes become `'.'`.
pub(super) fn safe_ascii_byte(byte: u8) -> u8 {
    if (0x20..=0x7E).contains(&byte) {
        byte
    } else {
        b'.'
    }
}

/// Deterministic uppercase two-character hex conversion without allocating.
pub(super) fn byte_to_hex(byte: u8) -> [u8; 2] {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    [HEX[(byte >> 4) as usize], HEX[(byte & 0x0F) as usize]]
}

fn parse_hex_nibble(ch: char) -> Option<u8> {
    match ch {
        '0'..='9' => Some((ch as u8) - b'0'),
        'a'..='f' => Some((ch as u8) - b'a' + 10),
        'A'..='F' => Some((ch as u8) - b'A' + 10),
        _ => None,
    }
}

impl Ui {
    /// Drain typed proposals emitted by a [`HexView`] since the last drain.
    /// Each queued event is removed on drain so callers never process duplicates.
    pub fn take_hex_events(&mut self, id: ElementId) -> Vec<HexEvent> {
        self.hexes
            .states
            .iter_mut()
            .find(|s| s.id == Some(id))
            .map(|s| std::mem::take(&mut s.events))
            .unwrap_or_default()
    }

    pub fn hex_events(&self, id: ElementId) -> &[HexEvent] {
        self.hexes.get(id).map_or(&[], |s| s.events.as_slice())
    }

    pub(super) fn hex_node(&self, id: ElementId) -> Option<(usize, &Node, &HexViewNode)> {
        self.layout.nodes.iter().enumerate().find_map(|(i, n)| {
            if n.leaf.id == id
                && !n.leaf.disabled
                && let Appearance::HexView(hex) = &n.leaf.appearance
            {
                Some((i, n, hex.as_ref()))
            } else {
                None
            }
        })
    }

    pub(super) fn hex_wheel(&mut self, x: i32, y: i32, delta: i32) -> bool {
        let Some(id) = self.hit(x, y).filter(|id| id.role == Role::HexView) else {
            return false;
        };
        let Some((_, node, hex)) = self.hex_node(id) else {
            return false;
        };
        let bounds = node.bounds;
        let old = self.hexes.get(id).map_or(0, |s| s.scroll_row);
        let rows = (delta.unsigned_abs() as u64).div_ceil(u64::from(hex.row_height).max(1));
        let next_raw = if delta > 0 {
            old.saturating_add(rows)
        } else {
            old.saturating_sub(rows)
        };
        let g = hex.geometry(bounds, next_raw);
        let st = self.hexes.get_mut(id);
        if g.first_row != old {
            st.scroll_row = g.first_row;
            st.events.push(HexEvent::ScrollChanged {
                first_row: g.first_row,
            });
            self.invalidate();
        }
        true
    }

    pub(super) fn hex_pointer_down(&mut self, id: ElementId, x: i32, y: i32, extend: bool) -> bool {
        let Some((_, node, hex)) = self.hex_node(id) else {
            return false;
        };
        let bounds = node.bounds;
        let sr = self.hexes.get(id).map_or(0, |s| s.scroll_row);
        let g = hex.geometry(bounds, sr);
        match hex.hit_test(&g, x, y) {
            HexHit::Scrollbar => {
                if let Some(sb) = g.scrollbar {
                    let h = sb.bottom().saturating_sub(sb.top()).max(1) as u64;
                    let frac = (y.clamp(sb.top(), sb.bottom()) - sb.top()) as u64;
                    let target = ((frac as u128 * g.max_first_row as u128) / h as u128) as u64;
                    let st = self.hexes.get_mut(id);
                    st.drag = HexDrag::Scrollbar;
                    if target != st.scroll_row {
                        st.scroll_row = target;
                        st.events
                            .push(HexEvent::ScrollChanged { first_row: target });
                    }
                    self.invalidate();
                }
                true
            }
            HexHit::Byte {
                offset,
                nibble,
                pane,
            } => {
                let st = self.hexes.get_mut(id);
                if let Some(p) = st.pending.take() {
                    st.events.push(HexEvent::EditCancelled { offset: p.offset });
                }
                st.caret = offset;
                st.nibble = nibble;
                st.pane = pane;
                st.drag = HexDrag::Selecting;
                st.selection = Some(if extend {
                    let anchor = st.selection.map_or(offset, |s| s.anchor);
                    HexSelection::range(anchor, offset)
                } else {
                    HexSelection::single(offset)
                });
                st.events.push(HexEvent::CaretMoved {
                    offset,
                    nibble,
                    pane,
                });
                st.events.push(HexEvent::SelectionChanged {
                    range: st.selection.map(HexSelection::bounds),
                });
                self.invalidate();
                true
            }
            HexHit::None => true,
        }
    }

    pub(super) fn hex_pointer_move(&mut self, id: ElementId, x: i32, y: i32, dragging: bool) {
        let Some((_, node, hex)) = self.hex_node(id) else {
            return;
        };
        let bounds = node.bounds;
        let (sr, drag) = self
            .hexes
            .get(id)
            .map_or((0, HexDrag::None), |s| (s.scroll_row, s.drag));
        let g = hex.geometry(bounds, sr);
        if dragging {
            match drag {
                HexDrag::Scrollbar => {
                    if let Some(sb) = g.scrollbar {
                        let h = sb.bottom().saturating_sub(sb.top()).max(1) as u64;
                        let frac = (y.clamp(sb.top(), sb.bottom()) - sb.top()) as u64;
                        let target = ((frac as u128 * g.max_first_row as u128) / h as u128) as u64;
                        let st = self.hexes.get_mut(id);
                        if target != st.scroll_row {
                            st.scroll_row = target;
                            st.events
                                .push(HexEvent::ScrollChanged { first_row: target });
                            self.invalidate();
                        }
                    }
                    return;
                }
                HexDrag::Selecting => {
                    if let HexHit::Byte { offset, .. } = hex.hit_test(&g, x, y) {
                        let st = self.hexes.get_mut(id);
                        if st.caret != offset {
                            st.caret = offset;
                            st.nibble = 0;
                            let anchor = st.selection.map_or(offset, |s| s.anchor);
                            st.selection = Some(HexSelection::range(anchor, offset));
                            st.events.push(HexEvent::SelectionChanged {
                                range: st.selection.map(HexSelection::bounds),
                            });
                            self.invalidate();
                        }
                    }
                    return;
                }
                HexDrag::None => {}
            }
        }
        let hover = match hex.hit_test(&g, x, y) {
            HexHit::Byte { offset, .. } => Some(offset),
            _ => None,
        };
        let st = self.hexes.get_mut(id);
        if st.hover_offset != hover {
            st.hover_offset = hover;
            self.invalidate();
        }
    }

    pub(super) fn hex_pointer_up(&mut self, id: ElementId) {
        if let Some(st) = self.hexes.states.iter_mut().find(|s| s.id == Some(id)) {
            st.drag = HexDrag::None;
        }
    }

    pub(super) fn hex_text(&mut self, id: ElementId, text: &str) -> bool {
        let Some((_, node, hex)) = self.hex_node(id) else {
            return false;
        };
        let len = hex.source.len();
        if !hex.editable || len == 0 {
            return true;
        }
        let bounds = node.bounds;
        let rev = hex.source.revision();
        let pane = self.hexes.get(id).map_or(HexPane::Hex, |s| s.pane);
        for ch in text.chars() {
            let (caret, nibble, pending) = self
                .hexes
                .get(id)
                .map_or((0, 0, None), |s| (s.caret, s.nibble, s.pending));
            if caret >= len {
                break;
            }
            let mut single = [0u8; 1];
            let (_, _, hex_ref) = self.hex_node(id).unwrap();
            if hex_ref.source.read_range(caret, &mut single) == 0 {
                break;
            }
            let current_byte = pending
                .filter(|p| p.offset == caret && p.source_revision == rev)
                .map_or(single[0], |p| p.draft);
            let orig_byte = pending
                .filter(|p| p.offset == caret && p.source_revision == rev)
                .map_or(single[0], |p| p.original);

            match pane {
                HexPane::Hex => {
                    let Some(val) = parse_hex_nibble(ch) else {
                        continue;
                    };
                    if nibble == 0 {
                        // Modify ONLY high nibble; preserve low nibble intact!
                        let draft = (current_byte & 0x0F) | (val << 4);
                        let st = self.hexes.get_mut(id);
                        st.pending = Some(HexPendingByte {
                            offset: caret,
                            original: orig_byte,
                            draft,
                            source_revision: rev,
                        });
                        st.nibble = 1;
                        self.invalidate();
                    } else {
                        // Modify ONLY low nibble; preserve high nibble and commit byte proposal!
                        let new_byte = (current_byte & 0xF0) | val;
                        let next_off = (caret + 1).min(len - 1);
                        let (_, _, hex_ref) = self.hex_node(id).unwrap();
                        let sr = self.hexes.get(id).map_or(0, |s| s.scroll_row);
                        let g = hex_ref.geometry(bounds, sr);
                        let next_sr = hex_ref.reveal_row(&g, next_off);
                        let st = self.hexes.get_mut(id);
                        st.pending = None;
                        st.events.push(HexEvent::ByteEdited {
                            offset: caret,
                            old: orig_byte,
                            new: new_byte,
                        });
                        st.caret = next_off;
                        st.nibble = 0;
                        st.selection = Some(HexSelection::single(next_off));
                        if next_sr != st.scroll_row {
                            st.scroll_row = next_sr;
                            st.events
                                .push(HexEvent::ScrollChanged { first_row: next_sr });
                        }
                        self.invalidate();
                    }
                }
                HexPane::Ascii => {
                    if !ch.is_ascii() {
                        continue;
                    }
                    let b = ch as u8;
                    if !(0x20..=0x7E).contains(&b) {
                        continue;
                    }
                    let next_off = (caret + 1).min(len - 1);
                    let (_, _, hex_ref) = self.hex_node(id).unwrap();
                    let sr = self.hexes.get(id).map_or(0, |s| s.scroll_row);
                    let g = hex_ref.geometry(bounds, sr);
                    let next_sr = hex_ref.reveal_row(&g, next_off);
                    let st = self.hexes.get_mut(id);
                    st.pending = None;
                    st.events.push(HexEvent::ByteEdited {
                        offset: caret,
                        old: single[0],
                        new: b,
                    });
                    st.caret = next_off;
                    st.nibble = 0;
                    st.selection = Some(HexSelection::single(next_off));
                    if next_sr != st.scroll_row {
                        st.scroll_row = next_sr;
                        st.events
                            .push(HexEvent::ScrollChanged { first_row: next_sr });
                    }
                    self.invalidate();
                }
            }
        }
        true
    }

    pub(super) fn hex_key(&mut self, id: ElementId, key: Key, shift: bool) -> bool {
        let Some((_, node, hex)) = self.hex_node(id) else {
            return false;
        };
        let len = hex.source.len();
        let bpr = u64::from(hex.bytes_per_row.max(1));
        let bounds = node.bounds;
        let show_ascii = hex.show_ascii;
        let (sr, caret, nibble, pane, pending) = self
            .hexes
            .get(id)
            .map_or((0, 0, 0, HexPane::Hex, None), |s| {
                (s.scroll_row, s.caret, s.nibble, s.pane, s.pending)
            });
        let g = hex.geometry(bounds, sr);

        match key {
            Key::Escape => {
                if let Some(p) = pending {
                    let st = self.hexes.get_mut(id);
                    st.pending = None;
                    st.nibble = 0;
                    st.events.push(HexEvent::EditCancelled { offset: p.offset });
                    self.invalidate();
                    return true;
                }
                false
            }
            Key::Enter => {
                if let Some(p) = pending {
                    let st = self.hexes.get_mut(id);
                    st.pending = None;
                    st.nibble = 0;
                    st.events.push(HexEvent::ByteEdited {
                        offset: p.offset,
                        old: p.original,
                        new: p.draft,
                    });
                    self.invalidate();
                    return true;
                }
                if show_ascii {
                    let next_pane = match pane {
                        HexPane::Hex => HexPane::Ascii,
                        HexPane::Ascii => HexPane::Hex,
                    };
                    let st = self.hexes.get_mut(id);
                    st.pane = next_pane;
                    st.nibble = 0;
                    st.events.push(HexEvent::CaretMoved {
                        offset: st.caret,
                        nibble: 0,
                        pane: next_pane,
                    });
                    self.invalidate();
                    return true;
                }
                false
            }
            Key::Copy => {
                let (text, truncated) = self.hex_copy_selection(id);
                if !text.is_empty() {
                    self.editor.clipboard = Some(text.clone());
                    self.hexes
                        .get_mut(id)
                        .events
                        .push(HexEvent::CopyRequested { text, truncated });
                }
                true
            }
            Key::SelectAll => {
                if len > 0 {
                    let st = self.hexes.get_mut(id);
                    st.selection = Some(HexSelection::range(0, len - 1));
                    st.caret = len - 1;
                    st.nibble = 0;
                    st.events.push(HexEvent::SelectionChanged {
                        range: Some((0, len - 1)),
                    });
                    self.invalidate();
                }
                true
            }
            Key::ArrowLeft
            | Key::ArrowRight
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown => {
                if len == 0 {
                    return true;
                }
                let max_off = len - 1;
                let page_bytes =
                    (g.visible_rows.saturating_sub(1).max(1) as u64).saturating_mul(bpr);
                let mut next_nibble = 0u8;
                let next_off = match key {
                    Key::ArrowLeft => {
                        if pane == HexPane::Hex && !shift && nibble == 1 {
                            next_nibble = 0;
                            caret
                        } else {
                            caret.saturating_sub(1)
                        }
                    }
                    Key::ArrowRight => {
                        if pane == HexPane::Hex && !shift && nibble == 0 && pending.is_some() {
                            next_nibble = 1;
                            caret
                        } else {
                            caret.saturating_add(1).min(max_off)
                        }
                    }
                    Key::ArrowUp => caret.saturating_sub(bpr),
                    Key::ArrowDown => caret.saturating_add(bpr).min(max_off),
                    Key::Home => (caret / bpr).saturating_mul(bpr),
                    Key::End => ((caret / bpr).saturating_mul(bpr))
                        .saturating_add(bpr - 1)
                        .min(max_off),
                    Key::PageUp => caret.saturating_sub(page_bytes),
                    Key::PageDown => caret.saturating_add(page_bytes).min(max_off),
                    _ => caret,
                };
                self.hex_move_to(id, next_off, next_nibble, shift);
                true
            }
            _ => false,
        }
    }

    pub(super) fn hex_move_to(
        &mut self,
        id: ElementId,
        offset: u64,
        nibble: u8,
        extend: bool,
    ) -> bool {
        let Some((_, node, hex)) = self.hex_node(id) else {
            return false;
        };
        let len = hex.source.len();
        if len == 0 {
            return false;
        }
        let target = offset.min(len - 1);
        let bounds = node.bounds;
        let sr = self.hexes.get(id).map_or(0, |s| s.scroll_row);
        let g = hex.geometry(bounds, sr);
        let next_sr = hex.reveal_row(&g, target);
        let st = self.hexes.get_mut(id);
        if let Some(p) = st.pending.take()
            && p.offset != target
        {
            st.events.push(HexEvent::EditCancelled { offset: p.offset });
        }
        st.caret = target;
        st.nibble = nibble.min(1);
        st.selection = Some(if extend {
            let anchor = st.selection.map_or(target, |s| s.anchor);
            HexSelection::range(anchor, target)
        } else {
            HexSelection::single(target)
        });
        st.events.push(HexEvent::CaretMoved {
            offset: target,
            nibble: st.nibble,
            pane: st.pane,
        });
        st.events.push(HexEvent::SelectionChanged {
            range: st.selection.map(HexSelection::bounds),
        });
        if next_sr != st.scroll_row {
            st.scroll_row = next_sr;
            st.events
                .push(HexEvent::ScrollChanged { first_row: next_sr });
        }
        self.invalidate();
        true
    }

    pub(super) fn hex_select_range(&mut self, id: ElementId, start: u64, end: u64) -> bool {
        let Some((_, node, hex)) = self.hex_node(id) else {
            return false;
        };
        let len = hex.source.len();
        if len == 0 {
            return false;
        }
        let s = start.min(len - 1);
        let e = end.min(len - 1);
        let bounds = node.bounds;
        let sr = self.hexes.get(id).map_or(0, |s| s.scroll_row);
        let g = hex.geometry(bounds, sr);
        let next_sr = hex.reveal_row(&g, e);
        let st = self.hexes.get_mut(id);
        st.caret = e;
        st.nibble = 0;
        st.selection = Some(HexSelection::range(s, e));
        st.events.push(HexEvent::SelectionChanged {
            range: Some(HexSelection::range(s, e).bounds()),
        });
        if next_sr != st.scroll_row {
            st.scroll_row = next_sr;
            st.events
                .push(HexEvent::ScrollChanged { first_row: next_sr });
        }
        self.invalidate();
        true
    }

    /// Bounded clipboard copy (capped at `HEX_CLIPBOARD_MAX_BYTES = 4096` bytes).
    pub(super) fn hex_copy_selection(&self, id: ElementId) -> (String, bool) {
        let Some((_, _, hex)) = self.hex_node(id) else {
            return (String::new(), false);
        };
        let Some(st) = self.hexes.get(id) else {
            return (String::new(), false);
        };
        let (lo, hi) = st
            .selection
            .map(HexSelection::bounds)
            .unwrap_or((st.caret, st.caret));
        let len = hex.source.len();
        if len == 0 || lo >= len {
            return (String::new(), false);
        }
        let end = hi.min(len - 1);
        let total = end - lo + 1;
        let truncated = total > HEX_CLIPBOARD_MAX_BYTES as u64;
        let count = total.min(HEX_CLIPBOARD_MAX_BYTES as u64) as usize;
        let mut buf = vec![0u8; count];
        let n = hex.source.read_range(lo, &mut buf);
        let mut out = String::with_capacity(if st.pane == HexPane::Hex { n * 3 } else { n });
        match st.pane {
            HexPane::Hex => {
                for (i, &b) in buf[..n].iter().enumerate() {
                    if i > 0 {
                        out.push(' ');
                    }
                    let pair = byte_to_hex(b);
                    out.push(pair[0] as char);
                    out.push(pair[1] as char);
                }
            }
            HexPane::Ascii => {
                for &b in &buf[..n] {
                    out.push(safe_ascii_byte(b) as char);
                }
            }
        }
        (out, truncated)
    }

    pub(super) fn hex_semantic(&self, node: &Node, hex: &HexViewNode) -> HexSemantic {
        let st = self.hexes.get(node.leaf.id);
        let sr = st.map_or(0, |s| s.scroll_row);
        let g = hex.geometry(node.bounds, sr);
        let vis_end = g
            .visible_start_byte
            .saturating_add(g.visible_byte_count as u64);
        HexSemantic {
            total_bytes: hex.source.len(),
            bytes_per_row: hex.bytes_per_row,
            visible_range: (g.visible_start_byte, vis_end),
            caret_offset: st.map_or(0, |s| s.caret),
            nibble: st.map_or(0, |s| s.nibble),
            pane: st.map_or(HexPane::Hex, |s| s.pane),
            selection: st.and_then(|s| s.selection.map(HexSelection::bounds)),
            read_only: !hex.editable,
            editing: st.and_then(|s| s.pending.map(|p| p.offset)),
        }
    }

    pub(super) fn hex_key_state(&mut self, id: ElementId, key: Key, state: KeyState) -> bool {
        if !matches!(state, KeyState::Down | KeyState::Repeat) {
            return false;
        }
        self.hex_key(id, key, false)
    }
}
