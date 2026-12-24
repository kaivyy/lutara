//! Platform-neutral touchscreen, trackpad gesture, mouse button, and stylus state.
use super::{ElementId, Input, PenPhase, Role, Ui, components::Appearance};

const MAX_TOUCH_POINTS: usize = 10;
const TOUCH_SCROLL_SLOP: i32 = 6;

/// Lifecycle phase of a touch contact or trackpad gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TouchPhase {
    Start,
    Move,
    End,
    Cancel,
}

/// Active finger contact in logical window coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TouchPoint {
    pub id: u64,
    pub x: i32,
    pub y: i32,
}

/// Mouse button identifier across desktop platforms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u16),
}

/// Button press or release event drained via [`Ui::take_mouse_button`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseButtonEvent {
    pub button: MouseButton,
    pub pressed: bool,
    pub x: i32,
    pub y: i32,
}

/// Touchpad or two-finger touchscreen gesture drained via [`Ui::take_gesture`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TouchGesture {
    /// Positive `delta` zooms in; negative zooms out.
    Pinch {
        x: i32,
        y: i32,
        delta: f32,
        phase: TouchPhase,
    },
    /// Clockwise rotation in degrees.
    Rotate {
        x: i32,
        y: i32,
        degrees: f32,
        phase: TouchPhase,
    },
    /// Two-finger pan delta in logical pixels.
    Pan {
        x: i32,
        y: i32,
        dx: i32,
        dy: i32,
        phase: TouchPhase,
    },
    /// Smart magnify / double-tap gesture in logical pixels.
    DoubleTap { x: i32, y: i32 },
}

/// Normalized stylus / pen sample drained via [`Ui::take_pen`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenPoint {
    pub x: i32,
    pub y: i32,
    /// Normalized contact pressure in `0.0..=1.0`.
    pub pressure: f32,
    /// Horizontal tilt in degrees (`-90.0..=90.0`).
    pub tilt_x: f32,
    /// Vertical tilt in degrees (`-90.0..=90.0`).
    pub tilt_y: f32,
    pub phase: PenPhase,
}

#[derive(Clone, Copy, Debug)]
struct ActiveTouch {
    id: u64,
    start_x: i32,
    start_y: i32,
    x: i32,
    y: i32,
}

/// Fixed-capacity inline touch contact tracker (zero heap allocation).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct TouchTracker {
    points: [Option<ActiveTouch>; MAX_TOUCH_POINTS],
    primary: Option<u64>,
    scrolling: bool,
    multi_active: bool,
    /// Previous two-finger `(mid_x, mid_y, distance, angle_rad)`.
    prev_pair: Option<[f32; 4]>,
}

impl TouchTracker {
    pub(super) fn active_count(&self) -> usize {
        self.points.iter().filter(|p| p.is_some()).count()
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = TouchPoint> + '_ {
        self.points.iter().filter_map(|p| {
            p.map(|t| TouchPoint {
                id: t.id,
                x: t.x,
                y: t.y,
            })
        })
    }

    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    fn upsert(&mut self, id: u64, x: i32, y: i32) -> bool {
        if let Some(slot) = self
            .points
            .iter_mut()
            .find(|p| p.is_some_and(|t| t.id == id))
        {
            *slot = Some(ActiveTouch {
                id,
                start_x: x,
                start_y: y,
                x,
                y,
            });
            return true;
        }
        if let Some(slot) = self.points.iter_mut().find(|p| p.is_none()) {
            *slot = Some(ActiveTouch {
                id,
                start_x: x,
                start_y: y,
                x,
                y,
            });
            true
        } else {
            false
        }
    }

    fn move_point(&mut self, id: u64, x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
        let slot = self
            .points
            .iter_mut()
            .find(|p| p.is_some_and(|t| t.id == id))?;
        let t = slot.as_mut()?;
        let dx = x.saturating_sub(t.x);
        let dy = y.saturating_sub(t.y);
        t.x = x;
        t.y = y;
        Some((t.start_x, t.start_y, dx, dy))
    }

    fn remove(&mut self, id: u64) -> Option<ActiveTouch> {
        let slot = self
            .points
            .iter_mut()
            .find(|p| p.is_some_and(|t| t.id == id))?;
        slot.take()
    }

    fn pair_metrics(&self) -> Option<[f32; 4]> {
        let mut iter = self.points.iter().filter_map(|p| *p);
        let a = iter.next()?;
        let b = iter.next()?;
        if iter.next().is_some() {
            return None;
        }
        let mx = (a.x as f32 + b.x as f32) * 0.5;
        let my = (a.y as f32 + b.y as f32) * 0.5;
        let vx = b.x as f32 - a.x as f32;
        let vy = b.y as f32 - a.y as f32;
        let dist = vx.hypot(vy);
        let angle = vy.atan2(vx);
        Some([mx, my, dist, angle])
    }
}

fn wrap_degrees(mut deg: f32) -> f32 {
    while deg > 180.0 {
        deg -= 360.0;
    }
    while deg <= -180.0 {
        deg += 360.0;
    }
    deg
}

impl Ui {
    pub(super) fn has_scrollable_at(&self, x: i32, y: i32) -> bool {
        if let Some(open) = self.top_overlay()
            && open.owner.role != Role::Tooltip
            && open.max_scroll > 0
            && open.panel.contains(x, y)
        {
            return true;
        }
        if self
            .hit(x, y)
            .is_some_and(|id| matches!(id.role, Role::DataGrid | Role::HexView))
        {
            return true;
        }
        if let Some(id) = self.focus.filter(|id| id.role == Role::TextArea)
            && self
                .layout
                .nodes
                .iter()
                .find(|n| n.leaf.id == id)
                .is_some_and(|n| n.visible.is_some_and(|b| b.contains(x, y)))
        {
            return true;
        }
        let first = self.blocking_overlay().map_or(0, |open| open.first);
        self.layout.nodes[first..].iter().rev().any(|n| {
            matches!(n.leaf.appearance, Appearance::Scroll(s, _, _) if s.max() > 0)
                && !n.leaf.disabled
                && n.visible.is_some_and(|b| b.contains(x, y))
        })
    }

    pub(super) fn scroll_at(&mut self, x: i32, y: i32, dx: i32, dy: i32) -> Option<ElementId> {
        if let Some(open) = self.top_overlay()
            && open.owner.role != Role::Tooltip
            && open.max_scroll > 0
            && open.panel.contains(x, y)
        {
            let stack_idx = self.open.len() - 1;
            if dy != 0 {
                self.apply_menu_scroll(stack_idx, open.scroll.saturating_add(dy));
            }
            return None;
        }
        if let Some(id) = self.hit(x, y).filter(|id| id.role == Role::DataGrid) {
            let before = self.grids.get(id).map_or(0, |s| s.events.len());
            if self.grid_wheel(x, y, dx, dy) {
                return self
                    .grids
                    .get(id)
                    .is_some_and(|s| s.events.len() > before)
                    .then_some(id);
            }
        }
        if dy != 0
            && let Some(id) = self.hit(x, y).filter(|id| id.role == Role::HexView)
        {
            let before = self.hexes.get(id).map_or(0, |s| s.events.len());
            if self.hex_wheel(x, y, dy) {
                return self
                    .hexes
                    .get(id)
                    .is_some_and(|s| s.events.len() > before)
                    .then_some(id);
            }
        }
        if dy != 0 && self.text_wheel(x, y, dy) {
            return None;
        }
        if dy != 0 {
            return self.wheel(x, y, dy);
        }
        None
    }

    pub(super) fn handle_touch(
        &mut self,
        id: u64,
        x: i32,
        y: i32,
        phase: TouchPhase,
    ) -> Option<ElementId> {
        match phase {
            TouchPhase::Start => {
                if !self.touch.upsert(id, x, y) {
                    return None;
                }
                let count = self.touch.active_count();
                if count == 1 {
                    self.touch.primary = Some(id);
                    self.touch.scrolling = false;
                    self.touch.multi_active = false;
                    self.touch.prev_pair = None;
                    if self.intercept(Input::PointerDown { x, y }) {
                        return None;
                    }
                    return self.handle_pointer_down(x, y);
                }
                self.cancel_active_pointer();
                self.touch.scrolling = false;
                self.touch.multi_active = true;
                if count == 2
                    && let Some(metrics) = self.touch.pair_metrics()
                {
                    self.touch.prev_pair = Some(metrics);
                    self.gesture = Some(TouchGesture::Pinch {
                        x: metrics[0].round() as i32,
                        y: metrics[1].round() as i32,
                        delta: 0.0,
                        phase: TouchPhase::Start,
                    });
                } else {
                    self.touch.prev_pair = None;
                }
                None
            }
            TouchPhase::Move => {
                let Some((start_x, start_y, dx, dy)) = self.touch.move_point(id, x, y) else {
                    return None;
                };
                let count = self.touch.active_count();
                if count == 2
                    && let Some(cur) = self.touch.pair_metrics()
                {
                    if let Some(prev) = self.touch.prev_pair {
                        let scale_delta = if prev[2] > 1.0 {
                            (cur[2] - prev[2]) / prev[2]
                        } else {
                            0.0
                        };
                        let angle_deg = wrap_degrees((cur[3] - prev[3]).to_degrees());
                        let pan_dx = (cur[0] - prev[0]).round() as i32;
                        let pan_dy = (cur[1] - prev[1]).round() as i32;
                        let mx = cur[0].round() as i32;
                        let my = cur[1].round() as i32;
                        if scale_delta.abs() >= 0.005 {
                            self.gesture = Some(TouchGesture::Pinch {
                                x: mx,
                                y: my,
                                delta: scale_delta,
                                phase: TouchPhase::Move,
                            });
                        } else if angle_deg.abs() >= 0.5 {
                            self.gesture = Some(TouchGesture::Rotate {
                                x: mx,
                                y: my,
                                degrees: angle_deg,
                                phase: TouchPhase::Move,
                            });
                        } else if pan_dx != 0 || pan_dy != 0 {
                            self.gesture = Some(TouchGesture::Pan {
                                x: mx,
                                y: my,
                                dx: pan_dx,
                                dy: pan_dy,
                                phase: TouchPhase::Move,
                            });
                        }
                    }
                    self.touch.prev_pair = Some(cur);
                    return None;
                }
                if count == 1 && !self.touch.multi_active && self.touch.primary == Some(id) {
                    let direct_drag = self.dragging_slider()
                        || self.pointer.is_some_and(|p| {
                            p.role == Role::Splitter
                                || p.role == Role::Custom
                                || p.is_collection()
                                || p.role == Role::ScrollArea
                        });
                    let past_slop = (x - start_x).abs() >= TOUCH_SCROLL_SLOP
                        || (y - start_y).abs() >= TOUCH_SCROLL_SLOP;
                    if !direct_drag
                        && (self.touch.scrolling || (past_slop && self.has_scrollable_at(x, y)))
                    {
                        if !self.touch.scrolling {
                            self.cancel_active_pointer();
                            self.touch.scrolling = true;
                        }
                        if dx != 0 || dy != 0 {
                            return self.scroll_at(x, y, -dx, -dy);
                        }
                        return None;
                    }
                    return self.handle_pointer_move(x, y);
                }
                None
            }
            TouchPhase::End => {
                let prev_count = self.touch.active_count();
                if self.touch.remove(id).is_none() {
                    return None;
                }
                if prev_count == 2 {
                    self.touch.prev_pair = None;
                    self.gesture = Some(TouchGesture::Pinch {
                        x,
                        y,
                        delta: 0.0,
                        phase: TouchPhase::End,
                    });
                    return None;
                }
                if self.touch.active_count() == 0 {
                    let was_scroll = std::mem::take(&mut self.touch.scrolling);
                    let was_multi = std::mem::take(&mut self.touch.multi_active);
                    self.touch.primary = None;
                    self.touch.prev_pair = None;
                    if was_scroll || was_multi {
                        self.cancel_active_pointer();
                        return None;
                    }
                    let res = self.handle_pointer_up(x, y);
                    self.move_pointer(None);
                    return res;
                }
                None
            }
            TouchPhase::Cancel => {
                let _ = self.touch.remove(id);
                if self.touch.active_count() == 0 {
                    self.touch.clear();
                } else {
                    self.touch.prev_pair = None;
                }
                self.cancel_active_pointer();
                None
            }
        }
    }

    pub(super) fn handle_pan(
        &mut self,
        x: i32,
        y: i32,
        dx: i32,
        dy: i32,
        phase: TouchPhase,
    ) -> Option<ElementId> {
        self.gesture = Some(TouchGesture::Pan {
            x,
            y,
            dx,
            dy,
            phase,
        });
        if phase == TouchPhase::Move && (dx != 0 || dy != 0) {
            return self.scroll_at(x, y, -dx, -dy);
        }
        None
    }

    pub(super) fn handle_pen(
        &mut self,
        x: i32,
        y: i32,
        pressure_q16: u16,
        tilt_x: i16,
        tilt_y: i16,
        phase: PenPhase,
    ) -> Option<ElementId> {
        self.pen = Some(PenPoint {
            x,
            y,
            pressure: f32::from(pressure_q16) / 65535.0,
            tilt_x: f32::from(tilt_x) * 0.1,
            tilt_y: f32::from(tilt_y) * 0.1,
            phase,
        });
        match phase {
            PenPhase::Down => {
                if self.intercept(Input::PointerDown { x, y }) {
                    return None;
                }
                self.handle_pointer_down(x, y)
            }
            PenPhase::Move => self.handle_pointer_move(x, y),
            PenPhase::Up => self.handle_pointer_up(x, y),
            PenPhase::Cancel => {
                self.cancel_active_pointer();
                None
            }
        }
    }
}
