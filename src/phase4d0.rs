//! Phase 4D.0 — Unrestricted Customization: 10 genuinely distinct 1280×800 visual
//! identities built strictly through Lutara's public customization APIs (zero internal
//! crate calls, zero framework forks).
use std::time::Instant;

use crate::prelude::*;
use crate::{Avatar, Electric, Glow, Light, Mesh};

const W: u32 = 1280;
const H: u32 = 800;
const FRAME: Rect = Rect::new(0, 0, W as i32, H as i32);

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

struct Fonts {
    text: TextEngine,
    has_serif: bool,
    has_mono: bool,
    has_sans_bold: bool,
}

impl Fonts {
    fn load() -> Self {
        let base = include_bytes!(
            "../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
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

fn build_icon_pack() -> IconRegistry {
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

fn render_ui(fonts: &mut Fonts, bg: Color, view: Column) -> Scene {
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
fn scene_01_flat_minimalist(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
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
fn scene_02_modern_productivity(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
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
fn scene_03_dense_professional(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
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
fn scene_04_classic_desktop(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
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
fn scene_05_windows_inspired(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
    let canvas = Color::rgb(243, 246, 251);
    let surface = Color::rgb(252, 253, 255);
    let win_blue = Color::rgb(0, 103, 192);
    let ink = Color::rgb(24, 28, 36);
    let muted = Color::rgb(92, 100, 114);
    let border = Color::rgb(220, 226, 236);

    let theme = Theme::light()
        .surfaces(canvas, surface, Color::rgb(255, 255, 255))
        .ink(ink, muted)
        .borders(Color::rgb(176, 186, 202), border, win_blue)
        .accent(win_blue, Color::rgb(255, 255, 255))
        .radii(5, 8, 8);

    let fluent_btn = ButtonStyle::new()
        .fill(surface)
        .foreground(ink)
        .border(border)
        .hover_fill(Color::rgb(240, 244, 250))
        .radius(5)
        .padding(14, 7)
        .shadow(1);
    let fluent_primary = ButtonStyle::new()
        .fill(win_blue)
        .foreground(Color::rgb(255, 255, 255))
        .hover_fill(Color::rgb(14, 114, 204))
        .radius(5)
        .padding(16, 7)
        .shadow(2);
    let win_ctrl = ButtonStyle::new()
        .fill(Color(0, 0, 0, 0))
        .foreground(ink)
        .hover_fill(Color::rgb(228, 234, 244))
        .radius(4)
        .padding(10, 4)
        .shadow(0);
    let win_close_btn = win_ctrl
        .hover_fill(Color::rgb(196, 43, 28))
        .hover_foreground(Color::rgb(255, 255, 255));

    let view = Column::new("win11_root", FRAME)
        .theme(theme)
        .spacing(0, 0)
        // Custom right-aligned Windows-style titlebar (`ControlsSide::Right`)
        .row(
            Row::new("win11_titlebar")
                .spacing(12, 8)
                .align(Align::Center)
                .justify(Justify::Between)
                .row(
                    Row::new("w11_left")
                        .spacing(0, 10)
                        .align(Align::Center)
                        .icon(Icon::from_provider("w11_ic", "", icons, "shield").unwrap().size(18).color(win_blue))
                        .width(Width::Fixed(22))
                        .label(Label::new("w11_t", "Settings — System & Personalization", fonts.bold(14, ink))),
                )
                .row(
                    Row::new("w11_ctrls")
                        .spacing(0, 2)
                        .button(Button::themed("wmin", "").icon_from_provider(icons, "win_min").style(win_ctrl))
                        .width(Width::Fixed(42))
                        .button(Button::themed("wmax", "").icon_from_provider(icons, "win_max").style(win_ctrl))
                        .width(Width::Fixed(42))
                        .button(Button::themed("wcls", "").icon_from_provider(icons, "win_close").style(win_close_btn))
                        .width(Width::Fixed(42)),
                )
                .width(Width::Fixed(136)),
        )
        .row(
            Row::new("w11_body")
                .spacing(16, 18)
                // Left Fluent nav rail with vertical accent pill
                .column(
                    Column::nested("w11_rail")
                        .spacing(8, 6)
                        .text_input(TextInput::new("find_set", "Find a setting", "Display & Mica"))
                        .custom(
                            Custom::new("rail_active", "Display")
                                .role(Role::NavigationItem)
                                .selected(true)
                                .size(240, 38)
                                .paint(move |ctx| {
                                    let [l, t, r, b] = ctx.bounds.edges();
                                    ctx.scene.rounded_rect(ctx.bounds, ctx.clip, 6, Color::rgb(232, 240, 252));
                                    // Characteristic 3px rounded accent pill on left edge
                                    ctx.scene.rounded_rect(
                                        Rect::new(l + 2, t + 9, 3, (b - t - 18).max(8)),
                                        ctx.clip,
                                        2,
                                        win_blue,
                                    );
                                    ctx.text.append_text(
                                        ctx.scene,
                                        "Display & Graphics",
                                        TextStyle::new(14, ink),
                                        Rect::new(l + 16, t + 8, r - l - 24, 22),
                                        ctx.clip,
                                    )?;
                                    Ok(())
                                }),
                        )
                        .button(Button::themed("r_snd", "Sound & Output").align(TextAlign::Start).style(win_ctrl))
                        .button(Button::themed("r_not", "Notifications").align(TextAlign::Start).style(win_ctrl))
                        .button(Button::themed("r_pwr", "Power & Battery").align(TextAlign::Start).style(win_ctrl))
                        .button(Button::themed("r_acc", "Accessibility").align(TextAlign::Start).style(win_ctrl)),
                )
                .width(Width::Fixed(272))
                .column(
                    Column::nested("w11_content")
                        .spacing(8, 14)
                        .label(Label::new("w11_h1", "Display & Graphics", fonts.bold(26, ink)))
                        // Layered Mica/Acrylic banner using BackdropBlur + Stack badge
                        .stack(
                            Stack::new("mica_banner")
                                .height(132)
                                .card(
                                    Card::new(
                                        "Mica Backdrop",
                                        Column::nested("mica_in")
                                            .spacing(18, 8)
                                            .label(Label::new("m_t", "Intel UHD Graphics 630 — 1280 × 800", fonts.bold(16, ink)))
                                            .label(Label::themed("m_s", "Adaptive Mica tint over layered desktop surface with right-side native window chrome actions.").tone(LabelTone::Muted))
                                            .row(
                                                Row::new("m_btns")
                                                    .spacing(0, 10)
                                                    .button(Button::themed("b_id", "Identify Display").style(fluent_primary))
                                                    .width(Width::Content)
                                                    .button(Button::themed("b_cal", "HDR Calibration").style(fluent_btn))
                                                    .width(Width::Content),
                                            ),
                                    )
                                    .backdrop(
                                        BackdropBlur::new(14)
                                            .tint(Color(248, 251, 255, 198))
                                            .saturation(115),
                                    )
                                    .style(CardStyle::new().border(border).radius(8)),
                                ),
                        )
                        // Fluent Expander-style setting cards
                        .card(
                            Card::new(
                                "Brightness",
                                Column::nested("s_bright_c").spacing(0, 0).row(
                                    Row::new("s_bright")
                                        .align(Align::Center)
                                        .justify(Justify::Between)
                                        .spacing(16, 14)
                                        .column(
                                            Column::nested("sb_l")
                                                .spacing(0, 2)
                                                .label(Label::new("sb_t", "Brightness & Scale", fonts.bold(15, ink)))
                                                .label(Label::themed("sb_d", "Adjust panel luminance and HiDPI physical glyph rasterization").tone(LabelTone::Muted)),
                                        )
                                        .slider(Slider::new("sl_br", "Luminance", 82, 0..=100, 5).accent(win_blue))
                                        .width(Width::Fixed(280)),
                                ),
                            )
                            .style(CardStyle::new().fill(surface).border(border).radius(8).elevation(2)),
                        )
                        .card(
                            Card::new(
                                "Night Light",
                                Column::nested("s_nl_c").spacing(0, 0).row(
                                    Row::new("s_nl")
                                        .align(Align::Center)
                                        .justify(Justify::Between)
                                        .spacing(16, 14)
                                        .column(
                                            Column::nested("sn_l")
                                                .spacing(0, 2)
                                                .label(Label::new("sn_t", "Night Light & Transparency Effects", fonts.bold(15, ink)))
                                                .label(Label::themed("sn_d", "Warm color temperature shift and translucent acrylic backgrounds").tone(LabelTone::Muted)),
                                        )
                                        .switch(Switch::new("sw_nl", "Enabled", true).accent(win_blue, Color::rgb(255, 255, 255)))
                                        .width(Width::Fixed(160)),
                                ),
                            )
                            .style(CardStyle::new().fill(surface).border(border).radius(8).elevation(2)),
                        )
                        .card(
                            Card::new(
                                "Snap & Chrome",
                                Column::nested("s_ch")
                                    .spacing(16, 8)
                                    .label(Label::new("sc_t", "Window Chrome Capabilities", fonts.bold(15, ink)))
                                    .label(Label::themed("sc_d", "Borderless drag, resize borders, custom cursors, and system menu are wired via WindowDecorations::Custom; native Win11 snap layouts remain capability-gated on Linux.").tone(LabelTone::Muted).wrap())
                                    .progress_bar(ProgressBar::new("pg_vram", "GPU Intermediate Pool Budget", 18)),
                            )
                            .style(CardStyle::new().fill(surface).border(border).radius(8).elevation(2)),
                        ),
                )
                .width(Width::flex(560)),
        );

    let mut scene = Scene::default();
    // Subtle Fluent Mica ambient wash behind the window
    scene.multi_gradient(
        FRAME,
        FRAME,
        0,
        MultiGradient::new(
            Ramp::Horizontal,
            &[
                (0, Color::rgb(232, 240, 252)),
                (55, Color::rgb(243, 246, 251)),
                (100, Color::rgb(238, 242, 252)),
            ],
        )
        .unwrap(),
    );
    let mut ui = Ui::default();
    ui.set_measured_view(view, &mut fonts.text);
    fonts.text.append_ui_sync(&mut scene, &mut ui).unwrap();
    scene
}

// =============================================================================
// 6. macOS-Inspired — Left Traffic Lights, Frosted Translucent Sidebar, Capsules
// =============================================================================
fn scene_06_macos_inspired(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
    let canvas = Color::rgb(246, 246, 248);
    let surface = Color::rgb(255, 255, 255);
    let mac_blue = Color::rgb(0, 122, 255);
    let ink = Color::rgb(28, 28, 30);
    let muted = Color::rgb(112, 112, 118);
    let border = Color::rgb(224, 224, 230);

    let theme = Theme::light()
        .surfaces(canvas, surface, surface)
        .ink(ink, muted)
        .borders(Color::rgb(192, 192, 200), border, mac_blue)
        .accent(mac_blue, Color::rgb(255, 255, 255))
        .radii(10, 14, 16);

    let traffic_light = |key: &'static str, lbl: &'static str, fill: Color, rim: Color| {
        Custom::new(key, lbl)
            .role(Role::Button)
            .size(14, 14)
            .cursor(CursorIcon::Pointer)
            .paint(move |ctx| {
                ctx.scene.rounded_rect(ctx.bounds, ctx.clip, 7, rim);
                let [l, t, r, b] = ctx.bounds.edges();
                ctx.scene.rounded_rect(
                    Rect::new(l + 1, t + 1, (r - l - 2).max(1), (b - t - 2).max(1)),
                    ctx.clip,
                    6,
                    fill,
                );
                Ok(())
            })
    };

    let seg_active = ButtonStyle::new()
        .fill(surface)
        .foreground(ink)
        .border(border)
        .radius(14)
        .padding(14, 5)
        .shadow(3);
    let seg_idle = ButtonStyle::new()
        .fill(Color(0, 0, 0, 0))
        .foreground(muted)
        .radius(14)
        .padding(14, 5)
        .shadow(0);
    let mac_nav_active = ButtonStyle::new()
        .fill(mac_blue)
        .foreground(Color::rgb(255, 255, 255))
        .radius(8)
        .padding(10, 6)
        .shadow(0);
    let mac_nav_idle = ButtonStyle::new()
        .fill(Color(0, 0, 0, 0))
        .foreground(ink)
        .hover_fill(Color(0, 0, 0, 14))
        .radius(8)
        .padding(10, 6)
        .shadow(0);

    let view = Column::new("mac_root", FRAME)
        .theme(theme)
        .spacing(0, 0)
        .row(
            Row::new("mac_split")
                .height(800)
                .spacing(0, 0)
                // Translucent frosted sidebar with left-aligned macOS traffic-light chrome
                .card(
                    Card::new(
                        "Finder Sidebar",
                        Column::nested("mac_side")
                            .spacing(16, 10)
                            .row(
                                Row::new("traffic_lights")
                                    .spacing(2, 8)
                                    .align(Align::Center)
                                    .custom(traffic_light("tl_close", "Close", Color::rgb(255, 95, 87), Color::rgb(224, 68, 62)))
                                    .width(Width::Fixed(14))
                                    .custom(traffic_light("tl_min", "Minimize", Color::rgb(254, 188, 46), Color::rgb(216, 158, 36)))
                                    .width(Width::Fixed(14))
                                    .custom(traffic_light("tl_max", "Zoom", Color::rgb(40, 200, 64), Color::rgb(26, 170, 44)))
                                    .width(Width::Fixed(14)),
                            )
                            .label(Label::themed("fav_h", "FAVORITES").tone(LabelTone::Caption))
                            .button(Button::themed("m_rec", "Recents").icon_from_provider(icons, "compass").align(TextAlign::Start).style(mac_nav_active))
                            .button(Button::themed("m_app", "Applications").icon_from_provider(icons, "home").align(TextAlign::Start).style(mac_nav_idle))
                            .button(Button::themed("m_doc", "Documents").icon(IconKind::Folder).align(TextAlign::Start).style(mac_nav_idle))
                            .button(Button::themed("m_dl", "Downloads").icon_from_provider(icons, "inbox").align(TextAlign::Start).style(mac_nav_idle))
                            .separator(Separator::new("m_sep"))
                            .label(Label::themed("loc_h", "LOCATIONS").tone(LabelTone::Caption))
                            .button(Button::themed("m_hd", "Macintosh HD").icon(IconKind::Cube).align(TextAlign::Start).style(mac_nav_idle))
                            .button(Button::themed("m_net", "Studio NAS").icon(IconKind::Layers).align(TextAlign::Start).style(mac_nav_idle)),
                    )
                    .backdrop(
                        BackdropBlur::new(18)
                            .tint(Color(238, 240, 246, 184))
                            .saturation(125),
                    )
                    .style(CardStyle::new().border(border).radius(0)),
                )
                .width(Width::Fixed(248))
                .column(
                    Column::nested("mac_main")
                        .spacing(24, 18)
                        // Unified macOS toolbar with centered capsule segmented control
                        .row(
                            Row::new("mac_toolbar")
                                .align(Align::Center)
                                .justify(Justify::Between)
                                .label(Label::new("mt_t", "Recents", fonts.bold(19, ink)))
                                .card(
                                    Card::new(
                                        "View Mode",
                                        Column::nested("seg_c").spacing(0, 0).row(
                                            Row::new("seg_bar")
                                                .spacing(3, 4)
                                                .button(Button::themed("sg1", "Gallery").style(seg_active))
                                                .width(Width::Content)
                                                .button(Button::themed("sg2", "Columns").style(seg_idle))
                                                .width(Width::Content)
                                                .button(Button::themed("sg3", "List").style(seg_idle))
                                                .width(Width::Content),
                                        ),
                                    )
                                    .style(CardStyle::new().fill(Color::rgb(232, 232, 238)).border(Color(0, 0, 0, 0)).radius(18).padding(3)),
                                )
                                .width(Width::Content)
                                .button(
                                    Button::themed("mac_share", "Share")
                                        .icon_from_provider(icons, "arrow_ne")
                                        .style(ButtonStyle::new().fill(mac_blue).foreground(surface).radius(16).padding(16, 6).shadow(4)),
                                )
                                .width(Width::Content),
                        )
                        // Large airy Aqua preview card
                        .card(
                            Card::new(
                                "Selected Asset",
                                Column::nested("preview_c").spacing(0, 0).row(
                                    Row::new("preview_row")
                                        .spacing(20, 22)
                                        .align(Align::Center)
                                        .custom(
                                            Custom::graphic("mac_thumb", "Asset Preview", 260, 176)
                                                .paint(move |ctx| {
                                                    ctx.scene.multi_gradient(
                                                        ctx.bounds,
                                                        ctx.clip,
                                                        14,
                                                        MultiGradient::new(
                                                            Ramp::Conic,
                                                            &[
                                                                (0, Color::rgb(96, 165, 250)),
                                                                (34, Color::rgb(192, 132, 252)),
                                                                (68, Color::rgb(251, 146, 60)),
                                                                (100, Color::rgb(96, 165, 250)),
                                                            ],
                                                        )
                                                        .unwrap(),
                                                    );
                                                    let [l, t, r, b] = ctx.bounds.edges();
                                                    let pill = Rect::new(l + 32, t + 56, r - l - 64, b - t - 112);
                                                    ctx.scene.liquid_glass(pill, ctx.clip, 16, LiquidGlass::clear());
                                                    ctx.text.append_text_centered(
                                                        ctx.scene,
                                                        "Studio Render.lut",
                                                        TextStyle::new(15, Color::rgb(255, 255, 255)),
                                                        Rect::new(l + 36, t + 78, r - l - 72, 24),
                                                        ctx.clip,
                                                    )?;
                                                    Ok(())
                                                }),
                                        )
                                        .width(Width::Fixed(260))
                                        .column(
                                            Column::nested("meta_col")
                                                .spacing(0, 8)
                                                .label(Label::new("fn", "Studio Render.lut", fonts.bold(20, ink)))
                                                .label(Label::themed("fs", "Vector Composition · 4.2 MB · Modified Today at 14:22").tone(LabelTone::Muted))
                                                .row(
                                                    Row::new("tags")
                                                        .spacing(0, 8)
                                                        .badge(Badge::new("tg1", "sRGB").variant(BadgeVariant::Accent).width(72))
                                                        .width(Width::Fixed(74))
                                                        .badge(Badge::new("tg2", "HiDPI 2x").variant(BadgeVariant::Neutral).width(92))
                                                        .width(Width::Fixed(94))
                                                        .badge(Badge::new("tg3", "Verified").variant(BadgeVariant::Success).width(92))
                                                        .width(Width::Fixed(94)),
                                                )
                                                .switch(Switch::new("sw_ic", "Sync with Team Drive", true).accent(mac_blue, surface))
                                                .slider(Slider::new("sl_op", "Preview Exposure", 68, 0..=100, 4).accent(mac_blue)),
                                        ),
                                ),
                            )
                            .elevation(10),
                        )
                        // Bottom 3 rounded cards
                        .row(
                            Row::new("mac_cards")
                                .spacing(0, 16)
                                .card(
                                    Card::new(
                                        "Typography",
                                        Column::nested("mc1")
                                            .spacing(16, 6)
                                            .label(Label::new("mc1_t", "Soft Capsule Chrome", fonts.bold(15, ink)))
                                            .label(Label::themed("mc1_b", "Left-aligned ControlsSide::Left custom traffic lights and rounded 14px cards.").tone(LabelTone::Muted).wrap()),
                                    )
                                    .elevation(6),
                                )
                                .card(
                                    Card::new(
                                        "Vibrancy",
                                        Column::nested("mc2")
                                            .spacing(16, 6)
                                            .label(Label::new("mc2_t", "Frosted Translucent Rail", fonts.bold(15, ink)))
                                            .label(Label::themed("mc2_b", "Ordered BackdropBlur samples the gradient canvas behind the sidebar automatically.").tone(LabelTone::Muted).wrap()),
                                    )
                                    .elevation(6),
                                )
                                .card(
                                    Card::new(
                                        "Platform Honesty",
                                        Column::nested("mc3")
                                            .spacing(16, 6)
                                            .label(Label::new("mc3_t", "Capability-Based API", fonts.bold(15, ink)))
                                            .label(Label::themed("mc3_b", "Native macOS NSWindow qualification remains transparently marked platform-blocked on Linux.").tone(LabelTone::Muted).wrap()),
                                    )
                                    .elevation(6),
                                ),
                        ),
                )
                .width(Width::flex(560)),
        );

    let mut scene = Scene::default();
    // Soft vibrant desktop backdrop behind translucent sidebar
    scene.multi_gradient(
        FRAME,
        FRAME,
        0,
        MultiGradient::new(
            Ramp::Vertical,
            &[
                (0, Color::rgb(218, 232, 255)),
                (45, Color::rgb(244, 234, 252)),
                (100, Color::rgb(246, 246, 248)),
            ],
        )
        .unwrap(),
    );
    scene.rect(Rect::new(248, 0, 1032, 800), FRAME, canvas);
    let mut ui = Ui::default();
    ui.set_measured_view(view, &mut fonts.text);
    fonts.text.append_ui_sync(&mut scene, &mut ui).unwrap();
    scene
}

// =============================================================================
// 7. Luxury Metallic — Obsidian & Champagne Gold Haute Horlogerie Console
// =============================================================================
fn scene_07_luxury_metallic(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
    let onyx = Color::rgb(10, 11, 14);
    let card_bg = Color::rgb(19, 21, 26);
    let gold = Color::rgb(222, 180, 104);
    let gold_dim = Color::rgb(138, 110, 62);
    let ivory = Color::rgb(244, 240, 230);
    let stone = Color::rgb(154, 148, 138);

    let theme = Theme::obsidian()
        .surfaces(onyx, card_bg, Color::rgb(28, 30, 38))
        .ink(ivory, stone)
        .borders(gold_dim, Color::rgb(52, 46, 36), gold)
        .accent(gold, onyx)
        .radii(10, 14, 16);

    let serif_hero = fonts.serif(30, ivory);
    let serif_sub = fonts.serif(18, gold);
    let mono_cap = fonts.mono(11, gold);

    let gold_btn = ButtonStyle::new()
        .fill(gold)
        .foreground(onyx)
        .radius(10)
        .padding(20, 9)
        .shadow(10);
    let bezel_btn = ButtonStyle::new()
        .fill(Color::rgb(24, 26, 32))
        .foreground(ivory)
        .border(gold_dim)
        .border_width(1)
        .radius(10)
        .padding(18, 9)
        .shadow(0);

    let view = Column::new("lux_root", FRAME)
        .theme(theme)
        .spacing(34, 20)
        .row(
            Row::new("lux_hdr")
                .align(Align::Center)
                .justify(Justify::Between)
                .row(
                    Row::new("lux_brand")
                        .align(Align::Center)
                        .spacing(0, 12)
                        .icon(Icon::from_provider("crn", "", icons, "crown").unwrap().size(24).color(gold))
                        .width(Width::Fixed(28))
                        .column(
                            Column::nested("lb_t")
                                .spacing(0, 2)
                                .label(Label::new("lb_n", "ATELIER CHRONOMÈTRE", serif_sub))
                                .label(Label::new("lb_s", "CALIBRE L-04 · ANODIZED TITANIUM & CHAMPAGNE GOLD", mono_cap)),
                        ),
                )
                .row(
                    Row::new("lux_acts")
                        .spacing(0, 12)
                        .button(
                            Button::themed("lx1", "CALIBRATE")
                                .material(Material::gold())
                                .style(bezel_btn.foreground(onyx)),
                        )
                        .width(Width::Content)
                        .button(
                            Button::themed("lx2", "ENGAGE DRIVE")
                                .icon_from_provider(icons, "diamond")
                                .style(gold_btn),
                        )
                        .width(Width::Content),
                )
                .width(Width::Content),
        )
        .row(
            Row::new("lux_main")
                .spacing(0, 24)
                // Left bespoke guilloché chronometer dial (Custom::paint + LiquidMetal card)
                .card(
                    Card::new(
                        "Chronometer Dial",
                        Column::nested("dial_col")
                            .spacing(22, 16)
                            .align(Align::Center)
                            .label(Label::new("dl_cap", "REFERENCE OSCILLATOR", fonts.mono(11, Color::rgb(38, 30, 16))))
                            .custom(
                                Custom::new("horology_dial", "Precision Chronometer Dial")
                                    .role(Role::Slider)
                                    .size(280, 280)
                                    .value("28,800 vph")
                                    .cursor(CursorIcon::Grab)
                                    .paint(move |ctx| {
                                        let [l, t, r, b] = ctx.bounds.edges();
                                        let side = (r - l).min(b - t);
                                        let ox = l + (r - l - side) / 2;
                                        let oy = t + (b - t - side) / 2;
                                        let outer = Rect::new(ox, oy, side, side);
                                        let rad = (side / 2).min(255) as u8;
                                        // Brushed metallic outer bezel
                                        ctx.scene.rounded_rect(outer, ctx.clip, rad, gold_dim);
                                        ctx.scene.rounded_rect(
                                            Rect::new(ox + 3, oy + 3, side - 6, side - 6),
                                            ctx.clip,
                                            rad.saturating_sub(3),
                                            Color::rgb(15, 16, 20),
                                        );
                                        ctx.scene.rounded_rect(
                                            Rect::new(ox + 12, oy + 12, side - 24, side - 24),
                                            ctx.clip,
                                            rad.saturating_sub(12),
                                            Color::rgb(26, 28, 34),
                                        );
                                        ctx.scene.rounded_rect(
                                            Rect::new(ox + 14, oy + 14, side - 28, side - 28),
                                            ctx.clip,
                                            rad.saturating_sub(14),
                                            Color::rgb(12, 13, 17),
                                        );
                                        // 12 precision gold indices around the dial
                                        let cx = ox as f32 + side as f32 * 0.5;
                                        let cy = oy as f32 + side as f32 * 0.5;
                                        let r_mark = side as f32 * 0.39;
                                        for i in 0..12 {
                                            let ang = (i as f32) * std::f32::consts::TAU / 12.0 - std::f32::consts::FRAC_PI_2;
                                            let mx = (cx + r_mark * ang.cos()).round() as i32;
                                            let my = (cy + r_mark * ang.sin()).round() as i32;
                                            let sz = if i % 3 == 0 { 6 } else { 3 };
                                            ctx.scene.rounded_rect(
                                                Rect::new(mx - sz / 2, my - sz / 2, sz, sz),
                                                ctx.clip,
                                                (sz / 2) as u8,
                                                if i % 3 == 0 { gold } else { stone },
                                            );
                                        }
                                        // Sweeping gold hand indicator
                                        let hand_ang: f32 = -0.78;
                                        for step in 0..38 {
                                            let dist = step as f32 * 2.3;
                                            let hx = (cx + dist * hand_ang.cos()).round() as i32;
                                            let hy = (cy + dist * hand_ang.sin()).round() as i32;
                                            ctx.scene.rounded_rect(Rect::new(hx - 1, hy - 1, 3, 3), ctx.clip, 1, gold);
                                        }
                                        // Center jewel cap
                                        ctx.scene.rounded_rect(
                                            Rect::new(cx as i32 - 8, cy as i32 - 8, 16, 16),
                                            ctx.clip,
                                            8,
                                            gold,
                                        );
                                        ctx.scene.rounded_rect(
                                            Rect::new(cx as i32 - 4, cy as i32 - 4, 8, 8),
                                            ctx.clip,
                                            4,
                                            onyx,
                                        );
                                        ctx.text.append_text_centered(
                                            ctx.scene,
                                            "28,800 vph",
                                            TextStyle::new(13, gold),
                                            Rect::new(ox + 40, oy + side - 74, side - 80, 22),
                                            ctx.clip,
                                        )?;
                                        Ok(())
                                    }),
                            )
                            .label(Label::new("dl_sub", "Precision Power Reserve — 72 Hours", TextStyle::new(14, Color::rgb(28, 22, 12)))),
                    )
                    .accent(Material::gold())
                    .accent(Light::spot(0.25, 0.15).color(gold).intensity(0.35))
                    .elevation(18),
                )
                .width(Width::Fixed(396))
                // Right luxury instrument console
                .column(
                    Column::nested("lux_right")
                        .spacing(0, 18)
                        .card(
                            Card::new(
                                "Bespoke Surfaces",
                                Column::nested("lr_top")
                                    .spacing(22, 12)
                                    .label(Label::new("lr_h", "Crafted Brushed Metals & Serif Hierarchy", serif_hero))
                                    .label(
                                        Label::new(
                                            "lr_p",
                                            "Zero-texture analytic LiquidMetal sheen, subtle directional champagne spotlight, and custom horological dials built purely with Lutara's public API.",
                                            TextStyle::new(15, stone),
                                        )
                                        .wrap(),
                                    )
                                    .row(
                                        Row::new("lux_metrics")
                                            .spacing(0, 16)
                                            .card(
                                                Card::new(
                                                    "Amplitude",
                                                    Column::nested("lm1")
                                                        .spacing(14, 4)
                                                        .label(Label::new("lm1_k", "AMPLITUDE", mono_cap))
                                                        .label(Label::new("lm1_v", "298.4°", fonts.serif(26, ivory))),
                                                )
                                                .style(CardStyle::new().fill(Color::rgb(15, 16, 20)).border(gold_dim).radius(10)),
                                            )
                                            .card(
                                                Card::new(
                                                    "Beat Error",
                                                    Column::nested("lm2")
                                                        .spacing(14, 4)
                                                        .label(Label::new("lm2_k", "BEAT ERROR", mono_cap))
                                                        .label(Label::new("lm2_v", "0.1 ms", fonts.serif(26, gold))),
                                                )
                                                .style(CardStyle::new().fill(Color::rgb(15, 16, 20)).border(gold_dim).radius(10)),
                                            )
                                            .card(
                                                Card::new(
                                                    "Daily Rate",
                                                    Column::nested("lm3")
                                                        .spacing(14, 4)
                                                        .label(Label::new("lm3_k", "DAILY RATE", mono_cap))
                                                        .label(Label::new("lm3_v", "+0.4 s/d", fonts.serif(26, ivory))),
                                                )
                                                .style(CardStyle::new().fill(Color::rgb(15, 16, 20)).border(gold_dim).radius(10)),
                                            ),
                                    ),
                            )
                            .accent(Material::gold().border(2.0))
                            .accent(Light::spot(0.18, 0.12).color(gold).intensity(0.24))
                            .style(CardStyle::new().fill(card_bg).border(gold_dim).radius(14))
                            .elevation(14),
                        )
                        .card(
                            Card::new(
                                "Acoustic Tuning",
                                Column::nested("lr_bot")
                                    .spacing(22, 12)
                                    .label(Label::new("ac_h", "Fine Material & Acoustic Controls", serif_sub))
                                    .slider(Slider::new("s_torq", "Mainspring Torque (%)", 86, 0..=100, 2).accent(gold))
                                    .slider(Slider::new("s_damp", "Escapement Damping", 64, 0..=100, 2).accent(gold))
                                    .row(
                                        Row::new("lux_togs")
                                            .spacing(0, 16)
                                            .switch(Switch::new("sw_ch", "Tourbillon Cage Lock", true).accent(gold, onyx))
                                            .switch(Switch::new("sw_ni", "Night Lume Mode", false).accent(gold, onyx)),
                                    ),
                            )
                            .style(CardStyle::new().fill(card_bg).border(Color::rgb(68, 58, 42)).radius(14))
                            .elevation(12),
                        ),
                )
                .width(Width::flex(540)),
        );

    render_ui(fonts, onyx, view)
}

// =============================================================================
// 8. Clear Optical Glass — Configurable Thin vs Thick Optical Parameters Lab
// =============================================================================
fn scene_08_clear_optical_glass(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
    let dark_ink = Color::rgb(14, 18, 28);
    let white = Color::rgb(252, 254, 255);
    let soft_white = Color::rgb(220, 232, 248);

    let theme = Theme::dark()
        .surfaces(dark_ink, Color::rgb(22, 28, 42), Color::rgb(30, 38, 56))
        .ink(white, soft_white)
        .borders(
            Color(255, 255, 255, 120),
            Color(255, 255, 255, 56),
            Color::rgb(160, 220, 255),
        )
        .accent(Color::rgb(120, 210, 255), dark_ink)
        .radii(12, 20, 18);

    let glass_btn = ButtonStyle::new()
        .fill(Color(255, 255, 255, 42))
        .foreground(white)
        .border(Color(255, 255, 255, 110))
        .radius(14)
        .padding(14, 7)
        .shadow(0);

    let mono = fonts.mono(12, Color::rgb(218, 240, 255));

    let view = Column::new("glass_root", FRAME)
        .theme(theme)
        .spacing(28, 18)
        // Thin clear optical header bar
        .card(
            Card::new(
                "Optical Header",
                Column::nested("gl_hdr_c").spacing(0, 0).row(
                    Row::new("gl_hdr")
                        .align(Align::Center)
                        .justify(Justify::Between)
                        .spacing(18, 12)
                        .column(
                            Column::nested("gl_ht")
                                .spacing(0, 2)
                                .label(Label::new("gl_t", "Independent Optical Glass Freedom", fonts.bold(22, white)))
                                .label(Label::new("gl_s", "Compare thin clear glass, thick heavy slab refraction, matte frost, and fluted ribs side by side.", TextStyle::new(14, soft_white))),
                        )
                        .button(
                            Button::themed("gl_rst", "Inspect Optics")
                                .icon_from_provider(icons, "diamond")
                                .style(glass_btn),
                        )
                        .width(Width::Content),
                ),
            )
            .liquid_glass(
                LiquidGlass::clear()
                    .bevel(5)
                    .refraction(5)
                    .specular(80)
                    .rim_width(95)
                    .tint(Color(235, 246, 255, 20)),
            )
            .style(CardStyle::new().radius(18)),
        )
        // Top row: Thin Clear Glass vs Thick Heavy Optical Slab
        .row(
            Row::new("glass_row_top")
                .spacing(0, 22)
                .card(
                    Card::new(
                        "Thin Clear Glass",
                        Column::nested("thin_g")
                            .spacing(22, 10)
                            .label(Label::new("tg_k", "PRESET: LIQUIDGLASS::CLEAR()", mono))
                            .label(Label::new("tg_h", "Thin Minimalist Optical Pane", fonts.bold(20, white)))
                            .label(
                                Label::new(
                                    "tg_b",
                                    "bevel=5  refraction=5  dispersion=1  specular=70%  edge_absorption=70%  rim_width=0.90px. Crisp transparency without heavy edge distortion.",
                                    TextStyle::new(14, soft_white),
                                )
                                .wrap(),
                            )
                            .row(
                                Row::new("tg_acts")
                                    .spacing(0, 10)
                                    .button(Button::themed("tb1", "Thin Specular").style(glass_btn))
                                    .width(Width::Content)
                                    .badge(Badge::new("tb2", "IOR 1.48").variant(BadgeVariant::Accent).width(90))
                                    .width(Width::Fixed(92)),
                            )
                            .slider(Slider::new("tg_sl", "Bevel Thickness", 5, 1..=48, 1).accent(Color::rgb(160, 228, 255))),
                    )
                    .liquid_glass(
                        LiquidGlass::clear()
                            .bevel(5)
                            .refraction(5)
                            .dispersion(1)
                            .specular(70)
                            .edge_absorption(70)
                            .rim_width(90)
                            .tint(Color(240, 248, 255, 14)),
                    )
                    .style(CardStyle::new().radius(22)),
                )
                .card(
                    Card::new(
                        "Thick Optical Slab",
                        Column::nested("thick_g")
                            .spacing(22, 10)
                            .label(Label::new("kg_k", "PRESET: LIQUIDGLASS::THICK()", mono))
                            .label(Label::new("kg_h", "Thick Heavy Refractive Slab", fonts.bold(20, white)))
                            .label(
                                Label::new(
                                    "kg_b",
                                    "bevel=26  refraction=22  dispersion=18  specular=175%  edge_absorption=170%  rim_width=2.10px. Strong edge bending, dispersion, and optical depth.",
                                    TextStyle::new(14, soft_white),
                                )
                                .wrap(),
                            )
                            .row(
                                Row::new("kg_acts")
                                    .spacing(0, 10)
                                    .button(Button::themed("kb1", "Deep Lens").style(glass_btn))
                                    .width(Width::Content)
                                    .badge(Badge::new("kb2", "IOR 1.65").variant(BadgeVariant::Warning).width(90))
                                    .width(Width::Fixed(92)),
                            )
                            .slider(Slider::new("kg_sl", "Bevel Thickness", 26, 1..=48, 1).accent(Color::rgb(255, 200, 128))),
                    )
                    .liquid_glass(
                        LiquidGlass::thick()
                            .bevel(26)
                            .refraction(22)
                            .dispersion(18)
                            .ior(165)
                            .specular(175)
                            .edge_absorption(170)
                            .rim_width(210)
                            .tint(Color(232, 245, 255, 26)),
                    )
                    .style(CardStyle::new().radius(26)),
                ),
        )
        // Bottom row: Matte Frosted Glass vs Reeded Fluted Glass
        .row(
            Row::new("glass_row_bot")
                .spacing(0, 22)
                .card(
                    Card::new(
                        "Frosted Glass",
                        Column::nested("frost_g")
                            .spacing(22, 10)
                            .label(Label::new("fg_k", "PRESET: LIQUIDGLASS::FROSTED()", mono))
                            .label(Label::new("fg_h", "Architectural Frosted Diffuser", fonts.bold(19, white)))
                            .label(
                                Label::new(
                                    "fg_b",
                                    "frost=12  saturation=122%  rim_light=65%. Balanced privacy diffusion that preserves readable foreground typography and interactive controls.",
                                    TextStyle::new(14, soft_white),
                                )
                                .wrap(),
                            )
                            .checkbox(Checkbox::new("fg_c", "Preserve foreground text contrast", true).accent(Color::rgb(120, 210, 255), dark_ink)),
                    )
                    .liquid_glass(LiquidGlass::frosted().frost(12).saturation(122))
                    .style(CardStyle::new().radius(20)),
                )
                .card(
                    Card::new(
                        "Fluted Glass",
                        Column::nested("flute_g")
                            .spacing(22, 10)
                            .label(Label::new("fl_k", "PRESET: FLUTEDGLASS::REEDED()", mono))
                            .label(Label::new("fl_h", "Cylindrical Reeded Architectural Glass", fonts.bold(19, white)))
                            .label(
                                Label::new(
                                    "fl_b",
                                    "rib=16  angle=12°  refraction=78%  dispersion=10%. Directional ribbed optical relief sharing the exact same bounded backdrop pool.",
                                    TextStyle::new(14, soft_white),
                                )
                                .wrap(),
                            )
                            .progress_bar(ProgressBar::new("fl_p", "Backdrop Pool Utilization", 34)),
                    )
                    .fluted_glass(FlutedGlass::reeded().rib(16).angle(12).refraction(78).dispersion(10))
                    .style(CardStyle::new().radius(20)),
                ),
        );

    let mut scene = Scene::default();
    // Rich high-contrast architectural color-field backdrop so refraction & blur are immediately visible!
    scene.multi_gradient(
        FRAME,
        FRAME,
        0,
        MultiGradient::new(
            Ramp::Horizontal,
            &[
                (0, Color::rgb(14, 24, 58)),
                (35, Color::rgb(32, 68, 128)),
                (70, Color::rgb(112, 46, 128)),
                (100, Color::rgb(24, 34, 68)),
            ],
        )
        .unwrap(),
    );
    // Bold geometric optical test stripes & luminous orbs behind the glass panes
    for i in 0..14 {
        let x = 36 + i * 92;
        let col = match i % 3 {
            0 => Color::rgb(56, 224, 240),
            1 => Color::rgb(250, 122, 82),
            _ => Color::rgb(188, 118, 255),
        };
        scene.rounded_rect(Rect::new(x, 60, 26, 680), FRAME, 13, col.opacity(155));
    }
    scene.rounded_rect(
        Rect::new(180, 160, 220, 220),
        FRAME,
        110,
        Color::rgb(255, 196, 72).opacity(210),
    );
    scene.rounded_rect(
        Rect::new(760, 200, 260, 260),
        FRAME,
        130,
        Color::rgb(52, 232, 188).opacity(210),
    );
    scene.rounded_rect(
        Rect::new(460, 440, 280, 240),
        FRAME,
        120,
        Color::rgb(244, 78, 146).opacity(200),
    );

    let mut ui = Ui::default();
    ui.set_measured_view(view, &mut fonts.text);
    fonts.text.append_ui_sync(&mut scene, &mut ui).unwrap();
    scene
}

// =============================================================================
// 9. Futuristic Expressive — Cybernetic HUD, Glow, Electric & Radial CustomLayout
// =============================================================================
fn scene_09_futuristic_expressive(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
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
fn scene_10_custom_synth_rack(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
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
