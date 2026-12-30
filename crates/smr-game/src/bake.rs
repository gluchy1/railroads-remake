//! Bakes a car: gives every face of it a place of its own on one picture, works out for every texel
//! how much light gets there past the rest of the car, and paints it by where it lies on the car. Out
//! come the pictures of its colour, relief, shine and reflection.
//!
//! # How to describe a car
//!
//! Look at `heavy_coach.rs` and `tank_car.rs` next to this. X runs along the car, Y to its left, Z up
//! from the rails, 13 units are a metre, one unit is 2.15 of the game.
//!
//! 1. Numbers for its parts: `const WALL: u8 = 1;` and so on. A part is all that is painted alike.
//! 2. A mesh of closed bodies out of `shapes`: `block`, `bar`, `rods` (handrails, pipes, hoses),
//!    `drum`, `tank`, `turned` (anything round), `plate` (any flat outline without dents), `loft`
//!    (roofs), `wall` (a side with openings), `grab`, `ladder`, `wheel`. The last argument marks the
//!    faces: `mark(WALL)`. Take `alike(VENT)` for small things that come many times: all of one shape
//!    share a place on the picture. Take `round(HEAD)` for bulging ends. Bodies may stick in each
//!    other: what nobody can see is left out by itself and is not drawn either, so put things together
//!    carelessly, but leave no gaps between them. Keep to about 3000 triangles as `--pictures` counts.
//! 3. A `Plan`. `Share::Turned` paints one side and shows it on both, so letters are read on both;
//!    `Share::Mirrored` is for doors that lie across from each other, without letters. What is not the
//!    same on both sides is found and painted twice. A wall that is the same, with a rail or a brake
//!    wheel on one side only, would get their shade on both: give its two sides parts of their own.
//!    Doors and loads that come and go are meshes of their own, from `loose` on; they take shade and
//!    throw none. Give `bogies` in `also`. Lower `fine` for what is under the floor.
//! 4. `bake(meshes, plan, paint)`. `paint` is called once for each patch of the surface, so it asks
//!    everything of the `Canvas` and what is not on the patch does nothing. Put the call into `kept`:
//!    it keeps the car in the cache folder; while you work on one, start the game with a `--user-dir` of
//!    your own and empty that. A test tells when to raise `LOOKS` in `store.rs`. `Layers::colour` then makes
//!    the picture for a main and a second colour in some 25 ms.
//!
//! # How to paint
//!
//! First the stuff of each part, over all of it: `p.all(&[WALL], |d, s| d.paint(s))`. `d` is the texel
//! (`Dab`), `s` says where it lies (`Spot`). `paint` is the main colour the player chooses, `second` one
//! that goes with it, `painted` any other; then `iron`, `cast`, `zinc`, `stainless`, `brass`, `rubber`,
//! `roof`, `canvas`, `planks`, `lumps`. `boards` after a paint makes boards of the sheet. `owner` is for
//! the stripe in the colour of the railroad. New stuff belongs into `stuff.rs`. `shine` lightens what
//! looks at the camera and washes colours out above 60; `mirror` shows the sky, which makes paint look
//! wet: 40 to 60 for paint, 80 and more for bare metal, under 15 for what is dull. Bare metal that
//! stands upright needs a `lean`, or it shows the dark horizon alone, and `cool` against the pink of the
//! sky, see `streamliner.rs`. A face that looks straight down gets spots of wrong light: turn its normals
//! a little to where its light comes from.
//!
//! Then the details, by their place: `let w = p.lay(&[WALL])` lays a part out to the right and up as
//! one sees it from outside (on a side: x and z), `p.over(&w, area, |d, s, a, b| ..)` paints there.
//! `lay_by` is for what is rolled up. Ready are `raise`, `joint`, `rivets` (0.2 thick, 1.1 apart),
//! `runs` (dirt that runs down), `write` and `write_by` with `mix_second` for letters that must be read
//! on light and dark paint. Change `d.high` for what stands out: the relief and the shade in its corners
//! come from that.
//!
//! Do NOT paint shadows, dirt in corners, rust in seams, dust or light edges by hand: `p.wear` does that
//! at the end, from the shade found by rays. Set it for each part. Rust runs down from rivets and level
//! joints by itself. Keep `rain` and `runs` low: many streaks look like wood.
//!
//! The main colour must stay free: never read it, and lay others over it with `mix`.
//!
//! # How to look at it
//!
//! `smr-game --headless --demo --year 1920 --size 2000x1125 --script FILE --user-dir DIR --pictures DIR2`
//! with a script like `game`, `wait 1`, `train 4-6-2 Pacific:Passengers,Passengers`, `wait 1`,
//! `look 260 150 12 #0`, `frames 4`, `shot FILE.png`, `quit` takes some 5 seconds. It puts the pictures of
//! each car into DIR2 and says how long it took, how many triangles it has and how big the pictures are.
//! Look from 260, 480, 1300 and 3000, full and with `empty`, next to the game's own car.

use crate::steel::Picture;
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec2, Vec3, vec2};

mod rays;
pub mod shapes;
mod store;
pub mod stuff;

mod unwrap;

use rays::Solid;
pub use store::{Built, is_kept, kept};
use stuff::{DUST, GRIME, NOISE, RUST, SOOT, chance, ramp};
pub use unwrap::Share;
use unwrap::{ALIKE, Patch, ROUND, unwrap};

/// From and to: right and up.
pub type Area = [[f32; 2]; 2];

/// Mark a face as belonging to a part.
pub fn mark(part: u8) -> [f32; 2] {
    [f32::from(part), 0.0]
}

/// The same for a part of which all of one shape look alike wherever they are along the car.
pub fn alike(part: u8) -> [f32; 2] {
    [f32::from(part), ALIKE]
}

/// The same for a round end, which cannot be rolled out.
pub fn round(part: u8) -> [f32; 2] {
    [f32::from(part), ROUND]
}

/// What a texel shows.
#[derive(Clone, Copy, Default, Debug)]
pub struct Dab {
    /// Its colour, 0 to 255, apart from the two below.
    pub rgb: Vec3,
    /// How much it has of the main colour of the car, and of the second.
    pub body: f32,
    pub other: f32,
    /// How much of the railroad's colour it takes: the stripe of the silver cars.
    pub owner: f32,
    /// How it shines, and how much of the sky is seen in it, 0 to 255.
    pub shine: f32,
    pub mirror: f32,
    /// How far it stands out, in units.
    pub high: f32,
    /// How much it looks up beside what its relief says, 0.36 for 20 degrees. Bare metal that stands
    /// upright would show the dark of the horizon alone, and all the more from afar, where its flutes
    /// are too small to be seen. This lets it keep the light of the sky.
    pub lean: f32,
    /// How much of the red in the game's sky it leaves out, 0 to 1: bare metal shows that sky pink.
    pub cool: f32,
    /// Its relief is finer than a point of the screen at the usual distance: the smaller pictures leave
    /// it out, or it would flicker.
    pub fine: bool,
}

/// Where a texel lies.
#[derive(Clone, Copy, Default, Debug)]
pub struct Spot {
    /// On the car, and which way it looks.
    pub at: Vec3,
    pub n: Vec3,
    /// To the right and up as one sees it from outside; what is rolled is rolled out.
    pub flat: [f32; 2],
    /// Of the light that would fall here how much does, and how open the next few units around are.
    pub wide: f32,
    pub near: f32,
    /// Units to the next outer edge of the part, 9 if there is none near.
    pub edge: f32,
}

/// What years on the line did to a part. All from 0 to about 1.
#[derive(Clone, Copy, Debug)]
pub struct Wear {
    /// Dirt in hollows and behind what is fixed to it.
    pub grime: f32,
    /// Dust from the ballast, thrown up to `reach` over the rails.
    pub dust: f32,
    pub reach: f32,
    /// Soot on what looks up.
    pub soot: f32,
    /// Streaks of rain down what stands.
    pub rain: f32,
    /// Paint rubbed off the edges.
    pub edges: f32,
    /// Rust: in seams, around rivets, and from these down where the water runs.
    pub rust: f32,
    /// How much of the shade is painted in.
    pub shade: f32,
}

impl Default for Wear {
    fn default() -> Self {
        Self { grime: 0.6, dust: 0.5, reach: 22.0, soot: 0.5, rain: 0.4, edges: 0.4, rust: 0.3, shade: 1.0 }
    }
}

/// A piece of the car's surface while it is painted.
pub struct Canvas<'a> {
    patch: &'a Patch,
    share: Share,
    /// Which triangle of the patch each texel shows, from 1, 0 for none.
    shows: Vec<u16>,
    spots: Vec<Spot>,
    dabs: Vec<Dab>,
    pub wear: Wear,
}

/// How a part is laid out for `Canvas::over`. It is empty on a patch of any other part.
pub struct Lay(Vec<Piece>);

struct Piece {
    triangle: u16,
    /// Its bounds.
    area: Area,
    /// From texels to the place, and back.
    to: [Vec3; 2],
    back: [Vec3; 2],
}

/// `of` as a sum of the texel's column, its row and 1.
fn slope(on: [Vec2; 3], of: [f32; 3]) -> Vec3 {
    let (d1, d2) = (on[1] - on[0], on[2] - on[0]);
    let det = d1.perp_dot(d2);
    let (a, b) = (of[1] - of[0], of[2] - of[0]);
    let x = (a * d2.y - b * d1.y) / det;
    let y = (b * d1.x - a * d2.x) / det;
    Vec3::new(x, y, of[0] - x * on[0].x - y * on[0].y)
}

fn along(s: Vec3, x: f32, y: f32) -> f32 {
    s.x * x + s.y * y + s.z
}

/// How much of a texel at `a`, `b` an area takes, its border as soft as `soft`.
pub fn cover([[a0, a1], [b0, b1]]: Area, a: f32, b: f32, soft: f32) -> f32 {
    let one = |v: f32, from: f32, to: f32| ((v - from).min(to - v) / soft + 0.5).clamp(0.0, 1.0);
    one(a, a0, a1) * one(b, b0, b1)
}

pub fn around(a: f32, b: f32, wide: f32, high: f32) -> Area {
    [[a - wide * 0.5, a + wide * 0.5], [b - high * 0.5, b + high * 0.5]]
}

impl<'a> Canvas<'a> {
    fn new(patch: &'a Patch, share: Share) -> Self {
        let [w, h] = patch.size;
        let mut shows = vec![0u16; w * h];
        for (k, t) in patch.triangles.iter().enumerate() {
            let on = t.map(|c| c.on);
            let low = on[0].min(on[1]).min(on[2]).floor().max(Vec2::ZERO);
            let high = on[0].max(on[1]).max(on[2]).ceil();
            let turn = (on[1] - on[0]).perp_dot(on[2] - on[0]).signum();
            for y in low.y as usize..(high.y as usize).min(h) {
                for x in low.x as usize..(high.x as usize).min(w) {
                    let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                    if (0..3).all(|i| (on[(i + 1) % 3] - on[i]).perp_dot(p - on[i]) * turn >= -1e-3) {
                        shows[y * w + x] = k as u16 + 1;
                    }
                }
            }
        }
        // go on over the border, where the filters of the card take texels too
        let mut edge: Vec<usize> = (0..w * h).filter(|&i| shows[i] > 0).collect();
        for _ in 0..6 {
            let mut next = Vec::new();
            for &i in &edge {
                let (x, y) = (i % w, i / w);
                for (x, y) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                    if x < w && y < h && shows[y * w + x] == 0 {
                        shows[y * w + x] = shows[i];
                        next.push(y * w + x);
                    }
                }
            }
            edge = next;
        }
        let maps: Vec<[Vec3; 6]> = patch
            .triangles
            .iter()
            .map(|t| {
                let on = t.map(|c| c.on);
                std::array::from_fn(|k| slope(on, t.map(|c| if k < 3 { c.at[k] } else { c.n[k - 3] })))
            })
            .collect();
        let spot = |i: usize| {
            let Some(k) = shows[i].checked_sub(1).map(usize::from) else { return Spot::default() };
            let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
            let m = maps[k].map(|s| along(s, x, y));
            Spot {
                at: Vec3::new(m[0], m[1], m[2]),
                n: Vec3::new(m[3], m[4], m[5]).normalize_or(Vec3::Z),
                flat: patch.flat(vec2(x, y)).to_array(),
                wide: 1.0,
                near: 1.0,
                edge: 9.0,
            }
        };
        let spots = (0..w * h).map(spot).collect();
        let dabs = vec![Dab::default(); w * h];
        Self { patch, share, shows, spots, dabs, wear: Wear::default() }
    }

    pub fn part(&self) -> u8 {
        self.patch.part
    }

    /// Which of the meshes given to `bake` it is of.
    pub fn mesh(&self) -> usize {
        self.patch.mesh
    }

    /// Which way it looks, on the whole.
    pub fn looks(&self) -> Vec3 {
        self.patch.triangles.iter().map(|t| (t[1].at - t[0].at).cross(t[2].at - t[0].at)).sum::<Vec3>().normalize_or(Vec3::Z)
    }

    /// Is it on a side of the car and looks out? (The inner face of a beam looks to the other side.)
    pub fn outside(&self) -> bool {
        let c = self.patch.triangles[0][0];
        c.n.y.abs() > 0.7 && c.n.y * c.at.y > 0.0
    }

    /// Work out how much light gets to it.
    fn open(&mut self, solid: &Solid, seed: usize) {
        /// Texels from one point to the next.
        const STEP: usize = 4;
        let [w, h] = self.patch.size;
        let [gw, gh] = [w.div_ceil(STEP), h.div_ceil(STEP)];
        // where each of them is: the texel nearest to the middle that the part itself shows
        let place = |g: usize| {
            let (gx, gy) = (g % gw * STEP, g / gw * STEP);
            let mut best = (i32::MAX, 0);
            for y in gy..(gy + STEP).min(h) {
                for x in gx..(gx + STEP).min(w) {
                    let off = (2 * (x - gx) as i32 - 3).pow(2) + (2 * (y - gy) as i32 - 3).pow(2);
                    if off < best.0 && self.inside(x, y) {
                        best = (off, y * w + x);
                    }
                }
            }
            (best.0 < i32::MAX).then_some(best.1)
        };
        let ask = |g: usize| {
            let s = &self.spots[place(g)?];
            let lift = NOISE.pick(g % gw + seed * 7, g / gw + seed * 3);
            let turn = NOISE.pick(g % gw + seed * 5 + 91, g / gw + seed + 57);
            Some((s.at, s.n, rays::open(solid, s.at, s.n, [turn, lift])))
        };
        // first every second one each way. Where nothing stands near these the others lie between them
        let mut points: Vec<Option<(Vec3, Vec3, [f32; 2])>> = vec![None; gw * gh];
        for g in (0..gw * gh).filter(|g| g % gw % 2 == 0 && g / gw % 2 == 0) {
            points[g] = ask(g);
        }
        for g in (0..gw * gh).filter(|g| g % gw % 2 == 1 || g / gw % 2 == 1) {
            let (x, y) = (g % gw, g / gw);
            let corners = [(x & !1, y & !1), ((x + 1) & !1, y & !1), (x & !1, (y + 1) & !1), ((x + 1) & !1, (y + 1) & !1)];
            let around = corners.map(|(x, y)| if x < gw && y < gh { points[y * gw + x] } else { None });
            points[g] = if let [Some(a), Some(b), Some(c), Some(d)] = around
                && [a, b, c, d].iter().all(|p| p.2[1] > 0.94 && p.1.dot(a.1) > 0.985)
            {
                let Some(i) = place(g) else { continue };
                let wide = (a.2[0] + b.2[0] + c.2[0] + d.2[0]) * 0.25;
                Some((self.spots[i].at, self.spots[i].n, [wide, 1.0]))
            } else {
                ask(g)
            };
        }
        // what neighbours found, mixed where they lie on the same sheet
        let mixed: Vec<Option<[f32; 2]>> = (0..gw * gh)
            .map(|g| {
                let (at, n, own) = points[g]?;
                if own[1] < 0.06 {
                    return Some(own);
                }
                let (mut sum, mut all) = ([0.0; 2], 0.0);
                let (gx, gy) = ((g % gw) as i32, (g / gw) as i32);
                for dy in -2..=2 {
                    for dx in -2..=2 {
                        let (x, y) = (gx + dx, gy + dy);
                        if x < 0 || y < 0 || x >= gw as i32 || y >= gh as i32 {
                            continue;
                        }
                        let Some((p, m, o)) = points[y as usize * gw + x as usize] else { continue };
                        if o[1] < 0.06 || n.dot(m) < 0.85 || (p - at).dot(n).abs() > 0.6 {
                            continue;
                        }
                        let much = [1.0, 0.75, 0.3][dx.unsigned_abs() as usize] * [1.0, 0.75, 0.3][dy.unsigned_abs() as usize];
                        sum = [sum[0] + o[0] * much, sum[1] + o[1] * much];
                        all += much;
                    }
                }
                Some(sum.map(|v| v / all))
            })
            .collect();
        for i in 0..w * h {
            if self.shows[i] == 0 {
                continue;
            }
            let place = |v: usize| ((v as f32 + 0.5) / STEP as f32 - 0.5).max(0.0);
            let (x, y) = (place(i % w), place(i / w));
            let (gx, gy) = (x as usize, y as usize);
            let (s, t) = (x.fract(), y.fract());
            let (mut sum, mut all) = ([0.0; 2], 0.0);
            for (dx, dy, much) in [(0, 0, (1.0 - s) * (1.0 - t)), (1, 0, s * (1.0 - t)), (0, 1, (1.0 - s) * t), (1, 1, s * t)] {
                let (x, y) = ((gx + dx).min(gw - 1), (gy + dy).min(gh - 1));
                if let Some(o) = mixed[y * gw + x] {
                    sum = [sum[0] + o[0] * (much + 1e-4), sum[1] + o[1] * (much + 1e-4)];
                    all += much + 1e-4;
                }
            }
            if all > 0.0 {
                [self.spots[i].wide, self.spots[i].near] = sum.map(|v| v / all);
            }
        }
    }

    /// Does the part itself show there, not only its margin?
    fn inside(&self, x: usize, y: usize) -> bool {
        let Some(k) = self.shows[y * self.patch.size[0] + x].checked_sub(1) else { return false };
        let on = self.patch.triangles[usize::from(k)].map(|c| c.on);
        let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
        let turn = (on[1] - on[0]).perp_dot(on[2] - on[0]).signum();
        (0..3).all(|i| (on[(i + 1) % 3] - on[i]).perp_dot(p - on[i]) * turn >= -0.02)
    }

    /// Find the outer edges.
    fn edges(&mut self) {
        const REACH: f32 = 1.2;
        let [w, h] = self.patch.size;
        let px = self.patch.px;
        for b in self.patch.borders.iter().filter(|b| b.bend > 0.25) {
            let low = (b.from.min(b.to) - REACH * px).max(Vec2::ZERO);
            let high = b.from.max(b.to) + REACH * px;
            let (d, long) = (b.to - b.from, (b.to - b.from).length_squared().max(1e-6));
            for y in low.y as usize..(high.y.ceil() as usize).min(h) {
                for x in low.x as usize..(high.x.ceil() as usize).min(w) {
                    let p = vec2(x as f32 + 0.5, y as f32 + 0.5) - b.from;
                    let off = (p - d * (p.dot(d) / long).clamp(0.0, 1.0)).length() / px;
                    let s = &mut self.spots[y * w + x];
                    s.edge = s.edge.min(off);
                }
            }
        }
    }

    /// Paint all of these parts.
    pub fn all(&mut self, parts: &[u8], mut paint: impl FnMut(&mut Dab, &Spot)) {
        if parts.contains(&self.patch.part) {
            for (i, d) in self.dabs.iter_mut().enumerate().filter(|(i, _)| self.shows[*i] > 0) {
                paint(d, &self.spots[i]);
            }
        }
    }

    /// Lay these parts out as one sees them from outside: `over` takes places to the right and up. On
    /// both sides of the car these are x and z, what stands on one side stands on the other as the
    /// car's `Share` says; on the ends across and z; on the roof x and y.
    pub fn lay(&self, parts: &[u8]) -> Lay {
        let mirrored = self.share == Share::Mirrored;
        self.lay_by(parts, |s| {
            let [a, b] = s.flat;
            [if mirrored && s.n.y > 0.7 { -a } else { a }, b]
        })
    }

    /// The same with places worked out by `place`.
    pub fn lay_by(&self, parts: &[u8], place: impl Fn(&Spot) -> [f32; 2]) -> Lay {
        if !parts.contains(&self.patch.part) {
            return Lay(Vec::new());
        }
        let piece = |(k, t): (usize, &[unwrap::Corner; 3])| {
            // (at the corners themselves places may jump: look a little inside)
            let on = t.map(|c| c.on);
            let mid = (on[0] + on[1] + on[2]) / 3.0;
            let normal = (t[0].n + t[1].n + t[2].n).normalize_or(Vec3::Z);
            let at = t.map(|c| c.at);
            let maps: [Vec3; 3] = std::array::from_fn(|k| slope(on, at.map(|p| p[k])));
            let near = on.map(|p| mid + (p - mid) * 0.98);
            let places = near.map(|p| {
                let at = Vec3::from(maps.map(|m| along(m, p.x, p.y)));
                place(&Spot { at, n: normal, flat: self.patch.flat(p).to_array(), ..Spot::default() })
            });
            let to = [0, 1].map(|k| slope(near, places.map(|p| p[k])));
            let corners = on.map(|p| to.map(|s| along(s, p.x, p.y)));
            let area = [0, 1].map(|k| {
                let v = corners.map(|c| c[k]);
                [v[0].min(v[1]).min(v[2]) - 0.6, v[0].max(v[1]).max(v[2]) + 0.6]
            });
            let back = [0, 1].map(|k| slope(corners.map(Vec2::from), on.map(|p| p[k])));
            Piece { triangle: k as u16 + 1, area, to, back }
        };
        Lay(self.patch.triangles.iter().enumerate().map(piece).collect())
    }

    /// Paint what lies in `area` or near its border. The last two numbers are the place.
    pub fn over(&mut self, lay: &Lay, area: Area, mut paint: impl FnMut(&mut Dab, &Spot, f32, f32)) {
        let [w, h] = self.patch.size;
        for p in &lay.0 {
            let cut = [0, 1].map(|k| [area[k][0].max(p.area[k][0]), area[k][1].min(p.area[k][1])]);
            if cut.iter().any(|c| c[0] > c[1]) {
                continue;
            }
            let corners = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| p.back.map(|s| along(s, cut[0][i], cut[1][j])));
            let range = |k: usize, most: usize| {
                let v = corners.map(|c| c[k]);
                let low = v.into_iter().fold(f32::MAX, f32::min).floor() - 1.0;
                let high = v.into_iter().fold(f32::MIN, f32::max).ceil() + 1.0;
                (low.max(0.0) as usize).min(most)..(high.max(0.0) as usize).min(most)
            };
            for y in range(1, h) {
                for x in range(0, w) {
                    let i = y * w + x;
                    if self.shows[i] == p.triangle {
                        let [a, b] = p.to.map(|s| along(s, x as f32 + 0.5, y as f32 + 0.5));
                        paint(&mut self.dabs[i], &self.spots[i], a, b);
                    }
                }
            }
        }
    }

    /// From where to where what is laid out reaches to the right (0) or up (1).
    pub fn reach(&self, lay: &Lay, k: usize) -> Option<(f32, f32)> {
        let low = lay.0.iter().map(|p| p.area[k][0] + 0.6).reduce(f32::min)?;
        Some((low, lay.0.iter().map(|p| p.area[k][1] - 0.6).fold(low, f32::max)))
    }

    /// The width of a texel in units.
    pub fn texel(&self) -> f32 {
        1.0 / self.patch.px
    }
}

/// Things that many cars have on their sheets.
impl Canvas<'_> {
    /// Raise an area by `high` (below zero: sink it), sloping over `edge` inside its border.
    pub fn raise(&mut self, lay: &Lay, area: Area, high: f32, edge: f32) {
        let [[a0, a1], [b0, b1]] = area;
        self.over(lay, area, |d, _, a, b| d.high += high * ((a - a0).min(a1 - a).min(b - b0).min(b1 - b) / edge).clamp(0.0, 1.0));
    }

    /// Where two sheets meet: a dark line, one of them a little higher.
    pub fn joint(&mut self, lay: &Lay, from: [f32; 2], to: [f32; 2], wide: f32) {
        let soft = self.texel();
        let (d, long) = ([to[0] - from[0], to[1] - from[1]], (to[0] - from[0]).hypot(to[1] - from[1]));
        let reach = wide + 0.6;
        let area = [0, 1].map(|k| [from[k].min(to[k]) - reach, from[k].max(to[k]) + reach]);
        self.over(lay, area, |t, _, a, b| {
            let [x, y] = [a - from[0], b - from[1]];
            let on = (x * d[0] + y * d[1]) / long;
            if on < 0.0 || on > long {
                return;
            }
            let off = ((x * d[1] - y * d[0]) / long).abs();
            let line = ((wide * 0.5 - off) / soft + 0.5).clamp(0.0, 1.0);
            t.high -= 0.16 * line;
            t.light(1.0 - 0.5 * line);
            t.dull(0.8 * line);
        });
        // a level one lets rust run here and there
        if (d[1] / long).abs() < 0.1 {
            let mut x = area[0][0] + 1.0;
            while x < area[0][1] {
                let luck = chance(x, from[1]);
                self.trail(lay, [x, from[1]], 1.0 + 3.0 * luck, 0.3);
                x += 2.0 + 9.0 * luck;
            }
        }
    }

    /// Rust that a drop carried down from a point.
    fn trail(&mut self, lay: &Lay, [x, z]: [f32; 2], long: f32, wide: f32) {
        let rust = self.wear.rust;
        self.over(lay, [[x - wide, x + wide], [z - long, z]], |d, s, a, b| {
            if s.n.z.abs() > 0.8 {
                return;
            }
            let down = (z - b) / long;
            let side = 0.12 * (NOISE.at(b * 0.9 + x, x) - 0.5);
            let much = ramp((a - x - side).abs(), wide, wide * 0.2) * ramp(down, 1.0, 0.1) * ramp(down, -0.05, 0.05);
            d.mix(RUST, (1.5 * rust * much).min(0.6));
            d.dull(rust * much);
        });
    }

    /// A row of rivets from one point to another, about `apart`, each with a radius of `r`.
    pub fn rivets(&mut self, lay: &Lay, from: [f32; 2], to: [f32; 2], apart: f32, r: f32) {
        if lay.0.is_empty() {
            return;
        }
        let n = ((to[0] - from[0]).hypot(to[1] - from[1]) / apart).round().max(1.0) as i32;
        // where they are smaller than two texels they are a line of dots no more
        let soft = self.texel();
        for k in 0..=n {
            let [x, z] = [0, 1].map(|i| from[i] + (to[i] - from[i]) * k as f32 / n as f32);
            self.over(lay, around(x, z, r * 4.0, r * 4.0), |d, _, a, b| {
                let off = (a - x).hypot(b - z);
                let on = ((r - off) / soft + 0.5).clamp(0.0, 1.0);
                // (a little wider than it is, so that its rim is not ragged)
                let dome = (1.0 - (off / (r * 1.2)).powi(2)).max(0.0);
                d.high += r * 0.75 * dome * dome.sqrt();
                let ring = ramp(off, r * 1.9, r * 1.05) * (1.0 - on);
                d.light(1.0 - 0.3 * ring);
                d.dull(0.4 * ring);
            });
            let luck = chance(x + 3.0, z);
            if luck > 0.86 {
                self.trail(lay, [x, z], 0.8 + 26.0 * (luck - 0.86), r * 1.1);
            }
        }
    }

    /// Dirt that runs down from the upper border of an area: `colour`, `much` of it.
    pub fn runs(&mut self, lay: &Lay, area: Area, colour: Rgb, much: f32, seed: f32) {
        let [[a0, a1], [b0, b1]] = area;
        self.over(lay, area, |d, _, a, b| {
            if a < a0 || a > a1 || b > b1 || b < b0 {
                return;
            }
            let down = (b1 - b) / (b1 - b0);
            let way = NOISE.at(a * 0.45 + seed, seed);
            let line = NOISE.at(a * 1.9 + seed * 3.0, b * 0.05) * 0.65 + NOISE.at(a * 4.7 + seed, b * 0.08) * 0.35;
            let side = ramp((a - a0).min(a1 - a), 0.0, 0.5);
            let much = much * side * ramp(line, 0.42, 0.85) * (1.0 - down / (0.25 + way)).clamp(0.0, 1.0);
            d.mix(colour, much);
            d.dull(much * 0.7);
        });
    }

    /// Letters and figures, `high` units high, from `at` on. `narrow`: 1 for the plain width.
    pub fn write(&mut self, lay: &Lay, at: [f32; 2], high: f32, narrow: f32, text: &str, colour: Rgb) {
        self.write_by(lay, at, high, narrow, text, |d, much| d.mix(colour, much));
    }

    /// The same with whatever `ink` lays on a texel: `mix_second` for letters that change with the car.
    pub fn write_by(&mut self, lay: &Lay, at: [f32; 2], high: f32, narrow: f32, text: &str, ink: impl Fn(&mut Dab, f32)) {
        if lay.0.is_empty() {
            return;
        }
        let u = high / 6.0;
        let thick = u * 0.52 + 0.02;
        let soft = self.texel();
        let mut from = at[0];
        for ch in text.chars() {
            for line in crate::freight_model::letter(ch) {
                let p: Vec<[f32; 2]> = line.iter().map(|q| [from + q[0] * u * narrow, at[1] + q[1] * u]).collect();
                let ends = |k: usize| {
                    let all = p.iter().map(|q| q[k]);
                    [all.clone().fold(f32::MAX, f32::min) - thick - 0.2, all.fold(f32::MIN, f32::max) + thick + 0.2]
                };
                self.over(lay, [ends(0), ends(1)], |d, _, a, b| {
                    let near = p.windows(2).map(|w| {
                        let ([x, y], [dx, dy]) = ([a - w[0][0], b - w[0][1]], [w[1][0] - w[0][0], w[1][1] - w[0][1]]);
                        let t = ((x * dx + y * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
                        (x - dx * t).hypot(y - dy * t)
                    });
                    let much = ((thick - near.fold(f32::MAX, f32::min)) / soft + 0.5).clamp(0.0, 1.0);
                    // worn here and there
                    ink(d, much * (0.62 + 0.34 * ramp(NOISE.rough(a * 0.8, b * 0.8), 0.3, 0.55)));
                });
            }
            from += u * narrow * if ch == ' ' { 3.6 } else { 5.7 };
        }
    }
}

/// The mean of `r` texels to each side in both directions; only texels of the patch count.
fn blurred(from: &[f32], shows: &[u16], wide: usize, r: usize) -> Vec<f32> {
    let high = from.len() / wide;
    let pass = |from: &[f32], count: usize, long: usize, step: usize, jump: usize| {
        let mut out = vec![0.0; from.len()];
        for line in 0..count {
            let at = |k: usize| line * jump + k * step;
            let (mut sum, mut n) = (0.0, 0.0);
            let add = |k: usize, by: f32, sum: &mut f32, n: &mut f32| {
                if shows[at(k)] > 0 {
                    *sum += from[at(k)] * by;
                    *n += by;
                }
            };
            for k in 0..r.min(long) {
                add(k, 1.0, &mut sum, &mut n);
            }
            for k in 0..long {
                if k + r < long {
                    add(k + r, 1.0, &mut sum, &mut n);
                }
                if k > r {
                    add(k - r - 1, -1.0, &mut sum, &mut n);
                }
                out[at(k)] = if n > 0.5 { sum / n } else { 0.0 };
            }
        }
        out
    };
    let across = pass(from, high, wide, 1, wide);
    pass(&across, wide, high, wide, 1)
}

impl Canvas<'_> {
    /// Years on the line, then the shade.
    fn weather(&mut self) {
        let w = self.wear;
        let [wide, _] = self.patch.size;
        let px = self.patch.px;
        let high: Vec<f32> = self.dabs.iter().map(|d| d.high).collect();
        let close = blurred(&high, &self.shows, wide, (px * 0.22).round().max(1.0) as usize);
        let around = blurred(&high, &self.shows, wide, (px * 0.9).round().max(2.0) as usize);
        for i in 0..self.dabs.len() {
            if self.shows[i] == 0 {
                continue;
            }
            let (d, s) = (&mut self.dabs[i], &self.spots[i]);
            let [a, b] = s.flat;
            // (no dirt in what is too fine: it would be there from afar)
            let (small, big) = if d.fine { (0.0, 0.0) } else { (close[i] - high[i], around[i] - high[i]) };
            let hollow = (small * 2.2 + big * 1.1).clamp(0.0, 0.6);
            let crest = (-small * 2.4).clamp(0.0, 0.25);
            let up = s.n.z.max(0.0);
            let steep = 1.0 - s.n.z.abs();
            let noise = NOISE.rough(a * 0.42 + 13.0, b * 0.42 + s.at.y * 0.05);
            // dirt where no hand and no rain gets to
            let shut = 1.0 - s.near;
            let much = (w.grime * (hollow * 1.5 + shut * shut * 1.3 + shut * 0.25) * (0.55 + 0.9 * noise)).clamp(0.0, 0.85);
            d.mix(GRIME, much * 0.75);
            d.dull(much);
            // rust where water stays: in seams and behind rivets, in grains
            let grain = NOISE.at(a * 4.3 + 5.0, b * 4.3) * 0.6 + NOISE.at(a * 9.7, b * 9.7 + 31.0) * 0.4;
            let much = w.rust * ramp(hollow + 0.25 * shut, 0.02, 0.2) * ramp(grain + 0.3 * (noise - 0.5), 0.52, 0.74);
            d.mix(RUST, (much * 0.9).min(0.8));
            d.dull(much);
            // rain: broad and faint all over, and a few dark streaks
            if w.rain > 0.0 && steep > 0.2 {
                let broad = NOISE.rough(a * 0.33 + 3.0, b * 0.05 + 11.0) - 0.5;
                let line = NOISE.at(a * 2.9 + 17.0, b * 0.02 + 4.0) * 0.6 + NOISE.at(a * 7.1, b * 0.045) * 0.4;
                let streak = w.rain * steep * ramp(line, 0.66, 0.9) * NOISE.at(a * 0.5 + 40.0, b * 0.14);
                d.light(1.0 + 0.2 * w.rain * steep * broad);
                d.mirror *= 1.0 + 0.8 * w.rain * steep * broad;
                d.mix(GRIME, 0.5 * streak);
                d.dull(0.5 * streak);
            }
            // soot from the engine
            let much = (w.soot * up * up * (0.25 + 0.75 * NOISE.rough(a * 0.12, b * 0.3 + 90.0))).clamp(0.0, 0.8);
            d.mix(SOOT, much * 0.7);
            d.dull(much * 0.6);
            // dust from below, and on ledges
            let low = ramp(s.at.z, w.reach, w.reach - 14.0);
            let much = w.dust * (low * low * (0.3 + 0.65 * noise) + 0.22 * up * low);
            d.mix(DUST, much.clamp(0.0, 0.75));
            d.dull(much * 1.1);
            // edges and heads of rivets are rubbed
            let bare = ramp(s.edge + 0.5 * NOISE.rough(a * 1.3 + 7.0, b * 1.3), 0.42, 0.2);
            d.light(1.0 + 0.35 * w.edges * ramp(s.edge, 0.3, 0.05) + crest * w.edges);
            d.mix([128, 122, 114], 0.5 * w.edges * bare);
            // the shade itself
            let deep = 1.0 - (hollow * 0.9).min(0.5);
            let open = s.wide * (0.45 + 0.55 * s.near) * deep;
            // (as light is on the screen: about its root)
            let open = open.clamp(0.0, 1.0);
            let root = open.sqrt();
            let light = 1.0 - w.shade * (1.0 - root * root.sqrt().sqrt());
            d.light(light);
            let glint = 1.0 - w.shade * (1.0 - open);
            d.shine *= glint;
            d.mirror *= glint;
        }
    }
}

/// The painted surface of a car. The main colour is mixed in at the end, so that another one is quick.
pub struct Layers {
    /// Red, green and blue without the two colours, and in the alpha how much there is of the main
    /// one: a DDS file.
    first: Vec<u8>,
    /// How much there is of the second one, in the alpha of another. Empty: none.
    second: Vec<u8>,
}

/// The number for as much of a colour as was chosen.
const FULL: f32 = 200.0;

impl Layers {
    /// The picture for a main and a second colour.
    pub fn colour(&self, main: Rgb, second: Rgb) -> Picture {
        let table = |c: u8| -> [u16; 256] { std::array::from_fn(|k| (k as f32 * f32::from(c) / FULL * 8.0).round() as u16) };
        let (main, second) = (main.map(table), second.map(table));
        let Ok(mut first) = crate::dds::decode(&self.first) else { return Picture::Plain([1, 1], vec![main[0][200] as u8; 4]) };
        let other = crate::dds::decode(&self.second).ok();
        for (i, c) in first.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (b, o) = (usize::from(c[3]), other.as_ref().map_or(0, |o| usize::from(o.pixels[i * 4 + 3])));
            for k in 0..3 {
                c[k] = ((main[k][b] + second[k][o] + 4) / 8 + u16::from(c[k])).min(255) as u8;
            }
            c[3] = 255;
        }
        Picture::Packed(crate::dds::pack(first.width, first.height, &first.pixels))
    }
}

pub struct Baked {
    pub layers: Layers,
    pub normal: Picture,
    pub shine: Picture,
    pub mirror: Picture,
}

/// How a car is to be baked.
pub struct Plan<'a> {
    /// Of the picture. The shine and the reflection get one half as wide and high.
    pub size: [usize; 2],
    pub share: Share,
    /// Texels a unit at best.
    pub most: f32,
    /// Of these how many a part gets: less than 1 for what is seldom seen.
    pub fine: &'a dyn Fn(u8) -> f32,
    /// What throws shade but is not painted here, like the bogies.
    pub also: &'a [&'a Mesh],
    /// From this mesh on they come and go: doors, a load. They take shade from the others but throw
    /// none on them.
    pub loose: usize,
}

/// Paint the faces of `meshes`, which say by their `uvs` what part they are (see `mark`) and get their
/// places on the picture there. `paint` is called for each patch of the surface.
pub fn bake(meshes: &mut [&mut Mesh], plan: &Plan, paint: impl Fn(&mut Canvas)) -> Baked {
    let [wide, high] = plan.size;
    // the car itself, and for each loose mesh the car with it
    let solids: Vec<Solid> = {
        let fixed = || meshes.iter().take(plan.loose).map(|m| &**m).chain(plan.also.iter().copied());
        let triangles =
            |m: &Mesh| -> Vec<[Vec3; 3]> { m.triangles.iter().map(|t| t.map(|i| Vec3::from(m.positions[i as usize]))).collect() };
        let with = |k: Option<usize>| Solid::new(fixed().chain(k.map(|k| &*meshes[k])).flat_map(triangles));
        std::iter::once(with(None)).chain((plan.loose..meshes.len()).map(|k| with(Some(k)))).collect()
    };
    let solid = |mesh: usize| &solids[(mesh + 1).saturating_sub(plan.loose)];
    let seen = |mesh: usize, t: [Vec3; 3], n: Vec3| mesh >= plan.loose || rays::seen(&solids[0], t, n);
    let patches = unwrap(meshes, plan.share, plan.size, plan.most, plan.fine, seen);
    let mut used = vec![false; wide * high];
    // (one of them with the main colour in its alpha, one with the second)
    let (mut first, mut second) = (vec![0u8; wide * high * 4], Vec::new());
    let mut normal = [128, 128, 255, 255].repeat(wide * high);
    // the same without what is too fine to be seen from afar, if there is any
    let mut afar: Option<Vec<u8>> = None;
    let mut gloss = vec![[0u8; 3]; wide * high];
    for (seed, patch) in patches.iter().enumerate() {
        let mut c = Canvas::new(patch, plan.share);
        c.open(solid(patch.mesh), seed);
        c.edges();
        paint(&mut c);
        c.weather();
        let [w, h] = patch.size;
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if c.shows[i] == 0 {
                    continue;
                }
                let to = (patch.origin[1] + y) * wide + patch.origin[0] + x;
                let d = &c.dabs[i];
                used[to] = true;
                let byte = |v: f32| (v + 0.5).clamp(0.0, 255.0) as u8;
                let [r, g, b] = d.rgb.to_array().map(byte);
                first[to * 4..][..4].copy_from_slice(&[r, g, b, byte(d.body * FULL)]);
                if d.other > 0.0 {
                    second.resize(first.len(), 0);
                    second[to * 4 + 3] = byte(d.other * FULL);
                }
                gloss[to] = [byte(d.shine), byte(d.mirror), byte(d.mirror * (1.0 - 0.08 * d.cool))];
                // the slope between the neighbours that are there
                let side = |a: Option<usize>, b: Option<usize>| {
                    let has = |k: Option<usize>| k.filter(|&k| c.shows[k] > 0).map_or(d.high, |k| c.dabs[k].high);
                    (has(a) - has(b)) * 0.5 * patch.px
                };
                let up = patch.up() * d.lean;
                let lean =
                    [side((x > 0).then(|| i - 1), (x + 1 < w).then_some(i + 1)), side(i.checked_sub(w), (y + 1 < h).then_some(i + w))];
                let write = |normal: &mut [u8], [a, b]: [f32; 2]| {
                    let lean = [a + up.x, b + up.y, 1.0];
                    let long = (lean[0] * lean[0] + lean[1] * lean[1] + 1.0).sqrt();
                    for (n, v) in normal[to * 4..].iter_mut().zip(lean) {
                        *n = ((v / long * 0.5 + 0.5) * 255.0).round() as u8;
                    }
                    normal[to * 4 + 3] = 255 - byte(d.owner * 255.0);
                };
                write(&mut normal, lean);
                if d.fine && afar.is_none() {
                    afar = Some(normal.clone());
                }
                if let Some(afar) = &mut afar {
                    write(afar, if d.fine { [0.0; 2] } else { lean });
                }
            }
        }
    }
    spread(&used, wide, |to, from| {
        first.copy_within(from * 4..from * 4 + 4, to * 4);
        if !second.is_empty() {
            second[to * 4 + 3] = second[from * 4 + 3];
        }
        gloss[to] = gloss[from];
    });
    let flat = |p: &[u8]| if p.is_empty() { Vec::new() } else { crate::dds::pack_levels(wide, high, p, 1) };
    let layers = Layers { first: flat(&first), second: flat(&second) };
    let half = |k: usize| {
        let (w, h) = (wide / 2, high / 2);
        let mut out = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let at = y * 2 * wide + x * 2;
                let mean = |k: usize| {
                    let sum: u32 = [at, at + 1, at + wide, at + wide + 1].iter().map(|&i| u32::from(gloss[i][k])).sum();
                    ((sum + 2) / 4) as u8
                };
                // (the red of the reflection has its own)
                let v = mean(k);
                out.extend([if k == 1 { mean(2) } else { v }, v, v, 255]);
            }
        }
        Picture::Packed(crate::dds::pack(w, h, &out))
    };
    let relief = crate::dds::pack_calm(wide, high, &normal, afar.as_ref().unwrap_or(&normal), usize::MAX);
    Baked { normal: Picture::Packed(relief), shine: half(0), mirror: half(1), layers }
}

/// Fill the gaps in each row from both sides, so that nothing black gets into the smaller pictures.
fn spread(used: &[bool], wide: usize, mut copy: impl FnMut(usize, usize)) {
    for (y, row) in used.chunks(wide).enumerate() {
        let mut last: Option<usize> = None;
        let mut x = 0;
        while x < wide {
            if row[x] {
                last = Some(x);
                x += 1;
                continue;
            }
            let end = (x..wide).find(|&k| row[k]);
            for k in x..end.unwrap_or(wide) {
                let from = match (last, end) {
                    (Some(a), Some(b)) => {
                        if k - a <= b - k {
                            a
                        } else {
                            b
                        }
                    }
                    (Some(a), None) => a,
                    (None, Some(b)) => b,
                    (None, None) => break,
                };
                copy(y * wide + k, y * wide + from);
            }
            x = end.unwrap_or(wide);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::shapes::closed;
    use super::*;
    use macroquad::math::vec3;

    fn some_car() -> Mesh {
        let mut m = Mesh::default();
        shapes::block(&mut m, vec3(0.0, 0.0, 25.0), vec3(80.0, 30.0, 26.0), mark(1));
        shapes::drum(&mut m, vec3(-30.0, 0.0, 44.0), vec3(30.0, 0.0, 44.0), 8.0, 16, mark(2));
        for s in [-1.0, 1.0] {
            shapes::ladder(&mut m, vec3(s * 20.0, s * 16.0, 14.0), Vec3::Y * s, [4.0, 22.0], 6, alike(3));
            shapes::wall(&mut m, s, [16.0, 1.0], [[-39.0, 39.0], [13.0, 37.0]], &[around(5.0 * s, 25.0, 8.0, 8.0)], mark(4), mark(5));
        }
        m
    }

    fn plan(loose: usize) -> Plan<'static> {
        Plan { size: [1024, 512], share: Share::Turned, most: 11.0, fine: &|_| 1.0, also: &[], loose }
    }

    fn paint(c: &mut Canvas) {
        c.all(&[1, 4], |d, s| d.paint(s));
        c.all(&[2, 3, 5], |d, s| d.iron(s));
        let w = c.lay(&[4]);
        c.rivets(&w, [-30.0, 15.0], [30.0, 15.0], 1.2, 0.2);
        c.write(&w, [-20.0, 30.0], 3.0, 1.0, "157", [220, 200, 160]);
    }

    #[test]
    fn faces_get_places_that_do_not_touch_and_hidden_ones_none() {
        let mut m = some_car();
        assert_eq!(closed(&m), Ok(()));
        let count = m.triangles.len();
        let (w, h) = (1024, 512);
        let patches = unwrap(&mut [&mut m], Share::Turned, [w, h], 11.0, |_| 1.0, |_, t, _| t[0].z < 100.0);
        assert_eq!(m.triangles.len(), count);
        let mut taken = vec![false; w * h];
        for p in &patches {
            assert!(p.origin[0] + p.size[0] <= w && p.origin[1] + p.size[1] <= h);
            for y in p.origin[1]..p.origin[1] + p.size[1] {
                for x in p.origin[0]..p.origin[0] + p.size[0] {
                    assert!(!std::mem::replace(&mut taken[y * w + x], true), "two patches at {x} {y}");
                }
            }
            // a margin around the faces on all sides
            for c in p.triangles.iter().flatten() {
                let [a, b] = [0, 1].map(|k| c.on[k].min(p.size[k] as f32 - c.on[k]));
                assert!(a > 1.99 && b > 1.99, "{:?} of {:?}", c.on, p.size);
            }
            // as big on the picture as on the car, each in its proportions
            for t in &p.triangles {
                for i in 0..3 {
                    let (a, b) = (t[i], t[(i + 1) % 3]);
                    assert!((a.on.distance(b.on) / p.px - a.at.distance(b.at)).abs() < 0.05, "{a:?} {b:?}");
                }
            }
        }
        // the letters are on both sides, so both have the same place
        let side = |s: f32| {
            let all = m.triangles.iter().flatten().map(|&i| i as usize).filter(|&i| m.normals[i][1] == s && m.positions[i][1] == s * 16.0);
            let mut uvs: Vec<_> = all.map(|i| m.uvs[i].map(|v| (v * 4096.0).round() as i32)).collect();
            uvs.sort_unstable();
            uvs.dedup();
            uvs
        };
        assert!(side(1.0).len() > 8 && side(1.0) == side(-1.0));

        let mut m = some_car();
        let baked = bake(&mut [&mut m], &plan(1), paint);
        assert!(m.triangles.len() < count - 20, "of {count} triangles {} are left", m.triangles.len());
        assert!(m.uvs.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
        drop(baked);
    }

    #[test]
    fn a_car_comes_out_the_same_and_a_colour_changes_only_what_has_it() {
        let all = |c: u8| {
            let mut m = some_car();
            let b = bake(&mut [&mut m], &plan(1), paint);
            let bytes = |p: Picture| match p {
                Picture::Packed(b) => b,
                Picture::Plain(_, b) => b,
            };
            let colour = bytes(b.layers.colour([c, 60, 40], [0; 3]));
            let body: Vec<u8> = crate::dds::decode(&b.layers.first).unwrap().pixels.as_chunks::<4>().0.iter().map(|c| c[3]).collect();
            (colour, bytes(b.normal), bytes(b.shine), bytes(b.mirror), body)
        };
        let (a, b, other) = (all(80), all(80), all(180));
        assert!((&a.0, &a.1, &a.2, &a.3) == (&b.0, &b.1, &b.2, &b.3));
        assert!(a.1 == other.1 && a.2 == other.2 && a.3 == other.3 && a.0 != other.0);
        let first = |f: &[u8]| crate::dds::levels(f).unwrap().swap_remove(0).pixels;
        let (one, two) = (first(&a.0), first(&other.0));
        let free = (0..1024 * 512).filter(|&i| a.4[i] == 0 && i % 1024 / 4 == (i % 1024).saturating_sub(1) / 4);
        let mut changed = 0;
        for i in free {
            // (a block of 16 texels may have both)
            let (x, y) = (i % 1024 / 4 * 4, i / 1024 / 4 * 4);
            if (0..16).all(|k| a.4[(y + k / 4) * 1024 + x + k % 4] == 0) {
                assert_eq!(one[i * 4..][..4], two[i * 4..][..4]);
                changed += 1;
            }
        }
        assert!(changed > 1000);
    }

    #[test]
    fn a_mirrored_car_has_one_side_for_both_and_the_owners_colour_in_its_relief() {
        let mut m = Mesh::default();
        shapes::block(&mut m, vec3(0.0, 0.0, 25.0), vec3(80.0, 30.0, 26.0), mark(1));
        for s in [-1.0, 1.0] {
            shapes::wall(&mut m, s, [16.0, 1.0], [[-39.0, 39.0], [13.0, 37.0]], &[around(12.0, 25.0, 8.0, 8.0)], mark(4), mark(5));
        }
        let plan = Plan { share: Share::Mirrored, ..plan(1) };
        // (a mark near one end: it is to be there on both sides)
        let area = [[20.0, 30.0], [18.0, 32.0]];
        let baked = bake(&mut [&mut m], &plan, |c| {
            c.all(&[1, 4, 5], |d, s| d.stainless(s));
            let w = c.lay(&[4]);
            c.over(&w, area, |d, _, a, b| d.owner = cover(area, a, b, 0.1));
        });
        let Picture::Packed(relief) = &baked.normal else { panic!("packed") };
        let relief = crate::dds::levels(relief).unwrap().swap_remove(0);
        let mut seen = [[0; 2]; 2];
        for t in m.triangles.iter().filter(|t| m.positions[t[0] as usize][1].abs() > 15.99 && m.normals[t[0] as usize][1].abs() > 0.9) {
            for k in 1..2000 {
                let (a, b) = (NOISE.pick(k, 3), NOISE.pick(k, 9));
                let w = if a + b > 1.0 { [1.0 - a, 1.0 - b, a + b - 1.0] } else { [a, b, 1.0 - a - b] };
                let sum = |of: &dyn Fn(usize) -> f32| (0..3).map(|c| of(t[c] as usize) * w[c]).sum::<f32>();
                let (x, z) = (sum(&|i| m.positions[i][0]), sum(&|i| m.positions[i][2]));
                let [u, v] = [0, 1].map(|c| sum(&|i| m.uvs[i][c]));
                let [u, v] = [u * relief.width as f32, v * relief.height as f32].map(|v| v as usize);
                let alpha = relief.pixels[(v * relief.width + u) * 4 + 3];
                let deep = (x - area[0][0]).min(area[0][1] - x).min(z - area[1][0]).min(area[1][1] - z);
                if deep.abs() > 0.8 {
                    assert_eq!(alpha < 128, deep > 0.0, "at {x} {z}");
                    seen[usize::from(m.normals[t[0] as usize][1] > 0.0)][usize::from(deep > 0.0)] += 1;
                }
            }
        }
        assert!(seen.iter().flatten().all(|&n| n > 100), "{seen:?}");
    }

    /// `cargo test --release --lib how_long -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement"]
    fn how_long_a_car_takes() {
        let best = |what: &dyn Fn() -> usize| {
            let one = |_| {
                let start = std::time::Instant::now();
                (what(), start.elapsed().as_secs_f32() * 1000.0).1
            };
            (0..8).map(one).fold(f32::MAX, f32::min)
        };
        let coach = best(&|| crate::heavy_coach::build(98.3, 1.65).meshes.len());
        let tank = best(&|| crate::tank_car::build(103.8, 49.5).meshes.len());
        let layers = crate::heavy_coach::build(98.3, 1.65).baked.layers;
        let colour = best(&|| usize::from(matches!(layers.colour([90, 60, 40], [0; 3]), Picture::Packed(_))));
        eprintln!("the coach {coach:.0} ms, the tank car {tank:.0} ms, another colour {colour:.1} ms");
    }

    #[test]
    fn a_ladder_and_an_opening_leave_shade_on_the_wall() {
        let mut m = some_car();
        let patches = unwrap(&mut [&mut m], Share::Turned, [1024, 512], 11.0, |_| 1.0, |_, _, _| true);
        let all = some_car();
        let solid = Solid::new(all.triangles.iter().map(|t| t.map(|i| Vec3::from(all.positions[i as usize]))));
        let mut found = 0;
        for (k, p) in patches.iter().enumerate().filter(|(_, p)| p.part == 4 && p.triangles[0][0].n.y < -0.9) {
            let mut c = Canvas::new(p, Share::Turned);
            c.open(&solid, k);
            c.edges();
            let near = |x: f32, z: f32| {
                let on = c.spots.iter().zip(&c.shows).filter(|(_, s)| **s > 0).map(|(s, _)| s);
                *on.min_by(|a, b| (a.at.x - x).hypot(a.at.z - z).total_cmp(&(b.at.x - x).hypot(b.at.z - z))).unwrap()
            };
            // (this side has its ladder at -20, its opening from -9 to -1)
            let (open, ladder, rim) = (near(20.0, 25.0), near(-20.0, 25.0), near(-9.02, 25.0));
            assert!(open.wide > 0.95 && ladder.near < open.near - 0.1, "{open:?} {ladder:?}");
            assert!(rim.edge < 0.2 && open.edge > 2.0, "{rim:?} {open:?}");
            found += 1;
        }
        assert_eq!(found, 1);
    }
}
