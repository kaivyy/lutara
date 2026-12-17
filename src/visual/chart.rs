use super::*;
#[derive(Clone, Copy)]
pub struct Chart {
    pub view: View,
    pub x: Axis,
    pub y: Axis,
}
impl Chart {
    pub fn new(rect: Rect, x: Axis, y: Axis) -> Option<Self> {
        Some(Self {
            view: View::new(rect)?,
            x,
            y,
        })
    }
    pub fn map(self, [x, y]: Point) -> Option<Point> {
        let v = self.view;
        Some([
            v.l as f64 + self.x.fraction(x)? * f64::from(v.w - 1),
            v.t as f64 + (1. - self.y.fraction(y)?) * f64::from(v.h - 1),
        ])
    }
    pub fn value(self, [x, y]: Point) -> Point {
        let v = self.view;
        [
            self.x.value((x - v.l as f64) / f64::from((v.w - 1).max(1))),
            self.y
                .value(1. - (y - v.t as f64) / f64::from((v.h - 1).max(1))),
        ]
    }
    pub fn axes(
        self,
        scene: &mut Scene,
        text: &mut TextEngine,
        grid: Color,
        labels: TextStyle,
        format: impl Fn(bool, f64) -> String,
    ) -> std::io::Result<()> {
        let v = self.view;
        for (i, t) in self.x.ticks((v.w / 105) as usize).enumerate() {
            let x = v.l + (v.w - 1) * i as i32 / (v.w / 105).max(1);
            scene.rect(Rect::new(x, v.t, 1, v.h), v.rect, grid);
            let b = Rect::new(x - 14, v.t + v.h + 7, 92, 24);
            text.append_text(scene, &format(true, t), labels, b, b)?;
        }
        for (i, t) in self.y.ticks((v.h / 75) as usize).enumerate() {
            let y = v.t + v.h - 1 - (v.h - 1) * i as i32 / (v.h / 75).max(1);
            scene.rect(Rect::new(v.l, y, v.w, 1), v.rect, grid);
            let b = Rect::new(v.l - 62, y - 12, 58, 24);
            text.append_text(scene, &format(false, t), labels, b, b)?;
        }
        Ok(())
    }
    /// Decimated series. Explicit gaps break the stroke. Use repeated calls for overlays.
    pub fn trace(
        self,
        canvas: &mut Canvas<'_>,
        samples: &(impl Samples + ?Sized),
        style: Trace,
    ) -> DrawResult<usize> {
        let pts = envelope(
            samples,
            self.x,
            (self.view.w as usize).min(if style.step { 950 } else { 1900 }),
        );
        let mut path = Path::new();
        let mut prev = None;
        for p in &pts {
            if p.start {
                prev = None
            }
            let Some(q) = self.map(p.xy) else {
                prev = None;
                continue;
            };
            if let Some(y) = prev {
                if style.step {
                    path.line_to([q[0], y]);
                }
                path.line_to(q);
            } else {
                path.move_to(q);
            }
            prev = Some(q[1])
        }
        // Keep the segments crossing the left and right edges even if the
        // visible interval lies entirely between two original samples.
        let visible = samples.visible(self.x);
        let mut bridge = false;
        for i in [visible.start, visible.end] {
            if i == 0 || i >= samples.len() {
                continue;
            }
            let (Some([x0, y0]), Some([x1, y1])) =
                (self.map(samples.sample(i - 1)), self.map(samples.sample(i)))
            else {
                continue;
            };
            let a = x0.max(self.view.l as f64);
            let b = x1.min((self.view.l + self.view.w - 1) as f64);
            if b <= a {
                continue;
            }
            let y = |x| {
                if style.step {
                    y0
                } else {
                    y0 + (y1 - y0) * ((x - x0) / (x1 - x0))
                }
            };
            path.move_to([a, y(a)]).line_to([b, y(b)]);
            if style.step && b == x1 {
                path.line_to([x1, y1]);
            }
            bridge = true;
            if visible.is_empty() {
                break;
            }
        }
        if pts.len() > 1 || bridge {
            canvas.scoped(Affine::default(), self.view.rect, 255, |c| {
                c.draw(&path, Ink::Stroke(Stroke::new(style.width)), style.color)
            })?
        }
        Ok(pts.len())
    }
    /// Upper/lower samples, in X order. Equal lower values give an area.
    pub fn band(self, c: &mut Canvas<'_>, points: &[[f64; 3]], color: Color) -> DrawResult {
        if points.len() > 4095 {
            return Err(DrawError::Complexity);
        }
        let mut path = Path::new();
        for (i, &[x, lo, hi]) in points.iter().enumerate() {
            if lo > hi {
                return Err(DrawError::Invalid);
            }
            let q = self.map([x, hi]).ok_or(DrawError::Invalid)?;
            if i == 0 {
                path.move_to(q);
            } else {
                path.line_to(q);
            }
        }
        for &[x, lo, _] in points.iter().rev() {
            path.line_to(self.map([x, lo]).ok_or(DrawError::Invalid)?);
        }
        c.scoped(Affine::default(), self.view.rect, 255, |c| {
            c.draw(path.close(), Ink::Fill, color)
        })
    }
    /// Data-space interval. Stack with adjacent Y limits or group by splitting X.
    pub fn bar(self, scene: &mut Scene, from: Point, to: Point, color: Color) {
        if let (Some(a), Some(b)) = (self.map(from), self.map(to)) {
            let [x, y] = a.map(|v| v.round() as i32);
            let [r, d] = b.map(|v| v.round() as i32);
            scene.rect(
                Rect::new(
                    x.min(r),
                    y.min(d),
                    r.max(x).saturating_sub(x.min(r)),
                    d.max(y).saturating_sub(y.min(d)),
                ),
                self.view.rect,
                color,
            )
        }
    }
    pub fn scatter(
        self,
        scene: &mut Scene,
        visible: &[Point],
        radius: u8,
        color: Color,
    ) -> DrawResult {
        if visible.len() > 8192 {
            return Err(DrawError::Complexity);
        }
        let r = i32::from(radius);
        for &p in visible {
            if let Some([x, y]) = self.map(p)
                && inside(self.view.rect, [x, y])
            {
                scene.rounded_rect(
                    Rect::new(x as i32 - r, y as i32 - r, 2 * r + 1, 2 * r + 1),
                    self.view.rect,
                    radius,
                    color,
                )
            }
        }
        Ok(())
    }

    /// Paint a translucent X-range selection band with crisp edge handles.
    pub fn region(self, scene: &mut Scene, x0: f64, x1: f64, color: Color) {
        let (lo, hi) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        let (Some([lx, _]), Some([rx, _])) = (
            self.map([lo, self.y.value(0.5)]),
            self.map([hi, self.y.value(0.5)]),
        ) else {
            return;
        };
        let v = self.view;
        let x = (lx.round() as i32).clamp(v.l, v.l + v.w);
        let r = (rx.round() as i32).clamp(v.l, v.l + v.w);
        if r <= x {
            return;
        }
        let band = Rect::new(x, v.t, r - x, v.h);
        scene.rect(band, v.rect, color.opacity(34));
        scene.rect(Rect::new(x, v.t, 2, v.h), v.rect, color.opacity(210));
        scene.rect(Rect::new(r - 2, v.t, 2, v.h), v.rect, color.opacity(210));
    }

    /// Paint a vertical callout annotation line with a crisp pill label at the top of the plot.
    pub fn annotate_x(
        self,
        scene: &mut Scene,
        text: &mut TextEngine,
        x_val: f64,
        label: &str,
        color: Color,
        bg: Color,
    ) -> std::io::Result<()> {
        let Some([px, _]) = self.map([x_val, self.y.value(0.5)]) else {
            return Ok(());
        };
        let v = self.view;
        let x = px.round() as i32;
        if x < v.l || x >= v.l + v.w {
            return Ok(());
        }
        scene.rect(Rect::new(x, v.t, 1, v.h), v.rect, color.opacity(185));
        let style = TextStyle::new(11, color);
        let (tw, _) = text.measure(label, style, None);
        let pill_w = tw + 14;
        let pill_x = (x + 6).min(v.l + v.w - pill_w - 4).max(v.l + 4);
        let pill = Rect::new(pill_x, v.t + 8, pill_w, 22);
        scene.rounded_rect(pill, v.rect, 6, color.opacity(140));
        scene.rounded_rect(
            Rect::new(pill_x + 1, v.t + 9, pill_w - 2, 20),
            v.rect,
            5,
            bg,
        );
        text.append_text(
            scene,
            label,
            style,
            Rect::new(pill_x + 7, v.t + 10, pill_w - 14, 18),
            v.rect,
        )
    }

    /// Paint a horizontal trigger/threshold line with a crisp right-aligned pill tag.
    pub fn threshold_y(
        self,
        scene: &mut Scene,
        text: &mut TextEngine,
        y_val: f64,
        label: &str,
        color: Color,
        bg: Color,
    ) -> std::io::Result<()> {
        let Some([_, py]) = self.map([self.x.value(0.5), y_val]) else {
            return Ok(());
        };
        let v = self.view;
        let y = py.round() as i32;
        if y < v.t || y >= v.t + v.h {
            return Ok(());
        }
        for dx in (0..v.w).step_by(10) {
            scene.rect(
                Rect::new(v.l + dx, y, 6.min(v.w - dx), 1),
                v.rect,
                color.opacity(190),
            );
        }
        let style = TextStyle::new(11, color);
        let (tw, _) = text.measure(label, style, None);
        let pw = tw + 14;
        let pill = Rect::new(
            v.l + v.w - pw - 8,
            (y - 11).clamp(v.t + 4, v.t + v.h - 24),
            pw,
            22,
        );
        let [pl, pt, _, _] = pill.edges();
        scene.rounded_rect(pill, v.rect, 6, color.opacity(150));
        scene.rounded_rect(Rect::new(pl + 1, pt + 1, pw - 2, 20), v.rect, 5, bg);
        text.append_text(
            scene,
            label,
            style,
            Rect::new(pl + 7, pt + 2, pw - 14, 18),
            v.rect,
        )
    }

    /// Paint an elevated floating multi-series tooltip card that flips cleanly near the right edge.
    pub fn tooltip(
        self,
        scene: &mut Scene,
        text: &mut TextEngine,
        anchor: Point,
        title: &str,
        rows: &[(&str, String, Color)],
        theme: crate::Theme,
    ) -> std::io::Result<()> {
        let v = self.view;
        let c = theme.colors;
        let card_w = 196;
        let card_h = 34 + rows.len() as i32 * 22;
        let mut x = anchor[0].round() as i32 + 14;
        if x + card_w > v.l + v.w - 8 {
            x = (anchor[0].round() as i32 - card_w - 14).max(v.l + 8);
        }
        let y = (anchor[1].round() as i32 - card_h / 2).clamp(v.t + 10, v.t + v.h - card_h - 10);
        let card = Rect::new(x, y, card_w, card_h);
        let shadow_alpha = if c.is_light() { 34 } else { 115 };
        scene.shadow(
            Rect::new(x, y + 4, card_w, card_h),
            v.rect,
            10,
            12,
            Color(0, 0, 0, shadow_alpha),
        );
        scene.rounded_rect(card, v.rect, 10, c.border_subtle);
        scene.rounded_rect(
            Rect::new(x + 1, y + 1, card_w - 2, card_h - 2),
            v.rect,
            9,
            c.surface_elevated,
        );
        text.append_text(
            scene,
            title,
            TextStyle::new(12, c.muted),
            Rect::new(x + 12, y + 7, card_w - 24, 18),
            v.rect,
        )?;
        scene.rect(
            Rect::new(x + 10, y + 27, card_w - 20, 1),
            v.rect,
            c.border_subtle,
        );
        for (i, (name, val, swatch)) in rows.iter().enumerate() {
            let ry = y + 32 + i as i32 * 22;
            scene.rounded_rect(Rect::new(x + 12, ry + 6, 8, 8), v.rect, 4, *swatch);
            text.append_text(
                scene,
                name,
                TextStyle::new(12, c.foreground),
                Rect::new(x + 26, ry, 92, 20),
                v.rect,
            )?;
            let val_style = TextStyle::new(12, c.foreground);
            let (vw, _) = text.measure(val, val_style, None);
            text.append_text(
                scene,
                val,
                val_style,
                Rect::new(x + card_w - vw - 12, ry, vw + 4, 20),
                v.rect,
            )?;
        }
        Ok(())
    }

    /// Paint grouped or stacked bars with crisp rounded top caps.
    pub fn bars_rounded(self, scene: &mut Scene, bars: &[(f64, f64, f64, f64, Color)], radius: u8) {
        for &(x0, x1, y0, y1, color) in bars {
            if let (Some(a), Some(b)) = (self.map([x0, y0]), self.map([x1, y1])) {
                let [lx, ly] = a.map(|v| v.round() as i32);
                let [rx, ry] = b.map(|v| v.round() as i32);
                let rect = Rect::new(
                    lx.min(rx),
                    ly.min(ry),
                    rx.max(lx).saturating_sub(lx.min(rx)).max(1),
                    ry.max(ly).saturating_sub(ly.min(ry)).max(1),
                );
                scene.rounded_rect(rect, self.view.rect, radius, color);
            }
        }
    }

    /// Draw one OHLC candle in data coordinates. Rejects inconsistent quotes,
    /// nonpositive widths and unrepresentable coordinates before painting.
    pub fn candle(
        self,
        scene: &mut Scene,
        x: f64,
        width: f64,
        [open, high, low, close]: [f64; 4],
        color: Color,
    ) -> bool {
        if !(width > 0. && low <= open && open <= high && low <= close && close <= high) {
            return false;
        }
        let half = width * 0.5;
        let (Some(top), Some(bottom), Some(left), Some(right)) = (
            self.map([x, high]),
            self.map([x, low]),
            self.map([x - half, open]),
            self.map([x + half, close]),
        ) else {
            return false;
        };
        // Check before the saturating float-to-integer conversion. Both the
        // coordinates and inclusive spans must fit a scene rectangle.
        if ![top, bottom, left, right]
            .iter()
            .flatten()
            .all(|v| (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(v))
        {
            return false;
        }
        let [x, y] = top.map(|v| v.round() as i32);
        let end = bottom[1].round() as i32;
        let [l, a] = left.map(|v| v.round() as i32);
        let [r, b] = right.map(|v| v.round() as i32);
        if r.abs_diff(l) >= i32::MAX as u32 || end.abs_diff(y) >= i32::MAX as u32 {
            return false;
        }
        let (t, d) = (a.min(b), a.max(b));
        let clip = self.view.rect;
        if y < t {
            scene.rect(Rect::new(x, y, 1, t.saturating_sub(y)), clip, color);
        }
        scene.rect(
            Rect::new(
                l,
                t,
                r.saturating_sub(l).saturating_add(1),
                d.saturating_sub(t).saturating_add(1),
            ),
            clip,
            color,
        );
        if end > d {
            scene.rect(Rect::new(x, d + 1, 1, end.saturating_sub(d)), clip, color);
        }
        true
    }

    /// Up to 256 bins, left inclusive, final bin includes hi. Invalid or
    /// indistinguishable edges return no bins. Counts saturate at u32::MAX.
    pub fn histogram_bins(values: &[f64], lo: f64, hi: f64, bins: usize) -> Vec<(f64, f64, u32)> {
        if !lo.is_finite() || !hi.is_finite() || lo >= hi {
            return vec![];
        }
        let n = bins.clamp(1, 256);
        let mut result = Vec::with_capacity(n);
        let mut start = lo;
        for i in 1..=n {
            let t = i as f64 / n as f64;
            let end = if i == n {
                hi
            } else if (hi - lo).is_finite() {
                lo + (hi - lo) * t
            } else {
                lo * (1. - t) + hi * t
            };
            if end <= start {
                return vec![];
            }
            result.push((start, end, 0u32));
            start = end;
        }
        for &v in values {
            if (lo..=hi).contains(&v) {
                let idx = result.partition_point(|&(_, end, _)| end <= v).min(n - 1);
                result[idx].2 = result[idx].2.saturating_add(1);
            }
        }
        result
    }

    /// Render a bounded pie chart (up to 64 finite positive slices) centered inside `self.view`.
    pub fn pie(self, canvas: &mut Canvas<'_>, slices: &[PieSlice]) -> DrawResult<usize> {
        self.donut(canvas, slices, 0.0)
    }

    /// Render a bounded donut chart (`inner_ratio` in `0.0..0.92`) centered inside `self.view`.
    pub fn donut(
        self,
        canvas: &mut Canvas<'_>,
        slices: &[PieSlice],
        inner_ratio: f64,
    ) -> DrawResult<usize> {
        self.donut_styled(canvas, slices, inner_ratio, PieStyle::default())
    }

    /// Render a styled pie/donut chart with optional angular slice padding (`pad_angle_deg`),
    /// custom `start_angle_deg`, and active-slice radial explode pull-out.
    pub fn donut_styled(
        self,
        canvas: &mut Canvas<'_>,
        slices: &[PieSlice],
        inner_ratio: f64,
        style: PieStyle,
    ) -> DrawResult<usize> {
        if slices.is_empty() || slices.len() > 64 || !inner_ratio.is_finite() {
            return Err(DrawError::Invalid);
        }
        let inner_ratio = inner_ratio.clamp(0.0, 0.92);
        let mut total = 0.0f64;
        let mut non_zero = 0usize;
        for s in slices {
            if !s.value.is_finite() || s.value < 0.0 {
                return Err(DrawError::Invalid);
            }
            if s.value > 0.0 {
                non_zero += 1;
            }
            total += s.value;
        }
        if total <= 0.0 || !total.is_finite() {
            return Err(DrawError::Invalid);
        }
        let explode_pad = if style.explode_index.is_some() {
            style.explode_px.clamp(0.0, 24.0)
        } else {
            0.0
        };
        let cx = self.view.l as f64 + self.view.w as f64 * 0.5;
        let cy = self.view.t as f64 + self.view.h as f64 * 0.5;
        let outer_r = (self.view.w.min(self.view.h) as f64 * 0.5 - 4.0 - explode_pad).max(2.0);
        let inner_r = outer_r * inner_ratio;
        let pad_rad = if non_zero > 1 && style.pad_angle_deg.is_finite() {
            style.pad_angle_deg.clamp(0.0, 12.0).to_radians()
        } else {
            0.0
        };
        let mut start = if style.start_angle_deg.is_finite() {
            style.start_angle_deg.to_radians()
        } else {
            -std::f64::consts::FRAC_PI_2
        };
        let mut drawn = 0usize;
        for (idx, s) in slices.iter().enumerate() {
            if s.value == 0.0 {
                continue;
            }
            let raw_sweep = (s.value / total) * std::f64::consts::TAU;
            let end_raw = start + raw_sweep;
            let half_pad = (pad_rad * 0.5).min(raw_sweep * 0.28);
            let a0 = start + half_pad;
            let a1 = end_raw - half_pad;
            let sweep = (a1 - a0).max(1e-4);
            let mid = (a0 + a1) * 0.5;
            let shift = if style.explode_index == Some(idx) {
                explode_pad
            } else {
                0.0
            };
            let scx = cx + shift * mid.cos();
            let scy = cy + shift * mid.sin();
            let steps = ((sweep * 28.0).ceil() as usize).clamp(4, 128);
            let mut path = Path::new();
            for i in 0..=steps {
                let a = a0 + sweep * (i as f64 / steps as f64);
                let pt = [scx + outer_r * a.cos(), scy + outer_r * a.sin()];
                if i == 0 {
                    path.move_to(pt);
                } else {
                    path.line_to(pt);
                }
            }
            if inner_r > 0.5 {
                for i in (0..=steps).rev() {
                    let a = a0 + sweep * (i as f64 / steps as f64);
                    path.line_to([scx + inner_r * a.cos(), scy + inner_r * a.sin()]);
                }
            } else {
                path.line_to([scx, scy]);
            }
            canvas.scoped(Affine::default(), self.view.rect, 255, |c| {
                c.draw(path.close(), Ink::Fill, s.color)
            })?;
            start = end_raw;
            drawn += 1;
        }
        Ok(drawn)
    }

    /// Deterministic polar hit-test for [`Chart::pie`] / [`Chart::donut`], returning the slice index.
    pub fn pie_hit_test(
        self,
        slices: &[PieSlice],
        inner_ratio: f64,
        point: Point,
    ) -> Option<usize> {
        if slices.is_empty() || slices.len() > 64 || !inner_ratio.is_finite() {
            return None;
        }
        let total: f64 = slices
            .iter()
            .filter(|s| s.value.is_finite() && s.value >= 0.0)
            .map(|s| s.value)
            .sum();
        if total <= 0.0 {
            return None;
        }
        let cx = self.view.l as f64 + self.view.w as f64 * 0.5;
        let cy = self.view.t as f64 + self.view.h as f64 * 0.5;
        let outer_r = (self.view.w.min(self.view.h) as f64 * 0.5 - 4.0).max(2.0);
        let inner_r = outer_r * inner_ratio.clamp(0.0, 0.92);
        let dx = point[0] - cx;
        let dy = point[1] - cy;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < inner_r || dist > outer_r {
            return None;
        }
        let mut angle = dy.atan2(dx) + std::f64::consts::FRAC_PI_2;
        if angle < 0.0 {
            angle += std::f64::consts::TAU;
        }
        let target = (angle / std::f64::consts::TAU) * total;
        let mut acc = 0.0;
        for (idx, s) in slices.iter().enumerate() {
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

    /// Render a bounded multi-axis radar chart (`3..=16` axes, normalized `0.0..=1.0` series values).
    pub fn radar(
        self,
        canvas: &mut Canvas<'_>,
        axes: usize,
        rings: usize,
        grid_color: Color,
        series: &[RadarSeries<'_>],
    ) -> DrawResult<usize> {
        if !(3..=16).contains(&axes) || series.len() > 16 {
            return Err(DrawError::Invalid);
        }
        let cx = self.view.l as f64 + self.view.w as f64 * 0.5;
        let cy = self.view.t as f64 + self.view.h as f64 * 0.5;
        let max_r = (self.view.w.min(self.view.h) as f64 * 0.5 - 8.0).max(4.0);
        let rings = rings.clamp(1, 8);
        let mut grid = Path::new();
        for ring in 1..=rings {
            let r = max_r * (ring as f64 / rings as f64);
            for i in 0..=axes {
                let a = -std::f64::consts::FRAC_PI_2
                    + std::f64::consts::TAU * ((i % axes) as f64 / axes as f64);
                let pt = [cx + r * a.cos(), cy + r * a.sin()];
                if i == 0 {
                    grid.move_to(pt);
                } else {
                    grid.line_to(pt);
                }
            }
        }
        for i in 0..axes {
            let a = -std::f64::consts::FRAC_PI_2 + std::f64::consts::TAU * (i as f64 / axes as f64);
            grid.move_to([cx, cy])
                .line_to([cx + max_r * a.cos(), cy + max_r * a.sin()]);
        }
        canvas.scoped(Affine::default(), self.view.rect, 255, |c| {
            c.draw(&grid, Ink::Stroke(Stroke::new(1.0)), grid_color)
        })?;
        let mut drawn = 0usize;
        for s in series {
            if s.values.len() != axes || s.values.iter().any(|v| !v.is_finite()) {
                return Err(DrawError::Invalid);
            }
            let mut poly = Path::new();
            for (i, &val) in s.values.iter().enumerate() {
                let r = max_r * val.clamp(0.0, 1.0);
                let a =
                    -std::f64::consts::FRAC_PI_2 + std::f64::consts::TAU * (i as f64 / axes as f64);
                let pt = [cx + r * a.cos(), cy + r * a.sin()];
                if i == 0 {
                    poly.move_to(pt);
                } else {
                    poly.line_to(pt);
                }
            }
            poly.close();
            if let Some(fill) = s.fill {
                canvas.scoped(Affine::default(), self.view.rect, 255, |c| {
                    c.draw(&poly, Ink::Fill, fill)
                })?;
            }
            canvas.scoped(Affine::default(), self.view.rect, 255, |c| {
                c.draw(&poly, Ink::Stroke(Stroke::new(s.width.max(1.0))), s.stroke)
            })?;
            drawn += 1;
        }
        Ok(drawn)
    }
}

/// Styling options for [`Chart::donut_styled`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PieStyle {
    /// Angular gap between neighboring slices in degrees (`0.0..=12.0`).
    pub pad_angle_deg: f64,
    /// Starting angle in degrees (`-90.0` = 12 o'clock).
    pub start_angle_deg: f64,
    /// Optional slice index pulled radially outward.
    pub explode_index: Option<usize>,
    /// Radial pull-out distance in logical pixels (`0.0..=24.0`).
    pub explode_px: f64,
}

impl Default for PieStyle {
    fn default() -> Self {
        Self {
            pad_angle_deg: 0.0,
            start_angle_deg: -90.0,
            explode_index: None,
            explode_px: 0.0,
        }
    }
}

/// One slice in a [`Chart::pie`] or [`Chart::donut`] chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PieSlice {
    pub value: f64,
    pub color: Color,
}

impl PieSlice {
    pub fn new(value: f64, color: Color) -> Self {
        Self { value, color }
    }
}

/// One normalized (`0.0..=1.0`) polygon series in a [`Chart::radar`] chart.
#[derive(Clone, Copy, Debug)]
pub struct RadarSeries<'a> {
    pub values: &'a [f64],
    pub stroke: Color,
    pub fill: Option<Color>,
    pub width: f32,
}

impl<'a> RadarSeries<'a> {
    pub fn new(values: &'a [f64], stroke: Color) -> Self {
        Self {
            values,
            stroke,
            fill: None,
            width: 2.0,
        }
    }

    pub fn fill(mut self, fill: Color) -> Self {
        self.fill = Some(fill);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}
#[derive(Clone, Copy)]
pub struct Trace {
    pub color: Color,
    pub width: f32,
    pub step: bool,
}
impl Trace {
    pub fn line(color: Color) -> Self {
        Self {
            color,
            width: 2.,
            step: false,
        }
    }
}

pub struct ColorMap<'a> {
    pub colors: &'a [Color],
    pub domain: Axis,
    pub discrete: bool,
    pub missing: Color,
}
impl ColorMap<'_> {
    pub fn color(&self, value: f64) -> Color {
        let Some(t) = self.domain.fraction(value) else {
            return self.missing;
        };
        let n = self.colors.len();
        if !(2..=256).contains(&n) {
            return self.missing;
        }
        let t = t.clamp(0., 1.);
        if self.discrete {
            return self.colors[((t * n as f64) as usize).min(n - 1)];
        }
        let u = t * (n - 1) as f64;
        let i = u as usize;
        self.colors[i].mix(
            self.colors[(i + 1).min(n - 1)],
            (255. * u.fract()).round() as u8,
        )
    }
}
pub struct Heatmap {
    view: View,
    rows: usize,
    cols: usize,
    cell: [i32; 2],
    pub origin: [usize; 2],
}
impl Heatmap {
    pub fn new(rect: Rect, rows: usize, cols: usize, cell: [i32; 2]) -> Option<Self> {
        if !cell.iter().all(|s| (1..=8192).contains(s)) {
            return None;
        }
        Some(Self {
            view: View::new(rect)?,
            rows,
            cols,
            cell,
            origin: [0; 2],
        })
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        let v = self.view;
        if !v.rect.contains(x, y) {
            return None;
        }
        let r = self.origin[0].checked_add(((y - v.t) / self.cell[1]) as usize)?;
        let c = self.origin[1].checked_add(((x - v.l) / self.cell[0]) as usize)?;
        (r < self.rows && c < self.cols).then_some((r, c))
    }
    pub fn cells(&self, mut visit: impl FnMut(usize, usize, Rect)) -> DrawResult<usize> {
        let v = self.view;
        let [w, h] = self.cell;
        let nr = self
            .rows
            .saturating_sub(self.origin[0])
            .min(((v.h + h - 1) / h) as usize);
        let nc = self
            .cols
            .saturating_sub(self.origin[1])
            .min(((v.w + w - 1) / w) as usize);
        if nr * nc > 16384 {
            return Err(DrawError::Complexity);
        }
        for i in 0..nr {
            for j in 0..nc {
                let b = Rect::new(v.l + j as i32 * w, v.t + i as i32 * h, w, h);
                visit(
                    self.origin[0] + i,
                    self.origin[1] + j,
                    b.intersect(v.rect).unwrap(),
                )
            }
        }
        Ok(nr * nc)
    }
}

impl Chart {
    /// Keep the data coordinate below the pointer fixed.
    pub fn zoom(self, at: Point, factor: f64) -> Option<Self> {
        if !inside(self.view.rect, at) || !factor.is_finite() || factor <= 0. {
            return None;
        }
        let [x, y] = self.value(at);
        let around = |a: Axis, value: f64| {
            let t = a.fraction(value)?;
            a.window(t - t / factor, t + (1. - t) / factor)
        };
        Some(Self {
            x: around(self.x, x)?,
            y: around(self.y, y)?,
            ..self
        })
    }
    pub fn pan(self, [dx, dy]: Point) -> Option<Self> {
        let x = -dx / f64::from((self.view.w - 1).max(1));
        let y = dy / f64::from((self.view.h - 1).max(1));
        Some(Self {
            x: self.x.window(x, 1. + x)?,
            y: self.y.window(y, 1. + y)?,
            ..self
        })
    }
    /// Return the nearest X sample without using display-reduced coordinates.
    pub fn inspect(self, data: &(impl Samples + ?Sized), pointer: Point) -> Option<SamplePoint> {
        if !inside(self.view.rect, pointer) {
            return None;
        }
        let range = data.visible(self.x);
        let mut lo = range.start;
        let mut hi = range.end;
        let x = self.value(pointer)[0];
        while lo < hi {
            let m = lo + (hi - lo) / 2;
            if data.sample(m)[0] < x {
                lo = m + 1
            } else {
                hi = m
            }
        }
        [lo, lo.saturating_sub(1)]
            .into_iter()
            .filter(|i| range.contains(i))
            .filter_map(|index| {
                let xy = data.sample(index);
                let p = self.map(xy)?;
                inside(self.view.rect, p).then_some((
                    SamplePoint {
                        xy,
                        index,
                        start: false,
                    },
                    (p[0] - pointer[0]).abs(),
                ))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|p| p.0)
    }
}
impl Heatmap {
    pub fn selection(&self, a: [i32; 2], b: [i32; 2]) -> Option<crate::CellRange> {
        let (r, c) = self.hit(a[0], a[1])?;
        let (u, v) = self.hit(b[0], b[1])?;
        Some(crate::CellRange::new(
            crate::CellCoord::new(r, c),
            crate::CellCoord::new(u, v),
        ))
    }
    pub fn draw(
        &self,
        s: &mut Scene,
        palette: &ColorMap<'_>,
        mut sample: impl FnMut(usize, usize) -> Option<f64>,
    ) -> DrawResult<usize> {
        self.cells(|r, c, b| {
            s.rect(
                b,
                self.view.rect,
                sample(r, c).map_or(palette.missing, |v| palette.color(v)),
            )
        })
    }
}
#[test]
fn deep_zoom() {
    let axis = Axis::new(0., 1.).unwrap();
    let c = Chart::new(Rect::new(0, 0, 801, 401), axis, axis).unwrap();
    let p = [200., 200.];
    let data = [[0., 0.], [0.25, 0.5], [1., 0.]];
    for i in 1..1000 {
        let z = c.zoom(p, i as f64).unwrap().pan([0., 0.]).unwrap();
        assert_eq!(z.inspect(&data[..], p).unwrap().index, 1);
        assert!((z.value(p)[0] - 0.25).abs() < 1e-10)
    }
    assert!(c.inspect(&[][..], p).is_none());
}

#[test]
fn sub_sample_view() {
    let chart = Chart::new(
        Rect::new(0, 0, 300, 100),
        Axis::new(48., 52.).unwrap(),
        Axis::new(-1., 1.).unwrap(),
    )
    .unwrap();
    let mut scene = Scene::default();
    let mut c = Canvas::new(&mut scene, chart.view.bounds(), 1.).unwrap();
    for (v, expected) in [(f64::NAN, false), (1., true)] {
        chart
            .trace(
                &mut c,
                &[[0., -1.], [100., v]][..],
                Trace::line(Color::rgb(0, 0, 0)),
            )
            .unwrap();
        assert_eq!(c.bytes() > 0, expected);
    }
}
