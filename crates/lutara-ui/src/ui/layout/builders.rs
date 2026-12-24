use super::*;

/// Stack children vertically with full available width.
pub struct Column {
    pub(super) group: Group,
    pub(super) bounds: Option<Rect>,
}

impl Column {
    pub(in crate::ui) fn disclosed(mut self) -> Self {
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

    pub(in crate::ui) fn with_bounds(mut self, bounds: Rect) -> Self {
        self.bounds = Some(bounds);
        self
    }

    pub(in crate::ui) fn inherit_theme(mut self, theme: Theme) -> Self {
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
    pub fn circular_slider(self, slider: crate::ui::CircularSlider) -> Self {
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
pub struct Row(pub(super) Group);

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

    pub(in crate::ui) fn mark_header(&mut self) {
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
        if !crate::ui::forms::valid_draft(&draft) {
            return None;
        }
        for child in &mut self.0.children {
            if let Child::Leaf(leaf) = child
                && leaf.key() == key
                && let Leaf::TextInput(field) = leaf
                && matches!(field.field.kind, crate::ui::forms::Kind::Number { .. })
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
    pub fn circular_slider(self, slider: crate::ui::CircularSlider) -> Self {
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
pub struct Stack(pub(super) Group);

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
    pub fn circular_slider(self, slider: crate::ui::CircularSlider) -> Self {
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
pub struct CustomLayout(pub(super) Group);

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
    pub fn circular_slider(self, slider: crate::ui::CircularSlider) -> Self {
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
