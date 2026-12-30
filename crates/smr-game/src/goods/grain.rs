//! The two cars for grain. Until 1950 a steel wagon with a gable roof, after one from Australia;
//! then a hopper with round sides and one long hatch, after those of Canada. The hatches stand
//! open, so that one sees the grain, which rises and sinks in them.
use super::{Frame, GEAR, IRON, LETTERS, PAINT, RAIL, baked, skin};
use crate::bake::shapes::{bar, block, grab, ladder, plate, rods, wheel};
use crate::bake::stuff::{DUST, NOISE, ramp};
use crate::bake::{Built, Canvas, Wear, alike, cover, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

const SIDE: u8 = 10;
const RIB: u8 = 11;
const ROOF: u8 = 12;
const LID: u8 = 13;
const INNER: u8 = 14;
const WALK: u8 = 15;
const WHEAT: u8 = 20;

struct Car {
    f: Frame,
    /// Half the length of the box, or of the long hatch.
    x: f32,
    hatch: f32,
    /// Half the width of the hatch, its height, and how high the grain lies in the middle.
    wide: f32,
    rim: f32,
    heap: f32,
    /// The upper edge of the sides, and a floor in the dark under the hatch.
    eave: f32,
    old: bool,
}

/// A heap in the hatch from end to end, in hills as it ran in.
fn load(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let n = (c.hatch * 2.0 / 6.4).round() as usize;
    const ACROSS: usize = 6;
    let at = |i: usize, j: usize| {
        let (t, u) = (i as f32 / n as f32 * 2.0 - 1.0, j as f32 / ACROSS as f32 * 2.0 - 1.0);
        let x = t * (c.hatch - 0.2);
        let hill = 0.5 + 0.5 * (x * 0.42).cos();
        let edge = (1.0 - u.abs().powf(1.8)) * ramp(t.abs(), 1.0, 0.9);
        vec3(x, u * (c.wide - 0.1), c.rim - 1.4 + (c.heap - c.rim + 1.4) * edge * (0.62 + 0.38 * hill) + 0.5 * NOISE.at(x * 0.7, u * 3.0))
    };
    let slope = |i: usize, j: usize| {
        let near = |a: usize, b: usize| at(a.min(n), b.min(ACROSS));
        let (dx, dy) = (near(i + 1, j) - near(i.saturating_sub(1), j), near(i, j + 1) - near(i, j.saturating_sub(1)));
        dx.cross(dy).normalize()
    };
    for i in 0..n {
        for j in 0..ACROSS {
            let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let from = mesh.normals.len();
            mesh.face(&q.map(|(i, j)| at(i, j)), Vec3::Z, |_| mark(WHEAT));
            for (to, (i, j)) in mesh.normals[from..].iter_mut().zip(q) {
                *to = slope(i, j).to_array();
            }
        }
    }
    mesh
}

pub fn build(length: f32, old: bool) -> Built {
    let c = if old {
        let f = Frame::new(length, 18.4, 17.2, 13.4);
        let x = f.end - 0.6;
        Car { x, hatch: x - 5.0, wide: 8.6, rim: 43.2, heap: 46.6, eave: 38.4, old, f }
    } else {
        let f = Frame::new(length, 18.4, 17.4, 13.0);
        let x = f.end - 3.4;
        Car { x, hatch: x - 5.4, wide: 6.2, rim: 46.8, heap: 49.6, eave: 43.0, old, f }
    };
    let fine = |part: u8| match part {
        IRON | GEAR => 0.45,
        RAIL => 0.55,
        INNER => 0.3,
        ROOF | LID => 0.8,
        _ => 1.0,
    };
    let shell = if old { wagon(&c) } else { hopper(&c) };
    baked(vec![shell, load(&c)], &c.f, &fine, |p| paint(p, &c))
}

/// Lids along both sides of the hatch, laid back on the roof: each a tray with a rim, on hinges.
fn lids(m: &mut Mesh, c: &Car, long: f32, slope: impl Fn(f32) -> f32) {
    let n = (c.hatch * 2.0 / long).round();
    let step = c.hatch * 2.0 / n;
    for k in 0..n as i32 {
        let x = -c.hatch + step * (k as f32 + 0.5);
        for s in [-1.0, 1.0] {
            let (y0, y1) = (c.wide + 0.9, c.wide * 2.0 - 0.2);
            let at = |y: f32, up: f32| vec3(x - step * 0.5 + 0.35, s * y, slope(y) + up);
            let tray = [at(y0, 0.5), at(y1, 0.5), at(y1, 1.2), at(y0, 1.2)];
            plate(m, &tray, Vec3::X * (step - 0.7), alike(LID), alike(LID));
            for t in [-0.3, 0.3] {
                let hinge = vec3(x + step * t, s * (c.wide + 0.5), c.rim + 0.2);
                block(m, hinge, vec3(1.2, 1.4, 0.9), alike(RAIL));
            }
        }
    }
}

/// The coaming around the hatch, and the dark under it.
fn hatch(m: &mut Mesh, c: &Car, foot: f32) {
    let mid = (c.rim + foot) * 0.5;
    for s in [-1.0, 1.0] {
        block(m, vec3(0.0, s * (c.wide + 0.2), mid), vec3(c.hatch * 2.0 + 0.8, 0.5, c.rim - foot), mark(ROOF));
        block(m, vec3(s * (c.hatch + 0.2), 0.0, mid), vec3(0.5, c.wide * 2.0 + 0.8, c.rim - foot), mark(ROOF));
    }
    block(m, vec3(0.0, 0.0, foot - 2.6), vec3(c.hatch * 2.0, c.wide * 2.0, 0.6), mark(INNER));
    let n = (c.hatch / 9.0).round() as i32;
    for k in 1 - n..n {
        let x = c.hatch * k as f32 / n as f32;
        bar(m, vec3(x, -c.wide, foot + 0.4), vec3(x, c.wide, foot + 0.4), Vec3::Z, [0.7, 0.9], alike(INNER));
    }
}

fn wagon(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let (f, x) = (&c.f, c.x);
    f.under(m, 7.4);
    let low = 11.0;
    let (y, high, mid) = (f.wide, c.eave - low, (c.eave + low) * 0.5);
    let fall = (c.rim - 1.2 - c.eave) / (y - c.wide);
    let slope = |v: f32| c.eave + (y - v.abs()) * fall;
    block(m, vec3(0.0, 0.0, low + 1.0), vec3(x * 2.0 - 1.0, y * 2.0 - 1.0, 1.6), mark(IRON));
    let n = (x * 2.0 / 8.8).round() as i32;
    for s in [-1.0, 1.0] {
        block(m, vec3(0.0, s * (y - 0.3), mid), vec3(x * 2.0, 0.6, high), mark(SIDE));
        bar(m, vec3(-x, s * (y + 0.2), low + 0.2), vec3(x, s * (y + 0.2), low + 0.2), Vec3::Z, [1.4, 0.5], mark(PAINT));
        bar(m, vec3(-x - 0.3, s * (y + 0.2), c.eave), vec3(x + 0.3, s * (y + 0.2), c.eave), Vec3::Z, [1.5, 0.8], mark(PAINT));
        for k in 1..n {
            let x = x * (k as f32 / n as f32 * 2.0 - 1.0);
            block(m, vec3(x, s * (y + 0.6), mid - 0.4), vec3(0.6, 1.3, high - 1.4), alike(RIB));
            block(m, vec3(x, s * (y + 0.1), mid - 0.4), vec3(2.6, 0.4, high - 1.4), alike(RIB));
        }
        // half of the roof
        let at = |y: f32, by: f32| vec3(-x - 0.3, s * y, slope(y) + by);
        plate(
            m,
            &[at(c.wide, -0.6), at(y + 0.4, -0.6), at(y + 0.4, 0.0), at(c.wide, 0.0)],
            Vec3::X * (x * 2.0 + 0.6),
            mark(ROOF),
            mark(ROOF),
        );
        // the ends lean out, stiffened by two deep brackets
        let gable = |v: f32| vec3(s * (x - 0.6), v, slope(v) - 0.2);
        let end = [
            vec3(s * (x - 0.6), -y + 0.2, low),
            vec3(s * (x - 0.6), y - 0.2, low),
            gable(y - 0.2),
            gable(c.wide),
            gable(-c.wide),
            gable(0.2 - y),
        ];
        plate(m, &end, Vec3::X * s * 0.6, mark(SIDE), mark(SIDE));
        for v in [-6.6, 6.6] {
            let at = |out: f32, z: f32| vec3(s * (x + out), v - 0.4, z);
            plate(m, &[at(-0.2, low), at(2.8, low), at(1.6, low + 9.0), at(-0.2, c.eave)], Vec3::Y * 0.8, alike(RIB), alike(RIB));
        }
        block(m, vec3(s * (c.hatch + 2.4), 0.0, slope(c.wide) - 0.5), vec3(x * 2.0 - c.hatch * 2.0, c.wide * 2.0, 0.6), mark(ROOF));
        ladder(m, vec3(-s * (x - 13.0), s * y, low + 1.0), Vec3::Y * s, [4.4, high - 1.0], 6, mark(RAIL));
        for z in [18.0, 23.0] {
            grab(m, vec3(s * (x - 3.6), s * y, z), Vec3::X, Vec3::Y * s, [4.0, 1.0], 0.2, alike(RAIL));
        }
        // the gates in the floor
        for x in [-0.36, 0.0, 0.36].map(|k| k * f.pin * 2.0 * 0.62) {
            chute(m, vec3(x, 0.0, 10.4), [8.4, 11.0], 5.6, RIB);
        }
    }
    hatch(m, c, slope(c.wide) - 0.4);
    lids(m, c, 9.4, slope);
    f.corners(m, low, PAINT);
    f.staff(m, 11.4, 12.0);
    mesh
}

/// A funnel under the floor with a gate below: `wide` along and across at its top.
fn chute(m: &mut Mesh, top: Vec3, wide: [f32; 2], low: f32, part: u8) {
    let ring = |k: f32, z: f32| -> Vec<Vec3> {
        let corner = |(a, b): (f32, f32)| vec3(top.x + a * wide[0] * 0.5 * k, top.y + b * wide[1] * 0.5 * k, z);
        // (upwards seen from below)
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].map(corner).to_vec()
    };
    skin(m, &[ring(0.52, low), ring(1.0, top.z)], |_, _| alike(part), alike(part));
    block(m, vec3(top.x, top.y, low + 0.2), vec3(wide[0] * 0.7, wide[1] * 0.72, 0.8), alike(IRON));
    bar(m, vec3(top.x, -wide[1] * 0.6, low + 0.3), vec3(top.x, wide[1] * 0.6, low + 0.3), Vec3::Z, [0.7, 0.7], alike(RAIL));
}

/// Half a cut across the new hopper: half its width and its height, from below to the hatch.
const ROUND: [[f32; 2]; 9] =
    [[14.6, 13.0], [16.3, 17.0], [17.4, 23.0], [17.8, 29.0], [17.4, 35.0], [16.2, 40.0], [14.6, 43.0], [11.0, 45.0], [6.4, 45.8]];

fn hopper(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let (f, x) = (&c.f, c.x);
    f.under(m, 9.0);
    // the ends slope in towards the bogies below a line
    let back = |z: f32| ((36.0 - z).max(0.0) * 0.62).min(12.4);
    let ring = |s: f32| -> Vec<Vec3> {
        let place = |&[y, z]: &[f32; 2], t: f32| vec3(s * (x - 1.6 - back(z)), t * y, z);
        ROUND.iter().map(|p| place(p, 1.0)).chain(ROUND.iter().rev().map(|p| place(p, -1.0))).collect()
    };
    skin(m, &[ring(-1.0), ring(1.0)], |_, k| if (7..=9).contains(&k) { mark(ROOF) } else { mark(SIDE) }, mark(SIDE));
    let slope = |y: f32| 45.9 - ((y.abs() - 6.4).max(0.0) / 8.2).powf(1.6) * 2.9;
    let pin = f.pin - 9.0;
    for s in [-1.0, 1.0] {
        // the lower beam with yellow marks, and the platforms at the ends
        block(m, vec3(0.0, s * (f.wide - 0.6), 12.4), vec3(f.end * 2.0, 0.8, 3.2), mark(RIB));
        block(m, vec3(s * (f.end - 0.2), 0.0, 12.4), vec3(0.8, f.wide * 2.0 - 0.4, 3.2), mark(RIB));
        block(m, vec3(s * (f.end - 7.0), 0.0, 13.9), vec3(14.0, f.wide * 2.0 - 1.4, 0.4), mark(WALK));
        for t in [-1.0, 1.0] {
            // the cage: posts, a beam over them, a stay
            let (a, b) = (s * (f.end - 0.7), t * (f.wide - 1.0));
            bar(m, vec3(a, b, 13.8), vec3(a, t * 13.4, 44.4), Vec3::X, [1.2, 1.0], alike(PAINT));
            bar(m, vec3(a, b, 14.6), vec3(s * (x - 12.0), t * 14.6, 15.2), Vec3::Z, [0.9, 1.2], alike(PAINT));
            bar(m, vec3(a, b, 29.0), vec3(s * (x - 6.4), t * 16.8, 29.0), Vec3::Z, [0.7, 0.9], alike(PAINT));
            bar(m, vec3(a, t * 13.4, 44.2), vec3(s * (x - 3.0), t * 13.4, 44.2), Vec3::Z, [0.7, 0.9], alike(PAINT));
        }
        bar(m, vec3(s * (f.end - 0.7), -13.4, 44.2), vec3(s * (f.end - 0.7), 13.4, 44.2), Vec3::Z, [0.8, 1.0], mark(PAINT));
        // the walk of gratings on both sides of the lids
        for t in [-1.0, 1.0] {
            block(m, vec3(0.0, t * 14.7, 45.4), vec3(f.end * 2.0 - 1.0, 3.2, 0.4), mark(WALK));
        }
        block(m, vec3(s * (f.end - 2.6), 0.0, 45.4), vec3(4.4, 26.6, 0.4), mark(WALK));
        ladder(m, vec3(-s * (f.end - 3.4), s * (f.wide - 0.6), 14.0), Vec3::Y * s, [4.0, 31.0], 8, mark(PAINT));
        for x in [-0.66, 0.0, 0.66] {
            chute(m, vec3(x * pin, 0.0, 13.6), [pin * 0.62, 24.0], 5.8, SIDE);
        }
    }
    hatch(m, c, 45.2);
    lids(m, c, 13.0, |y| slope(y) + 0.1);
    f.corners(m, 10.8, PAINT);
    let brake = |x: f32, z: f32| vec3(f.end + x, 7.6, z);
    block(m, brake(0.6, 25.0), vec3(1.4, 2.8, 3.4), mark(GEAR));
    wheel(m, brake(1.7, 25.2), Vec3::X, 3.2, mark(RAIL));
    rods(m, &[brake(0.5, 23.0), brake(0.5, 12.0)], 0.28, mark(RAIL));
    bar(m, brake(-0.4, 13.0), brake(-0.4, 44.0), Vec3::X, [0.9, 0.9], mark(PAINT));
    mesh
}

const YELLOW: Rgb = [226, 178, 48];

fn paint(p: &mut Canvas, c: &Car) {
    let f = &c.f;
    let own = Wear::default();
    match p.part() {
        SIDE | RIB => p.wear = Wear { grime: 0.55, dust: 0.35, soot: 0.0, rain: 0.4, edges: 0.4, rust: 0.35, ..own },
        ROOF | LID => p.wear = Wear { grime: 0.5, dust: 0.0, soot: 0.3, rain: 0.0, edges: 0.4, rust: 0.4, ..own },
        WHEAT => p.wear = Wear { grime: 0.0, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, shade: 0.5, ..own },
        _ => {}
    }
    p.all(&[SIDE, RIB, ROOF, LID], |d, s| d.paint(s));
    // grain that was spilt lies on the roof
    p.all(&[ROOF, LID, WALK], |d, s| {
        if s.n.z > 0.5 {
            let much = ramp(NOISE.rough(s.at.x * 0.5, s.at.y * 0.6), 0.5, 0.7) * ramp(s.at.y.abs(), c.wide + 7.0, c.wide);
            d.mix([200, 158, 86], 0.45 * much);
            d.mix(DUST, 0.12);
        }
    });
    p.all(&[INNER], |d, s| {
        d.painted(s, [62, 58, 54]);
        d.dull(0.8);
        d.mix([170, 134, 66], 0.4 * ramp(NOISE.rough(s.at.x * 0.4, s.at.y * 0.4), 0.5, 0.7));
    });
    p.all(&[WALK], |d, s| {
        d.painted(s, [110, 112, 110]);
        let hole = ((s.at.x * 1.1).fract().abs() - 0.5).abs().max(((s.at.y * 1.1).fract().abs() - 0.5).abs());
        d.light(1.0 - 0.6 * ramp(hole, 0.36, 0.3));
        d.mirror = 8.0;
    });
    p.all(&[WHEAT], |d, s| {
        let [a, b] = [s.at.x, s.at.y];
        d.painted(s, [214, 168, 88]);
        d.shine = 24.0;
        d.mirror = 0.0;
        let grain = NOISE.at(a * 4.2, b * 4.2) * 0.6 + NOISE.at(a * 7.7 + 9.0, b * 7.7) * 0.4;
        d.light(0.7 + 0.48 * grain);
        d.light(0.9 + 0.2 * NOISE.rough(a * 0.22, b * 0.3));
        d.high = 0.3 * grain;
    });
    let w = p.lay(&[SIDE]);
    if c.old {
        let low = 11.0;
        let n = (c.x * 2.0 / 8.8).round() as i32;
        let post = |k: i32| c.x * (k as f32 / n as f32 * 2.0 - 1.0);
        for z in [low + 1.3, low + 4.6, c.eave - 1.2] {
            p.rivets(&w, [-c.x + 0.8, z], [c.x - 0.8, z], 1.7, 0.2);
        }
        p.joint(&w, [-c.x, low + 5.4], [c.x, low + 5.4], 0.12);
        for x in [-c.x + 1.1, c.x - 1.1] {
            p.rivets(&w, [x, low + 2.0], [x, c.eave - 1.6], 2.0, 0.24);
        }
        if p.outside() {
            p.write(&w, [post(2) + 1.8, 27.6], 2.3, 0.6, "2618", LETTERS);
            p.write(&w, [post(5) + 1.8, 28.0], 2.2, 0.6, "BULK", LETTERS);
            p.write(&w, [post(5) + 1.8, 24.8], 2.2, 0.48, "GRAIN", LETTERS);
            p.write(&w, [post(2) + 1.8, 20.0], 1.0, 0.7, "CAPY 40T", LETTERS);
            p.write(&w, [post(2) + 1.8, 18.2], 1.0, 0.7, "TARE 17T", LETTERS);
        }
        return;
    }
    let n = (c.x * 2.0 / 16.0).round() as i32;
    for k in 1..n {
        let x = c.x * (k as f32 / n as f32 * 2.0 - 1.0);
        p.all(&[SIDE], |d, s| {
            let line = ramp((s.at.x - x).abs(), 0.2, 0.06);
            d.light(1.0 - 0.28 * line);
            d.high += 0.12 * ramp((s.at.x - x).abs(), 0.7, 0.55);
        });
    }
    if p.outside() {
        // a yellow band that rises to one end, and the letters over it
        let area = [[-c.x, c.x], [14.0, 34.0]];
        p.over(&w, area, |d, s, a, _| {
            let t = (a + c.x) / (c.x * 2.0);
            let mid = 20.0 + 7.0 * t * t;
            d.mix(YELLOW, ramp((s.at.z - mid).abs(), 1.5 - 0.5 * t, 1.35 - 0.5 * t));
        });
        p.write(&w, [-20.0, 31.4], 5.6, 1.0, "GRAIN", LETTERS);
        p.write(&w, [-c.x + 9.0, 37.4], 2.0, 0.9, "39452", LETTERS);
        for (k, text) in ["CAPY 200000", "LT WT 61200", "CU FT 4550"].iter().enumerate() {
            p.write(&w, [c.x - 24.0, 38.6 - k as f32 * 1.7], 1.1, 0.85, text, LETTERS);
        }
    }
    let r = p.lay(&[RIB]);
    if p.outside() {
        for k in -3..=3 {
            let x = k as f32 * f.end / 3.6;
            let mark = [[x - 2.0, x + 2.0], [11.8, 13.0]];
            p.over(&r, mark, |d, _, a, b| d.mix(YELLOW, cover(mark, a, b, 0.1)));
        }
    }
}
