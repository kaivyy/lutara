use super::*;

#[test]
fn card_bounds_children_and_events_share_one_clip() {
    let view = || {
        Column::new("root", Rect::new(10, 20, 200, 70)).card(Card::new(
            "Preview",
            Column::nested("preview")
                .spacing(8, 4)
                .badge(Badge::new("status", "Ready").width(60))
                .separator(Separator::new("line"))
                .row(Row::new("actions").button(Button::themed("save", "Save")))
                .label(Label::themed("hidden", "Outside")),
        ))
    };
    let mut ui = Ui::default();
    ui.set_view(view());
    let nodes: Vec<_> = ui.semantics().collect();
    assert_eq!(
        nodes.iter().map(|n| n.role).collect::<Vec<_>>(),
        [Role::Card, Role::Badge, Role::Button]
    );
    assert_eq!(nodes[0].label, "Preview");
    assert_eq!(nodes[0].bounds, Rect::new(10, 20, 200, 70));
    assert_eq!(
        nodes[0].layout_bounds,
        ui.layout_groups().nth(1).unwrap().layout_bounds
    );
    assert_eq!(nodes[1].bounds, Rect::new(18, 28, 60, 25));
    assert_eq!(nodes[2].bounds, Rect::new(18, 62, 184, 28));
    let save = ElementId::button("actions", "save");
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    assert_eq!(ui.focus, Some(save));
    ui.dispatch(Input::PointerDown { x: 24, y: 90 });
    assert_eq!(ui.pointer, None);
    ui.dispatch(Input::PointerDown { x: 24, y: 89 });
    ui.set_view(view());
    assert_eq!(ui.dispatch(Input::PointerUp { x: 24, y: 89 }), Some(save));
}

#[test]
fn nested_cards_inherit_spacing_and_expose_only_named_boundaries() {
    let mut ui = Ui::default();
    let mut theme = crate::Theme::dark();
    theme.spacing.gap = 5;
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 160, 180))
            .theme(theme)
            .row(
                Row::new("row")
                    .card(Card::new(
                        "Left",
                        Column::nested("left")
                            .separator(Separator::labelled("boundary", "Section"))
                            .card(Card::new(
                                "Inner",
                                Column::nested("inner").badge(Badge::new("status", "OK")),
                            )),
                    ))
                    .badge(Badge::new("status", "Pending")),
            ),
    );
    let nodes: Vec<_> = ui.semantics().collect();
    assert_eq!(nodes[1].role, Role::Separator);
    assert_eq!(nodes[1].bounds, Rect::new(10, 10, 58, 1));
    assert_eq!(nodes[3].bounds, Rect::new(20, 26, 38, 25));
    assert_ne!(nodes[3].id, nodes[4].id);
    ui.take_redraw();
    ui.dispatch(Input::PointerMove { x: 21, y: 30 });
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    assert!(!ui.needs_redraw());
    assert_eq!(ui.focus, None);
}

#[test]
fn rgba_dimensions_storage_clip_budget_and_last_owner() {
    use crate::{RgbaImage, Scene};
    for (w, h, len) in [
        (0, 1, 0),
        (1, 0, 0),
        (513, 1, 2052),
        (1, 513, 2052),
        (u32::MAX, u32::MAX, 4),
        (1, 1, 3),
        (1, 1, 5),
    ] {
        assert!(RgbaImage::new(w, h, &vec![0; len]).is_err());
    }
    let image = RgbaImage::new(512, 512, &vec![1; 1024 * 1024]).unwrap();
    assert_eq!(image.byte_len(), 1_048_576);
    let weak = std::sync::Arc::downgrade(crate::core::image_pixels_arc(&image));
    let mut ui = Ui::default();
    let area = Rect::new(0, 0, 100, 80);
    ui.set_view(
        Column::new("root", area).row(
            Row::new("assets")
                .spacing(0, 0)
                .image(Image::new("art", "Mountains", image.clone()))
                .icon(Icon::new("grid", "Grid", IconKind::Grid)),
        ),
    );
    let nodes: Vec<_> = ui.semantics().collect();
    assert_eq!(nodes[0].layout_bounds, Rect::new(0, 0, 512, 512));
    assert_eq!(nodes[0].bounds, Rect::new(0, 0, 50, 80));
    assert_eq!(nodes[1].role, Role::Icon);
    assert_eq!(nodes[0].label, "Mountains");
    let mut scene = Scene::default();
    scene.image(100, 0, area, &image).unwrap();
    assert_eq!(scene.image_bytes(), 0);
    scene.image(0, 0, area, &image).unwrap();
    scene.image(0, 0, area, &image).unwrap();
    assert!(scene.image(0, 0, area, &image).is_err());
    assert_eq!(scene.image_bytes(), 2 * 1024 * 1024);
    drop(image);
    assert_eq!(weak.strong_count(), 3);
    ui.set_view(Column::new("root", area));
    assert_eq!(weak.strong_count(), 2);
    drop(scene);
    assert!(weak.upgrade().is_none());
}

#[test]
fn avatar_initials_strict_image_size_and_decoration() {
    use crate::RgbaImage;
    assert_eq!(Avatar::initials("  lutara  sample studio "), "LS");
    assert_eq!(Avatar::initials("éka"), "É");
    assert_eq!(Avatar::initials("  "), "?");
    let avatar = || Avatar::new("owner", "Lutara Studio");
    assert!(
        avatar()
            .image(RgbaImage::new(1, 1, &[0; 4]).unwrap())
            .is_err()
    );
    let image = RgbaImage::new(40, 40, &[0; 6400]).unwrap();
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 160, 160))
            .avatar(avatar().image(image.clone()).unwrap())
            .image(Image::new("decoration", "", image))
            .icon(Icon::new("folder", "", IconKind::Folder)),
    );
    assert_eq!(ui.semantics().count(), 1);
    let node = ui.semantics().next().unwrap();
    assert_eq!((node.role, node.label), (Role::Avatar, "Lutara Studio"));
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    assert_eq!(ui.focus, None);
}

#[test]
fn percent_clamps_commits_and_exposes_no_input_target() {
    let mut ui = Ui::default();
    let mut previous = None;
    for (value, committed) in [(i32::MIN, 0), (0, 0), (62, 62), (100, 100), (i32::MAX, 100)] {
        ui.set_view(
            Column::new("root", Rect::new(0, 0, 200, 36)).progress_bar(ProgressBar::new(
                "render",
                "Tiles rendered",
                value,
            )),
        );
        let node = ui.semantics().next().unwrap();
        assert_eq!(
            (node.role, node.progress, node.label),
            (Role::ProgressBar, Some(committed), "Tiles rendered")
        );
        assert_eq!(node.layout_bounds, Rect::new(0, 0, 200, 40));
        assert_eq!(node.bounds, Rect::new(0, 0, 200, 36));
        assert_eq!(*previous.get_or_insert(node.id), node.id);
        assert!(ui.take_redraw());
        ui.dispatch(Input::PointerDown { x: 22, y: 24 });
        assert_eq!(ui.dispatch(Input::PointerUp { x: 22, y: 24 }), None);
        assert!(!ui.needs_redraw());
    }
}

#[test]
fn static_loading_reserves_space_without_scheduling_or_focus() {
    let mut ui = Ui::default();
    let root = || Column::new("root", Rect::new(0, 0, 220, 140)).spacing(0, 4);
    ui.set_view(
        root().skeleton(Skeleton::new("blank", 40)).row(
            Row::new("pending")
                .loading_indicator(LoadingIndicator::new("busy", "Rendering"))
                .skeleton(Skeleton::labelled("photo", "Preview", 30)),
        ),
    );
    let nodes: Vec<_> = ui.semantics().collect();
    assert_eq!(nodes.len(), 2);
    assert_eq!(nodes[0].role, Role::LoadingIndicator);
    assert_eq!(nodes[0].bounds, Rect::new(0, 44, 106, 24));
    assert_eq!(nodes[1].role, Role::Skeleton);
    assert_eq!(nodes[1].bounds, Rect::new(114, 44, 106, 30));
    assert!(ui.take_redraw());
    for _ in 0..100 {
        ui.dispatch(Input::PointerMove { x: 22, y: 50 });
        ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
        assert!(!ui.take_redraw());
    }
    ui.set_view(root());
    assert!(ui.take_redraw());
    assert!(!ui.take_redraw());
    assert_eq!(ui.semantics().count(), 0);
}
