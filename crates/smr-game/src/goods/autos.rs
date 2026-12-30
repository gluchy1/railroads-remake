//! The carrier for motor cars, after the racks of the 1970s: a flat car with a second
//! floor on posts, open all around. On both floors small saloons of the fifties, of no make.
use super::{DECK, Frame, GEAR, IRON, LETTERS, PAINT, RAIL, baked, skin, stub};
use crate::bake::shapes::{bar, block, ladder, plate, rods};
use crate::bake::stuff::{NOISE, ramp};
use crate::bake::{Built, Canvas, Dab, Spot, Wear, alike, cover, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

const SILL: u8 = 10;
const POST: u8 = 11;
const TREAD: u8 = 12;
/// The body of the first motor car, that of the others follows.
const BODY: u8 = 20;
/// The same for their upper parts with the windows.
const CABIN: u8 = 30;
const TYRE: u8 = 40;
const CHROME: u8 = 41;
const LAMP: u8 = 42;

/// Their enamel: ivory, a deep red, sky blue, green, grey, and dark blue.
const ENAMEL: [Rgb; 6] = [[222, 208, 170], [148, 18, 22], [70, 134, 172], [26, 88, 62], [168, 172, 172], [34, 50, 96]];

struct Auto {
    /// The middle of its foot, and the way it looks along the car.
    at: Vec3,
    way: f32,
    colour: Rgb,
}

struct Rack {
    f: Frame,
    low: f32,
    /// The top of the upper floor.
    upper: f32,
    autos: Vec<Auto>,
}

/// Half the length of a motor car.
const HALF: f32 = 22.0;

impl Rack {
    fn new(length: f32) -> Self {
        let f = Frame::new(length, 18.4, 17.2, 14.0);
        let upper = 34.4;
        let step = (f.end + 1.0 - HALF).min(HALF + 4.0);
        let autos = (0..4).map(|k| Auto {
            at: vec3(if k % 2 == 0 { -step } else { step } + [0.4, -0.5, -0.8, 0.6][k], 0.0, if k < 2 { f.top + 0.2 } else { upper }),
            way: if k == 1 { -1.0 } else { 1.0 },
            colour: ENAMEL[[2, 3, 1, 0][k]],
        });
        Self { autos: autos.collect(), low: 10.2, upper, f }
    }

    fn posts(&self) -> Vec<f32> {
        let n = if self.f.half > 57.0 { 6 } else { 5 };
        let span = self.f.end - 3.0;
        (0..n).map(|k| span * (k as f32 / (n - 1) as f32 * 2.0 - 1.0)).collect()
    }
}

fn shell(c: &Rack) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let f = &c.f;
    f.under(m, 7.0);
    let mid = (f.top + c.low) * 0.5;
    let high = c.upper - 1.1;
    let xs = c.posts();
    for s in [-1.0, 1.0] {
        block(m, vec3(0.0, s * (f.wide - 0.3), mid), vec3(f.end * 2.0, 0.6, f.top - c.low), mark(SILL));
        for z in [c.low + 0.2, f.top] {
            bar(m, vec3(-f.end, s * f.wide, z), vec3(f.end, s * f.wide, z), Vec3::Z, [1.2, 0.4], mark(PAINT));
        }
        block(m, vec3(s * (f.end - 0.3), 0.0, mid), vec3(1.0, f.wide * 2.0, f.top - c.low), mark(SILL));
        block(m, vec3(s * (f.end + 0.4), 0.0, 11.6), vec3(0.8, 6.4, 4.0), alike(PAINT));
        // the edge of the upper floor, and rails that keep the wheels on it
        bar(m, vec3(-f.end - 0.4, s * (f.wide - 0.2), high), vec3(f.end + 0.4, s * (f.wide - 0.2), high), Vec3::Z, [0.9, 2.6], mark(SILL));
        for z in [f.top + 0.7, c.upper + 0.7] {
            bar(m, vec3(-f.end + 1.0, s * 13.6, z), vec3(f.end - 1.0, s * 13.6, z), Vec3::Z, [0.7, 1.4], mark(RAIL));
        }
        for (k, &x) in xs.iter().enumerate() {
            let y = f.wide - 0.4;
            block(m, vec3(x, s * y, (f.top + high) * 0.5), vec3(1.7, 1.2, high - f.top), alike(POST));
            // plates in the corners under the floor and at the foot
            for t in [-1.0, 1.0] {
                let at = |x1: f32, z: f32| vec3(x + t * x1, s * (y + 0.2) - 0.2, z);
                if (x + t * 4.0).abs() < f.end {
                    let top = [at(0.8, high - 1.2), at(4.6, high - 1.2), at(0.8, high - 6.0)];
                    plate(m, &top, Vec3::Y * 0.4, alike(POST), alike(POST));
                    let foot = [at(0.8, f.top), at(2.4, f.top), at(0.8, f.top + 4.0)];
                    plate(m, &foot, Vec3::Y * 0.4, alike(POST), alike(POST));
                }
            }
            // a stay in the outer bays
            if k == 0 || k + 2 == xs.len() {
                let (low, top) = (vec3(x, s * y, f.top + 1.0), vec3(xs[k + 1], s * y, high - 1.0));
                let (a, b) = if k == 0 { (low, top) } else { (vec3(xs[k + 1], s * y, f.top + 1.0), vec3(x, s * y, high - 1.0)) };
                bar(m, a, b, Vec3::Y, [1.1, 0.5], alike(POST));
            }
        }
        // stanchions with a cable along the upper floor
        let mut line = Vec::new();
        for &x in &xs {
            let top = vec3(x, s * (f.wide - 0.3), c.upper + 6.4);
            rods(m, &[top - Vec3::Z * 6.6, top], 0.26, alike(RAIL));
            line.push(top - Vec3::Z * 0.5);
        }
        rods(m, &line, 0.16, mark(RAIL));
        ladder(m, vec3(s * (f.end - 6.4), s * f.wide, f.top), Vec3::Y * s, [4.2, high - f.top + 1.0], 6, mark(RAIL));
    }
    block(m, vec3(0.0, 0.0, f.top - 0.35), vec3(f.end * 2.0 - 0.6, f.wide * 2.0 - 0.6, 0.7), mark(DECK));
    block(m, vec3(0.0, 0.0, c.upper - 0.3), vec3(f.end * 2.0 + 0.6, f.wide * 2.0 - 0.8, 0.6), mark(TREAD));
    for &x in &xs {
        bar(m, vec3(x, 1.0 - f.wide, high - 0.6), vec3(x, f.wide - 1.0, high - 0.6), Vec3::Z, [1.4, 2.0], alike(POST));
    }
    f.corners(m, c.low, PAINT);
    mesh
}

/// Of a cut through the body: how far along, the lower edge, half the width at the sides, how high the
/// side is widest, the top of the wing (half width, height), the edge of the bonnet, its middle.
const BODY_CUTS: [[f32; 9]; 10] = [
    [-22.0, 5.4, 6.4, 7.2, 5.8, 9.0, 3.6, 9.4, 9.6],
    [-21.0, 4.2, 8.4, 7.4, 7.6, 10.4, 4.8, 11.0, 11.3],
    [-17.5, 3.2, 9.6, 7.6, 8.7, 11.8, 6.2, 12.4, 12.8],
    [-10.0, 2.9, 10.0, 7.6, 9.3, 12.0, 7.6, 12.6, 12.9],
    [2.0, 2.9, 10.0, 7.6, 9.4, 11.9, 7.8, 12.5, 12.8],
    [9.5, 2.9, 9.9, 7.6, 9.2, 11.8, 6.6, 12.0, 12.9],
    [15.0, 3.1, 9.7, 7.6, 8.8, 11.4, 5.2, 11.0, 12.2],
    [19.0, 3.6, 9.2, 7.4, 8.2, 10.8, 4.4, 10.1, 11.2],
    [21.4, 4.6, 8.2, 7.0, 7.2, 9.8, 3.6, 8.9, 9.8],
    [22.2, 5.6, 6.8, 6.8, 6.0, 8.6, 3.0, 7.9, 8.6],
];

/// Of a cut through the cabin: how far along, half the width at the belt, at the roof, and its height.
const CABIN_CUTS: [[f32; 4]; 7] = [
    [-15.6, 7.6, 7.2, 12.7],
    [-12.4, 7.9, 6.4, 16.2],
    [-9.4, 8.0, 6.0, 17.9],
    [-3.0, 8.1, 6.1, 18.6],
    [2.0, 8.1, 6.1, 18.2],
    [4.0, 8.0, 6.3, 17.3],
    [9.2, 7.6, 7.2, 12.7],
];

fn auto(m: &mut Mesh, a: &Auto, k: u8) {
    let at = |x: f32, y: f32, z: f32| a.at + vec3(x * a.way, y * a.way, z);
    let both = |half: &[(f32, f32)], x: f32| -> Vec<Vec3> {
        let left = half.iter().copied();
        let right = half.iter().rev().filter(|p| p.0 > 0.0).map(|p| (-p.0, p.1));
        left.chain(right).map(|(y, z)| at(x, y, z)).collect()
    };
    let rings: Vec<Vec<Vec3>> = BODY_CUTS
        .iter()
        .map(|&[x, low, side, z, wing, top, edge, bonnet, mid]| {
            both(&[(side * 0.9, low), (side, z), (wing, top), (edge, bonnet), (0.0, mid)], x)
        })
        .collect();
    skin(m, &rings, |_, _| mark(BODY + k), mark(BODY + k));
    let rings: Vec<Vec<Vec3>> = CABIN_CUTS
        .iter()
        .map(|&[x, belt, roof, z]| both(&[(belt, 11.0), (belt, 12.4), (roof, z - 0.7), (roof * 0.72, z), (0.0, z + 0.15)], x))
        .collect();
    skin(m, &rings, |_, _| mark(CABIN + k), mark(CABIN + k));
    for x in [-13.6, 13.4] {
        for s in [-1.0, 1.0] {
            stub(m, at(x, s * 7.6, 3.7), at(x, s * 10.15, 3.7), 3.7, 12, TYRE);
        }
    }
    for (x, y) in [(-22.2, 8.6), (22.4, 8.8)] {
        // a bumper with its ends drawn back
        let side = x + if x > 0.0 { -2.6 } else { 2.6 };
        for (p, q) in [((x, -y * 0.74), (x, y * 0.74)), ((side, y + 0.4), (x, y * 0.72)), ((side, -y - 0.4), (x, -y * 0.72))] {
            bar(m, at(p.0, p.1, 5.0), at(q.0, q.1, 5.0), Vec3::Z, [0.7, 1.5], alike(CHROME));
        }
    }
    for s in [-1.0, 1.0] {
        stub(m, at(19.6, s * 6.7, 8.9), at(22.2, s * 6.8, 8.7), 1.5, 9, LAMP);
        stub(m, at(-20.0, s * 7.2, 9.2), at(-21.4, s * 7.2, 9.0), 0.8, 6, LAMP);
    }
}

fn load(c: &Rack) -> Mesh {
    let mut mesh = Mesh::default();
    for (k, a) in c.autos.iter().enumerate() {
        auto(&mut mesh, a, k as u8);
    }
    mesh
}

pub fn build(length: f32) -> Built {
    let c = Rack::new(length);
    let fine = |part: u8| match part {
        IRON | GEAR => 0.45,
        RAIL => 0.55,
        DECK | TREAD => 0.5,
        POST => 0.8,
        _ => 1.0,
    };
    baked(vec![shell(&c), load(&c)], &c.f, &fine, |p| paint(p, &c))
}

fn paint(p: &mut Canvas, c: &Rack) {
    let f = &c.f;
    let own = Wear::default();
    match p.part() {
        SILL | POST => p.wear = Wear { grime: 0.55, dust: 0.35, soot: 0.0, rain: 0.35, edges: 0.6, rust: 0.45, ..own },
        TREAD => p.wear = Wear { grime: 0.5, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.3, rust: 0.3, ..own },
        BODY.. => p.wear = Wear { grime: 0.12, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, shade: 0.85, ..own },
        _ => {}
    }
    p.all(&[SILL, POST], |d, s| d.paint(s));
    p.all(&[DECK, TREAD], |d, s| {
        d.painted(s, [92, 90, 86]);
        let [a, b] = s.flat;
        // two tracks of the wheels, and the lines of the sheets
        d.light(0.8 + 0.3 * NOISE.rough(a * 0.2, b * 0.4) + 0.12 * ramp((b.abs() - 9.0).abs(), 2.4, 1.6));
        d.light(1.0 - 0.4 * ramp(((a / 12.0).fract().abs() - 0.5).abs() * 12.0, 0.2, 0.05));
        d.mirror = 10.0;
        // pierced sheets
        let hole = ((a * 0.8).fract().abs() - 0.5).hypot((b * 0.8).fract().abs() - 0.5);
        d.light(1.0 - 0.45 * ramp(hole, 0.26, 0.16));
    });
    p.all(&[TYRE], |d, s| tyre(d, s, c));
    p.all(&[CHROME], |d, s| {
        d.stainless(s);
        d.light(1.25);
        d.mirror = 130.0;
    });
    p.all(&[LAMP], |d, s| {
        let red = s.n.x.abs() > 0.8
            && c.autos.iter().any(|a| {
                (s.at - a.at).x * a.way < -15.0
                    && ((s.at - a.at).x).abs() < 23.0
                    && (s.at.z - a.at.z).abs() < 14.0
                    && (s.at.z - a.at.z) > 5.0
            });
        if red {
            d.painted(s, [158, 26, 22])
        } else {
            d.painted(s, [226, 228, 222])
        }
        d.mirror = 90.0;
        if s.n.x.abs() < 0.8 {
            d.stainless(s);
        }
    });
    for (k, a) in c.autos.iter().enumerate() {
        p.all(&[BODY + k as u8], |d, s| body(d, s, a));
        p.all(&[CABIN + k as u8], |d, s| cabin(d, s, a));
    }
    let w = p.lay(&[SILL]);
    p.rivets(&w, [-f.end + 0.6, c.low + 0.9], [f.end - 0.6, c.low + 0.9], 1.8, 0.18);
    for &x in &c.posts() {
        for by in [-1.4, 1.4] {
            p.rivets(&w, [x + by, c.low + 1.0], [x + by, f.top - 0.8], 1.0, 0.18);
            p.rivets(&w, [x + by, c.upper - 2.0], [x + by, c.upper - 0.6], 1.0, 0.18);
        }
    }
    if p.outside() {
        p.write(&w, [-16.0, c.low + 1.05], 1.9, 0.95, "80416", LETTERS);
        p.write(&w, [5.0, c.low + 2.2], 0.9, 0.85, "CAPY 80000", LETTERS);
        p.write(&w, [5.0, c.low + 0.9], 0.9, 0.85, "LT WT 71200", LETTERS);
    }
}

pub(super) fn enamel(d: &mut Dab, s: &Spot, rgb: Rgb) {
    d.painted(s, rgb);
    d.high = 0.0;
    d.shine = 34.0;
    d.mirror = 96.0;
}

/// Lines between doors, a strip of chrome, arches over the wheels.
fn body(d: &mut Dab, s: &Spot, a: &Auto) {
    enamel(d, s, a.colour);
    let p = s.at - a.at;
    let (x, y, z) = (p.x * a.way, p.y * a.way, p.z);
    let side = ramp(s.n.y.abs(), 0.5, 0.7);
    for wheel in [-13.6, 13.4] {
        let off = (x - wheel).hypot(z - 3.7);
        d.mix([16, 15, 15], side * ramp(off, 4.7, 4.5));
        d.light(1.0 + 0.25 * side * ramp((off - 5.0).abs(), 0.35, 0.1));
        d.dull(side * ramp(off, 4.7, 4.5));
    }
    let line = |v: f32| ramp(v.abs(), 0.16, 0.06);
    for door in [-8.6, 0.4, 7.4] {
        d.light(1.0 - 0.55 * side * line(x - door) * ramp(z, 3.6, 3.8));
    }
    let strip = side * line((z - 9.4) * 0.5) * ramp(x, -18.0, -17.6) * ramp(x, 18.4, 18.0);
    d.mix([210, 212, 212], 0.9 * strip);
    d.mirror += 50.0 * strip;
    // handles
    for door in [-7.4, 1.6] {
        d.mix([214, 216, 216], side * cover([[door, door + 1.7], [10.2, 10.7]], x, z, 0.1));
    }
    // the grille
    let front = ramp(s.n.x * a.way, 0.7, 0.8) * ramp(x, 20.6, 20.8);
    d.mix([190, 193, 194], 0.9 * front * cover([[-4.9, 4.9], [5.9, 8.5]], y, z, 0.15));
    let bars = (y * 1.1).fract().abs();
    d.mix([26, 26, 28], front * cover([[-4.5, 4.5], [6.3, 8.1]], y, z, 0.15) * ramp(bars, 0.3, 0.4));
    let up = ramp(s.n.z, 0.6, 0.8);
    // the gap around the bonnet and the lid of the boot
    let edge =
        if x > 0.0 { line(y.abs() - 6.6 + 0.16 * (x - 9.5)) * ramp(x, 9.4, 9.8) } else { line(y.abs() - 6.4) * ramp(x, -15.6, -16.0) };
    d.light(1.0 - 0.45 * up * edge);
    d.mix([210, 212, 212], 0.8 * up * line(y * 0.8) * ramp(x, 9.6, 10.0));
}

fn cabin(d: &mut Dab, s: &Spot, a: &Auto) {
    enamel(d, s, a.colour);
    let p = s.at - a.at;
    let (x, y, z) = (p.x * a.way, p.y * a.way, p.z);
    let k = CABIN_CUTS.iter().rposition(|c| c[0] <= x).unwrap_or(0).min(CABIN_CUTS.len() - 2);
    let (u, v) = (CABIN_CUTS[k], CABIN_CUTS[k + 1]);
    let t = ((x - u[0]) / (v[0] - u[0])).clamp(0.0, 1.0);
    let top = u[3] + (v[3] - u[3]) * t;
    let roof = u[2] + (v[2] - u[2]) * t;
    // how far inside the nearest edge of a window
    let inside = if s.n.y.abs() > 0.6 {
        // two on each side
        let below = (z - 13.1).min(top - 1.4 - z);
        let front = (x + 1.9).min(5.2 - (z - 12.9) * 0.55 - x);
        let back = (-2.9 - x).min(x + 10.6 - (z - 12.9) * 0.5);
        below.min(front.max(back))
    } else if s.n.x.abs() > 0.3 && (x > 2.6 || x < -9.0) {
        (roof - 0.7 - y.abs()).min(z - 13.2).min(17.0 - z)
    } else {
        -9.0
    };
    // chrome around the glass
    let frame = ramp(inside, -0.42, -0.3);
    d.mix([196, 199, 200], 0.9 * frame);
    let glass = ramp(inside, -0.08, 0.08);
    if glass > 0.0 {
        // dark below, the sky above, a streak of light across
        let streak = 0.35 * ramp((x + y * 0.4 - (z - 15.0) * 0.8 + 1.0).rem_euclid(7.0), 1.6, 1.2);
        let sky = (0.75 * ramp(z, 13.4, 17.6) + streak).min(1.0);
        let pane = Vec3::new(30.0, 40.0, 50.0).lerp(Vec3::new(150.0, 178.0, 198.0), sky);
        d.rgb = d.rgb * (1.0 - glass) + pane * glass;
        d.shine = 120.0;
        d.mirror = d.mirror * (1.0 - glass) + 124.0 * glass;
    }
}

fn tyre(d: &mut Dab, s: &Spot, c: &Rack) {
    let near = |a: &&Auto| [-13.6, 13.4].map(|w| (s.at - a.at - vec3(w * a.way, 0.0, 3.7)) * vec3(1.0, 0.0, 1.0)).map(|v| v.length());
    let off = c.autos.iter().flat_map(|a| near(&a)).fold(99.0, f32::min);
    d.rubber(s);
    if s.n.y.abs() < 0.7 {
        return;
    }
    d.mix([216, 212, 200], ramp((off - 2.55).abs(), 0.42, 0.34));
    let hub = ramp(off, 1.85, 1.7);
    d.mix([188, 190, 192], hub);
    d.light(1.0 - 0.4 * ramp((off - 1.1).abs(), 0.2, 0.05));
    d.shine = 30.0 + 90.0 * hub;
    d.mirror = 6.0 + 100.0 * hub;
}
