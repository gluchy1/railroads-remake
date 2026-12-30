//! The mail and baggage car that goes with the wooden coach: two or three wide doors that slide into the
//! wall, a narrower one for letters with an iron arm that catches the bags, and a few windows where the
//! letters are sorted. See `wood_car`.
use crate::bake::shapes::{block, grab, plate, rods, wheel};
use crate::bake::stuff::{GRIME, NOISE, ramp};
use crate::bake::{Area, Built, Canvas, Plan, Share, Wear, alike, around, bake, cover, mark};
use crate::car_glass::Sheet;
use crate::car_room::{self, Room};
use crate::raise::Raise;
use crate::riders::{Light, Pose, UNIFORM, Who, mix, rider};
use crate::wagon_model::Mesh;
use crate::wood_car::*;
use macroquad::math::{Vec3, vec3};

/// The frames of the doors and the moulding between them, in a light colour: one sees them from afar.
const LIGHT_TRIM: u8 = OWN;
const DOOR: u8 = OWN + 1;
const SIGN: u8 = OWN + 2;
const PLATE: u8 = OWN + 3;

const WINDOW: [f32; 2] = [4.4, 6.8];
const WINDOW_Z: f32 = 28.8;
const SASH: f32 = 0.35;
const PANE_Z: f32 = 28.6;
const DOOR_TOP: f32 = 34.15;
const SILL: f32 = 13.2;
/// Where the board under the roof starts.
const LETTERS: f32 = 34.25;

struct Mail {
    car: Wood,
    /// The doors: their middle and width. The narrow one is for the mail.
    doors: Vec<[f32; 2]>,
    windows: Vec<f32>,
    /// The middle and the width of the letters under the windows.
    sign: [f32; 2],
    parted: f32,
}

impl Mail {
    fn new(length: f32, raise: Raise) -> Self {
        let mut car = Wood::new(length, 3.8, raise);
        if length > 118.0 {
            car.lights = [-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0].map(|k| k * 16.4).into();
            car.vents = vec![-41.0, -8.2, 24.6, 57.4];
            car.stove = 42.0;
            let doors = vec![[-44.0, 14.0], [-12.0, 14.0], [12.0, 9.4]];
            Self { car, doors, windows: vec![25.0, 31.6, 38.2, 44.8, 51.4], sign: [38.2, 30.0], parted: 1.0 }
        } else {
            car.lights = vec![-27.0, -9.0, 9.0, 27.0];
            car.vents = vec![-18.0, 0.0, 18.0];
            car.stove = 31.0;
            Self { car, doors: vec![[-25.0, 14.0], [0.5, 9.4]], windows: vec![14.8, 21.4, 28.0], sign: [21.4, 18.0], parted: -11.0 }
        }
    }

    fn window(&self, x: f32) -> Area {
        around(x, self.car.z(WINDOW_Z), WINDOW[0] + 2.0 * SASH, WINDOW[1] + 2.0 * SASH)
    }

    fn openings(&self) -> Vec<Area> {
        self.doors.iter().map(|&[x, wide]| [[x - wide * 0.5, x + wide * 0.5], [SILL, self.car.z(DOOR_TOP)]]).collect()
    }

    /// The letters: each line, its foot and how high it is.
    fn lines(&self) -> &'static [(&'static str, f32, f32)] {
        if self.sign[1] > 20.0 {
            &[("U S MAIL", 18.4, 1.7), ("RAILWAY POST OFFICE", 15.4, 1.7)]
        } else {
            &[("U S MAIL", 18.9, 1.45), ("RAILWAY", 16.9, 1.45), ("POST OFFICE", 14.9, 1.45)]
        }
    }

    fn room(&self) -> Room {
        let c = &self.car;
        Room { long: c.body - 0.8, wide: SIDE - DEEP, floor: [SILL, FOOT], top: [c.z(35.6), c.z(EAVE_Z)], parted: self.parted }
    }
}

fn shell(k: &Mail) -> Mesh {
    let mut mesh = Mesh::default();
    let (m, c) = (&mut mesh, &k.car);
    let eave = c.z(EAVE_Z);
    car_room::build(m, &k.room(), c.body, mark(END), mark(FLOOR));
    let windows: Vec<Area> = k.windows.iter().map(|&x| k.window(x)).collect();
    let doors = k.openings();
    let holes: Vec<Area> = windows.iter().chain(&doors).copied().collect();
    for s in [-1.0, 1.0] {
        car_room::wall(m, s, [SIDE, DEEP], [[-c.body, c.body], [FOOT, eave]], &holes, [mark(WALL), mark(END)]);
        for [[x0, x1], [z0, z1]] in &windows {
            let at = vec3((x0 + x1) * 0.5, s * (SIDE - DEEP - 0.1), (z0 + z1) * 0.5);
            block(m, at, vec3(x1 - x0 + 0.2, 0.4, z1 - z0 + 0.2), alike(LEAF));
            arch(m, s, [at.x, *z0, *z1], (x1 - x0) * 0.5, 1.2, [0.62, 0.75], alike(TRIM));
            block(m, vec3(at.x, s * (SIDE + 0.2), z0 - 0.3), vec3(x1 - x0 + 1.9, 1.0, 0.6), alike(TRIM));
        }
        for &[[x0, x1], [z0, z1]] in &doors {
            let (x, wide) = ((x0 + x1) * 0.5, x1 - x0);
            let deep = DEEP + 0.36;
            let y = s * (SIDE + 0.34 - deep * 0.5);
            // (not quite alike: of one the right side is seen, of the other the left)
            for t in [-1.0, 1.0] {
                block(
                    m,
                    vec3(x + t * (wide * 0.5 + 0.28), y, (SILL + z1) * 0.5),
                    vec3(0.86 + 0.02 * t, deep, z1 - SILL),
                    alike(LIGHT_TRIM),
                );
            }
            block(m, vec3(x, y, z1 + 0.2), vec3(wide + 1.7, deep, 0.7), alike(LIGHT_TRIM));
            // a low gable sheds the rain
            let half = wide * 0.5 + 1.3;
            let at = |x1: f32, z: f32| vec3(x + x1, s * (SIDE - 0.2), z1 + z);
            plate(
                m,
                &[at(-half, 0.5), at(half, 0.5), at(half, 0.95), at(0.0, 1.7), at(-half, 0.95)],
                Vec3::Y * s * 1.15,
                alike(TRIM),
                alike(TRIM),
            );
            // the iron plate on which things are pushed in
            block(m, vec3(x, s * (SIDE - 0.1), z0 - 0.25), vec3(wide + 1.6, 1.6, 0.55), alike(PLATE));
        }
        // the moulding, broken by the doors
        let mut from = -c.body - 0.35;
        for &[[x0, x1], _] in doors.iter() {
            belt(m, c, s, [from, x0 - 0.7], BELT, mark(LIGHT_TRIM));
            from = x1 + 0.7;
        }
        belt(m, c, s, [from, c.body + 0.35], BELT, mark(LIGHT_TRIM));
        let z = c.z(LETTERS);
        block(m, vec3(0.0, s * (SIDE - 0.1), (z + eave) * 0.5), vec3(c.body * 2.0, 0.5, eave - z), mark(FASCIA));
        // boards of their own for the letters, a hair wider on one side: each side is painted by itself
        block(m, vec3(k.sign[0], s * (SIDE - 0.16), 17.6), vec3(k.sign[1] + 0.02 * s, 0.4, 6.4), mark(SIGN));
        arm(m, k, s);
        for x in [-c.body + 1.6, c.body - 1.6] {
            stirrup(m, x, s, 1.5);
            grab(m, vec3(x, s * SIDE, c.z(22.4)), Vec3::Z, Vec3::Y * s, [11.0, 0.9], 0.18, alike(RAIL));
        }
    }
    roof(m, c);
    frame(m, c);
    end_door(m, c);
    let x = c.body + 1.1;
    rods(m, &[vec3(x, 9.6, 12.9), vec3(x, 9.6, c.z(24.6))], 0.26, alike(RAIL));
    wheel(m, vec3(x, 9.6, c.z(24.6)), Vec3::X, 2.1, alike(RAIL));
    mesh
}

/// A step of bent iron.
fn stirrup(m: &mut Mesh, x: f32, s: f32, half: f32) {
    let at = |x1: f32, z: f32| vec3(x + x1, s * (SIDE - 0.6), z);
    rods(m, &[at(-half, 12.4), at(-half, 8.0), at(half, 8.0), at(half, 12.4)], 0.26, alike(RAIL));
}

/// What belongs to the narrow door: rails to hold on to and the arm that takes a bag from its post.
fn arm(m: &mut Mesh, k: &Mail, s: f32) {
    let c = &k.car;
    let Some(&[x, wide]) = k.doors.last() else { return };
    let (z, half) = (c.z(24.0), wide * 0.5 + 0.3);
    for t in [-1.0, 1.0] {
        grab(m, vec3(x + t * half, s * (SIDE + 0.3), z - 1.0), Vec3::Z, Vec3::Y * s, [13.0, 0.9], 0.18, alike(RAIL));
    }
    let at = |x1: f32, y: f32, z1: f32| vec3(x + x1, s * (SIDE + y), z + z1);
    let bent = [at(-half, 1.2, 0.6), at(half - 1.8, 1.2, 0.6), at(half - 0.6, 1.3, 1.6), at(half + 0.6, 1.4, 4.4)];
    rods(m, &bent, 0.28, alike(RAIL));
    stirrup(m, x, s, 2.0);
}

/// The big doors, shut.
fn leaves(k: &Mail) -> Mesh {
    let mut m = Mesh::default();
    for [[x0, x1], [z0, z1]] in k.openings() {
        for s in [-1.0, 1.0] {
            block(&mut m, vec3((x0 + x1) * 0.5, s * (SIDE - DEEP + 0.3), (z0 + z1) * 0.5), vec3(x1 - x0, 0.45, z1 - z0 + 0.1), alike(DOOR));
        }
    }
    m
}

const GLASS: Sheet = Sheet {
    size: [1024, 256],
    panes: &[
        [0.0, 0.0, 86.0, 133.0],
        [90.0, 0.0, 86.0, 133.0],
        [180.0, 0.0, 86.0, 133.0],
        [270.0, 0.0, 86.0, 133.0],
        [360.0, 0.0, 86.0, 133.0],
        // of a wide door, of the narrow one, of that in the end, and those under the roof
        [450.0, 0.0, 138.0, 133.0],
        [592.0, 0.0, 105.0, 133.0],
        [701.0, 0.0, 94.0, 133.0],
        [0.0, 146.0, 620.0, 109.0],
    ],
};
const WIDE: usize = 5;
const NARROW: usize = 6;
const AFT: usize = 7;
const LIGHTS: usize = 8;

/// How wide the glass of a door is.
fn pane(wide: f32) -> [f32; 2] {
    if wide > 12.0 { [5.8, 5.6] } else { [4.4, 5.6] }
}

/// The glass, and the same without that of the big doors.
fn glass(k: &Mail) -> [Mesh; 2] {
    let c = &k.car;
    let mut m = Mesh::default();
    for (i, &x) in k.windows.iter().enumerate() {
        for (s, pane) in [(-1.0, i % 5), (1.0, (i * 2 + 3) % 5)] {
            GLASS.side(&mut m, s, [x, SIDE - DEEP + 0.14, c.z(WINDOW_Z)], WINDOW, pane);
        }
    }
    lights(&mut m, c, &GLASS, LIGHTS);
    GLASS.ends(&mut m, c.body + 0.12, c.z(28.4), [3.8, 5.4], AFT);
    let fixed = m.triangles.len();
    for &[x, wide] in &k.doors {
        for s in [-1.0, 1.0] {
            GLASS.side(&mut m, s, [x, SIDE - DEEP + 0.56, c.z(PANE_Z)], pane(wide), if wide > 12.0 { WIDE } else { NARROW });
        }
    }
    let mut dark = m.clone();
    dark.triangles.truncate(fixed);
    [m, dark]
}

/// A mail car of this length between the couplings: itself, its glass, that of an empty car and its
/// doors, and the pictures of the glass, dark and lit.
pub fn build(length: f32, raise: Raise) -> Built {
    let k = Mail::new(length, raise);
    let (mut shell, mut leaves, mut backs) = (shell(&k), leaves(&k), car_room::backs(&k.room(), &k.openings()));
    let plan = Plan {
        size: [2048, 1024],
        share: Share::Mirrored,
        most: 13.0,
        fine: &|part| match part {
            car_room::LINING.. => 0.5,
            SIGN => 1.6,
            _ => fine(part),
        },
        also: &[&k.car.wheels()],
        loose: 1,
    };
    let baked = bake(&mut [&mut shell, &mut leaves, &mut backs], &plan, |p| coat(p, &k));
    let [windows, dark] = glass(&k);
    car_room::join(&mut shell, backs);
    Built { meshes: vec![shell, windows, leaves, dark], baked, more: GLASS.pictures(view) }
}

fn coat(p: &mut Canvas, k: &Mail) {
    let c = &k.car;
    paint(p, c);
    let doors = k.openings();
    car_room::paint(p, &k.room(), &doors, [152, 138, 108], false);
    if [LIGHT_TRIM, SIGN, DOOR].contains(&p.part()) {
        p.wear = Wear {
            grime: 0.75,
            dust: 0.45,
            reach: 23.0,
            rain: 0.3,
            edges: if p.part() == SIGN { 0.0 } else { 0.5 },
            rust: 0.05,
            ..Wear::default()
        };
    }
    p.all(&[LIGHT_TRIM], |d, s| {
        d.second(s);
        varnish(d, s);
        d.light(0.95);
        d.mirror *= 0.6;
    });
    p.all(&[SIGN], |d, s| {
        d.paint(s);
        varnish(d, s);
    });
    p.all(&[PLATE], |d, s| {
        d.cast(s);
        d.light(1.3);
    });
    let w = p.lay(&[WALL]);
    let [low, _] = BELT.map(|z| c.z(z));
    for &x in &k.windows {
        p.runs(&w, [[x - 3.0, x + 3.0], [c.z(22.9), c.z(24.7)]], GRIME, 0.5, x * 0.37);
    }
    p.over(&w, [[-c.body, c.body], [low - 1.0, low]], |d, _, _, b| d.light(1.0 - 0.2 * ramp(b, low - 1.0, low)));
    for &[[x0, x1], [z0, _]] in &doors {
        // hands and trunks scraped the boards beside the doors
        for x in [x0 - 2.0, x1 + 2.0] {
            p.over(&w, around(x, z0 + 5.0, 3.0, 10.0), |d, _, a, b| {
                let much = ramp((a - x).abs(), 1.5, 0.3) * ramp(NOISE.rough(a * 1.1, b * 0.7), 0.55, 0.75);
                d.mix([120, 104, 84], 0.35 * much);
                d.dull(0.6 * much);
            });
        }
    }
    sign(p, k);
    leaf(p, k, &doors);
}

fn sign(p: &mut Canvas, k: &Mail) {
    // to the right as one reads it, from its middle
    let mid = k.sign[0];
    let l = p.lay_by(&[SIGN], |s| [s.flat[0] + if s.n.y > 0.0 { mid } else { -mid }, s.at.z]);
    for &(text, z, high) in k.lines() {
        let from = car_room::long(text, high, 0.95) * -0.5;
        p.write_by(&l, [from, z], high, 0.95, text, |d, much| d.mix_second(much * 0.9));
    }
}

/// The big doors: boards below a rail, framed glass above it.
fn leaf(p: &mut Canvas, k: &Mail, doors: &[Area]) {
    let c = &k.car;
    p.all(&[DOOR], |d, s| {
        d.paint(s);
        d.light(0.88);
        varnish(d, s);
    });
    let l = p.lay(&[DOOR]);
    for (area, &[x, wide]) in doors.iter().zip(&k.doors) {
        let [z0, z1] = area[1];
        let half = wide * 0.5;
        let n = if wide > 12.0 { 4 } else { 2 };
        // sunk panels of narrow boards between the rails
        let rail = c.z(23.6);
        let room = (wide - 1.6) / n as f32;
        for i in 0..n {
            let at = x - half + 0.8 + room * (i as f32 + 0.5);
            for [low, high] in [[z0 + 1.6, z0 + 3.4 + (rail - z0) * 0.32], [z0 + 4.4 + (rail - z0) * 0.32, rail - 0.8]] {
                let panel = [[at - room * 0.5 + 0.4, at + room * 0.5 - 0.4], [low, high]];
                p.raise(&l, panel, -0.28, 0.22);
                p.over(&l, panel, |d, _, a, b| d.light(1.0 - 0.1 * cover(panel, a, b, 0.2)));
            }
        }
        let [w, h] = pane(wide);
        let z = c.z(PANE_Z);
        let (glass, frame) = (around(x, z, w, h), around(x, z, w + 1.1, h + 1.1));
        p.over(&l, frame, |d, s, a, b| {
            if cover(frame, a, b, 0.1) > 0.5 {
                let high = d.high;
                d.painted(s, VARNISH);
                varnish(d, s);
                d.high = high + 0.25;
            }
            d.mix([18, 20, 22], cover(glass, a, b, 0.1));
        });
        // beside the glass of a wide door boards go on up
        if wide > 12.0 {
            for t in [-1.0, 1.0] {
                p.raise(&l, around(x + t * (half + w * 0.5) * 0.5, z, half - w * 0.5 - 1.6, h + 0.6), -0.28, 0.22);
            }
        }
        // a handle, and an iron strip against feet and trunks
        let handle = around(x + half - 1.0, c.z(22.6) - 1.0, 0.45, 2.4);
        let kick = [[x - half, x + half], [z0, z0 + 1.0]];
        for (place, high) in [(handle, 0.35), (kick, 0.08)] {
            p.over(&l, place, |d, s, a, b| {
                if cover(place, a, b, 0.1) > 0.5 {
                    d.cast(s);
                    d.high += high;
                }
            });
        }
        p.runs(&l, [[x - half, x + half], [z0, c.z(25.0)]], GRIME, 0.3, x);
        p.over(&l, [[x - half, x + half], [z1 - 1.2, z1]], |d, _, _, b| d.light(1.0 - 0.35 * ramp(b, z1 - 1.2, z1)));
    }
}

/// What one sees in a window at `a` to the right and `b` down.
fn view(k: usize, a: f32, b: f32, full: bool) -> Light {
    if k == LIGHTS {
        return deck_light(a, b, full);
    }
    let c = match k {
        WIDE | NARROW | AFT => baggage(k, a, b, full),
        _ => sorting(k, a, b, full, WINDOW[0] / WINDOW[1]),
    };
    let wide = GLASS.panes[k][2] / GLASS.panes[k][3];
    let edge = (a.min(1.0 - a) * wide).min(b).min(1.0 - b);
    let c = c.map(|v| v * (0.6 + 0.4 * ramp(edge, 0.0, 0.05)));
    let wood = if full { [104.0, 62.0, 32.0] } else { [70.0, 45.0, 27.0] };
    // two sashes, or bars that part the glass of a door
    let bar = match k {
        WIDE => ramp(((a * 3.0).fract() - 0.5).abs(), 0.455, 0.475).max(ramp((b - 0.3).abs(), 0.022, 0.014)),
        NARROW => ramp((a - 0.5).abs(), 0.022, 0.012).max(ramp((b - 0.5).abs(), 0.022, 0.012)),
        _ => ramp((b - 0.5).abs(), 0.024, 0.014),
    };
    let mut c = mix(c, wood, bar);
    if k == WIDE {
        // a round head
        let over = (((a - 0.5) * 2.0).abs().powf(2.4) * 0.26 - b) / 0.02;
        c = mix(c, wood, ramp(over, -0.5, 0.5));
    }
    sky(c, a, b, full)
}

/// Letters in their pigeonholes, and in some windows the clerk before them. `wide` is the width of the
/// window for a height of 1.
pub fn sorting(k: usize, a: f32, b: f32, full: bool, wide: f32) -> Light {
    let (u, v) = (a * 4.0 + 0.4 * k as f32, b * 6.5);
    let (x, y) = (u.fract(), v.fract());
    let glow = 1.12 - ((a - 0.5) * 0.7).hypot(b - 0.2) * 0.6;
    let some = NOISE.pick(u as usize * 3 + k * 7, v as usize);
    let soft = |from: f32, to: f32, v: f32| ramp(v, from, to);
    // boards between them, dark holes, a bundle of paper in many
    let board = 1.0 - soft(0.05, 0.11, x.min(1.0 - x)) * soft(0.05, 0.11, y.min(1.0 - y));
    let paper = soft(0.92 - 0.55 * some, 1.0 - 0.55 * some, y) * soft(0.1, 0.2, x) * soft(0.95 - 0.25 * some, 0.85 - 0.25 * some, x);
    let hole = mix([186.0, 130.0, 70.0], [250.0, 222.0, 166.0], if some > 0.25 { paper } else { 0.0 });
    let mut c = mix(hole, [244.0, 188.0, 112.0], board).map(|v| v * glow);
    if b > 0.76 {
        // bags on the table
        let bag = 0.83 + 0.05 * (a * 8.0 + k as f32 * 2.0).sin();
        c = mix(c, [150.0, 118.0, 74.0].map(|v| v * (1.25 - 0.4 * (a * 8.0 + k as f32 * 2.0 + 1.2).sin().abs())), ramp(b, bag, bag + 0.03));
    }
    if !full {
        c = [c[0] * 0.17, c[1] * 0.2, c[2] * 0.26 + 4.0].map(|v| v * (1.25 - 0.5 * b));
    } else if k % 3 == 1 {
        let (head, way) = (0.125, if k == 1 { 1.0 } else { -1.0 });
        c = rider(c, [(a - 0.5) * wide / head * way, (b - 0.42) / head], Who::Cap, UNIFORM, Pose::Sorts);
    }
    if full && k % 3 == 2 {
        c = mix(c, [255.0, 246.0, 208.0], ramp(((a - 0.4) * wide).hypot(b - 0.12), 0.16, 0.04));
    }
    c
}

/// Trunks and boxes in the light of a lamp.
pub fn baggage(k: usize, a: f32, b: f32, full: bool) -> Light {
    if !full {
        return [24.0, 26.0, 26.0].map(|v| v * (1.3 - 0.6 * b));
    }
    let glow = (1.1 - ((a - 0.5) * 0.9).hypot(b - 0.3)).clamp(0.0, 1.0);
    let mut c = mix([160.0, 104.0, 50.0], [255.0, 222.0, 146.0], glow);
    let dark = [84.0, 52.0, 28.0];
    for (i, (x, w, top)) in [(0.2, 0.17, 0.62), (0.56, 0.14, 0.5), (0.84, 0.12, 0.7)].into_iter().enumerate() {
        let x = if k % 2 == 0 { 1.0 - x } else { x };
        let inside = ramp((a - x).abs(), w + 0.01, w - 0.01) * ramp(b, top - 0.01, top + 0.01);
        c = mix(c, dark.map(|v| v * (1.0 + 0.25 * i as f32)), inside);
        c = mix(c, [170.0, 116.0, 62.0], inside * ramp((b - top - 0.07).abs(), 0.018, 0.008) * 0.6);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    #[test]
    fn it_is_closed_and_its_letters_fit() {
        let raise = Raise { repeat: [21.03, 1.5], band: ([35.6, 35.95], 0.4), roof: ([36.95, 40.4], 0.6) };
        for (length, most) in [(82.4, 3200), (98.0, 3200), (139.5, 4000)] {
            let k = Mail::new(length, raise);
            for m in [shell(&k), leaves(&k)] {
                assert_eq!(closed(&m), Ok(()), "{length}");
            }
            for (text, _, high) in k.lines() {
                assert!(crate::car_room::long(text, *high, 0.95) < k.sign[1] - 0.6, "{length}: {text}");
            }
            let built = build(length, raise);
            // the glass of the big doors goes with them
            let [_, windows, doors, dark] = &built.meshes[..] else { panic!("four meshes") };
            assert_eq!(windows.triangles.len() - dark.triangles.len(), k.doors.len() * 4);
            assert!(!doors.triangles.is_empty());
            let drawn: usize = built.meshes.iter().map(|m| m.triangles.len()).sum();
            assert!(drawn < most, "{length}: {drawn} triangles");
        }
    }
}
