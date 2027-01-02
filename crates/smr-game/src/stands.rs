//! Station buildings as they stand and move: one is put up, and
//! taken down on the way to a bigger one, by its szCreateKFM; the footbridge and the far
//! platforms come with the second and third track; mail bags pile up; an annex loads its cars.
use crate::actors::{Act, Actor, Body};
use crate::assets::Assets;
use crate::cues::{BEFORE, Played};
use crate::depots::Depots;
use crate::frustum::Frustum;
use crate::fx::Effects;
use crate::game::{Game, Handled};
use crate::meshes::Drawn;
use crate::network::Serves;
use crate::people::{Crowd, Looks};
use crate::render_model::ModelCache;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::rc::Rc;

/// EventCodes of RRT_Depots.xml in the original's order, then
/// the Load1..3 of a second good (AlternateLoadAnims).
const EVENTS: [i32; 49] = [
    101, 3500, 3600, 100, 110, 1000, 1010, 1100, 1110, 1120, 1200, 1210, 1220, 1300, 1310, 1320, 1400, 1410, 3610, 3610, 3620, 3700, 3800,
    101, 102, 103, 104, 105, 3530, 3540, 3550, 3650, 3750, 3570, 3670, 3770, 3500, 3510, 3610, 3620, 3600, 3610, 3710, 3720, 3700, 3710,
    4001, 4002, 4003,
];
const CREATE: usize = 1;
const DECAY: usize = 2;
const MAIL_IDLE: usize = 3;
const MAIL_LOAD: usize = 4;
const BRIDGE_OFF: usize = 18;
/// Event of the act that hides a station's footbridge.
pub(crate) const BRIDGE_HIDDEN: i32 = EVENTS[BRIDGE_OFF];
const BRIDGE_ON: usize = 20;
const BRIDGE_CREATE: usize = 21;
const BRIDGE_DECAY: usize = 22;
/// People on the footbridge: down its stairs three ways, leaning on the railing two ways.
const PEOPLE: std::ops::Range<usize> = 23..28;
const PREP: usize = 28;
const IDLE: usize = 29;
const LOAD: usize = 30;
const FIN: usize = 33;
const OTHER_LOAD: usize = 46;
/// Of an annex's second and third track: hidden, shown, being made, and not there while the
/// model that makes the others is on.
const FAR: [[usize; 4]; 2] = [[38, 39, 40, 41], [42, 43, 44, 45]];
const ANNEX_CREATE: usize = 36;
const ANNEX_CREATED: usize = 37;

/// Seconds of a world tick.
const TICK: f32 = 0.25;

/// What stays playing of the mail at `level` 0..4, and what leads up and down from it.
fn heap(level: usize) -> usize {
    [5, 7, 10, 13, 16][level]
}

fn heap_step(from: usize, to: usize) -> usize {
    if to > from { [6, 9, 12, 15][from] } else { [8, 11, 14, 17][from - 1] }
}

/// The models of a kind of station: the building, and what makes it.
struct Kind {
    main: Rc<Body>,
    make: Option<Rc<Body>>,
    /// Goods it loads in another way.
    others: Vec<String>,
    /// The box of the building without its footbridge and far platforms.
    solid: crate::frustum::Solid,
    span: Option<Span>,
    /// The building with its footbridge over one track more, two, and so on.
    wide: [std::cell::OnceCell<Option<Rc<Body>>>; WIDEST],
    kfm: String,
    /// Where its lamps are, and the feet of those that it gets from us, as it has none.
    lamps: Vec<Vec3>,
    posts: Vec<Vec3>,
}

/// The lamps on posts among the parts of a building: thin, as high as a man twice over, and round.
fn lamps(model: &crate::model::Model) -> Vec<Vec3> {
    let world = model.worlds(&model.rest_locals());
    let mut all = Vec::new();
    for p in &model.parts {
        let points: Vec<Vec3> = p.rest.iter().map(|&v| world[p.node].apply(v).into()).collect();
        // what hangs together, by the places of its corners
        let mut up: Vec<usize> = (0..points.len()).collect();
        fn root(up: &mut [usize], mut k: usize) -> usize {
            while up[k] != k {
                up[k] = up[up[k]];
                k = up[k];
            }
            k
        }
        let mut first = HashMap::new();
        let join = |up: &mut Vec<usize>, a: usize, b: usize| {
            let (a, b) = (root(up, a), root(up, b));
            up[a] = b;
        };
        for (k, v) in points.iter().enumerate() {
            let other = *first.entry((*v * 10.0).round().as_ivec3()).or_insert(k);
            join(&mut up, k, other);
        }
        for t in &p.triangles {
            join(&mut up, t[0] as usize, t[1] as usize);
            join(&mut up, t[0] as usize, t[2] as usize);
        }
        let mut pieces: std::collections::BTreeMap<usize, (Vec3, Vec3, usize)> = Default::default();
        for (k, v) in points.iter().enumerate() {
            let b = pieces.entry(root(&mut up, k)).or_insert((Vec3::INFINITY, Vec3::NEG_INFINITY, 0));
            *b = (b.0.min(*v), b.1.max(*v), b.2 + 1);
        }
        for (lo, hi, corners) in pieces.into_values() {
            let size = hi - lo;
            if size.x.max(size.y) < 15.0 && (50.0..65.0).contains(&size.z) && lo.z < 30.0 && (150..230).contains(&corners) {
                all.push(((lo + hi) * 0.5).truncate().extend(hi.z - 8.0));
            }
        }
    }
    all
}

/// Places for lanterns on the platforms of Europe's stations, between those who wait there and the doors.
fn posts(assets: &Assets, nif: &str) -> Vec<Vec3> {
    const HIGH: f32 = 25.0;
    let places: &[[f32; 2]] = match nif.to_ascii_lowercase().as_str() {
        "depoteuro.nif" => &[[72.0, 118.0], [72.0, -74.0]],
        "stationeuro.nif" => &[[72.0, 112.0], [72.0, -46.0]],
        "terminaleuro.nif" => &[[72.0, 20.0], [72.0, -66.0]],
        _ => &[],
    };
    places.iter().filter(|_| assets.is_stock(nif)).map(|p| vec3(p[0], p[1], HIGH)).collect()
}

/// By how many tracks a footbridge is made longer at most.
const WIDEST: usize = 6;
/// How far a building is moved off tracks that run through it at most, in steps of a quarter track.
const ASIDE: usize = 16;
/// How many houses of a town make room for it then at most.
const GIVES_WAY: usize = 3;

/// What stands in the towns, for the stations to keep off: the houses by city, and what never gives way.
pub struct Town<'a> {
    pub houses: &'a [Vec<crate::paving::Plot>],
    /// Those that gave way to a station and are not to be seen.
    pub gone: &'a [crate::paving::Plot],
    pub fixed: Vec<crate::paving::Plot>,
}

/// A station's footbridge, in the space of its model: where its deck begins to be made longer and
/// where the platform at its far end begins, the corners of the stairs and the platform there, and those of
/// the stairs beside the building.
#[derive(Clone, Copy, Debug)]
struct Span {
    from: f32,
    to: f32,
    ground: [[Vec2; 2]; 2],
    near: [Vec2; 2],
}

impl Span {
    /// Of a model whose parts under the nodes `bridge` are its footbridge.
    fn of(model: &crate::model::Model, bridge: &[crate::anim::Of]) -> Option<Self> {
        let world = model.worlds(&model.rest_locals());
        let parts = model.parts.iter().filter(|p| model.hangs(p, bridge));
        let points: Vec<Vec3> = parts.flat_map(|p| p.rest.iter().map(|&v| Vec3::from(world[p.node].apply(v)))).collect();
        // (the first track runs through the model's middle, its platforms are lower than a car)
        let far: Vec<Vec2> = points.iter().filter(|p| p.x < -100.0 && p.z < 60.0).map(|p| p.truncate()).collect();
        // (the stairs are beside the platform: before -107 along the track)
        let around = |stairs: bool| {
            let some = far.iter().filter(|p| (p.y < -106.0) == stairs);
            some.fold([Vec2::MAX, Vec2::MIN], |[l, h], p| [l.min(*p), h.max(*p)])
        };
        let ground = [around(true), around(false)];
        let near = points.iter().filter(|p| p.x > 20.0 && p.z < 60.0).map(|p| p.truncate());
        let near = near.fold([Vec2::MAX, Vec2::MIN], |[l, h], p| [l.min(p), h.max(p)]);
        let to = ground[0][1].x.max(ground[1][1].x);
        ground.iter().chain([&near]).all(|[l, h]| l.x < h.x).then_some(Self { from: -20.0, to, ground, near })
    }

    /// Where something at `x` is once the bridge is longer by `more`.
    fn moved(&self, x: f32, more: f32) -> f32 {
        x - more * ((self.from - x) / (self.from - self.to)).clamp(0.0, 1.0)
    }

    /// The ground its far end takes then, for a station at `root`.
    fn plots(&self, root: Mat4, more: f32) -> [crate::paving::Plot; 2] {
        self.ground.map(|c| corners(root, c, -more))
    }
}

/// What lies between two corners in the space of a model at `root`, `by` further along its x.
fn corners(root: Mat4, [lo, hi]: [Vec2; 2], by: f32) -> crate::paving::Plot {
    [(lo.x, lo.y), (hi.x, lo.y), (hi.x, hi.y), (lo.x, hi.y)].map(|(x, y)| root.transform_point3(vec3(x + by, y, 0.0)).truncate())
}

/// Whether two plots have nothing in common: then one side of them has all of the other beyond it.
pub fn apart(a: &crate::paving::Plot, b: &crate::paving::Plot) -> bool {
    let beyond = |a: &crate::paving::Plot, b: &crate::paving::Plot| {
        let sides = (0..4).map(|k| (a[k], a[(k + 1) % 4] - a[k]));
        sides.filter(|s| s.1.length_squared() > 1e-6).any(|(from, d)| b.iter().all(|&p| d.perp_dot(p - from) < 0.0))
    };
    beyond(a, b) || beyond(b, a)
}

/// Points of all tracks nearer than `reach` to `at`, about as high, and which way the track runs there.
fn rails(game: &Game, at: Vec3, reach: f32) -> Vec<(Vec2, Vec2)> {
    let mut rails = Vec::new();
    for c in game.net.pieces.iter().map(|p| &p.curve) {
        // no point of it is further from the middle between its ends than half of its length
        let middle = (Vec3::from(c.point(0.0)) + Vec3::from(c.point(1.0))) * 0.5;
        if middle.distance(at) < c.length * 0.5 + reach + 250.0 {
            let n = (c.length / 25.0).ceil().max(1.0) as usize;
            let on = (0..=n)
                .map(|k| c.length * k as f32 / n as f32)
                .map(|s| (Vec3::from(c.point_at(s)), Vec2::from_angle(c.heading(c.t_at(s)))));
            rails.extend(on.filter(|(p, _)| (p.z - at.z).abs() < 150.0).map(|(p, way)| (p.truncate(), way)));
        }
    }
    rails
}

/// Half of what a track is wide, without the slope of its bed.
const TRACK: f32 = 32.0;

/// The distance from `p` to a plot, 0 within it.
fn off(plot: &crate::paving::Plot, p: Vec2) -> f32 {
    let side = |k: usize| (plot[k], plot[(k + 1) % 4] - plot[k]);
    if (0..4).all(|k| side(k).1.perp_dot(p - side(k).0) >= 0.0) {
        return 0.0;
    }
    let to = |k: usize| {
        let (a, d) = side(k);
        p.distance(a + d * ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0))
    };
    (0..4).map(to).fold(f32::MAX, f32::min)
}

impl Kind {
    /// The building with its footbridge over `n` tracks more.
    fn body(&self, assets: &Assets, n: usize) -> Rc<Body> {
        let make = || {
            let mut b = Body::load(assets, &self.kfm, &EVENTS)?;
            let (span, more) = (self.span?, n as f32 * crate::parallel::SPACING);
            let bridge = b.acts[BRIDGE_OFF].as_ref()?.hidden.clone();
            b.model.bend(&bridge, |p| [span.moved(p[0], more), p[1], p[2]]);
            b.nif = format!("{}+{n}", b.nif);
            Some(Rc::new(b))
        };
        let wide = n.checked_sub(1).and_then(|k| self.wide.get(k)?.get_or_init(make).clone());
        wide.unwrap_or_else(|| self.main.clone())
    }
}

/// One station: the animation of each layer of its building, and of the model that makes it.
struct Stand {
    /// Its number among the game's stations.
    station: usize,
    serves: Serves,
    kind: Rc<Kind>,
    def: String,
    annex: bool,
    /// Where the game has it, and where it is drawn.
    place: Mat4,
    root: Mat4,
    tracks: usize,
    /// While the building itself is not to be seen.
    hidden: bool,
    make: Vec<Act>,
    mail: Act,
    /// Bags out.
    bags: usize,
    heap: Act,
    bridge: Act,
    /// By how many tracks its footbridge is longer; None: there is no room for it.
    longer: Option<usize>,
    /// How far it stands beside its place, off the tracks that run through that.
    aside: f32,
    load: Act,
    far: [Act; 2],
    /// People on the bridge: model, what they do.
    people: Vec<(usize, Act)>,
    /// Those on the platform.
    crowd: Crowd,
    actor: Option<Actor>,
    maker: Option<Actor>,
    over: Vec<Actor>,
    /// What the building and the model that makes it play now.
    plays: [Vec<Played>; 2],
}

impl Stand {
    fn new(serves: Serves, kind: Rc<Kind>, def: String, root: Mat4, tracks: usize, bags: usize) -> Self {
        let annex = matches!(serves, Serves::Industry(_));
        let far = [0, 1].map(|k| (FAR[k][usize::from(tracks > k + 1)], BEFORE));
        Self {
            station: 0,
            serves,
            kind,
            def,
            annex,
            place: root,
            root,
            tracks,
            hidden: false,
            make: Vec::new(),
            mail: (MAIL_IDLE, BEFORE),
            bags,
            heap: (heap(bags), BEFORE),
            bridge: (if tracks > 1 { BRIDGE_ON } else { BRIDGE_OFF }, BEFORE),
            longer: Some(0),
            aside: 0.0,
            load: (IDLE, BEFORE),
            far,
            people: Vec::new(),
            actor: None,
            maker: None,
            over: Vec::new(),
            crowd: Default::default(),
            plays: Default::default(),
        }
    }

    /// Begin putting it up.
    fn create(&mut self) {
        self.hidden = self.kind.make.is_some();
        self.people.clear();
        let n = self.tracks;
        self.make = if self.annex {
            vec![(ANNEX_CREATE, BEFORE), (FAR[0][if n > 1 { 2 } else { 3 }], BEFORE), (FAR[1][if n > 2 { 2 } else { 3 }], BEFORE)]
        } else {
            vec![(CREATE, BEFORE), (if n > 1 { BRIDGE_CREATE } else { BRIDGE_OFF }, BEFORE)]
        };
    }

    /// Become a bigger one: the old building goes first.
    fn upgrade(&mut self) {
        self.hidden = true;
        self.people.clear();
        self.make = vec![(DECAY, BEFORE), (if self.tracks > 1 { BRIDGE_DECAY } else { BRIDGE_OFF }, BEFORE)];
    }

    /// Track number `n` came: what it adds is made in front of the rest. A city's
    /// station gets nothing for more than two.
    fn add_track(&mut self, n: usize) {
        if self.make.is_empty() {
            self.make = match (self.annex, n) {
                (false, 2) => vec![(BRIDGE_CREATE, BEFORE)],
                (false, _) => Vec::new(),
                (true, 2) => vec![(FAR[0][2], BEFORE), (ANNEX_CREATED, BEFORE), (FAR[1][3], BEFORE)],
                _ => vec![(FAR[1][2], BEFORE), (ANNEX_CREATED, BEFORE), (FAR[0][3], BEFORE)],
            };
        }
    }

    /// The ground its building and the stairs beside it take, for a station at `root`.
    fn takes(&self, root: Mat4) -> Vec<crate::paving::Plot> {
        let stairs = self.kind.span.filter(|_| self.tracks > 1).map(|s| corners(root, s.near, 0.0));
        std::iter::once(self.kind.solid.plot(root)).chain(stairs).collect()
    }

    /// How far its building has to go to the side for it and the stairs beside it to keep off all tracks,
    /// at the cost of [`GIVES_WAY`] houses of the town at most; 0 where that does not help, where the tracks
    /// run another way than the station, or where a landmark, a works, another station or a slope is in the way.
    fn aside(&self, game: &Game, town: &Town, others: &[crate::paving::Plot]) -> f32 {
        if self.annex {
            return 0.0;
        }
        let at = self.place.w_axis.truncate();
        let step = crate::parallel::SPACING / 4.0;
        let reach = 400.0 + ASIDE as f32 * step;
        let rails = rails(game, at, reach);
        let near = |h: &&crate::paving::Plot| h[0].distance(at.truncate()) < reach + 400.0;
        let fixed: Vec<_> = town.fixed.iter().chain(others).filter(near).collect();
        let houses: Vec<_> = town.houses.iter().flatten().chain(town.gone).filter(near).collect();
        // how many houses give way; None: it cannot stand there
        let cost = |by: f32| {
            let takes = self.takes(self.place * Mat4::from_translation(vec3(by, 0.0, 0.0)));
            if takes.iter().any(|t| rails.iter().any(|&(p, _)| off(t, p) <= TRACK)) {
                return None;
            }
            let level = |p: &Vec2| (-140.0..45.0).contains(&(game.world.height_at([p.x, p.y]) - at.z)) && !game.world.is_wet_at([p.x, p.y]);
            let free = by == 0.0 || takes.iter().all(|t| t.iter().all(level) && fixed.iter().all(|h| apart(h, t)));
            let gone = if by == 0.0 { 0 } else { houses.iter().filter(|h| takes.iter().any(|t| !apart(h, t))).count() };
            (free && gone <= GIVES_WAY).then_some(gone)
        };
        // beyond a track that runs another way it would stand by itself
        let along = self.place.y_axis.truncate().truncate().normalize();
        let within = self.takes(self.place);
        if rails.iter().any(|&(p, way)| way.dot(along).abs() < 0.94 && within.iter().any(|t| off(t, p) <= TRACK)) {
            return 0.0;
        }
        // (it stays where it has gone while that will do)
        if cost(0.0).is_some() {
            return 0.0;
        }
        if self.aside > 0.0 && cost(self.aside).is_some() {
            return self.aside;
        }
        let all = (1..=ASIDE).filter_map(|n| Some((cost(n as f32 * step)?, n)));
        all.min().map_or(0.0, |(_, n)| n as f32 * step)
    }

    /// How much longer its footbridge has to be for its far end to keep off all tracks and houses; None
    /// where nothing helps.
    fn room(&self, game: &Game, houses: &[Vec<crate::paving::Plot>]) -> Option<usize> {
        let Some(span) = self.kind.span.filter(|_| !self.annex && self.tracks > 1) else { return Some(0) };
        let at = self.root.w_axis.truncate();
        let reach = span.ground.as_flattened().iter().map(|p| p.length()).fold(0.0, f32::max) * self.root.x_axis.length()
            + WIDEST as f32 * crate::parallel::SPACING;
        let rails = rails(game, at, reach);
        let near: Vec<_> = houses.iter().flatten().filter(|h| h[0].distance(at.truncate()) < reach + 400.0).collect();
        (0..=WIDEST).find(|&n| {
            span.plots(self.root, n as f32 * crate::parallel::SPACING)
                .iter()
                .all(|plot| rails.iter().all(|&(p, _)| off(plot, p) > TRACK) && (n == 0 || near.iter().all(|h| apart(h, plot))))
        })
    }

    /// Places for people on the platform, for `n` of them at most.
    fn spots(&self, n: usize) -> Vec<Mat4> {
        let model = &self.kind.main.model;
        let rest = model.rest_locals();
        let spot = |k: usize| Some(self.root * model.place(&rest, model.node(&format!("dummy_passenger_{k}"))?).matrix());
        (1..=n).map_while(spot).collect()
    }

    /// A car is being loaded or was emptied here.
    fn call(&mut self, game: &Game, car: &Handled, looks: &Looks) {
        let Some(good) = game.world.goods.get(car.good) else { return };
        let is = |name: &str| good.name == name;
        if !self.annex {
            if is("Mail") && car.loaded {
                self.mail = (MAIL_LOAD, BEFORE);
            } else if good.is_passenger() && car.loaded {
                self.crowd.board(game.people(car.station).1, car.at.into());
            } else if good.is_passenger() {
                let room = game.net.stations[car.station].def.max_passengers as usize;
                self.crowd.leave(looks, car.at.into(), &self.spots(room));
            }
        } else if car.track < 3 && car.loaded {
            let other = self.kind.others.iter().any(|g| is(g)) && self.kind.main.acts[OTHER_LOAD + car.track].is_some();
            self.load = (if other { OTHER_LOAD } else { LOAD } + car.track, BEFORE);
        }
    }

    /// Go on by `dt` seconds; `bags`: on a world tick, how many should be out. Tells whether the
    /// building's lasting look changed, and whether the old one is down.
    fn tick(&mut self, bags: Option<usize>, dt: f32) -> (bool, bool) {
        let over = |body: Option<&Rc<Body>>, a: Act| a.1 >= body.map_or(0.0, |b| b.lasts(a.0));
        let (main, make) = (self.kind.main.clone(), self.kind.make.clone());
        let (mut changed, mut down) = (false, false);
        let done: Vec<usize> = self.make.iter().filter(|a| over(make.as_ref(), **a)).map(|a| a.0).collect();
        for act in done {
            changed |= [CREATE, DECAY, BRIDGE_CREATE, ANNEX_CREATE, FAR[0][2], FAR[1][2]].contains(&act);
            match act {
                DECAY => down = true,
                CREATE => {
                    (self.hidden, self.mail, self.heap) = (false, (MAIL_IDLE, BEFORE), (heap(self.bags), BEFORE));
                    self.bridge = (if self.tracks > 1 { BRIDGE_ON } else { BRIDGE_OFF }, BEFORE);
                    self.make.clear();
                }
                // (put up with the building it ends with that)
                BRIDGE_CREATE if !self.hidden => {
                    self.bridge = (BRIDGE_ON, BEFORE);
                    self.make.clear();
                }
                ANNEX_CREATE => {
                    (self.hidden, self.load) = (false, (PREP, BEFORE));
                    self.far = [0, 1].map(|k| (FAR[k][usize::from(self.tracks > k + 1)], BEFORE));
                    self.make.retain(|a| a.0 != ANNEX_CREATE && a.0 != FAR[0][3] && a.0 != FAR[1][3]);
                }
                _ => {
                    let Some(k) = (0..2).find(|&k| FAR[k][2] == act) else { continue };
                    self.far[k] = (FAR[k][1], BEFORE);
                    self.make.retain(|a| a.0 != act && a.0 != ANNEX_CREATED && a.0 != FAR[1 - k][3]);
                }
            }
        }
        if self.mail.0 == MAIL_LOAD && over(Some(&main), self.mail) {
            self.mail = (MAIL_IDLE, BEFORE);
        }
        // (one bag comes or goes in a tick at most)
        if let Some(n) = bags.filter(|n| *n != self.bags) {
            let to = if n > self.bags { self.bags + 1 } else { self.bags - 1 };
            self.heap = (heap_step(self.bags, to), BEFORE);
            self.bags = to;
        } else if self.heap.0 != heap(self.bags) && over(Some(&main), self.heap) {
            self.heap = (heap(self.bags), BEFORE);
        }
        if self.load.0 != IDLE && over(Some(&main), self.load) {
            self.load = match self.load.0 {
                k @ (LOAD..FIN) => (k - LOAD + FIN, BEFORE),
                k @ OTHER_LOAD.. => (k - OTHER_LOAD + FIN, BEFORE),
                _ => (IDLE, BEFORE),
            };
        }
        let go = |a: &mut Act| Played::on(a.0, &mut a.1, dt);
        let made = self.make.iter_mut().map(go).collect();
        let load = go(&mut self.load);
        let own = if self.annex {
            let [a, b] = &mut self.far;
            vec![load, go(a), go(b)]
        } else {
            let mut none = (BRIDGE_OFF, self.bridge.1);
            let bridge = if self.longer.is_some() { &mut self.bridge } else { &mut none };
            [&mut self.mail, &mut self.heap, bridge].map(go).into()
        };
        self.people.iter_mut().for_each(|(_, a)| a.1 += dt);
        self.plays = [own, made];
        (changed, down)
    }
}

#[derive(Default)]
pub struct Stands {
    depots: Depots,
    kinds: HashMap<String, Option<Rc<Kind>>>,
    /// Those who walk over footbridges, and those who wait on platforms.
    walkers: Option<(Looks, Looks)>,
    /// Seconds since the last world tick.
    clock: f32,
    ticks: usize,
    /// Those the last frame has seen; a station whose model is missing is not among them.
    stands: Vec<Stand>,
    /// Whether there was a game before this frame: its stations are not new.
    known: bool,
    /// Whether the last frame had the houses of the towns.
    town: bool,
    /// Goes up whenever what stands there changes its shape for good.
    pub version: usize,
}

impl Stands {
    pub fn new(depots: Depots) -> Self {
        Self { depots, ..Default::default() }
    }

    /// Forget it all (another game was loaded).
    pub fn clear(&mut self) {
        self.stands.clear();
        self.known = false;
        self.version += 1;
    }

    fn kind(&mut self, assets: &Assets, name: &str) -> Option<Rc<Kind>> {
        if !self.kinds.contains_key(name) {
            // (a type the scenario names no model for is a small depot)
            let def = self.depots.called(name).filter(|d| !d.kfm.is_empty()).or_else(|| self.depots.called("Depot"));
            let kind = def.and_then(|d| {
                let make = Some(&d.create).filter(|k| !k.is_empty()).and_then(|k| Body::load(assets, k, &EVENTS)).map(Rc::new);
                let main = Rc::new(Body::load(assets, &d.kfm, &EVENTS)?);
                let hidden: Vec<_> =
                    [BRIDGE_OFF, FAR[1][0]].iter().filter_map(|&k| main.acts[k].as_ref()).flat_map(|a| a.hidden.iter().cloned()).collect();
                let points = main.model.plain_points(&hidden);
                let span = main.acts[BRIDGE_OFF].as_ref().and_then(|a| Span::of(&main.model, &a.hidden));
                Some(Rc::new(Kind {
                    make,
                    others: d.others.clone(),
                    solid: crate::frustum::Solid::new(points.into_iter().map(Vec3::from).collect()),
                    span: span.filter(|_| !d.annex),
                    wide: Default::default(),
                    kfm: d.kfm.clone(),
                    posts: if d.annex { Vec::new() } else { posts(assets, &main.nif) },
                    lamps: if d.annex { Vec::new() } else { lamps(&main.model) },
                    main,
                }))
            });
            self.kinds.insert(name.to_string(), kind);
        }
        self.kinds[name].clone()
    }

    /// Go on by `dt` seconds, seen in `view`. `places`: where each station's building stands;
    /// `houses`: those of each town, for footbridges to reach over all tracks (None: as the original's).
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        cache: &mut ModelCache,
        assets: &Assets,
        game: &mut Game,
        places: &[(usize, Mat4)],
        town: Option<Town>,
        fx: &mut Effects,
        view: Mat4,
        dt: f32,
    ) {
        // (all stations look anew at once, or some would stand aside for a while with the option off)
        let turned = std::mem::replace(&mut self.town, town.is_some()) != town.is_some();
        let looks = self.walkers.get_or_insert_with(|| {
            let over =
                ["passenger_opass_man_A.kfm", "passenger_opass_man_B.kfm", "passenger_opass_woman_A.kfm", "passenger_opass_woman_B.kfm"];
            (over.iter().filter_map(|k| Body::load(assets, k, &EVENTS)).map(Rc::new).collect(), crate::people::looks(assets))
        });
        let (walkers, looks) = looks.clone();
        let sees = Frustum::new(view);
        self.clock += dt;
        let tick = self.clock >= TICK;
        if tick {
            self.clock %= TICK;
            self.ticks += 1;
        }
        // whose is whose: pieces and stations are numbered anew when one goes
        let mut old = std::mem::take(&mut self.stands);
        let calls = std::mem::take(&mut game.handled);
        for &(si, place) in places {
            let st = &game.net.stations[si];
            let annex = matches!(st.serves, Serves::Industry(_));
            let def = if annex { st.name.clone() } else { st.def.name.clone() };
            let tracks = game.net.station_tracks(si).len();
            let near = |s: &Stand| s.place.w_axis.distance(place.w_axis);
            let same = (0..old.len())
                .filter(|&k| old[k].serves == st.serves && near(&old[k]) < 500.0)
                .min_by(|&a, &b| near(&old[a]).total_cmp(&near(&old[b])));
            let mut s = match same {
                Some(k) => old.swap_remove(k),
                None => {
                    let Some(kind) = self.kind(assets, &def) else { continue };
                    let mut s = Stand::new(st.serves, kind, def.clone(), place, tracks, game.mail_bags(si).unwrap_or(0));
                    if self.known {
                        s.create();
                    }
                    self.version += 1;
                    s
                }
            };
            calls.iter().filter(|c| c.station == si).for_each(|c| s.call(game, c, &looks));
            let bigger = (s.def != def).then(|| self.kind(assets, &def)).flatten();
            s.place = place;
            // (a few stations at a time, and a new one at once)
            let look = same.is_none() || turned || tick && (self.ticks + si).is_multiple_of(8);
            if look {
                s.aside = town.as_ref().map_or(0.0, |t| {
                    let others: Vec<_> = old.iter().chain(&self.stands).map(|s| s.kind.solid.plot(s.root)).collect();
                    s.aside(game, t, &others)
                });
            }
            let root = place * Mat4::from_translation(vec3(s.aside, 0.0, 0.0));
            if s.root != root {
                (s.root, s.actor, s.maker) = (root, None, None);
                (s.over, s.crowd) = Default::default();
                self.version += 1;
            }
            if tracks > s.tracks {
                s.tracks = tracks;
                s.add_track(tracks);
            } else if tracks < s.tracks {
                s = Stand {
                    actor: s.actor,
                    crowd: s.crowd,
                    place,
                    aside: s.aside,
                    // (as the bridge of that actor is)
                    longer: s.longer,
                    ..Stand::new(s.serves, s.kind, s.def, root, tracks, s.bags)
                };
                self.version += 1;
            }
            if bigger.is_some() && !s.make.iter().any(|a| a.0 == DECAY) {
                s.upgrade();
                self.version += 1;
            }
            let (changed, down) = s.tick(tick.then(|| game.mail_bags(si).unwrap_or(0)), dt);
            if down && let Some(kind) = bigger {
                (s.kind, s.def, s.actor, s.maker) = (kind, def, None, None);
                s.create();
            }
            if changed {
                self.version += 1;
            }
            if look {
                let longer = town.as_ref().map_or(Some(0), |t| s.room(game, t.houses));
                if longer != s.longer {
                    (s.longer, s.actor) = (longer, None);
                    s.people.clear();
                    self.version += 1;
                }
            }
            // people come and go over the bridge while there is one
            let bridge = !annex && !s.hidden && s.bridge.0 == BRIDGE_ON && s.longer.is_some();
            if bridge && s.people.is_empty() && !walkers.is_empty() {
                s.people = PEOPLE
                    .map(|act| (rand::gen_range(0, walkers.len()), act))
                    .map(|(w, act)| (w, (act, rand::gen_range(0.0, walkers[w].lasts(act)))))
                    .collect();
                s.over.clear();
            } else if !bridge {
                s.people.clear();
                s.over.clear();
            }
            let on = sees.sees_sphere(root.w_axis.truncate(), 0.0);
            if s.hidden {
                s.actor = None;
            } else {
                s.actor.get_or_insert_with(|| Actor::new(cache, assets, s.kind.body(assets, s.longer.unwrap_or(0)), root)).play(
                    fx,
                    &s.plays[0],
                    None,
                    &sees,
                    dt,
                );
            }
            match s.kind.make.as_ref().filter(|_| !s.make.is_empty()) {
                Some(make) => {
                    s.maker.get_or_insert_with(|| Actor::new(cache, assets, make.clone(), root)).play(fx, &s.plays[1], None, &sees, dt)
                }
                None => s.maker = None,
            }
            if on && s.over.len() != s.people.len() {
                s.over = s.people.iter().map(|p| Actor::new(cache, assets, walkers[p.0].clone(), root)).collect();
            }
            for (a, p) in s.over.iter_mut().zip(&s.people) {
                if let (Some(span), Some(n @ 1..)) = (s.kind.span, s.longer) {
                    let x = a.body.stands(p.1).x;
                    a.root = root * Mat4::from_translation(vec3(span.moved(x, n as f32 * crate::parallel::SPACING) - x, 0.0, 0.0));
                }
                a.pose(&[p.1], &sees);
            }
            if tick && !annex {
                let n = game.people(si).0;
                let spots = s.spots(n);
                s.crowd.tick(&looks, n, &spots);
            }
            s.crowd.live(cache, assets, dt, on.then_some(&sees));
            s.station = si;
            self.stands.push(s);
        }
        self.version += old.len();
        self.known = true;
    }

    /// The first building on the ray from `o` along `d`, by the box of its model, and how many
    /// times `d` away it is.
    pub fn under_ray(&self, o: Vec3, d: Vec3) -> Option<(usize, f32)> {
        let hits = self.stands.iter().filter_map(|s| Some((s.station, s.kind.solid.met(s.root, o, d)?)));
        hits.min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The ground of those that stand aside, where houses give way.
    pub fn cleared(&self) -> Vec<crate::paving::Plot> {
        self.stands.iter().filter(|s| s.aside > 0.0).flat_map(|s| s.takes(s.root)).collect()
    }

    /// The ground plans of the buildings, without their footbridges and far platforms.
    pub fn plots(&self) -> impl Iterator<Item = crate::paving::Plot> {
        self.stands.iter().map(|s| s.kind.solid.plot(s.root))
    }

    /// Where the lamps in the models of city stations are, and where lanterns stand that we add. A station still
    /// being built has none.
    pub fn lamps(&self) -> [Vec<Vec3>; 2] {
        let all = |of: fn(&Kind) -> &Vec<Vec3>| {
            let done = self.stands.iter().filter(|s| !s.annex && !s.hidden);
            done.flat_map(|s| of(&s.kind).iter().map(|&l| s.root.transform_point3(l))).collect()
        };
        [all(|k| &k.lamps), all(|k| &k.posts)]
    }

    /// All that water mirrors of stations: the models that make them and the people
    /// on their footbridges.
    pub fn mirrored(&self) -> impl Iterator<Item = Drawn<'_>> {
        self.stands.iter().flat_map(|s| s.maker.iter().chain(&s.over).filter_map(Actor::drawn))
    }

    /// `chosen`: the station whose building is lit up.
    pub fn drawn(&self, chosen: Option<usize>) -> impl Iterator<Item = Drawn<'_>> {
        let buildings = self.stands.iter().filter_map(move |s| s.actor.as_ref()?.shown(chosen == Some(s.station)));
        buildings.chain(self.stands.iter().flat_map(|s| s.maker.iter().chain(&s.over).filter_map(Actor::drawn).chain(s.crowd.drawn())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Put up `name` with `tracks` tracks as it stands.
    fn stand(assets: &Assets, all: &mut Stands, name: &str, annex: bool, tracks: usize) -> Stand {
        let kind = all.kind(assets, name).unwrap();
        Stand::new(if annex { Serves::Industry(0) } else { Serves::City(0) }, kind, name.into(), Mat4::IDENTITY, tracks, 0)
    }

    /// Go on for so many seconds; how often its lasting look changed.
    fn go(s: &mut Stand, secs: f32) -> usize {
        (0..(secs / 0.05).round() as usize).filter(|_| s.tick(None, 0.05).0).count()
    }

    /// The mouse finds the building it points at, the nearer of two, and not the rails beside one.
    #[test]
    fn plots_that_cross_are_not_apart() {
        let plot = |x: [f32; 2], y: [f32; 2]| [vec2(x[0], y[0]), vec2(x[1], y[0]), vec2(x[1], y[1]), vec2(x[0], y[1])];
        let wall = plot([-100.0, 100.0], [-5.0, 5.0]);
        // no corner of one is in the other
        assert!(!apart(&wall, &plot([-5.0, 5.0], [-100.0, 100.0])));
        assert!(!apart(&wall, &plot([-1.0, 1.0], [-1.0, 1.0])));
        assert!(apart(&wall, &plot([-5.0, 5.0], [6.0, 100.0])) && apart(&plot([101.0, 110.0], [-5.0, 5.0]), &wall));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn a_building_is_found_under_the_mouse() {
        let install = crate::world::install_dir();
        if !install.exists() {
            return;
        }
        let assets = Assets::open(&install).unwrap();
        let mut all = Stands::new(Depots::load(&install, None).unwrap());
        // a station between them whose model is missing
        for (x, name, station) in [(0.0, "Depot", 0), (1000.0, "Station", 2)] {
            let mut s = stand(&assets, &mut all, name, false, 1);
            (s.root, s.station) = (Mat4::from_translation(vec3(x, 0.0, 500.0)), station);
            all.stands.push(s);
        }
        let down = |x: f32| all.under_ray(vec3(x, 0.0, 1500.0), vec3(1e-6, 1e-6, -1.0)).map(|h| h.0);
        assert_eq!([0.0, 150.0, 600.0, 1000.0, 1150.0].map(down), [None, Some(0), None, None, Some(2)]);
        let along = |x: f32, by: f32| all.under_ray(vec3(x, 0.0, 530.0), vec3(by, 1e-4, 1e-4)).unwrap();
        assert_eq!((along(-500.0, 100.0).0, along(2000.0, -100.0).0), (0, 2));
        // to its far wall (the near one is 5.47 away)
        assert!((along(-500.0, 100.0).1 - 7.52).abs() < 0.05, "{:?}", along(-500.0, 100.0));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn stations_are_put_up_grow_and_load() {
        let install = crate::world::install_dir();
        if !install.exists() {
            return;
        }
        let assets = Assets::open(&install).unwrap();
        let mut all = Stands::new(Depots::load(&install, None).unwrap());
        assert_eq!(all.depots.all().count(), 15);
        for d in all.depots.clone().all() {
            let kind = all.kind(&assets, &d.name).unwrap();
            let make = kind.make.as_ref().unwrap_or_else(|| panic!("{}: nothing makes it", d.name));
            let has = |b: &Body, acts: &[usize]| acts.iter().all(|&a| b.lasts(a) > 0.0);
            if ["Depot", "Station", "Terminal"].contains(&d.name.as_str()) {
                assert!(has(&kind.main, &[MAIL_IDLE, MAIL_LOAD, BRIDGE_ON, heap(4), heap_step(3, 4), heap_step(1, 0)]), "{}", d.name);
                assert!(has(make, &[CREATE, DECAY, BRIDGE_CREATE, BRIDGE_DECAY]), "{}", d.name);
            } else {
                assert!(has(&kind.main, &[LOAD, LOAD + 1, LOAD + 2, FIN, FIN + 1, FIN + 2]), "{}", d.name);
                assert!(has(make, &[ANNEX_CREATE]), "{}", d.name);
                // (many add nothing for a further track)
                assert!((0..2).all(|k| has(&kind.main, &FAR[k][1..2]) == has(make, &FAR[k][2..3])), "{}", d.name);
                // eight world ticks
                assert!((kind.main.lasts(LOAD) - 2.0).abs() < 0.01, "{}: {}", d.name, kind.main.lasts(LOAD));
            }
        }

        let mut s = stand(&assets, &mut all, "Depot", false, 1);
        s.create();
        assert!(s.hidden && s.make.len() == 2);
        assert_eq!(go(&mut s, 30.0), 1);
        assert!(!s.hidden && s.make.is_empty() && s.bridge.0 == BRIDGE_OFF);
        // the second track brings the footbridge
        s.tracks = 2;
        s.add_track(2);
        assert_eq!(go(&mut s, 30.0), 1);
        assert!(s.make.is_empty() && s.bridge.0 == BRIDGE_ON);
        // bags come out one in a tick and go the same way
        for n in 1..=3 {
            s.tick(Some(3), 0.25);
            assert_eq!(s.bags, n);
        }
        go(&mut s, 10.0);
        assert_eq!(s.heap.0, heap(3));
        s.tick(Some(0), 0.25);
        assert_eq!((s.bags, s.heap.0), (2, heap_step(3, 2)));
        // a bigger one: this one is taken down first
        s.upgrade();
        assert!(s.hidden && (0..600).any(|_| s.tick(None, 0.05).1));

        let mut s = stand(&assets, &mut all, "Oil Well Annex", true, 1);
        s.create();
        go(&mut s, 30.0);
        assert!(!s.hidden && s.make.is_empty() && s.load.0 == IDLE && s.far[0].0 == FAR[0][0]);
        s.load = (LOAD, BEFORE);
        go(&mut s, 1.9);
        assert_eq!(s.load.0, LOAD);
        go(&mut s, 0.2);
        assert_eq!(s.load.0, FIN);
        go(&mut s, 10.0);
        assert_eq!(s.load.0, IDLE);
        s.tracks = 3;
        s.add_track(3);
        assert_eq!(go(&mut s, 30.0), 1);
        assert!(s.make.is_empty() && s.far[1].0 == FAR[1][1]);
    }

    /// A longer footbridge leaves the building where it is and takes its far platform along.
    #[test]
    fn a_footbridge_reaches_further() {
        let span = Span {
            from: -20.0,
            to: -250.0,
            ground: [[vec2(-440.0, -319.0), vec2(-250.0, -107.0)], [vec2(-365.0, -100.0), vec2(-250.0, 119.0)]],
            near: [vec2(82.0, -319.0), vec2(223.0, -132.0)],
        };
        assert_eq!([223.0, -20.0, -135.0, -250.0, -440.0].map(|x| span.moved(x, 100.0)), [223.0, -20.0, -185.0, -350.0, -540.0]);
        let [stairs, platform] = span.plots(Mat4::from_translation(vec3(1000.0, 0.0, 0.0)), 97.5);
        assert_eq!(off(&platform, vec2(600.0, 0.0)), 0.0);
        assert!((off(&platform, vec2(707.5, 0.0)) - 55.0).abs() < 1e-3 && off(&stairs, vec2(600.0, 0.0)) > 100.0);
    }

    #[test]
    fn plots_side_by_side_are_apart() {
        let plot = |x: f32| corners(Mat4::from_rotation_z(0.4), [vec2(0.0, 0.0), vec2(100.0, 200.0)], x);
        assert!(apart(&plot(0.0), &plot(101.0)) && !apart(&plot(0.0), &plot(60.0)));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn every_city_station_can_reach_further() {
        let install = crate::world::install_dir();
        if !install.exists() {
            return;
        }
        let assets = Assets::open(&install).unwrap();
        let mut all = Stands::new(Depots::load(&install, None).unwrap());
        for name in ["Depot", "Station", "Terminal"] {
            let kind = all.kind(&assets, name).unwrap();
            let span = kind.span.unwrap();
            assert!((-360.0..-245.0).contains(&span.to), "{name}: {span:?}");
            let (plain, wide) = (kind.body(&assets, 0), kind.body(&assets, 2));
            assert!((plain.model.min[0] - wide.model.min[0] - 195.0).abs() < 0.1 && plain.model.max == wide.model.max, "{name}");
            assert!(plain.nif != wide.nif && Rc::ptr_eq(&wide, &kind.body(&assets, 2)));
        }
        assert!(all.kind(&assets, "Oil Well Annex").unwrap().span.is_none());
    }

    /// America's stations have lamps in their models, Europe's get theirs from us.
    #[test]
    #[ignore = "needs the original game"]
    fn every_station_has_lamps() {
        let assets = Assets::open(&crate::world::install_dir()).unwrap();
        let of = |nif: &str| (lamps(&crate::model::Model::load(&assets, nif).unwrap()).len(), posts(&assets, nif).len());
        assert_eq!(["DepotUS.nif", "StationUS.nif", "TerminalUS.nif"].map(of), [(1, 0), (4, 0), (2, 0)]);
        assert_eq!(["DepotEuro.nif", "StationEuro.nif", "TerminalEuro.nif"].map(of), [(0, 2), (0, 2), (0, 2)]);
    }
}
