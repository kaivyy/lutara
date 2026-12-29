use super::super::{ChartStyle, format_compact};
use crate::{Color, Custom, palette};

#[cfg(feature = "text")]
use super::super::{contrast_ink, sdf};
#[cfg(feature = "text")]
use crate::core::TextStyleExt;
#[cfg(feature = "text")]
use crate::{CustomPaint, Rect, TextStyle};

/// Declarative 2D Heatmap matrix widget (rounded cells, custom multi-stop RGB color ramp,
/// row/column labels, WCAG contrast-aware numeric overlays, and compact scale bar).
/// Rendered with pure vector quads (`0 B` mask cache).
#[derive(Clone, Debug)]
pub struct HeatmapChart {
    key: &'static str,
    title: String,
    rows: Vec<String>,
    cols: Vec<String>,
    values: Vec<Vec<f64>>,
    color_scale: Vec<Color>,
    cell_radius: u8,
    cell_gap: u8,
    show_values: bool,
    show_scale: bool,
    width: u16,
    height: u16,
    style: ChartStyle,
}

impl HeatmapChart {
    pub fn new(key: &'static str, title: impl Into<String>) -> Self {
        Self {
            key,
            title: title.into(),
            rows: Vec::new(),
            cols: Vec::new(),
            values: Vec::new(),
            color_scale: vec![
                Color::rgb(24, 29, 43),
                Color::rgb(14, 116, 144),
                palette::EMERALD_500,
                palette::AMBER_400,
            ],
            cell_radius: 4,
            cell_gap: 3,
            show_values: true,
            show_scale: true,
            width: 360,
            height: 220,
            style: ChartStyle::new(),
        }
    }

    pub fn rows(mut self, labels: &[&str]) -> Self {
        self.rows = labels.iter().take(24).map(|&s| s.to_owned()).collect();
        self
    }

    pub fn cols(mut self, labels: &[&str]) -> Self {
        self.cols = labels.iter().take(24).map(|&s| s.to_owned()).collect();
        self
    }

    pub fn values(mut self, matrix: Vec<Vec<f64>>) -> Self {
        self.values = matrix;
        self
    }

    /// Customize the multi-stop RGB interpolation palette (`2..=16` stops).
    pub fn color_scale(mut self, stops: &[Color]) -> Self {
        if stops.len() >= 2 {
            self.color_scale = stops.iter().take(16).copied().collect();
        }
        self
    }

    pub fn cell_radius(mut self, pixels: u8) -> Self {
        self.cell_radius = pixels.min(12);
        self
    }

    pub fn cell_gap(mut self, pixels: u8) -> Self {
        self.cell_gap = pixels.min(10);
        self
    }

    pub fn show_values(mut self, show: bool) -> Self {
        self.show_values = show;
        self
    }

    pub fn show_scale(mut self, show: bool) -> Self {
        self.show_scale = show;
        self
    }

    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.width = width.clamp(120, 1400);
        self.height = height.clamp(80, 900);
        self
    }

    pub fn style(mut self, style: ChartStyle) -> Self {
        self.style = style;
        self
    }

    pub fn view(self) -> Custom {
        let nr = self.values.len();
        let nc = self.values.first().map_or(0, Vec::len);
        let widget = Custom::graphic(self.key, self.title.clone(), self.width, self.height)
            .value(format!("{nr}x{nc} heatmap"));
        #[cfg(feature = "text")]
        {
            widget.paint(move |ctx| self.paint_inner(ctx))
        }
        #[cfg(not(feature = "text"))]
        {
            widget
        }
    }

    #[cfg(feature = "text")]
    fn sample_scale(&self, t: f64) -> Color {
        let n = self.color_scale.len();
        if n == 0 {
            return palette::BLUE_500;
        }
        if n == 1 {
            return self.color_scale[0];
        }
        let u = t.clamp(0.0, 1.0) * (n - 1) as f64;
        let i = (u.floor() as usize).min(n - 2);
        let frac = ((u - i as f64) * 255.0).round().clamp(0.0, 255.0) as u8;
        self.color_scale[i].mix(self.color_scale[i + 1], frac)
    }

    #[cfg(feature = "text")]
    fn paint_inner(&self, ctx: &mut CustomPaint<'_>) -> std::io::Result<()> {
        let nr = self.values.len();
        let nc = self.values.iter().map(Vec::len).max().unwrap_or(0);
        if nr == 0 || nc == 0 {
            return Ok(());
        }
        let mut min_v = f64::INFINITY;
        let mut max_v = f64::NEG_INFINITY;
        for row in &self.values {
            for &v in row {
                if v.is_finite() {
                    min_v = min_v.min(v);
                    max_v = max_v.max(v);
                }
            }
        }
        if !min_v.is_finite() {
            return Ok(());
        }
        let span = (max_v - min_v).max(1e-6);
        let colors = ctx.theme.colors;
        let [bl, bt, br, bb] = ctx.bounds.edges();
        let pad = i32::from(self.style.padding.unwrap_or(6));
        let lbl_col = self.style.label_color.unwrap_or(colors.muted);
        let lbl_style = TextStyle::new(10, lbl_col);
        let lh = lbl_style.line_height();
        let left_m = if self.rows.is_empty() { pad } else { 42 };
        let top_m = if self.cols.is_empty() { pad } else { lh + 6 };
        let bot_m = if self.show_scale { 22 } else { pad };
        let gl = bl + left_m;
        let gt = bt + top_m;
        let gw = (br - pad - gl).max(20);
        let gh = (bb - bot_m - gt).max(20);
        let gap = i32::from(self.cell_gap);
        let cell_w = ((gw - gap * (nc.saturating_sub(1) as i32)) / nc as i32).max(4);
        let cell_h = ((gh - gap * (nr.saturating_sub(1) as i32)) / nr as i32).max(4);
        let rad = self.cell_radius.min((cell_w / 2).min(cell_h / 2) as u8);

        for c in 0..nc {
            if let Some(lbl) = self.cols.get(c) {
                let x = gl + (c as i32) * (cell_w + gap);
                ctx.text.append_text_centered(
                    ctx.scene,
                    lbl,
                    lbl_style,
                    Rect::new(x, bt + 2, cell_w, lh),
                    ctx.clip,
                )?;
            }
        }
        for r in 0..nr {
            let y = gt + (r as i32) * (cell_h + gap);
            if let Some(lbl) = self.rows.get(r) {
                ctx.text.append_text_right(
                    ctx.scene,
                    lbl,
                    lbl_style,
                    Rect::new(bl, y + (cell_h - lh) / 2, (gl - bl - 6).max(8), lh),
                    ctx.clip,
                )?;
            }
            for c in 0..nc {
                let v = self.values[r].get(c).copied().unwrap_or(min_v);
                let col = self.sample_scale((v - min_v) / span);
                let x = gl + (c as i32) * (cell_w + gap);
                ctx.scene
                    .rounded_rect(Rect::new(x, y, cell_w, cell_h), ctx.clip, rad, col);
                if self.show_values && cell_w >= 26 && cell_h >= 16 {
                    let val_style = TextStyle::new(10, contrast_ink(col)).weight(600);
                    let vlh = val_style.line_height();
                    ctx.text.append_text_centered(
                        ctx.scene,
                        &format_compact(v),
                        val_style,
                        Rect::new(x, y + (cell_h - vlh) / 2, cell_w, vlh),
                        ctx.clip,
                    )?;
                }
            }
        }

        if self.show_scale {
            let sy = bb - 14;
            let bar_w = 110.min((br - gl - 72).max(40));
            let bx = gl + (gw - bar_w) / 2;
            ctx.text.append_text_right(
                ctx.scene,
                &format_compact(min_v),
                lbl_style,
                Rect::new(bx - 36, sy - lh / 2 + 4, 30, lh),
                ctx.clip,
            )?;
            let steps = 16;
            let sw = (bar_w / steps).max(2);
            for i in 0..steps {
                let c = self.sample_scale(i as f64 / (steps - 1) as f64);
                let r_end = if i == 0 || i + 1 == steps { 3 } else { 0 };
                ctx.scene
                    .rounded_rect(Rect::new(bx + i * sw, sy, sw + 1, 8), ctx.clip, r_end, c);
            }
            ctx.text.append_text(
                ctx.scene,
                &format_compact(max_v),
                lbl_style,
                Rect::new(bx + steps * sw + 6, sy - lh / 2 + 4, 34, lh),
                ctx.clip,
            )?;
        }
        Ok(())
    }
}

impl From<HeatmapChart> for Custom {
    fn from(chart: HeatmapChart) -> Self {
        chart.view()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SparkMode {
    Line,
    Area,
    Bars,
}

/// Ultra-compact inline trend Sparkline (`line`, `area`, or `bars`) designed for `StatCard`,
/// KPI rows, and dense tables with silky anti-aliased splines and terminal highlight dot.
#[derive(Clone, Debug)]
pub struct Sparkline {
    key: &'static str,
    values: Vec<f64>,
    mode: SparkMode,
    color: Option<Color>,
    stroke_width: f32,
    fill_alpha: u8,
    smooth: bool,
    show_end_dot: bool,
    bar_radius: u8,
    width: u16,
    height: u16,
}

impl Sparkline {
    pub fn line(key: &'static str, values: impl Into<Vec<f64>>) -> Self {
        Self {
            key,
            values: values.into(),
            mode: SparkMode::Line,
            color: None,
            stroke_width: 2.0,
            fill_alpha: 0,
            smooth: true,
            show_end_dot: true,
            bar_radius: 2,
            width: 156,
            height: 40,
        }
    }

    pub fn area(key: &'static str, values: impl Into<Vec<f64>>) -> Self {
        let mut s = Self::line(key, values);
        s.mode = SparkMode::Area;
        s.fill_alpha = 88;
        s
    }

    pub fn bars(key: &'static str, values: impl Into<Vec<f64>>) -> Self {
        let mut s = Self::line(key, values);
        s.mode = SparkMode::Bars;
        s.show_end_dot = false;
        s
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.stroke_width = width.clamp(1.0, 5.0);
        }
        self
    }

    pub fn fill_alpha(mut self, alpha: u8) -> Self {
        self.fill_alpha = alpha;
        self
    }

    pub fn smooth(mut self, smooth: bool) -> Self {
        self.smooth = smooth;
        self
    }

    pub fn show_end_dot(mut self, show: bool) -> Self {
        self.show_end_dot = show;
        self
    }

    pub fn bar_radius(mut self, pixels: u8) -> Self {
        self.bar_radius = pixels.min(8);
        self
    }

    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.width = width.clamp(40, 600);
        self.height = height.clamp(18, 160);
        self
    }

    pub fn view(self) -> Custom {
        let last = self
            .values
            .last()
            .copied()
            .filter(|v| v.is_finite())
            .map(format_compact)
            .unwrap_or_else(|| "0".to_owned());
        let widget = Custom::graphic(self.key, "Sparkline", self.width, self.height).value(last);
        #[cfg(feature = "text")]
        {
            widget.paint(move |ctx| self.paint_inner(ctx))
        }
        #[cfg(not(feature = "text"))]
        {
            widget
        }
    }

    #[cfg(feature = "text")]
    fn paint_inner(&self, ctx: &mut CustomPaint<'_>) -> std::io::Result<()> {
        let n = self.values.len();
        if n < 2 {
            return Ok(());
        }
        let col = self.color.unwrap_or(ctx.theme.colors.accent);
        let [bl, bt, br, bb] = ctx.bounds.edges();
        let pad = 5;
        let pl = bl + pad;
        let pt = bt + pad;
        let pr = br - pad;
        let pb = bb - pad;
        let pw = (pr - pl).max(12);
        let ph = (pb - pt).max(10);
        let plot = Rect::new(pl, pt, pw, ph);

        let mut min_v = f64::INFINITY;
        let mut max_v = f64::NEG_INFINITY;
        for &v in &self.values {
            if v.is_finite() {
                min_v = min_v.min(v);
                max_v = max_v.max(v);
            }
        }
        if !min_v.is_finite() {
            return Ok(());
        }
        if matches!(self.mode, SparkMode::Bars) {
            min_v = min_v.min(0.0);
            let span = (max_v - min_v).max(1e-6);
            let slot = pw as f32 / n as f32;
            let gap = (slot * 0.24).clamp(1.0, 4.0);
            let bw = (slot - gap).max(2.0).round() as i32;
            for (i, &v) in self.values.iter().enumerate() {
                let t = ((v - min_v) / span).clamp(0.0, 1.0);
                let bh = (t * ph as f64).round().max(2.0) as i32;
                let x = pl + (i as f32 * slot + gap * 0.5).round() as i32;
                let bar_col = if i + 1 == n { col } else { col.opacity(175) };
                let rad = self.bar_radius.min((bw / 2).min(bh / 2) as u8);
                ctx.scene
                    .rounded_rect(Rect::new(x, pb - bh, bw, bh), ctx.clip, rad, bar_col);
            }
            return Ok(());
        }

        let span = (max_v - min_v).max(1e-6);
        let pts: Vec<(f32, f32)> = self
            .values
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let x = pl as f32 + (i as f32 / (n - 1) as f32) * pw as f32;
                let t = ((v - min_v) / span).clamp(0.0, 1.0) as f32;
                (x, pb as f32 - t * ph as f32)
            })
            .collect();
        let curve = if self.smooth {
            sdf::monotone_spline(&pts, 10)
        } else {
            pts.clone()
        };
        if matches!(self.mode, SparkMode::Area) && self.fill_alpha > 0 {
            let base: Vec<(f32, f32)> = pts.iter().map(|&(x, _)| (x, pb as f32)).collect();
            sdf::draw_smooth_area_cached(
                ctx.text,
                ctx.scene,
                ctx.clip,
                plot,
                &curve,
                &base,
                col,
                self.fill_alpha,
                0,
            );
        }
        sdf::draw_smooth_polyline_cached(
            ctx.text,
            ctx.scene,
            ctx.clip,
            plot,
            &curve,
            self.stroke_width,
            col,
        );
        if self.show_end_dot
            && let Some(&(ex, ey)) = pts.last()
        {
            let ix = ex.round() as i32;
            let iy = ey.round() as i32;
            ctx.scene.rounded_rect(
                Rect::new(ix - 5, iy - 5, 10, 10),
                ctx.clip,
                5,
                col.opacity(72),
            );
            ctx.scene
                .rounded_rect(Rect::new(ix - 3, iy - 3, 6, 6), ctx.clip, 3, col);
        }
        Ok(())
    }
}

impl From<Sparkline> for Custom {
    fn from(chart: Sparkline) -> Self {
        chart.view()
    }
}

#[cfg(feature = "text")]
pub(super) fn nice_ceil(value: f64) -> f64 {
    if value <= 0.0 || !value.is_finite() {
        return 1.0;
    }
    let exp = value.log10().floor();
    let mag = 10.0f64.powf(exp);
    let norm = value / mag;
    let nice = if norm <= 1.0 {
        1.0
    } else if norm <= 1.2 {
        1.2
    } else if norm <= 1.5 {
        1.5
    } else if norm <= 2.0 {
        2.0
    } else if norm <= 2.5 {
        2.5
    } else if norm <= 3.0 {
        3.0
    } else if norm <= 4.0 {
        4.0
    } else if norm <= 5.0 {
        5.0
    } else if norm <= 6.0 {
        6.0
    } else if norm <= 8.0 {
        8.0
    } else {
        10.0
    };
    nice * mag
}
