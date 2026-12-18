//! Integration tests for Lutara motion curves, tactile buttons, analytic highlights,
//! editorial themes, and reusable craft/agent/editor components.

use std::time::Duration;

use lutara::{Light, Skeleton, TabStyle, prelude::*};

fn center(r: Rect) -> (i32, i32) {
    let [left, top, right, bottom] = r.edges();
    ((left + right) / 2, (top + bottom) / 2)
}

#[test]
fn easing_curves_and_tactile_spring() {
    assert!((Easing::ExpoOut.sample(0.0) - 0.0).abs() < 1e-4);
    assert!((Easing::ExpoOut.sample(1.0) - 1.0).abs() < 1e-4);
    assert!(Easing::ExpoOut.sample(0.25) > 0.7);

    assert!((Easing::QuartInOut.sample(0.5) - 0.5).abs() < 0.05);
    assert!(Easing::QuartInOut.sample(0.15) < 0.15);

    assert!(Easing::SpringPop.sample(0.6) > 1.0);
    assert!((Easing::SpringPop.sample(1.0) - 1.0).abs() < 1e-4);

    let custom = Easing::cubic_bezier(0.2, 0.9, 0.3, 1.0);
    assert_eq!(custom.sample(0.0), 0.0);
    assert_eq!(custom.sample(1.0), 1.0);
    assert!(custom.sample(0.3) > 0.5);

    let mut ui = Ui::default();
    ui.set_transitions(true);
    ui.set_control_spring(Spring::tactile());
    ui.set_transition_easing(Easing::ExpoOut);
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 320, 120)).switch(Switch::new(
            "sw",
            "Live toggle",
            false,
        )),
    );
    assert_eq!(ui.next_frame(), None);
}

#[test]
fn tooltip_warm_grace_opens_immediately_without_idle_wakeups() {
    let mut ui = Ui::default();
    ui.set_tooltip_delay(160);
    ui.set_tooltip_grace(400);
    let view = Column::new("root", Rect::new(0, 0, 400, 120))
        .spacing(12, 12)
        .overlay(Overlay::tooltip("tip1", "Cut", "Remove selection"))
        .overlay(Overlay::tooltip("tip2", "Copy", "Duplicate selection"));
    ui.set_view(view);
    assert_eq!(ui.next_frame(), None);

    let tips: Vec<(i32, i32)> = ui
        .semantics()
        .filter(|n| n.role == Role::Tooltip)
        .map(|n| center(n.bounds))
        .collect();
    let [(x1, y1), (x2, y2)] = [tips[0], tips[1]];

    // Cold open on first tooltip waits for full delay.
    ui.dispatch(Input::PointerMove { x: x1, y: y1 });
    assert!(
        !ui.export_hierarchy()
            .overlays
            .iter()
            .any(|o| o.role == Role::Tooltip)
    );
    assert!(ui.next_frame().is_some());
    ui.advance_motion(Duration::from_millis(160));
    assert!(
        ui.export_hierarchy()
            .overlays
            .iter()
            .any(|o| o.role == Role::Tooltip)
    );

    // Closing and moving to the second tooltip within grace opens instantaneously.
    ui.dispatch(Input::PointerMove { x: 390, y: 110 });
    assert!(
        !ui.export_hierarchy()
            .overlays
            .iter()
            .any(|o| o.role == Role::Tooltip)
    );
    ui.advance_motion(Duration::from_millis(80));
    ui.dispatch(Input::PointerMove { x: x2, y: y2 });
    assert!(
        ui.export_hierarchy()
            .overlays
            .iter()
            .any(|o| o.role == Role::Tooltip),
        "second tooltip inside 400ms warm window must open immediately"
    );

    // Waiting past grace window resets to cold delay again and stays idle when clear.
    ui.dispatch(Input::PointerMove { x: 390, y: 110 });
    assert_eq!(ui.next_frame(), None);
    ui.advance_motion(Duration::from_millis(500));
    ui.dispatch(Input::PointerMove { x: x1, y: y1 });
    assert!(
        !ui.export_hierarchy()
            .overlays
            .iter()
            .any(|o| o.role == Role::Tooltip),
        "expired warm window must require full tooltip delay again"
    );
    ui.advance_motion(Duration::from_millis(160));
    assert!(
        ui.export_hierarchy()
            .overlays
            .iter()
            .any(|o| o.role == Role::Tooltip)
    );
}

#[test]
fn switch_stretch_checkbox_indeterminate_and_tab_stretch_settle_cleanly() {
    let mut ui = Ui::default();
    ui.set_transitions(true);
    let view = |tab: &'static str| {
        Column::new("root", Rect::new(0, 0, 560, 260))
            .spacing(12, 12)
            .switch(Switch::new("sw", "Elastic", true))
            .checkbox(Checkbox::new("chk", "Partial", false).indeterminate(true))
            .row(
                Tabs::new("nav", tab)
                    .tab_style(TabStyle::Segmented)
                    .stretch_indicator(true)
                    .tab("one", "First")
                    .tab("two", "Second")
                    .tab("three", "Third")
                    .view(),
            )
    };
    ui.set_view(view("one"));
    assert_eq!(ui.next_frame(), None);

    // Pressing the switch spawns the knob press-stretch spring and settles cleanly on release.
    let sw_b = ui
        .semantics()
        .find(|n| n.role == Role::Switch)
        .unwrap()
        .bounds;
    let [sw_l, sw_t, _, sw_bot] = sw_b.edges();
    let sw_cy = (sw_t + sw_bot) / 2;
    ui.dispatch(Input::PointerDown {
        x: sw_l + 8,
        y: sw_cy,
    });
    assert!(ui.next_frame().is_some());
    ui.advance_motion(Duration::from_millis(32));
    ui.dispatch(Input::PointerUp {
        x: sw_l + 8,
        y: sw_cy,
    });
    for _ in 0..60 {
        ui.advance_motion(Duration::from_millis(20));
    }
    assert_eq!(ui.next_frame(), None);

    // Switching tabs with stretched indicator animates smoothly and converges to zero idle redraws.
    ui.set_view(view("three"));
    assert!(ui.next_frame().is_some());
    for _ in 0..60 {
        ui.advance_motion(Duration::from_millis(16));
    }
    assert_eq!(ui.next_frame(), None);
}

#[test]
fn button_loading_blocks_activation_preserves_width_and_handles_extras() {
    let mut ui = Ui::default();
    let view = |loading: bool| {
        Column::new("root", Rect::new(0, 0, 520, 160))
            .spacing(12, 10)
            .button(
                Button::themed("save", "Save Changes")
                    .style(ButtonStyle::tactile().press_lip(3))
                    .trailing_icon(IconKind::ArrowRight)
                    .icon_motion(IconMotion::NudgeRight)
                    .shortcut("Ctrl+S")
                    .loading(loading),
            )
    };
    ui.set_view(view(false));
    let idle_b = ui
        .semantics()
        .find(|n| n.role == Role::Button)
        .unwrap()
        .bounds;
    assert_eq!(ui.next_frame(), None);

    // Hovering a button with icon_motion animates once when transitions are enabled.
    ui.set_transitions(true);
    let (bx, by) = center(idle_b);
    ui.dispatch(Input::PointerMove { x: bx, y: by });
    assert!(ui.next_frame().is_some());
    for _ in 0..40 {
        ui.advance_motion(Duration::from_millis(20));
    }
    assert_eq!(ui.next_frame(), None);

    // Switching to loading keeps identical width, drives spinner ticks, and blocks activation.
    ui.set_view(view(true));
    let load_node = ui.semantics().find(|n| n.role == Role::Button).unwrap();
    assert_eq!(load_node.bounds, idle_b);
    assert!(load_node.disabled);
    assert!(ui.next_frame().is_some());
    let (lx, ly) = center(load_node.bounds);
    assert_eq!(ui.dispatch(Input::PointerDown { x: lx, y: ly }), None);
    assert_eq!(ui.dispatch(Input::PointerUp { x: lx, y: ly }), None);
    assert!(ui.advance_motion(Duration::from_millis(90)));
    ui.set_reduced_motion(true);
    assert_eq!(ui.next_frame(), None);
}

#[test]
fn skeleton_shimmer_is_opt_in_and_cross_tile_spot_wakes_only_on_move() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 480, 220))
            .spacing(12, 12)
            .skeleton(Skeleton::line("s_static", 18).radius(8))
            .skeleton(Skeleton::circle("s_circle", 36))
            .row(
                Row::new("tiles")
                    .spacing(0, 8)
                    .card(
                        Card::new(
                            "Tile A",
                            Column::nested("a").label(Label::themed("la", "Left")),
                        )
                        .accent(Light::border_spot()),
                    )
                    .card(
                        Card::new(
                            "Tile B",
                            Column::nested("b").label(Label::themed("lb", "Right")),
                        )
                        .accent(Light::border_spot()),
                    ),
            ),
    );
    assert_eq!(
        ui.next_frame(),
        None,
        "static skeleton and pointer border_spot must have zero idle wakeups"
    );

    // Moving near Tile A/B seam keeps next_frame idle once pointer update is applied.
    ui.dispatch(Input::PointerMove { x: 240, y: 120 });
    assert_eq!(ui.next_frame(), None);

    // Opt-in shimmer activates timed frame requests until disabled or reduced motion is set.
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 480, 120))
            .skeleton(Skeleton::line("s_live", 18).shimmer(true)),
    );
    assert!(ui.next_frame().is_some());
    assert!(ui.advance_motion(Duration::from_millis(32)));
    ui.set_reduced_motion(true);
    assert_eq!(ui.next_frame(), None);
}

#[test]
fn craft_components_semantics_and_interactions() {
    assert_eq!(
        ScrubInput::parse_expression("+8", 120.0, Some("px")),
        Some(128.0)
    );
    assert_eq!(
        ScrubInput::parse_expression("1.5rem", 0.0, Some("px")),
        Some(24.0)
    );
    assert_eq!(Thinking::format_duration(0), "<1s");
    assert_eq!(Thinking::format_duration(4), "4s");
    assert_eq!(Thinking::format_duration(72), "1m 12s");

    let mut ui = Ui::default();
    ui.set_transitions(true);
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 820, 1100))
            .theme(Theme::editorial())
            .spacing(16, 12)
            .column(
                ConfirmButton::new("del", "Remove", ConfirmStage::Confirming)
                    .confirm_label("Confirm delete")
                    .progress(0.55)
                    .view(),
            )
            .row(
                ScrubInput::new("w_in", "Width", "120")
                    .prefix("W")
                    .unit("px")
                    .view(),
            )
            .card(
                Thinking::new("think", "Reasoning", ThinkingStatus::Done)
                    .duration_seconds(4)
                    .summary("Checked 3 modules")
                    .steps(["Loaded context", "Verified constraints"])
                    .view(),
            )
            .card(
                AgentPlan::new("plan", "Refactor pipeline")
                    .step(PlanStep::new("Audit shaders", PlanStepStatus::Done))
                    .step(
                        PlanStep::new("Run parity suite", PlanStepStatus::Running)
                            .detail("Comparing CPU and GPU output"),
                    )
                    .step(PlanStep::new("Publish changelog", PlanStepStatus::Pending))
                    .view(),
            )
            .card(
                TraceWaterfall::new("trace", "Agent Trace")
                    .span(TraceSpan::new("orchestrate", 0, 620).kind(TraceSpanKind::Agent))
                    .span(
                        TraceSpan::new("plan_next", 40, 280)
                            .depth(1)
                            .kind(TraceSpanKind::Model)
                            .meta("1.4k tok"),
                    )
                    .span(
                        TraceSpan::new("fetch_docs", 330, 180)
                            .depth(1)
                            .kind(TraceSpanKind::Retrieval),
                    )
                    .span(
                        TraceSpan::new("apply_patch", 520, 95)
                            .depth(1)
                            .kind(TraceSpanKind::Tool)
                            .status(TraceSpanStatus::Error),
                    )
                    .view(),
            )
            .card(
                ToolDock::new("dock", "select")
                    .tool(DockTool::new("select", "Select", IconKind::Move).shortcut("V"))
                    .separator()
                    .tool(DockTool::new("rotate", "Rotate", IconKind::Rotate).shortcut("R"))
                    .view(),
            ),
    );

    // Spinner inside AgentPlan::Running requests motion frames and respects reduced motion.
    assert!(ui.next_frame().is_some());

    // ConfirmButton button key is ElementId::button("del", "confirm").
    let confirm_node = ui
        .semantics()
        .find(|n| n.id == ElementId::button("del", "confirm"))
        .expect("ConfirmButton button present");
    let (cx, cy) = center(confirm_node.bounds);
    assert_eq!(ui.dispatch(Input::PointerDown { x: cx, y: cy }), None);
    assert_eq!(
        ui.dispatch(Input::PointerUp { x: cx, y: cy }),
        Some(ElementId::button("del", "confirm"))
    );

    // ScrubInput exposes dec button, value TextInput, and inc button with identical row height.
    let dec_b = ui
        .semantics()
        .find(|n| n.id == ElementId::button("w_in", "dec"))
        .unwrap()
        .bounds;
    let val_b = ui
        .semantics()
        .find(|n| n.id.scope() == "w_in" && n.id.key() == "value")
        .unwrap()
        .bounds;
    let inc_b = ui
        .semantics()
        .find(|n| n.id == ElementId::button("w_in", "inc"))
        .unwrap()
        .bounds;
    let height_of = |r: Rect| {
        let [_, top, _, bottom] = r.edges();
        bottom.saturating_sub(top)
    };
    assert_eq!(height_of(dec_b), height_of(val_b));
    assert_eq!(height_of(inc_b), height_of(val_b));

    let (ix, iy) = center(inc_b);
    ui.dispatch(Input::PointerDown { x: ix, y: iy });
    assert_eq!(
        ui.dispatch(Input::PointerUp { x: ix, y: iy }),
        Some(ElementId::button("w_in", "inc"))
    );

    // Thinking toggle proposes button activation cleanly.
    let toggle_node = ui
        .semantics()
        .find(|n| n.id.scope() == "think" && n.id.key() == "toggle")
        .unwrap();
    let toggle_id = toggle_node.id;
    let [tl, tt, _, tb] = toggle_node.bounds.edges();
    ui.dispatch(Input::PointerDown {
        x: tl + 12,
        y: (tt + tb) / 2,
    });
    assert_eq!(
        ui.dispatch(Input::PointerUp {
            x: tl + 12,
            y: (tt + tb) / 2,
        }),
        Some(toggle_id)
    );

    // ToolDock arrow navigation skips passive divider cleanly and activates second tool.
    let dock_first = ui
        .semantics()
        .find(|n| n.role == Role::Tab && n.id.scope() == "dock" && n.id.key() == "select")
        .expect("first ToolDock tool present");
    let dock_second_id = ui
        .semantics()
        .find(|n| n.role == Role::Tab && n.id.scope() == "dock" && n.id.key() == "rotate")
        .expect("second ToolDock tool present")
        .id;
    let dock_first_target = dock_first.target;
    ui.perform(dock_first_target, Action::Focus);
    ui.dispatch(Input::Key(Key::ArrowRight, KeyState::Down));
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    assert_eq!(
        ui.dispatch(Input::Key(Key::Enter, KeyState::Up)),
        Some(dock_second_id)
    );

    // Full customization overrides compile, wire semantics, and maintain ScrubInput height parity
    // under larger custom typography.
    let custom_ts = TextStyle::new(16, Color::rgb(24, 24, 27));
    ui.set_view(
        Column::new("custom_root", Rect::new(0, 0, 820, 980))
            .spacing(16, 12)
            .column(
                ConfirmButton::new("c_del", "Archive", ConfirmStage::Confirming)
                    .confirm_style(ButtonStyle::tactile().fill(Color::rgb(180, 30, 45)))
                    .confirmed_style(ButtonStyle::new().fill(Color::rgb(20, 120, 70)))
                    .text_style(custom_ts)
                    .icon_motion(IconMotion::Tilt)
                    .progress(0.5)
                    .progress_height(6)
                    .gap(4)
                    .view(),
            )
            .row(
                ScrubInput::new("c_scrub", "Radius", "24")
                    .stepper_icons(IconKind::ChevronLeft, IconKind::ChevronRight)
                    .stepper_variant(ButtonVariant::Secondary)
                    .stepper_style(ButtonStyle::new().radius(6))
                    .text_align(TextAlign::Center)
                    .text_style(custom_ts)
                    .read_only(true)
                    .backdrop(BackdropBlur::new(8))
                    .view(),
            )
            .card(
                Thinking::new("c_think", "Thinking", ThinkingStatus::Stopped)
                    .header_label("Paused manually")
                    .done_color(Color::rgb(16, 185, 129))
                    .stopped_color(Color::rgb(245, 158, 11))
                    .toggle_style(ButtonStyle::new().radius(6))
                    .backdrop(BackdropBlur::new(6))
                    .gap(8)
                    .view(),
            )
            .card(
                AgentPlan::new("c_plan", "Custom Plan")
                    .failed_color(Color::rgb(225, 29, 72))
                    .pending_color(Color::rgb(113, 113, 122))
                    .badge_variant(BadgeVariant::Warning)
                    .text_style(custom_ts)
                    .liquid_glass(LiquidGlass::default())
                    .gap(10)
                    .step(PlanStep::new("Broken step", PlanStepStatus::Failed))
                    .step(PlanStep::new("Waiting", PlanStepStatus::Pending))
                    .view(),
            )
            .card(
                TraceWaterfall::new("c_trace", "Custom Trace")
                    .name_width(240)
                    .bar_width(180)
                    .bar_height(12)
                    .error_label("1 fail")
                    .track_color(Color::rgb(220, 224, 232))
                    .error_color(Color::rgb(225, 29, 72))
                    .text_style(custom_ts)
                    .backdrop(BackdropBlur::new(8))
                    .gap(8)
                    .span(
                        TraceSpan::new("worker", 0, 250)
                            .tag("WK")
                            .color(Color::rgb(37, 99, 235)),
                    )
                    .span(TraceSpan::new("step_err", 120, 100).status(TraceSpanStatus::Error))
                    .view(),
            )
            .card(
                ToolDock::new("c_dock", "draw")
                    .show_labels(true)
                    .icon_motion(IconMotion::None)
                    .text_style(custom_ts)
                    .gap(6)
                    .tool(DockTool::new("draw", "Draw", IconKind::Spark).shortcut("D"))
                    .view(),
            ),
    );
    let c_dec = ui
        .semantics()
        .find(|n| n.id == ElementId::button("c_scrub", "dec"))
        .unwrap()
        .bounds;
    let c_val = ui
        .semantics()
        .find(|n| n.id.scope() == "c_scrub" && n.id.key() == "value")
        .unwrap()
        .bounds;
    let c_inc = ui
        .semantics()
        .find(|n| n.id == ElementId::button("c_scrub", "inc"))
        .unwrap()
        .bounds;
    assert_eq!(height_of(c_dec), height_of(c_val));
    assert_eq!(height_of(c_inc), height_of(c_val));
    assert!(
        ui.semantics()
            .any(|n| n.role == Role::Tab && n.label == "Draw")
    );
    assert!(ui.semantics().any(|n| n.label == "Paused manually"));
    assert!(ui.semantics().any(|n| n.label == "1 fail"));
    assert!(ui.semantics().any(|n| n.label == "WK"));
}

#[test]
fn spinner_variants_deadlines_and_idle() {
    for variant in [
        SpinnerVariant::Ring,
        SpinnerVariant::Dots,
        SpinnerVariant::Bars,
        SpinnerVariant::Orbit,
        SpinnerVariant::DualRing,
    ] {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        ui.set_view(
            Column::new("root", Rect::new(0, 0, 420, 280))
                .spinner(
                    Spinner::new("sp", "Working")
                        .variant(variant)
                        .size(22)
                        .stroke_width(2.2)
                        .color(Color::rgb(37, 99, 235))
                        .track_color(Color::rgb(212, 212, 216))
                        .secondary_color(Color::rgb(124, 58, 237)),
                )
                .button(
                    Button::themed("btn", "Apply")
                        .loading(true)
                        .spinner_variant(variant)
                        .spinner_color(Color::rgb(255, 255, 255)),
                )
                .card(
                    AgentPlan::new("pl", "Plan")
                        .spinner_variant(variant)
                        .spinner_color(Color::rgb(37, 99, 235))
                        .show_progress_bar(true)
                        .progress_bar_height(4)
                        .step(PlanStep::new("Run", PlanStepStatus::Running))
                        .view(),
                )
                .card(
                    Thinking::new("th", "Thinking", ThinkingStatus::Thinking)
                        .spinner_variant(variant)
                        .spinner_color(Color::rgb(37, 99, 235))
                        .view(),
                ),
        );
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
        assert!(ui.advance_motion(Duration::from_millis(16)));
        assert!(ui.take_redraw());
        ui.set_reduced_motion(true);
        assert_eq!(ui.next_frame(), None);
        ui.set_reduced_motion(false);
        ui.set_view(
            Column::new("idle", Rect::new(0, 0, 320, 120))
                .spinner(Spinner::new("sp", "Paused").variant(variant).active(false)),
        );
        assert_eq!(ui.next_frame(), None);
    }
}

#[cfg(feature = "cpu-headless")]
#[test]
fn headless_craft_rendering_and_showcase() -> Result<(), Box<dyn std::error::Error>> {
    const FONT: &[u8] =
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf");
    const W: u32 = 1440;
    const H: u32 = 1040;

    fn panel(scope: &'static str, title: &str, theme: Theme) -> Column {
        let col = theme.colors.accent;
        Column::nested(scope)
            .keyed(if theme.colors.is_light() { 1 } else { 2 })
            .theme(theme)
            .spacing(20, 12)
            .label(Label::themed("h", title).tone(LabelTone::Heading))
            .label(
                Label::themed(
                    "sub",
                    "Tactile keycaps, spring tabs, highlights & AI workflow kit",
                )
                .tone(LabelTone::Muted),
            )
            .row(
                Row::new("top_nav")
                    .align(Align::Center)
                    .spacing(0, 12)
                    .row(
                        Tabs::new("mode_tabs", "craft")
                            .tab_style(TabStyle::Segmented)
                            .stretch_indicator(true)
                            .tab("overview", "Overview")
                            .tab("craft", "Craft Kit")
                            .tab("traces", "Traces")
                            .view(),
                    )
                    .width(Width::Content)
                    .card(
                        ToolDock::new("dock", "rotate")
                            .tool(DockTool::new("move", "Move", IconKind::Move).shortcut("V"))
                            .separator()
                            .tool(DockTool::new("rotate", "Rotate", IconKind::Rotate).shortcut("R"))
                            .tool(DockTool::new("scale", "Scale", IconKind::Scale).shortcut("S"))
                            .view(),
                    )
                    .width(Width::Content),
            )
            .row(
                Row::new("buttons")
                    .align(Align::Center)
                    .spacing(0, 8)
                    .button(
                        Button::themed("deploy", "Deploy")
                            .style(ButtonStyle::tactile().press_lip(3)),
                    )
                    .width(Width::Content)
                    .button(
                        Button::themed("inspect", "Inspect")
                            .variant(ButtonVariant::Outline)
                            .style(ButtonStyle::tactile())
                            .trailing_icon(IconKind::ArrowRight)
                            .icon_motion(IconMotion::NudgeRight),
                    )
                    .width(Width::Content)
                    .button(
                        Button::themed("cmd", "Search")
                            .variant(ButtonVariant::Secondary)
                            .shortcut("Ctrl+K"),
                    )
                    .width(Width::Content)
                    .button(
                        Button::themed("busy", "Saving")
                            .variant(ButtonVariant::Primary)
                            .loading(true),
                    )
                    .width(Width::Content)
                    .column(
                        ConfirmButton::new("del", "Delete", ConfirmStage::Confirming)
                            .confirm_label("Confirm?")
                            .progress(0.62)
                            .view(),
                    )
                    .width(Width::Content),
            )
            .row(
                Row::new("inputs")
                    .align(Align::Center)
                    .spacing(0, 14)
                    .checkbox(Checkbox::new("chk", "Indeterminate", false).indeterminate(true))
                    .width(Width::Content)
                    .switch(Switch::new("sw", "Tactile", true))
                    .width(Width::Content)
                    .row(
                        ScrubInput::new("scrub", "Width", "128")
                            .prefix("W")
                            .unit("px")
                            .view(),
                    )
                    .width(Width::Fixed(185))
                    .skeleton(Skeleton::line("skel", 18).shimmer(true).radius(9)),
            )
            .row(
                Row::new("spinners")
                    .align(Align::Center)
                    .spacing(0, 16)
                    .spinner(
                        Spinner::new("sp_ring", "Ring")
                            .variant(SpinnerVariant::Ring)
                            .size(18),
                    )
                    .width(Width::Content)
                    .spinner(
                        Spinner::new("sp_dots", "Dots")
                            .variant(SpinnerVariant::Dots)
                            .size(18),
                    )
                    .width(Width::Content)
                    .spinner(
                        Spinner::new("sp_bars", "Bars")
                            .variant(SpinnerVariant::Bars)
                            .size(18),
                    )
                    .width(Width::Content)
                    .spinner(
                        Spinner::new("sp_orbit", "Orbit")
                            .variant(SpinnerVariant::Orbit)
                            .size(18),
                    )
                    .width(Width::Content)
                    .spinner(
                        Spinner::new("sp_dual", "DualRing")
                            .variant(SpinnerVariant::DualRing)
                            .size(18),
                    )
                    .width(Width::Content),
            )
            .row(
                Row::new("lights")
                    .spacing(0, 12)
                    .card(
                        Card::new(
                            "Specular Sheen",
                            Column::nested("sh_c")
                                .spacing(14, 4)
                                .label(
                                    Label::themed("t", "Light::sheen").tone(LabelTone::Subheading),
                                )
                                .label(
                                    Label::themed("d", "Soft angled highlight band")
                                        .tone(LabelTone::Muted),
                                ),
                        )
                        .elevation(4)
                        .accent(Light::sheen().position(0.55).color(col)),
                    )
                    .card(
                        Card::new(
                            "Border Spotlight",
                            Column::nested("bs_c")
                                .spacing(14, 4)
                                .label(
                                    Label::themed("t", "Light::border_spot")
                                        .tone(LabelTone::Subheading),
                                )
                                .label(
                                    Label::themed("d", "Proximity edge glow across tiles")
                                        .tone(LabelTone::Muted),
                                ),
                        )
                        .elevation(4)
                        .accent(
                            Light::border_spot_at(0.32, 0.28)
                                .thickness(2.0)
                                .inner_wash(0.18)
                                .color(col),
                        ),
                    ),
            )
            .row(
                Row::new("ai_cards")
                    .spacing(0, 12)
                    .card(
                        Thinking::new("th", "Thought process", ThinkingStatus::Done)
                            .duration_seconds(4)
                            .expanded(true)
                            .step("Matched CPU and WGSL shader parity within 2 LSB.")
                            .step("Confirmed zero idle wakeups at rest.")
                            .view(),
                    )
                    .card(
                        AgentPlan::new("ap", "Execution Plan")
                            .step(PlanStep::new("Build shaders", PlanStepStatus::Done))
                            .step(
                                PlanStep::new("Verify parity", PlanStepStatus::Running)
                                    .detail("Testing 12 cases"),
                            )
                            .step(PlanStep::new("Render showcase", PlanStepStatus::Pending))
                            .view(),
                    ),
            )
            .card(
                TraceWaterfall::new("wf", "Agent Run Trace")
                    .bar_width(175)
                    .span(TraceSpan::new("coordinator", 0, 640).kind(TraceSpanKind::Agent))
                    .span(
                        TraceSpan::new("reason_step", 35, 290)
                            .depth(1)
                            .kind(TraceSpanKind::Model)
                            .meta("1.6k"),
                    )
                    .span(
                        TraceSpan::new("grep_shaders", 340, 175)
                            .depth(1)
                            .kind(TraceSpanKind::Retrieval),
                    )
                    .span(
                        TraceSpan::new("write_patch", 530, 105)
                            .depth(1)
                            .kind(TraceSpanKind::Tool)
                            .status(TraceSpanStatus::Error),
                    )
                    .view(),
            )
    }

    let mut ui = Ui::default();
    ui.set_transitions(true);
    ui.set_view(
        Column::new("showcase", Rect::new(0, 0, W as i32, H as i32))
            .spacing(0, 0)
            .row(
                Row::new("cols")
                    .spacing(0, 0)
                    .column(panel("light_col", "Editorial Light", Theme::editorial()))
                    .width(Width::Fixed((W / 2) as u16))
                    .column(panel("dark_col", "Editorial Dark", Theme::editorial_dark()))
                    .width(Width::Fixed((W / 2) as u16)),
            ),
    );
    ui.advance_motion(Duration::from_millis(620));

    let mut text = TextEngine::new(FONT, "IBM Plex Sans")?;
    let mut scene = Scene::default();
    scene.rect(
        Rect::new(0, 0, (W / 2) as i32, H as i32),
        Rect::new(0, 0, W as i32, H as i32),
        Theme::editorial().colors.background,
    );
    scene.rect(
        Rect::new((W / 2) as i32, 0, (W / 2) as i32, H as i32),
        Rect::new(0, 0, W as i32, H as i32),
        Theme::editorial_dark().colors.background,
    );
    text.append_ui_sync(&mut scene, &mut ui)?;

    let mut surface = CpuSurface::new(W, H)?;
    surface.render(&scene);
    let mut ppm = Vec::new();
    surface.write_ppm(&mut ppm)?;
    let header = format!("P6\n{W} {H}\n255\n");
    let px = ppm.strip_prefix(header.as_bytes()).expect("PPM header");
    assert_eq!(px.len(), W as usize * H as usize * 3);
    assert!(px.iter().any(|&b| b != px[0]));

    if let Some(out) = std::env::var_os("LUTARA_SHOWCASE_PPM") {
        std::fs::write(out, &ppm)?;
    }
    Ok(())
}

#[test]
fn overlay_distance_scaled_durations_and_settlement() {
    let mut ui = Ui::default();
    ui.set_transitions(true);
    let view = Column::new("root", Rect::new(0, 0, 520, 260))
        .spacing(12, 12)
        .overlay(Overlay::tooltip("tip", "Hint", "Quick tip"))
        .overlay(Overlay::dropdown("menu", "Actions").option(MenuItem::new(1, "Open")))
        .overlay(Overlay::dialog("dlg", "Confirm", "Proceed?").option(MenuItem::new(1, "Yes")));
    ui.set_view(view);
    assert_eq!(ui.next_frame(), None);

    let find = |ui: &Ui, role| {
        ui.semantics()
            .find(|n| n.role == role)
            .map(|n| center(n.bounds))
            .unwrap()
    };

    // Tooltip opens with 150ms fade and settles to zero idle wakeups.
    let (tx, ty) = find(&ui, Role::Tooltip);
    ui.dispatch(Input::PointerMove { x: tx, y: ty });
    assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
    ui.advance_motion(Duration::from_millis(120));
    assert!(
        ui.next_frame().is_some(),
        "tooltip entrance should still be running past 120ms"
    );
    ui.advance_motion(Duration::from_millis(40));
    assert_eq!(ui.next_frame(), None);
    ui.dispatch(Input::PointerMove { x: 510, y: 250 });

    // Dropdown opens with 180ms fade and settles cleanly.
    let (mx, my) = find(&ui, Role::Dropdown);
    ui.dispatch(Input::PointerDown { x: mx, y: my });
    ui.dispatch(Input::PointerUp { x: mx, y: my });
    ui.advance_motion(Duration::from_millis(150));
    assert!(
        ui.next_frame().is_some(),
        "dropdown entrance should run past tooltip 150ms"
    );
    ui.advance_motion(Duration::from_millis(40));
    assert_eq!(ui.next_frame(), None);
    ui.dispatch(Input::Key(Key::Escape, KeyState::Down));

    // Dialog opens with 240ms fade and settles cleanly.
    let (dx, dy) = find(&ui, Role::Dialog);
    ui.dispatch(Input::PointerDown { x: dx, y: dy });
    ui.dispatch(Input::PointerUp { x: dx, y: dy });
    ui.advance_motion(Duration::from_millis(200));
    assert!(
        ui.next_frame().is_some(),
        "dialog entrance should run past menu 180ms"
    );
    ui.advance_motion(Duration::from_millis(50));
    assert_eq!(ui.next_frame(), None);
}

#[test]
fn citations_singularizes_default_sources_and_preserves_custom_heading() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 420, 260))
            .spacing(12, 12)
            .column(
                Citations::new("one", "Sources")
                    .source(CitationSource::new(1, "lutara.kaivylabs.com", "Docs"))
                    .view(),
            )
            .column(
                Citations::new("two", "Sources")
                    .source(CitationSource::new(1, "a.example", "One"))
                    .source(CitationSource::new(2, "b.example", "Two"))
                    .view(),
            )
            .column(
                Citations::new("id_loc", "Sumber")
                    .source(CitationSource::new(1, "id.example", "Satu"))
                    .view(),
            ),
    );
    let labels: Vec<&str> = ui.semantics().map(|n| n.label).collect();
    assert!(labels.contains(&"1 Source"), "{labels:?}");
    assert!(labels.contains(&"2 Sources"), "{labels:?}");
    assert!(labels.contains(&"1 Sumber"), "{labels:?}");
}

#[test]
fn vertical_underline_tabs_settle_cleanly_without_idle_frames() {
    let mut ui = Ui::default();
    ui.set_transitions(true);
    let mk = |sel: &'static str| {
        Column::new("root", Rect::new(0, 0, 260, 200)).column(
            Tabs::new("vtabs", sel)
                .tab_style(TabStyle::Underline)
                .tab("general", "General")
                .tab("theme", "Theme")
                .tab("security", "Security")
                .view_vertical(),
        )
    };
    ui.set_view(mk("general"));
    assert_eq!(ui.next_frame(), None);
    ui.set_view(mk("theme"));
    for _ in 0..80 {
        ui.advance_motion(Duration::from_millis(16));
    }
    assert_eq!(ui.next_frame(), None);
}

#[test]
fn accordion_view_matches_build_and_stays_lazy() {
    let mk_view = || {
        Column::new("root", Rect::new(0, 0, 320, 240)).column(
            Accordion::new("faq", "FAQ", Some("a"))
                .section(Button::themed("a", "Open section"), || {
                    Column::nested("body_a").label(Label::themed("txt_a", "Mounted"))
                })
                .section(Button::themed("b", "Closed section"), || {
                    panic!("closed accordion section must not build")
                })
                .view(),
        )
    };
    let mk_build = || {
        Column::new("root", Rect::new(0, 0, 320, 240)).column(
            Accordion::new("faq", "FAQ", Some("a"))
                .section(Button::themed("a", "Open section"), || {
                    Column::nested("body_a").label(Label::themed("txt_a", "Mounted"))
                })
                .section(Button::themed("b", "Closed section"), || {
                    panic!("closed accordion section must not build")
                })
                .build(),
        )
    };
    let mut u1 = Ui::default();
    let mut u2 = Ui::default();
    u1.set_view(mk_view());
    u2.set_view(mk_build());
    let s1: Vec<_> = u1.semantics().map(|n| (n.role, n.label)).collect();
    let s2: Vec<_> = u2.semantics().map(|n| (n.role, n.label)).collect();
    assert_eq!(s1, s2);
    assert!(s1.iter().any(|(_, label)| *label == "Mounted"));
}

#[test]
fn badge_pulse_wakes_motion_and_respects_reduced_motion() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 320, 120))
            .badge(Badge::new("idle_b", "Static").dot(color!("#10b981"))),
    );
    assert_eq!(ui.next_frame(), None);

    ui.set_view(
        Column::new("root", Rect::new(0, 0, 320, 120)).badge(
            Badge::new("live_b", "Live")
                .dot(color!("#10b981"))
                .pulse(true),
        ),
    );
    assert!(ui.next_frame().is_some());
    assert!(ui.advance_motion(Duration::from_millis(120)));

    ui.set_reduced_motion(true);
    assert_eq!(ui.next_frame(), None);
    ui.set_reduced_motion(false);
    assert!(ui.next_frame().is_some());

    ui.set_view(Column::new("root", Rect::new(0, 0, 320, 120)).badge(Badge::new("off", "Off")));
    assert_eq!(ui.next_frame(), None);
}

#[test]
fn overlay_exit_ghost_releases_semantics_immediately_and_settles() {
    let mut ui = Ui::default();
    ui.set_transitions(true);
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 520, 360))
            .spacing(12, 12)
            .overlay(
                Overlay::dropdown("menu", "Actions")
                    .option(MenuItem::new(1, "Rename"))
                    .option(MenuItem::new(2, "Delete")),
            ),
    );
    let trigger = ui
        .semantics()
        .find(|n| n.role == Role::Dropdown)
        .expect("dropdown trigger");
    let (x, y) = center(trigger.bounds);
    ui.dispatch(Input::PointerDown { x, y });
    ui.dispatch(Input::PointerUp { x, y });
    assert!(ui.semantics().any(|n| n.role == Role::MenuItem));

    // Closing removes interactive menu items immediately while running a brief ghost fade.
    ui.dispatch(Input::Key(Key::Escape, KeyState::Down));
    assert!(
        !ui.semantics().any(|n| n.role == Role::MenuItem),
        "closed overlay must not leak stale interactive semantics"
    );
    assert!(
        ui.next_frame().is_some(),
        "closing overlay with transitions on should schedule a short exit fade"
    );
    // Default 120ms menu exit settles cleanly.
    for _ in 0..10 {
        ui.advance_motion(Duration::from_millis(16));
    }
    assert_eq!(ui.next_frame(), None);

    // Reduced motion skips the exit ghost entirely.
    ui.set_reduced_motion(true);
    ui.dispatch(Input::PointerDown { x, y });
    ui.dispatch(Input::PointerUp { x, y });
    ui.dispatch(Input::Key(Key::Escape, KeyState::Down));
    assert_eq!(ui.next_frame(), None);
}

#[cfg(feature = "cpu-headless")]
#[test]
fn avatar_status_shapes_and_input_success_render_cleanly() -> std::io::Result<()> {
    const FONT: &[u8] =
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf");
    let mut text = TextEngine::new(FONT, "IBM Plex Sans")?;
    let mut ui = Ui::default();
    let view = Column::new("root", Rect::new(0, 0, 480, 260))
        .spacing(16, 12)
        .theme(Theme::editorial_dark())
        .custom(
            AvatarGroup::new("team", "Team")
                .item(AvatarItem::new("Ayu Dewi").status(AvatarStatus::Online))
                .item(AvatarItem::new("Budi Santoso").status(AvatarStatus::Away))
                .item(AvatarItem::new("Citra Kirana").status(AvatarStatus::Busy))
                .item(
                    AvatarItem::new("Dian Pratama")
                        .status(AvatarStatus::Offline)
                        .status_color(color!("#94a3b8")),
                )
                .item(AvatarItem::new("Extra Member"))
                .view(),
        )
        .text_input(
            TextInput::new("domain", "Domain", "lutara.kaivylabs.com").success("Valid hostname"),
        )
        .badge(Badge::new("sync", "Synced").pulse(true));
    ui.set_view(view);
    let mut scene = Scene::default();
    let full = Rect::new(0, 0, 480, 260);
    scene.rect(full, full, Theme::editorial_dark().colors.background);
    text.append_ui_sync(&mut scene, &mut ui)?;
    let mut surface = CpuSurface::new(480, 260)?;
    surface.render(&scene);
    let mut ppm = Vec::new();
    surface.write_ppm(&mut ppm)?;
    assert!(!ppm.is_empty());
    assert_eq!(Theme::light().colors.highlight().3, 110);
    assert_eq!(Theme::dark().colors.highlight().3, 16);
    Ok(())
}
