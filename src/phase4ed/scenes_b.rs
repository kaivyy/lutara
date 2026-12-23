use super::*;

pub(super) fn scene_07_realtime_waveform(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_08_interactive_heatmap(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_09_vector_editor(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_10_image_editor(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_11_motion_timeline(f: &mut TextEngine) -> Scene {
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
