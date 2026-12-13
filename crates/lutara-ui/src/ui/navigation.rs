//! Shell regions use ordinary layout groups. Selection and disclosure belong to the app.
use super::{
    Button, Column, Key, Label, Overlay, Role, Row, Ui, Width, components::Appearance, layout::Node,
};
use crate::{LabelTone, Rect};

impl Column {
    pub fn shell(scope: &'static str, title: impl Into<String>, bounds: Rect) -> Self {
        Self::new(scope, bounds).region(Role::Application, title)
    }

    pub fn sidebar(
        scope: &'static str,
        label: impl Into<String>,
        current: &str,
        items: impl IntoIterator<Item = Button>,
    ) -> Self {
        items.into_iter().fold(
            Self::nested(scope)
                .region(Role::Sidebar, label)
                .spacing(0, 4),
            |col, button| col.button(button.navigation(Role::NavigationItem, Some(current))),
        )
    }

    /// The trigger's key identifies the proposal. Closed content is never built.
    pub fn collapsible(
        self,
        trigger: Button,
        expanded: bool,
        content: impl FnOnce() -> Column,
    ) -> Self {
        let key = trigger.key();
        let col = self.button(trigger.navigation(Role::Collapsible, expanded.then_some(key)));
        if expanded {
            col.column(content().disclosed())
        } else {
            col
        }
    }
}

/// A single open section, or none. Commit an activated header's key to open it.
pub struct Accordion {
    column: Column,
    open: Option<&'static str>,
}
impl Accordion {
    pub fn new(scope: &'static str, label: impl Into<String>, open: Option<&'static str>) -> Self {
        Self {
            column: Column::nested(scope).region(Role::Accordion, label),
            open,
        }
    }
    pub fn section(mut self, header: Button, content: impl FnOnce() -> Column) -> Self {
        let expanded = self.open == Some(header.key());
        self.column = self.column.collapsible(header, expanded, content);
        self
    }
    pub fn build(self) -> Column {
        self.column
    }
}

impl Row {
    pub fn tabs(
        scope: &'static str,
        label: impl Into<String>,
        current: &str,
        items: impl IntoIterator<Item = Button>,
    ) -> Self {
        items.into_iter().fold(
            Self::new(scope).region(Role::TabList, label).spacing(0, 4),
            |row, b| row.button(b.navigation(Role::Tab, Some(current))),
        )
    }

    pub fn toolbar(scope: &'static str, label: impl Into<String>) -> Self {
        Self::new(scope)
            .region(Role::Toolbar, label)
            .align(super::Align::Center)
            .wrap()
    }

    pub fn menu_bar(
        scope: &'static str,
        label: impl Into<String>,
        menus: impl IntoIterator<Item = Overlay>,
    ) -> Self {
        menus.into_iter().fold(
            Self::new(scope).region(Role::MenuBar, label).wrap(),
            |row, m| {
                assert_eq!(m.spec.role, Role::Dropdown, "menu bar expects dropdowns");
                row.overlay(m).width(Width::Content)
            },
        )
    }

    /// Render ancestors as actionable links and the current page as plain text.
    pub fn breadcrumb(
        scope: &'static str,
        label: impl Into<String>,
        ancestors: impl IntoIterator<Item = Button>,
        page: Label,
    ) -> Self {
        ancestors
            .into_iter()
            .fold(
                Self::new(scope)
                    .region(Role::Breadcrumb, label)
                    .align(super::Align::Center)
                    .wrap(),
                |row, b| {
                    row.button(b.navigation(Role::Link, None))
                        .width(Width::Content)
                },
            )
            .label(page)
            .width(Width::Content)
    }

    pub fn status_bar(scope: &'static str, label: impl Into<String>) -> Self {
        Self::new(scope)
            .region(Role::StatusBar, label)
            .align(super::Align::Center)
    }

    /// Inline, non-modal notification. Remove it when the dismiss button activates.
    pub fn toast(scope: &'static str, message: impl Into<String>, dismiss: Button) -> Self {
        let message = message.into();
        Self::new(scope)
            .region(Role::Toast, "Notification")
            .spacing(8, 8)
            .align(super::Align::Center)
            .label(
                Label::themed("message", message)
                    .tone(LabelTone::Body)
                    .wrap(),
            )
            .width(Width::flex(0))
            .button(dismiss.navigation(Role::DismissButton, None))
            .width(Width::Content)
    }
}

impl Ui {
    pub(super) fn tab_entry(&self, node: &Node) -> bool {
        let mut tabs = self
            .layout
            .nodes
            .iter()
            .filter(|n| n.group == node.group && n.leaf.id.role == Role::Tab && n.available());
        let first = tabs.clone().next();
        let current = tabs.clone().find(|n| Some(n.leaf.id) == self.focus);
        let entry = current
            .or_else(|| tabs.find(|n| matches!(n.leaf.appearance, Appearance::Button(_, true))))
            .or(first);
        entry.is_some_and(|n| n.leaf.id == node.leaf.id)
    }

    // Manual activation lets keyboard users inspect a tab before committing it.
    pub(super) fn navigate(&mut self, key: Key) -> bool {
        if !matches!(
            key,
            Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown | Key::Home | Key::End
        ) {
            return false;
        }
        let Some(id) = self.focus else { return false };
        let Some(node) = self.layout.nodes.iter().find(|n| n.leaf.id == id) else {
            return false;
        };
        let group = node.group;
        let Some(owner) = self.layout.groups[group].owner else {
            return false;
        };
        let role = self.layout.nodes[owner].leaf.id.role;
        let vertical = match role {
            Role::Sidebar | Role::Accordion => true,
            Role::TabList | Role::MenuBar | Role::Breadcrumb | Role::Toolbar => false,
            _ => return false,
        };
        if !matches!(
            id.role,
            Role::Tab
                | Role::Link
                | Role::NavigationItem
                | Role::Button
                | Role::Dropdown
                | Role::Collapsible
        ) || (matches!(key, Key::ArrowUp | Key::ArrowDown) && !vertical)
            || (matches!(key, Key::ArrowLeft | Key::ArrowRight) && vertical)
        {
            return false;
        }
        let mut peers = self
            .layout
            .nodes
            .iter()
            .filter(|n| n.group == group && n.available())
            .map(|n| n.leaf.id);
        let first = peers.clone().next();
        let last = peers.clone().next_back();
        let next = match key {
            Key::Home => first,
            Key::End => last,
            Key::ArrowUp | Key::ArrowLeft => peers
                .rfind(|p| *p == id)
                .and_then(|_| peers.next_back())
                .or(last),
            _ => peers
                .find(|p| *p == id)
                .and_then(|_| peers.next())
                .or(first),
        };
        self.set_focus(next);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Input, KeyState};
    fn tabs(current: &str) -> Column {
        Column::shell("app", "Editor", Rect::new(0, 0, 500, 320))
            .row(Row::tabs(
                "views",
                "Views",
                current,
                [
                    Button::themed("one", "One"),
                    Button::themed("two", "Two").disabled(true),
                    Button::themed("three", "Three"),
                ],
            ))
            .row(Row::toast(
                "notice",
                "Saved",
                Button::themed("close", "Dismiss"),
            ))
    }
    #[test]
    fn manual_tabs_use_one_stop_skip_disabled_and_reject_old_targets() {
        let mut ui = Ui::default();
        ui.set_view(tabs("one"));
        let stale = ui.semantics().find(|n| n.id.key() == "one").unwrap().target;
        assert_eq!(
            ui.export_hierarchy().roots[0].children[0].role,
            Role::TabList
        );
        ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
        ui.dispatch(Input::Key(Key::ArrowRight, KeyState::Down));
        assert_eq!(ui.focus.unwrap().key(), "three");
        ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
        assert_eq!(
            ui.dispatch(Input::Key(Key::Enter, KeyState::Up))
                .unwrap()
                .key(),
            "three"
        );
        assert_eq!(
            ui.semantics()
                .find(|n| n.selected == Some(true))
                .unwrap()
                .id
                .key(),
            "one"
        );
        ui.set_view(tabs("three"));
        assert_eq!(ui.perform(stale, Action::Activate), None);
        ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
        assert_eq!(ui.focus.unwrap().role, Role::DismissButton);
    }
    #[test]
    fn disclosures_only_mount_the_committed_section() {
        let mut ui = Ui::default();
        let view = |open| {
            Column::new("root", Rect::new(0, 0, 300, 300)).column(
                Accordion::new("help", "Help", open)
                    .section(Button::themed("keys", "Keys"), || {
                        Column::nested("keys-body").button(Button::themed("try", "Try"))
                    })
                    .section(Button::themed("about", "About"), || panic!("closed body"))
                    .build(),
            )
        };
        ui.set_view(view(Some("keys")));
        let target = ui.semantics().find(|n| n.id.key() == "try").unwrap().target;
        let header = ui.semantics().find(|n| n.id.key() == "keys").unwrap().id;
        assert_eq!(ui.children(Some(header)).next().unwrap().target, target);
        ui.perform(target, Action::Focus);
        ui.set_view(view(None));
        assert!(ui.focus.is_none());
        assert!(
            ui.semantics()
                .all(|n| n.id.key() != "try" && n.expanded != Some(true))
        );
        assert!(ui.perform(target, Action::Activate).is_none());
    }
}
