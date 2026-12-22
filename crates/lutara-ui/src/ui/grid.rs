//! Virtualized two-axis data grid with frozen regions, bounded selection,
//! column resizing, sorting/filtering proposals, single-session editing, and
//! demand-driven semantics.
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use super::{
    ElementId, Key, KeyState, Role, Ui,
    accents::Accents,
    components::Appearance,
    layout::Node,
    text_input::{boundary, single_line_char},
};
use crate::core::RectExt;
use crate::{BadgeVariant, Color, Rect, SurfaceStyle};
use unicode_segmentation::UnicodeSegmentation;

pub const GRID_MAX_SELECTION_RANGES: usize = 16;
pub const GRID_CLIPBOARD_MAX_CELLS: usize = 4_096;
pub const GRID_CLIPBOARD_MAX_BYTES: usize = 256 * 1024;
const ROW_HEADER_WIDTH: i32 = 54;
const SCROLLBAR_THICKNESS: i32 = 10;
const RESIZE_HANDLE_HALF: i32 = 4;

/// Horizontal alignment for data grid cells and column headers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellAlign {
    #[default]
    Left,
    Right,
    Center,
}

/// Visual tone for a data grid cell without allocating widgets or closures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellTone {
    #[default]
    Default,
    Muted,
    Accent,
    Success,
    Warning,
    Danger,
    Custom {
        fg: Color,
        bg: Option<Color>,
    },
}

/// Column sort indicator state (application owns actual sorting).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortDirection {
    #[default]
    None,
    Ascending,
    Descending,
}

impl SortDirection {
    pub const fn next(self) -> Self {
        match self {
            Self::None => Self::Ascending,
            Self::Ascending => Self::Descending,
            Self::Descending => Self::None,
        }
    }
}

/// Column definition returned by [`DataGridSource::column`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridColumn {
    pub title: String,
    pub width: u16,
    pub min_width: u16,
    pub max_width: u16,
    pub align: CellAlign,
    pub sortable: bool,
    pub resizable: bool,
    pub editable: bool,
    pub sort: SortDirection,
    pub filtered: bool,
}

impl GridColumn {
    pub fn new(title: impl Into<String>, width: u16) -> Self {
        let w = width.clamp(36, 1200);
        Self {
            title: title.into(),
            width: w,
            min_width: 44.min(w),
            max_width: 640.max(w),
            align: CellAlign::Left,
            sortable: false,
            resizable: true,
            editable: false,
            sort: SortDirection::None,
            filtered: false,
        }
    }

    pub const fn align(mut self, align: CellAlign) -> Self {
        self.align = align;
        self
    }

    pub const fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    pub const fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub const fn editable(mut self) -> Self {
        self.editable = true;
        self
    }

    pub const fn sort(mut self, dir: SortDirection) -> Self {
        self.sort = dir;
        self
    }

    pub const fn filtered(mut self, filtered: bool) -> Self {
        self.filtered = filtered;
        self
    }

    pub const fn width_bounds(mut self, min: u16, max: u16) -> Self {
        let lo = if min < 32 { 32 } else { min };
        let hi = if max < lo { lo } else { max };
        self.min_width = lo;
        self.max_width = hi;
        if self.width < lo {
            self.width = lo;
        } else if self.width > hi {
            self.width = hi;
        }
        self
    }
}

/// Reusable scratch buffer filled by [`DataGridSource::cell`], avoiding per-cell
/// heap `String` allocations on the visible render loop.
pub struct CellContent<'a> {
    buf: &'a mut String,
    pub align: CellAlign,
    pub tone: CellTone,
    pub badge: Option<BadgeVariant>,
    pub progress: Option<u8>,
    pub editable: bool,
}

impl<'a> CellContent<'a> {
    pub(super) fn new(buf: &'a mut String, default_align: CellAlign, editable: bool) -> Self {
        buf.clear();
        Self {
            buf,
            align: default_align,
            tone: CellTone::Default,
            badge: None,
            progress: None,
            editable,
        }
    }

    pub fn set_text(&mut self, text: &str) -> &mut Self {
        self.buf.clear();
        self.buf.push_str(text);
        self
    }

    pub fn set_fmt(&mut self, args: fmt::Arguments<'_>) -> &mut Self {
        use fmt::Write as _;
        self.buf.clear();
        let _ = self.buf.write_fmt(args);
        self
    }

    pub fn align(&mut self, align: CellAlign) -> &mut Self {
        self.align = align;
        self
    }

    pub fn tone(&mut self, tone: CellTone) -> &mut Self {
        self.tone = tone;
        self
    }

    pub fn badge(&mut self, variant: BadgeVariant) -> &mut Self {
        self.badge = Some(variant);
        self
    }

    pub fn progress(&mut self, percent: u8) -> &mut Self {
        self.progress = Some(percent.min(100));
        self
    }

    pub fn editable(&mut self, editable: bool) -> &mut Self {
        self.editable = editable;
        self
    }

    pub fn as_str(&self) -> &str {
        self.buf.as_str()
    }
}

/// Application-owned pull-based lazy data provider for [`DataGrid`].
pub trait DataGridSource: Send + Sync {
    fn row_count(&self) -> usize;
    fn col_count(&self) -> usize;
    fn column(&self, col: usize) -> GridColumn;
    fn row_id(&self, row: usize) -> u64 {
        row as u64
    }
    fn cell(&self, row: usize, col: usize, out: &mut CellContent<'_>);
    fn revision(&self) -> u64 {
        0
    }
}

/// Beginner-friendly owned table provider for small and medium in-memory datasets.
#[derive(Clone, Debug)]
pub struct SimpleGridSource {
    columns: Vec<GridColumn>,
    rows: Vec<Vec<String>>,
    revision: u64,
}

impl SimpleGridSource {
    pub fn new(columns: Vec<GridColumn>, rows: Vec<Vec<String>>) -> Self {
        Self {
            columns,
            rows,
            revision: 0,
        }
    }

    pub fn with_revision(mut self, revision: u64) -> Self {
        self.revision = revision;
        self
    }
}

impl DataGridSource for SimpleGridSource {
    fn row_count(&self) -> usize {
        self.rows.len()
    }

    fn col_count(&self) -> usize {
        self.columns.len()
    }

    fn column(&self, col: usize) -> GridColumn {
        self.columns[col].clone()
    }

    fn cell(&self, row: usize, col: usize, out: &mut CellContent<'_>) {
        if let Some(val) = self.rows.get(row).and_then(|r| r.get(col)) {
            out.set_text(val);
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }
}

/// Logical `(row, col)` cell coordinate in a [`DataGrid`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellCoord {
    pub row: usize,
    pub col: usize,
}

impl CellCoord {
    pub const fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }
}

/// Compact rectangular selection block. Selecting 100,000 × 128 cells occupies 32 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellRange {
    pub start: CellCoord,
    pub end: CellCoord,
}

impl CellRange {
    pub const fn new(start: CellCoord, end: CellCoord) -> Self {
        Self { start, end }
    }

    pub const fn single(coord: CellCoord) -> Self {
        Self {
            start: coord,
            end: coord,
        }
    }

    pub const fn bounds(self) -> (usize, usize, usize, usize) {
        let r0 = if self.start.row <= self.end.row {
            self.start.row
        } else {
            self.end.row
        };
        let r1 = if self.start.row >= self.end.row {
            self.start.row
        } else {
            self.end.row
        };
        let c0 = if self.start.col <= self.end.col {
            self.start.col
        } else {
            self.end.col
        };
        let c1 = if self.start.col >= self.end.col {
            self.start.col
        } else {
            self.end.col
        };
        (r0, r1, c0, c1)
    }

    pub const fn contains(self, coord: CellCoord) -> bool {
        let (r0, r1, c0, c1) = self.bounds();
        coord.row >= r0 && coord.row <= r1 && coord.col >= c0 && coord.col <= c1
    }

    pub const fn cell_count(self) -> u128 {
        let (r0, r1, c0, c1) = self.bounds();
        ((r1 - r0) as u128 + 1) * ((c1 - c0) as u128 + 1)
    }
}

/// Optional sparse variable-height row overrides.
/// When empty (the fixed-height fast path), occupies zero heap memory and runs in O(1).
/// With `K` sparse overrides, maps `row <-> y` in `O(log K)` using cumulative signed deltas.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridRowHeights {
    overrides: Vec<(usize, u16, i64)>, // (row, height, cumulative delta up to and including row)
}

impl GridRowHeights {
    pub fn from_overrides(default_height: u16, mut pairs: Vec<(usize, u16)>) -> Self {
        let def = i64::from(default_height.max(16));
        pairs.sort_by_key(|&(row, _)| row);
        pairs.dedup_by_key(|p| p.0);
        let mut overrides = Vec::with_capacity(pairs.len());
        let mut cum = 0i64;
        for (row, h) in pairs {
            let clamped = h.clamp(16, 240);
            cum = cum.saturating_add(i64::from(clamped) - def);
            overrides.push((row, clamped, cum));
        }
        Self { overrides }
    }

    pub fn is_uniform(&self) -> bool {
        self.overrides.is_empty()
    }

    pub fn height_of(&self, row: usize, default_height: u16) -> u16 {
        if self.overrides.is_empty() {
            return default_height;
        }
        match self.overrides.binary_search_by_key(&row, |e| e.0) {
            Ok(idx) => self.overrides[idx].1,
            Err(_) => default_height,
        }
    }

    /// Logical Y coordinate of the top edge of `row` in pixels (`u64` overflow-safe).
    pub fn top_of(&self, row: usize, default_height: u16) -> u64 {
        let base = (row as u64).saturating_mul(u64::from(default_height));
        if self.overrides.is_empty() {
            return base;
        }
        let idx = self.overrides.partition_point(|e| e.0 < row);
        if idx == 0 {
            base
        } else {
            let delta = self.overrides[idx - 1].2;
            if delta >= 0 {
                base.saturating_add(delta as u64)
            } else {
                base.saturating_sub(delta.unsigned_abs())
            }
        }
    }

    pub fn total_height(&self, rows: usize, default_height: u16) -> u64 {
        self.top_of(rows, default_height)
    }

    /// Logical row containing pixel offset `y` (`0..rows`).
    pub fn row_at(&self, y: u64, rows: usize, default_height: u16) -> usize {
        if rows == 0 {
            return 0;
        }
        let dh = u64::from(default_height.max(1));
        if self.overrides.is_empty() {
            return (y / dh).min((rows - 1) as u64) as usize;
        }
        let mut lo = 0usize;
        let mut hi = rows;
        while lo + 1 < hi {
            let mid = lo + (hi - lo) / 2;
            if self.top_of(mid, default_height) <= y {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }
}

/// Visual styling overrides for [`DataGrid`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridStyle {
    pub surface: SurfaceStyle,
    pub header_fill: Option<Color>,
    pub header_text: Option<Color>,
    pub zebra_fill: Option<Color>,
    pub gridline: Option<Color>,
    pub frozen_divider: Option<Color>,
    pub selection_fill: Option<Color>,
    pub selection_border: Option<Color>,
    pub hover_fill: Option<Color>,
    pub row_header_fill: Option<Color>,
    pub compact: bool,
}

impl GridStyle {
    pub const fn new() -> Self {
        Self {
            surface: SurfaceStyle::new(),
            header_fill: None,
            header_text: None,
            zebra_fill: None,
            gridline: None,
            frozen_divider: None,
            selection_fill: None,
            selection_border: None,
            hover_fill: None,
            row_header_fill: None,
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

    pub const fn header(mut self, fill: Color, text: Color) -> Self {
        self.header_fill = Some(fill);
        self.header_text = Some(text);
        self
    }

    pub const fn zebra(mut self, fill: Color) -> Self {
        self.zebra_fill = Some(fill);
        self
    }

    pub const fn gridlines(mut self, line: Color, frozen_divider: Color) -> Self {
        self.gridline = Some(line);
        self.frozen_divider = Some(frozen_divider);
        self
    }

    pub const fn selection(mut self, fill: Color, border: Color) -> Self {
        self.selection_fill = Some(fill);
        self.selection_border = Some(border);
        self
    }
}

/// Application proposals emitted by [`DataGrid`] interactions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GridEvent {
    ScrollChanged {
        x: u64,
        y: u64,
    },
    SelectionChanged {
        focus: Option<CellCoord>,
        ranges: Vec<CellRange>,
    },
    EditStarted {
        coord: CellCoord,
        row_id: u64,
    },
    EditCommitted {
        coord: CellCoord,
        row_id: u64,
        original: String,
        value: String,
    },
    EditCancelled {
        coord: CellCoord,
        row_id: u64,
    },
    ColumnResized {
        col: usize,
        width: u16,
    },
    SortRequested {
        col: usize,
        direction: SortDirection,
    },
    FilterRequested {
        col: usize,
    },
    CopyRequested {
        text: String,
        truncated: bool,
    },
}

/// Demand-driven semantic snapshot for a [`DataGrid`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridSemantic {
    pub total_rows: usize,
    pub total_cols: usize,
    pub frozen_rows: usize,
    pub frozen_cols: usize,
    pub visible_rows: (usize, usize),
    pub visible_cols: (usize, usize),
    pub focused_cell: Option<CellCoord>,
    pub selection: Vec<CellRange>,
    pub editing: Option<(CellCoord, String)>,
    pub scroll: (u64, u64),
}

/// Two-axis virtualized native data grid component builder.
pub struct DataGrid {
    pub(super) key: &'static str,
    pub(super) label: String,
    pub(super) source: Arc<dyn DataGridSource>,
    pub(super) height: u16,
    pub(super) row_height: u16,
    pub(super) header_height: u16,
    pub(super) frozen_rows: usize,
    pub(super) frozen_cols: usize,
    pub(super) scroll_x: Option<u64>,
    pub(super) scroll_y: Option<u64>,
    pub(super) focus: Option<CellCoord>,
    pub(super) ranges: Option<Vec<CellRange>>,
    pub(super) show_headers: bool,
    pub(super) show_row_numbers: bool,
    pub(super) row_heights: GridRowHeights,
    pub(super) column_widths: Vec<u16>,
    pub(super) style: GridStyle,
    pub(super) accents: Option<Box<Accents>>,
    pub(super) disabled: bool,
}

impl DataGrid {
    pub fn new(
        key: &'static str,
        label: impl Into<String>,
        source: Arc<dyn DataGridSource>,
    ) -> Self {
        Self {
            key,
            label: label.into(),
            source,
            height: 320,
            row_height: 28,
            header_height: 32,
            frozen_rows: 0,
            frozen_cols: 0,
            scroll_x: None,
            scroll_y: None,
            focus: None,
            ranges: None,
            show_headers: true,
            show_row_numbers: false,
            row_heights: GridRowHeights::default(),
            column_widths: Vec::new(),
            style: GridStyle::new(),
            accents: None,
            disabled: false,
        }
    }

    pub fn height(mut self, pixels: u16) -> Self {
        self.height = pixels.max(64);
        self
    }

    pub fn row_height(mut self, pixels: u16) -> Self {
        self.row_height = pixels.clamp(18, 120);
        self
    }

    pub fn header_height(mut self, pixels: u16) -> Self {
        self.header_height = pixels.clamp(22, 80);
        self
    }

    pub fn frozen(mut self, rows: usize, cols: usize) -> Self {
        self.frozen_rows = rows;
        self.frozen_cols = cols;
        self
    }

    pub fn scroll(mut self, x: u64, y: u64) -> Self {
        self.scroll_x = Some(x);
        self.scroll_y = Some(y);
        self
    }

    pub fn selection(mut self, focus: Option<CellCoord>, ranges: Vec<CellRange>) -> Self {
        self.focus = focus;
        self.ranges = Some(ranges.into_iter().take(GRID_MAX_SELECTION_RANGES).collect());
        self
    }

    pub fn show_headers(mut self, show: bool) -> Self {
        self.show_headers = show;
        self
    }

    pub fn row_numbers(mut self, show: bool) -> Self {
        self.show_row_numbers = show;
        self
    }

    pub fn row_heights(mut self, heights: GridRowHeights) -> Self {
        self.row_heights = heights;
        self
    }

    pub fn column_widths(mut self, widths: Vec<u16>) -> Self {
        self.column_widths = widths;
        self
    }

    pub fn style(mut self, style: GridStyle) -> Self {
        if style.compact && self.row_height == 28 {
            self.row_height = 24;
            self.header_height = 28;
        }
        self.style = style;
        self
    }

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.style.surface = surface;
        self
    }

    /// Attach up to four local accents to the outer grid container (never per cell).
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

    pub(super) fn into_node(self) -> DataGridNode {
        let col_count = self.source.col_count();
        let mut columns = Vec::with_capacity(col_count);
        let mut col_offsets = Vec::with_capacity(col_count + 1);
        let mut acc = 0u64;
        col_offsets.push(0);
        for c in 0..col_count {
            let mut meta = self.source.column(c);
            if let Some(&w) = self.column_widths.get(c) {
                meta.width = w.clamp(meta.min_width, meta.max_width);
            }
            acc = acc.saturating_add(u64::from(meta.width));
            col_offsets.push(acc);
            columns.push(meta);
        }
        DataGridNode {
            source: self.source,
            columns,
            col_offsets,
            height: self.height,
            row_height: self.row_height,
            header_height: if self.show_headers {
                self.header_height
            } else {
                0
            },
            frozen_rows: self.frozen_rows,
            frozen_cols: self.frozen_cols,
            committed_scroll: (self.scroll_x, self.scroll_y),
            committed_focus: self.focus,
            committed_ranges: self.ranges,
            show_row_numbers: self.show_row_numbers,
            row_heights: self.row_heights,
            style: self.style,
            accents: self.accents,
        }
    }
}

pub(super) struct DataGridNode {
    pub(super) source: Arc<dyn DataGridSource>,
    pub(super) columns: Vec<GridColumn>,
    pub(super) col_offsets: Vec<u64>,
    pub(super) height: u16,
    pub(super) row_height: u16,
    pub(super) header_height: u16,
    pub(super) frozen_rows: usize,
    pub(super) frozen_cols: usize,
    pub(super) committed_scroll: (Option<u64>, Option<u64>),
    pub(super) committed_focus: Option<CellCoord>,
    pub(super) committed_ranges: Option<Vec<CellRange>>,
    pub(super) show_row_numbers: bool,
    pub(super) row_heights: GridRowHeights,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(super) style: GridStyle,
    pub(super) accents: Option<Box<Accents>>,
}

impl DataGridNode {
    pub(super) fn row_count(&self) -> usize {
        self.source.row_count()
    }

    pub(super) fn col_count(&self) -> usize {
        self.columns.len()
    }

    pub(super) fn effective_frozen(&self, inner_w: i32, inner_h: i32) -> (usize, usize) {
        let rows = self.row_count();
        let cols = self.col_count();
        let mut fr = self.frozen_rows.min(rows);
        let mut fc = self.frozen_cols.min(cols);
        // Clamp frozen bands so extreme counts cannot consume the entire viewport illegally
        // while still rendering cleanly when datasets are tiny.
        let body_avail_h = inner_h.saturating_sub(i32::from(self.header_height)).max(0) as u64;
        while fr > 0 && self.row_heights.top_of(fr, self.row_height) > body_avail_h {
            fr -= 1;
        }
        let gutter = if self.show_row_numbers {
            ROW_HEADER_WIDTH
        } else {
            0
        };
        let body_avail_w = inner_w.saturating_sub(gutter).max(0) as u64;
        while fc > 0 && self.col_offsets[fc] > body_avail_w {
            fc -= 1;
        }
        (fr, fc)
    }

    pub(super) fn geometry(&self, bounds: Rect, scroll_x: u64, scroll_y: u64) -> GridGeometry {
        let inner = bounds.inset(1);
        let inner_w = inner.right().saturating_sub(inner.left()).max(0);
        let inner_h = inner.bottom().saturating_sub(inner.top()).max(0);
        let header_h = i32::from(self.header_height).min(inner_h);
        let gutter_w = if self.show_row_numbers {
            ROW_HEADER_WIDTH.min(inner_w / 3)
        } else {
            0
        };

        let (fr, fc) = self.effective_frozen(inner_w, inner_h);
        let total_rows = self.row_count();
        let total_cols = self.col_count();
        let frozen_w = self.col_offsets.get(fc).copied().unwrap_or(0) as i32;
        let frozen_h = self.row_heights.top_of(fr, self.row_height) as i32;
        let total_w = self.col_offsets.last().copied().unwrap_or(0);
        let total_h = self.row_heights.total_height(total_rows, self.row_height);
        let scroll_content_w = total_w.saturating_sub(frozen_w as u64);
        let scroll_content_h = total_h.saturating_sub(frozen_h as u64);

        let mut content_w = inner_w.saturating_sub(gutter_w + frozen_w).max(0);
        let mut content_h = inner_h.saturating_sub(header_h + frozen_h).max(0);
        let need_v = scroll_content_h > content_h as u64;
        if need_v {
            content_w = content_w.saturating_sub(SCROLLBAR_THICKNESS).max(0);
        }
        let need_h = scroll_content_w > content_w as u64;
        if need_h {
            content_h = content_h.saturating_sub(SCROLLBAR_THICKNESS).max(0);
        }
        let need_v = scroll_content_h > content_h as u64;

        let max_scroll_x = scroll_content_w.saturating_sub(content_w as u64);
        let max_scroll_y = scroll_content_h.saturating_sub(content_h as u64);
        let sx = scroll_x.min(max_scroll_x);
        let sy = scroll_y.min(max_scroll_y);

        let x0 = inner.left();
        let x_fc = x0.saturating_add(gutter_w);
        let x_body = x_fc.saturating_add(frozen_w);
        let x_right = x_body.saturating_add(content_w);

        let y0 = inner.top();
        let y_fr = y0.saturating_add(header_h);
        let y_body = y_fr.saturating_add(frozen_h);
        let y_bottom = y_body.saturating_add(content_h);

        let corner_header = Rect::new(x0, y0, gutter_w, header_h);
        let frozen_col_headers = Rect::new(x_fc, y0, frozen_w, header_h);
        let scroll_col_headers = Rect::new(x_body, y0, content_w, header_h);

        let frozen_row_headers = Rect::new(x0, y_fr, gutter_w, frozen_h);
        let scroll_row_headers = Rect::new(x0, y_body, gutter_w, content_h);

        let corner_cells = Rect::new(x_fc, y_fr, frozen_w, frozen_h);
        let frozen_row_cells = Rect::new(x_body, y_fr, content_w, frozen_h);
        let frozen_col_cells = Rect::new(x_fc, y_body, frozen_w, content_h);
        let body_cells = Rect::new(x_body, y_body, content_w, content_h);

        let v_scrollbar = if need_v {
            Some(Rect::new(
                x_right,
                y_fr,
                SCROLLBAR_THICKNESS,
                frozen_h + content_h,
            ))
        } else {
            None
        };
        let h_scrollbar = if need_h {
            Some(Rect::new(
                x_fc,
                y_bottom,
                frozen_w + content_w,
                SCROLLBAR_THICKNESS,
            ))
        } else {
            None
        };

        // Visible scrolling row range (O(1) for fixed height, O(log K) for sparse variable heights)
        let scroll_rows = if fr < total_rows && content_h > 0 {
            let abs_top = (frozen_h as u64).saturating_add(sy);
            let abs_bot = abs_top.saturating_add(content_h as u64);
            let first = self
                .row_heights
                .row_at(abs_top, total_rows, self.row_height)
                .max(fr);
            let mut last = self
                .row_heights
                .row_at(abs_bot.saturating_sub(1), total_rows, self.row_height)
                .saturating_add(1)
                .min(total_rows);
            if last < first {
                last = first;
            }
            first..last
        } else {
            fr..fr
        };

        // Visible scrolling column range via binary search over prefix widths (O(log C))
        let scroll_cols = if fc < total_cols && content_w > 0 {
            let abs_left = (frozen_w as u64).saturating_add(sx);
            let abs_right = abs_left.saturating_add(content_w as u64);
            let first = self
                .col_offsets
                .partition_point(|&edge| edge <= abs_left)
                .saturating_sub(1)
                .max(fc)
                .min(total_cols);
            let last = self
                .col_offsets
                .partition_point(|&edge| edge < abs_right)
                .max(first)
                .min(total_cols);
            first..last
        } else {
            fc..fc
        };

        GridGeometry {
            inner,
            frozen_rows: fr,
            frozen_cols: fc,
            frozen_w: frozen_w as u64,
            frozen_h: frozen_h as u64,
            scroll_x: sx,
            scroll_y: sy,
            max_scroll_x,
            max_scroll_y,
            scroll_content_w,
            scroll_content_h,
            corner_header,
            frozen_col_headers,
            scroll_col_headers,
            frozen_row_headers,
            scroll_row_headers,
            corner_cells,
            frozen_row_cells,
            frozen_col_cells,
            body_cells,
            v_scrollbar,
            h_scrollbar,
            scroll_rows,
            scroll_cols,
        }
    }

    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(super) fn cell_rect(&self, g: &GridGeometry, coord: CellCoord) -> Option<Rect> {
        if coord.row >= self.row_count() || coord.col >= self.col_count() {
            return None;
        }
        let col_left = self.col_offsets[coord.col];
        let col_w = (self.col_offsets[coord.col + 1] - col_left) as i32;
        let row_top = self.row_heights.top_of(coord.row, self.row_height);
        let row_h = i32::from(self.row_heights.height_of(coord.row, self.row_height));

        let x = if coord.col < g.frozen_cols {
            g.corner_cells.left().saturating_add(col_left as i32)
        } else {
            let rel = col_left as i128 - g.frozen_w as i128 - g.scroll_x as i128;
            g.body_cells
                .left()
                .saturating_add(rel.clamp(-32_000, 32_000) as i32)
        };
        let y = if coord.row < g.frozen_rows {
            g.corner_cells.top().saturating_add(row_top as i32)
        } else {
            let rel = row_top as i128 - g.frozen_h as i128 - g.scroll_y as i128;
            g.body_cells
                .top()
                .saturating_add(rel.clamp(-32_000, 32_000) as i32)
        };
        Some(Rect::new(x, y, col_w, row_h))
    }

    pub(super) fn reveal_scroll(&self, g: &GridGeometry, coord: CellCoord) -> (u64, u64) {
        let mut sx = g.scroll_x;
        let mut sy = g.scroll_y;
        if coord.col >= g.frozen_cols && coord.col < self.col_count() {
            let c_left = self.col_offsets[coord.col].saturating_sub(g.frozen_w);
            let c_right = self.col_offsets[coord.col + 1].saturating_sub(g.frozen_w);
            let view_w = g
                .body_cells
                .right()
                .saturating_sub(g.body_cells.left())
                .max(0) as u64;
            if c_left < sx {
                sx = c_left;
            } else if c_right > sx.saturating_add(view_w) {
                sx = c_right.saturating_sub(view_w);
            }
        }
        if coord.row >= g.frozen_rows && coord.row < self.row_count() {
            let r_top = self
                .row_heights
                .top_of(coord.row, self.row_height)
                .saturating_sub(g.frozen_h);
            let r_bot = r_top.saturating_add(u64::from(
                self.row_heights.height_of(coord.row, self.row_height),
            ));
            let view_h = g
                .body_cells
                .bottom()
                .saturating_sub(g.body_cells.top())
                .max(0) as u64;
            if r_top < sy {
                sy = r_top;
            } else if r_bot > sy.saturating_add(view_h) {
                sy = r_bot.saturating_sub(view_h);
            }
        }
        (sx.min(g.max_scroll_x), sy.min(g.max_scroll_y))
    }

    pub(super) fn hit_test(&self, g: &GridGeometry, x: i32, y: i32) -> GridHit {
        if g.v_scrollbar.is_some_and(|r| r.contains(x, y)) {
            return GridHit::VScrollbar;
        }
        if g.h_scrollbar.is_some_and(|r| r.contains(x, y)) {
            return GridHit::HScrollbar;
        }
        // Check column headers & resize handles
        if g.frozen_col_headers.contains(x, y) {
            let local_x = (x - g.frozen_col_headers.left()).max(0) as u64;
            for c in 0..g.frozen_cols {
                let right = self.col_offsets[c + 1];
                if self.columns[c].resizable
                    && (local_x as i64 - right as i64).abs() <= i64::from(RESIZE_HANDLE_HALF)
                {
                    return GridHit::ColumnResizeHandle(c);
                }
            }
            let c = self
                .col_offsets
                .partition_point(|&edge| edge <= local_x)
                .saturating_sub(1);
            if c < g.frozen_cols {
                return GridHit::ColumnHeader(c);
            }
        }
        if g.scroll_col_headers.contains(x, y) {
            let abs_x = g
                .frozen_w
                .saturating_add(g.scroll_x)
                .saturating_add((x - g.scroll_col_headers.left()).max(0) as u64);
            for c in g.scroll_cols.clone() {
                let right = self.col_offsets[c + 1];
                if self.columns[c].resizable
                    && (abs_x as i64 - right as i64).abs() <= i64::from(RESIZE_HANDLE_HALF)
                {
                    return GridHit::ColumnResizeHandle(c);
                }
            }
            let c = self
                .col_offsets
                .partition_point(|&edge| edge <= abs_x)
                .saturating_sub(1);
            if c >= g.frozen_cols && c < self.col_count() {
                return GridHit::ColumnHeader(c);
            }
        }
        if g.corner_header.contains(x, y) {
            return GridHit::CornerHeader;
        }
        // 4-quadrant cell regions (strictly non-overlapping)
        let row = if g.corner_cells.contains(x, y) || g.frozen_row_cells.contains(x, y) {
            let local_y = (y - g.corner_cells.top()).max(0) as u64;
            let r = self
                .row_heights
                .row_at(local_y, self.row_count(), self.row_height);
            (r < g.frozen_rows).then_some(r)
        } else if g.frozen_col_cells.contains(x, y) || g.body_cells.contains(x, y) {
            let abs_y = g
                .frozen_h
                .saturating_add(g.scroll_y)
                .saturating_add((y - g.body_cells.top()).max(0) as u64);
            let r = self
                .row_heights
                .row_at(abs_y, self.row_count(), self.row_height);
            (r >= g.frozen_rows && r < self.row_count()).then_some(r)
        } else {
            None
        };
        let col = if g.corner_cells.contains(x, y) || g.frozen_col_cells.contains(x, y) {
            let local_x = (x - g.corner_cells.left()).max(0) as u64;
            let c = self
                .col_offsets
                .partition_point(|&edge| edge <= local_x)
                .saturating_sub(1);
            (c < g.frozen_cols).then_some(c)
        } else if g.frozen_row_cells.contains(x, y) || g.body_cells.contains(x, y) {
            let abs_x = g
                .frozen_w
                .saturating_add(g.scroll_x)
                .saturating_add((x - g.body_cells.left()).max(0) as u64);
            let c = self
                .col_offsets
                .partition_point(|&edge| edge <= abs_x)
                .saturating_sub(1);
            (c >= g.frozen_cols && c < self.col_count()).then_some(c)
        } else {
            None
        };
        if let (Some(r), Some(c)) = (row, col) {
            return GridHit::Cell(CellCoord::new(r, c));
        }
        GridHit::None
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(not(feature = "text"), allow(dead_code))]
pub(super) struct GridGeometry {
    pub inner: Rect,
    pub frozen_rows: usize,
    pub frozen_cols: usize,
    pub frozen_w: u64,
    pub frozen_h: u64,
    pub scroll_x: u64,
    pub scroll_y: u64,
    pub max_scroll_x: u64,
    pub max_scroll_y: u64,
    pub scroll_content_w: u64,
    pub scroll_content_h: u64,
    pub corner_header: Rect,
    pub frozen_col_headers: Rect,
    pub scroll_col_headers: Rect,
    pub frozen_row_headers: Rect,
    pub scroll_row_headers: Rect,
    pub corner_cells: Rect,
    pub frozen_row_cells: Rect,
    pub frozen_col_cells: Rect,
    pub body_cells: Rect,
    pub v_scrollbar: Option<Rect>,
    pub h_scrollbar: Option<Rect>,
    pub scroll_rows: Range<usize>,
    pub scroll_cols: Range<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GridHit {
    None,
    CornerHeader,
    ColumnHeader(usize),
    ColumnResizeHandle(usize),
    Cell(CellCoord),
    VScrollbar,
    HScrollbar,
}

#[derive(Clone, Debug)]
pub(super) struct GridEditSession {
    pub coord: CellCoord,
    pub row_id: u64,
    pub source_revision: u64,
    pub original: String,
    pub draft: String,
    pub caret: usize,
    pub selection: Range<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum GridDrag {
    #[default]
    None,
    Selecting,
    ResizingCol {
        col: usize,
        start_x: i32,
        start_w: u16,
    },
    VScroll,
    HScroll,
}

#[derive(Default)]
pub(super) struct GridState {
    pub id: Option<ElementId>,
    pub scroll_x: u64,
    pub scroll_y: u64,
    pub anchor: Option<CellCoord>,
    pub focus: Option<CellCoord>,
    pub ranges: Vec<CellRange>,
    pub hover_cell: Option<CellCoord>,
    pub hover_header: Option<usize>,
    drag: GridDrag,
    pub edit: Option<GridEditSession>,
    pub events: Vec<GridEvent>,
}

impl GridState {
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(super) fn is_selected(&self, coord: CellCoord) -> bool {
        self.ranges.iter().any(|r| r.contains(coord))
    }

    pub(super) fn set_single(&mut self, coord: CellCoord) {
        self.anchor = Some(coord);
        self.focus = Some(coord);
        self.ranges.clear();
        self.ranges.push(CellRange::single(coord));
    }

    pub(super) fn extend_to(&mut self, coord: CellCoord) {
        let anchor = self.anchor.unwrap_or(coord);
        self.anchor = Some(anchor);
        self.focus = Some(coord);
        if self.ranges.is_empty() {
            self.ranges.push(CellRange::new(anchor, coord));
        } else if let Some(last) = self.ranges.last_mut() {
            *last = CellRange::new(anchor, coord);
        }
    }

    pub(super) fn add_range(&mut self, range: CellRange) {
        if self.ranges.len() < GRID_MAX_SELECTION_RANGES {
            self.ranges.push(range);
        } else if let Some(last) = self.ranges.last_mut() {
            *last = range;
        }
        self.anchor = Some(range.start);
        self.focus = Some(range.end);
    }

    fn emit_selection(&mut self) {
        if self.events.len() < 64 {
            self.events.push(GridEvent::SelectionChanged {
                focus: self.focus,
                ranges: self.ranges.clone(),
            });
        }
    }
}

/// Collection of active grid states inside `Ui` (zero heap allocation when no grid is mounted).
#[derive(Default)]
pub(super) struct GridTracker {
    states: Vec<GridState>,
}

impl GridTracker {
    pub(super) fn get(&self, id: ElementId) -> Option<&GridState> {
        self.states.iter().find(|s| s.id == Some(id))
    }

    pub(super) fn get_mut(&mut self, id: ElementId) -> &mut GridState {
        if let Some(pos) = self.states.iter().position(|s| s.id == Some(id)) {
            return &mut self.states[pos];
        }
        self.states.push(GridState {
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

    pub(super) fn is_editing(&self, id: ElementId) -> bool {
        self.get(id).is_some_and(|s| s.edit.is_some())
    }

    pub(super) fn reconcile(&mut self, nodes: &[Node]) {
        self.states.retain(|s| {
            s.id.is_some_and(|id| {
                nodes.iter().any(|n| {
                    n.leaf.id == id && matches!(n.leaf.appearance, Appearance::DataGrid(_))
                })
            })
        });
        for node in nodes {
            let Appearance::DataGrid(grid) = &node.leaf.appearance else {
                continue;
            };
            let st = self.get_mut(node.leaf.id);
            if let Some(x) = grid.committed_scroll.0 {
                st.scroll_x = x;
            }
            if let Some(y) = grid.committed_scroll.1 {
                st.scroll_y = y;
            }
            if let Some(f) = grid.committed_focus {
                st.focus = Some(f);
                if st.anchor.is_none() {
                    st.anchor = Some(f);
                }
            }
            if let Some(ranges) = &grid.committed_ranges {
                st.ranges.clear();
                st.ranges
                    .extend(ranges.iter().copied().take(GRID_MAX_SELECTION_RANGES));
            }
            let rows = grid.row_count();
            let cols = grid.col_count();
            let g = grid.geometry(node.bounds, st.scroll_x, st.scroll_y);
            st.scroll_x = g.scroll_x;
            st.scroll_y = g.scroll_y;
            // Clamp focus & ranges on shrink/empty datasets
            if rows == 0 || cols == 0 {
                st.focus = None;
                st.anchor = None;
                st.ranges.clear();
                if let Some(ed) = st.edit.take() {
                    st.events.push(GridEvent::EditCancelled {
                        coord: ed.coord,
                        row_id: ed.row_id,
                    });
                }
                continue;
            }
            if let Some(f) = &mut st.focus {
                f.row = f.row.min(rows - 1);
                f.col = f.col.min(cols - 1);
            }
            if let Some(a) = &mut st.anchor {
                a.row = a.row.min(rows - 1);
                a.col = a.col.min(cols - 1);
            }
            for r in &mut st.ranges {
                r.start.row = r.start.row.min(rows - 1);
                r.start.col = r.start.col.min(cols - 1);
                r.end.row = r.end.row.min(rows - 1);
                r.end.col = r.end.col.min(cols - 1);
            }
            // Stale row identity guard: never commit/continue editing a reordered or removed row.
            if let Some(ed) = &st.edit {
                let valid = ed.coord.row < rows
                    && ed.coord.col < cols
                    && grid.source.row_id(ed.coord.row) == ed.row_id
                    && grid.source.revision() == ed.source_revision;
                if !valid {
                    let cancelled = st.edit.take().unwrap();
                    st.events.push(GridEvent::EditCancelled {
                        coord: cancelled.coord,
                        row_id: cancelled.row_id,
                    });
                }
            }
        }
    }
}

impl Ui {
    /// Drain typed proposals emitted by a [`DataGrid`] during the last dispatch/action.
    pub fn take_grid_events(&mut self, id: ElementId) -> Vec<GridEvent> {
        self.grids
            .states
            .iter_mut()
            .find(|s| s.id == Some(id))
            .map(|s| std::mem::take(&mut s.events))
            .unwrap_or_default()
    }

    /// Inspect typed proposals emitted by a [`DataGrid`] without consuming them.
    pub fn grid_events(&self, id: ElementId) -> &[GridEvent] {
        self.grids.get(id).map_or(&[], |s| s.events.as_slice())
    }

    pub(super) fn grid_node(&self, id: ElementId) -> Option<(usize, &Node, &DataGridNode)> {
        self.layout.nodes.iter().enumerate().find_map(|(i, n)| {
            if n.leaf.id == id
                && !n.leaf.disabled
                && let Appearance::DataGrid(grid) = &n.leaf.appearance
            {
                Some((i, n, grid.as_ref()))
            } else {
                None
            }
        })
    }

    pub(super) fn is_editing_grid(&self) -> bool {
        self.focus
            .is_some_and(|id| id.role == Role::DataGrid && self.grids.is_editing(id))
    }

    pub(super) fn grid_wheel(&mut self, x: i32, y: i32, dx: i32, dy: i32) -> bool {
        let Some(id) = self.hit(x, y).filter(|id| id.role == Role::DataGrid) else {
            return false;
        };
        let old = self
            .grids
            .get(id)
            .map_or((0, 0), |s| (s.scroll_x, s.scroll_y));
        let Some((_, node, grid)) = self.grid_node(id) else {
            return false;
        };
        let bounds = node.bounds;
        let next_x = if dx > 0 {
            old.0.saturating_add(dx as u64)
        } else {
            old.0.saturating_sub(dx.unsigned_abs() as u64)
        };
        let next_y = if dy > 0 {
            old.1.saturating_add(dy as u64)
        } else {
            old.1.saturating_sub(dy.unsigned_abs() as u64)
        };
        let g = grid.geometry(bounds, next_x, next_y);
        let next = (g.scroll_x, g.scroll_y);
        let st = self.grids.get_mut(id);
        if next != old {
            st.scroll_x = next.0;
            st.scroll_y = next.1;
            st.events.push(GridEvent::ScrollChanged {
                x: next.0,
                y: next.1,
            });
            self.invalidate();
        }
        true
    }

    pub(super) fn grid_pointer_down(
        &mut self,
        id: ElementId,
        x: i32,
        y: i32,
        extend: bool,
    ) -> bool {
        let Some((_, node, grid)) = self.grid_node(id) else {
            return false;
        };
        let bounds = node.bounds;
        let (sx, sy) = self
            .grids
            .get(id)
            .map_or((0, 0), |s| (s.scroll_x, s.scroll_y));
        let g = grid.geometry(bounds, sx, sy);
        let hit = grid.hit_test(&g, x, y);
        match hit {
            GridHit::ColumnResizeHandle(col) => {
                let start_w = grid.columns[col].width;
                let st = self.grids.get_mut(id);
                st.drag = GridDrag::ResizingCol {
                    col,
                    start_x: x,
                    start_w,
                };
                self.invalidate();
                true
            }
            GridHit::ColumnHeader(col) => {
                let sortable = grid.columns[col].sortable;
                let next_dir = grid.columns[col].sort.next();
                if sortable {
                    self.grids
                        .get_mut(id)
                        .events
                        .push(GridEvent::SortRequested {
                            col,
                            direction: next_dir,
                        });
                    self.invalidate();
                }
                true
            }
            GridHit::Cell(coord) => {
                let (nsx, nsy) = grid.reveal_scroll(&g, coord);
                // Cancel any active edit on another cell before moving focus.
                self.grid_cancel_edit_if_other(id, Some(coord));
                let st = self.grids.get_mut(id);
                st.drag = GridDrag::Selecting;
                if extend {
                    st.extend_to(coord);
                } else {
                    st.set_single(coord);
                }
                st.emit_selection();
                if (nsx, nsy) != (st.scroll_x, st.scroll_y) {
                    st.scroll_x = nsx;
                    st.scroll_y = nsy;
                    st.events.push(GridEvent::ScrollChanged { x: nsx, y: nsy });
                }
                self.invalidate();
                true
            }
            GridHit::VScrollbar => {
                if let Some(bar) = g.v_scrollbar {
                    let h = bar.bottom().saturating_sub(bar.top()).max(1) as u64;
                    let frac = (y.clamp(bar.top(), bar.bottom()) - bar.top()) as u64;
                    let target = ((frac as u128 * g.max_scroll_y as u128) / h as u128) as u64;
                    let st = self.grids.get_mut(id);
                    st.drag = GridDrag::VScroll;
                    if target != st.scroll_y {
                        st.scroll_y = target;
                        st.events.push(GridEvent::ScrollChanged {
                            x: st.scroll_x,
                            y: target,
                        });
                    }
                    self.invalidate();
                }
                true
            }
            GridHit::HScrollbar => {
                if let Some(bar) = g.h_scrollbar {
                    let w = bar.right().saturating_sub(bar.left()).max(1) as u64;
                    let frac = (x.clamp(bar.left(), bar.right()) - bar.left()) as u64;
                    let target = ((frac as u128 * g.max_scroll_x as u128) / w as u128) as u64;
                    let st = self.grids.get_mut(id);
                    st.drag = GridDrag::HScroll;
                    if target != st.scroll_x {
                        st.scroll_x = target;
                        st.events.push(GridEvent::ScrollChanged {
                            x: target,
                            y: st.scroll_y,
                        });
                    }
                    self.invalidate();
                }
                true
            }
            GridHit::CornerHeader | GridHit::None => true,
        }
    }

    pub(super) fn grid_pointer_move(&mut self, id: ElementId, x: i32, y: i32, dragging: bool) {
        let Some((_, node, grid)) = self.grid_node(id) else {
            return;
        };
        let bounds = node.bounds;
        let (sx, sy, drag) = self
            .grids
            .get(id)
            .map_or((0, 0, GridDrag::None), |s| (s.scroll_x, s.scroll_y, s.drag));
        let g = grid.geometry(bounds, sx, sy);
        if dragging {
            match drag {
                GridDrag::ResizingCol {
                    col,
                    start_x,
                    start_w,
                } => {
                    if let Some(meta) = grid.columns.get(col) {
                        let delta = x.saturating_sub(start_x);
                        let new_w = (i32::from(start_w).saturating_add(delta))
                            .clamp(i32::from(meta.min_width), i32::from(meta.max_width))
                            as u16;
                        self.grids
                            .get_mut(id)
                            .events
                            .push(GridEvent::ColumnResized { col, width: new_w });
                        self.invalidate();
                    }
                    return;
                }
                GridDrag::Selecting => {
                    if let GridHit::Cell(coord) = grid.hit_test(&g, x, y) {
                        let st = self.grids.get_mut(id);
                        if st.focus != Some(coord) {
                            st.extend_to(coord);
                            st.emit_selection();
                            self.invalidate();
                        }
                    }
                    return;
                }
                GridDrag::VScroll => {
                    if let Some(bar) = g.v_scrollbar {
                        let h = bar.bottom().saturating_sub(bar.top()).max(1) as u64;
                        let frac = (y.clamp(bar.top(), bar.bottom()) - bar.top()) as u64;
                        let target = ((frac as u128 * g.max_scroll_y as u128) / h as u128) as u64;
                        let st = self.grids.get_mut(id);
                        if target != st.scroll_y {
                            st.scroll_y = target;
                            st.events.push(GridEvent::ScrollChanged {
                                x: st.scroll_x,
                                y: target,
                            });
                            self.invalidate();
                        }
                    }
                    return;
                }
                GridDrag::HScroll => {
                    if let Some(bar) = g.h_scrollbar {
                        let w = bar.right().saturating_sub(bar.left()).max(1) as u64;
                        let frac = (x.clamp(bar.left(), bar.right()) - bar.left()) as u64;
                        let target = ((frac as u128 * g.max_scroll_x as u128) / w as u128) as u64;
                        let st = self.grids.get_mut(id);
                        if target != st.scroll_x {
                            st.scroll_x = target;
                            st.events.push(GridEvent::ScrollChanged {
                                x: target,
                                y: st.scroll_y,
                            });
                            self.invalidate();
                        }
                    }
                    return;
                }
                GridDrag::None => {}
            }
        }
        let hit = grid.hit_test(&g, x, y);
        let st = self.grids.get_mut(id);
        let (hc, hh) = match hit {
            GridHit::Cell(c) => (Some(c), None),
            GridHit::ColumnHeader(c) | GridHit::ColumnResizeHandle(c) => (None, Some(c)),
            _ => (None, None),
        };
        if st.hover_cell != hc || st.hover_header != hh {
            st.hover_cell = hc;
            st.hover_header = hh;
            self.invalidate();
        }
    }

    pub(super) fn grid_pointer_up(&mut self, id: ElementId) {
        if let Some(st) = self.grids.states.iter_mut().find(|s| s.id == Some(id)) {
            st.drag = GridDrag::None;
        }
    }

    pub(super) fn grid_start_edit(&mut self, id: ElementId) -> bool {
        let Some((_, _, grid)) = self.grid_node(id) else {
            return false;
        };
        let rows = grid.row_count();
        let cols = grid.col_count();
        if rows == 0 || cols == 0 {
            return false;
        }
        let coord = self
            .grids
            .get(id)
            .and_then(|s| s.focus)
            .unwrap_or(CellCoord::new(0, 0));
        if coord.row >= rows || coord.col >= cols {
            return false;
        }
        let col_meta = &grid.columns[coord.col];
        let mut scratch = String::new();
        let mut content = CellContent::new(&mut scratch, col_meta.align, col_meta.editable);
        grid.source.cell(coord.row, coord.col, &mut content);
        if !content.editable {
            return false;
        }
        let original = scratch;
        let row_id = grid.source.row_id(coord.row);
        let rev = grid.source.revision();
        let len = original.len();
        let st = self.grids.get_mut(id);
        st.edit = Some(GridEditSession {
            coord,
            row_id,
            source_revision: rev,
            draft: original.clone(),
            original,
            caret: len,
            selection: 0..len,
        });
        st.events.push(GridEvent::EditStarted { coord, row_id });
        self.invalidate();
        true
    }

    pub(super) fn grid_commit_edit(&mut self, id: ElementId) -> bool {
        let valid = {
            let Some((_, _, grid)) = self.grid_node(id) else {
                return false;
            };
            let Some(ed) = self.grids.get(id).and_then(|s| s.edit.as_ref()) else {
                return false;
            };
            ed.coord.row < grid.row_count()
                && grid.source.row_id(ed.coord.row) == ed.row_id
                && grid.source.revision() == ed.source_revision
        };
        let Some(ed) = self.grids.get_mut(id).edit.take() else {
            return false;
        };
        let st = self.grids.get_mut(id);
        if valid {
            st.events.push(GridEvent::EditCommitted {
                coord: ed.coord,
                row_id: ed.row_id,
                original: ed.original,
                value: ed.draft,
            });
        } else {
            st.events.push(GridEvent::EditCancelled {
                coord: ed.coord,
                row_id: ed.row_id,
            });
        }
        self.invalidate();
        valid
    }

    pub(super) fn grid_cancel_edit(&mut self, id: ElementId) -> bool {
        let Some(ed) = self.grids.get_mut(id).edit.take() else {
            return false;
        };
        self.grids
            .get_mut(id)
            .events
            .push(GridEvent::EditCancelled {
                coord: ed.coord,
                row_id: ed.row_id,
            });
        self.invalidate();
        true
    }

    fn grid_cancel_edit_if_other(&mut self, id: ElementId, target: Option<CellCoord>) {
        if let Some(ed) = self.grids.get(id).and_then(|s| s.edit.as_ref())
            && Some(ed.coord) != target
        {
            self.grid_cancel_edit(id);
        }
    }

    pub(super) fn grid_text(&mut self, id: ElementId, text: &str) -> bool {
        let cleaned: String = text.chars().filter(|&c| single_line_char(c)).collect();
        if cleaned.is_empty() {
            return true;
        }
        if !self.grids.is_editing(id) && !self.grid_start_edit(id) {
            return true;
        }
        if let Some(ed) = self.grids.get_mut(id).edit.as_mut() {
            if !ed.selection.is_empty() {
                ed.draft.replace_range(ed.selection.clone(), &cleaned);
                ed.caret = ed.selection.start + cleaned.len();
                ed.selection = ed.caret..ed.caret;
            } else {
                ed.draft.insert_str(ed.caret, &cleaned);
                ed.caret += cleaned.len();
            }
            self.invalidate();
        }
        true
    }

    pub(super) fn grid_key(&mut self, id: ElementId, key: Key, shift: bool) -> bool {
        // Active cell edit session intercepts editing keys cleanly.
        if self.grids.is_editing(id) {
            match key {
                Key::Enter => {
                    self.grid_commit_edit(id);
                    return true;
                }
                Key::Escape => {
                    self.grid_cancel_edit(id);
                    return true;
                }
                Key::Backspace => {
                    if let Some(ed) = self.grids.get_mut(id).edit.as_mut() {
                        if !ed.selection.is_empty() {
                            ed.draft.replace_range(ed.selection.clone(), "");
                            ed.caret = ed.selection.start;
                            ed.selection = ed.caret..ed.caret;
                        } else if ed.caret > 0 {
                            let prev = ed.draft[..ed.caret]
                                .grapheme_indices(true)
                                .next_back()
                                .map_or(0, |(i, _)| i);
                            ed.draft.replace_range(prev..ed.caret, "");
                            ed.caret = prev;
                        }
                        self.invalidate();
                    }
                    return true;
                }
                Key::Delete => {
                    if let Some(ed) = self.grids.get_mut(id).edit.as_mut() {
                        if !ed.selection.is_empty() {
                            ed.draft.replace_range(ed.selection.clone(), "");
                            ed.caret = ed.selection.start;
                            ed.selection = ed.caret..ed.caret;
                        } else if ed.caret < ed.draft.len() {
                            let next = ed.draft[ed.caret..]
                                .grapheme_indices(true)
                                .nth(1)
                                .map_or(ed.draft.len(), |(i, _)| ed.caret + i);
                            ed.draft.replace_range(ed.caret..next, "");
                        }
                        self.invalidate();
                    }
                    return true;
                }
                Key::ArrowLeft => {
                    if let Some(ed) = self.grids.get_mut(id).edit.as_mut() {
                        let prev = ed.draft[..ed.caret]
                            .grapheme_indices(true)
                            .next_back()
                            .map_or(0, |(i, _)| i);
                        ed.caret = prev;
                        ed.selection = prev..prev;
                        self.invalidate();
                    }
                    return true;
                }
                Key::ArrowRight => {
                    if let Some(ed) = self.grids.get_mut(id).edit.as_mut() {
                        let next = ed.draft[ed.caret..]
                            .grapheme_indices(true)
                            .nth(1)
                            .map_or(ed.draft.len(), |(i, _)| ed.caret + i);
                        ed.caret = next;
                        ed.selection = next..next;
                        self.invalidate();
                    }
                    return true;
                }
                Key::Home => {
                    if let Some(ed) = self.grids.get_mut(id).edit.as_mut() {
                        ed.caret = 0;
                        ed.selection = 0..0;
                        self.invalidate();
                    }
                    return true;
                }
                Key::End => {
                    if let Some(ed) = self.grids.get_mut(id).edit.as_mut() {
                        let end = boundary(&ed.draft, ed.draft.len());
                        ed.caret = end;
                        ed.selection = end..end;
                        self.invalidate();
                    }
                    return true;
                }
                Key::SelectAll => {
                    if let Some(ed) = self.grids.get_mut(id).edit.as_mut() {
                        ed.selection = 0..ed.draft.len();
                        ed.caret = ed.draft.len();
                        self.invalidate();
                    }
                    return true;
                }
                _ => return true,
            }
        }

        let Some((_, node, grid)) = self.grid_node(id) else {
            return false;
        };
        let rows = grid.row_count();
        let cols = grid.col_count();
        if rows == 0 || cols == 0 {
            return false;
        }
        let bounds = node.bounds;
        let (sx, sy, cur_focus) = self
            .grids
            .get(id)
            .map_or((0, 0, None), |s| (s.scroll_x, s.scroll_y, s.focus));
        let g = grid.geometry(bounds, sx, sy);
        let page = g.scroll_rows.len().saturating_sub(1).max(1);
        let cur = cur_focus.unwrap_or(CellCoord::new(0, 0));

        match key {
            Key::Enter => {
                self.grid_start_edit(id);
                true
            }
            Key::SelectAll => {
                let st = self.grids.get_mut(id);
                st.anchor = Some(CellCoord::new(0, 0));
                st.focus = Some(CellCoord::new(rows - 1, cols - 1));
                st.ranges.clear();
                st.ranges.push(CellRange::new(
                    CellCoord::new(0, 0),
                    CellCoord::new(rows - 1, cols - 1),
                ));
                st.emit_selection();
                self.invalidate();
                true
            }
            Key::Copy => {
                let (text, truncated) = self.grid_copy_selection(id);
                if !text.is_empty() {
                    self.editor.clipboard = Some(text.clone());
                    self.grids
                        .get_mut(id)
                        .events
                        .push(GridEvent::CopyRequested { text, truncated });
                }
                true
            }
            Key::ArrowUp
            | Key::ArrowDown
            | Key::ArrowLeft
            | Key::ArrowRight
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown => {
                let next = match key {
                    Key::ArrowUp => CellCoord::new(cur.row.saturating_sub(1), cur.col),
                    Key::ArrowDown => CellCoord::new((cur.row + 1).min(rows - 1), cur.col),
                    Key::ArrowLeft => CellCoord::new(cur.row, cur.col.saturating_sub(1)),
                    Key::ArrowRight => CellCoord::new(cur.row, (cur.col + 1).min(cols - 1)),
                    Key::Home => CellCoord::new(cur.row, 0),
                    Key::End => CellCoord::new(cur.row, cols - 1),
                    Key::PageUp => CellCoord::new(cur.row.saturating_sub(page), cur.col),
                    Key::PageDown => CellCoord::new((cur.row + page).min(rows - 1), cur.col),
                    _ => cur,
                };
                self.grid_move_to(id, next, shift);
                true
            }
            _ => false,
        }
    }

    pub(super) fn grid_move_to(&mut self, id: ElementId, next: CellCoord, extend: bool) -> bool {
        let Some((_, node, grid)) = self.grid_node(id) else {
            return false;
        };
        let rows = grid.row_count();
        let cols = grid.col_count();
        if rows == 0 || cols == 0 {
            return false;
        }
        let clamped = CellCoord::new(next.row.min(rows - 1), next.col.min(cols - 1));
        let bounds = node.bounds;
        let (sx, sy) = self
            .grids
            .get(id)
            .map_or((0, 0), |s| (s.scroll_x, s.scroll_y));
        let g = grid.geometry(bounds, sx, sy);
        let (nsx, nsy) = grid.reveal_scroll(&g, clamped);
        let st = self.grids.get_mut(id);
        // Collapsing a range changes the selection even when its endpoint stays focused.
        let changed_sel =
            st.focus != Some(clamped) || st.ranges != [CellRange::single(clamped)] || extend;
        if extend {
            st.extend_to(clamped);
        } else {
            st.set_single(clamped);
        }
        if changed_sel {
            st.emit_selection();
        }
        if (nsx, nsy) != (st.scroll_x, st.scroll_y) {
            st.scroll_x = nsx;
            st.scroll_y = nsy;
            st.events.push(GridEvent::ScrollChanged { x: nsx, y: nsy });
        }
        self.invalidate();
        true
    }

    pub(super) fn grid_select_range(&mut self, id: ElementId, range: CellRange) -> bool {
        let Some((_, node, grid)) = self.grid_node(id) else {
            return false;
        };
        let rows = grid.row_count();
        let cols = grid.col_count();
        if rows == 0 || cols == 0 {
            return false;
        }
        let clamped = CellRange::new(
            CellCoord::new(range.start.row.min(rows - 1), range.start.col.min(cols - 1)),
            CellCoord::new(range.end.row.min(rows - 1), range.end.col.min(cols - 1)),
        );
        let bounds = node.bounds;
        let (sx, sy) = self
            .grids
            .get(id)
            .map_or((0, 0), |s| (s.scroll_x, s.scroll_y));
        let g = grid.geometry(bounds, sx, sy);
        let (nsx, nsy) = grid.reveal_scroll(&g, clamped.end);
        let st = self.grids.get_mut(id);
        st.ranges.clear();
        st.add_range(clamped);
        st.emit_selection();
        if (nsx, nsy) != (st.scroll_x, st.scroll_y) {
            st.scroll_x = nsx;
            st.scroll_y = nsy;
            st.events.push(GridEvent::ScrollChanged { x: nsx, y: nsy });
        }
        self.invalidate();
        true
    }

    /// Bounded TSV clipboard export capped at `GRID_CLIPBOARD_MAX_CELLS` and `GRID_CLIPBOARD_MAX_BYTES`.
    pub(super) fn grid_copy_selection(&self, id: ElementId) -> (String, bool) {
        let Some((_, _, grid)) = self.grid_node(id) else {
            return (String::new(), false);
        };
        let Some(st) = self.grids.get(id) else {
            return (String::new(), false);
        };
        let Some(&range) = st.ranges.last() else {
            return (String::new(), false);
        };
        let (r0, r1, c0, c1) = range.bounds();
        let mut out = String::new();
        let mut scratch = String::new();
        let mut cells = 0usize;
        let mut truncated = false;
        'rows: for r in r0..=r1 {
            if r > r0 {
                if out.len() + 1 > GRID_CLIPBOARD_MAX_BYTES {
                    truncated = true;
                    break;
                }
                out.push('\n');
            }
            for c in c0..=c1 {
                if cells >= GRID_CLIPBOARD_MAX_CELLS {
                    truncated = true;
                    break 'rows;
                }
                if c > c0 {
                    out.push('\t');
                }
                let meta = &grid.columns[c];
                let mut content = CellContent::new(&mut scratch, meta.align, meta.editable);
                grid.source.cell(r, c, &mut content);
                if out.len() + content.as_str().len() > GRID_CLIPBOARD_MAX_BYTES {
                    truncated = true;
                    break 'rows;
                }
                out.push_str(content.as_str());
                cells += 1;
            }
        }
        (out, truncated)
    }

    pub(super) fn grid_semantic(&self, node: &Node, grid: &DataGridNode) -> GridSemantic {
        let st = self.grids.get(node.leaf.id);
        let (sx, sy) = st.map_or((0, 0), |s| (s.scroll_x, s.scroll_y));
        let g = grid.geometry(node.bounds, sx, sy);
        GridSemantic {
            total_rows: grid.row_count(),
            total_cols: grid.col_count(),
            frozen_rows: g.frozen_rows,
            frozen_cols: g.frozen_cols,
            visible_rows: (g.scroll_rows.start, g.scroll_rows.end),
            visible_cols: (g.scroll_cols.start, g.scroll_cols.end),
            focused_cell: st.and_then(|s| s.focus),
            selection: st.map_or_else(Vec::new, |s| s.ranges.clone()),
            editing: st
                .and_then(|s| s.edit.as_ref())
                .map(|e| (e.coord, e.draft.clone())),
            scroll: (g.scroll_x, g.scroll_y),
        }
    }

    /// Key dispatch helper when KeyState is Down or Repeat.
    pub(super) fn grid_key_state(&mut self, id: ElementId, key: Key, state: KeyState) -> bool {
        if !matches!(state, KeyState::Down | KeyState::Repeat) {
            return false;
        }
        self.grid_key(id, key, false)
    }
}
