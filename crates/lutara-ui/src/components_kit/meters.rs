use super::{apply_card_surface, edit_pencil_icon};
#[cfg(feature = "text")]
use crate::Avatar;
use crate::components_ext::scope_item;
#[cfg(feature = "text")]
use crate::core::TextStyleExt;
use crate::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardStyle,
    CircularProgress, Color, Column, Custom, IconKind, IconSource, IconStyle, Justify, Label,
    LabelTone, RgbaImage, Row, SurfaceStyle, TextAlign, TextInput, TextStyle, Width, palette,
};

/// Segment inside a multi-segment [`Meter`] capacity bar.
#[derive(Clone, Debug, PartialEq)]
pub struct MeterSegment {
    pub label: String,
    pub value: f32,
    pub color: Option<Color>,
}

impl MeterSegment {
    pub fn new(label: impl Into<String>, value: f32) -> Self {
        Self {
            label: label.into(),
            value: value.max(0.0),
            color: None,
        }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

const METER_COLORS: [Color; 6] = [
    palette::BLUE_600,
    palette::EMERALD_600,
    palette::AMBER_600,
    palette::VIOLET_600,
    palette::CYAN_600,
    palette::ROSE_600,
];

/// Segmented or single-value capacity bar with optional warning threshold and legend.
pub struct Meter {
    scope: &'static str,
    label: String,
    value: f32,
    max: f32,
    segments: Vec<MeterSegment>,
    unit: String,
    readout: Option<String>,
    warn_at: Option<f32>,
    warning_label: String,
    show_legend: bool,
    bar_height: u8,
    radius: Option<u8>,
    track_color: Option<Color>,
    fill_color: Option<Color>,
    warning_color: Option<Color>,
    text_style: Option<TextStyle>,
}

impl Meter {
    pub fn new(scope: &'static str, label: impl Into<String>, value: f32, max: f32) -> Self {
        Self {
            scope,
            label: label.into(),
            value: value.max(0.0),
            max: max.max(0.001),
            segments: Vec::new(),
            unit: "%".to_owned(),
            readout: None,
            warn_at: None,
            warning_label: "High usage".to_owned(),
            show_legend: true,
            bar_height: 8,
            radius: None,
            track_color: None,
            fill_color: None,
            warning_color: None,
            text_style: None,
        }
    }

    pub fn segmented(scope: &'static str, label: impl Into<String>, max: f32) -> Self {
        Self::new(scope, label, 0.0, max)
    }

    pub fn segment(mut self, segment: MeterSegment) -> Self {
        self.segments.push(segment);
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    pub fn readout(mut self, text: impl Into<String>) -> Self {
        self.readout = Some(text.into());
        self
    }

    pub fn warn_at(mut self, percent: f32) -> Self {
        self.warn_at = Some(percent.clamp(0.0, 100.0));
        self
    }

    pub fn warning_label(mut self, label: impl Into<String>) -> Self {
        self.warning_label = label.into();
        self
    }

    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    pub fn bar_height(mut self, pixels: u8) -> Self {
        self.bar_height = pixels.clamp(4, 24);
        self
    }

    pub fn radius(mut self, radius: u8) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn track_color(mut self, color: Color) -> Self {
        self.track_color = Some(color);
        self
    }

    pub fn fill_color(mut self, color: Color) -> Self {
        self.fill_color = Some(color);
        self
    }

    pub fn warning_color(mut self, color: Color) -> Self {
        self.warning_color = Some(color);
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
        self
    }

    pub fn view(self) -> Column {
        let total = if self.segments.is_empty() {
            self.value
        } else {
            self.segments.iter().map(|s| s.value.max(0.0)).sum()
        };
        let pct = ((total / self.max) * 100.0).clamp(0.0, 100.0);
        let warn = self.warn_at.is_some_and(|w| pct >= w);
        let readout = self.readout.unwrap_or_else(|| {
            if self.unit == "%" {
                format!("{pct:.0}%")
            } else {
                format!("{total:.1} / {:.1} {}", self.max, self.unit)
            }
        });
        let mut lbl = Label::themed("label", self.label.clone()).tone(LabelTone::Subheading);
        let mut val_lbl = Label::themed("readout", readout.clone()).tone(if warn {
            LabelTone::Body
        } else {
            LabelTone::Muted
        });
        if warn {
            val_lbl = val_lbl.color(self.warning_color.unwrap_or(palette::AMBER_600));
        }
        if let Some(ts) = self.text_style {
            lbl = lbl.text_style(ts);
        }
        let mut header = Row::new("header")
            .align(Align::Center)
            .spacing(0, 8)
            .label(lbl)
            .label(val_lbl)
            .width(Width::Content);
        if warn {
            header = header
                .badge(
                    Badge::new("warn", self.warning_label)
                        .variant(BadgeVariant::Warning)
                        .status_dot(true),
                )
                .width(Width::Content);
        }

        #[cfg_attr(not(feature = "text"), allow(unused_variables))]
        let (max, bar_h, rad, track_opt, fill_opt, warn_opt, seg_specs) = (
            self.max,
            self.bar_height,
            self.radius,
            self.track_color,
            self.fill_color,
            self.warning_color,
            if self.segments.is_empty() {
                vec![(
                    String::new(),
                    self.value,
                    if warn {
                        self.warning_color.or(Some(palette::AMBER_600))
                    } else {
                        self.fill_color
                    },
                )]
            } else {
                self.segments
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        (
                            s.label.clone(),
                            s.value,
                            Some(s.color.unwrap_or(METER_COLORS[i % METER_COLORS.len()])),
                        )
                    })
                    .collect::<Vec<_>>()
            },
        );
        #[cfg_attr(not(feature = "text"), allow(unused_variables))]
        let legend_specs = seg_specs.clone();

        let bar = Custom::graphic("bar", readout, 220, u16::from(bar_h).saturating_add(4));
        #[cfg(feature = "text")]
        let bar = {
            use crate::core::RectExt;
            bar.paint(move |ctx| {
                let b = ctx.bounds;
                let bw = b.right().saturating_sub(b.left()).max(1);
                let bh = b.bottom().saturating_sub(b.top()).max(1);
                let h = i32::from(bar_h).min(bh).max(4);
                let oy = b.top().saturating_add((bh - h) / 2);
                let track = crate::Rect::new(b.left(), oy, bw, h);
                let r = rad.unwrap_or(((h / 2) as u8).clamp(2, 12));
                ctx.scene.rounded_rect(
                    track,
                    ctx.clip,
                    r,
                    track_opt.unwrap_or(ctx.theme.colors.border_subtle),
                );
                let gap = if seg_specs.len() > 1 { 2 } else { 0 };
                let usable = bw.saturating_sub(gap * (seg_specs.len() as i32 - 1));
                let mut cursor = b.left();
                for (idx, (_, v, col)) in seg_specs.iter().enumerate() {
                    let frac = (*v / max).clamp(0.0, 1.0);
                    let w = (usable as f32 * frac).round() as i32;
                    let avail = b.right().saturating_sub(cursor);
                    let w = w.min(avail);
                    if w > 0 {
                        let fill = col.unwrap_or_else(|| {
                            if warn {
                                warn_opt.unwrap_or(palette::AMBER_600)
                            } else {
                                fill_opt.unwrap_or(ctx.theme.colors.accent)
                            }
                        });
                        ctx.scene.rounded_rect(
                            crate::Rect::new(cursor, oy, w.max(r.into()), h),
                            ctx.clip,
                            if seg_specs.len() == 1 { r } else { r.min(3) },
                            fill,
                        );
                        cursor = cursor.saturating_add(w);
                        if idx + 1 < seg_specs.len() {
                            cursor = cursor.saturating_add(gap);
                        }
                    }
                }
                Ok(())
            })
        };

        let mut col = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(0, 6)
            .row(header)
            .custom(bar);

        if self.show_legend && !self.segments.is_empty() {
            let mut legend = Row::new("legend")
                .align(Align::Center)
                .spacing(0, 10)
                .wrap();
            for (i, (name, _, col_opt)) in legend_specs.into_iter().enumerate() {
                if name.is_empty() {
                    continue;
                }
                let swatch = col_opt.unwrap_or(METER_COLORS[i % METER_COLORS.len()]);
                legend = legend
                    .column(
                        Column::nested("seg_wrap")
                            .keyed(i as u64 + 1)
                            .spacing(0, 0)
                            .badge(
                                Badge::new("seg", name)
                                    .variant(BadgeVariant::Neutral)
                                    .dot(swatch),
                            ),
                    )
                    .width(Width::Content);
            }
            col = col.row(legend);
        }
        col
    }
}

/// Token segment inside [`ContextMeter`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextSegment {
    pub label: String,
    pub tokens: u64,
    pub color: Option<Color>,
}

impl ContextSegment {
    pub fn new(label: impl Into<String>, tokens: u64) -> Self {
        Self {
            label: label.into(),
            tokens,
            color: None,
        }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

fn format_tokens(tokens: u64) -> String {
    if tokens >= 1_000_000 {
        format!("{:.1}M", tokens as f64 / 1_000_000.0)
    } else if tokens >= 1_000 {
        let k = tokens as f64 / 1_000.0;
        if (k - k.round()).abs() < 0.05 {
            format!("{}K", k.round() as u64)
        } else {
            format!("{k:.1}K")
        }
    } else {
        tokens.to_string()
    }
}

/// AI token/context-window budget card with radial ring, segment bar, and compact trigger.
pub struct ContextMeter {
    scope: &'static str,
    model: String,
    used: u64,
    limit: u64,
    segments: Vec<ContextSegment>,
    warn_at: u8,
    warning_label: String,
    critical_label: String,
    compact_label: Option<String>,
    ring_size: u16,
    card_style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
    text_style: Option<TextStyle>,
}

impl ContextMeter {
    pub fn new(scope: &'static str, model: impl Into<String>, used: u64, limit: u64) -> Self {
        Self {
            scope,
            model: model.into(),
            used,
            limit: limit.max(1),
            segments: Vec::new(),
            warn_at: 80,
            warning_label: "Near limit".to_owned(),
            critical_label: "Context full".to_owned(),
            compact_label: None,
            ring_size: 48,
            card_style: None,
            surface: None,
            glass: None,
            blur: None,
            text_style: None,
        }
    }

    pub fn segment(mut self, segment: ContextSegment) -> Self {
        self.segments.push(segment);
        self
    }

    pub fn warn_at(mut self, percent: u8) -> Self {
        self.warn_at = percent.clamp(1, 99);
        self
    }

    pub fn warning_label(mut self, label: impl Into<String>) -> Self {
        self.warning_label = label.into();
        self
    }

    pub fn critical_label(mut self, label: impl Into<String>) -> Self {
        self.critical_label = label.into();
        self
    }

    pub fn compact_label(mut self, label: impl Into<String>) -> Self {
        self.compact_label = Some(label.into());
        self
    }

    pub fn ring_size(mut self, pixels: u16) -> Self {
        self.ring_size = pixels.clamp(36, 96);
        self
    }

    pub fn card_style(mut self, style: CardStyle) -> Self {
        self.card_style = Some(style);
        self
    }

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = Some(surface);
        self
    }

    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.glass = Some(glass);
        self.blur = None;
        self
    }

    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.blur = Some(blur);
        self.glass = None;
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
        self
    }

    pub fn view(self) -> Card {
        let total = if self.segments.is_empty() {
            self.used
        } else {
            self.used
                .max(self.segments.iter().map(|s| s.tokens).sum::<u64>())
        };
        let pct = ((total as f64 / self.limit as f64) * 100.0).round() as i32;
        let pct_clamped = pct.clamp(0, 100);
        let critical = pct_clamped >= 95;
        let warn = !critical && pct_clamped >= i32::from(self.warn_at);
        let ring_color = if critical {
            Some(palette::RED_600)
        } else if warn {
            Some(palette::AMBER_600)
        } else {
            None
        };

        let mut ring = CircularProgress::new("ring", "", pct_clamped)
            .size(self.ring_size)
            .thickness(5)
            .show_percent(true);
        if let Some(col) = ring_color {
            ring = ring.fill(col);
        }

        let mut title = Label::themed("model", self.model.clone()).tone(LabelTone::Subheading);
        if let Some(ts) = self.text_style {
            title = title.text_style(ts);
        }
        let tokens_str = format!(
            "{} / {} tokens",
            format_tokens(total),
            format_tokens(self.limit)
        );
        let mut head = Row::new("head")
            .align(Align::Center)
            .spacing(0, 10)
            .row(ring.view())
            .width(Width::Content)
            .column(
                Column::nested("meta")
                    .spacing(0, 2)
                    .label(title)
                    .label(Label::themed("tokens", tokens_str).tone(LabelTone::Muted)),
            );
        if critical {
            head = head
                .badge(
                    Badge::new("state", self.critical_label)
                        .variant(BadgeVariant::Danger)
                        .status_dot(true),
                )
                .width(Width::Content);
        } else if warn {
            head = head
                .badge(
                    Badge::new("state", self.warning_label)
                        .variant(BadgeVariant::Warning)
                        .status_dot(true),
                )
                .width(Width::Content);
        }

        let pad = self
            .card_style
            .and_then(|s| s.padding)
            .map_or(14, i32::from);
        let mut col = Column::nested("context_body")
            .keyed(scope_item(self.scope))
            .spacing(pad, 10)
            .row(head);

        if !self.segments.is_empty() {
            let mut meter = Meter::segmented("breakdown", "Breakdown", self.limit as f32)
                .bar_height(7)
                .warn_at(f32::from(self.warn_at));
            for seg in self.segments {
                let mut m = MeterSegment::new(seg.label, seg.tokens as f32);
                if let Some(c) = seg.color {
                    m = m.color(c);
                }
                meter = meter.segment(m);
            }
            col = col.column(meter.view());
        }

        if let Some(compact) = self.compact_label {
            col = col.row(
                Row::new("actions")
                    .justify(Justify::End)
                    .button(
                        Button::themed("compact", compact)
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Compact)
                            .icon(IconKind::Layers),
                    )
                    .width(Width::Content),
            );
        }

        apply_card_surface(
            Card::new(format!("{} context", self.model), col),
            self.card_style,
            self.surface,
            self.glass,
            self.blur,
        )
    }
}

// ============================================================================
// 2. AvatarGroup
// ============================================================================

/// Shape-encoded presence status for [`AvatarItem`] so meaning stays legible without hue alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarStatus {
    /// Solid indicator circle.
    Online,
    /// Crescent indicator mark.
    Away,
    /// Solid indicator circle with horizontal bar cutout.
    Busy,
    /// Hollow ring indicator.
    Offline,
}

/// Member item rendered inside [`AvatarGroup`].
#[derive(Clone, Debug)]
pub struct AvatarItem {
    pub name: String,
    pub color: Option<Color>,
    pub image: Option<RgbaImage>,
    pub status: Option<AvatarStatus>,
    pub status_color: Option<Color>,
}

impl AvatarItem {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            color: None,
            image: None,
            status: None,
            status_color: None,
        }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn image(mut self, image: RgbaImage) -> Self {
        self.image = Some(image);
        self
    }

    /// Show a shape-encoded presence badge on the avatar's bottom-right edge.
    pub fn status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Override the presence badge ink color for custom brand/semantic themes.
    pub fn status_color(mut self, color: Color) -> Self {
        self.status_color = Some(color);
        self
    }
}

#[cfg(feature = "text")]
const AVATAR_PALETTE: [(Color, Color); 6] = [
    (palette::BLUE_100, palette::BLUE_700),
    (palette::EMERALD_100, palette::EMERALD_700),
    (palette::VIOLET_100, palette::VIOLET_700),
    (palette::AMBER_100, palette::AMBER_700),
    (palette::ROSE_100, palette::ROSE_700),
    (palette::CYAN_100, palette::CYAN_700),
];

/// Overlapping stack of user avatars with automatic `+N` overflow circle.
pub struct AvatarGroup {
    scope: &'static str,
    label: String,
    items: Vec<AvatarItem>,
    max_visible: usize,
    size: u16,
    overlap: u16,
    ring_width: u8,
    ring_color: Option<Color>,
    overflow_fill: Option<Color>,
    overflow_fg: Option<Color>,
}

impl AvatarGroup {
    pub fn new(scope: &'static str, label: impl Into<String>) -> Self {
        Self {
            scope,
            label: label.into(),
            items: Vec::new(),
            max_visible: 4,
            size: 34,
            overlap: 10,
            ring_width: 2,
            ring_color: None,
            overflow_fill: None,
            overflow_fg: None,
        }
    }

    pub fn item(mut self, item: AvatarItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = AvatarItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn max_visible(mut self, max: usize) -> Self {
        self.max_visible = max.clamp(1, 16);
        self
    }

    pub fn size(mut self, pixels: u16) -> Self {
        self.size = pixels.clamp(22, 56);
        self
    }

    pub fn overlap(mut self, pixels: u16) -> Self {
        self.overlap = pixels.min(24);
        self
    }

    pub fn ring_width(mut self, pixels: u8) -> Self {
        self.ring_width = pixels.clamp(1, 4);
        self
    }

    pub fn ring_color(mut self, color: Color) -> Self {
        self.ring_color = Some(color);
        self
    }

    pub fn overflow_colors(mut self, fill: Color, foreground: Color) -> Self {
        self.overflow_fill = Some(fill);
        self.overflow_fg = Some(foreground);
        self
    }

    pub fn view(self) -> Custom {
        let shown = self.items.len().min(self.max_visible);
        let extra = self.items.len().saturating_sub(shown);
        let total_circles = shown + usize::from(extra > 0);
        let d = i32::from(self.size);
        let ov = i32::from(self.overlap).min(d / 2);
        let step = (d - ov).max(8);
        let width = if total_circles == 0 {
            d as u16
        } else {
            (d + step * (total_circles as i32 - 1)).clamp(d, 960) as u16
        };

        #[cfg_attr(not(feature = "text"), allow(unused_variables))]
        let (items, ring_w, ring_opt, ov_fill, ov_fg) = (
            self.items,
            i32::from(self.ring_width),
            self.ring_color,
            self.overflow_fill,
            self.overflow_fg,
        );

        let graphic = Custom::graphic(self.scope, self.label, width, self.size);
        #[cfg(feature = "text")]
        let graphic = {
            use crate::core::RectExt;
            graphic.paint(move |ctx| {
                let b = ctx.bounds;
                let bh = b.bottom().saturating_sub(b.top());
                let oy = b.top().saturating_add((bh - d) / 2);
                let ring = ring_opt.unwrap_or(ctx.theme.colors.surface);
                let outer_r = (d / 2).clamp(4, 32) as u8;
                let inner_d = (d - 2 * ring_w).max(8);
                let inner_r = (inner_d / 2).clamp(3, 30) as u8;
                let mut tstyle = TextStyle::new(((d * 36) / 100).clamp(10, 18) as u8, ring);
                tstyle.weight = 600;
                let lh = tstyle.line_height();

                for (idx, member) in items.iter().take(shown).enumerate() {
                    let ox = b.left().saturating_add((idx as i32) * step);
                    let outer = crate::Rect::new(ox, oy, d, d);
                    let inner = crate::Rect::new(ox + ring_w, oy + ring_w, inner_d, inner_d);
                    ctx.scene.rounded_rect(outer, ctx.clip, outer_r, ring);
                    if let Some(img) = &member.image
                        && img.dimensions() == (inner_d as u32, inner_d as u32)
                    {
                        ctx.scene.image(inner.left(), inner.top(), ctx.clip, img)?;
                    } else {
                        let (def_bg, def_fg) = AVATAR_PALETTE[idx % AVATAR_PALETTE.len()];
                        let bg = member.color.unwrap_or(def_bg);
                        let fg = if member.color.is_some() {
                            if bg.luminance() > 0.4 {
                                Color::rgb(18, 22, 28)
                            } else {
                                Color::rgb(250, 250, 252)
                            }
                        } else {
                            def_fg
                        };
                        ctx.scene.rounded_rect(inner, ctx.clip, inner_r, bg);
                        tstyle.color = fg;
                        let init = Avatar::initials(&member.name);
                        let ty = oy.saturating_add((d - lh) / 2);
                        ctx.text.append_text_centered(
                            ctx.scene,
                            &init,
                            tstyle,
                            crate::Rect::new(ox, ty, d, lh.max(1)),
                            ctx.clip,
                        )?;
                    }
                }
                if extra > 0 {
                    let ox = b.left().saturating_add((shown as i32) * step);
                    let outer = crate::Rect::new(ox, oy, d, d);
                    let inner = crate::Rect::new(ox + ring_w, oy + ring_w, inner_d, inner_d);
                    ctx.scene.rounded_rect(outer, ctx.clip, outer_r, ring);
                    ctx.scene.rounded_rect(
                        inner,
                        ctx.clip,
                        inner_r,
                        ov_fill.unwrap_or(ctx.theme.colors.secondary),
                    );
                    tstyle.color = ov_fg.unwrap_or(ctx.theme.colors.foreground);
                    let ty = oy.saturating_add((d - lh) / 2);
                    ctx.text.append_text_centered(
                        ctx.scene,
                        &format!("+{extra}"),
                        tstyle,
                        crate::Rect::new(ox, ty, d, lh.max(1)),
                        ctx.clip,
                    )?;
                }
                // Second pass: paint shape-encoded status badges above overlapping neighbors.
                let is_light = ctx.theme.colors.is_light();
                let dot_d = (d / 3).clamp(9, 12);
                let mr = (dot_d / 2) as u8;
                let sy = oy.saturating_add(d - dot_d - 1);
                for (idx, member) in items.iter().take(shown).enumerate() {
                    let Some(status) = member.status else {
                        continue;
                    };
                    let ox = b.left().saturating_add((idx as i32) * step);
                    let covered_right = idx + 1 < total_circles && step < d;
                    let sx = if covered_right {
                        ox.saturating_add(((step - dot_d) / 2).max(1))
                    } else {
                        ox.saturating_add(d - dot_d - 1)
                    };
                    let halo = crate::Rect::new(sx - 1, sy - 1, dot_d + 2, dot_d + 2);
                    ctx.scene
                        .rounded_rect(halo, ctx.clip, ((dot_d + 2) / 2) as u8, ring);
                    let mark = crate::Rect::new(sx, sy, dot_d, dot_d);
                    let col = member.status_color.unwrap_or(match status {
                        AvatarStatus::Online => {
                            if is_light {
                                palette::EMERALD_600
                            } else {
                                palette::EMERALD_400
                            }
                        }
                        AvatarStatus::Away => {
                            if is_light {
                                palette::AMBER_600
                            } else {
                                palette::AMBER_400
                            }
                        }
                        AvatarStatus::Busy => {
                            if is_light {
                                palette::ROSE_600
                            } else {
                                palette::ROSE_400
                            }
                        }
                        AvatarStatus::Offline => ctx.theme.colors.muted,
                    });
                    match status {
                        AvatarStatus::Online => {
                            ctx.scene.rounded_rect(mark, ctx.clip, mr, col);
                        }
                        AvatarStatus::Away => {
                            ctx.scene.rounded_rect(mark, ctx.clip, mr, col);
                            let cut = (dot_d * 2 / 3).max(5);
                            ctx.scene.rounded_rect(
                                crate::Rect::new(sx, sy, cut, cut),
                                ctx.clip,
                                (cut / 2) as u8,
                                ring,
                            );
                        }
                        AvatarStatus::Busy => {
                            ctx.scene.rounded_rect(mark, ctx.clip, mr, col);
                            let bw = (dot_d - 4).max(4);
                            let bar_y = sy.saturating_add((dot_d - 2) / 2);
                            ctx.scene.rounded_rect(
                                crate::Rect::new(sx.saturating_add(2), bar_y, bw, 2),
                                ctx.clip,
                                1,
                                ring,
                            );
                        }
                        AvatarStatus::Offline => {
                            ctx.scene.rounded_rect(mark, ctx.clip, mr, col);
                            let inner_s = (dot_d - 4).max(3);
                            ctx.scene.rounded_rect(
                                crate::Rect::new(sx + 2, sy + 2, inner_s, inner_s),
                                ctx.clip,
                                (inner_s / 2).max(1) as u8,
                                ring,
                            );
                        }
                    }
                }
                Ok(())
            })
        };
        graphic
    }
}

// ============================================================================
// 3. InlineEdit
// ============================================================================

/// Click-to-edit inline text field: displays a clean value trigger until activated,
/// then expands into a `TextInput` (`"input"`) with Save (`"save"`) and Cancel (`"cancel"`) actions.
pub struct InlineEdit {
    scope: &'static str,
    label: String,
    value: String,
    placeholder: String,
    editing: bool,
    disabled: bool,
    save_label: String,
    cancel_label: String,
    variant: ButtonVariant,
    icon: Option<IconSource>,
    text_style: Option<TextStyle>,
    surface: Option<SurfaceStyle>,
}

impl InlineEdit {
    pub fn new(
        scope: &'static str,
        label: impl Into<String>,
        value: impl Into<String>,
        editing: bool,
    ) -> Self {
        Self {
            scope,
            label: label.into(),
            value: value.into(),
            placeholder: "Click to edit...".to_owned(),
            editing,
            disabled: false,
            save_label: "Save".to_owned(),
            cancel_label: "Cancel".to_owned(),
            variant: ButtonVariant::Ghost,
            icon: None,
            text_style: None,
            surface: None,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn save_label(mut self, label: impl Into<String>) -> Self {
        self.save_label = label.into();
        self
    }

    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = label.into();
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn icon(mut self, source: impl Into<IconSource>) -> Self {
        self.icon = Some(source.into());
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
        self
    }

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = Some(surface);
        self
    }

    pub fn view(self) -> Row {
        let mut row = Row::new(self.scope)
            .keyed(scope_item(self.scope))
            .align(Align::Center)
            .spacing(0, 6);
        if self.editing {
            let mut input = TextInput::new("input", self.label, self.value)
                .hide_label(true)
                .placeholder(self.placeholder)
                .disabled(self.disabled);
            if let Some(ts) = self.text_style {
                input = input.text_style(ts);
            }
            if let Some(sf) = self.surface {
                input = input.surface(sf);
            }
            let save_btn = Button::themed("save", self.save_label)
                .variant(ButtonVariant::Primary)
                .size(ButtonSize::Compact)
                .icon(IconKind::Check)
                .disabled(self.disabled);
            let cancel_btn = Button::themed("cancel", self.cancel_label)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .icon(IconKind::Close)
                .disabled(self.disabled);
            row.text_input(input)
                .button(save_btn)
                .width(Width::Content)
                .button(cancel_btn)
                .width(Width::Content)
        } else {
            let display = if self.value.is_empty() {
                self.placeholder
            } else {
                self.value
            };
            let icon = self.icon.unwrap_or_else(|| {
                IconSource::vector(edit_pencil_icon()).with_style(IconStyle::new().size(14))
            });
            let mut trigger = Button::themed("trigger", display)
                .variant(self.variant)
                .size(ButtonSize::Compact)
                .align(TextAlign::Start)
                .trailing_icon_source(icon)
                .disabled(self.disabled);
            if let Some(ts) = self.text_style {
                trigger = trigger.text_style(ts);
            }
            if let Some(sf) = self.surface {
                trigger = trigger.surface(sf);
            }
            row = row.button(trigger).width(Width::Content);
            row
        }
    }
}

// ============================================================================
// 4. Countdown
// ============================================================================
