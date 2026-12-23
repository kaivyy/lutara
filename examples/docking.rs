//! Drag the label below a tab strip to move the active panel. Drag the vertical
//! divider to resize. Use the keyboard or the tabs to switch between channels.
use lutara::{plot::*, visual::*, workspace::*, *};
use std::cell::{Cell, RefCell};

const NAMES: [&str; 3] = ["Carrier", "Envelope", "Output"];
fn label(id: u64) -> (&'static str, String) {
    let s = NAMES[id as usize];
    (s, s.to_owned())
}

fn main() -> std::io::Result<()> {
    let trace = std::env::args().any(|s| s == "--trace");
    let dock = RefCell::new(Dock::split(
        10,
        false,
        410,
        [Dock::tabs(1, vec![0, 2]), Dock::tabs(2, vec![1])],
    ));
    let bounds = Cell::new(Rect::new(0, 0, 900, 460));
    let preview = Cell::new(None);
    let revision = Cell::new(0);
    let theme = Theme::dark();
    let palette = theme.colors;
    let rebuild = |ui: &mut Ui| {
        revision.set(revision.get() + 1);
        preview.set(None);
        let snapshot = dock.borrow();
        let Dock::Split { children, .. } = &*snapshot else {
            return;
        };
        let mut row = Row::new("panels").spacing(0, 6);
        let mut groups = children.iter().zip(["left", "right"]);
        for (region, b) in snapshot.regions(bounds.get()).unwrap_or_default() {
            if matches!(region, Region::Group { .. }) {
                let Some((group, key)) = groups.next() else {
                    break;
                };
                let [l, _, r, _] = b.edges();
                let mut column = Column::nested(key).spacing(0, 0);
                if let Some(tabs) = panel_tabs(
                    if key == "left" {
                        "source"
                    } else {
                        "destination"
                    },
                    group,
                    label,
                ) {
                    column = column.row(tabs)
                }
                row = row.column(column).width(Width::Fixed((r - l) as u16))
            }
        }
        ui.set_view(
            Column::new("studio", bounds.get())
                .theme(theme)
                .spacing(0, 0)
                .row(row),
        );
    };
    let mut drag = None;
    let mut pointer = |evt: Input<'_>, ui: &mut Ui| {
        let rev = revision.get();
        match evt {
            Input::PointerDown { x, y } => {
                let d = dock.borrow();
                let b = bounds.get();
                let panel =
                    d.regions(b).unwrap_or_default().into_iter().find_map(
                        |(region, b)| match region {
                            Region::Group { active, .. }
                                if b.contains(x, y) && (52..88).contains(&y) =>
                            {
                                active
                            }
                            _ => None,
                        },
                    );
                drag = DockDrag::start(&d, b, rev, [x, y], panel)
            }
            Input::PointerMove { x, y } => {
                if let Some(grab) = drag {
                    let next = grab.preview(&dock.borrow(), rev, [x, y]).map(|v| v.1);
                    if preview.replace(next) != next {
                        ui.invalidate();
                    }
                }
            }
            Input::PointerUp { x, y } => {
                let action = drag
                    .take()
                    .and_then(|g| g.preview(&dock.borrow(), rev, [x, y]));
                if let Some((request, _)) = action
                    && dock.borrow_mut().apply(request)
                {
                    if trace {
                        eprintln!("applied {request:?}")
                    }
                    rebuild(ui);
                } else if preview.take().is_some() {
                    ui.invalidate();
                }
            }
            Input::PointerLeave | Input::Cancel => {
                drag = None;
                if preview.take().is_some() {
                    ui.invalidate();
                }
            }
            _ => {}
        }
    };
    let mut font = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )?;
    let channels: [Vec<_>; 3] = std::array::from_fn(|channel| {
        (0..600)
            .map(|i| {
                let t = i as f64;
                let x = (t / 12.).sin();
                let y = (t / 93.).sin();
                [t, [x, y, x * y][channel]]
            })
            .collect()
    });
    let paint = |ui: &Ui| {
        let mut s = Scene::default();
        let b = bounds.get();
        s.rect(b, b, palette.background);
        for (region, r) in dock.borrow().regions(b).unwrap_or_default() {
            let Region::Group { active, .. } = region else {
                s.rect(r, b, palette.border);
                continue;
            };
            let [l, _, end, h] = r.edges();
            s.rect(r, b, palette.surface);
            let handle = Rect::new(l, 52, end - l, 36);
            s.rect(handle, r, palette.surface_elevated);
            let caption = active.map_or("Drop channel here".to_owned(), |id| {
                format!("=   {}", label(id).0)
            });
            font.append_text(
                &mut s,
                &caption,
                TextStyle::new(15, palette.foreground),
                Rect::new(l + 12, 52, end - l, 36),
                r,
            )?;
            let Some(id) = active else { continue };
            let Some(plot) = Chart::new(
                Rect::new(l + 18, 108, (end - l - 36).min(1000), (h - 132).min(640)),
                Axis::new(0., 599.).unwrap(),
                Axis::new(-1.2, 1.2).unwrap(),
            ) else {
                continue;
            };
            plot.view.grid(&mut s, 32, palette.border_subtle);
            let mut canvas = Canvas::new(&mut s, r, 1.).unwrap();
            let values = &channels[id as usize];
            plot.trace(
                &mut canvas,
                &values[..],
                Trace::line([palette.accent, palette.success, palette.warning][id as usize]),
            )
            .map_err(|_| std::io::Error::other("trace budget"))?;
        }
        font.append_ui(&mut s, ui)?;
        if let Some(r) = preview.get() {
            s.rect(r, b, palette.accent.opacity(65))
        }
        Ok(s)
    };
    run_cpu_windows(
        vec![CpuWindow {
            id: 1,
            title: "Channels",
            size: [900, 460],
            decorations: WindowDecorations::Native,
            open: true,
            ui: Ui::default(),
            resize: &mut |b, ui| {
                bounds.set(b);
                rebuild(ui)
            },
            pointer: Some(&mut pointer),
            activate: Box::new(|id, ui| {
                if let Some(i) = NAMES.iter().position(|&k| k == id.key())
                    && dock.borrow_mut().apply(DockAction::Activate(i as u64))
                {
                    rebuild(ui)
                }
                None
            }),
            paint: Box::new(paint),
        }],
        trace,
    )
}
