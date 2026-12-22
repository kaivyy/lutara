struct CompactGlyph {
    @location(0) bounds: vec4f,
    @location(1) mask_offset: u32,
    @location(2) mask_wh: u32,
    @location(3) style_spatial: u32,
}

struct GlyphVertex {
    @builtin(position) position: vec4f,
    @location(0) mask_position: vec2f,
    @location(1) @interpolate(flat) color: vec4f,
    @location(2) @interpolate(flat) mask_offset: u32,
    @location(3) @interpolate(flat) mask_wh: u32,
    @location(4) @interpolate(flat) spatial_id: u32,
}

@group(0) @binding(0) var<storage, read> masks: array<u32>;
@group(0) @binding(1) var<uniform> styles: array<vec4f, 64>;
@group(0) @binding(2) var<uniform> spatial: array<vec4f, 128>;

@vertex fn glyph_vs(@builtin(vertex_index) index: u32, glyph: CompactGlyph) -> GlyphVertex {
    let corners = array(vec2f(0.0, 0.0), vec2f(1.0, 0.0), vec2f(0.0, 1.0),
                        vec2f(0.0, 1.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0));
    let corner = corners[index];
    let spatial_id = (glyph.style_spatial >> 8u) & 63u;
    var point = mix(glyph.bounds.xy, glyph.bounds.zw, corner);
    if spatial_id != 0u {
        point += spatial[spatial_id * 2u].xy;
    }
    let mw = f32(glyph.mask_wh & 0xffffu);
    let mh = f32((glyph.mask_wh >> 16u) & 0xffffu);
    let mask_point = corner * vec2f(mw, mh);
    let color = styles[glyph.style_spatial & 63u];
    return GlyphVertex(
        vec4f(point, 0.0, 1.0),
        mask_point,
        color,
        glyph.mask_offset,
        glyph.mask_wh,
        spatial_id,
    );
}

@fragment fn glyph_fs(vertex: GlyphVertex) -> @location(0) vec4f {
    if vertex.spatial_id != 0u {
        let sc = spatial[vertex.spatial_id * 2u + 1u];
        if sc.z > sc.x {
            let p = vertex.position.xy;
            if p.x < sc.x || p.x >= sc.z || p.y < sc.y || p.y >= sc.w {
                discard;
            }
        }
    }
    let mw = vertex.mask_wh & 0xffffu;
    let mh = (vertex.mask_wh >> 16u) & 0xffffu;
    let uv = max(vertex.mask_position + vec2f(1.0 / 4096.0), vec2f(0.0));
    let point = min(vec2u(uv), vec2u(mw - 1u, mh - 1u));
    let address = vertex.mask_offset + point.y * mw + point.x;
    let coverage = (masks[address / 4u] >> ((address % 4u) * 8u)) & 255u;
    let alpha = vertex.color.a * (f32(coverage) / 255.0);
    return vec4f(vertex.color.rgb * alpha, alpha);
}
