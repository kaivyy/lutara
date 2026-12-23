use super::scope_item;
#[cfg(feature = "text")]
use crate::Rect;
use crate::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle,
    Color, Column, Custom, Icon, IconKind, IconSource, IconStyle, Label, LabelTone, Row, Spinner,
    SpinnerVariant, TextAlign, TextStyle, Width,
};

/// Lifecycle state for an agent reasoning disclosure ([`Thinking`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThinkingStatus {
    #[default]
    Thinking,
    Done,
    Stopped,
}

/// Collapsible reasoning disclosure showing live spinner/status, formatted duration,
/// collapsed preview line, or expanded step list, with customizable colors, styles, and surfaces.
pub struct Thinking {
    scope: &'static str,
    title: String,
    status: ThinkingStatus,
    expanded: bool,
    duration_secs: Option<u32>,
    summary: Option<String>,
    steps: Vec<String>,
    status_labels: Option<[String; 3]>,
    header_label: Option<String>,
    done_color: Option<Color>,
    stopped_color: Option<Color>,
    spinner_variant: SpinnerVariant,
    spinner_color: Option<Color>,
    toggle_style: Option<ButtonStyle>,
    card_style: Option<CardStyle>,
    blur: Option<crate::BackdropBlur>,
    glass: Option<crate::LiquidGlass>,
    text_style: Option<TextStyle>,
    gap: i32,
}

impl Thinking {
    pub fn new(scope: &'static str, title: impl Into<String>, status: ThinkingStatus) -> Self {
        Self {
            scope,
            title: title.into(),
            status,
            expanded: false,
            duration_secs: None,
            summary: None,
            steps: Vec::new(),
            status_labels: None,
            header_label: None,
            done_color: None,
            stopped_color: None,
            spinner_variant: SpinnerVariant::Ring,
            spinner_color: None,
            toggle_style: None,
            card_style: None,
            blur: None,
            glass: None,
            text_style: None,
            gap: 6,
        }
    }

    /// Format elapsed reasoning duration consistently (`"<1s"`, `"4s"`, `"1m 12s"`).
    pub fn format_duration(seconds: u32) -> String {
        if seconds == 0 {
            "<1s".to_owned()
        } else if seconds < 60 {
            format!("{seconds}s")
        } else {
            format!("{}m {:02}s", seconds / 60, seconds % 60)
        }
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn duration_seconds(mut self, seconds: u32) -> Self {
        self.duration_secs = Some(seconds);
        self
    }

    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    pub fn step(mut self, step: impl Into<String>) -> Self {
        self.steps.push(step.into());
        self
    }

    pub fn steps<I, S>(mut self, steps: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.steps.extend(steps.into_iter().map(Into::into));
        self
    }

    pub fn status_labels(
        mut self,
        thinking: impl Into<String>,
        done: impl Into<String>,
        stopped: impl Into<String>,
    ) -> Self {
        self.status_labels = Some([thinking.into(), done.into(), stopped.into()]);
        self
    }

    pub fn header_label(mut self, label: impl Into<String>) -> Self {
        self.header_label = Some(label.into());
        self
    }

    pub fn done_color(mut self, color: Color) -> Self {
        self.done_color = Some(color);
        self
    }

    pub fn stopped_color(mut self, color: Color) -> Self {
        self.stopped_color = Some(color);
        self
    }

    pub fn spinner_variant(mut self, variant: SpinnerVariant) -> Self {
        self.spinner_variant = variant;
        self
    }

    pub fn spinner_color(mut self, color: Color) -> Self {
        self.spinner_color = Some(color);
        self
    }

    pub fn toggle_style(mut self, style: ButtonStyle) -> Self {
        self.toggle_style = Some(style);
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

    pub fn gap(mut self, pixels: i32) -> Self {
        self.gap = pixels.max(0);
        self
    }

    pub fn view(self) -> Card {
        let dur_suffix = self
            .duration_secs
            .map(|s| format!(" ({})", Self::format_duration(s)))
            .unwrap_or_default();
        let header_text = match (self.header_label, &self.status_labels, self.status) {
            (Some(custom), _, _) => custom,
            (None, Some(lbls), ThinkingStatus::Thinking) => format!("{}{dur_suffix}", lbls[0]),
            (None, Some(lbls), ThinkingStatus::Done) => format!("{}{dur_suffix}", lbls[1]),
            (None, Some(lbls), ThinkingStatus::Stopped) => format!("{}{dur_suffix}", lbls[2]),
            (None, None, ThinkingStatus::Thinking) => format!("{}{dur_suffix}", self.title),
            (None, None, ThinkingStatus::Done) => match self.duration_secs {
                Some(s) => format!("Thought for {}", Self::format_duration(s)),
                None => self.title.clone(),
            },
            (None, None, ThinkingStatus::Stopped) => match self.duration_secs {
                Some(s) => format!("Stopped after {}", Self::format_duration(s)),
                None => "Stopped".to_owned(),
            },
        };
        let collapsible = !self.steps.is_empty();
        let mut head = Row::new(self.scope).align(Align::Center).spacing(0, 8);
        match self.status {
            ThinkingStatus::Thinking => {
                let mut sp = Spinner::new("spin", "")
                    .variant(self.spinner_variant)
                    .size(18);
                if let Some(c) = self.spinner_color {
                    sp = sp.color(c);
                }
                head = head.spinner(sp).width(Width::Fixed(20));
            }
            ThinkingStatus::Done => {
                let col = self.done_color.unwrap_or(crate::palette::EMERALD_600);
                head = head
                    .icon(Icon::from_source(
                        "status",
                        "",
                        IconSource::BuiltinStyled(
                            IconKind::CheckCircle,
                            IconStyle::new().size(16).color(col),
                        ),
                    ))
                    .width(Width::Fixed(20));
            }
            ThinkingStatus::Stopped => {
                let col = self.stopped_color.unwrap_or(crate::palette::AMBER_600);
                head = head
                    .icon(Icon::from_source(
                        "status",
                        "",
                        IconSource::BuiltinStyled(
                            IconKind::AlertCircle,
                            IconStyle::new().size(16).color(col),
                        ),
                    ))
                    .width(Width::Fixed(20));
            }
        }
        let mut toggle = Button::themed("toggle", header_text)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Compact)
            .align(TextAlign::Start);
        if collapsible {
            toggle = toggle.trailing_icon(if self.expanded {
                IconKind::ChevronDown
            } else {
                IconKind::ChevronRight
            });
        }
        if let Some(st) = self.toggle_style {
            toggle = toggle.style(st);
        }
        if let Some(ts) = self.text_style {
            toggle = toggle.text_style(ts);
        }
        head = head.button(toggle);

        let pad = self
            .card_style
            .and_then(|s| s.padding)
            .map_or(12, i32::from);
        let mut col = Column::nested("thinking_card")
            .keyed(scope_item(self.scope))
            .spacing(pad, self.gap)
            .row(head);
        if self.expanded {
            for (i, step) in self.steps.into_iter().enumerate() {
                let mut lbl = Label::themed("text", step).tone(LabelTone::Muted).wrap();
                if let Some(ts) = self.text_style {
                    lbl = lbl.text_style(ts);
                }
                col = col.row(
                    Row::new("step")
                        .keyed(i as u64 + 1)
                        .spacing(0, 6)
                        .label(lbl),
                );
            }
        } else {
            let preview = self.summary.or_else(|| self.steps.into_iter().last());
            if let Some(p) = preview {
                let mut lbl = Label::themed("summary", p).tone(LabelTone::Muted).wrap();
                if let Some(ts) = self.text_style {
                    lbl = lbl.text_style(ts);
                }
                col = col.label(lbl);
            }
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

/// Execution status of a single step inside [`AgentPlan`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlanStepStatus {
    #[default]
    Pending,
    Running,
    Done,
    Failed,
}

/// Step definition inside an [`AgentPlan`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStep {
    pub title: String,
    pub status: PlanStepStatus,
    pub detail: Option<String>,
}

impl PlanStep {
    pub fn new(title: impl Into<String>, status: PlanStepStatus) -> Self {
        Self {
            title: title.into(),
            status,
            detail: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// Structured multi-step agent progress card with per-step status icons/spinners,
/// optional details, customizable status/badge colors, typography, and completion counter badge.
pub struct AgentPlan {
    scope: &'static str,
    title: String,
    steps: Vec<PlanStep>,
    counter_label: Option<String>,
    badge_variant: Option<BadgeVariant>,
    card_style: Option<CardStyle>,
    blur: Option<crate::BackdropBlur>,
    glass: Option<crate::LiquidGlass>,
    text_style: Option<TextStyle>,
    accent: Option<Color>,
    failed_color: Option<Color>,
    pending_color: Option<Color>,
    spinner_variant: SpinnerVariant,
    spinner_color: Option<Color>,
    show_progress_bar: bool,
    progress_bar_height: u16,
    gap: i32,
}

impl AgentPlan {
    pub fn new(scope: &'static str, title: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            steps: Vec::new(),
            counter_label: None,
            badge_variant: None,
            card_style: None,
            blur: None,
            glass: None,
            text_style: None,
            accent: None,
            failed_color: None,
            pending_color: None,
            spinner_variant: SpinnerVariant::Ring,
            spinner_color: None,
            show_progress_bar: true,
            progress_bar_height: 4,
            gap: 8,
        }
    }

    pub fn step(mut self, step: PlanStep) -> Self {
        self.steps.push(step);
        self
    }

    pub fn steps(mut self, steps: impl IntoIterator<Item = PlanStep>) -> Self {
        self.steps.extend(steps);
        self
    }

    pub fn counter_label(mut self, label: impl Into<String>) -> Self {
        self.counter_label = Some(label.into());
        self
    }

    pub fn badge_variant(mut self, variant: BadgeVariant) -> Self {
        self.badge_variant = Some(variant);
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

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn failed_color(mut self, color: Color) -> Self {
        self.failed_color = Some(color);
        self
    }

    pub fn pending_color(mut self, color: Color) -> Self {
        self.pending_color = Some(color);
        self
    }

    pub fn spinner_variant(mut self, variant: SpinnerVariant) -> Self {
        self.spinner_variant = variant;
        self
    }

    pub fn spinner_color(mut self, color: Color) -> Self {
        self.spinner_color = Some(color);
        self
    }

    pub fn show_progress_bar(mut self, show: bool) -> Self {
        self.show_progress_bar = show;
        self
    }

    /// Segmented step progress bar height in logical pixels (`2..=10`, default `4`).
    pub fn progress_bar_height(mut self, height: u16) -> Self {
        self.progress_bar_height = height.clamp(2, 10);
        self
    }

    pub fn gap(mut self, pixels: i32) -> Self {
        self.gap = pixels.max(0);
        self
    }

    pub fn view(self) -> Card {
        let total = self.steps.len();
        let done = self
            .steps
            .iter()
            .filter(|s| s.status == PlanStepStatus::Done)
            .count();
        let running = self
            .steps
            .iter()
            .any(|s| s.status == PlanStepStatus::Running);
        let failed = self
            .steps
            .iter()
            .any(|s| s.status == PlanStepStatus::Failed);
        let counter_text = self
            .counter_label
            .unwrap_or_else(|| format!("{done}/{total}"));
        let badge_variant = self.badge_variant.unwrap_or_else(|| {
            if failed {
                BadgeVariant::Danger
            } else if running || (total > 0 && done == total) {
                BadgeVariant::Accent
            } else {
                BadgeVariant::Neutral
            }
        });
        let header = Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, 8)
            .label(Label::themed("title", self.title.clone()).tone(LabelTone::Subheading))
            .badge(Badge::new("counter", counter_text).variant(badge_variant))
            .width(Width::Content);
        let pad = self
            .card_style
            .and_then(|s| s.padding)
            .map_or(14, i32::from);
        let mut col = Column::nested("agent_plan_card")
            .keyed(scope_item(self.scope))
            .spacing(pad, self.gap)
            .row(header);
        let failed_col = self.failed_color.unwrap_or(crate::palette::ROSE_600);
        if self.show_progress_bar && total > 0 {
            #[cfg_attr(not(feature = "text"), allow(unused_variables))]
            let (statuses, done_col_opt, seg_h) = (
                self.steps.iter().map(|s| s.status).collect::<Vec<_>>(),
                self.accent,
                self.progress_bar_height,
            );
            let bar = Custom::graphic("progress", format!("{done}/{total}"), 160, seg_h);
            #[cfg(feature = "text")]
            let bar = {
                use crate::core::RectExt;
                bar.paint(move |ctx| {
                    let b = ctx.bounds;
                    let w = b.right().saturating_sub(b.left());
                    let h = b.bottom().saturating_sub(b.top()).max(2);
                    let r = ((h / 2) as u8).clamp(1, 5);
                    let n = statuses.len() as i32;
                    let gap = 4_i32;
                    let avail = w.saturating_sub((n - 1) * gap).max(n);
                    let active_col = done_col_opt.unwrap_or(ctx.theme.colors.accent);
                    for (idx, st) in statuses.iter().enumerate() {
                        let i0 = idx as i32;
                        let x0 = b.left().saturating_add((i0 * avail) / n + i0 * gap);
                        let x1 = b
                            .left()
                            .saturating_add(((i0 + 1) * avail) / n + i0 * gap)
                            .min(b.right());
                        let sw = x1.saturating_sub(x0).max(1);
                        let seg_r = Rect::new(x0, b.top(), sw, h);
                        ctx.scene
                            .rounded_rect(seg_r, ctx.clip, r, ctx.theme.colors.border_subtle);
                        match st {
                            PlanStepStatus::Done => {
                                ctx.scene.rounded_rect(seg_r, ctx.clip, r, active_col);
                            }
                            PlanStepStatus::Running => {
                                let fw = (sw * 3 / 4).max(h).min(sw);
                                ctx.scene.rounded_rect(
                                    Rect::new(x0, b.top(), fw, h),
                                    ctx.clip,
                                    r,
                                    active_col,
                                );
                            }
                            PlanStepStatus::Failed => {
                                ctx.scene.rounded_rect(seg_r, ctx.clip, r, failed_col);
                            }
                            PlanStepStatus::Pending => {}
                        }
                    }
                    Ok(())
                })
            };
            col = col.custom(bar);
        }
        for (i, step) in self.steps.into_iter().enumerate() {
            let mut row = Row::new("row").align(Align::Center).spacing(0, 8);
            match step.status {
                PlanStepStatus::Running => {
                    let mut sp = Spinner::new("spin", "")
                        .variant(self.spinner_variant)
                        .size(18);
                    if let Some(c) = self.spinner_color {
                        sp = sp.color(c);
                    }
                    row = row.spinner(sp).width(Width::Fixed(20));
                }
                PlanStepStatus::Done => {
                    let done_col = self.accent.unwrap_or(crate::palette::EMERALD_600);
                    row = row
                        .icon(Icon::from_source(
                            "status",
                            "",
                            IconSource::BuiltinStyled(
                                IconKind::CheckCircle,
                                IconStyle::new().size(16).color(done_col),
                            ),
                        ))
                        .width(Width::Fixed(20));
                }
                PlanStepStatus::Failed => {
                    row = row
                        .icon(Icon::from_source(
                            "status",
                            "",
                            IconSource::BuiltinStyled(
                                IconKind::AlertCircle,
                                IconStyle::new().size(16).color(failed_col),
                            ),
                        ))
                        .width(Width::Fixed(20));
                }
                PlanStepStatus::Pending => {
                    #[cfg_attr(not(feature = "text"), allow(unused_variables))]
                    let pending_col = self.pending_color;
                    let circle = Custom::graphic("status", "Pending", 20, 16);
                    #[cfg(feature = "text")]
                    let circle = {
                        use crate::core::RectExt;
                        circle.paint(move |ctx| {
                            let b = ctx.bounds;
                            let ox = b.left().saturating_add((b.right() - b.left() - 14) / 2);
                            let oy = b.top().saturating_add((b.bottom() - b.top() - 14) / 2);
                            ctx.scene.rounded_border(
                                Rect::new(ox, oy, 14, 14),
                                ctx.clip,
                                7,
                                1,
                                pending_col.unwrap_or(ctx.theme.colors.border),
                            );
                            Ok(())
                        })
                    };
                    row = row.custom(circle).width(Width::Fixed(20));
                }
            }
            let mut title_lbl = match step.status {
                PlanStepStatus::Pending => {
                    Label::themed("step_title", step.title).tone(LabelTone::Muted)
                }
                PlanStepStatus::Running | PlanStepStatus::Done => {
                    Label::themed("step_title", step.title).tone(LabelTone::Body)
                }
                PlanStepStatus::Failed => Label::themed("step_title", step.title).color(failed_col),
            };
            if let Some(mut ts) = self.text_style {
                if step.status == PlanStepStatus::Failed {
                    ts.color = failed_col;
                }
                title_lbl = title_lbl.text_style(ts);
            }
            row = row.label(title_lbl);
            let mut item = Column::nested("plan_step")
                .keyed(i as u64 + 1)
                .spacing(0, 2)
                .row(row);
            if let Some(detail) = step.detail {
                item = item.label(
                    Label::themed("detail", detail)
                        .tone(LabelTone::Caption)
                        .wrap(),
                );
            }
            col = col.column(item);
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
