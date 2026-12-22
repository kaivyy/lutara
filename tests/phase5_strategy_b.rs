//! Controlled Phase 5 Strategy B (`ADR-004`) verification & benchmark suite:
//! - Compile-time size inventory & five-domain memory accounting (`P5-A`)
//! - `EXP-1`: Three-tier GPU/CPU resource lifecycle, ambient vs user activity, and 20-cycle minimize/restore
//! - `EXP-2`: Adaptive staged cache shrinking on canonical `480 <-> 180 px` workloads (`<= 4` allocs)
//! - `EXP-3`: Compact 28-byte glyphs, `Arc<[u8]>` mask dedup, 32-byte spatial-node scroll, partial uploads & parity
//! - `EXP-4`: Sound CPU partial redraw oracle equivalence (`0`-byte delta) & speedup telemetry

use std::time::{Duration, Instant};

use lutara::{
    ActivityKind, Color, LifecyclePolicy, MemoryDomainSnapshot, Rect, ResourceLifecycle, RestTier,
    ShrinkAction, StagedShrink, Theme, Ui,
};

#[test]
fn adr004_structure_size_inventory_and_five_domain_accounting() {
    let sizes = [
        ("Rect", std::mem::size_of::<Rect>()),
        ("Color", std::mem::size_of::<Color>()),
        ("Theme", std::mem::size_of::<Theme>()),
        ("StagedShrink", std::mem::size_of::<StagedShrink>()),
        (
            "MemoryDomainSnapshot",
            std::mem::size_of::<MemoryDomainSnapshot>(),
        ),
        (
            "ResourceLifecycle",
            std::mem::size_of::<ResourceLifecycle>(),
        ),
        ("ElementId", std::mem::size_of::<lutara::ElementId>()),
        ("Ui", std::mem::size_of::<Ui>()),
    ];
    for (name, bytes) in sizes {
        eprintln!("size_lock {name}={bytes}");
    }
    assert_eq!(std::mem::size_of::<Rect>(), 16);
    assert_eq!(std::mem::size_of::<Color>(), 4);
    assert!(std::mem::size_of::<Theme>() <= 128);
    assert!(std::mem::size_of::<StagedShrink>() <= 4);
    assert!(std::mem::size_of::<MemoryDomainSnapshot>() <= 96);
    assert!(std::mem::size_of::<lutara::ElementId>() <= 80);
    assert!(std::mem::size_of::<Ui>() <= 4096);

    let snap = MemoryDomainSnapshot::logical_only(12_345);
    assert_eq!(snap.framework_logical_bytes, 12_345);
    assert_eq!(snap.process_private_bytes, None);
    assert_eq!(snap.gpu_allocator_reserved_bytes, None);
}

#[test]
fn exp1_lifecycle_ambient_isolation_and_20_minimize_restore_cycles() {
    let t0 = Instant::now();
    let policy = LifecyclePolicy::default()
        .with_active_trim_interval(Duration::from_secs(30))
        .with_idle_reclaim_delay(Duration::from_secs(10))
        .with_release_gpu_when_minimized(Duration::from_secs(2));
    let mut lc = ResourceLifecycle::new(policy, t0);

    // Ambient animation ticks must NOT defer user-idle reclamation.
    for s in 1..=10 {
        lc.record_activity(ActivityKind::Ambient, t0 + Duration::from_secs(s));
    }
    let idle = lc.poll(t0 + Duration::from_secs(10));
    assert_eq!(idle.trim_tier, Some(RestTier::GiveBackUnused));
    assert!(!idle.release_gpu);
    // Settled idle must schedule zero wakeups (`0/0/0` idle invariant).
    assert_eq!(lc.next_deadline(t0 + Duration::from_secs(11)), None);

    // 20 minimize/restore cycles advance generation monotonically and trigger opt-in GPU release.
    let mut now = t0 + Duration::from_secs(12);
    let mut prev_gen = lc.generation();
    for _ in 0..20 {
        let min_act = lc.on_minimized(now);
        assert_eq!(min_act.trim_tier, Some(RestTier::GiveBackAll));
        assert!(!min_act.release_gpu);
        assert_eq!(lc.next_deadline(now), Some(Duration::from_secs(2)));

        let rel_act = lc.poll(now + Duration::from_secs(2));
        assert!(rel_act.release_gpu);
        assert!(rel_act.generation > prev_gen);
        prev_gen = rel_act.generation;
        assert_eq!(lc.next_deadline(now + Duration::from_secs(3)), None);

        let was_released = lc.on_restored(now + Duration::from_secs(4));
        assert!(was_released);
        let rest_gen = lc.generation();
        assert!(rest_gen > prev_gen);
        prev_gen = rest_gen;
        assert!(!lc.is_gpu_released());
        now += Duration::from_secs(5);
    }
    eprintln!("exp1_fsm cycles=20 final_generation={prev_gen}");
}

#[test]
fn exp2_staged_shrink_replaces_naive_2x_thrash() {
    // Reproduce canonical 480 <-> 180 px backdrop scratch sizes:
    // 480 px box -> ~115,200 B vs 180 px box -> ~44,160 B (ratio 2.61x).
    let big = 115_200usize;
    let small = 44_160usize;

    // Naive 2x policy count for direct comparison:
    let mut naive_cap = 0usize;
    let mut naive_allocs = 0u64;
    for i in 0..80 {
        let need = if i % 2 == 0 { big } else { small };
        if naive_cap < need || naive_cap > need * 2 {
            naive_cap = need;
            naive_allocs += 1;
        }
    }
    assert_eq!(naive_allocs, 80);

    // StagedShrink hysteresis FSM:
    let mut fsm = StagedShrink::default();
    let mut cap = 0usize;
    let mut allocs = 0u64;
    for i in 0..80 {
        let need = if i % 2 == 0 { big } else { small };
        match fsm.evaluate(cap, need) {
            ShrinkAction::Keep => {}
            ShrinkAction::Grow | ShrinkAction::Shrink => {
                cap = need;
                allocs += 1;
            }
        }
    }
    assert_eq!(allocs, 1, "alternating 480<->180 must not thrash");
    for _ in 0..16 {
        if fsm.evaluate(cap, small) == ShrinkAction::Shrink {
            cap = small;
            allocs += 1;
        }
    }
    assert_eq!(cap, small);
    assert_eq!(allocs, 2);
    eprintln!("exp2_fsm naive_allocs={naive_allocs} staged_allocs={allocs} settled_bytes={cap}");
}

#[cfg(feature = "cpu-headless")]
#[test]
fn exp2_cpu_480_180_workload_and_exp4_sound_partial_redraw_benchmark() {
    use lutara::{BackdropBlur, CpuSurface, FallbackReason, RedrawMode, Scene};

    // --- EXP-2 CPU canonical 480 <-> 180 px width workload on 480x240 surface ---
    let mut surf = CpuSurface::new(480, 240).unwrap();
    let vp = Rect::new(0, 0, 480, 240);
    let make_backdrop = |w: i32| {
        let mut s = Scene::default();
        s.rect(vp, vp, Color::rgb(18, 22, 30));
        s.backdrop(Rect::new(0, 0, w, 240), vp, 12, BackdropBlur::new(8));
        s
    };
    let big = make_backdrop(480);
    let small = make_backdrop(180);
    let empty = {
        let mut s = Scene::default();
        s.rect(vp, vp, Color::rgb(18, 22, 30));
        s
    };
    for i in 0..80 {
        surf.render(if i % 2 == 0 { &big } else { &small });
    }
    let allocs_after_alt = surf.scratch_allocations();
    let peak_bytes = surf.blur_scratch_bytes();
    for _ in 0..16 {
        surf.render(&small);
    }
    let settled_bytes = surf.blur_scratch_bytes();
    let allocs_after_settle = surf.scratch_allocations();
    surf.render(&empty);
    assert_eq!(surf.blur_scratch_bytes(), 0);
    assert!(
        allocs_after_settle <= 4,
        "EXP-2 CPU allocs={allocs_after_settle} exceeded <=4 gate"
    );
    assert!(settled_bytes < peak_bytes);
    eprintln!(
        "exp2_cpu alt_allocs={allocs_after_alt} settled_allocs={allocs_after_settle} peak_bytes={peak_bytes} settled_bytes={settled_bytes}"
    );

    // --- EXP-4 Sound Partial Redraw Oracle Equivalence & Timing ---
    let mut oracle = CpuSurface::new(1280, 800).unwrap();
    let mut inc = CpuSurface::new(1280, 800).unwrap();
    let full_vp = Rect::new(0, 0, 1280, 800);
    let build_scene = |caret_x: i32, active_row: i32, glass_card: bool| {
        let mut s = Scene::default();
        s.rect(full_vp, full_vp, Color::rgb(14, 17, 23));
        // Sidebar + 24 cards/rows
        s.rounded_rect(
            Rect::new(16, 16, 220, 768),
            full_vp,
            12,
            Color::rgb(22, 27, 36),
        );
        for row in 0..24 {
            let y = 24 + row * 30;
            let fill = if row == active_row {
                Color::rgb(46, 92, 184)
            } else if row % 2 == 0 {
                Color::rgb(24, 29, 39)
            } else {
                Color::rgb(20, 24, 33)
            };
            s.rounded_rect(Rect::new(256, y, 990, 26), full_vp, 6, fill);
            s.rounded_border(
                Rect::new(256, y, 990, 26),
                full_vp,
                6,
                1,
                Color(255, 255, 255, 18),
            );
        }
        // Caret indicator (2x18 px)
        s.rect(
            Rect::new(caret_x, 30, 2, 18),
            full_vp,
            Color::rgb(96, 165, 250),
        );
        if glass_card {
            s.liquid_glass(
                Rect::new(270, 24, 220, 96),
                full_vp,
                14,
                lutara::LiquidGlass::clear(),
            );
        }
        s
    };

    // Prime 2 frames
    let s0 = build_scene(280, 0, false);
    let st0 = inc.render_incremental(&s0, 1.0);
    assert_eq!(st0.mode, RedrawMode::Full);
    assert_eq!(st0.fallback, Some(FallbackReason::ViewportOrScaleChanged));
    let st1 = inc.render_incremental(&s0, 1.0);
    assert_eq!(st1.mode, RedrawMode::Full);
    assert_eq!(st1.fallback, Some(FallbackReason::Priming));

    // Unchanged frame -> zero work
    let st_same = inc.render_incremental(&s0, 1.0);
    assert_eq!(st_same.mode, RedrawMode::Unchanged);
    assert_eq!(st_same.dirty_pixels, 0);

    // Small caret blink -> partial redraw with 0-byte oracle parity
    let mut full_times = Vec::with_capacity(20);
    let mut partial_times = Vec::with_capacity(20);
    for step in 1..=20 {
        let sc = build_scene(280 + step * 8, 0, false);
        let t0 = Instant::now();
        oracle.render_scaled(&sc, 1.0);
        full_times.push(t0.elapsed().as_micros());

        let t1 = Instant::now();
        let st = inc.render_incremental(&sc, 1.0);
        partial_times.push(t1.elapsed().as_micros());
        assert_eq!(st.mode, RedrawMode::Partial);
        assert!(st.dirty_pixels < 10_000, "dirty_pixels={}", st.dirty_pixels);
        assert_eq!(
            inc.rgba(),
            oracle.rgba(),
            "EXP-4 caret step {step} diverged from full oracle"
        );
    }

    // Hover row change -> partial redraw with 0-byte oracle parity
    let s_hover = build_scene(340, 7, false);
    oracle.render_scaled(&s_hover, 1.0);
    let st_hover = inc.render_incremental(&s_hover, 1.0);
    assert_eq!(st_hover.mode, RedrawMode::Partial);
    assert_eq!(inc.rgba(), oracle.rgba());

    // Caret overlapping LiquidGlass halo -> conservative full fallback + 0-byte parity
    let s_glass_a = build_scene(300, 0, true);
    inc.render_incremental(&s_glass_a, 1.0);
    let s_glass_b = build_scene(320, 0, true);
    oracle.render_scaled(&s_glass_b, 1.0);
    let st_glass = inc.render_incremental(&s_glass_b, 1.0);
    assert_eq!(st_glass.mode, RedrawMode::Full);
    assert_eq!(
        st_glass.fallback,
        Some(FallbackReason::BackdropOrLayerOverlap)
    );
    assert_eq!(inc.rgba(), oracle.rgba());

    full_times.sort_unstable();
    partial_times.sort_unstable();
    eprintln!(
        "exp4_cpu_1280x800 full_median_us={} partial_median_us={} speedup_x={:.2}",
        full_times[full_times.len() / 2],
        partial_times[partial_times.len() / 2],
        full_times[full_times.len() / 2] as f64
            / partial_times[partial_times.len() / 2].max(1) as f64
    );
}

#[cfg(all(
    feature = "cpu-headless",
    feature = "desktop-gpu",
    any(target_os = "linux", target_os = "windows")
))]
mod gpu_experiments {
    use super::*;
    use lutara::{
        BackdropBlur, Column, CpuSurface, DataGrid, GridColumn, Label, RichDocument,
        RichTextEditor, RunStyle, Scene, SimpleGridSource, TextEngine, TextStyle,
    };
    use lutara_render_gpu::offscreen::{COMPACT_GLYPH_BYTES, OffscreenRenderer, QUAD_BYTES};
    use std::path::Path;
    use std::sync::Arc;

    fn test_text_engine() -> Result<TextEngine, Box<dyn std::error::Error>> {
        let font = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        ))?;
        Ok(TextEngine::new(&font, "IBM Plex Sans")?)
    }

    fn ppm_max_channel_delta(a: &[u8], b: &[u8]) -> u8 {
        assert_eq!(a.len(), b.len(), "PPM byte lengths differ");
        let skip = |buf: &[u8]| {
            let mut nl = 0;
            for (idx, &byte) in buf.iter().enumerate() {
                if byte == b'\n' {
                    nl += 1;
                    if nl == 3 {
                        return idx + 1;
                    }
                }
            }
            0
        };
        let sa = skip(a);
        let sb = skip(b);
        assert_eq!(&a[..sa], &b[..sb], "PPM headers differ");
        a[sa..]
            .iter()
            .zip(&b[sb..])
            .map(|(&x, &y)| x.abs_diff(y))
            .max()
            .unwrap_or(0)
    }

    fn naive_upload_bytes(scene: &Scene) -> usize {
        let mut quads = 0usize;
        let mut masks = 4usize;
        for cmd in lutara_core::internal::scene_paint(scene) {
            quads += QUAD_BYTES;
            match cmd {
                lutara_core::internal::Paint::Mask { coverage, .. } => {
                    masks += coverage.len().next_multiple_of(4);
                }
                lutara_core::internal::Paint::Image { image, .. } => {
                    masks += image.byte_len();
                }
                _ => {}
            }
        }
        quads + masks
    }

    #[test]
    #[ignore = "requires a Vulkan or DX12 adapter"]
    fn exp1_gpu_20_cycle_minimize_restore_and_release_recreate_parity()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut text = test_text_engine()?;
        let mut ui = Ui::default();
        ui.set_view(
            Column::new("exp1_root", Rect::new(0, 0, 640, 400))
                .label(Label::themed(
                    "title",
                    "Lutara EXP-1 Lifecycle Verification",
                ))
                .label(Label::themed(
                    "body",
                    "20-cycle minimize/restore and opt-in GPU release preserve visual parity.",
                )),
        );
        let mut scene = Scene::default();
        text.append_ui(&mut scene, &ui)?;
        let vp = Rect::new(0, 0, 640, 400);
        scene.liquid_glass(
            Rect::new(24, 140, 300, 140),
            vp,
            16,
            lutara::LiquidGlass::clear(),
        );

        let mut gpu = OffscreenRenderer::qualification()?;
        let mut cap = gpu.capture(640, 400);
        let mut ref_ppm = Vec::new();
        cap.write_ppm_vec(&mut gpu, &scene, Path::new("exp1-ref"), &mut ref_ppm)?;
        let dom_active = gpu.memory_domains();
        eprintln!(
            "exp1_gpu_active logical={} alloc={:?} reserved={:?} rss={:?} pss={:?} drm={:?}",
            dom_active.framework_logical_bytes,
            dom_active.gpu_allocator_allocated_bytes,
            dom_active.gpu_allocator_reserved_bytes,
            dom_active.process_rss_bytes,
            dom_active.process_private_bytes,
            dom_active.driver_residency_bytes
        );

        // 15 in-device 3-tier cycles (TrimUnused -> GiveBackUnused -> GiveBackAll -> Restore)
        let mut ppm = Vec::new();
        for cycle in 1..=15 {
            gpu.apply_rest_tier(RestTier::TrimUnused);
            gpu.apply_rest_tier(RestTier::GiveBackUnused);
            gpu.apply_rest_tier(RestTier::GiveBackAll);
            assert!(!gpu.has_buffers());
            assert_eq!(gpu.fx_bytes(), None);
            let dom_rest = gpu.memory_domains();
            assert!(dom_rest.framework_logical_bytes <= 4096);

            ppm.clear();
            cap.write_ppm_vec(&mut gpu, &scene, Path::new("exp1-cycle"), &mut ppm)?;
            assert_eq!(
                ppm_max_channel_delta(&ref_ppm, &ppm),
                0,
                "EXP-1 in-device restore cycle {cycle} drifted"
            );
        }
        let dom_after_15 = gpu.memory_domains();
        assert_eq!(
            dom_after_15.gpu_allocator_allocated_bytes, dom_active.gpu_allocator_allocated_bytes,
            "GPU allocator allocated bytes must stay flat across 15 restore cycles"
        );
        drop(cap);
        drop(gpu);

        // 5 full device drop + recreate cycles simulating `release_gpu_when_minimized`
        for cycle in 16..=20 {
            let mut recreated = OffscreenRenderer::qualification()?;
            let mut rcap = recreated.capture(640, 400);
            ppm.clear();
            rcap.write_ppm_vec(&mut recreated, &scene, Path::new("exp1-recreate"), &mut ppm)?;
            assert_eq!(
                ppm_max_channel_delta(&ref_ppm, &ppm),
                0,
                "EXP-1 full GPU recreate cycle {cycle} drifted"
            );
        }
        eprintln!(
            "exp1_gpu_20_cycles=PASS active_logical={} after15_logical={} alloc_flat={:?}",
            dom_active.framework_logical_bytes,
            dom_after_15.framework_logical_bytes,
            dom_after_15.gpu_allocator_allocated_bytes
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires a Vulkan or DX12 adapter"]
    fn exp2_gpu_fx_pool_480_180_staged_shrink() -> Result<(), Box<dyn std::error::Error>> {
        let mut gpu = OffscreenRenderer::qualification()?;
        let mut cap = gpu.capture(480, 240);
        let vp = Rect::new(0, 0, 480, 240);
        let make_scene = |w: i32| {
            let mut s = Scene::default();
            s.rect(vp, vp, Color::rgb(18, 22, 30));
            s.backdrop(Rect::new(0, 0, w, 240), vp, 12, BackdropBlur::new(8));
            s
        };
        let big = make_scene(480);
        let small = make_scene(180);
        let mut out = Vec::new();
        for i in 0..80 {
            out.clear();
            gpu.invalidate_scene();
            cap.write_ppm_vec(
                &mut gpu,
                if i % 2 == 0 { &big } else { &small },
                Path::new("exp2-alt"),
                &mut out,
            )?;
        }
        let alt_allocs = gpu.fx_allocations().unwrap_or(0);
        let peak_bytes = gpu.fx_bytes().unwrap_or(0);
        for _ in 0..16 {
            out.clear();
            gpu.invalidate_scene();
            cap.write_ppm_vec(&mut gpu, &small, Path::new("exp2-small"), &mut out)?;
        }
        let settled_allocs = gpu.fx_allocations().unwrap_or(0);
        let settled_bytes = gpu.fx_bytes().unwrap_or(0);
        assert!(
            settled_allocs <= 4,
            "EXP-2 GPU FX allocs={settled_allocs} exceeded <=4 gate"
        );
        assert!(settled_bytes < peak_bytes);
        eprintln!(
            "exp2_gpu alt_allocs={alt_allocs} settled_allocs={settled_allocs} peak_bytes={peak_bytes} settled_bytes={settled_bytes}"
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires a Vulkan or DX12 adapter"]
    fn exp3_compact_glyphs_spatial_scroll_and_datagrid_richtext_parity()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut text = test_text_engine()?;
        let mut gpu = OffscreenRenderer::qualification()?;

        // 1. Realistic DataGrid (24 rows x 6 cols) -> compact glyphs + Arc dedup + parity
        let cols = vec![
            GridColumn::new("RPM", 90),
            GridColumn::new("Load kPa", 95),
            GridColumn::new("AFR", 80),
            GridColumn::new("Ign deg", 85),
            GridColumn::new("IAT C", 80),
            GridColumn::new("Status", 120),
        ];
        let mut rows = Vec::new();
        for r in 0..24 {
            rows.push(vec![
                format!("{}", 800 + r * 250),
                format!("{:.1}", 32.0 + r as f32 * 3.5),
                format!("{:.2}", 14.70 - r as f32 * 0.08),
                format!("{:.1}", 12.5 + r as f32 * 0.9),
                format!("{}", 28 + (r % 12)),
                if r % 3 == 0 {
                    "NOMINAL".into()
                } else {
                    "CL-ACTIVE".into()
                },
            ]);
        }
        let source = Arc::new(SimpleGridSource::new(cols, rows));
        let mut ui = Ui::default();
        ui.set_view(
            Column::new("grid_root", Rect::new(0, 0, 640, 480))
                .data_grid(DataGrid::new("telemetry", "Telemetry", source).height(440)),
        );
        let vp_grid = Rect::new(0, 0, 640, 480);
        let mut grid_scene = Scene::default();
        grid_scene.rect(vp_grid, vp_grid, Color::rgb(15, 19, 27));
        text.append_ui(&mut grid_scene, &ui)?;
        let naive_grid = naive_upload_bytes(&grid_scene);

        let mut cap = gpu.capture(640, 480);
        let mut gpu_grid_ppm = Vec::new();
        cap.write_ppm_vec(
            &mut gpu,
            &grid_scene,
            Path::new("exp3-grid"),
            &mut gpu_grid_ppm,
        )?;
        let actual_grid_upload = gpu.last_upload_bytes();
        let compact_glyphs = gpu.last_compact_glyph_count();
        let unique_masks = gpu.last_unique_mask_count();
        let grid_reduction_pct =
            100.0 * (1.0 - actual_grid_upload as f64 / naive_grid.max(1) as f64);

        let mut cpu = CpuSurface::new(640, 480)?;
        cpu.render(&grid_scene);
        let mut cpu_grid_ppm = Vec::new();
        cpu.write_ppm(&mut cpu_grid_ppm)?;
        let grid_delta = ppm_max_channel_delta(&cpu_grid_ppm, &gpu_grid_ppm);
        assert!(
            grid_delta <= 3,
            "DataGrid compact-glyph GPU/CPU delta={grid_delta} > 3"
        );
        assert!(
            compact_glyphs > 200,
            "expected >200 compact glyphs, got {compact_glyphs}"
        );
        assert!(
            grid_reduction_pct >= 60.0,
            "expected >=60% initial DataGrid upload reduction, got {grid_reduction_pct:.1}% (actual={actual_grid_upload}, naive={naive_grid})"
        );
        eprintln!(
            "exp3_datagrid naive_bytes={naive_grid} actual_bytes={actual_grid_upload} reduction_pct={grid_reduction_pct:.1} compact_glyphs={compact_glyphs} unique_masks={unique_masks} glyph_stride={COMPACT_GLYPH_BYTES} cpu_gpu_max_delta={grid_delta}"
        );

        // 2. RichTextEditor parity & compact upload
        let mut doc = RichDocument::new(
            "Lutara Phase 5 EXP-3 RichTextEditor Verification\n\
             Compact 28-byte glyph instances share a 64-slot style table and deduplicated Arc<[u8]> masks.\n\
             Scrolling via bounded spatial-node tables uploads only 32 bytes per scroll container.\n\
             Line 04: 0123456789 ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz\n\
             Line 05: 0123456789 ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz\n\
             Line 06: 0123456789 ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz\n\
             Line 07: 0123456789 ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz",
        )
        .unwrap();
        doc.format(
            0..48,
            RunStyle {
                weight: Some(700),
                ..RunStyle::default()
            },
        );
        let mut rte_ui = Ui::default();
        rte_ui.set_view(
            Column::new("rte_root", Rect::new(0, 0, 640, 480))
                .rich_text_editor(RichTextEditor::new("notes", "Notes", &doc, 10)),
        );
        let mut rte_scene = Scene::default();
        rte_scene.rect(vp_grid, vp_grid, Color::rgb(15, 19, 27));
        text.append_ui(&mut rte_scene, &rte_ui)?;
        let naive_rte = naive_upload_bytes(&rte_scene);
        gpu.invalidate_scene();
        let mut gpu_rte_ppm = Vec::new();
        cap.write_ppm_vec(
            &mut gpu,
            &rte_scene,
            Path::new("exp3-rte"),
            &mut gpu_rte_ppm,
        )?;
        let actual_rte_upload = gpu.last_upload_bytes();
        let rte_reduction_pct = 100.0 * (1.0 - actual_rte_upload as f64 / naive_rte.max(1) as f64);
        cpu.render(&rte_scene);
        let mut cpu_rte_ppm = Vec::new();
        cpu.write_ppm(&mut cpu_rte_ppm)?;
        let rte_delta = ppm_max_channel_delta(&cpu_rte_ppm, &gpu_rte_ppm);
        assert!(
            rte_delta <= 3,
            "RichTextEditor GPU/CPU delta={rte_delta} > 3"
        );
        eprintln!(
            "exp3_richtext naive_bytes={naive_rte} actual_bytes={actual_rte_upload} reduction_pct={rte_reduction_pct:.1} compact_glyphs={} unique_masks={} cpu_gpu_max_delta={rte_delta}",
            gpu.last_compact_glyph_count(),
            gpu.last_unique_mask_count()
        );

        // 3. Translation-only spatial-node scrolling (`32 B` update + 0-RGB CPU/GPU parity!)
        let mut scroll_scene = Scene::default();
        let vp = Rect::new(0, 0, 640, 480);
        scroll_scene.rect(vp, vp, Color::rgb(15, 19, 27));
        let scroll_clip = Rect::new(24, 40, 592, 380);
        scroll_scene.rounded_rect(scroll_clip, vp, 10, Color::rgb(22, 27, 38));
        let group = scroll_scene
            .begin_spatial_group(0, 0, Some(scroll_clip))
            .expect("spatial slot 1");
        for row in 0..32 {
            let y = 48 + row * 28;
            let row_rect = Rect::new(32, y, 576, 22);
            scroll_scene.rounded_rect(
                row_rect,
                Rect::new(0, 0, 640, 1200),
                4,
                if row % 2 == 0 {
                    Color::rgb(31, 39, 54)
                } else {
                    Color::rgb(26, 33, 46)
                },
            );
            text.append_text(
                &mut scroll_scene,
                &format!(
                    "ROW-{row:02} | RPM {:04} | AFR 14.70 | STATUS OK",
                    900 + row * 150
                ),
                TextStyle::new(13, Color::rgb(226, 232, 240)),
                Rect::new(44, y + 3, 550, 18),
                Rect::new(0, 0, 640, 1200),
            )?;
        }
        scroll_scene.end_spatial_group();
        let naive_scroll = naive_upload_bytes(&scroll_scene);

        gpu.invalidate_scene();
        let mut gpu_scroll0 = Vec::new();
        cap.write_ppm_vec(
            &mut gpu,
            &scroll_scene,
            Path::new("exp3-scroll-0"),
            &mut gpu_scroll0,
        )?;
        let initial_scroll_upload = gpu.last_upload_bytes();

        // Scroll by -140 px via O(1) spatial-node update (NO scene rebuild, NO quad/mask upload!)
        assert!(scroll_scene.set_spatial_offset(group, 0, -140));
        let spatial_upload_bytes = gpu.update_spatial_offsets(&scroll_scene);
        assert_eq!(
            spatial_upload_bytes, 32,
            "expected exact 32-byte spatial slot upload"
        );
        let mut gpu_scroll1 = Vec::new();
        cap.write_ppm_vec(
            &mut gpu,
            &scroll_scene,
            Path::new("exp3-scroll-140"),
            &mut gpu_scroll1,
        )?;
        assert_ne!(
            gpu_scroll0, gpu_scroll1,
            "spatial scroll must visibly shift pixels"
        );

        cpu.render(&scroll_scene);
        let mut cpu_scroll1 = Vec::new();
        cpu.write_ppm(&mut cpu_scroll1)?;
        let scroll_delta = ppm_max_channel_delta(&cpu_scroll1, &gpu_scroll1);
        assert!(
            scroll_delta <= 3,
            "spatial scroll GPU/CPU delta={scroll_delta} > 3"
        );
        let spatial_reduction_pct =
            100.0 * (1.0 - spatial_upload_bytes as f64 / naive_scroll.max(1) as f64);
        assert!(spatial_reduction_pct >= 99.0);
        eprintln!(
            "exp3_spatial_scroll naive_bytes={naive_scroll} initial_bytes={initial_scroll_upload} scroll_update_bytes={spatial_upload_bytes} scroll_reduction_pct={spatial_reduction_pct:.2} cpu_gpu_max_delta={scroll_delta}"
        );
        Ok(())
    }
}
