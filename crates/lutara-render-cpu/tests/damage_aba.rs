#![forbid(unsafe_code)]

use std::sync::Arc;

use lutara_core::internal::{scene_mask, scene_scaled_mask};
use lutara_core::{Color, Rect, RgbaImage, Scene};
use lutara_render_cpu::{CpuSurface, RedrawMode};

fn build_scene_with_blobs(fill: [u8; 4], mask_cov: u8) -> Scene {
    let mut scene = Scene::default();
    let full = Rect::new(0, 0, 64, 64);
    scene.rect(full, full, Color::rgb(12, 16, 24));

    let img_bytes: Vec<u8> = fill.iter().copied().cycle().take(16 * 16 * 4).collect();
    let img = RgbaImage::new(16, 16, &img_bytes).expect("valid 16x16 image");
    scene
        .image(8, 8, Rect::new(8, 8, 16, 16), &img)
        .expect("append image");

    let mask_bytes: Arc<[u8]> = Arc::from(vec![mask_cov; 16 * 16]);
    scene_mask(
        &mut scene,
        Rect::new(32, 8, 16, 16),
        full,
        Color::rgb(240, 220, 80),
        mask_bytes,
    );

    let scaled_bytes: Arc<[u8]> = Arc::from(vec![mask_cov.saturating_add(15); 16 * 16]);
    scene_scaled_mask(
        &mut scene,
        Rect::new(8, 36, 16, 16),
        full,
        1.0,
        Color::rgb(80, 200, 240),
        scaled_bytes,
    );
    scene
}

#[test]
fn incremental_damage_detects_changed_image_and_mask_contents_across_freed_buffers() {
    let mut inc = CpuSurface::new(64, 64).expect("surface");
    let mut oracle = CpuSurface::new(64, 64).expect("oracle");

    // Prime incremental damage history on initial blob contents.
    for _ in 0..3 {
        let initial = build_scene_with_blobs([220, 30, 40, 255], 180);
        inc.render_incremental(&initial, 1.0);
        // Drop `initial` before reallocating a same-sized scene on the next pass so the allocator
        // can reuse freed heap chunks across frames (classic ABA pointer-hash failure).
    }

    // Reallocate with completely different pixel & mask bytes of identical sizes.
    let updated = build_scene_with_blobs([30, 60, 240, 255], 45);
    let stats = inc.render_incremental(&updated, 1.0);
    assert_ne!(
        stats.mode,
        RedrawMode::Unchanged,
        "changed image/mask pixels must invalidate matching-geometry commands"
    );

    oracle.render_scaled(&updated, 1.0);
    assert_eq!(
        inc.rgba(),
        oracle.rgba(),
        "incremental surface must match clean oracle pixel-for-pixel after blob content change"
    );
}
