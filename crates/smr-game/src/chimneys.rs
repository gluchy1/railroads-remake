//! Thin smoke from the chimneys of the houses in the towns. The chimneys are found in the shape of
//! each model, so houses of mods and other maps smoke as well.

use macroquad::miniquad::*;
use macroquad::models::{Mesh, Vertex, draw_mesh};
use macroquad::prelude::*;
use smr_game::direct::Paint;
use smr_game::frustum::{Frustum, Solid};
use std::collections::HashMap;
use std::rc::Rc;

const VS: &str = r#"#version 150
in vec3 position;
in vec2 texcoord;
in vec4 color0;
in vec4 normal;
out vec2 uv;
out vec2 drift;
out vec4 col;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
    drift = normal.xy;
    col = color0 / 255.0;
}
"#;

/// `uv`: across the plume (-1 to 1) and along it (0 to 1). `drift`: where in the noise, which rises
/// with the smoke and breaks it up more the higher it gets.
const FS: &str = r#"#version 150
precision highp float;
in vec2 uv;
in vec2 drift;
in vec4 col;
out vec4 frag;
float hash(vec2 p) { return fract(sin(dot(p, vec2(12.99, 78.23))) * 43758.5); }
float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = p - i;
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + 1.0), f.x), f.y);
}
void main() {
    float n = noise(drift) * 0.65 + noise(drift * 2.3 + 17.0) * 0.35;
    float x = uv.x + (noise(drift * 1.4 + 41.0) - 0.5) * 0.7 * uv.y;
    float side = max(1.0 - x * x, 0.0);
    float body = mix(1.0, smoothstep(0.2, 0.8, n) * 1.8, smoothstep(0.0, 0.6, uv.y));
    float along = smoothstep(0.0, 0.05, uv.y) * pow(max(1.0 - uv.y, 0.0), 1.2);
    frag = vec4(col.rgb * (0.94 + 0.12 * n), clamp(col.a * side * sqrt(side) * body * along, 0.0, 1.0));
}
"#;

/// The part of the houses that smoke at most, on a winter evening in the years of coal.
const MOST: f32 = 0.5;
/// How high a plume gets in the wind of noon and how far that takes its end. In calm air it stands higher.
const HIGH: f32 = 210.0;
const LEAN: f32 = 115.0;
/// How much higher and further than that a plume gets at most.
const ROOM: f32 = 1.35;
/// How thick it is near the chimney.
const THICK: f32 = 0.95;
/// From how far plumes begin to fade, and how far they are gone.
const FAR: [f32; 2] = [5500.0, 8500.0];
/// The pieces of a plume, and how many plumes one call draws (5000 indices at most).
const PIECES: usize = 10;
const AT_ONCE: usize = 80;

/// The mouth of the chimney that smokes, if its house is one of those that do.
struct Mouth {
    at: Vec3,
    /// 0 to 1: the houses with the lowest smoke first.
    rank: f32,
    seed: f32,
}

struct Town {
    middle: Vec3,
    reach: f32,
    mouths: Vec<Mouth>,
}

#[derive(Default)]
pub struct Smoke {
    paint: Option<Option<Paint>>,
    /// The buildings it is for.
    of: Option<u64>,
    towns: Vec<Town>,
    /// The chimneys of each model, which is kept so that no other one takes its place.
    models: HashMap<*const Solid, (Rc<Solid>, Vec<Vec3>)>,
    /// The part of the houses that smoke, which follows the calendar and the sun by and by.
    share: Option<f32>,
    /// How far the smoke has risen, which goes faster in more wind, and the time that was at.
    risen: (f32, f32),
}

/// The part of the houses that smoke: as many as have their `stoves` lit at that hour, more in
/// winter, less by the years of central heating.
fn share(stoves: f32, month: u32, year: i32) -> f32 {
    let winter = 0.5 + 0.5 * (month.saturating_sub(1) as f32 * std::f32::consts::TAU / 12.0).cos();
    MOST * crate::period::smoke(year) * stoves * (0.75 + 0.25 * winter)
}

/// A number from 0 to 1 that stays with a place.
fn chance(at: Vec3, which: u32) -> f32 {
    let n = [at.x, at.y]
        .iter()
        .fold(which.wrapping_mul(0x9e37_79b9), |h, v| (h ^ (v.round() as i32 as u32)).wrapping_mul(0x85eb_ca6b).rotate_left(13));
    let n = (n ^ (n >> 16)).wrapping_mul(0xc2b2_ae35);
    (n >> 8) as f32 / (1u32 << 24) as f32
}

/// The mouths of the chimneys of a model: the tops of small stacks of corners, high up, with
/// nothing above them. A spire ends in a point, and a tower has its tip above. The roofs of dormer
/// windows are lower down, and what is thin and has four sides is a mast.
fn chimneys(points: &[Vec3]) -> Vec<Vec3> {
    let around = |(low, high): (Vec3, Vec3), p: &Vec3| (low.min(*p), high.max(*p));
    let nothing = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    let (low, high) = points.iter().fold(nothing, around);
    let wide = (high - low).truncate().max_element();
    let tall = high.z - low.z;
    // the corners of the upper part, the highest first
    let mut left: Vec<Vec3> = points.iter().copied().filter(|p| p.z > low.z + 0.85 * tall).collect();
    left.sort_by(|a, b| a.z.total_cmp(&b.z));
    let mut found = Vec::new();
    while let Some(top) = left.pop() {
        // those of the same height that are close by, one next to the other
        let mut one = vec![top];
        let mut k = 0;
        while k < one.len() {
            let from = one[k];
            left.retain(|p| {
                let near = (top.z - p.z) < 0.006 * tall && (p.truncate() - from.truncate()).abs().max_element() < 0.12 * wide;
                if near {
                    one.push(*p);
                }
                !near
            });
            k += 1;
        }
        let (a, b) = one.iter().fold(nothing, around);
        let size = (b - a).truncate();
        let mut corners: Vec<_> = one.iter().map(|p| (p.x.round() as i32, p.y.round() as i32)).collect();
        corners.sort_unstable();
        corners.dedup();
        let above = |p: &Vec3| p.z > top.z + 0.006 * tall && p.x > a.x - 1.0 && p.y > a.y - 1.0 && p.x < b.x + 1.0 && p.y < b.y + 1.0;
        let thin = if corners.len() < 7 { 0.04 } else { 0.018 };
        if corners.len() >= 4 && size.min_element() > thin * wide && size.max_element() < 0.2 * wide && !points.iter().any(above) {
            found.push(((a + b) * 0.5).truncate().extend(top.z));
        }
    }
    found
}

impl Smoke {
    fn find(&mut self, houses: &[Vec<(Rc<Solid>, Mat4)>], monuments: &[Vec<usize>]) {
        self.towns.clear();
        for (all, monuments) in houses.iter().zip(monuments) {
            let mut mouths = Vec::new();
            for (k, (solid, root)) in all.iter().enumerate() {
                if monuments.contains(&k) {
                    continue;
                }
                let (_, own) = self.models.entry(Rc::as_ptr(solid)).or_insert_with(|| (solid.clone(), chimneys(solid.points())));
                if own.is_empty() {
                    continue;
                }
                let stands = root.w_axis.truncate();
                let one = own[(chance(stands, 1) * own.len() as f32) as usize % own.len()];
                mouths.push(Mouth { at: root.transform_point3(one), rank: chance(stands, 2), seed: chance(stands, 3) });
            }
            if mouths.is_empty() {
                continue;
            }
            let (low, high) = mouths.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), m| (l.min(m.at), h.max(m.at)));
            let middle = (low + high) * 0.5;
            self.towns.push(Town { middle, reach: high.distance(middle) + (HIGH + LEAN) * ROOM, mouths });
        }
    }

    /// Draw the plumes, behind whatever stands before them. `of` stands for the buildings, `time`: how long the wind has blown.
    /// `air`: how strong that is and how many stoves burn. `now`: how much of the night it is, the month and the year.
    pub fn draw(
        &mut self,
        of: u64,
        houses: &[Vec<(Rc<Solid>, Mat4)>],
        monuments: &[Vec<usize>],
        camera: &Camera3D,
        time: f32,
        air: [f32; 2],
        now: (f32, u32, i32),
    ) {
        if self.of.replace(of) != Some(of) {
            self.find(houses, monuments);
        }
        let wanted = share(air[1], now.1, now.2);
        let share = self.share.map_or(wanted, |s| s + (wanted - s) * (get_frame_time() * 0.2).min(1.0));
        self.share = Some(share);
        let went = (time - self.risen.1).clamp(0.0, 1.0);
        self.risen = (self.risen.0 + went * (0.28 + 0.2 * air[0]), time);
        let color = smr_game::light::at_night([0.76, 0.76, 0.78], now.0);
        let wind = Wind { way: way(time), strong: air[0], time, risen: self.risen.0, color };
        let paint = self.paint.get_or_insert_with(|| paint().map_err(|e| eprintln!("smoke: {e:#}")).ok());
        let Some(paint) = paint else { return };
        let frustum = Frustum::new(camera.matrix());
        let eye = camera.position;
        let mut seen = self
            .towns
            .iter()
            .filter(|t| eye.distance(t.middle) < FAR[1] + t.reach && frustum.sees_sphere(t.middle, t.reach))
            .flat_map(|t| &t.mouths)
            .filter(|m| m.rank < share && eye.distance(m.at) < FAR[1] && frustum.sees_sphere(m.at, (HIGH + LEAN) * ROOM))
            .peekable();
        if seen.peek().is_none() {
            return;
        }
        // (miniquad tests no depth for a pipeline that writes none)
        unsafe {
            get_internal_gl().flush();
            macroquad::miniquad::gl::glDepthMask(0);
        }
        gl_use_material(paint);
        let mut mesh = Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None };
        while seen.peek().is_some() {
            mesh.vertices.clear();
            mesh.indices.clear();
            for m in seen.by_ref().take(AT_ONCE) {
                plume(&mut mesh, m, eye, &wind, ((share - m.rank) / 0.02).min(1.0) * (1.0 - 0.4 * now.0));
            }
            draw_mesh(&mesh);
        }
        gl_use_default_material();
        unsafe {
            get_internal_gl().flush();
            macroquad::miniquad::gl::glDepthMask(1);
        }
    }
}

fn paint() -> anyhow::Result<Paint> {
    Ok(Paint::new(
        VS,
        FS,
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write: true,
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            ..Default::default()
        },
    )?)
}

/// The wind over the towns.
struct Wind {
    way: Vec2,
    /// 0 to 1.
    strong: f32,
    time: f32,
    risen: f32,
    /// What colour the smoke in it has at this hour.
    color: [f32; 3],
}

/// Which way the wind blows: as the clouds drift, a little to one side or the other for some minutes.
pub fn way(time: f32) -> Vec2 {
    // (their picture has south below)
    let clouds = (smr_game::clouds::Clouds::drift(0.0) - smr_game::clouds::Clouds::drift(1.0)) * vec2(1.0, -1.0);
    let turned = 0.55 * (time * 0.013).sin() + 0.3 * (time * 0.031 + 1.0).sin();
    Vec2::from_angle(clouds.to_angle() + turned)
}

/// One plume: a band that rises from the mouth, turned to the eye. It sways slowly, leans with the
/// wind and widens.
fn plume(mesh: &mut Mesh, m: &Mouth, eye: Vec3, wind: &Wind, strength: f32) {
    let time = wind.time;
    let far = eye.distance(m.at);
    let near = 1.0 - ((far - FAR[0]) / (FAR[1] - FAR[0])).clamp(0.0, 1.0);
    // some are higher and fuller than others
    let size = 0.75 + 0.5 * m.seed;
    let turn = m.seed * std::f32::consts::TAU;
    let across = wind.way.perp();
    // calm air lets it stand, wind bends it over in slow gusts
    let gust = wind.strong * (1.0 + 0.12 * (time * 0.4 + m.at.x * 0.002).sin());
    let (high, far_out) = (HIGH * (1.25 - 0.3 * gust), LEAN * (0.12 + 1.0 * gust));
    let path = |s: f32| {
        let sway = (s * 5.0 - time * 0.55 + turn).sin() * 9.0 * s + (s * 11.0 - time * 0.9 + turn * 2.0).sin() * 3.0 * s;
        let lean = wind.way * (far_out * size * s.powf(1.6)) + across * sway;
        m.at + vec3(lean.x, lean.y, high * size * (s - 0.18 * s * s))
    };
    let first = mesh.vertices.len() as u16;
    for i in 0..=PIECES {
        let s = i as f32 / PIECES as f32;
        let at = path(s);
        let along = path(s + 0.05) - path((s - 0.05).max(0.0));
        let side = along.cross(eye - at).normalize_or_zero();
        // from far away it does not get thinner than the screen can show
        let wide = (3.4 + 30.0 * s * size).max(far * 0.0021);
        let [r, g, b] = wind.color;
        let color = Color::new(r, g, b, THICK * strength * near);
        for x in [-1.0f32, 1.0] {
            mesh.vertices.push(Vertex {
                position: at + side * (wide * x),
                uv: vec2(x, s),
                color: color.into(),
                normal: vec4(x * 0.9 + m.seed * 57.0, s * 5.0 - wind.risen + turn, 0.0, 0.0),
            });
        }
    }
    for i in 0..PIECES as u16 {
        let a = first + i * 2;
        mesh.indices.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The corners of a box.
    fn block(at: Vec3, half: Vec3) -> impl Iterator<Item = Vec3> {
        (0..8).map(move |k| at + half * (vec3((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32) * 2.0 - Vec3::ONE))
    }

    #[test]
    fn a_chimney_is_found_and_a_spire_is_not() {
        let mut house: Vec<Vec3> = block(vec3(0.0, 0.0, 40.0), vec3(50.0, 50.0, 40.0)).collect();
        house.extend([vec3(-50.0, 0.0, 120.0), vec3(50.0, 0.0, 120.0)]);
        house.extend(block(vec3(20.0, 15.0, 110.0), vec3(3.0, 5.0, 20.0)));
        assert_eq!(chimneys(&house), [vec3(20.0, 15.0, 130.0)]);
        // a turret with a point on it
        house.extend(block(vec3(-30.0, -30.0, 110.0), vec3(8.0, 8.0, 20.0)));
        house.push(vec3(-30.0, -30.0, 145.0));
        assert_eq!(chimneys(&house), [vec3(20.0, 15.0, 130.0)]);
        // the flat roof of a dormer window, and a mast
        house.extend(block(vec3(30.0, -30.0, 95.0), vec3(6.0, 6.0, 10.0)));
        house.extend(block(vec3(0.0, 30.0, 120.0), vec3(1.2, 1.2, 20.0)));
        assert_eq!(chimneys(&house), [vec3(20.0, 15.0, 130.0)]);
    }

    #[test]
    fn houses_smoke_most_on_winter_evenings() {
        assert!(share(1.0, 1, 1900) < MOST + 0.001 && share(1.0, 1, 1900) > share(0.5, 1, 1900));
        assert!(share(0.5, 7, 1900) < 0.6 * share(1.0, 1, 1900));
    }
}
