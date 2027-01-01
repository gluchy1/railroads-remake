//! The American streamliners of stainless steel, from 1935: the coach and the car for mail and baggage.
//! Broad flutes below, a smooth band with the windows, fine flutes from there over the roof, corners
//! rolled round, a skirt between the bogies. The flutes are relief: what they show is the sky above and
//! the ground below. X runs along the car, Y to its left, Z up from the rails; 13 units are a metre.
use crate::bake::shapes::{bar, block, bogies, drum, grab, loft, plate, rods};
use crate::bake::stuff::{DUST, GRIME, NOISE, ramp};
use crate::bake::{Area, Built, Canvas, Dab, Lay, Plan, Share, Spot, Wear, alike, around, bake, cover, mark};
use crate::raise::Raise;
use crate::riders::{Light, Pose, UNIFORM, Who, mix, rider, seat};
use crate::steel::Picture;
use crate::wagon_model::Mesh;
use macroquad::math::{Vec3, vec3};

const WALL: u8 = 1;
/// What is seen in the openings of the wall: glass and the doors at the ends.
const LEAF: u8 = 2;
const RIM: u8 = 3;
const ROOF: u8 = 4;
/// The round corners.
const POST: u8 = 5;
const END: u8 = 6;
const FLOOR: u8 = 7;
const IRON: u8 = 8;
const VENT: u8 = 9;
const RAIL: u8 = 10;
const STEP: u8 = 11;
const SKIRT: u8 = 12;
const BELLOWS: u8 = 13;
const PLATE: u8 = 14;
const LAMP: u8 = 15;
/// The big doors, and what is behind them.
const SLIDE: u8 = 16;
const ROOM: u8 = 17;

const SIDE: f32 = 18.3;
const FLOOR_Z: f32 = 12.0;
const EAVE: f32 = 39.0;
const DEEP: f32 = 0.5;
/// The radius of the corners of the body.
const TURN: f32 = 3.0;
/// From the end of the body to the middle of a door.
const DOOR_X: f32 = 10.0;
const DOOR: [f32; 2] = [7.4, 37.3];
const STRIPE: [f32; 2] = [19.5, 23.5];
/// Where the letter board begins, if a colour was chosen for it: from over the windows up to where the roof
/// bends in, half as high as a window. So it is on the cars of the Southern Pacific in "The Sunset at Houston
/// -- 3 Photos (31191121886).jpg" on Wikimedia Commons.
const BOARD: f32 = 35.9;
const PITCH: f32 = 13.0;
/// Half the width of the opening for mail and baggage, and from where to where it reaches.
const WIDE: f32 = 16.0;
const TALL: [f32; 2] = [12.9, 37.8];
/// The roof from the gutter to the crown.
const ARC: [(f32, f32); 6] = [(SIDE, EAVE), (17.8, 41.8), (16.0, 44.4), (12.8, 46.1), (7.0, 47.1), (0.0, 47.4)];
/// On the roof the flutes end here: the crown is smooth.
const CROWN: f32 = 7.0;
/// From flute to flute, below the windows and above them.
const BROAD: f32 = 2.1;
const FINE: f32 = 0.86;

/// A window: its middle, width and height, and which picture of the glass it shows on each side.
#[derive(Clone, Copy)]
struct Pane {
    x: f32,
    z: f32,
    w: f32,
    h: f32,
    of: What,
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    Seats,
    Door,
    Mail,
    /// In the big doors, which come and go.
    Slide,
}

struct Car {
    mail: bool,
    /// Is its letter board painted?
    board: bool,
    /// Half the length between the couplings, and of the body without the bellows.
    half: f32,
    body: f32,
    up: Raise,
    panes: Vec<Pane>,
    vents: Vec<f32>,
}

impl Car {
    fn new(mail: bool, length: f32, up: Raise, board: bool) -> Self {
        let half = length * 0.5;
        let body = half - 4.0;
        let mut panes: Vec<Pane> = [-1.0, 1.0].map(|s| Pane { x: s * (body - DOOR_X), z: 30.0, w: 6.0, h: 9.0, of: What::Door }).into();
        if mail {
            for s in [-1.0, 1.0] {
                let first = (body * 0.45).max(WIDE + 5.4);
                for x in [first, first + PITCH].into_iter().filter(|x| *x <= body - 19.0) {
                    panes.push(Pane { x: s * x, z: 31.0, w: 7.0, h: 6.0, of: What::Mail });
                }
                panes.push(Pane { x: s * 6.0, z: 31.0, w: 8.0, h: 6.0, of: What::Slide });
            }
        } else {
            let count = ((2.0 * body - 38.0) / PITCH).floor() as i32;
            let seats = |i| Pane { x: (i as f32 - (count - 1) as f32 * 0.5) * PITCH, z: 30.0, w: 9.0, h: 9.0, of: What::Seats };
            panes.extend((0..count).map(seats));
        }
        let last = ((body - 15.0) / 38.0).floor() as i32;
        Self { mail, board, half, body, up, panes, vents: (-last..=last).map(|i| i as f32 * 38.0).collect() }
    }

    /// Where a height of the lowest car lies on this one.
    fn z(&self, z: f32) -> f32 {
        self.up.up(z)
    }

    fn pane(&self, p: &Pane) -> Area {
        around(p.x, self.z(p.z), p.w, p.h)
    }

    fn door(&self, s: f32) -> Area {
        let x = s * (self.body - DOOR_X);
        [[x - DOOR[0] * 0.5, x + DOOR[0] * 0.5], [13.1, self.z(DOOR[1])]]
    }

    fn slide(&self) -> Area {
        [[-WIDE, WIDE], [TALL[0], self.z(TALL[1])]]
    }

    /// The middle of a bogie.
    fn pin(&self) -> f32 {
        self.half - PIN
    }

    /// Half the length of the skirt at its top.
    fn skirt(&self) -> f32 {
        self.body - 33.0
    }
}

/// As that of the other coaches, but the steps are wider.
pub const PIN: f32 = 27.0;

/// So many points has a round corner.
const BEND: usize = 5;
const ALL: usize = BEND * 4;

/// A rectangle with round corners, from its right side on to the left around.
fn outline([[x0, x1], [z0, z1]]: Area, r: f32) -> [[f32; 2]; ALL] {
    let (x, z, a, b) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5, (x1 - x0) * 0.5 - r, (z1 - z0) * 0.5 - r);
    std::array::from_fn(|k| {
        let (s, t) = ([1.0, -1.0, -1.0, 1.0][k / BEND], [1.0, 1.0, -1.0, -1.0][k / BEND]);
        let turn = (k / BEND) as f32 * 90.0 + (k % BEND) as f32 * 90.0 / (BEND - 1) as f32;
        let (up, along) = turn.to_radians().sin_cos();
        [x + s * a + along * r, z + t * b + up * r]
    })
}

/// The wall on the side `s` with openings, each with the radius of its corners.
fn sheet(m: &mut Mesh, s: f32, [[x0, x1], [z0, z1]]: Area, holes: &[(Area, f32)]) {
    let mut holes = holes.to_vec();
    holes.sort_by(|a, b| a.0[0][0].total_cmp(&b.0[0][0]));
    let at = |[x, z]: [f32; 2], deep: f32| vec3(x, s * (SIDE - deep), z);
    let out = Vec3::Y * s;
    let both = |m: &mut Mesh, points: &[[f32; 2]]| {
        for (deep, n, part) in [(0.0, out, WALL), (DEEP, -out, RIM)] {
            m.face(&points.iter().map(|&p| at(p, deep)).collect::<Vec<_>>(), n, |_| mark(part));
        }
    };
    let edge = |m: &mut Mesh, a: [f32; 2], b: [f32; 2], n: Vec3| {
        m.face(&[at(a, 0.0), at(b, 0.0), at(b, DEEP), at(a, DEEP)], n, |_| mark(RIM));
    };
    // each opening in a strip of its own, plain wall between them
    let gap = |k: usize| {
        let before = if k == 0 { x0 } else { holes[k - 1].0[0][1] };
        let after = holes.get(k).map_or(x1, |h| h.0[0][0]);
        let room = ((after - before) * 0.5).min(0.4);
        [if k == 0 { x0 } else { before + room }, if k == holes.len() { x1 } else { after - room }]
    };
    let gaps: Vec<[f32; 2]> = (0..=holes.len()).map(gap).collect();
    let strips = gaps.iter().map(|g| (*g, None)).chain((0..holes.len()).map(|k| ([gaps[k][1], gaps[k + 1][0]], Some(k))));
    for ([a, b], hole) in strips.filter(|([a, b], _)| b - a > 0.001) {
        let corners = [[b, z1], [a, z1], [a, z0], [b, z0]];
        match hole {
            None => both(m, &corners),
            Some(k) => {
                let ring = outline(holes[k].0, holes[k].1);
                for c in 0..4 {
                    for i in c * BEND..(c + 1) * BEND - 1 {
                        both(m, &[corners[c], ring[i], ring[i + 1]]);
                    }
                    both(m, &[corners[c], corners[(c + 1) % 4], ring[(c + 1) * BEND % ALL], ring[(c + 1) * BEND - 1]]);
                }
                for i in 0..ALL {
                    let (p, q) = (ring[i], ring[(i + 1) % ALL]);
                    edge(m, p, q, vec3(p[1] - q[1], 0.0, q[0] - p[0]).normalize());
                }
            }
        }
        edge(m, corners[0], corners[1], Vec3::Z);
        edge(m, corners[2], corners[3], -Vec3::Z);
    }
    edge(m, [x0, z0], [x0, z1], -Vec3::X);
    edge(m, [x1, z0], [x1, z1], Vec3::X);
}

fn shell(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let eave = c.z(EAVE);
    let long = c.body - TURN;
    // what is in the openings, and the floor. Behind the big doors is a room
    let inner = (SIDE - DEEP) * 2.0 - 0.1;
    let core = |m: &mut Mesh, [x0, x1]: [f32; 2]| {
        let from = m.normals.len();
        block(m, vec3((x0 + x1) * 0.5, 0.0, (FLOOR_Z + eave) * 0.5), vec3(x1 - x0, inner, eave - FLOOR_Z), mark(FLOOR));
        for i in from..m.normals.len() {
            if m.normals[i][0].abs() > 0.9 {
                m.uvs[i] = mark(ROOM);
            }
        }
    };
    let mut holes: Vec<(Area, f32)> =
        c.panes.iter().filter(|p| matches!(p.of, What::Seats | What::Mail)).map(|p| (c.pane(p), 1.5)).collect();
    holes.extend([-1.0, 1.0].map(|s| (c.door(s), 0.9)));
    if c.mail {
        core(m, [-long, -WIDE]);
        core(m, [WIDE, long]);
        let [_, [z0, z1]] = c.slide();
        block(m, vec3(0.0, 0.0, (FLOOR_Z + z0) * 0.5), vec3(WIDE * 2.0, inner, z0 - FLOOR_Z), mark(ROOM));
        for s in [-1.0, 1.0] {
            let from = m.normals.len();
            block(m, vec3(0.0, s * inner * 0.25, (z1 + eave) * 0.5), vec3(WIDE * 2.0, inner * 0.5, eave - z1), mark(ROOM));
            // the ceiling has its light from the door. (Straight down is where the picture of the light has
            // its corners: there one gets now this one and now that)
            for n in m.normals[from..].iter_mut().filter(|n| n[2] < -0.9) {
                *n = vec3(0.3, s * 0.55, -0.7).normalize().to_array();
            }
        }
        block(m, vec3(0.0, 0.0, (z0 + z1) * 0.5), vec3(WIDE * 2.0, 9.0, z1 - z0), mark(ROOM));
        holes.push((c.slide(), 0.4));
    } else {
        core(m, [-long, long]);
    }
    for s in [-1.0, 1.0] {
        sheet(m, s, [[-long, long], [FLOOR_Z, eave]], &holes);
        for t in [-1.0, 1.0] {
            let [[x0, x1], [z0, z1]] = c.door(t);
            let (mid, size) = (vec3((x0 + x1) * 0.5, s * (SIDE - DEEP - 0.1), (z0 + z1) * 0.5), vec3(x1 - x0 + 0.2, 0.2, z1 - z0 + 0.2));
            block(m, mid, size, mark(LEAF));
        }
    }
    top(m, c);
    entrances(m, c);
    below(m, c);
    ends(m, c);
    mesh
}

/// The roof and the round corners, which go up into it.
fn top(m: &mut Mesh, c: &Car) {
    let long = c.body - TURN;
    let both = |half: &[(f32, f32)]| -> Vec<(f32, f32)> {
        half.iter().copied().chain(half.iter().rev().filter(|p| p.0 > 0.0).map(|p| (-p.0, p.1))).collect()
    };
    let arc = ARC.map(|(y, z)| (y, c.z(z)));
    let roof = both(&arc);
    loft(m, [-long, long], [&roof, &roof], |i| (1..=9).contains(&i), |i| mark(if i == 10 { FLOOR } else { ROOF }), mark(ROOF));
    // the corners in three steps
    let eave = c.z(EAVE);
    let whole: Vec<(f32, f32)> = [(SIDE, FLOOR_Z)].into_iter().chain(arc).collect();
    let step = |turn: f32| {
        let (sin, cos) = turn.to_radians().sin_cos();
        let narrow = (SIDE - TURN * (1.0 - cos)) / SIDE;
        let low = |z: f32| if z > eave { eave + (z - eave) * (1.0 - 0.1 * (1.0 - cos)) } else { z };
        (long + TURN * sin, both(&whole.iter().map(|&(y, z)| (y * narrow, low(z))).collect::<Vec<_>>()))
    };
    let steps = [0.0, 30.0, 60.0, 90.0].map(step);
    let part = |i: usize| match i {
        0 | 11 => mark(POST),
        12 => mark(FLOOR),
        _ => mark(ROOF),
    };
    for s in [-1.0, 1.0] {
        let from = m.normals.len();
        for w in steps.windows(2) {
            loft(m, [s * w[0].0, s * w[1].0], [&w[0].1, &w[1].1], |i| (1..=11).contains(&i), part, mark(FLOOR));
        }
        // round the short way too
        for i in from..m.normals.len() {
            let n = Vec3::from(m.normals[i]);
            if m.uvs[i][0] == f32::from(FLOOR) {
                continue;
            }
            let sin = ((m.positions[i][0].abs() - long) / TURN).clamp(0.0, 0.94);
            let across = vec3(0.0, n.y, n.z).normalize_or(Vec3::Z);
            let steep = if m.uvs[i][0] == f32::from(ROOF) { across.y.abs() } else { 1.0 };
            m.normals[i] = (across * (1.0 - sin * sin).sqrt() + Vec3::X * s * sin * steep).normalize().to_array();
        }
    }
    // the ends themselves, in halves: each is one of the other end's
    let (_, edge) = &steps[3];
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            let half = edge.iter().filter(|p| p.0 >= 0.0).map(|&(y, z)| vec3(s * (c.body - 0.1), t * y, z));
            let half: Vec<Vec3> = half.chain([vec3(s * (c.body - 0.1), 0.0, FLOOR_Z)]).collect();
            plate(m, &half, Vec3::X * s * 0.16, mark(END), mark(END));
        }
    }
    // the gutter
    for s in [-1.0, 1.0] {
        let at = |x: f32| vec3(x, s * (SIDE + 0.02), eave);
        bar(m, at(-long), at(long), Vec3::Z, [0.5, 0.7], mark(RAIL));
    }
    for &x in &c.vents {
        // a low hatch with the grilles of the cooling plant
        let z = c.z(47.4);
        block(m, vec3(x, 0.0, z), vec3(17.0, 12.0, 0.9), alike(PLATE));
        let ring = |y: f32, z: f32| [(y, z), (-y, z)];
        let hood: Vec<(f32, f32)> = [ring(5.4, z + 0.2), ring(5.4, z + 1.3), ring(4.4, z + 2.1)].map(|r| r[0]).into();
        let hood = both(&hood);
        let short = |x0: f32, x1: f32, by: f32, m: &mut Mesh| {
            let low: Vec<(f32, f32)> = hood.iter().map(|&(y, v)| (y, z + (v - z) * by)).collect();
            loft(m, [x0, x1], [&hood, &low], |_| false, |_| alike(VENT), alike(VENT));
        };
        short(x - 6.6, x + 6.6, 1.0, m);
        for s in [-1.0, 1.0] {
            short(x + s * 6.5, x + s * 8.0, 0.45, m);
        }
    }
    for s in [-1.0, 1.0] {
        // a pipe with its cap
        let x = s * (c.body * 0.66).floor();
        let z = c.z(47.0);
        drum(m, vec3(x, 2.0, z), vec3(x, 2.0, z + 1.6), 0.7, 8, alike(IRON));
        drum(m, vec3(x, 2.0, z + 1.5), vec3(x, 2.0, z + 2.0), 1.2, 8, alike(IRON));
    }
}

/// Steps and rails at the four doors.
fn entrances(m: &mut Mesh, c: &Car) {
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            let x = t * (c.body - DOOR_X);
            for by in [-3.7, 3.4] {
                let at = |y: f32, z: f32| vec3(x + by, s * y, z);
                plate(m, &[at(14.0, 12.2), at(17.7, 12.2), at(18.3, 6.2), at(16.2, 6.2)], Vec3::X * 0.3, alike(STEP), alike(STEP));
            }
            for (y, z) in [(15.6, 9.4), (17.0, 6.5)] {
                block(m, vec3(x, s * y, z), vec3(6.8, 2.5, 0.4), alike(STEP));
            }
            block(m, vec3(x, s * (SIDE - 0.1), 12.75), vec3(7.8, 1.0, 0.5), alike(RAIL));
            for by in [-4.6, 4.6] {
                grab(m, vec3(x + by, s * SIDE, c.z(22.0)), Vec3::Z, Vec3::Y * s, [13.0, 0.95], 0.2, alike(RAIL));
            }
        }
    }
    if c.mail {
        // the sills of the big doors
        for s in [-1.0, 1.0] {
            block(m, vec3(0.0, s * (SIDE + 0.1), TALL[0] - 0.3), vec3(WIDE * 2.0 + 1.6, 1.0, 0.6), mark(RAIL));
        }
    }
}

/// The skirt between the bogies and what is seen beside and under it.
fn below(m: &mut Mesh, c: &Car) {
    let span = c.skirt();
    let corner = |s: f32, t: f32, top: bool| {
        if top { vec3(s * span, t * (SIDE - 0.1), FLOOR_Z + 0.2) } else { vec3(s * (span - 5.5), t * 16.9, 5.0) }
    };
    for s in [-1.0, 1.0] {
        let side = [corner(-1.0, s, true), corner(1.0, s, true), corner(1.0, s, false), corner(-1.0, s, false)];
        m.face(&side, vec3(0.0, s, -1.3 / 7.2).normalize(), |_| mark(SKIRT));
        let tip = [corner(s, -1.0, true), corner(s, 1.0, true), corner(s, 1.0, false), corner(s, -1.0, false)];
        m.face(&tip, vec3(s, 0.0, -0.76).normalize(), |_| mark(IRON));
        let level = [corner(1.0, 1.0, s > 0.0), corner(-1.0, 1.0, s > 0.0), corner(-1.0, -1.0, s > 0.0), corner(1.0, -1.0, s > 0.0)];
        m.face(&level, Vec3::Z * s, |_| mark(FLOOR));
    }
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
        // half of the middle beam, the beams over the bogies, the pipe for steam, the rods of the brakes
        block(m, at(0.0, 2.0, 10.9), vec3(c.body * 2.0 - 1.0, 4.0, 2.6), mark(IRON));
        for x in [c.pin(), c.pin() - 9.0, c.pin() + 9.0] {
            let high = if x == c.pin() { 9.4 } else { 10.8 };
            let wide = if x == c.pin() { 2.4 } else { 0.6 };
            let outline = [at(x, 0.0, 12.3), at(x, 17.4, 12.3), at(x, 17.4, 11.2), at(x, 5.0, high), at(x, 0.0, high)];
            plate(m, &outline, vec3(s * wide, 0.0, 0.0), alike(IRON), alike(IRON));
        }
        block(m, at(0.0, SIDE - 1.4, 11.6), vec3(c.body * 2.0 - 28.0, 0.7, 1.2), mark(IRON));
        rods(m, &[at(-c.body + 1.0, 6.2, 10.8), at(c.body - 1.0, 6.2, 10.8)], 0.36, mark(IRON));
        rods(m, &[at(span - 3.0, 9.0, 8.6), at(c.pin() - 3.0, 5.4, 8.6)], 0.22, mark(IRON));
        drum(m, at(span + 0.4, 6.9, 9.6), at(span + 0.4 + 3.4, 6.9, 9.6), 1.7, 8, alike(IRON));
    }
}

fn ends(m: &mut Mesh, c: &Car) {
    let top = c.z(39.4);
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
        let face = c.half - 0.6;
        block(m, at((c.body + c.half) * 0.5 - 0.1, 0.0, 14.0), vec3(c.half - c.body - 0.3, 11.4, 0.4), alike(STEP));
        // folds of rubber around the way through
        let fold = (face - c.body) / 3.0;
        for k in 0..3 {
            let (x0, x1) = (c.body + fold * k as f32, c.body + fold * (k + 1) as f32);
            let mid = (x0 + x1) * 0.5;
            for t in [-1.0, 1.0] {
                let ring = [at(x0, t * 7.0, 13.6), at(mid, t * 8.4, 13.6), at(x1, t * 7.0, 13.6), at(mid, t * 5.8, 13.6)];
                plate(m, &ring, Vec3::Z * (top - 13.6), alike(BELLOWS), alike(BELLOWS));
            }
            let v = |x: f32, z: f32| at(x, -8.4, z);
            let ring = [v(x0, top - 0.5), v(mid, top + 0.9), v(x1, top - 0.5), v(mid, top - 1.6)];
            plate(m, &ring, Vec3::Y * s * 16.8, alike(BELLOWS), alike(BELLOWS));
        }
        // the frame that meets that of the next car
        for t in [-1.0, 1.0] {
            block(m, at(c.half - 0.3, t * 7.1, (top + 12.7) * 0.5), vec3(0.6, 2.4, top + 0.9 - 12.7), alike(PLATE));
        }
        block(m, at(c.half - 0.3, 0.0, top - 0.3), vec3(0.58, 11.9, 1.5), alike(PLATE));
        // coupler and hoses
        bar(m, at(c.body - 3.0, 0.0, 10.2), at(c.half - 1.4, 0.0, 10.2), Vec3::Z, [1.9, 1.7], alike(IRON));
        block(m, at(c.half - 0.75, 0.3, 10.2), vec3(1.5, 2.7, 2.6), alike(IRON));
        block(m, at(c.body + 0.1, 0.0, 10.8), vec3(1.6, 5.0, 3.0), alike(IRON));
        for (y, r) in [(4.0, 0.4), (-3.6, 0.3), (-5.0, 0.3)] {
            let bends =
                [at(c.body - 0.2, y, 11.4), at(c.body + 1.7, y, 10.4), at(c.body + 2.2, y * 0.9, 7.6), at(c.half - 0.6, y * 0.72, 6.8)];
            rods(m, &bends, r, alike(BELLOWS));
        }
        for t in [-1.0, 1.0] {
            // the rail that goes around the corner, a lamp over it
            let (y, z) = (t * 12.2, c.z(26.0));
            rods(
                m,
                &[at(c.body - 0.1, y, z), at(c.body + 0.9, y, z), at(c.body + 0.9, y, 14.6), at(c.body - 0.1, y, 14.6)],
                0.2,
                alike(RAIL),
            );
            let lamp = at(c.body + 0.5, t * 13.2, c.z(36.2));
            block(m, lamp, vec3(1.2, 1.5, 2.0), alike(LAMP));
            drum(m, lamp + Vec3::X * s * 0.5, lamp + Vec3::X * s, 0.66, 8, alike(LAMP));
        }
    }
}

/// The big doors, shut: two leaves on each side.
fn leaves(c: &Car) -> Mesh {
    let mut m = Mesh::default();
    if c.mail {
        let [[x0, x1], [z0, z1]] = c.slide();
        for s in [-1.0, 1.0] {
            let size = vec3(x1 - x0 - 0.02, 0.4, z1 - z0 - 0.02);
            block(&mut m, vec3(0.0, s * (SIDE - 0.42), (z0 + z1) * 0.5), size, mark(SLIDE));
        }
        // nobody sees them from inside
        m.triangles.retain(|t| m.normals[t[0] as usize][1] * m.positions[t[0] as usize][1] >= 0.0);
    }
    m
}

/// The picture of the glass: two rows with sixteen windows, and one with those of doors and mail cars.
const GLASS: [usize; 2] = [1024, 384];
const SEATS: usize = 16;

/// The place of a window on it: left, top, width and height.
fn tile(k: usize) -> [f32; 4] {
    match k {
        0..SEATS => [(k % 8 * 128) as f32 + 2.0, (k / 8 * 128) as f32 + 2.0, 124.0, 124.0],
        16 | 17 => [(k - 16) as f32 * 88.0 + 2.0, 258.0, 84.0, 124.0],
        18..=21 => [(k - 18) as f32 * 152.0 + 180.0, 258.0, 148.0, 111.0],
        _ => [792.0, 258.0, 93.0, 124.0],
    }
}

/// All panes, and those of an empty car, whose big doors are open.
fn glass(c: &Car) -> [Mesh; 2] {
    let on = |k: usize, a: f32, b: f32| {
        let [x, y, w, h] = tile(k);
        [(x + 0.5 + a * (w - 1.0)) / GLASS[0] as f32, (y + 0.5 + (1.0 - b) * (h - 1.0)) / GLASS[1] as f32]
    };
    [true, false].map(|all| {
        let mut m = Mesh::default();
        let (mut seats, mut mails, mut slides) = (0, 0, 0);
        for (i, p) in c.panes.iter().enumerate().filter(|(_, p)| all || p.of != What::Slide) {
            for s in [-1.0, 1.0] {
                let (k, y) = match p.of {
                    // who sits there differs along the car and from side to side
                    What::Seats => ((seats * 5 + if s > 0.0 { 9 } else { 0 }) % SEATS, SIDE - DEEP + 0.14),
                    What::Door => (16 + (i + usize::from(s > 0.0)) % 2, SIDE - DEEP + 0.14),
                    What::Mail => ([19, 18, 21, 19][(mails + if s > 0.0 { 1 } else { 0 }) % 4], SIDE - DEEP + 0.14),
                    What::Slide => (20 + (slides + usize::from(s > 0.0)) % 2, SIDE - 0.1),
                };
                let area = c.pane(p);
                let points = outline(area, 1.5).map(|[x, z]| vec3(x, s * y, z));
                let [[x0, x1], [z0, z1]] = area;
                m.face(&points, Vec3::Y * s, |v| on(k, 0.5 - s * (v.x - p.x) / (x1 - x0), (v.z - z0) / (z1 - z0)));
            }
            seats += usize::from(p.of == What::Seats);
            mails += usize::from(p.of == What::Mail);
            slides += usize::from(p.of == What::Slide);
        }
        for s in [-1.0, 1.0] {
            let z = c.z(30.0);
            let points = outline([[-3.0, 3.0], [z - 4.0, z + 4.0]], 1.0).map(|[y, z]| vec3(s * (c.body + 0.2), y, z));
            m.face(&points, Vec3::X * s, |p| on(22, 0.5 + s * p.y / 6.0, (p.z - z) / 8.0 + 0.5));
        }
        m
    })
}

/// A car of this length between the couplings and as high as `up` says: the car, its big doors, all
/// its glass and that of an empty one, and the pictures of the glass, dark and lit. It is all steel but
/// for the stripe, and with `board` the letter board too has a colour: the main one.
pub fn build(mail: bool, length: f32, up: Raise, board: bool) -> Built {
    let c = Car::new(mail, length, up, board);
    let (mut shell, mut leaves) = (shell(&c), leaves(&c));
    let fine = |part: u8| match part {
        FLOOR => 0.15,
        IRON | BELLOWS => 0.45,
        STEP | RAIL | RIM => 0.6,
        ROOM => 0.7,
        _ => 1.0,
    };
    let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 11.6, fine: &fine, also: &[&bogies([c.pin(), -c.pin()])], loose: 1 };
    let mut meshes = vec![&mut shell];
    if mail {
        meshes.push(&mut leaves);
    }
    let baked = bake(&mut meshes, &plan, |p| paint(p, &c));
    let more = [false, true].map(|full| Picture::Packed(crate::dds::pack(GLASS[0], GLASS[1], &glass_picture(full))));
    let [all, dark] = glass(&c);
    let mut meshes = vec![shell, all];
    if mail {
        meshes.extend([leaves, dark]);
    }
    Built { meshes, baked, more: more.into() }
}

/// Steel that is not fluted: brushed, a little duller, with a calm shine.
fn satin(d: &mut Dab, s: &Spot) {
    d.stainless(s);
    // (rolled smooth: the marks of the brush are faint)
    d.rgb = d.rgb.lerp(Vec3::splat(144.0), 0.55) * Vec3::new(0.965, 0.945, 0.97);
    d.mirror += (98.0 - d.mirror) * 0.55;
    d.mirror *= 0.7;
    d.shine *= 0.9;
    d.cool = 1.0;
    if s.n.z.abs() < 0.5 {
        d.lean = 0.36;
    }
}

fn dark_rubber(d: &mut Dab) {
    let high = d.high;
    *d = Dab { rgb: Vec3::splat(35.0), shine: 46.0, mirror: 16.0, high, ..Dab::default() };
}

/// Round flutes side by side in an area, closed at their ends. `pitch` is about how wide one is.
fn flutes(p: &mut Canvas, lay: &Lay, area: Area, pitch: f32) {
    let [[a0, a1], [b0, b1]] = area;
    // fine ones are eight texels wide, the same for all
    let pitch = if pitch == FINE { p.texel() * 8.0 } else { (b1 - b0) / ((b1 - b0) / pitch).round() };
    let fine = pitch < 1.5;
    p.over(lay, area, |d, s, a, b| {
        if a < a0 || a > a1 || b < b0 || b > b1 {
            return;
        }
        let t = ((b - b0) / pitch).fract() - 0.5;
        let round = 1.0 - 4.0 * t * t;
        let shut = ramp((a - a0).min(a1 - a), 0.0, 0.2);
        d.stainless(s);
        d.fine = fine;
        if fine {
            // (nor marks of the brush: from afar the roof is to be calm)
            d.rgb = Vec3::splat(162.0);
            d.mirror = 98.0;
        }
        // polished steel is as dark or light as what is seen in it
        d.rgb *= Vec3::new(0.9, 0.88, 0.905) * (1.0 - if fine { 0.0 } else { 0.4 } * ramp(t.abs(), 0.36, 0.5));
        d.shine *= 0.85;
        d.mirror *= if fine { 0.85 } else { 1.12 };
        d.cool = 1.0;
        d.lean = if s.n.z.abs() < 0.5 { 0.38 } else { 0.0 };
        d.high += pitch * 0.18 * round * shut;
    });
}

/// A round bead along the car that hides the joint of two sheets.
fn bead(p: &mut Canvas, lay: &Lay, area: Area) {
    let [[a0, a1], [b0, b1]] = area;
    p.over(lay, area, |d, s, a, b| {
        if a < a0 || a > a1 || b < b0 || b > b1 {
            return;
        }
        let t = (b - b0) / (b1 - b0) - 0.5;
        d.stainless(s);
        d.cool = 1.0;
        d.light(1.1);
        d.high += 0.16 + (b1 - b0) * 0.22 * (1.0 - 4.0 * t * t);
    });
}

/// The rubber that holds a window: inside of `area` nothing is seen past the glass.
fn gasket(p: &mut Canvas, lay: &Lay, area: Area, r: f32) {
    const RUBBER: f32 = 0.62;
    let [[a0, a1], [b0, b1]] = area;
    let (x, z, w, h) = ((a0 + a1) * 0.5, (b0 + b1) * 0.5, (a1 - a0) * 0.5, (b1 - b0) * 0.5);
    let soft = p.texel();
    p.over(lay, [[a0 - 1.8, a1 + 1.8], [b0 - 1.8, b1 + 1.8]], |d, _, a, b| {
        let (dx, dz) = ((a - x).abs() - w + r, (b - z).abs() - h + r);
        let off = dx.max(0.0).hypot(dz.max(0.0)) + dx.max(dz).min(0.0) - r;
        let on = ((RUBBER - off) / soft + 0.5).clamp(0.0, 1.0);
        if on > 0.5 {
            dark_rubber(d);
            let t = (off / RUBBER - 0.5) * 2.0;
            d.high += 0.26 * (1.0 - t * t).max(0.0).sqrt();
        } else {
            // where the sheet is turned in, and dirt that stays there
            d.high -= 0.06 * ramp(off, RUBBER + 0.5, RUBBER);
            d.light(1.0 - 0.3 * ramp(off, RUBBER + 0.55, RUBBER));
        }
    });
}

fn paint(p: &mut Canvas, c: &Car) {
    let clean = Wear { grime: 0.4, dust: 0.25, reach: 18.0, soot: 0.0, rain: 0.05, edges: 0.3, rust: 0.0, shade: 1.0 };
    p.wear = match p.part() {
        WALL | POST | END | SLIDE | LEAF | RIM => clean,
        ROOF => Wear { soot: 0.3, rain: 0.2, dust: 0.0, ..clean },
        VENT | PLATE => Wear { soot: 0.5, grime: 0.7, ..clean },
        SKIRT | STEP => Wear { dust: 0.5, reach: 16.0, grime: 0.6, ..clean },
        FLOOR | IRON => Wear { grime: 0.6, dust: 0.4, reach: 20.0, rain: 0.2, rust: 0.3, ..clean },
        ROOM => Wear { grime: 0.5, dust: 0.0, rain: 0.0, shade: 0.75, ..clean },
        _ => clean,
    };
    p.all(&[WALL, LEAF, POST, END, SKIRT, SLIDE], satin);
    p.all(&[RAIL, STEP], |d, s| {
        d.stainless(s);
        d.cool = 1.0;
        d.light(1.12);
    });
    p.all(&[PLATE, VENT], |d, s| {
        d.zinc(s);
        d.mirror *= 0.6;
    });
    p.all(&[RIM], |d, s| {
        d.stainless(s);
        // (around the windows it is the rubber)
        if s.at.x.abs() < c.body - DOOR_X - 4.0 && !(c.mail && s.at.x.abs() < WIDE + 0.5) {
            dark_rubber(d);
        }
    });
    p.all(&[FLOOR, IRON], |d, s| d.iron(s));
    p.all(&[BELLOWS], |d, s| d.rubber(s));
    let lens = c.body + 0.9;
    p.all(&[LAMP], |d, s| d.painted(s, if s.n.x.abs() > 0.9 && s.at.x.abs() > lens { [150, 34, 26] } else { [46, 46, 48] }));
    side(p, c);
    roof(p, c);
    doors(p, c);
    end(p, c);
    skirt(p, c);
    room(p, c);
}

/// The stripe in the colour of the railroad between its two beads.
fn stripe(p: &mut Canvas, lay: &Lay, c: &Car, [from, to]: [f32; 2]) {
    let [low, high] = STRIPE.map(|z| c.z(z));
    let area = [[from, to], [low, high]];
    p.over(lay, area, |d, s, a, b| {
        if cover(area, a, b, 0.05) < 0.5 {
            return;
        }
        let high = d.high;
        d.painted(s, [196, 196, 196]);
        (d.owner, d.high) = (1.0, high);
    });
    bead(p, lay, [[from, to], [low - 0.5, low]]);
    bead(p, lay, [[from, to], [high, high + 0.5]]);
}

/// The letter board in the colour chosen for the car, on the wall. It goes on over the doors and round the
/// corners, and up on the roof.
fn letter_board(p: &mut Canvas, lay: &Lay, c: &Car, [from, to]: [f32; 2]) {
    let low = c.z(BOARD);
    coloured(p, lay, [[from, to], [low, c.z(EAVE) + 1.0]]);
    bead(p, lay, [[from, to], [low - 0.45, low]]);
}

fn coloured(p: &mut Canvas, lay: &Lay, area: Area) {
    p.over(lay, area, |d, s, a, b| {
        if cover(area, a, b, 0.05) > 0.5 {
            d.high = 0.0;
            d.paint(s);
        }
    });
}

fn side(p: &mut Canvas, c: &Car) {
    let w = p.lay(&[WALL, POST]);
    let long = c.body - TURN;
    let door = c.body - DOOR_X;
    let (low, high) = ([12.9, c.z(STRIPE[0]) - 0.6], [c.z(36.9), c.z(38.75)]);
    // between the doors, and what is left beyond them
    let mut runs = if c.mail { vec![[-door + 5.2, -WIDE - 1.0], [WIDE + 1.0, door - 5.2]] } else { vec![[-door + 5.2, door - 5.2]] };
    for &run in &runs {
        flutes(p, &w, [run, low], BROAD);
    }
    if !c.board {
        flutes(p, &w, [[-long + 0.4, long - 0.4], high], FINE);
    }
    runs.push([-c.half, -door - 4.0]);
    runs.push([door + 4.0, c.half]);
    stripe(p, &w, c, [-c.half, c.half]);
    if !c.board {
        bead(p, &w, [[-long, long], [high[0] - 0.55, high[0] - 0.05]]);
    }
    bead(p, &w, [[-long, long], [12.1, 12.8]]);
    // the corner starts here
    for s in [-1.0, 1.0] {
        p.joint(&w, [s * long, 12.0], [s * long, c.z(EAVE)], 0.16);
        p.rivets(&w, [s * (long - 0.5), 13.4], [s * (long - 0.5), c.z(38.4)], 1.5, 0.13);
    }
    // sheets of the window band between the windows, spot welds along the beads
    let mut joints: Vec<f32> =
        c.panes.windows(2).filter(|w| w[0].of == What::Seats && w[1].of == What::Seats).map(|w| (w[0].x + w[1].x) * 0.5).collect();
    let ends: Vec<f32> = c.panes.iter().filter(|p| p.of == What::Seats || p.of == What::Mail).map(|p| p.x).collect();
    if let (Some(first), Some(last)) = (ends.iter().copied().reduce(f32::min), ends.iter().copied().reduce(f32::max)) {
        joints.extend([first - 5.6, last + 5.6]);
    }
    let band = [c.z(STRIPE[1]) + 0.6, c.z(if c.board { BOARD - 0.5 } else { 36.2 })];
    for &x in &joints {
        p.joint(&w, [x, band[0]], [x, band[1]], 0.13);
        for z in [band[0] + 0.5, band[1] - 0.5] {
            p.rivets(&w, [x - 0.4, z], [x + 0.4, z], 0.8, 0.11);
        }
    }
    p.over(&w, [[-long, long], band], |d, _, a, _| {
        let k = joints.iter().filter(|&&x| x < a).count();
        // no sheet stands quite like the next one
        d.light(0.96 + 0.08 * NOISE.pick(k * 7 + 5, 3));
        d.lean += 0.12 * (NOISE.pick(k * 5 + 2, 8) - 0.5);
    });
    for pane in c.panes.iter().filter(|p| matches!(p.of, What::Seats | What::Mail)) {
        let area = c.pane(pane);
        gasket(p, &w, area, 1.5);
        // what rain washed off the rubber
        for (x, seed) in [(area[0][0], 1.0), (area[0][1], 2.0)] {
            p.runs(&w, [[x - 0.7, x + 0.7], [band[0], area[1][0] - 0.3]], GRIME, 0.4, pane.x * 0.37 + seed);
        }
    }
    // frames of the doors
    let mut frames = vec![c.door(-1.0), c.door(1.0)];
    if c.mail {
        frames.push(c.slide());
    }
    for h in frames {
        let outer = [[h[0][0] - 0.9, h[0][1] + 0.9], [h[1][0] - 0.9, h[1][1] + 0.8]];
        p.over(&w, outer, |d, s, a, b| {
            if cover(outer, a, b, 0.05) > 0.5 {
                satin(d, s);
                d.high += 0.2;
                d.light(1.05);
            }
        });
        for x in outer[0] {
            p.joint(&w, [x, outer[1][0]], [x, outer[1][1]], 0.12);
        }
        let inner = [outer[0][0] + 0.45, outer[0][1] - 0.45];
        for x in inner {
            p.rivets(&w, [x, 14.0], [x, outer[1][1] - 0.6], 1.4, 0.11);
        }
    }
    if c.board {
        letter_board(p, &w, c, [-c.half, c.half]);
    }
    // a plate over the flutes with the number
    let x = if c.mail { (WIDE + door - 4.0) * 0.5 } else { 0.0 };
    let (z, wide) = ((low[0] + low[1]) * 0.5, if c.mail { 6.4 } else { 12.0 });
    let sign = around(x, z, wide, 2.6);
    p.over(&w, sign, |d, s, a, b| {
        if cover(sign, a, b, 0.05) > 0.5 {
            d.high = 0.0;
            satin(d, s);
            d.high += 0.42;
            d.light(1.04);
        }
    });
    for z in [sign[1][0] + 0.25, sign[1][1] - 0.25] {
        p.rivets(&w, [sign[0][0] + 0.3, z], [sign[0][1] - 0.3, z], 1.8, 0.1);
    }
    p.write(&w, [x - if c.mail { 2.4 } else { 3.6 }, z - 0.72], 1.45, if c.mail { 0.86 } else { 1.3 }, "3146", [20, 20, 22]);
}

/// How far a point of the roof lies from the gutter over the sheet, right and left alike.
fn climb(c: &Car, y: f32) -> f32 {
    let mut far = 0.0;
    for w in ARC.windows(2) {
        let [(y0, z0), (y1, z1)] = [w[0], w[1]].map(|(y, z)| (y, c.z(z)));
        let long = (y1 - y0).hypot(z1 - z0);
        let t = (y0 - y.abs()) / (y0 - y1);
        if t <= 1.0 {
            return far + long * t.max(0.0);
        }
        far += long;
    }
    far
}

fn roof(p: &mut Canvas, c: &Car) {
    let long = c.body - TURN;
    let r = p.lay_by(&[ROOF], |s| [s.at.x, climb(c, s.at.y)]);
    let (flat, end) = (climb(c, CROWN), climb(c, 0.0));
    p.all(&[ROOF], |d, s| {
        satin(d, s);
        d.light(0.94);
        d.mirror *= 0.8;
    });
    // sheets as long as a man can carry, their flutes meet at the joints
    let n = (long * 2.0 / 19.0).round();
    let step = long * 2.0 / n;
    let board = climb(c, ARC[1].0);
    flutes(p, &r, [[-long + 0.3, long - 0.3], [if c.board { board + 0.5 } else { 0.5 }, flat]], FINE);
    bead(p, &r, [[-long, long], [flat, flat + 0.5]]);
    if c.board {
        // (by its height: the corners lie further in)
        let (up, all, top) = (p.lay_by(&[ROOF], |s| [s.at.x, s.at.z]), [-c.half, c.half], c.z(ARC[1].1));
        coloured(p, &up, [all, [c.z(EAVE) - 1.0, top]]);
        bead(p, &up, [all, [top, top + 0.45]]);
        // the gutter between both parts of it
        let eave = c.z(EAVE);
        p.all(&[RAIL], |d, s| {
            if s.at.y.abs() > SIDE - 0.5 && (s.at.z - eave).abs() < 0.5 {
                d.paint(s);
            }
        });
    }
    // no black line over the gutter: it is thinner than a point of the screen and would come and go
    p.over(&r, [[-long, long], [0.0, 1.1]], |d, _, _, b| d.light(1.0 + 1.1 * ramp(b, 1.1, 0.3)));
    for k in 0..=n as i32 {
        let x = -long + k as f32 * step;
        p.joint(&r, [x, 0.0], [x, end + 0.5], 0.14);
    }
    // the engine's smoke lies on the crown and runs off with the rain
    p.over(&r, [[-c.half, c.half], [0.0, end + 1.0]], |d, _, a, b| {
        let film = ramp(b, flat * 0.55, end) * (0.35 + 0.5 * NOISE.rough(a * 0.05 + 2.0, b * 0.35));
        d.mix([78, 74, 68], 0.42 * film);
        d.dull(0.5 * film);
        for &x in &c.vents {
            let near = ramp((a - x).abs(), 15.0, 7.0) * ramp(b, end - 11.0, end - 4.0);
            d.mix(GRIME, 0.3 * near);
            d.dull(0.4 * near);
        }
    });
    p.runs(&r, [[-long, long], [1.0, end - 5.0]], GRIME, 0.2, 9.0);
    // the hatch: slits on its sides, a grille on top
    let v = p.lay(&[VENT]);
    p.all(&[VENT], |d, s| {
        if s.n.z > 0.9 {
            let [a, b] = [s.at.x, s.at.y];
            let mesh = ((a * 6.0).sin() * (b * 6.0).sin()).abs();
            d.light(0.5 + 0.35 * mesh);
            d.dull(0.6);
        }
    });
    drop(v);
}

/// The doors at the ends and the big ones.
fn doors(p: &mut Canvas, c: &Car) {
    let l = p.lay(&[LEAF]);
    for pane in c.panes.iter().filter(|p| matches!(p.of, What::Seats | What::Mail)) {
        let area = c.pane(pane);
        p.over(&l, [[area[0][0] - 1.0, area[0][1] + 1.0], [area[1][0] - 1.0, area[1][1] + 1.0]], |d, _, _, _| dark_rubber(d));
    }
    let [low, high] = STRIPE.map(|z| c.z(z));
    for s in [-1.0, 1.0] {
        let x = s * (c.body - DOOR_X);
        let area = c.door(s);
        stripe(p, &l, c, area[0]);
        flutes(p, &l, [[area[0][0] + 0.7, area[0][1] - 0.7], [15.2, low - 0.6]], BROAD);
        gasket(p, &l, around(x, c.z(30.0), 5.0, 9.0), 1.2);
        if c.board {
            letter_board(p, &l, c, area[0]);
        }
        // where the upper half parts from the lower
        p.joint(&l, [area[0][0], high + 0.75], [area[0][1], high + 0.75], 0.14);
        for x in area[0] {
            p.joint(&l, [x, area[1][0]], [x, area[1][1]], 0.3);
        }
        // the lock in its hollow
        let lock = around(x + 2.7, high + 1.7, 0.9, 0.9);
        p.raise(&l, lock, -0.25, 0.15);
        let bolt = around(x + 2.6, high + 1.7, 0.8, 0.28);
        p.over(&l, bolt, |d, s, a, b| {
            if cover(bolt, a, b, 0.08) > 0.4 {
                d.stainless(s);
                d.high += 0.4;
                d.light(1.2);
            }
        });
    }
    let l = p.lay(&[SLIDE]);
    let area = c.slide();
    let [z0, z1] = area[1];
    stripe(p, &l, c, area[0]);
    for s in [-1.0f32, 1.0] {
        // ribs press each leaf stiff, below and over the window
        let [from, to] = if s > 0.0 { [1.0, WIDE - 0.8] } else { [0.8 - WIDE, -1.0] };
        flutes(p, &l, [[from, to], [z0 + 1.7, low - 0.6]], BROAD);
        for pane in c.panes.iter().filter(|p| p.of == What::Slide && p.x * s > 0.0) {
            let glass = c.pane(pane);
            gasket(p, &l, glass, 1.5);
            // iron bars over the glass are left out: the clerks have the blinds down
            p.runs(&l, [[glass[0][0], glass[0][1]], [high + 0.6, glass[1][0] - 0.5]], GRIME, 0.3, s * 3.0);
        }
        let x = s * 1.6;
        let grip = around(x, high + 2.4, 0.5, 2.6);
        p.raise(&l, around(x, high + 2.4, 1.2, 3.4), -0.2, 0.2);
        p.over(&l, grip, |d, s, a, b| {
            if cover(grip, a, b, 0.08) > 0.4 {
                d.stainless(s);
                d.high += 0.45;
                d.light(1.2);
            }
        });
        let kick = [[from, to], [z0 + 0.2, z0 + 1.4]];
        p.raise(&l, kick, 0.12, 0.1);
        p.rivets(&l, [from + 0.3, z0 + 0.8], [to - 0.3, z0 + 0.8], 1.6, 0.12);
    }
    if c.board {
        letter_board(p, &l, c, area[0]);
    }
    p.joint(&l, [0.0, z0], [0.0, z1], 0.3);
    p.runs(&l, [area[0], [high + 0.6, z1]], GRIME, 0.16, 31.0);
}

fn end(p: &mut Canvas, c: &Car) {
    let e = p.lay(&[END]);
    let (top, z) = (c.z(38.4), c.z(30.0));
    for s in [-1.0f32, 1.0] {
        let [a, b] = [s * 9.2, s * 14.6];
        let area = |z: [f32; 2]| [[a.min(b), a.max(b)], z];
        flutes(p, &e, area([13.2, c.z(24.0)]), BROAD);
        flutes(p, &e, area([c.z(33.0), c.z(38.0)]), FINE);
        p.joint(&e, [s * 8.9, 13.0], [s * 8.9, top], 0.16);
        p.rivets(&e, [s * 14.9, 13.4], [s * 14.9, top], 1.4, 0.13);
    }
    let door = [[-5.4, 5.4], [14.2, c.z(37.6)]];
    p.over(&e, door, |d, s, a, b| {
        if s.n.x.abs() > 0.9 && cover(door, a, b, 0.1) > 0.5 {
            d.painted(s, [86, 90, 92]);
        }
    });
    gasket(p, &e, [[-3.0, 3.0], [z - 4.0, z + 4.0]], 1.0);
    p.runs(&e, [[-15.0, 15.0], [16.0, top]], GRIME, 0.3, 21.0);
}

/// Fine flutes, doors to what is behind it, and a grille for the cooling plant.
fn skirt(p: &mut Canvas, c: &Car) {
    let k = p.lay_by(&[SKIRT], |s| [s.flat[0], s.at.z]);
    let span = c.skirt();
    flutes(p, &k, [[-span, span], [6.0, 11.7]], FINE);
    bead(p, &k, [[-span, span], [5.1, 5.7]]);
    let n = ((span * 2.0 - 11.0) / 15.0).round().max(1.0);
    let wide = (span * 2.0 - 11.0) / n;
    for i in 0..=n as i32 {
        let x = -span + 5.5 + i as f32 * wide;
        p.joint(&k, [x, 5.0], [x, 12.0], 0.2);
    }
    for i in 0..n as i32 {
        let x = -span + 5.5 + (i as f32 + 0.5) * wide;
        if i % 2 == 0 {
            // wire mesh in its frame
            let (frame, mesh) = (around(x, 8.8, wide - 2.6, 4.0), around(x, 8.8, wide - 3.4, 3.2));
            p.over(&k, frame, |d, s, a, b| {
                if cover(frame, a, b, 0.05) < 0.5 {
                    return;
                }
                d.high = 0.0;
                satin(d, s);
                d.high += 0.3;
                let on = cover(mesh, a, b, 0.08);
                let wire = ((a + b) * 5.5).sin().abs().min(((a - b) * 5.5).sin().abs());
                d.mix([30, 30, 32], on * (0.55 + 0.45 * ramp(wire, 0.2, 0.5)));
                d.dull(on * 0.8);
                d.high -= 0.4 * on;
            });
            let bars = ((wide - 3.4) / 2.9).round();
            for j in 1..bars as i32 {
                let x = mesh[0][0] + j as f32 * (wide - 3.4) / bars;
                let bar = around(x, 8.8, 0.3, 3.4);
                p.over(&k, bar, |d, s, a, b| {
                    if cover(bar, a, b, 0.05) > 0.5 {
                        d.stainless(s);
                        d.high += 0.3;
                    }
                });
            }
        } else {
            // a flap with two catches
            let flap = around(x, 8.8, wide - 4.0, 3.8);
            for z in flap[1] {
                p.joint(&k, [flap[0][0], z], [flap[0][1], z], 0.14);
            }
            for x in flap[0] {
                p.joint(&k, [x, flap[1][0]], [x, flap[1][1]], 0.14);
            }
            for by in [-0.3, 0.3] {
                let catch = around(x + by * (wide - 4.0), flap[1][0] + 0.5, 1.1, 0.5);
                p.over(&k, catch, |d, s, a, b| {
                    if cover(catch, a, b, 0.08) > 0.4 {
                        satin(d, s);
                        d.high += 0.35;
                    }
                });
            }
        }
    }
    p.runs(&k, [[-span, span], [5.0, 12.0]], GRIME, 0.3, 41.0);
}

/// Behind the big doors: racks for the letters, a floor of boards.
fn room(p: &mut Canvas, c: &Car) {
    let area = c.slide();
    let mut ceiling = false;
    p.all(&[ROOM], |d, s| {
        if s.n.z > 0.7 {
            d.planks(s, crate::bake::stuff::Boards { wide: 1.3, upright: false, joint: 0.12 });
        } else {
            d.painted(s, [164, 160, 136]);
            d.dull(if s.n.z < -0.5 { 1.0 } else { 0.6 });
            ceiling |= s.n.z < -0.5;
        }
    });
    if ceiling {
        // (the light comes from below there)
        (p.wear.shade, p.wear.grime) = (0.45, 0.0);
    }
    let r = p.lay(&[ROOM]);
    let rack = [[-WIDE + 1.0, WIDE - 1.0], [area[1][0] + 6.4, area[1][1] - 2.0]];
    p.over(&r, rack, |d, s, a, b| {
        if s.n.y.abs() < 0.9 || cover(rack, a, b, 0.05) < 0.5 {
            return;
        }
        let (i, j) = ((a - rack[0][0]) / 2.31, (b - rack[1][0]) / 2.2);
        let own = NOISE.pick(i as usize * 3 + 1, j as usize * 5 + 2);
        let (x, y) = (i.fract(), j.fract());
        d.painted(s, [126, 96, 62]);
        d.dull(0.6);
        let hole = ramp((x - 0.5).abs(), 0.44, 0.38) * ramp((y - 0.5).abs(), 0.44, 0.38);
        d.mix([62, 47, 34], hole);
        d.high -= 0.3 * hole;
        // letters stand in most of them, dense as a comb
        let high = if own < 0.3 { 0.0 } else { 0.25 + 0.6 * own };
        let paper = ramp(y, high + 0.06, high - 0.02) * (0.72 + 0.28 * NOISE.at(a * 5.0, own * 40.0));
        d.mix([158, 146, 120], hole * paper);
    });
    p.over(&r, [[-WIDE, WIDE], [area[1][0], area[1][0] + 5.8]], |d, s, a, b| {
        if s.n.y.abs() > 0.9 {
            // drawers under them
            let x = ((a + WIDE) / 4.0).fract();
            d.painted(s, [118, 92, 62]);
            d.light(1.0 - 0.5 * ramp((x - 0.5).abs(), 0.46, 0.49));
            d.light(1.0 - 0.5 * ramp(((b - area[1][0]) / 2.9).fract(), 0.08, 0.02));
        }
    });
    if p.part() == ROOM {
        p.runs(&r, [[-WIDE, WIDE], [area[1][0], area[1][1]]], DUST, 0.1, 3.0);
    }
}

/// The glass of an empty car, or that of a full one with its lamps on, RGBA8.
fn glass_picture(full: bool) -> Vec<u8> {
    let texel = |i: usize| {
        let (x, y) = ((i % GLASS[0]) as f32 + 0.5, (i / GLASS[0]) as f32 + 0.5);
        let inside = |k: &usize| {
            let [l, t, w, h] = tile(*k);
            x > l - 2.0 && x < l + w + 2.0 && y > t - 2.0 && y < t + h + 2.0
        };
        let k = (0..23).find(inside).unwrap_or(22);
        let [l, t, w, h] = tile(k);
        let c = view(k, [((x - l) / w).clamp(0.0, 1.0), ((y - t) / h).clamp(0.0, 1.0)], w / h, full);
        [c[0] as u8, c[1] as u8, c[2] as u8, 255]
    };
    (0..GLASS[0] * GLASS[1]).flat_map(texel).collect()
}

/// Half a head, for the height of a window.
const HEAD: f32 = 0.088;

/// The seats in each window: where a head is, which way it looks, and who sits there: how high, how big,
/// what is on the head and which coat.
type Seat = (f32, f32, Option<(f32, f32, Who, usize)>);
const PEOPLE: [&[Seat]; SEATS] = [
    &[(0.4, 1.0, Some((0.5, 1.0, Who::Soft, 0)))],
    &[(0.62, -1.0, Some((0.52, 0.96, Who::Bun, 1)))],
    &[(0.24, 1.0, Some((0.5, 1.0, Who::Bare, 2))), (0.78, 1.0, Some((0.52, 0.95, Who::Long, 4)))],
    &[(0.5, 1.0, None)],
    &[(0.6, -1.0, Some((0.5, 1.03, Who::Bare, 5)))],
    &[(0.25, 1.0, Some((0.53, 0.95, Who::Long, 3))), (0.77, -1.0, Some((0.63, 0.78, Who::Bare, 2)))],
    &[(0.42, 1.0, Some((0.5, 1.0, Who::Soft, 3)))],
    &[(0.6, 1.0, Some((0.5, 1.0, Who::Bare, 0)))],
    &[(0.24, 1.0, Some((0.52, 0.95, Who::Bun, 4))), (0.76, -1.0, Some((0.5, 1.0, Who::Soft, 5)))],
    &[(0.45, -1.0, Some((0.5, 1.0, Who::Bare, 3)))],
    &[(0.55, 1.0, Some((0.62, 0.78, Who::Cap, 2)))],
    &[(0.28, 1.0, Some((0.5, 1.02, Who::Soft, 2))), (0.82, 1.0, Some((0.5, 1.0, Who::Bare, 5)))],
    &[(0.58, -1.0, Some((0.52, 0.95, Who::Long, 1)))],
    &[(0.45, -1.0, None)],
    &[(0.42, 1.0, Some((0.52, 0.96, Who::Bun, 3)))],
    &[(0.6, 1.0, Some((0.5, 1.0, Who::Bare, 0)))],
];

/// What one sees in a window at `a` to the right and `b` down; it is `wide` for its height.
fn view(k: usize, [a, b]: [f32; 2], wide: f32, full: bool) -> Light {
    const SOFT: f32 = 0.012;
    let shape = |x: f32, y: f32, w: f32, h: f32, r: f32| {
        let (dx, dy) = ((a - x).abs() * wide - w * wide + r, (b - y).abs() - h + r);
        ramp(dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r, SOFT, -SOFT)
    };
    let pick = |n: usize| NOISE.pick(k * 3 + 1, n);
    let mut c = if full {
        let glow = (1.0 - ((a - 0.5) * 0.7).hypot((b - 0.2) * 0.8)).clamp(0.0, 1.0);
        mix([222.0, 172.0, 104.0], [255.0, 246.0, 214.0], glow * 1.25)
    } else {
        [30.0, 36.0, 40.0].map(|v| v * (1.2 - 0.5 * b))
    };
    let lit = |on: Light, off: Light| if full { on } else { off };
    if k < SEATS {
        // the windows across the aisle, the lamps along the ceiling and the rack for bags
        let far = shape(0.12 + 0.5 * pick(5), 0.4, 0.2, 0.17, 0.05).max(shape(0.68 + 0.5 * pick(5), 0.4, 0.2, 0.17, 0.05));
        c = mix(c, lit([214.0, 226.0, 220.0], [84.0, 100.0, 108.0]), far * if full { 0.55 } else { 0.5 });
        c = mix(c, lit([255.0, 252.0, 236.0], [58.0, 64.0, 66.0]), ramp((b - 0.05).abs(), 0.05, 0.03));
        c = mix(c, lit([150.0, 106.0, 62.0], [22.0, 25.0, 27.0]), ramp((b - 0.17).abs(), 0.022, 0.01) * 0.7);
        if pick(11) > 0.4 {
            c = mix(c, lit([112.0, 70.0, 44.0], [20.0, 21.0, 22.0]), shape(0.25 + 0.5 * pick(12), 0.12, 0.12, 0.045, 0.02) * 0.85);
        }
        let cloth = [[104.0, 118.0, 102.0], [150.0, 98.0, 66.0]][k / 8];
        for &(x, way, who) in PEOPLE[k] {
            let at = |y: f32, size: f32| [(a - x) * wide / (HEAD * size) * way, (b - y) / (HEAD * size)];
            c = seat(c, at(0.51, 1.0), 0.9, lit(cloth, [36.0, 44.0, 45.0]));
            if let Some((y, size, who, coat)) = who.filter(|_| full) {
                c = rider(c, at(y, size), who, coat, Pose::Sits);
            }
        }
        // curtains drawn to the sides, a blind of thin slats let down so far
        let fold = 0.8 + 0.2 * (a * 150.0).sin();
        let cloth = lit([198.0, 166.0, 116.0], [84.0, 80.0, 68.0]).map(|v| v * fold);
        c = mix(c, cloth, ramp(a.min(1.0 - a), 0.085 + 0.02 * (b * 5.0).sin(), 0.06));
        let foot = [0.0, 0.16, 0.3, 0.0, 0.12, 0.0, 0.22, 0.62][(k * 3 + k / 8) % 8];
        let slat = 0.82 + 0.18 * (b * 130.0).sin();
        c = mix(c, lit([242.0, 224.0, 182.0], [118.0, 120.0, 114.0]).map(|v| v * slat), ramp(b, foot + SOFT, foot - SOFT) * 0.92);
    } else if (18..22).contains(&k) {
        // a lamp over the table, racks with letters on the far wall, a clerk, bars before the glass
        let (i, j) = (a * 8.0, (b - 0.4) * 9.0);
        let own = NOISE.pick(i as usize + k * 17, (j + 9.0) as usize + 3);
        let frame = ramp((i.fract() - 0.5).abs(), 0.36, 0.46).max(ramp((j.rem_euclid(1.0) - 0.5).abs(), 0.32, 0.44));
        let hole = mix(lit([176.0, 130.0, 78.0], [24.0, 26.0, 27.0]), lit([238.0, 218.0, 174.0], [50.0, 54.0, 54.0]), own * 1.2);
        c = mix(c, mix(hole, lit([196.0, 148.0, 90.0], [36.0, 38.0, 38.0]), frame), ramp(b, 0.38, 0.41) * 0.6);
        c = mix(c, lit([124.0, 96.0, 62.0], [30.0, 32.0, 33.0]), shape(0.62, 0.1, 0.11, 0.05, 0.03));
        c = mix(c, lit([255.0, 253.0, 238.0], [46.0, 50.0, 52.0]), shape(0.62, 0.17, 0.08, 0.035, 0.03));
        if full && k % 2 == 0 {
            let (x, way) = if k == 18 { (0.4, 1.0) } else { (0.58, -1.0) };
            c = rider(c, [(a - x) * wide / (HEAD * 1.2) * way, (b - 0.45) / (HEAD * 1.2)], Who::Bare, UNIFORM, Pose::Sorts);
        }
        let bar = ramp(((a * 4.0).fract() - 0.5).abs(), 0.075, 0.03);
        c = mix(c, lit([118.0, 102.0, 82.0], [90.0, 95.0, 98.0]), bar * 0.85);
    } else {
        // the light of the entrance
        c = c.map(|v| v * 0.9);
        c = mix(c, lit([176.0, 128.0, 76.0], [44.0, 50.0, 54.0]), shape(0.62, 0.62, 0.26, 0.5, 0.04) * 0.55);
        c = mix(c, lit([240.0, 226.0, 190.0], [60.0, 68.0, 72.0]), shape(0.62, 0.42, 0.13, 0.16, 0.04) * 0.8);
        c = mix(c, lit([255.0, 250.0, 230.0], [52.0, 58.0, 60.0]), shape(0.4, 0.05, 0.3, 0.035, 0.02));
    }
    // the shade of the rubber, the sky in the glass
    let edge = (a.min(1.0 - a) * wide).min(b).min(1.0 - b);
    // (it fades in slowly, which keeps the rim calm while the train goes)
    c = c.map(|v| v * (0.45 + 0.55 * ramp(edge, 0.0, 0.09)));
    let across = a + b * 0.45;
    let sheen = ramp((across - 0.55).abs(), 0.24, 0.08) * 0.5 + ramp((across - 1.02).abs(), 0.08, 0.03) * 0.4;
    // (and a little of it all over the upper half)
    let much = if full { 0.12 * sheen + 0.1 * ramp(b, 0.7, 0.0) } else { 0.2 * sheen + 0.14 * ramp(b, 0.8, 0.0) };
    mix(c, [186.0, 198.0, 208.0], much)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    const LOW: Raise = Raise { repeat: [18.97, 0.0], band: ([38.4, 39.0], 0.0), roof: ([39.0, 47.4], 0.0) };
    const HIGH: Raise = Raise { repeat: [18.97, 2.027], roof: ([39.0, 47.4], 1.5), ..LOW };

    #[test]
    fn they_are_closed_and_keep_to_their_size() {
        for (mail, length, up) in [(false, 98.14, LOW), (true, 98.14, HIGH), (false, 139.5, HIGH), (true, 139.5, LOW)] {
            let c = Car::new(mail, length, up, false);
            let m = shell(&c);
            assert_eq!(closed(&m), Ok(()), "{mail} {length}");
            let most = |k: usize| m.positions.iter().map(|p| p[k]).fold(f32::MIN, f32::max);
            let least = |k: usize| m.positions.iter().map(|p| p[k]).fold(f32::MAX, f32::min);
            assert!((most(0) - length * 0.5).abs() < 0.01 && (least(0) + length * 0.5).abs() < 0.01);
            assert!(most(1) < 19.6 && least(1) > -19.6 && least(2) > 4.5 && most(2) < 50.5 + up.by(), "{} {}", most(1), most(2));
        }
    }

    /// The steel has no colour to choose, and the board has it from over the windows to the bend of the roof.
    #[test]
    fn a_colour_is_on_the_letter_board_alone() {
        for (mail, board) in [(false, false), (true, false), (false, true), (true, true)] {
            let b = build(mail, 98.3, HIGH, board);
            let [red, blue] = [[200, 0, 0], [0, 0, 200]].map(|c| {
                let Picture::Packed(file) = b.baked.layers.colour(c, [0; 3]) else { panic!("packed") };
                crate::dds::levels(&file).unwrap().swap_remove(0)
            });
            if !board {
                assert!(red.pixels == blue.pixels, "{mail}");
                continue;
            }
            let [low, high] = [HIGH.up(BOARD), HIGH.up(ARC[1].1)];
            let (mut on, mut off) = ([0, 0], 0);
            for m in [0, 2].iter().filter_map(|&k| b.meshes.get(k)) {
                for t in &m.triangles {
                    let p = t.map(|i| (Vec3::from(m.positions[i as usize]), m.uvs[i as usize]));
                    for k in 1..300 {
                        let (a, b) = (NOISE.pick(k, 3), NOISE.pick(k, 9));
                        let w = if a + b > 1.0 { [1.0 - a, 1.0 - b, a + b - 1.0] } else { [a, b, 1.0 - a - b] };
                        let at = p[0].0 * w[0] + p[1].0 * w[1] + p[2].0 * w[2];
                        let uv = [0, 1].map(|k| p[0].1[k] * w[0] + p[1].1[k] * w[1] + p[2].1[k] * w[2]);
                        let [x, y] = [uv[0] * red.width as f32, uv[1] * red.height as f32].map(|v| v as usize);
                        let i = (y * red.width + x) * 4;
                        let differs = red.pixels[i].abs_diff(blue.pixels[i]) > 20;
                        if at.y.abs() > 18.2 && at.z > low + 0.4 && at.z < HIGH.up(EAVE) - 0.4 && m.normals[t[0] as usize][1].abs() > 0.99 {
                            on[usize::from(differs)] += 1;
                        } else if at.z < low - 0.8 || at.z > high + 0.8 {
                            off += i32::from(differs);
                        }
                    }
                }
            }
            // (a few lie in one block of the picture with the gutter)
            assert!(on[1] > 200 && on[0] * 20 < on[1] && off * 100 < on[1], "{mail}: {on:?} {off}");
        }
    }

    #[test]
    fn what_is_drawn_of_them_stays_small_and_the_stripe_goes_on_over_the_doors() {
        for (mail, length, most) in [(false, 98.3, 3000), (true, 98.4, 3000), (false, 139.5, 3500), (true, 139.5, 3500)] {
            let b = build(mail, length, HIGH, false);
            let count: usize = b.meshes.iter().take(3).map(|m| m.triangles.len()).sum();
            assert!(count < most, "{mail} {length}: {count} triangles");
            let Picture::Packed(relief) = &b.baked.normal else { panic!("packed") };
            let relief = crate::dds::levels(relief).unwrap().swap_remove(0);
            // the owner's colour is where the alpha of the relief is clear
            let owned = |m: &Mesh| {
                let at = |t: &[u32; 3], [a, b, c]: [f32; 3]| {
                    let p = t.map(|i| (Vec3::from(m.positions[i as usize]), m.uvs[i as usize]));
                    let uv = [0, 1].map(|k| p[0].1[k] * a + p[1].1[k] * b + p[2].1[k] * c);
                    let [x, y] = [uv[0] * relief.width as f32, uv[1] * relief.height as f32].map(|v| v as usize);
                    (p[0].0 * a + p[1].0 * b + p[2].0 * c, relief.pixels[(y * relief.width + x) * 4 + 3])
                };
                let (mut inside, mut outside) = ([0, 0], 0);
                for t in &m.triangles {
                    let n = Vec3::from(m.normals[t[0] as usize]);
                    for k in 1..400 {
                        let (a, b) = (NOISE.pick(k, 3), NOISE.pick(k, 9));
                        let w = if a + b > 1.0 { [1.0 - a, 1.0 - b, a + b - 1.0] } else { [a, b, 1.0 - a - b] };
                        let (p, alpha) = at(t, w);
                        let [low, high] = STRIPE.map(|z| HIGH.up(z));
                        if n.y.abs() > 0.99 && p.y.abs() > 17.5 && p.z > low + 0.4 && p.z < high - 0.4 {
                            inside[usize::from(n.y > 0.0)] += i32::from(alpha < 40);
                        } else if p.z < low - 0.4 || p.z > high + 0.4 {
                            outside += i32::from(alpha < 200);
                        }
                    }
                }
                (inside, outside)
            };
            let (inside, outside) = owned(&b.meshes[0]);
            assert!(inside.iter().all(|&n| n > 200) && outside == 0, "{mail} {length}: {inside:?} {outside}");
            if mail {
                let (inside, outside) = owned(&b.meshes[2]);
                assert!(inside.iter().all(|&n| n > 40) && outside == 0, "the doors: {inside:?} {outside}");
                let glass = [1, 3].map(|k| b.meshes[k].triangles.len());
                assert!(glass[0] > glass[1], "no glass where the doors stand open");
            }
        }
    }
}
