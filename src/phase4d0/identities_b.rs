use super::*;

pub(super) fn scene_05_windows_inspired(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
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
pub(super) fn scene_06_macos_inspired(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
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
pub(super) fn scene_07_luxury_metallic(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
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
pub(super) fn scene_08_clear_optical_glass(fonts: &mut Fonts, icons: &IconRegistry) -> Scene {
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
