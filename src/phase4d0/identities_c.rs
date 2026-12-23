use super::*;

pub(super) fn scene_09_futuristic_expressive(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
    let void = Color::rgb(6, 9, 18);
    let deck = Color::rgb(12, 17, 32);
    let cyan = Color::rgb(34, 232, 255);
    let magenta = Color::rgb(244, 62, 182);
    let lime = Color::rgb(98, 255, 152);
    let fg = Color::rgb(234, 248, 255);
    let muted = Color::rgb(128, 162, 194);

    let theme = Theme::dark()
        .surfaces(void, deck, Color::rgb(18, 26, 48))
        .ink(fg, muted)
        .borders(cyan.opacity(160), Color::rgb(30, 52, 88), cyan)
        .accent(cyan, void)
        .radii(18, 14, 16);

    let mono_hdr = fonts.mono(13, cyan);
    let mono_big = fonts.mono(24, fg).bold();
    let mono_mag = fonts.mono(12, magenta);

    let pill_cyan = ButtonStyle::new()
        .fill(Color::rgb(12, 42, 62))
        .foreground(cyan)
        .border(cyan)
        .border_width(2)
        .radius(20)
        .padding(18, 8)
        .shadow(0);
    let pill_mag = ButtonStyle::new()
        .fill(Color::rgb(56, 16, 48))
        .foreground(Color::rgb(255, 170, 228))
        .border(magenta)
        .border_width(2)
        .radius(20)
        .padding(18, 8)
        .shadow(0);

    let node_pill = |key: &'static str, lbl: &'static str, accent: Color| {
        Button::themed(key, lbl)
            .icon_from_provider(icons, "bolt")
            .icon_style(IconStyle::new().size(13).color(accent))
            .style(
                ButtonStyle::new()
                    .fill(Color::rgb(14, 22, 42))
                    .foreground(fg)
                    .border(accent)
                    .radius(14)
                    .padding(10, 5)
                    .shadow(0),
            )
            .text_style(fonts.mono(11, fg))
    };

    let view = Column::new("sci_root", FRAME)
        .theme(theme)
        .spacing(24, 16)
        // Expressive aurora Mesh header card
        .card(
            Card::new(
                "Orbital Deck",
                Column::nested("sci_hdr_c").spacing(0, 0).row(
                    Row::new("sci_hdr")
                        .align(Align::Center)
                        .justify(Justify::Between)
                        .spacing(16, 12)
                        .row(
                            Row::new("sci_brand")
                                .align(Align::Center)
                                .spacing(0, 12)
                                .icon(
                                    Icon::from_provider("sci_rad", "", icons, "radar")
                                        .unwrap()
                                        .size(26)
                                        .color(cyan)
                                        .rotation(25.0),
                                )
                                .width(Width::Fixed(30))
                                .column(
                                    Column::nested("sb_col")
                                        .spacing(0, 2)
                                        .label(Label::new("sb_t", "HYPERION // ORBITAL TELEMETRY DECK", fonts.bold(19, fg)))
                                        .label(Label::new("sb_s", "CUSTOM RADIAL LAYOUT · ELECTRIC FIELD · GLOW ACCENTS · ROTATED VECTOR GLYPHS", mono_hdr)),
                                ),
                        )
                        .row(
                            Row::new("sci_btns")
                                .spacing(0, 10)
                                .button(Button::themed("sb_ovr", "OVERDRIVE").style(pill_mag).text_style(mono_mag))
                                .width(Width::Content)
                                .button(Button::themed("sb_eng", "LOCK ORBIT").style(pill_cyan).text_style(mono_hdr))
                                .width(Width::Content),
                        )
                        .width(Width::Content),
                ),
            )
            .accent(Mesh::new([
                Color::rgb(12, 34, 64),
                Color::rgb(46, 18, 68),
                Color::rgb(14, 24, 52),
                Color::rgb(10, 42, 62),
            ]))
            .accent(Glow::soft().color(cyan).radius(14.0).intensity(0.65))
            .style(CardStyle::new().fill(deck).border(cyan.opacity(150)).radius(14)),
        )
        .row(
            Row::new("sci_body")
                .spacing(0, 20)
                // Left: CustomLayout orbital radial ring + custom radar scope!
                .card(
                    Card::new(
                        "Orbital Array",
                        Column::nested("orb_col")
                            .spacing(16, 10)
                            .label(Label::new("orb_k", "CUSTOMLAYOUT — POLAR NODE TOPOLOGY", mono_hdr))
                            .stack(
                                Stack::new("radar_stack")
                                    .height(410)
                                    .custom(
                                        Custom::graphic("radar_bg", "Orbital Radar Rings", 540, 400)
                                            .paint(move |ctx| {
                                                let [l, t, r, b] = ctx.bounds.edges();
                                                let cx = (l + r) / 2;
                                                let cy = (t + b) / 2;
                                                ctx.scene.rounded_rect(ctx.bounds, ctx.clip, 12, Color::rgb(8, 12, 24));
                                                // Concentric orbital rings
                                                for (rad, alpha) in [(160, 48u8), (112, 68), (64, 96)] {
                                                    let rr = Rect::new(cx - rad, cy - rad, rad * 2, rad * 2);
                                                    ctx.scene.rounded_rect(rr, ctx.clip, rad as u8, cyan.opacity(alpha));
                                                    ctx.scene.rounded_rect(
                                                        Rect::new(cx - rad + 1, cy - rad + 1, rad * 2 - 2, rad * 2 - 2),
                                                        ctx.clip,
                                                        (rad - 1) as u8,
                                                        Color::rgb(8, 12, 24),
                                                    );
                                                }
                                                ctx.scene.rect(Rect::new(cx - 170, cy, 340, 1), ctx.clip, cyan.opacity(40));
                                                ctx.scene.rect(Rect::new(cx, cy - 170, 1, 340), ctx.clip, cyan.opacity(40));
                                                ctx.scene.rounded_rect(Rect::new(cx - 12, cy - 12, 24, 24), ctx.clip, 12, magenta);
                                                ctx.scene.rounded_rect(Rect::new(cx - 6, cy - 6, 12, 12), ctx.clip, 6, fg);
                                                Ok(())
                                            }),
                                    )
                                    .custom_layout(
                                        CustomLayout::new("radial_nodes", |content, sizes| {
                                            let [_, _, cw, ch] = content.edges();
                                            let cx = cw / 2;
                                            let cy = ch / 2;
                                            let radius = 136.0_f32;
                                            let n = sizes.len().max(1) as f32;
                                            sizes
                                                .iter()
                                                .enumerate()
                                                .map(|(i, &(w, h))| {
                                                    let ang = (i as f32) * std::f32::consts::TAU / n - std::f32::consts::FRAC_PI_2;
                                                    let bw = w.max(94);
                                                    let bh = h.max(30);
                                                    let x = cx + (radius * ang.cos()).round() as i32 - bw / 2;
                                                    let y = cy + (radius * ang.sin()).round() as i32 - bh / 2;
                                                    Rect::new(x.clamp(4, (cw - bw - 4).max(4)), y.clamp(4, (ch - bh - 4).max(4)), bw, bh)
                                                })
                                                .collect()
                                        })
                                        .height(400)
                                        .button(node_pill("nd0", "SAT-01", cyan))
                                        .button(node_pill("nd1", "SAT-02", lime))
                                        .button(node_pill("nd2", "SAT-03", magenta))
                                        .button(node_pill("nd3", "SAT-04", cyan))
                                        .button(node_pill("nd4", "SAT-05", lime))
                                        .button(node_pill("nd5", "SAT-06", magenta)),
                                    ),
                            )
                            .label(Label::new("orb_f", "Every orbital pill is a real interactive button placed via CustomLayout::new()", fonts.mono(11, muted))),
                    )
                    .accent(Glow::soft().color(cyan).radius(12.0).intensity(0.45))
                    .style(CardStyle::new().fill(deck).border(Color::rgb(36, 76, 118)).radius(14)),
                )
                .width(Width::flex(560))
                // Right: Electric alert module + telemetry sliders
                .column(
                    Column::nested("sci_right")
                        .spacing(0, 16)
                        .card(
                            Card::new(
                                "Plasma Core",
                                Column::nested("core_box")
                                    .spacing(18, 10)
                                    .label(Label::new("pc_k", "ACTIVE CONTAINMENT // ELECTRIC FIELD", mono_mag))
                                    .row(
                                        Row::new("pc_vals")
                                            .justify(Justify::Between)
                                            .label(Label::new("pc_v1", "98.4 GW", mono_big))
                                            .badge(Badge::new("pc_b", "NOMINAL").variant(BadgeVariant::Success).width(102))
                                            .width(Width::Fixed(104)),
                                    )
                                    .progress_bar(ProgressBar::new("pc_p", "Flux Stability", 94))
                                    .slider(Slider::new("pc_s1", "Field Harmonics", 76, 0..=100, 2).accent(magenta))
                                    .slider(Slider::new("pc_s2", "Coolant Flow", 88, 0..=100, 2).accent(cyan)),
                            )
                            .accent(Electric::charged().colors(cyan, magenta))
                            .style(CardStyle::new().fill(deck).border(magenta.opacity(150)).radius(14)),
                        )
                        .card(
                            Card::new(
                                "Vector Glyphs & Switches",
                                Column::nested("vec_box")
                                    .spacing(18, 10)
                                    .label(Label::new("vg_k", "RUNTIME ICON ROTATION & COLOR", mono_hdr))
                                    .row(
                                        Row::new("rot_icons")
                                            .spacing(0, 16)
                                            .icon(Icon::from_provider("ri1", "0°", icons, "diamond").unwrap().size(22).color(cyan))
                                            .icon(Icon::from_provider("ri2", "45°", icons, "diamond").unwrap().size(22).color(magenta).rotation(45.0))
                                            .icon(Icon::from_provider("ri3", "90°", icons, "bolt").unwrap().size(22).color(lime).rotation(90.0)),
                                    )
                                    .switch(Switch::new("sw_e1", "Vector Shielding", true).accent(cyan, void))
                                    .switch(Switch::new("sw_e2", "Pulse Telemetry", true).accent(magenta, void)),
                            )
                            .accent(Glow::soft().color(magenta).radius(12.0).intensity(0.45))
                            .style(CardStyle::new().fill(deck).border(Color::rgb(68, 42, 94)).radius(14)),
                        ),
                )
                .width(Width::Fixed(520)),
        );

    render_ui(fonts, void, view)
}

// =============================================================================
// 10. Fully Application-Specific — Bespoke Hardware Modular Synthesizer Rack
// =============================================================================
pub(super) fn scene_10_custom_synth_rack(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
    let chassis = Color::rgb(20, 21, 24);
    let faceplate = Color::rgb(31, 33, 38);
    let slot_well = Color::rgb(13, 14, 17);
    let orange = Color::rgb(248, 126, 40);
    let amber = Color::rgb(245, 192, 54);
    let mint = Color::rgb(52, 232, 164);
    let red = Color::rgb(240, 62, 66);
    let silkscreen = Color::rgb(226, 228, 234);
    let silk_dim = Color::rgb(138, 144, 156);
    let seam = Color::rgb(54, 58, 68);

    let theme = Theme::dark()
        .surfaces(chassis, faceplate, Color::rgb(42, 45, 52))
        .ink(silkscreen, silk_dim)
        .borders(seam, Color::rgb(44, 48, 56), orange)
        .accent(orange, chassis)
        .radii(4, 6, 8);

    let mono_silk = fonts.mono(11, silk_dim);
    let mono_val = fonts.mono(12, amber);

    // Bespoke hardware rotary knob via Custom::paint (zero framework knob widget!)
    let rotary_knob =
        |key: &'static str, label: &'static str, norm: f32, readout: &'static str, led: Color| {
            Custom::new(key, label)
                .role(Role::Slider)
                .size(104, 118)
                .value(readout)
                .cursor(CursorIcon::Grab)
                .paint(move |ctx| {
                    let [l, t, r, _] = ctx.bounds.edges();
                    let cx = (l + r) / 2;
                    let cy = t + 54;
                    // Silkscreen top label (clean clearance above LED ring)
                    ctx.text.append_text_centered(
                        ctx.scene,
                        ctx.label,
                        TextStyle::new(10, silk_dim),
                        Rect::new(l, t, r - l, 16),
                        ctx.clip,
                    )?;
                    // Outer LED arc ticks (270 degree sweep from 135° to 405°)
                    let steps = 15;
                    let active_steps =
                        ((norm.clamp(0.0, 1.0) * steps as f32).round() as i32).max(1);
                    for s in 0..=steps {
                        let frac = s as f32 / steps as f32;
                        let ang = (135.0 + frac * 270.0).to_radians();
                        let rx = cx + (28.0 * ang.cos()).round() as i32;
                        let ry = cy + (28.0 * ang.sin()).round() as i32;
                        let c = if s <= active_steps {
                            led
                        } else {
                            Color::rgb(52, 56, 66)
                        };
                        ctx.scene
                            .rounded_rect(Rect::new(rx - 2, ry - 2, 4, 4), ctx.clip, 2, c);
                    }
                    // Knurled aluminum knob body
                    ctx.scene.shadow(
                        Rect::new(cx - 20, cy - 18, 40, 40),
                        ctx.clip,
                        20,
                        8,
                        Color(0, 0, 0, 140),
                    );
                    ctx.scene.rounded_rect(
                        Rect::new(cx - 20, cy - 20, 40, 40),
                        ctx.clip,
                        20,
                        Color::rgb(68, 72, 82),
                    );
                    ctx.scene.rounded_rect(
                        Rect::new(cx - 18, cy - 18, 36, 36),
                        ctx.clip,
                        18,
                        Color::rgb(26, 28, 33),
                    );
                    ctx.scene.rounded_rect(
                        Rect::new(cx - 15, cy - 15, 30, 30),
                        ctx.clip,
                        15,
                        Color::rgb(38, 41, 48),
                    );
                    // Glowing pointer notch
                    let p_ang = (135.0 + norm.clamp(0.0, 1.0) * 270.0).to_radians();
                    for d in 4..=13 {
                        let px = cx + (d as f32 * p_ang.cos()).round() as i32;
                        let py = cy + (d as f32 * p_ang.sin()).round() as i32;
                        ctx.scene
                            .rounded_rect(Rect::new(px - 1, py - 1, 3, 3), ctx.clip, 1, led);
                    }
                    // Numeric readout underneath
                    if let Some(v) = ctx.value {
                        ctx.text.append_text_centered(
                            ctx.scene,
                            v,
                            TextStyle::new(11, silkscreen),
                            Rect::new(l, cy + 36, r - l, 18),
                            ctx.clip,
                        )?;
                    }
                    Ok(())
                })
        };

    // 12-segment LED stereo VU meter via Custom::paint
    let vu_meter = |key: &'static str, label: &'static str, level_l: i32, level_r: i32| {
        Custom::graphic(key, label, 64, 198).paint(move |ctx| {
            let [l, t, r, b] = ctx.bounds.edges();
            ctx.scene.rounded_rect(ctx.bounds, ctx.clip, 4, slot_well);
            let segs = 12;
            let seg_h = ((b - t - 26) / segs).max(6);
            for (ch_i, lvl) in [level_l, level_r].into_iter().enumerate() {
                let x = l + 10 + (ch_i as i32) * 24;
                for s in 0..segs {
                    let from_bot = segs - 1 - s;
                    let y = t + 8 + s * seg_h;
                    let lit = from_bot < lvl;
                    let col = if from_bot >= 10 {
                        if lit { red } else { Color::rgb(52, 22, 24) }
                    } else if from_bot >= 7 {
                        if lit { amber } else { Color::rgb(52, 42, 18) }
                    } else if lit {
                        mint
                    } else {
                        Color::rgb(18, 46, 36)
                    };
                    ctx.scene
                        .rounded_rect(Rect::new(x, y, 18, seg_h - 3), ctx.clip, 2, col);
                }
            }
            ctx.text.append_text_centered(
                ctx.scene,
                "L   R",
                TextStyle::new(10, silk_dim),
                Rect::new(l, b - 18, r - l, 16),
                ctx.clip,
            )?;
            Ok(())
        })
    };

    // Step-sequencer illuminated tactile pad
    let seq_pad = |idx: usize, active: bool, current: bool| {
        let key: &'static str = match idx {
            0 => "p0",
            1 => "p1",
            2 => "p2",
            3 => "p3",
            4 => "p4",
            5 => "p5",
            6 => "p6",
            7 => "p7",
            8 => "p8",
            9 => "p9",
            10 => "p10",
            11 => "p11",
            12 => "p12",
            13 => "p13",
            14 => "p14",
            _ => "p15",
        };
        Custom::new(key, format!("Step {}", idx + 1))
            .role(Role::Switch)
            .checked(active)
            .size(62, 58)
            .paint(move |ctx| {
                let [l, t, r, b] = ctx.bounds.edges();
                let bw = r - l;
                let bh = b - t;
                let border_c = if current {
                    amber
                } else if active {
                    orange
                } else {
                    seam
                };
                let fill_c = if active {
                    Color::rgb(56, 34, 22)
                } else {
                    Color::rgb(24, 26, 31)
                };
                ctx.scene.rounded_rect(ctx.bounds, ctx.clip, 5, border_c);
                ctx.scene.rounded_rect(
                    Rect::new(l + 1, t + 1, (bw - 2).max(1), (bh - 2).max(1)),
                    ctx.clip,
                    4,
                    fill_c,
                );
                // Top tactile LED slit
                let led_c = if current {
                    amber
                } else if active {
                    orange
                } else {
                    Color::rgb(48, 52, 62)
                };
                ctx.scene.rounded_rect(
                    Rect::new(l + 10, t + 8, (bw - 20).max(8), 5),
                    ctx.clip,
                    2,
                    led_c,
                );
                ctx.text.append_text_centered(
                    ctx.scene,
                    &format!("{:02}", idx + 1),
                    TextStyle::new(11, if active { silkscreen } else { silk_dim }),
                    Rect::new(l, b - 24, bw, 18),
                    ctx.clip,
                )?;
                Ok(())
            })
    };

    // Patchbay 3.5mm jack socket
    let jack = |key: &'static str, lbl: &'static str, ring: Color| {
        Custom::new(key, lbl)
            .size(64, 54)
            .cursor(CursorIcon::Crosshair)
            .paint(move |ctx| {
                let [l, t, r, _] = ctx.bounds.edges();
                let cx = (l + r) / 2;
                let cy = t + 20;
                ctx.scene
                    .rounded_rect(Rect::new(cx - 14, cy - 14, 28, 28), ctx.clip, 14, ring);
                ctx.scene.rounded_rect(
                    Rect::new(cx - 10, cy - 10, 20, 20),
                    ctx.clip,
                    10,
                    Color::rgb(168, 174, 186),
                );
                ctx.scene.rounded_rect(
                    Rect::new(cx - 6, cy - 6, 12, 12),
                    ctx.clip,
                    6,
                    Color::rgb(8, 9, 12),
                );
                ctx.text.append_text_centered(
                    ctx.scene,
                    ctx.label,
                    TextStyle::new(10, silk_dim),
                    Rect::new(l, cy + 18, r - l, 16),
                    ctx.clip,
                )?;
                Ok(())
            })
    };

    let wave_btn = |key: &'static str, ic: &str, active: bool| {
        let st = if active {
            ButtonStyle::new()
                .fill(Color::rgb(62, 34, 18))
                .foreground(orange)
                .border(orange)
                .radius(4)
                .padding(10, 6)
                .shadow(0)
        } else {
            ButtonStyle::new()
                .fill(Color::rgb(22, 24, 28))
                .foreground(silk_dim)
                .border(seam)
                .radius(4)
                .padding(10, 6)
                .shadow(0)
        };
        Button::themed(key, "")
            .icon_from_provider(icons, ic)
            .style(st)
    };

    let mut seq_layout = CustomLayout::new("seq_grid", |content, sizes| {
        let [_, _, cw, _] = content.edges();
        let cols = 16;
        let gap = 6;
        let cell_w = ((cw - gap * (cols - 1)) / cols).max(32);
        sizes
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let x = (i as i32) * (cell_w + gap);
                Rect::new(x, 0, cell_w, 58)
            })
            .collect()
    })
    .height(60);

    let pattern = [
        true, false, false, true, false, false, true, false, true, false, true, false, false, true,
        false, true,
    ];
    for (i, &on) in pattern.iter().enumerate() {
        seq_layout = seq_layout.custom(seq_pad(i, on, i == 6));
    }

    let view = Column::new("synth_root", FRAME)
        .theme(theme)
        .spacing(16, 12)
        // Rack top bezel bar
        .card(
            Card::new(
                "Rack Header",
                Column::nested("rack_hdr_c").spacing(0, 0).row(
                    Row::new("rack_hdr")
                        .align(Align::Center)
                        .justify(Justify::Between)
                        .spacing(14, 10)
                        .row(
                            Row::new("r_brand")
                                .align(Align::Center)
                                .spacing(0, 12)
                                .label(Label::new(
                                    "rb_n",
                                    "K-808 MODULAR POLY-SYNTH",
                                    fonts.bold(17, silkscreen),
                                ))
                                .badge(
                                    Badge::new("rb_bpm", "124.0 BPM")
                                        .variant(BadgeVariant::Warning)
                                        .width(92),
                                )
                                .width(Width::Fixed(94))
                                .badge(
                                    Badge::new("rb_key", "F# MINOR")
                                        .variant(BadgeVariant::Neutral)
                                        .width(88),
                                )
                                .width(Width::Fixed(90)),
                        )
                        .row(
                            Row::new("r_trans")
                                .spacing(0, 8)
                                .button(
                                    Button::themed("play", "RUN").icon(IconKind::Play).style(
                                        ButtonStyle::new()
                                            .fill(mint)
                                            .foreground(chassis)
                                            .radius(4)
                                            .padding(14, 6)
                                            .shadow(0),
                                    ),
                                )
                                .width(Width::Content)
                                .button(
                                    Button::themed("stop", "HOLD").icon(IconKind::Pause).style(
                                        ButtonStyle::new()
                                            .fill(Color::rgb(42, 45, 52))
                                            .foreground(silkscreen)
                                            .border(seam)
                                            .radius(4)
                                            .padding(14, 6)
                                            .shadow(0),
                                    ),
                                )
                                .width(Width::Content),
                        )
                        .width(Width::Content),
                ),
            )
            .style(
                CardStyle::new()
                    .fill(faceplate)
                    .border(seam)
                    .radius(6)
                    .padding(8),
            ),
        )
        // Main modular rack modules: VCO | VCF + Scope | ENV + Patchbay | Output VU
        .row(
            Row::new("rack_modules")
                .spacing(0, 12)
                // Module 1: Dual Oscillator (VCO)
                .card(
                    Card::new(
                        "VCO Module",
                        Column::nested("vco")
                            .spacing(14, 12)
                            .label(Label::new("vco_h", "01 // DUAL VCO", mono_silk))
                            .row(
                                Row::new("wave_sel")
                                    .spacing(0, 6)
                                    .button(wave_btn("w_sin", "sine", false))
                                    .button(wave_btn("w_saw", "saw", true))
                                    .button(wave_btn("w_sqr", "square", false))
                                    .button(wave_btn("w_tri", "tri", false)),
                            )
                            .row(
                                Row::new("vco_k1")
                                    .spacing(0, 8)
                                    .custom(rotary_knob("k_pitch", "TUNE", 0.50, "440 Hz", orange))
                                    .custom(rotary_knob("k_det", "DETUNE", 0.34, "+12 ct", orange)),
                            )
                            .row(
                                Row::new("vco_k2")
                                    .spacing(0, 8)
                                    .custom(rotary_knob("k_pw", "PULSE W", 0.62, "62 %", amber))
                                    .custom(rotary_knob("k_sub", "SUB OCT", 0.45, "-6 dB", amber)),
                            ),
                    )
                    .style(CardStyle::new().fill(faceplate).border(seam).radius(6)),
                )
                .width(Width::Fixed(264))
                // Module 2: Ladder Filter + Live Phosphor Oscilloscope
                .card(
                    Card::new(
                        "VCF & Scope",
                        Column::nested("vcf")
                            .spacing(14, 12)
                            .row(
                                Row::new("vcf_hdr")
                                    .justify(Justify::Between)
                                    .label(Label::new(
                                        "vcf_h",
                                        "02 // 24dB LADDER FILTER & SCOPE",
                                        mono_silk,
                                    ))
                                    .label(Label::new("vcf_m", "LPF · ANALOG SAT", mono_val)),
                            )
                            .custom(
                                Custom::graphic(
                                    "synth_scope",
                                    "Phosphor Waveform Display",
                                    420,
                                    148,
                                )
                                .paint(move |ctx| {
                                    let [l, t, r, b] = ctx.bounds.edges();
                                    let w = r - l;
                                    let h = b - t;
                                    ctx.scene.rounded_rect(ctx.bounds, ctx.clip, 6, slot_well);
                                    ctx.scene.rect(
                                        Rect::new(l + 8, t + h / 2, w - 16, 1),
                                        ctx.clip,
                                        Color::rgb(26, 48, 40),
                                    );
                                    // Warm phosphor saw+resonant filter waveform
                                    for x in 8..(w - 8) {
                                        let u = (x - 8) as f32 / (w - 16).max(1) as f32;
                                        let saw = 1.0 - 2.0 * (u * 3.0).fract();
                                        let ring = 0.32
                                            * (u * 42.0).sin()
                                            * (-3.0 * (u * 3.0).fract()).exp();
                                        let y = t + h / 2
                                            - ((saw * 0.58 + ring) * (h as f32 * 0.40)) as i32;
                                        ctx.scene.rect(
                                            Rect::new(l + x, y - 1, 2, 4),
                                            ctx.clip,
                                            mint.opacity(80),
                                        );
                                        ctx.scene.rect(Rect::new(l + x, y, 2, 2), ctx.clip, mint);
                                    }
                                    Ok(())
                                }),
                            )
                            .row(
                                Row::new("vcf_knobs")
                                    .spacing(0, 10)
                                    .custom(rotary_knob("k_cut", "CUTOFF", 0.72, "3.4 kHz", mint))
                                    .custom(rotary_knob("k_res", "RESONANCE", 0.64, "64 %", mint))
                                    .custom(rotary_knob("k_drv", "DRIVE", 0.48, "+4.8 dB", orange))
                                    .custom(rotary_knob("k_env", "ENV AMT", 0.58, "+58 %", amber)),
                            ),
                    )
                    .style(CardStyle::new().fill(faceplate).border(seam).radius(6)),
                )
                .width(Width::flex(440))
                // Module 3: Patchbay & Modulation
                .card(
                    Card::new(
                        "Patchbay",
                        Column::nested("patch")
                            .spacing(14, 10)
                            .label(Label::new("pt_h", "03 // CV PATCHBAY", mono_silk))
                            .row(
                                Row::new("pj1")
                                    .spacing(0, 6)
                                    .custom(jack("j1", "V/OCT", orange))
                                    .custom(jack("j2", "GATE", amber))
                                    .custom(jack("j3", "LFO", mint)),
                            )
                            .row(
                                Row::new("pj2")
                                    .spacing(0, 6)
                                    .custom(jack("j4", "CUT CV", mint))
                                    .custom(jack("j5", "FM IN", orange))
                                    .custom(jack("j6", "OUT", silkscreen)),
                            )
                            .separator(Separator::new("psep"))
                            .label(Label::new("pt_m", "MOD MATRIX", mono_silk))
                            .row(
                                Row::new("mod_k")
                                    .spacing(0, 8)
                                    .custom(rotary_knob("k_lfo", "LFO RATE", 0.42, "4.2 Hz", amber))
                                    .custom(rotary_knob(
                                        "k_dly", "TAPE DLY", 0.55, "360 ms", orange,
                                    )),
                            ),
                    )
                    .style(CardStyle::new().fill(faceplate).border(seam).radius(6)),
                )
                .width(Width::Fixed(248))
                // Module 4: Output Stage & Stereo 12-Seg LED VU Meter
                .card(
                    Card::new(
                        "Master Output",
                        Column::nested("out_mod")
                            .spacing(14, 10)
                            .align(Align::Center)
                            .label(Label::new("om_h", "04 // OUT", mono_silk))
                            .custom(vu_meter("vu_main", "Master Stereo VU Meter", 10, 9))
                            .custom(rotary_knob("k_vol", "MASTER", 0.80, "-1.2 dB", red)),
                    )
                    .style(CardStyle::new().fill(faceplate).border(seam).radius(6)),
                )
                .width(Width::Fixed(132)),
        )
        // Bottom full-width 16-step sequencer built via CustomLayout
        .card(
            Card::new(
                "Step Sequencer",
                Column::nested("seq_box")
                    .spacing(14, 8)
                    .row(
                        Row::new("seq_hdr")
                            .justify(Justify::Between)
                            .label(Label::new(
                                "sq_h",
                                "05 // 16-STEP HARDWARE SEQUENCER (CUSTOMLAYOUT + CUSTOM::PAINT)",
                                mono_silk,
                            ))
                            .label(Label::new("sq_p", "STEP 07 / 16 · SWING 54%", mono_val)),
                    )
                    .custom_layout(seq_layout),
            )
            .style(
                CardStyle::new()
                    .fill(faceplate)
                    .border(seam)
                    .radius(6)
                    .padding(10),
            ),
        );

    render_ui(fonts, chassis, view)
}
