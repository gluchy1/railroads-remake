//! What our wooden and our steel refrigerator car have in common: walls with an opening for the door
//! on each side, floor and roof with its walk, the hatches for ice, and the room one sees when the doors
//! are open. The game slides both doors towards the front (+x), so the two sides are not the same turned
//! half around and have parts of their own.
use crate::bake::shapes::{bar, block, loft, plate, rods, wall};
use crate::bake::stuff::{Boards, DUST, NOISE, RUST, SOOT, chance, ramp};
use crate::bake::{Canvas, Dab, Spot, alike, around, mark};
use crate::goods_parts::{ROD, rib, stirrup};
use crate::wagon_model::Mesh;
use macroquad::math::{Vec3, vec3};

/// The sides to the right (-y) and to the left (+y).
pub const SIDES: [u8; 2] = [1, 2];
/// The front end with the hand brake, and the other.
pub const ENDS: [u8; 2] = [3, 4];
pub const ROOF: u8 = 5;
/// Boards and bars in the main colour.
pub const TRIM: u8 = 6;
/// What one walks on.
pub const WALK: u8 = 7;
/// Walls and ceiling inside with the frame of the opening, and the floor.
pub const ROOM: u8 = 8;
pub const PLANKS: u8 = 9;
/// The doors of the two sides.
pub const DOORS: [u8; 2] = [10, 27];
/// Bars on the doors.
pub const DOOR_TRIM: u8 = 11;
pub const CARD: u8 = 12;
/// Iron on the car and on the doors.
pub const FITTING: u8 = 13;
/// The floor from below.
pub const UNDER: u8 = 20;
/// Edges of the roof over the right and the left side: the doors' rail is not on the whole of them.
pub const EAVES: [u8; 2] = [21, 22];
/// Bars at the front edge of the doors, and the doors from inside.
pub const DOOR_FRONT: u8 = 23;
pub const DOOR_BACK: u8 = 24;
/// Ribs of the roof, and the hatches on it with their irons.
pub const SEAM: u8 = 25;
pub const HATCH: u8 = 26;
/// The ends of the roof.
pub const GABLE: u8 = 28;

pub const FLOOR: f32 = 12.0;

/// How fine a part is painted.
pub fn fine(part: u8) -> f32 {
    match part {
        ROOM | PLANKS | DOOR_BACK => 0.5,
        FITTING => 0.7,
        UNDER => 0.2,
        part => crate::goods_parts::fine(part),
    }
}

#[derive(Clone, Copy)]
pub struct Boxcar {
    /// Half its length, that of the body and its width.
    pub half: f32,
    pub x: f32,
    pub y: f32,
    pub eave: f32,
    pub ridge: f32,
    /// Half the width of the door, its sill and its head.
    pub door: f32,
    pub sill: f32,
    pub head: f32,
}

impl Boxcar {
    /// The doors keep their size where the car is high enough for them.
    pub fn new(steel: bool, length: f32, height: f32) -> Self {
        let half = length * 0.5;
        let door = Self::wide(steel);
        let ridge = height - 1.5;
        let eave = ridge - if steel { 3.0 } else { 3.6 };
        let high = if steel { 31.4 } else { 27.6 };
        let sill = 14.6;
        Self { half, x: half - 4.6, y: if steel { 18.0 } else { 17.6 }, eave, ridge, door, sill, head: (sill + high).min(eave - 2.4) }
    }

    /// Half the width of the door.
    pub const fn wide(steel: bool) -> f32 {
        if steel { 10.6 } else { 8.8 }
    }

    pub fn fall(&self) -> f32 {
        (self.ridge - self.eave) / self.y
    }

    /// The top of the roof at `y`.
    pub fn top(&self, y: f32) -> f32 {
        self.ridge + 0.25 - y.abs() * self.fall()
    }

    /// Walls, floor and roof; this stands over the walls by `over`.
    pub fn shell(&self, m: &mut Mesh, over: f32, thick: f32) {
        let Self { x, y, eave, ridge, door, sill, head, .. } = *self;
        for (s, part) in [(-1.0, SIDES[0]), (1.0, SIDES[1])] {
            wall(m, s, [y, 1.1], [[-x + 0.05, x - 0.05], [FLOOR, eave + 0.1]], &[[[-door, door], [sill, head]]], mark(part), mark(ROOM));
            let w = y - 0.05;
            let end = mark(if s > 0.0 { ENDS[0] } else { ENDS[1] });
            let middle = |x: f32| vec3(s * x, 0.0, (FLOOR + eave) * 0.5);
            block(m, middle(x - 0.3), vec3(0.6, w * 2.0, eave - FLOOR), end);
            block(m, middle(x - 0.75), vec3(0.4, w * 2.0, eave - FLOOR), mark(ROOM));
            let gable = [(-w, eave), (w, eave), (0.0, ridge)];
            plate(m, &gable.map(|(y, z)| vec3(s * (x - 0.6), y, z)), Vec3::X * s * 0.6, end, end);
        }
        block(m, vec3(0.0, 0.0, sill - 0.3), vec3(x * 2.0 - 0.4, y * 2.0 - 0.4, 0.6), mark(PLANKS));
        block(m, vec3(0.0, 0.0, (FLOOR + sill) * 0.5 - 0.2), vec3(x * 2.0 - 0.5, y * 2.0 - 0.5, sill - FLOOR - 0.4), mark(UNDER));
        let (rx, ry) = (x + over, y + over);
        let low = self.top(ry) - thick;
        let profile = [(-ry, low), (-ry, self.top(ry)), (0.0, self.top(0.0)), (ry, self.top(ry)), (ry, low)];
        let part = |k: usize| match k {
            1 | 2 => mark(ROOF),
            4 => mark(ROOM),
            0 => mark(EAVES[0]),
            _ => mark(EAVES[1]),
        };
        loft(m, [-rx, rx], [&profile, &profile], |_| false, part, mark(GABLE));
    }

    /// The boards along the ridge and those to the ladders at two corners.
    pub fn walk(&self, m: &mut Mesh, height: f32, planks: usize) {
        let x = self.x + 2.2;
        for k in 0..planks {
            let y = (k as f32 - (planks as f32 - 1.0) * 0.5) * 2.1;
            bar(m, vec3(-x, y, height - 0.3), vec3(x, y, height - 0.3), Vec3::Z, [1.9, 0.6], mark(WALK));
        }
        let n = (self.x / 11.5).round() as i32;
        for k in -n..=n {
            block(m, vec3(k as f32 / n as f32 * (self.x - 1.0), 0.0, height - 0.95), vec3(0.9, 6.6, 0.9), alike(FITTING));
        }
        for s in [-1.0, 1.0] {
            for y in [-2.4, 2.4] {
                rods(m, &[vec3(s * (self.x - 0.2), y, height - 3.8), vec3(s * (x - 0.5), y, height - 0.6)], 0.28, alike(ROD));
            }
            // at the corner of the ladder, on brackets of the slope's height
            for (k, dx) in [1.2, 3.3].into_iter().enumerate() {
                let at = s * (self.x - dx);
                bar(m, vec3(at, -s * 3.4, height - 0.5), vec3(at, -s * (self.y - 0.6), height - 0.5), Vec3::Z, [1.9, 0.5], mark(WALK));
                if k == 0 {
                    let y = self.y - 1.6;
                    for dx in [0.8, 3.6] {
                        let foot = vec3(s * (self.x - dx), -s * y, self.top(y) - 0.4);
                        rods(m, &[foot, vec3(foot.x, foot.y, height - 0.6)], 0.26, alike(ROD));
                    }
                }
            }
            // a grab iron beside them
            let (y, at) = (self.y - 4.0, s * (self.x - 6.2));
            let up = |x: f32, by: f32| vec3(at + x, -s * y, self.top(y) + by);
            rods(m, &[up(-0.1, -0.2), up(0.0, 1.0), up(0.0, 1.0) + Vec3::Y * s * 4.0, up(-0.1, 0.4) + Vec3::Y * s * 4.0], 0.2, alike(ROD));
        }
    }

    /// The rail the doors hang from under its hood, and the one that guides them below.
    pub fn rails(&self, m: &mut Mesh, hood: f32) {
        let to = self.rail_end();
        for s in [-1.0, 1.0] {
            let at = |x: f32, y: f32, z: f32| vec3(x, s * (self.y + y), z);
            let from = -self.door - 1.4;
            let z = self.head + 0.5;
            bar(m, at(from, 0.8, z + hood * 0.5), at(to, 0.8, z + hood * 0.5), Vec3::Z, [1.8, hood], mark(TRIM));
            bar(m, at(from, 0.7, self.sill - 1.0), at(to, 0.7, self.sill - 1.0), Vec3::Z, [1.5, 0.7], mark(TRIM));
            // where the shut door stops, and where the open one does
            block(m, at(-self.door - 0.7, 0.5, (self.sill + self.head) * 0.5), vec3(1.0, 1.2, self.head - self.sill + 1.0), mark(TRIM));
            block(m, at(to - 0.4, 0.5, self.sill + 0.2), vec3(0.6, 0.9, 1.8), alike(FITTING));
        }
    }

    /// The middles of the ribs of a roof of steel.
    pub fn carlines(&self) -> Vec<f32> {
        let n = (self.x * 2.0 / 11.6).round();
        (0..=n as i32).map(|k| (self.x - 0.6) * (k as f32 / n * 2.0 - 1.0)).collect()
    }

    pub fn ribs(&self, m: &mut Mesh) {
        for x in self.carlines() {
            for s in [-1.0, 1.0] {
                let at = |y: f32| vec3(x, s * y, self.top(y));
                let (a, b) = (at(self.y + 0.2), at(3.0));
                let out = vec3(0.0, s * self.fall(), 1.0).normalize();
                rib(m, (a + b) * 0.5, (b - a).normalize(), out, [(b - a).length(), 1.5, 0.75], mark(SEAM));
            }
        }
    }

    /// Where a hatch lies: right and left over each end, away from the walk to the ladder.
    fn hatches(&self) -> [[f32; 2]; 4] {
        let (x, y) = (self.x - 10.4, 10.2);
        [[x, y], [x, -y], [-x, y], [-x, -y]]
    }

    /// The plugs that close the bunkers for ice, each in its frame with hinges and a bar over it.
    pub fn plugs(&self, m: &mut Mesh) {
        for [x, y] in self.hatches() {
            let s = y.signum();
            let out = vec3(0.0, s * self.fall(), 1.0).normalize();
            let down = vec3(0.0, s, -self.fall()).normalize();
            let at = |a: f32, b: f32, up: f32| vec3(x + a, y, self.top(y)) + down * b + out * up;
            bar(m, at(-5.4, 0.0, 0.5), at(5.4, 0.0, 0.5), out, [10.6, 1.4], mark(HATCH));
            bar(m, at(-4.7, 0.0, 1.5), at(4.7, 0.0, 1.5), out, [9.2, 1.4], mark(HATCH));
            // two hinges on the side of the ridge, the bar that holds it down on the other
            for a in [-2.8, 2.8] {
                bar(m, at(a, -5.2, 2.3), at(a, 1.8, 2.3), out, [0.7, 0.36], alike(FITTING));
                bar(m, at(a, -5.2, 0.9), at(a, -4.7, 0.9), out, [1.1, 3.0], alike(FITTING));
            }
            bar(m, at(0.0, 0.4, 2.35), at(0.0, 5.2, 2.35), out, [0.6, 0.4], alike(FITTING));
            bar(m, at(0.0, 4.7, 0.9), at(0.0, 5.4, 0.9), out, [1.3, 3.2], alike(FITTING));
        }
    }

    /// Paint on a roof of steel with a pressed panel in each sheet: `coat` first, rust from the seams.
    pub fn paint_roof(&self, p: &mut Canvas, eaten: f32, coat: impl Fn(&mut Dab, &Spot, f32)) {
        let ribs = self.carlines();
        let r = p.lay_by(&[ROOF], |s| [s.at.x, s.at.y]);
        p.all(&[ROOF, SEAM], |d, s| {
            let k = ribs.iter().filter(|&&x| x < s.at.x).count();
            let own = chance(k as f32, s.at.y.signum());
            coat(d, s, own);
            let off = ribs.iter().map(|x| (x - s.at.x).abs()).fold(f32::MAX, f32::min);
            let [x, y] = [s.at.x, s.at.y];
            // rust eats from the seams and from the eaves, in grains and down the slope
            let near = ramp(off, 3.4, 0.7).max(ramp(y.abs(), 13.6, 18.4) * 0.8);
            let grain = NOISE.at(x * 2.6, y * 1.1) * 0.5 + NOISE.at(x * 6.1, y * 3.9) * 0.5;
            let much = ramp(grain + 0.34 * near + 0.14 * (own - 0.5), 0.8, 0.9);
            d.mix(RUST, eaten * much);
            d.dull(much);
            let streak = ramp(NOISE.at(x * 3.7 + 9.0, y * 0.08), 0.62, 0.84);
            d.mix([126, 88, 62], 0.36 * eaten * streak * ramp(y.abs(), 3.0, 17.0));
            d.mix(SOOT, 0.42 * ramp(y.abs(), 7.5, 1.5));
        });
        for x in ribs.windows(2) {
            for s in [-1.0, 1.0] {
                let y = [s * 4.6, s * (self.y - 1.4)];
                let panel = [[x[0] + 2.0, x[1] - 2.0], [y[0].min(y[1]), y[0].max(y[1])]];
                p.raise(&r, panel, 0.42, 0.7);
            }
        }
        for &x in &ribs {
            for by in [-1.1, 1.1] {
                for s in [-1.0, 1.0] {
                    p.rivets(&r, [x + by, s * 3.4], [x + by, s * (self.y - 0.4)], 1.7, 0.17);
                }
            }
        }
        // water stood around the hatches
        for [x, y] in self.hatches() {
            p.over(&r, around(x, y, 17.0, 17.0), |d, _, a, b| {
                let off = ((a - x).abs() - 5.4).max((b - y).abs() - 5.4);
                let ring = ramp(off + 1.6 * NOISE.rough(a * 0.6, b * 0.6), 2.4, 0.8);
                d.mix([52, 44, 40], 0.5 * ring);
            });
        }
    }

    pub fn rail_end(&self) -> f32 {
        (self.door * 3.0 + 2.6).min(self.x - 0.6)
    }

    pub fn steps(&self, m: &mut Mesh) {
        for s in [-1.0, 1.0] {
            for t in [-1.0, 1.0] {
                stirrup(m, t * (self.x - 3.4), s * (self.y - 0.2), FLOOR);
            }
        }
    }

    /// Boards along the car on the walls inside, the ceiling, and a floor worn by loads.
    pub fn paint_room(&self, p: &mut Canvas) {
        let door = self.door;
        p.all(&[UNDER], |d, s| d.iron(s));
        p.all(&[ROOM, DOOR_BACK], |d, s| {
            let [a, b] = s.flat;
            d.painted(s, [148, 126, 98]);
            (d.shine, d.mirror) = (14.0, 0.0);
            if s.n.z < -0.5 {
                // the ceiling
                d.rgb = vec3(66.0, 56.0, 45.0);
                return;
            }
            d.boards(s, Boards { wide: 2.4, upright: false, joint: 0.16 });
            d.mirror = 0.0;
            // rubbed pale as high as the goods reach, stained here and there
            let k = (b / 2.4).floor();
            let rubbed = ramp(b, 34.0, 25.0) * ramp(NOISE.at(a * 0.21 + k * 7.0, k) * 0.6 + NOISE.at(a * 0.9, b * 3.0) * 0.4, 0.44, 0.6);
            d.mix([178, 156, 122], 0.34 * rubbed);
            d.mix([92, 74, 56], 0.4 * ramp(NOISE.at(a * 0.17 + k * 3.0, k + 0.5), 0.72, 0.8));
        });
        p.all(&[PLANKS], |d, s| {
            // they lie across
            let mut across = *s;
            across.flat = [s.at.x, s.at.y];
            d.planks(&across, Boards { wide: 2.6, upright: true, joint: 0.2 });
            d.rgb *= vec3(1.1, 0.98, 0.84);
            let near = ramp(s.at.x.abs(), door + 7.0, door - 3.0);
            // worn hollow and pale between the doors, straw and dust beside
            d.mix([182, 158, 122], 0.42 * near * ramp(NOISE.rough(s.at.x * 0.5, s.at.y * 0.16), 0.3, 0.6));
            let straw = NOISE.at(s.at.x * 1.1 + s.at.y * 0.9, (s.at.y - s.at.x) * 5.0);
            d.mix(DUST, 0.5 * ramp(straw, 0.74, 0.84) * (1.0 - near));
            // nails over the beams of the frame
            let k = (s.at.x / 2.6).floor();
            for y in [0.0, 8.0, 15.4] {
                let off = (s.at.x - (k + 0.5) * 2.6).abs() - 0.6;
                let nail = ramp(off.hypot(s.at.y.abs() - y + 0.2 * chance(k, y)), 0.24, 0.12);
                d.light(1.0 - 0.45 * nail);
            }
        });
    }
}
