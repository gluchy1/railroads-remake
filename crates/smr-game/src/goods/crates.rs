//! The gondola for manufactured goods, after one of 1946: low sides with pressed ribs, a
//! heavy angle around the top, corrugated ends. In it crates, barrels and an engine.
use super::{DECK, Frame, GEAR, IRON, LETTERS, PAINT, RAIL, TIMBER, baked, deck, fresh};
use crate::bake::shapes::{bar, block, grab, plate, rods, turned, wheel};
use crate::bake::stuff::{NOISE, RUST, chance, ramp};
use crate::bake::{Built, Canvas, Dab, Spot, Wear, alike, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};
use std::f32::consts::TAU;

const SIDE: u8 = 10;
const RIB: u8 = 11;
const INNER: u8 = 12;
const END: u8 = 13;
const CRATE: u8 = 20;
const BARREL: u8 = 21;
const HEAD: u8 = 22;
const BED: u8 = 23;
const WHEEL: u8 = 24;
const BRIGHT: u8 = 25;

/// The thickness of the sides, and the depth of a rib.
const THICK: f32 = 0.6;
const DEEP: f32 = 1.2;

pub(crate) struct Crate {
    pub mid: Vec3,
    pub size: Vec3,
    /// How it is made: 0 with a frame, 1 with a frame and a slanting board, 2 of plain boards with two
    /// cleats.
    pub style: u8,
    /// How much sun it saw, and what is written on it.
    pub tint: f32,
    pub text: [&'static str; 2],
}

struct Gondola {
    f: Frame,
    /// Half the length of its box, its floor, the lower and the upper edge of its sides.
    x: f32,
    floor: f32,
    low: f32,
    rim: f32,
    crates: Vec<Crate>,
    /// The middles of the barrels' feet.
    barrels: Vec<Vec3>,
    /// From where to where the engine goes.
    engine: [f32; 2],
}

/// The radius of a barrel and how high it is.
pub(crate) const CASK: [f32; 2] = [3.9, 11.6];

impl Gondola {
    fn new(length: f32) -> Self {
        let f = Frame::new(length, 18.4, 17.0, 14.0);
        let x = f.end - 0.8;
        let floor = 14.6;
        let mut crates = Vec::new();
        let mut put = |mid: [f32; 2], foot: f32, size: [f32; 3], style: u8, text: [&'static str; 2]| {
            let tint = chance(mid[0] + 2.0, mid[1] + foot);
            crates.push(Crate { mid: vec3(mid[0], mid[1], foot + size[2] * 0.5), size: size.into(), style, tint, text });
        };
        let end = x - THICK - 0.6;
        // the big ones at one end, in two layers
        put([-end + 9.0, 8.0], floor, [17.6, 15.4, 14.6], 1, ["TOOLS", "NET 640"]);
        put([-end + 9.0, -8.0], floor, [17.6, 15.4, 12.6], 0, ["PARTS", "NO 12"]);
        put([-end + 8.0, 7.0], floor + 14.6, [13.4, 12.4, 10.4], 0, ["GLASS", "THIS SIDE UP"]);
        put([-end + 11.0, -7.8], floor + 12.6, [12.0, 13.0, 8.4], 2, ["HARDWARE", "GROSS 310"]);
        // the barrels stand on a flat box
        let from = -end + 18.6;
        put([from + 9.6, 0.0], floor, [18.4, 31.0, 8.0], 2, ["", ""]);
        let mut barrels = Vec::new();
        for (k, x) in [4.6, 13.0].into_iter().enumerate() {
            for y in [-11.4, -3.4, 4.6, 12.2] {
                let luck = chance(x + 1.0, y);
                barrels.push(vec3(from + x + 0.7 * luck, y - 0.4 * k as f32, floor + 8.0));
            }
        }
        // on a longer car more crates, of the same size
        let mut from = from + 19.6;
        while end - from > 46.0 {
            put([from + 8.4, 7.6], floor, [16.0, 15.6, 15.4], 0, ["MACHINERY", "HANDLE WITH CARE"]);
            put([from + 8.4, -8.2], floor, [16.0, 14.6, 17.0], 1, ["PUMPS", "NO 7"]);
            put([from + 7.6, 6.6], floor + 15.4, [11.0, 11.4, 7.4], 2, ["NAILS", "NET 200"]);
            from += 17.6;
        }
        // the engine, and one more crate behind it if there is room
        let engine = [from + 1.0, (from + 25.0).min(end - 0.5)];
        if end - engine[1] > 8.0 {
            let long = (end - engine[1] - 1.4).min(14.0);
            let mid = engine[1] + 0.8 + long * 0.5;
            put([mid, 7.8], floor, [long, 15.6, 16.4], 1, ["LAMPS", "FRAGILE"]);
            put([mid, -8.0], floor, [long, 15.0, 13.4], 0, ["STOVES", "NO 31"]);
            put([mid, -6.6], floor + 13.4, [long * 0.86, 11.0, 7.8], 2, ["SOAP", "NET 90"]);
        }
        Self { f, x, floor, low: 10.6, rim: 25.4, crates, barrels, engine }
    }

    fn ribs(&self) -> Vec<f32> {
        let n = (self.x * 2.0 / 8.7).round();
        (1..n as i32).map(|k| self.x * (k as f32 / n * 2.0 - 1.0)).collect()
    }
}

fn shell(c: &Gondola) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let f = &c.f;
    f.under(m, 7.6);
    block(m, vec3(0.0, 0.0, c.floor - 0.4), vec3(c.x * 2.0, f.wide * 2.0 - 0.4, 0.8), mark(DECK));
    let (high, mid) = (c.rim - c.low, (c.rim + c.low) * 0.5);
    for s in [-1.0, 1.0] {
        block(m, vec3(0.0, s * (f.wide - THICK * 0.5), mid), vec3(c.x * 2.0, THICK, high), mark(SIDE));
        block(m, vec3(0.0, s * (f.wide - THICK - 0.1), (c.rim + c.floor) * 0.5), vec3(c.x * 2.0 - 0.6, 0.3, c.rim - c.floor), mark(INNER));
        bar(m, vec3(-c.x - 0.5, s * (f.wide + 0.2), c.rim), vec3(c.x + 0.5, s * (f.wide + 0.2), c.rim), Vec3::Z, [2.0, 1.2], mark(PAINT));
        bar(m, vec3(-c.x, s * (f.wide + 0.3), c.low + 0.2), vec3(c.x, s * (f.wide + 0.3), c.low + 0.2), Vec3::Z, [1.5, 0.45], mark(PAINT));
        for x in c.ribs() {
            // a rib is cut away at its foot
            let at = |out: f32, z: f32| vec3(x - 0.75, s * (f.wide + out), z);
            let outline =
                [at(-0.2, c.low + 0.3), at(0.3, c.low + 0.6), at(DEEP, c.low + 3.0), at(DEEP, c.rim - 0.5), at(-0.2, c.rim - 0.5)];
            plate(m, &outline, Vec3::X * 1.5, alike(RIB), alike(RIB));
        }
        // the ends: sheets with four folds between posts
        block(m, vec3(s * (c.x - 0.3), 0.0, mid + 0.6), vec3(THICK, f.wide * 2.0, high - 1.2), mark(END));
        block(m, vec3(s * (c.x - 0.7), 0.0, (c.rim + c.floor) * 0.5), vec3(0.3, f.wide * 2.0 - 1.4, c.rim - c.floor), mark(INNER));
        bar(m, vec3(s * (c.x + 0.2), -f.wide - 0.6, c.rim), vec3(s * (c.x + 0.2), f.wide + 0.6, c.rim), Vec3::Z, [1.8, 1.2], mark(PAINT));
        for k in 0..3 {
            let z = c.low + 4.0 + 3.1 * k as f32;
            let at = |x: f32, z: f32| vec3(s * (c.x + x), 1.6 - f.wide, z);
            let fold = [at(-0.2, z - 1.25), at(0.75, z - 0.5), at(0.95, z), at(0.75, z + 0.5), at(-0.2, z + 1.25)];
            plate(m, &fold, Vec3::Y * (f.wide * 2.0 - 3.2), mark(END), mark(END));
        }
        block(m, vec3(s * (f.end - 0.1), 0.0, c.low + 1.3), vec3(1.4, f.wide * 2.0, 2.8), mark(END));
        for t in [-1.0, 1.0] {
            block(m, vec3(t * (c.x - 0.2), s * (f.wide + 0.1), mid), vec3(1.6, 1.0, high), alike(PAINT));
            for z in [c.low + 7.0, c.low + 11.6] {
                grab(m, vec3(t * (c.x - 3.9), s * f.wide, z), Vec3::X, Vec3::Y * s, [4.4, 1.0], 0.2, alike(RAIL));
                grab(m, vec3(t * (c.x + 0.6), s * (f.wide - 3.6), z), Vec3::Y, Vec3::X * t, [4.4, 1.0], 0.2, alike(RAIL));
            }
        }
    }
    f.corners(m, c.low, PAINT);
    // the wheel of the hand brake with its gear box, a rod and a step
    let at = |x: f32, z: f32| vec3(c.x + x, 7.6, z);
    block(m, at(1.4, c.rim - 4.2), vec3(2.0, 3.0, 3.6), mark(GEAR));
    wheel(m, at(2.8, c.rim - 3.9), Vec3::X, 3.4, mark(RAIL));
    rods(m, &[at(1.4, c.rim - 6.0), at(1.4, c.low)], 0.28, mark(RAIL));
    mesh
}

fn load(c: &Gondola) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    for b in &c.crates {
        block(m, b.mid, b.size, mark(CRATE));
    }
    for &b in &c.barrels {
        barrel(m, b, [BARREL, HEAD]);
    }
    engine(m, c);
    mesh
}

/// One that stands on `foot`, its staves and its lid marked as these parts.
pub(crate) fn barrel(m: &mut Mesh, foot: Vec3, [staves, lid]: [u8; 2]) {
    let [r, high] = CASK;
    // the lid lies a little below the rim
    let rings = [
        (0.0, 0.0),
        (0.0, r * 0.82),
        (high * 0.3, r),
        (high * 0.7, r),
        (high, r * 0.82),
        (high, r * 0.74),
        (high - 0.5, r * 0.74),
        (high - 0.5, 0.0),
    ];
    turned(m, foot, Vec3::Z, &rings, 11, |k| if k < 5 { mark(staves) } else { mark(lid) });
}

/// An engine for a workshop on its two beams: a bed with a cylinder lying on it, and a flywheel.
fn engine(m: &mut Mesh, c: &Gondola) {
    let [x0, x1] = c.engine;
    let x = |t: f32| x0 + (x1 - x0) * t;
    let z = c.floor;
    for y in [-8.0, 8.0] {
        bar(m, vec3(x0, y, z + 1.0), vec3(x1, y, z + 1.0), Vec3::Z, [3.0, 2.0], mark(TIMBER));
    }
    block(m, vec3(x(0.5), -1.0, z + 5.4), vec3((x1 - x0) * 0.94, 11.0, 7.0), mark(BED));
    block(m, vec3(x(0.5), -1.0, z + 9.2), vec3(x1 - x0, 13.0, 0.9), mark(BED));
    // the cylinder in its jacket, with covers bolted on, and the valve chest over it
    let round = |m: &mut Mesh, from: Vec3, to: Vec3, r: f32, part: u8| {
        crate::bake::shapes::drum(m, from, to, r, 14, mark(part));
    };
    let mid = z + 14.4;
    round(m, vec3(x(0.04), -1.0, mid), vec3(x(0.46), -1.0, mid), 5.2, BED);
    for t in [0.0, 0.44] {
        round(m, vec3(x(t), -1.0, mid), vec3(x(t) + 1.4, -1.0, mid), 5.9, BRIGHT);
    }
    block(m, vec3(x(0.25), -1.0, mid + 6.0), vec3(7.0, 5.0, 3.4), mark(BED));
    rods(m, &[vec3(x(0.25), -1.0, mid + 7.0), vec3(x(0.25), -1.0, mid + 10.4)], 0.8, mark(BRIGHT));
    // the rod, two bearings, the shaft
    rods(m, &[vec3(x(0.46), -1.0, mid), vec3(x(0.76), -1.0, mid + 1.0)], 0.9, mark(BRIGHT));
    for y in [-5.4, 3.4] {
        block(m, vec3(x(0.78), y, mid - 1.6), vec3(4.4, 2.2, 6.6), mark(BED));
    }
    let shaft = vec3(x(0.78), 0.0, mid);
    round(m, shaft + Vec3::Y * -8.6, shaft + Vec3::Y * 10.6, 1.2, BRIGHT);
    round(m, shaft + Vec3::Y * -8.4, shaft + Vec3::Y * -6.8, 4.6, WHEEL);
    // the flywheel: a heavy rim on six spokes
    let hub = shaft + Vec3::Y * 9.0;
    const SIDES: usize = 18;
    let r = 9.6;
    let ring = |k: usize| -> Vec<Vec3> {
        let (sin, cos) = (TAU * k as f32 / SIDES as f32).sin_cos();
        [(r, -1.2), (r, 1.2), (r - 1.9, 1.2), (r - 1.9, -1.2)].map(|(r, y)| hub + vec3(sin * r, y, cos * r)).to_vec()
    };
    for k in 0..SIDES {
        let (a, b) = (ring(k), ring((k + 1) % SIDES));
        for i in 0..4 {
            let q = [a[i], a[(i + 1) % 4], b[(i + 1) % 4], b[i]];
            let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize();
            let from = m.normals.len();
            m.face(&q, n, |_| mark(WHEEL));
            if i % 2 == 0 {
                // round along the rim
                for (to, p) in m.normals[from..].iter_mut().zip(q) {
                    let out = ((p - hub) * vec3(1.0, 0.0, 1.0)).normalize();
                    *to = if i == 0 { out } else { -out }.to_array();
                }
            }
        }
    }
    for k in 0..6 {
        let (sin, cos) = (TAU * (k as f32 + 0.5) / 6.0).sin_cos();
        bar(m, hub, hub + vec3(sin, 0.0, cos) * (r - 1.6), Vec3::Y, [1.5, 1.1], mark(WHEEL));
    }
    round(m, hub - Vec3::Y * 1.5, hub + Vec3::Y * 1.5, 2.2, WHEEL);
}

pub fn build(length: f32) -> Built {
    let c = Gondola::new(length);
    let fine = |part: u8| match part {
        IRON | GEAR => 0.45,
        RAIL | TIMBER => 0.6,
        INNER | DECK => 0.65,
        BARREL | HEAD => 0.8,
        _ => 1.0,
    };
    baked(vec![shell(&c), load(&c)], &c.f, &fine, |p| paint(p, &c))
}

fn paint(p: &mut Canvas, c: &Gondola) {
    let own = Wear::default();
    match p.part() {
        SIDE | RIB | END => p.wear = Wear { grime: 0.6, dust: 0.35, soot: 0.0, rain: 0.4, edges: 0.5, rust: 0.4, ..own },
        INNER => p.wear = Wear { grime: 0.6, dust: 0.0, soot: 0.0, rain: 0.3, edges: 0.3, rust: 0.6, ..own },
        CRATE | BARREL | HEAD => p.wear = Wear { grime: 0.5, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.5, rust: 0.1, ..own },
        BED | WHEEL | BRIGHT => p.wear = Wear { grime: 0.35, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.5, rust: 0.0, ..own },
        _ => {}
    }
    p.all(&[SIDE, RIB, END], |d, s| d.paint(s));
    p.all(&[DECK], |d, s| deck(d, s, 14.0));
    p.all(&[INNER], |d, s| {
        // knocked bare by what was thrown in
        d.paint(s);
        let [a, b] = s.flat;
        d.mix([92, 84, 78], 0.8 * ramp(NOISE.rough(a * 0.35, b * 0.5 + 4.0), 0.4, 0.62));
        d.mix(RUST, 0.6 * ramp(NOISE.rough(a * 0.5 + 9.0, b * 0.4), 0.5, 0.75));
    });
    p.all(&[CRATE], |d, s| planked(d, s, &c.crates));
    p.all(&[BARREL, HEAD], |d, s| cask(d, s, &c.barrels));
    p.all(&[BED], |d, s| d.painted(s, [38, 92, 66]));
    p.all(&[WHEEL], |d, s| d.painted(s, [168, 40, 32]));
    p.all(&[BRIGHT], |d, s| {
        d.stainless(s);
        d.light(1.1);
    });
    side(p, c);
    letters(p, CRATE, &c.crates);
}

fn side(p: &mut Canvas, c: &Gondola) {
    let f = &c.f;
    let w = p.lay(&[SIDE]);
    for x in c.ribs() {
        for by in [-1.4, 1.4] {
            p.rivets(&w, [x + by, c.low + 1.6], [x + by, c.rim - 1.4], 1.7, 0.2);
        }
    }
    p.rivets(&w, [-c.x + 1.4, c.low + 1.1], [c.x - 1.4, c.low + 1.1], 1.5, 0.2);
    p.rivets(&w, [-c.x + 1.4, c.rim - 1.1], [c.x - 1.4, c.rim - 1.1], 1.5, 0.2);
    let e = p.lay(&[END]);
    p.rivets(&e, [-f.wide + 0.8, c.low + 2.0], [-f.wide + 0.8, c.rim - 1.0], 1.7, 0.2);
    p.rivets(&e, [f.wide - 0.8, c.low + 2.0], [f.wide - 0.8, c.rim - 1.0], 1.7, 0.2);
    if !p.outside() {
        return;
    }
    // each word between two ribs
    let ribs = c.ribs();
    let bay = |k: usize| ribs[k] + 1.5;
    p.write(&w, [bay(0), c.rim - 4.4], 1.9, 0.62, "5174", LETTERS);
    for (k, text) in ["CAPY 100000", "LD LMT 129100", "LT WT 39900"].iter().enumerate() {
        p.write(&w, [bay(0), c.low + 6.2 - k as f32 * 1.5], 0.75, 0.6, text, LETTERS);
    }
    for (k, text) in ["IL 41 6", "IW 9 6", "CU FT 1244"].iter().enumerate() {
        p.write(&w, [bay(ribs.len() - 2), c.low + 6.2 - k as f32 * 1.5], 0.75, 0.6, text, LETTERS);
    }
}

/// Where a point lies on the face of a crate: from its middle to the right and up, and half its size.
fn on_face(b: &Crate, s: &Spot) -> [f32; 4] {
    let (p, h) = (s.at - b.mid, b.size * 0.5);
    if s.n.z.abs() > 0.7 {
        [p.x, p.y, h.x, h.y]
    } else if s.n.y.abs() > 0.7 {
        [-p.x * s.n.y.signum(), p.z, h.x, h.z]
    } else {
        [p.y * s.n.x.signum(), p.z, h.y, h.z]
    }
}

fn of_point(crates: &[Crate], at: Vec3) -> &Crate {
    let off = |b: &Crate| {
        let d = (at - b.mid).abs() - b.size * 0.5;
        d.x.max(d.y).max(d.z).abs()
    };
    crates.iter().min_by(|a, b| off(a).total_cmp(&off(b))).expect("there are crates")
}

pub(crate) fn planked(d: &mut Dab, s: &Spot, crates: &[Crate]) {
    let b = of_point(crates, s.at);
    let [u, v, w, h] = on_face(b, s);
    let pine = [[196, 162, 110], [180, 146, 98], [204, 176, 128]][(b.tint * 2.99) as usize];
    fresh(d, s, pine, 2.6);
    d.light(0.9 + 0.2 * b.tint);
    // a frame of boards nailed on, with a slanting one or two cleats
    const BOARD: f32 = 1.9;
    let edge = [w - u.abs(), h - v.abs()];
    let long = (u * h * 2.0 - v * w * 2.0).abs() / (w * 2.0).hypot(h * 2.0);
    let slant = b.style == 1 && s.n.z.abs() < 0.7 && long < BOARD * 0.5;
    let cleat = b.style == 2 && (u.abs() - w * 0.62).abs() < BOARD * 0.5;
    let frame = b.style != 2 && edge[0].min(edge[1]) < BOARD;
    let depth = if frame {
        (BOARD - edge[0].min(edge[1])).min(edge[0].min(edge[1]) + 1.0)
    } else if slant {
        BOARD * 0.5 - long
    } else if cleat {
        BOARD * 0.5 - (u.abs() - w * 0.62).abs()
    } else {
        0.0
    };
    if depth > 0.0 {
        let high = d.high;
        fresh(d, s, pine, 60.0);
        let upright = edge[0] < BOARD && frame || cleat;
        let grain = NOISE.at(if upright { u } else { v } * 7.0 + b.mid.x, if upright { v } else { u } * 0.3);
        d.light(1.06 + 0.2 * (grain - 0.5));
        d.high = high.min(0.0) + 0.55 * ramp(depth, 0.0, 0.14);
        // where two boards of the frame meet
        let meet = if frame { (edge[0] - BOARD).abs() + if edge[1] < BOARD { 0.0 } else { 9.0 } } else { 9.0 };
        d.light(1.0 - 0.4 * ramp(meet, 0.14, 0.04));
        // nails
        let nail = if frame { (edge[0] - BOARD * 0.5).hypot(edge[1] - BOARD * 0.5) } else { 9.0 };
        d.mix([66, 56, 50], ramp(nail, 0.3, 0.2));
    }
}

const STENCIL: Rgb = [44, 38, 34];

/// What is written on the crates, which are all of the same part.
pub(crate) fn letters(p: &mut Canvas, part: u8, crates: &[Crate]) {
    if p.part() != part {
        return;
    }
    for b in crates {
        let l = p.lay_by(&[part], |s| {
            let own = std::ptr::eq(of_point(crates, s.at), b) && s.n.z.abs() < 0.7;
            let [u, v, ..] = on_face(b, s);
            if own { [u, v] } else { [u + 5000.0, v + 5000.0] }
        });
        let h = b.size.z;
        let size = (h * 0.2).min(2.6);
        for (k, text) in b.text.iter().enumerate().filter(|t| !t.1.is_empty()) {
            let size = if k == 0 { size } else { size * 0.5 };
            let wide = b.size.x.min(b.size.y) - 5.0;
            let narrow = (wide / (text.len() as f32 * size * 0.95)).min(0.95);
            let long = text.len() as f32 * size * 0.95 * narrow;
            p.write(&l, [-long * 0.5, if k == 0 { 0.2 } else { -size * 2.4 }], size, narrow, text, STENCIL);
        }
    }
}

/// Staves of oak in iron hoops.
pub(crate) fn cask(d: &mut Dab, s: &Spot, barrels: &[Vec3]) {
    let off = |b: &Vec3| (s.at.x - b.x).hypot(s.at.y - b.y);
    let b = barrels.iter().min_by(|a, b| off(a).total_cmp(&off(b))).expect("there are barrels");
    let (x, y) = (s.at.x - b.x, s.at.y - b.y);
    let oak = if chance(b.x, b.y) > 0.6 { [150, 104, 62] } else { [172, 124, 76] };
    if s.n.z.abs() > 0.8 {
        fresh(d, s, oak, 1.7);
        d.light(0.95);
        return;
    }
    let k = y.atan2(x) / TAU * 18.0;
    let own = chance(k.floor() + b.x, 3.0);
    d.painted(s, oak);
    d.shine = 34.0;
    d.mirror = 5.0;
    let z = (s.at.z - b.z) / CASK[1];
    d.light((0.8 + 0.36 * own) * (0.9 + 0.2 * NOISE.at(k * 9.0, s.at.z * 0.5)));
    let gap = (k.fract().abs() - 0.5).abs() * 2.0;
    d.light(1.0 - 0.45 * ramp(gap, 0.84, 0.97));
    d.high -= 0.12 * ramp(gap, 0.84, 0.97);
    let hoop = [0.05, 0.2, 0.34, 0.66, 0.8, 0.95].iter().map(|h| (z - h).abs() * CASK[1]).fold(9.0, f32::min);
    if hoop < 0.42 {
        d.painted(s, [70, 66, 64]);
        d.rust(s, 0.8);
        d.high += 0.22 * ramp(hoop, 0.42, 0.3);
    }
}
