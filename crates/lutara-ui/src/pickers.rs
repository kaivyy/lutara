//! Bounded calendar and time controls. The caller commits changes.
use crate::{
    Align, Button, ButtonSize, ButtonVariant, Column, ElementId, Label, LabelTone, MenuItem,
    Overlay, Row, Width,
};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

pub(crate) fn month_length(year: u16, month: u8) -> Option<u8> {
    if !(1..=9999).contains(&year) {
        return None;
    }
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    Some(match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    })
}

/// A valid civil day in the proleptic Gregorian calendar, years 1 through 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date(u16, u8, u8);
impl Date {
    pub fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        (1..=month_length(year, month)?)
            .contains(&day)
            .then_some(Self(year, month, day))
    }
    pub fn parts(self) -> (u16, u8, u8) {
        (self.0, self.1, self.2)
    }
    fn shift(self, delta: i32) -> Option<Self> {
        let index = (i32::from(self.0) - 1) * 12 + i32::from(self.1) - 1 + delta;
        if !(0..9999 * 12).contains(&index) {
            return None;
        }
        let y = (index / 12 + 1) as u16;
        let m = (index % 12 + 1) as u8;
        Self::new(y, m, self.2.min(month_length(y, m)?))
    }
    fn monday_offset(self) -> u8 {
        let y = u32::from(self.0) - 1;
        let prior: u32 = (1..self.1)
            .map(|m| u32::from(month_length(self.0, m).unwrap()))
            .sum();
        ((y * 365 + y / 4 - y / 100 + y / 400 + prior) % 7) as u8
    }
}

/// Navigation is independent of the application's committed selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateChange {
    Browse(Date),
    Select(Date),
}

/// Monday-first month view. Tab moves between buttons, Space or Enter activates.
pub struct DatePicker {
    scope: &'static str,
    visible: Date,
    start: Date,
    end: Date,
}
impl DatePicker {
    pub fn new(scope: &'static str, selected: Date) -> Self {
        Self {
            scope,
            visible: selected,
            start: selected,
            end: selected,
        }
    }
    pub fn month(mut self, visible: Date) -> Self {
        self.visible = visible;
        self
    }
    /// A closed interval. Reverse endpoints are normalized for display.
    pub fn range(mut self, other: Date) -> Self {
        self.end = self.start.max(other);
        self.start = self.start.min(other);
        self
    }
    /// Interpret a fresh button activation routed to this picker.
    pub fn change(&self, id: ElementId) -> Option<DateChange> {
        if id.scope() != self.scope {
            return None;
        }
        match id.key() {
            "previous_month" => Some(DateChange::Browse(self.visible.shift(-1)?)),
            "next_month" => Some(DateChange::Browse(self.visible.shift(1)?)),
            "day" => {
                let n = id.item()?;
                let d = Date::new(self.visible.0, self.visible.1, (n % 100) as u8)?;
                (d.code() == n).then_some(DateChange::Select(d))
            }
            _ => None,
        }
    }
    pub fn view(&self) -> Column {
        let date = self.visible;
        let (year, month, _) = date.parts();
        let mut calendar = Column::nested(self.scope).keyed(0).spacing(0, 5);
        let nav = |key, label, delta| {
            Button::themed(key, label)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Compact)
                .disabled(date.shift(delta).is_none())
        };
        calendar = calendar.row(
            Row::new(self.scope)
                .keyed(1)
                .align(Align::Center)
                .spacing(0, 8)
                .button(nav("previous_month", "Previous", -1))
                .width(Width::Content)
                .column(
                    Column::nested("caption")
                        .spacing(0, 0)
                        .align(Align::Center)
                        .label(
                            Label::themed(
                                "month",
                                format!("{} {year}", MONTHS[month as usize - 1]),
                            )
                            .tone(LabelTone::Subheading),
                        )
                        .width(Width::Content),
                )
                .button(nav("next_month", "Next", 1))
                .width(Width::Content),
        );
        let mut names = Row::new("weekdays").keyed(2).spacing(0, 4);
        for day in DAYS {
            names = names.column(
                Column::nested(day)
                    .spacing(0, 0)
                    .align(Align::Center)
                    .label(Label::themed(day, day).tone(LabelTone::Muted))
                    .width(Width::Content),
            )
        }
        calendar = calendar.row(names);
        let offset = date.monday_offset();
        let last = month_length(year, month).unwrap();
        for week in 0..(offset + last).div_ceil(7) {
            let mut row = Row::new("week").keyed(week.into()).spacing(0, 4);
            for (i, key) in DAYS.iter().enumerate() {
                let pos = week * 7 + i as u8;
                row = if pos < offset || pos >= offset + last {
                    row.label(Label::themed(key, ""))
                } else {
                    let d = Date(year, month, pos - offset + 1);
                    let variant = if d == self.start || d == self.end {
                        ButtonVariant::Primary
                    } else if (self.start..self.end).contains(&d) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    };
                    row.column(
                        Column::nested(self.scope)
                            .keyed(d.code())
                            .spacing(0, 0)
                            .button(
                                Button::themed("day", d.2.to_string())
                                    .size(ButtonSize::Compact)
                                    .variant(variant),
                            ),
                    )
                };
            }
            calendar = calendar.row(row)
        }
        calendar
    }
}
impl Date {
    fn code(self) -> u64 {
        u64::from(self.0) * 10000 + u64::from(self.1) * 100 + u64::from(self.2)
    }
}

impl Row {
    /// Direct 24-hour entry and a small preset menu. The menu key is minutes since midnight.
    pub fn time_choices(
        scope: &'static str,
        hour: u8,
        minute: u8,
        times: &[(u8, u8)],
    ) -> Option<Self> {
        if times.is_empty() || times.len() > 6 {
            return None;
        }
        let mut menu = Overlay::dropdown("times", "Presets");
        for (i, &(h, m)) in times.iter().enumerate() {
            if h > 23 || m > 59 || times[..i].contains(&(h, m)) {
                return None;
            }
            menu = menu.option(MenuItem::new(
                u64::from(h) * 60 + u64::from(m),
                format!("{h:02}:{m:02}"),
            ));
        }
        Some(
            Self::time_picker(scope, hour, minute)?
                .align(Align::End)
                .overlay(menu)
                .width(Width::Content),
        )
    }
}

/// Small searchable choice set. For large sources use List::checklist directly.
/// Rows are (stable ID, name, checked, disabled). Change the supplied values
/// only after accepting checkbox_change or take_text_change.
pub struct MultiSelect<'a> {
    scope: &'static str,
    label: &'a str,
    options: &'a [(u64, &'a str, bool, bool)],
}
impl<'a> MultiSelect<'a> {
    /// Reject duplicate IDs and more than 128 options.
    pub fn new(
        scope: &'static str,
        label: &'a str,
        options: &'a [(u64, &'a str, bool, bool)],
    ) -> Option<Self> {
        if options.len() > 128
            || options
                .iter()
                .enumerate()
                .any(|(i, x)| options[..i].iter().any(|y| x.0 == y.0))
        {
            return None;
        }
        Some(Self {
            scope,
            label,
            options,
        })
    }
    /// Reset offset when accepting a new query. Uncheck a result to remove it.
    pub fn view(&self, query: &str, offset: i32) -> Column {
        let count = self.options.iter().filter(|v| v.2).count();
        let needle = query.to_lowercase();
        let matches: Vec<_> = self
            .options
            .iter()
            .filter(|x| needle.is_empty() || x.1.to_lowercase().contains(&needle))
            .collect();
        let content = Column::nested("options")
            .keyed(0)
            .spacing(0, 8)
            .row(Row::search_field(self.scope, self.label, query).keyed(1))
            .label(
                Label::themed(
                    "summary",
                    format!("{count} selected  ·  {} results", matches.len()),
                )
                .tone(LabelTone::Caption),
            );
        let group = Column::nested(self.scope).keyed(0).spacing(0, 0);
        if matches.is_empty() {
            return group.column(content);
        }
        group.column(content.scroll_area(
            crate::List::new("results", self.label, 144, matches.len(), 36, offset).checklist(
                |i| {
                    let &(id, name, checked, disabled) = matches[i];
                    (id, name.to_owned(), checked, disabled)
                },
            ),
        ))
    }
}

/// App-owned inclusive selection. A second click completes the interval,
/// even when it precedes the anchor. The next click starts a new interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateRange {
    Anchor(Date),
    Complete { start: Date, end: Date },
}

impl DateRange {
    pub fn select(self, day: Date) -> Self {
        match self {
            Self::Anchor(first) => Self::Complete {
                start: first.min(day),
                end: first.max(day),
            },
            Self::Complete { .. } => Self::Anchor(day),
        }
    }

    /// Display the selection while browsing an independently chosen month.
    pub fn picker(self, scope: &'static str, visible: Date) -> DatePicker {
        match self {
            Self::Anchor(day) => DatePicker::new(scope, day),
            Self::Complete { start, end } => DatePicker::new(scope, start).range(end),
        }
        .month(visible)
    }
}

impl Row {
    /// A query field and independently focusable results menu. Accept text
    /// proposals on "query" and menu_change on "matches". At most six hits
    /// are mounted. Return None for duplicate IDs or more than 128 sources.
    pub fn suggestions(
        scope: &'static str,
        label: &str,
        query: &str,
        items: &[(u64, &str)],
    ) -> Option<Self> {
        if items.len() > 128 {
            return None;
        }
        let mut keys = std::collections::HashSet::with_capacity(items.len());
        let needle = query.to_lowercase();
        let mut menu = Overlay::dropdown("matches", "Matches");
        let mut count = 0;
        for &(id, text) in items {
            if !keys.insert(id) {
                return None;
            }
            if count < 6 && (needle.is_empty() || text.to_lowercase().contains(&needle)) {
                menu = menu.option(MenuItem::new(id, text));
                count += 1;
            }
        }
        Some(
            Self::new(scope)
                .spacing(0, 8)
                .align(Align::End)
                .text_input(crate::TextInput::search("query", label, query))
                .overlay(menu.disabled(count == 0))
                .width(Width::Content),
        )
    }
}
