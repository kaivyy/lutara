use super::*;

pub(super) fn scene_01_flat_minimalist(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
    let paper = Color::rgb(250, 250, 247);
    let ink = Color::rgb(16, 16, 16);
    let muted = Color::rgb(104, 104, 98);
    let rule = Color::rgb(218, 218, 210);
    let vermilion = Color::rgb(214, 52, 34);

    let theme = Theme::light()
        .surfaces(paper, paper, Color::rgb(242, 242, 237))
        .ink(ink, muted)
        .borders(ink, rule, vermilion)
        .accent(ink, paper)
        .radii(0, 0, 0);

    let flat_btn = ButtonStyle::new()
        .fill(paper)
        .foreground(ink)
        .border(ink)
        .border_width(1)
        .hover_fill(ink)
        .hover_foreground(paper)
        .radius(0)
        .shadow(0)
        .padding(16, 8);
    let flat_solid = ButtonStyle::new()
        .fill(ink)
        .foreground(paper)
        .border(ink)
        .border_width(1)
        .radius(0)
        .shadow(0)
        .padding(18, 8);
    let accent_btn = ButtonStyle::new()
        .fill(vermilion)
        .foreground(paper)
        .radius(0)
        .shadow(0)
        .padding(18, 8);

    let h_serif = fonts.serif(34, ink).bold();
    let sub_serif = fonts.serif(20, ink);
    let mono_idx = fonts.mono(12, muted);
    let mono_num = fonts.mono(13, ink);

    let sb_style = ScrollbarStyle::new()
        .track(Color::rgb(242, 242, 237))
        .thumb(ink)
        .width(4)
        .radius(0);

    let view = Column::new("flat_root", FRAME)
        .theme(theme)
        .spacing(36, 20)
        .row(
            Row::new("masthead")
                .align(Align::Center)
                .justify(Justify::Between)
                .label(Label::new("brand", "01 / MONOGRAPH EDITION", mono_num))
                .row(
                    Row::new("nav")
                        .spacing(0, 10)
                        .button(
                            Button::themed("n1", "INDEX")
                                .style(flat_solid)
                                .text_style(fonts.mono(12, paper)),
                        )
                        .width(Width::Content)
                        .button(
                            Button::themed("n2", "ARCHIVE")
                                .style(flat_btn)
                                .text_style(fonts.mono(12, ink)),
                        )
                        .width(Width::Content)
                        .button(
                            Button::themed("n3", "PUBLISH")
                                .icon_from_provider(icons, "arrow_ne")
                                .icon_style(IconStyle::new().size(14).stroke_width(1.8))
                                .style(accent_btn)
                                .text_style(fonts.mono(12, paper)),
                        )
                        .width(Width::Content),
                )
                .width(Width::Content),
        )
        .separator(Separator::new("top_rule"))
        .row(
            Row::new("hero")
                .spacing(0, 40)
                .column(
                    Column::nested("hero_left")
                        .spacing(0, 14)
                        .label(Label::new("issue", "ISSUE 42 — ZERO ORNAMENT", mono_idx))
                        .label(Label::new(
                            "headline",
                            "Typography, Grid & Pure Geometry",
                            h_serif,
                        ))
                        .label(
                            Label::new(
                                "lead",
                                "Zero drop shadows, zero rounded corners, hairline 1px borders, and explicit Swiss typographic scale — built with the exact same Lutara primitives.",
                                TextStyle::new(15, muted),
                            )
                            .wrap(),
                        )
                        .row(
                            Row::new("hero_actions")
                                .spacing(0, 12)
                                .button(
                                    Button::themed("read", "READ MANIFESTO")
                                        .style(flat_solid)
                                        .text_style(fonts.mono(12, paper)),
                                )
                                .width(Width::Content)
                                .button(
                                    Button::themed("spec", "GRID SPEC")
                                        .icon_from_provider(icons, "sliders")
                                        .style(flat_btn)
                                        .text_style(fonts.mono(12, ink)),
                                )
                                .width(Width::Content),
                        ),
                )
                .width(Width::Flex { min: 520, max: 760 })
                .custom(
                    Custom::graphic("swiss_poster", "Swiss Geometric Ratio Graphic", 360, 190)
                        .paint(move |ctx| {
                            let [l, t, r, b] = ctx.bounds.edges();
                            let w = r - l;
                            let h = b - t;
                            ctx.scene.rect(ctx.bounds, ctx.clip, ink);
                            ctx.scene.rect(
                                Rect::new(l + 1, t + 1, w - 2, h - 2),
                                ctx.clip,
                                paper,
                            );
                            // Asymmetric Swiss grid blocks
                            ctx.scene
                                .rect(Rect::new(l + 18, t + 18, 124, h - 36), ctx.clip, vermilion);
                            ctx.scene
                                .rect(Rect::new(l + 158, t + 18, w - 176, 62), ctx.clip, ink);
                            ctx.scene.rect(
                                Rect::new(l + 158, t + 94, (w - 176) / 2 - 6, h - 112),
                                ctx.clip,
                                Color::rgb(232, 232, 224),
                            );
                            ctx.scene.rect(
                                Rect::new(
                                    l + 158 + (w - 176) / 2 + 6,
                                    t + 94,
                                    (w - 176) / 2 - 6,
                                    h - 112,
                                ),
                                ctx.clip,
                                ink,
                            );
                            ctx.text.append_text(
                                ctx.scene,
                                "1 : 1.618",
                                TextStyle::new(14, paper),
                                Rect::new(l + 172, t + 36, 150, 26),
                                ctx.clip,
                            )?;
                            Ok(())
                        }),
                )
                .width(Width::Fixed(380)),
        )
        .separator(Separator::new("mid_rule"))
        .row(
            Row::new("columns")
                .spacing(0, 28)
                .card(
                    Card::new(
                        "Article 01",
                        Column::nested("art1")
                            .spacing(16, 10)
                            .label(Label::new("a1_n", "01 / STRUCTURE", mono_idx))
                            .label(Label::new("a1_t", "No Hidden Surfaces", sub_serif))
                            .label(
                                Label::new(
                                    "a1_b",
                                    "Every border is explicitly 1px solid. Shadows are zeroed through ButtonStyle::shadow(0).",
                                    TextStyle::new(14, muted),
                                )
                                .wrap(),
                            )
                            .text_input(TextInput::new("slug", "EDITION SLUG", "monograph-042")),
                    )
                    .style(CardStyle::new().fill(paper).border(ink).radius(0).elevation(0)),
                )
                .card(
                    Card::new(
                        "Article 02",
                        Column::nested("art2")
                            .spacing(16, 10)
                            .label(Label::new("a2_n", "02 / PROPORTION", mono_idx))
                            .label(Label::new("a2_t", "Multi-Font Rhythm", sub_serif))
                            .scroll_area(
                                ScrollArea::new(
                                    "flat_scroll",
                                    "Colophon Notes",
                                    138,
                                    320,
                                    0,
                                    Column::nested("flat_scroll_inner")
                                        .spacing(6, 8)
                                        .label(Label::new("f1", "01 — Liberation Serif Display (34px)", mono_num))
                                        .label(Label::new("f2", "02 — IBM Plex Sans Body (15px)", mono_num))
                                        .label(Label::new("f3", "03 — Liberation Mono Index (12px)", mono_num))
                                        .label(Label::new("f4", "04 — Square 4px Scrollbar Thumb", mono_num))
                                        .label(Label::new("f5", "05 — Custom SVG Path Vector Icons", mono_num))
                                        .label(Label::new("f6", "06 — Zero Forced Theme Chrome", mono_num)),
                                )
                                .scrollbar_style(sb_style),
                            ),
                    )
                    .style(CardStyle::new().fill(paper).border(ink).radius(0).elevation(0)),
                )
                .card(
                    Card::new(
                        "Article 03",
                        Column::nested("art3")
                            .spacing(16, 10)
                            .label(Label::new("a3_n", "03 / CONTROLS", mono_idx))
                            .label(Label::new("a3_t", "Stark State Contrast", sub_serif))
                            .checkbox(Checkbox::new("chk1", "Strict hairline rules", true).accent(ink, paper))
                            .checkbox(Checkbox::new("chk2", "Disable elevation shadows", true).accent(vermilion, paper))
                            .progress_bar(ProgressBar::new("prog", "Print Readiness", 84)),
                    )
                    .style(CardStyle::new().fill(paper).border(ink).radius(0).elevation(0)),
                ),
        );

    render_ui(fonts, paper, view)
}

// =============================================================================
// 2. Modern Productivity — Airy SaaS Workspace (Linear/Notion Aesthetic)
// =============================================================================
pub(super) fn scene_02_modern_productivity(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
    let canvas = Color::rgb(247, 248, 251);
    let surface = Color::rgb(255, 255, 255);
    let sidebar_bg = Color::rgb(241, 243, 248);
    let ink = Color::rgb(22, 26, 36);
    let muted = Color::rgb(96, 106, 124);
    let indigo = Color::rgb(79, 70, 229);
    let border = Color::rgb(224, 229, 238);

    let theme = Theme::light()
        .surfaces(canvas, surface, surface)
        .ink(ink, muted)
        .borders(Color::rgb(186, 194, 210), border, indigo)
        .accent(indigo, Color::rgb(255, 255, 255))
        .radii(8, 12, 14);

    let nav_active = ButtonStyle::new()
        .fill(Color::rgb(232, 235, 252))
        .foreground(indigo)
        .radius(8)
        .padding(12, 7)
        .shadow(0);
    let nav_idle = ButtonStyle::new()
        .fill(Color(0, 0, 0, 0))
        .foreground(Color::rgb(64, 72, 88))
        .hover_fill(Color::rgb(232, 236, 244))
        .radius(8)
        .padding(12, 7)
        .shadow(0);

    let sb_style = ScrollbarStyle::new()
        .thumb(Color::rgb(198, 204, 216))
        .hover_thumb(indigo)
        .width(5)
        .radius(3);

    let heading = fonts.bold(22, ink);

    let view = Column::new("prod_root", FRAME)
        .theme(theme)
        .spacing(0, 0)
        .row(
            Row::new("shell")
                .height(800)
                .spacing(0, 0)
                .card(
                    Card::new(
                        "Workspace Sidebar",
                        Column::nested("sidebar")
                            .height(800)
                            .spacing(16, 8)
                            .row(
                                Row::new("ws_hdr")
                                    .align(Align::Center)
                                    .spacing(0, 10)
                                    .avatar(Avatar::new("av", "Kaivy Labs"))
                                    .width(Width::Fixed(42))
                                    .column(
                                        Column::nested("ws_title")
                                            .spacing(0, 2)
                                            .label(Label::new("ws_n", "Kaivy Workspace", fonts.bold(15, ink)))
                                            .label(Label::themed("ws_p", "Pro Team · 12 members").tone(LabelTone::Caption)),
                                    ),
                            )
                            .separator(Separator::new("s1"))
                            .button(
                                Button::themed("nav_home", "Overview")
                                    .icon_from_provider(icons, "home")
                                    .align(TextAlign::Start)
                                    .style(nav_active),
                            )
                            .button(
                                Button::themed("nav_inbox", "Inbox")
                                    .icon_from_provider(icons, "inbox")
                                    .align(TextAlign::Start)
                                    .style(nav_idle),
                            )
                            .button(
                                Button::themed("nav_cycles", "Active Sprint")
                                    .icon_from_provider(icons, "bolt")
                                    .align(TextAlign::Start)
                                    .style(nav_idle),
                            )
                            .button(
                                Button::themed("nav_roadmap", "Milestones")
                                    .icon_from_provider(icons, "compass")
                                    .align(TextAlign::Start)
                                    .style(nav_idle),
                            )
                            .button(
                                Button::themed("nav_sec", "Permissions")
                                    .icon_from_provider(icons, "shield")
                                    .align(TextAlign::Start)
                                    .style(nav_idle),
                            )
                            .separator(Separator::new("s2"))
                            .label(Label::themed("lbl_views", "PINNED PROJECTS").tone(LabelTone::Caption))
                            .badge(Badge::new("b1", "Lutara Core").variant(BadgeVariant::Accent).width(160))
                            .badge(Badge::new("b2", "Design Tokens").variant(BadgeVariant::Success).width(160))
                            .badge(Badge::new("b3", "Release QA").variant(BadgeVariant::Warning).width(160)),
                    )
                    .style(CardStyle::new().fill(sidebar_bg).border(border).radius(0)),
                )
                .width(Width::Fixed(260))
                .column(
                    Column::nested("main")
                        .spacing(28, 18)
                        .row(
                            Row::new("topbar")
                                .align(Align::Center)
                                .justify(Justify::Between)
                                .column(
                                    Column::nested("t_grp")
                                        .spacing(0, 2)
                                        .label(Label::new("t_h", "Product Roadmap — Q4 Cycle", heading))
                                        .label(Label::themed("t_s", "Clean elevated cards, generous breathing room, and soft indigo hierarchy").tone(LabelTone::Muted)),
                                )
                                .row(
                                    Row::new("top_acts")
                                        .spacing(0, 10)
                                        .button(Button::themed("filter", "Filter").variant(ButtonVariant::Outline).icon(IconKind::Sliders))
                                        .width(Width::Content)
                                        .button(
                                            Button::themed("new_issue", "New Issue")
                                                .icon(IconKind::Plus)
                                                .style(ButtonStyle::new().fill(indigo).foreground(Color::rgb(255, 255, 255)).radius(8).shadow(6)),
                                        )
                                        .width(Width::Content),
                                )
                                .width(Width::Content),
                        )
                        .row(
                            Row::new("kpi_row")
                                .spacing(0, 16)
                                .card(
                                    Card::new(
                                        "Completed",
                                        Column::nested("k1")
                                            .spacing(16, 6)
                                            .label(Label::themed("k1_l", "COMPLETED ISSUES").tone(LabelTone::Caption))
                                            .label(Label::new("k1_v", "148", fonts.bold(28, ink)))
                                            .badge(Badge::new("k1_b", "+18% this week").variant(BadgeVariant::Success).width(136)),
                                    )
                                    .elevation(6),
                                )
                                .card(
                                    Card::new(
                                        "Velocity",
                                        Column::nested("k2")
                                            .spacing(16, 6)
                                            .label(Label::themed("k2_l", "CYCLE VELOCITY").tone(LabelTone::Caption))
                                            .label(Label::new("k2_v", "94.2%", fonts.bold(28, indigo)))
                                            .progress_bar(ProgressBar::new("k2_p", "Target", 94)),
                                    )
                                    .elevation(6),
                                )
                                .card(
                                    Card::new(
                                        "Reviews",
                                        Column::nested("k3")
                                            .spacing(16, 6)
                                            .label(Label::themed("k3_l", "OPEN REVIEWS").tone(LabelTone::Caption))
                                            .label(Label::new("k3_v", "7", fonts.bold(28, ink)))
                                            .badge(Badge::new("k3_b", "2 urgent").variant(BadgeVariant::Warning).width(110)),
                                    )
                                    .elevation(6),
                                ),
                        )
                        .card(
                            Card::new(
                                "Sprint Queue",
                                Column::nested("queue_box")
                                    .spacing(18, 12)
                                    .row(
                                        Row::new("q_hdr")
                                            .align(Align::Center)
                                            .justify(Justify::Between)
                                            .label(Label::new("q_t", "Active Tasks", fonts.bold(16, ink)))
                                            .text_input(TextInput::new("q_find", "Quick Search", "Unrestricted customization")),
                                    )
                                    .scroll_area(
                                        ScrollArea::new(
                                            "tasks",
                                            "Task Stream",
                                            260,
                                            520,
                                            0,
                                            Column::nested("task_list")
                                                .spacing(4, 10)
                                                .row(
                                                    Row::new("tr1").align(Align::Center)
                                                        .checkbox(Checkbox::new("c1", "LUT-410  Application-owned VectorIcon & SVG path parser", true).accent(indigo, surface))
                                                        .badge(Badge::new("s1", "Done").variant(BadgeVariant::Success).width(84)).width(Width::Fixed(88)),
                                                )
                                                .row(
                                                    Row::new("tr2").align(Align::Center)
                                                        .checkbox(Checkbox::new("c2", "LUT-411  Headless Custom component & AccessKit mapping", true).accent(indigo, surface))
                                                        .badge(Badge::new("s2", "Done").variant(BadgeVariant::Success).width(84)).width(Width::Fixed(88)),
                                                )
                                                .row(
                                                    Row::new("tr3").align(Align::Center)
                                                        .checkbox(Checkbox::new("c3", "LUT-412  Stack & CustomLayout callback composition", true).accent(indigo, surface))
                                                        .badge(Badge::new("s3", "Review").variant(BadgeVariant::Accent).width(84)).width(Width::Fixed(88)),
                                                )
                                                .row(
                                                    Row::new("tr4").align(Align::Center)
                                                        .checkbox(Checkbox::new("c4", "LUT-413  Multi-font runtime loading & ScrollbarStyle", false).accent(indigo, surface))
                                                        .badge(Badge::new("s4", "Active").variant(BadgeVariant::Warning).width(84)).width(Width::Fixed(88)),
                                                )
                                                .row(
                                                    Row::new("tr5").align(Align::Center)
                                                        .checkbox(Checkbox::new("c5", "LUT-414  WindowDecorations & native drag/resize chrome", false).accent(indigo, surface))
                                                        .badge(Badge::new("s5", "Queued").variant(BadgeVariant::Neutral).width(84)).width(Width::Fixed(88)),
                                                )
                                                .row(
                                                    Row::new("tr6").align(Align::Center)
                                                        .checkbox(Checkbox::new("c6", "LUT-415  10-identity public API visual qualification", false).accent(indigo, surface))
                                                        .badge(Badge::new("s6", "Queued").variant(BadgeVariant::Neutral).width(84)).width(Width::Fixed(88)),
                                                ),
                                        )
                                        .scrollbar_style(sb_style),
                                    ),
                            )
                            .elevation(8),
                        ),
                )
                .width(Width::flex(600)),
        );

    render_ui(fonts, canvas, view)
}

// =============================================================================
// 3. Dense Professional — Aerospace / Telemetry / CAD Technical Workstation
// =============================================================================
pub(super) fn scene_03_dense_professional(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
    let bg = Color::rgb(13, 15, 19);
    let panel = Color::rgb(20, 23, 29);
    let well = Color::rgb(10, 12, 16);
    let border = Color::rgb(44, 50, 62);
    let amber = Color::rgb(245, 178, 52);
    let cyan = Color::rgb(64, 206, 232);
    let green = Color::rgb(64, 214, 134);
    let fg = Color::rgb(228, 233, 242);
    let muted = Color::rgb(136, 147, 166);

    let theme = Theme::studio()
        .surfaces(bg, panel, Color::rgb(28, 32, 41))
        .ink(fg, muted)
        .borders(Color::rgb(78, 88, 108), border, cyan)
        .accent(cyan, bg)
        .radii(2, 3, 4);

    let tool_btn = ButtonStyle::new()
        .fill(Color::rgb(26, 30, 38))
        .foreground(fg)
        .border(border)
        .radius(2)
        .padding(8, 3)
        .shadow(0);
    let active_tool = tool_btn
        .fill(Color::rgb(24, 58, 72))
        .border(cyan)
        .foreground(cyan);

    let mono_sm = fonts.mono(12, fg);
    let mono_muted = fonts.mono(11, muted);
    let mono_cyan = fonts.mono(12, cyan);
    let mono_amber = fonts.mono(12, amber);

    let sb_style = ScrollbarStyle::new()
        .track(well)
        .thumb(Color::rgb(66, 76, 94))
        .focused_thumb(cyan)
        .width(6)
        .radius(1);

    let telemetry_bar = |key: &'static str, lbl: &'static str, pct: f32, col: Color| {
        Custom::new(key, lbl)
            .role(Role::ProgressBar)
            .size(220, 22)
            .value(format!("{:.0}%", pct * 100.0))
            .paint(move |ctx| {
                let [l, t, r, b] = ctx.bounds.edges();
                let w = r - l;
                let h = b - t;
                ctx.scene.rect(ctx.bounds, ctx.clip, border);
                ctx.scene
                    .rect(Rect::new(l + 1, t + 1, w - 2, h - 2), ctx.clip, well);
                let fill_w = ((w - 4) as f32 * pct.clamp(0.0, 1.0)).round() as i32;
                if fill_w > 0 {
                    ctx.scene.rect(
                        Rect::new(l + 2, t + 2, fill_w, h - 4),
                        ctx.clip,
                        col.opacity(190),
                    );
                }
                // Tick marks
                for k in 1..10 {
                    let tx = l + 2 + (w - 4) * k / 10;
                    ctx.scene
                        .rect(Rect::new(tx, t + 2, 1, h - 4), ctx.clip, Color(0, 0, 0, 96));
                }
                ctx.text.append_text(
                    ctx.scene,
                    ctx.label,
                    TextStyle::new(11, fg),
                    Rect::new(l + 6, t + 2, w - 60, h - 2),
                    ctx.clip,
                )?;
                if let Some(val) = ctx.value {
                    ctx.text.append_text_right(
                        ctx.scene,
                        val,
                        TextStyle::new(11, fg),
                        Rect::new(l + 6, t + 2, w - 12, h - 2),
                        ctx.clip,
                    )?;
                }
                Ok(())
            })
    };

    let view = Column::new("dense_root", FRAME)
        .theme(theme)
        .spacing(8, 6)
        .card(
            Card::new(
                "Command Strip",
                Column::nested("strip_col").spacing(0, 0).row(
                    Row::new("strip")
                        .align(Align::Center)
                        .justify(Justify::Between)
                        .spacing(6, 6)
                        .row(
                            Row::new("tools")
                                .spacing(0, 4)
                                .label(Label::new("app_id", "AERO-BUS // TELEMETRY v4.2", mono_cyan))
                                .width(Width::Fixed(220))
                                .button(Button::themed("t1", "LIVE").icon_from_provider(icons, "radar").style(active_tool).text_style(mono_cyan))
                                .width(Width::Content)
                                .button(Button::themed("t2", "TRACE").style(tool_btn).text_style(mono_sm))
                                .width(Width::Content)
                                .button(Button::themed("t3", "BUS-0").style(tool_btn).text_style(mono_sm))
                                .width(Width::Content)
                                .button(Button::themed("t4", "HEX").style(tool_btn).text_style(mono_sm))
                                .width(Width::Content)
                                .button(Button::themed("t5", "SYNC").style(tool_btn).text_style(mono_sm))
                                .width(Width::Content),
                        )
                        .row(
                            Row::new("stat_pills")
                                .spacing(0, 6)
                                .badge(Badge::new("hz", "1000 Hz").variant(BadgeVariant::Success).width(78))
                                .width(Width::Fixed(80))
                                .badge(Badge::new("pkt", "0 DROP").variant(BadgeVariant::Neutral).width(74))
                                .width(Width::Fixed(76))
                                .badge(Badge::new("warn", "CH-4 HOT").variant(BadgeVariant::Warning).width(84))
                                .width(Width::Fixed(86)),
                        )
                        .width(Width::Fixed(256)),
                ),
            )
            .style(CardStyle::new().fill(panel).border(border).radius(2).padding(4)),
        )
        .row(
            Row::new("work_grid")
                .spacing(0, 6)
                .card(
                    Card::new(
                        "Channels",
                        Column::nested("left_col")
                            .spacing(8, 6)
                            .label(Label::new("l_hdr", "SIGNAL CHANNELS [0..7]", mono_muted))
                            .custom(telemetry_bar("ch0", "CH0 RPM_PRI", 0.78, cyan))
                            .custom(telemetry_bar("ch1", "CH1 MAP_KPA", 0.62, green))
                            .custom(telemetry_bar("ch2", "CH2 LAMBDA", 0.49, cyan))
                            .custom(telemetry_bar("ch3", "CH3 EGT_CYL1", 0.88, amber))
                            .custom(telemetry_bar("ch4", "CH4 EGT_CYL2", 0.93, Color::rgb(232, 74, 78)))
                            .custom(telemetry_bar("ch5", "CH5 OIL_BAR", 0.71, green))
                            .separator(Separator::new("lsep"))
                            .label(Label::new("trig_h", "ACQUISITION", mono_muted))
                            .switch(Switch::new("sw_arm", "Arm hardware trigger", true))
                            .switch(Switch::new("sw_log", "Ring buffer 64 MiB", true))
                            .slider(Slider::new("sl_gain", "Preamp dB", 18, 0..=40, 2))
                            .numeric_input(NumericInput::new("ni_dec", "Decimation", 4, 1..=64)),
                    )
                    .style(CardStyle::new().fill(panel).border(border).radius(2).padding(8)),
                )
                .width(Width::Fixed(296))
                .column(
                    Column::nested("center_col")
                        .spacing(0, 6)
                        .card(
                            Card::new(
                                "Live Oscilloscope",
                                Column::nested("scope_body")
                                    .spacing(8, 6)
                                    .label(Label::new("sc_hdr", "TRACE VIEWPORT — 20 us/div · 0.04 ms JITTER", mono_muted))
                                    .custom(
                                        Custom::graphic("trace_plot", "Multi-channel Trace Plot", 600, 290)
                                            .paint(move |ctx| {
                                                let [l, t, r, b] = ctx.bounds.edges();
                                                let w = r - l;
                                                let h = b - t;
                                                ctx.scene.rect(ctx.bounds, ctx.clip, well);
                                                // Precision graticule
                                                for gx in 1..12 {
                                                    let x = l + w * gx / 12;
                                                    ctx.scene.rect(Rect::new(x, t, 1, h), ctx.clip, Color::rgb(24, 30, 40));
                                                }
                                                for gy in 1..8 {
                                                    let y = t + h * gy / 8;
                                                    ctx.scene.rect(Rect::new(l, y, w, 1), ctx.clip, Color::rgb(24, 30, 40));
                                                }
                                                // Deterministic telemetry waveforms
                                                for x in (0..w).step_by(2) {
                                                    let u = x as f32 / w.max(1) as f32;
                                                    let y1 = t + (h as f32 * (0.30 + 0.16 * (u * 22.0).sin() * (0.7 + 0.3 * (u * 5.0).cos()))) as i32;
                                                    let y2 = t + (h as f32 * (0.64 + 0.14 * (u * 14.0 + 1.2).sin() + 0.06 * (u * 38.0).cos())) as i32;
                                                    let y3 = t + (h as f32 * (0.82 - 0.09 * ((u * 9.0).fract()))) as i32;
                                                    ctx.scene.rect(Rect::new(l + x, y1, 2, 2), ctx.clip, cyan);
                                                    ctx.scene.rect(Rect::new(l + x, y2, 2, 2), ctx.clip, amber);
                                                    ctx.scene.rect(Rect::new(l + x, y3, 2, 2), ctx.clip, green);
                                                }
                                                ctx.text.append_text(
                                                    ctx.scene,
                                                    "CH0: 6420 RPM   CH3: 842 C   CH1: 214 kPa",
                                                    TextStyle::new(11, cyan),
                                                    Rect::new(l + 10, t + 6, w - 20, 18),
                                                    ctx.clip,
                                                )?;
                                                Ok(())
                                            }),
                                    ),
                            )
                            .style(CardStyle::new().fill(panel).border(border).radius(2).padding(8)),
                        )
                        .card(
                            Card::new(
                                "Register Dump",
                                Column::nested("reg_body")
                                    .spacing(8, 4)
                                    .label(Label::new("rg_hdr", "CAN-FD FRAME STREAM (VIRTUALIZED FIXED-EXTENT)", mono_muted))
                                    .scroll_area(
                                        ScrollArea::new(
                                            "can_stream",
                                            "CAN Frames",
                                            298,
                                            1400,
                                            80,
                                            Column::nested("can_rows")
                                                .spacing(4, 4)
                                                .label(Label::new("r0", "00014.020  0x180  DLC=8  4A 1F 00 8C 7E 21 04 FF  IGN_ADV +18.5", mono_sm))
                                                .label(Label::new("r1", "00014.021  0x184  DLC=8  19 20 00 A4 00 32 10 08  INJ_PW   6.42 ms", mono_sm))
                                                .label(Label::new("r2", "00014.022  0x188  DLC=8  FF 01 44 12 00 00 88 1A  KNOCK    0.02 V", mono_cyan))
                                                .label(Label::new("r3", "00014.023  0x18C  DLC=8  82 99 10 00 4F 11 02 00  EGT_C4   842 C !", mono_amber))
                                                .label(Label::new("r4", "00014.024  0x190  DLC=8  31 00 08 42 1C 00 90 12  BOOST    1.14 bar", mono_sm))
                                                .label(Label::new("r5", "00014.025  0x194  DLC=8  00 12 48 64 00 01 12 00  AFR_TGT  11.8:1", mono_sm))
                                                .label(Label::new("r6", "00014.026  0x198  DLC=8  77 20 11 04 3E 00 01 FF  COOLANT  88.4 C", mono_sm))
                                                .label(Label::new("r7", "00014.027  0x19C  DLC=8  50 00 22 10 00 04 00 00  TPS_RAW  76.2 %", mono_sm))
                                                .label(Label::new("r8", "00014.028  0x1A0  DLC=8  14 40 00 88 22 19 04 02  OIL_PRS  4.8 bar", mono_sm))
                                                .label(Label::new("r9", "00014.029  0x1A4  DLC=8  9A 00 11 00 21 09 00 01  VBAT     14.21 V", mono_sm)),
                                        )
                                        .scrollbar_style(sb_style),
                                    ),
                            )
                            .style(CardStyle::new().fill(panel).border(border).radius(2).padding(8)),
                        ),
                )
                .width(Width::flex(500))
                .card(
                    Card::new(
                        "Inspector",
                        Column::nested("right_col")
                            .spacing(8, 6)
                            .label(Label::new("in_h", "NODE INSPECTOR", mono_muted))
                            .text_input(TextInput::new("f_id", "ECU Node ID", "0x18C :: EGT_BANK_A"))
                            .text_input(TextInput::new("f_rate", "Sample Period", "1000 us / 16-bit"))
                            .separator(Separator::new("rsep"))
                            .label(Label::new("al_h", "LIMIT THRESHOLDS", mono_muted))
                            .checkbox(Checkbox::new("al1", "Clamp EGT @ 860 C", true).accent(amber, bg))
                            .checkbox(Checkbox::new("al2", "Auto-freeze on knock", true).accent(cyan, bg))
                            .checkbox(Checkbox::new("al3", "Export CSV on stop", false))
                            .separator(Separator::new("rsep2"))
                            .button(Button::themed("b_snap", "CAPTURE FRAME").style(active_tool).text_style(mono_cyan))
                            .button(Button::themed("b_rst", "ZERO COUNTERS").style(tool_btn).text_style(mono_sm)),
                    )
                    .style(CardStyle::new().fill(panel).border(border).radius(2).padding(8)),
                )
                .width(Width::Fixed(272)),
        );

    render_ui(fonts, bg, view)
}

// =============================================================================
// 4. Classic Desktop — Authentic Tactile 3D Raised/Sunken Bevel (Win95/Motif)
// =============================================================================
pub(super) fn scene_04_classic_desktop(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
    let desk_teal = Color::rgb(0, 128, 128);
    let face = Color::rgb(212, 208, 200);
    let hi = Color::rgb(255, 255, 255);
    let lo = Color::rgb(128, 128, 128);
    let dk = Color::rgb(64, 64, 64);
    let navy_l = Color::rgb(10, 36, 106);
    let navy_r = Color::rgb(166, 202, 240);
    let well = Color::rgb(255, 255, 255);
    let ink = Color::rgb(0, 0, 0);

    let theme = Theme::light()
        .surfaces(desk_teal, face, face)
        .ink(ink, Color::rgb(64, 64, 64))
        .borders(dk, lo, navy_l)
        .accent(navy_l, hi)
        .radii(0, 0, 0);

    let bevel_btn = |key: &'static str, text: &'static str, w: u16, h: u16, primary: bool| {
        Custom::new(key, text)
            .role(Role::Button)
            .size(w, h)
            .paint(move |ctx| {
                let [l, t, r, b] = ctx.bounds.edges();
                let bw = r - l;
                let bh = b - t;
                // Outer 3D raised bevel: top/left white, bottom/right dark shadow
                ctx.scene.rect(ctx.bounds, ctx.clip, face);
                ctx.scene.rect(Rect::new(l, t, bw, 2), ctx.clip, hi);
                ctx.scene.rect(Rect::new(l, t, 2, bh), ctx.clip, hi);
                ctx.scene.rect(Rect::new(l, b - 2, bw, 2), ctx.clip, dk);
                ctx.scene.rect(Rect::new(r - 2, t, 2, bh), ctx.clip, dk);
                ctx.scene
                    .rect(Rect::new(l + 1, b - 3, bw - 3, 1), ctx.clip, lo);
                ctx.scene
                    .rect(Rect::new(r - 3, t + 1, 1, bh - 3), ctx.clip, lo);
                if primary {
                    ctx.scene
                        .rect(Rect::new(l + 4, t + 4, bw - 8, 1), ctx.clip, ink);
                    ctx.scene
                        .rect(Rect::new(l + 4, b - 5, bw - 8, 1), ctx.clip, ink);
                    ctx.scene
                        .rect(Rect::new(l + 4, t + 4, 1, bh - 8), ctx.clip, ink);
                    ctx.scene
                        .rect(Rect::new(r - 5, t + 4, 1, bh - 8), ctx.clip, ink);
                }
                let ty = t + (bh - 20) / 2;
                ctx.text.append_text_centered(
                    ctx.scene,
                    ctx.label,
                    TextStyle::new(13, ink),
                    Rect::new(l + 4, ty, bw - 8, 20),
                    ctx.clip,
                )?;
                Ok(())
            })
    };

    let sb_classic = ScrollbarStyle::new()
        .track(Color::rgb(232, 230, 224))
        .thumb(face)
        .focused_thumb(navy_l)
        .width(12)
        .radius(0);

    let win_close = icons.resolve("win_close").unwrap();
    let win_max = icons.resolve("win_max").unwrap();
    let win_min = icons.resolve("win_min").unwrap();

    let view = Column::new("classic_desk", FRAME)
        .theme(theme)
        .spacing(64, 0)
        .card(
            Card::new(
                "Classic Window",
                Column::nested("win_frame")
                    .spacing(4, 6)
                    // Classic navy gradient titlebar with right-aligned square 3D buttons
                    .custom(
                        Custom::graphic("classic_title", "System Properties", 1140, 32).paint(
                            move |ctx| {
                                let [l, t, r, b] = ctx.bounds.edges();
                                let w = r - l;
                                let h = b - t;
                                ctx.scene.gradient(
                                    ctx.bounds,
                                    ctx.clip,
                                    0,
                                    Gradient::Horizontal(navy_l, navy_r),
                                );
                                ctx.text.append_text(
                                    ctx.scene,
                                    "System Properties — Lutara Classic Shell",
                                    TextStyle::new(14, hi),
                                    Rect::new(l + 10, t + 5, w - 120, 22),
                                    ctx.clip,
                                )?;
                                for (i, ic) in [&win_min, &win_max, &win_close].iter().enumerate() {
                                    let bx = r - 78 + (i as i32) * 25;
                                    let br = Rect::new(bx, t + 5, 22, h - 10);
                                    ctx.scene.rect(br, ctx.clip, face);
                                    ctx.scene.rect(Rect::new(bx, t + 5, 22, 1), ctx.clip, hi);
                                    ctx.scene.rect(Rect::new(bx, t + 5, 1, h - 10), ctx.clip, hi);
                                    ctx.scene.rect(Rect::new(bx, b - 6, 22, 1), ctx.clip, dk);
                                    ctx.scene.rect(Rect::new(bx + 21, t + 5, 1, h - 10), ctx.clip, dk);
                                    ctx.text.paint_vector_icon(
                                        ctx.scene,
                                        br,
                                        ctx.clip,
                                        ic,
                                        IconStyle::new().size(12).color(ink).stroke_width(2.2),
                                        ink,
                                    );
                                }
                                Ok(())
                            },
                        ),
                    )
                    // Classic menu bar
                    .row(
                        Row::new("menubar")
                            .spacing(4, 14)
                            .label(Label::new("m1", "File", TextStyle::new(13, ink)))
                            .width(Width::Content)
                            .label(Label::new("m2", "Edit", TextStyle::new(13, ink)))
                            .width(Width::Content)
                            .label(Label::new("m3", "View", TextStyle::new(13, ink)))
                            .width(Width::Content)
                            .label(Label::new("m4", "Options", TextStyle::new(13, ink)))
                            .width(Width::Content)
                            .label(Label::new("m5", "Help", TextStyle::new(13, ink)))
                            .width(Width::Content),
                    )
                    .separator(Separator::new("msep"))
                    // Classic beveled tabs
                    .row(
                        Row::new("tabs")
                            .spacing(6, 4)
                            .custom(bevel_btn("tab1", "General", 104, 28, true))
                            .width(Width::Fixed(104))
                            .custom(bevel_btn("tab2", "Device Manager", 136, 28, false))
                            .width(Width::Fixed(136))
                            .custom(bevel_btn("tab3", "Hardware Profiles", 148, 28, false))
                            .width(Width::Fixed(148))
                            .custom(bevel_btn("tab4", "Performance", 118, 28, false))
                            .width(Width::Fixed(118)),
                    )
                    // Recessed white document well + controls
                    .row(
                        Row::new("client")
                            .spacing(12, 16)
                            .card(
                                Card::new(
                                    "Sunken List",
                                    Column::nested("sunken_inner")
                                        .spacing(8, 6)
                                        .label(Label::new(
                                            "dev_h",
                                            "Installed System Devices:",
                                            fonts.bold(14, ink),
                                        ))
                                        .scroll_area(
                                            ScrollArea::new(
                                                "dev_list",
                                                "Device Tree",
                                                380,
                                                620,
                                                0,
                                                Column::nested("dev_rows")
                                                    .spacing(6, 6)
                                                    .label(Label::new("d0", "[+] Display Adapters — Intel UHD Graphics 630", TextStyle::new(13, ink)))
                                                    .label(Label::new("d1", "    |-- Vulkan 1.3 ICD Driver (Mesa ANV)", TextStyle::new(13, Color::rgb(42, 42, 42))))
                                                    .label(Label::new("d2", "    |-- Software Fallback (Lavapipe)", TextStyle::new(13, Color::rgb(42, 42, 42))))
                                                    .label(Label::new("d3", "[+] Human Interface Devices", TextStyle::new(13, ink)))
                                                    .label(Label::new("d4", "    |-- Standard 104-Key Keyboard", TextStyle::new(13, Color::rgb(42, 42, 42))))
                                                    .label(Label::new("d5", "    |-- PS/2 Compatible Pointer Device", TextStyle::new(13, Color::rgb(42, 42, 42))))
                                                    .label(Label::new("d6", "[+] Sound, Video & Game Controllers", TextStyle::new(13, ink)))
                                                    .label(Label::new("d7", "    |-- Lutara Low-Latency Audio Host", TextStyle::new(13, Color::rgb(42, 42, 42))))
                                                    .label(Label::new("d8", "[+] System Timers — Event-Driven Zero Idle", TextStyle::new(13, ink))),
                                            )
                                            .scrollbar_style(sb_classic),
                                        ),
                                )
                                .style(CardStyle::new().fill(well).border(dk).radius(0).padding(6)),
                            )
                            .width(Width::flex(520))
                            .column(
                                Column::nested("right_opts")
                                    .spacing(8, 12)
                                    .label(Label::new("r_h", "Configuration", fonts.bold(14, ink)))
                                    .text_input(
                                        TextInput::new("comp", "Computer Name", "WORKSTATION-95")
                                            .surface(SurfaceStyle::new().fill(well).border(dk).radius(0)),
                                    )
                                    .text_input(
                                        TextInput::new("grp", "Workgroup", "KAIVYLABS")
                                            .surface(SurfaceStyle::new().fill(well).border(dk).radius(0)),
                                    )
                                    .checkbox(Checkbox::new("chk_a", "Enable 3D raised bevels", true).accent(navy_l, hi))
                                    .checkbox(Checkbox::new("chk_b", "Classic gray scroll track", true).accent(navy_l, hi))
                                    .checkbox(Checkbox::new("chk_c", "Zero rounded corners", true).accent(navy_l, hi))
                                    .slider(Slider::new("sl_mem", "Virtual Memory (MB)", 256, 64..=512, 32))
                                    .progress_bar(ProgressBar::new("pg_disk", "Volume Integrity", 100)),
                            )
                            .width(Width::Fixed(420)),
                    )
                    // Classic bottom dialog buttons
                    .row(
                        Row::new("footer_btns")
                            .spacing(12, 10)
                            .justify(Justify::End)
                            .custom(bevel_btn("ok", "OK", 96, 30, true))
                            .width(Width::Fixed(96))
                            .custom(bevel_btn("cancel", "Cancel", 96, 30, false))
                            .width(Width::Fixed(96))
                            .custom(bevel_btn("apply", "Apply", 96, 30, false))
                            .width(Width::Fixed(96)),
                    ),
            )
            .style(CardStyle::new().fill(face).border(dk).radius(0).padding(4)),
        );

    render_ui(fonts, desk_teal, view)
}

// =============================================================================
// 5. Windows-Inspired — Fluent / Mica Layered Translucent Desktop Style
// =============================================================================
