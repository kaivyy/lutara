use std::collections::HashMap;
use std::io;
use std::sync::Arc;

use cosmic_text::{
    Attrs, Buffer, CacheKey, Cursor, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent,
};

use crate::{Color, Rect, Scene, TextStyle};

// Bound retained mask payload and map entries independently. The current scene
// may keep masks alive after eviction until it is replaced.
const MASK_BYTES: usize = 256 * 1024;
const MASK_ENTRIES: usize = 512;

#[derive(Clone)]
struct Mask {
    left: i32,
    top: i32,
    width: u32,
    height: u32,
    coverage: Arc<[u8]>,
}

struct Masks {
    scaler: SwashCache,
    entries: HashMap<CacheKey, Option<Mask>>,
    bytes: usize,
}

/// Shared shaping and grayscale rasterization for explicitly loaded fonts.
pub struct TextEngine {
    pub(crate) identity: Arc<()>,
    fonts: FontSystem,
    family: String,
    buffer: Buffer,
    masks: Masks,
    pub(crate) checkmark: Option<Arc<[u8]>>,
}

enum LineKind {
    Label,
    Readout,
    Centered,
    Field(Option<(usize, Color)>),
}

impl TextEngine {
    #[cfg(test)]
    pub(crate) fn mask_usage(&self) -> (usize, usize) {
        (self.masks.entries.len(), self.masks.bytes)
    }
    fn shape(&mut self, text: &str, style: TextStyle, width: Option<i32>) {
        let size = f32::from(style.size.max(1));
        self.buffer.set_metrics(Metrics::new(size, size + 8.));
        self.buffer.set_wrap(if width.is_some() {
            cosmic_text::Wrap::WordOrGlyph
        } else {
            cosmic_text::Wrap::None
        });
        self.buffer.set_size(width.map(|n| n.max(1) as f32), None);
        self.buffer.set_text(
            text,
            &Attrs::new().family(Family::Name(&self.family)),
            Shaping::Advanced,
            None,
        );
        self.buffer.shape_until_scroll(&mut self.fonts, false);
    }
    pub(crate) fn positions(
        &mut self,
        text: &str,
        style: TextStyle,
        width: Option<i32>,
    ) -> Vec<(usize, i32, i32, bool)> {
        use unicode_segmentation::UnicodeSegmentation;
        self.shape(text, style, width);
        let mut stops = Vec::new();
        let runs: Vec<_> = self.buffer.layout_runs().collect();
        let mut bases = Vec::with_capacity(runs.len());
        let mut base = 0;
        let mut line = 0;
        for run in &runs {
            while line < run.line_i {
                let len = self.buffer.lines[line].text().len();
                let sep = match text.as_bytes().get(base + len..) {
                    Some([b'\r', b'\n', ..]) => 2,
                    Some([b'\n' | b'\r', ..]) => 1,
                    _ => 0,
                };
                base = (base + len + sep).min(text.len());
                line += 1;
            }
            bases.push(base);
        }
        for (idx, run) in runs.iter().enumerate() {
            let base = bases[idx];
            let y = run.line_top.round() as i32;
            if run.glyphs.is_empty() {
                stops.push((base, 0, y));
            }
            for glyph in run.glyphs {
                let cluster = &run.text[glyph.start..glyph.end];
                let count = cluster.graphemes(true).count().max(1);
                for (i, offset) in cluster
                    .grapheme_indices(true)
                    .map(|(j, _)| j)
                    .chain([cluster.len()])
                    .enumerate()
                {
                    let fraction = i as f32 / count as f32;
                    let x = glyph.x
                        + glyph.w
                            * if glyph.level.is_rtl() {
                                1. - fraction
                            } else {
                                fraction
                            };
                    stops.push((base + glyph.start + offset, x.round() as i32, y));
                }
            }
            // If this visual run soft-wraps into the next run of the same paragraph,
            // emit the trailing upstream stop at the next run's leading byte offset.
            if let Some(next_run) = runs.get(idx + 1)
                && next_run.line_i == run.line_i
                && let Some(first_next) = next_run.glyphs.first()
            {
                stops.push((base + first_next.start, run.line_w.round() as i32, y));
            }
        }
        // Keep distinct (byte, y) positions so soft-wrapped line breaks retain both
        // trailing (upstream) and leading (downstream) caret positions.
        stops.sort_by_key(|s| (s.0, s.2, s.1));
        stops.dedup_by_key(|s| (s.0, s.2));
        let mut boundaries = text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .chain([text.len()])
            .peekable();
        stops.retain(|s| {
            while boundaries.peek().is_some_and(|b| *b < s.0) {
                boundaries.next();
            }
            boundaries.peek() == Some(&s.0)
        });
        // Mark the earlier visual line at a soft-wrap boundary as upstream affinity.
        let mut tagged: Vec<(usize, i32, i32, bool)> = Vec::with_capacity(stops.len());
        for i in 0..stops.len() {
            let (byte, x, y) = stops[i];
            let upstream = stops
                .get(i + 1)
                .is_some_and(|&(next_byte, _, next_y)| next_byte == byte && next_y > y);
            tagged.push((byte, x, y, upstream));
        }
        tagged.sort_by_key(|s| (s.2, s.1));
        tagged
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn document(
        &mut self,
        scene: &mut Scene,
        text: &str,
        style: TextStyle,
        content: Rect,
        clip: Rect,
        caret: Option<(usize, Color)>,
        caret_xy: Option<(i32, i32)>,
        scroll_y: i32,
        selection: std::ops::Range<usize>,
        preedit: std::ops::Range<usize>,
        wrap: bool,
    ) -> io::Result<()> {
        let Some(clip) = clip.intersect(content) else {
            return Ok(());
        };
        self.shape(text, style, wrap.then_some(content.right - content.left));
        let cursor = |byte: usize| {
            let before = &text[..byte];
            Cursor::new(
                before.bytes().filter(|&b| b == b'\n').count(),
                byte - before.rfind('\n').map_or(0, |i| i + 1),
            )
        };
        let start = cursor(selection.start);
        let end = cursor(selection.end);
        let pre_start = cursor(preedit.start);
        let pre_end = cursor(preedit.end);
        let mut left = content.left;
        let mut top = content.top.saturating_sub(scroll_y.max(0));
        let height = style.line_height();
        if let Some((byte, ink)) = caret {
            let cur = cursor(byte);
            let pos = caret_xy.or_else(|| {
                self.buffer.layout_runs().find_map(|run| {
                    run.cursor_position(&cur)
                        .map(|x| (x.round() as i32, run.line_top.round() as i32))
                })
            });
            if let Some((x, y)) = pos {
                left -= (x + 1 - (clip.right - left)).max(0);
                let visible_h = (clip.bottom - content.top).max(height);
                let mut sy = scroll_y.max(0);
                if y < sy {
                    sy = y;
                } else if y + height > sy + visible_h {
                    sy = y + height - visible_h;
                }
                top = content.top.saturating_sub(sy);
                scene.rect(Rect::new(left + x, top + y + 3, 1, height - 6), clip, ink);
            }
        }
        for line in self.buffer.layout_runs() {
            let y = top + line.line_top.round() as i32;
            if y >= clip.bottom {
                break;
            }
            if y + height <= clip.top {
                continue;
            }
            if !selection.is_empty() && line.line_i >= start.line && line.line_i <= end.line {
                let mut tint = caret.map_or(style.color, |(_, c)| c);
                tint.3 = 56;
                for (x, w) in line.highlight(start, end) {
                    scene.rect(
                        Rect::new(left + x.round() as i32, y, w.ceil() as i32, height),
                        clip,
                        tint,
                    );
                }
            }
            if !preedit.is_empty() && line.line_i >= pre_start.line && line.line_i <= pre_end.line {
                let ink = caret.map_or(style.color, |(_, c)| c);
                for (x, w) in line.highlight(pre_start, pre_end) {
                    scene.rect(
                        Rect::new(
                            left + x.round() as i32,
                            y + height.saturating_sub(3),
                            w.ceil().max(1.0) as i32,
                            1,
                        ),
                        clip,
                        ink,
                    );
                }
            }
            self.masks
                .draw(&mut self.fonts, scene, &line, left, top, style, clip, false)?;
        }
        Ok(())
    }

    pub(crate) fn measure(
        &mut self,
        text: &str,
        style: TextStyle,
        width: Option<i32>,
    ) -> (i32, i32) {
        self.shape(text, style, width);
        let mut size = (0, style.line_height());
        for run in self.buffer.layout_runs() {
            size.0 = size.0.max(run.line_w.ceil() as i32);
            size.1 = (run.line_top + run.line_height).ceil() as i32;
            if width.is_none() {
                break;
            }
        }
        size
    }

    pub fn new(font: &[u8], family: &str) -> io::Result<Self> {
        Self::with_fallbacks(font, family, &[])
    }
    /// Load caller-provided fallback fonts into this engine's private database.
    pub fn with_fallbacks(font: &[u8], family: &str, fallbacks: &[&[u8]]) -> io::Result<Self> {
        let mut db = cosmic_text::fontdb::Database::new();
        db.load_font_data(font.to_vec());
        if !db
            .faces()
            .any(|face| face.families.iter().any(|(name, _)| name == family))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "requested font family missing",
            ));
        }
        for data in fallbacks {
            let count = db.faces().count();
            db.load_font_data(data.to_vec());
            if count == db.faces().count() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid fallback font",
                ));
            }
        }
        Ok(Self {
            identity: Arc::new(()),
            fonts: FontSystem::new_with_locale_and_db("en-US".into(), db),
            family: family.into(),
            buffer: Buffer::new_empty(Metrics::new(16.0, 24.0)),
            checkmark: None,
            masks: Masks {
                scaler: SwashCache::new(),
                entries: HashMap::new(),
                bytes: 0,
            },
        })
    }

    pub(crate) fn append_text(
        &mut self,
        scene: &mut Scene,
        text: &str,
        style: TextStyle,
        content: Rect,
        clip: Rect,
    ) -> io::Result<()> {
        self.append_line(scene, text, style, content, clip, LineKind::Label)
            .map(|_| ())
    }

    pub(crate) fn append_centered(
        &mut self,
        scene: &mut Scene,
        text: &str,
        style: TextStyle,
        content: Rect,
        clip: Rect,
    ) -> io::Result<()> {
        self.append_line(scene, text, style, content, clip, LineKind::Centered)
            .map(|_| ())
    }

    /// Right-align the value and return the left edge for label clipping.
    pub(crate) fn append_readout(
        &mut self,
        scene: &mut Scene,
        text: &str,
        style: TextStyle,
        content: Rect,
        clip: Rect,
    ) -> io::Result<i32> {
        self.append_line(scene, text, style, content, clip, LineKind::Readout)
    }

    pub(crate) fn append_field(
        &mut self,
        scene: &mut Scene,
        text: &str,
        style: TextStyle,
        content: Rect,
        clip: Rect,
        caret: Option<(usize, Color)>,
    ) -> io::Result<()> {
        self.append_line(scene, text, style, content, clip, LineKind::Field(caret))
            .map(|_| ())
    }

    fn append_line(
        &mut self,
        scene: &mut Scene,
        text: &str,
        style: TextStyle,
        content: Rect,
        clip: Rect,
        kind: LineKind,
    ) -> io::Result<i32> {
        let Some(clip) = clip.intersect(content) else {
            return Ok(content.right);
        };
        self.shape(text, style, None);
        // Measure the caret and draw the line from the same shaping pass.
        let caret = if let LineKind::Field(Some((offset, ink))) = kind {
            let x = self
                .buffer
                .cursor_position(&Cursor::new(0, offset))
                .map_or(0.0, |(x, _)| x);
            Some((x.round() as i32, ink))
        } else {
            None
        };
        let room = clip.right.saturating_sub(content.left).saturating_sub(1);
        let shift = caret.map_or(0, |(x, _)| x.saturating_sub(room).max(0));
        let mut origin = content.left.saturating_sub(shift);
        if let Some(line) = self.buffer.layout_runs().next() {
            if matches!(kind, LineKind::Readout) {
                origin = content.right.saturating_sub(line.line_w.ceil() as i32);
            } else if matches!(kind, LineKind::Centered) {
                let extra = content
                    .right
                    .saturating_sub(content.left)
                    .saturating_sub(line.line_w.ceil() as i32);
                origin = content.left.saturating_add(extra.max(0) / 2);
            } else if line.rtl && shift == 0 {
                let line_w = line.line_w.ceil() as i32;
                let box_w = content.right.saturating_sub(content.left);
                if line_w < box_w {
                    origin = content.right.saturating_sub(line_w);
                }
            }
            self.masks.draw(
                &mut self.fonts,
                scene,
                &line,
                origin,
                content.top,
                style,
                clip,
                !matches!(kind, LineKind::Field(_)),
            )?;
        }
        if let Some((x, color)) = caret {
            let bounds = Rect::new(
                origin.saturating_add(x),
                content.top.saturating_add(3),
                1,
                i32::from(style.size.max(1)) + 2,
            );
            scene.rect(bounds, clip, color);
        }
        Ok(origin)
    }
}

impl Masks {
    fn draw(
        &mut self,
        fonts: &mut FontSystem,
        scene: &mut Scene,
        line: &cosmic_text::LayoutRun<'_>,
        origin: i32,
        top: i32,
        style: TextStyle,
        clip: Rect,
        strict: bool,
    ) -> io::Result<()> {
        for glyph in line.glyphs {
            if glyph.glyph_id == 0 && strict {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "font is missing a glyph",
                ));
            }
            let glyph = glyph.physical((origin as f32, top as f32 + line.line_y), 1.0);
            if let Some(mask) = self.get(fonts, glyph.cache_key)? {
                let bounds = Rect::new(
                    glyph.x.saturating_add(mask.left),
                    glyph.y.saturating_sub(mask.top),
                    mask.width as i32,
                    mask.height as i32,
                );
                scene.mask(bounds, clip, style.color, mask.coverage);
            }
        }
        Ok(())
    }

    fn get(&mut self, fonts: &mut FontSystem, key: CacheKey) -> io::Result<Option<Mask>> {
        if let Some(mask) = self.entries.get(&key) {
            return Ok(mask.clone());
        }
        let mask = if let Some(image) = self.scaler.get_image_uncached(fonts, key) {
            if image.content != SwashContent::Mask {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "expected grayscale glyph coverage",
                ));
            }
            let p = image.placement;
            Some(Mask {
                left: p.left,
                top: p.top,
                width: p.width,
                height: p.height,
                coverage: image.data.into(),
            })
        } else {
            None
        };
        let bytes = mask.as_ref().map_or(0, |mask| mask.coverage.len());
        if bytes <= MASK_BYTES {
            if self.entries.len() >= MASK_ENTRIES || self.bytes + bytes > MASK_BYTES {
                self.entries.clear();
                self.bytes = 0;
            }
            self.entries.insert(key, mask.clone());
            self.bytes += bytes;
        }
        Ok(mask)
    }
}

#[cfg(test)]
#[path = "../examples/shared/arabic.rs"]
mod arabic_fixture;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Color, Column, Label, Ui, scene::Paint};

    #[test]
    fn checkbox_mark_is_lazy_shared_and_released_with_its_owners() {
        use crate::{Checkbox, Theme};
        let font = include_bytes!(
            "../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        );
        let mut text = TextEngine::new(font, "IBM Plex Sans").unwrap();
        let mut ui = Ui::default();
        let theme = Theme::dark();
        let ink = Color::rgb(19, 24, 41);
        let accent = Color::rgb(238, 190, 120);
        let mut paint = |checked| {
            ui.set_view(
                Column::new("test", Rect::new(0, 0, 180, 30))
                    .theme(theme)
                    .checkbox(Checkbox::new("one", "Choice", checked).accent(accent, ink)),
            );
            let mut scene = Scene::default();
            text.append_ui(&mut scene, &ui).unwrap();
            scene
        };
        let unchecked = paint(false);
        assert!(!unchecked.paint.iter().any(|paint| matches!(paint,
            Paint::Mask { color, .. } if *color == ink)));
        assert!(text.checkmark.is_none());

        let mut check = || {
            ui.set_view(
                Column::new("test", Rect::new(0, 0, 180, 30))
                    .theme(theme)
                    .checkbox(Checkbox::new("one", "Choice", true).accent(accent, ink))
                    .checkbox(Checkbox::new("two", "Clipped", true)),
            );
            let mut scene = Scene::default();
            text.append_ui(&mut scene, &ui).unwrap();
            scene
        };
        let first = check();
        let second = check();
        let mask = |scene: &Scene| {
            scene
                .paint
                .iter()
                .find_map(|paint| match paint {
                    Paint::Mask {
                        color, coverage, ..
                    } if *color == ink => Some(Arc::clone(coverage)),
                    _ => None,
                })
                .unwrap()
        };
        assert!(matches!(first.paint[0], Paint::Rounded { color, .. } if color == accent));
        let shared = mask(&first);
        assert!(Arc::ptr_eq(&shared, &mask(&second)));
        assert_eq!(shared.len(), 144);
        assert!(shared.contains(&255));
        assert!(shared.iter().any(|&value| value > 0 && value < 255));
        assert!(text.masks.entries.len() <= MASK_ENTRIES && text.masks.bytes <= MASK_BYTES);
        eprintln!(
            "checkmark payload={} bytes, glyph_entries={}, glyph_payload_bytes={}",
            shared.len(),
            text.masks.entries.len(),
            text.masks.bytes
        );
        let weak = Arc::downgrade(&shared);
        drop((shared, first, second, text));
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn long_field_keeps_caret_inside_clip_and_reuses_masks() {
        let font = include_bytes!(
            "../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        );
        let mut text = TextEngine::new(font, "IBM Plex Sans").unwrap();
        let mut ui = Ui::default();
        let accent = Color::rgb(70, 50, 190);
        ui.set_view(
            Column::new("test", Rect::new(0, 0, 82, 66)).text_input(
                crate::TextInput::new("name", "Name", "A very long display name ending in é")
                    .focus_color(accent),
            ),
        );
        ui.dispatch(crate::Input::Key(crate::Key::Tab, crate::KeyState::Down));
        let mut first = Scene::default();
        text.append_ui(&mut first, &ui).unwrap();
        let Some(Paint::Solid(caret, ink)) = first.paint.last() else {
            panic!("expected static caret");
        };
        assert_eq!(*ink, accent);
        assert_eq!(caret.edges()[0], 73);
        assert_eq!(caret.edges()[2], 74);
        let field_mask = |scene: &Scene| {
            scene
                .paint
                .iter()
                .find_map(|paint| match paint {
                    Paint::Mask { clip, coverage, .. } if clip.edges() == [8, 36, 74, 60] => {
                        Some(Arc::clone(coverage))
                    }
                    _ => None,
                })
                .unwrap()
        };
        let first_mask = field_mask(&first);
        let entries = text.masks.entries.len();
        let bytes = text.masks.bytes;
        let mut redraw = Scene::default();
        text.append_ui(&mut redraw, &ui).unwrap();
        assert!(Arc::ptr_eq(&first_mask, &field_mask(&redraw)));
        assert_eq!(text.masks.entries.len(), entries);
        assert_eq!(text.masks.bytes, bytes);
        eprintln!("long text field: glyph_entries={entries} glyph_payload_bytes={bytes}");
    }

    #[test]
    fn drag_reuses_label_and_digit_masks_on_the_return_trip() {
        use crate::{Input, Slider};
        let font = include_bytes!(
            "../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        );
        let mut text = TextEngine::new(font, "IBM Plex Sans").unwrap();
        let mut ui = Ui::default();
        let view = |value| {
            Column::new("audio", Rect::new(0, 0, 226, 56)).slider(Slider::new(
                "volume",
                "Volume",
                value,
                0..=100,
                5,
            ))
        };
        ui.set_view(view(0));
        ui.dispatch(Input::PointerDown { x: 13, y: 40 });
        let mut first = Scene::default();
        text.append_ui(&mut first, &ui).unwrap();
        let label = |scene: &Scene| {
            scene
                .paint
                .iter()
                .rev()
                .find_map(|paint| match paint {
                    Paint::Mask { coverage, .. } => Some(Arc::clone(coverage)),
                    _ => None,
                })
                .unwrap()
        };
        let original = label(&first);
        let mut updates = 0;
        let mut peak_commands = 0;
        let mut warm = None;
        for x in (13..=213).chain((13..=213).rev()) {
            let Some(id) = ui.dispatch(Input::PointerMove { x, y: 40 }) else {
                continue;
            };
            ui.set_view(view(ui.slider_change(id).unwrap()));
            let mut scene = Scene::default();
            text.append_ui(&mut scene, &ui).unwrap();
            assert!(Arc::ptr_eq(&original, &label(&scene)));
            peak_commands = peak_commands.max(scene.paint.len());
            updates += 1;
            let usage = (text.masks.entries.len(), text.masks.bytes);
            if updates == 20 {
                warm = Some(usage);
            }
            if let Some(expected) = warm {
                assert_eq!(usage, expected);
            }
        }
        assert_eq!(updates, 40);
        assert!(text.checkmark.is_none());
        eprintln!(
            "slider moves=402 updates={updates} peak_commands={peak_commands} glyph_entries={} glyph_payload_bytes={}",
            text.masks.entries.len(),
            text.masks.bytes
        );
    }

    #[test]
    fn repeated_labels_share_masks_and_eviction_preserves_committed_scene() {
        let font = include_bytes!(
            "../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        );
        let mut text = TextEngine::new(font, "IBM Plex Sans").unwrap();
        let mut ui = Ui::default();
        let update = |ui: &mut Ui, count| {
            ui.set_view(
                Column::new("test", Rect::new(0, 0, 200, 80))
                    .label(Label::new(
                        "label",
                        "Stable label",
                        TextStyle::new(20, Color::rgb(0, 0, 0)),
                    ))
                    .label(Label::new(
                        "count",
                        format!("{count}"),
                        TextStyle::new(20, Color::rgb(0, 0, 0)),
                    )),
            );
        };
        update(&mut ui, 0);
        let mut first = Scene::default();
        text.append_ui(&mut first, &ui).unwrap();
        let Paint::Mask {
            coverage: original, ..
        } = &first.paint[0]
        else {
            panic!("expected glyph")
        };
        for count in 1..=40 {
            update(&mut ui, count);
            let mut next = Scene::default();
            text.append_ui(&mut next, &ui).unwrap();
            let Paint::Mask {
                coverage: reused, ..
            } = &next.paint[0]
            else {
                panic!("expected glyph")
            };
            assert!(Arc::ptr_eq(original, reused));
        }
        eprintln!(
            "40 updates: glyph_entries={} glyph_payload_bytes={}",
            text.masks.entries.len(),
            text.masks.bytes
        );
        for size in 1..=70 {
            let mut scene = Scene::default();
            text.append_text(
                &mut scene,
                "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
                TextStyle::new(size, Color::rgb(0, 0, 0)),
                Rect::new(0, 0, 2000, 120),
                Rect::new(0, 0, 2000, 120),
            )
            .unwrap();
            assert!(text.masks.entries.len() <= MASK_ENTRIES && text.masks.bytes <= MASK_BYTES);
        }
        assert_eq!(
            Arc::strong_count(original),
            1,
            "eviction released the cache reference"
        );
        let weak = Arc::downgrade(original);
        drop(first);
        assert!(
            weak.upgrade().is_none(),
            "scene released the last reference"
        );
    }

    #[test]
    fn arabic_fallback_shaping_clipping_audit_and_memory_accounting() {
        use super::arabic_fixture as arabic;

        let proc_mem = || -> String {
            #[cfg(target_os = "linux")]
            {
                std::fs::read_to_string("/proc/self/status")
                    .unwrap_or_default()
                    .lines()
                    .filter(|l| l.starts_with("VmHWM:") || l.starts_with("VmRSS:"))
                    .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
                    .collect::<Vec<_>>()
                    .join(" | ")
            }
            #[cfg(not(target_os = "linux"))]
            {
                String::from("n/a")
            }
        };

        let mem_before = proc_mem();
        let (mut text, font_bytes) = arabic::text_engine().expect("external Arabic fixture font");
        assert_eq!(font_bytes, 844_676);
        let mem_loaded = proc_mem();

        let res = arabic::prepare_scenes(&mut text).expect("prepare Arabic fixture scenes");
        let (mask_entries, mask_bytes) = text.mask_usage();
        assert!(mask_entries > 0 && mask_entries <= MASK_ENTRIES);
        assert!(mask_bytes > 0 && mask_bytes <= MASK_BYTES);

        // Confirm the prior 460px screenshot bottom border clipping was expected parent-padding
        // viewport clipping (root Column 460px with 20px padding -> content bottom 440px vs Card
        // layout bottom 442px, overflowing by 2px), NOT a layout or rendering defect, and that
        // the fitted 500px viewport keeps the entire Card border unclipped.
        assert!(
            res.prior_card_layout_bottom > res.prior_card_visible_bottom,
            "expected prior 460px viewport content clip ({}) to clip Card bottom ({})",
            res.prior_card_visible_bottom,
            res.prior_card_layout_bottom
        );
        assert_eq!(res.prior_card_visible_bottom, arabic::PRIOR_HEIGHT - 20);
        assert!(
            res.fitted_card_layout_bottom <= arabic::HEIGHT as i32 - 20,
            "expected Card layout bottom ({}) to fit cleanly inside 500px padded content",
            res.fitted_card_layout_bottom
        );
        assert_eq!(
            res.fitted_card_visible_bottom,
            res.fitted_card_layout_bottom
        );

        #[cfg(feature = "cpu-headless")]
        {
            let mut surface = crate::CpuSurface::new(arabic::WIDTH, arabic::HEIGHT).unwrap();
            surface.render(&res.light);
            let mut light_ppm = Vec::new();
            surface.write_ppm(&mut light_ppm).unwrap();

            surface.render(&res.light);
            let mut repeat_ppm = Vec::new();
            surface.write_ppm(&mut repeat_ppm).unwrap();
            assert_eq!(
                light_ppm, repeat_ppm,
                "Arabic CPU capture must be byte-deterministic"
            );

            surface.render(&res.dark);
            let mut dark_ppm = Vec::new();
            surface.write_ppm(&mut dark_ppm).unwrap();
            assert_ne!(light_ppm, dark_ppm);

            if let Some(dir) = std::env::var_os("LUTARA_ARABIC_CAPTURE_DIR") {
                let dir = std::path::Path::new(&dir);
                std::fs::create_dir_all(dir).unwrap();
                std::fs::write(dir.join("arabic-fallback-light.ppm"), &light_ppm).unwrap();
                std::fs::write(dir.join("arabic-fallback-dark.ppm"), &dark_ppm).unwrap();
            }
        }

        let prior_bottom = res.prior_card_layout_bottom;
        let fitted_bottom = res.fitted_card_layout_bottom;
        let mem_rendered = proc_mem();
        drop((res, text));
        let mem_dropped = proc_mem();
        eprintln!(
            "arabic_audit font_bytes={font_bytes} glyph_entries={mask_entries} glyph_bytes={mask_bytes} prior_card_layout_bottom={prior_bottom} fitted_card_layout_bottom={fitted_bottom}"
        );
        eprintln!(
            "arabic_mem before=[{mem_before}] loaded=[{mem_loaded}] rendered=[{mem_rendered}] dropped=[{mem_dropped}]"
        );
    }
}
