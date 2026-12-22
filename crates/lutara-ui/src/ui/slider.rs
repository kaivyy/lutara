//! Integer range policy and pointer sampling, independent of painting.
use crate::core::RectExt;
use std::ops::RangeInclusive;

use super::{ElementId, Key, Label, Ui, layout::Layout};
use crate::{Color, Rect};

/// Shared visual track coordinates for a paired dual-thumb range slider (`RangeSlider`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RangeTrack {
    pub full_min: i32,
    pub full_max: i32,
    pub peer: i32,
    pub upper: bool,
}

/// Cold optional visual customization for circular / rotary sliders.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CircularVisual {
    pub style: crate::CircularSliderStyle,
    pub unit: String,
    pub value_style: Option<crate::TextStyle>,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub center_fx: Option<super::accents::SurfaceFx>,
}

/// Resolved logical geometry shared identically by layout, pointer drag, hit-testing, and painting.
#[derive(Clone, Copy, Debug)]
pub(super) struct CircularGeom {
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub dial_box: i32,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub diameter: i32,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub track_thickness: i32,
    pub thumb_diameter: i32,
    pub cx: f32,
    pub cy: f32,
    pub radius: f32,
    pub start_deg: f32,
    pub sweep_deg: f32,
}

impl CircularGeom {
    pub(super) fn from_visual(
        bounds: Rect,
        circ: &CircularVisual,
        thumb_fx: Option<super::accents::SurfaceFx>,
    ) -> Self {
        let s = circ.style;
        let diameter = i32::from(s.diameter.unwrap_or(104));
        let track_thickness = i32::from(s.track_thickness.unwrap_or(10));
        let default_thumb = if matches!(thumb_fx, Some(super::accents::SurfaceFx::Liquid(_))) {
            22
        } else {
            18
        };
        let thumb_diameter = i32::from(s.thumb_size.unwrap_or(default_thumb));
        let dial_box = Self::dial_box_for(circ, thumb_fx);
        let bw = bounds.right().saturating_sub(bounds.left()).max(1);
        let cx = bounds.left() as f32 + bw as f32 * 0.5;
        let cy = bounds.top() as f32 + dial_box as f32 * 0.5;
        let radius = ((diameter - track_thickness) as f32 * 0.5).max(8.0);
        let start_deg = f32::from(s.start_angle.unwrap_or(135).rem_euclid(360));
        let sweep_deg = f32::from(s.sweep_angle.unwrap_or(270).clamp(30, 360));
        Self {
            dial_box,
            diameter,
            track_thickness,
            thumb_diameter,
            cx,
            cy,
            radius,
            start_deg,
            sweep_deg,
        }
    }

    pub(super) fn dial_box_for(
        circ: &CircularVisual,
        thumb_fx: Option<super::accents::SurfaceFx>,
    ) -> i32 {
        let s = circ.style;
        let diameter = i32::from(s.diameter.unwrap_or(104));
        let track_thickness = i32::from(s.track_thickness.unwrap_or(10));
        let default_thumb = if matches!(thumb_fx, Some(super::accents::SurfaceFx::Liquid(_))) {
            22
        } else {
            18
        };
        let thumb_d = i32::from(s.thumb_size.unwrap_or(default_thumb));
        let thumb_over = (thumb_d - track_thickness).max(0);
        diameter + thumb_over.max(16) + 10
    }

    pub(super) fn thumb_center(self, frac: f32) -> (f32, f32) {
        let theta = (self.start_deg + frac.clamp(0.0, 1.0) * self.sweep_deg).to_radians();
        (
            self.cx + self.radius * theta.cos(),
            self.cy + self.radius * theta.sin(),
        )
    }

    pub(super) fn frac_at(self, x: i32, y: i32) -> f32 {
        let dx = x as f32 - self.cx;
        let dy = y as f32 - self.cy;
        let ang = dy.atan2(dx).to_degrees().rem_euclid(360.0);
        let rel = (ang - self.start_deg).rem_euclid(360.0);
        if self.sweep_deg >= 359.5 {
            (rel / 360.0).clamp(0.0, 1.0)
        } else if rel <= self.sweep_deg {
            (rel / self.sweep_deg).clamp(0.0, 1.0)
        } else {
            let dead = 360.0 - self.sweep_deg;
            if rel <= self.sweep_deg + dead * 0.5 {
                1.0
            } else {
                0.0
            }
        }
    }
}

/// Cold optional visual customization for [`Slider`] (`0 B` heap when default).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SliderVisual {
    pub style: crate::SliderStyle,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub thumb_fx: Option<super::accents::SurfaceFx>,
    pub circular: Option<CircularVisual>,
}

impl SliderVisual {
    pub(super) fn thumb_dims(visual: Option<&Self>) -> (i32, i32) {
        if let Some(v) = visual {
            if let Some((w, h)) = v.style.thumb_size {
                return (i32::from(w), i32::from(h));
            }
            if matches!(v.thumb_fx, Some(super::accents::SurfaceFx::Liquid(_))) {
                return (30, 20);
            }
        }
        (Slider::RADIUS * 2, Slider::RADIUS * 2)
    }

    pub(super) fn track_height_px(visual: Option<&Self>) -> i32 {
        visual
            .and_then(|v| v.style.track_height)
            .map_or(4, i32::from)
    }

    pub(super) fn row_height(visual: Option<&Self>) -> i32 {
        let (_, th) = Self::thumb_dims(visual);
        let tr = Self::track_height_px(visual);
        let ticks_h = if visual.is_some_and(|v| v.style.ticks.is_some()) {
            6
        } else {
            0
        };
        Slider::TRACK_HEIGHT
            .max(th + 10 + ticks_h)
            .max(tr + 10 + ticks_h)
    }

    pub(super) fn press_swell_pct(visual: Option<&Self>) -> (u8, u8) {
        if let Some(v) = visual {
            if let Some(circ) = &v.circular {
                if let Some(p) = circ.style.press_swell {
                    return (p, p);
                }
                if matches!(v.thumb_fx, Some(super::accents::SurfaceFx::Liquid(_))) {
                    return (24, 24);
                }
                return (0, 0);
            }
            if let Some(sw) = v.style.press_swell {
                return sw;
            }
            if matches!(v.thumb_fx, Some(super::accents::SurfaceFx::Liquid(_))) {
                return (16, 28);
            }
        }
        (0, 0)
    }

    pub(super) fn is_circular(visual: Option<&Self>) -> bool {
        visual.is_some_and(|v| v.circular.is_some())
    }
}

/// A horizontal control with a label and a numeric readout.
pub struct Slider {
    pub(super) label: Label,
    pub(super) state: SliderState,
    pub(super) range: Option<RangeTrack>,
    pub(super) disabled: bool,
    pub(super) accent: Option<Color>,
    pub(super) visual: Option<Box<SliderVisual>>,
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
            range: None,
            disabled: false,
            accent: None,
            visual: None,
        }
    }

    /// Pair this slider onto a shared dual-thumb range track spanning `full`, with the
    /// opposing thumb at `peer`. Keyboard focus, semantics, and `slider_change` remain
    /// independent per thumb while painting and pointer hit-testing share one track.
    pub(crate) fn range_thumb(mut self, full: RangeInclusive<i32>, peer: i32, upper: bool) -> Self {
        let (full_min, full_max) = full.into_inner();
        if full_min < full_max {
            self.range = Some(RangeTrack {
                full_min,
                full_max,
                peer: peer.clamp(full_min, full_max),
                upper,
            });
        }
        self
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

    /// Override label and readout typography.
    pub fn text_style(mut self, style: crate::TextStyle) -> Self {
        self.label = self.label.text_style(style);
        self
    }

    /// Apply a full [`crate::SliderStyle`] override (track height/radius/colors/border,
    /// thumb size/radius/fill/border/shadow, and press swell).
    pub fn style(mut self, style: crate::SliderStyle) -> Self {
        self.visual.get_or_insert_with(Default::default).style = style;
        self
    }

    /// Override track thickness in logical pixels (`2..=24`, default `4`).
    pub fn track_height(mut self, pixels: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.track_height(pixels);
        self
    }

    /// Override track corner radius in logical pixels (`0` for sharp square track).
    pub fn track_radius(mut self, pixels: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.track_radius(pixels);
        self
    }

    /// Override the inactive track background color.
    pub fn track_color(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.track_color(color);
        self
    }

    /// Override the active filled track color.
    pub fn fill_color(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.fill_color(color);
        self
    }

    /// Add an optional outline border around the track.
    pub fn track_border(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.track_border(color);
        self
    }

    /// Override track outline thickness in logical pixels (`1..=6`, default `1`).
    pub fn track_border_width(mut self, pixels: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.track_border_width(pixels);
        self
    }

    /// Override the thumb `(width, height)` in logical pixels (`8..=48`; e.g. `(18, 18)` circle,
    /// `(28, 18)` capsule, `(10, 24)` vertical fader bar).
    pub fn thumb_size(mut self, width: u8, height: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_size(width, height);
        self
    }

    /// Override the thumb corner radius in logical pixels (`0` = square, `24` = pill/circle).
    pub fn thumb_radius(mut self, pixels: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_radius(pixels);
        self
    }

    /// Override the solid thumb interior fill color.
    pub fn thumb_fill(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_fill(color);
        self
    }

    /// Override the thumb border/ring color (also layers cleanly over blur or liquid-glass thumbs).
    pub fn thumb_border(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_border(color);
        self
    }

    /// Override the thumb border stroke thickness (`0..=6`; `0` renders a borderless thumb).
    pub fn thumb_border_width(mut self, pixels: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_border_width(pixels);
        self
    }

    /// Override the thumb drop-shadow blur softness (`0` disables, `1..=32`).
    pub fn thumb_shadow(mut self, pixels: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_shadow(pixels);
        self
    }

    /// Override the thumb drop-shadow RGBA tint.
    pub fn thumb_shadow_color(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_shadow_color(color);
        self
    }

    /// Override the thumb drop-shadow `(dx, dy)` offset in logical pixels (`-32..=32`).
    pub fn thumb_shadow_offset(mut self, dx: i8, dy: i8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_shadow_offset(dx, dy);
        self
    }

    /// Configure thumb `(width_pct, height_pct)` swell while pressed or dragging (`0..=60`).
    pub fn press_swell(mut self, width_pct: u8, height_pct: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.press_swell(width_pct, height_pct);
        self
    }

    /// Show evenly spaced tick marks beneath the track (`2..=25`). Values `< 2` disable ticks.
    pub fn ticks(mut self, count: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.ticks(count);
        self
    }

    /// Override tick mark color (defaults to theme `border`).
    pub fn tick_color(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.tick_color(color);
        self
    }

    /// Show a floating current-value pill above the thumb when hovered, focused, or dragged.
    pub fn show_value_bubble(mut self, show: bool) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.show_value_bubble(show);
        self
    }

    /// Render the slider thumb as a real optical [`crate::LiquidGlass`] refracting lens
    /// that bends and magnifies the track beneath it (fully customizable via `LiquidGlass`
    /// and [`Self::thumb_size`] / [`Self::thumb_radius`] / [`Self::press_swell`]).
    pub fn thumb_liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.thumb_fx = Some(super::accents::SurfaceFx::Liquid(glass));
        self
    }

    /// Render the slider thumb with a plain frosted [`crate::BackdropBlur`] surface.
    pub fn thumb_backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.thumb_fx = Some(super::accents::SurfaceFx::Blur(blur));
        self
    }

    /// Default optical lens tuning shared by `Slider::liquid_thumb()` and
    /// `RangeSlider::liquid_thumb()` (proportioned for compact thumb radii).
    pub(crate) fn default_liquid_glass() -> crate::LiquidGlass {
        crate::LiquidGlass::capsule()
            .bevel(8)
            .refraction(18)
            .magnification(114)
            .dispersion(10)
            .rim_light(108)
            .specular(135)
            .edge_absorption(68)
            .tint(Color(255, 255, 255, 34))
    }

    /// Ergonomic preset for an iOS-style refracting Liquid Glass capsule thumb (`30 x 20`
    /// crystal capsule that swells smoothly on press/drag). Every parameter remains editable
    /// via `.thumb_size(...)`, `.thumb_liquid_glass(...)`, `.track_height(...)`, or `.style(...)`.
    pub fn liquid_thumb(self) -> Self {
        self.thumb_liquid_glass(Self::default_liquid_glass())
    }

    pub(crate) fn with_visual(mut self, visual: Option<SliderVisual>) -> Self {
        self.visual = visual.map(Box::new);
        self
    }

    // Reserve room for the thumb and focus ring even at the endpoints.
    pub(super) fn track_for(bounds: Rect, visual: Option<&SliderVisual>) -> (i32, i32) {
        let width = bounds.right().saturating_sub(bounds.left());
        let (tw, _) = SliderVisual::thumb_dims(visual);
        let half_w = (tw + 1) / 2;
        let inset = (half_w + 4).min((width - 1).max(0) / 2);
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

    pub(super) fn thumb_with(
        self,
        bounds: Rect,
        range: Option<RangeTrack>,
        visual: Option<&SliderVisual>,
    ) -> i32 {
        let (start, width) = Slider::track_for(bounds, visual);
        let (vmin, vmax) = match range {
            Some(r) => (r.full_min, r.full_max),
            None => (self.min, self.max),
        };
        let span = (i64::from(vmax) - i64::from(vmin)).max(1);
        let offset = i64::from(self.value) - i64::from(vmin);
        start.saturating_add(((offset * i64::from(width) + span / 2) / span) as i32)
    }

    pub(super) fn peer_thumb(bounds: Rect, r: RangeTrack, visual: Option<&SliderVisual>) -> i32 {
        let (start, width) = Slider::track_for(bounds, visual);
        let span = (i64::from(r.full_max) - i64::from(r.full_min)).max(1);
        let offset = i64::from(r.peer) - i64::from(r.full_min);
        start.saturating_add(((offset * i64::from(width) + span / 2) / span) as i32)
    }

    fn at_with(
        self,
        bounds: Rect,
        x: i32,
        range: Option<RangeTrack>,
        visual: Option<&SliderVisual>,
    ) -> i32 {
        let (start, width) = Slider::track_for(bounds, visual);
        let pixel = x.saturating_sub(start).clamp(0, width);
        match range {
            Some(r) => {
                let full_span = (i64::from(r.full_max) - i64::from(r.full_min)).max(1);
                let raw = i64::from(r.full_min)
                    + (i64::from(pixel) * full_span + i64::from(width) / 2) / i64::from(width);
                let clamped = raw.clamp(i64::from(self.min), i64::from(self.max));
                self.snap(clamped - i64::from(self.min), 1)
            }
            None => self.snap(i64::from(pixel) * self.span(), i64::from(width)),
        }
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
    last_y: i32,
    last_value: i32,
    vertical_circular: bool,
    start_y: i32,
    start_value: i32,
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
        self.pointer.is_some_and(|id| self.is_builtin_slider(id))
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

    pub(super) fn slide(&mut self, x: i32, y: i32, down: bool) -> Option<ElementId> {
        let id = self.pointer?;
        if !down && x == self.drag.last_x && y == self.drag.last_y {
            return None;
        }
        let node = self.layout.nodes.iter().find(|n| n.leaf.id == id)?;
        let state = node.leaf.slider()?;
        let range = node.leaf.slider_range();
        let visual = node.leaf.slider_visual();
        if let Some(v) = visual
            && let Some(circ) = &v.circular
        {
            let geom = CircularGeom::from_visual(node.bounds, circ, v.thumb_fx);
            let dist = (x as f32 - geom.cx).hypot(y as f32 - geom.cy);
            if down {
                let vertical = dist < geom.radius * 0.42;
                let cur_frac = (i64::from(state.value) - i64::from(state.min)) as f32
                    / state.span().max(1) as f32;
                let (tx, ty) = geom.thumb_center(cur_frac);
                let on_thumb =
                    (x as f32 - tx).hypot(y as f32 - ty) <= geom.thumb_diameter as f32 * 0.55;
                self.drag = Drag {
                    grab: 0,
                    last_x: x,
                    last_y: y,
                    last_value: state.value,
                    vertical_circular: vertical,
                    start_y: y,
                    start_value: state.value,
                };
                if vertical || on_thumb {
                    return None;
                }
            }
            self.drag.last_x = x;
            self.drag.last_y = y;
            let value = if self.drag.vertical_circular {
                let dy = i64::from(self.drag.start_y) - i64::from(y);
                let delta = (dy * state.span() + 70 * dy.signum()) / 140;
                let raw = (i64::from(self.drag.start_value) + delta)
                    .clamp(i64::from(state.min), i64::from(state.max));
                state.snap(raw - i64::from(state.min), 1)
            } else {
                let frac = geom.frac_at(x, y);
                let scaled = (f64::from(frac) * state.span() as f64 * 1000.0).round() as i64;
                state.snap(scaled.clamp(0, state.span() * 1000), 1000)
            };
            let last = std::mem::replace(&mut self.drag.last_value, value);
            self.slider_proposal = (value != last && value != state.value).then_some(value);
            return self.slider_proposal.map(|_| id);
        }
        if !down && x == self.drag.last_x {
            return None;
        }
        if down {
            let (tw, _) = SliderVisual::thumb_dims(visual);
            let grab = x.saturating_sub(state.thumb_with(node.bounds, range, visual));
            let on_thumb = grab.unsigned_abs() <= ((tw + 1) / 2) as u32;
            self.drag = Drag {
                grab: if on_thumb { grab } else { 0 },
                last_x: x,
                last_y: y,
                last_value: state.value,
                vertical_circular: false,
                start_y: y,
                start_value: state.value,
            };
            if on_thumb {
                return None;
            }
        }
        self.drag.last_x = x;
        self.drag.last_y = y;
        let value = state.at_with(node.bounds, x.saturating_sub(self.drag.grab), range, visual);
        let last = std::mem::replace(&mut self.drag.last_value, value);
        self.slider_proposal = (value != last && value != state.value).then_some(value);
        self.slider_proposal.map(|_| id)
    }
}

/// Interactive circular / rotary knob slider sharing [`Slider`] keyboard navigation, semantics
/// (`Role::Slider`), and [`Ui::slider_change`], with direct polar arc dragging, vertical center-knob
/// dragging, analytic anti-aliased arc + radial tick marks, full [`crate::CircularSliderStyle`]
/// customization, and optional `LiquidGlass` / `BackdropBlur` center cap and arc thumb.
pub struct CircularSlider {
    inner: Slider,
}

impl CircularSlider {
    /// Create a 270-degree rotary dial slider (`135°` start -> `270°` sweep) suitable for
    /// studio controls, audio knobs, thermostats, and ECU dials.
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
        let mut inner = Slider::new(key, label, value, range, step);
        inner.visual = Some(Box::new(SliderVisual {
            style: crate::SliderStyle::default(),
            thumb_fx: None,
            circular: Some(CircularVisual::default()),
        }));
        Self { inner }
    }

    /// Create a full 360-degree circular ring slider starting at 12 o'clock (`270°` start,
    /// `360°` sweep).
    pub fn ring(
        key: &'static str,
        label: impl Into<String>,
        value: i32,
        range: RangeInclusive<i32>,
        step: i32,
    ) -> Self {
        Self::new(key, label, value, range, step).arc_angles(270, 360)
    }

    fn circular_mut(&mut self) -> &mut CircularVisual {
        self.inner
            .visual
            .get_or_insert_with(Default::default)
            .circular
            .get_or_insert_with(Default::default)
    }

    /// Exclude this circular slider from input and focus traversal.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.disabled(disabled);
        self
    }

    /// Override the active arc, thumb outline, and accent tint.
    pub fn accent(mut self, color: Color) -> Self {
        self.inner = self.inner.accent(color);
        self
    }

    /// Apply a full [`crate::CircularSliderStyle`] preset or token override.
    pub fn style(mut self, style: crate::CircularSliderStyle) -> Self {
        self.circular_mut().style = style;
        self
    }

    /// Outer arc diameter in logical pixels (`48..=240`, default `104`).
    pub fn diameter(mut self, pixels: u16) -> Self {
        let c = self.circular_mut();
        c.style = c.style.diameter(pixels);
        self
    }

    /// Arc stroke thickness in logical pixels (`2..=24`, default `10`).
    pub fn track_thickness(mut self, pixels: u8) -> Self {
        let c = self.circular_mut();
        c.style = c.style.track_thickness(pixels);
        self
    }

    /// Configure start angle in degrees (`0` = 3 o'clock, `135` = bottom-left, `270` = 12 o'clock)
    /// and clockwise sweep angle (`30..=360`).
    pub fn arc_angles(mut self, start_deg: i16, sweep_deg: u16) -> Self {
        let c = self.circular_mut();
        c.style = c.style.arc_angles(start_deg, sweep_deg);
        self
    }

    /// Override the inactive background arc color.
    pub fn track_color(mut self, color: Color) -> Self {
        let c = self.circular_mut();
        c.style = c.style.track_color(color);
        self
    }

    /// Override the active filled arc color.
    pub fn fill_color(mut self, color: Color) -> Self {
        let c = self.circular_mut();
        c.style = c.style.fill_color(color);
        self
    }

    /// Override the inner circular dial cap fill (`Color::TRANSPARENT` for an open hollow ring).
    pub fn center_fill(mut self, color: Color) -> Self {
        let c = self.circular_mut();
        c.style = c.style.center_fill(color);
        self
    }

    /// Add or override a border around the inner circular dial cap.
    pub fn center_border(mut self, color: Color) -> Self {
        let c = self.circular_mut();
        c.style = c.style.center_border(color);
        self
    }

    /// Override inner dial cap border thickness (`0..=6`, `0` disables).
    pub fn center_border_width(mut self, pixels: u8) -> Self {
        let c = self.circular_mut();
        c.style = c.style.center_border_width(pixels);
        self
    }

    /// Override inner dial cap drop-shadow blur softness (`0..=32`).
    pub fn center_shadow(mut self, pixels: u8) -> Self {
        let c = self.circular_mut();
        c.style = c.style.center_shadow(pixels);
        self
    }

    /// Render the inner dial cap as a real refracting [`crate::LiquidGlass`] dome.
    pub fn center_liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.circular_mut().center_fx = Some(super::accents::SurfaceFx::Liquid(glass));
        self
    }

    /// Render the inner dial cap with frosted [`crate::BackdropBlur`].
    pub fn center_backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.circular_mut().center_fx = Some(super::accents::SurfaceFx::Blur(blur));
        self
    }

    /// Ergonomic preset for a refracting Liquid Glass circular center dome.
    pub fn liquid_center(self) -> Self {
        self.center_liquid_glass(
            crate::LiquidGlass::capsule()
                .bevel(12)
                .refraction(16)
                .magnification(110)
                .dispersion(8)
                .rim_light(96)
                .specular(125)
                .edge_absorption(72)
                .tint(Color(255, 255, 255, 28)),
        )
    }

    /// Draw `count` (`0..=36`) subtle radial tick marks around the dial perimeter.
    pub fn ticks(mut self, count: u8) -> Self {
        let c = self.circular_mut();
        c.style = c.style.ticks(count);
        self
    }

    /// Override radial tick mark color.
    pub fn tick_color(mut self, color: Color) -> Self {
        let c = self.circular_mut();
        c.style = c.style.tick_color(color);
        self
    }

    /// Show or hide the circular thumb riding along the arc (default `true`).
    pub fn show_thumb(mut self, show: bool) -> Self {
        let c = self.circular_mut();
        c.style = c.style.show_thumb(show);
        self
    }

    /// Override the circular arc thumb diameter in logical pixels (`8..=40`).
    pub fn thumb_size(mut self, pixels: u8) -> Self {
        let c = self.circular_mut();
        c.style = c.style.thumb_size(pixels);
        self
    }

    /// Override the solid arc thumb interior fill color.
    pub fn thumb_fill(mut self, color: Color) -> Self {
        let c = self.circular_mut();
        c.style = c.style.thumb_fill(color);
        self
    }

    /// Override the arc thumb border color.
    pub fn thumb_border(mut self, color: Color) -> Self {
        let c = self.circular_mut();
        c.style = c.style.thumb_border(color);
        self
    }

    /// Override the arc thumb border thickness (`0..=6`; `0` renders a borderless thumb).
    pub fn thumb_border_width(mut self, pixels: u8) -> Self {
        let c = self.circular_mut();
        c.style = c.style.thumb_border_width(pixels);
        self
    }

    /// Override arc thumb drop-shadow blur softness (`0` disables, `1..=32`).
    pub fn thumb_shadow(mut self, pixels: u8) -> Self {
        let c = self.circular_mut();
        c.style = c.style.thumb_shadow(pixels);
        self
    }

    /// Override arc thumb drop-shadow RGBA tint.
    pub fn thumb_shadow_color(mut self, color: Color) -> Self {
        let c = self.circular_mut();
        c.style = c.style.thumb_shadow_color(color);
        self
    }

    /// Override arc thumb drop-shadow `(dx, dy)` offset (`-32..=32`).
    pub fn thumb_shadow_offset(mut self, dx: i8, dy: i8) -> Self {
        let c = self.circular_mut();
        c.style = c.style.thumb_shadow_offset(dx, dy);
        self
    }

    /// Render the circular arc thumb as a refracting [`crate::LiquidGlass`] water droplet.
    pub fn thumb_liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.inner = self.inner.thumb_liquid_glass(glass);
        self
    }

    /// Render the circular arc thumb with frosted [`crate::BackdropBlur`].
    pub fn thumb_backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.inner = self.inner.thumb_backdrop(blur);
        self
    }

    /// Ergonomic preset for a refracting Liquid Glass droplet thumb that swells on press/drag.
    pub fn liquid_thumb(self) -> Self {
        self.thumb_liquid_glass(Slider::default_liquid_glass())
    }

    /// Configure thumb percentage swell while pressed or dragging (`0..=60`).
    pub fn press_swell(mut self, pct: u8) -> Self {
        let c = self.circular_mut();
        c.style = c.style.press_swell(pct);
        self
    }

    /// Optional unit suffix appended to the centered value readout (e.g. `"%"`, `"°C"`, `"dB"`).
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.circular_mut().unit = unit.into();
        self
    }

    /// Show or hide the centered value readout inside the dial (default `true`).
    pub fn show_value(mut self, show: bool) -> Self {
        let c = self.circular_mut();
        c.style = c.style.show_value(show);
        self
    }

    /// Show or hide the caption label centered below the dial (default `true`).
    pub fn show_label(mut self, show: bool) -> Self {
        let c = self.circular_mut();
        c.style = c.style.show_label(show);
        self
    }

    /// Override the centered numeric readout typography.
    pub fn value_style(mut self, style: crate::TextStyle) -> Self {
        self.circular_mut().value_style = Some(style);
        self
    }

    /// Override the caption label typography.
    pub fn text_style(mut self, style: crate::TextStyle) -> Self {
        self.inner = self.inner.text_style(style);
        self
    }

    /// Convert into the underlying [`Slider`] node for generic containers.
    pub fn into_slider(self) -> Slider {
        self.inner
    }
}

impl From<CircularSlider> for Slider {
    fn from(circular: CircularSlider) -> Self {
        circular.into_slider()
    }
}
