//! The European cars on four wheels for animals and fish: a cattle van of 1880 to 1896, open above its
//! sides so that one sees the heads of the cattle, and the van for fish that one such was made into in
//! 1904, with louvres in place of the opening. X runs along the car, Y to its left, Z up from the rails.
use crate::bake::shapes::{bar, block, both, drum, loft, plate, rods, turned};
use crate::bake::stuff::{Boards, DUST, GRIME, NOISE, chance, ramp};
use crate::bake::{Area, Built, Canvas, Dab, Lay, Plan, Share, Spot, Wear, alike, bake, cover, mark};
use crate::early_freight::{WHITE, worn};
use crate::early_model::{ALOFT, FLOOR, IRON, Places, ROLLING, SOLE, TYRE, WEB, axle_box, chain, lift, row, shoe, turned_to, wheel_iron};
use crate::early_stock::{Load, MORE};
use crate::goods::fresh;
use crate::herd::{self, Beast, HIDE, HORN, LEG};
use crate::wagon_model::Mesh;
use macroquad::math::{Vec3, vec2, vec3};
use std::f32::consts::TAU;

const SPRING: u8 = 20;
const HEAD: u8 = 21;
const WALL: u8 = 60;
const POST: u8 = 61;
const END: u8 = 62;
const ROOF: u8 = 63;
const EDGE: u8 = 64;
const LOUVRE: u8 = 65;
const DOOR: u8 = 66;
const LITTER: u8 = 67;
const CEILING: u8 = 68;
const LEAF: u8 = 69;
const DECK: u8 = 70;
/// Iron on the wood: corner plates, bolts, hinges.
const PLATE: u8 = 71;

/// Half the width of the doors.
pub(crate) const WIDE: f32 = 9.4;
/// How far they slide.
const SLIDE: f32 = WIDE * 2.0 + MORE;
/// The tread of a wheel, and so how high its axle lies.
const TREAD: f32 = 6.2;
const PLANK: f32 = 2.5;
/// How high the roof of those after 1900 is.
pub(crate) const LATER: f32 = 46.0;

struct Van {
    load: Load,
    half: f32,
    body: f32,
    side: f32,
    /// The floor, the upper edge of the boards, the eaves, the top of the roof.
    foot: f32,
    belt: f32,
    eave: f32,
    top: f32,
    axles: [f32; 2],
    herd: Vec<Beast>,
}

impl Van {
    fn new(load: Load, length: f32, top: f32) -> Self {
        let half = length * 0.5;
        let (body, side, foot) = (half - 5.4, 15.6, 13.6);
        let eave = top - 1.7;
        let belt = foot + (eave - foot) * if load == Load::Fish { 0.64 } else { 0.59 };
        let inner = body - 1.4;
        let herd = match load {
            Load::Cattle => {
                // they stand across the van, as one drove them in
                let n = (inner * 2.0 / 11.8).floor();
                let one = |k: i32| {
                    let way = if [true, false, true, true, false][k as usize % 5] { 1.0 } else { -1.0 };
                    let at = vec3(inner * 2.0 * ((k as f32 + 0.5) / n - 0.5), -way * 3.0, foot + 0.6);
                    let turn = 0.1 * (chance(k as f32, 3.0) - 0.5);
                    Beast { at, way: vec2(0.0, way), turn, coat: [0, 2, 1, 3, 4, 2, 1][k as usize % 7] }
                };
                (0..n as i32).map(one).collect()
            }
            // (on the upper floor; those below it nobody sees)
            Load::Pigs => herd::pen([-inner, inner], 8.0, belt - 3.2, 4.0),
            Load::Fish => Vec::new(),
        };
        Self { load, half, body, side, foot, belt, eave, top, axles: [-half * 0.5, half * 0.5], herd }
    }

    fn fish(&self) -> bool {
        self.load == Load::Fish
    }

    /// The doors reach to the eaves, or only as high as the boards.
    fn door(&self) -> Area {
        [[-WIDE, WIDE], [self.foot + 0.8, if self.fish() { self.eave - 1.3 } else { self.belt }]]
    }

    /// From the post of the door to that of the corner.
    fn bay(&self) -> [f32; 2] {
        [WIDE + 2.0, self.body - 2.2]
    }

    fn middle(&self) -> f32 {
        let [a, b] = self.bay();
        (a + b) * 0.5
    }

    /// Half the length of the frame.
    fn beam(&self) -> f32 {
        self.half - 5.2
    }
}

pub(crate) fn places(load: Load, length: f32, top: f32) -> Places {
    let c = Van::new(load, length, top);
    Places { wall: c.side - 1.3, axles: c.axles.to_vec(), doors: if c.fish() { vec![c.door()] } else { Vec::new() } }
}

fn shell(c: &Van) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    frame(m, c);
    let (y, foot, belt, eave) = (c.side, c.foot, c.belt, c.eave);
    block(m, vec3(0.0, 0.0, foot), vec3(c.body * 2.0 - 0.4, y * 2.0 - 0.6, 1.2), mark(LITTER));
    if c.fish() {
        block(m, vec3(0.0, 0.0, (foot + eave) * 0.5), vec3(c.body * 2.0 - 1.0, y * 2.0 - 2.8, eave - foot), mark(LEAF));
    }
    if c.load == Load::Pigs {
        block(m, vec3(0.0, 0.0, belt - 3.9), vec3(c.body * 2.0 - 1.0, y * 2.0 - 2.0, 1.4), mark(DECK));
    }
    let [a, b] = c.bay();
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        for t in [-1.0, 1.0] {
            let bay = |m: &mut Mesh, z: [f32; 2], deep: f32, part: u8| {
                let size = vec3(b - a + 1.0, 0.9, z[1] - z[0]);
                block(m, at(t * (a + b) * 0.5, y - deep, (z[0] + z[1]) * 0.5), size, mark(part));
            };
            bay(m, [foot, belt], 1.0, WALL);
            if c.fish() {
                bay(m, [belt, eave], 1.3, LOUVRE);
            } else {
                // a rod keeps the heads in
                let z = belt + (eave - belt) * 0.52;
                rods(m, &[at(t * a - t, y - 0.8, z), at(t * b + t, y - 0.8, z)], 0.28, mark(IRON));
            }
            // posts beside the doors and at the corner, a thin one between them above
            bar(m, at(t * (WIDE + 1.0), y - 0.55, foot - 1.0), at(t * (WIDE + 1.0), y - 0.55, eave), Vec3::X, [1.4, 2.0], mark(POST));
            bar(m, at(t * (c.body - 1.1), y - 0.5, foot - 2.6), at(t * (c.body - 1.1), y - 0.5, eave), Vec3::X, [1.5, 2.3], mark(POST));
            bar(m, at(t * c.middle(), y - 0.8, belt), at(t * c.middle(), y - 0.8, eave), Vec3::X, [1.0, 1.0], mark(POST));
            bar(m, at(t * (a - 0.4), y - 0.5, belt - 0.5), at(t * (b + 0.4), y - 0.5, belt - 0.5), Vec3::Z, [1.1, 1.5], mark(POST));
            // the brace from the corner down to the door, held by iron at both ends
            let (p, q) = (at(t * (b + 0.2), y - 0.5, belt - 1.6), at(t * (a - 0.2), y - 0.5, foot + 2.2));
            bar(m, p, q, Vec3::Y, [1.7, 1.0], mark(POST));
            let way = (q - p).normalize();
            let out = at(0.0, 0.12, 0.0);
            for (from, way, along) in [(p, way, -t), (q, -way, t)] {
                let end = from + out;
                bar(m, end, end + way * 4.0, Vec3::Y, [1.2, 0.9], alike(PLATE));
                bar(m, end - way * 0.6, end + at(along * 4.0, 0.0, 0.0), Vec3::Y, [1.1, 0.9], alike(PLATE));
            }
            // straps down over the frame
            for x in [WIDE + 1.0, c.body * 0.62, c.body - 4.4] {
                bar(m, at(t * x, y - 0.05, 10.8), at(t * x, y - 0.05, foot + 1.4), Vec3::X, [0.4, 1.1], alike(PLATE));
            }
        }
        // the rails along the foot and under the roof
        bar(m, at(-c.body + 0.4, y - 0.6, foot + 0.3), at(c.body - 0.4, y - 0.6, foot + 0.3), Vec3::Z, [1.4, 1.8], mark(POST));
        bar(m, at(-c.body + 0.2, y - 0.6, eave - 0.6), at(c.body - 0.2, y - 0.6, eave - 0.6), Vec3::Z, [1.5, 1.7], mark(POST));
        // on these the doors go to the back
        let [_, [z0, z1]] = c.door();
        for (z, high) in [(z1 + 0.5, 0.8), (z0 - 0.7, 0.5)] {
            bar(m, vec3(-WIDE - SLIDE, s * (y + 0.9), z), vec3(WIDE + 0.9, s * (y + 0.9), z), Vec3::Z, [0.45, high], mark(IRON));
        }
        for x in row(4, (SLIDE + 14.0) / 3.2) {
            block(m, vec3(x - SLIDE * 0.5, s * (y + 0.4), z1 + 0.5), vec3(0.7, 1.2, 1.1), alike(IRON));
        }
        // the end: boards up to the roof, two posts
        block(m, at(c.body - 0.7, 0.0, (foot + eave) * 0.5), vec3(0.9, y * 2.0 - 1.4, eave - foot), mark(END));
        let arch = arch(c, 0.0);
        let p = |&(y, z): &(f32, f32)| at(c.body - 1.1, y, z - 0.5);
        let outline: Vec<Vec3> = arch[1..arch.len() - 1].iter().map(p).collect();
        plate(m, &outline, at(0.9, 0.0, 0.0), mark(END), mark(END));
        for t in [-1.0, 1.0] {
            bar(m, at(c.body + 0.2, t * 5.4, 10.8), at(c.body + 0.2, t * 5.4, eave + 0.6), Vec3::Y, [1.0, 1.8], mark(POST));
        }
        bar(m, at(c.body + 0.1, -y + 0.4, foot + 0.3), at(c.body + 0.1, y - 0.4, foot + 0.3), Vec3::Z, [0.9, 1.8], mark(POST));
        for (k, z) in [18.0, 23.6, 29.2, 34.8].into_iter().enumerate() {
            let step = [at(c.body - 0.3, 11.4, z), at(c.body + 1.5, 11.0 - 0.2 * k as f32, z)];
            bar(m, step[0], step[1], Vec3::Z, [3.2, 0.35], alike(IRON));
        }
    }
    roof(m, c);
    mesh
}

/// The roof from the outside to the middle and back.
fn arch(c: &Van, over: f32) -> Vec<(f32, f32)> {
    let w = c.side + over;
    let rise = c.top - c.eave - 0.5;
    let mut half = vec![(w, c.eave - 0.1), (w, c.eave + 0.5)];
    half.extend([0.8f32, 0.6, 0.4, 0.2, 0.0].map(|t| (w * t, c.eave + 0.5 + rise * (1.0 - t * t))));
    both(&half)
}

fn roof(m: &mut Mesh, c: &Van) {
    let roof = arch(c, 0.5);
    let last = roof.len() - 1;
    let part = |i: usize| match i {
        i if i == last => mark(CEILING),
        i if i == 0 || i == last - 1 => mark(EDGE),
        _ => mark(ROOF),
    };
    loft(m, [-c.body - 0.5, c.body + 0.5], [&roof, &roof], |i| i > 1 && i < last - 1, part, mark(EDGE));
    if c.fish() {
        // a raised lid over the middle
        let lid: Vec<(f32, f32)> = vec![(7.0, c.top - 0.6), (7.0, c.top + 0.5), (0.0, c.top + 0.8)];
        loft(
            m,
            [-WIDE * 1.5, WIDE * 1.5],
            [&both(&lid); 2].map(|v| &**v),
            |_| false,
            |i| mark(if i == 1 || i == 2 { ROOF } else { EDGE }),
            mark(EDGE),
        );
        return;
    }
    // hoops under the boards
    for x in row((c.body / 5.5) as i32, c.body * 2.0 / (c.body / 5.5).floor()) {
        block(m, vec3(x, 0.0, c.eave - 0.3), vec3(1.0, c.side * 2.0 - 2.0, 1.2), alike(CEILING));
    }
}

/// The frame of timber with its buffers and chains, and the brake with the lever along the side.
fn frame(m: &mut Mesh, c: &Van) {
    let (beam, y) = (c.beam(), 13.6);
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        bar(m, at(-beam, y - 0.9, 11.9), at(beam, y - 0.9, 11.9), Vec3::Z, [1.8, 3.0], mark(SOLE));
        block(m, at(beam - 0.3, 0.0, 11.9), vec3(1.8, c.side * 2.0 - 1.0, 3.2), mark(SOLE));
        for x in row(5, beam * 0.4).into_iter().filter(|x| c.axles.iter().all(|a| (a - x).abs() > 7.0)) {
            block(m, at(x, y * 0.5, 11.9), vec3(1.6, y - 1.0, 2.4), alike(SOLE));
        }
        let from = beam + 0.6;
        let l = c.half - from;
        for t in [-1.0, 1.0] {
            let rings =
                [(0.0, 0.0), (0.0, 1.9), (0.5, 1.5), (l - 1.9, 1.15), (l - 1.8, 0.7), (l - 0.7, 0.7), (l - 0.6, 2.6), (l, 2.3), (l, 0.0)];
            turned(m, at(from, t * 11.0, 11.9), Vec3::X * s, &rings, 10, |i| alike(if i > 5 { HEAD } else { IRON }));
            chain(m, at(from + 0.8, t * 5.4, 11.0), at(from + 1.0, t * 5.4, 6.4));
        }
        bar(m, at(from - 0.2, 0.0, 11.6), at(c.half - 1.2, 0.0, 11.4), Vec3::Z, [0.9, 1.0], alike(IRON));
        chain(m, at(c.half - 0.9, 0.0, 11.2), at(c.half + 0.1, 0.0, 6.8));
        // the lever, its guide, and the irons that hold its shaft
        let x = c.axles[1];
        let out = y + 1.9;
        bar(m, at(-1.4, out, 7.2), at(x * 0.5, out, 8.0), Vec3::Z, [0.45, 1.0], alike(IRON));
        bar(m, at(x * 0.5, out, 8.0), at(x + 11.0, out, 10.6), Vec3::Z, [0.45, 1.0], alike(IRON));
        rods(m, &[at(x + 9.4, y, 12.4), at(x + 9.4, out + 0.5, 11.6), at(x + 9.4, out + 0.5, 5.0), at(x + 9.4, y, 4.8)], 0.3, alike(IRON));
        for t in [-1.0, 1.0] {
            bar(m, at(-1.0 + t * 4.2, y - 0.2, 10.8), at(-1.0, y - 0.2, 6.6), Vec3::Y, [1.0, 0.5], alike(IRON));
        }
        rods(m, &[at(-1.0, 0.0, 7.2), at(-1.0, out, 7.2)], 0.45, alike(IRON));
    }
}

/// What stands around the wheels: plates that guide the axles, boxes, long springs, brakes.
fn running(c: &Van) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let y = 13.8;
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        let out = at(0.0, 1.0, 0.0);
        for &x in &c.axles {
            for t in [-1.0, 1.0] {
                let p = |dx: f32, z: f32| at(x + t * dx, y - 0.4, z);
                plate(m, &[p(1.6, 11.0), p(3.0, 11.0), p(2.5, 3.6), p(1.6, 3.6)], out * 0.45, alike(IRON), alike(IRON));
                plate(m, &[p(5.8, 11.0), p(7.6, 11.0), p(2.5, 4.2), p(2.5, 5.9)], out * 0.4, alike(IRON), alike(IRON));
            }
            block(m, at(x, y - 0.1, 3.6), vec3(5.4, 0.6, 0.6), alike(IRON));
            axle_box(m, &at, [x, y, TREAD], alike(SPRING));
            // leaves of the spring, shorter towards the axle
            for (k, l) in [9.6, 6.6, 3.6].into_iter().enumerate() {
                let z = 9.6 - k as f32 * 0.44;
                for t in [-1.0, 1.0] {
                    bar(m, at(x, y + 1.2, z), at(x + t * l, y + 1.2, z + l * l * 0.013), Vec3::Z, [1.4, 0.36], alike(SPRING));
                }
            }
            block(m, at(x, y + 1.2, 8.7), vec3(1.5, 1.8, 2.7), alike(IRON));
            for t in [-1.0, 1.0] {
                block(m, at(x + t * 9.9, y + 1.0, 11.0), vec3(1.3, 2.0, 1.4), alike(IRON));
            }
            let inner = -x.signum();
            shoe(m, &at, [x, TREAD, TREAD], inner, alike(IRON));
            rods(m, &[at(x + inner * 7.6, 10.6, 6.4), at(-1.0, 10.8, 7.4)], 0.34, alike(IRON));
        }
    }
    mesh
}

/// Two wheels with eight open spokes on their axle, in the middle of the car.
fn pair() -> Mesh {
    const INNER: f32 = 9.3;
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let axis = vec3(0.0, 0.0, TREAD);
    for s in [-1.0, 1.0] {
        let (a, out) = (axis + Vec3::Y * s * INNER, Vec3::Y * s);
        let rim = TREAD - 1.15;
        let tyre = [(0.0, rim), (0.1, TREAD + 0.45), (0.55, TREAD + 0.08), (2.2, TREAD - 0.12), (2.2, rim), (0.0, rim)];
        turned(m, a, out, &tyre, 18, |_| alike(TYRE));
        turned(m, a, out, &[(-0.3, 0.0), (-0.3, 1.5), (2.8, 1.2), (2.8, 0.0)], 8, |_| alike(TYRE));
        for k in 0..8 {
            let (sin, cos) = (TAU * (k as f32 + 0.5) / 8.0).sin_cos();
            let way = vec3(cos, 0.0, sin);
            let mid = a + out * 1.1;
            bar(m, mid + way, mid + way * (rim + 0.1), out, [1.0, 0.7], alike(WEB));
        }
    }
    drum(m, axis - Vec3::Y * 13.6, axis + Vec3::Y * 13.6, 0.75, 6, alike(IRON));
    mesh
}

/// The doors as they are when shut, of two leaves. The real ones swing, the game slides them.
fn doors(c: &Van) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let [_, [z0, z1]] = c.door();
    let mid = (z0 + z1) * 0.5;
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(x, s * (c.side + y), z);
        block(m, at(0.0, 0.75, mid), vec3(WIDE * 2.0 + 0.4, 0.5, z1 - z0), mark(DOOR));
        let rail = |m: &mut Mesh, z: f32, high: f32| {
            bar(m, at(-WIDE - 0.2, 1.1, z), at(WIDE + 0.2, 1.1, z), Vec3::Z, [0.6, high], mark(POST));
        };
        let stile = |m: &mut Mesh, x: f32, from: f32| {
            bar(m, at(x, 1.15, from), at(x, 1.15, z1), Vec3::X, [0.6, 1.5], mark(POST));
        };
        rail(m, z1 - 0.7, 1.4);
        rail(m, z0 + 0.7, 1.4);
        if c.fish() {
            rail(m, c.belt - 0.5, 1.5);
            for x in [-WIDE + 0.55, -0.85, 0.85, WIDE - 0.55] {
                stile(m, x, z0);
            }
            // a brace in each leaf, up to the middle
            for t in [-1.0, 1.0] {
                bar(m, at(t * (WIDE - 1.6), 1.05, z0 + 1.6), at(t * 1.9, 1.05, c.belt - 1.6), Vec3::Y, [1.3, 0.5], mark(POST));
            }
        } else {
            // the lower half falls down as a ramp, above it are two small leaves
            let flap = z0 + (z1 - z0) * 0.44;
            rail(m, flap, 1.3);
            for x in [-WIDE + 0.55, -0.85, 0.85, WIDE - 0.55] {
                stile(m, x, flap);
            }
            for x in [-WIDE + 2.0, 0.0, WIDE - 2.0] {
                bar(m, at(x, 1.15, z0 + 0.3), at(x, 1.15, flap + 1.8), Vec3::X, [0.5, 1.0], alike(PLATE));
            }
        }
        // hinges, and the bolt in the middle
        for t in [-1.0, 1.0] {
            for z in [z1 - 0.8, z0 + 0.8] {
                bar(m, at(t * (WIDE + 0.4), 1.45, z), at(t * (WIDE - 4.0), 1.45, z), Vec3::Z, [0.35, 0.8], alike(PLATE));
            }
        }
        let z = if c.fish() { c.belt - 0.4 } else { z1 - 2.6 };
        block(m, at(0.0, 1.65, z), vec3(3.6, 0.5, 0.9), alike(PLATE));
        drum(m, at(0.7, 1.4, z - 1.0), at(0.7, 2.0, z - 1.0), 0.7, 8, alike(PLATE));
    }
    mesh
}

/// The meshes: the car, what stands around its wheels, a pair of these, the doors, the load.
pub(crate) fn build(load: Load, length: f32, top: f32) -> Built {
    let c = Van::new(load, length, top);
    let (mut shell, mut frame, mut wheels, mut doors) = (shell(&c), running(&c), pair(), doors(&c));
    let mut herd = Mesh::default();
    for (k, b) in c.herd.iter().enumerate() {
        if load == Load::Pigs { herd::pig(&mut herd, b, false) } else { herd::cow(&mut herd, b, k, false) }
    }
    let fine = |part: u8| match part {
        FLOOR | LEAF => 0.25,
        LEG | HORN => 0.4,
        CEILING | DECK | LITTER => 0.5,
        HIDE.. => 0.6,
        IRON | SPRING | SOLE | HEAD => 0.75,
        ROOF | EDGE | TYRE | WEB => 0.8,
        _ => 1.0,
    };
    lift(&mut wheels, ALOFT);
    let baked = {
        let mut all = vec![&mut shell, &mut frame, &mut wheels, &mut doors];
        if !c.herd.is_empty() {
            all.push(&mut herd);
        }
        let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 11.0, fine: &fine, also: &[], loose: 2 };
        bake(&mut all, &plan, |p| paint(p, &c))
    };
    lift(&mut wheels, -ALOFT);
    Built { meshes: vec![shell, frame, wheels, doors, herd], baked, more: Vec::new() }
}

fn paint(p: &mut Canvas, c: &Van) {
    let own = Wear::default();
    p.wear = match p.part() {
        WALL | END | DOOR | LOUVRE => Wear { grime: 0.6, dust: 0.3, reach: 21.0, soot: 0.0, rain: 0.35, edges: 0.5, rust: 0.0, ..own },
        POST | EDGE => Wear { grime: 0.5, dust: 0.3, reach: 20.0, soot: 0.1, rain: 0.25, edges: 0.7, rust: 0.0, ..own },
        ROOF => Wear { grime: 0.6, dust: 0.0, soot: 0.45, rain: 0.2, edges: 0.3, rust: 0.0, ..own },
        LITTER | CEILING | LEAF | DECK => Wear { grime: 0.5, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, ..own },
        PLATE => Wear { grime: 0.3, dust: 0.2, soot: 0.0, rain: 0.1, edges: 0.5, rust: 0.12, ..own },
        TYRE | WEB => ROLLING,
        SOLE => Wear { rust: 0.0, soot: 0.0, rain: 0.2, ..own },
        SPRING => Wear { rust: 0.1, soot: 0.0, ..own },
        _ => Wear { grime: 0.6, dust: 0.3, reach: 15.0, soot: 0.0, rain: 0.2, edges: 0.5, ..own },
    };
    below(p);
    worn(p, &[WALL, END, DOOR], Boards { wide: PLANK, upright: false, joint: 0.2 }, if c.fish() { 0.12 } else { 0.4 });
    worn(p, &[POST, EDGE], Boards { wide: 60.0, upright: false, joint: 0.0 }, if c.fish() { 0.06 } else { 0.25 });
    p.all(&[POST], |d, _| d.light(if c.fish() { 1.05 } else { 1.12 }));
    p.all(&[WALL, END], |d, s| {
        // whitewashed inside against sickness
        let out = s.at.y * s.n.y > 0.5 || s.at.x * s.n.x > 0.5;
        if !out && !c.fish() {
            d.mix([190, 180, 160], 0.7);
            d.dull(0.8);
        }
    });
    p.all(&[PLATE], |d, s| {
        d.painted(s, [46, 45, 46]);
        d.mirror = 20.0;
        // heads of bolts along it
        let off = ((s.at.x / 1.5).fract().abs() - 0.5).abs() * 1.5;
        let on = ramp(off, 0.3, 0.16) * ramp(s.edge, 0.2, 0.4);
        d.high += 0.2 * on;
        d.light(1.0 + 0.4 * on);
    });
    p.all(&[ROOF], |d, s| {
        d.canvas(s, if c.fish() { [150, 149, 142] } else { [108, 106, 100] });
        let off = (s.at.x / 7.0 - (s.at.x / 7.0).round()).abs() * 7.0;
        d.high += 0.1 * ramp(off, 0.3, 0.12);
        d.light(1.0 - 0.14 * ramp(off, 0.6, 0.25));
    });
    p.all(&[CEILING, DECK], |d, s| fresh(d, s, [168, 146, 112], 2.4));
    p.all(&[LEAF], |d, s| d.planks(s, Boards { wide: 1.8, upright: false, joint: 0.1 }));
    p.all(&[LITTER], |d, s| {
        d.lumps(s, [186, 158, 96]);
        d.high *= 0.3;
        (d.shine, d.mirror) = (16.0, 0.0);
        d.mix(DUST, 0.3);
    });
    if c.load == Load::Pigs {
        herd::paint_pigs(p, &c.herd)
    } else {
        herd::paint_cattle(p, &c.herd, 0.35)
    }
    p.all(&[LOUVRE], |d, s| louvre(d, s, c));
    if c.fish() {
        // those of the doors
        let l = p.lay(&[DOOR]);
        p.over(&l, [[-WIDE, WIDE], [c.belt, c.eave]], |d, s, _, b| {
            if b > c.belt {
                louvre(d, s, c);
            }
        });
    }
    if p.outside() {
        side(p, c);
    }
}

/// Slats one over the other, each leaning out at its foot: light below, and dark where it goes under the
/// next one.
fn louvre(d: &mut Dab, s: &Spot, c: &Van) {
    let n = ((c.eave - c.belt) / 1.45).round();
    let step = (c.eave - c.belt) / n;
    let up = (s.at.z - c.belt) / step;
    let on = up - up.floor();
    d.high = 0.0;
    d.paint(s);
    d.light(1.04 - 0.72 * ramp(on, 0.35, 0.95) - 0.25 * ramp(on, 0.1, 0.0));
    d.dull(0.6);
    d.high += 0.5 * (1.0 - on);
    d.fine = true;
}

fn below(p: &mut Canvas) {
    p.all(&[FLOOR, IRON], |d, s| d.iron(s));
    p.all(&[SPRING, HEAD], |d, s| {
        d.iron(s);
        d.light(1.25);
    });
    worn(p, &[SOLE], Boards { wide: 60.0, upright: false, joint: 0.0 }, 0.2);
    p.all(&[SOLE], |d, _| d.light(0.72));
    p.all(&[WEB, TYRE], |d, s| {
        let r = s.at.x.hypot(s.at.z - TREAD - ALOFT);
        wheel_iron(d, s, r);
        if s.n.y.abs() < 0.5 && r > TREAD - 0.4 {
            // the tread is bright
            d.mix([132, 128, 122], 0.65);
            (d.shine, d.mirror) = (110.0, 50.0);
        }
        d.mix(DUST, 0.25 * ramp(NOISE.rough(s.at.x * 0.4 + 3.0, s.at.z * 0.4), 0.3, 0.7));
    });
}

/// A ring to tie an animal to, or a hook.
fn ring(p: &mut Canvas, l: &Lay, [x, z]: [f32; 2]) {
    p.over(l, [[x - 1.2, x + 1.2], [z - 1.6, z + 1.0]], |d, s, a, b| {
        let off = ((a - x).hypot(b - z + 0.7) - 0.62).abs();
        let eye = (a - x).hypot(b - z - 0.2) - 0.1;
        let on = ramp(off.min(eye), 0.24, 0.12);
        if on > 0.3 {
            let high = d.high.max(0.0) + 0.3 * on;
            d.painted(s, [48, 46, 46]);
            d.high = high;
        }
    });
}

fn side(p: &mut Canvas, c: &Van) {
    let w = p.lay(&[WALL]);
    let [a, b] = c.bay();
    p.runs(&w, [[-c.body, c.body], [c.foot, c.belt]], GRIME, if c.fish() { 0.22 } else { 0.4 }, 5.0);
    for x in [a + 0.9, b - 0.9, c.middle()].into_iter().flat_map(|x| [x, -x]) {
        for by in [-0.5, 0.5] {
            p.rivets(&w, [x + by, c.foot + 1.6], [x + by, c.belt - 1.4], PLANK * 0.5, 0.13);
        }
    }
    let posts = p.lay(&[POST]);
    for x in [WIDE + 1.0, c.body - 1.1].into_iter().flat_map(|x| [x, -x]) {
        for z in [c.foot + 0.3, c.belt - 2.6, c.belt + 1.4, c.eave - 0.6] {
            p.rivets(&posts, [x, z], [x, z + 1.0], 1.0, 0.2);
        }
    }
    let ink = |p: &mut Canvas, at: [f32; 2], high: f32, text: &str| {
        if c.fish() { p.write_by(&w, at, high, 1.0, text, Dab::mix_second) } else { p.write(&w, at, high, 0.95, text, WHITE) }
    };
    let low = c.foot + 1.8;
    if c.fish() {
        // the large ones go on over the braces
        let high = 5.4;
        let mid = (c.foot + c.belt) * 0.5 + 0.4;
        let at = [-c.middle() - crate::early_model::width("FISH", high, 1.0) * 0.5, mid - high * 0.5];
        for lay in [&w, &posts] {
            p.write_by(lay, at, high, 1.0, "FISH", Dab::mix_second);
            crate::painted_fish::fish(p, lay, [c.middle(), mid], 17.0);
        }
        ink(p, [-b + 1.4, low + 1.5], 1.1, "8 TONS");
        ink(p, [-b + 1.4, low], 1.1, "TARE 6-4");
        ink(p, [b - 9.6, low], 1.5, "NO 905");
        return;
    }
    for x in row(3, (b - a) * 0.3).into_iter().flat_map(|x| [c.middle() + x, -c.middle() + x]) {
        ring(p, &w, [x, c.belt - 1.9]);
    }
    ink(p, [-b + 1.4, low + 0.2], 2.2, if c.load == Load::Pigs { "93" } else { "91" });
    ink(p, [-a - 9.6, c.belt - 5.4], 1.6, "8 TONS");
    ink(p, [b - 9.4, low], 1.2, "TARE 5-2");
    let d = p.lay(&[DOOR]);
    // panels sunk into the small leaves
    let [_, [z0, z1]] = c.door();
    let flap = z0 + (z1 - z0) * 0.44;
    for t in [-1.0, 1.0] {
        let area = [[t * 5.2 - 3.0, t * 5.2 + 3.0], [flap + 1.2, z1 - 2.0]];
        p.over(&d, area, |d, _, a, b| {
            let on = cover(area, a, b, 0.2);
            d.high -= 0.35 * on;
            d.light(1.0 - 0.14 * on);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    #[test]
    fn it_is_closed_and_the_animals_look_over_its_sides() {
        for load in [Load::Cattle, Load::Pigs, Load::Fish] {
            for (length, top) in [87.7, 98.4, 118.6].into_iter().flat_map(|l| [40.93, 46.51].map(|t| (l, t))) {
                let c = Van::new(load, length, top);
                for m in [shell(&c), doors(&c)] {
                    assert_eq!(closed(&m), Ok(()), "{load:?} {length} {top}");
                    let reach = |k: usize| m.positions.iter().map(|p| p[k].abs()).fold(0.0, f32::max);
                    let low = m.positions.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
                    assert!(reach(0) < length * 0.5 + 0.8 && reach(1) < 20.0 && low > 1.5, "{load:?} {} {} {low}", reach(0), reach(1));
                }
                let built = build(load, length, top);
                let herd = &built.meshes[4].positions;
                for p in herd {
                    assert!(
                        p[0].abs() < c.body - 0.6 && p[1].abs() < c.side - 0.5 && p[2] > c.foot && p[2] < c.eave + 0.5,
                        "{load:?} {p:?}"
                    );
                }
                let high = herd.iter().map(|p| p[2]).fold(0.0, f32::max);
                assert!(c.fish() || high > c.belt + 4.0, "{load:?} {high} {}", c.belt);
                let [body, frame, wheels, doors, herd] = std::array::from_fn(|k| built.meshes[k].triangles.len());
                let all = body + frame + wheels * 2 + doors + herd;
                assert!(all < 5800, "{load:?} {length}: {all}, of these {body} {doors} {herd} above");
            }
        }
    }
}
