//! Small compositions. Every child retains its ordinary input and semantic role.
use super::{
    Button, Column, Label, List, MenuItem, NumericInput, Overlay, Row, Slider, TextInput, Width,
};
use crate::{ButtonVariant, LabelTone};
use std::ops::RangeInclusive;

impl TextInput {
    /// A labelled query with a replaceable hint. Filtering stays with the caller.
    pub fn search(key: &'static str, label: impl Into<String>, query: impl Into<String>) -> Self {
        Self::new(key, label, query).placeholder("Search…")
    }
}

impl Row {
    /// One-based page navigation. Listen for the scoped previous and next keys.
    /// Empty collections display 0 of 0. Out-of-range pages are clamped for display.
    pub fn pagination(scope: &'static str, page: usize, pages: usize) -> Self {
        let page = page.max(1).min(pages);
        Self::new(scope)
            .align(super::Align::Center)
            .spacing(0, 8)
            .button(
                Button::themed("previous", "Previous")
                    .variant(ButtonVariant::Outline)
                    .disabled(page <= 1),
            )
            .width(Width::Content)
            .label(Label::themed("page", format!("{page} of {pages}")))
            .width(Width::Content)
            .button(
                Button::themed("next", "Next")
                    .variant(ButtonVariant::Outline)
                    .disabled(page >= pages),
            )
            .width(Width::Content)
    }

    /// Separate numeric fields with 24-hour bounds. No timezone conversion.
    pub fn time_picker(scope: &'static str, hour: u8, minute: u8) -> Option<Self> {
        if hour >= 24 || minute >= 60 {
            return None;
        }
        Some(
            Self::new(scope)
                .spacing(0, 8)
                .numeric_input(NumericInput::new("hour", "Hour", hour.into(), 0..=23))
                .numeric_input(NumericInput::new("minute", "Minute", minute.into(), 0..=59)),
        )
    }

    /// Gregorian date fields. Revalidate the complete date before committing a
    /// proposal. Declines impossible dates instead of silently changing the day.
    pub fn date_picker(scope: &'static str, year: u16, month: u8, day: u8) -> Option<Self> {
        if !(1..=9999).contains(&year) {
            return None;
        }
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let last = match month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => return None,
        };
        if !(1..=last).contains(&day) {
            return None;
        }
        Some(
            Self::new(scope)
                .spacing(0, 8)
                .numeric_input(NumericInput::new("year", "Year", year.into(), 1..=9999))
                .numeric_input(NumericInput::new("month", "Month", month.into(), 1..=12))
                .numeric_input(NumericInput::new("day", "Day", day.into(), 1..=last.into())),
        )
    }

    /// Ordinary primary action and an independently focusable overflow menu.
    pub fn split_button(scope: &'static str, primary: Button, menu: Overlay) -> Self {
        Self::new(scope)
            .spacing(0, 4)
            .button(primary)
            .overlay(menu)
            .width(Width::Content)
    }
}

impl Column {
    /// Two independently accessible sliders with inclusive, non-crossing bounds.
    /// Accept slider_change for "lower" or "upper", then rebuild from the new pair.
    pub fn range_slider(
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
        let label = label.into();
        // A pinned endpoint has no travel. Do not advertise a false adjustable range.
        let lower = if high == min {
            Slider::new("lower", format!("{label} minimum"), low, min..=max, 1).disabled(true)
        } else {
            Slider::new("lower", format!("{label} minimum"), low, min..=high, 1)
        };
        let upper = if low == max {
            Slider::new("upper", format!("{label} maximum"), high, min..=max, 1).disabled(true)
        } else {
            Slider::new("upper", format!("{label} maximum"), high, low..=max, 1)
        };
        Some(
            Self::nested(scope)
                .spacing(0, 4)
                .slider(lower)
                .slider(upper),
        )
    }

    /// Group heading and supporting text, ready for caller-supplied fields.
    pub fn settings_group(
        scope: &'static str,
        title: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self::nested(scope)
            .spacing(0, 8)
            .label(Label::themed("heading", title).tone(LabelTone::Subheading))
            .label(
                Label::themed("detail", detail)
                    .tone(LabelTone::Muted)
                    .wrap(),
            )
    }

    /// A value with a caption and optional supporting content added by the caller.
    pub fn statistic(
        scope: &'static str,
        caption: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self::nested(scope)
            .spacing(0, 4)
            .label(Label::themed("caption", caption).tone(LabelTone::Muted))
            .label(Label::themed("value", value).tone(LabelTone::Heading))
    }
}

impl Overlay {
    /// A confirmation using the ordinary modal stack. Menu keys 0 and 1
    /// propose cancellation and confirmation. Dismissing never confirms.
    pub fn confirmation(
        key: &'static str,
        trigger: impl Into<String>,
        prompt: impl Into<String>,
        confirm: impl Into<String>,
    ) -> Self {
        Self::dialog(key, trigger, prompt)
            .option(MenuItem::new(0, "Cancel"))
            .option(MenuItem::new(1, confirm))
    }
}

impl List {
    /// Virtual checklist. Request only mounted records, identified by stable
    /// application keys. Handle checkbox_change and read the record via id.item().
    pub fn checklist(
        self,
        mut record: impl FnMut(usize) -> (u64, String, bool, bool),
    ) -> super::ScrollArea {
        self.items(|i| {
            let (id, label, checked, disabled) = record(i);
            Column::nested("choice")
                .keyed(id)
                .spacing(0, 0)
                .checkbox(super::Checkbox::new("checked", label, checked).disabled(disabled))
        })
    }

    /// Virtual key/value table. The caller supplies records in display order.
    pub fn properties(
        self,
        mut record: impl FnMut(usize) -> (u64, String, String),
    ) -> super::ScrollArea {
        self.table(|i| {
            let (id, name, value) = record(i);
            Row::new("property")
                .keyed(id)
                .spacing(0, 8)
                .label(Label::themed("name", name).tone(LabelTone::Muted))
                .label(Label::themed("value", value))
        })
    }
}

impl Row {
    /// An independently focusable query and clear action. Commit an empty query
    /// on "clear". Supplying the current value keeps the disabled state in sync.
    pub fn search_field(scope: &'static str, label: impl Into<String>, query: &str) -> Self {
        Self::new(scope)
            .align(super::Align::End)
            .spacing(0, 8)
            .text_input(TextInput::search("query", label, query))
            .button(
                Button::themed("clear", "Clear")
                    .variant(ButtonVariant::Ghost)
                    .disabled(query.is_empty()),
            )
            .width(Width::Content)
    }

    /// Named location in a finite workflow. Previous and next are application
    /// proposals. No navigation or validation takes place automatically.
    pub fn stepper(scope: &'static str, steps: &[&str], index: usize) -> Option<Self> {
        let current = steps.get(index)?;
        Some(
            Self::new(scope)
                .align(super::Align::Center)
                .spacing(0, 8)
                .button(
                    Button::themed("back", "Back")
                        .variant(ButtonVariant::Outline)
                        .disabled(index == 0),
                )
                .width(Width::Content)
                .progress_bar(super::ProgressBar::new(
                    "step",
                    *current,
                    (((index + 1) as u128 * 100) / steps.len() as u128) as i32,
                ))
                .button(Button::themed(
                    "continue",
                    if index + 1 == steps.len() {
                        "Finish"
                    } else {
                        "Continue"
                    },
                ))
                .width(Width::Content),
        )
    }
}

impl Column {
    /// Read-only action prompt using ordinary labels and a caller-styled button.
    pub fn empty_state(
        scope: &'static str,
        title: impl Into<String>,
        description: impl Into<String>,
        action: Button,
    ) -> Self {
        Self::nested(scope)
            .align(super::Align::Center)
            .spacing(16, 8)
            .label(Label::themed("title", title).tone(LabelTone::Subheading))
            .label(
                Label::themed("description", description)
                    .tone(LabelTone::Muted)
                    .wrap(),
            )
            .button(action)
            .width(Width::Content)
    }
}
