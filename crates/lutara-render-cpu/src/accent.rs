//! Pixel-center evaluation of the local fields in accent.wgsl at scale one.
use lutara_core::{
    Color,
    internal::{Field, FieldKind as K},
};

fn sat(x: f32) -> f32 {
    x.clamp(0., 1.)
}
fn bell(x: f32) -> f32 {
    (-x * x).exp2()
}
fn mix(a: Color, b: Color, t: f32) -> Color {
    a.mix(b, (sat(t) * 255.).round() as u8)
}

/// Clockwise from twelve o'clock. The projection onto each straight edge
/// meets the quadrant at the same coordinate, including at the seam.
fn perimeter(x: f32, y: f32, h: f32, v: f32, r: f32) -> f32 {
    let (a, b) = (h - r, v - r);
    let (u, w) = (x.abs() - a, y.abs() - b);
    let corner = std::f32::consts::FRAC_PI_2 * r;
    let quarter = a + b + corner;
    let s = if u > 0. && w > 0. {
        a + r * u.atan2(w)
    } else if u > w {
        quarter - y.abs()
    } else {
        x.abs()
    };
    let top = 0.25 * sat(s / quarter);
    let right = if y > 0. { 0.5 - top } else { top };
    if x < 0. { 1. - right } else { right }
}

fn bolt(f: &Field, t: f32, d: f32, end: f32) -> (Color, f32) {
    let path = f.samples();
    let p = sat(t) * (path.len() - 1) as f32;
    let i = (p as usize).min(path.len() - 2);
    let offset = path[i] + (path[i + 1] - path[i]) * (p - i as f32);
    let dist = (d - offset).hypot(end);
    let hot = bell(dist / f.width);
    let halo = bell(dist / f.radius);
    (mix(f.colors[0], f.colors[1], hot), sat(hot + 0.63 * halo))
}
fn grain(x: f32, y: f32, seed: u32) -> f32 {
    let mut k =
        (x.floor() as u32).wrapping_mul(7919) ^ (y.floor() as u32).wrapping_mul(104729) ^ seed;
    k ^= k >> 16;
    k = k.wrapping_mul(0x7feb352d);
    k ^= k >> 15;
    (k & 255) as f32 / 127.5 - 1.
}

pub(super) fn sample(f: &Field, x: f32, y: f32, h: f32, v: f32, r: f32, d: f32) -> (Color, f32) {
    if f.strength == 0. {
        return (f.colors[0], 0.);
    }
    let inside = sat(0.5 - d);
    let [a, b, c, e] = f.colors;
    let [cx, cy] = f.points[0];
    let (u, w) = (sat(0.5 + 0.5 * x / h), sat(0.5 + 0.5 * y / v));
    let (ink, alpha) = match f.kind {
        K::Border => bolt(f, perimeter(x, y, h, v, r), d, 0.),
        K::Arc => {
            let dx = f.points[1][0] - cx;
            let dy = f.points[1][1] - cy;
            let len = dx.hypot(dy).max(1.);
            let (px, py) = (x + h - cx, y + v - cy);
            let along = (px * dx + py * dy) / len;
            let (ink, alpha) = bolt(
                f,
                along / len,
                (py * dx - px * dy) / len,
                along - along.clamp(0., len),
            );
            (ink, alpha * inside)
        }
        K::Soft | K::Neon | K::Aura => {
            let z = (d.abs() - f.width).max(0.) / f.radius;
            let haze = (0.47 * bell(1.8 * z) + 0.25 * bell(0.94 * z)) * sat(4. - 2. * z);
            let side = 1. - inside * (1. - f.inner);
            let edge = if f.kind == K::Soft {
                0.
            } else {
                bell(d / 0.95)
            };
            let hue = if f.kind == K::Aura {
                mix(a, b, 0.5 + 0.65 * (u - w))
            } else {
                a
            };
            (
                mix(hue, Color(255, 255, 255, hue.3), edge * 0.8),
                haze * side + edge,
            )
        }
        K::Spot | K::Ripple => {
            let dist = (x + h - 2. * h * cx).hypot(y + v - 2. * v * cy);
            let light = if f.kind == K::Spot {
                let z = dist / f.radius;
                0.72 * bell(1.4 * z) + 0.28 * bell(4. * z)
            } else {
                let t = f.progress;
                let reach = (h + cx.mul_add(2. * h, -h).abs()).hypot(v + (2. * cy * v - v).abs());
                bell((dist - reach * t * (2. - t)) / (2. + 6. * t))
            };
            (a, light * inside)
        }
        K::Rim => {
            let facing = sat((x / h * cx + y / v * cy) * 0.7 + 0.35);
            (
                a,
                inside * facing * (0.38 * bell(d / f.radius) + 0.9 * bell(d / 1.6)),
            )
        }
        K::Mesh => {
            let ease = |t: f32| t * t * (3. - 2. * t);
            let u = ease(u);
            let base = mix(mix(a, b, u), mix(e, c, u), ease(w));
            let offset = grain((x + h) / f.width, (y + v) / f.width, f.seed) * f.grain * 255.;
            let add = |z: u8| (z as f32 + offset).round() as u8;
            (Color(add(base.0), add(base.1), add(base.2), base.3), inside)
        }
    };
    (ink, sat(alpha * f.strength))
}

#[cfg(test)]
mod tests {
    use crate::*;
    use lutara_core::{Electric, Glow, Mesh};
    #[test]
    fn corners_seam_soft_falloff_and_clip() {
        for r in [0., 6., 10.] {
            let s = |x, y| super::perimeter(x, y, 20., 10., r);
            assert!((s(-0.001, -10.) - s(0.001, -10.)) > 0.99);
            assert!((s(20. - r, -10.) - s(20. - r + 0.001, -10.)).abs() < 0.001);
            assert_eq!(s(20., 0.), 0.25);
        }
        let mut s = Scene::default();
        let b = Rect::new(20, 20, 40, 40);
        let clip = Rect::new(10, 0, 70, 80);
        s.accent(b, clip, 9, Glow::soft().color(Color::rgb(255, 0, 0)));
        let mut surface = CpuSurface::new(80, 80).unwrap();
        surface.render(&s);
        let alpha = |x: usize| surface.pixels.pixels()[40 * 80 + x].alpha();
        assert_eq!(alpha(9), 0);
        assert!(alpha(10) > 0 && alpha(10) < alpha(19) && alpha(19) < 255);
        s.accent(b, clip, 9, Mesh::new([Color::rgb(20, 30, 40); 4]));
        s.accent(b, clip, 9, Electric::border());
        surface.render(&s);
        assert_eq!(surface.pixels.pixels()[40 * 80 + 40].red(), 20);
        assert_eq!(surface.blur_scratch_bytes(), 0);
    }
}
