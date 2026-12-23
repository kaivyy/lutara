use super::scope_item;
use crate::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle,
    Color, Column, Icon, IconKind, Label, LabelTone, List, MenuItem, Overlay, ProgressBar, Row,
    SurfaceStyle, TabStyle, TextAlign, TextInput, TextStyle, Width,
};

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
    stretch: bool,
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
            stretch: false,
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

    /// Enable directional fast-leading / slow-trailing elastic spring stretch on pill and
    /// underline indicators under `Ui::set_transitions(true)` (underline tabs stretch by default).
    pub fn stretch_indicator(mut self, enabled: bool) -> Self {
        self.stretch = enabled;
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

    fn build_buttons(
        self,
        vertical: bool,
    ) -> (
        &'static str,
        String,
        &'static str,
        Option<i32>,
        Option<i32>,
        Vec<Button>,
    ) {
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
        let buttons = self
            .items
            .into_iter()
            .map(|(key, label, disabled)| {
                let is_active = key == self.selected;
                let mut btn = Button::themed(key, label).disabled(disabled);
                if vertical {
                    btn = btn.align(TextAlign::Start);
                }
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
                    if self.stretch && !has_fx {
                        btn = btn.stretch_tab(true);
                    }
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
            })
            .collect();
        (
            self.scope,
            self.label,
            self.selected,
            self.padding,
            self.gap,
            buttons,
        )
    }

    pub fn view(self) -> Row {
        let (scope, label, selected, padding, gap, buttons) = self.build_buttons(false);
        let row = Row::tabs(scope, label, selected, buttons);
        if padding.is_some() || gap.is_some() {
            row.spacing(padding.unwrap_or(0), gap.unwrap_or(4))
        } else {
            row
        }
    }

    /// Build a vertical tab rail preserving [`Role::TabList`](crate::Role::TabList),
    /// `ArrowUp`/`ArrowDown`/`Home`/`End` traversal, and full `TabStyle`/glass customization.
    pub fn view_vertical(self) -> Column {
        let (scope, label, selected, padding, gap, buttons) = self.build_buttons(true);
        let col = Column::tabs(scope, label, selected, buttons);
        if padding.is_some() || gap.is_some() {
            col.spacing(padding.unwrap_or(0), gap.unwrap_or(4))
        } else {
            col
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
