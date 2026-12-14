//! Write a PPM to stdout. The application decides when a batch needs a redraw.
use lutara::{plot::*, visual::*, *};
fn main() -> std::io::Result<()> {
    let bounds = Rect::new(0, 0, 800, 360);
    let mut s = Scene::default();
    let p = Theme::light().colors;
    s.rect(bounds, bounds, p.surface);
    let plot = Chart::new(
        Rect::new(24, 24, 752, 208),
        Axis::new(0., 999.).unwrap(),
        Axis::new(-1., 1.).unwrap(),
    )
    .unwrap();
    plot.view.grid(&mut s, 40, p.border_subtle);
    let mut pen = Canvas::new(&mut s, bounds, 1.).unwrap();
    for (phase, color) in [(0., p.primary), (1., p.success)] {
        let mut stream = Stream::new(1000).unwrap();
        for i in 0..1000 {
            stream.append(&[[i as f64, 0.9 * (i as f64 / 53. + phase).sin()]]);
        }
        if stream.take_dirty() {
            plot.trace(&mut pen, &stream, Trace::line(color)).unwrap();
        }
    }
    let map = Heatmap::new(Rect::new(24, 250, 752, 36), 1_000_000, 64, [16, 12]).unwrap();
    let colors = ColorMap {
        colors: &[p.surface, p.primary],
        domain: Axis::new(0., 48.).unwrap(),
        discrete: false,
        missing: p.muted,
    };
    map.draw(&mut s, &colors, |i, j| Some((i + j) as f64))
        .unwrap();
    let track = Timeline::new(Rect::new(24, 300, 752, 40), 0, 0.75, 40).unwrap();
    if let Some(b) = track.block(0, 200, 550) {
        s.rounded_rect(b, bounds, 6, p.success)
    }
    track.ruler(&mut s, 100, 8, p.muted).unwrap();
    track.marker(&mut s, 320, p.foreground);
    let mut surface = CpuSurface::new(800, 360)?;
    surface.render(&s);
    surface.write_ppm(std::io::stdout().lock())
}
