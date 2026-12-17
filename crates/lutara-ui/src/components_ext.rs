//! Beginner-friendly canonical component builders, completed catalog components,
//! and customizable compositions built strictly on Lutara's shared layout, overlay,
//! input, and semantics engine with zero external dependencies.

use crate::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle,
    Color, Column, Icon, IconKind, Label, LabelTone, List, MenuItem, NumericInput, Overlay,
    PasswordInput, ProgressBar, Rect, Row, SelectOption, Slider, SurfaceStyle, TabStyle, TextInput,
    TextStyle, Width,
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
    items: Vec<(&'static str, String, bool)>,
}

impl Tabs {
    pub fn new(scope: &'static str, selected: &'static str) -> Self {
        Self {
            scope,
            label: scope.to_owned(),
            selected,
            style: None,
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
        let buttons = self.items.into_iter().map(|(key, label, disabled)| {
            let mut btn = Button::themed(key, label).disabled(disabled);
            match style {
                TabStyle::Segmented => {
                    btn = btn
                        .variant(if key == self.selected {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ButtonSize::Compact);
                }
                TabStyle::Panel => {
                    btn = btn
                        .variant(if key == self.selected {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ButtonSize::Compact);
                }
                TabStyle::Underline => {}
            }
            btn
        });
        Row::tabs(self.scope, self.label, self.selected, buttons)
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn view(self) -> Overlay {
        Overlay::dialog(self.key, self.trigger, self.prompt)
            .option(MenuItem::new(0, self.cancel_label))
            .option(MenuItem::new(1, self.confirm_label))
            .disabled(self.disabled)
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

/// Bounded one-time-passcode input (`4..=8` single-character slots) with optional
/// sensitive masking (`PasswordInput`) and safe paste sanitization.
pub struct OtpInput {
    scope: &'static str,
    digits: usize,
    value: String,
    label_prefix: String,
    masked: bool,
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
        let mut row = Row::new(self.scope).spacing(0, self.gap);
        for (i, &key) in OTP_SLOT_KEYS.iter().take(self.digits).enumerate() {
            let slot_val = chars.get(i).map(|c| c.to_string()).unwrap_or_default();
            let slot_label = format!("{} {}", self.label_prefix, i + 1);
            if self.masked {
                row = row.password_input(
                    PasswordInput::new(key, slot_label, slot_val).disabled(self.disabled),
                );
            } else {
                row = row.text_input(
                    TextInput::new(key, slot_label, slot_val)
                        .placeholder("•")
                        .disabled(self.disabled),
                );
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

/// Customizable dual-bound range slider with a shared interval indicator bar plus
/// independently keyboard-accessible lower and upper thumbs (`lower` & `upper` keys).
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

    pub fn view(self) -> Column {
        let span = (i64::from(self.max) - i64::from(self.min)).max(1);
        let coverage = (((i64::from(self.high) - i64::from(self.low)) * 100) / span) as i32;
        let lower = if self.high == self.min {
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
        };
        let upper = if self.low == self.max {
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
        };
        let mut col = Column::nested(self.scope).spacing(0, 6);
        if self.show_interval_bar {
            col = col.progress_bar(ProgressBar::new(
                "interval",
                format!(
                    "{}: {} {} {}",
                    self.label, self.low, self.summary_sep, self.high
                ),
                coverage,
            ));
        }
        col.slider(lower).slider(upper)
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

    pub fn content(mut self, build: impl Fn() -> Column + 'static) -> Self {
        self.content = Some(Box::new(build));
        self
    }

    pub fn view(self) -> Overlay {
        let mut ov = Overlay::dialog(self.key, self.trigger, self.title)
            .option(MenuItem::new(0, self.close_label));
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

    pub fn content(mut self, build: impl Fn() -> Column + 'static) -> Self {
        self.content = Some(Box::new(build));
        self
    }

    pub fn view(self) -> Overlay {
        let prompt = if self.description.is_empty() {
            self.title
        } else {
            format!("{} — {}", self.title, self.description)
        };
        let mut ov = Overlay::dialog(self.key, self.trigger, prompt)
            .option(MenuItem::new(0, self.close_label));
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
    content: Option<Box<dyn Fn() -> Column>>,
}

impl HoverCard {
    pub fn new(key: &'static str, trigger: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            key,
            trigger: trigger.into(),
            body: body.into(),
            content: None,
        }
    }

    pub fn content(mut self, build: impl Fn() -> Column + 'static) -> Self {
        self.content = Some(Box::new(build));
        self
    }

    pub fn view(self) -> Overlay {
        let mut ov = Overlay::popover(self.key, self.trigger, self.body);
        if let Some(build) = self.content {
            ov = ov.content(move || build());
        }
        ov
    }
}

/// Accessible determinate circular progress readout (`0..=100%`) with customizable
/// label, ring badge readout, and deterministic `ProgressBar` semantics.
pub struct CircularProgress {
    scope: &'static str,
    label: String,
    percent: i32,
    show_percent_badge: bool,
    badge_variant: BadgeVariant,
}

impl CircularProgress {
    pub fn new(scope: &'static str, label: impl Into<String>, percent: i32) -> Self {
        Self {
            scope,
            label: label.into(),
            percent: percent.clamp(0, 100),
            show_percent_badge: true,
            badge_variant: BadgeVariant::Accent,
        }
    }

    pub fn show_percent_badge(mut self, show: bool) -> Self {
        self.show_percent_badge = show;
        self
    }

    pub fn badge_variant(mut self, variant: BadgeVariant) -> Self {
        self.badge_variant = variant;
        self
    }

    pub fn view(self) -> Row {
        let mut row = Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, 8)
            .progress_bar(ProgressBar::new("ring", self.label, self.percent));
        if self.show_percent_badge {
            row = row
                .badge(
                    Badge::new("percent", format!("{}%", self.percent)).variant(self.badge_variant),
                )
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
            row = row
                .button(
                    Button::themed(key, label)
                        .variant(variant)
                        .size(self.size)
                        .disabled(disabled),
                )
                .width(Width::Content);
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
}

/// Highlighted callout / alert card with customizable tone, tag, title, body, and surface style.
pub struct Callout {
    scope: &'static str,
    title: String,
    message: String,
    tone: CalloutTone,
    tag_label: Option<String>,
    surface: Option<SurfaceStyle>,
    card_style: Option<CardStyle>,
}

impl Callout {
    pub fn new(scope: &'static str, title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            message: message.into(),
            tone: CalloutTone::Info,
            tag_label: None,
            surface: None,
            card_style: None,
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

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = Some(surface);
        self
    }

    pub fn card_style(mut self, style: CardStyle) -> Self {
        self.card_style = Some(style);
        self
    }

    pub fn view(self) -> Card {
        let tag = self
            .tag_label
            .unwrap_or_else(|| self.tone.default_tag().to_owned());
        let inner = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(14, 6)
            .row(
                Row::new("header")
                    .align(Align::Center)
                    .spacing(0, 8)
                    .badge(Badge::new("tone", tag).variant(self.tone.badge_variant()))
                    .width(Width::Content)
                    .label(Label::themed("title", self.title.clone()).tone(LabelTone::Body)),
            )
            .label(
                Label::themed("message", self.message)
                    .tone(LabelTone::Muted)
                    .wrap(),
            );
        let mut card = Card::new(self.title, inner).style(
            self.card_style
                .unwrap_or_else(|| CardStyle::new().elevation(0).radius(10)),
        );
        if let Some(sf) = self.surface {
            card = card.surface(sf);
        }
        card
    }
}

const RATING_KEYS: [&str; 10] = ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10"];

/// Interactive discrete rating bar (`1..=10` steps) with customizable filled/empty symbols.
pub struct Rating {
    scope: &'static str,
    label: String,
    value: u8,
    max: u8,
    filled_symbol: String,
    empty_symbol: String,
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
            filled_symbol: "*".to_owned(),
            empty_symbol: "-".to_owned(),
            disabled: false,
        })
    }

    pub fn symbols(mut self, filled: impl Into<String>, empty: impl Into<String>) -> Self {
        self.filled_symbol = filled.into();
        self.empty_symbol = empty.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn view(self) -> Row {
        let mut row = Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, 4)
            .label(Label::themed("label", self.label).tone(LabelTone::Caption))
            .width(Width::Content);
        for (idx, &key) in RATING_KEYS.iter().take(usize::from(self.max)).enumerate() {
            let active = (idx as u8) < self.value;
            let sym = if active {
                self.filled_symbol.clone()
            } else {
                self.empty_symbol.clone()
            };
            let variant = if active {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            };
            row = row
                .button(
                    Button::themed(key, sym)
                        .variant(variant)
                        .size(ButtonSize::Compact)
                        .disabled(self.disabled),
                )
                .width(Width::Content);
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
                        .size(ButtonSize::Compact),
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

/// Stateful copy-to-clipboard button with customizable idle/copied text and button style.
pub struct CopyButton {
    key: &'static str,
    copied: bool,
    idle_label: String,
    copied_label: String,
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
        let text = if self.copied {
            self.copied_label
        } else {
            self.idle_label
        };
        let mut btn = Button::themed(self.key, text)
            .variant(self.variant)
            .size(self.size);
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
}

impl ActionBar {
    pub fn new(scope: &'static str, summary: impl Into<String>) -> Self {
        Self {
            scope,
            summary: summary.into(),
            actions: Vec::new(),
            surface: None,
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
        if let Some(sf) = self.surface {
            card = card.surface(sf);
        }
        card
    }
}

/// Full-width status banner with tone badge, message, optional action, and dismiss button.
pub struct Banner {
    scope: &'static str,
    message: String,
    tone: CalloutTone,
    action: Option<Button>,
    dismiss_label: Option<String>,
    surface: Option<SurfaceStyle>,
}

impl Banner {
    pub fn new(scope: &'static str, message: impl Into<String>) -> Self {
        Self {
            scope,
            message: message.into(),
            tone: CalloutTone::Info,
            action: None,
            dismiss_label: Some("Dismiss".to_owned()),
            surface: None,
        }
    }

    pub fn tone(mut self, tone: CalloutTone) -> Self {
        self.tone = tone;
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

    pub fn view(self) -> Card {
        let mut row = Row::new("banner_row")
            .align(Align::Center)
            .spacing(0, 8)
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
