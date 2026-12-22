use lutara::prelude::*;
#[test]
fn calendar() {
    let date = Date::new(2028, 2, 29).unwrap();
    assert!(Date::new(1900, 2, 29).is_none());
    let picker = DatePicker::new("delivery", date);
    let mut ui = Ui::default();
    ui.set_view(Column::new("root", Rect::new(0, 0, 640, 600)).column(picker.view()));
    let days: Vec<_> = ui.semantics().filter(|n| n.id.key() == "day").collect();
    assert_eq!(days.len(), 29);
    let id = days[28].id;
    assert_eq!(picker.change(id), Some(DateChange::Select(date)));
    let target = days[0].target;
    ui.perform(target, Action::Focus);
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    let press = ui.dispatch(Input::Key(Key::Enter, KeyState::Up)).unwrap();
    assert_eq!(
        picker.change(press),
        Some(DateChange::Select(Date::new(2028, 2, 1).unwrap()))
    );
}
#[test]
fn two_months_and_time() {
    let d = Date::new(2024, 1, 31).unwrap();
    let a = DatePicker::new("a", d);
    let b = DatePicker::new("b", d);
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 1100, 650))
            .row(Row::new("both").column(a.view()).column(b.view())),
    );
    let next = ui
        .semantics()
        .find(|n| n.id.scope() == "a" && n.id.key() == "next_month")
        .unwrap()
        .target;
    let id = ui.perform(next, Action::Activate).unwrap();
    assert_eq!(
        a.change(id),
        Some(DateChange::Browse(Date::new(2024, 2, 29).unwrap()))
    );
    assert_eq!(b.change(id), None);
    assert!(Row::time_choices("t", 0, 0, &[(12, 30), (12, 30)]).is_none());
    assert!(Row::time_choices("t", 0, 0, &[(23, 59)]).is_some());
}

#[test]
fn arrow_navigation_across_leap_day_and_visible_months() {
    let feb28 = Date::new(2028, 2, 28).unwrap();
    let leap_day = Date::new(2028, 2, 29).unwrap();
    let march = Date::new(2028, 3, 1).unwrap();
    let july = Date::new(2028, 7, 1).unwrap();
    let mut ui = Ui::default();
    let picker = DatePicker::new("range", feb28).limits(feb28, july);
    let bounds = Rect::new(0, 0, 640, 1000);
    ui.set_view(Column::new("root", bounds).column(picker.view()));
    assert!(picker.focus_date(&mut ui, leap_day));
    assert!(
        ui.dispatch(Input::Key(Key::ArrowRight, KeyState::Down))
            .is_none()
    );
    assert_eq!(picker.navigation(&ui), Some(DateChange::Browse(march)));
    let picker = picker.month(march);
    ui.set_view(Column::new("root", bounds).column(picker.view()));
    assert!(picker.focus_date(&mut ui, march));
    assert_eq!(picker.navigation(&ui), None);
    ui.dispatch(Input::Key(Key::ArrowLeft, KeyState::Down));
    assert_eq!(picker.navigation(&ui), Some(DateChange::Browse(leap_day)));

    let picker = picker.month(feb28).range(march).months(2);
    ui.set_view(Column::new("root", bounds).column(picker.view()));
    assert!(picker.focus_date(&mut ui, leap_day));
    ui.dispatch(Input::Key(Key::ArrowRight, KeyState::Down));
    assert_eq!(picker.navigation(&ui), None);
    let n = ui.semantics().find(|node| node.focused).unwrap();
    assert_eq!((n.label, n.selected), ("1 March 2028", Some(true)));
    let id = ui.perform(n.target, Action::Activate).unwrap();
    assert_eq!(picker.change(id), Some(DateChange::Select(march)));
}

#[test]
fn calendar_keyboard_navigation_respects_limits_and_scope() {
    let date = |day| Date::new(2028, 2, day).unwrap();
    let bounded = DatePicker::new("delivery", date(12)).limits(date(9), date(24));
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("form", Rect::new(0, 0, 1080, 600)).row(
            Row::new("calendars")
                .column(bounded.view())
                .column(DatePicker::new("review", date(12)).view()),
        ),
    );
    let day = |day: u8| format!("{day} February 2028");
    let focus = |ui: &Ui| {
        ui.semantics()
            .find(|node| node.focused)
            .map(|node| (node.id.scope(), node.label.to_owned()))
    };
    let selected = ui
        .semantics()
        .find(|node| node.id.scope() == "delivery" && node.label == day(12))
        .unwrap();
    assert_eq!(selected.selected, Some(true));
    assert!(ui.perform(selected.target, Action::Focus).is_none());
    assert_eq!(focus(&ui), Some(("delivery", day(12))));
    for (key, expected) in [
        (Key::ArrowDown, 19),
        (Key::ArrowRight, 20),
        (Key::End, 24),
        (Key::ArrowRight, 24),
        (Key::Home, 9),
        (Key::ArrowLeft, 9),
    ] {
        assert!(ui.dispatch(Input::Key(key, KeyState::Down)).is_none());
        assert_eq!(focus(&ui), Some(("delivery", day(expected))));
    }
    assert!(
        ui.dispatch(Input::Key(Key::Enter, KeyState::Down))
            .is_none()
    );
    let action = ui.dispatch(Input::Key(Key::Enter, KeyState::Up)).unwrap();
    assert_eq!(bounded.change(action), Some(DateChange::Select(date(9))));
    let unavailable = ui
        .semantics()
        .find(|node| node.id.scope() == "delivery" && node.label == day(8))
        .unwrap();
    assert!(unavailable.disabled);
    assert_eq!(bounded.change(unavailable.id), None);
    assert!(ui.perform(unavailable.target, Action::Activate).is_none());
    let nav = ui
        .semantics()
        .find(|node| node.id.scope() == "delivery" && node.id.key() == "previous_month")
        .unwrap();
    assert_eq!(nav.label, "Previous");
    assert!(nav.disabled);
    assert_eq!(bounded.change(nav.id), None);
}
#[test]
fn filtered_selection() {
    let data = [(2, "Review", true, false), (3, "Archive", false, true)];
    let choices = MultiSelect::new("people", "Roles", &data).unwrap();
    let mut ui = Ui::default();
    ui.set_view(Column::new("root", Rect::new(0, 0, 500, 400)).column(choices.view("rev", 0)));
    assert!(ui.semantics().all(|n| n.label != "Archive"));
    let target = ui.semantics().find(|n| n.label == "Review").unwrap().target;
    let id = ui.perform(target, Action::Activate).unwrap();
    assert_eq!(id.item(), Some(2));
    assert_eq!(ui.checkbox_change(id), Some(false));
}

#[test]
fn range_across_months_and_filtered_menu() {
    let early = Date::new(2028, 2, 29).unwrap();
    let late = Date::new(2028, 3, 1).unwrap();
    let range = DateRange::Anchor(late).select(early);
    assert_eq!(
        range,
        DateRange::Complete {
            start: early,
            end: late
        }
    );
    assert_eq!(range.select(late), DateRange::Anchor(late));
    let mut ui = Ui::default();
    let view = |q: &str| {
        Column::new("form", Rect::new(0, 0, 450, 400))
            .row(Row::suggestions("teams", "Team", q, &[(5, "Archive"), (9, "Review")]).unwrap())
    };
    ui.set_view(view("rev"));
    let t = ui
        .semantics()
        .find(|n| n.id.key() == "matches")
        .unwrap()
        .target;
    ui.perform(t, Action::Activate);
    assert!(ui.semantics().any(|n| n.option == Some(9)));
    assert!(!ui.semantics().any(|n| n.option == Some(5)));
    ui.dispatch(Input::Key(Key::Escape, KeyState::Down));
    ui.set_view(view("missing"));
    assert!(ui.perform(t, Action::Activate).is_none());
    assert!(
        ui.semantics()
            .any(|n| n.id.key() == "matches" && n.disabled)
    );
}
