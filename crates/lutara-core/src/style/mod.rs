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
/// Explicit single-line or wrapped text style with optional family, weight,
/// italic posture, and explicit line height.
pub struct TextStyle {
    pub size: u8,
    pub color: Color,
    pub family: Option<&'static str>,
    pub weight: u16,
    pub italic: bool,
    pub line_height_px: Option<u8>,
}

impl TextStyle {
    pub const fn new(size: u8, color: Color) -> Self {
        Self {
            size,
            color,
            family: None,
            weight: 400,
            italic: false,
            line_height_px: None,
        }
    }

    /// Select an explicitly loaded caller font family (e.g. `"Liberation Serif"`, `"Liberation Mono"`).
    pub const fn family(mut self, name: &'static str) -> Self {
        self.family = Some(name);
        self
    }

    /// Set OpenType font weight (`100..=900`; `400` = regular, `700` = bold).
    pub const fn weight(mut self, weight: u16) -> Self {
        self.weight = if weight < 100 {
            100
        } else if weight > 900 {
            900
        } else {
            weight
        };
        self
    }

    /// Convenience helper for bold (`weight = 700`).
    pub const fn bold(mut self) -> Self {
        self.weight = 700;
        self
    }

    /// Enable italic posture when an italic face is loaded.
    pub const fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// Override line height in logical pixels (defaults to `size + 8`).
    pub const fn line_height_px(mut self, pixels: u8) -> Self {
        self.line_height_px = Some(pixels);
        self
    }

    pub(crate) fn line_height(self) -> i32 {
        match self.line_height_px {
            Some(lh) => i32::from(lh.max(self.size.max(1))),
            None => i32::from(self.size.max(1)) + 8,
        }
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
    /// True when the canvas luminance sits in the light regime.
    pub fn is_light(self) -> bool {
        self.background.luminance() > 0.4
    }
    /// Deeper recessed container surface (canvas well, timeline tracks, code/hex wells).
    pub fn surface_well(self) -> Color {
        if self.is_light() {
            self.background.mix(self.border_subtle, 46)
        } else {
            self.background.mix(Color::rgb(6, 7, 10), 96)
        }
    }
    /// Subtle structural chrome surface for headers, toolbars, and status bars.
    pub fn surface_chrome(self) -> Color {
        if self.is_light() {
            self.surface.mix(self.background, 72)
        } else {
            self.surface.mix(self.background, 128)
        }
    }
    /// Higher-contrast interactive border for hovered controls and active panels.
    pub fn border_strong(self) -> Color {
        self.border.mix(self.foreground, 68)
    }
    /// Soft translucent accent wash for active pills, tags, and hover accents.
    pub fn accent_soft(self) -> Color {
        self.surface
            .mix(self.accent, if self.is_light() { 26 } else { 42 })
    }
    /// Soft outer keyboard focus ring halo derived from the focus token.
    pub fn focus_halo(self) -> Color {
        self.focus.opacity(if self.is_light() { 72 } else { 96 })
    }
    /// Subtle top-edge inner highlight for elevated cards, overlays, and raised chrome.
    pub fn highlight(self) -> Color {
        if self.is_light() {
            Color(255, 255, 255, 110)
        } else {
            Color(255, 255, 255, 16)
        }
    }
    /// Subtle top-edge specular sheen for solid primary/destructive buttons.
    pub fn top_sheen(self, fill: Color) -> Color {
        if fill.luminance() > 0.55 {
            Color(255, 255, 255, 15)
        } else {
            Color(255, 255, 255, 10)
        }
    }
}

/// Horizontal text alignment inside buttons, tree rows, and cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlign {
    #[default]
    Start,
    Center,
    End,
}

/// Visual chrome for tab strips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabStyle {
    #[default]
    Underline,
    Segmented,
    Panel,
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

    /// Balanced comfortable rhythm for modern productivity and consumer apps.
    pub const fn comfortable(mut self) -> Self {
        self.typography = Typography {
            heading: 28,
            subheading: 20,
            body: 16,
            small: 13,
        };
        self.spacing = Spacing {
            gap: 10,
            section: 18,
            button_x: 16,
            button_y: 9,
            card_padding: Some(16),
        };
        self
    }

    /// Compact dark studio theme engineered for IDEs, motion, audio, CAD, and 3D editors.
    pub const fn studio() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(16, 18, 23),
                surface: Color::rgb(24, 27, 34),
                surface_elevated: Color::rgb(33, 37, 47),
                foreground: Color::rgb(236, 240, 246),
                primary: Color::rgb(78, 154, 241),
                on_primary: Color::rgb(12, 16, 22),
                secondary: Color::rgb(35, 40, 51),
                accent: Color::rgb(96, 168, 250),
                on_accent: Color::rgb(12, 16, 22),
                muted: Color::rgb(149, 159, 176),
                border: Color::rgb(104, 113, 130),
                border_subtle: Color::rgb(46, 51, 63),
                focus: Color::rgb(125, 185, 255),
                success: Color::rgb(72, 209, 138),
                warning: Color::rgb(245, 186, 66),
                danger: Color::rgb(210, 42, 46),
                on_danger: Color::rgb(255, 255, 255),
            },
            button_radius: 6,
            card_radius: 8,
            overlay_radius: 10,
            ..Self::dark().compact()
        }
    }

    /// Crisp compact light studio theme for high-density technical workspaces.
    pub const fn studio_light() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(239, 242, 246),
                surface: Color::rgb(252, 253, 255),
                surface_elevated: Color::rgb(255, 255, 255),
                foreground: Color::rgb(20, 25, 34),
                primary: Color::rgb(35, 86, 184),
                on_primary: Color::rgb(255, 255, 255),
                secondary: Color::rgb(231, 236, 243),
                accent: Color::rgb(37, 94, 196),
                on_accent: Color::rgb(255, 255, 255),
                muted: Color::rgb(81, 91, 107),
                border: Color::rgb(126, 136, 151),
                border_subtle: Color::rgb(214, 220, 229),
                focus: Color::rgb(44, 102, 212),
                success: Color::rgb(17, 114, 61),
                warning: Color::rgb(158, 76, 8),
                danger: Color::rgb(185, 32, 32),
                on_danger: Color::rgb(255, 255, 255),
            },
            button_radius: 6,
            card_radius: 8,
            overlay_radius: 10,
            ..Self::light().compact()
        }
    }

    /// Deep luxury obsidian theme with warm champagne-amber accent.
    pub const fn obsidian() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(13, 14, 17),
                surface: Color::rgb(22, 24, 29),
                surface_elevated: Color::rgb(32, 35, 42),
                foreground: Color::rgb(245, 243, 238),
                primary: Color::rgb(228, 179, 99),
                on_primary: Color::rgb(18, 16, 14),
                secondary: Color::rgb(36, 39, 47),
                accent: Color::rgb(234, 188, 112),
                on_accent: Color::rgb(18, 16, 14),
                muted: Color::rgb(160, 158, 152),
                border: Color::rgb(112, 110, 106),
                border_subtle: Color::rgb(49, 51, 58),
                focus: Color::rgb(240, 200, 128),
                success: Color::rgb(78, 214, 142),
                warning: Color::rgb(246, 188, 72),
                danger: Color::rgb(210, 42, 46),
                on_danger: Color::rgb(255, 255, 255),
            },
            button_radius: 10,
            card_radius: 14,
            overlay_radius: 16,
            ..Self::dark()
        }
    }

    /// Calm steel-slate theme suited for dashboards and instrumentation.
    pub const fn slate() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(20, 25, 32),
                surface: Color::rgb(29, 36, 46),
                surface_elevated: Color::rgb(39, 48, 61),
                foreground: Color::rgb(237, 243, 250),
                primary: Color::rgb(52, 202, 170),
                on_primary: Color::rgb(12, 22, 24),
                secondary: Color::rgb(40, 49, 62),
                accent: Color::rgb(64, 214, 182),
                on_accent: Color::rgb(12, 22, 24),
                muted: Color::rgb(154, 168, 186),
                border: Color::rgb(112, 126, 145),
                border_subtle: Color::rgb(53, 64, 80),
                focus: Color::rgb(96, 228, 198),
                success: Color::rgb(66, 218, 150),
                warning: Color::rgb(248, 190, 68),
                danger: Color::rgb(210, 42, 46),
                on_danger: Color::rgb(255, 255, 255),
            },
            button_radius: 8,
            card_radius: 10,
            overlay_radius: 12,
            ..Self::dark()
        }
    }

    /// Clean neutral editorial light theme inspired by modern monochrome design systems
    /// (`14px` body, `12px` caption, `8px`/`12px` radii, crisp hairline borders, WCAG AA verified).
    pub const fn zinc() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(250, 250, 250),
                surface: Color::rgb(255, 255, 255),
                surface_elevated: Color::rgb(255, 255, 255),
                foreground: Color::rgb(9, 9, 11),
                primary: Color::rgb(24, 24, 27),
                on_primary: Color::rgb(250, 250, 250),
                secondary: Color::rgb(244, 244, 245),
                accent: Color::rgb(37, 99, 235),
                on_accent: Color::rgb(255, 255, 255),
                muted: Color::rgb(99, 99, 107),
                border: Color::rgb(142, 142, 152),
                border_subtle: Color::rgb(228, 228, 231),
                focus: Color::rgb(24, 24, 27),
                success: Color::rgb(17, 114, 53),
                warning: Color::rgb(161, 72, 8),
                danger: Color::rgb(200, 30, 30),
                on_danger: Color::rgb(255, 255, 255),
            },
            typography: Typography {
                heading: 24,
                subheading: 18,
                body: 14,
                small: 12,
            },
            spacing: Spacing {
                gap: 8,
                section: 16,
                button_x: 14,
                button_y: 8,
                card_padding: Some(16),
            },
            button_radius: 8,
            card_radius: 12,
            overlay_radius: 12,
        }
    }

    /// Clean neutral editorial dark theme with stepped zinc luminance, crisp subtle hairlines,
    /// and high-contrast monochrome primary controls (WCAG AA verified).
    pub const fn zinc_dark() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(9, 9, 11),
                surface: Color::rgb(18, 18, 21),
                surface_elevated: Color::rgb(28, 28, 33),
                foreground: Color::rgb(250, 250, 250),
                primary: Color::rgb(244, 244, 245),
                on_primary: Color::rgb(9, 9, 11),
                secondary: Color::rgb(39, 39, 42),
                accent: Color::rgb(96, 165, 250),
                on_accent: Color::rgb(9, 9, 11),
                muted: Color::rgb(166, 166, 176),
                border: Color::rgb(113, 113, 122),
                border_subtle: Color::rgb(42, 42, 48),
                focus: Color::rgb(212, 212, 216),
                success: Color::rgb(74, 222, 128),
                warning: Color::rgb(251, 191, 36),
                danger: Color::rgb(220, 38, 38),
                on_danger: Color::rgb(255, 255, 255),
            },
            ..Self::zinc()
        }
    }

    /// Warm editorial light theme (`#FCFCFB` paper ground, `#0A0A0A` ink, `#2F54EB` cobalt accent,
    /// soft `8px`/`12px` corners, WCAG AA verified).
    pub const fn editorial() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(252, 252, 251),
                surface: Color::rgb(255, 255, 255),
                surface_elevated: Color::rgb(255, 255, 255),
                foreground: Color::rgb(10, 10, 10),
                primary: Color::rgb(10, 10, 10),
                on_primary: Color::rgb(255, 255, 255),
                secondary: Color::rgb(242, 242, 240),
                accent: Color::rgb(47, 84, 235),
                on_accent: Color::rgb(255, 255, 255),
                muted: Color::rgb(95, 95, 91),
                border: Color::rgb(138, 138, 134),
                border_subtle: Color::rgb(228, 228, 224),
                focus: Color::rgb(47, 84, 235),
                success: Color::rgb(17, 114, 53),
                warning: Color::rgb(161, 72, 8),
                danger: Color::rgb(200, 30, 30),
                on_danger: Color::rgb(255, 255, 255),
            },
            typography: Typography {
                heading: 26,
                subheading: 18,
                body: 14,
                small: 12,
            },
            spacing: Spacing {
                gap: 8,
                section: 16,
                button_x: 16,
                button_y: 8,
                card_padding: Some(16),
            },
            button_radius: 8,
            card_radius: 12,
            overlay_radius: 12,
        }
    }

    /// Quiet dark editorial workspace theme (`#0D0D0F` ground, `#16161A` panels, `#232328` elevated,
    /// `#5576FF` accent, compact rhythm, WCAG AA verified).
    pub const fn editorial_dark() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(13, 13, 15),
                surface: Color::rgb(22, 22, 26),
                surface_elevated: Color::rgb(35, 35, 40),
                foreground: Color::rgb(237, 237, 238),
                primary: Color::rgb(237, 237, 238),
                on_primary: Color::rgb(13, 13, 15),
                secondary: Color::rgb(40, 40, 46),
                accent: Color::rgb(85, 118, 255),
                on_accent: Color::rgb(13, 13, 15),
                muted: Color::rgb(158, 158, 168),
                border: Color::rgb(112, 112, 122),
                border_subtle: Color::rgb(42, 42, 48),
                focus: Color::rgb(130, 155, 255),
                success: Color::rgb(74, 222, 128),
                warning: Color::rgb(251, 191, 36),
                danger: Color::rgb(220, 38, 38),
                on_danger: Color::rgb(255, 255, 255),
            },
            typography: Typography {
                heading: 24,
                subheading: 17,
                body: 13,
                small: 11,
            },
            spacing: Spacing {
                gap: 6,
                section: 14,
                button_x: 14,
                button_y: 7,
                card_padding: Some(14),
            },
            button_radius: 7,
            card_radius: 10,
            overlay_radius: 10,
        }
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

mod controls;
mod surface;
#[cfg(test)]
mod tests;
pub use controls::{
    ButtonSize, ButtonStyle, ButtonVariant, CircularSliderStyle, LabelTone, ScrollbarStyle,
    SliderStyle, SpinnerVariant,
};
pub use surface::{
    BadgeVariant, ButtonPaint, CardStyle, Interaction, SurfaceStyle, interaction_fill, palette,
};
