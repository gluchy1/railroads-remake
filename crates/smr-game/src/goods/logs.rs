//! The log car, after one of 1917: a flat car with
//! four pairs of heavy stakes, each with a bent foot that keeps the logs off it. On it six logs.
use super::{CHAIN, Frame, GEAR, IRON, LETTERS, PAINT, RAIL, baked, skin};
use crate::bake::shapes::{bar, block, plate, rods};
use crate::bake::stuff::{NOISE, chance, ramp};
use crate::bake::{Built, Canvas, Dab, Spot, Wear, alike, mark};
use crate::wagon_model::Mesh;
use macroquad::math::{Vec3, vec3};
use std::f32::consts::TAU;

const SILL: u8 = 10;
const FLOOR: u8 = 11;
const STAKE: u8 = 12;
/// The bark of the first log, that of the others follows; then the same for their ends.
const BARK: u8 = 20;
const CUT: u8 = 30;

pub(crate) struct Log {
    /// Its middle line from end to end, and how thick it is at both.
    pub from: Vec3,
    pub to: Vec3,
    pub r: [f32; 2],
    pub seed: f32,
}

struct LogCar {
    f: Frame,
    low: f32,
    logs: Vec<Log>,
}

const BUNK: f32 = 2.2;
const STAKE_HIGH: f32 = 19.0;

impl LogCar {
    fn new(length: f32) -> Self {
        let f = Frame::new(length, 18.5, 17.2, 14.6);
        let long = f.end - 1.6;
        let base = f.top + BUNK;
        // across, up, thickness at both ends, how much it is shorter there
        let rows = [
            [-10.2, 5.2, 5.2, 4.5, 0.6, 3.4],
            [0.2, 4.7, 4.3, 4.8, 3.0, 1.2],
            [10.2, 5.1, 4.6, 5.2, 1.6, 0.4],
            [-5.4, 13.4, 4.2, 4.9, 2.4, 2.0],
            [5.0, 13.6, 5.1, 4.4, 0.2, 4.6],
            [-0.6, 21.4, 4.0, 3.5, 4.2, 6.0],
        ];
        let logs = rows.iter().enumerate().map(|(k, &[y, z, a, b, short, other])| Log {
            from: vec3(-long + short, y, base + z),
            to: vec3(long - other, y + 0.5 * (chance(k as f32, 4.0) - 0.5), base + z),
            r: [a, b],
            seed: k as f32 * 13.0 + 2.0,
        });
        Self { logs: logs.collect(), low: 10.3, f }
    }

    fn stakes(&self) -> Vec<f32> {
        let n = if self.f.half > 57.0 { 5 } else { 4 };
        let span = self.f.end - 10.0;
        (0..n).map(|k| span * (k as f32 / (n - 1) as f32 * 2.0 - 1.0)).collect()
    }
}

fn shell(c: &LogCar) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let f = &c.f;
    f.under(m, 7.6);
    let mid = (f.top + c.low) * 0.5;
    for s in [-1.0, 1.0] {
        block(m, vec3(0.0, s * (f.wide - 0.35), mid), vec3(f.end * 2.0, 0.7, f.top - c.low), mark(SILL));
        for z in [c.low + 0.2, f.top - 0.1] {
            bar(m, vec3(-f.end, s * (f.wide + 0.1), z), vec3(f.end, s * (f.wide + 0.1), z), Vec3::Z, [1.3, 0.4], mark(PAINT));
        }
        block(m, vec3(s * (f.end - 0.3), 0.0, mid), vec3(1.0, f.wide * 2.0, f.top - c.low), mark(SILL));
        block(m, vec3(s * (f.end + 0.4), 0.0, 11.8), vec3(0.8, 6.4, 4.2), alike(PAINT));
        for x in c.stakes() {
            stake(m, c, x, s);
        }
    }
    block(m, vec3(0.0, 0.0, f.top - 0.35), vec3(f.end * 2.0 - 0.6, f.wide * 2.0 - 0.6, 0.7), mark(FLOOR));
    for x in c.stakes() {
        // the beam the logs lie on
        bar(m, vec3(x, -f.wide, f.top + BUNK * 0.5), vec3(x, f.wide, f.top + BUNK * 0.5), Vec3::Z, [2.6, BUNK], alike(STAKE));
    }
    f.corners(m, c.low, PAINT);
    f.staff(m, 12.4, 9.0);
    mesh
}

fn stake(m: &mut Mesh, c: &LogCar, x: f32, s: f32) {
    let f = &c.f;
    let at = |y: f32, z: f32| vec3(x, s * y, f.top + z);
    // the post, leaning in a little, in two parts bolted together
    bar(m, at(f.wide - 0.6, -0.4), at(f.wide - 1.6, STAKE_HIGH * 0.7), Vec3::X, [2.0, 2.1], alike(STAKE));
    bar(m, at(f.wide - 1.5, STAKE_HIGH * 0.62), at(f.wide - 2.0, STAKE_HIGH), Vec3::X, [1.7, 1.6], alike(STAKE));
    // its foot goes in and down
    let foot = [at(f.wide - 1.6, 10.4), at(f.wide - 3.4, 7.0), at(f.wide - 5.0, BUNK), at(f.wide - 1.6, BUNK)];
    plate(m, &foot.map(|p| p - Vec3::X * 0.55), Vec3::X * 1.1, alike(STAKE), alike(STAKE));
    // the pocket it stands in
    block(m, at(f.wide + 0.3, -2.0), vec3(3.4, 0.7, 3.4), alike(STAKE));
    for z in [2.4, 10.6] {
        rods(m, &[at(f.wide - 2.6, z), at(f.wide + 0.7, z)], 0.42, alike(RAIL));
    }
}

/// `sides`: how many faces it has around it. `parts`: its bark and its ends.
pub(crate) fn log(m: &mut Mesh, l: &Log, sides: usize, parts: [u8; 2]) {
    // knots and flat places, and it is never quite straight
    let ring = |k: usize| {
        let t = [0.0, 0.03, 0.2, 0.42, 0.63, 0.84, 0.97, 1.0][k];
        let mid = l.from.lerp(l.to, t);
        let bend = 0.8 * NOISE.at(t * 2.2 + l.seed, l.seed) - 0.4;
        let r = l.r[0] + (l.r[1] - l.r[0]) * t;
        let round = |i: usize| {
            let a = TAU * i as f32 / sides as f32;
            let (sin, cos) = a.sin_cos();
            let own = r * (0.93 + 0.14 * NOISE.at(cos * 1.3 + l.seed * 3.0 + t * 5.0, sin * 1.3 + l.seed));
            // the bark is gone at the very ends
            let own = if k == 0 || k == 7 { own * 0.965 } else { own };
            mid + vec3(0.0, cos * own + bend, sin * own + bend * 0.4)
        };
        (0..sides).map(round).collect::<Vec<_>>()
    };
    let rings: Vec<_> = (0..8).map(ring).collect();
    skin(m, &rings, |_, _| mark(parts[0]), mark(parts[1]));
}

fn load(c: &LogCar) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let f = &c.f;
    for (k, l) in c.logs.iter().enumerate() {
        log(m, l, 14, [BARK + k as u8, CUT + k as u8]);
    }
    let xs = c.stakes();
    let base = f.top + BUNK;
    for x in [(xs[0] + xs[1]) * 0.5, (xs[xs.len() - 1] + xs[xs.len() - 2]) * 0.5] {
        // a chain from the floor around the whole heap
        let half = [(f.wide - 0.2, f.top), (15.5, base + 6.0), (10.6, base + 15.8), (3.6, base + 24.6)];
        let over: Vec<Vec3> = half.iter().map(|&(y, z)| vec3(x, -y, z)).chain(half.iter().rev().map(|&(y, z)| vec3(x, y, z))).collect();
        rods(m, &over, 0.36, mark(CHAIN));
        bar(m, vec3(x, 16.7, base + 0.4), vec3(x, 15.9, base + 4.4), Vec3::X, [1.0, 1.0], mark(CHAIN));
    }
    mesh
}

pub fn build(length: f32) -> Built {
    let c = LogCar::new(length);
    let fine = |part: u8| match part {
        IRON | GEAR => 0.45,
        RAIL | CHAIN => 0.6,
        FLOOR => 0.7,
        BARK..CUT => 0.75,
        _ => 1.0,
    };
    baked(vec![shell(&c), load(&c)], &c.f, &fine, |p| paint(p, &c))
}

/// Furrowed bark: plates longer along the log than across it, dark between them. `a` goes along the log
/// and `b` around it.
pub(crate) fn bark(d: &mut Dab, s: &Spot, l: &Log) {
    let t = ((s.at.x - l.from.x) / (l.to.x - l.from.x)).clamp(0.0, 1.0);
    let mid = l.from.lerp(l.to, t);
    let turn = (s.at.y - mid.y).atan2(s.at.z - mid.z);
    // (all noise comes around to itself)
    let (sin, cos) = turn.sin_cos();
    let (a, seed) = (s.at.x, l.seed);
    let around = |fine: f32, long: f32, more: f32| {
        let b = turn / TAU * fine + seed + more;
        let u = (turn / TAU + 0.5) * 6.0;
        let (one, other) = (NOISE.at(a * long + seed * 3.0, b), NOISE.at(a * long + seed * 3.0, b + fine));
        let k = ramp(u, 0.0, 1.0);
        one * k + other * (1.0 - k)
    };
    let wave = 0.9 * NOISE.at(a * 0.08 + seed, cos * 1.6 + sin);
    let plate = around(26.0, 0.07, wave);
    let small = around(62.0, 0.15, wave * 2.0 + 7.0);
    let fine = around(130.0, 0.5, 3.0);
    let high = plate * 0.36 + small * 0.4 + fine * 0.24;
    let furrow = ramp(high, 0.5, 0.34);
    d.painted(s, [138, 115, 92]);
    d.light(0.78 + 0.34 * high + 0.08 * (NOISE.rough(a * 0.12 + seed, sin * 2.0) - 0.5));
    d.mix([56, 44, 36], 0.34 * furrow);
    // grey where the weather got at it, red where a plate broke off
    d.mix([146, 134, 118], 0.4 * ramp(NOISE.rough(a * 0.1 + seed, sin * 1.5 + 4.0), 0.45, 0.7) * (1.0 - furrow));
    d.mix([142, 90, 58], 0.5 * ramp(NOISE.rough(a * 0.25 + seed * 5.0, cos * 3.0 + sin * 2.0), 0.7, 0.78));
    d.high = 0.7 * ramp(high, 0.34, 0.6);
    d.shine = 20.0;
    d.mirror = 0.0;
}

/// Year rings around the heart, a crack or two, the bark around it all.
pub(crate) fn cut(d: &mut Dab, s: &Spot, l: &Log) {
    let front = s.n.x > 0.0;
    let (mid, r) = if front { (l.to, l.r[1]) } else { (l.from, l.r[0]) };
    let (y, z) = (s.at.y - mid.y + 0.5, s.at.z - mid.z - 0.3);
    let turn = z.atan2(y);
    let off = y.hypot(z) * (1.0 + 0.05 * (turn * 3.0 + l.seed).sin());
    d.painted(s, [212, 172, 112]);
    d.mix([178, 118, 66], 0.75 * ramp(off / r, 0.66, 0.5));
    let ring = NOISE.at(off * 3.4 + l.seed, turn * 0.6 + 4.0);
    d.light(0.84 + 0.28 * ring);
    let grain = NOISE.at(y * 6.0 + l.seed, z * 6.0);
    d.light(0.94 + 0.12 * grain);
    for (k, long) in [(0.0, 0.8), (2.3, 0.55), (4.1, 0.65)] {
        let way = k + l.seed;
        let across = (y * way.sin() - z * way.cos()).abs();
        let along = y * way.cos() + z * way.sin();
        d.mix([84, 54, 34], 0.8 * ramp(across, 0.2 * (1.0 - along / (r * long)), 0.0) * ramp(along, 0.0, 0.3));
    }
    d.mix([62, 44, 33], ramp(off / r, 0.88, 0.93));
    d.shine = 22.0;
    d.mirror = 0.0;
}

fn paint(p: &mut Canvas, c: &LogCar) {
    let f = &c.f;
    let own = Wear::default();
    match p.part() {
        SILL | STAKE => p.wear = Wear { grime: 0.6, dust: 0.35, soot: 0.0, rain: 0.35, edges: 0.7, rust: 0.45, ..own },
        FLOOR => p.wear = Wear { grime: 0.6, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.4, rust: 0.1, ..own },
        BARK.. => p.wear = Wear { grime: 0.15, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, ..own },
        _ => {}
    }
    p.all(&[SILL, STAKE], |d, s| d.paint(s));
    p.all(&[FLOOR], |d, s| {
        super::deck(d, s, 15.2);
        let [a, b] = s.flat;
        // bits of bark everywhere
        d.mix([70, 50, 36], 0.5 * ramp(NOISE.rough(a * 0.5, b * 0.7), 0.6, 0.72));
    });
    for (k, l) in c.logs.iter().enumerate() {
        p.all(&[BARK + k as u8], |d, s| bark(d, s, l));
        p.all(&[CUT + k as u8], |d, s| cut(d, s, l));
    }
    let w = p.lay(&[SILL]);
    p.rivets(&w, [-f.end + 0.6, f.top - 0.8], [f.end - 0.6, f.top - 0.8], 2.2, 0.2);
    p.rivets(&w, [-f.end + 0.6, c.low + 0.9], [f.end - 0.6, c.low + 0.9], 2.2, 0.2);
    let xs = c.stakes();
    for &x in &xs {
        for by in [-2.4, 2.4] {
            p.rivets(&w, [x + by, c.low + 1.0], [x + by, f.top - 1.0], 1.2, 0.22);
        }
    }
    if p.outside() {
        let mid = |k: usize| (xs[k] + xs[k + 1]) * 0.5;
        p.write(&w, [mid(xs.len() - 2) - 5.0, c.low + 1.25], 1.9, 1.0, "2846", LETTERS);
        p.write(&w, [mid(0) - 7.4, c.low + 2.2], 0.9, 0.85, "CAPY 80000", LETTERS);
        p.write(&w, [mid(0) - 7.4, c.low + 0.95], 0.9, 0.85, "LT WT 33600", LETTERS);
        p.write(&w, [mid(0) + 3.6, c.low + 0.95], 0.9, 0.85, "LENGTH 41 FT", LETTERS);
    }
}
