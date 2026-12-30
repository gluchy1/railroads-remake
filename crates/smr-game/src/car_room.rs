//! The inside of a mail car as one sees it through its open doors: a floor of worn boards, lined walls,
//! the doors on the far side from behind, and the pigeonholes where the letters are sorted.
use crate::bake::shapes::{Mark, block};
use crate::bake::stuff::{Boards, NOISE, chance, ramp};
use crate::bake::{Area, Canvas, Wear, alike, around, cover, mark};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};

pub const LINING: u8 = 40;
pub const BOARDS: u8 = 41;
/// The doors from behind.
pub const BACK: u8 = 42;
pub const HOLES: u8 = 43;

pub struct Room {
    /// Half its length and width.
    pub long: f32,
    pub wide: f32,
    /// Its floor and ceiling, and the outer ends of the bodies that make these.
    pub floor: [f32; 2],
    pub top: [f32; 2],
    /// Where a wall parts the room for baggage from that for letters, which goes on to the right.
    pub parted: f32,
}

/// Bodies around the room. The outer wall is there already. `end` marks the ends of the car.
pub fn build(m: &mut Mesh, r: &Room, body: f32, end: Mark, floor: Mark) {
    let wide = r.wide * 2.0 + 0.1;
    let from = m.normals.len();
    block(m, vec3(0.0, 0.0, (r.floor[0] + r.floor[1]) * 0.5), vec3(r.long * 2.0 + 0.2, wide, r.floor[0] - r.floor[1]), mark(BOARDS));
    for i in from..m.normals.len() {
        if m.normals[i][2] < -0.9 {
            m.uvs[i] = floor;
        }
    }
    let mid = |[a, b]: [f32; 2]| (a + b) * 0.5;
    block(m, vec3(0.0, 0.0, mid(r.top)), vec3(r.long * 2.0 + 0.2, wide, r.top[1] - r.top[0]), mark(LINING));
    for s in [-1.0, 1.0] {
        let from = m.normals.len();
        let size = vec3(body - r.long, wide, r.top[1] - r.floor[1]);
        block(m, vec3(s * (body + r.long) * 0.5, 0.0, mid([r.floor[1], r.top[1]])), size, end);
        for i in from..m.normals.len() {
            if m.normals[i][0] * s < -0.9 {
                m.uvs[i] = mark(LINING);
            }
        }
    }
    let high = r.top[0] - r.floor[0];
    block(m, vec3(r.parted, 0.0, r.floor[0] + high * 0.5), vec3(0.8, wide, high + 0.1), mark(LINING));
    // the case for letters stands before it, on a table
    block(m, vec3(r.parted + 1.9, 0.0, r.floor[0] + high * 0.66), vec3(3.2, 23.0, high * 0.5), mark(HOLES));
    block(m, vec3(r.parted + 2.9, 0.0, r.floor[0] + high * 0.38), vec3(5.4, 24.0, 0.8), mark(LINING));
}

/// The outer wall, a sheet with openings like that of `shapes::wall`, lined on its inner side. Its own
/// ends are marked by `end`.
pub fn wall(m: &mut Mesh, s: f32, sheet: [f32; 2], area: Area, holes: &[Area], [face, end]: [Mark; 2]) {
    let from = m.normals.len();
    crate::bake::shapes::wall(m, s, sheet, area, holes, face, mark(LINING));
    for i in from..m.normals.len() {
        if m.normals[i][0].abs() > 0.9 && area[0].contains(&m.positions[i][0]) {
            m.uvs[i] = end;
        }
    }
}

/// The doors as they are seen from within: faces that look into the car alone. They hide the ground
/// beyond them. Bake them as a mesh of their own, since they must not keep the light out.
pub fn backs(r: &Room, doors: &[Area]) -> Mesh {
    let mut m = Mesh::default();
    for [[x0, x1], [z0, z1]] in doors {
        for s in [-1.0, 1.0] {
            let y = s * (r.wide + 0.04);
            m.face(&[vec3(*x0, y, *z0), vec3(*x1, y, *z0), vec3(*x1, y, *z1), vec3(*x0, y, *z1)], Vec3::Y * -s, |_| alike(BACK));
        }
    }
    m
}

/// How long a line of letters is that `Canvas::write` makes.
pub fn long(text: &str, high: f32, narrow: f32) -> f32 {
    text.chars().map(|c| if c == ' ' { 3.6 } else { 5.7 }).sum::<f32>() * high / 6.0 * narrow
}

/// Put `more` into `m`.
pub fn join(m: &mut Mesh, more: Mesh) {
    let base = m.positions.len() as u32;
    m.positions.extend(more.positions);
    m.normals.extend(more.normals);
    m.uvs.extend(more.uvs);
    m.triangles.extend(more.triangles.iter().map(|t| t.map(|i| base + i)));
}

const OCHRE: Rgb = [150, 128, 92];

pub fn paint(p: &mut Canvas, r: &Room, doors: &[Area], lining: Rgb, steel: bool) {
    if ![LINING, BOARDS, BACK, HOLES].contains(&p.part()) {
        return;
    }
    // (dark enough to tell from afar that the doors are open)
    p.wear = Wear { grime: 0.45, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.5, rust: 0.04, shade: 1.0, ..Wear::default() };
    let slat = |z: f32| ((z - r.floor[0]) / 4.4).fract() < 0.22;
    p.all(&[LINING, BACK], |d, s| {
        d.painted(s, lining);
        if !steel {
            d.boards(s, Boards { wide: 1.2, upright: true, joint: 0.08 });
        }
        // rails keep the trunks off the wall
        if s.n.z.abs() < 0.5 && slat(s.at.z) && s.at.z > r.floor[0] + 1.0 {
            d.painted(s, OCHRE);
            d.light(0.86);
            d.high += 0.3;
        }
        // scraped and dirty as high as things are piled
        let low = ramp(s.at.z, r.floor[0] + 12.0, r.floor[0]);
        d.light(1.0 - 0.28 * low * (0.4 + NOISE.rough(s.flat[0] * 0.5, s.at.z * 0.4)));
        d.dull(0.6);
    });
    p.all(&[BOARDS], |d, s| {
        d.planks(s, Boards { wide: 1.7, upright: false, joint: 0.16 });
        d.mix([84, 70, 52], 0.35);
    });
    p.all(&[HOLES], |d, s| {
        d.painted(s, [134, 92, 52]);
        let [a, b] = [s.at.y / 1.45, (s.at.z - r.floor[0]) / 1.5];
        if s.n.x < 0.9 {
            return;
        }
        let [x, z] = [a, b].map(|v| (v.fract() + 1.0).fract());
        if x.min(1.0 - x).min(z).min(1.0 - z) > 0.11 {
            d.mix([30, 24, 18], 0.92);
            d.high -= 0.5;
            // letters lie in some
            let some = chance(a.floor() + 3.0, b.floor());
            if z < 0.16 + 0.5 * some && some > 0.35 {
                d.mix([196, 184, 152], 0.75);
            }
        }
    });
    p.all(&[LINING, BACK, BOARDS, HOLES], |d, _| d.light(0.72));
    let b = p.lay(&[BACK]);
    for [[x0, x1], [z0, z1]] in doors {
        // daylight in their windows
        let pane = around((x0 + x1) * 0.5, z0 + (z1 - z0) * 0.73, (x1 - x0) * 0.44, 5.4);
        let frame = pane.map(|r| [r[0] - 0.5, r[1] + 0.5]);
        p.over(&b, frame, |d, _, a, z| {
            d.mix([92, 66, 40], cover(frame, a, z, 0.1));
            d.mix([188, 196, 196], cover(pane, a, z, 0.1));
        });
    }
}
