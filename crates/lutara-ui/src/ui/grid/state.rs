use super::*;

#[derive(Clone, Debug)]
#[cfg_attr(not(feature = "text"), allow(dead_code))]
pub(in crate::ui) struct GridGeometry {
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
pub(in crate::ui) enum GridHit {
    None,
    CornerHeader,
    ColumnHeader(usize),
    ColumnResizeHandle(usize),
    Cell(CellCoord),
    VScrollbar,
    HScrollbar,
}

#[derive(Clone, Debug)]
pub(in crate::ui) struct GridEditSession {
    pub coord: CellCoord,
    pub row_id: u64,
    pub source_revision: u64,
    pub original: String,
    pub draft: String,
    pub caret: usize,
    pub selection: Range<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::ui) enum GridDrag {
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
pub(in crate::ui) struct GridState {
    pub id: Option<ElementId>,
    pub scroll_x: u64,
    pub scroll_y: u64,
    pub anchor: Option<CellCoord>,
    pub focus: Option<CellCoord>,
    pub ranges: Vec<CellRange>,
    pub hover_cell: Option<CellCoord>,
    pub hover_header: Option<usize>,
    pub(in crate::ui) drag: GridDrag,
    pub edit: Option<GridEditSession>,
    pub last_click: Option<(std::time::Instant, CellCoord)>,
    pub events: Vec<GridEvent>,
}

impl GridState {
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(in crate::ui) fn is_selected(&self, coord: CellCoord) -> bool {
        self.ranges.iter().any(|r| r.contains(coord))
    }

    pub(in crate::ui) fn set_single(&mut self, coord: CellCoord) {
        self.anchor = Some(coord);
        self.focus = Some(coord);
        self.ranges.clear();
        self.ranges.push(CellRange::single(coord));
    }

    pub(in crate::ui) fn extend_to(&mut self, coord: CellCoord) {
        let anchor = self.anchor.unwrap_or(coord);
        self.anchor = Some(anchor);
        self.focus = Some(coord);
        if self.ranges.is_empty() {
            self.ranges.push(CellRange::new(anchor, coord));
        } else if let Some(last) = self.ranges.last_mut() {
            *last = CellRange::new(anchor, coord);
        }
    }

    pub(in crate::ui) fn add_range(&mut self, range: CellRange) {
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
pub(in crate::ui) struct GridTracker {
    pub(in crate::ui) states: Vec<GridState>,
}

impl GridTracker {
    pub(in crate::ui) fn get(&self, id: ElementId) -> Option<&GridState> {
        self.states.iter().find(|s| s.id == Some(id))
    }

    pub(in crate::ui) fn get_mut(&mut self, id: ElementId) -> &mut GridState {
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
    pub(in crate::ui) fn clear_events(&mut self) {
        for s in &mut self.states {
            s.events.clear();
        }
    }

    pub(in crate::ui) fn is_editing(&self, id: ElementId) -> bool {
        self.get(id).is_some_and(|s| s.edit.is_some())
    }

    pub(in crate::ui) fn reconcile(&mut self, nodes: &[Node]) {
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
    /// Drain typed proposals emitted by a [`DataGrid`] since the last drain.
    /// Each queued event is removed on drain so callers never process duplicates.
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

    pub(in crate::ui) fn grid_node(&self, id: ElementId) -> Option<(usize, &Node, &DataGridNode)> {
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

    pub(in crate::ui) fn is_editing_grid(&self) -> bool {
        self.focus
            .is_some_and(|id| id.role == Role::DataGrid && self.grids.is_editing(id))
    }

    pub(in crate::ui) fn grid_wheel(&mut self, x: i32, y: i32, dx: i32, dy: i32) -> bool {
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
            st.last_click = None;
            st.events.push(GridEvent::ScrollChanged {
                x: next.0,
                y: next.1,
            });
            self.invalidate();
        }
        true
    }

    pub(in crate::ui) fn grid_pointer_down(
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
                st.last_click = None;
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
                let st = self.grids.get_mut(id);
                st.last_click = None;
                if sortable {
                    st.events.push(GridEvent::SortRequested {
                        col,
                        direction: next_dir,
                    });
                    self.invalidate();
                }
                true
            }
            GridHit::Cell(coord) => {
                let (nsx, nsy) = grid.reveal_scroll(&g, coord);
                let now = std::time::Instant::now();
                let already_editing = self.grids.is_editing(id);
                let is_double_click = !extend && !already_editing && {
                    let prev = self.grids.get(id).and_then(|s| s.last_click);
                    prev.is_some_and(|(t, c)| {
                        c == coord
                            && now.saturating_duration_since(t)
                                <= std::time::Duration::from_millis(400)
                    })
                };
                // Cancel any active edit on another cell before moving focus.
                self.grid_cancel_edit_if_other(id, Some(coord));
                let st = self.grids.get_mut(id);
                st.drag = GridDrag::Selecting;
                if extend {
                    st.last_click = None;
                    st.extend_to(coord);
                } else {
                    st.last_click = if is_double_click || already_editing {
                        None
                    } else {
                        Some((now, coord))
                    };
                    st.set_single(coord);
                }
                st.emit_selection();
                if (nsx, nsy) != (st.scroll_x, st.scroll_y) {
                    st.scroll_x = nsx;
                    st.scroll_y = nsy;
                    st.events.push(GridEvent::ScrollChanged { x: nsx, y: nsy });
                }
                if is_double_click {
                    let _ = self.grid_start_edit(id);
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
                    st.last_click = None;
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
                    st.last_click = None;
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
            GridHit::CornerHeader | GridHit::None => {
                self.grids.get_mut(id).last_click = None;
                true
            }
        }
    }

    pub(in crate::ui) fn grid_pointer_move(
        &mut self,
        id: ElementId,
        x: i32,
        y: i32,
        dragging: bool,
    ) {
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

    pub(in crate::ui) fn grid_pointer_up(&mut self, id: ElementId) {
        if let Some(st) = self.grids.states.iter_mut().find(|s| s.id == Some(id)) {
            st.drag = GridDrag::None;
        }
    }

    pub(in crate::ui) fn grid_start_edit(&mut self, id: ElementId) -> bool {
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

    pub(in crate::ui) fn grid_commit_edit(&mut self, id: ElementId) -> bool {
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

    pub(in crate::ui) fn grid_cancel_edit(&mut self, id: ElementId) -> bool {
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

    pub(in crate::ui) fn grid_text(&mut self, id: ElementId, text: &str) -> bool {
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

    pub(in crate::ui) fn grid_key(&mut self, id: ElementId, key: Key, shift: bool) -> bool {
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

    pub(in crate::ui) fn grid_move_to(
        &mut self,
        id: ElementId,
        next: CellCoord,
        extend: bool,
    ) -> bool {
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

    pub(in crate::ui) fn grid_select_range(&mut self, id: ElementId, range: CellRange) -> bool {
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
    pub(in crate::ui) fn grid_copy_selection(&self, id: ElementId) -> (String, bool) {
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

    pub(in crate::ui) fn grid_semantic(&self, node: &Node, grid: &DataGridNode) -> GridSemantic {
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
    pub(in crate::ui) fn grid_key_state(
        &mut self,
        id: ElementId,
        key: Key,
        state: KeyState,
    ) -> bool {
        if !matches!(state, KeyState::Down | KeyState::Repeat) {
            return false;
        }
        self.grid_key(id, key, false)
    }
}
