//! Start with Grid. Use the button to open the second window. Escape closes one window.
use lutara::*;
use std::sync::Arc;
fn window<'a>(id: u64, title: &'a str, resize: &'a mut dyn FnMut(Rect, &mut Ui)) -> CpuWindow<'a> {
    let mut font = TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )
    .unwrap();
    CpuWindow {
        id,
        title,
        size: [640, 480],
        decorations: WindowDecorations::Native,
        open: id == 1,
        ui: Ui::default(),
        resize,
        pointer: None,
        activate: Box::new(move |key, _| match key.key() {
            "open" => Some(WindowRequest::Open(2)),
            "close" => Some(WindowRequest::Close(id)),
            _ => None,
        }),
        paint: Box::new(move |ui| {
            let mut s = Scene::default();
            s.rect(
                Rect::new(0, 0, 8192, 8192),
                Rect::new(0, 0, 8192, 8192),
                Theme::light().colors.surface,
            );
            font.append_ui(&mut s, ui)?;
            Ok(s)
        }),
    }
}
fn main() -> std::io::Result<()> {
    let grid = Arc::new(SimpleGridSource::new(
        vec![
            GridColumn::new("Channel", 210),
            GridColumn::new("Level", 140),
        ],
        (0..50)
            .map(|n| vec![format!("Track {n}"), format!("{} dB", n - 45)])
            .collect(),
    ));
    let bytes = Arc::new(BytesHexSource::new((0..=255).collect()));
    let mut table = |b, ui: &mut Ui| {
        ui.set_view(
            Column::new("tracks", b)
                .button(Button::themed("open", "Open bytes"))
                .data_grid(DataGrid::new("data", "Tracks", grid.clone()).height(360)),
        )
    };
    let mut hex = |b, ui: &mut Ui| {
        ui.set_view(
            Column::new("bytes", b)
                .button(Button::themed("close", "Close bytes"))
                .hex_view(HexView::new("hex", "Data", bytes.clone()).height(360)),
        )
    };
    run_cpu_windows(
        vec![
            window(1, "Tracks", &mut table),
            window(2, "Bytes", &mut hex),
        ],
        std::env::args().any(|a| a == "--trace"),
    )
}
