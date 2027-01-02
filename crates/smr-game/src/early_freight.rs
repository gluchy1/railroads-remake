//! Freight cars from before 1900, all of wood: the American boxcar of 1881, the gondola with stakes, a
//! boiler for oil on a flat car, and from Europe a van and an open wagon on four wheels. They have wheels
//! of their own like the coaches of `early_model`, with the same axes and units.
use crate::bake::shapes::{bar, block, both, drum, grab, loft, plate, rods, turned, wall, wheel};
use crate::bake::stuff::{Boards, GRIME, NOISE, RUST, ramp};
use crate::bake::{Area, Built, Canvas, Lay, Plan, Share, Spot, Wear, alike, bake, mark, round};
use crate::early_model::{
    ALOFT, AXLE, COIL, FLOOR, IRON, Places, SOLE, STEP, WALL, WEB, Wheels, archbar, batten, buffer, chain, coil, guard, lift, link,
    paint_wheels, pair, row, shoe, turned_to,
};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Boxcar,
    Coal,
    Ore,
    Oil,
    /// European, on four wheels: a covered van, and an open wagon with coal or ore.
    Van,
    Wagon,
    OreWagon,
}

const LEAF: u8 = 40;
const RIM: u8 = 41;
const END: u8 = 42;
const ROOF: u8 = 43;
const EDGE: u8 = 44;
const DOOR: u8 = 45;
const STAKE: u8 = 46;
const HEAP: u8 = 47;
const INSIDE: u8 = 48;
const BARREL: u8 = 49;
const HEAD: u8 = 50;
const DOME: u8 = 51;
const STRAP: u8 = 52;
const STRAP_POST: u8 = 53;
const SPRING: u8 = 20;

const DEEP: f32 = 0.8;
/// How far to the back the game slides its door.
const SLIDE: f32 = 25.6;

pub(crate) fn places(kind: Kind, length: f32, top: f32) -> Places {
    let c = Car::new(kind, length, top);
    let doors = if c.sliding() { vec![c.door] } else { Vec::new() };
    Places { wall: c.side - DEEP + 0.14, axles: c.axles, doors }
}

struct Car {
    kind: Kind,
    half: f32,
    body: f32,
    side: f32,
    foot: f32,
    /// The eaves of the boxcar, the rim of the open cars, the top of the barrel.
    rim: f32,
    top: f32,
    door: Area,
    axles: Vec<f32>,
}

/// The barrel: its radius, and that of the dome.
const R: f32 = 10.4;
const DOME_R: f32 = 5.6;

impl Car {
    fn new(kind: Kind, length: f32, top: f32) -> Self {
        let half = length * 0.5;
        let more = top - 40.9;
        let pin = half - 16.0;
        let (body, side, foot, rim) = match kind {
            Kind::Boxcar => (half - 3.4, 16.4, 11.6, top - 3.0),
            Kind::Coal => (half - 3.6, 15.8, 13.2, 28.4 + more * 0.5),
            Kind::Ore => (half - 3.6, 15.8, 13.2, 23.4 + more * 0.5),
            Kind::Oil => (half - 3.6, 15.0, 13.2, 14.4 + 2.0 * R),
            Kind::Van => (half - 4.8, 15.6, 13.0, top - 2.6),
            Kind::Wagon => (half - 4.8, 15.4, 13.2, 26.4 + more * 0.5),
            Kind::OreWagon => (half - 4.8, 15.4, 13.2, 22.2 + more * 0.5),
        };
        let by = 6.6;
        let axles = match kind {
            Kind::Van | Kind::Wagon | Kind::OreWagon => vec![-half * 0.5, half * 0.5],
            _ => vec![-pin - by, -pin + by, pin - by, pin + by],
        };
        let door = [[-7.4, 7.4], [foot + 2.2, rim - 2.6]];
        Self { kind, half, body, side, foot, rim, top, door, axles }
    }

    fn pin(&self) -> f32 {
        self.half - 16.0
    }

    fn european(&self) -> bool {
        self.axles.len() == 2
    }

    fn ore(&self) -> bool {
        matches!(self.kind, Kind::Ore | Kind::OreWagon)
    }

    fn sliding(&self) -> bool {
        matches!(self.kind, Kind::Boxcar | Kind::Van)
    }

    fn open(&self) -> bool {
        matches!(self.kind, Kind::Coal | Kind::Ore | Kind::Wagon | Kind::OreWagon)
    }

    /// Where the stakes of an open car stand.
    fn stakes(&self) -> Vec<f32> {
        let n = (self.body * 2.0 / 9.4) as i32;
        row(n, (self.body * 2.0 - 6.0) / (n - 1) as f32)
    }

    /// The middle of the barrel.
    fn middle(&self) -> f32 {
        self.rim - R
    }

    /// Half the length of the barrel.
    fn long(&self) -> f32 {
        self.body - 3.6
    }

    /// Where its sheets meet.
    fn seams(&self) -> Vec<f32> {
        let n = ((self.long() * 2.0 / 14.0 - 1.0) * 0.5).round() * 2.0 + 1.0;
        (1..n as i32).map(|k| self.long() * (k as f32 / n * 2.0 - 1.0)).collect()
    }
}

/// The frame of timber that all have: beams along and across, rods below that keep it straight,
/// couplers, steps at the corners.
fn frame(m: &mut Mesh, c: &Car) {
    timbers(m, [c.half, c.body, c.side], c.kind != Kind::Boxcar);
}

/// The same for a car of half this length, with half of its body so long and wide. `sill`: are the
/// beams along its sides seen?
pub(crate) fn timbers(m: &mut Mesh, [half, body, y]: [f32; 3], sill: bool) {
    // (clear of the wheels, and the rods run between these)
    let pin = half - 16.0;
    let q = pin - 12.8;
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        if sill {
            bar(m, at(-body, y - 0.9, 11.8), at(body, y - 0.9, 11.8), Vec3::Z, [1.8, 2.8], mark(SOLE));
        }
        bar(m, at(-body + 1.0, 5.0, 11.4), at(body - 1.0, 5.0, 11.4), Vec3::Z, [1.8, 2.4], mark(SOLE));
        block(m, at(body + 0.2, 0.0, 11.7), vec3(1.8, y * 2.0 + 0.4, 3.0), mark(SOLE));
        // the rods, tightened in the middle, over posts on the cross beams
        for w in [3.4, 7.9] {
            let line = [at(-body, w, 11.6), at(-q, w, 6.7), at(q, w, 6.7), at(body, w, 11.6)];
            rods(m, &line, 0.32, mark(IRON));
            drum(m, at(-1.8, w, 6.7), at(1.8, w, 6.7), 0.6, 6, alike(IRON));
        }
        for x in [-q, q] {
            block(m, at(x, y * 0.5, 10.4), vec3(2.0, y - 0.4, 2.2), alike(SOLE));
            for w in [3.4, 7.9] {
                block(m, at(x, w, 8.2), vec3(0.9, 1.2, 2.8), alike(IRON));
            }
        }
        // over the bogies
        block(m, at(pin, y * 0.5, 10.6), vec3(3.0, y - 0.6, 1.8), alike(SOLE));
        link(m, s, half, 11.2);
        // blocks that take the push, a chain's eye
        for t in [-1.0, 1.0] {
            block(m, at(body + 1.6, t * 4.2, 11.6), vec3(1.6, 1.8, 2.4), alike(SOLE));
            // a step of bent iron below each corner
            let x = t * (body - 2.4);
            rods(
                m,
                &[at(x - 1.4, y - 0.4, 10.6), at(x - 1.4, y - 0.2, 7.0), at(x + 1.4, y - 0.2, 7.0), at(x + 1.4, y - 0.4, 10.6)],
                0.26,
                alike(IRON),
            );
        }
    }
}

/// The hand brake at one end: its staff up to `z`, with the wheel.
pub(crate) fn brake(m: &mut Mesh, x: f32, y: f32, z: f32) {
    rods(m, &[vec3(x, y, 9.0), vec3(x, y, z)], 0.34, alike(IRON));
    wheel(m, vec3(x, y, z), Vec3::Z, 2.5, alike(IRON));
}

fn shell(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    if c.european() {
        frame_on_four(m, c);
    } else {
        frame(m, c);
    }
    match c.kind {
        Kind::Boxcar => boxcar(m, c),
        Kind::Oil => tank(m, c),
        Kind::Van => van(m, c),
        Kind::Wagon | Kind::OreWagon => wagon(m, c),
        _ => gondola(m, c),
    }
    mesh
}

fn boxcar(m: &mut Mesh, c: &Car) {
    let y = c.side;
    let (from, eave) = (c.foot, c.rim);
    block(m, vec3(0.0, 0.0, (from + 0.6 + eave) * 0.5), vec3(c.body * 2.0, (y - DEEP) * 2.0 + 0.1, eave - from - 0.6), mark(LEAF));
    for s in [-1.0, 1.0] {
        wall(m, s, [y, DEEP], [[-c.body, c.body], [from, eave + 0.2]], &[c.door], mark(WALL), mark(RIM));
        // the end with its gable
        let p = |y: f32, z: f32| vec3(s * (c.body - 0.1), y, z);
        plate(m, &[p(-y, from), p(y, from), p(y, eave), p(0.0, c.top - 1.2), p(-y, eave)], Vec3::X * s * 0.5, mark(END), mark(END));
    }
    // a low roof of boards that stands over the walls
    let over = 1.3;
    let roof = both(&[(y + over, eave - 0.1), (y + over, eave + 0.55), (0.0, c.top)]);
    let long = c.body + 1.4;
    let part = |i: usize| match i {
        1 | 2 => mark(ROOF),
        4 => mark(FLOOR),
        _ => mark(EDGE),
    };
    loft(m, [-long, long], [&roof, &roof], |_| false, part, mark(EDGE));
    // the boards to run on, on their saddles
    let up = c.top + 0.95;
    for k in [-1.0, 0.0, 1.0] {
        bar(m, vec3(-long - 1.6, k * 1.9, up), vec3(long + 1.6, k * 1.9, up), Vec3::Z, [1.7, 0.4], mark(STEP));
    }
    for x in row((c.body / 5.5) as i32, 2.0 * long / (c.body / 5.5).floor()) {
        block(m, vec3(x, 0.0, c.top + 0.3), vec3(1.0, 5.6, 1.2), alike(EDGE));
    }
    let [[x0, x1], [z0, z1]] = c.door;
    for s in [-1.0, 1.0] {
        // the track the door hangs from, and the one below: it goes to the back on both sides
        for (z, high) in [(z1 + 1.1, 0.9), (z0 - 0.7, 0.6)] {
            bar(m, vec3(x0 - SLIDE - 0.6, s * (y + 0.75), z), vec3(x1 + 0.9, s * (y + 0.75), z), Vec3::Z, [0.45, high], mark(IRON));
        }
        for x in row(5, (SLIDE + 14.0) / 4.0) {
            block(m, vec3(x - SLIDE * 0.5, s * (y + 0.4), z1 + 1.1), vec3(0.6, 0.9, 1.3), alike(IRON));
        }
        block(m, vec3(x1 + 0.6, s * (y + 0.35), (z0 + z1) * 0.5), vec3(0.8, 0.8, z1 - z0 + 1.4), mark(EDGE));
        let at = turned_to(s);
        // rungs up to the roof at one corner, a grab iron on it and one at the other corner
        for k in 0..5 {
            let z = 15.4 + k as f32 * (eave - 17.4) / 4.0;
            grab(m, at(c.body - 3.2, y, z), Vec3::X, Vec3::Y * s, [4.0, 0.9], 0.2, alike(IRON));
        }
        grab(m, at(-c.body + 3.2, y, 16.4), Vec3::X, Vec3::Y * s, [4.0, 0.9], 0.2, alike(IRON));
        grab(m, at(c.body + 0.4, 12.6, 18.0), Vec3::Y, Vec3::X * s, [4.0, 0.9], 0.2, alike(IRON));
        for t in [-1.0, 1.0] {
            // iron at the corners of the frame
            block(m, at(t * (c.body - 0.6), y + 0.05, 13.0), vec3(1.6, 0.4, 2.4), alike(STRAP));
        }
    }
    brake(m, c.body + 1.6, 6.2, c.top + 4.2);
    block(m, vec3(c.body + 1.0, 6.2, 14.0), vec3(1.6, 1.6, 0.8), alike(IRON));
}

/// The inner face of the side just built is bare boards, without its letters.
fn inner(m: &mut Mesh, s: f32) {
    let from = m.normals.len() - 24;
    for (n, uv) in m.normals[from..].iter().zip(&mut m.uvs[from..]) {
        if n[1] * s < -0.9 {
            *uv = mark(INSIDE);
        }
    }
}

fn gondola(m: &mut Mesh, c: &Car) {
    let (y, thick) = (c.side - 1.3, 0.9);
    let (floor, rim) = (c.foot + 0.5, c.rim);
    // the floor, and the boards of sides and ends around it
    block(m, vec3(0.0, 0.0, c.foot), vec3(c.body * 2.0, c.side * 2.0, 1.0), mark(INSIDE));
    let mid = (floor + rim) * 0.5;
    for s in [-1.0, 1.0] {
        block(m, vec3(0.0, s * (y - thick * 0.5), mid), vec3(c.body * 2.0 - 0.4, thick, rim - floor), mark(WALL));
        inner(m, s);
        block(m, vec3(s * (c.body - 0.8), 0.0, mid), vec3(1.0, y * 2.0 - 0.4, rim - floor), mark(END));
        let at = turned_to(s);
        // stakes in iron pockets hold the boards
        for x in c.stakes() {
            let top = rim - 0.3;
            bar(m, at(x, y + 0.6, 10.8), at(x, y + 0.6, top), Vec3::X, [1.2, 1.5], alike(STAKE));
            for z in [11.0, 12.8] {
                block(m, at(x, y + 0.9, z), vec3(2.2, 1.5, 0.5), alike(STRAP));
            }
        }
        for t in [-1.0, 1.0] {
            // an iron plate bent around each corner, posts at the ends
            block(m, at(t * (c.body - 1.3), y + 0.1, mid), vec3(2.2, 0.35, rim - floor - 0.4), alike(STRAP));
            block(m, at(c.body - 0.2, t * (y - 1.0), mid), vec3(0.35, 2.4, rim - floor - 0.4), alike(STRAP));
            bar(m, at(c.body + 0.2, t * 5.2, 10.8), at(c.body + 0.2, t * 5.2, rim), Vec3::Y, [1.3, 1.6], alike(STAKE));
        }
        grab(m, at(c.body - 4.4, y + 0.2, rim - 2.0), Vec3::X, Vec3::Y * s, [3.4, 0.9], 0.22, alike(IRON));
        // the shaft that lets the doors in the floor down, with its chain wheel
        rods(m, &[at(-c.pin() + 10.0, y - 3.4, 9.2), at(c.pin() - 10.0, y - 3.4, 9.2)], 0.4, mark(IRON));
        drum(m, at(3.0, y - 3.4, 9.2), at(3.6, y - 3.4, 9.2), 1.4, 8, alike(IRON));
    }
    // rods across keep the sides from bending out
    for x in row(3, c.body * 0.62) {
        rods(m, &[vec3(x, -y, rim - 2.6), vec3(x, y, rim - 2.6)], 0.3, alike(IRON));
    }
    brake(m, c.body + 1.6, 6.8, rim + 5.0);
}

/// The frame of the European ones, with buffers, chains and a long lever for the brake.
fn frame_on_four(m: &mut Mesh, c: &Car) {
    let beam = c.half - 4.4;
    let y = 13.8;
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        bar(m, at(-beam, y - 0.8, 11.6), at(beam, y - 0.8, 11.6), Vec3::Z, [1.6, 2.7], mark(SOLE));
        block(m, at(beam - 0.3, 0.0, 11.5), vec3(1.6, c.side * 2.0 - 0.6, 3.2), mark(SOLE));
        for t in [-1.0, 1.0] {
            buffer(m, at(beam + 0.4, t * 9.6, 11.6), Vec3::X * s, c.half - beam - 0.4, true);
            // iron straps hold the body on the frame
            for x in [0.3, 0.62] {
                bar(m, at(t * x * c.body, y + 0.2, 10.4), at(t * x * c.body, y + 0.2, 13.4), Vec3::X, [0.5, 1.2], alike(IRON));
            }
        }
        block(m, at(beam + 1.0, 0.0, 11.3), vec3(1.6, 1.5, 1.6), alike(IRON));
        bar(m, at(beam + 1.6, 0.0, 11.3), at(c.half - 0.2, 0.0, 10.9), Vec3::Z, [0.9, 0.7], alike(IRON));
        chain(m, at(c.half - 0.5, 0.0, 10.8), at(c.half + 0.1, 0.0, 6.6));
        // the lever along the side with its guide, and the shaft it turns
        let x = c.axles[1];
        rods(m, &[at(-1.0, y + 0.9, 7.6), at(x * 0.5, y + 0.9, 7.4), at(x + 8.0, y + 1.4, 8.4)], 0.34, alike(IRON));
        rods(m, &[at(x + 5.6, y + 0.2, 11.0), at(x + 5.6, y + 0.8, 6.0)], 0.3, alike(IRON));
        for t in [-1.0, 1.0] {
            bar(m, at(-1.0 + t * 3.0, y - 0.4, 10.6), at(-1.0, y - 0.4, 7.0), Vec3::Y, [0.9, 0.4], alike(IRON));
        }
        rods(m, &[at(-1.0, 0.0, 7.4), at(-1.0, y + 1.0, 7.4)], 0.4, alike(IRON));
    }
}

fn van(m: &mut Mesh, c: &Car) {
    let y = c.side;
    let (from, eave) = (c.foot, c.rim);
    block(m, vec3(0.0, 0.0, (from + eave) * 0.5), vec3(c.body * 2.0, (y - DEEP) * 2.0 + 0.1, eave - from), mark(LEAF));
    let arch = |over: f32| -> Vec<(f32, f32)> {
        let w = y + over;
        let rise = c.top - eave - 0.5;
        let mut half = vec![(w, eave - 0.1), (w, eave + 0.5)];
        half.extend([0.8f32, 0.6, 0.4, 0.2, 0.0].map(|t| (w * t, eave + 0.5 + rise * (1.0 - t * t))));
        both(&half)
    };
    let over = arch(0.0);
    for s in [-1.0, 1.0] {
        wall(m, s, [y, DEEP], [[-c.body, c.body], [from, eave + 0.2]], &[c.door], mark(WALL), mark(RIM));
        let p = |y: f32, z: f32| vec3(s * (c.body - 0.1), y, z);
        let mut outline = vec![p(-y, from), p(y, from)];
        outline.extend(over[1..over.len() - 1].iter().map(|&(y, z)| p(y, z - 0.4)));
        plate(m, &outline, Vec3::X * s * 0.6, mark(END), mark(END));
        let at = turned_to(s);
        // posts outside: at the ends, between them, two on the end wall
        for w in [-5.2, 5.2] {
            bar(m, at(c.body + 0.8, w, 10.6), at(c.body + 0.8, w, eave + 0.4), Vec3::Y, [0.7, 1.6], alike(STRAP_POST));
        }
        for t in [-1.0, 1.0] {
            for x in [c.body - 0.7, c.body * 0.62] {
                bar(m, at(t * x, y + 0.15, from), at(t * x, y + 0.15, eave), Vec3::X, [0.7, 1.4], alike(STRAP_POST));
            }
            grab(m, at(c.body + 0.5, t * 12.8, 21.0), Vec3::Z, Vec3::X * s, [6.0, 0.9], 0.2, alike(IRON));
        }
        // the step under the door
        block(m, at(0.0, y + 0.2, 7.6), vec3(17.0, 2.6, 0.5), alike(STEP));
        for x in [-7.0, 7.0] {
            rods(m, &[at(x, 12.8, 11.4), at(x, 13.6, 7.3), at(x, y + 1.3, 7.3)], 0.28, alike(IRON));
        }
        let [[x0, x1], [z0, z1]] = c.door;
        for (z, high) in [(z1 + 0.9, 0.8), (z0 - 0.6, 0.5)] {
            bar(m, vec3(x0 - SLIDE - 0.4, s * (y + 1.0), z), vec3(x1 + 0.9, s * (y + 1.0), z), Vec3::Z, [0.5, high], mark(IRON));
        }
        for x in [x0 - 0.7, x1 + 0.7] {
            bar(m, vec3(x, s * (y + 0.15), from), vec3(x, s * (y + 0.15), eave), Vec3::X, [0.7, 1.2], alike(STRAP_POST));
        }
    }
    let roof = arch(0.9);
    let last = roof.len() - 1;
    let part = |i: usize| match i {
        i if i == last => mark(FLOOR),
        i if i == 0 || i == last - 1 => mark(EDGE),
        _ => mark(ROOF),
    };
    loft(m, [-c.body - 1.2, c.body + 1.2], [&roof, &roof], |i| i > 1 && i < last - 1, part, mark(EDGE));
}

fn wagon(m: &mut Mesh, c: &Car) {
    let (y, thick) = (c.side, 1.0);
    let (floor, rim) = (c.foot + 0.5, c.rim);
    block(m, vec3(0.0, 0.0, c.foot), vec3(c.body * 2.0, y * 2.0, 0.9), mark(INSIDE));
    let mid = (floor + rim) * 0.5;
    for s in [-1.0, 1.0] {
        block(m, vec3(0.0, s * (y - thick * 0.5), mid), vec3(c.body * 2.0, thick, rim - floor), mark(WALL));
        inner(m, s);
        block(m, vec3(s * (c.body - 0.6), 0.0, mid), vec3(1.0, y * 2.0 - 0.4, rim - floor), mark(END));
        let at = turned_to(s);
        for t in [-1.0, 1.0] {
            // plates around the corners, with their bolts
            block(m, at(t * (c.body - 1.4), y + 0.05, mid), vec3(2.8, 0.3, rim - floor), mark(STRAP));
            block(m, at(c.body - 0.05, t * (y - 1.3), mid), vec3(0.3, 2.6, rim - floor), mark(STRAP));
            bar(m, at(c.body + 0.5, t * 6.0, 10.4), at(c.body + 0.5, t * 6.0, rim), Vec3::Y, [1.2, 1.9], alike(STAKE));
            // posts beside the door in the middle, a brace down to the frame
            bar(m, at(t * 9.4, y + 0.15, 12.6), at(t * 9.4, y + 0.15, rim), Vec3::X, [0.6, 1.3], alike(STRAP));
            bar(m, at(t * (c.body - 3.4), y + 0.12, rim - 1.0), at(t * 11.0, y + 0.12, floor + 0.6), Vec3::Y, [0.9, 0.35], alike(STRAP));
            // the door hangs from its foot, pins hold it above
            bar(m, at(t * 4.6, y + 0.2, 12.0), at(t * 4.6, y + 0.2, rim - 1.6), Vec3::X, [0.4, 1.0], alike(STRAP));
            drum(m, at(t * 4.6 - 0.8, y + 0.4, 12.8), at(t * 4.6 + 0.8, y + 0.4, 12.8), 0.55, 6, alike(IRON));
            rods(
                m,
                &[at(t * 8.0, y + 0.1, rim - 1.4), at(t * 8.0, y + 1.0, rim - 1.4), at(t * 8.0, y + 1.0, rim - 4.0)],
                0.26,
                alike(IRON),
            );
        }
        // a strip of iron on the edge of the planks
        bar(m, at(-c.body, y - 0.5, rim + 0.1), at(c.body, y - 0.5, rim + 0.1), Vec3::Z, [1.2, 0.25], mark(STRAP));
    }
}

/// The coal or the ore: hills in a row, seen from above only.
fn heap(c: &Car) -> Mesh {
    let (long, wide) = (c.body - 1.5, c.side - 2.4);
    let hills = ((long * 2.0 / 26.0).round() as i32).max(2);
    let step = 2.0 * long / hills as f32;
    let (nx, ny) = ((long * 2.0 / 3.4) as usize, 8);
    let high = if c.ore() { 3.6 } else { 5.6 };
    let z = |x: f32, y: f32| {
        let hill = 0.5 + 0.5 * ((x / step + if hills % 2 == 0 { 0.5 } else { 0.0 }) * std::f32::consts::TAU).cos();
        let across = 1.0 - (y / wide).abs().powi(2);
        let edge = ramp(long - x.abs(), 0.0, 4.0);
        let own = NOISE.rough(x * 0.5 + 40.0, y * 0.5 + 9.0) - 0.45;
        c.rim - 1.6
            + high * across * (0.35 + 0.65 * hill) * edge
            + (1.4 * own + 0.9 * (NOISE.at(x * 0.9 + 7.0, y * 0.9) - 0.5)) * across.max(0.25)
    };
    let mut m = Mesh::default();
    let at = |i: usize, j: usize| {
        let (x, y) = (long * (2.0 * i as f32 / nx as f32 - 1.0), wide * (2.0 * j as f32 / ny as f32 - 1.0));
        vec3(x, y, z(x, y))
    };
    let normal = |p: Vec3| {
        let e = 0.8;
        vec3(z(p.x - e, p.y) - z(p.x + e, p.y), z(p.x, p.y - e) - z(p.x, p.y + e), 2.0 * e).normalize()
    };
    for i in 0..nx {
        for j in 0..ny {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            for t in [[0, 1, 2], [0, 2, 3]] {
                let p = t.map(|k| q[k]);
                m.face(&p, (p[1] - p[0]).cross(p[2] - p[0]).normalize(), |_| mark(HEAP));
                let from = m.normals.len() - 3;
                for (n, p) in m.normals[from..].iter_mut().zip(p) {
                    *n = normal(p).to_array();
                }
            }
        }
    }
    m
}

fn tank(m: &mut Mesh, c: &Car) {
    let (z, long) = (c.middle(), c.long());
    // the deck
    block(m, vec3(0.0, 0.0, 13.6), vec3(c.body * 2.0, c.side * 2.0 + 0.8, 0.8), mark(STEP));
    let rings = [
        (-long, 0.0),
        (-long, R * 0.86),
        (-long + 0.35, R * 0.95),
        (-long + 1.0, R),
        (long - 1.0, R),
        (long - 0.35, R * 0.95),
        (long, R * 0.86),
        (long, 0.0),
    ];
    turned(m, vec3(0.0, 0.0, z), Vec3::X, &rings, 24, |k| if k == 3 { mark(BARREL) } else { round(HEAD) });
    // the dome with its lid
    let foot = z + R - 1.8;
    let lid = c.top + 1.6;
    let dome = [
        (0.0, 0.0),
        (0.0, DOME_R + 0.9),
        (2.2, DOME_R + 0.7),
        (2.3, DOME_R),
        (lid - foot - 1.0, DOME_R),
        (lid - foot - 1.0, DOME_R + 0.4),
        (lid - foot - 0.4, DOME_R + 0.4),
        (lid - foot, DOME_R * 0.8),
        (lid - foot + 0.3, 0.0),
    ];
    turned(m, vec3(0.0, 0.0, foot), Vec3::Z, &dome, 18, |k| if k < 4 { mark(DOME) } else { round(DOME) });
    drum(m, vec3(0.0, 0.0, lid), vec3(0.0, 0.0, lid + 0.8), 2.6, 10, alike(STRAP));
    bar(m, vec3(-3.4, 0.0, lid + 0.9), vec3(3.4, 0.0, lid + 0.9), Vec3::Z, [0.8, 0.5], alike(IRON));
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        // timbers that the barrel lies on, cut to its shape
        for x in [long - 6.0, long * 0.34] {
            let p = |y: f32, z: f32| at(x - 1.2, y, z);
            let across = Vec3::X * s * 2.4;
            for t in [-1.0, 1.0] {
                plate(m, &[p(0.0, 13.8), p(t * 5.4, 13.8), p(t * 5.4, 15.8), p(0.0, 14.8)], across, alike(SOLE), alike(SOLE));
                let horn = [p(t * 5.4, 13.8), p(t * 11.0, 13.8), p(t * 11.0, 20.0), p(t * 9.6, 20.0), p(t * 5.4, 15.8)];
                plate(m, &horn, across, alike(SOLE), alike(SOLE));
            }
            // iron straps over it, down to the frame
            let ring = [(-0.55, 0.0), (-0.55, R + 0.18), (0.55, R + 0.18), (0.55, 0.0)];
            turned(m, at(x, 0.0, z), Vec3::X, &ring, 24, |_| alike(STRAP));
            for t in [-1.0, 1.0] {
                rods(m, &[at(x, t * (R + 0.2), z), at(x, t * (R + 0.7), 13.6)], 0.32, alike(IRON));
                drum(m, at(x, t * (R + 0.7), 13.8), at(x, t * (R + 0.7), 14.9), 0.7, 6, alike(IRON));
            }
        }
        // blocks at the ends keep it from sliding
        block(m, at(long + 0.9, 0.0, 16.4), vec3(1.7, 20.0, 5.0), alike(SOLE));
        for t in [-1.0, 1.0] {
            let p = |x: f32, z: f32| at(long + 1.7 + x, t * 7.0, z);
            plate(m, &[p(0.0, 14.0), p(2.6, 14.0), p(0.0, 18.4)], (at(0.0, 1.0, 0.0) - at(0.0, 0.0, 0.0)) * 1.6, alike(SOLE), alike(SOLE));
            // stakes with a rail along the edge
            let far = c.body - 0.8;
            let side = t * (c.side - 0.2);
            if t > 0.0 {
                rods(m, &[at(-far, side, 13.4), at(-far, side, 23.0), at(far, side, 23.0), at(far, side, 13.4)], 0.26, mark(IRON));
                for x in row((c.body / 9.0) as i32, 2.0 * far / ((c.body / 9.0).floor() + 1.0)) {
                    rods(m, &[at(x, side, 13.4), at(x, side, 23.0)], 0.22, alike(IRON));
                }
            }
        }
        // a ladder up to the dome
        for t in [-1.0, 1.0] {
            rods(
                m,
                &[at(t * 1.9 - 5.4, c.side - 1.4, 13.8), at(t * 1.9 - 5.4, R + 0.8, z + 1.5), at(t * 1.9 - 5.4, 4.0, z + R + 0.3)],
                0.28,
                alike(IRON),
            );
        }
        for k in 0..5 {
            let up = k as f32 / 5.0;
            let y = c.side - 1.5 - up * (c.side - R - 2.2);
            rods(m, &[at(-7.3, y, 15.8 + up * 10.6), at(-3.5, y, 15.8 + up * 10.6)], 0.22, alike(IRON));
        }
    }
    brake(m, c.body + 1.4, 6.6, 27.0);
}

fn doors(c: &Car) -> Mesh {
    let mut m = Mesh::default();
    let [[x0, x1], [z0, z1]] = c.door;
    for s in [-1.0, 1.0] {
        let y = |off: f32| s * (c.side + off);
        // (on the van it runs outside the posts)
        let y = |off: f32| y(off + if c.kind == Kind::Van { 0.4 } else { 0.0 });
        block(&mut m, vec3(0.0, y(0.65), (z0 + z1) * 0.5), vec3(x1 - x0 + 0.8, 0.8, z1 - z0 + 0.6), mark(DOOR));
        for x in [x0 + 2.2, x1 - 2.2] {
            // it hangs on wheels
            block(&mut m, vec3(x, y(1.15), z1 - 0.2), vec3(1.0, 0.35, 3.0), alike(IRON));
            drum(&mut m, vec3(x, y(1.0), z1 + 1.5), vec3(x, y(1.6), z1 + 1.5), 0.9, 8, alike(IRON));
        }
        grab(&mut m, vec3(x0 + 1.6, y(1.0), (z0 + z1) * 0.5 - 1.0), Vec3::Z, Vec3::Y * s, [3.0, 0.8], 0.24, alike(IRON));
        block(&mut m, vec3(x1 - 0.6, y(1.15), (z0 + z1) * 0.5 - 1.0), vec3(2.4, 0.4, 0.7), alike(IRON));
    }
    m
}

/// The meshes: the car, what stands around its wheels, a pair of these, the doors, the load.
pub(crate) fn build(kind: Kind, length: f32, top: f32) -> Built {
    let c = Car::new(kind, length, top);
    let mut shell = shell(&c);
    let mut frame = Mesh::default();
    for s in [-1.0, 1.0] {
        if c.european() {
            let at = turned_to(s);
            for &x in &c.axles {
                guard(&mut frame, &at, x, 12.9);
                // the shoe of the brake
                shoe(&mut frame, &at, [x, AXLE, 4.6], -x.signum(), alike(IRON));
                rods(&mut frame, &[at(x - x.signum() * 5.5, 10.4, 5.0), at(-1.0, 10.8, 7.4)], 0.3, alike(IRON));
            }
        } else {
            archbar(&mut frame, s, s * c.pin(), (c.axles[3] - c.axles[2]) * 0.5);
        }
    }
    let mut wheels = if c.european() { pair(Wheels::Spokes, 13.2) } else { pair(Wheels::Cast, 13.2) };
    let mut doors = if c.sliding() { doors(&c) } else { Mesh::default() };
    let mut load = if c.open() { heap(&c) } else { Mesh::default() };
    let fine = |part: u8| match part {
        FLOOR | LEAF => 0.25,
        IRON | STEP | SPRING | SOLE | STAKE | STRAP | INSIDE | STRAP_POST => 0.8,
        HEAP => 1.2,
        ROOF | EDGE => 0.7,
        _ => 1.0,
    };
    let baked = {
        let mut all = vec![&mut shell, &mut frame, &mut wheels];
        if c.sliding() {
            all.push(&mut doors);
        }
        if c.open() {
            all.push(&mut load);
        }
        let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 11.0, fine: &fine, also: &[], loose: 2 };
        lift(all[2], ALOFT);
        let baked = bake(&mut all, &plan, |p| paint(p, &c));
        lift(all[2], -ALOFT);
        baked
    };
    Built { meshes: vec![shell, frame, wheels, doors, load], baked, more: Vec::new() }
}

pub(crate) const WHITE: Rgb = [214, 208, 192];
pub(crate) const BARE: Rgb = [156, 138, 114];

/// Planks once painted, here and there bare and grey.
pub(crate) fn worn(p: &mut Canvas, parts: &[u8], boards: Boards, bare: f32) {
    p.all(parts, |d, s| {
        d.paint(s);
        d.boards(s, boards);
        let [a, b] = s.flat;
        let (across, along) = if boards.upright { (a, b) } else { (b, a) };
        let own = NOISE.pick(((across / boards.wide).floor() + 80.0) as usize, 31);
        let flake = NOISE.rough(along * 0.22 + own * 60.0, across * 2.6) * 0.7 + 0.3 * NOISE.at(along * 1.1, across * 7.0);
        let much = bare * ramp(flake + 0.24 * own, 0.52, 0.7);
        d.mix(BARE, much);
        d.dull(much);
        d.high -= 0.05 * much;
    });
}

fn paint(p: &mut Canvas, c: &Car) {
    match p.part() {
        WALL | END | DOOR | BARREL | HEAD | DOME => {
            p.wear = Wear { grime: 0.7, dust: 0.35, reach: 20.0, soot: 0.3, rain: 0.6, edges: 0.5, ..Wear::default() };
        }
        ROOF | EDGE => p.wear = Wear { grime: 0.7, dust: 0.0, soot: 0.7, rain: 0.4, edges: 0.4, ..Wear::default() },
        STEP => p.wear = Wear { grime: 0.6, dust: 0.2, reach: 16.0, soot: 0.35, rain: 0.2, edges: 0.4, ..Wear::default() },
        HEAP => p.wear = Wear { grime: 0.0, dust: 0.0, reach: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, shade: 0.8, ..Wear::default() },
        INSIDE | LEAF | RIM => p.wear = Wear { grime: 0.9, dust: 0.5, reach: 30.0, soot: 0.3, rain: 0.0, edges: 0.2, ..Wear::default() },
        _ => p.wear = Wear { grime: 0.6, dust: 0.3, reach: 15.0, soot: 0.0, rain: 0.2, edges: 0.5, ..Wear::default() },
    }
    if p.part() == SPRING {
        p.wear.rust = 0.1;
    }
    // wood does not rust, nor coal
    if matches!(p.part(), WALL | END | DOOR | ROOF | EDGE | STEP | HEAP | INSIDE | LEAF | RIM | SOLE | STAKE | STRAP_POST) {
        p.wear.rust = 0.0;
    }
    p.all(&[FLOOR, IRON, STRAP], |d, s| d.iron(s));
    p.all(&[SPRING], |d, s| {
        d.iron(s);
        d.light(1.2);
    });
    p.all(&[COIL], coil);
    paint_wheels(p, if c.european() { Wheels::Spokes } else { Wheels::Cast });
    p.all(&[WEB], |d, s| {
        if c.european() {
            return;
        }
        // cast with holes: they are dark
        let (a, r) = (s.at.x.atan2(s.at.z - AXLE - ALOFT), s.at.x.hypot(s.at.z - AXLE - ALOFT));
        let hole = ramp(((a * 3.0 / std::f32::consts::PI).fract().abs() - 0.5).abs() * r, 0.8, 0.6) * ramp((r - 2.7).abs(), 0.6, 0.5);
        d.light(1.0 - 0.6 * hole);
        d.high -= 0.3 * hole;
    });
    p.all(&[RIM, LEAF], |d, s| d.planks(s, Boards { wide: 1.5, upright: false, joint: 0.1 }));
    p.all(&[STEP], |d, s| {
        d.planks(s, Boards { wide: if c.kind == Kind::Oil { 1.9 } else { 9.0 }, upright: c.kind == Kind::Oil, joint: 0.12 })
    });
    match c.kind {
        Kind::Boxcar => paint_boxcar(p, c),
        Kind::Oil => paint_tank(p, c),
        Kind::Van => paint_van(p, c),
        Kind::Wagon | Kind::OreWagon => paint_wagon(p, c),
        _ => paint_gondola(p, c),
    }
}

fn paint_van(p: &mut Canvas, c: &Car) {
    worn(p, &[WALL, END, DOOR], Boards { wide: 1.95, upright: false, joint: 0.17 }, 0.16);
    p.all(&[STRAP_POST, EDGE], |d, s| {
        d.paint(s);
        d.light(0.86);
    });
    p.all(&[SOLE], |d, s| d.painted(s, [44, 43, 43]));
    p.all(&[ROOF], |d, s| {
        d.canvas(s, [104, 103, 98]);
        let off = (s.at.x / 7.0 - (s.at.x / 7.0).round()).abs() * 7.0;
        d.high += 0.12 * ramp(off, 0.3, 0.12);
        d.light(1.0 - 0.16 * ramp(off, 0.6, 0.25));
    });
    let w = p.lay(&[WALL]);
    let x = c.body * 0.81;
    p.write(&w, [-x - 3.6, c.foot + 5.2], 1.9, 0.9, "G 481", WHITE);
    p.write(&w, [-x - 3.6, c.foot + 2.6], 1.2, 0.9, "10 T", WHITE);
    p.write(&w, [x - 4.4, c.foot + 2.6], 1.1, 0.9, "TARE 6200", WHITE);
    for x in [-c.body * 0.81, c.body * 0.81] {
        nails_up(p, &w, x + 6.0, [c.foot + 1.0, c.rim - 0.6]);
        nails_up(p, &w, x - 5.8, [c.foot + 1.0, c.rim - 0.6]);
    }
    p.runs(&w, [[-c.body, c.body], [c.foot + 4.0, c.rim]], GRIME, 0.4, 5.0);
    let d = p.lay(&[DOOR]);
    let [[x0, x1], [z0, z1]] = c.door;
    for area in
        [[[x0 - 0.4, x0 + 1.0], [z0 - 0.3, z1 + 0.3]], [[x1 - 1.0, x1 + 0.4], [z0 - 0.3, z1 + 0.3]], [[-0.7, 0.7], [z0 - 0.3, z1 + 0.3]]]
    {
        batten(p, &d, area, 0.28);
    }
    p.write(&d, [-6.0, z1 - 4.0], 1.3, 0.8, "NO 8", WHITE);
    let e = p.lay(&[END]);
    p.write(&e, [-3.6, c.rim - 5.4], 1.6, 0.9, "481", WHITE);
}

/// The nails that hold each board to a post.
pub(crate) fn nails_up(p: &mut Canvas, lay: &Lay, x: f32, [from, to]: [f32; 2]) {
    p.rivets(lay, [x, from], [x, to], 0.98, 0.13);
}

fn paint_wagon(p: &mut Canvas, c: &Car) {
    worn(p, &[WALL, END], Boards { wide: 2.45, upright: false, joint: 0.2 }, 0.42);
    worn(p, &[STAKE], Boards { wide: 40.0, upright: false, joint: 0.0 }, 0.4);
    worn(p, &[SOLE], Boards { wide: 40.0, upright: false, joint: 0.0 }, 0.3);
    p.all(&[STRAP], |d, s| {
        d.iron(s);
        // bolts in the plates of the corners and along the bands
        let b = (s.at.z / 2.45).fract() - 0.5;
        let near = |v: f32| (v / 1.5).fract().abs() * 1.5 - 0.75;
        let off = (b * 2.45).hypot(near(if s.n.x.abs() > 0.8 { s.at.y } else { s.at.x }));
        if off < 0.42 {
            d.high += 0.3 * (1.0 - off * off * 5.0).max(0.0);
            d.light(1.2);
        }
    });
    p.all(&[INSIDE], |d, s| d.planks(s, Boards { wide: 1.9, upright: s.n.z > 0.5, joint: 0.14 }));
    let ore = c.ore();
    p.all(&[HEAP], |d, s| lumps(d, s, ore));
    let w = p.lay(&[WALL]);
    let far = (c.body + 10.0) * 0.5;
    let high = (c.rim - c.foot) * 0.42;
    p.write(&w, [-far - 4.6, c.rim - 2.2 - high * 0.8], high * 0.8, 1.0, "749", WHITE);
    p.write(&w, [-far - 6.0, c.foot + 1.3], 1.2, 0.95, "LOAD 9 TONS", WHITE);
    p.write(&w, [far - 1.0, c.foot + 1.3], 1.2, 0.95, "749", WHITE);
    for x in [-9.0, 9.0] {
        p.joint(&w, [x, c.foot + 0.6], [x, c.rim], 0.2);
    }
    p.runs(&w, [[-c.body, c.body], [c.foot, c.rim]], if ore { [104, 60, 40] } else { GRIME }, 0.5, 5.0);
}

/// Lumps with sharp edges, some of them bright.
fn lumps(d: &mut crate::bake::Dab, s: &Spot, ore: bool) {
    d.lumps(s, if ore { [146, 82, 54] } else { [52, 52, 56] });
    let [a, b] = [s.at.x, s.at.y];
    // each lump is the ground nearest to its middle
    let (mut first, mut second, mut own) = (9.0f32, 9.0f32, 0.0);
    for i in -1..=1 {
        for j in -1..=1 {
            let (x, y) = ((a * 0.95).floor() + i as f32, (b * 0.95).floor() + j as f32);
            let pick = |k: usize| NOISE.pick((x + 200.0) as usize + k, (y + 200.0) as usize);
            let off = (a * 0.95 - x - pick(0)).hypot(b * 0.95 - y - pick(37));
            if off < first {
                (second, first, own) = (first, off, pick(71));
            } else {
                second = second.min(off);
            }
        }
    }
    let gap = ramp(second - first, 0.0, 0.22);
    d.light((0.35 + 0.65 * gap) * (0.7 + 0.75 * own * own));
    d.high += 0.55 * gap + 0.3 * own;
    d.mirror *= 0.5 + 1.6 * f32::from(u8::from(own > 0.8));
}

fn paint_boxcar(p: &mut Canvas, c: &Car) {
    let upright = Boards { wide: 1.02, upright: true, joint: 0.17 };
    worn(p, &[WALL, END, DOOR], upright, 0.3);
    p.all(&[SOLE, EDGE], |d, s| {
        d.paint(s);
        d.light(0.82);
    });
    p.all(&[ROOF], |d, s| {
        d.painted(s, [104, 82, 68]);
        d.boards(s, Boards { wide: 2.2, upright: true, joint: 0.14 });
        d.mix(BARE, 0.3 * NOISE.rough(s.at.x * 0.3, s.at.y * 0.2));
    });
    let w = p.lay(&[WALL]);
    // the lowest edge covers the beam of the frame: a line of nails above it and under the roof
    for z in [c.foot + 1.2, c.foot + 2.6, c.rim - 1.0] {
        nails(p, &w, [-c.body + 0.5, c.body - 0.5], z);
    }
    let left = -c.body + 6.8;
    p.write(&w, [left, c.rim - 7.4], 2.6, 1.1, "NO 2046", WHITE);
    for (k, text) in ["CAPY 20000", "LT WT 16500"].into_iter().enumerate() {
        p.write(&w, [left, c.foot + 5.4 - k as f32 * 2.0], 1.3, 0.95, text, WHITE);
    }
    p.write(&w, [c.body - 17.0, c.foot + 4.4], 1.0, 0.9, "BUILT 5-28", WHITE);
    p.runs(&w, [[-c.body, c.body], [c.foot + 6.0, c.rim]], GRIME, 0.4, 5.0);
    p.runs(&w, [[-c.body, c.body], [c.foot, c.foot + 7.0]], RUST, 0.14, 25.0);
    let e = p.lay(&[END]);
    p.write(&e, [-6.4, c.rim - 6.0], 2.4, 1.0, "2046", WHITE);
    let d = p.lay(&[DOOR]);
    let [[x0, x1], [z0, z1]] = c.door;
    let areas = [
        [[x0 - 0.3, x1 + 0.3], [z0, z0 + 1.7]],
        [[x0 - 0.3, x1 + 0.3], [z1 - 1.7, z1]],
        [[x0 - 0.3, x1 + 0.3], [(z0 + z1) * 0.5 - 0.9, (z0 + z1) * 0.5 + 0.9]],
    ];
    for area in areas {
        batten(p, &d, area, 0.28);
        nails(p, &d, area[0], (area[1][0] + area[1][1]) * 0.5);
    }
}

/// A row of nails, two in each board.
fn nails(p: &mut Canvas, lay: &Lay, [from, to]: [f32; 2], z: f32) {
    p.rivets(lay, [from, z], [to, z], 1.02, 0.12);
}

fn paint_gondola(p: &mut Canvas, c: &Car) {
    let flat = Boards { wide: 2.5, upright: false, joint: 0.2 };
    worn(p, &[WALL, END], flat, 0.62);
    p.all(&[STAKE], |d, s| {
        d.painted(s, BARE);
        let grain = NOISE.at(s.at.z * 0.4 + s.at.x, (s.at.x + s.at.y) * 6.0);
        d.light(0.6 + 0.5 * grain);
        d.mix_paint(0.3);
        d.dull(0.7);
        // the heads of the bolts
        for z in [c.foot + 2.1, c.rim - 1.5] {
            let off = (s.at.z - z).hypot(near_stake(c, s));
            if s.n.y.abs() > 0.9 && off < 0.5 {
                d.iron(s);
                d.high += 0.35 * (1.0 - off * off * 3.0).max(0.0);
            }
        }
    });
    worn(p, &[SOLE], Boards { wide: 40.0, upright: false, joint: 0.0 }, 0.75);
    p.all(&[INSIDE], |d, s| d.planks(s, Boards { wide: 1.9, upright: s.n.z > 0.5, joint: 0.14 }));
    let ore = c.ore();
    p.all(&[HEAP], |d, s| lumps(d, s, ore));
    let w = p.lay(&[WALL]);
    let middle = (c.foot + c.rim) * 0.5;
    // letters go between the stakes
    let stakes = c.stakes();
    let gap = |k: usize| (stakes[k] + stakes[k + 1]) * 0.5;
    p.write(&w, [gap(1) - 3.0, middle - 0.9], 2.0, 0.82, if ore { "615" } else { "874" }, WHITE);
    let last = gap(stakes.len() - 2);
    for (k, text) in ["CAPY", "30000"].into_iter().enumerate() {
        p.write(&w, [last - 2.6, c.foot + 4.4 - k as f32 * 1.8], 1.2, 0.95, text, WHITE);
    }
    p.runs(&w, [[-c.body, c.body], [c.foot, c.rim]], if ore { [104, 60, 40] } else { GRIME }, 0.55, 5.0);
}

/// How far a point is along the car from the nearest stake.
fn near_stake(c: &Car, s: &Spot) -> f32 {
    c.stakes().iter().map(|x| (x - s.at.x).abs()).fold(f32::MAX, f32::min)
}

fn paint_tank(p: &mut Canvas, c: &Car) {
    worn(p, &[SOLE], Boards { wide: 40.0, upright: false, joint: 0.0 }, 0.35);
    let sheets = |d: &mut crate::bake::Dab, s: &Spot| {
        d.painted(s, [62, 62, 64]);
        d.rust(s, 0.22);
    };
    p.all(&[BARREL, HEAD, DOME], sheets);
    let z = c.middle();
    let b = p.lay_by(&[BARREL], |s| {
        let side = if s.n.y < 0.0 { -1.0 } else { 1.0 };
        [-side * s.at.x, -(s.at.y * side).max(0.0).atan2(s.at.z - z) * R]
    });
    let seams = c.seams();
    let half = -R * std::f32::consts::FRAC_PI_2;
    for (k, &x) in seams.iter().enumerate() {
        p.joint(&b, [x, -33.0], [x, 0.0], 0.16);
        for by in [-0.8, 0.8] {
            p.rivets(&b, [x + by, -32.0], [x + by, -0.4], 1.3, 0.24);
        }
        // sheets lie over each other in turn
        let next = seams.get(k + 1).copied().unwrap_or(c.long());
        if k % 2 == 0 {
            p.raise(&b, [[x, next], [-34.0, 1.0]], 0.22, 0.12);
        }
    }
    for s in [-1.0, 1.0] {
        p.rivets(&b, [s * (c.long() - 1.7), -32.0], [s * (c.long() - 1.7), -0.4], 1.2, 0.24);
    }
    // a seam along it, and oil that ran down from the dome
    p.joint(&b, [-c.long(), half - 6.4], [c.long(), half - 6.4], 0.14);
    p.rivets(&b, [-c.long(), half - 5.7], [c.long(), half - 5.7], 1.3, 0.22);
    p.runs(&b, [[-DOME_R - 2.0, DOME_R + 2.0], [half - 9.0, -4.0]], [16, 15, 15], 0.8, 3.0);
    p.runs(&b, [[-c.long(), c.long()], [half - 8.0, -1.0]], RUST, 0.16, 13.0);
    let x = -c.long() * 0.72;
    p.write(&b, [x - 4.0, half + 1.4], 4.2, 1.05, "129", WHITE);
    p.write(&b, [-x - 7.0, half + 1.8], 3.4, 1.05, "OIL", WHITE);
    let h = p.lay_by(&[HEAD], |s| [s.at.x.signum() * s.at.y, s.at.z]);
    let n = 26;
    for k in 0..n {
        let (s, co) = (std::f32::consts::TAU * k as f32 / n as f32).sin_cos();
        let at = [co * R * 0.84, z + s * R * 0.84];
        p.rivets(&h, at, at, 1.0, 0.26);
    }
    p.write(&h, [-4.4, z - 1.6], 3.2, 1.0, "129", WHITE);
    let d = p.lay_by(&[DOME], |s| [s.at.y.atan2(s.at.x) * DOME_R, s.at.z]);
    for z in [z + R + 0.9, c.top - 0.2] {
        p.rivets(&d, [-17.4, z], [17.4, z], 1.2, 0.22);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    /// From hookup to hookup, short and long.
    const LENGTHS: [f32; 2] = [87.7, 118.6];
    const TOPS: [f32; 4] = [40.93, 42.79, 44.65, 46.51];

    #[test]
    fn every_body_is_closed_and_within_its_length() {
        for kind in [Kind::Boxcar, Kind::Coal, Kind::Ore, Kind::Oil, Kind::Van, Kind::Wagon, Kind::OreWagon] {
            for (length, top) in LENGTHS.into_iter().flat_map(|l| TOPS.map(|t| (l, t))) {
                let c = Car::new(kind, length, top);
                for m in [shell(&c), doors(&c)] {
                    assert_eq!(closed(&m), Ok(()), "{kind:?} {length} {top}");
                    let far = m.positions.iter().map(|p| p[0].abs()).fold(0.0, f32::max);
                    let wide = m.positions.iter().map(|p| p[1].abs()).fold(0.0, f32::max);
                    let low = m.positions.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
                    assert!(far < length * 0.5 + 0.8 && wide < 20.0 && low > 1.5, "{kind:?} {far} {wide} {low}");
                }
            }
        }
    }

    #[test]
    fn the_heap_lies_between_the_boards_and_above_the_floor() {
        for kind in [Kind::Coal, Kind::Ore, Kind::Wagon, Kind::OreWagon] {
            for length in LENGTHS {
                let c = Car::new(kind, length, TOPS[2]);
                for p in heap(&c).positions {
                    let [x, y, z] = p;
                    assert!(x.abs() < c.body - 1.2 && y.abs() < c.side - 2.0 && z > c.foot + 3.0 && z < c.top, "{kind:?} {p:?}");
                }
            }
        }
    }

    #[test]
    fn no_car_has_too_many_triangles() {
        for kind in [Kind::Boxcar, Kind::Coal, Kind::Ore, Kind::Oil, Kind::Van, Kind::Wagon, Kind::OreWagon] {
            for length in LENGTHS {
                let (b, p) = (build(kind, length, TOPS[1]), places(kind, length, TOPS[1]));
                let [body, frame, wheels, doors, load] = std::array::from_fn(|k| b.meshes[k].triangles.len());
                let all = body + frame + wheels * p.axles.len() + doors + load;
                assert!(all < 5200, "{kind:?} {length}: {all}, of these {body} {doors} {load} above");
            }
        }
    }
}
