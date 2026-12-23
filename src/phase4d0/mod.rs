//! Phase 4D.0 — Unrestricted Customization: 10 genuinely distinct 1280×800 visual
//! identities built strictly through Lutara's public customization APIs (zero internal
//! crate calls, zero framework forks).
use std::time::Instant;

use crate::prelude::*;
use crate::{Avatar, Electric, Glow, Light, Mesh};

pub(super) const W: u32 = 1280;
pub(super) const H: u32 = 800;
pub(super) const FRAME: Rect = Rect::new(0, 0, W as i32, H as i32);

pub const IDENTITY_NAMES: [&str; 10] = [
    "01-flat-minimalist",
    "02-modern-productivity",
    "03-dense-professional",
    "04-classic-desktop",
    "05-windows-inspired",
    "06-macos-inspired",
    "07-luxury-metallic",
    "08-clear-optical-glass",
    "09-futuristic-expressive",
    "10-custom-synth-rack",
];

pub(super) struct Fonts {
    text: TextEngine,
    has_serif: bool,
    has_mono: bool,
    has_sans_bold: bool,
}

impl Fonts {
    fn load() -> Self {
        let base = include_bytes!(
            "../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        );
        let mut text = TextEngine::new(base, "IBM Plex Sans").unwrap();
        let mut has_serif = false;
        let mut has_mono = false;
        let mut has_sans_bold = false;

        for path in [
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf",
        ] {
            if let Ok(bytes) = std::fs::read(path)
                && text.load_font(&bytes).is_ok()
            {
                has_serif = true;
            }
        }
        for path in [
            "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Bold.ttf",
        ] {
            if let Ok(bytes) = std::fs::read(path)
                && text.load_font(&bytes).is_ok()
            {
                has_mono = true;
            }
        }
        for path in [
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        ] {
            if let Ok(bytes) = std::fs::read(path)
                && text.load_font(&bytes).is_ok()
            {
                has_sans_bold = true;
            }
        }
        Self {
            text,
            has_serif,
            has_mono,
            has_sans_bold,
        }
    }

    fn serif(&self, size: u8, color: Color) -> TextStyle {
        let s = TextStyle::new(size, color);
        if self.has_serif {
            s.family("Liberation Serif")
        } else {
            s
        }
    }

    fn mono(&self, size: u8, color: Color) -> TextStyle {
        let s = TextStyle::new(size, color);
        if self.has_mono {
            s.family("Liberation Mono")
        } else {
            s
        }
    }

    fn bold(&self, size: u8, color: Color) -> TextStyle {
        let s = TextStyle::new(size, color).bold();
        if self.has_sans_bold {
            s.family("Liberation Sans")
        } else {
            s
        }
    }
}

pub(super) fn build_icon_pack() -> IconRegistry {
    let mut reg = IconRegistry::new();
    // Custom SVG-path icons (original geometric paths, zero external icon crates)
    let _ = reg.insert_svg_path(
        "home",
        24.0,
        "M3 11L12 3l9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z",
    );
    let _ = reg.insert_svg_path(
        "inbox",
        24.0,
        "M3 13l3-8h12l3 8v6a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1zM3 13h5l2 3h4l2-3h5",
    );
    let _ = reg.insert_svg_path("bolt", 24.0, "M13 2L4 14h7l-1 8 10-12h-7z");
    let _ = reg.insert_svg_path("sliders", 24.0, "M4 6h16M4 12h16M4 18h16");
    let _ = reg.insert_svg_path("win_min", 24.0, "M5 13h14");
    let _ = reg.insert_svg_path("win_max", 24.0, "M5 5h14v14H5z");
    let _ = reg.insert_svg_path("win_close", 24.0, "M6 6l12 12M18 6L6 18");
    let _ = reg.insert_svg_path("sine", 24.0, "M2 12Q7 2 12 12T22 12");
    let _ = reg.insert_svg_path("saw", 24.0, "M3 17L12 6v11l9-11");
    let _ = reg.insert_svg_path("square", 24.0, "M3 16V7h9v9h9V7");
    let _ = reg.insert_svg_path("tri", 24.0, "M2 16L8 6l6 10 6-10 2 4");
    let _ = reg.insert_svg_path("diamond", 24.0, "M12 3l8 9-8 9-8-9z");
    let _ = reg.insert_svg_path("radar", 24.0, "M12 3a9 9 0 1 0 9 9M12 12l6-6");
    let _ = reg.insert_svg_path("arrow_ne", 24.0, "M7 17L17 7M9 7h8v8");
    let _ = reg.insert_svg_path(
        "compass",
        24.0,
        "M12 2a10 10 0 1 0 0 20 10 10 0 1 0 0-20M15 9l-2 6-6 2 2-6z",
    );
    let _ = reg.insert_svg_path(
        "shield",
        24.0,
        "M12 3l7 3v5c0 5-3.5 8.5-7 10-3.5-1.5-7-5-7-10V6z",
    );
    reg.insert(
        "crown",
        VectorIcon::new(24.0, 24.0)
            .move_to(3.0, 18.0)
            .line_to(5.0, 7.0)
            .line_to(10.0, 12.0)
            .line_to(12.0, 5.0)
            .line_to(14.0, 12.0)
            .line_to(19.0, 7.0)
            .line_to(21.0, 18.0)
            .close()
            .stroke_cap(1.8, LineCap::Round),
    );
    reg
}

pub(super) fn render_ui(fonts: &mut Fonts, bg: Color, view: Column) -> Scene {
    let mut ui = Ui::default();
    ui.set_measured_view(view, &mut fonts.text);
    let mut scene = Scene::default();
    scene.rect(FRAME, FRAME, bg);
    fonts.text.append_ui_sync(&mut scene, &mut ui).unwrap();
    scene
}

// =============================================================================
// 1. Flat Minimalist — Swiss Editorial / Zero Shadows / Sharp 0-2px Geometry
// =============================================================================

mod identities_a;
mod identities_b;
mod identities_c;
use identities_a::*;
use identities_b::*;
use identities_c::*;

fn build_identity(fonts: &mut Fonts, icons: &IconRegistry, index: usize) -> Scene {
    match index {
        0 => scene_01_flat_minimalist(fonts, icons),
        1 => scene_02_modern_productivity(fonts, icons),
        2 => scene_03_dense_professional(fonts, icons),
        3 => scene_04_classic_desktop(fonts, icons),
        4 => scene_05_windows_inspired(fonts, icons),
        5 => scene_06_macos_inspired(fonts, icons),
        6 => scene_07_luxury_metallic(fonts, icons),
        7 => scene_08_clear_optical_glass(fonts, icons),
        8 => scene_09_futuristic_expressive(fonts, icons),
        9 => scene_10_custom_synth_rack(fonts, icons),
        _ => unreachable!(),
    }
}

#[cfg(feature = "cpu-headless")]
#[test]
fn phase4d0_cpu_ten_identities_and_efficiency() {
    let mut fonts = Fonts::load();
    let icons = build_icon_pack();
    let dir = crate::capture_isolation::isolated_capture_dir("LUTARA_4D0_DIR", "cpu", "phase4d0")
        .unwrap();

    let mut cpu = CpuSurface::new(W, H).unwrap();
    for (idx, name) in IDENTITY_NAMES.iter().enumerate() {
        let t_prep = Instant::now();
        let scene = build_identity(&mut fonts, &icons, idx);
        let prep_us = t_prep.elapsed().as_micros();

        let t_first = Instant::now();
        cpu.render(&scene);
        let first_us = t_first.elapsed().as_micros();
        let mut ppm = Vec::new();
        cpu.write_ppm(&mut ppm).unwrap();

        let t_rep = Instant::now();
        cpu.render(&scene);
        let rep_us = t_rep.elapsed().as_micros();
        let mut ppm2 = Vec::new();
        cpu.write_ppm(&mut ppm2).unwrap();
        assert_eq!(ppm, ppm2, "{name} CPU output must be byte-deterministic");

        let scratch = cpu.blur_scratch_bytes();
        let (mask_entries, mask_bytes, _, _) = fonts.text.mask_stats();
        let (vec_entries, vec_bytes) = fonts.text.vector_icon_stats();
        assert!(mask_entries <= 512 && mask_bytes <= 256 * 1024);
        assert!(vec_entries <= 64 && vec_bytes <= 128 * 1024);
        // Ordinary flat/minimalist/dense scenes must allocate ZERO backdrop blur scratch.
        if matches!(idx, 0 | 1 | 2 | 3 | 6 | 8 | 9) {
            assert_eq!(scratch, 0, "{name} must keep zero backdrop blur scratch");
        }
        if let Some(d) = &dir {
            std::fs::write(d.join(format!("{name}.ppm")), &ppm).unwrap();
        }
        eprintln!(
            "cpu_4d0={name} prep_us={prep_us} first_us={first_us} repeat_us={rep_us} scratch={scratch} glyph_entries={mask_entries} glyph_bytes={mask_bytes} vec_entries={vec_entries} vec_bytes={vec_bytes}"
        );
    }
    if let Some(d) = &dir {
        crate::capture_isolation::write_capture_manifest(d).unwrap();
    }
}

#[cfg(all(
    feature = "desktop-gpu",
    any(target_os = "linux", target_os = "windows")
))]
#[test]
#[ignore = "requires an explicit Vulkan adapter via VK_DRIVER_FILES"]
fn phase4d0_gpu_ten_identities_and_efficiency() {
    let mut gpu = lutara_render_gpu::offscreen::OffscreenRenderer::qualification().unwrap();
    let slug = crate::capture_isolation::gpu_adapter_slug();
    let dir = crate::capture_isolation::isolated_capture_dir("LUTARA_4D0_DIR", &slug, "phase4d0")
        .unwrap();
    let scratch_dir = dir
        .clone()
        .unwrap_or_else(|| std::env::temp_dir().join("lutara_4d0_gpu"));
    std::fs::create_dir_all(&scratch_dir).unwrap();

    let mut cap = gpu.capture(W, H);
    let mut fonts = Fonts::load();
    let icons = build_icon_pack();

    for (idx, name) in IDENTITY_NAMES.iter().enumerate() {
        let t_prep = Instant::now();
        let scene = build_identity(&mut fonts, &icons, idx);
        let prep_us = t_prep.elapsed().as_micros();

        gpu.invalidate_scene();
        let mut first = Vec::new();
        let t0 = Instant::now();
        cap.write_ppm_vec(&mut gpu, &scene, &scratch_dir.join(name), &mut first)
            .unwrap();
        let first_us = t0.elapsed().as_micros();

        let mut second = Vec::new();
        let t1 = Instant::now();
        cap.write_ppm_vec(&mut gpu, &scene, &scratch_dir.join(name), &mut second)
            .unwrap();
        let rep_us = t1.elapsed().as_micros();
        assert_eq!(
            first, second,
            "{name} Vulkan output must be byte-deterministic"
        );

        let fx_bytes = gpu.fx_bytes().unwrap_or(0);
        // Ordinary non-backdrop identities must keep GPU backdrop pool at 0 bytes!
        if matches!(idx, 0 | 1 | 2 | 3 | 6 | 8 | 9) {
            assert_eq!(fx_bytes, 0, "{name} must not allocate GPU backdrop pool");
        }
        if let Some(d) = &dir {
            std::fs::write(d.join(format!("{name}.ppm")), &first).unwrap();
        }
        eprintln!(
            "gpu_4d0={name} prep_us={prep_us} first_us={first_us} repeat_us={rep_us} fx_bytes={fx_bytes}"
        );
    }
    if let Some(d) = &dir {
        crate::capture_isolation::write_capture_manifest(d).unwrap();
    }
}
