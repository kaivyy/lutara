//! Shared presenter wrappers, callback erasure, and cached live window state.
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::ElementState;
use winit::keyboard::ModifiersState;
use winit::window::Window;

use lutara_core::{CursorIcon, Rect, ResourceLifecycle, RestTier, Scene};
use lutara_ui::{ElementId, Input, Ui};

use super::input_bridge::{drawable_size, sanitized_scale_factor};
#[cfg(feature = "desktop-gpu")]
use super::multi_window;

static NEXT_PRESENTER_TOKEN: AtomicU64 = AtomicU64::new(1);

pub(super) fn next_presenter_token() -> u64 {
    NEXT_PRESENTER_TOKEN.fetch_add(1, Ordering::Relaxed)
}

pub(super) fn error_token_matches(active: Option<u64>, incoming: u64) -> bool {
    active == Some(incoming)
}

pub(super) enum Wake {
    Error(u64, String),
    #[cfg(feature = "accessibility")]
    Accessibility,
}

#[derive(Clone, Copy)]
pub(super) enum PresenterKind {
    #[cfg(feature = "desktop-gpu")]
    Gpu,
    #[cfg(feature = "desktop-gpu")]
    SharedGpu,
    #[cfg(feature = "desktop-cpu")]
    Cpu,
}

pub(super) enum ActivePresenter {
    #[cfg(feature = "desktop-gpu")]
    Gpu(lutara_render_gpu::Renderer),
    #[cfg(feature = "desktop-gpu")]
    SharedGpu(multi_window::shared_gpu::SharedGpuPresenter),
    #[cfg(feature = "desktop-cpu")]
    Cpu(crate::soft::SoftPresenter),
}

impl PresenterKind {
    pub(super) fn is_gpu(self) -> bool {
        match self {
            #[cfg(feature = "desktop-gpu")]
            Self::Gpu | Self::SharedGpu => true,
            #[cfg(feature = "desktop-cpu")]
            Self::Cpu => false,
        }
    }

    pub(super) fn create(
        self,
        window: Arc<Window>,
        token: u64,
        report_loss: Box<dyn Fn(String) + Send + 'static>,
        trace: bool,
    ) -> Result<ActivePresenter, String> {
        match self {
            #[cfg(feature = "desktop-gpu")]
            Self::Gpu => {
                let _ = token;
                lutara_render_gpu::Renderer::new(window, report_loss, trace)
                    .map(ActivePresenter::Gpu)
            }
            #[cfg(feature = "desktop-gpu")]
            Self::SharedGpu => {
                multi_window::shared_gpu::SharedGpuPresenter::new(window, token, report_loss, trace)
                    .map(ActivePresenter::SharedGpu)
            }
            #[cfg(feature = "desktop-cpu")]
            Self::Cpu => {
                let _ = (token, report_loss);
                crate::soft::SoftPresenter::new(window, trace).map(ActivePresenter::Cpu)
            }
        }
    }
}

impl ActivePresenter {
    pub(super) fn scene_changed(&mut self) {
        match self {
            #[cfg(feature = "desktop-gpu")]
            Self::Gpu(r) => r.scene_changed(),
            #[cfg(feature = "desktop-gpu")]
            Self::SharedGpu(r) => r.scene_changed(),
            #[cfg(feature = "desktop-cpu")]
            Self::Cpu(r) => r.scene_changed(),
        }
    }

    pub(super) fn motion_changed(&mut self, scene: &Scene) {
        match self {
            #[cfg(feature = "desktop-gpu")]
            Self::Gpu(r) => r.motion_changed(scene),
            #[cfg(feature = "desktop-gpu")]
            Self::SharedGpu(r) => r.motion_changed(scene),
            #[cfg(feature = "desktop-cpu")]
            Self::Cpu(r) => r.motion_changed(scene),
        }
    }

    pub(super) fn apply_rest_tier(&mut self, tier: RestTier) {
        match self {
            #[cfg(feature = "desktop-gpu")]
            Self::Gpu(r) => r.apply_rest_tier(tier),
            #[cfg(feature = "desktop-gpu")]
            Self::SharedGpu(r) => r.apply_rest_tier(tier),
            #[cfg(feature = "desktop-cpu")]
            Self::Cpu(r) => r.apply_rest_tier(tier),
        }
    }

    pub(super) fn draw_sized(
        &mut self,
        window: &Arc<Window>,
        scene: &Scene,
        size: (u32, u32),
        scale: f64,
    ) -> Result<bool, String> {
        match self {
            #[cfg(feature = "desktop-gpu")]
            Self::Gpu(r) => r.draw_sized(window, scene, size, scale),
            #[cfg(feature = "desktop-gpu")]
            Self::SharedGpu(r) => r.draw_sized(window, scene, size, scale),
            #[cfg(feature = "desktop-cpu")]
            Self::Cpu(r) => r.draw_sized(window, scene, size, scale),
        }
    }
}

type ActivateRef<'a> = &'a mut dyn FnMut(ElementId, &mut Ui);
type ActivateBox<'a> = Box<dyn FnMut(ElementId, &mut Ui) + 'a>;
type PaintRef<'a> = &'a mut dyn FnMut(&Ui) -> io::Result<Scene>;
type PaintBox<'a> = Box<dyn FnMut(&Ui) -> io::Result<Scene> + 'a>;

pub(super) enum ActivateCb<'a> {
    Borrowed(ActivateRef<'a>),
    Boxed(ActivateBox<'a>),
}

impl ActivateCb<'_> {
    pub(super) fn call(&mut self, id: ElementId, ui: &mut Ui) {
        match self {
            Self::Borrowed(f) => f(id, ui),
            Self::Boxed(f) => f(id, ui),
        }
    }
}

pub(super) enum PaintCb<'a> {
    Borrowed(PaintRef<'a>),
    Boxed(PaintBox<'a>),
}

impl PaintCb<'_> {
    pub(super) fn call(&mut self, ui: &Ui) -> io::Result<Scene> {
        match self {
            Self::Borrowed(f) => f(ui),
            Self::Boxed(f) => f(ui),
        }
    }
}

/// Live window state caching `inner_size` and `scale_factor` so `about_to_wait`,
/// input translation, and teardown never trigger synchronous X11 `GetGeometry`
/// queries against closing or externally destroyed drawables.
pub(super) struct Live {
    pub(super) motion_clock: Option<Instant>,
    pub(super) renderer: Option<ActivePresenter>,
    pub(super) lifecycle: ResourceLifecycle,
    pub(super) renderer_token: Option<u64>,
    pub(super) scene: Option<Scene>,
    // Declare `a11y` before `window` so Drop unsubclasses Windows HWND before destroying it.
    #[cfg(feature = "accessibility")]
    pub(super) a11y: crate::accessibility::PlatformAccessibility,
    pub(super) window: Arc<Window>,
    pub(super) inner_size: PhysicalSize<u32>,
    pub(super) scale_factor: f64,
    pub(super) cursor: Option<PhysicalPosition<f64>>,
    pub(super) pending_hover: Option<PhysicalPosition<f64>>,
    pub(super) last_dispatched_cursor: Option<(i32, i32)>,
    pub(super) pointer_pressed: bool,
    pub(super) active_cursor: CursorIcon,
    pub(super) modifiers: ModifiersState,
    pub(super) redraw_queued: bool,
    pub(super) viewport_changed: bool,
    pub(super) window_state_changed: bool,
    pub(super) last_titlebar_click: Option<(Instant, (i32, i32))>,
    pub(super) occluded: bool,
    pub(super) ime_allowed: bool,
    pub(super) ime_area: Option<Rect>,
    #[cfg(feature = "native-clipboard")]
    pub(super) clipboard: crate::clipboard::LazyClipboard,
}

impl Live {
    pub(super) fn matches_error_token(&self, token: u64) -> bool {
        error_token_matches(self.renderer_token, token)
    }

    pub(super) fn drawable(&self) -> bool {
        !self.occluded && drawable_size(self.inner_size.width, self.inner_size.height)
    }

    pub(super) fn scale_factor(&self) -> f64 {
        sanitized_scale_factor(self.scale_factor)
    }

    pub(super) fn logical_window_size(&self) -> [i32; 2] {
        let sz = self.inner_size.to_logical::<f64>(self.scale_factor());
        [sz.width.round() as i32, sz.height.round() as i32]
    }

    pub(super) fn cursor_position(&self) -> (i32, i32) {
        self.cursor.map_or((i32::MIN, i32::MIN), |cursor| {
            let point = cursor.to_logical::<f64>(self.scale_factor());
            (point.x.floor() as i32, point.y.floor() as i32)
        })
    }

    pub(super) fn pointer(&self, state: ElementState) -> Input<'static> {
        let (x, y) = self.cursor_position();
        match state {
            ElementState::Pressed => Input::PointerDown { x, y },
            ElementState::Released => Input::PointerUp { x, y },
        }
    }
}
