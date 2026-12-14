//! Single waiting event loop multiplexing up to 16 native CPU or shared-device GPU windows.
use super::*;
use std::cell::Cell;
use std::rc::Rc;

type Activate<'a> = Box<dyn FnMut(ElementId, &mut Ui) + 'a>;
type Paint<'a> = Box<dyn FnMut(&Ui) -> io::Result<Scene> + 'a>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowRequest {
    Open(u64),
    Close(u64),
    Refresh(u64),
    Focus(u64),
}

/// Application window descriptor for `run_cpu_windows`.
#[cfg(feature = "desktop-cpu")]
pub struct CpuWindow<'a> {
    pub id: u64,
    pub title: &'a str,
    pub size: [u32; 2],
    pub ui: Ui,
    pub open: bool,
    pub resize: &'a mut dyn FnMut(Rect, &mut Ui),
    pub activate: Box<dyn FnMut(ElementId, &mut Ui) -> Option<WindowRequest> + 'a>,
    /// Observe pointer events for application-drawn areas only. Check the
    /// viewport before reacting. Return to idle by invalidating only on change.
    pub pointer: Option<&'a mut dyn FnMut(Input<'_>, &mut Ui)>,
    pub paint: Paint<'a>,
}

/// Application window descriptor for `run_gpu_windows`, sharing one compatible Vulkan device.
#[cfg(feature = "desktop-gpu")]
pub struct GpuWindow<'a> {
    pub id: u64,
    pub title: &'a str,
    pub size: [u32; 2],
    pub ui: Ui,
    pub open: bool,
    pub resize: &'a mut dyn FnMut(Rect, &mut Ui),
    pub activate: Box<dyn FnMut(ElementId, &mut Ui) -> Option<WindowRequest> + 'a>,
    pub pointer: Option<&'a mut dyn FnMut(Input<'_>, &mut Ui)>,
    pub paint: Paint<'a>,
}

#[cfg(feature = "desktop-gpu")]
mod shared_gpu {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static CTX: RefCell<Option<lutara_render_gpu::SharedGpuContext>> = const { RefCell::new(None) };
    }

    pub(super) struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            CTX.with(|c| {
                *c.borrow_mut() = None;
            });
        }
    }

    pub(super) struct SharedGpuPresenter(lutara_render_gpu::Renderer);

    impl Presenter for SharedGpuPresenter {
        fn new(
            window: Arc<Window>,
            report_loss: impl Fn(String) + Send + 'static,
            trace: bool,
        ) -> Result<Self, String> {
            CTX.with(|slot| {
                let mut guard = slot.borrow_mut();
                if let Some(ctx) = guard.as_ref() {
                    let renderer = lutara_render_gpu::Renderer::from_shared(ctx, window, trace)?;
                    if trace {
                        eprintln!("shared_gpu_window reused_device=true");
                    }
                    Ok(Self(renderer))
                } else {
                    let (ctx, renderer) =
                        lutara_render_gpu::SharedGpuContext::new(window, report_loss, trace)?;
                    *guard = Some(ctx);
                    if trace {
                        eprintln!("shared_gpu_window created_shared_device=true");
                    }
                    Ok(Self(renderer))
                }
            })
        }

        fn scene_changed(&mut self) {
            self.0.scene_changed();
        }

        fn motion_changed(&mut self, scene: &Scene) {
            self.0.motion_changed(scene);
        }

        fn surface_suspended(&mut self) {
            self.0.surface_suspended();
        }

        fn draw(&mut self, window: &Arc<Window>, scene: &Scene) -> Result<bool, String> {
            self.0.draw(window, scene)
        }
    }
}

struct Windows<'a, R: Presenter> {
    children: Vec<(u64, bool, Desktop<'a, Activate<'a>, Paint<'a>, R>)>,
    pending: Rc<Cell<Option<WindowRequest>>>,
    error: Option<String>,
}

impl<R: Presenter> Windows<'_, R> {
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
                d.dispatch(Input::Cancel);
                d.exiting(el);
                *open = false;
                d.bounds = None;
            }
            WindowRequest::Open(_) => {
                *open = true;
                if let Some(live) = &d.live {
                    live.window.focus_window();
                } else {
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
            el.exit();
        }
    }
}

impl<R: Presenter> ApplicationHandler<Wake> for Windows<'_, R> {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        for (_, open, d) in &mut self.children {
            if *open {
                d.resumed(el);
            }
        }
    }
    fn suspended(&mut self, el: &ActiveEventLoop) {
        for (_, _, d) in &mut self.children {
            d.suspended(el);
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some((key, _, d)) = self
            .children
            .iter_mut()
            .find(|c| c.2.live.as_ref().is_some_and(|l| l.window.id() == id))
        {
            let escape = matches!(
                &event,
                WindowEvent::KeyboardInput { event, .. }
                    if event.logical_key == NativeKey::Named(NamedKey::Escape)
                        && event.state == ElementState::Pressed
                        && !__platform::handles_escape(&d.ui)
            );
            if escape || matches!(event, WindowEvent::CloseRequested | WindowEvent::Destroyed) {
                let req = WindowRequest::Close(*key);
                self.apply(el, req);
            } else {
                d.window_event(el, id, event);
            }
        }
        if let Some(r) = self.pending.take() {
            self.apply(el, r);
        }
    }
    fn user_event(&mut self, el: &ActiveEventLoop, event: Wake) {
        match event {
            Wake::Error(message) => {
                self.error = Some(message);
                el.exit();
            }
            #[cfg(feature = "accessibility")]
            Wake::Accessibility => {
                for (_, _, d) in &mut self.children {
                    d.user_event(el, Wake::Accessibility);
                }
            }
        }
        if let Some(r) = self.pending.take() {
            self.apply(el, r);
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let mut wait = ControlFlow::Wait;
        for (_, open, d) in &mut self.children {
            if !*open {
                continue;
            }
            d.about_to_wait(el);
            if let ControlFlow::WaitUntil(next) = el.control_flow() {
                wait = ControlFlow::WaitUntil(match wait {
                    ControlFlow::WaitUntil(old) => old.min(next),
                    _ => next,
                });
            }
        }
        el.set_control_flow(wait);
    }
    fn exiting(&mut self, el: &ActiveEventLoop) {
        for (_, _, d) in &mut self.children {
            if d.live.is_some() {
                d.exiting(el);
            }
        }
    }
}

/// Up to 16 application-defined CPU windows. Closed descriptors retain app state
/// for reopening. Close the final live window to return from the loop.
#[cfg(feature = "desktop-cpu")]
pub fn run_cpu_windows(windows: Vec<CpuWindow<'_>>, trace: bool) -> io::Result<()> {
    if windows.len() > 16
        || !windows.iter().any(|w| w.open)
        || windows
            .iter()
            .enumerate()
            .any(|(i, w)| windows[..i].iter().any(|v| v.id == w.id))
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let el = EventLoop::<Wake>::with_user_event()
        .build()
        .map_err(io::Error::other)?;
    el.set_control_flow(ControlFlow::Wait);
    let mut app: Windows<'_, crate::soft::SoftPresenter> = Windows {
        children: Vec::new(),
        pending: Rc::default(),
        error: None,
    };
    for mut w in windows {
        let pending = app.pending.clone();
        let child = Desktop {
            resize: w.resize,
            pointer: w.pointer,
            bounds: None,
            title: w.title,
            size: w.size,
            decorations: WindowDecorations::Native,
            ui: w.ui,
            activate: Box::new(move |id: ElementId, ui: &mut Ui| pending.set((w.activate)(id, ui)))
                as Activate<'_>,
            paint: w.paint,
            trace,
            proxy: el.create_proxy(),
            live: None,
            error: None,
            requests: 0,
            redraws: 0,
            submissions: 0,
            presentation_requests: 0,
        };
        app.children.push((w.id, w.open, child));
    }
    el.run_app(&mut app).map_err(io::Error::other)?;
    app.error
        .or_else(|| app.children.into_iter().find_map(|c| c.2.error))
        .map_or(Ok(()), |err| Err(io::Error::other(err)))
}

/// Up to 16 native Linux Vulkan windows sharing one compatible GPU device and queue
/// with per-window surfaces, sizes, DPI, independent recovery, and surface teardown.
#[cfg(feature = "desktop-gpu")]
pub fn run_gpu_windows(windows: Vec<GpuWindow<'_>>, trace: bool) -> io::Result<()> {
    if windows.len() > 16
        || !windows.iter().any(|w| w.open)
        || windows
            .iter()
            .enumerate()
            .any(|(i, w)| windows[..i].iter().any(|v| v.id == w.id))
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let _guard = shared_gpu::Guard;
    let el = EventLoop::<Wake>::with_user_event()
        .build()
        .map_err(io::Error::other)?;
    el.set_control_flow(ControlFlow::Wait);
    let mut app: Windows<'_, shared_gpu::SharedGpuPresenter> = Windows {
        children: Vec::new(),
        pending: Rc::default(),
        error: None,
    };
    for mut w in windows {
        let pending = app.pending.clone();
        let child = Desktop {
            resize: w.resize,
            pointer: w.pointer,
            bounds: None,
            title: w.title,
            size: w.size,
            decorations: WindowDecorations::Native,
            ui: w.ui,
            activate: Box::new(move |id: ElementId, ui: &mut Ui| pending.set((w.activate)(id, ui)))
                as Activate<'_>,
            paint: w.paint,
            trace,
            proxy: el.create_proxy(),
            live: None,
            error: None,
            requests: 0,
            redraws: 0,
            submissions: 0,
            presentation_requests: 0,
        };
        app.children.push((w.id, w.open, child));
    }
    el.run_app(&mut app).map_err(io::Error::other)?;
    app.error
        .or_else(|| app.children.into_iter().find_map(|c| c.2.error))
        .map_or(Ok(()), |err| Err(io::Error::other(err)))
}
