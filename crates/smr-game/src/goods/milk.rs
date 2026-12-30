//! The milk car, after one that is kept in a museum: two tanks of glass-lined steel under one
//! smooth white hood with sloping ends, on a flat car. It shows nothing of its load.
use super::{Frame, GEAR, IRON, PAINT, RAIL, baked, skin};
use crate::bake::shapes::{bar, block, drum, grab, plate, rods};
use crate::bake::stuff::{DUST, NOISE, RUST, ramp};
use crate::bake::{Built, Canvas, Wear, alike, cover, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

const HOOD: u8 = 10;
const SILL: u8 = 11;
const FLOOR: u8 = 12;
const BLACK: u8 = 13;

/// Where the hood begins, where the pipe runs around it, and its top.
const LOW: f32 = 15.0;
const PIPE: f32 = 32.6;
const TOP: f32 = 45.8;

struct Milk {
    f: Frame,
    /// Half the length of the hood at its foot.
    x: f32,
}

impl Milk {
    /// How far the end of the hood lies back at a height.
    fn back(&self, z: f32) -> f32 {
        let slope = (z - LOW) * 0.36;
        slope + 5.5 * ((z - PIPE - 3.0).max(0.0) / (TOP - PIPE - 3.0)).powi(2)
    }
}

/// Half a cut across the hood: half its width and its height, from the foot to the middle of the top.
const CUT: [[f32; 2]; 9] =
    [[16.9, LOW], [16.7, 24.0], [16.5, PIPE], [16.2, 36.4], [15.0, 40.0], [12.4, 43.0], [8.6, 44.9], [4.4, 45.6], [0.0, TOP]];

fn hood(m: &mut Mesh, c: &Milk) {
    // from the end inwards: how far, and how wide it is there. Its corners are round
    let steps = [[0.0, 0.0], [0.0, 0.82], [0.7, 0.93], [2.2, 0.985], [4.6, 1.0]];
    let ring = |s: f32, [far, wide]: [f32; 2]| -> Vec<Vec3> {
        let place = |&[y, z]: &[f32; 2], t: f32| {
            let z = if far < 2.0 { LOW + (z - LOW) * (0.965 + 0.0175 * far) } else { z };
            vec3(s * (c.x - c.back(z) - far), t * y * wide.max(0.05), z)
        };
        CUT.iter().map(|p| place(p, 1.0)).chain(CUT.iter().rev().skip(1).map(|p| place(p, -1.0))).collect()
    };
    let rings: Vec<Vec<Vec3>> = steps.iter().map(|&r| ring(-1.0, r)).chain(steps.iter().rev().map(|&r| ring(1.0, r))).collect();
    skin(m, &rings[1..rings.len() - 1], |_, _| mark(HOOD), mark(HOOD));
}

fn shell(c: &Milk) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let f = &c.f;
    f.under(m, 7.2);
    hood(m, c);
    let mid = (f.top + 10.4) * 0.5;
    for s in [-1.0, 1.0] {
        block(m, vec3(0.0, s * (f.wide - 0.35), mid), vec3(f.end * 2.0, 0.7, f.top - 10.4), mark(SILL));
        for z in [10.6, f.top] {
            bar(m, vec3(-f.end, s * (f.wide + 0.1), z), vec3(f.end, s * (f.wide + 0.1), z), Vec3::Z, [1.5, 0.45], mark(PAINT));
        }
        block(m, vec3(s * (f.end - 0.3), 0.0, mid), vec3(1.0, f.wide * 2.0, f.top - 10.4), mark(SILL));
        block(m, vec3(s * (f.end + 0.4), 0.0, 11.8), vec3(0.8, 6.4, 4.0), alike(PAINT));
        let n = ((f.end - 6.0) * 2.0 / 9.4).round() as i32;
        for k in 0..=n {
            let x = (f.end - 6.0) * (k as f32 / n as f32 * 2.0 - 1.0);
            block(m, vec3(x, s * (f.wide + 0.3), mid + 0.2), vec3(1.5, 0.9, 2.6), alike(PAINT));
        }
        // the pipe around the hood, on short feet
        let y = 17.5;
        let x = c.x - c.back(PIPE);
        let line = [
            vec3(-s * (x + 1.4), 0.0, PIPE),
            vec3(-s * (x + 1.4), -s * (y - 3.6), PIPE),
            vec3(-s * (x - 2.6), -s * y, PIPE),
            vec3(s * (x - 2.6), -s * y, PIPE),
            vec3(s * (x + 1.4), -s * (y - 3.6), PIPE),
            vec3(s * (x + 1.4), 0.0, PIPE),
        ];
        rods(m, &line, 0.34, mark(BLACK));
        let feet = (x / 11.0).round() as i32;
        for k in -feet..=feet {
            let x = (x - 5.0) * k as f32 / feet as f32;
            block(m, vec3(x, s * 17.0, PIPE), vec3(0.8, 1.4, 1.2), alike(BLACK));
        }
        // a fin down the middle of the end, deepest where the pipe goes through it
        let edge = |z: f32, out: f32| vec3(s * (c.x - c.back(z) + out), -0.45, z);
        let fin = [edge(LOW, -1.0), edge(LOW, 0.7), edge(PIPE - 3.0, 2.6), edge(PIPE + 2.0, 2.4), edge(42.0, 0.6), edge(42.0, -1.0)];
        plate(m, &fin, Vec3::Y * 0.9, mark(HOOD), mark(BLACK));
        // and a ladder of grab irons beside it
        for k in 0..5 {
            let z = 18.0 + 5.4 * k as f32;
            let x = c.x - c.back(z) + 0.1;
            grab(m, vec3(s * x, s * 9.4, z), Vec3::Y, Vec3::X * s, [4.4, 1.1], 0.2, mark(BLACK));
        }
        // hinges, the bolt and the handle of the doors in the middle
        for x in [-5.9, 5.9] {
            for z in [18.4, 29.0] {
                block(m, vec3(x, s * 16.95, z), vec3(2.6, 0.5, 0.8), alike(BLACK));
            }
        }
        rods(m, &[vec3(0.7, s * 17.3, 17.0), vec3(0.7, s * 17.2, 30.4)], 0.24, alike(BLACK));
        block(m, vec3(0.2, s * 17.2, 22.6), vec3(3.0, 0.6, 0.7), alike(BLACK));
    }
    block(m, vec3(0.0, 0.0, f.top - 0.3), vec3(f.end * 2.0 - 0.6, f.wide * 2.0 - 0.6, 0.6), mark(FLOOR));
    // valves behind small lids on the top
    for x in [-c.x * 0.42, c.x * 0.42] {
        drum(m, vec3(x, 0.0, TOP - 1.0), vec3(x, 0.0, TOP + 1.0), 2.4, 14, alike(HOOD));
        drum(m, vec3(x, 0.0, TOP + 0.9), vec3(x, 0.0, TOP + 1.4), 2.8, 14, alike(HOOD));
    }
    f.corners(m, 10.4, PAINT);
    f.staff(m, 12.6, 9.0);
    mesh
}

pub fn build(length: f32) -> Built {
    let f = Frame::new(length, 18.4, 17.8, 14.8);
    let c = Milk { x: f.end - 2.6, f };
    let fine = |part: u8| match part {
        IRON | GEAR => 0.45,
        RAIL | BLACK => 0.6,
        FLOOR => 0.5,
        _ => 1.0,
    };
    baked(vec![shell(&c)], &c.f, &fine, |p| paint(p, &c))
}

const WHITE: Rgb = [226, 224, 214];
const INK: Rgb = [34, 40, 50];

fn paint(p: &mut Canvas, c: &Milk) {
    let own = Wear::default();
    match p.part() {
        HOOD => p.wear = Wear { grime: 0.45, dust: 0.3, reach: 26.0, soot: 0.12, rain: 0.35, edges: 0.0, rust: 0.12, ..own },
        SILL => p.wear = Wear { grime: 0.55, dust: 0.35, soot: 0.0, rain: 0.3, edges: 0.6, rust: 0.4, ..own },
        _ => {}
    }
    p.all(&[SILL], |d, s| d.paint(s));
    p.all(&[FLOOR], |d, s| d.roof(s, [96, 104, 108]));
    p.all(&[BLACK], |d, s| d.painted(s, [40, 42, 46]));
    p.all(&[HOOD], |d, s| {
        d.painted(s, WHITE);
        d.mirror *= 0.75;
        // smoke lies on the top, dust runs down from it
        let up = ramp(s.at.z, 39.0, TOP);
        d.mix(DUST, 0.16 * up * NOISE.rough(s.at.x * 0.12, s.at.y * 0.2));
    });
    let w = p.lay(&[HOOD]);
    let side = |k: f32| c.x - c.back(k);
    // sheets of the hood
    let n = (c.x * 2.0 / 17.0).round();
    for k in 1..n as i32 {
        let x = side(LOW) * (k as f32 / n * 2.0 - 1.0);
        p.all(&[HOOD], |d, s| {
            let line = ramp((s.at.x - x).abs(), 0.16, 0.05) * ramp(s.at.z, PIPE - 0.2, PIPE + 0.2);
            d.light(1.0 - 0.3 * line);
            d.high -= 0.1 * line;
        });
    }
    if !p.outside() {
        return;
    }
    let door = 5.4;
    for x in [-door, 0.0, door] {
        p.joint(&w, [x, LOW + 1.2], [x, PIPE - 1.6], 0.16);
    }
    p.joint(&w, [-door, PIPE - 1.6], [door, PIPE - 1.6], 0.16);
    for x in [-door, door] {
        p.runs(&w, [[x - 0.9, x + 0.9], [LOW + 1.0, LOW + 11.0]], RUST, 0.4, x + 40.0);
    }
    p.rivets(&w, [-side(LOW) + 1.0, LOW + 0.8], [side(LOW) - 1.0, LOW + 0.8], 2.2, 0.18);
    // big letters, with a shade of the main colour below
    let mid = (side(PIPE) + door) * 0.5 - 0.5;
    p.write(&w, [-mid - 9.4, 23.4], 6.0, 0.82, "MILK", INK);
    let line = [[-mid - 9.6, -mid + 9.4], [21.4, 22.0]];
    p.over(&w, line, |d, _, a, b| d.mix_paint(cover(line, a, b, 0.1)));
    p.write(&w, [mid - 11.0, 25.6], 3.0, 0.86, "TANK CAR", INK);
    p.write(&w, [mid - 11.0, 22.4], 1.4, 0.9, "GLASS LINED", INK);
    p.write(&w, [mid - 11.0, 17.6], 1.2, 0.9, "CAP 6000 GAL", INK);
    p.write(&w, [-mid - 9.4, 17.4], 1.8, 0.95, "1163", INK);
}
