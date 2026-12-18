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
        for (name, theme) in [
            ("light", Theme::light()),
            ("dark", Theme::dark()),
            ("studio", Theme::studio()),
            ("studio_light", Theme::studio_light()),
            ("obsidian", Theme::obsidian()),
            ("slate", Theme::slate()),
            ("zinc", Theme::zinc()),
            ("zinc_dark", Theme::zinc_dark()),
            ("editorial", Theme::editorial()),
            ("editorial_dark", Theme::editorial_dark()),
        ] {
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
                eprintln!("contrast {name} {pair} {ratio:.3}");
                assert!(
                    ratio >= min,
                    "{name} {pair} contrast {ratio:.2}:1 below {min:.1}:1"
                );
            }
            for variant in [
                ButtonVariant::Primary,
                ButtonVariant::Secondary,
                ButtonVariant::Outline,
                ButtonVariant::Destructive,
            ] {
                for state in [
                    Interaction::default(),
                    Interaction {
                        hovered: true,
                        ..Default::default()
                    },
                    Interaction {
                        pressed: true,
                        ..Default::default()
                    },
                ] {
                    let paint = ButtonStyle::default().resolve(theme, variant, false, state);
                    let ratio = paint.fill.contrast_ratio(paint.foreground);
                    eprintln!("button {name} {variant:?} {state:?} ratio={ratio:.3}");
                    assert!(ratio >= 4.5, "{name} {variant:?} {ratio}");
                }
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
