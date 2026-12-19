use super::{
    ElementId, IconSource, Role, Slider, SliderState, Switch, TextInput, text_input::Field,
    visual::Visual,
};
use crate::core::TextStyleExt;
use crate::{
    ButtonSize, ButtonStyle, ButtonVariant, Color, IconMotion, IconProvider, IconStyle, LabelTone,
    ScrollbarStyle, SpinnerVariant, TextStyle, Theme, VectorIcon,
};

/// A keyed text label. Single-line by default.
pub struct Label {
    key: &'static str,
    text: String,
    style: Option<TextStyle>,
    tone: LabelTone,
    wrap: bool,
    align: crate::TextAlign,
}

impl Label {
    /// Construct a label with an explicit [`TextStyle`]. Prefer [`Label::themed`] for theme-aware defaults.
    pub fn new(key: &'static str, text: impl Into<String>, style: TextStyle) -> Self {
        Self {
            key,
            text: text.into(),
            style: Some(style),
            tone: LabelTone::Body,
            wrap: false,
            align: crate::TextAlign::Start,
        }
    }
    pub fn themed(key: &'static str, text: impl Into<String>) -> Self {
        Self {
            key,
            text: text.into(),
            style: None,
            tone: LabelTone::Body,
            wrap: false,
            align: crate::TextAlign::Start,
        }
    }

    /// Wrap at the resolved cell width. Use a measured view for font-backed lines.
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// Align single-line text horizontally within the resolved label bounds (`Start`, `Center`, `End`).
    pub fn align(mut self, align: crate::TextAlign) -> Self {
        self.align = align;
        self
    }

    pub fn tone(mut self, tone: LabelTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        let mut s = self.style.unwrap_or_else(|| TextStyle::new(14, color));
        s.color = color;
        self.style = Some(s);
        self
    }

    pub fn font_size(mut self, size: u8) -> Self {
        let mut s = self
            .style
            .unwrap_or_else(|| TextStyle::new(size, Color::rgb(24, 24, 27)));
        s.size = size;
        self.style = Some(s);
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub(super) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    fn resolve(&self, theme: Theme) -> TextStyle {
        self.style.unwrap_or_else(|| {
            let (size, color, weight) = match self.tone {
                LabelTone::Heading => (theme.typography.heading, theme.colors.foreground, 700),
                LabelTone::Subheading => {
                    (theme.typography.subheading, theme.colors.foreground, 600)
                }
                LabelTone::Body => (theme.typography.body, theme.colors.foreground, 400),
                LabelTone::Muted => (theme.typography.body, theme.colors.muted, 400),
                LabelTone::Caption => (theme.typography.small, theme.colors.muted, 400),
            };
            TextStyle::new(size, color).weight(weight)
        })
    }
}

/// A keyed action with keyboard and pointer activation.
pub struct Button {
    label: Label,
    appearance: ButtonAppearance,
    disabled: bool,
    explicit_variant: bool,
    pub(super) role: Role,
    pub(super) active: bool,
}

#[cfg_attr(
    not(feature = "text"),
    allow(dead_code, reason = "extras are rendered under the text feature")
)]
#[derive(Default)]
pub(super) struct ButtonExtras {
    pub(super) loading: bool,
    pub(super) spinner_variant: SpinnerVariant,
    pub(super) spinner_color: Option<Color>,
    pub(super) trailing_icon: Option<IconSource>,
    pub(super) icon_motion: IconMotion,
    pub(super) shortcut: Option<String>,
    pub(super) tab_stretch: bool,
    pub(super) accessible_name: Option<String>,
    pub(super) calendar_day: Option<(u8, bool)>,
    pub(super) accepts_file_drop: bool,
}

pub(super) enum ButtonAppearance {
    Explicit {
        fill: Color,
        focus: Color,
    },
    Themed {
        variant: ButtonVariant,
        size: ButtonSize,
        style: ButtonStyle,
        states: Option<[Color; 2]>,
        align: Option<crate::TextAlign>,
        icon: Option<IconSource>,
        accents: Option<Box<super::accents::Accents>>,
        extras: Option<Box<ButtonExtras>>,
    },
}

impl Button {
    /// Supply a semantic label for a themed button whose visible content is abbreviated.
    pub fn accessible_name(mut self, name: impl Into<String>) -> Self {
        if let ButtonAppearance::Themed { extras, .. } = &mut self.appearance {
            extras.get_or_insert_with(Default::default).accessible_name = Some(name.into());
        }
        self
    }

    pub(crate) fn calendar_day(mut self, day: u8, selected: bool) -> Self {
        if let ButtonAppearance::Themed { extras, .. } = &mut self.appearance {
            extras.get_or_insert_with(Default::default).calendar_day = Some((day, selected));
        }
        self
    }

    pub(crate) fn accepts_file_drop(mut self, enabled: bool) -> Self {
        if enabled && let ButtonAppearance::Themed { extras, .. } = &mut self.appearance {
            extras
                .get_or_insert_with(Default::default)
                .accepts_file_drop = true;
        }
        self
    }
    pub(super) fn navigation(mut self, role: Role, selected: Option<&str>) -> Self {
        self.role = role;
        self.active = selected == Some(self.label.key);
        if self.explicit_variant {
            return self;
        }
        let variant = if self.active && role == Role::NavigationItem {
            ButtonVariant::Secondary
        } else {
            match role {
                Role::NavigationItem | Role::Tab | Role::Link => ButtonVariant::Ghost,
                Role::DismissButton => ButtonVariant::Outline,
                _ => ButtonVariant::Secondary,
            }
        };
        self.set_variant_default(variant)
    }

    fn set_variant_default(mut self, variant: ButtonVariant) -> Self {
        match &mut self.appearance {
            ButtonAppearance::Themed { variant: base, .. } => *base = variant,
            ButtonAppearance::Explicit { .. } => {
                self.appearance = ButtonAppearance::Themed {
                    states: None,
                    variant,
                    size: ButtonSize::Medium,
                    style: ButtonStyle::default(),
                    align: None,
                    icon: None,
                    accents: None,
                    extras: None,
                };
            }
        }
        self
    }

    pub(crate) fn key(&self) -> &'static str {
        self.label.key
    }
    /// Construct a button with an explicit [`TextStyle`] and the foundation appearance.
    /// Prefer [`Button::themed`] for beginner-friendly, theme-aware defaults.
    pub fn new(key: &'static str, text: impl Into<String>, style: TextStyle) -> Self {
        Self {
            label: Label::new(key, text, style),
            role: Role::Button,
            active: false,
            appearance: ButtonAppearance::Explicit {
                fill: Color::rgb(115, 226, 195),
                focus: Color::rgb(221, 255, 243),
            },
            disabled: false,
            explicit_variant: false,
        }
    }

    /// A primary button using the column's design tokens.
    pub fn themed(key: &'static str, text: impl Into<String>) -> Self {
        Self {
            label: Label::themed(key, text),
            role: Role::Button,
            active: false,
            appearance: ButtonAppearance::Themed {
                states: None,
                variant: ButtonVariant::Primary,
                size: ButtonSize::Medium,
                style: ButtonStyle::default(),
                align: None,
                icon: None,
                accents: None,
                extras: None,
            },
            disabled: false,
            explicit_variant: false,
        }
    }

    pub fn colors(mut self, fill: Color, focus_ring: Color) -> Self {
        match &mut self.appearance {
            ButtonAppearance::Explicit { fill: base, focus } => {
                *base = fill;
                *focus = focus_ring;
            }
            ButtonAppearance::Themed { style, .. } => {
                style.fill = Some(fill);
                style.focus = Some(focus_ring);
            }
        }
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.explicit_variant = true;
        self.set_variant_default(variant)
    }

    /// Override hover and press fills. A disabled button always uses disabled tokens.
    pub fn state_fills(mut self, hover: Color, pressed: Color) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { states, .. } = &mut self.appearance {
            *states = Some([hover, pressed]);
        }
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        match &mut self.appearance {
            ButtonAppearance::Themed { size: base, .. } => *base = size,
            ButtonAppearance::Explicit { .. } => {
                self.appearance = ButtonAppearance::Themed {
                    states: None,
                    variant: ButtonVariant::Primary,
                    size,
                    style: ButtonStyle::default(),
                    align: None,
                    icon: None,
                    accents: None,
                    extras: None,
                };
            }
        }
        self
    }

    pub fn style(mut self, style: ButtonStyle) -> Self {
        match &mut self.appearance {
            ButtonAppearance::Themed { style: base, .. } => *base = style,
            ButtonAppearance::Explicit { .. } => {
                self.appearance = ButtonAppearance::Themed {
                    states: None,
                    variant: ButtonVariant::Primary,
                    size: ButtonSize::Medium,
                    style,
                    align: None,
                    icon: None,
                    accents: None,
                    extras: None,
                };
            }
        }
        self
    }

    /// Apply shared [`crate::SurfaceStyle`] overrides to this button or navigation item.
    pub fn surface(mut self, surface: crate::SurfaceStyle) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { style, states, .. } = &mut self.appearance {
            if let Some(fill) = surface.fill {
                style.fill = Some(fill);
            }
            if let Some(border) = surface.border {
                style.border = Some(border);
            }
            if let Some(bw) = surface.border_width {
                style.border_width = Some(bw);
            }
            if let Some(focus) = surface.focus {
                style.focus = Some(focus);
            }
            if let Some(radius) = surface.radius {
                style.radius = Some(radius);
            }
            if let Some(elev) = surface.elevation {
                style.shadow = Some(elev);
            }
            if let Some(sc) = surface.shadow_color {
                style.shadow_color = Some(sc);
            }
            if let Some(so) = surface.shadow_offset {
                style.shadow_offset = Some(so);
            }
            if let (Some(h), Some(p)) = (surface.hover_fill, surface.pressed_fill) {
                *states = Some([h, p]);
            } else if let Some(h) = surface.hover_fill {
                let p = states.map_or(h, |s| s[1]);
                *states = Some([h, p]);
            } else if let Some(p) = surface.pressed_fill {
                let h = states.map_or(p, |s| s[0]);
                *states = Some([h, p]);
            }
        }
        self
    }

    /// Override horizontal text alignment inside this button (useful for tree rows, menus, and sidebars).
    pub fn align(mut self, align: crate::TextAlign) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { align: slot, .. } = &mut self.appearance {
            *slot = Some(align);
        }
        self
    }

    /// Add a leading geometric icon to this themed button.
    pub fn icon(self, icon: super::IconKind) -> Self {
        self.icon_source(IconSource::Builtin(icon))
    }

    /// Add an application-owned [`VectorIcon`] to this button.
    pub fn vector_icon(self, icon: impl Into<std::sync::Arc<VectorIcon>>) -> Self {
        self.icon_source(IconSource::vector(icon))
    }

    /// Resolve a leading icon by name from an application-owned [`IconProvider`].
    pub fn icon_from_provider(self, provider: &dyn IconProvider, name: &str) -> Self {
        if let Some(source) = IconSource::from_provider(provider, name) {
            self.icon_source(source)
        } else {
            self
        }
    }

    /// Set a leading [`IconSource`] (built-in, custom vector, or RGBA bitmap) on this button.
    pub fn icon_source(mut self, source: IconSource) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { icon: slot, .. } = &mut self.appearance {
            *slot = Some(source);
        }
        self
    }

    /// Apply [`IconStyle`] overrides to an attached vector icon on this button.
    pub fn icon_style(mut self, style: IconStyle) -> Self {
        if let ButtonAppearance::Themed {
            icon: Some(slot), ..
        } = &mut self.appearance
        {
            let prev = std::mem::replace(slot, IconSource::Builtin(super::IconKind::Spark));
            *slot = prev.with_style(style);
        }
        self
    }

    /// Replace the visible text label on this button at any time.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.label = self.label.text(text);
        self
    }

    /// Render this button (or active tab capsule) as a real optical [`crate::LiquidGlass`] lens
    /// refracting and magnifying whatever sits behind it. Zero overhead on ordinary buttons.
    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Ghost).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { accents, .. } = &mut self.appearance {
            accents
                .get_or_insert_with(Default::default)
                .set_glass(glass);
        }
        self
    }

    /// Render this button (or active tab capsule) with a plain frosted [`crate::BackdropBlur`]
    /// (without optical glass refraction). Zero overhead on ordinary buttons.
    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Ghost).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { accents, .. } = &mut self.appearance {
            accents
                .get_or_insert_with(Default::default)
                .set_backdrop(blur);
        }
        self
    }

    /// Override the label font family, size, weight, or italic posture on this button.
    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.label = self.label.text_style(style);
        self
    }

    /// Apply a zero-texture analytic material (`LiquidMetal`, `Iridescent`, `Plastic`) to this button.
    pub fn material(self, material: lutara_core::Material) -> Self {
        self.accent(material)
    }

    /// Layer up to four local accents (`Glow`, `Light`, `Material`, `Electric`, etc.)
    /// on this button, tab, or navigation item. Zero heap allocation when unused.
    pub fn accent(mut self, layer: impl Into<lutara_core::Accent>) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { accents, .. } = &mut self.appearance {
            accents
                .get_or_insert_with(Default::default)
                .push(layer.into());
        }
        self
    }

    /// Opt in to a spring intensity lift for attached button accents on hover and press.
    pub fn spring(mut self, spring: super::Spring) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { accents, .. } = &mut self.appearance {
            accents
                .get_or_insert_with(Default::default)
                .set_spring(spring);
        }
        self
    }

    /// Add a trailing geometric icon to this themed button.
    pub fn trailing_icon(self, icon: super::IconKind) -> Self {
        self.trailing_icon_source(IconSource::Builtin(icon))
    }

    /// Set a trailing [`IconSource`] (built-in, custom vector, or RGBA bitmap) on this button.
    pub fn trailing_icon_source(mut self, source: IconSource) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { extras, .. } = &mut self.appearance {
            extras.get_or_insert_with(Default::default).trailing_icon = Some(source);
        }
        self
    }

    /// Opt in to a small hover/focus micro-motion on the button's active icon.
    pub fn icon_motion(mut self, motion: IconMotion) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { extras, .. } = &mut self.appearance {
            extras.get_or_insert_with(Default::default).icon_motion = motion;
        }
        self
    }

    /// Show a compact trailing keyboard shortcut keycap hint without widening button boilerplate.
    pub fn shortcut(mut self, kbd: impl Into<String>) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { extras, .. } = &mut self.appearance {
            let text = kbd.into();
            if !text.is_empty() {
                extras.get_or_insert_with(Default::default).shortcut = Some(text);
            }
        }
        self
    }

    /// Keep the button's measured width while showing a centered spinner and blocking clicks.
    pub fn loading(mut self, loading: bool) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { extras, .. } = &mut self.appearance
            && (loading || extras.is_some())
        {
            extras.get_or_insert_with(Default::default).loading = loading;
        }
        self
    }

    /// Customize the spinner animation style shown while [`Button::loading`] is active.
    pub fn spinner_variant(mut self, variant: SpinnerVariant) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { extras, .. } = &mut self.appearance {
            extras.get_or_insert_with(Default::default).spinner_variant = variant;
        }
        self
    }

    /// Override the spinner foreground ink shown while [`Button::loading`] is active.
    pub fn spinner_color(mut self, color: Color) -> Self {
        if let ButtonAppearance::Explicit { fill, focus } = self.appearance {
            self = self.variant(ButtonVariant::Primary).colors(fill, focus);
        }
        if let ButtonAppearance::Themed { extras, .. } = &mut self.appearance {
            extras.get_or_insert_with(Default::default).spinner_color = Some(color);
        }
        self
    }

    pub(crate) fn stretch_tab(mut self, stretch: bool) -> Self {
        if stretch && let ButtonAppearance::Themed { extras, .. } = &mut self.appearance {
            extras.get_or_insert_with(Default::default).tab_stretch = true;
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A labelled toggle. The application owns its checked value.
pub struct Checkbox {
    label: Label,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    accent: Option<(Color, Color)>,
}

impl Checkbox {
    /// Set the label and current checked value, using the inherited theme.
    pub fn new(key: &'static str, text: impl Into<String>, checked: bool) -> Self {
        Self {
            label: Label::themed(key, text),
            checked,
            indeterminate: false,
            disabled: false,
            accent: None,
        }
    }

    /// Render the mixed-state horizontal dash when unchecked.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Override the checked fill and the contrasting checkmark color.
    pub fn accent(mut self, fill: Color, checkmark: Color) -> Self {
        self.accent = Some((fill, checkmark));
        self
    }
}

pub(super) const CHECKBOX_SIZE: i32 = 18;

pub(super) enum Appearance {
    Overlay(super::overlay::Spec),
    Entry(bool),
    Scroll(super::ScrollState, i32, ScrollbarStyle),
    Item {
        selected: Option<bool>,
    },
    Split(super::SplitState),
    Visual(Visual),
    Slider {
        state: SliderState,
        range: Option<super::slider::RangeTrack>,
        #[cfg_attr(not(feature = "text"), allow(dead_code))]
        accent: Option<Color>,
        visual: Option<Box<super::slider::SliderVisual>>,
    },
    Button(ButtonAppearance, bool),
    Checkbox {
        checked: bool,
        #[cfg_attr(
            not(feature = "text"),
            allow(dead_code, reason = "indeterminate dash is only used when painting")
        )]
        indeterminate: bool,
        #[cfg_attr(
            not(feature = "text"),
            allow(dead_code, reason = "local accent is only used when painting")
        )]
        accent: Option<(Color, Color)>,
    },
    Label {
        wrap: bool,
        #[cfg_attr(not(feature = "text"), allow(dead_code))]
        align: crate::TextAlign,
    },
    TextInput(Field),
    Switch {
        on: bool,
        #[cfg_attr(not(feature = "text"), allow(dead_code))]
        accent: Option<(Color, Color)>,
    },
    RadioCaption {
        selected: Option<&'static str>,
    },
    RadioOption {
        #[cfg_attr(not(feature = "text"), allow(dead_code))]
        accent: Option<Color>,
    },
    DataGrid(Box<super::grid::DataGridNode>),
    HexView(Box<super::hex::HexViewNode>),
    Custom(Box<super::custom::CustomNode>),
}

pub(super) enum Leaf {
    Overlay(super::Overlay),
    Split(Label, super::SplitState),
    Scroll(Label, Role, super::ScrollState, bool, ScrollbarStyle),
    Item(Label, Role, Option<bool>, bool),
    Visual(Label, Visual),
    Slider(Slider),
    Label(Label),
    Button(Button),
    Checkbox(Checkbox),
    TextInput(TextInput),
    Switch(Switch),
    RadioCaption {
        label: Label,
        selected: Option<&'static str>,
        disabled: bool,
    },
    RadioOption {
        label: Label,
        disabled: bool,
        accent: Option<Color>,
    },
    DataGrid(super::DataGrid),
    HexView(super::HexView),
    Custom(super::Custom),
}

impl Leaf {
    pub(super) fn key(&self) -> &'static str {
        match self {
            Self::Overlay(trigger) => trigger.label.key,
            Self::Split(label, _)
            | Self::Scroll(label, ..)
            | Self::Item(label, ..)
            | Self::Visual(label, _) => label.key,
            Self::Slider(slider) => slider.label.key,
            Self::Label(label) => label.key,
            Self::Button(button) => button.label.key,
            Self::Checkbox(checkbox) => checkbox.label.key,
            Self::TextInput(input) => input.label.key,
            Self::Switch(switch) => switch.label.key,
            Self::RadioCaption { label, .. } | Self::RadioOption { label, .. } => label.key,
            Self::DataGrid(grid) => grid.key,
            Self::HexView(hex) => hex.key,
            Self::Custom(custom) => custom.label.key,
        }
    }

    pub(super) fn resolve(self, scope: &'static str, theme: Theme) -> LeafNode {
        let (role, label, appearance, disabled) = match self {
            Self::Scroll(label, role, state, disabled, style) => (
                role,
                label,
                Appearance::Scroll(state, 0, style),
                disabled
                    || if state.count.is_some() {
                        state.count == Some(0)
                    } else {
                        state.extent <= state.viewport
                    },
            ),
            Self::Item(label, role, selected, disabled) => {
                (role, label, Appearance::Item { selected }, disabled)
            }
            Self::Overlay(trigger) => {
                let disabled = trigger.disabled
                    || trigger.spec.items.is_empty()
                        && matches!(
                            trigger.spec.role,
                            Role::Select | Role::Dropdown | Role::ContextMenu
                        );
                (
                    trigger.spec.role,
                    trigger.label,
                    Appearance::Overlay(trigger.spec),
                    disabled,
                )
            }
            Self::Split(label, state) => (
                Role::Splitter,
                label,
                Appearance::Split(state),
                state.min == state.max,
            ),
            Self::Visual(label, visual) => {
                (visual.role(), label, Appearance::Visual(visual), false)
            }
            Self::Slider(slider) => (
                Role::Slider,
                slider.label,
                Appearance::Slider {
                    state: slider.state,
                    range: slider.range,
                    accent: slider.accent,
                    visual: slider.visual,
                },
                slider.disabled,
            ),
            Self::Label(label) => {
                let wrap = label.wrap;
                let align = label.align;
                (Role::Label, label, Appearance::Label { wrap, align }, false)
            }
            Self::Switch(switch) => (
                Role::Switch,
                switch.label,
                Appearance::Switch {
                    on: switch.on,
                    accent: switch.accent,
                },
                switch.disabled,
            ),
            Self::RadioCaption {
                label,
                selected,
                disabled,
            } => (
                Role::RadioGroup,
                label,
                Appearance::RadioCaption { selected },
                disabled,
            ),
            Self::RadioOption {
                label,
                disabled,
                accent,
            } => (
                Role::RadioOption,
                label,
                Appearance::RadioOption { accent },
                disabled,
            ),
            Self::TextInput(input) => (
                input.field.kind.role(),
                input.label,
                Appearance::TextInput(input.field),
                input.disabled,
            ),
            Self::Button(button) => {
                let loading = match &button.appearance {
                    ButtonAppearance::Themed {
                        extras: Some(ex), ..
                    } => ex.loading,
                    _ => false,
                };
                (
                    button.role,
                    button.label,
                    Appearance::Button(button.appearance, button.active),
                    button.disabled || loading,
                )
            }
            Self::Checkbox(checkbox) => (
                Role::Checkbox,
                checkbox.label,
                Appearance::Checkbox {
                    checked: checkbox.checked,
                    indeterminate: checkbox.indeterminate,
                    accent: checkbox.accent,
                },
                checkbox.disabled,
            ),
            Self::DataGrid(mut grid) => {
                let label = Label::themed(grid.key, std::mem::take(&mut grid.label));
                let disabled = grid.disabled;
                (
                    Role::DataGrid,
                    label,
                    Appearance::DataGrid(Box::new(grid.into_node())),
                    disabled,
                )
            }
            Self::HexView(mut hex) => {
                let label = Label::themed(hex.key, std::mem::take(&mut hex.label));
                let disabled = hex.disabled;
                (
                    Role::HexView,
                    label,
                    Appearance::HexView(Box::new(hex.into_node())),
                    disabled,
                )
            }
            Self::Custom(custom) => {
                let (role, label, node, disabled) = custom.into_node();
                (role, label, Appearance::Custom(Box::new(node)), disabled)
            }
        };
        let text_style = label.resolve(theme);
        LeafNode {
            id: ElementId {
                option: None,
                item: None,
                lineage: 0,
                scope,
                key: label.key,
                role,
            },
            text: label.text,
            text_style,
            appearance,
            disabled,
            theme,
        }
    }
}

/// Resolved leaf data shared by layout, dispatch, inspection and painting.
pub(super) struct LeafNode {
    pub(super) id: ElementId,
    pub(super) text: String,
    pub(super) text_style: TextStyle,
    pub(super) appearance: Appearance,
    pub(super) disabled: bool,
    pub(super) theme: Theme,
}

impl LeafNode {
    pub(super) fn button_extras(&self) -> Option<&ButtonExtras> {
        match &self.appearance {
            Appearance::Button(ButtonAppearance::Themed { extras, .. }, _) => extras.as_deref(),
            _ => None,
        }
    }

    pub(super) fn intrinsic(&self, measure: &mut dyn FnMut(&str, TextStyle) -> i32) -> i32 {
        let extra = match &self.appearance {
            Appearance::Visual(Visual::Image(image)) => return image.dimensions().0 as i32,
            Appearance::Visual(Visual::RingProgress { size, .. }) => return i32::from(*size),
            Appearance::Visual(Visual::Badge { width: Some(w), .. }) => return i32::from(*w),
            Appearance::Visual(Visual::Badge {
                width: None, dot, ..
            }) => {
                let extra = if dot.is_some() { 12 } else { 0 };
                return measure(&self.text, self.text_style)
                    .saturating_add(20 + extra)
                    .clamp(28, 360);
            }
            Appearance::Button(
                ButtonAppearance::Themed {
                    size,
                    style,
                    icon,
                    extras,
                    ..
                },
                _,
            ) => {
                let (px, _) = style
                    .padding
                    .unwrap_or_else(|| crate::core::button_padding(*size, self.theme.spacing));
                let icon_w = match icon {
                    Some(src) if self.text.is_empty() => src.preferred_size(16),
                    Some(src) => src.preferred_size(16) + 7,
                    None => 0,
                };
                let trailing_w = extras
                    .as_deref()
                    .and_then(|ex| ex.trailing_icon.as_ref())
                    .map_or(0, |src| {
                        let s = src.preferred_size(16);
                        if self.text.is_empty() && icon.is_none() {
                            s
                        } else {
                            s + 7
                        }
                    });
                let kbd_w = extras
                    .as_deref()
                    .and_then(|ex| ex.shortcut.as_deref())
                    .map_or(0, |kbd| {
                        let mut kbd_style = self.text_style;
                        kbd_style.size = (self.text_style.size.saturating_sub(2)).clamp(10, 13);
                        measure(kbd, kbd_style).saturating_add(16)
                    });
                2 * i32::from(px) + icon_w + trailing_w + kbd_w
            }
            Appearance::Button(..) => 20,
            Appearance::Label { .. } => 0,
            Appearance::Slider {
                visual: Some(v), ..
            } if v.circular.is_some() => {
                let circ = v.circular.as_ref().unwrap();
                let dial_box = super::slider::CircularGeom::dial_box_for(circ, v.thumb_fx);
                let show_lbl = circ.style.show_label.unwrap_or(true) && !self.text.is_empty();
                let lbl_w = if show_lbl {
                    measure(&self.text, self.text_style).saturating_add(8)
                } else {
                    0
                };
                return dial_box.max(lbl_w);
            }
            Appearance::DataGrid(_) | Appearance::HexView(_) => return 320,
            Appearance::Custom(custom) => return i32::from(custom.width),
            _ => 48,
        };
        measure(&self.text, self.text_style).saturating_add(extra)
    }

    pub(super) fn size(&self, width: i32) -> (i32, i32) {
        let line_height = self.text_style.line_height();
        let height = match self.appearance {
            Appearance::Scroll(s, h, _) => s.viewport.saturating_add(h),
            Appearance::Item { .. } => 0,
            Appearance::Entry(_) | Appearance::Overlay(_) => line_height + 16,
            Appearance::Split(s) => s.height.into(),
            Appearance::Visual(ref visual) => return visual.size(width, line_height),
            Appearance::Button(ButtonAppearance::Themed { size, style, .. }, _) => {
                let (_, py) = style
                    .padding
                    .unwrap_or_else(|| crate::core::button_padding(size, self.theme.spacing));
                line_height + 2 * i32::from(py)
            }
            Appearance::Button(ButtonAppearance::Explicit { .. }, _) => line_height + 20,
            Appearance::Checkbox { .. } => line_height.max(CHECKBOX_SIZE) + 8,
            Appearance::Label { .. } | Appearance::RadioCaption { .. } => line_height,
            Appearance::Switch { .. } | Appearance::RadioOption { .. } => line_height.max(20) + 4,
            Appearance::TextInput(ref field) => field.height_for(self.text_style),
            Appearance::Slider {
                range: Some(_),
                ref visual,
                ..
            } => super::slider::SliderVisual::row_height(visual.as_deref()),
            Appearance::Slider {
                range: None,
                ref visual,
                ..
            } => {
                if let Some(v) = visual.as_deref()
                    && let Some(circ) = &v.circular
                {
                    let dial_box = super::slider::CircularGeom::dial_box_for(circ, v.thumb_fx);
                    let show_lbl = circ.style.show_label.unwrap_or(true) && !self.text.is_empty();
                    dial_box + if show_lbl { 4 + line_height } else { 0 }
                } else {
                    line_height + super::slider::SliderVisual::row_height(visual.as_deref())
                }
            }
            Appearance::DataGrid(ref grid) => i32::from(grid.height),
            Appearance::HexView(ref hex) => i32::from(hex.height),
            Appearance::Custom(ref custom) => i32::from(custom.height),
        };
        (width, height)
    }

    pub(super) fn passive_display(&self) -> bool {
        match &self.appearance {
            Appearance::Label { .. } | Appearance::RadioCaption { .. } | Appearance::Visual(_) => {
                true
            }
            Appearance::Custom(custom) => !custom.focusable && !custom.actionable,
            _ => false,
        }
    }

    pub(super) fn actionable(&self) -> bool {
        !self.passive_display() && !self.disabled
    }

    pub(super) fn interactive_appearance(&self) -> bool {
        match &self.appearance {
            Appearance::Entry(_)
            | Appearance::Overlay(_)
            | Appearance::Item { .. }
            | Appearance::Button(ButtonAppearance::Themed { .. }, _)
            | Appearance::Checkbox { .. }
            | Appearance::Slider { .. }
            | Appearance::Switch { .. }
            | Appearance::RadioOption { .. }
            | Appearance::DataGrid(_)
            | Appearance::HexView(_) => true,
            Appearance::Custom(custom) => custom.focusable || custom.actionable,
            _ => false,
        }
    }

    pub(super) fn field(&self) -> Option<&Field> {
        if let Appearance::TextInput(field) = &self.appearance {
            Some(field)
        } else {
            None
        }
    }

    pub(super) fn slider(&self) -> Option<SliderState> {
        match self.appearance {
            Appearance::Slider { state, .. } => Some(state),
            _ => None,
        }
    }

    pub(super) fn slider_range(&self) -> Option<super::slider::RangeTrack> {
        match self.appearance {
            Appearance::Slider { range, .. } => range,
            _ => None,
        }
    }

    pub(super) fn slider_visual(&self) -> Option<&super::slider::SliderVisual> {
        match &self.appearance {
            Appearance::Slider { visual, .. } => visual.as_deref(),
            _ => None,
        }
    }

    pub(super) fn checked(&self) -> Option<bool> {
        match &self.appearance {
            Appearance::Checkbox { checked, .. } => Some(*checked),
            Appearance::Switch { on, .. } => Some(*on),
            Appearance::Custom(custom) => custom.checked,
            _ => None,
        }
    }
}
