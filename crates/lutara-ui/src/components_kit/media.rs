use super::apply_card_surface;
use crate::components_ext::scope_item;
use crate::{
    Align, Badge, BadgeVariant, Card, CardStyle, Color, Column, Custom, Label, LabelTone,
    RgbaImage, Row, Slider, SliderStyle, SurfaceStyle, TextAlign, TextStyle, Width,
};
#[cfg(feature = "text")]
use crate::{IconKind, palette};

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
