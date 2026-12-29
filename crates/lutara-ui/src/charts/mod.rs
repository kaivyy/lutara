//! Declarative, anti-aliased, zero-dependency chart widgets (`DonutChart`, `BarChart`,
//! `LineChart`, `AreaChart`, `RadialBarChart`, `RadarChart`, `HeatmapChart`, `FunnelChart`,
//! and `Sparkline`) built on Lutara's `Custom` primitive, analytic SDF masks, and `Scene`.
//!
//! All charts compile cleanly under `--no-default-features` (exposing semantic labels,
//! summary values, and exact Taffy layout bounds) and render identically smooth anti-aliased
//! curves, arcs, diagonals, and labels across CPU headless and Vulkan GPU backends.

mod cartesian;
mod radial;

pub use cartesian::{
    AreaChart, BarChart, BarMode, BarOrientation, HeatmapChart, LineChart, Sparkline,
};
pub use radial::{DonutChart, FunnelChart, RadarChart, RadialBarChart};

use crate::{Color, palette};

/// Curated WCAG-conscious modern chart palette (shadcn / Tailwind inspired).
/// Every chart slice or series may override its color with any `Color`, `color!("red")`,
/// `color!("#3b82f6")`, or RGBA tint.
pub const DEFAULT_CHART_PALETTE: [Color; 8] = [
    palette::BLUE_500,
    palette::EMERALD_500,
    palette::AMBER_500,
    palette::ROSE_500,
    palette::VIOLET_500,
    palette::CYAN_500,
    Color::rgb(249, 115, 22),
    palette::INDIGO_500,
];

/// Legend placement for declarative chart widgets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartLegend {
    None,
    #[default]
    Bottom,
    Right,
}

/// One labeled slice or stage used by [`DonutChart`], [`RadialBarChart`], and [`FunnelChart`].
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSlice {
    pub label: String,
    pub value: f64,
    pub color: Color,
}

impl ChartSlice {
    pub fn new(label: impl Into<String>, value: f64, color: Color) -> Self {
        Self {
            label: label.into(),
            value: if value.is_finite() { value } else { 0.0 },
            color,
        }
    }
}

/// One named data series used by [`BarChart`], [`LineChart`], [`AreaChart`], and [`RadarChart`].
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    pub name: String,
    pub values: Vec<f64>,
    pub color: Color,
    pub fill_alpha: Option<u8>,
    pub stroke_width: Option<f32>,
}

impl ChartSeries {
    pub fn new(name: impl Into<String>, values: impl Into<Vec<f64>>, color: Color) -> Self {
        Self {
            name: name.into(),
            values: values.into(),
            color,
            fill_alpha: None,
            stroke_width: None,
        }
    }

    /// Override the area/polygon fill opacity (`0..=255`).
    pub fn fill_alpha(mut self, alpha: u8) -> Self {
        self.fill_alpha = Some(alpha);
        self
    }

    /// Override the stroke thickness in logical pixels (`1.0..=6.0`).
    pub fn stroke_width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.stroke_width = Some(width.clamp(1.0, 6.0));
        }
        self
    }
}

/// Shared visual customization tokens applied across declarative chart widgets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChartStyle {
    pub grid_color: Option<Color>,
    pub axis_color: Option<Color>,
    pub label_color: Option<Color>,
    pub tooltip_fill: Option<Color>,
    pub tooltip_border: Option<Color>,
    pub tooltip_text: Option<Color>,
    pub legend: Option<ChartLegend>,
    pub show_grid: Option<bool>,
    pub show_axes: Option<bool>,
    pub show_values: Option<bool>,
    pub padding: Option<u8>,
}

impl ChartStyle {
    pub const fn new() -> Self {
        Self {
            grid_color: None,
            axis_color: None,
            label_color: None,
            tooltip_fill: None,
            tooltip_border: None,
            tooltip_text: None,
            legend: None,
            show_grid: None,
            show_axes: None,
            show_values: None,
            padding: None,
        }
    }

    pub const fn grid_color(mut self, color: Color) -> Self {
        self.grid_color = Some(color);
        self
    }

    pub const fn axis_color(mut self, color: Color) -> Self {
        self.axis_color = Some(color);
        self
    }

    pub const fn label_color(mut self, color: Color) -> Self {
        self.label_color = Some(color);
        self
    }

    pub const fn tooltip_fill(mut self, color: Color) -> Self {
        self.tooltip_fill = Some(color);
        self
    }

    pub const fn tooltip_border(mut self, color: Color) -> Self {
        self.tooltip_border = Some(color);
        self
    }

    pub const fn tooltip_text(mut self, color: Color) -> Self {
        self.tooltip_text = Some(color);
        self
    }

    pub const fn legend(mut self, legend: ChartLegend) -> Self {
        self.legend = Some(legend);
        self
    }

    pub const fn show_grid(mut self, show: bool) -> Self {
        self.show_grid = Some(show);
        self
    }

    pub const fn show_axes(mut self, show: bool) -> Self {
        self.show_axes = Some(show);
        self
    }

    pub const fn show_values(mut self, show: bool) -> Self {
        self.show_values = Some(show);
        self
    }

    pub const fn padding(mut self, pixels: u8) -> Self {
        self.padding = Some(if pixels > 48 { 48 } else { pixels });
        self
    }
}

pub(super) fn pick_color(index: usize) -> Color {
    DEFAULT_CHART_PALETTE[index % DEFAULT_CHART_PALETTE.len()]
}

pub(super) fn format_compact(v: f64) -> String {
    if !v.is_finite() {
        return "0".to_owned();
    }
    let abs = v.abs();
    if abs >= 1_000_000.0 {
        format!("{:.1}M", v / 1_000_000.0)
    } else if abs >= 10_000.0 {
        format!("{:.1}k", v / 1_000.0)
    } else if (v - v.round()).abs() < 1e-3 {
        format!("{:.0}", v.round())
    } else {
        format!("{v:.1}")
    }
}

#[cfg(feature = "text")]
pub(super) fn contrast_ink(bg: Color) -> Color {
    if bg.luminance() > 0.38 {
        Color::rgb(15, 23, 42)
    } else {
        Color::rgb(248, 250, 252)
    }
}

#[cfg(feature = "text")]
pub(super) mod sdf {
    use crate::core::{SceneExt, TextStyleExt};
    use crate::{Color, Rect, Scene, TextEngine, TextStyle};
    use std::f32::consts::TAU;
    use std::io;
    use std::sync::Arc;

    #[inline]
    pub fn sd_seg(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
        let (pax, pay) = (p.0 - a.0, p.1 - a.1);
        let (bax, bay) = (b.0 - a.0, b.1 - a.1);
        let denom = bax * bax + bay * bay;
        let h = if denom > 1e-8 {
            ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (pax - bax * h).hypot(pay - bay * h)
    }

    #[inline]
    pub fn sd_ring(p: (f32, f32), c: (f32, f32), r: f32, half_w: f32) -> f32 {
        ((p.0 - c.0).hypot(p.1 - c.1) - r).abs() - half_w
    }

    #[inline]
    pub fn sd_arc(p: (f32, f32), c: (f32, f32), r: f32, a0: f32, a1: f32) -> f32 {
        let (dx, dy) = (p.0 - c.0, p.1 - c.1);
        let rel = (dy.atan2(dx) - a0).rem_euclid(TAU);
        if rel <= a1 - a0 {
            (dx.hypot(dy) - r).abs()
        } else {
            let p0 = (c.0 + r * a0.cos(), c.1 + r * a0.sin());
            let p1 = (c.0 + r * a1.cos(), c.1 + r * a1.sin());
            (p.0 - p0.0)
                .hypot(p.1 - p0.1)
                .min((p.0 - p1.0).hypot(p.1 - p1.1))
        }
    }

    /// Signed distance to an annular sector `[a0, a1]` (`0 < sweep < TAU`) with exact
    /// Euclidean radial edges and crisp parallel gap inset `gap_px` on each side.
    #[inline]
    pub fn sd_annular_sector(
        p: (f32, f32),
        c: (f32, f32),
        inner_r: f32,
        outer_r: f32,
        a0: f32,
        a1: f32,
        gap_px: f32,
    ) -> f32 {
        let dx = p.0 - c.0;
        let dy = p.1 - c.1;
        let dist = dx.hypot(dy);
        let d_radial = (dist - outer_r).max(inner_r - dist);
        let sweep = a1 - a0;
        if sweep >= TAU - 1e-4 {
            return d_radial;
        }
        // Inward unit normals for the start ray a0 (turning CCW into sector) and end ray a1.
        let n0 = (-a0.sin(), a0.cos());
        let n1 = (a1.sin(), -a1.cos());
        let d0 = gap_px - (dx * n0.0 + dy * n0.1);
        let d1 = gap_px - (dx * n1.0 + dy * n1.1);
        let d_ang = if sweep <= std::f32::consts::PI {
            d0.max(d1)
        } else {
            d0.min(d1)
        };
        if d_radial > 0.0 && d_ang > 0.0 {
            // Exact smooth outer corner join outside both radial and angular boundaries.
            let p_out0 = (c.0 + outer_r * a0.cos(), c.1 + outer_r * a0.sin());
            let p_out1 = (c.0 + outer_r * a1.cos(), c.1 + outer_r * a1.sin());
            let d_corner = (p.0 - p_out0.0)
                .hypot(p.1 - p_out0.1)
                .min((p.0 - p_out1.0).hypot(p.1 - p_out1.1));
            d_radial.max(d_ang).min(d_corner)
        } else {
            d_radial.max(d_ang)
        }
    }

    /// Emit a tight-cropped single-channel alpha mask at native device scale if non-empty.
    #[allow(clippy::too_many_arguments)] // Internal chart alpha-mask raster emitter.
    pub fn emit_tight_mask(
        scene: &mut Scene,
        clip: Rect,
        x0: i32,
        y0: i32,
        w: usize,
        h: usize,
        color: Color,
        cov: Vec<u8>,
    ) {
        if w == 0 || h == 0 || color.3 == 0 {
            return;
        }
        if let Some((ox, oy, tw, th, arc)) = crop_tight_mask(w, h, cov) {
            scene.mask(Rect::new(x0 + ox, y0 + oy, tw, th), clip, color, arc);
        }
    }

    pub(crate) fn crop_tight_mask(
        w: usize,
        h: usize,
        cov: Vec<u8>,
    ) -> Option<crate::text::ChartMask> {
        if w == 0 || h == 0 {
            return None;
        }
        let mut min_x = w;
        let mut max_x = 0usize;
        let mut min_y = h;
        let mut max_y = 0usize;
        for row in 0..h {
            let base = row * w;
            for col in 0..w {
                if cov[base + col] > 0 {
                    min_x = min_x.min(col);
                    max_x = max_x.max(col);
                    min_y = min_y.min(row);
                    max_y = max_y.max(row);
                }
            }
        }
        if min_x > max_x || min_y > max_y {
            return None;
        }
        let tw = max_x - min_x + 1;
        let th = max_y - min_y + 1;
        let tight = if tw == w && th == h {
            cov
        } else {
            let mut buf = Vec::with_capacity(tw * th);
            for row in min_y..=max_y {
                let start = row * w + min_x;
                buf.extend_from_slice(&cov[start..start + tw]);
            }
            buf
        };
        Some((
            min_x as i32,
            min_y as i32,
            tw as i32,
            th as i32,
            tight.into(),
        ))
    }

    pub(crate) struct MaskHasher {
        a: u64,
        b: u64,
    }
    impl MaskHasher {
        pub(crate) const fn new(tag: u64) -> Self {
            Self {
                a: 0xcbf2_9ce4_8422_2325 ^ tag.wrapping_mul(0x9e37_79b9_7f4a_7c15),
                b: 0x8422_2325_cbf2_9ce4 ^ tag.wrapping_mul(0xbf58_476d_1ce4_e5b9),
            }
        }
        pub(crate) fn u64(&mut self, v: u64) {
            for byte in v.to_le_bytes() {
                self.a ^= u64::from(byte);
                self.a = self.a.wrapping_mul(0x0000_0100_0000_01b3);
                self.b = self.b.rotate_left(7) ^ u64::from(byte);
                self.b = self.b.wrapping_mul(0x94d0_49bb_1331_11eb);
            }
        }
        pub(crate) fn f32(&mut self, v: f32) {
            self.u64(u64::from(v.to_bits()));
        }
        pub(crate) fn finish(self) -> (u64, u64) {
            (self.a, self.b)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn emit_cached_tight_mask(
        text: &mut TextEngine,
        scene: &mut Scene,
        clip: Rect,
        x0: i32,
        y0: i32,
        w: usize,
        h: usize,
        color: Color,
        cache_key: (u64, u64),
        raster: impl FnOnce() -> Vec<u8>,
    ) {
        if w == 0 || h == 0 || color.3 == 0 {
            return;
        }
        if let Some((ox, oy, tw, th, arc)) = text.get_chart_mask(cache_key, w, h) {
            scene.mask(Rect::new(x0 + ox, y0 + oy, tw, th), clip, color, arc);
            return;
        }
        if let Some((ox, oy, tw, th, arc)) = crop_tight_mask(w, h, raster()) {
            text.insert_chart_mask(cache_key, w, h, ox, oy, tw, th, Arc::clone(&arc));
            scene.mask(Rect::new(x0 + ox, y0 + oy, tw, th), clip, color, arc);
        }
    }

    /// Fritsch-Carlson monotone cubic Hermite spline (never overshoots flat segments).
    /// Returns densely sampled smooth `(x, y)` polyline points across `pts`.
    pub fn monotone_spline(pts: &[(f32, f32)], samples_per_seg: usize) -> Vec<(f32, f32)> {
        let n = pts.len();
        if n <= 2 {
            return pts.to_vec();
        }
        let mut dx = vec![0.0f32; n - 1];
        let mut secant = vec![0.0f32; n - 1];
        for i in 0..n - 1 {
            dx[i] = (pts[i + 1].0 - pts[i].0).max(1e-4);
            secant[i] = (pts[i + 1].1 - pts[i].1) / dx[i];
        }
        let mut m = vec![0.0f32; n];
        m[0] = secant[0];
        m[n - 1] = secant[n - 2];
        for i in 1..n - 1 {
            if secant[i - 1] * secant[i] <= 0.0 {
                m[i] = 0.0;
            } else {
                let w1 = 2.0 * dx[i] + dx[i - 1];
                let w2 = dx[i] + 2.0 * dx[i - 1];
                m[i] = (w1 + w2) / (w1 / secant[i - 1] + w2 / secant[i]);
            }
        }
        for i in 0..n - 1 {
            if secant[i].abs() < 1e-6 {
                m[i] = 0.0;
                m[i + 1] = 0.0;
            } else {
                let a = m[i] / secant[i];
                let b = m[i + 1] / secant[i];
                let h = a.hypot(b);
                if h > 3.0 {
                    let tau = 3.0 / h;
                    m[i] = tau * a * secant[i];
                    m[i + 1] = tau * b * secant[i];
                }
            }
        }
        let steps = samples_per_seg.clamp(4, 24);
        let mut out = Vec::with_capacity((n - 1) * steps + 1);
        for i in 0..n - 1 {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[i + 1];
            let h = x1 - x0;
            for s in 0..steps {
                let t = s as f32 / steps as f32;
                let t2 = t * t;
                let t3 = t2 * t;
                let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
                let h10 = t3 - 2.0 * t2 + t;
                let h01 = -2.0 * t3 + 3.0 * t2;
                let h11 = t3 - t2;
                let x = x0 + t * h;
                let y = h00 * y0 + h10 * h * m[i] + h01 * y1 + h11 * h * m[i + 1];
                out.push((x, y));
            }
        }
        out.push(pts[n - 1]);
        out
    }

    /// Rasterize and cache a smooth anti-aliased polyline with exact analytic `sd_seg` coverage.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_smooth_polyline_cached(
        text: &mut TextEngine,
        scene: &mut Scene,
        clip: Rect,
        plot: Rect,
        pts: &[(f32, f32)],
        stroke_width: f32,
        color: Color,
    ) {
        if pts.len() < 2 || color.3 == 0 {
            return;
        }
        let [pl, pt, pr, pb] = plot.edges();
        let w = pr.saturating_sub(pl).max(0) as usize;
        let h = pb.saturating_sub(pt).max(0) as usize;
        if w == 0 || h == 0 {
            return;
        }
        let mut kh = MaskHasher::new(0x504F_4C59);
        kh.u64(w as u64);
        kh.u64(h as u64);
        kh.f32(stroke_width);
        kh.u64(pts.len() as u64);
        for &(x, y) in pts {
            kh.f32(x - pl as f32);
            kh.f32(y - pt as f32);
        }
        let key = kh.finish();
        emit_cached_tight_mask(text, scene, clip, pl, pt, w, h, color, key, || {
            raster_smooth_polyline(pl, pt, w, h, pts, stroke_width)
        });
    }

    fn raster_smooth_polyline(
        pl: i32,
        pt: i32,
        w: usize,
        h: usize,
        pts: &[(f32, f32)],
        stroke_width: f32,
    ) -> Vec<u8> {
        let half_w = (stroke_width * 0.5).max(0.6);
        let pad = half_w.ceil() as i32 + 2;
        let mut cov = vec![0u8; w * h];
        for pair in pts.windows(2) {
            let a = (pair[0].0 - pl as f32, pair[0].1 - pt as f32);
            let b = (pair[1].0 - pl as f32, pair[1].1 - pt as f32);
            let x_lo = (a.0.min(b.0).floor() as i32 - pad).clamp(0, w as i32 - 1) as usize;
            let x_hi = (a.0.max(b.0).ceil() as i32 + pad).clamp(0, w as i32 - 1) as usize;
            let y_lo = (a.1.min(b.1).floor() as i32 - pad).clamp(0, h as i32 - 1) as usize;
            let y_hi = (a.1.max(b.1).ceil() as i32 + pad).clamp(0, h as i32 - 1) as usize;
            for row in y_lo..=y_hi {
                let py = row as f32 + 0.5;
                let base = row * w;
                for col in x_lo..=x_hi {
                    let px = col as f32 + 0.5;
                    let d = sd_seg((px, py), a, b) - half_w;
                    let c = ((0.5 - d).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    if c > cov[base + col] {
                        cov[base + col] = c;
                    }
                }
            }
        }
        cov
    }

    /// Rasterize and cache a smooth vertical-gradient filled area between `top_curve` and `bottom_curve`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_smooth_area_cached(
        text: &mut TextEngine,
        scene: &mut Scene,
        clip: Rect,
        plot: Rect,
        top_curve: &[(f32, f32)],
        bottom_curve: &[(f32, f32)],
        color: Color,
        top_alpha: u8,
        bottom_alpha: u8,
    ) {
        if top_curve.len() < 2 || bottom_curve.len() < 2 || top_alpha == 0 {
            return;
        }
        let [pl, pt, pr, pb] = plot.edges();
        let w = pr.saturating_sub(pl).max(0) as usize;
        let h = pb.saturating_sub(pt).max(0) as usize;
        if w == 0 || h == 0 {
            return;
        }
        let mut kh = MaskHasher::new(0x4152_4541);
        kh.u64(w as u64);
        kh.u64(h as u64);
        kh.u64((u64::from(top_alpha) << 8) | u64::from(bottom_alpha));
        kh.u64(top_curve.len() as u64);
        for &(x, y) in top_curve {
            kh.f32(x - pl as f32);
            kh.f32(y - pt as f32);
        }
        kh.u64(bottom_curve.len() as u64);
        for &(x, y) in bottom_curve {
            kh.f32(x - pl as f32);
            kh.f32(y - pt as f32);
        }
        let key = kh.finish();
        emit_cached_tight_mask(
            text,
            scene,
            clip,
            pl,
            pt,
            w,
            h,
            Color::rgb(color.0, color.1, color.2),
            key,
            || {
                raster_smooth_area(
                    pl,
                    pt,
                    w,
                    h,
                    top_curve,
                    bottom_curve,
                    top_alpha,
                    bottom_alpha,
                )
            },
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn raster_smooth_area(
        pl: i32,
        pt: i32,
        w: usize,
        h: usize,
        top_curve: &[(f32, f32)],
        bottom_curve: &[(f32, f32)],
        top_alpha: u8,
        bottom_alpha: u8,
    ) -> Vec<u8> {
        let sample_y = |curve: &[(f32, f32)], x: f32| -> Option<f32> {
            if x < curve[0].0 - 0.5 || x > curve[curve.len() - 1].0 + 0.5 {
                return None;
            }
            let x = x.clamp(curve[0].0, curve[curve.len() - 1].0);
            let idx = curve.partition_point(|p| p.0 < x).clamp(1, curve.len() - 1);
            let (x0, y0) = curve[idx - 1];
            let (x1, y1) = curve[idx];
            let span = (x1 - x0).max(1e-5);
            let t = ((x - x0) / span).clamp(0.0, 1.0);
            Some(y0 + (y1 - y0) * t)
        };
        let mut cov = vec![0u8; w * h];
        let a_top = f32::from(top_alpha) / 255.0;
        let a_bot = f32::from(bottom_alpha) / 255.0;
        let y_min_global = top_curve.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let y_max_global = bottom_curve
            .iter()
            .map(|p| p.1)
            .fold(f32::NEG_INFINITY, f32::max);
        let grad_span = (y_max_global - y_min_global).max(1.0);

        for col in 0..w {
            let gx = pl as f32 + col as f32 + 0.5;
            let (Some(yt), Some(yb)) = (sample_y(top_curve, gx), sample_y(bottom_curve, gx)) else {
                continue;
            };
            let top = yt.min(yb);
            let bot = yt.max(yb);
            let r0 = ((top - pt as f32).floor() as i32 - 1).clamp(0, h as i32 - 1) as usize;
            let r1 = ((bot - pt as f32).ceil() as i32 + 1).clamp(0, h as i32 - 1) as usize;
            for row in r0..=r1 {
                let gy = pt as f32 + row as f32 + 0.5;
                let top_aa = (gy - top + 0.5).clamp(0.0, 1.0);
                let bot_aa = (bot - gy + 0.5).clamp(0.0, 1.0);
                let edge_cov = top_aa.min(bot_aa);
                if edge_cov <= 0.0 {
                    continue;
                }
                let t = ((gy - y_min_global) / grad_span).clamp(0.0, 1.0);
                let grad = a_bot + (a_top - a_bot) * (1.0 - t).powf(1.35);
                let alpha = (edge_cov * grad * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
                cov[row * w + col] = alpha;
            }
        }
        cov
    }

    /// Rasterize a filled + optional stroked polygon with exact subpixel edge anti-aliasing.
    pub fn draw_smooth_polygon(
        scene: &mut Scene,
        clip: Rect,
        area: Rect,
        verts: &[(f32, f32)],
        fill: Option<Color>,
        stroke: Option<(Color, f32)>,
    ) {
        let n = verts.len();
        if n < 3 {
            return;
        }
        let [al, at, ar, ab] = area.edges();
        let w = ar.saturating_sub(al).max(0) as usize;
        let h = ab.saturating_sub(at).max(0) as usize;
        if w == 0 || h == 0 {
            return;
        }
        let local: Vec<(f32, f32)> = verts
            .iter()
            .map(|&(x, y)| (x - al as f32, y - at as f32))
            .collect();
        let pad = stroke.map_or(2, |(_, sw)| sw.ceil() as i32 + 2);
        let x0 = (local
            .iter()
            .map(|p| p.0)
            .fold(f32::INFINITY, f32::min)
            .floor() as i32
            - pad)
            .clamp(0, w as i32 - 1) as usize;
        let x1 = (local
            .iter()
            .map(|p| p.0)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i32
            + pad)
            .clamp(0, w as i32 - 1) as usize;
        let y0 = (local
            .iter()
            .map(|p| p.1)
            .fold(f32::INFINITY, f32::min)
            .floor() as i32
            - pad)
            .clamp(0, h as i32 - 1) as usize;
        let y1 = (local
            .iter()
            .map(|p| p.1)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i32
            + pad)
            .clamp(0, h as i32 - 1) as usize;

        let mut fill_cov = fill.map(|_| vec![0u8; w * h]);
        let mut stroke_cov = stroke.map(|_| vec![0u8; w * h]);
        let half_sw = stroke.map_or(0.0, |(_, sw)| (sw * 0.5).max(0.6));

        for row in y0..=y1 {
            let py = row as f32 + 0.5;
            let base = row * w;
            for col in x0..=x1 {
                let px = col as f32 + 0.5;
                let mut d_edge = f32::INFINITY;
                let mut inside = false;
                let mut j = n - 1;
                for i in 0..n {
                    let a = local[j];
                    let b = local[i];
                    d_edge = d_edge.min(sd_seg((px, py), a, b));
                    if (a.1 > py) != (b.1 > py) {
                        let x_int = a.0 + (py - a.1) * (b.0 - a.0) / (b.1 - a.1);
                        if px < x_int {
                            inside = !inside;
                        }
                    }
                    j = i;
                }
                if let Some(ref mut fc) = fill_cov {
                    let sd = if inside { -d_edge } else { d_edge };
                    fc[base + col] = ((0.5 - sd).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                }
                if let Some(ref mut sc) = stroke_cov {
                    let sd = d_edge - half_sw;
                    sc[base + col] = ((0.5 - sd).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                }
            }
        }
        if let (Some(col), Some(fc)) = (fill, fill_cov) {
            emit_tight_mask(scene, clip, al, at, w, h, col, fc);
        }
        if let (Some((col, _)), Some(sc)) = (stroke, stroke_cov) {
            emit_tight_mask(scene, clip, al, at, w, h, col, sc);
        }
    }

    /// Render a compact horizontal legend row (dot + label) centered inside `rect`.
    pub fn draw_bottom_legend(
        scene: &mut Scene,
        text: &mut TextEngine,
        clip: Rect,
        rect: Rect,
        items: &[(Color, String)],
        label_color: Color,
    ) -> io::Result<()> {
        if items.is_empty() {
            return Ok(());
        }
        let [rl, rt, rr, rb] = rect.edges();
        let style = TextStyle::new(11, label_color);
        let lh = style.line_height();
        let widths: Vec<i32> = items
            .iter()
            .map(|(_, label)| 12 + text.measure(label, style, None).0)
            .collect();
        let gap = 14;
        let total_w: i32 =
            widths.iter().sum::<i32>() + gap * (items.len().saturating_sub(1) as i32);
        let avail_w = rr.saturating_sub(rl).max(1);
        let mut x = rl + ((avail_w - total_w) / 2).max(0);
        let cy = rt + rb.saturating_sub(rt) / 2;
        for ((color, label), item_w) in items.iter().zip(widths) {
            if x + 12 >= rr {
                break;
            }
            scene.rounded_rect(Rect::new(x, cy - 4, 8, 8), clip, 4, *color);
            let txt_rect = Rect::new(x + 12, cy - lh / 2, (rr - (x + 12)).max(1), lh);
            text.append_text(scene, label, style, txt_rect, clip)?;
            x += item_w + gap;
        }
        Ok(())
    }

    /// Render a compact right-hand vertical legend (dot + label + optional right value).
    pub fn draw_right_legend(
        scene: &mut Scene,
        text: &mut TextEngine,
        clip: Rect,
        rect: Rect,
        items: &[(Color, String, String)],
        label_color: Color,
        value_color: Color,
    ) -> io::Result<()> {
        if items.is_empty() {
            return Ok(());
        }
        let [rl, rt, rr, rb] = rect.edges();
        let avail_h = rb.saturating_sub(rt).max(1);
        let row_h = 22;
        let total_h = (items.len() as i32) * row_h;
        let mut y = rt + ((avail_h - total_h) / 2).max(0);
        let lbl_style = TextStyle::new(12, label_color);
        let val_style = TextStyle::new(12, value_color).weight(600);
        let lh = lbl_style.line_height();
        for (color, label, val) in items {
            if y + lh > rb + 2 {
                break;
            }
            let cy = y + row_h / 2;
            scene.rounded_rect(Rect::new(rl, cy - 4, 8, 8), clip, 4, *color);
            let val_w = if val.is_empty() {
                0
            } else {
                text.measure(val, val_style, None).0 + 6
            };
            let lbl_w = (rr - rl - 14 - val_w).max(16);
            text.append_text(
                scene,
                label,
                lbl_style,
                Rect::new(rl + 14, cy - lh / 2, lbl_w, lh),
                clip,
            )?;
            if !val.is_empty() {
                text.append_text_right(
                    scene,
                    val,
                    val_style,
                    Rect::new(rl + 14, cy - lh / 2, (rr - rl - 14).max(16), lh),
                    clip,
                )?;
            }
            y += row_h;
        }
        Ok(())
    }

    /// Render a crisp elevated floating tooltip pill at `(anchor_x, anchor_y)`, automatically
    /// clamped inside `bounds` so it never clips off the chart edges.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_tooltip(
        scene: &mut Scene,
        text: &mut TextEngine,
        clip: Rect,
        bounds: Rect,
        anchor_x: i32,
        anchor_y: i32,
        title: &str,
        rows: &[(Color, String, String)],
        fill: Color,
        border: Color,
        ink: Color,
    ) -> io::Result<()> {
        let title_style = TextStyle::new(11, ink).weight(600);
        let row_style = TextStyle::new(11, ink);
        let mut max_w = if title.is_empty() {
            0
        } else {
            text.measure(title, title_style, None).0
        };
        for (_, name, val) in rows {
            let line = if name.is_empty() {
                val.clone()
            } else {
                format!("{name}: {val}")
            };
            max_w = max_w.max(12 + text.measure(&line, row_style, None).0);
        }
        let pad_x = 10;
        let pad_y = 7;
        let line_h = row_style.line_height().max(15);
        let title_rows = i32::from(!title.is_empty());
        let box_w = (max_w + pad_x * 2).clamp(64, 210);
        let box_h = pad_y * 2 + (title_rows + rows.len() as i32) * line_h + 2;
        let [bl, bt, br, bb] = bounds.edges();
        let above_y = anchor_y - box_h - 12;
        let (left, top) = if above_y >= bt + 4 {
            (
                (anchor_x - box_w / 2).clamp(bl + 4, (br - box_w - 4).max(bl + 4)),
                above_y,
            )
        } else {
            // Not enough room above: flip cleanly beside the crosshair so active dots stay visible.
            let right_x = anchor_x + 14;
            let left_x = anchor_x - box_w - 14;
            let x = if right_x + box_w <= br - 4 {
                right_x
            } else if left_x >= bl + 4 {
                left_x
            } else {
                (anchor_x - box_w / 2).clamp(bl + 4, (br - box_w - 4).max(bl + 4))
            };
            let y = (anchor_y - box_h / 2).clamp(bt + 4, (bb - box_h - 4).max(bt + 4));
            (x, y)
        };
        let tip = Rect::new(left, top, box_w, box_h);
        scene.shadow(
            Rect::new(left, top + 2, box_w, box_h),
            clip,
            8,
            8,
            Color(0, 0, 0, 72),
        );
        scene.rounded_rect(tip, clip, 8, fill);
        scene.rounded_border(tip, clip, 8, 1, border);
        let mut y = top + pad_y;
        if !title.is_empty() {
            text.append_text(
                scene,
                title,
                title_style,
                Rect::new(left + pad_x, y, box_w - pad_x * 2, line_h),
                clip,
            )?;
            y += line_h + 2;
        }
        for (col, name, val) in rows {
            let cy = y + line_h / 2;
            scene.rounded_rect(Rect::new(left + pad_x, cy - 3, 6, 6), clip, 3, *col);
            let line = if name.is_empty() {
                val.clone()
            } else {
                format!("{name}: {val}")
            };
            text.append_text(
                scene,
                &line,
                row_style,
                Rect::new(left + pad_x + 11, y, box_w - pad_x * 2 - 11, line_h),
                clip,
            )?;
            y += line_h;
        }
        Ok(())
    }
}
