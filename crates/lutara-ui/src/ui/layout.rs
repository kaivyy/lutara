//! Resolve a builder tree into logical bounds and ordered leaves.
use std::{collections::HashSet, ops::Range};

use super::components::{Appearance, Leaf, LeafNode};
use super::{
    Avatar, Badge, Button, Card, Checkbox, ElementId, Icon, Image, Label, LoadingIndicator,
    ProgressBar, RadioGroup, Separator, Skeleton, Slider, Switch, TextInput, visual::Visual,
};
use crate::core::{RectExt, TextStyleExt};
use crate::{Rect, Theme};

use super::flow::{Align, Flow, GroupMode, Justify, LayoutSolver, Measure, Plan, Target, Width};
enum Child {
    Leaf(Leaf),
    Group(Group, Axis),
}

#[derive(Clone, Copy)]
enum Axis {
    Vertical,
    Horizontal,
    Stack,
    Custom,
}

struct Group {
    scroll: Option<(
        String,
        super::Role,
        super::ScrollState,
        i32,
        bool,
        crate::ScrollbarStyle,
    )>,
    collection_row: Option<(usize, super::Role, Option<bool>)>,
    internal_viewport: Option<(i32, i32)>,
    is_header: bool,
    disabled: bool,
    split: Option<(u16, u16)>,
    item: Option<u64>,
    flow: Flow,
    widths: Vec<(usize, Width)>,
    custom_solver: Option<LayoutSolver>,

    scope: &'static str,
    padding: i32,
    gap: Option<i32>,
    theme: Option<Theme>,
    children: Vec<Child>,
    is_radio: bool,
    disclosed: bool,
    card: Option<CardPaint>,
    region: Option<(super::Role, String)>,
}

struct CardPaint {
    label: String,
    fill: Option<super::visual::Fill>,
    elevation: u8,
    foreground_blur: u8,
    style: crate::CardStyle,
    accents: Option<Box<super::accents::Accents>>,
}
impl Group {
    // Count mounted declarations only. Reserve solver storage once, without
    // retaining a parallel tree or reallocating large style records.
    fn slots(&self) -> usize {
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

    fn new(scope: &'static str) -> Self {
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
        pub(super) fn region(mut self, role: super::Role, label: impl Into<String>) -> Self {
            self.$group.region = Some((role, label.into()));
            self
        }
        pub(super) fn item_key(&self) -> Option<u64> {
            self.$group.item
        }
        pub(super) fn mark_collection_row(
            &mut self,
            row: usize,
            role: super::Role,
            selected: Option<bool>,
        ) {
            self.$group.collection_row = Some((row, role, selected));
        }
    };
}

// Row, Column, Stack, and CustomLayout expose the same typed content builders.
macro_rules! visual_children {
    ($group:tt) => {
        pub fn overlay(mut self, trigger: super::Overlay) -> Self {
            self.$group
                .children
                .push(Child::Leaf(Leaf::Overlay(trigger)));
            self
        }

        pub fn scroll_area(mut self, area: super::ScrollArea) -> Self {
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
                let mut group = if area.role == super::Role::ScrollArea {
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
        pub fn split_pane(self, pane: super::SplitPane) -> Self {
            let mut row = Row::new(pane.scope)
                .height(pane.height)
                .spacing(0, 0)
                .column(pane.left)
                .column(pane.right);
            row.0.split = Some((pane.position, pane.min));
            self.row(row)
        }

        pub fn rich_text_editor(self, editor: super::RichTextEditor) -> Self {
            self.text_area(editor.0)
        }
        pub fn text_area(self, field: super::TextArea) -> Self {
            self.text_input(field.0)
        }
        pub fn numeric_input(self, field: super::NumericInput) -> Self {
            self.text_input(field.0)
        }
        pub fn password_input(self, field: super::PasswordInput) -> Self {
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
        pub fn spinner(mut self, spinner: super::Spinner) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::Visual(
                spinner.label,
                Visual::Spinner(spinner.spec),
            )));
            self
        }

        /// Add a two-axis virtualized native data grid backed by a pull-based [`super::DataGridSource`].
        pub fn data_grid(mut self, grid: super::DataGrid) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::DataGrid(grid)));
            self
        }

        /// Add a virtualized native hex viewer/editor backed by a pull-based [`super::HexSource`].
        pub fn hex_view(mut self, hex: super::HexView) -> Self {
            self.$group.children.push(Child::Leaf(Leaf::HexView(hex)));
            self
        }

        /// Add a headless or custom-painted interactive [`super::Custom`] component.
        pub fn custom(mut self, widget: super::Custom) -> Self {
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

/// Stack children vertically with full available width.
pub struct Column {
    group: Group,
    bounds: Option<Rect>,
}

impl Column {
    pub(super) fn disclosed(mut self) -> Self {
        self.group.disclosed = true;
        self
    }
    /// Create a root column with explicit logical bounds.
    /// When nested, the parent supplies its bounds instead.
    pub fn new(scope: &'static str, bounds: Rect) -> Self {
        Self {
            group: Group::new(scope),
            bounds: Some(bounds),
        }
    }

    /// Create a column whose width and position come from its parent.
    pub fn nested(scope: &'static str) -> Self {
        Self {
            group: Group::new(scope),
            bounds: None,
        }
    }

    pub(super) fn with_bounds(mut self, bounds: Rect) -> Self {
        self.bounds = Some(bounds);
        self
    }

    pub(super) fn inherit_theme(mut self, theme: Theme) -> Self {
        if self.group.theme.is_none() {
            self.group.theme = Some(theme);
        }
        self
    }

    /// Set group padding and inter-child gap in logical pixels.
    pub fn spacing(mut self, padding: i32, gap: i32) -> Self {
        self.group.spacing(padding, gap);
        self
    }

    /// Override the inherited theme for this group and its descendants.
    pub fn theme(mut self, theme: Theme) -> Self {
        self.group.theme = Some(theme);
        self
    }

    /// Distribute surplus vertical space between children.
    pub fn justify(mut self, justify: Justify) -> Self {
        self.group.flow.justify = justify;
        self
    }

    collection_helpers!(group);
    visual_children!(group);

    pub fn label(mut self, label: Label) -> Self {
        self.group.children.push(Child::Leaf(Leaf::Label(label)));
        self
    }

    pub fn button(mut self, button: Button) -> Self {
        self.group.children.push(Child::Leaf(Leaf::Button(button)));
        self
    }

    pub fn checkbox(mut self, checkbox: Checkbox) -> Self {
        self.group
            .children
            .push(Child::Leaf(Leaf::Checkbox(checkbox)));
        self
    }

    /// Add a labelled field to the group.
    pub fn text_input(mut self, field: TextInput) -> Self {
        self.group
            .children
            .push(Child::Leaf(Leaf::TextInput(field)));
        self
    }

    /// Add a labelled, exclusive set of options.
    pub fn radio_group(mut self, radio: RadioGroup) -> Self {
        self.group
            .children
            .push(Child::Group(Group::radio(radio), Axis::Vertical));
        self
    }

    /// Add a labelled on/off switch.
    pub fn switch(mut self, switch: Switch) -> Self {
        self.group.children.push(Child::Leaf(Leaf::Switch(switch)));
        self
    }

    /// Add a labelled horizontal slider.
    pub fn slider(mut self, slider: Slider) -> Self {
        self.group.children.push(Child::Leaf(Leaf::Slider(slider)));
        self
    }

    /// Add an interactive circular / rotary knob slider.
    pub fn circular_slider(self, slider: super::CircularSlider) -> Self {
        self.slider(slider.into_slider())
    }

    pub fn column(mut self, column: Column) -> Self {
        self.group
            .children
            .push(Child::Group(column.group, Axis::Vertical));
        self
    }

    pub fn row(mut self, row: Row) -> Self {
        self.group
            .children
            .push(Child::Group(row.0, Axis::Horizontal));
        self
    }
}

/// Arrange children side by side in equal-width, top-aligned cells.
pub struct Row(Group);

impl Row {
    pub fn wrap(mut self) -> Self {
        self.0.flow.wrap = true;
        self
    }
    pub fn justify(mut self, justify: Justify) -> Self {
        self.0.flow.justify = justify;
        self
    }

    /// Create a horizontal group to place inside a column or row.
    pub fn new(scope: &'static str) -> Self {
        Self(Group::new(scope))
    }

    pub(super) fn mark_header(&mut self) {
        self.0.is_header = true;
    }

    /// Set group padding and inter-child gap in logical pixels.
    pub fn spacing(mut self, padding: i32, gap: i32) -> Self {
        self.0.spacing(padding, gap);
        self
    }

    /// Override the inherited theme for this group and its descendants.
    pub fn theme(mut self, theme: Theme) -> Self {
        self.0.theme = Some(theme);
        self
    }

    collection_helpers!(0);
    visual_children!(0);

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ring_progress(
        mut self,
        label: Label,
        percent: u8,
        size: u16,
        thickness: u8,
        fill: Option<crate::Color>,
        track: Option<crate::Color>,
        show_percent: bool,
    ) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Visual(
            label,
            Visual::RingProgress {
                percent,
                size,
                thickness,
                fill,
                track,
                show_percent,
            },
        )));
        self
    }

    pub fn label(mut self, label: Label) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Label(label)));
        self
    }

    pub fn button(mut self, button: Button) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Button(button)));
        self
    }

    pub fn checkbox(mut self, checkbox: Checkbox) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Checkbox(checkbox)));
        self
    }

    /// Set a draft for a direct numeric child, including date and time fields.
    /// Returns None for an unknown key, non-numeric field or invalid draft.
    /// The committed value remains authoritative until a numeric_change proposal.
    pub fn numeric_draft(mut self, key: &str, draft: String) -> Option<Self> {
        if !super::forms::valid_draft(&draft) {
            return None;
        }
        for child in &mut self.0.children {
            if let Child::Leaf(leaf) = child
                && leaf.key() == key
                && let Leaf::TextInput(field) = leaf
                && matches!(field.field.kind, super::forms::Kind::Number { .. })
            {
                field.field.value = draft;
                return Some(self);
            }
        }
        None
    }

    /// Add a labelled field to the group.
    pub fn text_input(mut self, field: TextInput) -> Self {
        self.0.children.push(Child::Leaf(Leaf::TextInput(field)));
        self
    }

    /// Add a labelled, exclusive set of options.
    pub fn radio_group(mut self, radio: RadioGroup) -> Self {
        self.0
            .children
            .push(Child::Group(Group::radio(radio), Axis::Vertical));
        self
    }

    /// Add a labelled on/off switch.
    pub fn switch(mut self, switch: Switch) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Switch(switch)));
        self
    }

    /// Add a labelled horizontal slider.
    pub fn slider(mut self, slider: Slider) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Slider(slider)));
        self
    }

    /// Add an interactive circular / rotary knob slider.
    pub fn circular_slider(self, slider: super::CircularSlider) -> Self {
        self.slider(slider.into_slider())
    }

    pub fn column(mut self, column: Column) -> Self {
        self.0
            .children
            .push(Child::Group(column.group, Axis::Vertical));
        self
    }

    pub fn row(mut self, row: Row) -> Self {
        self.0.children.push(Child::Group(row.0, Axis::Horizontal));
        self
    }
}

/// Overlay children along the Z axis in painter order within shared bounds.
/// Topmost children win pointer hit-testing while retaining full keyboard and semantic support.
pub struct Stack(Group);

impl Stack {
    pub fn new(scope: &'static str) -> Self {
        Self(Group::new(scope))
    }

    pub fn spacing(mut self, padding: i32, gap: i32) -> Self {
        self.0.spacing(padding, gap);
        self
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.0.theme = Some(theme);
        self
    }

    visual_children!(0);

    pub fn label(mut self, label: Label) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Label(label)));
        self
    }

    pub fn button(mut self, button: Button) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Button(button)));
        self
    }

    pub fn checkbox(mut self, checkbox: Checkbox) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Checkbox(checkbox)));
        self
    }

    pub fn text_input(mut self, field: TextInput) -> Self {
        self.0.children.push(Child::Leaf(Leaf::TextInput(field)));
        self
    }

    pub fn radio_group(mut self, radio: RadioGroup) -> Self {
        self.0
            .children
            .push(Child::Group(Group::radio(radio), Axis::Vertical));
        self
    }

    pub fn switch(mut self, switch: Switch) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Switch(switch)));
        self
    }

    pub fn slider(mut self, slider: Slider) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Slider(slider)));
        self
    }

    /// Add an interactive circular / rotary knob slider.
    pub fn circular_slider(self, slider: super::CircularSlider) -> Self {
        self.slider(slider.into_slider())
    }

    pub fn column(mut self, column: Column) -> Self {
        self.0
            .children
            .push(Child::Group(column.group, Axis::Vertical));
        self
    }

    pub fn row(mut self, row: Row) -> Self {
        self.0.children.push(Child::Group(row.0, Axis::Horizontal));
        self
    }
}

/// Arbitrary callback-driven layout container computing explicit child rects
/// relative to its inner content area without forking Lutara's layout engine.
pub struct CustomLayout(Group);

impl CustomLayout {
    pub fn new(
        scope: &'static str,
        solver: impl Fn(Rect, &[(i32, i32)]) -> Vec<Rect> + 'static,
    ) -> Self {
        let mut group = Group::new(scope);
        group.custom_solver = Some(Box::new(solver));
        Self(group)
    }

    pub fn spacing(mut self, padding: i32, gap: i32) -> Self {
        self.0.spacing(padding, gap);
        self
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.0.theme = Some(theme);
        self
    }

    visual_children!(0);

    pub fn label(mut self, label: Label) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Label(label)));
        self
    }

    pub fn button(mut self, button: Button) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Button(button)));
        self
    }

    pub fn checkbox(mut self, checkbox: Checkbox) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Checkbox(checkbox)));
        self
    }

    pub fn text_input(mut self, field: TextInput) -> Self {
        self.0.children.push(Child::Leaf(Leaf::TextInput(field)));
        self
    }

    pub fn radio_group(mut self, radio: RadioGroup) -> Self {
        self.0
            .children
            .push(Child::Group(Group::radio(radio), Axis::Vertical));
        self
    }

    pub fn switch(mut self, switch: Switch) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Switch(switch)));
        self
    }

    pub fn slider(mut self, slider: Slider) -> Self {
        self.0.children.push(Child::Leaf(Leaf::Slider(slider)));
        self
    }

    /// Add an interactive circular / rotary knob slider.
    pub fn circular_slider(self, slider: super::CircularSlider) -> Self {
        self.slider(slider.into_slider())
    }

    pub fn column(mut self, column: Column) -> Self {
        self.0
            .children
            .push(Child::Group(column.group, Axis::Vertical));
        self
    }

    pub fn row(mut self, row: Row) -> Self {
        self.0.children.push(Child::Group(row.0, Axis::Horizontal));
        self
    }
}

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
    pub(super) fn matches(&self, id: ElementId) -> bool {
        self.geometry.scope == id.scope
            && self.geometry.item == id.item
            && self.lineage == id.lineage
    }
    pub(super) fn key(&self) -> (&'static str, Option<u64>, u64) {
        (self.geometry.scope, self.geometry.item, self.lineage)
    }
}
pub(super) struct Node {
    pub(super) leaf: LeafNode,
    pub(super) group: usize,
    pub(super) column: Option<u16>,
    pub(super) bounds: Rect,
    pub(super) visible: Option<Rect>,
}

impl Node {
    pub(super) fn hit_area(&self) -> Option<Rect> {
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
                let peer_x = super::SliderState::peer_thumb(self.bounds, r, visual);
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
            } else if super::slider::SliderVisual::is_circular(visual) {
                let v = visual.unwrap();
                let dial_box = super::slider::CircularGeom::dial_box_for(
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
                let row_h = super::slider::SliderVisual::row_height(visual);
                if area.bottom() <= self.bounds.bottom().saturating_sub(row_h / 2) {
                    return None;
                }
            }
        }
        Some(area)
    }

    pub(super) fn available(&self) -> bool {
        self.hit_area().is_some() && self.leaf.actionable()
    }
}

pub(super) struct RadioLayout {
    pub(super) caption: usize,
    pub(super) options: Range<usize>,
    pub(super) entry: Option<ElementId>,
}

pub(super) struct GroupNode {
    lineage: u64,
    pub parent: Option<usize>,
    pub owner: Option<usize>,
    pub(super) internal: bool,
    pub(super) vertical_axis: bool,
    pub(super) collection_row: Option<usize>,
    pub(super) is_header: bool,
    pub(super) headers: Vec<ElementId>,
    pub(super) geometry: LayoutGroup,
    pub(super) radio: Option<RadioLayout>,
}

#[derive(Default)]
pub(super) struct Layout {
    // Only the inputs to a flat, stretched column. Geometry stays in committed nodes.
    flat_column: Option<(Rect, i32, i32)>,
    #[cfg(test)]
    pub(super) solve_counts: super::flow::Counts,
    pub(super) nodes: Vec<Node>,
    pub(super) groups: Vec<GroupNode>,
}

impl Layout {
    #[cfg(feature = "text")]
    pub(super) fn previous_node(&mut self, index: usize, id: ElementId) -> Option<&mut Node> {
        if self.nodes.get(index).is_some_and(|n| n.leaf.id == id) {
            return self.nodes.get_mut(index);
        }
        self.nodes.iter_mut().find(|n| n.leaf.id == id)
    }

    /// Nearest enclosing scroll-viewport or root visible clip for floating lenses
    /// that intentionally swell slightly past their immediate compact track padding.
    #[cfg(feature = "text")]
    pub(super) fn floating_clip(&self, mut group: usize) -> Option<Rect> {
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

    pub(super) fn radio_selected(&self, group: usize) -> Option<&'static str> {
        let radio = self.groups[group].radio.as_ref()?;
        let Appearance::RadioCaption { selected } = self.nodes[radio.caption].leaf.appearance
        else {
            return None;
        };
        selected
    }

    pub(super) fn resolve(view: Column, measure: &mut Measure<'_>) -> Self {
        Self::resolve_again(view, measure, None)
    }

    pub(super) fn resolve_again(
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
            scopes: HashSet::new(),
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
                    let state =
                        super::SplitState::constrained(width, position, min, b.size.height as u16);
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

// Declarations are consumed once, in source order. The solver borrows the resolved
// leaves by index, including their text, until final geometry has been installed.
struct Mount<'a> {
    layout: &'a mut Layout,
    plan: &'a mut Plan,
    scopes: HashSet<(&'static str, Option<u64>, u64)>,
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
        let is_table_row = matches!(group.collection_row, Some((_, super::Role::Row, _)));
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
            if role == super::Role::Table {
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
                super::SplitState::constrained(0, position, min, group.flow.height.unwrap());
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
                        if node.leaf.id.role == super::Role::Label {
                            node.leaf.id.role = super::Role::ColumnHeader;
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
