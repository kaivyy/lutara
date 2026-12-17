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
