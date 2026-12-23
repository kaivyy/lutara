//! Resolve a builder tree into logical bounds and ordered leaves.
use std::{collections::HashSet, ops::Range};

use crate::core::{RectExt, TextStyleExt};
use crate::ui::components::{Appearance, Leaf, LeafNode};
use crate::ui::{
    Avatar, Badge, Button, Card, Checkbox, ElementId, Icon, Image, Label, LoadingIndicator,
    ProgressBar, RadioGroup, Separator, Skeleton, Slider, Switch, TextInput, visual::Visual,
};
use crate::{Rect, Theme};

use crate::ui::flow::{
    Align, Flow, GroupMode, Justify, LayoutSolver, Measure, Plan, Target, Width,
};
pub(super) enum Child {
    Leaf(Leaf),
    Group(Group, Axis),
}

#[derive(Clone, Copy)]
pub(super) enum Axis {
    Vertical,
    Horizontal,
    Stack,
    Custom,
}

pub(in crate::ui) struct Group {
    pub(in crate::ui) scroll: Option<(
        String,
        crate::ui::Role,
        crate::ui::ScrollState,
        i32,
        bool,
        crate::ScrollbarStyle,
    )>,
    pub(in crate::ui) collection_row: Option<(usize, crate::ui::Role, Option<bool>)>,
    pub(in crate::ui) internal_viewport: Option<(i32, i32)>,
    pub(in crate::ui) is_header: bool,
    pub(in crate::ui) disabled: bool,
    pub(in crate::ui) split: Option<(u16, u16)>,
    pub(in crate::ui) item: Option<u64>,
    pub(in crate::ui) flow: Flow,
    pub(in crate::ui) widths: Vec<(usize, Width)>,
    pub(in crate::ui) custom_solver: Option<LayoutSolver>,

    pub(in crate::ui) scope: &'static str,
    pub(in crate::ui) padding: i32,
    pub(in crate::ui) gap: Option<i32>,
    pub(in crate::ui) theme: Option<Theme>,
    pub(in crate::ui) children: Vec<Child>,
    pub(in crate::ui) is_radio: bool,
    pub(in crate::ui) disclosed: bool,
    pub(in crate::ui) card: Option<CardPaint>,
    pub(in crate::ui) region: Option<(crate::ui::Role, String)>,
}

pub(in crate::ui) struct CardPaint {
    pub(in crate::ui) label: String,
    pub(in crate::ui) fill: Option<crate::ui::visual::Fill>,
    pub(in crate::ui) elevation: u8,
    pub(in crate::ui) foreground_blur: u8,
    pub(in crate::ui) style: crate::CardStyle,
    pub(in crate::ui) accents: Option<Box<crate::ui::accents::Accents>>,
}
impl Group {
    // Count mounted declarations only. Reserve solver storage once, without
    // retaining a parallel tree or reallocating large style records.
    pub(in crate::ui) fn slots(&self) -> usize {
        1 + usize::from(self.split.is_some())
            + self
                .children
                .iter()
                .map(|c| match c {
                    Child::Leaf(_) => 1,
                    Child::Group(group, _) => group.slots(),
                })
                .sum::<usize>()
    }

    fn card(card: Card) -> Self {
        let mut group = card.content.group;
        assert!(
            group.region.is_none(),
            "nest shell regions inside the card's content column"
        );
        group.card = Some(CardPaint {
            label: card.label,
            fill: card.fill,
            elevation: card.elevation,
            foreground_blur: card.foreground_blur,
            style: card.style,
            accents: card.accents,
        });
        group
    }

    fn radio(radio: RadioGroup) -> Self {
        let mut group = Self::new(radio.scope);
        group.is_radio = true;
        group.spacing(0, 3);
        group.children.reserve(radio.options.len() + 1);
        group.children.push(Child::Leaf(Leaf::RadioCaption {
            label: radio.label,
            selected: radio.selected,
            disabled: radio.disabled,
        }));
        group
            .children
            .extend(radio.options.into_iter().map(|option| {
                Child::Leaf(Leaf::RadioOption {
                    label: option.label,
                    disabled: option.disabled || radio.disabled,
                    accent: radio.accent,
                })
            }));
        group
    }

    pub(in crate::ui) fn new(scope: &'static str) -> Self {
        Self {
            scope,
            scroll: None,
            collection_row: None,
            internal_viewport: None,
            is_header: false,
            disabled: false,
            split: None,
            item: None,
            flow: Flow::default(),
            widths: Vec::new(),
            custom_solver: None,
            padding: 0,
            gap: None,
            theme: None,
            children: Vec::new(),
            is_radio: false,
            disclosed: false,
            card: None,
            region: None,
        }
    }

    fn spacing(&mut self, padding: i32, gap: i32) {
        self.padding = padding.max(0);
        self.gap = Some(gap.max(0));
    }
}

// Row and Column expose internal region and collection-row markers.
macro_rules! collection_helpers {
    ($group:tt) => {
        pub(in crate::ui) fn region(
            mut self,
            role: crate::ui::Role,
            label: impl Into<String>,
        ) -> Self {
            self.$group.region = Some((role, label.into()));
            self
        }
        pub(in crate::ui) fn item_key(&self) -> Option<u64> {
            self.$group.item
        }
        pub(in crate::ui) fn mark_collection_row(
            &mut self,
            row: usize,
            role: crate::ui::Role,
            selected: Option<bool>,
        ) {
            self.$group.collection_row = Some((row, role, selected));
        }
    };
}

// Row, Column, Stack, and CustomLayout expose the same typed content builders.
macro_rules! visual_children {
    ($group:tt) => {
        pub fn overlay(mut self, trigger: crate::ui::Overlay) -> Self {
            self.$group
                .children
                .push(Child::Leaf(Leaf::Overlay(trigger)));
            self
        }

        pub fn scroll_area(mut self, area: crate::ui::ScrollArea) -> Self {
            let group = if let Some(header) = area.header {
                let gutter = if area.state.extent > area.state.viewport {
                    12
                } else {
                    0
                };
                let mut viewport = area.content.group;
                viewport.flow.height = Some(area.state.viewport as u16);
                viewport.internal_viewport = Some((gutter, area.shift));
                let mut outer = Group::new(area.scope);
                outer.spacing(0, 0);
                outer.scroll = Some((
                    area.label,
                    area.role,
                    area.state,
                    0,
                    area.disabled,
                    area.scrollbar_style,
                ));
                outer
                    .children
                    .push(Child::Group(header.0, Axis::Horizontal));
                outer.children.push(Child::Group(viewport, Axis::Vertical));
                outer
            } else {
                let mut group = if area.role == crate::ui::Role::ScrollArea {
                    Column::nested(area.scope)
                        .spacing(0, 0)
                        .column(area.content)
                        .group
                } else {
                    area.content.group
                };
                group.flow.height = Some(area.state.viewport as u16);
                group.scroll = Some((
                    area.label,
                    area.role,
                    area.state,
                    area.shift,
                    area.disabled,
                    area.scrollbar_style,
                ));
                group
            };
            self.$group
                .children
                .push(Child::Group(group, Axis::Vertical));
            self
        }
        pub fn split_pane(self, pane: crate::ui::SplitPane) -> Self {
            let mut row = Row::new(pane.scope)
                .height(pane.height)
                .spacing(0, 0)
                .column(pane.left)
                .column(pane.right);
            row.0.split = Some((pane.position, pane.min));
            self.row(row)
        }

        pub fn rich_text_editor(self, editor: crate::ui::RichTextEditor) -> Self {
            self.text_area(editor.0)
        }
        pub fn text_area(self, field: crate::ui::TextArea) -> Self {
            self.text_input(field.0)
        }
        pub fn numeric_input(self, field: crate::ui::NumericInput) -> Self {
            self.text_input(field.0)
        }
        pub fn password_input(self, field: crate::ui::PasswordInput) -> Self {
            self.text_input(field.0)
        }

        /// Identify repeated subtrees by a stable application key.
        pub fn keyed(mut self, key: u64) -> Self {
            self.$group.item = Some(key);
            self
        }
        /// Mark a collection item or table row non-focusable and disabled.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.$group.disabled = disabled;
            self
        }
        /// Size the immediately preceding child. One allocation policy per child.
        pub fn width(mut self, width: Width) -> Self {
            let i = self
                .$group
                .children
                .len()
                .checked_sub(1)
                .expect("width needs a child");
            if let Some((last, w)) = self.$group.widths.last_mut()
                && *last == i
            {
                *w = width;
            } else {
                self.$group.widths.push((i, width));
            }
            self
        }
        pub fn align(mut self, align: Align) -> Self {
            self.$group.flow.align = align;
            self
        }
        pub fn margin(mut self, pixels: u16) -> Self {
            self.$group.flow.margin = pixels;
            self
        }
        /// Reserve a vertical extent, clipping overflow.
        pub fn height(mut self, pixels: u16) -> Self {
            self.$group.flow.height = Some(pixels);
            self.$group.flow.flex_height = None;
            self
        }

        /// Grow from min to max in a Column, or stretch within those bounds in a Row.
        pub fn flex_height(mut self, min: u16, max: u16) -> Self {
            assert!(min <= max, "inverted height limits");
            self.$group.flow.height = None;
            self.$group.flow.flex_height = Some((min, max));
            self
        }

        pub fn avatar(mut self, avatar: Avatar) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::Visual(
                avatar.label,
                Visual::Avatar(avatar.image),
            )));
            self
        }

        pub fn image(mut self, image: Image) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::Visual(
                image.label,
                Visual::Image(image.pixels),
            )));
            self
        }

        pub fn icon(mut self, icon: Icon) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::Visual(
                icon.label,
                Visual::Icon(icon.source),
            )));
            self
        }

        pub fn card(mut self, card: Card) -> Self {
            self.$group
                .children
                .push(Child::Group(Group::card(card), Axis::Vertical));
            self
        }

        pub fn badge(mut self, badge: Badge) -> Self {
            let (label, visual) = badge.parts();
            self.$group
                .children
                .push(Child::Leaf(Leaf::Visual(label, visual)));
            self
        }

        pub fn separator(mut self, separator: Separator) -> Self {
            self.$group
                .children
                .push(Child::Leaf(Leaf::Visual(separator.0, Visual::Separator)));
            self
        }

        pub fn progress_bar(mut self, bar: ProgressBar) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::Visual(
                bar.label,
                Visual::Progress {
                    percent: bar.percent,
                    fill: bar.fill,
                    track: bar.track,
                    radius: bar.radius,
                },
            )));
            self
        }

        pub fn skeleton(mut self, block: Skeleton) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::Visual(
                block.label,
                Visual::Skeleton {
                    height: block.height,
                    radius: block.radius,
                    shimmer: block.shimmer,
                    color: block.color,
                    highlight: block.highlight,
                },
            )));
            self
        }

        pub fn loading_indicator(mut self, status: LoadingIndicator) -> Self {
            self.$group
                .children
                .push(Child::Leaf(Leaf::Visual(status.0, Visual::Loading)));
            self
        }
        pub fn spinner(mut self, spinner: crate::ui::Spinner) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::Visual(
                spinner.label,
                Visual::Spinner(spinner.spec),
            )));
            self
        }

        /// Add a two-axis virtualized native data grid backed by a pull-based [`crate::ui::DataGridSource`].
        pub fn data_grid(mut self, grid: crate::ui::DataGrid) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::DataGrid(grid)));
            self
        }

        /// Add a virtualized native hex viewer/editor backed by a pull-based [`crate::ui::HexSource`].
        pub fn hex_view(mut self, hex: crate::ui::HexView) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::HexView(hex)));
            self
        }

        /// Add a headless or custom-painted interactive [`crate::ui::Custom`] component.
        pub fn custom(mut self, widget: crate::ui::Custom) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::Custom(widget)));
            self
        }

        /// Add a layered Z-composition [`Stack`] container where children overlap in painter order.
        pub fn stack(mut self, stack: Stack) -> Self {
            self.$group
                .children
                .push(Child::Group(stack.0, Axis::Stack));
            self
        }

        /// Add an arbitrary callback-driven [`CustomLayout`] container.
        pub fn custom_layout(mut self, layout: CustomLayout) -> Self {
            self.$group
                .children
                .push(Child::Group(layout.0, Axis::Custom));
            self
        }
    };
}

mod builders;
mod solver;
pub use builders::{Column, CustomLayout, Row, Stack};
pub use solver::LayoutGroup;
pub(in crate::ui) use solver::{GroupNode, Layout, Node};
