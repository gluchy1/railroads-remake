//! What European coaches have in common: buffers, couplings and hoses, steps, and the boxes and tanks
//! under the floor. X runs along the car, Y to its left, Z up from the rails; 13 units are a metre.
use crate::bake::shapes::{bar, block, drum, plate, rods, tank, turned};
use crate::bake::stuff::{Boards, DUST, NOISE, ramp};
use crate::bake::{Area, Canvas, Wear, alike, around, cover, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

pub const IRON: u8 = 40;
pub const BOX: u8 = 41;
pub const TANK: u8 = 42;
pub const HOSE: u8 = 43;
pub const BUFFER: u8 = 44;
pub const STEP: u8 = 45;
/// The long beam under the side, with what is written on it.
pub const SILL: u8 = 46;
pub const RAIL: u8 = 47;
pub const PLATE: u8 = 48;
/// What is behind the doors of a van.
pub const ROOM: u8 = 49;
pub const BOARDS: u8 = 50;
pub const RACK: u8 = 51;
/// Rails and handles for those who get in.
pub const HANDLE: u8 = 52;

/// From the end of the body to the face of the buffers.
pub const END: f32 = 4.6;
pub const FLOOR: f32 = 12.2;

/// From the end of a coach on bogies to the middle of one: between the steps at its ends and what hangs
/// under its floor.
pub const PIN: f32 = 25.3;
/// And from there to where the wheels end.
pub const BOGIE: f32 = 15.1;

pub struct Frame {
    /// Half the length over the buffers.
    pub half: f32,
    /// Half the length of the body.
    pub body: f32,
    /// How many boxes hang in a row.
    pub boxes: usize,
}

impl Frame {
    pub fn new(length: f32, boxes: usize) -> Self {
        Self { half: length * 0.5, body: length * 0.5 - END, boxes }
    }

    /// The middle of a bogie.
    pub fn pin(&self) -> f32 {
        self.half - PIN
    }

    /// Half of what is free between the bogies.
    fn free(&self) -> f32 {
        self.pin() - BOGIE
    }
}

/// All under the floor and beyond the ends, but no steps.
pub fn build(m: &mut Mesh, f: &Frame) {
    for s in [-1.0, 1.0] {
        beams(m, f, s);
        hung(m, f, s);
        end(m, f, s);
    }
}

fn beams(m: &mut Mesh, f: &Frame, s: f32) {
    let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
    let long = f.body * 2.0 - 0.3;
    block(m, at(0.0, 16.9, 11.35), vec3(long, 0.7, 2.1), mark(SILL));
    block(m, at(0.0, 16.4, 10.4), vec3(long, 1.7, 0.35), mark(IRON));
    block(m, at(0.0, 3.6, 10.9), vec3(long - 6.0, 0.8, 2.8), mark(IRON));
    // cross beams, the heavy ones over the bogies
    let free = f.free();
    let n = (free / 9.0).floor().max(2.0) as i32;
    for k in -n..=n {
        let x = k as f32 * free / n as f32;
        let outline = [at(x, 3.0, 12.4), at(x, 16.8, 12.4), at(x, 16.8, 10.9), at(x, 3.0, 9.6)];
        plate(m, &outline, vec3(0.5, 0.0, 0.0), alike(IRON), alike(IRON));
    }
    let x = f.pin() - 0.9;
    let outline = [at(x, 0.0, 12.4), at(x, 16.6, 12.4), at(x, 16.6, 10.9), at(x, 6.0, 9.4), at(x, 0.0, 9.4)];
    plate(m, &outline, vec3(s * 1.8, 0.0, 0.0), alike(IRON), alike(IRON));
}

fn hung(m: &mut Mesh, f: &Frame, s: f32) {
    let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
    let free = f.free();
    // boxes with the batteries, in a frame
    let room = (free - 1.6).min(24.0);
    let boxes = f.boxes.min((room / 4.0) as usize).max(1);
    let wide = room / boxes as f32;
    for k in 0..boxes {
        let x = -free + 0.4 + wide * (k as f32 + 0.5);
        block(m, at(x, 13.0, 7.9), vec3(wide - 0.7, 6.4, 5.0), alike(BOX));
    }
    let mid = -free + 0.4 + room * 0.5;
    block(m, at(mid, 13.0, 5.2), vec3(room + 0.3, 6.8, 0.35), alike(IRON));
    for e in [-1.0, 1.0] {
        let x = mid + e * (room * 0.5 + 0.05);
        bar(m, at(x, 16.0, 5.1), at(x, 16.0, 11.0), Vec3::X, [0.7, 0.45], alike(IRON));
    }
    // a tank of air in its straps
    let long = (free * 0.6).min(13.0);
    let x = free - long * 0.5 - 0.6;
    let (y, r, z) = (13.2, 2.1, 8.2);
    tank(m, at(x - long * 0.5, y, z), at(x + long * 0.5, y, z), r, 8, alike(TANK));
    for e in [-0.3, 0.3] {
        block(m, at(x + e * long, y, z + 1.0), vec3(0.6, r * 2.0 + 0.4, r * 2.0 + 0.4), alike(IRON));
    }
    // the brake: a cylinder, its rod, a lever and the pull rods
    let y = 6.6;
    drum(m, at(-3.4, y, 7.6), at(1.4, y, 7.6), 1.8, 7, alike(TANK));
    drum(m, at(1.3, y, 7.6), at(1.8, y, 7.6), 2.2, 7, alike(IRON));
    rods(m, &[at(1.7, y, 7.6), at(4.4, y, 7.6)], 0.28, alike(IRON));
    bar(m, at(4.4, 2.6, 7.4), at(4.4, 10.6, 7.4), Vec3::Z, [0.8, 0.35], alike(IRON));
    rods(m, &[at(4.4, 10.2, 7.4), at(f.pin() - 5.0, 5.4, 7.6)], 0.22, mark(IRON));
    rods(m, &[at(4.4, 3.0, 7.4), at(5.0 - f.pin(), 4.4, 7.6)], 0.22, mark(IRON));
    // the pipe for steam in its wrapping
    rods(m, &[at(-f.body + 1.0, 7.6, 10.2), at(f.body - 1.0, 7.6, 10.2)], 0.4, mark(IRON));
}

fn end(m: &mut Mesh, f: &Frame, s: f32) {
    let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
    let b = f.body;
    block(m, at(b + 0.35, 0.0, 10.95), vec3(1.5, 33.0, 2.9), alike(IRON));
    for t in [-1.0, 1.0] {
        let y = t * 10.4;
        block(m, at(b + 1.2, y, 10.5), vec3(0.4, 3.5, 2.7), alike(BUFFER));
        let sleeve = [(0.0, 1.35), (1.5, 1.1), (1.5, 0.72), (2.7, 0.72)];
        turned(m, at(b + 1.3, y, 10.5), Vec3::X * s, &closed(&sleeve), 6, |_| alike(BUFFER));
        let head = [(0.0, 0.0), (0.0, 2.05), (0.32, 2.1), (0.6, 0.0)];
        turned(m, at(f.half - 0.6, y, 10.5), Vec3::X * s, &head, 10, |_| alike(BUFFER));
        // steam, and air for the brakes
        let (y, r) = if t > 0.0 { (3.5, 0.45) } else { (-3.3, 0.32) };
        let hose =
            [at(b + 0.8, y, 10.2), at(b + 2.1, y, 9.4), at(b + 2.7, y * 0.96, 7.4), at(b + 2.2, y * 0.8, 6.3), at(b + 1.1, y * 0.62, 6.9)];
        rods(m, &hose, r, alike(HOSE));
    }
    // the hook with its screw and links hanging down
    bar(m, at(b + 0.8, 0.0, 10.6), at(b + 2.9, 0.0, 10.6), Vec3::Z, [0.7, 1.5], alike(IRON));
    block(m, at(b + 2.9, 0.0, 11.0), vec3(0.8, 0.7, 2.1), alike(IRON));
    rods(m, &[at(b + 2.2, 0.75, 10.4), at(b + 2.5, 0.75, 7.4), at(b + 2.5, -0.75, 7.4), at(b + 2.2, -0.75, 10.4)], 0.2, alike(IRON));
    rods(m, &[at(b + 2.4, -1.5, 8.2), at(b + 2.4, 1.5, 8.2)], 0.36, alike(IRON));
}

/// Rings with both ends shut.
fn closed(rings: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let (first, last) = (rings[0].0, rings[rings.len() - 1].0);
    std::iter::once((first, 0.0)).chain(rings.iter().copied()).chain([(last, 0.0)]).collect()
}

/// Two boards to step on under a door at `x` on the side `s`, in their hangers.
pub fn steps(m: &mut Mesh, x: f32, s: f32, wide: f32) {
    let at = |x: f32, y: f32, z: f32| vec3(x, s * y, z);
    for (y, z, deep) in [(16.9, 9.5, 2.6), (17.9, 6.9, 2.9)] {
        block(m, at(x, y, z), vec3(wide, deep, 0.35), alike(STEP));
    }
    for e in [-1.0, 1.0] {
        let x = x + e * (wide * 0.5 - 0.5);
        rods(m, &[at(x, 16.2, 12.0), at(x, 16.9, 9.4), at(x, 17.2, 6.8)], 0.26, alike(STEP));
    }
}

/// The same place on the side `s`, given for the right one: the cars are alike when turned around.
pub fn turn([[x0, x1], zs]: Area, s: f32) -> Area {
    if s < 0.0 { [[x0, x1], zs] } else { [[-x1, -x0], zs] }
}

/// A body `half` as long, `deep` to each side of its middle, from `zs[0]` to `zs[1]`, without the outer
/// sheets of its sides. Behind the `doors` it is hollow, but not through to the other side.
pub fn core(m: &mut Mesh, half: f32, deep: f32, [low, high]: [f32; 2], doors: &[Area], [end, under]: [u8; 2]) {
    let from = m.normals.len();
    let mut solid = |[x0, x1]: [f32; 2], [y0, y1]: [f32; 2], [z0, z1]: [f32; 2]| {
        block(m, vec3(x0 + x1, y0 + y1, z0 + z1) * 0.5, vec3(x1 - x0, y1 - y0, z1 - z0), mark(end));
    };
    if doors.is_empty() {
        solid([-half, half], [-deep, deep], [low, high]);
    } else {
        for s in [-1.0, 1.0] {
            let mut doors: Vec<Area> = doors.iter().map(|&a| turn(a, s)).collect();
            doors.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]));
            let across = |a: f32, b: f32| if s > 0.0 { [a, b] } else { [-b, -a] };
            let mut x = -half;
            for [xs, zs] in doors {
                solid([x, xs[0]], across(0.0, deep), [low, high]);
                solid(xs, across(0.0, 2.0), [low, high]);
                solid(xs, across(2.0, deep), [low, zs[0] - 0.3]);
                solid(xs, across(2.0, deep), [zs[1] + 0.3, high]);
                x = xs[1];
            }
            solid([x, half], across(0.0, deep), [low, high]);
        }
    }
    for (i, n) in m.normals.iter().enumerate().skip(from) {
        if n[2] < -0.9 {
            m.uvs[i] = mark(under);
        }
    }
}

/// The room behind a door on the side `s`: walls, a floor of boards, a table with a rack for letters.
pub fn room(m: &mut Mesh, [[x0, x1], [z0, z1]]: Area, s: f32, deep: f32) {
    let (x, wide, tall) = ((x0 + x1) * 0.5, x1 - x0, z1 - z0);
    let at = |x: f32, y: f32, z: f32| vec3(x, s * y, z);
    let (mid, thick) = ((deep + 2.0) * 0.5, deep - 2.0);
    block(m, at(x, 2.05, (z0 + z1) * 0.5), vec3(wide, 0.3, tall + 0.4), mark(ROOM));
    block(m, at(x, mid, z0 - 0.15), vec3(wide, thick, 0.4), mark(BOARDS));
    block(m, at(x, mid, z1 + 0.15), vec3(wide, thick, 0.4), mark(ROOM));
    for x in [x0 + 0.1, x1 - 0.1] {
        block(m, at(x, mid, (z0 + z1) * 0.5), vec3(0.3, thick, tall + 0.4), mark(ROOM));
    }
    let (rack, x) = (wide * 0.7, x - s * wide * 0.12);
    block(m, at(x, 3.6, z0 + 13.6), vec3(rack, 3.0, 11.0), mark(RACK));
    block(m, at(x, 5.2, z0 + 7.6), vec3(rack + 0.4, 6.2, 0.7), mark(BOARDS));
    for by in [-0.47, 0.47] {
        block(m, at(x + by * rack, 7.6, z0 + 3.7), vec3(0.7, 0.7, 7.4), alike(BOARDS));
    }
}

/// Paint those rooms, their walls in this colour.
pub fn paint_rooms(p: &mut Canvas, walls: Rgb) {
    let wood = |wide: f32, upright: bool| Boards { wide, upright, joint: 0.14 };
    p.all(&[ROOM], |d, s| {
        d.painted(s, walls);
        d.boards(s, wood(1.6, true));
    });
    p.all(&[BOARDS], |d, s| {
        d.planks(s, wood(1.7, false));
        d.mix([110, 84, 56], 0.45);
    });
    p.all(&[RACK], |d, s| {
        d.painted(s, [142, 104, 64]);
        d.dull(0.6);
    });
    let r = p.lay(&[RACK]);
    let (Some((x0, x1)), Some((z0, z1))) = (p.reach(&r, 0), p.reach(&r, 1)) else { return };
    if x1 - x0 < 9.0 {
        return;
    }
    // pigeonholes for the letters
    let (n, rows) = (6, 5);
    let (w, h) = ((x1 - x0 - 0.4) / n as f32, (z1 - z0 - 0.4) / rows as f32);
    for i in 0..n * rows {
        let (x, z) = (x0 + 0.2 + w * ((i % n) as f32 + 0.5), z0 + 0.2 + h * ((i / n) as f32 + 0.5));
        let hole = around(x, z, w - 0.35, h - 0.35);
        let load = [hole[0], [hole[1][0], hole[1][0] + (h - 0.5) * NOISE.pick(i, 77).powi(2)]];
        p.over(&r, hole, |d, s, a, b| {
            if s.n.y.abs() < 0.9 {
                return;
            }
            let much = cover(hole, a, b, 0.1);
            d.high -= 0.5 * much;
            d.mix([34, 27, 20], much * 0.85);
            let line = 0.8 + 0.2 * (a * 21.0).sin();
            d.mix([224, 214, 186].map(|v: u8| (f32::from(v) * line) as u8), cover(load, a, b, 0.1) * much);
        });
    }
}

pub fn fine(part: u8) -> f32 {
    match part {
        IRON | TANK | HOSE => 0.45,
        STEP | RAIL | HANDLE | BUFFER | ROOM | BOARDS | RACK => 0.7,
        _ => 1.0,
    }
}

pub fn wear(part: u8) -> Wear {
    let low = Wear { grime: 0.6, dust: 0.42, reach: 20.0, soot: 0.0, rain: 0.2, edges: 0.4, rust: 0.4, shade: 1.0 };
    match part {
        ROOM | BOARDS | RACK => Wear { grime: 0.5, dust: 0.0, rain: 0.0, rust: 0.0, shade: 0.85, ..low },
        HANDLE => Wear { grime: 0.4, dust: 0.1, rust: 0.0, edges: 0.6, ..low },
        SILL => Wear { dust: 0.3, rust: 0.25, rain: 0.35, edges: 0.3, ..low },
        STEP => Wear { edges: 0.8, rust: 0.3, ..low },
        BUFFER => Wear { edges: 0.6, rust: 0.2, dust: 0.25, ..low },
        _ => low,
    }
}

const BLACK: Rgb = [44, 44, 46];
const WHITE: Rgb = [206, 204, 194];

/// `sill`: the colour of the long beam. `words`: what is written on it, and how far from the middle.
pub fn paint(p: &mut Canvas, f: &Frame, sill: Rgb, words: &[(f32, &str)]) {
    p.all(&[IRON], |d, s| d.iron(s));
    p.all(&[TANK], |d, s| d.painted(s, [58, 57, 57]));
    p.all(&[HOSE], |d, s| {
        d.rubber(s);
        // rings of the wrapping
        d.high += 0.06 * (s.flat[0] * 7.0).sin();
    });
    p.all(&[PLATE], |d, s| d.cast(s));
    p.all(&[RAIL], |d, s| d.painted(s, BLACK));
    p.all(&[BUFFER], |d, s| {
        d.painted(s, [52, 51, 51]);
        if s.n.x.abs() > 0.9 && s.at.x.abs() > f.half - 0.8 {
            // grease, and a ring rubbed bright by the other buffer
            let off = (s.at.y.abs() - 10.4).hypot(s.at.z - 10.5);
            d.mix([92, 88, 84], 0.75 * ramp(off, 1.75, 1.3));
            d.mix([26, 25, 25], 0.8 * ramp(off + 0.4 * NOISE.at(s.at.y * 3.0, s.at.z * 3.0), 1.0, 0.6));
            d.mirror += 26.0;
        }
    });
    p.all(&[STEP], |d, s| {
        d.iron(s);
        if s.n.z > 0.9 {
            // a grating that shoes keep clean
            let [a, b] = s.flat;
            let rib = ((a * 5.2).sin().abs().min((b * 5.2).sin().abs()) * 3.0).min(1.0);
            d.mix([128, 124, 116], 0.62);
            d.light(0.62 + 0.38 * (1.0 - rib) + 0.1);
            d.high += 0.1 * (1.0 - rib);
            d.mirror += 16.0;
        }
    });
    p.all(&[SILL], |d, s| d.painted(s, sill));
    let w = p.lay(&[SILL]);
    p.over(&w, [[-f.half, f.half], [10.0, 13.0]], |d, s, _, b| {
        d.mix(DUST, 0.12 * ramp(b, 11.4, 10.4));
        d.rust(s, 0.25);
    });
    for &(x, text) in words {
        p.write(&w, [x, 11.0], 0.8, 1.0, text, WHITE);
    }
    boxes(p);
}

/// Lids of the boxes with their hinges, catch and ribs.
fn boxes(p: &mut Canvas) {
    p.all(&[BOX], |d, s| d.painted(s, [50, 50, 51]));
    let b = p.lay_by(&[BOX], |s| [s.flat[0], s.at.z]);
    let Some((low, high)) = p.reach(&b, 0).filter(|(low, high)| high - low > 3.0) else { return };
    let (mid, wide) = ((low + high) * 0.5, high - low);
    p.raise(&b, around(mid, 7.9, wide - 0.8, 4.2), 0.2, 0.15);
    let ribs = (wide / 2.4).round().max(1.0) as i32;
    for k in 0..ribs {
        let x = low + 0.6 + (wide - 1.2) * (k as f32 + 0.5) / ribs as f32;
        p.raise(&b, around(x, 7.7, (wide - 1.2) / ribs as f32 - 0.5, 3.0), -0.16, 0.18);
    }
    for by in [-0.3, 0.3] {
        let hinge = around(mid + by * wide, 9.8, 0.5, 1.0);
        p.raise(&b, hinge, 0.25, 0.1);
        p.over(&b, hinge, |d, _, a, z| d.light(1.0 + 0.4 * cover(hinge, a, z, 0.1)));
    }
}
