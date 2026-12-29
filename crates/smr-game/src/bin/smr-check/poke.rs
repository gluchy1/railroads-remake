//! A player who provokes the rivals, and what they do about it. One saved game goes on several times:
//! with rivals of each kind, and each time with the player's move and without it. For every move it is
//! fixed here, before any game is played, what counts as an answer; how often that comes without the
//! move too tells what such an answer is worth.

use crate::cup::{Fights, YEAR, profit};
use smr_game::events::Effect;
use smr_game::game::Game;
use smr_game::network::{Serves, Target};
use smr_game::stocks::SHARES;
use smr_game::world::World;
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_4, FRAC_PI_6};
use std::path::Path;

/// How long a game goes on from its save, and the time to answer in.
const ON: u64 = 6 * YEAR;
const IN_TIME: u64 = 2 * YEAR;
/// When the loss is told, years after the move.
const LATER: [u64; 3] = [1, 3, 6];
const RICH: i64 = 20_000_000;
/// The player answers a bid after so many ticks, and thinks of a new move after so many.
const BIDS: u64 = 6;
const HALF: u64 = 96;

/// What the move is about, found in the saved game: the rival it is aimed at, places, and more.
#[derive(Clone, Debug, Default)]
struct Mark {
    rival: usize,
    places: Vec<usize>,
    /// Its place in the list of the rival's, and its number, which every game gives anew.
    slot: usize,
    train: usize,
    good: usize,
    engine: usize,
    event: usize,
}

/// What a rival did.
#[derive(Clone, Debug, PartialEq)]
enum Deed {
    Bid,
    /// A share of that railroad.
    Share(usize),
    /// A train by its number: the places it called at before and those it calls at now, another
    /// engine, sold, or a new one with its engine.
    Round(usize, Vec<usize>, Vec<usize>),
    Engine(usize, Vec<usize>, String),
    Sold(usize, Vec<usize>),
    Train(Vec<usize>, String),
    Station(usize),
    Solvent,
}

/// Money the player got from nowhere for his moves.
type Gift = i64;

struct Move {
    name: &'static str,
    find: fn(&Game, Mark) -> Option<Mark>,
    /// At once, and in every tick from then on.
    begin: fn(&mut Game, &Mark, &mut Gift) -> bool,
    each: fn(&mut Game, &Mark, u64, &mut Gift),
    /// Whether what rival `q` did is an answer.
    answer: fn(&Game, &Mark, usize, &Deed) -> bool,
}

fn place(g: &Game, s: usize) -> usize {
    match g.net.stations[s].serves {
        Serves::City(c) => c,
        Serves::Industry(i) => g.world.cities.len() + i,
    }
}

fn places(g: &Game, stops: &[usize]) -> Vec<usize> {
    stops.iter().map(|&s| place(g, s)).collect()
}

fn same(_: &Game, m: Mark) -> Option<Mark> {
    Some(m)
}

fn at_once(_: &mut Game, _: &Mark, _: &mut Gift) -> bool {
    true
}

fn nothing(_: &mut Game, _: &Mark, _: u64, _: &mut Gift) {}

/// The player has at least so much.
fn purse(g: &mut Game, least: i64, gift: &mut Gift) {
    let more = (least - g.players[0].cash).max(0);
    g.players[0].cash += more;
    *gift += more;
}

/// The city works nobody owns that brings most in a year, or least.
fn works(g: &Game, best: bool) -> Option<usize> {
    let n = g.world.cities.len();
    let free = (0..g.world.industries.len()).filter(|&i| g.producers[n + i].in_city && g.producers[n + i].holder.is_none());
    let yearly = |&i: &usize| g.producers[n + i].yearly(g.calendar.month);
    if best { free.max_by_key(yearly) } else { free.min_by_key(yearly) }
}

/// The player bids against a rival up to `most`.
fn outbid(g: &mut Game, t: u64, most: i64, gift: &mut Gift) {
    if t.is_multiple_of(BIDS)
        && let Some(a) = &g.auction
        && (!a.led || a.leader != 0)
        && a.bid + 10_000 <= most
    {
        purse(g, RICH, gift);
        let _ = g.raise_bid(10_000);
    }
}

fn put_up(g: &mut Game, t: u64, best: bool, gift: &mut Gift) {
    if t.is_multiple_of(HALF)
        && g.auction.is_none()
        && let Some(i) = works(g, best)
    {
        purse(g, RICH, gift);
        let _ = g.start_auction(i);
    }
}

/// What the running auction is worth to a careful buyer: the price in the books and a year's income.
fn careful(g: &Game) -> i64 {
    let of = |i: usize| g.industry_value(i) + g.producers[g.world.cities.len() + i].yearly(g.calendar.month);
    g.auction.as_ref().filter(|a| a.patent.is_none()).map_or(0, |a| of(a.industry))
}

/// Every half year one share of the rival, up to `most`, for money of its own kind.
fn buy_up(g: &mut Game, m: &Mark, t: u64, most: u32, gift: &mut Gift) {
    if t.is_multiple_of(HALF) && !g.players[m.rival].out && g.companies[m.rival].held[0] < most && g.companies[m.rival].free > 0 {
        let price = g.companies[m.rival].buy_price(0);
        purse(g, price, gift);
        let _ = g.buy_share(m.rival);
    }
}

/// A station of the player at place `q`: the one he has, or a new one somewhere near.
fn depot(g: &mut Game, q: usize) -> Option<usize> {
    let mine = |g: &Game| (0..g.net.stations.len()).find(|&s| g.net.stations[s].owner == 0 && place(g, s) == q);
    if let Some(s) = mine(g) {
        return Some(s);
    }
    let (n, o) = (g.world.cities.len(), g.producers[q].pos);
    let serves = if q < n { Serves::City(q) } else { Serves::Industry(q - n) };
    (0..960).find_map(|k| {
        let (r, t, h) = (100.0 + 40.0 * (k / 48) as f32, (k % 12) as f32 * FRAC_PI_6, (k / 12 % 4) as f32 * FRAC_PI_4);
        let at = [o[0] + r * t.cos(), o[1] + r * t.sin()];
        g.net.check_station(&g.world, at, h, 0).ok().filter(|s| *s == serves)?;
        g.build_station(at, h).ok()
    })
}

/// The player joins two places and runs trains between them.
fn compete(g: &mut Game, [a, b]: [usize; 2], cars: &[usize], trains: usize, gift: &mut Gift) -> bool {
    purse(g, RICH, gift);
    let (Some(s), Some(t)) = (depot(g, a), depot(g, b)) else { return false };
    let ends = |g: &Game, s: usize| {
        let p = &g.net.pieces[g.net.stations[s].piece];
        [p.a, p.b]
    };
    let pairs = ends(g, s).into_iter().flat_map(|x| ends(g, t).map(|y| (x, y))).collect::<Vec<_>>();
    if !pairs.into_iter().any(|(x, y)| g.build_track(x, Target::Node(y)).is_ok()) {
        return false;
    }
    let Some(e) = g.usual_engine() else { return false };
    (0..trains).filter(|_| g.buy_train_route(e, &[s, t], cars).is_ok()).count() > 0
}

/// Another round, another engine or the end for a train that called at one of the places.
fn moved(m: &Mark, q: usize, d: &Deed) -> bool {
    let there = |at: &[usize]| m.places.iter().any(|p| at.contains(p));
    q == m.rival
        && match d {
            Deed::Round(_, from, to) => there(from) && from != to,
            Deed::Engine(_, at, _) | Deed::Sold(_, at) => there(at),
            _ => false,
        }
}

fn bids(_: &Game, _: &Mark, _: usize, d: &Deed) -> bool {
    *d == Deed::Bid
}

fn holds_on(_: &Game, m: &Mark, q: usize, d: &Deed) -> bool {
    q == m.rival && *d == Deed::Share(q)
}

const MOVES: [Move; 18] = [
    // Works in cities put up again and again; the player always gives 10 000 more. Answer: a bid.
    Move {
        name: "works",
        find: same,
        begin: at_once,
        each: |g, _, t, gift| {
            put_up(g, t, true, gift);
            outbid(g, t, i64::MAX, gift);
        },
        answer: bids,
    },
    // The same with a player who stops at the price in the books and a year's income.
    Move {
        name: "careful",
        find: same,
        begin: at_once,
        each: |g, _, t, gift| {
            put_up(g, t, true, gift);
            let most = careful(g);
            outbid(g, t, most, gift);
        },
        answer: bids,
    },
    // The poorest works of all, and the player goes on to twice what a careful buyer would give, then
    // leaves it to the rival. An answer here is a bid, the fewer the better.
    Move {
        name: "bait",
        find: same,
        begin: at_once,
        each: |g, _, t, gift| {
            put_up(g, t, false, gift);
            let most = 2 * careful(g);
            outbid(g, t, most, gift);
        },
        answer: bids,
    },
    // A patent every half year, the player gives 10 000 more. Answer: a bid.
    Move {
        name: "patents",
        find: |g, m| (!g.world.patents.is_empty()).then_some(m),
        begin: at_once,
        each: |g, _, t, gift| {
            if t.is_multiple_of(HALF) && g.auction.is_none() {
                g.offer_patent();
            }
            outbid(g, t, i64::MAX, gift);
        },
        answer: bids,
    },
    // A share of the rival every half year: all there are, or up to 10, 20 and 30 %. Answer: it buys
    // one of its own.
    Move { name: "shares", find: same, begin: at_once, each: |g, m, t, gift| buy_up(g, m, t, SHARES, gift), answer: holds_on },
    Move { name: "shares10", find: same, begin: at_once, each: |g, m, t, gift| buy_up(g, m, t, 1, gift), answer: holds_on },
    Move { name: "shares20", find: same, begin: at_once, each: |g, m, t, gift| buy_up(g, m, t, 2, gift), answer: holds_on },
    Move { name: "shares30", find: same, begin: at_once, each: |g, m, t, gift| buy_up(g, m, t, 3, gift), answer: holds_on },
    // The player sells his own railroad share by share. An answer here is somebody buying them.
    Move {
        name: "sale",
        find: |g, m| (g.companies[0].held[0] > 0).then_some(m),
        begin: at_once,
        each: |g, _, t, _| {
            if t.is_multiple_of(HALF) && g.companies[0].held[0] > 0 {
                let _ = g.sell_share(0);
            }
        },
        answer: |_, _, _, d| *d == Deed::Share(0),
    },
    // Five trains of the player between two cities one of the rival's trains runs between. Answer:
    // another round, another engine or the end for a train of its own that called there.
    Move {
        name: "line",
        find: |g, m| {
            let cities = |stops: &[usize]| {
                let mut at = places(g, stops);
                at.retain(|&q| q < g.world.cities.len());
                at.dedup();
                (at.len() > 1 && at[0] != at[1]).then(|| vec![at[0], at[1]])
            };
            let places = g.trains.iter().filter(|t| t.owner == m.rival).find_map(|t| cities(&t.stops))?;
            Some(Mark { places, ..m })
        },
        begin: |g, m, gift| compete(g, [m.places[0], m.places[1]], &[0, 0, 1], 5, gift),
        each: nothing,
        answer: |_, m, q, d| moved(m, q, d),
    },
    // Three trains of the player take away what works outside the cities make for the rival. Answer:
    // as with the line.
    Move {
        name: "freight",
        find: |g, m| {
            let n = g.world.cities.len();
            let theirs = g.trains.iter().filter(|t| t.owner == m.rival).flat_map(|t| places(g, &t.stops));
            let q = theirs.filter(|&q| q >= n && !g.producers[q].in_city).min()?;
            let good = g.producers[q].recipes.iter().find_map(|r| r.output)?;
            let far = |c: &usize| (0..2).map(|k| (g.producers[*c].pos[k] - g.producers[q].pos[k]).powi(2)).sum::<f32>();
            let takes = |c: &usize| (0..g.producers.len()).any(|x| town(g, x) == Some(*c) && g.producers[x].accepts(good));
            let to = (0..n).filter(takes).min_by(|a, b| far(a).total_cmp(&far(b)))?;
            Some(Mark { places: vec![q, to], good, ..m })
        },
        begin: |g, m, gift| compete(g, [m.places[0], m.places[1]], &[m.good; 4], 3, gift),
        each: nothing,
        answer: |_, m, q, d| moved(&Mark { places: vec![m.places[0]], ..m.clone() }, q, d),
    },
    // Track across every open end of the rival's. Answer: a new station all the same.
    Move {
        name: "fence",
        find: same,
        begin: |g, m, gift| {
            purse(g, RICH, gift);
            let open = |n: &smr_game::network::Node| n.pieces.len() == 1 && g.net.pieces[n.pieces[0]].owner == m.rival;
            let ends: Vec<([f32; 2], f32)> = g.net.nodes.iter().filter(|n| open(n)).map(|n| ([n.pos[0], n.pos[1]], n.out)).collect();
            let at =
                |(o, h): ([f32; 2], f32), on: f32, side: f32| [o[0] + on * h.cos() - side * h.sin(), o[1] + on * h.sin() + side * h.cos()];
            ends.into_iter().filter(|&e| g.build_track_free(at(e, 250.0, 500.0), Target::Point(at(e, 250.0, -500.0))).is_ok()).count() > 0
        },
        each: nothing,
        answer: |_, m, q, d| q == m.rival && matches!(d, Deed::Station(_)),
    },
    // The news that lifts the price of some good most, for one that works outside the cities make. Answer: a new
    // train or another round, of any rival, that calls where the good is made and did not before.
    Move {
        name: "news",
        find: |g, m| {
            let n = g.world.cities.len();
            let makes = |p: &smr_game::producers::Producer, good: usize| p.recipes.iter().any(|r| r.output == Some(good));
            let made = |good: usize| g.producers[n..].iter().any(|p| !p.in_city && makes(p, good));
            let lifts = |k: usize| {
                let up = g.world.events[k].effects.iter().filter_map(|fx| match *fx {
                    Effect::Good { good, min, max, .. } if made(good) && g.markets[good].c > 0.0 => Some((min + max, good)),
                    _ => None,
                });
                up.max_by(|a, b| a.0.total_cmp(&b.0)).map(|(x, good)| (x, k, good))
            };
            let (x, event, good) = (0..g.world.events.len()).filter_map(lifts).max_by(|a, b| a.0.total_cmp(&b.0))?;
            (x > 2.4).then_some(Mark { event, good, ..m })
        },
        begin: |g, m, _| {
            g.fire_event_of(m.event);
            true
        },
        each: nothing,
        answer: |g, m, _, d| {
            let makes = |at: &[usize]| at.iter().any(|&q| made_at(g, q, m.good));
            match d {
                Deed::Round(_, from, to) => makes(to) && !makes(from),
                Deed::Train(at, _) => makes(at),
                _ => false,
            }
        },
    },
    // Works outside the cities that a train of the rival calls at make nothing any more. Answer: as
    // with the line.
    Move {
        name: "dry",
        find: |g, m| {
            let n = g.world.cities.len();
            let theirs = g.trains.iter().filter(|t| t.owner == m.rival).flat_map(|t| places(g, &t.stops));
            let q = theirs.filter(|&q| q >= n && !g.producers[q].in_city).min()?;
            Some(Mark { places: vec![q], ..m })
        },
        begin: at_once,
        each: |g, m, _, _| g.producers[m.places[0]].recipes.iter_mut().for_each(|r| r.stock_out = 0.0),
        answer: |_, m, q, d| moved(m, q, d),
    },
    // A mayor asks for something else than the one before. Answer: a station of any rival where the
    // goods are asked for.
    Move {
        name: "mayor",
        find: same,
        begin: |g, _, _| {
            g.events.mayor = None;
            g.offer_mayor()
        },
        each: nothing,
        answer: |g, _, _, d| match (d, &g.events.mayor) {
            (Deed::Station(q), Some(m)) => *q == m.target || town(g, m.target) == Some(*q),
            _ => false,
        },
    },
    // The next engine of this map goes on sale now. Answer: the rival has one of them.
    Move {
        name: "engine",
        find: |g, m| {
            let now = g.calendar.year as i32;
            let next = (0..g.world.own_engines).filter(|&e| g.world.engines[e].year > now).min_by_key(|&e| g.world.engines[e].year)?;
            Some(Mark { engine: next, ..m })
        },
        begin: |g, m, _| {
            g.world.engines[m.engine].year = g.calendar.year as i32;
            true
        },
        each: nothing,
        answer: |g, m, q, d| {
            let new = &g.world.engines[m.engine].name;
            q == m.rival && matches!(d, Deed::Engine(_, _, e) | Deed::Train(_, e) if e == new)
        },
    },
    // A train of the rival can hardly move any more, with others of its own on the same track. Answer:
    // another round, another engine or the end for that train.
    Move {
        name: "jam",
        find: |g, m| {
            let theirs: Vec<_> = g.trains.iter().filter(|t| t.owner == m.rival).collect();
            let meets = |a: usize| (0..theirs.len()).any(|b| a != b && theirs[a].stops.iter().any(|s| theirs[b].stops.contains(s)));
            (0..theirs.len()).find(|&a| meets(a)).map(|a| Mark { slot: theirs[a].slot, ..m })
        },
        begin: |g, m, _| {
            let of = g.trains.iter_mut().find(|t| t.id == m.train);
            of.map(|t| (t.engine.max_speed, t.engine.speed0) = (1.0, 1.0)).is_some()
        },
        each: nothing,
        answer: |_, m, _, d| matches!(d, Deed::Round(i, ..) | Deed::Engine(i, ..) | Deed::Sold(i, _) if *i == m.train),
    },
    // The rival owes 500 000. Answer: it is out of debt again.
    Move {
        name: "broke",
        find: same,
        begin: |g, m, _| {
            g.players[m.rival].cash = -500_000;
            true
        },
        each: nothing,
        answer: |_, m, q, d| q == m.rival && *d == Deed::Solvent,
    },
];

/// The city a producer belongs to: itself, or the one its works stand in.
fn town(g: &Game, q: usize) -> Option<usize> {
    let n = g.world.cities.len();
    if q < n { Some(q) } else { g.world.industries[q - n].city }
}

/// Whether the good is made at a place a station can stand for.
fn made_at(g: &Game, q: usize, good: usize) -> bool {
    let makes = |x: usize| g.producers[x].recipes.iter().any(|r| r.output == Some(good));
    makes(q) || q < g.world.cities.len() && (0..g.producers.len()).any(|x| town(g, x) == Some(q) && makes(x))
}

pub fn names() -> Vec<&'static str> {
    MOVES.iter().map(|m| m.name).collect()
}

/// Watches what the rivals do.
#[derive(Default)]
struct Eyes {
    trains: BTreeMap<usize, (usize, Vec<usize>, String)>,
    stations: Vec<(usize, usize)>,
    held: Vec<Vec<u32>>,
    bid: Option<(usize, i64)>,
    poor: Vec<bool>,
}

impl Eyes {
    fn look(&mut self, g: &Game) -> Vec<(usize, Deed)> {
        let mut deeds = Vec::new();
        let now: BTreeMap<_, _> = g.trains.iter().map(|t| (t.id, (t.owner, places(g, &t.stops), t.engine.name.clone()))).collect();
        for (id, (p, at, e)) in &now {
            match self.trains.get(id) {
                None => deeds.push((*p, Deed::Train(at.clone(), e.clone()))),
                Some((_, was, old)) => {
                    if was != at {
                        deeds.push((*p, Deed::Round(*id, was.clone(), at.clone())));
                    }
                    if old != e {
                        deeds.push((*p, Deed::Engine(*id, at.clone(), e.clone())));
                    }
                }
            }
        }
        for (id, (p, at, _)) in self.trains.iter().filter(|t| !now.contains_key(t.0)) {
            deeds.push((*p, Deed::Sold(*id, at.clone())));
        }
        self.trains = now;
        let all: Vec<(usize, usize)> = (0..g.net.stations.len()).map(|s| (g.net.stations[s].owner, place(g, s))).collect();
        if all.len() > self.stations.len() {
            deeds.extend(all.iter().filter(|x| !self.stations.contains(x)).map(|&(p, q)| (p, Deed::Station(q))));
        }
        self.stations = all;
        for p in 1..g.players.len() {
            for (c, co) in g.companies.iter().enumerate() {
                if self.held.get(c).is_some_and(|h| co.held[p] > h[p]) {
                    deeds.push((p, Deed::Share(c)));
                }
            }
            let poor = g.players[p].cash < 0;
            if self.poor.get(p) == Some(&true) && !poor {
                deeds.push((p, Deed::Solvent));
            }
        }
        self.held = g.companies.iter().map(|c| c.held.to_vec()).collect();
        self.poor = g.players.iter().map(|p| p.cash < 0).collect();
        let bid = g.auction.as_ref().filter(|a| a.led).map(|a| (a.leader, a.bid));
        if let Some((p, _)) = bid.filter(|b| Some(*b) != self.bid) {
            deeds.push((p, Deed::Bid));
        }
        self.bid = bid;
        deeds.retain(|d| d.0 > 0);
        deeds
    }
}

/// How one of the games went.
#[derive(Clone, Debug)]
pub struct Row {
    pub what: &'static str,
    pub map: String,
    pub seed: u32,
    pub year: u64,
    pub brain: u32,
    pub poked: bool,
    /// Ticks until the first answer.
    pub answer: Option<u64>,
    /// The rival's profit since the move, 1, 3 and 6 years later, and what it is worth then.
    pub profit: [i64; 3],
    pub worth: [i64; 3],
    /// What the player is worth in the end, less what he got from nowhere.
    pub player: i64,
    /// Plans the rival gave up within a year.
    pub dropped: usize,
    pub fights: Fights,
}

pub fn head() -> &'static str {
    "move,map,seed,year,brain,poked,answer_after_ticks,profit1,profit3,profit6,worth1,worth3,worth6,player,plans_dropped,\
     auctions,player_won,stopped_at_worth,stopped_at_cash,too_late"
}

impl Row {
    pub fn line(&self) -> String {
        let three = |x: &[i64; 3]| x.map(|v| v.to_string()).join(",");
        let f = &self.fights;
        format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.what,
            self.map,
            self.seed,
            self.year,
            self.brain,
            u8::from(self.poked),
            self.answer.map_or(String::new(), |t| t.to_string()),
            three(&self.profit),
            three(&self.worth),
            self.player,
            self.dropped,
            f.sold.len(),
            f.sold.iter().filter(|s| s.1 == Some(0)).count(),
            f.ended("worth"),
            f.ended("cash"),
            f.ended("late"),
        )
    }
}

fn go_on(mut g: Game, mv: &Move, m: &Mark, poked: bool) -> Option<(Game, Row)> {
    let since = g.ticks;
    let mut gift = 0;
    let train = g.trains.iter().find(|t| t.owner == m.rival && t.slot == m.slot).map_or(0, |t| t.id);
    let m = &Mark { train, ..m.clone() };
    g.actor = 0;
    let mut eyes = Eyes::default();
    eyes.look(&g);
    if poked && !(mv.begin)(&mut g, m, &mut gift) {
        return None;
    }
    let mut row = Row {
        what: mv.name,
        map: String::new(),
        seed: 0,
        year: 0,
        brain: g.players[m.rival].brain,
        poked,
        answer: None,
        profit: [0; 3],
        worth: [0; 3],
        player: 0,
        dropped: 0,
        fights: Fights::default(),
    };
    let mut took = 0;
    let mut plans = g.players[m.rival].ai_state.gave_up.clone();
    while g.ticks < since + ON {
        g.step();
        let t = g.ticks - since;
        for (q, d) in eyes.look(&g) {
            if row.answer.is_none() && (mv.answer)(&g, m, q, &d) {
                row.answer = Some(t);
            }
        }
        row.fights.look(&g);
        let given = &g.players[m.rival].ai_state.gave_up;
        if t <= YEAR && plans != *given {
            row.dropped += given.iter().filter(|x| !plans.contains(x)).count();
            plans.clone_from(given);
        }
        if t.is_multiple_of(YEAR) {
            took += profit(&g, m.rival);
        }
        for (k, y) in LATER.into_iter().enumerate() {
            if t == y * YEAR && !g.players[m.rival].out {
                (row.profit[k], row.worth[k]) = (took, g.net_worth(m.rival));
            }
        }
        if poked && !g.players[0].out {
            g.actor = 0;
            (mv.each)(&mut g, m, t, &mut gift);
        }
    }
    row.player = g.net_worth(0) - gift;
    Some((g, row))
}

pub struct Ask<'a> {
    pub what: &'a [String],
    /// The years of the saves.
    pub years: &'a [u64],
    pub brains: &'a [u32],
    pub level: usize,
    pub rivals: usize,
}

/// The rival with most trains is the one to be provoked.
fn rival(g: &Game) -> Option<usize> {
    let trains = |p: usize| g.trains.iter().filter(|t| t.owner == p).count();
    let all = (1..g.players.len()).filter(|&p| !g.players[p].out && trains(p) > 0);
    all.max_by_key(|&p| (trains(p), std::cmp::Reverse(p)))
}

/// All games from one seed: played to each of the years, saved there, and gone on with from that.
pub fn play(land: &World, map: &str, seed: u32, ask: &Ask, file: &Path) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    let mut g = Game::new(land.clone());
    g.set_difficulty(ask.level);
    g.add_ai(ask.rivals);
    g.rng = seed;
    g.start_cities(None);
    for &year in ask.years {
        while g.ticks < year * YEAR {
            g.step();
        }
        let Some(p) = rival(&g) else { continue };
        g.save_game(file).map_err(|e| format!("save: {e:#}"))?;
        let load = |brain: u32| {
            let mut g = Game::load_game(land.clone(), file).map_err(|e| format!("load: {e:#}"))?;
            g.players.iter_mut().skip(1).for_each(|p| p.brain = brain);
            Ok::<_, String>(g)
        };
        for mv in MOVES.iter().filter(|m| ask.what.iter().any(|w| w == m.name || w == "all")) {
            let Some(m) = (mv.find)(&g, Mark { rival: p, ..Mark::default() }) else { continue };
            for &brain in ask.brains {
                // (a line that cannot be laid is no provocation)
                let Some((_, with)) = go_on(load(brain)?, mv, &m, true) else { continue };
                let Some((_, without)) = go_on(load(brain)?, mv, &m, false) else { continue };
                rows.extend([with, without].map(|r| Row { map: map.to_string(), seed, year, ..r }));
            }
        }
    }
    let _ = std::fs::remove_file(file);
    Ok(rows)
}

/// Whether the rivals know how long the news will last: the same game twice, the second time with
/// news that lasts much longer. Until the prices part nothing may differ. The tick in which something
/// did, if it did, for each save.
pub fn honest(land: &World, seed: u32, ask: &Ask, file: &Path) -> Result<Vec<Option<u64>>, String> {
    let news = MOVES.iter().find(|m| m.name == "news").ok_or("no news")?;
    let mut found = Vec::new();
    let mut g = Game::new(land.clone());
    g.set_difficulty(ask.level);
    g.add_ai(ask.rivals);
    g.rng = seed;
    g.start_cities(None);
    for &year in ask.years {
        while g.ticks < year * YEAR {
            g.step();
        }
        let Some(m) = (news.find)(&g, Mark::default()) else { continue };
        g.save_game(file).map_err(|e| format!("save: {e:#}"))?;
        let mut two = Vec::new();
        for more in [0, 500] {
            let mut g = Game::load_game(land.clone(), file).map_err(|e| format!("load: {e:#}"))?;
            g.fire_event_of(m.event);
            g.markets[m.good].event_count += more;
            two.push(g);
        }
        let [a, b] = &mut two[..] else { continue };
        let mut parted = None;
        while a.markets[m.good].event_count > 0 && parted.is_none() {
            a.step();
            b.step();
            let rounds = |g: &Game| g.trains.iter().map(|t| (t.owner, t.slot, t.stops.clone(), t.engine.name.clone())).collect::<Vec<_>>();
            if a.players != b.players || rounds(a) != rounds(b) || a.net.pieces.len() != b.net.pieces.len() {
                parted = Some(a.ticks);
            }
        }
        found.push(parted);
    }
    let _ = std::fs::remove_file(file);
    Ok(found)
}

/// What came of each move, for each kind of rivals.
pub fn told(rows: &[Row], brains: &[u32]) -> String {
    let mut text = String::new();
    for name in names() {
        for &brain in brains {
            let of = |poked: bool| rows.iter().filter(|r| r.what == name && r.brain == brain && r.poked == poked).collect::<Vec<_>>();
            let (with, without) = (of(true), of(false));
            if with.is_empty() {
                continue;
            }
            let n = with.len() as f64;
            let answered = |rows: &[&Row]| rows.iter().filter(|r| r.answer.is_some_and(|t| t <= IN_TIME)).count() as f64 * 100.0 / n;
            let mut after: Vec<u64> = with.iter().map(|r| r.answer.unwrap_or(ON)).collect();
            after.sort_unstable();
            let lost = |f: &dyn Fn(&Row) -> i64| {
                let sum = |rows: &[&Row]| rows.iter().map(|r| f(r)).sum::<i64>() as f64;
                100.0 * (sum(&with) / sum(&without).max(1.0) - 1.0)
            };
            let sum = |f: &dyn Fn(&Fights) -> usize| with.iter().map(|r| f(&r.fights)).sum::<usize>();
            let gain = with.iter().zip(&without).map(|(a, b)| a.player - b.player).sum::<i64>() as f64 / n;
            let plans = |rows: &[&Row]| rows.iter().map(|r| r.dropped).sum::<usize>() as f64 / n;
            text += &format!(
                "{name} (brain {brain}), {n} saves: answered {:.0} %, without the move {:.0} %, half of them within {:.1} years; \
                 its profit {:+.0} {:+.0} {:+.0} %, worth {:+.0} {:+.0} {:+.0} % after 1, 3 and 6 years; the player {gain:+.0}; \
                 plans dropped {:.1} and {:.1}",
                answered(&with),
                answered(&without),
                after[after.len() / 2] as f64 / YEAR as f64,
                lost(&|r| r.profit[0]),
                lost(&|r| r.profit[1]),
                lost(&|r| r.profit[2]),
                lost(&|r| r.worth[0]),
                lost(&|r| r.worth[1]),
                lost(&|r| r.worth[2]),
                plans(&with),
                plans(&without),
            );
            let sold = sum(&|f| f.sold.len());
            if sold > 0 {
                text += &format!(
                    "; auctions {sold}, the player won {}, rivals stopped at the worth {} at their cash {} too late {}",
                    sum(&|f| f.sold.iter().filter(|s| s.1 == Some(0)).count()),
                    sum(&|f| f.ended("worth")),
                    sum(&|f| f.ended("cash")),
                    sum(&|f| f.ended("late")),
                );
            }
            text += "\n";
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_move_has_a_name_of_its_own() {
        let mut all = names();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), MOVES.len());
        assert!(!all.contains(&"all") && !all.contains(&"honest"));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_player_provokes_and_the_news_stays_secret() {
        smr_game::ways::set_smart(true);
        let land = World::load_layout(&smr_game::world::install_dir(), "US_East", Default::default()).unwrap();
        let what = ["works", "shares", "broke", "jam"].map(String::from);
        let ask = Ask { what: &what, years: &[6], brains: &[0, smr_game::ai::BY_ORIGINAL], level: 4, rivals: 2 };
        let file = |n: &str| std::env::temp_dir().join(format!("smr-poke-{}-{n}.json", std::process::id()));
        let rows = play(&land, "US_East", 2, &ask, &file("a")).unwrap();
        let lines = |rows: &[Row]| rows.iter().map(Row::line).collect::<Vec<_>>();
        assert_eq!(lines(&rows), lines(&play(&land, "US_East", 2, &ask, &file("a")).unwrap()));
        let of = |name: &str, poked: bool| rows.iter().find(|r| r.what == name && r.poked == poked && r.brain == 0).unwrap();
        // the works are sold only to the one who puts them up, and debt is felt
        assert!(of("works", true).fights.sold.iter().any(|s| !s.0 && s.1 == Some(0)));
        assert!(of("works", false).fights.sold.iter().all(|s| s.1 != Some(0)));
        assert!(of("broke", true).worth[0] < of("broke", false).worth[0]);
        assert_eq!(honest(&land, 2, &ask, &file("b")).unwrap(), [None]);
    }

    #[test]
    fn a_train_that_called_there_counts() {
        let m = Mark { rival: 2, places: vec![4, 7], ..Mark::default() };
        assert!(moved(&m, 2, &Deed::Round(0, vec![4, 5], vec![5, 6])));
        assert!(moved(&m, 2, &Deed::Sold(0, vec![7, 1])));
        assert!(!moved(&m, 1, &Deed::Sold(0, vec![7, 1])));
        assert!(!moved(&m, 2, &Deed::Round(0, vec![1, 5], vec![5, 7])));
        assert!(!moved(&m, 2, &Deed::Train(vec![4, 7], String::new())));
    }
}
