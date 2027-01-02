//! Cars for cattle, pigs and fish from before 1900, on wheels of their own like those of
//! `early_freight`. Here is the American one on two bogies: slats between posts and braces of timber, as
//! on the narrow gauge car of a museum in Los Angeles. For fish it is shut with boards and has hatches
//! for ice and water on its roof, as an oyster car of 1897. The European ones are in `cattle_van`.
use crate::actors::Body;
use crate::bake::shapes::{bar, block, both, drum, grab, loft, rods, turned};
use crate::bake::stuff::{Boards, DUST, GRIME, NOISE, chance, ramp};
use crate::bake::{Area, Built, Canvas, Dab, Plan, Share, Wear, alike, bake, mark};
use crate::early_freight::{WHITE, brake, timbers, worn};
use crate::early_model::{
    ALOFT, AXLE, COIL, FLOOR, IRON, Places, SOLE, STEP, WEB, Wheels, archbar, coil, lift, paint_wheels, pair, row, turned_to, width,
};
use crate::freight::is_body;
use crate::goods::fresh;
use crate::herd::{self, Beast, HIDE, HORN, LEG};
use crate::model::SubMesh;
use crate::painted_fish::fish;
use crate::steel::{Made, Painted, SCALE, Shape, Size, put};
use crate::wagon_model::{Mesh, Rgb};
use macroquad::math::{Vec3, vec2, vec3};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Cattle,
    Pigs,
    Fish,
}

/// The game's cars that ours take the place of.
const CARS: &[(&str, Load)] = &[("livestock_car", Load::Cattle), ("swine_car", Load::Pigs), ("fish_car", Load::Fish)];

/// What the game's car `file` carries, whichever of the two it has for that.
pub(crate) fn load(file: &str) -> Option<Load> {
    let stem = crate::assets::stem(file).to_ascii_lowercase();
    let name = stem.strip_suffix("_v1").or(stem.strip_suffix("_v2")).unwrap_or(&stem);
    CARS.iter().find(|c| c.0 == name).map(|c| c.1)
}

impl Load {
    /// The colour its car is sold in.
    pub(crate) fn paint(self, european: bool) -> Rgb {
        match self {
            Self::Cattle if european => [150, 138, 116],
            Self::Pigs if european => [126, 74, 52],
            Self::Fish if european => [204, 206, 200],
            Self::Cattle => [146, 62, 56],
            Self::Pigs => [112, 72, 48],
            Self::Fish => [104, 140, 134],
        }
    }

    /// The letters, dark on light paint.
    pub(crate) fn second(main: Rgb) -> Rgb {
        if main.iter().map(|&c| u32::from(c)).sum::<u32>() > 330 { [40, 42, 46] } else { WHITE }
    }
}

/// One of these on the game's first car, or a van of Europe on its second.
pub(crate) fn make(size: Size, file: &str, load: Load, top: f32, european: bool) -> Made {
    let long = size.len() / SCALE;
    let build = || if european { crate::cattle_van::build(load, long, top) } else { build(load, long, top) };
    let car = crate::bake::kept(&size.shape(file), build);
    let mut meshes = car.meshes.into_iter();
    let [shell, frame, wheels, door, herd] = std::array::from_fn(|_| meshes.next().unwrap_or_default());
    let places = if european { crate::cattle_van::places(load, long, top) } else { places(load, long, top) };
    let main = size.chosen().unwrap_or(load.paint(european));
    let name = |map: &str| format!("{}|{map}", size.shape(file));
    let pictures = vec![
        (format!("{}|diff", size.key(file)), car.baked.layers.colour(main, Load::second(main))),
        (name("nrml"), car.baked.normal),
        (name("spec"), car.baked.shine),
        (name("emsk"), car.baked.mirror),
        (name("room"), crate::steel::room()),
        (name("flat"), crate::steel::dot([128, 128, 255, 255])),
        (name("matt"), crate::steel::dot(crate::steel::grey(0))),
    ];
    let painted = Painted { doors: Some([door, crate::steel::doorways(&places.doors, places.wall)]), dark: Mesh::default() };
    let gear = Some(crate::early_model::Gear { wheels, at: places.axles, frame });
    let load = Some(herd).filter(|m| !m.triangles.is_empty());
    Made { shape: Arc::new(Shape { shell, windows: Mesh::default(), load, painted, layers: None, gear }), pictures }
}

/// Put it on the game's model: the animations of that show the animals when they are on board, and open
/// the doors when they are not.
pub(crate) fn dress(body: &mut Body, size: Size, file: &str, made: &Shape, european: bool) {
    let Some(gear) = &made.gear else { return };
    let wide = if european { crate::cattle_van::WIDE } else { WIDE };
    let slide = crate::doors::slide(body, -(wide * 2.0 + MORE) * SCALE);
    let m = &mut body.model;
    let world = m.worlds(&m.rest_locals());
    let Some(at) = m.parts.iter().position(is_body) else { return };
    let sways = m.nodes.iter().position(|n| n.name == "b_base").unwrap_or(m.parts[at].node);
    let name = |map: &str| Some(format!("{}|{map}", size.shape(file)));
    let diff = format!("{}|diff", size.key(file));
    let part = |was: &SubMesh, mesh: &Mesh, bone: usize, turn: f32| {
        let mut p = was.clone();
        put(&mut p, mesh, &world, bone, size.centre(), &diff, turn);
        (p.normal_map, p.spec_map, p.env_mask) = (name("nrml"), name("spec"), name("emsk"));
        p
    };
    let was = &m.parts[at];
    let mut parts = vec![part(was, &made.shell, sways, 1.0)];
    if let Some([door, doorway]) = &made.painted.doors {
        parts.push(part(was, door, slide.unwrap_or(sways), 1.0));
        if !doorway.triangles.is_empty() {
            let mut room = part(was, doorway, sways, 1.0);
            (room.texture, room.normal_map, room.spec_map, room.env_mask) = (name("room"), name("flat"), name("matt"), name("matt"));
            parts.push(room);
        }
    }
    if let Some(herd) = &made.load {
        for was in m.parts[at + 1..].iter().filter(|p| is_body(p)) {
            // every second car has them the other way round
            parts.extend([1.0, -1.0].into_iter().enumerate().map(|(one, turn)| {
                let mut p = part(was, herd, sways, turn);
                p.surface.turn = Some([one as u8, 2]);
                p
            }));
        }
    }
    if let Some(wheels) = m.parts.iter().find(|p| !is_body(p)) {
        let mapped = |mut p: SubMesh| {
            p.texture = Some(diff.clone());
            (p.normal_map, p.spec_map, p.env_mask) = (name("nrml"), name("spec"), name("emsk"));
            p
        };
        parts.extend(crate::steel::roll(wheels, m, &world, size, gear).map(mapped));
    }
    m.parts = parts;
    m.min = [-45.0, size.centre() - size.len() * 0.5 - 1.0, -1.0];
    m.max = [45.0, size.centre() + size.len() * 0.5 + 1.0, 115.0];
}

const SPRING: u8 = 20;
const SLAT: u8 = 60;
const POST: u8 = 61;
const END: u8 = 62;
const ROOF: u8 = 63;
const WALK: u8 = 64;
const SIGN: u8 = 65;
const DOOR: u8 = 66;
const LITTER: u8 = 67;
const EDGE: u8 = 68;
const CEILING: u8 = 69;
const LEAF: u8 = 70;
const HATCH: u8 = 71;

/// Half the width of the door, and how high the bed under the animals lies over the foot.
const WIDE: f32 = 7.4;
const BED: f32 = 1.0;
/// How far more than its width a door slides.
pub(crate) const MORE: f32 = 1.6;
/// How far that is.
const SLIDE: f32 = WIDE * 2.0 + MORE;

struct Car {
    load: Load,
    half: f32,
    body: f32,
    side: f32,
    foot: f32,
    eave: f32,
    top: f32,
    herd: Vec<Beast>,
}

impl Car {
    fn new(load: Load, length: f32, top: f32) -> Self {
        let half = length * 0.5;
        let (body, side, foot) = (half - 3.4, 16.2, 11.6);
        let floor = foot + BED;
        let inner = body - 1.4;
        let herd = match load {
            Load::Cattle => {
                let n = (inner * 2.0 / 18.0).round() as i32;
                let step = (inner * 2.0 - 9.0) / n as f32;
                let one = |(row, s): (usize, f32), k: i32| {
                    let way = if (k as usize + row) % 2 == 0 { 1.0 } else { -1.0 };
                    let x = step * (k as f32 + 0.5 - n as f32 * 0.5) + 1.6 * (chance(k as f32, s) - 0.5) - way * 3.0;
                    // (all of it stays inside, its head to the front or the back)
                    let [front, back] = if way > 0.0 { herd::COW } else { [herd::COW[1], herd::COW[0]] };
                    let x = x.clamp(back + 1.0 - inner, inner - front - 1.0);
                    let turn = 0.1 * (chance(s, k as f32) - 0.5);
                    Beast {
                        at: vec3(x, s * 8.6, floor),
                        way: vec2(way, 0.0),
                        turn,
                        coat: [5, 0, 6, 5, 0, 2][(k as usize * 2 + row * 3) % 6],
                    }
                };
                [-1.0, 1.0].into_iter().enumerate().flat_map(|row| (0..n).map(move |k| (row, k))).map(|(r, k)| one(r, k)).collect()
            }
            Load::Pigs => herd::pen([-inner, inner], 10.2, floor, 2.0),
            Load::Fish => Vec::new(),
        };
        Self { load, half, body, side, foot, eave: top - 3.0, top, herd }
    }

    fn fish(&self) -> bool {
        self.load == Load::Fish
    }

    fn door(&self) -> Area {
        [[-WIDE, WIDE], [self.foot + 1.8, self.eave - 2.0]]
    }

    fn axles(&self) -> Vec<f32> {
        let pin = self.half - 16.0;
        vec![-pin - 6.6, -pin + 6.6, pin - 6.6, pin + 6.6]
    }

    /// Where the posts of one half of a side stand, from that of the door to that of the corner.
    fn posts(&self) -> Vec<f32> {
        let (a, b) = (WIDE + 0.9, self.body - 0.9);
        let n = ((b - a) / 11.0).round();
        (0..=n as i32).map(|k| a + (b - a) * k as f32 / n).collect()
    }
}

pub(crate) fn places(load: Load, length: f32, top: f32) -> Places {
    let c = Car::new(load, length, top);
    // (through the open door of a car of slats one sees what is there)
    Places { wall: c.side - 1.1, axles: c.axles(), doors: if c.fish() { vec![c.door()] } else { Vec::new() } }
}

/// The heights of the slats: close together at the foot, so that no leg slips through, and none right under
/// the roof, where the real one is open too.
fn slats(c: &Car) -> Vec<[f32; 2]> {
    let (from, to) = (c.foot + 1.6, c.eave - if c.fish() { 1.2 } else { 4.4 });
    let n = ((to - from) / if c.fish() { 2.95 } else { 3.3 }).round();
    let step = (to - from) / n;
    let high = |k: i32| {
        step - if c.fish() {
            -0.02
        } else if k < 2 {
            0.35
        } else {
            1.95
        }
    };
    (0..n as i32).map(|k| [from + step * (k as f32 + 0.5), high(k)]).collect()
}

fn shell(c: &Car) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    timbers(m, [c.half, c.body, c.side], true);
    let (y, foot, eave) = (c.side, c.foot, c.eave);
    block(m, vec3(0.0, 0.0, foot + BED - 0.6), vec3(c.body * 2.0 - 0.4, y * 2.0 - 1.4, 1.2), mark(LITTER));
    if c.fish() {
        block(m, vec3(0.0, 0.0, (foot + eave) * 0.5), vec3(c.body * 2.0 - 1.0, y * 2.0 - 2.6, eave - foot), mark(LEAF));
    }
    let posts = c.posts();
    for s in [-1.0, 1.0] {
        let at = turned_to(s);
        for t in [-1.0, 1.0] {
            let (a, b) = (WIDE + 0.4, c.body - 0.3);
            for [z, high] in slats(c) {
                block(m, at(t * (a + b) * 0.5, y - 1.0, z), vec3(b - a, 0.8, high), mark(SLAT));
            }
            for (k, &x) in posts.iter().enumerate() {
                let wide = if k == 0 || k + 1 == posts.len() { 2.0 } else { 1.7 };
                bar(m, at(t * x, y - 0.1, foot + 0.2), at(t * x, y - 0.1, eave), Vec3::X, [1.1, wide], alike(POST));
            }
            // braces: that of the last panel falls to the door, the others to the end of the car
            for (k, w) in posts.windows(2).enumerate() {
                let (low, high) = (foot + 2.8, eave - 1.8);
                let [a, b] = [w[0] + 1.2, w[1] - 1.2];
                let (p, q) = if k + 2 == posts.len() { ((a, low), (b, high)) } else { ((a, high), (b, low)) };
                bar(m, at(t * p.0, y - 0.25, p.1), at(t * q.0, y - 0.25, q.1), Vec3::Y, [1.5, 0.8], mark(POST));
            }
        }
        // the plate under the roof and the sill, over the whole length
        block(m, at(0.0, y - 0.2, eave - 0.3), vec3(c.body * 2.0, 1.5, 2.2), mark(EDGE));
        block(m, at(0.0, y - 0.15, foot + 0.9), vec3(c.body * 2.0, 1.4, 1.9), mark(EDGE));
        // a board for the number over some panels
        let ([a, b], [z, high]) = (board(c), sign(c));
        block(m, at((a + b) * 0.5, y + 0.65, z), vec3(b - a, 0.5, high * 2.0), mark(SIGN));
        // the track of the door, which goes to the back on both sides, and the guide below
        let [_, [z0, z1]] = c.door();
        for (z, high) in [(z1 + 1.2, 0.9), (z0 - 0.8, 0.5)] {
            bar(m, vec3(-WIDE - SLIDE - 0.4, s * (y + 1.3), z), vec3(WIDE + 0.9, s * (y + 1.3), z), Vec3::Z, [0.5, high], mark(IRON));
        }
        for x in row(4, (SLIDE + 13.0) / 3.0) {
            block(m, vec3(x - SLIDE * 0.5, s * (y + 0.8), z1 + 1.2), vec3(0.6, 1.2, 1.3), alike(IRON));
        }
        end(m, c, s);
        // rungs at one corner, a grab iron at the other
        for k in 0..5 {
            let z = 15.4 + k as f32 * (eave - 17.6) / 4.0;
            grab(m, at(-c.body + 2.6, y + 0.3, z), Vec3::X, Vec3::Y * s, [3.8, 0.9], 0.2, alike(IRON));
        }
        grab(m, at(c.body - 2.6, y + 0.3, 15.6), Vec3::X, Vec3::Y * s, [3.8, 0.9], 0.2, alike(IRON));
        for t in [-1.0, 1.0] {
            // bolts of the truss go through iron plates at the corners
            block(m, at(t * (c.body - 0.9), y + 0.5, 13.0), vec3(1.7, 0.35, 2.6), alike(IRON));
        }
    }
    roof(m, c);
    brake(m, c.body + 1.6, 6.2, c.top + 4.0);
    mesh
}

/// The height of the board with the number and half its own. On the car for fish it is larger; on the
/// others it lies lower, clear of the animals.
fn sign(c: &Car) -> [f32; 2] {
    let (up, half) = if c.fish() { (0.56, 3.9) } else { (0.42, 2.9) };
    [c.foot + (c.eave - c.foot) * up, half]
}

/// From where to where that board goes, from the door to the end of the car.
fn board(c: &Car) -> [f32; 2] {
    let posts = c.posts();
    let last = posts.len() - 1;
    [posts[last.saturating_sub(if c.fish() { 3 } else { 2 })] - 0.8, posts[last] - 0.8]
}

fn end(m: &mut Mesh, c: &Car, s: f32) {
    let at = turned_to(s);
    let (y, foot, eave) = (c.side, c.foot, c.eave);
    for [z, high] in slats(c) {
        block(m, at(c.body - 0.9, 0.0, z), vec3(0.8, y * 2.0 - 1.4, high), mark(END));
    }
    // the gable over them
    let p = |y: f32, z: f32| at(c.body - 1.2, y, z);
    let out = at(0.8, 0.0, 0.0);
    crate::bake::shapes::plate(m, &[p(-y + 0.4, eave - 1.0), p(y - 0.4, eave - 1.0), p(0.0, c.top - 0.7)], out, mark(END), mark(END));
    for t in [-1.0, 1.0] {
        for w in [y - 0.9, 5.2] {
            bar(m, at(c.body + 0.1, t * w, foot), at(c.body + 0.1, t * w, eave + 0.2), Vec3::Y, [1.2, 1.9], alike(POST));
        }
        bar(m, at(c.body - 0.1, t * 6.4, eave - 1.6), at(c.body - 0.1, t * (y - 2.0), foot + 2.6), Vec3::X, [1.4, 0.8], alike(POST));
    }
    block(m, at(c.body + 0.1, 0.0, eave - 0.6), vec3(1.3, y * 2.0, 1.8), mark(EDGE));
    grab(m, at(c.body + 0.6, 10.6, 20.0), Vec3::Y, Vec3::X * s, [4.0, 0.9], 0.2, alike(IRON));
}

fn roof(m: &mut Mesh, c: &Car) {
    let (y, eave) = (c.side, c.eave);
    let over = 1.2;
    let roof = both(&[(y + over, eave + 0.35), (y + over, eave + 0.95), (0.0, c.top)]);
    let long = c.body + 1.3;
    let part = |i: usize| match i {
        1 | 2 => mark(ROOF),
        4 => mark(CEILING),
        _ => mark(EDGE),
    };
    loft(m, [-long, long], [&roof, &roof], |_| false, part, mark(EDGE));
    let up = c.top + 0.95;
    for k in [-1.0, 0.0, 1.0] {
        bar(m, vec3(-long - 1.4, k * 1.9, up), vec3(long + 1.4, k * 1.9, up), Vec3::Z, [1.7, 0.4], mark(WALK));
    }
    let n = (c.body / 5.5).floor();
    for x in row(n as i32, 2.0 * long / n) {
        block(m, vec3(x, 0.0, c.top + 0.3), vec3(1.0, 5.6, 1.2), alike(EDGE));
    }
    if !c.fish() {
        return;
    }
    // tanks are filled and iced through these, each under a cap
    for (k, x) in row(4, c.body * 0.48).into_iter().enumerate() {
        let y = if k % 2 == 0 { 8.6 } else { -8.6 };
        let z = eave + 1.4;
        block(m, vec3(x, y, z + 0.6), vec3(8.2, 7.4, 1.6), alike(HATCH));
        let cap = [(0.0, 0.0), (0.0, 2.3), (2.0, 2.1), (2.1, 3.0), (2.5, 3.0), (3.6, 1.0), (4.1, 0.8), (4.1, 0.0)];
        turned(m, vec3(x, y, z + 1.0), Vec3::Z, &cap, 10, |_| alike(HATCH));
    }
}

fn doors(c: &Car) -> Mesh {
    let mut m = Mesh::default();
    let [_, [z0, z1]] = c.door();
    for s in [-1.0, 1.0] {
        let y = |off: f32| s * (c.side + off);
        let mid = (z0 + z1) * 0.5;
        if c.fish() {
            block(&mut m, vec3(0.0, y(1.3), mid), vec3(WIDE * 2.0 + 0.6, 0.6, z1 - z0 + 0.4), mark(DOOR));
        } else {
            // upright slats in their frame
            for x in row(6, 2.25) {
                block(&mut m, vec3(x, y(1.3), mid), vec3(1.45, 0.6, z1 - z0 - 0.4), alike(DOOR));
            }
        }
        for x in [-WIDE + 0.7, WIDE - 0.7] {
            block(&mut m, vec3(x, y(1.5), mid), vec3(1.7, 0.9, z1 - z0 + 0.4), alike(POST));
        }
        for z in [z0 + 0.8, z0 + (z1 - z0) * 0.5, z1 - 0.8] {
            block(&mut m, vec3(0.0, y(1.65), z), vec3(WIDE * 2.0 + 0.3, 0.9, 1.8), mark(POST));
        }
        for x in [-4.6, 4.6] {
            block(&mut m, vec3(x, y(2.15), z1 + 0.2), vec3(1.0, 0.35, 3.0), alike(IRON));
            drum(&mut m, vec3(x, y(1.6), z1 + 1.7), vec3(x, y(2.2), z1 + 1.7), 0.9, 8, alike(IRON));
        }
        block(&mut m, vec3(WIDE - 1.2, y(2.2), mid + 2.6), vec3(3.2, 0.4, 0.8), alike(IRON));
        rods(
            &mut m,
            &[vec3(-WIDE + 1.0, y(1.9), mid - 3.0), vec3(-WIDE + 1.0, y(2.7), mid - 2.4), vec3(-WIDE + 1.0, y(2.7), mid + 0.6)],
            0.24,
            alike(IRON),
        );
    }
    m
}

/// The meshes: the car, what stands around its wheels, a pair of these, the doors, the load.
pub(crate) fn build(load: Load, length: f32, top: f32) -> Built {
    let c = Car::new(load, length, top);
    let mut shell = shell(&c);
    let mut frame = Mesh::default();
    let axles = c.axles();
    for s in [-1.0, 1.0] {
        archbar(&mut frame, s, s * (c.half - 16.0), (axles[3] - axles[2]) * 0.5);
    }
    let mut wheels = pair(Wheels::Cast, 13.2);
    let mut doors = doors(&c);
    let mut herd = Mesh::default();
    for (k, b) in c.herd.iter().enumerate() {
        // (the legs of the cattle are behind the lower slats)
        if load == Load::Pigs { herd::pig(&mut herd, b, true) } else { herd::cow(&mut herd, b, k, false) }
    }
    let fine = |part: u8| match part {
        FLOOR | LEAF | CEILING => 0.3,
        LEG | HORN => 0.4,
        HIDE.. => 0.55,
        IRON | STEP | SPRING | SOLE | LITTER => 0.7,
        ROOF | EDGE | WALK | HATCH => 0.75,
        _ => 1.0,
    };
    lift(&mut wheels, ALOFT);
    let baked = {
        let mut all = vec![&mut shell, &mut frame, &mut wheels, &mut doors];
        if !c.herd.is_empty() {
            all.push(&mut herd);
        }
        let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 11.0, fine: &fine, also: &[], loose: 2 };
        bake(&mut all, &plan, |p| paint(p, &c))
    };
    lift(&mut wheels, -ALOFT);
    Built { meshes: vec![shell, frame, wheels, doors, herd], baked, more: Vec::new() }
}

fn paint(p: &mut Canvas, c: &Car) {
    let own = Wear::default();
    p.wear = match p.part() {
        SLAT | END | DOOR => Wear { grime: 0.6, dust: 0.35, reach: 21.0, soot: 0.0, rain: 0.35, edges: 0.6, rust: 0.0, ..own },
        POST | EDGE | SIGN => Wear { grime: 0.5, dust: 0.3, reach: 19.0, soot: 0.15, rain: 0.3, edges: 0.7, rust: 0.0, ..own },
        ROOF | WALK | HATCH => Wear { grime: 0.55, dust: 0.0, soot: 0.35, rain: 0.2, edges: 0.4, rust: 0.0, ..own },
        LITTER | CEILING | LEAF => Wear { grime: 0.5, dust: 0.0, soot: 0.0, rain: 0.0, edges: 0.0, rust: 0.0, ..own },
        SPRING => Wear { rust: 0.1, soot: 0.0, ..own },
        SOLE | STEP => Wear { rust: 0.0, soot: 0.0, rain: 0.2, ..own },
        _ => Wear { grime: 0.6, dust: 0.3, reach: 15.0, soot: 0.0, rain: 0.2, edges: 0.5, ..own },
    };
    under(p);
    let slat = Boards { wide: 60.0, upright: false, joint: 0.0 };
    worn(p, &[SLAT, END], slat, if c.fish() { 0.3 } else { 0.62 });
    worn(
        p,
        &[DOOR],
        if c.fish() { Boards { wide: 1.5, upright: true, joint: 0.17 } } else { Boards { wide: 60.0, upright: true, joint: 0.0 } },
        0.4,
    );
    worn(p, &[POST, EDGE, SIGN], slat, 0.2);
    let rows = slats(c);
    let step = rows[1][0] - rows[0][0];
    p.all(&[SLAT, END], |d, s| {
        // each board has its own age
        let k = ((s.at.z - rows[0][0]) / step + 0.5).floor();
        d.light(0.84 + 0.3 * chance(k + s.at.x.signum() * 5.0 + 20.0, s.at.y.signum()));
        let out = s.at.y * s.n.y > 0.5 || s.at.x * s.n.x > 0.5;
        if !out && s.n.z.abs() < 0.7 {
            // never painted inside; dark, so that the animals stand out against it
            d.mix([86, 68, 50], 0.8);
            d.dull(0.8);
        }
        if c.fish() {
            let joint = ramp(((s.at.z - rows[0][0]) / step + 0.5 - k - 0.5).abs() * step, step * 0.5 - 0.2, step * 0.5 - 0.06);
            d.high -= 0.16 * joint;
            d.light(1.0 - 0.4 * joint);
        } else {
            let [a, b] = s.flat;
            let lime = ramp(s.at.z, c.foot + 11.0, c.foot + 3.0) * ramp(NOISE.rough(a * 0.22, b * 0.12 + 4.0), 0.3, 0.66);
            d.mix([206, 196, 178], 0.45 * lime);
        }
    });
    if c.fish() {
        // a white board that one can read from afar
        p.all(&[SIGN], |d, _| d.mix([222, 218, 204], 0.9));
    }
    p.all(&[ROOF], |d, s| {
        fresh(d, s, [122, 106, 92], 90.0);
        d.boards(s, Boards { wide: 2.4, upright: true, joint: 0.2 });
        let [a, b] = s.flat;
        d.mix([112, 58, 46], 0.6 * ramp(NOISE.rough(a * 0.14, b * 0.12 + 3.0), 0.36, 0.6));
    });
    p.all(&[WALK], |d, s| fresh(d, s, [160, 144, 120], 60.0));
    p.all(&[CEILING], |d, s| fresh(d, s, [150, 126, 96], 2.4));
    p.all(&[LEAF], |d, s| d.planks(s, Boards { wide: 1.8, upright: false, joint: 0.1 }));
    p.all(&[LITTER], |d, s| {
        d.lumps(s, [180, 150, 90]);
        d.high *= 0.3;
        (d.shine, d.mirror) = (16.0, 0.0);
        d.mix(DUST, 0.4);
    });
    p.all(&[HATCH], |d, s| {
        d.zinc(s);
        d.light(0.72);
        d.rust(s, 0.3);
    });
    if c.load == Load::Pigs {
        herd::paint_pigs(p, &c.herd)
    } else {
        herd::paint_cattle(p, &c.herd, 0.15)
    }
    letters(p, c);
}

/// What lies below the floor.
fn under(p: &mut Canvas) {
    p.all(&[FLOOR, IRON], |d, s| d.iron(s));
    p.all(&[SPRING], |d, s| {
        d.iron(s);
        d.light(1.2);
    });
    p.all(&[COIL], coil);
    paint_wheels(p, Wheels::Cast);
    p.all(&[WEB], |d, s| {
        // cast with holes: they are dark
        let (a, r) = (s.at.x.atan2(s.at.z - AXLE - ALOFT), s.at.x.hypot(s.at.z - AXLE - ALOFT));
        let hole = ramp(((a * 3.0 / std::f32::consts::PI).fract().abs() - 0.5).abs() * r, 0.8, 0.6) * ramp((r - 2.7).abs(), 0.6, 0.5);
        d.light(1.0 - 0.6 * hole);
        d.high -= 0.3 * hole;
    });
    worn(p, &[SOLE], Boards { wide: 40.0, upright: false, joint: 0.0 }, 0.3);
    p.all(&[SOLE], |d, _| d.light(0.8));
    p.all(&[STEP], |d, s| d.planks(s, Boards { wide: 9.0, upright: false, joint: 0.12 }));
}

fn letters(p: &mut Canvas, c: &Car) {
    let w = p.lay(&[SIGN]);
    let ([a, b], [z, high]) = (board(c), sign(c));
    for k in [-1.0, 1.0] {
        p.joint(&w, [-b, z + k * high / 3.0], [-a, z + k * high / 3.0], 0.16);
    }
    if !p.outside() {
        return;
    }
    // (what is built to the front lies to the left as one sees it)
    for x in [-b + 0.6, -(a + b) * 0.5, -a - 0.6] {
        p.rivets(&w, [x, z + 0.5 - high], [x, z - 0.5 + high], 1.3, 0.16);
    }
    if c.fish() {
        // the word and a fish beside it
        let (size, long) = (4.2, 9.6);
        let word = width("FISH", size, 1.0);
        // (clear of the frame of the door)
        let from = -(a + b + word + long + 3.2) * 0.5;
        p.write(&w, [from, z - size * 0.5 + 0.5], size, 1.0, "FISH", [44, 46, 50]);
        p.write(&w, [from, z - high + 0.7], 1.2, 0.95, "NO 318", [44, 46, 50]);
        fish(p, &w, [from + word + 1.6 + long * 0.5, z], long);
    } else {
        let [big, number] = if c.load == Load::Cattle { ["STOCK", "NO 1163"] } else { ["HOGS", "NO 1207"] };
        p.write_by(&w, [-b + 1.4, z - 0.5], 2.7, 1.0, big, Dab::mix_second);
        p.write_by(&w, [-b + 1.4, z - 2.4], 1.3, 0.95, number, Dab::mix_second);
    }
    let e = p.lay(&[EDGE]);
    p.write_by(&e, [c.body - 13.0, c.eave - 0.95], 1.25, 0.95, "CAPY 24000", Dab::mix_second);
    let s = p.lay(&[SLAT]);
    p.runs(&s, [[-c.body, c.body], [c.foot, c.eave]], GRIME, 0.35, 5.0);
    for x in c.posts().iter().flat_map(|&x| [x, -x]) {
        for by in [-1.35, 1.35] {
            p.rivets(&s, [x + by, c.foot + 2.4], [x + by, c.eave - 1.8], 1.48, 0.14);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;

    const LENGTHS: [f32; 2] = [87.7, 118.6];
    const TOPS: [f32; 2] = [40.93, 46.51];

    #[test]
    fn it_knows_the_games_cars_for_animals_and_fish() {
        assert_eq!([load("Livestock_Car.kfm"), load("fish_car_v1.KFM")], [Some(Load::Cattle), Some(Load::Fish)]);
        assert_eq!(load("Swine_Car_v2.kfm"), Some(Load::Pigs));
        for other in ["Food_Car.kfm", "Dairy_Car_v2.kfm", ""] {
            assert_eq!(load(other), None, "{other}");
        }
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_games_animations_shut_the_doors_on_a_load_and_show_the_animals() {
        use crate::model::Binding;
        use crate::wagons::LOAD;
        const UNLOAD: usize = LOAD + 3;
        let assets = crate::assets::Assets::open(&crate::world::install_dir()).unwrap();
        for (name, style, len) in [
            ("Livestock_Car_v1", "_freight_1830", 177.0),
            ("Swine_Car_v1", "_freight_1830", 255.0),
            ("Fish_Car_v1", "_freight_1830", 185.0),
            ("Livestock_Car_v1", "_freight_europe_1830", 255.0),
            ("Swine_Car_v1", "_freight_europe_1830", 177.0),
            ("Fish_Car_v1", "_freight_europe_1830", 185.0),
            ("Fish_Car_v2", "_freight_europe_1900", 192.0),
            ("Fish_Car_v2", "_freight_europe_1900", 255.0),
            ("Fish_Car_v2", "_freight_1900", 192.0),
            ("Fish_Car_v2", "_freight_1950", 255.0),
        ] {
            let file = &format!("{name}.kfm");
            let body = Some(crate::economy::Body { style: style.into(), len, back: -len * 0.5, height: 0 });
            let size = Size::of(&crate::economy::Car { body, ..crate::economy::Car::empty(0) }, Some(2)).unwrap();
            assert!(size.fits(file) && size.painted_as(file) && size.own_paint(file).is_some(), "{file} {style}");
            let made = crate::steel::make(size, file, None).unwrap();
            let mut body = Body::load(&assets, file, &crate::wagons::EVENTS).unwrap();
            crate::steel::dress(&mut body, size, [0.0; 2], file, &made.shape);
            for p in &body.model.parts {
                let all = [&p.texture, &p.normal_map, &p.spec_map, &p.env_mask];
                let ours = |n: &&String| !n.to_ascii_lowercase().contains("wheel");
                assert!(all.into_iter().flatten().filter(ours).all(|n| made.pictures.iter().any(|m| m.0 == *n)), "{file} {style}");
            }
            // how far back the doors are
            let slide = body.model.nodes.iter().position(|n| n.name == crate::doors::SLIDE).unwrap();
            let door = body.model.parts.iter().position(|p| matches!(p.binding, Binding::Rigid(n) if n == slide)).unwrap();
            let at = |act: usize, share: f32| body.pose(&[(act, body.lasts(act) * share)]).0[door].bones[1][3];
            let shut = at(1, 0.5);
            let way = at(2, 0.0) - shut;
            assert!((-48.0..-34.0).contains(&way), "{file} {style} {way}");
            assert!((at(3, 0.5) - shut).abs() < 3.0 && (at(4, 0.5) - shut - way).abs() < 3.0, "{file} {style} on its way");
            for (act, ends) in [(LOAD, [way, 0.0]), (UNLOAD, [0.0, way])] {
                for (share, by) in [(0.0, ends[0]), (0.998, ends[1])] {
                    assert!((at(act, share) - shut - by).abs() < 2.0, "{file} {style} {act} {share}: {}", at(act, share) - shut);
                }
            }
            // the animals are there in a full car only
            let herd: Vec<usize> = (0..body.model.parts.len()).filter(|&k| body.model.parts[k].surface.turn.is_some()).collect();
            assert_eq!(herd.len(), if name.starts_with("Fish") { 0 } else { 2 }, "{file} {style}");
            let solid = |act: usize, k: usize| body.pose(&[(act, 0.0)]).0[k].solid;
            assert!(herd.iter().all(|&k| solid(1, k) == 1.0 && solid(2, k) == 0.0), "{file} {style}");
        }
    }

    #[test]
    fn it_is_closed_and_the_animals_stand_in_it() {
        for load in [Load::Cattle, Load::Pigs, Load::Fish] {
            for (length, top) in LENGTHS.into_iter().flat_map(|l| TOPS.map(|t| (l, t))) {
                let c = Car::new(load, length, top);
                for m in [shell(&c), doors(&c)] {
                    assert_eq!(closed(&m), Ok(()), "{load:?} {length} {top}");
                    let reach = |k: usize| m.positions.iter().map(|p| p[k].abs()).fold(0.0, f32::max);
                    let low = m.positions.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
                    assert!(reach(0) < length * 0.5 + 0.8 && reach(1) < 20.0 && low > 1.5, "{load:?} {} {} {low}", reach(0), reach(1));
                }
                let built = build(load, length, top);
                for p in &built.meshes[4].positions {
                    assert!(p[0].abs() < c.body - 1.0 && p[1].abs() < c.side - 1.3 && p[2] > c.foot && p[2] < c.eave, "{load:?} {p:?}");
                }
                let [body, frame, wheels, doors, herd] = std::array::from_fn(|k| built.meshes[k].triangles.len());
                let all = body + frame + wheels * 4 + doors + herd;
                // (the two bogies alone take 2900, as under the boxcar)
                assert!(body < 3000 && all < 7400, "{load:?} {length}: {all}, of these {body} {doors} {herd} above");
            }
        }
    }
}
