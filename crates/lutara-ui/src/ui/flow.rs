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

#[derive(Clone, Copy)]
pub(super) enum Target {
    Leaf(usize),
    Group {
        index: usize,
        padding: i32,
        gutter: i32,
        shift: i32,
        split: Option<(u16, u16)>,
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
        let wrap = matches!(node.leaf.appearance, Appearance::Label { wrap: true });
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
        let slot = &self.plan.slots[usize::from(id)];
        let Target::Leaf(index) = slot.target else {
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
                let wrap = matches!(leaf.appearance, Appearance::Label { wrap: true });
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
