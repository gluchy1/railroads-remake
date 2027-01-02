//! Animals on the map: herds of cattle and sheep on the meadows around the towns, wolves and bears
//! deep in the woods, who run from the trains. All are the game's own: its cattle and sheep stand in
//! threes at the farms, here each of the three goes by itself. Where they live follows from the map
//! alone, so they are at the same places after loading, and nothing of them is in a save.

use crate::actors::{Act, Actor, Body};
use crate::assets::Assets;
use crate::cues::{BEFORE, Played};
use crate::frustum::Frustum;
use crate::fx::Effects;
use crate::industries::SITE_SCALE;
use crate::meshes::Drawn;
use crate::model::Binding;
use crate::render_model::ModelCache;
use crate::world::World;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

/// One herd or pack at most lives in a square of the map this wide.
const SQUARE: f32 = 1500.0;
/// How far from cattle and sheep the wild ones are.
const SHY: f32 = 1300.0;
/// How near to a wood the wild ones are.
const EDGE: f32 = 330.0;
/// How many places in it are looked at, and how many of them have a herd if there is a meadow.
const TRIES: usize = 12;
const HERDS: f32 = 0.5;
/// How many have a pack of wolves or a bear where they were common, if there is a place for them.
const PACKS: f32 = 0.55;
const LONE: f32 = 0.4;
/// How far from the middle of a town the meadows begin, for its first size and for each more, and end.
const TOWN: [f32; 2] = [850.0, 170.0];
const MEADOWS: f32 = 3600.0;
/// How far the wild ones keep from towns and works.
const WILD: f32 = 2600.0;
const WORKS: f32 = 520.0;
/// What stays free beside a track, and beside where a wild one lives.
const TRACK: f32 = 46.0;
/// A train that comes so near is run from, so far.
const AFRAID: f32 = 620.0;
const FLIGHT: [f32; 2] = [500.0, 800.0];
/// Further from the eye than this they are smaller than a dot of the screen: by then each has shrunk away, one
/// sooner than the other, or whole herds would vanish at once. (Camera Distance on Far: 16 500 from what it looks at.)
const SEEN: f32 = 42_000.0;
/// From here on they stand still.
const STILL: f32 = 14_000.0;
/// From here on they move on every third frame only.
const AFAR: f32 = 6000.0;

/// How many there are in a year, as parts of the most there ever were; of the herds, how many are sheep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fauna {
    pub wolves: f32,
    pub bears: f32,
    pub sheep: f32,
}

/// The part of the world a map shows, as far as its animals differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Britain,
    France,
    Germany,
    Balkans,
    Northeast,
    Midwest,
    Northwest,
    Southwest,
    /// Invented land and maps of mods, by the engines sold there.
    Europe,
    America,
}

impl Region {
    /// By what the game calls most of the towns, so other maps with them are right too.
    pub fn of(world: &World) -> Self {
        Self::by(world.cities.iter().map(|c| c.tag.as_str()), world.europe)
    }

    fn by<'a>(towns: impl Iterator<Item = &'a str> + Clone, europe: bool) -> Self {
        const TOWNS: [(&str, Region); 9] = [
            ("TAG_UK_", Region::Britain),
            ("TAG_FRANCE_", Region::France),
            ("TAG_GERMANY_", Region::Germany),
            ("TAG_MP_03_", Region::Balkans),
            ("TAG_US_NORTHEAST_", Region::Northeast),
            ("TAG_US_MIDWEST_", Region::Midwest),
            ("TAG_US_NORTHWEST_", Region::Northwest),
            ("TAG_US_SOUTHWEST_", Region::Southwest),
            ("TAG_US_EAST_", Region::Northeast),
        ];
        let all = towns.clone().count();
        let most = TOWNS.iter().find(|t| 2 * towns.clone().filter(|n| n.starts_with(t.0)).count() > all);
        most.map_or(if europe { Self::Europe } else { Self::America }, |t| t.1)
    }
}

/// How many animals there are, as parts of the most there ever were, and how many of the herds are sheep.
/// Wolves and bears went as the land was settled; what is known of it is in `docs/animals.md`.
pub fn fauna(year: i32, region: Region) -> Fauna {
    use Region::*;
    let between = |all: &[(i32, f32)]| {
        let k = all.iter().position(|y| y.0 > year).unwrap_or(all.len());
        match (k.checked_sub(1).map(|k| all[k]), all.get(k)) {
            (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (year - a.0) as f32 / (b.0 - a.0) as f32,
            _ => all[k.min(all.len() - 1)].1,
        }
    };
    const NONE: &[(i32, f32)] = &[(0, 0.0)];
    let (wolves, bears, sheep): (&[_], &[_], f32) = match region {
        // none since long before
        Britain => (NONE, NONE, 0.65),
        France => (&[(1830, 0.6), (1880, 0.25), (1930, 0.0)], NONE, 0.4),
        // the last bear 1835, the last wolf 1904
        Germany => (&[(1830, 0.35), (1850, 0.1), (1904, 0.0)], NONE, 0.35),
        Europe => (&[(1830, 0.5), (1900, 0.1), (1930, 0.0)], &[(1830, 0.1), (1870, 0.0)], 0.4),
        Balkans => (&[(1830, 0.9), (1950, 0.5)], &[(1830, 0.7), (1950, 0.4)], 0.7),
        Northeast => (&[(1830, 0.5), (1890, 0.0)], &[(1830, 0.7), (1900, 0.3)], 0.3),
        Midwest => (&[(1830, 1.0), (1900, 0.3), (1950, 0.0)], &[(1830, 0.5), (1880, 0.15)], 0.15),
        Northwest => (&[(1830, 1.0), (1900, 0.5), (1935, 0.0)], &[(1830, 1.0), (1920, 0.6)], 0.25),
        Southwest => (&[(1830, 0.8), (1900, 0.3), (1950, 0.0)], &[(1830, 0.6), (1925, 0.3)], 0.25),
        America => (&[(1830, 0.9), (1900, 0.3), (1940, 0.0)], &[(1830, 0.8), (1920, 0.4)], 0.25),
    };
    Fauna { wolves: between(wolves), bears: between(bears), sheep }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sort {
    Cow,
    Sheep,
    Wolf,
    Bear,
}

impl Sort {
    fn wild(self) -> bool {
        matches!(self, Self::Wolf | Self::Bear)
    }
    /// Models, the node of the model that carries each, their events, size, and how far apart they keep.
    fn looks(self) -> (&'static str, &'static [&'static str], &'static [i32], f32, f32) {
        match self {
            Self::Cow => ("cow.kfm", &["d_cow_01", "d_cow_02", "d_cow_03"], &[301], SITE_SCALE, 62.0),
            Self::Sheep => ("sheepfarm_stockpile_node.kfm", &["d_sheep_01", "d_sheep_02", "d_sheep_03"], &[301], SITE_SCALE * 0.7, 43.0),
            // (twice as large in the Tutorial, where they stand alone: here they have to fit to the cattle)
            Self::Wolf => ("wolf.kfm", &[""], &[1000, 1001, 1010], 0.62, 70.0),
            Self::Bear => ("bear.kfm", &[""], &[1000, 1001, 1010], 0.82, 110.0),
        }
    }
    /// How far one runs in a second.
    fn pace(self) -> f32 {
        if self == Self::Bear { 95.0 } else { 110.0 }
    }
}

/// How many coats cattle and sheep have; the first of the cattle is the picture of the game.
const COATS: usize = 3;
/// In how many ways the cattle of a coat are spotted.
const SPOTS: usize = 3;

/// The colour of a point of the game's picture in another coat.
fn coat(sort: Sort, which: usize, c: Vec3, at: Vec2) -> Vec3 {
    let mut light = c.dot(vec3(0.3, 0.59, 0.11));
    let (which, spots) = (which % COATS, which / COATS);
    let plain = c.max_element() - c.min_element() < 0.1;
    if sort == Sort::Cow && spots > 0 && plain {
        // more spots, so that not all of a herd are the same
        let a = spots as f32 * 2.1;
        let n = (at.x * 15.0 + a).sin() * (at.y * 13.0 + a * 1.7).sin() + 0.5 * (at.x * 27.0 - at.y * 22.0 + a).sin();
        light *= 1.0 - 0.94 * ((n - 0.5) * 14.0).clamp(0.0, 1.0);
    }
    match (sort, which) {
        // the sheep are ochre with dark stripes, which is much on a meadow: cream, darker, and brown ones;
        // face and legs are without colour and stay as they are
        (Sort::Sheep, _) => {
            let wool = ((c.max_element() - c.min_element()) * 5.0).min(1.0);
            let of = [vec3(1.0, 0.87, 0.64), vec3(0.88, 0.74, 0.53), vec3(0.42, 0.32, 0.23)][which];
            c.lerp(of * (0.72 + 0.5 * light), wool)
        }
        // (the wolf of the game is nearly black from above)
        (Sort::Wolf, _) => c * 1.5 + vec3(0.085, 0.078, 0.066),
        // black and white; red and white; brown all over
        (_, 1) => vec3(0.37, 0.2, 0.11).lerp(vec3(0.93, 0.9, 0.84), light),
        (_, 2) => vec3(0.3, 0.16, 0.085).lerp(vec3(0.62, 0.4, 0.23), light),
        _ if spots > 0 && plain => vec3(0.05, 0.045, 0.05).lerp(vec3(0.95, 0.94, 0.92), light),
        _ => c,
    }
}

const STANDS: usize = 0;
const LOOKS: usize = 1;
const RUNS: usize = 2;
/// How much of its movement is left while one of a herd rests: it still breathes.
const RESTING: f32 = 0.06;

/// One animal where it lives.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub sort: Sort,
    pub at: Vec2,
    pub turn: f32,
    pub size: f32,
    /// Which of the looks, and of the coats.
    pub look: usize,
    pub coat: usize,
    /// How far on in what it does when it is first seen, 0 to 1.
    pub ahead: f32,
}

/// Numbers from 0 to 1, the same ones every time.
struct Chance(u32);

impl Chance {
    fn of(col: i32, row: i32) -> Self {
        let mix = |h: u32, v: i32| (h ^ v as u32).wrapping_mul(0x85eb_ca6b).rotate_left(13);
        let mut c = Self(mix(mix(0x51ed_270b, col), row));
        c.next();
        c
    }
    fn next(&mut self) -> f32 {
        self.0 = (self.0 ^ (self.0 >> 15)).wrapping_mul(0x2c1b_3c6d).wrapping_add(0x3039);
        ((self.0 >> 12) & 0xffff) as f32 / 65536.0
    }
    fn within(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next()
    }
}

/// What the places are chosen by.
pub struct Land<'a> {
    pub half: f32,
    /// Middle and size of the towns, and the middles of the works.
    pub towns: &'a [(Vec2, u32)],
    pub works: &'a [Vec2],
    /// Whether it is dry and how level, 0 to 1.
    pub level: &'a dyn Fn(Vec2) -> Option<f32>,
    pub grass: &'a dyn Fn(Vec2) -> bool,
    /// How wooded the country is there, 0 to 1.
    pub woods: &'a dyn Fn(Vec2) -> f32,
}

/// All animals of the map.
pub fn places(land: &Land, fauna: Fauna) -> Vec<Place> {
    let mut all: Vec<Place> = Vec::new();
    let n = (land.half / SQUARE).ceil() as i32;
    for (col, row) in (-n..n).flat_map(|c| (-n..n).map(move |r| (c, r))) {
        let mut c = Chance::of(col, row);
        // (all drawn at once: what one year has does not change what the others get)
        let [meadow, which, wolf, bear, many] = std::array::from_fn(|_| c.next());
        let spots: [Vec2; TRIES] =
            std::array::from_fn(|_| vec2((col as f32 + c.within(0.1, 0.9)) * SQUARE, (row as f32 + c.within(0.1, 0.9)) * SQUARE));
        let firm = |p: Vec2, flat: f32| (land.level)(p).is_some_and(|l| l > flat);
        let free = |p: Vec2| p.abs().max_element() < land.half && !land.works.iter().any(|w| w.distance(p) < WORKS);
        let town = |p: Vec2| land.towns.iter().map(|&(t, size)| t.distance(p) - TOWN[1] * size as f32).fold(f32::MAX, f32::min);
        let pasture = |p: Vec2| {
            (TOWN[0]..MEADOWS).contains(&town(p))
                && (land.grass)(p)
                && (0..6).all(|k| firm(p + Vec2::from_angle(k as f32) * 150.0, 0.94))
                && (land.woods)(p) < 0.3
        };
        // (at the edge of a wood, or in a clearing: among the trees nobody would see them)
        let wood = |p: Vec2| {
            town(p) > WILD
                && (0..6).all(|k| firm(p + Vec2::from_angle(k as f32) * 110.0, 0.9))
                && (land.woods)(p) < 0.4
                && (0..8).any(|k| (land.woods)(p + Vec2::from_angle(k as f32 * PI / 4.0) * EDGE) > 0.5)
                && !land.works.iter().any(|w| w.distance(p) < WORKS * 2.0)
        };
        let find = |good: &dyn Fn(Vec2) -> bool| spots.iter().copied().find(|&p| free(p) && good(p));
        let herd = (meadow < HERDS).then(|| find(&pasture)).flatten();
        let (sort, count, mid) = if let Some(mid) = herd {
            if which < fauna.sheep { (Sort::Sheep, 6 + (many * 7.0) as usize, mid) } else { (Sort::Cow, 4 + (many * 5.0) as usize, mid) }
        } else if wolf < PACKS * fauna.wolves || bear < LONE * fauna.bears {
            let Some(mid) = find(&wood) else { continue };
            if wolf < PACKS * fauna.wolves { (Sort::Wolf, 2 + (many * 3.0) as usize, mid) } else { (Sort::Bear, 1, mid) }
        } else {
            continue;
        };
        let (_, looks, _, _, apart) = sort.looks();
        let from = all.len();
        // about half of a herd look more or less the same way
        let way = c.within(0.0, TAU);
        let hide = (c.next() * COATS as f32) as usize;
        for k in 0..count * 5 {
            if all.len() - from == count {
                break;
            }
            let far = apart * (k as f32 * 1.4).sqrt();
            let at = mid + Vec2::from_angle(k as f32 * 2.4 + way) * far + vec2(c.within(-0.3, 0.3), c.within(-0.3, 0.3)) * apart;
            let turn = way + c.within(-1.0, 1.0) * if c.next() < 0.5 { PI } else { 1.1 };
            let size = c.within(0.9, 1.08);
            let (look, ahead, wool) = ((c.next() * looks.len() as f32) as usize, c.next(), c.next());
            let coat = match sort {
                // (most have the coat of their herd)
                Sort::Cow => {
                    let own = if wool < 0.2 { (wool * 5.0 * COATS as f32) as usize } else { hide };
                    own + COATS * ((wool * 97.0).fract() * SPOTS as f32) as usize
                }
                // (a black one now and then)
                Sort::Sheep => {
                    if wool < 0.06 {
                        2
                    } else {
                        usize::from(wool < 0.5)
                    }
                }
                _ => 0,
            };
            let p = Place { sort, at, turn, size, look, coat, ahead };
            if firm(at, 0.88) && all[from..].iter().all(|o| o.at.distance(at) > apart * 0.95) {
                all.push(p);
            }
        }
    }
    // no herd grazes beside a bear
    let herds: Vec<Vec2> = all.iter().filter(|p| !p.sort.wild()).map(|p| p.at).collect();
    all.retain(|p| !p.sort.wild() || herds.iter().all(|h| h.distance(p.at) > SHY));
    all
}

/// An animal as it is now.
struct Beast {
    sort: Sort,
    home: Vec2,
    at: Vec2,
    turn: f32,
    size: f32,
    act: Act,
    /// Whether it rests, and how fast it moves.
    calm: bool,
    pace: f32,
    /// Seconds left of what it does, and where it runs to.
    left: f32,
    goal: Option<Vec2>,
    actor: Actor,
    /// Middle and bottom of the model in its own space, and which way it looks there.
    foot: Vec3,
    faces: f32,
    /// Track lies where it stands.
    gone: bool,
    /// Seconds since it last moved.
    since: f32,
}

type Look = Option<(Rc<Body>, Vec3, f32)>;

#[derive(Default)]
pub struct Animals {
    bodies: std::collections::HashMap<(Sort, usize, usize), Look>,
    all: Vec<Beast>,
    /// What they live there for, and the track they were kept off last.
    of: Option<u32>,
    track: Option<u64>,
    /// Counts the frames.
    turn: usize,
    /// Goes up when those who stand are others or elsewhere.
    pub version: u32,
}

/// The animal that one of a model's nodes carries, by itself, with where it stands in the model and which way
/// it looks there. A herd is one skin there, each of its animals on bones of its own.
fn body(cache: &mut ModelCache, assets: &Assets, sort: Sort, look: usize, dress: usize) -> Look {
    let (mut b, foot, faces) = single(assets, sort, look)?;
    if matches!(sort, Sort::Sheep | Sort::Wolf) || dress > 0 {
        for p in b.model.parts.iter_mut() {
            let Some(name) = p.texture.take() else { continue };
            let other = format!("{name}|{dress}");
            cache.repaint(assets, &name, &other, |c, at| coat(sort, dress, c, at));
            p.texture = Some(other);
        }
        b.nif = format!("{}|{dress}", b.nif);
    }
    Some((Rc::new(b), foot, faces))
}

/// The same in the coat of the game.
fn single(assets: &Assets, sort: Sort, look: usize) -> Option<(Body, Vec3, f32)> {
    let (kfm, carriers, events, ..) = sort.looks();
    let mut b = Body::load(assets, kfm, events)?;
    let carrier = carriers[look];
    if carrier.is_empty() {
        // (the wild ones look down, against y)
        return Some((b, Vec3::ZERO, -PI / 2.0));
    }
    let Some(root) = b.model.node(carrier) else {
        eprintln!("animals: no {carrier} in {kfm}");
        return None;
    };
    let nodes = &b.model.nodes;
    let below = |mut n: usize| loop {
        if n == root {
            break true;
        }
        match nodes[n].parent {
            Some(up) => n = up,
            None => break false,
        }
    };
    let (mut min, mut max) = (Vec3::MAX, Vec3::MIN);
    for p in &mut b.model.parts {
        let Binding::Skin(bones, held, _) = &p.binding else {
            p.triangles.clear();
            continue;
        };
        let strongest = |v: u32| held[v as usize].iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|h| bones[h.0 as usize].0);
        // (the sheep are there shorn as well)
        let shorn = p.path.iter().any(|n| n.ends_with("_naked"));
        p.triangles.retain(|t| !shorn && t.iter().all(|&v| strongest(v).is_some_and(below)));
        for &v in p.triangles.iter().flatten() {
            let at = Vec3::from(p.positions[v as usize]);
            (min, max) = (min.min(at), max.max(at));
        }
    }
    b.model.parts.retain(|p| !p.triangles.is_empty());
    if b.model.parts.is_empty() {
        eprintln!("animals: nothing on {carrier} in {kfm}");
        return None;
    }
    let neck = nodes.iter().position(|n| n.parent == Some(root) && n.name.ends_with("Neck"));
    let faces = neck.map_or(0.0, |n| Vec3::from(b.model.rest_trans(n)).truncate().to_angle());
    // the head goes up and down
    (b.model.min, b.model.max) = ((min - 6.0).into(), (max + 12.0).into());
    // (the pictures on the card are kept by the name of the model)
    b.nif = format!("{}|{carrier}", b.nif);
    Some((b, ((min + max) * 0.5).with_z(min.z), faces))
}

/// The dry land of a world and how level it is.
fn level(world: &World, p: Vec2) -> Option<f32> {
    let (_, wet) = world.surface_at(p.to_array());
    (!wet && !world.is_wet_at(p.to_array()) && p.abs().max_element() < world.map_half()).then(|| world.facing_at(p.to_array())[2])
}

/// The place of a point in the lists of the map.
fn sample(world: &World, p: Vec2) -> usize {
    let g = world.to_grid(p.to_array()).map(|v| v.round().clamp(0.0, world.grid as f32 - 1.0) as usize);
    world.index(g[0], g[1])
}

/// How wooded the country around a place is: 1 from an eighth of it on.
fn woods(world: &World, p: Vec2) -> f32 {
    const NEAR: f32 = 900.0;
    let around = (0..150).map(|k| p + Vec2::from_angle(k as f32 * 2.4) * (NEAR * (k as f32 / 150.0).sqrt()));
    let trees = around.filter(|&q| world.clutter_tree.get(sample(world, q)).is_some_and(|&t| t > 1)).count();
    (trees as f32 / 20.0).min(1.0)
}

/// Where the animals of a world live.
pub fn of_world(world: &World, fauna: Fauna) -> Vec<Place> {
    const GREEN: [&str; 7] =
        ["Grass_Patch", "Grass_Detail", "Grass_transition", "grass_long", "grass_yellow", "ForestGrass", "Beach_Grassy"];
    let towns: Vec<_> = world.cities.iter().map(|c| (Vec2::from(c.pos), c.level)).collect();
    let works: Vec<_> = world.industries.iter().map(|i| Vec2::from(i.at())).collect();
    places(
        &Land {
            half: world.map_half(),
            towns: &towns,
            works: &works,
            level: &|p| level(world, p),
            grass: &|p| {
                let name = crate::terrain_mat::MATERIALS[world.material_at(p.to_array()) as usize].1;
                GREEN.iter().any(|g| name.starts_with(g))
            },
            woods: &|p| woods(world, p),
        },
        fauna,
    )
}

impl Animals {
    /// Forget them (another game was loaded).
    pub fn clear(&mut self) {
        *self = Self { bodies: std::mem::take(&mut self.bodies), version: self.version + 1, ..Self::default() };
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// Put them where they live, if that has changed: `of` stands for it. `fauna`: how many there are.
    pub fn settle(&mut self, cache: &mut ModelCache, assets: &Assets, world: &World, (of, fauna): (u32, Fauna)) {
        if self.of.replace(of) == Some(of) {
            return;
        }
        let start = std::time::Instant::now();
        self.all.clear();
        for p in of_world(world, fauna) {
            let Some((b, foot, faces)) =
                self.bodies.entry((p.sort, p.look, p.coat)).or_insert_with(|| body(cache, assets, p.sort, p.look, p.coat)).clone()
            else {
                continue;
            };
            let act = (STANDS, b.lasts(STANDS) * p.ahead);
            let actor = Actor::new(cache, assets, b, Mat4::IDENTITY);
            let left = 3.0 + 6.0 * p.ahead;
            let mut b = Beast {
                sort: p.sort,
                home: p.at,
                at: p.at,
                turn: p.turn,
                size: p.size,
                act,
                calm: p.ahead < 0.45,
                pace: if p.ahead < 0.45 { RESTING } else { 1.0 },
                left,
                goal: None,
                actor,
                foot,
                faces,
                gone: false,
                since: 0.0,
            };
            b.stand(world);
            self.all.push(b);
        }
        self.track = None;
        self.version += 1;
        if std::env::var_os("SMR_ANIMALS").is_some() {
            self.all.iter().for_each(|b| eprintln!("animal {:?} ~{:.0},{:.0}", b.sort, b.at.x, b.at.y));
        }
        let many = |s| self.all.iter().filter(|b| b.sort == s).count();
        let [cows, sheep, wolves, bears] = [Sort::Cow, Sort::Sheep, Sort::Wolf, Sort::Bear].map(many);
        eprintln!("animals: {cows} cattle, {sheep} sheep, {wolves} wolves, {bears} bears, {:?}", start.elapsed());
    }

    /// Where those of a sort stand that are so near to a place.
    pub fn near(&self, sort: Sort, at: Vec3, reach: f32) -> impl Iterator<Item = Vec3> + '_ {
        let all = self.all.iter().filter(move |b| b.sort == sort && !b.gone);
        all.map(|b| b.actor.root.transform_point3(b.foot)).filter(move |p| p.distance_squared(at) < reach * reach)
    }

    /// Those in the way of track are gone. `track`: a number that stands for it, and points along it.
    pub fn clear_way(&mut self, track: u64, points: impl FnOnce() -> Vec<Vec2>) {
        if self.track.replace(track) == Some(track) {
            return;
        }
        let points = points();
        for b in &mut self.all {
            b.gone = points.iter().any(|p| p.distance_squared(b.home) < TRACK * TRACK * if b.sort.wild() { 9.0 } else { 1.0 });
        }
        self.version += 1;
    }

    /// Go on by `dt` seconds. `trains`: where their engines are.
    pub fn update(&mut self, world: &World, fx: &mut Effects, (view, eye): (Mat4, Vec3), trains: &[Vec2], dt: f32) {
        let sees = Frustum::new(view);
        self.turn += 1;
        let turn = self.turn;
        for (k, b) in self.all.iter_mut().enumerate().filter(|(_, b)| !b.gone) {
            if b.sort.wild() {
                b.live(world, trains, dt);
            }
            b.since += dt;
            let afar = !b.near(eye, AFAR);
            let waits = afar && !(turn + k).is_multiple_of(3) || !b.near(eye, STILL);
            if b.near(eye, SEEN) && !(waits && b.actor.drawn().is_some()) {
                let dt = std::mem::take(&mut b.since).min(1.0);
                let pace = b.rests(dt);
                let played = Played::on(b.act.0, &mut b.act.1, dt * pace);
                b.actor.play(fx, &[played], None, &sees, dt);
            }
        }
    }

    /// Those that stand still, or those that may run.
    pub fn drawn(&self, wild: bool, eye: Vec3) -> impl Iterator<Item = Drawn<'_>> {
        self.all.iter().filter(move |b| !b.gone && b.sort.wild() == wild && b.near(eye, SEEN)).filter_map(move |b| {
            let foot = b.actor.root.transform_point3(b.foot);
            let much = left(foot.distance(eye), (b.home.x * 0.0137 + b.home.y * 0.0071).rem_euclid(1.0));
            let small = Mat4::from_translation(foot) * Mat4::from_scale(Vec3::splat(much)) * Mat4::from_translation(-foot);
            b.actor.drawn().filter(|_| much > 0.0).map(|d| if much < 1.0 { Drawn { at: small * d.at, ..d } } else { d })
        })
    }
}

/// How much is left of the size of one so far from the eye; `own`: a number from 0 to 1 that it has for itself.
fn left(far: f32, own: f32) -> f32 {
    let end = SEEN * (0.7 + 0.3 * own);
    ((end - far) / (0.25 * end)).clamp(0.0, 1.0)
}

impl Beast {
    fn near(&self, eye: Vec3, reach: f32) -> bool {
        self.actor.root.w_axis.truncate().distance_squared(eye) < reach * reach
    }

    /// Put the model where it is.
    fn stand(&mut self, world: &World) {
        let z = world.surface_at(self.at.to_array()).0;
        let scale = self.sort.looks().3 * self.size;
        self.actor.root = Mat4::from_translation(self.at.extend(z))
            * Mat4::from_rotation_z(self.turn - self.faces)
            * Mat4::from_scale(Vec3::splat(scale))
            * Mat4::from_translation(-self.foot);
    }

    /// How fast it moves now. Cattle and sheep have one movement only: it nearly stops for a while now and then,
    /// for each at its own time.
    fn rests(&mut self, dt: f32) -> f32 {
        if self.sort.wild() {
            return 1.0;
        }
        self.left -= dt;
        if self.left <= 0.0 {
            self.calm = !self.calm;
            self.left = if self.calm { rand::gen_range(3.0, 9.0) } else { rand::gen_range(4.0, 12.0) };
        }
        let to = if self.calm { RESTING } else { 1.0 };
        self.pace += (to - self.pace).clamp(-dt, dt);
        self.pace
    }

    fn does(&mut self, what: usize, left: f32) {
        if self.act.0 != what {
            self.act = (what, BEFORE);
        }
        self.left = left;
    }

    /// What a wild one does: it stands, looks around, runs from trains and home again.
    fn live(&mut self, world: &World, trains: &[Vec2], dt: f32) {
        if dt <= 0.0 {
            return;
        }
        self.left -= dt;
        let afraid = trains
            .iter()
            .copied()
            .filter(|t| t.distance(self.at) < AFRAID)
            .min_by(|a, b| a.distance_squared(self.at).total_cmp(&b.distance_squared(self.at)));
        if let Some(t) = afraid
            && self.goal.is_none_or(|g| g.distance(t) < AFRAID * 0.8)
        {
            self.goal = away(self.at, t, rand::gen_range(FLIGHT[0], FLIGHT[1]), |p| level(world, p).is_some_and(|l| l > 0.75));
        }
        if let Some(goal) = self.goal {
            let way = goal - self.at;
            let step = self.sort.pace() * self.size * dt;
            if way.length() <= step || level(world, self.at + way.normalize() * 30.0).is_none() {
                self.goal = None;
                self.does(LOOKS, self.actor.body.lasts(LOOKS));
            } else {
                self.turn += (crate::network::wrap(way.to_angle() - self.turn + PI) - PI).clamp(-4.0 * dt, 4.0 * dt);
                let ahead = Vec2::from_angle(self.turn);
                self.at += ahead.lerp(way.normalize(), 0.5).normalize_or_zero() * step;
                self.does(RUNS, 1.0);
            }
            self.stand(world);
        } else if self.left <= 0.0 {
            let calm = !trains.iter().any(|t| t.distance(self.home) < AFRAID * 1.3);
            if self.at.distance(self.home) > 60.0 && calm && rand::gen_range(0.0, 1.0) < 0.5 {
                self.goal = Some(self.home);
            } else if self.act.0 == STANDS && rand::gen_range(0.0, 1.0) < 0.6 {
                self.does(LOOKS, self.actor.body.lasts(LOOKS));
            } else {
                self.does(STANDS, rand::gen_range(3.0, 9.0));
            }
        }
    }
}

/// Where to run from something at `from`: straight away from it, or as near to that as one can.
fn away(at: Vec2, from: Vec2, far: f32, free: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    let straight = (at - from).try_normalize().unwrap_or(Vec2::X).to_angle();
    [0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5]
        .into_iter()
        .map(|a| Vec2::from_angle(straight + a))
        .find_map(|way| (1..=6).all(|k| free(at + way * far * k as f32 / 6.0)).then(|| at + way * far))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn land<'a>(towns: &'a [(Vec2, u32)], works: &'a [Vec2], woods: &'a dyn Fn(Vec2) -> f32) -> Land<'a> {
        Land { half: 20000.0, towns, works, level: &|p| (p.x > -15000.0).then_some(1.0), grass: &|_| true, woods }
    }

    const MANY: Fauna = Fauna { wolves: 1.0, bears: 1.0, sheep: 0.5 };

    #[test]
    fn herds_are_on_meadows_and_the_wild_by_the_woods() {
        let (towns, works) = ([(Vec2::ZERO, 2), (vec2(6000.0, 3000.0), 1)], [vec2(1500.0, 1500.0)]);
        let woods = |p: Vec2| if p.x > 7000.0 { 1.0 } else { 0.0 };
        let all = places(&land(&towns, &works, &woods), MANY);
        let near = |p: Vec2| towns.iter().map(|t| t.0.distance(p)).fold(f32::MAX, f32::min);
        for s in [Sort::Cow, Sort::Sheep, Sort::Wolf, Sort::Bear] {
            assert!(all.iter().any(|p| p.sort == s), "{s:?}");
        }
        for p in &all {
            assert!(p.at.x > -15000.0 && works[0].distance(p.at) > WORKS - 200.0);
            if p.sort.wild() {
                assert!((6400.0..7300.0).contains(&p.at.x) && near(p.at) > WILD - 200.0, "{p:?}");
            } else {
                assert!(near(p.at) > TOWN[0] - 200.0 && p.at.x < 7300.0, "{p:?}");
            }
            assert!(p.look < p.sort.looks().1.len());
        }
        assert_eq!(all, places(&land(&towns, &works, &woods), MANY), "the same every time");
    }

    #[test]
    fn with_the_wild_gone_the_herds_stay_where_they_are() {
        let towns = [(Vec2::ZERO, 2)];
        let woods = |p: Vec2| if p.x > 0.0 { 1.0 } else { 0.0 };
        let herds = |f: Fauna| {
            let all = places(&land(&towns, &[], &woods), f);
            assert_eq!(all.iter().any(|p| p.sort.wild()), f.wolves + f.bears > 0.0);
            all.into_iter().filter(|p| !p.sort.wild()).collect::<Vec<_>>()
        };
        assert_eq!(herds(MANY), herds(Fauna { wolves: 0.0, bears: 0.0, ..MANY }));
    }

    #[test]
    fn they_run_from_a_train_but_not_into_water() {
        let (at, train) = (vec2(100.0, 0.0), Vec2::ZERO);
        let to = away(at, train, 600.0, |_| true).unwrap();
        assert!(to.distance(vec2(700.0, 0.0)) < 1.0);
        let to = away(at, train, 600.0, |p| p.x < 400.0).unwrap();
        assert!(to.x < 400.0 && to.distance(train) > 500.0, "{to}");
        assert_eq!(away(at, train, 600.0, |_| false), None);
    }

    #[test]
    fn a_region_is_known_by_its_towns() {
        let of = |names: &[&str], europe| Region::by(names.iter().copied(), europe);
        assert_eq!(of(&["Metropolis", "TAG_UK_NAME_LONDON", "TAG_UK_NAME_POOLE"], true), Region::Britain);
        assert_eq!(of(&["TAG_US_NORTHEAST_NAME_BALTIMORE"], false), Region::Northeast);
        assert_eq!((of(&["TAG_MP01_NAME_ALEXIA"], false), of(&[], true)), (Region::America, Region::Europe));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn each_of_the_three_stands_by_itself() {
        let assets = Assets::open(&crate::world::install_dir()).unwrap();
        for sort in [Sort::Cow, Sort::Sheep, Sort::Wolf, Sort::Bear] {
            let (_, carriers, events, ..) = sort.looks();
            for look in 0..carriers.len() {
                let (b, foot, _) = single(&assets, sort, look).unwrap();
                assert!((0..events.len()).all(|a| b.lasts(a) > 0.3), "{sort:?}");
                let size = Vec3::from(b.model.max) - Vec3::from(b.model.min);
                eprintln!("{sort:?} {look}: {size} at {foot}, {} triangles", b.model.triangle_count());
                assert!(size.max_element() < 120.0, "{sort:?} {look}: one alone: {size}");
            }
        }
    }

    /// Nothing changes as near as the camera comes on Far, and a herd does not go all at once.
    #[test]
    fn they_shrink_away_one_by_one() {
        assert!([0.0, 0.5, 1.0].iter().all(|&own| left(20_000.0, own) == 1.0 && left(SEEN, own) == 0.0));
        let shown = |far: f32| (0..10).filter(|&k| left(far, k as f32 / 10.0) > 0.0).count();
        assert!(shown(34_000.0) > 3 && shown(34_000.0) < 10, "{}", shown(34_000.0));
    }
}
