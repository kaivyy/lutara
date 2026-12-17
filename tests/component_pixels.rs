//! Explicit deterministic captures. The fixture and font stay outside packages.
#![cfg(all(feature = "cpu-headless", feature = "desktop-gpu", target_os = "linux"))]
use lutara::{MenuItem, TextEngine, prelude::*};
use lutara_render_gpu::offscreen::OffscreenRenderer;
use std::path::PathBuf;
const SCREEN: Rect = Rect::new(0, 0, 1080, 630);

fn schedule(theme: Theme, glass: bool) -> Column {
    let fields = Column::settings_group(
        "preferences",
        "Delivery",
        "Schedule a recurring project summary.",
    )
    .spacing(
        i32::from(theme.spacing.section),
        i32::from(theme.spacing.gap),
    )
    .row(Row::date_picker("when", 2028, 2, 29).unwrap())
    .row(Row::time_picker("start", 9, 30).unwrap())
    .column(Column::range_slider("size", "File size (MB)", 10..=70, 0..=100).unwrap())
    .switch(Switch::new("notify", "Notify on completion", true))
    .row(Row::split_button(
        "actions",
        Button::themed("schedule", "Schedule report"),
        Overlay::dropdown("more", "More").option(MenuItem::new(1, "Save draft")),
    ));
    let card = Card::new("Schedule", fields);
    Column::new("report", SCREEN)
        .theme(theme)
        .spacing(32, 12)
        .label(Label::themed("title", "Project reports").tone(LabelTone::Heading))
        .card(if glass {
            card.liquid_glass(LiquidGlass::frosted().tint(Color(25, 32, 44, 136)))
        } else {
            card
        })
}

fn planner(theme: Theme, name: &str) -> Column {
    let dense = matches!(name, "studio" | "enterprise");
    let space = if dense { 12 } else { 20 };
    let date = Date::new(2028, 2, 14).unwrap();
    let calendar = DatePicker::new("deadline", date).range(Date::new(2028, 2, 18).unwrap());
    let left = Column::nested("dates")
        .spacing(space, 14)
        .label(Label::themed("dates_title", "Review window").tone(LabelTone::Subheading))
        .column(calendar.view())
        .row(Row::time_choices("start", 9, 30, &[(9, 0), (12, 0), (15, 30)]).unwrap());
    let people = [
        (1, "Art direction", true, false),
        (2, "Photography", true, false),
        (3, "Production", false, false),
        (4, "Editorial", false, true),
    ];
    let right = Column::nested("reviewers")
        .spacing(space, 14)
        .label(Label::themed("people_title", "Review teams").tone(LabelTone::Subheading))
        .column(
            MultiSelect::new("team", "Find a team", &people)
                .unwrap()
                .view(if name == "studio" { "photo" } else { "" }, 0),
        )
        .switch(Switch::new("notify", "Send reminders", true))
        .button(Button::themed("schedule", "Schedule review"));
    let card = |key, content| {
        let c = Card::new(key, content);
        if name == "glass" {
            c.liquid_glass(LiquidGlass::frosted().tint(Color(23, 29, 42, 162)))
        } else {
            c
        }
    };
    Column::new("planner", SCREEN)
        .theme(theme)
        .spacing(if dense { 24 } else { 36 }, 16)
        .label(Label::themed("section", "WORKSPACE   /   REVIEWS").tone(LabelTone::Caption))
        .label(Label::themed("name", "Campaign review").tone(LabelTone::Heading))
        .row(
            Row::new("panes")
                .spacing(0, 16)
                .column(
                    Column::nested("left")
                        .spacing(0, 0)
                        .card(card("date_card", left)),
                )
                .column(
                    Column::nested("right")
                        .spacing(0, 0)
                        .card(card("team_card", right)),
                ),
        )
}
#[test]
#[ignore = "explicit CPU and GPU evidence"]
fn component_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(std::env::var_os("LUTARA_CAPTURE_DIR").unwrap());
    std::fs::create_dir_all(&dir)?;
    let mut gpu = OffscreenRenderer::qualification()?;
    let mut capture = gpu.capture(1080, 630);
    let mut cpu = CpuSurface::new(1080, 630)?;
    let mut text = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;
    for (name, mut theme) in [
        ("light", Theme::light()),
        ("graphite", Theme::dark()),
        ("studio", Theme::studio()),
        ("enterprise", Theme::studio_light()),
        ("editorial", Theme::obsidian()),
        ("glass", Theme::slate()),
    ] {
        if name == "editorial" {
            theme.button_radius = 2;
            theme.card_radius = 3;
        }
        let mut ui = Ui::default();
        if name == "editorial" {
            theme.typography.heading = 38;
        }
        if name == "graphite" {
            theme.card_radius = 8;
            theme.button_radius = 6;
        }
        ui.set_measured_view(
            if name == "enterprise" {
                schedule(theme, false)
            } else {
                planner(theme, name)
            },
            &mut text,
        );
        ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
        if name == "graphite" {
            let t = ui
                .semantics()
                .find(|n| n.id.key() == "times")
                .unwrap()
                .target;
            ui.perform(t, Action::Activate);
            assert!(ui.semantics().any(|n| n.option == Some(540)));
        }
        let mut scene = Scene::default();
        scene.rect(SCREEN, SCREEN, theme.colors.background);
        if name == "glass" {
            scene.rounded_rect(
                Rect::new(395, 30, 330, 228),
                SCREEN,
                100,
                Color::rgb(46, 82, 106),
            );
            scene.rounded_rect(
                Rect::new(-120, 315, 360, 300),
                SCREEN,
                140,
                Color::rgb(54, 60, 103),
            );
        }
        text.append_ui_sync(&mut scene, &mut ui)?;
        let save = ui.semantics().find(|n| n.id.key() == "schedule").unwrap();
        assert_eq!(
            save.bounds, save.layout_bounds,
            "primary action clipped in {name}"
        );
        let path = dir.join(format!("{name}.ppm"));
        // A new scene at the same dimensions still needs one upload.
        gpu.invalidate_scene();
        let mut first = None;
        for _ in 0..2 {
            cpu.render(&scene);
            let mut soft = Vec::new();
            cpu.write_ppm(&mut soft)?;
            let mut pixels = Vec::new();
            capture.write_ppm_vec(&mut gpu, &scene, &path, &mut pixels)?;
            assert_eq!(pixels.len(), soft.len());
            if name != "glass" {
                assert!(
                    pixels.iter().zip(&soft).all(|(a, b)| a.abs_diff(*b) <= 3),
                    "CPU/GPU mismatch in {name}"
                );
            } else {
                assert!(gpu.fx_bytes().is_some());
            }
            if let Some((a, b)) = &first {
                assert!(a == &pixels, "GPU repeat {name}");
                assert!(b == &soft, "CPU repeat {name}");
            } else {
                std::fs::write(&path, &pixels)?;
                std::fs::write(dir.join(format!("cpu-{name}.ppm")), &soft)?;
                first = Some((pixels, soft));
            }
        }
        println!("{name} fx_bytes={:?}", gpu.fx_bytes());
    }
    Ok(())
}
