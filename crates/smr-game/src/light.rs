//! The original's lighting (`City.fx`, `NormalMap.fx`, `TerrainShader2.fx`): light comes from a
//! cube map the scenario names (`szCubeLightTexture`), looked up by the normal. Cubes are kept
//! as octahedral 2D textures, since materials here take only those.

use anyhow::{Context, Result, ensure};
use std::path::Path;

/// Towards the sun, turned by 210 and -56 degrees: the game tells it
/// every shader each frame, whatever their files say.
pub const SUN: [f32; 3] = [0.484_275, -0.279_596, 0.829_038];
// The map render and its shadow, cloud and reflection passes share one
// direction. Restore the original for portraits and interior scenes.
thread_local!(static DIRECTION: std::cell::Cell<[f32;3]> = const { std::cell::Cell::new(SUN) });
pub fn direction() -> [f32; 3] {
    DIRECTION.get()
}

/// What the night does to all that is drawn, as [`GLSL_NIGHT`] takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Night {
    /// How dark it is: 0 by day, 1 at night.
    pub dark: f32,
    /// How many of the windows are lit, 0 to 1. None: no lamp of any kind burns.
    pub windows: f32,
    /// What burns in them: 0 oil, 1 electric light.
    pub electric: f32,
    pub _free: f32,
    /// The square that the picture of the light on the ground covers: its middle and one over half
    /// its width, then how bright what is full in it is.
    pub pools: [f32; 4],
}

thread_local! {
    static NIGHT: std::cell::Cell<Night> = const { std::cell::Cell::new(Night { dark: 0.0, windows: 0.0, electric: 0.0, _free: 0.0, pools: [0.0; 4] }) };
    /// The picture of the light on the ground, as the card knows it.
    static POOLS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

impl Night {
    /// The first four of its numbers, for shaders that no lamp shines on.
    pub fn how(&self) -> [f32; 4] {
        [self.dark, self.windows, self.electric, 0.0]
    }
}

pub fn night() -> Night {
    NIGHT.get()
}

pub fn pools() -> u32 {
    POOLS.get()
}

/// `picture` has to live until this is called again; 0: there is none.
pub fn set_pools(picture: u32) {
    POOLS.set(picture);
}

/// The sun and the dark that all is drawn in from now on.
pub fn set_sky(sun: [f32; 3], night: Night) {
    DIRECTION.set(sun);
    NIGHT.set(night);
}

/// The light of the original: for maps, portraits and rooms.
pub fn noon() {
    set_sky(SUN, Night::default());
}

/// What `moonlit` of the shaders makes of a colour, as far as it is dark.
pub fn at_night([r, g, b]: [f32; 3], dark: f32) -> [f32; 3] {
    let grey = r * 0.299 + g * 0.587 + b * 0.114;
    let moon = |c: f32, k: f32, least: f32| (grey + (c - grey) * 0.7) * k + least;
    let far = [moon(r, 0.27, 0.006), moon(g, 0.34, 0.012), moon(b, 0.52, 0.032)];
    std::array::from_fn(|k| [r, g, b][k] + (far[k] - [r, g, b][k]) * dark)
}

/// `moonlit(c)`: colour `c`, as it goes to the screen by day, in the light of the moon.
pub const GLSL_MOON: &str = r#"
// see `Night`
uniform vec4 night;
vec3 moonlit(vec3 c) {
    vec3 moon = mix(vec3(dot(c, vec3(0.299, 0.587, 0.114))), c, 0.7) * vec3(0.27, 0.34, 0.52) + vec3(0.006, 0.012, 0.032);
    return mix(c, moon, night.x);
}
"#;

/// `nightfall(c, at, up)`, after [`GLSL_MOON`]: colour `c`, as it goes to the screen by day, in the light of the moon and of
/// the lamps that shine on the ground there. `up`: how far over the ground.
pub const GLSL_NIGHT: &str = r#"
uniform vec4 pools;
uniform sampler2D Pools;
// what the lamps give a place on the ground
vec3 lamplight(vec3 at) {
    vec2 p = (at.xy - pools.xy) * pools.z;
    float edge = 1.0 - smoothstep(0.8, 1.0, max(abs(p.x), abs(p.y)));
    vec3 l = texture2D(Pools, p * 0.5 + 0.5).rgb;
    return l * l * edge * pools.w;
}
vec3 nightfall(vec3 c, vec3 at, float up) {
    if (night.x <= 0.0) return c;
    vec3 dark = moonlit(c);
    if (pools.w > 0.0) dark = sqrt(dark * dark + c * c * lamplight(at) * exp2(-max(up, 0.0) / 70.0));
    return dark;
}
"#;

/// `windows(c, uv, who)`: colour `c`, as it is by night, with the lit windows there. `Panes` has four
/// groups of windows, one in each colour; `who` is how late each lights up. `waits(at, n)`: that of the
/// wall that faces `n` of the house that stands at `at`.
pub const GLSL_PANES: &str = r#"
uniform sampler2D Panes;
vec3 windows(vec3 c, vec2 uv, vec4 who) {
    vec4 panes = texture2D(Panes, uv);
    vec4 lit = panes * clamp((night.y - who) * 30.0, 0.0, 1.0);
    vec2 size = vec2(textureSize(Panes, 0));
    float far = log2(max(length(dFdx(uv) * size), length(dFdy(uv) * size)) + 1e-6);
    // no day is mirrored in the glass any more, lit or not
    float glass = min(dot(panes, vec4(1.4)), 1.0);
    c *= 1.0 - night.x * (0.55 * glass + 0.35 * min(dot(lit, vec4(1.4)), 1.0));
    float all = dot(lit, vec4(1.0));
    if (all <= 0.0) return c;
    // no two rooms have the same lamp
    vec4 warm = clamp(night.z + fract(who * 17.0) * 0.5 - 0.25, 0.0, 1.0);
    vec3 lamp = mix(vec3(1.0, 0.40, 0.085), vec3(1.0, 0.72, 0.36), dot(lit, warm) / all);
    // from afar the walls take what is left of a window: the eye does not see it so
    return sqrt(c * c + lamp * all * 1.1 * (1.0 + 0.35 * clamp(far - 0.5, 0.0, 3.0)));
}
"#;
pub const GLSL_WAITS: &str = r#"
vec4 waits(vec3 at, vec3 n) {
    vec3 a = abs(n);
    float side = a.x > a.y ? (n.x > 0.0 ? 1.0 : 2.0) : (n.y > 0.0 ? 3.0 : 4.0);
    vec2 k = floor(at.xy * 0.5) + side * vec2(37.0, 71.0);
    vec3 p = fract(vec3(k.xyx) * vec3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yzx + 33.33);
    return fract(vec4((p.x + p.y) * p.z, (p.x + p.z) * p.y, (p.y + p.z) * p.x, (p.x + p.y + p.z) * 3.7));
}
"#;

/// The light all around that parts without maps have besides the sun's.
pub const AROUND: f32 = 35.0 / 255.0;

/// Side of the octahedral textures.
pub const SIDE: usize = 256;

/// Start of a vertex shader written with the old names (`attribute`, `varying`), and of a fragment
/// shader (`varying`, `texture2D`), which writes `frag`.
pub const VS_HEAD: &str = "#version 150\n#define attribute in\n#define varying out\nprecision highp float;\n";
pub const FS_HEAD: &str = "#version 150\nprecision highp float;\n#define varying in\n#define texture2D texture\nout vec4 frag;\n";

/// `lin(c)`: a colour as the graphics card reads it from an sRGB texture (within 0.003 of the
/// standard's curve). The shaders end with sqrt(), so what they draw is a little darker than
/// the textures: the floor of the roundhouse comes out right to 1 in 255 this way, a
/// sixth too light with plain squares.
pub const GLSL_LINEAR: &str = r#"
vec3 lin(vec3 c) { return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878); }
"#;

/// `octa(n)`: where direction `n` (any length) lies in such a texture.
pub const GLSL_OCTA: &str = r#"
vec2 octa(vec3 n) {
    n /= abs(n.x) + abs(n.y) + abs(n.z) + 1e-6;
    vec2 p = n.xy;
    if (n.z < 0.0) p = (1.0 - abs(n.yx)) * vec2(n.x >= 0.0 ? 1.0 : -1.0, n.y >= 0.0 ? 1.0 : -1.0);
    return p * (255.0 / 512.0) + 0.5;
}
"#;

/// `shade(base, paint, n, at, uv, gain, lit)`: RRT_NormalMap_Spec_Env_CubeLight_PS_20, CityPS20 or
/// Track_PS20. `paint` colours what the alpha of the normal map leaves to it (`f3PlayerColor`).
/// `gain` = light and reflection factors, and the power of the shine: that of track (32) does not
/// depend on the light. `lit` is what shadows leave of the light. The textures of colours are sRGB;
/// sqrt() of the result goes to the screen.
pub const GLSL_SHADE: &str = r#"
uniform sampler2D NormalMap;
uniform sampler2D SpecMask;
uniform sampler2D EnvMask;
uniform sampler2D EnvMap;
uniform sampler2D Cube;
uniform vec3 cam;
vec3 bumped(vec3 n, vec3 at, vec2 uv, vec3 m) {
    vec3 dp1 = dFdx(at); vec3 dp2 = dFdy(at);
    vec2 d1 = dFdx(uv); vec2 d2 = dFdy(uv);
    vec3 p2 = cross(dp2, n); vec3 p1 = cross(n, dp1);
    vec3 t = p2 * d1.x + p1 * d2.x;
    vec3 b = p2 * d1.y + p1 * d2.y;
    float s = max(dot(t, t), dot(b, b));
    if (s < 1e-20) return n;
    s = inversesqrt(s);
    return normalize(t * s * m.x + b * s * m.y + n * m.z);
}
vec3 shade(vec3 base, vec3 paint, vec3 n, vec3 at, vec2 uv, vec3 gain, vec3 lit) {
    vec4 m = texture2D(NormalMap, uv);
    n = bumped(n, at, uv, m.rgb * 2.0 - 1.0);
    vec3 v = normalize(cam - at);
    // (the size of the picture by hand here too: what looks down lies beside a fold, and took the
    // smallest one, much too bright, wherever its bumps crossed that)
    vec3 up = normalize(n + vec3(0.0, 0.0, 0.5));
    float bend = max(length(dFdx(up)), length(dFdy(up)));
    vec3 l = textureLod(Cube, octa(up), max(log2(bend * 128.0 + 1e-6), 0.0)).rgb;
    vec3 d = lin(l) * gain.x;
    vec3 sm = texture2D(SpecMask, uv).rgb;
    vec3 em = texture2D(EnvMask, uv).rgb;
    float s = pow(max(dot(n, (v + n) * 0.5), 0.0), gain.z);
    vec3 spec = (gain.z > 20.0 ? vec3(s) : clamp(s * d, 0.0, 1.0)) * lin(sm);
    // the more the direction changes from pixel to pixel, the smaller picture is read, as a
    // graphics card does with a cube map (across the folds of ours it cannot tell by itself)
    vec3 r = reflect(-v, n);
    float turn = max(length(dFdx(r)), length(dFdy(r)));
    vec4 e = textureLod(EnvMap, octa(r), max(log2(turn * 128.0 + 1e-6), 0.0));
    vec3 env = gain.y * lin(e.rgb) * lin(em) * e.a;
    return d * lin(base) * mix(paint, vec3(1.0), m.a) * lit + spec + env;
}
"#;

/// A direction's face and texel centre coordinates (0..1) in a D3D cube map.
fn face_uv(d: [f32; 3]) -> (usize, f32, f32) {
    let [x, y, z] = d;
    let (ax, ay, az) = (x.abs(), y.abs(), z.abs());
    let (f, s, t, m) = if ax >= ay && ax >= az {
        if x > 0.0 { (0, -z, -y, ax) } else { (1, z, -y, ax) }
    } else if ay >= az {
        if y > 0.0 { (2, x, z, ay) } else { (3, x, -z, ay) }
    } else if z > 0.0 {
        (4, x, -y, az)
    } else {
        (5, -x, -y, az)
    };
    (f, (s / m + 1.0) * 0.5, (t / m + 1.0) * 0.5)
}

/// Direction of octahedral coordinates in -1..1.
fn octa_dir(p: [f32; 2]) -> [f32; 3] {
    let z = 1.0 - p[0].abs() - p[1].abs();
    if z >= 0.0 {
        [p[0], p[1], z]
    } else {
        let sign = |v: f32| if v >= 0.0 { 1.0 } else { -1.0 };
        [(1.0 - p[1].abs()) * sign(p[0]), (1.0 - p[0].abs()) * sign(p[1]), z]
    }
}

/// The cube map of `path` as `SIDE` x `SIDE` octahedral RGBA.
pub fn octahedral(path: &Path) -> Result<Vec<u8>> {
    unfold(&std::fs::read(path).with_context(|| path.display().to_string())?).with_context(|| path.display().to_string())
}

/// The same of a cube map's DDS file already read.
pub fn unfold(bytes: &[u8]) -> Result<Vec<u8>> {
    let faces = crate::dds::decode_faces(bytes)?;
    ensure!(faces.len() == 6, "not a cube map");
    let mut out = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let c = |v: usize| v as f32 / (SIDE - 1) as f32 * 2.0 - 1.0;
            let (f, u, v) = face_uv(octa_dir([c(x), c(y)]));
            let img = &faces[f];
            let (fx, fy) = (u * img.width as f32 - 0.5, v * img.height as f32 - 0.5);
            let at = |x: f32, y: f32, k: usize| {
                let (x, y) = (x.clamp(0.0, (img.width - 1) as f32) as usize, y.clamp(0.0, (img.height - 1) as f32) as usize);
                img.pixels[(y * img.width + x) * 4 + k] as f32
            };
            let (x0, y0) = (fx.floor(), fy.floor());
            let (a, b) = (fx - x0, fy - y0);
            for k in 0..4 {
                let top = at(x0, y0, k) * (1.0 - a) + at(x0 + 1.0, y0, k) * a;
                let low = at(x0, y0 + 1.0, k) * (1.0 - a) + at(x0 + 1.0, y0 + 1.0, k) * a;
                out.push((top * (1.0 - b) + low * b).round() as u8);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the original game"]
    fn cube_light_is_bright_towards_the_sun() {
        let dir = crate::world::install_dir().join("Assets/SharedMaps");
        if !dir.exists() {
            return;
        }
        for name in ["RRT_Cube_Light_map_128.dds", "RRT_Cube_Light_map_128_SW.dds"] {
            let px = octahedral(&dir.join(name)).unwrap();
            let lum = |d: [f32; 3]| {
                let s = d[0].abs() + d[1].abs() + d[2].abs();
                let at = |v: f32| ((v / s + 1.0) * 0.5 * (SIDE - 1) as f32).round() as usize;
                let i = (at(d[1]) * SIDE + at(d[0])) * 4;
                px[i] as u32 + px[i + 1] as u32 + px[i + 2] as u32
            };
            assert!(lum(SUN) > 700, "{name}: {}", lum(SUN));
            assert!(lum([-1.0, 1.0, 0.1]) < 300, "{name}: {}", lum([-1.0, 1.0, 0.1]));
        }
        assert_eq!(face_uv([0.0, 0.0, 1.0]), (4, 0.5, 0.5));
    }

    #[test]
    fn the_moon_is_the_same_for_the_sky_as_in_the_shaders() {
        let day = [0.3, 0.6, 0.9];
        assert_eq!(at_night(day, 0.0), day);
        // white shows the numbers of `GLSL_MOON`
        for (c, [k, least]) in at_night([1.0; 3], 1.0).into_iter().zip([[0.27, 0.006], [0.34, 0.012], [0.52, 0.032]]) {
            assert!((c - k - least).abs() < 1e-5);
            assert!(GLSL_MOON.contains(&k.to_string()) && GLSL_MOON.contains(&least.to_string()));
        }
    }
}
