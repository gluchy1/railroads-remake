//! The European express coach of riveted steel, 1925 to 1950, and its luggage and mail van: doors set
//! back at the ends, wide windows of compartments, a belt rail under them, bellows and buffers. The van
//! has sliding doors and a look-out for the guard on its roof. X runs along the car, Y to its left, Z up
//! from the rails; 13 units are a metre.
use crate::bake::shapes::{bar, block, bogies, both, drum, grab, loft, plate, turned, wall};
use crate::bake::stuff::{DUST, GRIME, NOISE, RUST, SOOT, ramp};
use crate::bake::{Area, Built, Canvas, Dab, Plan, Share, Wear, alike, around, bake, cover, mark};
use crate::coach_gear::{self as gear, FLOOR, Frame, HANDLE, HOSE, PLATE, RAIL, STEP, turn};
use crate::coach_glass::{self as glass, Look, Pane};
use crate::raise::Raise;
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

const WALL: u8 = 1;
/// What is seen in the openings of the wall: sashes and doors.
const LEAF: u8 = 2;
const RIM: u8 = 3;
const ROOF: u8 = 4;
const GUTTER: u8 = 5;
const END: u8 = 6;
const UNDER: u8 = 7;
const VENT: u8 = 8;
const LAMP: u8 = 9;
/// The look-out on the roof of a van, and its own roof.
const TOWER: u8 = 10;
const HAT: u8 = 11;
/// The doors of a van, and the rails they hang on.
const DOOR: u8 = 12;
const TRACK: u8 = 13;
/// Where the side turns in to an end door.
const TURN: u8 = 14;

const SIDE: f32 = 17.6;
const EAVE: f32 = 38.4;
/// How deep glass and doors lie in the wall.
const DEEP: f32 = 0.95;
/// How far back the doors at the ends are, and how long the place before them is.
const BACK: f32 = 1.7;
const PORCH: f32 = 7.6;
const PITCH: f32 = 13.8;
const WINDOW: [f32; 3] = [10.4, 10.6, 29.7];
const WASHROOM: f32 = 4.4;
const BARRED: [f32; 3] = [6.2, 6.4, 30.6];
/// Half a sliding door of a van, its foot and its top.
const WIDE: f32 = 8.8;
const HIGH: [f32; 2] = [13.5, 36.2];
const BELT: f32 = 23.4;
/// Half the look-out along and across the car, its foot and its top.
const TOWER_SIZE: [f32; 4] = [6.2, 8.4, 44.4, 49.0];

struct Car {
    f: Frame,
    raise: Raise,
    mail: bool,
    /// Where the places before the end doors begin.
    porch: f32,
    /// On the right side of the car; on the left one they are the other way round.
    windows: Vec<f32>,
    washrooms: Vec<f32>,
    doors: Vec<f32>,
    vents: Vec<f32>,
}

impl Car {
    fn new(length: f32, raise: Raise, mail: bool) -> Self {
        let f = Frame::new(length, if mail { 3 } else { 2 });
        let porch = f.body - PORCH;
        let n = ((2.0 * porch - 16.0) / PITCH).floor().max(2.0) as i32;
        let bays: Vec<f32> = (0..n).map(|i| (i as f32 - (n - 1) as f32 * 0.5) * PITCH).collect();
        let long = f.body > 54.0;
        let (windows, doors, vents) = match (mail, long) {
            (false, _) => (bays.clone(), Vec::new(), bays.clone()),
            (true, false) => (vec![-27.5, -14.5, 27.5], vec![7.5], vec![-27.5, -13.8, 13.8, 27.5]),
            (true, true) => (vec![-48.5, -34.5, -21.0, 49.0], vec![0.0, 28.0], vec![-48.3, -34.5, -20.7, 20.7, 34.5, 48.3]),
        };
        let edge = bays[bays.len() - 1] + WINDOW[0] * 0.5;
        let washrooms = if mail { Vec::new() } else { [-1.0, 1.0].map(|s| s * (porch - (porch - edge) * 0.34)).to_vec() };
        Self { f, raise, mail, porch, windows, washrooms, doors, vents }
    }

    /// Where a height of the lowest car lies on this one.
    fn z(&self, z: f32) -> f32 {
        self.raise.up(z)
    }

    fn sash(&self) -> [f32; 3] {
        if self.mail { BARRED } else { WINDOW }
    }

    /// The openings for glass on the right side.
    fn windows(&self) -> Vec<Area> {
        let [w, h, z] = self.sash();
        let main = self.windows.iter().map(|&x| around(x, self.z(z), w + 0.8, h + 0.8));
        main.chain(self.washrooms.iter().map(|&x| around(x, self.z(z), WASHROOM + 0.8, h + 0.8))).collect()
    }

    fn doors(&self) -> Vec<Area> {
        self.doors.iter().map(|x| [[x - WIDE, x + WIDE], [HIGH[0], self.z(HIGH[1])]]).collect()
    }

    /// The door at an end.
    fn way_in(&self, t: f32) -> Area {
        let x = t * self.door_x();
        [[x - 2.8, x + 2.8], [13.2, self.z(36.7)]]
    }

    fn door_x(&self) -> f32 {
        self.f.body - 3.7
    }
}

fn shell(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let eave = c.z(EAVE);
    let body = c.f.body;
    gear::core(m, c.porch, SIDE - DEEP + 0.05, [FLOOR, eave], &c.doors(), [END, UNDER]);
    for t in [-1.0, 1.0] {
        // (its sides are behind sheets, its underside is dark enough)
        let size = vec3(body - c.porch, (SIDE - BACK - 0.55) * 2.0, eave - FLOOR);
        block(m, vec3(t * (c.porch + body) * 0.5, 0.0, (FLOOR + eave) * 0.5), size, mark(END));
    }
    for s in [-1.0, 1.0] {
        let windows: Vec<Area> = c.windows().into_iter().map(|a| turn(a, s)).collect();
        let doors = c.doors().into_iter().map(|a| turn(a, s));
        let holes: Vec<Area> = windows.iter().copied().chain(doors).collect();
        wall(m, s, [SIDE, DEEP], [[-c.porch, c.porch], [FLOOR, eave]], &holes, mark(WALL), mark(RIM));
        for a in windows {
            behind(m, a, s, SIDE - DEEP);
        }
        for t in [-1.0, 1.0] {
            let xs = if t > 0.0 { [c.porch, body] } else { [-body, -c.porch] };
            let door = c.way_in(t);
            wall(m, s, [SIDE - BACK, 0.6], [xs, [FLOOR, eave]], &[door], mark(WALL), mark(RIM));
            behind(m, door, s, SIDE - BACK - 0.6);
            // the side turns in to the door
            let at = |x: f32, y: f32| vec3(t * x, s * y, FLOOR);
            let outline =
                [at(c.porch, SIDE - BACK - 0.3), at(c.porch, SIDE), at(c.porch + 0.5, SIDE - 0.3), at(c.porch + 1.0, SIDE - BACK - 0.3)];
            plate(m, &outline, Vec3::Z * (eave - FLOOR), mark(UNDER), mark(TURN));
            entrance(m, c, s, t);
        }
    }
    roof(m, c);
    ends(m, c);
    if c.mail {
        van(m, c);
    }
    gear::build(m, &c.f);
    mesh
}

/// What closes an opening.
fn behind(m: &mut Mesh, [[x0, x1], [z0, z1]]: Area, s: f32, y: f32) {
    let size = vec3(x1 - x0 + 0.2, 0.4, z1 - z0 + 0.2);
    block(m, vec3((x0 + x1) * 0.5, s * (y - 0.1), (z0 + z1) * 0.5), size, alike(LEAF));
}

fn roof(m: &mut Mesh, c: &Car) {
    let half = [(18.25, 38.05), (18.3, 38.85), (17.8, 40.2), (16.5, 41.8), (14.0, 43.55), (10.4, 44.95), (5.6, 45.9), (0.0, 46.25)];
    let outline = both(&half.map(|(y, z)| (y, c.z(z))));
    let n = outline.len();
    let part = |i: usize| match i {
        _ if i == 0 || i == n - 2 => mark(GUTTER),
        _ if i == n - 1 => mark(UNDER),
        _ => mark(ROOF),
    };
    let b = c.f.body;
    loft(m, [-b, b], [&outline, &outline], |i| (2..=n - 3).contains(&i), part, mark(END));
    // it goes on over the bellows, a thin sheet
    for s in [-1.0, 1.0] {
        for w in outline[1..n - 1].windows(2) {
            let inner = |(y, z): (f32, f32)| (y * 0.965, z - 0.6);
            let at = |(y, z): (f32, f32)| vec3(s * (b - 0.05), y, z);
            plate(m, &[at(w[0]), at(w[1]), at(inner(w[1])), at(inner(w[0]))], Vec3::X * s * 1.5, mark(HAT), mark(HAT));
        }
    }
    for &x in &c.vents {
        let rings = [(0.0, 0.0), (0.0, 1.0), (0.75, 0.95), (0.75, 1.75), (1.8, 0.0)];
        turned(m, vec3(x, 0.0, c.z(46.1)), Vec3::Z, &rings, 7, |_| alike(VENT));
    }
}

/// Steps, rails and hinges at a door.
fn entrance(m: &mut Mesh, c: &Car, s: f32, t: f32) {
    let x = t * c.door_x();
    gear::steps(m, x, s, 6.4);
    let z = c.z(22.5) - 1.6;
    grab(m, vec3(t * (c.porch - 0.7), s * SIDE, z), Vec3::Z, Vec3::Y * s, [13.0, 1.0], 0.24, alike(HANDLE));
    grab(m, vec3(t * (c.f.body - 0.45), s * (SIDE - BACK), z), Vec3::Z, Vec3::Y * s, [13.0, 1.0], 0.24, alike(HANDLE));
    // the handle
    let at = |x: f32, y: f32, z: f32| vec3(t * x, s * (SIDE - BACK - 0.6 + y), z);
    let (hand, high) = (c.door_x() + 2.1, c.z(21.9));
    bar(m, at(hand, 0.0, high), at(hand, 0.7, high), Vec3::Z, [0.4, 0.4], alike(HANDLE));
    bar(m, at(hand + 0.1, 0.65, high), at(hand - 1.3, 0.65, high + 0.25), Vec3::Z, [0.3, 0.35], alike(HANDLE));
    block(m, vec3(x, s * (SIDE - BACK), 12.95), vec3(5.8, 1.0, 0.45), alike(STEP));
}

fn ends(m: &mut Mesh, c: &Car) {
    let top = c.z(37.6);
    let b = c.f.body;
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
        let face = c.f.half - 0.75;
        block(m, at((b + face) * 0.5, 0.0, 13.4), vec3(face - b, 10.0, 0.5), alike(PLATE));
        // folds of the bellows around the way through
        const FOLDS: usize = 3;
        let fold = (face - b) / FOLDS as f32;
        for k in 0..FOLDS {
            let (x0, x1) = (b + fold * k as f32, b + fold * (k + 1) as f32);
            let mid = (x0 + x1) * 0.5;
            for t in [-1.0, 1.0] {
                let ring = [at(x0, t * 6.4, 13.2), at(mid, t * 7.3, 13.2), at(x1, t * 6.4, 13.2), at(mid, t * 5.2, 13.2)];
                plate(m, &ring, Vec3::Z * (top - 13.2), alike(HOSE), alike(HOSE));
            }
            let v = |x: f32, z: f32| at(x, -7.3, z);
            let ring = [v(x0, top - 0.4), v(mid, top + 0.6), v(x1, top - 0.4), v(mid, top - 1.4)];
            plate(m, &ring, Vec3::Y * s * 14.6, alike(HOSE), alike(HOSE));
        }
        for t in [-1.0, 1.0] {
            block(m, at(face + 0.25, t * 6.3, (top + 12.8) * 0.5), vec3(0.5, 1.7, top + 0.6 - 12.8), alike(PLATE));
            // brackets for the lamps, the red glass of one, rails to climb by
            let lamp = at(b + 0.55, t * 13.2, c.z(24.6));
            block(m, lamp, vec3(1.1, 1.7, 2.1), alike(LAMP));
            drum(m, lamp + Vec3::X * s * 0.5, lamp + Vec3::X * s * 0.95, 0.68, 6, alike(LAMP));
            grab(m, at(b, t * 14.8, c.z(31.0)), Vec3::Z, Vec3::X * s, [8.0, 0.9], 0.2, alike(RAIL));
        }
        block(m, at(face + 0.25, 0.0, top - 0.3), vec3(0.48, 11.0, 1.7), alike(PLATE));
    }
}

/// What only the van has: its look-out, the rooms behind the doors, tracks and ledges.
fn van(m: &mut Mesh, c: &Car) {
    let [hx, hy, low, high] = TOWER_SIZE;
    let (low, high) = (c.z(low), c.z(high));
    block(m, vec3(0.0, 0.0, (low + high) * 0.5), vec3(hx * 2.0, hy * 2.0, high - low), mark(TOWER));
    let hat = [(hy + 0.6, -0.2), (hy + 0.65, 0.3), (6.6, 1.0), (3.6, 1.5), (0.0, 1.65)];
    let hat = both(&hat.map(|(y, z)| (y, high + z)));
    let n = hat.len();
    loft(m, [-hx - 0.7, hx + 0.7], [&hat, &hat], |i| (2..=n - 3).contains(&i), |_| mark(HAT), mark(HAT));
    for s in [-1.0, 1.0] {
        // a frame around the foot of it
        bar(m, vec3(-hx - 0.3, s * (hy + 0.1), low + 0.9), vec3(hx + 0.3, s * (hy + 0.1), low + 0.9), Vec3::Z, [0.7, 0.8], mark(GUTTER));
        for a in c.doors() {
            let [[x0, x1], [z0, z1]] = turn(a, s);
            let x = (x0 + x1) * 0.5;
            let at = |x: f32, y: f32, z: f32| vec3(x, s * y, z);
            gear::room(m, turn(a, s), s, SIDE - DEEP);
            // the track over the door, the ledge under it, steps
            bar(m, at(x0 - 3.6, SIDE + 0.2, z1 + 0.75), at(x1 + 3.6, SIDE + 0.2, z1 + 0.75), Vec3::Z, [0.8, 0.8], mark(TRACK));
            block(m, at(x, SIDE - 0.1, z0 - 0.35), vec3(WIDE * 2.0 + 1.0, 1.4, 0.5), mark(STEP));
            gear::steps(m, x, s, 9.0);
            for x in [x0 - 1.4, x1 + 1.4] {
                grab(m, at(x, SIDE, c.z(22.5) - 2.0), Vec3::Z, Vec3::Y * s, [9.0, 1.0], 0.24, alike(HANDLE));
            }
        }
    }
}

/// The doors of a van when they are shut.
fn leaves(c: &Car) -> Mesh {
    let mut m = Mesh::default();
    for s in [-1.0, 1.0] {
        for a in c.doors() {
            let [[x0, x1], [z0, z1]] = turn(a, s);
            let x = (x0 + x1) * 0.5;
            block(&mut m, vec3(x, s * (SIDE - 0.6), (z0 + z1) * 0.5), vec3(x1 - x0 - 0.04, 0.5, z1 - z0 - 0.04), mark(DOOR));
            for by in [-1.5, 1.5] {
                grab(&mut m, vec3(x + by, s * (SIDE - 0.35), c.z(22.5)), Vec3::Z, Vec3::Y * s, [3.6, 0.9], 0.24, alike(HANDLE));
            }
        }
    }
    m
}

/// All panes.
fn panes(c: &Car) -> Mesh {
    let mut m = Mesh::default();
    let [w, h, z] = c.sash();
    let y = SIDE - DEEP + 0.14;
    let last = c.windows.len() - 1;
    for s in [-1.0, 1.0] {
        let out = Vec3::Y * s;
        for (i, x) in c.windows.iter().enumerate() {
            // others sit on the other side
            let k = if s > 0.0 { i } else { last - i + 3 };
            let pane = if c.mail { Pane::Bars(k) } else { Pane::Room(k * 3 % glass::ROOMS) };
            glass::put(&mut m, vec3(-s * x, s * y, c.z(z)), out, [w, h], pane);
        }
        for x in &c.washrooms {
            glass::put(&mut m, vec3(-s * x, s * y, c.z(z)), out, [WASHROOM, h], Pane::Frosted);
        }
        for t in [-1.0, 1.0] {
            let at = vec3(t * c.door_x(), s * (SIDE - BACK - 0.6 + 0.14), c.z(29.4));
            glass::put(&mut m, at, out, [3.7, 10.2], Pane::Door);
        }
        glass::put(&mut m, vec3(s * (c.f.body + 0.12), 0.0, c.z(29.2)), Vec3::X * s, [4.6, 8.6], Pane::Door);
        if c.mail {
            let [hx, hy, ..] = TOWER_SIZE;
            let z = c.z(47.3);
            glass::put(&mut m, vec3(0.0, s * (hy + 0.1), z), out, [6.4, 2.2], Pane::Lookout);
            for t in [-1.0, 1.0] {
                glass::put(&mut m, vec3(s * (hx + 0.1), t * 3.8, z), Vec3::X * s, [5.2, 2.2], Pane::Lookout);
            }
        }
    }
    m
}

/// A coach of this length over its buffers, or its van. First the car, then all its glass, the doors.
pub fn build(length: f32, raise: Raise, mail: bool) -> Built {
    let c = Car::new(length, raise, mail);
    let (mut shell, mut doors) = (shell(&c), leaves(&c));
    let fine = |part: u8| match part {
        UNDER => 0.2,
        RIM | GUTTER | TRACK => 0.7,
        _ => gear::fine(part),
    };
    let pin = c.f.pin();
    let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 12.5, fine: &fine, also: &[&bogies([pin, -pin])], loose: 1 };
    let mut all = vec![&mut shell];
    all.extend(mail.then_some(&mut doors));
    let baked = bake(&mut all, &plan, |p| paint(p, &c));
    let more = glass::pictures(Look { late: false, bar: BRONZE.map(f32::from), at: 0.3 });
    Built { meshes: vec![shell, panes(&c), doors], baked, more: more.into() }
}

/// Lines and letters: cream, but dark on light paint.
pub fn trim(main: Rgb) -> Rgb {
    crate::car_paint::band(main, [212, 202, 170])
}

const BRONZE: Rgb = [126, 98, 58];
const TIN: Rgb = [128, 130, 131];
const BEHIND: Rgb = [18, 20, 22];

fn paint(p: &mut Canvas, c: &Car) {
    let new = Wear { rust: 0.2, ..Wear::default() };
    p.wear = match p.part() {
        WALL | RIM | TURN | END | TOWER | DOOR => Wear { grime: 0.7, dust: 0.24, reach: 19.0, soot: 0.3, rain: 0.45, edges: 0.35, ..new },
        LEAF => Wear { grime: 0.5, dust: 0.3, rain: 0.2, edges: 0.3, rust: 0.05, ..new },
        ROOF | VENT | GUTTER | HAT | TRACK => Wear { grime: 0.7, dust: 0.0, soot: 0.6, rain: 0.4, edges: 0.5, ..new },
        LAMP | UNDER => new,
        part => gear::wear(part),
    };
    p.all(&[WALL, RIM, END, TOWER, DOOR, TRACK], |d, s| {
        d.paint(s);
        d.mirror *= 0.6;
    });
    p.all(&[HANDLE], |d, s| d.brass(s));
    p.all(&[TURN], |d, s| {
        d.paint(s);
        let (z, belt) = (s.at.z, c.z(BELT));
        let rail = cover([[-1.0, 1.0], [belt - 0.55, belt + 0.55]], 0.0, z, 0.1);
        d.mix([26, 26, 27], 0.42 * rail);
        d.high += 0.3 * rail;
        d.mix([40, 40, 41], cover([[-1.0, 1.0], [0.0, 12.95]], 0.0, z, 0.1));
    });
    p.all(&[LEAF], |d, s| if s.at.x.abs() > c.porch { d.paint(s) } else { d.painted(s, BRONZE) });
    p.all(&[ROOF, HAT], |d, s| {
        d.roof(s, TIN);
        d.mirror += 14.0;
    });
    p.all(&[VENT, GUTTER], |d, s| d.painted(s, [88, 90, 92]));
    p.all(&[UNDER], |d, s| d.iron(s));
    p.all(&[LAMP], |d, s| {
        let red = s.n.x.abs() > 0.9 && s.at.x.abs() > c.f.body + 1.3;
        d.painted(s, if red { [168, 34, 26] } else { [40, 40, 42] });
    });
    side(p, c);
    sashes(p, c);
    top(p, c);
    end(p, c);
    if c.mail {
        luggage(p, c);
    }
    let words = [(-c.f.pin() - 6.0, "37 T"), (-7.0, "LM 17"), (c.f.pin() - 3.0, if c.mail { "24 690" } else { "24 815" })];
    gear::paint(p, &c.f, [40, 40, 42], &words);
}

/// Domes along a line, but none where an opening or its frame is.
fn studs(p: &mut Canvas, w: &crate::bake::Lay, holes: &[Area], from: [f32; 2], to: [f32; 2], apart: f32) {
    let n = ((to[0] - from[0]).hypot(to[1] - from[1]) / apart).round().max(1.0) as i32;
    for k in 0..=n {
        let [x, z] = [0, 1].map(|i| from[i] + (to[i] - from[i]) * k as f32 / n as f32);
        if !holes.iter().any(|h| x > h[0][0] - 0.75 && x < h[0][1] + 0.75 && z > h[1][0] - 0.75 && z < h[1][1] + 0.75) {
            p.rivets(w, [x, z], [x, z], 1.0, 0.155);
        }
    }
}

/// The outer wall. Sheets riveted to the frame, a rail under the windows, light lines.
fn side(p: &mut Canvas, c: &Car) {
    let w = p.lay(&[WALL]);
    let (porch, body) = (c.porch, c.f.body);
    let every = [[-body, body], [FLOOR - 1.0, c.z(EAVE)]];
    let holes: Vec<Area> = c.windows().into_iter().chain(c.doors()).chain([-1.0, 1.0].map(|t| c.way_in(t))).collect();
    // seams between the windows; under them every second one goes on
    let mut seams: Vec<f32> = if c.mail {
        c.doors.iter().flat_map(|x| [x - WIDE - 1.2, x + WIDE + 1.2]).collect()
    } else {
        c.windows.windows(2).map(|w| (w[0] + w[1]) * 0.5).collect()
    };
    if c.mail {
        seams.extend(c.windows.windows(2).map(|w| (w[0] + w[1]) * 0.5).filter(|x| !c.doors.iter().any(|d| (d - x).abs() < WIDE + 4.0)));
        seams.sort_by(f32::total_cmp);
    } else {
        let edge = c.windows[c.windows.len() - 1] + PITCH * 0.5;
        seams.insert(0, -edge);
        seams.push(edge);
    }
    p.over(&w, every, |d, _, a, b| {
        let k = seams.iter().filter(|&&x| x < a).count();
        let tone = NOISE.pick(k * 7 + 3, usize::from(b > c.z(BELT))) - 0.5;
        d.light(1.0 + 0.06 * tone);
        // sheets lie a little hollow between the ribs
        let near = seams.iter().map(|v| (v - a).abs()).fold(f32::MAX, f32::min);
        if b < c.z(BELT) {
            d.high -= 0.09 * ramp(near, 0.5, 6.0) * ramp((b - 13.0).min(c.z(BELT) - b), 0.0, 3.0);
        }
    });
    let (belt, top) = (c.z(BELT), c.z(37.4));
    for (k, &x) in seams.iter().enumerate() {
        if c.mail || k % 2 == 0 {
            p.joint(&w, [x, 13.1], [x, belt - 0.5], 0.15);
        }
        for by in if c.mail { [-0.6, 0.6] } else { [-0.75, 0.75] } {
            studs(p, &w, &holes, [x + by, 14.4], [x + by, belt - 1.4], 1.25);
            studs(p, &w, &holes, [x + by, belt + 1.3], [x + by, top - 1.6], 1.25);
        }
    }
    for z in [13.8, belt - 1.1, top - 0.2] {
        studs(p, &w, &holes, [0.7 - porch, z], [porch - 0.7, z], 1.25);
    }
    for t in [-1.0, 1.0] {
        for x in [porch - 0.55, body - 0.55] {
            studs(p, &w, &holes, [t * x, 13.8], [t * x, top], 1.3);
        }
    }
    // the rail under the windows, darker than the sheets
    let rail = [[-body, body], [belt - 0.55, belt + 0.55]];
    p.raise(&w, rail, 0.3, 0.14);
    p.over(&w, rail, |d, _, a, b| {
        d.mix([26, 26, 27], 0.42 * cover(rail, a, b, 0.1));
        d.light(1.0 + 0.2 * ramp(b, belt + 0.25, belt + 0.5));
    });
    let below = [rail[0], [belt - 1.3, belt - 0.55]];
    p.over(&w, below, |d, _, _, b| d.light(1.0 - 0.3 * ramp(b, belt - 1.3, belt - 0.55)));
    // a foot of dark paint
    let foot = [[-body, body], [FLOOR - 1.0, 12.95]];
    p.over(&w, foot, |d, s, a, b| {
        d.mix([40, 40, 41], cover(foot, a, b, 0.1));
        d.rust(s, 0.4 * cover(foot, a, b, 0.1));
    });
    let mut lines = vec![(c.z(37.0), 0.3, porch - 0.5)];
    if c.mail {
        lines.extend([(belt + 1.7, 0.85, porch - 0.5), (c.z(35.4) + 0.3, 0.1, porch - 0.5)]);
    } else {
        lines.push((belt - 2.0, 0.1, porch - 1.4));
    }
    for (z, half, to) in lines {
        let line = [[-to, to], [z - half, z + half]];
        p.over(&w, line, |d, s, a, b| {
            let worn = 0.72 + 0.26 * ramp(NOISE.rough(a * 0.6, b * 1.3), 0.25, 0.5);
            d.mix_second(cover(line, a, b, 0.1) * worn * (0.6 + 0.4 * ramp(s.near, 0.2, 0.6)));
        });
    }
    for h in c.windows() {
        frame(p, &w, h, belt);
    }
    for t in [-1.0, 1.0] {
        rim(p, &w, c.way_in(t), 0.4, Dab::paint);
    }
    for a in c.doors() {
        // a light frame shows from afar where the mail goes in
        rim(p, &w, a, 1.1, Dab::second);
    }
    p.runs(&w, [[-body, body], [belt + 1.0, top + 0.8]], GRIME, 0.22, 5.0);
    p.runs(&w, [[-body, body], [13.0, belt - 0.6]], GRIME, 0.17, 15.0);
    p.runs(&w, [[-body, body], [12.0, 17.0]], RUST, 0.12, 33.0);
    letters(p, c, &w);
}

/// A frame around an opening, painted by `stuff`.
fn rim(p: &mut Canvas, w: &crate::bake::Lay, h: Area, wide: f32, stuff: impl Fn(&mut Dab, &crate::bake::Spot)) {
    let outer = h.map(|[a, b]| [a - wide, b + wide]);
    p.over(w, outer.map(|r| [r[0] - 1.0, r[1] + 1.0]), |d, s, a, b| {
        let off = (outer[0][0] - a).max(a - outer[0][1]).max(outer[1][0] - b).max(b - outer[1][1]);
        d.light(1.0 - 0.3 * ramp(off, 0.7, 0.0) * f32::from(off > 0.0));
        if off <= 0.0 {
            let (high, slope) = (d.high, ramp(off, 0.0, -0.18));
            let mut frame = Dab::default();
            stuff(&mut frame, s);
            frame.light(0.86 + 0.24 * slope);
            frame.high = high + 0.24 * slope;
            *d = frame;
        }
    });
}

fn frame(p: &mut Canvas, w: &crate::bake::Lay, h: Area, belt: f32) {
    rim(p, w, h, 0.42, |d, s| d.painted(s, BRONZE));
    let [x, z] = h;
    // the sill, and what rain washed off it
    let ledge = [[x[0] - 0.7, x[1] + 0.7], [z[0] - 0.75, z[0] - 0.2]];
    p.raise(w, ledge, 0.3, 0.12);
    p.over(w, ledge, |d, _, a, b| d.light(1.0 + 0.2 * cover(ledge, a, b, 0.1)));
    for (x, seed) in [(ledge[0][0], 1.0), (ledge[0][1], 2.0)] {
        p.runs(w, [[x - 0.8, x + 0.8], [belt - 7.0, ledge[1][0]]], GRIME, 0.5, x * 0.37 + seed);
    }
}

/// Class and number, and where the train goes.
fn letters(p: &mut Canvas, c: &Car, w: &crate::bake::Lay) {
    let ink = |d: &mut Dab, much: f32| d.mix_second(much);
    if c.mail {
        let x = if c.f.body > 54.0 { 41.0 } else { 20.0 };
        p.write_by(w, [x + 3.0, 15.6], 1.6, 1.05, "24 690", ink);
        return;
    }
    let edge = c.windows[c.windows.len() - 1] + WINDOW[0] * 0.5;
    let room = c.washrooms[1] - WASHROOM * 0.5 - 0.8 - edge;
    for t in [-1.0, 1.0] {
        let x = t * (edge + room * 0.5 + 0.25);
        p.write_by(w, [x - 0.95, c.z(28.6)], 2.7, 1.05, "2", ink);
    }
    p.write_by(w, [edge - 7.4, 16.2], 1.5, 1.0, "24 815", ink);
    // a board under a window
    let x = c.windows[c.windows.len() / 2 - 1] + 0.3;
    let board = around(x, 18.9, 8.6, 3.2);
    for by in [-3.6, 3.6] {
        let hook = around(x + by, 20.8, 0.35, 1.3);
        p.over(w, hook, |d, _, a, b| d.mix([30, 30, 32], cover(hook, a, b, 0.1)));
    }
    rim(p, w, board, 0.05, |d, s| d.painted(s, [210, 206, 192]));
    for (z, half, thick) in [(19.65, 3.4, 0.5), (18.7, 2.6, 0.3), (17.95, 3.0, 0.3)] {
        // (words that nobody can read from here)
        let words = around(x, z, half * 2.0, thick);
        p.over(w, words, |d, _, a, b| {
            let gap = ramp(NOISE.pick((a * 2.6 + 200.0) as usize, (z * 7.0) as usize), 0.2, 0.24);
            d.mix([72, 70, 74], 0.8 * gap * cover(words, a, b, 0.12));
        });
    }
}

/// Sashes around the glass, and the doors at the ends.
fn sashes(p: &mut Canvas, c: &Car) {
    let l = p.lay(&[LEAF]);
    let [w, h, z] = c.sash();
    let main = c.windows.iter().map(|&x| around(x, c.z(z), w, h));
    for pane in main.chain(c.washrooms.iter().map(|&x| around(x, c.z(z), WASHROOM, h))) {
        p.over(&l, pane.map(|[a, b]| [a - 0.5, b + 0.5]), |d, _, a, b| d.mix(BEHIND, cover(pane, a, b, 0.1)));
    }
    for t in [-1.0, 1.0] {
        let area = c.way_in(t);
        let x = t * c.door_x();
        let (pane, sash) = (around(x, c.z(29.4), 3.7, 10.2), around(x, c.z(29.4), 4.4, 10.9));
        p.over(&l, area, |d, sp, a, b| {
            if cover(sash, a, b, 0.1) > 0.5 {
                d.painted(sp, BRONZE);
                d.high += 0.2;
            }
            d.mix(BEHIND, cover(pane, a, b, 0.1));
        });
        p.raise(&l, around(x, 18.0, 4.0, 6.4), -0.22, 0.25);
        let plate = [[area[0][0] + 0.4, area[0][1] - 0.4], [13.5, 14.8]];
        p.over(&l, plate, |d, sp, a, b| {
            if cover(plate, a, b, 0.1) > 0.45 {
                d.brass(sp);
                d.light(0.8);
                d.high += 0.08;
            }
        });
        for z in [16.0, c.z(24.0), c.z(34.4)] {
            // hinges
            let hinge = around(area[0][usize::from(t < 0.0)] + t * 0.5, z, 0.9, 1.1);
            p.raise(&l, hinge, 0.25, 0.1);
        }
        for x in [area[0][0] + 0.18, area[0][1] - 0.18] {
            p.joint(&l, [x, 13.3], [x, area[1][1]], 0.14);
        }
    }
}

fn top(p: &mut Canvas, c: &Car) {
    let r = p.lay_by(&[ROOF, GUTTER], |s| [s.at.x, s.at.y]);
    let step = PITCH * 0.5;
    let n = (c.f.body / step) as i32;
    // sheets lap over each other, held by a row of rivets
    p.over(&r, [[-c.f.half, c.f.half], [-20.0, 20.0]], |d, s, a, b| {
        let k = (a / step).floor();
        let off = a - k * step;
        let own = NOISE.pick((k + 90.0) as usize, if b.abs() < 9.0 { 3 } else { 9 });
        d.light(0.92 + 0.15 * own);
        if (k as i32).abs() <= n {
            let lap = ramp(off, 1.3, 1.1);
            d.high += 0.16 * lap;
            d.light(1.0 + 0.1 * lap * ramp(off, 0.2, 0.0) - 0.26 * ramp(off, 1.0, 1.25) * ramp(off, 1.9, 1.35));
        }
        // soot lies thickest along the middle, rain washes it to the gutter
        let streak = NOISE.at(a * 1.7, b * 0.07) * 0.6 + NOISE.at(a * 4.1 + 9.0, b * 0.1) * 0.4;
        d.mix(SOOT, 0.34 * ramp(b.abs(), 11.0, 2.0) * (0.7 + 0.5 * NOISE.rough(a * 0.2, b * 0.3)));
        d.mix(SOOT, 0.3 * ramp(streak, 0.5, 0.8) * (1.0 - s.n.z * 0.5));
        d.mix(DUST, 0.1 * ramp(b.abs(), 14.0, 18.0));
    });
    for k in -n..=n {
        let x = k as f32 * step + 0.62;
        for s in [-1.0, 1.0] {
            // (closer in the picture where the roof is steep)
            for k in 0..13 {
                let y = 17.4 * (0.06 + 0.118 * k as f32).sin();
                p.rivets(&r, [x, s * y], [x, s * y], 1.0, 0.12);
            }
        }
    }
    p.all(&[VENT], |d, s| {
        d.light(0.95);
        if s.n.z < 0.3 && s.at.z < c.z(46.1) + 0.8 {
            d.light(0.5);
        }
    });
}

fn end(p: &mut Canvas, c: &Car) {
    let e = p.lay(&[END]);
    let top = c.z(37.0);
    let door = [[-4.8, 4.8], [13.6, top]];
    let [sash, pane] = [[5.4, 9.4], [4.6, 8.6]].map(|[w, h]| around(0.0, c.z(29.2), w, h));
    p.over(&e, door, |d, s, a, b| {
        if s.n.x.abs() < 0.9 || s.at.x.abs() > c.f.body + 0.1 || cover(door, a, b, 0.1) < 0.5 {
            return;
        }
        d.painted(s, [66, 62, 56]);
        let sash = cover(sash, a, b, 0.1);
        d.high += 0.2 * sash;
        d.mix(BRONZE, sash);
        d.mix(BEHIND, cover(pane, a, b, 0.1));
    });
    for s in [-1.0, 1.0] {
        for y in [8.6, 15.2] {
            p.rivets(&e, [s * y, 14.4], [s * y, c.z(38.4)], 1.6, 0.2);
        }
    }
    p.rivets(&e, [-15.0, 14.0], [15.0, 14.0], 1.6, 0.2);
    p.rivets(&e, [-15.4, c.z(38.2)], [15.4, c.z(38.2)], 1.6, 0.2);
    p.runs(&e, [[-17.0, 17.0], [15.0, c.z(38.0)]], GRIME, 0.5, 21.0);
}

/// The look-out, the sliding doors and the rooms of a van.
fn luggage(p: &mut Canvas, c: &Car) {
    let t = p.lay(&[TOWER]);
    let [_, hy, ..] = TOWER_SIZE;
    let side = p.reach(&t, 0).is_some_and(|(a, _)| a > 1.0 - hy);
    let views = if side { vec![(0.0, 6.4)] } else { vec![(-3.8, 5.2), (3.8, 5.2)] };
    for (x, w) in views {
        let pane = around(x, c.z(47.3), w, 2.2);
        rim(p, &t, pane, 0.4, |d, s| d.painted(s, BRONZE));
        p.over(&t, pane, |d, _, a, b| d.mix(BEHIND, cover(pane, a, b, 0.1)));
    }
    for a in c.doors() {
        let l = p.lay(&[DOOR]);
        let [[x0, x1], [z0, z1]] = a;
        let x = (x0 + x1) * 0.5;
        p.joint(&l, [x, z0], [x, z1], 0.26);
        for s in [-1.0, 1.0] {
            let mid = x + s * WIDE * 0.5;
            // each leaf is one sheet with pressed panels, riveted around its edge
            let cut = c.z(BELT) + 0.4;
            for (low, high) in [(z0 + 1.6, cut - 0.8), (cut + 0.8, z1 - 1.6)] {
                let by = WIDE * 0.25 - 0.1;
                for x in [mid - by, mid + by] {
                    p.raise(&l, [[x - by + 0.45, x + by - 0.45], [low, high]], 0.28, 0.35);
                }
            }
            let edge = WIDE * 0.5 - 0.45;
            for x in [mid - edge, mid + edge] {
                p.rivets(&l, [x, z0 + 0.7], [x, z1 - 0.7], 1.5, 0.18);
            }
            for z in [z0 + 0.7, cut, z1 - 0.7] {
                p.rivets(&l, [mid - edge, z], [mid + edge, z], 1.4, 0.18);
            }
        }
        // hands and boxes rub it
        let rub = around(x, 20.0, 7.0, 9.0);
        p.over(&l, rub, |d, _, a, b| {
            let near = 1.0 - ((a - x) / 3.5).hypot((b - 20.0) / 4.5).min(1.0);
            d.mix([104, 100, 92], 0.34 * near * ramp(NOISE.rough(a * 1.1, b * 0.9), 0.42, 0.62));
        });
        p.runs(&l, [[x0, x1], [z0, z1]], GRIME, 0.25, 41.0);
    }
    gear::paint_rooms(p, [142, 124, 94]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;
    use crate::steel::Family;

    #[test]
    fn it_is_closed_and_keeps_to_its_size() {
        for length in [98.0, 98.3, 139.5] {
            for (height, mail) in [(0, false), (0, true), (3, false), (3, true)] {
                let raise = Family::EarlyEurope.raise(height);
                let c = Car::new(length, raise, mail);
                for m in [shell(&c), leaves(&c)] {
                    assert_eq!(closed(&m), Ok(()), "{length} {height} {mail}");
                }
                let m = shell(&c);
                let most = |k: usize| m.positions.iter().map(|p| p[k]).fold(f32::MIN, f32::max);
                let least = |k: usize| m.positions.iter().map(|p| p[k]).fold(f32::MAX, f32::min);
                assert!((most(0) - length * 0.5).abs() < 0.01 && (least(0) + length * 0.5).abs() < 0.01);
                assert!(most(1) < 19.6 && least(1) > -19.6 && least(2) > 4.5, "{} {}", most(1), least(2));
                assert!(most(2) < raise.up(46.25) + 5.0, "{}", most(2));
            }
        }
    }

    #[test]
    fn what_is_drawn_of_it_stays_small() {
        for (length, mail, most) in [(98.3, false, 3100), (98.3, true, 3600), (139.5, false, 3700), (139.5, true, 4500)] {
            let b = build(length, Family::EarlyEurope.raise(0), mail);
            let count: usize = b.meshes.iter().map(|m| m.triangles.len()).sum();
            assert!(count < most, "{length} {mail}: {count} triangles");
        }
    }
}
