//! Cattle and pigs as they stand in our cars.
use crate::bake::shapes::{bar, rods};
use crate::bake::stuff::{NOISE, chance, ramp};
use crate::bake::{Canvas, Dab, Spot, Wear, alike, mark};
use crate::goods::skin;
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec2, Vec3, vec2, vec3};

/// Parts of a car's picture: legs, horns, then a hide for each of the cattle and for each coat of the
/// pigs.
pub(crate) const LEG: u8 = 100;
pub(crate) const HORN: u8 = 101;
pub(crate) const HIDE: u8 = 102;

pub(crate) struct Beast {
    /// Where its middle is on the floor.
    pub at: Vec3,
    /// Which way it looks, along or across the car, and how far it turns from that.
    pub way: Vec2,
    pub turn: f32,
    pub coat: usize,
}

impl Beast {
    /// A place on its body, `x` to its head, on the car.
    fn place(&self, x: f32, y: f32, z: f32) -> Vec3 {
        let p = self.way.rotate(vec2(self.turn.cos(), self.turn.sin()).rotate(vec2(x, y)));
        self.at + vec3(p.x, p.y, z)
    }

    /// And back.
    fn own(&self, p: Vec3) -> Vec3 {
        let p = p - self.at;
        let on = vec2(self.way.x, -self.way.y).rotate(p.truncate());
        vec3(on.x, on.y, p.z)
    }
}

/// Cuts through an animal: how far along, how high its middle, half its width and half its height.
type Cut = [f32; 4];

const TRUNK: [Cut; 5] =
    [[-10.8, 15.2, 2.8, 3.2], [-8.6, 14.6, 4.7, 5.2], [-1.0, 13.8, 5.4, 5.8], [6.4, 14.4, 4.2, 5.4], [10.8, 17.2, 2.2, 3.2]];
const SKULL: [Cut; 3] = [[9.8, 19.4, 2.0, 2.6], [13.0, 19.0, 2.0, 2.3], [16.8, 16.0, 1.3, 1.5]];

/// A pig is long and round on short legs, its head low.
const BARREL: [Cut; 5] = [[-6.8, 6.3, 1.5, 2.0], [-5.4, 6.1, 2.6, 3.1], [-0.6, 5.9, 2.9, 3.3], [3.4, 6.0, 2.5, 3.0], [5.6, 6.3, 1.7, 2.3]];
const SNOUT: [Cut; 3] = [[5.2, 6.4, 1.7, 2.1], [7.2, 5.8, 1.3, 1.5], [9.2, 4.9, 0.7, 0.8]];

/// How far its snout reaches from its middle, and its tail.
pub(crate) const PIG: [f32; 2] = [9.2, 6.8];
pub(crate) const COW: [f32; 2] = [16.8, 10.8];

fn ring(b: &Beast, &[x, z, w, h]: &Cut, n: usize) -> Vec<Vec3> {
    let round = |i: usize| {
        let (s, co) = (std::f32::consts::TAU * (i as f32 + 0.5) / n as f32).sin_cos();
        // flat along the back and the belly
        b.place(x, co.signum() * co.abs().powf(0.8) * w, z + s.signum() * s.abs().powf(0.8) * h)
    };
    (0..n).map(round).collect()
}

/// One of the cattle, the `k`-th of its car. `legs`: can one see these?
pub(crate) fn cow(m: &mut Mesh, b: &Beast, k: usize, legs: bool) {
    let hide = mark(HIDE + k as u8);
    skin(m, &TRUNK.iter().map(|r| ring(b, r, 7)).collect::<Vec<_>>(), |_, _| hide, hide);
    skin(m, &SKULL.iter().map(|r| ring(b, r, 5)).collect::<Vec<_>>(), |_, _| hide, hide);
    let along = b.place(1.0, 0.0, 0.0) - b.at;
    for (x, y) in [(-8.0, 2.6), (-8.4, -2.6), (6.0, 2.4), (5.4, -2.4)].into_iter().filter(|_| legs) {
        bar(m, b.place(x, y, 0.0), b.place(x, y, 10.8), along, [1.5, 1.9], alike(LEG));
    }
    bar(m, b.place(11.6, -3.8, 21.4), b.place(11.6, 3.8, 21.4), Vec3::Z, [0.7, 0.7], alike(HORN));
}

/// A pig. `legs`: can one see them? Those to the middle of the car are left out.
pub(crate) fn pig(m: &mut Mesh, b: &Beast, legs: bool) {
    let hide = alike(HIDE + b.coat as u8);
    skin(m, &BARREL.iter().map(|r| ring(b, r, 6)).collect::<Vec<_>>(), |_, _| hide, hide);
    skin(m, &SNOUT.iter().map(|r| ring(b, r, 4)).collect::<Vec<_>>(), |_, _| hide, hide);
    let out = 1.4 * (b.way.x * b.at.y).signum();
    for (x, y) in [(-4.4, out), (3.0, out)].into_iter().filter(|_| legs) {
        rods(m, &[b.place(x, y, 0.0), b.place(x, y, 4.2)], 0.6, hide);
    }
    for y in [-1.1, 1.1] {
        rods(m, &[b.place(5.6, y, 7.4), b.place(6.8, y * 1.35, 8.9)], 0.5, hide);
    }
}

/// Two rows of pigs from `from` to `to` along the car, `y` to each side of its middle on a floor at `z`:
/// close together, heads both ways.
pub(crate) fn pen([from, to]: [f32; 2], y: f32, z: f32, seed: f32) -> Vec<Beast> {
    const STEP: f32 = 16.2;
    let long = to - from;
    let n = ((long - 3.0) / STEP).floor().max(1.0);
    let step = (long - 1.0) / n;
    let one = |(row, s): (usize, f32), k: i32| {
        let luck = chance(k as f32 + seed, s * 3.0 + seed);
        let way = if luck > 0.42 { 1.0 } else { -1.0 };
        let mid = from + 0.5 + step * (k as f32 + 0.5);
        // (its snout reaches farther than its tail)
        let at = vec3(mid - way * (PIG[0] - PIG[1]) * 0.5 + 1.4 * (chance(seed, k as f32 * 7.0) - 0.5), s * y, z);
        Beast { at, way: vec2(way, 0.0), turn: 0.0, coat: [0, 1, 0, 2, 0, 1, 3, 0][(k as usize * 3 + row * 5 + seed as usize) % 8] }
    };
    [-1.0, 1.0].into_iter().enumerate().flat_map(|row| (0..n as i32).map(move |k| one(row, k))).collect()
}

/// Light and dark hair: black and white, brown with a white face, red, dun, black.
const COATS: [[Rgb; 2]; 7] = [
    [[228, 222, 210], [30, 27, 26]],
    [[196, 116, 62], [238, 230, 214]],
    [[230, 224, 212], [142, 74, 42]],
    [[222, 186, 134], [240, 220, 186]],
    [[228, 222, 210], [34, 30, 28]],
    // those with more white, which are seen best: some black, some red
    [[240, 236, 226], [30, 27, 26]],
    [[242, 236, 224], [176, 92, 50]],
];
/// Pigs: white ones that look pink, paler ones, red, and black with a white belt.
const SKINS: [[Rgb; 2]; 4] = [
    [[242, 194, 174], [214, 150, 130]],
    [[246, 212, 192], [206, 160, 136]],
    [[176, 96, 62], [120, 62, 42]],
    [[52, 46, 46], [224, 196, 180]],
];

fn wear(p: &mut Canvas) {
    if p.part() >= HIDE {
        p.wear = Wear { grime: 0.1, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, shade: 0.35, ..Wear::default() };
    }
}

/// `shade`: how much of it is painted on them, little where they are to be seen between slats.
pub(crate) fn paint_cattle(p: &mut Canvas, herd: &[Beast], shade: f32) {
    wear(p);
    p.wear.shade = if p.part() >= HIDE { shade } else { p.wear.shade };
    for (k, a) in herd.iter().enumerate() {
        p.all(&[HIDE + k as u8], |d, s| hide(d, s, a, k as f32));
    }
    let floor = herd.first().map_or(0.0, |a| a.at.z);
    p.all(&[LEG], |d, s| {
        d.painted(s, [116, 84, 60]);
        d.mix([40, 34, 30], ramp(s.at.z, floor + 2.4, floor + 1.0));
    });
    p.all(&[HORN], |d, s| d.painted(s, [206, 194, 166]));
}

pub(crate) fn paint_pigs(p: &mut Canvas, herd: &[Beast]) {
    wear(p);
    // (light enough to be seen in there from afar)
    p.wear.shade = if p.part() >= HIDE { 0.2 } else { p.wear.shade };
    for (coat, [main, other]) in SKINS.into_iter().enumerate() {
        p.all(&[HIDE + coat as u8], |d, s| {
            let off = |b: &Beast| (b.at + Vec3::Z * 6.0 - s.at).length();
            let Some(b) = herd.iter().filter(|b| b.coat == coat).min_by(|a, b| off(a).total_cmp(&off(b))) else { return };
            let q = b.own(s.at);
            d.painted(s, main);
            (d.shine, d.mirror) = (26.0, 0.0);
            d.high *= 0.3;
            if coat == 3 {
                d.mix(other, ramp((q.x - 2.4).abs(), 2.0, 1.7));
            } else {
                d.mix(other, 0.5 * ramp(NOISE.rough(q.x * 0.3 + 4.0, q.z * 0.4 + q.y * 0.2), 0.45, 0.7));
            }
            d.light(0.92 + 0.16 * NOISE.at(q.x * 1.6, q.z * 3.0));
            // the snout, and dirt from the floor
            d.mix([190, 116, 104], 0.7 * ramp(q.x, 8.6, 9.0));
            d.mix([86, 66, 48], 0.6 * ramp(q.z + 1.6 * NOISE.at(q.x, q.y), 4.0, 1.6));
        });
    }
}

fn hide(d: &mut Dab, s: &Spot, c: &Beast, seed: f32) {
    let [main, other] = COATS[c.coat];
    let p = c.own(s.at);
    let (x, z) = (p.x, p.z);
    d.painted(s, main);
    d.shine = 24.0;
    d.mirror = 0.0;
    d.high *= 0.3;
    let patch = match c.coat {
        // broad patches; a white face and belly; hardly any
        0 | 2 | 4 => ramp(NOISE.rough(x * 0.14 + seed * 7.0, z * 0.13 + (s.at.y - c.at.y) * 0.1), 0.47, 0.51),
        5 | 6 => ramp(NOISE.rough(x * 0.14 + seed * 7.0, z * 0.13 + (s.at.y - c.at.y) * 0.1), 0.54, 0.58),
        1 => ramp(x, 9.6, 10.4).max(ramp(z, 10.4, 9.4)),
        _ => 0.7 * ramp(NOISE.rough(x * 0.2 + seed, z * 0.2), 0.4, 0.7),
    };
    d.mix(other, patch);
    d.light(0.9 + 0.2 * NOISE.at(x * 1.4, z * 3.0));
    d.mix([60, 46, 40], ramp(x, 16.0, 16.6));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pigs_stand_within_their_pen() {
        for to in [38.0, 41.0, 54.0] {
            let herd = pen([-to, to], 7.6, 20.0, 1.0);
            assert!(herd.len() >= 8, "{}", herd.len());
            for b in &herd {
                let mut m = Mesh::default();
                pig(&mut m, b, true);
                assert!(m.triangles.len() < 130, "{}", m.triangles.len());
                for p in &m.positions {
                    assert!(p[0].abs() < to && (4.0..11.5).contains(&p[1].abs()) && (19.9..30.0).contains(&p[2]), "{p:?}");
                }
            }
        }
    }

    #[test]
    fn a_place_on_an_animal_is_found_again() {
        for way in [vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0)] {
            let b = Beast { at: vec3(3.0, -4.0, 12.0), way, turn: 0.0, coat: 0 };
            assert!((b.own(b.place(5.0, 2.0, 7.0)) - vec3(5.0, 2.0, 7.0)).length() < 1e-4);
        }
    }
}
