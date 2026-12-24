use std::path::Path;
use std::sync::Arc;

use super::*;
use crate::core::RectExt;
use crate::{BytesHexSource, FileUpload, Rect, SimpleGridSource};

fn center_of(ui: &Ui, key: &str) -> (i32, i32) {
    let b = ui
        .semantics()
        .find(|n| n.id.key() == key)
        .expect("missing control")
        .bounds;
    ((b.left() + b.right()) / 2, (b.top() + b.bottom()) / 2)
}

#[test]
fn touch_tap_activates_button_and_clears_sticky_hover() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 240, 120)).button(Button::themed("save", "Save")),
    );
    let (x, y) = center_of(&ui, "save");
    assert_eq!(ui.dispatch(Input::touch(1, x, y, TouchPhase::Start)), None);
    assert_eq!(ui.touch_count(), 1);
    let act = ui.dispatch(Input::touch(1, x, y, TouchPhase::End));
    assert_eq!(act.map(|id| id.key()), Some("save"));
    assert_eq!(ui.touch_count(), 0);
    assert!(ui.hover.is_none());
}

#[test]
fn touch_small_move_still_taps_while_slop_drag_scrolls_and_cancels_click() {
    let mut ui = Ui::default();
    let list_view = |offset: i32| {
        Column::new("root", Rect::new(0, 0, 260, 160)).scroll_area(
            List::new("items", "Items", 120, 30, 30, offset).items(|i| {
                Column::nested("row")
                    .keyed(i as u64)
                    .button(Button::themed("item", format!("Row {i}")))
            }),
        )
    };
    ui.set_view(list_view(0));
    let (x, y) = (60, 20);
    // Small jitter below 6px slop taps cleanly.
    ui.dispatch(Input::touch(1, x, y, TouchPhase::Start));
    assert_eq!(
        ui.dispatch(Input::touch(1, x, y + 3, TouchPhase::Move)),
        None
    );
    assert!(
        ui.dispatch(Input::touch(1, x, y + 3, TouchPhase::End))
            .is_some()
    );

    // Drag past 6px slop scrolls content naturally and suppresses button click on release.
    ui.dispatch(Input::touch(2, x, 80, TouchPhase::Start));
    let scrolled = ui
        .dispatch(Input::touch(2, x, 40, TouchPhase::Move))
        .expect("touch drag should scroll list");
    assert_eq!(scrolled.role(), Role::List);
    assert_eq!(ui.scroll_change(scrolled), Some(40));
    assert_eq!(ui.dispatch(Input::touch(2, x, 40, TouchPhase::End)), None);
    assert_eq!(ui.touch_count(), 0);
}

#[test]
fn touch_drags_slider_without_scrolling() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 260, 120)).slider(Slider::new(
            "vol",
            "Volume",
            20,
            0..=100,
            1,
        )),
    );
    let b = ui
        .semantics()
        .find(|n| n.id.role() == Role::Slider)
        .unwrap()
        .bounds;
    let y = (b.top() + b.bottom()) / 2;
    let start_x = b.left() + 20;
    let end_x = b.left() + 140;
    ui.dispatch(Input::touch(7, start_x, y, TouchPhase::Start));
    let id = ui.dispatch(Input::touch(7, end_x, y, TouchPhase::Move));
    assert_eq!(id.map(|i| i.role()), Some(Role::Slider));
    let val = ui.slider_change(id.unwrap()).unwrap();
    assert!(val > 20);
    let _ = ui.dispatch(Input::touch(7, end_x, y, TouchPhase::End));
    assert_eq!(ui.touch_count(), 0);
}

#[test]
fn multi_touch_pinch_rotate_pan_cap_and_no_phantom_click() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 320, 200)).button(Button::themed("act", "Action")),
    );
    let (bx, by) = center_of(&ui, "act");
    ui.dispatch(Input::touch(1, bx, by, TouchPhase::Start));
    ui.dispatch(Input::touch(2, bx + 60, by, TouchPhase::Start));
    assert_eq!(ui.touch_count(), 2);
    assert_eq!(ui.touches().count(), 2);
    assert!(matches!(
        ui.take_gesture(),
        Some(TouchGesture::Pinch {
            phase: TouchPhase::Start,
            ..
        })
    ));

    // Spread fingers apart -> Pinch move (distance 60 -> 200).
    ui.dispatch(Input::touch(2, bx + 200, by, TouchPhase::Move));
    assert!(matches!(
        ui.take_gesture(),
        Some(TouchGesture::Pinch {
            delta,
            phase: TouchPhase::Move,
            ..
        }) if delta > 0.1
    ));

    // Twist finger 2 perpendicularly at distance 200 -> Rotate (~5.7 deg, negligible scale change).
    ui.dispatch(Input::touch(2, bx + 200, by + 20, TouchPhase::Move));
    assert!(matches!(
        ui.take_gesture(),
        Some(TouchGesture::Rotate {
            degrees,
            phase: TouchPhase::Move,
            ..
        }) if degrees > 1.0
    ));

    // Tiny parallel shift keeping scale (< 0.5%) and angle (< 0.5 deg) steady -> Pan.
    ui.dispatch(Input::touch(1, bx, by + 1, TouchPhase::Move));
    assert!(matches!(
        ui.take_gesture(),
        Some(TouchGesture::Pan {
            dy: 1,
            phase: TouchPhase::Move,
            ..
        })
    ));

    // Lifting fingers never triggers a phantom button click.
    assert_eq!(
        ui.dispatch(Input::touch(2, bx + 200, by + 20, TouchPhase::End)),
        None
    );
    assert!(matches!(
        ui.take_gesture(),
        Some(TouchGesture::Pinch {
            phase: TouchPhase::End,
            ..
        })
    ));
    assert_eq!(
        ui.dispatch(Input::touch(1, bx, by + 1, TouchPhase::End)),
        None
    );
    assert_eq!(ui.touch_count(), 0);

    // 11th simultaneous finger is ignored cleanly without panicking.
    for id in 0..12u64 {
        ui.dispatch(Input::touch(id, 10 + id as i32, 10, TouchPhase::Start));
    }
    assert_eq!(ui.touch_count(), 10);
    ui.dispatch(Input::Cancel);
    assert_eq!(ui.touch_count(), 0);
}

#[test]
fn trackpad_gestures_pan_scroll_and_nan_sanitization() {
    let mut ui = Ui::default();
    ui.set_view(Column::new("root", Rect::new(0, 0, 260, 140)).scroll_area(
        List::new("log", "Log", 100, 20, 24, 0).items(|i| {
            Column::nested("r")
                .keyed(i as u64)
                .label(Label::themed("l", format!("Line {i}")))
        }),
    ));
    ui.dispatch(Input::pinch(40, 40, f32::NAN, TouchPhase::Move));
    assert_eq!(
        ui.take_gesture(),
        Some(TouchGesture::Pinch {
            x: 40,
            y: 40,
            delta: 0.0,
            phase: TouchPhase::Move,
        })
    );
    ui.dispatch(Input::rotate(40, 40, 15.5, TouchPhase::Move));
    assert_eq!(
        ui.take_gesture(),
        Some(TouchGesture::Rotate {
            x: 40,
            y: 40,
            degrees: 15.5,
            phase: TouchPhase::Move,
        })
    );
    ui.dispatch(Input::double_tap(50, 60));
    assert_eq!(
        ui.take_gesture(),
        Some(TouchGesture::DoubleTap { x: 50, y: 60 })
    );

    let id = ui
        .dispatch(Input::pan(50, 50, 0, -32, TouchPhase::Move))
        .expect("pan gesture should scroll list");
    assert_eq!(ui.scroll_change(id), Some(32));
    assert!(matches!(
        ui.take_gesture(),
        Some(TouchGesture::Pan { dy: -32, .. })
    ));
}

#[test]
fn grid_and_hex_wheel_and_touch_emit_exact_once_scroll_events() {
    let grid_src = Arc::new(SimpleGridSource::new(
        vec![GridColumn::new("A", 120), GridColumn::new("B", 120)],
        (0..40)
            .map(|i| vec![format!("A{i}"), format!("B{i}")])
            .collect(),
    ));
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 200, 160))
            .data_grid(DataGrid::new("tbl", "Table", grid_src).height(120)),
    );
    let (gx, gy) = (60, 60);
    let id_y = ui
        .dispatch(Input::Wheel {
            x: gx,
            y: gy,
            delta: 40,
        })
        .expect("vertical grid scroll");
    assert_eq!(id_y.role(), Role::DataGrid);
    assert_eq!(ui.take_grid_events(id_y).len(), 1);
    let id_x = ui
        .dispatch(Input::WheelX {
            x: gx,
            y: gy,
            delta: 24,
        })
        .expect("horizontal grid scroll");
    assert_eq!(ui.take_grid_events(id_x).len(), 1);
    // Re-scrolling past top bound produces no duplicate activation.
    ui.dispatch(Input::Wheel {
        x: gx,
        y: gy,
        delta: -500,
    });
    let _ = ui.take_grid_events(id_y);
    assert_eq!(
        ui.dispatch(Input::Wheel {
            x: gx,
            y: gy,
            delta: -40,
        }),
        None
    );

    let hex_src = Arc::new(BytesHexSource::new(vec![0xAAu8; 4096]));
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 420, 160))
            .hex_view(HexView::new("hex", "Hex", hex_src).height(120)),
    );
    let hx = 100;
    if let Some(id) = ui.dispatch(Input::touch(3, hx, 90, TouchPhase::Start)) {
        let _ = ui.take_hex_events(id);
    }
    let h_id = ui
        .dispatch(Input::touch(3, hx, 40, TouchPhase::Move))
        .expect("touch drag should scroll hex view");
    assert_eq!(h_id.role(), Role::HexView);
    assert!(matches!(
        ui.take_hex_events(h_id).as_slice(),
        [HexEvent::ScrollChanged { .. }]
    ));
    assert_eq!(ui.dispatch(Input::touch(3, hx, 40, TouchPhase::End)), None);
}

#[test]
fn mouse_buttons_pen_and_file_hover_state_behave_cleanly() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 320, 200)).column(
            FileUpload::new("upload", "Drop files")
                .native_drop(true)
                .view(),
        ),
    );
    let (bx, by) = center_of(&ui, "browse");

    // Middle, Back, Forward, and Other buttons record without triggering Browse click.
    for btn in [
        MouseButton::Middle,
        MouseButton::Back,
        MouseButton::Forward,
        MouseButton::Other(9),
    ] {
        assert_eq!(ui.dispatch(Input::mouse_button(btn, true, bx, by)), None);
        assert_eq!(
            ui.take_mouse_button(),
            Some(MouseButtonEvent {
                button: btn,
                pressed: true,
                x: bx,
                y: by,
            })
        );
    }

    // Pen input records normalized pressure/tilt and activates buttons.
    ui.dispatch(Input::pen(bx, by, 0.75, 12.0, -5.0, PenPhase::Down));
    let pen = ui.take_pen().expect("pen sample missing");
    assert!((pen.pressure - 0.75).abs() < 0.01);
    assert!((pen.tilt_x - 12.0).abs() < 0.2);
    assert_eq!(
        ui.dispatch(Input::pen(bx, by, 0.0, 0.0, 0.0, PenPhase::Up))
            .map(|id| id.key()),
        Some("browse")
    );

    // File hover survives view rebuild, redacts Debug, clears on drop or Cancel.
    let path = Path::new("secret-file.bin");
    let hover = Input::file_hover(path);
    assert!(!format!("{hover:?}").contains("secret-file"));
    assert_eq!(ui.dispatch(hover), None);
    assert!(ui.is_file_hovered());
    assert_eq!(ui.hovered_file(), Some(path));
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 320, 200)).column(
            FileUpload::new("upload", "Drop files")
                .native_drop(true)
                .view(),
        ),
    );
    assert!(ui.is_file_hovered());
    assert_eq!(ui.dispatch(Input::FileHoverCancel), None);
    assert!(!ui.is_file_hovered());

    ui.dispatch(Input::file_hover(path));
    let target = ui.propose_dropped_file(path.to_path_buf()).unwrap();
    assert!(!ui.is_file_hovered());
    assert_eq!(ui.take_dropped_file(target), Some(path.to_path_buf()));
}
