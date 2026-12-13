// Separate fragment pipeline. The vertex layout and ordered quad stream are shared.
// Storage words at mask.x are documented beside pack() in accent.rs.
fn value(i:u32)->f32 {return bitcast<f32>(masks[i]);}
fn pair(i:u32)->vec2f {return vec2f(value(i),value(i+1u));}
fn sat(x:f32)->f32 {return clamp(x,0.,1.);}
fn bell(x:f32)->f32 {return exp2(-x*x);}

fn perimeter(p:vec2f,half_size:vec2f,r:f32)->f32 {
    let a=half_size-vec2f(r);
    let d=abs(p)-a;
    let quarter=a.x+a.y+1.570796327*r;
    var s=abs(p.x);
    if min(d.x,d.y)>0. {
        s=a.x+r*atan2(d.x,d.y);
    } else if d.x>d.y { s=quarter-abs(p.y); }
    let top=0.25*sat(s/quarter);
    let right=select(top,0.5-top,p.y>0.);
    return select(right,1.-right,p.x<0.);
}

fn bolt(base:u32,t:f32,lateral:f32,tip:f32)->f32 {
    let n=masks[base+15u];
    let p=sat(t)*f32(n);
    let i=min(u32(p),n-1u);
    let knots=pair(base+18u+i);
    let offset=mix(knots.x,knots.y,p-f32(i));
    return length(vec2f(lateral-offset,tip));
}

fn grain(cell:vec2u,seed:u32)->f32 {
    var k=(cell.x*7919u)^(cell.y*104729u)^seed;
    k^=k>>16u;
    k*=0x7feb352du;
    k^=k>>15u;
    return f32(k&255u)/127.5-1.;
}

@fragment fn accent(v:Vertex)->@location(0) vec4f {
    let b=v.mask.x;
    let kind=v.mask.z;
    let scale=value(b+4u);
    let p=(v.position.xy-pair(b+16u))/scale;
    let h=max(v.corner.xy,vec2f(0.5))/scale;
    let r=v.corner.z/scale;
    let q=abs(p)-h+r;
    let d=length(max(q,vec2f(0)))+min(max(q.x,q.y),0.)-r;
    let inside=sat(0.5-d*scale);
    let uv=clamp(0.5+0.5*p/h,vec2f(0),vec2f(1));
    let origin=pair(b+2u);
    let radius=value(b+5u);
    let width=value(b+6u);
    let second=unpack4x8unorm(masks[b+10u]);
    var ink=v.color;
    var alpha=inside;
    if kind<=1u {
        var dist=0.;
        if kind==0u {
            dist=bolt(b,perimeter(p,h,r),d,0.);
            alpha=1.;
        } else {
            let axis=pair(b+13u)-origin;
            let len=max(length(axis),1.);
            let local=p+h-origin;
            let along=dot(local,axis)/len;
            dist=bolt(b,along/len,dot(local,vec2f(-axis.y,axis.x))/len,along-clamp(along,0.,len));
        }
        let hot=bell(dist/width);
        ink=mix(ink,second,hot);
        alpha*=sat(hot+0.63*bell(dist/radius));
    } else if kind<=4u {
        let z=max(abs(d)-width,0.)/radius;
        let haze=(0.47*bell(1.8*z)+0.25*bell(0.94*z))*sat(4.-2.*z);
        let side=1.-inside*(1.-value(b+8u));
        let edge=select(bell(d/0.95),0.,kind==2u);
        if kind==4u { ink=mix(ink,second,sat(0.5+0.65*(uv.x-uv.y))); }
        ink=mix(ink,vec4f(1.,1.,1.,ink.a),0.8*edge);
        alpha=haze*side+edge;
    } else if kind==6u {
        let facing=sat(dot(p/h,origin)*0.7+0.35);
        alpha*=facing*(0.38*bell(d/radius)+0.9*bell(d/1.6));
    } else if kind==7u {
        let f=uv*uv*(3.-2.*uv);
        let c=unpack4x8unorm(masks[b+11u]);
        let e=unpack4x8unorm(masks[b+12u]);
        ink=mix(mix(ink,second,f.x),mix(e,c,f.x),f.y);
        let noise=grain(vec2u(floor((p+h)/width)),masks[b+9u]);
        ink=vec4f(clamp(ink.rgb+noise*value(b+7u),vec3f(0),vec3f(1)),ink.a);
    } else {
        let delta=2.*h*origin-h;
        let dist=length(p-delta);
        if kind==5u {
            let z=dist/radius;
            alpha*=0.72*bell(1.4*z)+0.28*bell(4.*z);
        } else {
            let t=value(b+1u);
            let reach=length(h+abs(delta));
            alpha*=bell((dist-reach*t*(2.-t))/(2.+6.*t));
        }
    }
    alpha=ink.a*sat(alpha*value(b));
    return vec4f(ink.rgb*alpha,alpha);
}
