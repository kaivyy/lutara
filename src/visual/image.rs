//! One fitted revision for an application-owned image viewport.
use crate::{Filter, ImageFit, Rect, RgbaImage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageRequest {
    pub asset: u64,
    /// Change this whenever source pixels or dimensions change.
    pub revision: u64,
    pub crop: Rect,
    pub size: [u32; 2],
    pub fit: ImageFit,
    pub filter: Filter,
}

/// A single fitted RGBA image (at most 1 MiB), no decoder or device state.
/// Failed replacements keep the previous entry. Drop or clear to release it.
#[derive(Default)]
pub struct ImageSlot(Option<(ImageRequest, RgbaImage)>);
impl ImageSlot {
    pub fn get(
        &mut self,
        request: ImageRequest,
        load: impl FnOnce() -> std::io::Result<RgbaImage>,
    ) -> std::io::Result<&RgbaImage> {
        if self.0.as_ref().is_none_or(|(key, _)| *key != request) {
            if request.size.iter().any(|n| !(1..=512).contains(n)) {
                return Err(std::io::ErrorKind::InvalidInput.into());
            }
            let image = load()?.fitted(request.crop, request.size, request.fit, request.filter)?;
            self.0 = Some((request, image));
        }
        Ok(&self.0.as_ref().unwrap().1)
    }
    pub fn clear(&mut self) {
        self.0 = None;
    }
}
#[test]
fn reuse_and_replace() {
    let mut slot = ImageSlot::default();
    let mut req = ImageRequest {
        asset: 17,
        revision: 0,
        crop: Rect::new(0, 0, 2, 2),
        size: [32, 24],
        fit: ImageFit::Cover,
        filter: Filter::Linear,
    };
    let mut count = 0;
    for i in 0..64 {
        req.revision = i / 4;
        let bytes = slot
            .get(req, || {
                count += 1;
                RgbaImage::new(2, 2, &[count; 16])
            })
            .unwrap()
            .byte_len();
        assert_eq!(bytes, 3072);
    }
    assert_eq!(count, 16);
    assert!(
        slot.get(
            ImageRequest {
                size: [513, 1],
                ..req
            },
            || panic!()
        )
        .is_err()
    );
    assert!(slot.get(req, || panic!()).is_ok());
    slot.clear();
    assert!(slot.0.is_none())
}
