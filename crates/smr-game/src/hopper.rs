//! The American hopper of riveted steel for coal or ore, open above, with two or three chutes below:
//! 1905 to 1960. X runs along the car, Z up from the rails; 13 units are a
//! metre. A longer car gets more ribs and a third chute.
use crate::bake::shapes::{bar, block, bogies, drum, grab, ladder, loft, plate, rods, wheel};
use crate::bake::stuff::{DUST, GRIME, NOISE, RUST, SOOT, chance, ramp};
use crate::bake::{Built, Canvas, Lay, Plan, Share, Wear, alike, around, bake, cover, mark, round};
use crate::goods_parts::grating;
use crate::goods_parts::{self as parts, LETTERS, ROD, chalk, dent, pin, sheet, stirrup};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

const SIDE: u8 = 1;
/// Slopes and ridges the load slides on, seen from below as well.
const SLOPE: u8 = 2;
/// The front end with the hand brake, and the other.
const ENDS: [u8; 2] = [3, 4];
const RIM: u8 = 5;
/// Ribs, posts and sills.
const TRIM: u8 = 6;
const CHUTE: u8 = 7;
const DECK: u8 = 8;
const LOAD: u8 = 9;
const LADDER: u8 = 10;
const BRACE: u8 = 11;

const FLOOR: f32 = 12.0;
const BAY: f32 = 16.4;

#[derive(Clone, Copy)]
struct Hopper {
    half: f32,
    /// Half the length of its sill and of its bin, half its width.
    end: f32,
    x: f32,
    y: f32,
    rim: f32,
    /// Where the slopes begin at the ends, and the lowest edge of the sides.
    shoulder: f32,
    low: f32,
    bays: usize,
}

impl Hopper {
    fn new(length: f32, height: f32) -> Self {
        let half = length * 0.5;
        // a third bay where it fits between the bogies
        let bays = if length < 112.0 { 2 } else { 3 };
        Self { half, end: half - 4.4, x: half - 5.6, y: 17.4, rim: height, shoulder: height - 12.5, low: 14.2, bays }
    }

    /// The end of the slopes at the outermost chute.
    fn foot(&self) -> f32 {
        self.bays as f32 * BAY * 0.5
    }

    fn chutes(&self) -> impl Iterator<Item = f32> + use<> {
        let n = self.bays;
        (0..n).map(move |k| (k as f32 - (n as f32 - 1.0) * 0.5) * BAY)
    }

    /// How low the side reaches at `x`.
    fn edge(&self, x: f32) -> f32 {
        let t = ((x.abs() - self.foot()) / (self.x - self.foot())).clamp(0.0, 1.0);
        self.low + (self.shoulder - self.low) * t
    }

    fn ribs(&self) -> Vec<f32> {
        let n = (self.x * 2.0 / 11.6).round() as i32;
        (1..n).map(|k| self.x * (k as f32 / n as f32 * 2.0 - 1.0)).collect()
    }

    /// The floor inside from end to end: slopes, and a ridge between two chutes.
    fn floor(&self) -> Vec<(f32, f32)> {
        let (x, foot) = (self.x - 0.9, self.foot() - 1.2);
        let mut f = vec![(-x, self.rim - 0.4), (-x, self.shoulder + 3.4)];
        for (k, c) in self.chutes().enumerate() {
            f.push((if k == 0 { -foot } else { c - 3.0 }, self.low + 2.2));
            f.push((if k + 1 == self.bays { foot } else { c + 3.0 }, self.low + 2.2));
            if k + 1 < self.bays {
                f.push((c + BAY * 0.5, 21.0));
            }
        }
        f.extend([(x, self.shoulder + 3.4), (x, self.rim - 0.4)]);
        f
    }
}

fn body(c: &Hopper) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let inner = c.y - 0.8;
    parts::frame(m, c.half, c.end, c.y, FLOOR);
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(x, s * (c.y + y), z);
        // the side sheets
        let foot = c.foot();
        let outline = [(-c.x, c.rim), (c.x, c.rim), (c.x, c.shoulder), (foot, c.low), (-foot, c.low), (-c.x, c.shoulder)];
        plate(m, &outline.map(|(x, z)| vec3(x, s * inner, z)), Vec3::Y * s * 0.8, mark(SIDE), mark(TRIM));
        // the rim: an angle with a bead along its outer edge; the sill and the edge of the slope
        bar(m, at(-c.x - 0.5, -0.1, c.rim), at(c.x + 0.5, -0.1, c.rim), Vec3::Z, [2.4, 1.5], mark(RIM));
        bar(m, at(-c.end, -0.1, 12.6), at(c.end, -0.1, 12.6), Vec3::Z, [0.8, 3.2], mark(TRIM));
        for z in [11.2, 14.1] {
            bar(m, at(-c.end, 0.3, z), at(c.end, 0.3, z), Vec3::Z, [1.4, 0.4], mark(TRIM));
        }
        for t in [-1.0, 1.0] {
            bar(m, at(t * foot, 0.25, c.low + 0.6), at(t * c.x, 0.25, c.shoulder + 0.6), Vec3::Z, [0.7, 1.3], mark(TRIM));
            // post at the corner, steps
            block(m, at(t * (c.x - 0.2), -0.2, (c.rim + 12.0) * 0.5), vec3(1.5, 1.7, c.rim - 12.4), mark(TRIM));
            stirrup(m, t * (c.end - 2.0), s * (c.y - 0.1), 11.2);
        }
        for x in c.ribs() {
            // a rib of hat section, its foot cut to the slope
            let low = c.edge(x) - 0.4;
            block(m, at(x, 0.65, (low + c.rim) * 0.5), vec3(1.3, 1.5, c.rim - low - 0.6), mark(TRIM));
        }
    }
    bin(m, c, inner + 0.2);
    for x in c.chutes() {
        chute(m, c, x);
    }
    for s in [-1.0, 1.0] {
        end(m, c, s);
    }
    // braces across the bin, from the ridges to the rim
    for x in c.chutes().skip(1).map(|x| x - BAY * 0.5) {
        for s in [-1.0, 1.0] {
            bar(m, vec3(x, s * 0.8, 20.8), vec3(x, s * (inner + 0.1), c.rim - 2.0), Vec3::X, [1.5, 0.5], mark(BRACE));
        }
        bar(m, vec3(x, -inner - 0.1, c.rim - 1.8), vec3(x, inner + 0.1, c.rim - 1.8), Vec3::Z, [1.2, 0.8], mark(BRACE));
    }
    // the brake on its end: cylinder on the deck, gear case and wheel, a place to stand
    drum(m, vec3(c.end - 4.0, -6.0, 15.8), vec3(c.end - 4.0, 3.0, 15.8), 2.0, 10, mark(parts::GEAR));
    block(m, vec3(c.x + 1.3, 6.0, c.rim - 6.2), vec3(1.8, 2.8, 4.0), mark(parts::IRON));
    wheel(m, vec3(c.x + 2.6, 6.0, c.rim - 5.8), Vec3::X, 3.1, mark(ROD));
    rods(m, &[vec3(c.x + 1.5, 6.0, c.rim - 8.0), vec3(c.x + 1.5, 6.0, 12.0)], 0.26, alike(ROD));
    block(m, vec3(c.x + 1.9, 6.0, c.shoulder - 3.4), vec3(3.4, 7.6, 0.5), mark(DECK));
    mesh
}

/// End walls, slopes and ridges, each a plate across the car.
fn bin(m: &mut Mesh, c: &Hopper, y: f32) {
    let floor = c.floor();
    let last = floor.len() - 1;
    let mut under: Vec<(f32, f32)> = floor.iter().map(|&(x, z)| (x, z - 0.9)).collect();
    (under[0], under[last]) = ((-c.x, c.rim - 0.4), (c.x, c.rim - 0.4));
    (under[1], under[last - 1]) = ((-c.x, c.shoulder + 1.2), (c.x, c.shoulder + 1.2));
    (under[2].0, under[last - 2].0) = (-c.foot(), c.foot());
    for i in 0..last {
        let part = if i == 0 {
            mark(ENDS[1])
        } else if i + 1 == last {
            mark(ENDS[0])
        } else {
            mark(SLOPE)
        };
        let outline = [under[i], under[i + 1], floor[i + 1], floor[i]].map(|(x, z)| vec3(x, -y, z));
        plate(m, &outline, Vec3::Y * y * 2.0, part, part);
    }
    // a hood over the middle beam
    let to = c.foot() + 9.0;
    let hood = [(-2.7, 15.0), (-2.7, 18.6), (0.0, 21.0), (2.7, 18.6), (2.7, 15.0)];
    loft(m, [-to, to], [&hood, &hood], |_| false, |_| mark(SLOPE), mark(SLOPE));
}

/// A chute, its two doors with their frames and the shaft that opens them.
fn chute(m: &mut Mesh, c: &Hopper, x: f32) {
    let outline = |y: f32, z: f32, wide: f32| [vec3(x - wide, -y, z), vec3(x + wide, -y, z), vec3(x + wide, y, z), vec3(x - wide, y, z)];
    let (up, down) = (outline(15.6, c.low + 1.8, 7.8), outline(14.8, 5.9, 2.9));
    m.face(&up, Vec3::Z, |_| mark(CHUTE));
    m.face(&down, -Vec3::Z, |_| mark(CHUTE));
    for i in 0..4 {
        let j = (i + 1) % 4;
        let n = (up[j] - up[i]).cross(down[i] - up[i]).normalize();
        let n = if n.dot(up[i] + up[j] - vec3(x * 2.0, 0.0, 20.0)) < 0.0 { -n } else { n };
        m.face(&[up[i], up[j], down[j], down[i]], n, |_| mark(CHUTE));
    }
    let iron = alike(parts::IRON);
    for s in [-1.0, 1.0] {
        bar(m, vec3(x - 3.6, s * 15.0, 5.6), vec3(x + 3.6, s * 15.0, 5.6), Vec3::Z, [1.2, 1.0], iron);
        bar(m, vec3(x + s * 3.8, -15.0, 5.6), vec3(x + s * 3.8, 15.0, 5.6), Vec3::Z, [0.9, 1.0], iron);
        rods(m, &[vec3(x + 4.4, s * 14.6, 7.2), vec3(x + 6.4, s * 15.4, 11.6)], 0.36, alike(ROD));
        // an angle down each edge of the chute's side
        for t in [-1.0, 1.0] {
            let at = |wide: f32, y: f32, z: f32| vec3(x + t * wide, s * y, z);
            bar(m, at(7.2, 15.75, c.low + 0.6), at(3.0, 15.0, 6.2), Vec3::Y, [0.9, 0.4], mark(CHUTE));
        }
    }
    rods(m, &[vec3(x + 4.4, -15.6, 7.2), vec3(x + 4.4, 15.6, 7.2)], 0.34, alike(ROD));
}

/// Rim, posts, deck, struts below the slope, sill, ladders and grab irons.
fn end(m: &mut Mesh, c: &Hopper, s: f32) {
    let at = |x: f32, y: f32, z: f32| vec3(s * x, y, z);
    bar(m, at(c.x, -c.y - 0.6, c.rim), at(c.x, c.y + 0.6, c.rim), Vec3::Z, [2.0, 1.5], mark(RIM));
    block(m, at(c.end - 0.4, 0.0, 12.4), vec3(1.2, c.y * 2.0, 3.0), mark(TRIM));
    block(m, at(c.end - 5.6, 0.0, 13.4), vec3(9.6, 20.0, 0.5), mark(DECK));
    for y in [-6.6, 6.6] {
        bar(m, at(c.x - 1.0, y, 13.4), at(c.x - 0.4, y, c.shoulder + 0.8), Vec3::Y, [1.0, 1.2], mark(TRIM));
        bar(m, at(c.x + 0.3, y, c.shoulder), at(c.x + 0.3, y, c.rim - 0.6), Vec3::Y, [1.2, 0.8], mark(TRIM));
        // and one that leans against the slope
        bar(m, at(c.x - 1.4, y, 13.4), at(c.x - 11.0, y, c.edge(c.x - 11.0) + 0.6), Vec3::Y, [0.9, 1.0], mark(TRIM));
    }
    let high = c.shoulder - 9.6;
    let iron = alike(LADDER);
    ladder(m, vec3(-s * (c.x - 3.0), s * (c.y + 0.1), 14.4), Vec3::Y * s, [4.4, high], 4, iron);
    grab(m, vec3(-s * (c.x - 3.0), s * (c.y + 0.1), c.rim - 4.2), Vec3::X, Vec3::Y * s, [4.4, 1.0], 0.2, iron);
    ladder(m, vec3(s * (c.x + 0.1), -s * (c.y - 3.4), 14.4), Vec3::X * s, [4.4, high], 4, iron);
    grab(m, vec3(s * (c.x + 0.1), -s * (c.y - 3.4), c.rim - 4.2), Vec3::Y, Vec3::X * s, [4.4, 1.0], 0.2, iron);
    for z in [17.4, 22.4] {
        rods(m, &[vec3(s * c.x, s * (c.y + 0.5), z), vec3(s * (c.x - 6.0), s * (c.y + 0.5), z)], 0.2, iron);
    }
}

/// How high the load lies: a mound under each chute that filled it, and lumps.
fn mound(c: &Hopper, x: f32, y: f32) -> f32 {
    let (tx, ty) = (x / (c.x - 0.8), y / (c.y - 0.8));
    let n = c.bays as f32;
    let wave = 0.5 + 0.5 * (tx * n * PI + if c.bays.is_multiple_of(2) { PI } else { 0.0 }).cos();
    let across = (1.0 - ty.abs().powf(1.7)).max(0.0);
    let along = (1.0 - tx.abs().powi(5)).max(0.0);
    let lumps = (NOISE.at(x * 0.16 + 3.0, y * 0.16 + 9.0) - 0.5) * 3.0 + (NOISE.at(x * 0.5, y * 0.5) - 0.5) * 1.1;
    c.rim - 2.6 + (5.6 + 2.2 * wave) * across * along + lumps * (across * along).sqrt()
}

/// The top of the load. It sinks into the car as this is emptied, so there is nothing below it.
fn heap(c: &Hopper) -> Mesh {
    let mut m = Mesh::default();
    let (x, y) = (c.x - 0.85, c.y - 0.7);
    let (nx, ny) = ((x * 2.0 / 5.2).round() as usize, 8);
    let at = |i: usize, k: usize| {
        let (px, py) = (x * (i as f32 / nx as f32 * 2.0 - 1.0), y * (k as f32 / ny as f32 * 2.0 - 1.0));
        vec3(px, py, mound(c, px, py))
    };
    let lean = |p: Vec3| {
        let d = 1.2;
        let slope = |dx: f32, dy: f32| (mound(c, p.x + dx, p.y + dy) - mound(c, p.x - dx, p.y - dy)) / (2.0 * d);
        vec3(-slope(d, 0.0), -slope(0.0, d), 1.0).normalize()
    };
    for i in 0..nx {
        for k in 0..ny {
            let (a, b, d, e) = (at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1));
            for t in if (i + k) % 2 == 0 { [[a, b, d], [a, d, e]] } else { [[a, b, e], [b, d, e]] } {
                m.face(&t, (t[1] - t[0]).cross(t[2] - t[0]).normalize(), |_| round(LOAD));
                let from = m.normals.len() - 3;
                for (to, p) in m.normals[from..].iter_mut().zip(t) {
                    *to = lean(p).to_array();
                }
            }
        }
    }
    m
}

/// A car of this length between the couplings, `height` up to its rim, for `ore` or for coal.
pub fn build(length: f32, height: f32, ore: bool) -> Built {
    let c = Hopper::new(length, height);
    let (mut body, mut heap) = (body(&c), heap(&c));
    let pin = pin(c.half);
    let fine = |part: u8| match part {
        DECK | CHUTE => 0.7,
        LADDER => 0.7,
        SLOPE => 0.8,
        part => parts::fine(part),
    };
    let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 11.0, fine: &fine, also: &[&bogies([pin, -pin])], loose: 1 };
    let baked = bake(&mut [&mut body, &mut heap], &plan, |p| paint(p, &c, ore));
    // (the second mesh is for doors)
    Built { meshes: vec![body, Mesh::default(), heap], baked, more: Vec::new() }
}

const MIRROR: f32 = 38.0;

fn paint(p: &mut Canvas, c: &Hopper, ore: bool) {
    p.wear = match p.part() {
        SIDE | 3 | 4 => Wear { grime: 0.6, dust: 0.45, reach: 25.0, soot: 0.0, rain: 0.25, edges: 0.4, rust: 0.55, ..Wear::default() },
        RIM => Wear { grime: 0.4, dust: 0.0, soot: 0.0, rain: 0.0, edges: 1.0, rust: 0.6, ..Wear::default() },
        SLOPE | BRACE => Wear { grime: 0.8, dust: 0.1, soot: 0.0, rain: 0.0, edges: 0.4, rust: 0.4, ..Wear::default() },
        LOAD => Wear { grime: 0.0, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, shade: 0.8, ..Wear::default() },
        _ => Wear { grime: 0.55, dust: 0.4, reach: 23.0, soot: 0.0, rain: 0.1, edges: 0.6, rust: 0.5, ..Wear::default() },
    };
    parts::paint_frame(p);
    let load: Rgb = if ore { [120, 66, 46] } else { SOOT };
    p.all(&[TRIM, CHUTE, LADDER, SLOPE, ENDS[0], ENDS[1]], |d, s| sheet(d, s, 0.6, MIRROR));
    p.all(&[RIM, BRACE], |d, s| {
        sheet(d, s, 0.6, MIRROR);
        // grabs and chutes scrape its top
        let [a, b] = s.flat;
        let bare = ramp(NOISE.at(a * 0.6, b * 2.0) * 0.5 + NOISE.at(a * 2.9, b * 5.0) * 0.5 + 0.06 * s.n.z.max(0.0), 0.66, 0.74);
        d.mix([88, 74, 64], 0.7 * bare);
    });
    p.all(&[DECK], grating);
    sides(p, c, ore, load);
    ends(p, c, ore, load);
    inside(p, c, load);
    let chute = p.lay(&[CHUTE]);
    p.runs(&chute, [[-40.0, 40.0], [5.0, c.low + 1.8]], load, 0.5, 13.0);
    p.runs(&chute, [[-40.0, 40.0], [5.0, c.low + 1.8]], RUST, 0.35, 23.0);
    let trim = p.lay(&[TRIM]);
    if p.outside() {
        p.rivets(&trim, [0.8 - c.end, 12.7], [c.end - 0.8, 12.7], 2.0, 0.2);
    }
    if p.part() == LOAD {
        lumps(p, ore);
    }
}

fn sides(p: &mut Canvas, c: &Hopper, ore: bool, load: Rgb) {
    if p.part() != SIDE || !p.outside() {
        return;
    }
    let l = p.lay(&[SIDE]);
    let ribs = c.ribs();
    let bays: Vec<f32> = [-c.x].iter().chain(&ribs).zip(ribs.iter().chain(&[c.x])).map(|(a, b)| (a + b) * 0.5).collect();
    p.all(&[SIDE], |d, s| {
        let k = ribs.iter().filter(|&&x| x < s.flat[0]).count();
        sheet(d, s, NOISE.pick(k * 5 + 1, 6), MIRROR);
    });
    for (i, &x) in bays.iter().enumerate() {
        // pushed out by the load between the ribs, knocked in from outside
        let r = |n: usize| NOISE.pick(i * 3 + n, 21 + n);
        dent(p, &l, [x, 29.0], [5.2, 15.0], 0.6);
        if r(1) > 0.45 {
            let at = [x + 4.0 * (r(2) - 0.5), 22.0 + 13.0 * r(3)];
            dent(p, &l, at, [2.6 + 1.6 * r(6), 1.8 + 1.6 * r(9)], -0.2 - 0.14 * r(12));
        }
    }
    for &x in &ribs {
        let low = c.edge(x) + 1.4;
        for by in [-1.35, 1.35] {
            p.rivets(&l, [x + by, low], [x + by, c.rim - 1.8], 1.5, 0.22);
        }
        p.joint(&l, [x - 2.0, low - 1.0], [x - 2.0, c.rim], 0.1);
    }
    for s in [-1.0, 1.0] {
        p.rivets(&l, [s * (c.foot() + 1.0), c.low + 2.2], [s * (c.x - 1.6), c.shoulder + 1.8], 1.4, 0.22);
        p.rivets(&l, [s * (c.x - 1.5), c.shoulder + 2.2], [s * (c.x - 1.5), c.rim - 2.0], 1.5, 0.22);
        // the slopes of the middle ridge are riveted on behind
        if c.bays == 2 {
            p.rivets(&l, [s * 0.8, 20.6], [s * 6.6, 16.4], 1.5, 0.2);
        }
    }
    p.rivets(&l, [-c.foot(), c.low + 1.9], [c.foot(), c.low + 1.9], 1.5, 0.22);
    p.rivets(&l, [1.0 - c.x, c.rim - 1.5], [c.x - 1.0, c.rim - 1.5], 1.7, 0.2);
    // what the load left below the rim, rain took down and wet rusted from the lower edge
    p.runs(&l, [[-c.x, c.x], [c.rim - 20.0, c.rim - 0.6]], load, 0.55, 5.0);
    p.runs(&l, [[-c.x, c.x], [c.rim - 24.0, c.rim - 2.0]], [150, 146, 136], 0.16, 35.0);
    p.over(&l, [[-c.x, c.x], [c.low, c.shoulder + 6.0]], |d, _, a, b| {
        let up = b - c.edge(a);
        let grain = NOISE.at(a * 1.1, b * 0.7) * 0.4 + NOISE.at(a * 5.3, b * 3.1) * 0.6;
        let eaten = ramp(grain + 0.4 * ramp(up, 4.6, 0.6), 0.74, 0.84);
        d.mix(RUST, 0.7 * eaten);
        d.dull(eaten);
    });
    // one big letter for each sheet, below it the number and the data to both sides of a rib
    let name = if ore { "ORE" } else { "COAL" };
    let first = (bays.len() - 4) / 2;
    for (k, ch) in name.chars().enumerate() {
        p.write(&l, [bays[first + k] - 2.0, c.rim - 8.8], 5.4, 1.06, &ch.to_string(), LETTERS);
    }
    let (left, right) = (bays[first + 1] - 4.0, bays[first + 2] - 4.0);
    let number = if ore { ["30", "745"] } else { ["204", "63"] };
    let z = c.rim - 16.0;
    let wide = |n: usize, high: f32| (n as f32 * 5.7 - 1.7) * high / 6.0;
    for (from, text) in [(left, number[0]), (right, number[1])] {
        p.write(&l, [from, z], 4.2, (8.0 / wide(3, 4.2)).min(1.0), text, LETTERS);
        for line in [z - 1.5, z + 5.3] {
            let line = [[from - 0.2, from + 8.2], [line, line + 0.32]];
            p.over(&l, line, |d, _, a, b| d.mix(LETTERS, 0.85 * cover(line, a, b, 0.1)));
        }
    }
    let data = [["CAPY", "110000"], ["LD LMT", "129100"], ["LT WT", "39900"]];
    for (k, row) in data.iter().enumerate() {
        for (from, text) in [left, right].into_iter().zip(row) {
            p.write(&l, [from, z - 4.0 - k as f32 * 2.2], 1.4, 0.92, text, LETTERS);
        }
    }
    p.write(&l, [bays[first + 3] - 3.8, c.low + 6.4], 1.2, 0.9, "NEW 4-99", LETTERS);
    p.write(&l, [bays[bays.len() - 2] - 3.6, c.rim - 12.0], 1.2, 0.86, "CU FT 1880", LETTERS);
    // rust comes through the white
    p.runs(&l, [[left - 1.0, bays[first + 3] + 4.0], [z - 9.0, c.rim - 3.0]], RUST, 0.36, 71.0);
    chalk(p, &l, [bays[first + 3] - 2.0, 24.6], 3.2, 1);
    chalk(p, &l, [bays[first] - 2.6, 25.0], 3.0, 4);
    chalk(p, &l, [bays[first + 4] - 2.0, 22.4], 2.8, 5);
}

fn ends(p: &mut Canvas, c: &Hopper, ore: bool, load: Rgb) {
    let front = if p.part() == ENDS[0] { 1.0 } else { -1.0 };
    let e = p.lay_by(&ENDS, |s| [s.at.y * s.at.x.signum(), s.at.z]);
    // the face that looks into the bin is of bare steel
    let out = p.looks()[0] * front > 0.0;
    if !out {
        return;
    }
    for z in [c.shoulder + 2.0, c.rim - 1.6] {
        p.rivets(&e, [-15.8, z], [15.8, z], 1.5, 0.22);
    }
    for y in [-16.0, -7.8, -5.4, 5.4, 7.8, 16.0] {
        p.rivets(&e, [y, c.shoulder + 2.4], [y, c.rim - 2.0], 1.5, 0.22);
    }
    p.runs(&e, [[-c.y, c.y], [c.shoulder, c.rim - 0.4]], load, 0.6, 15.0);
    p.runs(&e, [[-c.y, c.y], [c.shoulder, c.shoulder + 7.0]], RUST, 0.4, 45.0);
    p.write(&e, [-4.4, c.rim - 6.4], 3.0, 0.66, if ore { "30745" } else { "20463" }, LETTERS);
}

/// Steel that the load keeps bare: brown and grey, scratched the way it slides, dark dust where it lies.
fn inside(p: &mut Canvas, c: &Hopper, load: Rgb) {
    let front = if p.part() == ENDS[0] { 1.0 } else { -1.0 };
    let looks = p.looks();
    let bare = match p.part() {
        SIDE => !p.outside(),
        SLOPE => looks[2] > 0.05,
        3 | 4 => looks[0] * front < 0.0,
        _ => false,
    };
    if !bare {
        return;
    }
    p.all(&[SIDE, SLOPE, ENDS[0], ENDS[1]], |d, s| {
        let high = d.high;
        d.painted(s, [106, 100, 95]);
        d.high = high;
        (d.shine, d.mirror) = (44.0, 14.0);
        // along the slope, or down the wall
        let slope = s.n.z > 0.3;
        let (down, across) = if slope { (s.at.x, s.at.y) } else { (s.at.z, s.at.x + s.at.y) };
        let scratch = NOISE.at(across * 2.4, down * 0.1) * 0.55 + NOISE.at(across * 6.7, down * 0.23 + 9.0) * 0.45;
        d.light(0.8 + 0.4 * scratch);
        d.mix([150, 146, 140], 0.36 * ramp(scratch, 0.66, 0.8));
        let grain = NOISE.at(across * 0.5, down * 0.3) * 0.5 + NOISE.at(across * 3.7, down * 1.9) * 0.5;
        let up = ramp(s.at.z, c.low + 6.0, c.rim);
        let eaten = ramp(grain + 0.16 * up, 0.66, 0.8);
        d.mix([98, 72, 56], 0.55 * eaten);
        d.dull(0.6 * eaten);
        // dust of the load all over, thick in the corners and at the foot of the slopes
        d.mix(load, 0.24 * NOISE.at(across * 0.9, down * 0.5));
        let lies =
            (1.0 - s.near) * 1.3 + 0.75 * ramp(s.at.z, c.low + 9.0, c.low + 1.0) + 0.5 * (NOISE.rough(s.at.x * 0.4, s.at.y * 0.4) - 0.5);
        d.mix(load, (0.85 * ramp(lies, 0.12, 0.9)).min(0.82));
        d.mix(GRIME, 0.25 * ramp(s.near, 0.7, 0.3));
    });
    let l = p.lay_by(&[SLOPE], |s| [s.at.x, s.at.y]);
    for s in [-1.0, 1.0] {
        let (a, b) = (c.foot(), c.x);
        for t in [0.08, 0.5, 0.94] {
            let x = s * (a + (b - a) * t);
            p.rivets(&l, [x, -15.6], [x, 15.6], 1.6, 0.22);
            if t == 0.5 {
                p.joint(&l, [x + 0.8, -16.6], [x + 0.8, 16.6], 0.14);
            }
        }
        // wet coal left its rim here
        p.over(&l, around(s * (a + (b - a) * 0.34), 5.0 * s, 13.0, 9.0), |d, _, x, y| {
            let off = ((x - s * (a + (b - a) * 0.34)) / 5.4).hypot((y - 5.0 * s) / 3.6) + 0.3 * (NOISE.rough(x * 0.5, y * 0.5) - 0.5);
            d.mix([84, 62, 48], 0.5 * ramp((off - 0.86).abs(), 0.1, 0.03));
        });
    }
    let w = p.lay(&[SIDE]);
    for x in c.ribs() {
        for by in [-1.35, 1.35] {
            p.rivets(&w, [x + by, c.edge(x) + 3.0], [x + by, c.rim - 1.8], 1.5, 0.22);
        }
    }
}

/// Lumps of all sizes on the heap, each a stone with flat sides of its own.
fn lumps(p: &mut Canvas, ore: bool) {
    let l: Lay = p.lay_by(&[LOAD], |s| [s.at.x, s.at.y]);
    p.all(&[LOAD], |d, s| {
        d.painted(s, if ore { [96, 60, 44] } else { [36, 36, 39] });
        d.light(0.42);
        d.high = 0.3 * NOISE.rough(s.at.x, s.at.y);
        (d.shine, d.mirror) = (10.0, 0.0);
    });
    let (Some((x0, x1)), Some((y0, y1))) = (p.reach(&l, 0), p.reach(&l, 1)) else { return };
    let sun = vec3(-0.45, -0.4, 0.8).normalize();
    for (grid, share, seed) in [(0.8, 1.0, 1.0), (1.2, 0.8, 2.0), (1.9, 0.5, 3.0), (2.8, 0.2, 4.0)] {
        for i in (x0 / grid) as i32 - 1..=(x1 / grid) as i32 {
            for k in (y0 / grid) as i32 - 1..=(y1 / grid) as i32 {
                let r = |n: f32| chance(i as f32 * 1.37 + seed * 100.0 + n * 7.7, k as f32 * 2.11 + n);
                if r(0.0) > share {
                    continue;
                }
                let at = [(i as f32 + r(1.0)) * grid, (k as f32 + r(2.0)) * grid];
                let size = grid * (0.4 + 0.3 * r(3.0));
                let sides: [([f32; 2], f32); 6] = std::array::from_fn(|n| {
                    let turn = (n as f32 + 0.8 * r(4.0 + n as f32)) / 6.0 * TAU;
                    ([turn.cos(), turn.sin()], size * (0.62 + 0.5 * r(11.0 + n as f32)))
                });
                let lean = [r(20.0) - 0.5, r(21.0) - 0.5];
                let steep = 0.9 + 1.2 * r(22.0);
                let tone = 0.72 + 0.6 * r(23.0);
                let base = 0.25 + size * 0.25;
                let own: Rgb = match (ore, r(24.0) > 0.7) {
                    (false, true) => [84, 84, 92],
                    (false, false) => [58, 58, 63],
                    (true, false) => [158, 96, 68],
                    (true, true) => [132, 116, 106],
                };
                p.over(&l, around(at[0], at[1], size * 2.6, size * 2.6), |d, _, a, b| {
                    let (x, y) = (a - at[0], b - at[1]);
                    let (inside, n) = sides
                        .iter()
                        .map(|(n, w)| (w - n[0] * x - n[1] * y, *n))
                        .fold((f32::MAX, [0.0; 2]), |a, b| if b.0 < a.0 { b } else { a });
                    let flat = inside * steep > size * 0.55;
                    let z = base + (inside * steep).min(size * 0.55) + lean[0] * x + lean[1] * y;
                    if inside > 0.0 && z > d.high {
                        let tilt = if flat { 0.0 } else { steep };
                        let up = vec3(n[0] * tilt - lean[0], n[1] * tilt - lean[1], 1.0).normalize();
                        let light = 0.24 + 1.0 * up.dot(sun).max(0.0);
                        d.rgb = Vec3::from(own.map(f32::from)) * tone * light * (0.72 + 0.4 * ramp(z, 0.3, 1.6));
                        d.high = z;
                        d.shine = if ore { 14.0 } else { 40.0 + 110.0 * (tone - 0.8).max(0.0) };
                        d.mirror = if ore { 0.0 } else { 44.0 * ramp(tone, 1.0, 1.3) };
                    }
                });
            }
        }
    }
    p.all(&[LOAD], |d, s| {
        d.mix(DUST, 0.07 * NOISE.rough(s.at.x * 0.2, s.at.y * 0.2));
        // the light is painted: some of the relief is enough
        d.high *= 0.45;
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    #[test]
    fn it_is_closed_and_keeps_to_its_size() {
        for (length, most) in [(95.1, 3100), (98.2, 3100), (118.6, 3300)] {
            let c = Hopper::new(length, 41.5);
            let m = body(&c);
            assert_eq!(closed(&m), Ok(()), "{length}");
            let reach = |k: usize| m.positions.iter().map(|p| p[k].abs()).fold(0.0, f32::max);
            assert!((reach(0) - length * 0.5).abs() < 0.01 && reach(1) < 19.4 && (reach(2) - 42.25).abs() < 0.1, "{}", reach(2));
            let drawn: usize = build(length, 41.5, false).meshes.iter().map(|m| m.triangles.len()).sum();
            assert!(drawn < most, "{length}: {drawn} triangles");
        }
        assert_eq!([98.0, 118.6].map(|l| Hopper::new(l, 41.5).chutes().count()), [2, 3]);
        let c = Hopper::new(98.0, 41.5);
        assert!(mound(&c, 0.0, 0.0) > c.rim && mound(&c, 0.0, c.y) < c.rim);
    }
}
