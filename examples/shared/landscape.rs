use lutara::RgbaImage;
use std::io;
// Original cut-paper landscape fixture. The translucent edges exercise straight alpha.
pub fn landscape(width: u32, height: u32) -> io::Result<RgbaImage> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height {
        for col in 0..width {
            let x = if width == 40 {
                142 + col as i32 * 4
            } else {
                col as i32
            };
            let y = if height == 40 {
                8 + row as i32 * 4
            } else {
                row as i32
            };
            let sun = (x - 247).pow(2) + (y - 62).pow(2) < 34 * 34;
            let mut rgb = if sun {
                [255, 244, 200]
            } else {
                [248, 178, 127]
            };
            for (cx, cy, w) in [
                (42, 42, 63),
                (93, 35, 34),
                (331, 58, 55),
                (351, 52, 24),
                (186, 69, 88),
            ] {
                if (x - cx).abs() < w && (y - cy).abs() <= 1 {
                    rgb = [255, 217, 162];
                }
            }
            let ripple = |k: i32| (x % k - k / 2).abs();
            if y > 79 + (x - 303).abs() / 4 - ripple(51) / 2 {
                rgb = [211, 126, 104];
            }
            let summit = 52 + (x - 146).abs() * 5 / 9 + ripple(31) / 3 + ripple(9) / 2;
            if y > summit {
                rgb = if x > 146 && y < summit + ripple(45) {
                    [166, 98, 103]
                } else {
                    [104, 81, 108]
                };
            }
            if y > 96 + (x - 390).abs() / 6 - ripple(79) / 3 || y > 83 + x / 4 - ripple(37) / 3 {
                rgb = [69, 68, 99];
            }
            if y > 133 {
                rgb = if (x - 244).abs() < 18 + ripple(13) && y % 6 < 2 {
                    [250, 198, 147]
                } else if y % 9 == 0 {
                    [177, 128, 132]
                } else {
                    [151, 111, 128]
                };
            }
            let bank = 123 + x.min(399 - x) / 3 - ripple(33) / 3;
            if y > bank || (y > bank - (x * 73 % 11) && !(85..=320).contains(&x)) {
                rgb = [37, 42, 67];
            }
            for (cx, base, h) in [
                (15, 151, 70),
                (36, 155, 46),
                (55, 160, 38),
                (352, 157, 34),
                (379, 151, 56),
                (398, 153, 74),
            ] {
                let dy = y - (base - h);
                if dy >= 0 && y < base && (x - cx).abs() <= (dy / 4 - dy % 10 / 3).max(1) {
                    rgb = [37, 42, 67];
                }
            }
            let dx = 9 - col.min(width - 1 - col).min(9);
            let dy = 9 - row.min(height - 1 - row).min(9);
            let alpha = match dx * dx + dy * dy {
                0..=81 => 255,
                82..=99 => 128,
                _ => 0,
            };
            pixels.extend_from_slice(&rgb);
            pixels.push(alpha);
        }
    }
    RgbaImage::new(width, height, &pixels)
}
