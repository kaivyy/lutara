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
    let bevel=scalar(b+13u);
    var ray=vec2f(0);
    var shine=0.;
    var attenuation=1.;
    if bevel>0. {
        var normal=select(vec2f(0,1),vec2f(1,0),d.x>d.y);
        if corner>0. {normal=max(d,vec2f(0))/corner;}
        normal*=sign(uv);
        // Circular bevel, air to glass at an effective index of 1.46.
        let sine=0.96*clamp(1.+dist/bevel,0.,1.);
        let cosine=sqrt(1.-sine*sine);
        let transmitted=sine/1.46;
        let ct=sqrt(1.-transmitted*transmitted);
        ray=normal*scalar(b+14u)*(sine*ct-cosine*transmitted);
        attenuation=exp(-0.09*(1./ct-1.));
        let fresnel=0.035+0.965*pow(1.-cosine,5.);
        let spec=pow(max(0.,dot(normal,vec2f(-0.6,-0.8))),6.);
        shine=clamp(sine*sine*(fresnel+0.6*spec),0.,1.);
    }
    var sample=backdrop(local-ray,size,stride);
    let spread=f32(words[b+15u])*0.01;
    if spread>0. {
        let second=backdrop(local-ray*(1.+spread),size,stride);
        sample.b=min(second.b,sample.a);
    }
    let luma=dot(sample.rgb,vec3f(0.2126,0.7152,0.0722));
    let chroma=mix(vec3f(luma),sample.rgb,f32(words[b+11u])*0.01);
    let color=clamp((chroma-sample.a*0.5)*(f32(words[b+12u])*0.01)+sample.a*0.5,vec3f(0),vec3f(sample.a));
    let tinted=mix(vec4f(color*attenuation,sample.a),vec4f(tint.rgb,1.),tint.a);
    return mix(original,mix(tinted,vec4f(1.),shine),coverage);
}
