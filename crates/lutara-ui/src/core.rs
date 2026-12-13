//! Internal bridges between `lutara_core` and `lutara_ui`.
#[cfg(feature = "text")]
use std::sync::Arc;

pub(crate) use lutara_core::internal::*;

pub(crate) trait RectExt {
    fn left(self) -> i32;
    fn top(self) -> i32;
    fn right(self) -> i32;
    fn bottom(self) -> i32;
    #[cfg(feature = "text")]
    fn with_left(self, value: i32) -> crate::Rect;
    fn with_top(self, value: i32) -> crate::Rect;
    fn with_right(self, value: i32) -> crate::Rect;
    fn set_left(&mut self, value: i32);
    fn set_top(&mut self, value: i32);
    fn set_right(&mut self, value: i32);
    fn set_bottom(&mut self, value: i32);
    fn inset(self, padding: i32) -> crate::Rect;
}

impl RectExt for crate::Rect {
    fn left(self) -> i32 {
        self.edges()[0]
    }
    fn top(self) -> i32 {
        self.edges()[1]
    }
    fn right(self) -> i32 {
        self.edges()[2]
    }
    fn bottom(self) -> i32 {
        self.edges()[3]
    }
    #[cfg(feature = "text")]
    fn with_left(self, value: i32) -> crate::Rect {
        let [_, top, right, bottom] = self.edges();
        rect_from_edges(value, top, right, bottom)
    }
    fn with_top(self, value: i32) -> crate::Rect {
        let [left, _, right, bottom] = self.edges();
        rect_from_edges(left, value, right, bottom)
    }
    fn with_right(self, value: i32) -> crate::Rect {
        let [left, top, _, bottom] = self.edges();
        rect_from_edges(left, top, value, bottom)
    }
    fn set_left(&mut self, value: i32) {
        let [_, top, right, bottom] = self.edges();
        *self = rect_from_edges(value, top, right, bottom);
    }
    fn set_top(&mut self, value: i32) {
        let [left, _, right, bottom] = self.edges();
        *self = rect_from_edges(left, value, right, bottom);
    }
    fn set_right(&mut self, value: i32) {
        let [left, top, _, bottom] = self.edges();
        *self = rect_from_edges(left, top, value, bottom);
    }
    fn set_bottom(&mut self, value: i32) {
        let [left, top, right, _] = self.edges();
        *self = rect_from_edges(left, top, right, value);
    }
    fn inset(self, padding: i32) -> crate::Rect {
        rect_inset(self, padding)
    }
}

pub(crate) trait TextStyleExt {
    fn line_height(self) -> i32;
}

impl TextStyleExt for crate::TextStyle {
    fn line_height(self) -> i32 {
        text_line_height(self)
    }
}

pub(crate) trait ButtonStyleExt {
    fn resolve(
        self,
        theme: crate::Theme,
        variant: crate::ButtonVariant,
        disabled: bool,
        state: Interaction,
    ) -> ButtonPaint;
}

impl ButtonStyleExt for crate::ButtonStyle {
    fn resolve(
        self,
        theme: crate::Theme,
        variant: crate::ButtonVariant,
        disabled: bool,
        state: Interaction,
    ) -> ButtonPaint {
        resolve_button(self, theme, variant, disabled, state)
    }
}

#[cfg(feature = "text")]
pub(crate) trait SceneExt {
    fn mask(
        &mut self,
        bounds: crate::Rect,
        clip: crate::Rect,
        color: crate::Color,
        coverage: Arc<[u8]>,
    );
    fn scaled_mask(
        &mut self,
        bounds: crate::Rect,
        clip: crate::Rect,
        scale: f32,
        color: crate::Color,
        coverage: Arc<[u8]>,
    );
}

#[cfg(feature = "text")]
impl SceneExt for crate::Scene {
    fn mask(
        &mut self,
        bounds: crate::Rect,
        clip: crate::Rect,
        color: crate::Color,
        coverage: Arc<[u8]>,
    ) {
        scene_mask(self, bounds, clip, color, coverage);
    }

    fn scaled_mask(
        &mut self,
        bounds: crate::Rect,
        clip: crate::Rect,
        scale: f32,
        color: crate::Color,
        coverage: Arc<[u8]>,
    ) {
        scene_scaled_mask(self, bounds, clip, scale, color, coverage);
    }
}
