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
        progress: f32,
        accent: Option<Color>,
    ) -> Rect {
        let mark = self.mark(18, 18);
        let colors = self.theme.colors;
        let t = progress.clamp(0.0, 1.0);
        let selected = t > 0.02;
        self.focus(scene, mark, 9);
        let ink = if self.disabled {
            colors.muted
        } else {
            accent.unwrap_or(colors.accent)
        };
        let rest_border = if self.disabled {
            colors.border_subtle
        } else if self.state.hovered {
            colors.border.mix(colors.foreground, 72)
        } else {
            colors.border
        };
        let border = rest_border.mix(ink, (t * 255.0).round() as u8);
        let fill = if self.disabled {
            colors.secondary
        } else {
            interaction_fill(colors.surface, ink, self.state)
        };
        scene.rounded_rect(mark, self.clip, 9, border);
        scene.rounded_rect(mark.inset(1), self.clip, 8, fill);
        if selected {
            // Smooth spring scale-in for the centered inner dot (inset 8 -> 5 as t: 0 -> 1).
            let inset = (8.0 - 3.0 * t).round().clamp(5.0, 8.0) as i32;
            let dot = mark.inset(inset);
            let r = ((18 - 2 * inset) / 2).max(1) as u8;
            let alpha = (t * 255.0).round() as u8;
            scene.rounded_rect(dot, self.clip, r, ink.opacity(alpha));
        }
        self.label(mark, height)
    }

    pub(super) fn switch(
        self,
        scene: &mut Scene,
        height: i32,
        progress: f32,
        stretch: f32,
        accent: Option<(Color, Color)>,
    ) -> Rect {
        let mark = self.mark(34, 20);
        let colors = self.theme.colors;
        self.focus(scene, mark, 10);
        let t = progress.clamp(0.0, 1.0);
        let mix_u8 = (t * 255.0).round() as u8;
        let light_knob = if colors.surface.luminance() > 0.4 {
            colors.surface
        } else {
            colors.foreground
        };
        let (off_outline, off_track, off_thumb, on_track, on_thumb) = if self.disabled {
            (
                Some(colors.border_subtle),
                colors.secondary,
                colors.muted,
                colors.muted,
                colors.surface,
            )
        } else {
            let (fill, knob) = accent.unwrap_or((colors.accent, colors.on_accent));
            (
                Some(if self.state.hovered {
                    colors.border.mix(colors.foreground, 72)
                } else {
                    colors.border
                }),
                colors.secondary,
                light_knob,
                fill,
                knob,
            )
        };
        let track = interaction_fill(
            off_track.mix(on_track, mix_u8),
            off_thumb.mix(on_thumb, mix_u8),
            self.state,
        );
        let thumb = off_thumb.mix(on_thumb, mix_u8);
        let extra = (4.0 * stretch.clamp(0.0, 1.2)).round() as i32;
        let knob_w = 14 + extra;
        let x0 = mark.left().saturating_add(3) as f32;
        let x1 = mark.right().saturating_sub(3 + knob_w) as f32;
        let x = (x0 + (x1 - x0) * t).round() as i32;
        let knob = Rect::new(x, mark.top().saturating_add(3), knob_w, 14);
        if t < 0.5
            && let Some(outline) = off_outline
        {
            scene.rounded_rect(
                mark,
                self.clip,
                10,
                outline.mix(track, mix_u8.saturating_mul(2)),
            );
            scene.rounded_rect(mark.inset(1), self.clip, 9, track);
        } else {
            scene.rounded_rect(mark, self.clip, 10, track);
        }
        scene.rounded_rect(knob, self.clip, 7, thumb);
        self.label(mark, height)
    }
}
