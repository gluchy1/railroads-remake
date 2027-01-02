//! The American refrigerator car for food sheathed with narrow upright boards, 1900 to 1935, after one
//! of 1928: ice goes in through four hatches at the ends of its roof. X runs along
//! the car, Z up from the rails.
use crate::bake::shapes::{bar, block, bogies, grab, ladder, plate, rods, wheel};
use crate::bake::stuff::{Boards, GRIME, NOISE, SOOT, chance, ramp};
use crate::bake::{Area, Built, Canvas, Lay, Plan, Share, Wear, alike, around, bake, cover, mark};
use crate::boxcar::*;
use crate::goods_parts::{self as parts, LETTERS, ROD, chalk, chips, ink, nails, pin, width};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

/// Boards under the roof, on the ends and below the door, in the red of the ends.
const RED: u8 = 14;
/// The black beam below the boards.
const SILL: u8 = 15;
const LADDER: u8 = 16;

const BOARD: f32 = 1.25;
const MINERAL: Rgb = [104, 50, 42];

fn body(c: &Boxcar, height: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    c.shell(m, 0.9, 0.9);
    c.ribs(m);
    c.plugs(m);
    c.walk(m, height, 3);
    c.steps(m);
    parts::frame(m, c.half, c.x + 0.4, c.y, FLOOR);
    let high = c.eave - FLOOR - 7.4;
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(x, s * (c.y + y), z);
        // the board under the roof, the ledge below the sheathing, and the beam of steel
        bar(m, at(-c.x, 0.1, c.eave - 0.8), at(c.x, 0.1, c.eave - 0.8), Vec3::Z, [0.8, 1.7], mark(RED));
        for (a, b) in [(-c.x + 0.3, -c.door), (c.door, c.x - 0.3)] {
            bar(m, at(a, 0.3, FLOOR + 0.7), at(b, 0.3, FLOOR + 0.7), Vec3::Z, [0.9, 0.7], mark(TRIM));
        }
        bar(m, at(-c.x, -0.4, FLOOR - 1.2), at(c.x, -0.4, FLOOR - 1.2), Vec3::Z, [0.7, 2.9], mark(SILL));
        bar(m, at(-c.x, -0.1, FLOOR - 2.5), at(c.x, -0.1, FLOOR - 2.5), Vec3::Z, [1.5, 0.35], mark(SILL));
        // the threshold, a step below it
        block(m, at(0.0, 0.05, FLOOR + 1.2), vec3(c.door * 2.0, 0.5, 2.6), mark(RED));
        let step = |x: f32, z: f32| at(x, -0.2, z);
        rods(m, &[step(-4.6, FLOOR - 1.6), step(-4.4, 5.6), step(1.4, 5.6), step(1.6, FLOOR - 1.6)], 0.32, alike(ROD));
        rods(m, &[step(-4.5, 8.2), step(1.5, 8.2)], 0.28, alike(ROD));
        // the end: boards around it and the beam at its foot
        let e = vec3(s * (c.x + 0.15), 0.0, c.eave - 1.0);
        bar(m, e - Vec3::Y * c.y, e + Vec3::Y * c.y, Vec3::Z, [0.7, 1.8], mark(RED));
        block(m, vec3(s * (c.x + 0.75), 0.0, FLOOR + 0.2), vec3(1.5, c.y * 2.0 + 0.6, 3.4), mark(RED));
        for t in [-1.0, 1.0] {
            block(m, vec3(s * (c.x + 0.1), t * (c.y - 0.55), (FLOOR + c.eave) * 0.5), vec3(0.5, 1.2, c.eave - FLOOR), mark(RED));
        }
        ladder(m, vec3(-s * (c.x - 4.4), s * c.y, FLOOR + 1.9), Vec3::Y * s, [5.0, high], 6, alike(LADDER));
        ladder(m, vec3(s * (c.x + 0.1), -s * (c.y - 4.0), FLOOR + 2.4), Vec3::X * s, [5.0, high], 6, alike(LADDER));
        for z in [18.4, 23.6] {
            grab(m, vec3(s * (c.x - 2.6), s * c.y, z), Vec3::X, Vec3::Y * s, [3.2, 1.0], 0.2, alike(ROD));
        }
        grab(m, vec3(s * c.x, s * (c.y - 3.8), 19.4), Vec3::Y, Vec3::X * s, [4.4, 1.0], 0.2, alike(ROD));
    }
    // the brake: a tall staff with its wheel over the roof, a step and the ratchet
    let (x, y) = (c.x + 1.6, 8.4);
    rods(m, &[vec3(x, y, 9.8), vec3(x, y, height + 1.6)], 0.34, alike(ROD));
    for z in [FLOOR + 5.0, c.eave - 4.0] {
        block(m, vec3(c.x + 1.0, y, z), vec3(2.0, 1.0, 0.7), alike(FITTING));
    }
    block(m, vec3(c.x + 1.6, y - 1.0, c.eave - 12.0), vec3(3.0, 6.4, 0.6), mark(WALK));
    wheel(m, vec3(x, y, height + 1.7), Vec3::Z, 2.9, mark(ROD));
    // the pipe of the brake's valve goes up beside it
    rods(m, &[vec3(c.x + 0.4, 5.2, FLOOR), vec3(c.x + 0.4, 5.2, c.eave - 3.0)], 0.22, alike(ROD));
    block(m, vec3(c.x + 0.5, 5.2, c.eave - 2.8), vec3(1.0, 0.9, 1.4), alike(FITTING));
    mesh
}

/// Thick doors of two leaves with a bar between them. The real ones swing, the game slides them.
fn doors(c: &Boxcar) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let (d, z0, z1) = (c.door + 0.2, c.sill - 0.1, c.head + 0.4);
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(x, s * (c.y + y), z);
        plate(
            m,
            &[at(-d, 0.6, z0), at(d, 0.6, z0), at(d, 0.6, z1), at(-d, 0.6, z1)],
            Vec3::Y * s * 0.7,
            mark(DOORS[usize::from(s > 0.0)]),
            mark(DOOR_TRIM),
        );
        block(m, at(0.0, 0.35, (z0 + z1) * 0.5), vec3(d * 2.0 - 0.6, 0.6, z1 - z0 - 0.6), mark(DOOR_BACK));
        // the bar with its cams, guides and handle
        rods(m, &[at(0.0, 1.9, z0 - 0.6), at(0.0, 1.9, z1 + 0.4)], 0.36, mark(FITTING));
        for z in [z0 + 0.6, 24.6, z1 - 0.6] {
            block(m, at(0.0, 1.6, z), vec3(1.7, 0.8, 1.2), alike(FITTING));
        }
        bar(m, at(-3.4, 2.0, 20.4), at(1.4, 2.0, 21.2), Vec3::Z, [0.5, 0.7], alike(FITTING));
        block(m, at(-2.8, 1.7, 20.2), vec3(1.4, 0.9, 1.8), alike(FITTING));
    }
    mesh
}

/// A car of this length between the couplings, `height` up to the boards on its roof. `fish`: it is for
/// that and says so.
pub fn build(length: f32, height: f32, fish: bool) -> Built {
    let c = Boxcar::new(false, length, height);
    let (mut body, mut doors) = (body(&c, height), doors(&c));
    let pin = pin(c.half);
    let fine = |part: u8| match part {
        LADDER | HATCH => 0.7,
        SILL => 0.6,
        part => crate::boxcar::fine(part),
    };
    let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 12.0, fine: &fine, also: &[&bogies([pin, -pin])], loose: 1 };
    let baked = bake(&mut [&mut body, &mut doors], &plan, |p| paint(p, &c, fish));
    Built { meshes: vec![body, doors], baked, more: Vec::new() }
}

fn paint(p: &mut Canvas, c: &Boxcar, fish: bool) {
    let own = Wear::default();
    p.wear = match p.part() {
        1..=4 | 10 | 27 => Wear { grime: 0.16, dust: 0.3, reach: 24.0, soot: 0.0, rain: 0.0, edges: 0.3, rust: 0.12, ..own },
        TRIM | DOOR_TRIM | RED | GABLE | 21 | 22 => Wear { grime: 0.5, dust: 0.3, soot: 0.15, rain: 0.0, edges: 0.5, rust: 0.12, ..own },
        ROOF | SEAM | HATCH => Wear { grime: 0.6, dust: 0.0, soot: 0.25, rain: 0.0, edges: 0.4, rust: 0.4, ..own },
        WALK => Wear { grime: 0.5, dust: 0.0, soot: 0.1, rain: 0.0, edges: 0.4, rust: 0.05, ..own },
        ROOM | PLANKS | DOOR_BACK => Wear { grime: 0.4, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.3, rust: 0.0, shade: 0.8, ..own },
        _ => Wear { grime: 0.5, dust: 0.36, soot: 0.0, rain: 0.1, edges: 0.5, rust: 0.35, ..own },
    };
    parts::paint_frame(p);
    let red = ENDS.contains(&p.part());
    let side = if p.part() == SIDES[1] || p.part() == ENDS[1] { 53.0 } else { 0.0 };
    p.all(&[SIDES[0], SIDES[1], ENDS[0], ENDS[1], DOORS[0], DOORS[1]], |d, s| {
        let mut s = *s;
        s.flat[0] += side * BOARD;
        if red {
            d.painted(&s, MINERAL)
        } else {
            d.paint(&s)
        }
        // thick paint over narrow boards: one sees little more than their joints
        let k = (s.flat[0] / BOARD).floor();
        let own = chance(k, 3.0);
        let joint = ramp((s.flat[0] / BOARD - k - 0.5).abs() * BOARD, BOARD * 0.5 - 0.1, BOARD * 0.5 - 0.02);
        d.light((1.04 + 0.05 * own) * (1.0 - 0.3 * joint));
        d.high += 0.03 * own - 0.05 * joint;
        d.mirror *= 0.45;
        d.shine *= 0.7;
        chips(d, s.flat, BOARD, 0.35 * ramp(s.at.z, FLOOR + 6.0, FLOOR));
    });
    let bars = [TRIM, DOOR_TRIM];
    p.all(&bars, |d, s| {
        d.paint(s);
        d.mirror *= 0.4;
        d.light(1.12);
    });
    p.all(&[RED, GABLE, EAVES[0], EAVES[1], HATCH], |d, s| {
        d.painted(s, MINERAL);
        d.mirror *= 0.5;
    });
    parts::chip_bars(p, &[TRIM, DOOR_TRIM, RED, EAVES[0], EAVES[1]], 0.12);
    p.all(&[FITTING, SILL], |d, s| d.iron(s));
    p.all(&[LADDER], |d, s| d.painted(s, [46, 45, 46]));
    c.paint_roof(p, 0.5, |d, s, own| {
        d.painted(s, MINERAL);
        d.light(0.86 + 0.18 * own);
        d.mirror = 18.0;
    });
    hatches(p, c);
    p.all(&[WALK], |d, s| {
        d.planks(s, Boards { wide: 60.0, upright: false, joint: 0.0 });
        // a board does not reach along the whole car
        if s.at.y.abs() < 3.3 {
            let k = ((s.at.x + s.at.y.round() * 5.0) / 27.0).round();
            let off = (s.at.x + s.at.y.round() * 5.0 - k * 27.0).abs();
            d.light(1.34 + 0.2 * (chance(k, s.at.y.round()) - 0.5));
            d.light(1.0 - 0.6 * ramp(off, 0.24, 0.08));
        } else {
            d.light(1.3);
        }
    });
    c.paint_room(p);
    walls(p, c, fish);
    ends(p, c);
    door(p, c);
    let sill = p.lay(&[SILL]);
    if p.outside() {
        for x in [0.22, 0.46, 0.7, 0.94].into_iter().flat_map(|t| [t * c.x, -t * c.x]) {
            for by in [-1.2, 0.0, 1.2] {
                p.rivets(&sill, [x + by, FLOOR - 0.6], [x + by, FLOOR - 1.7], 1.1, 0.2);
            }
        }
    }
}

/// Boards across the plug of a hatch, wet and stained by the ice.
fn hatches(p: &mut Canvas, _: &Boxcar) {
    p.all(&[HATCH], |d, s| {
        if s.n.z > 0.8 {
            let k = (s.at.x / 2.35).floor();
            let off = (s.at.x / 2.35 - k - 0.5).abs() * 2.35;
            let joint = ramp(off, 1.0, 1.14);
            d.high -= 0.16 * joint;
            d.light((0.94 + 0.16 * chance(k, s.at.y.signum())) * (1.0 - 0.4 * joint));
            chips(d, [s.at.x, s.at.y], 2.35, 0.3);
        }
    });
}

fn line(p: &mut Canvas, l: &Lay, area: Area) {
    p.over(l, area, |d, _, a, b| d.mix_second(0.85 * cover(area, a, b, 0.1)));
}

fn walls(p: &mut Canvas, c: &Boxcar, fish: bool) {
    let w = p.lay(&SIDES);
    // the door goes to the front: right on this side, left on the other. The big words stay clear of it.
    let left = p.part() == SIDES[0];
    let to = c.x - 0.4;
    for z in [FLOOR + 3.0, FLOOR + 17.4, c.eave - 3.0] {
        nails(p, &w, [-to, to], z, BOARD);
    }
    // the frame of the opening
    for x in [-c.door - 0.6, c.door + 0.6] {
        let post = around(x, (FLOOR + c.eave) * 0.5, 1.2, c.eave - FLOOR);
        p.over(&w, post, |d, s, a, b| {
            if cover(post, a, b, 0.1) > 0.5 {
                let high = d.high.max(0.0) + 0.16;
                d.paint(s);
                (d.high, d.mirror) = (high, 16.0);
                d.light(1.1);
            }
        });
    }
    // where the ladder and the grab irons are bolted on, and under the hatches where ice water ran down
    for x in [c.x - 6.9, c.x - 1.9] {
        for z in [FLOOR + 3.4, c.eave - 7.0] {
            p.rivets(&w, [x, z], [x, z], 1.0, 0.3);
        }
    }
    p.runs(&w, [[-c.x, c.x], [c.eave - 13.0, c.eave - 1.6]], GRIME, 0.06, 5.0);
    for x in [10.4 - c.x, c.x - 10.4] {
        p.runs(&w, [[x - 5.5, x + 5.5], [c.eave - 24.0, c.eave - 1.6]], GRIME, 0.12, x + 60.0);
    }
    p.runs(&w, [[-c.x, c.x], [FLOOR, FLOOR + 12.0]], GRIME, 0.08, 25.0);
    // words on the free half, the number and data on the other, clear of the ladder
    let [words, data] = if left { [-c.x + 6.4, c.door + 5.4] } else { [c.door + 3.4, -c.x + 7.0] };
    // (the car for fish is short)
    let wide = (c.x - c.door - 10.7).min(25.0);
    let food = [("VENTILATOR", 3.0, c.eave - 9.6), ("AND", 2.0, c.eave - 13.8), ("REFRIGERATOR", 3.0, c.eave - 19.0)];
    let iced = [("FISH", 6.0, c.eave - 9.6), ("REFRIGERATOR", 2.4, c.eave - 21.0)];
    for &(text, high, z) in if fish { &iced[..] } else { &food } {
        let narrow = ((wide - 0.6) / width(text, high)).min(0.98);
        ink(p, &w, [words + (wide - width(text, high) * narrow) * 0.5, z], high, narrow, text);
    }
    if fish {
        crate::painted_fish::fish(p, &w, [words + wide * 0.5, c.eave - 14.6], 15.0);
    }
    for (k, text) in ["IL 33-2  H 12-2", "IW  8-2  CU FT 1072"].iter().enumerate() {
        ink(p, &w, [words + 4.4, c.eave - if fish { 24.0 } else { 22.4 } - k as f32 * 1.9], 1.15, 0.9, text);
    }
    let z = c.eave - 14.4;
    ink(p, &w, [data, z], 4.2, 0.94, "31642");
    for z in [z - 1.5, z + 5.3] {
        line(p, &w, [[data, data + 17.6], [z, z + 0.36]]);
    }
    for (k, text) in ["CAPY   75000", "LD LMT 77000", "LT WT  55400"].iter().enumerate() {
        ink(p, &w, [data, z - 4.2 - k as f32 * 2.1], 1.4, 0.9, text);
    }
    // a black patch with the date of the last repair, a board for the waybill
    let patch = around(if left { c.door + 21.0 } else { 26.0 - c.x }, FLOOR + 4.4, 8.8, 2.2);
    p.over(&w, patch, |d, _, a, b| d.mix([40, 39, 40], 0.94 * cover(patch, a, b, 0.1)));
    p.write(&w, [patch[0][0] + 0.6, patch[1][0] + 0.55], 1.1, 0.72, "RPKD 5-11-99", LETTERS);
    let board = around(if left { c.door + 23.4 } else { 26.0 - c.x }, 21.2, 4.2, 4.4);
    p.over(&w, board, |d, s, a, b| {
        if cover(board, a, b, 0.1) > 0.5 {
            let high = d.high.max(0.0) + 0.3;
            d.paint(s);
            (d.high, d.mirror) = (high, 16.0);
            d.light(1.1);
        }
    });
    chalk(p, &w, if left { [-c.x + 8.0, 16.4] } else { [c.door + 6.0, 16.4] }, 2.8, if left { 5 } else { 1 });
}

fn ends(p: &mut Canvas, c: &Boxcar) {
    let e = p.lay(&ENDS);
    for z in [FLOOR + 4.0, FLOOR + 17.4, c.eave - 3.0] {
        nails(p, &e, [-c.y, c.y], z, BOARD);
    }
    p.runs(&e, [[-c.y, c.y], [c.eave - 17.0, c.eave - 2.0]], SOOT, 0.4, 9.0);
    p.write(&e, [2.6, c.eave - 8.6], 3.0, 0.9, "31642", LETTERS);
    for (k, text) in ["NEW 4-99", "K BRAKE"].iter().enumerate() {
        p.write(&e, [2.8, FLOOR + 7.0 - k as f32 * 2.0], 1.2, 0.9, text, LETTERS);
    }
}

fn door(p: &mut Canvas, c: &Boxcar) {
    let l = p.lay(&DOORS);
    if !p.outside() {
        return;
    }
    let (d, z0, z1) = (c.door + 0.2, c.sill - 0.1, c.head + 0.4);
    // two leaves, each in its frame
    p.joint(&l, [0.0, z0], [0.0, z1], 0.3);
    for s in [-1.0, 1.0] {
        for x in [s * 0.9, s * (d - 0.6)] {
            p.raise(&l, around(x, (z0 + z1) * 0.5, 1.1, z1 - z0), 0.14, 0.1);
        }
        // three hinges: a plate at the edge and a strap that narrows towards the bar
        for z in [z0 + 3.4, (z0 + z1) * 0.5, z1 - 3.4] {
            p.over(&l, around(s * (d - 2.2), z, 5.6, 4.0), |t, sp, a, b| {
                let along = d - a * s;
                let (off, up) = (along - 1.0, (b - z).abs());
                let plate = (0.9 - off.abs()).min(1.5 - up);
                let strap = (1.05 - 0.17 * (along - 1.0) - up).min(4.4 - along).min(along - 0.8);
                if plate.max(strap) > 0.0 {
                    let high = t.high;
                    t.painted(sp, [44, 43, 44]);
                    t.high = high + 0.36 * ramp(plate.max(strap), 0.0, 0.14);
                } else {
                    t.light(1.0 - 0.3 * ramp(plate.max(strap), -0.5, 0.0));
                }
            });
            for by in [1.0, 2.4, 3.5] {
                p.rivets(&l, [s * (d - by), z], [s * (d - by), z], 1.0, 0.22);
            }
        }
    }
    p.runs(&l, [[-c.door, c.door], [c.head - 11.0, c.head]], GRIME, 0.25, 45.0);
    // rubbed bare where hands and hooks go for the handle
    p.over(&l, [[-6.0, 5.0], [15.0, 27.0]], |d, _, a, b| {
        let near = ramp((a + 1.0).hypot((b - 20.8) * 0.8), 4.6, 1.0);
        let bare = ramp(NOISE.at(a * 2.6, b * 0.5) * 0.7 + NOISE.at(a * 7.0, b * 1.7) * 0.3 + 0.3 * near, 0.84, 0.92);
        d.mix(parts::BARE, 0.6 * bare);
        d.mix(GRIME, 0.2 * near);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    #[test]
    fn it_is_closed_and_keeps_to_its_size() {
        for (length, most) in [(98.4, 3400), (118.6, 3600)] {
            let c = Boxcar::new(false, length, 50.0);
            let (m, d) = (body(&c, 50.0), doors(&c));
            assert_eq!((closed(&m), closed(&d)), (Ok(()), Ok(())), "{length}");
            let reach = |m: &Mesh, k: usize| m.positions.iter().map(|p| p[k].abs()).fold(0.0, f32::max);
            assert!((reach(&m, 0) - length * 0.5).abs() < 0.01 && reach(&m, 1) < 19.6 && reach(&m, 2) < 52.5);
            // a door covers its opening
            assert!(reach(&d, 0) > c.door && reach(&d, 1) < 20.4);
            let drawn: usize = build(length, 50.0, false).meshes.iter().map(|m| m.triangles.len()).sum();
            assert!(drawn < most, "{length}: {drawn} triangles");
        }
    }
}
