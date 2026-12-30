//! What our American goods cars have in common: the frame with its couplers and brakes, pressed ribs,
//! boards and nails, and what yardmen write in chalk. X runs along the car, Z up from the rails.
use crate::bake::shapes::{Mark, bar, block, drum, plate, rods, tank as bottle};
use crate::bake::stuff::{NOISE, RUST, chance, ramp};
use crate::bake::{Canvas, Dab, Lay, Spot, alike, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

/// Parts under the floor, painted alike on all of them: beams, vessels, rods with steps and levers.
pub const IRON: u8 = 40;
pub const GEAR: u8 = 41;
pub const ROD: u8 = 42;

pub const LETTERS: Rgb = [222, 218, 206];
pub const CHALK: Rgb = [214, 210, 198];
pub const BARE: Rgb = [158, 142, 122];

/// Half the distance of the bogies' pins.
pub fn pin(half: f32) -> f32 {
    half - 21.4
}

/// The middle beam, cross beams from it to the sides, drawgear out to `half`, brakes and pipes. The
/// frame ends at `end_x`, the floor lies at `floor` and is `wide` to each side.
pub fn frame(m: &mut Mesh, half: f32, end_x: f32, wide: f32, floor: f32) {
    let pin = pin(half);
    for s in [-1.0, 1.0] {
        bar(m, vec3(-end_x, s * 2.3, floor - 1.7), vec3(end_x, s * 2.3, floor - 1.7), Vec3::Z, [1.0, 3.6], mark(IRON));
        bar(m, vec3(-end_x, s * 2.9, floor - 3.3), vec3(end_x, s * 2.9, floor - 3.3), Vec3::Z, [1.8, 0.35], mark(IRON));
        for x in [s * pin, s * (pin * 0.42).max(6.6)] {
            // cross beams, thinner to the sides
            let low = if x.abs() == pin { 9.0 } else { 8.8 };
            for t in [-1.0, 1.0] {
                let at = |y: f32, z: f32| vec3(x - 0.7, t * y, z);
                let outline = [at(2.0, low), at(wide - 0.8, floor - 1.2), at(wide - 0.8, floor + 0.2), at(2.0, floor + 0.2)];
                plate(m, &outline, Vec3::X * 1.4, alike(IRON), alike(IRON));
            }
        }
        // draft box, coupler and its lever, air hose
        let out = |x: f32, y: f32, z: f32| vec3(s * (half - x), s * y, z);
        block(m, out(3.8, 0.0, 10.2), vec3(3.4, 3.6, 2.7), alike(IRON));
        bar(m, out(3.0, 0.0, 10.0), out(1.5, 0.0, 10.0), Vec3::Z, [1.9, 1.6], alike(IRON));
        block(m, out(0.9, 0.35, 10.0), vec3(1.8, 2.6, 2.7), alike(IRON));
        block(m, out(0.7, -1.5, 10.0), vec3(1.2, 1.2, 2.2), alike(IRON));
        rods(m, &[out(1.0, 0.6, 11.4), out(2.2, 1.6, 12.4), out(3.2, wide - 4.0, 12.4), out(2.4, wide - 2.6, 10.6)], 0.2, alike(ROD));
        rods(m, &[out(3.4, -4.2, 10.8), out(1.9, -4.2, 9.8), out(1.4, -3.7, 7.4), out(1.0, -2.8, 6.8)], 0.36, alike(IRON));
    }
    // brake cylinder with its levers, air tank in its straps, and the pipe along the car
    drum(m, vec3(-9.0, -8.6, 9.2), vec3(-2.0, -8.6, 9.2), 2.1, 10, mark(GEAR));
    drum(m, vec3(-2.1, -8.6, 9.2), vec3(-1.5, -8.6, 9.2), 2.6, 10, mark(GEAR));
    rods(m, &[vec3(-1.5, -8.6, 9.2), vec3(5.0, -8.6, 9.0)], 0.3, mark(ROD));
    bar(m, vec3(5.0, -11.2, 9.0), vec3(5.0, 3.4, 9.0), Vec3::Z, [0.8, 0.35], mark(IRON));
    rods(m, &[vec3(5.0, -10.8, 9.0), vec3(pin - 4.0, -5.0, 8.4)], 0.22, mark(ROD));
    bottle(m, vec3(-5.0, 9.2, 9.4), vec3(5.6, 9.2, 9.4), 2.2, 10, mark(GEAR));
    for x in [-3.0, 3.6] {
        block(m, vec3(x, 9.2, 10.2), vec3(0.6, 4.8, 3.4), alike(IRON));
    }
    rods(m, &[vec3(-end_x, 4.9, 10.4), vec3(end_x, 4.9, 10.4)], 0.28, mark(ROD));
}

/// A step under the corner of the car.
pub fn stirrup(m: &mut Mesh, x: f32, y: f32, z: f32) {
    let at = |by: f32, z: f32| vec3(x + by, y, z);
    rods(m, &[at(-1.7, z + 0.5), at(-1.5, z - 3.4), at(1.5, z - 3.4), at(1.7, z + 0.5)], 0.3, alike(ROD));
}

/// The stuff of these parts.
pub fn paint_frame(p: &mut Canvas) {
    p.all(&[IRON], |d, s| d.iron(s));
    p.all(&[GEAR], |d, s| d.painted(s, [56, 55, 55]));
    p.all(&[ROD], |d, s| d.painted(s, [50, 50, 52]));
}

pub fn fine(part: u8) -> f32 {
    match part {
        IRON => 0.4,
        GEAR => 0.5,
        ROD => 0.6,
        _ => 1.0,
    }
}

/// A pressed rib with round shoulders and sloping ends on a sheet that looks to `out`: its middle on
/// the sheet, and in `size` its length, width and height.
pub fn rib(m: &mut Mesh, c: Vec3, along: Vec3, out: Vec3, [long, wide, high]: [f32; 3], mark: Mark) {
    let up = out.cross(along);
    let taper = (wide * 0.6).min(long * 0.3);
    let foot = |a: f32, u: f32| c + along * a * long * 0.5 + up * u * wide * 0.5 - out * 0.05;
    let top = |a: f32, u: f32| c + along * a * (long * 0.5 - taper) + up * u * wide * 0.17 + out * high;
    let lean = |v: Vec3, run: f32| (v * high + out * run).normalize();
    let (side, tip) = (lean(up, wide * 0.33), lean(along, taper));
    let round = |v: Vec3| (v + out * 1.6).normalize();
    let mut face = |points: [(Vec3, Vec3); 4]| {
        let flat = points.iter().map(|p| p.1).sum::<Vec3>();
        m.face(&points.map(|p| p.0), flat, |_| mark);
        let from = m.normals.len() - 4;
        for (n, p) in m.normals[from..].iter_mut().zip(points) {
            *n = p.1.to_array();
        }
    };
    for s in [-1.0, 1.0] {
        let n = out * side.dot(out) + up * side.dot(up) * s;
        face([(foot(-1.0, s), n), (foot(1.0, s), n), (top(1.0, s), round(n)), (top(-1.0, s), round(n))]);
        let t = out * tip.dot(out) + along * tip.dot(along) * s;
        face([(foot(s, -1.0), t), (foot(s, 1.0), t), (top(s, 1.0), t), (top(s, -1.0), t)]);
    }
    let n = |s: f32| round(out * side.dot(out) + up * side.dot(up) * s);
    face([(top(-1.0, -1.0), n(-1.0)), (top(1.0, -1.0), n(-1.0)), (top(1.0, 1.0), n(1.0)), (top(-1.0, 1.0), n(1.0))]);
    face([(foot(-1.0, -1.0), -out), (foot(1.0, -1.0), -out), (foot(1.0, 1.0), -out), (foot(-1.0, 1.0), -out)]);
}

/// Old paint on narrow boards comes off in chips with sharp borders, along the grain and mostly low
/// down, where it is wet. `across` and `along` the boards, `more` where it is worst: 0 to 1.
pub fn chips(d: &mut Dab, [across, along]: [f32; 2], wide: f32, more: f32) {
    let k = (across / wide).floor();
    let own = chance(k, 31.0);
    let n = NOISE.at(across * 3.3 + k * 31.0, along * 0.42 + own * 50.0) * 0.62 + NOISE.at(across * 8.3, along * 1.3 + own * 20.0) * 0.38;
    let gone = ramp(n + 0.3 * more + 0.12 * (own - 0.5), 0.79, 0.83);
    d.mix(BARE, 0.72 * gone);
    d.light(1.0 - 0.18 * gone * NOISE.at(across * 11.0, along * 0.6));
    d.high -= 0.04 * gone;
    d.dull(0.6 * gone);
}

/// The same on a bar, whichever way this lies.
pub fn chip_bars(p: &mut Canvas, parts: &[u8], more: f32) {
    let l = p.lay(parts);
    let long = |k: usize| p.reach(&l, k).map_or(0.0, |(a, b)| b - a);
    let level = long(0) > long(1);
    p.all(parts, |d, s| {
        let [a, b] = s.flat;
        chips(d, if level { [b + s.at.y, a] } else { [a + s.at.y, b] }, 2.6, more);
    });
}

/// Nails in a level row, one in the middle of each upright board, and the rust below some.
pub fn nails(p: &mut Canvas, l: &Lay, [from, to]: [f32; 2], z: f32, wide: f32) {
    p.over(l, [[from, to], [z - 3.4, z + 0.5]], |d, _, a, b| {
        if a < from || a > to {
            return;
        }
        let k = (a / wide).floor();
        let at = a - (k + 0.5) * wide;
        let up = b - z - (chance(k, z) - 0.5) * 0.24;
        let head = ramp(at.hypot(up), 0.22, 0.1);
        d.light(1.0 - 0.5 * head);
        d.high -= 0.05 * head;
        let luck = chance(k + 9.0, z);
        if luck > 0.6 && up < 0.0 {
            let long = 0.8 + 5.0 * (luck - 0.6);
            d.mix(RUST, 0.5 * ramp(at.abs(), 0.2, 0.05) * ramp(up, -long, 0.0));
        }
    });
}

/// A line through these points, `thick` to each side.
pub fn stroke(p: &mut Canvas, l: &Lay, points: &[[f32; 2]], thick: f32, ink: impl Fn(&mut Dab, f32, [f32; 2])) {
    let soft = p.texel();
    let ends = |k: usize| {
        let all = points.iter().map(|q| q[k]);
        [all.clone().fold(f32::MAX, f32::min) - thick - 0.2, all.fold(f32::MIN, f32::max) + thick + 0.2]
    };
    p.over(l, [ends(0), ends(1)], |d, _, a, b| {
        let off = points.windows(2).map(|w| {
            let ([x, y], [dx, dy]) = ([a - w[0][0], b - w[0][1]], [w[1][0] - w[0][0], w[1][1] - w[0][1]]);
            let t = ((x * dx + y * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
            (x - dx * t).hypot(y - dy * t)
        });
        ink(d, ((thick - off.fold(f32::MAX, f32::min)) / soft + 0.5).clamp(0.0, 1.0), [a, b]);
    });
}

/// How far a letter reaches to the next, in sixths of their height: an I takes less room.
fn step(ch: char) -> f32 {
    match ch {
        'I' => 3.5,
        ' ' => 3.6,
        _ => 5.7,
    }
}

pub fn width(text: &str, high: f32) -> f32 {
    (text.chars().map(step).sum::<f32>() - 1.7) * high / 6.0
}

/// Words in the second colour, which can be read on any main one.
pub fn ink(p: &mut Canvas, l: &Lay, at: [f32; 2], high: f32, narrow: f32, text: &str) {
    let mut x = at[0];
    for ch in text.chars() {
        let by = if ch == 'I' { -1.1 } else { 0.0 } * high / 6.0 * narrow;
        p.write_by(l, [x + by, at[1]], high, narrow, ch.encode_utf8(&mut [0; 4]), |d, much| d.mix_second(much));
        x += step(ch) * high / 6.0 * narrow;
    }
}

/// What the yardmen left in chalk: a mark by its `sort`, some `size` units high, in a hand of its own.
pub fn chalk(p: &mut Canvas, l: &Lay, [x, z]: [f32; 2], size: f32, sort: usize) {
    let circle = |from: f32, to: f32| -> Vec<[f32; 2]> {
        (0..=14).map(|k| (from + (to - from) * k as f32 / 14.0).sin_cos()).map(|(s, c)| [0.5 + 0.5 * c, 0.5 + 0.47 * s]).collect()
    };
    let lines: Vec<Vec<[f32; 2]>> = match sort % 6 {
        // a tick, a ring with a bar, a 7 with a stroke, a cross, two bars and an arrow, a 4
        0 => vec![vec![[0.0, 0.45], [0.3, 0.02], [1.0, 1.0]]],
        1 => vec![circle(0.4, 6.5), vec![[-0.25, 0.2], [1.2, 0.85]]],
        2 => vec![vec![[0.0, 0.9], [0.75, 1.0], [0.3, 0.0]], vec![[0.15, 0.45], [0.8, 0.55]]],
        3 => vec![vec![[0.0, 0.0], [0.8, 1.0]], vec![[0.05, 0.95], [0.85, 0.05]]],
        4 => vec![vec![[0.0, 0.5], [1.7, 0.6]], vec![[1.3, 0.95], [1.75, 0.6], [1.25, 0.2]]],
        _ => vec![vec![[0.45, 1.0], [0.0, 0.35], [0.9, 0.4]], vec![[0.62, 0.75], [0.55, 0.0]]],
    };
    for line in lines {
        let line: Vec<[f32; 2]> = line.iter().map(|q| [x + q[0] * size * 0.72, z + q[1] * size]).collect();
        stroke(p, l, &line, 0.13, |d, on, [a, b]| {
            // chalk takes only on what stands out
            d.mix(CHALK, on * 0.75 * ramp(NOISE.at(a * 4.7, b * 5.1) * 0.6 + NOISE.at(a * 9.7, b * 9.1) * 0.4, 0.22, 0.5));
        });
    }
}

/// Cards of paper tacked on a board: from where to where it goes, right and up.
pub fn cards(p: &mut Canvas, l: &Lay, [[a0, a1], [b0, b1]]: crate::bake::Area) {
    let (w, h) = (a1 - a0, b1 - b0);
    for (k, [x, z, cw, ch]) in [[0.08, 0.3, 0.4, 0.58], [0.56, 0.14, 0.34, 0.42], [0.6, 0.66, 0.28, 0.26]].into_iter().enumerate() {
        let card = [[a0 + x * w, a0 + (x + cw) * w], [b0 + z * h, b0 + (z + ch) * h]];
        let paper: Rgb = [[206, 198, 176], [196, 180, 140], [190, 190, 182]][k];
        p.over(l, card, |d, _, a, b| {
            let on = crate::bake::cover(card, a, b, 0.1);
            d.mix(paper, on * 0.95);
            d.light(1.0 - 0.2 * on * NOISE.rough(a * 1.3, b * 1.1));
            d.dull(on);
            d.high += 0.05 * on;
            let line = ramp(((b - card[1][0]) / 0.42).fract(), 0.5, 0.4) * ramp(b, card[1][0] + 0.3, card[1][0] + 0.4);
            d.mix([70, 62, 54], 0.5 * on * line * ramp(NOISE.at(a * 6.0, (b / 0.42).floor()), 0.35, 0.5));
        });
    }
}

/// The colour of a sheet of steel without clouds: only the sheets differ from each other.
pub fn sheet(d: &mut Dab, s: &Spot, own: f32, mirror: f32) {
    d.paint(s);
    let [a, b] = s.flat;
    d.body = 1.12 + 0.12 * (own - 0.5) + 0.05 * (NOISE.at(a * 9.1, b * 9.7) - 0.5);
    d.mirror = mirror;
    d.shine = 50.0;
}

/// A place where something pushed the sheet in: `r` wide, `deep` below zero, or out above zero.
pub fn dent(p: &mut Canvas, l: &Lay, [x, z]: [f32; 2], [wide, high]: [f32; 2], deep: f32) {
    p.over(l, crate::bake::around(x, z, wide * 2.0, high * 2.0), |d, _, a, b| {
        let off = ((a - x) / wide).hypot((b - z) / high);
        let t = (1.0 - off).max(0.0);
        d.high += deep * t * t * (3.0 - 2.0 * t);
    });
}

/// Bars on edge with cross rods, one sees through between them.
pub fn grating(d: &mut Dab, s: &Spot) {
    d.zinc(s);
    d.light(0.94);
    d.mirror = 30.0;
    let [a, b] = s.flat;
    let gap = |v: f32, step: f32| ((v / step).fract().abs() - 0.5).abs() * step;
    let bar = ramp(gap(a, 1.5), 0.62, 0.52).min(ramp(gap(b, 0.62), 0.22, 0.12));
    if s.n.z.abs() > 0.8 {
        d.mix([40, 38, 36], 0.86 * bar);
        d.dull(bar);
        d.high -= 0.2 * bar;
    }
    let rusty = ramp(NOISE.at(a * 0.7, b * 0.9) * 0.5 + NOISE.at(a * 4.1, b * 4.3) * 0.5, 0.6, 0.72);
    d.mix(RUST, 0.5 * rusty);
}
