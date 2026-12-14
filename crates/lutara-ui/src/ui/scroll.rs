//! Fixed-extent viewports, collection keyboard navigation and the split handle.
use super::{
    Column, ElementId, Key, Role, Row, Ui,
    components::Appearance,
    layout::{GroupNode, Layout},
};
use crate::core::RectExt;
use crate::{Rect, ScrollbarStyle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollState {
    pub offset: i32,
    pub extent: i32,
    pub viewport: i32,
    /// Total logical item count for fixed-extent List/Table collections.
    pub count: Option<usize>,
    /// First mounted logical row index.
    pub first: usize,
    /// Number of currently mounted rows (distinct from total logical `count`).
    pub mounted: usize,
    /// Logical column count for a Table (0 for non-table scrollables).
    pub columns: usize,
    /// Fixed logical row height for fixed-extent List/Table collections.
    pub row_height: Option<u16>,
}

impl ScrollState {
    pub(super) fn max(self) -> i32 {
        (self.extent - self.viewport).max(0)
    }

    /// Smallest committed scroll offset that reveals logical `row` inside this viewport.
    pub fn reveal_offset(self, row: usize) -> i32 {
        self.reveal_in_band(row, 0, self.viewport)
    }

    pub(super) fn reveal_in_band(self, row: usize, vis_top: i32, vis_bottom: i32) -> i32 {
        let Some(rh) = self.row_height else {
            return self.offset;
        };
        let row_h = i32::from(rh.max(1));
        let top = (row as i64 * i64::from(row_h)).min(i64::from(self.extent)) as i32;
        let bottom = top.saturating_add(row_h);
        let vis_h = vis_bottom.saturating_sub(vis_top).max(0);
        let next = if top < self.offset.saturating_add(vis_top) || row_h >= vis_h {
            top.saturating_sub(vis_top)
        } else if bottom > self.offset.saturating_add(vis_bottom) {
            bottom.saturating_sub(vis_bottom)
        } else {
            self.offset
        };
        next.clamp(0, self.max())
    }

    pub(super) fn thumb_styled(self, b: Rect, style: ScrollbarStyle) -> Rect {
        let min_h = i32::from(style.min_thumb.unwrap_or(14));
        let w = i32::from(style.width.unwrap_or(6));
        let h = ((i64::from(self.viewport).pow(2) / i64::from(self.extent.max(1))) as i32)
            .clamp(min_h.min(self.viewport), self.viewport);
        let y =
            i64::from(self.offset) * i64::from(self.viewport - h) / i64::from(self.max().max(1));
        let right_inset = (12 - w).max(0) / 2 + w;
        Rect::new(
            b.right().saturating_sub(right_inset),
            b.top().saturating_add(y as i32),
            w,
            h,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectionStep {
    Previous,
    Next,
    PageUp,
    PageDown,
    First,
    Last,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Proposed off-screen or boundary-reveal navigation for a fixed-extent collection.
pub struct CollectionNavigation {
    pub owner: ElementId,
    pub step: CollectionStep,
    pub from_row: Option<usize>,
    pub target_row: usize,
    pub offset: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Logical row, column and header metadata for mounted collection semantics.
pub struct CollectionItem {
    pub row: usize,
    pub column: Option<usize>,
    pub header: Option<ElementId>,
}

pub struct ScrollArea {
    pub(super) scope: &'static str,
    pub(super) label: String,
    pub(super) state: ScrollState,
    pub(super) shift: i32,
    pub(super) role: Role,
    pub(super) content: Column,
    pub(super) header: Option<Row>,
    pub(super) disabled: bool,
    pub(super) scrollbar_style: ScrollbarStyle,
}

impl ScrollArea {
    /// Commit an offset in logical pixels. The application supplies the document extent.
    pub fn new(
        scope: &'static str,
        label: impl Into<String>,
        height: u16,
        extent: i32,
        offset: i32,
        content: Column,
    ) -> Self {
        assert!(height > 0 && extent >= 0);
        let mut state = ScrollState {
            offset,
            extent,
            viewport: i32::from(height),
            first: 0,
            count: None,
            mounted: 0,
            columns: 0,
            row_height: None,
        };
        state.offset = offset.clamp(0, state.max());
        Self {
            scope,
            label: label.into(),
            shift: state.offset,
            state,
            role: Role::ScrollArea,
            content,
            header: None,
            disabled: false,
            scrollbar_style: ScrollbarStyle::default(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Customize scrollbar track, thumb, width, radius, or visibility.
    pub fn scrollbar_style(mut self, style: ScrollbarStyle) -> Self {
        self.scrollbar_style = style;
        self
    }
}

/// Fixed-height list. The builder receives only rows intersecting this viewport.
pub struct List {
    area: ScrollArea,
    row_height: u16,
    selected: Option<Option<u64>>,
}

impl List {
    pub fn new(
        scope: &'static str,
        label: impl Into<String>,
        height: u16,
        rows: usize,
        row_height: u16,
        offset: i32,
    ) -> Self {
        assert!(row_height > 0);
        let extent = i32::try_from(rows)
            .ok()
            .and_then(|n| n.checked_mul(i32::from(row_height)))
            .expect("list exceeds logical coordinate range");
        let mut area = ScrollArea::new(
            scope,
            label,
            height,
            extent,
            offset,
            Column::nested(scope).spacing(0, 0),
        );
        area.role = Role::List;
        area.state.count = Some(rows);
        area.state.row_height = Some(row_height);
        area.state.first = (area.state.offset / i32::from(row_height)) as usize;
        area.shift = area.state.offset % i32::from(row_height);
        Self {
            area,
            row_height,
            selected: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.area.disabled = disabled;
        self
    }

    /// Customize scrollbar track, thumb, width, radius, or visibility.
    pub fn scrollbar_style(mut self, style: ScrollbarStyle) -> Self {
        self.area.scrollbar_style = style;
        self
    }

    /// Track the application-owned selected item key for semantics and Tab entry.
    pub fn selected(mut self, key: Option<u64>) -> Self {
        self.selected = Some(key);
        self
    }

    /// Attach a pinned column header row to a fixed-height table.
    pub fn header(mut self, mut row: Row) -> Self {
        row.mark_header();
        self.area.header = Some(row);
        self
    }

    fn visible(&self) -> std::ops::Range<usize> {
        let s = self.area.state;
        let end = ((i64::from(s.offset) + i64::from(s.viewport) + i64::from(self.row_height) - 1)
            / i64::from(self.row_height)) as usize;
        s.first..end.min(s.count.unwrap())
    }

    pub fn items(mut self, mut build: impl FnMut(usize) -> Column) -> ScrollArea {
        let range = self.visible();
        self.area.state.mounted = range.len();
        for i in range {
            let mut item = build(i).height(self.row_height);
            let selected = self
                .selected
                .map(|key| key.is_some() && key == item.item_key());
            item.mark_collection_row(i, Role::ListItem, selected);
            self.area.content = self.area.content.column(item);
        }
        self.area
    }

    /// Fixed-height table with shared column policies supplied by the row builder.
    pub fn table(mut self, mut build: impl FnMut(usize) -> Row) -> ScrollArea {
        self.area.role = Role::Table;
        let range = self.visible();
        self.area.state.mounted = range.len();
        for i in range {
            let mut row = build(i).height(self.row_height);
            let selected = self
                .selected
                .map(|key| key.is_some() && key == row.item_key());
            row.mark_collection_row(i, Role::Row, selected);
            self.area.content = self.area.content.row(row);
        }
        self.area
    }
}

pub struct SplitPane {
    pub(super) scope: &'static str,
    pub(super) left: Column,
    pub(super) right: Column,
    pub(super) position: u16,
    pub(super) min: u16,
    pub(super) height: u16,
}

impl SplitPane {
    /// Center divider occupies 12 logical pixels. Each side gets at least min where possible.
    pub fn new(
        scope: &'static str,
        height: u16,
        position: u16,
        min: u16,
        left: Column,
        right: Column,
    ) -> Self {
        Self {
            scope,
            left,
            right,
            height,
            position,
            min,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitState {
    pub position: i32,
    pub min: i32,
    pub max: i32,
    pub(super) height: u16,
}

#[derive(Default)]
pub(super) struct Resize {
    sample: i32,
    pub change: Option<(ElementId, i32)>,
    grab: i32,
    last: i32,
}

#[derive(Clone, Copy)]
pub(super) struct PendingReveal {
    pub owner: ElementId,
    pub scroll_owner: ElementId,
    pub old_offset: i32,
    pub expected_offset: i32,
    pub target_row: Option<usize>,
    pub target_key: Option<u64>,
    pub target_id: Option<ElementId>,
    pub forward: bool,
}

#[derive(Default)]
pub(super) struct CollectionTracker {
    pub navigation: Option<CollectionNavigation>,
    pub pending: Option<PendingReveal>,
}

#[derive(Clone, Copy)]
pub(super) struct CollectionOrigin {
    pub owner: ElementId,
    pub row: Option<usize>,
}

impl ElementId {
    pub(super) fn resizable(self) -> bool {
        matches!(
            self.role,
            Role::ScrollArea | Role::List | Role::Table | Role::Splitter
        )
    }

    pub(super) fn is_collection(self) -> bool {
        matches!(self.role, Role::List | Role::Table)
    }

    pub(super) fn is_collection_item(self) -> bool {
        matches!(self.role, Role::ListItem | Role::Row)
    }
}

pub(super) fn compatible(old: &Layout, new: &Layout, id: ElementId) -> bool {
    let geometry = |l: &Layout| {
        let n = l.nodes.iter().find(|n| n.leaf.id == id)?;
        match n.leaf.appearance {
            Appearance::Scroll(s, h, _) => Some((n.bounds, n.visible, s.viewport, s.extent, h)),
            Appearance::Split(s) => Some((
                l.groups[n.group].geometry.layout_bounds,
                l.groups[n.group].geometry.visible_bounds,
                s.min,
                s.max,
                0,
            )),
            _ => None,
        }
    };
    geometry(old) == geometry(new)
}

struct MountedRow {
    row: usize,
    id: ElementId,
    enabled: bool,
    bounds: Rect,
    visible: Option<Rect>,
    group: usize,
}

impl Ui {
    pub fn scroll_change(&self, id: ElementId) -> Option<i32> {
        self.resize
            .change
            .filter(|(i, _)| *i == id && id.role != Role::Splitter)
            .map(|(_, v)| v)
    }

    pub fn split_change(&self, id: ElementId) -> Option<u16> {
        self.resize
            .change
            .filter(|(i, _)| *i == id && id.role == Role::Splitter)
            .map(|(_, v)| v as u16)
    }

    /// Proposed collection keyboard navigation from the most recent dispatch.
    pub fn collection_navigation(&self, id: ElementId) -> Option<CollectionNavigation> {
        self.collection.navigation.filter(|nav| nav.owner == id)
    }

    /// Override the pending reveal target before rebuilding the view.
    /// Returns false if `owner` is not a live enabled fixed-extent collection or `row` is out of range.
    pub fn reveal_collection_row(
        &mut self,
        owner: ElementId,
        row: usize,
        key: Option<u64>,
    ) -> bool {
        let Some(node) = self
            .layout
            .nodes
            .iter()
            .find(|n| n.leaf.id == owner && owner.is_collection() && !n.leaf.disabled)
        else {
            return false;
        };
        let Appearance::Scroll(scroll, header_h, _) = node.leaf.appearance else {
            return false;
        };
        if !scroll.count.is_some_and(|c| row < c) {
            return false;
        }
        let vp_bounds = node
            .bounds
            .with_top(node.bounds.top().saturating_add(header_h));
        let (vis_top, vis_bottom) = node
            .visible
            .and_then(|v| v.intersect(vp_bounds))
            .filter(|v| v.bottom() > v.top())
            .map_or((0, scroll.viewport), |v| {
                (v.top() - vp_bounds.top(), v.bottom() - vp_bounds.top())
            });
        let expected = scroll.reveal_in_band(row, vis_top, vis_bottom);
        let forward = self.collection.pending.map_or(true, |p| p.forward);
        self.collection.pending = Some(PendingReveal {
            owner,
            scroll_owner: owner,
            old_offset: scroll.offset,
            expected_offset: expected,
            target_row: Some(row),
            target_key: key,
            target_id: None,
            forward,
        });
        true
    }

    /// Explicitly cancel any pending automatic focus reveal.
    pub fn cancel_collection_reveal(&mut self) {
        self.collection.pending = None;
    }

    pub(super) fn wheel(&mut self, x: i32, y: i32, delta: i32) -> Option<ElementId> {
        for n in self.layout.nodes.iter().rev() {
            if let Appearance::Scroll(s, _, _) = n.leaf.appearance
                && !n.leaf.disabled
                && n.visible.is_some_and(|b| b.contains(x, y))
            {
                let value = s.offset.saturating_add(delta).clamp(0, s.max());
                if value != s.offset {
                    self.resize.change = Some((n.leaf.id, value));
                    return Some(n.leaf.id);
                }
            }
        }
        None
    }

    pub(super) fn resize_key(&mut self, key: Key) -> Option<ElementId> {
        let id = self.focus?;
        let n = self.layout.nodes.iter().find(|n| n.leaf.id == id)?;
        if n.leaf.disabled {
            return None;
        }
        let (old, min, max, step, page) = match n.leaf.appearance {
            Appearance::Scroll(s, _, _) => (s.offset, 0, s.max(), 24, s.viewport),
            Appearance::Split(s) => (s.position, s.min, s.max, 8, 48),
            _ => return None,
        };
        let value = match key {
            Key::Home => min,
            Key::End => max,
            Key::ArrowUp | Key::ArrowLeft => old.saturating_sub(step),
            Key::ArrowDown | Key::ArrowRight => old.saturating_add(step),
            Key::PageDown => old.saturating_add(page),
            Key::PageUp => old.saturating_sub(page),
            _ => return None,
        }
        .clamp(min, max);
        self.resize.change = (value != old).then_some((id, value));
        self.resize.change.map(|_| id)
    }

    pub(super) fn resize_pointer(&mut self, x: i32, y: i32, down: bool) -> Option<ElementId> {
        let id = self.pointer?;
        let n = self.layout.nodes.iter().find(|n| n.leaf.id == id)?;
        if n.leaf.disabled {
            return None;
        }
        let sample = if id.role == Role::Splitter { x } else { y };
        if !down && self.resize.sample == sample {
            return None;
        }
        self.resize.sample = sample;
        let (old, value) = match n.leaf.appearance {
            Appearance::Scroll(s, header_h, sb_style) => {
                let vp = n.bounds.with_top(n.bounds.top().saturating_add(header_h));
                let thumb = s.thumb_styled(vp, sb_style);
                let h = thumb.bottom().saturating_sub(thumb.top());
                let travel = s.viewport - h;
                if travel == 0 {
                    return None;
                }
                if down {
                    self.resize.grab = if (thumb.top()..thumb.bottom()).contains(&y) {
                        y - thumb.top()
                    } else {
                        h / 2
                    };
                    self.resize.last = s.offset;
                    if (thumb.top()..thumb.bottom()).contains(&y) {
                        return None;
                    }
                }
                let pixel = y
                    .saturating_sub(vp.top())
                    .saturating_sub(self.resize.grab)
                    .clamp(0, travel);
                (
                    s.offset,
                    ((i64::from(pixel) * i64::from(s.max()) + i64::from(travel / 2))
                        / i64::from(travel)) as i32,
                )
            }
            Appearance::Split(s) => {
                if down {
                    self.resize.grab = x - s.position;
                    self.resize.last = s.position;
                    return None;
                }
                (
                    s.position,
                    x.saturating_sub(self.resize.grab).clamp(s.min, s.max),
                )
            }
            _ => return None,
        };
        let last = std::mem::replace(&mut self.resize.last, value);
        self.resize.change = (old != value && last != value).then_some((id, value));
        self.resize.change.map(|_| id)
    }

    fn collection_of(layout: &Layout, id: ElementId) -> Option<(usize, usize, Option<usize>)> {
        let node_idx = layout.nodes.iter().position(|n| n.leaf.id == id)?;
        let node = &layout.nodes[node_idx];
        if id.is_collection() {
            return Some((node.group, node_idx, None));
        }
        let mut row_group = None;
        let mut cursor = Some(node.group);
        while let Some(g_idx) = cursor {
            let g = &layout.groups[g_idx];
            if row_group.is_none() && g.collection_row.is_some() {
                row_group = Some(g_idx);
            }
            if let Some(owner_idx) = g.owner
                && layout.nodes[owner_idx].leaf.id.is_collection()
            {
                return Some((g_idx, owner_idx, row_group));
            }
            cursor = g.parent;
        }
        None
    }

    fn mounted_rows(layout: &Layout, collection_group: usize) -> Vec<MountedRow> {
        let mut rows = Vec::new();
        for (g_idx, g) in layout.groups.iter().enumerate() {
            let Some(row) = g.collection_row else {
                continue;
            };
            if Self::owning_collection_group(layout, g) != Some(collection_group) {
                continue;
            }
            let Some(owner_idx) = g.owner else {
                continue;
            };
            let node = &layout.nodes[owner_idx];
            rows.push(MountedRow {
                row,
                id: node.leaf.id,
                enabled: !node.leaf.disabled,
                bounds: node.bounds,
                visible: node.visible,
                group: g_idx,
            });
        }
        rows
    }

    pub(super) fn owning_collection_group(layout: &Layout, group: &GroupNode) -> Option<usize> {
        let mut cursor = group.parent;
        while let Some(idx) = cursor {
            let g = &layout.groups[idx];
            if let Some(owner_idx) = g.owner
                && layout.nodes[owner_idx].leaf.id.is_collection()
            {
                return Some(idx);
            }
            cursor = g.parent;
        }
        None
    }

    pub(super) fn collection_entry_row(&self, collection_group: usize) -> Option<usize> {
        let rows = Self::mounted_rows(&self.layout, collection_group);
        if let Some(focus) = self.focus
            && let Some((col_g, _, Some(row_g))) = Self::collection_of(&self.layout, focus)
            && col_g == collection_group
            && rows
                .iter()
                .any(|r| r.group == row_g && r.enabled && r.visible.is_some())
        {
            return Some(row_g);
        }
        if let Some(selected) = rows.iter().find(|r| {
            r.enabled
                && r.visible.is_some()
                && matches!(
                    self.layout.nodes[self.layout.groups[r.group].owner.unwrap()]
                        .leaf
                        .appearance,
                    Appearance::Item {
                        selected: Some(true)
                    }
                )
        }) {
            return Some(selected.group);
        }
        rows.iter()
            .find(|r| r.enabled && r.visible.is_some())
            .map(|r| r.group)
    }

    pub(super) fn collection_origin(
        &self,
        layout: &Layout,
        id: ElementId,
    ) -> Option<CollectionOrigin> {
        let (_, owner_idx, row_group) = Self::collection_of(layout, id)?;
        Some(CollectionOrigin {
            owner: layout.nodes[owner_idx].leaf.id,
            row: row_group.and_then(|rg| layout.groups[rg].collection_row),
        })
    }

    pub(super) fn resolve_pending_reveal(&mut self) -> Option<ElementId> {
        let pending = self.collection.pending.take()?;
        let scroll_node = self.layout.nodes.iter().find(|n| {
            n.leaf.id == pending.scroll_owner && !n.leaf.disabled && n.visible.is_some()
        })?;
        let Appearance::Scroll(scroll_state, _, _) = scroll_node.leaf.appearance else {
            return None;
        };
        if pending.expected_offset != pending.old_offset
            && scroll_state.offset == pending.old_offset
        {
            // Application declined the scroll proposal; cancel reveal cleanly.
            return None;
        }
        let (col_group, owner_idx) = self
            .layout
            .nodes
            .iter()
            .enumerate()
            .find(|(_, n)| {
                n.leaf.id == pending.owner
                    && pending.owner.is_collection()
                    && !n.leaf.disabled
                    && n.visible.is_some()
            })
            .map(|(i, n)| (n.group, i))?;
        let Appearance::Scroll(col_scroll, _, _) = self.layout.nodes[owner_idx].leaf.appearance
        else {
            return None;
        };
        if col_scroll.count == Some(0) {
            return None;
        }
        let rows = Self::mounted_rows(&self.layout, col_group);
        if let Some(id) = pending.target_id
            && let Some(r) = rows
                .iter()
                .find(|r| r.id == id && r.enabled && r.visible.is_some())
        {
            return Some(r.id);
        }
        if let Some(key) = pending.target_key
            && let Some(r) = rows
                .iter()
                .find(|r| r.id.item() == Some(key) && r.enabled && r.visible.is_some())
        {
            return Some(r.id);
        }
        let target = pending.target_row?;
        if let Some(r) = rows.iter().find(|r| r.row == target) {
            if r.enabled && r.visible.is_some() {
                return Some(r.id);
            }
            // Target row mounted as disabled: step deterministically across mounted rows only.
            let candidate = if pending.forward {
                rows.iter()
                    .find(|r| r.row > target && r.enabled && r.visible.is_some())
            } else {
                rows.iter()
                    .rev()
                    .find(|r| r.row < target && r.enabled && r.visible.is_some())
            };
            return candidate.map(|r| r.id);
        }
        None
    }

    pub(super) fn collection_fallback(&self, origin: CollectionOrigin) -> Option<ElementId> {
        let (col_group, owner_idx) = self
            .layout
            .nodes
            .iter()
            .enumerate()
            .find(|(_, n)| {
                n.leaf.id == origin.owner
                    && origin.owner.is_collection()
                    && !n.leaf.disabled
                    && n.visible.is_some()
            })
            .map(|(i, n)| (n.group, i))?;
        let rows = Self::mounted_rows(&self.layout, col_group);
        if let Some(old_row) = origin.row {
            if let Some(next) = rows
                .iter()
                .find(|r| r.row >= old_row && r.enabled && r.visible.is_some())
            {
                return Some(next.id);
            }
            if let Some(prev) = rows
                .iter()
                .rev()
                .find(|r| r.row < old_row && r.enabled && r.visible.is_some())
            {
                return Some(prev.id);
            }
        }
        let owner_node = &self.layout.nodes[owner_idx];
        owner_node.available().then_some(owner_node.leaf.id)
    }

    fn ancestor_reveal(
        &self,
        collection_group: usize,
        target_bounds: Rect,
    ) -> Option<(ElementId, i32, i32)> {
        let mut cursor = self.layout.groups[collection_group].parent;
        while let Some(g_idx) = cursor {
            let g = &self.layout.groups[g_idx];
            if let Some(owner_idx) = g.owner {
                let node = &self.layout.nodes[owner_idx];
                if let Appearance::Scroll(s, header_h, _) = node.leaf.appearance
                    && !node.leaf.disabled
                    && s.max() > 0
                {
                    let vp = node
                        .bounds
                        .with_top(node.bounds.top().saturating_add(header_h));
                    let vis = node.visible.and_then(|v| v.intersect(vp)).unwrap_or(vp);
                    let delta = if target_bounds.top() < vis.top() {
                        target_bounds.top() - vis.top()
                    } else if target_bounds.bottom() > vis.bottom() {
                        target_bounds.bottom() - vis.bottom()
                    } else {
                        0
                    };
                    let next = s.offset.saturating_add(delta).clamp(0, s.max());
                    if next != s.offset {
                        return Some((node.leaf.id, s.offset, next));
                    }
                }
            }
            cursor = g.parent;
        }
        None
    }

    pub(super) fn collection_key(&mut self, key: Key) -> Option<ElementId> {
        let step = match key {
            Key::ArrowUp => CollectionStep::Previous,
            Key::ArrowDown => CollectionStep::Next,
            Key::PageUp => CollectionStep::PageUp,
            Key::PageDown => CollectionStep::PageDown,
            Key::Home => CollectionStep::First,
            Key::End => CollectionStep::Last,
            _ => return None,
        };
        let focus = self.focus?;
        let (col_group, owner_idx, focused_row_group) = Self::collection_of(&self.layout, focus)?;
        let owner_node = &self.layout.nodes[owner_idx];
        if owner_node.leaf.disabled || owner_node.visible.is_none() {
            return None;
        }
        let owner_id = owner_node.leaf.id;
        let Appearance::Scroll(scroll, header_h, _) = owner_node.leaf.appearance else {
            return None;
        };
        let total = scroll.count?;
        if total == 0 {
            return None;
        }
        let row_h = i32::from(scroll.row_height?.max(1));
        let vp_bounds = owner_node
            .bounds
            .with_top(owner_node.bounds.top().saturating_add(header_h));
        let (vis_top, vis_bottom) = owner_node
            .visible
            .and_then(|v| v.intersect(vp_bounds))
            .filter(|v| v.bottom() > v.top())
            .map_or((0, scroll.viewport), |v| {
                (v.top() - vp_bounds.top(), v.bottom() - vp_bounds.top())
            });
        let page_rows = ((vis_bottom - vis_top).max(1) / row_h).max(1) as usize;
        let rows = Self::mounted_rows(&self.layout, col_group);
        let from_row = focused_row_group.and_then(|rg| self.layout.groups[rg].collection_row);

        let (mut target, forward, fallback_bound) = match step {
            CollectionStep::First => (0, true, None),
            CollectionStep::Last => (total - 1, false, None),
            CollectionStep::Next => match from_row {
                Some(r) if r + 1 < total => (r + 1, true, None),
                Some(_) => return None,
                None => (
                    rows.iter()
                        .find(|r| r.enabled)
                        .map_or(scroll.first.min(total - 1), |r| r.row),
                    true,
                    None,
                ),
            },
            CollectionStep::Previous => match from_row {
                Some(r) if r > 0 => (r - 1, false, None),
                Some(_) => return None,
                None => (
                    rows.iter().rev().find(|r| r.enabled).map_or(
                        (scroll.first + scroll.mounted.saturating_sub(1)).min(total - 1),
                        |r| r.row,
                    ),
                    false,
                    None,
                ),
            },
            CollectionStep::PageDown => match from_row {
                Some(r) if r + 1 < total => (
                    r.saturating_add(page_rows).min(total - 1),
                    true,
                    Some(r + 1),
                ),
                Some(_) => return None,
                None => (
                    scroll.first.saturating_add(page_rows).min(total - 1),
                    true,
                    Some(scroll.first),
                ),
            },
            CollectionStep::PageUp => match from_row {
                Some(r) if r > 0 => (r.saturating_sub(page_rows), false, Some(r - 1)),
                Some(_) => return None,
                None => (
                    scroll.first.saturating_sub(page_rows),
                    false,
                    Some(scroll.first),
                ),
            },
        };

        // Skip disabled rows ONLY within the mounted viewport window (O(mounted)).
        loop {
            let Some(m) = rows.iter().find(|r| r.row == target) else {
                break;
            };
            if m.enabled {
                break;
            }
            if forward {
                if target + 1 < total {
                    target += 1;
                } else if let Some(min_row) = fallback_bound {
                    if let Some(r) = rows
                        .iter()
                        .rev()
                        .find(|r| r.row >= min_row && r.row < target && r.enabled)
                    {
                        target = r.row;
                        break;
                    }
                    return None;
                } else {
                    return None;
                }
            } else if target > 0 {
                target -= 1;
            } else if let Some(max_row) = fallback_bound {
                if let Some(r) = rows
                    .iter()
                    .find(|r| r.row <= max_row && r.row > target && r.enabled)
                {
                    target = r.row;
                    break;
                }
                return None;
            } else {
                return None;
            }
        }

        let desired = scroll.reveal_in_band(target, vis_top, vis_bottom);
        if let Some(m) = rows.iter().find(|r| r.row == target) {
            if !m.enabled {
                return None;
            }
            if Some(target) == from_row && desired == scroll.offset && m.visible == Some(m.bounds) {
                return None;
            }
            if desired == scroll.offset {
                if m.visible != Some(m.bounds)
                    && let Some((anc_id, anc_old, anc_next)) =
                        self.ancestor_reveal(col_group, m.bounds)
                {
                    self.resize.change = Some((anc_id, anc_next));
                    self.collection.navigation = Some(CollectionNavigation {
                        owner: owner_id,
                        step,
                        from_row,
                        target_row: target,
                        offset: desired,
                    });
                    self.collection.pending = Some(PendingReveal {
                        owner: owner_id,
                        scroll_owner: anc_id,
                        old_offset: anc_old,
                        expected_offset: anc_next,
                        target_row: Some(target),
                        target_key: m.id.item(),
                        target_id: Some(m.id),
                        forward,
                    });
                    return Some(anc_id);
                }
                if m.visible.is_some() {
                    self.set_focus(Some(m.id));
                }
                return None;
            }
            // Partially clipped mounted row: propose minimal scroll reveal before moving focus.
            self.resize.change = Some((owner_id, desired));
            self.collection.navigation = Some(CollectionNavigation {
                owner: owner_id,
                step,
                from_row,
                target_row: target,
                offset: desired,
            });
            self.collection.pending = Some(PendingReveal {
                owner: owner_id,
                scroll_owner: owner_id,
                old_offset: scroll.offset,
                expected_offset: desired,
                target_row: Some(target),
                target_key: m.id.item(),
                target_id: None,
                forward,
            });
            return Some(owner_id);
        }

        // Unmounted row: compute O(1) reveal offset without scanning dataset.
        if desired == scroll.offset {
            return None;
        }
        self.resize.change = Some((owner_id, desired));
        self.collection.navigation = Some(CollectionNavigation {
            owner: owner_id,
            step,
            from_row,
            target_row: target,
            offset: desired,
        });
        self.collection.pending = Some(PendingReveal {
            owner: owner_id,
            scroll_owner: owner_id,
            old_offset: scroll.offset,
            expected_offset: desired,
            target_row: Some(target),
            target_key: None,
            target_id: None,
            forward,
        });
        Some(owner_id)
    }
}

impl SplitState {
    pub(super) fn constrained(width: i32, position: u16, min: u16, height: u16) -> Self {
        let space = width.saturating_sub(12).max(0);
        let min = i32::from(min).min(space / 2);
        let max = (space - min).min(i32::from(u16::MAX));
        Self {
            position: i32::from(position).clamp(min, max),
            min,
            max,
            height,
        }
    }
}
