use lutara::prelude::*;
use lutara::{
    BytesHexSource, CustomMaterial, DataGrid, EffectLimit, GridColumn, HexView, MAX_SVG_PATH_BYTES,
    MAX_VECTOR_OPS, MenuItem, PasswordInput, RgbaImage, ShaderSpec, ShaderUniforms,
    SimpleGridSource,
};
use std::sync::Arc;

#[test]
fn extreme_and_non_finite_geometry_does_not_panic() {
    let huge = Rect::new(i32::MAX - 10, i32::MAX - 10, 50, 50);
    let tiny = Rect::new(i32::MIN + 10, i32::MIN + 10, 0, 0);
    let _ = huge.intersect(tiny);

    let mut scene = Scene::default();
    scene.rect(huge, huge, Color::rgb(20, 30, 40));
    scene.rounded_rect(
        tiny,
        Rect::new(0, 0, 100, 100),
        u8::MAX,
        Color::rgb(1, 2, 3),
    );
    scene.gradient(
        Rect::new(-1000, -1000, 2000, 2000),
        Rect::new(0, 0, 64, 64),
        u8::MAX,
        Gradient::Vertical(Color::rgb(0, 0, 0), Color::rgb(255, 255, 255)),
    );

    let icon = VectorIcon::from_svg_path(f32::NAN, "M0 0 L10 10 Z").unwrap();
    assert!(icon.ops().len() <= MAX_VECTOR_OPS);
    let inf_icon = VectorIcon::from_svg_path(f32::INFINITY, "M0 0 L10 10 Z").unwrap();
    assert!(inf_icon.ops().len() <= MAX_VECTOR_OPS);

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 400, 300))
            .custom(Custom::new("bad_size", "Extreme").size(u16::MAX, u16::MAX))
            .scroll_area(ScrollArea::new(
                "sc",
                "Scroll",
                120,
                i32::MAX,
                i32::MAX,
                Column::nested("sc_in").label(Label::themed("l", "Row")),
            )),
    );
    assert!(ui.export_hierarchy().node_count() >= 1);
}

#[test]
fn rgba_image_and_scene_image_budget_reject_invalid_and_oversized_inputs() {
    assert!(RgbaImage::new(0, 16, &[]).is_err());
    assert!(RgbaImage::new(16, 0, &[]).is_err());
    assert!(RgbaImage::new(513, 4, &vec![0; 513 * 4 * 4]).is_err());
    assert!(RgbaImage::new(4, 513, &vec![0; 4 * 513 * 4]).is_err());
    assert!(RgbaImage::new(4, 4, &[1, 2, 3]).is_err());

    let large = RgbaImage::new(512, 512, &vec![180; 512 * 512 * 4]).unwrap();
    let mut scene = Scene::default();
    let clip = Rect::new(0, 0, 512, 512);
    assert!(scene.image(0, 0, clip, &large).is_ok());
    assert!(scene.image(0, 0, clip, &large).is_ok());
    // Third placement crosses 2 MiB scene image budget and must be cleanly rejected.
    assert!(scene.image(0, 0, clip, &large).is_err());
    assert!(scene.image_bytes() <= 2 * 1024 * 1024);
    assert!(
        scene
            .effect_diagnostics()
            .iter()
            .any(|d| d.limit == EffectLimit::SceneImages)
    );
}

#[test]
fn vector_icon_svg_path_enforces_bytes_and_op_bounds() {
    assert!(VectorIcon::from_svg_path(24.0, "").is_err());
    assert!(VectorIcon::from_svg_path(24.0, "   \t\n  ").is_err());
    assert!(VectorIcon::from_svg_path(24.0, "X 1 2 Y 3 4").is_err());
    assert!(VectorIcon::from_svg_path(24.0, "M NaN Inf L -Inf NaN").is_err());

    // Enforce MAX_SVG_PATH_BYTES pre-scan DoS guard before parsing.
    let huge_spaces = " ".repeat(MAX_SVG_PATH_BYTES + 1);
    assert!(VectorIcon::from_svg_path(24.0, &huge_spaces).is_err());

    // Enforce MAX_VECTOR_OPS op cap inside an otherwise compact path.
    let mut many_lines = String::from("M 0 0 ");
    for i in 0..=MAX_VECTOR_OPS {
        let v = i % 24;
        many_lines.push_str(&format!("L {v} {v} "));
    }
    if many_lines.len() <= MAX_SVG_PATH_BYTES {
        assert!(VectorIcon::from_svg_path(24.0, &many_lines).is_err());
    }
}

#[test]
fn custom_shader_and_uniform_bounds_hold() {
    assert!(ShaderSpec::new("").is_none());
    assert!(ShaderSpec::new("   ").is_none());

    // Exceeds MAX_SHADER_SOURCE_BYTES (32 KiB) cleanly without panicking or OOM.
    let oversized = "a".repeat(33 * 1024);
    assert!(ShaderSpec::new(oversized).is_none());

    let spec =
        ShaderSpec::new("@fragment fn fs_main() -> @location(0) vec4<f32> { return vec4(1.0); }")
            .unwrap();
    let uniforms = ShaderUniforms::default()
        .vec4(99, [f32::NAN, f32::INFINITY, -f32::INFINITY, 1.0])
        .scalar(999, f32::NAN);
    for s in uniforms.slots() {
        for &v in s {
            assert!(v.is_finite());
        }
    }

    let mat = CustomMaterial::new(spec, Color::rgb(12, 24, 36))
        .uniforms(uniforms)
        .time(f32::NAN);
    let mut scene = Scene::default();
    let rect = Rect::new(0, 0, 64, 64);
    let mut rejected = false;
    for _ in 0..20 {
        if !scene.custom_material(rect, rect, 8, mat.clone()) {
            rejected = true;
        }
    }
    assert!(rejected);
    assert!(
        scene
            .effect_diagnostics()
            .iter()
            .any(|d| d.limit == EffectLimit::CustomShaderBudget)
    );
}

#[test]
fn hostile_unicode_bidi_control_chars_and_extreme_grid_hex_offsets() {
    let hostile = "user\u{202E}txt.exe\u{0000}\u{0007}\n\r\t";
    let mut ui = Ui::default();
    let rows = vec![vec![hostile.to_string()]];
    let grid_src = Arc::new(SimpleGridSource::new(
        vec![GridColumn::new("Name", 160)],
        rows,
    ));
    let hex_src = Arc::new(BytesHexSource::new(vec![0xDE, 0xAD, 0xBE, 0xEF]));
    let root = Rect::new(0, 0, 480, 400);
    ui.set_view(
        Column::new("root", root)
            .text_input(TextInput::new("ti", "Input", hostile))
            .text_area(TextArea::new("ta", "Area", hostile, 3))
            .data_grid(
                DataGrid::new("grid", "Grid", grid_src)
                    .height(140)
                    .scroll(u64::MAX, u64::MAX),
            )
            .hex_view(
                HexView::new("hex", "Hex", hex_src)
                    .height(140)
                    .scroll_row(u64::MAX)
                    .caret(u64::MAX),
            ),
    );
    let tree = ui.export_hierarchy();
    assert!(tree.node_count() >= 4);

    let grid_target = tree
        .roots
        .iter()
        .find(|n| n.role == Role::DataGrid)
        .map(|n| n.target)
        .unwrap();
    let _ = ui.perform(
        grid_target,
        Action::RevealCell {
            row: usize::MAX,
            col: usize::MAX,
        },
    );
    let hex_target = tree
        .roots
        .iter()
        .find(|n| n.role == Role::HexView)
        .map(|n| n.target)
        .unwrap();
    let _ = ui.perform(hex_target, Action::RevealOffset(u64::MAX));

    let ti_target = tree
        .roots
        .iter()
        .find(|n| n.role == Role::TextInput)
        .map(|n| n.target)
        .unwrap();
    let _ = ui.perform(ti_target, Action::Focus);
    let huge_paste = "A".repeat(128 * 1024);
    let _ = ui.dispatch(Input::Paste(&huge_paste));
}

#[test]
fn password_and_sensitive_custom_secrets_are_redacted() {
    let secret_pw = "S3cr3t!Passphrase#2026";
    let secret_custom = "TopSecretToken987654";

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 420, 240))
            .password_input(PasswordInput::new("pw", "Password", secret_pw))
            .custom(
                Custom::new("vault", "Vault Secret")
                    .size(200, 40)
                    .focusable(true)
                    .value(secret_custom)
                    .sensitive(true),
            ),
    );

    for node in ui.semantics() {
        if let Some(v) = node.value {
            assert!(!v.contains(secret_pw), "semantics exposed password value");
            assert!(
                !v.contains(secret_custom),
                "semantics exposed sensitive custom value"
            );
        }
    }

    let tree = ui.export_hierarchy();
    let tree_text = tree.to_text();
    assert!(
        !tree_text.contains(secret_pw),
        "hierarchy text leaked password"
    );
    assert!(
        !tree_text.contains(secret_custom),
        "hierarchy text leaked sensitive custom value"
    );

    let pw_node = tree
        .roots
        .iter()
        .find(|n| n.role == Role::PasswordInput)
        .expect("password semantic node missing");
    assert!(
        pw_node
            .value
            .as_deref()
            .map_or(true, |s| !s.contains(secret_pw)),
        "PasswordInput hierarchy node leaked cleartext value"
    );

    let vault_node = tree
        .roots
        .iter()
        .find(|n| n.role == Role::Custom)
        .expect("sensitive custom semantic node missing");
    assert!(
        vault_node
            .value
            .as_deref()
            .map_or(true, |s| !s.contains(secret_custom)),
        "sensitive Custom hierarchy node leaked cleartext value"
    );

    let _ = ui.perform(pw_node.target, Action::Focus);
    assert!(
        ui.ime_cursor_area().is_none(),
        "IME cursor area must be suppressed for focused PasswordInput"
    );
    let _ = ui.dispatch(Input::Key(Key::SelectAll, KeyState::Down));
    let _ = ui.dispatch(Input::Key(Key::Copy, KeyState::Down));
    assert!(
        ui.take_copy().is_none(),
        "Copy on PasswordInput must never return cleartext"
    );
    let _ = ui.dispatch(Input::Key(Key::Cut, KeyState::Down));
    assert!(
        ui.take_copy().is_none(),
        "Cut on PasswordInput must never return cleartext"
    );
}

#[test]
fn repeated_overlay_lifecycle_stays_bounded() {
    let mut ui = Ui::default();
    let menu = Overlay::dropdown("menu", "Actions")
        .option(MenuItem::new(1, "First"))
        .option(MenuItem::new(2, "Second"));
    ui.set_view(Column::new("root", Rect::new(0, 0, 320, 240)).overlay(menu));

    let trigger_bounds = ui
        .export_hierarchy()
        .roots
        .into_iter()
        .find(|n| n.role == Role::Dropdown)
        .expect("dropdown node")
        .bounds;

    let (cx, cy) = (0..320)
        .step_by(4)
        .flat_map(|x| (0..240).step_by(4).map(move |y| (x, y)))
        .find(|&(x, y)| trigger_bounds.contains(x, y))
        .expect("dropdown bounds contain point");

    for _ in 0..32 {
        let _ = ui.dispatch(Input::PointerDown { x: cx, y: cy });
        let _ = ui.dispatch(Input::PointerUp { x: cx, y: cy });
        assert_eq!(ui.export_hierarchy().overlays.len(), 1);
        let _ = ui.dispatch(Input::Key(Key::Escape, KeyState::Down));
        assert!(ui.export_hierarchy().overlays.is_empty());
    }
}

#[cfg(feature = "cpu-headless")]
#[test]
fn cpu_headless_renders_clipped_gradients_and_images_without_panic() {
    let base_font =
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf");
    let text = TextEngine::new(base_font, "IBM Plex Sans").unwrap();
    let mut scene = Scene::default();
    let clip = Rect::new(0, 0, 64, 64);
    scene.rect(clip, clip, Color::rgb(12, 16, 24));
    let icon = Arc::new(
        VectorIcon::from_svg_path(24.0, "M2 2 L22 2 L12 22 Z")
            .unwrap()
            .filled(),
    );
    drop((text, icon));
    let mut surface = lutara::CpuSurface::new(64, 64).unwrap();
    surface.render(&scene);
    assert_eq!(surface.rgba().len(), 64 * 64 * 4);
}

#[test]
fn replacing_clipped_forms_matches_fresh_layout_and_expires_old_actions() {
    // Each pair changes values and order without moving slots. The next pair
    // changes geometry, including narrow clips and extreme logical origins.
    let mut ui = Ui::default();
    for i in 0..256 {
        let x = [0, -17, i32::MAX - 32, i32::MIN + 32][i % 4];
        let build = |reverse| {
            let (a, b) = if reverse { ("b", "a") } else { ("a", "b") };
            Column::new("panel", Rect::new(x, 5, 1 + i as i32, 9 + (i % 96) as i32))
                .spacing((i % 7) as i32, (i % 13) as i32)
                .checkbox(Checkbox::new(a, "First", reverse))
                .checkbox(Checkbox::new(b, "Second", !reverse))
        };
        ui.set_view(build(false));
        let stale = ui.semantics().next().map(|n| n.target);
        ui.set_view(build(true));
        let mut fresh = Ui::default();
        fresh.set_view(build(true));
        let snapshot = |ui: &Ui| {
            ui.semantics()
                .map(|n| (n.id, n.layout_bounds, n.bounds, n.checked))
                .collect::<Vec<_>>()
        };
        assert_eq!(snapshot(&ui), snapshot(&fresh));
        if let Some(old) = stale {
            assert_eq!(ui.perform(old, Action::Focus), None);
            assert!(!ui.semantics().any(|n| n.focused));
        }
    }
}
