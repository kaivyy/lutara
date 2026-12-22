//! Strictly opt-in platform accessibility bridge backed by stock `accesskit`,
//! `accesskit_unix` (Linux AT-SPI), and `accesskit_windows` (Windows UI Automation).
//!
//! Uses Lutara's existing [`SemanticTree`] and [`Ui::perform`] as the single source of truth.
//! Never exposes AccessKit types through public Lutara APIs, never fabricates unmounted
//! collection rows, and skips tree construction completely while AT-SPI / UIA is inactive.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[cfg(target_os = "linux")]
use accesskit::DeactivationHandler;
use accesskit::{
    Action as AkAction, ActionHandler, ActionRequest, ActivationHandler, Node, NodeId,
    Rect as AkRect, Role as AkRole, Toggled, TreeId, TreeInfo, TreeUpdate,
};
#[cfg(all(
    any(feature = "desktop-gpu", feature = "desktop-cpu"),
    target_os = "windows"
))]
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

use lutara_ui::{
    Action, ElementId, Rect, Role, SemanticTree, SemanticTreeNode, Subject, Target, Ui,
};

const ROOT_ID: NodeId = NodeId(1);

/// Pure, bounded bridge from Lutara's [`SemanticTree`] to AccessKit [`TreeUpdate`].
///
/// Uses deterministic 64-bit hashes of `(role, scope, key)` for stable [`NodeId`]s across
/// scrolling and rebuilds, while keeping only the currently mounted visible [`Target`]s in memory.
#[cfg_attr(
    not(any(feature = "desktop-gpu", feature = "desktop-cpu", test)),
    allow(dead_code)
)]
pub(crate) struct AccessKitBridge {
    title: String,
    targets: HashMap<NodeId, Target>,
    drawing_targets: HashMap<NodeId, (Target, Subject)>,
    ids: HashMap<ElementId, NodeId>,
}

#[cfg_attr(
    not(any(feature = "desktop-gpu", feature = "desktop-cpu", test)),
    allow(dead_code)
)]
impl AccessKitBridge {
    pub(crate) fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            targets: HashMap::new(),
            drawing_targets: HashMap::new(),
            ids: HashMap::new(),
        }
    }

    pub(crate) fn build_update(&mut self, tree: &SemanticTree) -> TreeUpdate {
        self.targets.clear();
        self.drawing_targets.clear();
        self.ids.clear();
        let mut nodes = Vec::with_capacity(tree.node_count() + 1);
        let mut root = Node::new(AkRole::Window);
        if !self.title.is_empty() {
            root.set_label(self.title.clone());
        }
        if let Some(vp) = tree.viewport {
            root.set_bounds(ak_rect(vp));
        }

        let mut root_children = Vec::with_capacity(tree.roots.len());
        for child in &tree.roots {
            root_children.push(self.convert_node(child, &mut nodes));
        }
        root.set_children(root_children);
        nodes.push((ROOT_ID, root));

        let focus = tree
            .focused
            .and_then(|id| self.ids.get(&id).copied())
            .unwrap_or(ROOT_ID);

        TreeUpdate {
            nodes,
            tree: Some(TreeInfo::new(ROOT_ID)),
            tree_id: TreeId::ROOT,
            focus,
        }
    }

    fn assign_node_id(&mut self, id: ElementId) -> NodeId {
        if let Some(&existing) = self.ids.get(&id) {
            return existing;
        }
        let mut raw = stable_hash(id);
        while raw < 2 || self.targets.contains_key(&NodeId(raw)) {
            raw = raw.wrapping_add(1).max(2);
        }
        let nid = NodeId(raw);
        self.ids.insert(id, nid);
        nid
    }

    fn convert_node(&mut self, src: &SemanticTreeNode, out: &mut Vec<(NodeId, Node)>) -> NodeId {
        let nid = self.assign_node_id(src.id);
        self.targets.insert(nid, src.target);
        let mut node = Node::new(map_role(src.role));
        if !src.label.is_empty() {
            node.set_label(src.label.clone());
        }
        node.set_bounds(ak_rect(src.bounds));
        if src.target.is_read_only() {
            node.set_read_only();
        }
        if src.disabled || src.modal_blocked {
            node.set_disabled();
        }
        if let Some(expanded) = src.expanded {
            node.set_expanded(expanded);
        }
        if let Some(selected) = src.selected {
            node.set_selected(selected);
        }
        if let Some(checked) = src.checked {
            node.set_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            });
        }
        // Strict password redaction: SemanticTree omits PasswordInput values and we guard here too.
        if src.role != Role::PasswordInput
            && let Some(val) = &src.value
        {
            node.set_value(val.clone());
        }
        if let Some(slider) = src.slider {
            node.set_numeric_value(f64::from(slider.value));
            node.set_min_numeric_value(f64::from(slider.min));
            node.set_max_numeric_value(f64::from(slider.max));
            node.set_numeric_value_step(f64::from(slider.step));
        } else if let Some(progress) = src.progress {
            node.set_numeric_value(f64::from(progress));
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(100.0);
        }
        if let Some(scroll) = src.scroll {
            if let Some(count) = scroll.count {
                node.set_row_count(count);
            }
            if scroll.columns > 0 {
                node.set_column_count(scroll.columns);
            }
            node.set_scroll_y(f64::from(scroll.offset));
            node.set_scroll_y_min(0.0);
            node.set_scroll_y_max(f64::from((scroll.extent - scroll.viewport).max(0)));
        }
        if let Some(col) = src.collection {
            node.set_row_index(col.row);
            if let Some(c) = col.column {
                node.set_column_index(c);
            }
        }
        if let Some(grid) = &src.grid {
            node.set_row_count(grid.total_rows);
            node.set_column_count(grid.total_cols);
            node.set_scroll_x(grid.scroll.0 as f64);
            node.set_scroll_y(grid.scroll.1 as f64);
        }
        if src.role == Role::Dialog {
            node.set_modal();
        }
        for &action in src.actions {
            if let Some(ak) = map_action(action) {
                node.add_action(ak);
            }
        }

        let mut child_ids = Vec::with_capacity(src.children.len() + src.drawing_items.len());
        for child in &src.children {
            child_ids.push(self.convert_node(child, out));
        }
        for (idx, item) in src.drawing_items.iter().enumerate() {
            let mut raw =
                stable_hash(src.id) ^ ((idx as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
            while raw < 2
                || self.targets.contains_key(&NodeId(raw))
                || self.drawing_targets.contains_key(&NodeId(raw))
            {
                raw = raw.wrapping_add(1).max(2);
            }
            let dnid = NodeId(raw);
            self.drawing_targets
                .insert(dnid, (src.target, item.subject));
            let mut dnode = Node::new(AkRole::GraphicsObject);
            dnode.set_label(
                item.label
                    .map(str::to_owned)
                    .unwrap_or_else(|| item.subject.default_label()),
            );
            dnode.set_bounds(ak_rect(item.bounds));
            dnode.set_selected(item.selected);
            if src.target.is_read_only() {
                dnode.set_read_only();
            }
            if src.disabled || src.modal_blocked {
                dnode.set_disabled();
            } else {
                dnode.add_action(AkAction::Focus);
                dnode.add_action(AkAction::Click);
            }
            out.push((dnid, dnode));
            child_ids.push(dnid);
        }
        if !child_ids.is_empty() {
            node.set_children(child_ids);
        }
        out.push((nid, node));
        nid
    }

    pub(crate) fn dispatch_request(&self, ui: &mut Ui, req: ActionRequest) -> Option<ElementId> {
        if req.target_tree != TreeId::ROOT {
            return None;
        }
        if let Some(&(owner, subject)) = self.drawing_targets.get(&req.target_node) {
            let action = match req.action {
                AkAction::Focus => Action::SelectSubject(subject),
                AkAction::Click => Action::ActivateSubject(subject),
                _ => return None,
            };
            return ui.perform(owner, action);
        }
        let target = *self.targets.get(&req.target_node)?;
        let action = match req.action {
            AkAction::Focus => Action::Focus,
            AkAction::Click => Action::Activate,
            AkAction::Increment => Action::Increment,
            AkAction::Decrement => Action::Decrement,
            AkAction::ScrollUp => Action::PageUp,
            AkAction::ScrollDown => Action::PageDown,
            _ => return None,
        };
        ui.perform(target, action)
    }

    #[cfg(test)]
    pub(crate) fn tracked_counts(&self) -> (usize, usize) {
        (self.ids.len(), self.targets.len())
    }
}

/// Window-owned platform accessibility adapter (Linux AT-SPI / Windows UIA) with lazy tree publication.
#[cfg_attr(
    not(any(
        feature = "desktop-gpu",
        feature = "desktop-cpu",
        all(test, target_os = "linux")
    )),
    allow(dead_code)
)]
pub(crate) struct PlatformAccessibility {
    #[cfg(target_os = "linux")]
    adapter: accesskit_unix::Adapter,
    #[cfg(target_os = "windows")]
    adapter: accesskit_windows::SubclassingAdapter,
    bridge: AccessKitBridge,
    pending_actions: Arc<Mutex<Vec<ActionRequest>>>,
    active: Arc<AtomicBool>,
    updates_published: u64,
}

#[cfg_attr(
    not(any(
        feature = "desktop-gpu",
        feature = "desktop-cpu",
        all(test, target_os = "linux")
    )),
    allow(dead_code)
)]
impl PlatformAccessibility {
    #[cfg(target_os = "linux")]
    pub(crate) fn new(title: impl Into<String>, wake: impl Fn() + Send + Sync + 'static) -> Self {
        let active = Arc::new(AtomicBool::new(false));
        let pending_actions = Arc::new(Mutex::new(Vec::new()));
        let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(wake);
        let adapter = accesskit_unix::Adapter::new(
            DeferredActivation {
                active: Arc::clone(&active),
                wake: Arc::clone(&wake),
            },
            QueuedActions {
                pending: Arc::clone(&pending_actions),
                wake,
            },
            ClearActivation(Arc::clone(&active)),
        );
        Self {
            adapter,
            bridge: AccessKitBridge::new(title),
            pending_actions,
            active,
            updates_published: 0,
        }
    }

    #[cfg(any(feature = "desktop-gpu", feature = "desktop-cpu"))]
    pub(crate) fn new_for_window(
        window: &winit::window::Window,
        title: impl Into<String>,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        #[cfg(target_os = "linux")]
        {
            let _ = window;
            Ok(Self::new(title, wake))
        }
        #[cfg(target_os = "windows")]
        {
            let handle = window
                .window_handle()
                .map_err(|e| format!("acquire Win32 handle for UIA: {e}"))?;
            let RawWindowHandle::Win32(win32) = handle.as_raw() else {
                return Err("expected Win32 window handle for UI Automation".into());
            };
            let hwnd = accesskit_windows::HWND(win32.hwnd.get() as *mut std::ffi::c_void);
            let active = Arc::new(AtomicBool::new(false));
            let pending_actions = Arc::new(Mutex::new(Vec::new()));
            let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(wake);
            // SubclassingAdapter::new is safe and requires the window to remain invisible until constructed.
            let adapter = accesskit_windows::SubclassingAdapter::new(
                hwnd,
                DeferredActivation {
                    active: Arc::clone(&active),
                    wake: Arc::clone(&wake),
                },
                QueuedActions {
                    pending: Arc::clone(&pending_actions),
                    wake,
                },
            );
            Ok(Self {
                adapter,
                bridge: AccessKitBridge::new(title),
                pending_actions,
                active,
                updates_published: 0,
            })
        }
    }

    pub(crate) fn set_bounds(&mut self, outer: Rect, inner: Rect) {
        #[cfg(target_os = "linux")]
        self.adapter
            .set_root_window_bounds(ak_rect(outer), ak_rect(inner));
        #[cfg(target_os = "windows")]
        let _ = (outer, inner);
    }

    pub(crate) fn update_focus(&mut self, focused: bool) {
        #[cfg(target_os = "linux")]
        self.adapter.update_window_focus_state(focused);
        #[cfg(target_os = "windows")]
        let _ = focused;
    }

    /// Publish an updated accessibility tree only when AT-SPI/UIA is active or pending initial tree.
    /// Does zero work and skips `Ui::export_hierarchy()` completely while inactive.
    pub(crate) fn sync_if_active(&mut self, ui: &Ui) -> bool {
        if !self.is_active() {
            return false;
        }
        let bridge = &mut self.bridge;
        let mut built = false;
        #[cfg(target_os = "linux")]
        self.adapter.update_if_active(|| {
            built = true;
            let tree = ui.export_hierarchy();
            bridge.build_update(&tree)
        });
        #[cfg(target_os = "windows")]
        if let Some(events) = self.adapter.update_if_active(|| {
            built = true;
            let tree = ui.export_hierarchy();
            bridge.build_update(&tree)
        }) {
            events.raise();
        }
        if built {
            self.updates_published += 1;
        }
        built
    }

    /// Drain queued AT-SPI action requests and dispatch each through [`Ui::perform`].
    pub(crate) fn drain_actions(
        &mut self,
        ui: &mut Ui,
        mut on_activate: impl FnMut(ElementId, &mut Ui),
    ) {
        let requests = {
            let mut guard = self
                .pending_actions
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            std::mem::take(&mut *guard)
        };
        for req in requests {
            if let Some(id) = self.bridge.dispatch_request(ui, req) {
                on_activate(id, ui);
            }
        }
    }

    pub(crate) fn is_active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }

    pub(crate) fn updates_published(&self) -> u64 {
        self.updates_published
    }
}

#[cfg_attr(
    not(any(feature = "desktop-gpu", feature = "desktop-cpu", test)),
    allow(dead_code)
)]
struct DeferredActivation {
    active: Arc<AtomicBool>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl ActivationHandler for DeferredActivation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.active.store(true, Ordering::Release);
        (self.wake)();
        // Returning None puts the AccessKit adapter into pending/placeholder state so the main UI
        // thread builds and supplies the full TreeUpdate via `update_if_active`.
        None
    }
}

#[cfg_attr(
    not(any(feature = "desktop-gpu", feature = "desktop-cpu", test)),
    allow(dead_code)
)]
struct QueuedActions {
    pending: Arc<Mutex<Vec<ActionRequest>>>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl ActionHandler for QueuedActions {
    fn do_action(&mut self, request: ActionRequest) {
        let mut guard = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        // Bound queue against pathological bursts from external peers.
        if guard.len() < 64 {
            guard.push(request);
        }
        drop(guard);
        (self.wake)();
    }
}

#[cfg(target_os = "linux")]
struct ClearActivation(Arc<AtomicBool>);

#[cfg(target_os = "linux")]
impl DeactivationHandler for ClearActivation {
    fn deactivate_accessibility(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn stable_hash(id: ElementId) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    };
    mix(&[id.role() as u8]);
    mix(id.scope().as_bytes());
    mix(id.key().as_bytes());
    hash.max(2)
}

fn ak_rect(r: Rect) -> AkRect {
    let [l, t, ri, b] = r.edges();
    AkRect::new(f64::from(l), f64::from(t), f64::from(ri), f64::from(b))
}

fn map_role(role: Role) -> AkRole {
    match role {
        Role::Application => AkRole::Application,
        Role::Button | Role::DismissButton => AkRole::Button,
        Role::Checkbox => AkRole::CheckBox,
        Role::Switch => AkRole::Switch,
        Role::Slider => AkRole::Slider,
        Role::TextInput => AkRole::TextInput,
        Role::TextArea => AkRole::MultilineTextInput,
        Role::PasswordInput => AkRole::PasswordInput,
        Role::NumericInput => AkRole::SpinButton,
        Role::Label | Role::Description | Role::Badge => AkRole::Label,
        Role::Dialog => AkRole::Dialog,
        Role::Popover => AkRole::Group,
        Role::Tooltip => AkRole::Tooltip,
        Role::Select => AkRole::ComboBox,
        Role::Dropdown | Role::ContextMenu => AkRole::Menu,
        Role::MenuBar => AkRole::MenuBar,
        Role::MenuItem => AkRole::MenuItem,
        Role::List => AkRole::List,
        Role::ListItem => AkRole::ListItem,
        Role::Table => AkRole::Table,
        Role::Row => AkRole::Row,
        Role::ColumnHeader => AkRole::ColumnHeader,
        Role::ScrollArea => AkRole::ScrollView,
        Role::TabList => AkRole::TabList,
        Role::Tab => AkRole::Tab,
        Role::Sidebar => AkRole::Navigation,
        Role::NavigationItem | Role::Link => AkRole::Link,
        Role::Toolbar => AkRole::Toolbar,
        Role::Breadcrumb => AkRole::Navigation,
        Role::StatusBar => AkRole::Status,
        Role::Collapsible | Role::Accordion => AkRole::Group,
        Role::Toast => AkRole::Alert,
        Role::ProgressBar | Role::Spinner | Role::LoadingIndicator => AkRole::ProgressIndicator,
        Role::RadioGroup => AkRole::RadioGroup,
        Role::RadioOption => AkRole::RadioButton,
        Role::Splitter | Role::Separator => AkRole::Splitter,
        Role::Image | Role::Avatar | Role::Icon => AkRole::Image,
        Role::Card | Role::Skeleton => AkRole::Group,
        Role::DataGrid => AkRole::Grid,
        Role::HexView => AkRole::Document,
        Role::Custom => AkRole::GenericContainer,
    }
}

fn map_action(action: Action) -> Option<AkAction> {
    match action {
        Action::Focus => Some(AkAction::Focus),
        Action::Activate => Some(AkAction::Click),
        Action::Increment => Some(AkAction::Increment),
        Action::Decrement => Some(AkAction::Decrement),
        Action::PageUp => Some(AkAction::ScrollUp),
        Action::PageDown => Some(AkAction::ScrollDown),
        Action::SelectAll
        | Action::Dismiss
        | Action::RevealCell { .. }
        | Action::SelectCell { .. }
        | Action::SelectRange { .. }
        | Action::StartEdit
        | Action::CommitEdit
        | Action::CancelEdit
        | Action::RevealOffset(_)
        | Action::SelectByteRange { .. }
        | Action::SelectSubject(_)
        | Action::ActivateSubject(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lutara_ui::{
        Button, Checkbox, Column, Input, Key, KeyState, Label, List, MenuItem, Overlay,
        PasswordInput, ProgressBar, Row, Slider, TextInput,
    };

    fn table_view(offset: i32) -> lutara_ui::ScrollArea {
        List::new("records", "Telemetry", 120, 1_000_000, 30, offset)
            .header(
                Row::new("hdr")
                    .label(Label::themed("col0", "Channel"))
                    .label(Label::themed("col1", "Value")),
            )
            .table(|i| {
                Row::new("row")
                    .keyed(i as u64)
                    .label(Label::themed("c0", format!("CH-{i}")))
                    .label(Label::themed("c1", format!("{i} rpm")))
            })
    }

    fn sample_view(checked: bool, vol: i32, offset: i32) -> Column {
        Column::new("root", Rect::new(0, 0, 560, 480))
            .text_input(TextInput::new("note", "Note", "Tune map A").read_only(true))
            .password_input(PasswordInput::new(
                "secret",
                "API Token",
                "super-secret-value",
            ))
            .checkbox(Checkbox::new("safe", "Safety lock", checked))
            .slider(Slider::new("gain", "Gain", vol, 0..=100, 5))
            .progress_bar(ProgressBar::new("load", "Sync", 75))
            .button(Button::themed("disabled_btn", "Offline").disabled(true))
            .overlay(
                Overlay::dialog("confirm", "Confirm", "Apply calibration?")
                    .option(MenuItem::new(1, "Cancel"))
                    .option(MenuItem::new(2, "Apply")),
            )
            .scroll_area(table_view(offset))
    }

    #[test]
    fn million_row_mapping_redaction_modal_and_stable_ids() {
        let mut ui = Ui::default();
        ui.set_view(sample_view(false, 40, 0));
        ui.dispatch(Input::Key(Key::Tab, KeyState::Down));

        let mut bridge = AccessKitBridge::new("Lutara Test");
        let upd1 = bridge.build_update(&ui.export_hierarchy());

        // 1. Bounded mounted nodes for 1,000,000 logical rows.
        assert!(upd1.nodes.len() < 40, "got {} nodes", upd1.nodes.len());
        let table = upd1
            .nodes
            .iter()
            .find(|(_, n)| n.role() == AkRole::Table)
            .map(|(_, n)| n)
            .expect("table node");
        assert_eq!(table.row_count(), Some(1_000_000));
        assert_eq!(table.column_count(), Some(2));

        // 2. Strict password redaction.
        assert!(!format!("{upd1:?}").contains("super-secret-value"));
        let pw = upd1
            .nodes
            .iter()
            .find(|(_, n)| n.role() == AkRole::PasswordInput)
            .map(|(_, n)| n)
            .expect("password node");
        assert_eq!(pw.value(), None);

        // 3. Disabled, value, slider, and focus mapping.
        let disabled = upd1
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Offline"))
            .map(|(_, n)| n)
            .expect("disabled button");
        assert!(disabled.is_disabled());
        let text = upd1
            .nodes
            .iter()
            .find(|(_, n)| n.role() == AkRole::TextInput)
            .map(|(_, n)| n)
            .expect("text input");
        assert_eq!(text.value(), Some("Tune map A"));
        assert!(text.is_read_only());
        assert_ne!(upd1.focus, ROOT_ID);

        // 4. Stable NodeId across scrolling out and back, with O(mounted) map size.
        let row0_before = upd1
            .nodes
            .iter()
            .find(|(_, n)| n.role() == AkRole::Row && n.row_index() == Some(0))
            .map(|(id, _)| *id)
            .expect("row 0");
        for step in 1..=50 {
            ui.set_view(sample_view(false, 40, step * 300));
            let u = bridge.build_update(&ui.export_hierarchy());
            assert!(u.nodes.len() < 40);
            let (id_count, target_count) = bridge.tracked_counts();
            assert!(id_count < 40 && target_count < 40);
        }
        ui.set_view(sample_view(false, 40, 0));
        let upd_back = bridge.build_update(&ui.export_hierarchy());
        let row0_after = upd_back
            .nodes
            .iter()
            .find(|(_, n)| n.role() == AkRole::Row && n.row_index() == Some(0))
            .map(|(id, _)| *id)
            .expect("row 0 after return");
        assert_eq!(row0_before, row0_after);

        // 5. ActionRequest -> Ui::perform, modal blocking, and stale target rejection.
        let cb_nid = upd_back
            .nodes
            .iter()
            .find(|(_, n)| n.role() == AkRole::CheckBox)
            .map(|(id, _)| *id)
            .expect("checkbox");
        let activated = bridge.dispatch_request(
            &mut ui,
            ActionRequest {
                action: AkAction::Click,
                target_tree: TreeId::ROOT,
                target_node: cb_nid,
                data: None,
            },
        );
        assert_eq!(activated, Some(ElementId::checkbox("root", "safe")));
        assert_eq!(ui.checkbox_change(activated.unwrap()), Some(true));

        let dlg_nid = upd_back
            .nodes
            .iter()
            .find(|(_, n)| n.role() == AkRole::Dialog)
            .map(|(id, _)| *id)
            .expect("dialog");
        bridge.dispatch_request(
            &mut ui,
            ActionRequest {
                action: AkAction::Click,
                target_tree: TreeId::ROOT,
                target_node: dlg_nid,
                data: None,
            },
        );
        let upd_modal = bridge.build_update(&ui.export_hierarchy());
        let cb_blocked = upd_modal
            .nodes
            .iter()
            .find(|(id, _)| *id == cb_nid)
            .map(|(_, n)| n)
            .expect("blocked checkbox");
        assert!(cb_blocked.is_disabled());
        // Background checkbox click rejected while modal is open.
        assert_eq!(
            bridge.dispatch_request(
                &mut ui,
                ActionRequest {
                    action: AkAction::Click,
                    target_tree: TreeId::ROOT,
                    target_node: cb_nid,
                    data: None,
                }
            ),
            None
        );
        // Invalid NodeId rejected cleanly.
        assert_eq!(
            bridge.dispatch_request(
                &mut ui,
                ActionRequest {
                    action: AkAction::Click,
                    target_tree: TreeId::ROOT,
                    target_node: NodeId(999_999),
                    data: None,
                }
            ),
            None
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn lazy_linux_adapter_skips_updates_when_inactive_and_drops_cleanly() {
        let mut ui = Ui::default();
        ui.set_view(sample_view(false, 40, 0));
        let mut a11y = PlatformAccessibility::new("Lutara Lazy", || {});
        a11y.set_bounds(Rect::new(0, 0, 560, 480), Rect::new(0, 0, 560, 480));
        a11y.update_focus(true);
        // In a headless environment without AT-SPI/Orca, adapter stays inactive and skips tree export.
        let published = a11y.sync_if_active(&ui);
        if !a11y.is_active() {
            assert!(!published);
            assert_eq!(a11y.updates_published(), 0);
        }
        a11y.drain_actions(&mut ui, |_, _| {});
        drop(a11y);
    }

    #[test]
    fn deferred_activation_and_bounded_action_queue_work_portably() {
        use std::sync::atomic::AtomicUsize;

        let wakes = Arc::new(AtomicUsize::new(0));
        let wakes_act = Arc::clone(&wakes);
        let wakes_q = Arc::clone(&wakes);
        let active = Arc::new(AtomicBool::new(false));
        let mut activation = DeferredActivation {
            active: Arc::clone(&active),
            wake: Arc::new(move || {
                wakes_act.fetch_add(1, Ordering::Relaxed);
            }),
        };
        assert!(activation.request_initial_tree().is_none());
        assert!(active.load(Ordering::Acquire));

        let pending = Arc::new(Mutex::new(Vec::new()));
        let mut queue = QueuedActions {
            pending: Arc::clone(&pending),
            wake: Arc::new(move || {
                wakes_q.fetch_add(1, Ordering::Relaxed);
            }),
        };
        for idx in 0..80 {
            queue.do_action(ActionRequest {
                action: AkAction::Click,
                target_tree: TreeId::ROOT,
                target_node: NodeId(idx + 2),
                data: None,
            });
        }
        assert_eq!(pending.lock().unwrap().len(), 64);
        assert_eq!(wakes.load(Ordering::Relaxed), 81);
    }

    #[test]
    fn bridge_exports_attached_drawing_subjects_and_routes_actions() {
        let mut ui = Ui::default();
        ui.set_view(Column::new("plot_root", Rect::new(0, 0, 600, 320)).card(
            lutara_ui::Card::new("Signal Chart", Column::nested("chart_body").height(200)),
        ));
        let (card_target, card_bounds) = {
            let n = ui.semantics().find(|n| n.role == Role::Card).unwrap();
            (n.target, n.bounds)
        };
        let mut drawing = ui.drawing(card_target, 1).unwrap();
        drawing
            .add_labelled(
                lutara_ui::Subject::Series(7),
                card_bounds,
                false,
                Some("Channel A"),
            )
            .unwrap();
        assert!(ui.attach_drawing(drawing));

        let mut bridge = AccessKitBridge::new("Chart Window");
        let upd = bridge.build_update(&ui.export_hierarchy());
        let (sub_id, sub_node) = upd
            .nodes
            .iter()
            .find(|(_, n)| n.role() == AkRole::GraphicsObject)
            .expect("drawing subject exported as GraphicsObject");
        assert_eq!(sub_node.label(), Some("Channel A"));
        assert!(
            !sub_node.is_read_only(),
            "editable card drawing subject should not be marked read_only"
        );
        let sub_id = *sub_id;
        let dispatched = bridge.dispatch_request(
            &mut ui,
            ActionRequest {
                action: AkAction::Click,
                target_tree: TreeId::ROOT,
                target_node: sub_id,
                data: None,
            },
        );
        assert!(dispatched.is_some());
        assert_eq!(
            ui.take_drawing_action(),
            Some((card_target, lutara_ui::Subject::Series(7), true))
        );
    }
}
