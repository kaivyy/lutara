#![forbid(unsafe_code)]

use lutara_core::internal::{scene_paint, scene_paint_spatial_ids};
use lutara_core::{Color, MAX_SPATIAL_GROUPS, Rect, Scene};

#[test]
fn begin_spatial_group_overflow_resets_active_group_to_root() {
    let mut scene = Scene::default();
    let box_rect = Rect::new(0, 0, 120, 40);

    // Group 0 is reserved for root; 1..64 can be allocated (MAX_SPATIAL_GROUPS = 64).
    let mut last_id = 0;
    for i in 1..MAX_SPATIAL_GROUPS {
        let id = scene
            .begin_spatial_group(i as i32, 0, None)
            .expect("group within MAX_SPATIAL_GROUPS limit");
        assert_eq!(id as usize, i);
        last_id = id;
    }
    scene.rect(box_rect, box_rect, Color::RED);
    assert_eq!(scene_paint(&scene).len(), 1);
    assert_eq!(scene_paint_spatial_ids(&scene), &[last_id]);

    // Attempting one more group overflows MAX_SPATIAL_GROUPS and must reset active_spatial = 0
    // rather than leaving subsequent draws attached to `last_id`.
    assert_eq!(scene.begin_spatial_group(500, 500, None), None);
    scene.rect(box_rect, box_rect, Color::BLUE);
    assert_eq!(scene_paint(&scene).len(), 2);
    assert_eq!(scene_paint_spatial_ids(&scene), &[last_id, 0]);
}
