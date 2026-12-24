use super::*;

pub(super) fn scene_16_docking_workspace(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_17_external_interop(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_18_custom_theme_material(f: &mut TextEngine) -> Scene {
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
