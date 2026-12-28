use super::*;

/// Geometry and ancestry for one group. A leaf belongs to the group with its
/// element ID's scope. Bounds use logical pixels and exclusive right/bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutGroup {
    pub item: Option<u64>,
    pub parent_item: Option<u64>,
    pub scope: &'static str,
    pub parent_scope: Option<&'static str>,
    pub layout_bounds: Rect,
    /// None if fully clipped or empty.
    pub visible_bounds: Option<Rect>,
}

impl GroupNode {
    pub(in crate::ui) fn matches(&self, id: ElementId) -> bool {
        self.geometry.scope == id.scope
            && self.geometry.item == id.item
            && self.lineage == id.lineage
    }
    pub(in crate::ui) fn key(&self) -> (&'static str, Option<u64>, u64) {
        (self.geometry.scope, self.geometry.item, self.lineage)
    }
}
pub(in crate::ui) struct Node {
    pub(in crate::ui) leaf: LeafNode,
    pub(in crate::ui) group: usize,
    pub(in crate::ui) column: Option<u16>,
    pub(in crate::ui) bounds: Rect,
    pub(in crate::ui) visible: Option<Rect>,
}

impl Node {
    pub(in crate::ui) fn hit_area(&self) -> Option<Rect> {
        let mut area = self.visible?;
        if let Appearance::Scroll(_, header_h, _) = self.leaf.appearance {
            area.set_left(area.left().max(self.bounds.right().saturating_sub(12)));
            area.set_top(area.top().max(self.bounds.top().saturating_add(header_h)));
            if area.left() >= area.right() || area.top() >= area.bottom() {
                return None;
            }
        }
        if let Some(state) = self.leaf.slider() {
            let visual = self.leaf.slider_visual();
            if let Some(r) = self.leaf.slider_range() {
                let thumb_x = state.thumb_with(self.bounds, Some(r), visual);
                let peer_x = crate::ui::SliderState::peer_thumb(self.bounds, r, visual);
                let mid = (i64::from(thumb_x) + i64::from(peer_x)) / 2;
                let mid = mid as i32;
                if r.upper {
                    area.set_left(area.left().max(mid));
                } else {
                    area.set_right(
                        area.right()
                            .min(mid.max(self.bounds.left().saturating_add(1))),
                    );
                }
                if area.left() >= area.right() {
                    return None;
                }
            } else if crate::ui::slider::SliderVisual::is_circular(visual) {
                let v = visual.unwrap();
                let dial_box = crate::ui::slider::CircularGeom::dial_box_for(
                    v.circular.as_ref().unwrap(),
                    v.thumb_fx,
                );
                area.set_bottom(
                    area.bottom()
                        .min(self.bounds.top().saturating_add(dial_box)),
                );
                if area.top() >= area.bottom() {
                    return None;
                }
            } else {
                area.set_top(
                    area.top().max(
                        self.bounds
                            .top()
                            .saturating_add(self.leaf.text_style.line_height()),
                    ),
                );
                let row_h = crate::ui::slider::SliderVisual::row_height(visual);
                if area.bottom() <= self.bounds.bottom().saturating_sub(row_h / 2) {
                    return None;
                }
            }
        }
        Some(area)
    }

    pub(in crate::ui) fn available(&self) -> bool {
        self.hit_area().is_some() && self.leaf.actionable()
    }
}

pub(in crate::ui) struct RadioLayout {
    pub(in crate::ui) caption: usize,
    pub(in crate::ui) options: Range<usize>,
    pub(in crate::ui) entry: Option<ElementId>,
}

pub(in crate::ui) struct GroupNode {
    pub(in crate::ui) lineage: u64,
    pub parent: Option<usize>,
    pub owner: Option<usize>,
    pub(in crate::ui) internal: bool,
    pub(in crate::ui) vertical_axis: bool,
    pub(in crate::ui) collection_row: Option<usize>,
    pub(in crate::ui) is_header: bool,
    pub(in crate::ui) headers: Vec<ElementId>,
    pub(in crate::ui) geometry: LayoutGroup,
    pub(in crate::ui) radio: Option<RadioLayout>,
}

#[derive(Default)]
pub(in crate::ui) struct Layout {
    // Only the inputs to a flat, stretched column. Geometry stays in committed nodes.
    pub(in crate::ui) flat_column: Option<(Rect, i32, i32)>,
    #[cfg(test)]
    pub(in crate::ui) solve_counts: crate::ui::flow::Counts,
    pub(in crate::ui) nodes: Vec<Node>,
    pub(in crate::ui) groups: Vec<GroupNode>,
}

impl Layout {
    #[cfg(feature = "text")]
    pub(in crate::ui) fn previous_node(
        &mut self,
        index: usize,
        id: ElementId,
    ) -> Option<&mut Node> {
        if self.nodes.get(index).is_some_and(|n| n.leaf.id == id) {
            return self.nodes.get_mut(index);
        }
        self.nodes.iter_mut().find(|n| n.leaf.id == id)
    }

    /// Nearest enclosing scroll-viewport or root visible clip for floating lenses
    /// that intentionally swell slightly past their immediate compact track padding.
    #[cfg(feature = "text")]
    pub(in crate::ui) fn floating_clip(&self, mut group: usize) -> Option<Rect> {
        loop {
            let g = &self.groups[group];
            if g.internal {
                return g.geometry.visible_bounds;
            }
            match g.parent {
                Some(parent) => group = parent,
                None => return g.geometry.visible_bounds,
            }
        }
    }

    pub(in crate::ui) fn radio_selected(&self, group: usize) -> Option<&'static str> {
        let radio = self.groups[group].radio.as_ref()?;
        let Appearance::RadioCaption { selected } = self.nodes[radio.caption].leaf.appearance
        else {
            return None;
        };
        selected
    }

    pub(in crate::ui) fn resolve(view: Column, measure: &mut Measure<'_>) -> Self {
        Self::resolve_again(view, measure, None)
    }

    pub(in crate::ui) fn resolve_again(
        view: Column,
        measure: &mut Measure<'_>,
        previous: Option<&Self>,
    ) -> Self {
        let mut bounds = view
            .bounds
            .expect("root column requires explicit bounds")
            .inset(view.group.flow.margin.into());
        if let Some(h) = view.group.flow.height {
            bounds.set_bottom(bounds.top().saturating_add(h.into()));
        }
        let mut layout = Self::default();
        let mut plan = Plan::default();
        plan.slots.reserve_exact(view.group.slots());
        plan.reserve(1);
        Mount {
            layout: &mut layout,
            plan: &mut plan,
            scopes: ScopeSet::new(),
            viewport: bounds,
        }
        .group(view.group, Axis::Vertical, 0, Parent::default());
        // Mount first, so key validation, content and semantic state are always fresh.
        // Fixed-height, full-width leaves depend only on position in the column.
        if let Some(old) = previous
            && layout.flat_column.is_some()
            && old.flat_column == layout.flat_column
            && old.groups.len() == 1
            && old.nodes.len() == layout.nodes.len()
            && layout
                .nodes
                .iter()
                .zip(&old.nodes)
                .all(|(a, b)| a.leaf.size(0).1 == b.leaf.size(0).1)
        {
            layout.groups[0].geometry.layout_bounds = old.groups[0].geometry.layout_bounds;
            layout.groups[0].geometry.visible_bounds = old.groups[0].geometry.visible_bounds;
            for (node, prior) in layout.nodes.iter_mut().zip(&old.nodes) {
                node.bounds = prior.bounds;
                node.visible = prior.visible;
            }
            return layout;
        }
        plan.solve(&mut layout, bounds, measure);
        let root_clip = bounds.intersect(bounds);
        layout.place(
            &plan,
            0,
            (bounds.left().into(), bounds.top().into()),
            root_clip,
            root_clip,
        );
        layout
    }

    // Accumulate fractions before rounding shared edges. Float-to-int casts saturate.
    fn place(
        &mut self,
        plan: &Plan,
        i: usize,
        origin: (f64, f64),
        clip: Option<Rect>,
        outer_clip: Option<Rect>,
    ) {
        let slot = &plan.slots[i];
        let b = &slot.rect;
        let x = origin.0 + f64::from(b.location.x);
        let y = origin.1 + f64::from(b.location.y);
        let bounds = crate::core::rect_from_edges(
            x.round() as i32,
            y.round() as i32,
            (x + f64::from(b.size.width)).round() as i32,
            (y + f64::from(b.size.height)).round() as i32,
        );
        let visible = clip.and_then(|c| c.intersect(bounds));
        match slot.target {
            Target::Leaf(index) => {
                let node = &mut self.nodes[index];
                let (width, _) = node.leaf.size(bounds.right().saturating_sub(bounds.left()));
                node.bounds = bounds.with_right(bounds.left().saturating_add(width));
                node.visible = visible.and_then(|v| v.intersect(node.bounds));
            }
            Target::Group {
                index,
                padding,
                gutter,
                shift,
                split,
                ..
            } => {
                let group = &mut self.groups[index];
                group.geometry.layout_bounds = bounds;
                group.geometry.visible_bounds = visible;
                let has_owner = group.owner.is_some();
                let is_scroll = group.internal || gutter > 0 || shift != 0;
                if let Some(owner) = group.owner
                    && group.radio.is_none()
                    && self.nodes[owner].group == index
                {
                    self.nodes[owner].bounds = bounds;
                    self.nodes[owner].visible = visible;
                    if let Appearance::Visual(Visual::Card { ancestor, .. }) =
                        &mut self.nodes[owner].leaf.appearance
                    {
                        *ancestor = outer_clip;
                    }
                }
                let mut content = bounds.inset(padding);
                content.set_right(content.right().saturating_sub(gutter));
                let clip = visible.and_then(|c| c.intersect(content));
                let child_outer = if is_scroll {
                    let mut vp = bounds;
                    vp.set_right(vp.right().saturating_sub(gutter));
                    outer_clip.and_then(|c| c.intersect(vp))
                } else if index == 0 || has_owner || split.is_some() {
                    outer_clip.and_then(|c| c.intersect(bounds))
                } else {
                    outer_clip
                };
                if let Some((position, min)) = split {
                    let Target::Leaf(divider) = plan.slots[slot.children.start + 1].target else {
                        unreachable!()
                    };
                    let width = content.right().saturating_sub(content.left());
                    let state = crate::ui::SplitState::constrained(
                        width,
                        position,
                        min,
                        b.size.height as u16,
                    );
                    self.nodes[divider].leaf.disabled = state.min == state.max;
                    self.nodes[divider].leaf.appearance = Appearance::Split(state);
                }
                for child in slot.children.clone() {
                    self.place(plan, child, (x, y - f64::from(shift)), clip, child_outer);
                }
                if let Some(owner) = self.groups[index].owner
                    && slot.children.len() == 2
                    && let Target::Group { index: vp_idx, .. } =
                        plan.slots[slot.children.start + 1].target
                    && self.groups[vp_idx].internal
                    && let Appearance::Scroll(_, header_h, _) =
                        &mut self.nodes[owner].leaf.appearance
                {
                    let vp_top = self.groups[vp_idx].geometry.layout_bounds.top();
                    *header_h = vp_top.saturating_sub(bounds.top()).max(0);
                }
                if let Some(radio) = &mut self.groups[index].radio {
                    let Appearance::RadioCaption { selected } =
                        self.nodes[radio.caption].leaf.appearance
                    else {
                        unreachable!()
                    };
                    let mut available = self.nodes[radio.options.clone()]
                        .iter()
                        .filter(|node| node.available());
                    radio.entry = available
                        .clone()
                        .find(|n| Some(n.leaf.id.key()) == selected)
                        .or_else(|| available.next())
                        .map(|n| n.leaf.id);
                }
            }
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Parent {
    group: Option<usize>,
    theme: Theme,
    row: bool,
    intrinsic: bool,
    disabled: bool,
    table_group: Option<usize>,
    table_gutter: i32,
    cell_column: Option<u16>,
}

fn is_decorative_leaf(leaf: &Leaf) -> bool {
    match leaf {
        Leaf::Visual(label, visual) => {
            matches!(
                visual,
                Visual::Separator | Visual::Icon(_) | Visual::Image(_) | Visual::Skeleton { .. }
            ) && label.is_empty()
        }
        _ => false,
    }
}

type ScopeKey = (&'static str, Option<u64>, u64);

#[allow(clippy::large_enum_variant)]
enum ScopeSet {
    // Stack-only local inside Mount; inline array avoids a HashSet allocation for <= 16 groups.
    Small { items: [ScopeKey; 16], len: usize },
    Large(HashSet<ScopeKey>),
}

impl ScopeSet {
    fn new() -> Self {
        Self::Small {
            items: [("", None, 0); 16],
            len: 0,
        }
    }

    fn insert(&mut self, key: ScopeKey) -> bool {
        match self {
            Self::Small { items, len } => {
                if items[..*len].contains(&key) {
                    return false;
                }
                if *len < items.len() {
                    items[*len] = key;
                    *len += 1;
                    return true;
                }
                let mut set = HashSet::with_capacity(32);
                for &existing in &items[..*len] {
                    set.insert(existing);
                }
                let inserted = set.insert(key);
                *self = Self::Large(set);
                inserted
            }
            Self::Large(set) => set.insert(key),
        }
    }
}

// Declarations are consumed once, in source order. The solver borrows the resolved
// leaves by index, including their text, until final geometry has been installed.
struct Mount<'a> {
    layout: &'a mut Layout,
    plan: &'a mut Plan,
    scopes: ScopeSet,
    viewport: Rect,
}
impl Mount<'_> {
    fn group(&mut self, mut group: Group, axis: Axis, slot: usize, parent: Parent) {
        let scope = group.scope;
        let ancestor = parent.group.map(|i| &self.layout.groups[i]);
        let parent_item = ancestor.and_then(|g| g.geometry.item);
        let parent_scope = ancestor.map(|g| g.geometry.scope);
        let mut lineage = ancestor.map_or(0, |g| g.lineage);
        if group.item.is_some()
            && let Some(key) = parent_item
        {
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut hasher = DefaultHasher::new();
            (lineage, parent_scope, key).hash(&mut hasher);
            lineage = hasher.finish().max(1);
        }
        let item = group.item.or(parent_item);
        let internal = group.internal_viewport.is_some();
        if !internal {
            assert!(
                self.scopes.insert((scope, item, lineage)),
                "duplicate group scope: {scope}"
            );
        }
        let theme = group.theme.unwrap_or(parent.theme);
        let gap = group.gap.unwrap_or_else(|| {
            if parent.group.is_none() && group.theme.is_none() {
                0
            } else {
                theme.spacing.gap.into()
            }
        });
        let padding = if let Some(card) = &group.card {
            if let Some(p) = card.style.padding {
                i32::from(p)
            } else if group.gap.is_none() {
                theme
                    .spacing
                    .card_padding
                    .map_or(2 * i32::from(theme.spacing.gap), i32::from)
            } else {
                group.padding
            }
        } else {
            group.padding
        };
        let row = matches!(axis, Axis::Horizontal);
        let index = self.layout.groups.len();
        let first = self.layout.nodes.len();
        let has_owner = group.card.is_some()
            || group.region.is_some()
            || group.scroll.is_some()
            || group.is_radio
            || group.collection_row.is_some();
        if index == 0
            && !has_owner
            && !internal
            && group.split.is_none()
            && group.widths.is_empty()
            && !group.children.is_empty()
            && matches!(
                group.flow,
                Flow {
                    align: Align::Start,
                    justify: Justify::Start,
                    wrap: false,
                    height: None,
                    flex_height: None,
                    margin: 0
                }
            )
            && group
                .children
                .iter()
                .all(|child| matches!(child, Child::Leaf(_)))
        {
            self.layout.flat_column = Some((self.viewport, padding, gap));
        }
        let row_index = group.collection_row.map(|(i, _, _)| i);
        let is_table_row = matches!(group.collection_row, Some((_, crate::ui::Role::Row, _)));
        let is_header = group.is_header;
        self.layout.groups.push(GroupNode {
            parent: parent.group,
            lineage,
            radio: None,
            internal,
            vertical_axis: matches!(axis, Axis::Vertical),
            collection_row: row_index,
            is_header,
            headers: Vec::new(),
            owner: if has_owner {
                Some(first)
            } else if group.disclosed {
                first.checked_sub(1)
            } else {
                None
            },
            geometry: LayoutGroup {
                item,
                parent_item,
                scope,
                parent_scope,
                layout_bounds: self.viewport,
                visible_bounds: None,
            },
        });
        let viewport = self.viewport;
        let resolve = move |leaf: Leaf, column: Option<u16>| {
            let mut leaf = leaf.resolve(scope, theme);
            leaf.id.item = item;
            leaf.id.lineage = lineage;
            if let Appearance::Overlay(spec) = &leaf.appearance {
                leaf.disabled |= !spec.fits(leaf.text_style.line_height() + 12, viewport);
            }
            Node {
                leaf,
                group: index,
                column,
                bounds: viewport,
                visible: None,
            }
        };
        let mut gutter = 0;
        let mut shift = 0;
        let mut child_disabled = parent.disabled || group.disabled;
        let mut table_group = parent.table_group;
        let mut table_gutter = parent.table_gutter;
        if let Some((g_gutter, g_shift)) = group.internal_viewport {
            gutter = g_gutter;
            shift = g_shift;
        }
        if is_header {
            gutter = parent.table_gutter;
        }
        if let Some((label, role, state, dy, disabled, sb_style)) = group.scroll {
            let scrollable = state.extent > state.viewport;
            let has_header_layout = group.children.len() == 2
                && matches!(
                    &group.children[1],
                    Child::Group(g, _) if g.internal_viewport.is_some()
                );
            if scrollable && !has_header_layout {
                gutter = 12;
            }
            shift = dy;
            let owner_disabled = disabled || parent.disabled;
            child_disabled |= owner_disabled;
            if role == crate::ui::Role::Table {
                table_group = Some(index);
                table_gutter = if scrollable { 12 } else { 0 };
            }
            self.layout.nodes.push(resolve(
                Leaf::Scroll(
                    Label::themed(scope, label),
                    role,
                    state,
                    owner_disabled,
                    sb_style,
                ),
                None,
            ));
        }
        if let Some((_, role, selected)) = group.collection_row {
            self.layout.nodes.push(resolve(
                Leaf::Item(Label::themed(scope, ""), role, selected, child_disabled),
                None,
            ));
        }
        if let Some((role, label)) = group.region {
            let mut owner = resolve(
                Leaf::Visual(Label::themed(scope, label), Visual::Region(role)),
                None,
            );
            owner.leaf.disabled = child_disabled;
            self.layout.nodes.push(owner);
        }
        if let Some(CardPaint {
            label,
            fill,
            elevation,
            foreground_blur,
            style,
            accents,
        }) = group.card
        {
            let mut owner = resolve(
                Leaf::Visual(
                    Label::themed(scope, label),
                    Visual::Card {
                        accents,
                        fill,
                        elevation,
                        foreground_blur,
                        style,
                        ancestor: None,
                    },
                ),
                None,
            );
            owner.leaf.disabled = child_disabled;
            self.layout.nodes.push(owner);
        }
        if let Some((position, min)) = group.split {
            let state =
                crate::ui::SplitState::constrained(0, position, min, group.flow.height.unwrap());
            group.children.insert(
                1,
                Child::Leaf(Leaf::Split(Label::themed("divider", "Pane width"), state)),
            );
            group.widths = vec![(0, Width::Fixed(position)), (1, Width::Fixed(12))];
        }
        let mode = match axis {
            Axis::Stack => GroupMode::Stack,
            Axis::Custom => {
                let solver = group
                    .custom_solver
                    .take()
                    .expect("CustomLayout requires a layout solver");
                let idx = self.plan.custom_solvers.len();
                self.plan.custom_solvers.push(solver);
                GroupMode::Custom(idx)
            }
            Axis::Vertical | Axis::Horizontal => GroupMode::Flex,
        };
        let children = self.plan.reserve(group.children.len());
        self.plan.slots[slot].group(
            Target::Group {
                index,
                padding,
                gutter,
                shift,
                split: group.split,
                mode,
            },
            &group.flow,
            row,
            gap,
            parent.row,
        );
        self.plan.slots[slot].children = children.clone();
        let mut widths = group.widths.into_iter().peekable();
        let mut keys = HashSet::new();
        let mut col: u16 = 0;
        for (offset, (i, child)) in children.zip(group.children).enumerate() {
            let policy = widths.next_if(|(j, _)| *j == offset).map(|(_, w)| w);
            // Equal shares need a definite row width. In a content-sized row
            // an unspecified child contributes its own natural width.
            let policy = policy.or_else(|| (row && parent.intrinsic).then_some(Width::Content));
            let margin = match &child {
                Child::Group(g, _) => g.flow.margin,
                Child::Leaf(_) => 0,
            };
            self.plan.slots[i].width(policy, row, margin);
            let intrinsic =
                matches!(policy, Some(Width::Content)) || (parent.intrinsic && policy.is_none());
            match child {
                Child::Leaf(leaf) => {
                    let key = leaf.key();
                    if !matches!(leaf, Leaf::RadioCaption { .. }) {
                        assert!(keys.insert(key), "duplicate sibling key: {key}");
                    }
                    let decorative = is_decorative_leaf(&leaf);
                    let cell_col = if (is_header || is_table_row) && !decorative {
                        let c = col;
                        col = col.saturating_add(1);
                        Some(c)
                    } else {
                        parent.cell_column
                    };
                    let mut node = resolve(leaf, cell_col);
                    node.leaf.disabled |= child_disabled;
                    if is_header && !decorative {
                        if node.leaf.id.role == crate::ui::Role::Label {
                            node.leaf.id.role = crate::ui::Role::ColumnHeader;
                        }
                        if let Some(tg) = table_group {
                            self.layout.groups[tg].headers.push(node.leaf.id);
                        }
                    }
                    if intrinsic
                        || matches!(
                            node.leaf.appearance,
                            Appearance::Visual(_) | Appearance::Label { wrap: true, .. }
                        )
                    {
                        self.layout.flat_column = None;
                    }
                    self.plan.leaf(i, self.layout.nodes.len(), &node, intrinsic);
                    self.layout.nodes.push(node);
                }
                Child::Group(child, axis) => {
                    let cell_col = if is_table_row {
                        let c = col;
                        col = col.saturating_add(1);
                        Some(c)
                    } else {
                        parent.cell_column
                    };
                    self.group(
                        child,
                        axis,
                        i,
                        Parent {
                            group: Some(index),
                            theme,
                            row,
                            intrinsic,
                            disabled: child_disabled,
                            table_group,
                            table_gutter,
                            cell_column: cell_col,
                        },
                    );
                }
            }
        }
        if (is_header || is_table_row)
            && let Some(tg) = table_group
            && let Some(owner_idx) = self.layout.groups[tg].owner
            && let Appearance::Scroll(state, _, _) =
                &mut self.layout.nodes[owner_idx].leaf.appearance
        {
            state.columns = state.columns.max(usize::from(col));
        }
        if group.is_radio {
            self.layout.groups[index].radio = Some(RadioLayout {
                caption: first,
                options: first + 1..self.layout.nodes.len(),
                entry: None,
            });
        }
    }
}
