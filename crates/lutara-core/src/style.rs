//! Typed design tokens, semantic themes, variants, and local component overrides.
//!
//! Style precedence is deterministic:
//! 1. Framework defaults (`Theme::light()`, `Theme::dark()`)
//! 2. Application root theme (`Column::theme(...)`)
//! 3. Scoped subtree theme (`Column::theme(...)` / `Row::theme(...)`)
//! 4. Component variant (`ButtonVariant`, `BadgeVariant`, `LabelTone`) and size (`ButtonSize`)
//! 5. Local override (`ButtonStyle`, `CardStyle`, per-control accent/color builders)
//! 6. Interaction state (`hovered`, `pressed`, `focused`)
//! 7. Disabled and reduced-motion accessibility constraints
use crate::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Explicit single-line text size and color.
pub struct TextStyle {
    pub size: u8,
    pub color: Color,
}

impl TextStyle {
    pub const fn new(size: u8, color: Color) -> Self {
        Self { size, color }
    }

    pub(crate) fn line_height(self) -> i32 {
        i32::from(self.size.max(1)) + 8
    }
}

/// Semantic color tokens for canvas, surfaces, ink, borders, focus, and status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub background: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub foreground: Color,
    pub primary: Color,
    pub on_primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub muted: Color,
    pub border: Color,
    pub border_subtle: Color,
    pub focus: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub on_danger: Color,
}

impl Palette {
    /// Ink for accent text, even when the accent is intended for solid fills.
    pub fn accent_ink(self) -> Color {
        if self.accent.contrast_ratio(self.surface) >= 4.5
            && self.accent.contrast_ratio(self.surface_elevated) >= 4.5
        {
            self.accent
        } else {
            self.foreground
        }
    }
    /// A slight recess distinguishes editable values from the panel.
    pub fn input_surface(self) -> Color {
        self.surface.mix(self.background, 116)
    }
    pub fn selected_surface(self) -> Color {
        self.surface.mix(self.accent, 27)
    }
}

/// Semantic font sizes in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Typography {
    pub heading: u8,
    pub subheading: u8,
    pub body: u8,
    pub small: u8,
}

/// Spacing rhythm in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spacing {
    pub gap: u8,
    pub section: u8,
    pub button_x: u8,
    pub button_y: u8,
    pub card_padding: Option<u8>,
}

/// Coherent design-token set inherited through the layout tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub colors: Palette,
    pub typography: Typography,
    pub spacing: Spacing,
    pub button_radius: u8,
    pub card_radius: u8,
    pub overlay_radius: u8,
}

impl Theme {
    /// Independently crafted light palette with clear canvas-to-surface elevation.
    pub const fn light() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(245, 246, 248),
                surface: Color::rgb(255, 255, 255),
                surface_elevated: Color::rgb(255, 255, 255),
                foreground: Color::rgb(18, 22, 28),
                primary: Color::rgb(24, 28, 36),
                on_primary: Color::rgb(250, 251, 252),
                secondary: Color::rgb(235, 238, 243),
                accent: Color::rgb(58, 70, 184),
                on_accent: Color::rgb(255, 255, 255),
                muted: Color::rgb(82, 91, 104),
                border: Color::rgb(130, 139, 152),
                border_subtle: Color::rgb(222, 226, 232),
                focus: Color::rgb(58, 79, 212),
                success: Color::rgb(17, 114, 53),
                warning: Color::rgb(161, 72, 8),
                danger: Color::rgb(185, 28, 28),
                on_danger: Color::rgb(255, 255, 255),
            },
            typography: Typography {
                heading: 28,
                subheading: 20,
                body: 16,
                small: 13,
            },
            spacing: Spacing {
                gap: 8,
                section: 16,
                button_x: 16,
                button_y: 9,
                card_padding: None,
            },
            button_radius: 9,
            card_radius: 12,
            overlay_radius: 14,
        }
    }

    /// Independently crafted dark palette with stepped surface luminance.
    pub const fn dark() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(17, 18, 22),
                surface: Color::rgb(26, 28, 34),
                surface_elevated: Color::rgb(36, 39, 47),
                foreground: Color::rgb(241, 244, 249),
                primary: Color::rgb(238, 242, 248),
                on_primary: Color::rgb(17, 18, 22),
                secondary: Color::rgb(38, 43, 54),
                accent: Color::rgb(157, 175, 255),
                on_accent: Color::rgb(17, 18, 22),
                muted: Color::rgb(154, 163, 178),
                border: Color::rgb(113, 121, 137),
                border_subtle: Color::rgb(54, 57, 67),
                focus: Color::rgb(168, 191, 255),
                success: Color::rgb(74, 222, 128),
                warning: Color::rgb(251, 191, 36),
                danger: Color::rgb(220, 38, 38),
                on_danger: Color::rgb(255, 255, 255),
            },
            ..Self::light()
        }
    }

    /// Tighter typography and spacing for dense panels. Keeps palette and radii.
    pub const fn compact(mut self) -> Self {
        self.typography = Typography {
            heading: 24,
            subheading: 18,
            body: 14,
            small: 12,
        };
        self.spacing = Spacing {
            gap: 6,
            section: 12,
            button_x: 12,
            button_y: 5,
            card_padding: Some(12),
        };
        self
    }

    /// Supply a contrasting foreground for the primary and accent tokens together.
    pub const fn accent(mut self, fill: Color, foreground: Color) -> Self {
        self.colors.primary = fill;
        self.colors.on_primary = foreground;
        self.colors.accent = fill;
        self.colors.on_accent = foreground;
        self
    }

    /// Customize canvas, card/control surface, and floating elevated surface colors.
    pub const fn surfaces(mut self, background: Color, surface: Color, elevated: Color) -> Self {
        self.colors.background = background;
        self.colors.surface = surface;
        self.colors.surface_elevated = elevated;
        self
    }

    /// Customize primary and muted ink colors.
    pub const fn ink(mut self, foreground: Color, muted: Color) -> Self {
        self.colors.foreground = foreground;
        self.colors.muted = muted;
        self
    }

    /// Customize active border, subtle structural border, and keyboard focus ring colors.
    pub const fn borders(mut self, border: Color, subtle: Color, focus: Color) -> Self {
        self.colors.border = border;
        self.colors.border_subtle = subtle;
        self.colors.focus = focus;
        self
    }

    /// Customize semantic status tokens.
    pub const fn status(
        mut self,
        success: Color,
        warning: Color,
        danger: Color,
        on_danger: Color,
    ) -> Self {
        self.colors.success = success;
        self.colors.warning = warning;
        self.colors.danger = danger;
        self.colors.on_danger = on_danger;
        self
    }

    /// Customize the radius hierarchy across buttons/inputs, cards, and overlays.
    pub const fn radii(mut self, button: u8, card: u8, overlay: u8) -> Self {
        self.button_radius = button;
        self.card_radius = card;
        self.overlay_radius = overlay;
        self
    }

    /// Replace the full semantic palette.
    pub const fn with_palette(mut self, colors: Palette) -> Self {
        self.colors = colors;
        self
    }

    /// Replace the typography scale.
    pub const fn with_typography(mut self, typography: Typography) -> Self {
        self.typography = typography;
        self
    }

    /// Replace the spacing scale.
    pub const fn with_spacing(mut self, spacing: Spacing) -> Self {
        self.spacing = spacing;
        self
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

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

/// Local overrides for a themed button. Interaction treatment is applied to
/// the resulting base colors. Disabled colors take precedence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonStyle {
    pub fill: Option<Color>,
    pub foreground: Option<Color>,
    pub border: Option<Color>,
    pub focus: Option<Color>,
    pub radius: Option<u8>,
    pub padding: Option<(u8, u8)>,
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
        }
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
}

/// Local surface overrides for a `Card`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardStyle {
    pub fill: Option<Color>,
    pub border: Option<Color>,
    pub radius: Option<u8>,
    pub padding: Option<u8>,
    pub elevation: Option<u8>,
}

impl CardStyle {
    pub const fn new() -> Self {
        Self {
            fill: None,
            border: None,
            radius: None,
            padding: None,
            elevation: None,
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
    pub focus: Option<Color>,
    pub hover_fill: Option<Color>,
    pub pressed_fill: Option<Color>,
    pub radius: Option<u8>,
    pub elevation: Option<u8>,
}

impl SurfaceStyle {
    pub const fn new() -> Self {
        Self {
            fill: None,
            border: None,
            focus: None,
            hover_fill: None,
            pressed_fill: None,
            radius: None,
            elevation: None,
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
    pub focus: Color,
    pub radius: u8,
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
        let foreground = self.foreground.unwrap_or(base_fg);
        let fill = self.fill.unwrap_or(base_fill);
        let resolved_fill = if disabled {
            if variant == ButtonVariant::Ghost && self.fill.is_none() {
                Color(0, 0, 0, 0)
            } else {
                colors.secondary
            }
        } else if variant == ButtonVariant::Ghost && self.fill.is_none() {
            if state.pressed {
                interaction_fill(
                    colors.secondary,
                    foreground,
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
            interaction_fill(fill, foreground, state)
        };
        ButtonPaint {
            fill: resolved_fill,
            foreground: if disabled { colors.muted } else { foreground },
            border: self.border.or(base_border),
            focus: self.focus.unwrap_or(colors.focus),
            radius: self.radius.unwrap_or(theme.button_radius),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_variant_and_local_overrides_have_explicit_precedence() {
        let accent = Color::rgb(10, 20, 30);
        let theme = Theme::dark().accent(accent, Color::rgb(240, 245, 255));
        let primary = ButtonStyle::default().resolve(
            theme,
            ButtonVariant::Primary,
            false,
            Interaction::default(),
        );
        assert_eq!(
            (primary.fill, primary.foreground),
            (accent, theme.colors.on_primary)
        );
        let custom = ButtonStyle {
            fill: Some(Color::rgb(60, 75, 90)),
            foreground: Some(Color::rgb(250, 250, 250)),
            focus: Some(accent),
            radius: Some(14),
            ..ButtonStyle::default()
        };
        let paint = |disabled, hovered, pressed| {
            custom.resolve(
                theme,
                ButtonVariant::Outline,
                disabled,
                Interaction {
                    focused: true,
                    hovered,
                    pressed,
                },
            )
        };
        assert_eq!(paint(false, false, false).fill, custom.fill.unwrap());
        assert_eq!(paint(false, true, false).fill, Color::rgb(79, 93, 106));
        assert_eq!(paint(false, true, true).fill, Color::rgb(102, 114, 125));
        let disabled = paint(true, true, true);
        assert_eq!(
            (disabled.fill, disabled.foreground),
            (theme.colors.secondary, theme.colors.muted)
        );
        assert_eq!(
            (disabled.border, disabled.focus, disabled.radius),
            (Some(theme.colors.border), accent, 14)
        );
    }

    #[test]
    fn ghost_and_destructive_variants_follow_interaction_and_disabled_rules() {
        let theme = Theme::light();
        let idle = ButtonStyle::default().resolve(
            theme,
            ButtonVariant::Ghost,
            false,
            Interaction::default(),
        );
        assert_eq!(idle.fill.3, 0);
        let hovered = ButtonStyle::default().resolve(
            theme,
            ButtonVariant::Ghost,
            false,
            Interaction {
                hovered: true,
                ..Interaction::default()
            },
        );
        assert_eq!(hovered.fill, theme.colors.secondary);
        let danger = ButtonStyle::default().resolve(
            theme,
            ButtonVariant::Destructive,
            false,
            Interaction::default(),
        );
        assert_eq!(
            (danger.fill, danger.foreground),
            (theme.colors.danger, theme.colors.on_danger)
        );
    }

    #[test]
    fn default_light_and_dark_themes_meet_wcag_aa_contrast() {
        for (name, theme) in [("light", Theme::light()), ("dark", Theme::dark())] {
            let c = theme.colors;
            for (pair, a, b, min) in [
                ("fg/bg", c.foreground, c.background, 4.5),
                ("fg/surface", c.foreground, c.surface, 4.5),
                ("fg/elevated", c.foreground, c.surface_elevated, 4.5),
                ("fg/secondary", c.foreground, c.secondary, 4.5),
                ("muted/bg", c.muted, c.background, 4.5),
                ("muted/surface", c.muted, c.surface, 4.5),
                ("muted/elevated", c.muted, c.surface_elevated, 4.5),
                ("muted/secondary", c.muted, c.secondary, 4.5),
                ("on_primary/primary", c.on_primary, c.primary, 4.5),
                ("on_accent/accent", c.on_accent, c.accent, 4.5),
                ("on_danger/danger", c.on_danger, c.danger, 4.5),
                ("border/bg", c.border, c.background, 3.0),
                ("border/surface", c.border, c.surface, 3.0),
                ("focus/bg", c.focus, c.background, 3.0),
                ("focus/surface", c.focus, c.surface, 3.0),
                ("accent/surface", c.accent_ink(), c.surface, 4.5),
                ("label/input", c.muted, c.input_surface(), 4.5),
                ("selected", c.foreground, c.selected_surface(), 4.5),
                ("success/surface", c.success, c.surface, 3.0),
                ("warning/surface", c.warning, c.surface, 3.0),
                ("danger/surface", c.danger, c.surface, 3.0),
            ] {
                let ratio = a.contrast_ratio(b);
                assert!(
                    ratio >= min,
                    "{name} {pair} contrast {ratio:.2}:1 below {min:.1}:1"
                );
            }
            for variant in [
                BadgeVariant::Neutral,
                BadgeVariant::Accent,
                BadgeVariant::Success,
                BadgeVariant::Warning,
                BadgeVariant::Danger,
            ] {
                let (fill, ink, _) = variant.resolve(theme);
                let ratio = ink.contrast_ratio(fill);
                assert!(
                    ratio >= 4.5,
                    "{name} badge {variant:?} contrast {ratio:.2}:1 below 4.5:1"
                );
            }
        }
    }
}
