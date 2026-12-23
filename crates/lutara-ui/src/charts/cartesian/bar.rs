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
