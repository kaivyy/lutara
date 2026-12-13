//! Deterministic renderer qualification only. The runnable view lives in glass.rs.
#[path = "glass.rs"]
mod glass;
use lutara::{
    Action, BackdropBlur, Card, Color, Column, Label, LiquidGlass, MultiGradient, Ramp, Rect, Role,
    Scene, ScrollArea, Ui,
};

pub fn cases(mut frame: impl FnMut(&str, u32, u32, &Scene)) {
    let mut text = glass::font().unwrap();
    let mut ui = Ui::default();
    for (name, dark, lens) in [
        ("frost-light", false, false),
        ("frost-dark", true, false),
        ("lens", true, true),
    ] {
        ui.set_view(glass::view(false, dark));
        assert!(ui.next_frame().is_none());
        let hierarchy = ui.export_hierarchy();
        let scene = glass::panel(&ui, &mut text, lens).unwrap();
        assert_eq!(hierarchy, ui.export_hierarchy());
        let target = ui
            .semantics()
            .find(|n| n.id.role() == Role::Button)
            .unwrap()
            .target;
        assert!(ui.perform(target, Action::Activate).is_some());
        frame(name, 640, 400, &scene);
    }
    let b = Rect::new(0, 0, 640, 320);
    let background = |bars: bool| {
        let mut scene = Scene::default();
        scene.rect(b, b, Color::rgb(18, 21, 30));
        for (i, kind) in [Ramp::Horizontal, Ramp::Radial, Ramp::Conic]
            .into_iter()
            .enumerate()
        {
            let g = MultiGradient::new(
                kind,
                &[
                    (0, Color::rgb(59, 56, 133)),
                    (24, Color::rgb(227, 101, 94)),
                    (45, Color::rgb(255, 211, 127)),
                    (70, Color::rgb(70, 188, 178)),
                    (100, Color::rgb(59, 56, 133)),
                ],
            )
            .unwrap();
            scene.multi_gradient(
                Rect::new(24 + 201 * i as i32, 65, 190, 190),
                b,
                if i == 0 { 14 } else { 95 },
                g,
            );
        }
        if !bars {
            return scene;
        }
        for i in 0..80 {
            scene.rect(Rect::new(i * 8, 30, 2, 260), b, Color(255, 255, 255, 130));
        }
        scene
    };
    frame("ramps", 640, 320, &background(false));
    for (name, frost) in [("liquid-clear", 0), ("liquid-frost", 8)] {
        let mut pane = background(true);
        pane.liquid_glass(
            Rect::new(78, 90, 486, 140),
            b,
            40,
            LiquidGlass::default()
                .bevel(35)
                .dispersion(15)
                .refraction(24)
                .frost(frost),
        );
        frame(name, 640, 320, &pane);
    }
    let mut scene = background(true);
    scene.backdrop(
        Rect::new(72, 52, 356, 221),
        b,
        20,
        BackdropBlur::new(10)
            .saturation(40)
            .contrast(130)
            .tint(Color(255, 250, 240, 78)),
    );
    scene.rect(Rect::new(280, 90, 150, 2), b, Color::rgb(255, 255, 255));
    scene.backdrop(
        Rect::new(220, 72, 360, 166),
        Rect::new(230, 30, 400, 250),
        32,
        BackdropBlur::new(6).tint(Color(28, 26, 52, 108)),
    );
    frame("nested", 640, 320, &scene);
    ui.set_view(
        Column::new("clip", Rect::new(208, 105, 284, 104))
            .spacing(0, 0)
            .scroll_area(ScrollArea::new(
                "rows",
                "Tracks",
                104,
                180,
                28,
                Column::nested("items").spacing(0, 0).card(
                    Card::new(
                        "Album",
                        Column::nested("album")
                            .spacing(20, 10)
                            .label(Label::themed("first", "Recordings"))
                            .label(Label::themed("second", "02   Sunda Strait"))
                            .label(Label::themed("third", "03   Indian Ocean"))
                            .label(Label::themed("last", "04   Java Sea")),
                    )
                    .frosted(),
                ),
            )),
    );
    assert!(
        ui.semantics()
            .any(|n| n.id.role() == Role::Card && n.layout_bounds != n.bounds)
    );
    text.append_ui(&mut scene, &ui).unwrap();
    frame("scroll", 640, 320, &scene);
    // A small filter over a large surface forces a reduced grid and multiple copy strips.
    let size = Rect::new(0, 0, 2048, 2048);
    let mut budget = Scene::default();
    budget.rect(size, size, Color::rgb(42, 49, 70));
    for i in 0..100 {
        budget.rect(
            Rect::new(21 * i, i * 10, 10, 1220),
            size,
            Color::rgb(210, 164, 119),
        );
    }
    budget.backdrop(size, size, 18, BackdropBlur::new(2));
    frame("budget", 2048, 2048, &budget);
}
