fn ramp(base:u32,kind:u32,point:vec2f,extent:vec2f)->vec4f{
    let offset=point-vec2f(bitcast<f32>(masks[base]),bitcast<f32>(masks[base+1u]));
    let uv=offset/max(extent,vec2f(0.5));
    var t=0.5+0.5*uv.x;
    if kind==6u {t=0.5+0.5*uv.y;}
    if kind==7u {t=length(uv);}
    if kind==8u {
        t=0.;
        if any(offset!=vec2f(0)) {t=fract(atan2(offset.y,offset.x)/6.28318530718);}
    }
    let p=t*100.;
    var prev=f32(masks[base+3u]);
    var color=unpack4x8unorm(masks[base+4u]);
    let count=masks[base+2u];
    for(var i=1u;i<count;i++){
        let next=f32(masks[base+3u+i*2u]);
        let ink=unpack4x8unorm(masks[base+4u+i*2u]);
        if p<next {return mix(color,ink,clamp((p-prev)/max(next-prev,1.),0.,1.));}
        color=ink;
        prev=next;
    }
    return color;
}

@fragment fn fs(vertex: Vertex) -> @location(0) vec4f {
    var alpha = vertex.color.a;
    if vertex.mask.y != 0u {
        // At fractional DPI a pixel center may land exactly between texels.
        // Bias ties toward the higher index by 1/4096 of a source texel
        // so small interpolation errors cannot flip whole glyph columns.
        let uv = max(vertex.mask_position + vec2f(1.0 / 4096.0), vec2f(0));
        let point = min(vec2u(uv), vertex.mask.yz - vec2u(1));
        let index = point.y * vertex.mask.y + point.x;
        if vertex.corner.z < 0.0 {
            let rgba = unpack4x8unorm(masks[vertex.mask.x / 4u + index]);
            return vec4f(rgba.rgb * rgba.a, rgba.a);
        }
        let address = vertex.mask.x + index;
        let coverage = (masks[address / 4u] >> ((address % 4u) * 8u)) & 255u;
        alpha *= f32(coverage) / 255.0;
    } else if vertex.mask.z != 0u {
        let radius = vertex.corner.z;
        let delta = abs(vertex.mask_position) - vertex.corner.xy + radius;
        let distance = length(max(delta, vec2f(0))) + min(max(delta.x, delta.y), 0.0) - radius;
        if vertex.mask.z == 9u {
            let w = max(bitcast<f32>(vertex.mask.x), 0.5);
            let outer = clamp(0.5 - distance, 0.0, 1.0);
            let inner = clamp(0.5 - (distance + w), 0.0, 1.0);
            alpha *= max(outer - inner, 0.0);
        } else if vertex.mask.z >= 5u {
            let ink=ramp(vertex.mask.x,vertex.mask.z,vertex.position.xy,vertex.corner.xy);
            alpha=ink.a*clamp(0.5-distance,0.,1.);
            return vec4f(ink.rgb*alpha,alpha);
        } else if vertex.mask.z == 4u {
            let t = clamp(0.5 - 0.5 * distance / bitcast<f32>(vertex.mask.x), 0.0, 1.0);
            let contact = clamp(3.*t-1.,0.,1.);
            alpha *= 0.55*t*t*(3.-2.*t)+0.45*contact*contact*(3.-2.*contact);
        } else {
            let p = vertex.mask_position / max(vertex.corner.xy, vec2f(0.5));
            var t = 0.5 + 0.5 * p.x;
            if vertex.mask.z == 2u { t = 0.5 + 0.5 * p.y; }
            if vertex.mask.z == 3u { t = length(p); }
            let ink = mix(vertex.color, unpack4x8unorm(vertex.mask.x), clamp(t, 0.0, 1.0));
            alpha = ink.a * clamp(0.5 - distance, 0.0, 1.0);
            return vec4f(ink.rgb * alpha, alpha);
        }
    } else if vertex.corner.z > 0.0 {
        let radius = vertex.corner.z;
        let delta = max(abs(vertex.mask_position) - vertex.corner.xy + radius, vec2f(0));
        alpha *= clamp(radius + 0.5 - length(delta), 0.0, 1.0);
    }
    return vec4f(vertex.color.rgb * alpha, alpha);
}
