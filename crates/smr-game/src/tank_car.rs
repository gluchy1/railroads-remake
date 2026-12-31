//! The American tank car of riveted sheets with a dome, 1905 to 1950: the barrel lies on saddles on a
//! steel frame, held by two straps, with boards to walk on along both sides. X runs along the car, Z up
//! from the rails; 13 units are a metre.
use crate::bake::shapes::{bar, block, bogies, drum, plate, rods, tank as bottle, turned, wheel};
use crate::bake::stuff::{Boards, DUST, NOISE, RUST, ramp};
use crate::bake::{Built, Canvas, Dab, Plan, Share, Spot, Wear, alike, around, bake, cover, mark, round};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

const BARREL: u8 = 1;
const HEAD: u8 = 2;
const DOME: u8 = 3;
const LID: u8 = 4;
const SADDLE: u8 = 5;
const SILL: u8 = 6;
const DECK: u8 = 7;
const IRON: u8 = 8;
const RAIL: u8 = 9;
const GEAR: u8 = 10;

/// How far a head bulges.
const BULGE: f32 = 4.4;
/// The radius of the dome.
const WIDE: f32 = 7.2;
/// The top of the boards.
const FLOOR: f32 = 14.4;

struct Tank {
    half: f32,
    end: f32,
    /// Half the length of the barrel without its heads, its middle and its radius.
    x: f32,
    z: f32,
    r: f32,
    lid: f32,
}

impl Tank {
    fn new(length: f32, height: f32) -> Self {
        let half = length * 0.5;
        // it lies on the frame
        let r = ((height - 8.2 - FLOOR + 0.7) * 0.5).min(13.8);
        Self { half, end: half - 4.4, x: half - 12.8, z: height - 8.2 - r, r, lid: height }
    }

    fn saddle(&self) -> f32 {
        self.x - 6.0
    }

    /// Where an iron strap holds it down.
    fn strap(&self) -> f32 {
        self.saddle() - 4.4
    }

    /// Half the width of the frame.
    fn deck(&self) -> f32 {
        self.r + 2.8
    }

    fn pin(&self) -> f32 {
        self.half - 21.4
    }

    /// Where its sheets meet. An odd number of them, so that no seam runs into the dome.
    fn seams(&self) -> Vec<f32> {
        let n = ((self.x * 2.0 / 15.0 - 1.0) * 0.5).round() * 2.0 + 1.0;
        (1..n as i32).map(|k| self.x * (k as f32 / n * 2.0 - 1.0)).collect()
    }

    /// The barrel rolled out: along it as one sees it from the side, and down from its top.
    fn around(&self, s: &Spot) -> [f32; 2] {
        let side = if s.n.y < 0.0 { -1.0 } else { 1.0 };
        [-side * s.at.x, -(s.at.y * side).max(0.0).atan2(s.at.z - self.z) * self.r]
    }
}

fn shell(c: &Tank) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    barrel(m, c);
    frame(m, c);
    for s in [-1.0, 1.0] {
        rails(m, c, s);
        platform(m, c, s);
    }
    mesh
}

fn barrel(m: &mut Mesh, c: &Tank) {
    const SIDES: usize = 26;
    let bulge = |k: usize| {
        let a = k as f32 / 4.0 * PI * 0.5;
        (BULGE * (1.0 - a.cos()), c.r * a.sin().powf(0.62))
    };
    let mut rings: Vec<(f32, f32)> = (0..=4).map(|k| (bulge(k).0 - c.x - BULGE, bulge(k).1)).collect();
    rings.extend((0..=4).rev().map(|k| (c.x + BULGE - bulge(k).0, bulge(k).1)));
    turned(m, vec3(0.0, 0.0, c.z), Vec3::X, &rings, SIDES, |k| if k == 4 { mark(BARREL) } else { round(HEAD) });
    // the dome: a flange, the wall, the lid with its hinge and bolts, two valves
    let foot = c.z + c.r;
    let base = foot - 3.4;
    let up = |z: f32| z - base;
    let dome = [
        (0.0, 0.0),
        (0.0, WIDE + 0.9),
        (up(foot + 0.5), WIDE + 0.9),
        (up(foot + 0.6), WIDE),
        (up(c.lid - 1.5), WIDE),
        (up(c.lid - 1.5), WIDE + 0.35),
        (up(c.lid - 1.0), WIDE + 0.35),
        (up(c.lid - 0.5), WIDE * 0.86),
        (up(c.lid), 0.0),
    ];
    turned(m, vec3(0.0, 0.0, base), Vec3::Z, &dome, 20, |k| if k < 5 { mark(DOME) } else { round(LID) });
    drum(m, vec3(0.6, 0.0, c.lid - 0.6), vec3(0.6, 0.0, c.lid + 0.6), 3.1, 12, mark(GEAR));
    drum(m, vec3(0.6, 0.0, c.lid + 0.5), vec3(0.6, 0.0, c.lid + 1.0), 2.4, 12, mark(GEAR));
    bar(m, vec3(-3.2, 0.0, c.lid + 0.8), vec3(4.4, 0.0, c.lid + 0.8), Vec3::Z, [0.9, 0.5], mark(GEAR));
    for y in [-1.0, 1.0] {
        let at = |z: f32| vec3(y * 2.0 - 1.4, y * 4.6, c.lid + z);
        drum(m, at(-0.9), at(1.5), 0.7, 8, alike(GEAR));
        drum(m, at(1.3), at(1.9), 1.0, 8, alike(GEAR));
        // steps on the dome
        for z in [2.6, 5.4] {
            let w = WIDE + 1.0;
            rods(
                m,
                &[vec3(-1.4, y * WIDE, foot + z), vec3(-1.4, y * w, foot + z), vec3(1.4, y * w, foot + z), vec3(1.4, y * WIDE, foot + z)],
                0.2,
                alike(RAIL),
            );
        }
    }
}

fn frame(m: &mut Mesh, c: &Tank) {
    let y = c.deck();
    // the deep middle beam: two channels with a plate on top
    for s in [-1.0, 1.0] {
        bar(m, vec3(-c.end, s * 2.6, 10.9), vec3(c.end, s * 2.6, 10.9), Vec3::Z, [1.0, 4.0], mark(IRON));
        bar(m, vec3(-c.end, s * 3.1, 9.1), vec3(c.end, s * 3.1, 9.1), Vec3::Z, [2.0, 0.35], mark(IRON));
        // the outer beams and the boards on them
        bar(m, vec3(-c.end, s * y, FLOOR - 2.0), vec3(c.end, s * y, FLOOR - 2.0), Vec3::Z, [0.7, 2.8], mark(SILL));
        bar(m, vec3(-c.end, s * (y + 0.5), FLOOR - 3.3), vec3(c.end, s * (y + 0.5), FLOOR - 3.3), Vec3::Z, [1.5, 0.35], mark(SILL));
        for k in 0..2 {
            let y = y - 0.5 - 2.4 * k as f32;
            bar(m, vec3(-c.end - 0.3, s * y, FLOOR - 0.25), vec3(c.end + 0.3, s * y, FLOOR - 0.25), Vec3::Z, [2.25, 0.6], mark(DECK));
        }
        block(m, vec3(s * (c.end - 0.4), 0.0, FLOOR - 1.9), vec3(1.2, y * 2.0, 3.1), mark(SILL));
        for k in 0..2 {
            let x = c.end - 0.9 - 2.4 * k as f32;
            bar(m, vec3(s * x, 5.4 - y, FLOOR - 0.25), vec3(s * x, y - 5.4, FLOOR - 0.25), Vec3::Z, [2.25, 0.6], alike(DECK));
        }
        // cross beams: over the bogies, and lighter ones between
        for x in [s * c.pin(), s * (c.pin() * 0.42)] {
            let low = if x.abs() > c.pin() - 0.1 { 9.0 } else { 9.9 };
            for t in [-1.0, 1.0] {
                let at = |v: f32, z: f32| vec3(x - 0.7, t * v, z);
                let outline = [at(2.0, low), at(y - 0.5, FLOOR - 2.2), at(y - 0.5, FLOOR - 0.6), at(2.0, FLOOR - 0.6)];
                plate(m, &outline, Vec3::X * 1.4, alike(IRON), alike(IRON));
            }
        }
        for t in [-1.0, 1.0] {
            saddle(m, c, s * c.saddle(), t);
            // the rods that pull a strap down, with their nuts
            let x = s * c.strap();
            rods(m, &[vec3(x, t * (c.r + 0.15), c.z - 0.6), vec3(x, t * (c.r + 0.15), FLOOR - 1.6)], 0.34, alike(RAIL));
            block(m, vec3(x, t * (c.r + 0.15), c.z - 0.9), vec3(1.3, 1.0, 0.8), alike(RAIL));
            // a step under each corner
            let (x, z) = (t * (c.end - 2.4), FLOOR - 2.8);
            let at = |by: f32, z: f32| vec3(x + by, s * (y + 0.1), z);
            rods(m, &[at(-1.7, z + 0.4), at(-1.5, z - 3.8), at(1.5, z - 3.8), at(1.7, z + 0.4)], 0.28, alike(RAIL));
        }
        ends(m, c, s);
    }
    gear(m, c);
}

/// A saddle holds the barrel from below: a bent pad, a web across the car, and ribs that reach out.
fn saddle(m: &mut Mesh, c: &Tank, x: f32, t: f32) {
    let at = |a: f32, off: f32| ((c.r + off) * a.sin(), c.z - (c.r + off) * a.cos());
    let [p0, p1, p2, p3] = [0.3, 0.62, 0.94, 1.24].map(|a| at(a, 0.2));
    let (foot, out) = (FLOOR - 0.3, p3.0 + 1.9);
    let point = |x: f32, y: f32, z: f32| vec3(x, t * y, z);
    for ((y0, z0), (y1, z1)) in [(p1, p2), (p2, p3)] {
        let middle = (c.z - (z0 + z1) * 0.5, (y0 + y1) * 0.5);
        bar(m, point(x, y0, z0), point(x, y1, z1), vec3(0.0, t * middle.1, -middle.0), [6.0, 0.5], alike(SADDLE));
    }
    for ((y0, z0), (y1, z1)) in [(p0, p1), (p1, p2), (p2, p3)] {
        // (the web follows the barrel in three pieces, each without a dent)
        let v = |y: f32, z: f32| point(x - 0.25, y, z);
        plate(m, &[v(y0, foot), v(y1 + 0.2, foot), v(y1 + 0.2, z1 + 0.1), v(y0, z0 + 0.1)], Vec3::X * 0.5, alike(SADDLE), alike(SADDLE));
    }
    block(m, point(x, (p1.0 + out) * 0.5, foot + 0.35), vec3(7.4, out - p1.0 + 1.4, 0.7), alike(SADDLE));
    for by in [-2.5, 0.0, 2.5] {
        let v = |y: f32, z: f32| point(x + by - 0.22, y, z);
        let rib = [v(p2.0 - 0.6, foot), v(out + 0.3, foot), v(p3.0 + 0.4, p3.1 - 0.2), v(p2.0 - 0.6, p2.1 - 0.4)];
        plate(m, &rib, Vec3::X * 0.44, alike(SADDLE), alike(SADDLE));
    }
}

/// Coupler, its lever and the hose; the hand brake at one end.
fn ends(m: &mut Mesh, c: &Tank, s: f32) {
    let y = c.deck();
    let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
    block(m, at(c.half - 3.6, 0.0, 10.2), vec3(3.4, 3.4, 2.7), alike(IRON));
    bar(m, at(c.half - 3.0, 0.0, 10.0), at(c.half - 1.5, 0.0, 10.0), Vec3::Z, [1.9, 1.6], alike(IRON));
    block(m, at(c.half - 0.9, 0.35, 10.0), vec3(1.8, 2.6, 2.7), alike(IRON));
    let lever = [at(c.half - 1.1, 0.5, 11.6), at(c.end + 0.7, 1.4, 12.7), at(c.end + 0.7, y - 3.0, 12.7), at(c.end + 1.2, y - 1.6, 11.0)];
    rods(m, &lever, 0.18, alike(RAIL));
    let hose = [at(c.end + 0.4, -4.2, 11.0), at(c.end + 1.7, -4.2, 9.8), at(c.end + 2.3, -3.6, 7.2), at(c.half - 1.2, -2.6, 6.8)];
    rods(m, &hose, 0.36, alike(IRON));
    if s > 0.0 {
        let foot = vec3(c.end + 0.5, 8.0, 10.0);
        let head = vec3(c.end + 0.5, 8.0, FLOOR + 13.0);
        rods(m, &[foot, head], 0.3, mark(RAIL));
        wheel(m, head + Vec3::Z * 0.2, Vec3::Z, 2.9, mark(RAIL));
        // it leans on a bracket at the barrel's end
        rods(m, &[vec3(c.end + 0.5, 8.0, FLOOR + 6.0), vec3(c.x + BULGE * 0.4, 7.0, FLOOR + 6.0)], 0.22, mark(RAIL));
    }
}

/// Brakes, the outlet, and pipes under the frame.
fn gear(m: &mut Mesh, c: &Tank) {
    drum(m, vec3(-9.5, -8.6, 9.6), vec3(-2.5, -8.6, 9.6), 2.2, 10, mark(GEAR));
    drum(m, vec3(-2.6, -8.6, 9.6), vec3(-2.0, -8.6, 9.6), 2.7, 10, mark(GEAR));
    rods(m, &[vec3(-2.0, -8.6, 9.6), vec3(4.6, -8.6, 9.4)], 0.3, mark(RAIL));
    bar(m, vec3(4.6, -11.2, 9.3), vec3(4.6, 3.4, 9.3), Vec3::Z, [0.8, 0.35], mark(IRON));
    rods(m, &[vec3(4.6, -10.8, 9.3), vec3(c.pin() - 4.0, -5.0, 8.6)], 0.22, mark(RAIL));
    rods(m, &[vec3(4.6, 3.0, 9.3), vec3(4.0 - c.pin(), 3.4, 8.6)], 0.22, mark(RAIL));
    bottle(m, vec3(-5.0, 9.4, 9.8), vec3(5.6, 9.4, 9.8), 2.3, 10, mark(GEAR));
    for x in [-3.0, 3.6] {
        block(m, vec3(x, 9.4, 10.8), vec3(0.6, 5.0, 3.6), alike(IRON));
    }
    rods(m, &[vec3(-c.end, 5.4, 10.6), vec3(c.end, 5.4, 10.6)], 0.28, mark(RAIL));
    let low = c.z - c.r;
    drum(m, vec3(0.0, 0.0, 7.4), vec3(0.0, 0.0, low + 1.0), 1.7, 10, mark(GEAR));
    drum(m, vec3(0.0, 0.0, 6.4), vec3(0.0, 0.0, 7.6), 2.3, 10, mark(GEAR));
}

/// The rail around the barrel, over its middle.
fn rails(m: &mut Mesh, c: &Tank, s: f32) {
    let (h, out) = (c.z + 2.6, c.r + 1.6);
    let side = |x: f32, y: f32| vec3(s * x, -s * y, h);
    // along this side and around one end
    let tip = c.x + BULGE + 1.7;
    let bends = [
        side(-c.x - 2.0, out),
        side(c.x + 1.0, out),
        side(c.x + 3.6, out - 1.0),
        side(tip, out - 4.4),
        side(tip, 4.4 - out),
        side(c.x + 3.6, 1.0 - out),
        side(c.x + 2.0, -out),
    ];
    rods(m, &bends, 0.3, mark(RAIL));
    for k in 0..5 {
        let x = c.x * (k as f32 / 2.0 - 1.0) * 0.94;
        rods(m, &[vec3(x, s * (c.r - 0.4), h - 1.2), vec3(x, s * out, h)], 0.24, alike(RAIL));
        block(m, vec3(x, s * (c.r - 0.25), h - 1.2), vec3(1.3, 0.8, 1.6), alike(RAIL));
    }
}

/// The boards beside the dome with their railing, and the ladder up to them.
fn platform(m: &mut Mesh, c: &Tank, s: f32) {
    let foot = c.z + c.r;
    let (inner, outer) = (WIDE + 0.6, WIDE + 5.4);
    let floor = foot - 0.6;
    let at = |x: f32, y: f32, z: f32| vec3(x, s * y, z);
    for k in 0..2 {
        block(m, at(0.0, inner + 1.1 + 2.4 * k as f32, floor), vec3(17.0, 2.2, 0.5), alike(DECK));
    }
    for x in [-7.6, 7.6] {
        bar(m, at(x, inner, floor - 0.5), at(x, outer, floor - 0.5), Vec3::Z, [0.6, 0.6], alike(RAIL));
        bar(m, at(x, outer, floor - 0.6), at(x, c.r - 1.6, c.z + 6.2), Vec3::X, [0.5, 0.6], alike(RAIL));
        // a railing bent out of pipe, higher at the back
        rods(
            m,
            &[
                at(x, inner, floor),
                at(x, inner, floor + 7.2),
                at(x, inner + 0.8, floor + 8.0),
                at(x, outer - 0.8, floor + 8.0),
                at(x, outer, floor + 7.2),
                at(x, outer, floor),
            ],
            0.28,
            alike(RAIL),
        );
        rods(m, &[at(x, inner, floor + 4.2), at(x, outer, floor + 4.2)], 0.22, alike(RAIL));
    }
    for z in [4.2, 8.0] {
        for x in [[-7.6, -2.4], [2.4, 7.6]] {
            rods(m, &[at(x[0], outer, floor + z), at(x[1], outer, floor + z)], 0.22, alike(RAIL));
        }
    }
    for x in [-2.4, 2.4] {
        rods(m, &[at(x, outer, floor), at(x, outer, floor + 8.0)], 0.24, alike(RAIL));
    }
    // out over the widest place of the barrel first, then in
    let (low, high) = ([c.deck() + 0.2, FLOOR - 2.0], [outer, floor + 0.2]);
    let knee = low[1] + (high[1] - low[1]) * 0.62;
    let y = |z: f32| low[0] + (high[0] - low[0]) * ((z - knee) / (high[1] - knee)).max(0.0);
    for x in [-2.2, 2.2] {
        for (a, b) in [(low[1], knee), (knee, high[1])] {
            bar(m, at(x, y(a), a), at(x, y(b), b), Vec3::Y, [0.4, 0.7], alike(RAIL));
        }
    }
    for k in 0..9 {
        let z = low[1] + (high[1] - low[1]) * (k as f32 + 0.5) / 9.0;
        rods(m, &[at(-2.2, y(z), z), at(2.2, y(z), z)], 0.2, alike(RAIL));
    }
}

/// A car of this length between the couplings, `height` up to the lid.
pub fn build(length: f32, height: f32) -> Built {
    let c = Tank::new(length, height);
    let mut shell = shell(&c);
    let fine = |part: u8| match part {
        IRON | GEAR => 0.55,
        RAIL | SADDLE => 0.7,
        _ => 1.0,
    };
    let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 11.0, fine: &fine, also: &[&bogies([c.pin(), -c.pin()])], loose: 1 };
    let baked = bake(&mut [&mut shell], &plan, |p| paint(p, &c));
    Built { meshes: vec![shell], baked, more: Vec::new() }
}

const LETTERS: Rgb = [226, 223, 214];

/// Black paint that shines alike all along the barrel, so that the sky lies on it in one clean band;
/// sun and dust bleached it on top.
fn calm(d: &mut Dab, s: &Spot) {
    d.paint(s);
    let [a, b] = s.flat;
    d.body = 0.97 + 0.05 * (NOISE.at(a * 9.1, b * 9.7) - 0.5);
    let up = ramp(s.n.z, 0.1, 1.0);
    d.mix([112, 118, 126], 0.4 * up * up);
    d.high = 0.0;
    d.mirror = 47.0;
    d.shine = 84.0;
}

fn paint(p: &mut Canvas, c: &Tank) {
    let new = Wear { rust: 0.38, ..Wear::default() };
    p.wear = match p.part() {
        BARREL | HEAD => Wear { grime: 0.6, dust: 0.3, reach: 27.0, soot: 0.0, rain: 0.2, edges: 0.0, ..new },
        DOME | LID => Wear { grime: 0.7, dust: 0.0, soot: 0.25, edges: 0.4, ..new },
        DECK => Wear { grime: 0.4, dust: 0.1, soot: 0.0, rain: 0.0, edges: 0.3, rust: 0.1, ..new },
        _ => Wear { grime: 0.5, dust: 0.36, soot: 0.0, rain: 0.2, edges: 0.5, ..new },
    };
    p.all(&[SADDLE, SILL], |d, s| d.paint(s));
    p.all(&[BARREL, HEAD], calm);
    p.all(&[DOME, LID], |d, s| {
        d.second(s);
        d.other = 0.96 + 0.06 * (NOISE.at(s.flat[0] * 9.1, s.flat[1] * 9.7) - 0.5);
        d.mirror = 20.0;
    });
    p.all(&[IRON], |d, s| d.iron(s));
    p.all(&[RAIL], |d, s| d.painted(s, [50, 50, 52]));
    p.all(&[GEAR], |d, s| d.painted(s, [58, 57, 57]));
    p.all(&[DECK], |d, s| {
        d.planks(s, Boards { wide: 40.0, upright: false, joint: 0.0 });
        // one board does not reach along the car
        let [a, _] = s.flat;
        let k = (a / 23.0 + 0.5).floor();
        let off = (a - (k - 0.5) * 23.0).abs().min((a - (k + 0.5) * 23.0).abs());
        d.light((1.12 + 0.34 * NOISE.pick((k + 40.0) as usize, s.at.y.abs() as usize)) * (1.0 - 0.6 * ramp(off, 0.22, 0.05)));
        d.high -= 0.2 * ramp(off, 0.2, 0.05);
        // bolts
        let bolt = (off - 0.9).hypot(((s.at.y.abs() * 1.0).fract() - 0.5) * 0.9);
        d.mix([60, 48, 40], ramp(bolt, 0.24, 0.14));
    });
    sheets(p, c);
    heads(p, c);
    dome(p, c);
    p.all(&[SADDLE], |d, s| {
        // bolts through the pad and the foot
        if s.at.z < FLOOR + 0.2 && s.n.z > 0.9 {
            let off = ((s.at.x.abs() - c.saddle()).abs() - 1.25).hypot((s.at.y.abs() * 0.4).fract() * 2.5 - 1.25);
            let on = ramp(off, 0.34, 0.26);
            d.high += 0.3 * on;
            d.light(1.0 - 0.4 * ramp(off, 0.7, 0.36) * (1.0 - on));
        }
    });
    let sill = p.lay(&[SILL]);
    p.rivets(&sill, [-c.end, FLOOR - 1.2], [c.end, FLOOR - 1.2], 2.4, 0.18);
    if p.outside() {
        p.write(&sill, [7.0, FLOOR - 2.75], 1.25, 0.95, "BUILT 6-99", LETTERS);
    }
}

fn sheets(p: &mut Canvas, c: &Tank) {
    let b = p.lay_by(&[BARREL], |s| c.around(s));
    let low = -PI * c.r;
    let every = [[-c.x, c.x], [low, 0.0]];
    let seams = c.seams();
    p.over(&b, every, |d, _, a, v| {
        let k = seams.iter().filter(|&&x| x < a).count();
        d.light(0.96 + 0.08 * NOISE.pick(k * 5, 2));
        // each ring lies over the next, and none is quite round
        d.high += if k % 2 == 0 { 0.16 } else { 0.0 } + 0.07 * NOISE.at(a * 0.12, v * 0.1 + 20.0);
    });
    for &x in &seams {
        p.joint(&b, [x, low], [x, 0.0], 0.12);
        for by in [-1.15, 0.6] {
            p.rivets(&b, [x + by, low + 0.5], [x + by, -0.4], 1.35, 0.22);
        }
    }
    // the bottom sheet runs the length of the car
    let foot = low + 9.4;
    p.joint(&b, [-c.x, foot], [c.x, foot], 0.12);
    for by in [-0.75, 0.75] {
        p.rivets(&b, [-c.x, foot + by], [c.x, foot + by], 1.35, 0.22);
    }
    for s in [-1.0, 1.0] {
        for (by, r) in [(0.7, 0.25), (1.9, 0.25)] {
            p.rivets(&b, [s * (c.x - by), low + 0.4], [s * (c.x - by), -0.3], 1.25, r);
        }
    }
    // straps
    for x in [-1.0, 1.0].map(|s| s * c.strap()) {
        let strap = [[x - 0.95, x + 0.95], [low, 0.6]];
        p.over(&b, [[x - 1.8, x + 1.8], strap[1]], |d, s, a, v| {
            let on = cover([strap[0], [low - 9.0, 9.0]], a, v, 0.1);
            let off = (a - x).abs() - 0.95;
            d.light(1.0 - 0.35 * ramp(off, 0.6, 0.0) * (1.0 - on));
            if on > 0.5 {
                let high = d.high;
                d.painted(s, [47, 46, 46]);
                d.rust(s, 0.55);
                d.high = high + 0.34 * ramp(off, 0.0, -0.12);
            }
        });
    }
    // oil that ran over at the dome, still wet in the middle
    let spill = [[-7.5, 7.5], [-30.0, 0.0]];
    p.runs(&b, spill, [20, 18, 17], 0.95, 7.0);
    p.over(&b, spill, |d, _, a, v| {
        let wet = ramp(a.abs() + 7.0 * NOISE.rough(a * 0.6, v * 0.08), 9.4, 4.6) * ramp(v, -31.0, -14.0);
        d.mix([20, 19, 18], 0.55 * wet);
        d.shine += 26.0 * wet;
        d.mirror += 24.0 * wet;
    });
    // what the rain carried down from the rail, from rivets and seams
    p.runs(&b, [[-c.x, c.x], [low + 12.0, -9.0]], [108, 108, 108], 0.14, 15.0);
    p.runs(&b, [[-c.x, c.x], [low, foot - 0.6]], RUST, 0.16, 27.0);
    // dust lies on top, thin
    p.over(&b, [[-c.x, c.x], [-16.0, 0.0]], |d, _, a, v| {
        let much = 0.2 * ramp(v + 6.0 * NOISE.rough(a * 0.14, v * 0.3), -11.0, 3.0);
        d.mix(DUST, much);
        d.dull(much * 0.5);
    });
    let half = -PI * 0.5 * c.r;
    // clear of the strap, the ladder and the rail
    p.write(&b, [-21.6, half + 4.2], 4.2, 0.96, "2384", LETTERS);
    let line = [[-19.6, -9.0], [half + 0.1, half + 0.32]];
    p.over(&b, line, |d, _, a, v| d.mix(LETTERS, 0.8 * cover(line, a, v, 0.1)));
    for (k, text) in ["CAPACITY 100000", "LT WT 42800"].iter().enumerate() {
        p.write(&b, [-20.6, half - 2.0 - k as f32 * 2.2], 1.4, 0.8, text, LETTERS);
    }
    p.write(&b, [10.6, half + 4.2], 4.2, 0.96, "OIL", LETTERS);
    for (k, text) in ["8080 GAL", "TEST 60 LB", "4-22-99"].iter().enumerate() {
        p.write(&b, [10.8, half - 2.0 - k as f32 * 2.2], 1.4, 0.8, text, LETTERS);
    }
}

fn heads(p: &mut Canvas, c: &Tank) {
    let h = p.lay_by(&[HEAD], |s| {
        let side = if s.n.x > 0.0 { 1.0 } else { -1.0 };
        [s.at.y * side, s.at.z - c.z]
    });
    let r = c.r - 0.5;
    for k in 0..66 {
        let (s, co) = (k as f32 / 66.0 * TAU).sin_cos();
        let at = [r * 0.93 * co, r * 0.93 * s];
        p.rivets(&h, at, at, 1.0, 0.24);
    }
    p.over(&h, [[-c.r, c.r], [-c.r, c.r]], |d, _, a, b| {
        d.high += 0.08 * NOISE.at(a * 0.15 + 7.0, b * 0.15);
        let off = (a.hypot(b) - r * 0.87).abs();
        d.light(1.0 - 0.3 * ramp(off, 0.3, 0.08));
    });
    p.runs(&h, [[-c.r, c.r], [-9.0, 11.0]], [108, 108, 108], 0.14, 33.0);
    p.write(&h, [-5.4, 4.6], 2.8, 1.0, "2384", LETTERS);
    p.write(&h, [-5.0, 0.4], 1.1, 0.8, "8080 GAL", LETTERS);
}

fn dome(p: &mut Canvas, c: &Tank) {
    let foot = c.z + c.r;
    let d = p.lay_by(&[DOME], |s| [s.at.y.atan2(s.at.x) * WIDE, s.at.z]);
    let long = PI * WIDE;
    for z in [foot + 1.4, c.lid - 2.2] {
        p.rivets(&d, [-long, z], [long, z], 1.25, 0.2);
    }
    p.joint(&d, [0.0, foot], [0.0, c.lid - 1.5], 0.12);
    p.runs(&d, [[-long, long], [foot - 1.0, c.lid - 1.4]], [22, 20, 19], 0.8, 41.0);
    p.runs(&d, [[-long, long], [foot - 2.0, c.lid - 1.6]], RUST, 0.25, 47.0);
    let l = p.lay_by(&[LID], |s| [s.at.x, s.at.y]);
    for k in 0..24 {
        let (s, co) = (k as f32 / 24.0 * TAU).sin_cos();
        let at = [WIDE * 0.8 * co, WIDE * 0.8 * s];
        p.rivets(&l, at, at, 1.0, 0.22);
    }
    p.over(&l, around(0.0, 0.0, 16.0, 16.0), |d, _, a, b| {
        d.mix([24, 22, 21], 0.6 * ramp((a - 0.6).hypot(b) + 2.0 * NOISE.rough(a, b), 6.0, 3.0))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    #[test]
    fn it_is_closed_and_keeps_to_its_size() {
        for (length, most) in [(98.3, 3100), (118.6, 3100)] {
            let c = Tank::new(length, 49.5);
            let m = shell(&c);
            assert_eq!(closed(&m), Ok(()), "{length}");
            let reach = |k: usize| m.positions.iter().map(|p| p[k].abs()).fold(0.0, f32::max);
            assert!((reach(0) - length * 0.5).abs() < 0.01 && reach(1) < 19.0 && reach(2) < 58.0, "{} {}", reach(1), reach(2));
            assert!(m.positions.iter().all(|p| p[2] > 6.0));
            let drawn = build(length, 49.5).meshes[0].triangles.len();
            assert!(drawn < most, "{length}: {drawn} triangles");
        }
    }
}
