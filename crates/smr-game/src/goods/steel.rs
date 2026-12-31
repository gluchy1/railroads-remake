//! The flat car for steel, after those of a large railroad of the East: riveted sides with a deep
//! belly, pressed pockets for stakes, a floor of boards. On it rolled beams on timbers, under chains.
use super::{CHAIN, DECK, Frame, IRON, LETTERS, PAINT, RAIL, TIMBER, baked, deck};
use crate::bake::shapes::{bar, block, plate, rods};
use crate::bake::stuff::{NOISE, RUST, chance, ramp};
use crate::bake::{Built, Canvas, Dab, Spot, Wear, alike, mark};
use crate::wagon_model::Mesh;
use macroquad::math::{Vec3, vec3};

const SILL: u8 = 10;
const POCKET: u8 = 11;
const BEAM: u8 = 20;
const WEB: u8 = 21;
const CUT: u8 = 22;

/// How high a beam is, how wide its flanges are, and how thick they and the web are.
const HIGH: f32 = 7.0;
const FLANGE: f32 = 5.8;
const THICK: [f32; 2] = [0.8, 0.7];

pub(super) struct Flat {
    pub f: Frame,
    /// Where the belly begins and where it is deep, and the lower edge at the ends and there.
    slope: [f32; 2],
    low: [f32; 2],
    number: &'static str,
    /// From one pocket to the next.
    pub pitch: f32,
}

impl Flat {
    /// `bogie`: from its end to the middle of a bogie.
    pub fn new(length: f32, bogie: f32, number: &'static str) -> Self {
        let f = Frame::new(length, bogie, 17.4, 14.4);
        let slope = [f.pin - 9.5, f.pin - 17.5];
        Self { f, slope, low: [10.2, 6.7], number, pitch: 7.4 }
    }

    pub fn pockets(&self) -> Vec<f32> {
        let span = self.f.end - 6.0;
        let n = (span * 2.0 / self.pitch).round() as i32;
        (0..=n).map(|k| span * (k as f32 / n as f32 * 2.0 - 1.0)).collect()
    }

    /// The pockets with a stake in them. The load is tied down next to them.
    fn stakes(&self) -> Vec<f32> {
        let p = self.pockets();
        let n = p.len();
        let k = n / 3;
        if n > 13 { vec![p[1], p[k], p[n - 1 - k], p[n - 2]] } else { vec![p[1], p[n / 2], p[n - 2]] }
    }
}

pub(super) fn shell(c: &Flat) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let f = &c.f;
    f.under(m, 7.4);
    let ([x0, x1], [z0, z1]) = (c.slope, c.low);
    let top = f.top + 0.15;
    for s in [-1.0, 1.0] {
        let at = |x: f32, z: f32| vec3(x, s * (f.wide - 0.7), z);
        for side in [
            vec![(-f.end, top), (-x0, top), (-x0, z0), (-f.end, z0)],
            vec![(-x0, top), (x0, top), (x0, z0), (x1, z1), (-x1, z1), (-x0, z0)],
            vec![(x0, top), (f.end, top), (f.end, z0), (x0, z0)],
        ] {
            let side: Vec<Vec3> = side.iter().map(|&(x, z)| at(x, z)).collect();
            plate(m, &side, Vec3::Y * s * 0.7, mark(SILL), mark(SILL));
        }
        // angles along its edges
        let line = [(-f.end, z0), (-x0, z0), (-x1, z1), (x1, z1), (x0, z0), (f.end, z0)];
        for l in line.windows(2) {
            let at = |(x, z): (f32, f32)| vec3(x, s * (f.wide + 0.2), z + 0.2);
            bar(m, at(l[0]), at(l[1]), Vec3::Z, [1.3, 0.4], mark(PAINT));
        }
        bar(m, vec3(-f.end, s * (f.wide - 0.1), top), vec3(f.end, s * (f.wide - 0.1), top), Vec3::Z, [1.3, 0.4], mark(PAINT));
        for x in c.pockets() {
            let at = |x: f32, z: f32| vec3(x, s * (f.wide - 0.1), z);
            let outline = [
                at(x - 0.85, top - 3.1),
                at(x + 0.85, top - 3.1),
                at(x + 1.25, top - 2.5),
                at(x + 1.25, top - 0.5),
                at(x - 1.25, top - 0.5),
                at(x - 1.25, top - 2.5),
            ];
            plate(m, &outline.map(|p| p + Vec3::Y * s * 1.1), Vec3::Y * s * 0.45, alike(POCKET), alike(POCKET));
            for by in [-1.1, 1.1] {
                block(m, at(x + by, top - 1.6) + Vec3::Y * s * 0.6, vec3(0.4, 1.4, 2.2), alike(POCKET));
            }
        }
        for t in [-1.0, 1.0] {
            block(m, vec3(t * f.pin, s * (f.wide + 0.15), (top + z0) * 0.5), vec3(1.0, 0.5, top - z0), alike(PAINT));
        }
        block(m, vec3(s * (f.end - 0.1), 0.0, (top + z0) * 0.5), vec3(1.0, f.wide * 2.0, top - z0), mark(SILL));
        bar(m, vec3(s * f.end, -f.wide, top), vec3(s * f.end, f.wide, top), Vec3::Z, [1.5, 0.4], mark(PAINT));
        block(m, vec3(s * (f.end + 0.6), 0.0, 11.6), vec3(0.8, 6.0, 4.0), alike(PAINT));
    }
    block(m, vec3(0.0, 0.0, f.top - 0.4), vec3(f.end * 2.0 - 1.0, f.wide * 2.0 - 1.3, 0.8), mark(DECK));
    f.corners(m, z0, PAINT);
    f.staff(m, 11.0, 13.0);
    mesh
}

/// A beam from `x0` to `x1` whose lower flange lies on `z`.
fn beam(m: &mut Mesh, [x0, x1]: [f32; 2], y: f32, z: f32) {
    let [flange, web] = THICK;
    let mut piece = |z: f32, size: [f32; 2]| {
        let from = m.uvs.len();
        bar(m, vec3(x0, y, z), vec3(x1, y, z), Vec3::Z, size, mark(if size[0] < 1.0 { WEB } else { BEAM }));
        // (the last eight corners are the ends)
        let ends = m.uvs.len() - 8;
        debug_assert!(ends > from);
        m.uvs[ends..].fill(alike(CUT));
    };
    piece(z + flange * 0.5, [FLANGE, flange]);
    piece(z + HIGH * 0.5, [web, HIGH - flange * 2.0]);
    piece(z + HIGH - flange * 0.5, [FLANGE, flange]);
}

fn load(c: &Flat) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let f = &c.f;
    let long = f.end - 3.6;
    let (timber, between) = (1.4, 0.9);
    let stakes = c.stakes();
    let step = 7.8;
    let mut z = f.top;
    for (row, count) in [4, 3, 2].into_iter().enumerate() {
        let high = if row == 0 { timber } else { between };
        let half = step * (count - 1) as f32 * 0.5;
        for &x in &stakes {
            let w = half + FLANGE * 0.5 + 0.8;
            bar(m, vec3(x, -w, z + high * 0.5), vec3(x, w, z + high * 0.5), Vec3::Z, [1.7, high], mark(TIMBER));
        }
        z += high;
        for k in 0..count {
            let luck = chance(k as f32 + 3.0, row as f32);
            let more = chance(row as f32 + 7.0, k as f32);
            beam(m, [-long + 3.4 * luck, long - 3.4 * more], step * k as f32 - half, z);
        }
        z += HIGH;
    }
    for &x in &stakes {
        // stakes of timber in the pockets, and a chain over all with its hooks and a turnbuckle
        for s in [-1.0, 1.0] {
            block(m, vec3(x, s * (f.wide + 0.55), f.top + 4.6), vec3(1.7, 1.0, 12.6), mark(TIMBER));
        }
        let x = x + 2.4;
        let edge = |count: f32| step * (count - 1.0) * 0.5 + FLANGE * 0.5 + 0.2;
        let tier = f.top + timber + HIGH;
        let half = [(f.wide + 0.5, f.top - 0.6), (edge(4.0), tier + 0.1), (edge(3.0), tier + between + HIGH + 0.1), (edge(2.0), z + 0.25)];
        let over: Vec<Vec3> = half.iter().map(|&(y, z)| vec3(x, -y, z)).chain(half.iter().rev().map(|&(y, z)| vec3(x, y, z))).collect();
        rods(m, &over, 0.34, mark(CHAIN));
        for s in [-1.0, 1.0] {
            let (a, b) = (vec3(x, s * half[0].0, half[0].1), vec3(x, s * half[1].0, half[1].1));
            bar(m, a.lerp(b, 0.25), a.lerp(b, 0.62), Vec3::X, [0.9, 0.9], mark(CHAIN));
        }
    }
    mesh
}

pub fn build(length: f32) -> Built {
    let c = Flat::new(length, 16.6, "61748");
    let fine = |part: u8| match part {
        IRON => 0.45,
        RAIL | CHAIN | TIMBER | super::GEAR => 0.6,
        BEAM | WEB => 0.55,
        DECK => 0.75,
        _ => 1.0,
    };
    baked(vec![shell(&c), load(&c)], &c.f, &fine, |p| paint(p, &c))
}

fn top_of(c: &Flat) -> f32 {
    c.f.top + 0.15
}

/// Steel as it comes from the mill: blue-grey scale, with the first rust on it.
fn rolled(d: &mut Dab, s: &Spot) {
    let [a, b] = s.flat;
    d.painted(s, [84, 92, 102]);
    let scale = NOISE.rough(a * 0.22 + s.at.y, b * 0.9 + s.at.z * 0.3);
    d.light(0.78 + 0.42 * scale);
    d.mix(RUST, 0.42 * ramp(NOISE.rough(a * 0.3 + 40.0 + s.at.y * 1.7, b * 0.5 + s.at.z), 0.52, 0.8));
    d.mirror = 40.0 * ramp(scale, 0.3, 0.7);
}

pub(super) fn paint(p: &mut Canvas, c: &Flat) {
    let f = &c.f;
    let own = Wear::default();
    match p.part() {
        SILL | POCKET => p.wear = Wear { grime: 0.6, dust: 0.35, soot: 0.0, rain: 0.35, edges: 0.6, rust: 0.55, ..own },
        BEAM | WEB | CUT => p.wear = Wear { grime: 0.2, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.5, rust: 0.2, ..own },
        _ => {}
    }
    p.all(&[SILL, POCKET], |d, s| d.paint(s));
    p.all(&[DECK], |d, s| deck(d, s, 15.6));
    p.all(&[BEAM, WEB], rolled);
    // the webs lie deep between the flanges, whose edges are rubbed bright
    p.all(&[WEB], |d, _| d.light(0.62));
    p.all(&[BEAM], |d, s| d.light(1.0 + 0.45 * ramp(s.n.y.abs(), 0.6, 0.8)));
    p.all(&[CUT], |d, s| {
        d.painted(s, [176, 178, 176]);
        d.rust(s, 0.4);
    });
    let l = p.lay(&[POCKET]);
    for x in c.pockets() {
        p.rivets(&l, [x, top_of(c) - 1.0], [x, top_of(c) - 2.2], 1.2, 0.26);
    }
    // open above and below: a dark hole for the stake
    p.all(&[POCKET], |d, s| {
        let deep = ramp(f.wide + 1.0 - s.at.y.abs(), -0.1, 0.1) * ramp(s.n.z.abs(), 0.8, 0.9);
        d.mix([24, 20, 18], 0.8 * deep);
    });
    let w = p.lay(&[SILL]);
    let top = f.top;
    let ([x0, x1], [z0, z1]) = (c.slope, c.low);
    p.rivets(&w, [-f.end + 0.6, top - 0.7], [f.end - 0.6, top - 0.7], 1.9, 0.2);
    for s in [-1.0, 1.0] {
        p.rivets(&w, [s * f.end, z0 + 0.9], [s * x0, z0 + 0.9], 1.6, 0.2);
        p.rivets(&w, [s * x0, z0 + 0.9], [s * x1, z1 + 0.9], 1.6, 0.2);
        // where the sheets of the web meet
        for (x, low) in [(x1 - 0.6, z1), (x0 + 1.4, z0)] {
            p.joint(&w, [s * x, low], [s * x, top], 0.12);
            for by in [-0.8, 0.8] {
                p.rivets(&w, [s * x + by, low + 1.8], [s * x + by, top - 1.7], 1.5, 0.2);
            }
        }
    }
    p.rivets(&w, [-x1, z1 + 0.9], [x1, z1 + 0.9], 1.6, 0.2);
    for x in c.pockets() {
        for by in [-1.9, 1.9] {
            p.rivets(&w, [x + by, top - 3.0], [x + by, top - 1.4], 1.6, 0.2);
        }
    }
    if p.outside() {
        let low = z1 + 2.0;
        p.write(&w, [-14.5, low], 2.1, 0.8, c.number, LETTERS);
        for (k, text) in ["CAPY 140000", "LD LMT 152300"].iter().enumerate() {
            p.write(&w, [-3.4, low + 1.25 - k as f32 * 1.6], 1.0, 0.85, text, LETTERS);
        }
        p.write(&w, [7.6, low + 1.25], 1.0, 0.85, "LT WT 57700", LETTERS);
        p.write(&w, [7.6, low - 0.35], 1.0, 0.85, "NEW 5-99", LETTERS);
    }
}
