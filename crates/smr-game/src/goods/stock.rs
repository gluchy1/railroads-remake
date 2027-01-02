//! The stock car, after one of 1929: slats between which one sees
//! the cattle, a frame of steel outside them, a roof of boards. For pigs it has a second floor, as one
//! of 1936 that carried sheep and pigs.
use super::{Frame, GEAR, IRON, LETTERS, PAINT, RAIL, baked, fresh};
use crate::bake::shapes::{bar, block, grab, ladder, plate, rods};
use crate::bake::stuff::{Boards, DUST, NOISE, chance, ramp};
use crate::bake::{Built, Canvas, Wear, alike, mark};
use crate::herd::{self, Beast, HIDE, HORN, LEG};
use crate::wagon_model::Mesh;
use macroquad::math::{Vec3, vec2, vec3};

const SLAT: u8 = 10;
const STEEL: u8 = 11;
const ROOF: u8 = 12;
const WALK: u8 = 13;
const STRAW: u8 = 14;
const END: u8 = 15;
const SIGN: u8 = 16;
/// The upper floor.
const DECK: u8 = 17;

struct Stock {
    f: Frame,
    /// Half the length of the box.
    x: f32,
    pigs: bool,
    herd: Vec<Beast>,
}

const EAVE: f32 = 44.6;
const RIDGE: f32 = 48.8;
const DOOR: f32 = 6.6;
/// The upper side of the second floor.
const UPPER: f32 = 29.0;

impl Stock {
    fn new(length: f32, pigs: bool) -> Self {
        let f = Frame::new(length, 18.4, 16.6, 12.6);
        let x = f.end - 0.6;
        if pigs {
            let pen = |z: f32, seed: f32| herd::pen([1.4 - x, x - 1.4], 8.6, z, seed);
            let herd = pen(f.top + 0.6, 2.0).into_iter().chain(pen(UPPER, 5.0)).collect();
            return Self { f, x, pigs, herd };
        }
        let n = if length > 110.0 { 5 } else { 4 };
        let step = (x * 2.0 - 10.0) / n as f32;
        let mut herd = Vec::new();
        for (row, y) in [-7.4, 7.0].into_iter().enumerate() {
            for k in 0..n {
                let luck = chance(k as f32, y);
                let x = step * (k as f32 + 0.5 - n as f32 * 0.5) + 2.0 * (luck - 0.5);
                let way = if (k + row) % 2 == 0 { 1.0 } else { -1.0 };
                // (its head stays inside)
                let x = if way > 0.0 { x.min(f.end - 20.0) } else { x.max(20.0 - f.end) };
                herd.push(Beast {
                    at: vec3(x, y, f.top + 0.6),
                    way: vec2(way, 0.0),
                    turn: 0.24 * (chance(y, k as f32) - 0.5),
                    coat: [0, 2, 1, 4, 2, 3][(k * 2 + row * 3) % 6],
                });
            }
        }
        Self { f, x, pigs, herd }
    }

    /// The upright posts of a side, right of the door and left of it.
    fn posts(&self) -> Vec<f32> {
        let n = ((self.x - DOOR) / 9.6).round();
        (1..n as i32).map(|k| DOOR + (self.x - DOOR) * k as f32 / n).flat_map(|x| [x, -x]).collect()
    }
}

fn slats(m: &mut Mesh, c: &Stock, s: f32, y: f32, [x0, x1]: [f32; 2]) {
    let (low, high) = (13.6, EAVE - 2.4);
    const N: usize = 9;
    let step = (high - low) / N as f32;
    for k in 0..N {
        // the lower ones are close together, so that no leg slips through: pigs are short, and stand on two
        // floors
        let close = if c.pigs { k % 4 == 0 && k < 8 } else { k < 3 };
        let gap = if close { 0.36 } else { 2.1 };
        let z = low + step * (k as f32 + 0.5);
        block(m, vec3((x0 + x1) * 0.5, s * y, z), vec3(x1 - x0, 0.7, step - gap), mark(SLAT));
    }
}

fn shell(c: &Stock) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let f = &c.f;
    let y = f.wide;
    f.under(m, 7.4);
    block(m, vec3(0.0, 0.0, f.top - 0.1), vec3(c.x * 2.0 - 0.4, y * 2.0 - 0.6, 1.2), mark(STRAW));
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            let (a, b) = (t * (DOOR + 0.2), t * (c.x - 0.6));
            slats(m, c, s, y - 0.4, [a.min(b), a.max(b)]);
        }
        // sills and plates of steel along it
        block(m, vec3(0.0, s * (y + 0.1), 12.1), vec3(c.x * 2.0, 1.1, 3.0), mark(STEEL));
        block(m, vec3(0.0, s * (y + 0.05), EAVE - 1.2), vec3(c.x * 2.0, 1.0, 2.4), mark(STEEL));
        let post = |m: &mut Mesh, x: f32, wide: f32| {
            block(m, vec3(x, s * (y + 0.3), (12.0 + EAVE) * 0.5), vec3(wide, 0.9, EAVE - 13.0), alike(STEEL))
        };
        let xs = c.posts();
        for &x in &xs {
            post(m, x, 1.4);
        }
        for t in [-1.0, 1.0] {
            post(m, t * (DOOR + 0.5), 1.4);
            post(m, t * (c.x - 0.6), 1.8);
            // stays between them, all leaning to the door
            let mut row: Vec<f32> = xs.iter().copied().filter(|x| x * t > 0.0).map(f32::abs).chain([DOOR + 0.5, c.x - 0.6]).collect();
            row.sort_by(f32::total_cmp);
            for w in row.windows(2) {
                let at = |x: f32, z: f32| vec3(t * x, s * (y + 0.25), z);
                bar(m, at(w[0] + 0.8, EAVE - 2.6), at(w[1] - 0.8, 13.8), Vec3::Y, [1.1, 0.6], mark(STEEL));
            }
        }
        // rails for the door, which slides away from the number
        for z in [EAVE - 3.0, 13.2] {
            bar(m, vec3(s * (DOOR + 0.6), s * (y + 1.2), z), vec3(-s * 25.2, s * (y + 1.2), z), Vec3::Z, [0.5, 0.8], mark(PAINT));
        }
        // the number stands on a board
        block(m, vec3(s * (c.x - 15.0), s * (y + 1.0), 25.6), vec3(12.0, 0.5, 3.4), mark(SIGN));
        // the ends: boards, posts, stays, a hatch
        block(m, vec3(s * (c.x - 0.4), 0.0, (12.6 + EAVE) * 0.5), vec3(0.8, y * 2.0 - 0.6, EAVE - 12.6), mark(END));
        let gable =
            [vec3(s * (c.x - 0.75), -y, EAVE - 0.2), vec3(s * (c.x - 0.75), y, EAVE - 0.2), vec3(s * (c.x - 0.75), 0.0, RIDGE - 0.2)];
        plate(m, &gable, Vec3::X * s * 0.7, mark(END), mark(END));
        for t in [-1.0, 1.0] {
            let at = |y: f32, z: f32| vec3(s * (c.x + 0.25), t * y, z);
            bar(m, at(5.4, 12.0), at(5.4, EAVE), Vec3::X, [1.3, 0.8], alike(STEEL));
            bar(m, at(y - 0.6, 12.0), at(y - 0.6, EAVE), Vec3::X, [1.4, 0.9], alike(STEEL));
            bar(m, at(6.4, EAVE - 0.6), at(y - 1.6, 13.4), Vec3::X, [1.0, 0.5], alike(STEEL));
        }
        block(m, vec3(s * (c.x + 0.2), 0.0, 12.1), vec3(0.9, y * 2.0 + 1.0, 3.0), mark(STEEL));
        ladder(m, vec3(-s * (c.x - 3.4), s * (y + 0.5), 13.0), Vec3::Y * s, [4.0, EAVE - 14.0], 7, mark(RAIL));
        for z in [16.0, 21.0] {
            grab(m, vec3(s * (c.x - 3.4), s * (y + 0.4), z), Vec3::X, Vec3::Y * s, [4.0, 0.9], 0.2, alike(RAIL));
        }
    }
    if c.pigs {
        block(m, vec3(0.0, 0.0, UPPER - 0.6), vec3(c.x * 2.0 - 1.0, y * 2.0 - 1.4, 1.2), mark(DECK));
        for s in [-1.0, 1.0] {
            // the beam it lies on
            block(m, vec3(0.0, s * (y - 0.1), UPPER - 0.9), vec3(c.x * 2.0 - 1.6, 0.8, 1.8), mark(SLAT));
        }
    }
    roof(m, c);
    f.corners(m, 10.8, PAINT);
    // the hand brake: a staff up to a wheel over the roof
    let x = c.x + 1.5;
    rods(m, &[vec3(x, 8.4, 10.0), vec3(x, 8.4, RIDGE + 3.4)], 0.3, mark(RAIL));
    crate::bake::shapes::wheel(m, vec3(x, 8.4, RIDGE + 3.6), Vec3::Z, 2.9, mark(RAIL));
    mesh
}

fn roof(m: &mut Mesh, c: &Stock) {
    let (x, y) = (c.x + 1.0, c.f.wide + 1.4);
    let fall = (RIDGE - EAVE) / c.f.wide;
    let z = |y: f32| RIDGE + 0.4 - y.abs() * fall;
    for s in [-1.0, 1.0] {
        let at = |y: f32, by: f32| vec3(-x, s * y, z(y) + by);
        plate(m, &[at(0.0, -0.7), at(y, -0.7), at(y, 0.0), at(0.0, 0.0)], Vec3::X * x * 2.0, mark(ROOF), mark(ROOF));
        for k in 0..2 {
            bar(
                m,
                vec3(-x - 1.0, s * (1.2 + 2.3 * k as f32), RIDGE + 1.7),
                vec3(x + 1.0, s * (1.2 + 2.3 * k as f32), RIDGE + 1.7),
                Vec3::Z,
                [2.0, 0.5],
                mark(WALK),
            );
        }
        let corner = s * (x - 3.0);
        bar(m, vec3(corner, s * 4.4, z(4.4) + 1.3), vec3(corner, s * y, z(y) + 0.8), Vec3::Z, [3.6, 0.5], mark(WALK));
    }
    let n = (x * 2.0 / 11.0).round() as i32;
    for k in 0..=n {
        let at = (x - 1.4) * (k as f32 / n as f32 * 2.0 - 1.0);
        block(m, vec3(at, 0.0, RIDGE + 0.8), vec3(0.9, 8.0, 1.6), alike(IRON));
    }
}

/// The two doors, shut: slats in a frame with a cross of flat iron.
fn doors(c: &Stock) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let y = c.f.wide + 1.15;
    for s in [-1.0, 1.0] {
        slats(m, c, s, y - 0.1, [-DOOR, DOOR]);
        for x in [0.6 - DOOR, DOOR - 0.6] {
            block(m, vec3(x, s * (y + 0.4), (13.4 + EAVE - 2.2) * 0.5), vec3(1.3, 0.6, EAVE - 15.8), mark(STEEL));
        }
        let at = |x: f32, z: f32| vec3(x, s * (y + 0.45), z);
        for z in [14.2, 26.8, EAVE - 3.0] {
            bar(m, at(-DOOR, z), at(DOOR, z), Vec3::Z, [0.6, 1.2], mark(STEEL));
        }
        for t in [-1.0, 1.0] {
            bar(m, at(-DOOR * t + t, 27.0), at(DOOR * t - t, EAVE - 3.4), Vec3::Y, [0.7, 0.4], mark(STEEL));
        }
        block(m, at(DOOR - 1.6, 23.0) + Vec3::Y * s * 0.4, vec3(2.6, 0.5, 0.8), mark(RAIL));
    }
    mesh
}

fn load(c: &Stock) -> Mesh {
    let mut mesh = Mesh::default();
    for (k, a) in c.herd.iter().enumerate() {
        if c.pigs { herd::pig(&mut mesh, a, true) } else { herd::cow(&mut mesh, a, k, true) }
    }
    mesh
}

pub fn build(length: f32, pigs: bool) -> Built {
    let c = Stock::new(length, pigs);
    let fine = |part: u8| match part {
        IRON | GEAR | LEG | HORN => 0.45,
        RAIL => 0.55,
        HIDE.. => 0.55,
        ROOF | STRAW | DECK => 0.7,
        _ => 1.0,
    };
    baked(vec![shell(&c), load(&c), doors(&c)], &c.f, &fine, |p| paint(p, &c))
}

fn paint(p: &mut Canvas, c: &Stock) {
    let own = Wear::default();
    match p.part() {
        SLAT | END => p.wear = Wear { grime: 0.6, dust: 0.3, soot: 0.0, rain: 0.35, edges: 0.6, rust: 0.1, ..own },
        STEEL => p.wear = Wear { grime: 0.55, dust: 0.3, soot: 0.0, rain: 0.3, edges: 0.6, rust: 0.45, ..own },
        ROOF | WALK => p.wear = Wear { grime: 0.4, dust: 0.0, soot: 0.35, rain: 0.0, edges: 0.4, rust: 0.1, ..own },
        STRAW | DECK => p.wear = Wear { grime: 0.5, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, ..own },
        _ => {}
    }
    p.all(&[SLAT], |d, s| {
        d.paint(s);
        d.boards(s, Boards { wide: 60.0, upright: false, joint: 0.0 });
        let k = ((s.at.z - 13.6) * 9.0 / (EAVE - 16.0)).floor();
        d.light(0.82 + 0.34 * chance(k + s.at.x.signum() * 5.0, s.at.y.signum()));
        let [a, b] = s.flat;
        // the lime they are washed with runs out between the lower ones, and bare wood shows
        let lime = ramp(s.at.z, 27.0, 17.0) * ramp(NOISE.rough(a * 0.22, b * 0.12 + 4.0), 0.22, 0.6);
        d.mix([216, 208, 192], if c.pigs { 0.3 } else { 0.72 } * lime);
        d.mix([120, 92, 70], 0.5 * ramp(NOISE.rough(a * 0.3 + 20.0, b * 1.2), 0.62, 0.74));
        // inside it is dirty
        if s.n.y * s.at.y < 0.0 {
            // (darker behind the pigs, who are as light as it)
            if c.pigs { d.mix([78, 62, 48], 0.75) } else { d.mix([150, 134, 112], 0.5) }
        }
    });
    p.all(&[END], |d, s| {
        d.paint(s);
        d.boards(s, Boards { wide: 2.7, upright: false, joint: 0.26 });
    });
    p.all(&[STEEL], |d, s| d.paint(s));
    p.all(&[ROOF], |d, s| {
        fresh(d, s, [126, 112, 98], 90.0);
        d.boards(s, Boards { wide: 2.2, upright: true, joint: 0.22 });
        let [a, b] = s.flat;
        d.mix([110, 62, 48], 0.55 * ramp(NOISE.rough(a * 0.14, b * 0.12 + 3.0), 0.4, 0.62));
    });
    p.all(&[WALK], |d, s| fresh(d, s, [168, 152, 128], 60.0));
    p.all(&[STRAW], |d, s| {
        d.lumps(s, [186, 158, 96]);
        d.high *= 0.3;
        d.shine = 16.0;
        d.mirror = 0.0;
        d.mix(DUST, 0.4);
    });
    p.all(&[SIGN], |d, s| fresh(d, s, [176, 166, 148], 60.0));
    p.all(&[DECK], |d, s| fresh(d, s, [112, 88, 62], 3.0));
    if c.pigs {
        herd::paint_pigs(p, &c.herd)
    } else {
        herd::paint_cattle(p, &c.herd, 0.35)
    }
    let w = p.lay(&[STEEL]);
    for z in [11.0, 13.0, EAVE - 0.4, EAVE - 2.0] {
        p.rivets(&w, [-c.x, z], [c.x, z], 1.9, 0.18);
    }
    let r = p.lay(&[SIGN]);
    p.write(&r, [15.0 - c.x - 5.2, 24.5], 2.2, 0.95, if c.pigs { "48330" } else { "38215" }, [52, 44, 40]);
    if p.outside() {
        p.write(&w, [DOOR + 8.0, 11.6], 1.0, 0.85, "CAPY 80000", LETTERS);
        p.write(&w, [DOOR + 18.0, 11.6], 1.0, 0.85, "LT WT 44300", LETTERS);
    }
}
