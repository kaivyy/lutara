#![cfg(all(
    feature = "cpu-headless",
    feature = "visualization",
    feature = "editor"
))]
//! Integration tests for Lutara's completed reusable UI kit, enhanced controls
//! (`Badge` dots, `Slider` ticks & value bubbles, `Tabs::view_vertical`),
//! zero idle wakeups, and zero-duplicate full catalog visual showcases.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use lutara::{
    Accordion, Avatar, BadgeVariant, BarChart, BarMode, BarOrientation, ButtonSize, ButtonVariant,
    BytesHexSource, Card, ChartLegend, ChartSeries, ChartStyle, CircularProgress, CircularSlider,
    Color, ConfirmButton, ConfirmStage, CopyButton, DataGrid, Date, DatePicker, Dialog, DockTool,
    DonutChart, Drawer, DrawerSide, EmptyState, FieldGroup, FunnelChart, GridColumn, HeatmapChart,
    HexView, HoverCard, IconKind, IconSource, IconStyle, InputGroup, Kbd, KeyValue, LabelTone,
    LineChart, LiquidGlass, LoadingIndicator, MaskedInput, MultiSelect, NumberInput, OtpInput,
    Overlay, Pagination, PlanStep, PlanStepStatus, PropertyList, RadarChart, RadialBarChart,
    RangeSlider, Rating, ScrubInput, SearchInput, SectionHeader, Select, SelectOption,
    SettingsGroup, Sheet, SimpleGridSource, Skeleton, Sparkline, SpinnerVariant, SplitButton,
    SplitPane, StatCard, Stepper, Submenu, SurfaceStyle, TabStyle, Tabs, TagInput, Thinking,
    ThinkingStatus, Toast, ToggleGroup, ToolDock, TraceSpan, TraceSpanKind, TraceWaterfall,
    prelude::*,
};

const FONT: &[u8] =
    include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf");

fn register(seen: &mut HashSet<&'static str>, name: &'static str) {
    assert!(seen.insert(name), "duplicate component in showcase: {name}");
}

fn focused_key(ui: &Ui) -> Option<&'static str> {
    ui.semantics().find(|n| n.focused).map(|n| n.id.key())
}

fn card_panel(scope: &'static str, title: &str, inner: Column) -> Card {
    Card::titled(scope, title, inner)
        .elevation(4)
        .surface(SurfaceStyle::new().radius(12))
}

fn section_banner(scope: &'static str, title: &str, count_tag: &str) -> Row {
    Row::new(scope)
        .align(Align::Center)
        .spacing(0, 8)
        .label(Label::themed("title", title).tone(LabelTone::Subheading))
        .badge(
            Badge::new("tag", count_tag)
                .variant(BadgeVariant::Accent)
                .status_dot(true),
        )
        .width(Width::Content)
}

#[test]
fn badge_dot_slider_ticks_and_vertical_tabs() {
    let mut ui = Ui::default();
    ui.set_transitions(true);
    let build = |tab: &'static str| {
        Column::new("root", Rect::new(0, 0, 560, 420))
            .spacing(14, 10)
            .row(
                Row::new("badges")
                    .spacing(0, 8)
                    .badge(
                        Badge::new("b1", "Synced")
                            .variant(BadgeVariant::Success)
                            .status_dot(true),
                    )
                    .badge(Badge::new("b2", "Custom").dot(Color::rgb(99, 102, 241))),
            )
            .slider(
                Slider::new("gain", "Gain", 40, 0..=100, 10)
                    .ticks(6)
                    .show_value_bubble(true),
            )
            .column(
                Tabs::new("vtabs", tab)
                    .tab_style(TabStyle::Panel)
                    .tab("general", "General")
                    .tab("security", "Security")
                    .tab("billing", "Billing")
                    .view_vertical(),
            )
    };

    ui.set_view(build("general"));
    assert_eq!(ui.next_frame(), None);

    // Status-dot badge must measure wider than minimum width.
    let dot_w = ui
        .semantics()
        .find(|n| n.id.key() == "b1")
        .unwrap()
        .bounds
        .edges();
    assert!(dot_w[2] - dot_w[0] > 48);

    // Vertical tab list preserves Role::TabList and navigates via ArrowDown / ArrowUp / End.
    assert!(ui.semantics().any(|n| n.role == Role::TabList));
    let first_tab = ui
        .semantics()
        .find(|n| n.id.key() == "general")
        .unwrap()
        .target;
    ui.perform(first_tab, Action::Focus);
    ui.dispatch(Input::Key(Key::ArrowDown, KeyState::Down));
    assert_eq!(focused_key(&ui), Some("security"));
    ui.dispatch(Input::Key(Key::End, KeyState::Down));
    assert_eq!(focused_key(&ui), Some("billing"));
    ui.dispatch(Input::Key(Key::ArrowUp, KeyState::Down));
    assert_eq!(focused_key(&ui), Some("security"));
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    assert_eq!(
        ui.dispatch(Input::Key(Key::Enter, KeyState::Up))
            .unwrap()
            .key(),
        "security"
    );
}

#[test]
fn kit_components_semantics_interaction_and_zero_idle() {
    let mut ui = Ui::default();

    let view = Column::new("kit", Rect::new(0, 0, 1200, 4000))
        .spacing(12, 8)
        .column(
            Meter::segmented("m1", "Storage", 100.0)
                .warn_at(70.0)
                .segment(MeterSegment::new("Builds", 48.0))
                .segment(MeterSegment::new("Assets", 28.0))
                .view(),
        )
        .card(
            ContextMeter::new("cm1", "Claude Opus", 162_000, 200_000)
                .warn_at(80)
                .compact_label("Compact context")
                .segment(ContextSegment::new("System", 24_000))
                .segment(ContextSegment::new("History", 138_000))
                .view(),
        )
        .custom(
            AvatarGroup::new("ag1", "Reviewers")
                .item(AvatarItem::new("Arvy Kairi"))
                .item(AvatarItem::new("Maya Lin"))
                .item(AvatarItem::new("Niko Sato"))
                .item(AvatarItem::new("Sora Park"))
                .max_visible(3)
                .view(),
        )
        .row(InlineEdit::new("ie1", "Title", "Draft spec", true).view())
        .column(
            Countdown::new("cd1", "Release window", 93_784)
                .display_style(CountdownStyle::Boxed)
                .view(),
        )
        .column(ImageCompare::new("ic1", "Render parity", 45).view())
        .column(
            ActivityTimeline::new("tl1", "Pipeline")
                .item(
                    TimelineEntry::new("Build crate", "09:14")
                        .detail("Zero warnings across profiles")
                        .state(TimelineEntryState::Done),
                )
                .item(
                    TimelineEntry::new("Run GPU parity", "09:16").state(TimelineEntryState::Active),
                )
                .item(
                    TimelineEntry::new("Tag release", "Queued").state(TimelineEntryState::Pending),
                )
                .view(),
        )
        .card(
            FileCard::new("fc1", "theme-tokens.json", "14.2 KB · JSON")
                .badge("Verified", BadgeVariant::Success)
                .starred(true)
                .action_label("Open")
                .view(),
        )
        .column(
            FileUpload::new("fu1", "Drop archives")
                .file(UploadFile::new(
                    1,
                    "bundle.tar",
                    "1.4 MB",
                    UploadStatus::Error("Timeout".to_owned()),
                ))
                .view(),
        )
        .column(
            SortableList::new("sl1", "Queue")
                .removable(true)
                .item(SortableItem::new(10, "Typography pass").meta("Priority high"))
                .item(SortableItem::new(20, "GPU parity check"))
                .view(),
        )
        .row(AutosaveIndicator::new("as1", AutosaveState::Error("Offline sync".to_owned())).view())
        .column(PasswordStrength::new("ps1", "Passphrase", "Lutara#2026").view())
        .card(
            ButtonGroup::new("bg1", "Range")
                .selected("w")
                .item("d", "Day")
                .item("w", "Week")
                .item("m", "Month")
                .view(),
        )
        .card(
            ToolApproval::new("ta1", "run_shell", "Run parity harness on Vulkan adapter")
                .risk(ToolRisk::Write)
                .always_label("Always allow")
                .view(),
        )
        .column(
            Citations::new("ci1", "References")
                .selected(1)
                .source(
                    CitationSource::new(1, "lutara.kaivylabs.com", "Render Architecture")
                        .date("2026-12")
                        .excerpt("Zero external GPU allocations per steady frame."),
                )
                .source(CitationSource::new(2, "docs.rs", "Lutara Core API"))
                .view(),
        )
        .stack(
            LoadingOverlay::new(
                "lo1",
                false,
                Column::nested("inner").label(Label::themed("body", "Ready")),
            )
            .view(),
        );

    ui.set_view(view);
    assert_eq!(
        ui.next_frame(),
        None,
        "all kit components at rest (without Saving/active overlay) must schedule 0 idle redraws"
    );

    // Check PasswordStrength heuristic.
    assert_eq!(PasswordStrength::score(""), 0);
    assert_eq!(PasswordStrength::score("abc"), 0);
    assert_eq!(PasswordStrength::score("abcdefgh"), 1);
    assert_eq!(PasswordStrength::score("Lutara2026!"), 4);

    // Verify interactions propose exact scoped ElementIds.
    let save_t = ui
        .semantics()
        .find(|n| n.id.scope() == "ie1" && n.id.key() == "save")
        .unwrap()
        .target;
    assert_eq!(ui.perform(save_t, Action::Activate).unwrap().key(), "save");

    let compact_t = ui
        .semantics()
        .find(|n| n.id.key() == "compact")
        .unwrap()
        .target;
    assert_eq!(
        ui.perform(compact_t, Action::Activate).unwrap().key(),
        "compact"
    );

    let always_t = ui
        .semantics()
        .find(|n| n.id.key() == "always")
        .unwrap()
        .target;
    assert_eq!(
        ui.perform(always_t, Action::Activate).unwrap().key(),
        "always"
    );

    let retry_t = ui
        .semantics()
        .find(|n| n.id.scope() == "as1" && n.id.key() == "retry")
        .unwrap()
        .target;
    assert_eq!(
        ui.perform(retry_t, Action::Activate).unwrap().key(),
        "retry"
    );

    let split_t = ui
        .semantics()
        .find(|n| n.id.scope() == "ic1" && n.id.key() == "split")
        .unwrap()
        .target;
    ui.perform(split_t, Action::Increment);
    let split_id = ui
        .semantics()
        .find(|n| n.id.scope() == "ic1" && n.id.key() == "split")
        .unwrap()
        .id;
    assert_eq!(ui.slider_change(split_id), Some(46));

    // AutosaveIndicator::Saving activates spinner motion cleanly.
    ui.set_view(
        Column::new("saving_root", Rect::new(0, 0, 320, 80))
            .row(AutosaveIndicator::new("as_live", AutosaveState::Saving).view()),
    );
    assert!(ui.next_frame().is_some());
}

fn build_kit_expansion_view(w: i32, h: i32) -> Column {
    let theme = Theme::editorial();
    let white = Color::rgb(255, 255, 255);
    let sample_img = |bg: Color| -> lutara::RgbaImage {
        let mut px = vec![0_u8; 32 * 32 * 4];
        for (i, chunk) in px.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = i % 32;
            let y = i / 32;
            let stripe = ((x + y) % 8) < 2;
            let c = if stripe { bg.mix(white, 45) } else { bg };
            chunk[0] = c.0;
            chunk[1] = c.1;
            chunk[2] = c.2;
            chunk[3] = 255;
        }
        lutara::RgbaImage::new(32, 32, &px).unwrap()
    };

    let col_a = Column::nested("col_a")
        .spacing(0, 14)
        .card(card_panel(
            "p_badge_dots",
            "Badge · status_dot & dot",
            Column::nested("bd_c").spacing(0, 8).row(
                Row::new("bd_r")
                    .spacing(0, 8)
                    .wrap()
                    .badge(
                        Badge::new("b_ok", "Healthy")
                            .variant(BadgeVariant::Success)
                            .status_dot(true)
                            .pulse(true),
                    )
                    .badge(
                        Badge::new("b_warn", "Rate limit")
                            .variant(BadgeVariant::Warning)
                            .status_dot(true),
                    )
                    .badge(
                        Badge::new("b_err", "Failed")
                            .variant(BadgeVariant::Danger)
                            .status_dot(true),
                    )
                    .badge(Badge::new("b_ind", "Custom dot").dot(palette::VIOLET_600)),
            ),
        ))
        .card(card_panel(
            "p_slider_ticks",
            "Slider · ticks & value bubble",
            Column::nested("sl_c").spacing(0, 10).slider(
                Slider::new("vol_ticks", "Quantized Gain", 60, 0..=100, 10)
                    .ticks(6)
                    .show_value_bubble(true),
            ),
        ))
        .card(card_panel(
            "p_inline_edit",
            "InlineEdit",
            Column::nested("ie_c")
                .spacing(0, 8)
                .row(InlineEdit::new("ie_demo", "Project Name", "Lutara Desktop Kit", true).view()),
        ))
        .card(card_panel(
            "p_pwd_str",
            "PasswordStrength",
            Column::nested("ps_c")
                .spacing(0, 6)
                .column(PasswordStrength::new("ps_demo", "Workspace Key", "Lutara#2026").view()),
        ))
        .card(card_panel(
            "p_btn_group",
            "ButtonGroup",
            Column::nested("bg_c").spacing(0, 6).card(
                ButtonGroup::new("bg_demo", "Resolution")
                    .selected("week")
                    .item("day", "Day")
                    .item("week", "Week")
                    .item("month", "Month")
                    .item("year", "Year")
                    .view(),
            ),
        ))
        .card(card_panel(
            "p_countdown",
            "Countdown",
            Column::nested("cd_c")
                .spacing(0, 8)
                .column(Countdown::new("cd_demo", "Next release freeze", 184_512).view()),
        ))
        .card(card_panel(
            "p_vtabs",
            "Tabs::view_vertical",
            Column::nested("vt_c").spacing(0, 6).column(
                Tabs::new("vt_demo", "theme")
                    .tab_style(TabStyle::Panel)
                    .tab("general", "General")
                    .tab("theme", "Theme & Tokens")
                    .tab("security", "Security")
                    .view_vertical(),
            ),
        ));

    let col_b = Column::nested("col_b")
        .spacing(0, 14)
        .card(card_panel(
            "p_meter",
            "Meter (Segmented + warn_at)",
            Column::nested("mt_c").spacing(0, 6).column(
                Meter::segmented("mt_demo", "Bundle Quota", 100.0)
                    .warn_at(70.0)
                    .unit("MB")
                    .segment(MeterSegment::new("Core", 32.0))
                    .segment(MeterSegment::new("Shaders", 26.0))
                    .segment(MeterSegment::new("Fonts", 18.0))
                    .view(),
            ),
        ))
        .card(card_panel(
            "p_ctx_meter",
            "ContextMeter",
            Column::nested("cm_c").spacing(0, 6).card(
                ContextMeter::new("cm_demo", "Sonnet 4.5", 168_000, 200_000)
                    .warn_at(80)
                    .compact_label("Compact history")
                    .segment(ContextSegment::new("System", 22_000))
                    .segment(ContextSegment::new("Chat", 112_000))
                    .segment(ContextSegment::new("Tools", 34_000))
                    .view(),
            ),
        ))
        .card(card_panel(
            "p_tool_app",
            "ToolApproval",
            Column::nested("ta_c").spacing(0, 6).card(
                ToolApproval::new(
                    "ta_demo",
                    "apply_migration",
                    "Update 3 database indexes in staging schema",
                )
                .risk(ToolRisk::Destructive)
                .source("db/migrations/2026_04.sql")
                .args("ALTER TABLE sessions ADD INDEX idx_active(updated_at);")
                .always_label("Trust session")
                .view(),
            ),
        ))
        .card(card_panel(
            "p_citations",
            "Citations",
            Column::nested("ci_c").spacing(0, 6).column(
                Citations::new("ci_demo", "Sources")
                    .selected(1)
                    .source(
                        CitationSource::new(
                            1,
                            "lutara.kaivylabs.com",
                            "Zero-Allocation Layout Engine",
                        )
                        .date("2026-12")
                        .excerpt(
                            "Shared Taffy solver with sparse style overrides retains 0 B overhead.",
                        ),
                    )
                    .source(CitationSource::new(2, "w3.org", "WAI-ARIA Tablist Pattern"))
                    .source(CitationSource::new(3, "gpuweb.github.io", "WGSL Spec"))
                    .view(),
            ),
        ))
        .card(card_panel(
            "p_img_cmp",
            "ImageCompare",
            Column::nested("ic_c").spacing(0, 6).column(
                ImageCompare::new("ic_demo", "CPU vs Vulkan Parity", 44)
                    .labels("CPU", "Vulkan")
                    .height(120)
                    .view(),
            ),
        ));

    let col_c = Column::nested("col_c")
        .spacing(0, 14)
        .card(card_panel(
            "p_avatar_grp",
            "AvatarGroup",
            Column::nested("ag_c").spacing(0, 8).custom(
                AvatarGroup::new("ag_demo", "Maintainers")
                    .item(AvatarItem::new("Arvy Kairi").status(AvatarStatus::Online))
                    .item(AvatarItem::new("Maya Lin").status(AvatarStatus::Away))
                    .item(AvatarItem::new("Niko Sato").status(AvatarStatus::Busy))
                    .item(AvatarItem::new("Sora Park").status(AvatarStatus::Offline))
                    .item(AvatarItem::new("Devon Reed"))
                    .item(AvatarItem::new("Hana Cho"))
                    .max_visible(4)
                    .view(),
            ),
        ))
        .card(card_panel(
            "p_file_card",
            "FileCard",
            Column::nested("fc_c").spacing(0, 6).card(
                FileCard::new("fc_demo", "release-manifest.json", "28.4 KB · Signed")
                    .thumbnail(sample_img(palette::BLUE_600))
                    .badge("Ready", BadgeVariant::Success)
                    .starred(true)
                    .action_label("Inspect")
                    .selected(true)
                    .view(),
            ),
        ))
        .card(card_panel(
            "p_file_upload",
            "FileUpload",
            Column::nested("fu_c").spacing(0, 6).column(
                FileUpload::new("fu_demo", "Upload Shader Bundle")
                    .dragging(true)
                    .file(UploadFile::new(
                        1,
                        "glass.wgsl",
                        "4.8 KB",
                        UploadStatus::Done,
                    ))
                    .file(UploadFile::new(
                        2,
                        "icons.bin",
                        "112 KB",
                        UploadStatus::Uploading(68),
                    ))
                    .view(),
            ),
        ))
        .card(card_panel(
            "p_sortable",
            "SortableList",
            Column::nested("sl_demo_c").spacing(0, 6).column(
                SortableList::new("sl_demo", "Render Stages")
                    .removable(true)
                    .item(SortableItem::new(1, "Backdrop Blur").meta("Pass 1"))
                    .item(SortableItem::new(2, "Liquid Glass").meta("Pass 2"))
                    .item(SortableItem::new(3, "Glyph Masks").meta("Pass 3"))
                    .view(),
            ),
        ))
        .card(card_panel(
            "p_timeline",
            "ActivityTimeline",
            Column::nested("tl_c").spacing(0, 6).column(
                ActivityTimeline::new("tl_demo", "")
                    .item(
                        TimelineEntry::new("Published v0.1.0-dev.5", "14:20")
                            .badge("OK")
                            .detail("7 workspace crates synced")
                            .state(TimelineEntryState::Done),
                    )
                    .item(
                        TimelineEntry::new("Parity qualification", "Now")
                            .detail("Testing Intel UHD 630 Vulkan")
                            .state(TimelineEntryState::Active),
                    )
                    .item(
                        TimelineEntry::new("Website deploy", "Pending")
                            .state(TimelineEntryState::Pending),
                    )
                    .view(),
            ),
        ))
        .card(card_panel(
            "p_status_ov",
            "AutosaveIndicator & LoadingOverlay",
            Column::nested("as_lo_c")
                .spacing(0, 10)
                .row(AutosaveIndicator::new("as_demo", AutosaveState::Saving).view())
                .stack(
                    LoadingOverlay::new(
                        "lo_demo",
                        true,
                        Column::nested("bg_doc")
                            .spacing(12, 6)
                            .height(152)
                            .label(Label::themed("doc_t", "Workspace Canvas").tone(LabelTone::Body))
                            .label(
                                Label::themed("doc_d", "Background view dimmed safely")
                                    .tone(LabelTone::Muted),
                            ),
                    )
                    .height(152)
                    .label("Indexing...")
                    .cancel_label("Cancel")
                    .view(),
                ),
        ));

    let col_w = ((w - 48 - 32) / 3) as u16;
    Column::new("kit_showcase", Rect::new(0, 0, w, h))
        .theme(theme)
        .spacing(24, 16)
        .row(section_banner(
            "hero",
            "LUTARA · Kit Expansion & Control Enhancements",
            "16 New Components · Zero Duplicates",
        ))
        .row(
            Row::new("cols")
                .align(Align::Start)
                .spacing(0, 16)
                .column(col_a)
                .width(Width::Fixed(col_w))
                .column(col_b)
                .width(Width::Fixed(col_w))
                .column(col_c)
                .width(Width::Fixed(col_w)),
        )
}

fn render_view_to_ppm(
    build: impl Fn(i32, i32) -> Column,
    width: u16,
    focus_key: Option<&'static str>,
) -> std::io::Result<(u16, u16, Vec<u8>)> {
    let probe = build(i32::from(width), 14000);
    let mut probe_ui = Ui::default();
    probe_ui.set_view(probe);
    let max_b = probe_ui
        .semantics()
        .map(|n| n.bounds.edges()[3])
        .max()
        .unwrap_or(1400);
    let height = (max_b + 36).clamp(800, 9000) as u16;

    let mut ui = Ui::default();
    ui.set_transitions(true);
    ui.set_view(build(i32::from(width), i32::from(height)));
    let focus_t =
        focus_key.and_then(|k| ui.semantics().find(|n| n.id.key() == k).map(|n| n.target));
    if let Some(t) = focus_t {
        ui.perform(t, Action::Focus);
    }
    ui.advance_motion(Duration::from_millis(620));

    let mut text = TextEngine::new(FONT, "IBM Plex Sans")?;
    let mut scene = Scene::default();
    scene.rect(
        Rect::new(0, 0, i32::from(width), i32::from(height)),
        Rect::new(0, 0, i32::from(width), i32::from(height)),
        Theme::editorial().colors.background,
    );
    text.append_ui_sync(&mut scene, &mut ui)?;

    let mut surface = CpuSurface::new(u32::from(width), u32::from(height))?;
    surface.render(&scene);
    let mut ppm = Vec::new();
    surface.write_ppm(&mut ppm)?;
    Ok((width, height, ppm))
}

#[test]
fn kit_expansion_showcase_render() -> std::io::Result<()> {
    let (w, h, ppm) = render_view_to_ppm(build_kit_expansion_view, 1980, Some("vol_ticks"))?;
    let header = format!("P6\n{w} {h}\n255\n");
    let px = ppm.strip_prefix(header.as_bytes()).expect("PPM header");
    assert_eq!(px.len(), usize::from(w) * usize::from(h) * 3);
    assert!(px.iter().any(|&b| b != px[0]));
    if let Some(out) = std::env::var_os("LUTARA_KIT_SHOWCASE_PPM") {
        std::fs::write(out, &ppm)?;
    }
    Ok(())
}

fn build_master_all_components_view(half: u8, w: i32, h: i32) -> Column {
    let mut seen = HashSet::new();
    let sample_thumb = || -> lutara::RgbaImage {
        let mut px = vec![0_u8; 32 * 32 * 4];
        for (i, ch) in px.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = i % 32;
            let y = i / 32;
            ch[0] = (40 + x * 4) as u8;
            ch[1] = (110 + y * 3) as u8;
            ch[2] = 225;
            ch[3] = 255;
        }
        lutara::RgbaImage::new(32, 32, &px).unwrap()
    };

    // Column 1: Actions, Inputs & Choice
    let mut col1 = Column::nested("mc1").spacing(0, 10).row(section_banner(
        "s_forms",
        "Forms & Choice",
        "Col 1",
    ));

    register(&mut seen, "Button");
    register(&mut seen, "ConfirmButton");
    register(&mut seen, "SplitButton");
    register(&mut seen, "ButtonGroup");
    register(&mut seen, "ToggleGroup");
    register(&mut seen, "CopyButton");
    col1 = col1.card(card_panel(
        "m_actions",
        "Button · Confirm · Split · ButtonGroup · Toggle · Copy",
        Column::nested("ma_c")
            .spacing(0, 6)
            .row(
                Row::new("btns")
                    .spacing(0, 6)
                    .wrap()
                    .button(
                        Button::themed("bp", "Primary")
                            .variant(ButtonVariant::Primary)
                            .size(ButtonSize::Compact)
                            .shortcut("Cmd+S"),
                    )
                    .button(
                        Button::themed("bs", "Secondary")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Compact),
                    )
                    .button(
                        Button::themed("bo", "Outline")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Compact),
                    )
                    .button(
                        Button::themed("bg", "Ghost")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Compact),
                    )
                    .button(
                        Button::themed("bd", "Delete")
                            .variant(ButtonVariant::Destructive)
                            .size(ButtonSize::Compact),
                    ),
            )
            .row(
                Row::new("act2")
                    .align(Align::Center)
                    .spacing(0, 6)
                    .wrap()
                    .column(
                        ConfirmButton::new("m_conf", "Erase", ConfirmStage::Confirming)
                            .size(ButtonSize::Compact)
                            .progress(0.58)
                            .view(),
                    )
                    .row(
                        SplitButton::new(
                            "m_split",
                            Button::themed("deploy", "Deploy")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Compact),
                            Overlay::dropdown("menu", "Target").option(MenuItem::new(1, "Staging")),
                        )
                        .view(),
                    )
                    .card(
                        ButtonGroup::new("m_bg", "Span")
                            .selected("w")
                            .item("d", "1D")
                            .item("w", "7D")
                            .item("m", "30D")
                            .view(),
                    ),
            )
            .row(
                Row::new("act3")
                    .align(Align::Center)
                    .spacing(0, 6)
                    .wrap()
                    .row(
                        ToggleGroup::new("m_tg")
                            .item("b", "Bold", true)
                            .item("i", "Italic", false)
                            .item("c", "Code", false)
                            .view(),
                    )
                    .button(
                        CopyButton::new("m_cp", false)
                            .labels("Copy ID", "Copied")
                            .view(),
                    ),
            ),
    ));

    register(&mut seen, "Label");
    register(&mut seen, "TextInput");
    register(&mut seen, "TextArea");
    register(&mut seen, "PasswordStrength");
    register(&mut seen, "NumericInput");
    register(&mut seen, "ScrubInput");
    register(&mut seen, "SearchInput");
    register(&mut seen, "InputGroup");
    register(&mut seen, "MaskedInput");
    register(&mut seen, "OtpInput");
    register(&mut seen, "InlineEdit");
    col1 = col1.card(card_panel(
        "m_inputs",
        "Label · Inputs · PasswordStrength · Scrub · OTP · InlineEdit",
        Column::nested("mi_c")
            .spacing(0, 6)
            .row(
                Row::new("lbls")
                    .spacing(0, 8)
                    .wrap()
                    .label(Label::themed("lh", "Subhead").tone(LabelTone::Subheading))
                    .label(Label::themed("lb", "Body").tone(LabelTone::Body))
                    .label(Label::themed("lm", "Muted").tone(LabelTone::Muted))
                    .label(Label::themed("lc", "Caption").tone(LabelTone::Caption)),
            )
            .text_input(
                TextInput::new("m_ti", "Service Name", "lutara-renderer").placeholder("Enter name"),
            )
            .text_area(TextArea::new(
                "m_ta",
                "Release Notes",
                "Zero alloc redraws.\nFull parity ok.",
                2,
            ))
            .column(
                PasswordStrength::new("m_ps", "Passphrase", "Lutara#2026")
                    .show_rules(false)
                    .view(),
            )
            .row(
                Row::new("nums")
                    .align(Align::End)
                    .spacing(0, 6)
                    .numeric_input(NumberInput::new("m_ni", "Port", 8443, 1..=65535))
                    .row(ScrubInput::new("m_sc", "Opacity", "84").unit("%").view()),
            )
            .row(
                SearchInput::new("m_si", "Filter", "glass")
                    .clear_label("Reset")
                    .view(),
            )
            .row(
                InputGroup::new("m_ig", TextInput::new("host", "Domain", "lutara.dev"))
                    .prefix("https://")
                    .action(
                        Button::themed("ping", "Verify")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Compact),
                    )
                    .view(),
            )
            .text_input(MaskedInput::new("m_mi", "Phone", "(###) ###-####", "5552348910").view())
            .row(OtpInput::new("m_otp", 4, "4829").unwrap().view())
            .row(InlineEdit::new("m_ie", "Workspace", "KaivyLabs Studio", false).view()),
    ));

    register(&mut seen, "Checkbox");
    register(&mut seen, "RadioGroup");
    register(&mut seen, "Switch");
    register(&mut seen, "Slider");
    register(&mut seen, "RangeSlider");
    register(&mut seen, "CircularSlider");
    col1 = col1.card(card_panel(
        "m_choice",
        "Checkbox · RadioGroup · Switch · Sliders & CircularSlider",
        Column::nested("mc_c")
            .spacing(0, 6)
            .row(
                Row::new("bools")
                    .spacing(0, 12)
                    .wrap()
                    .checkbox(Checkbox::new("m_c1", "Checked", true))
                    .checkbox(Checkbox::new("m_c2", "Partial", false).indeterminate(true))
                    .switch(Switch::new("m_sw", "Glass FX", true)),
            )
            .radio_group(
                RadioGroup::new("m_rg", "Backend", Some("gpu"))
                    .option(RadioOption::new("gpu", "Native GPU (Vulkan / DX12)"))
                    .option(RadioOption::new("cpu", "Portable CPU / GDI")),
            )
            .slider(Slider::new("m_sl", "Master Gain", 70, 0..=100, 10).ticks(6))
            .column(
                RangeSlider::new("m_rs", "Frequency", 240..=820, 0..=1000)
                    .unwrap()
                    .step(20)
                    .liquid_thumb()
                    .view(),
            )
            .row(
                Row::new("dials")
                    .align(Align::Center)
                    .spacing(0, 12)
                    .circular_slider(
                        CircularSlider::new("m_cs", "Mix", 64, 0..=100, 2).diameter(78),
                    ),
            ),
    ));

    // Column 2: Pickers, Navigation & Overlays
    let mut col2 = Column::nested("mc2").spacing(0, 10).row(section_banner(
        "s_nav",
        "Pickers, Navigation & Overlays",
        "Col 2",
    ));

    register(&mut seen, "Select");
    register(&mut seen, "MultiSelect");
    register(&mut seen, "ComboBox");
    register(&mut seen, "DatePicker");
    register(&mut seen, "TimePicker");
    register(&mut seen, "Rating");
    register(&mut seen, "TagInput");
    register(&mut seen, "FieldGroup");
    register(&mut seen, "SettingsGroup");
    col2 = col2.card(card_panel(
        "m_pickers",
        "Select · MultiSelect · ComboBox · Date/Time · Rating · Tags · FieldGroup",
        Column::nested("mp_c")
            .spacing(0, 6)
            .overlay(
                Select::new("m_sel", "Preset", Some(1))
                    .option(1, "Editorial")
                    .option(2, "Studio")
                    .view(),
            )
            .row(
                ComboBox::new(
                    "m_cb",
                    "Adapter",
                    "UHD",
                    Some(1),
                    vec![
                        SelectOption::new(1, "UHD 630"),
                        SelectOption::new(2, "Softbuffer"),
                    ],
                )
                .unwrap()
                .view(),
            )
            .column(
                MultiSelect::from_options(
                    "m_ms",
                    "Targets",
                    &[
                        SelectOption::new(1, "Linux").selected(true),
                        SelectOption::new(2, "Windows").selected(true),
                        SelectOption::new(3, "Headless"),
                    ],
                )
                .unwrap()
                .list_height(72)
                .view("", 0),
            )
            .column(DatePicker::new("m_dp", Date::new(2026, 12, 18).unwrap()).view())
            .row(Row::time_choices("m_tp", 9, 30, &[(9, 0), (9, 30), (14, 0)]).unwrap())
            .row(Rating::new("m_rt", "Quality", 4, 5).unwrap().view())
            .column(TagInput::new("m_ti2", "Tags", vec!["rust".into(), "native".into()], "").view())
            .column(
                FieldGroup::new("m_fg", "Output")
                    .description("Isolated from repo sources")
                    .view(Column::nested("fg_in").spacing(0, 0).badge(
                        Badge::new("path", "/var/tmp/lutara").variant(BadgeVariant::Neutral),
                    )),
            )
            .column(
                SettingsGroup::new("m_sg", "Telemetry", "Deterministic diagnostics").into_column(),
            ),
    ));

    register(&mut seen, "Tabs");
    register(&mut seen, "Sidebar");
    register(&mut seen, "Accordion");
    register(&mut seen, "Breadcrumb");
    register(&mut seen, "Submenu");
    register(&mut seen, "Pagination");
    register(&mut seen, "Stepper");
    register(&mut seen, "ActionBar");
    register(&mut seen, "ToolDock");
    col2 = col2.card(card_panel(
        "m_nav",
        "Tabs · Sidebar · Accordion · Breadcrumb · Menu · Pagination · Stepper · ToolDock",
        Column::nested("mn_c")
            .spacing(0, 6)
            .row(
                Tabs::new("m_tabs_h", "ui")
                    .glass_pill()
                    .tab("core", "Core")
                    .tab("ui", "UI Kit")
                    .tab("fx", "Glass FX")
                    .view(),
            )
            .column(Column::sidebar(
                "m_side",
                "Workspace Sidebar",
                "dx",
                [
                    Button::themed("vk", "Vulkan").align(TextAlign::Start),
                    Button::themed("dx", "DX12").align(TextAlign::Start),
                ],
            ))
            .column(
                Accordion::new("m_acc", "FAQ", Some("a1"))
                    .section(Button::themed("a1", "Zero external deps?"), || {
                        Column::nested("acc_b").label(Label::themed("ab", "Yes, 100% pure Rust."))
                    })
                    .section(Button::themed("a2", "Idle wakeups?"), || {
                        Column::nested("acc_b2").label(Label::themed("ab2", "Zero wakeups."))
                    })
                    .build(),
            )
            .row(
                Breadcrumb::new("m_bc", "Cargo.toml")
                    .ancestor("root", "lutara")
                    .ancestor("ui", "lutara-ui")
                    .view(),
            )
            .row(Row::menu_bar(
                "m_mb",
                "Main Menu",
                [Submenu::new("m_sub", "File")
                    .item(1, "New Scene")
                    .group("Export", vec![MenuItem::new(2, "PNG")])
                    .view()],
            ))
            .row(Pagination::new("m_pg", 2, 8).view())
            .row(Stepper::new("m_st", 2, 4).view())
            .card(
                ActionBar::new("m_ab", "3 staged")
                    .action(Button::themed("commit", "Review").size(ButtonSize::Compact))
                    .view(),
            )
            .card(
                ToolDock::new("m_td", "move")
                    .tool(DockTool::new("move", "Move", IconKind::Move))
                    .tool(DockTool::new("rot", "Rotate", IconKind::Rotate))
                    .separator()
                    .tool(DockTool::new("scale", "Scale", IconKind::Scale))
                    .view(),
            ),
    ));

    register(&mut seen, "Dialog");
    register(&mut seen, "AlertDialog");
    register(&mut seen, "Drawer");
    register(&mut seen, "Sheet");
    register(&mut seen, "HoverCard");
    register(&mut seen, "Overlay::popover");
    register(&mut seen, "Overlay::tooltip");
    col2 = col2.card(card_panel(
        "m_overlays",
        "Dialog · AlertDialog · Drawer · Sheet · HoverCard · Popover · Tooltip",
        Column::nested("mo_c").spacing(0, 0).row(
            Row::new("mo_r")
                .align(Align::Center)
                .spacing(0, 6)
                .wrap()
                .overlay(Dialog::new("m_dlg", "Dialog", "Inspector").view())
                .overlay(
                    AlertDialog::new("m_adlg", "Reset", "Reset theme?")
                        .confirm_label("Confirm")
                        .view(),
                )
                .overlay(Drawer::new("m_drw", "Drawer", "Layers", DrawerSide::Left).view())
                .overlay(Sheet::new("m_sht", "Sheet", "Filters", DrawerSide::Right).view())
                .overlay(HoverCard::new("m_hc", "@kaivy", "KaivyLabs UI").view())
                .overlay(Overlay::popover(
                    "m_pop",
                    "Popover",
                    "Contextual lazy panel",
                ))
                .overlay(Overlay::tooltip("m_tip", "Tooltip", "Zero-alloc hint")),
        ),
    ));

    // Column 3: Feedback, Display & Reusable Kit
    let mut col3 = Column::nested("mc3").spacing(0, 10).row(section_banner(
        "s_disp",
        "Feedback, Display & Kit",
        "Col 3",
    ));

    register(&mut seen, "Toast");
    register(&mut seen, "Callout");
    register(&mut seen, "Banner");
    register(&mut seen, "ProgressBar");
    register(&mut seen, "CircularProgress");
    register(&mut seen, "Spinner");
    register(&mut seen, "Skeleton");
    register(&mut seen, "EmptyState");
    register(&mut seen, "AutosaveIndicator");
    register(&mut seen, "LoadingOverlay");
    register(&mut seen, "LoadingIndicator");
    col3 = col3.card(card_panel(
        "m_feedback",
        "Toast · Callout · Banner · Progress · 5 Spinners · Skeleton · Autosave · LoadingOverlay",
        Column::nested("mf_c")
            .spacing(0, 6)
            .row(Toast::new("m_tst", "Preset saved locally").view())
            .card(
                Callout::new(
                    "m_cal",
                    "Parity Verified",
                    "CPU and GPU outputs match within 2 LSB.",
                )
                .view(),
            )
            .card(Banner::new("m_ban", "Preview release 0.1.0-dev.5").view())
            .progress_bar(ProgressBar::new("m_pb", "Asset pipeline", 76))
            .row(
                Row::new("prog_sp")
                    .align(Align::Center)
                    .spacing(0, 8)
                    .wrap()
                    .row(CircularProgress::new("m_cp2", "Build", 82).size(40).view())
                    .width(Width::Content)
                    .spinner(
                        Spinner::new("sp1", "Ring")
                            .variant(SpinnerVariant::Ring)
                            .size(16),
                    )
                    .width(Width::Content)
                    .spinner(
                        Spinner::new("sp2", "Dots")
                            .variant(SpinnerVariant::Dots)
                            .size(16),
                    )
                    .width(Width::Content)
                    .spinner(
                        Spinner::new("sp3", "Bars")
                            .variant(SpinnerVariant::Bars)
                            .size(16),
                    )
                    .width(Width::Content)
                    .spinner(
                        Spinner::new("sp4", "Orbit")
                            .variant(SpinnerVariant::Orbit)
                            .size(16),
                    )
                    .width(Width::Content)
                    .spinner(
                        Spinner::new("sp5", "Dual")
                            .variant(SpinnerVariant::DualRing)
                            .size(16),
                    )
                    .width(Width::Content),
            )
            .row(
                Row::new("sk_as")
                    .align(Align::Center)
                    .spacing(0, 8)
                    .skeleton(Skeleton::circle("sk_c", 26).shimmer(true))
                    .width(Width::Fixed(26))
                    .skeleton(Skeleton::line("sk_l", 12).shimmer(true))
                    .loading_indicator(LoadingIndicator::new("m_li", "Wait")),
            )
            .row(AutosaveIndicator::new("m_as", AutosaveState::Saved("just now".into())).view())
            .column(EmptyState::new("m_es", "No alerts", "All parity gates passed.").view())
            .stack(
                LoadingOverlay::new(
                    "m_lo",
                    true,
                    Column::nested("lo_in")
                        .spacing(10, 4)
                        .height(132)
                        .label(Label::themed("bg", "Behind scrim")),
                )
                .label("Uploading...")
                .height(132)
                .view(),
            ),
    ));

    register(&mut seen, "Badge");
    register(&mut seen, "Avatar");
    register(&mut seen, "AvatarGroup");
    register(&mut seen, "Icon");
    register(&mut seen, "StatCard");
    register(&mut seen, "Kbd");
    register(&mut seen, "KeyValue");
    register(&mut seen, "SectionHeader");
    register(&mut seen, "Separator");
    register(&mut seen, "Countdown");
    register(&mut seen, "ImageCompare");
    register(&mut seen, "ActivityTimeline");
    register(&mut seen, "FileCard");
    register(&mut seen, "FileUpload");
    register(&mut seen, "SortableList");
    register(&mut seen, "PropertyList");
    register(&mut seen, "AspectRatioContainer");
    col3 = col3.card(card_panel(
        "m_display",
        "Badge · Avatar · Icon · StatCard · Countdown · ImageCompare · File · Sortable",
        Column::nested("md_c")
            .spacing(0, 6)
            .row(
                Row::new("id_row")
                    .align(Align::Center)
                    .spacing(0, 8)
                    .wrap()
                    .avatar(Avatar::new("m_av", "Arvy Kairi"))
                    .width(Width::Content)
                    .custom(
                        AvatarGroup::new("m_ag", "Team")
                            .item(AvatarItem::new("Maya Lin").status(AvatarStatus::Online))
                            .item(AvatarItem::new("Niko Sato").status(AvatarStatus::Away))
                            .item(AvatarItem::new("Sora Park").status(AvatarStatus::Busy))
                            .max_visible(2)
                            .view(),
                    )
                    .width(Width::Content)
                    .badge(
                        Badge::new("m_bdg", "Online")
                            .variant(BadgeVariant::Success)
                            .status_dot(true),
                    )
                    .width(Width::Content)
                    .badge(Kbd::new("m_kbd", "Ctrl+P").view())
                    .width(Width::Content)
                    .icon(Icon::from_source(
                        "m_ic_vec",
                        "",
                        IconSource::BuiltinStyled(
                            IconKind::Spark,
                            IconStyle::new().size(18).color(palette::BLUE_600),
                        ),
                    ))
                    .width(Width::Fixed(20)),
            )
            .separator(Separator::new("m_sep"))
            .row(
                SectionHeader::new("m_sh", "Overview")
                    .subtitle("Core metrics")
                    .view(),
            )
            .card(
                StatCard::new("m_sc2", "Idle Power", "0.0%")
                    .trend("+0 wakeups", BadgeVariant::Success)
                    .view(),
            )
            .row(KeyValue::new("m_kv", "Engine", "Wgpu + Softbuffer").view())
            .column(
                Countdown::new("m_cd", "Freeze", 5420)
                    .display_style(CountdownStyle::Inline)
                    .view(),
            )
            .column(ImageCompare::new("m_ic2", "Diff", 50).height(64).view())
            .column(
                ActivityTimeline::new("m_tl", "")
                    .item(
                        TimelineEntry::new("Verified 7 crates", "09:00")
                            .state(TimelineEntryState::Done),
                    )
                    .item(
                        TimelineEntry::new("Running tests", "Now")
                            .state(TimelineEntryState::Active),
                    )
                    .view(),
            )
            .card(
                FileCard::new("m_fc", "showcase.png", "412 KB · RGBA")
                    .thumbnail(sample_thumb())
                    .starred(true)
                    .view(),
            )
            .column(
                FileUpload::new("m_fu", "Attach bundle")
                    .file(UploadFile::new(1, "log.json", "9 KB", UploadStatus::Done))
                    .view(),
            )
            .column(
                SortableList::new("m_sl2", "Layers")
                    .item(SortableItem::new(1, "Foreground"))
                    .view(),
            )
            .scroll_area(PropertyList::new("m_pl", "Info", 56, 2, 26, 0).view(|i| {
                if i == 0 {
                    (1, "Version".into(), "0.1.0-dev.5".into())
                } else {
                    (2, "Unsafe".into(), "0 lines".into())
                }
            }))
            .column(
                AspectRatioContainer::new(
                    "m_ar",
                    300,
                    5,
                    1,
                    Column::nested("ar_wrap").card(Card::new(
                        "5:1",
                        Column::nested("ar_c").spacing(4, 0).label(
                            Label::themed("ar_l", "AspectRatioContainer (5:1)")
                                .tone(LabelTone::Caption),
                        ),
                    )),
                )
                .unwrap()
                .view(),
            ),
    ));

    // Column 4: AI Kit, All 10 Chart Families, DataGrid, HexView, Workspace & Editor
    let mut col4 = Column::nested("mc4").spacing(0, 10).row(section_banner(
        "s_data",
        "AI, Charts, Data & Studio",
        "Col 4",
    ));

    register(&mut seen, "Meter");
    register(&mut seen, "ContextMeter");
    register(&mut seen, "Thinking");
    register(&mut seen, "AgentPlan");
    register(&mut seen, "ToolApproval");
    register(&mut seen, "Citations");
    register(&mut seen, "TraceWaterfall");
    col4 = col4.card(card_panel(
        "m_ai",
        "Meter · Context · Thinking · AgentPlan · ToolApproval · Citations · Trace",
        Column::nested("mai_c")
            .spacing(0, 6)
            .column(
                Meter::segmented("m_mt", "VRAM", 40.0)
                    .warn_at(70.0)
                    .unit("MiB")
                    .segment(MeterSegment::new("UI", 18.0))
                    .segment(MeterSegment::new("Atlas", 11.0))
                    .view(),
            )
            .card(
                ContextMeter::new("m_cm", "Opus 4.5", 142_000, 200_000)
                    .compact_label("Compact")
                    .segment(ContextSegment::new("Context", 110_000))
                    .segment(ContextSegment::new("Tools", 32_000))
                    .view(),
            )
            .card(
                Thinking::new("m_th", "Reasoning", ThinkingStatus::Done)
                    .duration_seconds(3)
                    .expanded(true)
                    .step("Verified zero memory leak.")
                    .view(),
            )
            .card(
                AgentPlan::new("m_ap", "Release Plan")
                    .step(PlanStep::new("Audit", PlanStepStatus::Done))
                    .step(PlanStep::new("Render", PlanStepStatus::Running))
                    .view(),
            )
            .card(
                ToolApproval::new("m_ta2", "cargo_test", "Run offline test suite")
                    .risk(ToolRisk::Read)
                    .view(),
            )
            .column(
                Citations::new("m_ci", "Sources")
                    .selected(1)
                    .source(
                        CitationSource::new(1, "lutara.dev", "Core Specs")
                            .excerpt("Strict zero-unsafe contract."),
                    )
                    .view(),
            )
            .card(
                TraceWaterfall::new("m_wf", "Frame Trace")
                    .bar_width(110)
                    .span(TraceSpan::new("layout", 0, 120).kind(TraceSpanKind::Agent))
                    .span(
                        TraceSpan::new("raster", 125, 240)
                            .depth(1)
                            .kind(TraceSpanKind::Model),
                    )
                    .view(),
            ),
    ));

    register(&mut seen, "LineChart");
    register(&mut seen, "AreaChart");
    register(&mut seen, "BarChart");
    register(&mut seen, "DonutChart");
    register(&mut seen, "PieChart");
    register(&mut seen, "RadialBarChart");
    register(&mut seen, "FunnelChart");
    register(&mut seen, "RadarChart");
    register(&mut seen, "HeatmapChart");
    register(&mut seen, "Sparkline");
    col4 = col4.card(card_panel(
        "m_charts",
        "All 10 Charts · Line · Area · Bar · Donut · Pie · Radial · Funnel · Radar · Heat · Spark",
        Column::nested("mch_c")
            .spacing(0, 6)
            .row(
                Row::new("ch_r1")
                    .spacing(0, 8)
                    .custom(
                        LineChart::new("ch_ln", "Line")
                            .categories(&["M", "T", "W", "T", "F"])
                            .series_auto("FPS", vec![58.0, 60.0, 59.0, 60.0, 60.0])
                            .smooth(true)
                            .legend(ChartLegend::None)
                            .size(255, 118)
                            .view(),
                    )
                    .custom(
                        AreaChart::new("ch_ar", "Area")
                            .categories(&["Q1", "Q2", "Q3", "Q4"])
                            .series(ChartSeries::new(
                                "MiB",
                                vec![36.0, 29.0, 24.0, 21.0],
                                palette::BLUE_600,
                            ))
                            .legend(ChartLegend::None)
                            .size(255, 118)
                            .view(),
                    ),
            )
            .row(
                Row::new("ch_r2")
                    .spacing(0, 8)
                    .custom(
                        BarChart::new("ch_br", "Bar")
                            .categories(&["Lin", "Win", "Head"])
                            .series_auto("Pass", vec![94.0, 91.0, 98.0])
                            .orientation(BarOrientation::Vertical)
                            .mode(BarMode::Grouped)
                            .legend(ChartLegend::None)
                            .size(255, 118)
                            .view(),
                    )
                    .custom(
                        RadarChart::new("ch_rd", "Radar")
                            .axes(&["Speed", "RAM", "Glass", "A11y", "API"])
                            .series(ChartSeries::new(
                                "Lutara",
                                vec![95.0, 92.0, 96.0, 88.0, 94.0],
                                palette::BLUE_600,
                            ))
                            .legend(ChartLegend::None)
                            .size(255, 118)
                            .view(),
                    ),
            )
            .row(
                Row::new("rad_fn")
                    .spacing(0, 6)
                    .custom(
                        DonutChart::new("ch_dn", "Donut")
                            .slice("UI", 55.0, palette::BLUE_600)
                            .slice("GPU", 45.0, palette::EMERALD_600)
                            .center_label("100%", "OK")
                            .legend(ChartLegend::None)
                            .size(126, 114)
                            .view(),
                    )
                    .custom(
                        DonutChart::pie("ch_pie", "Pie")
                            .slice("Safe", 88.0, palette::INDIGO_600)
                            .slice("Idle", 12.0, palette::AMBER_600)
                            .legend(ChartLegend::None)
                            .size(126, 114)
                            .view(),
                    )
                    .custom(
                        RadialBarChart::new("ch_rb", "Radial")
                            .ring("CPU", 86.0, palette::BLUE_600)
                            .ring("Mem", 62.0, palette::VIOLET_600)
                            .legend(ChartLegend::None)
                            .size(126, 114)
                            .view(),
                    )
                    .custom(
                        FunnelChart::new("ch_fn", "Funnel")
                            .stage("In", 100.0, palette::BLUE_600)
                            .stage("Go", 64.0, palette::CYAN_600)
                            .stage("Ok", 42.0, palette::EMERALD_600)
                            .size(126, 114)
                            .view(),
                    ),
            )
            .row(
                Row::new("ch_r4")
                    .align(Align::Center)
                    .spacing(0, 8)
                    .custom(
                        HeatmapChart::new("ch_hm", "Heatmap")
                            .rows(&["R1", "R2"])
                            .cols(&["C1", "C2", "C3"])
                            .values(vec![vec![0.2, 0.8, 0.5], vec![0.9, 0.4, 0.7]])
                            .style(ChartStyle::new().legend(ChartLegend::None))
                            .size(255, 102)
                            .view(),
                    )
                    .custom(
                        Sparkline::area("ch_sp", [12.0, 18.0, 15.0, 27.0, 23.0, 34.0])
                            .color(palette::EMERALD_600)
                            .size(255, 68)
                            .view(),
                    ),
            ),
    ));

    register(&mut seen, "DataTable");
    register(&mut seen, "DataGrid");
    register(&mut seen, "HexView");
    register(&mut seen, "SplitPane");
    register(&mut seen, "Custom");
    register(&mut seen, "StatusBar");
    let grid_src = Arc::new(SimpleGridSource::new(
        vec![GridColumn::new("Crate", 120), GridColumn::new("State", 90)],
        vec![
            vec!["lutara-core".into(), "Verified".into()],
            vec!["lutara-ui".into(), "0 unsafe".into()],
        ],
    ));
    let hex_src = Arc::new(BytesHexSource::new(vec![
        0x4C, 0x55, 0x54, 0x41, 0x52, 0x41, 0x30, 0x35,
    ]));
    let (_, grad_fields) = lutara::editor::gradient_editor(
        "m_grad",
        lutara::Ramp::Horizontal,
        &[(0, palette::BLUE_600), (100, palette::EMERALD_600)],
        0,
    )
    .unwrap();
    register(&mut seen, "DiffViewer");
    register(&mut seen, "GradientEditor");
    col4 = col4.card(card_panel(
        "m_studio",
        "DataTable · DataGrid · HexView · DiffViewer · GradientEditor · Split · StatusBar",
        Column::nested("mst_c")
            .spacing(0, 6)
            .scroll_area(
                lutara::List::new("m_tbl", "Targets", 54, 2, 26, 0).table(|i| {
                    Row::new("trow")
                        .keyed(i as u64 + 1)
                        .spacing(0, 10)
                        .label(Label::themed(
                            "os",
                            if i == 0 { "Linux" } else { "Windows" },
                        ))
                        .label(
                            Label::themed("be", if i == 0 { "Vulkan" } else { "DX12" })
                                .tone(LabelTone::Muted),
                        )
                }),
            )
            .data_grid(DataGrid::new("m_dg", "Crates", grid_src).height(100))
            .hex_view(HexView::new("m_hx", "Header", hex_src).height(64))
            .scroll_area(lutara::editor::diff_view(
                lutara::List::new("m_diff", "Diff", 60, 2, 28, 0),
                |i| {
                    (
                        i as u64 + 1,
                        if i == 0 {
                            lutara::editor::DiffRow::Removed("let vram = 192;")
                        } else {
                            lutara::editor::DiffRow::Added("let vram = 8;")
                        },
                    )
                },
            ))
            .column(grad_fields)
            .split_pane(SplitPane::new(
                "m_sp2",
                48,
                140,
                70,
                Column::nested("sp_l")
                    .spacing(6, 0)
                    .label(Label::themed("l", "Inspector")),
                Column::nested("sp_r")
                    .spacing(6, 0)
                    .label(Label::themed("r", "Viewport")),
            ))
            .card(
                Card::new(
                    "Liquid Glass",
                    Column::nested("lg_in").spacing(10, 4).label(
                        Label::themed("lg_t", "LiquidGlass + Specular").tone(LabelTone::Subheading),
                    ),
                )
                .liquid_glass(LiquidGlass::default()),
            )
            .row(
                Row::status_bar("m_sb", "Ready")
                    .label(Label::themed("sb_l", "Ln 1, Col 1").tone(LabelTone::Caption))
                    .label(Label::themed("sb_r", "UTF-8 · LF").tone(LabelTone::Caption)),
            ),
    ));

    let col_w = ((w - 40 - 12) / 2) as u16;
    let (left, right, title) = if half == 0 {
        (
            col1,
            col2,
            "Sheet 1 of 2: Forms, Pickers, Navigation, Overlays",
        )
    } else {
        (
            col3,
            col4,
            "Sheet 2 of 2: Feedback, Display, AI, Charts, Data",
        )
    };
    Column::new("master_showcase", Rect::new(0, 0, w, h))
        .theme(Theme::editorial())
        .spacing(20, 12)
        .row(section_banner(
            "master_hero",
            &format!("LUTARA Component Catalog (0.1.0-dev.5) · {title}"),
            &format!("{} Distinct Components · Zero Duplicates", seen.len()),
        ))
        .row(
            Row::new("m_cols")
                .align(Align::Start)
                .spacing(0, 12)
                .column(left)
                .width(Width::Fixed(col_w))
                .column(right)
                .width(Width::Fixed(col_w)),
        )
}

#[test]
fn all_components_zero_duplicate_showcase() -> std::io::Result<()> {
    for half in 0..2_u8 {
        let (w, h, ppm) = render_view_to_ppm(
            move |w, h| build_master_all_components_view(half, w, h),
            1560,
            Some("m_sl"),
        )?;
        let header = format!("P6\n{w} {h}\n255\n");
        let px = ppm.strip_prefix(header.as_bytes()).expect("PPM header");
        assert_eq!(px.len(), usize::from(w) * usize::from(h) * 3);
        assert!(px.iter().any(|&b| b != px[0]));
        if let Some(dir) = std::env::var_os("LUTARA_MASTER_SHOWCASE_DIR") {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("master-{half}.ppm")),
                &ppm,
            )?;
        }
    }
    Ok(())
}
