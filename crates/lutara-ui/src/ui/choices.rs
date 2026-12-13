//! Application-owned choice controls and radio-group navigation.
use super::{ElementId, Label, Role, Ui};
use crate::Color;

/// A labelled boolean control. The application owns its on/off value.
pub struct Switch {
    pub(super) label: Label,
    pub(super) on: bool,
    pub(super) disabled: bool,
    pub(super) accent: Option<(Color, Color)>,
}

impl Switch {
    pub fn new(key: &'static str, label: impl Into<String>, on: bool) -> Self {
        Self {
            label: Label::themed(key, label),
            on,
            disabled: false,
            accent: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Override the on-state track fill and thumb colors.
    pub fn accent(mut self, track: Color, thumb: Color) -> Self {
        self.accent = Some((track, thumb));
        self
    }
}

/// A keyed choice within one radio group.
pub struct RadioOption {
    pub(super) label: Label,
    pub(super) disabled: bool,
}

impl RadioOption {
    pub fn new(key: &'static str, label: impl Into<String>) -> Self {
        Self {
            label: Label::themed(key, label),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A labelled, vertical group with one application-owned selection.
/// The scope must be unique among all layout groups in the view.
pub struct RadioGroup {
    pub(super) scope: &'static str,
    pub(super) label: Label,
    pub(super) selected: Option<&'static str>,
    pub(super) options: Vec<RadioOption>,
    pub(super) disabled: bool,
    pub(super) accent: Option<Color>,
}

impl RadioGroup {
    /// Supply the selected option key, or `None` for no selection.
    /// Unavailable keys are retained until the application changes them.
    pub fn new(
        scope: &'static str,
        label: impl Into<String>,
        selected: Option<&'static str>,
    ) -> Self {
        Self {
            scope,
            label: Label::themed(scope, label),
            selected,
            options: Vec::new(),
            disabled: false,
            accent: None,
        }
    }

    pub fn option(mut self, option: RadioOption) -> Self {
        self.options.push(option);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Override the selected indicator color.
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }
}

/// A suggested selection in response to ordinary dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RadioChange {
    pub group: ElementId,
    pub option: ElementId,
}

/// Radio metadata derived from the same layout as input and drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioState {
    Group { selected: Option<&'static str> },
    Option { group: ElementId, selected: bool },
}

impl Ui {
    /// Resolve an on/off change from a freshly dispatched switch activation.
    pub fn switch_change(&self, activation: ElementId) -> Option<bool> {
        self.boolean_change(activation, Role::Switch)
    }

    /// Resolve the previous or next option proposed by dispatch. Apply it in
    /// the application before rebuilding the view to commit the selection.
    pub fn radio_change(&self, activation: ElementId) -> Option<RadioChange> {
        let node = self
            .layout
            .nodes
            .iter()
            .find(|node| node.leaf.id == activation)?;
        if !node.available() || activation.role != Role::RadioOption {
            return None;
        }
        (self.layout.radio_selected(node.group) != Some(activation.key())).then_some(RadioChange {
            group: ElementId::radio_group(activation.scope()).in_item(activation),
            option: activation,
        })
    }

    pub(super) fn choice_activation(&self, id: ElementId) -> Option<ElementId> {
        if id.role == Role::RadioOption && self.radio_change(id).is_none() {
            None
        } else {
            Some(id)
        }
    }

    pub(super) fn move_radio_focus(&mut self, backwards: bool) -> Option<ElementId> {
        let current = self.focus?;
        let group = self
            .layout
            .groups
            .iter()
            .find(|group| group.matches(current))?;
        let radio = group.radio.as_ref()?;
        let mut ids = self.layout.nodes[radio.options.clone()]
            .iter()
            .filter(|node| node.available())
            .map(|node| node.leaf.id);
        let next = if backwards {
            let last = ids.clone().next_back();
            ids.rfind(|id| *id == current)
                .and_then(|_| ids.next_back())
                .or(last)
        } else {
            let first = ids.clone().next();
            ids.find(|id| *id == current)
                .and_then(|_| ids.next())
                .or(first)
        }?;
        if next == current {
            return None;
        }
        self.set_focus(Some(next));
        Some(next)
    }
}
