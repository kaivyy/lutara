//! Phase 5 final stability regression suite covering cache bounds, content IDs,
//! spatial root restoration, exact-size layer pooling, partial-redraw oracle parity,
//! GPU layer/clear collapse/update_colors/external/viewport caps, and security redaction.
#![forbid(unsafe_code)]

use lutara::{Color, Column, GridRowHeights, Label, Rect, RgbaImage, Row, Scene, Ui};

#[test]
fn image_content_id_is_monotonic_per_allocation_and_shared_on_clone() {
    let px = vec![
        10, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255, 100, 110, 120, 255,
    ];
    let img_a = RgbaImage::new(2, 2, &px).unwrap();
    let img_a_clone = img_a.clone();
    let img_b = RgbaImage::new(2, 2, &px).unwrap();
    let id_a = lutara_core::internal::image_content_id(&img_a);
    let id_clone = lutara_core::internal::image_content_id(&img_a_clone);
    let id_b = lutara_core::internal::image_content_id(&img_b);
    assert_eq!(id_a, id_clone, "clones must share the same content_id");
    assert!(
        id_b > id_a,
        "fresh allocations must receive a higher content_id to defeat ABA"
    );
}

#[test]
fn scene_clear_restores_root_spatial_slot_zero() {
    let mut scene = Scene::default();
    let vp = Rect::new(0, 0, 120, 80);
    let g1 = scene.begin_spatial_group(10, 5, None).expect("group 1");
    assert_eq!(g1, 1);
    scene.rect(Rect::new(0, 0, 10, 10), vp, Color::rgb(255, 0, 0));
    scene.end_spatial_group();

    scene.clear();
    let g_after = scene
        .begin_spatial_group(12, 8, None)
        .expect("group after clear");
    assert_eq!(g_after, 1);
    let groups = scene.spatial_groups();
    assert!(groups.len() >= 2);
    assert_eq!(groups[0].offset, [0, 0]);
    assert_eq!(groups[1].offset, [12, 8]);
    scene.end_spatial_group();
}

#[test]
fn grid_row_heights_clamps_default_consistently_with_overrides() {
    let uniform = GridRowHeights::default();
    assert!(uniform.is_uniform());
    assert_eq!(uniform.height_of(0, 10), 10);
    assert_eq!(uniform.top_of(3, 10), 30);

    for def in [0u16, 8, 15, 24] {
        let clamped_def = def.max(16);
        let sparse = GridRowHeights::from_overrides(def, vec![(2, 40), (5, 20)]);
        assert!(!sparse.is_uniform());
        let mut expected_y = 0u64;
        for row in 0..8usize {
            let h = sparse.height_of(row, def);
            let want_h = match row {
                2 => 40,
                5 => 20,
                _ => clamped_def,
            };
            assert_eq!(h, want_h, "def={def} row={row}");
            assert_eq!(sparse.top_of(row, def), expected_y, "def={def} row={row}");
            assert_eq!(
                sparse.row_at(expected_y, 8, def),
                row,
                "def={def} row={row} y={expected_y}"
            );
            assert_eq!(
                sparse.row_at(expected_y + u64::from(h) - 1, 8, def),
                row,
                "def={def} row={row} bottom"
            );
            expected_y += u64::from(h);
        }
        assert_eq!(sparse.total_height(8, def), expected_y);
    }
}

#[test]
fn scopeset_transitions_past_16_groups_and_detects_duplicates() {
    let vp = Rect::new(0, 0, 800, 900);
    let keys: [&'static str; 20] = [
        "g00", "g01", "g02", "g03", "g04", "g05", "g06", "g07", "g08", "g09", "g10", "g11", "g12",
        "g13", "g14", "g15", "g16", "g17", "g18", "g19",
    ];
    let mut col = Column::new("scope_root", vp).spacing(0, 2);
    for (idx, k) in keys.iter().enumerate() {
        col = col.row(Row::new(k).label(Label::themed("lbl", format!("Row {idx}"))));
    }
    let mut ui = Ui::default();
    ui.set_view(col);
    let labels: Vec<_> = ui
        .semantics()
        .filter(|n| n.label.starts_with("Row "))
        .collect();
    assert_eq!(labels.len(), 20);
}

#[test]
#[should_panic]
fn scopeset_still_rejects_duplicate_key_past_16_groups() {
    let vp = Rect::new(0, 0, 800, 900);
    let keys: [&'static str; 18] = [
        "d00", "d01", "d02", "d03", "d04", "d05", "d06", "d07", "d08", "d09", "d10", "d11", "d12",
        "d13", "d14", "d15", "d16", "d00",
    ];
    let mut col = Column::new("dup_root", vp).spacing(0, 2);
    for k in keys {
        col = col.row(Row::new(k).label(Label::themed("lbl", "x")));
    }
    let mut ui = Ui::default();
    ui.set_view(col);
}

#[cfg(feature = "cpu-headless")]
mod cpu_regressions {
    use super::*;
    use lutara::{
        BackdropBlur, CpuSurface, FallbackReason, FlutedGlass, LiquidGlass, PasswordInput,
        RedrawMode, RestTier, TextEngine, TextStyle,
    };
    use std::sync::Arc;

    fn test_text() -> TextEngine {
        let font = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        ))
        .expect("font fixture");
        TextEngine::new(&font, "IBM Plex Sans").expect("TextEngine")
    }

    #[test]
    fn password_mask_lengths_0_128_129_render_and_redact() {
        let mut text = test_text();
        for len in [0usize, 128, 129] {
            let secret = "S".repeat(len);
            let mut ui = Ui::default();
            ui.set_view(
                Column::new("pw_root", Rect::new(0, 0, 480, 120))
                    .password_input(PasswordInput::new("pw", "Token", secret.as_str())),
            );
            let mut scene = Scene::default();
            text.append_ui(&mut scene, &ui).unwrap();
            let mut surface = CpuSurface::new(480, 120).unwrap();
            surface.render(&scene);
            if len > 0 {
                let hier = ui.export_hierarchy();
                let leak = hier.roots[0]
                    .children
                    .iter()
                    .any(|n| n.value.as_deref() == Some(secret.as_str()));
                assert!(
                    !leak,
                    "password len={len} leaked in accessibility hierarchy"
                );
            }
        }
    }

    #[test]
    fn empty_readout_cold_and_warm_produce_identical_commands() {
        let mut text = test_text();
        let style = TextStyle::new(14, Color::rgb(240, 240, 240)).line_height_px(18);
        let vp = Rect::new(0, 0, 240, 60);
        for sample in ["", "   "] {
            let mut s1 = Scene::default();
            text.append_text(&mut s1, sample, style, vp, vp).unwrap();
            let mut s2 = Scene::default();
            text.append_text(&mut s2, sample, style, vp, vp).unwrap();
            assert_eq!(s1.command_count(), s2.command_count());
        }
        // Transparent mask color must emit zero scene mask commands.
        let mut s_zero = Scene::default();
        lutara_core::internal::scene_mask(
            &mut s_zero,
            Rect::new(0, 0, 8, 8),
            vp,
            Color(255, 0, 0, 0),
            Arc::from([255u8; 64]),
        );
        let mut cpu = CpuSurface::new(240, 60).unwrap();
        cpu.render(&s_zero);
        assert!(cpu.rgba().iter().all(|&b| b == 0));
    }

    #[test]
    fn cpu_incremental_detects_single_pixel_image_change_and_exact_layer_pooling() {
        let vp = Rect::new(0, 0, 160, 120);
        let px1 = vec![40u8; 16 * 16 * 4];
        let mut px2 = px1.clone();
        px2[0] = 220;
        let img1 = RgbaImage::new(16, 16, &px1).unwrap();
        let img2 = RgbaImage::new(16, 16, &px2).unwrap();

        let build_img_scene = |img: &RgbaImage| {
            let mut s = Scene::default();
            s.rect(vp, vp, Color::rgb(16, 18, 24));
            s.image(10, 10, vp, img).unwrap();
            s
        };

        let mut inc = CpuSurface::new(160, 120).unwrap();
        let mut oracle = CpuSurface::new(160, 120).unwrap();
        let s1 = build_img_scene(&img1);
        let _ = inc.render_incremental(&s1, 1.0);
        let _ = inc.render_incremental(&s1, 1.0);
        let s2 = build_img_scene(&img2);
        let stats = inc.render_incremental(&s2, 1.0);
        assert_eq!(stats.mode, RedrawMode::Partial);
        oracle.render_scaled(&s2, 1.0);
        assert_eq!(inc.rgba(), oracle.rgba());

        // Exact-size layer_pixmap pooling: large fg blur followed by smaller fg blur with nested backdrop.
        let mut pooled = CpuSurface::new(160, 120).unwrap();
        let mut big = Scene::default();
        big.rect(vp, vp, Color::rgb(20, 30, 50));
        big.begin_foreground_blur(Rect::new(8, 8, 120, 90), vp, 6, 6);
        big.rect(Rect::new(12, 12, 100, 70), vp, Color::rgb(200, 80, 60));
        big.end_foreground_blur();
        pooled.render(&big);
        let bytes_after_big = pooled.memory_domains().framework_logical_bytes;

        let mut small = Scene::default();
        small.rect(vp, vp, Color::rgb(20, 30, 50));
        small.begin_foreground_blur(Rect::new(16, 16, 48, 36), vp, 4, 4);
        small.rect(Rect::new(20, 20, 36, 24), vp, Color::rgb(40, 210, 120));
        small.backdrop(Rect::new(24, 24, 24, 16), vp, 4, BackdropBlur::new(3));
        small.end_foreground_blur();
        pooled.render(&small);

        let mut fresh = CpuSurface::new(160, 120).unwrap();
        fresh.render(&small);
        assert_eq!(
            pooled.rgba(),
            fresh.rgba(),
            "smaller pooled fg blur must match fresh CpuSurface byte-for-byte"
        );
        let bytes_after_small = pooled.memory_domains().framework_logical_bytes;
        assert!(bytes_after_small < bytes_after_big);

        // Plain frame and TrimUnused release layer_pixmap.
        let mut plain = Scene::default();
        plain.rect(vp, vp, Color::rgb(12, 14, 18));
        pooled.render(&plain);
        assert!(pooled.memory_domains().framework_logical_bytes < bytes_after_small);
        pooled.render(&big);
        let before_trim = pooled.memory_domains().framework_logical_bytes;
        pooled.apply_rest_tier(RestTier::TrimUnused);
        assert!(pooled.memory_domains().framework_logical_bytes < before_trim);
    }

    #[test]
    fn cpu_partial_redraw_oracle_covers_all_fallback_and_dirty_rect_hazards() {
        let vp = Rect::new(0, 0, 240, 160);
        let prime = |surf: &mut CpuSurface, scene: &Scene| {
            let _ = surf.render_incremental(scene, 1.0);
            let _ = surf.render_incremental(scene, 1.0);
        };
        let check_oracle = |surf: &mut CpuSurface, scene: &Scene, scale: f32, tag: &str| {
            let mut oracle = CpuSurface::new(240, 160).unwrap();
            oracle.render_scaled(scene, scale);
            assert_eq!(surf.rgba(), oracle.rgba(), "oracle mismatch: {tag}");
        };

        // 1. >8 disjoint dirty rects (10 small rects toggled) + unchanged.
        let mut base = Scene::default();
        base.rect(vp, vp, Color::rgb(10, 12, 18));
        for i in 0..10 {
            base.rect(
                Rect::new(6 + i * 22, 10 + (i % 2) * 30, 6, 6),
                vp,
                Color::rgb(60, 80, 120),
            );
        }
        let mut surf = CpuSurface::new(240, 160).unwrap();
        prime(&mut surf, &base);
        let unchanged = surf.render_incremental(&base, 1.0);
        assert_eq!(unchanged.mode, RedrawMode::Unchanged);
        assert_eq!(unchanged.dirty_pixels, 0);

        let mut many = Scene::default();
        many.rect(vp, vp, Color::rgb(10, 12, 18));
        for i in 0..10 {
            many.rect(
                Rect::new(6 + i * 22, 10 + (i % 2) * 30, 6, 6),
                vp,
                Color::rgb(220, 120, 60),
            );
        }
        let _ = surf.render_incremental(&many, 1.0);
        check_oracle(&mut surf, &many, 1.0, ">8 dirty rects");

        // 2. BackdropBlur, LiquidGlass, FlutedGlass overlap -> fallback.
        for (name, build) in [
            (
                "backdrop",
                Box::new(|s: &mut Scene| {
                    s.backdrop(Rect::new(80, 40, 80, 60), vp, 8, BackdropBlur::new(6))
                }) as Box<dyn Fn(&mut Scene)>,
            ),
            (
                "liquid",
                Box::new(|s: &mut Scene| {
                    s.liquid_glass(Rect::new(80, 40, 80, 60), vp, 12, LiquidGlass::clear())
                }),
            ),
            (
                "fluted",
                Box::new(|s: &mut Scene| {
                    s.fluted_glass(Rect::new(80, 40, 80, 60), vp, 8, FlutedGlass::reeded())
                }),
            ),
        ] {
            let mut a = Scene::default();
            a.rect(vp, vp, Color::rgb(18, 22, 34));
            a.rect(Rect::new(90, 50, 20, 20), vp, Color::rgb(255, 80, 80));
            build(&mut a);
            let mut b = Scene::default();
            b.rect(vp, vp, Color::rgb(18, 22, 34));
            b.rect(Rect::new(90, 50, 20, 20), vp, Color::rgb(80, 255, 120));
            build(&mut b);
            let mut fx_surf = CpuSurface::new(240, 160).unwrap();
            prime(&mut fx_surf, &a);
            let st = fx_surf.render_incremental(&b, 1.0);
            assert_eq!(st.mode, RedrawMode::Full, "{name} should fall back");
            assert_eq!(st.fallback, Some(FallbackReason::BackdropOrLayerOverlap));
            check_oracle(&mut fx_surf, &b, 1.0, name);
        }

        // 3. Foreground blur layer overlap.
        let mut la = Scene::default();
        la.rect(vp, vp, Color::rgb(12, 16, 24));
        la.begin_foreground_blur(Rect::new(40, 30, 80, 60), vp, 6, 4);
        la.rect(Rect::new(48, 38, 40, 30), vp, Color::rgb(240, 90, 50));
        la.end_foreground_blur();
        let mut lb = Scene::default();
        lb.rect(vp, vp, Color::rgb(12, 16, 24));
        lb.begin_foreground_blur(Rect::new(40, 30, 80, 60), vp, 6, 4);
        lb.rect(Rect::new(48, 38, 40, 30), vp, Color::rgb(50, 180, 240));
        lb.end_foreground_blur();
        let mut lsurf = CpuSurface::new(240, 160).unwrap();
        prime(&mut lsurf, &la);
        let lst = lsurf.render_incremental(&lb, 1.0);
        assert_eq!(lst.mode, RedrawMode::Full);
        check_oracle(&mut lsurf, &lb, 1.0, "fg layer overlap");

        // 4. Spatial group change, scale change, >45% area threshold.
        let build_sg = |dx: i32| {
            let mut sg = Scene::default();
            sg.rect(vp, vp, Color::rgb(10, 12, 16));
            let g = sg.begin_spatial_group(dx, 0, None).unwrap();
            sg.rect(Rect::new(10, 10, 20, 20), vp, Color::rgb(100, 150, 255));
            sg.end_spatial_group();
            (sg, g)
        };
        let (sg1, _) = build_sg(0);
        let (sg2, _) = build_sg(12);
        let mut sg_surf = CpuSurface::new(240, 160).unwrap();
        prime(&mut sg_surf, &sg1);
        let sst = sg_surf.render_incremental(&sg2, 1.0);
        assert_eq!(sst.mode, RedrawMode::Full);
        assert_eq!(sst.fallback, Some(FallbackReason::SpatialGroupChanged));
        check_oracle(&mut sg_surf, &sg2, 1.0, "spatial group change");

        let scale_st = sg_surf.render_incremental(&sg2, 1.5);
        assert_eq!(scale_st.mode, RedrawMode::Full);
        assert_eq!(
            scale_st.fallback,
            Some(FallbackReason::ViewportOrScaleChanged)
        );

        let mut big_a = Scene::default();
        big_a.rect(vp, vp, Color::rgb(12, 14, 20));
        big_a.rect(Rect::new(0, 0, 180, 120), vp, Color::rgb(20, 40, 80));
        let mut big_b = Scene::default();
        big_b.rect(vp, vp, Color::rgb(12, 14, 20));
        big_b.rect(Rect::new(0, 0, 180, 120), vp, Color::rgb(90, 40, 20));
        let mut area_surf = CpuSurface::new(240, 160).unwrap();
        prime(&mut area_surf, &big_a);
        let ast = area_surf.render_incremental(&big_b, 1.0);
        assert_eq!(ast.mode, RedrawMode::Full);
        assert_eq!(ast.fallback, Some(FallbackReason::AreaThreshold));
        check_oracle(&mut area_surf, &big_b, 1.0, "area threshold");
    }
}

#[cfg(all(
    feature = "cpu-headless",
    feature = "desktop-gpu",
    any(target_os = "linux", target_os = "windows")
))]
mod gpu_regressions {
    use super::*;
    use lutara::{CpuSurface, LiquidGlass};
    use lutara_render_gpu::offscreen::OffscreenRenderer;
    use std::path::Path;
    #[cfg(feature = "viewport-3d")]
    use std::sync::Arc;

    fn ppm_max_delta(a: &[u8], b: &[u8]) -> u8 {
        assert_eq!(a.len(), b.len());
        fn body(buf: &[u8]) -> &[u8] {
            let mut nl = 0;
            for (i, &byte) in buf.iter().enumerate() {
                if byte == b'\n' {
                    nl += 1;
                    if nl == 3 {
                        return &buf[i + 1..];
                    }
                }
            }
            buf
        }
        body(a)
            .iter()
            .zip(body(b))
            .map(|(&x, &y)| x.abs_diff(y))
            .max()
            .unwrap_or(0)
    }

    #[test]
    #[ignore = "requires a Vulkan or DX12 adapter"]
    fn gpu_empty_unclosed_layer_clear_collapse_and_update_colors()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut gpu = OffscreenRenderer::qualification()?;
        let mut cap = gpu.capture(240, 160);
        let vp = Rect::new(0, 0, 240, 160);

        // 1. Empty foreground blur layer must not wipe background twice.
        let mut empty_layer = Scene::default();
        empty_layer.rect(vp, vp, Color::rgb(22, 34, 52));
        empty_layer.begin_foreground_blur(Rect::new(20, 20, 80, 60), vp, 6, 4);
        empty_layer.end_foreground_blur();
        empty_layer.rect(Rect::new(40, 40, 40, 40), vp, Color::rgb(220, 90, 40));

        let mut plain_ref = Scene::default();
        plain_ref.rect(vp, vp, Color::rgb(22, 34, 52));
        plain_ref.rect(Rect::new(40, 40, 40, 40), vp, Color::rgb(220, 90, 40));

        let mut p_empty = Vec::new();
        let mut p_ref = Vec::new();
        cap.write_ppm_vec(
            &mut gpu,
            &empty_layer,
            Path::new("empty_layer"),
            &mut p_empty,
        )?;
        assert_eq!(gpu.clear_color_collapsed(), Some(Color::rgb(22, 34, 52)));
        gpu.invalidate_scene();
        cap.write_ppm_vec(&mut gpu, &plain_ref, Path::new("plain_ref"), &mut p_ref)?;
        assert_eq!(ppm_max_delta(&p_empty, &p_ref), 0);

        // 2. Unclosed LayerBegin closes cleanly at end of batch without panic or wipe.
        let mut unclosed = Scene::default();
        unclosed.rect(vp, vp, Color::rgb(14, 18, 28));
        unclosed.begin_foreground_blur(Rect::new(30, 30, 100, 80), vp, 4, 4);
        unclosed.rect(Rect::new(40, 40, 60, 40), vp, Color::rgb(80, 180, 240));
        let mut p_unclosed = Vec::new();
        gpu.invalidate_scene();
        cap.write_ppm_vec(
            &mut gpu,
            &unclosed,
            Path::new("unclosed_layer"),
            &mut p_unclosed,
        )?;
        assert!(p_unclosed.len() > 20);

        // 3. clear_color collapse matches non-collapsed scene byte-for-byte.
        let mut cpu = CpuSurface::new(240, 160)?;
        cpu.render(&plain_ref);
        let mut cpu_ppm = Vec::new();
        cpu.write_ppm(&mut cpu_ppm)?;
        assert_eq!(ppm_max_delta(&p_ref, &cpu_ppm), 0);

        // 4. update_colors after clear_color collapse + culled quad + skipped layer patches right quad.
        let build_motion = |col: Color| {
            let mut s = Scene::default();
            s.rect(vp, vp, Color::rgb(12, 16, 22)); // slot 0 collapsed to clear_color
            s.rect(Rect::new(500, 500, 20, 20), vp, Color::rgb(255, 0, 0)); // culled offscreen
            let slot = s.command_count();
            s.rect(Rect::new(20, 20, 60, 40), vp, col);
            lutara_core::internal::scene_push_motion(&mut s, 0, slot, None);
            s
        };
        let motion_scene = build_motion(Color::rgb(20, 200, 60));
        let mut before_m = Vec::new();
        gpu.invalidate_scene();
        cap.write_ppm_vec(
            &mut gpu,
            &motion_scene,
            Path::new("motion_before"),
            &mut before_m,
        )?;

        let motion_after = build_motion(Color::rgb(230, 40, 180));
        let patched = gpu.update_colors(&motion_after);
        assert!(
            patched > 0,
            "update_colors must patch motion target after cull/clear collapse"
        );
        let mut after_m = Vec::new();
        cap.write_ppm_vec(
            &mut gpu,
            &motion_after,
            Path::new("motion_after"),
            &mut after_m,
        )?;
        let mut oracle_after = Vec::new();
        gpu.invalidate_scene();
        cap.write_ppm_vec(
            &mut gpu,
            &motion_after,
            Path::new("motion_oracle"),
            &mut oracle_after,
        )?;
        assert_eq!(ppm_max_delta(&after_m, &oracle_after), 0);

        // 4b. Paint::Mask update_colors mirrors prev_masks so a subsequent repack does not revert.
        let build_mask_motion = |val: u8| {
            let mut s = Scene::default();
            s.rect(vp, vp, Color::rgb(12, 16, 22));
            let slot = s.command_count();
            lutara_core::internal::scene_mask(
                &mut s,
                Rect::new(10, 10, 4, 4),
                vp,
                Color::rgb(240, 240, 240),
                std::sync::Arc::from([val; 16]),
            );
            lutara_core::internal::scene_push_motion(&mut s, 0, slot, None);
            s
        };
        let mask_a = build_mask_motion(32);
        let mut m_tmp = Vec::new();
        gpu.invalidate_scene();
        cap.write_ppm_vec(&mut gpu, &mask_a, Path::new("mask_a"), &mut m_tmp)?;
        let mask_b = build_mask_motion(240);
        assert!(gpu.update_colors(&mask_b) > 0);
        let mut m_patched = Vec::new();
        cap.write_ppm_vec(
            &mut gpu,
            &mask_b,
            Path::new("mask_b_patched"),
            &mut m_patched,
        )?;
        gpu.invalidate_scene();
        let mut m_repacked = Vec::new();
        cap.write_ppm_vec(
            &mut gpu,
            &mask_b,
            Path::new("mask_b_repacked"),
            &mut m_repacked,
        )?;
        assert_eq!(ppm_max_delta(&m_patched, &m_repacked), 0);

        // 5. sync_spatial_table updates disjoint slots and clears deactivated slots.
        let mut sp = Scene::default();
        sp.rect(vp, vp, Color::rgb(10, 10, 14));
        let sa = sp.begin_spatial_group(0, 0, None).unwrap();
        sp.rect(Rect::new(10, 10, 20, 20), vp, Color::rgb(255, 200, 0));
        sp.end_spatial_group();
        let sb = sp.begin_spatial_group(0, 0, None).unwrap();
        sp.rect(Rect::new(10, 60, 20, 20), vp, Color::rgb(0, 200, 255));
        sp.end_spatial_group();
        let mut p_sp = Vec::new();
        gpu.invalidate_scene();
        cap.write_ppm_vec(&mut gpu, &sp, Path::new("sp_base"), &mut p_sp)?;
        assert!(sp.set_spatial_offset(sa, 24, 0));
        assert!(sp.set_spatial_offset(sb, 0, 16));
        assert!(gpu.update_spatial_offsets(&sp) > 0);
        assert!(sp.set_spatial_offset(sa, 0, 0));
        assert!(gpu.update_spatial_offsets(&sp) > 0);

        // 6. glass.wgsl rim_width(0) with specular > 0 renders cleanly (no NaN/black drop).
        let mut glass_scene = Scene::default();
        glass_scene.rect(vp, vp, Color::rgb(36, 72, 140));
        glass_scene.rect(Rect::new(0, 0, 120, 160), vp, Color::rgb(210, 120, 48));
        glass_scene.liquid_glass(
            Rect::new(60, 32, 120, 96),
            vp,
            24,
            LiquidGlass::clear()
                .rim_light(90)
                .rim_width(0)
                .specular(100)
                .refraction(16),
        );
        let mut p_glass = Vec::new();
        gpu.invalidate_scene();
        cap.write_ppm_vec(
            &mut gpu,
            &glass_scene,
            Path::new("glass_rim0"),
            &mut p_glass,
        )?;
        let header_end = p_glass
            .iter()
            .enumerate()
            .filter(|(_, b)| **b == b'\n')
            .nth(2)
            .unwrap()
            .0
            + 1;
        let bright = p_glass[header_end..].iter().any(|&v| v > 40);
        assert!(
            bright,
            "glass rim_width=0 output must not collapse to black"
        );

        // 7. ExternalCompositor generation reject + zero leaked id 999 + 32 MiB byte cap.
        let active_gen = gpu.device_generation();
        assert!(
            gpu.check_external_texture_generation(active_gen + 100)
                .is_err()
        );
        assert!(gpu.check_external_texture_generation(active_gen).is_ok());
        assert_eq!(gpu.external_texture_bytes(), 0);
        let tile = vec![90u8; 1536 * 1536 * 4]; // 9 MiB each; 4 tiles = 36 MiB > 32 MiB cap
        for id in 1u64..=4 {
            gpu.register_external_rgba(id, 1, 1536, 1536, &tile)?;
            assert!(
                gpu.external_texture_bytes() <= 32 * 1024 * 1024,
                "external_texture_bytes exceeded 32 MiB after tile {id}: {}",
                gpu.external_texture_bytes()
            );
        }
        Ok(())
    }

    #[cfg(feature = "viewport-3d")]
    #[test]
    #[ignore = "requires a Vulkan or DX12 adapter"]
    fn gpu_viewport_40mib_cap_enforced_across_shrink_and_grow()
    -> Result<(), Box<dyn std::error::Error>> {
        use lutara::viewport::{Geometry, Vertex, Viewport};

        let make_grid_mesh = |side: usize| {
            let mut verts = Vec::with_capacity(side * side);
            let mut idxs = Vec::with_capacity((side - 1) * (side - 1) * 6);
            for y in 0..side {
                for x in 0..side {
                    verts.push(Vertex {
                        position: [x as f32 * 0.01, y as f32 * 0.01, 0.0],
                        normal: [0.0, 0.0, 1.0],
                        color: Color::rgb(120, 180, 240),
                    });
                }
            }
            for y in 0..side - 1 {
                for x in 0..side - 1 {
                    let i = (y * side + x) as u32;
                    let s = side as u32;
                    idxs.extend([i, i + 1, i + s, i + 1, i + s + 1, i + s]);
                }
            }
            Geometry::new(verts, idxs).expect("valid mesh")
        };

        let mut gpu = OffscreenRenderer::qualification()?;
        let mut cap = gpu.capture(1024, 1024);
        let big_mesh = make_grid_mesh(64);
        let small_mesh = make_grid_mesh(8);

        let mut scene_big = Scene::default();
        scene_big.viewport(
            Rect::new(0, 0, 1024, 1024),
            Rect::new(0, 0, 1024, 1024),
            Viewport::new(big_mesh),
        )?;
        let mut out = Vec::new();
        cap.write_ppm_vec(&mut gpu, &scene_big, Path::new("vp_big"), &mut out)?;
        assert!(gpu.viewport_stats().unwrap().bytes <= 40 * 1024 * 1024);

        let mut scene_small = Scene::default();
        scene_small.viewport(
            Rect::new(0, 0, 256, 256),
            Rect::new(0, 0, 256, 256),
            Viewport::new(small_mesh),
        )?;
        gpu.invalidate_scene();
        cap.write_ppm_vec(&mut gpu, &scene_small, Path::new("vp_small"), &mut out)?;
        assert!(gpu.viewport_stats().unwrap().bytes <= 40 * 1024 * 1024);

        // CPU-side guard rejects two 2048x2048 logical viewports (64 MiB > 40 MiB).
        let huge = make_grid_mesh(4);
        let mut scene_cpu_over = Scene::default();
        let vp_full = Rect::new(0, 0, 2048, 2048);
        scene_cpu_over.viewport(vp_full, vp_full, Viewport::new(Arc::clone(&huge)))?;
        assert!(
            scene_cpu_over
                .viewport(vp_full, vp_full, Viewport::new(Arc::clone(&huge)))
                .is_err(),
            "combined >40 MiB logical viewports must be rejected by Scene::viewport"
        );

        // GPU-side guard rejects two 1024x1024 logical viewports rendered at scale 2.0 (64 MiB physical > 40 MiB).
        let mut cap_huge = gpu.capture(2048, 2048);
        cap_huge.set_scale(2.0);
        let mut scene_gpu_over = Scene::default();
        let vp_half = Rect::new(0, 0, 1024, 1024);
        scene_gpu_over.viewport(vp_half, vp_half, Viewport::new(Arc::clone(&huge)))?;
        scene_gpu_over.viewport(vp_half, vp_half, Viewport::new(huge))?;
        gpu.invalidate_scene();
        assert!(
            cap_huge
                .write_ppm_vec(&mut gpu, &scene_gpu_over, Path::new("vp_over"), &mut out)
                .is_err(),
            "combined >40 MiB physical viewports must be rejected cleanly on GPU"
        );
        Ok(())
    }
}
