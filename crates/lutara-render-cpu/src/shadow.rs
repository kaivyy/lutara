use lutara_core::{Color, Rect};
use tiny_skia::Pixmap;

fn coverage(distance: f32, blur: f32) -> u8 {
    if distance <= -blur {
        return 255;
    }
    let t = (0.5 - 0.5 * distance / blur).clamp(0.0, 1.0);
    let contact = (3. * t - 1.).clamp(0., 1.);
    (255. * (0.55 * t * t * (3. - 2. * t) + 0.45 * contact * contact * (3. - 2. * contact))).round()
        as u8
}

fn first_true(mut start: i32, mut end: i32, predicate: impl Fn(i32) -> bool) -> i32 {
    while start < end {
        let mid = start + (end - start) / 2;
        if predicate(mid) {
            end = mid;
        } else {
            start = mid + 1;
        }
    }
    start
}

pub(super) fn paint(
    pixmap: &mut Pixmap,
    bounds: Rect,
    area: Rect,
    radius: u8,
    softness: u8,
    color: Color,
    scale: f32,
) {
    let [left, top, right, bottom] = bounds.edges();
    let half_w = (right as f32 - left as f32) * 0.5;
    let half_h = (bottom as f32 - top as f32) * 0.5;
    let radius = (f32::from(radius) * scale).min(half_w).min(half_h);
    let cx = left as f32 + half_w;
    let cy = top as f32 + half_h;
    let inner_w = half_w - radius;
    let inner_h = half_h - radius;
    let blur = (f32::from(softness) * scale).max(0.5);
    let width = pixmap.width() as usize;
    let pixels = pixmap.pixels_mut();
    let [left, top, right, bottom] = area.edges();
    let middle = (cx as i32).clamp(left, right - 1);
    let dx = |x: i32| (x as f32 + 0.5 - cx).abs() - inner_w;

    for y in top..bottom {
        let dy = (y as f32 + 0.5 - cy).abs() - inner_h;
        let row_distance = dy - radius;
        if row_distance >= blur {
            continue;
        }
        let full = dy <= 0.0 && row_distance <= -blur;
        // Across the center, either Y sets the distance or both axes cover the full shadow.
        let in_span = |x| {
            let dx = dx(x);
            if full {
                dx.max(dy) - radius <= -blur
            } else {
                dx <= 0.0 && dx <= dy
            }
        };
        let (start, end) = if right - left >= 16 && in_span(middle) {
            (
                first_true(left, middle, in_span),
                first_true(middle, right, |x| !in_span(x)),
            )
        } else {
            (right, right)
        };
        let row = y as usize * width;
        let pixels = &mut pixels[row + left as usize..row + right as usize];
        let (prefix, tail) = pixels.split_at_mut((start - left) as usize);
        let (span, suffix) = tail.split_at_mut((end - start) as usize);
        for (x, pixel) in (left..start)
            .chain(end..right)
            .zip(prefix.iter_mut().chain(suffix))
        {
            let dx = dx(x);
            let distance = if dx > 0.0 && dy > 0.0 {
                (dx * dx + dy * dy).sqrt() - radius
            } else {
                dx.max(dy) - radius
            };
            let cov = coverage(distance, blur);
            if cov != 0 {
                *pixel = super::over(*pixel, color, cov);
            }
        }
        if !span.is_empty() {
            let cov = if full {
                255
            } else {
                coverage(row_distance, blur)
            };
            let scale_byte = |v: u8, a: u8| ((u16::from(v) * u16::from(a) + 127) / 255) as u8;
            let a = scale_byte(color.3, cov);
            if a != 0 {
                let (r, g, b) = (
                    scale_byte(color.0, a),
                    scale_byte(color.1, a),
                    scale_byte(color.2, a),
                );
                for pixel in span {
                    *pixel = super::over_premul(*pixel, r, g, b, a);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_match_per_pixel_shadows_over_translucent_content() {
        for scale in [0.5, 1., 1.25, 1.5, 4.] {
            for bounds in [
                Rect::new(-4, 2, 45, 37),
                Rect::new(11, -4, 23, 34),
                Rect::new(72, 1, 10, 12),
            ] {
                for radius in [0, 9, 255] {
                    for softness in [1, 6, 42] {
                        let area = Rect::new(3, 0, 58, 33);
                        let ink = Color(27, 101, 143, 152);
                        let mut actual = Pixmap::new(64, 34).unwrap();
                        actual.fill(tiny_skia::Color::from_rgba8(209, 211, 228, 81));
                        let mut expected = actual.clone();
                        paint(&mut actual, bounds, area, radius, softness, ink, scale);
                        let [l, t, r, b] = bounds.edges();
                        let hw = (r as f32 - l as f32) * 0.5;
                        let hh = (b as f32 - t as f32) * 0.5;
                        let corner = (f32::from(radius) * scale).min(hw).min(hh);
                        let blur = (f32::from(softness) * scale).max(0.5);
                        let [al, at, ar, ab] = area.edges();
                        for y in at..ab {
                            for x in al..ar {
                                let dx = (x as f32 + 0.5 - (l as f32 + hw)).abs() - (hw - corner);
                                let dy = (y as f32 + 0.5 - (t as f32 + hh)).abs() - (hh - corner);
                                let d = if dx > 0. && dy > 0. {
                                    (dx * dx + dy * dy).sqrt() - corner
                                } else {
                                    dx.max(dy) - corner
                                };
                                let pixel =
                                    &mut expected.pixels_mut()[y as usize * 64 + x as usize];
                                *pixel = crate::over(*pixel, ink, coverage(d, blur));
                            }
                        }
                        assert_eq!(
                            actual.data(),
                            expected.data(),
                            "{bounds:?} {radius} {softness} {scale}"
                        );
                    }
                }
            }
        }
    }
}
