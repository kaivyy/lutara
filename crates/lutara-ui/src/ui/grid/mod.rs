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
    pub(in crate::ui) fn new(
        buf: &'a mut String,
        default_align: CellAlign,
        editable: bool,
    ) -> Self {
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
        let def = default_height.max(16);
        match self.overrides.binary_search_by_key(&row, |e| e.0) {
            Ok(idx) => self.overrides[idx].1,
            Err(_) => def,
        }
    }

    /// Logical Y coordinate of the top edge of `row` in pixels (`u64` overflow-safe).
    pub fn top_of(&self, row: usize, default_height: u16) -> u64 {
        if self.overrides.is_empty() {
            return (row as u64).saturating_mul(u64::from(default_height));
        }
        let base = (row as u64).saturating_mul(u64::from(default_height.max(16)));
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

    /// Logical row containing pixel offset `y` (`0..rows`) in `O(log K)` time.
    pub fn row_at(&self, y: u64, rows: usize, default_height: u16) -> usize {
        if rows == 0 {
            return 0;
        }
        if self.overrides.is_empty() {
            let dh = u64::from(default_height.max(1));
            return (y / dh).min((rows - 1) as u64) as usize;
        }
        let dh = u64::from(default_height.max(16));
        let apply_delta = |base: u64, delta: i64| {
            if delta >= 0 {
                base.saturating_add(delta as u64)
            } else {
                base.saturating_sub(delta.unsigned_abs())
            }
        };
        let k = self.overrides.partition_point(|&(row, _, cum)| {
            let bottom = apply_delta((row as u64).saturating_add(1).saturating_mul(dh), cum);
            bottom <= y
        });
        let (prev_row_end, prev_delta) = if k == 0 {
            (0usize, 0i64)
        } else {
            let (pr, _, pc) = self.overrides[k - 1];
            (pr.saturating_add(1), pc)
        };
        if let Some(&(row, _, _)) = self.overrides.get(k) {
            let top_k = apply_delta((row as u64).saturating_mul(dh), prev_delta);
            if y >= top_k {
                return row.min(rows - 1);
            }
        }
        let prev_top_end = apply_delta((prev_row_end as u64).saturating_mul(dh), prev_delta);
        let offset_rows = y.saturating_sub(prev_top_end) / dh;
        (prev_row_end as u64)
            .saturating_add(offset_rows)
            .min((rows - 1) as u64) as usize
    }

    #[cfg(test)]
    pub(crate) fn row_at_reference(&self, y: u64, rows: usize, default_height: u16) -> usize {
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

mod state;
mod widget;
pub(in crate::ui) use state::{GridGeometry, GridHit, GridTracker};
pub use widget::DataGrid;
pub(in crate::ui) use widget::DataGridNode;
