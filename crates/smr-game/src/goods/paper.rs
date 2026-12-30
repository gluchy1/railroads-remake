//! The flat car for paper, after one of the 1940s: walls of planks at both ends
//! that stays hold, and low sides of boards between stakes. On it rolls of newsprint in two layers.
use super::{CHAIN, DECK, Frame, GEAR, IRON, LETTERS, PAINT, RAIL, TIMBER, baked, deck, fresh};
use crate::bake::shapes::{bar, block, grab, plate, rods, turned};
use crate::bake::stuff::{NOISE, chance, ramp};
use crate::bake::{Built, Canvas, Dab, Spot, Wear, alike, cover, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

const SILL: u8 = 10;
const BOARDS: u8 = 11;
const WALL: u8 = 12;
const POST: u8 = 13;
const PAPER: u8 = 20;
const DISC: u8 = 21;

/// The radius of a roll, and how long it is.
const ROLL: [f32; 2] = [7.8, 15.6];
/// How high the sides and the end walls stand on the floor.
const SIDES: f32 = 7.6;
const ENDS: f32 = 24.0;

struct PaperCar {
    f: Frame,
    low: f32,
    /// The inner face of an end wall.
    wall: f32,
    /// The middles of the rolls, along and up.
    rolls: Vec<[f32; 2]>,
}

impl PaperCar {
    fn new(length: f32) -> Self {
        let f = Frame::new(length, 18.4, 17.4, 14.6);
        let wall = f.end - 3.4;
        let step = ROLL[0] * 2.0 + 0.1;
        let n = ((wall * 2.0 - 1.0) / step).floor();
        let mut rolls = Vec::new();
        for row in 0..2 {
            let n = n - row as f32;
            let up = f.top + 0.5 + ROLL[0] + (step * step * 0.75).sqrt() * row as f32;
            rolls.extend((0..n as i32).map(|k| [step * (k as f32 - (n - 1.0) * 0.5), up]));
        }
        Self { f, low: 10.8, wall, rolls }
    }

    fn stakes(&self) -> Vec<f32> {
        let span = self.wall - 0.8;
        let n = (span * 2.0 / 8.4).round();
        (0..=n as i32).map(|k| span * (k as f32 / n * 2.0 - 1.0)).collect()
    }
}

fn shell(c: &PaperCar) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let f = &c.f;
    f.under(m, 7.0);
    let mid = (f.top + c.low) * 0.5;
    let y = f.wide - 0.9;
    for s in [-1.0, 1.0] {
        block(m, vec3(0.0, s * (f.wide - 0.3), mid), vec3(f.end * 2.0, 0.6, f.top - c.low), mark(SILL));
        for z in [c.low + 0.2, f.top] {
            bar(m, vec3(-f.end, s * f.wide, z), vec3(f.end, s * f.wide, z), Vec3::Z, [1.2, 0.4], mark(PAINT));
        }
        block(m, vec3(s * (f.end - 0.3), 0.0, mid), vec3(1.0, f.wide * 2.0, f.top - c.low), mark(SILL));
        block(m, vec3(s * (f.end + 0.4), 0.0, 11.8), vec3(0.8, 6.4, 4.0), alike(PAINT));
        // three boards with a gap between them, on the inside of the stakes
        for k in 0..3 {
            let z = f.top + 0.5 + (k as f32 + 0.5) * (SIDES - 0.4) / 3.0;
            block(m, vec3(0.0, s * (y - 0.45), z), vec3(c.wall * 2.0 - 0.4, 0.6, SIDES / 3.0 - 0.32), mark(BOARDS));
        }
        for x in c.stakes() {
            block(m, vec3(x, s * (y + 0.35), f.top + SIDES * 0.5), vec3(1.0, 1.0, SIDES + 1.0), alike(POST));
            block(m, vec3(x, s * (f.wide + 0.25), f.top - 1.9), vec3(2.0, 0.8, 2.4), alike(PAINT));
        }
        end(m, c, s);
    }
    block(m, vec3(0.0, 0.0, f.top - 0.35), vec3(f.end * 2.0 - 0.6, f.wide * 2.0 - 0.6, 0.7), mark(DECK));
    f.corners(m, c.low, PAINT);
    f.staff(m, 10.0, 11.0);
    mesh
}

/// A wall of planks across the car between two posts that are wider at their foot, with a stay on each
/// side.
fn end(m: &mut Mesh, c: &PaperCar, s: f32) {
    let f = &c.f;
    let top = f.top + ENDS;
    block(m, vec3(s * (c.wall + 0.5), 0.0, (f.top + top) * 0.5), vec3(1.0, f.wide * 2.0 - 1.6, ENDS), mark(WALL));
    bar(m, vec3(s * (c.wall + 0.6), 0.6 - f.wide, top), vec3(s * (c.wall + 0.6), f.wide - 0.6, top), Vec3::Z, [1.8, 0.8], mark(PAINT));
    for y in [-1.0, -0.36, 0.36, 1.0].map(|t| t * (f.wide - 0.9)) {
        let at = |x: f32, z: f32| vec3(s * x, y - 0.35, z);
        let out = c.wall + 0.9;
        let post = [at(out, f.top), at(f.end + 0.1, f.top), at(out + 0.8, top - 0.6), at(out, top - 0.6)];
        plate(m, &post, Vec3::Y * 0.7, alike(POST), alike(POST));
    }
    for t in [-1.0, 1.0] {
        let y = t * (f.wide - 0.1);
        let (a, b) = (vec3(s * (c.wall + 0.4), y, top - 2.4), vec3(s * (c.wall - 12.0), y, f.top - 0.6));
        rods(m, &[a, b], 0.36, mark(RAIL));
        bar(m, a.lerp(b, 0.62), a.lerp(b, 0.76), Vec3::Y, [0.9, 0.9], mark(RAIL));
        block(m, a, vec3(1.6, 0.7, 1.8), alike(PAINT));
        for z in [5.0, 11.0, 17.0] {
            grab(m, vec3(s * (c.wall + 1.0), t * (f.wide - 4.6), f.top + z), Vec3::Y, Vec3::X * s, [4.4, 3.4 - z * 0.12], 0.2, mark(RAIL));
        }
    }
}

fn load(c: &PaperCar) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let [r, long] = ROLL;
    for (k, &[x, z]) in c.rolls.iter().enumerate() {
        for s in [-1.0, 1.0] {
            let slip = 0.5 * chance(k as f32, s + 2.0);
            // rolled up tight, the edge of the wrapping folded over. (Nobody sees where two rolls meet)
            let rings = [(0.0, r), (long - 0.35, r), (long, r - 0.4), (long, 0.0)];
            let from = vec3(x, s * (0.1 + slip), z);
            turned(m, from, Vec3::Y * s, &rings, 16, |i| if i == 2 { mark(DISC) } else { mark(PAPER) });
        }
    }
    // wedges at both ends of each layer, and bands over all
    for s in [-1.0, 1.0] {
        let x = c.rolls.iter().map(|r| r[0]).fold(0.0, f32::max) + 2.0;
        for y in [-9.0, 9.0] {
            let at = |by: f32, z: f32| vec3(s * (x + by), y - 1.2, c.f.top + z);
            plate(m, &[at(2.4, 0.0), at(7.0, 0.0), at(7.0, 4.4)], Vec3::Y * 2.4, alike(TIMBER), alike(TIMBER));
        }
    }
    let n = c.rolls.len() / 2 + 1;
    for y in [-1.0, 1.0].map(|s| s * 8.0) {
        let high = c.rolls[n][1] + r + 0.14;
        let (x0, x1) = (c.rolls[n][0], c.rolls[c.rolls.len() - 1][0]);
        let slope = |s: f32, a: f32| {
            let mid = if s < 0.0 { x0 } else { x1 };
            vec3(mid + s * (r + 0.14) * a.sin(), y, high - (r + 0.14) * (1.0 - a.cos()))
        };
        let line = [
            vec3(-c.wall + 0.4, y, c.f.top + 1.0),
            slope(-1.0, 0.95),
            slope(-1.0, 0.45),
            slope(-1.0, 0.0),
            slope(1.0, 0.0),
            slope(1.0, 0.45),
            slope(1.0, 0.95),
            vec3(c.wall - 0.4, y, c.f.top + 1.0),
        ];
        rods(m, &line, 0.24, mark(CHAIN));
    }
    mesh
}

pub fn build(length: f32) -> Built {
    let c = PaperCar::new(length);
    let fine = |part: u8| match part {
        IRON | GEAR => 0.45,
        RAIL | CHAIN | TIMBER => 0.6,
        DECK => 0.65,
        PAPER => 0.5,
        _ => 1.0,
    };
    baked(vec![shell(&c), load(&c)], &c.f, &fine, |p| paint(p, &c))
}

const OLD: Rgb = [150, 134, 112];

fn paint(p: &mut Canvas, c: &PaperCar) {
    let f = &c.f;
    let own = Wear::default();
    match p.part() {
        SILL | POST => p.wear = Wear { grime: 0.55, dust: 0.35, soot: 0.0, rain: 0.3, edges: 0.6, rust: 0.4, ..own },
        BOARDS | WALL => p.wear = Wear { grime: 0.6, dust: 0.1, soot: 0.0, rain: 0.4, edges: 0.3, rust: 0.1, ..own },
        PAPER | DISC => p.wear = Wear { grime: 0.12, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, ..own },
        _ => {}
    }
    p.all(&[SILL, POST], |d, s| d.paint(s));
    p.all(&[DECK], |d, s| deck(d, s, 14.6));
    p.all(&[BOARDS], |d, s| {
        fresh(d, s, OLD, 40.0);
        let k = (s.at.z - f.top - 0.5) / (SIDES - 0.4) * 3.0;
        d.light(0.84 + 0.34 * chance(k.floor(), s.at.y.signum()));
        let [a, b] = s.flat;
        d.mix([112, 104, 96], 0.6 * NOISE.rough(a * 0.12, b * 0.9));
    });
    p.all(&[WALL], |d, s| {
        fresh(d, s, OLD, 3.2);
        let [a, b] = s.flat;
        d.mix([108, 98, 88], 0.6 * NOISE.rough(a * 0.12 + 9.0, b * 0.7));
    });
    p.all(&[PAPER], |d, s| wrapping(d, s, c));
    p.all(&[DISC], |d, s| disc(d, s, c));
    let w = p.lay(&[SILL]);
    p.rivets(&w, [-f.end + 0.6, c.low + 0.9], [f.end - 0.6, c.low + 0.9], 1.8, 0.18);
    if p.outside() {
        let xs = c.stakes();
        let from = |k: usize| xs[k] + 1.7;
        p.write(&w, [from(1), c.low + 1.2], 1.7, 0.8, "7304", LETTERS);
        p.write(&w, [from(3), c.low + 1.35], 0.95, 0.75, "CAPY 100", LETTERS);
        p.write(&w, [from(5), c.low + 1.35], 0.95, 0.75, "LT WT 49", LETTERS);
    }
    let b = p.lay(&[BOARDS]);
    for x in c.stakes() {
        for k in 0..3 {
            let z = f.top + 0.5 + (k as f32 + 0.5) * (SIDES - 0.4) / 3.0;
            p.rivets(&b, [x - 0.8, z], [x + 0.8, z], 1.6, 0.18);
        }
    }
}

fn of_point(c: &PaperCar, at: Vec3) -> (usize, [f32; 2]) {
    let off = |r: &[f32; 2]| (at.x - r[0]).hypot(at.z - r[1]);
    let (k, r) = c.rolls.iter().enumerate().min_by(|a, b| off(a.1).total_cmp(&off(b.1))).expect("there are rolls");
    (k, *r)
}

/// White newsprint in brown paper: the wrapping shows at both edges of a roll.
fn wrapping(d: &mut Dab, s: &Spot, c: &PaperCar) {
    let (k, _) = of_point(c, s.at);
    let own = chance(k as f32, s.at.y.signum());
    d.painted(s, [222, 214, 196]);
    d.shine = 30.0;
    d.mirror = 0.0;
    d.light(0.9 + 0.12 * own);
    let along = s.at.y.abs();
    // a brown band at each edge, crumpled
    let edge = along.min(ROLL[1] + 0.3 - along);
    let wave = 0.4 * NOISE.at(s.flat[0] * 1.7 + s.flat[1], k as f32);
    d.mix([168, 128, 82], 0.9 * ramp(edge + wave, 2.4, 2.1));
    // where the wrapping ends, glued down
    let seam = (s.at.z * 0.7 + s.at.x + own * 9.0).rem_euclid(23.0);
    d.light(1.0 - 0.2 * ramp((seam - 6.0).abs(), 0.2, 0.05));
    d.light(0.95 + 0.1 * NOISE.rough(s.at.x * 0.3 + along * 0.2, s.at.z * 0.3));
    d.high += 0.1 * NOISE.at(s.at.x * 0.8, along * 0.5 + s.at.z);
}

/// The end of a roll: folds of brown paper around the rim, a white label, the hole of the core.
fn disc(d: &mut Dab, s: &Spot, c: &PaperCar) {
    let (k, [x, z]) = of_point(c, s.at);
    let own = chance(k as f32 + 5.0, s.at.y.signum());
    let (a, b) = ((s.at.x - x) * -s.n.y.signum(), s.at.z - z);
    let (off, turn) = (a.hypot(b), b.atan2(a) + own * 6.0);
    d.painted(s, [184, 142, 92]);
    d.shine = 14.0;
    d.mirror = 0.0;
    d.light(0.9 + 0.14 * own + 0.1 * (NOISE.at(off * 2.6, turn * 0.4) - 0.5));
    let r = ROLL[0];
    // folds
    let fold = (turn * 17.0 + 0.8 * NOISE.at(turn * 4.0, off)).sin();
    let rim = ramp(off / r, 0.62, 0.7);
    d.light(1.0 + 0.06 * fold * rim);
    d.high += 0.1 * fold * rim;
    d.light(1.0 - 0.3 * ramp((off / r - 0.64).abs(), 0.03, 0.005));
    // a printed label below the core
    let (u, v) = (a * own.cos() + b * own.sin(), b * own.cos() - a * own.sin());
    let label = cover([[-3.0, 3.0], [-4.7, -2.0]], u, v, 0.12);
    d.mix([228, 222, 206], label);
    let line = cover([[-2.5, 2.5], [-2.95, -2.4]], u, v, 0.12) + 0.6 * cover([[-2.5, 1.2], [-4.2, -3.6]], u, v, 0.12);
    d.mix([48, 66, 104], 0.85 * line);
    d.mix([120, 92, 62], ramp(off, 1.75, 1.6));
    d.mix([22, 19, 17], ramp(off, 1.25, 1.1));
    d.high -= 0.6 * ramp(off, 1.3, 1.0);
}
