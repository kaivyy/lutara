//! Phase 4E-B+C Closure, Visual Craft & Phase 4E-D Professional Editor Toolkit
//! 18-scene native 1280x800 visual qualification fixtures (synthetic, deterministic).
use super::*;
use crate::editor::*;
use crate::plot::*;
use crate::visual::*;
use std::time::Instant;

pub(super) const W: u32 = 1280;
pub(super) const H: u32 = 800;
pub(super) const FRAME: Rect = Rect::new(0, 0, W as i32, H as i32);

pub const SCENE_NAMES: [&str; 18] = [
    "01-ordinary-light",
    "02-ordinary-dark",
    "03-compact-pro",
    "04-comfortable-modern",
    "05-material-components",
    "06-advanced-chart",
    "07-realtime-waveform",
    "08-interactive-heatmap",
    "09-vector-editor",
    "10-image-editor",
    "11-motion-timeline",
    "12-node-graph",
    "13-property-inspector",
    "14-scene-hierarchy",
    "15-viewport-3d",
    "16-docking-workspace",
    "17-external-interop",
    "18-custom-theme-material",
];

pub(super) const BLUE: Color = Color::rgb(78, 154, 241);
pub(super) const INDIGO: Color = Color::rgb(96, 114, 238);
pub(super) const TEAL: Color = Color::rgb(26, 184, 166);
pub(super) const MINT: Color = Color::rgb(72, 218, 168);
pub(super) const AMBER: Color = Color::rgb(245, 179, 66);
pub(super) const CORAL: Color = Color::rgb(235, 92, 96);
pub(super) const VIOLET: Color = Color::rgb(168, 118, 250);
pub(super) const GOLD: Color = Color::rgb(228, 179, 99);

pub(super) fn font() -> TextEngine {
    TextEngine::new(
        include_bytes!(
            "../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        ),
        "IBM Plex Sans",
    )
    .unwrap()
}

struct Studio<'a> {
    s: Scene,
    f: &'a mut TextEngine,
    t: Theme,
}

impl<'a> Studio<'a> {
    fn new(f: &'a mut TextEngine, t: Theme) -> Self {
        let mut s = Scene::default();
        s.rect(FRAME, FRAME, t.colors.background);
        Self { s, f, t }
    }

    fn text(&mut self, x: i32, y: i32, max_w: i32, size: u8, color: Color, txt: &str) {
        let _ = self.f.append_text(
            &mut self.s,
            txt,
            TextStyle::new(size, color),
            Rect::new(x, y, max_w.max(12), i32::from(size) + 10),
            FRAME,
        );
    }

    #[allow(clippy::too_many_arguments)] // Internal qualification text helper.
    fn text_clipped(
        &mut self,
        x: i32,
        y: i32,
        max_w: i32,
        size: u8,
        color: Color,
        txt: &str,
        clip: Rect,
    ) {
        let _ = self.f.append_text(
            &mut self.s,
            txt,
            TextStyle::new(size, color),
            Rect::new(x, y, max_w.max(12), i32::from(size) + 10),
            clip,
        );
    }

    fn text_centered(&mut self, rect: Rect, size: u8, color: Color, txt: &str, clip: Rect) {
        let style = TextStyle::new(size, color);
        let [l, t, r, b] = rect.edges();
        let w = r - l;
        let h = b - t;
        let (tw, _) = self.f.measure(txt, style, None);
        let tx = l + (w - tw).max(0) / 2;
        let ty = t + (h - (i32::from(size) + 8)) / 2;
        let _ = self.f.append_text(
            &mut self.s,
            txt,
            style,
            Rect::new(tx, ty, (tw + 4).max(12), i32::from(size) + 10),
            clip,
        );
    }

    fn panel(&mut self, b: Rect, radius: u8, fill: Color, border: Color, shadow: u8) {
        let [x, y, r, d] = b.edges();
        let w = (r - x).max(1);
        let h = (d - y).max(1);
        if shadow > 0 {
            let alpha = if self.t.colors.is_light() { 24 } else { 96 };
            self.s.shadow(
                Rect::new(x, y + 3, w, h),
                FRAME,
                radius,
                shadow,
                Color(0, 0, 0, alpha),
            );
        }
        self.s.rounded_rect(b, FRAME, radius, border);
        if w > 2 && h > 2 {
            self.s.rounded_rect(
                Rect::new(x + 1, y + 1, w - 2, h - 2),
                FRAME,
                radius.saturating_sub(1),
                fill,
            );
        }
    }

    /// Paint a top header band clipped to the exact inner rounded top corners of `pane`.
    fn panel_header(&mut self, pane: Rect, radius: u8, header_h: i32, fill: Color, clip: Rect) {
        let [l, top, r, _] = pane.edges();
        let inner_r = radius.saturating_sub(1);
        let band = Rect::new(l + 1, top + 1, (r - l - 2).max(1), header_h);
        if let Some(c) = band.intersect(clip) {
            let tall = Rect::new(
                l + 1,
                top + 1,
                (r - l - 2).max(1),
                header_h + i32::from(inner_r),
            );
            self.s.rounded_rect(tall, c, inner_r, fill);
        }
    }

    /// Paint a left vertical accent stripe clipped to the exact inner rounded left corners of `pane`.
    fn panel_left_stripe(
        &mut self,
        pane: Rect,
        radius: u8,
        stripe_w: i32,
        fill: Color,
        clip: Rect,
    ) {
        let [l, top, _, bot] = pane.edges();
        let inner_r = radius.saturating_sub(1);
        let band = Rect::new(l + 1, top + 1, stripe_w, (bot - top - 2).max(1));
        if let Some(c) = band.intersect(clip) {
            let wide = Rect::new(
                l + 1,
                top + 1,
                stripe_w + i32::from(inner_r),
                (bot - top - 2).max(1),
            );
            self.s.rounded_rect(wide, c, inner_r, fill);
        }
    }

    fn pill(&mut self, x: i32, y: i32, w: i32, h: i32, accent: Color, txt: &str) {
        let rect = Rect::new(x, y, w, h);
        self.s
            .rounded_rect(rect, FRAME, (h / 2).min(12) as u8, accent.opacity(32));
        self.s
            .rounded_rect(rect, FRAME, (h / 2).min(12) as u8, accent.opacity(60));
        self.s.rounded_rect(
            Rect::new(x + 1, y + 1, (w - 2).max(1), (h - 2).max(1)),
            FRAME,
            ((h / 2).min(12) as u8).saturating_sub(1),
            self.t.colors.surface.mix(accent, 34),
        );
        let bg = self.t.colors.surface.mix(accent, 34);
        let ink = if accent.contrast_ratio(bg) >= 4.5 {
            accent
        } else {
            self.t.colors.foreground
        };
        self.text_centered(rect, 12, ink, txt, rect);
    }

    fn header(&mut self, workspace: &str, title: &str, right_meta: &str, badge: (&str, Color)) {
        let c = self.t.colors;
        self.s
            .rect(Rect::new(0, 0, W as i32, 62), FRAME, c.surface_chrome());
        self.s
            .rect(Rect::new(0, 62, W as i32, 1), FRAME, c.border_subtle);
        // Brand emblem
        self.s
            .rounded_rect(Rect::new(24, 17, 28, 28), FRAME, 8, c.accent);
        self.s
            .rounded_rect(Rect::new(30, 23, 16, 16), FRAME, 4, c.on_accent.opacity(45));
        self.s
            .rounded_rect(Rect::new(34, 27, 8, 8), FRAME, 3, c.on_accent);
        self.text(62, 13, 520, 12, c.muted, workspace);
        self.text(62, 30, 680, 18, c.foreground, title);
        let (bw, _) = self.f.measure(badge.0, TextStyle::new(12, badge.1), None);
        let pw = bw + 22;
        self.pill(W as i32 - 24 - pw, 18, pw, 26, badge.1, badge.0);
        let (mw, _) = self
            .f
            .measure(right_meta, TextStyle::new(12, c.muted), None);
        self.text(W as i32 - 40 - pw - mw, 23, mw + 8, 12, c.muted, right_meta);
    }

    fn footer(&mut self, left: &str, right: &str) {
        let c = self.t.colors;
        self.s
            .rect(Rect::new(0, 766, W as i32, 34), FRAME, c.surface_chrome());
        self.s
            .rect(Rect::new(0, 766, W as i32, 1), FRAME, c.border_subtle);
        self.text(24, 774, 730, 12, c.muted, left);
        self.text(760, 774, 145, 12, c.muted, "Synthetic demo");
        let (rw, _) = self.f.measure(right, TextStyle::new(12, c.muted), None);
        self.text(W as i32 - 24 - rw, 774, rw + 8, 12, c.muted, right);
    }

    fn ui(&mut self, col: Column) {
        let mut ui = Ui::default();
        ui.set_measured_view(col, self.f);
        self.f.append_ui_sync(&mut self.s, &mut ui).unwrap();
    }

    fn ui_with_focus(&mut self, col: Column, focus_tabs: usize) {
        let mut ui = Ui::default();
        ui.set_measured_view(col, self.f);
        for _ in 0..focus_tabs {
            let _ = ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
        }
        self.f.append_ui_sync(&mut self.s, &mut ui).unwrap();
    }

    fn dot_grid(&mut self, area: Rect, step: i32, color: Color) {
        let [l, t, r, b] = area.edges();
        for y in (t + step / 2..b).step_by(step as usize) {
            for x in (l + step / 2..r).step_by(step as usize) {
                self.s.rect(Rect::new(x, y, 2, 2), area, color);
            }
        }
    }
}

pub(super) fn padded_col(id: &'static str, r: Rect, pad: i32, gap: i32, t: Theme) -> Column {
    let [l, top, right, bot] = r.edges();
    Column::new(
        id,
        Rect::new(
            l - pad,
            top - pad,
            (right - l) + 2 * pad,
            (bot - top) + 2 * pad,
        ),
    )
    .theme(t)
    .spacing(pad, gap)
}

pub(super) fn synthetic_artwork(w: u32, h: u32, variant: u8) -> RgbaImage {
    let mut px = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let fy = (y as f32 + 0.5) / h as f32;
        for x in 0..w {
            let fx = (x as f32 + 0.5) / w as f32;
            let dx = (fx - 0.50) * (w as f32 / h.max(1) as f32);
            let dy = fy - 0.45;
            let dist = (dx * dx + dy * dy).sqrt();
            let ring = ((dist * 18.0).sin() * 0.5 + 0.5).powf(2.0);
            let wave = (fx * 7.0 + fy * 4.0).sin() * 0.5 + 0.5;
            let (r, g, b) = match variant {
                0 => {
                    // Studio landscape & studio color card
                    let sky_r = 28.0 + fx * 62.0 + ring * 55.0;
                    let sky_g = 48.0 + (1.0 - fy) * 95.0 + wave * 42.0;
                    let sky_b = 98.0 + (1.0 - fy) * 128.0 + ring * 30.0;
                    let sun = (-((fx - 0.68).powi(2) + (fy - 0.30).powi(2)) * 26.0).exp();
                    let ridge = 0.58 + 0.08 * (fx * 9.0).sin() + 0.04 * (fx * 21.0).cos();
                    if fy > ridge {
                        let depth = ((fy - ridge) * 3.5).min(1.0);
                        (
                            (22.0 + depth * 18.0 + sun * 45.0).min(255.0),
                            (34.0 + depth * 28.0 + wave * 18.0).min(255.0),
                            (54.0 + depth * 36.0).min(255.0),
                        )
                    } else {
                        (
                            (sky_r + sun * 195.0).min(255.0),
                            (sky_g + sun * 135.0).min(255.0),
                            (sky_b + sun * 48.0).min(255.0),
                        )
                    }
                }
                _ => {
                    // External engine viewport render (metallic sphere + horizon grid)
                    // Analytic pixel footprints at the producer resolution. No extra render target.
                    let bg = if fy > 0.62 {
                        let z = (fy - 0.62) / 0.38;
                        let dx = 6. / (z + 0.14);
                        let gy = 1.4 / (z + 0.06);
                        let xw =
                            (dx / w as f32).hypot((fx - 0.5) * dx / ((z + 0.14) * 0.38 * h as f32));
                        let yw = gy / ((z + 0.06) * 0.38 * h as f32);
                        let coverage = |v: f32, width: f32| {
                            (1.05 - (v - v.round()).abs() / width).clamp(0., 1.)
                                * (1. - 2. * width).max(0.)
                        };
                        let line =
                            coverage((fx - 0.5) * dx, xw).max(coverage(gy, yw)) * (z * 5.).min(1.);
                        (18. + line * 42., 24. + line * 92., 36. + line * 140.)
                    } else {
                        (
                            14. + fy * 18. + ring * 10.,
                            19. + fy * 28. + wave * 14.,
                            31. + fy * 46. + ring * 20.,
                        )
                    };
                    let coverage = ((0.30 - dist) * h as f32 + 0.5).clamp(0., 1.);
                    if coverage > 0. {
                        let nz = (1.0 - (dist / 0.30).powi(2)).max(0.0).sqrt();
                        let nx = dx / 0.30;
                        let ny = dy / 0.30;
                        let ndotl = (nx * -0.45 + ny * -0.55 + nz * 0.70).max(0.0);
                        let spec = (nx * -0.35 + ny * -0.45 + nz * 0.82).max(0.0).powf(18.0);
                        let rim = (1.0 - nz).powf(2.4);
                        let blend = |base: f32, lit: f32| base + coverage * (lit.min(255.) - base);
                        (
                            blend(bg.0, 34. + ndotl * 112. + spec * 125. + rim * 56.),
                            blend(bg.1, 66. + ndotl * 148. + spec * 105. + rim * 95.),
                            blend(bg.2, 110. + ndotl * 140. + spec * 94. + rim * 126.),
                        )
                    } else {
                        bg
                    }
                }
            };
            let idx = ((y * w + x) * 4) as usize;
            px[idx] = r as u8;
            px[idx + 1] = g as u8;
            px[idx + 2] = b as u8;
            px[idx + 3] = 255;
        }
    }
    RgbaImage::new(w, h, &px).unwrap()
}

#[cfg(feature = "viewport-3d")]
pub(super) fn terrain_mesh(selected_tri: Option<usize>, wireframe: bool) -> viewport::Viewport {
    let mesh = viewport::Geometry::surface(36, 36, |i, j| {
        let u = i as f32 / 35.0 * 2.0 - 1.0;
        let v = j as f32 / 35.0 * 2.0 - 1.0;
        let r = (u * u + v * v).sqrt();
        let z =
            0.42 * (r * 3.8).cos() * (-r * 0.75).exp() + 0.16 * (u * 2.4).sin() * (v * 2.1).cos();
        let t = ((z + 0.35) / 0.85).clamp(0.0, 1.0);
        let color = Color::rgb(34, 86, 152)
            .mix(Color::rgb(42, 188, 174), (t * 255.0) as u8)
            .mix(Color::rgb(245, 196, 98), ((t * t) * 185.0) as u8);
        (z, color)
    })
    .unwrap();
    let mut vp = viewport::Viewport::new(mesh);
    vp.background = Color::rgb(19, 23, 30);
    vp.camera.yaw = 0.68;
    vp.camera.elevation = 0.56;
    vp.camera.distance = 3.25;
    vp.wireframe = wireframe;
    vp.wireframe_color = Color(220, 235, 255, 105);
    vp.selected_triangle = selected_tri;
    vp.selection_color = Color::rgb(255, 198, 64);
    vp
}

pub(super) const AURORA_WGSL: &str = r#"
@fragment fn custom_fs(v: CustomVertex) -> @location(0) vec4f {
    let alpha = lutara_rounded_alpha(v.uv, lutara.info.xy, lutara.info.z);
    if alpha <= 0.001 { discard; }
    let t = lutara.info.w;
    let p = v.uv;
    let wave1 = sin(p.x * 5.2 + p.y * 2.4 + t * 0.8) * 0.5 + 0.5;
    let wave2 = cos(p.x * 3.4 - p.y * 6.1 - t * 0.6) * 0.5 + 0.5;
    let sheen = pow(clamp(1.0 - abs(p.y - 0.32 - wave1 * 0.24) * 3.2, 0.0, 1.0), 2.4);
    let c0 = lutara.user[0].rgb;
    let c1 = lutara.user[1].rgb;
    let c2 = lutara.user[2].rgb;
    let base = mix(c0, c1, wave1 * 0.65 + p.x * 0.35);
    let col = mix(base, c2, sheen * 0.24 + wave2 * 0.06);
    let edge = 1.0 - smoothstep(0.0, 0.08, min(min(p.x, 1.0 - p.x), min(p.y, 1.0 - p.y)));
    let out_rgb = col + vec3f(0.06, 0.04, 0.02) * edge;
    return vec4f(out_rgb * alpha, alpha);
}
"#;

pub(super) const TOPO_WGSL: &str = r#"
@fragment fn custom_fs(v: CustomVertex) -> @location(0) vec4f {
    let alpha = lutara_rounded_alpha(v.uv, lutara.info.xy, lutara.info.z);
    if alpha <= 0.001 { discard; }
    let p = v.uv * vec2f(lutara.info.x / max(lutara.info.y, 1.0), 1.0);
    let field = sin(p.x * 4.5) * cos(p.y * 4.5) + 0.45 * sin((p.x + p.y) * 7.0);
    let ring = abs(fract(field * lutara.user[2].x) - 0.5);
    let contour = 1.0 - smoothstep(0.025, 0.075, ring);
    let bg = lutara.user[0].rgb;
    let line = lutara.user[1].rgb;
    let vignette = mix(0.13, 0.25, v.uv.x * 0.5 + (1.0 - v.uv.y) * 0.5);
    let col = mix(bg, line, contour * vignette);
    return vec4f(col * alpha, alpha);
}
"#;

pub fn build_scene(f: &mut TextEngine, idx: usize) -> Scene {
    match idx {
        0 => scene_01_ordinary_light(f),
        1 => scene_02_ordinary_dark(f),
        2 => scene_03_compact_pro(f),
        3 => scene_04_comfortable_modern(f),
        4 => scene_05_material_components(f),
        5 => scene_06_advanced_chart(f),
        6 => scene_07_realtime_waveform(f),
        7 => scene_08_interactive_heatmap(f),
        8 => scene_09_vector_editor(f),
        9 => scene_10_image_editor(f),
        10 => scene_11_motion_timeline(f),
        11 => scene_12_node_graph(f),
        12 => scene_13_property_inspector(f),
        13 => scene_14_scene_hierarchy(f),
        14 => scene_15_viewport_3d(f),
        15 => scene_16_docking_workspace(f),
        16 => scene_17_external_interop(f),
        17 => scene_18_custom_theme_material(f),
        _ => unreachable!(),
    }
}

mod scenes_a;
mod scenes_b;
mod scenes_c;
mod scenes_d;
use scenes_a::*;
use scenes_b::*;
use scenes_c::*;
use scenes_d::*;

#[cfg(feature = "cpu-headless")]
#[test]
fn phase4ed_cpu_qualification_and_captures() {
    let out = crate::capture_isolation::isolated_capture_dir("LUTARA_4ED_DIR", "cpu", "phase4ed")
        .unwrap();
    let mut f = font();
    let mut surface = CpuSurface::new(W, H).unwrap();
    let caps = CpuSurface::capabilities();
    assert!(!caps.supports_external_gpu_texture);
    assert_eq!(caps.native_color_space, ColorSpace::Srgb);

    let mut max_scratch = 0usize;
    let mut total_us = 0u128;
    for (idx, name) in SCENE_NAMES.iter().enumerate() {
        let start = Instant::now();
        let scene = build_scene(&mut f, idx);
        eprintln!("prepare={name} us={}", start.elapsed().as_micros());
        let t0 = Instant::now();
        surface.render(&scene);
        let dt = t0.elapsed().as_micros();
        total_us += dt;
        let scratch = surface.blur_scratch_bytes();
        assert!(
            scratch <= 4 * 1024 * 1024,
            "{name} exceeded 4 MiB CPU scratch"
        );
        max_scratch = max_scratch.max(scratch);
        let mut first = Vec::new();
        surface.write_ppm(&mut first).unwrap();
        // Repeat byte-determinism
        let repeat = Instant::now();
        surface.render(&scene);
        eprintln!("repeat={name} us={}", repeat.elapsed().as_micros());
        let mut second = Vec::new();
        surface.write_ppm(&mut second).unwrap();
        assert_eq!(
            first, second,
            "{name} CPU output must be byte-deterministic"
        );
        if let Some(dir) = &out {
            std::fs::write(dir.join(format!("{name}.ppm")), &first).unwrap();
        }
        eprintln!("cpu_4ed={name} render_us={dt} scratch={scratch}");
    }

    // Fractional HiDPI with physical glyph masks on the ordinary light scene
    for scale in [1.25_f32, 1.5_f32] {
        let pw = (W as f32 * scale).round() as u32;
        let ph = (H as f32 * scale).round() as u32;
        let mut hi = CpuSurface::new(pw, ph).unwrap();
        f.set_scale(scale);
        let sc = build_scene(&mut f, 0);
        hi.render_scaled(&sc, scale);
        let mut a = Vec::new();
        hi.write_ppm(&mut a).unwrap();
        hi.render_scaled(&sc, scale);
        let mut b = Vec::new();
        hi.write_ppm(&mut b).unwrap();
        if let Some(d) = &out {
            std::fs::write(d.join(format!("light-{scale}.ppm")), &a).unwrap();
        }
        assert_eq!(a, b, "HiDPI {scale}x must be byte-deterministic");
    }

    // Invalid WGSL custom shader renders deterministic CPU fallback cleanly
    let bad_spec = ShaderSpec::with_entry_point("this is not valid wgsl {{{", "custom_fs").unwrap();
    let bad_mat = CustomMaterial::new(bad_spec, Color::rgb(96, 64, 128));
    let mut bad_scene = Scene::default();
    bad_scene.rect(
        Rect::new(0, 0, 128, 128),
        Rect::new(0, 0, 128, 128),
        Color::rgb(16, 18, 22),
    );
    bad_scene.custom_material(
        Rect::new(0, 0, 128, 128),
        Rect::new(0, 0, 128, 128),
        8,
        bad_mat,
    );
    let mut small = CpuSurface::new(128, 128).unwrap();
    small.render(&bad_scene);
    let mut ppm = Vec::new();
    small.write_ppm(&mut ppm).unwrap();
    assert_eq!(
        &ppm[ppm.len() - 128 * 64 * 3 + 64 * 3..][..3],
        &[96, 64, 128]
    );

    eprintln!(
        "cpu_4ed_summary scenes={} total_us={} max_scratch={}",
        SCENE_NAMES.len(),
        total_us,
        max_scratch
    );
    if let Some(dir) = &out {
        crate::capture_isolation::write_capture_manifest(dir).unwrap();
    }
}

#[cfg(all(
    feature = "viewport-3d",
    any(target_os = "linux", target_os = "windows")
))]
#[test]
#[ignore = "requires Vulkan adapter (Intel UHD 630 or Lavapipe)"]
fn phase4ed_gpu_qualification_and_captures() {
    let slug = crate::capture_isolation::gpu_adapter_slug();
    let dir = crate::capture_isolation::isolated_capture_dir("LUTARA_4ED_DIR", &slug, "phase4ed")
        .unwrap();
    let mut gpu = lutara_render_gpu::offscreen::OffscreenRenderer::qualification().unwrap();
    let caps = gpu.capabilities();
    assert!(caps.supports_external_gpu_texture);
    assert!(caps.max_texture_dim >= 2048);

    // Register real zero-copy GPU external texture for Scene 17 (Surface ID #77)
    let ext_img = synthetic_artwork(512, 340, 1);
    gpu.register_zero_copy_demo_texture(
        77,
        1,
        512,
        340,
        lutara_core::internal::image_pixels(&ext_img),
    )
    .unwrap();

    let mut cap = gpu.capture(W, H);
    let mut f = font();
    let scratch_dir = dir
        .clone()
        .unwrap_or_else(|| std::env::temp_dir().join("lutara_4ed_gpu"));
    std::fs::create_dir_all(&scratch_dir).unwrap();

    for (idx, name) in SCENE_NAMES.iter().enumerate() {
        let start = Instant::now();
        let scene = build_scene(&mut f, idx);
        eprintln!("prepare={name} us={}", start.elapsed().as_micros());
        gpu.invalidate_scene();
        let mut first = Vec::new();
        let t0 = Instant::now();
        cap.write_ppm_vec(&mut gpu, &scene, &scratch_dir.join(name), &mut first)
            .unwrap();
        let dt = t0.elapsed().as_micros();
        let mut second = Vec::new();
        let repeat = Instant::now();
        cap.write_ppm_vec(&mut gpu, &scene, &scratch_dir.join(name), &mut second)
            .unwrap();
        eprintln!("repeat={name} us={}", repeat.elapsed().as_micros());
        assert_eq!(
            first, second,
            "{name} Vulkan output must be byte-deterministic"
        );
        if idx == 14 {
            assert_eq!(
                gpu.viewport_count(),
                2,
                "Scene 15 must mount 2 active 3D viewports"
            );
            let st = gpu.viewport_stats().unwrap();
            assert!(st.bytes < 40 * 1024 * 1024);
            eprintln!(
                "gpu_4ed_3d viewports={} logical_bytes={}",
                gpu.viewport_count(),
                st.bytes
            );
        }
        if idx == 17 {
            assert!(
                gpu.custom_pipeline_count() >= 2,
                "Scene 18 must compile both custom WGSL pipelines"
            );
        }
        if let Some(fx_bytes) = gpu.fx_bytes() {
            assert!(
                fx_bytes <= 16 * 1024 * 1024,
                "{name} exceeded 16 MiB GPU FX pool"
            );
        }
        if let Some(d) = &dir {
            std::fs::write(d.join(format!("{name}.ppm")), &first).unwrap();
        }
        eprintln!(
            "gpu_4ed={name} render_us={dt} fx_bytes={:?} custom_pipes={} viewports={}",
            gpu.fx_bytes(),
            gpu.custom_pipeline_count(),
            gpu.viewport_count()
        );
    }

    // Invalid WGSL custom shader must NOT crash Vulkan device — falls back cleanly!
    let bad_spec = ShaderSpec::with_entry_point("fn broken( { !!!", "custom_fs").unwrap();
    let bad_mat = CustomMaterial::new(bad_spec, Color::rgb(96, 64, 128));
    let mut bad_scene = Scene::default();
    bad_scene.rect(FRAME, FRAME, Color::rgb(16, 18, 22));
    bad_scene.custom_material(Rect::new(0, 0, 200, 200), FRAME, 8, bad_mat);
    let mut bad_out = Vec::new();
    gpu.invalidate_scene();
    cap.write_ppm_vec(
        &mut gpu,
        &bad_scene,
        &scratch_dir.join("bad_wgsl"),
        &mut bad_out,
    )
    .unwrap();
    let i = bad_out.len() - (W * H * 3) as usize + ((W * 100 + 100) * 3) as usize;
    assert_eq!(&bad_out[i..i + 3], &[96, 64, 128]);
    assert_eq!(gpu.viewport_count(), 0);
    eprintln!("gpu_4ed_invalid_wgsl_fallback=ok");

    // A stale producer revision must never mask a new application fallback.
    let mut small = gpu.capture(16, 16);
    let rect = Rect::new(0, 0, 16, 16);
    for (revision, rgb) in [(2, [100u8, 0, 0]), (3, [0, 100, 0])] {
        let mut scene = Scene::default();
        let image = RgbaImage::new(1, 1, &[rgb[0], rgb[1], rgb[2], 255]).unwrap();
        assert!(
            scene.external_surface(
                rect,
                rect,
                0,
                ExternalSurface::new(77, 1, 1)
                    .unwrap()
                    .revision(revision)
                    .fallback(image)
            )
        );
        gpu.invalidate_scene();
        let mut pixels = Vec::new();
        small
            .write_ppm_vec(
                &mut gpu,
                &scene,
                &scratch_dir.join("replacement"),
                &mut pixels,
            )
            .unwrap();
        assert_eq!(&pixels[pixels.len() - 384..][..3], &rgb);
    }
    // Two valid logical viewports exceed the physical allocation limit at 150%.
    let mut over = Scene::default();
    let tile = Rect::new(0, 0, 1100, 1100);
    for _ in 0..2 {
        over.viewport(tile, tile, terrain_mesh(None, true)).unwrap();
    }
    small.set_scale(1.5);
    gpu.invalidate_scene();
    let error = small
        .write_ppm_vec(
            &mut gpu,
            &over,
            &scratch_dir.join("budget"),
            &mut Vec::new(),
        )
        .unwrap_err();
    assert!(error.to_string().contains("40 MiB"), "{error}");
    assert_eq!(gpu.viewport_count(), 0);
    small.set_scale(1.0);

    // Force FIFO eviction with distinct, small programs. Return to the first one.
    for i in (0..17).chain([0]) {
        let spec = ShaderSpec::new(format!(
            "@fragment fn fs_main() -> @location(0) vec4f {{return vec4f({i}.0/255.,0.,0.,1.);}}"
        ))
        .unwrap();
        let mut scene = Scene::default();
        scene.custom_material(
            rect,
            rect,
            0,
            CustomMaterial::new(spec, Color::rgb(0, 255, 0)),
        );
        gpu.invalidate_scene();
        let mut pixels = Vec::new();
        small
            .write_ppm_vec(&mut gpu, &scene, &scratch_dir.join("eviction"), &mut pixels)
            .unwrap();
        assert_eq!(&pixels[pixels.len() - 384..][..3], &[i, 0, 0]);
        assert!(gpu.custom_pipeline_count() <= 16);
    }
    assert_eq!(gpu.custom_pipeline_count(), 16);
    if let Some(d) = &dir {
        for scale in [1.25_f32, 1.5] {
            f.set_scale(scale);
            let scene = build_scene(&mut f, 0);
            let mut hi = gpu.capture((W as f32 * scale) as u32, (H as f32 * scale) as u32);
            hi.set_scale(scale);
            gpu.invalidate_scene();
            hi.write_ppm(&mut gpu, &scene, &d.join(format!("light-{scale}.ppm")))
                .unwrap();
        }
        crate::capture_isolation::write_capture_manifest(d).unwrap();
    }
}

#[cfg(feature = "cpu-headless")]
#[test]
fn controlled_motion_reaches_idle() {
    let mut ui = Ui::default();
    let mut f = font();
    let mut cpu = CpuSurface::new(320, 112).unwrap();
    let view = |on| {
        Column::new("mode", Rect::new(0, 0, 320, 112))
            .switch(Switch::new("show", "Show grid", on))
            .slider(Slider::new(
                "scale",
                "Grid spacing",
                if on { 80 } else { 20 },
                0..=100,
                10,
            ))
    };
    ui.set_transitions(true);
    ui.set_view(view(false));
    ui.set_view(view(true));
    let motion_dir =
        crate::capture_isolation::isolated_capture_dir("LUTARA_4ED_DIR", "cpu", "phase4ed-motion")
            .unwrap();
    let start = Instant::now();
    let mut poses = 0;
    let mut previous = Vec::new();
    for tick in 0..=60 {
        if tick > 0 {
            ui.advance_motion(std::time::Duration::from_millis(16));
        }
        let mut scene = Scene::default();
        let bounds = Rect::new(0, 0, 320, 112);
        scene.rect(bounds, bounds, Theme::light().colors.background);
        f.append_ui_sync(&mut scene, &mut ui).unwrap();
        cpu.render(&scene);
        if previous != cpu.rgba() {
            poses += 1;
            previous.clear();
            previous.extend_from_slice(cpu.rgba());
        }
        if matches!(tick, 0 | 3 | 8 | 16 | 32)
            && let Some(d) = &motion_dir
        {
            cpu.write_ppm(
                std::fs::File::create(d.join(format!("motion-{}.ppm", tick * 16))).unwrap(),
            )
            .unwrap();
        }
        if ui.next_frame().is_none() {
            eprintln!(
                "settled_ms={} poses={poses} elapsed_us={}",
                tick * 16,
                start.elapsed().as_micros()
            );
            break;
        }
    }
    if let Some(d) = &motion_dir {
        crate::capture_isolation::write_capture_manifest(d).unwrap();
    }
    assert!(poses >= 3);
    assert!(ui.next_frame().is_none());
    ui.set_reduced_motion(true);
    ui.set_view(view(false));
    assert!(ui.next_frame().is_none());
}
