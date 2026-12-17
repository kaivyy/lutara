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
        if node.id.scope() == "otp_secret" {
            if let Some(ed) = &node.editable {
                assert!(ed.value.is_empty() || !ed.value.contains('9'));
            }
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
