use super::*;

pub(super) fn scene_12_node_graph(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_13_property_inspector(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_14_scene_hierarchy(f: &mut TextEngine) -> Scene {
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

pub(super) fn scene_15_viewport_3d(f: &mut TextEngine) -> Scene {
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
