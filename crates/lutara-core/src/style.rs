//! Typed styling for the initial components.
use crate::Color;

#[derive(Clone, Copy, Debug)]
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

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub background: Color,
    pub foreground: Color,
    pub primary: Color,
    pub on_primary: Color,
    pub secondary: Color,
    pub muted: Color,
    pub border: Color,
    pub focus: Color,
}

#[derive(Clone, Copy, Debug)]
pub struct Typography {
    pub heading: u8,
    pub body: u8,
    pub small: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Spacing {
    pub gap: u8,
    pub button_x: u8,
    pub button_y: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub colors: Palette,
    pub typography: Typography,
    pub spacing: Spacing,
    pub button_radius: u8,
}

impl Theme {
    pub const fn light() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(255, 255, 255),
                foreground: Color::rgb(24, 24, 27),
                primary: Color::rgb(24, 24, 27),
                on_primary: Color::rgb(250, 250, 250),
                secondary: Color::rgb(244, 244, 245),
                muted: Color::rgb(82, 82, 91),
                border: Color::rgb(212, 212, 216),
                focus: Color::rgb(37, 99, 235),
            },
            typography: Typography {
                heading: 32,
                body: 16,
                small: 13,
            },
            spacing: Spacing {
                gap: 8,
                button_x: 14,
                button_y: 9,
            },
            button_radius: 8,
        }
    }

    pub const fn dark() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(24, 24, 27),
                foreground: Color::rgb(250, 250, 250),
                primary: Color::rgb(250, 250, 250),
                on_primary: Color::rgb(24, 24, 27),
                secondary: Color::rgb(39, 39, 42),
                muted: Color::rgb(161, 161, 170),
                border: Color::rgb(82, 82, 91),
                focus: Color::rgb(147, 197, 253),
            },
            ..Self::light()
        }
    }

    /// Supply a contrasting foreground for the accent in this theme.
    pub const fn accent(mut self, fill: Color, foreground: Color) -> Self {
        self.colors.primary = fill;
        self.colors.on_primary = foreground;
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
}

/// Local overrides for a themed button. Interaction treatment is applied to
/// the resulting base colors. Disabled colors take precedence.
#[derive(Clone, Copy, Debug, Default)]
pub struct ButtonStyle {
    pub fill: Option<Color>,
    pub foreground: Option<Color>,
    pub border: Option<Color>,
    pub focus: Option<Color>,
    pub radius: Option<u8>,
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
        let (fill, foreground, border) = match variant {
            ButtonVariant::Primary => (colors.primary, colors.on_primary, None),
            ButtonVariant::Secondary => (colors.secondary, colors.foreground, None),
            ButtonVariant::Outline => (colors.background, colors.foreground, Some(colors.border)),
        };
        let foreground = self.foreground.unwrap_or(foreground);
        let fill = self.fill.unwrap_or(fill);
        ButtonPaint {
            fill: if disabled {
                colors.secondary
            } else {
                interaction_fill(fill, foreground, state)
            },
            foreground: if disabled { colors.muted } else { foreground },
            border: self.border.or(border),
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
}
