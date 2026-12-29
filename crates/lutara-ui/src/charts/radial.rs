//! Radial and geometric declarative charts: [`DonutChart`] (and Pie), [`RadialBarChart`],
//! [`RadarChart`], and [`FunnelChart`]. All shapes use analytic subpixel anti-aliased SDFs.

use super::{ChartLegend, ChartSeries, ChartSlice, ChartStyle, format_compact, pick_color};
use crate::{BackdropBlur, Color, Custom, LiquidGlass, Rect};

#[cfg(feature = "text")]
use super::{contrast_ink, sdf};
#[cfg(feature = "text")]
use crate::core::{RectExt, TextStyleExt};
#[cfg(feature = "text")]
use crate::{CustomPaint, TextStyle};

/// Modern anti-aliased Donut and Pie chart widget with customizable inner hole ratio,
/// slice gap (`pad_angle`), rounded arc caps, active-slice explode pull-out, centered KPI
/// readout, optional `LiquidGlass` / `BackdropBlur` center hub, and legend.
#[derive(Clone, Debug)]
pub struct DonutChart {
    key: &'static str,
    title: String,
    slices: Vec<ChartSlice>,
    inner_ratio: f32,
    pad_angle_deg: f32,
    start_angle_deg: f32,
    rounded_caps: bool,
    active_slice: Option<usize>,
    explode_px: u8,
    center_title: String,
    center_value: String,
    center_glass: Option<LiquidGlass>,
    center_blur: Option<BackdropBlur>,
    show_percentages: bool,
    width: u16,
    height: u16,
    style: ChartStyle,
}

impl DonutChart {
    /// Create a modern Donut chart (`inner_ratio = 0.64`, `2.5°` slice gap, rounded caps).
    pub fn new(key: &'static str, title: impl Into<String>) -> Self {
        Self {
            key,
            title: title.into(),
            slices: Vec::new(),
            inner_ratio: 0.64,
            pad_angle_deg: 2.5,
            start_angle_deg: -90.0,
            rounded_caps: true,
            active_slice: None,
            explode_px: 6,
            center_title: String::new(),
            center_value: String::new(),
            center_glass: None,
            center_blur: None,
            show_percentages: true,
            width: 340,
            height: 210,
            style: ChartStyle::new().legend(ChartLegend::Right),
        }
    }

    /// Create a full Pie chart (`inner_ratio = 0.0`, `1.8°` clean radial gap between slices).
    pub fn pie(key: &'static str, title: impl Into<String>) -> Self {
        Self::new(key, title)
            .inner_ratio(0.0)
            .pad_angle(1.8)
            .rounded_caps(false)
    }

    /// Append one slice with explicit label, value, and color.
    pub fn slice(mut self, label: impl Into<String>, value: f64, color: Color) -> Self {
        if self.slices.len() < 32 {
            self.slices.push(ChartSlice::new(label, value, color));
        }
        self
    }

    /// Append one slice using the next color from [`super::DEFAULT_CHART_PALETTE`].
    pub fn slice_auto(mut self, label: impl Into<String>, value: f64) -> Self {
        let col = pick_color(self.slices.len());
        self.slices.push(ChartSlice::new(label, value, col));
        self
    }

    /// Replace all slices at once.
    pub fn slices(mut self, slices: impl Into<Vec<ChartSlice>>) -> Self {
        let mut s = slices.into();
        s.truncate(32);
        self.slices = s;
        self
    }

    /// Inner cutout ratio (`0.0` = solid Pie, `0.55..=0.72` = modern Donut, clamped `0.0..=0.88`).
    pub fn inner_ratio(mut self, ratio: f32) -> Self {
        if ratio.is_finite() {
            self.inner_ratio = ratio.clamp(0.0, 0.88);
        }
        self
    }

    /// Angular spacing between neighboring slices in degrees (`0.0..=12.0`).
    pub fn pad_angle(mut self, degrees: f32) -> Self {
        if degrees.is_finite() {
            self.pad_angle_deg = degrees.clamp(0.0, 12.0);
        }
        self
    }

    /// Starting angle in degrees (`-90.0` = 12 o'clock).
    pub fn start_angle(mut self, degrees: f32) -> Self {
        if degrees.is_finite() {
            self.start_angle_deg = degrees;
        }
        self
    }

    /// Toggle smooth rounded endcaps on donut ring segments (`true` by default for donuts).
    pub fn rounded_caps(mut self, rounded: bool) -> Self {
        self.rounded_caps = rounded;
        self
    }

    /// Highlight and pull out one slice radially by `explode` pixels.
    pub fn active_slice(mut self, index: Option<usize>) -> Self {
        self.active_slice = index;
        self
    }

    /// Radial pull-out distance in logical pixels for the active slice (`0..=20`, default `6`).
    pub fn explode(mut self, pixels: u8) -> Self {
        self.explode_px = pixels.min(20);
        self
    }

    /// Optically centered KPI readout inside the donut hole (`value` bold above `title` muted).
    pub fn center_label(mut self, value: impl Into<String>, title: impl Into<String>) -> Self {
        self.center_value = value.into();
        self.center_title = title.into();
        self
    }

    /// Place a refracting [`LiquidGlass`] crystal hub inside the donut hole.
    pub fn center_liquid_glass(mut self, glass: LiquidGlass) -> Self {
        self.center_glass = Some(glass);
        self.center_blur = None;
        self
    }

    /// Place a frosted [`BackdropBlur`] hub inside the donut hole.
    pub fn center_backdrop(mut self, blur: BackdropBlur) -> Self {
        self.center_blur = Some(blur);
        self.center_glass = None;
        self
    }

    /// Ergonomic preset for a Liquid Glass center hub inside the donut hole.
    pub fn liquid_center(self) -> Self {
        self.center_liquid_glass(
            LiquidGlass::capsule()
                .bevel(12)
                .refraction(16)
                .magnification(110)
                .dispersion(8)
                .rim_light(98)
                .specular(128)
                .edge_absorption(70)
                .tint(Color(255, 255, 255, 28)),
        )
    }

    pub fn legend(mut self, legend: ChartLegend) -> Self {
        self.style = self.style.legend(legend);
        self
    }

    pub fn show_percentages(mut self, show: bool) -> Self {
        self.show_percentages = show;
        self
    }

    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.width = width.clamp(80, 1200);
        self.height = height.clamp(80, 900);
        self
    }

    pub fn style(mut self, style: ChartStyle) -> Self {
        self.style = style;
        self
    }

    /// Deterministic polar hit-test returning the slice index under logical point `(x, y)`.
    pub fn hit_test(&self, bounds: Rect, x: i32, y: i32) -> Option<usize> {
        let total: f64 = self
            .slices
            .iter()
            .filter(|s| s.value.is_finite() && s.value > 0.0)
            .map(|s| s.value)
            .sum();
        if total <= 0.0 {
            return None;
        }
        let (cx, cy, outer_r, inner_r) = self.ring_geom(bounds);
        let dx = x as f32 - cx;
        let dy = y as f32 - cy;
        let dist = dx.hypot(dy);
        if dist < inner_r || dist > outer_r + f32::from(self.explode_px) {
            return None;
        }
        let start = self.start_angle_deg.to_radians();
        let rel = (dy.atan2(dx) - start).rem_euclid(std::f32::consts::TAU);
        let target = (f64::from(rel) / std::f64::consts::TAU) * total;
        let mut acc = 0.0;
        for (idx, s) in self.slices.iter().enumerate() {
            if !s.value.is_finite() || s.value <= 0.0 {
                continue;
            }
            acc += s.value;
            if target <= acc {
                return Some(idx);
            }
        }
        None
    }

    fn ring_geom(&self, bounds: Rect) -> (f32, f32, f32, f32) {
        let [bl, bt, br, bb] = bounds.edges();
        let pad = i32::from(self.style.padding.unwrap_or(6));
        let legend = self.style.legend.unwrap_or(ChartLegend::Right);
        let bw = br.saturating_sub(bl).max(1);
        let bh = bb.saturating_sub(bt).max(1);
        let (dial_l, dial_t, dial_w, dial_h) = match legend {
            ChartLegend::Right if bw >= 220 => {
                let leg_w = (bw * 44 / 100).clamp(112, 184);
                (
                    bl + pad,
                    bt + pad,
                    (bw - leg_w - pad * 2).max(40),
                    (bh - pad * 2).max(40),
                )
            }
            ChartLegend::Bottom if bh >= 130 => (
                bl + pad,
                bt + pad,
                (bw - pad * 2).max(40),
                (bh - 28 - pad * 2).max(40),
            ),
            _ => (
                bl + pad,
                bt + pad,
                (bw - pad * 2).max(40),
                (bh - pad * 2).max(40),
            ),
        };
        let cx = dial_l as f32 + dial_w as f32 * 0.5;
        let cy = dial_t as f32 + dial_h as f32 * 0.5;
        let explode_pad = if self.active_slice.is_some() {
            f32::from(self.explode_px) + 2.0
        } else {
            2.0
        };
        let outer_r = (dial_w.min(dial_h) as f32 * 0.5 - explode_pad).max(12.0);
        let inner_r = outer_r * self.inner_ratio;
        (cx, cy, outer_r, inner_r)
    }

    /// Build the declarative [`Custom`] widget ready for `Column::custom`, `Row::custom`, or `Card`.
    pub fn view(self) -> Custom {
        let total: f64 = self
            .slices
            .iter()
            .filter(|s| s.value.is_finite() && s.value > 0.0)
            .map(|s| s.value)
            .sum();
        let summary = if !self.center_value.is_empty() {
            self.center_value.clone()
        } else {
            format!("{} slices · {}", self.slices.len(), format_compact(total))
        };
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
        use std::f32::consts::TAU;

        let colors = ctx.theme.colors;
        let total: f64 = self
            .slices
            .iter()
            .filter(|s| s.value.is_finite() && s.value > 0.0)
            .map(|s| s.value)
            .sum();
        if total <= 0.0 {
            return Ok(());
        }

        let (cx, cy, outer_r, inner_r) = self.ring_geom(ctx.bounds);
        let mid_r = (outer_r + inner_r) * 0.5;
        let half_w = (outer_r - inner_r) * 0.5;
        let active_slices: usize = self.slices.iter().filter(|s| s.value > 0.0).count();
        let pad_rad = if active_slices > 1 {
            self.pad_angle_deg.to_radians()
        } else {
            0.0
        };
        let gap_px = if active_slices > 1 {
            (pad_rad * outer_r * 0.42).clamp(0.0, 5.0)
        } else {
            0.0
        };

        // Optional inner center hub (LiquidGlass or BackdropBlur) drawn before slices or centered cleanly.
        if inner_r >= 14.0 {
            let hub_d = ((inner_r * 2.0 - 8.0).max(16.0)).round() as i32;
            let hub_r = (hub_d / 2).clamp(1, 255) as u8;
            let hub = Rect::new(
                (cx - hub_d as f32 * 0.5).round() as i32,
                (cy - hub_d as f32 * 0.5).round() as i32,
                hub_d,
                hub_d,
            );
            if let Some(glass) = self.center_glass {
                ctx.scene.shadow(
                    Rect::new(hub.left(), hub.top() + 2, hub_d, hub_d),
                    ctx.clip,
                    hub_r,
                    10,
                    Color(0, 0, 0, 54),
                );
                ctx.scene.liquid_glass(hub, ctx.clip, hub_r, glass);
            } else if let Some(blur) = self.center_blur {
                ctx.scene.backdrop(hub, ctx.clip, hub_r, blur);
                ctx.scene
                    .rounded_border(hub, ctx.clip, hub_r, 1, colors.border_subtle);
            }
        }

        // Paint each slice with exact analytic subpixel anti-aliasing.
        let mut cursor = self.start_angle_deg.to_radians();
        for (idx, slice) in self.slices.iter().enumerate() {
            if !slice.value.is_finite() || slice.value <= 0.0 {
                continue;
            }
            let sweep = ((slice.value / total) * f64::from(TAU)) as f32;
            let a0 = cursor;
            let a1 = cursor + sweep;
            cursor = a1;

            let is_active = self.active_slice == Some(idx);
            let mid_a = (a0 + a1) * 0.5;
            let shift = if is_active {
                f32::from(self.explode_px)
            } else {
                0.0
            };
            let scx = cx + shift * mid_a.cos();
            let scy = cy + shift * mid_a.sin();
            let box_r = outer_r.ceil() as i32 + 2;
            let x0 = (scx.floor() as i32 - box_r).max(ctx.bounds.left() - 2);
            let y0 = (scy.floor() as i32 - box_r).max(ctx.bounds.top() - 2);
            let x1 = (scx.ceil() as i32 + box_r).min(ctx.bounds.right() + 2);
            let y1 = (scy.ceil() as i32 + box_r).min(ctx.bounds.bottom() + 2);
            let w = (x1 - x0).max(0) as usize;
            let h = (y1 - y0).max(0) as usize;
            if w == 0 || h == 0 {
                continue;
            }
            let lc = (scx - x0 as f32, scy - y0 as f32);
            let use_rounded_arc = self.rounded_caps && inner_r >= 6.0 && half_w >= 2.0;
            let cap_ang = if use_rounded_arc && mid_r > half_w {
                (half_w / mid_r).min(0.98).asin()
            } else {
                0.0
            };
            let arc_a0 = a0 + cap_ang + pad_rad * 0.5;
            let arc_a1 = a1 - cap_ang - pad_rad * 0.5;
            let rounded_fits = use_rounded_arc && (active_slices == 1 || arc_a1 > arc_a0 + 0.01);

            let mut kh = sdf::MaskHasher::new(0x444F_4E55);
            kh.u64(w as u64);
            kh.u64(h as u64);
            kh.f32(lc.0);
            kh.f32(lc.1);
            kh.f32(inner_r);
            kh.f32(outer_r);
            kh.f32(a0);
            kh.f32(a1);
            kh.f32(gap_px);
            kh.f32(pad_rad);
            kh.u64((u64::from(rounded_fits) << 1) | u64::from(active_slices == 1));
            sdf::emit_cached_tight_mask(
                ctx.text,
                ctx.scene,
                ctx.clip,
                x0,
                y0,
                w,
                h,
                slice.color,
                kh.finish(),
                || {
                    let mut cov = vec![0u8; w * h];
                    for row in 0..h {
                        let py = row as f32 + 0.5;
                        let base = row * w;
                        for col in 0..w {
                            let px = col as f32 + 0.5;
                            let d = if active_slices == 1 {
                                if inner_r > 0.5 {
                                    sdf::sd_ring((px, py), lc, mid_r, half_w)
                                } else {
                                    (px - lc.0).hypot(py - lc.1) - outer_r
                                }
                            } else if rounded_fits {
                                sdf::sd_arc((px, py), lc, mid_r, arc_a0, arc_a1) - half_w
                            } else {
                                sdf::sd_annular_sector(
                                    (px, py),
                                    lc,
                                    inner_r,
                                    outer_r,
                                    a0,
                                    a1,
                                    gap_px,
                                )
                            };
                            let c = ((0.5 - d).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                            if c > 0 {
                                cov[base + col] = c;
                            }
                        }
                    }
                    cov
                },
            );
        }

        // Centered KPI value & caption inside the donut hole.
        if inner_r >= 22.0 && (!self.center_value.is_empty() || !self.center_title.is_empty()) {
            let max_w = (inner_r * 1.85).round() as i32;
            let val_sz = (inner_r * 0.38).clamp(12.0, 24.0).round() as u8;
            let val_style = TextStyle::new(val_sz, colors.foreground).weight(700);
            let sub_style = TextStyle::new(11, self.style.label_color.unwrap_or(colors.muted));
            let val_h = if self.center_value.is_empty() {
                0
            } else {
                val_style.line_height()
            };
            let sub_h = if self.center_title.is_empty() {
                0
            } else {
                sub_style.line_height()
            };
            let total_h = val_h + sub_h + if val_h > 0 && sub_h > 0 { 2 } else { 0 };
            let mut y = (cy - total_h as f32 * 0.5).round() as i32;
            let left = (cx - max_w as f32 * 0.5).round() as i32;
            if !self.center_value.is_empty() {
                ctx.text.append_text_centered(
                    ctx.scene,
                    &self.center_value,
                    val_style,
                    Rect::new(left, y, max_w, val_h),
                    ctx.clip,
                )?;
                y += val_h + 2;
            }
            if !self.center_title.is_empty() {
                ctx.text.append_text_centered(
                    ctx.scene,
                    &self.center_title,
                    sub_style,
                    Rect::new(left, y, max_w, sub_h),
                    ctx.clip,
                )?;
            }
        }

        // Legend (Right or Bottom).
        let [bl, bt, br, bb] = ctx.bounds.edges();
        let pad = i32::from(self.style.padding.unwrap_or(6));
        let lbl_col = self.style.label_color.unwrap_or(colors.muted);
        match self.style.legend.unwrap_or(ChartLegend::Right) {
            ChartLegend::Right if br - bl >= 220 => {
                let leg_w = ((br - bl) * 44 / 100).clamp(112, 184);
                let leg_rect = Rect::new(
                    br - leg_w - pad,
                    bt + pad,
                    leg_w,
                    (bb - bt - pad * 2).max(1),
                );
                let items: Vec<(Color, String, String)> = self
                    .slices
                    .iter()
                    .filter(|s| s.value > 0.0)
                    .map(|s| {
                        let right = if self.show_percentages {
                            format!("{:.0}%", (s.value / total) * 100.0)
                        } else {
                            format_compact(s.value)
                        };
                        (s.color, s.label.clone(), right)
                    })
                    .collect();
                sdf::draw_right_legend(
                    ctx.scene,
                    ctx.text,
                    ctx.clip,
                    leg_rect,
                    &items,
                    lbl_col,
                    colors.foreground,
                )?;
            }
            ChartLegend::Bottom if bb - bt >= 130 => {
                let leg_rect = Rect::new(bl + pad, bb - 24 - pad, (br - bl - pad * 2).max(1), 22);
                let items: Vec<(Color, String)> = self
                    .slices
                    .iter()
                    .filter(|s| s.value > 0.0)
                    .map(|s| (s.color, s.label.clone()))
                    .collect();
                sdf::draw_bottom_legend(ctx.scene, ctx.text, ctx.clip, leg_rect, &items, lbl_col)?;
            }
            _ => {}
        }
        Ok(())
    }
}

impl From<DonutChart> for Custom {
    fn from(chart: DonutChart) -> Self {
        chart.view()
    }
}

/// Concentric multi-ring radial progress chart (Apple Activity / KPI rings style)
/// rendered with analytic subpixel anti-aliased arcs.
#[derive(Clone, Debug)]
pub struct RadialBarChart {
    key: &'static str,
    title: String,
    rings: Vec<ChartSlice>,
    ring_thickness: u8,
    ring_gap: u8,
    start_angle_deg: i16,
    sweep_angle_deg: u16,
    track_color: Option<Color>,
    center_title: String,
    center_value: String,
    width: u16,
    height: u16,
    style: ChartStyle,
}

impl RadialBarChart {
    pub fn new(key: &'static str, title: impl Into<String>) -> Self {
        Self {
            key,
            title: title.into(),
            rings: Vec::new(),
            ring_thickness: 10,
            ring_gap: 5,
            start_angle_deg: 270,
            sweep_angle_deg: 360,
            track_color: None,
            center_title: String::new(),
            center_value: String::new(),
            width: 340,
            height: 210,
            style: ChartStyle::new().legend(ChartLegend::Right),
        }
    }

    /// Add one concentric ring (`percent` clamped `0.0..=100.0`, outer ring added first).
    pub fn ring(mut self, label: impl Into<String>, percent: f64, color: Color) -> Self {
        if self.rings.len() < 6 {
            self.rings
                .push(ChartSlice::new(label, percent.clamp(0.0, 100.0), color));
        }
        self
    }

    pub fn ring_thickness(mut self, pixels: u8) -> Self {
        self.ring_thickness = pixels.clamp(4, 20);
        self
    }

    pub fn ring_gap(mut self, pixels: u8) -> Self {
        self.ring_gap = pixels.clamp(2, 16);
        self
    }

    /// Configure arc start (`270` = 12 o'clock, `135` = bottom-left) and sweep (`90..=360`).
    pub fn arc_angles(mut self, start_deg: i16, sweep_deg: u16) -> Self {
        self.start_angle_deg = start_deg.rem_euclid(360);
        self.sweep_angle_deg = sweep_deg.clamp(90, 360);
        self
    }

    pub fn track_color(mut self, color: Color) -> Self {
        self.track_color = Some(color);
        self
    }

    pub fn center_label(mut self, value: impl Into<String>, title: impl Into<String>) -> Self {
        self.center_value = value.into();
        self.center_title = title.into();
        self
    }

    pub fn legend(mut self, legend: ChartLegend) -> Self {
        self.style = self.style.legend(legend);
        self
    }

    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.width = width.clamp(80, 1200);
        self.height = height.clamp(80, 900);
        self
    }

    pub fn style(mut self, style: ChartStyle) -> Self {
        self.style = style;
        self
    }

    pub fn view(self) -> Custom {
        let summary = if !self.center_value.is_empty() {
            self.center_value.clone()
        } else {
            format!("{} rings", self.rings.len())
        };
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
        if self.rings.is_empty() {
            return Ok(());
        }
        let colors = ctx.theme.colors;
        let [bl, bt, br, bb] = ctx.bounds.edges();
        let pad = i32::from(self.style.padding.unwrap_or(6));
        let bw = br.saturating_sub(bl).max(1);
        let bh = bb.saturating_sub(bt).max(1);
        let legend = self.style.legend.unwrap_or(ChartLegend::Right);
        let (dial_l, dial_t, dial_w, dial_h) = match legend {
            ChartLegend::Right if bw >= 220 => {
                let leg_w = (bw * 44 / 100).clamp(112, 184);
                (
                    bl + pad,
                    bt + pad,
                    (bw - leg_w - pad * 2).max(40),
                    (bh - pad * 2).max(40),
                )
            }
            ChartLegend::Bottom if bh >= 130 => (
                bl + pad,
                bt + pad,
                (bw - pad * 2).max(40),
                (bh - 28 - pad * 2).max(40),
            ),
            _ => (
                bl + pad,
                bt + pad,
                (bw - pad * 2).max(40),
                (bh - pad * 2).max(40),
            ),
        };
        let cx = dial_l as f32 + dial_w as f32 * 0.5;
        let cy = dial_t as f32 + dial_h as f32 * 0.5;
        let max_r = (dial_w.min(dial_h) as f32 * 0.5 - 3.0).max(16.0);
        let stroke = f32::from(self.ring_thickness);
        let half_w = stroke * 0.5;
        let step = stroke + f32::from(self.ring_gap);
        let a0 = f32::from(self.start_angle_deg).to_radians();
        let full_sweep = f32::from(self.sweep_angle_deg).to_radians();
        let is_full_circle = self.sweep_angle_deg >= 360;

        let mut innermost_r = max_r;
        for (idx, ring) in self.rings.iter().enumerate() {
            let r = max_r - half_w - (idx as f32) * step;
            if r - half_w < 8.0 {
                break;
            }
            innermost_r = r - half_w;
            let box_r = (r + half_w).ceil() as i32 + 2;
            let x0 = (cx.floor() as i32 - box_r).max(bl - 1);
            let y0 = (cy.floor() as i32 - box_r).max(bt - 1);
            let x1 = (cx.ceil() as i32 + box_r).min(br + 1);
            let y1 = (cy.ceil() as i32 + box_r).min(bb + 1);
            let w = (x1 - x0).max(0) as usize;
            let h = (y1 - y0).max(0) as usize;
            if w == 0 || h == 0 {
                continue;
            }
            let lc = (cx - x0 as f32, cy - y0 as f32);
            let track_col = self.track_color.unwrap_or_else(|| ring.color.opacity(42));
            let frac = (ring.value / 100.0).clamp(0.0, 1.0) as f32;
            let active_sweep = frac * full_sweep;
            let mut tr_cov = vec![0u8; w * h];
            let mut fg_cov = (active_sweep > 0.01).then(|| vec![0u8; w * h]);
            for row in 0..h {
                let py = row as f32 + 0.5;
                let base = row * w;
                for col in 0..w {
                    let px = col as f32 + 0.5;
                    let dt = if is_full_circle {
                        sdf::sd_ring((px, py), lc, r, half_w)
                    } else {
                        sdf::sd_arc((px, py), lc, r, a0, a0 + full_sweep) - half_w
                    };
                    let ct = ((0.5 - dt).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    if ct > 0 {
                        tr_cov[base + col] = ct;
                    }
                    if let Some(ref mut fg) = fg_cov {
                        let df = if active_sweep >= std::f32::consts::TAU - 1e-3 {
                            sdf::sd_ring((px, py), lc, r, half_w)
                        } else {
                            sdf::sd_arc((px, py), lc, r, a0, a0 + active_sweep) - half_w
                        };
                        let cf = ((0.5 - df).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                        if cf > 0 {
                            fg[base + col] = cf;
                        }
                    }
                }
            }
            sdf::emit_tight_mask(ctx.scene, ctx.clip, x0, y0, w, h, track_col, tr_cov);
            if let Some(fg) = fg_cov {
                sdf::emit_tight_mask(ctx.scene, ctx.clip, x0, y0, w, h, ring.color, fg);
            }
        }

        if innermost_r >= 18.0 && (!self.center_value.is_empty() || !self.center_title.is_empty()) {
            let max_w = (innermost_r * 1.9).round() as i32;
            let val_style = TextStyle::new(
                (innermost_r * 0.44).clamp(11.0, 20.0) as u8,
                colors.foreground,
            )
            .weight(700);
            let sub_style = TextStyle::new(10, self.style.label_color.unwrap_or(colors.muted));
            let vh = if self.center_value.is_empty() {
                0
            } else {
                val_style.line_height()
            };
            let sh = if self.center_title.is_empty() {
                0
            } else {
                sub_style.line_height()
            };
            let th = vh + sh + if vh > 0 && sh > 0 { 1 } else { 0 };
            let mut y = (cy - th as f32 * 0.5).round() as i32;
            let left = (cx - max_w as f32 * 0.5).round() as i32;
            if !self.center_value.is_empty() {
                ctx.text.append_text_centered(
                    ctx.scene,
                    &self.center_value,
                    val_style,
                    Rect::new(left, y, max_w, vh),
                    ctx.clip,
                )?;
                y += vh + 1;
            }
            if !self.center_title.is_empty() {
                ctx.text.append_text_centered(
                    ctx.scene,
                    &self.center_title,
                    sub_style,
                    Rect::new(left, y, max_w, sh),
                    ctx.clip,
                )?;
            }
        }

        let lbl_col = self.style.label_color.unwrap_or(colors.muted);
        match legend {
            ChartLegend::Right if bw >= 220 => {
                let leg_w = (bw * 44 / 100).clamp(112, 184);
                let leg_rect = Rect::new(br - leg_w - pad, bt + pad, leg_w, (bh - pad * 2).max(1));
                let items: Vec<(Color, String, String)> = self
                    .rings
                    .iter()
                    .map(|r| (r.color, r.label.clone(), format!("{:.0}%", r.value)))
                    .collect();
                sdf::draw_right_legend(
                    ctx.scene,
                    ctx.text,
                    ctx.clip,
                    leg_rect,
                    &items,
                    lbl_col,
                    colors.foreground,
                )?;
            }
            ChartLegend::Bottom if bh >= 130 => {
                let leg_rect = Rect::new(bl + pad, bb - 24 - pad, (bw - pad * 2).max(1), 22);
                let items: Vec<(Color, String)> = self
                    .rings
                    .iter()
                    .map(|r| (r.color, r.label.clone()))
                    .collect();
                sdf::draw_bottom_legend(ctx.scene, ctx.text, ctx.clip, leg_rect, &items, lbl_col)?;
            }
            _ => {}
        }
        Ok(())
    }
}

impl From<RadialBarChart> for Custom {
    fn from(chart: RadialBarChart) -> Self {
        chart.view()
    }
}

/// Anti-aliased multi-axis Radar / Spider chart supporting polygon or circular webs,
/// multiple series with translucent fills, crisp circular vertices, perimeter axis labels,
/// and customizable legend.
#[derive(Clone, Debug)]
pub struct RadarChart {
    key: &'static str,
    title: String,
    axes: Vec<String>,
    series: Vec<ChartSeries>,
    max_value: f64,
    rings: u8,
    circular_grid: bool,
    fill_alpha: u8,
    stroke_width: f32,
    show_dots: bool,
    show_labels: bool,
    width: u16,
    height: u16,
    style: ChartStyle,
}

impl RadarChart {
    pub fn new(key: &'static str, title: impl Into<String>) -> Self {
        Self {
            key,
            title: title.into(),
            axes: Vec::new(),
            series: Vec::new(),
            max_value: 100.0,
            rings: 4,
            circular_grid: false,
            fill_alpha: 56,
            stroke_width: 2.2,
            show_dots: true,
            show_labels: true,
            width: 320,
            height: 250,
            style: ChartStyle::new().legend(ChartLegend::Bottom),
        }
    }

    pub fn axes(mut self, labels: &[&str]) -> Self {
        self.axes = labels.iter().take(12).map(|&s| s.to_owned()).collect();
        self
    }

    pub fn series(mut self, series: ChartSeries) -> Self {
        if self.series.len() < 6 {
            self.series.push(series);
        }
        self
    }

    pub fn max_value(mut self, max: f64) -> Self {
        if max.is_finite() && max > 0.0 {
            self.max_value = max;
        }
        self
    }

    pub fn rings(mut self, count: u8) -> Self {
        self.rings = count.clamp(1, 8);
        self
    }

    pub fn circular_grid(mut self, circular: bool) -> Self {
        self.circular_grid = circular;
        self
    }

    pub fn fill_alpha(mut self, alpha: u8) -> Self {
        self.fill_alpha = alpha;
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.stroke_width = width.clamp(1.0, 5.0);
        }
        self
    }

    pub fn show_dots(mut self, show: bool) -> Self {
        self.show_dots = show;
        self
    }

    pub fn show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    pub fn legend(mut self, legend: ChartLegend) -> Self {
        self.style = self.style.legend(legend);
        self
    }

    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.width = width.clamp(120, 1200);
        self.height = height.clamp(120, 900);
        self
    }

    pub fn style(mut self, style: ChartStyle) -> Self {
        self.style = style;
        self
    }

    pub fn view(self) -> Custom {
        let summary = format!("{} axes · {} series", self.axes.len(), self.series.len());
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
        use std::f32::consts::{FRAC_PI_2, TAU};

        let n_axes = self.axes.len();
        if n_axes < 3 {
            return Ok(());
        }
        let colors = ctx.theme.colors;
        let [bl, bt, br, bb] = ctx.bounds.edges();
        let pad = i32::from(self.style.padding.unwrap_or(6));
        let legend = self.style.legend.unwrap_or(ChartLegend::Bottom);
        let leg_h = if matches!(legend, ChartLegend::Bottom) && !self.series.is_empty() {
            26
        } else {
            0
        };
        let plot_l = bl + pad;
        let plot_t = bt + pad;
        let plot_w = (br - bl - pad * 2).max(40);
        let plot_h = (bb - bt - pad * 2 - leg_h).max(40);
        let cx = plot_l as f32 + plot_w as f32 * 0.5;
        let cy = plot_t as f32 + plot_h as f32 * 0.5;
        let label_margin = if self.show_labels { 28.0 } else { 8.0 };
        let max_r = (plot_w.min(plot_h) as f32 * 0.5 - label_margin).max(20.0);

        let grid_col = self
            .style
            .grid_color
            .unwrap_or_else(|| colors.border.opacity(140));
        let web_r = max_r.ceil() as i32 + 4;
        let wx0 = (cx.floor() as i32 - web_r).max(bl);
        let wy0 = (cy.floor() as i32 - web_r).max(bt);
        let wx1 = (cx.ceil() as i32 + web_r).min(br);
        let wy1 = (cy.ceil() as i32 + web_r).min(bb);
        let gw = (wx1 - wx0).max(0) as usize;
        let gh = (wy1 - wy0).max(0) as usize;
        if gw > 0 && gh > 0 {
            let lc = (cx - wx0 as f32, cy - wy0 as f32);
            let mut segs: Vec<((f32, f32), (f32, f32))> = Vec::new();
            for i in 0..n_axes {
                let a = -FRAC_PI_2 + TAU * (i as f32 / n_axes as f32);
                segs.push((lc, (lc.0 + max_r * a.cos(), lc.1 + max_r * a.sin())));
            }
            if !self.circular_grid {
                for r_idx in 1..=self.rings {
                    let rad = max_r * (f32::from(r_idx) / f32::from(self.rings));
                    for i in 0..n_axes {
                        let a0 = -FRAC_PI_2 + TAU * (i as f32 / n_axes as f32);
                        let a1 = -FRAC_PI_2 + TAU * (((i + 1) % n_axes) as f32 / n_axes as f32);
                        segs.push((
                            (lc.0 + rad * a0.cos(), lc.1 + rad * a0.sin()),
                            (lc.0 + rad * a1.cos(), lc.1 + rad * a1.sin()),
                        ));
                    }
                }
            }
            let mut cov = vec![0u8; gw * gh];
            for row in 0..gh {
                let py = row as f32 + 0.5;
                let base = row * gw;
                for col in 0..gw {
                    let px = col as f32 + 0.5;
                    let mut d = f32::INFINITY;
                    for &(a, b) in &segs {
                        d = d.min(sdf::sd_seg((px, py), a, b) - 0.55);
                    }
                    if self.circular_grid {
                        let dist = (px - lc.0).hypot(py - lc.1);
                        for r_idx in 1..=self.rings {
                            let rad = max_r * (f32::from(r_idx) / f32::from(self.rings));
                            d = d.min((dist - rad).abs() - 0.55);
                        }
                    }
                    let c = ((0.5 - d).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    if c > 0 {
                        cov[base + col] = c;
                    }
                }
            }
            sdf::emit_tight_mask(ctx.scene, ctx.clip, wx0, wy0, gw, gh, grid_col, cov);
        }

        // Paint each series polygon (smooth AA fill + stroke + crisp dots).
        let plot_area = Rect::new(plot_l, plot_t, plot_w, plot_h);
        for s in &self.series {
            if s.values.len() < n_axes {
                continue;
            }
            let verts: Vec<(f32, f32)> = (0..n_axes)
                .map(|i| {
                    let v = (s.values[i] / self.max_value).clamp(0.0, 1.0) as f32;
                    let a = -FRAC_PI_2 + TAU * (i as f32 / n_axes as f32);
                    (cx + max_r * v * a.cos(), cy + max_r * v * a.sin())
                })
                .collect();
            let fa = s.fill_alpha.unwrap_or(self.fill_alpha);
            let sw = s.stroke_width.unwrap_or(self.stroke_width);
            sdf::draw_smooth_polygon(
                ctx.scene,
                ctx.clip,
                plot_area,
                &verts,
                (fa > 0).then(|| s.color.opacity(fa)),
                Some((s.color, sw)),
            );
            if self.show_dots {
                for &(vx, vy) in &verts {
                    let ix = vx.round() as i32;
                    let iy = vy.round() as i32;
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

        // Axis labels positioned cleanly around the outer perimeter.
        if self.show_labels {
            let lbl_style = TextStyle::new(11, self.style.label_color.unwrap_or(colors.muted));
            let lh = lbl_style.line_height();
            for (i, label) in self.axes.iter().enumerate() {
                let a = -FRAC_PI_2 + TAU * (i as f32 / n_axes as f32);
                let (ca, sa) = (a.cos(), a.sin());
                let lx = cx + (max_r + 14.0) * ca;
                let ly = cy + (max_r + 13.0) * sa;
                let tw = ctx.text.measure(label, lbl_style, None).0 + 4;
                let x = if ca.abs() < 0.22 {
                    (lx - tw as f32 * 0.5).round() as i32
                } else if ca > 0.0 {
                    (lx - 2.0).round() as i32
                } else {
                    (lx - tw as f32 + 2.0).round() as i32
                };
                let y = (ly - lh as f32 * 0.5).round() as i32;
                ctx.text.append_text(
                    ctx.scene,
                    label,
                    lbl_style,
                    Rect::new(x.clamp(bl + 2, (br - tw - 2).max(bl + 2)), y, tw, lh),
                    ctx.clip,
                )?;
            }
        }

        if matches!(legend, ChartLegend::Bottom) && !self.series.is_empty() {
            let leg_rect = Rect::new(bl + pad, bb - 24 - pad, (br - bl - pad * 2).max(1), 22);
            let items: Vec<(Color, String)> = self
                .series
                .iter()
                .map(|s| (s.color, s.name.clone()))
                .collect();
            sdf::draw_bottom_legend(
                ctx.scene,
                ctx.text,
                ctx.clip,
                leg_rect,
                &items,
                self.style.label_color.unwrap_or(colors.muted),
            )?;
        }
        Ok(())
    }
}

impl From<RadarChart> for Custom {
    fn from(chart: RadarChart) -> Self {
        chart.view()
    }
}

/// Anti-aliased conversion / pipeline Funnel chart with smooth sloped trapezoid stages,
/// customizable corner rounding, stage spacing, and automatic contrast-safe labels & rates.
#[derive(Clone, Debug)]
pub struct FunnelChart {
    key: &'static str,
    title: String,
    stages: Vec<ChartSlice>,
    stage_gap: u8,
    corner_radius: u8,
    min_width_ratio: f32,
    show_percentages: bool,
    show_values: bool,
    width: u16,
    height: u16,
    style: ChartStyle,
}

impl FunnelChart {
    pub fn new(key: &'static str, title: impl Into<String>) -> Self {
        Self {
            key,
            title: title.into(),
            stages: Vec::new(),
            stage_gap: 5,
            corner_radius: 6,
            min_width_ratio: 0.36,
            show_percentages: true,
            show_values: true,
            width: 340,
            height: 220,
            style: ChartStyle::new(),
        }
    }

    pub fn stage(mut self, label: impl Into<String>, value: f64, color: Color) -> Self {
        if self.stages.len() < 10 {
            self.stages
                .push(ChartSlice::new(label, value.max(0.0), color));
        }
        self
    }

    pub fn stage_auto(self, label: impl Into<String>, value: f64) -> Self {
        let col = pick_color(self.stages.len());
        self.stage(label, value, col)
    }

    pub fn stage_gap(mut self, pixels: u8) -> Self {
        self.stage_gap = pixels.min(20);
        self
    }

    pub fn corner_radius(mut self, pixels: u8) -> Self {
        self.corner_radius = pixels.min(16);
        self
    }

    pub fn min_width_ratio(mut self, ratio: f32) -> Self {
        if ratio.is_finite() {
            self.min_width_ratio = ratio.clamp(0.15, 0.85);
        }
        self
    }

    pub fn show_percentages(mut self, show: bool) -> Self {
        self.show_percentages = show;
        self
    }

    pub fn show_values(mut self, show: bool) -> Self {
        self.show_values = show;
        self
    }

    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.width = width.clamp(120, 1200);
        self.height = height.clamp(80, 900);
        self
    }

    pub fn style(mut self, style: ChartStyle) -> Self {
        self.style = style;
        self
    }

    pub fn view(self) -> Custom {
        let summary = format!("{} stages", self.stages.len());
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
        let n = self.stages.len();
        if n == 0 {
            return Ok(());
        }
        let max_v = self
            .stages
            .iter()
            .map(|s| s.value)
            .fold(0.0f64, f64::max)
            .max(1e-6);
        let top_v = self.stages[0].value.max(1e-6);
        let [bl, bt, br, bb] = ctx.bounds.edges();
        let pad = i32::from(self.style.padding.unwrap_or(6));
        let avail_w = (br - bl - pad * 2).max(40) as f32;
        let avail_h = (bb - bt - pad * 2).max(32);
        let gap = i32::from(self.stage_gap);
        let stage_h = ((avail_h - gap * (n.saturating_sub(1) as i32)) / (n as i32)).max(18);
        let cx = bl as f32 + (br - bl) as f32 * 0.5;
        let r = f32::from(self.corner_radius).min(stage_h as f32 * 0.35);

        let ratio_for = |v: f64| -> f32 {
            let norm = (v / max_v).clamp(0.0, 1.0) as f32;
            self.min_width_ratio + (1.0 - self.min_width_ratio) * norm
        };

        for (i, stage) in self.stages.iter().enumerate() {
            let y0 = bt + pad + (i as i32) * (stage_h + gap);
            let y1 = y0 + stage_h;
            let top_w = avail_w * ratio_for(stage.value);
            let bot_w = if i + 1 < n {
                avail_w * ratio_for(self.stages[i + 1].value)
            } else {
                (top_w * 0.86).max(avail_w * self.min_width_ratio)
            };
            let h_top = (top_w * 0.5 - r).max(4.0);
            let h_bot = (bot_w * 0.5 - r).max(4.0);
            let iy0 = y0 as f32 + r;
            let iy1 = y1 as f32 - r;
            let verts = [
                (cx - h_top, iy0),
                (cx + h_top, iy0),
                (cx + h_bot, iy1),
                (cx - h_bot, iy1),
            ];
            let bx0 = (cx - top_w.max(bot_w) * 0.5).floor() as i32 - 2;
            let bx1 = (cx + top_w.max(bot_w) * 0.5).ceil() as i32 + 2;
            let bw = (bx1 - bx0).max(0) as usize;
            let bh = (stage_h + 4).max(0) as usize;
            if bw > 0 && bh > 0 {
                let by0 = y0 - 2;
                let lv: [(f32, f32); 4] = verts.map(|(vx, vy)| (vx - bx0 as f32, vy - by0 as f32));
                let mut cov = vec![0u8; bw * bh];
                for row in 0..bh {
                    let py = row as f32 + 0.5;
                    let base = row * bw;
                    for col in 0..bw {
                        let px = col as f32 + 0.5;
                        let mut d_edge = f32::INFINITY;
                        let mut inside = false;
                        let mut j = 3;
                        for k in 0..4 {
                            let a = lv[j];
                            let b = lv[k];
                            d_edge = d_edge.min(sdf::sd_seg((px, py), a, b));
                            if (a.1 > py) != (b.1 > py) {
                                let x_int = a.0 + (py - a.1) * (b.0 - a.0) / (b.1 - a.1);
                                if px < x_int {
                                    inside = !inside;
                                }
                            }
                            j = k;
                        }
                        let sd = (if inside { -d_edge } else { d_edge }) - r;
                        let c = ((0.5 - sd).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                        if c > 0 {
                            cov[base + col] = c;
                        }
                    }
                }
                sdf::emit_tight_mask(ctx.scene, ctx.clip, bx0, by0, bw, bh, stage.color, cov);
            }

            let mut caption = stage.label.clone();
            if self.show_values {
                caption.push_str(" · ");
                caption.push_str(&format_compact(stage.value));
            }
            if self.show_percentages {
                let pct = (stage.value / top_v * 100.0).clamp(0.0, 999.0);
                caption.push_str(&format!(" ({pct:.0}%)"));
            }
            let inner_w = (top_w.min(bot_w) - 10.0).max(56.0).round() as i32;
            let ink = contrast_ink(stage.color);
            let mut txt_style = TextStyle::new(12, ink).weight(600);
            if ctx.text.measure(&caption, txt_style, None).0 > inner_w {
                txt_style = TextStyle::new(11, ink).weight(600);
            }
            if ctx.text.measure(&caption, txt_style, None).0 > inner_w {
                txt_style = TextStyle::new(10, ink).weight(600);
            }
            let lh = txt_style.line_height();
            let draw_w = inner_w.max(ctx.text.measure(&caption, txt_style, None).0 + 8);
            ctx.text.append_text_centered(
                ctx.scene,
                &caption,
                txt_style,
                Rect::new(
                    (cx - draw_w as f32 * 0.5).round() as i32,
                    y0 + (stage_h - lh) / 2,
                    draw_w,
                    lh,
                ),
                ctx.clip,
            )?;
        }
        Ok(())
    }
}

impl From<FunnelChart> for Custom {
    fn from(chart: FunnelChart) -> Self {
        chart.view()
    }
}
