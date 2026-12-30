//! What is seen in the windows of European coaches: compartments with people facing each other, the
//! frosted glass of a washroom, racks and sacks behind the bars of a mail car. One picture for an empty
//! car, one for a full one with its lamps on.
use crate::bake::stuff::{NOISE, ramp};
use crate::riders::{Light, Pose, UNIFORM, Who, mix, rider};
use crate::steel::Picture;
use crate::wagon_model::Mesh;
use macroquad::math::Vec3;

pub const SIZE: [usize; 2] = [1024, 256];
/// The compartments that differ.
pub const ROOMS: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pane {
    Room(usize),
    /// The door at an end, seen through to the other side.
    Door,
    Frosted,
    /// A small window with bars.
    Bars(usize),
    /// The guard's look-out on the roof.
    Lookout,
    /// In the door of a mail car.
    Hatch,
}

impl Pane {
    /// Its place on the picture: left, top, width and height.
    fn place(self) -> [f32; 4] {
        match self {
            Self::Room(k) => [(k % ROOMS) as f32 * 146.0, 0.0, 143.0, 146.0],
            Self::Door => [0.0, 150.0, 44.0, 106.0],
            Self::Frosted => [48.0, 150.0, 48.0, 106.0],
            Self::Bars(k) => [100.0 + (k % 4) as f32 * 88.0, 150.0, 84.0, 106.0],
            Self::Lookout => [456.0, 150.0, 124.0, 54.0],
            Self::Hatch => [584.0, 150.0, 42.0, 106.0],
        }
    }

    fn all() -> impl Iterator<Item = Self> {
        let few = [Self::Door, Self::Frosted, Self::Lookout, Self::Hatch];
        (0..ROOMS).map(Self::Room).chain((0..4).map(Self::Bars)).chain(few)
    }
}

/// A pane on a side of the car, `at` its middle, or on an end if `out` is along the car.
pub fn put(m: &mut Mesh, at: Vec3, out: Vec3, [w, h]: [f32; 2], pane: Pane) {
    let right = Vec3::Z.cross(out);
    let points = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(a, b)| at + right * a * w + Vec3::Z * b * h);
    show(m, at, out, [w, h], pane, &points);
}

/// The same with round corners.
pub fn put_round(m: &mut Mesh, at: Vec3, out: Vec3, [w, h]: [f32; 2], r: f32, pane: Pane) {
    let right = Vec3::Z.cross(out);
    let points: [Vec3; 12] = std::array::from_fn(|k| {
        // three points at each corner
        let (s, t) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][k / 3];
        let (up, along) = ((k / 3 * 90 + k % 3 * 45) as f32).to_radians().sin_cos();
        at + right * (s * (w * 0.5 - r) + along * r) + Vec3::Z * (t * (h * 0.5 - r) + up * r)
    });
    show(m, at, out, [w, h], pane, &points);
}

fn show(m: &mut Mesh, at: Vec3, out: Vec3, [w, h]: [f32; 2], pane: Pane, points: &[Vec3]) {
    let right = Vec3::Z.cross(out);
    let [x, y, wide, high] = pane.place();
    m.face(points, out, |p| {
        let (a, b) = ((p - at).dot(right) / w + 0.5, 0.5 - (p.z - at.z) / h);
        [(x + 0.5 + a * (wide - 1.0)) / SIZE[0] as f32, (y + 0.5 + b * (high - 1.0)) / SIZE[1] as f32]
    });
}

/// How a car's windows look: before 1950, or after.
#[derive(Clone, Copy)]
pub struct Look {
    pub late: bool,
    /// The bar between the panes and what is behind them.
    pub bar: Light,
    /// How far down it is, 0 to 1.
    pub at: f32,
}

/// The glass of an empty car and that of a full one.
pub fn pictures(look: Look) -> [Picture; 2] {
    [false, true].map(|full| {
        let mut out = [40, 38, 36, 255].repeat(SIZE[0] * SIZE[1]);
        for pane in Pane::all() {
            let [l, t, w, h] = pane.place();
            // (a little over its border too)
            let (x1, y1) = (((l + w) as usize + 2).min(SIZE[0]), ((t + h) as usize + 2).min(SIZE[1]));
            for y in (t as usize).saturating_sub(2)..y1 {
                for x in (l as usize).saturating_sub(2)..x1 {
                    // four points of each texel
                    let mut sum = [0.0; 3];
                    for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                        let a = ((x as f32 + dx - l) / w).clamp(0.0, 1.0);
                        let b = ((y as f32 + dy - t) / h).clamp(0.0, 1.0);
                        let c = view(pane, look, a, b, full);
                        sum = [0, 1, 2].map(|k| sum[k] + c[k].clamp(0.0, 255.0) * 0.25);
                    }
                    out[(y * SIZE[0] + x) * 4..][..3].copy_from_slice(&sum.map(|v| v as u8));
                }
            }
        }
        Picture::Packed(crate::dds::pack(SIZE[0], SIZE[1], &out))
    })
}

/// Inside a rounded box: 1, outside: 0.
fn shape([a, b]: [f32; 2], [x, y]: [f32; 2], [w, h]: [f32; 2], r: f32) -> f32 {
    const SOFT: f32 = 0.01;
    let (dx, dy) = ((a - x).abs() - w + r, (b - y).abs() - h + r);
    ramp(dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r, SOFT, -SOFT)
}

fn view(pane: Pane, look: Look, a: f32, b: f32, full: bool) -> Light {
    let mut c = match pane {
        Pane::Room(k) => room(k, look, [a, b], full),
        Pane::Door => door([a, b], full),
        Pane::Frosted => frosted(look, [a, b], full),
        Pane::Bars(k) => return bars(k, [a, b], full),
        Pane::Lookout => lookout([a, b], full),
        Pane::Hatch => hatch([a, b], full),
    };
    if matches!(pane, Pane::Room(_) | Pane::Frosted) {
        // the bar where the upper pane slides, with the shade under it
        c = mix(c, [20.0, 17.0, 14.0], ramp((b - look.at - 0.03).abs(), 0.03, 0.01) * 0.5);
        c = mix(c, look.bar, ramp((b - look.at).abs(), 0.022, 0.014));
        c = mix(c, look.bar.map(|v| v * 1.35), ramp((b - look.at + 0.008).abs(), 0.008, 0.002) * 0.6);
    }
    glaze(c, pane, [a, b], full)
}

/// The shade of the frame and the sky in the glass.
fn glaze(mut c: Light, pane: Pane, [a, b]: [f32; 2], full: bool) -> Light {
    let edge = a.min(1.0 - a).min(b * 0.8).min(1.0 - b);
    c = c.map(|v| v * (0.6 + 0.4 * ramp(edge, 0.0, 0.05)));
    let own = if let Pane::Room(k) = pane { 0.14 * NOISE.pick(k, 40) } else { 0.0 };
    let across = a + b * 0.5 + own;
    let sheen = ramp((across - 0.6).abs(), 0.2, 0.06) * 0.5 + ramp((across - 1.02).abs(), 0.07, 0.02) * 0.4;
    let sky = if full { 0.09 } else { 0.2 + 0.12 * (1.0 - b) };
    mix(c, [176.0, 192.0, 204.0], sheen * sky)
}

/// Warm light that falls off from the lamp at `x`, `y`.
fn glow([a, b]: [f32; 2], [x, y]: [f32; 2], reach: f32) -> Light {
    let near = (1.0 - (a - x).hypot(b - y) / reach).clamp(0.0, 1.0);
    mix([250.0, 194.0, 110.0], [255.0, 238.0, 184.0], near * 1.35)
}

/// A compartment: a bench on each side with its back to the wall, the door to the corridor between.
fn room(k: usize, look: Look, p: [f32; 2], full: bool) -> Light {
    let [a, b] = p;
    let dark: Light = if full { [84.0, 52.0, 30.0] } else { [12.0, 13.0, 14.0] };
    let mut c = if full { glow(p, [0.5, 0.2], 1.15) } else { [25.0, 30.0, 33.0].map(|v| v * (1.25 - 0.5 * b)) };
    // through the door one sees the windows of the corridor
    let way = shape(p, [0.5, 0.56], [0.17, 0.42], 0.01);
    c = mix(c, if full { [246.0, 200.0, 128.0] } else { [18.0, 21.0, 23.0] }, way * 0.45);
    let far = shape(p, [0.5, 0.46], [0.13, 0.2], 0.02);
    c = if full { mix(c, [232.0, 204.0, 146.0], far * 0.4) } else { mix(c, [96.0, 114.0, 122.0], far * 0.75) };
    // racks over both benches, some with bags on them
    for (side, x) in [(0, 0.12), (1, 0.88)] {
        let rack = ramp((a - x).abs(), 0.17, 0.155);
        c = mix(c, dark, rack * ramp((b - 0.19).abs(), 0.013, 0.006) * 0.5);
        if NOISE.pick(k * 3 + side, 21) > 0.3 && full {
            let (wide, high) = (0.07 + 0.05 * NOISE.pick(k, side + 3), 0.035 + 0.02 * NOISE.pick(k, side + 8));
            let colour = [[176.0, 112.0, 68.0], [150.0, 114.0, 82.0], [166.0, 134.0, 90.0]][(k + side) % 3];
            c = mix(c, colour, shape(p, [x + 0.02 - 0.04 * side as f32, 0.18 - high], [wide, high], 0.012) * 0.85);
        }
        // the bench: its back with a white cloth for the head
        let wall = if side == 0 { 0.02 } else { 0.98 };
        let seat = if look.late { [138.0, 72.0, 40.0] } else { [118.0, 80.0, 44.0] };
        let cloth = if full { seat } else { seat.map(|v: f32| v * 0.27) };
        c = mix(c, cloth, shape(p, [wall, 0.86], [0.13, 0.3], 0.05) * 0.94);
        let head = if full { [246.0, 226.0, 184.0] } else { [70.0, 74.0, 74.0] };
        c = mix(c, head, shape(p, [wall, 0.62], [0.11, 0.05], 0.02) * 0.75);
    }
    if full {
        let lamp = shape(p, [0.5, 0.035], [0.15, 0.03], 0.02);
        c = mix(c, [255.0, 251.0, 232.0], lamp);
        // (x and y of the head, its size, which way it looks, who it is)
        let who: &[(f32, f32, f32, f32, usize)] = match k {
            0 => &[(0.24, 0.54, 1.0, 1.0, 0), (0.78, 0.57, 0.94, -1.0, 3)],
            1 => &[(0.75, 0.53, 1.02, -1.0, 5)],
            2 => &[(0.22, 0.56, 0.95, 1.0, 4), (0.8, 0.55, 1.0, -1.0, 0)],
            3 => &[(0.27, 0.53, 1.03, 1.0, 1)],
            4 => &[(0.2, 0.55, 0.96, 1.0, 3), (0.76, 0.63, 0.78, -1.0, 2)],
            5 => &[(0.8, 0.54, 0.98, -1.0, 4), (0.23, 0.54, 0.95, 1.0, 0)],
            _ => &[(0.25, 0.57, 0.93, 1.0, 4), (0.79, 0.52, 1.03, -1.0, 2)],
        };
        for &(x, y, size, face, who) in who {
            c = person(c, p, [x, y], size, face, if look.late { who + 6 } else { who }, Pose::Sits);
        }
    }
    // curtains, drawn back; one compartment has let its blind down
    for (x, side) in [(a, 0), (1.0 - a, 1)] {
        let wide = 0.07 + 0.03 * NOISE.pick(k, 30 + side) + 0.03 * (b - 0.55).abs();
        let fold = 0.78 + 0.22 * ((x * 95.0 + k as f32).sin() * 0.5 + 0.5);
        let cloth = if look.late { [244.0, 184.0, 104.0] } else { [222.0, 128.0, 80.0] };
        let lit = if full { cloth.map(|v: f32| v * fold) } else { cloth.map(|v: f32| v * fold * 0.3) };
        c = mix(c, lit, ramp(x, wide + 0.008, wide - 0.008) * 0.9);
    }
    if !full && matches!(k, 1 | 5) {
        let foot = if k == 1 { 0.42 } else { 0.26 };
        let blind = [126.0, 116.0, 92.0].map(|v: f32| v * (0.86 + 0.1 * (a * 40.0).sin().abs()));
        c = mix(c, blind, ramp(b, foot + 0.008, foot - 0.008) * 0.8);
        c = mix(c, [44.0, 38.0, 30.0], ramp((b - foot).abs(), 0.016, 0.008));
    }
    c
}

fn door(p: [f32; 2], full: bool) -> Light {
    let far = shape(p, [0.52, 0.42], [0.26, 0.3], 0.03);
    if full {
        let c = glow(p, [0.5, 0.1], 1.1).map(|v| v * 0.95);
        let c = mix(c, [150.0, 112.0, 70.0], ramp((p[0] - 0.14).abs(), 0.05, 0.03) * 0.5);
        mix(c, [214.0, 190.0, 146.0], far * 0.35)
    } else {
        mix([24.0, 28.0, 30.0].map(|v| v * (1.2 - 0.4 * p[1])), [84.0, 100.0, 108.0], far * 0.6)
    }
}

/// White glass that lets light through but shows nothing.
fn frosted(look: Look, p: [f32; 2], full: bool) -> Light {
    let grain = 0.96 + 0.08 * NOISE.at(p[0] * 9.0, p[1] * 18.0);
    let clear = !look.late && p[1] < look.at;
    let c: Light = match (full, clear) {
        (true, false) => [252.0, 228.0, 172.0],
        (true, true) => [244.0, 216.0, 160.0],
        (false, false) => [148.0, 154.0, 152.0],
        (false, true) => [70.0, 80.0, 84.0],
    };
    c.map(|v| v * grain * (1.03 - 0.12 * p[1]))
}

/// Pigeonholes for letters, sacks on the table below, and the bars in front.
fn bars(k: usize, p: [f32; 2], full: bool) -> Light {
    let [a, b] = p;
    let mut c = if full { glow(p, [0.5, 0.06], 1.2) } else { [27.0, 31.0, 33.0].map(|v| v * (1.2 - 0.4 * b)) };
    if (0.12..0.6).contains(&b) {
        let (x, z) = (((a * 5.0).fract() - 0.5).abs(), (((b - 0.12) / 0.12).fract() - 0.5).abs());
        let wood = ramp(x.max(z), 0.36, 0.44);
        let (i, j) = ((a * 5.0) as usize, ((b - 0.12) / 0.12) as usize);
        let full_of = NOISE.pick(i + k * 5, j + 60);
        let hole = if full { [206.0, 150.0, 86.0] } else { [15.0, 17.0, 18.0] };
        let letters = if full { [252.0, 238.0, 206.0] } else { [62.0, 64.0, 60.0] };
        let low = 1.0 - ((b - 0.12) / 0.12).fract();
        c = mix(hole, letters, ramp(full_of * 0.9 - low, 0.0, 0.06) * 0.85);
        c = mix(c, if full { [238.0, 186.0, 112.0] } else { [40.0, 38.0, 34.0] }, wood);
    }
    let sacks: &[(f32, f32, f32)] = match k % 4 {
        0 => &[(0.28, 0.9, 0.24), (0.74, 0.94, 0.26)],
        1 => &[(0.2, 0.96, 0.22), (0.56, 0.88, 0.25), (0.92, 0.95, 0.2)],
        2 => &[(0.7, 0.9, 0.28)],
        _ => &[(0.36, 0.93, 0.26), (0.84, 0.98, 0.22)],
    };
    for &(x, y, r) in sacks {
        let off = ((a - x) / r).hypot((b - y) / (r * 0.8));
        let fold = 0.85 + 0.2 * NOISE.at(a * 11.0 + k as f32 * 5.0, b * 7.0);
        let cloth = if full { [186.0, 138.0, 82.0] } else { [44.0, 42.0, 37.0] };
        c = mix(c, cloth.map(|v: f32| v * fold), ramp(off, 1.02, 0.96));
    }
    if full && k % 2 == 1 {
        c = person(c, p, [0.62, 0.4], 1.35, -1.0, 12, Pose::Sorts);
    }
    c = glaze(c, Pane::Bars(k), p, full);
    let bar = (0..5).map(|i| (a - (i as f32 + 0.5) / 5.0).abs()).fold(1.0, f32::min);
    c = mix(c, [58.0, 56.0, 54.0], ramp(bar, 0.022, 0.011));
    mix(c, [66.0, 64.0, 61.0], ramp((b - 0.5).abs(), 0.022, 0.014))
}

fn lookout(p: [f32; 2], full: bool) -> Light {
    if !full {
        return [58.0, 70.0, 76.0].map(|v| v * (1.15 - 0.6 * p[1]));
    }
    let c = glow([p[0], p[1] * 0.5], [0.5, 0.05], 1.0);
    // (this window is wider than high)
    person(c, [(p[0] - 0.5) * 2.2 + 0.5, p[1]], [0.45, 0.52], 1.9, 1.0, 12, Pose::Sits)
}

fn hatch(p: [f32; 2], full: bool) -> Light {
    let mut c = if full { glow(p, [0.5, 0.05], 1.1) } else { [28.0, 32.0, 34.0].map(|v| v * (1.2 - 0.4 * p[1])) };
    let shelf = ramp((p[1] - 0.52).abs(), 0.022, 0.012).max(ramp((p[1] - 0.3).abs(), 0.018, 0.01));
    c = mix(c, if full { [140.0, 98.0, 58.0] } else { [14.0, 15.0, 16.0] }, shelf * 0.7);
    let sack = ramp(((p[0] - 0.4) / 0.5).hypot((p[1] - 0.98) / 0.24), 1.02, 0.95);
    mix(c, if full { [160.0, 120.0, 76.0] } else { [44.0, 42.0, 38.0] }, sack)
}

/// Somebody with the middle of the head at `x`, `y`, who looks to the right if `face` is 1, to the left
/// if -1. The first six are dressed for 1930, the next for 1960, the last works on the train.
fn person(c: Light, [a, b]: [f32; 2], [x, y]: [f32; 2], size: f32, face: f32, who: usize, pose: Pose) -> Light {
    use Who::*;
    const LOOKS: [Who; 13] = [Soft, Round, Cap, Bare, Bun, Soft, Bare, Bun, Long, Bare, Long, Bare, Cap];
    let r = 0.076 * size;
    rider(c, [(a - x) / r * face, (b - y) / r], LOOKS[who], if who == 12 { UNIFORM } else { who % 6 }, pose)
}
