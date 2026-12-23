//! Drag a block, or drag from the left block's output to the other input.
use lutara::{visual::*, *};
use std::cell::Cell;
fn main() -> std::io::Result<()> {
    let stages = Cell::new([
        GraphNode {
            id: 1,
            rect: Rect::new(80, 80, 184, 88),
        },
        GraphNode {
            id: 2,
            rect: Rect::new(480, 240, 184, 88),
        },
    ]);
    let bounds = Cell::new(Rect::new(0, 0, 800, 480));
    let mut pointer = Pointer::default();
    let preview = Cell::new(None);
    let connected = Cell::new(false);
    let mut input = |event: Input<'_>, ui: &mut Ui| {
        let Some(view) = View::new(bounds.get()) else {
            return;
        };
        let mut nodes = stages.get();
        let hit = |p| nodes.iter().rev().find_map(|n| n.hit(p));
        match pointer.input(event, view, Affine::default(), hit) {
            Some(Gesture::Drag(Some(Subject::Node(id)), a, b)) => {
                if let Some(n) = nodes.iter_mut().find(|n| n.id == id)
                    && let Some(next) = n.moved([b[0] - a[0], b[1] - a[1]], 1)
                {
                    *n = next;
                    stages.set(nodes);
                }
            }
            Some(Gesture::Drag(
                Some(Subject::Port {
                    node: 1,
                    output: true,
                }),
                _,
                p,
            )) => preview.set(Some(p)),
            Some(Gesture::Release(Some(source), p)) => {
                if let Some(to) = hit(p)
                    && connect(source, to, |i| nodes.iter().any(|n| n.id == i)) == Some((1, 2))
                {
                    connected.set(true)
                }
                preview.set(None)
            }
            Some(Gesture::Cancel) => preview.set(None),
            _ => return,
        }
        ui.invalidate();
    };
    let mut f = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;
    let paint = |_: &Ui| {
        let mut s = Scene::default();
        let b = bounds.get();
        let colors = Theme::dark().colors;
        s.rect(b, b, colors.background);
        let Some(view) = View::new(b) else {
            return Ok(s);
        };
        view.grid(&mut s, 32, colors.border_subtle);
        let [a, z] = stages.get();
        if let Some(end) = preview
            .get()
            .or_else(|| connected.get().then(|| z.port(false)))
        {
            Canvas::new(&mut s, b, 1.)
                .unwrap()
                .draw(
                    &a.connection(end),
                    Ink::Stroke(Stroke::new(3.)),
                    colors.accent,
                )
                .map_err(|_| std::io::Error::other("connection exceeds canvas budget"))?;
        }
        for (node, name, output) in [(a, "Source", true), (z, "Monitor", false)] {
            s.rounded_rect(node.rect, b, 12, colors.surface_elevated);
            let [x, y] = node.port(output);
            s.rounded_rect(
                Rect::new(x as i32 - 7, y as i32 - 7, 14, 14),
                b,
                7,
                colors.accent,
            );
            let [x, y, _, _] = node.rect.edges();
            f.append_text(
                &mut s,
                name,
                TextStyle::new(18, colors.foreground),
                Rect::new(x + 22, y + 30, 140, 30),
                b,
            )?;
        }
        Ok(s)
    };
    run_cpu_windows(
        vec![CpuWindow {
            id: 1,
            title: "Patch",
            size: [800, 480],
            decorations: WindowDecorations::Native,
            ui: Ui::default(),
            open: true,
            resize: &mut |b, ui| {
                bounds.set(b);
                ui.invalidate();
            },
            activate: Box::new(|_, _| None),
            pointer: Some(&mut input),
            paint: Box::new(paint),
        }],
        true,
    )
}
