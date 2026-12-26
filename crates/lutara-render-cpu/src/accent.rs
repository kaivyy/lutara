//! Pixel-center evaluation of the local analytic fields and procedural materials
//! in accent.wgsl, with fast per-field precomputation and empty-interior skip bands.
use lutara_core::{
    Color, Rect,
    internal::{
        FLAG_COOL_COLOR, FLAG_MATERIAL_BORDER, FLAG_THIRD_COLOR, Field, FieldKind as K,
        rect_from_edges,
    },
};

const TAU: f32 = std::f32::consts::TAU;

#[inline]
fn sat(x: f32) -> f32 {
    x.clamp(0., 1.)
}
#[inline]
fn bell(x: f32) -> f32 {
    (-x * x).exp2()
}
#[inline]
fn knee(x: f32) -> f32 {
    1.0 - (-x.max(0.0)).exp()
}
#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = sat((x - edge0) / (edge1 - edge0));
    t * t * (3.0 - 2.0 * t)
}
#[inline]
fn mix_f(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
#[inline]
fn mix_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        mix_f(a[0], b[0], t),
        mix_f(a[1], b[1], t),
        mix_f(a[2], b[2], t),
    ]
}
#[inline]
fn to_rgb(c: Color) -> [f32; 3] {
    [
        f32::from(c.0) / 255.0,
        f32::from(c.1) / 255.0,
        f32::from(c.2) / 255.0,
    ]
}
#[inline]
fn to_color(rgb: [f32; 3], a: u8) -> Color {
    Color(
        (sat(rgb[0]) * 255.0).round() as u8,
        (sat(rgb[1]) * 255.0).round() as u8,
        (sat(rgb[2]) * 255.0).round() as u8,
        a,
    )
}
#[inline]
fn u01(mut k: u32) -> f32 {
    k ^= k >> 16;
    k = k.wrapping_mul(0x7feb352d);
    k ^= k >> 15;
    k = k.wrapping_mul(0x846ca68b);
    k ^= k >> 16;
    (k & 65535) as f32 / 65535.0
}
#[inline]
fn tpdf_grain(x: f32, y: f32, seed: u32) -> f32 {
    let h = (x.floor() as u32).wrapping_mul(7919) ^ (y.floor() as u32).wrapping_mul(104729) ^ seed;
    u01(h) + u01(h.wrapping_add(0x9e3779b9)) - 1.0
}
#[inline]
fn srgb_to_lin(c: [f32; 3]) -> [f32; 3] {
    c.map(|v| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    })
}
#[cold]
#[inline(never)]
fn init_srgb_lut() -> [f32; 1025] {
    std::array::from_fn(|i| {
        let x = i as f32 / 1024.0;
        if x <= 0.0031308 {
            x * 12.92
        } else {
            (1.055 * x.powf(1.0 / 2.4) - 0.055).clamp(0.0, 1.0)
        }
    })
}

#[inline]
fn lin_to_srgb_ch(v: f32) -> f32 {
    static LUT: std::sync::OnceLock<[f32; 1025]> = std::sync::OnceLock::new();
    let table = LUT.get_or_init(init_srgb_lut);
    let idx = (v.clamp(0.0, 1.0) * 1024.0 + 0.5) as usize;
    table[idx]
}

#[inline]
fn lin_to_srgb(c: [f32; 3]) -> [f32; 3] {
    [
        lin_to_srgb_ch(c[0]),
        lin_to_srgb_ch(c[1]),
        lin_to_srgb_ch(c[2]),
    ]
}
fn srgb_to_oklab(c: [f32; 3]) -> [f32; 3] {
    let lin = srgb_to_lin(c);
    let l = (0.41222147 * lin[0] + 0.53633254 * lin[1] + 0.05144599 * lin[2])
        .max(0.0)
        .cbrt();
    let m = (0.211_903_5_f32 * lin[0] + 0.680_699_5_f32 * lin[1] + 0.107_396_96_f32 * lin[2])
        .max(0.0)
        .cbrt();
    let s = (0.088_302_46_f32 * lin[0] + 0.281_718_84_f32 * lin[1] + 0.629_978_7_f32 * lin[2])
        .max(0.0)
        .cbrt();
    [
        0.210_454_26_f32 * l + 0.793_617_8_f32 * m - 0.004_072_05_f32 * s,
        1.977_998_5_f32 * l - 2.428_592_2_f32 * m + 0.450_593_7_f32 * s,
        0.025_904_04_f32 * l + 0.782_771_77_f32 * m - 0.808_675_77_f32 * s,
    ]
}
fn oklab_to_srgb(lab: [f32; 3]) -> [f32; 3] {
    let l_ = lab[0] + 0.39633778 * lab[1] + 0.21580376 * lab[2];
    let m_ = lab[0] - 0.10556135 * lab[1] - 0.06385417 * lab[2];
    let s_ = lab[0] - 0.089_484_18_f32 * lab[1] - 1.291_485_5_f32 * lab[2];
    let (l, m, s) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    lin_to_srgb([
        4.076_741_7_f32 * l - 3.307_711_6_f32 * m + 0.230_969_93_f32 * s,
        -1.268_438_f32 * l + 2.609_757_4_f32 * m - 0.341_319_4_f32 * s,
        -0.004_196_09_f32 * l - 0.703_418_6_f32 * m + 1.707_614_7_f32 * s,
    ])
}

#[inline]
fn norm3(x: f32, y: f32, z: f32) -> [f32; 3] {
    let l = (x * x + y * y + z * z).sqrt().max(1e-5);
    [x / l, y / l, z / l]
}

#[allow(clippy::too_many_arguments)] // Compact SDF kernel parameters.
fn slab_normal(x: f32, y: f32, h: f32, v: f32, r: f32, d: f32, bevel: f32, dome: f32) -> [f32; 3] {
    let dx = x.abs() - h + r;
    let dy = y.abs() - v + r;
    let cx = dx.max(0.0);
    let cy = dy.max(0.0);
    let corner = (cx * cx + cy * cy).sqrt();
    let (mut nx, mut ny) = if corner > 0.0 {
        (cx / corner, cy / corner)
    } else if dx > dy {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    };
    nx *= x.signum();
    ny *= y.signum();
    let edge_t = sat(-d / bevel.max(1.0));
    let b_slope = 1.65 * (1.0 - edge_t) * (1.0 - edge_t);
    let domex = (x / h.max(1.0)) * (dome * 0.42);
    let domey = (y / v.max(1.0)) * (dome * 0.42);
    norm3(nx * b_slope + domex, ny * b_slope + domey, 1.0)
}

/// Clockwise from twelve o'clock. The projection onto each straight edge
/// meets the quadrant at the same coordinate, including at the seam.
#[inline]
fn perimeter(x: f32, y: f32, h: f32, v: f32, r: f32, quarter: f32) -> f32 {
    let (a, b) = (h - r, v - r);
    let (u, w) = (x.abs() - a, y.abs() - b);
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

/// Precomputed per-field invariants hoisted outside the CPU pixel loop.
pub(super) struct Prepared<'a> {
    f: &'a Field,
    hx: f32,
    hy: f32,
    r: f32,
    scale: f32,
    quarter: f32,
    c0: [f32; 3],
    c1: [f32; 3],
    c2: [f32; 3],
    arc_dx: f32,
    arc_dy: f32,
    arc_len: f32,
    mesh_labs: [[f32; 3]; 6],
    mesh_alphas: [f32; 6],
    /// Minimum interior SDF distance `-d` beyond which alpha is identically 0.
    /// Pixels strictly deeper inside than `interior_skip` are skipped in O(1).
    pub(super) interior_skip: f32,
    /// Maximum exterior SDF distance `d` beyond which alpha is identically 0.
    pub(super) exterior_skip: f32,
}

impl<'a> Prepared<'a> {
    pub(super) fn new(f: &'a Field, hx: f32, hy: f32, r: f32, scale: f32) -> Self {
        let a = hx - r;
        let b = hy - r;
        let quarter = (a + b + std::f32::consts::FRAC_PI_2 * r).max(0.5);
        let [cx, cy] = f.points[0];
        let arc_dx = f.points[1][0] - cx;
        let arc_dy = f.points[1][1] - cy;
        let arc_len = arc_dx.hypot(arc_dy).max(1.0);
        let mut mesh_labs = [[0.0; 3]; 6];
        let mut mesh_alphas = [1.0; 6];
        if f.kind == K::Mesh {
            let count = (f.steps as usize).clamp(2, 6);
            for i in 0..count {
                mesh_labs[i] = srgb_to_oklab(to_rgb(f.colors[i]));
                mesh_alphas[i] = f32::from(f.colors[i].3) / 255.0;
            }
        }
        let (interior_skip, exterior_skip) = match f.kind {
            K::Border => {
                let reach = f.param_a
                    + if f.strands > 1 {
                        f.param_b * f32::from(f.strands - 1)
                    } else {
                        0.0
                    }
                    + if f.forks > 0 { 64.0 } else { 0.0 }
                    + 2.9 * f.radius
                    + 4.0 * f.width
                    + 1.0;
                (reach, reach)
            }
            K::Soft | K::Neon | K::Aura => {
                let outer = f.width + 2.1 * f.radius + 2.0;
                let inner = if f.param_b <= 0.001 && f.kind == K::Soft {
                    2.0
                } else {
                    outer
                };
                (inner, outer)
            }
            K::Rim => (4.0 * f.radius.max(2.0) + 6.0, 1.5),
            K::LiquidMetal | K::Iridescent | K::Plastic => {
                let inner = if (f.flags & FLAG_MATERIAL_BORDER) != 0 && f.width > 0.0 {
                    f.width + 2.0
                } else {
                    f32::INFINITY
                };
                (inner, 1.5)
            }
            K::BorderSpot => {
                let inner = if f.param_b <= 0.001 {
                    f.width + 3.0
                } else {
                    f32::INFINITY
                };
                (inner, 1.5)
            }
            _ => (f32::INFINITY, 1.5),
        };
        Self {
            f,
            hx,
            hy,
            r,
            scale,
            quarter,
            c0: to_rgb(f.colors[0]),
            c1: to_rgb(f.colors[1]),
            c2: to_rgb(f.colors[2]),
            arc_dx,
            arc_dy,
            arc_len,
            mesh_labs,
            mesh_alphas,
            interior_skip,
            exterior_skip,
        }
    }

    /// Tighten the CPU scan rectangle to the exact active pixels for `Arc`.
    pub(super) fn tight_area(&self, bounds_phys: Rect, area_phys: Rect) -> Option<Rect> {
        if self.f.kind != K::Arc {
            return Some(area_phys);
        }
        let [bl, bt, _, _] = bounds_phys.edges();
        let [[x0, y0], [x1, y1]] = self.f.points;
        let extra = if self.f.forks > 0 { 64.0 } else { 0.0 }
            + if self.f.strands > 1 {
                self.f.param_b * f32::from(self.f.strands - 1)
            } else {
                0.0
            };
        let pad = ((self.f.param_a + extra + 4.0 * self.f.radius + 4.0 * self.f.width) * self.scale)
            .ceil() as i32
            + 2;
        let l = bl.saturating_add((x0.min(x1) * self.scale).floor() as i32 - pad);
        let t = bt.saturating_add((y0.min(y1) * self.scale).floor() as i32 - pad);
        let r = bl.saturating_add((x0.max(x1) * self.scale).ceil() as i32 + pad);
        let b = bt.saturating_add((y0.max(y1) * self.scale).ceil() as i32 + pad);
        area_phys.intersect(rect_from_edges(l, t, r, b))
    }

    #[inline]
    pub(super) fn sample(&self, x: f32, y: f32, d: f32) -> (Color, f32) {
        let f = self.f;
        if f.strength <= 0.0 || d > self.exterior_skip || -d > self.interior_skip {
            return (f.colors[0], 0.0);
        }
        let h = self.hx;
        let v = self.hy;
        let r = self.r;
        let inside = sat(0.5 - d * self.scale);
        let [cx, cy] = f.points[0];
        let (u, w) = (sat(0.5 + 0.5 * x / h), sat(0.5 + 0.5 * y / v));
        match f.kind {
            K::Border | K::Arc => {
                let (t, along_px, lateral, tip, len_px, mask) = if f.kind == K::Border {
                    let t = perimeter(x, y, h, v, r, self.quarter);
                    let len = f.param_d.max(1.0);
                    (t, t * len, d, 0.0, len, 1.0)
                } else {
                    let (px, py) = (x + h - cx, y + v - cy);
                    let along = (px * self.arc_dx + py * self.arc_dy) / self.arc_len;
                    (
                        along / self.arc_len,
                        along,
                        (py * self.arc_dx - px * self.arc_dy) / self.arc_len,
                        along - along.clamp(0.0, self.arc_len),
                        self.arc_len,
                        inside,
                    )
                };
                if mask <= 0.0 {
                    return (f.colors[0], 0.0);
                }
                let path = f.samples();
                let steps = f.steps as usize;
                let stride = steps + 1;
                let p_f = sat(t) * steps as f32;
                let idx = (p_f as usize).min(steps.saturating_sub(1));
                let frac = p_f - idx as f32;
                let px_per_knot = f.param_c.max(0.5);
                let strands = usize::from(f.strands.max(1));
                let mut hot_sum = 0.0f32;
                let mut halo_sum = 0.0f32;
                for s in 0..strands {
                    let core_base = s * 2 * stride;
                    let halo_base = core_base + stride;
                    let k0 = path[core_base + idx];
                    let k1 = path[core_base + idx + 1];
                    let off = k0 + (k1 - k0) * frac;
                    let slope = (k1 - k0) / px_per_knot;
                    let corr = 1.0 / (1.0 + (slope * slope).min(3.0)).sqrt();
                    let raw_lat = (lateral - off).abs();
                    let w_s = (f.width * if s == 0 { 1.0 } else { 0.76 }).max(0.25);
                    let adj_lat = raw_lat * mix_f(corr, 1.0, smoothstep(0.0, w_s * 4.0, raw_lat));
                    let d_core = (adj_lat * adj_lat + tip * tip).sqrt();
                    let h0 = path[halo_base + idx];
                    let h1 = path[halo_base + idx + 1];
                    let h_off = h0 + (h1 - h0) * frac;
                    let d_halo = ((lateral - h_off).powi(2) + tip * tip).sqrt();
                    let sw = match s {
                        0 => 1.0,
                        1 => 0.68,
                        _ => 0.48,
                    };
                    let z = d_halo / f.radius.max(1.0);
                    let lorentz = (0.36 / (1.0 + z * z)) * (1.0 - smoothstep(1.6, 2.75, z));
                    let gauss = 0.64 * bell(d_halo / (0.62 * f.radius).max(0.6));
                    hot_sum += bell(d_core / w_s) * sw;
                    halo_sum += (lorentz + gauss) * sw;
                }
                if f.forks > 0 {
                    let fork_base = strands * 2 * stride;
                    for k in 0..usize::from(f.forks) {
                        let fb = fork_base + k * 6;
                        let ax = path[fb];
                        let ay = path[fb + 1];
                        let reach = path[fb + 2];
                        let t = (lateral - ay) / reach;
                        if !(0.0..1.0).contains(&t) {
                            continue;
                        }
                        let mut dx = along_px - ax;
                        if f.kind == K::Border {
                            if dx > 0.5 * len_px {
                                dx -= len_px;
                            }
                            if dx < -0.5 * len_px {
                                dx += len_px;
                            }
                        }
                        let part = (t * 3.) as usize;
                        let start = if part == 0 { 0. } else { path[fb + 2 + part] };
                        let delta = path[fb + 3 + part] - start;
                        let kink = (1. - (2. * (t * 5.).fract() - 1.).abs()) * reach * 0.054;
                        let distance = (dx - start - kink - delta * (3. * t - part as f32)).abs();
                        if distance > f.radius * 2. + 4. * f.width {
                            continue;
                        }
                        let taper = 1. - t * t;
                        let energy = taper * (f.colors[3].3 as f32 / 255.);
                        let slope = 3. * delta / reach;
                        let core = distance / (1. + slope * slope).sqrt();
                        hot_sum += bell(core / (f.width * 0.85 * taper).max(0.35)) * energy;
                        halo_sum +=
                            bell(distance / (f.radius * 0.34 * taper).max(0.8)) * 0.54 * energy;
                    }
                }
                let cool = if (f.flags & FLAG_COOL_COLOR) != 0 {
                    self.c2
                } else {
                    self.c0
                };
                let core_e = knee(hot_sum * 2.15);
                let halo_e = knee(halo_sum * 0.49);
                let tint = mix_rgb(cool, self.c0, sat(halo_e * 1.35));
                let rgb = mix_rgb(tint, self.c1, sat(core_e * 1.15));
                let a = mask * knee((core_e * 1.64 + halo_e * 0.6) * f.strength);
                (to_color(rgb, f.colors[0].3), a)
            }
            K::Soft | K::Neon | K::Aura => {
                let d_soft =
                    soft_interior_d(x.abs() - h + r, y.abs() - v + r, d, r, f.radius.max(6.0));
                let z = (d_soft.abs() - f.width).max(0.0) / f.radius.max(1.0);
                let haze = (0.46 * bell(3.4 * z) + 0.22 * bell(1.35 * z)) * sat(4.0 - 2.0 * z);
                let side = 1.0 - inside * (1.0 - f.param_b);
                let edge = if f.kind == K::Soft {
                    0.0
                } else {
                    bell(d / 0.95)
                };
                let (mut rgb, mut alpha_c) = (self.c0, f32::from(f.colors[0].3));
                if f.kind == K::Aura {
                    let phase =
                        (perimeter(x, y, h, v, r, self.quarter) - f.progress).rem_euclid(1.0);
                    if (f.flags & FLAG_THIRD_COLOR) != 0 {
                        let seg = phase * 3.0;
                        if seg < 1.0 {
                            let s = smoothstep(0.0, 1.0, seg);
                            rgb = mix_rgb(self.c0, self.c1, s);
                            alpha_c = mix_f(f32::from(f.colors[0].3), f32::from(f.colors[1].3), s);
                        } else if seg < 2.0 {
                            let s = smoothstep(0.0, 1.0, seg - 1.0);
                            rgb = mix_rgb(self.c1, self.c2, s);
                            alpha_c = mix_f(f32::from(f.colors[1].3), f32::from(f.colors[2].3), s);
                        } else {
                            let s = smoothstep(0.0, 1.0, seg - 2.0);
                            rgb = mix_rgb(self.c2, self.c0, s);
                            alpha_c = mix_f(f32::from(f.colors[2].3), f32::from(f.colors[0].3), s);
                        }
                    } else {
                        let s = 0.5 - 0.5 * (phase * TAU).cos();
                        rgb = mix_rgb(self.c0, self.c1, s);
                        alpha_c = mix_f(f32::from(f.colors[0].3), f32::from(f.colors[1].3), s);
                    }
                }
                rgb = mix_rgb(rgb, [1.0, 1.0, 1.0], 0.75 * edge);
                let total = knee((haze * side + edge * 1.05) * f.strength);
                (to_color(rgb, alpha_c.round() as u8), total)
            }
            K::Spot => {
                if inside <= 0.0 {
                    return (f.colors[0], 0.0);
                }
                let dist = (x + h - 2.0 * h * cx).hypot(y + v - 2.0 * v * cy);
                let z = dist / f.radius.max(1.0);
                let cone = 0.46 * bell(1.35 * z) + 0.39 * bell(3.1 * z) + 0.22 * bell(8.0 * z);
                let bevel_hit = (1.0 - smoothstep(0.0, 10.0, -d)) * 0.32 * bell(z * 1.3);
                (f.colors[0], sat((cone + bevel_hit) * inside * f.strength))
            }
            K::Ripple => {
                if inside <= 0.0 {
                    return (f.colors[0], 0.0);
                }
                let dist = (x + h - 2.0 * h * cx).hypot(y + v - 2.0 * v * cy);
                let t = f.progress;
                let reach = (h + cx.mul_add(2.0 * h, -h).abs()).hypot(v + (2.0 * cy * v - v).abs());
                let ring = bell((dist - reach * t * (2.0 - t)) / (2.0 + 6.0 * t));
                (f.colors[0], sat(ring * inside * f.strength))
            }
            K::Rim => {
                if inside <= 0.0 {
                    return (f.colors[0], 0.0);
                }
                let dx = x.abs() - h + r;
                let dy = y.abs() - v + r;
                let cx0 = dx.max(0.0);
                let cy0 = dy.max(0.0);
                let corner = (cx0 * cx0 + cy0 * cy0).sqrt();
                let (mut nx, mut ny) = if corner > 0.0 {
                    (cx0 / corner, cy0 / corner)
                } else if dx > dy {
                    (1.0, 0.0)
                } else {
                    (0.0, 1.0)
                };
                nx *= x.signum();
                ny *= y.signum();
                let edge_face = sat(nx * cx + ny * cy);
                let wrap_face = sat((x / h.max(1.0) * cx + y / v.max(1.0) * cy) * 0.65 + 0.35);
                let d_soft = soft_interior_d(dx, dy, d, r, f.radius.max(6.0));
                let hairline =
                    (1.0 - smoothstep(0.0, 2.0, -d)) * (0.30 + 0.70 * edge_face.powf(1.6));
                let glow =
                    (0.23 * bell(d_soft / f.radius.max(2.0)) + 0.52 * bell(d / 2.6)) * wrap_face;
                (
                    f.colors[0],
                    sat(inside * (hairline * 0.88 + glow) * f.strength),
                )
            }
            K::Mesh => {
                if inside <= 0.0 {
                    return (f.colors[0], 0.0);
                }
                let count = (f.steps as usize).clamp(2, 6);
                let extent = h.max(v).max(1.);
                let aspect_x = h / extent;
                let (mut ux, mut uy) = (u, w);
                if f.param_c > 0.0 {
                    ux += f.param_c * 0.085 * (w * TAU + 0.7).sin();
                    uy += f.param_c * 0.085 * (u * TAU + 1.3).cos();
                }
                let pts = f.samples();
                let sharp = f.param_b.max(1.0);
                let fast_pow = if (sharp - 2.0).abs() <= 1e-4 {
                    2u8
                } else if (sharp - 1.5).abs() <= 1e-4 {
                    1u8
                } else {
                    0u8
                };
                let mut lab = [0.0f32; 3];
                let mut a_sum = 0.0f32;
                let mut w_sum = 0.0f32;
                for i in 0..count {
                    let dx = (ux - pts[i * 2]) * aspect_x;
                    let dy = (uy - pts[i * 2 + 1]) * (v / extent);
                    let d2 = dx * dx + dy * dy + 0.008;
                    let wt = match fast_pow {
                        2 => 1.0 / (d2 * d2),
                        1 => 1.0 / (d2 * d2.sqrt()),
                        _ => d2.powf(-sharp),
                    };
                    lab[0] += self.mesh_labs[i][0] * wt;
                    lab[1] += self.mesh_labs[i][1] * wt;
                    lab[2] += self.mesh_labs[i][2] * wt;
                    a_sum += self.mesh_alphas[i] * wt;
                    w_sum += wt;
                }
                let inv = 1.0 / w_sum.max(1e-5);
                let mut rgb = oklab_to_srgb([lab[0] * inv, lab[1] * inv, lab[2] * inv]);
                if f.param_a > 0.0 {
                    let g = tpdf_grain(
                        ((x + h) * self.scale).floor() / f.width.max(1.),
                        ((y + v) * self.scale).floor() / f.width.max(1.),
                        f.seed,
                    ) * f.param_a;
                    for ch in &mut rgb {
                        *ch = sat(*ch + g);
                    }
                }
                (
                    to_color(rgb, (sat(a_sum * inv) * 255.0).round() as u8),
                    sat(inside * f.strength),
                )
            }
            K::LiquidMetal => {
                let mut mask_a = inside;
                if (f.flags & FLAG_MATERIAL_BORDER) != 0 && f.width > 0.0 {
                    mask_a *= sat(0.5 + (d + f.width) * self.scale);
                }
                if mask_a <= 0.0 {
                    return (f.colors[0], 0.0);
                }
                // Two broad waves bend the studio horizon. Analytic slopes avoid
                // three finite-difference height samples for every pixel.
                let base_n = slab_normal(x, y, h, v, r, d, f.param_b, 0.7);
                let phase = f.progress + (f.seed & 255) as f32 * 0.03125;
                let a = 4.6 * u + 1.5 * w + phase;
                let b = 2.4 * u - 3.3 * w - 0.7 * phase;
                let h0 = 0.5 + 0.3 * a.sin() + 0.2 * b.sin();
                let k = f.param_c;
                let n = norm3(
                    base_n[0] - k * (0.64 * a.cos() + 0.22 * b.cos()),
                    base_n[1] - k * (0.21 * a.cos() - 0.31 * b.cos()),
                    base_n[2],
                );
                let ndv = sat(n[2]);
                let rx = 2. * ndv * n[0];
                let ry = 2. * ndv * n[1];
                let edge = 0.016 + 0.24 * f.radius;
                let sky = smoothstep(-edge, edge, 0.09 - ry);
                let window = bell((ry + 0.23 + 0.16 * rx) / (0.095 + edge));
                let strip = bell((rx - 0.58 + 0.24 * ry) / (0.035 + edge));
                let pool = bell((ry - 0.58) / (0.19 + edge));
                let tone = 0.02 + 0.38 * sky + 0.36 * pool + 0.28 * window;
                let light = 0.32 * window + 0.36 * strip + 0.22 * (1. - ndv).powi(3);
                let gloss = 1. - smoothstep(0.18, 0.60, f.radius);
                let broad = 0.34 + 0.42 * tone;
                let mut rgb = mix_rgb(self.c1, self.c0, broad + gloss * (tone - broad));
                for ch in &mut rgb {
                    *ch += light * (0.24 + 0.76 * gloss);
                }
                if f.param_a > 0.0 {
                    let ph = (1.0 - ndv) * 1.6 + h0 * 0.9 + f.progress * 0.25;
                    let spec = [
                        0.5 + 0.5 * (TAU * ph).cos(),
                        0.5 + 0.5 * (TAU * (ph + 0.33)).cos(),
                        0.5 + 0.5 * (TAU * (ph + 0.67)).cos(),
                    ];
                    let amt = f.param_a * (0.35 + 0.65 * (1.0 - ndv));
                    rgb = mix_rgb(
                        rgb,
                        [
                            rgb[0] * 0.65 + spec[0] * 0.55,
                            rgb[1] * 0.65 + spec[1] * 0.55,
                            rgb[2] * 0.65 + spec[2] * 0.55,
                        ],
                        amt,
                    );
                }
                (to_color(rgb, f.colors[0].3), sat(mask_a * f.strength))
            }
            K::Iridescent => {
                let mut mask_a = inside;
                if (f.flags & FLAG_MATERIAL_BORDER) != 0 && f.width > 0.0 {
                    mask_a *= sat(0.5 + (d + f.width) * self.scale);
                }
                if mask_a <= 0.0 {
                    return (f.colors[0], 0.0);
                }
                let n = slab_normal(x, y, h, v, r, d, f.param_b, f.param_c);
                let ndv = sat(n[2]);
                let ph = f.radius
                    + (1.0 - ndv) * 0.54
                    + 0.51 * (u - w)
                    + 0.36 * n[0]
                    + 0.21 * n[1]
                    + f.progress * 0.45;
                let rainbow = [
                    0.5 + 0.5 * (TAU * ph).cos(),
                    0.5 + 0.5 * (TAU * (ph + 0.33)).cos(),
                    0.5 + 0.5 * (TAU * (ph + 0.67)).cos(),
                ];
                let ldir = norm3(-0.35, -0.62, 0.70);
                let hdir = norm3(ldir[0], ldir[1], ldir[2] + 1.0);
                let spec = sat(n[0] * hdir[0] + n[1] * hdir[1] + n[2] * hdir[2]).powf(32.0);
                let fresnel = 0.12 + 0.88 * (1.0 - ndv).powi(3);
                let base_rgb = mix_rgb(self.c0, self.c1, 0.35 * (1.0 - w));
                let blended = mix_rgb(base_rgb, rainbow, f.param_a * (0.56 + 0.44 * fresnel));
                let rgb = [
                    blended[0] + spec * (0.12 + 0.38 * f.param_a),
                    blended[1] + spec * (0.12 + 0.38 * f.param_a),
                    blended[2] + spec * (0.12 + 0.38 * f.param_a),
                ];
                (to_color(rgb, f.colors[0].3), sat(mask_a * f.strength))
            }
            K::Plastic => {
                let mut mask_a = inside;
                if (f.flags & FLAG_MATERIAL_BORDER) != 0 && f.width > 0.0 {
                    mask_a *= sat(0.5 + (d + f.width) * self.scale);
                }
                if mask_a <= 0.0 {
                    return (f.colors[0], 0.0);
                }
                let n = slab_normal(x, y, h, v, r, d, f.param_b, f.param_a);
                let ldir = norm3(-0.35, -0.62, 0.70);
                let hdir = norm3(ldir[0], ldir[1], ldir[2] + 1.0);
                let ndl = sat(n[0] * ldir[0] + n[1] * ldir[1] + n[2] * ldir[2]);
                let ndh = sat(n[0] * hdir[0] + n[1] * hdir[1] + n[2] * hdir[2]);
                let ndv = sat(n[2]);
                let a2 = (f.radius * f.radius).max(0.004);
                let denom = ndh * ndh * (a2 - 1.0) + 1.0;
                let ggx =
                    (a2 / (std::f32::consts::PI * denom * denom).max(0.001)) * 0.22 * f.param_c;
                let fresnel = 0.04 + 0.96 * (1.0 - ndv).powi(5);
                let rim = (1.0 - smoothstep(0.0, 2.2, -d)) * 0.16 * f.param_c;
                let add = ggx + fresnel * 0.32 * f.param_c + rim;
                let diff = 0.54 + 0.52 * ndl;
                let rgb = [
                    self.c0[0] * diff + add,
                    self.c0[1] * diff + add,
                    self.c0[2] * diff + add,
                ];
                (to_color(rgb, f.colors[0].3), sat(mask_a * f.strength))
            }
            K::Sheen => {
                if inside <= 0.0 {
                    return (f.colors[0], 0.0);
                }
                let center = -0.35 + 1.70 * f.progress;
                let s = u + f.param_a * (w - 0.5) - center;
                let band = bell(s / f.width.max(0.04));
                (f.colors[0], sat(inside * band * f.strength))
            }
            K::BorderSpot => {
                if inside <= 0.0 {
                    return (f.colors[0], 0.0);
                }
                let dx = x - (2.0 * h * cx - h);
                let dy = y - (2.0 * v * cy - v);
                let dist = dx.hypot(dy);
                let spot = bell(dist / f.radius.max(1.0));
                let bw = f.width.max(0.75);
                let rim = (1.0 - smoothstep(0.0, bw + 1.0 / self.scale, -d)) * inside;
                let wash = inside * f.param_b * 0.45 * bell(dist / (f.radius * 1.15).max(1.0));
                (f.colors[0], sat(spot * (rim * 1.15 + wash) * f.strength))
            }
        }
    }
}

#[inline]
fn soft_interior_d(qx: f32, qy: f32, d: f32, r: f32, k: f32) -> f32 {
    if qx < 0.0 && qy < 0.0 && k > 0.0 {
        let sx = -qx;
        let sy = -qy;
        let ke = k.min(0.5 * (sx + sy));
        if ke > 0.0 {
            let hs = (ke - (sx - sy).abs()).max(0.0) / ke;
            return -(sx.min(sy) - 0.25 * ke * hs * hs + r);
        }
    }
    d
}

#[cfg(test)]
mod tests {
    use crate::*;
    use lutara_core::{Electric, Glow, Material, Mesh};
    #[test]
    fn corners_seam_soft_falloff_and_clip() {
        for r in [0., 6., 10.] {
            let quarter = (20. - r + 10. - r + std::f32::consts::FRAC_PI_2 * r).max(0.5);
            let s = |x, y| super::perimeter(x, y, 20., 10., r, quarter);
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
        let mut storm_scene = Scene::default();
        storm_scene.rect(
            Rect::new(0, 0, 80, 80),
            Rect::new(0, 0, 80, 80),
            Color::rgb(10, 12, 18),
        );
        storm_scene.accent(b, clip, 9, Electric::storm());
        surface.render(&storm_scene);
        assert!(surface.pixels.pixels()[20 * 80 + 40].blue() > 24);
        assert_eq!(surface.blur_scratch_bytes(), 0);

        // Verify procedural materials render non-empty distinct pixels on CPU without scratch.
        for mat in [
            Material::chrome(),
            Material::iridescent(),
            Material::plastic(Color::rgb(42, 110, 232)),
        ] {
            let mut ms = Scene::default();
            ms.rect(
                Rect::new(0, 0, 80, 80),
                Rect::new(0, 0, 80, 80),
                Color::rgb(12, 14, 18),
            );
            ms.accent(b, clip, 10, mat);
            surface.render(&ms);
            assert_ne!(surface.pixels.pixels()[40 * 80 + 40].red(), 12);
            assert_eq!(surface.blur_scratch_bytes(), 0);
        }
    }
}
