//! Bounded calendar and time controls. The caller commits changes.
use crate::{
    Action, Align, Button, ButtonSize, ButtonStyle, ButtonVariant, Column, ElementId, IconKind,
    Label, LabelTone, MenuItem, Overlay, Role, Row, TextAlign, Ui, Width,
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
    pub(crate) fn from_code(code: u64) -> Option<Self> {
        Self::new(
            u16::try_from(code / 10_000).ok()?,
            ((code / 100) % 100) as u8,
            (code % 100) as u8,
        )
    }
    pub(crate) fn add_days(mut self, days: i16) -> Option<Self> {
        for _ in 0..days.unsigned_abs() {
            let last = month_length(self.0, self.1)?;
            self = match (days.is_negative(), self.2) {
                (true, 1) => {
                    let earlier = self.shift(-1)?;
                    Self(earlier.0, earlier.1, month_length(earlier.0, earlier.1)?)
                }
                (true, day) => Self(self.0, self.1, day - 1),
                (false, day) if day == last => self.shift(1).map(|next| Self(next.0, next.1, 1))?,
                (false, day) => Self(self.0, self.1, day + 1),
            };
        }
        Some(self)
    }
    pub(crate) fn same_month(self, other: Self) -> bool {
        (self.0, self.1) == (other.0, other.1)
    }
}

/// Navigation is independent of the application's committed selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateChange {
    Browse(Date),
    Select(Date),
}

/// Monday-first calendar. Arrows move focus among displayed days.
/// Tab moves between buttons. Space or Enter activates the focused button.
/// Every visible label, month/weekday name, spacing, and button variant can be customized.
pub struct DatePicker {
    scope: &'static str,
    visible: Date,
    start: Date,
    end: Date,
    limits: Option<(Date, Date)>,
    month_count: u8,
    prev_label: String,
    next_label: String,
    custom_nav: bool,
    months: [&'static str; 12],
    weekdays: [&'static str; 7],
    day_variant: ButtonVariant,
    selected_variant: ButtonVariant,
    range_variant: ButtonVariant,
    gap: i32,
}
impl DatePicker {
    pub fn new(scope: &'static str, selected: Date) -> Self {
        Self {
            scope,
            visible: selected,
            start: selected,
            end: selected,
            limits: None,
            month_count: 1,
            prev_label: "Previous".to_owned(),
            next_label: "Next".to_owned(),
            custom_nav: false,
            months: MONTHS,
            weekdays: DAYS,
            day_variant: ButtonVariant::Ghost,
            selected_variant: ButtonVariant::Primary,
            range_variant: ButtonVariant::Secondary,
            gap: 5,
        }
    }
    pub fn month(mut self, visible: Date) -> Self {
        self.visible = visible;
        self
    }
    /// Display one to three consecutive months in a vertical stack.
    pub fn months(mut self, count: u8) -> Self {
        self.month_count = count.clamp(1, 3);
        self
    }
    /// A closed interval. Reverse endpoints are normalized for display.
    pub fn range(mut self, other: Date) -> Self {
        self.end = self.start.max(other);
        self.start = self.start.min(other);
        self
    }
    /// Restrict selection and month navigation to an inclusive interval.
    /// Existing committed values stay under application control.
    pub fn limits(mut self, a: Date, b: Date) -> Self {
        self.limits = Some((a.min(b), a.max(b)));
        self
    }

    fn allows(&self, date: Date) -> bool {
        self.limits
            .is_none_or(|(first, last)| (first..=last).contains(&date))
    }

    fn visible_date(&self) -> Date {
        self.limits.map_or(self.visible, |(first, last)| {
            self.visible.clamp(first, last)
        })
    }

    fn browse(&self, delta: i32) -> Option<Date> {
        let date = self.visible_date().shift(delta)?;
        if let Some((first, last)) = self.limits {
            let month = (date.0, date.1);
            if month < (first.0, first.1) || month > (last.0, last.1) {
                return None;
            }
        }
        Some(
            self.limits
                .map_or(date, |(first, last)| date.clamp(first, last)),
        )
    }
    fn displayed(&self, date: Date) -> bool {
        (0..self.month_count).any(|offset| {
            self.browse(i32::from(offset))
                .is_some_and(|month| month.same_month(date))
        })
    }
    /// Inspect the current dispatch for an arrow that crosses the displayed months.
    /// Accept by rebuilding with `month(date)`, then call [`Self::focus_date`].
    pub fn navigation(&self, ui: &Ui) -> Option<DateChange> {
        let (id, date) = ui.calendar_navigation?;
        (id.scope() == self.scope && self.allows(date) && !self.displayed(date))
            .then_some(DateChange::Browse(date))
    }
    /// Focus a visible, enabled day after installing this picker's view.
    pub fn focus_date(&self, ui: &mut Ui, date: Date) -> bool {
        let Some(target) = ui
            .semantics()
            .find(|node| {
                node.role == Role::Button
                    && node.id.scope() == self.scope
                    && node.id.key() == "day"
                    && node.id.item() == Some(date.code())
                    && node.actions.contains(&Action::Focus)
            })
            .map(|node| node.target)
        else {
            return false;
        };
        ui.perform(target, Action::Focus);
        true
    }
    /// Customize the previous/next month button text (e.g., localized labels).
    pub fn nav_labels(mut self, prev: impl Into<String>, next: impl Into<String>) -> Self {
        self.prev_label = prev.into();
        self.next_label = next.into();
        self.custom_nav = true;
        self
    }
    /// Override the 12 month display names (January..December).
    pub fn month_names(mut self, months: [&'static str; 12]) -> Self {
        self.months = months;
        self
    }
    /// Override the 7 Monday-first weekday column headers.
    pub fn weekday_names(mut self, weekdays: [&'static str; 7]) -> Self {
        self.weekdays = weekdays;
        self
    }
    /// Customize the button variants used for ordinary, in-range, and endpoint days.
    pub fn day_variants(
        mut self,
        ordinary: ButtonVariant,
        in_range: ButtonVariant,
        selected: ButtonVariant,
    ) -> Self {
        self.day_variant = ordinary;
        self.range_variant = in_range;
        self.selected_variant = selected;
        self
    }
    /// Override vertical spacing between calendar rows.
    pub fn row_gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }
    /// Interpret a fresh button activation routed to this picker.
    pub fn change(&self, id: ElementId) -> Option<DateChange> {
        if id.scope() != self.scope {
            return None;
        }
        match id.key() {
            "previous_month" => Some(DateChange::Browse(self.browse(-1)?)),
            "next_month" => Some(DateChange::Browse(self.browse(1)?)),
            "day" => {
                let d = Date::from_code(id.item()?)?;
                (self.displayed(d) && self.allows(d)).then_some(DateChange::Select(d))
            }
            _ => None,
        }
    }
    pub fn view(&self) -> Column {
        let date = self.visible_date();
        let (year, month, _) = date.parts();
        let mut calendar = Column::nested(self.scope).keyed(0).spacing(0, self.gap);
        let nav = |key, label: &str, icon: IconKind, delta| {
            let mut b = Button::themed(key, if self.custom_nav { label } else { "" })
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Compact)
                .disabled(self.browse(delta).is_none());
            if !self.custom_nav {
                b = b
                    .icon(icon)
                    .accessible_name(label)
                    .style(ButtonStyle::new().padding(6, 5).radius(8));
            }
            b
        };
        calendar = calendar.row(
            Row::new(self.scope)
                .keyed(1)
                .align(Align::Center)
                .spacing(0, 8)
                .button(nav(
                    "previous_month",
                    &self.prev_label,
                    IconKind::ChevronLeft,
                    -1,
                ))
                .width(Width::Content)
                .label(
                    Label::themed(
                        "month",
                        format!("{} {year}", self.months[month as usize - 1]),
                    )
                    .tone(LabelTone::Subheading)
                    .align(TextAlign::Center),
                )
                .button(nav(
                    "next_month",
                    &self.next_label,
                    IconKind::ChevronRight,
                    1,
                ))
                .width(Width::Content),
        );
        for offset in 0..self.month_count {
            let Some(date) = self.browse(i32::from(offset)) else {
                break;
            };
            if offset != 0 {
                calendar = calendar.row(
                    Row::new("month_title").keyed(date.code() / 100).label(
                        Label::themed(
                            "month",
                            format!("{} {}", self.months[date.1 as usize - 1], date.0),
                        )
                        .tone(LabelTone::Subheading)
                        .align(TextAlign::Center),
                    ),
                );
            }
            calendar = self.append_days(calendar, date);
        }
        calendar
    }

    fn append_days(&self, mut calendar: Column, date: Date) -> Column {
        let (year, month, _) = date.parts();
        let month_key = if self.month_count == 1 {
            0
        } else {
            (date.code() / 100) * 8
        };
        let mut names = Row::new("weekdays").keyed(month_key + 2).spacing(0, 4);
        for (idx, day) in DAYS.iter().enumerate() {
            names = names.label(
                Label::themed(day, self.weekdays[idx])
                    .tone(LabelTone::Caption)
                    .align(TextAlign::Center),
            );
        }
        calendar = calendar.row(names);
        let offset = date.monday_offset();
        let last = month_length(year, month).unwrap();
        for week in 0..(offset + last).div_ceil(7) {
            let mut row = Row::new("week")
                .keyed(month_key + u64::from(week))
                .spacing(0, 4);
            for (i, key) in DAYS.iter().enumerate() {
                let pos = week * 7 + i as u8;
                row = if pos < offset || pos >= offset + last {
                    row.label(Label::themed(key, ""))
                } else {
                    let d = Date(year, month, pos - offset + 1);
                    let selected = (self.start..=self.end).contains(&d);
                    let variant = if d == self.start || d == self.end {
                        self.selected_variant
                    } else if (self.start..self.end).contains(&d) {
                        self.range_variant
                    } else {
                        self.day_variant
                    };
                    row.column(
                        Column::nested(self.scope)
                            .keyed(d.code())
                            .spacing(0, 0)
                            .button(
                                Button::themed("day", d.2.to_string())
                                    .size(ButtonSize::Compact)
                                    .variant(variant)
                                    .disabled(!self.allows(d))
                                    .accessible_name(format!(
                                        "{} {} {year}",
                                        d.2,
                                        self.months[month as usize - 1]
                                    ))
                                    .calendar_day(d.2, selected)
                                    .style(ButtonStyle::new().padding(4, 4).radius(8)),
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

/// Readable option item for [`MultiSelect`] and [`crate::ComboBox`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    pub id: u64,
    pub label: String,
    pub selected: bool,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            selected: false,
            disabled: false,
        }
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Small searchable choice set. For large sources use List::checklist directly.
/// Rows are (stable ID, name, checked, disabled). Change the supplied values
/// only after accepting checkbox_change or take_text_change.
pub struct MultiSelect<'a> {
    scope: &'static str,
    label: &'a str,
    options: Vec<(u64, String, bool, bool)>,
    placeholder: String,
    clear_label: String,
    selected_word: String,
    results_word: String,
    empty_label: String,
    list_height: u16,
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
            options: options
                .iter()
                .map(|&(id, name, checked, disabled)| (id, name.to_owned(), checked, disabled))
                .collect(),
            placeholder: "Search…".to_owned(),
            clear_label: "Clear".to_owned(),
            selected_word: "selected".to_owned(),
            results_word: "results".to_owned(),
            empty_label: String::new(),
            list_height: 144,
        })
    }

    /// Beginner-friendly constructor accepting [`SelectOption`] items.
    pub fn from_options(
        scope: &'static str,
        label: &'a str,
        options: &[SelectOption],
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
            label,
            options: options
                .iter()
                .map(|o| (o.id, o.label.clone(), o.selected, o.disabled))
                .collect(),
            placeholder: "Search…".to_owned(),
            clear_label: "Clear".to_owned(),
            selected_word: "selected".to_owned(),
            results_word: "results".to_owned(),
            empty_label: String::new(),
            list_height: 144,
        })
    }

    /// Customize the search input placeholder and clear button label.
    pub fn search_labels(
        mut self,
        placeholder: impl Into<String>,
        clear_label: impl Into<String>,
    ) -> Self {
        self.placeholder = placeholder.into();
        self.clear_label = clear_label.into();
        self
    }

    /// Customize the summary words (e.g. `"dipilih"`, `"hasil"`).
    pub fn summary_labels(
        mut self,
        selected_word: impl Into<String>,
        results_word: impl Into<String>,
    ) -> Self {
        self.selected_word = selected_word.into();
        self.results_word = results_word.into();
        self
    }

    /// Optional message displayed when no option matches the query.
    pub fn empty_label(mut self, text: impl Into<String>) -> Self {
        self.empty_label = text.into();
        self
    }

    /// Override the viewport height in logical pixels for the results checklist.
    pub fn list_height(mut self, height: u16) -> Self {
        self.list_height = height.max(36);
        self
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
        let search_row = Row::new(self.scope)
            .keyed(1)
            .align(Align::End)
            .spacing(0, 8)
            .text_input(
                crate::TextInput::new("query", self.label, query)
                    .placeholder(self.placeholder.clone()),
            )
            .button(
                Button::themed("clear", self.clear_label.clone())
                    .variant(ButtonVariant::Ghost)
                    .disabled(query.is_empty()),
            )
            .width(Width::Content);
        let content = Column::nested("options")
            .keyed(0)
            .spacing(0, 8)
            .row(search_row)
            .label(
                Label::themed(
                    "summary",
                    format!(
                        "{count} {}  ·  {} {}",
                        self.selected_word,
                        matches.len(),
                        self.results_word
                    ),
                )
                .tone(LabelTone::Caption),
            );
        let group = Column::nested(self.scope).keyed(0).spacing(0, 0);
        if matches.is_empty() {
            let content = if self.empty_label.is_empty() {
                content
            } else {
                content
                    .label(Label::themed("empty", self.empty_label.clone()).tone(LabelTone::Muted))
            };
            return group.column(content);
        }
        group.column(
            content.scroll_area(
                crate::List::new(
                    "results",
                    self.label,
                    self.list_height,
                    matches.len(),
                    36,
                    offset,
                )
                .checklist(|i| {
                    let (id, name, checked, disabled) = matches[i];
                    (*id, name.clone(), *checked, *disabled)
                }),
            ),
        )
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
