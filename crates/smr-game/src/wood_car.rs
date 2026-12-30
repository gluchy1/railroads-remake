//! What the American cars of wood of 1860 to 1900 have in common: a roof with a raised middle that comes
//! down round over the ends, a frame of timber held up by iron rods, and narrow upright boards under old
//! varnish. X runs along the car, Y to its left, Z up from the rails; 13 units are a metre.
use crate::bake::shapes::{Mark, bar, block, bogies, both, drum, loft, plate, rods, tank, turned};
use crate::bake::stuff::{Boards, DUST, GRIME, NOISE, chance, ramp};
use crate::bake::{Canvas, Dab, Spot, Wear, alike, around, cover, mark};
use crate::car_glass::Sheet;
use crate::raise::Raise;
use crate::riders::{Light, mix};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

/// Boards of the sides and ends.
pub const WALL: u8 = 1;
pub const END: u8 = 2;
/// Plain painted wood: mouldings, frames of windows and doors.
pub const TRIM: u8 = 3;
/// What lies in the openings of the wall.
pub const LEAF: u8 = 4;
/// The boards under the roof and over the windows.
pub const FASCIA: u8 = 5;
pub const ROOF: u8 = 6;
/// The sides of the raised middle.
pub const UPPER: u8 = 7;
pub const EAVE: u8 = 8;
/// The boards one sees from below where the roof goes out over an end.
pub const CEILING: u8 = 9;
pub const VENT: u8 = 10;
pub const TIMBER: u8 = 11;
pub const FLOOR: u8 = 12;
pub const IRON: u8 = 13;
pub const TANK: u8 = 14;
pub const RAIL: u8 = 15;
pub const DECK: u8 = 16;
pub const STEP: u8 = 17;
pub const BOX: u8 = 18;
/// From here on each car has parts of its own.
pub const OWN: u8 = 20;

pub const SIDE: f32 = 17.6;
/// How deep glass and doors lie in the wall.
pub const DEEP: f32 = 0.9;
pub const FOOT: f32 = 12.7;
pub const EAVE_Z: f32 = 36.4;
pub const BELT: [f32; 2] = [21.75, 22.85];
/// Half the width of the raised middle, and its small windows.
pub const UPPER_Y: f32 = 7.4;
pub const LIGHT: [f32; 2] = [11.4, 2.0];
pub const LIGHT_Z: f32 = 42.55;
/// How wide a board is.
const NARROW: f32 = 0.86;

pub struct Wood {
    pub half: f32,
    /// Half the length with the platforms, and that of the body.
    pub deck: f32,
    pub body: f32,
    raise: Raise,
    pub lights: Vec<f32>,
    pub vents: Vec<f32>,
    /// Where the pipe of the stove stands.
    pub stove: f32,
}

impl Wood {
    /// `beyond`: from the end of the body to the coupling.
    pub fn new(length: f32, beyond: f32, raise: Raise) -> Self {
        let half = length * 0.5;
        Self { half, deck: half - 2.6, body: half - beyond, raise, lights: Vec::new(), vents: Vec::new(), stove: 0.0 }
    }

    /// Where a height of the lowest car lies on this one.
    pub fn z(&self, z: f32) -> f32 {
        self.raise.up(z)
    }

    /// The short cars have an axle there, the longer ones the middle of a bogie.
    pub fn pin(&self) -> f32 {
        if self.short() { 20.5 } else { self.half - crate::coach_gear::PIN }
    }

    fn short(&self) -> bool {
        self.half < 45.0
    }

    /// What of its wheels takes light from it.
    pub fn wheels(&self) -> Mesh {
        let pin = self.pin();
        if !self.short() {
            return bogies([pin, -pin]);
        }
        let mut m = Mesh::default();
        for x in [-pin, pin] {
            for y in [-9.5, 9.5] {
                drum(&mut m, vec3(x, y - 0.8, 5.6), vec3(x, y + 0.8, 5.6), 5.4, 10, [0.0; 2]);
            }
        }
        m
    }
}

/// Make the sheets look rolled that meet at a blunt angle, in all of the `part` that is there yet.
fn smooth(m: &mut Mesh, part: u8) {
    let key = |p: [f32; 3]| p.map(|v| (v * 256.0).round() as i32);
    let mut at: std::collections::HashMap<[i32; 3], Vec<Vec3>> = std::collections::HashMap::new();
    let of_part = |m: &Mesh, i: usize| m.uvs[i][0] == f32::from(part);
    for t in &m.triangles {
        let [a, b, c] = t.map(|i| Vec3::from(m.positions[i as usize]));
        if of_part(m, t[0] as usize) {
            for i in t {
                at.entry(key(m.positions[*i as usize])).or_default().push((b - a).cross(c - a));
            }
        }
    }
    for i in 0..m.positions.len() {
        let own = Vec3::from(m.normals[i]);
        if let Some(all) = at.get(&key(m.positions[i])).filter(|_| of_part(m, i)) {
            let near = all.iter().filter(|n| n.normalize_or_zero().dot(own) > 0.8);
            m.normals[i] = near.copied().sum::<Vec3>().normalize_or(own).to_array();
        }
    }
}

const LOW: [(f32, f32); 5] = [(18.8, 36.95), (16.4, 38.55), (12.2, 40.0), (UPPER_Y, 40.8), (0.0, 41.1)];

/// The roof goes over the platforms where there are any.
pub fn roof(m: &mut Mesh, c: &Wood) {
    let open = c.deck - c.body > 4.0;
    let low = both(&LOW.map(|(y, z)| (y, c.z(z))));
    let n = low.len();
    let eave = c.z(36.3);
    let end = if open { c.body + 0.3 } else { c.deck };
    let whole: Vec<(f32, f32)> = [(18.8, eave)].into_iter().chain(low.iter().copied()).chain([(-18.8, eave)]).collect();
    let part = |i: usize| match i {
        0 => mark(EAVE),
        i if i == n => mark(EAVE),
        i if i == n + 1 => mark(CEILING),
        _ => mark(ROOF),
    };
    // (the ends by themselves: from below one sees only these)
    let inner = c.body - 1.0;
    for [from, to] in [[-inner, inner], [inner - 0.1, end], [0.1 - inner, -end]] {
        loft(m, [from, to], [&whole, &whole], |_| false, part, mark(EAVE));
    }
    // how far out over the platform, how much lower the middle is there, and how much narrower the roof
    let bent = [(end - 0.1, 1.0, 1.0), (end + (c.deck - end) * 0.5, 0.94, 1.0), (c.deck - 1.4, 0.8, 0.985), (c.deck, 0.68, 0.955)];
    let sunk = |k: f32, narrow: f32| -> Vec<(f32, f32)> {
        let foot = low[0].1;
        low.iter().map(|&(y, z)| (y * narrow, foot + (z - foot) * k)).collect()
    };
    if open {
        for s in [-1.0, 1.0] {
            for pair in bent.windows(2) {
                let [p, q] = [0, 1].map(|k| sunk(pair[k].1, pair[k].2));
                for i in 0..n - 1 {
                    let slab =
                        |p: &[(f32, f32)]| [p[i], p[i + 1], (p[i + 1].0 * 0.985, p[i + 1].1 - 0.65), (p[i].0 * 0.985, p[i].1 - 0.65)];
                    let part = |k: usize| match k {
                        0 => mark(ROOF),
                        2 => mark(CEILING),
                        _ => mark(EAVE),
                    };
                    loft(m, [s * pair[0].0, s * pair[1].0], [&slab(&p), &slab(&q)], |_| false, part, mark(EAVE));
                }
            }
        }
    }
    // the raised middle, which comes down round at its ends
    let crown = |x: f32| {
        let at = bent.windows(2).find(|w| x <= w[1].0).unwrap_or(&bent[2..]);
        let t = ((x - at[0].0) / (at[1].0 - at[0].0)).clamp(0.0, 1.0);
        let k = if open { at[0].1 + (at[1].1 - at[0].1) * t } else { 1.0 };
        low[0].1 + (c.z(40.9) - low[0].1) * k
    };
    let upper = |x: f32, high: f32, narrow: f32| {
        let foot = crown(x);
        let up = |z: f32| foot + (c.z(z) - c.z(40.9)) * high;
        both(&[
            (UPPER_Y * narrow, foot - 0.6),
            (UPPER_Y * narrow, up(44.3)),
            (6.2 * narrow, up(45.6)),
            (3.6 * narrow, up(46.5)),
            (0.0, up(46.8)),
        ])
    };
    let part = |i: usize| match i {
        0 | 7 => mark(UPPER),
        8 => mark(CEILING),
        _ => mark(ROOF),
    };
    let (from, to) = if open { (c.body - 1.2, c.deck + 0.1) } else { (c.body - 6.5, c.deck - 0.2) };
    loft(m, [-from, from], [&upper(0.0, 1.0, 1.0), &upper(0.0, 1.0, 1.0)], |_| false, part, mark(ROOF));
    let stations = [(0.0, 1.0, 1.0), (0.36, 0.93, 0.99), (0.66, 0.74, 0.95), (0.88, 0.44, 0.86), (1.0, 0.1, 0.74)];
    for s in [-1.0, 1.0] {
        for pair in stations.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(t, high, narrow)| {
                let x = from + (to - from) * t;
                (s * x, upper(x, high, narrow))
            });
            loft(m, [a.0, b.0], [&a.1, &b.1], |_| false, part, mark(ROOF));
        }
        // a moulding under each edge
        let line = |x: f32, y: f32, z: f32| vec3(x, s * y, c.z(z));
        bar(m, line(-from, UPPER_Y + 0.2, 44.25), line(from, UPPER_Y + 0.2, 44.25), Vec3::Z, [0.7, 0.45], mark(EAVE));
        bar(m, line(-c.body, SIDE + 0.45, 36.2), line(c.body, SIDE + 0.45, 36.2), Vec3::Z, [1.1, 0.75], mark(TRIM));
    }
    smooth(m, ROOF);
    smooth(m, CEILING);
    for &x in &c.vents {
        let rings = [(0.0, 0.0), (0.0, 0.75), (0.7, 0.75), (0.8, 1.35), (1.25, 1.5), (1.7, 0.9), (2.0, 0.0)];
        turned(m, vec3(x, 0.0, c.z(46.6)), Vec3::Z, &rings, 6, |_| alike(VENT));
    }
    // the pipe of the stove through its collar, under a cap
    let foot = vec3(c.stove, 10.4, c.z(39.6));
    let top = c.z(47.9) - foot.z;
    let rings = [(0.0, 0.0), (0.0, 1.7), (1.3, 1.2), (1.35, 0.8), (top - 1.5, 0.8), (top - 1.45, 1.55), (top - 0.5, 1.2), (top, 0.0)];
    turned(m, foot, Vec3::Z, &rings, 8, |_| alike(VENT));
}

/// The frame under the floor with its rods, and the beams across the ends.
pub fn frame(m: &mut Mesh, c: &Wood) {
    let long = c.deck - 1.0;
    block(m, vec3(0.0, 0.0, 12.45), vec3(c.body * 2.0, SIDE * 2.0 - 0.8, 0.6), mark(FLOOR));
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
        block(m, at(0.0, SIDE - 0.5, 12.1), vec3(c.body * 2.0, 1.3, 1.5), mark(TIMBER));
        block(m, at(0.0, 3.4, 11.4), vec3(long * 2.0, 1.7, 2.0), mark(TIMBER));
    }
    // cross beams, posts under them, and the rods that keep the floor from sagging
    let far = if c.short() { c.pin() - 6.6 } else { c.pin() - 10.0 };
    let q = far * 0.5;
    for t in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(t * x, t * y, z);
        block(m, at(q, 0.0, 11.1), vec3(1.5, 32.4, 1.7), alike(TIMBER));
        block(m, at(c.pin(), 0.0, 11.3), vec3(3.0, 32.4, 1.6), alike(TIMBER));
        for y in [-13.0, 13.0] {
            bar(m, at(q, y, 11.0), at(q, y, 7.5), Vec3::X, [0.8, 0.8], alike(IRON));
            block(m, at(q, y, 7.4), vec3(1.5, 1.1, 0.4), alike(IRON));
        }
        let end = c.body - 1.2;
        let foot = 7.1;
        let rod = [at(-end, 13.0, 11.9), at(-q - 0.6, 13.0, foot), at(q + 0.6, 13.0, foot), at(end, 13.0, 11.9)];
        rods(m, &rod, 0.27, mark(IRON));
        // the nut by which they are drawn tight
        block(m, at(0.0, 13.0, foot), vec3(2.6, 0.9, 0.8), alike(IRON));
        // the air for the brakes, a cylinder with its lever, a box for tools
        let x = (q * 0.95).min(9.0);
        tank(m, at(-x, 8.0, 9.2), at(x, 8.0, 9.2), 1.9, 8, alike(TANK));
        for e in [-0.55, 0.55] {
            block(m, at(e * x, 8.0, 10.2), vec3(0.5, 4.1, 2.6), alike(IRON));
        }
        if q > 9.5 {
            block(m, at(-q - 5.0, 13.6, 9.7), vec3(7.0, 5.6, 3.8), alike(BOX));
        }
        rods(m, &[at(-c.pin(), 1.2, 9.4), at(c.pin(), 1.2, 9.4)], 0.22, mark(IRON));
        // the beam across the end, the coupler and what hangs beside it
        block(m, at(c.deck - 0.6, 0.0, 12.0), vec3(1.6, 34.0, 2.2), mark(TIMBER));
        bar(m, at(c.deck - 5.0, 0.0, 10.6), at(c.half - 1.6, 0.0, 10.6), Vec3::Z, [1.7, 1.6], alike(IRON));
        block(m, at(c.half - 0.85, 0.35, 10.6), vec3(1.7, 2.7, 2.5), alike(IRON));
        block(m, at(c.deck - 0.1, 0.0, 10.9), vec3(1.4, 4.4, 3.2), alike(IRON));
        rods(
            m,
            &[at(c.deck, 4.6, 11.6), at(c.deck + 1.4, 4.5, 10.2), at(c.deck + 1.6, 4.1, 7.6), at(c.deck + 2.2, 3.4, 6.9)],
            0.36,
            alike(RAIL),
        );
        let link = [at(c.deck, -7.5, 11.7), at(c.deck + 0.7, -7.1, 9.4), at(c.deck + 1.0, -6.0, 8.4), at(c.deck + 0.7, -4.8, 9.2)];
        rods(m, &link, 0.24, alike(IRON));
    }
}

/// A moulding along the wall under the windows, from one x to another.
pub fn belt(m: &mut Mesh, c: &Wood, s: f32, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2], mark: Mark) {
    let at = |y: f32, z: f32| vec3(x0, s * (SIDE + y), z);
    let [low, high] = [c.z(z0), c.z(z1)];
    let outline = [at(-0.2, low), at(0.3, low), at(0.46, low + 0.25), at(0.46, high - 0.35), at(0.16, high), at(-0.2, high)];
    plate(m, &outline, Vec3::X * (x1 - x0), mark, mark);
}

/// The frame around an opening with a round head: `a` is half the width of the opening, `band` how wide
/// the frame is at its sides and over it.
pub fn arch(m: &mut Mesh, s: f32, [x, foot, top]: [f32; 3], a: f32, rise: f32, band: [f32; 2], mark: Mark) {
    /// How far it stands out from the wall.
    const OUT: f32 = 0.28;
    const ROUND: usize = 8;
    let spring = top - rise;
    // (a little over the edge of the opening)
    let a = a - 0.05;
    let mut inner = vec![(a, foot)];
    let mut outer = vec![(a + band[0], foot)];
    for k in 0..=ROUND {
        let (up, along) = (std::f32::consts::PI * k as f32 / ROUND as f32).sin_cos();
        // (fuller than a round one, to cover the corners of the opening)
        let full = |v: f32, by: f32| v.signum() * v.abs().powf(by);
        inner.push((a * full(along, 0.9), spring + rise * up.max(0.0).powf(0.9)));
        outer.push(((a + band[0]) * full(along, 0.72), spring + (rise + band[1]) * up.max(0.0).powf(0.72)));
    }
    inner.push((-a, foot));
    outer.push((-a - band[0], foot));
    let at = |(px, pz): (f32, f32), y: f32| vec3(x + px, s * y, pz);
    let (front, back) = (SIDE + OUT, SIDE - DEEP);
    let n = Vec3::Y * s;
    for k in 0..inner.len() - 1 {
        let [i0, i1, o0, o1] = [inner[k], inner[k + 1], outer[k], outer[k + 1]];
        m.face(&[at(i0, front), at(o0, front), at(o1, front), at(i1, front)], n, |_| mark);
        m.face(&[at(i0, back), at(o0, back), at(o1, back), at(i1, back)], -n, |_| mark);
        let way = |a: (f32, f32), b: (f32, f32)| vec3(b.1 - a.1, 0.0, a.0 - b.0).normalize();
        m.face(&[at(o0, front), at(o0, back), at(o1, back), at(o1, front)], way(o0, o1), |_| mark);
        m.face(&[at(i0, front), at(i0, back), at(i1, back), at(i1, front)], -way(i0, i1), |_| mark);
    }
    for (i, o) in [(inner[0], outer[0]), (inner[ROUND + 2], outer[ROUND + 2])] {
        m.face(&[at(i, front), at(o, front), at(o, back), at(i, back)], -Vec3::Z, |_| mark);
    }
}

/// The door in the end and its frame.
pub fn end_door(m: &mut Mesh, c: &Wood) {
    let top = c.z(34.0);
    for s in [-1.0, 1.0] {
        let x = s * (c.body + 0.1);
        for y in [-4.9, 4.9] {
            block(m, vec3(x, y, (13.0 + top) * 0.5), vec3(0.8, 0.9, top - 13.0), alike(TRIM));
        }
        block(m, vec3(x, 0.0, top + 0.3), vec3(1.1, 11.4, 1.0), alike(TRIM));
        // boards at the corners
        for y in [-1.0, 1.0] {
            let at = vec3(s * (c.body - 0.35), y * (SIDE - 0.35), (FOOT + c.z(36.2)) * 0.5);
            // (not alike: what one sees of one is hidden of that at the other end)
            block(m, at, vec3(1.3, 1.3, c.z(36.2) - FOOT), mark(TRIM));
        }
    }
}

const TIN: Rgb = [80, 77, 73];
pub const BLACK: Rgb = [44, 43, 43];
/// Varnished wood of sashes and doors, gone dark.
pub const VARNISH: Rgb = [108, 64, 36];
/// Bare or primed wood where paint came off.
const BARE: Rgb = [128, 112, 90];

/// Upright boards under paint: each a little different, a groove with a bead between them, and years on it.
pub fn boards(d: &mut Dab, s: &Spot) {
    let [a, b] = s.flat;
    let k = (a / NARROW).floor();
    let t = (a / NARROW - k) * NARROW;
    let own = chance(k, 7.0);
    let grain = NOISE.at(a * 7.0 + own * 90.0, b * 0.3 + own * 40.0) * 0.6 + NOISE.at(a * 15.0, b * 0.8 + own * 70.0) * 0.4;
    let groove = ramp((t - 0.09).abs(), 0.12, 0.03);
    let bead = ramp((t - 0.26).abs(), 0.1, 0.02);
    d.light(0.97 + 0.05 * own + 0.07 * (grain - 0.5));
    d.high += 0.03 * grain + 0.025 * own - 0.06 * groove + 0.025 * bead;
    d.light((1.0 - 0.15 * groove) * (1.0 + 0.05 * bead));
    d.mirror *= (0.85 + 0.3 * own) * (1.0 - 0.6 * groove);
    varnish(d, s);
    // fine cracks along the grain
    let crack = ramp(NOISE.at(a * 9.0 + own * 31.0, b * 0.17 + own * 17.0), 0.82, 0.93);
    d.light(1.0 - 0.14 * crack);
    // at the foot water got into the ends of the boards
    let wet = ramp(s.at.z + 1.6 * NOISE.at(a * 0.8, 3.0) + own, FOOT + 2.4, FOOT + 0.8);
    d.mix(BARE, 0.3 * wet * ramp(grain, 0.35, 0.7));
    d.light(1.0 - 0.18 * wet);
    d.dull(0.7 * wet);
}

/// Varnish that went dull and chalky in places, and chips where the paint came off.
pub fn varnish(d: &mut Dab, s: &Spot) {
    let [a, b] = s.flat;
    let place = NOISE.rough(a * 0.08 + 3.0, b * 0.11 + s.at.y);
    d.mirror *= 0.6 + 1.0 * place;
    d.shine *= 0.75 + 0.6 * place;
    d.light(1.06 + 0.1 * (1.0 - place));
    let chip = ramp(NOISE.rough(a * 1.7 + 40.0, b * 0.8 + s.at.y), 0.74, 0.8) * ramp(place, 0.5, 0.35);
    d.mix(BARE, 0.55 * chip);
    d.dull(chip);
    d.high -= 0.05 * chip;
}

/// Timber with its grain along the car, painted black once.
fn timber(d: &mut Dab, s: &Spot) {
    d.painted(s, [60, 51, 43]);
    let [a, b] = s.flat;
    let (along, across) = if s.n.x.abs() > 0.8 || s.at.z > FOOT { (a, b) } else { (s.at.x, s.at.z + s.at.y) };
    let grain = NOISE.at(along * 0.22, across * 3.6) * 0.6 + NOISE.at(along * 0.6, across * 8.0) * 0.4;
    d.light(0.8 + 0.4 * grain);
    d.high += 0.07 * grain;
    let worn = ramp(NOISE.rough(along * 0.18 + 7.0, across * 0.7), 0.46, 0.7);
    d.mix(BARE, 0.42 * worn * ramp(grain, 0.3, 0.6));
    d.shine *= 0.6;
    d.mirror *= 0.3;
}

/// Stuff and years for all parts that the cars have in common.
pub fn paint(p: &mut Canvas, c: &Wood) {
    let new = Wear { rust: 0.06, ..Wear::default() };
    p.wear = match p.part() {
        WALL | END | FASCIA => Wear { grime: 0.7, dust: 0.45, reach: 23.0, soot: 0.3, rain: 0.42, edges: 0.25, ..new },
        // (light edges would part the pieces of a round frame)
        TRIM | LEAF => Wear { grime: 0.6, dust: 0.4, reach: 21.0, rain: 0.2, edges: 0.12, ..new },
        ROOF | VENT | EAVE => Wear { grime: 0.8, dust: 0.0, soot: 0.5, rain: 0.4, edges: 0.4, rust: 0.12, ..new },
        UPPER | CEILING => Wear { grime: 0.8, dust: 0.0, soot: 0.3, rain: 0.4, edges: 0.3, ..new },
        FLOOR | IRON | TANK | TIMBER | BOX => Wear { dust: 0.4, reach: 20.0, soot: 0.0, rain: 0.1, rust: 0.35, ..new },
        STEP | DECK => Wear { dust: 0.25, soot: 0.0, rain: 0.1, edges: 0.7, rust: 0.2, ..new },
        _ => Wear { rust: 0.2, ..new },
    };
    p.all(&[WALL, END], |d, s| {
        d.paint(s);
        d.light(1.1);
        d.mirror *= 0.75;
        boards(d, s);
    });
    p.all(&[TRIM, FASCIA, UPPER], |d, s| {
        d.paint(s);
        d.light(1.1);
        d.mirror *= 0.75;
        varnish(d, s);
    });
    p.all(&[LEAF], |d, s| {
        d.painted(s, VARNISH);
        varnish(d, s);
    });
    // (by its place on the car, so that one sees no borders between its pieces)
    p.all(&[ROOF], |d, s| d.roof(&Spot { flat: [s.at.x, s.at.y], ..*s }, TIN));
    p.all(&[EAVE], |d, s| {
        d.paint(s);
        d.light(0.72);
        varnish(d, s);
    });
    p.all(&[VENT], |d, s| {
        d.iron(s);
        d.light(1.1);
    });
    p.all(&[CEILING], |d, s| {
        d.painted(s, [116, 104, 82]);
        d.boards(s, Boards { wide: 1.3, upright: false, joint: 0.1 });
    });
    p.all(&[TIMBER, FLOOR], timber);
    p.all(&[IRON], |d, s| d.iron(s));
    p.all(&[TANK, RAIL, BOX], |d, s| d.painted(s, BLACK));
    p.all(&[DECK], |d, s| {
        d.planks(s, Boards { wide: 1.5, upright: s.n.x.abs() < 0.5, joint: 0.14 });
        d.light(0.8);
    });
    p.all(&[STEP], |d, s| {
        if s.n.z > 0.9 {
            // boards that shoes have scoured
            d.planks(s, Boards { wide: 1.2, upright: false, joint: 0.08 });
            d.light(0.8);
        } else {
            d.painted(s, BLACK);
            varnish(d, s);
        }
    });
    sheets(p, c);
    upper(p, c);
    end(p, c);
}

/// Sheets of tin across the roof, each folded over the next.
fn sheets(p: &mut Canvas, c: &Wood) {
    let r = p.lay_by(&[ROOF], |s| [s.at.x, s.at.y]);
    let step = 5.9;
    p.over(&r, [[-c.half, c.half], [-20.0, 20.0]], |d, _, a, b| {
        let middle = b.abs() < UPPER_Y + 0.3;
        let at = a / step + if middle { 0.5 } else { 0.0 };
        let k = at.round();
        let off = (at - k) * step;
        d.light(0.93 + 0.14 * NOISE.pick((k + 90.0) as usize, if middle { 3 } else { 9 + usize::from(b > 0.0) }));
        let seam = ramp(off.abs(), 0.26, 0.12);
        d.high += 0.2 * seam;
        d.light(1.0 + 0.13 * seam - 0.18 * ramp(off.abs(), 0.8, 0.3) * (1.0 - seam));
        // the paint is gone where rain runs off, and the tin turns brown
        let thin = ramp(NOISE.rough(a * 0.4 + 9.0, b * 0.16), 0.5, 0.8);
        d.mix([116, 104, 90], 0.24 * thin);
        d.mix(DUST, 0.12 * ramp(b.abs(), 15.0, 18.8));
        // soot lies beside the raised middle
        d.mix([30, 28, 27], 0.3 * ramp(b.abs(), UPPER_Y + 3.0, UPPER_Y) * if middle { 0.0 } else { 1.0 });
    });
}

/// Small windows in the sides of the raised middle.
fn upper(p: &mut Canvas, c: &Wood) {
    let u = p.lay(&[UPPER]);
    let z = c.z(LIGHT_Z);
    for &x in &c.lights {
        let [w, h] = LIGHT;
        let (pane, frame) = (around(x, z, w, h), around(x, z, w + 0.9, h + 0.8));
        p.raise(&u, frame, 0.2, 0.12);
        p.raise(&u, pane, -0.4, 0.12);
        p.over(&u, frame, |d, _, a, b| {
            d.light(1.0 - 0.25 * cover(frame, a, b, 0.1));
            d.mix([18, 20, 22], cover(pane, a, b, 0.1));
        });
        p.runs(&u, [[x - w * 0.5, x + w * 0.5], [c.z(40.6), z - h * 0.5]], GRIME, 0.5, x);
    }
}

fn end(p: &mut Canvas, c: &Wood) {
    let e = p.lay(&[END]);
    let top = c.z(34.0);
    let door = [[-4.5, 4.5], [13.0, top]];
    p.over(&e, door, |d, s, a, b| {
        if s.n.x.abs() < 0.9 || cover(door, a, b, 0.1) < 0.5 {
            return;
        }
        let high = d.high;
        d.high = high - 0.2;
        d.painted(s, VARNISH);
        varnish(d, s);
        d.light(0.9);
    });
    for (at, deep) in [(around(-1.9, 17.6, 2.6, 6.0), -0.25), (around(1.9, 17.6, 2.6, 6.0), -0.25)] {
        p.raise(&e, at, deep, 0.25);
    }
    let knob = around(3.6, c.z(23.0), 0.7, 1.4);
    p.over(&e, knob, |d, s, a, b| {
        if cover(knob, a, b, 0.1) > 0.5 && s.n.x.abs() > 0.9 {
            d.brass(s);
            d.high += 0.3;
        }
    });
    p.runs(&e, [[-SIDE, SIDE], [15.0, c.z(36.0)]], GRIME, 0.3, 21.0);
}

/// How much of the texels each part gets.
pub fn fine(part: u8) -> f32 {
    match part {
        FLOOR | CEILING => 0.35,
        IRON | TANK | TIMBER => 0.5,
        RAIL | VENT => 0.6,
        STEP | DECK | BOX => 0.7,
        _ => 1.0,
    }
}

/// The glass of the small windows in the raised middle.
pub fn lights(m: &mut Mesh, c: &Wood, glass: &Sheet, pane: usize) {
    for &x in &c.lights {
        for s in [-1.0, 1.0] {
            glass.side(m, s, [x, UPPER_Y + 0.12, c.z(LIGHT_Z)], LIGHT, pane);
        }
    }
}

/// Three panes of coloured glass there.
pub fn deck_light(a: f32, b: f32, full: bool) -> Light {
    let k = (a * 3.0).min(2.9);
    let (n, t) = (k as usize, (k.fract() - 0.5).abs());
    let bar = ramp(t, 0.455, 0.475);
    let border = ramp(t, 0.36, 0.37).max(ramp((b - 0.5).abs(), 0.27, 0.29));
    let c = if full {
        let glow = 1.05 - 0.3 * b - 0.4 * (t * (b - 0.5)).abs();
        mix([250.0, 206.0, 126.0], [196.0, 150.0, 70.0], border).map(|v| v * glow)
    } else {
        mix([48.0, 55.0, 52.0], [60.0, 54.0, 36.0], border).map(|v| v * (1.1 - 0.05 * n as f32))
    };
    mix(c, [46.0, 34.0, 24.0], bar.max(0.7 * ramp((border - 0.5).abs(), 0.5, 0.2)))
}

/// The sky in the glass.
pub fn sky(c: Light, a: f32, b: f32, full: bool) -> Light {
    let across = a + b * 0.45;
    let sheen = ramp((across - 0.62).abs(), 0.2, 0.05) * 0.5 + ramp((across - 1.02).abs(), 0.07, 0.02) * 0.4;
    mix(c, [172.0, 186.0, 196.0], sheen * if full { 0.1 } else { 0.17 })
}

const DARK: Rgb = [62, 46, 34];

/// The light mouldings and letters of mail cars, but dark on light paint.
pub fn light(main: Rgb) -> Rgb {
    if main.iter().map(|&c| u32::from(c)).sum::<u32>() > 330 { DARK } else { [196, 182, 140] }
}

/// The lines, the letters and the number: old gold, but dark on light paint.
pub fn gold(main: Rgb) -> Rgb {
    if main.iter().map(|&c| u32::from(c)).sum::<u32>() > 330 { DARK } else { [196, 162, 92] }
}
