use super::scope_item;
use crate::{
    Align, Badge, BadgeVariant, Color, Column, Label, LabelTone, MenuItem, Overlay, PasswordInput,
    Rect, Row, SelectOption, Slider, Stack, TextAlign, TextInput, TextStyle, Width,
};
use std::ops::RangeInclusive;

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

    /// Show evenly spaced tick marks beneath the shared track (`2..=25`).
    pub fn ticks(mut self, count: u8) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.ticks(count);
        self
    }

    /// Override tick mark color along the shared track.
    pub fn tick_color(mut self, color: Color) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.tick_color(color);
        self
    }

    /// Show a floating value pill above the active thumb when hovered, focused, or dragged.
    pub fn show_value_bubble(mut self, show: bool) -> Self {
        let v = self.visual.get_or_insert_with(Default::default);
        v.style = v.style.show_value_bubble(show);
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

/// Build a dropdown with keyed branches and ordinary menu commands.
/// Labels added with [`Self::group`] retain the flat path presentation.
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

    /// Add a nested panel. Right arrow or activation opens it. Left arrow or
    /// Escape closes it. Selecting a leaf reports its key to the root menu.
    pub fn branch(mut self, id: u64, label: impl Into<String>, children: Vec<MenuItem>) -> Self {
        self.items
            .push(SubmenuEntry::Leaf(MenuItem::submenu(id, label, children)));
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
