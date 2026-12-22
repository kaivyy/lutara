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
@group(0) @binding(2) var<uniform> spatial: array<vec4f, 128>;

@vertex fn vs_main(@builtin(vertex_index) index: u32, quad: Quad) -> Vertex {
    let corners = array(vec2f(0, 0), vec2f(1, 0), vec2f(0, 1),
                        vec2f(0, 1), vec2f(1, 0), vec2f(1, 1));
    let corner = corners[index];
    let spatial_id = (quad.mask.y >> 24u) & 63u;
    var point = mix(quad.bounds.xy, quad.bounds.zw, corner);
    if spatial_id != 0u {
        point += spatial[spatial_id * 2u].xy;
    }
    let mask_point = mix(quad.mask_bounds.xy, quad.mask_bounds.zw, corner);
    return Vertex(vec4f(point, 0, 1), mask_point, quad.color, quad.mask, quad.corner);
}
