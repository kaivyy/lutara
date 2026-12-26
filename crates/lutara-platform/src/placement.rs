//! Pure platform-neutral window placement sanitization and multi-monitor off-screen recovery.
//!
//! Wayland compositors intentionally ignore client-requested absolute coordinates;
//! callers must treat initial placement as a best-effort hint on X11, Windows, and macOS.

/// Logical-coordinate monitor work area used to sanitize persisted window placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MonitorWorkArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
}

impl MonitorWorkArea {
    /// Convert a physical monitor position/size tuple into logical coordinates.
    pub fn from_physical(x: i32, y: i32, width: u32, height: u32, scale_factor: f64) -> Self {
        let s = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };
        Self {
            x: (f64::from(x) / s).round() as i32,
            y: (f64::from(y) / s).round() as i32,
            width: ((f64::from(width) / s).round() as u32).max(1),
            height: ((f64::from(height) / s).round() as u32).max(1),
            scale_factor: s,
        }
    }

    pub fn right(self) -> i32 {
        self.x.saturating_add(self.width as i32)
    }

    pub fn bottom(self) -> i32 {
        self.y.saturating_add(self.height as i32)
    }
}

const MAX_SANE_COORD: i32 = 32_768;

fn is_sane_coord([x, y]: [i32; 2]) -> bool {
    (-MAX_SANE_COORD..=MAX_SANE_COORD).contains(&x)
        && (-MAX_SANE_COORD..=MAX_SANE_COORD).contains(&y)
}

fn clamp_into_monitor(pos: [i32; 2], win_size: [u32; 2], mon: MonitorWorkArea) -> [i32; 2] {
    let w = (win_size[0] as i32).max(1).min(mon.width as i32);
    let h = (win_size[1] as i32).max(1).min(mon.height as i32);
    let max_x = mon.right().saturating_sub(w).max(mon.x);
    let max_y = mon.bottom().saturating_sub(h).max(mon.y);
    [pos[0].clamp(mon.x, max_x), pos[1].clamp(mon.y, max_y)]
}

fn centered_in_monitor(win_size: [u32; 2], mon: MonitorWorkArea) -> [i32; 2] {
    let w = (win_size[0] as i32).max(1).min(mon.width as i32);
    let h = (win_size[1] as i32).max(1).min(mon.height as i32);
    let x = mon.x.saturating_add((mon.width as i32 - w).max(0) / 2);
    let y = mon.y.saturating_add((mon.height as i32 - h).max(0) / 2);
    [x, y]
}

fn overlap_area_sufficient(pos: [i32; 2], win_size: [u32; 2], mon: MonitorWorkArea) -> bool {
    let w = win_size[0].max(1) as i32;
    let h = win_size[1].max(1) as i32;
    let ox = pos[0]
        .saturating_add(w)
        .min(mon.right())
        .saturating_sub(pos[0].max(mon.x));
    let oy = pos[1]
        .saturating_add(h)
        .min(mon.bottom())
        .saturating_sub(pos[1].max(mon.y));
    let min_x = w.min(64);
    let min_y = h.min(40);
    ox >= min_x && oy >= min_y
}

/// Sanitize a saved outer-window position against active monitors and DPI scaling.
///
/// - Rejects corrupt/extreme coordinates (`|coord| > 32_768`).
/// - Recovers windows stranded on unplugged monitors onto `primary` (or first monitor).
/// - Clamps partially clipped edges so the titlebar stays reachable.
/// - When `monitors` is empty (headless / Wayland without geometry), returns sane
///   non-negative coordinates verbatim or `None` for negative/extreme coordinates.
pub fn sanitize_window_position(
    requested: Option<[i32; 2]>,
    window_size: [u32; 2],
    monitors: &[MonitorWorkArea],
    primary: Option<MonitorWorkArea>,
) -> Option<[i32; 2]> {
    let pos = requested?;
    if !is_sane_coord(pos) {
        return primary
            .or_else(|| monitors.first().copied())
            .map(|m| centered_in_monitor(window_size, m));
    }
    if monitors.is_empty() {
        return (pos[0] >= 0 && pos[1] >= 0).then_some(pos);
    }
    if let Some(&mon) = monitors
        .iter()
        .find(|&&m| overlap_area_sufficient(pos, window_size, m))
    {
        return Some(clamp_into_monitor(pos, window_size, mon));
    }
    let fallback = primary.unwrap_or(monitors[0]);
    Some(centered_in_monitor(window_size, fallback))
}

/// Resolve an optional initial logical window position using the active `winit` event loop's monitors.
pub(super) fn resolve_event_loop_position(
    event_loop: &winit::event_loop::ActiveEventLoop,
    pos: Option<[i32; 2]>,
    window_size: [u32; 2],
) -> Option<winit::dpi::LogicalPosition<i32>> {
    let requested = pos?;
    let monitors: Vec<MonitorWorkArea> = event_loop
        .available_monitors()
        .map(|m| {
            let p = m.position();
            let s = m.size();
            MonitorWorkArea::from_physical(p.x, p.y, s.width, s.height, m.scale_factor())
        })
        .collect();
    let primary = event_loop.primary_monitor().map(|m| {
        let p = m.position();
        let s = m.size();
        MonitorWorkArea::from_physical(p.x, p.y, s.width, s.height, m.scale_factor())
    });
    sanitize_window_position(Some(requested), window_size, &monitors, primary)
        .map(|[sx, sy]| winit::dpi::LogicalPosition::new(sx, sy))
}

#[cfg(feature = "accessibility")]
pub(super) fn window_logical_bounds(
    window: &winit::window::Window,
) -> (lutara_core::Rect, lutara_core::Rect) {
    let scale = if window.scale_factor().is_finite() && window.scale_factor() > 0.0 {
        window.scale_factor()
    } else {
        1.0
    };
    let inner_size = window.inner_size().to_logical::<f64>(scale);
    let inner_pos = window
        .inner_position()
        .map(|p| p.to_logical::<f64>(scale))
        .unwrap_or(winit::dpi::LogicalPosition::new(0.0, 0.0));
    let outer_size = window.outer_size().to_logical::<f64>(scale);
    let outer_pos = window
        .outer_position()
        .map(|p| p.to_logical::<f64>(scale))
        .unwrap_or(inner_pos);
    let inner = lutara_core::Rect::new(
        inner_pos.x.round() as i32,
        inner_pos.y.round() as i32,
        inner_size.width.round() as i32,
        inner_size.height.round() as i32,
    );
    let outer = lutara_core::Rect::new(
        outer_pos.x.round() as i32,
        outer_pos.y.round() as i32,
        outer_size.width.round() as i32,
        outer_size.height.round() as i32,
    );
    (outer, inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(x: i32, y: i32, w: u32, h: u32) -> MonitorWorkArea {
        MonitorWorkArea {
            x,
            y,
            width: w,
            height: h,
            scale_factor: 1.0,
        }
    }

    #[test]
    fn accepts_valid_position_and_clamps_partially_offscreen_edges() {
        let primary = m(0, 0, 1920, 1080);
        assert_eq!(
            sanitize_window_position(Some([120, 80]), [800, 600], &[primary], Some(primary)),
            Some([120, 80])
        );
        // Slightly off top-left clamps inside monitor
        assert_eq!(
            sanitize_window_position(Some([-40, -10]), [800, 600], &[primary], Some(primary)),
            Some([0, 0])
        );
        // Slightly off bottom-right clamps inside monitor
        assert_eq!(
            sanitize_window_position(Some([1800, 1000]), [800, 600], &[primary], Some(primary)),
            Some([1120, 480])
        );
    }

    #[test]
    fn recovers_unplugged_monitor_and_extreme_coords_onto_primary() {
        let primary = m(0, 0, 1920, 1080);
        assert_eq!(
            sanitize_window_position(Some([2600, 120]), [800, 600], &[primary], Some(primary)),
            Some([560, 240])
        );
        assert_eq!(
            sanitize_window_position(
                Some([i32::MIN, i32::MAX]),
                [800, 600],
                &[primary],
                Some(primary)
            ),
            Some([560, 240])
        );
        assert_eq!(
            sanitize_window_position(Some([40_000, 20]), [800, 600], &[primary], Some(primary)),
            Some([560, 240])
        );
    }

    #[test]
    fn handles_dual_monitors_and_hidpi_scale_factors() {
        let primary = MonitorWorkArea::from_physical(0, 0, 3840, 2160, 2.0);
        let secondary = MonitorWorkArea::from_physical(3840, 0, 2560, 1440, 1.25);
        assert_eq!((primary.width, primary.height), (1920, 1080));
        assert_eq!(secondary.x, 3072);
        assert_eq!(
            sanitize_window_position(
                Some([3200, 100]),
                [800, 600],
                &[primary, secondary],
                Some(primary)
            ),
            Some([3200, 100])
        );
    }

    #[test]
    fn wayland_empty_monitors_and_none_request_behave_safely() {
        assert_eq!(sanitize_window_position(None, [800, 600], &[], None), None);
        assert_eq!(
            sanitize_window_position(Some([100, 50]), [800, 600], &[], None),
            Some([100, 50])
        );
        assert_eq!(
            sanitize_window_position(Some([-200, 50]), [800, 600], &[], None),
            None
        );
    }
}
