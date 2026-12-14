// All texture loads are premultiplied display-space UNORM, including alpha.
@group(0) @binding(0) var<storage,read> words:array<u32>;
@group(0) @binding(1) var snapshot:texture_2d<f32>;
@group(0) @binding(2) var reduced:texture_2d<f32>;

struct Vertex {
    @builtin(position) pos:vec4f,
    @location(0) @interpolate(flat) base:u32,
    @location(1) @interpolate(flat) row:u32,
}
@vertex fn vs(@builtin(vertex_index) i:u32,@builtin(instance_index) base:u32)->Vertex {
    let p=array(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3));
    return Vertex(vec4f(p[i%3u],0,1),base,i/3u);
}
fn pair(b:u32)->vec2u {return vec2u(words[b],words[b+1u]);}
fn scalar(b:u32)->f32 {return bitcast<f32>(words[b]);}

@fragment fn down(v:Vertex)->@location(0) vec4f {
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

@fragment fn glass(v:Vertex)->@location(0) vec4f {
    let b=v.base;
    let local=v.pos.xy-vec2f(pair(b));
    let size=pair(b+2u);
    let stride=words[b+4u];
    let uv=v.pos.xy-bitcast<vec2f>(pair(b+5u));
    let halfsize=bitcast<vec2f>(pair(b+7u));
    let r=min(scalar(b+9u),min(halfsize.x,halfsize.y));
    let d=abs(uv)-halfsize+r;
    let corner=length(max(d,vec2f(0)));
    let dist=corner+min(0.,max(d.x,d.y))-r;
    let coverage=clamp(0.5-dist,0.,1.);
    if coverage==0. {discard;}
    let original=textureLoad(snapshot,vec2u(local)-vec2u(0,v.row),0);
    let tint=unpack4x8unorm(words[b+10u]);
    let mode=words[b+13u];
    let p0=scalar(b+14u);
    let p1=scalar(b+15u);
    let spread=f32(words[b+16u])*0.01;
    let p3=scalar(b+17u);
    let p4=scalar(b+18u);
    let p5=scalar(b+19u);
    let opt_pack=words[b+20u];
    let spec_mul=f32(opt_pack&255u)*0.01;
    let abs_mul=f32((opt_pack>>8u)&255u)*0.01;
    let rim_w=f32((opt_pack>>16u)&255u)*0.01;
    var ray=vec2f(0);
    var shine=0.;
    var attenuation=1.;
    if mode==1u && p0>0. {
        // Blend the two side gradients across the medial diagonal instead of
        // abruptly changing refraction direction inside a rounded corner.
        let band=max(1.,min(p0*0.4,r*0.6));
        let axis=smoothstep(-band,band,d.x-d.y);
        var normal=normalize(vec2f(axis,1.-axis));
        if corner>0. {
            normal=normalize(mix(normal,max(d,vec2f(0))/corner,smoothstep(0.,band,corner)));
        }
        normal*=clamp(uv/max(vec2f(1.),0.12*halfsize),vec2f(-1.),vec2f(1.));
        let u=1.-clamp(-dist/max(p0,1.),0.,1.);
        // Rounded shoulder and shallow crown. Compute tan(i-t) without inverse trig.
        let slope=u*u*(1.4+3.1*u);
        let ci=inverseSqrt(1.+slope*slope);
        let si=slope*ci;
        let ior=max(p4,1.05);
        let st=si/ior;
        let ct=sqrt(max(1.-st*st,0.04));
        let bend=clamp((si*ct-ci*st)/(ci*ct+si*st),0.,1.);
        var mag_shift=vec2f(0);
        if p3>1.001 {
            mag_shift=uv*(1.-1./p3);
            let mlen=length(mag_shift);
            if mlen>20. {mag_shift*=20./mlen;}
        }
        let crown=uv/max(halfsize,vec2f(1.));
        let raw_ray=p1*(normal*bend+crown*0.13*(1.-bend))+mag_shift;
        let rlen=length(raw_ray);
        let cap=min(p1+20.,64.);
        ray=select(raw_ray,raw_ray*(cap/max(rlen,0.0001)),rlen>cap);
        let f0=(ior-1.)/(ior+1.);
        let reflectance=mix(f0*f0,1.,pow(1.-ci,5.));
        let key=dot(normal,vec2f(-0.6,-0.8));
        let glint=pow(max(key,0.),4.)+0.46*pow(max(-key,0.),6.);
        let shoulder=1.-smoothstep(0.,0.31,abs(si-0.77));
        let rim=select(0.,1.-smoothstep(0.,rim_w,-dist),rim_w>0.001);
        attenuation=exp(-0.10*abs_mul*(1./ct-1.))*(1.-0.07*abs_mul*u*u*(1.-glint));
        shine=clamp((reflectance*u*u+glint*shoulder*0.18*spec_mul+rim*(0.12+0.38*glint))*p5,0.,0.84);
    } else if mode==2u && p0>0. {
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
        attenuation=1.-hl*(0.065*(1.-cos(angle))+0.11*max(slope,0.));
        let sheen=hl*0.33*pow(max(0.,-slope),4.);
        let rim=(1.-smoothstep(0.,1.8,-dist))*0.25*hl;
        shine=clamp(sheen+rim,0.,0.75);
    }
    var sample=backdrop(local-ray,size,stride);
    if spread>0. && (mode==1u || mode==2u) {
        let sr=backdrop(local-ray*(1.-spread),size,stride);
        let sb=backdrop(local-ray*(1.+spread),size,stride);
        sample=vec4f(min(sr.r,sample.a),sample.g,min(sb.b,sample.a),sample.a);
    }
    let luma=dot(sample.rgb,vec3f(0.2126,0.7152,0.0722));
    let chroma=mix(vec3f(luma),sample.rgb,f32(words[b+11u])*0.01);
    let color=clamp((chroma-sample.a*0.5)*(f32(words[b+12u])*0.01)+sample.a*0.5,vec3f(0),vec3f(sample.a));
    let tinted=mix(vec4f(color*attenuation,sample.a),vec4f(tint.rgb,1.),tint.a);
    return mix(original,mix(tinted,vec4f(1.),shine),coverage);
}

@fragment fn fg_blur(v:Vertex)->@location(0) vec4f {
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
