//! Backend-independent window decoration contracts, chrome hit-testing,
//! window actions, cursor icons, and explicit platform capability reporting.
use crate::Rect;

/// Platform-neutral mouse cursor icon requested by controls or window chrome.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CursorIcon {
    #[default]
    Default,
    Pointer,
    Text,
    Grab,
    Grabbing,
    EwResize,
    NsResize,
    NeswResize,
    NwseResize,
    Move,
    Crosshair,
    NotAllowed,
    Wait,
    Progress,
}

/// Interactive window resize border edge or corner for custom/borderless chrome.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResizeEdge {
    North,
    South,
    East,
    West,
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
}

/// Preferred side for close/minimize/maximize window control buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ControlsSide {
    /// macOS-style left-aligned window controls.
    Left,
    /// Windows and standard Linux right-aligned window controls.
    #[default]
    Right,
}

/// Live native window presentation and focus state reported by the desktop host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowState {
    pub focused: bool,
    pub maximized: bool,
    pub fullscreen: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            focused: true,
            maximized: false,
            fullscreen: false,
        }
    }
}

/// Application-requested native window lifecycle or chrome action.
///
/// Custom titlebars, traffic-light controls, or application shortcuts enqueue
/// these actions through `Ui::request_window_action` without importing
/// backend windowing types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowAction {
    Close,
    Minimize,
    ToggleMaximize,
    Restore,
    ToggleFullscreen,
    DragWindow,
    DragResize(ResizeEdge),
    ShowSystemMenu([i32; 2]),
}

/// Declarative geometry for custom client-side window chrome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowChrome {
    /// Logical height of the default draggable titlebar strip (`0` disables default strip).
    pub titlebar_height: u16,
    /// Logical thickness of the interactive resize border (`0` disables resize edge hit-testing).
    pub resize_border: u16,
    /// Visual corner radius hint for application-rendered window chrome.
    pub corner_radius: u8,
    /// Preferred side for window control buttons (close, minimize, maximize).
    pub controls_side: ControlsSide,
    /// Optional explicit drag rectangles. When empty, the top `titlebar_height` strip acts as the drag area.
    pub drag_regions: Vec<Rect>,
    /// Non-draggable interactive regions inside the titlebar (tabs, buttons, search bars).
    pub exclude_regions: Vec<Rect>,
}

impl Default for WindowChrome {
    fn default() -> Self {
        Self::new(36)
    }
}

impl WindowChrome {
    pub fn new(titlebar_height: u16) -> Self {
        Self {
            titlebar_height,
            resize_border: 6,
            corner_radius: 0,
            controls_side: ControlsSide::default(),
            drag_regions: Vec::new(),
            exclude_regions: Vec::new(),
        }
    }

    pub fn resize_border(mut self, pixels: u16) -> Self {
        self.resize_border = pixels;
        self
    }

    pub fn corner_radius(mut self, radius: u8) -> Self {
        self.corner_radius = radius;
        self
    }

    pub fn controls_side(mut self, side: ControlsSide) -> Self {
        self.controls_side = side;
        self
    }

    pub fn drag_region(mut self, rect: Rect) -> Self {
        self.drag_regions.push(rect);
        self
    }

    pub fn exclude_region(mut self, rect: Rect) -> Self {
        self.exclude_regions.push(rect);
        self
    }

    /// Hit-test window resize edges in logical window coordinates.
    pub fn hit_resize_edge(&self, window_size: [i32; 2], x: i32, y: i32) -> Option<ResizeEdge> {
        let b = i32::from(self.resize_border);
        let [w, h] = window_size;
        if b <= 0 || w <= 0 || h <= 0 || x < 0 || y < 0 || x >= w || y >= h {
            return None;
        }
        let left = x < b;
        let right = x >= w.saturating_sub(b);
        let top = y < b;
        let bottom = y >= h.saturating_sub(b);
        match (left, right, top, bottom) {
            (true, _, true, _) => Some(ResizeEdge::NorthWest),
            (_, true, true, _) => Some(ResizeEdge::NorthEast),
            (true, _, _, true) => Some(ResizeEdge::SouthWest),
            (_, true, _, true) => Some(ResizeEdge::SouthEast),
            (true, _, _, _) => Some(ResizeEdge::West),
            (_, true, _, _) => Some(ResizeEdge::East),
            (_, _, true, _) => Some(ResizeEdge::North),
            (_, _, _, true) => Some(ResizeEdge::South),
            _ => None,
        }
    }

    /// True if `(x, y)` lies in a draggable titlebar region and is not excluded or on a resize border.
    pub fn is_drag_region(&self, window_size: [i32; 2], x: i32, y: i32) -> bool {
        if self.hit_resize_edge(window_size, x, y).is_some() {
            return false;
        }
        if self.exclude_regions.iter().any(|r| r.contains(x, y)) {
            return false;
        }
        if !self.drag_regions.is_empty() {
            return self.drag_regions.iter().any(|r| r.contains(x, y));
        }
        let th = i32::from(self.titlebar_height);
        th > 0 && x >= 0 && x < window_size[0] && y >= 0 && y < th
    }

    /// Appropriate cursor icon for a window resize edge.
    pub const fn cursor_for_edge(edge: ResizeEdge) -> CursorIcon {
        match edge {
            ResizeEdge::East | ResizeEdge::West => CursorIcon::EwResize,
            ResizeEdge::North | ResizeEdge::South => CursorIcon::NsResize,
            ResizeEdge::NorthWest | ResizeEdge::SouthEast => CursorIcon::NwseResize,
            ResizeEdge::NorthEast | ResizeEdge::SouthWest => CursorIcon::NeswResize,
        }
    }
}

/// Native, borderless, or custom client-side window decoration policy.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum WindowDecorations {
    /// Standard operating-system titlebar and window frame.
    #[default]
    Native,
    /// Frameless window with no OS decorations and no automatic drag/resize hit regions.
    Borderless,
    /// Frameless window with application-rendered chrome backed by native drag, resize,
    /// minimize, maximize, fullscreen, and system-menu actions.
    Custom(WindowChrome),
}

/// Honest, capability-based window chrome support reported for the active host target.
///
/// Capabilities never claim native Windows or macOS verification when running or
/// compiling on Linux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChromeCapabilities {
    pub native_decorations: bool,
    pub borderless: bool,
    pub custom_drag_move: bool,
    pub custom_drag_resize: bool,
    pub system_window_menu: bool,
    pub native_snap_layouts: bool,
    pub platform_traffic_lights: bool,
    pub custom_cursor: bool,
    pub preferred_controls_side: ControlsSide,
    /// True only on platforms natively qualified in this repository (currently Linux X11/Wayland).
    pub qualified_on_current_os: bool,
}

impl ChromeCapabilities {
    /// Baseline compile-time capabilities for the active target OS.
    pub const fn for_target_os() -> Self {
        #[cfg(target_os = "linux")]
        {
            Self {
                native_decorations: true,
                borderless: true,
                custom_drag_move: true,
                custom_drag_resize: true,
                system_window_menu: true,
                native_snap_layouts: false,
                platform_traffic_lights: false,
                custom_cursor: true,
                preferred_controls_side: ControlsSide::Right,
                qualified_on_current_os: true,
            }
        }
        #[cfg(target_os = "macos")]
        {
            Self {
                native_decorations: true,
                borderless: true,
                custom_drag_move: true,
                custom_drag_resize: true,
                system_window_menu: false,
                native_snap_layouts: false,
                platform_traffic_lights: true,
                custom_cursor: true,
                preferred_controls_side: ControlsSide::Left,
                qualified_on_current_os: false,
            }
        }
        #[cfg(target_os = "windows")]
        {
            Self {
                native_decorations: true,
                borderless: true,
                custom_drag_move: true,
                custom_drag_resize: true,
                system_window_menu: true,
                native_snap_layouts: false,
                platform_traffic_lights: false,
                custom_cursor: true,
                preferred_controls_side: ControlsSide::Right,
                qualified_on_current_os: false,
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            Self {
                native_decorations: false,
                borderless: false,
                custom_drag_move: false,
                custom_drag_resize: false,
                system_window_menu: false,
                native_snap_layouts: false,
                platform_traffic_lights: false,
                custom_cursor: false,
                preferred_controls_side: ControlsSide::Right,
                qualified_on_current_os: false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_chrome_resize_and_drag_hit_testing() {
        let chrome = WindowChrome::new(40)
            .resize_border(6)
            .exclude_region(Rect::new(680, 4, 110, 32));
        let size = [800, 600];
        assert_eq!(
            chrome.hit_resize_edge(size, 2, 2),
            Some(ResizeEdge::NorthWest)
        );
        assert_eq!(
            chrome.hit_resize_edge(size, 798, 598),
            Some(ResizeEdge::SouthEast)
        );
        assert_eq!(
            chrome.hit_resize_edge(size, 400, 2),
            Some(ResizeEdge::North)
        );
        assert_eq!(chrome.hit_resize_edge(size, 400, 20), None);
        assert!(chrome.is_drag_region(size, 200, 20));
        assert!(!chrome.is_drag_region(size, 700, 20)); // excluded controls
        assert!(!chrome.is_drag_region(size, 200, 50)); // below titlebar
        assert!(!chrome.is_drag_region(size, 2, 20)); // on West resize edge
        assert_eq!(
            WindowChrome::cursor_for_edge(ResizeEdge::NorthEast),
            CursorIcon::NeswResize
        );
    }

    #[test]
    fn window_state_default_and_compact_size() {
        let state = WindowState::default();
        assert!(state.focused);
        assert!(!state.maximized);
        assert!(!state.fullscreen);
        assert!(std::mem::size_of::<WindowState>() <= 4);
    }
}
