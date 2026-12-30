//! Coaches and vans of Europe from 1860 to 1899. The coach is built after one of 1880 with four wheels: a
//! door to each compartment with small slats over it, rounded panels between thin mouldings, gold lines,
//! tall lamps on a low roof. The van goes with it: narrow panels, double doors, and in the middle a box
//! from which the guard looks along the train. Long ones have six wheels.
//! X runs along the car, Y to its left, Z up from the rails; 13 units are a metre.
use crate::bake::shapes::{bar, block, both, drum, grab, loft, plate, rods, turned, wall};
use crate::bake::stuff::{Boards, DUST, GRIME, NOISE, SOOT, ramp};
use crate::bake::{Area, Built, Canvas, Dab, Lay, Plan, Share, Wear, alike, around, bake, cover, mark};
use crate::early_model::{ALOFT, Places, ROLLING, axle_box, lift, row, shoe, wheel_iron, width};
use crate::riders::{Light, Pose, UNIFORM, Who, mix, rider};
use crate::steel::Picture;
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

const WALL: u8 = 1;
/// What is seen in the openings of the wall.
const LEAF: u8 = 2;
const RIM: u8 = 3;
const END: u8 = 4;
const ROOF: u8 = 5;
/// The moulding under the roof.
const EDGE: u8 = 6;
const FLOOR: u8 = 7;
/// The long beams of the frame.
const SOLE: u8 = 8;
const IRON: u8 = 9;
/// Boards to step on.
const STEP: u8 = 10;
const BRASS: u8 = 11;
const LAMP: u8 = 12;
const HEAD: u8 = 13;
const SLAT: u8 = 14;
const TYRE: u8 = 15;
const WEB: u8 = 16;
const DOOR: u8 = 17;
/// The room behind the double doors.
const ROOM: u8 = 18;
/// The guard's box: its front, and its ends with their windows.
const BOX: u8 = 19;
const PEEP: u8 = 20;
const SPRING: u8 = 21;

const SIDE: f32 = 16.4;
/// How deep the glass lies in the wall.
const DEEP: f32 = 0.6;
/// The foot of the body.
const FOOT: f32 = 14.0;
/// The tread of a wheel, and so how high its axle lies.
const TREAD: f32 = 6.2;
/// The windows beside a door, and the one in it with its frame.
const LIGHT: [f32; 2] = [4.6, 9.6];
const DROP: [f32; 2] = [5.9, 9.9];
const DOOR_WIDE: f32 = 7.0;
/// From the middle of a door to that of the window beside it.
const BESIDE: f32 = 6.6;
/// How round the corners of windows and panels are.
const ROUND: f32 = 1.15;
/// Half the width of the guard's box, and how far it stands out.
const PEEP_X: f32 = 4.3;
const PEEP_OUT: f32 = 3.1;
/// Half the width of the double doors.
const WIDE: f32 = 6.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// Beside a door.
    Light,
    /// In a door.
    Drop,
    /// The guard's.
    Guard,
}

struct Pane {
    look: Look,
    area: Area,
    /// The middle of its compartment.
    room: f32,
}

struct Car {
    mail: bool,
    half: f32,
    /// Half the length of the body.
    body: f32,
    eave: f32,
    top: f32,
    /// The narrow panels under the windows, and from where to where the windows go.
    waist: [f32; 2],
    sill: f32,
    head: f32,
    rooms: Vec<f32>,
    panes: Vec<Pane>,
    doors: Vec<Area>,
    axles: Vec<f32>,
}

impl Car {
    /// `top`: how high the roof is. A higher car has more wall below and above the same windows.
    fn new(mail: bool, length: f32, top: f32) -> Self {
        let half = length * 0.5;
        let body = half - 4.8;
        let more = top - 46.5;
        let low = FOOT + 9.9 + more * 0.45;
        let waist = [low, low + 2.7 + more * 0.12];
        let sill = waist[1] + 0.8;
        let head = sill + LIGHT[1];
        let mid = (sill + head) * 0.5;
        let n = if mail { 1 } else { (body * 2.0 / 25.0).round().max(1.0) as i32 };
        let room = body / n as f32;
        let rooms = row(n, room * 2.0);
        let (mut panes, mut doors) = (Vec::new(), Vec::new());
        if mail {
            for s in [-1.0, 1.0] {
                panes.push(Pane { look: Look::Guard, area: around(s * 8.7, mid, DROP[0], DROP[1]), room: 0.0 });
                let x = s * (body * 0.62).max(22.4);
                doors.push([[x - WIDE, x + WIDE], [FOOT + 0.7, head + 0.7]]);
            }
        } else {
            for &x in &rooms {
                panes.push(Pane { look: Look::Drop, area: around(x, mid, DROP[0], DROP[1]), room: x });
                for s in [-BESIDE, BESIDE] {
                    panes.push(Pane { look: Look::Light, area: around(x + s, mid, LIGHT[0], LIGHT[1]), room: x });
                }
            }
        }
        let far = body * if half > 55.0 { 0.7 } else { 0.62 };
        let axles = if half > 55.0 { vec![-far, 0.0, far] } else { vec![-far, far] };
        Self { mail, half, body, eave: top - 5.0, top, waist, sill, head, rooms, panes, doors, axles }
    }

    /// Where lamps stand on the roof.
    fn lamps(&self) -> Vec<f32> {
        match (self.mail, self.half > 55.0) {
            (true, true) => row(4, self.body / 2.1),
            (true, false) => row(2, self.body / 1.2),
            _ => self.rooms.clone(),
        }
    }

    /// Half of the roof from the eaves up: across and high.
    fn arch(&self, over: f32) -> Vec<(f32, f32)> {
        let (y, e) = (SIDE + over, self.eave);
        let rise = self.top - e - 0.4;
        let mut all = vec![(y, e - 0.1), (y, e + 0.4)];
        all.extend((1..=6).map(|k| {
            // a part of a circle, a little rounder at the eaves
            let t = (1.0 - k as f32 / 6.0).powf(0.8);
            (y * t, e + 0.4 + rise * (1.0 - t.powf(2.25)))
        }));
        all
    }

    /// The panels over the lower half of the van, between what else is there.
    fn narrow(&self) -> Vec<[f32; 2]> {
        let door = self.doors.iter().map(|d| d[0]).fold([0.0; 2], |a, d| if d[0] > 0.0 { d } else { a });
        let mut all = Vec::new();
        for [from, to] in [[12.4, door[0] - 0.7], [door[1] + 0.7, self.body - 0.6]] {
            let n = ((to - from) / 4.3).round().max(1.0);
            let wide = (to - from) / n;
            all.extend((0..n as i32).map(|k| [from + wide * k as f32 + 0.3, from + wide * (k + 1) as f32 - 0.3]));
        }
        let other: Vec<_> = all.iter().rev().map(|p| [-p[1], -p[0]]).collect();
        other.into_iter().chain(all).collect()
    }
}

/// A point on the side `s` of the car, `x` to the right as one sees it from there. What is built with it
/// for both sides looks the same turned half around.
fn seen_from(s: f32) -> impl Fn(f32, f32, f32) -> Vec3 {
    move |x, y, z| vec3(-s * x, s * y, z)
}

/// The same for the end `s`.
fn end_at(s: f32) -> impl Fn(f32, f32, f32) -> Vec3 {
    move |x, y, z| vec3(s * x, s * y, z)
}

pub(crate) fn places(mail: bool, length: f32, top: f32) -> Places {
    let c = Car::new(mail, length, top);
    Places { axles: c.axles, doors: c.doors, wall: SIDE - DEEP }
}

fn shell(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    // what the glass lies on, with rooms from side to side behind the double doors
    let deep = (SIDE - DEEP) * 2.0;
    let core = |m: &mut Mesh, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2]| {
        let from = m.normals.len();
        block(m, vec3((x0 + x1) * 0.5, 0.0, (z0 + z1) * 0.5), vec3(x1 - x0, deep, z1 - z0), mark(LEAF));
        for i in from..m.normals.len() {
            let (p, n) = (m.positions[i], m.normals[i]);
            if n[2] < -0.9 && p[2] < FOOT + 0.1 {
                m.uvs[i] = mark(FLOOR);
            } else if n[1].abs() < 0.5 {
                m.uvs[i] = mark(ROOM);
            }
        }
    };
    let mut from = -c.body;
    for [[x0, x1], [z0, z1]] in &c.doors {
        core(m, [from, x0 - 1.4], [FOOT, c.eave]);
        core(m, [x0 - 1.5, x1 + 1.5], [FOOT, *z0]);
        core(m, [x0 - 1.5, x1 + 1.5], [z1 + 0.4, c.eave]);
        from = x1 + 1.4;
    }
    core(m, [from, c.body], [FOOT, c.eave]);
    let holes: Vec<Area> = c.panes.iter().map(|w| w.area).chain(c.doors.iter().copied()).collect();
    for s in [-1.0, 1.0] {
        wall(m, s, [SIDE, DEEP], [[-c.body, c.body], [FOOT, c.eave + 0.2]], &holes, mark(WALL), mark(RIM));
    }
    let over = both(&c.arch(0.0));
    for s in [-1.0, 1.0] {
        let mut outline = vec![vec3(s * (c.body - 0.1), -SIDE, FOOT), vec3(s * (c.body - 0.1), SIDE, FOOT)];
        outline.extend(over[1..over.len() - 1].iter().map(|&(y, z)| vec3(s * (c.body - 0.1), y, z - 0.4)));
        plate(m, &outline, Vec3::X * s * 0.7, mark(END), mark(END));
    }
    roof(m, c);
    if c.mail {
        van(m, c)
    } else {
        doors(m, c)
    }
    under(m, c);
    ends(m, c);
    mesh
}

/// The corners of the windows beside the doors are round: what fills them.
fn corners(m: &mut Mesh, c: &Car) {
    const STEPS: usize = 2;
    for w in c.panes.iter().filter(|w| w.look == Look::Light) {
        for s in [-1.0, 1.0] {
            for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (x, z) = (w.area[0][i], w.area[1][j]);
                let (dx, dz) = ([ROUND, -ROUND][i], [ROUND, -ROUND][j]);
                let at = |k: usize, deep: f32| {
                    let (sin, cos) = (k as f32 / STEPS as f32 * FRAC_PI_2).sin_cos();
                    vec3(x + dx * (1.0 - sin), s * (SIDE - deep), z + dz * (1.0 - cos))
                };
                let corner = vec3(x, s * SIDE, z);
                for k in 0..STEPS {
                    m.face(&[corner, at(k, 0.0), at(k + 1, 0.0)], Vec3::Y * s, |_| mark(WALL));
                    let (a, b) = (at(k, 0.0), at(k + 1, 0.0));
                    let mid = (a + b) * 0.5;
                    let in_it = vec3(x + dx, s * SIDE, z + dz) - mid;
                    m.face(&[a, b, at(k + 1, DEEP), at(k, DEEP)], in_it.normalize(), |_| mark(RIM));
                }
            }
        }
    }
}

fn roof(m: &mut Mesh, c: &Car) {
    let all = both(&c.arch(0.9));
    let last = all.len() - 1;
    let long = c.body + 1.1;
    let part = |i: usize| {
        if i == last {
            mark(FLOOR)
        } else if i == 0 || i == last - 1 {
            mark(EDGE)
        } else {
            mark(ROOF)
        }
    };
    loft(m, [-long, long], [&all, &all], |i| i > 1 && i < last - 1, part, mark(EDGE));
    for s in [-1.0, 1.0] {
        let at = seen_from(s);
        bar(m, at(-c.body, SIDE + 0.15, c.eave - 0.5), at(c.body, SIDE + 0.15, c.eave - 0.5), Vec3::Z, [0.8, 0.7], mark(EDGE));
    }
    // a tall lamp over each compartment, let down from above and lit from there, and a lid for the air
    let lamps = c.lamps();
    for &x in &lamps {
        let rings = [(0.0, 0.0), (0.0, 2.4), (0.6, 1.8), (3.7, 1.8), (3.8, 2.05), (4.2, 2.05), (4.6, 0.0)];
        turned(m, vec3(x, 0.0, c.top - 0.5), Vec3::Z, &rings, 10, |_| alike(LAMP));
        let hoop = [(-1.3, 4.1), (-0.8, 5.2), (0.8, 5.2), (1.3, 4.1)].map(|(d, z)| vec3(x + d, 0.0, c.top - 0.5 + z));
        rods(m, &hoop, 0.14, alike(IRON));
    }
    for w in lamps.windows(2) {
        let x = (w[0] + w[1]) * 0.5;
        let rings = [(0.0, 0.0), (0.0, 1.4), (0.8, 1.4), (0.9, 2.0), (1.5, 0.0)];
        turned(m, vec3(x, 0.0, c.top - 0.4), Vec3::Z, &rings, 8, |_| alike(LAMP));
    }
}

/// Slats and handles of the doors of the compartments.
fn doors(m: &mut Mesh, c: &Car) {
    for s in [-1.0, 1.0] {
        let at = seen_from(s);
        for &x in &c.rooms {
            slats(m, c, s, x);
            handle(m, s, x + DOOR_WIDE * 0.5, (c.waist[0] + c.waist[1]) * 0.5);
            // the rail to hold on to stands beside the door
            let z = c.waist[0] + 2.6;
            let rail = [
                at(x + 4.05, SIDE - 0.1, z - 3.4),
                at(x + 4.05, SIDE + 1.05, z - 2.9),
                at(x + 4.05, SIDE + 1.05, z + 3.9),
                at(x + 4.05, SIDE - 0.1, z + 4.4),
            ];
            rods(m, &rail, 0.21, alike(BRASS));
        }
    }
}

/// Slats that let air in over a door.
fn slats(m: &mut Mesh, c: &Car, s: f32, x: f32) {
    let at = seen_from(s);
    let (z0, z1) = (c.head + 0.75, (c.head + 3.6).min(c.eave - 1.1));
    let half = DOOR_WIDE * 0.5 - 0.35;
    let outline = [(SIDE - 0.1, z0), (SIDE + 0.75, z0 + 0.1), (SIDE + 0.75, z1 - 0.5), (SIDE - 0.1, z1)];
    plate(m, &outline.map(|(y, z)| at(x - half, y, z)), vec3(-s * half * 2.0, 0.0, 0.0), alike(SLAT), alike(SLAT));
}

/// A handle to turn, seen from `s`: it points away from the door.
fn handle(m: &mut Mesh, s: f32, x: f32, z: f32) {
    let at = seen_from(s);
    drum(m, at(x - 0.75, SIDE - 0.1, z), at(x - 0.75, SIDE + 0.6, z), 0.42, 6, alike(BRASS));
    block(m, at(x - 0.1, SIDE + 0.6, z), vec3(1.9, 0.36, 0.42), alike(BRASS));
}

/// The guard's box, the doors for him and what is at the double doors.
fn van(m: &mut Mesh, c: &Car) {
    let (top, y) = ((c.head + 3.0).min(c.eave - 1.0), SIDE + PEEP_OUT);
    for s in [-1.0, 1.0] {
        let at = seen_from(s);
        let low = c.waist[0];
        let outline = [
            (SIDE - 0.2, low - 6.6),
            (SIDE + 1.2, low - 4.4),
            (SIDE + 2.5, low - 1.8),
            (y, low + 1.0),
            (y, c.head + 1.2),
            (SIDE + 2.0, top),
            (SIDE - 0.2, top + 0.5),
        ];
        plate(m, &outline.map(|(y, z)| at(-PEEP_X, y, z)), vec3(-s * PEEP_X * 2.0, 0.0, 0.0), mark(PEEP), mark(BOX));
        for t in [-1.0, 1.0] {
            // the guard's own door
            slats(m, c, s, t * 8.7);
            let x = if t > 0.0 { 8.7 + DOOR_WIDE * 0.5 } else { -8.7 + DOOR_WIDE * 0.5 };
            handle(m, s, x, (c.waist[0] + c.waist[1]) * 0.5);
            grab(m, at(t * 13.0, SIDE, c.waist[0] + 3.2), Vec3::Z, Vec3::Y * s, [7.6, 1.0], 0.21, alike(BRASS));
        }
        for d in &c.doors {
            for (x, t) in [(d[0][0], -1.0), (d[0][1], 1.0)] {
                for z in [FOOT + 3.0, c.waist[0] - 0.8, c.head - 1.4] {
                    block(m, at(x + t * 0.25, SIDE + 0.15, z), vec3(0.8, 0.5, 1.2), alike(IRON));
                }
            }
            // a sill of iron to push trunks over
            block(m, at((d[0][0] + d[0][1]) * 0.5, SIDE + 0.1, d[1][0] - 0.25), vec3(WIDE * 2.0 + 0.6, 0.7, 0.4), alike(STEP));
        }
    }
}

/// Frame, buffers, boards to step on.
fn under(m: &mut Mesh, c: &Car) {
    let beam = c.body + 0.4;
    let n = (c.body * 2.0 / 13.0).round() as i32;
    for s in [-1.0, 1.0] {
        let at = seen_from(s);
        bar(m, at(-beam, SIDE - 1.6, 12.4), at(beam, SIDE - 1.6, 12.4), Vec3::Z, [1.6, 3.3], mark(SOLE));
        // the board along the whole car, on irons
        bar(m, at(-beam, SIDE + 0.9, 11.0), at(beam, SIDE + 0.9, 11.0), Vec3::Z, [3.8, 0.5], mark(STEP));
        for x in row(n, c.body * 2.0 / n as f32) {
            let iron = [at(x, SIDE - 0.7, 13.0), at(x, SIDE - 0.7, 10.6), at(x, SIDE + 2.3, 10.6)];
            rods(m, &iron, 0.26, alike(IRON));
        }
        block(m, at(beam - 0.4, 0.0, 12.3), vec3(1.7, SIDE * 2.0 - 0.6, 3.5), mark(SOLE));
        // rods that keep the frame from sagging, over two posts
        let (a, b) = (c.axles[0] + 8.0, c.axles[1] - 8.0);
        let q = (b - a) * 0.2;
        let mid = (a + b) * 0.5;
        let line = [at(a, 11.4, 11.0), at(mid - q, 11.4, 6.4), at(mid + q, 11.4, 6.4), at(b, 11.4, 11.0)];
        rods(m, &line, 0.3, mark(IRON));
        for x in [mid - q, mid + q] {
            bar(m, at(x, 11.4, 6.3), at(x, 11.4, 11.6), Vec3::X, [0.9, 0.7], alike(IRON));
        }
        // (none over an axle: the wheels reach up between them)
        for x in row(n - 1, c.body * 2.0 / n as f32).into_iter().filter(|x| c.axles.iter().all(|a| (a - x).abs() > 5.5)) {
            block(m, at(x, SIDE * 0.5 - 0.6, 12.4), vec3(1.4, SIDE - 1.4, 2.4), alike(IRON));
        }
    }
    // the tank for the brake
    let mid = (c.axles[0] + c.axles[1]) * 0.5;
    for x in [mid, -mid] {
        drum(m, vec3(x - 6.0, 0.0, 8.6), vec3(x + 6.0, 0.0, 8.6), 2.4, 10, alike(IRON));
        if mid == 0.0 {
            break;
        }
    }
}

fn ends(m: &mut Mesh, c: &Car) {
    let beam = c.body + 1.2;
    for s in [-1.0, 1.0] {
        let at = end_at(s);
        let long = c.half - beam;
        for t in [-1.0, 1.0] {
            let l = long;
            let rings = [
                (0.0, 0.0),
                (0.0, 1.9),
                (0.5, 1.45),
                (l - 1.5, 1.2),
                (l - 1.4, 0.65),
                (l - 0.5, 0.65),
                (l - 0.45, 2.9),
                (l, 2.7),
                (l, 0.0),
            ];
            turned(m, at(beam, t * 11.0, 12.4), Vec3::X * s, &rings, 8, |i| alike(if i > 4 { HEAD } else { IRON }));
        }
        // the hook, and the coupling with its screw
        bar(m, at(beam - 0.2, 0.0, 12.2), at(c.half - 1.6, 0.0, 12.2), Vec3::Z, [0.8, 1.3], alike(IRON));
        for t in [-0.75, 0.75] {
            rods(m, &[at(beam + 1.0, t, 12.0), at(beam + 1.9, t, 8.8), at(c.half + 0.2, t, 11.6)], 0.24, alike(IRON));
        }
        rods(m, &[at(beam + 1.9, -1.9, 8.8), at(beam + 1.9, 1.7, 8.8), at(beam + 1.9, 2.3, 7.0)], 0.3, alike(IRON));
        // the hose of the brake, bent over
        let hose = [(0.0, 13.4), (0.9, 15.6), (1.9, 16.4), (2.9, 15.8), (3.3, 14.2), (3.2, 9.4)].map(|(x, z)| at(beam - 0.7 + x, -6.8, z));
        rods(m, &hose, 0.36, alike(HEAD));
        // steps up to the lamps, a rail on both sides of them
        for (k, z) in [17.6, 23.4, 29.2, 35.0].into_iter().enumerate() {
            let y = 11.8 - 0.5 * k as f32;
            let tread =
                [at(c.body + 0.5, y - 1.7, z), at(c.body + 0.5, y + 1.7, z), at(c.body + 2.0, y + 1.3, z), at(c.body + 2.0, y - 1.3, z)];
            plate(m, &tread, Vec3::Z * 0.3, alike(STEP), alike(STEP));
            bar(m, at(c.body + 0.5, y, z - 1.5), at(c.body + 1.7, y, z - 0.1), Vec3::Y, [0.5, 0.3], alike(IRON));
        }
        grab(m, at(c.body + 0.5, 14.8, 28.0), Vec3::Z, Vec3::X * s, [11.0, 1.2], 0.22, alike(IRON));
        grab(m, at(c.body + 0.5, -14.4, 26.0), Vec3::Z, Vec3::X * s, [7.0, 1.2], 0.22, alike(IRON));
        // the iron for the tail lamp
        block(m, at(c.body + 1.1, -12.0, 21.4), vec3(1.1, 1.4, 0.3), alike(IRON));
        block(m, at(c.body + 1.5, -12.0, 22.1), vec3(0.3, 0.9, 1.5), alike(IRON));
    }
}

/// What stands around the wheels and does not sway with the body.
fn running(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let y = SIDE - 1.8;
    for s in [-1.0, 1.0] {
        let at = seen_from(s);
        let out = at(0.0, 1.0, 0.0);
        for &x in &c.axles {
            // two horns with braces
            for t in [-1.0, 1.0] {
                let p = |dx: f32, z: f32| at(x + t * dx, y - 0.6, z);
                plate(m, &[p(1.6, 11.0), p(2.8, 11.0), p(2.5, 3.8), p(1.6, 3.8)], out * 0.45, alike(IRON), alike(IRON));
                plate(m, &[p(5.6, 11.0), p(7.4, 11.0), p(2.5, 4.4), p(2.5, 6.0)], out * 0.4, alike(IRON), alike(IRON));
            }
            block(m, at(x, y - 0.3, 3.8), vec3(5.2, 0.6, 0.6), alike(IRON));
            // the box of the axle with its lid
            axle_box(m, &at, [x, y - 0.2, TREAD], alike(SPRING));
            // the leaves of the spring: the bent one on top, and shorter ones towards the axle
            for t in [-1.0, 1.0] {
                bar(m, at(x, y + 0.9, 9.7), at(x + t * 10.4, y + 0.9, 10.9), Vec3::Z, [1.3, 0.4], alike(SPRING));
                bar(m, at(x, y + 0.9, 9.25), at(x + t * 7.6, y + 0.9, 9.85), Vec3::Z, [1.3, 0.4], alike(SPRING));
            }
            block(m, at(x, y + 0.9, 8.85), vec3(8.4, 1.3, 0.4), alike(SPRING));
            block(m, at(x, y + 0.9, 8.6), vec3(1.5, 1.7, 1.9), alike(IRON));
            for t in [-1.0, 1.0] {
                // hung from the beam by bolts through rubber
                drum(m, at(x + t * 10.6, y + 0.9, 8.4), at(x + t * 10.6, y + 0.9, 10.4), 0.95, 6, alike(HEAD));
                rods(m, &[at(x + t * 10.6, y + 0.9, 7.6), at(x + t * 10.6, y + 0.9, 11.8)], 0.26, alike(IRON));
            }
        }
        // the lower board, on the boxes of the axles
        let (a, b) = (c.axles[0], c.axles[c.axles.len() - 1]);
        bar(m, at(a - 9.0, SIDE + 2.0, 4.6), at(b + 9.0, SIDE + 2.0, 4.6), Vec3::Z, [3.0, 0.5], mark(STEP));
        let n = c.axles.len() as i32 * 2;
        for x in row(n, (b - a + 8.0) / (n - 1) as f32) {
            rods(m, &[at(x, SIDE + 0.2, 10.8), at(x, SIDE + 0.4, 4.2), at(x, SIDE + 3.0, 4.2)], 0.24, alike(IRON));
        }
        // blocks of the brake
        for w in c.axles.windows(2) {
            shoe(m, &at, [w[0], TREAD, TREAD], 1.0, alike(IRON));
            shoe(m, &at, [w[1], TREAD, TREAD], -1.0, alike(IRON));
            rods(m, &[at(w[0] + 8.0, 8.4, 6.0), at(w[1] - 8.0, 8.4, 6.0)], 0.3, mark(IRON));
        }
    }
    mesh
}

/// A pair of wheels on their axle in the middle of the car: discs of teak in tyres of steel.
fn pair() -> Mesh {
    const INNER: f32 = 9.3;
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let axis = vec3(0.0, 0.0, TREAD);
    for s in [-1.0, 1.0] {
        let ring = [
            (0.0, 0.0),
            (0.1, TREAD + 0.45),
            (0.55, TREAD + 0.08),
            (2.2, TREAD - 0.12),
            (2.2, TREAD - 0.9),
            (1.8, TREAD - 1.0),
            (1.9, 1.9),
            (2.8, 1.2),
            (2.8, 0.0),
        ];
        turned(m, axis + Vec3::Y * s * INNER, Vec3::Y * s, &ring, 20, |i| alike(if i > 3 { WEB } else { TYRE }));
    }
    drum(m, axis - Vec3::Y * (SIDE - 1.6), axis + Vec3::Y * (SIDE - 1.6), 0.7, 6, alike(IRON));
    mesh
}

/// The double doors as they are when shut.
fn leaves(c: &Car) -> Mesh {
    let mut m = Mesh::default();
    for s in [-1.0, 1.0] {
        let at = seen_from(s);
        for [[x0, x1], [z0, z1]] in &c.doors {
            let (mid, high) = ((z0 + z1) * 0.5, z1 - z0);
            for t in [-1.0, 1.0] {
                block(&mut m, at((x0 + x1) * 0.5 + t * WIDE * 0.5, SIDE - 0.3, mid), vec3(WIDE - 0.1, 0.6, high - 0.1), mark(DOOR));
            }
            let x = (x0 + x1) * 0.5;
            handle(&mut m, s, x + 0.9, (c.waist[0] + c.waist[1]) * 0.5);
            grab(&mut m, at(x - 0.9, SIDE, c.waist[0] + 0.4), Vec3::Z, Vec3::Y * s, [6.0, 0.9], 0.2, alike(BRASS));
        }
    }
    m
}

/// The windows in the double doors, one in each leaf.
fn door_panes(c: &Car) -> Vec<Area> {
    let z = (c.sill + c.head) * 0.5;
    c.doors.iter().flat_map(|d| [-0.5, 0.5].map(|t| around((d[0][0] + d[0][1]) * 0.5 + t * WIDE, z, 3.9, LIGHT[1] - 0.6))).collect()
}

/// The meshes: the car, what stands around its wheels, a pair of these, the doors, the glass of a full car
/// and that of an empty one, whose doors stand open.
pub(crate) fn build(mail: bool, length: f32, top: f32) -> Built {
    let c = Car::new(mail, length, top);
    let (mut shell, mut frame, mut wheels, mut doors) = (shell(&c), running(&c), pair(), leaves(&c));
    corners(&mut shell, &c);
    let fine = |part: u8| match part {
        FLOOR => 0.2,
        ROOM => 0.45,
        IRON | STEP | SPRING | SOLE | HEAD => 0.7,
        ROOF | EDGE => 0.75,
        _ => 1.0,
    };
    lift(&mut wheels, ALOFT);
    let baked = {
        let mut all = vec![&mut shell, &mut frame, &mut wheels];
        if mail {
            all.push(&mut doors);
        }
        let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 11.0, fine: &fine, also: &[], loose: 2 };
        bake(&mut all, &plan, |p| paint(p, &c))
    };
    lift(&mut wheels, -ALOFT);
    let more = glass_pictures().map(|p| Picture::Packed(crate::dds::pack(GLASS[0], GLASS[1], &p)));
    Built { meshes: vec![shell, frame, wheels, doors, glass(&c, true), glass(&c, false)], baked, more: more.into() }
}

const BLACK: Rgb = [42, 41, 42];
const MAHOGANY: Rgb = [150, 86, 44];
/// White lead, as grey as the smoke of some months makes it.
const LEAD: Rgb = [196, 192, 182];
/// Behind the glass.
const BEHIND: Rgb = [16, 18, 20];

fn paint(p: &mut Canvas, c: &Car) {
    let new = Wear { rust: 0.0, ..Wear::default() };
    p.wear = match p.part() {
        WALL | RIM | END | DOOR | SLAT | BOX | PEEP => {
            Wear { grime: 0.5, dust: 0.24, reach: 19.0, soot: 0.2, rain: 0.14, edges: 0.25, shade: 0.9, ..new }
        }
        LEAF | ROOM => Wear { grime: 0.4, dust: 0.1, rain: 0.0, edges: 0.3, ..new },
        ROOF | LAMP | EDGE => Wear { grime: 0.6, dust: 0.0, soot: 0.16, rain: 0.25, edges: 0.3, ..new },
        _ => Wear { grime: 0.6, dust: 0.32, reach: 16.0, soot: 0.0, rain: 0.2, edges: 0.5, rust: 0.22, ..new },
    };
    p.all(&[WALL, RIM, END, DOOR, SLAT, BOX, PEEP], |d, s| {
        // many coats of varnish, rubbed smooth
        d.paint(s);
        d.light(1.12);
        d.mirror *= 1.2;
        d.shine *= 1.1;
    });
    p.all(&[LEAF], |d, s| d.painted(s, MAHOGANY));
    p.all(&[EDGE], |d, s| {
        d.paint(s);
        d.light(0.8);
    });
    p.all(&[FLOOR, IRON], |d, s| d.iron(s));
    p.all(&[SOLE], |d, s| {
        d.painted(s, BLACK);
        d.dull(0.4);
    });
    p.all(&[STEP], |d, s| {
        d.planks(s, Boards { wide: 1.9, upright: false, joint: 0.06 });
        d.mix([54, 50, 46], 0.7);
    });
    p.all(&[BRASS], |d, s| {
        d.brass(s);
        d.light(1.25);
    });
    p.all(&[HEAD], |d, s| if s.at.x.abs() > c.body + 3.0 { d.cast(s) } else { d.rubber(s) });
    p.all(&[SPRING], |d, s| {
        d.iron(s);
        d.light(1.35);
    });
    p.all(&[LAMP], |d, s| {
        d.zinc(s);
        d.light(1.05);
        // a ring of holes for the smoke
        let up = s.at.z - c.top;
        if s.n.z.abs() < 0.5 {
            let a = s.at.y.atan2(s.at.x - lamp_near(c, s.at.x)) * 12.0 / TAU;
            let hole = ramp((a - a.round()).abs().hypot((up - 2.4) * 0.9), 0.3, 0.18);
            d.light(1.0 - 0.75 * hole);
        }
    });
    p.all(&[ROOM], |d, s| {
        if s.n.z > 0.5 {
            d.planks(s, Boards { wide: 1.8, upright: false, joint: 0.1 });
            d.light(0.9);
        } else {
            d.painted(s, [142, 108, 72]);
            d.boards(s, Boards { wide: 1.6, upright: s.n.x.abs() > 0.5, joint: 0.1 });
        }
    });
    wheels(p);
    top(p, c);
    if c.mail {
        van_side(p, c);
    } else {
        side(p, c);
    }
    sashes(p, c);
    end(p, c);
    sole(p, c);
}

fn lamp_near(c: &Car, x: f32) -> f32 {
    c.lamps().into_iter().min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs())).unwrap_or(0.0)
}

fn wheels(p: &mut Canvas) {
    if matches!(p.part(), TYRE | WEB) {
        p.wear = ROLLING;
    }
    p.all(&[TYRE], |d, s| {
        let r = s.at.x.hypot(s.at.z - TREAD - ALOFT);
        wheel_iron(d, s, r);
        if s.n.y.abs() < 0.5 && r > TREAD - 0.4 {
            // the tread is bright
            d.mix([132, 128, 122], 0.65);
            d.shine = 110.0;
            d.mirror = 50.0;
        } else if s.at.y.abs() > 11.0 {
            d.painted(s, [142, 137, 126]);
        } else {
            // from inside: the rim stands out around the teak, held by a ring with its bolts
            let rim = TREAD - 1.0;
            let teak = ramp(r, rim, rim - 0.15) * ramp(r, 1.9, 2.05);
            d.mix([84, 54, 36], 0.75 * teak);
            d.high += 0.4 * ramp(r, rim - 0.15, rim + 0.1) + 0.4 * ramp(r, 2.0, 1.8);
            d.light(1.0 - 0.35 * ramp((r - rim).abs(), 0.24, 0.05));
            let a = s.at.x.atan2(s.at.z - TREAD - ALOFT) * 16.0 / TAU;
            let bolt = ramp((a - a.round()).abs() * r * 0.39, 0.26, 0.14) * ramp((r - 4.6).abs(), 0.26, 0.14);
            d.high += 0.2 * bolt;
            d.light((1.0 - 0.3 * teak * ramp(((a + 0.5) - (a + 0.5).round()).abs(), 0.05, 0.02)) * (1.0 + 0.5 * bolt));
        }
    });
    p.all(&[WEB], |d, s| {
        // sixteen pieces of teak, bolted between two rings
        let r = s.at.x.hypot(s.at.z - TREAD - ALOFT);
        d.painted(s, [104, 62, 38]);
        let a = s.at.x.atan2(s.at.z - TREAD - ALOFT) * 16.0 / TAU;
        let off = (a - a.round()).abs();
        d.light(0.86 + 0.26 * NOISE.pick((a + 40.0) as usize, 5));
        d.light(1.0 - 0.45 * ramp(off, 0.07, 0.02));
        let bolt = ramp(((a + 0.5).fract() - 0.5).abs() * r * 0.39, 0.22, 0.12) * ramp((r - 4.7).abs(), 0.22, 0.12);
        d.light(1.0 + 0.8 * bolt);
        if r < 2.0 {
            d.iron(s);
        }
        // dust from the ballast, and grease around the middle
        d.mix(DUST, 0.3 * ramp(NOISE.rough(s.at.x * 0.4 + 3.0, s.at.z * 0.4), 0.3, 0.7));
        d.mix(GRIME, 0.5 * ramp(r, 3.6, 1.8));
    });
}

/// How far a place is outside an area with round corners; below zero it is inside.
fn off([[a0, a1], [b0, b1]]: Area, r: f32, a: f32, b: f32) -> f32 {
    let (x, y) = ((a0 - a).max(a - a1) + r, (b0 - b).max(b - b1) + r);
    x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - r
}

/// A panel in its moulding, with a line of gold along it.
fn panel(p: &mut Canvas, lay: &Lay, area: Area, r: f32) {
    let texel = p.texel();
    let reach = area.map(|[from, to]| [from - 0.7, to + 0.7]);
    p.over(lay, reach, |d, _, a, b| {
        let o = off(area, r, a, b);
        bead(d, o);
        let below = ramp(b - (area[1][0] + area[1][1]) * 0.5, -0.5, 0.5);
        d.high -= 0.06 * ramp(o, 0.0, -0.3);
        d.light(1.0 - 0.16 * ramp((o + 0.4).abs(), 0.3, 0.0) * below);
        gold(d, ((0.12 - (o + 0.42).abs()) / texel + 0.5).clamp(0.0, 1.0), a, b);
    });
}

/// A round moulding, `o` from its middle.
fn bead(d: &mut Dab, o: f32) {
    let on = (1.0 - (o / 0.27).powi(2)).max(0.0);
    d.high += 0.24 * on.sqrt();
    d.light(1.0 + 0.2 * on - 0.12 * ramp((o.abs() - 0.36).abs(), 0.14, 0.0));
}

/// Some of the gold is worn.
fn gold(d: &mut Dab, much: f32, a: f32, b: f32) {
    if much > 0.0 {
        d.mix_second(much * (0.72 + 0.28 * ramp(NOISE.rough(a * 0.6, b * 0.6), 0.25, 0.5)));
        d.light(1.0 + 0.22 * much);
    }
}

/// Letters of gold around a place, with a dark shade to their lower right.
fn sign(p: &mut Canvas, lay: &Lay, [x, z]: [f32; 2], high: f32, narrow: f32, text: &str) {
    let at = [x - width(text, high, narrow) * 0.5, z - high * 0.5];
    p.write_by(lay, [at[0] + 0.17, at[1] - 0.17], high, narrow, text, |d, much| d.light(1.0 - 0.6 * much));
    p.write_by(lay, at, high, narrow, text, |d, much| {
        d.mix_second(much);
        d.light(1.0 + 0.25 * much);
    });
}

/// The edges of a door: a gap all around.
fn gaps(p: &mut Canvas, lay: &Lay, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2]) {
    for (a, b) in [([x0, z0], [x0, z1]), ([x1, z0], [x1, z1]), ([x0, z0], [x1, z0])] {
        p.joint(lay, a, b, 0.17);
    }
}

/// Hinges on the left edge of a door.
fn hinges(p: &mut Canvas, lay: &Lay, c: &Car, x: f32) {
    for z in [FOOT + 2.4, c.waist[0] - 1.6, c.head + 0.6] {
        let area = around(x, z, 0.62, 1.3);
        p.raise(lay, area, 0.35, 0.12);
        p.over(lay, area.map(|[from, to]| [from - 0.3, to + 0.3]), |d, s, a, b| {
            let on = cover(area, a, b, 0.1);
            if on > 0.5 {
                let high = d.high;
                d.iron(s);
                d.high = high;
                d.light(1.5);
            } else {
                d.light(0.75);
            }
        });
    }
}

/// The side of the coach.
fn side(p: &mut Canvas, c: &Car) {
    let w = p.lay(&[WALL]);
    let [w0, w1] = c.waist;
    let upper = [c.head + 0.85, c.eave - 1.15];
    // the better ones are in the middle, where it is quiet
    let class = |i: usize| match i.min(c.rooms.len() - 1 - i) {
        0 => "3",
        1 if c.rooms.len() > 4 => "2",
        _ => "1",
    };
    // the lower half is one panel from end to end
    panel(p, &w, [[0.55 - c.body, c.body - 0.55], [FOOT + 0.7, w0 - 0.45]], 0.9);
    let last = c.rooms.len() - 1;
    for (i, &x) in c.rooms.iter().enumerate() {
        gaps(p, &w, [x - DOOR_WIDE * 0.5, x + DOOR_WIDE * 0.5], [FOOT + 0.3, c.eave - 0.9]);
        hinges(p, &w, c, x - DOOR_WIDE * 0.5);
        panel(p, &w, [[x - 3.1, x + 3.1], [w0, w1]], ROUND);
        sign(p, &w, [x - 0.5, (w0 + w1) * 0.5], 1.9, 0.9, class(i));
        // from this door to the next, and to the end of the car
        let from = x + DOOR_WIDE * 0.5 + 0.45;
        let to = if i < last { c.rooms[i + 1] - DOOR_WIDE * 0.5 - 0.45 } else { c.body - 0.55 };
        let mut between = vec![[from, to]];
        if i == 0 {
            between.push([0.55 - c.body, x - DOOR_WIDE * 0.5 - 0.45]);
        }
        for [from, to] in between {
            panel(p, &w, [[from, to], [w0, w1]], ROUND);
            panel(p, &w, [[from, to], upper], ROUND);
            let blank = |x: f32, s: f32| x + s * (BESIDE + LIGHT[0] * 0.5 + 0.75);
            let inner = if i < last && from > x {
                [blank(x, 1.0), blank(c.rooms[i + 1], -1.0)]
            } else if from > x {
                [blank(x, 1.0), to]
            } else {
                [from, blank(x, -1.0)]
            };
            if inner[1] - inner[0] > 1.6 {
                panel(p, &w, [inner, [c.sill, c.head]], ROUND);
            }
        }
    }
    for v in &c.panes {
        // each window in its moulding
        let r = if v.look == Look::Light { ROUND } else { 0.3 };
        let area = v.area.map(|[from, to]| [from - 0.32, to + 0.32]);
        frame(p, &w, area, r + 0.32);
        dirt(p, &w, c, v.area);
    }
    // its number
    let x = if c.rooms.len() % 2 == 1 && last > 0 { (c.rooms[0] + c.rooms[1]) * 0.5 } else { 0.0 };
    sign(p, &w, [x, (w0 + w1) * 0.5], 1.5, 0.9, "418");
    p.runs(&w, [[-c.body, c.body], [FOOT, w0]], GRIME, 0.12, 15.0);
    p.runs(&w, [[-c.body, c.body], [c.head, c.eave]], GRIME, 0.16, 45.0);
}

/// The round moulding of a window.
fn frame(p: &mut Canvas, lay: &Lay, area: Area, r: f32) {
    let texel = p.texel();
    p.over(lay, area.map(|[from, to]| [from - 0.7, to + 0.7]), |d, _, a, b| {
        let o = off(area, r, a, b);
        bead(d, o);
        gold(d, ((0.13 - (o + 0.05).abs()) / texel + 0.5).clamp(0.0, 1.0), a, b);
    });
}

/// What the rain washed off a window.
fn dirt(p: &mut Canvas, lay: &Lay, c: &Car, area: Area) {
    for (x, seed) in [(area[0][0], 1.0), (area[0][1], 2.0)] {
        p.runs(lay, [[x - 0.8, x + 0.8], [c.waist[0] - 3.0, area[1][0]]], GRIME, 0.35, x * 0.37 + seed);
    }
}

/// The side of the van and its double doors.
fn van_side(p: &mut Canvas, c: &Car) {
    let w = p.lay(&[WALL]);
    let [w0, w1] = c.waist;
    let upper = c.eave - 1.15;
    panel(p, &w, [[0.55 - c.body, c.body - 0.55], [FOOT + 0.7, w0 - 0.45]], 0.9);
    for [a, b] in c.narrow() {
        panel(p, &w, [[a, b], [c.sill, upper]], ((b - a) * 0.42).min(1.6));
    }
    for d in &c.doors {
        gaps(p, &w, [d[0][0] - 0.1, d[0][1] + 0.1], [FOOT + 0.3, d[1][1] + 0.1]);
    }
    let door = c.doors.iter().map(|d| d[0]).fold([0.0; 2], |a, d| if d[0] > 0.0 { d } else { a });
    for s in [-1.0, 1.0] {
        let span = |a: f32, b: f32| if s > 0.0 { [a, b] } else { [-b, -a] };
        panel(p, &w, [span(12.7, door[0] - 0.8), c.waist], ROUND.min((door[0] - 13.5) * 0.45));
        panel(p, &w, [span(door[1] + 0.8, c.body - 0.55), c.waist], ROUND);
        gaps(p, &w, [s * 8.7 - DOOR_WIDE * 0.5, s * 8.7 + DOOR_WIDE * 0.5], [FOOT + 0.3, c.eave - 0.9]);
        hinges(p, &w, c, s * 8.7 - DOOR_WIDE * 0.5);
        panel(p, &w, [[s * 8.7 - 3.1, s * 8.7 + 3.1], c.waist], ROUND);
        sign(p, &w, [s * (door[1] + c.body) * 0.5, (w0 + w1) * 0.5], 1.5, 0.9, "84");
    }
    for v in &c.panes {
        frame(p, &w, v.area.map(|[from, to]| [from - 0.32, to + 0.32]), 0.62);
        dirt(p, &w, c, v.area);
    }
    p.runs(&w, [[-c.body, c.body], [FOOT, w0]], GRIME, 0.16, 15.0);
    let l = p.lay(&[DOOR]);
    for d in &c.doors {
        let mid = (d[0][0] + d[0][1]) * 0.5;
        for t in [-0.5, 0.5] {
            let x = mid + t * WIDE;
            let half = WIDE * 0.5 - 0.55;
            panel(p, &l, [[x - half, x + half], [d[1][0] + 0.5, w0 - 0.45]], 0.9);
            panel(p, &l, [[x - half, x + half], c.waist], ROUND);
        }
        for a in door_panes(c) {
            frame(p, &l, a.map(|[from, to]| [from - 0.3, to + 0.3]), 0.6);
            p.over(&l, a, |d, _, x, z| d.mix(BEHIND, cover(a, x, z, 0.1)));
        }
        p.joint(&l, [mid, d[1][0]], [mid, d[1][1]], 0.2);
    }
    // the guard's box
    let b = p.lay(&[BOX]);
    panel(p, &b, [[0.6 - PEEP_X, PEEP_X - 0.6], [w1 + 0.4, c.head + 0.7]], ROUND);
    panel(p, &b, [[0.6 - PEEP_X, PEEP_X - 0.6], [w0 - 0.4, w1 - 0.3]], ROUND);
    let e = p.lay_by(&[PEEP], |s| [s.at.y.abs(), s.at.z]);
    let a = peep(c);
    p.over(&e, a.map(|[from, to]| [from - 0.4, to + 0.4]), |d, s, x, z| {
        let o = off(a, 0.4, x, z);
        if o < 0.35 {
            d.painted(s, MAHOGANY);
        }
        d.mix(BEHIND, ramp(o, 0.05, -0.05));
    });
}

/// The window of the guard's box, across and up.
fn peep(c: &Car) -> Area {
    [[SIDE + 0.6, SIDE + PEEP_OUT - 0.5], [c.waist[1] + 0.6, c.head]]
}

/// Frames in the openings.
fn sashes(p: &mut Canvas, c: &Car) {
    let l = p.lay(&[LEAF]);
    for v in &c.panes {
        let pane = pane_of(v);
        p.over(&l, v.area.map(|[from, to]| [from - 0.2, to + 0.2]), |d, _, a, b| {
            let on = cover(pane, a, b, 0.1);
            d.light(0.9 + 0.2 * NOISE.at(a * 0.7, b * 7.0));
            d.high -= 0.25 * on;
            d.mix(BEHIND, on);
        });
    }
    let r = p.lay(&[SLAT]);
    let (z0, z1) = (c.head + 0.75, (c.head + 3.6).min(c.eave - 1.1));
    p.over(&r, [[-c.body, c.body], [z0, z1]], |d, s, _, b| {
        if s.n.y.abs() > 0.5 {
            // each slat leans out over the next one
            let k = (b - z0) / (z1 - z0) * 4.0;
            let t = k - k.floor();
            d.light(1.28 - 0.75 * ramp(t, 0.3, 0.0) - 0.2 * t);
            d.high += 0.3 * (1.0 - t);
        }
    });
}

fn pane_of(v: &Pane) -> Area {
    let wood = if v.look == Look::Light { 0.0 } else { 0.72 };
    v.area.map(|[from, to]| [from + wood, to - wood])
}

fn top(p: &mut Canvas, c: &Car) {
    let r = p.lay_by(&[ROOF], |s| [s.at.x, s.at.y]);
    p.all(&[ROOF], |d, s| {
        d.painted(s, LEAD);
        d.dull(0.55);
        d.high += 0.03 * NOISE.at(s.at.x * 5.0, s.at.y * 5.0);
    });
    let lamps = c.lamps();
    p.over(&r, [[-c.half, c.half], [-20.0, 20.0]], |d, _, a, b| {
        // sheets of canvas from side to side
        let step = c.body / (c.body / 13.0).round();
        let k = (a / step).round();
        let seam = (a - k * step).abs();
        d.light(0.95 + 0.08 * NOISE.pick((k + 90.0) as usize, 9));
        d.high += 0.1 * ramp(seam, 0.5, 0.3);
        d.light(1.0 - 0.12 * ramp((seam - 0.5).abs(), 0.25, 0.0));
        // smoke from the engine lies on its middle and trails off
        let smoke = ramp(b.abs() + 3.0 * NOISE.rough(a * 0.05, b * 0.3), 17.0, 2.0);
        d.mix([104, 100, 94], 0.42 * smoke * (0.7 + 0.3 * NOISE.rough(a * 0.12 + 7.0, b * 0.9)));
        d.mix(DUST, 0.1 * ramp(b.abs(), 12.0, 17.0));
        // and that of the lamps around these
        for x in &lamps {
            let far = (a - x).hypot(b);
            d.mix(SOOT, 0.14 * ramp(far + 2.0 * NOISE.at(a * 1.3, b * 1.3), 6.0, 2.0));
        }
        // a strip bent over the doors leads the rain away
        for x in &c.rooms {
            let line = 12.4 + (a - x).powi(2) * 0.055;
            if (a - x).abs() < 7.6 && !c.mail {
                let on = ramp((b.abs() - line).abs(), 0.3, 0.12);
                d.high += 0.4 * on;
                d.light(1.0 + 0.1 * on - 0.25 * ramp((b.abs() - line - 0.5).abs(), 0.3, 0.0));
            }
        }
    });
}

fn end(p: &mut Canvas, c: &Car) {
    let e = p.lay(&[END]);
    // boards upright under mouldings
    let strips = [-15.4, -9.6, -3.2, 3.2, 9.6, 15.4];
    let arch = both(&c.arch(0.0));
    let line = |y: f32| {
        let w = arch.windows(2).find(|w| y <= w[0].0 && y >= w[1].0);
        w.map_or(c.eave, |w| w[0].1 + (w[1].1 - w[0].1) * (w[0].0 - y) / (w[0].0 - w[1].0).max(0.01))
    };
    p.over(&e, [[-SIDE, SIDE], [FOOT, c.top]], |d, s, a, b| {
        if s.n.x.abs() < 0.9 {
            return;
        }
        let (off, k) = strips.iter().enumerate().map(|(k, y)| ((a - y).abs(), k)).fold((99.0f32, 0), |m, v| if v.0 < m.0 { v } else { m });
        let roof = line(a.clamp(-SIDE, SIDE)) - 1.2 - b;
        let off = off.min(roof.abs()).min((b - FOOT - 1.0).abs());
        d.light(0.97 + 0.05 * NOISE.pick(k, 40));
        let bead = (1.0 - (off / 0.42).powi(2)).max(0.0);
        d.high += 0.26 * bead.sqrt();
        d.light(1.0 + 0.14 * bead - 0.16 * ramp((off - 0.6).abs(), 0.3, 0.0));
    });
    p.runs(&e, [[-SIDE, SIDE], [FOOT + 2.0, c.eave + 2.0]], GRIME, 0.4, 21.0);
}

/// Bolts and plates along the frame.
fn sole(p: &mut Canvas, c: &Car) {
    let l = p.lay(&[SOLE]);
    let n = (c.body * 2.0 / 13.0).round() as i32;
    for x in row(n, c.body * 2.0 / n as f32) {
        for by in [-3.2, 0.0, 3.2] {
            p.rivets(&l, [x + by, 12.0], [x + by, 13.2], 1.2, 0.28);
        }
    }
    p.write(&l, [-c.body + 5.2, 12.2], 0.9, 1.0, "9 12", [150, 146, 136]);
}

const GLASS: [usize; 2] = [1024, 256];
/// Width and height of a place on it. The upper row has the windows beside doors: first those with the
/// door to the right, then the others. The lower one has those in doors, the guard's and his box's.
const SLOT: [f32; 2] = [73.0, 128.0];
const SLOTS: usize = 14;

fn glass(c: &Car, full: bool) -> Mesh {
    let mut m = Mesh::default();
    let on = |k: usize, a: f32, b: f32| {
        let [w, h] = SLOT;
        let (i, j) = ((k % SLOTS) as f32, (k / SLOTS) as f32);
        [(i * w + 2.0 + a * (w - 4.0)) / GLASS[0] as f32, (j * h + 2.0 + (1.0 - b) * (h - 4.0)) / GLASS[1] as f32]
    };
    let out = SIDE - DEEP + 0.12;
    let mut side = |[[x0, x1], [z0, z1]]: Area, y: f32, k: [usize; 2]| {
        for (s, k) in [-1.0, 1.0].into_iter().zip(k) {
            let points = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)].map(|(x, z)| vec3(x, s * y, z));
            m.face(&points, Vec3::Y * s, |p| {
                let a = (p.x - x0) / (x1 - x0);
                on(k, if s < 0.0 { a } else { 1.0 - a }, (p.z - z0) / (z1 - z0))
            });
        }
    };
    let mut lights = [0usize, 3];
    for (i, v) in c.panes.iter().enumerate() {
        let k = [-1.0f32, 1.0].map(|s| {
            let which = usize::from(s > 0.0);
            match v.look {
                Look::Light => {
                    // seen from this side the door is to the right of the window, or to its left
                    let door_right = (v.room - v.area[0][0]) * -s > 0.0;
                    let k = lights[usize::from(door_right)];
                    lights[usize::from(door_right)] += 1;
                    k * 3 % 7 + if door_right { 0 } else { 7 }
                }
                Look::Drop => SLOTS + (i / 3 * 3 + which * 4) % 8,
                Look::Guard => SLOTS + 8 + (i + which) % 2,
            }
        });
        side(pane_of(v), out, k);
    }
    if full && c.mail {
        for (i, a) in door_panes(c).into_iter().enumerate() {
            side(a, SIDE + 0.06, [SLOTS + 10 + i % 3, SLOTS + 10 + (i + 1) % 3]);
        }
    }
    if c.mail {
        let [[y0, y1], [z0, z1]] = peep(c);
        for s in [-1.0, 1.0] {
            for t in [-1.0, 1.0] {
                let points = [(y0, z0), (y1, z0), (y1, z1), (y0, z1)].map(|(y, z)| vec3(t * (PEEP_X + 0.06), s * y, z));
                m.face(&points, Vec3::X * t, |p| on(SLOTS + 13, (p.y.abs() - y0) / (y1 - y0), (p.z - z0) / (z1 - z0)));
            }
        }
    }
    m
}

/// The glass of an empty car and that of a full one with its lamps on, RGBA8.
fn glass_pictures() -> [Vec<u8>; 2] {
    [false, true].map(|full| {
        let texel = |i: usize| {
            let (x, y) = ((i % GLASS[0]) as f32 + 0.5, (i / GLASS[0]) as f32 + 0.5);
            let [w, h] = SLOT;
            let (col, line) = (((x / w) as usize).min(SLOTS - 1), (y / h) as usize);
            let inner = |v: f32, long: f32| ((v - 2.0) / (long - 4.0)).clamp(0.0, 1.0);
            let c = view(line * SLOTS + col, inner(x - col as f32 * w, w), inner(y - line as f32 * h, h), full);
            c.map(|v| v.clamp(0.0, 255.0) as u8).into_iter().chain([255]).collect::<Vec<_>>()
        };
        (0..GLASS[0] * GLASS[1]).flat_map(texel).collect()
    })
}

/// What one sees in a window at `a` to the right and `b` down.
fn view(k: usize, a: f32, b: f32, full: bool) -> Light {
    const SOFT: f32 = 0.09;
    let (line, i) = (k / SLOTS, k % SLOTS);
    // in units from the lower left corner
    let wide = match (line, i) {
        (0, _) => LIGHT[0],
        (_, 13) => PEEP_OUT - 1.1,
        (_, 10..13) => 3.9,
        _ => DROP[0] - 1.44,
    };
    let (x, z) = (a * wide, (1.0 - b) * 9.4);
    let shape = |cx: f32, cz: f32, w: f32, h: f32, r: f32| {
        let (dx, dz) = ((x - cx).abs() - w + r, (z - cz).abs() - h + r);
        ramp(dx.max(0.0).hypot(dz.max(0.0)) + dx.max(dz).min(0.0) - r, SOFT, -SOFT)
    };
    let post = line == 1 && i >= 8;
    // the lamp hangs over the middle of the compartment
    let door_right = line == 0 && i < 7;
    let lamp = if line == 1 {
        wide * 0.5
    } else if door_right {
        wide + 1.5
    } else {
        -1.5
    };
    let glow = (1.0 - ((x - lamp) * 0.8).hypot(z - 10.5) / 13.0).clamp(0.0, 1.0);
    let dark: Light = if full { [74.0, 40.0, 22.0] } else { [18.0, 16.0, 15.0] };
    let mut c = if full {
        mix([222.0, 154.0, 76.0], [255.0, 236.0, 176.0], glow * 1.4 - 0.15)
    } else {
        [36.0, 36.0, 33.0].map(|v| v * (0.7 + 0.06 * z))
    };
    if post {
        // shelves with letters, sacks
        let (p, q) = (x * 1.25 + 0.3, z * 0.72);
        let shelf = ramp((p.fract() - 0.5).abs(), 0.4, 0.47).max(ramp((q.fract() - 0.5).abs(), 0.38, 0.46));
        let has = NOISE.pick(p.floor() as usize * 5 + q.floor() as usize * 17 + i * 40, 21);
        if z > 3.0 {
            c = mix(c, dark, 0.35);
            let paper = ramp(q.fract(), 0.42 + 0.4 * has, 0.36 + 0.4 * has) * f32::from(u8::from(has > 0.3));
            c = mix(c, if full { [250.0, 226.0, 176.0] } else { [74.0, 72.0, 64.0] }, paper * 0.8);
            c = mix(c, dark, shelf * 0.75);
        }
        if full {
            for (cx, r) in [(0.7, 1.0), (3.1, 1.2)] {
                c = mix(c, [176.0, 138.0, 86.0], shape(cx, 1.0, r, 1.7, 0.8));
                c = mix(c, [112.0, 82.0, 48.0], shape(cx, 2.5, r * 0.3, 0.2, 0.1));
            }
            if i == 9 {
                c = rider(c, [x - 1.7, 5.4 - z], Who::Cap, UNIFORM, Pose::Sorts);
            }
        }
    } else if line == 1 {
        // the door of the other side with its window, seats to both sides
        let day = shape(wide * 0.5, 5.4, 1.4, 3.2, 0.2);
        c = mix(c, if full { [164.0, 108.0, 60.0] } else { [50.0, 36.0, 26.0] }, shape(wide * 0.5, 5.0, 1.9, 4.2, 0.2) * 0.85);
        // the sky over a line of trees
        let trees = 4.0 + 1.6 * NOISE.rough(x * 0.9 + i as f32 * 7.0, 3.0);
        let out = mix([150.0, 134.0, 88.0], [250.0, 234.0, 192.0], ramp(z, trees - 0.7, trees + 0.7));
        c = mix(c, if full { out } else { [out[0] * 0.5, out[1] * 0.56, out[2] * 0.64] }, day * 0.8);
        for (cx, s) in [(0.0, 1.0), (wide, -1.0)] {
            c = mix(c, if full { [128.0, 62.0, 44.0] } else { [46.0, 30.0, 26.0] }, shape(cx + s * 0.1, 1.9, 0.75, 2.6, 0.5));
        }
        if full {
            // someone at the window, or the knees and hats of those who sit
            match i {
                1 => c = sitter(c, x - 1.6, z - 4.4, 1.0, Who::Tall, 5),
                3 => c = sitter(c, 3.0 - x, z - 4.0, 0.95, Who::Bonnet, 1),
                6 => c = sitter(c, x - 2.0, z - 3.2, 0.8, Who::Cap, 3),
                _ => {}
            }
        } else if matches!(i, 2 | 5 | 7) {
            // a blind, half down
            let foot = [4.4, 5.8, 3.2][i / 3];
            c = mix(c, [96.0, 88.0, 68.0], ramp(z, foot - 0.08, foot + 0.08) * 0.85);
            c = mix(c, dark, ramp((z - foot).abs(), 0.2, 0.1));
        }
    } else {
        // the back of a seat against the partition, a rack for bags, a picture
        let t = if door_right { x } else { wide - x };
        let back = |v: f32, w: f32| ramp(t, v + w + SOFT, v + w - SOFT);
        c = mix(c, if full { [178.0, 112.0, 54.0] } else { [40.0, 33.0, 26.0] }, back(0.0, 0.5) * 0.9);
        c = mix(c, if full { [136.0, 64.0, 44.0] } else { [52.0, 30.0, 27.0] }, back(0.0, 1.25) * ramp(z, 5.2, 4.9));
        c = mix(c, dark, ramp((z - 7.6).abs(), 0.14, 0.06) * back(0.0, 2.0) * 0.7);
        if NOISE.pick(i, 31) > 0.45 {
            c = mix(c, dark, ramp((t - 0.95).abs(), 0.75, 0.65) * ramp((z - 8.15).abs(), 0.45, 0.36) * 0.8);
        }
        let kind = i % 7;
        if full {
            // who sits there looks to the door
            let who: Option<(f32, f32, f32, Who, usize)> = [
                Some((1.9, 4.3, 1.0, Who::Tall, 5)),
                Some((1.9, 4.1, 0.96, Who::Bonnet, 1)),
                None,
                Some((1.8, 4.5, 1.02, Who::Bare, 0)),
                Some((1.9, 3.1, 0.8, Who::Cap, 3)),
                Some((2.0, 4.0, 0.95, Who::Bun, 4)),
                Some((1.8, 4.4, 1.0, Who::Bowler, 2)),
            ][kind];
            if let Some((at, up, size, hat, coat)) = who {
                c = sitter(c, t - at, z - up, size, hat, coat);
            }
        } else if matches!(kind, 1 | 4) {
            // a curtain tied to the side
            let fold = 0.75 + 0.25 * (t * 11.0).sin();
            c = mix(c, [112.0 * fold, 40.0 * fold, 34.0 * fold], ramp(t, 1.2 + 0.05 * z, 1.05 + 0.05 * z) * 0.85);
        }
    }
    // the shade of the frame, and the sky in old, uneven glass
    let edge = x.min(wide - x).min(z).min(9.4 - z);
    c = c.map(|v| v * (0.62 + 0.38 * ramp(edge, 0.0, 0.5)));
    let across = x * 0.16 - z * 0.07 + 0.03 * (z * 1.1 + k as f32).sin();
    let sheen = ramp((across - 0.05).abs(), 0.2, 0.05) * 0.5 + ramp((across + 0.38).abs(), 0.08, 0.02) * 0.4;
    mix(c, [176.0, 190.0, 200.0], sheen * if full { 0.08 } else { 0.24 })
}

/// Someone who sits and looks to the right: `x` and `z` from the middle of the head.
fn sitter(c: Light, x: f32, z: f32, size: f32, who: Who, coat: usize) -> Light {
    rider(c, [x / size, -z / size], who, coat, Pose::Sits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    const SIZES: [(f32, f32); 4] = [(82.3, 46.5), (83.7, 50.9), (139.5, 46.5), (139.5, 50.9)];

    #[test]
    fn they_are_closed_and_keep_to_their_size() {
        for mail in [false, true] {
            for (length, top) in SIZES {
                let c = Car::new(mail, length, top);
                for m in [shell(&c), running(&c), pair(), leaves(&c)] {
                    assert_eq!(closed(&m), Ok(()), "{mail} {length} {top}");
                }
                let m = shell(&c);
                let most = |k: usize| m.positions.iter().map(|p| p[k].abs()).fold(0.0, f32::max);
                assert!(
                    (most(0) - length * 0.5).abs() < 0.6 && most(1) < 19.9 && most(2) < top + 6.0,
                    "{} {} {}",
                    most(0),
                    most(1),
                    most(2)
                );
                let wheel = pair().positions.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
                assert!((-0.6..0.0).contains(&wheel));
            }
        }
    }

    #[test]
    fn windows_are_as_big_at_each_height_and_nothing_lies_over_them() {
        for mail in [false, true] {
            for (length, top) in SIZES {
                let c = Car::new(mail, length, top);
                assert!(c.sill > c.waist[1] && c.head < c.eave - 2.0, "{length} {top}");
                let mut all: Vec<[f32; 2]> = c.panes.iter().map(|v| v.area[0]).chain(c.doors.iter().map(|d| d[0])).collect();
                all.sort_by(|a, b| a[0].total_cmp(&b[0]));
                assert!(all.windows(2).all(|w| w[0][1] + 0.6 < w[1][0]), "{all:?}");
                assert!(all[0][0] > 1.0 - c.body && all[all.len() - 1][1] < c.body - 1.0);
                for v in &c.panes {
                    assert!((v.area[1][1] - v.area[1][0] - 9.7).abs() < 0.3);
                }
            }
        }
    }

    #[test]
    fn what_is_drawn_of_them_stays_small() {
        for (mail, length, most) in
            [(false, 83.7, [3100, 4700]), (true, 83.7, [2800, 4600]), (false, 139.5, [4700, 6800]), (true, 139.5, [3500, 5900])]
        {
            let b = build(mail, length, 48.0);
            let count = |k: &[usize]| k.iter().map(|&k| b.meshes[k].triangles.len()).sum::<usize>();
            // the car with its glass, and all with the wheels, what is around them and the doors
            let found = [count(&[0, 4]), count(&[0, 1, 2, 3, 4])];
            assert!(found[0] < most[0] && found[1] < most[1], "{mail} {length}: {found:?} triangles");
        }
    }
}
