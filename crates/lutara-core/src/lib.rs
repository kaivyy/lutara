//! Backend-independent shared geometry, styling, surface effects, images, and ordered 2D scene.
#![forbid(unsafe_code)]
#[cfg(feature = "viewport-3d")]
pub mod viewport;

mod accent;
pub use accent::{Accent, Electric, Glow, Light, Material, Mesh, Ripple};
mod chrome;
mod fx;
mod icon;
mod image;
pub mod interop;
mod lifecycle;
mod scene;
mod scrub;
pub mod shader;
mod style;

pub use chrome::{
    ChromeCapabilities, ControlsSide, CursorIcon, ResizeEdge, WindowAction, WindowChrome,
    WindowDecorations, WindowState,
};
pub use fx::{BackdropBlur, FlutedGlass, LiquidGlass, LiquidMotion, MultiGradient, Ramp};
pub use icon::{
    FillRule, IconMotion, IconProvider, IconRegistry, IconStyle, LineCap, MAX_SVG_PATH_BYTES,
    MAX_VECTOR_OPS, VectorIcon, VectorOp, VectorPaint,
};
pub use image::{Filter, ImageFit, RgbaImage};
pub use interop::{
    ColorSpace, ExternalSurface, InteropStatus, MAX_EXTERNAL_SURFACES, SurfaceCapabilities,
    SurfaceFormat,
};
pub use lifecycle::{
    ActivityKind, LifecycleAction, LifecyclePolicy, MemoryDomainSnapshot, ResourceLifecycle,
    RestTier, ShrinkAction, StagedShrink,
};
pub use scene::{
    Color, EffectDiagnostic, EffectLimit, EffectOutcome, Gradient, MAX_SPATIAL_GROUPS, Rect, Scene,
    SpatialGroup,
};
pub use scrub::parse_scrub_expression;
pub use shader::{
    CustomMaterial, MAX_CUSTOM_SHADERS_PER_SCENE, MAX_SHADER_SOURCE_BYTES,
    MAX_SHADER_UNIFORM_FLOATS, ShaderSpec, ShaderUniforms,
};
pub use style::{
    BadgeVariant, ButtonSize, ButtonStyle, ButtonVariant, CardStyle, CircularSliderStyle,
    Interaction, LabelTone, Palette, ScrollbarStyle, SliderStyle, Spacing, SpinnerVariant,
    SurfaceStyle, TabStyle, TextAlign, TextStyle, Theme, Typography, palette,
};

#[doc(hidden)]
pub mod internal {
    pub use crate::accent::{
        FLAG_COOL_COLOR, FLAG_MATERIAL_BORDER, FLAG_THIRD_COLOR, Field, Kind as FieldKind,
        emit as emit_accent, follows as follows_pointer, follows_nearby, reaches as accent_reaches,
        running as accent_running, valid as valid_accent,
    };
    pub use crate::fx::crop::Crop;
    pub use crate::fx::{BackdropOptics, FlutedOptics, Optics};
    pub use crate::scene::{Effect, Paint};
    pub use crate::style::{ButtonPaint, Interaction, interaction_fill};

    pub const fn rect_from_edges(left: i32, top: i32, right: i32, bottom: i32) -> crate::Rect {
        crate::Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn rect_inset(rect: crate::Rect, padding: i32) -> crate::Rect {
        rect.inset(padding)
    }

    pub fn image_pixels(image: &crate::RgbaImage) -> &[u8] {
        &image.data.pixels
    }

    pub fn image_content_id(image: &crate::RgbaImage) -> u64 {
        image.data.content_id
    }

    pub fn image_pixels_arc(
        image: &crate::RgbaImage,
    ) -> &std::sync::Arc<crate::image::ImageBuffer> {
        &image.data
    }

    pub fn text_line_height(style: crate::TextStyle) -> i32 {
        style.line_height()
    }

    pub fn backdrop_parts(blur: crate::BackdropBlur) -> (u8, crate::Color, u8, u8) {
        (blur.radius, blur.tint, blur.saturation, blur.contrast)
    }

    pub fn liquid_parts(glass: &crate::LiquidGlass) -> (crate::BackdropBlur, Optics) {
        (glass.frost, glass.optics)
    }

    pub fn gradient_stops(gradient: &crate::MultiGradient) -> &[(u8, crate::Color)] {
        gradient.stops()
    }

    pub fn gradient_kind(gradient: &crate::MultiGradient) -> crate::Ramp {
        gradient.kind()
    }

    pub fn gradient_sample(gradient: &crate::MultiGradient, t: f32) -> crate::Color {
        gradient.sample(t)
    }

    pub fn scene_paint(scene: &crate::Scene) -> &[Paint] {
        &scene.paint
    }

    pub fn scene_paint_mut(scene: &mut crate::Scene) -> &mut Vec<Paint> {
        &mut scene.paint
    }

    pub fn scene_motion(scene: &crate::Scene) -> &[(usize, usize, Option<u8>)] {
        &scene.motion
    }

    pub fn scene_spatial_groups(scene: &crate::Scene) -> &[crate::SpatialGroup] {
        scene.spatial_groups()
    }

    pub fn scene_paint_spatial_ids(scene: &crate::Scene) -> &[u8] {
        scene.paint_spatial_ids()
    }

    pub fn scene_paint_capacity_bytes(scene: &crate::Scene) -> usize {
        scene.paint.capacity() * std::mem::size_of::<Paint>()
    }

    pub fn scene_push_motion(
        scene: &mut crate::Scene,
        node_index: usize,
        paint_index: usize,
        dot: Option<u8>,
    ) {
        scene.motion.push((node_index, paint_index, dot));
    }

    pub fn scene_mask(
        scene: &mut crate::Scene,
        bounds: crate::Rect,
        clip: crate::Rect,
        color: crate::Color,
        coverage: std::sync::Arc<[u8]>,
    ) {
        scene.mask(bounds, clip, color, coverage);
    }

    pub fn scene_scaled_mask(
        scene: &mut crate::Scene,
        bounds: crate::Rect,
        clip: crate::Rect,
        scale: f32,
        color: crate::Color,
        coverage: std::sync::Arc<[u8]>,
    ) {
        scene.scaled_mask(bounds, clip, scale, color, coverage);
    }

    pub fn resolve_button(
        style: crate::ButtonStyle,
        theme: crate::Theme,
        variant: crate::ButtonVariant,
        disabled: bool,
        state: Interaction,
    ) -> ButtonPaint {
        style.resolve(theme, variant, disabled, state)
    }

    pub fn button_padding(size: crate::ButtonSize, spacing: crate::Spacing) -> (u8, u8) {
        size.padding(spacing)
    }

    pub fn resolve_badge(
        variant: crate::BadgeVariant,
        theme: crate::Theme,
    ) -> (crate::Color, crate::Color, Option<crate::Color>) {
        variant.resolve(theme)
    }
}
