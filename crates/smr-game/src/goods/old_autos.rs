//! Motor cars before 1950, after flat cars in Seattle about 1915: a frame of timber stands in the pockets
//! of a flat car and carries a second floor. On both stand upright motor cars of the twenties, of no make.
use super::autos::enamel;
use super::steel::{self, Flat};
use super::{CHAIN, DECK, GEAR, IRON, RAIL, TIMBER, baked, skin, stub};
use crate::bake::shapes::{bar, block, plate, rods};
use crate::bake::stuff::{NOISE, ramp};
use crate::bake::{Built, Canvas, Dab, Spot, Wear, alike, cover, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};
use std::f32::consts::TAU;

/// The body of the first motor car, that of the others follows.
const BODY: u8 = 30;
const WING: u8 = 40;
const WHEEL: u8 = 41;
const NICKEL: u8 = 42;
const TOP: u8 = 43;
const LAMP: u8 = 44;

/// The top of the upper floor over the lower one.
const UP: f32 = 19.8;
/// From the middle of a motor car to its axles, how thick its wheels are and where they stand.
const AXLES: [f32; 2] = [-12.6, 12.8];
const TYRE: f32 = 4.3;

struct Auto {
    at: Vec3,
    way: f32,
    colour: Rgb,
    /// A tourer with its hood up instead of a saloon.
    open: bool,
}

struct Car {
    flat: Flat,
    autos: Vec<Auto>,
}

impl Car {
    fn new(length: f32) -> Self {
        let mut flat = Flat::new(length, 18.4, "40927");
        flat.pitch = 12.4;
        let step = (flat.f.end - 20.4).min(26.0);
        let auto = |x: f32, up: bool, way: f32, colour: Rgb, open: bool| {
            let z = flat.f.top + if up { UP } else { 0.0 };
            Auto { at: vec3(x, 0.0, z), way, colour, open }
        };
        let autos = vec![
            auto(-step, false, 1.0, [34, 98, 66], false),
            auto(step, false, 1.0, [30, 30, 32], false),
            auto(-step + 0.6, true, 1.0, [176, 30, 26], false),
            auto(step - 0.4, true, 1.0, [66, 120, 170], true),
        ];
        Self { flat, autos }
    }

    /// Where the posts stand.
    fn posts(&self) -> Vec<f32> {
        let p = self.flat.pockets();
        let n = p.len();
        vec![p[0], p[n / 3], p[n - 1 - n / 3], p[n - 1]]
    }
}

/// The posts, beams along the sides, joists, and planks for the wheels.
fn timber(m: &mut Mesh, c: &Car) {
    let f = &c.flat.f;
    let (y, top) = (f.wide + 0.4, f.top + UP);
    let xs = c.posts();
    let end = xs[xs.len() - 1] + 1.6;
    for s in [-1.0, 1.0] {
        for &x in &xs {
            block(m, vec3(x, s * y, f.top + UP * 0.5 - 2.2), vec3(1.9, 1.5, UP + 0.6), alike(TIMBER));
        }
        bar(m, vec3(-end, s * y, top - 2.4), vec3(end, s * y, top - 2.4), Vec3::Z, [1.7, 2.0], mark(TIMBER));
        for (a, b) in [(xs[0], xs[1]), (xs[3], xs[2])] {
            // a stay in the outer bays, bolted on outside
            let t = (b - a).signum();
            let low = vec3(a + t * 0.6, s * (y + 1.0), f.top + 1.0);
            let high = vec3(a + t * 10.6, s * (y + 1.0), top - 2.6);
            bar(m, low, high, Vec3::Y, [1.5, 0.6], alike(TIMBER));
        }
        for by in [4.6, 7.4, 10.2] {
            bar(m, vec3(-end - 1.0, s * by, top - 0.3), vec3(end + 1.0, s * by, top - 0.3), Vec3::Z, [2.6, 0.6], mark(TIMBER));
        }
    }
    let n = (end / 9.0).round() as i32;
    for k in -n..=n {
        let x = (end - 0.8) * k as f32 / n as f32;
        bar(m, vec3(x, -y - 0.6, top - 1.0), vec3(x, y + 0.6, top - 1.0), Vec3::Z, [1.5, 1.2], alike(TIMBER));
    }
}

/// A bent sheet over a wheel: along, up. It is as wide as `side` says.
fn wing(m: &mut Mesh, at: &impl Fn(f32, f32, f32) -> Vec3, path: &[(f32, f32)], side: [f32; 2]) {
    let rings: Vec<Vec<Vec3>> = path
        .iter()
        .enumerate()
        .map(|(k, &(x, z))| {
            // its outer edge hangs down a little
            let (a, b) = (path[k.saturating_sub(1)], path[(k + 1).min(path.len() - 1)]);
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            let long = dx.hypot(dz);
            let up = |by: f32| (x - dz / long * by, z + dx / long * by);
            let mut ring = [(side[0], 0.0), (side[1], -0.7), (side[1], -0.1), (side[0], 0.6)].map(|(y, by)| at(up(by).0, y, up(by).1));
            // (it goes round the other way on the other side)
            if side[1] < 0.0 {
                ring.reverse();
            }
            ring.to_vec()
        })
        .collect();
    skin(m, &rings, |_, _| mark(WING), mark(WING));
}

fn auto(m: &mut Mesh, a: &Auto, k: u8) {
    let at = |x: f32, y: f32, z: f32| a.at + vec3(x * a.way, y * a.way, z);
    let part = mark(BODY + k);
    let ring = |x: f32, half: &[(f32, f32)]| -> Vec<Vec3> {
        let right = half.iter().rev().filter(|p| p.0 > 0.0).map(|p| (-p.0, p.1));
        half.iter().copied().chain(right).map(|(y, z)| at(x, y, z)).collect()
    };
    // the bonnet, narrower to the radiator
    let bonnet = |x: f32, t: f32| {
        ring(x, &[(5.4 - 1.9 * t, 5.4), (6.2 - 2.4 * t, 11.0 - 0.6 * t), (4.6 - 1.7 * t, 12.6 - 0.6 * t), (0.0, 13.2 - 0.6 * t)])
    };
    skin(m, &[bonnet(3.6, 0.0), bonnet(15.4, 1.0)], |_, _| part, part);
    // the body and over it the cab, nearly a box
    let cab = |x: f32, wide: f32, high: f32| {
        let high = if a.open { 12.4 } else { high };
        let roof = if a.open { [(6.6, 12.0), (6.0, 12.4)] } else { [(6.5, high - 1.0), (5.4, high - 0.2)] };
        ring(
            x,
            &[
                (6.0 * wide, 5.2),
                (7.0 * wide, 9.0),
                (7.0 * wide, 11.6),
                (roof[0].0 * wide, roof[0].1),
                (roof[1].0 * wide, roof[1].1),
                (0.0, high),
            ],
        )
    };
    skin(
        m,
        &[cab(-17.4, 0.9, 16.8), cab(-16.4, 1.0, 17.8), cab(-6.0, 1.0, 18.3), cab(4.4, 1.0, 18.0)],
        |_, k| if !a.open && (3..=6).contains(&k) { mark(TOP) } else { part },
        part,
    );
    if a.open {
        // the hood on its bows, and the windscreen
        let hood = |x: f32, high: f32, wide: f32| {
            ring(x, &[(6.8 * wide, high - 1.8), (6.8 * wide, high - 1.2), (5.0 * wide, high - 0.2), (0.0, high)])
        };
        skin(
            m,
            &[hood(-17.8, 15.4, 0.94), hood(-15.6, 17.6, 1.0), hood(-5.0, 18.2, 1.0), hood(4.8, 17.4, 0.98)],
            |_, _| mark(TOP),
            mark(TOP),
        );
        for s in [-1.0, 1.0] {
            for (x, foot) in [(4.0, 11.6), (-5.6, 12.0), (-15.4, 12.0)] {
                rods(m, &[at(x, s * 6.4, foot), at(x, s * 6.5, 16.6)], 0.22, alike(NICKEL));
            }
        }
        for (z, by) in [(12.6, 0.4), (16.2, 0.4)] {
            bar(m, at(4.2, -6.3, z), at(4.2, 6.3, z), Vec3::Z, [0.4, by], alike(NICKEL));
        }
    } else {
        // a visor over the windscreen
        plate(
            m,
            &[at(4.2, -6.2, 17.2), at(4.2, 6.2, 17.2), at(6.0, 6.0, 16.4), at(6.0, -6.0, 16.4)],
            Vec3::Z * 0.4,
            alike(TOP),
            alike(TOP),
        );
    }
    block(m, at(15.8, 0.0, 9.0), vec3(1.1, 7.8, 7.6), alike(NICKEL));
    for s in [-1.0, 1.0] {
        for x in AXLES {
            stub(m, at(x, s * 7.0, TYRE), at(x, s * 8.3, TYRE), TYRE, 12, WHEEL);
        }
        let side = [s * 5.6, s * 9.2];
        wing(m, &at, &[(6.4, 4.7), (9.6, 8.2), (12.6, 9.8), (15.8, 9.0), (17.8, 6.2)], side);
        wing(m, &at, &[(-6.0, 4.7), (-9.0, 8.8), (-12.6, 9.8), (-15.8, 8.4), (-17.4, 5.4)], side);
        // the board between them to step on
        block(m, at(0.2, s * 7.5, 4.6), vec3(12.8, 3.4, 0.5), alike(WING));
        stub(m, at(15.6, s * 5.3, 10.6), at(17.8, s * 5.3, 10.6), 1.6, 8, LAMP);
    }
    rods(m, &[at(16.4, -5.3, 9.0), at(16.4, 5.3, 9.0)], 0.3, alike(NICKEL));
    bar(m, at(19.4, -7.6, 5.0), at(19.4, 7.6, 5.0), Vec3::Z, [0.4, 1.0], alike(NICKEL));
    for y in [-3.4, 3.4] {
        bar(m, at(19.4, y, 5.0), at(-18.0, y, 4.6), Vec3::Z, [0.8, 0.9], alike(WING));
    }
    // the spare wheel
    stub(m, at(-17.2, 0.0, 9.0), at(-18.9, 0.0, 9.0), 4.0, 12, WHEEL);
}

fn load(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    for (k, a) in c.autos.iter().enumerate() {
        auto(m, a, k as u8);
        // chocks before and behind
        for x in [AXLES[0] - 5.0, AXLES[1] + 5.0] {
            block(m, a.at + vec3(x * a.way, 0.0, 0.7), vec3(1.6, 19.0, 1.4), alike(TIMBER));
        }
    }
    mesh
}

pub fn build(length: f32) -> Built {
    let c = Car::new(length);
    let mut car = steel::shell(&c.flat);
    timber(&mut car, &c);
    let fine = |part: u8| match part {
        IRON | GEAR => 0.45,
        RAIL | CHAIN => 0.6,
        TIMBER | DECK => 0.6,
        WING | TOP => 0.8,
        _ => 1.0,
    };
    baked(vec![car, load(&c)], &c.flat.f, &fine, |p| paint(p, &c))
}

fn paint(p: &mut Canvas, c: &Car) {
    steel::paint(p, &c.flat);
    if p.part() >= BODY {
        p.wear = Wear { grime: 0.12, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, shade: 0.85, ..Wear::default() };
    }
    for (k, a) in c.autos.iter().enumerate() {
        p.all(&[BODY + k as u8], |d, s| body(d, s, a));
    }
    p.all(&[WING], |d, s| enamel(d, s, [24, 24, 26]));
    p.all(&[NICKEL], |d, s| {
        d.stainless(s);
        d.light(1.2);
        d.mirror = 120.0;
        // the core of the radiator
        if s.n.x.abs() > 0.8 && s.at.y.abs() < 3.3 && s.at.y.abs() > 0.0 {
            let up = (s.at.z - c.flat.f.top).rem_euclid(UP);
            let core = cover([[-3.1, 3.1], [5.9, 11.8]], s.at.y, up, 0.1);
            let bars = ((s.at.y * 2.2).fract().abs() - 0.5).abs() * 2.0;
            d.mix([26, 26, 28], core * (0.6 + 0.4 * bars));
            d.dull(0.7 * core);
        }
    });
    p.all(&[TOP], |d, s| {
        d.canvas(s, [158, 142, 112]);
        d.light(0.9 + 0.12 * NOISE.rough(s.at.x * 0.4, s.at.y * 0.4));
    });
    p.all(&[LAMP], |d, s| {
        if s.n.x.abs() > 0.8 {
            d.painted(s, [226, 226, 214]);
        } else {
            d.stainless(s);
        }
        d.mirror = 90.0;
    });
    p.all(&[WHEEL], |d, s| wheel(d, s, c));
}

/// Doors and windows of a saloon, a line along the belt.
fn body(d: &mut Dab, s: &Spot, a: &Auto) {
    enamel(d, s, a.colour);
    d.mirror = 60.0;
    let p = s.at - a.at;
    let (x, y, z) = (p.x * a.way, p.y * a.way, p.z);
    let side = ramp(s.n.y.abs(), 0.5, 0.7);
    let line = |v: f32| ramp(v.abs(), 0.17, 0.06);
    if x < 4.4 {
        d.mix([218, 200, 150], 0.85 * side * line((z - 11.7) * 0.8));
        for door in [-14.6, -6.0, 3.2] {
            d.light(1.0 - 0.5 * side * line(x - door) * ramp(z, 5.6, 5.8));
        }
        for door in [-7.6, 1.6] {
            d.mix([210, 212, 210], side * cover([[door, door + 1.2], [10.2, 10.7]], x, z, 0.1));
        }
    } else {
        // slits in the side of the bonnet let the heat out
        let slit = ((x * 0.9).fract().abs() - 0.5).abs();
        d.light(1.0 - 0.5 * side * ramp(slit, 0.16, 0.08) * cover([[6.0, 13.6], [7.2, 9.6]], x, z, 0.1));
        d.light(1.0 - 0.4 * line(z - 10.9) * side);
    }
    if a.open {
        // dark seats inside
        d.mix([44, 32, 26], ramp(s.n.z, 0.8, 0.9) * ramp(x, 3.4, 3.0) * ramp(y.abs(), 6.0, 5.7));
        return;
    }
    let inside = if side > 0.5 {
        let span = |from: f32, to: f32| (x - from).min(to - x);
        (z - 12.4).min(16.4 - z).min(span(-15.4, -11.6).max(span(-10.6, -6.6)).max(span(-5.4, 2.6)))
    } else if s.n.x * a.way > 0.8 && x > 3.0 {
        (z - 12.6).min(16.8 - z).min(5.6 - y.abs())
    } else if s.n.x * a.way < -0.8 && x < -16.0 {
        (z - 13.2).min(15.8 - z).min(3.2 - y.abs())
    } else {
        -9.0
    };
    d.mix([20, 20, 22], 0.8 * ramp(inside, -0.4, -0.3));
    let glass = ramp(inside, -0.08, 0.08);
    if glass > 0.0 {
        let sky = 0.8 * ramp(z, 12.8, 16.4);
        let pane = Vec3::new(36.0, 44.0, 50.0).lerp(Vec3::new(156.0, 180.0, 194.0), sky);
        d.rgb = d.rgb * (1.0 - glass) + pane * glass;
        d.mirror = d.mirror * (1.0 - glass) + 120.0 * glass;
    }
}

/// Spokes of pale wood in a black tyre.
fn wheel(d: &mut Dab, s: &Spot, c: &Car) {
    d.rubber(s);
    let spare = s.n.x.abs() > 0.8;
    if s.n.y.abs() < 0.8 && !spare {
        return;
    }
    let near = |a: &Auto| {
        let p = s.at - a.at;
        if spare {
            [(p.y).hypot(p.z - 9.0), p.y.atan2(p.z - 9.0)]
        } else {
            let [x, z] = AXLES
                .map(|w| [p.x * a.way - w, p.z - TYRE])
                .into_iter()
                .min_by(|a, b| a[0].abs().total_cmp(&b[0].abs()))
                .unwrap_or_default();
            [x.hypot(z), x.atan2(z)]
        }
    };
    let [off, turn] = c.autos.iter().map(near).min_by(|a, b| a[0].total_cmp(&b[0])).unwrap_or_default();
    let spoke = ((turn / TAU * 12.0).rem_euclid(1.0) - 0.5).abs() * TAU / 12.0 * off;
    let inner = ramp(off, 3.1, 3.0);
    d.mix([12, 12, 12], inner);
    let wood = inner * ramp(spoke, 0.42, 0.28);
    d.mix([222, 190, 128], wood);
    d.mix([222, 190, 128], ramp((off - 2.95).abs(), 0.3, 0.2));
    d.high += 0.3 * wood;
    d.mix([196, 198, 198], ramp(off, 0.95, 0.85));
}
