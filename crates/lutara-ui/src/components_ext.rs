//! Beginner-friendly canonical component builders, completed catalog components,
//! and customizable compositions built strictly on Lutara's shared layout, overlay,
//! input, and semantics engine with zero external dependencies.

use crate::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle,
    Color, Column, Icon, IconKind, IconSource, IconStyle, Label, LabelTone, List, MenuItem,
    NumericInput, Overlay, PasswordInput, ProgressBar, Rect, Row, SelectOption, Slider, Stack,
    SurfaceStyle, TabStyle, TextAlign, TextInput, TextStyle, Width,
};
use std::ops::RangeInclusive;

/// Canonical beginner-friendly alias for [`NumericInput`].
pub type NumberInput = NumericInput;

/// Deterministic non-zero scope item key so repeated instances of composite builders
/// (`StatCard`, `Callout`, `TagInput`, `Banner`, `ActionBar`, `SectionHeader`, etc.)
/// never collide on internal child group scopes.
fn scope_item(scope: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in scope.as_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h.max(1)
}

// ============================================================================
// 1. Canonical Beginner-Friendly Named Builders (Zero Duplication)
// ============================================================================

/// Beginner-friendly builder for horizontal [`Row::tabs`] with full label and style customization.
pub struct Tabs {
    scope: &'static str,
    label: String,
    selected: &'static str,
    style: Option<TabStyle>,
    size: Option<ButtonSize>,
    padding: Option<i32>,
    gap: Option<i32>,
    active_style: Option<ButtonStyle>,
    inactive_style: Option<ButtonStyle>,
    active_glass: Option<crate::LiquidGlass>,
    active_motion: Option<crate::LiquidMotion>,
    active_blur: Option<crate::BackdropBlur>,
    items: Vec<(&'static str, String, bool)>,
}

impl Tabs {
    pub fn new(scope: &'static str, selected: &'static str) -> Self {
        Self {
            scope,
            label: scope.to_owned(),
            selected,
            style: None,
            size: None,
            padding: None,
            gap: None,
            active_style: None,
            inactive_style: None,
            active_glass: None,
            active_motion: None,
            active_blur: None,
            items: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn tab_style(mut self, style: TabStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Override the button size for all tabs (`Compact`, `Medium`, `Large`).
    /// Glass pill tabs default to `ButtonSize::Medium` for full-height capsules;
    /// standard segmented/panel tabs default to `ButtonSize::Compact`.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Override inner padding around the tab row in logical pixels (default `0` to avoid
    /// double-padding when placed inside a slim `3px`–`4px` bar or glass track).
    pub fn padding(mut self, pixels: i32) -> Self {
        self.padding = Some(pixels.max(0));
        self
    }

    /// Override spacing between adjacent tab items in logical pixels (default `4`).
    pub fn gap(mut self, pixels: i32) -> Self {
        self.gap = Some(pixels.max(0));
        self
    }

    /// Override the active tab's [`ButtonStyle`] (e.g., capsule radius, text ink, padding, or fill).
    pub fn active_style(mut self, style: ButtonStyle) -> Self {
        self.active_style = Some(style);
        self
    }

    /// Override inactive tabs' [`ButtonStyle`].
    pub fn inactive_style(mut self, style: ButtonStyle) -> Self {
        self.inactive_style = Some(style);
        self
    }

    /// Render the active tab as a real optical [`crate::LiquidGlass`] refracting capsule
    /// with custom optical parameters (`bevel`, `magnification`, `dispersion`, `tint`, etc.).
    /// Automatically animates as a sliding liquid droplet when `Ui::set_transitions(true)` is active.
    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.style = Some(TabStyle::Segmented);
        self.active_glass = Some(glass);
        self.active_blur = None;
        self
    }

    /// Render the active tab with a plain frosted [`crate::BackdropBlur`] (no refraction).
    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.style = Some(TabStyle::Segmented);
        self.active_blur = Some(blur);
        self.active_glass = None;
        self
    }

    /// Customize sliding liquid bubble swell, trailing droplet reach, and landing jelly
    /// (e.g. `LiquidMotion::bubble()`, `LiquidMotion::contained()`, `LiquidMotion::fluid()`,
    /// `LiquidMotion::none()`, or custom `.swell(...)` / `.droplet_tail(...)` / `.jelly(...)`).
    pub fn liquid_motion(mut self, motion: crate::LiquidMotion) -> Self {
        self.active_motion = Some(motion);
        self
    }

    /// Preset real refracting liquid-glass capsule for tabs floating on glass or colorful surfaces.
    /// Uses full-height `ButtonSize::Medium` capsules with zero extra inner padding so an outer
    /// `3px`–`4px` track/bar gives a slim iOS/Rune margin. Fully customizable via
    /// [`Self::size`], [`Self::padding`], [`Self::gap`], [`Self::liquid_glass`],
    /// [`Self::active_style`], and [`Self::inactive_style`].
    pub fn glass_pill(mut self) -> Self {
        self.style = Some(TabStyle::Segmented);
        self.active_glass = Some(crate::LiquidGlass::capsule());
        self.active_style = Some(ButtonStyle {
            radius: Some(24),
            shadow: Some(6),
            ..ButtonStyle::default()
        });
        self.inactive_style = Some(ButtonStyle {
            hover_fill: Some(Color(255, 255, 255, 24)),
            pressed_fill: Some(Color(255, 255, 255, 42)),
            radius: Some(24),
            ..ButtonStyle::default()
        });
        self
    }

    pub fn tab(mut self, key: &'static str, label: impl Into<String>) -> Self {
        self.items.push((key, label.into(), false));
        self
    }

    pub fn disabled_tab(mut self, key: &'static str, label: impl Into<String>) -> Self {
        self.items.push((key, label.into(), true));
        self
    }

    pub fn view(self) -> Row {
        let style = self.style.unwrap_or(TabStyle::Underline);
        let active_style = self.active_style;
        let inactive_style = self.inactive_style;
        let active_glass = self.active_glass.map(|g| {
            if let Some(m) = self.active_motion {
                g.motion(m)
            } else {
                g
            }
        });
        let active_blur = self.active_blur;
        let has_fx = active_glass.is_some() || active_blur.is_some();
        let tab_size = self.size;
        let buttons = self.items.into_iter().map(|(key, label, disabled)| {
            let is_active = key == self.selected;
            let mut btn = Button::themed(key, label).disabled(disabled);
            match style {
                TabStyle::Segmented => {
                    btn = btn
                        .variant(if is_active {
                            if has_fx {
                                ButtonVariant::Ghost
                            } else {
                                ButtonVariant::Primary
                            }
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(tab_size.unwrap_or(if has_fx {
                            ButtonSize::Medium
                        } else {
                            ButtonSize::Compact
                        }));
                }
                TabStyle::Panel => {
                    btn = btn
                        .variant(if is_active {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(tab_size.unwrap_or(ButtonSize::Compact));
                }
                TabStyle::Underline => {
                    if let Some(sz) = tab_size {
                        btn = btn.size(sz);
                    }
                }
            }
            if is_active {
                if let Some(glass) = active_glass {
                    btn = btn.liquid_glass(glass);
                } else if let Some(blur) = active_blur {
                    btn = btn.backdrop(blur);
                }
                if let Some(st) = active_style {
                    btn = btn.style(st);
                }
            } else if let Some(st) = inactive_style {
                btn = btn.style(st);
            }
            btn
        });
        let row = Row::tabs(self.scope, self.label, self.selected, buttons);
        if self.padding.is_some() || self.gap.is_some() {
            row.spacing(self.padding.unwrap_or(0), self.gap.unwrap_or(4))
        } else {
            row
        }
    }

    /// Wrap this tab strip inside a slim `3px`-padded pill/rounded track [`Card`].
    /// Customize fill, border, radius, padding, or elevation via [`CardStyle`].
    pub fn track(self, style: CardStyle) -> Card {
        let pad = i32::from(style.padding.unwrap_or(3));
        let label = self.label.clone();
        let scope = self.scope;
        let row = self.view();
        Card::new(
            label,
            Column::nested("tab_track")
                .keyed(scope_item(scope))
                .spacing(pad, 0)
                .row(row),
        )
        .style(style)
    }

    /// Wrap this tab strip inside a slim `4px`-padded optical [`crate::LiquidGlass`] bar [`Card`].
    /// Returns a [`Card`] that remains further customizable via `.surface(...)`, `.elevation(...)`,
    /// `.style(...)`, or `.accent(...)`.
    pub fn glass_bar(self, glass: crate::LiquidGlass) -> Card {
        let label = self.label.clone();
        let scope = self.scope;
        let row = self.view();
        Card::new(
            label,
            Column::nested("tab_glass_bar")
                .keyed(scope_item(scope))
                .spacing(4, 0)
                .row(row),
        )
        .elevation(16)
        .liquid_glass(glass)
        .surface(SurfaceStyle::new().radius(28))
    }

    /// Wrap this tab strip inside a slim `4px`-padded plain frosted [`crate::BackdropBlur`] bar [`Card`].
    pub fn blur_bar(self, blur: crate::BackdropBlur) -> Card {
        let label = self.label.clone();
        let scope = self.scope;
        let row = self.view();
        Card::new(
            label,
            Column::nested("tab_blur_bar")
                .keyed(scope_item(scope))
                .spacing(4, 0)
                .row(row),
        )
        .elevation(10)
        .backdrop(blur)
        .surface(SurfaceStyle::new().radius(28))
    }
}

/// Beginner-friendly builder for [`Overlay::select`].
pub struct Select {
    overlay: Overlay,
}

impl Select {
    pub fn new(key: &'static str, label: impl Into<String>, selected: Option<u64>) -> Self {
        Self {
            overlay: Overlay::select(key, label, selected),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.overlay = self.overlay.label(label);
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.overlay = self.overlay.text_style(style);
        self
    }

    pub fn option(mut self, id: u64, label: impl Into<String>) -> Self {
        self.overlay = self.overlay.option(MenuItem::new(id, label));
        self
    }

    pub fn menu_item(mut self, item: MenuItem) -> Self {
        self.overlay = self.overlay.option(item);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.overlay = self.overlay.disabled(disabled);
        self
    }

    pub fn fill(mut self, color: Color) -> Self {
        self.overlay = self.overlay.fill(color);
        self
    }

    pub fn border(mut self, color: Color) -> Self {
        self.overlay = self.overlay.border(color);
        self
    }

    pub fn border_width(mut self, pixels: u8) -> Self {
        self.overlay = self.overlay.border_width(pixels);
        self
    }

    pub fn radius(mut self, pixels: u8) -> Self {
        self.overlay = self.overlay.radius(pixels);
        self
    }

    pub fn shadow(mut self, pixels: u8) -> Self {
        self.overlay = self.overlay.shadow(pixels);
        self
    }

    pub fn shadow_color(mut self, color: Color) -> Self {
        self.overlay = self.overlay.shadow_color(color);
        self
    }

    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.overlay = self.overlay.backdrop(blur);
        self
    }

    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.overlay = self.overlay.liquid_glass(glass);
        self
    }

    pub fn view(self) -> Overlay {
        self.overlay
    }
}

/// Beginner-friendly builder for [`Overlay::dialog`].
pub struct Dialog {
    overlay: Overlay,
}

impl Dialog {
    pub fn new(
        key: &'static str,
        trigger_label: impl Into<String>,
        body: impl Into<String>,
    ) -> Self {
        Self {
            overlay: Overlay::dialog(key, trigger_label, body),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.overlay = self.overlay.label(label);
        self
    }

    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.overlay = self.overlay.body(body);
        self
    }

    pub fn content(mut self, build: impl Fn() -> Column + 'static) -> Self {
        self.overlay = self.overlay.content(build);
        self
    }

    pub fn action(mut self, id: u64, label: impl Into<String>) -> Self {
        self.overlay = self.overlay.option(MenuItem::new(id, label));
        self
    }

    pub fn fill(mut self, color: Color) -> Self {
        self.overlay = self.overlay.fill(color);
        self
    }

    pub fn border(mut self, color: Color) -> Self {
        self.overlay = self.overlay.border(color);
        self
    }

    pub fn border_width(mut self, pixels: u8) -> Self {
        self.overlay = self.overlay.border_width(pixels);
        self
    }

    pub fn radius(mut self, pixels: u8) -> Self {
        self.overlay = self.overlay.radius(pixels);
        self
    }

    pub fn shadow(mut self, pixels: u8) -> Self {
        self.overlay = self.overlay.shadow(pixels);
        self
    }

    pub fn shadow_color(mut self, color: Color) -> Self {
        self.overlay = self.overlay.shadow_color(color);
        self
    }

    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.overlay = self.overlay.backdrop(blur);
        self
    }

    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.overlay = self.overlay.liquid_glass(glass);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.overlay = self.overlay.disabled(disabled);
        self
    }

    pub fn view(self) -> Overlay {
        self.overlay
    }
}

/// Beginner-friendly confirmation dialog with customizable cancel/confirm labels.
/// Emits `menu_change` with key `0` (cancel) or `1` (confirm).
pub struct AlertDialog {
    key: &'static str,
    trigger: String,
    prompt: String,
    cancel_label: String,
    confirm_label: String,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
    disabled: bool,
}

impl AlertDialog {
    pub fn new(key: &'static str, trigger: impl Into<String>, prompt: impl Into<String>) -> Self {
        Self {
            key,
            trigger: trigger.into(),
            prompt: prompt.into(),
            cancel_label: "Cancel".to_owned(),
            confirm_label: "Confirm".to_owned(),
            glass: None,
            blur: None,
            disabled: false,
        }
    }

    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = label.into();
        self
    }

    pub fn confirm_label(mut self, label: impl Into<String>) -> Self {
        self.confirm_label = label.into();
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn view(self) -> Overlay {
        let mut ov = Overlay::dialog(self.key, self.trigger, self.prompt)
            .option(MenuItem::new(0, self.cancel_label))
            .option(MenuItem::new(1, self.confirm_label))
            .disabled(self.disabled);
        if let Some(glass) = self.glass {
            ov = ov.liquid_glass(glass);
        } else if let Some(blur) = self.blur {
            ov = ov.backdrop(blur);
        }
        ov
    }
}

/// Customizable one-based pagination bar (`previous` / `page` / `next` keys).
pub struct Pagination {
    scope: &'static str,
    page: usize,
    pages: usize,
    prev_label: String,
    next_label: String,
    of_word: String,
    variant: ButtonVariant,
    gap: i32,
}

impl Pagination {
    pub fn new(scope: &'static str, page: usize, pages: usize) -> Self {
        Self {
            scope,
            page,
            pages,
            prev_label: "Previous".to_owned(),
            next_label: "Next".to_owned(),
            of_word: "of".to_owned(),
            variant: ButtonVariant::Outline,
            gap: 8,
        }
    }

    pub fn nav_labels(mut self, prev: impl Into<String>, next: impl Into<String>) -> Self {
        self.prev_label = prev.into();
        self.next_label = next.into();
        self
    }

    pub fn of_word(mut self, word: impl Into<String>) -> Self {
        self.of_word = word.into();
        self
    }

    pub fn button_variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Row {
        let clamped = if self.pages == 0 {
            0
        } else {
            self.page.max(1).min(self.pages)
        };
        Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, self.gap)
            .button(
                Button::themed("previous", self.prev_label)
                    .variant(self.variant)
                    .disabled(clamped <= 1),
            )
            .width(Width::Content)
            .label(Label::themed(
                "page",
                format!("{clamped} {} {}", self.of_word, self.pages),
            ))
            .width(Width::Content)
            .button(
                Button::themed("next", self.next_label)
                    .variant(self.variant)
                    .disabled(self.pages == 0 || clamped >= self.pages),
            )
            .width(Width::Content)
    }
}

/// Customizable zero-based multi-step progress control (`back` / `step` / `continue` keys).
pub struct Stepper {
    scope: &'static str,
    step: usize,
    total: usize,
    back_label: String,
    next_label: String,
    step_word: String,
    of_word: String,
    gap: i32,
}

impl Stepper {
    pub fn new(scope: &'static str, step: usize, total: usize) -> Self {
        Self {
            scope,
            step,
            total,
            back_label: "Back".to_owned(),
            next_label: "Continue".to_owned(),
            step_word: "Step".to_owned(),
            of_word: "of".to_owned(),
            gap: 8,
        }
    }

    pub fn nav_labels(mut self, back: impl Into<String>, next: impl Into<String>) -> Self {
        self.back_label = back.into();
        self.next_label = next.into();
        self
    }

    pub fn step_words(mut self, step_word: impl Into<String>, of_word: impl Into<String>) -> Self {
        self.step_word = step_word.into();
        self.of_word = of_word.into();
        self
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Row {
        let total = self.total.max(1);
        let step = self.step.min(total - 1);
        let percent = (((step + 1) * 100) / total) as i32;
        Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, self.gap)
            .button(
                Button::themed("back", self.back_label)
                    .variant(ButtonVariant::Outline)
                    .disabled(step == 0),
            )
            .width(Width::Content)
            .progress_bar(ProgressBar::new(
                "step",
                format!("{} {} {} {total}", self.step_word, step + 1, self.of_word),
                percent,
            ))
            .button(
                Button::themed("continue", self.next_label)
                    .variant(ButtonVariant::Primary)
                    .disabled(step + 1 >= total),
            )
            .width(Width::Content)
    }
}

/// Customizable empty-state block with optional icon, heading, detail, and action button.
pub struct EmptyState {
    scope: &'static str,
    title: String,
    detail: String,
    icon: Option<IconKind>,
    action: Option<Button>,
    title_style: Option<TextStyle>,
    detail_style: Option<TextStyle>,
    gap: i32,
}

impl EmptyState {
    pub fn new(scope: &'static str, title: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            detail: detail.into(),
            icon: None,
            action: None,
            title_style: None,
            detail_style: None,
            gap: 8,
        }
    }

    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn action(mut self, button: Button) -> Self {
        self.action = Some(button);
        self
    }

    pub fn title_style(mut self, style: TextStyle) -> Self {
        self.title_style = Some(style);
        self
    }

    pub fn detail_style(mut self, style: TextStyle) -> Self {
        self.detail_style = Some(style);
        self
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Column {
        let mut col = Column::nested(self.scope)
            .align(Align::Center)
            .spacing(12, self.gap);
        if let Some(kind) = self.icon {
            col = col.icon(Icon::new("empty_icon", self.title.clone(), kind));
        }
        let mut t = Label::themed("heading", self.title).tone(LabelTone::Subheading);
        if let Some(s) = self.title_style {
            t = t.text_style(s);
        }
        let mut d = Label::themed("detail", self.detail)
            .tone(LabelTone::Muted)
            .wrap();
        if let Some(s) = self.detail_style {
            d = d.text_style(s);
        }
        col = col.label(t).label(d);
        if let Some(btn) = self.action {
            col = col.button(btn);
        }
        col
    }
}

/// Metric/KPI card with customizable title, value, optional trend badge, and card/surface styling.
pub struct StatCard {
    scope: &'static str,
    caption: String,
    value: String,
    trend: Option<(String, BadgeVariant)>,
    card_style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
    value_style: Option<TextStyle>,
}

impl StatCard {
    pub fn new(scope: &'static str, caption: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            scope,
            caption: caption.into(),
            value: value.into(),
            trend: None,
            card_style: None,
            surface: None,
            glass: None,
            blur: None,
            value_style: None,
        }
    }

    pub fn trend(mut self, text: impl Into<String>, variant: BadgeVariant) -> Self {
        self.trend = Some((text.into(), variant));
        self
    }

    pub fn card_style(mut self, style: CardStyle) -> Self {
        self.card_style = Some(style);
        self
    }

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = Some(surface);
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

    pub fn value_style(mut self, style: TextStyle) -> Self {
        self.value_style = Some(style);
        self
    }

    pub fn view(self) -> Card {
        let mut val = Label::themed("value", self.value).tone(LabelTone::Heading);
        if let Some(s) = self.value_style {
            val = val.text_style(s);
        }
        let mut header = Row::new("header")
            .align(Align::Center)
            .spacing(0, 8)
            .label(Label::themed("caption", self.caption.clone()).tone(LabelTone::Caption));
        if let Some((txt, variant)) = self.trend {
            header = header
                .badge(Badge::new("trend", txt).variant(variant))
                .width(Width::Content);
        }
        let inner = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(16, 8)
            .row(header)
            .label(val);
        let mut card = Card::new(self.caption, inner);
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

/// Beginner-friendly builder for [`Row::breadcrumb`].
pub struct Breadcrumb {
    scope: &'static str,
    label: String,
    ancestors: Vec<(&'static str, String)>,
    current: String,
}

impl Breadcrumb {
    pub fn new(scope: &'static str, current: impl Into<String>) -> Self {
        Self {
            scope,
            label: scope.to_owned(),
            ancestors: Vec::new(),
            current: current.into(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn ancestor(mut self, key: &'static str, label: impl Into<String>) -> Self {
        self.ancestors.push((key, label.into()));
        self
    }

    pub fn view(self) -> Row {
        let buttons = self
            .ancestors
            .into_iter()
            .map(|(key, label)| Button::themed(key, label));
        Row::breadcrumb(
            self.scope,
            self.label,
            buttons,
            Label::themed("current", self.current),
        )
    }
}

/// Beginner-friendly builder for [`Row::toast`] with customizable dismiss label.
pub struct Toast {
    scope: &'static str,
    message: String,
    dismiss_label: Option<String>,
}

impl Toast {
    pub fn new(scope: &'static str, message: impl Into<String>) -> Self {
        Self {
            scope,
            message: message.into(),
            dismiss_label: Some("Dismiss".to_owned()),
        }
    }

    pub fn dismiss_label(mut self, label: impl Into<String>) -> Self {
        self.dismiss_label = Some(label.into());
        self
    }

    pub fn non_dismissible(mut self) -> Self {
        self.dismiss_label = None;
        self
    }

    pub fn view(self) -> Row {
        match self.dismiss_label {
            Some(dismiss) => {
                Row::toast(self.scope, self.message, Button::themed("dismiss", dismiss))
            }
            None => Row::new(self.scope)
                .align(Align::Center)
                .spacing(8, 8)
                .label(Label::themed("message", self.message)),
        }
    }
}

/// Beginner-friendly builder for [`Row::split_button`].
pub struct SplitButton {
    scope: &'static str,
    primary: Button,
    menu: Overlay,
    gap: i32,
}

impl SplitButton {
    pub fn new(scope: &'static str, primary: Button, menu: Overlay) -> Self {
        Self {
            scope,
            primary,
            menu,
            gap: 4,
        }
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Row {
        Row::new(self.scope)
            .spacing(0, self.gap)
            .button(self.primary)
            .overlay(self.menu)
            .width(Width::Content)
    }
}

/// Beginner-friendly searchable input with customizable placeholder & clear button text.
pub struct SearchInput {
    scope: &'static str,
    label: String,
    query: String,
    placeholder: String,
    clear_label: String,
    gap: i32,
}

impl SearchInput {
    pub fn new(scope: &'static str, label: impl Into<String>, query: impl Into<String>) -> Self {
        Self {
            scope,
            label: label.into(),
            query: query.into(),
            placeholder: "Search…".to_owned(),
            clear_label: "Clear".to_owned(),
            gap: 8,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn clear_label(mut self, clear_label: impl Into<String>) -> Self {
        self.clear_label = clear_label.into();
        self
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Row {
        let empty = self.query.is_empty();
        Row::new(self.scope)
            .align(Align::End)
            .spacing(0, self.gap)
            .text_input(
                TextInput::new("query", self.label, self.query).placeholder(self.placeholder),
            )
            .button(
                Button::themed("clear", self.clear_label)
                    .variant(ButtonVariant::Ghost)
                    .disabled(empty),
            )
            .width(Width::Content)
    }
}

/// Beginner-friendly wrapper around [`Column::settings_group`].
pub struct SettingsGroup {
    scope: &'static str,
    title: String,
    detail: String,
    gap: i32,
}

impl SettingsGroup {
    pub fn new(scope: &'static str, title: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            detail: detail.into(),
            gap: 8,
        }
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn into_column(self) -> Column {
        Column::settings_group(self.scope, self.title, self.detail).spacing(0, self.gap)
    }
}

/// Beginner-friendly wrapper around [`List::properties`].
pub struct PropertyList {
    scope: &'static str,
    label: String,
    height: u16,
    count: usize,
    row_height: u16,
    offset: i32,
}

impl PropertyList {
    pub fn new(
        scope: &'static str,
        label: impl Into<String>,
        height: u16,
        count: usize,
        row_height: u16,
        offset: i32,
    ) -> Self {
        Self {
            scope,
            label: label.into(),
            height,
            count,
            row_height,
            offset,
        }
    }

    pub fn view(self, row: impl FnMut(usize) -> (u64, String, String)) -> crate::ScrollArea {
        List::new(
            self.scope,
            self.label,
            self.height,
            self.count,
            self.row_height,
            self.offset,
        )
        .properties(row)
    }
}

// ============================================================================
// 2. Completing Previously Deferred Catalog Components (0 New Dependencies)
// ============================================================================

/// Bounded masked text input (`#` = ASCII digit, `A` = ASCII letter, `*` = alphanumeric,
/// all other characters are literal separators). Application owns the raw unmasked string.
pub struct MaskedInput {
    key: &'static str,
    label: String,
    mask: String,
    raw: String,
    placeholder: Option<String>,
    error: Option<String>,
    disabled: bool,
    read_only: bool,
}

impl MaskedInput {
    pub fn new(
        key: &'static str,
        label: impl Into<String>,
        mask: impl Into<String>,
        raw: impl Into<String>,
    ) -> Self {
        Self {
            key,
            label: label.into(),
            mask: mask.into(),
            raw: raw.into(),
            placeholder: None,
            error: None,
            disabled: false,
            read_only: false,
        }
    }

    /// Format a raw character stream according to `mask`.
    pub fn format_masked(mask: &str, raw: &str) -> String {
        let mut out = String::with_capacity(mask.len());
        let mut chars = raw.chars();
        for slot in mask.chars() {
            match slot {
                '#' | 'A' | '*' => {
                    let matched = chars.by_ref().find(|c| match slot {
                        '#' => c.is_ascii_digit(),
                        'A' => c.is_ascii_alphabetic(),
                        '*' => c.is_ascii_alphanumeric(),
                        _ => false,
                    });
                    match matched {
                        Some(c) => out.push(c),
                        None => break,
                    }
                }
                literal => {
                    if chars.clone().next().is_some() {
                        out.push(literal);
                    } else {
                        break;
                    }
                }
            }
        }
        out
    }

    /// Extract valid raw slot characters from a user-edited string against `mask`.
    pub fn extract_raw(mask: &str, edited: &str) -> String {
        let mut raw = String::new();
        let mut edits = edited.chars();
        for slot in mask.chars() {
            match slot {
                '#' | 'A' | '*' => {
                    if let Some(c) = edits.by_ref().find(|c| match slot {
                        '#' => c.is_ascii_digit(),
                        'A' => c.is_ascii_alphabetic(),
                        '*' => c.is_ascii_alphanumeric(),
                        _ => false,
                    }) {
                        raw.push(c);
                    } else {
                        break;
                    }
                }
                literal => {
                    if edits.clone().next() == Some(literal) {
                        edits.next();
                    }
                }
            }
        }
        raw
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn view(self) -> TextInput {
        let formatted = Self::format_masked(&self.mask, &self.raw);
        let placeholder = self.placeholder.unwrap_or_else(|| self.mask.clone());
        let mut input = TextInput::new(self.key, self.label, formatted)
            .placeholder(placeholder)
            .disabled(self.disabled)
            .read_only(self.read_only);
        if let Some(err) = self.error {
            input = input.error(err);
        }
        input
    }
}

const OTP_SLOT_KEYS: [&str; 8] = ["d0", "d1", "d2", "d3", "d4", "d5", "d6", "d7"];

/// Bounded one-time-passcode input (`4..=8` centered single-character slots) with optional
/// sensitive masking (`PasswordInput`), clean label-less square cells, and safe paste sanitization.
pub struct OtpInput {
    scope: &'static str,
    digits: usize,
    value: String,
    label_prefix: String,
    masked: bool,
    show_labels: bool,
    slot_width: u16,
    disabled: bool,
    gap: i32,
}

impl OtpInput {
    /// Returns `None` if `digits` is outside `4..=8`.
    pub fn new(scope: &'static str, digits: usize, value: impl Into<String>) -> Option<Self> {
        if !(4..=8).contains(&digits) {
            return None;
        }
        Some(Self {
            scope,
            digits,
            value: value.into(),
            label_prefix: "Digit".to_owned(),
            masked: false,
            show_labels: false,
            slot_width: 44,
            disabled: false,
            gap: 8,
        })
    }

    /// Filter pasted input down to at most `digits` ASCII digits.
    pub fn sanitize_paste(digits: usize, raw: &str) -> String {
        raw.chars()
            .filter(|c| c.is_ascii_digit())
            .take(digits.clamp(4, 8))
            .collect()
    }

    /// Mask every slot using [`PasswordInput`] redaction semantics.
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    pub fn label_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.label_prefix = prefix.into();
        self
    }

    /// Show or hide the visual caption above each OTP slot (defaults to `false`;
    /// accessible per-slot labels always stay present in `Ui::semantics`).
    pub fn show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    /// Override each OTP slot width in logical pixels (default `44`, clamped `32..=96`).
    pub fn slot_width(mut self, width: u16) -> Self {
        self.slot_width = width.clamp(32, 96);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Row {
        let chars: Vec<char> = self.value.chars().take(self.digits).collect();
        let mut row = Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, self.gap);
        for (i, &key) in OTP_SLOT_KEYS.iter().take(self.digits).enumerate() {
            if self.digits == 6 && i == 3 {
                row = row
                    .label(
                        Label::themed("otp_sep", "-")
                            .tone(LabelTone::Muted)
                            .align(TextAlign::Center),
                    )
                    .width(Width::Fixed(12));
            }
            let slot_val = chars.get(i).map(|c| c.to_string()).unwrap_or_default();
            let slot_label = format!("{} {}", self.label_prefix, i + 1);
            if self.masked {
                row = row
                    .password_input(
                        PasswordInput::new(key, slot_label, slot_val)
                            .hide_label(!self.show_labels)
                            .text_align(TextAlign::Center)
                            .placeholder("•")
                            .disabled(self.disabled),
                    )
                    .width(Width::Fixed(self.slot_width));
            } else {
                row = row
                    .text_input(
                        TextInput::new(key, slot_label, slot_val)
                            .hide_label(!self.show_labels)
                            .text_align(TextAlign::Center)
                            .placeholder("•")
                            .disabled(self.disabled),
                    )
                    .width(Width::Fixed(self.slot_width));
            }
        }
        row
    }
}

/// Editable searchable combobox pairing a query [`TextInput`] with a filtered [`Overlay::select`]
/// menu (`<= 128` unique options).
pub struct ComboBox {
    scope: &'static str,
    label: String,
    query: String,
    selected: Option<u64>,
    options: Vec<SelectOption>,
    placeholder: String,
    trigger_label: String,
    max_visible: usize,
    gap: i32,
}

impl ComboBox {
    pub fn new(
        scope: &'static str,
        label: impl Into<String>,
        query: impl Into<String>,
        selected: Option<u64>,
        options: Vec<SelectOption>,
    ) -> Option<Self> {
        if options.len() > 128
            || options
                .iter()
                .enumerate()
                .any(|(i, x)| options[..i].iter().any(|y| x.id == y.id))
        {
            return None;
        }
        Some(Self {
            scope,
            label: label.into(),
            query: query.into(),
            selected,
            options,
            placeholder: "Type to filter…".to_owned(),
            trigger_label: "Options".to_owned(),
            max_visible: 12,
            gap: 8,
        })
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn trigger_label(mut self, label: impl Into<String>) -> Self {
        self.trigger_label = label.into();
        self
    }

    pub fn max_visible(mut self, max: usize) -> Self {
        self.max_visible = max.clamp(1, 32);
        self
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Row {
        let needle = self.query.to_lowercase();
        let mut menu = Overlay::select("select", self.trigger_label, self.selected);
        let mut matched = 0;
        for opt in &self.options {
            if matched >= self.max_visible {
                break;
            }
            if needle.is_empty() || opt.label.to_lowercase().contains(&needle) {
                menu = menu.option(MenuItem::new(opt.id, opt.label.clone()).disabled(opt.disabled));
                matched += 1;
            }
        }
        Row::new(self.scope)
            .align(Align::End)
            .spacing(0, self.gap)
            .text_input(
                TextInput::new("query", self.label, self.query).placeholder(self.placeholder),
            )
            .overlay(menu.disabled(matched == 0))
            .width(Width::Content)
    }
}

/// Customizable single-track dual-thumb range slider with a shared highlighted interval,
/// independently keyboard-accessible lower and upper thumbs (`lower` & `upper` keys),
/// full [`crate::SliderStyle`] track/thumb overrides, and optional `LiquidGlass` / `BackdropBlur` thumbs.
pub struct RangeSlider {
    scope: &'static str,
    label: String,
    low: i32,
    high: i32,
    min: i32,
    max: i32,
    step: i32,
    min_suffix: String,
    max_suffix: String,
    summary_sep: String,
    show_interval_bar: bool,
    accent: Option<Color>,
    text_style: Option<TextStyle>,
    visual: Option<crate::ui::slider::SliderVisual>,
}

impl RangeSlider {
    pub fn new(
        scope: &'static str,
        label: impl Into<String>,
        values: RangeInclusive<i32>,
        limits: RangeInclusive<i32>,
    ) -> Option<Self> {
        let (low, high) = values.into_inner();
        let (min, max) = limits.into_inner();
        if min >= max || low < min || low > high || high > max {
            return None;
        }
        Some(Self {
            scope,
            label: label.into(),
            low,
            high,
            min,
            max,
            step: 1,
            min_suffix: "minimum".to_owned(),
            max_suffix: "maximum".to_owned(),
            summary_sep: "–".to_owned(),
            show_interval_bar: true,
            accent: None,
            text_style: None,
            visual: None,
        })
    }

    pub fn step(mut self, step: i32) -> Self {
        self.step = step.max(1);
        self
    }

    pub fn thumb_suffixes(
        mut self,
        min_suffix: impl Into<String>,
        max_suffix: impl Into<String>,
    ) -> Self {
        self.min_suffix = min_suffix.into();
        self.max_suffix = max_suffix.into();
        self
    }

    pub fn summary_separator(mut self, sep: impl Into<String>) -> Self {
        self.summary_sep = sep.into();
        self
    }

    pub fn show_interval_bar(mut self, show: bool) -> Self {
        self.show_interval_bar = show;
        self
    }

    /// Override the active interval track and thumb accent color.
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    /// Override header summary typography.
    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
        self
    }

    /// Apply a full [`crate::SliderStyle`] override to the shared track and both thumbs.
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

    /// Override the active filled interval color.
    pub fn fill_color(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.fill_color(color);
        self
    }

    /// Add an optional outline border around the shared track.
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

    /// Override both thumbs' `(width, height)` in logical pixels (`8..=48`).
    pub fn thumb_size(mut self, width: u8, height: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_size(width, height);
        self
    }

    /// Override both thumbs' corner radius in logical pixels (`0` = square, `24` = pill/circle).
    pub fn thumb_radius(mut self, pixels: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_radius(pixels);
        self
    }

    /// Override both thumbs' solid fill color.
    pub fn thumb_fill(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_fill(color);
        self
    }

    /// Override both thumbs' border color.
    pub fn thumb_border(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_border(color);
        self
    }

    /// Override both thumbs' border thickness (`0..=6`; `0` disables border).
    pub fn thumb_border_width(mut self, pixels: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_border_width(pixels);
        self
    }

    /// Override both thumbs' drop-shadow softness (`0` disables, `1..=32`).
    pub fn thumb_shadow(mut self, pixels: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_shadow(pixels);
        self
    }

    /// Override both thumbs' drop-shadow RGBA tint.
    pub fn thumb_shadow_color(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.thumb_shadow_color(color);
        self
    }

    /// Override both thumbs' drop-shadow `(dx, dy)` offset in logical pixels (`-32..=32`).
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

    /// Render both thumbs as optical [`crate::LiquidGlass`] lenses.
    pub fn thumb_liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.thumb_fx = Some(crate::ui::accents::SurfaceFx::Liquid(glass));
        self
    }

    /// Render both thumbs with plain frosted [`crate::BackdropBlur`].
    pub fn thumb_backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.thumb_fx = Some(crate::ui::accents::SurfaceFx::Blur(blur));
        self
    }

    /// Ergonomic preset for iOS-style Liquid Glass capsule thumbs (`30 x 20` refracting lenses).
    pub fn liquid_thumb(self) -> Self {
        self.thumb_liquid_glass(Slider::default_liquid_glass())
    }

    pub fn view(self) -> Column {
        let full = self.min..=self.max;
        let mut lower = if self.high == self.min {
            Slider::new(
                "lower",
                format!("{} {}", self.label, self.min_suffix),
                self.low,
                self.min..=self.max,
                self.step,
            )
            .disabled(true)
        } else {
            Slider::new(
                "lower",
                format!("{} {}", self.label, self.min_suffix),
                self.low,
                self.min..=self.high,
                self.step,
            )
        }
        .range_thumb(full.clone(), self.high, false)
        .with_visual(self.visual.clone());
        let mut upper = if self.low == self.max {
            Slider::new(
                "upper",
                format!("{} {}", self.label, self.max_suffix),
                self.high,
                self.min..=self.max,
                self.step,
            )
            .disabled(true)
        } else {
            Slider::new(
                "upper",
                format!("{} {}", self.label, self.max_suffix),
                self.high,
                self.low..=self.max,
                self.step,
            )
        }
        .range_thumb(full, self.low, true)
        .with_visual(self.visual);
        if let Some(color) = self.accent {
            lower = lower.accent(color);
            upper = upper.accent(color);
        }
        let mut col = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(0, 4);
        if self.show_interval_bar {
            let mut lbl = Label::themed(
                "interval",
                format!(
                    "{}: {} {} {}",
                    self.label, self.low, self.summary_sep, self.high
                ),
            )
            .tone(LabelTone::Body);
            if let Some(ts) = self.text_style {
                lbl = lbl.text_style(ts);
            }
            col = col.label(lbl);
        }
        col.stack(
            Stack::new("range_track")
                .keyed(scope_item(self.scope))
                .align(Align::Stretch)
                .slider(lower)
                .slider(upper),
        )
    }
}

/// Nested menu builder flattened deterministically with path separators onto Lutara's
/// shared keyboard-accessible [`Overlay::dropdown`] stack.
pub struct Submenu {
    key: &'static str,
    label: String,
    separator: String,
    items: Vec<SubmenuEntry>,
}

enum SubmenuEntry {
    Leaf(MenuItem),
    Branch(String, Vec<MenuItem>),
}

impl Submenu {
    pub fn new(key: &'static str, label: impl Into<String>) -> Self {
        Self {
            key,
            label: label.into(),
            separator: " › ".to_owned(),
            items: Vec::new(),
        }
    }

    pub fn separator(mut self, sep: impl Into<String>) -> Self {
        self.separator = sep.into();
        self
    }

    pub fn item(mut self, id: u64, label: impl Into<String>) -> Self {
        self.items
            .push(SubmenuEntry::Leaf(MenuItem::new(id, label)));
        self
    }

    pub fn group(mut self, group_label: impl Into<String>, children: Vec<MenuItem>) -> Self {
        self.items
            .push(SubmenuEntry::Branch(group_label.into(), children));
        self
    }

    pub fn view(self) -> Overlay {
        let mut menu = Overlay::dropdown(self.key, self.label);
        for entry in self.items {
            match entry {
                SubmenuEntry::Leaf(item) => menu = menu.option(item),
                SubmenuEntry::Branch(prefix, children) => {
                    for child in children {
                        let full = format!("{prefix}{}{}", self.separator, child.text_ref());
                        menu = menu.option(child.text(full));
                    }
                }
            }
        }
        menu
    }
}

/// Anchor edge for [`Drawer`] and [`Sheet`] overlays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawerSide {
    Left,
    Right,
    Top,
    Bottom,
}

/// Edge-anchored modal drawer built on [`Overlay::dialog`] with lazy content and customizable close label.
pub struct Drawer {
    key: &'static str,
    trigger: String,
    title: String,
    side: DrawerSide,
    close_label: String,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
    content: Option<Box<dyn Fn() -> Column>>,
}

impl Drawer {
    pub fn new(
        key: &'static str,
        trigger: impl Into<String>,
        title: impl Into<String>,
        side: DrawerSide,
    ) -> Self {
        Self {
            key,
            trigger: trigger.into(),
            title: title.into(),
            side,
            close_label: "Close".to_owned(),
            glass: None,
            blur: None,
            content: None,
        }
    }

    pub fn side(&self) -> DrawerSide {
        self.side
    }

    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = label.into();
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

    pub fn content(mut self, build: impl Fn() -> Column + 'static) -> Self {
        self.content = Some(Box::new(build));
        self
    }

    pub fn view(self) -> Overlay {
        let mut ov = Overlay::dialog(self.key, self.trigger, self.title)
            .option(MenuItem::new(0, self.close_label));
        if let Some(glass) = self.glass {
            ov = ov.liquid_glass(glass);
        } else if let Some(blur) = self.blur {
            ov = ov.backdrop(blur);
        }
        if let Some(build) = self.content {
            ov = ov.content(move || build());
        }
        ov
    }
}

/// Anchored side/bottom sheet modal built on [`Overlay::dialog`] with title, description,
/// lazy rich content, and customizable close/confirm actions.
pub struct Sheet {
    key: &'static str,
    trigger: String,
    title: String,
    description: String,
    side: DrawerSide,
    close_label: String,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
    content: Option<Box<dyn Fn() -> Column>>,
}

impl Sheet {
    pub fn new(
        key: &'static str,
        trigger: impl Into<String>,
        title: impl Into<String>,
        side: DrawerSide,
    ) -> Self {
        Self {
            key,
            trigger: trigger.into(),
            title: title.into(),
            description: String::new(),
            side,
            close_label: "Done".to_owned(),
            glass: None,
            blur: None,
            content: None,
        }
    }

    pub fn side(&self) -> DrawerSide {
        self.side
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }

    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = label.into();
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

    pub fn content(mut self, build: impl Fn() -> Column + 'static) -> Self {
        self.content = Some(Box::new(build));
        self
    }

    pub fn view(self) -> Overlay {
        let prompt = if self.description.is_empty() {
            self.title
        } else {
            format!("{}: {}", self.title, self.description)
        };
        let mut ov = Overlay::dialog(self.key, self.trigger, prompt)
            .option(MenuItem::new(0, self.close_label));
        if let Some(glass) = self.glass {
            ov = ov.liquid_glass(glass);
        } else if let Some(blur) = self.blur {
            ov = ov.backdrop(blur);
        }
        if let Some(build) = self.content {
            ov = ov.content(move || build());
        }
        ov
    }
}

/// Rich preview card anchored to a trigger built on [`Overlay::popover`].
pub struct HoverCard {
    key: &'static str,
    trigger: String,
    body: String,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
    content: Option<Box<dyn Fn() -> Column>>,
}

impl HoverCard {
    pub fn new(key: &'static str, trigger: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            key,
            trigger: trigger.into(),
            body: body.into(),
            glass: None,
            blur: None,
            content: None,
        }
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

    pub fn content(mut self, build: impl Fn() -> Column + 'static) -> Self {
        self.content = Some(Box::new(build));
        self
    }

    pub fn view(self) -> Overlay {
        let mut ov = Overlay::popover(self.key, self.trigger, self.body);
        if let Some(glass) = self.glass {
            ov = ov.liquid_glass(glass);
        } else if let Some(blur) = self.blur {
            ov = ov.backdrop(blur);
        }
        if let Some(build) = self.content {
            ov = ov.content(move || build());
        }
        ov
    }
}

/// Accessible determinate radial circular progress ring (`0..=100%`) with customizable
/// diameter, ring thickness, active/track colors, centered percentage readout, and optional badge.
pub struct CircularProgress {
    scope: &'static str,
    label: String,
    percent: i32,
    size: u16,
    thickness: u8,
    fill: Option<Color>,
    track: Option<Color>,
    show_percent: bool,
    show_percent_badge: bool,
    badge_variant: BadgeVariant,
}

impl CircularProgress {
    pub fn new(scope: &'static str, label: impl Into<String>, percent: i32) -> Self {
        Self {
            scope,
            label: label.into(),
            percent: percent.clamp(0, 100),
            size: 56,
            thickness: 5,
            fill: None,
            track: None,
            show_percent: true,
            show_percent_badge: false,
            badge_variant: BadgeVariant::Accent,
        }
    }

    /// Override outer ring diameter in logical pixels (`32..=128`, default `56`).
    pub fn size(mut self, pixels: u16) -> Self {
        self.size = pixels.clamp(32, 128);
        self
    }

    /// Override ring stroke thickness in logical pixels (`2..=14`, default `5`).
    pub fn thickness(mut self, pixels: u8) -> Self {
        self.thickness = pixels.clamp(2, 14);
        self
    }

    /// Override the active arc color (defaults to theme `accent`).
    pub fn fill(mut self, color: Color) -> Self {
        self.fill = Some(color);
        self
    }

    /// Override the background ring track color (defaults to theme `border_subtle`).
    pub fn track(mut self, color: Color) -> Self {
        self.track = Some(color);
        self
    }

    /// Show or hide the centered percentage readout inside the ring (default `true`).
    pub fn show_percent(mut self, show: bool) -> Self {
        self.show_percent = show;
        self
    }

    /// Show an optional trailing percentage badge beside the ring label.
    pub fn show_percent_badge(mut self, show: bool) -> Self {
        self.show_percent_badge = show;
        self
    }

    pub fn badge_variant(mut self, variant: BadgeVariant) -> Self {
        self.badge_variant = variant;
        self.show_percent_badge = true;
        self
    }

    pub fn view(self) -> Row {
        let pct_text = format!("{}%", self.percent);
        let mut row = Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, 12)
            .ring_progress(
                Label::themed("ring", pct_text.clone()),
                self.percent as u8,
                self.size,
                self.thickness,
                self.fill,
                self.track,
                self.show_percent,
            )
            .width(Width::Content)
            .label(Label::themed("label", self.label).tone(LabelTone::Body));
        if self.show_percent_badge {
            row = row
                .badge(Badge::new("percent", pct_text).variant(self.badge_variant))
                .width(Width::Content);
        }
        row
    }
}

/// Deterministic coupled-axis aspect-ratio container computing `height = width * ratio_h / ratio_w`.
pub struct AspectRatioContainer {
    scope: &'static str,
    width: i32,
    ratio_w: u16,
    ratio_h: u16,
    content: Column,
}

impl AspectRatioContainer {
    pub fn new(
        scope: &'static str,
        width: i32,
        ratio_w: u16,
        ratio_h: u16,
        content: Column,
    ) -> Option<Self> {
        if width <= 0 || ratio_w == 0 || ratio_h == 0 {
            return None;
        }
        Some(Self {
            scope,
            width,
            ratio_w,
            ratio_h,
            content,
        })
    }

    /// Resolved logical bounding rectangle for this aspect ratio.
    pub fn resolved_rect(&self) -> Rect {
        let height = ((i64::from(self.width) * i64::from(self.ratio_h)) / i64::from(self.ratio_w))
            .clamp(1, i64::from(i32::MAX)) as i32;
        Rect::new(0, 0, self.width, height)
    }

    pub fn view(self) -> Column {
        let rect = self.resolved_rect();
        Column::new(self.scope, rect)
            .spacing(0, 0)
            .column(self.content)
    }
}

// ============================================================================
// 3. Popular shadcn / Tailwind Ergonomic Components (100% Customizable)
// ============================================================================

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

/// Semantic tone for [`Callout`] and [`Banner`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalloutTone {
    Info,
    Success,
    Warning,
    Danger,
}

impl CalloutTone {
    fn badge_variant(self) -> BadgeVariant {
        match self {
            Self::Info => BadgeVariant::Accent,
            Self::Success => BadgeVariant::Success,
            Self::Warning => BadgeVariant::Warning,
            Self::Danger => BadgeVariant::Danger,
        }
    }

    fn default_tag(self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::Success => "Success",
            Self::Warning => "Warning",
            Self::Danger => "Alert",
        }
    }
    fn default_icon(self) -> IconKind {
        match self {
            Self::Info => IconKind::Info,
            Self::Success => IconKind::CheckCircle,
            Self::Warning => IconKind::AlertTriangle,
            Self::Danger => IconKind::AlertCircle,
        }
    }

    fn icon_color(self) -> Color {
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
            .size(self.size);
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

/// Full-width status banner with semantic icon, tone badge, message, optional action, and dismiss button.
pub struct Banner {
    scope: &'static str,
    message: String,
    tone: CalloutTone,
    icon: Option<IconSource>,
    show_icon: bool,
    action: Option<Button>,
    dismiss_label: Option<String>,
    surface: Option<SurfaceStyle>,
    card_style: Option<CardStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
}

impl Banner {
    pub fn new(scope: &'static str, message: impl Into<String>) -> Self {
        Self {
            scope,
            message: message.into(),
            tone: CalloutTone::Info,
            icon: None,
            show_icon: true,
            action: None,
            dismiss_label: Some("Dismiss".to_owned()),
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

    /// Override the leading semantic icon (`IconKind`, `VectorIcon`, or `RgbaImage`).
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

    pub fn action(mut self, button: Button) -> Self {
        self.action = Some(button);
        self
    }

    pub fn dismiss_label(mut self, label: impl Into<String>) -> Self {
        self.dismiss_label = Some(label.into());
        self
    }

    pub fn non_dismissible(mut self) -> Self {
        self.dismiss_label = None;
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
        let mut row = Row::new("banner_row").align(Align::Center).spacing(0, 8);
        if self.show_icon {
            let icon_src = self.icon.unwrap_or_else(|| {
                IconSource::BuiltinStyled(
                    self.tone.default_icon(),
                    IconStyle::new().size(16).color(self.tone.icon_color()),
                )
            });
            row = row
                .icon(Icon::from_source("tone_icon", "", icon_src))
                .width(Width::Fixed(18));
        }
        row = row
            .badge(Badge::new("tone", self.tone.default_tag()).variant(self.tone.badge_variant()))
            .width(Width::Content)
            .label(Label::themed("message", self.message.clone()).wrap());
        if let Some(btn) = self.action {
            row = row.button(btn).width(Width::Content);
        }
        if let Some(dismiss) = self.dismiss_label {
            row = row
                .button(
                    Button::themed("dismiss", dismiss)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact),
                )
                .width(Width::Content);
        }
        let mut card = Card::new(
            self.message,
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

/// Section header pairing title, optional subtitle, and optional trailing action button.
pub struct SectionHeader {
    scope: &'static str,
    title: String,
    subtitle: Option<String>,
    action: Option<Button>,
    title_style: Option<TextStyle>,
}

impl SectionHeader {
    pub fn new(scope: &'static str, title: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            subtitle: None,
            action: None,
            title_style: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn action(mut self, button: Button) -> Self {
        self.action = Some(button);
        self
    }

    pub fn title_style(mut self, style: TextStyle) -> Self {
        self.title_style = Some(style);
        self
    }

    pub fn view(self) -> Row {
        let mut t = Label::themed("title", self.title).tone(LabelTone::Subheading);
        if let Some(s) = self.title_style {
            t = t.text_style(s);
        }
        let mut left = Column::nested("text").spacing(0, 2).label(t);
        if let Some(sub) = self.subtitle {
            left = left.label(Label::themed("subtitle", sub).tone(LabelTone::Muted));
        }
        let mut row = Row::new(self.scope)
            .keyed(scope_item(self.scope))
            .align(Align::Center)
            .spacing(0, 8)
            .column(left);
        if let Some(btn) = self.action {
            row = row.button(btn).width(Width::Content);
        }
        row
    }
}

/// Form field wrapper adding customizable label, helper description, and inline error text.
pub struct FieldGroup {
    scope: &'static str,
    label: String,
    description: Option<String>,
    error: Option<String>,
    error_color: Option<Color>,
}

impl FieldGroup {
    pub fn new(scope: &'static str, label: impl Into<String>) -> Self {
        Self {
            scope,
            label: label.into(),
            description: None,
            error: None,
            error_color: None,
        }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn error(mut self, text: impl Into<String>) -> Self {
        self.error = Some(text.into());
        self
    }

    pub fn error_color(mut self, color: Color) -> Self {
        self.error_color = Some(color);
        self
    }

    pub fn view(self, control: Column) -> Column {
        let mut col = Column::nested(self.scope)
            .spacing(0, 4)
            .label(Label::themed("field_label", self.label).tone(LabelTone::Caption));
        if let Some(desc) = self.description {
            col = col.label(
                Label::themed("description", desc)
                    .tone(LabelTone::Muted)
                    .wrap(),
            );
        }
        col = col.column(control);
        if let Some(err) = self.error {
            let mut l = Label::themed("error", err).tone(LabelTone::Caption);
            if let Some(c) = self.error_color {
                l = l.color(c);
            }
            col = col.label(l);
        }
        col
    }
}

/// Aligned key-value display row with customizable key and value typography.
pub struct KeyValue {
    scope: &'static str,
    key_text: String,
    value_text: String,
    key_style: Option<TextStyle>,
    value_style: Option<TextStyle>,
    gap: i32,
}

impl KeyValue {
    pub fn new(
        scope: &'static str,
        key_text: impl Into<String>,
        value_text: impl Into<String>,
    ) -> Self {
        Self {
            scope,
            key_text: key_text.into(),
            value_text: value_text.into(),
            key_style: None,
            value_style: None,
            gap: 12,
        }
    }

    pub fn key_style(mut self, style: TextStyle) -> Self {
        self.key_style = Some(style);
        self
    }

    pub fn value_style(mut self, style: TextStyle) -> Self {
        self.value_style = Some(style);
        self
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Row {
        let mut k = Label::themed("key", self.key_text).tone(LabelTone::Muted);
        if let Some(s) = self.key_style {
            k = k.text_style(s);
        }
        let mut v = Label::themed("value", self.value_text).tone(LabelTone::Body);
        if let Some(s) = self.value_style {
            v = v.text_style(s);
        }
        Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, self.gap)
            .label(k)
            .label(v)
    }
}
