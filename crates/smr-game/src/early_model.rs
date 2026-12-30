//! Coaches and mail cars of the first railroads, 1828 to 1860:
//! the American coach of 1836 with its long rows of windows between rails of wood,
//! the American car for mail and baggage of 1855 with boards upright and open platforms,
//! the European coach of the 1840s whose panels are still those of a road coach, and the mail car like it,
//! the European coach with a door to each compartment, from 1845 on, and the mail van that goes with it.
//! They have wheels of their own. X runs along the car, Y to its left, Z up from the rails; 12.5 units
//! are a metre.
use crate::bake::shapes::{Mark, bar, block, both, drum, grab, loft, plate, rods, turned, wall, wheel};
use crate::bake::stuff::{Boards, DUST, GRIME, NOISE, RUST, ramp};
use crate::bake::{Area, Built, Canvas, Dab, Plan, Share, Spot, Wear, alike, around, bake, cover, mark};
use crate::riders::{Light, Pose, UNIFORM, Who, mix, rider_in, seat};
use crate::steel::Picture;
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// American, 1836.
    Coach,
    /// American, 1855.
    Baggage,
    /// European, 1840s.
    Curved,
    CurvedMail,
    /// European, 1845 to 1860.
    Plain,
    PlainMail,
}

/// The wheels of the game's first cars turn around this height.
pub const AXLE: f32 = 4.6;

pub(crate) const WALL: u8 = 1;
/// What is seen in the openings of the wall.
const LEAF: u8 = 2;
const RIM: u8 = 3;
const END: u8 = 4;
const ROOF: u8 = 5;
const EDGE: u8 = 6;
pub(crate) const FLOOR: u8 = 7;
/// The beams of the frame.
pub(crate) const SOLE: u8 = 8;
pub(crate) const IRON: u8 = 9;
/// Boards to step on.
pub(crate) const STEP: u8 = 10;
const BRASS: u8 = 11;
const LAMP: u8 = 12;
const HEAD: u8 = 13;
const TRUNK: u8 = 14;
pub(crate) const TYRE: u8 = 15;
pub(crate) const WEB: u8 = 16;
/// The light beams of the American bogies.
pub(crate) const BEAM: u8 = 17;
const DOOR: u8 = 18;
const SLAT: u8 = 19;
const SPRING: u8 = 20;
pub(crate) const COIL: u8 = 21;

/// How far the game slides the door of its first mail car.
const SLIDE: f32 = 24.2;
/// How deep the glass and the doors lie in the wall.
const DEEP: f32 = 0.8;

/// What a car runs on: one pair of wheels, where such pairs are, and what stands still around them.
pub(crate) struct Gear {
    pub wheels: Mesh,
    pub at: Vec<f32>,
    pub frame: Mesh,
}

/// Where the axles and the doors of a car are, and how far out the wall behind the doors lies.
pub(crate) struct Places {
    pub axles: Vec<f32>,
    pub doors: Vec<Area>,
    pub wall: f32,
}

pub(crate) fn places(kind: Kind, length: f32, top: f32) -> Places {
    let c = Car::new(kind, length, top);
    Places { wall: c.side - DEEP + 0.14, axles: c.axles, doors: c.doors }
}

/// The measures of a car.
struct Car {
    kind: Kind,
    half: f32,
    /// Half the length of the body, and of its width.
    body: f32,
    side: f32,
    /// Its foot, the eaves and the highest line of the roof.
    foot: f32,
    eave: f32,
    top: f32,
    /// The line under the windows.
    belt: f32,
    windows: Vec<Pane>,
    doors: Vec<Area>,
    /// The middles of the compartments, and half of one.
    rooms: Vec<f32>,
    room: f32,
    axles: Vec<f32>,
}

/// A window: its opening, how wide its sash is, and what is seen in it.
#[derive(Clone, Copy)]
struct Pane {
    area: Area,
    sash: f32,
    look: usize,
    /// The corner cut round: 1 to the right, -1 to the left.
    round: f32,
}

/// `n` places, `apart` from each other, around the middle.
pub(crate) fn row(n: i32, apart: f32) -> Vec<f32> {
    (0..n).map(|i| (i as f32 - (n - 1) as f32 * 0.5) * apart).collect()
}

impl Car {
    fn new(kind: Kind, length: f32, top: f32) -> Self {
        let half = length * 0.5;
        // a higher car has more wall over and under its windows, and the same windows
        let more = top - 40.9;
        let bogies = |pin: f32, by: f32| vec![-pin - by, -pin + by, pin - by, pin + by];
        let pane = |x: f32, z: f32, w: f32, h: f32, look: usize| Pane { area: around(x, z, w, h), sash: 0.75, look, round: 0.0 };
        let mut c = match kind {
            Kind::Coach => {
                let body = half - 4.6;
                let sill = 24.8 + more * 0.3;
                let n = ((body * 2.0 - 6.0) / 9.0) as i32;
                let windows =
                    row(n, 9.0).into_iter().enumerate().map(|(i, x)| pane(x, sill + 3.8, 6.4, 7.6, [0, 5, 1, 3, 5, 2, 4][i % 7])).collect();
                Self {
                    body,
                    side: 16.2,
                    foot: 12.6,
                    eave: top - 3.9,
                    belt: sill,
                    windows,
                    axles: bogies(half - 16.6, 6.6),
                    ..Self::none(kind, half, top)
                }
            }
            Kind::Baggage => {
                let body = half - 10.6;
                let sill = 25.6 + more * 0.3;
                let door = around(0.0, (13.4 + 33.8 + more * 0.4) * 0.5, 13.0, 20.4 + more * 0.4);
                let mut windows: Vec<Pane> = Vec::new();
                let mut x = 12.6;
                while x < body - 4.0 && windows.len() < 6 {
                    // one man at work, the shelves in the other windows
                    let first = windows.is_empty();
                    windows.extend([-x, x].map(|x| pane(x, sill + 4.0, 5.0, 8.0, if first && x > 0.0 { 6 } else { 7 })));
                    x += 7.6;
                }
                let doors = vec![door];
                Self {
                    body,
                    side: 16.4,
                    foot: 12.6,
                    eave: top - 3.5,
                    belt: sill,
                    windows,
                    doors,
                    axles: bogies(half - 17.4, 6.6),
                    ..Self::none(kind, half, top)
                }
            }
            Kind::Curved | Kind::CurvedMail => {
                let body = half - 4.8;
                let n = ((body * 2.0 / 25.0).round() as i32).max(3) | 1;
                let room = body / n as f32;
                let rooms = row(n, room * 2.0);
                let belt = 22.8 + more * 0.35;
                let z = belt + 7.3;
                let (mut windows, mut doors) = (Vec::new(), Vec::new());
                for (i, &x) in rooms.iter().enumerate() {
                    let middle = i as i32 == n / 2;
                    if kind == Kind::CurvedMail {
                        if middle {
                            doors.push([[x - 5.4, x + 5.4], [13.6, z + 4.6]]);
                        } else {
                            windows.push(pane(x, z, 6.6, 8.6, 6 + i / 2 % 2));
                        }
                        continue;
                    }
                    windows.push(pane(x, z, 7.0, 8.8, [0, 1, 4, 3, 2][i % 5]));
                    // the better rooms have small windows beside the door
                    if i > 0 && i as i32 + 1 < n {
                        for s in [-1.0, 1.0] {
                            windows.push(Pane { round: s, ..pane(x + s * 6.9, z, 4.6, 8.8, if s > 0.0 { 5 } else { [2, 4, 0][i % 3] }) });
                        }
                    }
                }
                let axles = if n > 3 { vec![-half + 17.0, 0.0, half - 17.0] } else { vec![-20.5, 20.5] };
                Self {
                    body,
                    side: 14.8,
                    foot: 13.0,
                    eave: top - 2.9,
                    belt,
                    windows,
                    doors,
                    rooms,
                    room,
                    axles,
                    ..Self::none(kind, half, top)
                }
            }
            Kind::Plain | Kind::PlainMail => {
                let body = half - 4.8;
                let belt = 23.6 + more * 0.35;
                let axles = if half > 55.0 { vec![-half + 19.0, 0.0, half - 19.0] } else { vec![-22.0, 22.0] };
                let mail = kind == Kind::PlainMail;
                let n = if mail { if half > 55.0 { 7 } else { 5 } } else { (body * 2.0 / 18.6).round() as i32 };
                let room = body / n as f32;
                let rooms = row(n, room * 2.0);
                let (mut windows, mut doors) = (Vec::new(), Vec::new());
                for (i, &x) in rooms.iter().enumerate() {
                    if mail {
                        if i as i32 == 1 || i as i32 == n - 2 {
                            doors.push([[x - 5.2, x + 5.2], [13.6, belt + 11.4]]);
                        } else {
                            windows.push(pane(x, belt + 7.9, 5.2, 5.4, 6 + i / 2 % 2));
                        }
                        continue;
                    }
                    windows.push(pane(x, belt + 5.6, 5.4, 8.8, [1, 5, 2, 0, 5, 3, 4][i % 7]));
                    for s in [-1.0, 1.0] {
                        windows.push(Pane {
                            sash: 0.35,
                            ..pane(x + s * 6.1, belt + 5.6, 4.0, 8.8, if (i % 2 == 0) == (s > 0.0) { 5 } else { [4, 2, 0][i % 3] })
                        });
                    }
                }
                Self {
                    body,
                    side: 15.5,
                    foot: 13.0,
                    eave: top - 4.1,
                    belt,
                    windows,
                    doors,
                    rooms,
                    room,
                    axles,
                    ..Self::none(kind, half, top)
                }
            }
        };
        c.axles.sort_by(f32::total_cmp);
        c
    }

    fn none(kind: Kind, half: f32, top: f32) -> Self {
        Self {
            kind,
            half,
            top,
            body: 0.0,
            side: 0.0,
            foot: 0.0,
            eave: 0.0,
            belt: 0.0,
            windows: Vec::new(),
            doors: Vec::new(),
            rooms: Vec::new(),
            room: 0.0,
            axles: Vec::new(),
        }
    }

    fn american(&self) -> bool {
        matches!(self.kind, Kind::Coach | Kind::Baggage)
    }

    fn curved(&self) -> bool {
        matches!(self.kind, Kind::Curved | Kind::CurvedMail)
    }

    /// Half of the roof from the eaves up: across and high.
    fn arch(&self, over: f32) -> Vec<(f32, f32)> {
        let (y, e) = (self.side + over, self.eave);
        let rise = self.top - e - 0.5;
        let n = 5;
        let mut all = vec![(y, e - 0.1), (y, e + 0.5)];
        // nearly a part of a circle, rounder at the eaves for the later ones
        let bent = if self.american() || self.curved() { 2.0 } else { 2.6 };
        all.extend((1..=n).map(|k| {
            let t = 1.0 - k as f32 / n as f32;
            let t = t.powf(0.8);
            (y * t, e + 0.5 + rise * (1.0 - t.powf(bent)))
        }));
        all
    }
}

/// A point on the side `s` of the car. What is built with it for both sides looks the same turned
/// half around.
pub(crate) fn turned_to(s: f32) -> impl Fn(f32, f32, f32) -> Vec3 {
    move |x, y, z| vec3(s * x, s * y, z)
}

fn shell(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let from = c.foot;
    block(m, vec3(0.0, 0.0, (from + c.eave) * 0.5), vec3(c.body * 2.0, (c.side - DEEP) * 2.0 + 0.1, c.eave - from), mark(LEAF));
    let holes: Vec<Area> = c.windows.iter().map(|w| w.area).chain(c.doors.iter().copied()).collect();
    for s in [-1.0, 1.0] {
        wall(m, s, [c.side, DEEP], [[-c.body, c.body], [from, c.eave + 0.2]], &holes, mark(WALL), mark(RIM));
    }
    roof(m, c);
    let over = both(&c.arch(0.0));
    for s in [-1.0, 1.0] {
        // the end wall with the arch of the roof
        let mut outline: Vec<Vec3> = vec![vec3(s * (c.body - 0.1), -c.side, from), vec3(s * (c.body - 0.1), c.side, from)];
        outline.extend(over[1..over.len() - 1].iter().map(|&(y, z)| vec3(s * (c.body - 0.1), y, z - 0.4)));
        plate(m, &outline, Vec3::X * s * 0.7, mark(END), mark(END));
    }
    match c.kind {
        Kind::Coach => coach(m, c),
        Kind::Baggage => baggage(m, c),
        _ => compartments(m, c),
    }
    mesh
}

fn roof(m: &mut Mesh, c: &Car) {
    let over = if c.american() { 1.2 } else { 0.8 };
    let half = c.arch(over);
    let all = both(&half);
    let last = all.len() - 1;
    let long = match c.kind {
        // it reaches over the platforms
        Kind::Baggage => c.half - 3.0,
        _ => c.body + 1.0,
    };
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
}

/// The American coach.
fn coach(m: &mut Mesh, c: &Car) {
    let y = c.side;
    let to = c.body - 1.2;
    let (sill, head) = (c.belt, c.belt + 7.6);
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        // rails of wood before the windows keep arms in
        for (z, high, off) in [(head + 0.3, 0.55, 1.0), (sill + 3.4, 0.7, 0.85)] {
            bar(m, at(-to - 0.6, y + off * 0.55, z), at(to + 0.6, y + off * 0.55, z), Vec3::Z, [off, high * 0.6], mark(SLAT));
        }
        bar(m, at(-c.body, y + 0.1, sill - 0.55), at(c.body, y + 0.1, sill - 0.55), Vec3::Z, [0.7, 0.45], mark(SLAT));
        bar(m, at(-c.body, y + 0.05, c.foot + 0.4), at(c.body, y + 0.05, c.foot + 0.4), Vec3::Z, [0.6, 1.0], mark(SOLE));
        // the truss below: it runs outside the bogies
        let (low, up) = (6.9, c.foot + 0.2);
        let q = c.axles[2] - 6.4;
        let beam = |m: &mut Mesh, a: (f32, f32), b: (f32, f32), w: f32| {
            bar(m, at(a.0, y - 1.3, a.1), at(b.0, y - 1.3, b.1), Vec3::Y, [w, 0.9], mark(IRON));
        };
        beam(m, (-q, low), (q, low), 0.8);
        for t in [-1.0, 1.0] {
            beam(m, (t * q, low), (t * (c.body - 1.6), up), 0.8);
            beam(m, (t * q, low), (t * q * 0.34, up), 0.6);
            beam(m, (t * q, low - 0.6), (t * q, up), 1.1);
        }
        beam(m, (0.0, low), (0.0, up), 0.9);
        // cross beams
        for x in [-q, 0.0, q] {
            block(m, at(x, y * 0.5 - 1.0, 11.6), vec3(1.4, y - 2.0, 1.8), alike(IRON));
        }
        end_of_coach(m, c, s);
    }
    // the pipes of the stoves, one at each end
    for s in [-1.0, 1.0] {
        let rings = [(0.0, 0.0), (0.0, 0.7), (4.2, 0.7), (4.2, 1.5), (4.6, 1.5), (4.9, 0.0)];
        turned(m, vec3(s * (c.body - 5.0), s * -9.0, c.top - 2.0), Vec3::Z, &rings, 8, |_| alike(LAMP));
    }
}

fn end_of_coach(m: &mut Mesh, c: &Car, s: f32) {
    let at = turned_to(s);
    let x = c.body + 0.6;
    let top = c.foot + 22.2;
    // two leaves of the door in a frame, a hood over them
    for t in [-1.0, 1.0] {
        block(m, at(x + 0.2, t * 2.35, (c.foot + 1.0 + top) * 0.5), vec3(0.5, 4.4, top - c.foot - 1.0), alike(DOOR));
        block(m, at(x + 0.2, t * 4.9, (c.foot + top) * 0.5), vec3(0.8, 0.7, top - c.foot + 0.6), alike(EDGE));
        // small windows beside it
        block(m, at(x + 0.1, t * 10.4, c.belt + 3.6), vec3(0.5, 5.4, 7.4), alike(DOOR));
        rods(m, &[at(x, t * 6.6, 18.0), at(x + 1.0, t * 6.6, 18.0), at(x + 1.0, t * 6.6, 25.6), at(x, t * 6.6, 26.6)], 0.22, alike(IRON));
        // steps
        for (z, out) in [(9.7, 1.0), (6.9, 1.7)] {
            block(m, at(c.body + 1.4 + out * 0.5, t * 9.0, z), vec3(2.0, 6.0, 0.45), alike(STEP));
        }
        for y in [6.2, 11.8] {
            bar(m, at(c.body + 0.6, t * y, 12.6), at(c.body + 2.8, t * y, 6.8), Vec3::Y, [0.7, 0.4], alike(IRON));
        }
    }
    block(m, at(x + 0.9, 0.0, top + 0.9), vec3(2.0, 12.4, 0.5), alike(EDGE));
    // a narrow platform, the beam below it and the link that pulls
    block(m, at(c.body + 1.6, 0.0, c.foot + 0.6), vec3(3.4, 24.0, 0.7), alike(STEP));
    block(m, at(c.body + 0.8, 0.0, 11.4), vec3(1.8, c.side * 1.9, 2.2), alike(SOLE));
    coupling(m, c, s);
}

/// The iron pocket and the link of the American cars.
pub(crate) fn link(m: &mut Mesh, s: f32, half: f32, z: f32) {
    let at = turned_to(s);
    let shoe = [(0.0, 0.0), (0.0, 1.3), (1.6, 1.3), (2.4, 1.9), (2.8, 1.9), (2.8, 0.0)];
    turned(m, at(half - 3.4, 0.0, z), Vec3::X * s, &shoe, 8, |_| alike(IRON));
    // half of the link that the next car holds too
    for y in [-0.75, 0.75] {
        bar(m, at(half - 1.2, y, z), at(half + 0.4, y, z), Vec3::Z, [0.45, 0.45], alike(IRON));
    }
    rods(m, &[at(half - 1.0, 0.0, z - 2.0), at(half - 1.0, 0.0, z + 2.6)], 0.3, alike(IRON));
}

fn coupling(m: &mut Mesh, c: &Car, s: f32) {
    link(m, s, c.half, 11.0);
}

/// The American car for mail and baggage.
fn baggage(m: &mut Mesh, c: &Car) {
    let y = c.side;
    let deck = c.half - 3.0;
    let floor = c.foot + 0.6;
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        bar(m, at(-c.body, y + 0.1, c.foot + 0.5), at(c.body, y + 0.1, c.foot + 0.5), Vec3::Z, [0.7, 1.2], mark(SOLE));
        // the board for the letters, a sill under the windows
        let z = c.eave - 1.9;
        bar(m, at(-c.body, y + 0.12, z), at(c.body, y + 0.12, z), Vec3::Z, [0.55, 3.4], mark(SLAT));
        let [[x0, x1], [z0, z1]] = c.doors[0];
        for t in [-1.0, 1.0] {
            let to = t * (c.body - 1.0);
            bar(m, at(t * (x1 + 0.6), y + 0.2, c.belt - 0.5), at(to, y + 0.2, c.belt - 0.5), Vec3::Z, [0.9, 0.5], mark(EDGE));
        }
        // the rail of the sliding door and its posts
        // (the game slides it to the back on both sides)
        for (z, wide, high) in [(z1 + 0.5, 0.5, 0.9), (z0 - 0.4, 0.7, 0.5)] {
            bar(m, vec3(x0 - SLIDE, s * (y + 0.7), z), vec3(x1 + 0.8, s * (y + 0.7), z), Vec3::Z, [wide, high], mark(IRON));
        }
        for x in [x0 - 0.4, x1 + 0.4] {
            bar(m, at(x, y + 0.15, z0 - 0.3), at(x, y + 0.15, z1 + 0.2), Vec3::X, [0.6, 0.8], mark(EDGE));
        }
        // rods that keep the frame straight, over posts
        let q = c.axles[2] - 8.0;
        for w in [6.0, 11.6] {
            let line = [at(-c.body, w, 11.4), at(-q, w, 7.6), at(q, w, 7.6), at(c.body, w, 11.4)];
            rods(m, &line, 0.3, mark(IRON));
        }
        for x in [-q, q] {
            block(m, at(x, y * 0.5, 11.2), vec3(1.6, y, 2.0), alike(SOLE));
            for w in [6.0, 11.6] {
                block(m, at(x, w, 9.2), vec3(0.8, 0.8, 3.2), alike(IRON));
            }
        }
        // the platform: boards on beams, steps, a railing, the brake
        block(m, at((c.body + deck) * 0.5, 0.0, floor), vec3(deck - c.body, 27.0, 0.7), alike(STEP));
        block(m, at(deck - 0.6, 0.0, 11.7), vec3(1.4, 27.0, 1.8), alike(SOLE));
        for w in [-8.0, 0.0, 8.0] {
            block(m, at((c.body + deck) * 0.5, w, 11.7), vec3(deck - c.body, 2.0, 1.7), alike(SOLE));
        }
        let mid = (c.body + deck) * 0.5 + 0.2;
        for t in [-1.0, 1.0] {
            for (z, w) in [(9.9, 13.6), (7.4, 15.0), (4.9, 16.2)] {
                block(m, at(mid, t * w, z), vec3(5.4, 2.3, 0.4), alike(STEP));
            }
            for x in [mid - 2.8, mid + 2.8] {
                bar(m, at(x, t * 12.4, 12.2), at(x, t * 17.0, 4.6), Vec3::Y, [0.35, 0.9], alike(IRON));
            }
            let rail = deck - 0.5;
            let high = floor + 11.4;
            rods(
                m,
                &[at(rail, t * 13.2, floor), at(rail, t * 13.2, high), at(rail, t * 4.0, high), at(rail, t * 4.0, floor)],
                0.3,
                alike(EDGE),
            );
            rods(m, &[at(rail, t * 13.2, floor + 5.6), at(rail, t * 4.0, floor + 5.6)], 0.2, alike(EDGE));
            for k in 1..4 {
                let w = t * (4.0 + 2.3 * k as f32);
                rods(m, &[at(rail, w, floor), at(rail, w, high)], 0.16, alike(EDGE));
            }
            // posts under the roof at the corners
            rods(m, &[at(rail, t * 13.2, high), at(rail, t * 13.2, c.eave + 1.6)], 0.32, alike(EDGE));
            block(m, at(c.body + 0.8, t * 10.0, c.belt + 4.0), vec3(0.4, 5.0, 8.0), alike(DOOR));
        }
        block(m, at(c.body + 0.8, 0.0, floor + 10.4), vec3(0.5, 8.0, 20.6), alike(DOOR));
        rods(m, &[at(deck - 1.4, 3.0, 9.0), at(deck - 1.4, 3.0, floor + 13.6)], 0.26, alike(IRON));
        wheel(m, at(deck - 1.4, 3.0, floor + 13.6), Vec3::Z, 2.3, alike(IRON));
        link(m, s, c.half, 11.0);
    }
    for x in [-0.45, 0.45].map(|k| k * c.body) {
        let rings = [(0.0, 0.0), (0.0, 1.0), (1.8, 1.0), (1.8, 1.9), (2.6, 1.5), (2.9, 0.0)];
        turned(m, vec3(x, 0.0, c.top - 0.3), Vec3::Z, &rings, 8, |_| alike(LAMP));
    }
}

/// The European ones: frame, buffers, steps, handles and what is on the roof.
fn compartments(m: &mut Mesh, c: &Car) {
    let y = c.side;
    let beam = c.half - 4.4;
    let plain = !c.curved();
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        // the long beams of the frame and those across the ends
        bar(m, at(-beam, y - 1.3, 11.6), at(beam, y - 1.3, 11.6), Vec3::Z, [1.8, 2.7], mark(SOLE));
        block(m, at(beam - 0.3, 0.0, 11.6), vec3(1.6, y * 2.0 - 0.6, 3.0), mark(SOLE));
        for t in [-1.0, 1.0] {
            buffer(m, at(beam + 0.4, t * 9.6, 11.6), Vec3::X * s, c.half - beam - 0.4, plain);
            // chains beside the hook
            chain(m, at(beam + 0.5, t * 5.6, 10.9), at(c.half - 0.6, t * 5.3, 7.0));
        }
        block(m, at(beam + 1.0, 0.0, 11.3), vec3(1.6, 1.5, 1.6), alike(IRON));
        bar(m, at(beam + 1.6, 0.0, 11.3), at(c.half - 0.2, 0.0, 10.9), Vec3::Z, [0.9, 0.7], alike(IRON));
        chain(m, at(c.half - 0.5, 0.0, 10.8), at(c.half + 0.1, 0.0, 6.6));
        // a moulding at the foot of the body
        bar(m, at(-c.body, y + 0.05, c.foot + 0.15), at(c.body, y + 0.05, c.foot + 0.15), Vec3::Z, [0.7, 0.5], mark(EDGE));
        handles(m, c, s);
        // steps at the end up to the roof, and a rail
        for (k, z) in [16.2, 21.4, 26.6, 31.8].into_iter().enumerate() {
            block(m, at(c.body + 1.2, 10.6 + 0.2 * k as f32, z), vec3(1.5, 3.4, 0.35), alike(STEP));
            bar(m, at(c.body + 0.5, 10.6, z - 1.3), at(c.body + 1.6, 10.6, z - 0.2), Vec3::Y, [0.5, 0.3], alike(IRON));
        }
        rods(
            m,
            &[at(c.body + 0.5, 13.4, 17.0), at(c.body + 1.5, 13.4, 17.6), at(c.body + 1.5, 13.4, 34.0), at(c.body + 0.5, 13.4, 35.0)],
            0.2,
            alike(IRON),
        );
        grab(m, at(c.body + 0.5, -12.6, 25.0), Vec3::Z, Vec3::X * s, [7.0, 1.0], 0.2, alike(IRON));
        if plain {
            // the board to step on under the doors, on its irons
            bar(m, at(-c.body + 1.0, y + 0.9, 9.4), at(c.body - 1.0, y + 0.9, 9.4), Vec3::Z, [2.6, 0.5], mark(STEP));
            for x in row((c.body / 9.0) as i32, 18.0 * c.body / 9.0 / (c.body / 9.0).floor()) {
                rods(m, &[at(x, y - 0.4, 11.4), at(x, y - 0.4, 9.0), at(x, y + 1.9, 9.0)], 0.28, alike(IRON));
            }
        } else {
            for &x in c.rooms.iter().filter(|_| c.kind == Kind::Curved) {
                block(m, at(x - 1.0, y + 0.8, 9.9), vec3(5.0, 2.4, 0.4), alike(STEP));
                for k in [-1.6, 1.6] {
                    rods(m, &[at(x - 1.0 + k, y - 0.3, 11.6), at(x - 1.0 + k, y + 1.4, 9.8)], 0.26, alike(IRON));
                }
            }
        }
    }
    if c.curved() { luggage(m, c) } else { lamps(m, c, 0.0) }
}

/// A buffer that looks to `out` and reaches `long` from the beam at `a`.
pub(crate) fn buffer(m: &mut Mesh, a: Vec3, out: Vec3, long: f32, iron: bool) {
    let l = long;
    if iron {
        let rings =
            [(0.0, 0.0), (0.0, 1.9), (0.5, 1.3), (l - 1.6, 1.0), (l - 1.5, 0.6), (l - 0.6, 0.6), (l - 0.5, 2.3), (l, 2.1), (l, 0.0)];
        turned(m, a, out, &rings, 8, |i| alike(if i > 5 { HEAD } else { IRON }));
    } else {
        // stuffed leather
        let rings = [(0.0, 0.0), (0.0, 1.8), (l - 2.0, 1.4), (l - 1.8, 2.3), (l - 0.5, 2.3), (l, 1.6), (l, 0.0)];
        turned(m, a, out, &rings, 8, |i| alike(if i > 2 { HEAD } else { SOLE }));
    }
}

/// Links that hang from `a` down to `b`.
pub(crate) fn chain(m: &mut Mesh, a: Vec3, b: Vec3) {
    let n = 3;
    for k in 0..n {
        let on = |t: f32| a + (b - a) * t;
        let (p, q) = (on((k as f32 - 0.12) / n as f32), on((k as f32 + 1.12) / n as f32));
        let wide = if k % 2 == 0 { [1.0, 0.36] } else { [0.36, 1.0] };
        bar(m, p, q, Vec3::Y, wide, alike(IRON));
    }
}

fn handles(m: &mut Mesh, c: &Car, s: f32) {
    let at = turned_to(s);
    let y = c.side;
    let doors: Vec<(f32, f32)> = match c.kind {
        // (what is built here lies the other way round on the picture)
        Kind::Curved => c.rooms.iter().map(|&x| (x + 4.6, c.belt + 0.6)).collect(),
        Kind::Plain => c.rooms.iter().map(|&x| (x - 3.1, c.belt - 1.8)).collect(),
        _ => c.doors.iter().flat_map(|d| [(d[0][0] - 0.9, c.belt + 0.4), (d[0][1] + 0.9, c.belt + 0.4)]).collect(),
    };
    for (x, z) in doors {
        if c.kind == Kind::Plain {
            // the brass handle to turn and the rail beside the door
            block(m, at(x, y + 0.45, z), vec3(1.5, 0.35, 0.4), alike(BRASS));
            drum(m, at(x + 0.4, y - 0.1, z), at(x + 0.4, y + 0.5, z), 0.4, 6, alike(BRASS));
            grab(m, at(x - 1.05, y, z + 4.4), Vec3::Z, Vec3::Y * s, [5.6, 0.8], 0.17, alike(BRASS));
        } else {
            grab(m, at(x, y, z + 0.6), Vec3::Z, Vec3::Y * s, [3.6, 1.1], 0.26, alike(IRON));
            if c.kind == Kind::Curved {
                drum(m, at(x - 0.9, y - 0.1, z - 2.6), at(x - 0.9, y + 0.5, z - 2.6), 0.75, 8, alike(BRASS));
                block(m, at(x - 0.9, y + 0.5, z - 3.4), vec3(0.4, 0.3, 1.5), alike(BRASS));
            }
        }
    }
    if c.kind == Kind::CurvedMail {
        // the iron arm that takes the bags on the way, folded to the wall
        let (x0, x1) = (c.doors[0][0][1] + 1.6, c.body - 1.4);
        let (z0, z1) = (14.6, c.belt - 1.6);
        for z in [z0, z1] {
            rods(m, &[at(x0, y + 1.2, z), at(x1, y + 1.2, z)], 0.26, alike(IRON));
            rods(m, &[at(x0 + 0.3, y - 0.1, z), at(x0 + 0.3, y + 1.3, z)], 0.3, alike(IRON));
        }
        for x in [x0, x1] {
            rods(m, &[at(x, y + 1.2, z0 - 0.2), at(x, y + 1.2, z1 + 0.2)], 0.26, alike(IRON));
        }
        for k in 1..5 {
            let x = x0 + (x1 - x0) * k as f32 / 5.0;
            rods(m, &[at(x, y + 1.2, z0), at(x, y + 1.2, z1)], 0.1, alike(TRUNK));
        }
        for k in 1..4 {
            let z = z0 + (z1 - z0) * k as f32 / 4.0;
            rods(m, &[at(x0, y + 1.2, z), at(x1, y + 1.2, z)], 0.1, alike(TRUNK));
        }
    }
}

fn lamps(m: &mut Mesh, c: &Car, high: f32) {
    let every = if c.rooms.len() > 5 { 2 } else { 1 };
    for &x in c.rooms.iter().step_by(every) {
        let rings = [(0.0, 0.0), (0.0, 1.9), (0.5, 1.9), (0.7, 1.2), (2.0, 1.2), (2.1, 1.8), (2.8, 1.2), (3.2, 0.0)];
        turned(m, vec3(x, 0.0, c.top - 0.4 + high), Vec3::Z, &rings, 8, |_| alike(LAMP));
    }
}

/// The rail on the roof with trunks behind it.
fn luggage(m: &mut Mesh, c: &Car) {
    let (w, long) = (10.2, c.body - 6.0);
    let foot = c.arch(0.0).iter().filter(|p| p.0 > w).map(|p| p.1).fold(c.eave, f32::max);
    let z = foot + 3.0;
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        rods(m, &[at(-long, w, z), at(long, w, z), at(long, 0.0, z + 0.3), at(long, -w, z)], 0.24, mark(IRON));
        let n = (long / 9.0) as i32 * 2 + 1;
        for x in row(n, long * 2.0 / (n - 1) as f32) {
            rods(m, &[at(x, w, foot - 0.6), at(x, w, z)], 0.2, alike(IRON));
        }
        // a curl of iron at each corner of the roof
        for t in [-1.0, 1.0] {
            let curl: Vec<Vec3> = (0..8)
                .map(|k| {
                    let (a, r) = (k as f32 * 0.85 - 0.5, 1.7 - k as f32 * 0.17);
                    at(c.body - 1.0 - a.cos() * r, t * (c.side - 1.6), c.eave + 2.4 + a.sin() * r)
                })
                .collect();
            rods(m, &curl, 0.2, alike(IRON));
        }
    }
    if c.kind == Kind::CurvedMail {
        lamps(m, c, 0.0);
        return;
    }
    // (the same turned half around, as the roof under them is painted once for both halves)
    let trunks = [(0.52, 3.2, 6.6, 9.0, 3.4), (0.18, -2.6, 8.4, 6.0, 4.0)];
    for (k, &(x, y, l, w, h)) in trunks.iter().enumerate() {
        for s in [-1.0, 1.0] {
            let foot = c.top - 0.9 - f32::abs(y) * 0.05;
            let at = |dx: f32, dz: f32| vec3(s * (x * long + dx), s * y, foot + dz);
            block(m, at(0.0, h * 0.5), vec3(l, w, h), mark(TRUNK));
            for by in [-0.28, 0.28] {
                block(m, at(l * by, h * 0.5), vec3(0.6, w + 0.3, h + 0.3), alike(IRON));
            }
            if k == 1 {
                drum(m, at(-2.6, h + 1.2), at(2.6, h + 1.2), 1.4, 8, alike(TRUNK));
            }
        }
    }
}

/// What stands around the wheels and does not sway with the body.
fn running(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    if c.american() {
        for s in [-1.0, 1.0] {
            let pin = (c.axles[2] + c.axles[3]) * 0.5;
            bogie(m, s, s * pin, (c.axles[3] - c.axles[2]) * 0.5);
        }
        return mesh;
    }
    let out = c.side - 1.7;
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        for &x in &c.axles {
            guard(m, &at, x, out);
        }
        if c.curved() {
            // one long board to step on, fixed to the boxes of the axles
            let (a, b) = (c.axles[0], c.axles[c.axles.len() - 1]);
            bar(m, at(a - 7.0, out + 2.7, 5.6), at(b + 7.0, out + 2.7, 5.6), Vec3::Z, [2.4, 0.5], mark(STEP));
        }
        // the brake: a beam and its blocks between the first two
        let (a, b) = (c.axles[0], c.axles[1]);
        shoe(m, &at, [a, AXLE, 4.6], 1.0, alike(IRON));
        shoe(m, &at, [b, AXLE, 4.6], -1.0, alike(IRON));
        rods(m, &[at(a + 5.4, 8.6, 6.0), at(b - 5.4, 8.6, 6.0)], 0.28, mark(IRON));
    }
    mesh
}

/// A block of the brake on the tread of a wheel, on the side `k` of its axle at `x`, and what it hangs
/// from.
pub(crate) fn shoe(m: &mut Mesh, at: &impl Fn(f32, f32, f32) -> Vec3, [x, z, r]: [f32; 3], k: f32, mark: Mark) {
    let on = |turn: f32, out: f32| at(x + k * (r + out) * turn.cos(), 10.4, z + (r + out) * turn.sin());
    let outward = at(k, 0.0, 0.0) - at(0.0, 0.0, 0.0);
    for t in [-0.24, 0.24] {
        bar(m, on(t - 0.26, 0.5), on(t + 0.26, 0.5), outward, [1.7, 0.8], mark);
    }
    rods(m, &[on(0.1, 1.0), at(x + k * (r + 1.2), 9.6, 11.6)], 0.3, mark);
}

/// The box around the end of an axle, `y` from the middle: deeper at its foot, where the oil is, so that
/// its lid slopes.
pub(crate) fn axle_box(m: &mut Mesh, at: &impl Fn(f32, f32, f32) -> Vec3, [x, y, z]: [f32; 3], mark: Mark) {
    let along = at(1.0, 0.0, 0.0) - at(0.0, 0.0, 0.0);
    let p = |out: f32, up: f32| at(x - 1.35, y + out, z + up);
    let side = [p(0.0, 1.6), p(1.5, 1.6), p(2.0, 1.0), p(2.6, -1.0), p(2.2, -1.6), p(0.0, -1.6)];
    plate(m, &side, along * 2.7, mark, mark);
    // the lid
    let q = |dx: f32, out: f32, up: f32| at(x + dx, y + out, z + up);
    let lid = [q(-1.05, 2.0, 1.0), q(1.05, 2.0, 1.0), q(1.05, 2.54, -0.8), q(0.0, 2.62, -1.1), q(-1.05, 2.54, -0.8)];
    plate(m, &lid, (q(0.0, 1.0, 0.3) - q(0.0, 0.0, 0.0)) * 0.3, mark, mark);
}

/// The plates that guide an axle, its box and the spring over it.
pub(crate) fn guard(m: &mut Mesh, at: &impl Fn(f32, f32, f32) -> Vec3, x: f32, y: f32) {
    // two horns with braces
    for t in [-1.0, 1.0] {
        let p = |dx: f32, z: f32| at(x + t * dx, y - 0.2, z);
        let up = at(0.0, 1.0, 0.0) - at(0.0, 0.0, 0.0);
        plate(m, &[p(1.5, 10.6), p(2.5, 10.6), p(2.3, 3.0), p(1.5, 3.0)], up * 0.45, alike(IRON), alike(IRON));
        plate(m, &[p(4.4, 10.6), p(6.0, 10.6), p(2.3, 3.4), p(2.3, 4.8)], up * 0.4, alike(IRON), alike(IRON));
    }
    block(m, at(x, y + 0.15, 3.0), vec3(4.6, 0.5, 0.5), alike(IRON));
    axle_box(m, at, [x, y - 0.4, AXLE], alike(SPRING));
    // the leaves of the spring, shorter towards the axle
    for (k, l) in [7.6, 5.5, 3.4].into_iter().enumerate() {
        let z = 8.7 - k as f32 * 0.55;
        let drop = l * l * 0.012;
        for t in [-1.0, 1.0] {
            bar(m, at(x, y + 1.1, z), at(x + t * l, y + 1.1, z + drop), Vec3::Z, [1.2, 0.46], alike(SPRING));
        }
    }
    block(m, at(x, y + 1.1, 7.6), vec3(1.2, 1.5, 2.8), alike(IRON));
    for t in [-1.0, 1.0] {
        bar(m, at(x + t * 7.4, y + 1.1, 9.4), at(x + t * 7.8, y + 1.0, 10.9), Vec3::Y, [0.5, 0.5], alike(IRON));
    }
}

/// A bogie of light timber around the axles at `by` to both sides of `pin`.
pub(crate) fn bogie(m: &mut Mesh, s: f32, pin: f32, by: f32) {
    let turn = turned_to(s);
    let at = |x: f32, y: f32, z: f32| turn(x + s * pin, y, z);
    for t in [-1.0, 1.0] {
        // the long beam with its foot cut at both ends
        let p = |x: f32, z: f32| at(x, t * 12.2, z);
        let l = by + 3.6;
        let beam = [p(-l, 9.7), p(l, 9.7), p(l, 8.7), p(l - 1.4, 7.7), p(-l + 1.4, 7.7), p(-l, 8.7)];
        plate(m, &beam, (at(0.0, t, 0.0) - at(0.0, 0.0, 0.0)) * 1.5, mark(BEAM), mark(BEAM));
        for e in [-1.0, 1.0] {
            // two horns under a cap hold the box of the axle
            let q = |x: f32, z: f32| at(e * by + x, t * 12.2, z);
            let out = at(0.0, t, 0.0) - at(0.0, 0.0, 0.0);
            for k in [-1.0, 1.0] {
                let horn = [q(k * 1.4, 7.9), q(k * 3.2, 7.9), q(k * 3.1, 6.4), q(k * 2.1, 2.7), q(k * 1.4, 2.7)];
                plate(m, &horn, out * 1.5, alike(IRON), alike(IRON));
            }
            block(m, at(e * by, t * 12.95, 7.2), vec3(3.0, 1.4, 1.3), alike(IRON));
            // (the two sides of a bogie are each other turned around)
            let own = |x: f32, y: f32, z: f32| at(t * x + e * by, t * y, z);
            axle_box(m, &own, [0.0, 12.2, AXLE], alike(SPRING));
            for k in [-1.0, 1.0] {
                drum(m, at(e * by + k * 3.0, t * 13.0, 9.6), at(e * by + k * 3.0, t * 13.0, 10.2), 0.45, 6, alike(IRON));
            }
        }
        // the lower tie between the horns
        bar(m, at(-by, t * 13.2, 3.0), at(by, t * 13.2, 3.0), Vec3::Z, [0.9, 0.5], alike(IRON));
        // springs in the middle
        for x in [-1.2, 1.2] {
            drum(m, at(x, t * 13.0, 4.5), at(x, t * 13.0, 7.6), 1.05, 8, alike(COIL));
        }
        block(m, at(0.0, t * 13.0, 4.2), vec3(5.2, 2.4, 0.6), alike(IRON));
        for x in [-2.7, 2.7] {
            rods(m, &[at(x, t * 13.4, 4.0), at(x, t * 13.4, 8.0)], 0.24, alike(IRON));
        }
    }
    // half of the beams across on each side, whole they are the same turned around
    for x in [-by - 2.8, 0.0, by + 2.8] {
        let wide = if x == 0.0 { 5.0 } else { 1.6 };
        block(m, at(x, 0.0, 9.0), vec3(wide, 24.4, if x == 0.0 { 2.6 } else { 1.6 }), alike(BEAM));
    }
}

/// The bogie of iron bars that most freight cars had: two bent and one straight on each side, screwed
/// together around the springs.
pub(crate) fn archbar(m: &mut Mesh, s: f32, pin: f32, by: f32) {
    let turn = turned_to(s);
    let at = |x: f32, y: f32, z: f32| turn(x + s * pin, y, z);
    let far = by + 2.0;
    for t in [-1.0, 1.0] {
        let y = t * 12.6;
        for (end, mid) in [(7.0, 8.9), (6.4, 3.3), (2.4, 2.6)] {
            let line = [at(-far, y, end), at(-2.9, y, mid), at(2.9, y, mid), at(far, y, end)];
            for p in line.windows(2) {
                bar(m, p[0], p[1], Vec3::Z, [1.5, 0.5], alike(IRON));
            }
        }
        for x in [-2.6, 2.6] {
            bar(m, at(x, y, 2.4), at(x, y, 9.2), Vec3::X, [1.0, 0.9], alike(IRON));
        }
        for e in [-by, by] {
            let own = |x: f32, y: f32, z: f32| at(t * x + e, t * y, z);
            axle_box(m, &own, [0.0, 11.9, AXLE], alike(SPRING));
            for x in [-1.8, 1.8] {
                bar(m, at(e + x, y, 2.1), at(e + x, y, 7.4), Vec3::X, [0.5, 0.5], alike(IRON));
            }
        }
        for x in [-1.2, 1.2] {
            drum(m, at(x, y, 3.8), at(x, y, 7.6), 1.05, 8, alike(COIL));
        }
    }
    block(m, at(0.0, 0.0, 8.0), vec3(3.6, 25.6, 2.0), alike(SOLE));
    block(m, at(0.0, 0.0, 3.2), vec3(4.4, 23.4, 1.2), alike(SOLE));
    // the brake's beams with their shoes
    for e in [-1.0, 1.0] {
        bar(m, at(e * (by - 5.9), -10.6, 4.6), at(e * (by - 5.9), 10.6, 4.6), Vec3::Z, [0.9, 1.2], alike(IRON));
        for t in [-1.0, 1.0] {
            let on = |z: f32, x: f32| at(e * (by - x), t * 10.4, AXLE + z);
            bar(m, on(-1.7, 4.8), on(1.7, 4.8), Vec3::X, [1.7, 0.7], alike(IRON));
        }
    }
}

/// Wheels are painted that far above the car: a shade on them would turn with them.
pub(crate) const ALOFT: f32 = 300.0;

pub(crate) fn lift(wheels: &mut Mesh, by: f32) {
    wheels.positions.iter_mut().for_each(|p| p[2] += by);
}

/// How the wheels are made.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Wheels {
    Spokes,
    /// A disc of wood in an iron tyre.
    Wood,
    /// Cast in one piece.
    Cast,
}

/// A pair of wheels on their axle, in the middle of the car.
pub(crate) fn pair(how: Wheels, box_y: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    const INNER: f32 = 9.3;
    let axis = vec3(0.0, 0.0, AXLE);
    for s in [-1.0, 1.0] {
        let a = axis + Vec3::Y * s * INNER;
        let out = Vec3::Y * s;
        let part = |web: std::ops::Range<usize>| move |i: usize| if web.contains(&i) { alike(WEB) } else { alike(TYRE) };
        // the flange, and the tread that leans out a little
        let tyre = [(0.1, 5.0), (0.55, 4.66), (2.2, 4.52)];
        match how {
            Wheels::Spokes => {
                let ring: Vec<_> = [(0.0, 3.85)].into_iter().chain(tyre).chain([(2.2, 3.85), (0.0, 3.85)]).collect();
                turned(m, a, out, &ring, 20, part(9..9));
                let hub = [(-0.3, 0.0), (-0.3, 1.15), (2.6, 1.0), (2.6, 0.0)];
                turned(m, a, out, &hub, 8, part(0..9));
                for k in 0..8 {
                    let (sin, cos) = (std::f32::consts::TAU * (k as f32 + 0.5) / 8.0).sin_cos();
                    let way = vec3(cos, 0.0, sin);
                    let mid = a + out * 1.1;
                    bar(m, mid + way * 0.8, mid + way * 3.95, out, [0.8, 0.6], alike(WEB));
                }
            }
            Wheels::Wood | Wheels::Cast => {
                // (a cast one is one cone from its rim to its middle)
                let (sides, inner) = if how == Wheels::Wood {
                    (22, &[(1.7, 3.75), (1.8, 1.5), (2.6, 1.15)][..])
                } else {
                    (16, &[(1.2, 3.65), (2.6, 1.15)][..])
                };
                let ring: Vec<_> =
                    [(0.0, 0.0)].into_iter().chain(tyre).chain([(2.2, 3.85)]).chain(inner.iter().copied()).chain([(2.6, 0.0)]).collect();
                turned(m, a, out, &ring, sides, part(4..12));
            }
        }
    }
    drum(m, axis - Vec3::Y * box_y, axis + Vec3::Y * box_y, 0.6, 6, alike(IRON));
    mesh
}

/// The doors as they are when shut.
fn leaves(c: &Car) -> Mesh {
    let mut m = Mesh::default();
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        for [[x0, x1], [z0, z1]] in &c.doors {
            let (mid, high) = ((z0 + z1) * 0.5, z1 - z0);
            if c.kind == Kind::Baggage {
                block(&mut m, at((x0 + x1) * 0.5, c.side + 0.45, mid), vec3(x1 - x0 + 0.7, 0.7, high + 0.3), mark(DOOR));
                grab(&mut m, at(x0 + 1.4, c.side + 0.8, mid - 1.0), Vec3::Z, Vec3::Y * s, [3.0, 0.8], 0.22, alike(IRON));
            } else {
                // two leaves that meet in the middle
                for t in [-1.0, 1.0] {
                    let w = (x1 - x0) * 0.5;
                    block(&mut m, at((x0 + x1) * 0.5 + t * w * 0.5, c.side - 0.35, mid), vec3(w - 0.12, 0.6, high - 0.1), mark(DOOR));
                }
                grab(&mut m, at((x0 + x1) * 0.5 + 0.9, c.side, c.belt - 1.0), Vec3::Z, Vec3::Y * s, [2.4, 0.7], 0.2, alike(BRASS));
            }
        }
    }
    m
}

/// The meshes: the car, what stands around its wheels, a pair of these, the doors, the glass.
pub(crate) fn build(kind: Kind, length: f32, top: f32) -> Built {
    let c = Car::new(kind, length, top);
    let (mut shell, mut frame) = (shell(&c), running(&c));
    let how = match kind {
        Kind::Coach | Kind::Baggage => Wheels::Cast,
        Kind::Curved | Kind::CurvedMail => Wheels::Spokes,
        _ => Wheels::Wood,
    };
    let mut wheels = pair(how, c.side - 1.8);
    let mut doors = leaves(&c);
    let fine = |part: u8| match part {
        FLOOR => 0.25,
        IRON | STEP | SPRING | SOLE | BEAM => 0.8,
        TRUNK | ROOF | EDGE => 0.7,
        LEAF => 0.8,
        _ => 1.0,
    };
    let baked = {
        let mut all = vec![&mut shell, &mut frame, &mut wheels];
        if !c.doors.is_empty() {
            all.push(&mut doors);
        }
        lift(all[2], ALOFT);
        let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 11.0, fine: &fine, also: &[], loose: 2 };
        let baked = bake(&mut all, &plan, |p| paint(p, &c));
        lift(all[2], -ALOFT);
        baked
    };
    let more = glass_pictures().map(|p| Picture::Packed(crate::dds::pack(GLASS[0], GLASS[1], &p)));
    Built { meshes: vec![shell, frame, wheels, doors, glass(&c)], baked, more: more.into() }
}

const GOLD: Rgb = [196, 158, 78];
const RED: Rgb = [138, 44, 34];
const TEAK: Rgb = [122, 74, 42];
const YELLOW: Rgb = [196, 150, 62];
const BLACK: Rgb = [40, 40, 42];
/// Behind the glass.
const BEHIND: Rgb = [16, 18, 20];

fn paint(p: &mut Canvas, c: &Car) {
    match p.part() {
        WALL | RIM | END | DOOR | SLAT => {
            p.wear = Wear { grime: 0.6, dust: 0.3, reach: 19.0, soot: 0.25, rain: 0.45, edges: 0.4, ..Wear::default() };
        }
        LEAF => p.wear = Wear { grime: 0.4, dust: 0.1, rain: 0.1, edges: 0.3, ..Wear::default() },
        ROOF | EDGE | LAMP | TRUNK => p.wear = Wear { grime: 0.6, dust: 0.0, soot: 0.6, rain: 0.4, edges: 0.4, ..Wear::default() },
        _ => p.wear = Wear { grime: 0.6, dust: 0.3, reach: 15.0, soot: 0.0, rain: 0.2, edges: 0.5, ..Wear::default() },
    }
    if p.part() == SPRING {
        p.wear.rust = 0.1;
    }
    // wood does not rust
    if !matches!(p.part(), FLOOR | IRON | SPRING | COIL | TYRE | WEB | LAMP) {
        p.wear.rust = 0.0;
    }
    p.all(&[FLOOR, IRON], |d, s| d.iron(s));
    p.all(&[RIM], |d, s| if c.american() { d.painted(s, RED) } else { d.painted(s, TEAK) });
    p.all(&[BRASS], |d, s| d.brass(s));
    p.all(&[LAMP], |d, s| d.painted(s, [62, 62, 62]));
    p.all(&[SPRING], |d, s| {
        d.iron(s);
        d.light(1.25);
    });
    p.all(&[COIL], coil);
    p.all(&[STEP], |d, s| d.planks(s, Boards { wide: 1.6, upright: false, joint: 0.08 }));
    p.all(&[HEAD], |d, s| if c.curved() { d.painted(s, [58, 40, 30]) } else { d.cast(s) });
    p.all(&[TRUNK], |d, s| {
        let k = NOISE.pick((s.at.x * 0.13 + 90.0) as usize, 3);
        d.canvas(
            s,
            if k < 0.35 {
                [104, 66, 40]
            } else if k < 0.7 {
                [70, 52, 40]
            } else {
                [128, 100, 66]
            },
        );
    });
    wheels(p, c);
    match c.kind {
        Kind::Coach => paint_coach(p, c),
        Kind::Baggage => paint_baggage(p, c),
        Kind::Curved | Kind::CurvedMail => paint_curved(p, c),
        Kind::Plain | Kind::PlainMail => paint_plain(p, c),
    }
    sashes(p, c);
}

/// A spring wound of thick wire.
pub(crate) fn coil(d: &mut Dab, s: &Spot) {
    d.iron(s);
    let turn = ((s.at.z * 1.15 + s.at.x.atan2(s.at.y) / std::f32::consts::TAU).fract() - 0.5).abs() * 2.0;
    d.light(1.5 - 1.2 * ramp(turn, 0.45, 0.95));
    d.high -= 0.5 * turn * turn;
}

fn wheels(p: &mut Canvas, c: &Car) {
    let how = if c.american() {
        Wheels::Cast
    } else if c.curved() {
        Wheels::Spokes
    } else {
        Wheels::Wood
    };
    paint_wheels(p, how);
}

/// Wheels turn: nothing runs down on them, and what is thrown up lies all around.
pub(crate) const ROLLING: Wear = Wear { grime: 0.7, dust: 0.0, reach: 0.0, soot: 0.0, rain: 0.0, edges: 0.5, rust: 0.0, shade: 1.0 };

/// The iron of a wheel, `r` from its middle: dusty, with grease that comes out at the axle.
pub(crate) fn wheel_iron(d: &mut Dab, s: &Spot, r: f32) {
    d.painted(s, [60, 56, 51]);
    d.dull(0.6);
    let [x, z] = [s.at.x, s.at.z];
    d.light(0.8 + 0.4 * NOISE.rough(x * 1.7 + s.at.y, z * 1.7));
    d.mix(DUST, 0.3 * ramp(NOISE.rough(x * 0.5 + 9.0, z * 0.5 + s.at.y * 0.2), 0.3, 0.75));
    d.mix(GRIME, 0.7 * ramp(r, 2.6, 1.0));
}

/// The wheels of `pair`.
pub(crate) fn paint_wheels(p: &mut Canvas, how: Wheels) {
    use std::f32::consts::TAU;
    if matches!(p.part(), TYRE | WEB) {
        p.wear = ROLLING;
    }
    p.all(&[TYRE], |d, s| {
        let r = s.at.x.hypot(s.at.z - AXLE - ALOFT);
        wheel_iron(d, s, r);
        if s.n.y.abs() < 0.5 && r > 4.3 {
            // the tread is bright
            d.mix([134, 130, 123], 0.75);
            d.shine = 110.0;
            d.mirror = 60.0;
            return;
        }
        if s.at.y.abs() > 10.5 {
            if how == Wheels::Wood {
                d.painted(s, [150, 146, 136]);
            }
            return;
        }
        // from inside: the rim stands out, and ribs curve from the middle to it
        d.high += 0.3 * ramp(r, 3.8, 4.05);
        if how == Wheels::Wood {
            d.mix([96, 62, 40], 0.7 * ramp(r, 3.95, 3.8) * ramp(r, 1.7, 1.85));
        } else if how == Wheels::Cast {
            let turn = (s.at.x.atan2(s.at.z - AXLE - ALOFT) + r * 0.17) * 9.0 / TAU;
            let off = (turn - turn.round()).abs() * r * TAU / 9.0;
            let on = ramp(off, 0.34, 0.16) * ramp(r, 1.3, 1.7) * ramp(r, 4.0, 3.7);
            d.high += 0.4 * on;
            d.light(1.0 + 0.25 * on);
        }
        d.light(1.0 - 0.35 * ramp((r - 3.85).abs(), 0.22, 0.05));
        d.high += 0.4 * ramp(r, 1.35, 1.2);
    });
    p.all(&[WEB], |d, s| {
        let r = s.at.x.hypot(s.at.z - AXLE - ALOFT);
        wheel_iron(d, s, r);
        if how == Wheels::Wood {
            // sixteen pieces of teak, bolted to an iron ring
            d.painted(s, TEAK);
            let a = s.at.x.atan2(s.at.z - AXLE - ALOFT) * 16.0 / TAU;
            let off = (a - a.round()).abs();
            d.light(0.85 + 0.25 * NOISE.pick((a + 40.0) as usize, 5));
            d.light(1.0 - 0.4 * ramp(off, 0.06, 0.02));
            if r < 1.7 {
                d.iron(s);
            }
        }
    });
}

/// Sashes and what else lies in the openings.
fn sashes(p: &mut Canvas, c: &Car) {
    let l = p.lay(&[LEAF]);
    let wood = if c.american() { RED } else { TEAK };
    for w in &c.windows {
        let [[x0, x1], [z0, z1]] = w.area;
        let pane = pane_of(w);
        p.over(&l, [[x0 - 0.3, x1 + 0.3], [z0 - 0.3, z1 + 0.3]], |d, s, a, b| {
            d.painted(s, wood);
            let grain = NOISE.at(a * 0.7, b * 7.0);
            d.light(0.86 + 0.2 * grain);
            let on = cover(pane, a, b, 0.1);
            d.high -= 0.25 * on;
            d.mix(BEHIND, on);
            if w.round != 0.0 {
                // its lower corner away from the door is round
                let mid = [if w.round > 0.0 { x1 - ROUND } else { x0 + ROUND }, z0 + ROUND];
                let out = ((a - mid[0]) * w.round).max(0.0).hypot((mid[1] - b).max(0.0)) - ROUND;
                if out > 0.0 {
                    d.painted(s, UPPER);
                }
                d.mix(GOLD, ramp(out.abs(), 0.2, 0.1));
            }
        });
    }
}

/// How round the corner of a small window is.
const ROUND: f32 = 3.2;
/// The dark upper half of the European coaches of the 1840s.
const UPPER: Rgb = [40, 47, 46];

fn pane_of(w: &Pane) -> Area {
    let [[x0, x1], [z0, z1]] = w.area;
    [[x0 + w.sash, x1 - w.sash], [z0 + w.sash, z1 - w.sash]]
}

/// A thin strip of wood nailed on: high in the middle, light on top and a shadow line at its foot.
pub(crate) fn batten(p: &mut Canvas, lay: &crate::bake::Lay, area: Area, high: f32) {
    p.raise(lay, area, high, 0.12);
    let [[a0, a1], [b0, b1]] = area;
    let reach = [[a0 - 0.5, a1 + 0.5], [b0 - 0.5, b1 + 0.5]];
    p.over(lay, reach, |d, _, a, b| {
        let on = cover(area, a, b, 0.1);
        let off = (a0 - a).max(a - a1).max(b0 - b).max(b - b1).max(0.0);
        d.light(1.0 + 0.16 * on - 0.3 * (1.0 - on) * ramp(off, 0.45, 0.0));
    });
}

/// A line of paint.
fn line(p: &mut Canvas, lay: &crate::bake::Lay, area: Area, colour: Rgb) {
    p.over(lay, area, |d, _, a, b| {
        let worn = 0.6 + 0.4 * ramp(NOISE.rough(a * 0.6, b * 0.6), 0.25, 0.5);
        d.mix(colour, cover(area, a, b, 0.1) * worn);
    });
}

/// Letters with a shade to their lower right.
fn sign(p: &mut Canvas, lay: &crate::bake::Lay, at: [f32; 2], high: f32, narrow: f32, text: &str, colours: [Rgb; 2]) {
    let by = high * 0.07;
    p.write(lay, [at[0] + by, at[1] - by], high, narrow, text, colours[1]);
    if colours[0] == GOLD {
        // (or dark on light paint)
        p.write_by(lay, at, high, narrow, text, Dab::mix_second);
    } else {
        p.write(lay, at, high, narrow, text, colours[0]);
    }
}

/// How wide `write` makes a text.
pub(crate) fn width(text: &str, high: f32, narrow: f32) -> f32 {
    text.chars().map(|c| if c == ' ' { 3.6 } else { 5.7 }).sum::<f32>() * high / 6.0 * narrow - high / 6.0 * narrow * 1.7
}

/// The same around `x`.
fn sign_at(p: &mut Canvas, lay: &crate::bake::Lay, [x, z]: [f32; 2], high: f32, narrow: f32, text: &str, colours: [Rgb; 2]) {
    sign(p, lay, [x - width(text, high, narrow) * 0.5, z - high * 0.5], high, narrow, text, colours);
}

fn paint_coach(p: &mut Canvas, c: &Car) {
    p.all(&[WALL, END, LEAF], |d, s| {
        d.paint(s);
        d.light(1.14);
    });
    p.all(&[SLAT, SOLE, EDGE], |d, s| {
        d.paint(s);
        d.light(0.72);
    });
    p.all(&[BEAM], |d, s| d.painted(s, [150, 120, 66]));
    p.all(&[ROOF], |d, s| d.canvas(s, [112, 111, 105]));
    let w = p.lay(&[WALL]);
    let (sill, head) = (c.belt, c.belt + 7.6);
    // dark posts between the windows
    for k in c.windows.windows(2) {
        let area = [[k[0].area[0][1] + 0.35, k[1].area[0][0] - 0.35], [sill + 0.2, head - 0.2]];
        p.raise(&w, area, -0.22, 0.12);
        p.over(&w, area, |d, _, a, b| d.light(1.0 - 0.3 * cover(area, a, b, 0.1)));
    }
    // battens: along the wall and up at every second window
    let mid = (c.foot + sill) * 0.5 + 0.4;
    let across = [[-c.body, c.body], [mid - 0.3, mid + 0.3]];
    batten(p, &w, across, 0.24);
    batten(p, &w, [[-c.body, c.body], [c.eave - 0.7, c.eave + 0.3]], 0.24);
    let mut xs: Vec<f32> = c.windows.windows(2).map(|k| (k[0].area[0][1] + k[1].area[0][0]) * 0.5).collect();
    let far = c.windows.last().map_or(0.0, |w| w.area[0][1] + 1.4);
    if xs.len() % 2 == 1 {
        xs = xs.into_iter().skip(1).step_by(2).collect();
    } else {
        xs = xs.into_iter().step_by(2).collect();
    }
    for x in xs.into_iter().chain([-far, far]) {
        for [z0, z1] in [[c.foot + 0.9, mid - 0.3], [mid + 0.3, sill - 0.8], [head + 0.6, c.eave - 0.7]] {
            batten(p, &w, [[x - 0.32, x + 0.32], [z0, z1]], 0.24);
        }
    }
    for x in [-c.body + 0.5, c.body - 0.5] {
        batten(p, &w, [[x - 0.6, x + 0.6], [c.foot, c.eave]], 0.3);
    }
    // each field is of a few wide boards, none quite of the shade of the next
    let across = |z: f32| if z < mid { (z - c.foot) / (mid - c.foot) } else { 1.0 + (z - mid) / (sill - mid) };
    p.over(&w, [[-c.body, c.body], [c.foot + 0.6, sill - 0.8]], |d, _, a, b| {
        if (b - mid).abs() < 0.5 || d.high > 0.12 {
            return;
        }
        let row = (across(b) * 2.0).floor();
        let joint = ramp(((across(b) * 2.0).fract() - 0.5).abs(), 0.44, 0.49);
        let own = NOISE.pick((a / 18.0 + 40.0) as usize * 7 + row as usize, 13);
        d.light((0.92 + 0.15 * own) * (1.0 - 0.26 * joint));
        d.high -= 0.1 * joint;
        d.light(0.95 + 0.12 * NOISE.rough(a * 0.22, b * 1.4));
    });
    p.runs(&w, [[-c.body, c.body], [c.foot + 1.0, sill - 0.8]], GRIME, 0.42, 5.0);
    for x in [-c.body + 5.0, c.body - 5.0] {
        sign_at(p, &w, [x, (mid + sill) * 0.5 - 0.3], 1.7, 0.9, "NO 14", [GOLD, BLACK]);
    }
    let e = p.lay(&[END]);
    for y in [-14.6, 14.6] {
        batten(p, &e, [[y - 0.9, y + 0.9], [c.foot, c.eave]], 0.24);
    }
    batten(p, &e, [[-15.0, 15.0], [c.eave - 0.6, c.eave + 0.2]], 0.24);
    batten(p, &e, [[-15.0, 15.0], [mid - 0.3, mid + 0.3]], 0.24);
    doors_of_end(p, c, YELLOW);
    // its number over the door
    let r = p.lay_by(&[ROOF], |s| [s.at.x, s.at.y]);
    seams(p, &r, c, 5.2);
}

/// The door and the windows at the end: `DOOR` blocks near the body.
fn doors_of_end(p: &mut Canvas, c: &Car, door: Rgb) {
    let mid = c.foot + 11.6;
    p.all(&[DOOR], |d, s| {
        let y = s.at.y.abs();
        if s.at.x.abs() < c.body || s.n.x.abs() < 0.5 {
            if s.at.x.abs() > c.body {
                d.painted(s, door);
            }
            return;
        }
        if y > 5.6 {
            // a window beside the door
            let b = s.at.z - c.belt - if c.kind == Kind::Baggage { 4.0 } else { 3.6 };
            let middle = if c.kind == Kind::Baggage { 10.0 } else { 10.4 };
            d.painted(s, RED);
            let on = cover(around(0.0, 0.0, 3.8, 6.0), y - middle, b, 0.12);
            d.mix(BEHIND, on);
            d.mirror += 40.0 * on;
            d.high -= 0.3 * on;
            return;
        }
        d.painted(s, door);
        // two panels in each leaf
        let leaf = if c.kind == Kind::Baggage { (y, 5.4) } else { ((y - 2.35).abs(), 2.9) };
        for (z, high) in [(mid - 5.2, 7.0), (mid + 5.4, 8.6)] {
            let on = cover([[-leaf.1 * 0.5, leaf.1 * 0.5], [z - high * 0.5, z + high * 0.5]], leaf.0, s.at.z, 0.35);
            d.high -= 0.22 * on;
            d.light(1.0 - 0.12 * on);
            if z > mid && c.kind == Kind::Baggage {
                d.mix(BEHIND, on);
                d.mirror += 40.0 * on;
            }
        }
        d.light(0.9 + 0.16 * NOISE.at(s.at.y * 6.0, s.at.z * 0.5));
    });
}

/// Strips of the roof's canvas and what the rain left on them.
fn seams(p: &mut Canvas, r: &crate::bake::Lay, c: &Car, step: f32) {
    p.over(r, [[-c.half, c.half], [-20.0, 20.0]], |d, _, a, b| {
        let k = (a / step).round();
        let off = (a - k * step).abs();
        d.light(0.92 + 0.14 * NOISE.pick((k + 90.0) as usize, 9));
        d.high += 0.14 * ramp(off, 0.3, 0.12);
        d.light(1.0 - 0.18 * ramp(off, 0.7, 0.3));
        d.mix([112, 108, 101], 0.25 * ramp(NOISE.rough(a * 0.5 + 9.0, b * 0.12), 0.5, 0.8));
    });
}

fn paint_baggage(p: &mut Canvas, c: &Car) {
    let boards = Boards { wide: 1.05, upright: true, joint: 0.16 };
    p.all(&[WALL, END, LEAF], |d, s| {
        d.paint(s);
        d.light(1.14);
        d.boards(s, boards);
    });
    p.all(&[SOLE], |d, s| {
        d.paint(s);
        d.light(0.7);
    });
    p.all(&[EDGE], |d, s| d.painted(s, RED));
    p.all(&[SLAT], |d, s| {
        d.paint(s);
        d.light(1.12);
    });
    p.all(&[BEAM], |d, s| d.painted(s, [176, 156, 112]));
    p.all(&[ROOF], |d, s| d.canvas(s, [126, 66, 52]));
    p.all(&[DOOR], |d, s| {
        if s.at.x.abs() < c.body {
            d.paint(s);
            d.boards(s, boards);
        }
    });
    let w = p.lay(&[WALL]);
    p.runs(&w, [[-c.body, c.body], [c.foot + 1.0, c.belt - 0.8]], GRIME, 0.32, 5.0);
    for x in [-c.body + 0.5, c.body - 0.5] {
        batten(p, &w, [[x - 0.6, x + 0.6], [c.foot, c.eave]], 0.3);
    }
    for v in &c.windows {
        let [[x0, x1], [z0, z1]] = v.area;
        let outer = [[x0 - 0.55, x1 + 0.55], [z0 - 0.55, z1 + 0.55]];
        p.raise(&w, outer, 0.22, 0.12);
        p.over(&w, outer, |d, s, a, b| {
            if cover(outer, a, b, 0.1) > 0.5 {
                let high = d.high;
                d.painted(s, RED);
                d.high = high;
            }
        });
    }
    let l = p.lay(&[SLAT]);
    let z = c.eave - 1.9;
    sign_at(p, &l, [0.0, z], 2.3, 1.25, "U S MAIL", [GOLD, BLACK]);
    for z in [z - 1.5, z + 1.5] {
        line(p, &l, [[-c.body, c.body], [z - 0.12, z + 0.12]], RED);
    }
    let d = p.lay(&[DOOR]);
    let [[x0, x1], [z0, z1]] = c.doors[0];
    // a frame of boards on the sliding door, with a brace
    for area in [[[x0, x1], [z0, z0 + 1.4]], [[x0, x1], [z1 - 1.4, z1]], [[x0, x0 + 1.4], [z0, z1]], [[x1 - 1.4, x1], [z0, z1]]] {
        if p.part() == DOOR {
            batten(p, &d, area, 0.26);
        }
    }
    doors_of_end(p, c, [150, 104, 54]);
    let r = p.lay_by(&[ROOF], |s| [s.at.x, s.at.y]);
    seams(p, &r, c, 5.2);
}

/// Where the panels of a road coach end below and where the dark half begins, at `t` from the middle
/// of a compartment (0) to its end (1).
fn belly(c: &Car, t: f32) -> (f32, f32) {
    let t = t.min(0.999);
    let foot = c.foot + 1.3;
    let edge = c.belt + 0.5;
    let k = ((t - 0.56) / 0.44).max(0.0);
    let low = foot + (edge - foot) * (1.0 - (1.0 - k * k * k).max(0.0).cbrt());
    (low, c.belt - 1.7 + 2.2 * t.powi(3))
}

fn paint_curved(p: &mut Canvas, c: &Car) {
    p.all(&[ROOF], |d, s| d.canvas(s, [172, 168, 156]));
    p.all(&[EDGE], |d, s| d.painted(s, BLACK));
    p.all(&[SOLE], |d, s| {
        d.paint(s);
        d.light(0.8);
    });
    p.all(&[LEAF], |d, s| d.painted(s, UPPER));
    let w = p.lay(&[WALL]);
    p.all(&[WALL], |d, s| {
        d.paint(s);
        d.light(1.12);
    });
    let room = |a: f32| c.rooms.iter().map(|x| a - x).min_by(|p, q| p.abs().total_cmp(&q.abs())).unwrap_or(0.0);
    let soft = p.texel();
    p.over(&w, [[-c.body - 1.0, c.body + 1.0], [0.0, 60.0]], |d, s, a, b| {
        let off = room(a);
        let t = (off / c.room).abs();
        let (low, high) = belly(c, t);
        // the slope, so that a line is as wide where it climbs
        let steep = |f: &dyn Fn(f32) -> f32| {
            let e = 0.02;
            (((f((t + e).min(1.0)) - f((t - e).max(0.0))) / (2.0 * e * c.room)).powi(2) + 1.0).sqrt()
        };
        let (k_low, k_high) = (steep(&|t| belly(c, t).0), steep(&|t| belly(c, t).1));
        let (from_low, from_high) = ((b - low) / k_low, (b - high) / k_high);
        let up = ramp(from_high, -soft * 0.5, soft * 0.5);
        if up > 0.0 {
            let (high, body) = (d.high, d.body);
            let mut dark = Dab::default();
            dark.painted(s, UPPER);
            dark.mirror *= 1.5;
            if up > 0.5 {
                *d = dark;
                d.high = high;
            } else {
                d.body = body * (1.0 - up);
                d.rgb += dark.rgb * up;
            }
        }
        if from_low < 0.0 {
            // the corner between two panels: darker, with leaves painted on it
            d.light(0.72);
            let (x, y) = (c.room - off.abs(), b - c.foot - 1.0);
            let r = (x * 0.9).hypot(y * 0.45);
            let leaf = (((x * 2.6).sin() * 0.7 + (y * 2.1 - x * 1.4).sin()) * 0.5 + 0.5) * ramp(r, 3.4, 1.0) * ramp(from_low, -0.3, -0.8);
            d.mix([176, 88, 50], ramp(leaf, 0.42, 0.6) * 0.85);
        }
        // the panels swell a little
        d.high += 0.5 * (1.0 - t * t);
        for (off, wide) in [(from_low, 0.17), (from_high, 0.12)] {
            let on = ((wide - off.abs()) / soft + 0.5).clamp(0.0, 1.0);
            d.high += 0.2 * ramp(off.abs(), 0.36, 0.16);
            d.mix(GOLD, on * (0.7 + 0.3 * ramp(NOISE.rough(a * 0.6, b * 0.6), 0.25, 0.5)));
            d.light(1.0 - 0.35 * ramp((off + 0.42).abs(), 0.24, 0.05));
        }
    });
    // where one compartment meets the next
    for x in c.rooms.iter().map(|x| x + c.room).chain([-c.body]).filter(|x| x.abs() < c.body - 0.5) {
        batten(p, &w, [[x - 0.16, x + 0.16], [c.belt, c.eave]], 0.2);
    }
    if c.kind == Kind::Curved {
        for (i, &x) in c.rooms.iter().enumerate() {
            // the door: a joint around it, mouldings beside, louvres over the window
            let top = c.eave - 0.9;
            for by in [-4.1, 4.1] {
                p.joint(&w, [x + by, c.foot + 1.5], [x + by, top], 0.16);
                batten(p, &w, [[x + by * 1.09 - 0.14, x + by * 1.09 + 0.14], [c.foot + 1.6, top]], 0.18);
            }
            p.joint(&w, [x - 4.1, top], [x + 4.1, top], 0.16);
            louvres(p, &w, around(x, (c.belt + 11.9 + top) * 0.5, 7.0, (top - c.belt - 12.3).max(1.0)));
            // hinges
            for z in [c.foot + 3.2, c.belt - 2.8, c.belt + 8.6] {
                let hinge = around(x + 4.4, z, 0.6, 1.0);
                p.raise(&w, hinge, 0.3, 0.1);
                p.over(&w, hinge, |d, _, a, b| d.mix(BLACK, cover(hinge, a, b, 0.1)));
            }
            let first = i > 0 && i + 1 < c.rooms.len();
            // the class on a plate under the window
            let plate = around(x, c.belt + 1.35, 6.8, 2.2);
            p.over(&w, plate, |d, s, a, b| {
                if cover(plate, a, b, 0.1) > 0.5 {
                    let high = d.high;
                    d.paint(s);
                    d.high = high;
                }
            });
            frame(p, &w, plate, GOLD);
            sign_at(p, &w, [x, c.belt + 1.35], 1.5, 0.9, if first { "1" } else { "2" }, [GOLD, BLACK]);
            if first {
                garter(p, &w, [x + 0.1, c.belt - 4.9], if i == c.rooms.len() / 2 { "27" } else { "I" });
            }
        }
        for v in &c.windows {
            let [[x0, x1], [z0, z1]] = v.area;
            if v.round == 0.0 {
                frame(p, &w, [[x0 - 0.3, x1 + 0.3], [z0 - 0.3, z1 + 0.3]], GOLD);
            }
        }
    } else {
        let [[x0, x1], [_, z1]] = c.doors[0];
        for x in [x0 - 0.35, x1 + 0.35] {
            batten(p, &w, [[x - 0.3, x + 0.3], [c.foot + 1.2, z1 + 0.6]], 0.26);
        }
        batten(p, &w, [[x0 - 0.6, x1 + 0.6], [z1 + 0.1, z1 + 0.7]], 0.26);
        for v in &c.windows {
            let [[x0, x1], [z0, z1]] = v.area;
            frame(p, &w, [[x0 - 0.3, x1 + 0.3], [z0 - 0.3, z1 + 0.3]], GOLD);
            let x = (x0 + x1) * 0.5;
            // two lines divide the wall as on the end
            for by in [-6.6, 6.6] {
                batten(p, &w, [[x + by - 0.13, x + by + 0.13], [c.foot + 1.6, c.eave]], 0.16);
            }
        }
        for &x in c.rooms.iter().filter(|x| x.abs() > 1.0) {
            sign_at(p, &w, [x, c.belt - 4.4], 2.6, 0.9, "POST", [GOLD, BLACK]);
        }
        let d = p.lay(&[DOOR]);
        double_door(p, &d, c, c.doors[0]);
    }
    let e = p.lay(&[END]);
    p.all(&[END], |d, s| {
        d.paint(s);
        if s.at.z > c.belt {
            d.painted(s, UPPER);
            d.mirror *= 1.5;
        }
    });
    line(p, &e, [[-15.0, 15.0], [c.belt - 0.14, c.belt + 0.14]], GOLD);
    for y in [-4.9, 4.9] {
        batten(p, &e, [[y - 0.16, y + 0.16], [c.foot, c.top]], 0.18);
        line(p, &e, [[y - 0.08, y + 0.08], [c.foot, c.top]], GOLD);
    }
    let s = p.lay(&[SOLE]);
    bolts(p, &s, c);
    let r = p.lay_by(&[ROOF], |s| [s.at.x, s.at.y]);
    seams(p, &r, c, 6.4);
}

/// Bolts along the beams of the frame.
fn bolts(p: &mut Canvas, lay: &crate::bake::Lay, c: &Car) {
    if p.part() != SOLE {
        return;
    }
    let n = (c.half / 5.0) as i32 * 2;
    for (k, x) in row(n, c.half * 1.8 / n as f32).into_iter().enumerate() {
        p.rivets(lay, [x, if k % 2 == 0 { 11.0 } else { 12.2 }], [x, if k % 2 == 0 { 11.0 } else { 12.2 }], 1.0, 0.36);
    }
}

/// A thin frame of a colour just inside the border of an area.
fn frame(p: &mut Canvas, lay: &crate::bake::Lay, [[a0, a1], [b0, b1]]: Area, colour: Rgb) {
    let t = 0.2;
    for area in [[[a0, a1], [b0, b0 + t]], [[a0, a1], [b1 - t, b1]], [[a0, a0 + t], [b0, b1]], [[a1 - t, a1], [b0, b1]]] {
        line(p, lay, area, colour);
    }
}

/// Slats that let in air but no rain.
fn louvres(p: &mut Canvas, lay: &crate::bake::Lay, area: Area) {
    p.over(lay, area, |d, s, a, b| {
        if cover(area, a, b, 0.1) > 0.5 {
            d.painted(s, TEAK);
            let t = ((b - area[1][0]) / 0.62).fract();
            d.high += 0.3 * (1.0 - t) - 0.2;
            d.light(1.15 - 0.75 * t);
        }
    });
}

/// A belt around a number, as on a coat of arms.
fn garter(p: &mut Canvas, lay: &crate::bake::Lay, [x, z]: [f32; 2], text: &str) {
    p.over(lay, around(x, z, 5.6, 6.4), |d, _, a, b| {
        let r = ((a - x) / 0.92).hypot(b - z);
        let soft = 0.1;
        d.mix(BLACK, ramp(r, 2.3 + soft, 2.3 - soft));
        d.mix(GOLD, ramp((r - 2.25).abs(), 0.16 + soft, 0.16 - soft));
        d.mix(GOLD, ramp((r - 1.45).abs(), 0.08 + soft, 0.08 - soft));
        let tail = cover(around(x + 0.3, z - 2.6, 0.8, 1.6), a, b, 0.1);
        d.mix(GOLD, tail * 0.8);
    });
    sign_at(p, lay, [x, z], 1.5, 0.85, text, [GOLD, BLACK]);
}

/// Panels and hinges of a door with two leaves.
fn double_door(p: &mut Canvas, d: &crate::bake::Lay, c: &Car, [[x0, x1], [z0, z1]]: Area) {
    if p.part() != DOOR {
        return;
    }
    let curved = c.curved();
    p.over(d, [[x0 - 1.0, x1 + 1.0], [z0 - 1.0, z1 + 1.0]], |d, s, _, b| {
        d.paint(s);
        if curved && b > c.belt {
            d.painted(s, UPPER);
        }
    });
    let mid = (x0 + x1) * 0.5;
    for t in [-1.0, 1.0] {
        let x = mid + t * (x1 - x0) * 0.25;
        let wide = (x1 - x0) * 0.5 - 1.5;
        for [b0, b1] in [[z0 + 0.8, c.belt - 0.5], [c.belt + 0.5, z1 - 0.8]] {
            let area = [[x - wide * 0.5, x + wide * 0.5], [b0, b1]];
            p.raise(d, area, -0.24, 0.2);
            frame(p, d, area, if curved { GOLD } else { [166, 134, 84] });
        }
        for z in [z0 + 2.4, z1 - 2.4] {
            let hinge = around(mid + t * ((x1 - x0) * 0.5 - 0.9), z, 1.6, 0.6);
            p.raise(d, hinge, 0.3, 0.1);
            p.over(d, hinge, |d, _, a, b| d.mix(BLACK, cover(hinge, a, b, 0.1)));
        }
    }
}

fn paint_plain(p: &mut Canvas, c: &Car) {
    const BEAD: Rgb = [178, 138, 74];
    p.all(&[ROOF], |d, s| d.canvas(s, [152, 150, 143]));
    p.all(&[EDGE], |d, s| d.painted(s, [70, 60, 50]));
    p.all(&[SOLE], |d, s| d.painted(s, BLACK));
    p.all(&[WALL, LEAF, END], |d, s| {
        d.paint(s);
        // varnished wood: long grain, each board its own tone
        let [a, b] = s.flat;
        let k = (b / 5.0).floor();
        let grain = NOISE.at(a * 0.35 + k * 9.0, b * 5.5) * 0.6 + NOISE.at(a * 0.9, b * 12.0) * 0.4;
        d.light(1.02 + 0.5 * (grain - 0.4));
        d.mirror *= 1.6;
        d.shine *= 1.25;
    });
    let w = p.lay(&[WALL]);
    let every = [-c.body, c.body];
    let (belt, mid) = (c.belt, (c.foot + c.belt) * 0.5 - 0.6);
    // under the windows, across the wall and at its foot
    for (z, high, light) in [(belt + 0.35, 0.5, true), (belt - 3.6, 0.36, true), (mid - 1.4, 0.36, false), (c.eave - 0.5, 0.5, false)] {
        batten(p, &w, [every, [z - high * 0.5, z + high * 0.5]], 0.24);
        if light {
            line(p, &w, [every, [z - 0.07, z + 0.07]], BEAD);
        }
    }
    // between the two lines and around the windows the wood is darker
    let band = [every, [belt - 3.4, belt + 0.1]];
    p.over(&w, band, |d, _, a, b| d.light(1.0 - 0.22 * cover(band, a, b, 0.1)));
    let upper = [every, [belt + 0.6, c.eave]];
    p.over(&w, upper, |d, _, a, b| d.light(1.0 + 0.08 * cover(upper, a, b, 0.1)));
    if c.kind == Kind::Plain {
        for (i, &x) in c.rooms.iter().enumerate() {
            let top = c.eave - 0.8;
            for by in [-3.55, 3.55] {
                p.joint(&w, [x + by, c.foot + 0.9], [x + by, top], 0.18);
                let post = [[x + by * 1.13 - 0.2, x + by * 1.13 + 0.2], [c.foot + 0.7, top]];
                batten(p, &w, post, 0.26);
                line(p, &w, [[x + by * 1.13 - 0.08, x + by * 1.13 + 0.08], [c.foot + 0.7, top]], BEAD);
            }
            // a round hood over the window of the door lets the air in
            let z = belt + 10.4;
            let hood = |a: f32, b: f32| ((a - x) / 3.0).hypot(((b - z) / 2.4).max(0.0));
            p.over(&w, [[x - 3.2, x + 3.2], [z, z + 2.8]], |d, s, a, b| {
                let r = hood(a, b);
                if r < 1.0 && b > z {
                    d.painted(s, TEAK);
                    d.high += 0.7 * (1.0 - r * r).sqrt();
                    d.light(0.75 + 0.5 * ramp(b, z, z + 2.4));
                }
                d.light(1.0 - 0.4 * ramp((r - 1.06).abs(), 0.07, 0.02));
            });
            // small panes over the others
            for s in [-1.0, 1.0] {
                let area = around(x + s * 6.1, belt + 11.3, 4.0, 1.5);
                p.over(&w, area, |d, _, a, b| {
                    let on = cover(area, a, b, 0.1);
                    d.mix([28, 34, 38], on);
                    d.mirror += 60.0 * on;
                    d.high -= 0.4 * on;
                });
                frame(p, &w, [[area[0][0] - 0.3, area[0][1] + 0.3], [area[1][0] - 0.3, area[1][1] + 0.3]], BEAD);
            }
            for z in [c.foot + 2.6, belt - 1.8, belt + 8.0] {
                let hinge = around(x - 3.8, z, 0.6, 1.1);
                p.raise(&w, hinge, 0.34, 0.1);
                p.over(&w, hinge, |d, _, a, b| d.mix(BLACK, cover(hinge, a, b, 0.1)));
            }
            let class = if i == 0 || i + 1 == c.rooms.len() { "2" } else { "1" };
            sign_at(p, &w, [x, belt - 1.7], 2.3, 0.9, class, [GOLD, BLACK]);
        }
        for v in &c.windows {
            let [[x0, x1], [z0, z1]] = v.area;
            frame(p, &w, [[x0 - 0.28, x1 + 0.28], [z0 - 0.28, z1 + 0.28]], BEAD);
        }
        for s in [-1.0, 1.0] {
            sign_at(p, &w, [s * (c.body - 3.4), belt - 1.7], 1.3, 0.8, "184", [GOLD, BLACK]);
        }
    } else {
        // panels between posts
        for x in c.rooms.iter().map(|x| x + c.room).chain([-c.body + 0.4]) {
            let x = x.min(c.body - 0.4);
            batten(p, &w, [[x - 0.3, x + 0.3], [c.foot, c.eave]], 0.26);
            line(p, &w, [[x - 0.07, x + 0.07], [c.foot, c.eave]], BEAD);
        }
        let z = belt + 4.4;
        batten(p, &w, [every, [z - 0.2, z + 0.2]], 0.24);
        for v in &c.windows {
            let [[x0, x1], [z0, z1]] = v.area;
            frame(p, &w, [[x0 - 0.3, x1 + 0.3], [z0 - 0.3, z1 + 0.3]], BEAD);
        }
        sign_at(p, &w, [0.0, belt + 2.4], 2.6, 1.0, "POST", [GOLD, BLACK]);
        sign_at(p, &w, [0.0, belt - 1.65], 1.5, 0.9, "61", [GOLD, BLACK]);
        let d = p.lay(&[DOOR]);
        for &area in &c.doors {
            double_door(p, &d, c, area);
            for x in [area[0][0] - 0.4, area[0][1] + 0.4] {
                batten(p, &w, [[x - 0.32, x + 0.32], [c.foot + 0.6, area[1][1] + 0.5]], 0.3);
            }
        }
    }
    p.runs(&w, [every, [c.foot + 0.6, belt - 0.5]], GRIME, 0.26, 5.0);
    p.runs(&w, [every, [c.foot, c.foot + 5.0]], RUST, 0.12, 9.0);
    let e = p.lay(&[END]);
    for y in [-9.6, -3.2, 3.2, 9.6] {
        batten(p, &e, [[y - 0.2, y + 0.2], [c.foot, c.top]], 0.24);
    }
    batten(p, &e, [[-15.5, 15.5], [belt - 0.2, belt + 0.2]], 0.24);
    let s = p.lay(&[SOLE]);
    bolts(p, &s, c);
    let r = p.lay_by(&[ROOF], |s| [s.at.x, s.at.y]);
    seams(p, &r, c, 7.0);
}

/// The picture of the glass: six windows of coaches and two of mail cars side by side.
pub const GLASS: [usize; 2] = [1024, 256];
const SLOT: [f32; 2] = [128.0, 256.0];

fn glass(c: &Car) -> Mesh {
    let mut m = Mesh::default();
    let on = |k: usize, a: f32, b: f32| {
        let [w, h] = SLOT;
        [(k as f32 * w + 3.0 + a * (w - 6.0)) / GLASS[0] as f32, (3.0 + (1.0 - b) * (h - 6.0)) / GLASS[1] as f32]
    };
    for v in &c.windows {
        let [[x0, x1], [z0, z1]] = pane_of(v);
        let mut outline = vec![(x0, z0), (x1, z0), (x1, z1), (x0, z1)];
        if v.round != 0.0 {
            let r = ROUND - v.sash;
            let middle = (if v.round > 0.0 { x1 - r } else { x0 + r }, z0 + r);
            let arc = (0..=4).map(|k| {
                let (s, co) = (k as f32 / 4.0 * std::f32::consts::FRAC_PI_2).sin_cos();
                (middle.0 + v.round * s * r, middle.1 - co * r)
            });
            let arc: Vec<_> = if v.round > 0.0 { arc.collect() } else { arc.rev().collect() };
            let at = usize::from(v.round > 0.0);
            outline.splice(at..=at, arc);
        }
        for s in [-1.0, 1.0] {
            let points: Vec<Vec3> = outline.iter().map(|&(x, z)| vec3(x, s * (c.side - DEEP + 0.14), z)).collect();
            // a narrow window shows the middle of the picture: nobody is squeezed
            let part = ((x1 - x0) / (z1 - z0) / 0.8).min(1.0);
            m.face(&points, Vec3::Y * s, |p| {
                let a = 0.5 + ((p.x - x0) / (x1 - x0) - 0.5) * part;
                on(v.look, if s < 0.0 { a } else { 1.0 - a }, (p.z - z0) / (z1 - z0))
            });
        }
    }
    m
}

/// The glass of an empty car and that of a full one with its lamps on, RGBA8.
pub fn glass_pictures() -> [Vec<u8>; 2] {
    [false, true].map(|full| {
        let texel = |i: usize| {
            let (x, y) = ((i % GLASS[0]) as f32 + 0.5, (i / GLASS[0]) as f32 + 0.5);
            let [w, h] = SLOT;
            let k = (x / w) as usize;
            let inner = |v: f32, long: f32| ((v - 3.0) / (long - 6.0)).clamp(0.0, 1.0);
            let c = view(k, inner(x - k as f32 * w, w), inner(y, h), full);
            c.map(|v| v.min(255.0) as u8).into_iter().chain([255]).collect::<Vec<_>>()
        };
        (0..GLASS[0] * GLASS[1]).flat_map(texel).collect()
    })
}

/// Half a head, for the height of a window.
const FACE: f32 = 0.084;

/// The seats in each window of a coach: where a head is, which way it looks, and who sits there: how
/// high, how big, what is on the head and which coat.
type Seat = (f32, f32, Option<(f32, f32, Who, usize)>);
const SEATS: [&[Seat]; 6] = [
    &[(0.4, 1.0, Some((0.5, 1.0, Who::Tall, 5)))],
    &[(0.2, 1.0, Some((0.53, 0.95, Who::Bonnet, 1))), (0.62, -1.0, Some((0.49, 1.0, Who::Tall, 0)))],
    &[(0.46, -1.0, Some((0.51, 0.96, Who::Bonnet, 4)))],
    &[(0.2, 1.0, Some((0.49, 1.0, Who::Bare, 3))), (0.63, -1.0, Some((0.62, 0.78, Who::Cap, 2)))],
    &[(0.46, 1.0, Some((0.5, 1.0, Who::Cap, 5)))],
    &[(0.5, -1.0, None)],
];

/// What one sees in a window at `a` to the right and `b` down. It is about 60 centimetres wide.
fn view(k: usize, a: f32, b: f32, full: bool) -> Light {
    const SOFT: f32 = 0.014;
    // inside a rounded box: 1, outside: 0. All in heights of the window, which is 0.8 as wide.
    let x = a * 0.8;
    let shape = |cx: f32, cy: f32, w: f32, h: f32, r: f32| {
        let (dx, dy) = ((x - cx).abs() - w + r, (b - cy).abs() - h + r);
        ramp(dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r, SOFT, -SOFT)
    };
    let mail = k > 5;
    // one oil lamp under the ceiling
    let lamp = [0.5, 0.2, 0.66, 0.34, 0.1, 0.44, 0.3, 0.6][k];
    let glow = (1.0 - ((x - lamp) * 0.9).hypot((b - 0.1) * 0.95)).clamp(0.0, 1.0);
    let board = 0.92 + 0.08 * ramp(((x * 9.0).fract() - 0.5).abs(), 0.48, 0.42);
    let mut c = if full {
        mix([96.0, 58.0, 28.0], [250.0, 206.0, 124.0], glow * glow * 1.1).map(|v| v * board)
    } else {
        [30.0, 30.0, 27.0].map(|v| v * (1.3 - 0.7 * b) * board)
    };
    let dark: Light = if full { [62.0, 36.0, 20.0] } else { [15.0, 15.0, 14.0] };
    if mail {
        // shelves with letters
        let (i, j) = ((x * 7.0).floor(), (b * 7.0).floor());
        let shelf = ramp(((x * 7.0).fract() - 0.5).abs(), 0.4, 0.46).max(ramp(((b * 7.0).fract() - 0.5).abs(), 0.38, 0.45));
        let has = NOISE.pick((i * 5.0 + j * 17.0) as usize + k * 40, 21);
        let paper = ramp((b * 7.0).fract(), 0.3 + 0.4 * has, 0.36 + 0.4 * has) * f32::from(u8::from(has > 0.3));
        if b < 0.72 {
            c = c.map(|v| v * 0.55);
            c = mix(c, if full { [226.0, 200.0, 150.0] } else { [62.0, 60.0, 54.0] }, paper * 0.75);
            c = mix(c, dark, shelf * 0.8);
        }
        if full {
            // sacks on the floor, and the man who sorts
            for (cx, r) in [(0.1, 0.16), (0.42, 0.13), (0.7, 0.17)] {
                c = mix(c, [150.0, 118.0, 76.0], shape(cx, 1.02, r, 0.2, 0.1));
                c = mix(c, [96.0, 72.0, 44.0], shape(cx, 0.84, r * 0.3, 0.03, 0.02));
            }
            if k == 6 {
                c = rider_in(0.62, c, [(0.5 - x) / FACE, (b - 0.4) / FACE], Who::Cap, UNIFORM, Pose::Sorts);
            }
        }
    } else {
        // the window of the other side, the back of a bench
        let far = shape(0.4 + 0.3 * (NOISE.pick(k, 5) - 0.5), 0.36, 0.2, 0.24, 0.02);
        c = if full { mix(c, [120.0, 108.0, 84.0], far * 0.35) } else { mix(c, [92.0, 104.0, 104.0], far * 0.7) };
        for &(cx, face, who) in SEATS[k] {
            let at = |cy: f32, size: f32| [(x - cx) / (FACE * size) * face, (b - cy) / (FACE * size)];
            c = seat(c, at(0.5, 1.0), 2.1, if full { [110.0, 52.0, 36.0] } else { [34.0, 27.0, 25.0] });
            if let Some((cy, size, who, coat)) = who.filter(|_| full) {
                c = rider_in(0.62, c, at(cy, size), who, coat, Pose::Sits);
            }
        }
    }
    if !full && matches!(k, 1 | 4) {
        // a curtain drawn to the side
        let to = if k == 1 { x } else { 0.8 - x };
        let fold = 0.7 + 0.3 * (x * 70.0).sin();
        c = mix(c, [104.0 * fold, 34.0 * fold, 30.0 * fold], ramp(to, 0.24 + 0.04 * b, 0.22 + 0.04 * b) * 0.85);
    }
    // the shade of the sash and the sky in old, uneven glass
    let edge = x.min(0.8 - x).min(b).min(1.0 - b);
    c = c.map(|v| v * (0.5 + 0.5 * ramp(edge, 0.0, 0.07)));
    let across = x + b * 0.5 + 0.05 * (b * 9.0 + k as f32).sin();
    let sheen = ramp((across - 0.55).abs(), 0.2, 0.04) * 0.5 + ramp((across - 0.95).abs(), 0.07, 0.02) * 0.4;
    // (lamps are seen from afar by day)
    let c = if full { c.map(|v| v * 1.18) } else { c };
    mix(c, [172.0, 186.0, 196.0], sheen * if full { 0.1 } else { 0.2 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    /// From hookup to hookup, short and long.
    const LENGTHS: [f32; 2] = [82.4, 139.5];
    const TOPS: [f32; 4] = [40.93, 42.79, 44.65, 46.51];

    #[test]
    fn every_body_is_closed_and_within_its_length() {
        for kind in [Kind::Coach, Kind::Baggage, Kind::Curved, Kind::CurvedMail, Kind::Plain, Kind::PlainMail] {
            for (length, top) in LENGTHS.into_iter().flat_map(|l| TOPS.map(|t| (l, t))) {
                let c = Car::new(kind, length, top);
                for m in [shell(&c), running(&c), leaves(&c)].into_iter().filter(|m| !m.triangles.is_empty()) {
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
    fn windows_keep_their_size_on_a_longer_and_a_higher_car() {
        for kind in [Kind::Coach, Kind::Baggage, Kind::Curved, Kind::CurvedMail, Kind::Plain, Kind::PlainMail] {
            let sizes = |length: f32, top: f32| {
                let c = Car::new(kind, length, top);
                let all = c.windows.iter().map(|w| w.area).chain(c.doors.iter().copied());
                // no two of them touch and none reaches into the roof
                let areas: Vec<Area> = all.collect();
                for (i, a) in areas.iter().enumerate() {
                    assert!(
                        a[0][0] > -c.body && a[0][1] < c.body && a[1][0] > c.foot && a[1][1] < c.eave - 0.3,
                        "{kind:?} {a:?} {}",
                        c.eave
                    );
                    assert!(areas[..i].iter().all(|b| a[0][0] > b[0][1] || a[0][1] < b[0][0]), "{kind:?}");
                }
                let mut sizes: Vec<[i32; 2]> = c.windows.iter().map(|w| w.area.map(|r| ((r[1] - r[0]) * 100.0).round() as i32)).collect();
                sizes.sort_unstable();
                let count = sizes.len();
                sizes.dedup();
                (sizes, count)
            };
            let (short, few) = sizes(82.4, TOPS[0]);
            let (long, many) = sizes(139.5, TOPS[3]);
            assert_eq!(short, long, "{kind:?}");
            assert!(many > few, "{kind:?}");
        }
    }

    #[test]
    fn no_car_has_too_many_triangles() {
        for kind in [Kind::Coach, Kind::Baggage, Kind::Curved, Kind::CurvedMail, Kind::Plain, Kind::PlainMail] {
            for length in LENGTHS {
                let (b, p) = (build(kind, length, TOPS[1]), places(kind, length, TOPS[1]));
                let [body, frame, wheels, doors, glass] = std::array::from_fn(|k| b.meshes[k].triangles.len());
                let gear = frame + wheels * p.axles.len();
                let all = body + glass * 2 + doors + gear;
                assert!(all < 6500 && gear < 3300, "{kind:?} {length}: {all}, of these {gear} below");
            }
        }
    }
}
