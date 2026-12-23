use super::{ButtonStyle, ButtonVariant, Color, Theme};

/// Local surface overrides for a `Card`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardStyle {
    pub fill: Option<Color>,
    pub border: Option<Color>,
    pub border_width: Option<u8>,
    pub radius: Option<u8>,
    pub padding: Option<u8>,
    pub elevation: Option<u8>,
    pub shadow_color: Option<Color>,
    pub shadow_offset: Option<(i8, i8)>,
}

impl CardStyle {
    pub const fn new() -> Self {
        Self {
            fill: None,
            border: None,
            border_width: None,
            radius: None,
            padding: None,
            elevation: None,
            shadow_color: None,
            shadow_offset: None,
        }
    }

    pub const fn fill(mut self, color: Color) -> Self {
        self.fill = Some(color);
        self
    }

    pub const fn border(mut self, color: Color) -> Self {
        self.border = Some(color);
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

    pub const fn radius(mut self, pixels: u8) -> Self {
        self.radius = Some(pixels);
        self
    }

    pub const fn padding(mut self, pixels: u8) -> Self {
        self.padding = Some(pixels);
        self
    }

    pub const fn elevation(mut self, pixels: u8) -> Self {
        self.elevation = Some(pixels);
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
}

/// Semantic visual treatment for status badges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

impl BadgeVariant {
    pub(crate) fn resolve(self, theme: Theme) -> (Color, Color, Option<Color>) {
        let c = theme.colors;
        let light_surface = c.surface.luminance() > 0.4;
        match self {
            Self::Neutral => (c.secondary, c.foreground, None),
            Self::Accent => (c.accent, c.on_accent, None),
            Self::Success => {
                if light_surface {
                    (
                        c.surface.mix(c.success, 24),
                        c.success,
                        Some(c.surface.mix(c.success, 72)),
                    )
                } else {
                    (
                        c.surface.mix(c.success, 44),
                        c.success,
                        Some(c.surface.mix(c.success, 96)),
                    )
                }
            }
            Self::Warning => {
                if light_surface {
                    (
                        c.surface.mix(c.warning, 24),
                        c.warning,
                        Some(c.surface.mix(c.warning, 72)),
                    )
                } else {
                    (
                        c.surface.mix(c.warning, 44),
                        c.warning,
                        Some(c.surface.mix(c.warning, 96)),
                    )
                }
            }
            Self::Danger => {
                if light_surface {
                    (
                        c.surface.mix(c.danger, 22),
                        c.danger,
                        Some(c.surface.mix(c.danger, 70)),
                    )
                } else {
                    (
                        c.surface.mix(c.danger, 50),
                        c.danger.mix(c.foreground, 145),
                        Some(c.surface.mix(c.danger, 105)),
                    )
                }
            }
        }
    }
}

/// Reusable visual surface overrides shared across cards, buttons, inputs,
/// navigation items, data grids, and hex views without per-widget FX bloat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SurfaceStyle {
    pub fill: Option<Color>,
    pub border: Option<Color>,
    pub border_width: Option<u8>,
    pub focus: Option<Color>,
    pub hover_fill: Option<Color>,
    pub pressed_fill: Option<Color>,
    pub radius: Option<u8>,
    pub elevation: Option<u8>,
    pub shadow_color: Option<Color>,
    pub shadow_offset: Option<(i8, i8)>,
}

impl SurfaceStyle {
    pub const fn new() -> Self {
        Self {
            fill: None,
            border: None,
            border_width: None,
            focus: None,
            hover_fill: None,
            pressed_fill: None,
            radius: None,
            elevation: None,
            shadow_color: None,
            shadow_offset: None,
        }
    }

    pub const fn fill(mut self, color: Color) -> Self {
        self.fill = Some(color);
        self
    }

    pub const fn border(mut self, color: Color) -> Self {
        self.border = Some(color);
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

    pub const fn focus(mut self, color: Color) -> Self {
        self.focus = Some(color);
        self
    }

    pub const fn state_fills(mut self, hover: Color, pressed: Color) -> Self {
        self.hover_fill = Some(hover);
        self.pressed_fill = Some(pressed);
        self
    }

    pub const fn radius(mut self, radius: u8) -> Self {
        self.radius = Some(radius);
        self
    }

    pub const fn elevation(mut self, pixels: u8) -> Self {
        self.elevation = Some(if pixels > 32 { 32 } else { pixels });
        self
    }

    pub const fn shadow_color(mut self, color: Color) -> Self {
        self.shadow_color = Some(color);
        self
    }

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
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Interaction {
    pub focused: bool,
    pub hovered: bool,
    pub pressed: bool,
}

pub fn interaction_fill(base: Color, foreground: Color, state: Interaction) -> Color {
    let amount = if state.pressed {
        22
    } else if state.hovered {
        10
    } else {
        0
    };
    let mix = |base: u8, ink: u8| {
        ((u16::from(base) * (100 - amount) + u16::from(ink) * amount + 50) / 100) as u8
    };
    Color(
        mix(base.0, foreground.0),
        mix(base.1, foreground.1),
        mix(base.2, foreground.2),
        base.3,
    )
}

pub struct ButtonPaint {
    pub fill: Color,
    pub foreground: Color,
    pub border: Option<Color>,
    pub border_width: u8,
    pub focus: Color,
    pub radius: u8,
    pub shadow: Option<u8>,
    pub shadow_color: Option<Color>,
    pub shadow_offset: Option<(i8, i8)>,
    pub sheen: Option<bool>,
    pub lift_lip: u8,
}

impl ButtonStyle {
    pub(crate) fn resolve(
        self,
        theme: Theme,
        variant: ButtonVariant,
        disabled: bool,
        state: Interaction,
    ) -> ButtonPaint {
        let colors = theme.colors;
        let (base_fill, base_fg, base_border) = match variant {
            ButtonVariant::Primary => (colors.primary, colors.on_primary, None),
            ButtonVariant::Secondary => (
                colors.secondary,
                colors.foreground,
                Some(colors.border_subtle),
            ),
            ButtonVariant::Outline => (colors.surface, colors.foreground, Some(colors.border)),
            ButtonVariant::Ghost => (Color(0, 0, 0, 0), colors.foreground, None),
            ButtonVariant::Destructive => (colors.danger, colors.on_danger, None),
        };
        let base_foreground = self.foreground.unwrap_or(base_fg);
        let fill = self.fill.unwrap_or(base_fill);
        let resolved_fill = if disabled {
            if let Some(df) = self.disabled_fill {
                df
            } else if variant == ButtonVariant::Ghost && self.fill.is_none() {
                Color(0, 0, 0, 0)
            } else {
                colors.secondary
            }
        } else if state.pressed
            && let Some(pf) = self.pressed_fill
        {
            pf
        } else if state.hovered
            && let Some(hf) = self.hover_fill
        {
            hf
        } else if variant == ButtonVariant::Ghost && self.fill.is_none() {
            if state.pressed {
                interaction_fill(
                    colors.secondary,
                    base_foreground,
                    Interaction {
                        hovered: false,
                        pressed: true,
                        focused: state.focused,
                    },
                )
            } else if state.hovered {
                colors.secondary
            } else {
                Color(0, 0, 0, 0)
            }
        } else {
            let active = interaction_fill(fill, base_foreground, state);
            // Keep stock destructive / primary ink legible when the rest pair
            // has little contrast headroom. Explicit palettes retain control.
            if (state.hovered || state.pressed)
                && self.fill.is_none()
                && self.foreground.is_none()
                && matches!(variant, ButtonVariant::Primary | ButtonVariant::Destructive)
                && active.contrast_ratio(base_foreground) < 4.5
            {
                let away = if base_foreground.luminance() > fill.luminance() {
                    Color::rgb(0, 0, 0)
                } else {
                    Color::rgb(255, 255, 255)
                };
                interaction_fill(fill, away, state)
            } else {
                active
            }
        };
        let resolved_foreground = if disabled {
            self.disabled_foreground.unwrap_or(colors.muted)
        } else if state.pressed {
            self.pressed_foreground.unwrap_or(base_foreground)
        } else if state.hovered {
            self.hover_foreground.unwrap_or(base_foreground)
        } else {
            base_foreground
        };
        let resolved_border = if disabled {
            self.disabled_border.or(self.border).or(base_border)
        } else if state.pressed {
            self.pressed_border.or(self.border).or(base_border)
        } else if state.hovered {
            self.hover_border.or(self.border).or(base_border)
        } else {
            self.border.or(base_border)
        };
        ButtonPaint {
            fill: resolved_fill,
            foreground: resolved_foreground,
            border: resolved_border,
            border_width: self.border_width.unwrap_or(1).clamp(1, 6),
            focus: self.focus.unwrap_or(colors.focus),
            radius: self.radius.unwrap_or(theme.button_radius),
            shadow: self.shadow,
            shadow_color: self.shadow_color,
            shadow_offset: self.shadow_offset,
            sheen: self.sheen,
            lift_lip: self.lift_lip.unwrap_or(0).min(6),
        }
    }
}

/// Zero-overhead curated neutral and semantic color scales (`const Color`, `0 B` runtime RAM)
/// for rapid theme customization and consistent surface/ink contrast hierarchies.
pub mod palette {
    use crate::Color;

    pub const ZINC_50: Color = Color::rgb(250, 250, 250);
    pub const ZINC_100: Color = Color::rgb(244, 244, 245);
    pub const ZINC_200: Color = Color::rgb(228, 228, 231);
    pub const ZINC_300: Color = Color::rgb(212, 212, 216);
    pub const ZINC_400: Color = Color::rgb(161, 161, 170);
    pub const ZINC_500: Color = Color::rgb(113, 113, 122);
    pub const ZINC_600: Color = Color::rgb(82, 82, 91);
    pub const ZINC_700: Color = Color::rgb(63, 63, 70);
    pub const ZINC_800: Color = Color::rgb(39, 39, 42);
    pub const ZINC_900: Color = Color::rgb(24, 24, 27);
    pub const ZINC_950: Color = Color::rgb(9, 9, 11);

    pub const SLATE_50: Color = Color::rgb(248, 250, 252);
    pub const SLATE_100: Color = Color::rgb(241, 245, 249);
    pub const SLATE_200: Color = Color::rgb(226, 232, 240);
    pub const SLATE_300: Color = Color::rgb(203, 213, 225);
    pub const SLATE_400: Color = Color::rgb(148, 163, 184);
    pub const SLATE_500: Color = Color::rgb(100, 116, 139);
    pub const SLATE_600: Color = Color::rgb(71, 85, 105);
    pub const SLATE_700: Color = Color::rgb(51, 65, 85);
    pub const SLATE_800: Color = Color::rgb(30, 41, 59);
    pub const SLATE_900: Color = Color::rgb(15, 23, 42);
    pub const SLATE_950: Color = Color::rgb(2, 6, 23);

    pub const BLUE_50: Color = Color::rgb(239, 246, 255);
    pub const BLUE_100: Color = Color::rgb(219, 234, 254);
    pub const BLUE_200: Color = Color::rgb(191, 219, 254);
    pub const BLUE_300: Color = Color::rgb(147, 197, 253);
    pub const BLUE_400: Color = Color::rgb(96, 165, 250);
    pub const BLUE_500: Color = Color::rgb(59, 130, 246);
    pub const BLUE_600: Color = Color::rgb(37, 99, 235);
    pub const BLUE_700: Color = Color::rgb(29, 78, 216);
    pub const BLUE_800: Color = Color::rgb(30, 64, 175);
    pub const BLUE_900: Color = Color::rgb(30, 58, 138);
    pub const BLUE_950: Color = Color::rgb(23, 37, 84);

    pub const INDIGO_50: Color = Color::rgb(238, 242, 255);
    pub const INDIGO_100: Color = Color::rgb(224, 231, 255);
    pub const INDIGO_400: Color = Color::rgb(129, 140, 248);
    pub const INDIGO_500: Color = Color::rgb(99, 102, 241);
    pub const INDIGO_600: Color = Color::rgb(79, 70, 229);
    pub const INDIGO_700: Color = Color::rgb(67, 56, 202);
    pub const INDIGO_900: Color = Color::rgb(49, 46, 129);

    pub const EMERALD_50: Color = Color::rgb(236, 253, 245);
    pub const EMERALD_100: Color = Color::rgb(209, 250, 229);
    pub const EMERALD_400: Color = Color::rgb(52, 211, 153);
    pub const EMERALD_500: Color = Color::rgb(16, 185, 129);
    pub const EMERALD_600: Color = Color::rgb(5, 150, 105);
    pub const EMERALD_700: Color = Color::rgb(4, 120, 87);
    pub const EMERALD_900: Color = Color::rgb(6, 78, 59);

    pub const AMBER_50: Color = Color::rgb(255, 251, 235);
    pub const AMBER_100: Color = Color::rgb(254, 243, 199);
    pub const AMBER_400: Color = Color::rgb(251, 191, 36);
    pub const AMBER_500: Color = Color::rgb(245, 158, 11);
    pub const AMBER_600: Color = Color::rgb(217, 119, 6);
    pub const AMBER_700: Color = Color::rgb(180, 83, 9);
    pub const AMBER_900: Color = Color::rgb(120, 53, 15);

    pub const ROSE_50: Color = Color::rgb(255, 241, 242);
    pub const ROSE_100: Color = Color::rgb(255, 228, 230);
    pub const ROSE_400: Color = Color::rgb(251, 113, 133);
    pub const ROSE_500: Color = Color::rgb(244, 63, 94);
    pub const ROSE_600: Color = Color::rgb(225, 29, 72);
    pub const ROSE_700: Color = Color::rgb(190, 18, 60);
    pub const ROSE_900: Color = Color::rgb(136, 19, 55);

    pub const RED_50: Color = Color::rgb(254, 242, 242);
    pub const RED_100: Color = Color::rgb(254, 226, 226);
    pub const RED_400: Color = Color::rgb(248, 113, 113);
    pub const RED_500: Color = Color::rgb(239, 68, 68);
    pub const RED_600: Color = Color::rgb(220, 38, 38);
    pub const RED_700: Color = Color::rgb(185, 28, 28);
    pub const RED_900: Color = Color::rgb(127, 29, 29);

    pub const CYAN_50: Color = Color::rgb(236, 254, 255);
    pub const CYAN_100: Color = Color::rgb(207, 250, 254);
    pub const CYAN_400: Color = Color::rgb(34, 211, 238);
    pub const CYAN_500: Color = Color::rgb(6, 182, 212);
    pub const CYAN_600: Color = Color::rgb(8, 145, 178);
    pub const CYAN_700: Color = Color::rgb(14, 116, 144);
    pub const CYAN_900: Color = Color::rgb(22, 78, 99);

    pub const VIOLET_50: Color = Color::rgb(245, 243, 255);
    pub const VIOLET_100: Color = Color::rgb(237, 233, 254);
    pub const VIOLET_400: Color = Color::rgb(167, 139, 250);
    pub const VIOLET_500: Color = Color::rgb(139, 92, 246);
    pub const VIOLET_600: Color = Color::rgb(124, 58, 237);
    pub const VIOLET_700: Color = Color::rgb(109, 40, 217);
    pub const VIOLET_900: Color = Color::rgb(76, 29, 149);
}
