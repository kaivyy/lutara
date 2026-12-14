//! Virtualized scene hierarchy and layer tree with expand/collapse, multi-selection,
//! visibility/lock toggles, drag-and-drop reparenting proposals, search, and keyboard nav.
use lutara_core::Rect;
use lutara_ui::{Drawing, IconKind, Key, Subject};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HierarchyNode {
    pub id: u64,
    pub parent: Option<u64>,
    pub depth: u8,
    pub label: String,
    pub kind: IconKind,
    pub has_children: bool,
    pub expanded: bool,
    pub visible: bool,
    pub locked: bool,
    pub badge: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropPosition {
    Before,
    Inside,
    After,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerDropProposal {
    pub dragged: u64,
    pub target: u64,
    pub position: DropPosition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HierarchyAction {
    Select(Vec<u64>),
    ToggleExpand(u64),
    ToggleVisible(u64),
    ToggleLock(u64),
    Reorder(LayerDropProposal),
    Activate(u64),
}

#[derive(Clone, Debug)]
pub struct HierarchyState {
    pub revision: u64,
    pub scroll_row: usize,
    pub row_height: i32,
    pub search: String,
    pub selected: Vec<u64>,
    pub focused: Option<u64>,
    pub drop_preview: Option<LayerDropProposal>,
}

impl Default for HierarchyState {
    fn default() -> Self {
        Self {
            revision: 1,
            scroll_row: 0,
            row_height: 28,
            search: String::new(),
            selected: Vec::new(),
            focused: None,
            drop_preview: None,
        }
    }
}

impl HierarchyState {
    /// Filter flattened nodes by the live search query (preserving matching entries).
    pub fn filtered_indices(&self, nodes: &[HierarchyNode]) -> Vec<usize> {
        if self.search.trim().is_empty() {
            return (0..nodes.len()).collect();
        }
        let q = self.search.to_lowercase();
        nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.label.to_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect()
    }

    /// Bounded visible slice of rows inside `viewport` (O(visible) mounting).
    pub fn visible_rows<'a>(
        &self,
        viewport: Rect,
        nodes: &'a [HierarchyNode],
    ) -> Vec<(usize, &'a HierarchyNode)> {
        let [_, t, _, b] = viewport.edges();
        let cap = (((b - t).max(0) + self.row_height - 1) / self.row_height.max(8)) as usize;
        let indices = self.filtered_indices(nodes);
        let start = self.scroll_row.min(indices.len());
        let end = start.saturating_add(cap).min(indices.len());
        indices[start..end]
            .iter()
            .map(|&idx| (idx, &nodes[idx]))
            .collect()
    }

    /// Compute a drag/drop reparenting proposal (`Before` top 25%, `Inside` middle 50%, `After` bottom 25%),
    /// rejecting self-drops and drops onto a descendant.
    pub fn compute_drop(
        &self,
        viewport: Rect,
        nodes: &[HierarchyNode],
        dragged: u64,
        y: i32,
    ) -> Option<LayerDropProposal> {
        let [_, t, _, _] = viewport.edges();
        let rel = y.checked_sub(t)?;
        if rel < 0 {
            return None;
        }
        let vis = self.visible_rows(viewport, nodes);
        let row = (rel / self.row_height.max(8)) as usize;
        let (_, target) = vis.get(row)?;
        if target.id == dragged || Self::is_descendant(nodes, target.id, dragged) {
            return None;
        }
        let within = rel % self.row_height.max(8);
        let q = self.row_height / 4;
        let position = if within < q {
            DropPosition::Before
        } else if within > self.row_height - q {
            DropPosition::After
        } else {
            DropPosition::Inside
        };
        Some(LayerDropProposal {
            dragged,
            target: target.id,
            position,
        })
    }

    fn is_descendant(nodes: &[HierarchyNode], candidate: u64, ancestor: u64) -> bool {
        let mut cur = Some(candidate);
        let mut hops = 0;
        while let Some(id) = cur {
            if hops > 64 {
                return true;
            }
            hops += 1;
            let Some(node) = nodes.iter().find(|n| n.id == id) else {
                return false;
            };
            if node.parent == Some(ancestor) {
                return true;
            }
            cur = node.parent;
        }
        false
    }

    /// Standard keyboard navigation: Up/Down move, Right expands or enters child,
    /// Left collapses or moves to parent, Home/End jump, Space toggles visibility, Enter activates.
    pub fn handle_key(
        &mut self,
        nodes: &[HierarchyNode],
        key: Key,
        shift: bool,
    ) -> Option<HierarchyAction> {
        let indices = self.filtered_indices(nodes);
        if indices.is_empty() {
            return None;
        }
        let cur_pos = self
            .focused
            .and_then(|id| indices.iter().position(|&idx| nodes[idx].id == id));
        match key {
            Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End => {
                let next_pos = match key {
                    Key::ArrowDown => cur_pos.map_or(0, |i| (i + 1).min(indices.len() - 1)),
                    Key::ArrowUp => cur_pos.map_or(0, |i| i.saturating_sub(1)),
                    Key::Home => 0,
                    Key::End => indices.len() - 1,
                    _ => unreachable!(),
                };
                let id = nodes[indices[next_pos]].id;
                self.focused = Some(id);
                if shift {
                    if !self.selected.contains(&id) {
                        self.selected.push(id);
                    }
                } else {
                    self.selected = vec![id];
                }
                Some(HierarchyAction::Select(self.selected.clone()))
            }
            Key::ArrowRight => {
                let pos = cur_pos?;
                let node = &nodes[indices[pos]];
                if node.has_children && !node.expanded {
                    Some(HierarchyAction::ToggleExpand(node.id))
                } else if pos + 1 < indices.len() {
                    let child = &nodes[indices[pos + 1]];
                    if child.parent == Some(node.id) {
                        self.focused = Some(child.id);
                        self.selected = vec![child.id];
                        return Some(HierarchyAction::Select(vec![child.id]));
                    }
                    None
                } else {
                    None
                }
            }
            Key::ArrowLeft => {
                let pos = cur_pos?;
                let node = &nodes[indices[pos]];
                if node.has_children && node.expanded {
                    Some(HierarchyAction::ToggleExpand(node.id))
                } else if let Some(parent_id) = node.parent {
                    self.focused = Some(parent_id);
                    self.selected = vec![parent_id];
                    Some(HierarchyAction::Select(vec![parent_id]))
                } else {
                    None
                }
            }
            Key::Space => {
                let id = self.focused?;
                Some(HierarchyAction::ToggleVisible(id))
            }
            Key::Enter => self.focused.map(HierarchyAction::Activate),
            _ => None,
        }
    }

    pub fn register_semantics(
        &self,
        drawing: &mut Drawing,
        viewport: Rect,
        nodes: &[HierarchyNode],
    ) {
        let [l, t, r, _] = viewport.edges();
        let w = (r - l).max(1);
        for (vis_i, (_, node)) in self.visible_rows(viewport, nodes).into_iter().enumerate() {
            let y = t + vis_i as i32 * self.row_height;
            let _ = drawing.add(
                Subject::Object(node.id),
                Rect::new(l, y, w, self.row_height),
                self.selected.contains(&node.id),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hierarchy_virtualization_keyboard_and_cycle_safe_drop() {
        let nodes = vec![
            HierarchyNode {
                id: 1,
                parent: None,
                depth: 0,
                label: "Scene Root".into(),
                kind: IconKind::Layers,
                has_children: true,
                expanded: true,
                visible: true,
                locked: false,
                badge: None,
            },
            HierarchyNode {
                id: 2,
                parent: Some(1),
                depth: 1,
                label: "Key Light".into(),
                kind: IconKind::Spark,
                has_children: false,
                expanded: false,
                visible: true,
                locked: false,
                badge: Some("HDR"),
            },
            HierarchyNode {
                id: 3,
                parent: Some(1),
                depth: 1,
                label: "Hero Mesh".into(),
                kind: IconKind::Cube,
                has_children: false,
                expanded: false,
                visible: true,
                locked: true,
                badge: None,
            },
        ];
        let mut st = HierarchyState::default();
        let vp = Rect::new(0, 0, 260, 120);
        // Reject dropping parent onto its own child.
        assert!(st.compute_drop(vp, &nodes, 1, 40).is_none());
        // Valid drop of sibling 3 before sibling 2.
        assert_eq!(
            st.compute_drop(vp, &nodes, 3, 30),
            Some(LayerDropProposal {
                dragged: 3,
                target: 2,
                position: DropPosition::Before
            })
        );
        assert_eq!(
            st.handle_key(&nodes, Key::ArrowDown, false),
            Some(HierarchyAction::Select(vec![1]))
        );
        assert_eq!(
            st.handle_key(&nodes, Key::ArrowDown, true),
            Some(HierarchyAction::Select(vec![1, 2]))
        );
        assert_eq!(
            st.handle_key(&nodes, Key::Space, false),
            Some(HierarchyAction::ToggleVisible(2))
        );
        st.search = "mesh".into();
        assert_eq!(st.filtered_indices(&nodes), vec![2]);
    }
}
