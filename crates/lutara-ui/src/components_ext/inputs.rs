use super::scope_item;
use crate::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle,
    Color, Column, Icon, IconKind, IconMotion, IconSource, IconStyle, Label, LabelTone, Row,
    SurfaceStyle, TextInput, TextStyle, Width,
};

/// Single- or multi-choice toggle button group.
pub struct ToggleGroup {
    scope: &'static str,
    items: Vec<(&'static str, String, bool, bool)>,
    active_variant: ButtonVariant,
    inactive_variant: ButtonVariant,
    active_style: Option<ButtonStyle>,
    inactive_style: Option<ButtonStyle>,
    active_glass: Option<crate::LiquidGlass>,
    active_blur: Option<crate::BackdropBlur>,
    size: ButtonSize,
    gap: i32,
}

impl ToggleGroup {
    pub fn new(scope: &'static str) -> Self {
        Self {
            scope,
            items: Vec::new(),
            active_variant: ButtonVariant::Primary,
            inactive_variant: ButtonVariant::Outline,
            active_style: None,
            inactive_style: None,
            active_glass: None,
            active_blur: None,
            size: ButtonSize::Compact,
            gap: 4,
        }
    }

    pub fn item(mut self, key: &'static str, label: impl Into<String>, active: bool) -> Self {
        self.items.push((key, label.into(), active, false));
        self
    }

    pub fn disabled_item(
        mut self,
        key: &'static str,
        label: impl Into<String>,
        active: bool,
    ) -> Self {
        self.items.push((key, label.into(), active, true));
        self
    }

    pub fn variants(mut self, active: ButtonVariant, inactive: ButtonVariant) -> Self {
        self.active_variant = active;
        self.inactive_variant = inactive;
        self
    }

    pub fn active_style(mut self, style: ButtonStyle) -> Self {
        self.active_style = Some(style);
        self
    }

    pub fn inactive_style(mut self, style: ButtonStyle) -> Self {
        self.inactive_style = Some(style);
        self
    }

    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.active_variant = ButtonVariant::Ghost;
        self.inactive_variant = ButtonVariant::Ghost;
        self.active_glass = Some(glass);
        self.active_blur = None;
        self
    }

    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.active_variant = ButtonVariant::Ghost;
        self.inactive_variant = ButtonVariant::Ghost;
        self.active_blur = Some(blur);
        self.active_glass = None;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Row {
        let mut row = Row::new(self.scope).spacing(0, self.gap);
        for (key, label, active, disabled) in self.items {
            let variant = if active {
                self.active_variant
            } else {
                self.inactive_variant
            };
            let mut btn = Button::themed(key, label)
                .variant(variant)
                .size(self.size)
                .disabled(disabled);
            if active {
                if let Some(glass) = self.active_glass {
                    btn = btn.liquid_glass(glass);
                } else if let Some(blur) = self.active_blur {
                    btn = btn.backdrop(blur);
                }
                if let Some(st) = self.active_style {
                    btn = btn.style(st);
                }
            } else if let Some(st) = self.inactive_style {
                btn = btn.style(st);
            }
            row = row.button(btn).width(Width::Content);
        }
        row
    }
}

/// Keyboard shortcut keycap badge (e.g. `Ctrl+K`, `⌘S`).
pub struct Kbd {
    badge: Badge,
}

impl Kbd {
    pub fn new(key: &'static str, shortcut: impl Into<String>) -> Self {
        Self {
            badge: Badge::new(key, shortcut).variant(BadgeVariant::Neutral),
        }
    }

    pub fn text(mut self, shortcut: impl Into<String>) -> Self {
        self.badge = self.badge.text(shortcut);
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.badge = self.badge.text_style(style);
        self
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.badge = self.badge.variant(variant);
        self
    }

    pub fn fill(mut self, color: Color) -> Self {
        self.badge = self.badge.fill(color);
        self
    }

    pub fn border(mut self, color: Color) -> Self {
        self.badge = self.badge.border(color);
        self
    }

    pub fn border_width(mut self, pixels: u8) -> Self {
        self.badge = self.badge.border_width(pixels);
        self
    }

    pub fn radius(mut self, pixels: u8) -> Self {
        self.badge = self.badge.radius(pixels);
        self
    }

    pub fn shadow(mut self, pixels: u8) -> Self {
        self.badge = self.badge.shadow(pixels);
        self
    }

    pub fn shadow_color(mut self, color: Color) -> Self {
        self.badge = self.badge.shadow_color(color);
        self
    }

    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.badge = self.badge.backdrop(blur);
        self
    }

    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.badge = self.badge.liquid_glass(glass);
        self
    }

    pub fn view(self) -> Badge {
        self.badge
    }
}

/// Semantic tone for [`Callout`] and [`super::Banner`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalloutTone {
    Info,
    Success,
    Warning,
    Danger,
}

impl CalloutTone {
    pub(super) fn badge_variant(self) -> BadgeVariant {
        match self {
            Self::Info => BadgeVariant::Accent,
            Self::Success => BadgeVariant::Success,
            Self::Warning => BadgeVariant::Warning,
            Self::Danger => BadgeVariant::Danger,
        }
    }

    pub(super) fn default_tag(self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::Success => "Success",
            Self::Warning => "Warning",
            Self::Danger => "Alert",
        }
    }
    pub(super) fn default_icon(self) -> IconKind {
        match self {
            Self::Info => IconKind::Info,
            Self::Success => IconKind::CheckCircle,
            Self::Warning => IconKind::AlertTriangle,
            Self::Danger => IconKind::AlertCircle,
        }
    }

    pub(super) fn icon_color(self) -> Color {
        match self {
            Self::Info => crate::palette::BLUE_600,
            Self::Success => crate::palette::EMERALD_600,
            Self::Warning => crate::palette::AMBER_600,
            Self::Danger => crate::palette::ROSE_600,
        }
    }
}

/// Highlighted callout / alert card with customizable tone, icon, tag, title, body, and surface style.
pub struct Callout {
    scope: &'static str,
    title: String,
    message: String,
    tone: CalloutTone,
    tag_label: Option<String>,
    icon: Option<IconSource>,
    show_icon: bool,
    surface: Option<SurfaceStyle>,
    card_style: Option<CardStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
}

impl Callout {
    pub fn new(scope: &'static str, title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            message: message.into(),
            tone: CalloutTone::Info,
            tag_label: None,
            icon: None,
            show_icon: true,
            surface: None,
            card_style: None,
            glass: None,
            blur: None,
        }
    }

    pub fn tone(mut self, tone: CalloutTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn tag_label(mut self, label: impl Into<String>) -> Self {
        self.tag_label = Some(label.into());
        self
    }

    /// Override the leading semantic icon (`IconKind`, custom `VectorIcon`, or `RgbaImage`).
    pub fn icon(mut self, source: impl Into<IconSource>) -> Self {
        self.icon = Some(source.into());
        self.show_icon = true;
        self
    }

    /// Hide the leading semantic icon.
    pub fn no_icon(mut self) -> Self {
        self.show_icon = false;
        self
    }

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = Some(surface);
        self
    }

    pub fn card_style(mut self, style: CardStyle) -> Self {
        self.card_style = Some(style);
        self
    }

    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.glass = Some(glass);
        self.blur = None;
        self
    }

    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.blur = Some(blur);
        self.glass = None;
        self
    }

    pub fn view(self) -> Card {
        let tag = self
            .tag_label
            .unwrap_or_else(|| self.tone.default_tag().to_owned());
        let mut header = Row::new("header").align(Align::Center).spacing(0, 8);
        if self.show_icon {
            let icon_src = self.icon.unwrap_or_else(|| {
                IconSource::BuiltinStyled(
                    self.tone.default_icon(),
                    IconStyle::new().size(16).color(self.tone.icon_color()),
                )
            });
            header = header
                .icon(Icon::from_source("tone_icon", "", icon_src))
                .width(Width::Fixed(18));
        }
        header = header
            .badge(Badge::new("tone", tag).variant(self.tone.badge_variant()))
            .width(Width::Content)
            .label(Label::themed("title", self.title.clone()).tone(LabelTone::Body));
        let inner = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(14, 6)
            .row(header)
            .label(
                Label::themed("message", self.message)
                    .tone(LabelTone::Muted)
                    .wrap(),
            );
        let mut card = Card::new(self.title, inner).style(
            self.card_style
                .unwrap_or_else(|| CardStyle::new().elevation(0).radius(10)),
        );
        if let Some(glass) = self.glass {
            card = card.liquid_glass(glass);
        } else if let Some(blur) = self.blur {
            card = card.backdrop(blur);
        }
        if let Some(sf) = self.surface {
            card = card.surface(sf);
        }
        card
    }
}

const RATING_KEYS: [&str; 10] = ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10"];

/// Interactive discrete rating bar (`1..=10` steps) using crisp centered vector star icons
/// by default, with full customization via custom icons (`IconKind` / `VectorIcon`), colors,
/// size, or text symbols.
pub struct Rating {
    scope: &'static str,
    label: String,
    value: u8,
    max: u8,
    filled_icon: IconSource,
    empty_icon: IconSource,
    active_color: Color,
    empty_color: Option<Color>,
    icon_size: u16,
    text_symbols: Option<(String, String)>,
    disabled: bool,
}

impl Rating {
    pub fn new(scope: &'static str, label: impl Into<String>, value: u8, max: u8) -> Option<Self> {
        if !(1..=10).contains(&max) {
            return None;
        }
        Some(Self {
            scope,
            label: label.into(),
            value: value.min(max),
            max,
            filled_icon: IconSource::Builtin(IconKind::Star),
            empty_icon: IconSource::Builtin(IconKind::StarOutline),
            active_color: crate::palette::AMBER_500,
            empty_color: None,
            icon_size: 18,
            text_symbols: None,
            disabled: false,
        })
    }

    /// Replace the active/empty icons with any built-in [`IconKind`], custom [`crate::VectorIcon`],
    /// or caller bitmap [`crate::RgbaImage`].
    pub fn icons(mut self, filled: impl Into<IconSource>, empty: impl Into<IconSource>) -> Self {
        self.filled_icon = filled.into();
        self.empty_icon = empty.into();
        self.text_symbols = None;
        self
    }

    /// Override the active rating icon tint color (default warm amber).
    pub fn active_color(mut self, color: Color) -> Self {
        self.active_color = color;
        self
    }

    /// Override the inactive rating icon tint color (defaults to subtle theme muted/border ink).
    pub fn empty_color(mut self, color: Color) -> Self {
        self.empty_color = Some(color);
        self
    }

    /// Override rating icon size in logical pixels (`12..=32`, default `18`).
    pub fn icon_size(mut self, pixels: u16) -> Self {
        self.icon_size = pixels.clamp(12, 32);
        self
    }

    /// Use explicit text symbols instead of vector star icons.
    pub fn symbols(mut self, filled: impl Into<String>, empty: impl Into<String>) -> Self {
        self.text_symbols = Some((filled.into(), empty.into()));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn view(self) -> Row {
        let mut row = Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, 3)
            .label(Label::themed("label", self.label).tone(LabelTone::Caption))
            .width(Width::Content);
        for (idx, &key) in RATING_KEYS.iter().take(usize::from(self.max)).enumerate() {
            let active = (idx as u8) < self.value;
            let btn = if let Some((ref f, ref e)) = self.text_symbols {
                Button::themed(key, if active { f.clone() } else { e.clone() })
                    .variant(if active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Compact)
                    .disabled(self.disabled)
            } else {
                let src = if active {
                    self.filled_icon.clone().with_style(
                        IconStyle::new()
                            .size(self.icon_size)
                            .color(self.active_color),
                    )
                } else {
                    let mut st = IconStyle::new().size(self.icon_size);
                    if let Some(c) = self.empty_color {
                        st = st.color(c);
                    }
                    self.empty_icon.clone().with_style(st)
                };
                Button::themed(key, "")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Compact)
                    .icon_source(src)
                    .style(ButtonStyle::new().padding(4, 4).radius(6))
                    .disabled(self.disabled)
            };
            row = row.button(btn).width(Width::Content);
        }
        row
    }
}

const TAG_KEYS: [&str; 16] = [
    "t0", "t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8", "t9", "t10", "t11", "t12", "t13", "t14",
    "t15",
];

/// Bounded tag/chip editor (up to 16 mounted tag chips + add input) with customizable labels.
pub struct TagInput {
    scope: &'static str,
    label: String,
    tags: Vec<String>,
    draft: String,
    placeholder: String,
    add_label: String,
    remove_suffix: String,
}

impl TagInput {
    pub fn new(
        scope: &'static str,
        label: impl Into<String>,
        tags: Vec<String>,
        draft: impl Into<String>,
    ) -> Self {
        Self {
            scope,
            label: label.into(),
            tags,
            draft: draft.into(),
            placeholder: "Add tag…".to_owned(),
            add_label: "Add".to_owned(),
            remove_suffix: " ×".to_owned(),
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn add_label(mut self, label: impl Into<String>) -> Self {
        self.add_label = label.into();
        self
    }

    pub fn remove_suffix(mut self, suffix: impl Into<String>) -> Self {
        self.remove_suffix = suffix.into();
        self
    }

    pub fn view(self) -> Column {
        let mut chips = Row::new("chips").wrap().spacing(0, 6);
        for (i, tag) in self.tags.into_iter().take(TAG_KEYS.len()).enumerate() {
            chips = chips
                .button(
                    Button::themed(TAG_KEYS[i], format!("{tag}{}", self.remove_suffix))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::new().radius(24).padding(10, 4)),
                )
                .width(Width::Content);
        }
        let empty = self.draft.trim().is_empty();
        let entry = Row::new("entry")
            .align(Align::End)
            .spacing(0, 8)
            .text_input(
                TextInput::new("draft", self.label, self.draft).placeholder(self.placeholder),
            )
            .button(
                Button::themed("add", self.add_label)
                    .variant(ButtonVariant::Primary)
                    .disabled(empty),
            )
            .width(Width::Content);
        Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(0, 8)
            .row(chips)
            .row(entry)
    }
}

/// Stateful copy-to-clipboard button with crisp copy/check icons and customizable labels & style.
pub struct CopyButton {
    key: &'static str,
    copied: bool,
    idle_label: String,
    copied_label: String,
    idle_icon: Option<IconSource>,
    copied_icon: Option<IconSource>,
    variant: ButtonVariant,
    style: Option<ButtonStyle>,
    size: ButtonSize,
}

impl CopyButton {
    pub fn new(key: &'static str, copied: bool) -> Self {
        Self {
            key,
            copied,
            idle_label: "Copy".to_owned(),
            copied_label: "Copied".to_owned(),
            idle_icon: Some(IconSource::Builtin(IconKind::Copy)),
            copied_icon: Some(IconSource::Builtin(IconKind::Check)),
            variant: ButtonVariant::Outline,
            style: None,
            size: ButtonSize::Compact,
        }
    }

    pub fn labels(mut self, idle: impl Into<String>, copied: impl Into<String>) -> Self {
        self.idle_label = idle.into();
        self.copied_label = copied.into();
        self
    }

    /// Customize the leading idle and copied icons (`IconKind`, `VectorIcon`, or `RgbaImage`).
    pub fn icons(mut self, idle: impl Into<IconSource>, copied: impl Into<IconSource>) -> Self {
        self.idle_icon = Some(idle.into());
        self.copied_icon = Some(copied.into());
        self
    }

    /// Render text-only without a leading icon.
    pub fn no_icon(mut self) -> Self {
        self.idle_icon = None;
        self.copied_icon = None;
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn view(self) -> Button {
        let (text, icon) = if self.copied {
            (self.copied_label, self.copied_icon)
        } else {
            (self.idle_label, self.idle_icon)
        };
        let mut btn = Button::themed(self.key, text)
            .variant(self.variant)
            .size(self.size)
            .icon_motion(IconMotion::Pop);
        if let Some(src) = icon {
            btn = btn.icon_source(src);
        }
        if let Some(st) = self.style {
            btn = btn.style(st);
        }
        btn
    }
}

/// Grouped input row pairing optional prefix/suffix labels or actions with a [`TextInput`].
pub struct InputGroup {
    scope: &'static str,
    prefix: Option<String>,
    suffix: Option<String>,
    input: TextInput,
    action: Option<Button>,
    gap: i32,
}

impl InputGroup {
    pub fn new(scope: &'static str, input: TextInput) -> Self {
        Self {
            scope,
            prefix: None,
            suffix: None,
            input,
            action: None,
            gap: 6,
        }
    }

    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.prefix = Some(text.into());
        self
    }

    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.suffix = Some(text.into());
        self
    }

    pub fn action(mut self, button: Button) -> Self {
        self.action = Some(button);
        self
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Row {
        let mut row = Row::new(self.scope).align(Align::End).spacing(0, self.gap);
        if let Some(pre) = self.prefix {
            row = row
                .badge(Badge::new("prefix", pre).variant(BadgeVariant::Neutral))
                .width(Width::Content);
        }
        row = row.text_input(self.input);
        if let Some(suf) = self.suffix {
            row = row
                .badge(Badge::new("suffix", suf).variant(BadgeVariant::Neutral))
                .width(Width::Content);
        }
        if let Some(btn) = self.action {
            row = row.button(btn).width(Width::Content);
        }
        row
    }
}

/// Compact elevated action bar (e.g., bulk-selection actions) with customizable surface.
pub struct ActionBar {
    scope: &'static str,
    summary: String,
    actions: Vec<Button>,
    surface: Option<SurfaceStyle>,
    card_style: Option<CardStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
}

impl ActionBar {
    pub fn new(scope: &'static str, summary: impl Into<String>) -> Self {
        Self {
            scope,
            summary: summary.into(),
            actions: Vec::new(),
            surface: None,
            card_style: None,
            glass: None,
            blur: None,
        }
    }

    pub fn action(mut self, button: Button) -> Self {
        self.actions.push(button);
        self
    }

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = Some(surface);
        self
    }

    pub fn card_style(mut self, style: CardStyle) -> Self {
        self.card_style = Some(style);
        self
    }

    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.glass = Some(glass);
        self.blur = None;
        self
    }

    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.blur = Some(blur);
        self.glass = None;
        self
    }

    pub fn view(self) -> Card {
        let mut row = Row::new("actions")
            .align(Align::Center)
            .spacing(0, 8)
            .label(Label::themed("summary", self.summary.clone()).tone(LabelTone::Body));
        for btn in self.actions {
            row = row.button(btn).width(Width::Content);
        }
        let mut card = Card::new(
            self.summary,
            Column::nested(self.scope)
                .keyed(scope_item(self.scope))
                .spacing(12, 0)
                .row(row),
        );
        if let Some(st) = self.card_style {
            card = card.style(st);
        }
        if let Some(glass) = self.glass {
            card = card.liquid_glass(glass);
        } else if let Some(blur) = self.blur {
            card = card.backdrop(blur);
        }
        if let Some(sf) = self.surface {
            card = card.surface(sf);
        }
        card
    }
}
