//! Tests: where trains of more than eight cars stand at their stops.

use crate::game::Game;
use crate::network::{Curve, Network, PieceId, Serves, Station};
use crate::rules::Rules;
use crate::train::StopPlan;
use crate::ways::Smart;
use crate::world::{World, install_dir};

const PLATFORM: f32 = 1500.0;
/// The track past the middle stop is in pieces of this.
const PART: f32 = 150.0;

/// A straight line of three stops, the middle one 20000 on: a city or an annex with a signal at both ends
/// of its platform and `room` track past it, to a dead end or on to the third stop.
struct Line {
    annex: bool,
    through: bool,
    room: f32,
    cars: usize,
    longer: bool,
}

/// What came of it on the second visit to the middle stop.
#[derive(Debug)]
struct Halt {
    /// Too short of its place, at the worst.
    short: f32,
    /// How much of it lay behind the platform then.
    behind: f32,
    /// Cars it left with, and how many of them were full.
    cars: usize,
    full: usize,
    long: f32,
}

fn straight(net: &mut Network, xs: &[f32]) -> Vec<PieceId> {
    let nodes: Vec<_> = xs.iter().map(|&x| net.add_node([x, 0.0, 0.0], 0.0)).collect();
    xs.windows(2)
        .zip(nodes.windows(2))
        .map(|(x, n)| net.add_piece(n[0], n[1], Curve::new([x[0], 0.0, 0.0], 0.0, [x[1], 0.0, 0.0], 0.0).unwrap()))
        .collect()
}

impl Line {
    fn game(&self) -> Game {
        let mut g = Game::new(World::load_us_east(&install_dir()).unwrap());
        g.players[0].cash = 10_000_000;
        g.set_rules(Rules { most_cars: 16.0, long_passenger_cars: self.longer, ..Default::default() });
        let mut net = Network::default();
        let end = 20_000.0 + PLATFORM;
        // (in short pieces, or the first of them would do for any train)
        let parts = (self.room / PART).ceil() as usize;
        let mut xs = vec![0.0, PLATFORM, 20_000.0, end];
        xs.extend((1..=parts).map(|k| end + (k as f32 * PART).min(self.room)));
        if self.through {
            xs.extend([50_000.0, 50_000.0 + PLATFORM]);
        }
        let on = straight(&mut net, &xs);
        for n in net.nodes.iter_mut().filter(|n| [PLATFORM, 20_000.0, end, end + self.room, 50_000.0].contains(&n.pos[0])) {
            n.signal = true;
        }
        let middle = if self.annex { Serves::Industry(self.mine(&g).0) } else { Serves::City(1) };
        net.stations.push(Station::new("", on[0], Serves::City(0)));
        net.stations.push(Station::new("", on[2], middle));
        if self.through {
            net.stations.push(Station::new("", on[on.len() - 1], Serves::City(2)));
        }
        g.net = net;
        g.auto_signals();
        g
    }

    /// An industry outside the cities and what it makes.
    fn mine(&self, g: &Game) -> (usize, usize) {
        let n = g.world.cities.len();
        let all = g.world.industries.iter().enumerate().filter(|i| i.1.city.is_none());
        all.filter_map(|(k, _)| Some((k, g.producers[n + k].recipes.iter().find_map(|r| r.output)?))).next().unwrap()
    }

    fn good(&self, g: &Game) -> usize {
        if self.annex { self.mine(g).1 } else { g.world.goods.iter().position(|x| x.name == "Passengers").unwrap() }
    }

    fn run(&self) -> Halt {
        let _smart = Smart::on();
        let mut g = self.game();
        let good = self.good(&g);
        let stops: &[usize] = if self.through { &[0, 1, 2] } else { &[0, 1] };
        let plan = vec![StopPlan { cars: vec![good; self.cars], wait_full: false }; stops.len()];
        g.buy_train_plan(g.engines_for_sale()[0], stops, &plan).unwrap();
        let (mut visits, mut there) = (0, false);
        let mut out = Halt { short: 0.0, behind: 0.0, cars: 0, full: 0, long: 0.0 };
        for _ in 0..60_000 {
            let loading = g.trains[0].loading.is_some();
            g.step();
            for r in g.producers.iter_mut().flat_map(|p| &mut p.recipes).filter(|r| r.output == Some(good)) {
                r.stock_out = 20.0;
            }
            let t = &mut g.trains[0];
            if t.stations[1] != 1 || t.serving.is_none() {
                if there && visits == 2 {
                    return out;
                }
                there = false;
                // (the cities need not buy what the industry makes)
                if self.annex && t.serving.is_some() {
                    t.cars.iter_mut().for_each(|c| c.amount = 0.0);
                }
                continue;
            }
            let came = !there;
            visits += usize::from(came);
            there = true;
            let t = &g.trains[0];
            (out.cars, out.full, out.long) = (t.cars.len(), t.cars.iter().filter(|c| c.amount > 0.0).count(), t.length());
            let k = t.at_stop(&g.net);
            let (p, fwd) = t.route()[k];
            let (starts, at) = (t.starts_at(k), g.net.stop_on_way(1, p));
            let stop = starts + if fwd { at } else { PLATFORM - at };
            let place = if !self.annex && came {
                stop + t.length() * 0.5 + t.skew()
            } else if self.annex && !loading && t.loading.is_some() {
                let ahead: f32 = t.cars.iter().take(out.full - 1).map(|c| t.car_len(c)).sum();
                stop + t.engine_len() + 100.0 + ahead
            } else {
                continue;
            };
            if visits == 2 || self.annex {
                out.short = out.short.max(place - t.dist);
            }
            if came || self.annex {
                out.behind = if came { 0.0 } else { out.behind }.max(starts - t.dist + t.length());
            }
        }
        panic!("it never got there twice: {}", g.explain(0, 1));
    }
}

/// Where the track leads on sixteen cars have their place, the longest too, and all are filled.
#[test]
#[ignore = "needs the original game"]
fn sixteen_cars_halt_at_their_place() {
    for longer in [false, true] {
        for (annex, through) in [(false, true), (true, true), (true, false)] {
            let h = Line { annex, through, room: 6000.0, cars: 16, longer }.run();
            assert!(h.short < 1.0 && (h.cars, h.full) == (16, 16), "annex {annex} through {through} longer {longer}: {h:?}");
        }
    }
    // in a city where it turns it goes as far as the signal behind the platform, as any train does
    let h = Line { annex: false, through: false, room: 6000.0, cars: 16, longer: true }.run();
    assert!(h.short > 1000.0 && h.full == 16, "{h:?}");
}

/// Eight cars and fewer have as much track past the platform as ever, more have what they need, also once
/// they get a longer list on the way.
#[test]
#[ignore = "needs the original game"]
fn eight_cars_halt_where_they_did() {
    let _smart = Smart::on();
    for cars in [1, 8, 9, 16] {
        for through in [false, true] {
            let mut g = Line { annex: false, through, room: 3000.0, cars, longer: true }.game();
            let pass = g.world.goods.iter().position(|x| x.name == "Passengers").unwrap();
            let stops: &[usize] = if through { &[0, 1, 2] } else { &[0, 1] };
            let plan = vec![StopPlan { cars: vec![pass; cars], wait_full: false }; stops.len()];
            g.buy_train_plan(g.engines_for_sale()[0], stops, &plan).unwrap();
            // (the same once it gets that list later)
            g.buy_train_plan(g.engines_for_sale()[0], stops, &vec![StopPlan { cars: vec![pass], wait_full: false }; stops.len()]).unwrap();
            g.set_route(1, stops, &plan).unwrap();
            let past = &g.trains[0].loop_past[0];
            assert_eq!(past, &g.trains[1].loop_past[0]);
            // (until there are 2000, or what the longest cars need)
            let long = (g.trains[0].engine_len() + cars as f32 * crate::steel::LONG) * 0.5 + g.trains[0].skew() + 50.0;
            let want = match (through, cars) {
                (false, _) => 0.0,
                (true, 9..) => long.max(2000.0),
                _ => 2000.0,
            };
            assert_eq!(past.len(), (want / PART).ceil() as usize, "{cars} cars, through {through}");
        }
    }
}

/// A rival's trains keep to eight cars once they are the player's, until they get a longer list, and that
/// only where the rule allows it.
#[test]
#[ignore = "needs the original game"]
fn a_rivals_trains_come_over_with_any_rule() {
    for most in [8.0, 16.0] {
        for liquidate in [false, true] {
            let _smart = Smart::on();
            let mut g = Game::new(World::load_us_east(&install_dir()).unwrap());
            g.set_rules(Rules { most_cars: most, long_passenger_cars: true, ..Default::default() });
            g.add_ai(1);
            g.start_cities(None);
            while g.ticks < 12_000 && g.trains.len() < 2 {
                g.step();
            }
            assert!(g.trains.iter().any(|t| t.owner == 1), "the rival runs a train");
            g.players[0].cash = 100_000_000;
            while g.pending_takeover.is_none() {
                g.companies[1].cooldown[0] = 0;
                g.buy_share(1).unwrap();
            }
            g.resolve_takeover(liquidate);
            assert_eq!(g.trains.is_empty(), liquidate);
            for _ in 0..3000 {
                g.step();
                assert!(g.trains.iter().all(|t| t.owner == 0 && t.cars.len() <= 8 && t.plan.iter().all(|p| p.cars.len() <= 8)));
            }
            if let Some(t) = g.trains.first().cloned() {
                let plan = vec![StopPlan { cars: vec![0; 16], wait_full: false }; t.stops.len()];
                assert_eq!(g.set_route(0, &t.stops, &plan).is_ok(), most == 16.0);
                (0..6000).for_each(|_| g.step());
                assert_eq!(g.trains[0].plan[0].cars.len() > 8, most == 16.0);
            }
            let wrong: Vec<_> = crate::health::check(&g).into_iter().map(|p| p.what).collect();
            assert!(wrong.is_empty(), "{wrong:?}");
        }
    }
}

/// A game saved with sixteen cars goes on with them by a rule of eight, and the same as by one of sixteen.
#[test]
#[ignore = "needs the original game"]
fn a_saved_long_train_runs_on_by_the_usual_rule() {
    let _smart = Smart::on();
    let l = Line { annex: false, through: true, room: 6000.0, cars: 16, longer: true };
    let mut g = l.game();
    let plan = vec![StopPlan { cars: vec![l.good(&g); 16], wait_full: false }; 3];
    g.buy_train_plan(g.engines_for_sale()[0], &[0, 1, 2], &plan).unwrap();
    (0..3000).for_each(|_| g.step());
    assert_eq!(g.trains[0].cars.len(), 16);
    let path = std::env::temp_dir().join(format!("smr-long-{}.json", std::process::id()));
    g.save_game(&path).unwrap();
    let load = || Game::load_game(World::load_us_east(&install_dir()).unwrap(), &path).unwrap();
    let (mut same, mut less) = (load(), load());
    std::fs::remove_file(&path).ok();
    less.set_rules(Rules { most_cars: 8.0, ..less.rules.clone() });
    for _ in 0..6000 {
        same.step();
        less.step();
    }
    let of = |g: &Game| (g.trains[0].dist, g.trains[0].arrivals, g.trains[0].cars.len());
    assert!(of(&same) == of(&less) && of(&same).2 == 16, "{:?} {:?}", of(&same), of(&less));
    let few = vec![StopPlan { cars: vec![l.good(&g); 4], wait_full: false }; 3];
    less.set_route(0, &[0, 1, 2], &few).unwrap();
    (0..6000).for_each(|_| less.step());
    assert_eq!(less.trains[0].cars.len(), 4);
}

/// All its cars stand on track where it has them added, however short the pieces are.
#[test]
#[ignore = "needs the original game"]
fn there_is_track_under_all_of_sixteen_cars() {
    let l = Line { annex: false, through: false, room: 6000.0, cars: 16, longer: true };
    let mut g = l.game();
    let plan = vec![StopPlan { cars: vec![l.good(&g); 16], wait_full: false }; 2];
    g.buy_train_plan(g.engines_for_sale()[0], &[1, 0], &plan).unwrap();
    while g.trains[0].cars.len() < 16 {
        g.step();
        assert!(g.ticks < 1000);
    }
    let t = &g.trains[0];
    let under: f32 = t.under_tail(&g.net).iter().map(|&p| g.net.pieces[p].curve.length).sum();
    assert!(t.length() - t.dist > 16.0 * PART && under >= t.length() - t.dist, "{under} under {}", t.length() - t.dist);
}
