//! The American refrigerator car of riveted steel for food, 1935 to 1960, after one of
//! 1957: a smooth door that slides, pressed ends, and four hatches for ice on the roof. X runs along
//! the car, Z up from the rails; 13 units are a metre.
use crate::bake::shapes::{bar, block, bogies, grab, ladder, plate, rods, wheel};
use crate::bake::stuff::{GRIME, NOISE, RUST, ramp};
use crate::bake::{Built, Canvas, Plan, Share, Wear, alike, bake, cover, mark};
use crate::boxcar::*;
use crate::goods_parts::{self as parts, LETTERS, ROD, cards, chalk, dent, grating, ink, pin, rib, sheet};
use crate::wagon_model::Mesh;
use macroquad::math::{Vec3, vec3};

/// Ladders and grab irons, painted over with the car.
const LADDER: u8 = 14;
/// Black: sills and posts of the ends.
const BLACK: u8 = 15;
/// The black board with the dates of the last repairs.
const DATES: u8 = 17;

fn body(c: &Boxcar, height: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    c.shell(m, 0.5, 0.8);
    c.walk(m, height, 2);
    c.rails(m, 1.7);
    c.steps(m);
    parts::frame(m, c.half, c.x + 0.4, c.y, FLOOR);
    c.ribs(m);
    c.plugs(m);
    let pin = pin(c.half);
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(x, s * (c.y + y), z);
        // the side sill, with a tab where a cross beam or a bogie's beam meets it
        for t in [-1.0, 1.0] {
            for (from, to) in [(pin - 9.6, pin - 17.6), (c.x - 0.2, c.x - 9.0)] {
                let z = [FLOOR + 0.1, FLOOR - 2.0];
                let tab =
                    [at(t * from, -0.4, z[0]), at(t * to, -0.4, z[0]), at(t * (to + 1.6), -0.4, z[1]), at(t * (from - 1.6), -0.4, z[1])];
                plate(m, &tab, Vec3::Y * s * 0.7, mark(TRIM), mark(TRIM));
            }
        }
        bar(m, at(-c.x, 0.2, FLOOR + 0.4), at(c.x, 0.2, FLOOR + 0.4), Vec3::Z, [0.7, 1.6], mark(TRIM));
        // an angle under the roof
        for (a, b) in [(-c.x, -c.door - 1.4), (c.rail_end(), c.x)] {
            bar(m, at(a, 0.1, c.eave - 0.8), at(b, 0.1, c.eave - 0.8), Vec3::Z, [0.6, 1.5], mark(TRIM));
        }
        // the sheets of the door's frame
        for x in [-c.door - 2.2, c.door + 2.2] {
            bar(m, at(x, 0.05, FLOOR + 1.0), at(x, 0.05, c.head), Vec3::Y, [0.9, 0.5], mark(TRIM));
        }
        end(m, c, s);
        block(m, vec3(card(c), s * (c.y + 0.2), 20.6), vec3(4.4, 0.5, 3.2), mark(CARD));
        block(m, at(c.x - 13.6, 0.1, FLOOR + 5.2), vec3(9.6, 0.4, 4.2), mark(DATES));
        // a step below the door
        let step = |x: f32, z: f32| at(x, -0.1, z);
        rods(m, &[step(-6.2, FLOOR), step(-6.0, 5.8), step(0.6, 5.8), step(0.8, FLOOR)], 0.34, alike(LADDER));
        rods(m, &[step(-6.1, 8.6), step(0.7, 8.6)], 0.28, alike(LADDER));
    }
    // the brake: gear case, wheel and a grating to stand on
    let y = 7.4;
    block(m, vec3(c.x + 2.0, y, c.eave - 13.2), vec3(3.6, 8.0, 0.5), mark(WALK));
    for t in [-3.0, 3.0] {
        rods(m, &[vec3(c.x, y + t, c.eave - 16.4), vec3(c.x + 3.4, y + t, c.eave - 13.4)], 0.26, alike(ROD));
    }
    block(m, vec3(c.x + 1.3, y, c.eave - 5.4), vec3(1.8, 3.0, 4.4), mark(FITTING));
    wheel(m, vec3(c.x + 2.6, y, c.eave - 5.0), Vec3::X, 3.2, mark(ROD));
    rods(m, &[vec3(c.x + 1.6, y, c.eave - 7.4), vec3(c.x + 1.6, y, 11.0)], 0.28, alike(ROD));
    mesh
}

/// A pressed end between its posts, ladders and grab irons.
fn end(m: &mut Mesh, c: &Boxcar, s: f32) {
    block(m, vec3(s * (c.x + 0.6), 0.0, FLOOR + 0.2), vec3(1.2, c.y * 2.0 + 0.4, 2.8), mark(BLACK));
    let part = if s > 0.0 { ENDS[0] } else { ENDS[1] };
    let step = (c.eave - FLOOR - 4.0) / 6.0;
    for k in 0..6 {
        let z = FLOOR + 3.2 + (k as f32 + 0.5) * step;
        rib(m, vec3(s * c.x, 0.0, z), Vec3::Y, Vec3::X * s, [c.y * 2.0 - 2.4, step * 0.8, 1.15], mark(part));
    }
    for t in [-1.0, 1.0] {
        block(m, vec3(s * (c.x - 0.1), t * (c.y - 0.1), (FLOOR + c.eave) * 0.5), vec3(1.4, 1.0, c.eave - FLOOR - 0.6), mark(BLACK));
    }
    let high = c.eave - FLOOR - 2.6;
    ladder(m, vec3(-s * (c.x - 3.4), s * c.y, FLOOR + 1.2), Vec3::Y * s, [4.4, high], 7, alike(LADDER));
    ladder(m, vec3(s * (c.x + 0.9), -s * (c.y - 3.6), FLOOR + 1.2), Vec3::X * s, [4.4, high], 7, alike(LADDER));
    for z in [16.4, 21.4] {
        grab(m, vec3(s * (c.x - 3.4), s * c.y, z), Vec3::X, Vec3::Y * s, [4.4, 1.0], 0.2, alike(LADDER));
    }
    grab(m, vec3(s * (c.x + 0.9), s * (c.y - 3.6), 18.4), Vec3::Y, Vec3::X * s, [4.4, 1.0], 0.2, alike(LADDER));
}

fn card(c: &Boxcar) -> f32 {
    -c.door - 5.8
}

/// Where the sheets of a side meet, right of the door.
fn seams(c: &Boxcar) -> Vec<f32> {
    let from = c.door + 2.2;
    let n = ((c.x - from) / 7.4).round();
    (1..n as i32).map(|k| from + (c.x - from) * k as f32 / n).collect()
}

/// Smooth doors that are pressed into their frame by cranks on three upright pipes.
fn doors(c: &Boxcar) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let (d, z0, z1) = (c.door + 0.2, c.sill - 0.3, c.head + 0.7);
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(x, s * (c.y + y), z);
        plate(
            m,
            &[at(-d, 0.25, z0), at(d, 0.25, z0), at(d, 0.25, z1), at(-d, 0.25, z1)],
            Vec3::Y * s * 0.5,
            mark(DOORS[usize::from(s > 0.0)]),
            mark(DOOR_TRIM),
        );
        block(m, at(0.0, 0.18, (z0 + z1) * 0.5), vec3(d * 2.0 - 0.1, 0.24, z1 - z0 - 0.1), mark(DOOR_BACK));
        for (x, part) in [(-d + 0.45, DOOR_TRIM), (d - 0.45, DOOR_FRONT)] {
            bar(m, at(x, 0.85, z0), at(x, 0.85, z1), Vec3::Y, [0.9, 0.5], mark(part));
        }
        for z in [z0 + 0.5, z1 - 0.6] {
            bar(m, at(0.9 - d, 0.8, z), at(d - 0.9, 0.8, z), Vec3::Z, [0.45, 1.0], mark(DOOR_TRIM));
        }
        for x in [-7.4, 1.0, 5.4] {
            rods(m, &[at(x, 1.4, z0 + 0.4), at(x, 1.4, z1 - 0.8)], 0.34, mark(DOOR_TRIM));
            for z in [z0 + 1.6, 24.8, z1 - 2.4] {
                block(m, at(x, 1.15, z), vec3(1.5, 1.0, 1.1), alike(DOOR_TRIM));
            }
        }
        // levers between the pipes with their joint, rusty from use
        for (a, b) in [([-7.4, 18.6], [-2.6, 21.0]), ([-2.6, 21.0], [1.0, 19.4]), ([1.0, 18.0], [5.4, 20.4])] {
            bar(m, at(a[0], 1.75, a[1]), at(b[0], 1.75, b[1]), Vec3::Z, [0.45, 0.7], mark(FITTING));
        }
        block(m, at(-2.6, 1.7, 20.9), vec3(1.5, 0.8, 1.5), alike(FITTING));
        rods(m, &[at(-2.6, 1.9, 20.9), at(-2.8, 1.95, 23.6)], 0.26, alike(FITTING));
        for x in [-d + 3.0, d - 3.0] {
            block(m, at(x, 1.35, z0 + 0.1), vec3(1.6, 0.5, 1.8), alike(FITTING));
        }
    }
    mesh
}

/// A car of this length between the couplings, `height` up to the grating on its roof. `fish`: it is for
/// that and says so.
pub fn build(length: f32, height: f32, fish: bool) -> Built {
    let c = Boxcar::new(true, length, height);
    let (mut body, mut doors) = (body(&c, height), doors(&c));
    let pin = pin(c.half);
    let fine = |part: u8| match part {
        LADDER | HATCH => 0.7,
        part => crate::boxcar::fine(part),
    };
    let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 12.0, fine: &fine, also: &[&bogies([pin, -pin])], loose: 1 };
    let baked = bake(&mut [&mut body, &mut doors], &plan, |p| paint(p, &c, fish));
    Built { meshes: vec![body, doors], baked, more: Vec::new() }
}

const MIRROR: f32 = 40.0;

fn paint(p: &mut Canvas, c: &Boxcar, fish: bool) {
    p.wear = match p.part() {
        1 | 2 | 10 | 27 => Wear { grime: 0.45, dust: 0.45, reach: 25.0, soot: 0.0, rain: 0.18, edges: 0.4, rust: 0.4, ..Wear::default() },
        3 | 4 | BLACK | GABLE => {
            Wear { grime: 0.6, dust: 0.4, reach: 25.0, soot: 0.2, rain: 0.1, edges: 0.5, rust: 0.4, ..Wear::default() }
        }
        TRIM | DOOR_TRIM | DOOR_FRONT | LADDER | 21 | 22 => {
            Wear { grime: 0.55, dust: 0.3, soot: 0.1, rain: 0.0, edges: 0.6, rust: 0.35, ..Wear::default() }
        }
        ROOF | SEAM | HATCH => Wear { grime: 0.6, dust: 0.0, soot: 0.2, rain: 0.0, edges: 0.3, rust: 0.7, ..Wear::default() },
        ROOM | PLANKS | DOOR_BACK => {
            Wear { grime: 0.4, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.3, rust: 0.0, shade: 0.8, ..Wear::default() }
        }
        CARD | DATES => Wear { grime: 0.3, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.3, rust: 0.0, ..Wear::default() },
        WALK => Wear { grime: 0.5, dust: 0.0, soot: 0.1, rain: 0.0, edges: 0.4, rust: 0.3, ..Wear::default() },
        _ => Wear { grime: 0.5, dust: 0.36, soot: 0.0, rain: 0.1, edges: 0.5, rust: 0.4, ..Wear::default() },
    };
    parts::paint_frame(p);
    p.all(&[TRIM, DOORS[0], DOORS[1], DOOR_TRIM, DOOR_FRONT, EAVES[0], EAVES[1], LADDER], |d, s| sheet(d, s, 0.6, MIRROR));
    // (shut, the door's edge is dark behind the post. Most are seen when it is open)
    if p.mesh() == 1 && p.looks().x.abs() > 0.8 {
        p.wear.shade = 0.3;
    }
    p.all(&[ENDS[0], ENDS[1], BLACK, GABLE], |d, s| {
        d.painted(s, [58, 49, 46]);
        d.mirror = 26.0;
    });
    p.all(&[HATCH], |d, s| {
        d.painted(s, [118, 106, 96]);
        d.mirror = 16.0;
        d.rust(s, 0.7);
    });
    p.all(&[DATES], |d, s| {
        d.painted(s, [42, 41, 43]);
        d.mirror = 12.0;
    });
    p.all(&[FITTING], |d, s| d.iron(s));
    p.all(&[CARD], |d, s| {
        d.painted(s, [58, 54, 50]);
        d.mirror = 0.0;
        d.shine = 20.0;
    });
    p.all(&[WALK], grating);
    c.paint_room(p);
    walls(p, c, fish);
    ends(p, c);
    door(p, c);
    c.paint_roof(p, 0.72, |d, s, own| {
        d.zinc(s);
        d.light(0.84 + 0.16 * own);
        d.mirror = 26.0;
    });
    let sill = p.lay(&[TRIM]);
    p.rivets(&sill, [0.6 - c.x, FLOOR + 0.4], [c.x - 0.6, FLOOR + 0.4], 1.7, 0.19);
    p.rivets(&sill, [0.6 - c.x, c.eave - 0.8], [c.x - 0.6, c.eave - 0.8], 1.7, 0.17);
}

fn walls(p: &mut Canvas, c: &Boxcar, fish: bool) {
    let w = p.lay(&SIDES);
    // the door goes to the front: right on this side, left on the other. What must be read stays clear of it.
    let left = p.part() == SIDES[0];
    let side = if left { 0 } else { 9 };
    let right = seams(c);
    let all: Vec<f32> = right.iter().rev().map(|x| -x).chain(right.iter().copied()).collect();
    let sheet_of = |a: f32| all.iter().filter(|&&x| x < a).count() + side;
    p.all(&SIDES, |d, s| {
        let k = sheet_of(s.flat[0]);
        sheet(d, s, NOISE.pick(k * 5 + 1, 2), MIRROR);
        // each lies over the edge of the next
        d.high += if k % 2 == 0 { 0.1 } else { 0.0 };
    });
    let (low, high) = (FLOOR + 1.6, c.eave - 1.8);
    for &x in &all {
        p.joint(&w, [x + 0.7, low - 0.4], [x + 0.7, high + 0.4], 0.1);
        p.rivets(&w, [x, low], [x, high], 1.25, 0.18);
    }
    for s in [-1.0, 1.0] {
        p.rivets(&w, [s * (c.door + 2.2), low], [s * (c.door + 2.2), high], 1.25, 0.18);
        for by in [0.8, 2.0] {
            p.rivets(&w, [s * (c.x - by), low], [s * (c.x - by), high], 1.25, 0.18);
        }
    }
    p.rivets(&w, [0.6 - c.x, low + 0.1], [c.x - 0.6, low + 0.1], 1.25, 0.18);
    // the load has pushed the sheets out a little, and things have run into them
    for (i, x) in all.windows(2).map(|x| (x[0] + x[1]) * 0.5).filter(|x| x.abs() > c.door + 3.0).enumerate() {
        let r = |n: usize| NOISE.pick(i * 3 + n + side, 11 + n);
        dent(p, &w, [x, 30.0], [3.6, 17.0], 0.35);
        for n in 0..2 {
            let at = [x + 3.0 * (r(n) - 0.5), 17.0 + 24.0 * r(n + 3)];
            dent(p, &w, at, [2.0 + 1.6 * r(n + 6), 1.4 + 1.6 * r(n + 9)], -0.14 - 0.16 * r(n + 12));
        }
    }
    p.runs(&w, [[-c.x, c.x], [c.eave - 18.0, c.eave - 1.4]], GRIME, 0.4, 5.0);
    p.runs(&w, [[-c.x, c.x], [FLOOR + 1.0, FLOOR + 12.0]], GRIME, 0.16, 25.0);
    // where the doors rub along
    let track = if left { [c.door + 2.0, c.rail_end()] } else { [-c.rail_end(), -c.door - 2.0] };
    for (k, z) in [18.4, 27.2, 36.8].into_iter().enumerate() {
        let scratch = [track, [z - 0.5, z + 0.5]];
        p.over(&w, scratch, |d, _, a, b| {
            let on = cover(scratch, a, b, 0.4) * ramp(NOISE.at(a * 0.7 + k as f32 * 9.0, b * 6.0), 0.56, 0.7);
            d.mix([148, 128, 112], 0.4 * on);
        });
    }
    // what must be read stays on the free half, big and small letters stepping down as on the real one
    let from = if left { -c.x + 3.4 } else { c.door + 4.4 };
    let words = [("FRESH", 0.0, c.eave - 9.4), ("FOOD", 7.6, c.eave - 16.6)];
    for (text, by, z) in words.into_iter().filter(|_| !fish) {
        ink(p, &w, [from + by, z], 5.6, 0.92, &text[..1]);
        ink(p, &w, [from + by + 5.0, z], 4.4, 0.92, &text[1..]);
    }
    if fish {
        ink(p, &w, [from, c.eave - 11.0], 6.4, 0.94, "FISH");
        crate::painted_fish::fish(p, &w, [from + 9.2, c.eave - 15.4], 17.0);
    }
    for (k, text) in ["REFRIGERATOR", "IL 33-2  CU FT 2022"].iter().enumerate() {
        ink(p, &w, [from, FLOOR + 12.6 - k as f32 * 2.5], [1.9, 1.3][k], [0.98, 0.9][k], text);
    }
    let from = if left { c.door + 5.4 } else { -c.x + 7.6 };
    let z = c.eave - 13.4;
    ink(p, &w, [from, z], 3.8, 0.94, "48093");
    for line in [z - 1.5, z + 4.9] {
        let line = [[from, from + 16.0], [line, line + 0.34]];
        p.over(&w, line, |d, _, a, b| d.mix_second(0.85 * cover(line, a, b, 0.1)));
    }
    for (k, text) in ["CAPY   81000", "LD LMT 81600", "LT WT  60400"].iter().enumerate() {
        ink(p, &w, [from, z - 4.4 - k as f32 * 2.2], 1.4, 0.9, text);
    }
    let marks: &[([f32; 2], f32, usize)] = if left {
        &[([c.x - 14.0, 22.0], 3.2, 3), ([-c.x + 5.0, 17.4], 2.8, 1)]
    } else {
        &[([-c.x + 9.0, 21.0], 3.4, 5), ([c.door + 7.0, 17.0], 2.8, 4)]
    };
    for &(at, size, sort) in marks {
        chalk(p, &w, at, size, sort);
    }
    let l = p.lay(&[DATES]);
    if let (Some((a, _)), Some((_, high))) = (p.reach(&l, 0), p.reach(&l, 1)) {
        for (k, text) in ["COTS 3-18-35", "RPKD 4-12-35"].iter().enumerate() {
            p.write(&l, [a + 0.9, high - 2.0 - k as f32 * 1.7], 1.0, 0.74, text, LETTERS);
        }
    }
    let l = p.lay(&[CARD]);
    if let (Some((a, b)), Some((low, high))) = (p.reach(&l, 0), p.reach(&l, 1)) {
        cards(p, &l, [[a, b], [low, high]]);
    }
}

fn ends(p: &mut Canvas, c: &Boxcar) {
    // (straight from the front, also over the ribs)
    let e = p.lay_by(&ENDS, |s| [s.at.y * s.at.x.signum(), s.at.z]);
    for y in [-c.y + 1.4, c.y - 1.4] {
        p.rivets(&e, [y, FLOOR + 2.4], [y, c.eave - 0.6], 1.3, 0.18);
    }
    let mid = FLOOR + 3.2 + (c.eave - FLOOR - 4.0) * 0.5;
    p.joint(&e, [-c.y, mid], [c.y, mid], 0.12);
    p.rivets(&e, [2.0 - c.y, mid - 0.4], [c.y - 2.0, mid - 0.4], 1.3, 0.16);
    p.runs(&e, [[-c.y, c.y], [c.eave - 20.0, c.ridge]], [92, 88, 84], 0.2, 9.0);
    p.runs(&e, [[-c.y, c.y], [FLOOR, mid]], RUST, 0.2, 19.0);
}

fn door(p: &mut Canvas, c: &Boxcar) {
    if !p.outside() {
        return;
    }
    let l = p.lay_by(&DOORS, |s| [-s.at.x * s.at.y.signum(), s.at.z]);
    let (low, high) = (c.sill + 1.4, c.head - 0.6);
    for x in [1.4 - c.door, -3.0, c.door - 1.4] {
        p.rivets(&l, [x, low], [x, high], 1.4, 0.18);
    }
    for z in [low, high] {
        p.rivets(&l, [1.6 - c.door, z], [c.door - 1.6, z], 1.4, 0.18);
    }
    // rust and dirt around the levers
    p.over(&l, [[-9.0, 7.0], [c.sill, 25.0]], |d, _, a, b| {
        let near = ramp((b - 19.6).abs(), 4.2, 0.8);
        let grain = NOISE.at(a * 1.7, b * 1.1) * 0.5 + NOISE.at(a * 5.3, b * 4.1) * 0.5;
        d.mix(RUST, 0.6 * ramp(grain + 0.24 * near, 0.76, 0.86));
        d.mix(GRIME, 0.16 * near);
    });
    p.runs(&l, [[-c.door, c.door], [c.sill, c.head]], GRIME, 0.22, 45.0);
    p.runs(&l, [[-c.door, c.door], [c.sill, c.sill + 11.0]], RUST, 0.18, 55.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    #[test]
    fn it_is_closed_and_keeps_to_its_size() {
        for (length, most) in [(98.4, 3400), (118.6, 3600)] {
            let c = Boxcar::new(true, length, 53.0);
            let (m, d) = (body(&c, 53.0), doors(&c));
            assert_eq!((closed(&m), closed(&d)), (Ok(()), Ok(())), "{length}");
            let reach = |m: &Mesh, k: usize| m.positions.iter().map(|p| p[k].abs()).fold(0.0, f32::max);
            assert!((reach(&m, 0) - length * 0.5).abs() < 0.01 && reach(&m, 1) < 19.9);
            // (the hinges of the hatches stand a little over the walk)
            assert!((53.0..53.6).contains(&(reach(&m, 2) + 0.001)), "{}", reach(&m, 2));
            assert!(reach(&d, 0) > c.door && c.door * 3.0 + 1.0 < c.x - 5.0 && reach(&d, 1) < 20.4);
            let drawn: usize = build(length, 53.0, false).meshes.iter().map(|m| m.triangles.len()).sum();
            assert!(drawn < most, "{length}: {drawn} triangles");
        }
    }
}
