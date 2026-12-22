//! Synthetic, deterministic acceptance scenes. No gallery runtime.
use super::*;
use plot::*;
use std::time::Instant;
use visual::*;
const FRAME: Rect = Rect::new(0, 0, 1280, 800);
const TEAL: Color = Color::rgb(14, 143, 129);
const BLUE: Color = Color::rgb(70, 102, 226);
const MINT: Color = Color::rgb(81, 221, 193);
const AMBER: Color = Color::rgb(242, 166, 79);
const NAMES: [&str; 9] = [
    "trends",
    "scope",
    "temperature",
    "vector",
    "timeline",
    "graph",
    "sampling",
    "inspector",
    "workspace",
];
struct Sheet<'a> {
    s: Scene,
    f: &'a mut TextEngine,
    p: Palette,
}
impl Sheet<'_> {
    fn label(&mut self, x: i32, y: i32, size: u8, color: Color, str: &str) {
        self.f
            .append_text(
                &mut self.s,
                str,
                TextStyle::new(size, color),
                Rect::new(x, y, 1260 - x, i32::from(size) + 9),
                FRAME,
            )
            .unwrap()
    }
    fn block(&mut self, b: Rect, c: Color) {
        self.s.rect(b, FRAME, c)
    }
    fn pill(&mut self, x: i32, y: i32, w: i32, color: Color, txt: &str) {
        self.s
            .rounded_rect(Rect::new(x, y, w, 32), FRAME, 7, color.opacity(25));
        self.label(x + 12, y + 4, 14, color, txt)
    }
    fn hair(&mut self, y: i32) {
        self.block(Rect::new(0, y, 1280, 1), self.p.border_subtle)
    }
    fn ui(&mut self, col: Column) {
        let mut ui = Ui::default();
        ui.set_measured_view(col, self.f);
        self.f.append_ui_sync(&mut self.s, &mut ui).unwrap();
        assert!(ui.next_frame().is_none());
    }
    fn header(&mut self, section: &str, title: &str, meta: &str) {
        let p = self.p;
        self.block(FRAME, p.surface);
        self.label(38, 22, 14, p.muted, section);
        self.label(36, 48, 31, p.foreground, title);
        self.label(1012, 53, 15, p.muted, meta);
        self.hair(110);
        self.hair(754);
        self.label(38, 766, 14, p.muted, "Study 04     /     Local dataset");
        self.label(1084, 766, 14, p.muted, "1280 × 800     ·     1×");
    }
    fn chart(&mut self, scope: bool) {
        let p = self.p;
        if scope {
            self.header(
                "Signal lab   /   Capture 08",
                "Input and response",
                "1 kHz     /     1,000 samples",
            )
        } else {
            self.header(
                "Operations   /   Monday",
                "Network throughput",
                "08:00 – 20:00      ·      MB/s",
            )
        }
        let colors = if scope { [MINT, AMBER] } else { [BLUE, TEAL] };
        for (i, (name, color)) in (if scope {
            ["Input     5 Hz", "Response     5 Hz"]
        } else {
            ["Downstream", "Upstream"]
        })
        .into_iter()
        .zip(colors)
        .enumerate()
        {
            let x = 90 + i as i32 * 200;
            self.block(Rect::new(x, 146, 22, 3), color);
            self.label(x + 32, 134, 16, p.foreground, name);
        }
        let max = if scope { 1. } else { 12. };
        let rect = Rect::new(104, 202, 1092, 458);
        let chart = Chart::new(
            rect,
            Axis::new(0., max).unwrap(),
            if scope {
                Axis::new(-1.5, 1.5)
            } else {
                Axis::new(0., 120.)
            }
            .unwrap(),
        )
        .unwrap();
        chart
            .axes(
                &mut self.s,
                self.f,
                p.border_subtle,
                TextStyle::new(14, p.muted),
                |hor, v| {
                    if hor && scope {
                        format!("{v:.2} s")
                    } else if hor {
                        format!(
                            "{:02}:{:02}",
                            8 + v as i32,
                            (v.fract() * 60.).round() as i32
                        )
                    } else {
                        format!("{v:.1}")
                    }
                },
            )
            .unwrap();
        let mut cursor = 0.;
        let mut canvas = Canvas::new(&mut self.s, rect, 1.).unwrap();
        for (j, ink) in colors.into_iter().enumerate() {
            let mut stream = Stream::new(1000).unwrap();
            let mut area = Vec::new();
            for i in 0..1000 {
                let t = i as f64 / 1000.;
                let f = j as f64;
                let x = t * max;
                let y = if scope {
                    let a = 31.4159 * t - f * 0.8;
                    (a.sin() + 0.15 * (3. * a).sin()) * (1. - f * 0.38) + 0.025 * (1711. * t).sin()
                } else {
                    let b = t * 12. + f * 0.8;
                    44. - f * 21.
                        + (b * 1.7).sin() * 8.
                        + (b * 6.4).cos() * 3.
                        + (b * 29.).sin() * 1.2
                        + (t * 5.).sin() * 6.
                        + t * 26.
                        + 32. * (-2.9 * (b - 6.).powi(2)).exp()
                };
                if i == 625 && j == 0 {
                    cursor = y
                }
                stream.append(&[[x, y]]);
                area.push([x, 0., y]);
            }
            if !scope {
                chart.band(&mut canvas, &area, ink.opacity(19)).unwrap()
            }
            chart.trace(&mut canvas, &stream, Trace::line(ink)).unwrap();
        }
        eprintln!("trace masks={}", canvas.bytes());
        let pos = chart
            .map([max * 0.625, if scope { 0. } else { cursor }])
            .unwrap();
        chart.view.crosshair(&mut self.s, pos, p.muted.opacity(115));
        let tip = format!("15:30    /    {cursor:.1} MB/s");
        self.pill(
            1000,
            132,
            180,
            colors[0],
            if scope { "Trigger    +0.00 V" } else { &tip },
        );
    }
    fn heat(&mut self) {
        self.header(
            "Thermal study   /   Test bench 02",
            "Plate temperature",
            "Steady state     /     °C",
        );
        let p = self.p;
        let scale = [
            Color::rgb(28, 61, 100),
            Color::rgb(22, 132, 150),
            Color::rgb(125, 202, 175),
            Color::rgb(251, 223, 135),
            Color::rgb(223, 116, 65),
            Color::rgb(163, 57, 48),
        ];
        let map = ColorMap {
            colors: &scale,
            domain: Axis::new(20., 90.).unwrap(),
            discrete: false,
            missing: p.muted,
        };
        let rect = Rect::new(107, 193, 1036, 480);
        let h = Heatmap::new(rect, 12, 14, [74, 40]).unwrap();
        h.cells(|r, c, b| {
            let [x, y, _, _] = b.edges();
            if r == 0 {
                self.label(x + 25, 152, 14, p.muted, &format!("{:02}", c + 1))
            }
            if c == 0 {
                self.label(
                    57,
                    y + 8,
                    15,
                    p.muted,
                    &format!("{}", (b'A' + r as u8) as char),
                )
            }
            let temp = 24.
                + 64. * (-((c as f64 - 8.4).powi(2) / 14. + (r as f64 - 5.2).powi(2) / 18.)).exp()
                + 8. * (r as f64 / 4.).sin();
            let col = map.color(temp);
            self.s.rounded_rect(Rect::new(x, y, 72, 38), rect, 4, col);
            self.label(
                x + 19,
                y + 7,
                15,
                if col.luminance() > 0.18 {
                    Color::rgb(18, 29, 41)
                } else {
                    Color::rgb(255, 255, 255)
                },
                &format!("{temp:.1}"),
            );
        })
        .unwrap();
        View::new(FRAME).unwrap().selection(
            &mut self.s,
            Rect::new(698, 392, 148, 80),
            p.foreground,
        );
        for i in 0..480 {
            self.block(
                Rect::new(1190, 193 + i, 14, 1),
                map.color(90. - i as f64 * 70. / 479.),
            )
        }
        self.label(1216, 184, 14, p.muted, "90");
        self.label(1216, 651, 14, p.muted, "20");
        self.label(
            107,
            697,
            15,
            p.muted,
            "Selected region     F09 : G10       /       4 sensors",
        );
    }
    fn timeline(&mut self) {
        self.header(
            "Motion   /   Sequence 03",
            "Envelope editor",
            "00:04.800      /      00:08.000",
        );
        let p = self.p;
        let bounds = Rect::new(230, 173, 1000, 520);
        let t = Timeline::new(bounds, 0, 0.125, 72).unwrap();
        for i in 0..=8 {
            let x = t.x(i * 1000) as i32;
            self.block(Rect::new(x, 171, 1, 516), p.border_subtle);
            self.label(x - 6, 132, 14, p.muted, &format!("{i} s"))
        }
        let hues = [Color::rgb(142, 149, 255), MINT, AMBER];
        for (i, title) in ["Camera", "Position", "Opacity", "Velocity"]
            .iter()
            .enumerate()
        {
            let y = 173 + i as i32 * 72;
            self.label(38, y + 21, 17, p.foreground, title);
            self.block(Rect::new(32, y + 70, 1200, 1), p.border_subtle);
        }
        for (track, a, b, name) in [
            (0, 16, 2900, "Wide"),
            (0, 3000, 6450, "Tracking"),
            (0, 6600, 7950, "Detail"),
            (1, 700, 5300, "Horizontal"),
            (1, 5400, 7800, "Return"),
            (2, 300, 3400, "Fade in"),
            (2, 4300, 7200, "Fade out"),
        ] {
            let [x, y, r, _] = t.block(track, a, b).unwrap().edges();
            let hue = hues[track];
            self.s
                .rounded_rect(Rect::new(x, y + 6, r - x, 56), bounds, 6, hue.opacity(51));
            self.label(x + 13, y + 11, 15, hue, name);
            for i in [a + 150, (a + b) / 2, b - 150] {
                let x = t.x(i);
                Canvas::new(&mut self.s, bounds, 1.)
                    .unwrap()
                    .draw(
                        &Path::polyline(&[
                            [x - 5., y as f64 + 45.],
                            [x, y as f64 + 40.],
                            [x + 5., y as f64 + 45.],
                            [x, y as f64 + 50.],
                        ]),
                        Ink::Fill,
                        hue,
                    )
                    .unwrap()
            }
        }
        let mut path = Path::new();
        path.move_to([230., 660.])
            .cubic([465., 660.], [440., 437.], [660., 437.])
            .cubic([950., 437.], [902., 604.], [1228., 604.]);
        let mut c = Canvas::new(&mut self.s, bounds, 1.).unwrap();
        c.draw(&path, Ink::Stroke(Stroke::new(3.)), MINT).unwrap();
        c.line(&[[440., 437.], [950., 437.]], 1., MINT.opacity(160))
            .unwrap();
        for x in [440., 660., 950.] {
            c.draw(&Path::ellipse([x, 437.], [6.; 2]).unwrap(), Ink::Fill, MINT)
                .unwrap()
        }
        t.marker(&mut self.s, 4800, p.foreground);
        self.pill(761, 126, 79, p.foreground, "4.800 s")
    }
    fn graph(&mut self) {
        self.header(
            "Signal lab   /   Routing",
            "Signal chain",
            "5 nodes      /      4 connections",
        );
        let p = self.p;
        let rect = Rect::new(0, 111, 1280, 643);
        View::new(rect)
            .unwrap()
            .grid(&mut self.s, 40, p.border_subtle.opacity(65));
        let nodes = [
            (78, 211, "Channel A", "12.0 V", MINT),
            (78, 490, "Channel B", "3.3 V", MINT),
            (420, 353, "Mixer", "A  60%    B  40%", AMBER),
            (756, 211, "Low pass", "160 Hz", Color::rgb(146, 161, 255)),
            (977, 495, "Monitor", "Stereo", MINT),
        ];
        let node = |i: usize| GraphNode {
            id: i as u64,
            rect: Rect::new(nodes[i].0, nodes[i].1, 212, 116),
        };
        let mut c = Canvas::new(&mut self.s, rect, 1.).unwrap();
        for (i, j) in [(0, 2), (1, 2), (2, 3), (3, 4)] {
            c.draw(
                &node(i).connection(node(j).port(false)),
                Ink::Stroke(Stroke::new(3.)),
                nodes[i].4,
            )
            .unwrap()
        }
        for (i, (x, y, label, value, color)) in nodes.into_iter().enumerate() {
            let b = node(i).rect;
            self.s.shadow(b, rect, 12, 16, Color(0, 0, 0, 85));
            self.s
                .rounded_rect(b, rect, 12, if i == 2 { color } else { p.border });
            self.s.rounded_rect(
                Rect::new(x + 1, y + 1, 210, 114),
                rect,
                11,
                p.surface_elevated,
            );
            self.label(x + 20, y + 14, 19, p.foreground, label);
            self.block(Rect::new(x + 18, y + 55, 175, 1), p.border);
            self.label(x + 20, y + 68, 16, color, value);
            for output in [false, true] {
                if (!output && i < 2) || (output && i == 4) {
                    continue;
                }
                let [a, b] = node(i).port(output);
                self.s.rounded_rect(
                    Rect::new(a as i32 - 6, b as i32 - 6, 12, 12),
                    rect,
                    6,
                    color,
                )
            }
        }
    }
    fn vector(&mut self) {
        self.header(
            "Drawing   /   Layer 02",
            "Section profile",
            "Rotation     −12°     /     125%",
        );
        let p = self.p;
        let rect = Rect::new(0, 111, 931, 643);
        View::new(rect)
            .unwrap()
            .grid(&mut self.s, 32, p.border_subtle.opacity(120));
        let transform = Affine::default()
            .rotate(-12f64.to_radians())
            .scale(1.25, 1.25)
            .translate(440., 424.);
        let mut path = Path::new();
        path.move_to([-220., 0.])
            .cubic([-150., -110.], [25., -134.], [265., 0.])
            .quad([105., 124.], [-201., 48.])
            .quad([-234., 37.], [-220., 0.])
            .close();
        let mut c = Canvas::new(&mut self.s, rect, 1.).unwrap();
        c.scoped(transform, rect, 255, |c| {
            c.draw(&path, Ink::Fill, BLUE.opacity(34))?;
            c.draw(&path, Ink::Stroke(Stroke::new(3.)), BLUE)?;
            for i in -3..=3 {
                let x = i as f64 * 48.;
                c.draw(
                    &Path::ellipse([x, 0.], [14., 14.])?,
                    Ink::Stroke(Stroke::new(2.)),
                    TEAL,
                )?;
            }
            c.draw(
                &Path::polyline(&[[-280., 0.], [320., 0.]]),
                Ink::Stroke(Stroke {
                    dash: Some([10., 7.]),
                    ..Stroke::new(1.)
                }),
                p.foreground,
            )?;
            Ok(())
        })
        .unwrap();
        Handles::new(
            [500., 176.],
            Affine::default().translate(-230., -96.).then(transform),
        )
        .unwrap()
        .draw(&mut c, BLUE)
        .unwrap();
        self.inspector("Profile", false);
    }
    fn inspector(&mut self, title: &str, dark: bool) {
        let p = self.p;
        self.block(Rect::new(931, 111, 349, 643), p.background);
        self.block(Rect::new(931, 111, 1, 643), p.border_subtle);
        let mut theme = if dark { Theme::dark() } else { Theme::light() };
        theme.colors = p;
        self.ui(Column::new("inspector", Rect::new(932, 111, 348, 640))
            .theme(theme)
            .spacing(26, 18)
            .label(Label::themed("object", title).tone(LabelTone::Heading))
            .row(Row::tabs(
                "tab",
                "Settings",
                "a",
                [
                    Button::themed("a", "Properties"),
                    Button::themed("b", "Display"),
                ],
            ))
            .text_input(TextInput::new("name", "Layer name", title))
            .row(workspace::vector_editor("vector", &[(440, 0..=1280), (424, 0..=800)]).unwrap())
            .slider(Slider::new("scale", "Scale (%)", 125, 10..=200, 1))
            .switch(Switch::new("snap", "Snap to grid", true))
            .checkbox(Checkbox::new("lock", "Lock aspect ratio", true))
            .button(Button::themed("out", "Export selection").variant(ButtonVariant::Outline)));
    }
    fn sampling(&mut self) {
        self.header(
            "Raster   /   Texture 01",
            "Resampling",
            "RGBA8      /      32 × 32 pixels",
        );
        let p = self.p;
        let mut bytes = Vec::new();
        for i in 0..1024 {
            let (x, y) = ((i % 32) as f32 - 15.5, (i / 32) as f32 - 15.5);
            let v = (x.hypot(y) * 0.7 + x.atan2(y) * 3.).cos();
            let Color(r, g, b, a) =
                Color::rgb(23, 41, 84).mix(Color::rgb(242, 199, 132), (127. + v * 125.) as u8);
            bytes.extend([r, g, b, a]);
        }
        let img = RgbaImage::new(32, 32, &bytes).unwrap();
        for (x, name, filter) in [
            (96, "Nearest", Filter::Nearest),
            (704, "Linear", Filter::Linear),
        ] {
            self.label(x, 145, 20, p.foreground, name);
            let image = img
                .fitted(Rect::new(0, 0, 32, 32), [480; 2], ImageFit::Contain, filter)
                .unwrap();
            self.s.image(x, 201, FRAME, &image).unwrap();
            let mut c = Canvas::new(&mut self.s, FRAME, 1.).unwrap();
            c.draw(
                &Path::ellipse([x as f64 + 240., 441.], [180.; 2]).unwrap(),
                Ink::Stroke(Stroke {
                    dash: Some([5., 6.]),
                    ..Stroke::new(1.5)
                }),
                Color(255, 255, 255, 200),
            )
            .unwrap();
        }
    }
    fn workspace(&mut self, dark: bool) {
        use workspace::*;
        self.header(
            "Layout   /   Board 03",
            "Component study",
            "Artboard      /      960 × 640",
        );
        let p = self.p;
        let d = Dock::split(
            0,
            false,
            234,
            [
                Dock::tabs(1, vec![1]),
                Dock::split(
                    2,
                    false,
                    685,
                    [Dock::tabs(3, vec![2, 3]), Dock::tabs(4, vec![4])],
                ),
            ],
        );
        let regs = d.regions(Rect::new(0, 111, 1280, 643)).unwrap();
        let mut theme = if dark { Theme::dark() } else { Theme::light() };
        theme.colors = p;
        for (kind, b) in regs {
            match kind {
                Region::Divider { .. } => self.block(b, p.border_subtle),
                Region::Group { group: 1, .. } => self.ui(Column::new("layers", b)
                    .theme(theme)
                    .spacing(18, 14)
                    .label(Label::themed("name", "Layers").tone(LabelTone::Heading))
                    .scroll_area(tree_view("tree", 430, 10, 0, Some(3), |i| TreeRow {
                        key: i as u64,
                        level: if [0, 6].contains(&i) { 0 } else { 1 },
                        label: [
                            "Artboard", "Header", "Scale", "Dial", "Pointer", "Caption", "Layout",
                            "Baseline", "Columns", "Guides",
                        ][i]
                            .into(),
                        expanded: [0, 6].contains(&i).then_some(true),
                    }))),
                Region::Group { group: 3, .. } => {
                    View::new(b)
                        .unwrap()
                        .grid(&mut self.s, 28, p.border_subtle.opacity(100));
                    let col = if dark { MINT } else { TEAL };
                    self.s
                        .shadow(Rect::new(343, 227, 480, 396), b, 32, 24, Color(0, 0, 0, 35));
                    self.s
                        .rounded_rect(Rect::new(343, 224, 480, 396), b, 32, p.background);
                    let mut canvas = Canvas::new(&mut self.s, b, 1.).unwrap();
                    for (end, color) in [(4.72, p.border_subtle), (3.49, col)] {
                        canvas
                            .draw(
                                &Path::arc([583., 416.], [130.; 2], 2.355, end).unwrap(),
                                Ink::Stroke(Stroke::new(18.)),
                                color,
                            )
                            .unwrap()
                    }
                    self.label(531, 373, 52, p.foreground, "74%");
                    self.label(540, 445, 16, p.muted, "Input level");
                    View::new(b).unwrap().selection(
                        &mut self.s,
                        Rect::new(425, 260, 316, 300),
                        col,
                    );
                }
                _ => self.inspector("Dial", dark),
            }
        }
    }
    #[cfg(feature = "viewport-3d")]
    fn surface(&mut self, v: viewport::Viewport) {
        self.header(
            "Field analysis   /   Sample 07",
            "Surface elevation",
            "96 × 96      /      18,050 triangles",
        );
        let p = self.p;
        let b = Rect::new(0, 111, 931, 643);
        self.s.viewport(b, b, v).unwrap();
        self.pill(30, 137, 160, MINT, "Perspective");
        self.ui(Column::new("panel", Rect::new(931, 111, 349, 643))
            .theme(Theme::dark())
            .spacing(26, 20)
            .label(Label::themed("title", "Viewport").tone(LabelTone::Heading))
            .slider(Slider::new(
                "rotation",
                "Orbit (degrees)",
                37,
                -180..=180,
                1,
            ))
            .slider(Slider::new("pitch", "Elevation (degrees)", 32, -89..=89, 1))
            .slider(Slider::new("ambient", "Ambient light (%)", 38, 0..=100, 1))
            .separator(Separator::new("divider"))
            .label(Label::themed("scale", "Height scale")));
        for i in 0..290 {
            let t = i as f32 / 289.;
            self.block(Rect::new(957 + i, 482, 1, 18), surface_color(t))
        }
        self.label(957, 511, 14, p.muted, "−0.40");
        self.label(1202, 511, 14, p.muted, "+0.50")
    }
}
#[cfg(feature = "viewport-3d")]
fn surface_color(t: f32) -> Color {
    let a = Color::rgb(54, 65, 153);
    let b = Color::rgb(38, 206, 186);
    let c = Color::rgb(255, 196, 96);
    if t < 0.5 {
        a.mix(b, (t * 510.) as u8)
    } else {
        b.mix(c, ((t - 0.5) * 510.) as u8)
    }
}
#[cfg(feature = "viewport-3d")]
fn surface(phase: f32) -> viewport::Viewport {
    let mut view = viewport::Viewport::new(
        viewport::Geometry::surface(96, 96, |x, z| {
            let (u, v) = (x as f32 / 95. - 0.5, z as f32 / 95. - 0.5);
            let y = 0.44 * (-22. * (u * u + v * v)).exp()
                + 0.22 * (10. * u + phase).sin() * (8. * v).cos()
                - 0.14;
            (y, surface_color((y + 0.4) / 0.9))
        })
        .unwrap(),
    );
    view.grid = 24;
    view.camera.distance = 3.15;
    view.camera.target[1] = -0.14;
    view
}
fn font() -> TextEngine {
    TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )
    .unwrap()
}
fn sheet(f: &mut TextEngine, i: usize) -> Sheet<'_> {
    let mut p = if [1, 4, 5, 8, 9].contains(&i) {
        Theme::dark().colors
    } else {
        Theme::light().colors
    };
    if i == 8 {
        p.surface = Color::rgb(29, 41, 46);
        p.background = Color::rgb(18, 30, 35);
        p.primary = MINT;
        p.on_primary = p.background;
        p.border_subtle = Color::rgb(53, 69, 76);
        p.accent = MINT;
    }
    Sheet {
        s: Scene::default(),
        f,
        p,
    }
}
fn scene(f: &mut TextEngine, i: usize) -> Scene {
    let start = Instant::now();
    let mut sheet = sheet(f, i);
    match i {
        0 | 1 => sheet.chart(i == 1),
        2 => sheet.heat(),
        3 => sheet.vector(),
        4 => sheet.timeline(),
        5 => sheet.graph(),
        6 => sheet.sampling(),
        7 | 8 => sheet.workspace(i == 8),
        _ => unreachable!(),
    }
    eprintln!(
        "prepare {} us={} commands={} glyphs={:?}",
        NAMES[i],
        start.elapsed().as_micros(),
        lutara_core::internal::scene_paint(&sheet.s).len(),
        sheet.f.mask_stats()
    );
    sheet.s
}
fn directory(domain: &str) -> std::path::PathBuf {
    crate::capture_isolation::require_capture_dir("LUTARA_CAPTURE_DIR", domain, "phase4ebc")
        .unwrap()
}
#[cfg(feature = "cpu-headless")]
#[test]
#[ignore = "explicit visual qualification"]
fn cpu() {
    let mut f = font();
    let mut surface = CpuSurface::new(1280, 800).unwrap();
    let dir = directory("cpu");
    for (i, name) in NAMES.iter().enumerate() {
        let s = scene(&mut f, i);
        let mut first = Vec::new();
        for k in 0..4 {
            let t = Instant::now();
            surface.render(&s);
            eprintln!("cpu {name} {k} us={}", t.elapsed().as_micros());
            if k == 0 {
                first.extend_from_slice(surface.rgba())
            } else {
                assert!(first == surface.rgba())
            }
        }
        surface
            .write_ppm(std::fs::File::create(dir.join(format!("{name}.ppm"))).unwrap())
            .unwrap()
    }
    crate::capture_isolation::write_capture_manifest(&dir).unwrap();
}
#[cfg(feature = "viewport-3d")]
#[test]
#[ignore = "explicit Vulkan surface and visualization qualification"]
fn gpu() {
    let slug = crate::capture_isolation::gpu_adapter_slug();
    let dir = directory(&slug);
    let mut f = font();
    let mut gpu = lutara_render_gpu::offscreen::OffscreenRenderer::qualification().unwrap();
    let mut cap = gpu.capture(1280, 800);
    let mut capture = |name: &str, s: &Scene| {
        gpu.invalidate_scene();
        let mut first = Vec::new();
        for k in 0..4 {
            let mut bytes = Vec::new();
            let t = Instant::now();
            cap.write_ppm_vec(&mut gpu, s, &dir.join(name), &mut bytes)
                .unwrap();
            eprintln!(
                "gpu {name} {k} us={} stats={:?}",
                t.elapsed().as_micros(),
                gpu.viewport_stats()
            );
            if k == 0 {
                first = bytes
            } else {
                assert!(bytes == first)
            }
        }
        if name == "check_resize" {
            let rgb = &first[first.len() - 1280 * 800 * 3..];
            for (x, y, color) in [
                (102, 84, TEAL),
                (242, 211, BLUE),
                (111, 88, Color::rgb(24, 28, 36)),
            ] {
                let j = (y * 1280 + x) * 3;
                assert_eq!(&rgb[j..j + 3], &[color.0, color.1, color.2])
            }
        }
        if !name.starts_with("check") {
            std::fs::write(dir.join(format!("{name}.ppm")), first).unwrap()
        }
        gpu.viewport_stats()
    };
    for (i, name) in NAMES.iter().enumerate() {
        assert!(capture(name, &scene(&mut f, i)).is_none())
    }
    let mut v = surface(0.);
    let mut h = sheet(&mut f, 9);
    h.surface(v.clone());
    let old = capture("surface", &h.s).unwrap();
    assert_eq!(old.renders, 1);
    assert!(old.bytes < 40 * 1024 * 1024);
    v.camera.orbit(0.3, 0.);
    let mut h = sheet(&mut f, 9);
    h.surface(v);
    let fresh = capture("check_orbit", &h.s).unwrap();
    assert_eq!(fresh.mesh_upload, old.mesh_upload);
    assert_eq!(fresh.uniform_upload - old.uniform_upload, 96);
    let mut h = sheet(&mut f, 9);
    h.surface(surface(1.));
    assert!(capture("check_update", &h.s).unwrap().mesh_upload > old.mesh_upload);
    let camera = surface(0.);
    for (i, width) in [413, 701, 413].into_iter().enumerate() {
        let mut s = Scene::default();
        s.rect(FRAME, FRAME, TEAL);
        s.viewport(
            Rect::new(100, 80, width, 400),
            Rect::new(104, 82, width - 20, 370),
            camera.clone(),
        )
        .unwrap();
        s.rect(Rect::new(230, 200, 100, 100), FRAME, BLUE);
        let t = capture("check_resize", &s).unwrap();
        assert_eq!(t.resizes, 2 + i as u64);
    }
    let mut s = Scene::default();
    s.rect(FRAME, FRAME, TEAL);
    assert!(capture("check_release", &s).is_none());
    crate::capture_isolation::write_capture_manifest(&dir).unwrap();
}

/// Synthetic 1 kHz input in two batches per display tick. No wall-clock timer,
/// resampling of measurement values, or work requested by the renderer.
#[cfg(feature = "cpu-headless")]
#[test]
fn streaming_cost() {
    let b = Rect::new(0, 0, 640, 240);
    let mut surface = CpuSurface::new(640, 240).unwrap();
    let mut channels = [Stream::new(1000).unwrap(), Stream::new(1000).unwrap()];
    let mut prep = Vec::new();
    let mut raster = Vec::new();
    let mut max_mask = 0;
    for tick in 0..120 {
        let mut scene = Scene::default();
        let start = Instant::now();
        let end = (tick + 1) * 1000 / 60;
        let mut c = Canvas::new(&mut scene, b, 1.).unwrap();
        let chart = Chart::new(
            b,
            Axis::new(end as f64 - 1000., end as f64).unwrap(),
            Axis::new(-1.1, 1.1).unwrap(),
        )
        .unwrap();
        for (j, s) in channels.iter_mut().enumerate() {
            let begin = tick * 1000 / 60;
            let count = end - begin;
            let batch: [Point; 17] = std::array::from_fn(|i| {
                let x = (begin + i) as f64;
                [x, (x * 0.03 + j as f64).sin()]
            });
            assert_eq!(s.append(&batch[..8]) + s.append(&batch[8..count]), count);
            assert!(s.take_dirty() && !s.take_dirty());
            chart
                .trace(&mut c, s, Trace::line([BLUE, TEAL][j]))
                .unwrap();
        }
        max_mask = max_mask.max(c.bytes());
        prep.push(start.elapsed().as_micros());
        let t = Instant::now();
        surface.render(&scene);
        raster.push(t.elapsed().as_micros());
    }
    assert!(
        channels
            .iter()
            .all(|s| s.len() == 1000 && s.sample(0)[0] == 1000.)
    );
    prep.sort_unstable();
    raster.sort_unstable();
    eprintln!(
        "120 ticks x 2 channels prep_us_p50_p95={} {} raster_us_p50_p95={} {} max_bytes={max_mask}",
        prep[59], prep[113], raster[59], raster[113]
    );
}
