#version 150
uniform sampler2D Texture, Depth, Clouds, Shade;
uniform mat4 back, last, shade;
// the colour of the haze, and how much of the sun there is
uniform vec4 eye, sun, effects, viewport, haze;
// a low sun: the colour where it falls with its strength, and where it does not with the haze far off
uniform vec4 warm, cool;
out vec4 frag;

vec3 sampleAt(vec2 uv) {
    return texture(Texture, clamp(uv, viewport.xy * 0.5, 1.0 - viewport.xy * 0.5)).rgb;
}

float luma(vec3 c) { return dot(c, vec3(0.299, 0.587, 0.114)); }

// FXAA: estimate edge direction from the diagonal luminance gradient,
// then limit the filter footprint to the neighbourhood's contrast range.
vec3 smoothEdge(vec2 uv, vec3 c) {
    vec2 px = viewport.xy;
    float a = luma(sampleAt(uv-px));
    float b = luma(sampleAt(uv+vec2(px.x,-px.y)));
    float d = luma(sampleAt(uv+vec2(-px.x,px.y)));
    float e = luma(sampleAt(uv+px));
    float lo = min(luma(c),min(min(a,b),min(d,e)));
    float hi = max(luma(c),max(max(a,b),max(d,e)));
    if (hi-lo < max(0.04, hi*0.12)) return c;
    vec2 dir = vec2(d+e-a-b,a+d-b-e);
    float bias = max(0.008,(a+b+d+e)*0.03125);
    vec2 stepUV = px*clamp(dir/(min(abs(dir.x),abs(dir.y))+bias),-8.0,8.0);
    vec3 narrow = 0.5*(sampleAt(uv-stepUV/6.0)+sampleAt(uv+stepUV/6.0));
    vec3 wide = 0.5*narrow+0.25*(sampleAt(uv-stepUV*0.5)+sampleAt(uv+stepUV*0.5));
    return luma(wide)<lo || luma(wide)>hi ? narrow : wide;
}

vec3 placeAt(vec2 uv) {
    vec4 p = back*vec4(uv*2.0-1.0,texture(Depth,uv).r*2.0-1.0,1.0);
    return p.xyz/p.w;
}

// Which way the surface looks, from the places beside it: on each side the one that lies on the
// same surface, or the edges of roofs would look anywhere.
vec3 facing(vec2 uv, vec3 at) {
    vec2 px = viewport.xy;
    vec3 a = placeAt(uv+vec2(px.x,0.0))-at, b = at-placeAt(uv-vec2(px.x,0.0));
    vec3 c = placeAt(uv+vec2(0.0,px.y))-at, d = at-placeAt(uv-vec2(0.0,px.y));
    vec3 n = cross(dot(a,a)<dot(b,b) ? a : b, dot(c,c)<dot(d,d) ? c : d);
    n /= max(length(n),1e-6);
    return dot(n,eye.xyz-at)<0.0 ? -n : n;
}

// The low sun of evening and morning: its colour where it falls, the cooler sky where it does not.
vec3 lowSun(vec2 uv, vec3 at, float dist, vec3 color) {
    vec3 n = facing(uv,at);
    float falls = smoothstep(0.02,0.42,dot(n,sun.xyz));
    // leaves look everywhere, and so does what is a few dots large
    falls = mix(falls,0.75,smoothstep(3000.0,14000.0,dist)*0.6);
    float clear = smoothstep(0.35,0.95,texture(Shade,(shade*vec4(at,1.0)).xy*0.5+0.5).r);
    // That picture knows what stands in the way of the ground. A wall or a roof is on it itself, so
    // the sun falls on it as it is turned, a little less as some of them stand behind others.
    clear = mix(0.8,clear,smoothstep(0.84,0.95,n.z));
    color *= mix(vec3(1.0),mix(cool.rgb,warm.rgb,falls*clear),warm.w);
    // the breath of a morning lies over what is far
    float air = cool.w*(1.0-exp(-max(dist-0.7*eye.w,0.0)/9000.0));
    return mix(color,vec3(0.66,0.64,0.70),air);
}

void main() {
    vec2 uv = gl_FragCoord.xy*viewport.xy;
    vec3 color = sampleAt(uv);
    if (effects.w>0.5) color = smoothEdge(uv,color);
    if (sun.w == 0.0 && warm.w == 0.0 && all(equal(effects.xyz,vec3(0.0)))) {
        frag = vec4(color,1.0);
        return;
    }
    float z = texture(Depth,uv).r;
    vec4 world = back*vec4(uv*2.0-1.0,z*2.0-1.0,1.0);
    world /= world.w;
    vec3 ray = world.xyz-eye.xyz;
    float dist = max(length(ray),1.0);
    // A thin lens focused on the camera target. Reproject static geometry
    // into the previous frame for camera velocity, rejecting camera cuts.
    float radius = effects.x*min(abs(1.0-eye.w/dist)*36.0,14.0);
    vec2 motion = vec2(0.0);
    float pixels = 0.0;
    if (effects.y > 0.0) {
        vec4 old = last*world;
        if (old.w>0.0) motion = (old.xy/old.w*0.5+0.5-uv)*effects.y;
        pixels = length(motion/viewport.xy);
        if (pixels>100.0) {
            motion = vec2(0.0);
            pixels = 0.0;
        } else motion *= min(1.0,24.0/max(1.0,pixels));
    }
    if (radius>0.5 || pixels>0.75) {
        vec3 sum = 2.0*color;
        for (int i=0; i<10; ++i) {
            float f = (float(i)+0.5)*0.1;
            float angle = float(i)*2.399963;
            vec2 disk = vec2(cos(angle),sin(angle))*sqrt(f)*radius;
            sum += sampleAt(uv+disk*viewport.xy+motion*(f-0.5));
        }
        color = sum/12.0;
    }
    if (warm.w > 0.0) color = lowSun(uv,world.xyz,dist,color);
    float lengthInAir = min(dist,40000.0);
    float optical = effects.z * max(lengthInAir-0.5*eye.w,0.0)/6500.0;
    color = mix(color,haze.rgb,1.0-exp(-optical));
    if (sun.w>0.0) {
        // March towards the visible surface. Project each sample onto the
        // same cloud sheet as the terrain shadows and integrate scattering.
        float jitter = fract(52.982*fract(dot(gl_FragCoord.xy,vec2(0.06711,0.00584))));
        float stepSize = lengthInAir/sun.w;
        vec3 direction = ray/dist;
        float forward = pow(max(dot(direction,sun.xyz),0.0),4.0);
        float transmission = 1.0;
        // Haze weights telescope to 1 - transmission. Only direct light
        // depends on cloud cover, so integrate one scalar instead of RGB.
        float directLight = 0.0;
        vec3 stride = direction*stepSize;
        vec2 projection = sun.xy/sun.z;
        for(int i=0; i<int(sun.w); ++i) {
            vec3 p = eye.xyz + stride*(float(i)+jitter);
            float density = exp(-max(p.z-600.0,0.0)/1650.0);
            vec2 sheet = p.xy + projection*max(3500.0-p.z,0.0);
            float cloud = textureLod(Clouds,sheet*vec2(1.0,-1.0)/9600.0+viewport.zw,1.0).a;
            float opacity = 1.0-exp(-density*stepSize*0.000085);
            directLight += transmission*opacity*(1.0-cloud);
            transmission *= 1.0-opacity;
        }
        color = mix(0.44*haze.rgb,color,transmission) + vec3(0.66,0.56,0.41)*haze.a*(1.0+forward)*directLight;
    }
    frag = vec4(color,1.0);
}
