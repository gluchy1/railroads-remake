//! Random play: track, stations, trains, splits and deletions in any order, with the network
//! and the trains checked after every move. `SMR_FUZZ=seeds,moves` runs more of it.

use crate::game::{Game, StationSpot};
use crate::health::describe;
use crate::network::Target;
use crate::train::TrainState;
use crate::world::World;
use std::f32::consts::PI;

struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() >> 8) as usize % n.max(1)
    }
    fn unit(&mut self) -> f32 {
        self.below(10_000) as f32 / 10_000.0
    }
}

fn check(g: &Game) -> Result<(), String> {
    match crate::health::check(g).into_iter().next() {
        Some(p) => Err(p.what),
        None => Ok(()),
    }
}

fn play(world: World, seed: u64, moves: usize) -> Result<[usize; 8], String> {
    let mut d = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let land = world.clone();
    let mut g = Game::new(world);
    g.players[0].cash = 1_000_000_000;
    // Easy, Medium and Hard in turn
    g.routing = (seed % 3) as u8;
    // the first line joins two cities near each other
    let at: Vec<[f32; 2]> = g.world.cities.iter().map(|c| c.pos).collect();
    let mut pairs: Vec<(f32, usize, usize)> = (0..at.len())
        .flat_map(|a| (0..a).map(move |b| (a, b)))
        .map(|(a, b)| ((at[a][0] - at[b][0]).hypot(at[a][1] - at[b][1]), a, b))
        .collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let names: Vec<String> = g.world.cities.iter().map(|c| c.name.clone()).collect();
    let first = d.below(6);
    if !pairs.iter().skip(first).any(|&(_, a, b)| g.demo(&names[a], &names[b]).is_ok()) {
        return Err(format!("seed {seed}: no line can be built"));
    }
    // every other game has rivals at work
    if seed % 2 == 1 {
        g.rng = seed as u32;
        let home = match g.net.stations[0].serves {
            crate::network::Serves::City(c) => c,
            _ => 0,
        };
        g.start_cities(Some(home));
    }
    let mut done = [0; 8];
    let mut log = Vec::new();
    for turn in 0..moves {
        let kind = [0, 0, 0, 0, 1, 1, 2, 2, 2, 3, 4, 5, 5, 6, 7][d.below(15)];
        let places: Vec<_> = g.trains.iter().map(|t| t.pose(&g.net, t.dist).0).collect();
        // lengths of the pieces a train stands on, tail to head: one that is cut under it becomes two
        // new curves, which may lie some way off the whole (`Network::split`)
        let under = |g: &Game, i: usize| {
            let t = &g.trains[i];
            let (tail, head) = (t.route_index((t.dist - t.length()).max(0.0)), t.route_index(t.dist));
            t.route()[tail..=head].iter().map(|r| g.net.pieces[r.0].curve.length.to_bits()).collect::<Vec<_>>()
        };
        let stood: Vec<_> = (0..g.trains.len()).map(|i| under(&g, i)).collect();
        let track: Vec<_> = g.net.pieces.iter().map(|p| p.curve.clone()).collect();
        let tails: Vec<_> = g.trains.iter().map(|t| t.pose(&g.net, (t.dist - t.length()).max(0.0)).0).collect();
        let was: Vec<String> = g.trains.iter().map(|t| describe(&g, t)).collect();
        let mine: Vec<usize> = (0..g.net.pieces.len()).filter(|&p| g.net.pieces[p].owner == 0).collect();
        let p = mine[d.below(mine.len())];
        let len = g.net.pieces[p].curve.length;
        let at = g.net.pieces[p].curve.point_at(len * d.unit());
        let aside = |d: &mut Dice, far: f32| {
            let (r, a) = (far * (0.1 + d.unit()), d.unit() * 2.0 * PI);
            [at[0] + r * a.cos(), at[1] + r * a.sin()]
        };
        let (what, ok) = match kind {
            // new track from an open end or a junction, to somewhere near or onto track
            0 => {
                let c = g.world.cities[d.below(g.world.cities.len())].pos;
                let to = if d.below(3) == 0 { c } else { aside(&mut d, 2500.0) };
                let ends = g.net.open_ends(0);
                let from =
                    if ends.is_empty() || d.below(3) == 0 { g.split_track(p, len * d.unit()) } else { Ok(ends[d.below(ends.len())]) };
                let q = mine[d.below(mine.len())];
                let target = match d.below(4) {
                    0 if !ends.is_empty() => Target::Node(ends[d.below(ends.len())]),
                    1 => Target::Piece(q, g.net.pieces[q].curve.length * d.unit()),
                    _ => Target::Point(to),
                };
                (format!("track {from:?} {target:?}"), from.and_then(|n| g.build_track(n, target)).is_ok())
            }
            1 => {
                let to = aside(&mut d, 200.0);
                let start = crate::parallel::pick(&g, to);
                let far = aside(&mut d, 3000.0);
                let pts = start.and_then(|s| crate::parallel::points(&g, s, far));
                (format!("double {start:?}"), pts.is_some_and(|p| g.build_parallel(&p).is_ok()))
            }
            2 => {
                let c = &g.world.cities[d.below(g.world.cities.len())];
                let cursor = if d.below(3) == 0 {
                    aside(&mut d, 100.0)
                } else {
                    [c.pos[0] + d.unit() * 1600.0 - 800.0, c.pos[1] + d.unit() * 1600.0 - 800.0]
                };
                let spot: Option<StationSpot> = g.station_spot(cursor);
                let n = g.net.stations.len();
                let r = spot.as_ref().map(|s| g.build_station_at(s));
                (format!("station {n} {r:?}"), matches!(r, Some(Ok(_))))
            }
            3 => (format!("delete {p}"), g.delete_track(p).is_ok()),
            4 => (format!("split {p}"), g.split_track(p, len * d.unit()).is_ok()),
            5 | 6 if !g.net.stations.iter().any(|s| s.owner == 0) => ("no station".into(), false),
            5 => {
                let own: Vec<usize> = (0..g.net.stations.len()).filter(|&s| g.net.stations[s].owner == 0).collect();
                let mut stops: Vec<usize> = (0..2 + d.below(3)).map(|_| own[d.below(own.len())]).collect();
                stops.dedup();
                let cars: Vec<usize> = (0..d.below(g.most_cars(None))).map(|_| d.below(g.world.goods.len())).collect();
                (
                    format!("train {stops:?}"),
                    g.trains.iter().filter(|t| t.owner == 0).count() < 6 && stops.len() > 1 && g.buy_train_route(0, &stops, &cars).is_ok(),
                )
            }
            6 => {
                let own: Vec<usize> = (0..g.net.stations.len()).filter(|&s| g.net.stations[s].owner == 0).collect();
                let mut stops: Vec<usize> = (0..2 + d.below(3)).map(|_| own[d.below(own.len())]).collect();
                stops.dedup();
                let i = d.below(g.trains.len());
                let mine = g.trains.get(i).is_some_and(|t| t.owner == 0);
                let plan = vec![Default::default(); stops.len()];
                (format!("route {i} {stops:?}"), mine && stops.len() > 1 && g.set_route(i, &stops, &plan).is_ok())
            }
            _ => {
                let s = len * d.unit();
                (format!("signal {p} {s}"), g.place_signal(p, s).is_ok())
            }
        };
        if std::env::var("SMR_FUZZ_TRACE").is_ok() {
            for (i, t) in g.trains.iter().enumerate() {
                eprintln!("{turn} {what} {ok}: train {i} {:?} goes on {}, {}", t.stops, t.loop_goes_on(&g.net), describe(&g, t));
            }
        }
        log.push(format!("{turn}: {what} {}", if ok { "ok" } else { "-" }));
        let fail = |g: &Game, e: String| {
            let tail = log[log.len().saturating_sub(6)..].join("\n");
            format!("seed {seed}: {e}\n{tail}\ntrains {}", g.trains.len())
        };
        check(&g).map_err(|e| fail(&g, e))?;
        if ok {
            done[kind] += 1;
        }
        // a route always leads to the stop the train is heading for
        for (i, t) in g.trains.iter().enumerate() {
            if !t.route().iter().any(|r| g.net.station_tracks(t.stations[1]).contains(&r.0)) && t.serving.is_none() {
                return Err(fail(&g, format!("train {i} of {:?} leads elsewhere: {}", t.stops, describe(&g, t))));
            }
        }
        // a transfer may put a train elsewhere; nothing else may move one
        if kind != 6 && places.len() <= g.trains.len() {
            // how far from the track as it was the pieces under train `i` now lie at most
            let aside = |i: usize| {
                let t = &g.trains[i];
                let (tail, head) = (t.route_index((t.dist - t.length()).max(0.0)), t.route_index(t.dist));
                let now = t.route()[tail..=head].iter().flat_map(|r| g.net.pieces[r.0].curve.polyline(40));
                now.map(|p| track.iter().map(|c| crate::network::nearest_point(c, [p[0], p[1]]).1).fold(f32::MAX, f32::min))
                    .fold(0.0, f32::max)
            };
            // a piece just cut is longer or shorter in its two parts than it was, by much where it bends
            // all the way round, and a train keeps its share of the part it stands on
            let long = |k: usize| g.net.pieces[k].curve.length;
            let cut = (0..track.len()).find(|&k| g.net.pieces.len() > track.len() && long(k) != track[k].length);
            let other = cut.map_or(0.0, |k| (long(k) + long(track.len()) - track[k].length).abs());
            let may = |i: usize| if under(&g, i) == stood[i] { 5.0 } else { 250.0 + aside(i) + other };
            for (i, w) in tails.iter().enumerate() {
                let t = &g.trains[i];
                let q = t.pose(&g.net, (t.dist - t.length()).max(0.0)).0;
                let jump = (q[0] - w[0]).hypot(q[1] - w[1]);
                if jump > may(i) {
                    return Err(fail(&g, format!("the last car of train {i} jumped {jump}\n  was {}\n  now {}", was[i], describe(&g, t))));
                }
            }
            for (i, w) in places.iter().enumerate() {
                let q = g.trains[i].pose(&g.net, g.trains[i].dist).0;
                let jump = (q[0] - w[0]).hypot(q[1] - w[1]);
                if jump > may(i) {
                    return Err(fail(&g, format!("train {i} jumped {jump}\n  was {}\n  now {}", was[i], describe(&g, &g.trains[i]))));
                }
            }
        }
        for k in 0..d.below(120) {
            let before: Vec<_> = g.trains.iter().map(|t| (t.pose(&g.net, t.dist).0, matches!(t.state, TrainState::Running))).collect();
            g.step();
            check(&g).map_err(|e| fail(&g, format!("step {k}: {e}")))?;
            if before.len() == g.trains.len() {
                for (i, (w, running)) in before.iter().enumerate() {
                    let q = g.trains[i].pose(&g.net, g.trains[i].dist).0;
                    let jump = (q[0] - w[0]).hypot(q[1] - w[1]);
                    // a train that turns at its stop changes ends: the head is a length away
                    if *running && matches!(g.trains[i].state, TrainState::Running) && jump > 150.0 {
                        return Err(fail(&g, format!("step {k}: train {i} ran {jump} in one step")));
                    }
                }
            }
        }
    }
    // a loaded game goes on exactly as the saved one
    let save = std::env::temp_dir().join(format!("smr-fuzz-{}-{seed}.json", std::process::id()));
    g.save_game(&save).map_err(|e| e.to_string())?;
    let h = Game::load_game(land, &save).map_err(|e| format!("seed {seed}: {e}"));
    let _ = std::fs::remove_file(&save);
    let mut h = h?;
    // (it measures the shore anew, on the ground as it has become)
    g.world.shore.clone_from(&h.world.shore);
    g.begin_as_loaded();
    for k in 0..400 {
        let same = |t: &crate::train::Train, u: &crate::train::Train| t.dist == u.dist && t.route() == u.route() && t.state == u.state;
        if h.trains.len() != g.trains.len()
            || h.players[0].cash != g.players[0].cash
            || !g.trains.iter().zip(&h.trains).all(|(t, u)| same(t, u))
        {
            let diff = g.trains.iter().zip(&h.trains).find(|(t, u)| !same(t, u));
            let diff = diff.map(|(t, u)| format!("\n  saved {}\n  loaded {}", describe(&g, t), describe(&h, u)));
            return Err(format!(
                "seed {seed}: the loaded game differs {k} steps on, cash {} and {}{}",
                g.players[0].cash,
                h.players[0].cash,
                diff.unwrap_or_default()
            ));
        }
        g.step();
        h.step();
    }
    // and no train stands for good but behind another
    let before: Vec<u32> = g.trains.iter().map(|t| t.arrivals).collect();
    let mut held = vec![false; before.len()];
    for k in 0..20_000 {
        g.step();
        check(&g).map_err(|e| format!("seed {seed}: later step {k}: {e}"))?;
        for (h, t) in held.iter_mut().zip(&g.trains) {
            // (also just where it is to stop, and on Hard at a stop it may not leave)
            *h |= t.block_limit <= t.limit || g.routing > 1 && t.table.shut;
        }
    }
    for (i, t) in g.trains.iter().enumerate().take(before.len()) {
        if t.arrivals == before[i] && !held[i] && t.total() < 20_000.0 {
            let all: Vec<String> = g
                .trains
                .iter()
                .map(|t| format!("\n   owner {} strict {} held at {:.0}: {}", t.owner, t.strict, t.block_limit, describe(&g, t)))
                .collect();
            return Err(format!(
                "seed {seed}: train {i} never arrives: {}\nall trains, routing {}{}",
                describe(&g, t),
                g.routing,
                all.concat()
            ));
        }
    }
    let stuck = g.trains.iter().zip(&before).filter(|(t, b)| t.arrivals == **b).count();
    if stuck > 0 {
        eprintln!("seed {seed}: {stuck} of {} trains wait for good, routing {}", g.trains.len(), g.routing);
        for (i, t) in g.trains.iter().enumerate() {
            eprintln!("   {i} owner {} strict {} held at {:.0}: {}", t.owner, t.strict, t.block_limit, describe(&g, t));
        }
    }
    Ok(done)
}

#[test]
#[ignore = "needs the original game"]
fn random_play_keeps_track_and_trains_whole() {
    let install = crate::world::install_dir();
    if !install.exists() {
        return;
    }
    let asked = std::env::var("SMR_FUZZ").unwrap_or_else(|_| "6,120".into());
    let (seeds, moves) = asked.split_once(',').map(|(a, b)| (a.parse::<u64>().unwrap(), b.parse().unwrap())).unwrap();
    let world = World::load_scenario(&install, &std::env::var("SMR_FUZZ_MAP").unwrap_or_else(|_| "US_East".into())).unwrap();
    let mut bad = Vec::new();
    // (by our rules for trains; the tests below go by the original's)
    let _smart = crate::ways::Smart::on();
    let only = std::env::var("SMR_FUZZ_ONLY").ok().and_then(|x| x.parse::<u64>().ok());
    for seed in (1..=seeds).filter(|&s| only.is_none_or(|o| o == s)) {
        let w = world.clone();
        match std::panic::catch_unwind(move || play(w, seed, moves)) {
            Ok(Ok(done)) => eprintln!("seed {seed}: {done:?}"),
            Ok(Err(e)) => bad.push(e),
            Err(_) => bad.push(format!("seed {seed}: panic")),
        }
    }
    assert!(bad.is_empty(), "{} of {seeds} failed\n{}", bad.len(), bad.join("\n\n"));
}

/// A train that had turned at its stop, was given another route there and dropped cars turned
/// back as if it still stood on the platform, and ended up before the start of its route.
#[test]
#[ignore = "needs the original game"]
fn a_route_changed_at_a_stop_keeps_the_train_on_it() {
    let install = crate::world::install_dir();
    if !install.exists() {
        return;
    }
    let world = World::load_scenario(&install, "US_Northwest").unwrap();
    play(world, 12, 160).unwrap();
}

/// The times reckoned are those of the pieces they are written to, also when a train takes a plan
/// by which it stands at its stop already, and when it is so long that it stands past the next one.
#[test]
#[ignore = "needs the original game"]
fn the_times_of_a_plan_are_those_of_its_way() {
    let install = crate::world::install_dir();
    if !install.exists() {
        return;
    }
    let world = World::load_scenario(&install, "US_East").unwrap();
    let _smart = crate::ways::Smart::on();
    for seed in [17, 80] {
        play(world.clone(), seed, 160).unwrap();
    }
}

/// Deleting track behind a train with no way on cut off its way back: it shuttled on the stub
/// and "arrived" at a station that was not there.
#[test]
#[ignore = "needs the original game"]
fn deleting_track_leaves_a_train_its_way_back() {
    let install = crate::world::install_dir();
    if !install.exists() {
        return;
    }
    let world = World::load_scenario(&install, "Multiplayer_07").unwrap();
    play(world, 35, 240).unwrap();
}
