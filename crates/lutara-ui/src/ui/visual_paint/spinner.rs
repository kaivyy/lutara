use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use super::icons::{sd_arc, sd_circle, sd_rbox, sd_ring};
use crate::SpinnerVariant;
use crate::ui::Easing;

/// Rasterize one SDF alpha layer (`0` = static track/core, `1` = primary moving shape,
/// `2` = secondary counter-moving shape) into a `px * px` subpixel anti-aliased mask.
pub(in crate::ui) fn rasterize_spinner_layer(
    variant: SpinnerVariant,
    stroke_q: u8,
    scale: f32,
    px: u16,
    time_ms: Option<u64>,
    layer: u8,
) -> Arc<[u8]> {
    let side = usize::from(px.max(4));
    let s = side as f32;
    let c = (s * 0.5, s * 0.5);
    let mut out = vec![0_u8; side * side];

    let default_stroke = (s * 0.115).clamp(1.5, 4.0 * scale);
    let custom_stroke = if stroke_q > 0 {
        (f32::from(stroke_q) * 0.1 * scale).clamp(1.2, s * 0.30)
    } else {
        default_stroke
    };

    match variant {
        SpinnerVariant::Ring => {
            let half_w = custom_stroke * 0.5;
            let radius = (s * 0.5 - half_w - 1.0).max(2.0);
            let rot = time_ms.map_or(0.0, |t| ((t % 800) as f32 / 800.0) * TAU);
            let a0 = -FRAC_PI_2 + rot;
            let a1 = a0 + FRAC_PI_2;
            for row in 0..side {
                let y = row as f32 + 0.5;
                for col in 0..side {
                    let x = col as f32 + 0.5;
                    let d = if layer == 0 {
                        sd_ring((x, y), c, radius, half_w)
                    } else {
                        sd_arc((x, y), c, radius, a0, a1) - half_w
                    };
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        out[row * side + col] = (cov * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
        SpinnerVariant::Dots => {
            let base_r = (s * 0.125).clamp(1.2, s * 0.16);
            let step_x = (s * 0.30).max(base_r * 2.2);
            let xs = [c.0 - step_x, c.0, c.0 + step_x];
            let weights: [f32; 3] = match time_ms {
                None => [0.95, 0.55, 0.20],
                Some(t) => [0, 1, 2].map(|i| {
                    let phase = ((t + 1100 - i * 160) % 1100) as f32 / 1100.0;
                    if phase < 0.40 {
                        Easing::EaseInOut.sample(phase / 0.40).clamp(0.0, 1.0)
                    } else if phase < 0.80 {
                        (1.0 - Easing::EaseInOut.sample((phase - 0.40) / 0.40)).clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                }),
            };
            let specs = [
                (
                    xs[0],
                    base_r * (0.58 + 0.42 * weights[0]),
                    0.35 + 0.65 * weights[0],
                ),
                (
                    xs[1],
                    base_r * (0.58 + 0.42 * weights[1]),
                    0.35 + 0.65 * weights[1],
                ),
                (
                    xs[2],
                    base_r * (0.58 + 0.42 * weights[2]),
                    0.35 + 0.65 * weights[2],
                ),
            ];
            for row in 0..side {
                let y = row as f32 + 0.5;
                for col in 0..side {
                    let x = col as f32 + 0.5;
                    let mut best = 0.0_f32;
                    for (dx, rad, op) in specs {
                        let d = sd_circle((x, y), (dx, c.1), rad);
                        let cov = (0.5 - d).clamp(0.0, 1.0) * op;
                        best = best.max(cov);
                    }
                    if best > 0.0 {
                        out[row * side + col] = (best * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
        SpinnerVariant::Bars => {
            let bar_w = if stroke_q > 0 {
                custom_stroke.clamp(1.3, s * 0.17)
            } else {
                (s * 0.125).clamp(1.6, 3.6 * scale)
            };
            let half_w = bar_w * 0.5;
            let step_x = s * 0.22;
            let start_x = c.0 - 1.5 * step_x;
            let max_hh = (s * 0.38).max(2.5);
            let weights: [f32; 4] = match time_ms {
                None => [0.35, 0.92, 0.62, 0.42],
                Some(t) => [0, 1, 2, 3].map(|i| {
                    let phase = ((t + 900 - i * 120) % 900) as f32 / 900.0;
                    0.5 - 0.5 * (phase * TAU).cos()
                }),
            };
            for row in 0..side {
                let y = row as f32 + 0.5;
                for col in 0..side {
                    let x = col as f32 + 0.5;
                    let mut best = 0.0_f32;
                    for (i, w) in weights.into_iter().enumerate() {
                        let bx = start_x + (i as f32) * step_x;
                        let hh = max_hh * (0.35 + 0.65 * w);
                        let d = sd_rbox((x, y), (bx, c.1), (half_w, hh), half_w.min(hh));
                        let op = 0.55 + 0.45 * w;
                        best = best.max((0.5 - d).clamp(0.0, 1.0) * op);
                    }
                    if best > 0.0 {
                        out[row * side + col] = (best * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
        SpinnerVariant::Orbit => {
            let core_r = (s * 0.19).clamp(1.6, s * 0.22);
            let sat1_r = (s * 0.12).clamp(1.3, s * 0.15);
            let orbit1_r = (s * 0.5 - sat1_r - 1.0).max(core_r + sat1_r + 1.2);
            let sat2_r = (s * 0.095).clamp(1.1, s * 0.13);
            let orbit2_r = (orbit1_r * 0.80).max(core_r + sat2_r + 0.8);
            let (center, rad) = match layer {
                0 => (c, core_r),
                1 => {
                    let theta = match time_ms {
                        None => -FRAC_PI_2,
                        Some(t) => {
                            let u = (t % 1200) as f32 / 1200.0;
                            let curve = Easing::cubic_bezier(0.6, 0.1, 0.4, 0.9);
                            -FRAC_PI_2 + curve.sample(u) * TAU
                        }
                    };
                    (
                        (c.0 + orbit1_r * theta.cos(), c.1 + orbit1_r * theta.sin()),
                        sat1_r,
                    )
                }
                _ => {
                    let theta = match time_ms {
                        None => FRAC_PI_2,
                        Some(t) => FRAC_PI_2 - ((t % 1800) as f32 / 1800.0) * TAU,
                    };
                    (
                        (c.0 + orbit2_r * theta.cos(), c.1 + orbit2_r * theta.sin()),
                        sat2_r,
                    )
                }
            };
            for row in 0..side {
                let y = row as f32 + 0.5;
                for col in 0..side {
                    let x = col as f32 + 0.5;
                    let d = sd_circle((x, y), center, rad);
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        out[row * side + col] = (cov * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
        SpinnerVariant::DualRing => {
            let stroke_out = if stroke_q > 0 {
                custom_stroke
            } else {
                (s * 0.105).clamp(1.4, 3.2 * scale)
            };
            let hw_out = stroke_out * 0.5;
            let r_out = (s * 0.5 - hw_out - 1.0).max(3.5);
            let hw_in = ((stroke_out * 0.80).max(1.2)) * 0.5;
            let r_in = (r_out * 0.48).max(2.0);
            let rot_out = time_ms.map_or(0.0, |t| ((t % 1000) as f32 / 1000.0) * TAU);
            let a0_out = -FRAC_PI_2 + rot_out;
            let a1_out = a0_out + FRAC_PI_2;
            let swing = time_ms.map_or(0.0, |t| {
                let u = (t % 1600) as f32 / 1600.0;
                0.5 - 0.5 * (u * TAU).cos()
            });
            let a0_in = PI + swing.clamp(0.0, 1.0) * 140.0_f32.to_radians();
            let a1_in = a0_in + FRAC_PI_2;
            for row in 0..side {
                let y = row as f32 + 0.5;
                for col in 0..side {
                    let x = col as f32 + 0.5;
                    let d = match layer {
                        0 => sd_ring((x, y), c, r_out, hw_out),
                        1 => sd_arc((x, y), c, r_out, a0_out, a1_out) - hw_out,
                        _ => sd_arc((x, y), c, r_in, a0_in, a1_in) - hw_in,
                    };
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        out[row * side + col] = (cov * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
    }
    out.into()
}
