//! Integration tests for universal text/style customization, canonical beginner-friendly
//! component builders, completed catalog components, and shadcn-style ergonomic controls.

use lutara::prelude::*;

#[test]
fn universal_text_and_style_customization_works_on_core_widgets() {
    let custom_font = TextStyle::new(16, Color::rgb(12, 34, 56));
    let btn = Button::themed("save", "Old")
        .text("Simpan Sekarang")
        .text_style(custom_font);
    let lbl = Label::themed("title", "Old")
        .text("Judul Baru")
        .color(Color::rgb(200, 10, 20))
        .font_size(20);
    let badge = Badge::new("status", "Old")
        .text("Aktif")
        .text_style(custom_font)
        .variant(BadgeVariant::Success);
    let ov = Overlay::dialog("dlg", "Old", "Old body")
        .label("Buka Dialog")
        .body("Isi baru")
        .text_style(custom_font)
        .option(MenuItem::new(1, "Old").text("Lanjut"));
    let card = Card::titled(
        "card_scope",
        "Ringkasan",
        Column::nested("inner").label(lbl).badge(badge),
    )
    .label("Kartu Ringkasan")
    .surface(SurfaceStyle::default().radius(12));

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 800, 600))
            .card(card)
            .button(btn)
            .overlay(ov),
    );
    let labels: Vec<String> = ui.semantics().map(|n| n.label.to_owned()).collect();
    assert!(labels.iter().any(|l| l == "Simpan Sekarang"));
    assert!(labels.iter().any(|l| l == "Judul Baru"));
    assert!(labels.iter().any(|l| l == "Aktif"));
    assert!(labels.iter().any(|l| l == "Buka Dialog"));
    assert!(labels.iter().any(|l| l == "Ringkasan"));
}

#[test]
fn date_picker_and_multi_select_support_full_localization_and_options() {
    const ID_MONTHS: [&str; 12] = [
        "Januari",
        "Februari",
        "Maret",
        "April",
        "Mei",
        "Juni",
        "Juli",
        "Agustus",
        "September",
        "Oktober",
        "November",
        "Desember",
    ];
    const ID_DAYS: [&str; 7] = ["Sn", "Sl", "Rb", "Km", "Jm", "Sb", "Mg"];

    let start = Date::new(2028, 2, 14).unwrap();
    let end = Date::new(2028, 2, 18).unwrap();
    let picker = DatePicker::new("cal", start)
        .range(end)
        .nav_labels("Sebelumnya", "Berikutnya")
        .month_names(ID_MONTHS)
        .weekday_names(ID_DAYS)
        .day_variants(
            ButtonVariant::Ghost,
            ButtonVariant::Outline,
            ButtonVariant::Primary,
        )
        .row_gap(6);

    let opts = vec![
        SelectOption::new(1, "Desain").selected(true),
        SelectOption::new(2, "Teknik"),
        SelectOption::new(3, "Riset").disabled(true),
    ];
    let multi = MultiSelect::from_options("tim", "Cari tim", &opts)
        .unwrap()
        .search_labels("Ketik nama tim…", "Hapus")
        .summary_labels("dipilih", "hasil")
        .empty_label("Tidak ditemukan")
        .list_height(120);

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 960, 720))
            .column(picker.view())
            .column(multi.view("", 0)),
    );
    let labels: Vec<String> = ui.semantics().map(|n| n.label.to_owned()).collect();
    assert!(labels.iter().any(|l| l == "Sebelumnya"));
    assert!(labels.iter().any(|l| l == "Berikutnya"));
    assert!(labels.iter().any(|l| l == "Februari 2028"));
    assert!(labels.iter().any(|l| l == "Sn"));
    assert!(labels.iter().any(|l| l == "Hapus"));
    assert!(
        labels
            .iter()
            .any(|l| l.contains("1 dipilih") && l.contains("3 hasil"))
    );
}

#[test]
fn masked_input_otp_combobox_and_range_slider_behave_deterministically() {
    assert_eq!(
        MaskedInput::format_masked("###-###-####", "0812345678"),
        "081-234-5678"
    );
    assert_eq!(
        MaskedInput::extract_raw("###-###-####", "081-234-5678"),
        "0812345678"
    );
    assert_eq!(OtpInput::sanitize_paste(6, "ab12-34 5678"), "123456");
    assert!(OtpInput::new("otp", 3, "").is_none());
    assert!(OtpInput::new("otp", 9, "").is_none());

    let masked = MaskedInput::new("phone", "Telepon", "###-###-####", "0812345678")
        .placeholder("000-000-0000")
        .view();
    let otp_plain = OtpInput::new("otp_plain", 6, "123456")
        .unwrap()
        .label_prefix("Kode")
        .view();
    let otp_secret = OtpInput::new("otp_secret", 4, "9876")
        .unwrap()
        .masked(true)
        .view();
    let combo = ComboBox::new(
        "country",
        "Negara",
        "ind",
        Some(1),
        vec![
            SelectOption::new(1, "Indonesia"),
            SelectOption::new(2, "India"),
            SelectOption::new(3, "Jepang"),
        ],
    )
    .unwrap()
    .placeholder("Cari negara…")
    .trigger_label("Pilih")
    .view();
    let range = RangeSlider::new("budget", "Anggaran", 20..=80, 0..=100)
        .unwrap()
        .step(5)
        .thumb_suffixes("minimal", "maksimal")
        .summary_separator("sampai")
        .view();

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 960, 800))
            .text_input(masked)
            .row(otp_plain)
            .row(otp_secret)
            .row(combo)
            .column(range),
    );
    // Secret OTP slots must not expose cleartext digits in semantics.
    for node in ui.semantics() {
        if node.id.scope() == "otp_secret"
            && let Some(ed) = &node.editable
        {
            assert!(ed.value.is_empty() || !ed.value.contains('9'));
        }
    }
    assert!(
        ui.semantics()
            .any(|n| n.label.contains("Anggaran: 20 sampai 80"))
    );
    assert!(
        ui.semantics()
            .any(|n| n.label == "Anggaran minimal" && n.role == Role::Slider)
    );
    assert!(
        ui.semantics()
            .any(|n| n.label == "Anggaran maksimal" && n.role == Role::Slider)
    );
}

#[test]
fn canonical_builders_overlays_and_shadcn_components_compose_cleanly() {
    let aspect = AspectRatioContainer::new(
        "video",
        640,
        16,
        9,
        Column::nested("inner").label(Label::themed("cap", "16:9")),
    )
    .unwrap();
    assert_eq!(aspect.resolved_rect(), Rect::new(0, 0, 640, 360));

    let drawer = Drawer::new("nav_drawer", "Menu", "Navigasi", DrawerSide::Left)
        .close_label("Tutup")
        .content(|| Column::nested("dc").label(Label::themed("item", "Beranda")));
    assert_eq!(drawer.side(), DrawerSide::Left);

    let sheet = Sheet::new("filter_sheet", "Filter", "Saring Data", DrawerSide::Right)
        .description("Pilih kriteria")
        .close_label("Selesai");
    assert_eq!(sheet.side(), DrawerSide::Right);

    let hover = HoverCard::new("user_card", "@kaivy", "KaivyLabs Maintainer");
    let submenu = Submenu::new("file_menu", "File").item(1, "New").group(
        "Export",
        vec![MenuItem::new(2, "PNG"), MenuItem::new(3, "WebP")],
    );

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 1080, 4000))
            .row(
                Tabs::new("tabs", "home")
                    .tab("home", "Beranda")
                    .tab("set", "Setelan")
                    .view(),
            )
            .overlay(
                Select::new("lang", "Bahasa", Some(1))
                    .option(1, "Indonesia")
                    .option(2, "English")
                    .view(),
            )
            .overlay(
                Dialog::new("about", "Tentang", "Lutara UI")
                    .action(1, "OK")
                    .view(),
            )
            .overlay(
                AlertDialog::new("del", "Hapus", "Yakin?")
                    .cancel_label("Batal")
                    .confirm_label("Hapus")
                    .view(),
            )
            .overlay(drawer.view())
            .overlay(sheet.view())
            .overlay(hover.view())
            .overlay(submenu.view())
            .row(
                Pagination::new("pg", 2, 5)
                    .nav_labels("Sebelumnya", "Berikutnya")
                    .of_word("dari")
                    .view(),
            )
            .row(
                Stepper::new("st", 1, 3)
                    .nav_labels("Kembali", "Lanjut")
                    .step_words("Langkah", "dari")
                    .view(),
            )
            .column(
                EmptyState::new("empty", "Belum ada data", "Tambahkan item baru")
                    .icon(IconKind::Spark)
                    .action(Button::themed("add", "Tambah"))
                    .view(),
            )
            .card(
                StatCard::new("kpi", "Pengguna Aktif", "12.480")
                    .trend("+14%", BadgeVariant::Success)
                    .view(),
            )
            .numeric_input(NumberInput::new("qty", "Jumlah", 5, 1..=99))
            .row(
                Breadcrumb::new("bc", "Detail")
                    .ancestor("root", "Beranda")
                    .view(),
            )
            .row(
                Toast::new("toast", "Tersimpan")
                    .dismiss_label("Tutup")
                    .view(),
            )
            .row(
                SplitButton::new(
                    "sb",
                    Button::themed("run", "Jalankan"),
                    Overlay::dropdown("more", "Lainnya").option(MenuItem::new(1, "Simpan")),
                )
                .view(),
            )
            .row(
                SearchInput::new("srch", "Cari", "lutara")
                    .placeholder("Ketik…")
                    .clear_label("Bersihkan")
                    .view(),
            )
            .column(SettingsGroup::new("sg", "Umum", "Atur preferensi").into_column())
            .scroll_area(
                PropertyList::new("pl", "Info", 72, 2, 32, 0)
                    .view(|i| (i as u64, format!("K{i}"), format!("V{i}"))),
            )
            .row(CircularProgress::new("cp", "Unduhan", 75).view())
            .column(aspect.view())
            .row(
                ToggleGroup::new("tg")
                    .item("bold", "B", true)
                    .item("italic", "I", false)
                    .view(),
            )
            .badge(Kbd::new("kbd", "Ctrl+K").view())
            .card(
                Callout::new("co", "Tips", "Gunakan tema kustom")
                    .tone(CalloutTone::Info)
                    .tag_label("Info")
                    .view(),
            )
            .row(Rating::new("rate", "Penilaian", 4, 5).unwrap().view())
            .column(
                TagInput::new("tags", "Label", vec!["rust".into(), "gui".into()], "native")
                    .add_label("Tambah")
                    .view(),
            )
            .button(
                CopyButton::new("cpb", false)
                    .labels("Salin", "Tersalin")
                    .view(),
            )
            .row(
                InputGroup::new("ig", TextInput::new("url", "Domain", "lutara"))
                    .prefix("https://")
                    .suffix(".com")
                    .view(),
            )
            .card(
                ActionBar::new("ab", "3 dipilih")
                    .action(Button::themed("arch", "Arsipkan"))
                    .view(),
            )
            .card(
                Banner::new("bn", "Versi preview tersedia")
                    .tone(CalloutTone::Success)
                    .dismiss_label("Tutup")
                    .view(),
            )
            .row(
                SectionHeader::new("sh", "Ringkasan")
                    .subtitle("Data terbaru")
                    .action(Button::themed("ref", "Muat ulang"))
                    .view(),
            )
            .column(
                FieldGroup::new("fg", "Nama Proyek")
                    .description("Nama unik")
                    .error("Wajib diisi")
                    .view(Column::nested("fgi").text_input(TextInput::new("p", "Nama", ""))),
            )
            .row(KeyValue::new("kv", "Versi", "0.1.0-dev.4").view()),
    );
    let labels: Vec<String> = ui.semantics().map(|n| n.label.to_owned()).collect();
    assert!(labels.iter().any(|l| l == "2 dari 5"));
    assert!(labels.iter().any(|l| l == "Pengguna Aktif"));
    assert!(labels.iter().any(|l| l == "Ctrl+K"));
    assert!(labels.iter().any(|l| l == "Salin"));
    assert!(labels.iter().any(|l| l == "75%"));
}

#[cfg(feature = "visualization")]
#[test]
fn pie_donut_and_radar_charts_render_and_hit_test() {
    use lutara::Canvas;
    use lutara::plot::Axis;
    use lutara::visual::{Chart, PieSlice, RadarSeries};

    let rect = Rect::new(0, 0, 240, 240);
    let axis = Axis::new(0.0, 1.0).unwrap();
    let chart = Chart::new(rect, axis, axis).unwrap();
    let slices = [
        PieSlice::new(50.0, Color::rgb(59, 130, 246)),
        PieSlice::new(30.0, Color::rgb(16, 185, 129)),
        PieSlice::new(20.0, Color::rgb(245, 158, 11)),
    ];

    let mut scene = Scene::default();
    let mut canvas = Canvas::new(&mut scene, rect, 1.0).unwrap();
    assert_eq!(chart.pie(&mut canvas, &slices).unwrap(), 3);
    assert_eq!(chart.donut(&mut canvas, &slices, 0.55).unwrap(), 3);
    // Center of donut hole must not hit; right side (angle ~90 deg -> 25% of total) hits slice 0.
    assert_eq!(chart.pie_hit_test(&slices, 0.55, [120.0, 120.0]), None);
    assert_eq!(chart.pie_hit_test(&slices, 0.55, [200.0, 120.0]), Some(0));

    let s1 = RadarSeries::new(&[0.9, 0.7, 0.8, 0.6, 0.85], Color::rgb(59, 130, 246))
        .fill(Color(59, 130, 246, 64));
    assert_eq!(
        chart
            .radar(&mut canvas, 5, 4, Color::rgb(120, 120, 130), &[s1])
            .unwrap(),
        1
    );
    let mut surface = CpuSurface::new(240, 240).unwrap();
    surface.render(&scene);
    assert!(surface.rgba().iter().any(|&b| b != 0));
}

#[cfg(all(feature = "cpu-headless", feature = "visualization"))]
#[test]
fn zinc_light_and_dark_themes_render_clean_showcase() {
    use lutara::{TabStyle, TextEngine};

    let font_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    );
    let Ok(font_bytes) = std::fs::read(font_path) else {
        // Optional external fixture absent in packaged tarball builds; verify logic build only.
        return;
    };
    let mut text = TextEngine::new(&font_bytes, "IBM Plex Sans").unwrap();
    let out_dir = std::env::var_os("LUTARA_SHOWCASE_OUT");

    for (slug, theme) in [
        ("shadcn-zinc-light", Theme::zinc()),
        ("shadcn-zinc-dark", Theme::zinc_dark()),
    ] {
        let w = 1280u32;
        let h = 920u32;
        let dp = DatePicker::new("cal", Date::new(2026, 12, 17).unwrap());
        let range = RangeSlider::new("budget", "Monthly Budget ($)", 120..=380, 0..=500).unwrap();
        let rating = Rating::new("score", "Quality", 4, 5).unwrap();
        let otp = OtpInput::new("otp", 6, "4829").unwrap();

        let left = Column::nested("left")
            .spacing(0, 12)
            .card(
                Card::titled(
                    "controls",
                    "Interactive Controls",
                    Column::nested("controls_body")
                        .spacing(0, 12)
                        .row(
                            Row::new("buttons")
                                .spacing(0, 8)
                                .button(Button::themed("b1", "Primary").variant(ButtonVariant::Primary))
                                .width(Width::Content)
                                .button(
                                    Button::themed("b2", "Secondary")
                                        .variant(ButtonVariant::Secondary),
                                )
                                .width(Width::Content)
                                .button(Button::themed("b3", "Outline").variant(ButtonVariant::Outline))
                                .width(Width::Content)
                                .button(Button::themed("b4", "Ghost").variant(ButtonVariant::Ghost))
                                .width(Width::Content)
                                .button(
                                    Button::themed("b5", "Destructive")
                                        .variant(ButtonVariant::Destructive),
                                )
                                .width(Width::Content),
                        )
                        .row(
                            Row::new("toggles_row")
                                .align(Align::Center)
                                .spacing(0, 12)
                                .row(
                                    ToggleGroup::new("fmt")
                                        .item("b", "Bold", true)
                                        .item("i", "Italic", false)
                                        .item("u", "Underline", false)
                                        .view(),
                                )
                                .width(Width::Content)
                                .row(rating.view())
                                .width(Width::Content)
                                .button(CopyButton::new("copy_tok", false).view())
                                .width(Width::Content),
                        )
                        .column(range.view())
                        .column(
                            TagInput::new(
                                "tags",
                                "Framework Tags",
                                vec![
                                    "Native Rust".to_owned(),
                                    "Zero Unsafe".to_owned(),
                                    "WCAG AA".to_owned(),
                                ],
                                "shadcn-ready",
                            )
                            .view(),
                        )
                        .row(otp.view()),
                ),
            )
            .card(
                Callout::new(
                    "tip",
                    "Unrestricted Visual Freedom",
                    "Every text label, spacing token, radius, and surface style can be customized at runtime without forking Lutara.",
                )
                .tone(CalloutTone::Info)
                .view(),
            );

        let right = Column::nested("right")
            .spacing(0, 12)
            .card(
                Banner::new(
                    "status_banner",
                    "All 7 workspace crates passed CI (482.5 KiB total).",
                )
                .tone(CalloutTone::Success)
                .dismiss_label("Dismiss")
                .view(),
            )
            .card(Card::titled(
                "calendar_card",
                "Interactive Calendar",
                dp.view(),
            ))
            .card(Card::titled(
                "summary_card",
                "System Summary",
                Column::nested("summary_body")
                    .spacing(0, 8)
                    .row(CircularProgress::new("build_prog", "Qualification", 92).view())
                    .row(KeyValue::new("kv1", "Catalog", "122 components · 35 recipes").view())
                    .row(KeyValue::new("kv2", "Dependencies", "0 new crates (329 locked)").view()),
            ))
            .card(
                ActionBar::new("bulk", "3 items selected")
                    .action(
                        Button::themed("export", "Export")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Compact),
                    )
                    .action(
                        Button::themed("apply", "Apply Theme")
                            .variant(ButtonVariant::Primary)
                            .size(ButtonSize::Compact),
                    )
                    .view(),
            );

        let root = Column::new("root", Rect::new(0, 0, w as i32, h as i32))
            .theme(theme)
            .spacing(20, 14)
            .row(
                Row::new("topbar")
                    .align(Align::Center)
                    .spacing(0, 12)
                    .row(
                        SectionHeader::new("hdr", "Lutara Design System")
                            .subtitle("Native performance. Limitless design.")
                            .view(),
                    )
                    .card(
                        Tabs::new("nav", "overview")
                            .tab_style(TabStyle::Segmented)
                            .active_style(
                                ButtonStyle::new()
                                    .fill(theme.colors.primary)
                                    .foreground(theme.colors.on_primary)
                                    .radius(20),
                            )
                            .tab("overview", "Overview")
                            .tab("components", "Components")
                            .tab("tokens", "Tokens")
                            .track(
                                CardStyle::new()
                                    .padding(3)
                                    .fill(theme.colors.secondary)
                                    .border(theme.colors.border_subtle)
                                    .radius(22),
                            ),
                    )
                    .width(Width::Content)
                    .badge(Kbd::new("cmdk", "Ctrl+K").view())
                    .width(Width::Content),
            )
            .row(
                Row::new("kpis")
                    .spacing(0, 12)
                    .card(
                        StatCard::new("kpi1", "Distinct Components", "122")
                            .trend("+12 deferred closed", BadgeVariant::Success)
                            .view(),
                    )
                    .card(
                        StatCard::new("kpi2", "Compressed Workspace", "482 KiB")
                            .trend("7 crates · 0 unsafe", BadgeVariant::Accent)
                            .view(),
                    )
                    .card(
                        StatCard::new("kpi3", "External Deps (Logic)", "2")
                            .trend("329 locked pins", BadgeVariant::Neutral)
                            .view(),
                    ),
            )
            .row(
                Row::new("main_grid")
                    .spacing(0, 16)
                    .column(left)
                    .column(right),
            );

        let mut ui = Ui::default();
        ui.set_measured_view(root, &mut text);
        let mut scene = Scene::default();
        let full = Rect::new(0, 0, w as i32, h as i32);
        scene.rect(full, full, theme.colors.background);
        text.append_ui_sync(&mut scene, &mut ui).unwrap();

        let mut surface = CpuSurface::new(w, h).unwrap();
        surface.render(&scene);
        assert!(surface.rgba().iter().any(|&b| b != 0));

        if let Some(dir) = &out_dir {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            let ppm_path = dir.join(format!("{slug}.ppm"));
            let mut ppm = Vec::with_capacity((w * h * 3) as usize + 32);
            ppm.extend_from_slice(format!("P6\n{w} {h}\n255\n").as_bytes());
            for px in surface.rgba().as_chunks::<4>().0 {
                ppm.extend_from_slice(&px[..3]);
            }
            std::fs::write(&ppm_path, ppm).unwrap();
        }
    }
}

#[test]
fn dual_thumb_range_slider_pointer_keyboard_and_zero_idle_springs() {
    use std::time::Duration;

    let mut ui = Ui::default();
    ui.set_transitions(true);
    let mk = |low: i32, high: i32, pct: i32, radio: &'static str| {
        Column::new("root", Rect::new(0, 0, 420, 320))
            .column(
                RangeSlider::new("band", "Range", low..=high, 0..=100)
                    .unwrap()
                    .step(5)
                    .view(),
            )
            .row(CircularProgress::new("ring", "Status", pct).view())
            .radio_group(
                RadioGroup::new("mode", "Mode", Some(radio))
                    .option(RadioOption::new("a", "Alpha"))
                    .option(RadioOption::new("b", "Beta")),
            )
    };

    ui.set_view(mk(20, 80, 30, "a"));
    assert_eq!(ui.next_frame(), None);

    let lower_bounds = ui
        .semantics()
        .find(|n| n.id.key() == "lower" && n.role == Role::Slider)
        .unwrap()
        .bounds;
    let upper_bounds = ui
        .semantics()
        .find(|n| n.id.key() == "upper" && n.role == Role::Slider)
        .unwrap()
        .bounds;
    // Both thumbs share the exact same single-track vertical bounds.
    assert_eq!(lower_bounds, upper_bounds);
    let mid_y = (lower_bounds.edges()[1] + lower_bounds.edges()[3]) / 2;

    // Clicking left of midpoint grabs lower thumb; clicking right grabs upper thumb.
    let left_x = lower_bounds.edges()[0] + 40;
    let id_low = ui.dispatch(Input::PointerDown {
        x: left_x,
        y: mid_y,
    });
    assert_eq!(id_low.map(|i| i.key()), Some("lower"));
    assert!(ui.slider_change(id_low.unwrap()).unwrap() < 20);
    ui.dispatch(Input::PointerUp {
        x: left_x,
        y: mid_y,
    });

    let right_x = upper_bounds.edges()[2] - 25;
    let id_high = ui.dispatch(Input::PointerDown {
        x: right_x,
        y: mid_y,
    });
    assert_eq!(id_high.map(|i| i.key()), Some("upper"));
    assert!(ui.slider_change(id_high.unwrap()).unwrap() > 80);
    ui.dispatch(Input::PointerUp {
        x: right_x,
        y: mid_y,
    });

    // Updating values drives smooth springs on RangeSlider, CircularProgress, and RadioOption,
    // and converges deterministically back to zero idle redraws / zero retained scalars.
    ui.set_view(mk(35, 65, 85, "b"));
    assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
    assert!(ui.advance_motion(Duration::from_millis(32)));
    for _ in 0..80 {
        ui.advance_motion(Duration::from_millis(20));
    }
    assert_eq!(ui.next_frame(), None);
}

#[cfg(feature = "cpu-headless")]
#[test]
fn builtin_icon_styling_applies_color_size_and_rotation_within_cache_bounds() {
    use lutara::{TextEngine, palette};

    let font_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    );
    let Ok(font_bytes) = std::fs::read(font_path) else {
        return;
    };
    let mut text = TextEngine::new(&font_bytes, "IBM Plex Sans").unwrap();
    let mut render = |icon: Icon| -> Vec<u8> {
        let mut ui = Ui::default();
        ui.set_measured_view(
            Column::new("r", Rect::new(0, 0, 80, 80))
                .spacing(12, 0)
                .icon(icon),
            &mut text,
        );
        let mut scene = Scene::default();
        scene.rect(
            Rect::new(0, 0, 80, 80),
            Rect::new(0, 0, 80, 80),
            Color::rgb(12, 14, 18),
        );
        text.append_ui_sync(&mut scene, &mut ui).unwrap();
        let mut surf = CpuSurface::new(80, 80).unwrap();
        surf.render(&scene);
        surf.rgba().to_vec()
    };

    let plain = render(Icon::new("star", "", IconKind::Star));
    let styled = render(
        Icon::new("star", "", IconKind::Star)
            .size(28)
            .color(palette::AMBER_500)
            .rotation(18.0),
    );
    assert_ne!(
        plain, styled,
        "built-in icon styling must affect rendered pixels"
    );
    let (entries, bytes) = text.vector_icon_stats();
    assert!(entries <= 64 && bytes <= 128 * 1024);
}

#[test]
fn slider_and_range_slider_full_customization_and_liquid_swell_spring() {
    use lutara::{BackdropBlur, LiquidGlass, SliderStyle, palette};
    use std::time::Duration;

    let mut ui = Ui::default();
    ui.set_transitions(true);

    let custom_style = SliderStyle::new()
        .track_height(16)
        .track_radius(8)
        .track_color(palette::ZINC_800)
        .fill_color(palette::EMERALD_500)
        .track_border(palette::ZINC_600)
        .track_border_width(2)
        .thumb_size(34, 24)
        .thumb_radius(12)
        .thumb_fill(Color::rgb(255, 255, 255))
        .thumb_border_width(0)
        .thumb_shadow(10)
        .thumb_shadow_offset(0, 3)
        .press_swell(20, 30);

    let view = Column::new("root", Rect::new(0, 0, 440, 360))
        .spacing(12, 10)
        .slider(Slider::new("plain", "Plain", 50, 0..=100, 1))
        .slider(Slider::new("thick", "Thick Custom", 60, 0..=100, 1).style(custom_style))
        .slider(
            Slider::new("liquid", "Liquid", 50, 0..=100, 1)
                .track_height(10)
                .fill_color(palette::BLUE_500)
                .liquid_thumb(),
        )
        .slider(
            Slider::new("frosted", "Frosted", 40, 0..=100, 1)
                .track_height(12)
                .thumb_size(26, 18)
                .thumb_backdrop(BackdropBlur::new(8).tint(Color(255, 255, 255, 48))),
        )
        .column(
            RangeSlider::new("dual", "Liquid Range", 25..=75, 0..=100)
                .unwrap()
                .track_height(10)
                .fill_color(palette::INDIGO_500)
                .thumb_liquid_glass(LiquidGlass::capsule().rim_width(0).rim_light(0))
                .view(),
        );

    ui.set_view(view);
    assert_eq!(ui.next_frame(), None);

    let plain_b = ui
        .semantics()
        .find(|n| n.id.key() == "plain" && n.role == Role::Slider)
        .unwrap()
        .bounds;
    let thick_b = ui
        .semantics()
        .find(|n| n.id.key() == "thick" && n.role == Role::Slider)
        .unwrap()
        .bounds;
    let liquid_b = ui
        .semantics()
        .find(|n| n.id.key() == "liquid" && n.role == Role::Slider)
        .unwrap()
        .bounds;

    // Adaptive row height grows cleanly for tall custom thumbs/tracks without clipping.
    assert!(
        (thick_b.edges()[3] - thick_b.edges()[1]) > (plain_b.edges()[3] - plain_b.edges()[1]),
        "tall custom slider thumb must expand row height automatically"
    );

    // Pressing the liquid-glass slider thumb wakes the zero-RAM press_swell spring;
    // releasing settles cleanly back to 0 active scalars (next_frame() == None).
    let cx = (liquid_b.edges()[0] + liquid_b.edges()[2]) / 2;
    let cy = liquid_b.edges()[3] - 16;
    ui.dispatch(Input::PointerDown { x: cx, y: cy });
    assert_eq!(
        ui.next_frame(),
        Some(Duration::from_millis(16)),
        "pressing a LiquidGlass slider must drive its press_swell spring"
    );
    assert!(ui.advance_motion(Duration::from_millis(48)));
    ui.dispatch(Input::PointerUp { x: cx, y: cy });
    assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
    for _ in 0..80 {
        ui.advance_motion(Duration::from_millis(20));
    }
    assert_eq!(
        ui.next_frame(),
        None,
        "released press_swell spring must converge and drain to zero idle work"
    );

    // Verify custom CPU rendering produces distinct pixels across slider variants.
    #[cfg(feature = "cpu-headless")]
    {
        use lutara::TextEngine;
        let font_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        );
        if let Ok(font_bytes) = std::fs::read(font_path) {
            let mut text = TextEngine::new(&font_bytes, "IBM Plex Sans").unwrap();
            let mut render_slider = |s: Slider| -> Vec<u8> {
                let mut local = Ui::default();
                local.set_measured_view(
                    Column::new("r", Rect::new(0, 0, 260, 80))
                        .spacing(8, 0)
                        .slider(s),
                    &mut text,
                );
                let mut scene = Scene::default();
                scene.rect(
                    Rect::new(0, 0, 260, 80),
                    Rect::new(0, 0, 260, 80),
                    Color::rgb(12, 14, 18),
                );
                text.append_ui_sync(&mut scene, &mut local).unwrap();
                let mut surf = CpuSurface::new(260, 80).unwrap();
                surf.render(&scene);
                surf.rgba().to_vec()
            };
            let p_default = render_slider(Slider::new("a", "Default", 50, 0..=100, 1));
            let p_thick = render_slider(
                Slider::new("a", "Default", 50, 0..=100, 1)
                    .track_height(16)
                    .track_radius(0)
                    .thumb_size(12, 26)
                    .thumb_radius(2)
                    .thumb_border_width(0),
            );
            let p_liquid = render_slider(
                Slider::new("a", "Default", 50, 0..=100, 1)
                    .track_height(10)
                    .liquid_thumb(),
            );
            assert_ne!(p_default, p_thick);
            assert_ne!(p_default, p_liquid);
            assert_ne!(p_thick, p_liquid);
        }
    }
}

#[test]
fn circular_slider_polar_vertical_keyboard_colors_and_zero_idle_springs() {
    use lutara::{CircularSlider, CircularSliderStyle, color};
    use std::time::Duration;

    // Verify compile-time color! macro and Color::parse work across ordinary widgets.
    assert_eq!(color!("red"), Color::RED);
    assert_eq!(color!("#0000"), Color::TRANSPARENT);
    assert_eq!(color!("#ff3b30"), Color::rgb(255, 59, 48));
    assert_eq!(
        Color::parse("rgba(16, 185, 129, 0.5)"),
        Some(Color(16, 185, 129, 128))
    );

    let mut ui = Ui::default();
    ui.set_transitions(true);
    let dial_style = CircularSliderStyle::new()
        .diameter(104)
        .track_thickness(10)
        .ticks(11)
        .fill_color(color!("red"))
        .center_fill(color!("#0000"))
        .thumb_border_width(0);

    let view = Column::new("root", Rect::new(0, 0, 440, 360))
        .spacing(12, 12)
        .row(
            Row::new("knobs")
                .spacing(0, 16)
                .circular_slider(
                    CircularSlider::new("dial", "Boost", 20, 0..=100, 5)
                        .style(dial_style)
                        .unit("%"),
                )
                .width(Width::Content)
                .circular_slider(
                    CircularSlider::ring("ring", "Glass Ring", 50, 0..=100, 1)
                        .liquid_center()
                        .liquid_thumb()
                        .fill_color(color!("#3b82f6")),
                )
                .width(Width::Content),
        );
    ui.set_view(view);
    assert_eq!(ui.next_frame(), None);

    let dial_b = ui
        .semantics()
        .find(|n| n.id.key() == "dial" && n.role == Role::Slider)
        .expect("circular slider exposes Role::Slider")
        .bounds;
    let [dl, dt, dr, db] = dial_b.edges();
    let cx = (dl + dr) / 2;
    let cy = dt + (dr - dl) / 2;
    assert!(dr - dl >= 110 && db - dt >= 110);

    // 1) Direct polar arc click at 12 o'clock (top of 270° arc) proposes 50%.
    let id_top = ui.dispatch(Input::PointerDown { x: cx, y: dt + 14 });
    assert_eq!(id_top.map(|i| i.key()), Some("dial"));
    assert_eq!(ui.slider_change(id_top.unwrap()), Some(50));
    ui.dispatch(Input::PointerUp { x: cx, y: dt + 14 });

    // 2) Vertical center-knob drag (press near center, drag up) increases value cleanly.
    ui.dispatch(Input::PointerDown { x: cx, y: cy });
    let id_up = ui.dispatch(Input::PointerMove { x: cx, y: cy - 35 });
    assert_eq!(id_up.map(|i| i.key()), Some("dial"));
    assert!(ui.slider_change(id_up.unwrap()).unwrap() > 20);
    ui.dispatch(Input::PointerUp { x: cx, y: cy - 35 });

    // 3) Keyboard ArrowRight / End works via standard Ui::slider_change.
    let id_key = ui.dispatch(Input::Key(Key::ArrowRight, KeyState::Down));
    assert_eq!(ui.slider_change(id_key.unwrap()), Some(25));
    let id_end = ui.dispatch(Input::Key(Key::End, KeyState::Down));
    assert_eq!(ui.slider_change(id_end.unwrap()), Some(100));

    // 4) Pressing the LiquidGlass ring wakes press_swell spring and settles back to 0 idle work.
    let ring_b = ui
        .semantics()
        .find(|n| n.id.key() == "ring" && n.role == Role::Slider)
        .unwrap()
        .bounds;
    let [rl, rt, rr, _] = ring_b.edges();
    let rcx = (rl + rr) / 2;
    let rcy = rt + (rr - rl) / 2;
    ui.dispatch(Input::PointerDown { x: rcx, y: rcy });
    assert_eq!(ui.next_frame(), Some(Duration::from_millis(16)));
    assert!(ui.advance_motion(Duration::from_millis(48)));
    ui.dispatch(Input::PointerUp { x: rcx, y: rcy });
    for _ in 0..80 {
        ui.advance_motion(Duration::from_millis(20));
    }
    assert_eq!(ui.next_frame(), None);

    // 5) CPU rendering produces distinct pixels across variants within bounded mask cache.
    #[cfg(feature = "cpu-headless")]
    {
        use lutara::TextEngine;
        let font_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        );
        if let Ok(font_bytes) = std::fs::read(font_path) {
            let mut text = TextEngine::new(&font_bytes, "IBM Plex Sans").unwrap();
            let mut render_knob = |k: CircularSlider| -> Vec<u8> {
                let mut local = Ui::default();
                local.set_measured_view(
                    Column::new("r", Rect::new(0, 0, 180, 180))
                        .spacing(8, 0)
                        .circular_slider(k),
                    &mut text,
                );
                let mut scene = Scene::default();
                scene.rect(
                    Rect::new(0, 0, 180, 180),
                    Rect::new(0, 0, 180, 180),
                    Color::rgb(12, 14, 18),
                );
                text.append_ui_sync(&mut scene, &mut local).unwrap();
                let mut surf = CpuSurface::new(180, 180).unwrap();
                surf.render(&scene);
                surf.rgba().to_vec()
            };
            let p_solid = render_knob(
                CircularSlider::new("k", "Solid", 60, 0..=100, 1).fill_color(color!("red")),
            );
            let p_hollow = render_knob(
                CircularSlider::ring("k", "Hollow", 60, 0..=100, 1)
                    .center_fill(color!("#0000"))
                    .ticks(12)
                    .fill_color(color!("#10b981")),
            );
            let p_glass = render_knob(
                CircularSlider::new("k", "Glass", 60, 0..=100, 1)
                    .center_liquid_glass(LiquidGlass::capsule().tint(color!("#06b6d455")))
                    .liquid_thumb(),
            );
            assert_ne!(p_solid, p_hollow);
            assert_ne!(p_solid, p_glass);
            assert_ne!(p_hollow, p_glass);
            let (_, bytes) = text.vector_icon_stats();
            assert!(bytes <= 128 * 1024);
        }
    }
}

#[test]
fn declarative_chart_suite_layout_hit_testing_and_smooth_rendering() {
    use lutara::{
        AreaChart, BarChart, BarMode, BarOrientation, ChartLegend, ChartSeries, DonutChart,
        FunnelChart, HeatmapChart, LineChart, RadarChart, RadialBarChart, Sparkline, color,
    };

    let donut = DonutChart::new("donut", "Traffic Split")
        .slice("Desktop", 48.0, color!("#3b82f6"))
        .slice("Mobile", 32.0, color!("#10b981"))
        .slice("Tablet", 20.0, color!("#f59e0b"))
        .active_slice(Some(0))
        .center_label("$128k", "Monthly");
    let hit_bounds = Rect::new(0, 0, 340, 210);
    // Top-right quadrant hits first slice (Desktop, 48% starting at 12 o'clock).
    assert_eq!(donut.hit_test(hit_bounds, 120, 48), Some(0));

    let pie = DonutChart::pie("pie", "Plan Share")
        .slice("Pro", 60.0, color!("#8b5cf6"))
        .slice("Free", 40.0, color!("#06b6d4"));

    let bar_v = BarChart::new("bar_v", "Monthly Revenue")
        .categories(&["Jan", "Feb", "Mar", "Apr"])
        .series(ChartSeries::new(
            "2025",
            [42.0, 58.0, 74.0, 66.0],
            color!("#3b82f6"),
        ))
        .series(ChartSeries::new(
            "2026",
            [54.0, 72.0, 89.0, 95.0],
            color!("#10b981"),
        ))
        .active_index(Some(2))
        .unit("k");

    let bar_h = BarChart::new("bar_h", "Regional Load")
        .orientation(BarOrientation::Horizontal)
        .mode(BarMode::Stacked)
        .categories(&["US", "EU", "APAC"])
        .series(ChartSeries::new(
            "Edge",
            [35.0, 28.0, 24.0],
            color!("#6366f1"),
        ))
        .series(ChartSeries::new(
            "Core",
            [45.0, 32.0, 38.0],
            color!("#06b6d4"),
        ));

    let area = AreaChart::new("area", "Requests")
        .categories(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat"])
        .stacked(true)
        .series(ChartSeries::new(
            "API",
            [28.0, 42.0, 38.0, 56.0, 62.0, 58.0],
            color!("#3b82f6"),
        ))
        .series(ChartSeries::new(
            "Web",
            [18.0, 24.0, 30.0, 26.0, 34.0, 40.0],
            color!("#10b981"),
        ))
        .active_index(Some(4))
        .unit("k");

    let line = LineChart::new("line", "Latency")
        .categories(&["00h", "06h", "12h", "18h"])
        .step(true)
        .show_dots(true)
        .series(ChartSeries::new(
            "p99",
            [14.0, 11.0, 19.0, 13.0],
            color!("red"),
        ));

    let radial = RadialBarChart::new("radial", "KPIs")
        .ring("Uptime", 94.0, color!("#10b981"))
        .ring("Cache", 82.0, color!("#3b82f6"))
        .ring("Budget", 68.0, color!("#f59e0b"))
        .center_label("86%", "Score");

    let radar = RadarChart::new("radar", "Framework Profile")
        .axes(&["Speed", "RAM", "Visuals", "A11y", "DX", "Size"])
        .circular_grid(true)
        .series(ChartSeries::new(
            "Lutara",
            [96.0, 95.0, 94.0, 88.0, 92.0, 97.0],
            color!("#3b82f6"),
        ))
        .series(ChartSeries::new(
            "Baseline",
            [68.0, 54.0, 74.0, 78.0, 80.0, 60.0],
            color!("#f43f5e"),
        ));

    let heat = HeatmapChart::new("heat", "CPU Load")
        .rows(&["C0", "C1", "C2"])
        .cols(&["00", "06", "12", "18"])
        .values(vec![
            vec![12.0, 34.0, 78.0, 45.0],
            vec![18.0, 42.0, 88.0, 62.0],
            vec![9.0, 25.0, 64.0, 38.0],
        ]);

    let funnel = FunnelChart::new("funnel", "Signup Funnel")
        .stage("Visitors", 12_400.0, color!("#3b82f6"))
        .stage("Signups", 4_850.0, color!("#6366f1"))
        .stage("Active", 2_120.0, color!("#10b981"))
        .stage("Paid", 780.0, color!("#f59e0b"));

    let spark_a = Sparkline::area("sp_a", [12.0, 18.0, 15.0, 26.0, 24.0, 34.0, 42.0])
        .color(color!("#10b981"));
    let spark_b =
        Sparkline::bars("sp_b", [8.0, 14.0, 10.0, 20.0, 17.0, 28.0]).color(color!("#3b82f6"));

    let root = Column::new("charts_root", Rect::new(0, 0, 900, 3000))
        .spacing(12, 12)
        .custom(donut.view())
        .custom(pie.legend(ChartLegend::Bottom).view())
        .custom(bar_v.view())
        .custom(bar_h.view())
        .custom(area.view())
        .custom(line.view())
        .custom(radial.view())
        .custom(radar.view())
        .custom(heat.view())
        .custom(funnel.view())
        .custom(spark_a.view())
        .custom(spark_b.view());

    let mut ui = Ui::default();
    ui.set_view(root);
    let semantic_count = ui.semantics().count();
    assert!(semantic_count >= 12);

    #[cfg(feature = "cpu-headless")]
    {
        use lutara::TextEngine;
        let font_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        );
        if let Ok(font_bytes) = std::fs::read(font_path) {
            let mut text = TextEngine::new(&font_bytes, "IBM Plex Sans").unwrap();
            let mut scene = Scene::default();
            scene.rect(
                Rect::new(0, 0, 900, 3000),
                Rect::new(0, 0, 900, 3000),
                Color::rgb(10, 11, 15),
            );
            text.append_ui_sync(&mut scene, &mut ui).unwrap();
            let mut surf = CpuSurface::new(900, 3000).unwrap();
            surf.render(&scene);
            assert!(
                surf.rgba()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|px| px[0] > 80 || px[1] > 80 || px[2] > 80)
            );
        }
    }
}
