// All texture loads are premultiplied display-space UNORM, including alpha.
@group(0) @binding(0) var<storage,read> words:array<u32>;
@group(0) @binding(1) var snapshot:texture_2d<f32>;
@group(0) @binding(2) var reduced:texture_2d<f32>;

struct Vertex {
    @builtin(position) pos:vec4f,
    @location(0) @interpolate(flat) base:u32,
    @location(1) @interpolate(flat) row:u32,
}
@vertex fn glass_vs(@builtin(vertex_index) i:u32,@builtin(instance_index) base:u32)->Vertex {
    let p=array(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3));
    return Vertex(vec4f(p[i%3u],0,1),base,i/3u);
}
fn pair(b:u32)->vec2u {return vec2u(words[b],words[b+1u]);}
fn scalar(b:u32)->f32 {return bitcast<f32>(words[b]);}

@fragment fn glass_down(v:Vertex)->@location(0) vec4f {
    let step=words[v.base+4u];
    let cell=vec2u(v.pos.xy)*step;
    let n=min(vec2u(step),pair(v.base+2u)-cell);
    let local=cell-vec2u(0,v.row);
    var sum=vec4u(0);
    for(var y=0u;y<n.y;y++){
        for(var x=0u;x<n.x;x++){
            sum+=vec4u(textureLoad(snapshot,local+vec2u(x,y),0)*255.+0.5);
        }
    }
    let count=n.x*n.y;
    return vec4f((sum+vec4u(count/2u))/vec4u(count))/255.;
}

fn weights(t:f32)->vec3f {
    let a=0.5*(1.-t)*(1.-t);
    let b=0.5*t*t;
    return vec3f(a,1.-a-b,b);
}
fn backdrop(point:vec2f,size:vec2u,stride:u32)->vec4f {
    if stride==1u {
        let p=clamp(point-0.5,vec2f(0),vec2f(size)-1.);
        let i=vec2u(p);
        let j=min(i+vec2u(1),size-vec2u(1));
        let f=fract(p);
        return mix(mix(textureLoad(snapshot,i,0),textureLoad(snapshot,vec2u(j.x,i.y),0),f.x),
                   mix(textureLoad(snapshot,vec2u(i.x,j.y),0),textureLoad(snapshot,j,0),f.x),f.y);
    }
    let p=point/f32(stride);
    let wx=weights(fract(p.x));
    let wy=weights(fract(p.y));
    let limit=vec2i((size-vec2u(1))/stride);
    var acc=vec4f(0);
    for(var j=0;j<3;j++){
        for(var i=0;i<3;i++){
            let loc=clamp(vec2i(floor(p))+vec2i(i,j)-vec2i(1),vec2i(0),limit);
            acc+=textureLoad(reduced,loc,0)*(wx[i]*wy[j]);
        }
    }
    return acc;
}

fn dim_srgb(k:f32)->f32 {
    return pow(clamp(k,0.,1.),0.45454545);
}
fn dim_srgb3(k:vec3f)->vec3f {
    return pow(clamp(k,vec3f(0.),vec3f(1.)),vec3f(0.45454545));
}
fn gauss1(x:f32,sigma:f32)->f32 {
    let t=x/max(sigma,0.001);
    return exp(-0.5*t*t);
}
// Continuous G2 squircle SDF for cards while preserving exact circular semicircles on full pills.
fn sd_glass(uv:vec2f,halfsize:vec2f,r:f32)->f32 {
    let min_half=min(halfsize.x,halfsize.y);
    let e=1.52866483*r;
    if r>0.5 && e<min_half*0.98 {
        let q=halfsize-abs(uv);
        let v=vec2f(e)-q;
        if v.x<=0. || v.y<=0. {
            return max(-q.x,-q.y);
        }
        let u=atan2(v.y,v.x)*1.27323954-1.;
        let u2=u*u;
        return length(v)-e*(1.14602295+u2*(-0.37573161+u2*(0.30796609-0.07724354*u2)));
    }
    let d=abs(uv)-halfsize+r;
    return length(max(d,vec2f(0)))+min(0.,max(d.x,d.y))-r;
}
fn smin_poly(a:f32,b:f32,k:f32)->f32 {
    let h=max(k-abs(a-b),0.)/max(k,0.0001);
    return min(a,b)-h*h*k*0.25;
}
fn sd_liquid(uv:vec2f,halfsize:vec2f,r:f32,tail:vec3f)->f32 {
    let d_main=sd_glass(uv,halfsize,r);
    if tail.z<=0.5 {return d_main;}
    let tail_r=clamp(min(halfsize.x,halfsize.y)*0.56,4.,22.);
    let d_drop=length(uv-tail.xy)-tail_r;
    return smin_poly(d_main,d_drop,tail.z);
}
// Deterministic integer hash in [0, 1) for static anti-banding dither (0 GPU-adapter drift).
fn hash_u32(x:u32)->f32 {
    var h=x*747796405u+2891336453u;
    h=((h>>((h>>28u)+4u))^h)*277803737u;
    h=(h>>22u)^h;
    return f32(h&0x00ffffffu)*(1./16777216.);
}

fn eval_liquid(
    local:vec2f,
    uv:vec2f,
    size:vec2u,
    stride:u32,
    halfsize:vec2f,
    r:f32,
    tint:vec4f,
    p0:f32,
    p1:f32,
    spread:f32,
    p3:f32,
    p4:f32,
    p5:f32,
    spec_mul:f32,
    abs_mul:f32,
    rim_w:f32,
    sat_mul:f32,
    con_mul:f32,
    dither:f32,
    tail:vec3f,
)->vec4f {
    let dist=sd_liquid(uv,halfsize,r,tail);
    let cov=clamp(0.5-dist,0.,1.);
    if cov<=0. {return vec4f(0.);}
    let min_half=max(min(halfsize.x,halfsize.y),1.);
    let bevel=min(p0,min_half);
    // Smooth rounded refraction field: corner radius at least as wide as the bevel
    // so refraction curves smoothly round corners with zero diagonal creases.
    let field_r=min(max(r,bevel),min_half);
    let df=abs(uv)-halfsize+field_r;
    let f_corner=length(max(df,vec2f(0)));
    let f_band=max(1.,min(bevel*0.45,field_r*0.65));
    let f_axis=smoothstep(-f_band,f_band,df.x-df.y);
    var way=normalize(vec2f(f_axis,1.-f_axis));
    if f_corner>0. {
        way=normalize(mix(way,max(df,vec2f(0))/f_corner,smoothstep(0.,f_band,f_corner)));
    }
    way*=sign(uv+vec2f(1e-5));
    if tail.z>0.5 {
        let eps=1.25;
        let gx=sd_liquid(uv+vec2f(eps,0.),halfsize,r,tail)-sd_liquid(uv-vec2f(eps,0.),halfsize,r,tail);
        let gy=sd_liquid(uv+vec2f(0.,eps),halfsize,r,tail)-sd_liquid(uv-vec2f(0.,eps),halfsize,r,tail);
        let g=vec2f(gx,gy);
        let gl=length(g);
        if gl>0.0001 {way=g/gl;}
    }
    // True convex circular-arc bezel pull: strongest at outer lip, zero across flat interior.
    let depth_in=max(-dist,0.);
    let x=clamp(depth_in/max(bevel,1.),0.,1.);
    let u=1.-x;
    let bezel_pull=1.-sqrt(max((2.-x)*x,0.));
    let ht=pow(x,0.7142857);
    let height_val=sqrt(max(1.-(1.-ht)*(1.-ht),0.));
    let ior=max(p4,1.05);
    let ior_gain=clamp((ior-1.)*1.85,0.3,1.35);
    var mag_shift=vec2f(0);
    if p3>1.001 {
        mag_shift=uv*(1.-1./p3)*mix(0.35,1.,height_val);
        let mlen=length(mag_shift);
        if mlen>20. {mag_shift*=20./mlen;}
    }
    let raw_ray=way*(p1*bezel_pull*ior_gain)+mag_shift;
    let rlen=length(raw_ray);
    let cap=min(p1+22.,64.);
    let ray=select(raw_ray,raw_ray*(cap/max(rlen,0.0001)),rlen>cap);
    // Physical Fresnel & subtle zenith studio reflection.
    let slope=u*u*(1.6+3.4*u);
    let ci=inverseSqrt(1.+slope*slope);
    let f0=(ior-1.)/(ior+1.);
    let reflectance=mix(f0*f0,1.,pow(1.-ci,5.));
    let ny=uv.y/max(halfsize.y,1.);
    let nx=uv.x/max(halfsize.x,1.);
    let top_val=(1.-smoothstep(-0.08,0.78,ny))*(1.-nx*0.12)*0.068*p5;
    let top_dim=dim_srgb3(vec3f(1.)-vec3f(1.,1.,0.76)*top_val);
    // 3-zone volumetric inner bevel shading (tight lip + deep curve + Gaussian contour ring).
    let up=max(-way.y,0.);
    let right=max(way.x,0.);
    let left=max(-way.x,0.);
    let down=max(way.y,0.);
    let inner_s=0.084*abs_mul*clamp(p5,0.35,1.4);
    let inner_band=smoothstep(-bevel*0.20,-bevel*0.024,dist);
    let deep_band=smoothstep(-bevel*0.73,-bevel*0.13,dist);
    let hx=(dist+bevel*0.45)/max(bevel*0.26,1.);
    let ring=exp(-hx*hx);
    let d_lip=dim_srgb(1.-inner_band*(up+left*0.6+right*0.3+down*0.15)*inner_s*1.35);
    let d_deep=dim_srgb(1.-deep_band*left*inner_s*0.92);
    let d_ring=dim_srgb(1.-ring*(right*0.72+up*0.45+left*0.38+down*0.24)*inner_s*1.02);
    let attenuation=top_dim*(d_lip*d_deep*d_ring);
    // Razor-thin directional optical rim (~0.95px thread matching Apple/Rune glass):
    // crisp catchlight where the curved rim faces the key light, softer opposite echo,
    // vanishing cleanly across perpendicular corners with only a faint hairline lip.
    let key=dot(way,vec2f(-0.68,-0.73));
    let facing=max(key,0.);
    let away=max(-key,0.);
    let sky=clamp(0.5-0.5*ny,0.,1.);
    let rim_core=select(0.,gauss1(depth_in-rim_w*0.58,max(rim_w*0.36,0.32)),rim_w>0.001);
    let rim_lip=select(0.,gauss1(depth_in-0.32,0.38)*0.09,rim_w>0.001);
    let rim_spec=rim_core*(0.52*pow(facing,2.6)+0.22*pow(away,3.0))*spec_mul;
    // Outward ambient color pickup along curved rim (zero extra textures).
    var rim_tint=vec3f(1.);
    if rim_w>0.001 && p5>0. {
        let look=min(p1*0.65,14.);
        let seen=backdrop(local+way*look,size,stride).rgb;
        let seen_max=max(max(seen.r,seen.g),seen.b);
        let bounce=mix(vec3f(1.),seen/max(seen_max,0.001),smoothstep(0.12,0.55,seen_max)*0.65);
        rim_tint=mix(vec3f(1.),bounce,clamp(down*0.55+right*0.35,0.,0.75));
    }
    // Warm lower-edge caustic gathering inside the bottom bevel.
    let depth_norm=clamp(1.-height_val,0.,1.);
    let caustic=vec3f(1.,0.92,0.85)*(smoothstep(0.68,0.98,depth_norm)*down*0.16*spec_mul*p5);
    let outer_edge_dark=(1.-smoothstep(0.,0.75,depth_in))*0.10*abs_mul;
    let fres=pow(u,3.)*(0.045*(0.25+0.75*sky)+0.055*pow(facing,4.)*spec_mul)+reflectance*u*u*0.04;
    let shine=clamp((rim_spec+rim_lip+fres)*p5,0.,0.68);
    // Backdrop sample with 7-tap white-conserving CIE spectral dispersion along the bevel bend.
    var sample=backdrop(local-ray,size,stride);
    if spread>0. && dot(ray,ray)>0.16 {
        let delta=ray*spread;
        let s0=backdrop(local-ray-delta,size,stride).rgb;
        let s1=backdrop(local-ray-delta*0.6667,size,stride).rgb;
        let s2=backdrop(local-ray-delta*0.3333,size,stride).rgb;
        let s3=sample.rgb;
        let s4=backdrop(local-ray+delta*0.3333,size,stride).rgb;
        let s5=backdrop(local-ray+delta*0.6667,size,stride).rgb;
        let s6=backdrop(local-ray+delta,size,stride).rgb;
        // White-conserving CIE spectral weights (each RGB channel sums to exactly 1.0).
        let spec_rgb=s0*vec3f(0.34,0.02,0.00)
            +s1*vec3f(0.38,0.14,0.00)
            +s2*vec3f(0.22,0.26,0.02)
            +s3*vec3f(0.04,0.32,0.08)
            +s4*vec3f(0.00,0.20,0.28)
            +s5*vec3f(0.00,0.06,0.38)
            +s6*vec3f(0.02,0.00,0.24);
        sample=vec4f(min(spec_rgb,vec3f(sample.a)),sample.a);
    } else if spread>0. {
        let sr=backdrop(local-ray*(1.-spread),size,stride);
        let sb=backdrop(local-ray*(1.+spread),size,stride);
        sample=vec4f(min(sr.r,sample.a),sample.g,min(sb.b,sample.a),sample.a);
    }
    let luma=dot(sample.rgb,vec3f(0.2126,0.7152,0.0722));
    // Compressive frost lift (inspired by macOS 26 regular glass) + static anti-banding dither.
    let frost_k=select(0.,clamp(f32(stride-1u)*0.22,0.,0.72),stride>1u);
    let eff_sat=sat_mul*(1.+0.22*frost_k);
    var chroma=max(mix(vec3f(luma),sample.rgb,eff_sat),vec3f(0.));
    if frost_k>0. {
        chroma=chroma*(1.-0.12*frost_k)+vec3f(0.038*frost_k*sample.a)+vec3f(dither*sample.a);
    }
    let color=clamp((chroma-sample.a*0.5)*con_mul+sample.a*0.5,vec3f(0),vec3f(sample.a));
    let lit_color=min(color*attenuation+caustic*sample.a,vec3f(sample.a));
    let tinted=mix(vec4f(lit_color,sample.a),vec4f(tint.rgb,1.),tint.a);
    let edged=vec4f(tinted.rgb*(1.-outer_edge_dark),tinted.a);
    let glow_rgb=min(edged.rgb+rim_tint*shine*edged.a*0.72,vec3f(edged.a));
    let final_glass=mix(vec4f(glow_rgb,edged.a),vec4f(rim_tint,1.),shine*0.28);
    return vec4f(final_glass.rgb*cov,cov);
}

@fragment fn glass_main(v:Vertex)->@location(0) vec4f {
    let b=v.base;
    let local=v.pos.xy-vec2f(pair(b));
    let size=pair(b+2u);
    let stride=words[b+4u];
    let uv=v.pos.xy-bitcast<vec2f>(pair(b+5u));
    let halfsize=bitcast<vec2f>(pair(b+7u));
    let r=min(scalar(b+9u),min(halfsize.x,halfsize.y));
    let mode=words[b+13u];
    let p0=scalar(b+14u);
    let tail_pack=words[b+21u];
    let tx_u=tail_pack&255u;
    let ty_u=(tail_pack>>8u)&255u;
    let tail=vec3f(
        f32(select(i32(tx_u),i32(tx_u)-256,tx_u>=128u)),
        f32(select(i32(ty_u),i32(ty_u)-256,ty_u>=128u)),
        f32((tail_pack>>16u)&255u),
    );
    let dist=select(
        length(max(abs(uv)-halfsize+r,vec2f(0)))+min(0.,max((abs(uv)-halfsize+r).x,(abs(uv)-halfsize+r).y))-r,
        sd_liquid(uv,halfsize,r,tail),
        mode==1u && p0>0.
    );
    if dist>=1.0 {discard;}
    let original=textureLoad(snapshot,vec2u(local)-vec2u(0,v.row),0);
    let tint=unpack4x8unorm(words[b+10u]);
    let sat_mul=f32(words[b+11u])*0.01;
    let con_mul=f32(words[b+12u])*0.01;
    let p1=scalar(b+15u);
    let spread=f32(words[b+16u])*0.01;
    let p3=scalar(b+17u);
    let p4=scalar(b+18u);
    let p5=scalar(b+19u);
    let opt_pack=words[b+20u];
    let spec_mul=f32(opt_pack&255u)*0.01;
    let abs_mul=f32((opt_pack>>8u)&255u)*0.01;
    let rim_w=f32((opt_pack>>16u)&255u)*0.01;
    if mode==1u && p0>0. {
        let px_u=vec2u(v.pos.xy);
        let dither=(hash_u32(px_u.x+px_u.y*7919u)-hash_u32(px_u.x*3571u+px_u.y*104729u))*(1.5/255.);
        let bevel=min(p0,max(min(halfsize.x,halfsize.y),1.));
        if -dist<bevel+1.5 {
            // 4x rotated-grid supersampling across the curved bevel & AA silhouette only.
            let offs=array(
                vec2f(-0.125,-0.375),
                vec2f(0.375,-0.125),
                vec2f(0.125,0.375),
                vec2f(-0.375,0.125)
            );
            var acc=vec4f(0.);
            for(var k=0;k<4;k++){
                let o=offs[k];
                acc+=eval_liquid(
                    local+o,uv+o,size,stride,halfsize,r,tint,
                    p0,p1,spread,p3,p4,p5,spec_mul,abs_mul,rim_w,sat_mul,con_mul,dither,tail
                );
            }
            acc*=0.25;
            if acc.a<=0. {discard;}
            return vec4f(original.rgb*(1.-acc.a)+acc.rgb,original.a*(1.-acc.a)+acc.a);
        }
        let s=eval_liquid(
            local,uv,size,stride,halfsize,r,tint,
            p0,p1,spread,p3,p4,p5,spec_mul,abs_mul,rim_w,sat_mul,con_mul,dither,tail
        );
        if s.a<=0. {discard;}
        return vec4f(original.rgb*(1.-s.a)+s.rgb,original.a*(1.-s.a)+s.a);
    }
    let coverage=clamp(0.5-dist,0.,1.);
    if coverage==0. {discard;}
    var ray=vec2f(0);
    var shine=0.;
    var attenuation=vec3f(1.);
    if mode==2u && p0>0. {
        // Cylindrical fluted glass ribs along angle p3.
        let ca=cos(p3);
        let sa=sin(p3);
        let coord=uv.x*ca-uv.y*sa;
        // The derivative of a cosine rib vanishes at crest and groove.
        let angle=6.2831853*(fract(coord/max(p0,2.))-0.5);
        let relief=p5*smoothstep(2.,6.,p0);
        let slope=sin(angle);
        let rib_dir=vec2f(ca,-sa);
        ray=rib_dir*(-slope*p1*relief);
        let hl=p4*relief;
        attenuation=vec3f(1.-hl*(0.065*(1.-cos(angle))+0.11*max(slope,0.)));
        let sheen=hl*0.33*pow(max(0.,-slope),4.);
        let rim=(1.-smoothstep(0.,1.8,-dist))*0.25*hl;
        shine=clamp(sheen+rim,0.,0.75);
    }
    var sample=backdrop(local-ray,size,stride);
    if spread>0. && mode==2u {
        let sr=backdrop(local-ray*(1.-spread),size,stride);
        let sb=backdrop(local-ray*(1.+spread),size,stride);
        sample=vec4f(min(sr.r,sample.a),sample.g,min(sb.b,sample.a),sample.a);
    }
    let luma=dot(sample.rgb,vec3f(0.2126,0.7152,0.0722));
    let chroma=mix(vec3f(luma),sample.rgb,sat_mul);
    let color=clamp((chroma-sample.a*0.5)*con_mul+sample.a*0.5,vec3f(0),vec3f(sample.a));
    let tinted=mix(vec4f(color*attenuation,sample.a),vec4f(tint.rgb,1.),tint.a);
    return mix(original,mix(tinted,vec4f(1.),shine),coverage);
}

@fragment fn glass_fg_blur(v:Vertex)->@location(0) vec4f {
    let b=v.base;
    let local=v.pos.xy-vec2f(pair(b));
    let size=pair(b+2u);
    let stride=words[b+4u];
    let uv=v.pos.xy-bitcast<vec2f>(pair(b+5u));
    let halfsize=bitcast<vec2f>(pair(b+7u));
    let r=min(scalar(b+9u),min(halfsize.x,halfsize.y));
    let d=abs(uv)-halfsize+r;
    let dist=length(max(d,vec2f(0)))+min(0.,max(d.x,d.y))-r;
    let coverage=clamp(0.5-dist,0.,1.);
    if coverage==0. {discard;}
    let sample=backdrop(local,size,stride);
    return sample*coverage;
}
