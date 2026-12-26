//! Explicit deterministic qualification through the public facade.
use super::*;
#[path = "../examples/shared/radiance.rs"]
mod radiance;
use radiance::{FRAME, ICE, SKY};
use std::time::{Duration, Instant};

fn cases(mut frame: impl FnMut(&str, &Scene, bool)) {
    let mut text = radiance::font().unwrap();
    let mut ui = Ui::default();
    for (name, dark, active) in [
        ("light", false, false),
        ("dark", true, false),
        ("live", true, true),
    ] {
        ui.set_view(radiance::view(dark, active));
        let start = Instant::now();
        let mut scene = radiance::panel(&ui, &mut text, dark).unwrap();
        eprintln!("scene {name} prepare_us={}", start.elapsed().as_micros());
        frame(name, &scene, false);
        ui.take_redraw();
        if active {
            for (label, ms) in [("current-80", 80), ("current-210", 130)] {
                let start = Instant::now();
                assert!(ui.advance_motion(Duration::from_millis(ms)));
                assert!(lutara_ui::__platform::refresh_motion(&ui, &mut scene));
                eprintln!("scene {label} patch_us={}", start.elapsed().as_micros());
                frame(label, &scene, true);
                ui.take_redraw();
            }
            ui.set_reduced_motion(true);
            assert!(ui.next_frame().is_none());
            frame(
                "reduced",
                &radiance::panel(&ui, &mut text, dark).unwrap(),
                false,
            );
            ui.set_reduced_motion(false);
        }
    }
    let bg = Color::rgb(10, 14, 30);
    let violet = Color::rgb(159, 116, 255);
    let mint = Color::rgb(56, 223, 196);
    let base = || {
        let mut s = Scene::default();
        s.rect(FRAME, FRAME, bg);
        s
    };
    let names = ["Soft", "Neon", "Aura"];
    for (name, layers) in [
        (
            "halos",
            [
                Glow::soft().color(violet),
                Glow::neon().color(mint),
                Glow::aura(SKY).color(violet),
            ],
        ),
        ("borders", [Glow::soft(); 3]),
    ] {
        let mut s = base();
        let start = Instant::now();
        for i in 0..3 {
            let b = Rect::new(37 + i as i32 * 196, 126, 174, 148);
            s.rounded_rect(b, FRAME, 28, Color::rgb(24, 30, 52));
            if name == "halos" {
                s.accent(b, FRAME, 28, layers[i].radius(22.).inner(0.4));
            } else {
                s.accent(
                    b,
                    FRAME,
                    28,
                    Electric::border()
                        .colors(ICE, [SKY, violet, mint][i])
                        .amplitude(1. + i as f32 * 2.)
                        .seed(i as u32),
                );
            }
        }
        eprintln!("scene {name} prepare_us={}", start.elapsed().as_micros());
        for (i, title) in names.iter().enumerate() {
            let mut caption = Ui::default();
            caption.set_view(
                Column::new("caption", Rect::new(62 + i as i32 * 196, 181, 138, 50)).label(
                    Label::new(
                        "style",
                        if name == "halos" {
                            *title
                        } else {
                            ["Still", "Surge", "Storm"][i]
                        },
                        TextStyle::new(22, ICE),
                    ),
                ),
            );
            text.append_ui(&mut s, &caption).unwrap();
        }
        frame(name, &s, false);
    }
    let b = Rect::new(76, 72, 488, 256);
    for (name, layer) in [
        (
            "arc",
            Accent::from(
                Electric::arc([28, 154], [460, 102])
                    .colors(ICE, SKY)
                    .amplitude(21.)
                    .seed(803),
            ),
        ),
        ("single", Electric::border().colors(ICE, SKY).into()),
        ("soft", Glow::soft().color(violet).radius(24.).into()),
        (
            "lighting",
            Light::spot(0.3, 0.2).radius(200.).color(ICE).into(),
        ),
        ("rim", Light::rim(-1., -1.).color(SKY).into()),
        ("mesh", Mesh::new([violet, mint, SKY, bg]).into()),
        (
            "grain",
            Mesh::new([violet, mint, SKY, bg])
                .grain(0.075, 1., 401)
                .into(),
        ),
    ] {
        let mut s = base();
        s.rounded_rect(b, FRAME, 36, Color::rgb(24, 30, 52));
        let start = Instant::now();
        assert!(s.accent(b, FRAME, 36, layer));
        eprintln!("scene {name} prepare_ns={}", start.elapsed().as_nanos());
        frame(name, &s, false);
    }
    ui = Ui::default();
    let content = || {
        Column::nested("entry")
            .spacing(22, 14)
            .height(186)
            .label(Label::themed("title", "Tidal atlas").tone(LabelTone::Heading))
            .label(Label::themed("details", "04   /   Open water"))
            .button(Button::themed("action", "Explore"))
    };
    let scene = |ui: &Ui, text: &mut TextEngine| {
        let mut s = base();
        text.append_ui(&mut s, ui).unwrap();
        s
    };
    ui.set_view(
        Column::new("root", FRAME)
            .theme(Theme::dark())
            .spacing(0, 0)
            .card(
                Card::new("Atlas", content().margin(84))
                    .accent(Light::pointer().color(SKY).radius(190.))
                    .accent(Glow::neon().color(SKY).intensity(0.62))
                    .spring(Spring::new(360., 0.48)),
            ),
    );
    let mut s = scene(&ui, &mut text);
    frame("rest", &s, false);
    ui.take_redraw();
    ui.dispatch(Input::PointerMove { x: 415, y: 140 });
    assert!(lutara_ui::__platform::refresh_motion(&ui, &mut s));
    frame("pointer", &s, true);
    ui.take_redraw();
    for (name, ms) in [("spring-40", 40), ("spring-150", 110), ("settled", 2000)] {
        assert!(ui.advance_motion(Duration::from_millis(ms)));
        assert!(lutara_ui::__platform::refresh_motion(&ui, &mut s));
        frame(name, &s, true);
        ui.take_redraw();
    }
    assert!(ui.next_frame().is_none());
    ui = Ui::default();
    ui.set_view(
        Column::new("root", FRAME)
            .theme(Theme::dark())
            .spacing(0, 0)
            .card(
                Card::new("Pulse", content().margin(84))
                    .accent(Glow::aura(mint).color(violet).pulse(640))
                    .accent(Ripple::new(0.7, 0.3, 640).color(SKY))
                    .accent(Electric::border().colors(ICE, SKY).zap(360)),
            ),
    );
    let mut s = scene(&ui, &mut text);
    frame("strike", &s, false);
    ui.take_redraw();
    for (name, ms) in [("ripple", 82), ("pulse", 238), ("idle", 320)] {
        assert!(ui.advance_motion(Duration::from_millis(ms)));
        assert!(lutara_ui::__platform::refresh_motion(&ui, &mut s));
        frame(name, &s, true);
        ui.take_redraw();
    }
    assert!(ui.next_frame().is_none());
    for (name, offset) in [("glass", 0), ("scroll", 82)] {
        let mut ui = Ui::default();
        let child = Column::nested("scroll").spacing(0, 0).card(
            Card::new("Floating", content().margin(20))
                .liquid_glass(LiquidGlass::default().frost(12).tint(Color(8, 16, 31, 185)))
                .accent(Light::rim(-0.5, -1.).color(ICE))
                .accent(Glow::soft().color(mint))
                .accent(Electric::border().colors(ICE, mint)),
        );
        ui.set_view(
            Column::new("page", FRAME)
                .spacing(68, 0)
                .theme(Theme::dark())
                .scroll_area(ScrollArea::new("area", "Sounds", 234, 380, offset, child)),
        );
        let mut s = base();
        s.accent(
            FRAME,
            FRAME,
            0,
            Mesh::new([violet, mint, SKY, bg]).grain(0.02, 1., 2),
        );
        s.rounded_rect(Rect::new(340, 48, 156, 150), FRAME, 75, ICE);
        text.append_ui(&mut s, &ui).unwrap();
        frame(name, &s, false);
    }
    frame("plain", &base(), false);
}

#[test]
#[cfg(feature = "cpu-headless")]
fn cpu_accents() {
    let output =
        crate::capture_isolation::isolated_capture_dir("LUTARA_ACCENT_DIR", "cpu", "accents")
            .unwrap();
    let mut surface = CpuSurface::new(640, 400).unwrap();
    cases(|name, s, _| {
        let start = Instant::now();
        surface.render(s);
        let raster = start.elapsed();
        let mut ppm = vec![];
        surface.write_ppm(&mut ppm).unwrap();
        if let Some(dir) = &output {
            std::fs::write(dir.join(format!("{name}.ppm")), &ppm).unwrap();
        }
        let start = Instant::now();
        surface.render(s);
        eprintln!(
            "cpu {name} render_us={} repeat_us={} scratch={}",
            raster.as_micros(),
            start.elapsed().as_micros(),
            surface.blur_scratch_bytes()
        );
        let mut again = vec![];
        surface.write_ppm(&mut again).unwrap();
        assert!(again == ppm);
        assert_eq!(
            surface.blur_scratch_bytes() > 0,
            matches!(name, "glass" | "scroll")
        );
    });
    if let Some(dir) = &output {
        crate::capture_isolation::write_capture_manifest(dir).unwrap();
    }
}
#[test]
#[cfg(feature = "desktop-gpu")]
#[ignore = "explicit Vulkan qualification"]
fn gpu_accents() {
    use lutara_render_gpu::offscreen::OffscreenRenderer;
    let slug = crate::capture_isolation::gpu_adapter_slug();
    let dir = crate::capture_isolation::require_capture_dir("LUTARA_CAPTURE_DIR", &slug, "accents")
        .unwrap();
    let ticks = lutara_render_gpu::offscreen::process_cpu_ticks().unwrap();
    let mut renderer = OffscreenRenderer::qualification().unwrap();
    let mut capture = renderer.capture(640, 400);
    cases(|name, s, patch| {
        if patch {
            let bytes = renderer.update_colors(s);
            assert!(bytes > 0 && bytes <= 2 * 513 * 4 + 64, "{name} {bytes}");
            assert_eq!(renderer.update_colors(s), 0);
        } else {
            renderer.invalidate_scene();
        }
        let path = dir.join(format!("{name}.ppm"));
        let start = Instant::now();
        let mut first = vec![];
        capture
            .write_ppm_vec(&mut renderer, s, &path, &mut first)
            .unwrap();
        eprintln!(
            "gpu {name} inclusive_us={} pool={:?}",
            start.elapsed().as_micros(),
            renderer.fx_bytes()
        );
        std::fs::write(&path, &first).unwrap();
        let mut repeat = vec![];
        capture
            .write_ppm_vec(&mut renderer, s, &path, &mut repeat)
            .unwrap();
        assert!(first == repeat);
        if patch {
            renderer.invalidate_scene();
            repeat.clear();
            capture
                .write_ppm_vec(&mut renderer, s, &path, &mut repeat)
                .unwrap();
            assert!(first == repeat, "{name} patched != full");
        }
        if name == "scroll" || name == "dark" {
            let mut hi = renderer.capture(960, 600);
            hi.set_scale(1.5);
            let path = dir.join(format!("{name}-150.ppm"));
            hi.write_ppm(&mut renderer, s, &path).unwrap();
            repeat.clear();
            hi.write_ppm_vec(&mut renderer, s, &path, &mut repeat)
                .unwrap();
            assert!(std::fs::read(path).unwrap() == repeat);
        }
        assert_eq!(
            renderer.fx_bytes().unwrap_or(0) > 0,
            matches!(name, "glass" | "scroll")
        );
    });
    let mut alpha = renderer.capture(48, 32);
    alpha.set_alpha_check(Some(128));
    let b = Rect::new(0, 0, 48, 32);
    let mut surface = Scene::default();
    surface.accent(
        b,
        b,
        0,
        Mesh::new([Color(200, 100, 40, 128); 4]).grain(0.08, 1., 3),
    );
    renderer.invalidate_scene();
    let mut bytes = vec![];
    alpha
        .write_ppm_vec(
            &mut renderer,
            &surface,
            std::path::Path::new("alpha"),
            &mut bytes,
        )
        .unwrap();
    drop((capture, alpha, renderer));
    crate::capture_isolation::write_capture_manifest(&dir).unwrap();
    lutara_render_gpu::offscreen::report_process_usage(ticks).unwrap();
}

#[test]
#[cfg(feature = "cpu-headless")]
fn alpha_and_grain_are_local() {
    let bounds = Rect::new(0, 0, 80, 40);
    let mut out = CpuSurface::new(80, 40).unwrap();
    let mut paint = |seed| {
        let mut s = Scene::default();
        s.accent(
            bounds,
            Rect::new(0, 0, 70, 40),
            6,
            Mesh::new([Color(160, 50, 20, 128); 4]).grain(0.2, 2., seed),
        );
        out.render(&s);
        out.rgba().to_vec()
    };
    let data = paint(12);
    assert_eq!(data, paint(12));
    assert_ne!(data, paint(13));
    let alpha = |x: usize, y: usize| data[(80 * y + x) * 4 + 3];
    assert_eq!(alpha(0, 0), 0);
    assert_eq!(alpha(69, 20), 128);
    assert_eq!(alpha(70, 20), 0);
    assert!(
        data.as_chunks::<4>()
            .0
            .iter()
            .all(|p| p[..3].iter().all(|x| *x <= p[3]))
    );
}
