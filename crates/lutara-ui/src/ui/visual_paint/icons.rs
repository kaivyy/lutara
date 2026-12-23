use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::{AnalyticPrim, Subpath};
use crate::{FillRule, IconKind, IconStyle, LineCap, VectorIcon, VectorOp, VectorPaint};

pub(super) fn rasterize_vector_icon(icon: &VectorIcon, style: IconStyle, side: usize) -> Vec<u8> {
    let [vx, vy, vw, vh] = icon.view_box_rect();
    let v_max = vw.max(vh).max(1e-3);
    let cx = vx + vw * 0.5;
    let cy = vy + vh * 0.5;
    let (subpaths, prims) = flatten_vector_ops(icon.ops());

    let paint = match (icon.paint_mode(), style.stroke_width) {
        (VectorPaint::Stroke { cap, .. }, Some(w)) => VectorPaint::Stroke { width: w, cap },
        (VectorPaint::FillAndStroke { rule, cap, .. }, Some(w)) => VectorPaint::FillAndStroke {
            rule,
            width: w,
            cap,
        },
        (p, _) => p,
    };

    let (sin_r, cos_r) = (-style.rotation_deg.to_radians()).sin_cos();
    let inv_scale = 1.0 / style.scale.clamp(0.25, 2.0);
    let to_px = side as f32 / (v_max * inv_scale);
    let step = v_max / side as f32;

    let mut out = vec![0_u8; side * side];
    for row in 0..side {
        let dy_raw = ((row as f32 + 0.5) * step - v_max * 0.5) * inv_scale;
        for col in 0..side {
            let dx_raw = ((col as f32 + 0.5) * step - v_max * 0.5) * inv_scale;
            let p = (
                cx + dx_raw * cos_r - dy_raw * sin_r,
                cy + dx_raw * sin_r + dy_raw * cos_r,
            );
            let d = eval_vector_sdf(p, &subpaths, &prims, paint);
            let cov = (0.5 - d * to_px).clamp(0.0, 1.0);
            out[row * side + col] = (cov * 255.0 + 0.5) as u8;
        }
    }
    out
}

fn eval_vector_sdf(
    p: (f32, f32),
    subpaths: &[Subpath],
    prims: &[AnalyticPrim],
    paint: VectorPaint,
) -> f32 {
    let stroke_sdf = |half_w: f32, cap: LineCap| -> f32 {
        let mut d = f32::INFINITY;
        for sp in subpaths {
            if sp.pts.len() == 1 {
                d = d.min((p.0 - sp.pts[0].0).hypot(p.1 - sp.pts[0].1) - half_w);
                continue;
            }
            let seg_count = if sp.closed {
                sp.pts.len()
            } else {
                sp.pts.len().saturating_sub(1)
            };
            for i in 0..seg_count {
                let a = sp.pts[i];
                let b = sp.pts[(i + 1) % sp.pts.len()];
                let is_open_start = !sp.closed && i == 0;
                let is_open_end = !sp.closed && i + 1 == seg_count;
                let seg_d = match cap {
                    LineCap::Round => sd_seg(p, a, b) - half_w,
                    LineCap::Butt if is_open_start || is_open_end => {
                        sd_capsule_butt(p, a, b, half_w, is_open_start, is_open_end)
                    }
                    LineCap::Square if is_open_start || is_open_end => {
                        sd_capsule_square(p, a, b, half_w, is_open_start, is_open_end)
                    }
                    _ => sd_seg(p, a, b) - half_w,
                };
                d = d.min(seg_d);
            }
        }
        for prim in prims {
            let pd = match *prim {
                AnalyticPrim::Circle { cx, cy, r } => sd_ring(p, (cx, cy), r, half_w),
                AnalyticPrim::RRect { cx, cy, hx, hy, r } => {
                    sd_rbox(p, (cx, cy), (hx, hy), r).abs() - half_w
                }
            };
            d = d.min(pd);
        }
        d
    };

    let fill_sdf = |rule: FillRule| -> f32 {
        let mut min_dist = f32::INFINITY;
        let mut winding: i32 = 0;
        let mut even_odd = false;
        for sp in subpaths {
            if sp.pts.len() < 3 {
                continue;
            }
            for i in 0..sp.pts.len() {
                let a = sp.pts[i];
                let b = sp.pts[(i + 1) % sp.pts.len()];
                min_dist = min_dist.min(sd_seg(p, a, b));
                let cond_a = a.1 <= p.1;
                let cond_b = b.1 <= p.1;
                if cond_a != cond_b {
                    let cross = (b.0 - a.0) * (p.1 - a.1) - (p.0 - a.0) * (b.1 - a.1);
                    if cond_a && cross > 0.0 {
                        winding += 1;
                    } else if !cond_a && cross < 0.0 {
                        winding -= 1;
                    }
                    let ix = a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    if p.0 < ix {
                        even_odd = !even_odd;
                    }
                }
            }
        }
        let inside_path = match rule {
            FillRule::NonZero => winding != 0,
            FillRule::EvenOdd => even_odd,
        };
        let mut d = if min_dist.is_finite() {
            if inside_path { -min_dist } else { min_dist }
        } else {
            f32::INFINITY
        };
        for prim in prims {
            let pd = match *prim {
                AnalyticPrim::Circle { cx, cy, r } => sd_circle(p, (cx, cy), r),
                AnalyticPrim::RRect { cx, cy, hx, hy, r } => sd_rbox(p, (cx, cy), (hx, hy), r),
            };
            d = match rule {
                FillRule::NonZero => d.min(pd),
                FillRule::EvenOdd => {
                    if d < 0.0 && pd < 0.0 {
                        (-d).min(-pd)
                    } else {
                        d.min(pd)
                    }
                }
            };
        }
        d
    };

    match paint {
        VectorPaint::Stroke { width, cap } => stroke_sdf(width * 0.5, cap),
        VectorPaint::Fill(rule) => fill_sdf(rule),
        VectorPaint::FillAndStroke { rule, width, cap } => {
            fill_sdf(rule).min(stroke_sdf(width * 0.5, cap))
        }
    }
}

fn sd_capsule_butt(
    p: (f32, f32),
    a: (f32, f32),
    b: (f32, f32),
    half_w: f32,
    clip_a: bool,
    clip_b: bool,
) -> f32 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = dx.hypot(dy);
    if len <= 1e-5 {
        return (p.0 - a.0).hypot(p.1 - a.1) - half_w;
    }
    let ux = dx / len;
    let uy = dy / len;
    let rx = p.0 - a.0;
    let ry = p.1 - a.1;
    let along = rx * ux + ry * uy;
    let perp = (rx * -uy + ry * ux).abs();
    let d_round = sd_seg(p, a, b) - half_w;
    let mut d = d_round;
    if clip_a && along < 0.0 {
        d = (-along).hypot((perp - half_w).max(0.0));
    }
    if clip_b && along > len {
        d = (along - len).hypot((perp - half_w).max(0.0));
    }
    d
}

fn sd_capsule_square(
    p: (f32, f32),
    a: (f32, f32),
    b: (f32, f32),
    half_w: f32,
    ext_a: bool,
    ext_b: bool,
) -> f32 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = dx.hypot(dy);
    if len <= 1e-5 {
        return (p.0 - a.0).abs().max((p.1 - a.1).abs()) - half_w;
    }
    let ux = dx / len;
    let uy = dy / len;
    let na = if ext_a {
        (a.0 - ux * half_w, a.1 - uy * half_w)
    } else {
        a
    };
    let nb = if ext_b {
        (b.0 + ux * half_w, b.1 + uy * half_w)
    } else {
        b
    };
    sd_capsule_butt(p, na, nb, half_w, ext_a, ext_b)
}

fn flatten_vector_ops(ops: &[VectorOp]) -> (Vec<Subpath>, Vec<AnalyticPrim>) {
    let mut subpaths: Vec<Subpath> = Vec::new();
    let mut prims: Vec<AnalyticPrim> = Vec::new();
    let mut cur = (0.0_f32, 0.0_f32);

    let finish_subpath = |subpaths: &mut Vec<Subpath>, pts: &mut Vec<(f32, f32)>, closed: bool| {
        if !pts.is_empty() {
            subpaths.push(Subpath {
                pts: std::mem::take(pts),
                closed,
            });
        }
    };
    let mut pts: Vec<(f32, f32)> = Vec::new();

    for &op in ops {
        match op {
            VectorOp::MoveTo([x, y]) => {
                finish_subpath(&mut subpaths, &mut pts, false);
                cur = (x, y);
                pts.push(cur);
            }
            VectorOp::LineTo([x, y]) => {
                if pts.is_empty() {
                    pts.push(cur);
                }
                cur = (x, y);
                pts.push(cur);
            }
            VectorOp::QuadTo { ctrl, to } => {
                if pts.is_empty() {
                    pts.push(cur);
                }
                let p0 = cur;
                let p1 = (ctrl[0], ctrl[1]);
                let p2 = (to[0], to[1]);
                const N: usize = 10;
                for i in 1..=N {
                    let t = i as f32 / N as f32;
                    let mt = 1.0 - t;
                    let x = mt * mt * p0.0 + 2.0 * mt * t * p1.0 + t * t * p2.0;
                    let y = mt * mt * p0.1 + 2.0 * mt * t * p1.1 + t * t * p2.1;
                    pts.push((x, y));
                }
                cur = p2;
            }
            VectorOp::CubicTo { c1, c2, to } => {
                if pts.is_empty() {
                    pts.push(cur);
                }
                let p0 = cur;
                let p1 = (c1[0], c1[1]);
                let p2 = (c2[0], c2[1]);
                let p3 = (to[0], to[1]);
                const N: usize = 14;
                for i in 1..=N {
                    let t = i as f32 / N as f32;
                    let mt = 1.0 - t;
                    let mt2 = mt * mt;
                    let t2 = t * t;
                    let x = mt2 * mt * p0.0
                        + 3.0 * mt2 * t * p1.0
                        + 3.0 * mt * t2 * p2.0
                        + t2 * t * p3.0;
                    let y = mt2 * mt * p0.1
                        + 3.0 * mt2 * t * p1.1
                        + 3.0 * mt * t2 * p2.1
                        + t2 * t * p3.1;
                    pts.push((x, y));
                }
                cur = p3;
            }
            VectorOp::ArcTo {
                rx,
                ry,
                x_rot_deg,
                large_arc,
                sweep,
                to,
            } => {
                if pts.is_empty() {
                    pts.push(cur);
                }
                flatten_svg_arc(
                    cur,
                    (to[0], to[1]),
                    rx,
                    ry,
                    x_rot_deg,
                    large_arc,
                    sweep,
                    &mut pts,
                );
                cur = (to[0], to[1]);
            }
            VectorOp::Circle { cx, cy, r } => {
                prims.push(AnalyticPrim::Circle { cx, cy, r });
            }
            VectorOp::RoundedRect { x, y, w, h, r } => {
                let hx = w * 0.5;
                let hy = h * 0.5;
                prims.push(AnalyticPrim::RRect {
                    cx: x + hx,
                    cy: y + hy,
                    hx,
                    hy,
                    r: r.min(hx).min(hy),
                });
            }
            VectorOp::Close => {
                if let Some(&first) = pts.first() {
                    cur = first;
                }
                finish_subpath(&mut subpaths, &mut pts, true);
            }
        }
    }
    finish_subpath(&mut subpaths, &mut pts, false);
    (subpaths, prims)
}

#[allow(clippy::too_many_arguments)]
fn flatten_svg_arc(
    from: (f32, f32),
    to: (f32, f32),
    mut rx: f32,
    mut ry: f32,
    x_rot_deg: f32,
    large_arc: bool,
    sweep: bool,
    out: &mut Vec<(f32, f32)>,
) {
    if (from.0 - to.0).abs() < 1e-5 && (from.1 - to.1).abs() < 1e-5 {
        return;
    }
    rx = rx.abs();
    ry = ry.abs();
    if rx < 1e-5 || ry < 1e-5 {
        out.push(to);
        return;
    }
    let phi = x_rot_deg.to_radians();
    let (sin_p, cos_p) = phi.sin_cos();
    let dx = (from.0 - to.0) * 0.5;
    let dy = (from.1 - to.1) * 0.5;
    let x1p = cos_p * dx + sin_p * dy;
    let y1p = -sin_p * dx + cos_p * dy;

    let lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lam > 1.0 {
        let s = lam.sqrt();
        rx *= s;
        ry *= s;
    }

    let rx2 = rx * rx;
    let ry2 = ry * ry;
    let x1p2 = x1p * x1p;
    let y1p2 = y1p * y1p;
    let num = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
    let den = (rx2 * y1p2 + ry2 * x1p2).max(1e-8);
    let sign = if large_arc == sweep { -1.0 } else { 1.0 };
    let coef = sign * (num / den).sqrt();
    let cxp = coef * (rx * y1p / ry);
    let cyp = coef * (-ry * x1p / rx);

    let cx = cos_p * cxp - sin_p * cyp + (from.0 + to.0) * 0.5;
    let cy = sin_p * cxp + cos_p * cyp + (from.1 + to.1) * 0.5;

    let angle = |ux: f32, uy: f32, vx: f32, vy: f32| -> f32 {
        let dot = ux * vx + uy * vy;
        let det = ux * vy - uy * vx;
        det.atan2(dot)
    };
    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;
    let theta1 = angle(1.0, 0.0, ux, uy);
    let mut dtheta = angle(ux, uy, vx, vy);
    if !sweep && dtheta > 0.0 {
        dtheta -= TAU;
    } else if sweep && dtheta < 0.0 {
        dtheta += TAU;
    }

    let segs = ((dtheta.abs() / (PI / 8.0)).ceil() as usize).clamp(4, 24);
    for i in 1..=segs {
        let t = theta1 + dtheta * (i as f32 / segs as f32);
        let (st, ct) = t.sin_cos();
        let ex = rx * ct;
        let ey = ry * st;
        out.push((cx + cos_p * ex - sin_p * ey, cy + sin_p * ex + cos_p * ey));
    }
}

pub(super) fn rasterize_icon(kind: IconKind, side: usize) -> Vec<u8> {
    let mut out = vec![0_u8; side * side];
    let step = 24.0 / side as f32;
    let to_px = side as f32 / 24.0;
    for row in 0..side {
        let v = (row as f32 + 0.5) * step;
        for col in 0..side {
            let u = (col as f32 + 0.5) * step;
            let d_vb = icon_sdf(kind, (u, v));
            let cov = (0.5 - d_vb * to_px).clamp(0.0, 1.0);
            out[row * side + col] = (cov * 255.0 + 0.5) as u8;
        }
    }
    out
}

pub(super) fn rasterize_icon_styled(kind: IconKind, style: IconStyle, side: usize) -> Vec<u8> {
    let mut out = vec![0_u8; side * side];
    let step = 24.0 / side as f32;
    let inv_scale = 1.0 / style.scale.clamp(0.25, 2.0);
    let to_px = side as f32 / (24.0 * inv_scale);
    let (sin_r, cos_r) = (-style.rotation_deg.to_radians()).sin_cos();
    let stroke_delta = style
        .stroke_width
        .map_or(0.0, |w| (w.clamp(0.5, 6.0) - 2.3) * 0.5);
    for row in 0..side {
        let dy = ((row as f32 + 0.5) * step - 12.0) * inv_scale;
        for col in 0..side {
            let dx = ((col as f32 + 0.5) * step - 12.0) * inv_scale;
            let u = 12.0 + dx * cos_r - dy * sin_r;
            let v = 12.0 + dx * sin_r + dy * cos_r;
            let d_vb = icon_sdf(kind, (u, v)) - stroke_delta;
            let cov = (0.5 - d_vb * to_px).clamp(0.0, 1.0);
            out[row * side + col] = (cov * 255.0 + 0.5) as u8;
        }
    }
    out
}

fn sd_star5(p: (f32, f32), c: (f32, f32), outer_r: f32, inner_r: f32) -> f32 {
    let mut verts = [(0.0_f32, 0.0_f32); 10];
    for (i, v) in verts.iter_mut().enumerate() {
        let ang = -FRAC_PI_2 + (i as f32) * (TAU / 10.0);
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        *v = (c.0 + r * ang.cos(), c.1 + r * ang.sin());
    }
    let mut min_d = f32::INFINITY;
    let mut inside = false;
    for i in 0..10 {
        let a = verts[i];
        let b = verts[(i + 1) % 10];
        min_d = min_d.min(sd_seg(p, a, b));
        let cond_a = a.1 <= p.1;
        let cond_b = b.1 <= p.1;
        if cond_a != cond_b {
            let ix = a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1);
            if p.0 < ix {
                inside = !inside;
            }
        }
    }
    if inside { -min_d } else { min_d }
}

#[inline]
pub(super) fn sd_seg(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 1e-6 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - (a.0 + dx * t)).hypot(p.1 - (a.1 + dy * t))
}

#[inline]
pub(super) fn sd_circle(p: (f32, f32), c: (f32, f32), r: f32) -> f32 {
    (p.0 - c.0).hypot(p.1 - c.1) - r
}

#[inline]
pub(super) fn sd_ring(p: (f32, f32), c: (f32, f32), r: f32, half_w: f32) -> f32 {
    ((p.0 - c.0).hypot(p.1 - c.1) - r).abs() - half_w
}

#[inline]
pub(super) fn sd_arc(p: (f32, f32), c: (f32, f32), r: f32, a0: f32, a1: f32) -> f32 {
    let (dx, dy) = (p.0 - c.0, p.1 - c.1);
    let rel = (dy.atan2(dx) - a0).rem_euclid(TAU);
    if rel <= a1 - a0 {
        (dx.hypot(dy) - r).abs()
    } else {
        let p0 = (c.0 + r * a0.cos(), c.1 + r * a0.sin());
        let p1 = (c.0 + r * a1.cos(), c.1 + r * a1.sin());
        (p.0 - p0.0)
            .hypot(p.1 - p0.1)
            .min((p.0 - p1.0).hypot(p.1 - p1.1))
    }
}

#[inline]
pub(super) fn sd_rbox(p: (f32, f32), c: (f32, f32), half: (f32, f32), rad: f32) -> f32 {
    let qx = (p.0 - c.0).abs() - (half.0 - rad);
    let qy = (p.1 - c.1).abs() - (half.1 - rad);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rad
}

#[inline]
fn sd_tri(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    let e0 = (b.0 - a.0, b.1 - a.1);
    let e1 = (c.0 - b.0, c.1 - b.1);
    let e2 = (a.0 - c.0, a.1 - c.1);
    let v0 = (p.0 - a.0, p.1 - a.1);
    let v1 = (p.0 - b.0, p.1 - b.1);
    let v2 = (p.0 - c.0, p.1 - c.1);
    let d = sd_seg(p, a, b).min(sd_seg(p, b, c)).min(sd_seg(p, c, a));
    let s = (e0.0 * e2.1 - e0.1 * e2.0).signum();
    let c0 = s * (v0.0 * e0.1 - v0.1 * e0.0);
    let c1 = s * (v1.0 * e1.1 - v1.1 * e1.0);
    let c2 = s * (v2.0 * e2.1 - v2.1 * e2.0);
    if c0 >= 0.0 && c1 >= 0.0 && c2 >= 0.0 {
        -d
    } else {
        d
    }
}

fn sd_poly(p: (f32, f32), pts: &[(f32, f32)], closed: bool) -> f32 {
    let mut d = f32::INFINITY;
    for w in pts.windows(2) {
        d = d.min(sd_seg(p, w[0], w[1]));
    }
    if closed && pts.len() >= 2 {
        d = d.min(sd_seg(p, pts[pts.len() - 1], pts[0]));
    }
    d
}

fn eye_sdf(p: (f32, f32)) -> f32 {
    // Symmetric almond formed by two circular arcs meeting at (2.5, 12) and (21.5, 12).
    const R: f32 = 10.5208;
    const DY: f32 = 4.5208;
    const HALF_ANG: f32 = 1.1268;
    let upper = sd_arc(
        p,
        (12.0, 12.0 + DY),
        R,
        -FRAC_PI_2 - HALF_ANG,
        -FRAC_PI_2 + HALF_ANG,
    );
    let lower = sd_arc(
        p,
        (12.0, 12.0 - DY),
        R,
        FRAC_PI_2 - HALF_ANG,
        FRAC_PI_2 + HALF_ANG,
    );
    let rim = upper.min(lower) - 1.15;
    let pupil = sd_circle(p, (12.0, 12.0), 2.75);
    rim.min(pupil)
}

fn reset_arc_sdf(p: (f32, f32)) -> f32 {
    // Counter-clockwise 265° open circular arrow with crisp top-left arrowhead.
    let c = (12.0, 12.4);
    let r = 6.7;
    let arc = sd_arc(p, c, r, -2.30, 2.25);
    let tip = (c.0 + r * (-2.30_f32).cos(), c.1 + r * (-2.30_f32).sin());
    let head = sd_seg(p, (tip.0, tip.1 - 3.9), tip).min(sd_seg(p, tip, (tip.0 + 3.9, tip.1)));
    arc.min(head) - 1.25
}

fn icon_sdf(kind: IconKind, p: (f32, f32)) -> f32 {
    match kind {
        IconKind::Close => {
            sd_seg(p, (5.8, 5.8), (18.2, 18.2)).min(sd_seg(p, (18.2, 5.8), (5.8, 18.2))) - 1.35
        }
        IconKind::Plus => {
            sd_seg(p, (12.0, 4.8), (12.0, 19.2)).min(sd_seg(p, (4.8, 12.0), (19.2, 12.0))) - 1.35
        }
        IconKind::Minus => sd_seg(p, (4.8, 12.0), (19.2, 12.0)) - 1.35,
        IconKind::Check => {
            sd_seg(p, (4.4, 12.6), (9.4, 17.6)).min(sd_seg(p, (9.4, 17.6), (19.6, 6.4))) - 1.35
        }
        IconKind::ChevronDown => {
            sd_seg(p, (5.5, 9.0), (12.0, 15.5)).min(sd_seg(p, (12.0, 15.5), (18.5, 9.0))) - 1.35
        }
        IconKind::ChevronRight => {
            sd_seg(p, (9.0, 5.5), (15.5, 12.0)).min(sd_seg(p, (15.5, 12.0), (9.0, 18.5))) - 1.35
        }
        IconKind::ChevronLeft => {
            sd_seg(p, (15.0, 5.5), (8.5, 12.0)).min(sd_seg(p, (8.5, 12.0), (15.0, 18.5))) - 1.35
        }
        IconKind::ChevronUp => {
            sd_seg(p, (5.5, 15.0), (12.0, 8.5)).min(sd_seg(p, (12.0, 8.5), (18.5, 15.0))) - 1.35
        }
        IconKind::Play => sd_tri(p, (7.4, 5.4), (18.8, 12.0), (7.4, 18.6)) - 0.9,
        IconKind::Pause => {
            sd_rbox(p, (8.0, 12.0), (2.2, 7.0), 1.1).min(sd_rbox(p, (16.0, 12.0), (2.2, 7.0), 1.1))
        }
        IconKind::Search => {
            sd_ring(p, (10.3, 10.3), 6.1, 1.25).min(sd_seg(p, (14.8, 14.8), (19.8, 19.8)) - 1.35)
        }
        IconKind::Eye => eye_sdf(p),
        IconKind::EyeOff => {
            let eye = eye_sdf(p);
            let slash = sd_seg(p, (3.6, 3.6), (20.4, 20.4));
            eye.max(2.35 - slash).min(slash - 1.25)
        }
        IconKind::Lock => {
            let body = sd_rbox(p, (12.0, 15.8), (7.1, 4.7), 2.0).abs() - 1.15;
            let shackle = sd_seg(p, (8.2, 11.1), (8.2, 7.4))
                .min(sd_seg(p, (15.8, 11.1), (15.8, 7.4)))
                .min(sd_arc(p, (12.0, 7.4), 3.8, -PI, 0.0))
                - 1.15;
            let keyhole = sd_circle(p, (12.0, 15.8), 1.5);
            body.min(shackle).min(keyhole)
        }
        IconKind::Unlock => {
            let body = sd_rbox(p, (12.0, 15.8), (7.1, 4.7), 2.0).abs() - 1.15;
            let shackle =
                sd_seg(p, (8.2, 11.1), (8.2, 7.4)).min(sd_arc(p, (12.0, 7.4), 3.8, -PI, -0.35))
                    - 1.15;
            let keyhole = sd_circle(p, (12.0, 15.8), 1.5);
            body.min(shackle).min(keyhole)
        }
        IconKind::Reset => reset_arc_sdf(p),
        IconKind::Rotate => reset_arc_sdf((24.0 - p.0, p.1)),
        IconKind::Move => {
            let shafts =
                sd_seg(p, (12.0, 3.8), (12.0, 20.2)).min(sd_seg(p, (3.8, 12.0), (20.2, 12.0)));
            let top = sd_poly(p, &[(9.2, 6.6), (12.0, 3.8), (14.8, 6.6)], false);
            let bot = sd_poly(p, &[(9.2, 17.4), (12.0, 20.2), (14.8, 17.4)], false);
            let left = sd_poly(p, &[(6.6, 9.2), (3.8, 12.0), (6.6, 14.8)], false);
            let right = sd_poly(p, &[(17.4, 9.2), (20.2, 12.0), (17.4, 14.8)], false);
            shafts.min(top).min(bot).min(left).min(right) - 1.12
        }
        IconKind::Scale => {
            let diag = sd_seg(p, (5.2, 18.8), (18.8, 5.2));
            let tr = sd_poly(p, &[(13.2, 5.2), (18.8, 5.2), (18.8, 10.8)], false);
            let bl = sd_poly(p, &[(10.8, 18.8), (5.2, 18.8), (5.2, 13.2)], false);
            diag.min(tr).min(bl) - 1.25
        }
        IconKind::Magnet => {
            let u = sd_seg(p, (6.2, 4.6), (6.2, 13.4))
                .min(sd_seg(p, (17.8, 4.6), (17.8, 13.4)))
                .min(sd_arc(p, (12.0, 13.4), 5.8, 0.0, PI))
                - 1.6;
            // Clean pole-tip notch separating magnet tips from the U body.
            let notch = (p.1 - 8.2).abs() - 0.85;
            u.max(-notch)
        }
        IconKind::Spark => {
            let ax = (p.0 - 12.0).abs();
            let ay = (p.1 - 12.0).abs();
            let r = 9.0;
            let star = (r - (ax - r).hypot(ay - r)).max(ax - r).max(ay - r) - 0.35;
            star
        }
        IconKind::Grid => {
            let mut d = f32::INFINITY;
            for cy in [7.2, 16.8] {
                for cx in [7.2, 16.8] {
                    d = d.min(sd_rbox(p, (cx, cy), (3.1, 3.1), 1.1).abs() - 1.1);
                }
            }
            d
        }
        IconKind::Folder => {
            sd_poly(
                p,
                &[
                    (3.5, 6.2),
                    (9.4, 6.2),
                    (11.6, 8.6),
                    (20.5, 8.6),
                    (20.5, 18.6),
                    (3.5, 18.6),
                ],
                true,
            ) - 1.18
        }
        IconKind::File => {
            let outer = sd_poly(
                p,
                &[
                    (5.5, 3.2),
                    (14.0, 3.2),
                    (18.5, 7.7),
                    (18.5, 20.8),
                    (5.5, 20.8),
                ],
                true,
            );
            let fold = sd_poly(p, &[(14.0, 3.2), (14.0, 7.7), (18.5, 7.7)], false);
            let l1 = sd_seg(p, (9.0, 12.6), (15.0, 12.6));
            let l2 = sd_seg(p, (9.0, 16.2), (13.6, 16.2));
            outer.min(fold).min(l1).min(l2) - 1.12
        }
        IconKind::Layers => {
            let top = sd_poly(
                p,
                &[(12.0, 3.6), (20.4, 8.0), (12.0, 12.4), (3.6, 8.0)],
                true,
            );
            let mid = sd_poly(p, &[(3.6, 12.2), (12.0, 16.6), (20.4, 12.2)], false);
            let bot = sd_poly(p, &[(3.6, 16.2), (12.0, 20.6), (20.4, 16.2)], false);
            top.min(mid).min(bot) - 1.1
        }
        IconKind::Sliders => {
            let top_track =
                sd_seg(p, (3.4, 7.5), (5.8, 7.5)).min(sd_seg(p, (11.2, 7.5), (20.6, 7.5))) - 1.1;
            let top_knob = sd_ring(p, (8.5, 7.5), 2.7, 1.15);
            let bot_track =
                sd_seg(p, (3.4, 16.5), (12.8, 16.5)).min(sd_seg(p, (18.2, 16.5), (20.6, 16.5)))
                    - 1.1;
            let bot_knob = sd_ring(p, (15.5, 16.5), 2.7, 1.15);
            top_track.min(top_knob).min(bot_track).min(bot_knob)
        }
        IconKind::Cube => {
            let top = (12.0, 3.2);
            let tr = (19.6, 7.6);
            let br = (19.6, 16.4);
            let bot = (12.0, 20.8);
            let bl = (4.4, 16.4);
            let tl = (4.4, 7.6);
            let hex = sd_poly(p, &[top, tr, br, bot, bl, tl], true);
            let inner = sd_seg(p, (12.0, 12.0), tr)
                .min(sd_seg(p, (12.0, 12.0), tl))
                .min(sd_seg(p, (12.0, 12.0), bot));
            hex.min(inner) - 1.12
        }
        IconKind::Nodes => {
            let n1 = (5.8, 6.2);
            let n2 = (5.8, 17.8);
            let n3 = (18.2, 12.0);
            let c1 = sd_ring(p, n1, 2.7, 1.12);
            let c2 = sd_ring(p, n2, 2.7, 1.12);
            let c3 = sd_ring(p, n3, 2.7, 1.12);
            let inside_nodes = sd_circle(p, n1, 2.7)
                .min(sd_circle(p, n2, 2.7))
                .min(sd_circle(p, n3, 2.7));
            let edges = (sd_seg(p, n1, n3).min(sd_seg(p, n2, n3)) - 1.1).max(-inside_nodes);
            c1.min(c2).min(c3).min(edges)
        }
        IconKind::Star => sd_star5(p, (12.0, 12.35), 8.2, 3.65) - 0.55,
        IconKind::StarOutline => sd_star5(p, (12.0, 12.35), 8.0, 3.55).abs() - 1.05,
        IconKind::Copy => {
            let front_fill = sd_rbox(p, (14.2, 14.2), (4.6, 5.0), 1.6);
            let front = front_fill.abs() - 1.12;
            let back =
                (sd_rbox(p, (9.8, 9.8), (4.6, 5.0), 1.6).abs() - 1.12).max(-(front_fill - 1.12));
            front.min(back)
        }
        IconKind::Info => {
            let ring = sd_ring(p, (12.0, 12.0), 8.4, 1.15);
            let stem = sd_seg(p, (12.0, 11.3), (12.0, 16.0)) - 1.15;
            let dot = sd_circle(p, (12.0, 8.1), 1.18);
            ring.min(stem).min(dot)
        }
        IconKind::CheckCircle => {
            let ring = sd_ring(p, (12.0, 12.0), 8.4, 1.15);
            let chk =
                sd_seg(p, (8.3, 12.2), (10.8, 14.7)).min(sd_seg(p, (10.8, 14.7), (15.8, 9.4)))
                    - 1.15;
            ring.min(chk)
        }
        IconKind::AlertTriangle => {
            let tri = (sd_tri(p, (12.0, 4.6), (20.0, 18.6), (4.0, 18.6)) - 1.0).abs() - 1.1;
            let stem = sd_seg(p, (12.0, 9.6), (12.0, 13.4)) - 1.05;
            let dot = sd_circle(p, (12.0, 16.0), 1.05);
            tri.min(stem).min(dot)
        }
        IconKind::AlertCircle => {
            let ring = sd_ring(p, (12.0, 12.0), 8.4, 1.15);
            let stem = sd_seg(p, (12.0, 7.8), (12.0, 12.6)) - 1.12;
            let dot = sd_circle(p, (12.0, 15.8), 1.12);
            ring.min(stem).min(dot)
        }
        IconKind::Calendar => {
            let frame = sd_rbox(p, (12.0, 13.2), (7.6, 6.5), 1.8).abs() - 1.12;
            let bar = sd_seg(p, (4.4, 10.6), (19.6, 10.6)) - 1.05;
            let pins =
                sd_seg(p, (8.4, 4.4), (8.4, 7.2)).min(sd_seg(p, (15.6, 4.4), (15.6, 7.2))) - 1.12;
            frame.min(bar).min(pins)
        }
        IconKind::Trash => {
            let lid = sd_seg(p, (4.6, 6.8), (19.4, 6.8));
            let handle = sd_poly(
                p,
                &[(9.2, 6.8), (9.2, 4.6), (14.8, 4.6), (14.8, 6.8)],
                false,
            );
            let can = sd_poly(
                p,
                &[(6.4, 6.8), (7.4, 19.2), (16.6, 19.2), (17.6, 6.8)],
                false,
            );
            let ribs =
                sd_seg(p, (10.2, 10.2), (10.2, 15.8)).min(sd_seg(p, (13.8, 10.2), (13.8, 15.8)));
            lid.min(handle).min(can).min(ribs) - 1.12
        }
        IconKind::Settings => {
            let outer = sd_ring(p, (12.0, 12.0), 5.4, 1.18);
            let hole = sd_ring(p, (12.0, 12.0), 2.3, 1.05);
            let mut teeth = f32::INFINITY;
            for k in 0..6 {
                let ang = (k as f32) * (TAU / 6.0);
                let (s, c) = ang.sin_cos();
                teeth = teeth.min(
                    sd_seg(
                        p,
                        (12.0 + 5.8 * c, 12.0 + 5.8 * s),
                        (12.0 + 8.4 * c, 12.0 + 8.4 * s),
                    ) - 1.32,
                );
            }
            outer.min(hole).min(teeth)
        }
        IconKind::Sun => {
            let core = sd_ring(p, (12.0, 12.0), 3.9, 1.15);
            let mut rays = f32::INFINITY;
            for k in 0..8 {
                let ang = (k as f32) * (TAU / 8.0);
                let (s, c) = ang.sin_cos();
                rays = rays.min(
                    sd_seg(
                        p,
                        (12.0 + 6.7 * c, 12.0 + 6.7 * s),
                        (12.0 + 8.9 * c, 12.0 + 8.9 * s),
                    ) - 1.08,
                );
            }
            core.min(rays)
        }
        IconKind::Moon => {
            let cres = sd_circle(p, (12.0, 12.2), 7.4).max(-sd_circle(p, (15.5, 9.2), 6.0));
            cres.abs() - 1.08
        }
        IconKind::Bell => {
            let dome = sd_arc(p, (12.0, 10.0), 5.2, -PI, 0.0);
            let body = sd_poly(
                p,
                &[
                    (6.8, 10.0),
                    (6.8, 14.3),
                    (4.8, 16.5),
                    (19.2, 16.5),
                    (17.2, 14.3),
                    (17.2, 10.0),
                ],
                false,
            );
            let clapper = sd_arc(p, (12.0, 17.2), 2.1, 0.25, PI - 0.25);
            dome.min(body).min(clapper) - 1.12
        }
        IconKind::User => {
            let head = sd_ring(p, (12.0, 8.2), 3.4, 1.15);
            let shoulders = sd_arc(p, (12.0, 20.6), 6.8, -PI + 0.36, -0.36) - 1.15;
            head.min(shoulders)
        }
        IconKind::Home => {
            let roof = sd_poly(p, &[(4.2, 11.4), (12.0, 4.4), (19.8, 11.4)], false);
            let walls = sd_poly(
                p,
                &[(6.2, 9.8), (6.2, 19.2), (17.8, 19.2), (17.8, 9.8)],
                false,
            );
            let door = sd_poly(
                p,
                &[(10.0, 19.2), (10.0, 14.2), (14.0, 14.2), (14.0, 19.2)],
                false,
            );
            roof.min(walls).min(door) - 1.12
        }
        IconKind::ArrowLeft => {
            let shaft = sd_seg(p, (5.2, 12.0), (18.8, 12.0));
            let head = sd_poly(p, &[(10.6, 6.6), (5.2, 12.0), (10.6, 17.4)], false);
            shaft.min(head) - 1.28
        }
        IconKind::ArrowRight => {
            let shaft = sd_seg(p, (5.2, 12.0), (18.8, 12.0));
            let head = sd_poly(p, &[(13.4, 6.6), (18.8, 12.0), (13.4, 17.4)], false);
            shaft.min(head) - 1.28
        }
        IconKind::MoreHorizontal => sd_circle(p, (6.2, 12.0), 1.6)
            .min(sd_circle(p, (12.0, 12.0), 1.6))
            .min(sd_circle(p, (17.8, 12.0), 1.6)),
        IconKind::ExternalLink => {
            let box_l = sd_poly(
                p,
                &[
                    (11.4, 5.8),
                    (5.6, 5.8),
                    (5.6, 18.4),
                    (18.2, 18.4),
                    (18.2, 12.6),
                ],
                false,
            );
            let shaft = sd_seg(p, (11.2, 12.8), (18.4, 5.6));
            let head = sd_poly(p, &[(13.8, 5.6), (18.4, 5.6), (18.4, 10.2)], false);
            box_l.min(shaft).min(head) - 1.15
        }
    }
}
