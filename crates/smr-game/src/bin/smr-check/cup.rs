//! Rivals set against each other: many games from given seeds, one row for each rival in each.
//! The seed is what counts, not the rival: those of one game share its news and its prices. So the
//! two kinds of rivals sit in turns round the table, every seed can be played twice with the seats
//! changed, and what is told in the end is the difference between the two in a seed.

use smr_game::ai::Job;
use smr_game::game::{Auction, Game};
use smr_game::rules::Rules;
use smr_game::tally::{self, Tally, Work};
use smr_game::train::TrainState;
use smr_game::world::World;
use std::collections::HashMap;

pub const YEAR: u64 = 192;
/// Less than this a railroad is not worth: one bought out, or deep in debt.
const LEAST: i64 = 10_000;
/// Another round for a train within so many ticks of the last is one change too many.
const AGAIN: u64 = 480;

pub struct Cup {
    /// The first and the last.
    pub seeds: [u32; 2],
    pub level: usize,
    /// Of each rival in its seat, over and over.
    pub brains: Vec<u32>,
    pub rivals: usize,
    /// Of the map, 0..=2.
    pub size: u8,
    pub swap: bool,
    pub ticks: u64,
}

impl Cup {
    pub fn seeds(&self) -> impl Iterator<Item = u32> {
        self.seeds[0]..=self.seeds[1]
    }

    /// Whose rules the rival in seat `k` (from 0) goes by, with the neighbours' seats changed or not.
    fn brain(&self, k: usize, swapped: bool) -> u32 {
        let n = self.brains.len().max(1);
        self.brains.get(seat(k, swapped) % n).copied().unwrap_or(0)
    }
}

fn seat(k: usize, swapped: bool) -> usize {
    if swapped { k ^ 1 } else { k }
}

/// "0..19" or one number.
pub fn span(s: &str) -> Option<[u32; 2]> {
    let (a, b) = s.split_once("..").unwrap_or((s, s));
    let ends = [a.parse().ok()?, b.parse().ok()?];
    (ends[0] <= ends[1]).then_some(ends)
}

/// Why a rival that has built nothing for a year does not.
const REASONS: [&str; 5] = ["saving", "debt", "job", "pause", "no_plan"];

fn reason(g: &Game, p: usize) -> usize {
    let (s, cash) = (&g.players[p].ai_state, g.players[p].cash);
    if matches!(s.job, Some(Job::Save(..))) || s.short.is_some_and(|x| x > cash) || s.wanted.is_some_and(|x| x > cash) {
        0
    } else if cash < 0 {
        1
    } else if s.job.is_some() || s.pending.is_some() {
        2
    } else if s.paused.is_some() {
        3
    } else {
        4
    }
}

/// One rival, watched from outside.
#[derive(Clone, Default)]
struct Seen {
    own: [usize; 3],
    built: u64,
    pause: u64,
    idle: [u64; 5],
    out: Option<u32>,
    /// Years that saw its cash below nothing.
    red: Vec<u32>,
    marks: Vec<[i64; 2]>,
    steps: u64,
    stood: u64,
    gave_up: Vec<(usize, usize, u64)>,
    dropped: u32,
    again: u32,
}

#[derive(Default)]
struct Watch {
    seen: Vec<Seen>,
    size: [usize; 2],
    /// By the train's number: its stops, and when they last changed.
    rounds: HashMap<usize, (Vec<[i32; 2]>, Option<u64>)>,
    fights: Fights,
}

/// Of the last twelve months.
pub fn profit(g: &Game, p: usize) -> i64 {
    g.players[p].history.iter().map(|m| m[0] - m[1]).sum()
}

impl Watch {
    fn look(&mut self, g: &Game, ends: u64) {
        let year = (g.ticks / YEAR) as u32;
        self.seen.resize(g.players.len(), Seen::default());
        let size = [g.net.pieces.len(), g.net.stations.len()];
        let laid = size != self.size;
        self.size = size;
        for p in 1..g.players.len() {
            let (s, pl) = (&mut self.seen[p], &g.players[p]);
            if g.ticks == 10 * YEAR || g.ticks == 25 * YEAR || g.ticks == ends {
                s.marks.push(if pl.out { [0, 0] } else { [g.net_worth(p), profit(g, p)] });
            }
            if pl.out {
                s.out.get_or_insert(year);
                continue;
            }
            // (a new train, a station or a piece of track)
            let own = if laid || s.built == 0 {
                let track = g.net.pieces.iter().filter(|x| x.owner == p).count();
                [track, g.net.stations.iter().filter(|x| x.owner == p).count(), 0]
            } else {
                s.own
            };
            let own = [own[0], own[1], g.trains.iter().filter(|t| t.owner == p).count()];
            if s.built == 0 || (0..3).any(|k| own[k] > s.own[k]) {
                s.built = g.ticks.max(1);
            }
            s.own = own;
            let since = g.ticks - s.built.min(g.ticks);
            s.pause = s.pause.max(since);
            if since > YEAR {
                s.idle[reason(g, p)] += 1;
            }
            if pl.cash < 0 && s.red.last() != Some(&year) {
                s.red.push(year);
            }
            if s.gave_up != pl.ai_state.gave_up {
                s.dropped += pl.ai_state.gave_up.iter().filter(|x| !s.gave_up.contains(x)).count() as u32;
                s.gave_up.clone_from(&pl.ai_state.gave_up);
            }
        }
        for t in &g.trains {
            let s = &mut self.seen[t.owner];
            s.steps += 1;
            s.stood += u64::from(t.state != TrainState::Running || t.moved == 0.0);
            // (a station keeps its place, its number may change)
            let stops: Vec<[i32; 2]> = t.stops.iter().map(|&x| g.station_xyz(x)).map(|a| [a[0] as i32, a[1] as i32]).collect();
            let r = self.rounds.entry(t.id).or_insert_with(|| (stops.clone(), None));
            if r.0 != stops {
                s.again += u32::from(r.1.is_some_and(|at| g.ticks - at < AGAIN));
                *r = (stops, Some(g.ticks));
            }
        }
        self.fights.look(g);
    }
}

/// The auctions: who fought for each, and what ended that.
#[derive(Clone, Debug, Default)]
pub struct Fights {
    /// The one that runs, and what each rival would give at most, by itself and by its cash.
    now: Option<(Auction, Vec<Option<[i64; 2]>>)>,
    /// Whether it was a patent, who got it, and for how much.
    pub sold: Vec<(bool, Option<usize>, i64)>,
    /// The part of each rival: its number, how it ended for it, and that with the prices.
    pub parts: Vec<(usize, &'static str, String)>,
}

impl Fights {
    pub fn ended(&self, how: &str) -> usize {
        self.parts.iter().filter(|p| p.1 == how).count()
    }

    pub fn look(&mut self, g: &Game) {
        let same = |a: &Auction, b: &Auction| (a.industry, a.patent) == (b.industry, b.patent);
        if let Some((a, most)) = &self.now
            && g.auction.as_ref().is_none_or(|now| !same(a, now))
        {
            for (p, most) in most.iter().enumerate() {
                let Some([worth, cash]) = *most else { continue };
                let how = match a.led.then_some(a.leader) {
                    Some(w) if w == p => "won",
                    _ if a.bid + 10_000 > worth => "worth",
                    _ if a.bid + 10_000 > cash => "cash",
                    _ => "late",
                };
                let what = if a.patent.is_some() { "patent" } else { "works" };
                self.parts.push((p, how, format!("{what} {how} {} of {worth}", a.bid)));
            }
            self.sold.push((a.patent.is_some(), a.led.then_some(a.leader), a.bid));
            self.now = None;
        }
        let Some(a) = &g.auction else { return };
        let limit = |p: usize| {
            let cash = g.players[p].cash;
            let cash = if a.led && a.leader == p {
                a.bid
            } else if cash < 150_000 {
                0
            } else {
                cash / 2
            };
            g.players[p].ai_state.bidding.as_ref().map(|b| [b.value, cash])
        };
        self.now = Some((a.clone(), (0..g.players.len()).map(limit).collect()));
    }
}

/// What became of one rival.
#[derive(Clone)]
pub struct Row {
    pub map: String,
    pub seed: u32,
    pub swapped: bool,
    /// From 1, as the railroads are numbered.
    pub seat: usize,
    pub brain: u32,
    /// Worth and the profit of the last year: after 10 and 25 years, and in the end.
    pub marks: Vec<[i64; 2]>,
    rest: String,
}

pub fn head() -> String {
    let idle = REASONS.map(|r| format!("idle_{r}")).join(",");
    format!(
        "map,seed,swapped,level,seat,brain,worth10,profit10,worth25,profit25,worth,profit,out_in_year,years_in_debt,\
         longest_pause,{idle},trains,places,engine_age,stood_percent,shares_bought,plans_dropped,changed_again,gifts,\
         quick,looks,plans,tries,auctions"
    )
}

impl Row {
    pub fn line(&self, level: usize) -> String {
        let at = |k: usize| self.marks.get(k).map_or(",".to_string(), |m| format!("{},{}", m[0], m[1]));
        let end = self.marks.last().map_or(",".to_string(), |m| format!("{},{}", m[0], m[1]));
        let (ten, more) = (if self.marks.len() > 1 { at(0) } else { ",".into() }, if self.marks.len() > 2 { at(1) } else { ",".into() });
        let Row { map, seed, swapped, seat, brain, rest, .. } = self;
        format!("{map},{seed},{},{level},{seat},{brain},{ten},{more},{end},{rest}", u8::from(*swapped))
    }

    /// Which of the two kinds sat there.
    fn side(&self) -> usize {
        seat(self.seat - 1, self.swapped) % 2
    }
}

/// Plays one game to its end.
pub fn play(land: World, map: &str, seed: u32, swapped: bool, cup: &Cup, rules: Option<&Rules>) -> (Vec<Row>, Tally) {
    let mut g = Game::new(land);
    if let Some(r) = rules {
        g.set_rules(r.clone());
    }
    g.set_difficulty(cup.level);
    g.add_ai(cup.rivals);
    for p in 1..g.players.len() {
        g.players[p].brain = cup.brain(p - 1, swapped);
    }
    // nobody plays the railroad of the player: it is no prey, and its end would end the game
    g.players[0].out = true;
    g.rng = seed;
    g.start_cities(None);
    let mut watch = Watch::default();
    tally::begin();
    // (a step is not always a tick)
    for _ in 0..4 * cup.ticks {
        let before = g.ticks;
        g.step();
        if g.ticks != before {
            watch.look(&g, cup.ticks);
        }
        if g.ticks >= cup.ticks {
            break;
        }
    }
    let work = tally::end();
    let fights = |p: usize| watch.fights.parts.iter().filter(|x| x.0 == p).map(|x| x.2.as_str()).collect::<Vec<_>>().join("; ");
    let of = |p: usize| row(&g, p, &watch.seen[p], fights(p), work.work.get(p).copied().unwrap_or_default());
    let rows = (1..g.players.len()).map(|p| Row { map: map.to_string(), seed, swapped, ..of(p) });
    (rows.collect(), work)
}

fn row(g: &Game, p: usize, s: &Seen, fights: String, w: Work) -> Row {
    let pl = &g.players[p];
    let trains: Vec<_> = g.trains.iter().filter(|t| t.owner == p).collect();
    let age: i64 = trains.iter().map(|t| i64::from(g.calendar.year) - i64::from(t.engine.year)).sum();
    let mut places: Vec<String> = g.net.stations.iter().filter(|x| x.owner == p).map(|x| format!("{:?}", x.serves)).collect();
    places.sort_unstable();
    places.dedup();
    let shares = -pl.lifetime.get("Shares bought").copied().unwrap_or(0);
    let marks = if s.marks.is_empty() { vec![[g.net_worth(p), profit(g, p)]] } else { s.marks.clone() };
    let rest = format!(
        "{},{},{:.1},{},{},{},{:.1},{:.1},{shares},{},{},{},{},{},{},{},{}",
        s.out.map_or(String::new(), |y| y.to_string()),
        s.red.len(),
        s.pause as f64 / YEAR as f64,
        s.idle.map(|n| n.to_string()).join(","),
        trains.len(),
        places.len(),
        age as f64 / trains.len().max(1) as f64,
        100.0 * s.stood as f64 / s.steps.max(1) as f64,
        s.dropped,
        s.again,
        w.gifts,
        w.quick,
        w.looks,
        w.plans,
        w.tries,
        fights,
    );
    Row { map: String::new(), seed: 0, swapped: false, seat: p, brain: pl.brain, marks, rest }
}

/// How much more the first kind of rivals got than the second, seed by seed: the mean, how far off
/// that may be (95 %), and the seeds the first won and lost.
#[derive(Debug, PartialEq)]
pub struct Edge {
    pub mean: f64,
    pub off: f64,
    pub won: usize,
    pub lost: usize,
}

pub fn edge(rows: &[Row], value: impl Fn(&Row) -> f64) -> Edge {
    let mut seeds: Vec<((&str, u32), Vec<&Row>)> = Vec::new();
    for r in rows {
        let key = (r.map.as_str(), r.seed);
        match seeds.iter_mut().find(|s| s.0 == key) {
            Some(s) => s.1.push(r),
            None => seeds.push((key, vec![r])),
        }
    }
    let of = |rows: &[&Row]| {
        // seat against seat, so that two of a kind make nothing at all
        let (mut sum, mut pairs) = ([0.0, 0.0], 0);
        for game in [false, true] {
            let mut at: Vec<&&Row> = rows.iter().filter(|r| r.swapped == game).collect();
            at.sort_by_key(|r| r.seat);
            pairs += at.len() / 2;
            let one = at.chunks(2).filter(|c| c.len() == 2).map(|c| value(c[0]) - value(c[1])).sum::<f64>();
            sum[usize::from(game)] = if at.first().is_some_and(|r| r.side() == 1) { -one } else { one };
        }
        (sum[0] + sum[1]) / pairs.max(1) as f64
    };
    let all: Vec<f64> = seeds.iter().map(|s| of(&s.1)).collect();
    let n = all.len().max(1) as f64;
    let mean = all.iter().sum::<f64>() / n;
    let spread = (all.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0)).sqrt();
    Edge {
        mean,
        off: 1.96 * spread / n.sqrt(),
        won: all.iter().filter(|x| **x > 0.0).count(),
        lost: all.iter().filter(|x| **x < 0.0).count(),
    }
}

/// What a railroad worth so much counts for.
pub fn worth(marks: &[i64; 2]) -> f64 {
    (marks[0].max(LEAST) as f64).ln()
}

/// The summary: both kinds, the edge of the first, and the time the rivals took.
pub fn told(rows: &[Row], times: &mut [f32]) -> String {
    let mut text = String::new();
    let ends = rows.iter().map(|r| r.marks.len()).min().unwrap_or(0);
    let names: &[&str] = match ends {
        3 => &["10 years", "25 years", "the end"],
        2 => &["10 years", "the end"],
        _ => &["the end"],
    };
    for (k, when) in names.iter().enumerate().take(ends) {
        let mean = |side: usize, f: &dyn Fn(&Row) -> f64| {
            let of: Vec<f64> = rows.iter().filter(|r| r.side() == side).map(f).collect();
            of.iter().sum::<f64>() / of.len().max(1) as f64
        };
        let (w, p) = (|r: &Row| worth(&r.marks[k]), |r: &Row| r.marks[k][1] as f64);
        let (by, more) = (edge(rows, w), edge(rows, p));
        text += &format!(
            "{when}: worth {:.0} and {:.0}, the first x{:.3} ({:.3} to {:.3}), won {} lost {}; profit {:.0} and {:.0}, {:+.0} (within {:.0})\n",
            mean(0, &w).exp(),
            mean(1, &w).exp(),
            by.mean.exp(),
            (by.mean - by.off).exp(),
            (by.mean + by.off).exp(),
            by.won,
            by.lost,
            mean(0, &p),
            mean(1, &p),
            more.mean,
            more.off,
        );
    }
    times.sort_unstable_by(f32::total_cmp);
    let at = |share: f64| times.get(((times.len() as f64 * share) as usize).min(times.len().saturating_sub(1))).copied().unwrap_or(0.0);
    let mean = times.iter().map(|&t| f64::from(t)).sum::<f64>() / times.len().max(1) as f64;
    text + &format!("rivals' time in a tick: {mean:.3} ms, 95 of 100 below {:.3}, 99 below {:.3}, worst {:.0}", at(0.95), at(0.99), at(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(seed: u32, swapped: bool, seat: usize, worth: i64) -> Row {
        Row { map: "A".into(), seed, swapped, seat, brain: 0, marks: vec![[worth, worth / 10]], rest: String::new() }
    }

    #[test]
    fn seeds_are_read() {
        assert_eq!((span("3..7"), span("5"), span("7..3"), span("x")), (Some([3, 7]), Some([5, 5]), None, None));
    }

    #[test]
    fn neighbours_change_seats() {
        let cup = Cup { seeds: [0, 0], level: 2, brains: vec![0, 1], rivals: 4, size: 0, swap: true, ticks: 0 };
        let all = |swapped| [0, 1, 2, 3].map(|k| cup.brain(k, swapped));
        assert_eq!((all(false), all(true)), ([0, 1, 0, 1], [1, 0, 1, 0]));
        assert_eq!([(1, false), (2, false), (1, true), (4, true)].map(|(k, s)| one(0, s, k, 1).side()), [0, 1, 1, 0]);
    }

    #[test]
    #[ignore = "needs the original game"]
    fn a_seed_gives_the_same_game_each_time() {
        smr_game::ways::set_smart(true);
        let install = smr_game::world::install_dir();
        let land = World::load_layout(&install, "US_East", Default::default()).unwrap();
        let cup = Cup { seeds: [4, 4], level: 2, brains: vec![0, smr_game::ai::BY_ORIGINAL], rivals: 2, size: 0, swap: false, ticks: 700 };
        let game = |seed: u32| {
            let (rows, tally) = play(land.clone(), "US_East", seed, false, &cup, None);
            assert_eq!(tally.times.len(), 700);
            (rows.iter().map(|r| r.line(2)).collect::<Vec<_>>(), tally.work)
        };
        let (one, two, other) = (game(4), game(4), game(5));
        assert!(one == two && one.0 != other.0, "{one:?} {two:?}");
        // the smart one alone makes plans of its own, and both lay track
        let work = &one.1;
        assert!(work[1].plans > 0 && work[2].plans == 0 && work[1].tries > 0 && work[2].tries > 0, "{work:?}");
    }

    /// Two of a kind play the same game twice: the seats differ, the kinds do not, to the last bit.
    #[test]
    fn two_of_a_kind_make_no_difference() {
        let worth_of = |seed: u32, seat: usize| 100_003 * i64::from(seed + 1) + 7_919 * (seat * seat) as i64;
        let rows: Vec<Row> =
            (0..9).flat_map(|s| [false, true].into_iter().flat_map(move |w| (1..5).map(move |k| one(s, w, k, worth_of(s, k))))).collect();
        let e = edge(&rows, |r| worth(&r.marks[0]));
        assert_eq!(e, Edge { mean: 0.0, off: 0.0, won: 0, lost: 0 });
    }

    /// The better kind is told from the better seat.
    #[test]
    fn the_better_kind_is_found() {
        let mut rows = Vec::new();
        for seed in 0..4 {
            for swapped in [false, true] {
                for k in 1..5 {
                    let mut r = one(seed, swapped, k, 0);
                    let base = if r.side() == 0 { 2_000_000 } else { 1_000_000 };
                    r.marks[0][0] = base * k as i64;
                    rows.push(r);
                }
            }
        }
        let e = edge(&rows, |r| worth(&r.marks[0]));
        assert!((e.mean - 2f64.ln()).abs() < 1e-9 && e.off < 1e-9 && (e.won, e.lost) == (4, 0), "{e:?}");
        assert_eq!(worth(&[-5, 0]), worth(&[0, 0]));
    }
}
