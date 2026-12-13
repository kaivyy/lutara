//! Integer range policy and pointer sampling, independent of painting.
use crate::core::RectExt;
use std::ops::RangeInclusive;

use super::{ElementId, Key, Label, Role, Ui, layout::Layout};
use crate::{Color, Rect};

/// A horizontal control with a label and a numeric readout.
pub struct Slider {
    pub(super) label: Label,
    pub(super) state: SliderState,
    pub(super) disabled: bool,
    pub(super) accent: Option<Color>,
}

/// The committed snapshot exposed by semantic inspection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SliderState {
    pub value: i32,
    pub min: i32,
    pub max: i32,
    pub step: i32,
}

impl Slider {
    pub(super) const TRACK_HEIGHT: i32 = 32;
    pub(super) const RADIUS: i32 = 9;

    /// Clamp the supplied value and snap to the nearest stop, breaking ties
    /// upward. Stops start at the minimum and always include the maximum.
    ///
    /// # Panics
    /// Panics if the minimum is not below the maximum or the step is nonpositive.
    pub fn new(
        key: &'static str,
        label: impl Into<String>,
        value: i32,
        range: RangeInclusive<i32>,
        step: i32,
    ) -> Self {
        let (min, max) = range.into_inner();
        assert!(min < max, "slider minimum must be below maximum");
        assert!(step > 0, "slider step must be positive");
        let mut state = SliderState {
            value,
            min,
            max,
            step,
        };
        state.value = state.snap(i64::from(value.clamp(min, max)) - i64::from(min), 1);
        Self {
            label: Label::themed(key, label),
            state,
            disabled: false,
            accent: None,
        }
    }

    /// Exclude this slider from input and focus traversal.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Override the filled track, thumb outline and value ink together.
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    // Reserve room for the thumb and focus ring even at the endpoints.
    pub(super) fn track(bounds: Rect) -> (i32, i32) {
        let width = bounds.right().saturating_sub(bounds.left());
        let inset = (Self::RADIUS + 4).min((width - 1).max(0) / 2);
        (bounds.left() + inset, (width - 2 * inset).max(1))
    }
}

impl SliderState {
    fn span(self) -> i64 {
        i64::from(self.max) - i64::from(self.min)
    }

    // Work in units of 1/scale to avoid rounding pointer positions twice.
    // A full u32 span times an i32 pixel width fits in i64.
    fn snap(self, offset: i64, scale: i64) -> i32 {
        let step = i64::from(self.step);
        let lower = offset / (step * scale) * step;
        let upper = (lower + step).min(self.span());
        let nearest = if offset - lower * scale < upper * scale - offset {
            lower
        } else {
            upper
        };
        (i64::from(self.min) + nearest) as i32
    }

    pub(super) fn thumb(self, bounds: Rect) -> i32 {
        let (start, width) = Slider::track(bounds);
        let offset = i64::from(self.value) - i64::from(self.min);
        start.saturating_add(((offset * i64::from(width) + self.span() / 2) / self.span()) as i32)
    }

    fn at(self, bounds: Rect, x: i32) -> i32 {
        let (start, width) = Slider::track(bounds);
        let pixel = x.saturating_sub(start).clamp(0, width);
        self.snap(i64::from(pixel) * self.span(), i64::from(width))
    }

    fn adjust(self, key: Key) -> Option<i32> {
        Some(match key {
            Key::Home => self.min,
            Key::End => self.max,
            Key::ArrowUp | Key::ArrowRight => self.value.saturating_add(self.step).min(self.max),
            Key::ArrowDown | Key::ArrowLeft => {
                let offset = i64::from(self.value) - i64::from(self.min);
                let step = i64::from(self.step);
                (i64::from(self.min) + (offset - 1).max(0) / step * step) as i32
            }
            _ => return None,
        })
    }
}

// The dispatcher owns the pressed ID. These samples are only used while
// that ID is a slider and are reset on every new press.
#[derive(Default)]
pub(super) struct Drag {
    grab: i32,
    last_x: i32,
    last_value: i32,
}

pub(super) fn compatible(old: &Layout, new: &Layout, id: ElementId) -> bool {
    let geometry = |layout: &Layout| {
        let node = layout.nodes.iter().find(|node| node.leaf.id == id)?;
        let state = node.leaf.slider()?;
        Some((node.bounds, node.visible, state.min, state.max, state.step))
    };
    geometry(old) == geometry(new)
}

impl Ui {
    /// Read the proposed value for the just-dispatched slider ID. Rebuild
    /// with this value to accept it. The next input or view clears the proposal.
    pub fn slider_change(&self, id: ElementId) -> Option<i32> {
        self.slider_proposal.filter(|_| self.focus == Some(id))
    }

    pub(crate) fn dragging_slider(&self) -> bool {
        self.pointer.is_some_and(|id| id.role == Role::Slider)
    }

    pub(super) fn slider_key(&mut self, key: Key) -> Option<ElementId> {
        if self.dragging_slider() {
            return None;
        }
        let id = self.focus?;
        let state = self
            .layout
            .nodes
            .iter()
            .find(|n| n.leaf.id == id)?
            .leaf
            .slider()?;
        let value = state.adjust(key)?;
        self.slider_proposal = (value != state.value).then_some(value);
        self.slider_proposal.map(|_| id)
    }

    pub(super) fn slide(&mut self, x: i32, down: bool) -> Option<ElementId> {
        let id = self.pointer?;
        if !down && x == self.drag.last_x {
            return None;
        }
        let node = self.layout.nodes.iter().find(|n| n.leaf.id == id)?;
        let state = node.leaf.slider()?;
        if down {
            let grab = x.saturating_sub(state.thumb(node.bounds));
            let on_thumb = grab.unsigned_abs() <= Slider::RADIUS as u32;
            self.drag = Drag {
                grab: if on_thumb { grab } else { 0 },
                last_x: x,
                last_value: state.value,
            };
            if on_thumb {
                return None;
            }
        }
        self.drag.last_x = x;
        let value = state.at(node.bounds, x.saturating_sub(self.drag.grab));
        let last = std::mem::replace(&mut self.drag.last_value, value);
        self.slider_proposal = (value != last && value != state.value).then_some(value);
        self.slider_proposal.map(|_| id)
    }
}
