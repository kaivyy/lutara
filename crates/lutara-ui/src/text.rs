use std::collections::HashMap;
use std::io;
use std::sync::Arc;

use cosmic_text::{
    Attrs, Buffer, CacheKey, Cursor, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent,
};

use crate::core::{RectExt, SceneExt, TextStyleExt};
use crate::{Color, Rect, Scene, TextStyle};

// Bound retained mask payload and map entries independently. The current scene
// may keep masks alive after eviction until it is replaced.
pub(crate) const MASK_BYTES: usize = 256 * 1024;
pub(crate) const MASK_ENTRIES: usize = 512;
pub(crate) const VECTOR_ICON_CACHE_CAP: usize = 64;
pub(crate) const VECTOR_ICON_MAX_BYTES: usize = 128 * 1024;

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
    rasterizations: u64,
    evictions: u64,
}

type VectorIconKey = (u64, u16, u16, u16, u16);

const MEASURE_CACHE_CAP: usize = 512;
const MEASURE_CACHE_MAX_BYTES: usize = 64 * 1024;
const LINE_CACHE_CAP: usize = 512;
const LINE_CACHE_MAX_BYTES: usize = 256 * 1024;
const CHART_MASK_CAP: usize = 64;
const CHART_MASK_MAX_BYTES: usize = 1024 * 1024;

pub(crate) type ChartMask = (i32, i32, i32, i32, Arc<[u8]>);

struct CachedChartMask {
    w_in: usize,
    h_in: usize,
    ox: i32,
    oy: i32,
    w: i32,
    h: i32,
    cov: Arc<[u8]>,
}

#[derive(Clone, Copy)]
struct CachedGlyph {
    key: CacheKey,
    dx: i32,
    dy: i32,
    glyph_id: u16,
}

struct CachedLine {
    family: Box<str>,
    text: Box<str>,
    size: u8,
    line_height_px: Option<u8>,
    weight: u16,
    italic: bool,
    scale_bits: u32,
    line_w: i32,
    rtl: bool,
    glyphs: Box<[CachedGlyph]>,
}

impl CachedLine {
    fn approx_bytes(&self) -> usize {
        self.family.len()
            + self.text.len()
            + self.glyphs.len() * std::mem::size_of::<CachedGlyph>()
            + std::mem::size_of::<Self>()
    }
}

struct CachedMeasure {
    family: Box<str>,
    text: Box<str>,
    size: u8,
    line_height_px: Option<u8>,
    weight: u16,
    italic: bool,
    width: Option<i32>,
    result: (i32, i32),
}

impl CachedMeasure {
    fn approx_bytes(&self) -> usize {
        self.family.len() + self.text.len() + std::mem::size_of::<Self>()
    }
}

fn text_cache_hash(
    family: &str,
    text: &str,
    size: u8,
    line_height_px: Option<u8>,
    weight: u16,
    italic: bool,
    extra: u64,
) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |bytes: &[u8]| {
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    mix(family.as_bytes());
    mix(text.as_bytes());
    mix(&[size, line_height_px.unwrap_or(0), u8::from(italic)]);
    mix(&weight.to_le_bytes());
    mix(&extra.to_le_bytes());
    h
}

/// Shared shaping and grayscale rasterization for explicitly loaded fonts.
pub struct TextEngine {
    pub(crate) identity: Arc<()>,
    fonts: FontSystem,
    family: String,
    buffer: Buffer,
    scale: f32,
    masks: Masks,
    measure_cache: HashMap<u64, CachedMeasure>,
    measure_cache_bytes: usize,
    line_cache: HashMap<u64, CachedLine>,
    line_cache_bytes: usize,
    chart_masks: HashMap<(u64, u64), CachedChartMask>,
    chart_mask_bytes: usize,
    pub(crate) checkmark: Option<Arc<[u8]>>,
    pub(crate) icons: HashMap<(crate::IconKind, u16), Arc<[u8]>>,
    pub(crate) vector_icons: HashMap<VectorIconKey, Arc<[u8]>>,
    pub(crate) vector_icon_bytes: usize,
}

enum LineKind {
    Label,
    Readout,
    Centered,
    Field {
        caret: Option<(usize, Color)>,
        align: crate::TextAlign,
    },
}

impl TextEngine {
    /// Set the physical glyph rasterization scale (clamped to `0.5..=4.0`).
    /// Logical layout, wrapping, and caret geometry remain invariant at scale 1.0.
    pub fn set_scale(&mut self, scale: f32) {
        let next = if scale.is_finite() && scale > 0.0 {
            scale.clamp(0.5, 4.0)
        } else {
            1.0
        };
        if next.to_bits() != self.scale.to_bits() {
            self.scale = next;
            self.line_cache.clear();
            self.line_cache_bytes = 0;
        }
    }

    pub(crate) fn get_chart_mask(
        &self,
        key: (u64, u64),
        w_in: usize,
        h_in: usize,
    ) -> Option<ChartMask> {
        self.chart_masks.get(&key).and_then(|c| {
            if c.w_in == w_in && c.h_in == h_in {
                Some((c.ox, c.oy, c.w, c.h, Arc::clone(&c.cov)))
            } else {
                None
            }
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn insert_chart_mask(
        &mut self,
        key: (u64, u64),
        w_in: usize,
        h_in: usize,
        ox: i32,
        oy: i32,
        w: i32,
        h: i32,
        cov: Arc<[u8]>,
    ) {
        let bytes = cov.len();
        if bytes > CHART_MASK_MAX_BYTES {
            return;
        }
        if self.chart_masks.len() >= CHART_MASK_CAP
            || self.chart_mask_bytes.saturating_add(bytes) > CHART_MASK_MAX_BYTES
        {
            self.chart_masks.clear();
            self.chart_mask_bytes = 0;
        }
        if let Some(prev) = self.chart_masks.insert(
            key,
            CachedChartMask {
                w_in,
                h_in,
                ox,
                oy,
                w,
                h,
                cov,
            },
        ) {
            self.chart_mask_bytes = self.chart_mask_bytes.saturating_sub(prev.cov.len());
        }
        self.chart_mask_bytes = self.chart_mask_bytes.saturating_add(bytes);
    }

    /// Release cached shaping, measurement, and glyph-mask data according to idle rest tier.
    pub fn trim_idle(&mut self, tier: lutara_core::RestTier) {
        match tier {
            lutara_core::RestTier::Active => {}
            lutara_core::RestTier::TrimUnused => {
                self.measure_cache.shrink_to_fit();
                self.line_cache.shrink_to_fit();
                self.chart_masks.shrink_to_fit();
            }
            lutara_core::RestTier::GiveBackUnused => {
                self.measure_cache.clear();
                self.measure_cache.shrink_to_fit();
                self.measure_cache_bytes = 0;
                self.line_cache.clear();
                self.line_cache.shrink_to_fit();
                self.line_cache_bytes = 0;
                self.chart_masks.clear();
                self.chart_masks.shrink_to_fit();
                self.chart_mask_bytes = 0;
            }
            lutara_core::RestTier::GiveBackAll => {
                self.measure_cache.clear();
                self.measure_cache.shrink_to_fit();
                self.measure_cache_bytes = 0;
                self.line_cache.clear();
                self.line_cache.shrink_to_fit();
                self.line_cache_bytes = 0;
                self.chart_masks.clear();
                self.chart_masks.shrink_to_fit();
                self.chart_mask_bytes = 0;
                self.masks.entries.clear();
                self.masks.entries.shrink_to_fit();
                self.masks.bytes = 0;
                self.vector_icons.clear();
                self.vector_icons.shrink_to_fit();
                self.vector_icon_bytes = 0;
                self.icons.clear();
                self.icons.shrink_to_fit();
                self.checkmark = None;
            }
        }
    }

    /// Current physical glyph rasterization scale.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Current glyph mask cache usage: `(entries, payload_bytes, rasterizations, evictions)`.
    pub fn mask_stats(&self) -> (usize, usize, u64, u64) {
        (
            self.masks.entries.len(),
            self.masks.bytes,
            self.masks.rasterizations,
            self.masks.evictions,
        )
    }

    /// Current custom vector-icon mask cache usage: `(entries, payload_bytes)`.
    pub fn vector_icon_stats(&self) -> (usize, usize) {
        (self.vector_icons.len(), self.vector_icon_bytes)
    }

    /// Default primary font family configured for this engine.
    pub fn default_family(&self) -> &str {
        &self.family
    }

    /// Load an additional caller-provided TrueType/OpenType font into this engine
    /// at runtime (for example serif, monospace, display, or bold/italic faces)
    /// without bundling extra fonts into Lutara. Returns the newly added family names.
    pub fn load_font(&mut self, data: &[u8]) -> io::Result<Vec<String>> {
        let db = self.fonts.db_mut();
        let before = db.faces().count();
        db.load_font_data(data.to_vec());
        if db.faces().count() == before {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid font data",
            ));
        }
        self.measure_cache.clear();
        self.measure_cache_bytes = 0;
        self.line_cache.clear();
        self.line_cache_bytes = 0;
        let mut added = Vec::new();
        for face in db.faces().skip(before) {
            for (name, _) in &face.families {
                if !added.contains(name) {
                    added.push(name.clone());
                }
            }
        }
        Ok(added)
    }

    /// List all font family names currently loaded in this engine.
    pub fn loaded_families(&self) -> Vec<String> {
        let mut names = Vec::new();
        for face in self.fonts.db().faces() {
            for (name, _) in &face.families {
                if !names.contains(name) {
                    names.push(name.clone());
                }
            }
        }
        names
    }

    pub(crate) fn mask_usage(&self) -> (usize, usize) {
        (self.masks.entries.len(), self.masks.bytes)
    }
    fn shape(&mut self, runs: &[crate::TextRun], text: &str, style: TextStyle, width: Option<i32>) {
        let size = f32::from(style.size.max(1));
        let line_h = style.line_height() as f32;
        self.buffer.set_metrics(Metrics::new(size, line_h));
        self.buffer.set_wrap(if width.is_some() {
            cosmic_text::Wrap::WordOrGlyph
        } else {
            cosmic_text::Wrap::None
        });
        self.buffer.set_size(width.map(|n| n.max(1) as f32), None);
        let family = style.family.unwrap_or(&self.family);
        let attrs = Attrs::new()
            .family(Family::Name(family))
            .weight(cosmic_text::Weight(style.weight))
            .style(if style.italic {
                cosmic_text::Style::Italic
            } else {
                cosmic_text::Style::Normal
            });
        if runs.is_empty() {
            self.buffer.set_text(text, &attrs, Shaping::Advanced, None);
        } else {
            let spans = runs.iter().map(|run| {
                let mut span = attrs.clone();
                if let Some(weight) = run.style.weight {
                    span.weight = cosmic_text::Weight(weight);
                }
                if let Some(italic) = run.style.italic {
                    span.style = if italic {
                        cosmic_text::Style::Italic
                    } else {
                        cosmic_text::Style::Normal
                    };
                }
                if let Some(Color(r, g, b, a)) = run.style.color {
                    span.color_opt = Some(cosmic_text::Color::rgba(r, g, b, a));
                }
                (&text[run.range.clone()], span)
            });
            self.buffer
                .set_rich_text(spans, &attrs, Shaping::Advanced, None);
        }
        self.buffer.shape_until_scroll(&mut self.fonts, false);
    }
    #[cfg(test)]
    pub(crate) fn positions(
        &mut self,
        text: &str,
        style: TextStyle,
        width: Option<i32>,
    ) -> Vec<(usize, i32, i32, bool)> {
        self.styled_positions(&[], text, style, width)
    }
    pub(crate) fn styled_positions(
        &mut self,
        spans: &[crate::TextRun],
        text: &str,
        style: TextStyle,
        width: Option<i32>,
    ) -> Vec<(usize, i32, i32, bool)> {
        use unicode_segmentation::UnicodeSegmentation;
        self.shape(spans, text, style, width);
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
        runs: &[crate::TextRun],
    ) -> io::Result<()> {
        let Some(clip) = clip.intersect(content) else {
            return Ok(());
        };
        self.shape(
            runs,
            text,
            style,
            wrap.then_some(content.right() - content.left()),
        );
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
        let mut left = content.left();
        let mut top = content.top().saturating_sub(scroll_y.max(0));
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
                left -= (x + 1 - (clip.right() - left)).max(0);
                let visible_h = (clip.bottom() - content.top()).max(height);
                let mut sy = scroll_y.max(0);
                if y < sy {
                    sy = y;
                } else if y + height > sy + visible_h {
                    sy = y + height - visible_h;
                }
                top = content.top().saturating_sub(sy);
                scene.rect(Rect::new(left + x, top + y + 3, 1, height - 6), clip, ink);
            }
        }
        for line in self.buffer.layout_runs() {
            let y = top + line.line_top.round() as i32;
            if y >= clip.bottom() {
                break;
            }
            if y + height <= clip.top() {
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
            self.masks.draw(
                &mut self.fonts,
                scene,
                &line,
                left,
                top,
                self.scale,
                style,
                clip,
                false,
            )?;
        }
        Ok(())
    }

    pub fn measure(&mut self, text: &str, style: TextStyle, width: Option<i32>) -> (i32, i32) {
        let family_str = style.family.unwrap_or(&self.family);
        let can_cache = text.len() <= 96 && family_str.len() <= 96;
        let hash = if can_cache {
            let extra = width.map_or(u64::MAX, |w| w as u32 as u64);
            let h = text_cache_hash(
                family_str,
                text,
                style.size,
                style.line_height_px,
                style.weight,
                style.italic,
                extra,
            );
            if let Some(hit) = self.measure_cache.get(&h)
                && hit.size == style.size
                && hit.line_height_px == style.line_height_px
                && hit.weight == style.weight
                && hit.italic == style.italic
                && hit.width == width
                && hit.family.as_ref() == family_str
                && hit.text.as_ref() == text
            {
                return hit.result;
            }
            h
        } else {
            0
        };
        self.shape(&[], text, style, width);
        let mut size = (0, style.line_height());
        for run in self.buffer.layout_runs() {
            size.0 = size.0.max(run.line_w.ceil() as i32);
            size.1 = (run.line_top + run.line_height).ceil() as i32;
            if width.is_none() {
                break;
            }
        }
        if can_cache {
            let family: Box<str> = style.family.unwrap_or(&self.family).into();
            let entry = CachedMeasure {
                family,
                text: text.into(),
                size: style.size,
                line_height_px: style.line_height_px,
                weight: style.weight,
                italic: style.italic,
                width,
                result: size,
            };
            let entry_bytes = entry.approx_bytes();
            if entry_bytes <= MEASURE_CACHE_MAX_BYTES {
                if self.measure_cache.len() >= MEASURE_CACHE_CAP
                    || self.measure_cache_bytes.saturating_add(entry_bytes)
                        > MEASURE_CACHE_MAX_BYTES
                {
                    self.measure_cache.clear();
                    self.measure_cache_bytes = 0;
                }
                if let Some(prev) = self.measure_cache.insert(hash, entry) {
                    self.measure_cache_bytes =
                        self.measure_cache_bytes.saturating_sub(prev.approx_bytes());
                }
                self.measure_cache_bytes = self.measure_cache_bytes.saturating_add(entry_bytes);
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
            scale: 1.0,
            measure_cache: HashMap::new(),
            measure_cache_bytes: 0,
            line_cache: HashMap::new(),
            line_cache_bytes: 0,
            chart_masks: HashMap::new(),
            chart_mask_bytes: 0,
            checkmark: None,
            icons: HashMap::new(),
            vector_icons: HashMap::new(),
            vector_icon_bytes: 0,
            masks: Masks {
                scaler: SwashCache::new(),
                entries: HashMap::new(),
                bytes: 0,
                rasterizations: 0,
                evictions: 0,
            },
        })
    }

    pub fn append_text(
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

    /// Paint single-line text horizontally centered inside `content`.
    pub fn append_text_centered(
        &mut self,
        scene: &mut Scene,
        text: &str,
        style: TextStyle,
        content: Rect,
        clip: Rect,
    ) -> io::Result<()> {
        self.append_centered(scene, text, style, content, clip)
    }

    /// Paint single-line text right-aligned inside `content`, returning its left edge.
    pub fn append_text_right(
        &mut self,
        scene: &mut Scene,
        text: &str,
        style: TextStyle,
        content: Rect,
        clip: Rect,
    ) -> io::Result<i32> {
        self.append_readout(scene, text, style, content, clip)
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
        self.append_field_aligned(
            scene,
            text,
            style,
            content,
            clip,
            caret,
            crate::TextAlign::Start,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn append_field_aligned(
        &mut self,
        scene: &mut Scene,
        text: &str,
        style: TextStyle,
        content: Rect,
        clip: Rect,
        caret: Option<(usize, Color)>,
        align: crate::TextAlign,
    ) -> io::Result<()> {
        self.append_line(
            scene,
            text,
            style,
            content,
            clip,
            LineKind::Field { caret, align },
        )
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
            return Ok(content.right());
        };
        let box_w = content.right().saturating_sub(content.left());
        let has_caret = matches!(kind, LineKind::Field { caret: Some(_), .. });
        let unit = (self.scale - 1.0).abs() <= f32::EPSILON;
        let family_len = style.family.unwrap_or(&self.family).len();
        let can_cache = unit && !has_caret && text.len() <= 64 && family_len <= 96;
        let cached_hash = if can_cache {
            let family = style.family.unwrap_or(&self.family);
            let scale_bits = self.scale.to_bits();
            let h = text_cache_hash(
                family,
                text,
                style.size,
                style.line_height_px,
                style.weight,
                style.italic,
                u64::from(scale_bits),
            );
            if let Some(hit) = self.line_cache.get(&h)
                && hit.size == style.size
                && hit.line_height_px == style.line_height_px
                && hit.weight == style.weight
                && hit.italic == style.italic
                && hit.scale_bits == scale_bits
                && hit.family.as_ref() == family
                && hit.text.as_ref() == text
            {
                let mut origin = content.left();
                let line_w = hit.line_w;
                if matches!(kind, LineKind::Readout) {
                    origin = content.right().saturating_sub(line_w);
                } else if matches!(kind, LineKind::Centered) {
                    origin = content
                        .left()
                        .saturating_add(box_w.saturating_sub(line_w).max(0) / 2);
                } else if let LineKind::Field { align, .. } = kind {
                    match align {
                        crate::TextAlign::Center => {
                            origin = content
                                .left()
                                .saturating_add(box_w.saturating_sub(line_w).max(0) / 2);
                        }
                        crate::TextAlign::End if line_w < box_w => {
                            origin = content.right().saturating_sub(line_w);
                        }
                        _ if hit.rtl && line_w < box_w => {
                            origin = content.right().saturating_sub(line_w);
                        }
                        _ => {}
                    }
                } else if hit.rtl && line_w < box_w {
                    origin = content.right().saturating_sub(line_w);
                }
                let strict = !matches!(kind, LineKind::Field { .. });
                for g in hit.glyphs.iter() {
                    if g.glyph_id == 0 && strict {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "font is missing a glyph",
                        ));
                    }
                    if let Some(mask) = self.masks.get(&mut self.fonts, g.key)? {
                        let bounds = Rect::new(
                            origin.saturating_add(g.dx).saturating_add(mask.left),
                            content.top().saturating_add(g.dy).saturating_sub(mask.top),
                            mask.width as i32,
                            mask.height as i32,
                        );
                        scene.mask(bounds, clip, style.color, mask.coverage);
                    }
                }
                return Ok(origin);
            }
            h
        } else {
            0
        };
        self.shape(&[], text, style, None);
        // Measure the caret and draw the line from the same shaping pass.
        let caret = if let LineKind::Field {
            caret: Some((offset, ink)),
            ..
        } = kind
        {
            let x = self
                .buffer
                .cursor_position(&Cursor::new(0, offset))
                .map_or(0.0, |(x, _)| x);
            Some((x.round() as i32, ink))
        } else {
            None
        };
        let room = clip
            .right()
            .saturating_sub(content.left())
            .saturating_sub(1);
        let shift = caret.map_or(0, |(x, _)| x.saturating_sub(room).max(0));
        let mut origin = content.left().saturating_sub(shift);
        if let Some(line) = self.buffer.layout_runs().next() {
            let line_w = line.line_w.ceil() as i32;
            if matches!(kind, LineKind::Readout) {
                origin = content.right().saturating_sub(line_w);
            } else if matches!(kind, LineKind::Centered) {
                let extra = box_w.saturating_sub(line_w);
                origin = content.left().saturating_add(extra.max(0) / 2);
            } else if let LineKind::Field { align, .. } = kind
                && shift == 0
            {
                match align {
                    crate::TextAlign::Center => {
                        let extra = box_w.saturating_sub(line_w);
                        origin = content.left().saturating_add(extra.max(0) / 2);
                    }
                    crate::TextAlign::End if line_w < box_w => {
                        origin = content.right().saturating_sub(line_w);
                    }
                    _ if line.rtl && line_w < box_w => {
                        origin = content.right().saturating_sub(line_w);
                    }
                    _ => {}
                }
            } else if line.rtl && shift == 0 && line_w < box_w {
                origin = content.right().saturating_sub(line_w);
            }
            if can_cache && !line.glyphs.iter().any(|g| g.color_opt.is_some()) {
                let family = style.family.unwrap_or(&self.family);
                let scale_bits = self.scale.to_bits();
                let mut cached = Vec::with_capacity(line.glyphs.len());
                for g in line.glyphs {
                    let phys = g.physical((0.0, line.line_y), 1.0);
                    cached.push(CachedGlyph {
                        key: phys.cache_key,
                        dx: phys.x,
                        dy: phys.y,
                        glyph_id: g.glyph_id,
                    });
                }
                let entry = CachedLine {
                    family: family.into(),
                    text: text.into(),
                    size: style.size,
                    line_height_px: style.line_height_px,
                    weight: style.weight,
                    italic: style.italic,
                    scale_bits,
                    line_w,
                    rtl: line.rtl,
                    glyphs: cached.into_boxed_slice(),
                };
                let entry_bytes = entry.approx_bytes();
                if entry_bytes <= LINE_CACHE_MAX_BYTES {
                    if self.line_cache.len() >= LINE_CACHE_CAP
                        || self.line_cache_bytes.saturating_add(entry_bytes) > LINE_CACHE_MAX_BYTES
                    {
                        self.line_cache.clear();
                        self.line_cache_bytes = 0;
                    }
                    if let Some(prev) = self.line_cache.insert(cached_hash, entry) {
                        self.line_cache_bytes =
                            self.line_cache_bytes.saturating_sub(prev.approx_bytes());
                    }
                    self.line_cache_bytes = self.line_cache_bytes.saturating_add(entry_bytes);
                }
            }
            self.masks.draw(
                &mut self.fonts,
                scene,
                &line,
                origin,
                content.top(),
                self.scale,
                style,
                clip,
                !matches!(kind, LineKind::Field { .. }),
            )?;
        } else if let LineKind::Field {
            align: crate::TextAlign::Center,
            ..
        } = kind
        {
            origin = content.left().saturating_add(box_w.max(0) / 2);
        } else if let LineKind::Field {
            align: crate::TextAlign::End,
            ..
        } = kind
        {
            origin = content.right().saturating_sub(1).max(content.left());
        }
        if let Some((x, color)) = caret {
            let bounds = Rect::new(
                origin.saturating_add(x),
                content.top().saturating_add(3),
                1,
                i32::from(style.size.max(1)) + 2,
            );
            scene.rect(bounds, clip, color);
        }
        Ok(origin)
    }
}

impl Masks {
    #[allow(clippy::too_many_arguments)]
    fn draw(
        &mut self,
        fonts: &mut FontSystem,
        scene: &mut Scene,
        line: &cosmic_text::LayoutRun<'_>,
        origin: i32,
        top: i32,
        scale: f32,
        style: TextStyle,
        clip: Rect,
        strict: bool,
    ) -> io::Result<()> {
        let native = (scale - 1.0).abs() > f32::EPSILON;
        for glyph in line.glyphs {
            if glyph.glyph_id == 0 && strict {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "font is missing a glyph",
                ));
            }
            let s = if native { scale } else { 1.0 };
            let ink = glyph.color_opt.map_or(style.color, |color| {
                let [r, g, b, a] = color.as_rgba();
                Color(r, g, b, a)
            });
            let glyph = glyph.physical((origin as f32 * s, (top as f32 + line.line_y) * s), s);
            if let Some(mask) = self.get(fonts, glyph.cache_key)? {
                let bounds = Rect::new(
                    glyph.x.saturating_add(mask.left),
                    glyph.y.saturating_sub(mask.top),
                    mask.width as i32,
                    mask.height as i32,
                );
                if native {
                    scene.scaled_mask(bounds, clip, scale, ink, mask.coverage);
                } else {
                    scene.mask(bounds, clip, ink, mask.coverage);
                }
            }
        }
        Ok(())
    }

    fn get(&mut self, fonts: &mut FontSystem, key: CacheKey) -> io::Result<Option<Mask>> {
        if let Some(mask) = self.entries.get(&key) {
            return Ok(mask.clone());
        }
        self.rasterizations += 1;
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
                self.evictions += 1;
            }
            self.entries.insert(key, mask.clone());
            self.bytes += bytes;
        }
        Ok(mask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Paint, scene_paint};
    use crate::{Color, Column, Label, Ui};

    #[test]
    fn checkbox_mark_is_lazy_shared_and_released_with_its_owners() {
        use crate::{Checkbox, Theme};
        let font = include_bytes!(
            "../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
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
        assert!(!scene_paint(&unchecked).iter().any(|paint| matches!(paint,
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
            scene_paint(scene)
                .iter()
                .find_map(|paint| match paint {
                    Paint::Mask {
                        color, coverage, ..
                    } if *color == ink => Some(Arc::clone(coverage)),
                    _ => None,
                })
                .unwrap()
        };
        assert!(matches!(scene_paint(&first)[0], Paint::Rounded { color, .. } if color == accent));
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
            "../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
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
        let Some(Paint::Solid(caret, ink)) = scene_paint(&first).last() else {
            panic!("expected static caret");
        };
        assert_eq!(*ink, accent);
        assert_eq!(caret.edges()[0], 73);
        assert_eq!(caret.edges()[2], 74);
        let field_mask = |scene: &Scene| {
            scene_paint(scene)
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
            "../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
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
            scene_paint(scene)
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
            peak_commands = peak_commands.max(scene_paint(&scene).len());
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
            "../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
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
        } = &scene_paint(&first)[0]
        else {
            panic!("expected glyph")
        };
        for count in 1..=40 {
            update(&mut ui, count);
            let mut next = Scene::default();
            text.append_ui(&mut next, &ui).unwrap();
            let Paint::Mask {
                coverage: reused, ..
            } = &scene_paint(&next)[0]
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
    fn hidpi_scale_rasterizes_native_masks_while_keeping_layout_and_cache_bounded() {
        let font = include_bytes!(
            "../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        );
        let mut text = TextEngine::new(font, "IBM Plex Sans").unwrap();
        let mut ui = Ui::default();
        ui.set_view(
            Column::new("dpi", Rect::new(0, 0, 320, 140))
                .label(Label::themed("head", "Lutara Typography").tone(crate::LabelTone::Heading))
                .password_input(crate::PasswordInput::new("pw", "Secret", "hunter2")),
        );
        let logical_bounds: Vec<_> = ui.semantics().map(|n| n.bounds).collect();
        let mut prev_height = 0i32;
        let mut baseline_count = 0usize;
        let mut baseline_left = 0i32;
        for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
            text.set_scale(scale);
            assert!((text.scale() - scale).abs() <= f32::EPSILON);
            let mut scene = Scene::default();
            text.append_ui(&mut scene, &ui).unwrap();
            let masks: Vec<_> = scene_paint(&scene)
                .iter()
                .filter_map(|p| match p {
                    Paint::Mask {
                        bounds, scale: ms, ..
                    } if (*ms - scale).abs() <= 1e-4 => Some(*bounds),
                    _ => None,
                })
                .collect();
            let max_h = masks
                .iter()
                .map(|b| b.edges()[3] - b.edges()[1])
                .max()
                .unwrap_or(0);
            let min_l = masks.iter().map(|b| b.edges()[0]).min().unwrap_or(0);
            if scale == 1.0 {
                baseline_count = masks.len();
                baseline_left = min_l;
            } else {
                assert_eq!(
                    masks.len(),
                    baseline_count,
                    "glyph count must stay stable at scale {scale}"
                );
                let expected = (baseline_left as f32 * scale).round() as i32;
                assert!(
                    (min_l - expected).abs() <= 3,
                    "glyph left {min_l} drifted from scaled {expected} at scale {scale}"
                );
            }
            assert!(
                max_h > prev_height,
                "expected physical glyph height at scale {scale} ({max_h}) > previous ({prev_height})"
            );
            prev_height = max_h;
            let (entries, bytes, rasterizations, _) = text.mask_stats();
            assert!(entries <= MASK_ENTRIES && bytes <= MASK_BYTES && rasterizations > 0);
        }
        // Logical layout never shifts when raster scale changes, and secrets stay redacted.
        let after_bounds: Vec<_> = ui.semantics().map(|n| n.bounds).collect();
        assert_eq!(logical_bounds, after_bounds);
        assert!(
            ui.export_hierarchy().roots[0]
                .children
                .iter()
                .all(|n| n.value.as_deref() != Some("hunter2"))
        );
    }

    #[test]
    fn text_caches_distinguish_line_height_enforce_caps_and_verify_chart_masks() {
        let font = include_bytes!(
            "../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
        );
        let mut text = TextEngine::new(font, "IBM Plex Sans").unwrap();
        let s14 = TextStyle::new(14, Color::rgb(255, 255, 255)).line_height_px(14);
        let s28 = TextStyle::new(14, Color::rgb(255, 255, 255)).line_height_px(28);
        assert_ne!(
            text.measure("Hello", s14, None).1,
            text.measure("Hello", s28, None).1
        );
        assert_eq!(
            text.measure("Hello", s14, None).1,
            text.measure("Hello", s14, None).1
        );
        const LONG_FAMILY: &str = "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF";
        let long_style = TextStyle::new(12, Color::rgb(255, 255, 255)).family(LONG_FAMILY);
        let before_bytes = text.measure_cache_bytes;
        let _ = text.measure("skip-cache", long_style, None);
        assert_eq!(text.measure_cache_bytes, before_bytes);
        for i in 0..200 {
            let s = format!("unique-measure-entry-{i}-{}", "x".repeat(400));
            let _ = text.measure(&s, s14, None);
            assert!(text.measure_cache_bytes <= MEASURE_CACHE_MAX_BYTES);
            let mut sc = Scene::default();
            text.append_line(
                &mut sc,
                &s,
                s14,
                Rect::new(0, 0, 400, 24),
                Rect::new(0, 0, 400, 24),
                LineKind::Readout,
            )
            .unwrap();
            assert!(text.line_cache_bytes <= LINE_CACHE_MAX_BYTES);
        }
        text.insert_chart_mask((1, 2), 4, 4, 0, 0, 2, 2, Arc::from([255u8; 4]));
        assert!(text.get_chart_mask((1, 2), 4, 4).is_some());
        assert!(text.get_chart_mask((1, 2), 4, 5).is_none());
        assert!(text.get_chart_mask((1, 3), 4, 4).is_none());
        text.set_scale(2.0);
        assert_eq!(text.line_cache_bytes, 0);
        text.trim_idle(lutara_core::RestTier::GiveBackUnused);
        assert_eq!((text.measure_cache_bytes, text.line_cache_bytes), (0, 0));
    }
}
