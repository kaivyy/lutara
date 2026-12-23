use super::*;

pub(super) fn scene_01_ordinary_light(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_02_ordinary_dark(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_03_compact_pro(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_04_comfortable_modern(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_05_material_components(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_06_advanced_chart(f: &mut TextEngine) -> Scene {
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
