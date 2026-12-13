//! Paint choice controls with existing rounded fills and clipping.
use crate::core::{Interaction, RectExt, interaction_fill};
use crate::{Color, Rect, Scene, Theme};

pub(super) struct ChoicePaint {
    pub bounds: Rect,
    pub clip: Rect,
    pub theme: Theme,
    pub state: Interaction,
    pub disabled: bool,
}

impl ChoicePaint {
    fn mark(&self, width: i32, height: i32) -> Rect {
        let row_height = self.bounds.bottom().saturating_sub(self.bounds.top());
        Rect::new(
            self.bounds.left().saturating_add(3),
            self.bounds.top().saturating_add((row_height - height) / 2),
            width,
            height,
        )
    }

    fn label(&self, mark: Rect, height: i32) -> Rect {
        let left = mark
            .right()
            .saturating_add(i32::from(self.theme.spacing.gap));
        let y = self
            .bounds
            .top()
            .saturating_add((self.bounds.bottom().saturating_sub(self.bounds.top()) - height) / 2);
        Rect::new(left, y, self.bounds.right().saturating_sub(left), height)
    }

    fn focus(&self, scene: &mut Scene, mark: Rect, radius: u8) {
        if self.state.focused {
            scene.rounded_rect(
                mark.inset(-3),
                self.clip,
                radius + 3,
                self.theme.colors.focus,
            );
            scene.rounded_rect(
                mark.inset(-1),
                self.clip,
                radius + 1,
                self.theme.colors.background,
            );
        }
    }

    pub(super) fn radio(
        self,
        scene: &mut Scene,
        height: i32,
        selected: bool,
        accent: Option<Color>,
    ) -> Rect {
        let mark = self.mark(18, 18);
        let colors = self.theme.colors;
        self.focus(scene, mark, 9);
        let ink = if self.disabled {
            colors.muted
        } else {
            accent.unwrap_or(colors.primary)
        };
        let border = if selected {
            ink
        } else if self.disabled {
            colors.border
        } else {
            colors.muted
        };
        let fill = if self.disabled {
            colors.secondary
        } else {
            interaction_fill(colors.background, ink, self.state)
        };
        scene.rounded_rect(mark, self.clip, 9, border);
        scene.rounded_rect(mark.inset(1), self.clip, 8, fill);
        if selected {
            scene.rounded_rect(mark.inset(4), self.clip, 5, ink);
        }
        self.label(mark, height)
    }

    pub(super) fn switch(
        self,
        scene: &mut Scene,
        height: i32,
        on: bool,
        accent: Option<(Color, Color)>,
    ) -> Rect {
        let mark = self.mark(34, 20);
        let colors = self.theme.colors;
        self.focus(scene, mark, 10);
        let (track, thumb) = if self.disabled {
            if on {
                (colors.muted, colors.background)
            } else {
                (colors.border, colors.secondary)
            }
        } else if on {
            accent.unwrap_or((colors.primary, colors.on_primary))
        } else {
            (colors.border, colors.background)
        };
        let track = interaction_fill(track, thumb, self.state);
        let x = if on {
            mark.right().saturating_sub(17)
        } else {
            mark.left().saturating_add(3)
        };
        let knob = Rect::new(x, mark.top().saturating_add(3), 14, 14);
        scene.rounded_rect(mark, self.clip, 10, track);
        scene.rounded_rect(knob, self.clip, 7, thumb);
        self.label(mark, height)
    }
}
