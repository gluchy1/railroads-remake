//! Headless health check: `cargo run --release --bin smr-check` plays every scenario with
//! three rivals and reports broken invariants, step time and save/load differences.
//! `smr-check <save.json | report folder> ...` checks saved games the same way.
//! Options: `--ticks N` (default 12000, 4 per game second), `--map <folder>`, `--ai N`
//! (rivals, default 3), `--size N` (map size 0..=2), `--files` (do not play: look for the files
//! its lists name), `--save <folder>` (each game as it stands after those ticks: two versions of
//! the program must write the same), `--flow` (how well the trains get about: a line for each
//! railroad and one for all), `--why` (the same, and what the trains waited for), `--rivals` (how
//! the rivals do, every ten years), `--original` (trains and rivals by the original's rules),
//! `--rules FILE` (the rules of a game as its window keeps them, or the name of some that come with
//! the game).
//!
//! `--brains 0,1` sets the rivals against each other instead: each goes by the next number of the
//! list, over and over. `--seeds A..B` (default 1..20, on each map), `--swap` (each seed again with the
//! neighbours' seats changed), `--difficulty N` (default 2, Financier), `--ai N` (default 4), `--years N`
//! (default 50), `--csv FILE` (a row for each rival; the same command writes the same file) and
//! `--jobs N` (games side by side; with 1 the times tell most).
//!
//! `--provoke NAME,NAME` or `--provoke all` plays a player who provokes the rivals, once from the years 5,
//! 15 and 30 of each seed (default 1..10, each on the next map), and tells what they do about it, with the
//! same options; `--provoke honest` looks whether they know what the news does not say.

#[path = "smr-check/cup.rs"]
mod cup;
#[path = "smr-check/poke.rs"]
mod poke;

use smr_game::game::Game;
use smr_game::health;
use smr_game::landscape::Layout;
use smr_game::rules::{self, Rules};
use smr_game::world::{self, World};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

const EVERY: u64 = 100;

/// How the trains of a railroad got about: steps of each kind, stops reached, the way there
/// against the straight line, and what was earned.
#[derive(Clone, Default)]
struct Flow {
    steps: u64,
    /// Held by the blocks, and giving up on them (ready to run through others).
    held: u64,
    shut: u64,
    /// Waits of more than 300 ticks, and the longest.
    long: u64,
    longest: u32,
    lenient: u64,
    /// Pairs of trains on the same bit of track.
    through: u64,
    legs: u64,
    way: f64,
    straight: f64,
    earned: i64,
}

impl Flow {
    fn add(&mut self, o: &Flow) {
        self.steps += o.steps;
        self.held += o.held;
        self.shut += o.shut;
        self.long += o.long;
        self.longest = self.longest.max(o.longest);
        self.lenient += o.lenient;
        self.through += o.through;
        self.legs += o.legs;
        self.way += o.way;
        self.straight += o.straight;
        self.earned += o.earned;
    }

    fn line(&self, ticks: u64) -> String {
        let pct = |n: u64| 100.0 * n as f64 / self.steps.max(1) as f64;
        let trains = self.steps as f64 / ticks.max(1) as f64;
        format!(
            "trains {trains:>5.1}  held {:>4.1}% + {:>4.1}%  given up {:>4.1}%  through each other {:>4.1}%  legs {:>5}  a train a year {:>5.2}  way/straight {:.2}  earned {:>10}  a train a year {:>7.0}  waits over 300 ticks {}, longest {}",
            pct(self.held),
            pct(self.shut),
            pct(self.lenient),
            pct(self.through),
            self.legs,
            self.legs as f64 * 192.0 / self.steps.max(1) as f64,
            self.way / self.straight.max(1.0),
            self.earned,
            self.earned as f64 * 192.0 / self.steps.max(1) as f64,
            self.long,
            self.longest,
        )
    }
}

/// How the rivals stand: stations and the places they are at, trains, what they are worth all
/// together and the poorest of them, the cash, and what they took and paid in the last two years.
fn standing(g: &Game, name: &str) -> String {
    let rivals: Vec<usize> = (0..g.players.len()).filter(|&p| g.players[p].ai && !g.players[p].out).collect();
    let mine = |o: usize| rivals.contains(&o);
    let worth: Vec<i64> = rivals.iter().map(|&p| g.net_worth(p)).collect();
    let mut places: Vec<String> = g.net.stations.iter().filter(|s| mine(s.owner)).map(|s| format!("{:?}", s.serves)).collect();
    places.sort();
    places.dedup();
    let sum = |k: usize| rivals.iter().map(|&p| g.players[p].last_row[k]).sum::<i64>();
    format!(
        "  rivals {name} year {} on {} stations {} places {} of {} trains {} worth {} least {} cash {} took {} paid {}",
        g.ticks / 192,
        rivals.len(),
        g.net.stations.iter().filter(|s| mine(s.owner)).count(),
        places.len(),
        g.producers.len(),
        g.trains.iter().filter(|t| mine(t.owner)).count(),
        worth.iter().sum::<i64>(),
        worth.iter().min().unwrap_or(&0),
        rivals.iter().map(|&p| g.players[p].cash).sum::<i64>(),
        sum(0),
        sum(1),
    )
}

/// What the rivals still there took and paid for since the start, line by line, and how their
/// trains did in the last two years.
fn accounts(g: &Game, name: &str) -> String {
    let rivals: Vec<usize> = (0..g.players.len()).filter(|&p| g.players[p].ai && !g.players[p].out).collect();
    let mut sums = std::collections::BTreeMap::<&str, i64>::new();
    for (line, x) in rivals.iter().flat_map(|&p| &g.players[p].lifetime) {
        *sums.entry(line).or_default() += x;
    }
    let lines: Vec<String> = sums.iter().map(|(line, x)| format!("{line}={x}")).collect();
    let slot = g.calendar.slot();
    let mut trains: Vec<i64> = g
        .trains
        .iter()
        .filter(|t| rivals.contains(&t.owner) && t.counter >= 384)
        .map(|t| t.stats.last_months(slot, 24))
        .map(|(r, m)| r - m)
        .collect();
    trains.sort_unstable();
    let at = |k: usize| trains.get((trains.len() * k / 4).min(trains.len().saturating_sub(1))).copied().unwrap_or(0);
    let bad = trains.iter().filter(|&&x| x < 0).count();
    format!("  books {name}: {} | trains {} losing {bad} quarters {} {} {}", lines.join("; "), trains.len(), at(1), at(2), at(3))
}

/// Watches the trains of a game step by step.
#[derive(Default)]
struct Watch {
    why: bool,
    /// Ticks each train waited, and for what.
    waits: std::collections::HashMap<String, u32>,
    flows: Vec<Flow>,
    /// By the train's number: stops reached, earned, and moved since the last stop.
    seen: std::collections::HashMap<usize, (u32, i64, f64)>,
}

impl Watch {
    fn look(&mut self, g: &mut Game) {
        self.flows.resize(g.players.len(), Flow::default());
        let spans: Vec<_> = g.trains.iter().map(|t| t.spans(&g.net)).collect();
        for (i, t) in g.trains.iter().enumerate() {
            let f = &mut self.flows[t.owner];
            let s = self.seen.entry(t.id).or_insert((t.arrivals, t.earned, 0.0));
            f.steps += 1;
            f.held += (t.state == smr_game::train::TrainState::Running && t.dist >= t.block_limit && t.block_limit <= t.limit) as u64;
            f.shut += t.table.shut as u64;
            f.lenient += (!t.strict) as u64;
            f.long += (t.stuck == 300) as u64;
            f.longest = f.longest.max(t.stuck);
            if self.why
                && (t.table.shut || t.state == smr_game::train::TrainState::Running && t.dist >= t.block_limit && t.block_limit <= t.limit)
            {
                *self.waits.entry(format!("{i} -> {} {}", t.stations[1], g.waits_for(i))).or_insert(0) += 1;
            }
            if self.why && t.strict && (t.stuck == 150 && !t.table.hope || t.stuck == 200 || t.stuck == 900) {
                println!("{} {}", g.ticks, g.explain(i, 2));
            }
            f.earned += t.earned - s.1;
            s.1 = t.earned;
            s.2 += t.moved as f64;
            if t.arrivals != s.0 {
                let [a, b] = t.stations.map(|x| g.station_xyz(x));
                f.legs += 1;
                f.way += s.2;
                f.straight += (a[0] - b[0]).hypot(a[1] - b[1]) as f64;
                (s.0, s.2) = (t.arrivals, 0.0);
            }
            for (j, o) in g.trains.iter().enumerate().skip(i + 1) {
                if o.owner == t.owner && spans[i].iter().any(|&(p, a, b)| spans[j].iter().any(|&(q, c, d)| p == q && a < d && c < b)) {
                    f.through += 1;
                }
            }
        }
    }
}

/// Run `ticks` steps; returns the first problems found and the average and worst step in ms.
fn run(game: &mut Game, ticks: u64, mut watch: Option<&mut Watch>, mut each: impl FnMut(&Game)) -> (Vec<String>, f64, f64) {
    let (mut found, mut sum, mut worst): (Vec<String>, f64, f64) = (Vec::new(), 0.0, 0.0);
    for k in 0..=ticks {
        if (k % EVERY == 0 || k == ticks) && found.is_empty() {
            found = health::check(game).into_iter().map(|p| format!("tick {}: {}", game.ticks, p.what)).collect();
        }
        if k < ticks {
            let t = Instant::now();
            game.step();
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            sum += ms;
            worst = worst.max(ms);
            if let Some(w) = &mut watch {
                w.look(game);
            }
            each(game);
        }
    }
    (found, sum / ticks.max(1) as f64, worst)
}

/// A saved and loaded game must go on exactly as the one in memory.
fn same_after_load(game: &mut Game, land: World) -> Result<(), String> {
    static SAVES: AtomicUsize = AtomicUsize::new(0);
    // one file per check: maps run side by side
    let path = std::env::temp_dir().join(format!("smr-check-{}-{}.json", std::process::id(), SAVES.fetch_add(1, Ordering::Relaxed)));
    game.save_game(&path).map_err(|e| format!("save: {e:#}"))?;
    let loaded = Game::load_game(land, &path).map_err(|e| format!("load: {e:#}"));
    let _ = std::fs::remove_file(&path);
    let mut other = loaded?;
    // a loaded game measures the shore anew, on the ground as it has become
    game.world.shore.clone_from(&other.world.shore);
    game.begin_as_loaded();
    for k in 0..800 {
        let cash = |g: &Game| g.players.iter().map(|p| p.cash).collect::<Vec<_>>();
        let trains = |g: &Game| g.trains.iter().map(|t| (t.dist, t.route().to_vec())).collect::<Vec<_>>();
        if cash(game) != cash(&other) || trains(game) != trains(&other) {
            return Err(format!("the loaded game differs {k} ticks on"));
        }
        game.step();
        other.step();
    }
    Ok(())
}

/// What is asked of each game played.
#[derive(Clone, Copy)]
struct Ask<'a> {
    ticks: u64,
    keep: Option<&'a Path>,
    flow: bool,
    why: bool,
    rivals: bool,
    /// The trains find their way as in the original.
    original: bool,
    rules: Option<&'a Rules>,
}

fn report(name: &str, game: &mut Game, land: World, ask: Ask) -> bool {
    let Ask { ticks, keep, flow, .. } = ask;
    let mut watch = (flow || ask.why).then(|| Watch { why: ask.why, ..Watch::default() });
    let mut stands = Vec::new();
    let (mut problems, avg, worst) = run(game, ticks, watch.as_mut(), |g| {
        if ask.rivals && g.ticks % 1920 == 0 {
            stands.push(standing(g, name));
        }
    });
    if let Some(dir) = keep {
        let file = Path::new(name).file_stem().unwrap_or_default().to_string_lossy().into_owned() + ".json";
        if let Err(e) = game.save_game(&dir.join(file)) {
            problems.push(format!("save: {e:#}"));
        }
    }
    if ask.rivals {
        stands.push(accounts(game, name));
        for i in (0..game.trains.len()).filter(|&i| game.trains[i].owner > 0 && game.trains[i].counter > 700) {
            let ([income, upkeep, rounds, took, paid], what) = game.train_outlook(i);
            let t = &game.trains[i];
            stands.push(format!(
                "  train {name} {} {} stops {} says {income:.0} {upkeep:.0} rounds {rounds:.2} did {took:.0} {paid:.0} {what}",
                t.owner,
                t.engine.name,
                t.stops.len()
            ));
        }
    }
    let waiting = health::stuck(game);
    if let Err(e) = same_after_load(game, land) {
        problems.push(e);
    }
    // three game years without one train: the rivals are stuck
    if game.trains.is_empty() && game.players.len() > 1 && ticks >= 12000 {
        problems.push("no rival runs a train".into());
    }
    let mut text = format!(
        "{} {name:<34} trains {:>3}  track {:>4}  step {avg:.2} ms (worst {worst:.0})  waiting {}",
        if problems.is_empty() { "OK  " } else { "FAIL" },
        game.trains.len(),
        game.net.pieces.len(),
        waiting.len(),
    );
    for p in problems.iter().take(5) {
        text += &format!("\n       {p}");
    }
    for p in waiting.iter().take(3) {
        text += &format!("\n       (waiting) {}", p.what);
    }
    if ask.rivals {
        for r in &stands {
            text += &format!("\n{r}");
        }
    }
    if let Some(w) = watch {
        let mut waits: Vec<_> = w.waits.iter().collect();
        waits.sort_by_key(|x| std::cmp::Reverse(*x.1));
        for (what, n) in waits.into_iter().take(40) {
            println!("  waited {n:>5} {what}");
        }
        let mut all = Flow::default();
        for (p, f) in w.flows.iter().enumerate().filter(|f| f.1.steps > 0) {
            text += &format!("\n       railroad {p}: {}", f.line(ticks));
            all.add(f);
        }
        text += &format!("\n  flow {name}: {}", all.line(ticks));
    }
    println!("{text}");
    problems.is_empty()
}

/// What stands for the install on that map: a player's map is unpacked first.
fn place(install: &Path, folder: &str) -> Result<PathBuf, String> {
    smr_game::maps::open(install, folder, &Default::default()).map_err(|e| format!("{e:#}"))
}

fn saved(install: &Path, path: &Path, ask: Ask) -> Result<bool, String> {
    smr_game::ways::set_smart(!ask.original);
    let path = if path.is_dir() { path.join("save.json") } else { path.to_path_buf() };
    let (folder, layout) = Game::saved_map(install, &path).map_err(|e| format!("{}: {e:#}", path.display()))?;
    let install = &place(install, &folder)?;
    let land = World::load_layout(install, &folder, layout).map_err(|e| format!("{e:#}"))?;
    let mut game = Game::load_game(land.clone(), &path).map_err(|e| format!("{e:#}"))?;
    if let Some(r) = ask.rules {
        game.set_rules(r.clone());
    }
    Ok(report(&path.display().to_string(), &mut game, land, ask))
}

fn fresh(install: &Path, folder: &str, rivals: usize, size: u8, ask: Ask) -> Result<bool, String> {
    smr_game::ways::set_smart(!ask.original);
    let layout = Layout { size, ..Layout::default() };
    let install = &place(install, folder)?;
    let t = Instant::now();
    let land = World::load_layout(install, folder, layout).map_err(|e| format!("{e:#}"))?;
    let load = t.elapsed().as_secs_f64();
    let mut game = Game::new(land.clone());
    if let Some(r) = ask.rules {
        game.set_rules(r.clone());
    }
    game.add_ai(rivals);
    game.rng = 7;
    game.start_cities(None);
    let homeless = (0..game.players.len()).filter(|&p| game.net.stations.iter().all(|s| s.owner != p)).count();
    let cities = game.world.cities.len();
    let ok = report(folder, &mut game, land, ask);
    let active = (1..game.players.len()).filter(|&p| game.trains.iter().any(|t| t.owner == p)).count();
    let out = game.players.iter().filter(|p| p.out).count();
    println!(
        "       {folder}: load {load:.1} s, {cities} cities, {} rivals, {active} with trains, {out} taken over, {homeless} without a start",
        game.players.len() - 1
    );
    Ok(ok)
}

/// Whether everything the map's lists name is there.
fn whole(install: &Path, folder: &str) -> Result<bool, String> {
    let install = &place(install, folder)?;
    let land = World::load_scenario(install, folder).map_err(|e| format!("{e:#}"))?;
    let faults = smr_game::missing::check(install, &land).map_err(|e| format!("{e:#}"))?;
    println!(
        "{} {folder}{}",
        if faults.is_empty() { "OK  " } else { "FAIL" },
        faults.iter().map(|f| format!("\n       {f}")).collect::<String>()
    );
    Ok(faults.is_empty())
}

/// Plays all games of a cup, writes their rows in order as they come in, and says how it went.
fn contest(install: &Path, maps: &[String], cup: &cup::Cup, csv: Option<&Path>, jobs: usize, ask: Ask) -> Result<(), String> {
    use std::io::Write;
    use std::sync::Mutex;
    let games: Vec<(&String, u32, bool)> = maps
        .iter()
        .flat_map(|m| cup.seeds().flat_map(move |s| [false, true].into_iter().take(1 + usize::from(cup.swap)).map(move |w| (m, s, w))))
        .collect();
    let mut file = csv.map(std::fs::File::create).transpose().map_err(|e| format!("the rows: {e}"))?;
    if let Some(f) = &mut file {
        writeln!(f, "{}", cup::head()).map_err(|e| format!("the rows: {e}"))?;
    }
    // what has come in, how much of it is written, and the times
    let done = Mutex::new((vec![None; games.len()], 0, file, Vec::new()));
    let (next, failed) = (AtomicUsize::new(0), Mutex::new(None));
    std::thread::scope(|scope| {
        for _ in 0..jobs.clamp(1, games.len().max(1)) {
            scope.spawn(|| {
                smr_game::ways::set_smart(!ask.original);
                let mut land: Option<(&String, World)> = None;
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(map, seed, swapped)) = games.get(k) else { return };
                    if land.as_ref().is_none_or(|l| l.0 != map) {
                        let read = place(install, map).and_then(|at| {
                            World::load_layout(&at, map, Layout { size: cup.size, ..Layout::default() }).map_err(|e| format!("{e:#}"))
                        });
                        match read {
                            Ok(w) => land = Some((map, w)),
                            Err(e) => return *failed.lock().unwrap() = Some(format!("{map}: {e}")),
                        }
                    }
                    let Some((_, w)) = &land else { return };
                    let (rows, tally) = cup::play(w.clone(), map, seed, swapped, cup, ask.rules);
                    let mut all = done.lock().unwrap();
                    let (rows_of, written, file, times) = &mut *all;
                    times.extend(tally.times);
                    rows_of[k] = Some(rows);
                    while let Some(Some(rows)) = rows_of.get(*written) {
                        if let Some(f) = file {
                            let lines: String = rows.iter().map(|r| r.line(cup.level) + "\n").collect();
                            if let Err(e) = f.write_all(lines.as_bytes()) {
                                return *failed.lock().unwrap() = Some(format!("the rows: {e}"));
                            }
                        }
                        *written += 1;
                    }
                    eprintln!(
                        "{map} {seed}{}: {} of {}",
                        if swapped { " again" } else { "" },
                        rows_of.iter().flatten().count(),
                        games.len()
                    );
                }
            });
        }
    });
    if let Some(e) = failed.into_inner().unwrap() {
        return Err(e);
    }
    let (rows, _, _, mut times) = done.into_inner().unwrap();
    let rows: Vec<cup::Row> = rows.into_iter().flatten().flatten().collect();
    println!("{}", cup::told(&rows, &mut times));
    Ok(())
}

/// The player provokes the rivals: games from the seeds, each on the next map.
fn provoke(install: &Path, maps: &[String], seeds: [u32; 2], ask: &poke::Ask, csv: Option<&Path>, jobs: usize) -> Result<bool, String> {
    use std::sync::Mutex;
    let all: Vec<u32> = (seeds[0]..=seeds[1]).collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![None; all.len()]));
    let honest = ask.what.iter().any(|w| w == "honest");
    if let Some(w) = ask.what.iter().find(|w| !matches!(w.as_str(), "all" | "honest") && !poke::names().contains(&w.as_str())) {
        return Err(format!("no move {w}: there are {}", poke::names().join(", ")));
    }
    std::thread::scope(|scope| {
        for _ in 0..jobs.clamp(1, all.len()) {
            scope.spawn(|| {
                smr_game::ways::set_smart(true);
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&seed) = all.get(k) else { return };
                    let map = &maps[k % maps.len()];
                    let file = std::env::temp_dir().join(format!("smr-check-{}-p{k}.json", std::process::id()));
                    let land =
                        place(install, map).and_then(|at| World::load_layout(&at, map, Layout::default()).map_err(|e| format!("{e:#}")));
                    let got = land.and_then(|land| match honest {
                        true => poke::honest(&land, seed, ask, &file).map(|h| (Vec::new(), h)),
                        false => poke::play(&land, map, seed, ask, &file).map(|r| (r, Vec::new())),
                    });
                    eprintln!("{map} {seed}");
                    done.lock().unwrap()[k] = Some(got.map_err(|e| format!("{map} {seed}: {e}")));
                }
            });
        }
    });
    let mut rows = Vec::new();
    let mut same = Vec::new();
    for got in done.into_inner().unwrap().into_iter().flatten() {
        let (r, h) = got?;
        rows.extend(r);
        same.extend(h);
    }
    if honest {
        let good = same.iter().filter(|x| x.is_none()).count();
        println!("{good} of {} saves the same until the prices parted {:?}", same.len(), same.iter().flatten().collect::<Vec<_>>());
        return Ok(good == same.len());
    }
    if let Some(file) = csv {
        let lines: String = std::iter::once(poke::head().to_string()).chain(rows.iter().map(|r| r.line())).map(|l| l + "\n").collect();
        std::fs::write(file, lines).map_err(|e| format!("the rows: {e}"))?;
    }
    print!("{}", poke::told(&rows, ask.brains));
    Ok(true)
}

fn main() {
    // as the game runs
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut ticks, mut map, mut keep, mut saves) = (12_000, None, None, Vec::new());
    let (mut rivals, mut size, mut files, mut flow, mut stand, mut original) = (3, 0, false, false, false, false);
    let (mut why, mut by) = (false, None);
    let (mut brains, mut seeds, mut swap, mut csv) = (None, [1, 20], false, None);
    let (mut level, mut years, mut beside) = (2, 50, std::thread::available_parallelism().map_or(4, |n| n.get()));
    let (mut seats, mut pokes, mut given) = (4, None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--files" => files = true,
            "--flow" => flow = true,
            "--why" => why = true,
            "--rivals" => stand = true,
            "--original" => original = true,
            "--rules" => by = it.next().cloned(),
            "--ticks" => ticks = it.next().and_then(|v| v.parse().ok()).unwrap_or(ticks),
            "--map" => map = it.next().cloned(),
            "--ai" => {
                rivals = it.next().and_then(|v| v.parse().ok()).unwrap_or(rivals);
                seats = rivals;
            }
            "--brains" => brains = it.next().map(|v| v.split(',').filter_map(|b| b.parse().ok()).collect::<Vec<u32>>()),
            "--provoke" => pokes = it.next().map(|v| v.split(',').map(String::from).collect::<Vec<_>>()),
            "--seed" | "--seeds" => {
                seeds = it.next().and_then(|v| cup::span(v)).unwrap_or(seeds);
                given = true;
            }
            "--swap" => swap = true,
            "--csv" => csv = it.next().map(PathBuf::from),
            "--difficulty" => level = it.next().and_then(|v| v.parse().ok()).unwrap_or(level),
            "--years" => years = it.next().and_then(|v| v.parse().ok()).unwrap_or(years),
            "--jobs" => beside = it.next().and_then(|v| v.parse().ok()).unwrap_or(beside),
            "--size" => size = it.next().and_then(|v| v.parse().ok()).unwrap_or(size),
            "--game-dir" => _ = it.next(),
            "--save" => keep = it.next().map(PathBuf::from),
            _ => saves.push(PathBuf::from(a)),
        }
    }
    let install = smr_game::locate::game_dir().unwrap_or_else(|lost| {
        eprintln!("{lost}\nName its folder in SMR_GAME_DIR or with --game-dir.");
        std::process::exit(2)
    });
    while smr_game::installers::begin(&install) {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    smr_game::installers::trouble().iter().for_each(|why| println!("FAIL {why}"));
    let jobs: Vec<(String, Option<PathBuf>)> = if saves.is_empty() {
        let maps = map.map_or_else(|| world::scenarios(&install).into_iter().map(|s| s.0).collect(), |m| vec![m]);
        maps.into_iter().map(|m| (m, None)).collect()
    } else {
        saves.into_iter().map(|s| (s.display().to_string(), Some(s))).collect()
    };
    if jobs.is_empty() {
        println!("No scenarios in {}", install.display());
        std::process::exit(2);
    }
    let by = by.map(|name| match rules::ready().into_iter().find(|r| r.0 == name) {
        Some(r) => r.1,
        None => Rules::read(Path::new(&name)).unwrap_or_else(|e| {
            println!("{name}: {e:#}");
            std::process::exit(2)
        }),
    });
    let ask = Ask { ticks, keep: keep.as_deref(), flow, why, rivals: stand, original, rules: by.as_ref() };
    if let Some(what) = pokes {
        let maps: Vec<String> = jobs.into_iter().map(|j| j.0).filter(|m| m != "Tutorial").collect();
        let ask = poke::Ask { what: &what, years: &[5, 15, 30], brains: &brains.unwrap_or(vec![0]), level, rivals: seats };
        let ok = provoke(&install, &maps, if given { seeds } else { [1, 10] }, &ask, csv.as_deref(), beside);
        if let Err(e) = &ok {
            println!("FAIL {e}");
        }
        std::process::exit(i32::from(ok != Ok(true)));
    }
    if let Some(brains) = brains {
        let maps: Vec<String> = jobs.into_iter().map(|j| j.0).filter(|m| m != "Tutorial").collect();
        let cup = cup::Cup { seeds, level, brains, rivals: seats, size, swap, ticks: years * cup::YEAR };
        if let Err(e) = contest(&install, &maps, &cup, csv.as_deref(), beside, ask) {
            println!("FAIL {e}");
            std::process::exit(1);
        }
        return;
    }
    // every map is its own game: play them side by side
    let (next, failed) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(jobs.len());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some((name, save)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let job = || match save {
                        Some(s) => saved(&install, s, ask),
                        None if files => whole(&install, name),
                        None => fresh(&install, name, rivals, size, ask),
                    };
                    let ok = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)) {
                        Ok(Ok(ok)) => ok,
                        Ok(Err(e)) => {
                            println!("FAIL {name}: {e}");
                            false
                        }
                        Err(_) => {
                            println!("FAIL {name}: panic");
                            false
                        }
                    };
                    failed.fetch_add(!ok as usize, Ordering::Relaxed);
                }
            });
        }
    });
    let failed = failed.into_inner();
    println!("{}", if failed == 0 { "all good".to_string() } else { format!("{failed} failed") });
    std::process::exit((failed > 0) as i32);
}
