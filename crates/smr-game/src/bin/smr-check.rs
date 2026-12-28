//! Headless health check: `cargo run --release --bin smr-check` plays every scenario with
//! three rivals and reports broken invariants, step time and save/load differences.
//! `smr-check <save.json | report folder> ...` checks saved games the same way.
//! Options: `--ticks N` (default 12000, 4 per game second), `--map <folder>`, `--save <folder>`
//! (each game as it stands after those ticks: two versions of the program must write the same).

use smr_game::game::Game;
use smr_game::health;
use smr_game::world::{self, World};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

const EVERY: u64 = 100;

/// Run `ticks` steps; returns the first problems found and the average and worst step in ms.
fn run(game: &mut Game, ticks: u64) -> (Vec<String>, f64, f64) {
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

fn report(name: &str, game: &mut Game, land: World, ticks: u64, keep: Option<&Path>) -> bool {
    let (mut problems, avg, worst) = run(game, ticks);
    if let Some(dir) = keep {
        let file = Path::new(name).file_stem().unwrap_or_default().to_string_lossy().into_owned() + ".json";
        if let Err(e) = game.save_game(&dir.join(file)) {
            problems.push(format!("save: {e:#}"));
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
    println!("{text}");
    problems.is_empty()
}

fn saved(install: &Path, path: &Path, ticks: u64, keep: Option<&Path>) -> Result<bool, String> {
    let path = if path.is_dir() { path.join("save.json") } else { path.to_path_buf() };
    let (scenario, layout) = Game::saved_map(&path).map_err(|e| format!("{}: {e:#}", path.display()))?;
    // the save names the map; the folder is the scenario with that name
    let folder =
        world::scenarios(install).into_iter().find(|(f, n)| *n == scenario || *f == scenario).map(|x| x.0).ok_or("unknown scenario")?;
    let land = World::load_layout(install, &folder, layout).map_err(|e| format!("{e:#}"))?;
    let mut game = Game::load_game(land.clone(), &path).map_err(|e| format!("{e:#}"))?;
    Ok(report(&path.display().to_string(), &mut game, land, ticks, keep))
}

fn fresh(install: &Path, folder: &str, ticks: u64, keep: Option<&Path>) -> Result<bool, String> {
    let land = World::load_scenario(install, folder).map_err(|e| format!("{e:#}"))?;
    let mut game = Game::new(land.clone());
    game.add_ai(3);
    game.rng = 7;
    game.start_cities(None);
    Ok(report(folder, &mut game, land, ticks, keep))
}

fn main() {
    // as the game runs
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut ticks, mut map, mut keep, mut saves) = (12_000, None, None, Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--ticks" => ticks = it.next().and_then(|v| v.parse().ok()).unwrap_or(ticks),
            "--map" => map = it.next().cloned(),
            "--game-dir" => _ = it.next(),
            "--save" => keep = it.next().map(PathBuf::from),
            _ => saves.push(PathBuf::from(a)),
        }
    }
    let install = smr_game::locate::game_dir().unwrap_or_else(|lost| {
        eprintln!("{lost}\nName its folder in SMR_GAME_DIR or with --game-dir.");
        std::process::exit(2)
    });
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
    // every map is its own game: play them side by side
    let (next, failed) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(jobs.len());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some((name, save)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let job = || match save {
                        Some(s) => saved(&install, s, ticks, keep.as_deref()),
                        None => fresh(&install, name, ticks, keep.as_deref()),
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
