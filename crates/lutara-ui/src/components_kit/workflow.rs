use super::{CITATION_KEYS, apply_card_surface};
use crate::components_ext::scope_item;
use crate::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle,
    Column, Custom, Icon, IconKind, IconSource, IconStyle, Justify, Label, LabelTone,
    PasswordInput, Row, SurfaceStyle, Width, palette,
};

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
