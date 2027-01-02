//! Freight cars that show what they carry, painted by `bake`, each from a photograph of a real one.
//! X runs along the car, Z up from the rails; 13 units are a metre. Of the meshes of a car the first is
//! the car itself, the second its load, which comes and goes.
use crate::bake::shapes::{bar, block, drum, grab, plate, rods, turned, wheel};
use crate::bake::stuff::{Boards, NOISE, ramp};
use crate::bake::{Built, Canvas, Dab, Plan, Share, Spot, Wear, alike, bake, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

mod autos;
pub(crate) mod crates;
mod grain;
pub(crate) mod logs;
mod milk;
mod old_autos;
mod paper;
mod steel;
mod stock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A flat car with a deep belly under rolled beams.
    Steel,
    /// A low gondola with crates, barrels and an engine.
    Goods,
    /// A flat car with stakes for logs.
    Logs,
    /// A flat car between two end walls, with rolls of paper.
    Paper,
    /// Two floors of motor cars, upright ones on a frame of timber, and later ones on a rack.
    OldAutos,
    Autos,
    /// A car of slats with cattle, and one with two floors of pigs.
    Stock,
    Pigs,
    /// The older and the newer car for grain.
    Grain,
    Hopper,
    Milk,
}

/// Parts that most of them have. Their own begin at 10.
const IRON: u8 = 1;
const RAIL: u8 = 2;
const GEAR: u8 = 3;
const DECK: u8 = 4;
/// Fittings in the main colour.
const PAINT: u8 = 5;
const CHAIN: u8 = 6;
const TIMBER: u8 = 7;

const LETTERS: Rgb = [216, 212, 200];

pub fn build(kind: Kind, length: f32) -> Built {
    match kind {
        Kind::Steel => steel::build(length),
        Kind::Goods => crates::build(length),
        Kind::Logs => logs::build(length),
        Kind::Paper => paper::build(length),
        Kind::OldAutos => old_autos::build(length),
        Kind::Autos => autos::build(length),
        Kind::Stock | Kind::Pigs => stock::build(length, kind == Kind::Pigs),
        Kind::Grain => grain::build(length, true),
        Kind::Hopper => grain::build(length, false),
        Kind::Milk => milk::build(length),
    }
}

impl Kind {
    /// The main colour.
    pub fn paint(self) -> Rgb {
        match self {
            Self::Steel => [146, 44, 34],
            Self::Goods => [50, 74, 104],
            Self::Logs => [58, 60, 60],
            Self::Paper => [112, 66, 42],
            Self::OldAutos => [66, 70, 74],
            Self::Autos => [196, 146, 46],
            Self::Stock => [158, 56, 40],
            // (the real one is yellow, and the pigs were lost against that)
            Self::Pigs => [112, 72, 48],
            Self::Grain => [92, 96, 98],
            Self::Hopper => [34, 106, 62],
            Self::Milk => [92, 134, 164],
        }
    }
}

/// The frame of a car.
struct Frame {
    half: f32,
    /// Where the beam across its end lies, and the middle of a bogie.
    end: f32,
    pin: f32,
    /// Half its width.
    wide: f32,
    /// Its upper side.
    top: f32,
}

impl Frame {
    /// `bogie`: from the end of the car to the middle of its bogie.
    fn new(length: f32, bogie: f32, wide: f32, top: f32) -> Self {
        let half = length * 0.5;
        Self { half, end: half - 4.0, pin: half - bogie, wide, top }
    }

    /// The deep middle beam, beams across, pipes and brakes. `low`: how deep it goes between the bogies.
    fn under(&self, m: &mut Mesh, low: f32) {
        let (top, end) = (self.top, self.end);
        let inner = self.pin - 11.0;
        for s in [-1.0, 1.0] {
            let at = |x: f32, z: f32| vec3(x, s * 2.6 - 0.45, z);
            let knee = self.pin - 2.0;
            let upper = [at(-end, top), at(end, top), at(end, top - 4.0), at(-end, top - 4.0)];
            let belly = [at(-knee, top - 3.9), at(knee, top - 3.9), at(inner, low), at(-inner, low)];
            for part in [upper, belly] {
                plate(m, &part, Vec3::Y * 0.9, mark(IRON), mark(IRON));
            }
            bar(m, vec3(-inner, s * 3.2, low + 0.1), vec3(inner, s * 3.2, low + 0.1), Vec3::Z, [2.2, 0.4], mark(IRON));
            for x in [s * self.pin, s * inner * 0.72, s * inner * 0.2] {
                let bogie = x.abs() > inner;
                let foot = if bogie { top - 5.4 } else { low + 0.6 };
                for t in [-1.0, 1.0] {
                    let at = |y: f32, z: f32| vec3(x - 0.7, t * y, z);
                    let outline = [at(2.0, foot), at(self.wide - 1.0, top - 2.6), at(self.wide - 1.0, top), at(2.0, top)];
                    plate(m, &outline, Vec3::X * if bogie { 1.8 } else { 1.0 }, alike(IRON), alike(IRON));
                }
            }
            self.coupling(m, s);
        }
        let z = top - 4.4;
        drum(m, vec3(-9.5, -9.0, z), vec3(-3.0, -9.0, z), 2.0, 10, mark(GEAR));
        drum(m, vec3(-3.1, -9.0, z), vec3(-2.5, -9.0, z), 2.5, 10, mark(GEAR));
        rods(m, &[vec3(-2.6, -9.0, z), vec3(4.6, -9.0, z)], 0.3, mark(RAIL));
        bar(m, vec3(4.6, -11.6, z - 0.2), vec3(4.6, 3.2, z - 0.2), Vec3::Z, [0.8, 0.35], mark(IRON));
        rods(m, &[vec3(4.6, -11.2, z - 0.2), vec3(self.pin - 5.0, -5.4, z - 1.0)], 0.22, mark(RAIL));
        crate::bake::shapes::tank(m, vec3(-5.0, 9.6, z), vec3(5.6, 9.6, z), 2.2, 10, mark(GEAR));
        for x in [-3.0, 3.6] {
            block(m, vec3(x, 9.6, z + 1.2), vec3(0.6, 4.8, 3.4), alike(IRON));
        }
        rods(m, &[vec3(-end, 5.6, top - 2.6), vec3(end, 5.6, top - 2.6)], 0.28, mark(RAIL));
    }

    /// The box of the coupler, the lever that opens it, and the hose.
    fn coupling(&self, m: &mut Mesh, s: f32) {
        let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
        block(m, at(self.half - 3.2, 0.0, 10.4), vec3(3.4, 3.4, 2.7), alike(IRON));
        bar(m, at(self.half - 2.6, 0.0, 10.2), at(self.half - 1.2, 0.0, 10.2), Vec3::Z, [1.9, 1.6], alike(IRON));
        block(m, at(self.half - 0.9, 0.35, 10.2), vec3(1.8, 2.6, 2.7), alike(IRON));
        let lever = [
            at(self.half - 1.1, 0.5, 11.8),
            at(self.end + 0.7, 1.4, 12.6),
            at(self.end + 0.7, self.wide - 4.0, 12.6),
            at(self.end + 1.2, self.wide - 2.4, 11.0),
        ];
        rods(m, &lever, 0.18, alike(RAIL));
        let hose =
            [at(self.end + 0.4, -4.4, 11.2), at(self.end + 1.7, -4.4, 10.0), at(self.end + 2.3, -3.8, 7.4), at(self.half - 1.0, -2.8, 7.0)];
        rods(m, &hose, 0.36, alike(IRON));
    }

    /// At the four corners: a step below, grab irons on the side and on the end, and a socket for the pole
    /// that pushes a car on the next track. `low` is the foot of the beams there.
    fn corners(&self, m: &mut Mesh, low: f32, part: u8) {
        for s in [-1.0, 1.0] {
            for t in [-1.0, 1.0] {
                let x = t * (self.end - 2.6);
                let at = |by: f32, z: f32| vec3(x + by, s * (self.wide - 0.1), z);
                rods(m, &[at(-1.8, low + 0.6), at(-1.6, low - 3.6), at(1.6, low - 3.6), at(1.8, low + 0.6)], 0.28, alike(RAIL));
                let z = (self.top + low) * 0.5 + 0.2;
                grab(m, vec3(x, s * self.wide, z), Vec3::X, Vec3::Y * s, [4.2, 0.9], 0.2, alike(RAIL));
                grab(m, vec3(t * (self.end + 0.5), s * (self.wide - 7.4), z), Vec3::Y, Vec3::X * t, [4.2, 0.9], 0.2, alike(RAIL));
                let corner = vec3(t * (self.end + 0.3), s * (self.wide - 2.0), z);
                drum(m, corner, corner + Vec3::X * t * 0.9, 1.25, 10, alike(part));
            }
        }
    }

    /// The hand brake at one end: a staff with a wheel on top.
    fn staff(&self, m: &mut Mesh, y: f32, high: f32) {
        let x = self.end + 1.2;
        let head = vec3(x, y, self.top + high);
        rods(m, &[vec3(x, y, self.top - 4.6), head], 0.3, mark(RAIL));
        wheel(m, head + Vec3::Z * 0.2, Vec3::Z, 2.9, mark(RAIL));
        block(m, vec3(self.end + 0.8, y, self.top - 0.4), vec3(1.6, 1.8, 0.6), mark(RAIL));
        drum(m, vec3(x, y, self.top), vec3(x, y, self.top + 0.8), 1.0, 8, mark(RAIL));
    }
}

/// A skin over rings of as many points each, from one end to the other: logs, canvas, bodies of motor
/// cars. It is smooth where it bends less than some 45 degrees. Turning the same way round as a right
/// hand that points along.
pub(crate) fn skin(m: &mut Mesh, rings: &[Vec<Vec3>], side: impl Fn(usize, usize) -> [f32; 2], ends: [f32; 2]) {
    let n = rings[0].len();
    let quad = |r: usize, k: usize| [rings[r][k], rings[r][(k + 1) % n], rings[r + 1][(k + 1) % n], rings[r + 1][k]];
    let flat = |r: usize, k: usize| {
        let [a, b, c, d] = quad(r, k);
        (c - a).cross(d - b).normalize_or_zero()
    };
    let flats: Vec<Vec<Vec3>> = (0..rings.len() - 1).map(|r| (0..n).map(|k| flat(r, k)).collect()).collect();
    let round = |r: usize, k: usize, own: Vec3| {
        let mut sum = own;
        for r in [r.wrapping_sub(1), r] {
            for k in [(k + n - 1) % n, k] {
                let f = flats.get(r).map_or(Vec3::ZERO, |f| f[k]);
                if f.dot(own) > 0.7 && f != own {
                    sum += f;
                }
            }
        }
        sum.normalize_or(own)
    };
    for (r, row) in flats.iter().enumerate() {
        for (k, &own) in row.iter().enumerate() {
            let q = quad(r, k);
            let corners = [round(r, k, own), round(r, (k + 1) % n, own), round(r + 1, (k + 1) % n, own), round(r + 1, k, own)];
            for t in [[0, 1, 2], [0, 2, 3]] {
                let p = t.map(|i| q[i]);
                let across = (p[1] - p[0]).cross(p[2] - p[0]);
                if across.length() < 1e-5 {
                    continue;
                }
                let across = across.normalize();
                m.face(&p, across, |_| side(r, k));
                let at = m.normals.len() - 3;
                for (to, i) in m.normals[at..].iter_mut().zip(t) {
                    let smooth = corners[i];
                    *to = if smooth.dot(across) > 0.1 { smooth } else { across }.to_array();
                }
            }
        }
    }
    // both ends, from side to side in a zigzag, since they need not lie flat
    let zigzag: Vec<usize> = (0..n).map(|i| if i % 2 == 0 { i / 2 } else { n - 1 - i / 2 }).collect();
    let last = rings.len() - 1;
    for (ring, inner) in [(&rings[0], &rings[1]), (&rings[last], &rings[last - 1])] {
        let out = ring.iter().sum::<Vec3>() - inner.iter().sum::<Vec3>();
        for t in zigzag.windows(3) {
            let t = [ring[t[0]], ring[t[1]], ring[t[2]]];
            let across = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            if across != Vec3::ZERO {
                m.face(&t, if across.dot(out) < 0.0 { -across } else { across }, |_| ends);
            }
        }
    }
}

/// A wheel or a lamp from its inner end to its outer one. The inner end is roughly shut: one sees it only
/// from below, through the motor car.
fn stub(m: &mut Mesh, from: Vec3, to: Vec3, r: f32, sides: usize, part: u8) {
    let long = (to - from).length();
    let axis = (to - from) / long;
    turned(m, from, axis, &[(0.0, r), (long, r), (long, 0.0)], sides, |_| alike(part));
    let across = axis.any_orthonormal_vector();
    let end: Vec<Vec3> = (0..6).map(|k| from + Quat::from_axis_angle(axis, k as f32 * TAU / 6.0) * across * r).collect();
    m.face(&end, -axis, |_| alike(IRON));
}

/// How the parts of `Frame`, chains and timber are painted.
fn common(p: &mut Canvas) {
    let own = Wear::default();
    p.wear = match p.part() {
        DECK => Wear { grime: 0.5, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.3, rust: 0.05, ..own },
        CHAIN | TIMBER => Wear { grime: 0.35, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.3, rust: 0.2, ..own },
        PAINT => Wear { grime: 0.55, dust: 0.3, soot: 0.0, rain: 0.2, edges: 0.7, rust: 0.4, ..own },
        _ => Wear { grime: 0.5, dust: 0.4, soot: 0.0, rain: 0.2, edges: 0.5, ..own },
    };
    p.all(&[PAINT], |d, s| d.paint(s));
    p.all(&[IRON], |d, s| d.iron(s));
    p.all(&[RAIL], |d, s| d.painted(s, [52, 51, 52]));
    p.all(&[GEAR], |d, s| d.painted(s, [60, 58, 57]));
    p.all(&[CHAIN], |d, s| {
        d.cast(s);
        // links, every second one on edge
        let link = ((s.flat[0] * 0.9).fract().abs() - 0.5).abs();
        d.light(0.55 + 1.1 * link);
    });
    p.all(&[TIMBER], |d, s| fresh(d, s, [146, 122, 90], 40.0));
}

/// Boards across the car that loads have worn, with bolts along two lines `bolts` from the middle.
fn deck(d: &mut Dab, s: &Spot, bolts: f32) {
    d.planks(s, Boards { wide: 2.5, upright: true, joint: 0.3 });
    let [a, b] = s.flat;
    let k = (a / 2.5).floor();
    d.light(0.86 + 0.4 * NOISE.pick((k + 90.0) as usize, 5));
    // the middle is rubbed pale, the sides are dark from oil and wet
    let worn = NOISE.rough(a * 0.07 + 20.0, b * 0.11);
    d.mix([92, 80, 66], 0.55 * ramp(worn, 0.55, 0.3));
    d.mix([160, 146, 122], 0.35 * ramp(worn, 0.5, 0.75));
    let off = (a - (k + 0.5) * 2.5).hypot(b.abs() - bolts);
    d.mix([58, 48, 42], ramp(off, 0.3, 0.18));
}

/// Sawn wood that was never painted, its grain along the longer side of the face: `wide` is a board.
pub(crate) fn fresh(d: &mut Dab, s: &Spot, rgb: Rgb, wide: f32) {
    d.planks(s, Boards { wide, upright: false, joint: 0.22 });
    let [a, b] = s.flat;
    let light = (d.rgb.x / 128.0).clamp(0.3, 1.5);
    let grain = NOISE.at(b * 7.0 + 3.0, a * 0.3) * 0.6 + NOISE.at(b * 15.0, a * 0.7) * 0.4;
    d.rgb = Vec3::from(rgb.map(f32::from)) * (0.35 + 0.65 * light) * (0.86 + 0.28 * grain);
}

/// Bake a car and its load in one picture.
fn baked(mut meshes: Vec<Mesh>, frame: &Frame, fine: &dyn Fn(u8) -> f32, paint: impl Fn(&mut Canvas)) -> Built {
    // (loads may be open where nobody looks)
    #[cfg(test)]
    assert_eq!(crate::bake::shapes::closed(&meshes[0]), Ok(()));
    let plan = Plan {
        size: [2048, 1024],
        share: Share::Turned,
        most: 11.0,
        fine,
        also: &[&crate::bake::shapes::bogies([frame.pin, -frame.pin])],
        loose: 1,
    };
    let baked = bake(&mut meshes.iter_mut().collect::<Vec<_>>(), &plan, |p| {
        common(p);
        paint(p);
    });
    Built { meshes, baked, more: Vec::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const ALL: [Kind; 11] = [
        Kind::Steel,
        Kind::Goods,
        Kind::Logs,
        Kind::Paper,
        Kind::OldAutos,
        Kind::Autos,
        Kind::Stock,
        Kind::Pigs,
        Kind::Grain,
        Kind::Hopper,
        Kind::Milk,
    ];

    #[test]
    fn they_keep_to_their_length_and_have_no_holes() {
        for kind in ALL {
            for length in [94.5, 118.6] {
                let built = build(kind, length);
                let all = || built.meshes.iter().flat_map(|m| &m.positions);
                let reach = |k: usize| all().map(|p| p[k].abs()).fold(0.0, f32::max);
                let at = format!("{kind:?} {length}: {} {} {}", reach(0), reach(1), reach(2));
                assert!(reach(0) < length * 0.5 + 0.6 && reach(1) < 20.0 && reach(2) < 56.0, "{at}");
                assert!(all().all(|p| p[2] > 5.0), "{at}");
                let count: usize = built.meshes.iter().map(|m| m.triangles.len()).sum();
                // (twenty pigs take more than what other cars carry)
                let most = if kind == Kind::Pigs { 5600 } else { 5000 };
                assert!(count < most, "{at}: {count} triangles");
                assert!(built.meshes.iter().flat_map(|m| m.uvs.iter().flatten()).all(|v| (0.0..=1.0).contains(v)), "{at}");
            }
        }
    }
}
