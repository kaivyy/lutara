//! Desktop event translation and shared window lifecycle for GPU and CPU presenters (Linux & Windows).
use std::io;
use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key as NativeKey, ModifiersState, NamedKey};
use winit::window::{Fullscreen, Window, WindowId};

use lutara_core::{
    ActivityKind, ChromeCapabilities, CursorIcon, LifecyclePolicy, Rect, ResourceLifecycle, Scene,
    WindowAction, WindowDecorations,
};
use lutara_ui::__platform;
use lutara_ui::{ElementId, Input, Key, KeyState, ShortcutChord, Ui};

#[path = "input_bridge.rs"]
mod input_bridge;
#[path = "placement.rs"]
pub mod placement;
#[path = "presenter.rs"]
mod presenter;
use input_bridge::{
    fallback_chord_input, is_function_key, is_titlebar_double_click, map_cursor,
    map_primary_shortcut, map_resize_edge, primary_shortcut, query_window_state,
    sanitized_scale_factor,
};
use presenter::{ActivateCb, Live, PaintCb, PresenterKind, Wake};

/// Query honest native window chrome capabilities for the active desktop target.
pub fn platform_chrome_capabilities() -> ChromeCapabilities {
    ChromeCapabilities::for_target_os()
}

/// Open one desktop GPU window. App updates run after dispatch, and the scene
/// is rebuilt only when the UI is dirty.
#[cfg(feature = "desktop-gpu")]
pub fn run_window(
    title: &str,
    size: [u32; 2],
    ui: Ui,
    activate: impl FnMut(ElementId, &mut Ui),
    paint: impl FnMut(&Ui) -> io::Result<Scene>,
    trace: bool,
) -> io::Result<()> {
    run_responsive_window(title, size, ui, activate, |_, _| {}, paint, trace)
}

/// As in [`run_window`], with a layout callback on changes to the logical viewport.
#[cfg(feature = "desktop-gpu")]
pub fn run_responsive_window(
    title: &str,
    size: [u32; 2],
    ui: Ui,
    mut activate: impl FnMut(ElementId, &mut Ui),
    mut resize: impl FnMut(Rect, &mut Ui),
    mut paint: impl FnMut(&Ui) -> io::Result<Scene>,
    trace: bool,
) -> io::Result<()> {
    run_desktop_concrete(
        PresenterKind::Gpu,
        title,
        size,
        WindowDecorations::Native,
        LifecyclePolicy::default(),
        ui,
        &mut activate,
        &mut resize,
        &mut paint,
        trace,
    )
}

/// Open one desktop GPU window with explicit native, borderless, or custom client-side chrome.
#[cfg(feature = "desktop-gpu")]
#[allow(clippy::too_many_arguments)] // Public single-window convenience entry point.
pub fn run_window_with_chrome(
    title: &str,
    size: [u32; 2],
    decorations: WindowDecorations,
    ui: Ui,
    mut activate: impl FnMut(ElementId, &mut Ui),
    mut resize: impl FnMut(Rect, &mut Ui),
    mut paint: impl FnMut(&Ui) -> io::Result<Scene>,
    trace: bool,
) -> io::Result<()> {
    run_desktop_concrete(
        PresenterKind::Gpu,
        title,
        size,
        decorations,
        LifecyclePolicy::default(),
        ui,
        &mut activate,
        &mut resize,
        &mut paint,
        trace,
    )
}

/// Open one desktop GPU window with an explicit [`LifecyclePolicy`] (`EXP-1`), including
/// optional `release_gpu_when_minimized` reclamation while preserving application state.
#[cfg(feature = "desktop-gpu")]
#[allow(clippy::too_many_arguments)]
pub fn run_window_with_lifecycle(
    title: &str,
    size: [u32; 2],
    decorations: WindowDecorations,
    lifecycle: LifecyclePolicy,
    ui: Ui,
    mut activate: impl FnMut(ElementId, &mut Ui),
    mut resize: impl FnMut(Rect, &mut Ui),
    mut paint: impl FnMut(&Ui) -> io::Result<Scene>,
    trace: bool,
) -> io::Result<()> {
    run_desktop_concrete(
        PresenterKind::Gpu,
        title,
        size,
        decorations,
        lifecycle,
        ui,
        &mut activate,
        &mut resize,
        &mut paint,
        trace,
    )
}

/// Open one desktop CPU window using Lutara's shared `lutara_render_cpu::CpuSurface` and stock
/// `softbuffer`. Requires no GPU dependencies.
#[cfg(feature = "desktop-cpu")]
pub fn run_cpu_window(
    title: &str,
    size: [u32; 2],
    ui: Ui,
    activate: impl FnMut(ElementId, &mut Ui),
    paint: impl FnMut(&Ui) -> io::Result<Scene>,
    trace: bool,
) -> io::Result<()> {
    run_responsive_cpu_window(title, size, ui, activate, |_, _| {}, paint, trace)
}

/// As in [`run_cpu_window`], with a layout callback on changes to the logical viewport.
#[cfg(feature = "desktop-cpu")]
pub fn run_responsive_cpu_window(
    title: &str,
    size: [u32; 2],
    ui: Ui,
    mut activate: impl FnMut(ElementId, &mut Ui),
    mut resize: impl FnMut(Rect, &mut Ui),
    mut paint: impl FnMut(&Ui) -> io::Result<Scene>,
    trace: bool,
) -> io::Result<()> {
    run_desktop_concrete(
        PresenterKind::Cpu,
        title,
        size,
        WindowDecorations::Native,
        LifecyclePolicy::default(),
        ui,
        &mut activate,
        &mut resize,
        &mut paint,
        trace,
    )
}

/// Open one desktop CPU window with explicit native, borderless, or custom client-side chrome.
#[cfg(feature = "desktop-cpu")]
#[allow(clippy::too_many_arguments)] // Public single-window convenience entry point.
pub fn run_cpu_window_with_chrome(
    title: &str,
    size: [u32; 2],
    decorations: WindowDecorations,
    ui: Ui,
    mut activate: impl FnMut(ElementId, &mut Ui),
    mut resize: impl FnMut(Rect, &mut Ui),
    mut paint: impl FnMut(&Ui) -> io::Result<Scene>,
    trace: bool,
) -> io::Result<()> {
    run_desktop_concrete(
        PresenterKind::Cpu,
        title,
        size,
        decorations,
        LifecyclePolicy::default(),
        ui,
        &mut activate,
        &mut resize,
        &mut paint,
        trace,
    )
}

/// Open one desktop CPU window with an explicit [`LifecyclePolicy`] (`EXP-1`).
#[cfg(feature = "desktop-cpu")]
#[allow(clippy::too_many_arguments)]
pub fn run_cpu_window_with_lifecycle(
    title: &str,
    size: [u32; 2],
    decorations: WindowDecorations,
    lifecycle: LifecyclePolicy,
    ui: Ui,
    mut activate: impl FnMut(ElementId, &mut Ui),
    mut resize: impl FnMut(Rect, &mut Ui),
    mut paint: impl FnMut(&Ui) -> io::Result<Scene>,
    trace: bool,
) -> io::Result<()> {
    run_desktop_concrete(
        PresenterKind::Cpu,
        title,
        size,
        decorations,
        lifecycle,
        ui,
        &mut activate,
        &mut resize,
        &mut paint,
        trace,
    )
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn run_desktop_concrete(
    presenter: PresenterKind,
    title: &str,
    size: [u32; 2],
    decorations: WindowDecorations,
    lifecycle_policy: LifecyclePolicy,
    ui: Ui,
    activate: &mut dyn FnMut(ElementId, &mut Ui),
    resize: &mut dyn FnMut(Rect, &mut Ui),
    paint: &mut dyn FnMut(&Ui) -> io::Result<Scene>,
    trace: bool,
) -> io::Result<()> {
    let event_loop = EventLoop::<Wake>::with_user_event()
        .build()
        .map_err(io::Error::other)?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = Desktop {
        presenter,
        resize,
        pointer: None,
        bounds: None,
        title,
        size,
        initial_position: None,
        decorations,
        lifecycle_policy,
        single_window: true,
        close_requested: false,
        closing: false,
        ui,
        activate: ActivateCb::Borrowed(activate),
        paint: PaintCb::Borrowed(paint),
        trace,
        proxy: event_loop.create_proxy(),
        live: None,
        error: None,
        requests: 0,
        redraws: 0,
        submissions: 0,
        presentation_requests: 0,
        coalesced_cursor_moves: 0,
        gpu_releases: 0,
        gpu_restores: 0,
    };
    event_loop.run_app(&mut app).map_err(io::Error::other)?;
    app.error
        .map_or(Ok(()), |error| Err(io::Error::other(error)))
}

type PointerObserver<'a> = &'a mut dyn FnMut(Input<'_>, &mut Ui);

struct Desktop<'a> {
    presenter: PresenterKind,
    resize: &'a mut dyn FnMut(Rect, &mut Ui),
    pointer: Option<PointerObserver<'a>>,
    bounds: Option<Rect>,
    title: &'a str,
    size: [u32; 2],
    initial_position: Option<[i32; 2]>,
    decorations: WindowDecorations,
    lifecycle_policy: LifecyclePolicy,
    single_window: bool,
    close_requested: bool,
    closing: bool,
    ui: Ui,
    activate: ActivateCb<'a>,
    paint: PaintCb<'a>,
    trace: bool,
    proxy: EventLoopProxy<Wake>,
    live: Option<Live>,
    error: Option<String>,
    requests: u64,
    redraws: u64,
    submissions: u64,
    presentation_requests: u64,
    coalesced_cursor_moves: u64,
    gpu_releases: u64,
    gpu_restores: u64,
}

#[cfg(feature = "accessibility")]
use placement::window_logical_bounds;

impl Desktop<'_> {
    fn sync_ime(&mut self) {
        let ime_now = __platform::ime_allowed(&self.ui);
        let ime_area = self.ui.ime_cursor_area();
        if let Some(live) = &mut self.live {
            if live.ime_allowed != ime_now {
                live.ime_allowed = ime_now;
                live.window.set_ime_allowed(ime_now);
            }
            if live.ime_area != ime_area {
                live.ime_area = ime_area;
                if let Some(area) = ime_area {
                    let [al, at, ar, ab] = area.edges();
                    live.window.set_ime_cursor_area(
                        LogicalPosition::new(al, at),
                        LogicalSize::new(
                            ar.saturating_sub(al).max(1),
                            ab.saturating_sub(at).max(1),
                        ),
                    );
                }
            }
        }
    }

    fn sync_accessibility(&mut self) {
        #[cfg(feature = "accessibility")]
        if let Some(live) = &mut self.live {
            live.a11y.sync_if_active(&self.ui);
        }
    }

    fn sync_cursor(&mut self) {
        let next = if let Some(live) = &self.live
            && live.cursor.is_some()
            && let WindowDecorations::Custom(chrome) = &self.decorations
            && let Some(edge) = {
                let (x, y) = live.cursor_position();
                chrome.hit_resize_edge(live.logical_window_size(), x, y)
            } {
            lutara_core::WindowChrome::cursor_for_edge(edge)
        } else {
            __platform::cursor(&self.ui)
        };
        if let Some(live) = &mut self.live
            && live.active_cursor != next
        {
            live.active_cursor = next;
            live.window.set_cursor(map_cursor(next));
            if self.trace {
                eprintln!("cursor {next:?}");
            }
        }
    }

    pub(super) fn take_close_requested(&mut self) -> bool {
        std::mem::take(&mut self.close_requested)
    }

    fn sync_window_state(&mut self, focused_override: Option<bool>) {
        if let Some(live) = &mut self.live {
            let focused = focused_override.unwrap_or_else(|| live.window.has_focus());
            if __platform::set_window_state(&mut self.ui, query_window_state(&live.window, focused))
            {
                live.window_state_changed = true;
            }
        }
    }

    pub(super) fn close_live(&mut self, dispatch_cancel: bool) {
        if dispatch_cancel && self.live.is_some() {
            self.dispatch(Input::Cancel);
        }
        self.closing = true;
        self.bounds = None;
        let Some(mut live) = self.live.take() else {
            return;
        };
        #[cfg(feature = "accessibility")]
        let a11y_stats = (live.a11y.is_active(), live.a11y.updates_published());
        // Deterministic destruction order: release presenter/surface, then scene, then window.
        live.pending_hover = None;
        live.motion_clock = None;
        live.renderer_token = None;
        drop(live.renderer.take());
        drop(live.scene.take());
        drop(live);
        if self.trace {
            #[cfg(feature = "accessibility")]
            eprintln!(
                "accessibility active={} updates_published={}",
                a11y_stats.0, a11y_stats.1
            );
            eprintln!("resources released window_state=true");
            eprintln!(
                "closed self_redraws={} redraws={} submissions={} presentation_requests={} coalesced_cursor_moves={} gpu_releases={} gpu_restores={}",
                self.requests,
                self.redraws,
                self.submissions,
                self.presentation_requests,
                self.coalesced_cursor_moves,
                self.gpu_releases,
                self.gpu_restores
            );
        }
    }

    fn apply_window_action(&mut self, event_loop: &ActiveEventLoop) -> bool {
        let Some(action) = __platform::take_window_action(&mut self.ui) else {
            return false;
        };
        if self.trace {
            eprintln!("window_action {action:?}");
        }
        let Some(live) = &self.live else {
            if matches!(action, WindowAction::Close) {
                if self.single_window {
                    self.close_live(false);
                    event_loop.exit();
                } else {
                    self.close_requested = true;
                }
                return true;
            }
            return false;
        };
        match action {
            WindowAction::Close => {
                if self.single_window {
                    self.close_live(true);
                    event_loop.exit();
                } else {
                    self.close_requested = true;
                }
                return true;
            }
            WindowAction::Minimize => live.window.set_minimized(true),
            WindowAction::ToggleMaximize => {
                live.window.set_maximized(!live.window.is_maximized());
                self.sync_window_state(None);
            }
            WindowAction::Restore => {
                live.window.set_fullscreen(None);
                live.window.set_maximized(false);
                self.sync_window_state(None);
            }
            WindowAction::ToggleFullscreen => {
                if live.window.fullscreen().is_some() {
                    live.window.set_fullscreen(None);
                } else {
                    live.window
                        .set_fullscreen(Some(Fullscreen::Borderless(None)));
                }
                self.sync_window_state(None);
            }
            WindowAction::DragWindow => {
                let _ = live.window.drag_window();
            }
            WindowAction::DragResize(edge) => {
                let _ = live.window.drag_resize_window(map_resize_edge(edge));
            }
            WindowAction::ShowSystemMenu([x, y]) => {
                live.window.show_window_menu(LogicalPosition::new(x, y));
            }
        }
        false
    }

    fn dispatch(&mut self, input: Input<'_>) {
        if matches!(
            input,
            Input::PointerDown { .. }
                | Input::PointerMove { .. }
                | Input::PointerUp { .. }
                | Input::PointerLeave
                | Input::Wheel { .. }
                | Input::WheelX { .. }
                | Input::Touch { .. }
                | Input::Pinch { .. }
                | Input::Rotate { .. }
                | Input::Pan { .. }
                | Input::DoubleTap { .. }
                | Input::MouseButton { .. }
                | Input::Pen { .. }
                | Input::FileHover(_)
                | Input::FileHoverCancel
                | Input::Cancel
        ) && let Some(handler) = self.pointer.as_mut()
        {
            handler(
                if __platform::handles_escape(&self.ui) {
                    Input::Cancel
                } else {
                    input
                },
                &mut self.ui,
            )
        }
        let is_pointer_move = matches!(input, Input::PointerMove { .. });
        let activated = self.ui.dispatch(input);
        let ui_changed = activated.is_some() || self.ui.needs_redraw();
        if let Some(id) = activated {
            self.activate.call(id, &mut self.ui);
            if self.trace {
                eprintln!("activation {id:?}");
            }
        }
        self.sync_ime();
        self.sync_cursor();
        if !is_pointer_move || ui_changed {
            self.sync_accessibility();
        }
    }

    fn stop(&mut self, event_loop: &ActiveEventLoop, error: String) {
        self.error = Some(error);
        self.close_live(false);
        event_loop.exit();
    }

    fn flush_pending_hover(&mut self) {
        let next = {
            let Some(live) = &mut self.live else { return };
            let Some(pos) = live.pending_hover.take() else {
                return;
            };
            live.cursor = Some(pos);
            let logical = live.cursor_position();
            if live.last_dispatched_cursor == Some(logical) {
                None
            } else {
                live.last_dispatched_cursor = Some(logical);
                live.lifecycle
                    .record_activity(ActivityKind::UserInput, Instant::now());
                Some(logical)
            }
        };
        if let Some((x, y)) = next {
            self.dispatch(Input::PointerMove { x, y });
        }
    }

    fn apply_lifecycle_action(&mut self, action: lutara_core::LifecycleAction) {
        let Some(live) = &mut self.live else { return };
        if let Some(tier) = action.trim_tier
            && let Some(renderer) = &mut live.renderer
        {
            renderer.apply_rest_tier(tier);
            if tier >= lutara_core::RestTier::GiveBackAll {
                live.scene = None;
            }
            if self.trace {
                eprintln!(
                    "lifecycle trim_tier={tier:?} generation={}",
                    action.generation
                );
            }
        }
        if action.release_gpu && live.renderer.take().is_some() {
            live.renderer_token = None;
            live.scene = None;
            self.gpu_releases += 1;
            if self.trace {
                eprintln!(
                    "lifecycle gpu_released=true generation={} gpu_releases={}",
                    action.generation, self.gpu_releases
                );
            }
        }
    }

    fn redraw(&mut self) -> Result<(), String> {
        if self.closing {
            return Ok(());
        }
        let live = self.live.as_mut().expect("live window");
        live.redraw_queued = false;
        self.redraws += 1;
        if !live.drawable() {
            return Ok(());
        }
        if live.renderer.is_none() {
            let proxy = self.proxy.clone();
            let token = presenter::next_presenter_token();
            let restored = self.presenter.create(
                Arc::clone(&live.window),
                token,
                Box::new(move |detail| {
                    let _ = proxy.send_event(Wake::Error(token, detail));
                }),
                self.trace,
            )?;
            live.renderer = Some(restored);
            live.renderer_token = Some(token);
            live.scene = None;
            live.viewport_changed = true;
            self.gpu_restores += 1;
            if self.trace {
                eprintln!(
                    "lifecycle gpu_restored=true token={token} gpu_restores={}",
                    self.gpu_restores
                );
            }
        }
        let cached_size = (live.inner_size.width, live.inner_size.height);
        let cached_scale = live.scale_factor();
        if live.viewport_changed || live.window_state_changed {
            let size = live.inner_size.to_logical::<u32>(cached_scale);
            let bounds = Rect::new(0, 0, size.width as i32, size.height as i32);
            if self.bounds != Some(bounds) || live.window_state_changed {
                self.bounds = Some(bounds);
                (self.resize)(bounds, &mut self.ui);
                self.sync_ime();
                self.sync_accessibility();
            }
            if let Some(live) = &mut self.live {
                live.viewport_changed = false;
                live.window_state_changed = false;
            }
        }
        let live = self.live.as_mut().expect("live window");
        let renderer = live.renderer.as_mut().expect("active presenter");
        if self.ui.take_redraw() || live.scene.is_none() {
            if let Some(scene) = &mut live.scene
                && __platform::refresh_motion(&self.ui, scene)
            {
                renderer.motion_changed(scene);
            } else {
                live.scene = Some(self.paint.call(&self.ui).map_err(|e| e.to_string())?);
                renderer.scene_changed();
            }
        }
        if renderer.draw_sized(
            &live.window,
            live.scene.as_ref().expect("committed scene"),
            cached_size,
            cached_scale,
        )? {
            self.submissions += 1;
            self.presentation_requests += 1;
            if self.trace {
                eprintln!(
                    "frame redraws={} submissions={} presentation_requests={} size={}x{} scale={}",
                    self.redraws,
                    self.submissions,
                    self.presentation_requests,
                    cached_size.0,
                    cached_size.1,
                    cached_scale
                );
            }
        }
        Ok(())
    }
}

impl ApplicationHandler<Wake> for Desktop<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.live.is_some() {
            return;
        }
        #[allow(unused_mut)]
        let mut attrs = Window::default_attributes()
            .with_title(self.title)
            .with_decorations(matches!(self.decorations, WindowDecorations::Native))
            .with_inner_size(LogicalSize::new(self.size[0], self.size[1]));
        if let Some(lp) =
            placement::resolve_event_loop_position(event_loop, self.initial_position, self.size)
        {
            attrs = attrs.with_position(lp);
        }
        #[cfg(all(target_os = "windows", feature = "accessibility"))]
        {
            // accesskit_windows::SubclassingAdapter panics if attached to an already-visible HWND.
            attrs = attrs.with_visible(false);
        }
        let wants_gpu_alpha = self.presenter.is_gpu()
            && matches!(&self.decorations, WindowDecorations::Custom(c) if c.corner_radius > 0);
        let window_res = if wants_gpu_alpha {
            event_loop
                .create_window(attrs.clone().with_transparent(true))
                .or_else(|_| event_loop.create_window(attrs))
        } else {
            event_loop.create_window(attrs)
        };
        let window = match window_res {
            Ok(window) => Arc::new(window),
            Err(error) => return self.stop(event_loop, format!("create native window: {error}")),
        };
        let initial_scale = sanitized_scale_factor(window.scale_factor());
        let initial_inner_size = window.inner_size();
        let _ = __platform::set_window_state(
            &mut self.ui,
            query_window_state(&window, window.has_focus()),
        );
        let init_pos = window.outer_position().ok().map(|p| {
            let lp = p.to_logical::<f64>(initial_scale);
            [lp.x.round() as i32, lp.y.round() as i32]
        });
        let _ = __platform::set_window_position(&mut self.ui, init_pos);
        let ime_allowed = __platform::ime_allowed(&self.ui);
        let ime_area = self.ui.ime_cursor_area();
        window.set_ime_allowed(ime_allowed);
        if let Some(area) = ime_area {
            let [al, at, ar, ab] = area.edges();
            window.set_ime_cursor_area(
                LogicalPosition::new(al, at),
                LogicalSize::new(ar.saturating_sub(al).max(1), ab.saturating_sub(at).max(1)),
            );
        }
        #[cfg(feature = "accessibility")]
        let a11y = {
            let a11y_proxy = self.proxy.clone();
            let mut a11y = match crate::accessibility::PlatformAccessibility::new_for_window(
                &window,
                self.title,
                move || {
                    let _ = a11y_proxy.send_event(Wake::Accessibility);
                },
            ) {
                Ok(a11y) => a11y,
                Err(error) => return self.stop(event_loop, error),
            };
            let (outer, inner) = window_logical_bounds(&window, initial_inner_size, initial_scale);
            a11y.set_bounds(outer, inner);
            a11y.update_focus(window.has_focus());
            a11y
        };
        let now = Instant::now();
        let lifecycle = ResourceLifecycle::new(self.lifecycle_policy, now);
        let token = presenter::next_presenter_token();
        let proxy = self.proxy.clone();
        let renderer = match self.presenter.create(
            Arc::clone(&window),
            token,
            Box::new(move |detail| {
                let _ = proxy.send_event(Wake::Error(token, detail));
            }),
            self.trace,
        ) {
            Ok(renderer) => renderer,
            Err(error) => return self.stop(event_loop, error),
        };
        #[cfg(all(target_os = "windows", feature = "accessibility"))]
        window.set_visible(true);
        self.closing = false;
        self.live = Some(Live {
            motion_clock: None,
            renderer: Some(renderer),
            lifecycle,
            renderer_token: Some(token),
            window,
            inner_size: initial_inner_size,
            scale_factor: initial_scale,
            scene: None,
            cursor: None,
            pending_hover: None,
            last_dispatched_cursor: None,
            pointer_pressed: false,
            active_cursor: CursorIcon::Default,
            modifiers: ModifiersState::empty(),
            redraw_queued: false,
            viewport_changed: true,
            window_state_changed: false,
            last_titlebar_click: None,
            occluded: false,
            ime_allowed,
            ime_area,
            #[cfg(feature = "native-clipboard")]
            clipboard: crate::clipboard::LazyClipboard::new(),
            #[cfg(feature = "accessibility")]
            a11y,
        });
        self.ui.invalidate();
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.close_live(true);
        self.closing = false;
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, message: Wake) {
        if self.closing || event_loop.exiting() {
            return;
        }
        match message {
            Wake::Error(token, error) => {
                if self
                    .live
                    .as_ref()
                    .is_some_and(|l| l.matches_error_token(token))
                {
                    self.stop(event_loop, error);
                }
            }
            #[cfg(feature = "accessibility")]
            Wake::Accessibility => {
                if let Some(live) = &mut self.live {
                    let (outer, inner) =
                        window_logical_bounds(&live.window, live.inner_size, live.scale_factor());
                    live.a11y.set_bounds(outer, inner);
                    let activate = &mut self.activate;
                    let ui = &mut self.ui;
                    let trace = self.trace;
                    live.a11y.drain_actions(ui, |id, ui| {
                        activate.call(id, ui);
                        if trace {
                            eprintln!("accessibility activation {id:?}");
                        }
                    });
                }
                self.sync_ime();
                self.sync_cursor();
                self.sync_accessibility();
                self.apply_window_action(event_loop);
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.closing || event_loop.exiting() {
            return;
        }
        let Some(live) = &mut self.live else { return };
        if id != live.window.id() {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                self.close_live(true);
                event_loop.exit();
                return;
            }
            WindowEvent::Destroyed => {
                self.close_live(false);
                event_loop.exit();
                return;
            }
            WindowEvent::Resized(size) if !input_bridge::drawable_size(size.width, size.height) => {
                live.inner_size = size;
                live.pending_hover = None;
                let action = live.lifecycle.on_minimized(Instant::now());
                live.viewport_changed = true;
                self.apply_lifecycle_action(action);
            }
            WindowEvent::Resized(size) => {
                live.inner_size = size;
                let now = Instant::now();
                if live.lifecycle.is_minimized() && !live.occluded {
                    let _ = live.lifecycle.on_restored(now);
                } else {
                    live.lifecycle.record_activity(ActivityKind::UserInput, now);
                }
                live.viewport_changed = true;
                self.sync_window_state(None);
                #[cfg(feature = "accessibility")]
                if let Some(live) = &mut self.live
                    && live.a11y.is_active()
                {
                    let (outer, inner) =
                        window_logical_bounds(&live.window, live.inner_size, live.scale_factor());
                    live.a11y.set_bounds(outer, inner);
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                live.scale_factor = sanitized_scale_factor(scale_factor);
                let now = Instant::now();
                if live.lifecycle.is_minimized() && !live.occluded {
                    let _ = live.lifecycle.on_restored(now);
                } else {
                    live.lifecycle.record_activity(ActivityKind::UserInput, now);
                }
                live.viewport_changed = true;
                self.sync_window_state(None);
                #[cfg(feature = "accessibility")]
                if let Some(live) = &mut self.live
                    && live.a11y.is_active()
                {
                    let (outer, inner) =
                        window_logical_bounds(&live.window, live.inner_size, live.scale_factor());
                    live.a11y.set_bounds(outer, inner);
                }
                if let Some(live) = &mut self.live
                    && live.cursor.is_some()
                {
                    let (x, y) = live.cursor_position();
                    live.last_dispatched_cursor = Some((x, y));
                    self.dispatch(Input::PointerMove { x, y });
                }
            }
            WindowEvent::Moved(pos) => {
                live.last_titlebar_click = None;
                let lp = pos.to_logical::<f64>(live.scale_factor());
                let _ = __platform::set_window_position(
                    &mut self.ui,
                    Some([lp.x.round() as i32, lp.y.round() as i32]),
                );
                #[cfg(feature = "accessibility")]
                if live.a11y.is_active() {
                    let (outer, inner) =
                        window_logical_bounds(&live.window, live.inner_size, live.scale_factor());
                    live.a11y.set_bounds(outer, inner);
                }
            }
            WindowEvent::Occluded(occluded) => {
                live.occluded = occluded;
                let now = Instant::now();
                if occluded {
                    live.pending_hover = None;
                    let action = live.lifecycle.on_minimized(now);
                    self.apply_lifecycle_action(action);
                } else if input_bridge::drawable_size(live.inner_size.width, live.inner_size.height)
                {
                    let _ = live.lifecycle.on_restored(now);
                    live.viewport_changed = true;
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if position.x.is_finite() && position.y.is_finite() {
                    let dragging = live.pointer_pressed
                        || self.pointer.is_some()
                        || __platform::is_pointer_dragging(&self.ui);
                    if dragging {
                        live.pending_hover = None;
                        live.cursor = Some(position);
                        let (x, y) = live.cursor_position();
                        live.last_dispatched_cursor = Some((x, y));
                        live.lifecycle
                            .record_activity(ActivityKind::UserInput, Instant::now());
                        self.dispatch(Input::PointerMove { x, y });
                    } else {
                        if live.pending_hover.replace(position).is_some() {
                            self.coalesced_cursor_moves += 1;
                        }
                        live.cursor = Some(position);
                    }
                }
            }
            WindowEvent::HoveredFile(path) if live.drawable() => {
                self.flush_pending_hover();
                if let Some(live) = &mut self.live {
                    live.lifecycle
                        .record_activity(ActivityKind::UserInput, Instant::now());
                }
                self.dispatch(Input::file_hover(&path));
            }
            WindowEvent::HoveredFileCancelled => {
                live.lifecycle
                    .record_activity(ActivityKind::UserInput, Instant::now());
                self.dispatch(Input::FileHoverCancel);
            }
            WindowEvent::Touch(touch) if live.drawable() => {
                self.flush_pending_hover();
                let scale = {
                    let Some(live) = &mut self.live else { return };
                    live.lifecycle
                        .record_activity(ActivityKind::UserInput, Instant::now());
                    live.scale_factor()
                };
                if let Some(input) = input_bridge::map_touch_to_input(&touch, scale) {
                    self.dispatch(input);
                }
            }
            WindowEvent::PinchGesture { delta, phase, .. } if live.drawable() => {
                self.flush_pending_hover();
                let (x, y) = {
                    let Some(live) = &mut self.live else { return };
                    live.lifecycle
                        .record_activity(ActivityKind::UserInput, Instant::now());
                    live.cursor_position()
                };
                self.dispatch(input_bridge::map_pinch(x, y, delta, phase));
            }
            WindowEvent::RotationGesture { delta, phase, .. } if live.drawable() => {
                self.flush_pending_hover();
                let (x, y) = {
                    let Some(live) = &mut self.live else { return };
                    live.lifecycle
                        .record_activity(ActivityKind::UserInput, Instant::now());
                    live.cursor_position()
                };
                self.dispatch(input_bridge::map_rotation(x, y, delta, phase));
            }
            WindowEvent::PanGesture { delta, phase, .. } if live.drawable() => {
                self.flush_pending_hover();
                let (x, y, scale) = {
                    let Some(live) = &mut self.live else { return };
                    live.lifecycle
                        .record_activity(ActivityKind::UserInput, Instant::now());
                    let (x, y) = live.cursor_position();
                    (x, y, live.scale_factor())
                };
                self.dispatch(input_bridge::map_pan(x, y, delta, scale, phase));
            }
            WindowEvent::DoubleTapGesture { .. } if live.drawable() => {
                self.flush_pending_hover();
                let (x, y) = {
                    let Some(live) = &mut self.live else { return };
                    live.lifecycle
                        .record_activity(ActivityKind::UserInput, Instant::now());
                    live.cursor_position()
                };
                self.dispatch(Input::double_tap(x, y));
            }
            WindowEvent::MouseInput {
                state,
                button:
                    button @ (MouseButton::Middle
                    | MouseButton::Back
                    | MouseButton::Forward
                    | MouseButton::Other(_)),
                ..
            } => {
                self.flush_pending_hover();
                let (x, y) = {
                    let Some(live) = &mut self.live else { return };
                    live.lifecycle
                        .record_activity(ActivityKind::UserInput, Instant::now());
                    live.cursor_position()
                };
                self.dispatch(Input::mouse_button(
                    input_bridge::map_mouse_button(button),
                    state == ElementState::Pressed,
                    x,
                    y,
                ));
            }
            WindowEvent::DroppedFile(path) if live.drawable() => {
                self.flush_pending_hover();
                if let Some(live) = &mut self.live {
                    live.lifecycle
                        .record_activity(ActivityKind::UserInput, Instant::now());
                }
                if let Some(id) = __platform::propose_dropped_file(&mut self.ui, path) {
                    self.activate.call(id, &mut self.ui);
                    let _ = self.ui.take_dropped_file(id);
                    self.sync_ime();
                    self.sync_cursor();
                    self.sync_accessibility();
                }
            }
            WindowEvent::Ime(Ime::Preedit(text, cursor)) => {
                live.lifecycle
                    .record_activity(ActivityKind::UserInput, Instant::now());
                self.dispatch(Input::PreeditRange {
                    text: &text,
                    cursor,
                });
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                live.lifecycle
                    .record_activity(ActivityKind::UserInput, Instant::now());
                self.dispatch(Input::Text(&text));
            }
            WindowEvent::Ime(Ime::Disabled) => self.dispatch(Input::Preedit("")),
            WindowEvent::MouseWheel { delta, .. } => {
                self.flush_pending_hover();
                let Some(live) = &mut self.live else { return };
                live.lifecycle
                    .record_activity(ActivityKind::UserInput, Instant::now());
                let (x, y) = live.cursor_position();
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(cols, lines) => {
                        (-f64::from(cols) * 24., -f64::from(lines) * 24.)
                    }
                    MouseScrollDelta::PixelDelta(p) => {
                        (-p.x / live.scale_factor(), -p.y / live.scale_factor())
                    }
                };
                let dx = dx.round() as i32;
                let dy = dy.round() as i32;
                if dx != 0 {
                    self.dispatch(Input::WheelX { x, y, delta: dx });
                }
                if dy != 0 || dx == 0 {
                    self.dispatch(Input::Wheel { x, y, delta: dy });
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => {
                self.flush_pending_hover();
                let Some(live) = &mut self.live else { return };
                live.lifecycle
                    .record_activity(ActivityKind::UserInput, Instant::now());
                let (x, y) = live.cursor_position();
                let win_size = live.logical_window_size();
                if let WindowDecorations::Custom(chrome) = &self.decorations
                    && !__platform::hit_test(&self.ui, x, y)
                    && chrome.is_drag_region(win_size, x, y)
                {
                    live.window.show_window_menu(LogicalPosition::new(x, y));
                    return;
                }
                self.dispatch(Input::Context { x, y });
            }
            WindowEvent::CursorLeft { .. } => {
                live.pending_hover = None;
                live.cursor = None;
                live.last_dispatched_cursor = None;
                self.dispatch(Input::PointerLeave);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                self.flush_pending_hover();
                let Some(live) = &mut self.live else { return };
                live.pointer_pressed = state == ElementState::Pressed;
                let now = Instant::now();
                live.lifecycle.record_activity(ActivityKind::UserInput, now);
                if state == ElementState::Pressed
                    && let WindowDecorations::Custom(chrome) = &self.decorations
                {
                    let (x, y) = live.cursor_position();
                    let win_size = live.logical_window_size();
                    if let Some(edge) = chrome.hit_resize_edge(win_size, x, y) {
                        live.last_titlebar_click = None;
                        let _ = live.window.drag_resize_window(map_resize_edge(edge));
                        return;
                    }
                    if !__platform::hit_test(&self.ui, x, y)
                        && chrome.is_drag_region(win_size, x, y)
                    {
                        if is_titlebar_double_click(live.last_titlebar_click, now, (x, y)) {
                            live.last_titlebar_click = None;
                            if live.window.fullscreen().is_some() {
                                live.window.set_fullscreen(None);
                            } else {
                                live.window.set_maximized(!live.window.is_maximized());
                            }
                            self.sync_window_state(None);
                        } else {
                            live.last_titlebar_click = Some((now, (x, y)));
                            let _ = live.window.drag_window();
                        }
                        return;
                    }
                }
                if state == ElementState::Pressed {
                    live.last_titlebar_click = None;
                }
                let input = live.pointer(state);
                self.dispatch(input);
            }
            WindowEvent::Focused(focused) => {
                #[cfg(feature = "accessibility")]
                live.a11y.update_focus(focused);
                if focused {
                    live.lifecycle
                        .record_activity(ActivityKind::UserInput, Instant::now());
                } else {
                    live.pending_hover = None;
                    live.cursor = None;
                    live.last_dispatched_cursor = None;
                    live.pointer_pressed = false;
                    live.last_titlebar_click = None;
                    live.modifiers = ModifiersState::empty();
                    self.dispatch(Input::Cancel);
                }
                self.sync_window_state(Some(focused));
            }
            WindowEvent::ModifiersChanged(modifiers) => live.modifiers = modifiers.state(),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => {
                self.flush_pending_hover();
                let Some(live) = &mut self.live else { return };
                live.lifecycle
                    .record_activity(ActivityKind::UserInput, Instant::now());
                let state = match (event.state, event.repeat) {
                    (ElementState::Released, _) => KeyState::Up,
                    (ElementState::Pressed, true) => KeyState::Repeat,
                    (ElementState::Pressed, false) => KeyState::Down,
                };
                let editing = __platform::is_editing_text(&self.ui);

                let shortcut = live.modifiers.control_key()
                    || live.modifiers.super_key()
                    || live.modifiers.alt_key();
                let key = match &event.logical_key {
                    NativeKey::Named(NamedKey::Escape)
                        if __platform::handles_escape(&self.ui) && state == KeyState::Down =>
                    {
                        if __platform::dragging_slider(&self.ui) {
                            self.dispatch(Input::Cancel)
                        } else {
                            self.dispatch(Input::Key(Key::Escape, state))
                        }
                        return;
                    }
                    NativeKey::Character(c) if primary_shortcut(live.modifiers) => {
                        #[cfg(feature = "native-clipboard")]
                        if editing && c.eq_ignore_ascii_case("v") {
                            if state != KeyState::Up {
                                match live.clipboard.get_text() {
                                    Ok(text) => self.dispatch(Input::Paste(&text)),
                                    Err(err) if self.trace => {
                                        eprintln!("clipboard read skipped: {err}")
                                    }
                                    Err(_) => {}
                                }
                            }
                            return;
                        }
                        let Some(k) = map_primary_shortcut(
                            c,
                            editing,
                            live.modifiers.shift_key(),
                            cfg!(target_os = "macos"),
                        ) else {
                            if let Some(inp) =
                                fallback_chord_input(&event.logical_key, live.modifiers, state)
                            {
                                self.dispatch(inp);
                            }
                            return;
                        };
                        if matches!(k, Key::Undo | Key::Redo) && state == KeyState::Up {
                            return;
                        }
                        k
                    }
                    NativeKey::Named(NamedKey::PageUp) => Key::PageUp,
                    NativeKey::Named(NamedKey::PageDown) => Key::PageDown,
                    NativeKey::Named(NamedKey::Escape) if state == KeyState::Down => {
                        if __platform::has_escape_shortcut(&self.ui) {
                            self.dispatch(Input::chord(ShortcutChord::escape(), state));
                        } else {
                            self.close_live(true);
                            event_loop.exit();
                        }
                        return;
                    }
                    NativeKey::Named(k) if is_function_key(k) => {
                        if let Some(inp) =
                            fallback_chord_input(&event.logical_key, live.modifiers, state)
                        {
                            self.dispatch(inp);
                        }
                        return;
                    }
                    NativeKey::Named(NamedKey::Tab) if live.modifiers.shift_key() => Key::BackTab,
                    NativeKey::Named(NamedKey::Tab) => Key::Tab,
                    NativeKey::Named(NamedKey::Enter) => Key::Enter,
                    NativeKey::Named(NamedKey::ArrowLeft) if !shortcut => Key::ArrowLeft,
                    NativeKey::Named(NamedKey::ArrowRight) if !shortcut => Key::ArrowRight,
                    NativeKey::Named(NamedKey::ArrowUp) if !shortcut => Key::ArrowUp,
                    NativeKey::Named(NamedKey::ArrowDown) if !shortcut => Key::ArrowDown,
                    NativeKey::Named(NamedKey::Home) if !shortcut => Key::Home,
                    NativeKey::Named(NamedKey::End) if !shortcut => Key::End,
                    NativeKey::Named(NamedKey::Backspace) if editing && !shortcut => Key::Backspace,
                    NativeKey::Named(NamedKey::Delete) if editing && !shortcut => Key::Delete,
                    NativeKey::Named(NamedKey::Space) if !editing => Key::Space,
                    NativeKey::Character(c) if !editing && c.as_str() == " " => Key::Space,
                    _ => {
                        if editing
                            && !shortcut
                            && state != KeyState::Up
                            && let Some(text) = event.text.as_deref()
                        {
                            self.dispatch(Input::Text(text));
                        }
                        return;
                    }
                };
                if editing
                    && live.modifiers.shift_key()
                    && state != KeyState::Up
                    && matches!(
                        key,
                        Key::ArrowLeft
                            | Key::ArrowRight
                            | Key::ArrowUp
                            | Key::ArrowDown
                            | Key::Home
                            | Key::End
                    )
                {
                    self.dispatch(Input::Shift(key));
                } else {
                    self.dispatch(Input::Key(key, state));
                    #[cfg(feature = "native-clipboard")]
                    if matches!(key, Key::Copy | Key::Cut)
                        && state != KeyState::Up
                        && let Some(copied) = self.ui.take_copy()
                        && let Some(live) = &mut self.live
                        && let Err(err) = live.clipboard.set_text(&copied)
                        && self.trace
                    {
                        eprintln!("clipboard write skipped: {err}");
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.redraw() {
                    self.stop(event_loop, error);
                }
            }
            _ => {}
        }
        self.apply_window_action(event_loop);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.closing || event_loop.exiting() {
            return;
        }
        self.flush_pending_hover();
        let now = Instant::now();
        let mut wait = ControlFlow::Wait;
        let mut lifecycle_action = None;
        if let Some(live) = &mut self.live {
            if live.drawable()
                && let Some(delay) = self.ui.next_frame()
            {
                let ambient_only = __platform::is_ambient_motion_only(&self.ui);
                let start = *live.motion_clock.get_or_insert(now);
                if now.duration_since(start) >= delay {
                    self.ui.advance_motion(now.duration_since(start));
                    live.motion_clock = Some(now);
                    if ambient_only {
                        live.lifecycle.record_activity(ActivityKind::Ambient, now);
                    }
                }
                if let Some(next) = self.ui.next_frame() {
                    wait = ControlFlow::WaitUntil(live.motion_clock.unwrap() + next);
                } else {
                    live.motion_clock = None
                }
            } else {
                live.motion_clock = None
            }
            let action = live.lifecycle.poll(now);
            if action.trim_tier.is_some() || action.release_gpu {
                lifecycle_action = Some(action);
            }
            if let Some(delay) = live.lifecycle.next_deadline(now) {
                let deadline = now + delay;
                wait = match wait {
                    ControlFlow::WaitUntil(existing) => {
                        ControlFlow::WaitUntil(existing.min(deadline))
                    }
                    _ => ControlFlow::WaitUntil(deadline),
                };
            }
        }
        if let Some(action) = lifecycle_action {
            self.apply_lifecycle_action(action);
        }
        event_loop.set_control_flow(wait);
        if let Some(live) = &mut self.live
            && (self.ui.needs_redraw() || live.viewport_changed)
            && live.drawable()
            && !live.redraw_queued
        {
            live.redraw_queued = true;
            self.requests += 1;
            if self.trace {
                eprintln!("request self_redraws={}", self.requests);
            }
            live.window.request_redraw();
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.close_live(false);
    }
}

#[cfg(test)]
#[path = "platform_tests.rs"]
mod tests;

#[cfg(any(feature = "desktop-cpu", feature = "desktop-gpu"))]
#[path = "multi_window.rs"]
pub mod multi_window;
