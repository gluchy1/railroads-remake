//! The stock car, after one of 1929: slats between which one sees
//! the cattle, a frame of steel outside them, a roof of boards.
use super::{Frame, GEAR, IRON, LETTERS, PAINT, RAIL, baked, fresh, skin};
use crate::bake::shapes::{bar, block, grab, ladder, plate, rods};
use crate::bake::stuff::{Boards, DUST, NOISE, chance, ramp};
use crate::bake::{Built, Canvas, Dab, Spot, Wear, alike, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

const SLAT: u8 = 10;
const STEEL: u8 = 11;
const ROOF: u8 = 12;
const WALK: u8 = 13;
const STRAW: u8 = 14;
const END: u8 = 15;
const SIGN: u8 = 16;
/// The first animal, the others follow; then their legs and horns.
const HIDE: u8 = 20;
const LEG: u8 = 30;
const HORN: u8 = 31;

struct Cow {
    at: Vec3,
    /// Which way it looks: along the car, and a little to one side.
    way: f32,
    turn: f32,
    coat: usize,
}

struct Stock {
    f: Frame,
    /// Half the length of the box.
    x: f32,
    cows: Vec<Cow>,
}

const EAVE: f32 = 44.6;
const RIDGE: f32 = 48.8;
const DOOR: f32 = 6.6;

impl Stock {
    fn new(length: f32) -> Self {
        let f = Frame::new(length, 18.4, 16.6, 12.6);
        let x = f.end - 0.6;
        let n = if length > 110.0 { 5 } else { 4 };
        let step = (x * 2.0 - 10.0) / n as f32;
        let mut cows = Vec::new();
        for (row, y) in [-7.4, 7.0].into_iter().enumerate() {
            for k in 0..n {
                let luck = chance(k as f32, y);
                let x = step * (k as f32 + 0.5 - n as f32 * 0.5) + 2.0 * (luck - 0.5);
                let way = if (k + row) % 2 == 0 { 1.0 } else { -1.0 };
                // (its head stays inside)
                let x = if way > 0.0 { x.min(f.end - 20.0) } else { x.max(20.0 - f.end) };
                cows.push(Cow {
                    at: vec3(x, y, f.top + 0.6),
                    way,
                    turn: 0.24 * (chance(y, k as f32) - 0.5),
                    coat: [0, 2, 1, 4, 2, 3][(k * 2 + row * 3) % 6],
                });
            }
        }
        Self { f, x, cows }
    }

    /// The upright posts of a side, right of the door and left of it.
    fn posts(&self) -> Vec<f32> {
        let n = ((self.x - DOOR) / 9.6).round();
        (1..n as i32).map(|k| DOOR + (self.x - DOOR) * k as f32 / n).flat_map(|x| [x, -x]).collect()
    }
}

fn slats(m: &mut Mesh, s: f32, y: f32, [x0, x1]: [f32; 2], part: u8) {
    let (low, high) = (13.6, EAVE - 2.4);
    const N: usize = 9;
    let step = (high - low) / N as f32;
    for k in 0..N {
        // the lower ones are close together, so that no leg slips through
        let gap = if k < 3 { 0.36 } else { 2.1 };
        let z = low + step * (k as f32 + 0.5);
        block(m, vec3((x0 + x1) * 0.5, s * y, z), vec3(x1 - x0, 0.7, step - gap), mark(part));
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
            slats(m, s, y - 0.4, [a.min(b), a.max(b)], SLAT);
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
        slats(m, s, y - 0.1, [-DOOR, DOOR], SLAT);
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

/// Cuts through an animal: how far along, how high its middle, half its width and half its height.
const TRUNK: [[f32; 4]; 5] =
    [[-10.8, 15.2, 2.8, 3.2], [-8.6, 14.6, 4.7, 5.2], [-1.0, 13.8, 5.4, 5.8], [6.4, 14.4, 4.2, 5.4], [10.8, 17.2, 2.2, 3.2]];
const SKULL: [[f32; 4]; 3] = [[9.8, 19.4, 2.0, 2.6], [13.0, 19.0, 2.0, 2.3], [16.8, 16.0, 1.3, 1.5]];

fn cow(m: &mut Mesh, c: &Cow, k: u8) {
    let (sin, cos) = c.turn.sin_cos();
    let at = |x: f32, y: f32, z: f32| c.at + vec3(x * cos - y * sin, x * sin + y * cos, z) * vec3(c.way, c.way, 1.0);
    let ring = |&[x, z, w, h]: &[f32; 4], n: usize| -> Vec<Vec3> {
        let round = |i: usize| {
            let (s, co) = (std::f32::consts::TAU * (i as f32 + 0.5) / n as f32).sin_cos();
            // flat along the back and the belly
            at(x, co.signum() * co.abs().powf(0.8) * w, z + s.signum() * s.abs().powf(0.8) * h)
        };
        (0..n).map(round).collect()
    };
    skin(m, &TRUNK.iter().map(|r| ring(r, 7)).collect::<Vec<_>>(), |_, _| mark(HIDE + k), mark(HIDE + k));
    skin(m, &SKULL.iter().map(|r| ring(r, 5)).collect::<Vec<_>>(), |_, _| mark(HIDE + k), mark(HIDE + k));
    for (x, y) in [(-8.0, 2.6), (-8.4, -2.6), (6.0, 2.4), (5.4, -2.4)] {
        bar(m, at(x, y, 0.0), at(x, y, 10.8), Vec3::X, [1.5, 1.9], alike(LEG));
    }
    bar(m, at(11.6, -3.8, 21.4), at(11.6, 3.8, 21.4), Vec3::Z, [0.7, 0.7], alike(HORN));
}

fn load(c: &Stock) -> Mesh {
    let mut mesh = Mesh::default();
    for (k, a) in c.cows.iter().enumerate() {
        cow(&mut mesh, a, k as u8);
    }
    mesh
}

pub fn build(length: f32) -> Built {
    let c = Stock::new(length);
    let fine = |part: u8| match part {
        IRON | GEAR | LEG | HORN => 0.45,
        RAIL => 0.55,
        HIDE..LEG => 0.55,
        ROOF | STRAW => 0.7,
        _ => 1.0,
    };
    baked(vec![shell(&c), load(&c), doors(&c)], &c.f, &fine, |p| paint(p, &c))
}

/// Light and dark hair: black and white, brown with a white face, red, dun, black.
const COATS: [[Rgb; 2]; 5] = [
    [[228, 222, 210], [30, 27, 26]],
    [[196, 116, 62], [238, 230, 214]],
    [[230, 224, 212], [142, 74, 42]],
    [[222, 186, 134], [240, 220, 186]],
    [[228, 222, 210], [34, 30, 28]],
];

fn paint(p: &mut Canvas, c: &Stock) {
    let f = &c.f;
    let own = Wear::default();
    match p.part() {
        SLAT | END => p.wear = Wear { grime: 0.6, dust: 0.3, soot: 0.0, rain: 0.35, edges: 0.6, rust: 0.1, ..own },
        STEEL => p.wear = Wear { grime: 0.55, dust: 0.3, soot: 0.0, rain: 0.3, edges: 0.6, rust: 0.45, ..own },
        ROOF | WALK => p.wear = Wear { grime: 0.4, dust: 0.0, soot: 0.35, rain: 0.0, edges: 0.4, rust: 0.1, ..own },
        STRAW => p.wear = Wear { grime: 0.5, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, ..own },
        HIDE.. => p.wear = Wear { grime: 0.1, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, shade: 0.35, ..own },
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
        d.mix([216, 208, 192], 0.72 * lime);
        d.mix([120, 92, 70], 0.5 * ramp(NOISE.rough(a * 0.3 + 20.0, b * 1.2), 0.62, 0.74));
        // inside it is dirty
        if s.n.y * s.at.y < 0.0 {
            d.mix([150, 134, 112], 0.5);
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
    p.all(&[LEG], |d, s| {
        d.painted(s, [116, 84, 60]);
        d.mix([40, 34, 30], ramp(s.at.z, f.top + 3.0, f.top + 1.6));
    });
    p.all(&[HORN], |d, s| d.painted(s, [206, 194, 166]));
    for (k, a) in c.cows.iter().enumerate() {
        p.all(&[HIDE + k as u8], |d, s| hide(d, s, a, k as f32));
    }
    let w = p.lay(&[STEEL]);
    for z in [11.0, 13.0, EAVE - 0.4, EAVE - 2.0] {
        p.rivets(&w, [-c.x, z], [c.x, z], 1.9, 0.18);
    }
    let r = p.lay(&[SIGN]);
    p.write(&r, [15.0 - c.x - 5.2, 24.5], 2.2, 0.95, "38215", [52, 44, 40]);
    if p.outside() {
        p.write(&w, [DOOR + 8.0, 11.6], 1.0, 0.85, "CAPY 80000", LETTERS);
        p.write(&w, [DOOR + 18.0, 11.6], 1.0, 0.85, "LT WT 44300", LETTERS);
    }
}

fn hide(d: &mut Dab, s: &Spot, c: &Cow, seed: f32) {
    let [main, other] = COATS[c.coat];
    let p = s.at - c.at;
    let (x, z) = (p.x * c.way, p.z);
    d.painted(s, main);
    d.shine = 24.0;
    d.mirror = 0.0;
    d.high *= 0.3;
    let patch = match c.coat {
        // broad patches; a white face and belly; hardly any
        0 | 2 | 4 => ramp(NOISE.rough(x * 0.14 + seed * 7.0, z * 0.13 + p.y * 0.1), 0.47, 0.51),
        1 => ramp(x, 9.6, 10.4).max(ramp(z, 10.4, 9.4)),
        _ => 0.7 * ramp(NOISE.rough(x * 0.2 + seed, z * 0.2), 0.4, 0.7),
    };
    d.mix(other, patch);
    d.light(0.9 + 0.2 * NOISE.at(x * 1.4, z * 3.0));
    d.mix([60, 46, 40], ramp(x, 16.0, 16.6));
}
