struct Frame {
    x: vec4f, y: vec4f, z: vec4f, w: vec4f, rotation: vec4f, sun: vec4f,
}
@group(0) @binding(0) var<uniform> frame: Frame;
struct Sample {
    @builtin(position) position: vec4f,
    @location(0) color: vec3f,
    @location(1) normal: vec3f,
    @location(2) grid: vec2f,
}
@vertex fn surface_vs(@location(0) p: vec3f, @location(1) n: vec3f, @location(2) color: vec4f) -> Sample {
    let h = vec4f(p,1);
    let clip = vec4f(dot(frame.x,h),dot(frame.y,h),dot(frame.z,h),dot(frame.w,h));
    let r = frame.rotation.xy;
    let normal = vec3f(r.x*n.x+r.y*n.z,n.y,r.x*n.z-r.y*n.x);
    return Sample(clip,color.rgb,normalize(normal),(p.xz+1.0)*frame.rotation.z*0.5);
}
@fragment fn surface_fs(v: Sample) -> @location(0) vec4f {
    let diffuse = max(dot(v.normal * inverseSqrt(max(dot(v.normal,v.normal),0.000001)),frame.sun.xyz),0.0);
    let pitch = max(fwidth(v.grid),vec2f(0.00001));
    let d = abs(fract(v.grid+0.5)-0.5)/pitch;
    let coverage = (1.0-smoothstep(0.0,1.0,min(d.x,d.y)))*(1.0-smoothstep(0.18,0.65,max(pitch.x,pitch.y)));
    let shade = select(1.0,1.0-0.28*coverage,frame.rotation.z>0.0);
    return vec4f(v.color*mix(frame.sun.w,1.0,diffuse)*shade,1);
}
