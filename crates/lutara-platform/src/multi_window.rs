//! Single waiting event loop multiplexing up to 16 native CPU or shared-device GPU windows.
use super::*;
use std::cell::Cell;
use std::rc::Rc;

type Paint<'a> = Box<dyn FnMut(&Ui) -> io::Result<Scene> + 'a>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowRequest {
    Open(u64),
    Close(u64),
    Refresh(u64),
    Focus(u64),
}

type ActivateRequestFn<'a> = Box<dyn FnMut(ElementId, &mut Ui) -> Option<WindowRequest> + 'a>;
type PointerFn<'a> = &'a mut dyn FnMut(Input<'_>, &mut Ui);

/// Application window descriptor for `run_cpu_windows`.
#[cfg(feature = "desktop-cpu")]
pub struct CpuWindow<'a> {
    pub id: u64,
    pub title: &'a str,
    pub size: [u32; 2],
    pub ui: Ui,
    pub open: bool,
    pub resize: &'a mut dyn FnMut(Rect, &mut Ui),
    pub activate: ActivateRequestFn<'a>,
    /// Observe pointer events for application-drawn areas only. Check the
    /// viewport before reacting. Return to idle by invalidating only on change.
    pub pointer: Option<PointerFn<'a>>,
    pub paint: Paint<'a>,
}

/// Application window descriptor for `run_gpu_windows`, sharing one compatible GPU device.
#[cfg(feature = "desktop-gpu")]
pub struct GpuWindow<'a> {
    pub id: u64,
    pub title: &'a str,
    pub size: [u32; 2],
    pub ui: Ui,
    pub open: bool,
    pub resize: &'a mut dyn FnMut(Rect, &mut Ui),
    pub activate: ActivateRequestFn<'a>,
    pub pointer: Option<PointerFn<'a>>,
    pub paint: Paint<'a>,
}

#[cfg(feature = "desktop-gpu")]
pub(super) mod shared_gpu {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static CTX: RefCell<Option<(lutara_render_gpu::SharedGpuContext, u64)>> = const { RefCell::new(None) };
    }

    pub(super) struct Guard;
    impl Guard {
        pub(super) fn clear() {
            CTX.with(|c| {
                *c.borrow_mut() = None;
            });
        }

        pub(super) fn matches_token(token: u64) -> bool {
            CTX.with(|c| {
                c.borrow()
                    .as_ref()
                    .is_some_and(|(ctx, ctx_token)| *ctx_token == token && ctx.is_device_lost())
            })
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            Self::clear();
        }
    }

    pub(crate) struct SharedGpuPresenter(lutara_render_gpu::Renderer);

    impl SharedGpuPresenter {
        pub(crate) fn new(
            window: Arc<Window>,
            token: u64,
            report_loss: impl Fn(String) + Send + 'static,
            trace: bool,
        ) -> Result<Self, String> {
            CTX.with(|slot| {
                let mut guard = slot.borrow_mut();
                if let Some((ctx, _)) = guard.as_ref()
                    && !ctx.is_device_lost()
                {
                    let renderer = lutara_render_gpu::Renderer::from_shared(ctx, window, trace)?;
                    if trace {
                        eprintln!("shared_gpu_window reused_device=true");
                    }
                    Ok(Self(renderer))
                } else {
                    *guard = None;
                    let (ctx, renderer) =
                        lutara_render_gpu::SharedGpuContext::new(window, report_loss, trace)?;
                    *guard = Some((ctx, token));
                    if trace {
                        eprintln!("shared_gpu_window created_shared_device=true");
                    }
                    Ok(Self(renderer))
                }
            })
        }

        pub(crate) fn scene_changed(&mut self) {
            self.0.scene_changed();
        }

        pub(crate) fn motion_changed(&mut self, scene: &Scene) {
            self.0.motion_changed(scene);
        }

        pub(crate) fn apply_rest_tier(&mut self, tier: lutara_core::RestTier) {
            self.0.apply_rest_tier(tier);
        }

        pub(crate) fn draw_sized(
            &mut self,
            window: &Arc<Window>,
            scene: &Scene,
            size: (u32, u32),
            scale: f64,
        ) -> Result<bool, String> {
            self.0.draw_sized(window, scene, size, scale)
        }
    }
}

struct Windows<'a> {
    children: Vec<(u64, bool, Desktop<'a>)>,
    pending: Rc<Cell<Option<WindowRequest>>>,
    error: Option<String>,
}

impl Windows<'_> {
    #[cfg(feature = "desktop-gpu")]
    fn clear_shared_gpu_if_all_released(&self) {
        let any_live_renderer = self
            .children
            .iter()
            .any(|(_, open, d)| *open && d.live.as_ref().is_some_and(|l| l.renderer.is_some()));
        if !any_live_renderer {
            shared_gpu::Guard::clear();
        }
    }

    fn apply(&mut self, el: &ActiveEventLoop, request: WindowRequest) {
        let id = match request {
            WindowRequest::Open(id)
            | WindowRequest::Close(id)
            | WindowRequest::Refresh(id)
            | WindowRequest::Focus(id) => id,
        };
        let Some((_, open, d)) = self.children.iter_mut().find(|c| c.0 == id) else {
            return;
        };
        match request {
            WindowRequest::Close(_) => {
                if let Some(pos) = d.ui.window_position() {
                    d.initial_position = Some(pos);
                }
                d.close_live(true);
                *open = false;
            }
            WindowRequest::Open(_) => {
                *open = true;
                if let Some(live) = &d.live {
                    live.window.focus_window();
                } else {
                    d.closing = false;
                    d.resumed(el);
                }
            }
            WindowRequest::Refresh(_) => {
                // Reconcile the application's latest snapshot at the actual window size.
                if let Some(live) = &mut d.live {
                    live.viewport_changed = true;
                    d.bounds = None;
                }
                d.ui.invalidate();
            }
            WindowRequest::Focus(_) => {
                if let Some(live) = &d.live {
                    live.window.focus_window();
                }
                d.ui.invalidate();
            }
        }
        if !self.children.iter().any(|c| c.1) {
            #[cfg(feature = "desktop-gpu")]
            shared_gpu::Guard::clear();
            el.exit();
        }
    }
}

impl ApplicationHandler<Wake> for Windows<'_> {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        for (_, open, d) in &mut self.children {
            if el.exiting() {
                break;
            }
            if *open {
                d.resumed(el);
            }
        }
    }
    fn suspended(&mut self, el: &ActiveEventLoop) {
        for (_, _, d) in &mut self.children {
            d.suspended(el);
        }
        #[cfg(feature = "desktop-gpu")]
        shared_gpu::Guard::clear();
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if el.exiting() {
            return;
        }
        if let Some((key, open, d)) = self
            .children
            .iter_mut()
            .find(|c| c.2.live.as_ref().is_some_and(|l| l.window.id() == id))
        {
            if !*open || d.closing {
                return;
            }
            let escape = matches!(
                &event,
                WindowEvent::KeyboardInput { event, .. }
                    if event.logical_key == NativeKey::Named(NamedKey::Escape)
                        && event.state == ElementState::Pressed
                        && !__platform::handles_escape(&d.ui)
                        && !__platform::has_escape_shortcut(&d.ui)
            );
            if matches!(event, WindowEvent::Destroyed) {
                if let Some(pos) = d.ui.window_position() {
                    d.initial_position = Some(pos);
                }
                d.close_live(false);
                *open = false;
                if !self.children.iter().any(|c| c.1) {
                    #[cfg(feature = "desktop-gpu")]
                    shared_gpu::Guard::clear();
                    el.exit();
                }
            } else if escape || matches!(event, WindowEvent::CloseRequested) {
                let req = WindowRequest::Close(*key);
                self.apply(el, req);
            } else {
                d.window_event(el, id, event);
                if d.take_close_requested() {
                    let req = WindowRequest::Close(*key);
                    self.apply(el, req);
                }
            }
        }
        #[cfg(feature = "desktop-gpu")]
        self.clear_shared_gpu_if_all_released();
        if !el.exiting()
            && let Some(r) = self.pending.take()
        {
            self.apply(el, r);
        }
    }
    fn user_event(&mut self, el: &ActiveEventLoop, event: Wake) {
        match event {
            Wake::Error(token, message) => {
                #[cfg(feature = "desktop-gpu")]
                let shared_matches = shared_gpu::Guard::matches_token(token);
                #[cfg(not(feature = "desktop-gpu"))]
                let shared_matches = false;
                if shared_matches
                    || self.children.iter().any(|(_, open, d)| {
                        *open
                            && d.live
                                .as_ref()
                                .is_some_and(|l| l.matches_error_token(token))
                    })
                {
                    #[cfg(feature = "desktop-gpu")]
                    shared_gpu::Guard::clear();
                    self.error = Some(message);
                    el.exit();
                }
            }
            #[cfg(feature = "accessibility")]
            Wake::Accessibility => {
                let mut closed = Vec::new();
                for (key, open, d) in &mut self.children {
                    if !*open {
                        continue;
                    }
                    d.user_event(el, Wake::Accessibility);
                    if d.take_close_requested() {
                        closed.push(*key);
                    }
                }
                for key in closed {
                    self.apply(el, WindowRequest::Close(key));
                }
            }
        }
        if !el.exiting()
            && let Some(r) = self.pending.take()
        {
            self.apply(el, r);
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if el.exiting() {
            return;
        }
        let mut wait = ControlFlow::Wait;
        for (_, open, d) in &mut self.children {
            if !*open || d.closing {
                continue;
            }
            d.about_to_wait(el);
            if el.exiting() {
                return;
            }
            if let ControlFlow::WaitUntil(next) = el.control_flow() {
                wait = ControlFlow::WaitUntil(match wait {
                    ControlFlow::WaitUntil(old) => old.min(next),
                    _ => next,
                });
            }
        }
        #[cfg(feature = "desktop-gpu")]
        self.clear_shared_gpu_if_all_released();
        el.set_control_flow(wait);
    }
    fn exiting(&mut self, _el: &ActiveEventLoop) {
        for (_, open, d) in &mut self.children {
            d.close_live(false);
            *open = false;
        }
        #[cfg(feature = "desktop-gpu")]
        shared_gpu::Guard::clear();
    }
}

/// Optional initial outer window placement in logical pixels for multi-window companions.
/// Does not modify [`CpuWindow`] or `GpuWindow` struct literals (source-compatible with `0.1.0-dev.7`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WindowPlacement {
    pub decorations: WindowDecorations,
    pub position: Option<[i32; 2]>,
}

impl WindowPlacement {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn decorations(mut self, decorations: WindowDecorations) -> Self {
        self.decorations = decorations;
        self
    }

    pub fn position(mut self, pos: [i32; 2]) -> Self {
        self.position = Some(pos);
        self
    }

    /// Sanitize the saved outer position against active monitor work areas and DPI scaling.
    pub fn sanitize_for_monitors(
        &self,
        window_size: [u32; 2],
        monitors: &[super::placement::MonitorWorkArea],
        primary: Option<super::placement::MonitorWorkArea>,
    ) -> Option<[i32; 2]> {
        super::placement::sanitize_window_position(self.position, window_size, monitors, primary)
    }
}

struct WindowEntry<'a> {
    id: u64,
    title: &'a str,
    size: [u32; 2],
    initial_position: Option<[i32; 2]>,
    decorations: WindowDecorations,
    ui: Ui,
    open: bool,
    resize: &'a mut dyn FnMut(Rect, &mut Ui),
    activate: ActivateRequestFn<'a>,
    pointer: Option<PointerFn<'a>>,
    paint: Paint<'a>,
}

#[inline(never)]
fn run_windows_concrete<'a>(
    presenter: PresenterKind,
    entries: Vec<WindowEntry<'a>>,
    lifecycle_policy: LifecyclePolicy,
    trace: bool,
) -> io::Result<()> {
    if entries.len() > 16
        || !entries.iter().any(|w| w.open)
        || entries
            .iter()
            .enumerate()
            .any(|(i, w)| entries[..i].iter().any(|v| v.id == w.id))
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let el = EventLoop::<Wake>::with_user_event()
        .build()
        .map_err(io::Error::other)?;
    el.set_control_flow(ControlFlow::Wait);
    let mut app = Windows {
        children: Vec::new(),
        pending: Rc::default(),
        error: None,
    };
    for mut w in entries {
        let pending = app.pending.clone();
        let child = Desktop {
            presenter,
            resize: w.resize,
            pointer: w.pointer,
            bounds: None,
            title: w.title,
            size: w.size,
            initial_position: w.initial_position,
            decorations: w.decorations,
            lifecycle_policy,
            single_window: false,
            close_requested: false,
            closing: false,
            ui: w.ui,
            activate: ActivateCb::Boxed(Box::new(move |id: ElementId, ui: &mut Ui| {
                pending.set((w.activate)(id, ui))
            })),
            paint: PaintCb::Boxed(w.paint),
            trace,
            proxy: el.create_proxy(),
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
        app.children.push((w.id, w.open, child));
    }
    el.run_app(&mut app).map_err(io::Error::other)?;
    app.error
        .or_else(|| app.children.into_iter().find_map(|c| c.2.error))
        .map_or(Ok(()), |err| Err(io::Error::other(err)))
}

/// Up to 16 application-defined CPU windows with native OS decorations.
/// Closed descriptors retain app state for reopening. Close the final live window to return.
#[cfg(feature = "desktop-cpu")]
pub fn run_cpu_windows(windows: Vec<CpuWindow<'_>>, trace: bool) -> io::Result<()> {
    run_cpu_windows_with_decorations(
        windows
            .into_iter()
            .map(|w| (w, WindowDecorations::Native))
            .collect(),
        trace,
    )
}

/// Source-compatible companion to [`run_cpu_windows`] allowing per-window [`WindowDecorations`].
#[cfg(feature = "desktop-cpu")]
pub fn run_cpu_windows_with_decorations(
    windows: Vec<(CpuWindow<'_>, WindowDecorations)>,
    trace: bool,
) -> io::Result<()> {
    run_cpu_windows_with_placement(
        windows
            .into_iter()
            .map(|(w, decorations)| {
                (
                    w,
                    WindowPlacement {
                        decorations,
                        position: None,
                    },
                )
            })
            .collect(),
        trace,
    )
}

/// Source-compatible companion to [`run_cpu_windows`] supporting per-window decorations and
/// optional initial outer-window `(x, y)` placement in logical pixels.
#[cfg(feature = "desktop-cpu")]
pub fn run_cpu_windows_with_placement(
    windows: Vec<(CpuWindow<'_>, WindowPlacement)>,
    trace: bool,
) -> io::Result<()> {
    run_cpu_windows_with_policy(windows, LifecyclePolicy::default(), trace)
}

/// Source-compatible companion to [`run_cpu_windows_with_placement`] with an explicit
/// [`LifecyclePolicy`].
#[cfg(feature = "desktop-cpu")]
pub fn run_cpu_windows_with_policy(
    windows: Vec<(CpuWindow<'_>, WindowPlacement)>,
    lifecycle_policy: LifecyclePolicy,
    trace: bool,
) -> io::Result<()> {
    let entries = windows
        .into_iter()
        .map(|(w, placement)| WindowEntry {
            id: w.id,
            title: w.title,
            size: w.size,
            initial_position: placement.position,
            decorations: placement.decorations,
            ui: w.ui,
            open: w.open,
            resize: w.resize,
            activate: w.activate,
            pointer: w.pointer,
            paint: w.paint,
        })
        .collect();
    run_windows_concrete(PresenterKind::Cpu, entries, lifecycle_policy, trace)
}

/// Up to 16 native Linux Vulkan windows sharing one compatible GPU device and queue
/// with native OS decorations, per-window surfaces, sizes, DPI, and independent recovery.
#[cfg(feature = "desktop-gpu")]
pub fn run_gpu_windows(windows: Vec<GpuWindow<'_>>, trace: bool) -> io::Result<()> {
    run_gpu_windows_with_decorations(
        windows
            .into_iter()
            .map(|w| (w, WindowDecorations::Native))
            .collect(),
        trace,
    )
}

/// Source-compatible companion to [`run_gpu_windows`] allowing per-window [`WindowDecorations`].
#[cfg(feature = "desktop-gpu")]
pub fn run_gpu_windows_with_decorations(
    windows: Vec<(GpuWindow<'_>, WindowDecorations)>,
    trace: bool,
) -> io::Result<()> {
    run_gpu_windows_with_placement(
        windows
            .into_iter()
            .map(|(w, decorations)| {
                (
                    w,
                    WindowPlacement {
                        decorations,
                        position: None,
                    },
                )
            })
            .collect(),
        trace,
    )
}

/// Source-compatible companion to [`run_gpu_windows`] supporting per-window decorations and
/// optional initial outer-window `(x, y)` placement in logical pixels.
#[cfg(feature = "desktop-gpu")]
pub fn run_gpu_windows_with_placement(
    windows: Vec<(GpuWindow<'_>, WindowPlacement)>,
    trace: bool,
) -> io::Result<()> {
    run_gpu_windows_with_policy(windows, LifecyclePolicy::default(), trace)
}

/// Source-compatible companion to [`run_gpu_windows_with_placement`] with an explicit
/// [`LifecyclePolicy`].
#[cfg(feature = "desktop-gpu")]
pub fn run_gpu_windows_with_policy(
    windows: Vec<(GpuWindow<'_>, WindowPlacement)>,
    lifecycle_policy: LifecyclePolicy,
    trace: bool,
) -> io::Result<()> {
    let _guard = shared_gpu::Guard;
    let entries = windows
        .into_iter()
        .map(|(w, placement)| WindowEntry {
            id: w.id,
            title: w.title,
            size: w.size,
            initial_position: placement.position,
            decorations: placement.decorations,
            ui: w.ui,
            open: w.open,
            resize: w.resize,
            activate: w.activate,
            pointer: w.pointer,
            paint: w.paint,
        })
        .collect();
    run_windows_concrete(PresenterKind::SharedGpu, entries, lifecycle_policy, trace)
}
