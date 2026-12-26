//! Application view replacement, scoped identity and redraw invalidation.
mod drawing;
pub use drawing::{Drawing, DrawingItem, DrawingTarget, Subject};
pub(crate) mod accents;
#[cfg(feature = "text")]
mod choice_paint;
mod choices;
mod components;
mod composites;
mod custom;
pub use custom::Custom;
#[cfg(feature = "text")]
pub use custom::CustomPaint;
mod flow;
mod grid;
#[cfg(feature = "text")]
mod grid_paint;
mod hex;
#[cfg(feature = "text")]
mod hex_paint;
mod input;
mod layout;
mod motion;
mod shortcuts;
mod touch;
pub use accents::Spring;
pub use grid::{
    CellAlign, CellContent, CellCoord, CellRange, CellTone, DataGrid, DataGridSource,
    GRID_CLIPBOARD_MAX_BYTES, GRID_CLIPBOARD_MAX_CELLS, GRID_MAX_SELECTION_RANGES, GridColumn,
    GridEvent, GridRowHeights, GridSemantic, GridStyle, SimpleGridSource, SortDirection,
};
pub use hex::{
    BytesHexSource, HEX_CLIPBOARD_MAX_BYTES, HEX_MAX_READ_BYTES, HexEvent, HexHighlight, HexPane,
    HexSelection, HexSemantic, HexSource, HexStyle, HexView,
};
pub use shortcuts::{
    ShortcutBinding, ShortcutChord, ShortcutKey, ShortcutMap, ShortcutModifiers, ShortcutScope,
};
mod navigation;
pub use flow::{Align, Justify, Width};
pub use motion::{Easing, Spinner};
pub use navigation::Accordion;
#[cfg(test)]
mod batch_tests;
mod forms;
mod overlay;
#[cfg(feature = "text")]
mod paint;
pub use overlay::{MenuChange, MenuItem, Overlay};
mod semantics;
pub use semantics::{Action, OverlayLayer, SemanticNode, SemanticTree, SemanticTreeNode, Target};
mod scroll;
pub use scroll::{
    CollectionItem, CollectionNavigation, CollectionStep, List, ScrollArea, ScrollState, SplitPane,
    SplitState,
};
pub(crate) mod slider;
pub use forms::{NumericInput, PasswordInput, TextArea};
mod rich_text;
pub use rich_text::{RichChange, RichDocument, RichTextEditor, RunStyle, TextRun};
mod text_input;
mod visual;
#[cfg(feature = "text")]
mod visual_paint;

pub use visual::{
    Avatar, Badge, Card, Icon, IconKind, IconSource, Image, LoadingIndicator, ProgressBar,
    Separator, Skeleton,
};

pub use crate::TextStyle;
pub use choices::{RadioChange, RadioGroup, RadioOption, RadioState, Switch};
pub use components::{Button, Checkbox, Label};
pub use input::{Input, Key, KeyState, PenPhase};
pub use layout::{Column, CustomLayout, LayoutGroup, Row, Stack};
pub use slider::{CircularSlider, Slider, SliderState};
pub use text_input::{EditableText, PreeditState, TextChange, TextInput};
pub use touch::{MouseButton, MouseButtonEvent, PenPoint, TouchGesture, TouchPhase, TouchPoint};

use crate::Rect;
use crate::core::TextStyleExt;
use layout::Layout;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
/// Semantic role of an inspectable component.
pub enum Role {
    Spinner,
    Application,
    TabList,
    Tab,
    Sidebar,
    NavigationItem,
    Toolbar,
    MenuBar,
    Breadcrumb,
    Link,
    StatusBar,
    Collapsible,
    Accordion,
    Toast,
    DismissButton,
    Select,
    Dropdown,
    ContextMenu,
    Dialog,
    Popover,
    Tooltip,
    MenuItem,
    Description,
    ScrollArea,
    List,
    ListItem,
    Table,
    Row,
    ColumnHeader,
    Splitter,
    ProgressBar,
    Skeleton,
    LoadingIndicator,
    Avatar,
    Icon,
    Image,
    Card,
    Badge,
    Separator,
    Label,
    Button,
    Checkbox,
    TextInput,
    TextArea,
    PasswordInput,
    NumericInput,
    RadioGroup,
    RadioOption,
    Switch,
    Slider,
    DataGrid,
    HexView,
    Custom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
/// Identity from the containing group scope, leaf key and role.
pub struct ElementId {
    option: Option<u64>,
    item: Option<u64>,
    lineage: u64,
    scope: &'static str,
    key: &'static str,
    role: Role,
}

impl ElementId {
    fn editing(self) -> bool {
        matches!(
            self.role,
            Role::TextInput | Role::TextArea | Role::PasswordInput | Role::NumericInput
        )
    }
    /// Runtime key of a repeated group, independent of display order.
    pub const fn item(self) -> Option<u64> {
        self.item
    }
    pub const fn keyed(mut self, key: u64) -> Self {
        self.item = Some(key);
        self
    }
    fn in_item(mut self, id: ElementId) -> Self {
        self.item = id.item;
        self.lineage = id.lineage;
        self
    }

    pub const fn slider(scope: &'static str, key: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key,
            role: Role::Slider,
        }
    }

    pub const fn radio_group(scope: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key: scope,
            role: Role::RadioGroup,
        }
    }

    pub const fn radio_option(scope: &'static str, key: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key,
            role: Role::RadioOption,
        }
    }

    pub const fn switch(scope: &'static str, key: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key,
            role: Role::Switch,
        }
    }

    /// Identity of a text field in the specified group.
    pub const fn text_input(scope: &'static str, key: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key,
            role: Role::TextInput,
        }
    }

    pub const fn role(self) -> Role {
        self.role
    }

    pub const fn list(scope: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key: scope,
            role: Role::List,
        }
    }

    pub const fn table(scope: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key: scope,
            role: Role::Table,
        }
    }

    pub const fn list_item(scope: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key: scope,
            role: Role::ListItem,
        }
    }

    pub const fn row(scope: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key: scope,
            role: Role::Row,
        }
    }

    pub const fn column_header(scope: &'static str, key: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key,
            role: Role::ColumnHeader,
        }
    }

    pub const fn scope(self) -> &'static str {
        self.scope
    }

    pub const fn key(self) -> &'static str {
        self.key
    }

    pub const fn button(scope: &'static str, key: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key,
            role: Role::Button,
        }
    }

    pub const fn checkbox(scope: &'static str, key: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key,
            role: Role::Checkbox,
        }
    }

    pub const fn data_grid(scope: &'static str, key: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key,
            role: Role::DataGrid,
        }
    }

    pub const fn hex_view(scope: &'static str, key: &'static str) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key,
            role: Role::HexView,
        }
    }

    pub const fn custom(scope: &'static str, key: &'static str) -> Self {
        Self::with_role(scope, key, Role::Custom)
    }

    pub const fn with_role(scope: &'static str, key: &'static str, role: Role) -> Self {
        Self {
            option: None,
            item: None,
            lineage: 0,
            scope,
            key,
            role,
        }
    }
}

/// The current layout, interaction state and coalesced redraw signal.
/// Applications own their values and handle returned activations.
#[derive(Default)]
pub struct Ui {
    motion: motion::Motion,
    #[cfg(feature = "text")]
    measured_by: std::sync::Weak<()>,
    revision: u64,
    open: Vec<overlay::Open>,
    command: Option<MenuChange>,
    shortcut: Option<Key>,
    shortcuts: ShortcutMap,
    command_shortcut: Option<&'static str>,
    gesture: Option<TouchGesture>,
    mouse_button: Option<MouseButtonEvent>,
    pen: Option<PenPoint>,
    hovered_file: Option<std::path::PathBuf>,
    touch: touch::TouchTracker,
    pub(crate) calendar_navigation: Option<(ElementId, crate::Date)>,
    dropped_file: Option<(ElementId, std::path::PathBuf)>,
    resize: scroll::Resize,
    collection: scroll::CollectionTracker,
    layout: Layout,
    focus: Option<ElementId>,
    pointer: Option<ElementId>,
    cursor: Option<(i32, i32)>,
    hover: Option<ElementId>,
    pressed_key: Option<(Key, ElementId)>,
    pending: bool,
    editor: text_input::Editor,
    drag: slider::Drag,
    slider_proposal: Option<i32>,
    grids: grid::GridTracker,
    hexes: hex::HexTracker,
    drawings: Vec<drawing::Drawing>,
    drawing_action: Option<(Target, Subject, bool)>,
    window_action: Option<crate::WindowAction>,
    window_state: crate::WindowState,
    window_position: Option<[i32; 2]>,
}

impl Ui {
    /// Drain a document-level shortcut (`Key::Undo` / `Key::Redo`) proposed
    /// during the last [`Self::dispatch`] when no text/cell editor owned focus.
    pub fn take_shortcut(&mut self) -> Option<Key> {
        self.shortcut.take()
    }

    /// Configure window-local semantic shortcut bindings routed through [`Input::Chord`].
    pub fn set_shortcuts(&mut self, map: ShortcutMap) {
        self.shortcuts = map;
    }

    /// Inspect the active [`ShortcutMap`] for menu labels and command palette discovery.
    pub fn shortcuts(&self) -> &ShortcutMap {
        &self.shortcuts
    }

    /// Drain the semantic command ID resolved from the last [`Input::Chord`] dispatch (exact-once).
    pub fn take_command_shortcut(&mut self) -> Option<&'static str> {
        self.command_shortcut.take()
    }

    /// Drain the latest touchpad or two-finger touchscreen gesture from the last [`Self::dispatch`].
    pub fn take_gesture(&mut self) -> Option<TouchGesture> {
        self.gesture.take()
    }

    /// Drain the latest explicit mouse button press or release from the last [`Self::dispatch`].
    pub fn take_mouse_button(&mut self) -> Option<MouseButtonEvent> {
        self.mouse_button.take()
    }

    /// Drain the latest stylus / pen sample from the last [`Self::dispatch`].
    pub fn take_pen(&mut self) -> Option<PenPoint> {
        self.pen.take()
    }

    /// Number of active touchscreen finger contacts.
    pub fn touch_count(&self) -> usize {
        self.touch.active_count()
    }

    /// Active touchscreen finger contacts in logical window coordinates.
    pub fn touches(&self) -> impl Iterator<Item = TouchPoint> + '_ {
        self.touch.iter()
    }

    /// Path of a native file currently hovering over the window during drag-and-drop.
    pub fn hovered_file(&self) -> Option<&std::path::Path> {
        self.hovered_file.as_deref()
    }

    /// Whether a native file is currently hovering over the window during drag-and-drop.
    pub fn is_file_hovered(&self) -> bool {
        self.hovered_file.is_some()
    }

    pub(super) fn estimate_measure(text: &str, style: TextStyle, width: Option<i32>) -> (i32, i32) {
        // Deterministic cell estimate for inspection without a font owner.
        let cell = i32::from(style.size) / 2 + 1;
        let columns = (width.unwrap_or(i32::MAX) / cell).max(1) as usize;
        let mut lines = 0usize;
        let mut longest = 0;
        for line in text.split('\n') {
            let count = line.chars().count();
            longest = longest.max(count.min(columns));
            lines = lines.saturating_add(count.div_ceil(columns).max(1));
        }
        (
            (longest as i32).saturating_mul(cell),
            i32::try_from(lines)
                .unwrap_or(i32::MAX)
                .saturating_mul(style.line_height()),
        )
    }

    /// Replace the current view. Group scopes must be unique within the view
    /// and leaf keys must be unique within each group.
    ///
    /// # Panics
    /// Panics on a duplicate scope or sibling leaf key, or a root without bounds.
    pub fn set_view(&mut self, view: Column) {
        #[cfg(feature = "text")]
        {
            self.measured_by = std::sync::Weak::new();
        }
        self.install(Layout::resolve_again(
            view,
            &mut Self::estimate_measure,
            Some(&self.layout),
        ));
    }

    #[cfg(feature = "text")]
    fn measure_field_stops(
        field: &mut text_input::Field,
        bounds: Rect,
        style: TextStyle,
        text: &mut crate::TextEngine,
    ) {
        let width = field.wrap_width(bounds, style);
        let value = field.display();
        let points = text.styled_positions(
            field.runs(),
            &value,
            style,
            matches!(field.kind, forms::Kind::Area(_)).then_some(width),
        );
        field.stops = points
            .into_iter()
            .map(|(byte, x, y, upstream)| text_input::Stop {
                byte,
                x,
                y,
                upstream,
            })
            .collect();
        if field.kind == forms::Kind::Password {
            use unicode_segmentation::UnicodeSegmentation;
            let offsets: Vec<_> = field
                .value
                .grapheme_indices(true)
                .map(|(i, _)| i)
                .chain([field.value.len()])
                .collect();
            for p in &mut field.stops {
                p.byte = offsets[p.byte];
            }
        }
    }

    #[cfg(feature = "text")]
    pub fn set_measured_view(&mut self, view: Column, text: &mut crate::TextEngine) {
        let mut layout = Layout::resolve_again(
            view,
            &mut |s, style, width| text.measure(s, style, width),
            Some(&self.layout),
        );
        let engine = std::sync::Arc::downgrade(&text.identity);
        let reuse = self.measured_by.ptr_eq(&engine);
        self.measured_by = engine;
        for (index, node) in layout.nodes.iter_mut().enumerate() {
            if let components::Appearance::TextInput(field) = &mut node.leaf.appearance
                && node.visible.is_some()
            {
                let style = node.leaf.text_style;
                // Move only the previous matching field's positions. No document cache.
                if reuse
                    && let Some(old) = self.layout.previous_node(index, node.leaf.id)
                    && old.leaf.text_style == style
                    && let components::Appearance::TextInput(prev) = &mut old.leaf.appearance
                    && prev.kind == field.kind
                    // Stops are local coordinates. Only multiline shaping takes a width.
                    && (!matches!(field.kind, forms::Kind::Area(_))
                        || prev.wrap_width(old.bounds, style) == field.wrap_width(node.bounds, style))
                    && prev.value == field.value
                    && prev.runs() == field.runs()
                    && !prev.stops.is_empty()
                {
                    field.stops = std::mem::take(&mut prev.stops);
                    continue;
                }
                Self::measure_field_stops(field, node.bounds, style, text);
            }
        }
        self.install(layout);
        if let Some(first) = self.open.first().map(|o| o.first) {
            for node in &mut self.layout.nodes[first..] {
                if let components::Appearance::TextInput(field) = &mut node.leaf.appearance
                    && node.visible.is_some()
                    && field.stops.is_empty()
                {
                    let style = node.leaf.text_style;
                    Self::measure_field_stops(field, node.bounds, style, text);
                }
            }
        }
    }
    fn install(&mut self, layout: Layout) {
        self.motion.tooltip = None;
        let before = self.motion_state();
        self.advance_semantic_revision();
        let open_stack = std::mem::take(&mut self.open);
        let preferred = self.focus.and_then(|id| id.option);
        let old_focus = self.focus;
        let old_origin = old_focus.and_then(|id| self.collection_origin(&self.layout, id));
        self.command = None;
        self.shortcut = None;
        self.gesture = None;
        self.mouse_button = None;
        self.pen = None;
        self.calendar_navigation = None;
        self.dropped_file = None;
        self.collection.navigation = None;
        self.drawings.clear();
        self.drawing_action = None;
        let previous = std::mem::replace(&mut self.layout, layout);
        for prev in open_stack {
            if !self.reopen(prev) {
                break;
            }
        }
        let blocking_idx = self
            .open
            .iter()
            .rposition(|o| o.owner.role != Role::Tooltip);
        let blocking_first = blocking_idx.map_or(0, |i| self.open[i].first);
        let revealed = if blocking_idx.is_none() {
            self.resolve_pending_reveal()
        } else {
            self.collection.pending = None;
            None
        };
        let old_live = old_focus.filter(|id| {
            self.layout.nodes[blocking_first..]
                .iter()
                .any(|node| node.leaf.id == *id && node.available())
        });
        self.focus = if revealed.is_some() {
            revealed
        } else if let Some(id) = old_live {
            Some(id)
        } else if let Some(idx) = blocking_idx {
            Some(self.default_overlay_focus(idx, preferred))
        } else if let Some(origin) = old_origin {
            self.collection_fallback(origin)
        } else {
            None
        };
        let proposed = self.editor.proposed_caret.take();
        self.editor.change = None;
        self.editor.proposed_runs = None;
        self.editor.caret = self
            .focus
            .and_then(|id| {
                let value = self.text_value(id)?;
                let old = previous
                    .nodes
                    .iter()
                    .find(|node| node.leaf.id == id)?
                    .leaf
                    .field()?;
                let offset = if value == old.value {
                    self.editor.caret
                } else {
                    proposed.unwrap_or(self.editor.caret)
                };
                Some(text_input::boundary(value, offset))
            })
            .unwrap_or(0);
        if proposed.is_some()
            || self.focus.is_none()
            || self.focus.is_some_and(|id| {
                previous
                    .nodes
                    .iter()
                    .find(|n| n.leaf.id == id)
                    .and_then(|n| n.leaf.field())
                    .map(|f| f.value.as_str())
                    != self.text_value(id)
            })
        {
            self.editor.anchor = None;
            self.editor.affinity = false;
            self.editor.preferred_x = None;
            self.editor.preedit.clear();
            self.editor.preedit_cursor = None;
        }
        self.resize.change = None;
        self.editor.number = None;
        self.editor.clipboard = None;
        self.slider_proposal = None;
        let live = |id| {
            self.layout.nodes[blocking_first..]
                .iter()
                .any(|node| node.leaf.id == id && node.available())
        };
        self.pointer = self.pointer.filter(|id| {
            live(*id)
                && (!id.resizable() || scroll::compatible(&previous, &self.layout, *id))
                && (!self.is_builtin_slider(*id)
                    || slider::compatible(&previous, &self.layout, *id))
        });
        self.pressed_key = self.pressed_key.filter(|(_, id)| live(*id));
        if let Some(id) = self.focus.filter(|id| id.editing()) {
            self.reveal_caret_scroll(id);
        } else {
            self.editor.scroll_y = 0;
        }
        self.hover = self.cursor.and_then(|(x, y)| self.hit(x, y));
        self.grids.reconcile(&self.layout.nodes);
        self.hexes.reconcile(&self.layout.nodes);
        self.sync_motion(Some(&previous), before);
        self.invalidate();
    }

    pub(crate) fn is_editing_text(&self) -> bool {
        self.focus
            .is_some_and(|id| id.editing() || matches!(id.role, Role::DataGrid | Role::HexView))
    }

    pub(crate) fn ime_allowed(&self) -> bool {
        self.focus
            .is_some_and(|id| id.editing() && id.role != Role::PasswordInput)
            || self.is_editing_grid()
    }

    pub(crate) fn handles_escape(&self) -> bool {
        !self.open.is_empty()
            || self.focus.is_some_and(|id| id.editing())
            || self.is_editing_grid()
            || self.focus.is_some_and(|id| {
                id.role == Role::HexView && self.hexes.get(id).is_some_and(|s| s.pending.is_some())
            })
            || self.pointer.is_some()
    }

    pub(crate) fn has_escape_shortcut(&self) -> bool {
        self.shortcuts
            .resolve(
                shortcuts::ShortcutChord::escape(),
                self.blocking_overlay().is_some(),
                self.focus.is_some_and(|id| id.editing()) || self.is_editing_grid(),
                false,
            )
            .is_some()
    }

    pub(super) fn is_builtin_slider(&self, id: ElementId) -> bool {
        id.role == Role::Slider
            && self
                .layout
                .nodes
                .iter()
                .any(|n| n.leaf.id == id && n.leaf.slider().is_some())
    }

    pub(crate) fn is_focused_slider(&self) -> bool {
        self.focus.is_some_and(|id| self.is_builtin_slider(id))
    }

    /// Layout groups in parent-first order, including completely clipped groups.
    /// Match a leaf's `id.scope()` to its immediate group.
    pub fn layout_groups(&self) -> impl Iterator<Item = LayoutGroup> + '_ {
        self.layout
            .groups
            .iter()
            .filter(|group| !group.internal)
            .map(|group| group.geometry)
    }

    /// Resolve the next checked value from a freshly dispatched activation.
    /// Store it in the application and rebuild the view with that value.
    pub fn checkbox_change(&self, activation: ElementId) -> Option<bool> {
        self.boolean_change(activation, Role::Checkbox)
    }

    fn boolean_change(&self, activation: ElementId, role: Role) -> Option<bool> {
        if activation.role != role {
            return None;
        }
        self.layout
            .nodes
            .iter()
            .find(|node| node.leaf.id == activation && node.available())
            .and_then(|node| node.leaf.checked())
            .map(|checked| !checked)
    }

    /// Returns true only when work transitions from idle to pending.
    pub fn invalidate(&mut self) -> bool {
        self.motion.only_motion = false;
        !std::mem::replace(&mut self.pending, true)
    }

    pub fn needs_redraw(&self) -> bool {
        self.pending
    }

    pub fn take_redraw(&mut self) -> bool {
        std::mem::take(&mut self.pending)
    }

    /// Request a platform-neutral native window chrome action (minimize, maximize,
    /// close, fullscreen, drag move, resize edge, or system menu).
    pub fn request_window_action(&mut self, action: crate::WindowAction) {
        self.window_action = Some(action);
    }

    /// Drain the pending native window chrome action requested by the application.
    pub fn take_window_action(&mut self) -> Option<crate::WindowAction> {
        self.window_action.take()
    }

    /// Return the latest native window focus, maximize, and fullscreen state.
    pub fn window_state(&self) -> crate::WindowState {
        self.window_state
    }

    /// Update the host-reported native window state, marking redraw only when it changes.
    pub(crate) fn set_window_state(&mut self, state: crate::WindowState) -> bool {
        if self.window_state == state {
            return false;
        }
        self.window_state = state;
        self.pending = true;
        true
    }

    /// Return the latest host-reported outer window position in logical pixels, if known.
    pub fn window_position(&self) -> Option<[i32; 2]> {
        self.window_position
    }

    /// Update the host-reported outer window position without forcing unnecessary redraws.
    pub(crate) fn set_window_position(&mut self, pos: Option<[i32; 2]>) -> bool {
        if self.window_position == pos {
            return false;
        }
        self.window_position = pos;
        true
    }

    pub(crate) fn is_pointer_dragging(&self) -> bool {
        self.pointer.is_some()
            || self.dragging_slider()
            || self.resize.change.is_some()
            || self.touch.active_count() > 0
    }

    pub(crate) fn is_ambient_motion_only(&self) -> bool {
        self.motion.is_ambient_only()
    }

    /// Whether reduced-motion accessibility mode is currently active.
    pub const fn reduced_motion(&self) -> bool {
        self.motion.reduced
    }

    /// Resolve the current platform-neutral cursor icon from active hover/drag state.
    pub fn cursor(&self) -> crate::CursorIcon {
        use crate::CursorIcon;
        if let Some(id) = self.pointer {
            return match id.role {
                Role::Slider => CursorIcon::Grabbing,
                Role::Splitter => CursorIcon::EwResize,
                Role::ScrollArea | Role::List | Role::Table => CursorIcon::Grabbing,
                Role::TextInput | Role::TextArea | Role::PasswordInput | Role::NumericInput => {
                    CursorIcon::Text
                }
                _ => self.layout.nodes.iter().find(|n| n.leaf.id == id).map_or(
                    CursorIcon::Default,
                    |n| match &n.leaf.appearance {
                        components::Appearance::Custom(c) => c.cursor,
                        _ => CursorIcon::Pointer,
                    },
                ),
            };
        }
        if let Some(id) = self.hover {
            if let Some(node) = self.layout.nodes.iter().find(|n| n.leaf.id == id) {
                return match &node.leaf.appearance {
                    components::Appearance::Custom(c) => c.cursor,
                    components::Appearance::Split(_) => CursorIcon::EwResize,
                    components::Appearance::Slider { .. } => CursorIcon::Grab,
                    components::Appearance::TextInput(_) => CursorIcon::Text,
                    components::Appearance::DataGrid(_) | components::Appearance::HexView(_) => {
                        CursorIcon::Default
                    }
                    _ => CursorIcon::Pointer,
                };
            }
        }
        if let Some((x, y)) = self.cursor {
            let first = self.blocking_overlay().map_or(0, |open| open.first);
            if let Some(node) = self.layout.nodes[first..]
                .iter()
                .rev()
                .filter(|node| !node.leaf.passive_display())
                .find(|node| node.hit_area().is_some_and(|b| b.contains(x, y)))
                && node.leaf.disabled
            {
                return CursorIcon::NotAllowed;
            }
        }
        CursorIcon::Default
    }
}

#[cfg(test)]
mod layout_tests;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod text_input_tests;

#[cfg(test)]
mod choice_tests;

#[cfg(test)]
mod slider_tests;

#[cfg(test)]
mod visual_tests;

#[cfg(test)]
mod collection_tests;

#[cfg(test)]
mod grid_hex_tests;

#[cfg(test)]
mod touch_tests;

#[cfg(test)]
mod shortcuts_tests;

#[cfg(test)]
mod fb_tests;

// Compile-time structure-size locks (`ADR-004` Strategy B) guarding hot UI state against bloat.
const _: () = assert!(std::mem::size_of::<ElementId>() <= 80);
const _: () = assert!(std::mem::size_of::<Input<'_>>() <= std::mem::size_of::<Target>() + 8);
const _: () = assert!(std::mem::size_of::<TouchGesture>() <= 24);
const _: () = assert!(std::mem::size_of::<TouchPoint>() <= 16);
const _: () = assert!(std::mem::size_of::<MouseButtonEvent>() <= 16);
const _: () = assert!(std::mem::size_of::<PenPoint>() <= 28);
const _: () = assert!(std::mem::size_of::<Ui>() <= 4096);
