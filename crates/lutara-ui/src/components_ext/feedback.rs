use super::inputs::CalloutTone;
use super::scope_item;
#[cfg(feature = "text")]
use crate::Rect;
use crate::{
    Align, Badge, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle, Color, Column,
    Custom, Icon, IconKind, IconMotion, IconSource, IconStyle, Label, LabelTone, Row, SurfaceStyle,
    TextStyle, Width,
};

/// Full-width status banner with semantic icon, tone badge, message, optional action, and dismiss button.
pub struct Banner {
    scope: &'static str,
    message: String,
    tone: CalloutTone,
    icon: Option<IconSource>,
    show_icon: bool,
    action: Option<Button>,
    dismiss_label: Option<String>,
    surface: Option<SurfaceStyle>,
    card_style: Option<CardStyle>,
    glass: Option<crate::LiquidGlass>,
    blur: Option<crate::BackdropBlur>,
}

impl Banner {
    pub fn new(scope: &'static str, message: impl Into<String>) -> Self {
        Self {
            scope,
            message: message.into(),
            tone: CalloutTone::Info,
            icon: None,
            show_icon: true,
            action: None,
            dismiss_label: Some("Dismiss".to_owned()),
            surface: None,
            card_style: None,
            glass: None,
            blur: None,
        }
    }

    pub fn tone(mut self, tone: CalloutTone) -> Self {
        self.tone = tone;
        self
    }

    /// Override the leading semantic icon (`IconKind`, `VectorIcon`, or `RgbaImage`).
    pub fn icon(mut self, source: impl Into<IconSource>) -> Self {
        self.icon = Some(source.into());
        self.show_icon = true;
        self
    }

    /// Hide the leading semantic icon.
    pub fn no_icon(mut self) -> Self {
        self.show_icon = false;
        self
    }

    pub fn action(mut self, button: Button) -> Self {
        self.action = Some(button);
        self
    }

    pub fn dismiss_label(mut self, label: impl Into<String>) -> Self {
        self.dismiss_label = Some(label.into());
        self
    }

    pub fn non_dismissible(mut self) -> Self {
        self.dismiss_label = None;
        self
    }

    pub fn surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = Some(surface);
        self
    }

    pub fn card_style(mut self, style: CardStyle) -> Self {
        self.card_style = Some(style);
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
        let mut row = Row::new("banner_row").align(Align::Center).spacing(0, 8);
        if self.show_icon {
            let icon_src = self.icon.unwrap_or_else(|| {
                IconSource::BuiltinStyled(
                    self.tone.default_icon(),
                    IconStyle::new().size(16).color(self.tone.icon_color()),
                )
            });
            row = row
                .icon(Icon::from_source("tone_icon", "", icon_src))
                .width(Width::Fixed(18));
        }
        row = row
            .badge(Badge::new("tone", self.tone.default_tag()).variant(self.tone.badge_variant()))
            .width(Width::Content)
            .label(Label::themed("message", self.message.clone()).wrap());
        if let Some(btn) = self.action {
            row = row.button(btn).width(Width::Content);
        }
        if let Some(dismiss) = self.dismiss_label {
            row = row
                .button(
                    Button::themed("dismiss", dismiss)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact),
                )
                .width(Width::Content);
        }
        let mut card = Card::new(
            self.message,
            Column::nested(self.scope)
                .keyed(scope_item(self.scope))
                .spacing(12, 0)
                .row(row),
        );
        if let Some(st) = self.card_style {
            card = card.style(st);
        }
        if let Some(glass) = self.glass {
            card = card.liquid_glass(glass);
        } else if let Some(blur) = self.blur {
            card = card.backdrop(blur);
        }
        if let Some(sf) = self.surface {
            card = card.surface(sf);
        }
        card
    }
}

/// Section header pairing title, optional subtitle, and optional trailing action button.
pub struct SectionHeader {
    scope: &'static str,
    title: String,
    subtitle: Option<String>,
    action: Option<Button>,
    title_style: Option<TextStyle>,
}

impl SectionHeader {
    pub fn new(scope: &'static str, title: impl Into<String>) -> Self {
        Self {
            scope,
            title: title.into(),
            subtitle: None,
            action: None,
            title_style: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn action(mut self, button: Button) -> Self {
        self.action = Some(button);
        self
    }

    pub fn title_style(mut self, style: TextStyle) -> Self {
        self.title_style = Some(style);
        self
    }

    pub fn view(self) -> Row {
        let mut t = Label::themed("title", self.title).tone(LabelTone::Subheading);
        if let Some(s) = self.title_style {
            t = t.text_style(s);
        }
        let mut left = Column::nested("text").spacing(0, 2).label(t);
        if let Some(sub) = self.subtitle {
            left = left.label(Label::themed("subtitle", sub).tone(LabelTone::Muted));
        }
        let mut row = Row::new(self.scope)
            .keyed(scope_item(self.scope))
            .align(Align::Center)
            .spacing(0, 8)
            .column(left);
        if let Some(btn) = self.action {
            row = row.button(btn).width(Width::Content);
        }
        row
    }
}

/// Form field wrapper adding customizable label, helper description, and inline error text.
pub struct FieldGroup {
    scope: &'static str,
    label: String,
    description: Option<String>,
    error: Option<String>,
    error_color: Option<Color>,
}

impl FieldGroup {
    pub fn new(scope: &'static str, label: impl Into<String>) -> Self {
        Self {
            scope,
            label: label.into(),
            description: None,
            error: None,
            error_color: None,
        }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn error(mut self, text: impl Into<String>) -> Self {
        self.error = Some(text.into());
        self
    }

    pub fn error_color(mut self, color: Color) -> Self {
        self.error_color = Some(color);
        self
    }

    pub fn view(self, control: Column) -> Column {
        let mut col = Column::nested(self.scope)
            .spacing(0, 4)
            .label(Label::themed("field_label", self.label).tone(LabelTone::Caption));
        if let Some(desc) = self.description {
            col = col.label(
                Label::themed("description", desc)
                    .tone(LabelTone::Muted)
                    .wrap(),
            );
        }
        col = col.column(control);
        if let Some(err) = self.error {
            let mut l = Label::themed("error", err).tone(LabelTone::Caption);
            if let Some(c) = self.error_color {
                l = l.color(c);
            }
            col = col.label(l);
        }
        col
    }
}

/// Aligned key-value display row with customizable key and value typography.
pub struct KeyValue {
    scope: &'static str,
    key_text: String,
    value_text: String,
    key_style: Option<TextStyle>,
    value_style: Option<TextStyle>,
    gap: i32,
}

impl KeyValue {
    pub fn new(
        scope: &'static str,
        key_text: impl Into<String>,
        value_text: impl Into<String>,
    ) -> Self {
        Self {
            scope,
            key_text: key_text.into(),
            value_text: value_text.into(),
            key_style: None,
            value_style: None,
            gap: 12,
        }
    }

    pub fn key_style(mut self, style: TextStyle) -> Self {
        self.key_style = Some(style);
        self
    }

    pub fn value_style(mut self, style: TextStyle) -> Self {
        self.value_style = Some(style);
        self
    }

    pub fn gap(mut self, gap: i32) -> Self {
        self.gap = gap.max(0);
        self
    }

    pub fn view(self) -> Row {
        let mut k = Label::themed("key", self.key_text).tone(LabelTone::Muted);
        if let Some(s) = self.key_style {
            k = k.text_style(s);
        }
        let mut v = Label::themed("value", self.value_text).tone(LabelTone::Body);
        if let Some(s) = self.value_style {
            v = v.text_style(s);
        }
        Row::new(self.scope)
            .align(Align::Center)
            .spacing(0, self.gap)
            .label(k)
            .label(v)
    }
}

/// Interactive confirmation stage owned by the application for [`ConfirmButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConfirmStage {
    #[default]
    Idle,
    Confirming,
    Confirmed,
}

/// Safe two-step confirmation button with customizable labels, icons, variants, per-stage styles,
/// typography, icon motion, and optional draining countdown bar while awaiting confirmation.
pub struct ConfirmButton {
    scope: &'static str,
    stage: ConfirmStage,
    idle_label: String,
    confirm_label: String,
    confirmed_label: String,
    idle_icon: Option<IconSource>,
    confirm_icon: Option<IconSource>,
    confirmed_icon: Option<IconSource>,
    progress: Option<f32>,
    progress_fill: Option<Color>,
    progress_track: Option<Color>,
    progress_height: u16,
    idle_variant: ButtonVariant,
    confirm_variant: ButtonVariant,
    confirmed_variant: ButtonVariant,
    size: ButtonSize,
    style: Option<ButtonStyle>,
    confirm_style: Option<ButtonStyle>,
    confirmed_style: Option<ButtonStyle>,
    text_style: Option<TextStyle>,
    icon_motion: IconMotion,
    gap: i32,
    disabled: bool,
}

impl ConfirmButton {
    pub fn new(scope: &'static str, idle_label: impl Into<String>, stage: ConfirmStage) -> Self {
        Self {
            scope,
            stage,
            idle_label: idle_label.into(),
            confirm_label: "Click again to confirm".to_owned(),
            confirmed_label: "Confirmed".to_owned(),
            idle_icon: Some(IconSource::Builtin(IconKind::Trash)),
            confirm_icon: Some(IconSource::Builtin(IconKind::AlertTriangle)),
            confirmed_icon: Some(IconSource::Builtin(IconKind::Check)),
            progress: None,
            progress_fill: None,
            progress_track: None,
            progress_height: 3,
            idle_variant: ButtonVariant::Outline,
            confirm_variant: ButtonVariant::Destructive,
            confirmed_variant: ButtonVariant::Secondary,
            size: ButtonSize::Medium,
            style: None,
            confirm_style: None,
            confirmed_style: None,
            text_style: None,
            icon_motion: IconMotion::None,
            gap: 2,
            disabled: false,
        }
    }

    pub fn confirm_label(mut self, label: impl Into<String>) -> Self {
        self.confirm_label = label.into();
        self
    }

    pub fn confirmed_label(mut self, label: impl Into<String>) -> Self {
        self.confirmed_label = label.into();
        self
    }

    pub fn labels(
        mut self,
        idle: impl Into<String>,
        confirm: impl Into<String>,
        confirmed: impl Into<String>,
    ) -> Self {
        self.idle_label = idle.into();
        self.confirm_label = confirm.into();
        self.confirmed_label = confirmed.into();
        self
    }

    pub fn icons(
        mut self,
        idle: impl Into<IconSource>,
        confirm: impl Into<IconSource>,
        confirmed: impl Into<IconSource>,
    ) -> Self {
        self.idle_icon = Some(idle.into());
        self.confirm_icon = Some(confirm.into());
        self.confirmed_icon = Some(confirmed.into());
        self
    }

    pub fn no_icon(mut self) -> Self {
        self.idle_icon = None;
        self.confirm_icon = None;
        self.confirmed_icon = None;
        self
    }

    /// Set remaining countdown fraction (`0.0..=1.0`) shown as a slim bar under the button during [`ConfirmStage::Confirming`].
    pub fn progress(mut self, fraction: f32) -> Self {
        self.progress = Some(if fraction.is_finite() {
            fraction.clamp(0.0, 1.0)
        } else {
            0.0
        });
        self
    }

    pub fn progress_colors(mut self, fill: Color, track: Color) -> Self {
        self.progress_fill = Some(fill);
        self.progress_track = Some(track);
        self
    }

    /// Set the countdown bar thickness in logical pixels (`2..=12`, default `3`).
    pub fn progress_height(mut self, height: u16) -> Self {
        self.progress_height = height.clamp(2, 12);
        self
    }

    pub fn variant(mut self, idle: ButtonVariant) -> Self {
        self.idle_variant = idle;
        self
    }

    pub fn variants(
        mut self,
        idle: ButtonVariant,
        confirm: ButtonVariant,
        confirmed: ButtonVariant,
    ) -> Self {
        self.idle_variant = idle;
        self.confirm_variant = confirm;
        self.confirmed_variant = confirmed;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn confirm_style(mut self, style: ButtonStyle) -> Self {
        self.confirm_style = Some(style);
        self
    }

    pub fn confirmed_style(mut self, style: ButtonStyle) -> Self {
        self.confirmed_style = Some(style);
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = Some(style);
        self
    }

    pub fn icon_motion(mut self, motion: IconMotion) -> Self {
        self.icon_motion = motion;
        self
    }

    pub fn gap(mut self, pixels: i32) -> Self {
        self.gap = pixels.max(0);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn view(self) -> Column {
        let (text, variant, icon, stage_style) = match self.stage {
            ConfirmStage::Idle => (
                self.idle_label,
                self.idle_variant,
                self.idle_icon,
                self.style,
            ),
            ConfirmStage::Confirming => (
                self.confirm_label,
                self.confirm_variant,
                self.confirm_icon,
                self.confirm_style.or(self.style),
            ),
            ConfirmStage::Confirmed => (
                self.confirmed_label,
                self.confirmed_variant,
                self.confirmed_icon,
                self.confirmed_style.or(self.style),
            ),
        };
        let mut btn = Button::themed("confirm", text)
            .variant(variant)
            .size(self.size)
            .disabled(self.disabled);
        if let Some(src) = icon {
            btn = btn.icon_source(src);
        }
        if let Some(st) = stage_style {
            btn = btn.style(st);
        }
        if let Some(ts) = self.text_style {
            btn = btn.text_style(ts);
        }
        if self.icon_motion != IconMotion::None {
            btn = btn.icon_motion(self.icon_motion);
        }
        let mut col = Column::nested(self.scope)
            .align(Align::Stretch)
            .spacing(0, self.gap)
            .button(btn);
        if self.stage == ConfirmStage::Confirming
            && let Some(frac) = self.progress
        {
            #[cfg_attr(not(feature = "text"), allow(unused_variables))]
            let (fill_opt, track_opt, progress_r) = (
                self.progress_fill,
                self.progress_track,
                (self.progress_height / 2).clamp(1, 6) as u8,
            );
            let bar = Custom::graphic(
                "countdown",
                format!("{}%", (frac * 100.0).round() as u8),
                96,
                self.progress_height,
            );
            #[cfg(feature = "text")]
            let bar = {
                use crate::core::RectExt;
                bar.paint(move |ctx| {
                    let b = ctx.bounds;
                    let w = b.right().saturating_sub(b.left());
                    let h = b.bottom().saturating_sub(b.top()).max(2);
                    let track_col = track_opt.unwrap_or(ctx.theme.colors.border_subtle);
                    let fill_col = fill_opt.unwrap_or(ctx.theme.colors.foreground);
                    ctx.scene.rounded_rect(b, ctx.clip, progress_r, track_col);
                    let fw = (w as f32 * frac).round() as i32;
                    if fw > 0 {
                        ctx.scene.rounded_rect(
                            Rect::new(b.left(), b.top(), fw.min(w), h),
                            ctx.clip,
                            progress_r,
                            fill_col,
                        );
                    }
                    Ok(())
                })
            };
            col = col.custom(bar);
        }
        col
    }
}
