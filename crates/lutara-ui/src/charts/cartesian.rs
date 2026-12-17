//! Cartesian and inline declarative charts: [`BarChart`], [`LineChart`], [`AreaChart`],
//! [`HeatmapChart`], and [`Sparkline`].

use super::{ChartLegend, ChartSeries, ChartStyle, format_compact, pick_color};
use crate::{Color, Custom, palette};

#[cfg(feature = "text")]
use super::{contrast_ink, sdf};
#[cfg(feature = "text")]
use crate::core::TextStyleExt;
#[cfg(feature = "text")]
use crate::{CustomPaint, Rect, TextStyle};

/// Bar orientation for [`BarChart`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// Series layout mode for [`BarChart`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarMode {
    #[default]
    Grouped,
    Stacked,
}

/// Declarative Bar chart supporting vertical, horizontal, grouped, and stacked bars,
/// customizable corner radius, subtle gridlines, value callouts, active-column spotlight +
/// tooltip, and legend. Rendered purely with vector quads (`0 B` mask cache).
#[derive(Clone, Debug)]
pub struct BarChart {
    key: &'static str,
    title: String,
    categories: Vec<String>,
    series: Vec<ChartSeries>,
    orientation: BarOrientation,
    mode: BarMode,
    bar_radius: u8,
    bar_gap: u8,
    group_gap: u8,
    active_index: Option<usize>,
    unit: String,
    width: u16,
    height: u16,
    style: ChartStyle,
}

impl BarChart {
    pub fn new(key: &'static str, title: impl Into<String>) -> Self {
        Self {
            key,
            title: title.into(),
            categories: Vec::new(),
            series: Vec::new(),
            orientation: BarOrientation::Vertical,
            mode: BarMode::Grouped,
            bar_radius: 5,
            bar_gap: 4,
            group_gap: 14,
            active_index: None,
            unit: String::new(),
            width: 420,
            height: 230,
            style: ChartStyle::new()
                .show_grid(true)
                .show_axes(true)
                .legend(ChartLegend::Bottom),
        }
    }

    pub fn categories(mut self, labels: &[&str]) -> Self {
        self.categories = labels.iter().take(48).map(|&s| s.to_owned()).collect();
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

    pub fn orientation(mut self, orientation: BarOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn mode(mut self, mode: BarMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn bar_radius(mut self, pixels: u8) -> Self {
        self.bar_radius = pixels.min(20);
        self
    }

    pub fn bar_gap(mut self, pixels: u8) -> Self {
        self.bar_gap = pixels.min(24);
        self
    }

    pub fn group_gap(mut self, pixels: u8) -> Self {
        self.group_gap = pixels.min(48);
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

    pub fn show_values(mut self, show: bool) -> Self {
        self.style = self.style.show_values(show);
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
        let summary = format!(
            "{} series · {} bars",
            self.series.len(),
            self.categories.len()
        );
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
        let n_cats = self.categories.len().max(
            self.series
                .iter()
                .map(|s| s.values.len())
                .max()
                .unwrap_or(0),
        );
        if n_cats == 0 || self.series.is_empty() {
            return Ok(());
        }
        let colors = ctx.theme.colors;
        let [bl, bt, br, bb] = ctx.bounds.edges();
        let pad = i32::from(self.style.padding.unwrap_or(8));
        let show_grid = self.style.show_grid.unwrap_or(true);
        let show_axes = self.style.show_axes.unwrap_or(true);
        let show_values = self.style.show_values.unwrap_or(false);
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

        let mut max_v = 0.0f64;
        for c in 0..n_cats {
            match self.mode {
                BarMode::Grouped => {
                    for s in &self.series {
                        if let Some(&v) = s.values.get(c)
                            && v.is_finite()
                        {
                            max_v = max_v.max(v.max(0.0));
                        }
                    }
                }
                BarMode::Stacked => {
                    let sum: f64 = self
                        .series
                        .iter()
                        .filter_map(|s| s.values.get(c).copied())
                        .filter(|v| v.is_finite() && *v > 0.0)
                        .sum();
                    max_v = max_v.max(sum);
                }
            }
        }
        let nice_max = nice_ceil(max_v.max(1.0));
        let fmt_val = |v: f64| -> String {
            if self.unit.is_empty() {
                format_compact(v)
            } else {
                format!("{}{}", format_compact(v), self.unit)
            }
        };

        match self.orientation {
            BarOrientation::Vertical => {
                let left_m = if show_axes { 40 } else { pad };
                let bot_m = if show_axes { lh + 8 } else { 4 } + leg_h;
                let top_m = if show_values { lh + 6 } else { 8 };
                let pl = bl + left_m;
                let pt = bt + top_m;
                let pr = br - pad;
                let pb = bb - bot_m;
                let pw = (pr - pl).max(20);
                let ph = (pb - pt).max(20);

                // Horizontal gridlines & Y ticks.
                let ticks = 4;
                for i in 0..=ticks {
                    let t = i as f64 / ticks as f64;
                    let y = pb - (ph as f64 * t).round() as i32;
                    if show_grid {
                        ctx.scene.rect(Rect::new(pl, y, pw, 1), ctx.clip, grid_col);
                    }
                    if show_axes {
                        let label = format_compact(nice_max * t);
                        ctx.text.append_text_right(
                            ctx.scene,
                            &label,
                            tick_style,
                            Rect::new(bl, y - lh / 2, (pl - bl - 6).max(8), lh),
                            ctx.clip,
                        )?;
                    }
                }

                let group_w = pw as f32 / n_cats as f32;
                let g_gap = f32::from(self.group_gap).min(group_w * 0.42);
                let inner_w = (group_w - g_gap).max(4.0);
                let n_ser = self.series.len();
                let mut tip_anchor: Option<(i32, i32)> = None;

                for c in 0..n_cats {
                    let gx = pl as f32 + (c as f32) * group_w;
                    if self.active_index == Some(c) {
                        ctx.scene.rounded_rect(
                            Rect::new(
                                gx.round() as i32 + 1,
                                pt,
                                (group_w.round() as i32 - 2).max(2),
                                ph,
                            ),
                            ctx.clip,
                            6,
                            colors.foreground.opacity(14),
                        );
                    }
                    match self.mode {
                        BarMode::Grouped => {
                            let b_gap = if n_ser > 1 {
                                f32::from(self.bar_gap).min(inner_w * 0.25)
                            } else {
                                0.0
                            };
                            let bar_w = ((inner_w - b_gap * (n_ser.saturating_sub(1) as f32))
                                / n_ser as f32)
                                .max(3.0);
                            let mut highest_y = pb;
                            for (si, s) in self.series.iter().enumerate() {
                                let v = s.values.get(c).copied().unwrap_or(0.0).max(0.0);
                                let bh = ((v / nice_max) * ph as f64).round() as i32;
                                let bx = (gx + g_gap * 0.5 + (si as f32) * (bar_w + b_gap)).round()
                                    as i32;
                                let bw = bar_w.round().max(2.0) as i32;
                                if bh > 0 {
                                    let by = pb - bh;
                                    highest_y = highest_y.min(by);
                                    let rad =
                                        self.bar_radius.min((bw / 2).min(bh / 2).max(0) as u8);
                                    ctx.scene.rounded_rect(
                                        Rect::new(bx, by, bw, bh),
                                        ctx.clip,
                                        rad,
                                        s.color,
                                    );
                                    if show_values && n_ser <= 2 {
                                        ctx.text.append_text_centered(
                                            ctx.scene,
                                            &fmt_val(v),
                                            tick_style,
                                            Rect::new(bx - 8, by - lh - 2, bw + 16, lh),
                                            ctx.clip,
                                        )?;
                                    }
                                }
                            }
                            if self.active_index == Some(c) {
                                tip_anchor = Some(((gx + group_w * 0.5).round() as i32, highest_y));
                            }
                        }
                        BarMode::Stacked => {
                            let bx = (gx + g_gap * 0.5).round() as i32;
                            let bw = inner_w.round().max(4.0) as i32;
                            let mut cur_y = pb;
                            let total_c: f64 = self
                                .series
                                .iter()
                                .filter_map(|s| s.values.get(c).copied())
                                .filter(|v| v.is_finite() && *v > 0.0)
                                .sum();
                            for (si, s) in self.series.iter().enumerate() {
                                let v = s.values.get(c).copied().unwrap_or(0.0).max(0.0);
                                let seg_h = ((v / nice_max) * ph as f64).round() as i32;
                                if seg_h <= 0 {
                                    continue;
                                }
                                let next_y = (cur_y - seg_h).max(pt);
                                let draw_h = (cur_y - next_y).max(1);
                                let is_top = si + 1 == self.series.len()
                                    || self.series[si + 1..]
                                        .iter()
                                        .all(|o| o.values.get(c).copied().unwrap_or(0.0) <= 0.0);
                                let rad = if is_top {
                                    self.bar_radius.min((bw / 2).min(draw_h / 2).max(0) as u8)
                                } else {
                                    2.min((draw_h / 2) as u8)
                                };
                                ctx.scene.rounded_rect(
                                    Rect::new(bx, next_y, bw, draw_h),
                                    ctx.clip,
                                    rad,
                                    s.color,
                                );
                                cur_y = next_y - 1;
                            }
                            if show_values && total_c > 0.0 {
                                ctx.text.append_text_centered(
                                    ctx.scene,
                                    &fmt_val(total_c),
                                    tick_style,
                                    Rect::new(bx - 10, cur_y - lh - 2, bw + 20, lh),
                                    ctx.clip,
                                )?;
                            }
                            if self.active_index == Some(c) {
                                tip_anchor = Some((bx + bw / 2, cur_y));
                            }
                        }
                    }
                    if show_axes && let Some(cat) = self.categories.get(c) {
                        ctx.text.append_text_centered(
                            ctx.scene,
                            cat,
                            tick_style,
                            Rect::new(
                                gx.round() as i32,
                                pb + 4,
                                group_w.round().max(16.0) as i32,
                                lh,
                            ),
                            ctx.clip,
                        )?;
                    }
                }

                if let (Some(c), Some((ax, ay))) = (self.active_index, tip_anchor) {
                    let title = self.categories.get(c).map_or("", String::as_str);
                    let rows: Vec<(Color, String, String)> = self
                        .series
                        .iter()
                        .map(|s| {
                            let v = s.values.get(c).copied().unwrap_or(0.0);
                            (s.color, s.name.clone(), fmt_val(v))
                        })
                        .collect();
                    sdf::draw_tooltip(
                        ctx.scene,
                        ctx.text,
                        ctx.clip,
                        ctx.bounds,
                        ax,
                        ay,
                        title,
                        &rows,
                        self.style.tooltip_fill.unwrap_or(colors.surface_elevated),
                        self.style.tooltip_border.unwrap_or(colors.border),
                        self.style.tooltip_text.unwrap_or(colors.foreground),
                    )?;
                }
            }
            BarOrientation::Horizontal => {
                let left_m = if show_axes { 68 } else { pad };
                let right_m = if show_values { 42 } else { pad + 6 };
                let bot_m = if show_axes { lh + 6 } else { 4 } + leg_h;
                let pl = bl + left_m;
                let pt = bt + pad;
                let pr = br - right_m;
                let pb = bb - bot_m;
                let pw = (pr - pl).max(20);
                let ph = (pb - pt).max(20);

                for i in 0..=4 {
                    let t = i as f64 / 4.0;
                    let x = pl + (pw as f64 * t).round() as i32;
                    if show_grid {
                        ctx.scene.rect(Rect::new(x, pt, 1, ph), ctx.clip, grid_col);
                    }
                    if show_axes {
                        ctx.text.append_text_centered(
                            ctx.scene,
                            &format_compact(nice_max * t),
                            tick_style,
                            Rect::new(x - 18, pb + 3, 36, lh),
                            ctx.clip,
                        )?;
                    }
                }
                let row_h = ph as f32 / n_cats as f32;
                let g_gap = f32::from(self.group_gap).min(row_h * 0.42);
                let inner_h = (row_h - g_gap).max(4.0);
                let n_ser = self.series.len();
                for c in 0..n_cats {
                    let gy = pt as f32 + (c as f32) * row_h;
                    if show_axes && let Some(cat) = self.categories.get(c) {
                        ctx.text.append_text_right(
                            ctx.scene,
                            cat,
                            tick_style,
                            Rect::new(
                                bl + 2,
                                (gy + (row_h - lh as f32) * 0.5).round() as i32,
                                (pl - bl - 10).max(16),
                                lh,
                            ),
                            ctx.clip,
                        )?;
                    }
                    match self.mode {
                        BarMode::Grouped => {
                            let b_gap = if n_ser > 1 {
                                f32::from(self.bar_gap).min(inner_h * 0.25)
                            } else {
                                0.0
                            };
                            let bar_h = ((inner_h - b_gap * (n_ser.saturating_sub(1) as f32))
                                / n_ser as f32)
                                .max(3.0);
                            for (si, s) in self.series.iter().enumerate() {
                                let v = s.values.get(c).copied().unwrap_or(0.0).max(0.0);
                                let bw = ((v / nice_max) * pw as f64).round() as i32;
                                let by = (gy + g_gap * 0.5 + (si as f32) * (bar_h + b_gap)).round()
                                    as i32;
                                let bh = bar_h.round().max(2.0) as i32;
                                if bw > 0 {
                                    let rad =
                                        self.bar_radius.min((bw / 2).min(bh / 2).max(0) as u8);
                                    ctx.scene.rounded_rect(
                                        Rect::new(pl, by, bw, bh),
                                        ctx.clip,
                                        rad,
                                        s.color,
                                    );
                                    if show_values {
                                        ctx.text.append_text(
                                            ctx.scene,
                                            &fmt_val(v),
                                            tick_style,
                                            Rect::new(pl + bw + 5, by + (bh - lh) / 2, 38, lh),
                                            ctx.clip,
                                        )?;
                                    }
                                }
                            }
                        }
                        BarMode::Stacked => {
                            let by = (gy + g_gap * 0.5).round() as i32;
                            let bh = inner_h.round().max(4.0) as i32;
                            let mut cur_x = pl;
                            for s in &self.series {
                                let v = s.values.get(c).copied().unwrap_or(0.0).max(0.0);
                                let sw = ((v / nice_max) * pw as f64).round() as i32;
                                if sw <= 0 {
                                    continue;
                                }
                                let rad = self.bar_radius.min((sw / 2).min(bh / 2).max(0) as u8);
                                ctx.scene.rounded_rect(
                                    Rect::new(cur_x, by, sw, bh),
                                    ctx.clip,
                                    rad,
                                    s.color,
                                );
                                cur_x += sw + 1;
                            }
                        }
                    }
                }
            }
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

impl From<BarChart> for Custom {
    fn from(chart: BarChart) -> Self {
        chart.view()
    }
}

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
            sdf::draw_smooth_area(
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
            sdf::draw_smooth_polyline(ctx.scene, ctx.clip, plot, &curves[si], sw, s.color);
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
            sdf::draw_smooth_area(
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
        sdf::draw_smooth_polyline(ctx.scene, ctx.clip, plot, &curve, self.stroke_width, col);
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
fn nice_ceil(value: f64) -> f64 {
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
