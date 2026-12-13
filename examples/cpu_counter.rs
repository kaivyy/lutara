use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

use lutara::{CpuSurface, Input, Key, KeyState, TextEngine, Ui};

#[path = "shared/counter.rs"]
mod counter;

use counter::{Counter, HEIGHT, WIDTH};

#[derive(Default)]
struct CounterApp {
    value: Counter,
    ui: Ui,
}

impl CounterApp {
    fn set_view(&mut self) {
        self.value.set_view(&mut self.ui);
    }

    fn input(&mut self, event: Input) {
        if let Some(id) = self.ui.dispatch(event) {
            self.value.activate(id, &mut self.ui);
        }
    }

    fn redraw(&mut self, text: &mut TextEngine, surface: &mut CpuSurface) -> io::Result<bool> {
        if !self.ui.take_redraw() {
            return Ok(false);
        }
        surface.render(&counter::scene(&self.ui, text)?);
        Ok(true)
    }
}

fn write(surface: &CpuSurface, out: &Path, file: &str) -> io::Result<()> {
    let mut writer = BufWriter::new(File::create(out.join(file))?);
    surface.write_ppm(&mut writer)?;
    writer.flush()
}

fn capture(mut save: impl FnMut(&str, &CpuSurface) -> io::Result<()>) -> io::Result<()> {
    let mut app = CounterApp::default();
    let mut text = counter::text_engine()?;
    let mut surface = CpuSurface::new(WIDTH, HEIGHT)?;
    app.set_view();
    app.input(Input::Key(Key::Tab, KeyState::Down));
    assert!(app.redraw(&mut text, &mut surface)?);
    save("before.ppm", &surface)?;
    app.input(Input::PointerDown { x: 65, y: 170 });
    app.input(Input::PointerUp { x: 65, y: 170 });
    assert_eq!(app.value.0, 1);
    assert!(app.redraw(&mut text, &mut surface)?);
    save("after.ppm", &surface)?;
    assert!(!app.redraw(&mut text, &mut surface)?);
    Ok(())
}

fn main() -> io::Result<()> {
    let out = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .unwrap_or_else(|| "target/phase2a-screenshots".into()),
    );
    fs::create_dir_all(&out)?;
    capture(|file, surface| write(surface, &out, file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lutara::ElementId;

    #[test]
    fn keyboard_activates_exactly_once_and_keeps_semantic_focus() {
        let mut app = CounterApp::default();
        app.set_view();
        app.input(Input::Key(Key::Tab, KeyState::Down));
        for key in [Key::Enter, Key::Space] {
            for state in [KeyState::Down, KeyState::Repeat, KeyState::Up, KeyState::Up] {
                app.input(Input::Key(key, state));
            }
        }
        assert_eq!(app.value.0, 2);
        let focused = app.ui.semantics().find(|node| node.focused).unwrap();
        assert_eq!(
            (focused.id, focused.label),
            (ElementId::button("counter", "increment"), "Count: 2")
        );
    }

    #[test]
    fn screenshots_have_stable_text_blending_order_and_clipping() {
        fn frames() -> Vec<Vec<u8>> {
            let mut frames = Vec::new();
            capture(|name, surface| {
                let expected: &[u8] = match name {
                    "before.ppm" => include_bytes!(
                        "../research/benchmarks/lutara-cpu-foundation/screenshots/before.ppm"
                    ),
                    "after.ppm" => include_bytes!(
                        "../research/benchmarks/lutara-cpu-foundation/screenshots/after.ppm"
                    ),
                    _ => unreachable!("unexpected counter capture {name}"),
                };
                let mut ppm = Vec::new();
                surface.write_ppm(&mut ppm)?;
                assert!(ppm == expected, "Phase 2A golden differs: {name}");
                frames.push(surface.rgba().to_vec());
                Ok(())
            })
            .unwrap();
            frames
        }

        let frames_before_after = frames();
        assert_eq!(frames_before_after, frames());
        let [before, after] = frames_before_after.as_slice() else {
            panic!("expected two frames")
        };
        let pixel = |frame: &[u8], x: usize, y: usize| -> [u8; 4] {
            let start = (y * WIDTH as usize + x) * 4;
            frame[start..start + 4].try_into().unwrap()
        };
        assert_eq!(pixel(before, 0, 0), [12, 19, 30, 255]);
        assert_eq!(pixel(before, 322, 68), [49, 128, 129, 255]);
        let mixed = pixel(before, 350, 85);
        for (actual, expected) in mixed.into_iter().zip([108_u8, 151, 208, 255]) {
            assert!(actual.abs_diff(expected) <= 1, "{mixed:?}");
        }
        assert_ne!(pixel(before, 391, 117), pixel(before, 392, 117));
        assert_eq!(pixel(before, 392, 117), [27, 41, 58, 255]);
        assert_eq!(pixel(before, 388, 120), [27, 41, 58, 255]);

        let title_ink = (80..109)
            .flat_map(|y| (48..290).map(move |x| (x, y)))
            .filter(|&(x, y)| pixel(before, x, y) != [27, 41, 58, 255])
            .count();
        assert!(title_ink > 350);

        let mut changed = 0;
        for (index, (old, new)) in before
            .chunks_exact(4)
            .zip(after.chunks_exact(4))
            .enumerate()
        {
            if old != new {
                let x = index % WIDTH as usize;
                let y = index / WIDTH as usize;
                assert!((58..180).contains(&x) && (161..197).contains(&y));
                changed += 1;
            }
        }
        assert!(changed > 25);
    }
}
