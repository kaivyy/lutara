use crate::Rect;

/// Screen-aligned box reduction and tent reconstruction share a fixed grid.
/// Origin is a multiple of step even when the clipped surface scrolls.
#[derive(Clone, Copy, Debug)]
pub struct Crop {
    pub origin: [u32; 2],
    pub size: [u32; 2],
    pub grid: [u32; 2],
    pub step: u32,
}
impl Crop {
    pub fn new(visible: Rect, viewport: [u32; 2], radius: u32, displacement: u32) -> Option<Self> {
        let mut step = radius.clamp(2, 32);
        if radius == 0 {
            step = 1;
        }
        loop {
            let margin = if step == 1 {
                displacement
            } else {
                step * 2 + displacement
            };
            let axis = |lo: i32, hi: i32, limit: u32| {
                let start = (lo.max(0) as u32).saturating_sub(margin) / step * step;
                let end = (hi.max(0) as u32).saturating_add(margin).min(limit);
                (start, end.saturating_sub(start))
            };
            let (x, w) = axis(visible.left, visible.right, viewport[0]);
            let (y, h) = axis(visible.top, visible.bottom, viewport[1]);
            let grid = [w.div_ceil(step), h.div_ceil(step)];
            // Leave space for a separate GPU capture strip. CPU needs only the grid.
            if step == 1 || u64::from(grid[0]) * u64::from(grid[1]) <= 1024 * 1024 {
                return Some(Self {
                    origin: [x, y],
                    size: [w, h],
                    grid,
                    step,
                });
            }
            if step == 32 {
                return None;
            }
            step += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aligned_clips_and_reduced_grid() {
        let c = Crop::new(Rect::new(43, 21, 90, 60), [180, 100], 8, 0).unwrap();
        assert_eq!(c.origin, [24, 0]);
        assert_eq!(c.size, [125, 97]);
        assert_eq!(c.step, 8);
        let big = Crop::new(Rect::new(0, 0, 3840, 2160), [3840, 2160], 2, 0).unwrap();
        assert!(big.step > 2 && big.grid[0] * big.grid[1] <= 1024 * 1024);
    }
}
