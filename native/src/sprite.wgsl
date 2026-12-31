@group(0) @binding(0) var atlas: texture_2d_array<f32>;
@group(0) @binding(1) var linear: sampler;
// First vector is written on resize. The remainder mirrors light::Light.
struct Frame {
 screen:vec4f,
 direction:vec4f,
 ambient:vec4f,
 shaft:vec4f,
 shop:vec4f,
 climate:vec4f,
 cells:array<vec4f,4>,
};
@group(0) @binding(2) var<uniform> frame:Frame;
@group(0) @binding(3) var movie:texture_2d<f32>;
@group(1) @binding(0) var atmosphere:texture_2d<f32>;
struct Out {
 @builtin(position) pos: vec4f,
 @location(0) uv: vec2f,
 @location(1) color: vec4f,
 @location(2) style: vec4f,
 @location(3) local: vec2f,
};
@vertex fn vs(@builtin(vertex_index) id:u32,@location(0) rect:vec4f,@location(1) uv:vec4f,@location(2) color:vec4f,@location(3) style:vec4f)->Out {
 var o: Out;
 if style.w<0. {
    // A single triangle uses the first three vertices of the standard quad.
    let v=array<vec3f,3>(rect.xyz,uv.xyz,style.xyz)[min(id,2u)];
    let eye=frame.screen.xy*0.5+vec2f(0.,1120.);
    let projected=v.xy+((v.xy-eye)*0.42-vec2f(0.,650.))*v.z/(1800.-v.z);
    let p=select(projected,v.xy,style.w< -1.1);
    o.pos=vec4f(p/frame.screen.xy*vec2f(2,-2)+vec2f(-1,1),0.94-v.z/800.,1.);
    // Actual triangle normals relight the painted facets on both coasts.
    let cross_product=cross(uv.xyz-rect.xyz,style.xyz-rect.xyz);
    let n=cross_product/max(0.0001,length(cross_product));
    // Vertical walls have zero Z. Camera rounding (including fused
    // products) must not switch the sun-facing side between frames.
    let front=select(-n,n,n.z>=-0.0001);
    let lambert=max(0.,dot(front,frame.direction.xyz));
    var tint=illumination(lambert,1.);
    if style.w< -1.5 {
        let i=min(id,2u);
        o.uv=vec2f(-2.-vec3f(rect.w,uv.w,style.w)[i],color[i]);
        o.style.z=color.w;
        let shop=mix(tint,vec3f(1.05,0.69,0.30),frame.ambient.w*0.52);
        o.color=vec4f(shop,1.);
        o.style.w=-1.;
        return o;
    }
    o.style.z=-4.;
    var paint=pow(color.rgb,vec3f(2.2));
    if style.w> -1.1 {
        let map=frame.shop.zw+(v.xy-frame.screen.xy*0.5)/frame.climate.y;
        let ice=frost(map);
        if rect.w>=2. {
            // The five-step paint ramp already contains directional shading.
            // Bounce sky light into the near wall, even with a high sun.
            let cap=select(0.,1.,rect.w==3.);
            let altitude=smoothstep(4.,67.,v.z/frame.climate.y);
            let bounce=mix(frame.ambient.rgb,vec3f(0.28,0.59,0.92),0.22+0.18*frame.direction.w);
            let rim=pow(1.-abs(front.z),3.)*lambert;
            tint=tint*0.49+bounce*(0.54+cap*0.25+0.11*altitude)*(1.-0.42*frame.ambient.a);
            paint+=vec3f(0.064,0.16,0.09)*altitude+0.22*rim*frame.shaft.rgb;
            paint=mix(paint,vec3f(0.69,0.92,1.),ice*(0.23+0.54*altitude));
        } else {
            paint=mix(paint,vec3f(0.76,0.94,1.),ice*smoothstep(0.24,0.93,front.z)*0.87);
        }
    }
    // Cool bounced light at the foot of cliffs, tree trunks and walls.
    if style.w> -1.1 {
        tint*=mix(vec3f(0.58,0.69,0.80),vec3f(1.),smoothstep(0.,38.,v.z/frame.climate.y));
    }
    let base=paint*tint;
    let window=mix(vec3f(0.08,0.37,0.47),vec3f(1.,0.61,0.13),frame.ambient.a);
    o.color=vec4f(select(base,window,rect.w==1.),color.a);
    return o;
 }
 let q=array<vec2f,6>(vec2f(0,0),vec2f(1,0),vec2f(0,1),vec2f(0,1),vec2f(1,0),vec2f(1,1))[id];
 if style.y < -16.5 || (style.y < -10.5 && style.y > -14.5) {
    let p=rect.xy+q*rect.zw;
    o.pos=vec4f(p/frame.screen.xy*vec2f(2,-2)+vec2f(-1,1),style.w,1.);
    o.uv=color.xy+q*style.z;
    o.local=q;
    o.style=vec4f(color.zw,style.y,style.x);
    o.color=uv;
    return o;
 }
 if style.y< -15.5 {
    let half_size=rect.zw*0.5;
    let pad=min(half_size.x,half_size.y)*0.24;
    o.local=(q*2.-1.)*(half_size+pad);
    o.pos=vec4f((rect.xy+o.local)/frame.screen.xy*vec2f(2,-2)+vec2f(-1,1),0.,1.);
    o.style=vec4f(half_size,style.y,color.x);
    return o;
 }
 if style.y< -14.5 {
    // Four adjacent DEM posts. Both triangles share the same projected
    // corners with their neighbours, including on the edge of the sea.
    let index=array<u32,6>(0u,1u,2u,2u,1u,3u)[id];
    let height=uv[index];
    let z=clamp(height*0.065,0.,140.)*style.x;
    let raw=rect.xy+q*rect.zw;
    let off=raw-frame.screen.xy*0.5;
    let p=raw+(off*0.29-vec2f(0.,820.))*z/(1700.-z);
    let h=clamp(uv*0.065,vec4f(0.),vec4f(140.));
    let slope=select(h.yz-h.xx,h.ww-h.zy,id>2u)*style.x/rect.zw;
    o.pos=vec4f(p/frame.screen.xy*vec2f(2,-2)+vec2f(-1,1),1.,1.);
    o.local=off/style.x;
    o.uv=frame.shop.zw+o.local;
    let solar=f32((u32(style.z) >> (index*6u)) & 63u)/63.;
    o.color=vec4f(height,color[index],solar,style.x);
    o.style=vec4f(slope,style.y,0.);
    return o;
 }
 if style.y< -9.5 {
    o.pos=vec4f(q*vec2f(2,-2)+vec2f(-1,1),0.,1.);
    o.uv=(uv.xy+(vec2f(0.16,0.)+q*vec2f(0.68,0.97))*uv.zw)/frame.screen.zw;
    o.local=(q*frame.screen.xy-rect.xy)/rect.z;
    o.style=vec4f(q,style.y,rect.w);
    o.color=color;
    return o;
 }
 if style.y< -7.5 {
    let p=rect.xy+(q-0.5)*rect.zw;
    o.pos=vec4f(p/frame.screen.xy*vec2f(2,-2)+vec2f(-1,1),0.,1.);
    o.local=(q-0.5)*2.75;
    o.style=vec4f(uv.zw,style.y,0.);
    o.uv=uv.xy;
    o.color=color;
    return o;
 }
 // A pair of triangles sharing the original tile UVs and four elevations.
 if style.y>=0. && (style.z==2. || style.z==3. || style.z==6.) {
    let height=color[array<u32,6>(0u,1u,2u,2u,1u,3u)[id]];
    let eye=frame.screen.xy*0.5+vec2f(0.,830.);
    let p=eye+(rect.xy+q*rect.zw-eye)*(1800./(1800.-height));
    let offset=q*rect.zw/style.x;
    o.pos=vec4f(p/frame.screen.xy*vec2f(2,-2)+vec2f(-1,1),1.,1.);
    o.uv=(uv.xy+offset)/frame.screen.zw;
    o.style=vec4f(0.,0.,style.yz);
    o.local=uv.zw+offset;
    o.color=vec4f(height/style.x,0.,0.,1.);
    return o;
 }
 let local=(q-0.5)*rect.zw;
 let p=rect.xy+local*cos(style.x)+vec2f(-local.y,local.x)*sin(style.x);
 o.pos=vec4f(p/frame.screen.xy*vec2f(2,-2)+vec2f(-1,1),style.w,1);
 o.uv=(uv.xy+0.5+q*(uv.zw-1.))/frame.screen.zw;
 if style.y < -1.5 {
    o.uv=uv.xy+local/uv.z;
    o.color=vec4f(uv.w,color.xyz);
 }
 o.style=vec4f(rect.zw*0.5,style.yz);
 if style.y>=-1.5 {o.color=vec4f(pow(color.rgb,vec3f(2.2)),color.a);}
 o.local=local;
 if style.y>=0. && style.z>=2. {
    o.local=color.xy+(q-0.5)*uv.zw;
    o.color=vec4f(1.);
 }
 return o;
}
fn hash(p:vec2f)->f32 {
    var v=fract(p.xyx*vec3f(0.1031,0.1030,0.0973));
    v+=dot(v,v.yzx+33.33);
    return fract((v.x+v.y)*v.z);
}
fn noise(p:vec2f)->f32 {
    let i=floor(p);
    let a=fract(p);
    let f=a*a*(3.-2.*a);
    return mix(mix(hash(i),hash(i+vec2f(1,0)),f.x),
               mix(hash(i+vec2f(0,1)),hash(i+vec2f(1)),f.x),f.y);
}
fn squall(q:vec2f,t:f32,kind:f32,flash:f32,foreground:bool)->vec4f {
    let r=length(q);
    let harsh=kind>0.5;
    let rim=select(vec3f(0.44,0.94,1.),vec3f(1.,0.58,0.14),harsh);
    let pulse=0.5+0.5*sin(t*5.);
    let shroud=1.-smoothstep(0.68,1.1,r);
    var c=vec3f(0.009,0.026,0.079)+flash*vec3f(0.32,0.36,0.65);
    var alpha=shroud*select(0.44,0.71,harsh);
    let angle=atan2(q.y,q.x);
    if kind>1.5 {
        let swirl=angle+3.9*r-t*2.1;
        let wisps=noise(vec2f(cos(swirl),sin(swirl))*5.+r*4.);
        let bands=sin(swirl*3.+wisps*2.)*0.36+wisps;
        let curl=smoothstep(0.05,0.21,r)*(1.-smoothstep(0.63,1.04,r));
        c=mix(c,vec3f(0.46,0.65,0.90),smoothstep(0.06,1.1,bands)*curl);
        // A thin upper spiral crosses the birds. Keep the warning ring
        // and the darker body of the storm on the ground pass.
        if foreground {
            let density=curl*smoothstep(0.0,1.25,bands);
            return vec4f(mix(vec3f(0.06,0.12,0.22),c,0.79),0.08*shroud+0.29*density);
        }
        alpha=0.88*shroud;
    } else if foreground {
        let vapor=noise(q*4.+vec2f(-0.57,0.29)*t);
        let density=select(0.17,0.29,harsh);
        return vec4f(mix(vec3f(0.09,0.19,0.32),vec3f(0.63,0.85,1.),vapor+flash*0.25),density*vapor*shroud);
    }
    let mark=smoothstep(-0.3,-0.1,cos(angle*28.-t*2.));
    let ring=(1.-smoothstep(0.005,0.013,abs(r-1.)))*mark;
    return vec4f(mix(c,rim,ring),max(alpha,ring*(0.62+pulse*0.30)));
}
fn cloud(q:vec2f,storm:bool,flash:f32,gap:f32)->vec4f {
    let xy=q*vec2f(1.,1.32);
    let r=length(xy);
    let n=vec3f(xy,sqrt(max(0.,1.-r*r)));
    let light=dot(n,frame.direction.xyz);
    let shade=select(vec3f(0.10,0.24,0.43),vec3f(0.022,0.025,0.065),storm);
    let top=select(vec3f(0.92,0.99,1.),vec3f(0.30,0.33,0.49),storm);
    let incident=smoothstep(-0.23,1.08,light);
    let sky=mix(frame.ambient.rgb,vec3f(0.27,0.52,1.),0.24);
    let glow=mix(frame.ambient.rgb,frame.shaft.rgb,0.67)*vec3f(1.,0.94,0.98);
    let lit=top*glow*(0.68+gap*0.23);
    let violet=mix(shade*sky,vec3f(0.20,0.087,0.23),frame.direction.w*0.47);
    let c=mix(violet,lit,incident);
    let rim=smoothstep(0.69,0.99,r)*max(0.,light)*frame.shaft.rgb;
    let bounce=flash*(0.6+0.4*q.y);
    let fringe=(0.43+0.56*gap)*rim*frame.shaft.a;
    return vec4f(c+fringe+bounce*vec3f(0.55,0.61,0.97),1.-smoothstep(0.93,1.,r));
}
// Each travelling wave contributes height, the two horizontal derivatives,
// and crest compression. Reproject the surface once along the viewing ray.
fn wave(p:vec2f, k:vec2f, phase:f32, a:f32)->vec4f {
    let u=dot(p,k)+phase;
    let h=a*sin(u);
    return vec4f(h,k*(a*cos(u)),h*length(k));
}
fn sea(p:vec2f,t:f32,bass:f32,treble:f32,view:vec2f)->vec4f {
    let shelf=noise(p/410.+0.16*noise(p/113.));
    let bend=(noise(p/vec2f(158.,85.)+vec2f(t*0.13,0.))-0.5)*53.;
    let swell=wave(p,vec2f(-0.014,0.044),t*1.14,5.4+2.2*bass)
             +wave(p,vec2f(0.019,0.063),t*1.51,3.7);
    let q=p+vec2f(-0.29,0.84)*swell.x+vec2f(0.,bend);
    let w=wave(q,vec2f(-0.014,0.044),t*1.14,5.4+2.2*bass)
         +wave(q,vec2f(0.019,0.063),t*1.51,3.7)
         +wave(q,vec2f(-0.048,0.114),-t*2.24,1.54)
         +wave(q,vec2f(0.099,0.159),t*2.85,0.72)
         +wave(q,vec2f(-0.18,0.31),t*3.4,0.23);
    let ripple=noise(q/vec2f(17.,6.)+vec2f(0.2,t*0.89));
    let n=normalize(vec3f(-w.yz+vec2f(ripple-0.5)*0.2,1.));
    let eye=normalize(vec3f(0.1,0.54,1.));
    let sun=frame.direction.xyz;
    let night=frame.ambient.w;
    let gold=frame.direction.w;
    let body=mix(vec3f(0.007,0.073,0.178),vec3f(0.014,0.51,0.43),smoothstep(0.08,0.94,shelf));
    let fresnel=pow(1.-max(0.,dot(n,eye)),3.);
    let light=0.58+0.45*dot(n,sun)+w.x*0.012;
    let sky=mix(vec3f(0.36,0.74,0.96),frame.shaft.rgb,gold);
    let seaColor=mix(body*light,sky,0.04+fresnel*0.89);
    let glitter=pow(max(0.,dot(n,normalize(eye+sun))),164.)*smoothstep(0.28,0.83,ripple);
    let spray=smoothstep(0.66-0.08*treble,0.93,w.w+ripple*0.23);
    let caps=vec3f(0.64,0.95,1.)*spray*(0.4+0.29*bass);
    // A broken path of sun or moonlight follows the wave normals.
    let path=view.x-0.69*sun.x+0.41*n.x+0.11*(ripple-0.5);
    let sheen=exp(-path*path*11.)*(0.28+0.72*smoothstep(-0.7,0.28,-view.y));
    let flakes=pow(max(0.,1.-abs(n.y+0.12)),15.)*smoothstep(0.4,0.86,ripple);
    let reflection=(glitter*(0.30+0.61*treble)+sheen*(0.068+0.72*flakes))
        *frame.shaft.rgb*(0.56+0.85*gold+0.20*night);
    let moonFoam=night*spray*vec3f(0.02,0.18,0.31);
    let ice=frost(p);
    var water=seaColor;
    if ice>0. {
        let pack=smoothstep(0.31,0.93,ridge(p)+0.17*ripple);
        let winter=mix(vec3f(0.032,0.16,0.29),vec3f(0.31,0.63,0.75),pack);
        water=mix(seaColor,winter,ice*0.69);
    }
    return vec4f((water+caps)*frame.ambient.rgb+reflection+moonFoam,1.);
}
// Interpolate over two triangles per cell. The slope changes abruptly
// at the diagonal, keeping the rock facets consistent with the peak meshes.
fn facet(p:vec2f)->f32 {
    let cell=floor(p);
    let q=fract(p);
    let v=mix(hash(cell),hash(cell+vec2f(1.)),min(q.x,q.y));
    let corner=select(vec2f(0,1),vec2f(1,0),q.x>q.y);
    return v+abs(q.x-q.y)*(hash(cell+corner)-hash(cell));
}
fn ridge(p:vec2f)->f32 {
    let q=p*vec2f(0.005,0.008);
    let fold=vec2f(q.x+q.y*0.38,q.y-q.x*0.31);
    let h=facet(fold)*0.64+facet(fold*2.6)*0.28+facet(fold*6.7)*0.08;
    return 1.-abs(h*2.-1.);
}
fn ground(p:vec2f,tile:f32,ink:vec4f)->vec4f {
    let north=tile==2. || tile==4.;
    // Tutorial islands and painted coasts share the two full map sheets.
    var land=1.;
    if tile==2. {land=1.-smoothstep(658.,805.,p.y);}
    if tile==3. {land=smoothstep(3230.,3350.,p.y);}
    if land<=0. || ink.a<0.01 {return ink;}
    let h=ridge(p);
    let slope=h-ridge(p+frame.direction.xy*7.);
    let basin=noise(p/345.);
    let elevation=0.50*h+basin*0.42;
    let dark=select(vec3f(0.036,0.14,0.088),vec3f(0.042,0.09,0.158),north);
    let middle=select(vec3f(0.26,0.45,0.12),vec3f(0.17,0.36,0.41),north);
    let bright=select(vec3f(0.94,0.49,0.122),vec3f(0.76,0.89,0.92),north);
    let low=mix(dark,middle,smoothstep(0.14,0.62,elevation));
    let rock=mix(low,bright,smoothstep(0.54,0.87,elevation));
    let light=clamp(0.88+slope*1.9,0.48,1.25);
    // Keep the painted paper stripes and sandstone marks visible through
    // the seasonal relief, especially the ochre dots on northern cliffs.
    let stone=select(0.,1.-smoothstep(0.43,0.72,ink.g),north);
    let terrain=rock*light+ink.rgb*0.19;
    return vec4f(mix(ink.rgb,terrain,land*0.61*(1.-stone)),ink.a);
}
// Narrow gaps in the upper deck can fall between successive march steps.
// Project each opening onto the ray segment analytically. Its penumbra
// widens with distance from the deck. Anchor the gaps in world space.
fn shafts(origin:vec2f,span:vec2f)->f32 {
    let cell=600.;
    let base=floor((origin+0.5*span)/cell);
    let inv=1./dot(span,span);
    var sum=0.;
    for(var i=0;i<4;i++) {
        let id=base+vec2f(f32(i%2),f32(i/2));
        let jitter=vec2f(hash(id),hash(id+17.19))-0.5;
        let delta=(id+jitter*0.38)*cell-origin;
        let u=clamp(dot(delta,span)*inv,0.,1.);
        let across=(delta.x*span.y-delta.y*span.x)*sqrt(inv);
        let cone=across/(1.45-0.75*u);
        let width=26.+17.*jitter.y;
        let core=1.-smoothstep(0.,width,abs(cone));
        let split=1.-smoothstep(1.,11.,abs(cone-width*1.10));
        let halo=1.-smoothstep(0.,74.,abs(cone));
        let envelope=smoothstep(0.,0.30,u)*(1.-smoothstep(0.69,1.,u));
        sum+=envelope*(core*0.48+split*0.25+halo*0.27);
    }
    return sum;
}
// The atlas has a 512-cell repeating noise tile, with one extra sample
// at each edge. Retain the cubic interpolation used by noise().
fn cloud_noise(p:vec2f,tile:vec3f)->f32 {
    let f=fract(p);
    let cell=fract((floor(p)+128.)/512.)*512.;
    let uv=(tile.xy+0.5+cell+f*f*(3.-2.*f))/frame.screen.zw;
    return textureSampleLevel(atlas,linear,uv,i32(tile.z+0.5),0.).a;
}
// Integrate single scattering from eye to ground through a 288-unit layer.
// Sample each light ray where it intersects the drifting cloud deck. The
// camera is oblique, so the ground footprint moves with sample altitude.
fn air(p:vec2f,t:f32,tile:vec3f)->vec4f {
    let sun=frame.direction.xyz;
    let beam=frame.shaft;
    let night=frame.ambient.a;
    let wind=vec2f(-16.,5.)*t;
    let slope=sun.xy/(sun.z+0.20);
    var storm=0.;
    var flash=0.;
    var transmission=0.;
    for(var i=0;i<4;i++) {
        let cell=frame.cells[i];
        if cell.z==0. {break;}
        let q=(p-cell.xy)/cell.z;
        let shadow=q+slope*0.45;
        storm=max(storm,1.-smoothstep(0.12,2.6,dot(shadow,shadow)));
        let incident=q.x+slope.x*(q.y+0.76)*0.52;
        let opening=exp(-incident*incident*3.8)*(1.-smoothstep(0.35,1.44,abs(q.y+0.14)));
        transmission+=max(-cell.w,0.)*opening;
        flash+=max(cell.w,0.)*(1.-smoothstep(0.,3.6,dot(q,q)));
    }
    var through=1.;
    var light=0.;
    let drift=p+wind;
    let cloud=drift+slope*305.;
    let broad=noise(cloud/vec2f(315.,249.));
    let mist=noise(drift/205.);
    let shadow=smoothstep(0.38,0.81,broad);
    // A continuous phase offset avoids bands when the moving deck crosses
    // the sample lattice. No per-frame random jitter on the silhouettes.
    let step=vec2f(0.,0.60)-slope;
    for(var i=0;i<16;i++) {
        let z=288.-(f32(i)+0.5)*18.;
        let ray=cloud+step*z;
        let gap=cloud_noise(ray/vec2f(132.,107.),tile)*0.72+cloud_noise(ray/48.,tile)*0.28;
        let opening=smoothstep(0.48,0.63,gap+0.13*(0.5-broad));
        let fog=cloud_noise((drift+vec2f(0.39,0.65)*z)/142.,tile);
        let density=(0.011+0.024*fog)*(0.67+0.74*mist);
        light+=through*density*opening;
        through*=1.-density;
    }
    let sunbreak=shafts(cloud,step*288.);
    light=(light*0.42+sunbreak*(0.17+0.31*mist))*beam.a*(1.-0.90*storm);
    light+=0.24*min(1.,transmission)*beam.a;
    let fog=(0.019+0.21*shadow+storm*0.34)*(1.-light);
    let shop=(p-frame.shop.xy-vec2f(0.,38.))/vec2f(118.,81.);
    let lantern=night*(0.76+0.04*sin(t*2.7))*exp(-dot(shop,shop)*1.48);
    let bolt=min(flash,1.)*0.36;
    let radiance=light*beam.rgb+fog*vec3f(0.009,0.024,0.066)
        +lantern*vec3f(1.,0.38,0.06)+bolt*vec3f(0.54,0.72,1.);
    let opacity=min(0.86,light+fog+lantern*0.53+bolt);
    return vec4f(radiance/max(opacity,0.001),opacity);
}
// Keep the same lattice, scales and interpolation as terrain::frost.
fn climate_value(cell:vec2i)->f32 {
    let k=(bitcast<u32>(cell.x)*1597334677u) ^ (bitcast<u32>(cell.y)*3812015801u);
    let h=(k ^ (k >> 16u))*2246822519u;
    return f32(h >> 8u)/16777216.;
}
fn climate_noise(p:vec2f)->f32 {
    let i=vec2i(floor(p));
    let f=smoothstep(vec2f(0.),vec2f(1.),fract(p));
    return mix(mix(climate_value(i),climate_value(i+vec2i(1,0)),f.x),
               mix(climate_value(i+vec2i(0,1)),climate_value(i+vec2i(1)),f.x),f.y);
}
fn frost(p:vec2f)->f32 {
    let delta=frame.climate.x-p.y;
    if abs(delta)>288. {return select(0.,1.,delta>0.);}
    let offset=238.*(climate_noise(p/290.)-0.5)
              +116.*(climate_noise(p/99.)-0.5)
              +52.*(climate_noise(p/31.)-0.5)
              +22.*(climate_noise(p/11.)-0.5);
    return smoothstep(-72.,72.,delta+offset);
}
// Blue skylight fills shaded faces. Low sunlight catches the exposed
// ridges, while at midnight a cooler, softer moon becomes the key light.
fn illumination(incident:f32,visibility:f32)->vec3f {
    let sky=frame.ambient.rgb;
    let night=frame.ambient.a;
    let gold=frame.direction.w;
    let diffuse=mix(sky,vec3f(0.27,0.47,0.79),0.39+0.28*gold);
    let fill=diffuse*vec3f(0.51,0.55,0.64)*(1.-0.63*night);
    let direct=mix(sky,frame.shaft.rgb,0.46+0.39*gold);
    let beam=direct*max(0.,incident)*visibility*(0.73+0.43*gold)*(1.-0.67*night);
    return fill+beam;
}
// A broken veil of spindrift on the cold side, warm pollen haze in
// clearing air. Ground and water retain their own seasonal materials.
fn season_air(p:vec2f,t:f32)->vec4f {
    if p.y-frame.climate.x>=440. {return vec4f(0.);}
    let ice=frost(p);
    let thaw=frame.climate.w;
    let near=1.-smoothstep(80.,440.,abs(frame.climate.x-p.y));
    let wind=vec2f(1.,0.36-0.72*thaw)*t;
    let drift=noise(p/vec2f(189.,47.)-wind*0.68);
    let plume=noise(p/vec2f(67.,23.)-wind*0.89+drift);
    let wisps=smoothstep(0.32,0.92,0.58*drift+0.42*plume);
    let snow=ice*(0.034+wisps*(0.13+0.18*near));
    let haze=(1.-ice)*near*thaw*wisps*0.22*(1.-frame.ambient.a);
    let tint=mix(frame.shaft.rgb,vec3f(0.97,0.78,0.18),0.53);
    let mist=mix(frame.ambient.rgb,vec3f(0.44,0.70,0.96),0.39)*vec3f(0.81,0.95,1.);
    return vec4f((snow*mist+haze*tint)/max(0.001,snow+haze),snow+haze);
}
// Cardinal cubic reconstruction for magnified Cocos UI. Work in
// premultiplied display colour to preserve ink weight and transparent edges.
fn cubic(f:f32)->vec4f {
    let f2=f*f;
    let f3=f*f2;
    // B-spline reconstruction smooths pixel stair steps before the
    // local contrast curve recovers the ink boundary.
    return vec4f(1.-3.*f+3.*f2-f3,4.-6.*f2+3.*f3,
                 1.+3.*f+3.*f2-3.*f3,f3)/6.;
}
fn ui_sample(uv:vec2f,page:i32,scale:f32)->vec4f {
    let pixel=uv*frame.screen.zw-0.5;
    let base=vec2i(floor(pixel));
    let x=cubic(fract(pixel.x));
    let y=cubic(fract(pixel.y));
    var sum=vec4f(0.);
    var lo=vec4f(1.);
    var hi=vec4f(0.);

    for(var i=0;i<4;i++){
        for(var j=0;j<4;j++){
            let s=textureLoad(atlas,base+vec2i(i-1,j-1),page,0);
            let v=vec4f(sqrt(s.rgb)*s.a,s.a);
            sum+=v*x[i]*y[j];
            lo=min(lo,v);hi=max(hi,v);
        }
    }
    let range=max(hi-lo,vec4f(0.001));
    let u=clamp((sum-lo)/range,vec4f(0.),vec4f(1.));
    let k=mix(0.22,0.08,smoothstep(0.30,0.94,scale));
    let ink=lo+range*smoothstep(vec4f(k),vec4f(1.-k),u);
    let sharp=mix(sum,ink,smoothstep(vec4f(0.03),vec4f(0.5),range));
    // A shared coverage value at translucent edges avoids coloured fringes.
    let rgb=mix(sharp.rgb/max(0.001,sharp.a),sum.rgb/max(0.001,sum.a),smoothstep(0.01,0.25,range.a));
    return vec4f(min(vec3f(1.),rgb*rgb),sharp.a);
}
fn rotate2(q:vec2f,a:f32)->vec2f {
    return q*cos(a)+vec2f(-q.y,q.x)*sin(a);
}
// Orthographic view of a bevelled gold cylinder, in model space.
fn coin_distance(p:vec3f)->f32 {
    let d=abs(vec2f(length(p.xy),p.z))-vec2f(0.943,0.082);
    return min(max(d.x,d.y),0.)+length(max(d,vec2f(0.)))-0.052;
}
fn coin(o:Out,aa:f32)->vec4f {
    let turn=o.color.z;
    let t=o.color.w;
    let q=rotate2(o.local,0.11*sin(t*3.));
    let axis=vec2f(sin(turn),cos(turn));
    let eye=vec3f(-axis.x,0.,axis.y);
    let origin=vec3f(axis.y*q.x,q.y,axis.x*q.x);
    var p=origin+eye*1.2;
    var closest=coin_distance(p);
    var hit=p;
    for(var i=0;i<21;i++) {
        let dist=coin_distance(p);
        if dist<closest {closest=dist; hit=p;}
        if dist<0.001 || dist>closest+0.003 {break;}
        p-=eye*dist;
    }
    p=hit;
    // The halo follows the projected thickness even when the coin is edge-on.
    let glow=0.25*(1.-smoothstep(0.,0.36,closest))*(1.-smoothstep(1.,1.37,length(q)));
    let halo=vec3f(1.,0.59,0.075);
    if closest>aa*0.65 {return vec4f(halo,glow);}
    let e=vec2f(0.005,0.);
    let n=normalize(vec3f(coin_distance(p+e.xyy)-coin_distance(p-e.xyy),
                          coin_distance(p+e.yxy)-coin_distance(p-e.yxy),
                          coin_distance(p+e.yyx)-coin_distance(p-e.yyx)));
    let light=normalize(vec3f(-0.53,-0.83,0.74));
    let normal=vec3f(axis.y*n.x+axis.x*n.z,n.y,dot(n,eye));
    let diffuse=0.55+0.48*max(0.,dot(normal,light));
    let shine=pow(max(0.,dot(normal,normalize(light+vec3f(0,0,1)))),20.);
    let ribs=0.81+0.19*cos(atan2(p.y,p.x)*64.);
    var rgb=vec3f(1.,0.48,0.044)*diffuse*ribs;
    if abs(n.z)>0.92 && length(p.xy)<0.944 {
        // Deproject the two oblique Cocos drawings onto circular end caps.
        let front=n.z>0.;
        let xy=vec2f(select(-p.x,p.x,front),p.y);
        let center=select(o.style.xy,o.uv,front)+vec2f(98.,99.);
        let page=i32(select(o.color.y,o.color.x,front));
        let ink=textureSampleLevel(atlas,linear,(center+xy*vec2f(65.,91.))/frame.screen.zw,page,0.);
        let streak=1.-smoothstep(0.03,0.23,abs(q.x+q.y*0.45-1.35*sin(turn)));
        rgb=ink.rgb*(0.86+0.29*diffuse)+vec3f(0.45,0.32,0.12)*streak;
    }
    rgb+=shine*vec3f(1.,0.93,0.54);
    rgb*=0.42+0.58*smoothstep(0.02,0.48,normal.z);
    let coverage=1.-smoothstep(0.001,aa*0.65,closest);
    let alpha=mix(glow,1.,coverage);
    return vec4f(mix(halo,rgb,coverage/max(0.0001,alpha)),alpha);
}
// Reconstruct the icon relief from the alpha difference between the
// translucent backing and the opaque illustration in each Cocos drawing.
fn enamel(o:Out,xy:vec2f)->vec4f {
    let a=textureSampleLevel(atlas,linear,(o.uv+clamp(xy,vec2f(0.5),vec2f(89.5)))/frame.screen.zw,i32(o.color.x),0.);
    let b=textureSampleLevel(atlas,linear,(o.style.xy+clamp(xy,vec2f(0.5),vec2f(89.5)))/frame.screen.zw,i32(o.color.y),0.);
    let s=mix(a,b,o.color.z);
    return vec4f(s.rgb,smoothstep(0.773,0.99,s.a));
}
fn bubble(o:Out,aa:f32)->vec4f {
    let q=o.local;
    let r=length(q);
    if r>1.+aa {return vec4f(0.65,1.,0.91,0.18*(1.-smoothstep(1.,1.36,r)));}
    let t=o.color.w;
    let n=vec3f(q,sqrt(max(0.,1.-r*r)));
    let light=normalize(vec3f(-0.49,-0.81,0.64));
    let angle=0.17*sin(t*3.);
    let uv=vec2f(44.5)+rotate2(q,angle)*(42.+5.*r*r)+vec2f(1.5*sin(t*2.),1.6*cos(t*3.));
    let ink=enamel(o,uv);
    let steps=vec2f(1.6,0.);
    let grad=vec2f(enamel(o,uv+steps.xy).a-enamel(o,uv-steps.xy).a,
                   enamel(o,uv+steps.yx).a-enamel(o,uv-steps.yx).a);
    let shadow=enamel(o,uv-vec2f(1.4,3.)).a;
    let normal=normalize(vec3f(n.xy*0.43-grad*0.69,0.9));
    let glaze=0.67+0.63*max(0.,dot(normal,light));
    let base=mix(vec3f(0.41,0.77,0.73),vec3f(1.,0.96,0.77),0.49+0.50*dot(n,light));
    let pigment=max(vec3f(0.),ink.rgb*1.36-vec3f(0.22));
    var rgb=mix(base*(1.-0.34*shadow),pigment*glaze,ink.a);
    let shine=pow(max(0.,dot(n,normalize(vec3f(-0.45,-0.61,0.74)))),50.);
    let rim=smoothstep(0.85,0.98,r);
    rgb=mix(rgb,vec3f(0.10,0.44,0.43),rim);
    rgb+=vec3f(0.8,0.96,1.)*(shine+0.57*(1.-smoothstep(0.,0.04,abs(r-0.88))));
    return vec4f(rgb,1.-smoothstep(1.-aa,1.+aa,r));
}
// The handmade lobby buttons have a slight bow across the long edge.
// Work in units of the shorter radius so all strokes scale with the art.
fn button_edge(p:vec2f,half_size:vec2f)->f32 {
    let x=p.x/half_size.x;
    let bend=smoothstep(1.15,2.3,half_size.x)*0.047*sin(3.4*x+0.18);
    let r=min(0.93,min(half_size.x,half_size.y));
    let q=abs(p+vec2f(0.,-bend))-half_size+r;
    return length(max(q,vec2f(0.)))+min(max(q.x,q.y),0.)-r;
}
fn button_face(o:Out,px:f32)->vec4f {
    let unit=min(o.style.x,o.style.y);
    let aa=max(0.0001,0.66*px/unit);
    let half_size=o.style.xy/unit;
    let p=o.local/unit;
    let shape=half_size-vec2f(0.054,0.085);
    let d=button_edge(p,shape);
    let focused=o.style.w>0.5;
    let ink=vec3f(0.014,0.139,0.099);
    let lip=button_edge(p-vec2f(0.0,0.082),shape);
    let shadow=button_edge(p-vec2f(0.036,0.135),shape);
    let outer=min(d,lip);
    let ring=outer-select(0.,0.081,focused);
    let outline=mix(vec3f(0.012,0.058,0.053),vec3f(1.,0.74,0.17),
                     select(0.,1.,focused));
    var c=mix(outline,vec3f(0.012,0.067,0.053),1.-smoothstep(-aa,aa,outer));
    c=mix(c,ink,1.-smoothstep(-aa,aa,d));
    let gloss=button_edge(p+vec2f(0.0,0.357),shape-vec2f(0.19,0.49));
    let edge=button_edge(p+vec2f(0.,0.040),shape);
    let mint=mix(vec3f(0.21,0.47,0.36),vec3f(0.345,0.617,0.517),1.-smoothstep(-0.16,-0.12,edge));
    let face=mix(mint,vec3f(0.585,0.778,0.704),1.-smoothstep(-aa,aa,gloss));
    c=mix(c,face,1.-smoothstep(-0.059-aa,-0.059+aa,d));
    let coverage=1.-smoothstep(-aa,aa,ring);
    let shade=0.46*(1.-smoothstep(-0.06,0.052,shadow));
    return vec4f(mix(vec3f(0.009,0.034,0.039),c,coverage),mix(shade,1.,coverage));
}
// A pool of reflected light, two ripples and shafts of rising mist.
// All coordinates are relative to the stop, including while the camera pans.
fn rest_light(o:Out)->vec4f {
    let t=o.color.x;
    let q=o.local*vec2f(3.,2.7)-vec2f(1.5,2.);
    let r=length(q*vec2f(1.,2.68));
    let phase=fract(t*0.65);
    let rim=abs(r-0.92-0.035*sin(t*4.+q.x*3.));
    let crest=abs(r-0.38-phase*1.01);
    let ring=(1.-smoothstep(0.003,0.054,rim))*(0.69+0.25*sin(5.*q.x+3.*t));
    let wave=(1.-smoothstep(0.,0.044,crest))*sin(phase*3.14159);
    let base=0.39*exp(-8.*rim)+0.28*exp(-2.*r*r);
    let rise=clamp(-q.y,0.,2.);
    let x=q.x+0.08*rise*sin(t*2.4+q.x*5.);
    let rays=pow(0.5+0.5*cos(19.*x+sin(11.*x+t)),4.);
    let veil=(0.16+0.38*rays)*(1.-smoothstep(0.,1.78,rise))*
        (1.-smoothstep(0.24,0.96,abs(x)))*(1.-smoothstep(-0.18,0.13,q.y));
    let edge=ring+0.68*wave;
    let color=mix(vec3f(0.025,0.99,0.49),vec3f(0.84,1.,0.69),min(1.,edge));
    return vec4f(color,min(0.98,(edge+base+veil)*o.color.y));
}

// The moving bands are clipped to the same rounded end as the HUD fill.
fn charge_fill(o:Out)->vec4f {
    let width=o.color.x;
    let age=o.color.y;
    let p=o.local*vec2f(width,26.);
    let half_size=vec2f(width*0.5,13.);
    let radius=min(half_size.x,13.);
    let q=abs(p-half_size)-half_size+radius;
    let d=length(max(q,vec2f(0.)))+min(0.,max(q.x,q.y))-radius;
    let band=fract((p.x+0.44*p.y)/39.-age*2.5);
    let edge=1.-smoothstep(0.,0.31,abs(band-0.5));
    let shine=1.-smoothstep(0.,18.,abs(p.x-(width+58.)*fract(age*1.5)+29.));
    let base=mix(vec3f(0.025,0.56,0.33),vec3f(0.16,1.,0.53),1.-o.local.y);
    let tip=1.-smoothstep(0.,13.,width-p.x);
    return vec4f(mix(base,vec3f(0.85,1.,0.81),min(1.,edge*0.36+shine*0.76+tip*0.6)),
        (1.-smoothstep(-1.,0.,d))*o.color.z);
}

// Limited-range YUV 4:2:0, with separate clamps to keep chroma from
// crossing into the neighbouring plane when the window is resized.
fn film_pixel(uv:vec2f)->vec3f {
    let texel=1./(vec2f(textureDimensions(movie,0))*vec2f(1.,2./3.));
    let p=clamp(uv,texel,1.-texel);
    let luma=textureSampleLevel(movie,linear,p*vec2f(1.,2./3.),0.).r;
    let pos=p*vec2f(0.5,1./3.)+vec2f(0.,2./3.);
    let u=textureSampleLevel(movie,linear,pos,0.).r-128./255.;
    let v=textureSampleLevel(movie,linear,pos+vec2f(0.5,0.),0.).r-128./255.;
    let y=1.16438*(luma-16./255.);
    let rgb=vec3f(y+1.596*v,y-0.392*u-0.813*v,y+2.017*u);
    return pow(clamp(rgb,vec3f(0.),vec3f(1.)),vec3f(2.2));
}
fn story_shot(o:Out)->vec4f {
    let q=o.local;
    let aspect=o.color.x*9./16.;
    // Preserve the entire composition in portrait and ultrawide windows.
    let uv=(q-0.5)*vec2f(max(1.,aspect),max(1.,1./aspect))+0.5;
    let outside=max(abs(uv.x-0.5),abs(uv.y-0.5))-0.5;
    let paper=vec3f(0.007,0.030,0.041);
    var col=film_pixel(uv);
    if outside>0. {
        let wash=noise(q*vec2f(5.,8.)+vec2f(0.035*o.color.y,0.));
        let mist=noise(q*vec2f(12.,21.)+wash*1.7);
        col=paper+vec3f(0.04,0.14,0.125)*(0.35+wash*mist)*exp(-3.*outside);
    }
    let high_caption=o.color.z==1. && o.color.x>=1.525;
    let foot=smoothstep(0.74,0.97,q.y)*select(1.,0.32,high_caption);
    let cap=(1.-smoothstep(0.01,0.21,q.y))*select(1.,1.-smoothstep(0.17,0.48,q.x),o.color.x>=1.525 && !high_caption);
    col=mix(col,paper,max(0.90*foot,0.72*cap));
    return vec4f(mix(paper,col,smoothstep(0.,1.,o.color.w)),1.);
}

// Only slow-changing atmospheric light goes through this pass. Encode
// up to twice white in a filterable RGBA8 target for sun and lightning.
@fragment fn atmosphere_fs(o:Out)->@location(0) vec4f {
    let haze=air(o.uv,o.color.x,o.color.yzw);
    let ice=season_air(o.uv,o.color.x);
    let a=ice.a+(1.-ice.a)*haze.a;
    let rgb=ice.rgb*ice.a+haze.rgb*haze.a*(1.-ice.a);
    return vec4f(0.5*rgb/max(a,0.001),a);
}
@fragment fn fs(o:Out)->@location(0) vec4f{
 let aa=length(dpdx(o.local));
 let dx=dpdx(o.uv);
 let dy=dpdy(o.uv);
 let slope=vec2f(dpdx(o.color.x),dpdy(o.color.x))/max(vec2f(0.001),vec2f(length(dx),length(dy))*frame.screen.zw);
 if o.style.z< -18.5 {return story_shot(o);}
 if o.style.z< -17.5 {return charge_fill(o);}
 if o.style.z< -16.5 {return rest_light(o);}
 if o.style.z< -15.5 {return button_face(o,aa);}
 if o.style.z< -14.5 {return relief(o);}
 if o.style.z< -13.5 {return rainbow(o);}
 if o.style.z< -12.5 {return breaker(o);}
 if o.style.z< -11.5 {return cast_shadow(o);}
 if o.style.z< -10.5 {return shore(o);}
 if o.style.z< -9.5 {return archipelago(o,aa);}
 if o.style.z< -8.5 {return bubble(o,aa);}
 if o.style.z< -7.5 {return coin(o,aa);}
 if o.style.z < -1.5 {
    let t=o.color.x;
    let w=o.uv;
    if o.style.z< -6.5 {
        // Keep the flight path clear. Only tint the outer edges.
        let edge=abs(o.local/o.style.xy);
        let rim=pow(edge.x,9.)+pow(edge.y,9.);
        let tint=mix(vec3f(0.94,0.34,0.025),vec3f(0.77,0.025,0.035),o.color.y);
        return vec4f(tint,min(1.,rim)*(0.21+0.17*o.color.y+0.27*o.color.z));
    }
    if o.style.z< -5.5 {return cloud(w,o.color.y>0.5,o.color.z,o.color.w);}
    if o.style.z< -4.5 {return squall(w,t,o.color.y,o.color.z,o.color.w>0.5);}
    if o.style.z< -3.5 {return o.color;}
    if o.style.z< -2.5 {
        let uv=o.local/o.style.xy*0.5+0.5;
        let tint=textureSampleLevel(atmosphere,linear,uv,0.);
        return vec4f(tint.rgb*2.,tint.a);
    }
    return sea(w,t,o.color.y,o.color.z,o.local/o.style.xy);
 }
 if o.style.z>=0. {
    let page=i32(round(o.style.z));
    if o.style.w>=2. {
        var ink=textureSampleLevel(atlas,linear,o.uv,page,0.);
        if o.style.w<6. {ink=ground(o.local,o.style.w,ink);}
        let diffuse=dot(normalize(vec3f(-slope,1.)),frame.direction.xyz);
        let paint=mix(ink.rgb,vec3f(0.68,0.87,0.99),frost(o.local)*0.65);
        return vec4f(paint*illumination(diffuse,1.),ink.a);
    }
    if o.style.w < -1.5 {
        // Filter just the animated wing mask. Stay inside this flight frame.
        let inset=1.-smoothstep(0.84,1.,max(abs(o.local.x),abs(o.local.y))/o.style.x);
        let step=vec2f(7.)/frame.screen.zw;
        var alpha=0.;
        for(var y=-2;y<=2;y++){
            for(var x=-2;x<=2;x++){
                let tap=vec2f(f32(x),f32(y));
                if dot(tap,tap)>4. {continue;}
                let weight=5.-dot(tap,tap);
                let half_frame=vec2f(127.5)/frame.screen.zw;
                let center=o.uv-o.local/o.style.xy*half_frame;
                let sample_uv=clamp(o.uv+tap*step,center-half_frame,center+half_frame);
                alpha+=textureSampleLevel(atlas,linear,sample_uv,page,0.).a*weight;
            }
        }
        return vec4f(o.color.rgb,o.color.a*alpha*inset/37.);
    }
    let footprint=length(dx*frame.screen.zw);
    if o.style.w < -0.5 && footprint<0.99 {
        return ui_sample(o.uv,page,footprint)*o.color;
    }
    if footprint>1.15 {
        // Four subpixel samples preserve thin ink lines on small birds and glyphs.
        let a=0.35*dx+0.15*dy;
        let b=0.15*dx-0.35*dy;
        let sum=textureSampleLevel(atlas,linear,o.uv+a,page,0.)
               +textureSampleLevel(atlas,linear,o.uv-a,page,0.)
               +textureSampleLevel(atlas,linear,o.uv+b,page,0.)
               +textureSampleLevel(atlas,linear,o.uv-b,page,0.);
        return sum*0.25*o.color;
    }
    return textureSampleLevel(atlas,linear,o.uv,page,0.)*o.color;
 }
 let r=o.style.w;
 let d=abs(o.local)-o.style.xy+r;
 let edge=length(max(d,vec2f(0)))+min(max(d.x,d.y),0.)-r;
 return vec4f(o.color.rgb,o.color.a*(1.-smoothstep(-1.,0.,edge)));
}

// All distances in this panorama follow the projected_alpha, in island coordinates.
// Only the open sky of the original painting is sampled. No tiled edges.
fn archipelago(o:Out,aa:f32)->vec4f {
    let p=o.local;
    let t=o.style.w;
    let sun=p-vec2f(51.,-285.);
    let glow=exp(-dot(sun,sun)*0.000008);
    let depth=p.y+112.;
    var c=textureSampleLevel(atlas,linear,o.uv,i32(o.color.x),0.).rgb;
    if depth<0. {
        let dusk=1.-smoothstep(0.,320.,-depth);
        c=mix(c,vec3f(1.,0.56,0.29),dusk*0.85);
        c+=vec3f(0.62,0.29,0.09)*glow;
        let radius=length(sun);
        c=mix(c,vec3f(1.,0.88,0.56),1.-smoothstep(126.-aa,126.+aa,radius));
        // Two bands of wind-sheared clouds with a lit lower rim.
        for(var j=0;j<2;j++){
            let layer=f32(j);
            let uv=(p+vec2f(t*(8.+6.*layer),layer*271.))/vec2f(218.,52.);
            let billow=noise(uv)+0.37*noise(uv*2.7)+0.11*noise(uv*6.5);
            let cover=smoothstep(0.87,0.99,billow)*smoothstep(-520.,-265.,depth);
            let milk=mix(vec3f(1.,0.89,0.62),vec3f(1.,0.61,0.45),smoothstep(0.95,1.21,billow));
            c=mix(c,milk,cover*(0.44-0.15*layer));
        }
        for(var j=0;j<3;j++){
            let layer=f32(j);
            let x=(p.x+12.*sin(t*0.14)*layer)/(168.-layer*31.);
            let u=vec2f(x,13.+layer*9.);
            let mountain=noise(u)+0.32*noise(u*2.5)+0.12*noise(u*7.)+0.045*noise(u*19.);
            let ridge=depth+(128.-layer*37.)*(mountain-0.29)*(1.-0.62*glow);
            let tint=mix(vec3f(0.44,0.54,0.56),vec3f(0.035,0.22,0.28),layer*0.5);
            c=mix(c,tint+glow*vec3f(0.34,0.19,0.13),smoothstep(-aa,aa,ridge)*0.9);
        }
    } else {
        let far=exp(-depth/156.);
        let uv=vec2f(p.x/(46.+depth*0.07),122.*log(1.+depth/130.));
        let ripple=noise(uv+vec2f(t*0.57,t*0.85))+0.46*noise(uv*1.9-vec2f(t*0.7,t));
        let mirror=sun.x+(ripple-0.73)*174.;
        let sunpath=exp(-mirror*mirror/24400.);
        c=mix(vec3f(0.012,0.095,0.16),vec3f(0.16,0.70,0.66),far);
        c+=vec3f(0.018,0.135,0.13)*(ripple-0.48);
        c+=vec3f(0.67,0.35,0.09)*sunpath*far;
        c+=vec3f(1.,0.94,0.66)*smoothstep(1.01,1.16,ripple)*(0.32+sunpath);
        // Painted diagonal stripes wrap over a gently domed sandbank.
        let q=p/vec2f(302.,86.);
        let r=length(q)+0.023*sin(q.x*7.+q.y*2.)+0.012*cos(q.y*11.-q.x*3.);
        let shore=r+0.041*(ripple-0.73);
        let wave=sin(shore*33.-t*2.9+0.45*ripple);
        c=mix(c,vec3f(0.22,0.83,0.67),0.64*(1.-smoothstep(0.94,1.52,shore)));
        c+=vec3f(0.52,0.68,0.51)*smoothstep(0.85,1.,wave)*(1.-smoothstep(1.,1.38,shore));
        c=mix(c,vec3f(1.,0.96,0.76),1.-smoothstep(1.03,1.07,shore));
        let z=sqrt(max(0.,1.-r*r));
        let stripe=sin(0.031*(p.x-0.74*p.y+55.*z));
        let grass=mix(vec3f(0.30,0.78,0.44),vec3f(1.,0.55,0.12),0.5+q.x*0.48);
        var land=mix(grass,vec3f(1.,0.914,0.628),smoothstep(-0.14,-0.09,stripe));
        land*=0.73+0.32*z-0.21*q.y;
        land=mix(land,vec3f(0.58,0.235,0.084),0.58*smoothstep(0.87,1.,r));
        c=mix(c,land,1.-smoothstep(0.99-aa*0.01,0.99+aa*0.01,r));
    }
    let edge=o.style.xy-0.5;
    return vec4f(c*(1.-0.64*dot(edge,edge)),1.);
}

// Soft silhouette of a tapered caster. The base stays in contact and
// the penumbra broadens towards the tip as the sun sinks.
fn cast_shadow(o:Out)->vec4f {
    let delta=o.color.xy;
    let base=o.color.zw;
    let pos=(o.local-0.5)*(3.1*base+abs(delta))+0.5*delta;
    let point=pos/base;
    let axis=delta/base;
    let profile=o.style.x;
    let ink=mix(vec3f(0.009,0.027,0.065),vec3f(0.056,0.022,0.085),frame.direction.w);
    let opacity=o.style.y*(1.-0.24*frame.ambient.a);
    var density=0.;
    if profile>1.5 {
        density=0.77*(1.-smoothstep(0.,1.48,length(point)));
    } else if profile>0.5 {
        // Project onto the swept foundation in box distance. The contact
        // edge is tight, the distant end spreads as the roof gets higher.
        let span=abs(axis.x)+abs(axis.y);
        let f=clamp(dot(point,sign(axis))/max(0.001,span),0.,1.);
        let q=abs(point-axis*f);
        let d=mix(max(q.x,q.y),length(q),0.23);
        let blur=0.20+0.30*f;
        let projected_alpha=(1.-smoothstep(1.-blur,1.+blur,d))*(0.62-0.23*f);
        let foot=max(abs(point.x),abs(point.y));
        density=projected_alpha+(1.-projected_alpha)*0.53*(1.-smoothstep(0.78,1.30,foot));
    } else {
        // Continuous tapered silhouettes keep the tips of long shadows soft.
        let span=length(axis);
        let unit=axis/max(span,0.001);
        let along=dot(point,unit);
        let across=length(point-unit*along);
        let taper=0.69;
        let tangent=taper*across/sqrt(max(span*span-taper*taper,0.0001));
        let f=select(0.,clamp((along-tangent)/max(span,0.001),0.,1.),span>taper);
        let radius=1.-f*taper;
        let blur=0.41+0.21*f;
        let projected_alpha=(1.-smoothstep(radius-blur,radius+blur,length(point-f*axis)))*(0.60-0.24*f);
        density=projected_alpha+(1.-projected_alpha)*0.41*(1.-smoothstep(0.45,1.49,length(point)));
    }
    return vec4f(ink*frame.ambient.rgb,density*opacity);
}

fn shore(o:Out)->vec4f {
    let t=o.style.x;
    let p=o.uv;
    let q=o.local;
    let corners=o.color;
    let distance=mix(mix(corners.x,corners.y,q.x),mix(corners.z,corners.w,q.x),q.y);
    let bay=noise(p/73.);
    let ripple=noise(p/vec2f(14.,10.)+vec2f(0.34,-0.54)*t);
    let edge=distance-9.-9.*bay-2.8*(ripple-0.5);
    let tide=sin(2.24*t+dot(p,vec2f(0.012,0.019))+2.*bay);
    let runup=edge-3.2*tide;
    let water=smoothstep(-0.9,1.2,runup);
    let grit=noise(p/2.4);
    let wet=smoothstep(-8.,2.,edge);
    let sand=mix(vec3f(1.,0.80,0.44),vec3f(0.65,0.42,0.21),wet);
    var beach=sand*(0.88+grit*0.20)+0.065*bay;
    if o.style.y>0.5 {
        // The tutorial buildings were painted into the two background sheets.
        // Continue the original candy stripes under the replacement geometry.
        let stripe=smoothstep(-0.08,0.02,sin((p.x-p.y*0.62)*0.054));
        let grass=mix(vec3f(0.23,0.68,0.42),vec3f(0.91,0.67,0.086),bay);
        let turf=mix(grass,vec3f(1.,0.94,0.68),stripe);
        beach=mix(turf,beach,smoothstep(0.,5.,distance));
    }
    let shoal=mix(vec3f(0.23,0.91,0.72),vec3f(0.025,0.42,0.51),smoothstep(0.,37.,runup));
    let phase=runup*(0.22+0.084*bay)+2.55*t+1.55*ripple;
    let surf=smoothstep(0.72,0.98,cos(phase))*smoothstep(0.21,0.61,ripple);
    let falloff=1.-smoothstep(2.,44.,runup);
    let swash=1.-smoothstep(0.2,2.45+2.*ripple,abs(runup));
    let foam=max(swash,surf*falloff*water);
    let tint=mix(beach,shoal,water)*frame.ambient.rgb;
    let rgb=mix(tint,vec3f(0.90,1.,1.)*(frame.ambient.rgb*0.76+0.24),foam);
    let coverage=max(foam,mix(1.,falloff*0.66,water));
    let inner=select(smoothstep(0.01,4.4,distance),1.,o.style.y>0.5);
    return vec4f(rgb,inner*coverage);
}

// The incident swell splits on the upcurrent face. Shorter circular
// ripples trail the rock and cross the advancing beach wave.
fn breaker(o:Out)->vec4f {
    let t=o.color.x;
    let q=(o.local-0.5)*7.2;
    let p=vec2f(q.x+0.22*q.y,q.y*1.16);
    let chop=noise(p*2.9+vec2f(0.,t*1.2));
    let r=length(p)+0.25*chop;
    let wake=smoothstep(-0.9,0.37,p.y);
    let phase=r*6.9-t*4.2+1.3*chop;
    let ripples=smoothstep(0.48,0.97,sin(phase))*wake;
    let splash=smoothstep(0.35,0.94,chop+0.33*cos(t*3.7))*(1.-wake);
    let foam=(1.-smoothstep(1.06,2.95,r))*(ripples+splash);
    let wash=1.-smoothstep(0.8,1.69,r);
    return vec4f(vec3f(0.74,0.98,1.)*(frame.ambient.rgb*0.77+0.23),max(0.45*wash,foam));
}

// Sunlit rain on the far side of a shower. Diffuse violet inside, red
// outside, with a faint brighter sky inside the primary bow.
fn rainbow(o:Out)->vec4f {
    let p=(o.local-0.5)*vec2f(2.48,1.64);
    let q=vec2f(p.x,p.y-0.39+p.x*o.color.y*0.18);
    let d=length(q);
    let u=clamp((1.06-d)/0.17,0.,1.);
    let color=0.5+0.5*cos(6.283185*(u*0.78-vec3f(0.,0.333,0.666)));
    let band=smoothstep(0.865,0.925,d)*(1.-smoothstep(1.013,1.09,d));
    let mist=1.-smoothstep(-0.74,-0.03,q.y);
    let glow=1.-smoothstep(0.04,0.22,abs(d-0.98));
    return vec4f(color*color*0.94+vec3f(0.18),o.color.x*mist*(band*0.52+glow*0.14));
}

// Land colours follow elevation. Sea and land share the same zero contour
// as the simulation. Lower zoom uses the same terrain on the route chart.
fn relief(o:Out)->vec4f {
    let p=o.uv;
    let elevation=max(0.,o.color.x);
    let distance=o.color.y;
    let t=frame.climate.z;
    let chart=o.color.w<0.2;
    // Shore motion shifts the edge by at most 1.9 world units.
    if distance>50. {return vec4f(0.);}
    let n=normalize(vec3f(-o.style.xy*0.94,1.));
    let incident=max(0.,dot(n,frame.direction.xyz));
    let islands=noise(p/138.);
    let cold=frost(p);
    let high=smoothstep(110.,980.,elevation);
    let pine=mix(vec3f(0.034,0.205,0.134),vec3f(0.114,0.52,0.27),islands);
    // Match the angled paper bands of the original breeding and wintering
    // sheets. Warp them with long hills, letting deep green ridges show through.
    let north=1.-smoothstep(1200.,9550.,p.y);
    let terrain=noise(p/326.);
    let stripe=sin((p.x-p.y*0.68+42.*terrain+14.*islands+elevation*0.023)*0.049);
    let band=smoothstep(-0.08,0.08,stripe);
    let south=mix(vec3f(0.97,0.46,0.19),vec3f(0.98,0.77,0.32),terrain);
    let grass=mix(vec3f(0.48,0.74,0.18),vec3f(0.22,0.79,0.48),islands);
    let meadow=mix(mix(south,grass,0.54*sin(north*3.14159)),vec3f(0.81,0.87,0.69),north*north);
    let mint=mix(vec3f(0.29,0.71,0.29),vec3f(0.43,0.94,0.77),islands);
    let field=mix(meadow,mint,band*(0.58+0.26*north));
    let grove=smoothstep(0.35,0.94,islands*0.64+terrain*0.44+high*0.68);
    let foothills=mix(field,pine,0.24*high+0.66*grove);
    let cliff=mix(foothills,vec3f(0.14,0.41,0.34),high*0.61);
    let crystal=smoothstep(0.28,0.88,ridge(p));
    let deposit=cold*(0.59+0.21*crystal+0.18*n.z);
    let snow=mix(vec3f(0.37,0.68,0.83),vec3f(0.91,0.98,1.),0.34*crystal+0.51*n.z);
    let stone=mix(cliff,snow,max(deposit,smoothstep(1150.,1960.,elevation)));
    let tint=frame.ambient.rgb;
    let light=illumination(mix(incident,frame.direction.z,0.17),o.color.z);
    let recess=1.-o.color.z;
    let slope=stone*light*mix(vec3f(1.),vec3f(0.65,0.79,0.91),recess);
    if chart {
        return vec4f(mix(mix(vec3f(0.28,0.59,0.32),pine,high),snow,cold*0.76),1.-smoothstep(-21.,21.,distance));
    }
    if distance< -16. {return vec4f(slope,1.);}
    let edge=distance+0.95*sin(t*2.85+0.063*p.y)+1.9*(noise(p/9.)-0.5);
    let beach=mix(vec3f(1.,0.78,0.41),vec3f(0.61,0.79,0.90),cold)*illumination(frame.direction.z,o.color.z)*(0.88+0.23*noise(p/2.6));
    let inland=mix(slope,beach,smoothstep(-14.+islands*7.,-2.,edge));
    let coast=smoothstep(-2.,2.,edge);
    let shallows=mix(vec3f(0.15,0.78,0.56),vec3f(0.038,0.36,0.47),smoothstep(1.,39.,edge));
    let moving=noise(p/vec2f(16.,8.)+vec2f(0.36,-0.59)*t);
    let waves=cos(edge*(0.21+0.094*islands)+2.5*t+1.85*moving);
    let froth=smoothstep(0.64,1.,waves)*smoothstep(0.28,0.78,moving);
    let breakline=1.-smoothstep(0.,3.4+2.5*moving,abs(edge));
    let falloff=1.-smoothstep(1.,48.,edge);
    let foam=max(breakline,coast*falloff*froth);
    let shelf=mix(shallows,vec3f(0.24,0.55,0.69),cold*0.71)*tint;
    let rgb=mix(inland,shelf*(1.-0.63*recess),coast);
    return vec4f(mix(rgb,vec3f(0.91,1.,0.96)*(tint*0.75+0.25),foam),
       max(foam,mix(1.,0.70*falloff,coast)));
}
