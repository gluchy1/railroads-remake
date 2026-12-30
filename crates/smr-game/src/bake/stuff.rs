//! What the cars are made of: paint on steel and on boards, bare metals, roofs, rubber, coal. Each
//! fills in a texel's colour, shine, reflection and height from where it lies on the car.
use super::{Dab, Spot};
use crate::wagon_model::Rgb;
use macroquad::math::Vec3;
use std::sync::LazyLock;

pub struct Noise(Vec<f32>);

const SIDE: usize = 256;

pub static NOISE: LazyLock<Noise> =
    LazyLock::new(|| Noise((0..SIDE * SIDE).map(|k| chance((k % SIDE) as f32, (k / SIDE) as f32 + 0.5)).collect()));

impl Noise {
    /// Smooth and between 0 and 1, a new value at each whole number.
    pub fn at(&self, x: f32, y: f32) -> f32 {
        let (i, j) = (x.floor(), y.floor());
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        let (s, t) = (ease(x - i), ease(y - j));
        let (i, j) = (i as i32 as usize, j as i32 as usize);
        let cell = |a: usize, b: usize| self.0[(j.wrapping_add(b) & (SIDE - 1)) * SIDE + (i.wrapping_add(a) & (SIDE - 1))];
        let row = |b| cell(0, b) * (1.0 - s) + cell(1, b) * s;
        row(0) * (1.0 - t) + row(1) * t
    }

    /// The value at a cell, not smoothed.
    pub fn pick(&self, x: usize, y: usize) -> f32 {
        self.0[(y & (SIDE - 1)) * SIDE + (x & (SIDE - 1))]
    }

    /// The same with finer grain in it.
    pub fn rough(&self, x: f32, y: f32) -> f32 {
        self.at(x, y) * 0.5 + self.at(x * 2.1 + 17.0, y * 2.1 + 5.0) * 0.28 + self.at(x * 4.3 + 41.0, y * 4.3 + 29.0) * 0.22
    }
}

/// The same number from 0 to 1 for the same place.
pub fn chance(a: f32, b: f32) -> f32 {
    let n =
        ((a * 97.0).round() as i32).wrapping_mul(374_761_393).wrapping_add(((b * 89.0).round() as i32).wrapping_mul(668_265_263)) as u32;
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0
}

/// 0 below `from`, 1 above `to`, or the other way round.
pub fn ramp(v: f32, from: f32, to: f32) -> f32 {
    ((v - from) / (to - from)).clamp(0.0, 1.0)
}

pub const RUST: Rgb = [116, 66, 38];
pub const DUST: Rgb = [138, 122, 99];
pub const GRIME: Rgb = [38, 34, 30];
pub const SOOT: Rgb = [27, 26, 26];

/// Boards side by side: how wide one is, whether they stand, and how deep the joints between them are.
#[derive(Clone, Copy)]
pub struct Boards {
    pub wide: f32,
    pub upright: bool,
    pub joint: f32,
}

impl Dab {
    /// Fresh stuff of one colour in place of what is there.
    fn is(&mut self, rgb: Rgb, shine: f32, mirror: f32) {
        *self = Self { rgb: Vec3::from(rgb.map(f32::from)), shine, mirror, high: self.high, ..Self::default() };
    }

    /// The main colour of the car on a sheet of steel: a little uneven, thicker here than there.
    pub fn paint(&mut self, s: &Spot) {
        self.is([0; 3], 54.0, 52.0);
        self.body = 1.0;
        self.coat_of_paint(s);
    }

    /// The same in a colour that never changes.
    pub fn painted(&mut self, s: &Spot, rgb: Rgb) {
        self.is(rgb, 54.0, 42.0);
        self.coat_of_paint(s);
    }

    /// The same in the second colour, which goes with the main one.
    pub fn second(&mut self, s: &Spot) {
        self.is([0; 3], 54.0, 46.0);
        self.other = 1.0;
        self.coat_of_paint(s);
    }

    fn coat_of_paint(&mut self, s: &Spot) {
        let [a, b] = s.flat;
        let wave = NOISE.at(a * 0.13 + 9.0, b * 0.17);
        let faded = NOISE.rough(a * 0.31, b * 0.23 + 60.0);
        let grain = NOISE.at(a * 9.1, b * 9.7);
        self.light(0.9 + 0.13 * faded + 0.05 * wave + 0.06 * (grain - 0.5));
        self.high += 0.09 * wave + 0.035 * NOISE.at(a * 0.55, b * 0.6);
        self.mirror *= 0.72 + 0.5 * NOISE.rough(a * 0.4 + 30.0, b * 0.3);
        self.shine *= 0.85 + 0.3 * faded;
    }

    /// Black paint on the frame and all under the floor, dull, with rust coming through.
    pub fn iron(&mut self, s: &Spot) {
        self.is([44, 42, 41], 42.0, 15.0);
        let [a, b] = s.flat;
        let n = NOISE.rough(a * 0.5 + s.at.y * 0.3, b * 0.5 + 12.0);
        let grain = NOISE.at(a * 5.0, b * 5.0 + s.at.y);
        self.light(0.78 + 0.34 * n + 0.12 * (grain - 0.5));
        self.rust(s, 0.4);
        self.high += 0.03 * grain;
    }

    /// Cast iron and steel that is never painted: rough, brown.
    pub fn cast(&mut self, s: &Spot) {
        self.is([66, 58, 51], 40.0, 12.0);
        let [a, b] = s.flat;
        let grain = NOISE.rough(a * 3.1, b * 3.3 + s.at.y);
        self.light(0.7 + 0.5 * grain);
        self.rust(s, 0.8);
        self.high += 0.06 * grain;
    }

    /// Zinc on steel: light, with its flowers.
    pub fn zinc(&mut self, s: &Spot) {
        self.is([142, 146, 148], 96.0, 74.0);
        let [a, b] = s.flat;
        let flower = NOISE.at(a * 2.3, b * 2.3);
        self.light(0.8 + 0.16 * flower + 0.14 * NOISE.rough(a * 0.3, b * 0.3 + 5.0));
        self.mirror *= 0.6 + 0.6 * flower;
    }

    /// Bare stainless steel, brushed along the car.
    pub fn stainless(&mut self, s: &Spot) {
        self.is([150, 152, 154], 110.0, 104.0);
        let [a, b] = s.flat;
        let brush = NOISE.at(a * 0.4, b * 7.0);
        self.light(0.88 + 0.12 * brush + 0.06 * NOISE.rough(a * 0.2, b * 0.3));
        self.mirror *= 0.8 + 0.3 * brush;
    }

    /// Brass or bronze.
    pub fn brass(&mut self, s: &Spot) {
        self.is([150, 118, 62], 110.0, 84.0);
        let [a, b] = s.flat;
        self.light(0.74 + 0.36 * NOISE.rough(a * 0.6, b * 0.6 + 77.0));
    }

    /// Black rubber or canvas between the cars.
    pub fn rubber(&mut self, s: &Spot) {
        self.is([37, 36, 36], 30.0, 6.0);
        let [a, b] = s.flat;
        self.light(0.8 + 0.4 * NOISE.rough(a * 1.1, b * 0.7));
        self.high += 0.05 * NOISE.at(a * 2.0, b * 2.0);
    }

    /// Sheets of a roof under black or grey paint: soot fills it, weather opens it.
    pub fn roof(&mut self, s: &Spot, rgb: Rgb) {
        self.is(rgb, 58.0, 30.0);
        let [a, b] = s.flat;
        let (big, fine) = (NOISE.rough(a * 0.16 + 4.0, b * 0.2), NOISE.rough(a * 1.6, b * 1.3 + 40.0));
        self.light(0.74 + 0.38 * big + 0.16 * fine);
        self.mirror *= 0.5 + 0.9 * big;
        self.high += 0.12 * NOISE.at(a * 0.3, b * 0.4) + 0.03 * fine;
    }

    /// Canvas on boards, soaked with paint or tar.
    pub fn canvas(&mut self, s: &Spot, rgb: Rgb) {
        self.is(rgb, 34.0, 8.0);
        let [a, b] = s.flat;
        let weave = NOISE.at(a * 6.0, b * 6.0);
        self.light(0.76 + 0.36 * NOISE.rough(a * 0.2, b * 0.24 + 3.0) + 0.1 * weave);
        self.high += 0.05 * weave + 0.1 * NOISE.at(a * 0.35, b * 0.4);
    }

    /// Lumps of coal or stones.
    pub fn lumps(&mut self, s: &Spot, rgb: Rgb) {
        self.is(rgb, 60.0, 22.0);
        let [a, b] = s.flat;
        let n = NOISE.at(a * 1.3, b * 1.3) * 0.6 + NOISE.at(a * 2.9 + 3.0, b * 2.9) * 0.4;
        self.light(0.45 + 1.0 * n);
        self.high += 0.9 * n;
        self.mirror *= 1.6 * NOISE.at(a * 3.7 + 9.0, b * 3.7);
    }

    /// Painted boards in place of a sheet: call it after `paint`, `painted` or `second`.
    pub fn boards(&mut self, s: &Spot, by: Boards) {
        let [a, b] = s.flat;
        let (across, along) = if by.upright { (a, b) } else { (b, a) };
        let k = (across / by.wide).floor();
        let in_it = (across / by.wide - k - 0.5).abs() * by.wide;
        let own = chance(k, 7.0);
        let grain =
            NOISE.at(across * 6.0 + own * 90.0, along * 0.35 + own * 40.0) * 0.6 + NOISE.at(across * 13.0, along * 0.9 + own * 70.0) * 0.4;
        self.light(0.86 + 0.2 * own + 0.14 * (grain - 0.5));
        let joint = ramp(in_it, by.wide * 0.5 - 0.16, by.wide * 0.5 - 0.03);
        self.high += 0.05 * grain + 0.05 * own - by.joint * joint;
        self.light(1.0 - 0.45 * joint);
        self.mirror *= (0.35 + 0.2 * own) * (1.0 - joint);
        self.shine *= 0.6;
    }

    /// Bare boards that people walk on, grey from the weather.
    pub fn planks(&mut self, s: &Spot, by: Boards) {
        self.is([128, 114, 94], 26.0, 0.0);
        let [a, b] = s.flat;
        let (across, along) = if by.upright { (a, b) } else { (b, a) };
        let k = (across / by.wide).floor();
        let own = chance(k, 23.0);
        self.boards(s, by);
        let crack = ramp(NOISE.at(across * 8.0 + own * 50.0, along * 0.22 + own * 9.0), 0.72, 0.86);
        self.light(1.0 - 0.45 * crack);
        self.high -= 0.05 * crack;
        self.mix([84, 72, 58], 0.5 * NOISE.rough(a * 0.25 + 3.0, b * 0.8));
    }

    /// Rust in small spots, more of them in some places. `much` is 0 to 1.
    pub fn rust(&mut self, s: &Spot, much: f32) {
        let [a, b] = s.flat;
        let place = ramp(NOISE.rough(a * 0.11 + 3.0 + s.at.y * 0.2, b * 0.13 + 8.0), 0.42, 0.7);
        let spot = ramp(NOISE.rough(a * 2.3 + 11.0, b * 1.9) + 0.16 * place, 0.6, 0.72);
        let much = much * spot * (0.35 + 0.65 * place);
        self.cover(RUST, much);
        self.dull(much);
    }

    /// Lay a colour over it, `much` of it from 0 to 1.
    pub fn mix(&mut self, rgb: Rgb, much: f32) {
        self.cover(rgb, much);
    }

    fn cover(&mut self, rgb: Rgb, much: f32) {
        let left = 1.0 - much;
        self.rgb = self.rgb * left + Vec3::from(rgb.map(f32::from)) * much;
        self.body *= left;
        self.other *= left;
        self.owner *= left;
    }

    /// The main colour laid over it.
    pub fn mix_paint(&mut self, much: f32) {
        self.cover([0; 3], much);
        self.body += much;
    }

    /// The second colour laid over it.
    pub fn mix_second(&mut self, much: f32) {
        self.cover([0; 3], much);
        self.other += much;
    }

    pub fn light(&mut self, by: f32) {
        self.rgb *= by;
        self.body *= by;
        self.other *= by;
    }

    /// Take its shine and reflection away, all of it at 1.
    pub fn dull(&mut self, much: f32) {
        let left = 1.0 - much.clamp(0.0, 1.0);
        self.shine *= left;
        self.mirror *= left;
    }
}
