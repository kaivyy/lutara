//! Immutable, tightly packed caller pixels. No decoder or renderer handles.
use std::sync::atomic::{AtomicU64, Ordering};
use std::{io, sync::Arc};

static NEXT_IMAGE_ID: AtomicU64 = AtomicU64::new(1);

#[doc(hidden)]
#[derive(Debug)]
pub struct ImageBuffer {
    pub(crate) content_id: u64,
    pub(crate) pixels: Box<[u8]>,
}

/// Straight-alpha RGBA8, row-major from the top left, in the scene's color space.
/// Each side is 1..=512 pixels. Clones share the same allocation.
#[derive(Clone, Debug)]
pub struct RgbaImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) data: Arc<ImageBuffer>,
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
            data: Arc::new(ImageBuffer {
                content_id: NEXT_IMAGE_ID.fetch_add(1, Ordering::Relaxed),
                pixels: pixels.into(),
            }),
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Logical payload, excluding shared ownership metadata.
    pub fn byte_len(&self) -> usize {
        self.data.pixels.len()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFit {
    Contain,
    Cover,
    Stretch,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Nearest,
    Linear,
}

impl RgbaImage {
    /// Prepare once on asset or size change. Contain pads with transparency.
    /// Bilinear samples are mixed in premultiplied space before storing straight RGBA.
    pub fn fitted(
        &self,
        crop: crate::Rect,
        [w, h]: [u32; 2],
        fit: ImageFit,
        filter: Filter,
    ) -> io::Result<Self> {
        let [l, t, r, b] = crop.edges();
        if l < 0
            || t < 0
            || r <= l
            || b <= t
            || r > self.width as i32
            || b > self.height as i32
            || !(1..=512).contains(&w)
            || !(1..=512).contains(&h)
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        if [l, t, r, b] == [0, 0, self.width as i32, self.height as i32]
            && [w, h] == [self.width, self.height]
        {
            return Ok(self.clone());
        }
        let [cw, ch] = [(r - l) as f32, (b - t) as f32];
        let (sx, sy) = (w as f32 / cw, h as f32 / ch);
        let (sx, sy) = match fit {
            ImageFit::Contain => (sx.min(sy), sx.min(sy)),
            ImageFit::Cover => (sx.max(sy), sx.max(sy)),
            ImageFit::Stretch => (sx, sy),
        };
        let mut pixels = vec![0; (w * h * 4) as usize];
        let read = |x: i32, y: i32| {
            let index = ((y.clamp(t, b - 1) * self.width as i32 + x.clamp(l, r - 1)) * 4) as usize;
            &self.data.pixels[index..index + 4]
        };
        for (i, out) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = (i as u32 % w) as f32 + 0.5;
            let y = (i as u32 / w) as f32 + 0.5;
            let x = (x - w as f32 * 0.5) / sx + cw * 0.5;
            let y = (y - h as f32 * 0.5) / sy + ch * 0.5;
            if x < 0. || x >= cw || y < 0. || y >= ch {
                continue;
            }
            let x = x + l as f32;
            let y = y + t as f32;
            if filter == Filter::Nearest {
                out.copy_from_slice(read(x as i32, y as i32));
                continue;
            }
            let x = x - 0.5;
            let y = y - 0.5;
            let (ix, iy) = (x.floor() as i32, y.floor() as i32);
            let (u, v) = (x - ix as f32, y - iy as f32);
            let mut sums = [0.; 4];
            for (dx, dy, k) in [
                (0, 0, (1. - u) * (1. - v)),
                (1, 0, u * (1. - v)),
                (0, 1, (1. - u) * v),
                (1, 1, u * v),
            ] {
                let p = read(ix + dx, iy + dy);
                let a = k * p[3] as f32;
                sums[3] += a;
                for c in 0..3 {
                    sums[c] += a * p[c] as f32
                }
            }
            if sums[3] > 0. {
                for c in 0..3 {
                    out[c] = (sums[c] / sums[3]).round() as u8
                }
                out[3] = sums[3].round() as u8
            }
        }
        Ok(Self {
            data: Arc::new(ImageBuffer {
                content_id: NEXT_IMAGE_ID.fetch_add(1, Ordering::Relaxed),
                pixels: pixels.into(),
            }),
            width: w,
            height: h,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fit_and_alpha() {
        let source = RgbaImage::new(2, 1, &[255, 0, 0, 255, 0, 255, 0, 0]).unwrap();
        let rect = crate::Rect::new(0, 0, 2, 1);
        assert_eq!(
            &*source
                .fitted(rect, [1, 1], ImageFit::Stretch, Filter::Linear)
                .unwrap()
                .data
                .pixels,
            &[255, 0, 0, 128]
        );
        assert!(
            source
                .fitted(rect, [513, 2], ImageFit::Cover, Filter::Nearest)
                .is_err()
        );
        assert_eq!(
            source
                .fitted(rect, [4, 4], ImageFit::Contain, Filter::Nearest)
                .unwrap()
                .data
                .pixels[3],
            0
        );
    }
}
