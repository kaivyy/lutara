//! External rendering engine interop and color-space capability contracts.
//!
//! Keeps engine interop (image engines, video frames, external 2D/3D engines)
//! strictly backend-independent at the UI core boundary. GPU renderers may bind
//! compatible device textures directly (zero-copy only when verified on the same
//! device and format), while software or unsupported backends cleanly use the
//! caller-provided RGBA fallback or report [`InteropStatus::Unsupported`].
use crate::RgbaImage;

/// Maximum admitted external interop surfaces per scene.
pub const MAX_EXTERNAL_SURFACES: usize = 4;

/// Surface color space descriptor for capability-based color management.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorSpace {
    /// Standard sRGB display-encoded color space (qualified default on CPU & Linux Vulkan).
    #[default]
    Srgb,
    /// Scene-linear sRGB gamut (requires explicit linear/HDR conversion at presentation).
    LinearSrgb,
    /// Display-P3 wide gamut (capability-gated; falls back to sRGB unless supported).
    DisplayP3,
    /// Extended-range HDR scRGB (capability-gated; requires 16-bit float / HDR swapchain).
    HdrScRgb,
}

/// Logical pixel format expected across the external engine boundary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SurfaceFormat {
    #[default]
    Rgba8Unorm,
    Bgra8Unorm,
    Rgba16Float,
}

/// Explicit status reported by a backend when resolving an external surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteropStatus {
    /// Native GPU texture registered on the shared device and composited directly.
    ZeroCopyGpu,
    /// Rendered via the caller-supplied RGBA8 fallback buffer.
    CpuFallback,
    /// Backend or format unsupported; placeholder tint rendered without panic.
    Unsupported,
}

/// Backend capability contract queried by applications before requesting wide-gamut,
/// HDR, or zero-copy external texture composition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurfaceCapabilities {
    pub max_texture_dim: u32,
    pub supports_external_gpu_texture: bool,
    pub supports_linear_blending: bool,
    pub supports_wide_gamut: bool,
    pub supports_hdr: bool,
    pub native_color_space: ColorSpace,
}

impl SurfaceCapabilities {
    /// Capabilities of Lutara's qualified software CPU renderer (`CpuSurface`).
    pub const fn cpu_software() -> Self {
        Self {
            max_texture_dim: 2048,
            supports_external_gpu_texture: false,
            supports_linear_blending: false,
            supports_wide_gamut: false,
            supports_hdr: false,
            native_color_space: ColorSpace::Srgb,
        }
    }

    /// Capabilities of Lutara's qualified 8-bit UNORM GPU compositors (Linux Vulkan & Windows DX12).
    /// Wide-gamut Display-P3 and HDR scRGB swapchains remain capability-gated.
    pub const fn gpu_srgb(max_texture_dim: u32) -> Self {
        Self {
            max_texture_dim,
            supports_external_gpu_texture: true,
            supports_linear_blending: false,
            supports_wide_gamut: false,
            supports_hdr: false,
            native_color_space: ColorSpace::Srgb,
        }
    }

    /// Capabilities of Lutara's qualified Linux Vulkan 8-bit UNORM compositor.
    /// Wide-gamut Display-P3 and HDR scRGB swapchains remain capability-gated.
    pub const fn linux_vulkan_srgb(max_texture_dim: u32) -> Self {
        Self::gpu_srgb(max_texture_dim)
    }

    /// Resolve the effective color space for a requested target, falling back cleanly
    /// to `native_color_space` when wide gamut or HDR is unavailable.
    pub const fn resolve_color_space(&self, requested: ColorSpace) -> ColorSpace {
        match requested {
            ColorSpace::Srgb => ColorSpace::Srgb,
            ColorSpace::LinearSrgb if self.supports_linear_blending => ColorSpace::LinearSrgb,
            ColorSpace::DisplayP3 if self.supports_wide_gamut => ColorSpace::DisplayP3,
            ColorSpace::HdrScRgb if self.supports_hdr => ColorSpace::HdrScRgb,
            _ => self.native_color_space,
        }
    }
}

/// Backend-neutral external engine viewport placement placed in painter order.
#[derive(Clone, Debug)]
pub struct ExternalSurface {
    /// Stable application-defined surface identifier matched against renderer registrations.
    pub id: u64,
    /// Monotonic revision incremented when the external texture content changes.
    pub revision: u64,
    /// Expected pixel dimensions of the external surface.
    pub size: [u32; 2],
    /// Pixel format of the external producer.
    pub format: SurfaceFormat,
    /// Declared color space of the external producer.
    pub color_space: ColorSpace,
    /// Whether UV `(0, 0)` is top-left (`true`, standard Vulkan/DX12/Metal) or bottom-left.
    pub origin_top_left: bool,
    /// Device/synchronization epoch incremented across device-loss recovery.
    pub sync_epoch: u64,
    /// Optional bounded RGBA8 fallback for CPU rendering or unregistered GPU handle.
    pub fallback: Option<RgbaImage>,
}

impl ExternalSurface {
    pub fn new(id: u64, width: u32, height: u32) -> Option<Self> {
        if !(1..=4096).contains(&width) || !(1..=4096).contains(&height) {
            return None;
        }
        Some(Self {
            id,
            revision: 1,
            size: [width, height],
            format: SurfaceFormat::Rgba8Unorm,
            color_space: ColorSpace::Srgb,
            origin_top_left: true,
            sync_epoch: 0,
            fallback: None,
        })
    }

    pub fn revision(mut self, revision: u64) -> Self {
        self.revision = revision;
        self
    }

    pub fn format(mut self, format: SurfaceFormat) -> Self {
        self.format = format;
        self
    }

    pub fn color_space(mut self, space: ColorSpace) -> Self {
        self.color_space = space;
        self
    }

    pub fn origin_top_left(mut self, top_left: bool) -> Self {
        self.origin_top_left = top_left;
        self
    }

    pub fn sync_epoch(mut self, epoch: u64) -> Self {
        self.sync_epoch = epoch;
        self
    }

    pub fn fallback(mut self, image: RgbaImage) -> Self {
        self.fallback = Some(image);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_resolution_and_bounds() {
        assert!(ExternalSurface::new(1, 0, 100).is_none());
        assert!(ExternalSurface::new(1, 5000, 100).is_none());
        let s = ExternalSurface::new(7, 640, 360)
            .unwrap()
            .color_space(ColorSpace::HdrScRgb)
            .revision(3);
        assert_eq!(s.id, 7);
        assert_eq!(s.revision, 3);
        let cpu = SurfaceCapabilities::cpu_software();
        assert!(!cpu.supports_hdr);
        assert_eq!(
            cpu.resolve_color_space(ColorSpace::HdrScRgb),
            ColorSpace::Srgb
        );
        let vk = SurfaceCapabilities::linux_vulkan_srgb(8192);
        assert!(vk.supports_external_gpu_texture);
        assert_eq!(
            vk.resolve_color_space(ColorSpace::DisplayP3),
            ColorSpace::Srgb
        );
    }
}
