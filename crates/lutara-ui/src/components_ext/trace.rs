use super::scope_item;
#[cfg(feature = "text")]
use crate::Rect;
use crate::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle,
    Color, Column, Custom, IconKind, IconMotion, IconSource, IconStyle, Label, LabelTone, Row,
    SurfaceStyle, TextAlign, TextInput, TextStyle, Width,
};

/// Tactile design-tool numeric input supporting expression parsing (`+8`, `*2`, `1.5rem` -> `px`),
/// inline prefix badge, unit suffix, custom stepper icons/styles/surfaces, and height-matched steppers.
pub struct ScrubInput {
    scope: &'static str,
    label: String,
    value: String,
    prefix: Option<String>,
    unit: Option<String>,
    placeholder: Option<String>,
    step_labels: Option<(String, String)>,
    step_icons: Option<(IconSource, IconSource)>,
    stepper_variant: ButtonVariant,
    stepper_style: Option<ButtonStyle>,
    show_steppers: bool,
    surface: Option<SurfaceStyle>,
    blur: Option<crate::BackdropBlur>,
    glass: Option<crate::LiquidGlass>,
    text_style: Option<TextStyle>,
    text_align: TextAlign,
    error: Option<String>,
    read_only: bool,
    disabled: bool,
    gap: i32,
}

impl ScrubInput {
    pub fn new(scope: &'static str, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            scope,
            label: label.into(),
            value: value.into(),
            prefix: None,
            unit: None,
            placeholder: None,
            step_labels: None,
            step_icons: None,
            stepper_variant: ButtonVariant::Outline,
            stepper_style: None,
            show_steppers: true,
            surface: None,
            blur: None,
            glass: None,
            text_style: None,
            text_align: TextAlign::End,
            error: None,
            read_only: false,
            disabled: false,
            gap: 4,
        }
    }

    /// Evaluate arithmetic and unit expressions (`24*2`, `+8`, `1.5rem`, `0.5turn`) safely without `eval`.
    pub fn parse_expression(text: &str, current: f64, unit: Option<&str>) -> Option<f64> {
        lutara_core::parse_scrub_expression(text, current, unit)
    }

    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.prefix = Some(text.into());
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    pub fn step_labels(mut self, dec: impl Into<String>, inc: impl Into<String>) -> Self {
        self.step_labels = Some((dec.into(), inc.into()));
        self
    }

    pub fn stepper_icons(mut self, dec: impl Into<IconSource>, inc: impl Into<IconSource>) -> Self {
        self.step_icons = Some((dec.into(), inc.into()));
        self
    }

    pub fn stepper_variant(mut self, variant: ButtonVariant) -> Self {
        self.stepper_variant = variant;
        self
    }

    pub fn stepper_style(mut self, style: ButtonStyle) -> Self {
        self.stepper_style = Some(style);
        self
    }

    pub fn show_steppers(mut self, show: bool) -> Self {
        self.show_steppers = show;
        self
    }

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = Some(surface);
        self
    }

    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.blur = Some(blur);
        self.glass = None;
        self
    }

    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.glass = Some(glass);
        self.blur = None;
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
        self
    }

    pub fn text_align(mut self, align: TextAlign) -> Self {
        self.text_align = align;
        self
    }

    pub fn error(mut self, message: impl Into<String>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn gap(mut self, pixels: i32) -> Self {
        self.gap = pixels.max(0);
        self
    }

    pub fn view(self) -> Row {
        let mut input = TextInput::new("value", self.label, self.value)
            .hide_label(true)
            .text_align(self.text_align)
            .read_only(self.read_only)
            .disabled(self.disabled);
        if let Some(pre) = self.prefix {
            input = input.prefix(pre);
        }
        if let Some(u) = self.unit {
            input = input.suffix(u);
        }
        if let Some(ph) = self.placeholder {
            input = input.placeholder(ph);
        }
        if let Some(sf) = self.surface {
            input = input.surface(sf);
        }
        if let Some(glass) = self.glass {
            input = input.liquid_glass(glass);
        } else if let Some(blur) = self.blur {
            input = input.backdrop(blur);
        }
        if let Some(err) = self.error {
            input = input.error(err);
        }
        if let Some(ts) = self.text_style {
            input = input.text_style(ts);
        }
        // Match hidden-label TextInput vertical padding (`FIELD_PADDING == 8`) unless caller overrides padding.
        let mut step_btn_style = self.stepper_style.unwrap_or_default();
        if step_btn_style.padding.is_none() {
            step_btn_style.padding = Some((10, 8));
        }
        let mut row = Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, self.gap);
        if self.show_steppers {
            let mut dec = if let Some((d, _)) = &self.step_labels {
                Button::themed("dec", d.clone())
            } else if let Some((dec_icon, _)) = &self.step_icons {
                Button::themed("dec", "").icon_source(dec_icon.clone())
            } else {
                Button::themed("dec", "").icon(IconKind::Minus)
            }
            .variant(self.stepper_variant)
            .size(ButtonSize::Medium)
            .style(step_btn_style)
            .disabled(self.disabled);
            if let Some(ts) = self.text_style {
                dec = dec.text_style(ts);
            }
            row = row.button(dec).width(Width::Content);
        }
        row = row.text_input(input);
        if self.show_steppers {
            let mut inc = if let Some((_, i)) = &self.step_labels {
                Button::themed("inc", i.clone())
            } else if let Some((_, inc_icon)) = &self.step_icons {
                Button::themed("inc", "").icon_source(inc_icon.clone())
            } else {
                Button::themed("inc", "").icon(IconKind::Plus)
            }
            .variant(self.stepper_variant)
            .size(ButtonSize::Medium)
            .style(step_btn_style)
            .disabled(self.disabled);
            if let Some(ts) = self.text_style {
                inc = inc.text_style(ts);
            }
            row = row.button(inc).width(Width::Content);
        }
        row
    }
}

/// Span category inside [`TraceWaterfall`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraceSpanKind {
    #[default]
    Agent,
    Model,
    Tool,
    Retrieval,
}

impl TraceSpanKind {
    fn tag(self) -> &'static str {
        match self {
            Self::Agent => "AG",
            Self::Model => "LLM",
            Self::Tool => "TOOL",
            Self::Retrieval => "RAG",
        }
    }

    fn default_color(self) -> Color {
        match self {
            Self::Agent => crate::palette::SLATE_600,
            Self::Model => crate::palette::BLUE_600,
            Self::Tool => crate::palette::EMERALD_600,
            Self::Retrieval => crate::palette::VIOLET_600,
        }
    }
}

/// Execution outcome for a span inside [`TraceWaterfall`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraceSpanStatus {
    #[default]
    Ok,
    Running,
    Error,
}

/// Timeline span record inside a [`TraceWaterfall`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceSpan {
    pub name: String,
    pub start_ms: u32,
    pub duration_ms: u32,
    pub depth: u8,
    pub kind: TraceSpanKind,
    pub status: TraceSpanStatus,
    pub meta: Option<String>,
    pub tag: Option<String>,
    pub color: Option<Color>,
}

impl TraceSpan {
    pub fn new(name: impl Into<String>, start_ms: u32, duration_ms: u32) -> Self {
        Self {
            name: name.into(),
            start_ms,
            duration_ms,
            depth: 0,
            kind: TraceSpanKind::Agent,
            status: TraceSpanStatus::Ok,
            meta: None,
            tag: None,
            color: None,
        }
    }

    pub fn depth(mut self, depth: u8) -> Self {
        self.depth = depth.min(8);
        self
    }

    pub fn kind(mut self, kind: TraceSpanKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn status(mut self, status: TraceSpanStatus) -> Self {
        self.status = status;
        self
    }

    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

const TRACE_AXIS_STEPS: [u32; 15] = [
    10, 20, 50, 100, 200, 250, 500, 1000, 2000, 2500, 5000, 10000, 20000, 30000, 60000,
];

fn format_span_ms(ms: u32) -> String {
    if ms < 1000 {
        format!("{ms}ms")
    } else if ms < 10_000 {
        format!("{:.2}s", f64::from(ms) / 1000.0)
    } else {
        format!("{:.1}s", f64::from(ms) / 1000.0)
    }
}

/// APM-style waterfall timeline for nested agent, model, tool, and retrieval spans
/// with proportional bars on a shared auto-stepped time axis and customizable colors, sizes, and surfaces.
pub struct TraceWaterfall {
    scope: &'static str,
    title: String,
    spans: Vec<TraceSpan>,
    total_ms: Option<u32>,
    name_width: u16,
    bar_width: u16,
    bar_height: u16,
    error_label: Option<String>,
    track_color: Option<Color>,
    error_color: Option<Color>,
    card_style: Option<CardStyle>,
    blur: Option<crate::BackdropBlur>,
    glass: Option<crate::LiquidGlass>,
    text_style: Option<TextStyle>,
    kind_colors: Option<[Color; 4]>,
    gap: i32,
}

impl TraceWaterfall {
    pub fn new(scope: &'static str, title: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            spans: Vec::new(),
            total_ms: None,
            name_width: 220,
            bar_width: 160,
            bar_height: 10,
            error_label: None,
            track_color: None,
            error_color: None,
            card_style: None,
            blur: None,
            glass: None,
            text_style: None,
            kind_colors: None,
            gap: 6,
        }
    }

    pub fn span(mut self, span: TraceSpan) -> Self {
        self.spans.push(span);
        self
    }

    pub fn spans(mut self, spans: impl IntoIterator<Item = TraceSpan>) -> Self {
        self.spans.extend(spans);
        self
    }

    pub fn total_ms(mut self, total_ms: u32) -> Self {
        self.total_ms = Some(total_ms.max(1));
        self
    }

    pub fn name_width(mut self, width: u16) -> Self {
        self.name_width = width.clamp(80, 480);
        self
    }

    pub fn bar_width(mut self, width: u16) -> Self {
        self.bar_width = width.clamp(60, 480);
        self
    }

    pub fn bar_height(mut self, height: u16) -> Self {
        self.bar_height = height.clamp(4, 20);
        self
    }

    pub fn error_label(mut self, label: impl Into<String>) -> Self {
        self.error_label = Some(label.into());
        self
    }

    pub fn track_color(mut self, color: Color) -> Self {
        self.track_color = Some(color);
        self
    }

    pub fn error_color(mut self, color: Color) -> Self {
        self.error_color = Some(color);
        self
    }

    pub fn card_style(mut self, style: CardStyle) -> Self {
        self.card_style = Some(style);
        self
    }

    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.blur = Some(blur);
        self.glass = None;
        self
    }

    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.glass = Some(glass);
        self.blur = None;
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
        self
    }

    /// Override fill colors for `[Agent, Model, Tool, Retrieval]` spans.
    pub fn kind_colors(mut self, colors: [Color; 4]) -> Self {
        self.kind_colors = Some(colors);
        self
    }

    pub fn gap(mut self, pixels: i32) -> Self {
        self.gap = pixels.max(0);
        self
    }

    pub fn view(self) -> Card {
        let max_end = self
            .spans
            .iter()
            .map(|s| s.start_ms.saturating_add(s.duration_ms))
            .max()
            .unwrap_or(1)
            .max(1);
        let effective_total = self.total_ms.unwrap_or(max_end).max(1);
        let step = TRACE_AXIS_STEPS
            .iter()
            .copied()
            .find(|&st| (effective_total as f32 / st as f32) <= 5.0)
            .unwrap_or(60_000);
        #[cfg_attr(not(feature = "text"), allow(unused_variables))]
        let axis = effective_total.div_ceil(step).saturating_mul(step).max(1);
        let errors = self
            .spans
            .iter()
            .filter(|s| s.status == TraceSpanStatus::Error)
            .count();

        let mut header = Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, 8)
            .label(Label::themed("title", self.title.clone()).tone(LabelTone::Subheading))
            .badge(
                Badge::new("total", format_span_ms(effective_total)).variant(BadgeVariant::Neutral),
            )
            .width(Width::Content);
        if errors > 0 {
            let err_text = self.error_label.unwrap_or_else(|| format!("{errors} err"));
            header = header
                .badge(Badge::new("errors", err_text).variant(BadgeVariant::Danger))
                .width(Width::Content);
        }

        let lat_col_w = self
            .spans
            .iter()
            .map(|span| match &span.meta {
                Some(m) if !m.is_empty() => {
                    format!("{} · {m}", format_span_ms(span.duration_ms)).len()
                }
                _ => format_span_ms(span.duration_ms).len(),
            })
            .max()
            .unwrap_or(5)
            .saturating_mul(8)
            .saturating_add(16)
            .clamp(68, 128) as u16;
        let name_col_w = self.name_width;

        let pad = self
            .card_style
            .and_then(|s| s.padding)
            .map_or(14, i32::from);
        let mut col = Column::nested("trace_card")
            .keyed(scope_item(self.scope))
            .spacing(pad, self.gap)
            .row(header);
        let timeline_row_h = (self.bar_height + 6).max(16);
        for (i, span) in self.spans.into_iter().enumerate() {
            let mut left = Row::new("left").align(Align::Center).spacing(0, 6);
            if span.depth > 0 {
                let indent_px = u16::from(span.depth.min(6)) * 12;
                let spacer = Custom::graphic("indent", "", indent_px, 16);
                #[cfg(feature = "text")]
                let spacer = {
                    use crate::core::RectExt;
                    let levels = usize::from(span.depth.min(6));
                    spacer.paint(move |ctx| {
                        let b = ctx.bounds;
                        let h = b.bottom().saturating_sub(b.top());
                        for d in 0..levels {
                            let gx = b.left().saturating_add((d as i32) * 12 + 5);
                            ctx.scene.rect(
                                Rect::new(gx, b.top(), 1, h),
                                ctx.clip,
                                ctx.theme.colors.border_subtle,
                            );
                        }
                        Ok(())
                    })
                };
                left = left.custom(spacer).width(Width::Fixed(indent_px));
            }
            let kind_idx = match span.kind {
                TraceSpanKind::Agent => 0,
                TraceSpanKind::Model => 1,
                TraceSpanKind::Tool => 2,
                TraceSpanKind::Retrieval => 3,
            };
            #[cfg_attr(not(feature = "text"), allow(unused_variables))]
            let (start_ms, dur_ms, span_status, span_col, bar_height, track_opt, error_opt) = (
                span.start_ms,
                span.duration_ms,
                span.status,
                span.color
                    .or_else(|| self.kind_colors.map(|c| c[kind_idx]))
                    .unwrap_or_else(|| span.kind.default_color()),
                self.bar_height,
                self.track_color,
                self.error_color,
            );
            let tag_text = span.tag.unwrap_or_else(|| span.kind.tag().to_owned());
            let kind_badge = if span.status == TraceSpanStatus::Error {
                Badge::new("kind", tag_text).variant(BadgeVariant::Danger)
            } else {
                Badge::new("kind", tag_text).variant(match span.kind {
                    TraceSpanKind::Model => BadgeVariant::Accent,
                    TraceSpanKind::Retrieval => BadgeVariant::Success,
                    TraceSpanKind::Agent | TraceSpanKind::Tool => BadgeVariant::Neutral,
                })
            };
            let mut name_lbl = Label::themed("name", span.name).tone(LabelTone::Body);
            if let Some(ts) = self.text_style {
                name_lbl = name_lbl.text_style(ts);
            }
            left = left
                .badge(kind_badge)
                .width(Width::Content)
                .label(name_lbl)
                .width(Width::flex(40));

            let readout = match &span.meta {
                Some(m) if !m.is_empty() => format!("{} · {m}", format_span_ms(span.duration_ms)),
                _ => format_span_ms(span.duration_ms),
            };
            let timeline =
                Custom::graphic("timeline", readout.clone(), self.bar_width, timeline_row_h);
            #[cfg(feature = "text")]
            let timeline = {
                use crate::core::RectExt;
                timeline.paint(move |ctx| {
                    let b = ctx.bounds;
                    let w = b.right().saturating_sub(b.left()).max(1);
                    let cy = b
                        .top()
                        .saturating_add(b.bottom().saturating_sub(b.top()) / 2);
                    let bar_h = i32::from(bar_height);
                    let track_h = (bar_h * 3 / 5).max(4);
                    let track_r = ((track_h / 2) as u8).clamp(2, 6);
                    let bar_r = ((bar_h / 2) as u8).clamp(2, 8);
                    let track_col =
                        track_opt.unwrap_or(ctx.theme.colors.border_subtle.opacity(140));
                    ctx.scene.rounded_rect(
                        Rect::new(b.left(), cy.saturating_sub(track_h / 2), w, track_h),
                        ctx.clip,
                        track_r,
                        track_col,
                    );
                    let x0 = (w as f32 * (start_ms as f32 / axis as f32)).round() as i32;
                    let bx = b.left().saturating_add(x0.clamp(0, w.saturating_sub(4)));
                    let bw = ((w as f32 * (dur_ms as f32 / axis as f32)).round() as i32)
                        .max(4)
                        .min(b.right().saturating_sub(bx).max(0));
                    if bw > 0 {
                        let fill = if span_status == TraceSpanStatus::Error {
                            error_opt.unwrap_or(ctx.theme.colors.danger)
                        } else {
                            span_col
                        };
                        ctx.scene.rounded_rect(
                            Rect::new(bx, cy.saturating_sub(bar_h / 2), bw, bar_h),
                            ctx.clip,
                            bar_r,
                            fill,
                        );
                    }
                    Ok(())
                })
            };
            let row = Row::new("span")
                .keyed(i as u64 + 1)
                .align(Align::Center)
                .spacing(0, 8)
                .row(left)
                .width(Width::Fixed(name_col_w))
                .custom(timeline)
                .width(Width::flex(self.bar_width))
                .label(
                    Label::themed("latency", readout)
                        .tone(LabelTone::Caption)
                        .align(TextAlign::End),
                )
                .width(Width::Fixed(lat_col_w));
            col = col.row(row);
        }
        let mut card = Card::new(self.title, col);
        if let Some(st) = self.card_style {
            card = card.style(st);
        }
        if let Some(glass) = self.glass {
            card = card.liquid_glass(glass);
        } else if let Some(blur) = self.blur {
            card = card.backdrop(blur);
        }
        card
    }
}

/// Tool button specification inside a [`ToolDock`].
#[derive(Clone, Debug)]
pub struct DockTool {
    pub key: &'static str,
    pub label: String,
    pub icon: IconSource,
    pub shortcut: Option<String>,
    pub disabled: bool,
}

impl DockTool {
    pub fn new(key: &'static str, label: impl Into<String>, icon: IconKind) -> Self {
        Self {
            key,
            label: label.into(),
            icon: IconSource::BuiltinStyled(icon, IconStyle::new().size(16)),
            shortcut: None,
            disabled: false,
        }
    }

    pub fn icon_source(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

enum DockEntry {
    Tool(DockTool),
    Separator,
}

/// Floating editor tool bar backed by `Role::TabList` with spring active indicator,
/// keyboard arrow navigation, configurable icon motion/labels, and solid/blur/glass surface support.
pub struct ToolDock {
    scope: &'static str,
    label: String,
    active: &'static str,
    entries: Vec<DockEntry>,
    size: ButtonSize,
    card_style: Option<CardStyle>,
    active_style: Option<ButtonStyle>,
    inactive_style: Option<ButtonStyle>,
    text_style: Option<TextStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
    stretch: bool,
    show_labels: bool,
    icon_motion: IconMotion,
    gap: Option<i32>,
}

impl ToolDock {
    pub fn new(scope: &'static str, active: &'static str) -> Self {
        Self {
            scope,
            label: "Tools".to_owned(),
            active,
            entries: Vec::new(),
            size: ButtonSize::Compact,
            card_style: None,
            active_style: None,
            inactive_style: None,
            text_style: None,
            glass: None,
            blur: None,
            stretch: true,
            show_labels: false,
            icon_motion: IconMotion::Pop,
            gap: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn tool(mut self, tool: DockTool) -> Self {
        self.entries.push(DockEntry::Tool(tool));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(DockEntry::Separator);
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn card_style(mut self, style: CardStyle) -> Self {
        self.card_style = Some(style);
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

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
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

    pub fn stretch_indicator(mut self, enabled: bool) -> Self {
        self.stretch = enabled;
        self
    }

    pub fn show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    pub fn icon_motion(mut self, motion: IconMotion) -> Self {
        self.icon_motion = motion;
        self
    }

    pub fn gap(mut self, pixels: i32) -> Self {
        self.gap = Some(pixels.max(0));
        self
    }

    pub fn view(self) -> Card {
        let active = self.active;
        let size = self.size;
        let active_style = self.active_style;
        let inactive_style = self.inactive_style;
        let text_style = self.text_style;
        let stretch = self.stretch;
        let show_labels = self.show_labels;
        let icon_motion = self.icon_motion;
        let items = self.entries.into_iter().map(|entry| match entry {
            DockEntry::Separator => None,
            DockEntry::Tool(t) => {
                let is_active = t.key == active;
                let text = if show_labels { t.label } else { String::new() };
                let mut btn = Button::themed(t.key, text)
                    .variant(if is_active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(size)
                    .icon_source(t.icon)
                    .disabled(t.disabled);
                if icon_motion != IconMotion::None {
                    btn = btn.icon_motion(icon_motion);
                }
                if let Some(kbd) = t.shortcut {
                    btn = btn.shortcut(kbd);
                }
                if let Some(ts) = text_style {
                    btn = btn.text_style(ts);
                }
                if is_active {
                    if stretch {
                        btn = btn.stretch_tab(true);
                    }
                    if let Some(st) = active_style {
                        btn = btn.style(st);
                    }
                } else if let Some(st) = inactive_style {
                    btn = btn.style(st);
                }
                Some(btn)
            }
        });
        let mut dock_row = Row::tabs_with_separators(self.scope, self.label.clone(), active, items);
        if let Some(g) = self.gap {
            dock_row = dock_row.spacing(0, g);
        }
        let pad = self.card_style.and_then(|s| s.padding).map_or(4, i32::from);
        let mut card = Card::new(
            self.label,
            Column::nested("dock_wrap")
                .keyed(scope_item(self.scope))
                .spacing(pad, 0)
                .row(dock_row),
        );
        if let Some(st) = self.card_style {
            card = card.style(st);
        }
        if let Some(glass) = self.glass {
            card = card.liquid_glass(glass);
        } else if let Some(blur) = self.blur {
            card = card.backdrop(blur);
        }
        card
    }
}
