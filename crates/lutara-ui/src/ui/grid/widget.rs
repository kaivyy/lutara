use super::*;

/// Two-axis virtualized native data grid component builder.
pub struct DataGrid {
    pub(in crate::ui) key: &'static str,
    pub(in crate::ui) label: String,
    pub(in crate::ui) source: Arc<dyn DataGridSource>,
    pub(in crate::ui) height: u16,
    pub(in crate::ui) row_height: u16,
    pub(in crate::ui) header_height: u16,
    pub(in crate::ui) frozen_rows: usize,
    pub(in crate::ui) frozen_cols: usize,
    pub(in crate::ui) scroll_x: Option<u64>,
    pub(in crate::ui) scroll_y: Option<u64>,
    pub(in crate::ui) focus: Option<CellCoord>,
    pub(in crate::ui) ranges: Option<Vec<CellRange>>,
    pub(in crate::ui) show_headers: bool,
    pub(in crate::ui) show_row_numbers: bool,
    pub(in crate::ui) row_heights: GridRowHeights,
    pub(in crate::ui) column_widths: Vec<u16>,
    pub(in crate::ui) style: GridStyle,
    pub(in crate::ui) font_family: Option<&'static str>,
    pub(in crate::ui) accents: Option<Box<Accents>>,
    pub(in crate::ui) disabled: bool,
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

    /// Set a custom font family for grid headers, cells, and row numbers without breaking `GridStyle` literals.
    pub fn font_family(mut self, family: &'static str) -> Self {
        self.font_family = Some(family);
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

    pub fn spring(mut self, spring: crate::ui::Spring) -> Self {
        self.accents
            .get_or_insert_with(Default::default)
            .set_spring(spring);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(in crate::ui) fn into_node(self) -> DataGridNode {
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
            font_family: self.font_family,
            accents: self.accents,
        }
    }
}

pub(in crate::ui) struct DataGridNode {
    pub(in crate::ui) source: Arc<dyn DataGridSource>,
    pub(in crate::ui) columns: Vec<GridColumn>,
    pub(in crate::ui) col_offsets: Vec<u64>,
    pub(in crate::ui) height: u16,
    pub(in crate::ui) row_height: u16,
    pub(in crate::ui) header_height: u16,
    pub(in crate::ui) frozen_rows: usize,
    pub(in crate::ui) frozen_cols: usize,
    pub(in crate::ui) committed_scroll: (Option<u64>, Option<u64>),
    pub(in crate::ui) committed_focus: Option<CellCoord>,
    pub(in crate::ui) committed_ranges: Option<Vec<CellRange>>,
    pub(in crate::ui) show_row_numbers: bool,
    pub(in crate::ui) row_heights: GridRowHeights,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(in crate::ui) style: GridStyle,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(in crate::ui) font_family: Option<&'static str>,
    pub(in crate::ui) accents: Option<Box<Accents>>,
}

impl DataGridNode {
    pub(in crate::ui) fn row_count(&self) -> usize {
        self.source.row_count()
    }

    pub(in crate::ui) fn col_count(&self) -> usize {
        self.columns.len()
    }

    pub(in crate::ui) fn effective_frozen(&self, inner_w: i32, inner_h: i32) -> (usize, usize) {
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

    pub(in crate::ui) fn geometry(
        &self,
        bounds: Rect,
        scroll_x: u64,
        scroll_y: u64,
    ) -> GridGeometry {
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
    pub(in crate::ui) fn cell_rect(&self, g: &GridGeometry, coord: CellCoord) -> Option<Rect> {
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

    pub(in crate::ui) fn reveal_scroll(&self, g: &GridGeometry, coord: CellCoord) -> (u64, u64) {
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

    pub(in crate::ui) fn hit_test(&self, g: &GridGeometry, x: i32, y: i32) -> GridHit {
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
