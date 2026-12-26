use super::*;

#[allow(clippy::module_inception)] // Test file convention matching sibling modules.
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn state_overrides_precede_variant_but_never_enable_a_disabled_button() {
        let mut ui = Ui::default();
        let hover = Color::rgb(20, 80, 100);
        let press = Color::rgb(10, 15, 25);
        for disabled in [false, true] {
            ui.set_view(
                Column::new("base", Rect::new(0, 0, 320, 80))
                    .theme(Theme::dark().compact())
                    .button(
                        Button::themed("play", "Play")
                            .state_fills(hover, press)
                            .variant(ButtonVariant::Outline)
                            .disabled(disabled),
                    ),
            );
            let n = &ui.layout.nodes[0];
            for pressed in [false, true] {
                let state = Interaction {
                    hovered: true,
                    pressed,
                    focused: false,
                };
                assert_eq!(
                    fill(n, state) == Some(if pressed { press } else { hover }),
                    !disabled
                );
            }
        }
    }
    #[test]
    fn settled_overlay_does_not_restart_on_pointer_motion() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        ui.set_view(
            Column::new("page", Rect::new(0, 0, 320, 210))
                .overlay(Overlay::dropdown("menu", "Open").option(MenuItem::new(1, "Track"))),
        );
        let owner = ui.layout.nodes[0].leaf.id;
        ui.show(owner, None, None);
        assert_eq!(ui.motion.overlay_fades.len(), 1);
        ui.advance_motion(Duration::from_secs(1));
        ui.dispatch(Input::PointerMove { x: 300, y: 200 });
        assert!(ui.motion.overlay_fades.is_empty());
        assert_eq!(ui.next_frame(), None);
    }
    #[test]
    fn checkbox_motion_retargets_without_changing_the_committed_semantics() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        let toggle = |on| {
            Column::new("p", Rect::new(0, 0, 240, 120)).checkbox(Checkbox::new("k", "Keep", on))
        };
        ui.set_view(toggle(false));
        ui.set_view(toggle(true));
        assert!(ui.advance_motion(Duration::from_millis(40)));
        let speed = ui.motion.scalars[0].velocity;
        assert!(speed > 0.);
        ui.set_view(toggle(false));
        assert_eq!(ui.motion.scalars[0].velocity, speed);
        ui.advance_motion(Duration::from_secs(2));
        assert_eq!(ui.next_frame(), None);
    }
    #[test]
    fn tooltip_deadline_cancels_without_periodic_redraw() {
        let mut ui = Ui::default();
        ui.set_tooltip_delay(300);
        ui.set_view(
            Column::new("tip", Rect::new(0, 0, 340, 240)).overlay(Overlay::tooltip(
                "hint",
                "Format",
                "Choose a format",
            )),
        );
        ui.dispatch(Input::PointerMove { x: 8, y: 8 });
        ui.take_redraw();
        assert!(!ui.advance_motion(Duration::from_millis(290)));
        assert!(!ui.take_redraw());
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(10)));
        ui.dispatch(Input::PointerLeave);
        assert_eq!(ui.next_frame(), None);
        ui.dispatch(Input::PointerMove { x: 8, y: 8 });
        assert!(ui.advance_motion(Duration::from_millis(300)));
        assert_eq!(ui.export_hierarchy().overlays.len(), 1);
        assert_eq!(ui.next_frame(), None);
        ui.dispatch(Input::Cancel);
        assert!(ui.export_hierarchy().overlays.is_empty());
    }
    fn view(active: bool, disabled: bool) -> Column {
        Column::new("load", Rect::new(0, 0, 280, 200))
            .disabled(disabled)
            .spinner(Spinner::new("busy", "Loading").active(active))
    }
    #[test]
    fn motion_deadlines_require_visible_enabled_content() {
        let mut ui = Ui::default();
        assert_eq!(ui.next_frame(), None);
        ui.set_view(view(true, false));
        ui.take_redraw();
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(80)));
        assert!(!ui.advance_motion(Duration::from_millis(79)));
        assert!(!ui.take_redraw());
        assert!(ui.advance_motion(Duration::from_millis(1)));
        assert!(ui.take_redraw());
        ui.set_reduced_motion(true);
        assert!(ui.next_frame().is_none());
        ui.set_reduced_motion(false);
        for v in [
            view(true, true),
            view(false, false),
            view(true, false).height(0),
            Column::new("none", Rect::new(0, 0, 1, 1)),
        ] {
            ui.set_view(view(true, false));
            ui.set_view(v);
            assert!(ui.next_frame().is_none());
        }
    }
    #[test]
    #[cfg(feature = "text")]
    fn motion_bindings_match_full_repaint_without_layout() {
        use crate::core::{Paint, scene_paint};
        let mut engine = crate::TextEngine::new(
            include_bytes!(
                "../../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
            ),
            "IBM Plex Sans",
        )
        .unwrap();
        let mut ui = Ui::default();
        ui.set_transitions(true);
        ui.set_view(view(true, false).button(Button::themed("go", "Open")));
        ui.dispatch(Input::PointerMove { x: 4, y: 34 });
        let mut scene = Scene::default();
        engine.append_ui(&mut scene, &ui).unwrap();
        ui.take_redraw();
        let revision = ui.revision;
        for elapsed in [40, 40, 40, 80] {
            assert!(ui.advance_motion(Duration::from_millis(elapsed)));
            assert!(ui.refresh_motion(&mut scene));
            assert!(ui.take_redraw());
            let mut full = Scene::default();
            engine.append_ui(&mut full, &ui).unwrap();
            let fills = |s: &Scene| {
                scene_paint(s)
                    .iter()
                    .filter_map(|p| {
                        if let Paint::Rounded { color, .. } = p {
                            Some(*color)
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>()
            };
            assert_eq!(fills(&scene), fills(&full));
            assert_eq!(ui.revision, revision);
        }
        ui.set_view(view(false, false));
        assert!(!ui.refresh_motion(&mut scene));
    }
    #[test]
    fn motion_retargets_and_settles() {
        let mut ui = Ui::default();
        let view = |disabled| {
            Column::new("root", Rect::new(0, 0, 200, 100))
                .button(Button::themed("go", "Open").disabled(disabled))
        };
        ui.set_transitions(true);
        ui.set_view(view(false));
        ui.dispatch(Input::PointerMove { x: 4, y: 4 });
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
        ui.advance_motion(Duration::from_millis(60));
        let middle = ui.motion.fades[0].color();
        ui.dispatch(Input::PointerDown { x: 4, y: 4 });
        assert_eq!(ui.motion.fades[0].from, middle);
        ui.advance_motion(Duration::from_millis(120));
        assert_eq!(ui.next_frame(), None);
        ui.set_view(view(true));
        assert!(ui.next_frame().is_some());
        ui.set_reduced_motion(true);
        assert_eq!(ui.next_frame(), None);
        ui.set_reduced_motion(false);
        ui.set_view(view(false));
        ui.set_view(Column::new("empty", Rect::new(0, 0, 100, 100)));
        ui.take_redraw();
        for _ in 0..1000 {
            assert_eq!(ui.next_frame(), None);
            assert!(!ui.advance_motion(Duration::from_secs(1)));
            assert!(!ui.take_redraw());
        }
    }

    #[test]
    fn generalized_switch_slider_and_overlay_motion_retarget_and_settle() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        ui.set_transition_easing(Easing::EaseOut);
        let mk = |on, val| {
            Column::new("root", Rect::new(0, 0, 320, 220))
                .switch(Switch::new("dark", "Dark mode", on))
                .slider(Slider::new("vol", "Volume", val, 0..=100, 10))
                .overlay(Overlay::dropdown("menu", "Menu").option(MenuItem::new(1, "One")))
        };
        ui.set_view(mk(false, 20));
        assert_eq!(ui.next_frame(), None);

        // Toggle switch + step slider -> spawns velocity-preserving springs.
        ui.set_view(mk(true, 80));
        assert!(ui.next_frame().is_some());
        assert!(ui.advance_motion(Duration::from_millis(32)));
        let mid_vel = ui.motion.scalars[0].velocity;
        assert!(mid_vel > 0.0);

        // Interrupt mid-flight back to OFF -> velocity is preserved, no discontinuity.
        ui.set_view(mk(false, 80));
        assert_eq!(ui.motion.scalars[0].velocity, mid_vel);
        assert_eq!(ui.motion.scalars[0].target, 0.0);

        // Settles cleanly back to zero idle deadlines.
        for _ in 0..40 {
            ui.advance_motion(Duration::from_millis(50));
        }
        assert_eq!(ui.next_frame(), None);

        // Reduced motion clears active springs immediately.
        ui.set_view(mk(true, 40));
        assert!(ui.next_frame().is_some());
        ui.set_reduced_motion(true);
        assert_eq!(ui.next_frame(), None);
    }

    #[test]
    fn liquid_glass_tab_capsule_slides_swells_trails_and_settles_to_zero_idle() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        let mk = |sel: &'static str| {
            Column::new("root", Rect::new(0, 0, 480, 120)).row(
                crate::Tabs::new("nav", sel)
                    .glass_pill()
                    .tab("day", "Day")
                    .tab("week", "Week")
                    .tab("month", "Month")
                    .tab("year", "Year")
                    .view(),
            )
        };
        ui.set_view(mk("day"));
        assert_eq!(ui.next_frame(), None);
        assert_eq!(ui.motion.tab_lenses.len(), 1);
        let start_cx = ui.motion.tab_lenses[0].cx;

        // Switching from Day -> Month starts the sliding liquid bubble + trailing drop.
        ui.set_view(mk("month"));
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
        assert!(ui.motion.tab_lenses[0].animating);
        assert!(ui.advance_motion(Duration::from_millis(64)));
        let mid = &ui.motion.tab_lenses[0];
        assert!(mid.cx > start_cx + 10.0, "bubble must advance rightward");
        assert!(
            mid.swell > 0.35,
            "bubble must swell mid-flight: {}",
            mid.swell
        );
        assert!(
            mid.tail_cx < mid.cx - 4.0,
            "trailing water droplet must lag behind moving bubble: tail={} cx={}",
            mid.tail_cx,
            mid.cx
        );

        // Retargeting mid-flight reverses smoothly without panic or NaN.
        ui.set_view(mk("day"));
        assert!(ui.advance_motion(Duration::from_millis(48)));
        assert!(ui.motion.tab_lenses[0].cx.is_finite());

        // Advancing long enough deterministically converges to zero idle redraws.
        for _ in 0..80 {
            ui.advance_motion(Duration::from_millis(16));
        }
        assert_eq!(ui.next_frame(), None);
        assert!(!ui.motion.tab_lenses[0].animating);

        // Reduced motion jumps immediately with zero animation frames.
        ui.set_reduced_motion(true);
        ui.set_view(mk("year"));
        assert_eq!(ui.next_frame(), None);
        assert!(!ui.motion.tab_lenses[0].animating);
    }

    #[test]
    fn ordinary_solid_rounded_and_underline_tabs_slide_without_bubble_and_settle() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        let mk = |sel: &'static str| {
            Column::new("root", Rect::new(0, 0, 480, 120)).row(
                crate::Tabs::new("plain", sel)
                    .tab_style(TabStyle::Segmented)
                    .size(ButtonSize::Medium)
                    .active_style(
                        ButtonStyle::default()
                            .fill(Color::rgb(24, 24, 27))
                            .foreground(Color::rgb(255, 255, 255))
                            .radius(24),
                    )
                    .tab("day", "Day")
                    .tab("week", "Week")
                    .tab("month", "Month")
                    .view(),
            )
        };
        ui.set_view(mk("day"));
        assert_eq!(ui.next_frame(), None);
        let start_cx = ui.motion.tab_lenses[0].cx;

        ui.set_view(mk("month"));
        assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
        assert!(ui.advance_motion(Duration::from_millis(48)));
        let mid = &ui.motion.tab_lenses[0];
        assert!(mid.cx > start_cx + 10.0);
        // Solid ordinary pills glide crisply without liquid bubble swell or droplet tail.
        assert_eq!(mid.swell, 0.0);
        assert_eq!(mid.tail_cx, mid.cx);

        for _ in 0..50 {
            ui.advance_motion(Duration::from_millis(16));
        }
        assert_eq!(ui.next_frame(), None);
    }

    #[test]
    fn liquid_motion_contained_keeps_capsule_flush_without_tail_and_settles() {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        let mk = |sel: &'static str| {
            Column::new("root", Rect::new(0, 0, 480, 120)).row(
                crate::Tabs::new("contained", sel)
                    .glass_pill()
                    .liquid_motion(crate::LiquidMotion::contained())
                    .tab("day", "Day")
                    .tab("week", "Week")
                    .tab("month", "Month")
                    .view(),
            )
        };
        ui.set_view(mk("day"));
        let start_cx = ui.motion.tab_lenses[0].cx;
        ui.set_view(mk("month"));
        assert!(ui.advance_motion(Duration::from_millis(64)));
        let mid = &ui.motion.tab_lenses[0];
        assert!(mid.cx > start_cx + 10.0);
        // Contained mode keeps droplet tail strictly disabled (0 lag) and never overflows bar height.
        assert_eq!(mid.tail_cx, mid.cx);
        for _ in 0..80 {
            ui.advance_motion(Duration::from_millis(16));
        }
        assert_eq!(ui.next_frame(), None);
    }

    #[test]
    #[cfg(feature = "text")]
    fn spinner_mask_bindings_match_full_repaint_across_all_variants() {
        use crate::core::{Paint, scene_paint};
        let mut engine = crate::TextEngine::new(
            include_bytes!(
                "../../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
            ),
            "IBM Plex Sans",
        )
        .unwrap();
        let masks = |s: &Scene| {
            scene_paint(s)
                .iter()
                .filter_map(|p| {
                    if let Paint::Mask {
                        color, coverage, ..
                    } = p
                    {
                        Some((*color, coverage.as_ref().to_vec()))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };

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
                Column::new("sp_root", Rect::new(0, 0, 260, 140))
                    .spinner(
                        Spinner::new("s", "Running")
                            .variant(variant)
                            .size(20)
                            .stroke_width(2.0),
                    )
                    .button(
                        Button::themed("b", "Save")
                            .loading(true)
                            .spinner_variant(variant),
                    ),
            );
            assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
            let mut scene = Scene::default();
            engine.append_ui(&mut scene, &ui).unwrap();
            ui.take_redraw();
            let initial_masks = masks(&scene);
            assert!(initial_masks.len() >= 2);
            let mut changed_at_least_once = false;
            for _ in 0..5 {
                assert!(ui.advance_motion(Duration::from_millis(48)));
                assert!(ui.refresh_motion(&mut scene));
                assert!(ui.take_redraw());
                let mut full = Scene::default();
                engine.append_ui(&mut full, &ui).unwrap();
                let updated = masks(&scene);
                assert_eq!(updated, masks(&full));
                if updated != initial_masks {
                    changed_at_least_once = true;
                }
            }
            assert!(changed_at_least_once);
        }
    }
}
