//! Immutable, tightly packed caller pixels. No decoder or renderer handles.
use std::{io, sync::Arc};

/// Straight-alpha RGBA8, row-major from the top left, in the scene's color space.
/// Each side is 1..=512 pixels. Clones share the same allocation.
#[derive(Clone, Debug)]
pub struct RgbaImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) pixels: Arc<[u8]>,
}

impl RgbaImage {
    /// Validate dimensions and exact length before retaining the pixels.
    pub fn new(width: u32, height: u32, pixels: &[u8]) -> io::Result<Self> {
        if !(1..=512).contains(&width)
            || !(1..=512).contains(&height)
            || pixels.len() != (width * height * 4) as usize
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected exactly four RGBA bytes per pixel and sides in 1..=512",
            ));
        }
        Ok(Self {
            width,
            height,
            pixels: pixels.into(),
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Logical payload, excluding shared ownership metadata.
    pub fn byte_len(&self) -> usize {
        self.pixels.len()
    }
}
