//! Flat cars from before 1900, each with one of three loads. They have wheels of their own like those of
//! `early_freight`, with the same axes and units.
//!
//! The American one, of wood on two bogies, is after number 22281 of the Northern Pacific, photographed
//! with a fir log about 1895. What stands on it is after others of its time: the low boards for goods
//! after the flat cars of the Philadelphia, Wilmington & Baltimore at Grays Ferry, about 1870; the stakes
//! and timbers for steel after the car with girders in Locomotive Engineering, 1896; the blocks for logs
//! after the fir logs for the World's Fair in Chicago, 1893.
//!
//! The European one is after number 8527 of the Swiss Northeastern Railway, 1898, with low sides and a
//! hut for the brakeman.
use crate::bake::shapes::{bar, block, both, drum, grab, loft, plate, rods, turned, wall, wheel};
use crate::bake::stuff::{Boards, GRIME, NOISE, RUST, chance, ramp};
use crate::bake::{Built, Canvas, Dab, Plan, Share, Spot, Wear, alike, bake, mark};
use crate::early_freight::{BARE, WHITE, worn};
use crate::early_model::{
    ALOFT, AXLE, COIL, FLOOR, IRON, Places, SOLE, STEP, Wheels, archbar, batten, buffer, chain, coil, guard, lift, link, paint_wheels,
    pair, row, shoe, turned_to, width,
};
use crate::goods::crates::{CASK, Crate, barrel, cask, letters, planked};
use crate::goods::logs::{Log, bark, cut, log};
use crate::goods::{fresh, skin};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Steel,
    Goods,
    Logs,
}

/// The game's cars that ours take the place of.
const CARS: &[(&str, Load)] = &[("steel_car", Load::Steel), ("goods_car", Load::Goods), ("lumber_car", Load::Logs)];

/// What the game's car `file` carries, if it is one of its first cars, or the name of both.
pub(crate) fn load(file: &str) -> Option<Load> {
    let stem = crate::assets::stem(file).to_ascii_lowercase();
    let name = stem.strip_suffix("_v1").unwrap_or(&stem);
    CARS.iter().find(|c| c.0 == name).map(|c| c.1)
}

impl Load {
    /// The colour its car is sold in.
    pub(crate) fn paint(self, european: bool) -> Rgb {
        match self {
            Self::Steel if european => [92, 108, 122],
            Self::Goods if european => [146, 52, 38],
            Self::Logs if european => [62, 98, 68],
            Self::Steel => [156, 54, 40],
            Self::Goods => [54, 92, 122],
            Self::Logs => [150, 98, 44],
        }
    }
}

const SPRING: u8 = 20;
const SIDE: u8 = 40;
const END: u8 = 41;
const DECK: u8 = 42;
const POCKET: u8 = 43;
const STRAP: u8 = 44;
const INSIDE: u8 = 45;
const STAKE: u8 = 46;
/// The hut: outside, inside, its roof and the glass.
const HUT: u8 = 47;
const ROOM: u8 = 48;
const ROOF: u8 = 49;
const GLASS: u8 = 50;
const FRAME: u8 = 51;
/// The load.
const TIMBER: u8 = 60;
const CHAIN: u8 = 61;
const RAIL: u8 = 62;
const BEAM: u8 = 63;
const CRATE: u8 = 64;
const BARREL: u8 = 65;
const LID: u8 = 66;
const CANVAS: u8 = 67;
const ROPE: u8 = 68;
const WHEEL: u8 = 69;
const BARK: u8 = 70;
const STUMP: u8 = 79;
const CUT: u8 = 80;

/// How long the hut is, and the width of a board of the floor.
const HUT_LONG: f32 = 10.4;
const BOARD: f32 = 2.4;

pub(crate) fn places(load: Load, length: f32, top: f32, european: bool) -> Places {
    Places { wall: 0.0, axles: Flat::new(load, length, top, european).axles, doors: Vec::new() }
}

struct Flat {
    load: Load,
    european: bool,
    half: f32,
    /// Half the length and half the width of the floor, and its upper side.
    body: f32,
    side: f32,
    deck: f32,
    /// The rim of the low sides, and the roof of the hut.
    rim: f32,
    top: f32,
    axles: Vec<f32>,
    logs: Vec<Log>,
    crates: Vec<Crate>,
    /// The middles of the barrels' feet.
    barrels: Vec<Vec3>,
    /// From where to where there is a canvas over the goods, and where big wheels stand.
    canvas: Option<[f32; 2]>,
    wheels: Option<f32>,
}

impl Flat {
    fn new(load: Load, length: f32, top: f32, european: bool) -> Self {
        let half = length * 0.5;
        let (pin, by) = (half - 16.0, 6.6);
        let (body, side, deck, axles) = if european {
            (half - 4.8, 15.4, 13.6, vec![-half * 0.5, half * 0.5])
        } else {
            (half - 3.6, 16.2, 15.0, vec![-pin - by, -pin + by, pin - by, pin + by])
        };
        let (logs, crates, barrels) = Default::default();
        let mut c = Self {
            load,
            european,
            half,
            body,
            side,
            deck,
            rim: deck + if european { 4.8 } else { 5.0 },
            top,
            axles,
            logs,
            crates,
            barrels,
            canvas: None,
            wheels: None,
        };
        match load {
            Load::Logs => c.logs = c.felled(),
            Load::Goods => c.stow(),
            Load::Steel => {}
        }
        c
    }

    fn pin(&self) -> f32 {
        self.half - 16.0
    }

    /// How much more room there is over the floor than behind the lowest engines.
    fn more(&self) -> f32 {
        self.top - 40.9
    }

    /// From where to where a load may lie.
    fn bed(&self) -> [f32; 2] {
        let end = if self.boarded() { self.body - 3.6 } else { self.body - 1.0 };
        if self.european { [-self.body + 1.4, self.body - HUT_LONG - 0.8] } else { [-end, end] }
    }

    /// Has the American one low boards around its floor?
    fn boarded(&self) -> bool {
        !self.european && self.load == Load::Goods
    }

    /// Where timbers lie across it, under the load.
    fn timbers(&self) -> Vec<f32> {
        let [a, b] = self.bed();
        let all: &[f32] = if self.load == Load::Logs { &[0.14, 0.86] } else { &[0.14, 0.5, 0.86] };
        all.iter().map(|t| a + (b - a) * t).collect()
    }

    /// The pockets with a stake in them, as many at one end as at the other.
    fn staked(&self) -> Vec<f32> {
        let pockets = self.pockets();
        let n = pockets.len();
        let third = (n as f32 / 3.0).round() as usize;
        let stakes = if n % 2 == 1 { vec![1, n / 2, n - 2] } else { vec![1, third, n - 1 - third, n - 2] };
        stakes.into_iter().map(|k| pockets[k]).collect()
    }

    /// The pockets for stakes along a side.
    fn pockets(&self) -> Vec<f32> {
        let n = (self.body * 2.0 / 11.4).round() as i32;
        row(n, (self.body * 2.0 - 6.0) / (n - 1) as f32)
    }

    /// Where the sides of the European one are parted, from one end to the other.
    fn posts(&self) -> Vec<f32> {
        let [a, b] = [-self.body, self.body - HUT_LONG];
        let n = ((b - a) / 34.0).round().max(2.0);
        (0..=n as i32).map(|k| a + (b - a) * k as f32 / n).collect()
    }

    /// Stakes for logs.
    fn stakes(&self) -> Vec<f32> {
        let [a, b] = self.bed();
        let n = if b - a > 80.0 { 4 } else { 3 };
        (0..n).map(|k| a + 6.0 + (b - a - 12.0) * k as f32 / (n - 1) as f32).collect()
    }

    /// One log of a very old fir, or six of a younger wood.
    fn felled(&self) -> Vec<Log> {
        let [a, b] = self.bed();
        let base = self.deck + 1.8;
        if !self.european {
            let r = 12.2 + 0.3 * self.more();
            return vec![Log {
                from: vec3(a + 1.6, 0.0, base + r * 0.97),
                to: vec3(b - 0.8, 0.5, base + r * 0.97 - 0.9),
                r: [r, r - 1.2],
                seed: 7.0,
            }];
        }
        // across, up, thickness at both ends, how much it is shorter there
        let rows = [
            [-8.6, 4.3, 4.3, 3.8, 0.2, 2.4],
            [0.1, 4.0, 3.7, 4.2, 2.0, 0.6],
            [8.5, 4.3, 4.0, 4.4, 1.0, 0.0],
            [-4.4, 11.4, 3.7, 4.2, 1.6, 1.2],
            [4.3, 11.5, 4.3, 3.7, 0.0, 3.0],
            [-0.4, 18.4, 3.9, 3.4, 2.6, 4.0],
        ];
        let logs = rows.iter().enumerate().map(|(k, &[y, z, from, to, short, other])| Log {
            from: vec3(a + short, y, base + z),
            to: vec3(b - other, y + 0.5 * (chance(k as f32, 4.0) - 0.5), base + z),
            r: [from, to],
            seed: k as f32 * 11.0 + 5.0,
        });
        logs.collect()
    }

    /// Crates, barrels, wheels and something under a canvas, as many as there is room for.
    fn stow(&mut self) {
        let [a, b] = self.bed();
        let floor = self.deck;
        let more = 1.0 + 0.02 * self.more();
        let wide = if self.european { 13.4 } else { 14.2 };
        let mut crates = Vec::new();
        let mut put = |mid: [f32; 2], foot: f32, size: [f32; 3], style: u8, text: [&'static str; 2]| {
            let tint = chance(mid[0] + 2.0, mid[1] + foot);
            crates.push(Crate { mid: vec3(mid[0], mid[1], foot + size[2] * 0.5), size: size.into(), style, tint, text });
        };
        // two layers of crates at one end
        let big = 15.2;
        let (h, lower) = (13.2 * more, 10.8 * more);
        let y = wide * 0.5 + 0.1;
        put([a + big * 0.5, y], floor, [big, wide - 0.6, h], 1, ["TOOLS", "NET 640"]);
        put([a + big * 0.5 + 0.5, -y], floor, [big - 1.0, wide - 0.8, lower], 0, ["PARTS", "NO 12"]);
        put([a + 6.8, y - 0.8], floor + h, [11.6, 10.6, 8.0 * more], 0, ["GLASS", "THIS SIDE UP"]);
        put([a + 8.4, -y + 0.4], floor + lower, [10.4, 11.4, 7.2 * more], 2, ["HARDWARE", "GROSS 310"]);
        let mut from = a + big + 1.0;
        // barrels in two rows across, as many more as there is room for
        let mut barrels = Vec::new();
        let r = CASK[0];
        let lots = if b - from > 56.0 { 3 } else { 2 };
        for k in 0..lots {
            for j in 0..3 {
                let luck = chance(k as f32 + 1.0, j as f32);
                let off = if k % 2 == 0 { 0.0 } else { 1.2 };
                barrels.push(vec3(from + r + 8.0 * k as f32, (j as f32 - 1.0) * 8.6 + off + 0.6 * luck - 0.9, floor));
            }
        }
        from += 8.0 * lots as f32 + 0.8;
        // the wheels, then the canvas; on a long car more crates between them
        self.wheels = Some(from + 5.6);
        from += 12.4;
        if b - from > 34.0 {
            put([from + 7.0, y], floor, [13.4, wide - 1.0, 11.6 * more], 0, ["MACHINERY", "HANDLE WITH CARE"]);
            put([from + 7.0, -y], floor, [13.0, wide - 0.6, 13.8 * more], 1, ["PUMPS", "NO 7"]);
            from += 15.0;
        }
        if b - from > 15.0 {
            self.canvas = Some([from, b - 0.4]);
        } else if b - from > 8.0 {
            let long = b - from - 0.8;
            put([from + long * 0.5, y], floor, [long, wide - 1.2, 14.4 * more], 1, ["LAMPS", "FRAGILE"]);
            put([from + long * 0.5, -y], floor, [long - 0.6, wide - 0.8, 11.0 * more], 2, ["STOVES", "NO 31"]);
            put([from + long * 0.46, -y + 1.0], floor + 11.0 * more, [long * 0.8, 9.6, 6.4 * more], 0, ["SOAP", "NET 90"]);
        }
        (self.crates, self.barrels) = (crates, barrels);
    }
}

fn shell(c: &Flat) -> Mesh {
    let mut mesh = Mesh::default();
    if c.european {
        european(&mut mesh, c)
    } else {
        american(&mut mesh, c)
    }
    mesh
}

/// The boards of the floor across the car: each ends where it likes.
fn floor(m: &mut Mesh, [a, b]: [f32; 2], wide: f32, top: f32) {
    block(m, vec3((a + b) * 0.5, 0.0, top - 1.0), vec3(b - a - 0.2, wide * 2.0 - 1.0, 0.6), mark(FLOOR));
    let n = ((b - a) / BOARD).round();
    let w = (b - a) / n;
    for k in 0..n as i32 {
        let [one, other, up] = [3.0, 5.0, 8.0].map(|s| chance(k as f32, s) - 0.5);
        let x = a + (k as f32 + 0.5) * w;
        let (y0, y1) = (-wide + 0.5 * one, wide + 0.5 * other);
        block(m, vec3(x, (y0 + y1) * 0.5, top - 0.4 + 0.1 * up), vec3(w - 0.16, y1 - y0, 0.8), mark(DECK));
    }
}

fn american(m: &mut Mesh, c: &Flat) {
    let y = c.side - 0.5;
    let beam = c.body;
    let (low, high) = (LOW, c.deck - 0.8);
    let mid = (low + high) * 0.5;
    floor(m, [-beam - 0.6, beam + 0.6], if c.boarded() { c.side - 1.0 } else { c.side }, c.deck);
    // clear of the wheels; the rods run between these
    let q = c.pin() - 12.8;
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        bar(m, at(-beam, y - 0.9, mid), at(beam, y - 0.9, mid), Vec3::Z, [1.8, high - low], mark(SIDE));
        for w in [3.0, 9.2] {
            bar(m, at(-beam + 1.0, w, mid + 0.4), at(beam - 1.0, w, mid + 0.4), Vec3::Z, [1.6, high - low - 0.8], mark(SOLE));
        }
        block(m, at(beam + 0.5, 0.0, mid - 0.1), vec3(2.4, c.side * 2.0 + 0.6, high - low + 0.2), mark(END));
        for w in [5.8, 12.8] {
            let line = [at(-beam, w, 11.0), at(-c.pin(), w, 10.2), at(-q, w, 6.3), at(q, w, 6.3), at(c.pin(), w, 10.2), at(beam, w, 11.0)];
            rods(m, &line, 0.36, mark(IRON));
            drum(m, at(-2.0, w, 6.3), at(2.0, w, 6.3), 0.72, 6, alike(IRON));
            // their nuts on the end
            for t in [-1.0, 1.0] {
                drum(m, at(beam + 1.6, t * w, 11.3), at(beam + 2.2, t * w, 11.3), 0.95, 8, alike(IRON));
            }
        }
        for x in [-q, q] {
            block(m, at(x, y * 0.5, 9.6), vec3(2.2, y - 0.6, 1.8), alike(SOLE));
            for w in [5.8, 12.8] {
                block(m, at(x, w, 7.6), vec3(1.0, 1.3, 2.6), alike(IRON));
            }
        }
        block(m, at(c.pin(), y * 0.5, 9.9), vec3(3.4, y - 0.4, 1.6), alike(SOLE));
        link(m, s, c.half, 11.2);
        for t in [-1.0, 1.0] {
            // blocks that take the push
            block(m, at(beam + 1.9, t * 4.0, 11.9), vec3(1.4, 2.0, 3.0), alike(SOLE));
            let x = t * (beam - 2.2);
            let step = [at(x - 1.5, y - 0.3, low + 0.3), at(x - 1.5, y, 6.6), at(x + 1.5, y, 6.6), at(x + 1.5, y - 0.3, low + 0.3)];
            rods(m, &step, 0.28, alike(IRON));
            // a plate of iron at the corner
            block(m, at(t * (beam - 0.2), y + 0.05, mid), vec3(1.5, 0.5, high - low), alike(STRAP));
            grab(m, at(x - t * 1.6, y, mid + 0.5), Vec3::X, Vec3::Y * s, [3.6, 0.9], 0.2, alike(IRON));
        }
        grab(m, at(beam + 1.7, 12.0, mid + 0.6), Vec3::Y, Vec3::X * s, [3.8, 0.8], 0.2, alike(IRON));
        for x in c.pockets() {
            // cast pockets for stakes, with a bolt on each side
            block(m, at(x, y + 0.5, mid + 0.35), vec3(2.3, 1.1, 2.7), alike(POCKET));
            block(m, at(x, y + 0.12, mid + 0.35), vec3(4.3, 0.4, 2.1), alike(POCKET));
        }
        // the rods of the brake
        rods(m, &[at(-c.pin() + 6.0, 2.0, 8.0), at(0.0, 2.2, 8.2), at(c.pin() - 6.0, 2.0, 8.0)], 0.28, mark(IRON));
    }
    furnish(m, c);
    // the hand brake: a staff with its wheel, in a step below and a plate on the floor
    let (x, w, top) = (beam + 1.5, 8.4, c.deck + 12.6);
    rods(m, &[vec3(x, w, 8.6), vec3(x, w, top)], 0.34, mark(IRON));
    wheel(m, vec3(x, w, top + 0.2), Vec3::Z, 2.7, mark(IRON));
    block(m, vec3(x - 0.4, w, 8.8), vec3(2.2, 1.6, 0.5), mark(IRON));
    block(m, vec3(x - 0.9, w, c.deck - 0.4), vec3(3.0, 2.0, 0.7), mark(IRON));
    drum(m, vec3(x, w, c.deck), vec3(x, w, c.deck + 0.8), 1.0, 8, mark(IRON));
}

fn european(m: &mut Mesh, c: &Flat) {
    let beam = c.half - 4.4;
    let y = 13.8;
    floor(m, [-c.body, c.body], c.side - 0.6, c.deck);
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        // beams of rolled iron: a web between two flanges
        bar(m, at(-beam, y - 0.5, 11.2), at(beam, y - 0.5, 11.2), Vec3::Z, [0.7, 2.9], mark(SOLE));
        for z in [9.8, 12.5] {
            bar(m, at(-beam, y - 0.1, z), at(beam, y - 0.1, z), Vec3::Z, [1.5, 0.4], mark(SOLE));
        }
        block(m, at(beam - 0.3, 0.0, 11.2), vec3(1.6, c.side * 2.0 - 0.8, 3.3), mark(SOLE));
        for w in [4.0, 8.4] {
            bar(m, at(-beam, w, 11.4), at(beam, w, 11.4), Vec3::Z, [1.2, 2.4], mark(SOLE));
        }
        for t in [-1.0, 1.0] {
            buffer(m, at(beam + 0.4, t * 9.6, 11.4), Vec3::X * s, c.half - beam - 0.4, true);
            // brackets carry the floor outside the beam
            for x in [0.16, 0.5, 0.84] {
                let p = |y: f32, z: f32| at(t * x * c.body - 0.25, y, z);
                let bracket = [p(y, 12.9), p(c.side - 0.2, 12.9), p(c.side - 0.2, 12.2), p(y, 10.2)];
                plate(m, &bracket, (at(1.0, 0.0, 0.0) - at(0.0, 0.0, 0.0)) * 0.5, alike(IRON), alike(IRON));
            }
        }
        block(m, at(beam + 1.0, 0.0, 11.2), vec3(1.6, 1.6, 1.7), alike(IRON));
        bar(m, at(beam + 1.6, 0.0, 11.2), at(c.half - 0.2, 0.0, 10.8), Vec3::Z, [0.9, 0.7], alike(IRON));
        chain(m, at(c.half - 0.5, 0.0, 10.7), at(c.half + 0.1, 0.0, 6.5));
        // the brake: a shaft across in the middle and rods to both axles
        for t in [-1.0, 1.0] {
            bar(m, at(t * 3.2, y - 1.0, 10.2), at(0.0, y - 1.0, 6.8), Vec3::Y, [0.9, 0.4], alike(IRON));
            rods(m, &[at(0.0, 7.0, 7.2 + t * 0.8), at(t * (c.axles[1] - 5.6), 7.0, 5.6)], 0.34, alike(IRON));
        }
        rods(m, &[at(0.0, 0.0, 7.2), at(0.0, y - 0.4, 7.2)], 0.5, alike(IRON));
        sides(m, c, s);
    }
    // the low end: two boards between posts of iron
    let z = (c.deck + c.rim) * 0.5;
    block(m, vec3(-c.body + 0.5, 0.0, z), vec3(0.9, c.side * 2.0 - 1.6, c.rim - c.deck), mark(END));
    for w in [-9.0, 0.0, 9.0] {
        block(m, vec3(-c.body, w, z - 0.8), vec3(0.5, 1.3, c.rim - c.deck + 1.6), alike(STRAP));
    }
    hut(m, c);
    if c.load == Load::Logs {
        for (x, s) in c.stakes().into_iter().flat_map(|x| [(x, -1.0), (x, 1.0)]) {
            // stakes of iron in the floor, which a chain holds together over the logs
            let at = |w: f32, z: f32| vec3(x, s * w, z);
            bar(m, at(13.3, c.deck - 0.4), at(13.1, c.deck + 17.0), Vec3::X, [1.3, 1.5], alike(STAKE));
            block(m, at(13.1, c.deck + 0.5), vec3(2.6, 2.4, 1.2), alike(STAKE));
        }
    }
}

/// The low sides: flaps of two boards that hang from hinges on the beam, with posts between them.
fn sides(m: &mut Mesh, c: &Flat, s: f32) {
    let posts = c.posts();
    let (y, rim, deck) = (c.side, c.rim, c.deck);
    let mid = (rim + deck) * 0.5;
    let at = |x: f32, y: f32, z: f32| vec3(x, s * y, z);
    for p in posts.windows(2) {
        let (a, b) = (p[0] + 0.7, p[1] - 0.7);
        block(m, at((a + b) * 0.5, y - 0.45, mid), vec3(b - a, 0.9, rim - deck), mark(SIDE));
        bare_inside(m, s);
        bar(m, at(a, y - 0.45, rim + 0.1), at(b, y - 0.45, rim + 0.1), Vec3::Z, [1.1, 0.3], mark(STRAP));
        let n = ((b - a) / 11.0).round();
        for k in 0..n as i32 {
            // the hinges
            let x = a + (b - a) * (k as f32 + 0.5) / n;
            bar(m, at(x, y + 0.1, deck - 0.9), at(x, y + 0.1, deck + 1.2), Vec3::X, [0.4, 1.0], alike(STRAP));
            drum(m, at(x - 0.9, y + 0.1, deck - 0.9), at(x + 0.9, y + 0.1, deck - 0.9), 0.55, 6, alike(IRON));
        }
        // the long bar that locks the flap, in its eyes, with a handle at one end
        let z = deck - 2.0;
        rods(m, &[at(a + 1.6, y + 0.5, z), at(b - 1.6, y + 0.5, z)], 0.28, mark(IRON));
        for x in [a + 2.2, (a + b) * 0.5, b - 2.2] {
            block(m, at(x, y, z), vec3(0.7, 1.4, 0.9), alike(IRON));
        }
        rods(m, &[at(a + 1.7, y + 0.5, z), at(a + 1.7, y + 0.8, z - 1.9)], 0.3, alike(IRON));
    }
    for &x in &posts {
        let x = x.clamp(-c.body + 0.5, c.body - HUT_LONG - 0.5);
        block(m, at(x, y - 0.2, mid - 0.2), vec3(1.2, 1.5, rim - deck + 1.4), alike(STRAP));
    }
}

/// The hut at one end, open on both sides, with a seat over the floor and the crank of the brake.
fn hut(m: &mut Mesh, c: &Flat) {
    let (x0, x1) = (c.body - HUT_LONG, c.body);
    let (y, foot, eave) = (c.side - 0.6, c.deck, c.top - 1.9);
    const THICK: f32 = 0.7;
    // its sides with the doorways
    let door = [[x0 + 1.9, x1 - 1.9], [foot + 0.4, eave - 2.6]];
    for s in [-1.0, 1.0] {
        wall(m, s, [y, THICK], [[x0, x1], [foot - 0.4, eave + 0.3]], &[door], mark(HUT), mark(ROOM));
        // a rail to hold on beside it and one across, a step below
        for x in [x0 + 1.1, x1 - 1.1] {
            grab(m, vec3(x, s * y, foot + 11.0), Vec3::Z, Vec3::Y * s, [8.0, 0.9], 0.22, alike(IRON));
        }
        let mid = (x0 + x1) * 0.5;
        block(m, vec3(mid, s * (y + 0.6), 7.0), vec3(6.4, 2.4, 0.5), alike(STEP));
        for t in [-1.0, 1.0] {
            rods(
                m,
                &[
                    vec3(mid + t * 2.8, s * (y - 1.0), 12.4),
                    vec3(mid + t * 2.8, s * (y - 0.2), 6.9),
                    vec3(mid + t * 2.8, s * (y + 1.6), 6.9),
                ],
                0.28,
                alike(IRON),
            );
        }
        // the corners
        for x in [x0 + 0.1, x1 - 0.1] {
            bar(m, vec3(x, s * (y - 0.1), foot - 0.6), vec3(x, s * (y - 0.1), eave + 0.2), Vec3::X, [1.1, 1.1], mark(FRAME));
        }
    }
    // across: a wall with a window to each side
    let (sill, head) = (foot + (eave - foot) * 0.52, eave - 2.4);
    let (inner, post) = (y - THICK + 0.1, 6.2);
    for (x, s) in [(x0 + THICK * 0.5, -1.0), (x1 - THICK * 0.5, 1.0)] {
        let mut piece = |y: [f32; 2], z: [f32; 2]| {
            let (mid, size) = (vec3(x, (y[0] + y[1]) * 0.5, (z[0] + z[1]) * 0.5), vec3(THICK, y[1] - y[0], z[1] - z[0]));
            block(m, mid, size, mark(HUT));
            let from = m.normals.len() - 24;
            for (n, uv) in m.normals[from..].iter().zip(&mut m.uvs[from..]) {
                if n[0] * s < 0.9 {
                    *uv = mark(ROOM);
                }
            }
        };
        piece([-inner, inner], [foot - 0.4, sill]);
        piece([-inner, inner], [head, eave + 0.2]);
        piece([-inner, -post], [sill, head]);
        piece([post, inner], [sill, head]);
        block(m, vec3(x, 0.0, (sill + head) * 0.5), vec3(0.3, post * 2.0, head - sill), mark(GLASS));
        for (y, z, size) in [
            (0.0, sill, [post * 2.0 + 1.4, 0.7]),
            (0.0, head, [post * 2.0 + 1.4, 0.7]),
            (-post, (sill + head) * 0.5, [0.7, head - sill]),
            (post, (sill + head) * 0.5, [0.7, head - sill]),
            (0.0, (sill + head) * 0.5, [0.5, head - sill]),
        ] {
            block(m, vec3(x + s * 0.3, y, z), vec3(0.6, size[0], size[1]), mark(FRAME));
        }
    }
    // the gables under the round roof
    let arch = |w: f32, up: f32| -> Vec<(f32, f32)> {
        let rise = c.top - eave - 0.5;
        let mut half = vec![(w, eave - 0.1 + up), (w, eave + 0.45 + up)];
        half.extend([0.72f32, 0.4, 0.0].map(|t| (w * t, eave + 0.45 + up + rise * (1.0 - t * t))));
        both(&half)
    };
    let roof = arch(y + 1.1, 0.0);
    let last = roof.len() - 1;
    loft(
        m,
        [x0 - 1.0, x1 + 1.0],
        [&roof, &roof],
        |i| i > 1 && i < last - 1,
        |i| if i == last { mark(ROOM) } else { mark(ROOF) },
        mark(ROOF),
    );
    // the seat, and the column of the brake with its crank
    block(m, vec3(x1 - 2.6, 0.0, foot + 6.2), vec3(3.8, inner * 2.0, 0.8), mark(ROOM));
    rods(m, &[vec3(x0 + 2.4, 4.0, foot), vec3(x0 + 2.4, 4.0, foot + 13.0)], 0.45, mark(IRON));
    rods(m, &[vec3(x0 + 2.4, 1.6, foot + 13.0), vec3(x0 + 2.4, 6.4, foot + 13.0), vec3(x0 + 2.4, 6.4, foot + 15.0)], 0.34, mark(IRON));
}

fn cargo(c: &Flat) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    match c.load {
        Load::Steel => steel(m, c),
        Load::Logs => timber(m, c),
        Load::Goods => goods(m, c),
    }
    mesh
}

fn timber(m: &mut Mesh, c: &Flat) {
    let base = c.deck;
    if c.european {
        for x in c.stakes() {
            bar(m, vec3(x + 2.0, -12.6, base + 0.9), vec3(x + 2.0, 12.6, base + 0.9), Vec3::Z, [2.0, 1.8], alike(TIMBER));
        }
        // chains from stake to stake
        for x in c.stakes() {
            let line = [
                (-13.1, base + 15.8),
                (-8.6, base + 17.6),
                (-3.0, base + 24.2),
                (2.4, base + 24.2),
                (8.6, base + 17.6),
                (13.1, base + 15.8),
            ];
            rods(m, &line.map(|(y, z)| vec3(x, y, z)), 0.34, mark(CHAIN));
        }
        for (k, l) in c.logs.iter().enumerate() {
            log(m, l, 12, [BARK + k as u8, CUT + k as u8]);
        }
        return;
    }
    fir(m, &c.logs[0]);
}

/// The trunk of an old tree: wider at its foot, with ridges along it and the stumps of two branches.
fn fir(m: &mut Mesh, l: &Log) {
    const SIDES: usize = 28;
    let ring = |t: f32| {
        let mid = l.from.lerp(l.to, t);
        let bare = if t <= 0.0 || t >= 1.0 { 0.95 } else { 1.0 };
        let r = (l.r[0] + (l.r[1] - l.r[0]) * t) * (1.0 + 0.05 * ramp(t, 0.16, 0.0)) * bare;
        let round = |i: usize| {
            let a = TAU * i as f32 / SIDES as f32;
            let (sin, cos) = a.sin_cos();
            let broad = NOISE.at(cos * 1.4 + t * 3.0 + 8.0, sin * 1.4 + 5.0) - 0.5;
            let ridge = chance(i as f32, 3.0) - 0.5 + 0.8 * (NOISE.at(t * 7.0 + i as f32 * 3.1, i as f32) - 0.5);
            // (it lies on its belly)
            mid + vec3(0.0, cos, sin) * r * (1.0 + 0.07 * broad + 0.045 * ridge)
        };
        (0..SIDES).map(round).collect::<Vec<_>>()
    };
    let rings: Vec<_> = [0.0, 0.012, 0.1, 0.22, 0.36, 0.5, 0.64, 0.78, 0.9, 0.988, 1.0].map(ring).into();
    skin(m, &rings, |_, _| mark(BARK), mark(CUT));
    for (t, turn, r) in [(0.37f32, 1.1f32, 1.5), (0.7, 2.35, 1.2)] {
        let way = vec3(0.16, turn.cos(), turn.sin()).normalize();
        let from = l.from.lerp(l.to, t);
        drum(m, from, from + way * (l.r[1] + 2.0), r, 8, alike(STUMP));
    }
}

/// What the American one has for its load, and keeps when it is empty.
fn furnish(m: &mut Mesh, c: &Flat) {
    let (y, deck) = (c.side - 0.5, c.deck);
    if c.boarded() {
        // boards stand on the edge of the floor, flush with the beams, and a little in from the ends
        let (end, mid, high) = (c.body - 2.6, (c.rim + deck - 0.8) * 0.5, c.rim - deck + 0.8);
        for s in [-1.0, 1.0] {
            block(m, vec3(0.0, s * (y - 0.45), mid), vec3(c.body * 2.0, 0.9, high), mark(SIDE));
            bare_inside(m, s);
            block(m, vec3(s * end, 0.0, mid), vec3(0.9, y * 2.0 - 1.6, high), mark(END));
            bar(m, vec3(-c.body, s * (y - 0.45), c.rim + 0.1), vec3(c.body, s * (y - 0.45), c.rim + 0.1), Vec3::Z, [1.1, 0.3], mark(STRAP));
            for t in [-1.0, 1.0] {
                // iron around the corners
                block(m, vec3(t * (c.body - 0.9), s * (y + 0.05), mid), vec3(1.7, 0.3, high), alike(STRAP));
            }
        }
        return;
    }
    // a strip along each edge, in the colour of the car, so that nothing slides off
    for s in [-1.0, 1.0] {
        bar(m, vec3(-c.body, s * (y - 0.6), deck + 0.6), vec3(c.body, s * (y - 0.6), deck + 0.6), Vec3::Z, [1.7, 1.2], mark(END));
        block(m, vec3(s * (c.body - 0.5), 0.0, deck + 0.6), vec3(1.7, y * 2.0 - 2.6, 1.2), mark(END));
    }
    let logs = c.load == Load::Logs;
    let (wide, high) = if logs { (3.6, 2.0) } else { (1.9, THICK) };
    for x in c.timbers() {
        bar(m, vec3(x, -14.2, deck + high * 0.5), vec3(x, 14.2, deck + high * 0.5), Vec3::Z, [wide, high], mark(TIMBER));
        for s in if logs { [-1.0, 1.0].iter() } else { [].iter() } {
            // wedges that keep the log from rolling
            let p = |y: f32, z: f32| vec3(x - 1.5, s * y, deck + z);
            plate(m, &[p(6.0, 2.0), p(13.2, 2.0), p(13.2, 7.0), p(11.4, 7.0)], Vec3::X * 3.0, alike(TIMBER), alike(TIMBER));
        }
    }
    for (x, s) in c.staked().into_iter().flat_map(|x| [(x, -1.0), (x, 1.0)]) {
        block(m, vec3(x, s * (y + 0.6), deck + 4.4), vec3(1.8, 1.1, 12.8), alike(STAKE));
    }
    // a chain that somebody dropped on the floor
    if let [from, to, ..] = c.timbers()[..] {
        let [from, to] = [from + 4.0, to - 4.0];
        let (n, aside) = (13, ((to - from) * 0.28).min(11.0));
        let at = |k: usize| {
            let t = k as f32 / (n - 1) as f32;
            vec3(from + (to - from) * (t + 0.05 * (t * 17.0).sin()), aside * (t * 8.0 + 0.6).sin() * (1.0 - 0.35 * t), deck + 0.3)
        };
        rods(m, &(0..n).map(at).collect::<Vec<_>>(), 0.38, mark(CHAIN));
    }
}

/// The inner face of the block just built is bare boards: that of a side `s` of the car.
fn bare_inside(m: &mut Mesh, s: f32) {
    let from = m.normals.len() - 24;
    for (n, uv) in m.normals[from..].iter().zip(&mut m.uvs[from..]) {
        if n[1] * s < -0.9 {
            *uv = mark(INSIDE);
        }
    }
}

/// How high the lowest timbers under steel are, and the foot of the American beams.
const THICK: f32 = 1.3;
const LOW: f32 = 9.6;

/// A rail that lies on its foot.
fn rail(m: &mut Mesh, [x0, x1]: [f32; 2], y: f32, z: f32) {
    let mut piece = |from: f32, to: f32, wide: f32| {
        let mid = z + (from + to) * 0.5;
        bar(m, vec3(x0, y, mid), vec3(x1, y, mid), Vec3::Z, [wide, to - from], mark(RAIL));
        // (the last eight corners are the ends)
        let ends = m.uvs.len() - 8;
        m.uvs[ends..].fill(alike(RAIL));
    };
    for [from, to, wide] in RAIL_SHAPE {
        piece(from, to, wide);
    }
}

/// Of one that lies between others only its ends are seen.
fn ends_of_rail(m: &mut Mesh, [x0, x1]: [f32; 2], y: f32, z: f32) {
    for ([from, to, wide], (x, s)) in RAIL_SHAPE.into_iter().flat_map(|p| [(p, (x0, -1.0)), (p, (x1, 1.0))]) {
        let w = wide * 0.5;
        let corners = [(-w, from), (w, from), (w, to), (-w, to)].map(|(a, b)| vec3(x, y + a, z + b));
        m.face(&corners, Vec3::X * s, |_| alike(RAIL));
    }
}

/// Foot, web and head: from, to, how wide.
const RAIL_SHAPE: [[f32; 3]; 3] = [[0.0, 0.5, 2.7], [0.5, 2.0, 0.6], [2.0, RAIL_HIGH, 1.5]];

const RAIL_HIGH: f32 = 2.9;

/// A beam with wide flanges whose lower one lies on `z`.
fn beam(m: &mut Mesh, [x0, x1]: [f32; 2], y: f32, z: f32) {
    for (from, to, wide) in [(0.0, 0.8, 5.4), (0.8, BEAM_HIGH - 0.8, 0.8), (BEAM_HIGH - 0.8, BEAM_HIGH, 5.4)] {
        let mid = z + (from + to) * 0.5;
        bar(m, vec3(x0, y, mid), vec3(x1, y, mid), Vec3::Z, [wide, to - from], mark(BEAM));
        let ends = m.uvs.len() - 8;
        m.uvs[ends..].fill(alike(BEAM));
    }
}

const BEAM_HIGH: f32 = 6.2;

/// Rails in layers with timbers between them; the European car has beams under them.
fn steel(m: &mut Mesh, c: &Flat) {
    let [a, b] = c.bed();
    let (x0, x1) = (a + 2.0, b - 2.0);
    let across = c.timbers();
    let mut z = c.deck;
    let laid = |m: &mut Mesh, z: &mut f32, half: f32, high: f32| {
        for &x in &across {
            bar(m, vec3(x, -half, *z + high * 0.5), vec3(x, half, *z + high * 0.5), Vec3::Z, [1.9, high], mark(TIMBER));
        }
        *z += high;
    };
    let ends = |k: usize, j: usize| {
        let [one, other] = [3.0, 9.0].map(|s| chance(k as f32 + s, j as f32));
        [x0 + 2.2 * one - 0.8, x1 - 2.2 * other + 0.8]
    };
    let mut outline = Vec::new();
    let tiers: &[usize] = if c.european {
        laid(m, &mut z, 13.0, 1.3);
        for k in 0..4 {
            beam(m, ends(k, 20), (k as f32 - 1.5) * 6.4, z);
        }
        outline.push((12.6, z + BEAM_HIGH + 0.2));
        z += BEAM_HIGH;
        &[6, 5]
    } else {
        &[9, 8, 7, 6]
    };
    for (j, &n) in tiers.iter().enumerate() {
        let half = (n as f32 - 1.0) * 1.5 + 1.6;
        if c.european || j > 0 {
            laid(m, &mut z, half, if j == 0 { 1.3 } else { 0.7 });
        } else {
            z += THICK;
        }
        for k in 0..n {
            let y = (k as f32 - (n as f32 - 1.0) * 0.5) * 3.0;
            if j + 1 == tiers.len() || k == 0 || k == n - 1 { rail(m, ends(k, j), y, z) } else { ends_of_rail(m, ends(k, j), y, z) }
        }
        if j + 1 < tiers.len() {
            // no light comes through between them
            let mid = vec3((x0 + x1) * 0.5, 0.0, z + RAIL_HIGH * 0.5);
            block(m, mid, vec3(x1 - x0 - 5.0, (n - 2) as f32 * 3.0, RAIL_HIGH - 0.2), mark(FLOOR));
        }
        z += RAIL_HIGH;
        outline.push((half - 0.2, z + 0.15));
    }
    // chains over all of it, next to the timbers
    for x in [across[0] + 2.4, across[2] - 2.4] {
        let foot = if c.european { 13.6 } else { c.side + 0.2 };
        let half: Vec<(f32, f32)> = std::iter::once((foot, c.deck + 0.2)).chain(outline.iter().copied()).collect();
        let over: Vec<Vec3> = half.iter().map(|&(y, z)| vec3(x, -y, z)).chain(half.iter().rev().map(|&(y, z)| vec3(x, y, z))).collect();
        rods(m, &over, 0.36, mark(CHAIN));
    }
}

fn goods(m: &mut Mesh, c: &Flat) {
    for b in &c.crates {
        block(m, b.mid, b.size, mark(CRATE));
    }
    for &b in &c.barrels {
        barrel(m, b, [BARREL, LID]);
    }
    if let Some(x) = c.wheels {
        pulleys(m, x, c.deck);
    }
    if let Some(area) = c.canvas {
        sheet(m, c, area);
    }
}

/// Two big cast wheels for a mill, upright across the car in a frame of timber.
fn pulleys(m: &mut Mesh, x: f32, floor: f32) {
    const R: f32 = 9.4;
    for t in [-1.0, 1.0] {
        bar(m, vec3(x + t * 4.9, -12.4, floor + 0.9), vec3(x + t * 4.9, 12.4, floor + 0.9), Vec3::Z, [1.8, 1.8], mark(TIMBER));
    }
    let mid = vec3(x, 0.0, floor + R + 0.5);
    for (y, r) in [(-7.4f32, R), (1.2, R), (8.6, R * 0.72)] {
        let hub = vec3(x, y, if r < R { floor + r + 0.5 } else { mid.z });
        let rim = [(-1.3, r - 1.5), (-1.3, r), (1.3, r), (1.3, r - 1.5), (-1.3, r - 1.5)];
        turned(m, hub, Vec3::Y, &rim, 16, |_| mark(WHEEL));
        drum(m, hub - Vec3::Y * 1.6, hub + Vec3::Y * 1.6, 2.0, 6, mark(WHEEL));
        for k in 0..6 {
            let (sin, cos) = (TAU * (k as f32 + 0.5) / 6.0).sin_cos();
            bar(m, hub, hub + vec3(sin, 0.0, cos) * (r - 1.0), Vec3::Y, [1.4, 1.0], mark(WHEEL));
        }
    }
}

/// A canvas over what must not get wet, with ropes over it.
fn sheet(m: &mut Mesh, c: &Flat, [a, b]: [f32; 2]) {
    let wide = if c.european { 13.2 } else { 14.0 };
    let (base, high) = (c.deck, 15.4 * (1.0 + 0.02 * c.more()));
    // from side to side: down the one, over the boxes below it, down the other
    let half = [(1.0, 0.02), (0.97, 0.36), (0.955, 0.8), (0.9, 0.93), (0.66, 0.975), (0.33, 0.99)];
    let profile: Vec<(f32, f32)> = half.iter().copied().chain([(0.0, 1.0)]).chain(half.iter().rev().map(|&(y, z)| (-y, z))).collect();
    let n = (((b - a) / 2.6).round() as usize).max(5);
    let ring = |k: usize| {
        let t = k as f32 / n as f32;
        // it falls to both ends, and sags between the boxes
        let end = ramp((t - 0.5).abs() * (b - a), (b - a) * 0.5, (b - a) * 0.5 - 1.6);
        let sag = 0.07 * ramp((t * (b - a) / 9.0).fract(), 0.3, 0.1);
        let lower = 0.9 + 0.1 * end - sag;
        profile
            .iter()
            .enumerate()
            .map(|(i, &(y, z))| {
                let fold = NOISE.at(k as f32 * 0.9 + 3.0, i as f32 * 0.7) - 0.5;
                let out = y * wide * (0.94 + 0.06 * end) * (1.0 + 0.05 * fold);
                vec3(a + (b - a) * t + 0.5 * fold, out, base + z * high * lower + if z > 0.1 { 1.3 * fold } else { 0.0 })
            })
            .collect::<Vec<_>>()
    };
    let rings: Vec<_> = (0..=n).map(ring).collect();
    skin(m, &rings, |_, _| mark(CANVAS), mark(CANVAS));
    for t in [0.24, 0.76] {
        let k = (n as f32 * t).round() as usize;
        let mid = Vec3::Z * (base + high * 0.4);
        let line: Vec<Vec3> = rings[k].iter().map(|&p| p + (p - vec3(p.x, 0.0, mid.z)).normalize_or(Vec3::Z) * 0.2).collect();
        rods(m, &line, 0.26, mark(ROPE));
    }
}

/// The meshes: the car, what stands around its wheels, a pair of these, the load.
pub(crate) fn build(load: Load, length: f32, top: f32, european: bool) -> Built {
    let c = Flat::new(load, length, top, european);
    let mut shell = shell(&c);
    let mut frame = Mesh::default();
    for s in [-1.0, 1.0] {
        if european {
            let at = turned_to(s);
            for &x in &c.axles {
                guard(&mut frame, &at, x, 12.9);
                shoe(&mut frame, &at, [x, AXLE, 4.6], -x.signum(), alike(IRON));
            }
        } else {
            archbar(&mut frame, s, s * c.pin(), (c.axles[3] - c.axles[2]) * 0.5);
        }
    }
    let mut wheels = pair(if european { Wheels::Spokes } else { Wheels::Cast }, 13.2);
    let mut cargo = cargo(&c);
    let fine = |part: u8| match part {
        FLOOR => 0.25,
        RAIL | BEAM => 0.5,
        ROOM => 0.6,
        IRON | STEP | SPRING | SOLE | CHAIN | TIMBER | ROPE | WHEEL => 0.7,
        BARREL | LID | CANVAS | INSIDE | ROOF | STAKE => 0.8,
        BARK..=89 => {
            if european {
                0.8
            } else {
                1.1
            }
        }
        _ => 1.0,
    };
    let baked = {
        let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 11.0, fine: &fine, also: &[], loose: 2 };
        lift(&mut wheels, ALOFT);
        let baked = bake(&mut [&mut shell, &mut frame, &mut wheels, &mut cargo], &plan, |p| paint(p, &c));
        lift(&mut wheels, -ALOFT);
        baked
    };
    Built { meshes: vec![shell, frame, wheels, cargo], baked, more: Vec::new() }
}

/// Boards that loads have rubbed, with nails over the beams, and what fell on them.
fn deck(d: &mut Dab, s: &Spot, c: &Flat) {
    d.planks(s, Boards { wide: 40.0, upright: true, joint: 0.0 });
    let [a, b] = [s.at.x, s.at.y];
    let (from, to) = if c.european { (-c.body, c.body) } else { (-c.body - 0.6, c.body + 0.6) };
    let w = (to - from) / ((to - from) / BOARD).round();
    let k = ((a - from) / w).floor();
    let own = chance(k, 21.0);
    let grain = NOISE.at(a * 7.0 + own * 60.0, b * 0.3) * 0.6 + NOISE.at(a * 15.0, b * 0.7 + own * 30.0) * 0.4;
    d.rgb = Vec3::from([184.0, 150.0, 112.0]) * (0.72 + 0.34 * own) * (0.82 + 0.34 * grain);
    // a new board here and there
    if own > 0.9 {
        d.mix([182, 146, 100], 0.6);
    }
    let crack = ramp(NOISE.at(a * 8.0 + own * 50.0, b * 0.2 + own * 9.0), 0.74, 0.88);
    d.light(1.0 - 0.5 * crack);
    d.high -= 0.06 * crack;
    let worn = NOISE.rough(a * 0.07 + 20.0, b * 0.11);
    d.mix([86, 74, 62], 0.55 * ramp(worn, 0.52, 0.3));
    d.mix([176, 160, 134], 0.4 * ramp(worn, 0.5, 0.75));
    // dark from grease near the edge, nails in two lines on each side
    d.mix(GRIME, 0.3 * ramp(b.abs(), c.side * 0.72, c.side));
    for line in [c.side - 1.6, c.side * 0.42] {
        for by in [-0.55, 0.55] {
            let off = (a - from - (k + 0.5) * w - by).hypot(b.abs() - line);
            d.mix([52, 42, 36], ramp(off, 0.34, 0.2));
            d.mix(RUST, 0.35 * ramp(off, 0.9, 0.3));
        }
    }
}

/// Steel as it comes from the mill, with the first rust on it.
fn rolled(d: &mut Dab, s: &Spot, rgb: Rgb) {
    let [a, _] = s.flat;
    let own = (s.at.y * 0.33 + 20.0).floor() + (s.at.z * 0.28).floor() * 7.0;
    d.painted(s, rgb);
    let scale = NOISE.rough(a * 0.16 + own * 3.7, own + s.at.z * 0.4);
    d.light(0.74 + 0.5 * scale);
    d.mix(RUST, 0.62 * ramp(NOISE.rough(a * 0.2 + own * 5.1, s.at.z * 0.4 + own), 0.46, 0.74));
    d.mix([146, 96, 62], 0.3 * ramp(NOISE.rough(a * 0.9 + own, s.at.y + s.at.z), 0.6, 0.8));
    d.mirror = 36.0 * ramp(scale, 0.3, 0.7);
}

fn paint(p: &mut Canvas, c: &Flat) {
    let own = Wear::default();
    p.wear = match p.part() {
        SIDE | END | HUT | FRAME => Wear { grime: 0.5, dust: 0.25, reach: 19.0, soot: 0.3, rain: 0.35, edges: 0.6, rust: 0.0, ..own },
        DECK | INSIDE => Wear { grime: 0.5, dust: 0.0, soot: 0.1, rain: 0.0, edges: 0.4, rust: 0.0, ..own },
        ROOF => Wear { grime: 0.6, dust: 0.0, soot: 0.6, rain: 0.2, edges: 0.4, rust: 0.0, ..own },
        ROOM => Wear { grime: 0.7, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.2, rust: 0.0, ..own },
        RAIL | BEAM => Wear { grime: 0.3, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.7, rust: 0.1, ..own },
        CRATE | BARREL | LID | CANVAS | ROPE | TIMBER | CHAIN | WHEEL => {
            Wear { grime: 0.45, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.5, rust: 0.0, ..own }
        }
        BARK..=89 => Wear { grime: 0.15, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, ..own },
        GLASS => Wear { grime: 0.3, dust: 0.0, soot: 0.0, rain: 0.2, edges: 0.0, rust: 0.0, ..own },
        SPRING => Wear { rust: 0.1, soot: 0.0, rain: 0.2, reach: 15.0, ..own },
        SOLE if !c.european => Wear { grime: 0.6, dust: 0.3, reach: 15.0, soot: 0.0, rain: 0.2, edges: 0.5, rust: 0.0, ..own },
        _ => Wear { grime: 0.6, dust: 0.3, reach: 15.0, soot: 0.0, rain: 0.2, edges: 0.5, ..own },
    };
    p.all(&[FLOOR, IRON], |d, s| d.iron(s));
    p.all(&[SPRING], |d, s| {
        d.iron(s);
        d.light(1.2);
    });
    p.all(&[COIL], coil);
    paint_wheels(p, if c.european { Wheels::Spokes } else { Wheels::Cast });
    p.all(&[STEP], |d, s| d.planks(s, Boards { wide: 9.0, upright: false, joint: 0.1 }));
    p.all(&[DECK], |d, s| deck(d, s, c));
    p.all(&[INSIDE], |d, s| {
        d.planks(s, Boards { wide: 2.4, upright: false, joint: 0.16 });
        d.mix_paint(0.3);
    });
    if c.european {
        paint_european(p, c)
    } else {
        paint_american(p, c)
    }
    paint_load(p, c);
}

fn paint_american(p: &mut Canvas, c: &Flat) {
    let whole = Boards { wide: 40.0, upright: false, joint: 0.0 };
    worn(p, &[SIDE, END], whole, 0.16);
    worn(p, &[SOLE], whole, 0.5);
    p.all(&[POCKET, STRAP], |d, s| {
        d.iron(s);
        d.light(1.1);
        // a pocket is open above and below; bolts hold it
        if p_is_up(s) {
            d.mix([22, 19, 17], 0.8);
        }
    });
    let pockets = c.pockets();
    let l = p.lay(&[POCKET]);
    for x in &pockets {
        for t in [-1.0, 1.0] {
            p.rivets(&l, [x + t * 1.6, 12.6], [x + t * 1.6, 12.6], 1.0, 0.36);
        }
    }
    let w = p.lay(&[SIDE]);
    let (low, high) = (LOW, c.deck - 0.8);
    // long cracks in the timber, and a line of nails from the floor
    for k in 0..(c.body * 2.0 / 9.0) as i32 {
        let x = -c.body + 9.0 * k as f32 + 5.0 * chance(k as f32, 2.0);
        let z = low + (high - low) * (0.15 + 0.7 * chance(k as f32, 6.0));
        let long = 2.0 + 6.0 * chance(k as f32, 9.0);
        p.over(&w, [[x, x + long], [z - 0.2, z + 0.2]], |d, _, a, b| {
            let off = (b - z - 0.12 * (a * 0.7).sin()).abs();
            let much = ramp(off, 0.12, 0.03) * ramp(a, x, x + 1.0) * ramp(a, x + long, x + long - 1.0);
            d.light(1.0 - 0.5 * much);
            d.high -= 0.12 * much;
        });
    }
    if c.boarded() {
        for z in [high, c.deck + 2.1] {
            p.joint(&w, [-c.body, z], [c.body, z], 0.16);
        }
    }
    if p.outside() {
        let gap = |k: usize| (pockets[k] + pockets[k + 1]) * 0.5;
        let last = pockets.len() - 2;
        let mut at = |x: f32, z: f32, size: f32, narrow: f32, text: &str| {
            let narrow = narrow.min((pockets[1] - pockets[0] - 5.6) / width(text, size, 1.0));
            p.write(&w, [x - width(text, size, narrow) * 0.5, z], size, narrow, text, WHITE);
        };
        for (k, text) in ["CAPY 40000", "WT 19850"].into_iter().enumerate() {
            at(gap(0), high - 1.75 - 1.5 * k as f32, 1.1, 0.74, text);
        }
        if c.boarded() {
            // across the boards, as large as they are high
            let z = c.deck + 0.3;
            p.write(&w, [-c.body + 5.0, z], 3.6, 1.0, number(c), WHITE);
            p.write(&w, [c.body - 23.0, z], 3.6, 1.0, "FLAT", WHITE);
        } else {
            at(gap(last), low + 0.9, 2.7, 0.9, number(c));
            at(gap(last / 2), low + 1.0, 2.4, 0.86, "FLAT");
        }
    }
    let e = p.lay(&[END]);
    p.write(&e, [-10.6, low + 0.8], 2.0, 0.9, number(c), WHITE);
    p.runs(&w, [[-c.body, c.body], [low, high]], GRIME, 0.35, 9.0);
}

fn p_is_up(s: &Spot) -> bool {
    s.n.z.abs() > 0.8
}

/// Each kind has its own.
fn number(c: &Flat) -> &'static str {
    match c.load {
        Load::Steel => "2281",
        Load::Goods => "2146",
        Load::Logs => "2317",
    }
}

fn paint_european(p: &mut Canvas, c: &Flat) {
    let boards = Boards { wide: 2.4, upright: false, joint: 0.2 };
    worn(p, &[SIDE, END], boards, 0.14);
    worn(p, &[HUT], Boards { wide: 1.5, upright: true, joint: 0.18 }, 0.1);
    p.all(&[FRAME], |d, s| {
        d.paint(s);
        d.light(0.84);
    });
    p.all(&[SOLE], |d, s| d.painted(s, [66, 65, 65]));
    p.all(&[STRAP, STAKE], |d, s| {
        d.iron(s);
        d.light(1.1);
    });
    p.all(&[ROOM], |d, s| {
        d.painted(s, [122, 98, 70]);
        d.boards(s, Boards { wide: 1.5, upright: s.n.z.abs() < 0.5, joint: 0.14 });
        d.light(0.8);
    });
    p.all(&[ROOF], |d, s| d.canvas(s, [100, 100, 96]));
    p.all(&[GLASS], |d, s| {
        d.painted(s, [46, 54, 58]);
        d.mirror = 120.0;
        d.shine = 110.0;
        d.light(0.9 + 0.3 * NOISE.rough(s.at.y * 0.2, s.at.z * 0.2));
    });
    let w = p.lay(&[SIDE]);
    // (the hut is at the right end of one side and at the left end of the other)
    let posts = c.posts();
    let bay = posts[1] - posts[0];
    let left = if p.looks().y > 0.0 { HUT_LONG - c.body } else { -c.body };
    let last = left + bay * (posts.len() - 2) as f32;
    if p.outside() {
        let low = c.deck + 1.45;
        for (x, z, size, narrow, text) in [
            (left + 8.6, low, 2.7, 1.0, number(c)),
            (left + 20.4, low + 1.5, 1.15, 0.95, "LOAD 10 T"),
            (left + 20.4, low, 1.15, 0.95, "TARE 6 T"),
            (last + 8.0, low + 0.3, 1.9, 1.05, if c.load == Load::Logs { "10 TONS" } else { "RETURN" }),
        ] {
            p.write(&w, [x, z], size, narrow, text, WHITE);
        }
        // the black boards for a label and for chalk
        let [x, z] = [left + 2.0, c.deck + 1.4];
        p.over(&w, [[x, x + 5.0], [z, z + 2.9]], |d, _, a, b| {
            let on = crate::bake::cover([[x, x + 5.0], [z, z + 2.9]], a, b, 0.1);
            d.mix([30, 30, 31], on);
            let chalk = NOISE.at(a * 2.6, b * 3.4);
            d.mix([190, 188, 180], 0.55 * on * ramp(chalk, 0.72, 0.84));
        });
    }
    p.runs(&w, [[-c.body, c.body], [c.deck, c.rim]], GRIME, 0.35, 5.0);
    if p.outside() {
        let l = p.lay(&[SOLE]);
        p.write(&l, [-c.body * 0.34 - 4.0, 10.5], 1.4, 1.0, number(c), WHITE);
        p.write(&l, [c.body * 0.2, 10.5], 1.2, 1.0, "REV 4 T", WHITE);
    }
    let h = p.lay(&[HUT]);
    if p.looks().x.abs() > 0.8 {
        let (x, z) = (c.side - 3.0, c.deck);
        batten(p, &h, [[-x, x], [z + 0.2, z + 1.4]], 0.25);
        batten(p, &h, [[-x, x], [z + 9.6, z + 10.8]], 0.25);
        p.write(&h, [-3.8, z + 5.0], 2.0, 0.9, number(c), WHITE);
    }
    p.runs(&h, [[-90.0, 90.0], [c.deck, c.top]], GRIME, 0.3, 15.0);
}

/// The bark of an old fir: long ridges, grey where the sun gets at them, with deep dark furrows between
/// them that wander a little.
fn furrowed(d: &mut Dab, s: &Spot, l: &Log) {
    let t = ((s.at.x - l.from.x) / (l.to.x - l.from.x)).clamp(0.0, 1.0);
    let mid = l.from.lerp(l.to, t);
    let turn = (s.at.y - mid.y).atan2(s.at.z - mid.z) / TAU;
    let (x, seed) = (s.at.x, l.seed);
    // (all noise comes around to itself)
    let around = |fine: f32, long: f32, more: f32| {
        let b = turn * fine + seed + more;
        let k = ramp((turn + 0.5) * 6.0, 0.0, 1.0);
        NOISE.at(x * long + more, b) * k + NOISE.at(x * long + more, b + fine) * (1.0 - k)
    };
    let way = 2.2 * around(9.0, 0.07, 3.0);
    let (plate, small) = (around(74.0, 0.05, 11.0 + way), around(150.0, 0.12, 40.0 + way * 2.0));
    let fine = around(250.0, 0.5, 70.0);
    let high = plate * 0.52 + small * 0.34 + fine * 0.14;
    let furrow = ramp(high, 0.52, 0.34);
    d.painted(s, [132, 110, 88]);
    d.light(0.72 + 0.5 * high);
    d.mix([48, 37, 30], 0.66 * furrow);
    d.mix([160, 148, 130], 0.4 * ramp(around(8.0, 0.08, 90.0), 0.45, 0.75) * (1.0 - furrow));
    d.mix([142, 92, 62], 0.3 * ramp(around(22.0, 0.14, 55.0), 0.66, 0.8) * (1.0 - furrow));
    d.high = 1.2 * ramp(high, 0.34, 0.6) + 0.1 * fine;
    d.shine = 18.0;
    d.mirror = 0.0;
}

/// Sawn wood that stands, its grain from foot to head.
fn upright(d: &mut Dab, s: &Spot, rgb: Rgb) {
    fresh(d, &Spot { flat: [s.flat[1], s.flat[0]], ..*s }, rgb, 40.0);
}

fn paint_load(p: &mut Canvas, c: &Flat) {
    p.all(&[STUMP], |d, s| {
        d.painted(s, [188, 146, 94]);
        d.light(0.8 + 0.3 * NOISE.at(s.at.x * 3.0, s.at.y * 3.0));
        d.dull(0.8);
    });
    for (k, l) in c.logs.iter().enumerate() {
        p.all(&[BARK + k as u8], |d, s| if c.european { bark(d, s, l) } else { furrowed(d, s, l) });
        p.all(&[CUT + k as u8], |d, s| cut(d, s, l));
    }
    p.all(&[TIMBER], |d, s| fresh(d, s, if c.european { [150, 124, 90] } else { [198, 166, 118] }, 40.0));
    if !c.european {
        p.all(&[STAKE], |d, s| upright(d, s, [190, 158, 112]));
    }
    p.all(&[CHAIN], |d, s| {
        d.cast(s);
        // links, every second one on edge
        let link = ((s.flat[0] * 0.9).fract().abs() - 0.5).abs();
        d.light(0.55 + 1.1 * link);
    });
    p.all(&[RAIL], |d, s| {
        rolled(d, s, [104, 110, 118]);
        // the running side is smooth, the web lies in the shade
        d.light(if s.n.z > 0.8 { 1.3 } else { 0.8 });
    });
    p.all(&[BEAM], |d, s| {
        rolled(d, s, [84, 92, 102]);
        d.light(if s.n.z.abs() > 0.8 { 1.15 } else { 0.95 });
    });
    p.all(&[CRATE], |d, s| planked(d, s, &c.crates));
    letters(p, CRATE, &c.crates);
    p.all(&[BARREL, LID], |d, s| cask(d, s, &c.barrels));
    p.all(&[WHEEL], |d, s| {
        d.painted(s, [142, 42, 28]);
        d.dull(0.55);
    });
    p.all(&[ROPE], |d, s| {
        d.painted(s, [168, 146, 108]);
        d.dull(0.9);
        d.light(0.7 + 0.6 * ((s.flat[0] * 1.6).fract().abs() - 0.5).abs());
    });
    p.all(&[CANVAS], |d, s| {
        d.canvas(s, [150, 142, 118]);
        // cloths sewn together, folds, and wet at its foot
        let off = (s.at.x / 6.5 - (s.at.x / 6.5).round()).abs() * 6.5;
        d.light(1.0 - 0.22 * ramp(off, 0.3, 0.1));
        d.high += 0.1 * ramp(off, 0.5, 0.3);
        let fold = NOISE.at(s.at.x * 0.8, s.at.z * 0.14 + s.at.y * 0.05);
        d.light(0.82 + 0.34 * fold);
        d.high += 0.5 * fold;
        d.mix(BARE, 0.3 * NOISE.rough(s.at.x * 0.2, s.at.y * 0.2 + 7.0));
        d.mix(GRIME, 0.35 * ramp(s.at.z, c.deck + 5.0, c.deck));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    const ALL: [Load; 3] = [Load::Steel, Load::Goods, Load::Logs];
    /// From hookup to hookup: the game's three cars, those of its second models, the longer ones.
    const LENGTHS: [f32; 5] = [80.8, 85.1, 93.0, 98.4, 118.6];
    const TOPS: [f32; 4] = [40.93, 42.79, 44.65, 46.51];

    #[test]
    fn it_knows_the_games_first_cars() {
        assert_eq!(load("Steel_Car_v1.kfm"), Some(Load::Steel));
        assert_eq!([load("Goods_Car.kfm"), load("LUMBER_CAR_V1.KFM")], [Some(Load::Goods), Some(Load::Logs)]);
        for other in ["Steel_Car_v2.kfm", "Coal_Car_v1.kfm", "Paper_Car_v1.kfm", ""] {
            assert_eq!(load(other), None, "{other}");
        }
    }

    fn all() -> impl Iterator<Item = (Flat, f32, String)> {
        let each = |european: bool| ALL.into_iter().flat_map(move |l| LENGTHS.into_iter().map(move |long| (european, l, long)));
        [false, true].into_iter().flat_map(each).flat_map(|(european, l, long)| {
            TOPS.map(|top| (Flat::new(l, long, top, european), long, format!("{l:?} {long} {top} {european}")))
        })
    }

    #[test]
    fn every_body_is_closed_and_within_its_length() {
        for (c, length, at) in all() {
            let m = shell(&c);
            assert_eq!(closed(&m), Ok(()), "{at}");
            let far = m.positions.iter().map(|p| p[0].abs()).fold(0.0, f32::max);
            let wide = m.positions.iter().map(|p| p[1].abs()).fold(0.0, f32::max);
            let low = m.positions.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
            assert!(far < length * 0.5 + 0.8 && wide < 19.6 && low > 1.5, "{at}: {far} {wide} {low}");
        }
    }

    #[test]
    fn a_load_lies_on_the_floor_and_beside_the_hut() {
        for (c, _, at) in all() {
            let [a, b] = c.bed();
            for [x, y, z] in cargo(&c).positions {
                assert!(x > a - 0.9 && x < b + 0.9 && y.abs() < 17.4, "{at}: {x} {y}");
                assert!(z > c.deck - 2.2 && z < c.top + 5.0, "{at}: {z}");
            }
        }
    }

    #[test]
    fn no_car_has_too_many_triangles() {
        for european in [false, true] {
            for load in ALL {
                for length in [LENGTHS[0], LENGTHS[4]] {
                    let b = build(load, length, TOPS[1], european);
                    let [body, .., load] = std::array::from_fn::<_, 4, _>(|k| b.meshes[k].triangles.len());
                    assert!(body < 3100 && load < 2800, "{european} {length}: {body} and {load}");
                    assert!(b.meshes.iter().flat_map(|m| m.uvs.iter().flatten()).all(|v| (0.0..=1.0).contains(v)));
                }
            }
        }
    }
}
