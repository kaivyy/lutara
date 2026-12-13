//! Two local RGBA assets, prepared in steps to exercise the loading states.
use std::io;

use lutara::{
    Avatar, Badge, Card, Color, Column, Icon, IconKind, Image, Input, Key, KeyState, Label,
    LabelTone, LoadingIndicator, ProgressBar, Rect, RgbaImage, Role, Row, Scene, Separator,
    Skeleton, Switch, TextEngine, Theme, Ui,
};

use super::SCREEN;

use super::landscape::landscape;

#[derive(Default)]
struct Preview {
    art: Option<RgbaImage>,
    thumbnail: Option<RgbaImage>,
    dark: bool,
}

impl Preview {
    fn scene(&self, ui: &mut Ui, text: &mut TextEngine) -> io::Result<Scene> {
        let theme = if self.dark {
            Theme::dark().accent(Color::rgb(255, 185, 145), Color::rgb(53, 27, 19))
        } else {
            Theme::light().accent(Color::rgb(157, 63, 37), Color::rgb(255, 255, 255))
        };
        let mut content = Column::nested("preview")
            .spacing(26, 18)
            .row(
                Row::new("settings")
                    .icon(Icon::new(
                        "collection",
                        "Landscape studies",
                        IconKind::Folder,
                    ))
                    .switch(Switch::new("theme", "Dark theme", self.dark)),
            )
            .label(Label::themed("title", "Dawn over Java").tone(LabelTone::Heading));
        content = match &self.art {
            Some(art) => content.image(Image::new(
                "art",
                "Sunrise over mountain ridges and a lake",
                art.clone(),
            )),
            None => content.skeleton(Skeleton::new("art", 184)),
        };
        let mut owner = Avatar::new("album", "Lutara Gallery");
        if let Some(icon) = &self.thumbnail {
            owner = owner.image(icon.clone())?;
        }
        let count = u8::from(self.art.is_some()) + u8::from(self.thumbnail.is_some());
        let ready = count == 2;
        let status = if ready { "Ready" } else { "In progress" };
        let summary = Row::new("assets").avatar(owner).column(
            Column::nested("state")
                .spacing(7, 0)
                .badge(Badge::new("status", status).accent(ready)),
        );
        let content = content
            .row(summary)
            .separator(Separator::new("divider"))
            .progress_bar(ProgressBar::new(
                "progress",
                "Preview assets",
                i32::from(count) * 50,
            ));
        let content = if ready {
            content.icon(Icon::new("loaded", "400 × 184 pixels", IconKind::Grid))
        } else {
            content.loading_indicator(LoadingIndicator::new(
                "pending",
                if count == 0 {
                    "Preparing image"
                } else {
                    "Preparing thumbnail"
                },
            ))
        };
        ui.set_view(
            Column::new("gallery", Rect::new(38, 64, 452, 520))
                .theme(theme)
                .card(Card::new("Image preview", content)),
        );
        assert!(ui.take_redraw());
        assert_eq!(ui.semantics().find_map(|n| n.progress), Some(count * 50));
        let mut scene = Scene::default();
        scene.rect(SCREEN, SCREEN, theme.colors.secondary);
        text.append_ui(&mut scene, ui)?;
        assert_eq!(
            scene.image_bytes(),
            self.art
                .iter()
                .chain(&self.thumbnail)
                .map(RgbaImage::byte_len)
                .sum::<usize>()
        );
        assert!(!ui.needs_redraw());
        Ok(scene)
    }
}

pub(super) fn capture(
    text: &mut TextEngine,
    paint: &mut impl FnMut(&str, &Scene, bool) -> io::Result<()>,
) -> io::Result<()> {
    let mut ui = Ui::default();
    let mut app = Preview::default();
    paint("visual-empty", &app.scene(&mut ui, text)?, true)?;
    app.art = Some(landscape(400, 184)?);
    paint("visual-half", &app.scene(&mut ui, text)?, true)?;
    app.thumbnail = Some(landscape(40, 40)?);
    paint("visual-light", &app.scene(&mut ui, text)?, true)?;
    let [x, y, _, _] = ui
        .semantics()
        .find(|n| n.role == Role::Switch)
        .unwrap()
        .bounds
        .edges();
    ui.dispatch(Input::PointerDown {
        x: x + 12,
        y: y + 12,
    });
    let id = ui
        .dispatch(Input::PointerUp {
            x: x + 12,
            y: y + 12,
        })
        .unwrap();
    app.dark = ui.switch_change(id).unwrap();
    assert!(app.dark);
    let dark = app.scene(&mut ui, text)?;
    assert!(
        ui.semantics()
            .any(|n| n.id == id && n.focused && n.checked == Some(true))
    );
    paint("visual-dark", &dark, true)?;
    paint("visual-repeat", &dark, false)?;
    ui.dispatch(Input::PointerLeave);
    ui.dispatch(Input::Key(Key::Space, KeyState::Down));
    let id = ui.dispatch(Input::Key(Key::Space, KeyState::Up)).unwrap();
    app.dark = ui.switch_change(id).unwrap();
    assert!(!app.dark);
    paint("visual-focus", &app.scene(&mut ui, text)?, true)?;
    Ok(())
}
