//! The American coach of riveted steel with a raised roof, 1907 to 1934: closed entrances, pairs of
//! big windows, a belt rail under them, boxes and tanks below the floor. X runs along the car, Y to its
//! left, Z up from the rails; 13 units are a metre.
use crate::bake::shapes::{bar, block, bogies, both, drum, grab, loft, plate, rods, tank, turned, wall};
use crate::bake::stuff::{DUST, GRIME, NOISE, RUST, ramp};
use crate::bake::{Area, Built, Canvas, Dab, Lay, Plan, Share, Wear, alike, around, bake, cover, mark};
use crate::car_glass::Sheet;
use crate::riders::{Light, Pose, Who, mix, rider_in, seat};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

pub const WALL: u8 = 1;
/// What is seen in the openings of the wall: sashes and doors.
pub const LEAF: u8 = 2;
pub const RIM: u8 = 3;
const ROOF: u8 = 4;
const UPPER: u8 = 5;
pub const END: u8 = 6;
pub const FLOOR: u8 = 7;
pub const IRON: u8 = 8;
const VENT: u8 = 9;
pub const RAIL: u8 = 10;
pub const STEP: u8 = 11;
const BOX: u8 = 12;
const TANK: u8 = 13;
const BELLOWS: u8 = 14;
pub const PLATE: u8 = 15;
const LAMP: u8 = 16;
pub const GUTTER: u8 = 17;

pub const SIDE: f32 = 18.2;
/// How deep glass and doors lie in the wall.
pub const DEEP: f32 = 0.95;
pub const FLOOR_Z: f32 = 12.0;
const WINDOW: [f32; 2] = [7.8, 10.2];
const DOOR: [f32; 2] = [6.4, 23.2];
pub const UPPER_Y: f32 = 8.8;
/// From pair to pair of windows, and of a window from the middle of its pair.
const STRIDE: f32 = 23.0;
const OFF: f32 = 4.65;
/// A taller car has more plain wall below the windows, from here on.
const CUT: f32 = 20.73;

pub struct Coach {
    pub half: f32,
    /// Half the length of the body without the bellows.
    pub body: f32,
    pub rise: f32,
    pub door_x: f32,
    pub pairs: Vec<f32>,
    pub windows: Vec<f32>,
    pub vents: Vec<f32>,
}

impl Coach {
    fn new(length: f32, rise: f32) -> Self {
        let half = length * 0.5;
        let body = half - 3.2;
        let n = ((2.0 * (body - 9.5) + 4.2) / STRIDE).floor().max(1.0);
        let pairs: Vec<f32> = (0..n as i32).map(|i| (i as f32 - (n - 1.0) * 0.5) * STRIDE).collect();
        Self {
            half,
            body,
            rise,
            door_x: body - 4.8,
            windows: pairs.iter().flat_map(|p| [p - OFF, p + OFF]).collect(),
            vents: (0..=n as i32).map(|i| (i as f32 - n * 0.5) * STRIDE).collect(),
            pairs,
        }
    }

    /// Where a height of the lowest car lies on this one.
    pub fn z(&self, z: f32) -> f32 {
        if z > CUT { z + self.rise } else { z }
    }

    fn window(&self, x: f32) -> Area {
        around(x, self.z(29.0), WINDOW[0] + 0.7, WINDOW[1] + 0.7)
    }

    fn door(&self, s: f32) -> Area {
        [[s * self.door_x - DOOR[0] * 0.5, s * self.door_x + DOOR[0] * 0.5], [13.2, self.z(36.4)]]
    }

    /// The middle of a bogie.
    pub fn pin(&self) -> f32 {
        self.half - crate::coach_gear::PIN
    }
}

fn shell(c: &Coach) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let eave = c.z(37.4);
    block(m, vec3(0.0, 0.0, (FLOOR_Z + eave) * 0.5), vec3(c.body * 2.0, (SIDE - DEEP) * 2.0 + 0.1, eave - FLOOR_Z), mark(END));
    // (its lower face is the floor)
    for (i, n) in m.normals.iter().enumerate() {
        if n[2] < -0.9 {
            m.uvs[i] = mark(FLOOR);
        }
    }
    let mut holes: Vec<Area> = c.windows.iter().map(|&x| c.window(x)).collect();
    holes.extend([-1.0, 1.0].map(|s| c.door(s)));
    for s in [-1.0, 1.0] {
        wall(m, s, [SIDE, DEEP], [[-c.body, c.body], [FLOOR_Z, eave]], &holes, mark(WALL), mark(RIM));
        for [[x0, x1], [z0, z1]] in &holes {
            let (mid, size) = ([(x0 + x1) * 0.5, (z0 + z1) * 0.5], [x1 - x0 + 0.2, z1 - z0 + 0.2]);
            block(m, vec3(mid[0], s * (SIDE - DEEP - 0.1), mid[1]), vec3(size[0], 0.4, size[1]), alike(LEAF));
        }
    }
    roof(m, c);
    entrances(m, c);
    below(m, c);
    ends(m, c);
    mesh
}

pub fn roof(m: &mut Mesh, c: &Coach) {
    let z = |v: f32| c.z(v);
    let low = [(18.5, 37.25), (18.5, 37.9), (17.7, 39.6), (15.4, 41.2), (12.2, 42.1), (UPPER_Y, 42.5), (0.0, 42.7)];
    let low = both(&low.map(|(y, v)| (y, z(v))));
    let part = |i: usize| match i {
        0 | 11 => mark(GUTTER),
        12 => mark(FLOOR),
        _ => mark(ROOF),
    };
    loft(m, [-c.body - 0.5, c.body + 0.5], [&low, &low], |i| (2..=4).contains(&i) || (8..=10).contains(&i), part, mark(ROOF));
    // the raised middle with its rounded ends
    let upper = [(UPPER_Y, 42.0), (UPPER_Y, 45.5), (7.8, 46.8), (4.8, 47.7), (0.0, 48.0)];
    let upper = upper.map(|(y, v)| (y, z(v)));
    let narrower = |by: f32, lower: f32| both(&upper.map(|(y, v)| (y * by, if v > z(42.3) { z(42.3) + (v - z(42.3)) * lower } else { v })));
    let [full, mid, tip] = [narrower(1.0, 1.0), narrower(0.88, 0.68), narrower(0.58, 0.22)];
    let rolled = |i: usize| (2..=6).contains(&i);
    let part = |i: usize| match i {
        0 | 7 => mark(UPPER),
        8 => mark(FLOOR),
        _ => mark(ROOF),
    };
    let [x0, x1, x2] = [c.body - 7.8, c.body - 4.0, c.body - 0.5];
    loft(m, [-x0, x0], [&full, &full], rolled, part, mark(ROOF));
    let end = |i: usize| if i == 8 { mark(FLOOR) } else { mark(ROOF) };
    for s in [-1.0, 1.0] {
        loft(m, [s * (x0 - 0.1), s * x1], [&full, &mid], rolled, end, mark(ROOF));
        loft(m, [s * (x1 - 0.1), s * x2], [&mid, &tip], rolled, end, mark(ROOF));
    }
    for s in [-1.0, 1.0] {
        let eave = |x: f32| vec3(x, s * (UPPER_Y + 0.12), z(45.5));
        bar(m, eave(-x0), eave(x0), Vec3::Z, [0.7, 0.4], mark(GUTTER));
    }
    for &x in &c.vents {
        let x = x.clamp(10.2 - c.body, c.body - 10.2);
        for s in [-1.0, 1.0] {
            // a hood that lets the wind draw the air out, on its duct
            let at = |y: f32, v: f32| vec3(x - 2.0, s * y, z(v));
            let outline = [at(8.4, 43.0), at(11.4, 42.9), at(12.0, 44.3), at(11.2, 45.1), at(8.4, 45.4)];
            plate(m, &outline, Vec3::X * 4.0, alike(VENT), alike(VENT));
            block(m, vec3(x, s * 10.6, z(42.7)), vec3(4.8, 3.6, 0.5), alike(VENT));
        }
    }
    let far = (c.body * 0.57).floor();
    for x in [-far, far] {
        let rings = [(0.0, 0.0), (0.0, 1.7), (0.5, 1.05), (1.9, 1.05), (1.9, 1.7), (2.5, 1.4), (2.6, 0.0)];
        turned(m, vec3(x, 0.0, z(47.5)), Vec3::Z, &rings, 8, |_| alike(VENT));
    }
}

/// Steps, grab irons and rails at the four doors.
fn entrances(m: &mut Mesh, c: &Coach) {
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            let x = t * c.door_x;
            // the steps between their cheeks
            for by in [-3.45, 3.1] {
                let at = |y: f32, z: f32| vec3(x + by, s * y, z);
                plate(m, &[at(12.6, 12.2), at(17.9, 12.2), at(18.5, 5.0), at(16.2, 5.0)], Vec3::X * 0.35, alike(STEP), alike(STEP));
            }
            for (y, z) in [(14.8, 10.1), (16.0, 7.7), (17.1, 5.3)] {
                block(m, vec3(x, s * y, z), vec3(6.3, 2.7, 0.4), alike(STEP));
                block(m, vec3(x, s * (y - 1.25), z + 1.1), vec3(6.3, 0.25, 2.0), alike(STEP));
            }
            // a drip rail over the door, a sill under it
            let rail = |x: f32| vec3(x, s * (SIDE + 0.2), c.z(36.75));
            bar(m, rail(x - 3.9), rail(x + 3.9), Vec3::Z, [0.7, 0.3], alike(GUTTER));
            block(m, vec3(x, s * (SIDE - 0.3), 13.0), vec3(6.8, 1.3, 0.5), alike(PLATE));
            for by in [-4.1, 4.1] {
                grab(m, vec3(x + by, s * SIDE, c.z(22.5) - 0.4), Vec3::Z, Vec3::Y * s, [12.4, 0.95], 0.2, alike(RAIL));
            }
        }
    }
}

/// What hangs under the floor, on both sides the same.
pub fn below(m: &mut Mesh, c: &Coach) {
    let long = c.pin() - 5.0;
    let free = c.pin() - crate::coach_gear::BOGIE;
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
        // half of the deep middle beam
        let beam = [(-long, 12.3), (long, 12.3), (long, 10.4), (long * 0.62, 7.4), (-long * 0.62, 7.4), (-long, 10.4)];
        plate(m, &beam.map(|(x, z)| at(x, 0.0, z)), Vec3::Y * s * 3.4, mark(IRON), mark(IRON));
        block(m, at(0.0, 2.2, 7.2), vec3(long * 1.24, 4.4, 0.4), mark(IRON));
        // the outer beam
        block(m, at(0.0, SIDE - 1.6, 11.6), vec3(c.door_x * 2.0 - 7.4, 0.7, 1.4), mark(IRON));
        // boxes for the batteries in an iron frame, hung close to the outside
        let box_long = (free * 0.88).min(13.0);
        for k in 0..if free > 20.0 { 2 } else { 1 } {
            let x = -free + 0.6 + box_long * 0.5 + k as f32 * (box_long + 3.0);
            block(m, at(x, 13.9, 8.6), vec3(box_long, 7.0, 6.4), alike(BOX));
            for e in [-1.0, 1.0] {
                let x = x + e * (box_long * 0.5 + 0.1);
                bar(m, at(x, 17.2, 5.2), at(x, 17.2, 12.0), Vec3::X, [0.8, 0.5], alike(IRON));
            }
            block(m, at(x, 13.9, 5.2), vec3(box_long + 0.8, 7.4, 0.4), alike(IRON));
        }
        // the air for the brakes: two tanks in straps, a cylinder with its rod and levers
        let tank_long = (free * 0.45).min(5.6);
        let x = free - tank_long - 0.2;
        for (x, y, r) in [(x, 13.6, 2.2), (x * 0.76, 8.8, 1.8)] {
            tank(m, at(x - tank_long, y, 8.9), at(x + tank_long, y, 8.9), r, 8, alike(TANK));
            for e in [-0.6 * tank_long, 0.6 * tank_long] {
                block(m, at(x + e, y, 9.6), vec3(0.6, r * 2.0 + 0.5, r * 2.0 - 0.4), alike(IRON));
            }
        }
        drum(m, at(-3.8, 7.8, 9.0), at(1.8, 7.8, 9.0), 1.9, 8, alike(TANK));
        drum(m, at(1.7, 7.8, 9.0), at(2.3, 7.8, 9.0), 2.3, 8, alike(IRON));
        rods(m, &[at(2.2, 7.8, 9.0), at(5.4, 7.8, 9.0)], 0.3, alike(IRON));
        bar(m, at(5.4, 4.0, 8.4), at(5.4, 11.4, 8.4), Vec3::Z, [0.8, 0.35], alike(IRON));
        rods(m, &[at(5.4, 11.0, 8.4), at(c.pin() - 4.0, 5.0, 8.4)], 0.22, mark(IRON));
        rods(m, &[at(5.4, 4.6, 8.4), at(4.0 - c.pin(), 4.6, 8.4)], 0.22, mark(IRON));
        // the pipe for steam
        rods(m, &[at(-c.body + 1.0, 5.2, 10.9), at(c.body - 1.0, 5.2, 10.9)], 0.34, mark(IRON));
        // cross beams
        let n = (long / 6.5).floor() as i32;
        for k in -n / 2..=n / 2 {
            let x = k as f32 * 2.0 * long / n as f32 * 0.98;
            let outline = [at(x, 3.0, 12.3), at(x, 17.4, 12.3), at(x, 17.4, 11.2), at(x, 3.0, 8.8)];
            plate(m, &outline, vec3(0.5, 0.0, 0.0), alike(IRON), alike(IRON));
        }
        // over the bogie
        let x = c.pin() - 0.8;
        let outline = [at(x, 0.0, 12.3), at(x, 17.0, 12.3), at(x, 17.0, 10.9), at(x, 6.0, 9.4), at(x, 0.0, 9.4)];
        plate(m, &outline, vec3(s * 1.6, 0.0, 0.0), alike(IRON), alike(IRON));
    }
}

pub fn ends(m: &mut Mesh, c: &Coach) {
    let top = c.z(38.4);
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(s * x, s * y, z);
        let face = c.half - 0.6;
        // the beam across the end and a plate to step over on
        block(m, at(c.body + 0.45, 0.0, 12.7), vec3(1.0, 34.6, 2.4), alike(IRON));
        block(m, at((c.body + c.half) * 0.5 - 0.1, 0.0, 14.0), vec3(c.half - c.body - 0.3, 10.4, 0.4), alike(PLATE));
        // three folds of the bellows around the way through
        let fold = (face - c.body) / 3.0;
        for k in 0..3 {
            let (x0, x1) = (c.body + fold * k as f32, c.body + fold * (k + 1) as f32);
            let mid = (x0 + x1) * 0.5;
            for t in [-1.0, 1.0] {
                let ring = [at(x0, t * 6.5, 13.9), at(mid, t * 7.9, 13.9), at(x1, t * 6.5, 13.9), at(mid, t * 5.4, 13.9)];
                plate(m, &ring, Vec3::Z * (top - 13.9), alike(BELLOWS), alike(BELLOWS));
            }
            let v = |x: f32, z: f32| at(x, -7.9, z);
            let ring = [v(x0, top - 0.5), v(mid, top + 0.9), v(x1, top - 0.5), v(mid, top - 1.6)];
            plate(m, &ring, Vec3::Y * s * 15.8, alike(BELLOWS), alike(BELLOWS));
        }
        // the steel frame that meets that of the next car
        for t in [-1.0, 1.0] {
            block(m, at(c.half - 0.3, t * 6.6, (top + 12.9) * 0.5), vec3(0.6, 2.5, top + 0.9 - 12.9), alike(PLATE));
        }
        block(m, at(c.half - 0.3, 0.0, top - 0.3), vec3(0.58, 10.7, 1.5), alike(PLATE));
        // coupler, its box, hoses
        bar(m, at(c.body - 3.0, 0.0, 10.2), at(c.half - 1.4, 0.0, 10.2), Vec3::Z, [1.9, 1.7], alike(IRON));
        block(m, at(c.half - 0.75, 0.3, 10.2), vec3(1.5, 2.7, 2.6), alike(IRON));
        block(m, at(c.body - 1.6, 0.0, 10.6), vec3(3.6, 4.4, 2.8), alike(IRON));
        for (y, r) in [(4.0, 0.4), (-3.6, 0.3), (-5.0, 0.3)] {
            let bends =
                [at(c.body + 0.2, y, 11.4), at(c.body + 1.7, y, 10.4), at(c.body + 2.2, y * 0.9, 7.6), at(c.half - 0.6, y * 0.72, 6.8)];
            rods(m, &bends, r, alike(BELLOWS));
        }
        for t in [-1.0, 1.0] {
            // rails at the corners, lamps over them
            grab(m, at(c.body, t * 15.9, c.z(24.0)), Vec3::Z, Vec3::X * s, [11.0, 0.9], 0.2, alike(RAIL));
            let lamp = at(c.body + 0.5, t * 14.6, c.z(35.0));
            block(m, lamp, vec3(1.2, 1.5, 2.0), alike(LAMP));
            drum(m, lamp + Vec3::X * s * 0.5, lamp + Vec3::X * s, 0.66, 8, alike(LAMP));
            // posts between the end and the beam
            let post = |z: f32| at(c.body + 0.4, t * 10.2, z);
            bar(m, post(13.8), post(c.z(37.0)), Vec3::X, [0.9, 0.7], alike(END));
        }
    }
}

/// The picture of the glass: six windows, the door's, and the small ones under the roof.
const GLASS: [usize; 2] = [1024, 256];
/// Places on it: left, top, width and height.
const PANES: [[f32; 4]; 8] = [
    [0.0, 0.0, 124.0, 162.0],
    [128.0, 0.0, 124.0, 162.0],
    [256.0, 0.0, 124.0, 162.0],
    [384.0, 0.0, 124.0, 162.0],
    [512.0, 0.0, 124.0, 162.0],
    [640.0, 0.0, 124.0, 162.0],
    [770.0, 0.0, 84.0, 162.0],
    [0.0, 176.0, 592.0, 80.0],
];

fn glass(c: &Coach) -> Mesh {
    let mut m = Mesh::default();
    let on = |k: usize, a: f32, b: f32| {
        let [x, y, w, h] = PANES[k];
        [(x + 0.5 + a * (w - 1.0)) / GLASS[0] as f32, (y + 0.5 + (1.0 - b) * (h - 1.0)) / GLASS[1] as f32]
    };
    let mut side = |x: f32, y: f32, z: f32, [w, h]: [f32; 2], k: usize| {
        for s in [-1.0, 1.0] {
            let points = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(a, b)| vec3(x + a * w, s * y, z + b * h));
            // who sits at the left is at the left on both sides
            m.face(&points, Vec3::Y * s, |p| on(k, 0.5 - s * (p.x - x) / w, (p.z - z) / h + 0.5));
        }
    };
    let deep = SIDE - DEEP + 0.14;
    for (i, &x) in c.windows.iter().enumerate() {
        side(x, deep, c.z(29.0), WINDOW, i * 5 % 6);
    }
    for s in [-1.0, 1.0] {
        side(s * c.door_x, deep, c.z(29.4), [4.2, 9.0], 6);
    }
    for &x in &c.pairs {
        side(x, UPPER_Y + 0.12, c.z(43.7), [14.8, 2.0], 7);
    }
    for s in [-1.0, 1.0] {
        let z = c.z(29.4);
        let points = [(-2.3, -4.1), (2.3, -4.1), (2.3, 4.1), (-2.3, 4.1)].map(|(y, v)| vec3(s * (c.body + 0.14), y, z + v));
        m.face(&points, Vec3::X * s, |p| on(6, 0.5 + s * p.y / 4.6, (p.z - z) / 8.2 + 0.5));
    }
    m
}

/// How much of the texels each part gets.
pub fn fine(part: u8) -> f32 {
    match part {
        FLOOR => 0.2,
        IRON | TANK | BELLOWS => 0.5,
        STEP | RAIL | RIM => 0.7,
        _ => 1.0,
    }
}

/// A coach of this length between the couplings, `rise` higher than the lowest one: itself and its glass, and the
/// pictures of the glass, dark and lit.
pub fn build(length: f32, rise: f32) -> Built {
    let c = Coach::new(length, rise);
    let mut shell = shell(&c);
    let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 11.0, fine: &fine, also: &[&bogies([c.pin(), -c.pin()])], loose: 1 };
    let baked = bake(&mut [&mut shell], &plan, |p| paint(p, &c));
    let more = Sheet { size: GLASS, panes: &PANES }.pictures(view);
    Built { meshes: vec![shell, glass(&c)], baked, more }
}

/// The lines and the number: gold, but dark on light paint.
pub fn trim(main: Rgb) -> Rgb {
    if main.iter().map(|&c| u32::from(c)).sum::<u32>() > 330 { [62, 46, 34] } else { [176, 146, 78] }
}

pub const BRONZE: Rgb = [116, 92, 56];
pub const BLACK: Rgb = [46, 46, 48];
const TIN: Rgb = [74, 75, 77];

fn paint(p: &mut Canvas, c: &Coach) {
    base(p, c);
    side(p, c);
    leaves(p, c);
}

/// All that a mail car has too: the stuff of each part, the roof, the ends and the boxes under the floor.
pub fn base(p: &mut Canvas, c: &Coach) {
    let new = Wear { rust: 0.22, ..Wear::default() };
    p.wear = match p.part() {
        WALL | RIM | END => Wear { grime: 0.7, dust: 0.42, reach: 22.0, soot: 0.3, rain: 0.5, edges: 0.3, ..new },
        LEAF => Wear { grime: 0.5, dust: 0.3, rain: 0.2, edges: 0.3, rust: 0.05, ..new },
        ROOF | UPPER | VENT | GUTTER => Wear { grime: 0.8, dust: 0.0, soot: 0.75, rain: 0.5, edges: 0.5, ..new },
        FLOOR | IRON | BOX | TANK | STEP => {
            Wear { grime: 0.6, dust: 0.36, reach: 20.0, soot: 0.0, rain: 0.2, edges: 0.4, rust: 0.4, ..new }
        }
        _ => new,
    };
    p.all(&[WALL, RIM, END], |d, s| d.paint(s));
    p.all(&[LEAF], |d, s| if s.at.x.abs() > c.door_x - 4.0 { d.paint(s) } else { d.painted(s, BRONZE) });
    p.all(&[ROOF], |d, s| d.roof(s, TIN));
    p.all(&[UPPER, VENT, GUTTER], |d, s| d.painted(s, [70, 72, 74]));
    p.all(&[FLOOR, IRON], |d, s| d.iron(s));
    p.all(&[BOX, RAIL], |d, s| d.painted(s, BLACK));
    p.all(&[TANK], |d, s| d.painted(s, [58, 58, 60]));
    p.all(&[PLATE], |d, s| d.cast(s));
    p.all(&[BELLOWS], |d, s| d.rubber(s));
    let lens = c.body + 1.3;
    p.all(&[LAMP], |d, s| d.painted(s, if s.n.x.abs() > 0.9 && s.at.x.abs() > lens { [150, 34, 26] } else { BLACK }));
    p.all(&[STEP], |d, s| {
        d.iron(s);
        if s.n.z > 0.9 {
            // a tread of ribs
            let [a, b] = s.flat;
            let rib = ((a + b) * 4.0).sin().max(0.0) * ((a - b) * 4.0).sin().max(0.0);
            d.high += 0.14 * rib;
            d.light(1.0 + 0.5 * rib);
            d.mix([112, 106, 98], 0.35);
            d.mirror += 20.0;
        }
    });
    top(p, c);
    end(p, c);
    boxes(p);
}

/// The outer wall: sheets riveted to the frame, the belt rail, frames around the windows.
fn side(p: &mut Canvas, c: &Coach) {
    let w = p.lay(&[WALL]);
    let every = [[-c.body, c.body], [FLOOR_Z, c.z(38.0)]];
    let (belt, board) = ([c.z(21.25), c.z(22.5)], c.z(35.35));
    // sheets: each its own tone, a little hollow between the ribs
    p.over(&w, every, |d, _, a, b| {
        let k = c.vents.iter().filter(|&&v| v < a).count();
        let tone = NOISE.pick(k * 7 + 3, usize::from(b > belt[1])) - 0.5;
        d.light(1.0 + 0.07 * tone);
        let near = c.vents.iter().map(|v| (v - a).abs()).fold(f32::MAX, f32::min);
        if b < belt[0] {
            d.high -= 0.1 * ramp(near, 0.5, 6.0) * ramp((b - 13.0).min(belt[0] - b), 0.0, 3.0);
        }
    });
    let holes: Vec<Area> = c.windows.iter().map(|&x| c.window(x)).chain([-1.0, 1.0].map(|s| c.door(s))).collect();
    let clear = |x: f32, z: f32| !holes.iter().any(|h| x > h[0][0] - 1.1 && x < h[0][1] + 1.1 && z > h[1][0] - 1.1 && z < h[1][1] + 1.1);
    for &x in c.vents.iter().filter(|x| x.abs() < c.door_x - 4.0) {
        p.joint(&w, [x, 13.0], [x, belt[0]], 0.16);
        for by in [-0.62, 0.62] {
            p.rivets(&w, [x + by, 14.6], [x + by, belt[0] - 1.0], 1.1, 0.19);
            p.rivets(&w, [x + by, belt[1] + 0.9], [x + by, board - 0.8], 1.1, 0.19);
        }
    }
    for z in [13.75, belt[0] - 0.55, board + 0.35, c.z(36.95)] {
        let n = (c.body * 2.0 / 1.05) as i32;
        for k in 1..n {
            let x = -c.body + k as f32 * c.body * 2.0 / n as f32;
            if clear(x, z) {
                p.rivets(&w, [x, z], [x, z], 1.0, 0.17);
            }
        }
    }
    // the sill below, black, and the belt rail
    let sill = [[-c.body, c.body], [FLOOR_Z - 1.0, 13.0]];
    p.over(&w, sill, |d, s, a, b| {
        let much = cover(sill, a, b, 0.1);
        d.mix([44, 43, 43], much);
        d.high += 0.2 * much;
        d.rust(s, 0.5 * much);
    });
    let to = c.door_x - 3.6;
    let rail = [[-to, to], belt];
    p.raise(&w, rail, 0.3, 0.14);
    // light catches its upper edge, it throws a shade below
    p.over(&w, rail, |d, _, a, b| d.light(1.0 + 0.16 * cover([rail[0], [belt[1] - 0.3, belt[1]]], a, b, 0.12)));
    let below = [rail[0], [belt[0] - 0.8, belt[0]]];
    p.over(&w, below, |d, _, _, b| d.light(1.0 - 0.32 * ramp(b, belt[0] - 0.8, belt[0])));
    for z in [belt[0] + 0.32, belt[1] - 0.32] {
        p.rivets(&w, [0.5 - to, z], [to - 0.5, z], 0.95, 0.15);
    }
    // thin lines of gold under the roof and over the lower sheets
    for (z, from) in [(c.z(36.2), c.body - 0.6), (belt[0] - 1.25, c.door_x - 4.6)] {
        let line = [[-from, from], [z - 0.11, z + 0.11]];
        p.over(&w, line, |d, s, a, b| {
            let worn = 0.55 + 0.4 * ramp(NOISE.rough(a * 0.6, b), 0.25, 0.5);
            d.mix_second(cover(line, a, b, 0.1) * worn * if s.near < 0.4 { 0.5 } else { 1.0 });
        });
    }
    // frames
    for &h in &holes {
        frame(p, &w, h, belt[0]);
    }
    p.runs(&w, [[-c.body, c.body], [belt[1] + 1.0, c.z(37.2)]], GRIME, 0.2, 5.0);
    p.runs(&w, [[-c.body, c.body], [13.0, belt[0]]], GRIME, 0.16, 15.0);
    p.runs(&w, [[-c.body, c.body], [12.0, 17.5]], RUST, 0.14, 33.0);
    // its number, at both ends
    for x in [8.6 - c.door_x, c.door_x - 16.0] {
        p.write_by(&w, [x, 16.7], 1.9, 1.05, "2735", |d, much| d.mix_second(much));
    }
}

/// The frame around a window or a door, and what rain washed off its sill as far as the belt rail and
/// below.
pub fn frame(p: &mut Canvas, w: &Lay, h: Area, belt: f32) {
    let door = h[1][0] < 14.0;
    let wide = if door { 0.45 } else { 0.62 };
    let outer = [[h[0][0] - wide, h[0][1] + wide], [h[1][0] - wide, h[1][1] + wide]];
    let reach = outer.map(|r| [r[0] - 1.0, r[1] + 1.0]);
    p.over(w, reach, |d, s, a, b| {
        let on = cover(outer, a, b, 0.1);
        // dirt sits around the frame
        let off = (outer[0][0] - a).max(a - outer[0][1]).max(outer[1][0] - b).max(b - outer[1][1]);
        d.light(1.0 - 0.3 * ramp(off, 0.7, 0.0) * (1.0 - on));
        if on > 0.5 {
            let high = d.high;
            let mut frame = Dab::default();
            if door {
                frame.paint(s)
            } else {
                frame.painted(s, BRONZE)
            }
            let slope = ramp(off, 0.0, -0.18);
            frame.light(0.86 + 0.28 * slope);
            frame.high = high + 0.24 * slope;
            *d = frame;
        }
    });
    if door {
        return;
    }
    // the sill of the window, and what rain washed off it
    let ledge = [[outer[0][0] - 0.25, outer[0][1] + 0.25], [outer[1][0] - 0.35, outer[1][0] + 0.12]];
    p.raise(w, ledge, 0.3, 0.12);
    p.over(w, ledge, |d, _, a, b| d.light(1.0 + 0.22 * cover(ledge, a, b, 0.1)));
    for (x, seed) in [(outer[0][0], 1.0), (outer[0][1], 2.0)] {
        p.runs(w, [[x - 0.9, x + 0.9], [belt - 7.0, ledge[1][0]]], GRIME, 0.5, x * 0.37 + seed);
    }
}

/// Sashes around the glass, and the doors.
fn leaves(p: &mut Canvas, c: &Coach) {
    const BEHIND: Rgb = [18, 20, 22];
    let l = p.lay(&[LEAF]);
    for &x in &c.windows {
        let pane = around(x, c.z(29.0), WINDOW[0], WINDOW[1]);
        p.over(&l, c.window(x), |d, _, a, b| d.mix(BEHIND, cover(pane, a, b, 0.1)));
    }
    for s in [-1.0, 1.0] {
        let area = c.door(s);
        let x = s * c.door_x;
        let (pane, frame) = (around(x, c.z(29.4), 4.2, 9.0), around(x, c.z(29.4), 5.2, 10.0));
        p.over(&l, area, |d, sp, a, b| {
            if cover(frame, a, b, 0.1) > 0.5 {
                d.painted(sp, BRONZE);
                d.high += 0.2;
            }
            d.mix(BEHIND, cover(pane, a, b, 0.1));
        });
        // a sunk panel, a plate for the feet, a handle
        p.raise(&l, around(x, 18.0, 4.4, 5.6), -0.22, 0.25);
        let brass = [([[area[0][0] + 0.4, area[0][1] - 0.4], [13.5, 14.7]], 0.05), (around(x + 2.4, c.z(22.6), 0.4, 1.3), 0.3)];
        for (place, high) in brass {
            p.over(&l, place, |d, sp, a, b| {
                if cover(place, a, b, 0.1) > 0.45 {
                    d.brass(sp);
                    d.high += high;
                }
            });
        }
        for x in [area[0][0] + 0.25, area[0][1] - 0.25] {
            p.joint(&l, [x, 13.3], [x, area[1][1]], 0.14);
        }
    }
}

fn top(p: &mut Canvas, c: &Coach) {
    let r = p.lay_by(&[ROOF, GUTTER], |s| [s.at.x, s.at.y]);
    // sheets with a standing seam every so often
    let step = 7.7;
    let n = (c.body / step) as i32;
    p.over(&r, [[-c.half, c.half], [-20.0, 20.0]], |d, s, a, b| {
        let k = (a / step).round();
        let off = (a - k * step).abs();
        let own = NOISE.pick((k + 90.0) as usize, if b.abs() < UPPER_Y { 3 } else { 9 });
        d.light(0.93 + 0.14 * own);
        if k.abs() as i32 <= n {
            let seam = ramp(off, 0.34, 0.16);
            d.high += 0.34 * seam;
            d.light(1.0 + 0.2 * seam - 0.24 * ramp(off, 0.95, 0.4) * (1.0 - seam));
        }
        // it is rubbed where the rain runs off
        d.mix([112, 108, 101], 0.22 * ramp(NOISE.rough(a * 0.5 + 9.0, b * 0.12), 0.5, 0.8) * (1.0 - s.n.z * 0.4));
        d.mix(DUST, 0.12 * ramp(b.abs(), 15.0, 18.4));
    });
    // the wall of the raised middle: small windows in their frames
    let u = p.lay(&[UPPER]);
    for &x in &c.pairs {
        let (pane, frame) = (around(x, c.z(43.7), 14.8, 2.0), around(x, c.z(43.7), 15.7, 2.8));
        p.raise(&u, frame, 0.22, 0.12);
        p.raise(&u, pane, -0.4, 0.12);
        p.over(&u, frame, |d, _, a, b| {
            d.light(1.0 - 0.35 * cover(frame, a, b, 0.1));
            d.mix([18, 20, 22], cover(pane, a, b, 0.1));
        });
    }
    p.all(&[VENT], |d, s| {
        // slits where the air comes out
        if s.n.y.abs() > 0.8 {
            let slit = ((s.at.z * 5.2).sin() * 2.0).clamp(0.0, 1.0);
            d.light(1.0 - 0.7 * slit);
            d.high -= 0.12 * slit;
        }
        d.light(0.86);
    });
}

fn end(p: &mut Canvas, c: &Coach) {
    let e = p.lay(&[END]);
    let (top, door) = (c.z(37.3), [[-5.2, 5.2], [14.2, c.z(37.0)]]);
    let [sash, pane] = [[5.7, 9.4], [4.6, 8.2]].map(|[w, h]| around(0.0, c.z(29.4), w, h));
    let panel = around(0.0, 18.4, 5.0, 6.2);
    p.over(&e, door, |d, s, a, b| {
        if s.n.x.abs() < 0.9 || s.at.x.abs() > c.body + 0.1 || cover(door, a, b, 0.1) < 0.5 {
            return;
        }
        // the door at the end of the aisle
        d.painted(s, [58, 60, 62]);
        let sash = cover(sash, a, b, 0.1);
        d.high += 0.2 * sash - 0.2 * cover(panel, a, b, 0.3);
        d.mix(BRONZE, sash);
        d.mix([18, 20, 22], cover(pane, a, b, 0.1));
    });
    for s in [-1.0, 1.0] {
        for y in [8.9, 11.6, 17.0] {
            p.rivets(&e, [s * y, 14.8], [s * y, top - 0.8], 1.1, 0.19);
        }
        p.joint(&e, [s * 10.2, 14.0], [s * 10.2, top], 0.16);
    }
    p.rivets(&e, [-17.0, 14.7], [17.0, 14.7], 1.1, 0.19);
    p.runs(&e, [[-18.0, 18.0], [16.0, top]], GRIME, 0.5, 21.0);
}

/// Doors of the battery boxes with their hinges and catches.
fn boxes(p: &mut Canvas) {
    let b = p.lay_by(&[BOX], |s| [s.flat[0], s.at.z]);
    let Some((low, high)) = p.reach(&b, 0).filter(|(low, high)| high - low > 9.0) else { return };
    let mid = (low + high) * 0.5;
    p.joint(&b, [mid, 5.8], [mid, 11.6], 0.18);
    for s in [-1.0, 1.0] {
        let (x, wide) = (mid + s * (high - low) * 0.25, (high - low) * 0.5 - 1.1);
        p.raise(&b, around(x, 8.6, wide, 4.9), 0.2, 0.15);
        p.raise(&b, around(x, 8.6, wide - 1.4, 3.4), -0.16, 0.2);
        for by in [-0.5, 0.5] {
            let hinge = around(x + by * (wide - 1.6), 11.0, 0.5, 1.2);
            p.raise(&b, hinge, 0.25, 0.1);
            p.over(&b, hinge, |d, _, a, z| d.light(1.0 + 0.4 * cover(hinge, a, z, 0.1)));
        }
        let catch = around(mid + s * 0.7, 8.6, 0.45, 1.5);
        p.over(&b, catch, |d, sp, a, z| {
            if cover(catch, a, z, 0.1) > 0.4 {
                d.cast(sp);
                d.light(1.8);
                d.high += 0.3;
            }
        });
    }
}

/// Half a head, for the height of a window.
const HEAD: f32 = 0.084;

/// The seats in each window: where a head is, which way it looks, and who sits there: how high, how big,
/// what is on the head and which coat.
type Seat = (f32, f32, Option<(f32, f32, Who, usize)>);
const SEATS: [&[Seat]; 6] = [
    &[(0.46, 1.0, Some((0.52, 1.0, Who::Soft, 0)))],
    &[(0.27, 1.0, Some((0.55, 0.96, Who::Round, 1))), (0.8, -1.0, Some((0.52, 1.02, Who::Bare, 3)))],
    &[(0.6, -1.0, Some((0.53, 1.0, Who::Bun, 4)))],
    &[(0.24, 1.0, Some((0.51, 1.03, Who::Soft, 5))), (0.79, -1.0, Some((0.63, 0.8, Who::Cap, 2)))],
    &[(0.36, 1.0, None), (0.95, 1.0, Some((0.52, 1.0, Who::Bare, 0)))],
    &[(0.55, 1.0, Some((0.54, 0.96, Who::Round, 4)))],
];

/// What one sees in a window at `a` to the right and `b` down.
fn view(k: usize, a: f32, b: f32, full: bool) -> Light {
    const SOFT: f32 = 0.012;
    // inside a rounded box: 1, outside: 0
    let shape = |x: f32, y: f32, w: f32, h: f32, r: f32| {
        // (a window is 7.8 by 10.2)
        let (dx, dy) = (((a - x) * 0.78).abs() - w * 0.78 + r, (b - y).abs() - h + r);
        ramp(dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r, SOFT, -SOFT)
    };
    if k == 7 {
        return upper_light(a, b, full);
    }
    let door = k == 6;
    // a dark ceiling, warm light on the far wall
    let mut c = if full {
        let glow = (1.0 - ((a - 0.5) * 0.9).hypot((b - 0.24) * 1.2)).clamp(0.0, 1.0);
        mix([136.0, 92.0, 48.0], [252.0, 212.0, 138.0], glow * 1.05)
    } else {
        [24.0, 28.0, 30.0].map(|v| v * (1.25 - 0.6 * b))
    };
    let dark: Light = if full { [58.0, 36.0, 22.0] } else { [13.0, 14.0, 15.0] };
    if !door {
        // a window of the other side
        let far = shape(0.24 + 0.5 * NOISE.pick(k, 5), 0.42, 0.2, 0.2, 0.02);
        c = if full { mix(c, [150.0, 128.0, 92.0], far * 0.4) } else { mix(c, [74.0, 88.0, 92.0], far * 0.55) };
        // the rack for bags under the ceiling, and a lamp
        c = mix(c, dark, ramp((b - 0.15).abs(), 0.022, 0.012) * 0.55);
        if full {
            let lamp = [0.3, 0.72, 0.5, 0.2, 0.8, 0.45][k];
            c = mix(c, [255.0, 240.0, 196.0], ramp(((a - lamp) * 0.78).hypot(b - 0.07), 0.14, 0.03));
            if k != 3 {
                c = mix(c, dark, shape(0.7 - 0.13 * k as f32, 0.105, 0.09, 0.045, 0.02) * 0.75);
            }
        }
        for &(x, face, who) in SEATS[k] {
            // (a window is 7.8 by 10.2)
            let at = |y: f32, size: f32| [(a - x) * 0.78 / (HEAD * size) * face, (b - y) / (HEAD * size)];
            c = seat(c, at(0.53, 1.0), 1.7, if full { [92.0, 60.0, 34.0] } else { [27.0, 31.0, 28.0] });
            if let Some((y, size, who, coat)) = who.filter(|_| full) {
                c = rider_in(0.8, c, at(y, size), who, coat, Pose::Sits);
            }
        }
    }
    if !full && matches!(k, 1 | 4) {
        // a blind half down
        let foot = if k == 1 { 0.34 } else { 0.22 };
        c = mix(c, [92.0, 80.0, 58.0], ramp(b, foot + SOFT, foot - SOFT) * 0.8);
        c = mix(c, [40.0, 34.0, 26.0], ramp((b - foot).abs(), 0.02, 0.01));
    }
    // the shade of the frame, the bar of the upper sash, the sky in the glass
    let edge = (a.min(1.0 - a) * 0.78).min(b).min(1.0 - b);
    c = c.map(|v| v * (0.55 + 0.45 * ramp(edge, 0.0, 0.06)));
    if !door {
        c = mix(c, [40.0, 33.0, 24.0], ramp((b - 0.27).abs(), 0.02, 0.012));
    }
    let across = a + b * 0.45;
    let sheen = ramp((across - 0.62).abs(), 0.2, 0.05) * 0.5 + ramp((across - 1.02).abs(), 0.07, 0.02) * 0.4;
    mix(c, [172.0, 186.0, 196.0], sheen * if full { 0.1 } else { 0.16 })
}

/// Four small panes of ribbed glass under the roof.
pub fn upper_light(a: f32, b: f32, full: bool) -> Light {
    let bar = ramp(((a * 4.0).fract() - 0.5).abs(), 0.46, 0.485);
    let rib = 0.5 + 0.5 * (a * 420.0).sin();
    let lit = 1.0 - 0.15 * ((a * 4.0).floor() - 1.5).abs();
    let c = if full {
        [236.0, 192.0, 118.0].map(|v| v * (0.96 + 0.1 * rib) * lit * (1.05 - 0.25 * b))
    } else {
        [38.0, 46.0, 50.0].map(|v| v * (0.8 + 0.3 * rib))
    };
    mix(c, [26.0, 25.0, 24.0], bar)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    #[test]
    fn it_is_closed_and_keeps_to_its_size() {
        for (length, rise) in [(98.0, 0.0), (98.3, 1.65), (139.5, 0.0), (139.5, 1.65)] {
            let c = Coach::new(length, rise);
            let m = shell(&c);
            assert_eq!(closed(&m), Ok(()), "{length} {rise}");
            let most = |k: usize| m.positions.iter().map(|p| p[k]).fold(f32::MIN, f32::max);
            let least = |k: usize| m.positions.iter().map(|p| p[k]).fold(f32::MAX, f32::min);
            assert!((most(0) - length * 0.5).abs() < 0.01 && (least(0) + length * 0.5).abs() < 0.01);
            assert!(most(1) < 19.4 && least(1) > -19.4 && least(2) > 4.5 && most(2) < 51.0 + rise, "{} {}", most(1), most(2));
        }
    }

    #[test]
    fn what_is_drawn_of_it_stays_small() {
        for (length, most) in [(98.3, 3200), (139.5, 3900)] {
            let b = build(length, 1.65);
            let count: usize = b.meshes.iter().map(|m| m.triangles.len()).sum();
            assert!(count < most, "{length}: {count} triangles");
        }
    }
}
