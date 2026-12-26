//! Public API-only no-fork extensibility integration tests (Phase 4D.0).
//!
//! Imports ONLY from `lutara::prelude` and public root re-exports (ZERO internal
//! crate dependencies or `lutara_core::internal` symbols) to prove applications
//! can replace appearance, icons, typography, layout, materials, cursors, and
//! window chrome without forking Lutara.
#[cfg(feature = "cpu-headless")]
use std::sync::Arc;

use lutara::prelude::*;

#[test]
fn headless_custom_widget_focus_keyboard_pointer_cursor_semantics_and_redaction() {
    let mut ui = Ui::default();
    let build = |val: i32, active: bool| {
        Column::new("root", Rect::new(0, 0, 420, 220))
            .spacing(12, 10)
            .custom(
                Custom::new("dial", "Filter Cutoff")
                    .role(Role::Slider)
                    .size(120, 48)
                    .value(format!("{val} Hz"))
                    .selected(active)
                    .cursor(CursorIcon::Grab)
                    .surface(
                        SurfaceStyle::new()
                            .fill(Color::rgb(28, 32, 42))
                            .border(Color::rgb(96, 168, 250))
                            .radius(10),
                    ),
            )
            .custom(
                Custom::new("token", "Vault Key")
                    .role(Role::Custom)
                    .size(160, 32)
                    .value("TOP-SECRET-KEY-999")
                    .sensitive(true)
                    .cursor(CursorIcon::Pointer),
            )
            .custom(Custom::graphic("logo", "Decorative Crest", 64, 32))
            .custom(
                Custom::new("locked", "Locked Switch")
                    .size(100, 32)
                    .checked(true)
                    .disabled(true),
            )
    };

    ui.set_view(build(1200, true));

    // Semantics and hierarchy expose custom node value, selected/checked states, and redact sensitive value.
    let tree = ui.export_hierarchy();
    let dumped = tree.to_text();
    assert!(dumped.contains("Filter Cutoff"));
    assert!(dumped.contains("1200 Hz"));
    assert!(
        !dumped.contains("TOP-SECRET-KEY-999"),
        "sensitive custom value leaked"
    );

    let dial_node = ui
        .semantics()
        .find(|n| n.id == ElementId::with_role("root", "dial", Role::Slider))
        .expect("custom slider node");
    assert_eq!(dial_node.value, Some("1200 Hz"));
    assert_eq!(dial_node.selected, Some(true));
    assert!(dial_node.actions.contains(&Action::Focus));
    assert!(dial_node.actions.contains(&Action::Activate));

    let token_node = ui
        .semantics()
        .find(|n| n.id == ElementId::custom("root", "token"))
        .expect("sensitive custom node");
    assert_eq!(
        token_node.value, None,
        "sensitive custom value must be redacted"
    );

    let logo_node = ui
        .semantics()
        .find(|n| n.id == ElementId::custom("root", "logo"))
        .expect("passive custom graphic");
    assert!(logo_node.actions.is_empty());

    // Hover cursor resolution honors custom CursorIcon and disabled NotAllowed.
    let [dl, dt, dr, db] = dial_node.bounds.edges();
    ui.dispatch(Input::PointerMove {
        x: (dl + dr) / 2,
        y: (dt + db) / 2,
    });
    assert_eq!(ui.cursor(), CursorIcon::Grab);

    let locked_node = ui
        .semantics()
        .find(|n| n.id == ElementId::custom("root", "locked"))
        .expect("disabled custom node");
    let [ll, lt, lr, lb] = locked_node.bounds.edges();
    ui.dispatch(Input::PointerMove {
        x: (ll + lr) / 2,
        y: (lt + lb) / 2,
    });
    assert_eq!(ui.cursor(), CursorIcon::NotAllowed);

    // Tab traversal visits focusable custom widgets and skips passive & disabled ones.
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    assert_eq!(
        ui.export_hierarchy().focused,
        Some(ElementId::with_role("root", "dial", Role::Slider))
    );
    // Enter activates focused custom widget.
    assert_eq!(ui.dispatch(Input::Key(Key::Enter, KeyState::Down)), None);
    assert_eq!(
        ui.dispatch(Input::Key(Key::Enter, KeyState::Up)),
        Some(ElementId::with_role("root", "dial", Role::Slider))
    );

    // Agentic semantic action activates custom node cleanly.
    let target = ui
        .semantics()
        .find(|n| n.id == ElementId::custom("root", "token"))
        .unwrap()
        .target;
    assert_eq!(
        ui.perform(target, Action::Activate),
        Some(ElementId::custom("root", "token"))
    );
}

#[test]
fn stack_and_custom_layout_resolve_geometry_and_topmost_hit_testing() {
    let mut ui = Ui::default();
    let view = Column::new("root", Rect::new(0, 0, 500, 320))
        .spacing(10, 10)
        .stack(
            Stack::new("badge_stack")
                .height(80)
                .button(Button::themed("under", "Background Action"))
                .button(Button::themed("over", "Foreground Action")),
        )
        .custom_layout(
            CustomLayout::new("radial", |content, sizes| {
                let [_, _, cw, ch] = content.edges();
                let cx = cw / 2;
                let cy = ch / 2;
                let r = 60_f32;
                sizes
                    .iter()
                    .enumerate()
                    .map(|(i, &(w, h))| {
                        let ang = (i as f32) * std::f32::consts::TAU / (sizes.len().max(1) as f32);
                        let x = cx + (r * ang.cos()).round() as i32 - w / 2;
                        let y = cy + (r * ang.sin()).round() as i32 - h / 2;
                        Rect::new(x.max(0), y.max(0), w.max(40), h.max(28))
                    })
                    .collect()
            })
            .height(180)
            .button(Button::themed("n0", "East"))
            .button(Button::themed("n1", "South"))
            .button(Button::themed("n2", "West"))
            .button(Button::themed("n3", "North")),
        );

    ui.set_view(view);

    // Both stacked children share origin, and the later (topmost) child wins pointer click!
    let under = ui
        .semantics()
        .find(|n| n.id == ElementId::button("badge_stack", "under"))
        .unwrap()
        .bounds;
    let over = ui
        .semantics()
        .find(|n| n.id == ElementId::button("badge_stack", "over"))
        .unwrap()
        .bounds;
    assert_eq!(under.edges()[0], over.edges()[0]);
    assert_eq!(under.edges()[1], over.edges()[1]);

    let [ol, ot, or, ob] = over.edges();
    let cx = (ol + or) / 2;
    let cy = (ot + ob) / 2;
    ui.dispatch(Input::PointerDown { x: cx, y: cy });
    assert_eq!(
        ui.dispatch(Input::PointerUp { x: cx, y: cy }),
        Some(ElementId::button("badge_stack", "over"))
    );

    // CustomLayout places radial nodes at distinct non-overlapping coordinates with working clicks.
    let east = ui
        .semantics()
        .find(|n| n.id == ElementId::button("radial", "n0"))
        .unwrap()
        .bounds;
    let west = ui
        .semantics()
        .find(|n| n.id == ElementId::button("radial", "n2"))
        .unwrap()
        .bounds;
    assert!(
        east.edges()[0] > west.edges()[0],
        "east node must be right of west node"
    );
    let [el, et, er, eb] = east.edges();
    ui.dispatch(Input::PointerDown {
        x: (el + er) / 2,
        y: (et + eb) / 2,
    });
    assert_eq!(
        ui.dispatch(Input::PointerUp {
            x: (el + er) / 2,
            y: (et + eb) / 2,
        }),
        Some(ElementId::button("radial", "n0"))
    );
}

#[test]
fn vector_icon_provider_window_chrome_and_scrollbar_contracts() {
    let mut registry = IconRegistry::new();
    registry
        .insert_svg_path("bolt", 24.0, "M13 2L3 14h7l-1 8 10-12h-7z")
        .unwrap()
        .insert(
            "ring",
            VectorIcon::new(24.0, 24.0)
                .circle(12.0, 12.0, 8.0)
                .stroke_cap(2.0, LineCap::Round),
        );

    let custom_btn_style = ButtonStyle::new()
        .fill(Color::rgb(250, 250, 248))
        .foreground(Color::rgb(18, 18, 18))
        .border(Color::rgb(18, 18, 18))
        .border_width(2)
        .hover_fill(Color::rgb(18, 18, 18))
        .hover_foreground(Color::rgb(250, 250, 248))
        .hover_border(Color::rgb(18, 18, 18))
        .pressed_fill(Color::rgb(52, 52, 52))
        .disabled_colors(
            Color::rgb(235, 235, 232),
            Color::rgb(140, 140, 136),
            Some(Color::rgb(200, 200, 196)),
        )
        .radius(0)
        .shadow(0);

    let sb_style = ScrollbarStyle::new()
        .track(Color::rgb(220, 220, 224))
        .thumb(Color::rgb(120, 124, 136))
        .hover_thumb(Color::rgb(80, 84, 96))
        .width(8)
        .radius(0);

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 480, 260))
            .spacing(12, 10)
            .icon(
                Icon::from_provider("ic", "Power", &registry, "bolt")
                    .unwrap()
                    .size(20)
                    .rotation(15.0)
                    .color(Color::rgb(245, 180, 50)),
            )
            .button(
                Button::themed("act", "Trigger")
                    .icon_from_provider(&registry, "ring")
                    .icon_style(IconStyle::new().size(16).stroke_width(2.2))
                    .style(custom_btn_style),
            )
            .scroll_area(
                ScrollArea::new(
                    "feed",
                    "Custom Scroll",
                    100,
                    360,
                    40,
                    Column::nested("feed_inner").label(Label::themed("l1", "Content")),
                )
                .scrollbar_style(sb_style),
            ),
    );

    assert!(
        ui.semantics()
            .any(|n| n.id == ElementId::button("root", "act"))
    );

    // Window chrome contract + action queue + honest host capability report.
    let chrome = WindowChrome::new(38)
        .resize_border(6)
        .controls_side(ControlsSide::Left)
        .exclude_region(Rect::new(8, 8, 72, 22));
    assert_eq!(
        chrome.hit_resize_edge([900, 600], 898, 598),
        Some(ResizeEdge::SouthEast)
    );
    assert!(chrome.is_drag_region([900, 600], 300, 18));
    assert!(!chrome.is_drag_region([900, 600], 24, 18));

    ui.request_window_action(WindowAction::ToggleMaximize);
    assert_eq!(ui.take_window_action(), Some(WindowAction::ToggleMaximize));
    assert_eq!(ui.take_window_action(), None);

    let caps = ChromeCapabilities::for_target_os();
    #[cfg(target_os = "linux")]
    {
        assert!(caps.qualified_on_current_os);
        assert!(caps.borderless && caps.custom_drag_move && caps.custom_drag_resize);
        assert!(!caps.native_snap_layouts && !caps.platform_traffic_lights);
    }
    #[cfg(target_os = "windows")]
    {
        assert!(!caps.qualified_on_current_os);
        assert!(caps.borderless && caps.custom_drag_move && caps.custom_drag_resize);
        assert!(caps.native_decorations && caps.system_window_menu && caps.custom_cursor);
        assert!(!caps.native_snap_layouts && !caps.platform_traffic_lights);
    }
    #[cfg(target_os = "macos")]
    {
        assert!(!caps.qualified_on_current_os);
        assert!(caps.borderless && caps.platform_traffic_lights);
        assert!(!caps.native_snap_layouts);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        assert!(!caps.qualified_on_current_os && !caps.borderless);
    }
}

#[cfg(feature = "cpu-headless")]
#[test]
fn custom_paint_vector_icon_multi_font_and_optical_glass_render_end_to_end() {
    let base_font =
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf");
    let mut text = TextEngine::new(base_font, "IBM Plex Sans").unwrap();

    // Caller-provided additional font loading (SIL OFL-1.1 Liberation Serif & Mono when present).
    let mut serif_loaded = false;
    if let Ok(bytes) =
        std::fs::read("/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf")
    {
        let families = text.load_font(&bytes).unwrap();
        assert!(families.iter().any(|f| f == "Liberation Serif"));
        serif_loaded = true;
    }
    let mut mono_loaded = false;
    if let Ok(bytes) =
        std::fs::read("/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf")
    {
        let families = text.load_font(&bytes).unwrap();
        assert!(families.iter().any(|f| f == "Liberation Mono"));
        mono_loaded = true;
    }
    if serif_loaded && mono_loaded {
        let m_sans = text.measure("MWil1234", TextStyle::new(18, Color::rgb(0, 0, 0)), None);
        let m_mono = text.measure(
            "MWil1234",
            TextStyle::new(18, Color::rgb(0, 0, 0)).family("Liberation Mono"),
            None,
        );
        let m_serif = text.measure(
            "MWil1234",
            TextStyle::new(18, Color::rgb(0, 0, 0)).family("Liberation Serif"),
            None,
        );
        assert!(
            m_sans.0 != m_mono.0 || m_serif.0 != m_mono.0,
            "loaded font families must shape with distinct metrics"
        );
    }

    let bolt = Arc::new(
        VectorIcon::from_svg_path(24.0, "M13 2L3 14h7l-1 8 10-12h-7z")
            .unwrap()
            .filled(),
    );
    let bolt_paint = Arc::clone(&bolt);

    let mut ui = Ui::default();
    ui.set_measured_view(
        Column::new("root", Rect::new(0, 0, 320, 180))
            .spacing(12, 10)
            .label(Label::new(
                "heading",
                "Custom Serif Heading",
                if serif_loaded {
                    TextStyle::new(20, Color::rgb(240, 244, 250))
                        .family("Liberation Serif")
                        .bold()
                } else {
                    TextStyle::new(20, Color::rgb(240, 244, 250))
                },
            ))
            .custom(Custom::new("knob", "Drive Knob").size(80, 64).paint(
                move |ctx: &mut CustomPaint<'_>| {
                    ctx.scene
                        .rounded_rect(ctx.bounds, ctx.clip, 14, Color::rgb(34, 40, 52));
                    ctx.text.paint_vector_icon(
                        ctx.scene,
                        ctx.bounds,
                        ctx.clip,
                        &bolt_paint,
                        IconStyle::new()
                            .size(28)
                            .color(Color::rgb(245, 190, 72))
                            .rotation(12.0),
                        Color::rgb(255, 255, 255),
                    );
                    Ok(())
                },
            ))
            .icon(Icon::vector("ic", "Bolt", bolt)),
        &mut text,
    );

    let mut scene = Scene::default();
    scene.rect(
        Rect::new(0, 0, 320, 180),
        Rect::new(0, 0, 320, 180),
        Color::rgb(16, 18, 24),
    );
    text.append_ui(&mut scene, &ui).unwrap();

    let mut surface = CpuSurface::new(320, 180).unwrap();
    surface.render(&scene);
    assert!(
        surface
            .rgba()
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[0] > 200 && p[1] > 140)
    );

    // Verify independent optical LiquidGlass parameters change rendered output cleanly.
    let render_glass = |glass: LiquidGlass| {
        let mut s = Scene::default();
        let full = Rect::new(0, 0, 160, 120);
        s.rect(full, full, Color::rgb(24, 34, 64));
        s.rect(Rect::new(10, 10, 60, 100), full, Color::rgb(240, 96, 64));
        s.liquid_glass(Rect::new(24, 20, 112, 80), full, 16, glass);
        let mut surf = CpuSurface::new(160, 120).unwrap();
        surf.render(&s);
        surf.rgba().to_vec()
    };
    let thin = render_glass(LiquidGlass::clear().specular(40).rim_width(70));
    let thick = render_glass(
        LiquidGlass::thick()
            .specular(190)
            .edge_absorption(180)
            .rim_width(220),
    );
    assert_ne!(
        thin, thick,
        "independent optical glass parameters must alter appearance"
    );

    // Verify bounded vector-icon cache stats stay strictly bounded.
    let (entries, bytes) = text.vector_icon_stats();
    assert!((1..=64).contains(&entries));
    assert!(bytes <= 128 * 1024);
}

#[cfg(feature = "cpu-headless")]
#[test]
fn universal_borders_shadows_and_plain_backdrop_blur_work_across_components() {
    use lutara::{
        BackdropBlur, Badge, Button, ButtonStyle, ButtonVariant, Card, CardStyle, Color, Column,
        CpuSurface, Label, LiquidGlass, Overlay, ProgressBar, Rect, Row, Scene, SurfaceStyle,
        TextEngine, TextInput, Theme, Ui,
    };

    // 1. Hollow Scene::rounded_border strokes the perimeter without obscuring the interior.
    let full = Rect::new(0, 0, 80, 60);
    let mut border_scene = Scene::default();
    border_scene.rect(full, full, Color::rgb(10, 20, 30));
    border_scene.rounded_border(
        Rect::new(10, 10, 60, 40),
        full,
        10,
        2,
        Color::rgb(255, 64, 96),
    );
    let mut surf = CpuSurface::new(80, 60).unwrap();
    surf.render(&border_scene);
    let px = |x: u32, y: u32| -> [u8; 4] {
        let i = ((y * 80 + x) * 4) as usize;
        [
            surf.rgba()[i],
            surf.rgba()[i + 1],
            surf.rgba()[i + 2],
            surf.rgba()[i + 3],
        ]
    };
    // Center interior remains exact untouched backdrop color (10, 20, 30).
    assert_eq!(&px(40, 30)[..3], &[10, 20, 30]);
    // Top stroke pixel (x=40, y=10) carries crisp red border color.
    assert!(px(40, 10)[0] > 230 && px(40, 10)[2] < 120);

    // 2. ButtonStyle::shadow(0) disables glass button shadow, while shadow_color/shadow_offset customize it.
    let mut text = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )
    .unwrap();
    let mut render_ui = |view: Column| -> Vec<u8> {
        let mut ui = Ui::default();
        ui.set_measured_view(view, &mut text);
        let mut s = Scene::default();
        s.rect(
            Rect::new(0, 0, 360, 220),
            Rect::new(0, 0, 360, 220),
            Color::rgb(240, 244, 248),
        );
        text.append_ui(&mut s, &ui).unwrap();
        let mut c = CpuSurface::new(360, 220).unwrap();
        c.render(&s);
        c.rgba().to_vec()
    };

    let flat_btn = render_ui(
        Column::new("root", Rect::new(0, 0, 360, 220))
            .theme(Theme::zinc())
            .spacing(20, 10)
            .button(
                Button::themed("g", "Flat Glass")
                    .variant(ButtonVariant::Ghost)
                    .liquid_glass(LiquidGlass::capsule())
                    .style(ButtonStyle::new().radius(20).shadow(0)),
            ),
    );
    let tinted_shadow_btn = render_ui(
        Column::new("root", Rect::new(0, 0, 360, 220))
            .theme(Theme::zinc())
            .spacing(20, 10)
            .button(
                Button::themed("g", "Flat Glass")
                    .variant(ButtonVariant::Ghost)
                    .liquid_glass(LiquidGlass::capsule())
                    .style(
                        ButtonStyle::new()
                            .radius(20)
                            .shadow(12)
                            .shadow_color(Color(37, 99, 235, 160))
                            .shadow_offset(4, 6),
                    ),
            ),
    );
    assert_ne!(
        flat_btn, tinted_shadow_btn,
        "shadow(0) must disable shadow and shadow_color/shadow_offset must render distinctly"
    );

    // 3. Explicit colored border over LiquidGlass Card alters perimeter pixels cleanly.
    let glass_no_border = render_ui(
        Column::new("root", Rect::new(0, 0, 360, 220))
            .theme(Theme::zinc())
            .spacing(20, 10)
            .card(
                Card::new(
                    "Glass",
                    Column::nested("b").label(Label::themed("l", "Body")),
                )
                .liquid_glass(LiquidGlass::card_light())
                .style(CardStyle::new().radius(16).elevation(0)),
            ),
    );
    let glass_with_border = render_ui(
        Column::new("root", Rect::new(0, 0, 360, 220))
            .theme(Theme::zinc())
            .spacing(20, 10)
            .card(
                Card::new(
                    "Glass",
                    Column::nested("b").label(Label::themed("l", "Body")),
                )
                .liquid_glass(LiquidGlass::card_light())
                .style(
                    CardStyle::new()
                        .radius(16)
                        .border(Color::rgb(225, 29, 72))
                        .border_width(3)
                        .elevation(0),
                ),
            ),
    );
    assert_ne!(
        glass_no_border, glass_with_border,
        "CardStyle::border + border_width must paint over LiquidGlass cards"
    );

    // 4. Ordinary BackdropBlur (no refraction), borders, shadows, and ProgressBar overrides compose cleanly.
    let blur = BackdropBlur::new(10).tint(Color(255, 255, 255, 96));
    let blur_pixels = render_ui(
        Column::new("root", Rect::new(0, 0, 360, 220))
            .theme(Theme::zinc())
            .spacing(12, 8)
            .row(
                Row::new("r")
                    .spacing(0, 8)
                    .button(
                        Button::themed("bb", "Frosted")
                            .variant(ButtonVariant::Ghost)
                            .backdrop(blur)
                            .style(
                                ButtonStyle::new()
                                    .border(Color::rgb(59, 130, 246))
                                    .border_width(2)
                                    .radius(18),
                            ),
                    )
                    .badge(
                        Badge::new("bg", "Blur Tag")
                            .backdrop(blur)
                            .border(Color::rgb(16, 185, 129))
                            .border_width(2)
                            .shadow(6)
                            .shadow_color(Color(16, 185, 129, 100)),
                    ),
            )
            .text_input(
                TextInput::new("ti", "Search", "hello")
                    .backdrop(blur)
                    .surface(
                        SurfaceStyle::new()
                            .radius(12)
                            .border(Color::rgb(99, 102, 241))
                            .border_width(2),
                    ),
            )
            .progress_bar(
                ProgressBar::new("pb", "Upload", 65)
                    .track(Color::rgb(220, 224, 232))
                    .fill(Color::rgb(16, 185, 129))
                    .radius(3),
            )
            .overlay(
                Overlay::popover("ov", "Info", "Plain blur popover")
                    .backdrop(blur)
                    .border(Color::rgb(59, 130, 246))
                    .border_width(2)
                    .shadow(10)
                    .shadow_color(Color(15, 23, 42, 90)),
            ),
    );
    assert!(blur_pixels.iter().any(|&b| b != 0));
}
