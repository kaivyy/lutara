// Separate fragment pipeline for local analytic accents and procedural materials.
// The vertex layout and ordered quad stream are shared with quad.wgsl.
// Storage words at mask.x are documented beside pack() in accent.rs.
const TAU: f32 = 6.28318530718;

fn value(i: u32) -> f32 { return bitcast<f32>(masks[i]); }
fn pair(i: u32) -> vec2f { return vec2f(value(i), value(i + 1u)); }
fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn bell(x: f32) -> f32 { return exp2(-x * x); }
fn knee(x: f32) -> f32 { return 1.0 - exp(-max(x, 0.0)); }

fn soft_interior_d(q: vec2f, d: f32, r: f32, k: f32) -> f32 {
    if q.x < 0.0 && q.y < 0.0 && k > 0.0 {
        let sx = -q.x;
        let sy = -q.y;
        let ke = min(k, 0.5 * (sx + sy));
        if ke > 0.0 {
            let hs = max(ke - abs(sx - sy), 0.0) / ke;
            return -(min(sx, sy) - 0.25 * ke * hs * hs + r);
        }
    }
    return d;
}

fn perimeter(p: vec2f, half_size: vec2f, r: f32) -> f32 {
    let a = half_size - vec2f(r);
    let d = abs(p) - a;
    let quarter = max(a.x + a.y + 1.570796327 * r, 0.5);
    // Measure each straight edge from its midpoint. Reconstructing the
    // vertical midpoint as quarter / quarter can round below one and
    // select the preceding segment's slope at the exact center.
    let factor = 0.25 / quarter;
    var top = abs(p.x) * factor;
    if min(d.x, d.y) > 0.0 {
        top = (a.x + r * atan2(d.x, d.y)) * factor;
    } else if d.x > d.y {
        top = 0.25 - abs(p.y) * factor;
    }
    top = clamp(top, 0.0, 0.25);
    let right = select(top, 0.5 - top, p.y > 0.0);
    return select(right, 1.0 - right, p.x < 0.0);
}

fn u01(seed: u32) -> f32 {
    var k = seed;
    k ^= k >> 16u;
    k *= 0x7feb352du;
    k ^= k >> 15u;
    k *= 0x846ca68bu;
    k ^= k >> 16u;
    return f32(k & 65535u) / 65535.0;
}

// Triangular-PDF film grain avoids harsh salt-and-pepper outliers.
fn tpdf_grain(cell: vec2u, seed: u32) -> f32 {
    let h = (cell.x * 7919u) ^ (cell.y * 104729u) ^ seed;
    return u01(h) + u01(h + 0x9e3779b9u) - 1.0;
}

fn srgb_to_lin(c: vec3f) -> vec3f {
    let lo = c / 12.92;
    let hi = pow((c + vec3f(0.055)) / 1.055, vec3f(2.4));
    return select(hi, lo, c <= vec3f(0.04045));
}

fn lin_to_srgb(c: vec3f) -> vec3f {
    let clamped = max(c, vec3f(0.0));
    let lo = clamped * 12.92;
    let hi = 1.055 * pow(clamped, vec3f(1.0 / 2.4)) - vec3f(0.055);
    return sat3(select(hi, lo, clamped <= vec3f(0.0031308)));
}

fn sat3(c: vec3f) -> vec3f { return clamp(c, vec3f(0.0), vec3f(1.0)); }

fn srgb_to_oklab(c: vec3f) -> vec3f {
    let lin = srgb_to_lin(c);
    let l = 0.41222147 * lin.r + 0.53633254 * lin.g + 0.05144599 * lin.b;
    let m = 0.21190350 * lin.r + 0.68069955 * lin.g + 0.10739696 * lin.b;
    let s = 0.08830246 * lin.r + 0.28171884 * lin.g + 0.62997870 * lin.b;
    let l_ = pow(max(l, 0.0), 1.0 / 3.0);
    let m_ = pow(max(m, 0.0), 1.0 / 3.0);
    let s_ = pow(max(s, 0.0), 1.0 / 3.0);
    return vec3f(
        0.21045426 * l_ + 0.79361779 * m_ - 0.00407205 * s_,
        1.97799850 * l_ - 2.42859221 * m_ + 0.45059371 * s_,
        0.02590404 * l_ + 0.78277177 * m_ - 0.80867577 * s_,
    );
}

fn oklab_to_srgb(lab: vec3f) -> vec3f {
    let l_ = lab.x + 0.39633778 * lab.y + 0.21580376 * lab.z;
    let m_ = lab.x - 0.10556135 * lab.y - 0.06385417 * lab.z;
    let s_ = lab.x - 0.08948418 * lab.y - 1.29148555 * lab.z;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    let lin = vec3f(
         4.07674166 * l - 3.30771159 * m + 0.23096993 * s,
        -1.26843800 * l + 2.60975740 * m - 0.34131940 * s,
        -0.00419609 * l - 0.70341861 * m + 1.70761470 * s,
    );
    return lin_to_srgb(lin);
}

fn mesh_color(base: u32, c0: vec4f, i: u32) -> vec4f {
    if i == 0u { return c0; }
    if i == 1u { return unpack4x8unorm(masks[base + 10u]); }
    if i == 2u { return unpack4x8unorm(masks[base + 11u]); }
    if i == 3u { return unpack4x8unorm(masks[base + 12u]); }
    if i == 4u { return unpack4x8unorm(masks[base + 19u]); }
    return unpack4x8unorm(masks[base + 20u]);
}

// Shared rounded-rect slab bevel + dome normal for procedural materials.
fn slab_normal(p: vec2f, h: vec2f, r: f32, d: f32, bevel: f32, dome: f32) -> vec3f {
    let q = abs(p) - h + r;
    let corner = length(max(q, vec2f(0.0)));
    var n2 = select(vec2f(0.0, 1.0), vec2f(1.0, 0.0), q.x > q.y);
    if corner > 0.0 { n2 = max(q, vec2f(0.0)) / corner; }
    n2 *= sign(p);
    let edge_t = sat(-d / max(bevel, 1.0));
    let b_slope = 1.65 * (1.0 - edge_t) * (1.0 - edge_t);
    let dome_xy = (p / max(h, vec2f(1.0))) * (dome * 0.42);
    return normalize(vec3f(n2 * b_slope + dome_xy, 1.0));
}

@fragment fn accent_main(v: Vertex) -> @location(0) vec4f {
    let spatial_id = (v.mask.y >> 24u) & 63u;
    var pos_xy = v.position.xy;
    if spatial_id != 0u {
        let sc = spatial[spatial_id * 2u + 1u];
        if sc.z > sc.x {
            if pos_xy.x < sc.x || pos_xy.x >= sc.z || pos_xy.y < sc.y || pos_xy.y >= sc.w {
                discard;
            }
        }
        pos_xy -= spatial[spatial_id * 2u].zw;
    }
    let b = v.mask.x;
    let kind = v.mask.z;
    let strength = value(b);
    if strength <= 0.0 { discard; }
    let progress = value(b + 1u);
    let origin = pair(b + 2u);
    let seed = masks[b + 4u];
    let scale = value(b + 5u);
    let radius = value(b + 6u);
    let width = value(b + 7u);
    let param_a = value(b + 8u);
    let param_b = value(b + 9u);
    let second = unpack4x8unorm(masks[b + 10u]);
    let third = unpack4x8unorm(masks[b + 11u]);
    let steps = masks[b + 15u];
    let p = (pos_xy - pair(b + 16u)) / scale;
    let h = max(v.corner.xy, vec2f(0.5)) / scale;
    let r = v.corner.z / scale;
    let packed_flags = masks[b + 18u];
    let strands = max(packed_flags & 255u, 1u);
    let forks = (packed_flags >> 8u) & 255u;
    let extra_flags = (packed_flags >> 16u) & 255u;
    let param_c = value(b + 21u);
    let param_d = value(b + 22u);

    let q = abs(p) - h + r;
    let corner = length(max(q, vec2f(0.0)));
    let d = corner + min(max(q.x, q.y), 0.0) - r;
    let inside = sat(0.5 - d * scale);
    let uv = clamp(0.5 + 0.5 * p / h, vec2f(0.0), vec2f(1.0));

    var ink = v.color;
    var alpha = inside;

    if kind <= 1u {
        var t = 0.0;
        var lateral = 0.0;
        var tip = 0.0;
        var len_px = max(param_d, 1.0);
        var along_px = 0.0;
        if kind == 0u {
            t = perimeter(p, h, r);
            along_px = t * len_px;
            lateral = d;
            alpha = 1.0;
        } else {
            let axis = pair(b + 13u) - origin;
            len_px = max(length(axis), 1.0);
            let local = p + h - origin;
            along_px = dot(local, axis) / len_px;
            t = along_px / len_px;
            lateral = dot(local, vec2f(-axis.y, axis.x)) / len_px;
            tip = along_px - clamp(along_px, 0.0, len_px);
        }
        let stride = steps + 1u;
        let p_f = sat(t) * f32(steps);
        let idx = min(u32(p_f), max(steps, 1u) - 1u);
        let frac = p_f - f32(idx);
        let px_per_knot = max(param_c, 0.5);
        var hot_sum = 0.0;
        var halo_sum = 0.0;
        for (var s = 0u; s < strands; s++) {
            let core_base = b + 24u + s * 2u * stride;
            let halo_base = core_base + stride;
            let k0 = value(core_base + idx);
            let k1 = value(core_base + idx + 1u);
            let off = mix(k0, k1, frac);
            let slope = (k1 - k0) / px_per_knot;
            let corr = 1.0 / sqrt(1.0 + min(slope * slope, 3.0));
            let raw_lat = abs(lateral - off);
            let w_s = max(width * select(0.76, 1.0, s == 0u), 0.25);
            let adj_lat = raw_lat * mix(corr, 1.0, smoothstep(0.0, w_s * 4.0, raw_lat));
            let d_core = length(vec2f(adj_lat, tip));
            let h_off = mix(value(halo_base + idx), value(halo_base + idx + 1u), frac);
            let d_halo = length(vec2f(lateral - h_off, tip));
            let sw = select(select(0.48, 0.68, s == 1u), 1.0, s == 0u);
            let z = d_halo / max(radius, 1.0);
            let lorentz = (0.36 / (1.0 + z * z)) * (1.0 - smoothstep(1.6, 2.75, z));
            let gauss = 0.64 * bell(d_halo / max(0.62 * radius, 0.6));
            hot_sum += bell(d_core / w_s) * sw;
            halo_sum += (lorentz + gauss) * sw;
        }
        if forks > 0u {
            let fork_base = b + 24u + strands * 2u * stride;
            for (var k = 0u; k < forks; k++) {
                let fb = fork_base + k * 6u;
                let ax = value(fb);
                let ay = value(fb + 1u);
                let reach = value(fb+2u);
                let fraction = (lateral-ay)/reach;
                if fraction<0. || fraction>=1. {continue;}
                var dx = along_px - ax;
                if kind == 0u {
                    if dx > 0.5 * len_px { dx -= len_px; }
                    if dx < -0.5 * len_px { dx += len_px; }
                }
                let part = u32(fraction*3.);
                let start = select(value(fb+2u+part),0.,part==0u);
                let delta = value(fb+3u+part)-start;
                let kink = (1.-abs(2.*fract(fraction*5.)-1.))*reach*0.054;
                let distance = abs(dx-start-kink-delta*(3.*fraction-f32(part)));
                if distance > radius*2.+4.*width {continue;}
                let taper = 1.-fraction*fraction;
                let energy = taper * unpack4x8unorm(masks[b+12u]).a;
                let slope = 3.*delta/reach;
                let core = distance/sqrt(1.+slope*slope);
                hot_sum += bell(core/max(width*0.85*taper,0.35))*energy;
                halo_sum += bell(distance/max(radius*0.34*taper,0.8))*0.54*energy;
            }
        }
        let cool = select(v.color.rgb, third.rgb, (extra_flags & 1u) != 0u);
        let core_e = knee(hot_sum * 2.15);
        let halo_e = knee(halo_sum * 0.49);
        let tint_rgb = mix(cool, v.color.rgb, sat(halo_e * 1.35));
        ink = vec4f(mix(tint_rgb, second.rgb, sat(core_e * 1.15)), v.color.a);
        alpha *= knee((core_e * 1.64 + halo_e * 0.6) * strength);
        return vec4f(ink.rgb * (ink.a * alpha), ink.a * alpha);
    } else if kind <= 4u {
        let d_soft = soft_interior_d(q, d, r, max(radius, 6.0));
        let z = max(abs(d_soft) - width, 0.0) / max(radius, 1.0);
        let haze = (0.46 * bell(3.4 * z) + 0.22 * bell(1.35 * z)) * sat(4.0 - 2.0 * z);
        let side = 1.0 - inside * (1.0 - param_b);
        let edge = select(bell(d / 0.95), 0.0, kind == 2u);
        if kind == 4u {
            let phase = fract(perimeter(p, h, r) - progress);
            if (extra_flags & 2u) != 0u {
                let seg = phase * 3.0;
                if seg < 1.0 {
                    ink = mix(v.color, second, smoothstep(0.0, 1.0, seg));
                } else if seg < 2.0 {
                    ink = mix(second, third, smoothstep(0.0, 1.0, seg - 1.0));
                } else {
                    ink = mix(third, v.color, smoothstep(0.0, 1.0, seg - 2.0));
                }
            } else {
                let w = 0.5 - 0.5 * cos(phase * TAU);
                ink = mix(v.color, second, w);
            }
        }
        ink = vec4f(mix(ink.rgb, vec3f(1.0), 0.75 * edge), ink.a);
        let total = knee((haze * side + edge * 1.05) * strength);
        return vec4f(ink.rgb * (ink.a * total), ink.a * total);
    } else if kind == 5u {
        let delta = 2.0 * h * origin - h;
        let dist = length(p - delta);
        let z = dist / max(radius, 1.0);
        let cone = 0.46 * bell(1.35 * z) + 0.39 * bell(3.1 * z) + 0.22 * bell(8.0 * z);
        let bevel_hit = (1.0 - smoothstep(0.0, 10.0, -d)) * 0.32 * bell(z * 1.3);
        alpha *= cone + bevel_hit;
    } else if kind == 6u {
        var n2 = select(vec2f(0.0, 1.0), vec2f(1.0, 0.0), q.x > q.y);
        if corner > 0.0 { n2 = max(q, vec2f(0.0)) / corner; }
        n2 *= sign(p);
        let edge_face = sat(dot(n2, origin));
        let wrap_face = sat(dot(p / max(h, vec2f(1.0)), origin) * 0.65 + 0.35);
        let d_soft = soft_interior_d(q, d, r, max(radius, 6.0));
        let hairline = (1.0 - smoothstep(0.0, 2.0, -d)) * (0.30 + 0.70 * pow(edge_face, 1.6));
        let glow = (0.23 * bell(d_soft / max(radius, 2.0)) + 0.52 * bell(d / 2.6)) * wrap_face;
        alpha *= hairline * 0.88 + glow;
    } else if kind == 7u {
        let count = clamp(steps, 2u, 6u);
        let aspect = h/max(max(h.x,h.y),1.);
        var uvw = uv;
        if param_c > 0.0 {
            uvw += param_c * 0.085 * vec2f(sin(uv.y * TAU + 0.7), cos(uv.x * TAU + 1.3));
        }
        var lab_sum = vec3f(0.0);
        var a_sum = 0.0;
        var w_sum = 0.0;
        let sharp = max(param_b, 1.0);
        for (var i = 0u; i < count; i++) {
            let pt = pair(b + 24u + i * 2u);
            let col = mesh_color(b, v.color, i);
            let dp = (uvw - pt) * aspect;
            let w = pow(dot(dp, dp) + 0.008, -sharp);
            lab_sum += srgb_to_oklab(col.rgb) * w;
            a_sum += col.a * w;
            w_sum += w;
        }
        var rgb = oklab_to_srgb(lab_sum / max(w_sum, 1e-5));
        if param_a > 0.0 {
            let g = tpdf_grain(vec2u(floor(floor((p+h)*scale)/max(width,1.))), seed) * param_a;
            rgb = sat3(rgb + vec3f(g));
        }
        ink = vec4f(rgb, a_sum / max(w_sum, 1e-5));
    } else if kind == 8u {
        let delta = 2.0 * h * origin - h;
        let dist = length(p - delta);
        let reach = length(h + abs(delta));
        alpha *= bell((dist - reach * progress * (2.0 - progress)) / (2.0 + 6.0 * progress));
    } else if kind == 9u {
        // Studio bands over a two-wave analytic normal.
        var mask_a = inside;
        if (extra_flags & 4u) != 0u && width > 0.0 {
            mask_a *= sat(0.5 + (d + width) * scale);
        }
        if mask_a <= 0.0 { discard; }
        let base_n = slab_normal(p,h,r,d,param_b,0.7);
        let phase = progress + f32(seed & 255u)*0.03125;
        let wave_a = 4.6*uv.x + 1.5*uv.y + phase;
        let wave_b = 2.4*uv.x - 3.3*uv.y - 0.7*phase;
        let h0 = 0.5 + 0.3*sin(wave_a)+0.2*sin(wave_b);
        let slope = vec2f(0.64,0.21)*cos(wave_a)+vec2f(0.22,-0.31)*cos(wave_b);
        let n = normalize(base_n - vec3f(param_c*slope,0.));
        let ndv = sat(n.z);
        let ray = 2.*ndv*n.xy;
        let edge = 0.016+0.24*radius;
        let sky = smoothstep(-edge,edge,0.09-ray.y);
        let window = bell((ray.y+0.23+0.16*ray.x)/(0.095+edge));
        let strip = bell((ray.x-0.58+0.24*ray.y)/(0.035+edge));
        let pool = bell((ray.y-0.58)/(0.19+edge));
        let tone = 0.02+0.38*sky+0.36*pool+0.28*window;
        let light = 0.32*window+0.36*strip+0.22*pow(1.-ndv,3.);
        // Broad rough reflections stay inside the material's tonal range.
        let gloss = 1.-smoothstep(0.18,0.60,radius);
        var rgb = mix(second.rgb,v.color.rgb,mix(0.34+0.42*tone,tone,gloss))+vec3f(light*mix(0.24,1.,gloss));
        if param_a > 0.0 {
            let ph = (1.0 - ndv) * 1.6 + h0 * 0.9 + progress * 0.25;
            let spec = 0.5 + 0.5 * cos(TAU * (ph + vec3f(0.0, 0.33, 0.67)));
            rgb = mix(rgb, rgb * 0.65 + spec * 0.55, param_a * (0.35 + 0.65 * (1.0 - ndv)));
        }
        ink = vec4f(sat3(rgb), v.color.a);
        alpha = mask_a;
    } else if kind == 10u {
        // Iridescent: smooth thin-film cosine interference over bevel normal.
        var mask_a = inside;
        if (extra_flags & 4u) != 0u && width > 0.0 {
            mask_a *= sat(0.5 + (d + width) * scale);
        }
        if mask_a <= 0.0 { discard; }
        let n = slab_normal(p, h, r, d, param_b, param_c);
        let ndv = sat(n.z);
        let ph = radius + (1.0 - ndv) * 0.54 + 0.51 * (uv.x - uv.y) + 0.36*n.x + 0.21*n.y + progress * 0.45;
        let rainbow = 0.5 + 0.5 * cos(TAU * (ph + vec3f(0.0, 0.33, 0.67)));
        let ldir = normalize(vec3f(-0.35, -0.62, 0.70));
        let spec = pow(sat(dot(n, normalize(ldir + vec3f(0.0, 0.0, 1.0)))), 32.0);
        let fresnel = 0.12 + 0.88 * pow(1.0 - ndv, 3.0);
        let base_rgb = mix(v.color.rgb, second.rgb, 0.35 * (1.0 - uv.y));
        let rgb = mix(base_rgb, rainbow, param_a * (0.56 + 0.44 * fresnel)) + vec3f(spec * (0.12 + 0.38 * param_a));
        ink = vec4f(sat3(rgb), v.color.a);
        alpha = mask_a;
    } else if kind == 11u {
        // Plastic: tactile molded polymer with GGX highlight and dielectric Fresnel (static).
        var mask_a = inside;
        if (extra_flags & 4u) != 0u && width > 0.0 {
            mask_a *= sat(0.5 + (d + width) * scale);
        }
        if mask_a <= 0.0 { discard; }
        let n = slab_normal(p, h, r, d, param_b, param_a);
        let ldir = normalize(vec3f(-0.35, -0.62, 0.70));
        let hdir = normalize(ldir + vec3f(0.0, 0.0, 1.0));
        let ndl = sat(dot(n, ldir));
        let ndh = sat(dot(n, hdir));
        let ndv = sat(n.z);
        let a2 = max(radius * radius, 0.004);
        let denom = ndh * ndh * (a2 - 1.0) + 1.0;
        let ggx = (a2 / max(3.14159265 * denom * denom, 0.001)) * 0.22 * param_c;
        let fresnel = 0.04 + 0.96 * pow(1.0 - ndv, 5.0);
        let rim = (1.0 - smoothstep(0.0, 2.2, -d)) * 0.16 * param_c;
        let diffuse = v.color.rgb * (0.54 + 0.52 * ndl);
        let rgb = diffuse + vec3f(ggx + fresnel * 0.32 * param_c + rim);
        ink = vec4f(sat3(rgb), v.color.a);
        alpha = mask_a;
    } else if kind == 12u {
        let center = -0.35 + 1.70 * progress;
        let s = uv.x + param_a * (uv.y - 0.5) - center;
        let band = bell(s / max(width, 0.04));
        alpha = inside * band;
    } else if kind == 13u {
        let delta = 2.0 * h * origin - h;
        let dist = length(p - delta);
        let spot = bell(dist / max(radius, 1.0));
        let bw = max(width, 0.75);
        let rim = (1.0 - smoothstep(0.0, bw + 1.0 / scale, -d)) * inside;
        let wash = inside * param_b * 0.45 * bell(dist / max(radius * 1.15, 1.0));
        alpha = spot * (rim * 1.15 + wash);
    }

    let out_a = ink.a * sat(alpha * strength);
    return vec4f(ink.rgb * out_a, out_a);
}
