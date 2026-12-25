//! Stacked transient surfaces: menus, oversized scrollable menus, rich popovers and dialogs.
use super::{
    Column, ElementId, Input, Key, KeyState, Label, Role, Ui,
    components::{Appearance, Leaf},
    layout::{Layout, Node},
};
use crate::Rect;
use crate::core::{RectExt, TextStyleExt};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

#[derive(Clone)]
pub struct MenuItem {
    pub(super) key: u64,
    pub(super) text: String,
    disabled: bool,
    children: Option<Arc<Vec<MenuItem>>>,
}

impl MenuItem {
    pub fn new(key: u64, text: impl Into<String>) -> Self {
        Self {
            key,
            text: text.into(),
            disabled: false,
            children: None,
        }
    }
    /// Build a branch for a dropdown or context menu. Keys must be unique among
    /// siblings. A leaf key identifies an application command.
    ///
    /// Panics for an empty branch, duplicate child keys or more than four branch levels.
    pub fn submenu(key: u64, text: impl Into<String>, children: Vec<MenuItem>) -> Self {
        fn within_depth(items: &[MenuItem], remaining: usize) -> bool {
            items.iter().all(|item| {
                item.children
                    .as_deref()
                    .is_none_or(|next| remaining > 0 && within_depth(next, remaining - 1))
            })
        }
        assert!(!children.is_empty(), "empty submenu");
        assert!(
            within_depth(&children, 3),
            "submenu exceeds four branch levels"
        );
        let mut keys = std::collections::HashSet::with_capacity(children.len());
        assert!(
            children.iter().all(|item| keys.insert(item.key)),
            "duplicate submenu option key"
        );
        Self {
            children: Some(Arc::new(children)),
            ..Self::new(key, text)
        }
    }
    /// Borrow the visible label text of this menu item.
    pub fn text_ref(&self) -> &str {
        &self.text
    }
    /// Replace the visible label text of this menu item.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub struct Overlay {
    pub(super) label: Label,
    pub(super) spec: Spec,
    pub(super) disabled: bool,
}

#[derive(Clone, Copy, Default)]
#[cfg_attr(
    not(feature = "text"),
    allow(
        dead_code,
        reason = "overlay surface paint overrides are consumed only by render profiles"
    )
)]
pub(super) struct OverlaySurface {
    pub fill: Option<crate::Color>,
    pub border: Option<crate::Color>,
    pub border_width: Option<u8>,
    pub radius: Option<u8>,
    pub shadow: Option<u8>,
    pub shadow_color: Option<crate::Color>,
    pub shadow_offset: Option<(i8, i8)>,
    pub blur: Option<crate::BackdropBlur>,
    pub glass: Option<crate::LiquidGlass>,
}

pub(super) struct Spec {
    pub role: Role,
    pub selected: Option<u64>,
    pub items: Arc<Vec<MenuItem>>,
    body: Option<String>,
    content: Option<Box<dyn Fn() -> Column>>,
    pub surface: OverlaySurface,
    pub hide_chevron: bool,
    pub min_width: Option<u16>,
}

impl Overlay {
    fn new(key: &'static str, label: impl Into<String>, role: Role) -> Self {
        Self {
            label: Label::themed(key, label),
            spec: Spec {
                role,
                selected: None,
                items: Arc::new(Vec::new()),
                body: None,
                content: None,
                surface: OverlaySurface::default(),
                hide_chevron: false,
                min_width: None,
            },
            disabled: false,
        }
    }
    pub fn select(key: &'static str, label: impl Into<String>, selected: Option<u64>) -> Self {
        let mut trigger = Self::new(key, label, Role::Select);
        trigger.spec.selected = selected;
        trigger
    }
    pub fn dropdown(key: &'static str, label: impl Into<String>) -> Self {
        Self::new(key, label, Role::Dropdown)
    }
    pub fn context_menu(key: &'static str, label: impl Into<String>) -> Self {
        Self::new(key, label, Role::ContextMenu)
    }
    pub fn tooltip(key: &'static str, label: impl Into<String>, hint: impl Into<String>) -> Self {
        let mut trigger = Self::new(key, label, Role::Tooltip);
        trigger.spec.body = Some(hint.into());
        trigger
    }
    pub fn popover(key: &'static str, label: impl Into<String>, body: impl Into<String>) -> Self {
        let mut trigger = Self::new(key, label, Role::Popover);
        trigger.spec.body = Some(body.into());
        trigger
    }
    pub fn dialog(key: &'static str, label: impl Into<String>, prompt: impl Into<String>) -> Self {
        let mut trigger = Self::new(key, label, Role::Dialog);
        trigger.spec.body = Some(prompt.into());
        trigger
    }
    /// Attach lazily constructed rich component content to a Popover or Dialog.
    /// Content is resolved with the shared layout solver only while the overlay is open.
    pub fn content(mut self, build: impl Fn() -> Column + 'static) -> Self {
        assert!(
            matches!(self.spec.role, Role::Popover | Role::Dialog),
            "rich content is supported on Popover and Dialog overlays"
        );
        self.spec.content = Some(Box::new(build));
        self
    }
    pub fn option(mut self, item: MenuItem) -> Self {
        assert!(
            self.spec.role != Role::Tooltip,
            "tooltips are noninteractive"
        );
        assert!(
            !self.spec.items.iter().any(|i| i.key == item.key),
            "duplicate option key"
        );
        assert!(
            item.children.is_none() || matches!(self.spec.role, Role::Dropdown | Role::ContextMenu),
            "submenu branches require a dropdown or context menu"
        );
        Arc::make_mut(&mut self.spec.items).push(item);
        self
    }
    /// Replace the trigger label text on this overlay at any time.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = self.label.text(label);
        self
    }
    /// Override the trigger text style (font, size, color, weight) on this overlay.
    pub fn text_style(mut self, style: crate::TextStyle) -> Self {
        self.label = self.label.text_style(style);
        self
    }
    /// Replace the body / prompt / hint text on this overlay.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.spec.body = Some(body.into());
        self
    }
    /// Override the open overlay panel background fill color.
    pub fn fill(mut self, color: crate::Color) -> Self {
        self.spec.surface.fill = Some(color);
        self
    }
    /// Override the open overlay panel border color (also applies over `backdrop` / `liquid_glass`).
    pub fn border(mut self, color: crate::Color) -> Self {
        self.spec.surface.border = Some(color);
        self
    }
    /// Override the open overlay panel border width in logical pixels (`1..=6`).
    pub fn border_width(mut self, pixels: u8) -> Self {
        self.spec.surface.border_width = Some(pixels.clamp(1, 6));
        self
    }
    /// Override the open overlay panel corner radius in logical pixels.
    pub fn radius(mut self, pixels: u8) -> Self {
        self.spec.surface.radius = Some(pixels);
        self
    }
    /// Override the open overlay drop-shadow softness (`0` disables, `1..=32` logical pixels).
    pub fn shadow(mut self, pixels: u8) -> Self {
        self.spec.surface.shadow = Some(pixels.min(32));
        self
    }
    /// Override the open overlay drop-shadow RGBA tint color.
    pub fn shadow_color(mut self, color: crate::Color) -> Self {
        self.spec.surface.shadow_color = Some(color);
        self
    }
    /// Override the open overlay drop-shadow `(dx, dy)` offset in logical pixels (`-32..=32`).
    pub fn shadow_offset(mut self, dx: i8, dy: i8) -> Self {
        self.spec.surface.shadow_offset = Some((dx.clamp(-32, 32), dy.clamp(-32, 32)));
        self
    }
    /// Render the open overlay panel with a plain frosted [`crate::BackdropBlur`] surface.
    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.spec.surface.blur = Some(blur);
        self.spec.surface.glass = None;
        self
    }
    /// Render the open overlay panel (menu, popover, select, dialog, drawer, sheet)
    /// as a real optical [`crate::LiquidGlass`] surface.
    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.spec.surface.glass = Some(glass);
        self.spec.surface.blur = None;
        self
    }
    /// Suppress the trailing dropdown chevron indicator on `Select` or `Dropdown` triggers.
    pub fn hide_chevron(mut self, hide: bool) -> Self {
        self.spec.hide_chevron = hide;
        self
    }
    /// Set a minimum popup width in logical pixels when the overlay opens.
    pub fn min_width(mut self, width: u16) -> Self {
        self.spec.min_width = Some(width);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Spec {
    pub fn fits(&self, step: i32, viewport: Rect) -> bool {
        let has_payload = self.body.is_some() || !self.items.is_empty() || self.content.is_some();
        let vw = viewport.right().saturating_sub(viewport.left());
        let vh = viewport.bottom().saturating_sub(viewport.top());
        if !has_payload || vw < 24 {
            return false;
        }
        // Menus with multiple options can scroll when taller than the viewport, as long
        // as at least two rows (or one row for single-row surfaces) fit inside the panel.
        if !self.items.is_empty() && self.content.is_none() && self.body.is_none() {
            let min_rows = self.items.len().min(2) as i32;
            vh >= step.saturating_mul(min_rows).saturating_add(10)
        } else {
            vh >= step.saturating_add(10)
        }
    }

    pub fn height(&self, step: i32) -> i32 {
        let rows = self.items.len() + usize::from(self.body.is_some());
        step.saturating_mul(rows as i32).saturating_add(10)
    }

    pub fn current(&self) -> Option<&MenuItem> {
        self.items.iter().find(|i| Some(i.key) == self.selected)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Open {
    pub owner: ElementId,
    pub first: usize,
    pub first_group: usize,
    pub panel: Rect,
    pub anchor: Option<(i32, i32)>,
    pub scroll: i32,
    pub max_scroll: i32,
    pub step: i32,
    pub items_first: usize,
    pub rich: bool,
    #[cfg_attr(
        not(feature = "text"),
        allow(
            dead_code,
            reason = "overlay surface paint overrides are consumed only by render profiles"
        )
    )]
    pub surface: OverlaySurface,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuChange {
    pub owner: ElementId,
    pub key: u64,
}

impl Ui {
    /// Proposed selection or command from the most recent dispatch.
    pub fn menu_change(&self, id: ElementId) -> Option<MenuChange> {
        self.command.filter(|c| c.owner == id)
    }

    pub(super) fn top_overlay(&self) -> Option<Open> {
        self.open.last().copied()
    }

    pub(super) fn blocking_overlay(&self) -> Option<Open> {
        self.open
            .iter()
            .rev()
            .find(|o| o.owner.role != Role::Tooltip)
            .copied()
    }

    pub(super) fn overlay_at(&self, node_index: usize) -> Option<Open> {
        self.open
            .iter()
            .rev()
            .find(|o| node_index >= o.first)
            .copied()
    }

    pub(super) fn close_top(&mut self) {
        let Some(open) = self.open.pop() else { return };
        let exit_theme = self
            .layout
            .nodes
            .get(open.first)
            .or_else(|| self.layout.nodes.first())
            .map(|n| n.leaf.theme);
        let exit_view = self.layout.groups[0].geometry.visible_bounds;
        self.advance_semantic_revision();
        self.layout.nodes.truncate(open.first);
        self.layout.groups.truncate(open.first_group);
        self.pointer = None;
        self.pressed_key = None;
        if let Some(theme) = exit_theme {
            self.overlay_exited(
                open.owner.role,
                open.panel,
                exit_view,
                open.surface,
                theme.overlay_radius,
                theme.colors,
            );
        }
        if open.owner.role != Role::Tooltip {
            let restore = self
                .layout
                .nodes
                .iter()
                .any(|n| n.leaf.id == open.owner && n.available())
                .then_some(open.owner);
            self.set_focus(restore);
        } else if self.motion.tooltip_grace_ms > 0 {
            self.motion.tooltip_warm_until = Some(
                self.motion
                    .clock_ms
                    .saturating_add(u64::from(self.motion.tooltip_grace_ms)),
            );
        }
        self.hover = self.cursor.and_then(|(x, y)| self.hit(x, y));
        self.invalidate();
    }

    pub(super) fn apply_menu_scroll(&mut self, stack_idx: usize, new_scroll: i32) {
        let open = self.open[stack_idx];
        let clamped = new_scroll.clamp(0, open.max_scroll);
        if clamped == open.scroll {
            return;
        }
        let delta = clamped - open.scroll;
        self.open[stack_idx].scroll = clamped;
        let inner = open.panel.inset(5);
        let end = self
            .open
            .get(stack_idx + 1)
            .map_or(self.layout.nodes.len(), |next| next.first);
        for node in &mut self.layout.nodes[open.items_first..end] {
            node.bounds.set_top(node.bounds.top() - delta);
            node.bounds.set_bottom(node.bounds.bottom() - delta);
            node.visible = inner.intersect(node.bounds);
        }
        self.hover = self.cursor.and_then(|(x, y)| self.hit(x, y));
        self.invalidate();
    }

    fn reveal_menu_item(&mut self, stack_idx: usize, node_idx: usize) {
        let open = self.open[stack_idx];
        if open.max_scroll == 0 {
            return;
        }
        let inner = open.panel.inset(5);
        let b = self.layout.nodes[node_idx].bounds;
        let delta = if b.top() < inner.top() {
            b.top() - inner.top()
        } else if b.bottom() > inner.bottom() {
            b.bottom() - inner.bottom()
        } else {
            0
        };
        if delta != 0 {
            self.apply_menu_scroll(stack_idx, open.scroll + delta);
        }
    }

    pub(super) fn show(
        &mut self,
        owner: ElementId,
        anchor: Option<(i32, i32)>,
        preferred_option: Option<u64>,
    ) {
        let Some(stack_idx) = self.mount_overlay(owner, anchor, 0) else {
            return;
        };
        self.overlay_entered(owner);
        self.advance_semantic_revision();
        if owner.role != Role::Tooltip {
            let focus = self.default_overlay_focus(stack_idx, preferred_option);
            self.set_focus(Some(focus));
        }
        self.hover = self.cursor.and_then(|(x, y)| self.hit(x, y));
        self.invalidate();
    }

    pub(super) fn reopen(&mut self, prev: Open) -> bool {
        self.mount_overlay(prev.owner, prev.anchor, prev.scroll)
            .is_some()
    }

    pub(super) fn default_overlay_focus(
        &mut self,
        stack_idx: usize,
        preferred_option: Option<u64>,
    ) -> ElementId {
        let open = self.open[stack_idx];
        let end = self
            .open
            .get(stack_idx + 1)
            .map_or(self.layout.nodes.len(), |next| next.first);
        let selected_key = self
            .layout
            .nodes
            .iter()
            .find(|n| n.leaf.id == open.owner)
            .and_then(|n| match &n.leaf.appearance {
                Appearance::Overlay(spec) => spec.selected,
                _ => None,
            });
        let target_opt = preferred_option.or(selected_key);
        if let Some(rel) = self.layout.nodes[open.items_first..end]
            .iter()
            .position(|n| !n.leaf.disabled && n.leaf.id.option == target_opt)
        {
            let idx = open.items_first + rel;
            self.reveal_menu_item(stack_idx, idx);
            return self.layout.nodes[idx].leaf.id;
        }
        if let Some(rel) = self.layout.nodes[open.first..end]
            .iter()
            .position(|n| n.available())
        {
            return self.layout.nodes[open.first + rel].leaf.id;
        }
        if let Some(rel) = self.layout.nodes[open.items_first..end]
            .iter()
            .position(|n| !n.leaf.disabled)
        {
            let idx = open.items_first + rel;
            self.reveal_menu_item(stack_idx, idx);
            return self.layout.nodes[idx].leaf.id;
        }
        open.owner
    }

    fn mount_overlay(
        &mut self,
        owner: ElementId,
        anchor: Option<(i32, i32)>,
        initial_scroll: i32,
    ) -> Option<usize> {
        // Already open on stack: ignore duplicate open.
        if self.open.iter().any(|o| o.owner == owner) {
            return None;
        }
        // Close any top Tooltip before opening another overlay.
        if self
            .open
            .last()
            .is_some_and(|o| o.owner.role == Role::Tooltip)
        {
            self.close_top();
        }
        let owner_idx = self
            .layout
            .nodes
            .iter()
            .position(|n| n.leaf.id == owner && n.available())?;
        // Only allow nesting when the trigger belongs to the current top overlay (or no overlay is open).
        if let Some(top) = self.open.last()
            && owner_idx < top.first
        {
            return None;
        }
        let view = self.layout.groups[0].geometry.visible_bounds?;
        let n = &self.layout.nodes[owner_idx];
        let a = n.visible.unwrap();
        let owner_group = n.group;
        let owner_theme = n.leaf.theme;
        let step = n.leaf.text_style.line_height() + 12;
        let Appearance::Overlay(spec) = &n.leaf.appearance else {
            return None;
        };
        if !spec.fits(step, view) {
            return None;
        }
        let view_w = view.right().saturating_sub(view.left());
        let view_h = view.bottom().saturating_sub(view.top());
        let has_rich = spec.content.is_some();
        let dialog = owner.role == Role::Dialog;
        let min_w = spec.min_width.map_or_else(
            || {
                if dialog {
                    360
                } else if has_rich {
                    260
                } else {
                    210
                }
            },
            i32::from,
        );
        let branch = owner.role == Role::MenuItem;
        let anchor_width = if branch { 0 } else { a.right() - a.left() };
        let w = anchor_width.max(min_w).min(view_w);

        // Lazily resolve rich content using the shared private Taffy solver only when open.
        let mut rich_layout = None;
        let mut rich_h = 0i32;
        if let Some(build) = &spec.content {
            let max_rich_h = view_h
                .saturating_sub(spec.height(step).saturating_add(16))
                .max(step);
            let inner_w = w.saturating_sub(16).max(16);
            let col = build()
                .inherit_theme(owner_theme)
                .with_bounds(Rect::new(0, 0, inner_w, max_rich_h));
            let sub = Layout::resolve(col, &mut Self::estimate_measure);
            let content_bottom = sub
                .nodes
                .iter()
                .map(|nd| nd.bounds.bottom())
                .chain(
                    sub.groups
                        .iter()
                        .skip(1)
                        .map(|g| g.geometry.layout_bounds.bottom()),
                )
                .max()
                .unwrap_or(0);
            rich_h = content_bottom.clamp(0, max_rich_h);
            rich_layout = Some(sub);
        }

        let body_rows = usize::from(spec.body.is_some());
        let item_rows = spec.items.len();
        // Preserve source and focus order. Pair short actions only when both fit.
        let paired = dialog
            && item_rows == 2
            && w >= 320
            && spec.items.iter().all(|item| {
                Self::estimate_measure(&item.text, n.leaf.text_style, None).0 <= (w - 56) / 2
            });
        let rows_h = step.saturating_mul((body_rows + if paired { 1 } else { item_rows }) as i32);
        let rich_pad = if rich_layout.is_some() && rich_h > 0 {
            rich_h.saturating_add(8)
        } else {
            0
        };
        let pad = if dialog && view_h >= rows_h.saturating_add(rich_pad).saturating_add(48) {
            16
        } else {
            5
        };
        let gap = if pad == 16 { 16 } else { 0 };
        let full_h = rows_h
            .saturating_add(rich_pad)
            .saturating_add(2 * pad + gap);
        let (ax, below) = anchor.unwrap_or((a.left(), a.bottom().saturating_add(4)));
        let above = anchor.map_or(a.top().saturating_sub(4), |(_, py)| py);
        let space_below = view.bottom().saturating_sub(below).max(0);
        let space_above = above.saturating_sub(view.top()).max(0);
        let best_anchor_h = space_below.max(space_above).min(view_h);
        let max_h = if !branch
            && !has_rich
            && body_rows == 0
            && owner.role != Role::Dialog
            && full_h > best_anchor_h
            && best_anchor_h >= step.saturating_mul(3).saturating_add(10)
        {
            best_anchor_h
        } else {
            view_h
        };
        let h = full_h.min(max_h);
        let max_scroll = if !has_rich && body_rows == 0 {
            full_h.saturating_sub(h).max(0)
        } else {
            0
        };
        let scroll = initial_scroll.clamp(0, max_scroll);
        let scroll_gutter = if max_scroll > 0 { 10 } else { 0 };

        let (x, y) = if owner.role == Role::Dialog {
            (
                view.left() + (view_w - w) / 2,
                view.top() + (view_h - h) / 2,
            )
        } else if branch {
            let parent = self.open.last()?.panel;
            let right = parent.right();
            let left = parent.left().saturating_sub(w);
            let px = if right.saturating_add(w) <= view.right() {
                right
            } else if left >= view.left() {
                left
            } else if view.right().saturating_sub(right)
                >= parent.left().saturating_sub(view.left())
            {
                right
            } else {
                left
            };
            (
                px.clamp(view.left(), view.right().saturating_sub(w)),
                a.top()
                    .saturating_sub(pad)
                    .clamp(view.top(), view.bottom().saturating_sub(h)),
            )
        } else {
            let py = if below >= view.top() && space_below >= h {
                below
            } else if space_above >= h {
                above.saturating_sub(h)
            } else if space_below >= space_above {
                below.clamp(view.top(), view.bottom().saturating_sub(h))
            } else {
                above
                    .saturating_sub(h)
                    .clamp(view.top(), view.bottom().saturating_sub(h))
            };
            (ax.clamp(view.left(), view.right().saturating_sub(w)), py)
        };
        let panel = Rect::new(x, y, w, h);
        let inner = panel.inset(5);

        // Extract immutable description/item specs before mutating self.layout.
        let body_text = spec.body.clone();
        let selected_key = spec.selected;
        let surface = spec.surface;
        let items = Arc::clone(&spec.items);

        let first = self.layout.nodes.len();
        let first_group = self.layout.groups.len();
        let mut cursor_y = y + pad;

        // 1. Optional description/prompt header line.
        if let Some(body) = body_text {
            let mut leaf =
                Leaf::Label(Label::themed(owner.key, body)).resolve(owner.scope, owner_theme);
            leaf.id = ElementId {
                role: Role::Description,
                option: None,
                ..owner
            };
            leaf.disabled = true;
            leaf.appearance = Appearance::Entry(false);
            if dialog
                && pad == 16
                && Self::estimate_measure(
                    &leaf.text,
                    crate::TextStyle::new(
                        owner_theme.typography.subheading,
                        owner_theme.colors.foreground,
                    ),
                    None,
                )
                .0 <= w - 2 * pad - 12
            {
                leaf.text_style.size = owner_theme
                    .typography
                    .subheading
                    .min(owner_theme.typography.body.saturating_add(4));
            }
            let bounds = Rect::new(x + pad, cursor_y, w - 2 * pad, step + gap / 2);
            self.layout.nodes.push(Node {
                leaf,
                bounds,
                visible: inner.intersect(bounds),
                group: owner_group,
                column: None,
            });
            cursor_y += step + gap;
        }

        // 2. Optional lazily resolved rich content (rebased into self.layout).
        if let Some(mut sub) = rich_layout {
            let dx = x + 8;
            let dy = cursor_y + 2;
            let rich_clip = Rect::new(dx, dy, (w - 16).max(0), rich_h.max(0)).intersect(inner);
            let node_base = self.layout.nodes.len();
            for (gi, g) in sub.groups.iter_mut().enumerate() {
                g.parent = g.parent.map(|p| p + first_group).or(Some(owner_group));
                if let Some(o) = &mut g.owner {
                    *o += node_base;
                } else if gi == 0 {
                    g.owner = Some(owner_idx);
                }
                if let Some(r) = &mut g.radio {
                    r.caption += node_base;
                    r.options = (r.options.start + node_base)..(r.options.end + node_base);
                }
                g.geometry.layout_bounds = offset_rect(g.geometry.layout_bounds, dx, dy);
                g.geometry.visible_bounds = g
                    .geometry
                    .visible_bounds
                    .map(|r| offset_rect(r, dx, dy))
                    .and_then(|r| rich_clip.and_then(|c| c.intersect(r)));
            }
            for nd in &mut sub.nodes {
                nd.group += first_group;
                if let Appearance::Visual(super::visual::Visual::Card { ancestor, .. }) =
                    &mut nd.leaf.appearance
                {
                    *ancestor = ancestor
                        .map(|r| offset_rect(r, dx, dy))
                        .and_then(|r| rich_clip?.intersect(r));
                }
                nd.bounds = offset_rect(nd.bounds, dx, dy);
                nd.visible = nd
                    .visible
                    .map(|r| offset_rect(r, dx, dy))
                    .and_then(|r| rich_clip.and_then(|c| c.intersect(r)));
            }
            self.layout.groups.extend(sub.groups);
            self.layout.nodes.extend(sub.nodes);
            cursor_y += rich_pad;
        }

        // 3. Menu / dialog option entries (with scroll shift for oversized menus).
        let items_first = self.layout.nodes.len();
        let entry_w = (w - 2 * pad - scroll_gutter).max(12);
        let lineage = if branch {
            let mut hash = DefaultHasher::new();
            (owner.lineage, owner.option).hash(&mut hash);
            hash.finish().max(1)
        } else {
            owner.lineage
        };
        for (i, item) in items.iter().enumerate() {
            let key = item.key;
            let mut leaf =
                Leaf::Label(Label::themed(owner.key, &item.text)).resolve(owner.scope, owner_theme);
            leaf.id = ElementId {
                role: Role::MenuItem,
                option: Some(key),
                lineage,
                ..owner
            };
            leaf.disabled = item.disabled;
            leaf.appearance = if let Some(children) = &item.children {
                Appearance::Overlay(Spec {
                    role: Role::MenuItem,
                    selected: None,
                    items: Arc::clone(children),
                    body: None,
                    content: None,
                    surface,
                    hide_chevron: false,
                    min_width: None,
                })
            } else {
                Appearance::Entry(Some(key) == selected_key)
            };
            let bounds = if paired {
                let width = (entry_w - 8) / 2;
                Rect::new(x + pad + i as i32 * (width + 8), cursor_y, width, step)
            } else {
                Rect::new(x + pad, cursor_y + i as i32 * step - scroll, entry_w, step)
            };
            self.layout.nodes.push(Node {
                leaf,
                bounds,
                visible: inner.intersect(bounds),
                group: owner_group,
                column: None,
            });
        }

        let open = Open {
            owner,
            first,
            first_group,
            panel,
            anchor,
            scroll,
            max_scroll,
            step,
            items_first,
            rich: has_rich,
            surface,
        };
        let stack_idx = self.open.len();
        self.open.push(open);
        Some(stack_idx)
    }

    pub(super) fn activate(&mut self, id: ElementId) -> Option<ElementId> {
        if id.role == Role::MenuItem && self.open_focused_branch(id) {
            return None;
        }
        if let Some(open) = self.top_overlay()
            && let Some(key) = id.option
            && self.layout.nodes[open.items_first..]
                .iter()
                .any(|n| n.leaf.id == id)
        {
            let owner = self.dismiss_menu_chain()?;
            if self.layout.nodes.iter().any(|n| {
                n.leaf.id == owner
                    && matches!(&n.leaf.appearance, Appearance::Overlay(spec) if spec.selected == Some(key))
            }) {
                return None;
            }
            self.command = Some(MenuChange { owner, key });
            return Some(owner);
        }
        if self
            .layout
            .nodes
            .iter()
            .any(|n| n.leaf.id == id && matches!(n.leaf.appearance, Appearance::Overlay(_)))
        {
            self.show(id, None, None);
            return None;
        }
        self.choice_activation(id)
    }

    fn dismiss_menu_chain(&mut self) -> Option<ElementId> {
        while self.top_overlay()?.owner.role == Role::MenuItem {
            self.close_top();
        }
        let owner = self.top_overlay()?.owner;
        self.close_top();
        Some(owner)
    }

    fn open_focused_branch(&mut self, id: ElementId) -> bool {
        let Some(open) = self.top_overlay() else {
            return false;
        };
        if id.role != Role::MenuItem
            || !self.layout.nodes[open.items_first..].iter().any(|node| {
                node.leaf.id == id && matches!(&node.leaf.appearance, Appearance::Overlay(_))
            })
        {
            return false;
        }
        self.show(id, None, None);
        true
    }

    pub(super) fn tooltip(&mut self, input: Input<'_>) {
        if !matches!(input, Input::PointerMove { .. }) {
            self.motion.tooltip = None;
        } else if self
            .motion
            .tooltip
            .is_some_and(|(id, _)| Some(id) != self.hover)
        {
            self.motion.tooltip = None;
        }
        if !matches!(
            input,
            Input::PointerMove { .. }
                | Input::PointerLeave
                | Input::Key(Key::Tab | Key::BackTab, _)
        ) {
            return;
        }
        let target = if matches!(input, Input::Key(..)) {
            self.focus
        } else {
            self.hover
        }
        .filter(|id| id.role == Role::Tooltip);
        if let Some(open) = self.top_overlay() {
            if open.owner.role != Role::Tooltip || target == Some(open.owner) {
                return;
            }
            self.close_top();
        }
        if let Some(id) = target {
            let warm = self.motion.tooltip_grace_ms > 0
                && self
                    .motion
                    .tooltip_warm_until
                    .is_some_and(|until| self.motion.clock_ms < until);
            if self.motion.tooltip_ms != 0 && !warm && matches!(input, Input::PointerMove { .. }) {
                self.motion
                    .tooltip
                    .get_or_insert((id, u64::from(self.motion.tooltip_ms)));
            } else {
                self.show(id, None, None);
            }
        }
    }

    /// Return true to consume the event before background dispatch.
    pub(super) fn intercept(&mut self, input: Input<'_>) -> bool {
        let Some(open) = self.top_overlay() else {
            return false;
        };
        let stack_idx = self.open.len() - 1;
        let modal = open.owner.role == Role::Dialog;
        if matches!(input, Input::Cancel) {
            while !self.open.is_empty() {
                self.close_top();
            }
            return false;
        }
        if matches!(input, Input::Key(Key::Escape, KeyState::Down)) {
            if self.focus.is_some_and(|id| id.editing()) && !self.editor.preedit.is_empty() {
                return false;
            }
            self.close_top();
            return true;
        }
        if open.owner.role == Role::Tooltip {
            if matches!(
                input,
                Input::PointerDown { .. }
                    | Input::Touch {
                        phase: super::TouchPhase::Start,
                        ..
                    }
                    | Input::Pen {
                        phase: super::PenPhase::Down,
                        ..
                    }
                    | Input::MouseButton { pressed: true, .. }
                    | Input::Key(Key::Tab | Key::BackTab, KeyState::Down)
            ) {
                self.close_top();
            }
            return false;
        }
        match input {
            Input::PointerDown { x, y } => {
                if !open.panel.contains(x, y) {
                    if !modal {
                        self.close_top();
                        // Dismiss additional stacked non-modal overlays if click is outside them too.
                        while let Some(next) = self.top_overlay() {
                            if next.owner.role == Role::Dialog || next.panel.contains(x, y) {
                                break;
                            }
                            self.close_top();
                        }
                    }
                    return open.owner.role != Role::MenuItem
                        || !self
                            .top_overlay()
                            .is_some_and(|parent| parent.panel.contains(x, y));
                }
                if open.rich {
                    return false;
                }
                self.hit(x, y).is_none()
            }
            Input::Wheel { x, y, delta } => {
                if open.max_scroll > 0 && open.panel.contains(x, y) {
                    self.apply_menu_scroll(stack_idx, open.scroll.saturating_add(delta));
                }
                if open.rich && open.panel.contains(x, y) {
                    return false;
                }
                true
            }
            Input::Pan {
                x,
                y,
                dy,
                phase: super::TouchPhase::Move,
                ..
            } => {
                if open.max_scroll > 0 && open.panel.contains(x, y) && dy != 0 {
                    self.apply_menu_scroll(stack_idx, open.scroll.saturating_add(-dy));
                }
                if open.rich && open.panel.contains(x, y) {
                    return false;
                }
                true
            }
            Input::Context { .. } => true,
            Input::Key(key, KeyState::Down | KeyState::Repeat) => {
                if key == Key::ArrowLeft && open.owner.role == Role::MenuItem {
                    self.close_top();
                    return true;
                }
                if key == Key::ArrowRight
                    && self.focus.is_some_and(|id| self.open_focused_branch(id))
                {
                    return true;
                }
                if open.rich {
                    if matches!(key, Key::Tab | Key::BackTab) {
                        if !modal {
                            // Cycle inside rich popover, or Tab past its controls cleanly.
                            let ids: Vec<_> = self.layout.nodes[open.first..]
                                .iter()
                                .filter(|n| n.available())
                                .map(|n| n.leaf.id)
                                .collect();
                            if ids.is_empty() {
                                self.close_top();
                                return false;
                            }
                            let pos = self.focus.and_then(|f| ids.iter().position(|&id| id == f));
                            let next = if key == Key::Tab {
                                pos.and_then(|i| ids.get(i + 1).copied())
                            } else {
                                pos.and_then(|i| i.checked_sub(1).map(|j| ids[j]))
                            };
                            if let Some(target) = next {
                                self.set_focus(Some(target));
                                return true;
                            }
                            self.close_top();
                            return false;
                        }
                        // Modal Dialog focus trap across rich content + dialog option buttons.
                        let ids: Vec<_> = self.layout.nodes[open.first..]
                            .iter()
                            .filter(|n| n.available())
                            .map(|n| n.leaf.id)
                            .collect();
                        if !ids.is_empty() {
                            let pos = self.focus.and_then(|f| ids.iter().position(|&id| id == f));
                            let next = if key == Key::Tab {
                                pos.map_or(ids[0], |i| ids[(i + 1) % ids.len()])
                            } else {
                                pos.map_or(*ids.last().unwrap(), |i| {
                                    ids[(i + ids.len() - 1) % ids.len()]
                                })
                            };
                            self.set_focus(Some(next));
                        }
                        return true;
                    }
                    // Route all other keys (text editing, checkboxes, sliders, nested Select triggers)
                    // directly to the focused control inside the rich overlay.
                    return false;
                }
                if matches!(key, Key::Tab | Key::BackTab) && !modal {
                    self.dismiss_menu_chain();
                    return false;
                }
                if matches!(key, Key::Enter | Key::Space) {
                    return self.focus == Some(open.owner);
                }
                let enabled: Vec<(usize, ElementId)> = self.layout.nodes[open.items_first..]
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| !n.leaf.disabled && n.leaf.id.role == Role::MenuItem)
                    .map(|(rel, n)| (open.items_first + rel, n.leaf.id))
                    .collect();
                if enabled.is_empty() {
                    return true;
                }
                let cur = self
                    .focus
                    .and_then(|f| enabled.iter().position(|(_, id)| *id == f));
                let inner_h = open.panel.inset(5).bottom() - open.panel.inset(5).top();
                let page = (inner_h / open.step.max(1)).max(1) as usize;
                let picked = match key {
                    Key::ArrowUp | Key::BackTab => Some(
                        cur.and_then(|i| i.checked_sub(1))
                            .unwrap_or(enabled.len() - 1),
                    ),
                    Key::ArrowDown | Key::Tab => {
                        Some(cur.map_or(0, |i| if i + 1 < enabled.len() { i + 1 } else { 0 }))
                    }
                    Key::PageUp => Some(cur.map_or(0, |i| i.saturating_sub(page))),
                    Key::PageDown => Some(cur.map_or(0, |i| (i + page).min(enabled.len() - 1))),
                    Key::Home => Some(0),
                    Key::End => Some(enabled.len() - 1),
                    _ => None,
                };
                if let Some(pos) = picked {
                    let (node_idx, id) = enabled[pos];
                    self.reveal_menu_item(stack_idx, node_idx);
                    self.set_focus(Some(id));
                }
                true
            }
            _ => false,
        }
    }
}

fn offset_rect(r: Rect, dx: i32, dy: i32) -> Rect {
    crate::core::rect_from_edges(
        r.left().saturating_add(dx),
        r.top().saturating_add(dy),
        r.right().saturating_add(dx),
        r.bottom().saturating_add(dy),
    )
}

#[cfg(test)]
mod ergonomics_tests {
    use super::*;
    use crate::{
        BytesHexSource, CellContent, DataGrid, DataGridSource, GridColumn, GridStyle, HexStyle,
        HexView, MenuItem, SurfaceStyle, Ui,
    };
    use std::sync::Arc;

    struct EmptyGrid;
    impl DataGridSource for EmptyGrid {
        fn row_count(&self) -> usize {
            0
        }
        fn col_count(&self) -> usize {
            1
        }
        fn column(&self, _col: usize) -> GridColumn {
            GridColumn::new("Col", 80)
        }
        fn cell(&self, _row: usize, _col: usize, _out: &mut CellContent<'_>) {}
    }

    #[test]
    fn hex_and_grid_styles_stay_dev7_literal_compatible_and_widgets_set_font_family() {
        let hs = HexStyle {
            surface: SurfaceStyle::new(),
            header_fill: None,
            offset_ink: None,
            hex_ink: None,
            zero_ink: None,
            ascii_ink: None,
            selection_fill: None,
            caret_color: None,
            divider: None,
            compact: false,
        };
        let gs = GridStyle {
            surface: SurfaceStyle::new(),
            header_fill: None,
            header_text: None,
            zebra_fill: None,
            gridline: None,
            frozen_divider: None,
            selection_fill: None,
            selection_border: None,
            hover_fill: None,
            row_header_fill: None,
            compact: false,
        };
        let hex = HexView::new("h", "Hex", Arc::new(BytesHexSource::new(vec![0; 16])))
            .style(hs)
            .font_family("JetBrains Mono");
        assert_eq!(hex.font_family, Some("JetBrains Mono"));
        let grid = DataGrid::new("g", "Grid", Arc::new(EmptyGrid))
            .style(gs)
            .font_family("Inter");
        assert_eq!(grid.font_family, Some("Inter"));
    }

    #[test]
    fn overlay_hide_chevron_and_min_width_apply() {
        let ov = Overlay::dropdown("menu", "File")
            .hide_chevron(true)
            .min_width(320)
            .option(MenuItem::new(1, "Open"));
        assert!(ov.spec.hide_chevron);
        assert_eq!(ov.spec.min_width, Some(320));

        let mut ui = Ui::default();
        ui.set_view(Column::shell("root", "Root", Rect::new(0, 0, 800, 600)).overlay(ov));
        let bounds = ui
            .semantics()
            .find(|n| n.id.key() == "menu")
            .expect("dropdown trigger")
            .bounds;
        let [l, t, r, b] = bounds.edges();
        ui.dispatch(crate::Input::PointerDown {
            x: (l + r) / 2,
            y: (t + b) / 2,
        });
        ui.dispatch(crate::Input::PointerUp {
            x: (l + r) / 2,
            y: (t + b) / 2,
        });
        let panel = ui.top_overlay().expect("open panel").panel;
        assert!(panel.right() - panel.left() >= 320);
    }
}
