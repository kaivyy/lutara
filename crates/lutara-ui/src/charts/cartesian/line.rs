use super::super::{ChartLegend, ChartSeries, ChartStyle, pick_color};
use crate::Custom;

#[cfg(feature = "text")]
use super::super::{format_compact, sdf};
#[cfg(feature = "text")]
use super::heatmap::nice_ceil;
#[cfg(feature = "text")]
use crate::core::TextStyleExt;
#[cfg(feature = "text")]
use crate::{Color, CustomPaint, Rect, TextStyle};

/// Smooth anti-aliased multi-series Line chart (Fritsch-Carlson monotone cubic spline,
/// straight polyline, or stepped line) with gridlines, ringed data dots, active crosshair +
/// tooltip pill, and legend.
#[derive(Clone, Debug)]
pub struct LineChart {
    key: &'static str,
    title: String,
    categories: Vec<String>,
    series: Vec<ChartSeries>,
    smooth: bool,
    step: bool,
    stacked: bool,
    stroke_width: f32,
    fill_alpha: u8,
    show_dots: bool,
    active_index: Option<usize>,
    unit: String,
    width: u16,
    height: u16,
    style: ChartStyle,
}

impl LineChart {
    pub fn new(key: &'static str, title: impl Into<String>) -> Self {
        Self {
            key,
            title: title.into(),
            categories: Vec::new(),
            series: Vec::new(),
            smooth: true,
            step: false,
            stacked: false,
            stroke_width: 2.4,
            fill_alpha: 0,
            show_dots: false,
            active_index: None,
            unit: String::new(),
            width: 440,
            height: 230,
            style: ChartStyle::new()
                .show_grid(true)
                .show_axes(true)
                .legend(ChartLegend::Bottom),
        }
    }

    pub fn categories(mut self, labels: &[&str]) -> Self {
        self.categories = labels.iter().take(64).map(|&s| s.to_owned()).collect();
        self
    }

    pub fn series(mut self, series: ChartSeries) -> Self {
        if self.series.len() < 8 {
            self.series.push(series);
        }
        self
    }

    pub fn series_auto(self, name: impl Into<String>, values: impl Into<Vec<f64>>) -> Self {
        let col = pick_color(self.series.len());
        self.series(ChartSeries::new(name, values, col))
    }

    /// Enable Fritsch-Carlson monotone cubic curve smoothing (`true` by default).
    pub fn smooth(mut self, smooth: bool) -> Self {
        self.smooth = smooth;
        if smooth {
            self.step = false;
        }
        self
    }

    /// Enable crisp horizontal-then-vertical stepped line mode.
    pub fn step(mut self, step: bool) -> Self {
        self.step = step;
        if step {
            self.smooth = false;
        }
        self
    }

    /// Stack multiple series cumulatively (ideal for [`AreaChart`]).
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.stroke_width = width.clamp(1.0, 6.0);
        }
        self
    }

    /// Vertical gradient fill alpha under each curve (`0` disables area fill).
    pub fn fill_alpha(mut self, alpha: u8) -> Self {
        self.fill_alpha = alpha;
        self
    }

    pub fn show_dots(mut self, show: bool) -> Self {
        self.show_dots = show;
        self
    }

    pub fn active_index(mut self, index: Option<usize>) -> Self {
        self.active_index = index;
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    pub fn show_grid(mut self, show: bool) -> Self {
        self.style = self.style.show_grid(show);
        self
    }

    pub fn show_axes(mut self, show: bool) -> Self {
        self.style = self.style.show_axes(show);
        self
    }

    pub fn legend(mut self, legend: ChartLegend) -> Self {
        self.style = self.style.legend(legend);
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
        let pts = self
            .series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0);
        let summary = format!("{} series · {pts} points", self.series.len());
        let widget =
            Custom::graphic(self.key, self.title.clone(), self.width, self.height).value(summary);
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
        let n_pts = self
            .series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0);
        if n_pts < 2 || self.series.is_empty() {
            return Ok(());
        }
        let colors = ctx.theme.colors;
        let [bl, bt, br, bb] = ctx.bounds.edges();
        let pad = i32::from(self.style.padding.unwrap_or(8));
        let show_grid = self.style.show_grid.unwrap_or(true);
        let show_axes = self.style.show_axes.unwrap_or(true);
        let legend = self.style.legend.unwrap_or(ChartLegend::Bottom);
        let show_leg = matches!(legend, ChartLegend::Bottom) && self.series.len() > 1;
        let leg_h = if show_leg { 24 } else { 0 };
        let grid_col = self
            .style
            .grid_color
            .unwrap_or_else(|| colors.border_subtle.opacity(155));
        let lbl_col = self.style.label_color.unwrap_or(colors.muted);
        let tick_style = TextStyle::new(10, lbl_col);
        let lh = tick_style.line_height();

        let left_m = if show_axes { 40 } else { pad };
        let bot_m = if show_axes { lh + 8 } else { 6 } + leg_h;
        let pl = bl + left_m;
        let pt = bt + 10;
        let pr = br - pad - 4;
        let pb = bb - bot_m;
        let pw = (pr - pl).max(20);
        let ph = (pb - pt).max(20);
        let plot = Rect::new(pl, pt, pw, ph);

        // Compute Y domain (stacked cumulative or independent).
        let mut min_v = 0.0f64;
        let mut max_v = 0.0f64;
        let mut stacked_vals: Vec<Vec<f64>> = Vec::with_capacity(self.series.len());
        if self.stacked {
            let mut acc = vec![0.0f64; n_pts];
            for s in &self.series {
                let mut layer = vec![0.0f64; n_pts];
                for i in 0..n_pts {
                    let v = s.values.get(i).copied().unwrap_or(0.0).max(0.0);
                    acc[i] += if v.is_finite() { v } else { 0.0 };
                    layer[i] = acc[i];
                    max_v = max_v.max(acc[i]);
                }
                stacked_vals.push(layer);
            }
        } else {
            let mut has_neg = false;
            for s in &self.series {
                for &v in &s.values {
                    if v.is_finite() {
                        max_v = max_v.max(v);
                        if v < 0.0 {
                            has_neg = true;
                            min_v = min_v.min(v);
                        }
                    }
                }
            }
            if !has_neg {
                min_v = 0.0;
            }
        }
        let nice_max = nice_ceil(max_v.max(1.0));
        let nice_min = if min_v < 0.0 { -nice_ceil(-min_v) } else { 0.0 };
        let span = (nice_max - nice_min).max(1e-6);

        let x_of =
            |i: usize| -> f32 { pl as f32 + (i as f32 / (n_pts - 1).max(1) as f32) * pw as f32 };
        let y_of = |v: f64| -> f32 {
            let t = ((v - nice_min) / span).clamp(0.0, 1.0) as f32;
            pb as f32 - t * ph as f32
        };

        // Gridlines & Y labels.
        let ticks = 4;
        for i in 0..=ticks {
            let t = i as f64 / ticks as f64;
            let y = pb - (ph as f64 * t).round() as i32;
            if show_grid {
                ctx.scene.rect(Rect::new(pl, y, pw, 1), ctx.clip, grid_col);
            }
            if show_axes {
                ctx.text.append_text_right(
                    ctx.scene,
                    &format_compact(nice_min + span * t),
                    tick_style,
                    Rect::new(bl, y - lh / 2, (pl - bl - 6).max(8), lh),
                    ctx.clip,
                )?;
            }
        }

        // X category labels (auto-skipping if dense).
        if show_axes && !self.categories.is_empty() {
            let max_labels = (pw / 52).max(2) as usize;
            let stride = n_pts.div_ceil(max_labels).max(1);
            for (i, cat) in self.categories.iter().take(n_pts).enumerate() {
                if i % stride != 0 && i + 1 != n_pts {
                    continue;
                }
                let cx = x_of(i).round() as i32;
                ctx.text.append_text_centered(
                    ctx.scene,
                    cat,
                    tick_style,
                    Rect::new(cx - 26, pb + 4, 52, lh),
                    ctx.clip,
                )?;
            }
        }

        // Build smooth/stepped curves per series.
        let base_y = y_of(0.0_f64.clamp(nice_min, nice_max));
        let baseline: Vec<(f32, f32)> = (0..n_pts).map(|i| (x_of(i), base_y)).collect();
        let mut curves: Vec<Vec<(f32, f32)>> = Vec::with_capacity(self.series.len());
        let mut raw_pts: Vec<Vec<(f32, f32)>> = Vec::with_capacity(self.series.len());
        for (si, s) in self.series.iter().enumerate() {
            let pts: Vec<(f32, f32)> = (0..n_pts)
                .map(|i| {
                    let v = if self.stacked {
                        stacked_vals[si][i]
                    } else {
                        s.values.get(i).copied().unwrap_or(0.0)
                    };
                    (x_of(i), y_of(v))
                })
                .collect();
            let curve = if self.step {
                let mut stepped = Vec::with_capacity(pts.len() * 2);
                for (i, &p) in pts.iter().enumerate() {
                    stepped.push(p);
                    if i + 1 < pts.len() {
                        stepped.push((pts[i + 1].0, p.1));
                    }
                }
                stepped
            } else if self.smooth {
                sdf::monotone_spline(&pts, 12)
            } else {
                pts.clone()
            };
            raw_pts.push(pts);
            curves.push(curve);
        }

        // Paint area fills first (bottom to top for stacked, or translucent overlay for unstacked).
        for (si, s) in self.series.iter().enumerate() {
            let fa = s.fill_alpha.unwrap_or(self.fill_alpha);
            if fa == 0 {
                continue;
            }
            let bottom = if self.stacked && si > 0 {
                &curves[si - 1]
            } else {
                &baseline
            };
            let bot_alpha = if self.stacked { (fa / 3).max(16) } else { 4 };
            sdf::draw_smooth_area_cached(
                ctx.text,
                ctx.scene,
                ctx.clip,
                plot,
                &curves[si],
                bottom,
                s.color,
                fa,
                bot_alpha,
            );
        }

        // Paint silky anti-aliased strokes and optional data dots.
        for (si, s) in self.series.iter().enumerate() {
            let sw = s.stroke_width.unwrap_or(self.stroke_width);
            sdf::draw_smooth_polyline_cached(
                ctx.text,
                ctx.scene,
                ctx.clip,
                plot,
                &curves[si],
                sw,
                s.color,
            );
            if self.show_dots {
                for &(px, py) in &raw_pts[si] {
                    let ix = px.round() as i32;
                    let iy = py.round() as i32;
                    ctx.scene
                        .rounded_rect(Rect::new(ix - 4, iy - 4, 8, 8), ctx.clip, 4, s.color);
                    ctx.scene.rounded_rect(
                        Rect::new(ix - 2, iy - 2, 4, 4),
                        ctx.clip,
                        2,
                        colors.surface,
                    );
                }
            }
        }

        // Optional active index vertical crosshair, highlighted dots, and tooltip.
        if let Some(ai) = self.active_index.filter(|&i| i < n_pts) {
            let ax = x_of(ai).round() as i32;
            ctx.scene.rect(
                Rect::new(ax, pt, 1, ph),
                ctx.clip,
                colors.foreground.opacity(72),
            );
            let mut min_y = pb;
            let mut rows = Vec::with_capacity(self.series.len());
            for (si, s) in self.series.iter().enumerate() {
                let (_, py) = raw_pts[si][ai];
                let iy = py.round() as i32;
                min_y = min_y.min(iy);
                ctx.scene.rounded_rect(
                    Rect::new(ax - 7, iy - 7, 14, 14),
                    ctx.clip,
                    7,
                    s.color.opacity(64),
                );
                ctx.scene
                    .rounded_rect(Rect::new(ax - 4, iy - 4, 8, 8), ctx.clip, 4, s.color);
                ctx.scene
                    .rounded_rect(Rect::new(ax - 2, iy - 2, 4, 4), ctx.clip, 2, Color::WHITE);
                let v = s.values.get(ai).copied().unwrap_or(0.0);
                let val_str = if self.unit.is_empty() {
                    format_compact(v)
                } else {
                    format!("{}{}", format_compact(v), self.unit)
                };
                rows.push((s.color, s.name.clone(), val_str));
            }
            let title = self.categories.get(ai).map_or("", String::as_str);
            sdf::draw_tooltip(
                ctx.scene,
                ctx.text,
                ctx.clip,
                ctx.bounds,
                ax,
                min_y,
                title,
                &rows,
                self.style.tooltip_fill.unwrap_or(colors.surface_elevated),
                self.style.tooltip_border.unwrap_or(colors.border),
                self.style.tooltip_text.unwrap_or(colors.foreground),
            )?;
        }

        if show_leg {
            let leg_rect = Rect::new(bl + pad, bb - 22, (br - bl - pad * 2).max(1), 20);
            let items: Vec<(Color, String)> = self
                .series
                .iter()
                .map(|s| (s.color, s.name.clone()))
                .collect();
            sdf::draw_bottom_legend(ctx.scene, ctx.text, ctx.clip, leg_rect, &items, lbl_col)?;
        }
        Ok(())
    }
}

impl From<LineChart> for Custom {
    fn from(chart: LineChart) -> Self {
        chart.view()
    }
}

/// Smooth anti-aliased Area chart (built on [`LineChart`] with vertical gradient fade enabled
/// by default and one-call `.stacked(true)` for stacked area charts).
#[derive(Clone, Debug)]
pub struct AreaChart(LineChart);

impl AreaChart {
    pub fn new(key: &'static str, title: impl Into<String>) -> Self {
        Self(LineChart::new(key, title).fill_alpha(96))
    }

    pub fn categories(mut self, labels: &[&str]) -> Self {
        self.0 = self.0.categories(labels);
        self
    }

    pub fn series(mut self, series: ChartSeries) -> Self {
        self.0 = self.0.series(series);
        self
    }

    pub fn series_auto(mut self, name: impl Into<String>, values: impl Into<Vec<f64>>) -> Self {
        self.0 = self.0.series_auto(name, values);
        self
    }

    pub fn smooth(mut self, smooth: bool) -> Self {
        self.0 = self.0.smooth(smooth);
        self
    }

    pub fn step(mut self, step: bool) -> Self {
        self.0 = self.0.step(step);
        self
    }

    pub fn stacked(mut self, stacked: bool) -> Self {
        self.0 = self.0.stacked(stacked);
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        self.0 = self.0.stroke_width(width);
        self
    }

    pub fn fill_alpha(mut self, alpha: u8) -> Self {
        self.0 = self.0.fill_alpha(alpha);
        self
    }

    pub fn show_dots(mut self, show: bool) -> Self {
        self.0 = self.0.show_dots(show);
        self
    }

    pub fn active_index(mut self, index: Option<usize>) -> Self {
        self.0 = self.0.active_index(index);
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.0 = self.0.unit(unit);
        self
    }

    pub fn show_grid(mut self, show: bool) -> Self {
        self.0 = self.0.show_grid(show);
        self
    }

    pub fn show_axes(mut self, show: bool) -> Self {
        self.0 = self.0.show_axes(show);
        self
    }

    pub fn legend(mut self, legend: ChartLegend) -> Self {
        self.0 = self.0.legend(legend);
        self
    }

    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.0 = self.0.size(width, height);
        self
    }

    pub fn style(mut self, style: ChartStyle) -> Self {
        self.0 = self.0.style(style);
        self
    }

    pub fn view(self) -> Custom {
        self.0.view()
    }
}

impl From<AreaChart> for Custom {
    fn from(chart: AreaChart) -> Self {
        chart.view()
    }
}
