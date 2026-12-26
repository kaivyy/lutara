//! Explicit deterministic captures. The fixture and font stay outside packages.
#![cfg(all(
    feature = "cpu-headless",
    feature = "desktop-gpu",
    any(target_os = "linux", target_os = "windows")
))]
use lutara::{MenuItem, TextEngine, prelude::*};
use lutara_render_gpu::offscreen::OffscreenRenderer;
use std::path::PathBuf;
#[path = "../src/capture_isolation.rs"]
mod capture_isolation;
const SCREEN: Rect = Rect::new(0, 0, 1080, 630);

fn capture_dir(suite: &str) -> std::io::Result<PathBuf> {
    let slug = capture_isolation::gpu_adapter_slug();
    capture_isolation::require_capture_dir("LUTARA_CAPTURE_DIR", &slug, suite)
}

#[test]
#[ignore = "requires a Vulkan or DX12 adapter"]
fn readback_can_reuse_buffer_after_capture_error() -> Result<(), Box<dyn std::error::Error>> {
    let mut gpu = OffscreenRenderer::qualification()?;
    let mut capture = gpu.capture(17, 9);
    let mut scene = Scene::default();
    let viewport = Rect::new(0, 0, 17, 9);
    scene.rect(viewport, viewport, Color(9, 15, 22, 255));
    let path = std::path::Path::new("readback-error-check");
    let mut pixels = Vec::new();
    capture.set_alpha_check(Some(0));
    assert!(
        capture
            .write_ppm_vec(&mut gpu, &scene, path, &mut pixels)
            .is_err()
    );
    capture.set_alpha_check(Some(255));
    pixels.clear();
    capture.write_ppm_vec(&mut gpu, &scene, path, &mut pixels)?;
    assert_eq!(&pixels[..12], b"P6\n17 9\n255\n");
    assert_eq!(pixels.len(), 12 + 17 * 9 * 3);
    Ok(())
}

#[test]
#[ignore = "requires a Vulkan or DX12 adapter"]
fn motion_mask_reuses_unchanged_bytes() -> Result<(), Box<dyn std::error::Error>> {
    use lutara_core::internal::{scene_mask, scene_push_motion};
    let mut gpu = OffscreenRenderer::qualification()?;
    let mut capture = gpu.capture(17, 9);
    let viewport = Rect::new(0, 0, 17, 9);
    let mask_bounds = Rect::new(2, 2, 3, 2);
    let scene = |coverage: [u8; 6]| {
        let mut scene = Scene::default();
        scene_mask(
            &mut scene,
            mask_bounds,
            viewport,
            Color(255, 255, 255, 255),
            coverage.into(),
        );
        scene_push_motion(&mut scene, 0, 0, None);
        scene
    };
    let first = scene([0, 0, 0, 0, 0, 255]);
    let second = scene([255, 0, 0, 0, 0, 0]);
    let name = std::path::Path::new("motion-mask");
    let mut before = Vec::new();
    capture.write_ppm_vec(&mut gpu, &first, name, &mut before)?;
    assert_eq!(gpu.update_colors(&first), 0);
    assert_eq!(gpu.update_colors(&second), 8);
    assert_eq!(gpu.update_colors(&second), 0);
    let mut after = Vec::new();
    capture.write_ppm_vec(&mut gpu, &second, name, &mut after)?;
    gpu.invalidate_scene();
    let mut rebuilt = Vec::new();
    capture.write_ppm_vec(&mut gpu, &second, name, &mut rebuilt)?;
    assert_ne!(before, after);
    assert_eq!(after, rebuilt);
    Ok(())
}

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

#[test]
#[ignore = "explicit CPU and GPU evidence"]
fn review_calendar_and_submenu() -> Result<(), Box<dyn std::error::Error>> {
    let dir = capture_dir("component-review-calendar")?;
    let area = Rect::new(0, 0, 920, 696);
    let mut gpu = OffscreenRenderer::qualification()?;
    let mut text = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;
    for (slug, theme, scale) in [
        ("review-rich-light", Theme::light(), 1.0),
        ("review-rich-dark-125", Theme::studio(), 1.25),
        ("review-calendar-light", Theme::light(), 1.0),
        ("review-calendar-dark-125", Theme::studio(), 1.25),
    ] {
        let (w, h) = ((920.0 * scale) as u32, (696.0 * scale) as u32);
        text.set_scale(scale);
        let mut cpu = CpuSurface::new(w, h)?;
        let mut capture = gpu.capture(w, h);
        let mut ui = Ui::default();
        if slug.starts_with("review-rich") {
            let title = "Publication notes";
            let mut doc = RichDocument::new(
                "Design review
Keep the selected date visible when the review window spans two months. Check narrow layouts before sending the proof.

Next step   Share the approved changes with the editorial team.",
            )
            .unwrap();
            let emphasis = RunStyle {
                color: Some(theme.colors.focus),
                weight: Some(650),
                italic: None,
            };
            assert!(doc.format(0..13, emphasis));
            let start = doc.text().find("Next step").unwrap();
            assert!(doc.format(start..start + 9, emphasis));
            let start = doc.text().find("selected date").unwrap();
            assert!(doc.format(
                start..start + 13,
                RunStyle {
                    italic: Some(true),
                    ..RunStyle::default()
                }
            ));
            ui.set_measured_view(
                Column::new("proof", area)
                    .theme(theme)
                    .spacing(36, 16)
                    .label(Label::themed("title", title).tone(LabelTone::Heading))
                    .rich_text_editor(RichTextEditor::new("notes", "Editorial brief", &doc, 7))
                    .rich_text_editor(
                        RichTextEditor::new("snapshot", "Read-only proof", &doc, 7).read_only(true),
                    ),
                &mut text,
            );
            ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
            ui.dispatch(Input::Key(Key::Home, KeyState::Down));
            for _ in 0..9 {
                ui.dispatch(Input::Shift(Key::ArrowRight));
            }
            assert!(
                ui.semantics()
                    .any(|n| n.selection.is_some_and(|(a, b)| a != b))
            );
        } else {
            let calendar = DatePicker::new("dates", Date::new(2028, 2, 26).unwrap())
                .range(Date::new(2028, 3, 3).unwrap())
                .months(2);
            let menu = Submenu::new("export", "Export proof")
                .branch(1, "Document", vec![MenuItem::new(11, "PDF proof")])
                .branch(2, "Image", vec![MenuItem::new(22, "PNG proof")]);
            let left = Column::nested("schedule")
                .spacing(16, 10)
                .label(Label::themed("section", "Review window").tone(LabelTone::Subheading))
                .column(calendar.view());
            let right = Column::nested("attachments")
                .spacing(16, 12)
                .label(Label::themed("section", "Attachments").tone(LabelTone::Subheading))
                .column(
                    FileUpload::new("upload", "Reference files")
                        .native_drop(true)
                        .view(),
                )
                .overlay(menu.view());

            ui.set_measured_view(
                Column::new("proof", area)
                    .theme(theme)
                    .spacing(30, 16)
                    .label(Label::themed("title", "Publication review").tone(LabelTone::Heading))
                    .row(Row::new("body").spacing(0, 12).column(left).column(right)),
                &mut text,
            );
            for label in ["Export proof", "Document"] {
                let target = ui
                    .semantics()
                    .find(|node| node.label == label)
                    .unwrap()
                    .target;
                ui.perform(target, Action::Activate);
            }
            assert!(ui.semantics().any(|node| node.label == "March 2028"));
            assert!(
                ui.semantics()
                    .any(|node| node.label == "PDF proof" && node.focused)
            );
        }
        let mut scene = Scene::default();
        scene.rect(area, area, theme.colors.background);
        text.append_ui_sync(&mut scene, &mut ui)?;
        capture.set_scale(scale);
        gpu.invalidate_scene();
        let path = dir.join(format!("{slug}.ppm"));
        let mut first = (Vec::new(), Vec::new());
        for repeat in [false, true] {
            cpu.render_scaled(&scene, scale);
            let mut soft = Vec::new();
            cpu.write_ppm(&mut soft)?;
            let mut pixels = Vec::new();
            capture.write_ppm_vec(&mut gpu, &scene, &path, &mut pixels)?;
            assert_eq!(pixels.len(), soft.len());
            let max = pixels
                .iter()
                .zip(&soft)
                .map(|(a, b)| a.abs_diff(*b))
                .max()
                .unwrap();
            println!("{slug} repeat={repeat} max_cpu_gpu_rgb_delta={max}");
            assert!(max <= 3);
            if repeat {
                assert!(first == (pixels, soft), "unstable repeat in {slug}");
            } else {
                std::fs::write(&path, &pixels)?;
                std::fs::write(dir.join(format!("cpu-{slug}.ppm")), &soft)?;
                first = (pixels, soft);
            }
        }
    }
    capture_isolation::write_capture_manifest(&dir)?;
    Ok(())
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
    let dir = capture_dir("component-pixels")?;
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
    capture_isolation::write_capture_manifest(&dir)?;
    Ok(())
}

#[test]
#[ignore = "explicit liquid glass CPU and GPU showcase"]
fn liquid_glass_showcase() -> Result<(), Box<dyn std::error::Error>> {
    use lutara::prelude::*;
    use lutara::{Accent, BackdropBlur, Mesh, SurfaceStyle, TabStyle};

    let dir = capture_dir("liquid-glass")?;
    let w = 1280u32;
    let h = 560u32;
    let full = Rect::new(0, 0, w as i32, h as i32);
    let mut gpu = OffscreenRenderer::qualification()?;
    let mut capture = gpu.capture(w, h);
    let mut cpu = CpuSurface::new(w, h)?;
    let mut text = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;

    for (slug, dark) in [("liquid-glass-light", false), ("liquid-glass-dark", true)] {
        let theme = if dark {
            Theme::zinc_dark()
        } else {
            Theme::zinc()
        };
        let ink = if dark {
            Color::rgb(250, 250, 252)
        } else {
            Color::rgb(14, 16, 22)
        };
        let muted_ink = if dark {
            Color(232, 236, 244, 210)
        } else {
            Color(38, 44, 58, 215)
        };
        let tab_inactive_ink = if dark {
            Color(235, 240, 250, 195)
        } else {
            Color(24, 28, 38, 190)
        };
        let dock_glass = if dark {
            LiquidGlass::pill().tint(Color(24, 28, 38, 72))
        } else {
            LiquidGlass::pill().tint(Color(255, 255, 255, 76))
        };
        let active_capsule_glass = if dark {
            LiquidGlass::capsule().tint(Color(255, 255, 255, 30))
        } else {
            LiquidGlass::capsule().tint(Color(255, 255, 255, 92))
        };
        let card_glass = if dark {
            LiquidGlass::card_dark()
        } else {
            LiquidGlass::card_light()
        };
        let clear_btn_glass = if dark {
            LiquidGlass::capsule().tint(Color(255, 255, 255, 26))
        } else {
            LiquidGlass::capsule().tint(Color(255, 255, 255, 64))
        };
        let pill_style = ButtonStyle {
            foreground: Some(ink),
            radius: Some(24),
            shadow: Some(6),
            ..ButtonStyle::default()
        };
        let range = RangeSlider::new("vol", "Optical Refraction", 28..=82, 0..=100).unwrap();
        let rating = Rating::new("clarity", "Clarity", 5, 5).unwrap();

        let pill_bar = Card::new(
            "Liquid Glass Dock",
            Column::nested("pill_col").spacing(4, 0).row(
                Row::new("pill_row")
                    .align(Align::Center)
                    .spacing(4, 14)
                    .label(
                        Label::themed("brand", "LUTARA · LIQUID GLASS")
                            .text_style(TextStyle::new(14, ink).weight(700)),
                    )
                    .width(Width::Content)
                    .row(
                        Tabs::new("glass_nav", "optics")
                            .glass_pill()
                            .liquid_glass(active_capsule_glass)
                            .active_style(ButtonStyle {
                                foreground: Some(ink),
                                radius: Some(24),
                                shadow: Some(6),
                                ..ButtonStyle::default()
                            })
                            .inactive_style(ButtonStyle {
                                foreground: Some(tab_inactive_ink),
                                hover_fill: Some(if dark {
                                    Color(255, 255, 255, 24)
                                } else {
                                    Color(0, 0, 0, 16)
                                }),
                                radius: Some(24),
                                ..ButtonStyle::default()
                            })
                            .tab("optics", "Optics")
                            .tab("capsules", "Capsules")
                            .tab("surfaces", "Surfaces")
                            .tab("motion", "Motion")
                            .view(),
                    )
                    .width(Width::Content)
                    .button(
                        Button::themed("cta_glass", "Get Started")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Medium)
                            .liquid_glass(LiquidGlass::capsule().tint(Color(37, 99, 235, 118)))
                            .style(ButtonStyle {
                                foreground: Some(Color::rgb(255, 255, 255)),
                                radius: Some(24),
                                shadow: Some(6),
                                ..ButtonStyle::default()
                            }),
                    )
                    .width(Width::Content),
            ),
        )
        .elevation(18)
        .liquid_glass(dock_glass)
        .surface(SurfaceStyle::new().radius(28));

        let glass_buttons_card = Card::titled(
            "caps_panel",
            "Liquid Glass Capsules & Buttons",
            Column::nested("caps_body")
                .spacing(0, 14)
                .label(
                    Label::themed(
                        "caps_desc",
                        "Real GPU-refracting capsules with convex bezel bending, 7-tap prism edges, and custom tint.",
                    )
                    .text_style(TextStyle::new(13, muted_ink))
                    .wrap(),
                )
                .row(
                    Row::new("caps_row1")
                        .spacing(6, 10)
                        .button(
                            Button::themed("gb_clear", "Clear Glass")
                                .variant(ButtonVariant::Ghost)
                                .liquid_glass(clear_btn_glass)
                                .style(pill_style),
                        )
                        .width(Width::Content)
                        .button(
                            Button::themed("gb_blue", "Ocean Tint")
                                .variant(ButtonVariant::Ghost)
                                .liquid_glass(
                                    LiquidGlass::capsule().tint(Color(37, 99, 235, 112)),
                                )
                                .style(
                                    ButtonStyle::new()
                                        .foreground(Color::rgb(255, 255, 255))
                                        .radius(24)
                                        .shadow(10)
                                        .shadow_color(Color(37, 99, 235, 115))
                                        .shadow_offset(0, 4),
                                ),
                        )
                        .width(Width::Content)
                        .button(
                            Button::themed("gb_rose", "Bordered Glass")
                                .variant(ButtonVariant::Ghost)
                                .liquid_glass(
                                    LiquidGlass::capsule().tint(Color(225, 29, 72, 96)),
                                )
                                .style(
                                    ButtonStyle::new()
                                        .foreground(Color::rgb(255, 255, 255))
                                        .border(Color(253, 164, 175, 220))
                                        .border_width(2)
                                        .radius(24)
                                        .shadow(6),
                                ),
                        )
                        .width(Width::Content)
                        .button(
                            Button::themed("gb_blur", "Plain Blur")
                                .variant(ButtonVariant::Ghost)
                                .backdrop(
                                    BackdropBlur::new(10)
                                        .tint(if dark {
                                            Color(255, 255, 255, 36)
                                        } else {
                                            Color(255, 255, 255, 130)
                                        })
                                        .saturation(125),
                                )
                                .style(
                                    ButtonStyle::new()
                                        .foreground(ink)
                                        .border(if dark {
                                            Color(255, 255, 255, 76)
                                        } else {
                                            Color(15, 23, 42, 42)
                                        })
                                        .radius(24)
                                        .shadow(0),
                                ),
                        )
                        .width(Width::Content),
                )
                .row(
                    Row::new("tracks_pair")
                        .spacing(0, 12)
                        .card(
                            Tabs::new("sub_seg", "week")
                                .glass_pill()
                                .liquid_glass(active_capsule_glass)
                                .active_style(ButtonStyle {
                                    foreground: Some(ink),
                                    radius: Some(24),
                                    shadow: Some(6),
                                    ..ButtonStyle::default()
                                })
                                .inactive_style(ButtonStyle {
                                    foreground: Some(tab_inactive_ink),
                                    radius: Some(24),
                                    ..ButtonStyle::default()
                                })
                                .tab("day", "Day")
                                .tab("week", "Week")
                                .tab("month", "Month")
                                .track(
                                    CardStyle::new()
                                        .padding(3)
                                        .fill(if dark {
                                            Color(255, 255, 255, 20)
                                        } else {
                                            Color(15, 23, 42, 14)
                                        })
                                        .border(if dark {
                                            Color(255, 255, 255, 34)
                                        } else {
                                            Color(15, 23, 42, 22)
                                        })
                                        .radius(24),
                                ),
                        )
                        .card(
                            Tabs::new("plain_seg", "month")
                                .tab_style(TabStyle::Segmented)
                                .size(ButtonSize::Medium)
                                .active_style(ButtonStyle {
                                    fill: Some(if dark {
                                        Color::rgb(250, 250, 252)
                                    } else {
                                        Color::rgb(24, 24, 27)
                                    }),
                                    foreground: Some(if dark {
                                        Color::rgb(9, 9, 11)
                                    } else {
                                        Color::rgb(250, 250, 252)
                                    }),
                                    radius: Some(24),
                                    shadow: Some(3),
                                    ..ButtonStyle::default()
                                })
                                .inactive_style(ButtonStyle {
                                    foreground: Some(tab_inactive_ink),
                                    radius: Some(24),
                                    ..ButtonStyle::default()
                                })
                                .tab("day", "Solid")
                                .tab("month", "Pill")
                                .track(
                                    CardStyle::new()
                                        .padding(3)
                                        .fill(if dark {
                                            Color(255, 255, 255, 18)
                                        } else {
                                            Color(15, 23, 42, 12)
                                        })
                                        .border(if dark {
                                            Color(255, 255, 255, 28)
                                        } else {
                                            Color(15, 23, 42, 20)
                                        })
                                        .radius(24),
                                ),
                        ),
                ),
        )
        .elevation(18)
        .liquid_glass(card_glass)
        .surface(SurfaceStyle::new().radius(26));

        let lens_card = Card::titled(
            "lens_panel",
            "Crystal Optical Lens · 1.56 IOR",
            Column::nested("lens_body")
                .spacing(0, 12)
                .row(
                    Row::new("lens_kpi")
                        .align(Align::Center)
                        .spacing(0, 10)
                        .label(
                            Label::themed("lens_val", "1.12x")
                                .text_style(TextStyle::new(26, ink).weight(700)),
                        )
                        .badge(Badge::new("lens_b", "7-Tap Spectral Prism").variant(BadgeVariant::Accent))
                        .width(Width::Content),
                )
                .label(
                    Label::themed(
                        "lens_desc",
                        "Convex circular-arc bezel pull, 3-zone inner depth ring, outward color bounce, and warm caustic.",
                    )
                    .text_style(TextStyle::new(13, muted_ink))
                    .wrap(),
                ),
        )
        .elevation(20)
        .liquid_glass(
            LiquidGlass::lens()
                .bevel(28)
                .dispersion(14)
                .tint(if dark {
                    Color(18, 22, 32, 34)
                } else {
                    Color(255, 255, 255, 34)
                }),
        )
        .surface(SurfaceStyle::new().radius(28));

        let frosted_card = Card::titled(
            "frosted_panel",
            "Architectural Glass Card",
            Column::nested("frosted_body")
                .spacing(0, 12)
                .column(range.view())
                .row(rating.view()),
        )
        .elevation(18)
        .liquid_glass(card_glass)
        .surface(SurfaceStyle::new().radius(26));

        let thick_card = Card::titled(
            "thick_panel",
            "Thick Carved Glass Slab",
            Column::nested("thick_body")
                .spacing(0, 12)
                .label(
                    Label::themed(
                        "thick_desc",
                        "Heavy beveled crystal with grazing absorption, diagonal 1.22px bezel shine, and <= 16 MiB GPU pool.",
                    )
                    .text_style(TextStyle::new(13, muted_ink))
                    .wrap(),
                )
                .row(
                    Row::new("thick_meta")
                        .spacing(0, 8)
                        .badge(
                            Badge::new("m1", "Glass Badge")
                                .liquid_glass(
                                    LiquidGlass::capsule().tint(if dark {
                                        Color(255, 255, 255, 34)
                                    } else {
                                        Color(255, 255, 255, 96)
                                    }),
                                )
                                .foreground(ink),
                        )
                        .width(Width::Content)
                        .badge(
                            Badge::new("m2", "Custom Tag")
                                .fill(Color::rgb(37, 99, 235))
                                .foreground(Color::rgb(255, 255, 255))
                                .radius(8),
                        )
                        .width(Width::Content)
                        .badge(Badge::new("m3", "0 Extra Textures").variant(BadgeVariant::Success))
                        .width(Width::Content),
                ),
        )
        .elevation(20)
        .liquid_glass(LiquidGlass::thick().tint(if dark {
            Color(20, 24, 34, 62)
        } else {
            Color(255, 255, 255, 92)
        }))
        .surface(SurfaceStyle::new().radius(26));

        let root = Column::new("root", full)
            .theme(theme)
            .spacing(28, 22)
            .card(pill_bar)
            .row(
                Row::new("top_pair")
                    .spacing(0, 22)
                    .card(glass_buttons_card)
                    .card(lens_card),
            )
            .row(
                Row::new("bot_pair")
                    .spacing(0, 22)
                    .card(frosted_card)
                    .card(thick_card),
            );

        let mut ui = Ui::default();
        ui.set_measured_view(root, &mut text);

        let mut scene = Scene::default();
        if dark {
            scene.rect(full, full, Color::rgb(10, 12, 18));
            let mesh = Mesh::points(&[
                ([0.12, 0.16], Color::rgb(26, 78, 216)),
                ([0.86, 0.20], Color::rgb(219, 39, 119)),
                ([0.18, 0.84], Color::rgb(5, 150, 105)),
                ([0.84, 0.82], Color::rgb(217, 119, 6)),
            ])
            .unwrap()
            .warp(0.24);
            scene.accent(full, full, 0, Accent::from(mesh));
            for x in (40..w as i32).step_by(56) {
                scene.rect(Rect::new(x, 0, 2, h as i32), full, Color(255, 255, 255, 42));
            }
            for y in (40..h as i32).step_by(56) {
                scene.rect(Rect::new(0, y, w as i32, 2), full, Color(255, 255, 255, 42));
            }
        } else {
            // Crisp Apple-style light editorial backdrop with bold vivid color shapes & sharp grid
            // so clear glass refraction, lens magnification, prism edges, and floating shadows pop cleanly.
            scene.rect(full, full, Color::rgb(242, 245, 250));
            let mesh = Mesh::points(&[
                ([0.15, 0.18], Color::rgb(191, 219, 254)),
                ([0.86, 0.18], Color::rgb(251, 207, 232)),
                ([0.20, 0.85], Color::rgb(167, 243, 208)),
                ([0.85, 0.85], Color::rgb(253, 230, 138)),
            ])
            .unwrap()
            .warp(0.22);
            scene.accent(full, full, 0, Accent::from(mesh));
            for x in (40..w as i32).step_by(56) {
                scene.rect(Rect::new(x, 0, 2, h as i32), full, Color(15, 23, 42, 28));
            }
            for y in (40..h as i32).step_by(56) {
                scene.rect(Rect::new(0, y, w as i32, 2), full, Color(15, 23, 42, 28));
            }
        }
        // High-contrast bold stripes and vivid circles positioned directly under glass bevels & capsules.
        for (cx, cy, rad, col) in [
            (290, 62, 54, Color(59, 130, 246, 235)),
            (480, 62, 48, Color(236, 72, 153, 235)),
            (230, 260, 100, Color(14, 165, 233, 230)),
            (540, 390, 88, Color(244, 63, 94, 230)),
            (960, 255, 114, Color(245, 158, 11, 235)),
            (1130, 360, 74, Color(139, 92, 246, 235)),
            (840, 560, 116, Color(16, 185, 129, 230)),
            (350, 610, 96, Color(99, 102, 241, 230)),
        ] {
            scene.rounded_rect(
                Rect::new(cx - rad, cy - rad, rad * 2, rad * 2),
                full,
                rad as u8,
                col,
            );
        }
        text.append_ui_sync(&mut scene, &mut ui)?;

        gpu.invalidate_scene();
        cpu.render(&scene);
        let mut soft = Vec::new();
        cpu.write_ppm(&mut soft)?;
        std::fs::write(dir.join(format!("{slug}-cpu.ppm")), &soft)?;

        let gpu_path = dir.join(format!("{slug}-vulkan.ppm"));
        let mut pixels = Vec::new();
        capture.write_ppm_vec(&mut gpu, &scene, &gpu_path, &mut pixels)?;
        std::fs::write(&gpu_path, &pixels)?;
        println!(
            "{slug} fx_bytes={:?} adapter={:?}",
            gpu.fx_bytes(),
            std::env::var("LUTARA_GPU_ADAPTER").ok()
        );
        assert!(gpu.fx_bytes().is_some());
    }
    capture_isolation::write_capture_manifest(&dir)?;
    Ok(())
}

#[test]
#[ignore = "explicit liquid glass and ordinary sliding tab motion sequence"]
fn liquid_glass_slide_motion() -> Result<(), Box<dyn std::error::Error>> {
    use lutara::prelude::*;
    use lutara::{Accent, Mesh, TabStyle};

    let dir = capture_dir("liquid-glass-slide")?;

    let w = 1280u32;
    let strip_h = 220u32;
    let total_h = strip_h * 4;
    let frame_rect = Rect::new(0, 0, w as i32, strip_h as i32);

    let mut text = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;
    let mut cpu = CpuSurface::new(w, strip_h)?;
    let mut gpu = OffscreenRenderer::qualification()?;
    let mut capture = gpu.capture(w, strip_h);

    let build_view = |sel: &'static str, step_label: &'static str| {
        let theme = Theme::zinc_dark();
        let ink = Color::rgb(250, 250, 252);
        let muted_ink = Color(224, 232, 246, 200);
        let capsule_glass = LiquidGlass::capsule().tint(Color(255, 255, 255, 36));
        let bar_glass = LiquidGlass::pill().tint(Color(24, 28, 38, 76));

        let bubble_bar = Tabs::new("slide_bubble", sel)
            .glass_pill()
            .liquid_glass(capsule_glass)
            .liquid_motion(LiquidMotion::bubble())
            .size(ButtonSize::Medium)
            .active_style(ButtonStyle::new().foreground(ink).radius(24).shadow(6))
            .inactive_style(ButtonStyle::new().foreground(muted_ink).radius(24))
            .tab("day", "Day")
            .tab("week", "Week")
            .tab("month", "Month")
            .tab("year", "Year")
            .glass_bar(bar_glass);

        let contained_bar = Tabs::new("slide_contained", sel)
            .glass_pill()
            .liquid_glass(capsule_glass)
            .liquid_motion(LiquidMotion::contained())
            .size(ButtonSize::Medium)
            .active_style(ButtonStyle::new().foreground(ink).radius(24).shadow(4))
            .inactive_style(ButtonStyle::new().foreground(muted_ink).radius(24))
            .tab("day", "Day")
            .tab("week", "Week")
            .tab("month", "Month")
            .tab("year", "Year")
            .glass_bar(bar_glass);

        let solid_bar = Tabs::new("slide_solid", sel)
            .tab_style(TabStyle::Segmented)
            .size(ButtonSize::Medium)
            .active_style(
                ButtonStyle::new()
                    .fill(Color::rgb(37, 99, 235))
                    .foreground(Color::rgb(255, 255, 255))
                    .radius(24)
                    .shadow(4),
            )
            .inactive_style(
                ButtonStyle::new()
                    .foreground(Color::rgb(245, 247, 252))
                    .radius(24),
            )
            .tab("day", "Day")
            .tab("week", "Week")
            .tab("month", "Month")
            .tab("year", "Year")
            .track(
                CardStyle::new()
                    .padding(4)
                    .fill(Color(255, 255, 255, 22))
                    .border(Color(255, 255, 255, 38))
                    .radius(28),
            );

        Column::new("root", frame_rect)
            .theme(theme)
            .spacing(22, 18)
            .label(
                Label::themed("phase_lbl", step_label)
                    .text_style(TextStyle::new(14, ink).weight(700)),
            )
            .row(
                Row::new("bars_row")
                    .align(Align::Center)
                    .spacing(0, 18)
                    .card(bubble_bar)
                    .card(contained_bar)
                    .card(solid_bar),
            )
    };

    let render_backdrop = |scene: &mut Scene| {
        scene.rect(frame_rect, frame_rect, Color::rgb(11, 14, 22));
        let mesh = Mesh::points(&[
            ([0.14, 0.45], Color::rgb(37, 99, 235)),
            ([0.46, 0.55], Color::rgb(236, 72, 153)),
            ([0.74, 0.48], Color::rgb(16, 185, 129)),
            ([0.92, 0.50], Color::rgb(245, 158, 11)),
        ])
        .unwrap()
        .warp(0.24);
        scene.accent(frame_rect, frame_rect, 0, Accent::from(mesh));
        for x in (32..w as i32).step_by(44) {
            scene.rect(
                Rect::new(x, 0, 2, strip_h as i32),
                frame_rect,
                Color(255, 255, 255, 48),
            );
        }
        for y in (28..strip_h as i32).step_by(44) {
            scene.rect(
                Rect::new(0, y, w as i32, 2),
                frame_rect,
                Color(255, 255, 255, 48),
            );
        }
        for (cx, cy, rad, col) in [
            (190, 124, 46, Color(59, 130, 246, 235)),
            (325, 124, 42, Color(236, 72, 153, 235)),
            (460, 124, 44, Color(245, 158, 11, 235)),
            (840, 124, 42, Color(16, 185, 129, 210)),
            (1020, 124, 44, Color(139, 92, 246, 210)),
        ] {
            scene.rounded_rect(
                Rect::new(cx - rad, cy - rad, rad * 2, rad * 2),
                frame_rect,
                rad as u8,
                col,
            );
        }
    };

    let mut ui = Ui::default();
    ui.set_transitions(true);
    ui.set_measured_view(
        build_view(
            "day",
            "Frame 0 (0 ms — Rest on Day · Left: LiquidMotion::bubble() | Middle: LiquidMotion::contained() | Right: Solid Rounded Pill)",
        ),
        &mut text,
    );

    let mut gpu_composite = Vec::with_capacity((w * total_h * 3) as usize);
    let mut cpu_composite = Vec::with_capacity((w * total_h * 3) as usize);

    let mut append_frame =
        |ui: &mut Ui, text: &mut TextEngine| -> Result<(), Box<dyn std::error::Error>> {
            let mut scene = Scene::default();
            render_backdrop(&mut scene);
            text.append_ui_sync(&mut scene, ui)?;

            gpu.invalidate_scene();
            cpu.render(&scene);
            for px in cpu.rgba().as_chunks::<4>().0 {
                cpu_composite.extend_from_slice(&px[..3]);
            }

            let mut ppm = Vec::new();
            let dummy = dir.join("liquid-glass-slide-frame.ppm");
            capture.write_ppm_vec(&mut gpu, &scene, &dummy, &mut ppm)?;
            let header_end = ppm
                .iter()
                .enumerate()
                .filter(|&(_, &b)| b == b'\n')
                .nth(2)
                .map(|(i, _)| i + 1)
                .expect("valid P6 header");
            gpu_composite.extend_from_slice(&ppm[header_end..]);
            Ok(())
        };

    // Frame 0: Rest on Day
    append_frame(&mut ui, &mut text)?;

    // Switch Day -> Month and capture Frame 1 (64ms: mid-flight swollen liquid bubble + smin trailing drop)
    ui.set_measured_view(
        build_view(
            "month",
            "Frame 1 (64 ms — Mid-Slide · Left: Proportional Bubble (+12% W / +30% H) | Middle: Contained Glass (Flush Inside Bar) | Right: Solid Pill)",
        ),
        &mut text,
    );
    assert!(ui.advance_motion(std::time::Duration::from_millis(64)));
    append_frame(&mut ui, &mut text)?;

    // Frame 2 (148ms: arriving onto Month with subtle out-of-phase landing jelly settle)
    ui.set_measured_view(
        build_view(
            "month",
            "Frame 2 (148 ms — Landing · Left: Bubble Landing Jelly onto 'Month' | Middle: Contained Glass Arriving | Right: Solid Pill Arriving)",
        ),
        &mut text,
    );
    assert!(ui.advance_motion(std::time::Duration::from_millis(84)));
    append_frame(&mut ui, &mut text)?;

    // Frame 3 (640ms: settled on Month, 0 idle redraws)
    ui.set_measured_view(
        build_view(
            "month",
            "Frame 3 (640 ms — Settled on Month · Flush Slim Margin · ui.next_frame() == None / 0 Idle Redraws)",
        ),
        &mut text,
    );
    for _ in 0..50 {
        ui.advance_motion(std::time::Duration::from_millis(16));
    }
    assert_eq!(
        ui.next_frame(),
        None,
        "motion must deterministically reach 0 idle redraws"
    );
    append_frame(&mut ui, &mut text)?;

    let header = format!("P6\n{w} {total_h}\n255\n");
    let mut gpu_out = header.as_bytes().to_vec();
    gpu_out.extend_from_slice(&gpu_composite);
    std::fs::write(dir.join("liquid-glass-slide-motion-vulkan.ppm"), &gpu_out)?;

    let mut cpu_out = header.as_bytes().to_vec();
    cpu_out.extend_from_slice(&cpu_composite);
    std::fs::write(dir.join("liquid-glass-slide-motion-cpu.ppm"), &cpu_out)?;
    println!("slide_motion fx_bytes={:?}", gpu.fx_bytes());
    capture_isolation::write_capture_manifest(&dir)?;
    Ok(())
}

#[test]
#[ignore = "explicit full 47-icon and centering pixel audit across CPU and Vulkan"]
fn icon_and_centering_audit() -> Result<(), Box<dyn std::error::Error>> {
    use lutara::prelude::*;
    use lutara::{TabStyle, palette};

    let dir = capture_dir("icon-audit")?;

    let w = 1280u32;
    let h = 880u32;
    let full = Rect::new(0, 0, w as i32, h as i32);
    let mut text = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;
    let mut cpu = CpuSurface::new(w, h)?;
    let mut gpu = OffscreenRenderer::qualification()?;
    let mut capture = gpu.capture(w, h);

    let all_icons: [(&'static str, IconKind); 47] = [
        ("i00", IconKind::Close),
        ("i01", IconKind::Plus),
        ("i02", IconKind::Minus),
        ("i03", IconKind::Check),
        ("i04", IconKind::ChevronLeft),
        ("i05", IconKind::ChevronRight),
        ("i06", IconKind::ChevronUp),
        ("i07", IconKind::ChevronDown),
        ("i08", IconKind::ArrowLeft),
        ("i09", IconKind::ArrowRight),
        ("i10", IconKind::Star),
        ("i11", IconKind::StarOutline),
        ("i12", IconKind::Copy),
        ("i13", IconKind::Info),
        ("i14", IconKind::CheckCircle),
        ("i15", IconKind::AlertTriangle),
        ("i16", IconKind::AlertCircle),
        ("i17", IconKind::Search),
        ("i18", IconKind::Calendar),
        ("i19", IconKind::Trash),
        ("i20", IconKind::Settings),
        ("i21", IconKind::Sun),
        ("i22", IconKind::Moon),
        ("i23", IconKind::Bell),
        ("i24", IconKind::User),
        ("i25", IconKind::Home),
        ("i26", IconKind::MoreHorizontal),
        ("i27", IconKind::ExternalLink),
        ("i28", IconKind::Eye),
        ("i29", IconKind::EyeOff),
        ("i30", IconKind::Lock),
        ("i31", IconKind::Unlock),
        ("i32", IconKind::Play),
        ("i33", IconKind::Pause),
        ("i34", IconKind::Reset),
        ("i35", IconKind::Move),
        ("i36", IconKind::Rotate),
        ("i37", IconKind::Scale),
        ("i38", IconKind::Magnet),
        ("i39", IconKind::Spark),
        ("i40", IconKind::Grid),
        ("i41", IconKind::Folder),
        ("i42", IconKind::File),
        ("i43", IconKind::Layers),
        ("i44", IconKind::Sliders),
        ("i45", IconKind::Cube),
        ("i46", IconKind::Nodes),
    ];

    let custom_bolt = std::sync::Arc::new(
        VectorIcon::from_svg_path(24.0, "M 13 2 L 4 14 H 12 L 11 22 L 20 10 H 12 Z")
            .unwrap()
            .stroke(1.8),
    );

    let mut icon_rows = Column::nested("icon_rows").spacing(0, 8);
    for (r_idx, chunk) in all_icons.chunks(12).enumerate() {
        let mut r = Row::new("icon_row")
            .keyed(r_idx as u64 + 1)
            .align(Align::Center)
            .spacing(0, 8);
        for &(key, kind) in chunk {
            r = r
                .button(
                    Button::themed(key, "")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Medium)
                        .icon(kind)
                        .style(ButtonStyle::new().padding(8, 8).radius(8)),
                )
                .width(Width::Fixed(38));
        }
        if r_idx == 3 {
            // Custom SVG VectorIcon + styled built-in IconKind (color + rotation + stroke)
            r = r
                .button(
                    Button::themed("custom_svg", "")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Medium)
                        .vector_icon(custom_bolt.clone())
                        .icon_style(IconStyle::new().size(18).color(palette::BLUE_500))
                        .style(ButtonStyle::new().padding(8, 8).radius(8)),
                )
                .width(Width::Fixed(38))
                .button(
                    Button::themed("styled_star", "")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Medium)
                        .icon(IconKind::Star)
                        .icon_style(IconStyle::new().size(18).color(palette::AMBER_500))
                        .style(ButtonStyle::new().padding(8, 8).radius(8)),
                )
                .width(Width::Fixed(38));
        }
        icon_rows = icon_rows.row(r);
    }

    let theme = Theme::zinc_dark();
    let root = Column::new("audit_root", full)
        .theme(theme)
        .spacing(22, 16)
        .row(
            Row::new("audit_hdr")
                .align(Align::Center)
                .spacing(0, 12)
                .label(
                    Label::themed(
                        "title",
                        "Lutara Icon, Centering & Zero-RAM Modern Component Audit",
                    )
                    .tone(LabelTone::Heading),
                )
                .badge(Badge::new("b_cnt", "47 SDF Icons").variant(BadgeVariant::Accent))
                .width(Width::Content)
                .badge(Badge::new("b_ram", "0 Extra RAM").variant(BadgeVariant::Success))
                .width(Width::Content),
        )
        .card(Card::titled(
            "icons_card",
            "All 47 Centered Built-in SDF Icons + Custom VectorIcon",
            icon_rows,
        ))
        .row(
            Row::new("widgets_row")
                .spacing(0, 16)
                .card(Card::titled(
                    "rings_card",
                    "Radial CircularProgress & Controls",
                    Column::nested("rings_col")
                        .spacing(0, 14)
                        .row(
                            Row::new("rings_row")
                                .align(Align::Center)
                                .spacing(0, 18)
                                .row(
                                    CircularProgress::new("r1", "Idle", 25)
                                        .size(56)
                                        .fill(palette::BLUE_500)
                                        .view(),
                                )
                                .width(Width::Content)
                                .row(
                                    CircularProgress::new("r2", "Build", 68)
                                        .size(56)
                                        .fill(palette::AMBER_500)
                                        .view(),
                                )
                                .width(Width::Content)
                                .row(
                                    CircularProgress::new("r3", "Ready", 96)
                                        .size(56)
                                        .fill(palette::EMERALD_500)
                                        .view(),
                                )
                                .width(Width::Content),
                        )
                        .column(
                            RangeSlider::new("rng", "Frequency Band (Hz)", 180..=720, 0..=1000)
                                .unwrap()
                                .accent(palette::BLUE_500)
                                .view(),
                        )
                        .row(
                            Row::new("act_row")
                                .align(Align::Center)
                                .spacing(0, 12)
                                .row(Rating::new("stars", "Rating", 4, 5).unwrap().view())
                                .width(Width::Content)
                                .button(CopyButton::new("cp_idle", false).view())
                                .width(Width::Content)
                                .button(CopyButton::new("cp_done", true).view())
                                .width(Width::Content),
                        )
                        .row(OtpInput::new("otp_audit", 6, "48291").unwrap().view()),
                ))
                .card(Card::titled(
                    "align_card",
                    "Vertical & Horizontal Centering Check",
                    Column::nested("align_col")
                        .spacing(0, 12)
                        .overlay(
                            Select::new("sel", "Renderer Backend", Some(1))
                                .option(1, "Vulkan GPU (wgpu)")
                                .option(2, "CPU Headless (tiny-skia)")
                                .view(),
                        )
                        .row(
                            Row::new("choice_row")
                                .align(Align::Center)
                                .spacing(0, 16)
                                .checkbox(Checkbox::new("chk", "Verified AA", true))
                                .width(Width::Content)
                                .switch(Switch::new("sw", "Springs", true))
                                .width(Width::Content)
                                .radio_group(
                                    RadioGroup::new("rg", "Mode", Some("a"))
                                        .option(RadioOption::new("a", "Balanced"))
                                        .option(RadioOption::new("b", "Contained")),
                                )
                                .width(Width::Content),
                        )
                        .card(
                            Tabs::new("t_pill", "b")
                                .tab_style(TabStyle::Segmented)
                                .active_style(
                                    ButtonStyle::new()
                                        .fill(palette::ZINC_100)
                                        .foreground(palette::ZINC_950)
                                        .radius(18),
                                )
                                .tab("a", "Overview")
                                .tab("b", "Icons")
                                .tab("c", "Motion")
                                .track(
                                    CardStyle::new()
                                        .padding(3)
                                        .fill(palette::ZINC_800)
                                        .border(palette::ZINC_700)
                                        .radius(20),
                                ),
                        )
                        .card(
                            Callout::new(
                                "c_ok",
                                "Zero-Slop Native Verification",
                                "Every icon, badge, ring, dual-thumb slider, and OTP slot is optically centered and 100% customizable.",
                            )
                            .tone(CalloutTone::Success)
                            .view(),
                        ),
                )),
        );

    let mut ui = Ui::default();
    ui.set_measured_view(root, &mut text);
    let mut scene = Scene::default();
    scene.rect(full, full, theme.colors.background);
    text.append_ui_sync(&mut scene, &mut ui)?;

    gpu.invalidate_scene();
    cpu.render(&scene);
    let mut soft = Vec::new();
    cpu.write_ppm(&mut soft)?;
    std::fs::write(dir.join("icon-centering-audit-cpu.ppm"), &soft)?;

    let gpu_path = dir.join("icon-centering-audit-vulkan.ppm");
    let mut pixels = Vec::new();
    capture.write_ppm_vec(&mut gpu, &scene, &gpu_path, &mut pixels)?;
    std::fs::write(&gpu_path, &pixels)?;
    let (v_entries, v_bytes) = text.vector_icon_stats();
    let (g_entries, g_bytes, _, _) = text.mask_stats();
    println!(
        "icon_audit vector_cache=({v_entries} entries, {v_bytes} B) glyph_cache=({g_entries} entries, {g_bytes} B)"
    );
    assert!(v_bytes <= 128 * 1024);
    assert!(g_bytes <= 256 * 1024);
    capture_isolation::write_capture_manifest(&dir)?;
    Ok(())
}

#[test]
#[ignore = "explicit Slider and RangeSlider customization + LiquidGlass thumb showcase across CPU and Vulkan"]
fn slider_customization_showcase() -> Result<(), Box<dyn std::error::Error>> {
    use lutara::prelude::*;
    use lutara::{BackdropBlur, LiquidGlass, Mesh, SliderStyle, palette};
    use std::time::Duration;

    let dir = capture_dir("slider-showcase")?;

    let w = 1280u32;
    let h = 560u32;
    let full = Rect::new(0, 0, w as i32, h as i32);
    let mut text = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;
    let mut cpu = CpuSurface::new(w, h)?;
    let mut gpu = OffscreenRenderer::qualification()?;
    let mut capture = gpu.capture(w, h);

    let theme = Theme::dark();

    let solid_card = Card::titled(
        "solid_sliders",
        "Solid, Thick, Square & Frosted Sliders",
        Column::nested("solid_col")
            .spacing(0, 14)
            .slider(Slider::new(
                "s_def",
                "Default shadcn (4px track, 18px circle)",
                64,
                0..=100,
                1,
            ))
            .slider(
                Slider::new(
                    "s_thick",
                    "Thick Pill Track (12px) + Borderless 22px Thumb",
                    74,
                    0..=100,
                    1,
                )
                .track_height(12)
                .track_radius(6)
                .track_color(palette::ZINC_800)
                .fill_color(palette::EMERALD_500)
                .thumb_size(22, 22)
                .thumb_fill(Color::rgb(255, 255, 255))
                .thumb_border_width(0)
                .thumb_shadow(8),
            )
            .slider(
                Slider::new(
                    "s_fader",
                    "Square Technical Fader (6px square + 12x26 handle)",
                    52,
                    0..=100,
                    1,
                )
                .style(
                    SliderStyle::new()
                        .track_height(6)
                        .track_radius(0)
                        .track_color(palette::ZINC_800)
                        .fill_color(palette::AMBER_500)
                        .track_border(palette::ZINC_600)
                        .track_border_width(1)
                        .thumb_size(12, 26)
                        .thumb_radius(3)
                        .thumb_fill(palette::ZINC_100)
                        .thumb_border(palette::ZINC_950)
                        .thumb_border_width(2),
                ),
            )
            .slider(
                Slider::new(
                    "s_blur",
                    "Thick 14px Track + Frosted BackdropBlur Capsule",
                    60,
                    0..=100,
                    1,
                )
                .track_height(14)
                .track_radius(7)
                .track_color(palette::ZINC_800)
                .fill_color(palette::INDIGO_500)
                .track_border(Color(255, 255, 255, 36))
                .thumb_size(28, 20)
                .thumb_radius(10)
                .thumb_backdrop(BackdropBlur::new(8).tint(Color(255, 255, 255, 42)))
                .thumb_border(Color(255, 255, 255, 115)),
            )
            .column(
                RangeSlider::new(
                    "r_solid",
                    "Custom Bandpass Range (8px track + 16x22 thumbs)",
                    220..=780,
                    0..=1000,
                )
                .unwrap()
                .track_height(8)
                .track_radius(4)
                .track_color(palette::ZINC_800)
                .fill_color(palette::BLUE_500)
                .thumb_size(16, 22)
                .thumb_radius(5)
                .thumb_fill(palette::ZINC_50)
                .thumb_border(palette::BLUE_500)
                .thumb_border_width(2)
                .view(),
            ),
    )
    .style(
        CardStyle::new()
            .fill(Color(18, 18, 22, 245))
            .border(palette::ZINC_800)
            .radius(14)
            .padding(20),
    );

    let liquid_card = Card::titled(
        "liquid_sliders",
        "Optical Liquid Glass Thumbs (Rest, Swell & Custom Shapes)",
        Column::nested("liquid_col")
            .spacing(0, 14)
            .slider(
                Slider::new(
                    "lg_rest",
                    "Liquid Glass Capsule (Rest · 30x20 · 8px track)",
                    58,
                    0..=100,
                    1,
                )
                .track_height(8)
                .track_color(Color(255, 255, 255, 46))
                .fill_color(palette::BLUE_500)
                .liquid_thumb(),
            )
            .slider(
                Slider::new(
                    "lg_press",
                    "Liquid Glass Capsule (Pressed · +16% W / +28% H Swell)",
                    66,
                    0..=100,
                    1,
                )
                .track_height(10)
                .track_color(Color(255, 255, 255, 46))
                .fill_color(palette::ROSE_500)
                .liquid_thumb(),
            )
            .slider(
                Slider::new(
                    "lg_drop",
                    "Custom 26x26 Circular Liquid Droplet (12px track)",
                    70,
                    0..=100,
                    1,
                )
                .track_height(12)
                .track_color(Color(255, 255, 255, 46))
                .fill_color(palette::EMERALD_500)
                .thumb_size(26, 26)
                .thumb_liquid_glass(
                    LiquidGlass::capsule()
                        .bevel(9)
                        .refraction(18)
                        .magnification(114)
                        .dispersion(10)
                        .rim_light(112)
                        .specular(135)
                        .edge_absorption(68)
                        .tint(Color(255, 255, 255, 34)),
                ),
            )
            .slider(
                Slider::new(
                    "lg_noborder",
                    "Borderless Pure Glass Lens (32x20 · Zero Rim)",
                    44,
                    0..=100,
                    1,
                )
                .track_height(10)
                .track_color(Color(255, 255, 255, 46))
                .fill_color(palette::AMBER_500)
                .thumb_size(32, 20)
                .thumb_liquid_glass(
                    LiquidGlass::capsule()
                        .bevel(8)
                        .rim_width(0)
                        .rim_light(0)
                        .edge_absorption(0)
                        .refraction(20)
                        .magnification(116)
                        .tint(Color(255, 255, 255, 28)),
                ),
            )
            .column(
                RangeSlider::new(
                    "lg_range",
                    "Liquid Glass Dual-Thumb Range (10px track)",
                    25..=76,
                    0..=100,
                )
                .unwrap()
                .track_height(10)
                .track_color(Color(255, 255, 255, 46))
                .fill_color(palette::INDIGO_500)
                .liquid_thumb()
                .view(),
            ),
    )
    .style(
        CardStyle::new()
            .fill(Color(15, 19, 30, 185))
            .border(Color(255, 255, 255, 38))
            .radius(14)
            .padding(20),
    );

    let root = Column::new("slider_root", full)
        .theme(theme)
        .spacing(24, 16)
        .row(
            Row::new("hdr")
                .align(Align::Center)
                .spacing(0, 12)
                .column(
                    Column::nested("title_col")
                        .spacing(0, 4)
                        .label(
                            Label::themed("title", "Lutara Slider & RangeSlider Customization")
                                .tone(LabelTone::Heading),
                        )
                        .label(
                            Label::themed(
                                "sub",
                                "Fully editable track thickness, radius, borders, custom thumb geometry, BackdropBlur, and optical LiquidGlass",
                            )
                            .tone(LabelTone::Muted),
                        ),
                )
                .badge(Badge::new("b_ram", "0 B Default Overhead").variant(BadgeVariant::Success))
                .width(Width::Content)
                .badge(Badge::new("b_fx", "LiquidGlass Ready").variant(BadgeVariant::Accent))
                .width(Width::Content),
        )
        .row(
            Row::new("cols")
                .spacing(0, 20)
                .card(solid_card)
                .card(liquid_card),
        );

    let mut ui = Ui::default();
    ui.set_transitions(true);
    ui.set_measured_view(root, &mut text);

    // Engage real press_swell spring on the second Liquid Glass slider so the screenshot
    // captures both rest (lg_rest) and swollen pressed refraction (lg_press) live!
    let press_bounds = ui
        .semantics()
        .find(|n| n.id.key() == "lg_press" && n.role == Role::Slider)
        .expect("lg_press slider present")
        .bounds;
    let [pl, _, pr, pb] = press_bounds.edges();
    let press_x = pl + ((pr - pl) as f32 * 0.66).round() as i32;
    let press_y = pb - 16;
    ui.dispatch(Input::PointerDown {
        x: press_x,
        y: press_y,
    });
    for _ in 0..10 {
        ui.advance_motion(Duration::from_millis(16));
    }

    let mut scene = Scene::default();
    scene.rect(full, full, Color::rgb(10, 11, 15));
    // Rich refractive backdrop aligned tightly to the right-hand Liquid Glass card bounds
    // so optical lens bending across both the colored track and backdrop stripes pops cleanly.
    let right_bg = ui
        .semantics()
        .find(|n| n.role == Role::Card && n.label.starts_with("Optical Liquid Glass"))
        .map_or(Rect::new(648, 96, 608, 440), |n| n.bounds);
    let [rl, rt, rr, rb] = right_bg.edges();
    let mesh = Mesh::points(&[
        ([0.12, 0.20], Color::rgb(37, 99, 235)),
        ([0.85, 0.28], Color::rgb(236, 72, 153)),
        ([0.22, 0.78], Color::rgb(16, 185, 129)),
        ([0.84, 0.82], Color::rgb(245, 158, 11)),
    ])
    .unwrap()
    .warp(0.28);
    scene.accent(right_bg, right_bg, 14, Accent::from(mesh));
    for x in ((rl + 24)..(rr - 12)).step_by(36) {
        scene.rect(
            Rect::new(x, rt + 10, 2, (rb - rt - 20).max(0)),
            right_bg,
            Color(255, 255, 255, 34),
        );
    }
    for y in ((rt + 24)..(rb - 12)).step_by(36) {
        scene.rect(
            Rect::new(rl + 10, y, (rr - rl - 20).max(0), 2),
            right_bg,
            Color(255, 255, 255, 34),
        );
    }

    text.append_ui_sync(&mut scene, &mut ui)?;

    gpu.invalidate_scene();
    cpu.render(&scene);
    let mut soft = Vec::new();
    cpu.write_ppm(&mut soft)?;
    std::fs::write(dir.join("slider-customization-cpu.ppm"), &soft)?;

    let gpu_path = dir.join("slider-customization-vulkan.ppm");
    let mut pixels = Vec::new();
    capture.write_ppm_vec(&mut gpu, &scene, &gpu_path, &mut pixels)?;
    std::fs::write(&gpu_path, &pixels)?;
    let fx_bytes = gpu.fx_bytes().unwrap_or(0);
    println!("slider_showcase fx_pool={fx_bytes} B");
    assert!(fx_bytes <= 16 * 1024 * 1024);
    capture_isolation::write_capture_manifest(&dir)?;
    Ok(())
}

#[test]
#[ignore = "explicit CircularSlider / Rotary Knob showcase across CPU and Vulkan"]
fn circular_slider_showcase() -> Result<(), Box<dyn std::error::Error>> {
    use lutara::prelude::*;
    use lutara::{BackdropBlur, CircularSlider, LiquidGlass, Mesh, color, palette};
    use std::time::Duration;

    let dir = capture_dir("circular-slider")?;

    let w = 1280u32;
    let h = 580u32;
    let full = Rect::new(0, 0, w as i32, h as i32);
    let mut text = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;
    let mut cpu = CpuSurface::new(w, h)?;
    let mut gpu = OffscreenRenderer::qualification()?;
    let mut capture = gpu.capture(w, h);

    let theme = Theme::dark();

    let solid_card = Card::titled(
        "solid_dials",
        "Rotary Dials, Ticks, 360° Rings & Frosted Knobs",
        Column::nested("solid_dials_col")
            .spacing(0, 18)
            .row(
                Row::new("s_row1")
                    .justify(Justify::Center)
                    .align(Align::Center)
                    .spacing(0, 12)
                    .circular_slider(
                        CircularSlider::new("d_def", "Master Gain", 68, 0..=100, 1)
                            .unit("%")
                            .diameter(106)
                            .fill_color(color!("#3b82f6")),
                    )
                    .width(Width::Content)
                    .circular_slider(
                        CircularSlider::new("d_ecu", "Boost PSI", 24, 0..=30, 1)
                            .unit(" psi")
                            .diameter(106)
                            .track_thickness(8)
                            .ticks(13)
                            .fill_color(color!("red"))
                            .thumb_size(16)
                            .thumb_fill(Color::WHITE)
                            .thumb_border_width(0),
                    )
                    .width(Width::Content)
                    .circular_slider(
                        CircularSlider::ring("d_ring", "Target Temp", 22, 16..=32, 1)
                            .unit("°C")
                            .diameter(106)
                            .track_thickness(14)
                            .center_fill(color!("#0000"))
                            .fill_color(color!("#10b981"))
                            .thumb_size(20)
                            .thumb_fill(Color::WHITE)
                            .thumb_border(color!("#10b981")),
                    )
                    .width(Width::Content),
            )
            .row(
                Row::new("s_row2")
                    .justify(Justify::Center)
                    .align(Align::Center)
                    .spacing(0, 20)
                    .circular_slider(
                        CircularSlider::new("d_arc", "Cutoff Hz", 440, 20..=1000, 10)
                            .diameter(106)
                            .track_thickness(12)
                            .ticks(17)
                            .show_thumb(false)
                            .fill_color(color!("#f59e0b"))
                            .center_fill(color!("#18181b"))
                            .center_border(color!("#3f3f46")),
                    )
                    .width(Width::Content)
                    .circular_slider(
                        CircularSlider::ring("d_blur", "Frosted Mix", 76, 0..=100, 1)
                            .unit("%")
                            .diameter(106)
                            .track_thickness(12)
                            .fill_color(color!("#8b5cf6"))
                            .center_backdrop(BackdropBlur::new(10).tint(color!("#ffffff1e")))
                            .center_border(color!("#ffffff40"))
                            .thumb_backdrop(BackdropBlur::new(8).tint(color!("#ffffff48")))
                            .thumb_border(color!("#ffffff88")),
                    )
                    .width(Width::Content),
            ),
    )
    .style(
        CardStyle::new()
            .fill(Color(18, 18, 22, 245))
            .border(palette::ZINC_800)
            .radius(14)
            .padding(20),
    );

    let liquid_card = Card::titled(
        "liquid_dials",
        "Optical Liquid Glass Circular Sliders & Tinted Domes",
        Column::nested("liquid_dials_col")
            .spacing(0, 18)
            .row(
                Row::new("l_row1")
                    .justify(Justify::Center)
                    .align(Align::Center)
                    .spacing(0, 12)
                    .circular_slider(
                        CircularSlider::new("lg_c1", "Liquid Droplet", 62, 0..=100, 1)
                            .unit("%")
                            .diameter(106)
                            .track_thickness(10)
                            .track_color(color!("#ffffff34"))
                            .fill_color(color!("#3b82f6"))
                            .center_fill(color!("#0000"))
                            .liquid_thumb(),
                    )
                    .width(Width::Content)
                    .circular_slider(
                        CircularSlider::new("lg_c2", "Pressed Swell", 74, 0..=100, 1)
                            .unit("%")
                            .diameter(106)
                            .track_thickness(12)
                            .track_color(color!("#ffffff34"))
                            .fill_color(color!("#f43f5e"))
                            .center_fill(color!("#0000"))
                            .liquid_thumb(),
                    )
                    .width(Width::Content)
                    .circular_slider(
                        CircularSlider::ring("lg_c3", "Crystal Dome", 82, 0..=100, 1)
                            .unit("%")
                            .diameter(106)
                            .track_thickness(10)
                            .track_color(color!("#ffffff34"))
                            .fill_color(color!("#10b981"))
                            .liquid_center()
                            .liquid_thumb(),
                    )
                    .width(Width::Content),
            )
            .row(
                Row::new("l_row2")
                    .justify(Justify::Center)
                    .align(Align::Center)
                    .spacing(0, 20)
                    .circular_slider(
                        CircularSlider::new("lg_c4", "Cyan Glass Tint", 55, 0..=100, 1)
                            .unit("%")
                            .diameter(106)
                            .track_thickness(10)
                            .ticks(11)
                            .tick_color(color!("#ffffff88"))
                            .track_color(color!("#ffffff30"))
                            .fill_color(color!("#06b6d4"))
                            .center_liquid_glass(
                                LiquidGlass::capsule()
                                    .bevel(12)
                                    .tint(color!("#06b6d444"))
                                    .rim_light(110),
                            )
                            .thumb_liquid_glass(
                                LiquidGlass::capsule()
                                    .bevel(8)
                                    .tint(color!("#06b6d468"))
                                    .rim_light(118),
                            ),
                    )
                    .width(Width::Content)
                    .circular_slider(
                        CircularSlider::new("lg_c5", "Borderless Lens", 42, 0..=100, 1)
                            .unit(" dB")
                            .diameter(106)
                            .track_thickness(12)
                            .track_color(color!("#ffffff30"))
                            .fill_color(color!("#f59e0b"))
                            .center_fill(color!("#0000"))
                            .thumb_size(24)
                            .thumb_liquid_glass(
                                LiquidGlass::capsule()
                                    .bevel(8)
                                    .rim_width(0)
                                    .rim_light(0)
                                    .edge_absorption(0)
                                    .refraction(20)
                                    .magnification(116)
                                    .tint(color!("#ffffff2c")),
                            ),
                    )
                    .width(Width::Content),
            ),
    )
    .style(
        CardStyle::new()
            .fill(Color(15, 19, 30, 178))
            .border(Color(255, 255, 255, 42))
            .radius(14)
            .padding(20),
    );

    let root = Column::new("circ_root", full)
        .theme(theme)
        .spacing(24, 16)
        .row(
            Row::new("hdr")
                .align(Align::Center)
                .spacing(0, 12)
                .column(
                    Column::nested("title_col")
                        .spacing(0, 4)
                        .label(
                            Label::themed("title", "Lutara CircularSlider & Universal Colors")
                                .tone(LabelTone::Heading),
                        )
                        .label(
                            Label::themed(
                                "sub",
                                "Interactive rotary dials & 360° rings with analytic arcs, ticks, LiquidGlass domes/thumbs, and color!(\"red\") / color!(\"#0000\")",
                            )
                            .tone(LabelTone::Muted),
                        ),
                )
                .badge(Badge::new("b_col", "color!(\"red\") · #0000").variant(BadgeVariant::Success))
                .width(Width::Content)
                .badge(Badge::new("b_lg", "LiquidGlass Dials").variant(BadgeVariant::Accent))
                .width(Width::Content),
        )
        .row(
            Row::new("cols")
                .spacing(0, 20)
                .card(solid_card)
                .card(liquid_card),
        );

    let mut ui = Ui::default();
    ui.set_transitions(true);
    ui.set_measured_view(root, &mut text);

    // Engage real press_swell spring on lg_c2 (middle top Liquid Glass dial) by pressing
    // right on its center knob so the value stays 74% while the droplet thumb swells +24%!
    let press_bounds = ui
        .semantics()
        .find(|n| n.id.key() == "lg_c2" && n.role == Role::Slider)
        .expect("lg_c2 circular slider present")
        .bounds;
    let [pl, pt, pr, _] = press_bounds.edges();
    ui.dispatch(Input::PointerDown {
        x: (pl + pr) / 2,
        y: pt + (pr - pl) / 2,
    });
    for _ in 0..10 {
        ui.advance_motion(Duration::from_millis(16));
    }

    let mut scene = Scene::default();
    scene.rect(full, full, Color::rgb(10, 11, 15));
    let right_bg = ui
        .semantics()
        .find(|n| n.role == Role::Card && n.label.starts_with("Optical Liquid Glass"))
        .map_or(Rect::new(648, 96, 608, 460), |n| n.bounds);
    let [rl, rt, rr, rb] = right_bg.edges();
    let mesh = Mesh::points(&[
        ([0.14, 0.22], Color::rgb(37, 99, 235)),
        ([0.84, 0.24], Color::rgb(236, 72, 153)),
        ([0.22, 0.78], Color::rgb(16, 185, 129)),
        ([0.82, 0.80], Color::rgb(245, 158, 11)),
    ])
    .unwrap()
    .warp(0.28);
    scene.accent(right_bg, right_bg, 14, Accent::from(mesh));
    for x in ((rl + 24)..(rr - 12)).step_by(36) {
        scene.rect(
            Rect::new(x, rt + 10, 2, (rb - rt - 20).max(0)),
            right_bg,
            Color(255, 255, 255, 34),
        );
    }
    for y in ((rt + 24)..(rb - 12)).step_by(36) {
        scene.rect(
            Rect::new(rl + 10, y, (rr - rl - 20).max(0), 2),
            right_bg,
            Color(255, 255, 255, 34),
        );
    }

    text.append_ui_sync(&mut scene, &mut ui)?;

    gpu.invalidate_scene();
    cpu.render(&scene);
    let mut soft = Vec::new();
    cpu.write_ppm(&mut soft)?;
    std::fs::write(dir.join("circular-slider-cpu.ppm"), &soft)?;

    let gpu_path = dir.join("circular-slider-vulkan.ppm");
    let mut pixels = Vec::new();
    capture.write_ppm_vec(&mut gpu, &scene, &gpu_path, &mut pixels)?;
    std::fs::write(&gpu_path, &pixels)?;
    let fx_bytes = gpu.fx_bytes().unwrap_or(0);
    let (v_entries, v_bytes) = text.vector_icon_stats();
    println!(
        "circular_slider_showcase fx_pool={fx_bytes} B vector_cache=({v_entries} entries, {v_bytes} B)"
    );
    assert!(fx_bytes <= 16 * 1024 * 1024);
    assert!(v_bytes <= 128 * 1024);
    capture_isolation::write_capture_manifest(&dir)?;
    Ok(())
}

#[test]
#[ignore = "explicit full 9-chart declarative analytics dashboard showcase across CPU and Vulkan"]
fn charts_suite_showcase() -> Result<(), Box<dyn std::error::Error>> {
    use lutara::prelude::*;
    use lutara::{
        AreaChart, BarChart, ChartLegend, ChartSeries, DonutChart, FunnelChart, HeatmapChart,
        LineChart, Mesh, RadarChart, RadialBarChart, Sparkline, color, palette,
    };

    let dir = capture_dir("charts-suite")?;

    let w = 1440u32;
    let h = 1120u32;
    let full = Rect::new(0, 0, w as i32, h as i32);
    let mut text = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;
    let mut cpu = CpuSurface::new(w, h)?;
    let mut gpu = OffscreenRenderer::qualification()?;
    let mut capture = gpu.capture(w, h);

    let theme = Theme::dark();
    let card_style = CardStyle::new()
        .fill(Color(17, 18, 23, 245))
        .border(palette::ZINC_800)
        .radius(14)
        .padding(16);

    let kpi_card = |id: &'static str,
                    key_num: u64,
                    title: &str,
                    metric: &str,
                    delta: &str,
                    badge_v: BadgeVariant,
                    spark: Sparkline| {
        Card::new(
            title,
            Column::nested(id).spacing(0, 8).row(
                Row::new("kpi_top")
                    .keyed(key_num)
                    .align(Align::Center)
                    .spacing(0, 8)
                    .column(
                        Column::nested("kpi_txt")
                            .keyed(key_num)
                            .spacing(0, 2)
                            .label(Label::themed("t", title).tone(LabelTone::Muted))
                            .label(
                                Label::themed("v", metric)
                                    .text_style(TextStyle::new(22, palette::ZINC_50).weight(700)),
                            ),
                    )
                    .badge(Badge::new("d", delta).variant(badge_v))
                    .width(Width::Content)
                    .custom(spark.size(150, 42).view())
                    .width(Width::Fixed(150)),
            ),
        )
        .style(card_style)
    };

    // Row 1: Stacked Smooth AreaChart + Liquid Glass DonutChart + Exploded PieChart
    let area_card = Card::titled(
        "c_area",
        "Stacked Area Chart",
        Column::nested("area_body").custom(
            AreaChart::new("rev_area", "Revenue Stream")
                .categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul"])
                .stacked(true)
                .series(
                    ChartSeries::new(
                        "Subscriptions",
                        [34.0, 42.0, 48.0, 56.0, 64.0, 72.0, 82.0],
                        color!("#3b82f6"),
                    )
                    .fill_alpha(118),
                )
                .series(
                    ChartSeries::new(
                        "Enterprise",
                        [16.0, 20.0, 26.0, 32.0, 38.0, 46.0, 54.0],
                        color!("#10b981"),
                    )
                    .fill_alpha(110),
                )
                .active_index(Some(4))
                .unit("k")
                .size(500, 224)
                .view(),
        ),
    )
    .style(card_style);

    let donut_card = Card::titled(
        "c_donut",
        "Donut Chart · Liquid Glass Hub",
        Column::nested("donut_body").custom(
            DonutChart::new("traffic_donut", "Traffic Split")
                .slice("Desktop", 44.0, color!("#3b82f6"))
                .slice("Mobile", 28.0, color!("#10b981"))
                .slice("Embedded", 18.0, color!("#f59e0b"))
                .slice("Other", 10.0, color!("#f43f5e"))
                .inner_ratio(0.68)
                .pad_angle(1.6)
                .rounded_caps(true)
                .active_slice(Some(0))
                .explode(5)
                .center_label("$136k", "MRR")
                .liquid_center()
                .size(410, 224)
                .view(),
        ),
    )
    .style(
        CardStyle::new()
            .fill(Color(16, 20, 30, 195))
            .border(Color(255, 255, 255, 36))
            .radius(14)
            .padding(16),
    );

    let pie_card = Card::titled(
        "c_pie",
        "Pie Chart · Exploded Slice",
        Column::nested("pie_body").custom(
            DonutChart::pie("plan_pie", "Tier Share")
                .slice("Pro", 46.0, color!("#8b5cf6"))
                .slice("Team", 31.0, color!("#06b6d4"))
                .slice("Starter", 23.0, color!("#f59e0b"))
                .active_slice(Some(1))
                .explode(7)
                .size(390, 224)
                .view(),
        ),
    )
    .style(card_style);

    // Row 2: Grouped BarChart + Multi-Ring RadialBarChart + Multi-Series RadarChart
    let bar_card = Card::titled(
        "c_bar",
        "Grouped Bar Chart",
        Column::nested("bar_body").custom(
            BarChart::new("perf_bar", "Frame Budget")
                .categories(&["Q1", "Q2", "Q3", "Q4", "Q5"])
                .series(ChartSeries::new(
                    "Vulkan",
                    [62.0, 74.0, 86.0, 92.0, 98.0],
                    color!("#3b82f6"),
                ))
                .series(ChartSeries::new(
                    "CPU",
                    [44.0, 52.0, 61.0, 68.0, 75.0],
                    color!("#06b6d4"),
                ))
                .bar_radius(6)
                .active_index(Some(3))
                .unit(" fps")
                .size(460, 224)
                .view(),
        ),
    )
    .style(card_style);

    let radial_card = Card::titled(
        "c_radial",
        "Radial Bar Chart · KPI Rings",
        Column::nested("radial_body").custom(
            RadialBarChart::new("kpi_rings", "System Health")
                .ring("Speed", 94.0, color!("#10b981"))
                .ring("Memory", 86.0, color!("#3b82f6"))
                .ring("Visuals", 91.0, color!("#f59e0b"))
                .ring("Battery", 78.0, color!("#f43f5e"))
                .ring_thickness(10)
                .ring_gap(5)
                .center_label("87%", "Avg")
                .size(410, 224)
                .view(),
        ),
    )
    .style(card_style);

    let radar_card = Card::titled(
        "c_radar",
        "Radar Chart · Circular Web",
        Column::nested("radar_body").custom(
            RadarChart::new("cap_radar", "Capability")
                .axes(&["Speed", "RAM", "Glass", "A11y", "DX", "Size"])
                .circular_grid(true)
                .series(ChartSeries::new(
                    "Lutara",
                    [96.0, 94.0, 95.0, 88.0, 93.0, 97.0],
                    color!("#3b82f6"),
                ))
                .series(ChartSeries::new(
                    "Legacy",
                    [64.0, 52.0, 48.0, 74.0, 70.0, 58.0],
                    color!("#f43f5e"),
                ))
                .size(420, 224)
                .view(),
        ),
    )
    .style(card_style);

    // Row 3: 2D HeatmapChart + Conversion FunnelChart + Horizontal Stacked Bar & Stepped Line
    let heat_card = Card::titled(
        "c_heat",
        "2D Heatmap Matrix",
        Column::nested("heat_body").custom(
            HeatmapChart::new("ecu_heat", "Thermal / Load Map")
                .rows(&["2k", "4k", "6k", "8k"])
                .cols(&["20%", "40%", "60%", "80%", "100%"])
                .values(vec![
                    vec![14.0, 22.0, 31.0, 42.0, 54.0],
                    vec![20.0, 36.0, 52.0, 68.0, 79.0],
                    vec![28.0, 48.0, 67.0, 84.0, 93.0],
                    vec![34.0, 56.0, 76.0, 91.0, 99.0],
                ])
                .color_scale(&[
                    color!("#1e293b"),
                    color!("#0284c7"),
                    color!("#10b981"),
                    color!("#f59e0b"),
                    color!("red"),
                ])
                .size(440, 214)
                .view(),
        ),
    )
    .style(card_style);

    let funnel_card = Card::titled(
        "c_funnel",
        "Conversion Funnel",
        Column::nested("funnel_body").custom(
            FunnelChart::new("conv_funnel", "Pipeline")
                .stage("Visitors", 24_800.0, color!("#3b82f6"))
                .stage("Trial Started", 11_400.0, color!("#6366f1"))
                .stage("Activated", 6_200.0, color!("#10b981"))
                .stage("Subscribed", 2_480.0, color!("#f59e0b"))
                .size(430, 214)
                .view(),
        ),
    )
    .style(card_style);

    let line_card = Card::titled(
        "c_line",
        "Multi-Series Line Chart",
        Column::nested("line_body").custom(
            LineChart::new("lat_line", "Frame Time")
                .categories(&["00m", "10m", "20m", "30m", "40m", "50m"])
                .smooth(true)
                .show_dots(true)
                .series(ChartSeries::new(
                    "GPU ms",
                    [3.2, 2.8, 3.6, 2.9, 2.4, 2.6],
                    color!("#10b981"),
                ))
                .series(ChartSeries::new(
                    "CPU ms",
                    [6.4, 5.8, 7.2, 6.0, 5.4, 5.6],
                    color!("#f59e0b"),
                ))
                .active_index(Some(2))
                .unit("ms")
                .legend(ChartLegend::Bottom)
                .size(420, 214)
                .view(),
        ),
    )
    .style(card_style);

    let root = Column::new("charts_dash", full)
        .theme(theme)
        .spacing(20, 14)
        .row(
            Row::new("hdr")
                .align(Align::Center)
                .spacing(0, 12)
                .column(
                    Column::nested("hdr_txt")
                        .spacing(0, 2)
                        .label(
                            Label::themed("title", "Lutara Declarative Charts Suite")
                                .tone(LabelTone::Heading),
                        )
                        .label(
                            Label::themed(
                                "sub",
                                "Synthetic dashboard data · Timing, throughput and session values are illustrative",
                            )
                            .tone(LabelTone::Muted),
                        ),
                )
                .badge(Badge::new("b1", "9 Chart Families").variant(BadgeVariant::Success))
                .width(Width::Content)
                .badge(Badge::new("b2", "0 Extra Deps").variant(BadgeVariant::Accent))
                .width(Width::Content),
        )
        .row(
            Row::new("kpis")
                .spacing(0, 14)
                .card(kpi_card(
                    "k1",
                    1,
                    "Active Sessions",
                    "48,920",
                    "+14.2%",
                    BadgeVariant::Success,
                    Sparkline::area("sp1", [18.0, 24.0, 21.0, 32.0, 29.0, 41.0, 49.0])
                        .color(color!("#10b981")),
                ))
                .card(kpi_card(
                    "k2",
                    2,
                    "GPU Frame P95",
                    "2.6 ms",
                    "-18.4%",
                    BadgeVariant::Accent,
                    Sparkline::line("sp2", [4.1, 3.8, 3.5, 3.9, 3.1, 2.8, 2.6])
                        .color(color!("#3b82f6")),
                ))
                .card(kpi_card(
                    "k3",
                    3,
                    "Throughput / s",
                    "12.4k",
                    "+9.8%",
                    BadgeVariant::Warning,
                    Sparkline::bars("sp3", [6.2, 8.1, 7.4, 9.8, 10.6, 11.2, 12.4])
                        .color(color!("#f59e0b")),
                )),
        )
        .row(
            Row::new("r1")
                .spacing(0, 14)
                .card(area_card)
                .card(donut_card)
                .card(pie_card),
        )
        .row(
            Row::new("r2")
                .spacing(0, 14)
                .card(bar_card)
                .card(radial_card)
                .card(radar_card),
        )
        .row(
            Row::new("r3")
                .spacing(0, 14)
                .card(heat_card)
                .card(funnel_card)
                .card(line_card),
        );

    let mut ui = Ui::default();
    ui.set_measured_view(root, &mut text);

    let mut scene = Scene::default();
    scene.rect(full, full, Color::rgb(10, 11, 15));
    // Place a subtle luminous mesh behind the Liquid Glass Donut card so the glass center hub refracts cleanly.
    if let Some(donut_node) = ui
        .semantics()
        .find(|n| n.role == Role::Card && n.label.starts_with("Donut Chart"))
    {
        let bg = donut_node.bounds;
        let mesh = Mesh::points(&[
            ([0.15, 0.25], color!("#2563eb")),
            ([0.85, 0.30], color!("#ec4899")),
            ([0.25, 0.80], color!("#10b981")),
            ([0.82, 0.82], color!("#f59e0b")),
        ])
        .unwrap()
        .warp(0.24);
        scene.accent(bg, bg, 14, Accent::from(mesh));
    }

    text.append_ui_sync(&mut scene, &mut ui)?;

    gpu.invalidate_scene();
    cpu.render(&scene);
    let mut soft = Vec::new();
    cpu.write_ppm(&mut soft)?;
    std::fs::write(dir.join("charts-suite-cpu.ppm"), &soft)?;

    let gpu_path = dir.join("charts-suite-vulkan.ppm");
    let mut pixels = Vec::new();
    capture.write_ppm_vec(&mut gpu, &scene, &gpu_path, &mut pixels)?;
    std::fs::write(&gpu_path, &pixels)?;
    let fx_bytes = gpu.fx_bytes().unwrap_or(0);
    println!("charts_suite_showcase fx_pool={fx_bytes} B");
    assert!(fx_bytes <= 16 * 1024 * 1024);
    capture_isolation::write_capture_manifest(&dir)?;
    Ok(())
}
