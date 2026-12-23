use super::apply_card_surface;
use crate::components_ext::scope_item;
use crate::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardStyle, Color, Column,
    Custom, Icon, IconKind, IconSource, IconStyle, Justify, Label, LabelTone, ProgressBar,
    RgbaImage, Row, Spinner, SpinnerVariant, Stack, SurfaceStyle, TextAlign, TextStyle, Width,
    palette,
};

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
