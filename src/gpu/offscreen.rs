//! Explicit Vulkan readback for the shared counter and gallery fixtures.
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::{SceneRenderer, gpu_instance, select_adapter, w};
use crate::{Input, Key, KeyState, Scene, Ui};

#[path = "../../examples/shared/counter.rs"]
mod counter;

const FORMAT: w::TextureFormat = w::TextureFormat::Rgba8Unorm;
#[path = "../../examples/shared/arabic.rs"]
mod arabic;
#[path = "../../examples/shared/gallery.rs"]
mod gallery;

struct Capture {
    texture: w::Texture,
    view: w::TextureView,
    rgb: Vec<u8>,
    buffer: w::Buffer,
    size: w::Extent3d,
    padded_row: u32,
}

impl Capture {
    fn new(device: &w::Device, width: u32, height: u32) -> Self {
        let size = w::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let row_bytes = width * 4;
        let padded_row = row_bytes.next_multiple_of(w::COPY_BYTES_PER_ROW_ALIGNMENT);
        let texture = device.create_texture(&w::TextureDescriptor {
            label: Some("Lutara offscreen color"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: w::TextureDimension::D2,
            texture_binding_view_dimension: None,
            format: FORMAT,
            usage: w::TextureUsages::RENDER_ATTACHMENT | w::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let buffer = device.create_buffer(&w::BufferDescriptor {
            label: Some("Lutara pixel readback"),
            size: u64::from(padded_row) * u64::from(height),
            usage: w::BufferUsages::COPY_DST | w::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        eprintln!(
            "capture allocated texture_bytes={} readback_bytes={} row_bytes={row_bytes} padded_row={padded_row}",
            u64::from(row_bytes) * u64::from(height),
            buffer.size(),
        );
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            view,
            rgb: vec![0; width as usize * 3],
            buffer,
            size,
            padded_row,
        }
    }

    fn write_ppm(
        &mut self,
        scene_renderer: &mut SceneRenderer,
        scene: &Scene,
        path: &Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.ppm(scene_renderer, scene, path, || {
            File::create(path).map(BufWriter::new)
        })
    }

    fn ppm<W: Write>(
        &mut self,
        scene_renderer: &mut SceneRenderer,
        scene: &Scene,
        label: &Path,
        writer: impl FnOnce() -> std::io::Result<W>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let w::Extent3d { width, height, .. } = self.size;
        let mut encoder = scene_renderer
            .device
            .create_command_encoder(&Default::default());
        scene_renderer.record(scene, (width, height, 1.0), &self.view, &mut encoder)?;
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            w::TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout: w::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.padded_row),
                    rows_per_image: None,
                },
            },
            self.size,
        );
        let started = Instant::now();
        let submission = scene_renderer
            .queue
            .submit([encoder.finish()])
            .ok_or("offscreen Vulkan submission failed")?;
        let (send, recv) = mpsc::channel();
        let slice = self.buffer.slice(..);
        slice.map_async(w::MapMode::Read, move |result| {
            let _ = send.send(result);
        });
        scene_renderer.device.poll(w::PollType::Wait {
            submission_index: Some(submission),
            timeout: Some(Duration::from_secs(10)),
        })?;
        recv.try_recv()??;
        let ready = started.elapsed();
        let mapped = Instant::now();
        let write = (|| -> std::io::Result<Duration> {
            let bytes = slice.get_mapped_range().map_err(std::io::Error::other)?;
            let ppm_started = Instant::now();
            let mut writer = writer()?;
            write!(writer, "P6\n{} {}\n255\n", width, height)?;
            for padded_row in bytes.chunks_exact(self.padded_row as usize) {
                for (rgba, rgb) in padded_row[..width as usize * 4]
                    .chunks_exact(4)
                    .zip(self.rgb.chunks_exact_mut(3))
                {
                    rgb.copy_from_slice(&rgba[..3]);
                }
                writer.write_all(&self.rgb)?;
            }
            writer.flush()?;
            Ok(ppm_started.elapsed())
        })();
        self.buffer.unmap();
        eprintln!(
            "capture {} ready_us={} mapped_us={} ppm_us={} unmapped=true",
            label.display(),
            ready.as_micros(),
            mapped.elapsed().as_micros(),
            write?.as_micros(),
        );
        Ok(())
    }
}

#[test]
#[ignore = "explicit Vulkan qualification; set LUTARA_CAPTURE_DIR to retain PPMs"]
fn counter_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::var_os("LUTARA_CAPTURE_DIR").ok_or("set LUTARA_CAPTURE_DIR")?;
    let output = Path::new(&output);
    fs::create_dir_all(output)?;
    let cpu_ticks = process_cpu_ticks()?;
    let mut renderer = qualification_renderer()?;
    assert!(renderer.quads.is_none() && renderer.masks.is_none());

    let mut counter = counter::Counter::default();
    let mut ui = Ui::default();
    let mut text = counter::text_engine()?;
    counter.set_view(&mut ui);
    assert_eq!(ui.dispatch(Input::Key(Key::Tab, KeyState::Down)), None);
    assert!(ui.take_redraw());
    let scene = counter::scene(&ui, &mut text)?;
    let mut capture = Capture::new(&renderer.device, counter::WIDTH, counter::HEIGHT);
    capture.write_ppm(&mut renderer, &scene, &output.join("before.ppm"))?;
    let geometry = renderer.quads.clone();
    let masks = renderer.masks.clone();
    capture.write_ppm(&mut renderer, &scene, &output.join("repeat.ppm"))?;
    assert_eq!(
        fs::read(output.join("before.ppm"))?,
        fs::read(output.join("repeat.ppm"))?
    );
    assert_eq!(renderer.quads, geometry);
    assert_eq!(renderer.masks, masks);

    assert_eq!(ui.dispatch(Input::PointerDown { x: 65, y: 170 }), None);
    let id = ui
        .dispatch(Input::PointerUp { x: 65, y: 170 })
        .expect("counter activation");
    counter.activate(id, &mut ui);
    assert_eq!(counter.0, 1);
    assert!(ui.take_redraw());
    renderer.uploaded_viewport = None;
    let scene = counter::scene(&ui, &mut text)?;
    capture.write_ppm(&mut renderer, &scene, &output.join("after.ppm"))?;
    assert_eq!(renderer.quads, geometry);
    assert_eq!(renderer.masks, masks);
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
    drop((geometry, masks, capture, renderer));
    eprintln!("capture and scene renderer owners dropped");
    report_process_usage(cpu_ticks)?;
    Ok(())
}

#[test]
#[ignore = "explicit Vulkan gallery capture; set LUTARA_CAPTURE_DIR"]
fn gallery_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::var_os("LUTARA_CAPTURE_DIR").ok_or("set LUTARA_CAPTURE_DIR")?;
    let output = Path::new(&output);
    fs::create_dir_all(output)?;
    let cpu_ticks = process_cpu_ticks()?;
    let mut renderer = qualification_renderer()?;
    assert!(renderer.quads.is_none() && renderer.masks.is_none());
    let mut capture = Capture::new(&renderer.device, gallery::WIDTH, gallery::HEIGHT);
    let mut buffers = None;
    let prior = std::env::var_os("LUTARA_COMPARE_GALLERY_DIR").map(std::path::PathBuf::from);
    let mut ppm = Vec::new();
    gallery::capture(|name, scene, changed| {
        if changed {
            renderer.uploaded_viewport = None;
        }
        let filename = format!("{name}.ppm");
        if let Some(prior) = &prior
            && !name.starts_with("reflow-")
            && !name.starts_with("collection-")
            && !name.starts_with("text-ime-")
            && !name.starts_with("overlay-")
        {
            let path = prior.join(&filename);
            ppm.clear();
            capture
                .ppm(&mut renderer, scene, &path, || Ok(&mut ppm))
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            assert!(ppm == fs::read(&path)?, "Vulkan frame differs: {name}");
            eprintln!("verified {name} against retained PPM");
        } else {
            capture
                .write_ppm(&mut renderer, scene, &output.join(filename))
                .map_err(|error| std::io::Error::other(error.to_string()))?;
        }
        let current = (renderer.quads.clone(), renderer.masks.clone());
        if name == "light"
            || name == "visual-half"
            || (changed && (name.starts_with("input-") || name.starts_with("choice-")))
        {
            buffers = Some(current);
        } else {
            assert_eq!(buffers.as_ref(), Some(&current), "gallery buffer reuse");
        }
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
        if capture.size.width != width as u32 || capture.size.height != height as u32 {
            capture = Capture::new(&renderer.device, width as u32, height as u32);
        }
        if name == "shell-spin" {
            let bytes = renderer.update_colors(scene);
            assert!(bytes > 0 && bytes <= 8 * super::QUAD_BYTES);
        } else if changed {
            renderer.uploaded_viewport = None;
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
    let mut probe = Capture::new(&renderer.device, 3, 1);
    for red in [200, 40] {
        use crate::{Color, Rect, RgbaImage};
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
        renderer.uploaded_viewport = None;
        let path = output.parent().unwrap().join(format!("clip-{red}.ppm"));
        probe.write_ppm(&mut renderer, &scene, &path)?;
        let bytes = fs::read(path)?;
        let pixels = bytes.strip_prefix(b"P6\n3 1\n255\n").unwrap();
        let expected = [20, 40, 60, 10 + red / 2, 70, 40, 20, 40, 60];
        assert_eq!(pixels.len(), expected.len());
        assert!(pixels.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1));
    }
    drop((probe, buffers, capture, renderer));
    eprintln!("gallery capture and scene renderer owners dropped");
    report_process_usage(cpu_ticks)?;
    Ok(())
}

#[test]
#[ignore = "explicit Vulkan Arabic fallback capture; set LUTARA_CAPTURE_DIR and LUTARA_ARABIC_CPU_DIR"]
fn arabic_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::var_os("LUTARA_CAPTURE_DIR").ok_or("set LUTARA_CAPTURE_DIR")?;
    let output = Path::new(&output);
    fs::create_dir_all(output)?;
    let cpu_ticks = process_cpu_ticks()?;
    let mut renderer = qualification_renderer()?;
    let (mut text, font_bytes) = arabic::text_engine()?;
    let res = arabic::prepare_scenes(&mut text)?;
    let mut capture = Capture::new(&renderer.device, arabic::WIDTH, arabic::HEIGHT);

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
    renderer.uploaded_viewport = None;
    capture.write_ppm(&mut renderer, &res.dark, &dark_path)?;

    if let Some(cpu_dir) = std::env::var_os("LUTARA_ARABIC_CPU_DIR") {
        let cpu_dir = Path::new(&cpu_dir);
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
    report_process_usage(cpu_ticks)?;
    Ok(())
}

fn qualification_renderer() -> Result<SceneRenderer, Box<dyn std::error::Error>> {
    let instance = gpu_instance();
    let adapter = select_adapter(&instance, None)?;
    let info = adapter.get_info();
    eprintln!(
        "adapter identity vendor={:#06x} device={:#06x} type={:?}",
        info.vendor, info.device, info.device_type
    );
    assert_eq!(info.backend, w::Backend::Vulkan);
    match std::env::var("LUTARA_EXPECT_VULKAN_ADAPTER").as_deref() {
        Ok("intel-8086:3e91") => {
            assert_eq!((info.vendor, info.device), (0x8086, 0x3e91));
            assert_eq!(info.device_type, w::DeviceType::IntegratedGpu);
        }
        Ok("lavapipe") => {
            assert_eq!(info.device_type, w::DeviceType::Cpu);
            assert!(info.name.starts_with("llvmpipe"), "{info:?}");
        }
        Err(std::env::VarError::NotPresent) => {}
        other => panic!("unknown qualification adapter selection: {other:?}"),
    }
    Ok(SceneRenderer::new(
        &adapter,
        FORMAT,
        |message| eprintln!("{message}"),
        true,
    )?)
}

#[cfg(target_os = "linux")]
fn report_process_usage(cpu_ticks: u64) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!(
        "test_process cpu_ticks_delta={}",
        process_cpu_ticks()? - cpu_ticks
    );
    for line in fs::read_to_string("/proc/self/status")?.lines() {
        if line.starts_with("VmRSS:") || line.starts_with("VmHWM:") {
            eprintln!("test_process {line}");
        }
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn report_process_usage(_cpu_ticks: u64) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

#[cfg(target_os = "linux")]
fn process_cpu_ticks() -> Result<u64, Box<dyn std::error::Error>> {
    let stat = fs::read_to_string("/proc/self/stat")?;
    // Fields 14 and 15 are user and system ticks. The command field may contain spaces.
    let (_, fields) = stat.rsplit_once(')').ok_or("missing process command")?;
    let mut ticks = fields.split_whitespace().skip(11);
    let user: u64 = ticks.next().ok_or("missing user ticks")?.parse()?;
    let system: u64 = ticks.next().ok_or("missing system ticks")?.parse()?;
    Ok(user + system)
}

#[cfg(not(target_os = "linux"))]
fn process_cpu_ticks() -> Result<u64, Box<dyn std::error::Error>> {
    Ok(0)
}
