//! Custom client-side window chrome example using only Lutara's public APIs.
//!
//! Demonstrates frameless `WindowDecorations::Custom(WindowChrome)`, native drag &
//! resize edge hit-testing, custom close/minimize/maximize buttons wired via
//! `Ui::request_window_action`, application-owned SVG-path `VectorIcon`s, and
//! automatic cursor icon transitions without idle redraws.
use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use lutara::prelude::*;
use lutara::{platform_chrome_capabilities, run_cpu_window_with_chrome};

const FONT: &[u8] =
    include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf");

fn main() -> io::Result<()> {
    let trace = std::env::args().any(|a| a == "--trace");
    let caps = platform_chrome_capabilities();
    if trace {
        eprintln!("chrome_capabilities={caps:?}");
    }

    let mut icons = IconRegistry::new();
    icons
        .insert_svg_path("min", 24.0, "M5 12h14")
        .unwrap()
        .insert_svg_path("max", 24.0, "M5 5h14v14H5z")
        .unwrap()
        .insert_svg_path("restore", 24.0, "M5 9h10v10H5z M9 9V5h10v10h-4")
        .unwrap()
        .insert_svg_path("close", 24.0, "M6 6l12 12M18 6L6 18")
        .unwrap();

    let count = Rc::new(RefCell::new(0i32));
    let theme = Theme::obsidian();
    let bounds = Rc::new(RefCell::new(Rect::new(0, 0, 720, 440)));

    let build = {
        let icons = icons.clone();
        move |rect: Rect, value: i32, ws: WindowState| {
            let [l, t, r, b] = rect.edges();
            let w = r.saturating_sub(l);
            let h = b.saturating_sub(t);
            let chrome_btn = ButtonStyle::new()
                .fill(Color::rgb(28, 31, 38))
                .hover_fill(Color::rgb(46, 50, 62))
                .pressed_fill(Color::rgb(62, 68, 82))
                .foreground(theme.colors.foreground)
                .radius(6)
                .padding(8, 4)
                .shadow(0);
            let close_btn = chrome_btn
                .hover_fill(Color::rgb(200, 46, 52))
                .pressed_fill(Color::rgb(172, 34, 40))
                .hover_foreground(Color::rgb(255, 255, 255));
            let max_icon = if ws.maximized { "restore" } else { "max" };

            Column::new("root", Rect::new(0, 0, w, h))
                .theme(theme)
                .spacing(12, 12)
                .row(
                    Row::new("titlebar")
                        .align(Align::Center)
                        .justify(Justify::Between)
                        .label(
                            Label::themed("title", "Lutara Custom Chrome")
                                .tone(LabelTone::Subheading),
                        )
                        .row(
                            Row::new("win_controls")
                                .spacing(0, 6)
                                .button(
                                    Button::themed("minimize", "")
                                        .icon_from_provider(&icons, "min")
                                        .style(chrome_btn),
                                )
                                .width(Width::Fixed(34))
                                .button(
                                    Button::themed("maximize", "")
                                        .icon_from_provider(&icons, max_icon)
                                        .style(chrome_btn),
                                )
                                .width(Width::Fixed(34))
                                .button(
                                    Button::themed("close", "")
                                        .icon_from_provider(&icons, "close")
                                        .style(close_btn),
                                )
                                .width(Width::Fixed(34)),
                        )
                        .width(Width::Fixed(116)),
                )
                .separator(Separator::new("sep"))
                .card(Card::new(
                    "Client Area",
                    Column::nested("body")
                        .spacing(16, 12)
                        .label(Label::themed(
                            "desc",
                            format!(
                                "Frameless custom chrome active - counter = {value} (focused={}, maximized={})",
                                ws.focused, ws.maximized
                            ),
                        ))
                        .button(Button::themed("inc", "Increment Counter"))
                        .width(Width::Fixed(180)),
                ))
        }
    };

    let mut ui = Ui::default();
    ui.set_view(build(*bounds.borrow(), 0, ui.window_state()));
    let mut text = TextEngine::new(FONT, "IBM Plex Sans")?;

    let chrome = WindowChrome::new(44)
        .resize_border(6)
        .controls_side(caps.preferred_controls_side);

    let count_act = Rc::clone(&count);
    let bounds_act = Rc::clone(&bounds);
    let build_act = build.clone();

    let count_res = Rc::clone(&count);
    let bounds_res = Rc::clone(&bounds);

    run_cpu_window_with_chrome(
        "Lutara Custom Chrome",
        [720, 440],
        WindowDecorations::Custom(chrome),
        ui,
        move |id, ui| {
            if id == ElementId::button("win_controls", "close") {
                ui.request_window_action(WindowAction::Close);
            } else if id == ElementId::button("win_controls", "minimize") {
                ui.request_window_action(WindowAction::Minimize);
            } else if id == ElementId::button("win_controls", "maximize") {
                ui.request_window_action(WindowAction::ToggleMaximize);
            } else if id == ElementId::button("body", "inc") {
                let mut v = count_act.borrow_mut();
                *v += 1;
                ui.set_view(build_act(*bounds_act.borrow(), *v, ui.window_state()));
            }
        },
        move |rect, ui| {
            *bounds_res.borrow_mut() = rect;
            ui.set_view(build(rect, *count_res.borrow(), ui.window_state()));
        },
        move |ui| {
            let mut scene = Scene::default();
            let b = *bounds.borrow();
            scene.rect(b, b, theme.colors.background);
            text.append_ui(&mut scene, ui)?;
            Ok(scene)
        },
        trace,
    )
}
