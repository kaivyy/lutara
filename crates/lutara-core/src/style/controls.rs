use super::{Color, Spacing};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelTone {
    Heading,
    Subheading,
    #[default]
    Body,
    Muted,
    Caption,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
    Ghost,
    Destructive,
}

/// Visual animation style for activity spinner indicators.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpinnerVariant {
    /// Clean smooth-rotating 90-degree arc over a subtle 360-degree track ring.
    #[default]
    Ring,
    /// Three horizontal circular dots pulsing in a staggered wave.
    Dots,
    /// Four vertical rounded-cap equalizer bars pulsing in sequence.
    Bars,
    /// Soft central core orbited counter-directionally by two satellites.
    Orbit,
    /// Outer rotating ring paired with an inner swinging counter-arc.
    DualRing,
}

/// Coherent button padding scale derived from theme spacing tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Compact,
    #[default]
    Medium,
    Large,
}

impl ButtonSize {
    pub(crate) fn padding(self, spacing: Spacing) -> (u8, u8) {
        match self {
            Self::Compact => (
                spacing.button_x.saturating_sub(4).max(8),
                spacing.button_y.saturating_sub(4).max(4),
            ),
            Self::Medium => (spacing.button_x, spacing.button_y),
            Self::Large => (
                spacing.button_x.saturating_add(6),
                spacing.button_y.saturating_add(4),
            ),
        }
    }
}

/// Local overrides for a themed button, including independent per-state
/// fills, borders, foreground ink, border width, and shadow control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonStyle {
    pub fill: Option<Color>,
    pub foreground: Option<Color>,
    pub border: Option<Color>,
    pub focus: Option<Color>,
    pub radius: Option<u8>,
    pub padding: Option<(u8, u8)>,
    pub hover_fill: Option<Color>,
    pub pressed_fill: Option<Color>,
    pub hover_foreground: Option<Color>,
    pub pressed_foreground: Option<Color>,
    pub hover_border: Option<Color>,
    pub pressed_border: Option<Color>,
    pub disabled_fill: Option<Color>,
    pub disabled_foreground: Option<Color>,
    pub disabled_border: Option<Color>,
    pub border_width: Option<u8>,
    pub shadow: Option<u8>,
    pub shadow_color: Option<Color>,
    pub shadow_offset: Option<(i8, i8)>,
    pub sheen: Option<bool>,
    pub lift_lip: Option<u8>,
}

impl ButtonStyle {
    pub const fn new() -> Self {
        Self {
            fill: None,
            foreground: None,
            border: None,
            focus: None,
            radius: None,
            padding: None,
            hover_fill: None,
            pressed_fill: None,
            hover_foreground: None,
            pressed_foreground: None,
            hover_border: None,
            pressed_border: None,
            disabled_fill: None,
            disabled_foreground: None,
            disabled_border: None,
            border_width: None,
            shadow: None,
            shadow_color: None,
            shadow_offset: None,
            sheen: None,
            lift_lip: None,
        }
    }

    /// Theme-neutral tactile keycap style with top specular sheen, subtle outline, and soft elevation.
    pub const fn tactile() -> Self {
        Self::new().sheen(true).shadow(4).border_width(1)
    }

    pub const fn fill(mut self, color: Color) -> Self {
        self.fill = Some(color);
        self
    }

    pub const fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    pub const fn border(mut self, color: Color) -> Self {
        self.border = Some(color);
        self
    }

    pub const fn focus(mut self, color: Color) -> Self {
        self.focus = Some(color);
        self
    }

    pub const fn radius(mut self, pixels: u8) -> Self {
        self.radius = Some(pixels);
        self
    }

    pub const fn padding(mut self, horizontal: u8, vertical: u8) -> Self {
        self.padding = Some((horizontal, vertical));
        self
    }

    pub const fn hover_fill(mut self, color: Color) -> Self {
        self.hover_fill = Some(color);
        self
    }

    pub const fn pressed_fill(mut self, color: Color) -> Self {
        self.pressed_fill = Some(color);
        self
    }

    pub const fn hover_foreground(mut self, color: Color) -> Self {
        self.hover_foreground = Some(color);
        self
    }

    pub const fn pressed_foreground(mut self, color: Color) -> Self {
        self.pressed_foreground = Some(color);
        self
    }

    pub const fn hover_border(mut self, color: Color) -> Self {
        self.hover_border = Some(color);
        self
    }

    pub const fn pressed_border(mut self, color: Color) -> Self {
        self.pressed_border = Some(color);
        self
    }

    pub const fn disabled_colors(
        mut self,
        fill: Color,
        foreground: Color,
        border: Option<Color>,
    ) -> Self {
        self.disabled_fill = Some(fill);
        self.disabled_foreground = Some(foreground);
        self.disabled_border = border;
        self
    }

    /// Explicit border stroke thickness in logical pixels (`1..=6`).
    pub const fn border_width(mut self, pixels: u8) -> Self {
        self.border_width = Some(if pixels < 1 {
            1
        } else if pixels > 6 {
            6
        } else {
            pixels
        });
        self
    }

    /// Explicit drop-shadow softness (`Some(0)` disables default elevation shadow).
    pub const fn shadow(mut self, pixels: u8) -> Self {
        self.shadow = Some(if pixels > 32 { 32 } else { pixels });
        self
    }

    /// Override the drop-shadow RGBA tint color (defaults to adaptive translucent black).
    pub const fn shadow_color(mut self, color: Color) -> Self {
        self.shadow_color = Some(color);
        self
    }

    /// Override the drop-shadow `(dx, dy)` offset in logical pixels (`-32..=32`).
    pub const fn shadow_offset(mut self, dx: i8, dy: i8) -> Self {
        const fn clamp_offset(v: i8) -> i8 {
            if v < -32 {
                -32
            } else if v > 32 {
                32
            } else {
                v
            }
        }
        self.shadow_offset = Some((clamp_offset(dx), clamp_offset(dy)));
        self
    }

    /// Enable or suppress the 1px top specular highlight edge on buttons.
    pub const fn sheen(mut self, enabled: bool) -> Self {
        self.sheen = Some(enabled);
        self
    }

    /// Add a tactile 3D bottom lip (`0..=6` logical pixels) that compresses flush when pressed.
    pub const fn press_lip(mut self, pixels: u8) -> Self {
        self.lift_lip = Some(if pixels > 6 { 6 } else { pixels });
        self
    }
}

/// Customizable scrollbar track and thumb visual tokens for `ScrollArea` and `List`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollbarStyle {
    pub track: Option<Color>,
    pub thumb: Option<Color>,
    pub hover_thumb: Option<Color>,
    pub focused_thumb: Option<Color>,
    pub width: Option<u8>,
    pub radius: Option<u8>,
    pub min_thumb: Option<u8>,
    pub hidden: bool,
}

impl ScrollbarStyle {
    pub const fn new() -> Self {
        Self {
            track: None,
            thumb: None,
            hover_thumb: None,
            focused_thumb: None,
            width: None,
            radius: None,
            min_thumb: None,
            hidden: false,
        }
    }

    pub const fn track(mut self, color: Color) -> Self {
        self.track = Some(color);
        self
    }

    pub const fn thumb(mut self, color: Color) -> Self {
        self.thumb = Some(color);
        self
    }

    pub const fn hover_thumb(mut self, color: Color) -> Self {
        self.hover_thumb = Some(color);
        self
    }

    pub const fn focused_thumb(mut self, color: Color) -> Self {
        self.focused_thumb = Some(color);
        self
    }

    /// Thumb thickness in logical pixels (`2..=12`, default `6`).
    pub const fn width(mut self, pixels: u8) -> Self {
        self.width = Some(if pixels < 2 {
            2
        } else if pixels > 12 {
            12
        } else {
            pixels
        });
        self
    }

    pub const fn radius(mut self, pixels: u8) -> Self {
        self.radius = Some(pixels);
        self
    }

    pub const fn min_thumb(mut self, pixels: u8) -> Self {
        self.min_thumb = Some(if pixels < 8 { 8 } else { pixels });
        self
    }

    /// Hide the visual scrollbar track and thumb while keeping wheel/keyboard scrolling active.
    pub const fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }
}

/// Full visual customization for `Slider` and `RangeSlider` tracks and thumbs
/// (zero hardcoded dimensions, shapes, colors, or shadows).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SliderStyle {
    /// Track thickness in logical pixels (`2..=24`, default `4`).
    pub track_height: Option<u8>,
    /// Track corner radius in logical pixels (defaults to half of `track_height`; `0` is square).
    pub track_radius: Option<u8>,
    /// Inactive track background color (defaults to `border_subtle`).
    pub track_color: Option<Color>,
    /// Active filled track color (defaults to `accent`).
    pub fill_color: Option<Color>,
    /// Optional outline border around the track.
    pub track_border: Option<Color>,
    /// Track outline thickness in logical pixels (`1..=6`, default `1`).
    pub track_border_width: Option<u8>,
    /// Thumb `(width, height)` in logical pixels (`8..=48`, default `(18, 18)` circle;
    /// e.g. `(28, 18)` horizontal capsule, `(10, 24)` vertical fader bar).
    pub thumb_size: Option<(u8, u8)>,
    /// Thumb corner radius in logical pixels (defaults to `min(w, h) / 2`; `0` is sharp square).
    pub thumb_radius: Option<u8>,
    /// Solid thumb interior fill color (defaults to adaptive `surface`/`foreground`).
    pub thumb_fill: Option<Color>,
    /// Thumb border/ring color (defaults to active accent on solid thumbs).
    pub thumb_border: Option<Color>,
    /// Thumb border thickness in logical pixels (`0..=6`; `0` disables the border).
    pub thumb_border_width: Option<u8>,
    /// Thumb drop-shadow blur softness (`0` disables, `1..=32` logical pixels).
    pub thumb_shadow: Option<u8>,
    /// Optional custom thumb shadow RGBA tint.
    pub thumb_shadow_color: Option<Color>,
    /// Optional custom thumb shadow `(dx, dy)` offset in logical pixels (`-32..=32`).
    pub thumb_shadow_offset: Option<(i8, i8)>,
    /// Optional `(width_pct, height_pct)` swell while dragging or pressed (`0..=60`).
    /// Defaults to `(0, 0)` on solid thumbs and `(16, 28)` on `LiquidGlass` thumbs.
    pub press_swell: Option<(u8, u8)>,
    /// Optional number of evenly spaced scale tick marks along the track (`2..=25`).
    pub ticks: Option<u8>,
    /// Optional tick mark color (defaults to `border`).
    pub tick_color: Option<Color>,
    /// Show a floating current-value pill above the thumb while hovered, focused, or dragged.
    pub show_value_bubble: Option<bool>,
}

impl SliderStyle {
    pub const fn new() -> Self {
        Self {
            track_height: None,
            track_radius: None,
            track_color: None,
            fill_color: None,
            track_border: None,
            track_border_width: None,
            thumb_size: None,
            thumb_radius: None,
            thumb_fill: None,
            thumb_border: None,
            thumb_border_width: None,
            thumb_shadow: None,
            thumb_shadow_color: None,
            thumb_shadow_offset: None,
            press_swell: None,
            ticks: None,
            tick_color: None,
            show_value_bubble: None,
        }
    }

    /// Track thickness in logical pixels (`2..=24`, default `4`).
    pub const fn track_height(mut self, pixels: u8) -> Self {
        self.track_height = Some(if pixels < 2 {
            2
        } else if pixels > 24 {
            24
        } else {
            pixels
        });
        self
    }

    /// Track corner radius in logical pixels (`0` for crisp square ends).
    pub const fn track_radius(mut self, pixels: u8) -> Self {
        self.track_radius = Some(pixels);
        self
    }

    /// Inactive track background color.
    pub const fn track_color(mut self, color: Color) -> Self {
        self.track_color = Some(color);
        self
    }

    /// Active filled track color.
    pub const fn fill_color(mut self, color: Color) -> Self {
        self.fill_color = Some(color);
        self
    }

    /// Optional border color drawn around the track.
    pub const fn track_border(mut self, color: Color) -> Self {
        self.track_border = Some(color);
        self
    }

    /// Track border thickness in logical pixels (`1..=6`).
    pub const fn track_border_width(mut self, pixels: u8) -> Self {
        self.track_border_width = Some(if pixels < 1 {
            1
        } else if pixels > 6 {
            6
        } else {
            pixels
        });
        self
    }

    /// Thumb `(width, height)` in logical pixels (`8..=48`).
    pub const fn thumb_size(mut self, width: u8, height: u8) -> Self {
        const fn clamp_dim(v: u8) -> u8 {
            if v < 8 {
                8
            } else if v > 48 {
                48
            } else {
                v
            }
        }
        self.thumb_size = Some((clamp_dim(width), clamp_dim(height)));
        self
    }

    /// Thumb corner radius in logical pixels (`0` = square, `4..=8` = rounded, `24` = full pill/circle).
    pub const fn thumb_radius(mut self, pixels: u8) -> Self {
        self.thumb_radius = Some(pixels);
        self
    }

    /// Solid thumb interior fill color.
    pub const fn thumb_fill(mut self, color: Color) -> Self {
        self.thumb_fill = Some(color);
        self
    }

    /// Thumb border/ring color (works over solid, `BackdropBlur`, and `LiquidGlass` thumbs).
    pub const fn thumb_border(mut self, color: Color) -> Self {
        self.thumb_border = Some(color);
        self
    }

    /// Thumb border thickness (`0..=6`; `0` renders a borderless thumb).
    pub const fn thumb_border_width(mut self, pixels: u8) -> Self {
        self.thumb_border_width = Some(if pixels > 6 { 6 } else { pixels });
        self
    }

    /// Thumb drop-shadow softness (`0` disables shadow, `1..=32` logical pixels).
    pub const fn thumb_shadow(mut self, pixels: u8) -> Self {
        self.thumb_shadow = Some(if pixels > 32 { 32 } else { pixels });
        self
    }

    /// Custom thumb drop-shadow RGBA tint.
    pub const fn thumb_shadow_color(mut self, color: Color) -> Self {
        self.thumb_shadow_color = Some(color);
        self
    }

    /// Custom thumb drop-shadow `(dx, dy)` offset (`-32..=32`).
    pub const fn thumb_shadow_offset(mut self, dx: i8, dy: i8) -> Self {
        const fn clamp_off(v: i8) -> i8 {
            if v < -32 {
                -32
            } else if v > 32 {
                32
            } else {
                v
            }
        }
        self.thumb_shadow_offset = Some((clamp_off(dx), clamp_off(dy)));
        self
    }

    /// Configure thumb `(width_pct, height_pct)` swell while pressed or dragging (`0..=60`).
    /// Pass `(0, 0)` to keep the thumb size completely fixed while dragging.
    pub const fn press_swell(mut self, width_pct: u8, height_pct: u8) -> Self {
        self.press_swell = Some((
            if width_pct > 60 { 60 } else { width_pct },
            if height_pct > 60 { 60 } else { height_pct },
        ));
        self
    }

    /// Show evenly spaced tick marks beneath the slider track (`2..=25`). Values `< 2` disable ticks.
    pub const fn ticks(mut self, count: u8) -> Self {
        self.ticks = if count < 2 {
            None
        } else if count > 25 {
            Some(25)
        } else {
            Some(count)
        };
        self
    }

    /// Override tick mark color (defaults to theme `border`).
    pub const fn tick_color(mut self, color: Color) -> Self {
        self.tick_color = Some(color);
        self
    }

    /// Show a floating value pill above the thumb when hovered, focused, or dragged.
    pub const fn show_value_bubble(mut self, show: bool) -> Self {
        self.show_value_bubble = Some(show);
        self
    }
}

/// Complete visual customization for `CircularSlider` (rotary dial or 360-degree ring slider).
/// Every part (diameter, arc thickness, start/sweep angles, colors, center dial cap, radial ticks,
/// thumb diameter/border/shadow, and press swell) is independently editable with `0 B` overhead
/// when omitted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CircularSliderStyle {
    /// Outer arc diameter in logical pixels (`48..=240`, default `104`).
    pub diameter: Option<u16>,
    /// Arc stroke thickness in logical pixels (`2..=24`, default `10`).
    pub track_thickness: Option<u8>,
    /// Start angle in screen degrees (`0` = 3 o'clock, `90` = 6 o'clock, `135` = bottom-left,
    /// `270` = 12 o'clock; default `135`).
    pub start_angle: Option<i16>,
    /// Clockwise sweep angle in degrees (`30..=360`; default `270` for rotary dial, `360` for ring).
    pub sweep_angle: Option<u16>,
    /// Inactive background arc color.
    pub track_color: Option<Color>,
    /// Active filled arc color.
    pub fill_color: Option<Color>,
    /// Inner circular dial cap fill (`Color::TRANSPARENT` for an open hollow ring).
    pub center_fill: Option<Color>,
    /// Optional border color around the inner circular dial cap.
    pub center_border: Option<Color>,
    /// Inner dial cap border thickness (`0..=6`, default `1` when `center_border` is set).
    pub center_border_width: Option<u8>,
    /// Inner dial cap drop-shadow blur softness (`0..=32`).
    pub center_shadow: Option<u8>,
    /// Number of subtle radial tick marks around the perimeter (`0` disables, `2..=36`).
    pub ticks: Option<u8>,
    /// Color of the radial tick marks.
    pub tick_color: Option<Color>,
    /// Whether to draw the movable circular thumb along the arc (default `true`).
    pub show_thumb: Option<bool>,
    /// Movable circular thumb diameter in logical pixels (`8..=40`, default `18`).
    pub thumb_size: Option<u8>,
    /// Solid thumb interior fill color.
    pub thumb_fill: Option<Color>,
    /// Thumb border/ring color.
    pub thumb_border: Option<Color>,
    /// Thumb border thickness (`0..=6`; `0` renders a borderless thumb).
    pub thumb_border_width: Option<u8>,
    /// Thumb drop-shadow blur softness (`0` disables, `1..=32`).
    pub thumb_shadow: Option<u8>,
    /// Custom thumb drop-shadow RGBA tint.
    pub thumb_shadow_color: Option<Color>,
    /// Custom thumb drop-shadow `(dx, dy)` offset (`-32..=32`).
    pub thumb_shadow_offset: Option<(i8, i8)>,
    /// Thumb swell percentage while pressed/dragging (`0..=60`; default `0` solid, `24` LiquidGlass).
    pub press_swell: Option<u8>,
    /// Whether to render the centered numeric value readout inside the dial (default `true`).
    pub show_value: Option<bool>,
    /// Whether to render the centered caption label below the dial (default `true`).
    pub show_label: Option<bool>,
}

impl CircularSliderStyle {
    pub const fn new() -> Self {
        Self {
            diameter: None,
            track_thickness: None,
            start_angle: None,
            sweep_angle: None,
            track_color: None,
            fill_color: None,
            center_fill: None,
            center_border: None,
            center_border_width: None,
            center_shadow: None,
            ticks: None,
            tick_color: None,
            show_thumb: None,
            thumb_size: None,
            thumb_fill: None,
            thumb_border: None,
            thumb_border_width: None,
            thumb_shadow: None,
            thumb_shadow_color: None,
            thumb_shadow_offset: None,
            press_swell: None,
            show_value: None,
            show_label: None,
        }
    }

    pub const fn diameter(mut self, pixels: u16) -> Self {
        self.diameter = Some(if pixels < 48 {
            48
        } else if pixels > 240 {
            240
        } else {
            pixels
        });
        self
    }

    pub const fn track_thickness(mut self, pixels: u8) -> Self {
        self.track_thickness = Some(if pixels < 2 {
            2
        } else if pixels > 24 {
            24
        } else {
            pixels
        });
        self
    }

    pub const fn arc_angles(mut self, start_deg: i16, sweep_deg: u16) -> Self {
        self.start_angle = Some(start_deg.rem_euclid(360));
        self.sweep_angle = Some(if sweep_deg < 30 {
            30
        } else if sweep_deg > 360 {
            360
        } else {
            sweep_deg
        });
        self
    }

    pub const fn track_color(mut self, color: Color) -> Self {
        self.track_color = Some(color);
        self
    }

    pub const fn fill_color(mut self, color: Color) -> Self {
        self.fill_color = Some(color);
        self
    }

    pub const fn center_fill(mut self, color: Color) -> Self {
        self.center_fill = Some(color);
        self
    }

    pub const fn center_border(mut self, color: Color) -> Self {
        self.center_border = Some(color);
        self
    }

    pub const fn center_border_width(mut self, pixels: u8) -> Self {
        self.center_border_width = Some(if pixels > 6 { 6 } else { pixels });
        self
    }

    pub const fn center_shadow(mut self, pixels: u8) -> Self {
        self.center_shadow = Some(if pixels > 32 { 32 } else { pixels });
        self
    }

    pub const fn ticks(mut self, count: u8) -> Self {
        self.ticks = Some(if count > 36 { 36 } else { count });
        self
    }

    pub const fn tick_color(mut self, color: Color) -> Self {
        self.tick_color = Some(color);
        self
    }

    pub const fn show_thumb(mut self, show: bool) -> Self {
        self.show_thumb = Some(show);
        self
    }

    pub const fn thumb_size(mut self, pixels: u8) -> Self {
        self.thumb_size = Some(if pixels < 8 {
            8
        } else if pixels > 40 {
            40
        } else {
            pixels
        });
        self
    }

    pub const fn thumb_fill(mut self, color: Color) -> Self {
        self.thumb_fill = Some(color);
        self
    }

    pub const fn thumb_border(mut self, color: Color) -> Self {
        self.thumb_border = Some(color);
        self
    }

    pub const fn thumb_border_width(mut self, pixels: u8) -> Self {
        self.thumb_border_width = Some(if pixels > 6 { 6 } else { pixels });
        self
    }

    pub const fn thumb_shadow(mut self, pixels: u8) -> Self {
        self.thumb_shadow = Some(if pixels > 32 { 32 } else { pixels });
        self
    }

    pub const fn thumb_shadow_color(mut self, color: Color) -> Self {
        self.thumb_shadow_color = Some(color);
        self
    }

    pub const fn thumb_shadow_offset(mut self, dx: i8, dy: i8) -> Self {
        const fn clamp_off(v: i8) -> i8 {
            if v < -32 {
                -32
            } else if v > 32 {
                32
            } else {
                v
            }
        }
        self.thumb_shadow_offset = Some((clamp_off(dx), clamp_off(dy)));
        self
    }

    pub const fn press_swell(mut self, pct: u8) -> Self {
        self.press_swell = Some(if pct > 60 { 60 } else { pct });
        self
    }

    pub const fn show_value(mut self, show: bool) -> Self {
        self.show_value = Some(show);
        self
    }

    pub const fn show_label(mut self, show: bool) -> Self {
        self.show_label = Some(show);
        self
    }
}
