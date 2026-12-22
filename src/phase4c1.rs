//! Production visual qualification across representative scenes
//! and 100%/125%/150%/175%/200% HiDPI typography on CPU, Intel Vulkan, and Lavapipe.
use super::*;
use std::time::{Duration, Instant};

const W: u32 = 640;
const H: u32 = 400;
const FRAME: Rect = Rect::new(0, 0, W as i32, H as i32);

fn font() -> std::io::Result<TextEngine> {
    TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )
}

fn fill_bg(scene: &mut Scene, color: Color) {
    scene.rect(FRAME, FRAME, color);
}

fn backdrop_canvas(scene: &mut Scene) {
    let mesh = Mesh::points(&[
        ([0.08, 0.12], Color::rgb(14, 24, 58)),
        ([0.88, 0.18], Color::rgb(37, 99, 235)),
        ([0.22, 0.88], Color::rgb(16, 148, 136)),
        ([0.84, 0.84], Color::rgb(180, 68, 148)),
        ([0.52, 0.48], Color::rgb(245, 158, 11)),
    ])
    .unwrap()
    .warp(0.35)
    .grain(0.015, 1.0, 7);
    scene.accent(FRAME, FRAME, 0, mesh);
    // Crisp high-contrast stripes & orbs behind glass so refraction and blur are unmistakably visible.
    for i in 0..7 {
        let x = 24 + i * 92;
        scene.rounded_rect(
            Rect::new(x, 22, 22, 356),
            FRAME,
            11,
            Color(255, 255, 255, 58),
        );
    }
    scene.rounded_rect(
        Rect::new(66, 46, 118, 118),
        FRAME,
        59,
        Color::rgb(251, 191, 36),
    );
    scene.rounded_rect(
        Rect::new(452, 228, 126, 126),
        FRAME,
        63,
        Color::rgb(56, 189, 248),
    );
    scene.rounded_rect(
        Rect::new(260, 140, 120, 120),
        FRAME,
        60,
        Color::rgb(244, 114, 182),
    );
}

fn ordinary_ui_view(dark: bool) -> Column {
    let theme = if dark { Theme::dark() } else { Theme::light() };
    Column::new("root", FRAME)
        .theme(theme)
        .spacing(16, 10)
        .row(
            Row::new("top")
                .align(Align::Center)
                .label(Label::themed("title", "Audio Workspace").tone(LabelTone::Heading))
                .width(Width::flex(1))
                .badge(Badge::new("live", "48 kHz").variant(BadgeVariant::Success))
                .width(Width::Content),
        )
        .row(
            Row::new("cards")
                .spacing(0, 14)
                .card(
                    Card::new(
                        "Output",
                        Column::nested("out")
                            .label(Label::themed("sub", "Monitoring").tone(LabelTone::Subheading))
                            .label(
                                Label::themed("desc", "Clean surface hierarchy without FX.")
                                    .tone(LabelTone::Muted),
                            )
                            .switch(Switch::new("mono", "Mono fold-down", true))
                            .slider(Slider::new("gain", "Monitor level", 72, 0..=100, 4))
                            .row(
                                Row::new("btns")
                                    .button(Button::themed("apply", "Apply"))
                                    .button(
                                        Button::themed("reset", "Reset")
                                            .variant(ButtonVariant::Outline),
                                    ),
                            ),
                    )
                    .elevation(8),
                )
                .card(
                    Card::new(
                        "Session",
                        Column::nested("sess")
                            .label(Label::themed("sub2", "Export").tone(LabelTone::Subheading))
                            .text_input(TextInput::new("name", "Take name", "Java_Dawn_04"))
                            .checkbox(Checkbox::new("norm", "Normalize peaks", true))
                            .progress_bar(ProgressBar::new("prog", "Render queue", 68))
                            .row(
                                Row::new("acts")
                                    .button(
                                        Button::themed("skip", "Skip")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Compact),
                                    )
                                    .button(
                                        Button::themed("del", "Discard")
                                            .variant(ButtonVariant::Destructive)
                                            .size(ButtonSize::Compact),
                                    ),
                            ),
                    )
                    .elevation(8),
                ),
        )
}

fn components_compare_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let mut ui = Ui::default();
    let view = Column::new("cmp", FRAME)
        .theme(Theme::light())
        .spacing(14, 8)
        .label(Label::themed("h", "Component Styling Matrix").tone(LabelTone::Subheading))
        .row(
            Row::new("buttons")
                .spacing(0, 8)
                .button(Button::themed("p", "Primary"))
                .button(Button::themed("s", "Secondary").variant(ButtonVariant::Secondary))
                .button(Button::themed("o", "Outline").variant(ButtonVariant::Outline))
                .button(Button::themed("g", "Ghost").variant(ButtonVariant::Ghost))
                .button(Button::themed("d", "Delete").variant(ButtonVariant::Destructive)),
        )
        .row(
            Row::new("badges")
                .spacing(0, 8)
                .badge(Badge::new("b1", "Neutral").variant(BadgeVariant::Neutral))
                .badge(Badge::new("b2", "Accent").variant(BadgeVariant::Accent))
                .badge(Badge::new("b3", "Success").variant(BadgeVariant::Success))
                .badge(Badge::new("b4", "Warning").variant(BadgeVariant::Warning))
                .badge(Badge::new("b5", "Danger").variant(BadgeVariant::Danger)),
        )
        .row(
            Row::new("controls")
                .spacing(0, 14)
                .card(Card::new(
                    "Toggles",
                    Column::nested("tog")
                        .spacing(12, 6)
                        .checkbox(Checkbox::new("c1", "Checked option", true))
                        .checkbox(Checkbox::new("c2", "Disabled option", false).disabled(true))
                        .switch(Switch::new("sw1", "Enabled switch", true))
                        .switch(Switch::new("sw2", "Off switch", false))
                        .radio_group(
                            RadioGroup::new("rg", "Profile", Some("bal"))
                                .option(RadioOption::new("bal", "Balanced"))
                                .option(RadioOption::new("hi", "High precision")),
                        ),
                ))
                .card(Card::new(
                    "Data",
                    Column::nested("dat")
                        .spacing(12, 6)
                        .avatar(Avatar::new("av", "Kaivy Labs"))
                        .separator(Separator::new("sep"))
                        .slider(Slider::new("sl", "Threshold", 64, 0..=100, 4))
                        .progress_bar(ProgressBar::new("pr", "Calibration", 82))
                        .skeleton(Skeleton::new("sk", 14)),
                )),
        );
    ui.set_measured_view(view, text);
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down)); // show crisp focus ring on Primary
    let mut s = Scene::default();
    fill_bg(&mut s, Theme::light().colors.background);
    text.append_ui(&mut s, &ui)?;
    Ok(s)
}

fn settings_form_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let mut ui = Ui::default();
    let view = Column::new("form", FRAME)
        .theme(Theme::dark())
        .spacing(20, 12)
        .label(Label::themed("title", "Preferences").tone(LabelTone::Heading))
        .card(
            Card::new(
                "Account",
                Column::nested("acct")
                    .row(
                        Row::new("r1")
                            .spacing(0, 12)
                            .text_input(TextInput::new("user", "Display name", "Nusantara Studio"))
                            .password_input(PasswordInput::new("tok", "API secret", "top-secret")),
                    )
                    .row(
                        Row::new("r2")
                            .align(Align::End)
                            .spacing(0, 12)
                            .overlay(
                                Overlay::select("fmt", "Format", Some(2))
                                    .option(MenuItem::new(1, "WAV 24-bit"))
                                    .option(MenuItem::new(2, "FLAC Lossless")),
                            )
                            .numeric_input(NumericInput::new(
                                "rate",
                                "Sample rate",
                                48000,
                                8000..=192000,
                            )),
                    )
                    .separator(Separator::new("s1"))
                    .row(
                        Row::new("r3")
                            .align(Align::Center)
                            .switch(Switch::new("auto", "Auto-save snapshots", true))
                            .width(Width::flex(1))
                            .button(
                                Button::themed("cancel", "Cancel").variant(ButtonVariant::Ghost),
                            )
                            .width(Width::Content)
                            .button(Button::themed("save", "Save changes"))
                            .width(Width::Content),
                    ),
            )
            .elevation(10),
        );
    ui.set_measured_view(view, text);
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    let mut s = Scene::default();
    fill_bg(&mut s, Theme::dark().colors.background);
    text.append_ui(&mut s, &ui)?;
    Ok(s)
}

fn nav_shell_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let mut ui = Ui::default();
    let view = Column::shell("shell", "Lutara Studio", FRAME)
        .theme(Theme::light())
        .spacing(16, 10)
        .row(Row::breadcrumb(
            "crumb",
            "Path",
            [Button::themed("home", "Projects"), Button::themed("sub", "Banda")],
            Label::themed("cur", "Overview").tone(LabelTone::Body),
        ))
        .row(Row::tabs(
            "tabs",
            "Sections",
            "overview",
            [
                Button::themed("overview", "Overview"),
                Button::themed("tracks", "Tracks"),
                Button::themed("fx", "Effects"),
            ],
        ))
        .row(
            Row::new("body")
                .spacing(0, 14)
                .column(Column::sidebar(
                    "side",
                    "Navigation",
                    "sessions",
                    [
                        Button::themed("sessions", "Sessions"),
                        Button::themed("library", "Library"),
                        Button::themed("devices", "Devices"),
                    ],
                ))
                .width(Width::Fixed(150))
                .card(
                    Card::new(
                        "Main",
                        Column::nested("main")
                            .label(Label::themed("mh", "Active Session").tone(LabelTone::Subheading))
                            .label(
                                Label::themed(
                                    "mb",
                                    "Sidebar, tabs, breadcrumbs, and toast notifications share one theme.",
                                )
                                .tone(LabelTone::Muted)
                                .wrap(),
                            )
                            .row(Row::toast(
                                "notice",
                                "Project saved cleanly.",
                                Button::themed("dismiss", "Dismiss"),
                            )),
                    )
                    .elevation(6),
                )
                .width(Width::flex(1)),
        )
        .row(
            Row::status_bar("status", "Status")
                .label(Label::themed("st", "Banda    /    48 kHz    /    Stereo mix").tone(LabelTone::Caption)),
        );
    ui.set_measured_view(view, text);
    let mut s = Scene::default();
    fill_bg(&mut s, Theme::light().colors.background);
    text.append_ui(&mut s, &ui)?;
    Ok(s)
}

fn overlays_layered_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let mut ui = Ui::default();
    let view = Column::new("ov", FRAME)
        .theme(Theme::light())
        .spacing(20, 12)
        .label(Label::themed("h", "Layered Overlays").tone(LabelTone::Heading))
        .row(
            Row::new("row")
                .spacing(0, 12)
                .overlay(
                    Overlay::select("sel", "Output", Some(1))
                        .option(MenuItem::new(1, "Built-in DAC"))
                        .option(MenuItem::new(2, "USB Interface")),
                )
                .overlay(
                    Overlay::dialog("dlg", "Publish snapshot", "Confirm publishing this build?")
                        .option(MenuItem::new(1, "Publish now"))
                        .option(MenuItem::new(2, "Cancel")),
                ),
        )
        .card(
            Card::new(
                "Context",
                Column::nested("ctx").label(
                    Label::themed(
                        "t",
                        "Modal dialog sits above elevated surfaces with soft shadow and scrim.",
                    )
                    .tone(LabelTone::Muted)
                    .wrap(),
                ),
            )
            .elevation(8),
        );
    ui.set_view(view);
    // Open the dialog via semantic Activate so the modal scrim, shadow, and panel render live.
    let dlg = ui.semantics().find(|n| n.id.key() == "dlg").unwrap().target;
    ui.perform(dlg, Action::Activate);
    let mut s = Scene::default();
    fill_bg(&mut s, Theme::light().colors.background);
    text.append_ui(&mut s, &ui)?;
    Ok(s)
}

fn glass_card_scene(
    text: &mut TextEngine,
    title: &str,
    sub: &str,
    card_fn: impl FnOnce(Card) -> Card,
) -> std::io::Result<Scene> {
    let mut ui = Ui::default();
    let card = card_fn(Card::new(
        title,
        Column::nested("body")
            .margin(66)
            .spacing(24, 12)
            .label(Label::new(
                "cap",
                "OPTICAL COMPOSITOR  /  4C.2",
                TextStyle::new(13, Color::rgb(235, 242, 255)),
            ))
            .label(Label::themed("head", title).tone(LabelTone::Heading))
            .label(Label::themed("sub", sub).tone(LabelTone::Body))
            .row(
                Row::new("r")
                    .button(Button::themed("ok", "Inspect"))
                    .width(Width::Content)
                    .button(Button::themed("alt", "Compare").variant(ButtonVariant::Outline))
                    .width(Width::Content),
            ),
    ));
    ui.set_measured_view(
        Column::new("root", FRAME)
            .theme(Theme::dark())
            .spacing(0, 0)
            .card(card),
        text,
    );
    let mut s = Scene::default();
    backdrop_canvas(&mut s);
    text.append_ui(&mut s, &ui)?;
    Ok(s)
}

fn fluted_showcase_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let mut s = Scene::default();
    backdrop_canvas(&mut s);
    s.rect(Rect::new(0, 342, 640, 58), FRAME, Color::rgb(12, 15, 22));
    let presets = [
        ("Reeded", FlutedGlass::reeded()),
        ("Fine", FlutedGlass::fine()),
        ("Frosted", FlutedGlass::frosted()),
        ("Angled", FlutedGlass::wide().angle(22)),
    ];
    for (i, (label, glass)) in presets.into_iter().enumerate() {
        let b = Rect::new(24 + i as i32 * 150, 68, 138, 264);
        s.fluted_glass(b, FRAME, 18, glass);
        let mut ui = Ui::default();
        ui.set_view(
            Column::new("c", Rect::new(b.edges()[0] + 4, 348, 124, 44))
                .theme(Theme::dark())
                .spacing(0, 0)
                .label(Label::new(
                    "l",
                    label,
                    TextStyle::new(16, Color::rgb(245, 250, 255)),
                )),
        );
        text.append_ui(&mut s, &ui)?;
    }
    Ok(s)
}

fn materials_showcase_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let mut s = Scene::default();
    fill_bg(&mut s, Color::rgb(12, 15, 22));
    let items: [(&str, Accent); 6] = [
        ("Chrome", Material::chrome().into()),
        ("Gold", Material::gold().into()),
        ("Iridescent", Material::oil_slick().into()),
        ("Pearl", Material::pearl().into()),
        ("Glossy", Material::glossy(Color::rgb(37, 99, 235)).into()),
        ("Dished", Material::dished(Color::rgb(16, 132, 118)).into()),
    ];
    for (i, (name, mat)) in items.into_iter().enumerate() {
        let col = (i % 3) as i32;
        let row = (i / 3) as i32;
        let b = Rect::new(28 + col * 198, 16 + row * 194, 184, 146);
        s.accent(b, FRAME, 22, mat);
        let ink = Color::rgb(235, 239, 248);
        let mut ui = Ui::default();
        ui.set_view(
            Column::new(
                "cap",
                Rect::new(b.edges()[0] + 4, b.edges()[3] + 5, 172, 30),
            )
            .spacing(0, 0)
            .label(Label::new("t", name, TextStyle::new(16, ink))),
        );
        text.append_ui(&mut s, &ui)?;
    }
    Ok(s)
}

fn foreground_blur_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let mut ui = Ui::default();
    let view = Column::new("fgb", FRAME)
        .theme(Theme::dark())
        .spacing(22, 12)
        .label(Label::themed("h", "Bounded Foreground Blur").tone(LabelTone::Heading))
        .row(
            Row::new("pair")
                .spacing(0, 18)
                .card(
                    Card::new(
                        "Sharp",
                        Column::nested("sharp")
                            .label(Label::themed("s1", "Sharp Sibling").tone(LabelTone::Subheading))
                            .label(
                                Label::themed("s2", "Unaffected by neighboring blur layer.")
                                    .tone(LabelTone::Muted)
                                    .wrap(),
                            )
                            .button(Button::themed("sb", "Crisp Button")),
                    )
                    .elevation(6),
                )
                .card(
                    Card::new(
                        "Blurred",
                        Column::nested("blurred")
                            .label(
                                Label::themed("b1", "Blurred Subject").tone(LabelTone::Subheading),
                            )
                            .label(
                                Label::themed("b2", "Isolated foreground blur inside 16 MiB pool.")
                                    .tone(LabelTone::Muted)
                                    .wrap(),
                            )
                            .button(Button::themed("bb", "Soft Button")),
                    )
                    .foreground_blur(8),
                ),
        );
    ui.set_view(view);
    let mut s = Scene::default();
    fill_bg(&mut s, Color::rgb(14, 18, 28));
    // Sharp background reference bar to prove backdrop outside the blurred card is untouched.
    s.rect(Rect::new(0, 186, 640, 8), FRAME, Color::rgb(56, 189, 248));
    text.append_ui(&mut s, &ui)?;
    Ok(s)
}

fn hidpi_scene(text: &mut TextEngine, scale: f32) -> std::io::Result<Scene> {
    text.set_scale(scale);
    let mut ui = Ui::default();
    let label = format!(
        "Native HiDPI Typography ({}%)",
        (scale * 100.0).round() as u32
    );
    let view = Column::new("dpi", FRAME)
        .theme(Theme::light())
        .spacing(24, 12)
        .label(Label::themed("h", label).tone(LabelTone::Heading))
        .label(
            Label::themed(
                "sub",
                "Sphinx of black quartz, judge my vow. 0123456789 — sharp glyphs at physical DPI.",
            )
            .tone(LabelTone::Body)
            .wrap(),
        )
        .row(
            Row::new("r")
                .spacing(0, 12)
                .card(
                    Card::new(
                        "Controls",
                        Column::nested("c")
                            .label(
                                Label::themed("cap", "SMALL CAPTION 13PX").tone(LabelTone::Caption),
                            )
                            .text_input(TextInput::new("f", "Filter", "Subpixel baseline check"))
                            .row(
                                Row::new("b")
                                    .button(Button::themed("ok", "Confirm"))
                                    .button(
                                        Button::themed("no", "Cancel")
                                            .variant(ButtonVariant::Outline),
                                    ),
                            ),
                    )
                    .elevation(6),
                )
                .card(Card::new(
                    "Dark",
                    Column::nested("d")
                        .theme(Theme::dark())
                        .label(Label::themed("dh", "Dark Surface").tone(LabelTone::Subheading))
                        .label(
                            Label::themed("db", "Crisp high-contrast light-on-dark glyphs.")
                                .tone(LabelTone::Muted)
                                .wrap(),
                        )
                        .badge(Badge::new("ok", "WCAG AA").variant(BadgeVariant::Success)),
                )),
        );
    ui.set_measured_view(view, text);
    let mut s = Scene::default();
    fill_bg(&mut s, Theme::light().colors.background);
    text.append_ui(&mut s, &ui)?;
    text.set_scale(1.0);
    Ok(s)
}

fn mix_console(text: &mut TextEngine, theme: Theme, technical: bool) -> std::io::Result<Scene> {
    let mut ui = Ui::default();
    let title = if technical {
        "Signal monitor"
    } else {
        "Listening room"
    };
    let panel = Column::nested("panel")
        .spacing(16, if technical { 8 } else { 6 })
        .row(
            Row::new("head")
                .align(Align::Center)
                .label(
                    Label::themed(
                        "channel",
                        if technical {
                            "Channel 01"
                        } else {
                            "Studio monitors"
                        },
                    )
                    .tone(LabelTone::Subheading),
                )
                .width(Width::flex(1))
                .badge(Badge::new("rate", "48 kHz").variant(BadgeVariant::Success))
                .width(Width::Content),
        )
        .label(
            Label::themed("device", "Interface 02    /    Line out 1 + 2").tone(LabelTone::Muted),
        )
        .separator(Separator::new("line"))
        .slider(Slider::new("level", "Output level", 72, 0..=100, 1))
        .slider(Slider::new("pan", "Balance", 0, -50..=50, 1))
        .switch(Switch::new("protect", "Limit peaks", true))
        .row(
            Row::new("footer")
                .align(Align::Center)
                .label(Label::themed("tip", "Ceiling   −1.0 dB").tone(LabelTone::Caption))
                .width(Width::flex(1))
                .button(Button::themed("save", "Save profile"))
                .width(Width::Content),
        );
    let view = Column::shell("console", title, FRAME)
        .theme(theme)
        .spacing(20, 14)
        .label(Label::themed("title", title).tone(LabelTone::Heading))
        .row(
            Row::new("main")
                .spacing(0, 20)
                .column(Column::sidebar(
                    "sidebar",
                    "Audio",
                    "out",
                    [
                        Button::themed("in", "Inputs"),
                        Button::themed("out", "Outputs"),
                        Button::themed("routes", "Routing"),
                        Button::themed("presets", "Profiles"),
                    ],
                ))
                .width(Width::Fixed(132))
                .card(Card::new("Mix", panel).elevation(if technical { 0 } else { 5 }))
                .width(Width::flex(1)),
        );
    ui.set_measured_view(view, text);
    let mut scene = Scene::default();
    fill_bg(&mut scene, theme.colors.background);
    text.append_ui(&mut scene, &ui)?;
    assert_eq!(scene.accent_count(), 0);
    Ok(scene)
}

fn build_all_scenes(mut emit: impl FnMut(&str, &Scene, f32, bool)) {
    let mut text = font().unwrap();
    let dark_bg = Color::rgb(11, 14, 24);
    let ice = Color::rgb(236, 250, 255);
    let sky = Color::rgb(56, 189, 248);
    let violet = Color::rgb(139, 92, 246);
    let mint = Color::rgb(52, 211, 153);
    let amber = Color::rgb(245, 158, 11);

    // 1 & 2: Ordinary light & dark UI without premium FX.
    for (name, dark) in [("ordinary-light", false), ("ordinary-dark", true)] {
        let mut ui = Ui::default();
        ui.set_view(ordinary_ui_view(dark));
        let mut s = Scene::default();
        fill_bg(
            &mut s,
            if dark {
                Theme::dark().colors.background
            } else {
                Theme::light().colors.background
            },
        );
        text.append_ui(&mut s, &ui).unwrap();
        emit(name, &s, 1.0, false);
    }

    // 3..6: Components matrix, form/settings, nav/shell, layered overlays.
    emit(
        "components-compare",
        &components_compare_scene(&mut text).unwrap(),
        1.0,
        false,
    );
    emit(
        "settings-form",
        &settings_form_scene(&mut text).unwrap(),
        1.0,
        false,
    );
    emit(
        "nav-shell",
        &nav_shell_scene(&mut text).unwrap(),
        1.0,
        false,
    );
    emit(
        "overlays-layered",
        &overlays_layered_scene(&mut text).unwrap(),
        1.0,
        false,
    );

    // 7..9: Liquid Glass (clear & frosted) + Fluted Glass.
    emit(
        "liquid-clear",
        &glass_card_scene(
            &mut text,
            "Clear Liquid Glass",
            "Curved edges and subtle dispersion",
            |c| c.liquid_glass(LiquidGlass::clear().tint(Color(10, 16, 29, 170))),
        )
        .unwrap(),
        1.0,
        false,
    );
    emit(
        "liquid-frosted",
        &glass_card_scene(
            &mut text,
            "Frosted Liquid Glass",
            "Readable foreground over architectural frost",
            |c| c.liquid_glass(LiquidGlass::frosted().tint(Color(16, 22, 36, 170))),
        )
        .unwrap(),
        1.0,
        false,
    );
    emit(
        "fluted-glass",
        &fluted_showcase_scene(&mut text).unwrap(),
        1.0,
        false,
    );

    // 10..12: Electric 2.0 (multi-strand border, branching arc, calm/charged/storm presets).
    {
        let mut s = Scene::default();
        fill_bg(&mut s, dark_bg);
        let card = Rect::new(76, 68, 488, 264);
        s.rounded_rect(card, FRAME, 28, Color::rgb(20, 26, 42));
        s.accent(
            card,
            FRAME,
            28,
            Electric::border()
                .colors(ice, sky)
                .cool_color(violet)
                .strands(3)
                .strand_gap(3.5)
                .forks(3)
                .fork_length(24.0)
                .amplitude(5.2)
                .halo(11.0, 1.2)
                .seed(42),
        );
        emit("electric-multi", &s, 1.0, false);
    }
    {
        let mut s = Scene::default();
        fill_bg(&mut s, dark_bg);
        let card = Rect::new(60, 60, 520, 280);
        s.rounded_rect(card, FRAME, 24, Color::rgb(18, 24, 38));
        s.accent(
            card,
            FRAME,
            24,
            Electric::arc([32, 162], [488, 118])
                .colors(ice, sky)
                .cool_color(violet)
                .strands(2)
                .strand_gap(4.0)
                .forks(4)
                .fork_length(34.0)
                .amplitude(18.0)
                .halo(12.0, 1.25)
                .seed(803),
        );
        emit("electric-arc", &s, 1.0, false);
    }
    {
        let mut s = Scene::default();
        fill_bg(&mut s, dark_bg);
        let presets = [
            ("Calm", Electric::calm().seed(11)),
            ("Charged", Electric::charged().seed(22)),
            ("Storm", Electric::storm().seed(33)),
        ];
        for (i, (label, fx)) in presets.into_iter().enumerate() {
            let b = Rect::new(34 + i as i32 * 198, 108, 176, 184);
            s.rounded_rect(b, FRAME, 24, Color::rgb(20, 26, 42));
            s.accent(b, FRAME, 24, fx);
            let mut ui = Ui::default();
            ui.set_view(
                Column::new("c", Rect::new(b.edges()[0] + 24, 182, 128, 36)).label(Label::new(
                    "l",
                    label,
                    TextStyle::new(20, ice),
                )),
            );
            text.append_ui(&mut s, &ui).unwrap();
        }
        emit("electric-presets", &s, 1.0, false);
    }

    // 13: Static & dynamic 3-color Aura poses.
    {
        let mut ui = Ui::default();
        let make = |speed| {
            Column::new("root", FRAME)
                .theme(Theme::dark())
                .spacing(0, 0)
                .card(
                    Card::new(
                        "Aura",
                        Column::nested("a")
                            .margin(84)
                            .spacing(22, 12)
                            .label(Label::themed("t", "Dynamic Aura").tone(LabelTone::Heading))
                            .label(
                                Label::themed(
                                    "s",
                                    "3-color perimeter spectrum with active-only clock",
                                )
                                .tone(LabelTone::Muted),
                            ),
                    )
                    .accent(
                        Glow::aura(sky)
                            .color(violet)
                            .third(mint)
                            .radius(24.0)
                            .inner(0.35)
                            .animate(speed),
                    ),
                )
        };
        ui.set_view(make(0.0));
        let mut s0 = Scene::default();
        fill_bg(&mut s0, dark_bg);
        text.append_ui(&mut s0, &ui).unwrap();
        emit("aura-static", &s0, 1.0, false);

        ui.set_view(make(0.8));
        let mut s1 = Scene::default();
        fill_bg(&mut s1, dark_bg);
        text.append_ui(&mut s1, &ui).unwrap();
        emit("aura-dynamic-0", &s1, 1.0, false);
        ui.take_redraw();
        assert!(ui.advance_motion(Duration::from_millis(250)));
        assert!(lutara_ui::__platform::refresh_motion(&ui, &mut s1));
        emit("aura-dynamic-250", &s1, 1.0, true);
    }

    // 14 & 15: Glow + Rim lighting, Pointer-responsive lighting.
    {
        let mut s = Scene::default();
        fill_bg(&mut s, dark_bg);
        let cards = [
            (
                "Soft Glow",
                Accent::from(Glow::soft().color(violet).radius(24.0).inner(0.35)),
            ),
            (
                "Neon Rim",
                Accent::from(Glow::neon().color(mint).radius(20.0).inner(0.3)),
            ),
            (
                "Bevel Rim",
                Accent::from(
                    Light::rim(-0.7, -0.7)
                        .color(sky)
                        .radius(42.0)
                        .intensity(1.0),
                ),
            ),
        ];
        for (i, (label, fx)) in cards.into_iter().enumerate() {
            let b = Rect::new(34 + i as i32 * 198, 108, 176, 184);
            s.rounded_rect(b, FRAME, 24, Color::rgb(22, 28, 46));
            s.accent(b, FRAME, 24, fx);
            let mut ui = Ui::default();
            ui.set_view(
                Column::new("c", Rect::new(b.edges()[0] + 22, 182, 134, 36)).label(Label::new(
                    "l",
                    label,
                    TextStyle::new(18, ice),
                )),
            );
            text.append_ui(&mut s, &ui).unwrap();
        }
        emit("glow-rim", &s, 1.0, false);
    }
    {
        let mut ui = Ui::default();
        ui.set_view(
            Column::new("root", FRAME)
                .theme(Theme::dark())
                .spacing(0, 0)
                .card(
                    Card::new(
                        "Spotlight",
                        Column::nested("sp")
                            .margin(76)
                            .spacing(24, 12)
                            .label(Label::themed("t", "Pointer Light").tone(LabelTone::Heading))
                            .label(
                                Label::themed("s", "Stationary pointer keeps 0 active clock")
                                    .tone(LabelTone::Muted),
                            )
                            .button(Button::themed("b", "Interact")),
                    )
                    .accent(Light::pointer().color(sky).radius(210.0).intensity(0.72))
                    .accent(Light::rim(-0.5, -0.8).color(ice).intensity(0.45)),
                ),
        );
        ui.dispatch(Input::PointerMove { x: 430, y: 148 });
        let mut s = Scene::default();
        fill_bg(&mut s, dark_bg);
        text.append_ui(&mut s, &ui).unwrap();
        emit("pointer-light", &s, 1.0, false);
    }

    // 16 & 17: Flexible OKLab mesh + static/animated TPDF grain.
    {
        let mut s = Scene::default();
        fill_bg(&mut s, dark_bg);
        let b = Rect::new(40, 40, 560, 320);
        let mesh = Mesh::points(&[
            ([0.12, 0.16], Color::rgb(37, 99, 235)),
            ([0.86, 0.22], Color::rgb(245, 158, 11)),
            ([0.24, 0.84], Color::rgb(16, 185, 129)),
            ([0.82, 0.82], Color::rgb(217, 70, 239)),
            ([0.50, 0.50], Color::rgb(15, 23, 42)),
        ])
        .unwrap()
        .warp(0.65)
        .sharpness(1.85);
        s.accent(b, FRAME, 24, mesh);
        emit("mesh-flexible", &s, 1.0, false);
    }
    {
        let mut ui = Ui::default();
        let make_grain = |hz| {
            Column::new("root", FRAME)
                .theme(Theme::dark())
                .spacing(0, 0)
                .card(
                    Card::new(
                        "Film Grain",
                        Column::nested("gr").margin(56).spacing(20, 10).label(
                            Label::themed("t", "Triangular-PDF Grain").tone(LabelTone::Heading),
                        ),
                    )
                    .accent(
                        Mesh::new([violet, amber, sky, dark_bg])
                            .grain(0.035, 1.0, 401)
                            .grain_animated(hz),
                    ),
                )
        };
        ui.set_view(make_grain(0.0));
        let mut s_static = Scene::default();
        fill_bg(&mut s_static, dark_bg);
        text.append_ui(&mut s_static, &ui).unwrap();
        emit("grain-static", &s_static, 1.0, false);

        ui.set_view(make_grain(12.0));
        let mut s_anim = Scene::default();
        fill_bg(&mut s_anim, dark_bg);
        text.append_ui(&mut s_anim, &ui).unwrap();
        emit("grain-anim-0", &s_anim, 1.0, false);
        ui.take_redraw();
        assert!(ui.advance_motion(Duration::from_millis(120)));
        assert!(lutara_ui::__platform::refresh_motion(&ui, &mut s_anim));
        emit("grain-anim-step", &s_anim, 1.0, true);
    }

    // 18 & 19: Procedural materials showcase + bounded foreground blur.
    emit(
        "materials-showcase",
        &materials_showcase_scene(&mut text).unwrap(),
        1.0,
        false,
    );
    emit(
        "foreground-blur",
        &foreground_blur_scene(&mut text).unwrap(),
        1.0,
        false,
    );

    // 20: Generalized component motion mid-flight pose.
    {
        let mut ui = Ui::default();
        ui.set_transitions(true);
        ui.set_transition_easing(Easing::EaseOut);
        let mk = |on, val| {
            Column::new("mot", FRAME)
                .theme(Theme::light())
                .spacing(28, 14)
                .label(Label::themed("h", "Generalized Spring Motion").tone(LabelTone::Heading))
                .card(
                    Card::new(
                        "Motion",
                        Column::nested("mc")
                            .switch(Switch::new("sw", "Spring-gliding switch knob", on))
                            .slider(Slider::new("sl", "Spring-gliding slider", val, 0..=100, 10))
                            .button(Button::themed("go", "Smooth button")),
                    )
                    .elevation(8),
                )
        };
        ui.set_view(mk(false, 10));
        ui.set_view(mk(true, 90));
        assert!(ui.advance_motion(Duration::from_millis(48)));
        let mut s = Scene::default();
        fill_bg(&mut s, Theme::light().colors.background);
        text.append_ui(&mut s, &ui).unwrap();
        emit("motion-pose", &s, 1.0, false);
    }

    // 21 & 22: Combined glass + lighting + electric + reduced motion equivalent.
    {
        let mut ui = Ui::default();
        let build = || {
            Column::new("comb", FRAME)
                .theme(Theme::dark())
                .spacing(0, 0)
                .card(
                    Card::new(
                        "Combined",
                        Column::nested("cb")
                            .margin(66)
                            .spacing(24, 12)
                            .label(Label::new(
                                "c",
                                "LUTARA 4C.2  /  COMBINED FX",
                                TextStyle::new(13, ice),
                            ))
                            .label(Label::themed("h", "Nusantara").tone(LabelTone::Heading))
                            .label(
                                Label::themed("b", "Liquid glass + rim light + charged electric")
                                    .tone(LabelTone::Body),
                            )
                            .button(Button::themed("btn", "Explore")),
                    )
                    .liquid_glass(LiquidGlass::frosted().tint(Color(12, 18, 34, 170)))
                    .accent(Light::rim(-0.6, -0.8).color(ice).intensity(0.65))
                    .accent(Electric::charged().animate(2.0).seed(77)),
                )
        };
        ui.set_view(build());
        let mut s = Scene::default();
        backdrop_canvas(&mut s);
        text.append_ui(&mut s, &ui).unwrap();
        emit("combined-fx", &s, 1.0, false);

        ui.set_reduced_motion(true);
        assert_eq!(ui.next_frame(), None);
        let mut sr = Scene::default();
        backdrop_canvas(&mut sr);
        text.append_ui(&mut sr, &ui).unwrap();
        emit("reduced-motion", &sr, 1.0, false);
    }

    // 23: HiDPI Typography across 100%, 125%, 150%, 175%, 200%.
    for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
        let name = format!("hidpi-{}", (scale * 100.0).round() as u32);
        let s = hidpi_scene(&mut text, scale).unwrap();
        let (entries, bytes, rasters, evictions) = text.mask_stats();
        eprintln!(
            "hidpi_stats scene={name} scale={scale} entries={entries} bytes={bytes} rasters={rasters} evictions={evictions}"
        );
        emit(&name, &s, scale, false);
    }
    text.set_scale(1.5);
    emit(
        "fluted-150",
        &fluted_showcase_scene(&mut text).unwrap(),
        1.5,
        false,
    );
    text.set_scale(1.);
    let instrument = Theme::dark()
        .compact()
        .radii(4, 6, 6)
        .surfaces(
            Color::rgb(12, 22, 26),
            Color::rgb(20, 34, 39),
            Color::rgb(29, 47, 54),
        )
        .accent(Color::rgb(100, 230, 190), Color::rgb(10, 32, 30));
    for (name, theme) in [
        ("studio-light", Theme::light().compact()),
        ("studio-dark", Theme::dark()),
        ("industrial", instrument),
    ] {
        emit(
            name,
            &mix_console(&mut text, theme, name == "industrial").unwrap(),
            1.,
            false,
        );
    }
}

#[test]
#[cfg(feature = "cpu-headless")]
fn cpu_phase4c1_visuals() {
    let dir =
        crate::capture_isolation::isolated_capture_dir("LUTARA_4C1_CPU_DIR", "cpu", "phase4c1")
            .unwrap();
    build_all_scenes(|name, scene, scale, _| {
        let pw = (W as f32 * scale).round() as u32;
        let ph = (H as f32 * scale).round() as u32;
        let mut surface = CpuSurface::new(pw, ph).unwrap();
        let t0 = Instant::now();
        surface.render_scaled(scene, scale);
        let first_us = t0.elapsed().as_micros();
        let mut ppm = Vec::new();
        surface.write_ppm(&mut ppm).unwrap();
        let t1 = Instant::now();
        surface.render_scaled(scene, scale);
        let repeat_us = t1.elapsed().as_micros();
        let mut second = Vec::new();
        surface.write_ppm(&mut second).unwrap();
        assert_eq!(ppm, second, "CPU 4C.1 frame not deterministic: {name}");
        assert!(surface.blur_scratch_bytes() <= 4 * 1024 * 1024);
        if name == "ordinary-light" || name == "ordinary-dark" {
            assert_eq!(surface.blur_scratch_bytes(), 0);
        }
        if let Some(d) = &dir {
            std::fs::write(d.join(format!("{name}.ppm")), &ppm).unwrap();
        }
        eprintln!(
            "cpu_4c1 scene={name} size={pw}x{ph} first_us={first_us} repeat_us={repeat_us} scratch={}",
            surface.blur_scratch_bytes()
        );
    });
    if let Some(d) = &dir {
        crate::capture_isolation::write_capture_manifest(d).unwrap();
    }
}

#[test]
#[cfg(feature = "desktop-gpu")]
#[ignore = "explicit Vulkan 4C.1 visual qualification; set LUTARA_CAPTURE_DIR"]
fn gpu_phase4c1_visuals() {
    use lutara_render_gpu::offscreen::{
        OffscreenRenderer, process_cpu_ticks, report_process_usage,
    };
    let slug = crate::capture_isolation::gpu_adapter_slug();
    let dir =
        crate::capture_isolation::require_capture_dir("LUTARA_CAPTURE_DIR", &slug, "phase4c1")
            .unwrap();
    let ticks = process_cpu_ticks().unwrap();
    let mut renderer = OffscreenRenderer::qualification().unwrap();
    build_all_scenes(|name, scene, scale, patch| {
        let pw = (W as f32 * scale).round() as u32;
        let ph = (H as f32 * scale).round() as u32;
        let mut cap = renderer.capture(pw, ph);
        cap.set_scale(scale);
        if patch {
            let bytes = renderer.update_colors(scene);
            assert!(bytes > 0, "{name} expected non-zero in-place patch");
            assert_eq!(renderer.update_colors(scene), 0);
        } else {
            renderer.invalidate_scene();
        }
        let path = dir.join(format!("{name}.ppm"));
        let t0 = Instant::now();
        let mut first = Vec::new();
        cap.write_ppm_vec(&mut renderer, scene, &path, &mut first)
            .unwrap();
        let first_us = t0.elapsed().as_micros();
        std::fs::write(&path, &first).unwrap();
        let mut repeat = Vec::new();
        cap.write_ppm_vec(&mut renderer, scene, &path, &mut repeat)
            .unwrap();
        assert_eq!(first, repeat, "GPU 4C.1 frame not deterministic: {name}");
        assert!(renderer.fx_bytes().unwrap_or(0) <= 16 * 1024 * 1024);
        if name == "ordinary-light" || name == "ordinary-dark" {
            assert_eq!(renderer.fx_bytes().unwrap_or(0), 0);
        }
        eprintln!(
            "gpu_4c1 scene={name} size={pw}x{ph} first_us={first_us} fx_bytes={}",
            renderer.fx_bytes().unwrap_or(0)
        );
    });
    crate::capture_isolation::write_capture_manifest(&dir).unwrap();
    drop(renderer);
    report_process_usage(ticks).unwrap();
}
