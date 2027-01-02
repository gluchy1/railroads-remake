//! The lamps that burn at night: what of their light falls on the ground, in a picture of the land seen
//! from above that the shaders look into (`light::GLSL_NIGHT`), and the lamps of the trains themselves.
//! The original has no light for its engines, but most of their models have the lamps.

use crate::direct::Paint;
use crate::light::Night;
use crate::passes::Pass;
use anyhow::Result;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;

/// Where the glass of a lamp is on an engine's model, and its radius.
type Glass = [f32; 4];

/// The lamps on the front of each engine, by the name of its model. Six of the oldest (and smallest of these) have
/// none there: a lantern burns on the beam between their buffers.
#[rustfmt::skip]
const ENGINES: &[(&str, &[Glass])] = &[
    ("0_4_0_grasshopper", &[[0.0, 24.9, 10.8, 1.2]]),
    ("0_6_0_dx_goods", &[[0.0, 49.1, 50.2, 1.6], [0.0, 55.9, 24.4, 1.6]]),
    ("0_8_0_webbcompound", &[[9.6, 61.0, 23.2, 1.6], [-9.6, 61.0, 23.2, 1.6]]),
    ("1-co-1_class44", &[[9.1, 96.6, 31.9, 1.4], [-9.1, 96.6, 31.9, 1.4]]),
    ("1_co_1_class40", &[[9.1, 96.6, 31.9, 1.4], [-9.1, 96.6, 31.9, 1.4]]),
    ("1do1_e18", &[[0.0, 96.9, 56.0, 1.6], [11.7, 101.1, 30.2, 1.9], [-11.5, 101.1, 30.2, 1.9]]),
    ("2-8-0_consolidation", &[[0.0, 48.4, 41.0, 2.6]]),
    ("2_2_0_planet", &[[0.0, 33.8, 14.1, 1.2]]),
    ("2_2_2_beuth", &[[0.0, 39.0, 12.7, 1.2]]),
    ("2_2_2_patentee", &[[10.1, 24.2, 26.5, 1.6], [-10.1, 24.2, 26.5, 1.6]]),
    ("2_4_0_medoc", &[[0.0, 53.0, 40.3, 1.6], [13.8, 58.2, 22.5, 1.6], [-13.8, 58.2, 22.5, 1.6]]),
    ("2_4_2_class121", &[[8.0, 68.8, 21.3, 1.9], [-8.0, 68.8, 21.3, 1.9]]),
    ("2_6_0_mogul", &[[0.0, 61.3, 48.8, 2.6]]),
    ("2_8_2_mikado", &[[0.0, 82.3, 36.8, 2.6]]),
    ("4_2_0_crampton", &[[0.0, 51.0, 42.7, 2.8]]),
    ("4_2_0_norris", &[[0.0, 31.1, 9.4, 1.2]]),
    ("4_2_2_ironduke", &[[0.0, 40.5, 41.5, 1.6]]),
    ("4_2_2_spinner", &[[0.0, 46.7, 45.2, 1.6], [11.7, 61.6, 21.1, 1.6], [-11.7, 61.6, 21.1, 1.6]]),
    ("4_2_2_stirling", &[[0.0, 56.4, 17.8, 1.2]]),
    ("4_4_0_american", &[[0.0, 44.9, 44.3, 2.6]]),
    ("4_4_0_claudhamilton", &[[0.0, 65.5, 19.2, 1.2]]),
    ("4_4_0_s3", &[[12.7, 62.2, 21.6, 1.9], [-13.6, 62.2, 21.6, 1.9]]),
    ("4_4_2_deglehnatlantic", &[[0.0, 74.3, 43.1, 1.9]]),
    ("4_6_0_p8", &[[0.0, 62.9, 38.7, 1.9], [12.7, 66.9, 22.0, 1.9], [-12.4, 66.9, 22.0, 1.9]]),
    ("4_6_0_tenwheeler", &[[0.0, 66.4, 49.5, 2.6]]),
    ("4_6_2_a1", &[[15.0, 102.6, 20.2, 1.6], [-15.0, 102.6, 20.2, 1.6]]),
    ("4_6_2_a4", &[[17.6, 82.8, 23.9, 1.2], [-16.9, 82.8, 23.9, 1.2]]),
    ("4_6_2_class01", &[[0.0, 79.9, 42.2, 1.6], [11.0, 82.0, 18.3, 1.6], [-10.8, 82.0, 18.3, 1.6]]),
    ("4_6_2_nordpacific", &[[12.9, 97.1, 27.2, 1.9], [-12.7, 97.1, 27.2, 1.9]]),
    ("4_6_2_pacific", &[[0.0, 86.6, 37.0, 2.6]]),
    ("4_8_4_242_a1", &[[12.7, 100.8, 21.1, 1.9], [-12.2, 100.8, 21.1, 1.9], [0.0, 95.1, 39.6, 1.9]]),
    ("4_8_4_gs_2", &[[0.0, 104.0, 40.1, 2.6]]),
    ("bobobo_re66", &[[11.2, 94.8, 24.4, 1.9], [-10.8, 94.9, 24.4, 1.9], [0.0, 94.7, 48.5, 1.6]]),
    ("emd_f3_a", &[[0.0, 90.8, 48.8, 2.6], [17.1, 86.0, 43.1, 1.2], [-17.1, 86.0, 43.1, 1.2]]),
    ("emd_gp38_2", &[[0.0, 94.9, 36.8, 1.4], [0.0, 94.9, 34.0, 1.4]]),
    ("es1", &[[0.0, 69.2, 34.9, 2.3]]),
    ("ge66crocodile", &[[0.0, 88.0, 31.4, 1.9], [15.7, 91.3, 21.3, 2.8], [-15.5, 91.3, 21.3, 2.8]]),
    ("p5a", &[[0.0, 102.4, 40.5, 2.3], [13.8, 96.7, 45.7, 0.9], [-13.8, 96.7, 45.7, 0.9]]),
    ("tgv", &[[7.7, 95.2, 23.9, 1.6], [-7.7, 95.3, 23.9, 1.6]]),
    ("v200_bb", &[[10.3, 92.4, 28.8, 1.6], [-10.1, 92.4, 28.8, 1.6], [0.0, 76.6, 58.1, 1.4]]),
];

/// The lamps of the engine with this model. One we do not know stays dark.
pub fn of_engine(kfm: &str) -> &'static [Glass] {
    let name = crate::assets::stem(kfm).rsplit(['/', '\\']).next().unwrap_or_default();
    ENGINES.iter().find(|e| e.0.eq_ignore_ascii_case(name)).map_or(&[], |e| e.1)
}

/// What is lit at some place.
#[derive(Clone, Copy)]
pub enum Lit {
    /// An engine with these lamps stands there, `ENGINE_SCALE` in the matrix, and how solid it is.
    Engine(Mat4, &'static [Glass], f32),
    /// Light falls out of a car's windows, so much of it: its middle, and its half length along.
    Car(Mat4, f32, f32),
    /// Windows all around: the middle on the ground, how far the light goes and how strong it is.
    House(Vec3, f32, f32),
    /// The red lamp on the block at the end of a track.
    Stop(Vec3),
    /// A lantern in a street or on a platform: its light, and the ground below.
    Lantern(Vec3, f32),
}

/// A lamp as the eye sees it.
struct Glow {
    at: Vec3,
    /// Where it shines to. None: all around.
    ahead: Option<Vec3>,
    radius: f32,
    colour: Vec3,
}

/// The light of an engine's lamps in the air before it.
struct Beam {
    at: Vec3,
    ahead: Vec3,
    /// From its middle to the edge where it begins, and how far it is seen.
    wide: f32,
    long: f32,
    colour: Vec3,
}

/// Side of the picture of the light on the ground.
const SIDE: u32 = 1024;
/// As bright as the picture can say, in daylight. It has the root of that.
const FULL: f32 = 1.6;

pub struct Lamps {
    ground: RenderTarget,
    spill: Paint,
    glow: Paint,
    glows: Vec<Glow>,
    beams: Vec<Beam>,
}

const VS: &str = r#"#version 150
in vec3 position;
in vec2 texcoord;
in vec4 color0;
in vec4 normal;
out vec2 uv;
out vec4 col;
out vec4 kind;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
    col = color0 / 255.0;
    kind = normal;
}
"#;

/// What lies on the ground. `uv` is in units of the world, `kind` what it is and its measures.
const SPILL: &str = r#"#version 150
precision highp float;
in vec2 uv;
in vec4 col;
in vec4 kind;
out vec4 frag;
void main() {
    float l;
    if (kind.x < 0.5) {
        // the cone of a headlight that is turned a little down: it meets the ground ahead of the engine
        float wide = 16.0 + uv.y * 0.32;
        float near = smoothstep(0.0, kind.z * 0.11, uv.y);
        float far = uv.y / kind.z;
        float across = uv.x / wide;
        l = exp(-across * across * 1.6) * near * pow(max(1.0 - far, 0.0), 1.5) * 2.0 / (1.0 + 2.5 * far);
    } else if (kind.x < 1.5) {
        // out of a row of windows to both sides, in the shade right under them
        float out_ = abs(uv.x) - kind.y;
        float past = max(abs(uv.y) - kind.z * 0.72, 0.0) / (kind.z * 0.35);
        l = smoothstep(-16.0, 24.0, out_) * exp(-max(out_, 0.0) / 46.0) * exp(-past * past);
        l *= 1.0 - smoothstep(0.7, 1.0, abs(uv.x) / (kind.y + 190.0));
    } else {
        float r = min(length(uv) / kind.y, 1.0);
        // the light of many houses is no brighter than that of one, there is only more of it
        l = (1.0 - r * r) * (1.0 - r * r);
        frag = vec4(sqrt(col.rgb * col.a), 1.0) * l;
        return;
    }
    vec3 c = sqrt(col.rgb * col.a * l);
    // light on light does not grow past all there is
    frag = vec4(c, max(c.r, max(c.g, c.b)));
}
"#;

/// Lamps in the air: `kind.x` 0: the glass and its glare, 1: a beam.
const GLOW: &str = r#"#version 150
precision highp float;
in vec2 uv;
in vec4 col;
in vec4 kind;
out vec4 frag;
void main() {
    float l;
    vec3 c = col.rgb;
    if (kind.x < 0.5) {
        // `uv` in radii of the glass, the picture is `kind.y` of them wide
        float r = length(uv);
        float edge = max(1.0 - r / kind.y, 0.0);
        float glass = 1.0 - smoothstep(0.75, 1.15, r);
        float glare = edge * edge * (0.8 / (1.0 + 0.4 * r * r) + 0.09);
        // the lashes of the eye
        vec2 a = abs(uv);
        float star = edge * edge * edge * 0.16 * (exp(-a.y * 2.2) / (1.0 + 0.25 * a.x) + 0.6 * exp(-a.x * 2.2) / (1.0 + 0.25 * a.y));
        l = glass + glare + star;
        c = mix(c, vec3(1.0), 0.75 * glass);
    } else {
        float x = uv.x * uv.x;
        l = exp(-3.0 * x) * (1.0 - x) * (1.0 - uv.y) * (1.0 - uv.y) * smoothstep(0.0, 0.03, uv.y) / (1.0 + 2.0 * uv.y);
    }
    frag = vec4(c * col.a * l, col.a * l);
}
"#;

/// `hidden`: by what is before it. Depth is tested only where it is written as well, see `Lamps::draw`.
fn paint(fragment: &str, over: BlendFactor, hidden: bool) -> Result<Paint> {
    let blend = Some(BlendState::new(Equation::Add, BlendFactor::One, over));
    let depth_test = if hidden { Comparison::LessOrEqual } else { Comparison::Always };
    let pipeline_params = PipelineParams { color_blend: blend, alpha_blend: blend, depth_test, depth_write: hidden, ..Default::default() };
    Paint::new(VS, fragment, MaterialParams { pipeline_params, ..Default::default() })
}

/// Four corners with what the shader wants to know of each.
fn quad(mesh: &mut Mesh, corners: [(Vec3, Vec2); 4], colour: Vec4, kind: Vec4) {
    let from = mesh.vertices.len() as u16;
    mesh.vertices.extend(corners.map(|(position, uv)| Vertex {
        position,
        uv,
        color: colour.to_array().map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8),
        normal: kind,
    }));
    mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|k| from + k));
}

const SQUARE: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

fn empty() -> Mesh {
    Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None }
}

/// Draw it, in parts if it is too much for one call.
fn show(mesh: &Mesh, with: &Paint) {
    gl_use_material(with);
    for vertices in mesh.vertices.chunks(4000) {
        draw_mesh(&Mesh { vertices: vertices.to_vec(), indices: mesh.indices[..vertices.len() / 4 * 6].to_vec(), texture: None });
    }
    gl_use_default_material();
}

/// How much light reaches the land from a track so far over it: none from high bridges and tunnels.
fn on_land(over: f32) -> f32 {
    (1.0 - (over - 50.0) / 90.0).min(1.0 + (over + 60.0) / 60.0).clamp(0.0, 1.0)
}

/// The colour of a lamp behind glass, and of one that throws its light ahead.
fn colours(electric: f32) -> [Vec3; 2] {
    let between = |oil: Vec3, electric_light: Vec3| oil.lerp(electric_light, electric);
    [between(vec3(1.0, 0.50, 0.17), vec3(1.0, 0.72, 0.40)), between(vec3(1.0, 0.64, 0.28), vec3(1.0, 0.93, 0.76))]
}

impl Drop for Lamps {
    fn drop(&mut self) {
        // its number may soon be that of another picture
        crate::light::set_pools(0);
    }
}

impl Lamps {
    pub fn new() -> Result<Self> {
        let ground = render_target(SIDE, SIDE);
        ground.texture.set_filter(FilterMode::Linear);
        let lit = Self {
            ground,
            spill: paint(SPILL, BlendFactor::OneMinusValue(BlendValue::SourceAlpha), false)?,
            glow: paint(GLOW, BlendFactor::One, true)?,
            glows: Vec::new(),
            beams: Vec::new(),
        };
        crate::light::set_pools(crate::direct::picture(&lit.ground.texture));
        Ok(lit)
    }

    /// Take up `all` that is lit, for a view of `dist` around `centre`, and say in `night` where its light is.
    /// `ground`: how high the land is.
    pub fn light(&mut self, all: impl IntoIterator<Item = Lit>, centre: Vec3, dist: f32, night: &mut Night, ground: impl Fn(Vec2) -> f32) {
        self.glows.clear();
        self.beams.clear();
        if night.windows <= 0.0 {
            return;
        }
        let on = (night.windows * 5.0).min(1.0);
        let [window, lamp] = colours(night.electric);
        // the same squares of land for the same texels, however the view moves
        let half = 2f32.powf(((dist.clamp(1200.0, 12_000.0) * 1.7).log2() * 2.0).ceil() / 2.0);
        let texel = 2.0 * half / SIDE as f32;
        let middle = (centre.truncate() / texel).round() * texel;
        let near = |p: Vec3, reach: f32| (p.truncate() - middle).abs().max_element() < half + reach;
        let mut mesh = empty();
        for lit in all {
            match lit {
                Lit::Engine(at, lamps, solid) if !lamps.is_empty() => {
                    let on = on * solid;
                    let size = at.y_axis.truncate().length();
                    let ahead = at.y_axis.truncate().normalize_or_zero();
                    for &[x, y, z, r] in lamps {
                        let place = at.transform_point3(vec3(x, y, z));
                        self.glows.push(Glow { at: place, ahead: Some(ahead), radius: r * size, colour: lamp * on });
                    }
                    let count = lamps.len() as f32;
                    let mean = lamps.iter().map(|&[x, y, z, _]| vec3(x, y, z)).sum::<Vec3>() / count;
                    let front = at.transform_point3(mean);
                    let strong = (lamps.iter().map(|l| l[3]).sum::<f32>() / 2.6).clamp(0.4, 1.0);
                    let long = (380.0 + 520.0 * night.electric) * (0.55 + 0.45 * strong);
                    // (a small lantern marks the engine, no more)
                    if lamps.iter().any(|l| l[3] > 1.3) {
                        let wide = lamps.iter().map(|&[x, _, z, r]| vec2(x, z).distance(vec2(0.0, mean.z)) + r).sum::<f32>() / count;
                        let long = (170.0 + 330.0 * night.electric) * (0.6 + 0.4 * strong);
                        self.beams.push(Beam { at: front, ahead, wide: wide * size, long, colour: lamp * on });
                    }
                    let way = ahead.truncate().normalize_or_zero();
                    let rest = on_land(at.w_axis.z - ground(front.truncate() + way * long * 0.25));
                    if rest > 0.0 && near(front, long) {
                        let side = vec2(way.y, -way.x);
                        let wide = 16.0 + long * 0.6;
                        let corner = |(x, y): (f32, f32)| {
                            let (x, y) = (x * wide, (y * 0.5 + 0.5) * long);
                            ((front.truncate() + side * x + way * y).extend(0.0), vec2(x, y))
                        };
                        let power = strong * rest * on * (0.55 + 0.45 * night.electric);
                        quad(&mut mesh, SQUARE.map(corner), (lamp * power).extend(1.0 / 1.2), vec4(0.0, 0.0, long, 0.0));
                    }
                }
                Lit::Car(at, half_length, much) => {
                    let way = at.y_axis.truncate().truncate().normalize_or_zero();
                    let middle = at.w_axis.truncate();
                    let rest = on_land(middle.z - ground(middle.truncate()));
                    if rest > 0.0 && near(middle, 400.0) {
                        let side = vec2(way.y, -way.x);
                        let (w, l) = (215.0, half_length * 1.5);
                        let corner =
                            |(x, y): (f32, f32)| ((middle.truncate() + side * x * w + way * y * l).extend(0.0), vec2(x * w, y * l));
                        quad(&mut mesh, SQUARE.map(corner), (window * much * rest * on).extend(0.30), vec4(1.0, 25.0, half_length, 0.0));
                    }
                }
                Lit::House(at, reach, much) => {
                    if near(at, reach) {
                        let corner = |(x, y): (f32, f32)| ((at.truncate() + vec2(x, y) * reach).extend(0.0), vec2(x, y) * reach);
                        quad(&mut mesh, SQUARE.map(corner), (window * much * night.windows).extend(1.0), vec4(2.0, reach, 0.0, 0.0));
                    }
                }
                Lit::Stop(at) => self.glows.push(Glow { at, ahead: None, radius: 4.0, colour: vec3(1.0, 0.07, 0.03) * on }),
                Lit::Lantern(at, below) => {
                    let reach = 95.0 + 45.0 * night.electric;
                    self.glows.push(Glow { at, ahead: None, radius: 2.2, colour: window * 0.75 * on });
                    if at.z - below < 140.0 && near(at, reach) {
                        let corner = |(x, y): (f32, f32)| ((at.truncate() + vec2(x, y) * reach).extend(0.0), vec2(x, y) * reach);
                        quad(&mut mesh, SQUARE.map(corner), (window * on).extend(0.34), vec4(2.0, reach, 0.0, 0.0));
                    }
                }
                Lit::Engine(..) => {}
            }
        }
        let view = Mat4::orthographic_rh_gl(middle.x - half, middle.x + half, middle.y - half, middle.y + half, -1.0, 1.0);
        set_camera(&Pass { view_proj: view, to: &self.ground, depth: false });
        clear_background(BLACK);
        show(&mesh, &self.spill);
        set_default_camera();
        night.pools = [middle.x, middle.y, 1.0 / half, FULL];
    }

    /// The lamps as they are seen from `eye`, those that stand where `seen` says, over all that is solid.
    pub fn draw(&self, eye: Vec3, seen: impl Fn(Vec3) -> bool) {
        let mut mesh = empty();
        for g in self.glows.iter().filter(|g| seen(g.at)) {
            let to_eye = eye - g.at;
            let dist = to_eye.length().max(1.0);
            let back = to_eye / dist;
            let right = back.cross(Vec3::Z).normalize_or(Vec3::X);
            let up = right.cross(back);
            // from behind nothing is seen of it, from the side little
            let faces = g.ahead.map_or(0.8, |a| ((a.dot(back) + 0.12) / 1.12).clamp(0.0, 1.0).powf(0.7));
            if faces > 0.0 {
                // from afar it is a spark still
                let r = g.radius.max(dist * 0.0011);
                let wide = 11.0 + 7.0 * faces;
                // nearer to the eye and as much smaller, or its glare would be cut off where it meets the
                // ground and the engine; what stands before the lamp still hides it
                let nearer = (wide * r * 0.6).min(45.0).min(dist * 0.5);
                let size = wide * r * (1.0 - nearer / dist);
                let corner = |(x, y): (f32, f32)| (g.at + back * nearer + (right * x + up * y) * size, vec2(x, y) * wide);
                quad(&mut mesh, SQUARE.map(corner), g.colour.extend(faces), vec4(0.0, wide, 0.0, 0.0));
            }
        }
        for b in self.beams.iter().filter(|b| seen(b.at)) {
            // (turned a little down, as on the ground)
            let along = (b.ahead - Vec3::Z * 0.075).normalize();
            let across = along.cross((eye - b.at).normalize_or_zero());
            let turned = across.length();
            if turned > 0.05 {
                let side = across / turned;
                // in steps, for it grows wider
                const STEPS: usize = 6;
                let edge = |k: usize, x: f32| {
                    let y = k as f32 / STEPS as f32;
                    (b.at + along * y * b.long + side * x * (b.wide + y * b.long * 0.22), vec2(x, y))
                };
                for k in 0..STEPS {
                    let corners = [edge(k, -1.0), edge(k, 1.0), edge(k + 1, 1.0), edge(k + 1, -1.0)];
                    quad(&mut mesh, corners, b.colour.extend(0.40 * turned), vec4(1.0, 0.0, 0.0, 0.0));
                }
            }
        }
        if !mesh.vertices.is_empty() {
            let flush = || unsafe { get_internal_gl() }.flush();
            flush();
            // SAFETY: render thread; lamps do not hide each other, and the mask is put back at once.
            unsafe { miniquad::gl::glDepthMask(0) };
            show(&mesh, &self.glow);
            flush();
            unsafe { miniquad::gl::glDepthMask(1) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_is_known_by_its_model() {
        assert_eq!(of_engine("4_4_0_American.kfm").len(), 1);
        assert_eq!(of_engine("Trains/TGV/TGV.KFM").len(), 2);
        assert!(of_engine("a_mod_of_mine.kfm").is_empty());
        for (k, e) in ENGINES.iter().enumerate() {
            assert!(e.0 == e.0.to_lowercase() && ENGINES[..k].iter().all(|o| o.0 != e.0), "{}", e.0);
        }
    }

    #[test]
    fn no_light_falls_on_the_land_from_a_high_bridge_or_out_of_a_tunnel() {
        assert_eq!([on_land(0.0), on_land(30.0), on_land(140.0), on_land(-120.0)], [1.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_lamps_are_on_the_engines() {
        let install = crate::world::install_dir();
        let a = crate::assets::Assets::open(&install).unwrap();
        for map in ["US_East", "France", "UK", "Germany"] {
            for e in crate::world::World::load_layout(&install, map, Default::default()).unwrap().engines {
                assert!(!of_engine(&e.kfm).is_empty(), "{} has no lamps", e.kfm);
            }
        }
        for (name, lamps) in ENGINES {
            let m = crate::model::Model::load(&a, &format!("{name}.nif")).unwrap();
            let (min, max) = m.parts.iter().flat_map(|p| &p.positions).fold((Vec3::MAX, Vec3::MIN), |(l, h), &v| {
                let v = Vec3::from(v);
                (l.min(v), h.max(v))
            });
            for &[x, y, z, r] in *lamps {
                let p = vec3(x, y, z);
                assert!(p.cmpge(min - r).all() && p.cmple(max + r).all(), "{name}: {p} is not on it, {min} to {max}");
                assert!(y > 0.0, "{name}: {p} is not at its front");
            }
        }
    }
}
