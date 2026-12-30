//! The mail and baggage car of riveted steel that goes with `heavy_coach`: wide doors that slide into the
//! wall over iron sills, a narrower one with an arm that catches the bags, and a few windows where the
//! letters are sorted.
use crate::bake::shapes::{bar, block, bogies, grab, rods};
use crate::bake::stuff::{GRIME, NOISE, RUST, ramp};
use crate::bake::{Area, Built, Canvas, Plan, Share, Wear, alike, around, bake, cover, mark};
use crate::car_glass::Sheet;
use crate::car_room::{self, Room};
use crate::heavy_coach::{
    BRONZE, Coach, DEEP, END, FLOOR, FLOOR_Z, IRON, LEAF, PLATE, RAIL, SIDE, UPPER_Y, WALL, base, below, ends, fine, frame, roof,
};
use crate::riders::{Light, mix};
use crate::wagon_model::Mesh;
use crate::wood_mail::sorting;
use macroquad::math::{Vec3, vec3};

/// The belt and the frames of the doors, in a light colour.
const LIGHT_TRIM: u8 = 20;
const DOOR: u8 = 21;
const SIGN: u8 = 22;

const WINDOW: [f32; 2] = [4.8, 7.2];
const WINDOW_Z: f32 = 29.4;
const PANE_Z: f32 = 28.8;
const DOOR_TOP: f32 = 34.6;
const SILL: f32 = 13.3;
const BELT: [f32; 2] = [21.95, 23.45];

/// Both lines and their feet.
const LETTERS: [(&str, f32); 2] = [("UNITED STATES MAIL", 18.2), ("RAILWAY POST OFFICE", 16.1)];

struct Mail {
    car: Coach,
    /// The doors: their middle and width. The narrow one is for the mail.
    doors: Vec<[f32; 2]>,
    /// The middle and the width of the sheet with letters.
    sign: [f32; 2],
    parted: f32,
}

impl Mail {
    fn new(length: f32, rise: f32) -> Self {
        let half = length * 0.5;
        let long = length > 118.0;
        let (lights, windows, vents, doors, sign, parted) = if long {
            (
                vec![-45.6, -22.8, 0.0, 22.8, 45.6],
                vec![23.0, 30.0, 37.0, 44.0, 51.0],
                vec![-57.0, -34.2, -11.4, 11.4, 34.2, 57.0],
                vec![[-46.0, 15.4], [-13.0, 15.4], [10.0, 10.2]],
                [37.0, 30.0],
                -1.5,
            )
        } else {
            (
                vec![-23.5, 0.0, 23.5],
                vec![11.5, 18.5, 25.5, 32.5],
                vec![-35.25, -11.75, 11.75, 35.25],
                vec![[-26.5, 15.4], [-1.5, 10.2]],
                [22.0, 25.0],
                -13.0,
            )
        };
        Self { car: Coach { half, body: half - 3.2, rise, door_x: half - 8.0, pairs: lights, windows, vents }, doors, sign, parted }
    }

    fn window(&self, x: f32) -> Area {
        around(x, self.car.z(WINDOW_Z), WINDOW[0] + 0.7, WINDOW[1] + 0.7)
    }

    fn openings(&self) -> Vec<Area> {
        self.doors.iter().map(|&[x, wide]| [[x - wide * 0.5, x + wide * 0.5], [SILL, self.car.z(DOOR_TOP)]]).collect()
    }

    fn room(&self) -> Room {
        let c = &self.car;
        Room { long: c.body - 0.6, wide: SIDE - DEEP, floor: [SILL, FLOOR_Z], top: [c.z(36.4), c.z(37.4)], parted: self.parted }
    }

    /// The parts of the wall between the doors.
    fn between(&self) -> Vec<[f32; 2]> {
        let mut from = -self.car.body;
        let mut out = Vec::new();
        for [[x0, x1], _] in self.openings() {
            out.push([from, x0 - 0.75]);
            from = x1 + 0.75;
        }
        out.push([from, self.car.body]);
        out
    }
}

fn shell(k: &Mail) -> Mesh {
    let mut mesh = Mesh::default();
    let (m, c) = (&mut mesh, &k.car);
    let eave = c.z(37.4);
    car_room::build(m, &k.room(), c.body, mark(END), mark(FLOOR));
    let windows: Vec<Area> = c.windows.iter().map(|&x| k.window(x)).collect();
    let doors = k.openings();
    let holes: Vec<Area> = windows.iter().chain(&doors).copied().collect();
    for s in [-1.0, 1.0] {
        car_room::wall(m, s, [SIDE, DEEP], [[-c.body, c.body], [FLOOR_Z, eave]], &holes, [mark(WALL), mark(END)]);
        for [[x0, x1], [z0, z1]] in &windows {
            let at = vec3((x0 + x1) * 0.5, s * (SIDE - DEEP - 0.1), (z0 + z1) * 0.5);
            block(m, at, vec3(x1 - x0 + 0.2, 0.4, z1 - z0 + 0.2), alike(LEAF));
            // (in the wall one looks at the lining)
            let deep = s * (SIDE - DEEP * 0.5 - 0.02);
            for t in [-1.0, 1.0] {
                let at = vec3(at.x + t * (x1 - x0) * 0.5, deep, at.z);
                block(m, at, vec3(0.2, DEEP + 0.06, z1 - z0 + 0.2), alike(LEAF));
                block(m, vec3(at.x - t * (x1 - x0) * 0.5, deep, at.z + t * (z1 - z0) * 0.5), vec3(x1 - x0, DEEP + 0.06, 0.2), alike(LEAF));
            }
        }
        for &[[x0, x1], [z0, z1]] in &doors {
            let (x, wide) = ((x0 + x1) * 0.5, x1 - x0);
            let deep = DEEP + 0.32;
            let y = s * (SIDE + 0.3 - deep * 0.5);
            // (not quite alike: of one the right side is seen, of the other the left)
            for t in [-1.0, 1.0] {
                block(
                    m,
                    vec3(x + t * (wide * 0.5 + 0.33), y, (SILL + z1) * 0.5),
                    vec3(0.96 + 0.02 * t, deep, z1 - SILL),
                    alike(LIGHT_TRIM),
                );
            }
            block(m, vec3(x, y, z1 + 0.25), vec3(wide + 1.6, deep, 0.8), alike(LIGHT_TRIM));
            // a sill of ribbed iron that comes out over the frame
            block(m, vec3(x, s * (SIDE - 0.1), z0 - 0.3), vec3(wide + 1.4, 1.9, 0.65), alike(PLATE));
        }
        for [x0, x1] in k.between() {
            let z = |v: f32| c.z(v);
            bar(m, vec3(x0, s * SIDE, z(22.7)), vec3(x1, s * SIDE, z(22.7)), Vec3::Z, [0.56, BELT[1] - BELT[0]], mark(LIGHT_TRIM));
        }
        // a sheet of its own for the letters, a hair wider on one side: each side is painted by itself
        block(m, vec3(k.sign[0], s * (SIDE - 0.14), 17.9), vec3(k.sign[1] + 0.02 * s, 0.4, 6.2), mark(SIGN));
        arm(m, k, s);
        for x in [-c.body + 1.8, c.body - 1.8] {
            stirrup(m, x, s, 1.5);
            grab(m, vec3(x, s * SIDE, c.z(22.4)), Vec3::Z, Vec3::Y * s, [12.0, 0.95], 0.18, alike(RAIL));
        }
    }
    roof(m, c);
    below(m, c);
    ends(m, c);
    mesh
}

/// A step of bent iron.
fn stirrup(m: &mut Mesh, x: f32, s: f32, half: f32) {
    let at = |x1: f32, z: f32| vec3(x + x1, s * (SIDE - 0.6), z);
    rods(m, &[at(-half, 12.0), at(-half - 0.4, 7.8), at(half + 0.4, 7.8), at(half, 12.0)], 0.28, alike(RAIL));
}

/// What belongs to the narrow door: rails to hold on to and the arm that takes a bag from its post.
fn arm(m: &mut Mesh, k: &Mail, s: f32) {
    let Some(&[x, wide]) = k.doors.last() else { return };
    let (z, half) = (k.car.z(24.0), wide * 0.5 + 0.4);
    for t in [-1.0, 1.0] {
        grab(m, vec3(x + t * (half + 1.0), s * SIDE, z - 3.6), Vec3::Z, Vec3::Y * s, [9.0, 1.1], 0.18, alike(RAIL));
        block(m, vec3(x + t * half, s * (SIDE + 0.9), z + 0.8), vec3(0.8, 1.5, 1.0), alike(IRON));
    }
    let at = |x1: f32, y: f32, z1: f32| vec3(x + x1, s * (SIDE + y), z + z1);
    let bent = [at(-half, 1.2, 0.8), at(half - 1.8, 1.2, 0.8), at(half - 0.6, 1.25, 1.8), at(half + 0.6, 1.3, 4.6)];
    rods(m, &bent, 0.3, alike(RAIL));
    stirrup(m, x, s, 2.2);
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
        [0.0, 0.0, 92.0, 138.0],
        [96.0, 0.0, 92.0, 138.0],
        [192.0, 0.0, 92.0, 138.0],
        [288.0, 0.0, 92.0, 138.0],
        [384.0, 0.0, 92.0, 138.0],
        // two of a wide door, that of the narrow one and of the end, and those under the roof
        [480.0, 0.0, 105.0, 138.0],
        [589.0, 0.0, 105.0, 138.0],
        [698.0, 0.0, 109.0, 138.0],
        [811.0, 0.0, 78.0, 138.0],
        [0.0, 150.0, 640.0, 105.0],
    ],
};
const WIDE: usize = 5;
const NARROW: usize = 7;
const AFT: usize = 8;
const LIGHTS: usize = 9;

/// The panes of a door: how far from its middle, how wide and high, and which.
fn panes(wide: f32) -> Vec<(f32, [f32; 2], usize)> {
    if wide > 12.0 { vec![(-3.0, [4.4, 5.8], WIDE), (3.0, [4.4, 5.8], WIDE + 1)] } else { vec![(0.0, [4.6, 5.8], NARROW)] }
}

/// The glass, and the same without that of the big doors.
fn glass(k: &Mail) -> [Mesh; 2] {
    let c = &k.car;
    let mut m = Mesh::default();
    for (i, &x) in c.windows.iter().enumerate() {
        for (s, pane) in [(-1.0, i % 5), (1.0, (i * 2 + 3) % 5)] {
            GLASS.side(&mut m, s, [x, SIDE - DEEP + 0.14, c.z(WINDOW_Z)], WINDOW, pane);
        }
    }
    for &x in &c.pairs {
        for s in [-1.0, 1.0] {
            GLASS.side(&mut m, s, [x, UPPER_Y + 0.12, c.z(43.7)], [14.8, 2.0], LIGHTS);
        }
    }
    GLASS.ends(&mut m, c.body + 0.14, c.z(29.4), [4.6, 8.2], AFT);
    let fixed = m.triangles.len();
    for &[x, wide] in &k.doors {
        for (off, size, pane) in panes(wide) {
            for s in [-1.0, 1.0] {
                GLASS.side(&mut m, s, [x + off, SIDE - DEEP + 0.56, c.z(PANE_Z)], size, pane);
            }
        }
    }
    let mut dark = m.clone();
    dark.triangles.truncate(fixed);
    [m, dark]
}

/// A mail car of this length between the couplings, `rise` higher than the lowest one: itself, its glass,
/// that of an empty car and its doors, and the pictures of the glass, dark and lit.
pub fn build(length: f32, rise: f32) -> Built {
    let k = Mail::new(length, rise);
    let (mut shell, mut leaves, mut backs) = (shell(&k), leaves(&k), car_room::backs(&k.room(), &k.openings()));
    let pin = k.car.pin();
    let plan = Plan {
        size: [2048, 1024],
        share: Share::Mirrored,
        most: 11.0,
        fine: &|part| match part {
            car_room::LINING.. => 0.5,
            SIGN => 1.6,
            _ => fine(part),
        },
        also: &[&bogies([pin, -pin])],
        loose: 1,
    };
    let baked = bake(&mut [&mut shell, &mut leaves, &mut backs], &plan, |p| paint(p, &k));
    let [windows, dark] = glass(&k);
    car_room::join(&mut shell, backs);
    Built { meshes: vec![shell, windows, leaves, dark], baked, more: GLASS.pictures(view) }
}

fn paint(p: &mut Canvas, k: &Mail) {
    let c = &k.car;
    base(p, c);
    let doors = k.openings();
    car_room::paint(p, &k.room(), &doors, [146, 146, 122], true);
    if [LIGHT_TRIM, SIGN, DOOR].contains(&p.part()) {
        p.wear = Wear { grime: 0.6, dust: 0.45, rain: 0.4, edges: if p.part() == SIGN { 0.0 } else { 0.4 }, rust: 0.25, ..Wear::default() };
    }
    p.all(&[LIGHT_TRIM], |d, s| {
        d.second(s);
        d.mirror *= 0.6;
    });
    p.all(&[SIGN, DOOR], |d, s| d.paint(s));
    p.all(&[PLATE], |d, s| {
        // ribs for the feet
        let [a, b] = s.flat;
        let rib = ((a + b) * 4.0).sin().max(0.0) * ((a - b) * 4.0).sin().max(0.0);
        d.high += 0.12 * rib;
        d.light(1.15 + 0.4 * rib);
    });
    side(p, k, &doors);
    trim(p, k);
    sign(p, k);
    for (area, &[x, wide]) in doors.iter().zip(&k.doors) {
        leaf(p, c, *area, x, wide);
    }
}

/// The sheets of the wall with a row of rivets on each rib behind them.
fn side(p: &mut Canvas, k: &Mail, doors: &[Area]) {
    let c = &k.car;
    let w = p.lay(&[WALL]);
    let board = c.z(35.75);
    let windows: Vec<Area> = c.windows.iter().map(|&x| k.window(x)).collect();
    let near = |h: &Area, x: f32, by: f32| x > h[0][0] - by && x < h[0][1] + by;
    let step = 7.0;
    let n = (c.body / step) as i32;
    let ribs: Vec<f32> =
        (-n..=n).map(|i| i as f32 * step + 1.0).filter(|&x| x.abs() < c.body - 1.5 && !doors.iter().any(|h| near(h, x, 2.0))).collect();
    p.over(&w, [[-c.body, c.body], [FLOOR_Z, c.z(38.0)]], |d, _, a, b| {
        let i = ribs.iter().filter(|&&v| v < a).count();
        d.light(1.0 + 0.07 * (NOISE.pick(i / 2 * 7 + 3, usize::from(b > c.z(22.0))) - 0.5));
        // each a little hollow between the ribs
        let off = ribs.iter().map(|v| (v - a).abs()).fold(f32::MAX, f32::min);
        d.high -= 0.1 * ramp(off, 0.5, 3.0) * ramp((b - 14.0).min(board - b), 0.0, 3.0);
    });
    for (i, &x) in ribs.iter().enumerate() {
        if !k.sign_covers(x) {
            p.rivets(&w, [x, 15.2], [x, c.z(BELT[0]) - 0.9], 1.35, 0.165);
        }
        if !windows.iter().any(|h| near(h, x, 1.1)) {
            p.rivets(&w, [x, c.z(BELT[1]) + 0.9], [x, board - 0.8], 1.35, 0.165);
            if i % 2 == 0 {
                p.joint(&w, [x + 0.7, c.z(BELT[1])], [x + 0.7, board], 0.13);
            }
        }
    }
    p.joint(&w, [-c.body, board], [c.body, board], 0.14);
    for (z, apart) in [(12.75, 1.2), (13.75, 2.4), (board + 0.45, 1.8)] {
        let n = (c.body * 2.0 / apart) as i32;
        for i in 1..n {
            let x = -c.body + i as f32 * apart;
            if !doors.iter().any(|h| near(h, x, 1.6) && z < h[1][1] + 1.0) {
                p.rivets(&w, [x, z], [x, z], 1.0, 0.16);
            }
        }
    }
    for h in &windows {
        frame(p, &w, *h, c.z(BELT[0]));
    }
    // angles beside the doors
    for &[[x0, x1], [_, z1]] in doors {
        for x in [x0 - 1.35, x1 + 1.35] {
            p.rivets(&w, [x, 14.4], [x, z1 + 0.6], 1.2, 0.18);
        }
        // scraped where things are pushed in
        for x in [x0 - 2.2, x1 + 2.2] {
            p.over(&w, around(x, 16.2, 4.0, 4.6), |d, _, a, b| {
                let much = ramp((a - x).hypot((b - 16.2) * 0.8), 2.0, 0.6) * ramp(NOISE.rough(a * 1.3, b * 1.1), 0.52, 0.62);
                d.mix([112, 100, 86], 0.5 * much);
                d.dull(0.6 * much);
            });
        }
    }
    let low = c.z(BELT[0]);
    p.over(&w, [[-c.body, c.body], [low - 0.8, low]], |d, _, _, b| d.light(1.0 - 0.3 * ramp(b, low - 0.8, low)));
    p.runs(&w, [[-c.body, c.body], [c.z(24.0), c.z(37.2)]], GRIME, 0.2, 5.0);
    p.runs(&w, [[-c.body, c.body], [13.0, low]], GRIME, 0.16, 15.0);
    p.runs(&w, [[-c.body, c.body], [12.0, 17.5]], RUST, 0.12, 33.0);
}

/// Two rows of rivets in the belt, one in each frame.
fn trim(p: &mut Canvas, k: &Mail) {
    let c = &k.car;
    let t = p.lay(&[LIGHT_TRIM]);
    for [x0, x1] in k.between() {
        for (z, from) in [(22.33, 0.4), (23.07, 0.95)] {
            p.rivets(&t, [x0 + from, c.z(z)], [x1 - from, c.z(z)], 1.1, 0.15);
        }
    }
    for [[x0, x1], [z0, z1]] in k.openings() {
        for x in [x0 - 0.35, x1 + 0.35] {
            p.rivets(&t, [x, z0 + 0.6], [x, z1 - 0.6], 1.3, 0.14);
        }
    }
}

impl Mail {
    /// How high the letters are.
    fn letters(&self) -> f32 {
        if self.sign[1] > 27.0 { 1.55 } else { 1.3 }
    }

    fn sign_covers(&self, x: f32) -> bool {
        (x - self.sign[0]).abs() < self.sign[1] * 0.5 + 0.4
    }
}

fn sign(p: &mut Canvas, k: &Mail) {
    // to the right as one reads it, from its middle
    let [mid, wide] = k.sign;
    let l = p.lay_by(&[SIGN], |s| [s.flat[0] + if s.n.y > 0.0 { mid } else { -mid }, s.at.z]);
    for z in [15.2, 20.6] {
        p.rivets(&l, [0.5 - wide * 0.5, z], [wide * 0.5 - 0.5, z], 1.25, 0.17);
    }
    for (text, z) in LETTERS {
        let high = k.letters();
        let from = car_room::long(text, high, 1.0) * -0.5;
        p.write_by(&l, [from, z], high, 1.0, text, |d, much| d.mix_second(much * 0.9));
    }
}

/// A door of steel: glass above, a smooth sheet below, a lock.
fn leaf(p: &mut Canvas, c: &Coach, [_, [z0, z1]]: Area, x: f32, wide: f32) {
    let l = p.lay(&[DOOR]);
    let half = wide * 0.5;
    let all = [[x - half, x + half], [z0, z1]];
    p.over(&l, all, |d, _, a, b| {
        d.light(0.9 - 0.3 * ramp(b, z1 - 1.4, z1) - 0.12 * ramp((a - x).abs(), half - 1.2, half));
    });
    let rail = c.z(24.6);
    p.raise(&l, [[x - half + 1.1, x + half - 1.1], [z0 + 1.4, rail]], -0.2, 0.3);
    if wide > 12.0 {
        p.joint(&l, [x, z0], [x, z1], 0.2);
        for t in [-0.7, 0.7] {
            p.rivets(&l, [x + t, z0 + 1.0], [x + t, z1 - 1.0], 1.5, 0.14);
        }
    }
    for (off, [w, h], _) in panes(wide) {
        let z = c.z(PANE_Z);
        let (glass, frame) = (around(x + off, z, w, h), around(x + off, z, w + 0.9, h + 0.9));
        p.over(&l, frame, |d, s, a, b| {
            if cover(frame, a, b, 0.1) > 0.5 {
                let high = d.high;
                d.painted(s, BRONZE);
                d.high = high + 0.22;
            }
            d.mix([18, 20, 22], cover(glass, a, b, 0.1));
        });
        p.runs(&l, [[x + off - w * 0.5, x + off + w * 0.5], [z0 + 2.0, z - h * 0.5 - 0.4]], GRIME, 0.35, x);
    }
    let lock = around(x - half + 1.0, c.z(22.4) - 1.0, 0.6, 1.9);
    let kick = [[x - half, x + half], [z0, z0 + 0.9]];
    for (place, high) in [(lock, 0.35), (kick, 0.06)] {
        p.over(&l, place, |d, s, a, b| {
            if cover(place, a, b, 0.1) > 0.5 {
                d.cast(s);
                d.high += high;
            }
        });
    }
}

/// What one sees in a window at `a` to the right and `b` down.
fn view(k: usize, a: f32, b: f32, full: bool) -> Light {
    if k == LIGHTS {
        return crate::heavy_coach::upper_light(a, b, full);
    }
    let wide = GLASS.panes[k][2] / GLASS.panes[k][3];
    let c = if k < WIDE { sorting(k, a, b, full, WINDOW[0] / WINDOW[1]) } else { crate::wood_mail::baggage(k, a, b, full) };
    let edge = (a.min(1.0 - a) * wide).min(b).min(1.0 - b);
    let c = c.map(|v| v * (0.6 + 0.4 * ramp(edge, 0.0, 0.05)));
    let cross = ramp((a - 0.5).abs(), 0.026, 0.014).max(ramp((b - 0.5).abs(), 0.02, 0.011));
    let bar = if k < WIDE {
        ramp((b - 0.34).abs(), 0.022, 0.013)
    } else if k == AFT {
        0.0
    } else {
        cross
    };
    let c = mix(c, if full { [92.0, 72.0, 44.0] } else { [48.0, 44.0, 36.0] }, bar);
    crate::wood_car::sky(c, a, b, full)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    #[test]
    fn it_is_closed_and_its_letters_fit() {
        for (length, rise, most) in [(98.3, 1.65, 3900), (139.5, 0.0, 4700)] {
            let k = Mail::new(length, rise);
            for m in [shell(&k), leaves(&k)] {
                assert_eq!(closed(&m), Ok(()), "{length}");
            }
            for (text, _) in LETTERS {
                assert!(crate::car_room::long(text, k.letters(), 1.0) < k.sign[1] - 0.6, "{length}: {text}");
            }
            let built = build(length, rise);
            let [_, windows, doors, dark] = &built.meshes[..] else { panic!("four meshes") };
            assert!(windows.triangles.len() > dark.triangles.len() && !doors.triangles.is_empty());
            let drawn: usize = built.meshes.iter().map(|m| m.triangles.len()).sum();
            assert!(drawn < most, "{length}: {drawn} triangles");
        }
    }
}
