//! The European coach of welded steel, 1950 to 1980, and its mail van: a smooth side in two colours,
//! wide windows with round corners in frames of light metal, a roof that falls to both ends, thick rubber
//! around the way through. The van has double doors that fold inwards. X runs along the car, Y to its
//! left, Z up from the rails; 13 units are a metre.
use crate::bake::shapes::{bar, block, bogies, both, drum, grab, loft, plate, wall};
use crate::bake::stuff::{DUST, GRIME, NOISE, RUST, SOOT, ramp};
use crate::bake::{Area, Built, Canvas, Dab, Lay, Plan, Share, Spot, Wear, alike, around, bake, cover, mark};
use crate::coach_gear::{self as gear, FLOOR, Frame, HANDLE, HOSE, PLATE, STEP, turn};
use crate::coach_glass::{self as glass, Look, Pane};
use crate::raise::Raise;
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

const WALL: u8 = 1;
/// What is seen in the openings of the wall: rubber around the glass, and doors.
const LEAF: u8 = 2;
const RIM: u8 = 3;
const ROOF: u8 = 4;
const GUTTER: u8 = 5;
const END: u8 = 6;
const UNDER: u8 = 7;
const VENT: u8 = 8;
const LAMP: u8 = 9;
/// The doors of a van, shut and folded away.
const DOOR: u8 = 10;
const FOLDED: u8 = 11;
/// The round corners of the ends.
const TURN: u8 = 12;

const SIDE: f32 = 17.6;
const EAVE: f32 = 38.6;
const DEEP: f32 = 0.5;
/// How far the corners at the ends are rounded, along the car and across.
const CORNER: [f32; 2] = [1.4, 1.9];
const PITCH: f32 = 14.0;
const WINDOW: [f32; 3] = [11.0, 11.2, 30.3];
const WASHROOM: f32 = 4.8;
const BARRED: [f32; 3] = [5.4, 9.2, 29.6];
const HATCH: [f32; 3] = [3.0, 8.8, 29.6];
/// The pane of a door at an end.
const SLIT: [f32; 3] = [3.6, 11.2, 30.3];
/// Half a double door, its foot and its top.
const WIDE: f32 = 7.8;
const HIGH: [f32; 2] = [13.6, 36.8];
const ROUND: f32 = 1.15;
/// Where the two colours meet.
const BELT: f32 = 24.1;

struct Car {
    f: Frame,
    raise: Raise,
    mail: bool,
    /// On the right side of the car; on the left one they are the other way round.
    windows: Vec<f32>,
    washrooms: Vec<f32>,
    doors: Vec<f32>,
    /// A grille in the lower wall of a van.
    grille: Option<f32>,
    vents: Vec<f32>,
}

impl Car {
    fn new(length: f32, raise: Raise, mail: bool) -> Self {
        let f = Frame::new(length, 4);
        let n = ((2.0 * f.body - 32.0) / PITCH).floor().max(2.0) as i32;
        let bays: Vec<f32> = (0..n).map(|i| (i as f32 - (n - 1) as f32 * 0.5) * PITCH).collect();
        let (windows, doors, grille) = match (mail, f.body > 54.0) {
            (false, _) => (bays.clone(), Vec::new(), None),
            (true, false) => (vec![-26.5, -13.5, 27.5], vec![6.0], Some(-20.0)),
            (true, true) => (vec![-47.5, -34.0, -20.5, 48.5], vec![-1.0, 28.5], Some(13.8)),
        };
        let washrooms = if mail { Vec::new() } else { [-1.0, 1.0].map(|s| s * (f.body - 13.0)).to_vec() };
        let vents = bays.iter().copied().filter(|x| !mail || x.abs() > 8.0).collect();
        Self { f, raise, mail, windows, washrooms, doors, grille, vents }
    }

    fn z(&self, z: f32) -> f32 {
        self.raise.up(z)
    }

    fn sash(&self) -> [f32; 3] {
        if self.mail { BARRED } else { WINDOW }
    }

    /// The glass on the right side, but not that of doors.
    fn panes(&self) -> Vec<Area> {
        let [w, h, z] = self.sash();
        let main = self.windows.iter().map(|&x| around(x, self.z(z), w, h));
        main.chain(self.washrooms.iter().map(|&x| around(x, self.z(z), WASHROOM, h))).collect()
    }

    fn doors(&self) -> Vec<Area> {
        self.doors.iter().map(|x| [[x - WIDE, x + WIDE], [HIGH[0], self.z(HIGH[1])]]).collect()
    }

    fn door_x(&self) -> f32 {
        self.f.body - 5.2
    }

    /// The door at an end.
    fn way_in(&self, t: f32) -> Area {
        let x = t * self.door_x();
        [[x - 2.8, x + 2.8], [13.3, self.z(37.2)]]
    }
}

/// How far a point lies out of a pane with round corners.
fn out([[a0, a1], [b0, b1]]: Area, a: f32, b: f32) -> f32 {
    let round = ROUND.min((a1 - a0) * 0.3);
    let (over, up) = ((a - (a0 + a1) * 0.5).abs() - (a1 - a0) * 0.5 + round, (b - (b0 + b1) * 0.5).abs() - (b1 - b0) * 0.5 + round);
    over.max(0.0).hypot(up.max(0.0)) + over.max(up).min(0.0) - round
}

fn wider(area: Area, by: f32) -> Area {
    area.map(|[a, b]| [a - by, b + by])
}

/// The opening for a pane, with the rubber around it.
const RUBBER: f32 = 0.25;

fn shell(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let (eave, body) = (c.z(EAVE), c.f.body);
    let long = body - CORNER[0];
    gear::core(m, long, SIDE - DEEP + 0.05, [FLOOR, eave], &c.doors(), [END, UNDER]);
    for s in [-1.0, 1.0] {
        let windows: Vec<Area> = c.panes().into_iter().map(|a| wider(turn(a, s), RUBBER)).collect();
        let ways = [-1.0, 1.0].map(|t| c.way_in(t));
        let holes: Vec<Area> = windows.iter().copied().chain(ways).chain(c.doors().into_iter().map(|a| turn(a, s))).collect();
        wall(m, s, [SIDE, DEEP], [[-long, long], [FLOOR, eave]], &holes, mark(WALL), mark(RIM));
        for [[x0, x1], [z0, z1]] in windows.into_iter().chain(ways) {
            let size = vec3(x1 - x0 + 0.2, 0.4, z1 - z0 + 0.2);
            block(m, vec3((x0 + x1) * 0.5, s * (SIDE - DEEP - 0.1), (z0 + z1) * 0.5), size, alike(LEAF));
        }
        // a strip that keeps the rain off
        bar(m, vec3(-long, s * (SIDE + 0.1), eave), vec3(long, s * (SIDE + 0.1), eave), Vec3::Z, [0.7, 0.45], mark(GUTTER));
        for t in [-1.0, 1.0] {
            entrance(m, c, s, t);
        }
    }
    for t in [-1.0, 1.0] {
        // the ends with their round corners
        let y = SIDE - CORNER[1];
        block(m, vec3(t * (long + body) * 0.5, 0.0, (FLOOR + eave) * 0.5), vec3(CORNER[0], y * 2.0, eave - FLOOR), mark(END));
        for s in [-1.0, 1.0] {
            let at = |x: f32, y: f32| vec3(t * x, s * y, FLOOR);
            let [a, b, d] = [(0.66, 0.1), (0.24, 0.42), (0.0, 1.0)].map(|(x, y)| at(body - CORNER[0] * x, SIDE - CORNER[1] * y));
            let outline = [at(long, y), at(long, SIDE), a, b, d];
            let from = m.positions.len();
            plate(m, &outline, Vec3::Z * (eave - FLOOR), mark(UNDER), mark(TURN));
            smooth(m, from, 0.6);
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

/// Let the light run on over the edges of all faces since `from` that turn less than `least` says, but
/// leave the level ones.
fn smooth(m: &mut Mesh, from: usize, least: f32) {
    let key = |p: [f32; 3]| p.map(|v| (v * 256.0).round() as i32);
    let mut at: std::collections::HashMap<_, Vec<usize>> = std::collections::HashMap::new();
    for (i, &p) in m.positions.iter().enumerate().skip(from) {
        at.entry(key(p)).or_default().push(i);
    }
    let old: Vec<Vec3> = m.normals[from..].iter().map(|&n| n.into()).collect();
    for i in from..m.positions.len() {
        let own = old[i - from];
        let near = at[&key(m.positions[i])].iter().map(|&k| old[k - from]).filter(|n| n.dot(own) > least);
        // (many triangles of one sheet count once)
        let mut all: Vec<Vec3> = Vec::new();
        for n in near {
            if !all.iter().any(|o| o.dot(n) > 0.9995) {
                all.push(n);
            }
        }
        m.normals[i] = all.iter().sum::<Vec3>().normalize_or(own).to_array();
    }
}

fn roof(m: &mut Mesh, c: &Car) {
    let half = [(17.6, 38.5), (17.62, 38.95), (17.25, 40.3), (15.9, 41.9), (13.3, 43.4), (9.6, 44.6), (5.0, 45.42), (0.0, 45.7)];
    let eave = c.z(38.5);
    let outline = |fall: f32, narrow: f32| both(&half.map(|(y, z)| (y * narrow, eave + (c.z(z) - eave) * (1.0 - fall))));
    let b = c.f.body;
    // from the middle to an end: how far from it, how low, how narrow
    let ways = [(11.0, 0.0, 1.0), (7.0, 0.035, 1.0), (4.0, 0.12, 1.0), (1.9, 0.25, 0.998), (0.66, 0.38, 0.965), (0.0, 0.5, 0.892)];
    let from = m.positions.len();
    let n = half.len() * 2 - 1;
    let part = |i: usize| if i == n - 1 { mark(UNDER) } else { mark(ROOF) };
    let round = |i: usize| (1..n - 1).contains(&i);
    let full = outline(0.0, 1.0);
    let x = b - ways[0].0;
    loft(m, [-x, x], [&full, &full], round, part, mark(ROOF));
    for s in [-1.0, 1.0] {
        for w in ways.windows(2) {
            let [p0, p1] = [w[0], w[1]].map(|(_, fall, narrow)| outline(fall, narrow));
            loft(m, [s * (b - w[0].0), s * (b - w[1].0)], [&p0, &p1], round, part, mark(ROOF));
        }
    }
    smooth(m, from, 0.72);
    for &x in &c.vents {
        lump(m, vec3(x, 0.0, c.z(45.6)), [4.2, 3.0, 0.75]);
    }
    if c.mail {
        lump(m, vec3(0.0, 0.0, c.z(45.6)), [7.4, 4.6, 1.2]);
    }
}

/// A flat vent with sloping ends.
fn lump(m: &mut Mesh, at: Vec3, [long, wide, high]: [f32; 3]) {
    let v = |x: f32, z: f32| at + vec3(x * long * 0.5, -wide * 0.5, z);
    plate(
        m,
        &[v(-1.0, -0.2), v(1.0, -0.2), v(1.0, high * 0.45), v(0.72, high), v(-0.72, high), v(-1.0, high * 0.45)],
        Vec3::Y * wide,
        alike(VENT),
        alike(VENT),
    );
}

fn entrance(m: &mut Mesh, c: &Car, s: f32, t: f32) {
    let x = t * c.door_x();
    gear::steps(m, x, s, 6.0);
    let at = |x: f32, y: f32, z: f32| vec3(t * x, s * (SIDE + y), z);
    grab(m, at(c.door_x() - 3.4, 0.0, 19.6), Vec3::Z, Vec3::Y * s, [11.0, 0.9], 0.22, alike(HANDLE));
    // handle, a rail over the door, the edge one steps on
    let (hand, high) = (c.door_x() - 2.1, c.z(22.4));
    bar(m, at(hand, 0.25, high + 0.5), at(hand, 0.25, high - 1.2), Vec3::X, [0.35, 0.35], alike(HANDLE));
    bar(m, at(c.door_x() - 3.1, 0.15, c.z(37.45)), at(c.door_x() + 3.1, 0.15, c.z(37.45)), Vec3::Z, [0.6, 0.35], alike(GUTTER));
    block(m, vec3(x, s * (SIDE - 0.1), 13.1), vec3(5.7, 0.9, 0.4), alike(STEP));
}

fn ends(m: &mut Mesh, c: &Car) {
    let top = c.z(38.0);
    let b = c.f.body;
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
        // thick rolls of rubber around the way through, a little pressed by those of the next car
        const R: f32 = 1.85;
        let x = b + 2.3;
        for t in [-1.0, 1.0] {
            drum(m, at(x, t * 6.4, 12.9), at(x, t * 6.4, top + 0.6), R, 8, alike(HOSE));
            block(m, at(b + 0.5, t * 6.4, (top + 13.4) * 0.5), vec3(1.4, 2.6, top - 13.0), alike(HOSE));
            // the red lamp in its ring
            let lamp = at(b - 0.1, t * 12.6, c.z(25.6));
            drum(m, lamp, lamp + Vec3::X * s * 0.5, 1.25, 10, alike(LAMP));
            // cables for heat and light
            let hang = [at(b, t * 9.4, 11.6), at(b + 1.6, t * 9.2, 10.6), at(b + 2.2, t * 8.6, 7.6), at(b + 1.2, t * 8.0, 6.8)];
            crate::bake::shapes::rods(m, &hang, 0.34, alike(HOSE));
        }
        drum(m, at(x, -7.0, top), at(x, 7.0, top), R, 8, alike(HOSE));
        block(m, at(b + 0.5, 0.0, top), vec3(1.4, 12.0, 2.6), alike(HOSE));
        block(m, at((b + c.f.half - 0.8) * 0.5, 0.0, 13.2), vec3(c.f.half - 0.8 - b, 10.6, 0.5), alike(PLATE));
    }
}

fn van(m: &mut Mesh, c: &Car) {
    for s in [-1.0, 1.0] {
        for a in c.doors().into_iter().map(|a| turn(a, s)) {
            let [[x0, x1], [z0, z1]] = a;
            let x = (x0 + x1) * 0.5;
            let at = |x: f32, y: f32, z: f32| vec3(x, s * y, z);
            gear::room(m, a, s, SIDE - DEEP);
            // the leaves folded in against the walls: seen when those shut are not there
            for (x, by) in [(x0, 0.55), (x1, -0.55)] {
                block(m, at(x + by, SIDE - 4.8, (z0 + z1) * 0.5), vec3(0.45, 6.6, z1 - z0 - 0.5), alike(FOLDED));
            }
            bar(m, at(x0 - 0.5, SIDE + 0.25, z1 + 0.4), at(x1 + 0.5, SIDE + 0.25, z1 + 0.4), Vec3::Z, [0.9, 0.45], mark(GUTTER));
            block(m, at(x, SIDE - 0.1, z0 - 0.3), vec3(WIDE * 2.0, 1.0, 0.45), mark(STEP));
            gear::steps(m, x, s, 9.0);
            for x in [x0 - 0.9, x1 + 0.9] {
                grab(m, at(x, SIDE, 19.8), Vec3::Z, Vec3::Y * s, [10.0, 0.9], 0.22, alike(HANDLE));
            }
        }
    }
}

fn leaves(c: &Car) -> Mesh {
    let mut m = Mesh::default();
    for s in [-1.0, 1.0] {
        for a in c.doors() {
            let [[x0, x1], [z0, z1]] = turn(a, s);
            let x = (x0 + x1) * 0.5;
            block(&mut m, vec3(x, s * (SIDE - 0.45), (z0 + z1) * 0.5), vec3(x1 - x0 - 0.04, 0.4, z1 - z0 - 0.04), mark(DOOR));
            for by in [-1.0, 1.0] {
                grab(&mut m, vec3(x + by, s * (SIDE - 0.25), 20.6), Vec3::Z, Vec3::Y * s, [4.4, 0.8], 0.2, alike(HANDLE));
            }
        }
    }
    m
}

/// All panes, and those that are there when the doors of a van stand open.
fn panes(c: &Car) -> [Mesh; 2] {
    let mut m = Mesh::default();
    let [w, h, z] = c.sash();
    let y = SIDE - DEEP + 0.14;
    let last = c.windows.len() - 1;
    for s in [-1.0, 1.0] {
        let way = Vec3::Y * s;
        for (i, x) in c.windows.iter().enumerate() {
            let k = if s > 0.0 { i } else { last - i + 3 };
            let pane = if c.mail { Pane::Bars(k) } else { Pane::Room(k * 3 % glass::ROOMS) };
            glass::put_round(&mut m, vec3(-s * x, s * y, c.z(z)), way, [w, h], ROUND, pane);
        }
        for x in &c.washrooms {
            glass::put_round(&mut m, vec3(-s * x, s * y, c.z(z)), way, [WASHROOM, h], ROUND, Pane::Frosted);
        }
        let [w, h, z] = SLIT;
        for t in [-1.0, 1.0] {
            glass::put_round(&mut m, vec3(t * c.door_x(), s * y, c.z(z)), way, [w, h], w * 0.3, Pane::Door);
        }
        glass::put(&mut m, vec3(s * (c.f.body + 0.12), 0.0, c.z(29.2)), Vec3::X * s, [4.6, 8.6], Pane::Door);
    }
    let still = m.triangles.len();
    for s in [-1.0, 1.0] {
        let [w, h, z] = HATCH;
        for x in &c.doors {
            for by in [-3.1, 3.1] {
                let at = vec3(-s * (x + by), s * (SIDE - 0.25 + 0.06), c.z(z));
                glass::put_round(&mut m, at, Vec3::Y * s, [w, h], w * 0.3, Pane::Hatch);
            }
        }
    }
    let mut open = m.clone();
    open.triangles.truncate(still);
    [m, open]
}

/// A coach of this length over its buffers, or its van. First the car, then all its glass, the doors, and
/// the glass that stays when these are open.
pub fn build(length: f32, raise: Raise, mail: bool) -> Built {
    let c = Car::new(length, raise, mail);
    let (mut shell, mut doors) = (shell(&c), leaves(&c));
    let fine = |part: u8| match part {
        UNDER => 0.2,
        RIM | GUTTER => 0.7,
        _ => gear::fine(part),
    };
    let pin = c.f.pin();
    let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 12.5, fine: &fine, also: &[&bogies([pin, -pin])], loose: 1 };
    let mut all = vec![&mut shell];
    all.extend(mail.then_some(&mut doors));
    let baked = bake(&mut all, &plan, |p| paint(p, &c));
    let more = glass::pictures(Look { late: true, bar: ALLOY.map(f32::from), at: 0.42 });
    let [windows, still] = panes(&c);
    Built { meshes: vec![shell, windows, doors, still], baked, more: more.into() }
}

/// Letters and the frames of the doors of a van.
pub fn trim(main: Rgb) -> Rgb {
    crate::car_paint::band(main, [212, 206, 184])
}

const CREAM: Rgb = [208, 197, 164];
const ALLOY: Rgb = [198, 199, 197];
const GREY: Rgb = [112, 110, 105];
const FOOT: Rgb = [66, 69, 71];
const BEHIND: Rgb = [16, 18, 20];
const DARK: Rgb = [40, 42, 46];

fn paint(p: &mut Canvas, c: &Car) {
    let new = Wear { rust: 0.06, ..Wear::default() };
    p.wear = match p.part() {
        RIM => Wear { grime: 0.2, dust: 0.1, rain: 0.0, shade: 0.45, ..new },
        WALL | TURN | END | DOOR => Wear { grime: 0.5, dust: 0.2, reach: 18.0, soot: 0.15, rain: 0.16, edges: 0.2, ..new },
        LEAF | FOLDED => Wear { grime: 0.3, dust: 0.25, rain: 0.2, edges: 0.2, shade: 0.5, ..new },
        ROOF | VENT => Wear { grime: 0.5, dust: 0.0, soot: 0.3, rain: 0.4, edges: 0.3, ..new },
        GUTTER | LAMP | UNDER => new,
        part => gear::wear(part),
    };
    let belt = c.z(BELT);
    // two colours all around, the line between them sharp
    p.all(&[WALL, RIM, TURN, END], |d, s| {
        d.paint(s);
        two(d, s, s.at.z, belt);
        d.mirror *= 0.65;
    });
    // the insides of the openings for windows belong to their frames
    let panes: Vec<Area> = c.panes().into_iter().map(|a| wider(a, 1.0)).collect();
    p.all(&[RIM], |d, s| {
        let x = if s.at.y < 0.0 { s.at.x } else { -s.at.x };
        if panes.iter().any(|a| x > a[0][0] && x < a[0][1] && s.at.z > a[1][0] && s.at.z < a[1][1]) {
            d.painted(s, ALLOY);
        }
    });
    p.all(&[TURN], |d, s| {
        let at = |z0: f32, z1: f32| cover([[-1.0, 1.0], [z0, z1]], 0.0, s.at.z, 0.1);
        d.mix(DARK, 0.7 * at(belt - 0.13, belt + 0.13));
        d.mix(FOOT, at(0.0, 13.0));
        d.mix([206, 200, 182], 0.8 * at(13.0, 13.36));
    });
    p.all(&[HANDLE], |d, s| {
        d.zinc(s);
        d.light(1.2);
    });
    p.all(&[LEAF], |d, s| {
        if s.at.x.abs() > c.door_x() - 3.4 {
            d.paint(s);
            two(d, s, s.at.z, belt);
        } else {
            d.rubber(s);
        }
    });
    p.all(&[DOOR], |d, s| {
        d.paint(s);
        d.light(0.93);
    });
    p.all(&[FOLDED], |d, s| {
        d.painted(s, [150, 152, 148]);
        if s.n.x.abs() > 0.9 {
            let off = out(around(SIDE - 4.8, c.z(29.6), 3.2, 8.8), s.at.y.abs(), s.at.z);
            d.mix([92, 94, 92], ramp(off, 0.55, 0.45));
            d.mix([44, 54, 58], ramp(off, 0.05, -0.05));
            d.mirror += 40.0 * ramp(off, 0.05, -0.05);
        }
    });
    p.all(&[ROOF], |d, s| {
        d.painted(s, GREY);
        d.shine = 50.0;
        d.mirror *= 0.75;
        d.high += 0.08 * NOISE.at(s.at.x * 0.2, s.at.y * 0.3);
    });
    p.all(&[VENT], |d, s| d.painted(s, [84, 84, 82]));
    p.all(&[GUTTER], |d, s| {
        d.zinc(s);
        d.light(0.9);
    });
    p.all(&[UNDER], |d, s| d.iron(s));
    p.all(&[LAMP], |d, s| {
        let off = (s.at.y.abs() - 12.6).hypot(s.at.z - c.z(25.6));
        d.painted(s, if s.n.x.abs() > 0.9 && off < 0.98 { [158, 26, 22] } else { [58, 60, 62] });
        d.mirror += 40.0;
    });
    side(p, c);
    doors(p, c);
    top(p, c);
    end(p, c);
    if c.mail {
        double_doors(p, c);
        gear::paint_rooms(p, [176, 178, 164]);
    }
    let words = [
        (-c.f.pin() - 7.0, "2 L"),
        (-c.f.pin() - 1.0, if c.mail { "00-29 517" } else { "17-35 608" }),
        (-6.0, "39 T"),
        (1.0, "LM 26"),
        (c.f.pin() - 3.0, "12 6 64"),
    ];
    gear::paint(p, &c.f, FOOT, &words);
}

/// Cream above the belt.
fn two(d: &mut Dab, s: &Spot, z: f32, belt: f32) {
    if z > belt {
        d.painted(s, CREAM);
    }
}

fn side(p: &mut Canvas, c: &Car) {
    let w = p.lay(&[WALL]);
    let (body, belt) = (c.f.body + 3.0, c.z(BELT));
    let wide = [-body, body];
    // welded sheets pull a little between the posts: seen only in what they mirror
    p.over(&w, [wide, [FLOOR, c.z(EAVE)]], |d, _, a, b| {
        d.high += 0.1 * NOISE.at(a * 0.11 + 7.0, b * 0.16 + 3.0);
        let rib = ((a / PITCH * 2.0).rem_euclid(1.0) - 0.5).abs();
        d.high -= 0.03 * ramp(rib, 0.44, 0.5);
    });
    let line = [wide, [belt - 0.13, belt + 0.13]];
    p.over(&w, line, |d, _, a, b| d.mix(DARK, 0.7 * cover(line, a, b, 0.1)));
    // a foot in grey under a white line
    let foot = [wide, [FLOOR - 1.0, 13.0]];
    p.over(&w, foot, |d, s, a, b| {
        let much = cover(foot, a, b, 0.1);
        d.mix(FOOT, much);
        d.rust(s, 0.2 * much);
    });
    let line = [wide, [13.0, 13.36]];
    p.over(&w, line, |d, _, a, b| d.mix([206, 200, 182], 0.8 * cover(line, a, b, 0.1)));
    for pane in c.panes() {
        frame(p, &w, pane, 0.0);
        let sill = pane[1][0] - 0.75;
        for (x, seed) in [(pane[0][0], 1.0), (pane[0][1], 2.0)] {
            p.runs(&w, [[x - 0.7, x + 0.7], [belt - 6.0, sill]], GRIME, 0.36, x * 0.37 + seed);
        }
    }
    for t in [-1.0, 1.0] {
        let [xs, zs] = c.way_in(t);
        seam(p, &w, [xs, zs]);
        // the class beside the door, on the light paint
        if !c.mail {
            let x = t * (c.f.body - 9.35);
            p.write(&w, [x - 0.75, c.z(31.0)], 2.3, 1.0, "2", DARK);
            let label = around(x, c.z(28.9), 1.3, 1.3);
            p.over(&w, label, |d, _, a, b| d.mix([60, 84, 120], 0.8 * cover(label, a, b, 0.1)));
        }
    }
    let ink = |d: &mut Dab, much: f32| d.mix_second(much);
    if let Some(x) = c.grille {
        grille(p, &w, around(x, 19.6, 4.4, 5.4));
    } else {
        p.write_by(&w, [-6.6, 17.4], 1.15, 1.0, "52 17-35 608-2", ink);
    }
    for a in c.doors() {
        // a light frame shows from afar where the mail goes in
        let outer = wider(a, 0.95);
        p.over(&w, wider(outer, 0.5), |d, s, x, z| {
            let on = cover(outer, x, z, 0.1);
            if on > 0.5 {
                let high = d.high;
                d.second(s);
                d.high = high + 0.18;
            }
        });
        for s in [-1.0, 1.0] {
            let x = if s < 0.0 { a[0][0] } else { a[0][1] };
            p.runs(&w, [[x + s * 0.7 - 0.6, x + s * 0.7 + 0.6], [13.4, belt]], GRIME, 0.4, x);
        }
    }
    p.runs(&w, [wide, [belt, c.z(EAVE) - 0.1]], GRIME, 0.09, 5.0);
    p.runs(&w, [wide, [13.0, belt]], GRIME, 0.08, 15.0);
    p.runs(&w, [wide, [12.0, 16.0]], RUST, 0.1, 33.0);
    if c.mail {
        p.write_by(&w, [if c.f.body > 54.0 { 40.6 } else { 21.0 }, 17.4], 1.15, 1.0, "00-29 517-3", ink);
    }
}

/// A frame of light metal around a pane, screwed on.
fn frame(p: &mut Canvas, w: &Lay, pane: Area, more: f32) {
    let soft = p.texel();
    let wide = 0.78 + more;
    p.over(w, wider(pane, wide + 1.2), |d, s, a, b| {
        let off = out(pane, a, b);
        // it stands out a little: dirt and shade around it
        d.light(1.0 - 0.18 * ramp(off, wide + 0.5, wide));
        let on = ((wide - off) / soft + 0.5).clamp(0.0, 1.0);
        if on > 0.5 {
            let high = d.high;
            d.painted(s, ALLOY);
            d.shine = 105.0;
            d.mirror = 74.0;
            // lighter where it looks up
            let up = (b - (pane[1][0] + pane[1][1]) * 0.5).signum();
            d.light(0.93 + 0.12 * up * ramp(off, wide * 0.4, wide));
            d.high = high + 0.26 * ramp((off - wide * 0.45).abs(), wide * 0.55, wide * 0.3);
        }
        let rubber = ((0.04 - off) / soft + 0.5).clamp(0.0, 1.0);
        d.mix([88, 90, 90], rubber);
        d.dull(rubber * 0.8);
        d.high -= 0.06 * rubber;
    });
}

/// The gap around a door that closes flush.
fn seam(p: &mut Canvas, w: &Lay, area: Area) {
    p.over(w, wider(area, 0.5), |d, _, a, b| {
        let off = (area[0][0] - a).max(a - area[0][1]).max(area[1][0] - b).max(b - area[1][1]);
        d.light(1.0 - 0.45 * ramp(off, 0.4, 0.0));
    });
}

fn grille(p: &mut Canvas, w: &Lay, area: Area) {
    p.over(w, wider(area, 0.3), |d, _, a, b| {
        let on = cover(area, a, b, 0.1);
        let slat = ((b - area[1][0]) / 0.9).fract();
        d.high += on * (0.25 - 0.45 * slat);
        d.light(1.0 - on * 0.62 * ramp(slat, 0.45, 0.95));
        d.light(1.0 + on * 0.25 * ramp(slat, 0.2, 0.0));
    });
}

/// The doors at the ends: two narrow leaves, a pane with round corners.
fn doors(p: &mut Canvas, c: &Car) {
    let l = p.lay(&[LEAF]);
    let [w, h, z] = c.sash();
    let main = c.windows.iter().map(|&x| around(x, c.z(z), w, h));
    for pane in main.chain(c.washrooms.iter().map(|&x| around(x, c.z(z), WASHROOM, h))) {
        // (the corners of the opening are square, those of the frame are not)
        frame(p, &l, pane, 0.0);
        p.over(&l, wider(pane, -0.3), |d, _, a, b| d.mix(BEHIND, ramp(out(pane, a, b), -0.25, -0.4)));
    }
    let [w, h, z] = SLIT;
    for t in [-1.0, 1.0] {
        let x = t * c.door_x();
        frame(p, &l, around(x, c.z(z), w, h), -0.25);
        p.joint(&l, [x + t * 2.2, 13.4], [x + t * 2.2, c.z(37.1)], 0.16);
        p.raise(&l, around(x - t * 0.3, 18.2, 3.6, 7.4), -0.14, 0.4);
        let lock = around(x - t * 2.1, c.z(21.9), 0.7, 2.4);
        p.over(&l, lock, |d, s, a, b| {
            if cover(lock, a, b, 0.1) > 0.5 {
                d.zinc(s);
                d.high += 0.1;
            }
        });
    }
}

fn top(p: &mut Canvas, c: &Car) {
    let r = p.lay_by(&[ROOF], |s| [s.at.x, s.at.y]);
    let b = c.f.body;
    let n = (b / PITCH) as i32;
    p.over(&r, [[-b - 1.0, b + 1.0], [-20.0, 20.0]], |d, s, a, y| {
        let k = (a / PITCH + 0.5).floor();
        let off = (a - (k + 0.5) * PITCH).abs().min((a - (k - 0.5) * PITCH).abs());
        d.light(0.97 + 0.06 * NOISE.pick((k + 70.0) as usize, 5));
        if a.abs() < (n as f32 + 0.6) * PITCH {
            // a weld, ground flat, and the sheet a little hollow beside it
            let weld = ramp(off, 0.26, 0.1);
            d.high += 0.1 * weld;
            d.light(1.0 + 0.1 * weld - 0.12 * ramp(off, 0.8, 0.3) * (1.0 - weld));
        }
        let streak = NOISE.at(a * 1.3, y * 0.06) * 0.6 + NOISE.at(a * 3.7 + 9.0, y * 0.1) * 0.4;
        // brown dust of the brakes and the wires, washed down the sides
        d.mix([88, 76, 64], 0.34 * ramp(y.abs(), 14.0, 3.0) * (0.6 + 0.6 * NOISE.rough(a * 0.15, y * 0.25)));
        d.mix(SOOT, 0.22 * ramp(streak, 0.5, 0.8) * (1.0 - s.n.z * 0.4));
        d.mix(DUST, 0.12 * ramp(y.abs(), 13.0, 17.6));
        for &x in &c.vents {
            d.mix(SOOT, 0.3 * ramp((a - x).abs().max(y.abs()), 4.2, 1.4));
        }
    });
}

fn end(p: &mut Canvas, c: &Car) {
    let e = p.lay(&[END]);
    let door = [[-4.6, 4.6], [13.4, c.z(36.6)]];
    let pane = around(0.0, c.z(29.2), 4.6, 8.6);
    p.over(&e, door, |d, s, a, b| {
        if s.n.x.abs() < 0.9 || s.at.x.abs() > c.f.body + 0.1 || cover(door, a, b, 0.1) < 0.5 {
            return;
        }
        d.painted(s, [128, 130, 126]);
        d.high += 0.14 * cover(wider(pane, 0.5), a, b, 0.1);
        d.mix([60, 62, 62], cover(wider(pane, 0.4), a, b, 0.1));
        d.mix(BEHIND, cover(pane, a, b, 0.1));
    });
    p.runs(&e, [[-17.0, 17.0], [14.0, c.z(38.4)]], GRIME, 0.45, 21.0);
}

fn double_doors(p: &mut Canvas, c: &Car) {
    let l = p.lay(&[DOOR]);
    let belt = c.z(BELT);
    for a in c.doors() {
        let [[x0, x1], [z0, z1]] = a;
        let x = (x0 + x1) * 0.5;
        p.joint(&l, [x, z0], [x, z1], 0.3);
        for s in [-1.0, 1.0] {
            let mid = x + s * WIDE * 0.5;
            let [w, h, z] = HATCH;
            frame(p, &l, around(x + s * 3.1, c.z(z), w, h), -0.15);
            // each leaf folds once more
            p.joint(&l, [x + s * 5.6, z0], [x + s * 5.6, z1], 0.14);
            p.raise(&l, [[mid - 3.2, mid + s + 0.4], [z0 + 1.2, belt - 3.0]], -0.16, 0.4);
        }
        let kick = [[x0 + 0.2, x1 - 0.2], [z0 + 0.1, z0 + 1.0]];
        p.over(&l, kick, |d, s, a, b| {
            if cover(kick, a, b, 0.1) > 0.5 {
                d.zinc(s);
                d.light(0.7);
            }
        });
        let rub = around(x, 19.6, 6.0, 8.0);
        p.over(&l, rub, |d, _, a, b| {
            let near = 1.0 - ((a - x) / 3.0).hypot((b - 19.6) / 4.0).min(1.0);
            d.mix([112, 110, 104], 0.3 * near * ramp(NOISE.rough(a * 1.1, b * 0.9), 0.42, 0.62));
        });
        p.runs(&l, [[x0, x1], [z0, z1]], GRIME, 0.22, 41.0);
    }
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
                let raise = Family::LateEurope.raise(height);
                let c = Car::new(length, raise, mail);
                for m in [shell(&c), leaves(&c)] {
                    assert_eq!(closed(&m), Ok(()), "{length} {height} {mail}");
                }
                let m = shell(&c);
                let most = |k: usize| m.positions.iter().map(|p| p[k]).fold(f32::MIN, f32::max);
                let least = |k: usize| m.positions.iter().map(|p| p[k]).fold(f32::MAX, f32::min);
                assert!((most(0) - length * 0.5).abs() < 0.01 && (least(0) + length * 0.5).abs() < 0.01);
                assert!(most(1) < 19.6 && least(1) > -19.6 && least(2) > 4.5, "{} {}", most(1), least(2));
                assert!(most(2) < raise.up(45.7) + 1.4, "{}", most(2));
            }
        }
    }

    #[test]
    fn what_is_drawn_of_it_stays_small() {
        for (length, mail, most) in [(98.3, false, 3400), (98.3, true, 3800), (139.5, false, 4000), (139.5, true, 4800)] {
            let b = build(length, Family::LateEurope.raise(0), mail);
            let count: usize = b.meshes.iter().take(3).map(|m| m.triangles.len()).sum();
            assert!(count < most, "{length} {mail}: {count} triangles");
        }
    }
}
