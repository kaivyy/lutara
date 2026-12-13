//! One application model shared by the live demo and scripted captures.
use super::landscape::landscape;
use lutara::*;
use std::io;

pub struct Studio {
    pub bounds: Rect,
    pub text: TextEngine,
    art: RgbaImage,
    thumb: RgbaImage,
    page: &'static str,
    dark: bool,
    reduced: bool,
    playing: bool,
    section: Option<&'static str>,
    title: String,
    amount: i32,
    notice: bool,
    show_info: bool,
    offset: i32,
    selected: u64,
    preset: u64,
}

impl Studio {
    pub fn new(bounds: Rect) -> io::Result<Self> {
        Ok(Self {
            bounds,
            text: TextEngine::new(
                include_bytes!(
                    "../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
                ),
                "IBM Plex Sans",
            )?,
            art: landscape(400, 176)?,
            thumb: landscape(40, 40)?,
            page: "library",
            dark: false,
            reduced: false,
            playing: true,
            section: Some("details"),
            title: "Evening at the lake".into(),
            amount: 65,
            notice: false,
            show_info: true,
            offset: 0,
            selected: 0,
            preset: 1,
        })
    }

    fn theme(&self) -> Theme {
        let mut theme = if self.dark {
            Theme::dark().accent(Color::rgb(130, 222, 201), Color::rgb(9, 40, 35))
        } else {
            Theme::light().accent(Color::rgb(0, 100, 88), Color::rgb(255, 255, 255))
        };
        theme.spacing.button_x = 11;
        theme.spacing.button_y = 7;
        theme.typography.heading = 29;
        theme
    }

    fn wide(&self) -> bool {
        self.bounds.edges()[2] >= 840
    }
    fn content(&self) -> Column {
        let theme = self.theme();
        let col = Column::nested("workspace").spacing(0, 14);
        match self.page {
            "library" => {
                let preview = Column::nested("preview")
                    .spacing(0, 10)
                    .image(Image::new(
                        "sunset",
                        "Lake and mountains at sunset",
                        self.art.clone(),
                    ))
                    .row(
                        Row::new("metadata")
                            .align(Align::Center)
                            .icon(Icon::new("folder", "Landscapes", IconKind::Folder))
                            .badge(Badge::new("type", "RGBA").width(66))
                            .width(Width::Content),
                    )
                    .collapsible(
                        Button::themed("info", "Image details"),
                        self.show_info,
                        || {
                            Column::nested("info-body")
                                .spacing(0, 6)
                                .label(
                                    Label::themed("dimensions", "400 × 176 pixels")
                                        .tone(LabelTone::Muted),
                                )
                                .label(
                                    Label::themed(
                                        "caption",
                                        "Illustration from the Lutara gallery",
                                    )
                                    .tone(LabelTone::Caption),
                                )
                        },
                    );
                let records = List::new(
                    "records",
                    "Sample library",
                    if self.wide() { 320 } else { 120 },
                    1_000_000,
                    40,
                    self.offset,
                )
                .selected(Some(self.selected))
                .items(|i| {
                    Column::nested("record")
                        .keyed(i as u64)
                        .spacing(7, 0)
                        .label(Label::themed("name", format!("Study {:04}", i + 1)))
                });
                let col = col
                    .label(Label::themed("title", &self.title).tone(LabelTone::Heading))
                    .label(
                        Label::themed("description", "Image preview and virtual list")
                            .tone(LabelTone::Muted),
                    );
                if self.wide() {
                    col.row(
                        Row::new("browse")
                            .spacing(0, 24)
                            .column(preview)
                            .width(Width::Fixed(400))
                            .column(
                                Column::nested("list")
                                    .label(Label::themed("list-title", "Sample records"))
                                    .scroll_area(records),
                            ),
                    )
                } else {
                    col.column(preview).scroll_area(records)
                }
            }
            "settings" => {
                let preset = self.preset;
                let panel = Accordion::new("options", "Settings", self.section)
                    .section(Button::themed("details", "Artwork"), || {
                        Column::nested("fields")
                            .spacing(6, 12)
                            .text_input(TextInput::new("title", "Image title", &self.title))
                            .slider(Slider::new(
                                "amount",
                                "Progress preview",
                                self.amount,
                                0..=100,
                                5,
                            ))
                            .progress_bar(ProgressBar::new("progress", "Preview", self.amount))
                    })
                    .section(Button::themed("appearance", "Appearance"), || {
                        Column::nested("appearance-fields")
                            .spacing(6, 10)
                            .switch(Switch::new("dark", "Dark theme", self.dark))
                            .checkbox(Checkbox::new("reduced", "Reduce motion", self.reduced))
                    })
                    .build();
                let col = col
                    .label(Label::themed("heading", "Preferences").tone(LabelTone::Heading))
                    .column(panel)
                    .row(
                        Row::toolbar("controls", "Actions")
                            .overlay(
                                Overlay::dialog("preferences", "View options", "Preview settings")
                                    .content(move || {
                                        Column::nested("dialog-content").spacing(8, 8).overlay(
                                            Overlay::select("preset", "Density", Some(preset))
                                                .option(MenuItem::new(1, "Comfortable"))
                                                .option(MenuItem::new(2, "Compact")),
                                        )
                                    })
                                    .option(MenuItem::new(3, "Done")),
                            )
                            .width(Width::Content)
                            .button(Button::themed("reset", "Reset defaults"))
                            .width(Width::Content),
                    );
                if self.notice {
                    col.row(Row::toast(
                        "notice",
                        "Defaults restored",
                        Button::themed("dismiss", "Dismiss"),
                    ))
                } else {
                    col
                }
            }
            "motion" => {
                let sample = |scope, name, gradient| {
                    Card::new(
                        name,
                        Column::nested(scope)
                            .margin(12)
                            .spacing(18, 8)
                            .height(102)
                            .label(Label::new(
                                "kind",
                                name,
                                TextStyle::new(18, Color::rgb(255, 255, 255)),
                            )),
                    )
                    .gradient(gradient)
                    .elevation(12)
                };
                let a = Color::rgb(0, 97, 88);
                let b = Color::rgb(25, 44, 75);
                col.label(Label::themed("heading", "Color and motion").tone(LabelTone::Heading))
                    .label(
                        Label::themed("intro", "Two fills with the same colors and elevation.")
                            .tone(LabelTone::Muted)
                            .wrap(),
                    )
                    .row(
                        Row::new("fills")
                            .spacing(0, 0)
                            .card(sample("linear", "Linear", Gradient::Horizontal(a, b)))
                            .card(sample("radial", "Radial", Gradient::Radial(a, b))),
                    )
                    .separator(Separator::new("rule"))
                    .spinner(
                        Spinner::new(
                            "spinner",
                            if self.reduced {
                                "Static preview"
                            } else if self.playing {
                                "Spinning"
                            } else {
                                "Paused"
                            },
                        )
                        .active(self.playing),
                    )
                    .switch(Switch::new("reduced", "Reduce motion", self.reduced))
                    .button(
                        Button::themed(
                            "play",
                            if self.playing {
                                "Pause spinner"
                            } else {
                                "Start spinner"
                            },
                        )
                        .disabled(self.reduced),
                    )
                    .label(
                        Label::new(
                            "note",
                            "Reduced motion also turns off button fades.",
                            TextStyle::new(14, theme.colors.muted),
                        )
                        .wrap(),
                    )
            }
            _ => unreachable!(),
        }
    }

    pub fn commit(&mut self, ui: &mut Ui) {
        let theme = self.theme();
        let items = [
            Button::themed("library", "Library"),
            Button::themed("settings", "Settings"),
            Button::themed("motion", "Effects"),
        ];
        let top = Row::toolbar("top", "Gallery toolbar")
            .spacing(0, 10)
            .icon(Icon::new("brand", "Lutara", IconKind::Grid))
            .width(Width::flex(78))
            .row(Row::menu_bar(
                "menu",
                "View menu",
                [Overlay::dropdown("view", "View")
                    .option(MenuItem::new(1, "Library"))
                    .option(MenuItem::new(2, "Settings"))
                    .option(MenuItem::new(3, "Effects"))],
            ))
            .width(Width::Content)
            .button(
                Button::themed(
                    "theme",
                    if self.dark {
                        "Light theme"
                    } else {
                        "Dark theme"
                    },
                )
                .variant(ButtonVariant::Outline),
            )
            .width(Width::Content);
        let mut root = Column::shell("studio", "Lutara gallery", self.bounds)
            .theme(theme)
            .spacing(
                if self.wide() { 24 } else { 14 },
                if self.preset == 1 { 14 } else { 8 },
            )
            .row(top)
            .separator(Separator::new("top-rule"));
        let content = self.content();
        root = if self.wide() {
            let side = Column::nested("side")
                .spacing(0, 18)
                .label(Label::themed("title", "Component gallery").tone(LabelTone::Muted))
                .column(Column::sidebar("navigation", "Sections", self.page, items))
                .separator(Separator::new("line"))
                .row(
                    Row::new("asset")
                        .align(Align::Center)
                        .image(Image::new(
                            "thumbnail",
                            "Lake thumbnail",
                            self.thumb.clone(),
                        ))
                        .width(Width::Fixed(40))
                        .label(Label::themed("source", "Lake study").tone(LabelTone::Muted)),
                );
            let main = if self.page == "library" {
                content
            } else {
                Column::nested("page")
                    .spacing(0, 12)
                    .row(Row::breadcrumb(
                        "path",
                        "Location",
                        [Button::themed("home", "Library")],
                        Label::themed(
                            "current",
                            if self.page == "settings" {
                                "/ Settings"
                            } else {
                                "/ Effects"
                            },
                        )
                        .tone(LabelTone::Muted),
                    ))
                    .column(content)
            };
            root.row(
                Row::new("body")
                    .spacing(0, 28)
                    .flex_height(0, 2000)
                    .column(side)
                    .width(Width::Fixed(164))
                    .column(main),
            )
        } else {
            root.row(Row::tabs("navigation", "Sections", self.page, items))
                .column(content.flex_height(0, 2000))
        };
        root = root.separator(Separator::new("footer-rule")).row(
            Row::status_bar("footer", "Gallery status")
                .label(
                    Label::themed("selection", format!("Study {:04}", self.selected + 1))
                        .tone(LabelTone::Caption),
                )
                .label(
                    Label::themed(
                        "motion",
                        if self.reduced {
                            "Reduced motion"
                        } else {
                            "Standard motion"
                        },
                    )
                    .tone(LabelTone::Caption),
                )
                .width(Width::Content),
        );
        ui.set_reduced_motion(self.reduced);
        ui.set_transitions(true);
        ui.set_measured_view(root, &mut self.text);
    }

    pub fn activate(&mut self, id: ElementId, ui: &mut Ui) {
        match id.key() {
            "view" => {
                self.page = match ui.menu_change(id).unwrap().key {
                    1 => "library",
                    2 => "settings",
                    _ => "motion",
                }
            }
            "theme" | "dark" => self.dark = !self.dark,
            "home" => self.page = "library",
            "library" | "settings" | "motion" => {
                if self.page == id.key() {
                    return;
                }
                self.page = id.key()
            }
            "reduced" => self.reduced = !self.reduced,
            "play" => self.playing = !self.playing,
            "title" => self.title = ui.take_text_change(id).unwrap().value,
            "amount" => self.amount = ui.slider_change(id).unwrap(),
            "details" | "appearance" => {
                self.section = (self.section != Some(id.key())).then_some(id.key())
            }
            "info" => self.show_info = !self.show_info,
            "reset" => {
                self.title = "Evening at the lake".into();
                self.amount = 65;
                self.reduced = false;
                self.dark = false;
                self.preset = 1;
                self.notice = true
            }
            "dismiss" => self.notice = false,
            "preset" => self.preset = ui.menu_change(id).unwrap().key,
            "records" => {
                if let Some(offset) = ui.scroll_change(id) {
                    self.offset = offset
                } else {
                    return;
                }
            }
            "record" => self.selected = id.item().unwrap(),
            _ => return,
        }
        self.commit(ui);
    }
    pub fn scene(&mut self, ui: &Ui) -> io::Result<Scene> {
        let mut scene = Scene::default();
        scene.rect(self.bounds, self.bounds, self.theme().colors.background);
        self.text.append_ui(&mut scene, ui)?;
        Ok(scene)
    }
}
