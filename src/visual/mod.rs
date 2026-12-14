//! Optional, application-driven drawing. All viewports are logical, half-open rectangles.
use crate::{
    Affine, Canvas, Color, DrawError, DrawResult, Ink, Input, Path, Point, Rect, Scene, Stroke,
    TextEngine, TextStyle, plot::*,
};
mod chart;
mod editor;
mod handles;
mod image;
pub use chart::*;
pub use editor::*;
pub use handles::*;
pub use image::*;

/// Logical viewport limited to 8192 units on either axis.
#[derive(Clone, Copy, Debug)]
pub struct View {
    rect: Rect,
    l: i32,
    t: i32,
    w: i32,
    h: i32,
}
impl View {
    pub fn new(rect: Rect) -> Option<Self> {
        let [l, t, r, b] = rect.edges();
        let (w, h) = (r.checked_sub(l)?, b.checked_sub(t)?);
        ((1..=8192).contains(&w)
            && (1..=8192).contains(&h)
            && [l, t].iter().all(|v| v.unsigned_abs() <= 1_000_000))
        .then_some(Self { rect, l, t, w, h })
    }
    pub fn bounds(self) -> Rect {
        self.rect
    }
    pub fn grid(self, scene: &mut Scene, step: i32, color: Color) {
        if step < 4 {
            return;
        }
        for x in (0..self.w).step_by(step as usize) {
            scene.rect(Rect::new(self.l + x, self.t, 1, self.h), self.rect, color)
        }
        for y in (0..self.h).step_by(step as usize) {
            scene.rect(Rect::new(self.l, self.t + y, self.w, 1), self.rect, color)
        }
    }
    pub fn crosshair(self, scene: &mut Scene, [x, y]: Point, color: Color) {
        if inside(self.rect, [x, y]) {
            scene.rect(Rect::new(x as i32, self.t, 1, self.h), self.rect, color);
            scene.rect(Rect::new(self.l, y as i32, self.w, 1), self.rect, color);
        }
    }
    pub fn selection(self, scene: &mut Scene, b: Rect, color: Color) {
        let Some(b) = b.intersect(self.rect) else {
            return;
        };
        let [l, t, r, d] = b.edges();
        scene.rect(b, self.rect, color.opacity(28));
        for x in [l, r - 1] {
            scene.rect(Rect::new(x, t, 1, d - t), self.rect, color);
            for y in [t, d - 1] {
                scene.rounded_rect(Rect::new(x - 3, y - 3, 7, 7), self.rect, 2, color)
            }
        }
        for y in [t, d - 1] {
            scene.rect(Rect::new(l, y, r - l, 1), self.rect, color)
        }
    }
}
fn inside(r: Rect, p: Point) -> bool {
    p.iter().all(|v| v.is_finite()) && r.contains(p[0].floor() as i32, p[1].floor() as i32)
}

pub use crate::Subject;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    Hover(Point),
    Press(Option<Subject>, Point),
    Drag(Option<Subject>, Point, Point),
    Release(Option<Subject>, Point),
    Zoom(Point, i32),
    Cancel,
}
/// Forward ordinary Input only for the unblocked viewport. The application's
/// spatial query is called once on press. Cancel before changing document.
#[derive(Default)]
pub struct Pointer {
    grab: Option<(Option<Subject>, Point)>,
}
impl Pointer {
    pub fn input(
        &mut self,
        event: Input<'_>,
        view: View,
        world: Affine,
        hit: impl FnOnce(Point) -> Option<Subject>,
    ) -> Option<Gesture> {
        let (x, y) = match event {
            Input::PointerDown { x, y }
            | Input::PointerUp { x, y }
            | Input::PointerMove { x, y }
            | Input::Wheel { x, y, .. } => (x, y),
            Input::Cancel | Input::PointerLeave => {
                return self.grab.take().map(|_| Gesture::Cancel);
            }
            _ => return None,
        };
        let Some(inv) = world.inverse() else {
            return self.grab.take().map(|_| Gesture::Cancel);
        };
        let p = inv.map([x as f64, y as f64]);
        let over = view.rect.contains(x, y);
        match event {
            Input::PointerDown { .. } if over => {
                let object = hit(p);
                self.grab = Some((object, p));
                Some(Gesture::Press(object, p))
            }
            Input::PointerUp { .. } => self.grab.take().map(|(obj, _)| Gesture::Release(obj, p)),
            Input::PointerMove { .. } => {
                if let Some((obj, last)) = &mut self.grab {
                    if *last == p {
                        return None;
                    }
                    Some(Gesture::Drag(*obj, std::mem::replace(last, p), p))
                } else {
                    over.then_some(Gesture::Hover(p))
                }
            }
            Input::Wheel { delta, .. } if over && delta != 0 => Some(Gesture::Zoom(p, delta)),
            _ => None,
        }
    }
}
