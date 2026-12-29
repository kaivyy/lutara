//! A borrowed, ordered snapshot. Parent IDs describe the visible semantic forest.
use super::*;
use crate::core::RectExt;
use std::collections::HashMap;
use std::fmt::{self, Write as _};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    id: ElementId,
    revision: u64,
    read_only: bool,
}

impl Target {
    /// Whether the mounted text field or hex view was read-only when inspected.
    pub fn is_read_only(self) -> bool {
        self.read_only
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Focus,
    Activate,
    Increment,
    Decrement,
    SelectAll,
    PageUp,
    PageDown,
    Dismiss,
    /// Reveal and focus a logical cell in a [`Role::DataGrid`].
    RevealCell {
        row: usize,
        col: usize,
    },
    /// Select a single logical cell in a [`Role::DataGrid`].
    SelectCell {
        row: usize,
        col: usize,
    },
    /// Select a rectangular cell block in a [`Role::DataGrid`].
    SelectRange {
        start_row: usize,
        start_col: usize,
        end_row: usize,
        end_col: usize,
    },
    /// Enter inline editing on the active cell of a [`Role::DataGrid`].
    StartEdit,
    /// Commit the active inline edit session in a [`Role::DataGrid`].
    CommitEdit,
    /// Cancel the active inline edit session in a [`Role::DataGrid`].
    CancelEdit,
    /// Scroll and move the caret to a 64-bit byte offset in a [`Role::HexView`].
    RevealOffset(u64),
    /// Select a logical byte range in a [`Role::HexView`].
    SelectByteRange {
        start: u64,
        end: u64,
    },
    /// Select a visible drawing subject attached to a [`Role::Card`] (chart series, node, clip, etc.).
    SelectSubject(Subject),
    /// Activate a visible drawing subject attached to a [`Role::Card`].
    ActivateSubject(Subject),
}

/// Active transient overlay metadata exported in a semantic hierarchy snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlayLayer {
    pub owner: ElementId,
    pub role: Role,
    pub modal: bool,
    pub panel: Rect,
    pub scroll: i32,
    pub max_scroll: i32,
}

/// Owned, demand-driven semantic hierarchy snapshot for agent inspection and tests.
/// Never allocated during normal layout, dispatch or rendering, and never fabricates
/// unmounted collection rows or exposes cleartext PasswordInput values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticTree {
    pub revision: u64,
    pub viewport: Option<Rect>,
    pub focused: Option<ElementId>,
    pub overlays: Vec<OverlayLayer>,
    pub roots: Vec<SemanticTreeNode>,
}

/// One visible, mounted node inside an exported [`SemanticTree`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticTreeNode {
    pub id: ElementId,
    pub target: Target,
    pub role: Role,
    pub label: String,
    pub bounds: Rect,
    pub layout_bounds: Rect,
    pub actions: &'static [Action],
    pub focused: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub disabled: bool,
    pub modal_blocked: bool,
    pub expanded: Option<bool>,
    pub selected: Option<bool>,
    pub checked: Option<bool>,
    pub option: Option<u64>,
    pub current: Option<(u64, String)>,
    pub value: Option<String>,
    pub caret: Option<usize>,
    pub selection: Option<(usize, usize)>,
    pub preedit: Option<(String, Option<(usize, usize)>)>,
    pub number: Option<i32>,
    pub radio: Option<RadioState>,
    pub slider: Option<SliderState>,
    pub progress: Option<u8>,
    pub scroll: Option<ScrollState>,
    pub collection: Option<CollectionItem>,
    pub split: Option<SplitState>,
    pub grid: Option<GridSemantic>,
    pub hex: Option<HexSemantic>,
    pub drawing_items: Vec<DrawingItem>,
    pub children: Vec<SemanticTreeNode>,
}

impl SemanticTree {
    /// Total number of mounted visible semantic nodes in this snapshot.
    pub fn node_count(&self) -> usize {
        fn count(nodes: &[SemanticTreeNode]) -> usize {
            nodes.iter().map(|n| 1 + count(&n.children)).sum()
        }
        count(&self.roots)
    }

    /// Format the semantic hierarchy in a deterministic, readable tree representation.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        let _ = write!(out, "SemanticTree rev={}", self.revision);
        if let Some(vp) = self.viewport {
            let _ = write!(
                out,
                " viewport={}x{}",
                vp.right().saturating_sub(vp.left()),
                vp.bottom().saturating_sub(vp.top())
            );
        }
        if let Some(id) = self.focused {
            let _ = write!(out, " focused={:?}:{}/{}", id.role(), id.scope(), id.key());
        }
        if !self.overlays.is_empty() {
            let _ = write!(out, " overlays={}", self.overlays.len());
        }
        out.push('\n');
        for layer in &self.overlays {
            let _ = writeln!(
                out,
                "  [overlay {:?} owner={}/{} modal={} panel=({},{},{},{}) scroll={}/{}]",
                layer.role,
                layer.owner.scope(),
                layer.owner.key(),
                layer.modal,
                layer.panel.left(),
                layer.panel.top(),
                layer.panel.right(),
                layer.panel.bottom(),
                layer.scroll,
                layer.max_scroll
            );
        }
        fn write_nodes(out: &mut String, nodes: &[SemanticTreeNode], depth: usize) {
            for n in nodes {
                for _ in 0..depth {
                    out.push_str("  ");
                }
                let _ = write!(out, "- {:?} {}/{}", n.role, n.id.scope(), n.id.key());
                if let Some(item) = n.id.item() {
                    let _ = write!(out, "#{item}");
                }
                if let Some(opt) = n.option {
                    let _ = write!(out, "@{opt}");
                }
                if !n.label.is_empty() {
                    let _ = write!(out, " {:?}", n.label);
                }
                let _ = write!(
                    out,
                    " bounds=({},{},{},{})",
                    n.bounds.left(),
                    n.bounds.top(),
                    n.bounds.right(),
                    n.bounds.bottom()
                );
                if n.focused {
                    out.push_str(" focused");
                }
                if n.disabled {
                    out.push_str(" disabled");
                }
                if n.modal_blocked {
                    out.push_str(" blocked");
                }
                if let Some(exp) = n.expanded {
                    let _ = write!(out, " expanded={exp}");
                }
                if let Some(sel) = n.selected {
                    let _ = write!(out, " selected={sel}");
                }
                if let Some(chk) = n.checked {
                    let _ = write!(out, " checked={chk}");
                }
                if let Some((k, cur)) = &n.current {
                    let _ = write!(out, " current={k}:{cur:?}");
                }
                if let Some(val) = &n.value {
                    let _ = write!(out, " value={val:?}");
                }
                if let Some(scroll) = n.scroll {
                    let _ = write!(
                        out,
                        " scroll={}/{}(vp={})",
                        scroll.offset, scroll.extent, scroll.viewport
                    );
                    if let Some(total) = scroll.count {
                        let _ = write!(out, " rows={total}");
                    }
                }
                if let Some(col) = n.collection {
                    let _ = write!(out, " row={}", col.row);
                    if let Some(c) = col.column {
                        let _ = write!(out, " col={c}");
                    }
                }
                if let Some(g) = &n.grid {
                    let _ = write!(
                        out,
                        " grid={}x{} frozen=({},{}) vis_rows={}..{} vis_cols={}..{} ranges={} editing={}",
                        g.total_rows,
                        g.total_cols,
                        g.frozen_rows,
                        g.frozen_cols,
                        g.visible_rows.0,
                        g.visible_rows.1,
                        g.visible_cols.0,
                        g.visible_cols.1,
                        g.selection.len(),
                        g.editing.is_some()
                    );
                }
                if let Some(h) = &n.hex {
                    let _ = write!(
                        out,
                        " hex={}B bpr={} caret=0x{:X} pane={:?} vis=0x{:X}..0x{:X} ro={}",
                        h.total_bytes,
                        h.bytes_per_row,
                        h.caret_offset,
                        h.pane,
                        h.visible_range.0,
                        h.visible_range.1,
                        h.read_only
                    );
                }
                if !n.actions.is_empty() {
                    let _ = write!(out, " actions={:?}", n.actions);
                }
                out.push('\n');
                write_nodes(out, &n.children, depth + 1);
            }
        }
        write_nodes(&mut out, &self.roots, 0);
        out
    }
}

impl fmt::Display for SemanticTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_text())
    }
}
impl Ui {
    pub(super) fn advance_semantic_revision(&mut self) {
        // Targets from independent UIs must never match, even for identical views.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        self.revision = NEXT.fetch_add(1, Ordering::Relaxed);
    }

    /// Resolve a fresh target from semantics after every view or surface replacement.
    pub fn perform(&mut self, target: Target, action: Action) -> Option<ElementId> {
        let supported = self.semantics().any(|n| {
            n.target == target
                && n.actions
                    .iter()
                    .any(|a| std::mem::discriminant(a) == std::mem::discriminant(&action))
        });
        if !supported {
            return None;
        }
        self.dispatch(Input::Focus(target));
        match action {
            Action::RevealCell { row, col } | Action::SelectCell { row, col } => {
                self.grids.clear_events();
                let ok = self.grid_move_to(target.id, CellCoord::new(row, col), false);
                return ok.then_some(target.id);
            }
            Action::SelectRange {
                start_row,
                start_col,
                end_row,
                end_col,
            } => {
                self.grids.clear_events();
                let ok = self.grid_select_range(
                    target.id,
                    CellRange::new(
                        CellCoord::new(start_row, start_col),
                        CellCoord::new(end_row, end_col),
                    ),
                );
                return ok.then_some(target.id);
            }
            Action::StartEdit => {
                self.grids.clear_events();
                return self.grid_start_edit(target.id).then_some(target.id);
            }
            Action::CommitEdit => {
                self.grids.clear_events();
                return self.grid_commit_edit(target.id).then_some(target.id);
            }
            Action::CancelEdit => {
                self.grids.clear_events();
                return self.grid_cancel_edit(target.id).then_some(target.id);
            }
            Action::RevealOffset(offset) => {
                self.hexes.clear_events();
                return self
                    .hex_move_to(target.id, offset, 0, false)
                    .then_some(target.id);
            }
            Action::SelectByteRange { start, end } => {
                self.hexes.clear_events();
                return self
                    .hex_select_range(target.id, start, end)
                    .then_some(target.id);
            }
            Action::SelectSubject(subject) | Action::ActivateSubject(subject) => {
                let valid = self
                    .drawings
                    .iter()
                    .find(|d| d.owner() == target)
                    .is_some_and(|d| d.items().iter().any(|i| i.subject == subject));
                if !valid {
                    return None;
                }
                let activated = matches!(action, Action::ActivateSubject(_));
                self.drawing_action = Some((target, subject, activated));
                return Some(target.id);
            }
            _ => {}
        }
        let key = match action {
            Action::Focus => return None,
            Action::Activate => Key::Space,
            Action::Increment => Key::ArrowRight,
            Action::Decrement => Key::ArrowLeft,
            Action::SelectAll => Key::SelectAll,
            Action::PageUp => Key::PageUp,
            Action::PageDown => Key::PageDown,
            Action::Dismiss => Key::Escape,
            _ => return None,
        };
        let result = self.dispatch(Input::Key(key, KeyState::Down));
        if action == Action::Activate {
            return self.dispatch(Input::Key(key, KeyState::Up));
        }
        result
    }
    pub fn children(&self, parent: Option<ElementId>) -> impl Iterator<Item = SemanticNode<'_>> {
        self.semantics().filter(move |n| n.parent == parent)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Visible component state derived from the current layout and dispatcher.
pub struct SemanticNode<'a> {
    pub id: ElementId,
    pub parent: Option<ElementId>,
    pub target: Target,
    pub actions: &'static [Action],
    pub expanded: Option<bool>,
    pub selected: Option<bool>,
    pub option: Option<u64>,
    pub current: Option<(u64, &'a str)>,
    pub selection: Option<(usize, usize)>,
    pub number: Option<i32>,
    pub role: Role,
    pub label: &'a str,
    /// Visible bounds after ancestor clipping, in logical coordinates.
    pub bounds: Rect,
    /// Layout bounds before clipping, in the same logical coordinates.
    pub layout_bounds: Rect,
    pub focused: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub disabled: bool,
    /// Committed value for a checkbox or switch.
    pub checked: Option<bool>,
    pub editable: Option<EditableText<'a>>,
    pub preedit: Option<PreeditState<'a>>,
    pub radio: Option<RadioState>,
    pub slider: Option<SliderState>,
    /// Committed percentage, present only on progress bars.
    pub progress: Option<u8>,
    pub scroll: Option<ScrollState>,
    pub collection: Option<CollectionItem>,
    pub split: Option<SplitState>,
    pub hex: Option<HexSemantic>,
    /// Optional non-editable semantic value (e.g. from [`Custom::value`]); redacted when sensitive.
    pub value: Option<&'a str>,
}

impl Ui {
    /// Visible content and controls in layout order. Bounds are clipped
    /// logical coordinates. This view requires no text engine or renderer.
    pub fn semantics(&self) -> impl Iterator<Item = SemanticNode<'_>> {
        self.layout
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(node_index, node)| {
                let id = node.leaf.id;
                if matches!(
                    id.role,
                    Role::Separator | Role::Icon | Role::Image | Role::Skeleton
                ) && node.leaf.text.is_empty()
                {
                    return None;
                }
                let state = self.interaction(id);
                let group = self.layout.groups[node.group].geometry;
                let is_group = id.role == Role::RadioGroup;
                let radio = match id.role {
                    Role::RadioGroup => Some(RadioState::Group {
                        selected: self.layout.radio_selected(node.group),
                    }),
                    Role::RadioOption => Some(RadioState::Option {
                        group: ElementId::radio_group(id.scope()).in_item(id),
                        selected: self.layout.radio_selected(node.group) == Some(id.key()),
                    }),
                    _ => None,
                };
                let mut parent = None;
                let mut group_index = Some(node.group);
                while let Some(index) = group_index {
                    let g = &self.layout.groups[index];
                    if let Some(owner) = g
                        .owner
                        .map(|i| self.layout.nodes[i].leaf.id)
                        .filter(|owner| *owner != id)
                    {
                        parent = Some(owner);
                        break;
                    }
                    group_index = g.parent;
                }
                let entry = matches!(id.role, Role::MenuItem | Role::Description);
                if entry {
                    parent = self.overlay_at(node_index).map(|open| open.owner);
                }
                let blocked = self
                    .blocking_overlay()
                    .is_some_and(|open| node_index < open.first);
                let in_top_overlay = self
                    .blocking_overlay()
                    .is_some_and(|open| node_index >= open.first);
                let spec = if let components::Appearance::Overlay(spec) = &node.leaf.appearance {
                    Some(spec)
                } else {
                    None
                };
                let actions: &'static [Action] = if blocked || !node.available() {
                    if !blocked
                        && !node.leaf.disabled
                        && id.role == Role::Card
                        && self.drawings.iter().any(|d| {
                            d.owner()
                                == Target {
                                    read_only: false,
                                    id,
                                    revision: self.revision,
                                }
                        })
                    {
                        &[
                            Action::SelectSubject(Subject::Playhead),
                            Action::ActivateSubject(Subject::Playhead),
                        ]
                    } else {
                        &[]
                    }
                } else if id.role == Role::DataGrid {
                    if in_top_overlay {
                        &[
                            Action::Focus,
                            Action::SelectAll,
                            Action::PageUp,
                            Action::PageDown,
                            Action::StartEdit,
                            Action::CommitEdit,
                            Action::CancelEdit,
                            Action::RevealCell { row: 0, col: 0 },
                            Action::SelectCell { row: 0, col: 0 },
                            Action::SelectRange {
                                start_row: 0,
                                start_col: 0,
                                end_row: 0,
                                end_col: 0,
                            },
                            Action::Dismiss,
                        ]
                    } else {
                        &[
                            Action::Focus,
                            Action::SelectAll,
                            Action::PageUp,
                            Action::PageDown,
                            Action::StartEdit,
                            Action::CommitEdit,
                            Action::CancelEdit,
                            Action::RevealCell { row: 0, col: 0 },
                            Action::SelectCell { row: 0, col: 0 },
                            Action::SelectRange {
                                start_row: 0,
                                start_col: 0,
                                end_row: 0,
                                end_col: 0,
                            },
                        ]
                    }
                } else if id.role == Role::HexView {
                    if in_top_overlay {
                        &[
                            Action::Focus,
                            Action::SelectAll,
                            Action::PageUp,
                            Action::PageDown,
                            Action::RevealOffset(0),
                            Action::SelectByteRange { start: 0, end: 0 },
                            Action::Dismiss,
                        ]
                    } else {
                        &[
                            Action::Focus,
                            Action::SelectAll,
                            Action::PageUp,
                            Action::PageDown,
                            Action::RevealOffset(0),
                            Action::SelectByteRange { start: 0, end: 0 },
                        ]
                    }
                } else if id.role == Role::TextArea {
                    if in_top_overlay {
                        &[
                            Action::Focus,
                            Action::SelectAll,
                            Action::PageUp,
                            Action::PageDown,
                            Action::Dismiss,
                        ]
                    } else {
                        &[
                            Action::Focus,
                            Action::SelectAll,
                            Action::PageUp,
                            Action::PageDown,
                        ]
                    }
                } else if id.editing() {
                    if in_top_overlay {
                        &[Action::Focus, Action::SelectAll, Action::Dismiss]
                    } else {
                        &[Action::Focus, Action::SelectAll]
                    }
                } else if let components::Appearance::Custom(c) = &node.leaf.appearance {
                    match (c.focusable, c.actionable, in_top_overlay) {
                        (true, true, true) => &[Action::Focus, Action::Activate, Action::Dismiss],
                        (true, true, false) => &[Action::Focus, Action::Activate],
                        (true, false, true) => &[Action::Focus, Action::Dismiss],
                        (true, false, false) => &[Action::Focus],
                        (false, true, true) => &[Action::Activate, Action::Dismiss],
                        (false, true, false) => &[Action::Activate],
                        (false, false, _) => &[],
                    }
                } else if let components::Appearance::Scroll(s, _, _) = node.leaf.appearance {
                    if s.extent > s.viewport {
                        if in_top_overlay {
                            &[
                                Action::Focus,
                                Action::Increment,
                                Action::Decrement,
                                Action::PageUp,
                                Action::PageDown,
                                Action::Dismiss,
                            ]
                        } else {
                            &[
                                Action::Focus,
                                Action::Increment,
                                Action::Decrement,
                                Action::PageUp,
                                Action::PageDown,
                            ]
                        }
                    } else if in_top_overlay {
                        &[Action::Focus, Action::Dismiss]
                    } else {
                        &[Action::Focus]
                    }
                } else if id.resizable() || id.role == Role::Slider {
                    if in_top_overlay {
                        &[
                            Action::Focus,
                            Action::Increment,
                            Action::Decrement,
                            Action::Dismiss,
                        ]
                    } else {
                        &[Action::Focus, Action::Increment, Action::Decrement]
                    }
                } else if id.is_collection_item() {
                    if in_top_overlay {
                        &[
                            Action::Focus,
                            Action::Activate,
                            Action::PageUp,
                            Action::PageDown,
                            Action::Dismiss,
                        ]
                    } else {
                        &[
                            Action::Focus,
                            Action::Activate,
                            Action::PageUp,
                            Action::PageDown,
                        ]
                    }
                } else if in_top_overlay {
                    &[Action::Focus, Action::Activate, Action::Dismiss]
                } else {
                    &[Action::Focus, Action::Activate]
                };
                let collection = if id.is_collection_item() {
                    self.layout.groups[node.group]
                        .collection_row
                        .map(|row| CollectionItem {
                            row,
                            column: None,
                            header: None,
                        })
                } else if let Some(col) = node.column {
                    let col = usize::from(col);
                    let g = &self.layout.groups[node.group];
                    if g.is_header {
                        Some(CollectionItem {
                            row: 0,
                            column: Some(col),
                            header: None,
                        })
                    } else {
                        let mut row = None;
                        let mut header = None;
                        let mut cursor = Some(node.group);
                        while let Some(idx) = cursor {
                            let grp = &self.layout.groups[idx];
                            if row.is_none() && grp.collection_row.is_some() {
                                row = grp.collection_row;
                            }
                            if grp
                                .owner
                                .is_some_and(|o| self.layout.nodes[o].leaf.id.role == Role::Table)
                            {
                                header = grp.headers.get(col).copied();
                                break;
                            }
                            cursor = grp.parent;
                        }
                        row.map(|row| CollectionItem {
                            row,
                            column: Some(col),
                            header,
                        })
                    }
                } else {
                    None
                };
                Some(SemanticNode {
                    parent,
                    actions,
                    target: Target {
                        read_only: match &node.leaf.appearance {
                            components::Appearance::HexView(hex) => !hex.editable,
                            components::Appearance::TextInput(field) => {
                                field.decor.as_ref().is_some_and(|d| d.read_only)
                            }
                            _ => false,
                        },
                        id,
                        revision: self.revision,
                    },
                    expanded: match node.leaf.appearance {
                        components::Appearance::Button(_, active)
                            if id.role == Role::Collapsible =>
                        {
                            Some(active)
                        }
                        _ => spec.map(|_| self.open.iter().any(|open| open.owner == id)),
                    },
                    selected: match node.leaf.appearance {
                        components::Appearance::Button(_, active)
                            if matches!(id.role, Role::Tab | Role::NavigationItem | Role::Link) =>
                        {
                            Some(active)
                        }
                        components::Appearance::Entry(selected) => id.option.map(|_| selected),
                        components::Appearance::Item { selected } => selected,
                        components::Appearance::Custom(ref c) => c.selected,
                        _ => node
                            .leaf
                            .button_extras()
                            .and_then(|extras| extras.calendar_day.map(|(_, selected)| selected)),
                    },
                    option: id.option,
                    current: spec
                        .and_then(|spec| spec.current())
                        .map(|item| (item.key, item.text.as_str())),
                    selection: if id.editing() && id.role != Role::PasswordInput && state.focused {
                        let r = self.selection();
                        Some((r.start, r.end))
                    } else {
                        None
                    },
                    number: node.leaf.field().and_then(|f| {
                        if let forms::Kind::Number { value, .. } = f.kind {
                            Some(value)
                        } else {
                            None
                        }
                    }),
                    id: node.leaf.id,
                    role: node.leaf.id.role,
                    label: node
                        .leaf
                        .button_extras()
                        .and_then(|extras| extras.accessible_name.as_deref())
                        .unwrap_or(&node.leaf.text),
                    bounds: if is_group {
                        group.visible_bounds?
                    } else {
                        node.visible?
                    },
                    layout_bounds: if is_group {
                        group.layout_bounds
                    } else {
                        node.bounds
                    },
                    focused: state.focused,
                    hovered: state.hovered,
                    pressed: state.pressed,
                    disabled: node.leaf.disabled,
                    checked: node.leaf.checked(),
                    radio,
                    slider: node.leaf.slider(),
                    scroll: if let components::Appearance::Scroll(s, _, _) = node.leaf.appearance {
                        Some(s)
                    } else {
                        None
                    },
                    collection,
                    split: if let components::Appearance::Split(s) = node.leaf.appearance {
                        Some(s)
                    } else {
                        None
                    },
                    hex: if let components::Appearance::HexView(h) = &node.leaf.appearance {
                        Some(self.hex_semantic(node, h))
                    } else {
                        None
                    },
                    value: if let components::Appearance::Custom(c) = &node.leaf.appearance {
                        if c.sensitive {
                            None
                        } else {
                            c.value.as_deref()
                        }
                    } else {
                        None
                    },
                    progress: match node.leaf.appearance {
                        components::Appearance::Visual(visual::Visual::Progress {
                            percent,
                            ..
                        }) => Some(percent),
                        _ => None,
                    },
                    editable: node
                        .leaf
                        .field()
                        .filter(|_| id.role != Role::PasswordInput)
                        .map(|field| EditableText {
                            value: &field.value,
                            caret: state.focused.then_some(self.editor.caret),
                        }),
                    preedit: if id.editing()
                        && id.role != Role::PasswordInput
                        && state.focused
                        && !self.editor.preedit.is_empty()
                    {
                        Some(PreeditState {
                            text: &self.editor.preedit,
                            cursor: self.editor.preedit_cursor,
                        })
                    } else {
                        None
                    },
                })
            })
    }

    /// Export a structured, demand-driven semantic hierarchy of visible mounted nodes.
    /// Does not require a renderer, does not fabricate unmounted collection rows, and
    /// redacts `PasswordInput` values, carets, selections and preedit state.
    pub fn export_hierarchy(&self) -> SemanticTree {
        let blocking_first = self.blocking_overlay().map(|o| o.first);
        let mut raw_nodes: Vec<(Option<ElementId>, SemanticTreeNode)> = Vec::new();
        let mut id_to_idx: HashMap<ElementId, usize> = HashMap::new();

        // Compute layout indices lazily only when a modal overlay or DataGrid is mounted.
        let needs_layout_lookup = blocking_first.is_some()
            || self
                .layout
                .nodes
                .iter()
                .any(|n| matches!(n.leaf.appearance, components::Appearance::DataGrid(_)));
        let layout_pos: Option<HashMap<ElementId, usize>> = needs_layout_lookup.then(|| {
            let mut m = HashMap::with_capacity(self.layout.nodes.len());
            for (idx, n) in self.layout.nodes.iter().enumerate() {
                m.entry(n.leaf.id).or_insert(idx);
            }
            m
        });

        for n in self.semantics() {
            let modal_blocked = blocking_first.is_some_and(|first| {
                layout_pos
                    .as_ref()
                    .and_then(|m| m.get(&n.id).copied())
                    .unwrap_or(0)
                    < first
            });
            let idx = raw_nodes.len();
            id_to_idx.entry(n.id).or_insert(idx);
            raw_nodes.push((
                n.parent,
                SemanticTreeNode {
                    id: n.id,
                    target: n.target,
                    role: n.role,
                    label: n.label.to_string(),
                    bounds: n.bounds,
                    layout_bounds: n.layout_bounds,
                    actions: n.actions,
                    focused: n.focused,
                    hovered: n.hovered,
                    pressed: n.pressed,
                    disabled: n.disabled,
                    modal_blocked,
                    expanded: n.expanded,
                    selected: n.selected,
                    checked: n.checked,
                    option: n.option,
                    current: n.current.map(|(k, s)| (k, s.to_string())),
                    value: n
                        .editable
                        .map(|e| e.value.to_string())
                        .or_else(|| n.value.map(str::to_string)),
                    caret: n.editable.and_then(|e| e.caret),
                    selection: n.selection,
                    preedit: n.preedit.map(|p| (p.text.to_string(), p.cursor)),
                    number: n.number,
                    radio: n.radio,
                    slider: n.slider,
                    progress: n.progress,
                    scroll: n.scroll,
                    collection: n.collection,
                    split: n.split,
                    grid: layout_pos
                        .as_ref()
                        .and_then(|m| m.get(&n.id).copied())
                        .and_then(|pos| self.layout.nodes.get(pos))
                        .and_then(|node| {
                            if let components::Appearance::DataGrid(g) = &node.leaf.appearance {
                                Some(self.grid_semantic(node, g))
                            } else {
                                None
                            }
                        }),
                    hex: n.hex,
                    drawing_items: self
                        .drawings
                        .iter()
                        .find(|d| d.owner() == n.target)
                        .map(|d| d.items().to_vec())
                        .unwrap_or_default(),
                    children: Vec::new(),
                },
            ));
        }

        let mut child_lists: Vec<Vec<usize>> = vec![Vec::new(); raw_nodes.len()];
        let mut root_indices: Vec<usize> = Vec::new();
        for (i, (parent, _)) in raw_nodes.iter().enumerate() {
            if let Some(p_idx) = parent
                .and_then(|p| id_to_idx.get(&p).copied())
                .filter(|&p| p != i)
            {
                child_lists[p_idx].push(i);
            } else {
                root_indices.push(i);
            }
        }

        let mut slots: Vec<Option<SemanticTreeNode>> =
            raw_nodes.into_iter().map(|(_, node)| Some(node)).collect();
        fn build(
            idx: usize,
            slots: &mut [Option<SemanticTreeNode>],
            child_lists: &[Vec<usize>],
        ) -> SemanticTreeNode {
            let mut node = slots[idx].take().expect("acyclic semantic parent chain");
            for &child_idx in &child_lists[idx] {
                if slots[child_idx].is_some() {
                    node.children.push(build(child_idx, slots, child_lists));
                }
            }
            node
        }

        let mut roots = Vec::with_capacity(root_indices.len());
        for idx in root_indices {
            if slots[idx].is_some() {
                roots.push(build(idx, &mut slots, &child_lists));
            }
        }

        let overlays = self
            .open
            .iter()
            .map(|o| OverlayLayer {
                owner: o.owner,
                role: o.owner.role(),
                modal: o.owner.role() == Role::Dialog,
                panel: o.panel,
                scroll: o.scroll,
                max_scroll: o.max_scroll,
            })
            .collect();

        SemanticTree {
            revision: self.revision,
            viewport: self
                .layout
                .groups
                .first()
                .and_then(|g| g.geometry.visible_bounds),
            focused: self.focus,
            overlays,
            roots,
        }
    }
}
