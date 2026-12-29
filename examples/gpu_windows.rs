//! Multi-window native GPU example (Vulkan on Linux, DX12 on Windows) sharing one device/queue.
//! Exercises two live windows, independent resize/invalidation, focus, and reopen.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use lutara::prelude::*;
use lutara::{GpuWindow, WindowRequest, run_gpu_windows};

fn main() -> std::io::Result<()> {
    let trace = std::env::args().any(|a| a == "--trace");
    let text = Rc::new(RefCell::new(
        TextEngine::new(
            include_bytes!(
                "../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
            ),
            "IBM Plex Sans",
        )
        .map_err(std::io::Error::other)?,
    ));
    let count = Rc::new(RefCell::new(0_u32));

    let view_main = |bounds: Rect, n: u32| {
        let title_text = if cfg!(target_os = "windows") {
            "Shared DX12 Main Window"
        } else if cfg!(target_os = "linux") {
            "Shared Vulkan Main Window"
        } else {
            "Shared GPU Main Window"
        };
        Column::new("main", bounds)
            .theme(Theme::studio())
            .spacing(20, 12)
            .label(Label::themed("title", title_text).tone(LabelTone::Subheading))
            .label(Label::themed("count", format!("Synced clicks: {n}")))
            .button(Button::themed("inc", "Increment + Refresh Inspector").icon(IconKind::Plus))
            .button(
                Button::themed("open_aux", "Open / Focus Inspector Window")
                    .variant(ButtonVariant::Secondary),
            )
    };
    let view_aux = |bounds: Rect, n: u32| {
        Column::new("aux", bounds)
            .theme(Theme::studio())
            .spacing(16, 10)
            .label(Label::themed("title", "Shared-Device Inspector").tone(LabelTone::Subheading))
            .label(Label::themed("mirror", format!("Live value: {n}")))
            .button(Button::themed("close_aux", "Close Window").variant(ButtonVariant::Outline))
    };

    let mut ui_main = Ui::default();
    let mut ui_aux = Ui::default();
    ui_main.set_measured_view(
        view_main(Rect::new(0, 0, 520, 280), 0),
        &mut text.borrow_mut(),
    );
    ui_aux.set_measured_view(
        view_aux(Rect::new(0, 0, 380, 220), 0),
        &mut text.borrow_mut(),
    );

    let main_bounds = Rc::new(Cell::new(Rect::new(0, 0, 520, 280)));
    let current = Rc::clone(&main_bounds);
    let c1 = Rc::clone(&count);
    let t1 = Rc::clone(&text);
    let mut resize_main = move |bounds: Rect, ui: &mut Ui| {
        current.set(bounds);
        ui.set_measured_view(view_main(bounds, *c1.borrow()), &mut t1.borrow_mut());
    };
    let c2 = Rc::clone(&count);
    let t2 = Rc::clone(&text);
    let mut resize_aux = move |bounds: Rect, ui: &mut Ui| {
        ui.set_measured_view(view_aux(bounds, *c2.borrow()), &mut t2.borrow_mut());
    };

    let c3 = Rc::clone(&count);
    let t3 = Rc::clone(&text);
    let activate_main = Box::new(move |id: ElementId, ui: &mut Ui| -> Option<WindowRequest> {
        let bounds = main_bounds.get();
        if id == ElementId::button("main", "inc") {
            let mut n = c3.borrow_mut();
            *n += 1;
            ui.set_measured_view(view_main(bounds, *n), &mut t3.borrow_mut());
            return Some(WindowRequest::Refresh(2));
        }
        if id == ElementId::button("main", "open_aux") {
            return Some(WindowRequest::Open(2));
        }
        None
    });

    let activate_aux = Box::new(
        move |id: ElementId, _ui: &mut Ui| -> Option<WindowRequest> {
            if id == ElementId::button("aux", "close_aux") {
                return Some(WindowRequest::Close(2));
            }
            None
        },
    );

    let t4 = Rc::clone(&text);
    let paint_main = Box::new(move |ui: &Ui| {
        let mut s = Scene::default();
        t4.borrow_mut().append_ui(&mut s, ui)?;
        Ok(s)
    });
    let c5 = Rc::clone(&count);
    let t5 = Rc::clone(&text);
    let paint_aux = Box::new(move |ui: &Ui| {
        let mut s = Scene::default();
        if trace {
            let expected = format!("Live value: {}", c5.borrow());
            assert!(ui.semantics().any(|node| node.label == expected));
            eprintln!("inspector {expected}");
        }
        t5.borrow_mut().append_ui(&mut s, ui)?;
        Ok(s)
    });

    run_gpu_windows(
        vec![
            GpuWindow {
                id: 1,
                title: "Lutara Shared GPU Main",
                size: [520, 280],
                ui: ui_main,
                open: true,
                resize: &mut resize_main,
                activate: activate_main,
                pointer: None,
                paint: paint_main,
            },
            GpuWindow {
                id: 2,
                title: "Lutara Shared GPU Inspector",
                size: [380, 220],
                ui: ui_aux,
                open: true,
                resize: &mut resize_aux,
                activate: activate_aux,
                pointer: None,
                paint: paint_aux,
            },
        ],
        trace,
    )
}
