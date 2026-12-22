//! Phase 4E-B+C Closure, Visual Craft & Phase 4E-D Professional Editor Toolkit
//! 18-scene native 1280x800 visual qualification fixtures (synthetic, deterministic).
use super::*;
use crate::editor::*;
use crate::plot::*;
use crate::visual::*;
use std::time::Instant;

const W: u32 = 1280;
const H: u32 = 800;
const FRAME: Rect = Rect::new(0, 0, W as i32, H as i32);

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

const BLUE: Color = Color::rgb(78, 154, 241);
const INDIGO: Color = Color::rgb(96, 114, 238);
const TEAL: Color = Color::rgb(26, 184, 166);
const MINT: Color = Color::rgb(72, 218, 168);
const AMBER: Color = Color::rgb(245, 179, 66);
const CORAL: Color = Color::rgb(235, 92, 96);
const VIOLET: Color = Color::rgb(168, 118, 250);
const GOLD: Color = Color::rgb(228, 179, 99);

fn font() -> TextEngine {
    TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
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

fn padded_col(id: &'static str, r: Rect, pad: i32, gap: i32, t: Theme) -> Column {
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

fn synthetic_artwork(w: u32, h: u32, variant: u8) -> RgbaImage {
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
fn terrain_mesh(selected_tri: Option<usize>, wireframe: bool) -> viewport::Viewport {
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

const AURORA_WGSL: &str = r#"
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

const TOPO_WGSL: &str = r#"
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

fn scene_01_ordinary_light(f: &mut TextEngine) -> Scene {
    let t = Theme::light().comfortable();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Lutara Design System  /  Light",
        "Ordinary Controls & Form States",
        "Solid surfaces  ·  Light theme",
        ("Solid UI", c.accent),
    );

    // Segmented top tabs
    let tabs = Column::new("tabs_bar", Rect::new(28, 78, 560, 42))
        .theme(t)
        .spacing(0, 0)
        .row(
            Row::new("seg")
                .spacing(0, 6)
                .button(
                    Button::themed("t1", "Controls")
                        .icon(IconKind::Sliders)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("t2", "Forms")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("t3", "Feedback")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("t4", "Shortcuts")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact),
                ),
        );
    st.ui(tabs);

    // Left Card: Buttons, Badges, Switches
    let left_col = padded_col("left_card", Rect::new(28, 132, 392, 616), 16, 14, t).card(
        Card::new(
            "Action Hierarchy",
            Column::nested("actions")
                .spacing(16, 12)
                .label(Label::themed("h", "Actions & Variants").tone(LabelTone::Subheading))
                .label(
                    Label::themed("s", "Choose an action or change the defaults.")
                        .tone(LabelTone::Muted)
                        .wrap(),
                )
                .row(
                    Row::new("btn_row1")
                        .spacing(0, 10)
                        .button(Button::themed("save", "Save Project").icon(IconKind::Check))
                        .button(
                            Button::themed("export", "Export")
                                .variant(ButtonVariant::Secondary)
                                .icon(IconKind::Plus),
                        ),
                )
                .row(
                    Row::new("btn_row2")
                        .spacing(0, 10)
                        .button(Button::themed("out", "Outline").variant(ButtonVariant::Outline))
                        .button(Button::themed("gh", "Ghost").variant(ButtonVariant::Ghost))
                        .button(
                            Button::themed("del", "Delete")
                                .variant(ButtonVariant::Destructive)
                                .icon(IconKind::Close),
                        ),
                )
                .separator(Separator::new("sep1"))
                .row(
                    Row::new("badges")
                        .spacing(0, 8)
                        .badge(Badge::new("b1", "Synced").variant(BadgeVariant::Success))
                        .badge(Badge::new("b2", "Review").variant(BadgeVariant::Warning))
                        .badge(Badge::new("b3", "v0.1.0").variant(BadgeVariant::Accent)),
                )
                .switch(Switch::new("sw1", "Hardware accelerated text", true))
                .switch(Switch::new("sw2", "Snap guides on drag", true))
                .checkbox(Checkbox::new("cb1", "Preserve unsaved drafts", true))
                .checkbox(Checkbox::new("cb2", "Disabled setting", false).disabled(true)),
        )
        .elevation(6),
    );
    st.ui_with_focus(left_col, 1);

    // Middle Card: Form inputs with prefix/suffix/error, slider, radio
    let mid_col = padded_col("mid_card", Rect::new(440, 132, 404, 616), 16, 14, t).card(
        Card::new(
            "Recessed Inputs & Precision",
            Column::nested("forms")
                .spacing(16, 12)
                .label(Label::themed("h", "Inputs & Parameters").tone(LabelTone::Subheading))
                .text_input(
                    TextInput::new("proj", "Workspace Name", "Kaivy Studio Core")
                        .prefix("WS")
                        .suffix(".lt"),
                )
                .text_input(
                    TextInput::new("rate", "Frame Budget", "16.6")
                        .prefix("Max")
                        .suffix("ms")
                        .error("Exceeds 8.3 ms"),
                )
                .label(
                    Label::themed(
                        "err_hint",
                        "Validation: value exceeds 8.3 ms 120 Hz target.",
                    )
                    .tone(LabelTone::Caption),
                )
                .text_input(
                    TextInput::new("ro", "Build Target", "x86_64-unknown-linux-gnu")
                        .read_only(true),
                )
                .slider(Slider::new("gain", "Interface Density", 72, 0..=100, 2))
                .radio_group(
                    RadioGroup::new("render_mode", "Render Backend", Some("vk"))
                        .option(RadioOption::new("cpu", "CPU Headless (Deterministic)"))
                        .option(RadioOption::new("vk", "Vulkan")),
                ),
        )
        .elevation(6),
    );
    st.ui(mid_col);

    // Right Column: Loading, Empty, Error States
    let right_col = padded_col("right_col", Rect::new(864, 132, 388, 616), 16, 14, t)
        .card(
            Card::new(
                "Progress & Sync",
                Column::nested("load_card")
                    .spacing(16, 10)
                    .spinner(Spinner::new("spin", "Indexing sample rows"))
                    .progress_bar(ProgressBar::new("prog", "Asset Cache", 74))
                    .label(Label::themed("l2", "740 of 1,000 sample files").tone(LabelTone::Muted)),
            )
            .elevation(4),
        )
        .card(
            Card::new(
                "Empty State",
                Column::nested("empty_card")
                    .spacing(16, 8)
                    .icon(Icon::new("ic_e", "No active breakpoints", IconKind::Layers))
                    .label(
                        Label::themed(
                            "em_d",
                            "Click a timeline marker or press Ctrl+B to add one.",
                        )
                        .tone(LabelTone::Muted)
                        .wrap(),
                    )
                    .button(
                        Button::themed("add_bp", "Add Breakpoint")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Compact),
                    ),
            )
            .elevation(4),
        )
        .card(
            Card::new(
                "Error State",
                Column::nested("err_card")
                    .spacing(16, 8)
                    .badge(Badge::new("eb", "Connection Interrupted").variant(BadgeVariant::Danger))
                    .label(
                        Label::themed(
                            "er_d",
                            "External preview surface disconnected; deterministic fallback active.",
                        )
                        .tone(LabelTone::Muted)
                        .wrap(),
                    )
                    .button(
                        Button::themed("retry", "Reconnect")
                            .variant(ButtonVariant::Destructive)
                            .size(ButtonSize::Compact),
                    ),
            )
            .elevation(4),
        );
    st.ui(right_col);

    st.footer(
        "Lutara 0.1.0-dev.1  ·  Ordinary Light Profile  ·  Single-pass solid UI",
        "1280 × 800  ·  1.0×",
    );
    st.s
}

fn scene_02_ordinary_dark(f: &mut TextEngine) -> Scene {
    let t = Theme::dark();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Lutara Design System  /  Dark",
        "Stepped-Luminance Dark Interface",
        "Sample data  ·  No live telemetry",
        ("Dark Solid", c.accent),
    );

    // Toolbar strip
    let toolbar = Column::new("tb", Rect::new(28, 78, 1224, 42))
        .theme(t)
        .spacing(0, 0)
        .row(
            Row::new("tbr")
                .spacing(0, 8)
                .button(
                    Button::themed("new", "New File")
                        .icon(IconKind::Plus)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("open", "Open")
                        .variant(ButtonVariant::Secondary)
                        .icon(IconKind::Folder)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("find", "Search")
                        .variant(ButtonVariant::Outline)
                        .icon(IconKind::Search)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("layers", "Layers")
                        .variant(ButtonVariant::Ghost)
                        .icon(IconKind::Layers)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("reset", "Reset View")
                        .variant(ButtonVariant::Ghost)
                        .icon(IconKind::Reset)
                        .size(ButtonSize::Compact),
                ),
        );
    st.ui(toolbar);

    // Left Navigation Sidebar
    st.panel(
        Rect::new(28, 134, 244, 614),
        12,
        c.surface,
        c.border_subtle,
        8,
    );
    let nav = Column::new("nav", Rect::new(38, 146, 224, 590))
        .theme(t)
        .spacing(6, 6)
        .label(Label::themed("nh", "WORKSPACE").tone(LabelTone::Caption))
        .button(
            Button::themed("n1", "Overview")
                .icon(IconKind::Grid)
                .align(TextAlign::Start)
                .size(ButtonSize::Compact),
        )
        .button(
            Button::themed("n2", "Telemetry")
                .variant(ButtonVariant::Ghost)
                .icon(IconKind::Sliders)
                .align(TextAlign::Start)
                .size(ButtonSize::Compact),
        )
        .button(
            Button::themed("n3", "Node Graph")
                .variant(ButtonVariant::Ghost)
                .icon(IconKind::Nodes)
                .align(TextAlign::Start)
                .size(ButtonSize::Compact),
        )
        .button(
            Button::themed("n4", "3D Viewport")
                .variant(ButtonVariant::Ghost)
                .icon(IconKind::Cube)
                .align(TextAlign::Start)
                .size(ButtonSize::Compact),
        )
        .button(
            Button::themed("n5", "Scene Tree")
                .variant(ButtonVariant::Ghost)
                .icon(IconKind::Layers)
                .align(TextAlign::Start)
                .size(ButtonSize::Compact),
        )
        .separator(Separator::new("ns"))
        .label(Label::themed("nh2", "SYSTEM STATUS").tone(LabelTone::Caption))
        .badge(Badge::new("sb1", "GPU 1 Pipeline").variant(BadgeVariant::Success))
        .badge(Badge::new("sb2", "Idle 0 B/s").variant(BadgeVariant::Accent));
    st.ui(nav);

    // Main Metric Cards Row
    let metrics = [
        ("FRAME TIME", "0.42 ms", "P95 0.68 ms", MINT),
        ("GLYPH ATLAS", "84 / 512", "38 KiB / 256 KiB", BLUE),
        ("UPLOAD DELTA", "0 B", "Static reuse active", TEAL),
        ("EXTERNAL DEPS", "2 / 47 / 140", "Locked offline", AMBER),
    ];
    for (i, (k, val, sub, col)) in metrics.iter().enumerate() {
        let x = 292 + i as i32 * 244;
        st.panel(
            Rect::new(x, 134, 228, 118),
            12,
            c.surface,
            c.border_subtle,
            6,
        );
        st.s.rounded_rect(Rect::new(x + 16, 152, 4, 34), FRAME, 2, *col);
        st.text(x + 30, 150, 180, 11, c.muted, k);
        st.text(x + 30, 168, 180, 22, c.foreground, val);
        st.text(x + 16, 214, 196, 12, c.muted, sub);
    }

    // Central Dark Controls & Forms
    let center = padded_col("dark_center", Rect::new(292, 270, 472, 478), 18, 14, t).card(
        Card::new(
            "Engine Calibration",
            Column::nested("cal")
                .spacing(16, 12)
                .label(Label::themed("ch", "Runtime Configuration").tone(LabelTone::Subheading))
                .text_input(
                    TextInput::new("adapter", "Preferred Adapter", "Intel UHD Graphics 630")
                        .prefix("VK"),
                )
                .text_input(
                    TextInput::new("budget", "Intermediate FX Cap", "16")
                        .prefix("Pool")
                        .suffix("MiB"),
                )
                .slider(Slider::new("dpr", "Render Scale (%)", 125, 100..=200, 25))
                .switch(Switch::new("v1", "Coalesced event-driven redraws", true))
                .switch(Switch::new("v2", "Forbid unsafe code", true))
                .row(
                    Row::new("act")
                        .spacing(0, 10)
                        .button(Button::themed("apply", "Apply Changes").icon(IconKind::Check))
                        .button(Button::themed("revert", "Revert").variant(ButtonVariant::Outline)),
                ),
        )
        .elevation(8),
    );
    st.ui_with_focus(center, 1);

    // Right Diagnostics Card
    let diag = padded_col("dark_diag", Rect::new(784, 270, 468, 478), 18, 14, t)
        .card(
            Card::new(
                "Build & Qualification Health",
                Column::nested("dh")
                    .spacing(16, 12)
                    .label(Label::themed("t", "Sample workspace progress").tone(LabelTone::Subheading))
                    .progress_bar(ProgressBar::new("p1", "Source import", 100))
                    .progress_bar(ProgressBar::new("p2", "Asset indexing", 96))
                    .progress_bar(ProgressBar::new("p3", "Preview generation", 92))
                    .separator(Separator::new("dsep"))
                    .label(
                        Label::themed(
                            "note",
                            "Stepped surfaces (#111216 -> #1A1C22 -> #24272F) keep focus crisp without translucent washout.",
                        )
                        .tone(LabelTone::Muted)
                        .wrap(),
                    )
                    .row(
                        Row::new("dbtn")
                            .spacing(0, 8)
                            .badge(Badge::new("ok", "Imported").variant(BadgeVariant::Success))
                            .badge(Badge::new("safe", "Indexed").variant(BadgeVariant::Accent))
                            .badge(Badge::new("err", "Saved").variant(BadgeVariant::Success)),
                    ),
            )
            .elevation(8),
        );
    st.ui(diag);

    st.footer(
        "Lutara 0.1.0-dev.1  ·  Ordinary Dark Profile  ·  Stepped luminance layers",
        "1280 × 800  ·  1.0×",
    );
    st.s
}

fn scene_03_compact_pro(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Lutara Studio  /  Compact Pro",
        "High-Density Engineering Workbench",
        "Theme::studio()  ·  Left-aligned tree  ·  1px splitters",
        ("Studio Pro", c.accent),
    );

    // Compact action strip
    let bar = Column::new("pro_bar", Rect::new(16, 70, 1248, 34))
        .theme(t)
        .spacing(0, 0)
        .row(
            Row::new("pb")
                .spacing(0, 6)
                .button(
                    Button::themed("b1", "Build")
                        .icon(IconKind::Play)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("b2", "Trace")
                        .variant(ButtonVariant::Secondary)
                        .icon(IconKind::Spark)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("b3", "Inspect")
                        .variant(ButtonVariant::Outline)
                        .icon(IconKind::Search)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("b4", "Compare")
                        .variant(ButtonVariant::Ghost)
                        .icon(IconKind::Sliders)
                        .size(ButtonSize::Compact),
                )
                .badge(Badge::new("st", "60 Hz Target").variant(BadgeVariant::Success))
                .badge(Badge::new("mem", "Demo 24 MiB").variant(BadgeVariant::Accent)),
        );
    st.ui(bar);

    // Split workspace using real SplitPane + left-aligned tree_view!
    let tree_rows = [
        (1, 0, "workspace_root", Some(true)),
        (2, 1, "lutara-core", Some(true)),
        (3, 2, "scene.rs", None),
        (4, 2, "shader.rs", None),
        (5, 2, "viewport.rs", None),
        (6, 1, "lutara-ui", Some(true)),
        (7, 2, "workspace.rs", None),
        (8, 2, "plot.rs", None),
        (9, 1, "lutara-editor", Some(true)),
        (10, 2, "timeline.rs", None),
        (11, 2, "node_graph.rs", None),
        (12, 2, "inspector.rs", None),
        (13, 1, "lutara-render-gpu", Some(false)),
        (14, 1, "lutara-platform", Some(false)),
    ];
    let left_tree = Column::nested("explorer")
        .spacing(8, 6)
        .label(Label::themed("eh", "EXPLORER").tone(LabelTone::Caption))
        .scroll_area(workspace::tree_view(
            "pro_tree",
            580,
            tree_rows.len(),
            0,
            Some(10),
            |i| {
                let (key, level, label, expanded) = tree_rows[i];
                workspace::TreeRow {
                    key,
                    level,
                    label: label.into(),
                    expanded,
                }
            },
        ));

    // Right side: dense parameter workbench
    let right_bench = Column::nested("bench")
        .spacing(12, 10)
        .row(
            Row::new("bench_tabs")
                .spacing(0, 6)
                .button(Button::themed("bt1", "timeline.rs").size(ButtonSize::Compact))
                .button(
                    Button::themed("bt2", "node_graph.rs")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("bt3", "shader.rs")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact),
                ),
        )
        .separator(Separator::new("bsep"))
        .card(Card::new(
            "Virtualized Telemetry Slice",
            Column::nested("slice")
                .spacing(12, 8)
                .row(
                    Row::new("r1")
                        .spacing(0, 10)
                        .text_input(
                            TextInput::new("f1", "Tick Scale", "0.50")
                                .prefix("px/t")
                                .suffix("x"),
                        )
                        .text_input(
                            TextInput::new("f2", "Snap Grid", "16")
                                .prefix("Step")
                                .suffix("ms"),
                        ),
                )
                .row(
                    Row::new("r2")
                        .spacing(0, 10)
                        .text_input(TextInput::new("f3", "Target Rate", "60").prefix("FPS"))
                        .text_input(
                            TextInput::new("f4", "Pool Cap", "16")
                                .prefix("GPU")
                                .suffix("MiB"),
                        ),
                )
                .slider(Slider::new("zoom", "Timeline Zoom", 64, 10..=100, 2))
                .progress_bar(ProgressBar::new("cov", "Sample build progress", 96)),
        ))
        .card(Card::new(
            "Live Output Log",
            Column::nested("log")
                .spacing(12, 6)
                .label(
                    Label::themed(
                        "l1",
                        "[OK] 7 workspace crates verified acyclic — 0 external leaks",
                    )
                    .tone(LabelTone::Caption),
                )
                .label(
                    Label::themed(
                        "l2",
                        "[OK] 130,050-triangle chunked AABB picking accelerated",
                    )
                    .tone(LabelTone::Caption),
                )
                .label(
                    Label::themed(
                        "l3",
                        "[OK] RangeSummaryProvider 1M samples reduced in O(columns)",
                    )
                    .tone(LabelTone::Caption),
                ),
        ));

    let split_root = Column::new("split_root", Rect::new(16, 112, 1248, 644))
        .theme(t)
        .spacing(0, 0)
        .split_pane(SplitPane::new(
            "pro_split",
            644,
            272,
            200,
            left_tree,
            right_bench,
        ));
    st.ui(split_root);

    st.footer(
        "Studio Compact  ·  SplitPane 1px hairline + grip  ·  Left-aligned virtualized outline",
        "UTF-8  ·  LF  ·  Rust 2024",
    );
    st.s
}

fn scene_04_comfortable_modern(f: &mut TextEngine) -> Scene {
    let t = Theme::light().comfortable();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Lutara Productivity  /  Comfortable",
        "Calm Modern Workspace",
        "Generous spacing  ·  Clear visual rhythm",
        ("Comfortable", TEAL),
    );

    // Soft hero banner
    let hero_panel = Rect::new(40, 86, 1200, 142);
    st.panel(hero_panel, 16, c.surface, c.border_subtle, 8);
    st.panel_left_stripe(hero_panel, 16, 6, c.accent, FRAME);
    st.text(72, 106, 620, 24, c.foreground, "Welcome back, KaivyLabs");
    st.text(
        72,
        142,
        920,
        15,
        c.muted,
        "Native Rust workspace synced. Pick up a recent project or start from a template.",
    );
    let hero_btns = Column::new("hero_btns", Rect::new(72, 176, 420, 42))
        .theme(t)
        .spacing(0, 0)
        .row(
            Row::new("hb")
                .spacing(0, 12)
                .button(Button::themed("start", "New Document").icon(IconKind::Plus))
                .button(
                    Button::themed("open", "Browse Templates").variant(ButtonVariant::Secondary),
                ),
        );
    st.ui(hero_btns);
    st.pill(1042, 110, 172, 30, TEAL, "Workspace ready");
    st.text(1042, 152, 180, 13, c.muted, "7 workspace crates");
    st.text(1042, 174, 180, 13, c.muted, "Offline locked build");

    // 3 spacious modern cards
    let cards = [
        (
            "Design Tokens",
            "Customize palettes, typography scales, spacing rhythm, and radii globally or per subtree without forking.",
            "6 built-in presets",
            INDIGO,
        ),
        (
            "Native Performance",
            "Single-pass quad batching for ordinary UI, lazy effect allocation, and deterministic zero-upload idle frames.",
            "On demand",
            TEAL,
        ),
        (
            "Agent Inspectable",
            "Demand-driven semantic hierarchy, stable ElementId routing, and bounded drawing sub-targets built in.",
            "Tree-first API",
            AMBER,
        ),
    ];
    for (i, (title, body, chip, col)) in cards.iter().enumerate() {
        let x = 40 + i as i32 * 408;
        let card_col = padded_col("mcard", Rect::new(x, 252, 384, 248), 20, 0, t).card(
            Card::new(
                *title,
                Column::nested("mc_in")
                    .spacing(20, 12)
                    .label(Label::themed("t", *title).tone(LabelTone::Subheading))
                    .label(Label::themed("b", *body).tone(LabelTone::Muted).wrap())
                    .button(
                        Button::themed("act", "Explore")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Compact),
                    ),
            )
            .elevation(8),
        );
        st.ui(card_col);
        st.pill(x + 224, 268, 142, 24, *col, chip);
    }

    // Bottom interactive preferences strip
    let bottom = padded_col("comfort_prefs", Rect::new(40, 524, 1200, 218), 18, 0, t).card(
        Card::new(
            "Quick Preferences",
            Column::nested("qp")
                .spacing(22, 14)
                .label(Label::themed("qh", "Workspace Preferences").tone(LabelTone::Subheading))
                .row(
                    Row::new("qr")
                        .spacing(0, 24)
                        .column(
                            Column::nested("qc1")
                                .spacing(0, 10)
                                .switch(Switch::new("s1", "Automatic focus reveal on lists", true))
                                .switch(Switch::new(
                                    "s2",
                                    "Respect reduced-motion preference",
                                    true,
                                )),
                        )
                        .width(Width::Flex { min: 200, max: 600 })
                        .column(
                            Column::nested("qc2")
                                .spacing(0, 10)
                                .slider(Slider::new("sl", "Typography Scale (%)", 100, 85..=140, 5))
                                .progress_bar(ProgressBar::new("pb", "Storage Headroom", 65)),
                        )
                        .width(Width::Flex { min: 200, max: 600 }),
                ),
        )
        .elevation(6),
    );
    st.ui(bottom);

    st.footer(
        "Theme::light().comfortable()  ·  Balanced spacing for modern desktop applications",
        "1280 × 800  ·  1.0×",
    );
    st.s
}

fn scene_05_material_components(f: &mut TextEngine) -> Scene {
    let t = Theme::dark();
    let c = t.colors;
    let mut st = Studio::new(f, t);

    // Rich ambient multi-stop backdrop behind material cards so optical refraction & fluted glass shine!
    let bg_ramp = MultiGradient::new(
        Ramp::Vertical,
        &[
            (0, Color::rgb(13, 17, 29)),
            (38, Color::rgb(24, 34, 68)),
            (72, Color::rgb(46, 26, 74)),
            (100, Color::rgb(16, 44, 58)),
        ],
    )
    .unwrap();
    st.s.multi_gradient(FRAME, FRAME, 0, bg_ramp);
    // Soft ambient orbs underneath glass cards (wide bounds so falloff reaches 0 cleanly)
    st.s.accent(
        Rect::new(70, 120, 340, 340),
        FRAME,
        170,
        Light::spot(0.5, 0.5)
            .color(Color::rgb(68, 174, 255))
            .radius(92.0)
            .intensity(1.15),
    );
    st.s.accent(
        Rect::new(470, 140, 340, 340),
        FRAME,
        170,
        Light::spot(0.5, 0.5)
            .color(Color::rgb(232, 114, 245))
            .radius(94.0)
            .intensity(1.05),
    );
    st.s.accent(
        Rect::new(860, 125, 340, 340),
        FRAME,
        170,
        Light::spot(0.5, 0.5)
            .color(Color::rgb(64, 232, 186))
            .radius(92.0)
            .intensity(1.05),
    );
    // Geometric reference stripes behind glass panels so refraction & fluted ribbing are unmistakably visible!
    for i in 0..18 {
        let sx = 46 + i * 70;
        let col = if i % 2 == 0 {
            Color(255, 255, 255, 26)
        } else {
            Color(110, 190, 255, 22)
        };
        st.s.rounded_rect(Rect::new(sx, 116, 18, 320), FRAME, 9, col);
    }

    st.header(
        "Universal Material System  /  GPU + CPU Fallback",
        "Materials Across Cards, Buttons, Inputs & Surfaces",
        "Three backdrop samples  ·  16 MiB GPU pool",
        ("Universal FX", VIOLET),
    );

    // Row 1: 3 Optical Backdrop Cards (padded ancestor clip so elevation shadows never clip)
    let glass_card = padded_col("m_glass", Rect::new(36, 98, 384, 254), 28, 0, t).card(
        Card::new(
            "Liquid Glass",
            Column::nested("lg_in")
                .spacing(18, 10)
                .badge(Badge::new("bg1", "Refraction + Dispersion").variant(BadgeVariant::Accent))
                .label(Label::themed("t1", "Liquid Glass Surface").tone(LabelTone::Subheading))
                .label(
                    Label::themed(
                        "d1",
                        "A thin optical edge refracts the pattern behind this surface.",
                    )
                    .tone(LabelTone::Body)
                    .wrap(),
                )
                .row(
                    Row::new("r1")
                        .spacing(0, 10)
                        .button(Button::themed("b1", "Chrome").material(Material::liquid_metal()))
                        .button(
                            Button::themed("b2", "Plastic")
                                .variant(ButtonVariant::Secondary)
                                .material(Material::plastic(Color::rgb(56, 85, 142))),
                        ),
                ),
        )
        .liquid_glass(LiquidGlass::clear())
        .elevation(12),
    );
    st.ui(glass_card);

    let fluted_card = padded_col("m_fluted", Rect::new(448, 98, 384, 254), 28, 0, t).card(
        Card::new(
            "Fluted Glass",
            Column::nested("fg_in")
                .spacing(18, 10)
                .badge(Badge::new("bg2", "Ribbed Lens").variant(BadgeVariant::Success))
                .label(
                    Label::themed("t2", "Fluted Architectural Glass").tone(LabelTone::Subheading),
                )
                .label(
                    Label::themed(
                        "d2",
                        "Periodic vertical flutes refracting background stripes cleanly.",
                    )
                    .tone(LabelTone::Body)
                    .wrap(),
                )
                .row(
                    Row::new("r2")
                        .spacing(0, 10)
                        .button(Button::themed("b3", "Iridescent").material(Material::pearl()))
                        .button(Button::themed("b4", "Outline").variant(ButtonVariant::Outline)),
                ),
        )
        .fluted_glass(FlutedGlass::reeded())
        .elevation(12),
    );
    st.ui(fluted_card);

    let frost_card = padded_col("m_frost", Rect::new(860, 98, 384, 254), 28, 0, t).card(
        Card::new(
            "Frosted Blur",
            Column::nested("fb_in")
                .spacing(18, 10)
                .badge(Badge::new("bg3", "Backdrop Blur").variant(BadgeVariant::Warning))
                .label(Label::themed("t3", "Frosted Glass Panel").tone(LabelTone::Subheading))
                .label(
                    Label::themed(
                        "d3",
                        "Separable downsampled backdrop blur with crisp text contrast.",
                    )
                    .tone(LabelTone::Body)
                    .wrap(),
                )
                .text_input(TextInput::new("ti_m", "Material Tag", "frosted-v2").prefix("FX")),
        )
        .backdrop(BackdropBlur::new(18).tint(Color(20, 26, 38, 148)))
        .elevation(12),
    );
    st.ui(frost_card);

    // Row 2: Procedural Materials (LiquidMetal, Iridescent, Electric, Glow) — zero extra backdrop passes!
    let mat_cards: [(&str, &str, Accent, Color); 4] = [
        (
            "Liquid Metal",
            "Brushed tones with a soft directional reflection.",
            Material::titanium()
                .color(Color::rgb(60, 72, 92))
                .shadow_color(Color::rgb(14, 18, 26))
                .roughness(0.68)
                .into(),
            Color::rgb(205, 222, 245),
        ),
        (
            "Iridescent Foil",
            "A narrow spectral accent follows the card edge.",
            Material::pearl().border(1.8).into(),
            VIOLET,
        ),
        (
            "Electric Edge",
            "Seeded procedural arc border with bounded segment cost.",
            Electric::charged().into(),
            BLUE,
        ),
        (
            "Ambient Glow",
            "Soft radial edge halo for active focal states & highlights.",
            Glow::aura(BLUE)
                .color(MINT)
                .radius(10.0)
                .intensity(0.62)
                .into(),
            MINT,
        ),
    ];
    for (i, (title, desc, acc, col)) in mat_cards.into_iter().enumerate() {
        let x = 36 + i as i32 * 308;
        let pad = match i {
            2 => 64, // Electric Edge: unclip all 4 sides + branching forks
            3 => 32, // Ambient Glow: 28px outer halo reaches 0 cleanly inside 32px pad
            _ => 24, // Liquid Metal & Iridescent Foil: unclip elevation shadow
        };
        let card_col = padded_col("proc_m", Rect::new(x, 384, 288, 222), pad, 0, t).card(
            Card::new(
                title,
                Column::nested("pm_in")
                    .spacing(16, 10)
                    .label(Label::themed("t", title).tone(LabelTone::Subheading))
                    .label(Label::themed("d", desc).tone(LabelTone::Muted).wrap())
                    .button(
                        Button::themed("b", "Inspect")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Compact),
                    ),
            )
            .accent(acc)
            .elevation(8),
        );
        st.ui(card_col);
        st.s.rounded_rect(Rect::new(x + 16, 396, 36, 4), FRAME, 2, col);
    }

    // Bottom Universal Button Material Bar
    st.panel(
        Rect::new(36, 628, 1208, 114),
        14,
        c.surface.opacity(225),
        c.border_subtle,
        6,
    );
    st.text(
        56,
        642,
        420,
        13,
        c.muted,
        "COMPONENT-LEVEL MATERIAL ATTACHMENT (BUTTON::MATERIAL)",
    );
    let btn_bar = Column::new("mat_btns", Rect::new(56, 672, 1168, 52))
        .theme(t)
        .spacing(0, 0)
        .row(
            Row::new("mbr")
                .spacing(0, 14)
                .button(Button::themed("m1", "Solid Primary").icon(IconKind::Check))
                .button(
                    Button::themed("m2", "Liquid Metal")
                        .material(Material::liquid_metal())
                        .icon(IconKind::Spark),
                )
                .button(
                    Button::themed("m3", "Iridescent")
                        .material(Material::pearl())
                        .icon(IconKind::Spark),
                )
                .button(
                    Button::themed("m4", "Satin Plastic")
                        .material(Material::plastic(Color::rgb(144, 162, 238)))
                        .icon(IconKind::Layers),
                )
                .button(Button::themed("m5", "Outline Crisp").variant(ButtonVariant::Outline))
                .button(Button::themed("m6", "Destructive").variant(ButtonVariant::Destructive)),
        );
    st.ui(btn_bar);

    st.footer(
        "Universal Material Composition  ·  Optical and analytic surfaces",
        "GPU 16 MiB cap  ·  CPU fallback",
    );
    st.s
}

fn scene_06_advanced_chart(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Visualization  /  Telemetry Analytics",
        "Multi-Series Throughput, Region Selection & Sample Tooltip",
        "Synthetic data  ·  Cursor at 13:00",
        ("Chart Suite", BLUE),
    );

    // Legend & filter bar
    st.panel(
        Rect::new(28, 78, 1224, 48),
        10,
        c.surface,
        c.border_subtle,
        4,
    );
    let downstream: Vec<Point> = (0..=240)
        .map(|i| {
            let x = i as f64 * 0.1;
            let y = 58.0
                + 24.0 * ((x - 4.0) * 0.34).sin()
                + 11.0 * (x * 0.82).cos()
                + 16.0 * (-((x - 13.0) / 2.6).powi(2)).exp();
            [x, y.clamp(12.0, 114.0)]
        })
        .collect();
    let upstream: Vec<Point> = (0..=240)
        .map(|i| {
            let x = i as f64 * 0.1;
            let y = 34.0 + 16.0 * ((x - 1.5) * 0.31).sin() + 7.0 * (x * 0.95).sin();
            [x, y.clamp(8.0, 96.0)]
        })
        .collect();
    let d_pt = downstream[130];
    let u_pt = upstream[130];
    let peak = downstream
        .iter()
        .max_by(|a, b| a[1].total_cmp(&b[1]))
        .unwrap();
    let minute = (peak[0] * 60.).round() as i32;
    let legends = [
        ("Downstream (MB/s)", BLUE, &format!("{:.1}", d_pt[1])[..]),
        ("Upstream (MB/s)", TEAL, &format!("{:.1}", u_pt[1])[..]),
        ("Band (MB/s)", VIOLET, "±9.0"),
        ("SLA Threshold", AMBER, "92.0"),
    ];
    for (i, (name, col, val)) in legends.iter().enumerate() {
        let x = 48 + i as i32 * 252;
        st.s.rounded_rect(Rect::new(x, 96, 14, 12), FRAME, 4, *col);
        st.text(x + 22, 92, 160, 13, c.foreground, name);
        st.text(x + 178, 92, 64, 13, *col, val);
    }

    // Main plot card
    let plot_card = Rect::new(28, 140, 1224, 608);
    st.panel(plot_card, 12, c.surface, c.border_subtle, 8);
    let plot_rect = Rect::new(100, 174, 1116, 518);
    st.s.rounded_rect(plot_rect, FRAME, 8, c.surface_well());

    let chart = Chart::new(
        plot_rect,
        Axis::new(0.0, 24.0).unwrap(),
        Axis::new(0.0, 120.0).unwrap(),
    )
    .unwrap();
    chart
        .axes(
            &mut st.s,
            st.f,
            c.border_subtle,
            TextStyle::new(12, c.muted),
            |hor, v| {
                if hor {
                    format!(
                        "{:02}:{:02}",
                        (v * 60.).round() as i32 / 60,
                        (v * 60.).round() as i32 % 60
                    )
                } else {
                    format!("{:.0}", v)
                }
            },
        )
        .unwrap();

    // Shaded selection region (10:00..15:30)
    chart.region(&mut st.s, 10.0, 15.5, BLUE);

    // Grouped subtle background bars (hourly load)
    let mut bars = Vec::new();
    for h in 0..24 {
        let x0 = h as f64 + 0.18;
        let x1 = h as f64 + 0.82;
        let load = 22.0 + 18.0 * ((h as f64 * 0.42).sin().abs()) + (h as f64 * 0.9);
        bars.push((x0, x1, 0.0, load.min(48.0), BLUE.opacity(46)));
    }
    chart.bars_rounded(&mut st.s, &bars, 3);

    // Smooth dual curves + confidence envelope
    let band_triples: Vec<[f64; 3]> = downstream
        .iter()
        .map(|&[x, y]| [x, (y - 9.0).max(4.0), (y + 9.0).min(118.0)])
        .collect();

    {
        let mut cv = Canvas::new(&mut st.s, plot_rect, 1.0).unwrap();
        chart
            .band(&mut cv, &band_triples, VIOLET.opacity(40))
            .unwrap();
        chart
            .trace(
                &mut cv,
                &downstream[..],
                Trace {
                    width: 2.5,
                    ..Trace::line(BLUE)
                },
            )
            .unwrap();
        chart
            .trace(
                &mut cv,
                &upstream[..],
                Trace {
                    width: 2.2,
                    ..Trace::line(TEAL)
                },
            )
            .unwrap();
    }

    // Threshold + Annotation + Crosshair + Floating Tooltip
    chart
        .threshold_y(
            &mut st.s,
            st.f,
            92.0,
            "SLA Peak 92 MB/s",
            AMBER,
            c.surface_elevated,
        )
        .unwrap();
    chart
        .annotate_x(
            &mut st.s,
            st.f,
            peak[0],
            &format!(
                "Peak {:02}:{:02}  ·  {:.1}",
                minute / 60,
                minute % 60,
                peak[1]
            ),
            CORAL,
            c.surface_elevated,
        )
        .unwrap();

    let inspect_x = d_pt[0];
    eprintln!("peak={peak:?} cursor={d_pt:?} upstream={u_pt:?}");
    if let (Some(dp), Some(up)) = (chart.map(d_pt), chart.map(u_pt)) {
        View::new(plot_rect)
            .unwrap()
            .crosshair(&mut st.s, dp, c.foreground.opacity(80));
        // Point markers
        st.s.rounded_rect(
            Rect::new(dp[0].round() as i32 - 5, dp[1].round() as i32 - 5, 11, 11),
            plot_rect,
            5,
            BLUE,
        );
        st.s.rounded_rect(
            Rect::new(dp[0].round() as i32 - 2, dp[1].round() as i32 - 2, 5, 5),
            plot_rect,
            2,
            Color::rgb(255, 255, 255),
        );
        st.s.rounded_rect(
            Rect::new(up[0].round() as i32 - 4, up[1].round() as i32 - 4, 9, 9),
            plot_rect,
            4,
            TEAL,
        );
        chart
            .tooltip(
                &mut st.s,
                st.f,
                dp,
                &format!("Sample {:02}:00", inspect_x as i32),
                &[
                    ("Downstream", format!("{:.1} MB/s", d_pt[1]), BLUE),
                    ("Upstream", format!("{:.1} MB/s", u_pt[1]), TEAL),
                    ("Delta", format!("+{:.1} MB/s", d_pt[1] - u_pt[1]), VIOLET),
                ],
                t,
            )
            .unwrap();
    }

    st.footer(
        "Chart::axes · band · bars_rounded · region · threshold_y · annotate_x · tooltip",
        "241 samples per series",
    );
    st.s
}

fn scene_07_realtime_waveform(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Oscilloscope  /  Bounded Streaming FIFO",
        "Dual-Channel Real-Time Waveform Capture",
        "1 kHz · 1,000-sample ring · Rising-edge trigger",
        ("Sample FIFO", MINT),
    );

    // Measurement readout strip
    let mut ch1 = Stream::new(1000).unwrap();
    let mut ch2 = Stream::new(1000).unwrap();
    let batch1: Vec<Point> = (0..1000)
        .map(|i| {
            let x = i as f64 / 1000.0;
            let y = 1.18 * (x * std::f64::consts::TAU * 5.0).sin()
                + 0.14 * (x * std::f64::consts::TAU * 15.0).sin();
            [x, y]
        })
        .collect();
    let batch2: Vec<Point> = (0..1000)
        .map(|i| {
            let x = i as f64 / 1000.0;
            let env = 0.65 + 0.35 * (x * std::f64::consts::TAU * 1.5).cos();
            let y = 0.96 * env * (x * std::f64::consts::TAU * 5.0 - 0.60).sin();
            [x, y]
        })
        .collect();
    let span = |pts: &[Point]| {
        let (lo, hi) = pts
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p[1]), hi.max(p[1]))
            });
        format!("{:.2} V", hi - lo)
    };
    let readouts = [
        ("CH1 Vpp", &span(&batch1)[..], MINT),
        ("CH1 Freq", "5.00 Hz", MINT),
        ("CH2 Vpp", &span(&batch2)[..], AMBER),
        ("Carrier shift", "−34.4°", BLUE),
        ("Trigger", "RISING +0.65 V", CORAL),
        ("FIFO Depth", "1,000 / 1,000", TEAL),
    ];
    for (i, (k, v, col)) in readouts.iter().enumerate() {
        let x = 28 + i as i32 * 206;
        st.panel(Rect::new(x, 76, 194, 58), 8, c.surface, c.border_subtle, 4);
        st.text(x + 12, 84, 170, 11, c.muted, k);
        st.text(x + 12, 102, 170, 16, *col, v);
    }

    // Scope graticule
    let scope_panel = Rect::new(28, 148, 1224, 600);
    st.panel(scope_panel, 12, Color::rgb(13, 16, 22), c.border_subtle, 8);
    let plot_rect = Rect::new(96, 182, 1126, 514);
    st.s.rounded_rect(plot_rect, FRAME, 6, Color::rgb(10, 13, 18));

    let chart = Chart::new(
        plot_rect,
        Axis::new(0.0, 1.0).unwrap(),
        Axis::new(-1.6, 1.6).unwrap(),
    )
    .unwrap();
    chart
        .axes(
            &mut st.s,
            st.f,
            Color::rgb(29, 36, 48),
            TextStyle::new(12, c.muted),
            |hor, v| {
                if hor {
                    format!("{:.0} ms", v * 1000.0)
                } else {
                    format!("{:+.1} V", v)
                }
            },
        )
        .unwrap();

    ch1.append(&batch1);
    ch2.append(&batch2);

    {
        let mut cv = Canvas::new(&mut st.s, plot_rect, 1.0).unwrap();
        chart
            .trace(
                &mut cv,
                &ch1,
                Trace {
                    width: 6.0,
                    ..Trace::line(MINT.opacity(55))
                },
            )
            .unwrap();
        chart
            .trace(
                &mut cv,
                &ch1,
                Trace {
                    width: 2.2,
                    ..Trace::line(MINT)
                },
            )
            .unwrap();
        chart
            .trace(
                &mut cv,
                &ch2,
                Trace {
                    width: 5.0,
                    ..Trace::line(AMBER.opacity(50))
                },
            )
            .unwrap();
        chart
            .trace(
                &mut cv,
                &ch2,
                Trace {
                    width: 2.0,
                    ..Trace::line(AMBER)
                },
            )
            .unwrap();
    }

    chart
        .threshold_y(
            &mut st.s,
            st.f,
            0.65,
            "TRIG +0.65 V",
            CORAL,
            c.surface_elevated,
        )
        .unwrap();
    if let Some(trig_x) = ch1.rising_edge(0.65) {
        chart
            .annotate_x(
                &mut st.s,
                st.f,
                trig_x,
                &format!("Edge {:.0} ms", trig_x * 1000.0),
                MINT,
                c.surface_elevated,
            )
            .unwrap();
    }

    st.footer(
        "plot::Stream bounded FIFO  ·  Synthetic signals  ·  Event-driven dirty ticks",
        "2 channels × 1,000 pts  ·  1280 × 800",
    );
    st.s
}

fn scene_08_interactive_heatmap(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Calibration Map  /  2D Surface Matrix",
        "Interactive Thermal & Load Heatmap",
        "16 × 12 sample cells  ·  Selection F09:G10",
        ("Heatmap", AMBER),
    );

    let ramp_colors = [
        Color::rgb(19, 34, 68),
        Color::rgb(26, 108, 152),
        Color::rgb(42, 184, 154),
        Color::rgb(232, 198, 76),
        Color::rgb(236, 94, 68),
    ];
    let ramp = ColorMap {
        colors: &ramp_colors,
        domain: Axis::new(0.0, 1.0).unwrap(),
        discrete: false,
        missing: c.surface_well(),
    };

    // Left matrix panel
    st.panel(
        Rect::new(28, 82, 856, 666),
        12,
        c.surface,
        c.border_subtle,
        8,
    );
    let grid_rect = Rect::new(84, 134, 704, 576);
    let hm = Heatmap::new(grid_rect, 12, 16, [44, 48]).unwrap();

    // Column & Row labels
    for col in 0..16 {
        st.text_centered(
            Rect::new(84 + col * 44, 102, 44, 24),
            11,
            c.muted,
            &format!("{:02}", col + 1),
            FRAME,
        );
    }
    for row in 0..12 {
        let ch = (b'A' + row as u8) as char;
        st.text_centered(
            Rect::new(42, 134 + row * 48, 36, 48),
            12,
            c.muted,
            &format!("{ch}"),
            FRAME,
        );
    }

    let cell_val = |r: usize, col: usize| -> f64 {
        let dr = (r as f64 - 5.2) / 4.2;
        let dc = (col as f64 - 9.4) / 5.1;
        let peak = (-dr * dr - dc * dc).exp();
        (0.18 + 0.78 * peak + 0.06 * ((r + col) as f64 * 0.7).sin()).clamp(0.0, 1.0)
    };

    hm.cells(|r, col, rect| {
        let v = cell_val(r, col);
        let fill = ramp.color(v);
        let [lx, ly, rx, by] = rect.edges();
        let inset = Rect::new(lx + 2, ly + 2, (rx - lx - 4).max(1), (by - ly - 4).max(1));
        st.s.rounded_rect(inset, grid_rect, 5, fill);
        let txt_col = if fill.luminance() > 0.179 {
            Color::rgb(0, 0, 0)
        } else {
            Color::rgb(255, 255, 255)
        };
        st.text_centered(
            inset,
            11,
            txt_col,
            &format!("{:.0}", 20.0 + v * 85.0),
            inset,
        );
    })
    .unwrap();

    // Highlight selected region F09:G10 (rows 5..=6, cols 8..=9)
    let sel_rect = Rect::new(84 + 8 * 44, 134 + 5 * 48, 2 * 44, 2 * 48);
    View::new(grid_rect)
        .unwrap()
        .selection(&mut st.s, sel_rect, Color::rgb(255, 255, 255));
    // Active focus outline on F09
    let f09 = Rect::new(84 + 8 * 44 + 2, 134 + 5 * 48 + 2, 40, 44);
    st.s.rounded_rect(f09, grid_rect, 6, Color(255, 255, 255, 52));

    // Vertical colorbar
    let cb_x = 812;
    for i in 0..144 {
        let frac = 1.0 - i as f64 / 143.0;
        st.s.rect(Rect::new(cb_x, 134 + i * 4, 20, 4), FRAME, ramp.color(frac));
    }
    st.text_centered(
        Rect::new(cb_x - 16, 110, 52, 20),
        11,
        c.muted,
        "105°C",
        FRAME,
    );
    st.text_centered(
        Rect::new(cb_x - 16, 714, 52, 20),
        11,
        c.muted,
        "20°C",
        FRAME,
    );

    // Right Linked Inspector Card
    let temp = |r, c| 20. + 85. * cell_val(r, c);
    let row_mean = (0..16).map(|c| temp(5, c)).sum::<f64>() / 16.;
    let col_mean = (0..12).map(|r| temp(r, 8)).sum::<f64>() / 12.;
    eprintln!("F09={} row={row_mean} column={col_mean}", temp(5, 8));
    let insp = padded_col("hm_insp", Rect::new(904, 82, 348, 666), 16, 14, t)
        .card(
            Card::new(
                "Selection Inspector",
                Column::nested("hm_c")
                    .spacing(16, 10)
                    .badge(Badge::new("sel", "Region F09:G10 (4 cells)").variant(BadgeVariant::Warning))
                    .label(Label::themed("h1", "Active Cell: F09").tone(LabelTone::Subheading))
                    .label(Label::themed("v1", format!("Value: {:.1} °C",temp(5,8))).tone(LabelTone::Body))
                    .label(Label::themed("v2", format!("Row: {row_mean:.1} °C · Column: {col_mean:.1} °C")).tone(LabelTone::Muted))
                    .separator(Separator::new("s1"))
                    .text_input(TextInput::new("off", "Target Offset", "+1.50").prefix("Δ").suffix("°C"))
                    .slider(Slider::new("sm", "Smoothing Weight", 35, 0..=100, 5))
                    .row(
                        Row::new("acts")
                            .spacing(0, 8)
                            .button(Button::themed("apply", "Interpolate").icon(IconKind::Spark).size(ButtonSize::Compact))
                            .button(Button::themed("rst", "Reset").variant(ButtonVariant::Outline).icon(IconKind::Reset).size(ButtonSize::Compact)),
                    ),
            )
            .elevation(6),
        )
        .card(
            Card::new(
                "Linked Navigation",
                Column::nested("hm_l")
                    .spacing(16, 8)
                    .label(Label::themed("lt", "Inspecting the selection").tone(LabelTone::Subheading))
                    .label(
                        Label::themed(
                            "ld",
                            "F09 is the active sample. The outline marks a four-cell range. Statistics use the original samples.",
                        )
                        .tone(LabelTone::Muted)
                        .wrap(),
                    ),
            )
            .elevation(4),
        );
    st.ui(insp);

    st.footer(
        "visual::Heatmap · ColorRamp · Bounded visible cell enumeration",
        "192 mounted cells  ·  1280 × 800",
    );
    st.s
}

fn scene_09_vector_editor(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Vector Studio  /  Path & Transform Tools",
        "Cubic Bézier Editor, 8-Point Handles & Snap Guides",
        "Pen input ready  ·  GizmoState snap active",
        ("Vector Canvas", INDIGO),
    );

    // Left vertical tool rail
    st.panel(
        Rect::new(16, 76, 56, 676),
        10,
        c.surface,
        c.border_subtle,
        4,
    );
    let tools = [
        (IconKind::Move, true),
        (IconKind::Rotate, false),
        (IconKind::Scale, false),
        (IconKind::Nodes, false),
        (IconKind::Magnet, true),
        (IconKind::Layers, false),
        (IconKind::Grid, false),
    ];
    for (i, (ic, active)) in tools.into_iter().enumerate() {
        let ty = 90 + i as i32 * 48;
        let btn = Column::new("tool", Rect::new(24, ty, 40, 38))
            .theme(t)
            .spacing(0, 0)
            .button(
                Button::themed("tb", "")
                    .icon(ic)
                    .variant(if active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Compact),
            );
        st.ui(btn);
    }

    // Central Canvas
    let canvas_area = Rect::new(84, 76, 860, 676);
    st.panel(canvas_area, 12, Color::rgb(17, 20, 26), c.border_subtle, 6);
    st.dot_grid(canvas_area, 28, Color::rgb(35, 41, 54));

    // Alignment snap guides (magenta & cyan)
    let cx = 514;
    let cy = 408;
    st.s.rect(
        Rect::new(cx, 78, 1, 672),
        canvas_area,
        Color(240, 96, 186, 155),
    );
    st.s.rect(
        Rect::new(86, cy, 856, 1),
        canvas_area,
        Color(68, 210, 235, 145),
    );
    st.pill(
        cx + 8,
        92,
        118,
        22,
        Color::rgb(240, 96, 186),
        "Snap X · 514",
    );

    // Draw smooth Bézier airfoil / crest shape + handles + tangents
    let mut path = Path::new();
    path.move_to([260.0, 440.0])
        .cubic([310.0, 220.0], [540.0, 196.0], [720.0, 340.0])
        .cubic([786.0, 394.0], [740.0, 520.0], [560.0, 548.0])
        .cubic([410.0, 570.0], [238.0, 535.0], [260.0, 440.0])
        .close();
    let mut accent_curve = Path::new();
    accent_curve
        .move_to([296.0, 434.0])
        .cubic([410.0, 316.0], [566.0, 318.0], [684.0, 408.0]);

    {
        let mut cv = Canvas::new(&mut st.s, canvas_area, 1.0).unwrap();
        cv.draw(&path, Ink::Fill, BLUE.opacity(46)).unwrap();
        cv.draw(&path, Ink::Stroke(Stroke::new(3.0)), BLUE).unwrap();
        cv.draw(&accent_curve, Ink::Stroke(Stroke::new(2.2)), MINT)
            .unwrap();
        // Bézier control handle arms
        let mut arms = Path::new();
        arms.move_to([260.0, 440.0]).line_to([310.0, 220.0]);
        arms.move_to([720.0, 340.0]).line_to([540.0, 196.0]);
        cv.draw(&arms, Ink::Stroke(Stroke::new(1.4)), AMBER.opacity(210))
            .unwrap();
        // 8-point transform handles + rotation knob + pivot crosshair!
        let tf = Affine::default().translate(254.0, 228.0);
        let handles = Handles::new([492.0, 326.0], tf).unwrap();
        handles.draw(&mut cv, BLUE).unwrap();
    }

    // Bézier control dots
    for &[px, py] in &[[310.0_f64, 220.0], [540.0, 196.0]] {
        st.s.rounded_rect(
            Rect::new(px as i32 - 4, py as i32 - 4, 9, 9),
            canvas_area,
            4,
            AMBER,
        );
    }

    // Right Stroke & Transform Inspector
    let insp = Column::new("vec_insp", Rect::new(958, 76, 306, 676))
        .theme(t)
        .spacing(0, 12)
        .card(Card::new(
            "Transform",
            Column::nested("vt")
                .spacing(14, 10)
                .label(Label::themed("h", "Path: AeroCrest_01").tone(LabelTone::Subheading))
                .row(
                    Row::new("xy")
                        .spacing(0, 8)
                        .text_input(TextInput::new("x", "X", "254").prefix("X").suffix("px"))
                        .text_input(TextInput::new("y", "Y", "228").prefix("Y").suffix("px")),
                )
                .row(
                    Row::new("wh")
                        .spacing(0, 8)
                        .text_input(TextInput::new("w", "W", "492").prefix("W").suffix("px"))
                        .text_input(TextInput::new("h", "H", "326").prefix("H").suffix("px")),
                )
                .slider(Slider::new("rot", "Rotation (deg)", 0, -180..=180, 1))
                .switch(Switch::new("sn", "Magnetic Grid Snap (16px)", true)),
        ))
        .card(Card::new(
            "Stroke & Fill",
            Column::nested("vs")
                .spacing(14, 10)
                .slider(Slider::new("sw", "Stroke Width", 3, 1..=16, 1))
                .slider(Slider::new("op", "Fill Opacity (%)", 18, 0..=100, 2))
                .row(
                    Row::new("vb")
                        .spacing(0, 8)
                        .badge(Badge::new("n", "4 Anchors").variant(BadgeVariant::Accent))
                        .badge(Badge::new("m", "Closed Path").variant(BadgeVariant::Success)),
                ),
        ));
    st.ui(insp);

    st.footer(
        "visual::Canvas · Path::cubic_to · 8-point Handles + Rotate + Pivot · Snap Guides",
        "Zoom 100%  ·  Grid 28px",
    );
    st.s
}

fn scene_10_image_editor(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Raster Studio  /  Image Workspace",
        "Artboard, Layer Stack & Exposure Adjustments",
        "RgbaImage fitted cache  ·  Nearest vs Linear",
        ("Image Editor", TEAL),
    );

    // Left tool rail
    st.panel(
        Rect::new(16, 76, 56, 676),
        10,
        c.surface,
        c.border_subtle,
        4,
    );
    for (i, ic) in [
        IconKind::Move,
        IconKind::Grid,
        IconKind::Sliders,
        IconKind::Spark,
        IconKind::Layers,
        IconKind::Eye,
    ]
    .into_iter()
    .enumerate()
    {
        let btn = Column::new("itool", Rect::new(24, 90 + i as i32 * 48, 40, 38))
            .theme(t)
            .spacing(0, 0)
            .button(
                Button::themed("it", "")
                    .icon(ic)
                    .variant(if i == 2 {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Compact),
            );
        st.ui(btn);
    }

    // Center Artboard
    let board = Rect::new(84, 76, 828, 676);
    st.panel(board, 12, Color::rgb(14, 16, 21), c.border_subtle, 6);
    // Subtle checkerboard inside artboard frame
    let art = Rect::new(132, 114, 732, 476);
    st.panel(
        Rect::new(126, 108, 744, 488),
        10,
        Color::rgb(26, 30, 38),
        c.border,
        10,
    );
    for row in 0..30 {
        for col in 0..46 {
            let shade = if (row + col) % 2 == 0 { 36 } else { 46 };
            st.s.rect(
                Rect::new(132 + col * 16, 114 + row * 16, 16, 16),
                art,
                Color::rgb(shade, shade + 2, shade + 6),
            );
        }
    }

    // Fitted RGBA image via ImageSlot!
    let mut slot = ImageSlot::default();
    let src = synthetic_artwork(360, 234, 0);
    let fitted = slot
        .get(
            ImageRequest {
                asset: 1,
                revision: 1,
                crop: Rect::new(0, 0, 360, 234),
                size: [512, 332],
                fit: ImageFit::Contain,
                filter: Filter::Linear,
            },
            || Ok(src.clone()),
        )
        .unwrap()
        .clone();
    st.s.image(242, 186, art, &fitted).unwrap();

    // Bottom loupe comparison strip (Nearest vs Linear crop)
    st.panel(
        Rect::new(126, 612, 744, 122),
        10,
        c.surface,
        c.border_subtle,
        4,
    );
    let tiny = synthetic_artwork(24, 16, 0);
    let near_img = tiny
        .fitted(
            Rect::new(0, 0, 24, 16),
            [128, 84],
            ImageFit::Cover,
            Filter::Nearest,
        )
        .unwrap();
    let lin_img = tiny
        .fitted(
            Rect::new(0, 0, 24, 16),
            [128, 84],
            ImageFit::Cover,
            Filter::Linear,
        )
        .unwrap();
    st.s.image(144, 632, board, &near_img).unwrap();
    st.text(286, 636, 180, 13, c.foreground, "Nearest Sampling (8×)");
    st.text(286, 658, 190, 12, c.muted, "Crisp texel inspection");
    st.s.image(506, 632, board, &lin_img).unwrap();
    st.text(648, 636, 180, 13, c.foreground, "Linear Sampling (8×)");
    st.text(648, 658, 210, 12, c.muted, "Smooth viewport rescaling");

    // Right Panel: Adjustments + Layers
    let right = Column::new("img_right", Rect::new(924, 76, 340, 676))
        .theme(t)
        .spacing(0, 12)
        .card(Card::new(
            "Color Adjustments",
            Column::nested("adj")
                .spacing(14, 10)
                .label(Label::themed("h", "Tone & Exposure").tone(LabelTone::Subheading))
                .slider(Slider::new("exp", "Exposure (0.01 EV)", 35, -100..=100, 1))
                .slider(Slider::new("con", "Contrast", 12, -50..=50, 1))
                .slider(Slider::new("sat", "Saturation", 8, -50..=50, 1))
                .slider(Slider::new("hi", "Highlights", -14, -50..=50, 1)),
        ))
        .card(Card::new(
            "Layers",
            Column::nested("lyr")
                .spacing(14, 8)
                .row(
                    Row::new("lh")
                        .spacing(0, 8)
                        .label(Label::themed("t", "Layer Stack").tone(LabelTone::Subheading))
                        .badge(Badge::new("bm", "Normal · 100%").variant(BadgeVariant::Accent)),
                )
                .button(
                    Button::themed("l1", "Color Grade Curves")
                        .icon(IconKind::Eye)
                        .align(TextAlign::Start)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("l2", "Atmosphere Glow")
                        .variant(ButtonVariant::Secondary)
                        .icon(IconKind::Eye)
                        .align(TextAlign::Start)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("l3", "Horizon Plate (RGBA)")
                        .variant(ButtonVariant::Ghost)
                        .icon(IconKind::Lock)
                        .align(TextAlign::Start)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("l4", "Reference Mask")
                        .variant(ButtonVariant::Ghost)
                        .icon(IconKind::EyeOff)
                        .align(TextAlign::Start)
                        .size(ButtonSize::Compact),
                ),
        ));
    st.ui(right);

    st.footer(
        "RgbaImage::fitted · ImageSlot revision cache · ThumbnailCache bounded LRU",
        "sRGB 8-bit  ·  704 × 448 artboard",
    );
    st.s
}

fn scene_11_motion_timeline(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Motion Toolkit  /  Phase 4E-D Timeline",
        "Multitrack Timeline, Keyframes & Cubic Bézier Curve Editor",
        "64-bit integer tick precision  ·  Virtualized tracks",
        ("Timeline", AMBER),
    );

    // Transport bar
    st.panel(
        Rect::new(16, 72, 1248, 44),
        10,
        c.surface,
        c.border_subtle,
        4,
    );
    let transport = Column::new("trans", Rect::new(26, 78, 520, 34))
        .theme(t)
        .spacing(0, 0)
        .row(
            Row::new("tr")
                .spacing(0, 6)
                .button(
                    Button::themed("play", "Play")
                        .icon(IconKind::Play)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("pause", "Pause")
                        .variant(ButtonVariant::Secondary)
                        .icon(IconKind::Pause)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("snap", "Snap 50ms")
                        .variant(ButtonVariant::Outline)
                        .icon(IconKind::Magnet)
                        .size(ButtonSize::Compact),
                )
                .badge(Badge::new("fps", "60 fps").variant(BadgeVariant::Accent)),
        );
    st.ui(transport);
    let mut tl = TimelineState {
        first_tick: 0,
        pixels_per_tick: 0.098,
        snap_ticks: 50,
        row_height: 48,
        playhead: 4_240,
        ..Default::default()
    };
    tl.selected_clips.push(ClipId(2));

    st.pill(580, 81, 134, 26, BLUE, &format_timecode(tl.playhead, 1000));
    st.text(
        730,
        86,
        380,
        12,
        c.muted,
        "Loop 00:00.000 — 00:10.000   ·   Atomic Preview -> Commit",
    );

    // Top Split: Track Headers (left) + Multitrack Ruler/Clips/Keyframes (right)
    let hdr_rect = Rect::new(16, 124, 264, 342);
    let track_rect = Rect::new(282, 124, 982, 342);
    st.panel(hdr_rect, 10, c.surface, c.border_subtle, 4);
    st.panel(track_rect, 10, Color::rgb(17, 20, 27), c.border_subtle, 4);

    // Ruler strip at top of track area (follows exact inner r=9 rounded top corners)
    st.panel_header(track_rect, 10, 32, c.surface_chrome(), track_rect);
    st.s.rect(Rect::new(283, 157, 980, 1), track_rect, c.border_subtle);
    st.text(28, 133, 220, 12, c.muted, "TRACKS   /   06");

    let tracks = [
        ("Camera Rig", BLUE, false, false, false),
        ("Hero Transform", MINT, false, true, false),
        ("Opacity & Mask", VIOLET, false, false, false),
        ("Glass Refraction", TEAL, false, false, false),
        ("Audio Bed", AMBER, true, false, false),
        ("Markers & Cues", CORAL, false, false, true),
    ];
    let clips = [
        (0, 400, 4800, "Cam_Dolly_In", BLUE),
        (0, 5200, 9400, "Cam_Orbit_Hero", BLUE),
        (1, 1000, 6600, "Intro_Slide_Spring", MINT),
        (2, 1600, 7400, "Mask_Reveal_01", VIOLET),
        (3, 2400, 8800, "Refraction_Pulse", TEAL),
        (4, 200, 9600, "Synth_Pulse_48k.wav", AMBER),
        (5, 800, 9200, "Beat_Markers", CORAL),
    ];

    // Ruler ticks
    for sec in 0..=10 {
        let tick = sec * 1000;
        let x = tl.tick_to_x(track_rect, tick).round() as i32;
        if x >= 286 && x < 1254 {
            st.s.rect(Rect::new(x, 144, 1, 13), track_rect, c.border);
            st.s.rect(
                Rect::new(x, 158, 1, 306),
                track_rect,
                c.border_subtle.opacity(70),
            );
            st.text(x + 4, 130, 52, 11, c.muted, &format!("{sec:02}s"));
        }
    }

    // Track rows & headers
    for (i, (name, col, muted, solo, locked)) in tracks.iter().enumerate() {
        let ry = 160 + i as i32 * 48;
        let bg = if i % 2 == 0 {
            Color::rgb(20, 23, 30)
        } else {
            Color::rgb(17, 20, 26)
        };
        st.s.rect(Rect::new(283, ry, 980, 47), track_rect, bg);
        st.s.rect(
            Rect::new(283, ry + 47, 980, 1),
            track_rect,
            c.border_subtle.opacity(90),
        );
        // Left header row
        st.s.rect(Rect::new(17, ry, 262, 47), hdr_rect, c.surface);
        st.s.rect(
            Rect::new(17, ry + 47, 262, 1),
            hdr_rect,
            c.border_subtle.opacity(90),
        );
        st.s.rounded_rect(Rect::new(24, ry + 10, 4, 28), hdr_rect, 2, *col);
        st.text(36, ry + 14, 144, 13, c.foreground, name);
        // M / S / L compact indicators
        for (j, (lbl, active, ac)) in [
            ("M", *muted, CORAL),
            ("S", *solo, AMBER),
            ("L", *locked, BLUE),
        ]
        .into_iter()
        .enumerate()
        {
            let bx = 186 + j as i32 * 28;
            let fill = if active {
                ac.opacity(70)
            } else {
                c.surface_well()
            };
            let tc = if active { ac } else { c.muted };
            let btn = Rect::new(bx, ry + 13, 22, 22);
            st.s.rounded_rect(btn, hdr_rect, 5, fill);
            st.text_centered(btn, 11, tc, lbl, hdr_rect);
        }
    }

    // Clips & Keyframes
    for (idx, (tr, start, end, lbl, col)) in clips.iter().enumerate() {
        let ry = 160 + *tr as i32 * 48;
        let x0 = tl.tick_to_x(track_rect, *start).round() as i32;
        let x1 = tl.tick_to_x(track_rect, *end).round() as i32;
        let cw = (x1 - x0).max(16);
        let selected = tl.selected_clips.contains(&ClipId(idx as u64));
        let border = if selected {
            Color::rgb(255, 255, 255)
        } else {
            col.opacity(130)
        };
        let fill = c.surface_well().mix(*col, if selected { 65 } else { 38 });
        let clip_box = Rect::new(x0, ry + 7, cw, 34);
        st.s.rounded_rect(clip_box, track_rect, 7, border);
        st.s.rounded_rect(
            Rect::new(x0 + 1, ry + 8, (cw - 2).max(1), 32),
            track_rect,
            6,
            fill,
        );
        st.panel_header(clip_box, 7, 2, *col, track_rect);
        st.text_clipped(x0 + 10, ry + 11, cw - 16, 12, c.foreground, lbl, track_rect);
    }

    // Diamond keyframes on lower lane of tracks 0, 1, 2 (clear of clip labels)
    for &(tr, tick, sel) in &[
        (0, 1200_i64, false),
        (0, 4240, true),
        (0, 7600, false),
        (1, 1800, false),
        (1, 4240, true),
        (1, 6100, false),
        (2, 2400, false),
        (2, 5400, false),
    ] {
        let kx = tl.tick_to_x(track_rect, tick).round() as i32;
        let ky = 160 + tr * 48 + 33;
        let kc = if sel {
            AMBER
        } else {
            Color::rgb(240, 245, 255)
        };
        st.s.rounded_rect(Rect::new(kx - 4, ky - 4, 9, 9), track_rect, 2, kc);
    }

    // Vivid Playhead Needle + Scrubber Cap
    let px = tl.tick_to_x(track_rect, tl.playhead).round() as i32;
    st.s.rounded_rect(Rect::new(px - 7, 127, 15, 16), track_rect, 4, CORAL);
    st.s.rect(Rect::new(px, 143, 2, 322), track_rect, CORAL);

    // Bottom Panel: Cubic Bézier Graph / Curve Editor
    let curve_panel = Rect::new(16, 476, 1248, 280);
    st.panel(curve_panel, 10, c.surface, c.border_subtle, 6);
    st.text(
        32,
        488,
        360,
        13,
        c.foreground,
        "Curve Editor  ·  Hero Transform.PositionY (Cubic Bézier)",
    );
    st.pill(1088, 484, 158, 24, MINT, "Ease: Custom Bezier");

    let graph_rect = Rect::new(282, 518, 964, 224);
    st.s.rounded_rect(graph_rect, curve_panel, 8, Color::rgb(14, 17, 23));
    st.dot_grid(graph_rect, 24, Color::rgb(31, 37, 48));

    // Evaluate real editor::timeline::evaluate_curve!
    let k0 = KeyframeSpec {
        id: KeyframeId(1),
        track: TrackId(2),
        time: 0,
        value: 0.12,
        in_tangent: [0.0, 0.0],
        out_tangent: [0.28, 0.0],
        easing: CurveEasing::Bezier,
    };
    let k1 = KeyframeSpec {
        id: KeyframeId(2),
        track: TrackId(2),
        time: tl.playhead,
        value: 0.84,
        in_tangent: [-0.28, 0.0],
        out_tangent: [0.30, 0.14],
        easing: CurveEasing::Bezier,
    };
    let k2 = KeyframeSpec {
        id: KeyframeId(3),
        track: TrackId(2),
        time: 10_000,
        value: 0.34,
        in_tangent: [-0.30, 0.0],
        out_tangent: [0.0, 0.0],
        easing: CurveEasing::Bezier,
    };
    // Left curve parameter summary
    st.text(32, 526, 220, 12, c.muted, "SELECTED KEYFRAME");
    st.text(
        32,
        548,
        220,
        14,
        c.foreground,
        &format!("Time: {}", format_timecode(k1.time, 1000)),
    );
    st.text(32, 572, 220, 14, MINT, &format!("Value: {:.3}", k1.value));
    st.text(32, 598, 220, 12, c.muted, "In Tangent:  (-0.28, +0.00)");
    st.text(
        32,
        618,
        220,
        12,
        c.muted,
        &format!(
            "Out tangent: ({:+.2}, {:+.2})",
            k1.out_tangent[0], k1.out_tangent[1]
        ),
    );

    let mut curve_path = Path::new();
    for step in 0..=160 {
        let tick = step * 10_000 / 160;
        let val = if tick <= k1.time {
            let u = tick as f64 / k1.time.max(1) as f64;
            TimelineState::eval_curve(k0, k1, u)
        } else {
            let u = (tick - k1.time) as f64 / (k2.time - k1.time).max(1) as f64;
            TimelineState::eval_curve(k1, k2, u)
        };
        let gx = 282.0 + (tick as f64 / 10_000.0) * 964.0;
        let gy = 724.0 - val * 188.0;
        if step == 0 {
            curve_path.move_to([gx, gy]);
        } else {
            curve_path.line_to([gx, gy]);
        }
    }
    let kx1 = 282.0 + (k1.time as f64 / 10_000.0) * 964.0;
    let ky1 = 724.0 - k1.value * 188.0;
    let left = kx1 + k1.in_tangent[0] * (kx1 - 282.);
    let right = kx1 + k1.out_tangent[0] * (1246. - kx1);
    let top = ky1 - k1.out_tangent[1] * 188.;
    let mut tangents = Path::new();
    tangents
        .move_to([left, ky1])
        .line_to([kx1, ky1])
        .line_to([right, top]);
    {
        let mut cv = Canvas::new(&mut st.s, graph_rect, 1.0).unwrap();
        cv.draw(&curve_path, Ink::Stroke(Stroke::new(2.8)), MINT)
            .unwrap();
        cv.draw(&tangents, Ink::Stroke(Stroke::new(1.5)), AMBER)
            .unwrap();
    }
    st.s.rounded_rect(
        Rect::new(kx1 as i32 - 5, ky1 as i32 - 5, 11, 11),
        graph_rect,
        2,
        AMBER,
    );
    st.s.rounded_rect(
        Rect::new((left) as i32 - 4, ky1 as i32 - 4, 9, 9),
        graph_rect,
        4,
        AMBER,
    );
    st.s.rounded_rect(
        Rect::new((right) as i32 - 4, (top) as i32 - 4, 9, 9),
        graph_rect,
        4,
        AMBER,
    );
    st.s.rect(
        Rect::new(kx1.round() as i32, 518, 1, 224),
        graph_rect,
        CORAL.opacity(180),
    );

    st.footer(
        "lutara_editor::timeline  ·  TimelineState · evaluate_curve · Keyframes · Snap",
        "6 sample tracks  ·  1280 × 800",
    );
    st.s
}

fn scene_12_node_graph(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Node Graph Toolkit  /  Phase 4E-D Procedural Pipeline",
        "Typed Port Sockets, Group Frames, Marquee & Minimap",
        "Cycle-checked DAG  ·  Viewport culling  ·  Keyboard navigation",
        ("Node Graph", VIOLET),
    );

    let area = Rect::new(16, 74, 1248, 682);
    st.panel(area, 12, Color::rgb(15, 18, 24), c.border_subtle, 6);
    st.dot_grid(area, 26, Color::rgb(33, 39, 52));

    // Semantic Group Frame ("Color & Optics Pipeline")
    let group_rect = Rect::new(310, 112, 650, 520);
    st.s.rounded_rect(group_rect, area, 14, VIOLET.opacity(22));
    st.s.rounded_rect(
        Rect::new(311, 113, 648, 518),
        area,
        13,
        Color(32, 28, 48, 130),
    );
    st.panel_header(group_rect, 14, 30, VIOLET.opacity(34), area);
    st.text(
        326,
        120,
        320,
        12,
        VIOLET,
        "GROUP  ·  COLOR & OPTICS PIPELINE",
    );

    let mut ng_nodes = Vec::new();
    let nodes_spec = [
        (
            1,
            "Texture Input",
            44,
            210,
            210,
            132,
            TEAL,
            &[][..],
            &[
                ("RGBA", TEAL, PortShape::Circle),
                ("UV", BLUE, PortShape::Square),
            ][..],
            "studio_plate.rgba",
        ),
        (
            2,
            "Exposure & Levels",
            344,
            174,
            224,
            148,
            BLUE,
            &[
                ("Image", TEAL, PortShape::Circle),
                ("Mask", VIOLET, PortShape::Diamond),
            ][..],
            &[("Color", TEAL, PortShape::Circle)][..],
            "EV +0.35 · Gamma 1.08",
        ),
        (
            3,
            "Separable Blur",
            344,
            378,
            224,
            138,
            VIOLET,
            &[("Image", TEAL, PortShape::Circle)][..],
            &[("Blurred", VIOLET, PortShape::Circle)][..],
            "Radius 14px · 2-pass",
        ),
        (
            4,
            "Optical Composite",
            674,
            260,
            244,
            166,
            AMBER,
            &[
                ("Base", TEAL, PortShape::Circle),
                ("Backdrop", VIOLET, PortShape::Circle),
                ("Factor", AMBER, PortShape::Diamond),
            ][..],
            &[("Surface", MINT, PortShape::Circle)][..],
            "Refract 0.85 · Spec 0.72",
        ),
        (
            5,
            "Viewport Output",
            1004,
            294,
            220,
            126,
            MINT,
            &[("Surface", MINT, PortShape::Circle)][..],
            &[][..],
            "sRGB 1280 × 800",
        ),
    ];

    for &(id, title, x, y, w, h, col, ins, outs, summary) in &nodes_spec {
        let mut ports = Vec::new();
        for (pi, (pn, _, _)) in ins.iter().enumerate() {
            ports.push(PortSpec {
                id: PortId(pi as u64 + 1),
                label: (*pn).into(),
                dir: PortDir::Input,
                port_type: PortType::Image,
                value_hint: summary.into(),
            });
        }
        for (pi, (pn, _, _)) in outs.iter().enumerate() {
            ports.push(PortSpec {
                id: PortId(100 + pi as u64),
                label: (*pn).into(),
                dir: PortDir::Output,
                port_type: PortType::Image,
                value_hint: summary.into(),
            });
        }
        ng_nodes.push(NodeSpec {
            id: NodeId(id),
            title: title.into(),
            category: "FX".into(),
            accent: col,
            rect: Rect::new(x, y, w, h),
            ports,
            group: if (2..=4).contains(&id) {
                Some(GroupId(1))
            } else {
                None
            },
            collapsed: false,
        });
    }
    let ng = NodeGraphState::default();
    assert_eq!(ng.visible_nodes(area, &ng_nodes).len(), 5);

    // Smooth cubic Bézier wires
    let wires: [([f64; 2], [f64; 2], Color, bool); 5] = [
        ([254.0, 266.0], [344.0, 232.0], TEAL, false),
        ([254.0, 266.0], [344.0, 434.0], TEAL, false),
        ([568.0, 232.0], [674.0, 318.0], BLUE, true),
        ([568.0, 434.0], [674.0, 352.0], VIOLET, true),
        ([918.0, 318.0], [1004.0, 352.0], MINT, true),
    ];
    {
        let mut cv = Canvas::new(&mut st.s, area, 1.0).unwrap();
        for &(a, b, col, active) in &wires {
            let dx = ((b[0] - a[0]).abs() * 0.48).max(48.0);
            let mut p = Path::new();
            p.move_to(a).cubic([a[0] + dx, a[1]], [b[0] - dx, b[1]], b);
            if active {
                cv.draw(&p, Ink::Stroke(Stroke::new(4.0)), col.opacity(32))
                    .unwrap();
            }
            cv.draw(
                &p,
                Ink::Stroke(Stroke::new(if active { 2.2 } else { 1.65 })),
                col,
            )
            .unwrap();
        }
    }

    // Paint each node card + header + typed port shapes + parameter chip
    for &(id, title, x, y, w, h, col, ins, outs, summary) in &nodes_spec {
        let sel = id == 4;
        let b = Rect::new(x, y, w, h);
        let border = if sel { AMBER } else { c.border_subtle };
        st.panel(b, 10, Color::rgb(24, 28, 36), border, 10);
        // Header tint & top accent bar following exact inner r=9 top corners
        st.panel_header(b, 10, 32, col.opacity(36), area);
        st.panel_header(b, 10, 3, col, area);
        st.text(x + 12, y + 8, w - 24, 13, c.foreground, title);

        for (pi, (pn, pc, ps)) in ins.iter().enumerate() {
            let py = y + 54 + pi as i32 * 28;
            let rad = match ps {
                PortShape::Circle => 5,
                PortShape::Square => 1,
                PortShape::Diamond => 2,
            };
            st.s.rounded_rect(Rect::new(x - 5, py - 5, 11, 11), area, rad, *pc);
            st.text(x + 14, py - 8, 100, 12, c.muted, pn);
        }
        for (pi, (pn, pc, ps)) in outs.iter().enumerate() {
            let py = y + 54 + pi as i32 * 28;
            let rad = match ps {
                PortShape::Circle => 5,
                PortShape::Square => 1,
                PortShape::Diamond => 2,
            };
            st.s.rounded_rect(Rect::new(x + w - 6, py - 5, 11, 11), area, rad, *pc);
            let (pw, _) = st.f.measure(pn, TextStyle::new(12, c.muted), None);
            st.text(x + w - 14 - pw, py - 8, pw + 4, 12, c.muted, pn);
        }
        st.s.rounded_rect(
            Rect::new(x + 10, y + h - 30, w - 20, 22),
            area,
            5,
            c.surface_well(),
        );
        st.text(x + 18, y + h - 27, w - 34, 11, c.muted, summary);
    }

    // Translucent Marquee selection over nodes 2 & 3
    let marquee = Rect::new(326, 158, 260, 378);
    st.s.rounded_rect(marquee, area, 6, BLUE.opacity(18));
    st.s.rect(Rect::new(326, 158, 260, 1), area, BLUE.opacity(180));
    st.s.rect(Rect::new(326, 535, 260, 1), area, BLUE.opacity(180));
    st.s.rect(Rect::new(326, 158, 1, 378), area, BLUE.opacity(180));
    st.s.rect(Rect::new(585, 158, 1, 378), area, BLUE.opacity(180));

    // Bottom-right Minimap
    let mm = Rect::new(1042, 608, 206, 134);
    st.panel(mm, 10, Color::rgb(19, 22, 30), c.border, 8);
    st.text(1054, 616, 160, 11, c.muted, "MINIMAP  ·  100%");
    for &(_, _, x, y, w, h, col, _, _, _) in &nodes_spec {
        let mx = 1052 + (x * 184 / 1248);
        let my = 638 + ((y - 74) * 92 / 682);
        let mw = (w * 184 / 1248).max(12);
        let mh = (h * 92 / 682).max(10);
        st.s.rounded_rect(Rect::new(mx, my, mw, mh), mm, 2, col.opacity(190));
    }
    // Minimap viewport box
    st.s.rect(Rect::new(1054, 640, 146, 86), mm, Color(255, 255, 255, 18));

    st.footer(
        "lutara_editor::node_graph  ·  5 visible nodes · Cycle prevention · Typed port shapes",
        "DAG Valid  ·  1280 × 800",
    );
    st.s
}

fn scene_13_property_inspector(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Inspector Toolkit  /  Phase 4E-D Generic Properties",
        "Typed Property Inspector, Scrubbable Pills, Vec3, Color & Validation",
        "Schema-driven  ·  Mixed multi-select  ·  Reset dots",
        ("Inspector", BLUE),
    );

    // Left Context Summary
    st.panel(
        Rect::new(24, 78, 310, 672),
        12,
        c.surface,
        c.border_subtle,
        6,
    );
    st.text(42, 94, 260, 12, c.muted, "ACTIVE SELECTION (2 OBJECTS)");
    st.text(42, 118, 260, 18, c.foreground, "Hero_Rotor_Assembly");
    st.pill(42, 148, 122, 24, BLUE, "Mesh + Shader");
    st.pill(174, 148, 134, 24, AMBER, "3 Modified Fields");
    st.s.rect(Rect::new(42, 188, 274, 1), FRAME, c.border_subtle);
    let summary_rows = [
        ("Instance ID", "node::0x4A12"),
        ("Triangles", "130,050"),
        ("Material", "Optical_Metal_02"),
        ("History Depth", "14 transactions"),
        ("Validation", "1 warning active"),
    ];
    for (i, (k, v)) in summary_rows.iter().enumerate() {
        let y = 206 + i as i32 * 30;
        st.text(42, y, 120, 12, c.muted, k);
        st.text(168, y, 150, 12, c.foreground, v);
    }
    let actions = Column::new("insp_left_btn", Rect::new(42, 384, 274, 130))
        .theme(t)
        .spacing(0, 10)
        .button(
            Button::themed("rst_all", "Reset Modified Properties")
                .variant(ButtonVariant::Outline)
                .icon(IconKind::Reset)
                .size(ButtonSize::Compact),
        )
        .button(
            Button::themed("copy_p", "Copy Property Preset")
                .variant(ButtonVariant::Secondary)
                .icon(IconKind::Plus)
                .size(ButtonSize::Compact),
        )
        .badge(Badge::new("tx", "Undoable HistoryTransaction").variant(BadgeVariant::Success));
    st.ui(actions);

    // Main Multi-Column Generic Property Inspector Panel
    st.panel(
        Rect::new(352, 78, 904, 672),
        12,
        c.surface,
        c.border_subtle,
        8,
    );

    // Helper closure-style block for inspector sections
    let sections = [
        ("TRANSFORM", 94, true),
        ("MATERIAL & OPTICS", 312, true),
        ("DIAGNOSTICS & CONSTRAINTS", 548, true),
    ];
    for (sec, y, _) in sections {
        st.s.rounded_rect(Rect::new(368, y, 872, 28), FRAME, 6, c.surface_elevated);
        st.f.paint_icon(
            &mut st.s,
            Rect::new(376, y + 7, 14, 14),
            FRAME,
            IconKind::ChevronDown,
            c.accent,
        );
        st.text(396, y + 5, 360, 11, c.accent, sec);
    }

    // Section 1: Transform (Vec3 X/Y/Z colored chips + Rotation + Scale)
    let draw_vec3 =
        |st: &mut Studio<'_>, y: i32, lbl: &str, unit: &str, vals: [&str; 3], modified: bool| {
            if modified {
                st.s.rounded_rect(Rect::new(374, y + 12, 6, 6), FRAME, 3, BLUE);
            }
            st.text(390, y + 5, 170, 13, c.foreground, lbl);
            let axes = [
                ("X", CORAL, vals[0]),
                ("Y", MINT, vals[1]),
                ("Z", BLUE, vals[2]),
            ];
            for (i, (ax, col, v)) in axes.iter().enumerate() {
                let x = 584 + i as i32 * 214;
                st.s.rounded_rect(Rect::new(x, y, 200, 30), FRAME, 7, c.border_subtle);
                st.s.rounded_rect(Rect::new(x + 1, y + 1, 198, 28), FRAME, 6, c.surface_well());
                let chip = Rect::new(x + 1, y + 1, 24, 28);
                st.s.rounded_rect(chip, FRAME, 6, col.opacity(45));
                st.text_centered(chip, 12, *col, ax, chip);
                st.text(x + 34, y + 5, 120, 13, c.foreground, v);
                st.text(x + 168, y + 6, 26, 11, c.muted, unit);
            }
        };
    draw_vec3(
        &mut st,
        136,
        "Position",
        "m",
        ["+0.420", "+1.250", "-0.880"],
        true,
    );
    draw_vec3(&mut st, 178, "Rotation", "°", ["14.5", "68.0", "0.0"], true);
    draw_vec3(
        &mut st,
        220,
        "Scale",
        "",
        ["1.000", "1.000", "1.000"],
        false,
    );
    // Mixed-value multi-select row
    st.text(390, 268, 170, 13, c.foreground, "Pivot Mode");
    st.s.rounded_rect(Rect::new(584, 262, 260, 30), FRAME, 7, AMBER.opacity(120));
    st.s.rounded_rect(Rect::new(585, 263, 258, 28), FRAME, 6, c.surface_well());
    st.text(598, 269, 230, 12, AMBER, "— Mixed (2 values selected)");
    st.text(862, 269, 320, 12, c.muted, "Edit to apply unified value");

    // Section 2: Material & Optics (Color Swatch + Scrubbable Sliders + Enum)
    st.s.rounded_rect(Rect::new(374, 364, 6, 6), FRAME, 3, BLUE);
    st.text(390, 360, 170, 13, c.foreground, "Base Albedo");
    st.s.rounded_rect(Rect::new(584, 354, 48, 30), FRAME, 7, c.border);
    st.s.rounded_rect(Rect::new(586, 356, 44, 26), FRAME, 5, TEAL);
    st.s.rounded_rect(Rect::new(642, 354, 224, 30), FRAME, 7, c.border_subtle);
    st.s.rounded_rect(Rect::new(643, 355, 222, 28), FRAME, 6, c.surface_well());
    st.text(
        654,
        361,
        200,
        12,
        c.foreground,
        "#1AB8A6  ·  HSV 173° 86% 72%",
    );
    st.pill(880, 357, 138, 24, TEAL, "sRGB Linearized");

    // Scrubbable range rows
    let sliders = [
        ("Roughness", 0.24_f32, "0.24", BLUE),
        ("Metallic", 0.88_f32, "0.88", VIOLET),
        ("Refraction Index", 0.52_f32, "1.52 IOR", AMBER),
    ];
    for (i, (lbl, frac, val, col)) in sliders.iter().enumerate() {
        let y = 402 + i as i32 * 44;
        st.text(390, y + 6, 170, 13, c.foreground, lbl);
        let track = Rect::new(584, y + 2, 460, 26);
        st.s.rounded_rect(track, FRAME, 7, c.border_subtle);
        st.s.rounded_rect(Rect::new(585, y + 3, 458, 24), FRAME, 6, c.surface_well());
        let fw = ((458.0 * frac).round() as i32).max(8);
        st.s.rounded_rect(Rect::new(585, y + 3, fw, 24), FRAME, 6, col.opacity(72));
        st.s.rounded_rect(Rect::new(585 + fw - 3, y + 3, 3, 24), FRAME, 2, *col);
        st.text(598, y + 7, 160, 12, c.foreground, val);
        st.text(1062, y + 7, 140, 11, c.muted, "Drag or Shift-scrub");
    }

    // Section 3: Diagnostics (Validation Error + Read-Only field)
    st.text(390, 594, 170, 13, c.foreground, "Max Subdivision");
    st.s.rounded_rect(Rect::new(584, 588, 220, 30), FRAME, 7, CORAL);
    st.s.rounded_rect(Rect::new(585, 589, 218, 28), FRAME, 6, c.surface_well());
    st.text(598, 595, 160, 13, CORAL, "12  (max 8)");
    st.pill(816, 591, 250, 24, CORAL, "Above configured maximum");

    st.text(390, 642, 170, 13, c.muted, "Shader Content Hash");
    st.s.rounded_rect(Rect::new(584, 636, 420, 30), FRAME, 7, c.border_subtle);
    st.s.rounded_rect(Rect::new(585, 637, 418, 28), FRAME, 6, c.surface);
    st.text(598, 643, 320, 12, c.muted, "fnv1a64::9f81c20e74b5a31d");
    st.pill(1018, 639, 98, 24, c.muted, "Read-only");

    st.text(390, 692, 780, 12, c.muted, "Keyboard: Tab/Arrow navigates fields · Enter commits · Escape cancels draft · Ctrl+Z undoes transaction");

    st.footer(
        "lutara_editor::inspector  ·  PropertyInspector · Vec3 · Color · Mixed · Validation · Read-only",
        "1280 × 800  ·  1.0×",
    );
    st.s
}

fn scene_14_scene_hierarchy(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Scene Hierarchy  /  Phase 4E-D Layer & Outliner Tree",
        "Virtualized Tree, Indentation Guides, Eye/Lock & Drag-Drop",
        "Hierarchy example  ·  Multi-select",
        ("Outliner", MINT),
    );

    // Left Outliner Panel
    let tree_panel = Rect::new(24, 78, 520, 672);
    st.panel(tree_panel, 12, c.surface, c.border_subtle, 8);

    // Search + Filter row (with full height for label + recessed input)
    let search_ui = Column::new("hier_search", Rect::new(38, 86, 492, 68))
        .theme(t)
        .spacing(0, 0)
        .text_input(
            TextInput::new("q", "Filter Scene Hierarchy", "Hero")
                .prefix("Search")
                .suffix("12 / 1,024"),
        );
    st.ui(search_ui);

    // Column headers inside outliner
    st.s.rect(Rect::new(25, 162, 518, 26), tree_panel, c.surface_chrome());
    st.s.rect(Rect::new(25, 188, 518, 1), tree_panel, c.border_subtle);
    st.text(44, 166, 260, 11, c.muted, "NODE / LAYER");
    st.text(358, 166, 68, 11, c.muted, "TYPE");
    st.text_centered(Rect::new(446, 162, 24, 26), 11, c.muted, "VIS", tree_panel);
    st.text_centered(Rect::new(492, 162, 24, 26), 11, c.muted, "LCK", tree_panel);

    let rows = [
        (0, "Scene Root", "World", true, true, false, false, BLUE),
        (
            1,
            "Environment Rig",
            "Group",
            true,
            true,
            false,
            false,
            TEAL,
        ),
        (
            2,
            "Key Directional Light",
            "Light",
            false,
            true,
            false,
            false,
            AMBER,
        ),
        (
            2,
            "Studio HDRI Dome",
            "Sky",
            false,
            true,
            true,
            false,
            VIOLET,
        ),
        (
            1,
            "Main Camera (35mm)",
            "Camera",
            false,
            true,
            false,
            false,
            BLUE,
        ),
        (1, "Hero Assembly", "Group", true, true, false, true, MINT),
        (2, "Chassis Frame", "Mesh", false, true, false, true, MINT),
        (2, "Turbine Rotor", "Mesh", false, true, false, true, MINT),
        (
            2,
            "Optical Glass Canopy",
            "Shader",
            false,
            true,
            false,
            false,
            VIOLET,
        ),
        (
            2,
            "Telemetry Sensor",
            "Empty",
            false,
            false,
            false,
            false,
            CORAL,
        ),
        (
            1,
            "Reference Calibration Grid",
            "Guide",
            false,
            true,
            true,
            false,
            c.muted,
        ),
        (
            1,
            "Post-Process Volume",
            "FX",
            false,
            true,
            false,
            false,
            AMBER,
        ),
    ];

    for (i, &(depth, name, kind, has_kids, visible, locked, selected, col)) in
        rows.iter().enumerate()
    {
        let ry = 194 + i as i32 * 44;
        let row_rect = Rect::new(30, ry, 508, 38);
        if selected {
            st.s.rounded_rect(row_rect, tree_panel, 7, BLUE.opacity(38));
            st.s.rounded_rect(Rect::new(30, ry + 5, 3, 28), tree_panel, 2, BLUE);
        } else if i % 2 == 1 {
            st.s.rounded_rect(row_rect, tree_panel, 6, c.surface_well().opacity(140));
        }

        // Indentation guides
        for d in 0..depth {
            let gx = 46 + d * 18;
            st.s.rect(Rect::new(gx, ry, 1, 44), tree_panel, c.border_subtle);
        }
        let ix = 42 + depth * 18;
        if has_kids {
            st.f.paint_icon(
                &mut st.s,
                Rect::new(ix - 2, ry + 12, 14, 14),
                tree_panel,
                IconKind::ChevronDown,
                c.muted,
            );
        }
        st.s.rounded_rect(Rect::new(ix + 16, ry + 14, 10, 10), tree_panel, 3, col);
        let name_col = if visible { c.foreground } else { c.muted };
        st.text(ix + 34, ry + 9, 250 - depth * 18, 13, name_col, name);
        st.text(358, ry + 10, 74, 11, col, kind);

        // Crisp vector Visibility & Lock icons
        let vis_btn = Rect::new(446, ry + 9, 24, 20);
        st.s.rounded_rect(
            vis_btn,
            tree_panel,
            5,
            if visible {
                MINT.opacity(42)
            } else {
                c.surface_well()
            },
        );
        st.f.paint_icon(
            &mut st.s,
            Rect::new(451, ry + 12, 14, 14),
            tree_panel,
            if visible {
                IconKind::Eye
            } else {
                IconKind::EyeOff
            },
            if visible { MINT } else { c.muted.opacity(150) },
        );
        let lck_btn = Rect::new(492, ry + 9, 24, 20);
        st.s.rounded_rect(
            lck_btn,
            tree_panel,
            5,
            if locked {
                AMBER.opacity(52)
            } else {
                c.surface_well()
            },
        );
        st.f.paint_icon(
            &mut st.s,
            Rect::new(497, ry + 12, 14, 14),
            tree_panel,
            if locked {
                IconKind::Lock
            } else {
                IconKind::Unlock
            },
            if locked { AMBER } else { c.muted.opacity(110) },
        );
    }

    // Crisp Drag-Drop Reparenting Insertion Indicator Line between row 6 & 7
    let drop_y = 194 + 7 * 44 - 3;
    st.s.rect(Rect::new(82, drop_y, 444, 2), tree_panel, AMBER);
    st.s.rounded_rect(Rect::new(76, drop_y - 3, 8, 8), tree_panel, 4, AMBER);
    st.pill(
        284,
        drop_y - 12,
        236,
        22,
        AMBER,
        "Drop Inside: Hero Assembly",
    );

    // Right Detail & Tree Contract Card
    let detail = padded_col("hier_detail", Rect::new(564, 78, 692, 672), 16, 14, t)
        .card(
            Card::new(
                "Multi-Selection Summary",
                Column::nested("ms")
                    .spacing(18, 12)
                    .row(
                        Row::new("msr")
                            .spacing(0, 8)
                            .badge(Badge::new("m1", "3 Nodes Selected").variant(BadgeVariant::Accent))
                            .badge(Badge::new("m2", "Drop preview").variant(BadgeVariant::Success)),
                    )
                    .label(Label::themed("t", "Hero Assembly + 2 Mesh Children").tone(LabelTone::Subheading))
                    .label(
                        Label::themed(
                            "d",
                            "SceneHierarchy maintains a flat visible-row projection so only visible rows need to be drawn.",
                        )
                        .tone(LabelTone::Muted)
                        .wrap(),
                    )
                    .row(
                        Row::new("mact")
                            .spacing(0, 10)
                            .button(Button::themed("grp", "Group Selected").icon(IconKind::Folder).size(ButtonSize::Compact))
                            .button(Button::themed("iso", "Isolate Visibility").variant(ButtonVariant::Secondary).icon(IconKind::Eye).size(ButtonSize::Compact))
                            .button(Button::themed("lck", "Toggle Lock").variant(ButtonVariant::Outline).icon(IconKind::Lock).size(ButtonSize::Compact)),
                    ),
            )
            .elevation(6),
        )
        .card(
            Card::new(
                "Keyboard & Semantic Accessibility",
                Column::nested("ka")
                    .spacing(18, 10)
                    .label(Label::themed("h", "Navigation Contract").tone(LabelTone::Subheading))
                    .label(Label::themed("k1", "Up / Down — Move active row across virtualized index").tone(LabelTone::Body))
                    .label(Label::themed("k2", "Right / Left — Expand branch or jump to parent node").tone(LabelTone::Body))
                    .label(Label::themed("k3", "Shift+Click / Ctrl+Click — Range & additive multi-select").tone(LabelTone::Body))
                    .label(Label::themed("k4", "Reparent checks ancestor chain to prevent cycle corruption").tone(LabelTone::Muted)),
            )
            .elevation(4),
        );
    st.ui(detail);

    st.footer(
        "lutara_editor::hierarchy  ·  SceneHierarchy · Tree Guides · Eye/Lock · Cycle-Safe Drag-Drop",
        "Sample outline · 12 rows",
    );
    st.s
}

fn scene_15_viewport_3d(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "3D Editor Viewport  /  Multi-Viewport Vulkan",
        "Shaded Surface, Wireframe Overlay, Triangle Pick & Axis Gizmo",
        "2 viewport slots · 40 MiB GPU budget",
        ("Vulkan 3D", BLUE),
    );

    #[cfg(feature = "viewport-3d")]
    let (primary_vp, selection) = {
        let mut view = terrain_mesh(None, true);
        let id = view.pick([0.44, 0.50], 642.0 / 632.0).unwrap();
        view.selected_triangle = Some(id);
        (view, format!("Face #{id}"))
    };
    #[cfg(not(feature = "viewport-3d"))]
    let selection = "CPU preview".to_owned();

    // Viewport toolbar
    let tb = Column::new("vp_tb", Rect::new(20, 72, 916, 36))
        .theme(t)
        .spacing(0, 0)
        .row(
            Row::new("vpr")
                .spacing(0, 6)
                .button(
                    Button::themed("orb", "Orbit")
                        .icon(IconKind::Rotate)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("pan", "Pan")
                        .variant(ButtonVariant::Secondary)
                        .icon(IconKind::Move)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("wf", "Wireframe: ON")
                        .variant(ButtonVariant::Outline)
                        .icon(IconKind::Grid)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("rst", "Reset Camera")
                        .variant(ButtonVariant::Ghost)
                        .icon(IconKind::Reset)
                        .size(ButtonSize::Compact),
                )
                .badge(Badge::new("pk", selection.as_str()).variant(BadgeVariant::Warning)),
        );
    st.ui(tb);

    // Primary 3D Viewport (Perspective + Wireframe + Selected Triangle Highlight!)
    let main_vp_frame = Rect::new(20, 116, 646, 636);
    st.panel(
        main_vp_frame,
        10,
        Color::rgb(17, 21, 28),
        BLUE.opacity(160),
        8,
    );
    let main_vp_rect = Rect::new(22, 118, 642, 632);
    #[cfg(feature = "viewport-3d")]
    let selected = primary_vp.selected_triangle;
    #[cfg(feature = "viewport-3d")]
    let axes = {
        let a = primary_vp.camera.axis_gizmo_2d();
        st.s.viewport(main_vp_rect, main_vp_rect, primary_vp)
            .unwrap();
        a
    };
    #[cfg(not(feature = "viewport-3d"))]
    let axes = {
        st.dot_grid(main_vp_rect, 28, Color::rgb(32, 39, 52));
        st.text(
            180,
            420,
            340,
            14,
            c.muted,
            "3D Vulkan Viewport (CPU fallback surface)",
        );
        [
            ([0.78_f32, -0.22], 0.0_f32),
            ([0.0, 0.88], 0.0),
            ([-0.56, -0.34], 0.0),
        ]
    };

    // HUD overlay on primary 3D viewport: Perspective badge + projected 2D X/Y/Z axis gizmo!
    st.pill(36, 130, 168, 24, BLUE, "Perspective  ·  Wireframe");
    let gizmo_cx = 610;
    let gizmo_cy = 172;
    st.s.rounded_rect(
        Rect::new(gizmo_cx - 42, gizmo_cy - 42, 84, 84),
        main_vp_rect,
        42,
        Color(14, 17, 24, 195),
    );
    let axis_cols = [("X", CORAL), ("Y", MINT), ("Z", BLUE)];
    {
        let mut cv = Canvas::new(&mut st.s, main_vp_rect, 1.0).unwrap();
        for (i, ([dx, dy], _)) in axes.into_iter().enumerate() {
            let mut p = Path::new();
            p.move_to([gizmo_cx as f64, gizmo_cy as f64]).line_to([
                gizmo_cx as f64 + dx as f64 * 28.0,
                gizmo_cy as f64 - dy as f64 * 28.0,
            ]);
            cv.draw(&p, Ink::Stroke(Stroke::new(2.6)), axis_cols[i].1)
                .unwrap();
        }
    }
    for (i, ([dx, dy], _)) in axes.into_iter().enumerate() {
        let ex = (gizmo_cx as f32 + dx * 32.0).round() as i32;
        let ey = (gizmo_cy as f32 - dy * 32.0).round() as i32;
        let dot = Rect::new(ex - 8, ey - 8, 16, 16);
        st.s.rounded_rect(dot, main_vp_rect, 8, axis_cols[i].1);
        st.text_centered(
            dot,
            10,
            Color::rgb(12, 16, 22),
            axis_cols[i].0,
            main_vp_rect,
        );
    }

    // Secondary 3D Viewport (Orthographic Top View — proves multi-viewport support!)
    let aux_vp_frame = Rect::new(680, 116, 256, 304);
    st.panel(aux_vp_frame, 10, Color::rgb(17, 21, 28), c.border_subtle, 6);
    let aux_vp_rect = Rect::new(682, 118, 252, 300);
    #[cfg(feature = "viewport-3d")]
    {
        let mut ortho_vp = terrain_mesh(selected, false);
        ortho_vp.camera.projection = viewport::Projection::Orthographic(2.8);
        ortho_vp.camera.elevation = 1.25;
        ortho_vp.camera.yaw = 0.25;
        st.s.viewport(aux_vp_rect, aux_vp_rect, ortho_vp).unwrap();
    }
    #[cfg(not(feature = "viewport-3d"))]
    st.dot_grid(aux_vp_rect, 24, Color::rgb(32, 39, 52));
    st.pill(692, 130, 138, 22, TEAL, "Ortho Top View");

    // Bottom-middle Viewport Stats Card
    st.panel(
        Rect::new(680, 434, 256, 318),
        10,
        c.surface,
        c.border_subtle,
        4,
    );
    st.text(696, 448, 220, 12, c.muted, "VIEWPORT SETTINGS");
    for (i, (k, v)) in [
        (
            "Active Viewports",
            if cfg!(feature = "viewport-3d") {
                "2 / 4 max"
            } else {
                "0 / 4 max"
            },
        ),
        ("Mesh Vertices", "1,296"),
        ("Mesh Triangles", "2,450"),
        ("Selected face", selection.as_str()),
        ("Wireframe Mode", "Edge coverage"),
        ("Transform", "96 B uniform"),
        ("Logical Budget", "< 40 MiB cap"),
    ]
    .iter()
    .enumerate()
    {
        let y = 478 + i as i32 * 36;
        st.text(696, y, 126, 12, c.muted, k);
        st.text(822, y, 104, 12, c.foreground, v);
    }

    // Right Camera & Lighting Inspector
    let insp = Column::new("vp_insp", Rect::new(950, 72, 310, 680))
        .theme(t)
        .spacing(0, 12)
        .card(Card::new(
            "Camera & Lighting",
            Column::nested("vc")
                .spacing(14, 10)
                .label(Label::themed("h", "Main Perspective").tone(LabelTone::Subheading))
                .text_input(
                    TextInput::new("yaw", "Yaw", "0.68")
                        .prefix("Yaw")
                        .suffix("rad"),
                )
                .text_input(
                    TextInput::new("pit", "Pitch", "0.56")
                        .prefix("Pit")
                        .suffix("rad"),
                )
                .text_input(
                    TextInput::new("dst", "Distance", "3.25")
                        .prefix("Dst")
                        .suffix("m"),
                )
                .slider(Slider::new("fov", "Field of View (°)", 48, 20..=90, 1))
                .switch(Switch::new("wfs", "Wireframe Overlay", true))
                .switch(Switch::new("sh", "Triangle Selection Highlight", true))
                .switch(Switch::new("aabb", "64-Tri AABB Pick Accel", true)),
        ));
    st.ui(insp);

    st.footer(
        "viewport::Viewport · Multi-viewport <= 4 · Analytic wireframe · Selection highlight · Axis gizmo",
        "Vulkan Offscreen + CPU fallback",
    );
    st.s
}

fn scene_16_docking_workspace(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "Workspace Shell  /  Phase 4E-C Docking & Command Palette",
        "5-Zone Docking Preview, Floating Panel & Fuzzy Command Palette",
        "WorkspaceLayout multi-window  ·  Active focus ring",
        ("Docking", INDIGO),
    );

    // 3-panel docked layout with crisp 1px dividers
    let left_pane = Rect::new(16, 74, 240, 680);
    let center_pane = Rect::new(262, 74, 650, 444);
    let bottom_pane = Rect::new(262, 524, 650, 230);
    let right_pane = Rect::new(918, 74, 346, 680);

    st.panel(left_pane, 8, c.surface, c.border_subtle, 2);
    st.panel(center_pane, 8, Color::rgb(19, 22, 29), BLUE.opacity(190), 4);
    st.panel(bottom_pane, 8, c.surface, c.border_subtle, 2);
    st.panel(right_pane, 8, c.surface, c.border_subtle, 2);

    // 1px splitter hairlines + subtle grip pills (aligned cleanly with straight pane edges)
    st.s.rect(Rect::new(258, 82, 1, 664), FRAME, c.border_subtle);
    st.s.rounded_rect(Rect::new(257, 390, 3, 36), FRAME, 1, c.border);
    st.s.rect(Rect::new(914, 82, 1, 664), FRAME, c.border_subtle);
    st.s.rounded_rect(Rect::new(913, 390, 3, 36), FRAME, 1, c.border);
    st.s.rect(Rect::new(270, 520, 634, 1), FRAME, c.border_subtle);
    st.s.rounded_rect(Rect::new(568, 519, 36, 3), FRAME, 1, c.border);

    // Tab strips for each dock group (preserving exact inner r=7 rounded top corners)
    let draw_tabs =
        |st: &mut Studio<'_>, pane: Rect, tabs: &[&str], active: usize, focused: bool| {
            let [l, top, r, _] = pane.edges();
            st.panel_header(pane, 8, 32, c.surface_chrome(), pane);
            st.s.rect(
                Rect::new(l + 1, top + 33, r - l - 2, 1),
                pane,
                c.border_subtle,
            );
            let mut tx = l + 8;
            for (i, &name) in tabs.iter().enumerate() {
                let (tw, _) = st.f.measure(name, TextStyle::new(12, c.foreground), None);
                let w = tw + 24;
                if i == active {
                    let tab_clip = Rect::new(tx, top + 5, w, 28);
                    st.s.rounded_rect(Rect::new(tx, top + 5, w, 34), tab_clip, 6, c.surface);
                    st.s.rect(
                        Rect::new(tx + 4, top + 31, w - 8, 2),
                        pane,
                        if focused { BLUE } else { c.border },
                    );
                    st.text(tx + 12, top + 9, w - 16, 12, c.foreground, name);
                } else {
                    st.text(tx + 12, top + 9, w - 16, 12, c.muted, name);
                }
                tx += w + 4;
            }
        };
    draw_tabs(&mut st, left_pane, &["Assets", "Outliner"], 0, false);
    draw_tabs(
        &mut st,
        center_pane,
        &["Scene Viewport", "Shader Graph", "Curves"],
        0,
        true,
    );
    draw_tabs(
        &mut st,
        bottom_pane,
        &["Timeline", "Console", "Profiler"],
        0,
        false,
    );
    draw_tabs(&mut st, right_pane, &["Inspector", "History"], 0, false);

    // Left Assets content
    for (i, item) in [
        "hero_mesh.geo",
        "albedo_4k.rgba",
        "optical_glass.wgsl",
        "rig_v3.anim",
        "scope_cal.csv",
    ]
    .iter()
    .enumerate()
    {
        let y = 122 + i as i32 * 34;
        st.s.rounded_rect(
            Rect::new(28, y, 216, 28),
            left_pane,
            6,
            if i == 2 {
                BLUE.opacity(38)
            } else {
                c.surface_well()
            },
        );
        st.text(38, y + 6, 196, 12, c.foreground, item);
    }

    // Center Dock 5-Zone Drop Preview Overlay (demonstrating DockZone::Right preview + 5-zone compass!)
    let drop_preview = Rect::new(587, 114, 318, 396);
    st.s.rounded_rect(drop_preview, center_pane, 10, BLUE.opacity(38));
    st.s.rounded_rect(
        Rect::new(587, 114, 13, 396),
        Rect::new(587, 114, 3, 396),
        10,
        BLUE,
    );
    st.pill(636, 130, 218, 26, BLUE, "DockZone::Right  (SplitDock)");

    // 5-Zone Compass indicator inside center pane
    let cx = 420;
    let cy = 300;
    for (dx, dy, lbl, active) in [
        (0, -40, "T", false),
        (0, 40, "B", false),
        (-40, 0, "L", false),
        (40, 0, "R", true),
        (0, 0, "C", false),
    ] {
        let b = Rect::new(cx + dx - 16, cy + dy - 16, 32, 32);
        st.panel(
            b,
            7,
            if active {
                BLUE.opacity(110)
            } else {
                c.surface_elevated
            },
            if active { BLUE } else { c.border },
            4,
        );
        st.text_centered(b, 12, c.foreground, lbl, center_pane);
    }

    // Bottom Console snippet
    st.s.rounded_rect(Rect::new(278, 577, 8, 8), bottom_pane, 4, MINT);
    st.text(
        294,
        572,
        600,
        12,
        MINT,
        "WorkspaceLayout: 2 native windows synced · Active Panel #102",
    );
    st.text(
        278,
        598,
        600,
        12,
        c.muted,
        "   Undock / Redock / Move-To-Window preserve panel identity",
    );
    st.text(
        278,
        624,
        600,
        12,
        c.muted,
        "   Floating panel z-order independent from docked split ratios",
    );

    // Elevated Floating Panel (top-right overlap)
    let float_rect = Rect::new(938, 128, 306, 224);
    st.panel(float_rect, 12, c.surface_elevated, AMBER.opacity(190), 16);
    st.panel_header(float_rect, 12, 30, AMBER.opacity(36), float_rect);
    st.text(952, 136, 220, 12, AMBER, "FLOATING  ·  QUICK INSPECTOR");
    st.text(
        952,
        174,
        270,
        13,
        c.foreground,
        "Undocked panel stays interactive",
    );
    st.text(
        952,
        198,
        270,
        12,
        c.muted,
        "Drag onto any 5-zone dock target to re-split.",
    );
    let fl_btn = Column::new("flb", Rect::new(952, 232, 276, 98))
        .theme(t)
        .spacing(0, 8)
        .slider(Slider::new("fl_op", "Overlay Opacity", 92, 20..=100, 2))
        .button(
            Button::themed("redock", "Redock to Right Group")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Compact),
        );
    st.ui(fl_btn);

    // Centered Open Command Palette Overlay (proving lutara_editor::commands!)
    let mut reg = CommandRegistry::default();
    for (id, label, cat, key, sh) in [
        (
            "ws.split_right",
            "Split Dock Right",
            "Workspace",
            Key::ArrowRight,
            "Ctrl+Shift+R",
        ),
        (
            "vp.wireframe",
            "Toggle 3D Wireframe Overlay",
            "Viewport",
            Key::Space,
            "Ctrl+W",
        ),
        (
            "tl.keyframe",
            "Insert Keyframe at Playhead",
            "Timeline",
            Key::Enter,
            "Ctrl+K",
        ),
        (
            "vp.reset_cam",
            "Reset Active Camera Orbit",
            "Viewport",
            Key::Home,
            "Ctrl+0",
        ),
        (
            "win.inspector",
            "Open Shared-Device Inspector Window",
            "Window",
            Key::Tab,
            "Ctrl+Shift+I",
        ),
    ] {
        reg.register(CommandSpec {
            id: CommandId(id),
            label: label.into(),
            category: cat,
            shortcut: Some(Shortcut {
                modifiers: Modifiers::ctrl(),
                key,
                label: sh,
            }),
            enabled: true,
        });
    }
    let matches = reg.search("", 5);

    let pal = Rect::new(358, 378, 564, 326);
    st.panel(pal, 14, c.surface_elevated, c.accent, 22);
    st.s.rounded_rect(Rect::new(374, 394, 532, 36), pal, 8, c.surface_well());
    st.text(
        388,
        403,
        360,
        14,
        c.foreground,
        ">  Type a command or shortcut...",
    );
    st.pill(808, 400, 88, 24, BLUE, "Ctrl+Shift+P");
    st.s.rect(Rect::new(374, 442, 532, 1), pal, c.border_subtle);

    for (i, cmd) in matches.iter().take(5).enumerate() {
        let ry = 452 + i as i32 * 46;
        if i == 0 {
            st.s.rounded_rect(Rect::new(370, ry, 540, 40), pal, 8, BLUE.opacity(38));
        }
        st.text(386, ry + 10, 320, 13, c.foreground, &cmd.label);
        st.text(712, ry + 11, 86, 11, c.muted, cmd.category);
        if let Some(sc) = cmd.shortcut {
            let (sw, _) =
                st.f.measure(sc.label, TextStyle::new(11, c.foreground), None);
            let pw = sw + 16;
            let kbd = Rect::new(902 - pw, ry + 9, pw, 22);
            st.s.rounded_rect(kbd, pal, 5, c.surface_well());
            st.text_centered(kbd, 11, c.accent, sc.label, pal);
        }
    }

    st.footer(
        "workspace::WorkspaceLayout · 5-Zone DockZone · FloatingPanel · CommandRegistry Palette",
        "1280 × 800  ·  1.0×",
    );
    st.s
}

fn scene_17_external_interop(f: &mut TextEngine) -> Scene {
    let t = Theme::studio();
    let c = t.colors;
    let mut st = Studio::new(f, t);
    st.header(
        "External Engine Interop  /  Zero-Copy GPU & Color Capabilities",
        "External Viewport Surface Compositing & ColorSpace Contract",
        "Zero-copy wgpu TextureView on Vulkan  ·  CPU RGBA fallback",
        ("Interop Ready", TEAL),
    );

    let ext_img = synthetic_artwork(512, 340, 1);

    // Main External Engine Viewport Surface (ID 77 — Vulkan registers a real zero-copy GPU texture!)
    let vp_card = Rect::new(24, 78, 804, 672);
    st.panel(vp_card, 12, c.surface, TEAL.opacity(150), 8);
    st.text(
        42,
        92,
        420,
        14,
        c.foreground,
        "External Engine Surface  ·  Surface ID #77",
    );
    st.pill(636, 88, 174, 24, TEAL, "Zero-Copy GPU / Fallback");

    let ext_rect = Rect::new(42, 126, 768, 510);
    let ext_surface = ExternalSurface::new(77, 512, 340)
        .unwrap()
        .revision(1)
        .color_space(ColorSpace::Srgb)
        .format(SurfaceFormat::Rgba8Unorm)
        .fallback(ext_img.clone());
    st.s.external_surface(ext_rect, ext_rect, 10, ext_surface);

    // Bottom interop telemetry inside left card
    st.panel(
        Rect::new(42, 650, 768, 84),
        8,
        c.surface_well(),
        c.border_subtle,
        0,
    );
    let rows = [
        (
            "Vulkan Path:",
            "Shared device TextureView composite — no compositor readback",
        ),
        (
            "CPU Path:",
            "Deterministic RGBA8 fallback blit inside rounded clip with origin flag",
        ),
        (
            "HDR / Wide-Gamut:",
            "Capability-reported (Srgb / LinearSrgb / DisplayP3 / HdrScRgb) — no fabricated HDR",
        ),
    ];
    for (i, (k, v)) in rows.iter().enumerate() {
        st.text(56, 660 + i as i32 * 22, 150, 12, TEAL, k);
        st.text(204, 660 + i as i32 * 22, 594, 12, c.muted, v);
    }

    // Right Capabilities & Color Management Panel
    let cap_panel = Rect::new(844, 78, 412, 672);
    st.panel(cap_panel, 12, c.surface, c.border_subtle, 6);
    st.text(
        864,
        96,
        360,
        15,
        c.foreground,
        "SurfaceCapabilities Contract",
    );
    st.text(
        864,
        120,
        370,
        12,
        c.muted,
        "Interface options, subject to backend capabilities.",
    );
    st.s.rect(Rect::new(864, 146, 372, 1), cap_panel, c.border_subtle);

    let caps = [
        ("Working Format", "Rgba8Unorm / Srgb", BLUE),
        ("Requested spaces", "sRGB · Linear · P3 · scRGB", MINT),
        ("sRGB Linearization", "Color::to_linear_rgb()", TEAL),
        ("Zero-Copy Textures", "Shared device only", MINT),
        ("CPU Fallback Status", "InteropStatus::CpuFallback", AMBER),
        (
            "HDR Output (10/16b)",
            "Capability-gated (Linux/Win/Mac)",
            VIOLET,
        ),
        ("External RGBA", "2048 px input limit", BLUE),
        ("Max Surfaces/Scene", "4 bounded entries", TEAL),
    ];
    for (i, (k, v, col)) in caps.iter().enumerate() {
        let y = 164 + i as i32 * 48;
        st.s.rounded_rect(Rect::new(864, y, 372, 38), cap_panel, 8, c.surface_well());
        st.s.rounded_rect(Rect::new(864, y + 8, 3, 22), cap_panel, 2, *col);
        st.text(878, y + 10, 154, 12, c.muted, k);
        st.text(1034, y + 10, 194, 12, c.foreground, v);
    }

    // Color swatch linear ramp comparison
    st.text(
        864,
        562,
        360,
        12,
        c.muted,
        "LINEARIZED INTERPOLATION PREVIEW",
    );
    for i in 0..372 {
        let f = i as f32 / 371.0;
        let a = Color::rgb(230, 56, 72).to_linear_rgb();
        let b = Color::rgb(36, 186, 220).to_linear_rgb();
        let lin = [
            a[0] + (b[0] - a[0]) * f,
            a[1] + (b[1] - a[1]) * f,
            a[2] + (b[2] - a[2]) * f,
        ];
        st.s.rect(
            Rect::new(864 + i, 584, 1, 24),
            cap_panel,
            Color::from_linear_rgb(lin, 255),
        );
    }
    st.text(
        864,
        616,
        372,
        11,
        c.muted,
        "Linear-light blend avoids dark muddy midtones vs naive sRGB lerp",
    );

    // Host interop action buttons
    let btns = Column::new("ext_b", Rect::new(864, 650, 372, 86))
        .theme(t)
        .spacing(0, 8)
        .row(
            Row::new("ebr")
                .spacing(0, 8)
                .button(
                    Button::themed("bind", "Rebind Shared View")
                        .icon(IconKind::Cube)
                        .size(ButtonSize::Compact),
                )
                .button(
                    Button::themed("chk", "Query Caps")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Compact),
                ),
        );
    st.ui(btns);

    st.footer(
        "lutara_core::interop  ·  ExternalSurface · SurfaceCapabilities · ColorSpace · Zero-Copy Vulkan",
        "Surface #77  ·  1280 × 800",
    );
    st.s
}

fn scene_18_custom_theme_material(f: &mut TextEngine) -> Scene {
    let t = Theme::obsidian();
    let mut st = Studio::new(f, t);
    st.header(
        "Obsidian Identity  /  Custom Theme + WGSL Shader Extension",
        "Full Brand Customization Without Forking Lutara",
        "Theme::obsidian()  ·  2 custom materials",
        ("Obsidian FX", GOLD),
    );

    // Custom WGSL Material #1: Animated Luxury Aurora Champagne Shader
    let spec1 = ShaderSpec::with_entry_point(AURORA_WGSL, "custom_fs").unwrap();
    let mat1 = CustomMaterial::new(spec1, Color::rgb(38, 32, 26))
        .fallback_gradient(Gradient::Vertical(
            Color::rgb(32, 26, 24),
            Color::rgb(68, 50, 32),
        ))
        .time(1.65)
        .uniforms(
            ShaderUniforms::new()
                .vec4(0, [0.09, 0.08, 0.11, 1.0])
                .vec4(1, [0.22, 0.16, 0.12, 1.0])
                .vec4(2, [0.89, 0.70, 0.39, 1.0]),
        );

    // Custom WGSL Material #2: Procedural Topographic Contour Shader
    let spec2 = ShaderSpec::with_entry_point(TOPO_WGSL, "custom_fs").unwrap();
    let density = 72;
    let mat2 = CustomMaterial::new(spec2, Color::rgb(26, 28, 34))
        .fallback_gradient(Gradient::Vertical(
            Color::rgb(22, 24, 30),
            Color::rgb(42, 38, 34),
        ))
        .time(0.4)
        .uniforms(
            ShaderUniforms::new()
                .vec4(0, [0.08, 0.09, 0.12, 1.0])
                .vec4(1, [0.89, 0.70, 0.39, 1.0])
                .scalar(8, density as f32 / 22.5),
        );

    // Hero Custom Shader Card #1
    let card1 = padded_col("cust1", Rect::new(32, 86, 612, 316), 24, 0, t)
        .card(
            Card::new(
                "WGSL Aurora Material",
                Column::nested("c1_in")
                    .spacing(22, 12)
                    .badge(Badge::new("b1", "CustomMaterial · Dynamic Uniforms").variant(BadgeVariant::Warning))
                    .label(Label::themed("h", "Champagne Obsidian Aurora").tone(LabelTone::Heading))
                    .label(
                        Label::themed(
                            "d",
                            "Bounded custom WGSL fragment shader compiled through validated wgpu error scope with content-hash pipeline caching & CPU fallback.",
                        )
                        .tone(LabelTone::Body)
                        .wrap(),
                    )
                    .row(
                        Row::new("r1")
                            .spacing(0, 12)
                            .button(Button::themed("go", "Activate Studio Preset").icon(IconKind::Spark))
                            .button(Button::themed("ed", "Edit WGSL").variant(ButtonVariant::Outline)),
                    ),
            )
            .custom_material(mat1)
            .elevation(14),
        );
    st.ui(card1);

    // Hero Custom Shader Card #2
    let card2 = padded_col("cust2", Rect::new(668, 86, 580, 316), 24, 0, t)
        .card(
            Card::new(
                "WGSL Topographic Field",
                Column::nested("c2_in")
                    .spacing(22, 12)
                    .badge(Badge::new("b2", "Independent uniform block").variant(BadgeVariant::Accent))
                    .label(Label::themed("h2", "Procedural Contour Surface").tone(LabelTone::Subheading))
                    .label(
                        Label::themed(
                            "d2",
                            "Independent dynamic uniform slot (512 B stride) lets up to 8 custom shaders share one frame without aliasing.",
                        )
                        .tone(LabelTone::Muted)
                        .wrap(),
                    )
                    .text_input(
                        TextInput::new("ti_o", "Material Preset", "obsidian-champagne-v1")
                            .prefix("ID"),
                    )
                    .slider(Slider::new("sh_s", "Contour Density", density, 10..=100, 2)),
            )
            .custom_material(mat2)
            .elevation(14),
        );
    st.ui(card2);

    // Bottom Palette Comparison Strip proving instant multi-theme freedom
    let palettes = [
        (
            "Theme::obsidian()",
            Theme::obsidian(),
            "Luxury warm champagne",
        ),
        ("Theme::studio()", Theme::studio(), "Compact pro IDE dark"),
        ("Theme::slate()", Theme::slate(), "Teal instrumentation"),
        (
            "Theme::studio_light()",
            Theme::studio_light(),
            "Crisp high-density light",
        ),
    ];
    for (i, (name, theme, desc)) in palettes.into_iter().enumerate() {
        let x = 32 + i as i32 * 308;
        let pc = theme.colors;
        st.panel(
            Rect::new(x, 428, 292, 314),
            14,
            pc.surface,
            pc.border_subtle,
            8,
        );
        st.s.rounded_rect(Rect::new(x + 16, 444, 260, 8), FRAME, 4, pc.primary);
        st.text(x + 16, 464, 260, 15, pc.foreground, name);
        st.text(x + 16, 488, 260, 12, pc.muted, desc);
        // Mini swatch bar
        for (si, sw) in [
            pc.background,
            pc.surface_elevated,
            pc.primary,
            pc.accent,
            pc.success,
            pc.warning,
            pc.danger,
        ]
        .into_iter()
        .enumerate()
        {
            st.s.rounded_rect(
                Rect::new(x + 16 + si as i32 * 36, 520, 28, 28),
                FRAME,
                7,
                sw,
            );
        }
        // Real themed mini controls inside each card!
        let mini = Column::new("mini_t", Rect::new(x + 16, 566, 260, 160))
            .theme(theme)
            .spacing(0, 10)
            .button(Button::themed("mb1", "Primary Action").size(ButtonSize::Compact))
            .button(
                Button::themed("mb2", "Secondary")
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Compact),
            )
            .switch(Switch::new("msw", "Active Token", true));
        st.ui(mini);
    }

    st.footer(
        "Theme::obsidian() · CustomMaterial (256 B uniform cap, 16 KiB WGSL cap, validated fallback)",
        "4 live themes in one frame  ·  1280 × 800",
    );
    st.s
}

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
