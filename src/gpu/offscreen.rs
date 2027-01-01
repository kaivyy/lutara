//! Explicit Vulkan readback tests through `lutara-render-gpu`'s hidden offscreen harness.
use std::fs;
use std::path::Path;

use lutara_render_gpu::offscreen::{
    OffscreenRenderer, QUAD_BYTES, process_cpu_ticks, report_process_usage,
};

use crate::{BackdropBlur, Color, Input, Key, KeyState, LiquidGlass, Rect, RgbaImage, Scene, Ui};

use super::super::arabic_fixture as arabic;
#[path = "../../examples/shared/counter.rs"]
mod counter;
#[path = "../../examples/shared/gallery.rs"]
mod gallery;

#[test]
#[ignore = "explicit Vulkan qualification; set LUTARA_CAPTURE_DIR to retain PPMs"]
fn counter_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let slug = crate::capture_isolation::gpu_adapter_slug();
    let output =
        crate::capture_isolation::require_capture_dir("LUTARA_CAPTURE_DIR", &slug, "counter")?;
    let output = output.as_path();
    let cpu_ticks = process_cpu_ticks()?;
    let mut renderer = OffscreenRenderer::qualification()?;
    assert!(!renderer.has_buffers());

    let mut counter = counter::Counter::default();
    let mut ui = Ui::default();
    let mut text = counter::text_engine()?;
    counter.set_view(&mut ui);
    assert_eq!(ui.dispatch(Input::Key(Key::Tab, KeyState::Down)), None);
    assert!(ui.take_redraw());
    let scene = counter::scene(&ui, &mut text)?;
    let mut capture = renderer.capture(counter::WIDTH, counter::HEIGHT);
    capture.write_ppm(&mut renderer, &scene, &output.join("before.ppm"))?;
    let snapshot = renderer.buffer_snapshot();
    capture.write_ppm(&mut renderer, &scene, &output.join("repeat.ppm"))?;
    assert_eq!(
        fs::read(output.join("before.ppm"))?,
        fs::read(output.join("repeat.ppm"))?
    );
    assert_eq!(renderer.buffer_snapshot(), snapshot);

    assert_eq!(ui.dispatch(Input::PointerDown { x: 65, y: 170 }), None);
    let id = ui
        .dispatch(Input::PointerUp { x: 65, y: 170 })
        .expect("counter activation");
    counter.activate(id, &mut ui);
    assert_eq!(counter.0, 1);
    assert!(ui.take_redraw());
    renderer.invalidate_scene();
    let scene = counter::scene(&ui, &mut text)?;
    capture.write_ppm(&mut renderer, &scene, &output.join("after.ppm"))?;
    assert_eq!(renderer.buffer_snapshot(), snapshot);
    assert!(!ui.take_redraw());

    let header = b"P6\n440 280\n255\n";
    for (name, golden) in [
        (
            "before.ppm",
            include_bytes!(
                "../../research/benchmarks/lutara-cpu-foundation/screenshots/before.ppm"
            )
            .as_slice(),
        ),
        (
            "after.ppm",
            include_bytes!("../../research/benchmarks/lutara-cpu-foundation/screenshots/after.ppm")
                .as_slice(),
        ),
    ] {
        let actual = fs::read(output.join(name))?;
        let actual = actual.strip_prefix(header).expect("offscreen PPM header");
        let expected = golden.strip_prefix(header).expect("CPU PPM header");
        assert_eq!(actual.len(), expected.len());
        let delta = actual
            .iter()
            .zip(expected)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap();
        eprintln!("{name} CPU max RGB delta={delta}");
        assert!(delta <= 3, "{name} max channel delta {delta} exceeds 3");
    }
    drop((snapshot, capture, renderer));
    eprintln!("capture and scene renderer owners dropped");
    crate::capture_isolation::write_capture_manifest(output)?;
    report_process_usage(cpu_ticks)?;
    Ok(())
}

#[test]
#[ignore = "explicit Vulkan gallery capture; set LUTARA_CAPTURE_DIR"]
fn gallery_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let slug = crate::capture_isolation::gpu_adapter_slug();
    let output =
        crate::capture_isolation::require_capture_dir("LUTARA_CAPTURE_DIR", &slug, "gallery")?;
    let output = output.as_path();
    let cpu_ticks = process_cpu_ticks()?;
    let mut renderer = OffscreenRenderer::qualification()?;
    assert!(!renderer.has_buffers());
    let mut capture = renderer.capture(gallery::WIDTH, gallery::HEIGHT);
    let mut buffers = None;
    let prior = std::env::var_os("LUTARA_COMPARE_GALLERY_DIR").map(std::path::PathBuf::from);
    let mut ppm = Vec::new();
    gallery::capture(|name, scene, changed| {
        if changed {
            renderer.invalidate_scene();
        }
        let filename = format!("{name}.ppm");
        let reference = if let Some(prior) = &prior
            && !name.starts_with("reflow-")
            && !name.starts_with("collection-")
            && !name.starts_with("text-ime-")
            && !name.starts_with("overlay-")
        {
            let path = prior.join(&filename);
            ppm.clear();
            capture
                .write_ppm_vec(&mut renderer, scene, &path, &mut ppm)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            assert!(ppm == fs::read(&path)?, "Vulkan frame differs: {name}");
            eprintln!("verified {name} against retained PPM");
            path
        } else {
            let path = output.join(filename);
            capture
                .write_ppm(&mut renderer, scene, &path)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            path
        };
        let current = renderer.buffer_snapshot();
        // StagedShrink reclaims oversized buffers at the text-free edge probe
        // and after the large image. The next text scene grows them again.
        let transition = matches!(
            name,
            "light" | "edges" | "layout-light" | "input-focused" | "visual-half" | "archive-light"
        );
        assert_eq!(
            buffers.as_ref() != Some(&current),
            transition,
            "gallery buffer change at {name}"
        );
        if transition {
            assert!(changed);
            ppm.clear();
            capture
                .write_ppm_vec(&mut renderer, scene, &reference, &mut ppm)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            assert_eq!(renderer.last_upload_bytes(), 0, "repeat upload at {name}");
            assert!(
                renderer.buffer_snapshot() == current,
                "repeat allocation at {name}"
            );
            assert!(ppm == fs::read(&reference)?, "repeat pixels at {name}");
        }
        buffers = Some(current);
        Ok(())
    })?;
    for (initial, repeat) in [
        ("light", "repeat"),
        ("layout-light", "layout-repeat"),
        ("input-edited", "input-repeat"),
        ("choice-dark", "choice-repeat"),
        ("slider-dark", "slider-repeat"),
        ("visual-dark", "visual-repeat"),
        ("archive-menu", "archive-repeat"),
    ] {
        assert_eq!(
            fs::read(
                prior
                    .as_deref()
                    .unwrap_or(output)
                    .join(format!("{initial}.ppm"))
            )?,
            fs::read(
                prior
                    .as_deref()
                    .unwrap_or(output)
                    .join(format!("{repeat}.ppm"))
            )?,
        );
    }
    assert_eq!(
        fs::read(output.join("reflow-narrow.ppm"))?,
        fs::read(output.join("reflow-repeat.ppm"))?
    );
    assert_eq!(
        fs::read(output.join("collection-dark.ppm"))?,
        fs::read(output.join("collection-repeat.ppm"))?
    );
    assert_eq!(
        fs::read(output.join("overlay-scroll-light.ppm"))?,
        fs::read(output.join("overlay-scroll-repeat.ppm"))?
    );
    gallery::capture_shell(|name, bounds, scene, changed| {
        let [_, _, width, height] = bounds.edges();
        if capture.dimensions() != (width as u32, height as u32) {
            capture = renderer.capture(width as u32, height as u32);
        }
        if name == "shell-spin" {
            let bytes = renderer.update_colors(scene);
            assert!(bytes > 0 && bytes <= 8 * QUAD_BYTES);
        } else if changed {
            renderer.invalidate_scene();
        }
        capture
            .write_ppm(&mut renderer, scene, &output.join(format!("{name}.ppm")))
            .map_err(|e| std::io::Error::other(e.to_string()))
    })?;
    assert_eq!(
        fs::read(output.join("shell-spin.ppm"))?,
        fs::read(output.join("shell-repeat.ppm"))?
    );
    // Replacing an image of the same size must refresh the clipped pixels.
    let mut probe = renderer.capture(3, 1);
    for red in [200, 40] {
        let mut scene = Scene::default();
        let area = Rect::new(0, 0, 3, 1);
        scene.rect(area, area, Color::rgb(20, 40, 60));
        let image = RgbaImage::new(
            4,
            1,
            &[
                0, 0, 0, 255, 200, 0, 0, 255, red, 100, 20, 128, 0, 0, 255, 0,
            ],
        )?;
        scene.image(-1, 0, Rect::new(1, 0, 2, 1), &image)?;
        renderer.invalidate_scene();
        let path = output.join(format!("clip-{red}.ppm"));
        probe.write_ppm(&mut renderer, &scene, &path)?;
        let bytes = fs::read(path)?;
        let pixels = bytes.strip_prefix(b"P6\n3 1\n255\n").unwrap();
        let expected = [20, 40, 60, 10 + red / 2, 70, 40, 20, 40, 60];
        assert_eq!(pixels.len(), expected.len());
        assert!(pixels.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1));
    }
    drop((probe, buffers, capture, renderer));
    eprintln!("gallery capture and scene renderer owners dropped");
    crate::capture_isolation::write_capture_manifest(output)?;
    report_process_usage(cpu_ticks)?;
    Ok(())
}

#[test]
#[ignore = "explicit Vulkan Arabic fallback capture; set LUTARA_CAPTURE_DIR and LUTARA_ARABIC_CPU_DIR"]
fn arabic_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let slug = crate::capture_isolation::gpu_adapter_slug();
    let output = crate::capture_isolation::require_capture_dir(
        "LUTARA_CAPTURE_DIR",
        &slug,
        "arabic-fallback",
    )?;
    let output = output.as_path();
    let cpu_ticks = process_cpu_ticks()?;
    let mut renderer = OffscreenRenderer::qualification()?;
    let (mut text, font_bytes) = arabic::text_engine()?;
    let res = arabic::prepare_scenes(&mut text)?;
    let mut capture = renderer.capture(arabic::WIDTH, arabic::HEIGHT);

    let light_path = output.join("arabic-fallback-light.ppm");
    let repeat_path = output.join("arabic-fallback-repeat.ppm");
    let dark_path = output.join("arabic-fallback-dark.ppm");

    capture.write_ppm(&mut renderer, &res.light, &light_path)?;
    capture.write_ppm(&mut renderer, &res.light, &repeat_path)?;
    assert_eq!(
        fs::read(&light_path)?,
        fs::read(&repeat_path)?,
        "Arabic Vulkan capture must be byte-deterministic"
    );
    renderer.invalidate_scene();
    capture.write_ppm(&mut renderer, &res.dark, &dark_path)?;

    if let Some(cpu_dir) = std::env::var_os("LUTARA_ARABIC_CPU_DIR") {
        let base = Path::new(&cpu_dir);
        let cpu_dir = if base.join("arabic-fallback-light.ppm").exists() {
            base.to_path_buf()
        } else {
            base.join("cpu").join("arabic-fallback")
        };
        let header = format!("P6\n{} {}\n255\n", arabic::WIDTH, arabic::HEIGHT);
        let header = header.as_bytes();
        for name in ["arabic-fallback-light.ppm", "arabic-fallback-dark.ppm"] {
            let gpu = fs::read(output.join(name))?;
            let cpu = fs::read(cpu_dir.join(name))?;
            let gpu_px = gpu.strip_prefix(header).expect("GPU PPM header");
            let cpu_px = cpu.strip_prefix(header).expect("CPU PPM header");
            assert_eq!(gpu_px.len(), cpu_px.len());
            let delta = gpu_px
                .iter()
                .zip(cpu_px)
                .map(|(a, b)| a.abs_diff(*b))
                .max()
                .unwrap_or(0);
            eprintln!("arabic {name} CPU/Vulkan max RGB delta={delta}");
            assert!(delta <= 3, "arabic {name} max RGB delta {delta} exceeds 3");
        }
    }
    eprintln!(
        "arabic vulkan ok font_bytes={font_bytes} prior_card_layout_bottom={} fitted_card_layout_bottom={}",
        res.prior_card_layout_bottom, res.fitted_card_layout_bottom
    );
    drop((res, text, capture, renderer));
    crate::capture_isolation::write_capture_manifest(output)?;
    report_process_usage(cpu_ticks)?;
    Ok(())
}

#[test]
#[ignore = "explicit glass capture"]
fn fx_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let mut renderer = OffscreenRenderer::qualification()?;
    let ticks = process_cpu_ticks()?;
    let slug = crate::capture_isolation::gpu_adapter_slug();
    let dir = crate::capture_isolation::require_capture_dir("LUTARA_CAPTURE_DIR", &slug, "fx")?;
    crate::fx_cases::cases(|name, w, h, scene| {
        let mut capture = renderer.capture(w, h);
        renderer.invalidate_scene();
        let path = dir.join(format!("{name}.ppm"));
        capture.write_ppm(&mut renderer, scene, &path).unwrap();
        let allocations = renderer.fx_allocations();
        assert_eq!(renderer.fx_bytes().is_none_or(|b| b == 0), name == "ramps");
        assert!(renderer.fx_bytes().is_none_or(|b| b <= 16 * 1024 * 1024));
        let mut repeat = Vec::new();
        capture
            .write_ppm_vec(&mut renderer, scene, &path, &mut repeat)
            .unwrap();
        assert!(repeat == fs::read(&path).unwrap());
        assert_eq!(allocations, renderer.fx_allocations());
        if name == "nested" {
            for scale in [1.5, 2.] {
                let mut larger =
                    renderer.capture((w as f32 * scale) as u32, (h as f32 * scale) as u32);
                larger.set_scale(scale);
                let path = dir.join(format!("dpi-{}.ppm", (scale * 100.) as u32));
                larger.write_ppm(&mut renderer, scene, &path).unwrap();
                repeat.clear();
                larger
                    .write_ppm_vec(&mut renderer, scene, &path, &mut repeat)
                    .unwrap();
                assert!(repeat == fs::read(path).unwrap());
            }
        }
    });
    let mut alpha = renderer.capture(64, 32);
    alpha.set_alpha_check(Some(128));
    let b = Rect::new(0, 0, 64, 32);
    for red in [100, 200] {
        let mut clear = Scene::default();
        clear.rect(b, b, Color(red, 0, 0, 128));
        clear.backdrop(b, b, 10, BackdropBlur::new(6));
        renderer.invalidate_scene();
        let mut bytes = Vec::new();
        alpha.write_ppm_vec(&mut renderer, &clear, Path::new("alpha"), &mut bytes)?;
        assert!(
            bytes
                .strip_prefix(b"P6\n64 32\n255\n")
                .unwrap()
                .as_chunks::<3>()
                .0
                .iter()
                .all(|c| *c == [red / 2, 0, 0])
        );
    }
    let mut wide = renderer.capture(3840, 2160);
    let b = Rect::new(0, 0, 3840, 2160);
    let mut large = Scene::default();
    large.rect(b, b, Color::rgb(22, 32, 52));
    for i in 0..192 {
        large.rect(
            Rect::new(i * 20, i * 4, 9, 1490),
            b,
            Color::rgb(220, 165, 94),
        );
    }
    large.backdrop(b, b, 32, BackdropBlur::new(2));
    renderer.invalidate_scene();
    let path = dir.join("reduced-4k.ppm");
    wide.write_ppm(&mut renderer, &large, &path)?;
    assert!(renderer.fx_bytes().unwrap() <= 16 * 1024 * 1024);
    let mut repeat = Vec::new();
    wide.write_ppm_vec(&mut renderer, &large, &path, &mut repeat)?;
    assert!(repeat == fs::read(path)?);
    large.liquid_glass(b, b, 0, LiquidGlass::default().tint(Color(10, 40, 70, 128)));
    renderer.invalidate_scene();
    let path = dir.join("tint-limit.ppm");
    wide.write_ppm(&mut renderer, &large, &path)?;
    assert_eq!(renderer.fx_fallback_count(), 1);
    repeat.clear();
    wide.write_ppm_vec(&mut renderer, &large, &path, &mut repeat)?;
    assert!(repeat == fs::read(path)?);
    renderer.trim_fx();
    crate::capture_isolation::write_capture_manifest(&dir)?;
    report_process_usage(ticks)?;
    Ok(())
}

#[cfg(feature = "cpu-headless")]
#[test]
fn sheen_and_border_spot_cpu_gpu_parity() -> Result<(), Box<dyn std::error::Error>> {
    use crate::CpuSurface;
    use lutara_core::Light;

    const W: u32 = 320;
    const H: u32 = 160;
    let screen = Rect::new(0, 0, W as i32, H as i32);
    let mut scene = Scene::default();
    scene.rect(screen, screen, Color::rgb(24, 26, 32));

    let sheen_card = Rect::new(16, 20, 136, 120);
    scene.rounded_rect(sheen_card, screen, 12, Color::rgb(42, 68, 128));
    assert!(scene.accent(
        sheen_card,
        screen,
        12,
        Light::sheen().position(0.45).slant(0.38).band_width(0.18),
    ));

    let spot_card = Rect::new(168, 20, 136, 120);
    scene.rounded_rect(spot_card, screen, 12, Color::rgb(28, 30, 36));
    assert!(
        scene.accent(
            spot_card,
            screen,
            12,
            Light::border_spot_at(0.35, 0.25)
                .thickness(2.0)
                .inner_wash(0.22)
                .color(Color::rgb(96, 165, 250)),
        )
    );

    let mut cpu = CpuSurface::new(W, H)?;
    cpu.render(&scene);
    let mut cpu_ppm = Vec::new();
    cpu.write_ppm(&mut cpu_ppm)?;

    let mut renderer = OffscreenRenderer::qualification()?;
    let mut capture = renderer.capture(W, H);
    let mut gpu_ppm = Vec::new();
    capture.write_ppm_vec(&mut renderer, &scene, Path::new("sheen-spot"), &mut gpu_ppm)?;

    let header = format!("P6\n{W} {H}\n255\n");
    let header_bytes = header.as_bytes();
    let cpu_px = cpu_ppm.strip_prefix(header_bytes).expect("CPU PPM header");
    let gpu_px = gpu_ppm.strip_prefix(header_bytes).expect("GPU PPM header");
    assert_eq!(cpu_px.len(), gpu_px.len());
    let delta = cpu_px
        .iter()
        .zip(gpu_px)
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or(0);
    eprintln!("sheen_and_border_spot CPU/GPU max RGB delta={delta}");
    assert!(
        delta <= 2,
        "sheen_and_border_spot CPU/GPU max RGB delta {delta} exceeds 2"
    );
    Ok(())
}
