struct Quad {
    @location(0) bounds: vec4f,
    @location(1) mask_bounds: vec4f,
    @location(2) color: vec4f,
    @location(3) mask: vec3u,
    @location(4) corner: vec3f,
}

struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) mask_position: vec2f,
    @location(1) @interpolate(flat) color: vec4f,
    // Storage byte offset, width and height. Negative radius selects RGBA8.
    @location(2) @interpolate(flat) mask: vec3u,
    @location(3) @interpolate(flat) corner: vec3f,
}

@group(0) @binding(0) var<storage, read> masks: array<u32>;

@vertex fn vs(@builtin(vertex_index) index: u32, quad: Quad) -> Vertex {
    let corners = array(vec2f(0, 0), vec2f(1, 0), vec2f(0, 1),
                        vec2f(0, 1), vec2f(1, 0), vec2f(1, 1));
    let corner = corners[index];
    let point = mix(quad.bounds.xy, quad.bounds.zw, corner);
    let mask_point = mix(quad.mask_bounds.xy, quad.mask_bounds.zw, corner);
    return Vertex(vec4f(point, 0, 1), mask_point, quad.color, quad.mask, quad.corner);
}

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
        let point = min(vec2u(max(vertex.mask_position, vec2f(0))), vertex.mask.yz - vec2u(1));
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
        if vertex.mask.z >= 5u {
            let ink=ramp(vertex.mask.x,vertex.mask.z,vertex.position.xy,vertex.corner.xy);
            alpha=ink.a*clamp(0.5-distance,0.,1.);
            return vec4f(ink.rgb*alpha,alpha);
        }
        if vertex.mask.z == 4u {
            let t = clamp(0.5 - 0.5 * distance / bitcast<f32>(vertex.mask.x), 0.0, 1.0);
            alpha *= t * t * (3.0 - 2.0 * t);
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
