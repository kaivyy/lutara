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

#[test]
fn exp1_lifecycle_stress_25_cycles_rapid_bursts_multi_window_and_reduced_motion() {
    let t0 = Instant::now();
    let policy = LifecyclePolicy::default()
        .with_active_trim_interval(Duration::from_secs(30))
        .with_idle_reclaim_delay(Duration::from_secs(10))
        .with_release_gpu_when_minimized(Duration::from_secs(2));
    let mut lc_a = ResourceLifecycle::new(policy, t0);
    let mut lc_b = ResourceLifecycle::new(policy, t0);

    // Rapid minimize/restore bursts before the release delay elapses must NOT tear down GPU.
    let mut now = t0;
    let gen_before_burst = lc_a.generation();
    for step in 0..8 {
        let min_act = lc_a.on_minimized(now);
        assert_eq!(min_act.trim_tier, Some(RestTier::GiveBackAll));
        assert!(!min_act.release_gpu);
        let early_poll = lc_a.poll(now + Duration::from_millis(250));
        assert!(!early_poll.release_gpu);
        let was_released = lc_a.on_restored(now + Duration::from_millis(400));
        assert!(!was_released);
        // Window B stays actively used concurrently without cross-contamination.
        lc_b.record_activity(ActivityKind::UserInput, now + Duration::from_millis(100));
        assert!(!lc_b.is_minimized());
        now += Duration::from_secs(1) + Duration::from_millis(step * 10);
    }
    // Each quick restore advances 1 cache generation cleanly without triggering GPU release (which takes +2).
    assert_eq!(lc_a.generation(), gen_before_burst + 8);

    // 25 full minimize -> release -> restore cycles with ambient isolation between cycles.
    let mut prev_gen = lc_a.generation();
    for cycle in 1..=25 {
        lc_a.record_activity(ActivityKind::Ambient, now + Duration::from_millis(100));
        let _ = lc_a.on_minimized(now);
        let rel = lc_a.poll(now + Duration::from_secs(3));
        assert!(rel.release_gpu, "cycle {cycle} expected opt-in GPU release");
        assert!(rel.generation > prev_gen);
        prev_gen = rel.generation;
        assert_eq!(lc_a.next_deadline(now + Duration::from_secs(4)), None);
        assert!(lc_a.on_restored(now + Duration::from_secs(5)));
        let rest_gen = lc_a.generation();
        assert!(rest_gen > prev_gen);
        prev_gen = rest_gen;
        now += Duration::from_secs(6);
    }
    // Window B remained untouched while Window A cycled 25 times.
    assert!(!lc_b.is_gpu_released());
    assert_eq!(lc_b.generation(), gen_before_burst);

    // Reduced-motion switches collapse pending transition frames immediately.
    let mut ui = Ui::default();
    let toggle_view = |on: bool| {
        lutara::Column::new("rm_root", Rect::new(0, 0, 300, 120))
            .switch(lutara::Switch::new("sw", "Live FX", on))
            .slider(lutara::Slider::new(
                "sl",
                "Strength",
                if on { 85 } else { 15 },
                0..=100,
                5,
            ))
    };
    ui.set_transitions(true);
    ui.set_view(toggle_view(false));
    ui.set_view(toggle_view(true));
    assert!(ui.next_frame().is_some());
    ui.set_reduced_motion(true);
    ui.set_view(toggle_view(false));
    assert_eq!(ui.next_frame(), None);
    eprintln!("exp1_stress cycles=25 rapid_bursts=8 reduced_motion=idle final_gen={prev_gen}");
}

#[cfg(feature = "cpu-headless")]
#[test]
fn exp2_staged_shrink_slow_step_hysteresis_multi_surface_and_budget() {
    use lutara::{BackdropBlur, CpuSurface, Scene};

    // 1. Gradual shrink hysteresis keeps allocation churn <= 4.
    let mut fsm = StagedShrink::default();
    let mut cap = 200_000usize;
    let mut changes = 0u64;
    for target in [180_000usize, 140_000, 110_000] {
        for _ in 0..8 {
            if fsm.evaluate(cap, target) == ShrinkAction::Shrink {
                cap = target;
                changes += 1;
            }
        }
    }
    assert!(changes <= 4, "slow step-down changes={changes} > 4");
    for _ in 0..8 {
        if fsm.evaluate(cap, 40_000) == ShrinkAction::Shrink {
            cap = 40_000;
            changes += 1;
        }
    }
    assert_eq!(cap, 40_000);
    assert!(changes <= 4, "post-settle changes={changes} > 4");

    // 2. Two independent CpuSurfaces remain isolated; oversized surface fails cleanly.
    assert!(CpuSurface::new(65_536, 65_536).is_err());
    let mut surf_a = CpuSurface::new(480, 240).unwrap();
    let mut surf_b = CpuSurface::new(480, 240).unwrap();
    let vp = Rect::new(0, 0, 480, 240);
    let make_scene = |w: i32| {
        let mut s = Scene::default();
        s.rect(vp, vp, Color::rgb(12, 16, 24));
        if w > 0 {
            s.backdrop(Rect::new(0, 0, w, 240), vp, 10, BackdropBlur::new(8));
        }
        s
    };
    let big = make_scene(480);
    let small = make_scene(180);
    let empty = make_scene(0);

    for i in 0..40 {
        surf_a.render(if i % 2 == 0 { &big } else { &small });
    }
    surf_b.render(&small);
    let b_bytes = surf_b.blur_scratch_bytes();
    assert!(b_bytes > 0 && b_bytes < surf_a.blur_scratch_bytes());
    surf_a.render(&empty);
    assert_eq!(surf_a.blur_scratch_bytes(), 0);
    assert_eq!(surf_b.blur_scratch_bytes(), b_bytes);
    eprintln!("exp2_stress slow_changes={changes} surf_b_isolated_bytes={b_bytes}");
}

#[cfg(all(feature = "cpu-headless", feature = "visualization"))]
#[test]
fn exp3_cpu_100k_datagrid_virtualized_and_multilingual_glyph_masks()
-> Result<(), Box<dyn std::error::Error>> {
    use lutara::{
        CellContent, Column, CpuSurface, DataGrid, DataGridSource, GridColumn, Label, Scene,
        TextEngine, TextStyle,
    };
    use std::sync::Arc;

    struct Virtual100kGrid;
    impl DataGridSource for Virtual100kGrid {
        fn row_count(&self) -> usize {
            100_000
        }
        fn col_count(&self) -> usize {
            128
        }
        fn column(&self, col: usize) -> GridColumn {
            GridColumn::new(format!("C{col:03}"), 84)
        }
        fn cell(&self, row: usize, col: usize, out: &mut CellContent<'_>) {
            out.set_fmt(format_args!("R{row:05}:{col:02}"));
        }
    }

    let ibm = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    ))?;
    let arabic = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/research/fixtures/arabic-font/NotoSansArabic-vf.ttf"
    ))?;
    let mut text = TextEngine::with_fallbacks(&ibm, "IBM Plex Sans", &[&arabic])?;

    let vp = Rect::new(0, 0, 960, 480);
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("exp3_100k_root", vp)
            .label(Label::themed(
                "multi",
                "Lutara 2026 — مرحبا بالعالم — 100k × 128 Virtual Grid",
            ))
            .data_grid(
                DataGrid::new("grid100k", "100k Telemetry", Arc::new(Virtual100kGrid)).height(400),
            ),
    );

    let mut scene = Scene::default();
    scene.rect(vp, vp, Color::rgb(14, 18, 26));
    text.append_ui(&mut scene, &ui)?;
    text.append_text(
        &mut scene,
        "نظام العرض السريع • café • Ω • 128 cols",
        TextStyle::new(14, Color::rgb(230, 236, 245)),
        Rect::new(16, 446, 920, 24),
        vp,
    )?;

    let paint_cmds = lutara_core::internal::scene_paint(&scene).len();
    assert!(
        paint_cmds > 10 && paint_cmds < 4_000,
        "virtualized 100k x 128 grid must emit bounded paint commands, got {paint_cmds}"
    );
    let (mask_entries, mask_bytes, _, _) = text.mask_stats();
    assert!(mask_entries > 0 && mask_entries <= 512);
    assert!(mask_bytes <= 256 * 1024);

    let mut cpu = CpuSurface::new(960, 480)?;
    cpu.render_incremental(&scene, 1.0);
    let mut oracle = CpuSurface::new(960, 480)?;
    oracle.render_scaled(&scene, 1.0);
    assert_eq!(cpu.rgba(), oracle.rgba());
    eprintln!(
        "exp3_cpu_100k grid_cells=12800000 paint_cmds={paint_cmds} mask_entries={mask_entries} mask_bytes={mask_bytes}"
    );
    Ok(())
}

#[cfg(feature = "cpu-headless")]
#[test]
fn exp4_sound_partial_redraw_all_17_hazard_classes_oracle_parity() {
    use lutara::{
        BackdropBlur, CpuSurface, FallbackReason, FlutedGlass, Glow, LiquidGlass, MultiGradient,
        RedrawMode, RgbaImage, Scene,
    };
    use std::sync::Arc;

    let mut inc = CpuSurface::new(320, 240).unwrap();
    let mut oracle = CpuSurface::new(320, 240).unwrap();
    let full = Rect::new(0, 0, 320, 240);

    let assert_oracle =
        |name: &str, inc: &mut CpuSurface, oracle: &mut CpuSurface, scene: &Scene, scale: f32| {
            let stats = inc.render_incremental(scene, scale);
            oracle.render_scaled(scene, scale);
            assert_eq!(
                inc.rgba(),
                oracle.rgba(),
                "EXP-4 hazard class `{name}` diverged from oracle"
            );
            stats
        };

    let base_scene = |caret_x: i32,
                      caret_color: Color,
                      alpha_tile: Color,
                      nested_clip_w: i32,
                      shadow_soft: u8,
                      glow_strength: f32| {
        let mut s = Scene::default();
        s.rect(full, full, Color::rgb(16, 20, 28));
        s.rounded_rect(Rect::new(12, 12, 120, 48), full, 8, Color::rgb(28, 36, 52));
        s.rounded_border(
            Rect::new(12, 12, 120, 48),
            full,
            8,
            1,
            Color(255, 255, 255, 90),
        );
        s.shadow(
            Rect::new(150, 16, 60, 36),
            full,
            6,
            shadow_soft,
            Color(0, 0, 0, 160),
        );
        s.multi_gradient(
            Rect::new(16, 72, 110, 36),
            full,
            6,
            MultiGradient::new(
                lutara::Ramp::Horizontal,
                &[
                    (0, Color::rgb(37, 99, 235)),
                    (100, Color::rgb(14, 165, 233)),
                ],
            )
            .unwrap(),
        );
        let clip_rect = Rect::new(16, 120, nested_clip_w, 40);
        s.rect(Rect::new(16, 120, 120, 40), clip_rect, alpha_tile);
        s.accent(
            Rect::new(220, 16, 80, 44),
            full,
            8,
            Glow::soft()
                .color(Color::rgb(56, 189, 248))
                .intensity(glow_strength),
        );
        s.rect(Rect::new(caret_x, 18, 4, 20), full, caret_color);
        s
    };

    // 1. Viewport/scale cold & 2. Priming -> Unchanged
    let s_init = base_scene(24, Color::WHITE, Color(200, 80, 80, 128), 64, 8, 0.5);
    assert_eq!(
        assert_oracle("01_viewport_cold", &mut inc, &mut oracle, &s_init, 1.0).fallback,
        Some(FallbackReason::ViewportOrScaleChanged)
    );
    assert_eq!(
        assert_oracle("02_priming", &mut inc, &mut oracle, &s_init, 1.0).fallback,
        Some(FallbackReason::Priming)
    );
    assert_eq!(
        assert_oracle("03_unchanged", &mut inc, &mut oracle, &s_init, 1.0).mode,
        RedrawMode::Unchanged
    );

    // 3..8. Rect, rounded/border, shadow, translucent overlap, nested clip, Accent/Glow
    assert_eq!(
        assert_oracle(
            "04_rect_move",
            &mut inc,
            &mut oracle,
            &base_scene(40, Color::WHITE, Color(200, 80, 80, 128), 64, 8, 0.5),
            1.0
        )
        .mode,
        RedrawMode::Partial
    );
    assert_oracle(
        "05_paint_color_change",
        &mut inc,
        &mut oracle,
        &base_scene(40, Color::CYAN, Color(200, 80, 80, 128), 64, 8, 0.5),
        1.0,
    );
    assert_oracle(
        "06_translucent_overlap",
        &mut inc,
        &mut oracle,
        &base_scene(40, Color::CYAN, Color(40, 220, 140, 128), 64, 8, 0.5),
        1.0,
    );
    assert_oracle(
        "07_nested_clip",
        &mut inc,
        &mut oracle,
        &base_scene(40, Color::CYAN, Color(40, 220, 140, 128), 32, 8, 0.5),
        1.0,
    );
    assert_oracle(
        "08_shadow_halo",
        &mut inc,
        &mut oracle,
        &base_scene(40, Color::CYAN, Color(40, 220, 140, 128), 32, 16, 0.5),
        1.0,
    );
    assert_oracle(
        "09_accent_glow",
        &mut inc,
        &mut oracle,
        &base_scene(40, Color::CYAN, Color(40, 220, 140, 128), 32, 16, 1.0),
        1.0,
    );

    // 10..12. Command::Image ABA swap, Command::Mask ABA swap, Command::ScaledMask HiDPI swap
    let make_blob_scene = |px_val: u8, mask_val: u8, scaled_val: u8| {
        let mut s = base_scene(40, Color::CYAN, Color(40, 220, 140, 128), 32, 16, 1.0);
        let img = RgbaImage::new(16, 16, &[px_val, 80, 190, 255].repeat(256)).unwrap();
        s.image(16, 180, Rect::new(16, 180, 16, 16), &img).unwrap();
        lutara_core::internal::scene_mask(
            &mut s,
            Rect::new(48, 180, 16, 16),
            full,
            Color::AMBER,
            Arc::from(vec![mask_val; 256]),
        );
        lutara_core::internal::scene_scaled_mask(
            &mut s,
            Rect::new(80, 180, 16, 16),
            full,
            1.5,
            Color::EMERALD,
            Arc::from(vec![scaled_val; 256]),
        );
        s
    };
    for _ in 0..3 {
        let sc = make_blob_scene(210, 180, 140);
        assert_oracle("10_prime_blobs", &mut inc, &mut oracle, &sc, 1.0);
    }
    let sc_swapped = make_blob_scene(30, 55, 220);
    assert_eq!(
        assert_oracle(
            "11_aba_image_and_masks",
            &mut inc,
            &mut oracle,
            &sc_swapped,
            1.0
        )
        .mode,
        RedrawMode::Partial
    );

    // 13..15. BackdropBlur, LiquidGlass, FlutedGlass + Foreground Blur LayerBegin/LayerEnd
    let make_fx_scene = |kind: u8, bar_x: i32| {
        let mut s = Scene::default();
        s.rect(full, full, Color::rgb(18, 22, 30));
        s.rect(Rect::new(bar_x, 20, 48, 48), full, Color::ROSE);
        match kind {
            0 => s.backdrop(Rect::new(0, 0, 140, 120), full, 8, BackdropBlur::new(8)),
            1 => s.liquid_glass(Rect::new(0, 0, 140, 120), full, 8, LiquidGlass::clear()),
            2 => s.fluted_glass(Rect::new(0, 0, 140, 120), full, 8, FlutedGlass::reeded()),
            _ => {
                if s.begin_foreground_blur(Rect::new(0, 0, 140, 120), full, 8, 8) {
                    s.rect(Rect::new(10, 10, 80, 60), full, Color::BLUE);
                    s.end_foreground_blur();
                }
            }
        }
        s
    };
    for (idx, label) in [
        (0, "12_backdrop_blur"),
        (1, "13_liquid_glass"),
        (2, "14_fluted_glass"),
        (3, "15_foreground_blur_layer"),
    ] {
        let sa = make_fx_scene(idx, 16);
        let sb = make_fx_scene(idx, 36);
        assert_oracle(label, &mut inc, &mut oracle, &sa, 1.0);
        assert_oracle(label, &mut inc, &mut oracle, &sa, 1.0);
        let st = assert_oracle(label, &mut inc, &mut oracle, &sb, 1.0);
        assert_eq!(st.fallback, Some(FallbackReason::BackdropOrLayerOverlap));
    }

    // 16. SpatialGroup shift + HiDPI scale + AreaThreshold > 45%
    let mut sp_a = Scene::default();
    sp_a.rect(full, full, Color::rgb(12, 14, 18));
    let sg = sp_a.begin_spatial_group(0, 0, Some(full)).unwrap();
    sp_a.rect(Rect::new(20, 20, 30, 30), full, Color::GREEN);
    sp_a.end_spatial_group();
    assert_oracle("16_spatial_prime1", &mut inc, &mut oracle, &sp_a, 1.0);
    assert_oracle("16_spatial_prime2", &mut inc, &mut oracle, &sp_a, 1.0);
    assert!(sp_a.set_spatial_offset(sg, 24, 12));
    assert_eq!(
        assert_oracle("16_spatial_changed", &mut inc, &mut oracle, &sp_a, 1.0).fallback,
        Some(FallbackReason::SpatialGroupChanged)
    );
    assert_eq!(
        assert_oracle("17a_scale_changed", &mut inc, &mut oracle, &sp_a, 1.5).fallback,
        Some(FallbackReason::ViewportOrScaleChanged)
    );
    assert_oracle("17b_scale_prime", &mut inc, &mut oracle, &sp_a, 1.5);
    let mut big_a = Scene::default();
    big_a.rect(full, full, Color::rgb(10, 20, 30));
    assert_oracle("17c_area_prime1", &mut inc, &mut oracle, &big_a, 1.5);
    assert_oracle("17c_area_prime2", &mut inc, &mut oracle, &big_a, 1.5);
    let mut big_dirty = Scene::default();
    big_dirty.rect(full, full, Color::rgb(250, 240, 230));
    assert_eq!(
        assert_oracle("17c_area_threshold", &mut inc, &mut oracle, &big_dirty, 1.5).fallback,
        Some(FallbackReason::AreaThreshold)
    );
    eprintln!("exp4_17_hazard_classes=PASS (0-byte divergence across all 17 classes)");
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

    #[test]
    #[ignore = "requires a Vulkan or DX12 adapter"]
    fn exp1_gpu_stress_25_cycles_multi_window_and_resize_recovery()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut text = test_text_engine()?;
        let mut ui = Ui::default();
        ui.set_view(
            Column::new("exp1_stress_root", Rect::new(0, 0, 640, 400))
                .label(Label::themed("h", "EXP-1 Stress & Multi-Adapter Parity"))
                .label(Label::themed(
                    "b",
                    "25 cycles, resize transitions, and multi-renderer independence.",
                )),
        );
        let mut scene = Scene::default();
        text.append_ui(&mut scene, &ui)?;
        scene.liquid_glass(
            Rect::new(20, 120, 280, 120),
            Rect::new(0, 0, 640, 400),
            12,
            lutara::LiquidGlass::clear(),
        );

        let mut gpu_a = OffscreenRenderer::qualification()?;
        let mut gpu_b = OffscreenRenderer::qualification()?;
        let mut cap_b = gpu_b.capture(640, 400);
        let mut ref_b = Vec::new();
        cap_b.write_ppm_vec(&mut gpu_b, &scene, Path::new("exp1-multi-b"), &mut ref_b)?;

        let mut cap_a = gpu_a.capture(640, 400);
        let mut ref_a = Vec::new();
        cap_a.write_ppm_vec(&mut gpu_a, &scene, Path::new("exp1-multi-a"), &mut ref_a)?;
        assert_eq!(ppm_max_channel_delta(&ref_a, &ref_b), 0);

        let mut tmp = Vec::new();
        for cycle in 1..=20 {
            gpu_a.apply_rest_tier(RestTier::TrimUnused);
            gpu_a.apply_rest_tier(RestTier::GiveBackAll);
            assert!(!gpu_a.has_buffers());
            // Renderer B remains live and unaffected by Renderer A's GiveBackAll.
            assert!(gpu_b.has_buffers());
            // Resize transition across rest/restore
            let (rw, rh) = match cycle % 3 {
                0 => (480, 320),
                1 => (320, 240),
                _ => (640, 400),
            };
            let mut rcap = gpu_a.capture(rw, rh);
            tmp.clear();
            rcap.write_ppm_vec(&mut gpu_a, &scene, Path::new("exp1-resize"), &mut tmp)?;
            if (rw, rh) == (640, 400) {
                assert_eq!(ppm_max_channel_delta(&ref_a, &tmp), 0);
            }
        }
        tmp.clear();
        cap_a.write_ppm_vec(&mut gpu_a, &scene, Path::new("exp1-final-a"), &mut tmp)?;
        assert_eq!(ppm_max_channel_delta(&ref_a, &tmp), 0);
        tmp.clear();
        cap_b.write_ppm_vec(&mut gpu_b, &scene, Path::new("exp1-final-b"), &mut tmp)?;
        assert_eq!(ppm_max_channel_delta(&ref_b, &tmp), 0);

        // 5 full teardown + recreate cycles cleanly drop pending owner state.
        drop((cap_a, gpu_a));
        for cycle in 21..=25 {
            let mut fresh = OffscreenRenderer::qualification()?;
            let mut fcap = fresh.capture(640, 400);
            tmp.clear();
            fcap.write_ppm_vec(&mut fresh, &scene, Path::new("exp1-recreate-25"), &mut tmp)?;
            assert_eq!(
                ppm_max_channel_delta(&ref_a, &tmp),
                0,
                "cycle {cycle} drifted"
            );
            fresh.apply_rest_tier(RestTier::GiveBackAll);
            drop((fcap, fresh));
        }
        let dom_b = gpu_b.memory_domains();
        eprintln!(
            "exp1_gpu_stress cycles=25 multi_window=isolated rss={:?} pss={:?} alloc={:?}",
            dom_b.process_rss_bytes,
            dom_b.process_private_bytes,
            dom_b.gpu_allocator_allocated_bytes
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires a Vulkan or DX12 adapter"]
    fn exp3_gpu_stress_100k_grid_80_colors_70_spatial_and_motion_fallback()
    -> Result<(), Box<dyn std::error::Error>> {
        use lutara::{CellContent, DataGridSource};

        struct Virtual100kGrid;
        impl DataGridSource for Virtual100kGrid {
            fn row_count(&self) -> usize {
                100_000
            }
            fn col_count(&self) -> usize {
                128
            }
            fn column(&self, col: usize) -> GridColumn {
                GridColumn::new(format!("Col{col:03}"), 84)
            }
            fn cell(&self, row: usize, col: usize, out: &mut CellContent<'_>) {
                out.set_fmt(format_args!("V{row:05}:{col:02}"));
            }
        }

        let ibm = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        ))?;
        let arabic = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/research/fixtures/arabic-font/NotoSansArabic-vf.ttf"
        ))?;
        let mut text = TextEngine::with_fallbacks(&ibm, "IBM Plex Sans", &[&arabic])?;
        let mut gpu = OffscreenRenderer::qualification()?;
        let mut cpu = CpuSurface::new(720, 480)?;
        let mut cap = gpu.capture(720, 480);

        // 1. 100k x 128 virtualized DataGrid + dense multilingual/Arabic header + spatial scroll
        let vp = Rect::new(0, 0, 720, 480);
        let mut ui = Ui::default();
        ui.set_view(
            Column::new("gpu_100k", vp)
                .label(Label::themed("ar_hdr", "واجهة Lutara — 100k×128 Telemetry"))
                .data_grid(
                    DataGrid::new("g100k", "100k Virtual Grid", Arc::new(Virtual100kGrid))
                        .height(390),
                ),
        );
        let mut gscene = Scene::default();
        gscene.rect(vp, vp, Color::rgb(14, 18, 26));
        text.append_ui(&mut gscene, &ui)?;
        let naive_100k = naive_upload_bytes(&gscene);
        let mut non_mask_100k = 0usize;
        let mut glyph_naive_100k = 4usize;
        for cmd in lutara_core::internal::scene_paint(&gscene) {
            match cmd {
                lutara_core::internal::Paint::Mask { coverage, .. } => {
                    glyph_naive_100k += QUAD_BYTES + coverage.len().next_multiple_of(4);
                }
                lutara_core::internal::Paint::Image { image, .. } => {
                    non_mask_100k += QUAD_BYTES + image.byte_len();
                }
                _ => {
                    non_mask_100k += QUAD_BYTES;
                }
            }
        }
        let mut g_ppm = Vec::new();
        cap.write_ppm_vec(&mut gpu, &gscene, Path::new("exp3-gpu-100k"), &mut g_ppm)?;
        let actual_100k = gpu.last_upload_bytes();
        let glyph_actual_100k = actual_100k.saturating_sub(non_mask_100k);
        assert!(actual_100k <= 4 * 1024 * 1024);
        assert_eq!(gpu.fx_bytes().unwrap_or(0), 0);
        let pct_100k = 100.0 * (1.0 - actual_100k as f64 / naive_100k.max(1) as f64);
        let glyph_pct_100k =
            100.0 * (1.0 - glyph_actual_100k as f64 / glyph_naive_100k.max(1) as f64);
        assert!(
            pct_100k >= 60.0,
            "100k virtual grid initial reduction {pct_100k:.1}% < 60% (actual={actual_100k}, naive={naive_100k})"
        );
        // Verify spatial scroll update over dense 100k-grid scene achieves >= 70% (actually >= 99%) upload savings.
        let mut s_scroll = Scene::default();
        s_scroll.rect(vp, vp, Color::rgb(14, 18, 26));
        let scroll_clip = Rect::new(12, 56, 696, 400);
        let sg_grid = s_scroll
            .begin_spatial_group(0, 0, Some(scroll_clip))
            .unwrap();
        for row in 0..24_i32 {
            let y = 60 + row * 22;
            text.append_text(
                &mut s_scroll,
                &format!("R{row:05}:00  {:.2} kPa  NOMINAL", 30.5 + row as f32),
                TextStyle::new(13, Color::rgb(220, 230, 240)),
                Rect::new(20, y, 660, 20),
                Rect::new(0, 0, 720, 900),
            )?;
        }
        s_scroll.end_spatial_group();
        let naive_scroll_dense = naive_upload_bytes(&s_scroll);
        gpu.invalidate_scene();
        let mut sg0 = Vec::new();
        cap.write_ppm_vec(
            &mut gpu,
            &s_scroll,
            Path::new("exp3-dense-scroll0"),
            &mut sg0,
        )?;
        let initial_scroll_upload = gpu.last_upload_bytes();
        assert!(s_scroll.set_spatial_offset(sg_grid, 0, -96));
        let scroll_bytes = gpu.update_spatial_offsets(&s_scroll);
        assert_eq!(scroll_bytes, 32);
        let scroll_pct = 100.0 * (1.0 - scroll_bytes as f64 / naive_scroll_dense.max(1) as f64);
        assert!(
            scroll_pct >= 70.0,
            "dense scroll reduction {scroll_pct:.2}% < 70%"
        );
        let total_workload_naive = naive_100k + naive_scroll_dense + naive_scroll_dense;
        let total_workload_actual = actual_100k + initial_scroll_upload + scroll_bytes;
        let total_workload_pct =
            100.0 * (1.0 - total_workload_actual as f64 / total_workload_naive.max(1) as f64);
        cpu.render(&gscene);
        let mut c_ppm = Vec::new();
        cpu.write_ppm(&mut c_ppm)?;
        let delta_100k = ppm_max_channel_delta(&c_ppm, &g_ppm);
        assert!(delta_100k <= 3, "100k grid delta={delta_100k} > 3");

        // 2. 80 distinct glyph colors (> 64 style-table slots) + motion update_colors guard parity
        let mut s80 = Scene::default();
        s80.rect(vp, vp, Color::rgb(18, 20, 26));
        for i in 0..80_usize {
            let x = 16 + ((i % 4) as i32) * 170;
            let y = 16 + ((i / 4) as i32) * 22;
            let c = Color::rgb(((i * 3) % 240 + 15) as u8, (255 - i * 3) as u8, 128);
            text.append_text(
                &mut s80,
                "A80",
                TextStyle::new(13, c),
                Rect::new(x, y, 160, 20),
                vp,
            )?;
        }
        gpu.invalidate_scene();
        let mut g80 = Vec::new();
        cap.write_ppm_vec(&mut gpu, &s80, Path::new("exp3-80-colors"), &mut g80)?;
        cpu.render(&s80);
        let mut c80 = Vec::new();
        cpu.write_ppm(&mut c80)?;
        let delta_80 = ppm_max_channel_delta(&c80, &g80);
        assert!(delta_80 <= 3, "80-color >64 fallback delta={delta_80} > 3");

        // Motion targeting paint index on compact-glyph-only scene must fall back safely rather than patching wrong indices.
        if !lutara_core::internal::scene_paint(&s80).is_empty() {
            lutara_core::internal::scene_push_motion(&mut s80, 0, 0, None);
            lutara_core::internal::scene_paint_mut(&mut s80);
            let _ = gpu.update_colors(&s80);
            let mut g80_rep = Vec::new();
            cap.write_ppm_vec(&mut gpu, &s80, Path::new("exp3-80-motion"), &mut g80_rep)?;
            assert_eq!(ppm_max_channel_delta(&c80, &g80_rep), delta_80);
        }

        // 3. 70 spatial groups (> 64 MAX_SPATIAL_GROUPS overflow resets cleanly to group 0) + 1.5x HiDPI nested clip
        let mut s70 = Scene::default();
        s70.rect(vp, vp, Color::rgb(12, 16, 22));
        for i in 1..70_i32 {
            let clip = Rect::new(8, 8, 704, 464);
            let res = s70.begin_spatial_group(i * 2, i, Some(clip));
            if i < 64 {
                assert_eq!(res, Some(i as u8));
                s70.rect(Rect::new(16, 16, 18, 12), clip, Color::rgb(70, 180, 240));
                s70.end_spatial_group();
            } else {
                assert_eq!(res, None);
                s70.rect(Rect::new(600, 420, 20, 20), clip, Color::rgb(240, 180, 60));
            }
        }
        let mut hi_cpu = CpuSurface::new(1080, 720)?;
        hi_cpu.render_scaled(&s70, 1.5);
        let mut hi_cppm = Vec::new();
        hi_cpu.write_ppm(&mut hi_cppm)?;

        let mut hi_cap = gpu.capture(1080, 720);
        hi_cap.set_scale(1.5);
        gpu.invalidate_scene();
        let mut hi_gppm = Vec::new();
        hi_cap.write_ppm_vec(
            &mut gpu,
            &s70,
            Path::new("exp3-70-spatial-150"),
            &mut hi_gppm,
        )?;
        let delta_70 = ppm_max_channel_delta(&hi_cppm, &hi_gppm);
        assert!(delta_70 <= 3, "70-spatial HiDPI delta={delta_70} > 3");
        eprintln!(
            "exp3_gpu_stress grid100k_initial_naive={naive_100k} grid100k_initial_actual={actual_100k} grid100k_initial_pct={pct_100k:.1} glyph_naive={glyph_naive_100k} glyph_actual_incl_style={glyph_actual_100k} grid100k_glyph_pct={glyph_pct_100k:.1} dense_scroll_naive={naive_scroll_dense} dense_scroll_init={initial_scroll_upload} scroll_bytes={scroll_bytes} scroll_reduction_pct={scroll_pct:.2} total_workload_naive={total_workload_naive} total_workload_actual={total_workload_actual} total_workload_pct={total_workload_pct:.1} grid100k_delta={delta_100k} c80_delta={delta_80} s70_hidpi_delta={delta_70}"
        );
        Ok(())
    }
}
