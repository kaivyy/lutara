//! Translate Lutara sizing policies into one temporary flex solve.
use super::components::Appearance;
use super::layout::{Layout, Node};
use super::{SplitState, TextStyle};
use crate::core::RectExt;
use std::ops::Range;
use taffy::{
    LayoutFlexboxContainer, LayoutInput, LayoutOutput, RunMode, compute_flexbox_layout,
    compute_leaf_layout, prelude::*,
};

#[derive(Clone, Copy, Debug, Default)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
    /// Stretch auto-sized groups across the line.
    Stretch,
}
#[derive(Clone, Copy, Debug, Default)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    Between,
}
#[derive(Clone, Copy, Debug)]
pub enum Width {
    Fixed(u16),
    /// Natural width of a leaf or nested group.
    Content,
    /// Grow from min, sharing the surplus equally until max.
    Flex {
        min: u16,
        max: u16,
    },
    /// Reserve basis where possible, shrinking to min in a constrained row.
    Shrink {
        basis: u16,
        min: u16,
    },
}
impl Width {
    pub fn flex(min: u16) -> Self {
        Self::Flex { min, max: u16::MAX }
    }
}

#[derive(Default)]
pub(super) struct Flow {
    pub align: Align,
    pub justify: Justify,
    pub wrap: bool,
    pub height: Option<u16>,
    pub flex_height: Option<(u16, u16)>,
    pub margin: u16,
}

pub(super) type Measure<'a> = dyn FnMut(&str, TextStyle, Option<i32>) -> (i32, i32) + 'a;

/// Callback-driven custom layout solver computing child logical rects relative
/// to the container's inner content rect from each child's natural `(width, height)`.
pub type LayoutSolver = Box<dyn Fn(crate::Rect, &[(i32, i32)]) -> Vec<crate::Rect>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GroupMode {
    Flex,
    Stack,
    Custom(usize),
}

#[derive(Clone, Copy)]
pub(super) enum Target {
    Leaf(usize),
    Group {
        index: usize,
        padding: i32,
        gutter: i32,
        shift: i32,
        split: Option<(u16, u16)>,
        mode: GroupMode,
    },
}

pub(super) struct Slot {
    pub target: Target,
    pub children: Range<usize>,
    style: Style,
    pub rect: taffy::Layout,
    memo: Option<usize>,
}
impl Slot {
    fn new() -> Self {
        Self {
            target: Target::Leaf(0),
            children: 0..0,
            rect: taffy::Layout::new(),
            memo: None,
            style: Style {
                flex_shrink: 0.,
                min_size: Size {
                    width: zero(),
                    height: zero(),
                },
                ..Default::default()
            },
        }
    }
    pub fn width(&mut self, policy: Option<Width>, row: bool, margin: u16) {
        // Width specifies the outer cell. Taffy accounts for margins separately.
        let inner = |n: u16| n.saturating_sub(margin.saturating_mul(2)) as f32;
        let s = &mut self.style;
        match policy {
            Some(Width::Fixed(n)) => s.size.width = length(inner(n)),
            Some(Width::Content) => {}
            Some(Width::Shrink { basis, min }) => {
                assert!(min <= basis, "inverted shrink limits");
                s.min_size.width = length(inner(min));
                s.size.width = length(inner(basis));
                if row {
                    s.flex_shrink = 1.;
                } else {
                    s.size.width = Dimension::stretch();
                    s.max_size.width = length(inner(basis));
                }
            }
            flex => {
                let min = if let Some(Width::Flex { min, max }) = flex {
                    assert!(min <= max, "inverted width limits");
                    s.min_size.width = length(inner(min));
                    s.max_size.width = length(inner(max));
                    min
                } else {
                    0
                };
                if row {
                    s.flex_grow = 1.;
                    s.flex_basis = length(inner(min));
                } else if flex.is_some() {
                    s.size.width = Dimension::stretch();
                } else {
                    s.align_self = Some(AlignItems::STRETCH);
                }
            }
        }
    }
    pub fn group(&mut self, target: Target, flow: &Flow, row: bool, gap: i32, parent_row: bool) {
        self.target = target;
        let s = &mut self.style;
        s.flex_direction = if row {
            FlexDirection::Row
        } else {
            FlexDirection::Column
        };
        if flow.wrap {
            s.flex_wrap = FlexWrap::Wrap;
        }
        s.align_content = AlignContent::START;
        s.align_items = match flow.align {
            Align::Start => AlignItems::START,
            Align::Center => AlignItems::SAFE_CENTER,
            Align::End => AlignItems::SAFE_END,
            Align::Stretch => AlignItems::STRETCH,
        };
        s.justify_content = match flow.justify {
            Justify::Start => JustifyContent::START,
            Justify::Center => JustifyContent::SAFE_CENTER,
            Justify::End => JustifyContent::SAFE_END,
            Justify::Between => JustifyContent::SPACE_BETWEEN,
        };
        let margin = length(flow.margin as f32);
        s.margin = Rect {
            left: margin,
            top: margin,
            right: margin,
            bottom: margin,
        };
        s.gap = Size {
            width: length(gap as f32),
            height: length(gap as f32),
        };
        if let Some(height) = flow.height {
            s.size.height = length(height as f32);
        }
        if let Some((min, max)) = flow.flex_height {
            s.min_size.height = length(min as f32);
            s.max_size.height = length(max as f32);
            if parent_row {
                s.align_self = Some(AlignItems::STRETCH);
            } else {
                s.flex_grow = 1.;
                s.flex_basis = length(min as f32);
            }
        }
    }
}

// One memo belongs to exactly one immutable leaf and font owner for this solve.
// Only the effective wrapping width can vary. Height never limits document measurement.
type Memo = [Option<(Option<i32>, Size<f32>)>; 2];
#[derive(Default)]
pub(super) struct Plan {
    pub slots: Vec<Slot>,
    memos: Vec<Memo>,
    pub custom_solvers: Vec<LayoutSolver>,
    #[cfg(test)]
    pub counts: Counts,
}
#[cfg(test)]
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Counts {
    pub mounted: usize,
    pub slot_bytes: usize,
    pub memo_bytes: usize,
    pub callbacks: usize,
    pub measurements: usize,
    pub hits: usize,
}
impl Plan {
    pub fn reserve(&mut self, count: usize) -> Range<usize> {
        let range = self.slots.len()..self.slots.len() + count;
        self.slots.resize_with(range.end, Slot::new);
        range
    }
    pub fn leaf(&mut self, i: usize, index: usize, node: &Node, intrinsic: bool) {
        let s = &mut self.slots[i];
        s.target = Target::Leaf(index);
        let wrap = matches!(node.leaf.appearance, Appearance::Label { wrap: true, .. });
        if !wrap {
            s.style.size.height = length(node.leaf.size(0).1 as f32);
        }
        if intrinsic || wrap {
            s.memo = Some(self.memos.len());
            self.memos.push([None; 2]);
        }
    }
    pub fn solve(&mut self, layout: &mut Layout, bounds: crate::Rect, measure: &mut Measure<'_>) {
        let size = Size {
            width: bounds.right().saturating_sub(bounds.left()).max(0) as f32,
            height: bounds.bottom().saturating_sub(bounds.top()).max(0) as f32,
        };
        let mut tree = Solver {
            plan: self,
            nodes: &layout.nodes,
            measure,
        };
        compute_flexbox_layout(
            &mut tree,
            0usize.into(),
            LayoutInput {
                run_mode: RunMode::PerformLayout,
                known_dimensions: size.map(Some),
                parent_size: size.map(Some),
                available_space: size.map(AvailableSpace::Definite),
                ..LayoutInput::HIDDEN
            },
        );
        self.slots[0].rect.size = size;
        #[cfg(test)]
        {
            self.counts.mounted = self.slots.len();
            self.counts.slot_bytes = self.slots.capacity() * size_of::<Slot>();
            self.counts.memo_bytes = self.memos.capacity() * size_of::<Memo>();
            layout.solve_counts = self.counts;
        }
    }
}

struct Solver<'a, 'm> {
    plan: &'a mut Plan,
    nodes: &'a [Node],
    measure: &'a mut Measure<'m>,
}
impl TraversePartialTree for Solver<'_, '_> {
    type ChildIter<'a>
        = std::iter::Map<Range<usize>, fn(usize) -> NodeId>
    where
        Self: 'a;
    fn child_ids(&self, id: NodeId) -> Self::ChildIter<'_> {
        self.plan.slots[usize::from(id)]
            .children
            .clone()
            .map(NodeId::from)
    }
    fn child_count(&self, id: NodeId) -> usize {
        self.plan.slots[usize::from(id)].children.len()
    }
    fn get_child_id(&self, id: NodeId, i: usize) -> NodeId {
        (self.plan.slots[usize::from(id)].children.start + i).into()
    }
}
impl LayoutFlexboxContainer for Solver<'_, '_> {
    type FlexboxContainerStyle<'a>
        = Style
    where
        Self: 'a;
    type FlexboxItemStyle<'a>
        = &'a Style
    where
        Self: 'a;
    fn get_flexbox_container_style(&self, id: NodeId) -> Style {
        // Insets belong inside the allocated cell. Exposing them on the parent-facing
        // item would give padded cards a larger growth basis than their siblings.
        let slot = &self.plan.slots[usize::from(id)];
        let Target::Group {
            padding, gutter, ..
        } = slot.target
        else {
            unreachable!()
        };
        let mut s = slot.style.clone();
        let pad = length(padding as f32);
        s.padding = Rect {
            left: pad,
            top: pad,
            right: length(padding.saturating_add(gutter) as f32),
            bottom: pad,
        };
        s
    }
    fn get_flexbox_child_style(&self, id: NodeId) -> &Style {
        self.get_core_container_style(id)
    }
}
impl LayoutPartialTree for Solver<'_, '_> {
    type CustomIdent = String;
    type CoreContainerStyle<'a>
        = &'a Style
    where
        Self: 'a;
    fn get_core_container_style(&self, id: NodeId) -> &Style {
        &self.plan.slots[usize::from(id)].style
    }
    fn set_unrounded_layout(&mut self, id: NodeId, layout: &taffy::Layout) {
        self.plan.slots[usize::from(id)].rect = *layout;
    }
    fn compute_child_layout(&mut self, id: NodeId, input: LayoutInput) -> LayoutOutput {
        let slot_idx = usize::from(id);
        let slot = &self.plan.slots[slot_idx];
        let Target::Leaf(index) = slot.target else {
            if let Target::Group {
                padding,
                mode: GroupMode::Stack,
                ..
            } = slot.target
            {
                return self.compute_stack_layout(slot_idx, padding, input);
            }
            if let Target::Group {
                padding,
                mode: GroupMode::Custom(solver_idx),
                ..
            } = slot.target
            {
                return self.compute_custom_layout(slot_idx, padding, solver_idx, input);
            }
            if let Target::Group {
                split: Some((position, min)),
                ..
            } = slot.target
            {
                let first = slot.children.start;
                let w = input
                    .known_dimensions
                    .width
                    .unwrap_or(f32::from(position) + 12. + f32::from(min));
                let split = SplitState::constrained(w.round() as i32, position, min, 0);
                self.plan.slots[first].style.size.width = length(split.position as f32);
            }
            return compute_flexbox_layout(self, id, input);
        };
        let leaf = &self.nodes[index].leaf;
        compute_leaf_layout(
            input,
            &slot.style,
            |_, _| unreachable!(),
            |_, available| {
                #[cfg(test)]
                {
                    self.plan.counts.callbacks += 1;
                }
                let h = leaf.size(0).1 as f32;
                let Some(m) = slot.memo else {
                    return Size {
                        width: 0.,
                        height: h,
                    };
                };
                let wrap = matches!(leaf.appearance, Appearance::Label { wrap: true, .. });
                let width = wrap.then(|| {
                    input
                        .known_dimensions
                        .width
                        .unwrap_or(match available.width {
                            AvailableSpace::Definite(w) => w,
                            AvailableSpace::MinContent => 1.,
                            AvailableSpace::MaxContent => i32::MAX as f32,
                        })
                        .round()
                        .max(1.) as i32
                });
                let memo = &mut self.plan.memos[m];
                if let Some((_, size)) = memo.iter().flatten().find(|(key, _)| *key == width) {
                    #[cfg(test)]
                    {
                        self.plan.counts.hits += 1;
                    }
                    return *size;
                }
                #[cfg(test)]
                {
                    self.plan.counts.measurements += 1;
                }
                let size = if wrap {
                    let (w, h) = (self.measure)(&leaf.text, leaf.text_style, width);
                    Size {
                        width: w as f32,
                        height: h as f32,
                    }
                } else {
                    let w = leaf.intrinsic(&mut |s, style| (self.measure)(s, style, None).0);
                    Size {
                        width: w as f32,
                        height: h,
                    }
                };
                memo[1] = memo[0];
                memo[0] = Some((width, size));
                size
            },
        )
    }
}

fn dim_length(d: Dimension) -> Option<f32> {
    match d.expand() {
        taffy::ExpandedDimension::Length(v) => Some(v),
        _ => None,
    }
}

impl Solver<'_, '_> {
    fn compute_stack_layout(
        &mut self,
        slot_idx: usize,
        padding: i32,
        input: LayoutInput,
    ) -> LayoutOutput {
        let pad = padding.max(0) as f32;
        let children = self.plan.slots[slot_idx].children.clone();
        let align = self.plan.slots[slot_idx].style.align_items;
        let explicit_w = dim_length(self.plan.slots[slot_idx].style.size.width);
        let explicit_h = dim_length(self.plan.slots[slot_idx].style.size.height);
        let outer_w =
            input
                .known_dimensions
                .width
                .or(explicit_w)
                .or(match input.available_space.width {
                    AvailableSpace::Definite(w) => Some(w),
                    _ => None,
                });
        let outer_h = input.known_dimensions.height.or(explicit_h);
        let inner_w = outer_w.map(|w| (w - 2.0 * pad).max(0.0));
        let inner_h = outer_h.map(|h| (h - 2.0 * pad).max(0.0));

        let mut max_w: f32 = 0.0;
        let mut max_h: f32 = 0.0;
        let mut child_sizes: Vec<Size<f32>> = Vec::with_capacity(children.len());
        for child in children.clone() {
            let child_style = &self.plan.slots[child].style;
            let cw = dim_length(child_style.size.width).or_else(|| {
                if child_style.align_self == Some(AlignItems::STRETCH)
                    || align == AlignItems::STRETCH
                {
                    inner_w
                } else {
                    None
                }
            });
            let ch = dim_length(child_style.size.height).or_else(|| {
                if align == AlignItems::STRETCH {
                    inner_h
                } else {
                    None
                }
            });
            let out = self.compute_child_layout(
                child.into(),
                LayoutInput {
                    run_mode: input.run_mode,
                    known_dimensions: Size {
                        width: cw,
                        height: ch,
                    },
                    parent_size: Size {
                        width: inner_w,
                        height: inner_h,
                    },
                    available_space: Size {
                        width: inner_w
                            .map_or(input.available_space.width, AvailableSpace::Definite),
                        height: inner_h
                            .map_or(input.available_space.height, AvailableSpace::Definite),
                    },
                    ..LayoutInput::HIDDEN
                },
            );
            max_w = max_w.max(out.size.width);
            max_h = max_h.max(out.size.height);
            child_sizes.push(out.size);
        }

        let final_w = outer_w.unwrap_or(max_w + 2.0 * pad);
        let final_h = outer_h.unwrap_or(max_h + 2.0 * pad);
        if input.run_mode == RunMode::PerformLayout {
            let content_w = (final_w - 2.0 * pad).max(0.0);
            let content_h = (final_h - 2.0 * pad).max(0.0);
            for (child, sz) in children.zip(child_sizes) {
                let (cx, cy) = if align == AlignItems::SAFE_CENTER || align == AlignItems::CENTER {
                    (
                        pad + ((content_w - sz.width) * 0.5).max(0.0),
                        pad + ((content_h - sz.height) * 0.5).max(0.0),
                    )
                } else if align == AlignItems::SAFE_END || align == AlignItems::END {
                    (
                        pad + (content_w - sz.width).max(0.0),
                        pad + (content_h - sz.height).max(0.0),
                    )
                } else {
                    (pad, pad)
                };
                self.plan.slots[child].rect.location = taffy::Point { x: cx, y: cy };
                self.plan.slots[child].rect.size = sz;
            }
        }
        LayoutOutput::from_outer_size(Size {
            width: final_w,
            height: final_h,
        })
    }

    fn compute_custom_layout(
        &mut self,
        slot_idx: usize,
        padding: i32,
        solver_idx: usize,
        input: LayoutInput,
    ) -> LayoutOutput {
        let pad = padding.max(0) as f32;
        let children = self.plan.slots[slot_idx].children.clone();
        let explicit_w = dim_length(self.plan.slots[slot_idx].style.size.width);
        let explicit_h = dim_length(self.plan.slots[slot_idx].style.size.height);
        let outer_w =
            input
                .known_dimensions
                .width
                .or(explicit_w)
                .or(match input.available_space.width {
                    AvailableSpace::Definite(w) => Some(w),
                    _ => None,
                });
        let outer_h = input.known_dimensions.height.or(explicit_h);

        let mut natural: Vec<(i32, i32)> = Vec::with_capacity(children.len());
        let mut max_w: f32 = 0.0;
        let mut max_h: f32 = 0.0;
        for child in children.clone() {
            let child_style = &self.plan.slots[child].style;
            let out = self.compute_child_layout(
                child.into(),
                LayoutInput {
                    run_mode: RunMode::ComputeSize,
                    known_dimensions: Size {
                        width: dim_length(child_style.size.width),
                        height: dim_length(child_style.size.height),
                    },
                    parent_size: Size {
                        width: outer_w.map(|w| (w - 2.0 * pad).max(0.0)),
                        height: outer_h.map(|h| (h - 2.0 * pad).max(0.0)),
                    },
                    available_space: Size {
                        width: AvailableSpace::MaxContent,
                        height: AvailableSpace::MaxContent,
                    },
                    ..LayoutInput::HIDDEN
                },
            );
            max_w = max_w.max(out.size.width);
            max_h = max_h.max(out.size.height);
            natural.push((
                out.size.width.round() as i32,
                out.size.height.round() as i32,
            ));
        }

        let content_w = outer_w.map_or(max_w, |w| (w - 2.0 * pad).max(0.0));
        let content_h = outer_h.map_or(max_h, |h| (h - 2.0 * pad).max(0.0));
        let content_rect = crate::Rect::new(
            0,
            0,
            content_w.round().max(0.0) as i32,
            content_h.round().max(0.0) as i32,
        );
        let rects = (self.plan.custom_solvers[solver_idx])(content_rect, &natural);

        let mut solved_w: f32 = 0.0;
        let mut solved_h: f32 = 0.0;
        for r in &rects {
            let [_, _, rr, rb] = r.edges();
            solved_w = solved_w.max(rr.max(0) as f32);
            solved_h = solved_h.max(rb.max(0) as f32);
        }

        if input.run_mode == RunMode::PerformLayout {
            for (offset, child) in children.enumerate() {
                let r = rects
                    .get(offset)
                    .copied()
                    .unwrap_or_else(|| crate::Rect::new(0, 0, 0, 0));
                let [rl, rt, rr, rb] = r.edges();
                let cw = rr.saturating_sub(rl).max(0) as f32;
                let ch = rb.saturating_sub(rt).max(0) as f32;
                let _ = self.compute_child_layout(
                    child.into(),
                    LayoutInput {
                        run_mode: RunMode::PerformLayout,
                        known_dimensions: Size {
                            width: Some(cw),
                            height: Some(ch),
                        },
                        parent_size: Size {
                            width: Some(cw),
                            height: Some(ch),
                        },
                        available_space: Size {
                            width: AvailableSpace::Definite(cw),
                            height: AvailableSpace::Definite(ch),
                        },
                        ..LayoutInput::HIDDEN
                    },
                );
                self.plan.slots[child].rect.location = taffy::Point {
                    x: pad + rl as f32,
                    y: pad + rt as f32,
                };
                self.plan.slots[child].rect.size = Size {
                    width: cw,
                    height: ch,
                };
            }
        }

        LayoutOutput::from_outer_size(Size {
            width: outer_w.unwrap_or(solved_w + 2.0 * pad),
            height: outer_h.unwrap_or(solved_h + 2.0 * pad),
        })
    }
}
