//! General-purpose, fully customizable reusable kit components built strictly
//! on Lutara's shared layout, custom paint, overlay, input, and semantics engine
//! with zero external dependencies and zero background timers.

#[cfg(feature = "text")]
use crate::Avatar;
#[cfg(feature = "text")]
use crate::core::TextStyleExt;
use crate::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle,
    CircularProgress, Color, Column, Custom, Icon, IconKind, IconSource, IconStyle, Justify, Label,
    LabelTone, PasswordInput, ProgressBar, RgbaImage, Row, Slider, SliderStyle, Spinner,
    SpinnerVariant, Stack, SurfaceStyle, TextAlign, TextInput, TextStyle, VectorIcon, Width,
    palette,
};

fn scope_item(scope: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in scope.as_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h.max(1)
}

fn apply_card_surface(
    mut card: Card,
    style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
) -> Card {
    if let Some(st) = style {
        card = card.style(st);
    }
    if let Some(glass) = glass {
        card = card.liquid_glass(glass);
    } else if let Some(blur) = blur {
        card = card.backdrop(blur);
    }
    if let Some(sf) = surface {
        card = card.surface(sf);
    }
    card
}

fn edit_pencil_icon() -> VectorIcon {
    VectorIcon::new(24.0, 24.0)
        .stroke(1.9)
        .move_to(16.5, 3.5)
        .line_to(20.5, 7.5)
        .line_to(8.0, 20.0)
        .line_to(3.0, 21.0)
        .line_to(4.0, 16.0)
        .close()
}

const CITATION_KEYS: [&str; 16] = [
    "c0", "c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9", "c10", "c11", "c12", "c13", "c14",
    "c15",
];

// ============================================================================
// 1. Meter & ContextMeter
// ============================================================================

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

/// Visual display style for [`Countdown`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CountdownStyle {
    #[default]
    Boxed,
    Inline,
}

/// Time unit granularity inside [`Countdown`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountdownUnit {
    Days,
    Hours,
    Minutes,
    Seconds,
}

/// Application-owned remaining-time display (`0` background timers, `0` idle redraws).
pub struct Countdown {
    scope: &'static str,
    label: String,
    remaining_secs: u64,
    style: CountdownStyle,
    show_days: Option<bool>,
    show_seconds: bool,
    unit_labels: [String; 4],
    completed_text: Option<String>,
    accent: Option<Color>,
    value_style: Option<TextStyle>,
    card_style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
}

impl Countdown {
    pub fn new(scope: &'static str, label: impl Into<String>, remaining_secs: u64) -> Self {
        Self {
            scope,
            label: label.into(),
            remaining_secs,
            style: CountdownStyle::Boxed,
            show_days: None,
            show_seconds: true,
            unit_labels: [
                "Days".to_owned(),
                "Hrs".to_owned(),
                "Min".to_owned(),
                "Sec".to_owned(),
            ],
            completed_text: None,
            accent: None,
            value_style: None,
            card_style: None,
            surface: None,
            glass: None,
            blur: None,
        }
    }

    pub fn display_style(mut self, style: CountdownStyle) -> Self {
        self.style = style;
        self
    }

    pub fn show_days(mut self, show: bool) -> Self {
        self.show_days = Some(show);
        self
    }

    pub fn show_seconds(mut self, show: bool) -> Self {
        self.show_seconds = show;
        self
    }

    pub fn unit_labels(
        mut self,
        days: impl Into<String>,
        hours: impl Into<String>,
        minutes: impl Into<String>,
        seconds: impl Into<String>,
    ) -> Self {
        self.unit_labels = [days.into(), hours.into(), minutes.into(), seconds.into()];
        self
    }

    pub fn completed_text(mut self, text: impl Into<String>) -> Self {
        self.completed_text = Some(text.into());
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn value_style(mut self, style: TextStyle) -> Self {
        self.value_style = Some(style);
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

    pub fn view(self) -> Column {
        let mut root = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(0, 6);
        if !self.label.is_empty() {
            root = root.label(Label::themed("label", self.label).tone(LabelTone::Muted));
        }
        if self.remaining_secs == 0
            && let Some(done) = self.completed_text
        {
            return root.badge(
                Badge::new("done", done)
                    .variant(BadgeVariant::Success)
                    .status_dot(true),
            );
        }

        let days = self.remaining_secs / 86_400;
        let hours = (self.remaining_secs % 86_400) / 3_600;
        let mins = (self.remaining_secs % 3_600) / 60;
        let secs = self.remaining_secs % 60;
        let include_days = self.show_days.unwrap_or(days > 0);

        let mut parts: Vec<(CountdownUnit, u64, String)> = Vec::with_capacity(4);
        if include_days {
            parts.push((CountdownUnit::Days, days, self.unit_labels[0].clone()));
        }
        parts.push((CountdownUnit::Hours, hours, self.unit_labels[1].clone()));
        parts.push((CountdownUnit::Minutes, mins, self.unit_labels[2].clone()));
        if self.show_seconds {
            parts.push((CountdownUnit::Seconds, secs, self.unit_labels[3].clone()));
        }

        match self.style {
            CountdownStyle::Inline => {
                let text = parts
                    .iter()
                    .enumerate()
                    .map(|(i, (_, v, unit))| {
                        let sep = if i + 1 < parts.len() { " : " } else { "" };
                        format!("{v:02}{unit}{sep}")
                    })
                    .collect::<String>();
                let mut val = Label::themed("timer", text).tone(LabelTone::Heading);
                if let Some(col) = self.accent {
                    val = val.color(col);
                }
                if let Some(ts) = self.value_style {
                    val = val.text_style(ts);
                }
                root.label(val)
            }
            CountdownStyle::Boxed => {
                let mut row = Row::new("units").align(Align::Center).spacing(0, 8);
                for (i, (_, val, unit_name)) in parts.into_iter().enumerate() {
                    let mut num = Label::themed("num", format!("{val:02}"))
                        .tone(LabelTone::Subheading)
                        .align(TextAlign::Center);
                    if let Some(col) = self.accent {
                        num = num.color(col);
                    }
                    if let Some(ts) = self.value_style {
                        num = num.text_style(ts);
                    }
                    let tile_col = Column::nested("unit")
                        .keyed(i as u64 + 1)
                        .spacing(
                            self.card_style.and_then(|s| s.padding).map_or(8, i32::from),
                            2,
                        )
                        .align(Align::Center)
                        .label(num)
                        .label(
                            Label::themed("name", unit_name.clone())
                                .tone(LabelTone::Caption)
                                .align(TextAlign::Center),
                        );
                    let card = apply_card_surface(
                        Card::new(unit_name, tile_col),
                        self.card_style,
                        self.surface,
                        self.glass,
                        self.blur,
                    );
                    row = row.card(card).width(Width::Fixed(58));
                }
                root.row(row)
            }
        }
    }
}

// ============================================================================
// 5. ImageCompare
// ============================================================================

/// Before/after split visual comparison canvas paired with an accessible slider (`"split"`).
pub struct ImageCompare {
    scope: &'static str,
    label: String,
    split_percent: i32,
    before_label: String,
    after_label: String,
    before_image: Option<RgbaImage>,
    after_image: Option<RgbaImage>,
    before_color: Option<Color>,
    after_color: Option<Color>,
    height: u16,
    radius: u8,
    divider_color: Option<Color>,
    handle_color: Option<Color>,
    slider_label: String,
    slider_style: SliderStyle,
}

impl ImageCompare {
    pub fn new(scope: &'static str, label: impl Into<String>, split_percent: i32) -> Self {
        Self {
            scope,
            label: label.into(),
            split_percent: split_percent.clamp(0, 100),
            before_label: "Before".to_owned(),
            after_label: "After".to_owned(),
            before_image: None,
            after_image: None,
            before_color: None,
            after_color: None,
            height: 150,
            radius: 10,
            divider_color: None,
            handle_color: None,
            slider_label: "Split position".to_owned(),
            slider_style: SliderStyle::new().show_value_bubble(true),
        }
    }

    pub fn labels(mut self, before: impl Into<String>, after: impl Into<String>) -> Self {
        self.before_label = before.into();
        self.after_label = after.into();
        self
    }

    pub fn images(mut self, before: RgbaImage, after: RgbaImage) -> Self {
        self.before_image = Some(before);
        self.after_image = Some(after);
        self
    }

    pub fn colors(mut self, before: Color, after: Color) -> Self {
        self.before_color = Some(before);
        self.after_color = Some(after);
        self
    }

    pub fn height(mut self, pixels: u16) -> Self {
        self.height = pixels.clamp(60, 480);
        self
    }

    pub fn radius(mut self, pixels: u8) -> Self {
        self.radius = pixels.min(24);
        self
    }

    pub fn divider_color(mut self, color: Color) -> Self {
        self.divider_color = Some(color);
        self
    }

    pub fn handle_color(mut self, color: Color) -> Self {
        self.handle_color = Some(color);
        self
    }

    pub fn slider_label(mut self, label: impl Into<String>) -> Self {
        self.slider_label = label.into();
        self
    }

    pub fn slider_style(mut self, style: SliderStyle) -> Self {
        self.slider_style = style;
        self
    }

    pub fn view(self) -> Column {
        #[cfg_attr(not(feature = "text"), allow(unused_variables))]
        let (pct, rad, b_lbl, a_lbl, b_img, a_img, b_col, a_col, div_col, h_col) = (
            self.split_percent,
            self.radius,
            self.before_label,
            self.after_label,
            self.before_image,
            self.after_image,
            self.before_color,
            self.after_color,
            self.divider_color,
            self.handle_color,
        );

        let canvas = Custom::graphic("compare", self.label.clone(), 280, self.height);
        #[cfg(feature = "text")]
        let canvas = {
            use crate::core::RectExt;
            canvas.paint(move |ctx| {
                let b = ctx.bounds;
                let w = b.right().saturating_sub(b.left()).max(1);
                let h = b.bottom().saturating_sub(b.top()).max(1);
                let sx = b
                    .left()
                    .saturating_add(((w as f32) * (pct as f32 / 100.0)).round() as i32)
                    .clamp(b.left() + 4, b.right() - 4);
                let base_clip = b.intersect(ctx.clip).unwrap_or(ctx.clip);
                let left_clip = crate::Rect::new(b.left(), b.top(), sx - b.left(), h)
                    .intersect(base_clip)
                    .unwrap_or(crate::Rect::new(0, 0, 0, 0));
                let right_clip = crate::Rect::new(sx, b.top(), b.right() - sx, h)
                    .intersect(base_clip)
                    .unwrap_or(crate::Rect::new(0, 0, 0, 0));

                // Left ("Before") region.
                if let Some(img) = &b_img {
                    ctx.scene.image(b.left(), b.top(), left_clip, img)?;
                } else {
                    let c0 = b_col.unwrap_or(palette::SLATE_200);
                    let c1 = c0.mix(palette::SLATE_400, 90);
                    ctx.scene
                        .gradient(b, left_clip, rad, crate::Gradient::Vertical(c0, c1));
                    // Subtle reference grid stripes.
                    for gx in (b.left() + 18..sx).step_by(24) {
                        ctx.scene.rect(
                            crate::Rect::new(gx, b.top() + 14, 1, (h - 28).max(1)),
                            left_clip,
                            Color(255, 255, 255, 44),
                        );
                    }
                }

                // Right ("After") region.
                if let Some(img) = &a_img {
                    ctx.scene.image(b.left(), b.top(), right_clip, img)?;
                } else {
                    let c0 = a_col.unwrap_or(palette::BLUE_600);
                    let c1 = c0.mix(palette::INDIGO_700, 110);
                    ctx.scene
                        .gradient(b, right_clip, rad, crate::Gradient::Vertical(c0, c1));
                    ctx.scene.rounded_rect(
                        crate::Rect::new(b.left() + w / 3, b.top() + h / 4, w / 2, h / 2),
                        right_clip,
                        10,
                        Color(255, 255, 255, 46),
                    );
                }

                // Outer hairline frame.
                ctx.scene
                    .rounded_border(b, base_clip, rad, 1, ctx.theme.colors.border);

                // Divider line + handle grip circle with crisp SDF chevrons.
                let line_col = div_col.unwrap_or(Color::rgb(255, 255, 255));
                ctx.scene
                    .rect(crate::Rect::new(sx - 1, b.top(), 2, h), base_clip, line_col);
                let cy = b.top().saturating_add(h / 2);
                let handle = crate::Rect::new(sx - 14, cy - 14, 28, 28);
                ctx.scene.shadow(
                    crate::Rect::new(sx - 14, cy - 13, 28, 28),
                    base_clip,
                    14,
                    8,
                    Color(0, 0, 0, 64),
                );
                ctx.scene.rounded_rect(
                    handle,
                    base_clip,
                    14,
                    h_col.unwrap_or(Color::rgb(255, 255, 255)),
                );
                ctx.scene
                    .rounded_border(handle, base_clip, 14, 1, ctx.theme.colors.border);
                let chevron_ink = Color::rgb(20, 24, 30);
                ctx.text.paint_icon(
                    ctx.scene,
                    crate::Rect::new(sx - 10, cy - 5, 10, 10),
                    base_clip,
                    IconKind::ChevronLeft,
                    chevron_ink,
                );
                ctx.text.paint_icon(
                    ctx.scene,
                    crate::Rect::new(sx, cy - 5, 10, 10),
                    base_clip,
                    IconKind::ChevronRight,
                    chevron_ink,
                );

                // Corner tag pills ("Before" left, "After" right).
                let mut pill_style = TextStyle::new(11, Color::rgb(255, 255, 255));
                pill_style.weight = 600;
                let pill_h = 20;
                let pill_bg = Color(15, 18, 24, 175);
                let bw_lbl = ctx.text.measure(&b_lbl, pill_style, None).0 + 14;
                let b_pill = crate::Rect::new(b.left() + 8, b.top() + 8, bw_lbl, pill_h);
                if b_pill.right() < sx + 6 {
                    ctx.scene.rounded_rect(b_pill, left_clip, 6, pill_bg);
                    ctx.text
                        .append_text_centered(ctx.scene, &b_lbl, pill_style, b_pill, left_clip)?;
                }
                let aw_lbl = ctx.text.measure(&a_lbl, pill_style, None).0 + 14;
                let a_pill = crate::Rect::new(b.right() - aw_lbl - 8, b.top() + 8, aw_lbl, pill_h);
                if a_pill.left() > sx - 6 {
                    ctx.scene.rounded_rect(a_pill, right_clip, 6, pill_bg);
                    ctx.text
                        .append_text_centered(ctx.scene, &a_lbl, pill_style, a_pill, right_clip)?;
                }
                Ok(())
            })
        };

        Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(0, 6)
            .label(Label::themed("heading", self.label).tone(LabelTone::Subheading))
            .custom(canvas)
            .slider(
                Slider::new("split", self.slider_label, pct, 0..=100, 1).style(self.slider_style),
            )
    }
}

// ============================================================================
// 6. ActivityTimeline
// ============================================================================

/// Execution status of an entry inside [`ActivityTimeline`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimelineEntryState {
    #[default]
    Done,
    Active,
    Pending,
}

/// Event record rendered inside [`ActivityTimeline`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineEntry {
    pub title: String,
    pub time: String,
    pub detail: Option<String>,
    pub badge: Option<String>,
    pub state: TimelineEntryState,
    pub color: Option<Color>,
}

impl TimelineEntry {
    pub fn new(title: impl Into<String>, time: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            time: time.into(),
            detail: None,
            badge: None,
            state: TimelineEntryState::Done,
            color: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn state(mut self, state: TimelineEntryState) -> Self {
        self.state = state;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Chronological activity timeline distinct from `lutara::editor::TimelineState`.
pub struct ActivityTimeline {
    scope: &'static str,
    title: String,
    entries: Vec<TimelineEntry>,
    rail_color: Option<Color>,
    text_style: Option<TextStyle>,
}

impl ActivityTimeline {
    pub fn new(scope: &'static str, title: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            entries: Vec::new(),
            rail_color: None,
            text_style: None,
        }
    }

    pub fn item(mut self, entry: TimelineEntry) -> Self {
        self.entries.push(entry);
        self
    }

    pub fn items(mut self, entries: impl IntoIterator<Item = TimelineEntry>) -> Self {
        self.entries.extend(entries);
        self
    }

    pub fn rail_color(mut self, color: Color) -> Self {
        self.rail_color = Some(color);
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
        self
    }

    pub fn view(self) -> Column {
        let count = self.entries.len();
        let mut col = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(0, 6);
        if !self.title.is_empty() {
            col = col.label(Label::themed("title", self.title).tone(LabelTone::Subheading));
        }
        for (i, entry) in self.entries.into_iter().enumerate() {
            #[cfg_attr(not(feature = "text"), allow(unused_variables))]
            let is_last = i + 1 == count;
            #[cfg_attr(not(feature = "text"), allow(unused_variables))]
            let (st, dot_col_opt, rail_opt) = (entry.state, entry.color, self.rail_color);
            let marker = Custom::graphic("marker", "", 18, 22);
            #[cfg(feature = "text")]
            let marker = {
                use crate::core::RectExt;
                marker.paint(move |ctx| {
                    let b = ctx.bounds;
                    let cx = b
                        .left()
                        .saturating_add(b.right().saturating_sub(b.left()) / 2);
                    let cy = b.top().saturating_add(10);
                    if !is_last {
                        let rail_h = b.bottom().saturating_sub(cy + 6).max(0);
                        if rail_h > 0 {
                            ctx.scene.rect(
                                crate::Rect::new(cx - 1, cy + 6, 2, rail_h),
                                ctx.clip,
                                rail_opt.unwrap_or(ctx.theme.colors.border_subtle),
                            );
                        }
                    }
                    let node_rect = crate::Rect::new(cx - 6, cy - 6, 12, 12);
                    match st {
                        TimelineEntryState::Done => {
                            let c = dot_col_opt.unwrap_or(palette::EMERALD_600);
                            ctx.scene.rounded_rect(node_rect, ctx.clip, 6, c);
                        }
                        TimelineEntryState::Active => {
                            let c = dot_col_opt.unwrap_or(ctx.theme.colors.accent);
                            ctx.scene
                                .rounded_rect(node_rect, ctx.clip, 6, c.opacity(48));
                            ctx.scene.rounded_border(node_rect, ctx.clip, 6, 2, c);
                            ctx.scene.rounded_rect(
                                crate::Rect::new(cx - 2, cy - 2, 4, 4),
                                ctx.clip,
                                2,
                                c,
                            );
                        }
                        TimelineEntryState::Pending => {
                            let c = dot_col_opt.unwrap_or(ctx.theme.colors.border);
                            ctx.scene.rounded_border(node_rect, ctx.clip, 6, 2, c);
                        }
                    }
                    Ok(())
                })
            };

            let mut title_lbl = Label::themed("title", entry.title).tone(match entry.state {
                TimelineEntryState::Pending => LabelTone::Muted,
                TimelineEntryState::Done | TimelineEntryState::Active => LabelTone::Body,
            });
            if let Some(ts) = self.text_style {
                title_lbl = title_lbl.text_style(ts);
            }
            let mut top_row = Row::new("top")
                .align(Align::Center)
                .spacing(0, 6)
                .label(title_lbl);
            if let Some(btxt) = entry.badge {
                top_row = top_row
                    .badge(Badge::new("tag", btxt).variant(BadgeVariant::Neutral))
                    .width(Width::Content);
            }
            let time_w = ((entry.time.chars().count() as i32) * 8 + 10).clamp(40, 104) as u16;
            top_row = top_row
                .label(
                    Label::themed("time", entry.time)
                        .tone(LabelTone::Caption)
                        .align(TextAlign::End),
                )
                .width(Width::Fixed(time_w));

            let mut content = Column::nested("content").spacing(0, 2).row(top_row);
            if let Some(detail) = entry.detail {
                content = content.label(
                    Label::themed("detail", detail)
                        .tone(LabelTone::Caption)
                        .wrap(),
                );
            }

            col = col.row(
                Row::new("entry")
                    .keyed(i as u64 + 1)
                    .align(Align::Start)
                    .spacing(0, 8)
                    .custom(marker)
                    .width(Width::Fixed(18))
                    .column(content),
            );
        }
        col
    }
}

// ============================================================================
// 7. FileCard & FileUpload
// ============================================================================

/// Attachment / file asset card with thumbnail/icon, metadata, optional badge, and actions.
pub struct FileCard {
    scope: &'static str,
    name: String,
    meta: String,
    icon: IconSource,
    thumbnail: Option<RgbaImage>,
    badge: Option<(String, BadgeVariant)>,
    starred: Option<bool>,
    action_label: Option<String>,
    selected: bool,
    card_style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
    text_style: Option<TextStyle>,
}

impl FileCard {
    pub fn new(scope: &'static str, name: impl Into<String>, meta: impl Into<String>) -> Self {
        Self {
            scope,
            name: name.into(),
            meta: meta.into(),
            icon: IconSource::BuiltinStyled(IconKind::File, IconStyle::new().size(20)),
            thumbnail: None,
            badge: None,
            starred: None,
            action_label: None,
            selected: false,
            card_style: None,
            surface: None,
            glass: None,
            blur: None,
            text_style: None,
        }
    }

    pub fn icon(mut self, source: impl Into<IconSource>) -> Self {
        self.icon = source.into();
        self
    }

    pub fn thumbnail(mut self, image: RgbaImage) -> Self {
        self.thumbnail = Some(image);
        self
    }

    pub fn badge(mut self, label: impl Into<String>, variant: BadgeVariant) -> Self {
        self.badge = Some((label.into(), variant));
        self
    }

    pub fn starred(mut self, starred: bool) -> Self {
        self.starred = Some(starred);
        self
    }

    pub fn action_label(mut self, label: impl Into<String>) -> Self {
        self.action_label = Some(label.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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
        let mut title = Label::themed("name", self.name.clone()).tone(LabelTone::Subheading);
        if let Some(ts) = self.text_style {
            title = title.text_style(ts);
        }
        let info = Column::nested("info")
            .spacing(0, 2)
            .label(title)
            .label(Label::themed("meta", self.meta).tone(LabelTone::Caption));

        let mut row = Row::new("row").align(Align::Center).spacing(0, 10);
        if let Some(thumb) = self.thumbnail {
            row = row
                .image(crate::Image::new("thumb", self.name.clone(), thumb))
                .width(Width::Content);
        } else {
            row = row
                .icon(Icon::from_source("icon", "", self.icon))
                .width(Width::Fixed(24));
        }
        row = row.column(info);
        if let Some((btxt, bvar)) = self.badge {
            row = row
                .badge(Badge::new("badge", btxt).variant(bvar))
                .width(Width::Content);
        }
        if let Some(star) = self.starred {
            let kind = if star {
                IconKind::Star
            } else {
                IconKind::StarOutline
            };
            let btn = Button::themed("star", "")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .icon(kind);
            row = row.button(btn).width(Width::Content);
        }
        if let Some(act) = self.action_label {
            row = row
                .button(
                    Button::themed("action", act)
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Compact),
                )
                .width(Width::Content);
        }

        let pad = self
            .card_style
            .and_then(|s| s.padding)
            .map_or(10, i32::from);
        let col = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(pad, 0)
            .row(row);
        let mut style = self.card_style.unwrap_or_default();
        if self.selected && style.border.is_none() {
            style.border = Some(palette::BLUE_600);
            style.border_width = Some(style.border_width.unwrap_or(2));
        }
        apply_card_surface(
            Card::new(self.name, col),
            Some(style),
            self.surface,
            self.glass,
            self.blur,
        )
    }
}

/// Transfer state for an entry inside [`FileUpload`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UploadStatus {
    Uploading(u8),
    Done,
    Error(String),
}

/// Pending, active, completed, or failed upload entry displayed inside [`FileUpload`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadFile {
    pub id: u64,
    pub name: String,
    pub size_label: String,
    pub status: UploadStatus,
}

impl UploadFile {
    pub fn new(
        id: u64,
        name: impl Into<String>,
        size_label: impl Into<String>,
        status: UploadStatus,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            size_label: size_label.into(),
            status,
        }
    }
}

/// Pure UI file drop-zone and keyed upload queue (`browse`, `retry`, `remove`). Zero filesystem I/O.
pub struct FileUpload {
    scope: &'static str,
    title: String,
    hint: Option<String>,
    browse_label: String,
    retry_label: String,
    done_label: String,
    dragging: bool,
    native_drop: bool,
    disabled: bool,
    files: Vec<UploadFile>,
    card_style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
}

impl FileUpload {
    pub fn new(scope: &'static str, title: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            hint: None,
            browse_label: "Browse files".to_owned(),
            retry_label: "Retry".to_owned(),
            done_label: "Uploaded".to_owned(),
            dragging: false,
            native_drop: false,
            disabled: false,
            files: Vec::new(),
            card_style: None,
            surface: None,
        }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn browse_label(mut self, label: impl Into<String>) -> Self {
        self.browse_label = label.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<String>) -> Self {
        self.retry_label = label.into();
        self
    }

    pub fn done_label(mut self, label: impl Into<String>) -> Self {
        self.done_label = label.into();
        self
    }

    pub fn dragging(mut self, dragging: bool) -> Self {
        self.dragging = dragging;
        self
    }

    /// Accept native file proposals in supported desktop windows. The Browse
    /// activation receives a path through [`crate::Ui::take_dropped_file`].
    /// If several upload controls are available, focus disambiguates the target.
    pub fn native_drop(mut self, enabled: bool) -> Self {
        self.native_drop = enabled;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn file(mut self, file: UploadFile) -> Self {
        self.files.push(file);
        self
    }

    pub fn files(mut self, files: impl IntoIterator<Item = UploadFile>) -> Self {
        self.files.extend(files);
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

    pub fn view(self) -> Column {
        let mut zone_style = self.card_style.unwrap_or_default();
        if self.dragging {
            zone_style.border = Some(palette::BLUE_600);
            zone_style.border_width = Some(2);
        }
        let drop_body = Column::nested("dropzone")
            .spacing(zone_style.padding.map_or(14, i32::from), 8)
            .align(Align::Center)
            .row(
                Row::new("drop_head")
                    .align(Align::Center)
                    .spacing(0, 8)
                    .icon(Icon::from_source(
                        "upload_icon",
                        "",
                        IconSource::BuiltinStyled(IconKind::Folder, IconStyle::new().size(18)),
                    ))
                    .width(Width::Fixed(20))
                    .label(Label::themed("title", self.title.clone()).tone(LabelTone::Subheading)),
            )
            .label(
                Label::themed(
                    "hint",
                    self.hint.unwrap_or_else(|| {
                        if self.native_drop {
                            "Drop files into this window or choose files to add.".to_owned()
                        } else {
                            "Choose files to add.".to_owned()
                        }
                    }),
                )
                .tone(LabelTone::Caption)
                .align(TextAlign::Center)
                .wrap(),
            )
            .button(
                Button::themed("browse", self.browse_label)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Compact)
                    .icon(IconKind::Plus)
                    .accepts_file_drop(self.native_drop)
                    .disabled(self.disabled),
            )
            .width(Width::Content);

        let drop_card = apply_card_surface(
            Card::new(self.title, drop_body),
            Some(zone_style),
            self.surface,
            None,
            None,
        );

        let mut root = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(0, 8)
            .card(drop_card);

        for (idx, f) in self.files.into_iter().enumerate() {
            let item_key = f.id.max(1);
            let mut row = Row::new("upload_row")
                .keyed(item_key)
                .align(Align::Center)
                .spacing(0, 8)
                .icon(Icon::from_source(
                    "file_icon",
                    "",
                    IconSource::BuiltinStyled(IconKind::File, IconStyle::new().size(16)),
                ))
                .width(Width::Fixed(18))
                .column(
                    Column::nested("file_info")
                        .spacing(0, 2)
                        .label(Label::themed("name", f.name).tone(LabelTone::Body))
                        .label(Label::themed("size", f.size_label).tone(LabelTone::Caption)),
                );
            match f.status {
                UploadStatus::Uploading(pct) => {
                    row = row
                        .progress_bar(ProgressBar::new("prog", "", i32::from(pct.min(100))))
                        .width(Width::Fixed(120));
                }
                UploadStatus::Done => {
                    row = row
                        .badge(
                            Badge::new("done", self.done_label.clone())
                                .variant(BadgeVariant::Success)
                                .status_dot(true),
                        )
                        .width(Width::Content);
                }
                UploadStatus::Error(err) => {
                    row = row
                        .badge(
                            Badge::new("err", err)
                                .variant(BadgeVariant::Danger)
                                .status_dot(true),
                        )
                        .width(Width::Content)
                        .button(
                            Button::themed("retry", self.retry_label.clone())
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Compact)
                                .icon(IconKind::Reset)
                                .disabled(self.disabled),
                        )
                        .width(Width::Content);
                }
            }
            row = row
                .button(
                    Button::themed("remove", "")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .icon(IconKind::Close)
                        .disabled(self.disabled),
                )
                .width(Width::Content);

            root = root.card(Card::new(
                format!("upload-{idx}"),
                Column::nested("row_pad")
                    .keyed(item_key)
                    .spacing(8, 0)
                    .row(row),
            ));
        }
        root
    }
}

// ============================================================================
// 8. SortableList
// ============================================================================

/// Item entry inside [`SortableList`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortableItem {
    pub id: u64,
    pub label: String,
    pub meta: Option<String>,
}

impl SortableItem {
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id: id.max(1),
            label: label.into(),
            meta: None,
        }
    }

    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }
}

/// Keyed reorderable item list with accessible `"up"`, `"down"`, and optional `"remove"` controls.
pub struct SortableList {
    scope: &'static str,
    title: String,
    items: Vec<SortableItem>,
    show_ranks: bool,
    removable: bool,
    disabled: bool,
    card_style: Option<CardStyle>,
    text_style: Option<TextStyle>,
}

impl SortableList {
    pub fn new(scope: &'static str, title: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            items: Vec::new(),
            show_ranks: true,
            removable: false,
            disabled: false,
            card_style: None,
            text_style: None,
        }
    }

    pub fn item(mut self, item: SortableItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SortableItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn show_ranks(mut self, show: bool) -> Self {
        self.show_ranks = show;
        self
    }

    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn card_style(mut self, style: CardStyle) -> Self {
        self.card_style = Some(style);
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
        self
    }

    pub fn view(self) -> Column {
        let len = self.items.len();
        let mut root = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(0, 6);
        if !self.title.is_empty() {
            root = root.label(Label::themed("title", self.title).tone(LabelTone::Subheading));
        }
        for (i, item) in self.items.into_iter().enumerate() {
            let mut lbl = Label::themed("label", item.label.clone()).tone(LabelTone::Body);
            if let Some(ts) = self.text_style {
                lbl = lbl.text_style(ts);
            }
            let mut row = Row::new("item_row").align(Align::Center).spacing(0, 8);
            if self.show_ranks {
                row = row
                    .badge(Badge::new("rank", format!("{}", i + 1)).variant(BadgeVariant::Neutral))
                    .width(Width::Content);
            }
            if let Some(meta) = item.meta {
                row = row.column(
                    Column::nested("txt")
                        .spacing(0, 1)
                        .label(lbl)
                        .label(Label::themed("meta", meta).tone(LabelTone::Caption)),
                );
            } else {
                row = row.label(lbl);
            }
            row = row
                .button(
                    Button::themed("up", "")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .icon(IconKind::ChevronUp)
                        .disabled(self.disabled || i == 0),
                )
                .width(Width::Content)
                .button(
                    Button::themed("down", "")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .icon(IconKind::ChevronDown)
                        .disabled(self.disabled || i + 1 >= len),
                )
                .width(Width::Content);
            if self.removable {
                row = row
                    .button(
                        Button::themed("remove", "")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Compact)
                            .icon(IconKind::Close)
                            .disabled(self.disabled),
                    )
                    .width(Width::Content);
            }
            let pad = self.card_style.and_then(|s| s.padding).map_or(8, i32::from);
            let card = apply_card_surface(
                Card::new(
                    item.label,
                    Column::nested("row_wrap")
                        .keyed(item.id)
                        .spacing(pad, 0)
                        .row(row),
                ),
                self.card_style,
                None,
                None,
                None,
            );
            root = root.card(card);
        }
        root
    }
}

// ============================================================================
// 9. LoadingOverlay & AutosaveIndicator
// ============================================================================

/// Non-blocking scoped busy scrim over caller content using Lutara's [`Stack`].
/// When `active` is `false`, renders only `content` with zero extra layers or idle wakeups.
pub struct LoadingOverlay {
    scope: &'static str,
    active: bool,
    label: String,
    hint: Option<String>,
    cancel_label: Option<String>,
    spinner_variant: SpinnerVariant,
    spinner_size: u16,
    spinner_color: Option<Color>,
    veil_color: Option<Color>,
    height: u16,
    card_style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
    content: Column,
}

impl LoadingOverlay {
    pub fn new(scope: &'static str, active: bool, content: Column) -> Self {
        Self {
            scope,
            active,
            label: "Loading...".to_owned(),
            hint: None,
            cancel_label: None,
            spinner_variant: SpinnerVariant::DualRing,
            spinner_size: 28,
            spinner_color: None,
            veil_color: None,
            height: 160,
            card_style: None,
            surface: None,
            glass: None,
            blur: None,
            content,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = Some(label.into());
        self
    }

    pub fn spinner_variant(mut self, variant: SpinnerVariant) -> Self {
        self.spinner_variant = variant;
        self
    }

    pub fn spinner_size(mut self, pixels: u16) -> Self {
        self.spinner_size = pixels.clamp(16, 64);
        self
    }

    pub fn spinner_color(mut self, color: Color) -> Self {
        self.spinner_color = Some(color);
        self
    }

    /// Scrim height in logical pixels. Match the wrapped content height (default `160`).
    pub fn height(mut self, pixels: u16) -> Self {
        self.height = pixels.clamp(40, 2000);
        self
    }

    pub fn veil_color(mut self, color: Color) -> Self {
        self.veil_color = Some(color);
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

    pub fn view(self) -> Stack {
        let mut stack = Stack::new(self.scope)
            .keyed(scope_item(self.scope))
            .align(Align::Stretch)
            .column(self.content);
        if !self.active {
            return stack;
        }

        #[cfg_attr(not(feature = "text"), allow(unused_variables))]
        let veil_col = self.veil_color;
        let veil = Custom::graphic("veil", "", 16, self.height);
        #[cfg(feature = "text")]
        let veil = veil.paint(move |ctx| {
            let col = veil_col.unwrap_or_else(|| {
                if ctx.theme.colors.is_light() {
                    Color(15, 18, 24, 96)
                } else {
                    Color(8, 10, 14, 152)
                }
            });
            ctx.scene
                .rounded_rect(ctx.bounds, ctx.clip, ctx.theme.card_radius, col);
            Ok(())
        });

        let mut spinner = Spinner::new("spinner", "")
            .variant(self.spinner_variant)
            .size(self.spinner_size);
        if let Some(c) = self.spinner_color {
            spinner = spinner.color(c);
        }

        let mut card_col = Column::nested("loading_card")
            .spacing(
                self.card_style
                    .and_then(|s| s.padding)
                    .map_or(16, i32::from),
                8,
            )
            .align(Align::Center)
            .spinner(spinner)
            .label(
                Label::themed("label", self.label.clone())
                    .tone(LabelTone::Subheading)
                    .align(TextAlign::Center),
            );
        if let Some(hint) = self.hint {
            card_col = card_col.label(
                Label::themed("hint", hint)
                    .tone(LabelTone::Caption)
                    .align(TextAlign::Center)
                    .wrap(),
            );
        }
        if let Some(cancel) = self.cancel_label {
            card_col = card_col
                .button(
                    Button::themed("cancel", cancel)
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Compact),
                )
                .width(Width::Content);
        }

        let mut card = Card::new(self.label, card_col);
        if self.card_style.is_none() && self.surface.is_none() {
            card = card.elevation(14);
        }
        let card = apply_card_surface(card, self.card_style, self.surface, self.glass, self.blur);

        let center = Column::nested("overlay_center")
            .keyed(scope_item(self.scope).wrapping_add(1))
            .justify(Justify::Center)
            .align(Align::Center)
            .card(card)
            .width(Width::Content);

        stack = stack.custom(veil).column(center);
        stack
    }
}

/// Persisted document synchronization state for [`AutosaveIndicator`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AutosaveState {
    Idle,
    Saving,
    Saved(String),
    Error(String),
    Offline,
}

/// Compact autosave status strip (`Saving` activates an animated spinner; all other states
/// remain 100% static with zero idle redraws).
pub struct AutosaveIndicator {
    scope: &'static str,
    state: AutosaveState,
    idle_label: String,
    saving_label: String,
    saved_prefix: String,
    offline_label: String,
    retry_label: String,
    spinner_variant: SpinnerVariant,
    text_style: Option<TextStyle>,
}

impl AutosaveIndicator {
    pub fn new(scope: &'static str, state: AutosaveState) -> Self {
        Self {
            scope,
            state,
            idle_label: "All changes saved".to_owned(),
            saving_label: "Saving...".to_owned(),
            saved_prefix: "Saved".to_owned(),
            offline_label: "Offline".to_owned(),
            retry_label: "Retry".to_owned(),
            spinner_variant: SpinnerVariant::Ring,
            text_style: None,
        }
    }

    pub fn idle_label(mut self, label: impl Into<String>) -> Self {
        self.idle_label = label.into();
        self
    }

    pub fn saving_label(mut self, label: impl Into<String>) -> Self {
        self.saving_label = label.into();
        self
    }

    pub fn saved_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.saved_prefix = prefix.into();
        self
    }

    pub fn offline_label(mut self, label: impl Into<String>) -> Self {
        self.offline_label = label.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<String>) -> Self {
        self.retry_label = label.into();
        self
    }

    pub fn spinner_variant(mut self, variant: SpinnerVariant) -> Self {
        self.spinner_variant = variant;
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
        self
    }

    pub fn view(self) -> Row {
        let row = Row::new(self.scope)
            .keyed(scope_item(self.scope))
            .align(Align::Center)
            .spacing(0, 6);
        let apply_ts = |mut lbl: Label| {
            if let Some(ts) = self.text_style {
                lbl = lbl.text_style(ts);
            }
            lbl
        };
        match self.state {
            AutosaveState::Idle => row.label(apply_ts(
                Label::themed("status", self.idle_label).tone(LabelTone::Muted),
            )),
            AutosaveState::Saving => row
                .spinner(
                    Spinner::new("spin", "")
                        .variant(self.spinner_variant)
                        .size(14),
                )
                .width(Width::Fixed(16))
                .label(apply_ts(
                    Label::themed("status", self.saving_label).tone(LabelTone::Body),
                )),
            AutosaveState::Saved(when) => {
                let text = if when.is_empty() {
                    self.saved_prefix
                } else {
                    format!("{} {when}", self.saved_prefix)
                };
                row.icon(Icon::from_source(
                    "ok",
                    "",
                    IconSource::BuiltinStyled(
                        IconKind::CheckCircle,
                        IconStyle::new().size(14).color(palette::EMERALD_600),
                    ),
                ))
                .width(Width::Fixed(16))
                .label(apply_ts(
                    Label::themed("status", text).tone(LabelTone::Muted),
                ))
            }
            AutosaveState::Error(msg) => row
                .icon(Icon::from_source(
                    "err_icon",
                    "",
                    IconSource::BuiltinStyled(
                        IconKind::AlertCircle,
                        IconStyle::new().size(14).color(palette::RED_600),
                    ),
                ))
                .width(Width::Fixed(16))
                .label(apply_ts(
                    Label::themed("status", msg).color(palette::RED_600),
                ))
                .button(
                    Button::themed("retry", self.retry_label)
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Compact),
                )
                .width(Width::Content),
            AutosaveState::Offline => row
                .icon(Icon::from_source(
                    "offline",
                    "",
                    IconSource::BuiltinStyled(
                        IconKind::AlertTriangle,
                        IconStyle::new().size(14).color(palette::AMBER_600),
                    ),
                ))
                .width(Width::Fixed(16))
                .label(apply_ts(
                    Label::themed("status", self.offline_label).color(palette::AMBER_600),
                )),
        }
    }
}

// ============================================================================
// 10. PasswordStrength & ButtonGroup
// ============================================================================

/// Validation rule row evaluated inside [`PasswordStrength`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PasswordRule {
    pub label: String,
    pub met: bool,
}

impl PasswordRule {
    pub fn new(label: impl Into<String>, met: bool) -> Self {
        Self {
            label: label.into(),
            met,
        }
    }
}

/// Redacted [`PasswordInput`] paired with a 4-segment strength meter and rule checklist.
pub struct PasswordStrength {
    scope: &'static str,
    label: String,
    value: String,
    placeholder: Option<String>,
    disabled: bool,
    score: u8,
    level_labels: [String; 4],
    rules: Vec<PasswordRule>,
    show_rules: bool,
    surface: Option<SurfaceStyle>,
}

impl PasswordStrength {
    /// Deterministic pure-Rust strength heuristic returning `0..=4`.
    pub fn score(password: &str) -> u8 {
        if password.is_empty() {
            return 0;
        }
        let len_ok = password.chars().count() >= 8;
        let has_upper = password.chars().any(char::is_uppercase);
        let has_digit = password.chars().any(|c| c.is_ascii_digit());
        let has_sym = password
            .chars()
            .any(|c| !c.is_alphanumeric() && !c.is_whitespace());
        u8::from(len_ok) + u8::from(has_upper) + u8::from(has_digit) + u8::from(has_sym)
    }

    /// Standard 4-item rule breakdown matching [`Self::score`].
    pub fn default_rules(password: &str) -> Vec<PasswordRule> {
        vec![
            PasswordRule::new("At least 8 characters", password.chars().count() >= 8),
            PasswordRule::new("Uppercase letter", password.chars().any(char::is_uppercase)),
            PasswordRule::new("Number", password.chars().any(|c| c.is_ascii_digit())),
            PasswordRule::new(
                "Symbol",
                password
                    .chars()
                    .any(|c| !c.is_alphanumeric() && !c.is_whitespace()),
            ),
        ]
    }

    pub fn new(scope: &'static str, label: impl Into<String>, value: impl Into<String>) -> Self {
        let val: String = value.into();
        let score = Self::score(&val);
        let rules = Self::default_rules(&val);
        Self {
            scope,
            label: label.into(),
            value: val,
            placeholder: None,
            disabled: false,
            score,
            level_labels: [
                "Weak".to_owned(),
                "Fair".to_owned(),
                "Good".to_owned(),
                "Strong".to_owned(),
            ],
            rules,
            show_rules: true,
            surface: None,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn custom_score(mut self, score: u8) -> Self {
        self.score = score.min(4);
        self
    }

    pub fn level_labels(
        mut self,
        weak: impl Into<String>,
        fair: impl Into<String>,
        good: impl Into<String>,
        strong: impl Into<String>,
    ) -> Self {
        self.level_labels = [weak.into(), fair.into(), good.into(), strong.into()];
        self
    }

    pub fn rules(mut self, rules: Vec<PasswordRule>) -> Self {
        self.rules = rules;
        self
    }

    pub fn show_rules(mut self, show: bool) -> Self {
        self.show_rules = show;
        self
    }

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = Some(surface);
        self
    }

    pub fn view(self) -> Column {
        let mut field =
            PasswordInput::new("password", self.label, self.value).disabled(self.disabled);
        if let Some(ph) = self.placeholder {
            field = field.placeholder(ph);
        }
        if let Some(sf) = self.surface {
            field = field.surface(sf);
        }

        let sc = self.score.min(4);
        #[cfg_attr(not(feature = "text"), allow(unused_variables))]
        let (lvl_text, active_col, lvl_variant) = match sc {
            0 | 1 => (
                self.level_labels[0].clone(),
                palette::RED_600,
                BadgeVariant::Danger,
            ),
            2 => (
                self.level_labels[1].clone(),
                palette::AMBER_600,
                BadgeVariant::Warning,
            ),
            3 => (
                self.level_labels[2].clone(),
                palette::BLUE_600,
                BadgeVariant::Accent,
            ),
            _ => (
                self.level_labels[3].clone(),
                palette::EMERALD_600,
                BadgeVariant::Success,
            ),
        };

        let meter = Custom::graphic("strength_bar", lvl_text.clone(), 180, 10);
        #[cfg(feature = "text")]
        let meter = {
            use crate::core::RectExt;
            meter.paint(move |ctx| {
                let b = ctx.bounds;
                let w = b.right().saturating_sub(b.left()).max(8);
                let cy = b
                    .top()
                    .saturating_add(b.bottom().saturating_sub(b.top()) / 2);
                let gap = 5;
                let seg_w = ((w - 3 * gap) / 4).max(4);
                for idx in 0..4_u8 {
                    let sx = b.left().saturating_add(i32::from(idx) * (seg_w + gap));
                    let fill = if idx < sc {
                        active_col
                    } else {
                        ctx.theme.colors.border_subtle
                    };
                    ctx.scene.rounded_rect(
                        crate::Rect::new(sx, cy - 3, seg_w, 6),
                        ctx.clip,
                        3,
                        fill,
                    );
                }
                Ok(())
            })
        };

        let summary = Row::new("strength_row")
            .align(Align::Center)
            .spacing(0, 8)
            .custom(meter)
            .badge(Badge::new("level", lvl_text).variant(lvl_variant))
            .width(Width::Content);

        let mut col = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(0, 6)
            .password_input(field)
            .row(summary);

        if self.show_rules {
            let mut rules_row = Row::new("rules").align(Align::Center).spacing(0, 8).wrap();
            for (i, r) in self.rules.into_iter().enumerate() {
                let col_badge = if r.met {
                    Badge::new("rule", r.label)
                        .variant(BadgeVariant::Success)
                        .status_dot(true)
                } else {
                    Badge::new("rule", r.label)
                        .variant(BadgeVariant::Neutral)
                        .status_dot(true)
                };
                rules_row = rules_row
                    .column(
                        Column::nested("r_wrap")
                            .keyed(i as u64 + 1)
                            .spacing(0, 0)
                            .badge(col_badge),
                    )
                    .width(Width::Content);
            }
            col = col.row(rules_row);
        }
        col
    }
}

/// Bordered joined group of related command or view buttons.
pub struct ButtonGroup {
    scope: &'static str,
    label: String,
    items: Vec<Button>,
    selected: Option<&'static str>,
    size: ButtonSize,
    gap: i32,
    card_style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
    active_style: Option<ButtonStyle>,
    inactive_style: Option<ButtonStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
}

impl ButtonGroup {
    pub fn new(scope: &'static str, label: impl Into<String>) -> Self {
        Self {
            scope,
            label: label.into(),
            items: Vec::new(),
            selected: None,
            size: ButtonSize::Compact,
            gap: 2,
            card_style: None,
            surface: None,
            active_style: None,
            inactive_style: None,
            glass: None,
            blur: None,
        }
    }

    pub fn item(mut self, key: &'static str, text: impl Into<String>) -> Self {
        self.items.push(Button::themed(key, text));
        self
    }

    pub fn button(mut self, button: Button) -> Self {
        self.items.push(button);
        self
    }

    pub fn selected(mut self, key: &'static str) -> Self {
        self.selected = Some(key);
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn gap(mut self, pixels: i32) -> Self {
        self.gap = pixels.max(0);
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

    pub fn active_style(mut self, style: ButtonStyle) -> Self {
        self.active_style = Some(style);
        self
    }

    pub fn inactive_style(mut self, style: ButtonStyle) -> Self {
        self.inactive_style = Some(style);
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

    pub fn view(self) -> Card {
        let mut bar = Row::toolbar(self.scope, self.label.clone()).spacing(0, self.gap);
        for mut btn in self.items {
            let active = self.selected.is_some_and(|k| k == btn.key());
            btn = btn
                .variant(if active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .size(self.size);
            if active && let Some(st) = self.active_style {
                btn = btn.style(st);
            } else if !active && let Some(st) = self.inactive_style {
                btn = btn.style(st);
            }
            bar = bar.button(btn).width(Width::Content);
        }
        let pad = self.card_style.and_then(|s| s.padding).map_or(3, i32::from);
        let col = Column::nested("group_wrap")
            .keyed(scope_item(self.scope))
            .spacing(pad, 0)
            .row(bar);
        apply_card_surface(
            Card::new(self.label, col),
            self.card_style,
            self.surface,
            self.glass,
            self.blur,
        )
    }
}

// ============================================================================
// 11. ToolApproval & Citations
// ============================================================================

/// Impact tier for an AI or system tool call inside [`ToolApproval`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolRisk {
    #[default]
    Read,
    Write,
    Destructive,
}

impl ToolRisk {
    fn default_label(self) -> &'static str {
        match self {
            Self::Read => "Read-only",
            Self::Write => "Modifies state",
            Self::Destructive => "Destructive",
        }
    }

    fn badge_variant(self) -> BadgeVariant {
        match self {
            Self::Read => BadgeVariant::Neutral,
            Self::Write => BadgeVariant::Warning,
            Self::Destructive => BadgeVariant::Danger,
        }
    }
}

/// Interactive confirmation card for an AI tool call (`deny`, `once`, optional `always`).
pub struct ToolApproval {
    scope: &'static str,
    tool_name: String,
    summary: String,
    source: Option<String>,
    args_preview: Option<String>,
    risk: ToolRisk,
    risk_label: Option<String>,
    deny_label: String,
    once_label: String,
    always_label: Option<String>,
    disabled: bool,
    card_style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
}

impl ToolApproval {
    pub fn new(
        scope: &'static str,
        tool_name: impl Into<String>,
        summary: impl Into<String>,
    ) -> Self {
        Self {
            scope,
            tool_name: tool_name.into(),
            summary: summary.into(),
            source: None,
            args_preview: None,
            risk: ToolRisk::Read,
            risk_label: None,
            deny_label: "Deny".to_owned(),
            once_label: "Allow once".to_owned(),
            always_label: None,
            disabled: false,
            card_style: None,
            surface: None,
            glass: None,
            blur: None,
        }
    }

    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    pub fn args(mut self, args: impl Into<String>) -> Self {
        self.args_preview = Some(args.into());
        self
    }

    pub fn risk(mut self, risk: ToolRisk) -> Self {
        self.risk = risk;
        self
    }

    pub fn risk_label(mut self, label: impl Into<String>) -> Self {
        self.risk_label = Some(label.into());
        self
    }

    pub fn labels(
        mut self,
        deny: impl Into<String>,
        once: impl Into<String>,
        always: Option<&str>,
    ) -> Self {
        self.deny_label = deny.into();
        self.once_label = once.into();
        self.always_label = always.map(ToOwned::to_owned);
        self
    }

    pub fn always_label(mut self, label: impl Into<String>) -> Self {
        self.always_label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    pub fn view(self) -> Card {
        let risk_txt = self
            .risk_label
            .unwrap_or_else(|| self.risk.default_label().to_owned());
        let header = Row::new("header")
            .align(Align::Center)
            .spacing(0, 8)
            .icon(Icon::from_source(
                "tool_icon",
                "",
                IconSource::BuiltinStyled(IconKind::Lock, IconStyle::new().size(16)),
            ))
            .width(Width::Fixed(18))
            .label(Label::themed("tool_name", self.tool_name.clone()).tone(LabelTone::Subheading))
            .badge(
                Badge::new("risk", risk_txt)
                    .variant(self.risk.badge_variant())
                    .status_dot(true),
            )
            .width(Width::Content);

        let pad = self
            .card_style
            .and_then(|s| s.padding)
            .map_or(14, i32::from);
        let mut col = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(pad, 8)
            .row(header)
            .label(
                Label::themed("summary", self.summary)
                    .tone(LabelTone::Body)
                    .wrap(),
            );

        if let Some(src) = self.source {
            col = col.label(
                Label::themed("source", format!("Target: {src}"))
                    .tone(LabelTone::Caption)
                    .wrap(),
            );
        }

        if let Some(args) = self.args_preview {
            let code_card = Card::new(
                "Arguments",
                Column::nested("args_wrap")
                    .spacing(10, 0)
                    .label(Label::themed("args", args).tone(LabelTone::Caption).wrap()),
            );
            col = col.card(code_card);
        }

        let once_variant = if self.risk == ToolRisk::Destructive {
            ButtonVariant::Destructive
        } else {
            ButtonVariant::Primary
        };
        let mut footer = Row::new("footer")
            .justify(Justify::End)
            .align(Align::Center)
            .spacing(0, 8)
            .button(
                Button::themed("deny", self.deny_label)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Compact)
                    .disabled(self.disabled),
            )
            .width(Width::Content)
            .button(
                Button::themed("once", self.once_label)
                    .variant(once_variant)
                    .size(ButtonSize::Compact)
                    .disabled(self.disabled),
            )
            .width(Width::Content);

        if let Some(always) = self.always_label {
            footer = footer
                .button(
                    Button::themed("always", always)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .disabled(self.disabled),
                )
                .width(Width::Content);
        }
        col = col.row(footer);

        apply_card_surface(
            Card::new(format!("{} approval", self.tool_name), col),
            self.card_style,
            self.surface,
            self.glass,
            self.blur,
        )
    }
}

/// Source entry rendered inside [`Citations`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CitationSource {
    pub index: u16,
    pub domain: String,
    pub title: String,
    pub date: Option<String>,
    pub excerpt: Option<String>,
}

impl CitationSource {
    pub fn new(index: u16, domain: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            index,
            domain: domain.into(),
            title: title.into(),
            date: None,
            excerpt: None,
        }
    }

    pub fn date(mut self, date: impl Into<String>) -> Self {
        self.date = Some(date.into());
        self
    }

    pub fn excerpt(mut self, excerpt: impl Into<String>) -> Self {
        self.excerpt = Some(excerpt.into());
        self
    }
}

/// Inline numbered citation chips (`c0`..`c15`) with expandable source preview cards.
pub struct Citations {
    scope: &'static str,
    heading: String,
    sources: Vec<CitationSource>,
    selected: Option<u16>,
    expanded: bool,
    max_chips: usize,
    show_all_label: String,
    show_less_label: String,
    card_style: Option<CardStyle>,
    surface: Option<SurfaceStyle>,
}

impl Citations {
    pub fn new(scope: &'static str, heading: impl Into<String>) -> Self {
        Self {
            scope,
            heading: heading.into(),
            sources: Vec::new(),
            selected: None,
            expanded: false,
            max_chips: 4,
            show_all_label: "Show all".to_owned(),
            show_less_label: "Show less".to_owned(),
            card_style: None,
            surface: None,
        }
    }

    pub fn source(mut self, source: CitationSource) -> Self {
        if self.sources.len() < CITATION_KEYS.len() {
            self.sources.push(source);
        }
        self
    }

    pub fn sources(mut self, sources: impl IntoIterator<Item = CitationSource>) -> Self {
        for s in sources {
            if self.sources.len() >= CITATION_KEYS.len() {
                break;
            }
            self.sources.push(s);
        }
        self
    }

    pub fn selected(mut self, index: u16) -> Self {
        self.selected = Some(index);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn max_chips(mut self, max: usize) -> Self {
        self.max_chips = max.clamp(1, CITATION_KEYS.len());
        self
    }

    pub fn toggle_labels(
        mut self,
        show_all: impl Into<String>,
        show_less: impl Into<String>,
    ) -> Self {
        self.show_all_label = show_all.into();
        self.show_less_label = show_less.into();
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

    pub fn view(self) -> Column {
        let count = self.sources.len();
        let heading = if count == 1 && self.heading == "Sources" {
            "Source"
        } else {
            &self.heading
        };
        let mut head = Row::new("head")
            .align(Align::Center)
            .spacing(0, 8)
            .badge(
                Badge::new("count", format!("{count} {heading}"))
                    .variant(BadgeVariant::Neutral)
                    .status_dot(true),
            )
            .width(Width::Content);
        if count > self.max_chips {
            let toggle_txt = if self.expanded {
                self.show_less_label
            } else {
                format!("{} ({count})", self.show_all_label)
            };
            head = head
                .button(
                    Button::themed("toggle", toggle_txt)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact),
                )
                .width(Width::Content);
        }

        let visible_chips = if self.expanded {
            count
        } else {
            count.min(self.max_chips)
        };
        let mut chips = Row::new("chips").align(Align::Center).spacing(0, 6).wrap();
        for (i, src) in self.sources.iter().take(visible_chips).enumerate() {
            let is_sel = self.selected == Some(src.index);
            let btn = Button::themed(CITATION_KEYS[i], format!("[{}] {}", src.index, src.domain))
                .variant(if is_sel {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                })
                .size(ButtonSize::Compact);
            chips = chips.button(btn).width(Width::Content);
        }

        let mut col = Column::nested(self.scope)
            .keyed(scope_item(self.scope))
            .spacing(0, 8)
            .row(head)
            .row(chips);

        let previews: Vec<&CitationSource> = if self.expanded {
            self.sources.iter().collect()
        } else {
            self.sources
                .iter()
                .filter(|s| Some(s.index) == self.selected)
                .collect()
        };

        for (i, src) in previews.into_iter().enumerate() {
            let initial = src
                .domain
                .chars()
                .find(|c| c.is_ascii_alphanumeric())
                .map_or_else(|| "?".to_owned(), |c| c.to_ascii_uppercase().to_string());
            let mut phead = Row::new("phead")
                .align(Align::Center)
                .spacing(0, 8)
                .badge(
                    Badge::new("dom", format!("[{}] {}", src.index, initial))
                        .variant(BadgeVariant::Accent),
                )
                .width(Width::Content)
                .label(Label::themed("title", src.title.clone()).tone(LabelTone::Subheading));
            if let Some(dt) = &src.date {
                phead = phead
                    .label(Label::themed("date", dt.clone()).tone(LabelTone::Caption))
                    .width(Width::Content);
            }
            let pad = self
                .card_style
                .and_then(|s| s.padding)
                .map_or(10, i32::from);
            let mut pcol = Column::nested("preview")
                .keyed(i as u64 + 1)
                .spacing(pad, 4)
                .row(phead);
            if let Some(ex) = &src.excerpt {
                pcol = pcol.label(
                    Label::themed("excerpt", ex.clone())
                        .tone(LabelTone::Caption)
                        .wrap(),
                );
            }
            col = col.card(apply_card_surface(
                Card::new(src.title.clone(), pcol),
                self.card_style,
                self.surface,
                None,
                None,
            ));
        }

        col
    }
}
