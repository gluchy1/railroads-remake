//! The map in Scenario Setup: the picture that comes with the scenario or, of any other layout, one
//! drawn like it from straight above, with the dots of the routing screen for its cities.

use crate::ui::{self, Face};
use crate::{routeui, tips};
use macroquad::prelude::*;
use smr_game::assets::Assets;
use smr_game::crew::go_on;
use smr_game::fields::Fields;
use smr_game::landscape::Layout;
use smr_game::network::Network;
use smr_game::render_model::{InstGroup, Instanced, ModelCache, lights};
use smr_game::scene3d::{Plan, Terrain3d, widest};
use smr_game::towns::Towns;
use smr_game::world::World;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Condvar, LazyLock, Mutex, PoisonError};
use std::time::Instant;

/// Pixels along the picture, two for each it is shown with at the usual size of the window.
const SIDE: u32 = 1034;
/// Seconds of a frame that may go into it. Where the rest of a frame takes longer it is as much as that,
/// up to the second number: with a slow card the picture would be minutes away.
const SHARE: [f32; 2] = [0.008, 0.1];
/// The least level of a city with a large dot.
const LARGE: u32 = 2;

/// The authored picture only describes the fixed scenario at its original size.
pub fn artwork<T>(layout: Layout, thumb: Option<T>) -> Option<T> {
    thumb.filter(|_| layout.size == 0 && !layout.land && !layout.cities && !layout.manhattan && !layout.regional)
}

// Use the same north-up projection as the HUD minimap.
fn project([x, y]: [f32; 2], half: f32) -> Vec2 {
    (vec2(x, -y) / half + Vec2::ONE) * 0.5
}

/// Where the cities are in the picture, and their names.
fn cities(world: &World) -> Vec<(Vec2, String)> {
    world.cities.iter().map(|c| (project(c.pos, world.map_half()), c.name.clone())).collect()
}

fn hovered(cities: &[(Vec2, String)], r: Rect, mouse: Vec2) -> Option<usize> {
    if !r.contains(mouse) {
        return None;
    }
    cities
        .iter()
        .enumerate()
        .map(|(i, (p, _))| (i, (r.point() + *p * r.size()).distance_squared(mouse)))
        .filter(|(_, d)| *d <= 10. * 10.)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

struct Picture {
    land: RenderTarget,
    cities: Vec<(Vec2, String)>,
    large: Vec<bool>,
}

impl Picture {
    fn draw(&self, tex: &mut ui::UiTex, r: Rect, mouse: Vec2) {
        let params = DrawTextureParams { dest_size: Some(r.size()), flip_y: true, ..Default::default() };
        draw_texture_ex(&self.land.texture, r.x, r.y, WHITE, params);
        let over = hovered(&self.cities, r, mouse);
        // the large ones over the small ones, that pointed at over all
        let mut order: Vec<usize> = (0..self.cities.len()).collect();
        order.sort_by_key(|&i| (over == Some(i), self.large[i]));
        for i in order {
            let (p, name) = &self.cities[i];
            let p = r.point() + *p * r.size();
            let size = if self.large[i] { 32. } else { 24. };
            // whole at the edge of the map too
            let p = p.clamp(r.point() + size * 0.5, r.point() + r.size() - size * 0.5);
            routeui::draw_dot(tex, p, size, 1, over == Some(i));
            if over == Some(i) {
                tips::over(Rect::new(p.x - size * 0.5, p.y - size * 0.5, size, size), mouse, tips::city(name));
            }
        }
    }
}

/// What the light and the models are read from: the place of the scenario and its light cube map.
type Source = (PathBuf, String);

/// All of a picture that is worked out beside the menu.
struct Survey {
    world: World,
    net: Network,
    land: Plan,
    houses: Vec<InstGroup>,
    /// None where those at hand will do.
    models: Option<(Source, Assets, [Vec<u8>; 3])>,
}

/// A picture asked for, and whom to tell.
struct Wish {
    install: PathBuf,
    key: Key,
    at_hand: Option<Source>,
    /// How wide a texture the card takes.
    widest: usize,
    stop: Arc<AtomicBool>,
    tell: Sender<anyhow::Result<Survey>>,
}

/// Where the newest wish lies until the worker takes it up; one that was still there is forgotten.
#[derive(Default)]
struct Desk {
    next: Mutex<Option<Wish>>,
    bell: Condvar,
}

impl Desk {
    fn put(&self, wish: Wish) {
        *self.next.lock().unwrap_or_else(PoisonError::into_inner) = Some(wish);
        self.bell.notify_one();
    }

    fn take(&self) -> Wish {
        let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            match next.take() {
                Some(wish) if !wish.stop.load(Relaxed) => return wish,
                Some(_) => {}
                None => next = self.bell.wait(next).unwrap_or_else(PoisonError::into_inner),
            }
        }
    }
}

/// One thread for all pictures: only one map at a time is worked out and kept in memory.
static DESK: LazyLock<Desk> = LazyLock::new(|| {
    let work = || {
        loop {
            let wish = DESK.take();
            let made = catch_unwind(AssertUnwindSafe(|| survey(&wish))).unwrap_or_else(|_| Err(anyhow::anyhow!("preview worker stopped")));
            // (nobody listens any more if it was not wanted)
            let _ = wish.tell.send(made);
        }
    };
    std::thread::Builder::new().name("preview".into()).spawn(work).expect("preview worker");
    Desk::default()
});

fn survey(wish: &Wish) -> anyhow::Result<Survey> {
    let Wish { install, key: (folder, layout), at_hand, widest, stop, .. } = wish;
    let mut world = World::load_until(install, folder, *layout, stop)?;
    go_on(stop)?;
    // the cities as a new game has them, with the ground they stand on
    let net = Network::default();
    let mut houses = Vec::new();
    match Towns::new(install, &world, &net) {
        Ok(mut towns) => {
            go_on(stop)?;
            towns.tick(&mut world, &net);
            houses = towns.groups(&world, false);
        }
        Err(e) => eprintln!("cities: {e:#}"),
    }
    go_on(stop)?;
    // every second sample of the ground is enough where there are more of them than pixels
    let step = if world.grid > SIDE as usize * 7 / 10 && world.grid % 2 == 1 { 2 } else { 1 };
    let land = Plan::new(&world, install, step, *widest, stop)?;
    let source = (install.clone(), world.cube_light.clone());
    let models = if at_hand.as_ref() == Some(&source) {
        None
    } else {
        go_on(stop)?;
        let assets = Assets::open(install)?;
        go_on(stop)?;
        let lights = lights(install, &world.cube_light)?;
        Some((source, assets, lights))
    };
    Ok(Survey { world, net, land, houses, models })
}

/// A picture on its way to the card, a little in every frame.
struct Making {
    survey: Survey,
    land: Option<Terrain3d>,
    houses: Vec<Instanced>,
}

/// The models of the houses, kept from one picture to the next.
struct Models {
    source: Source,
    assets: Assets,
    cache: ModelCache,
}

impl Making {
    /// The next step; the picture after the last.
    fn step(&mut self, install: &Path, models: &mut Option<Models>) -> anyhow::Result<Option<Picture>> {
        let s = &mut self.survey;
        let Some(land) = &mut self.land else {
            self.land = Some(Terrain3d::from_above(&s.world, install, &mut s.land)?);
            return Ok(None);
        };
        if land.lay(&mut s.land)? {
            return Ok(None);
        }
        if let Some((source, assets, lights)) = s.models.take() {
            *models = Some(Models { source, assets, cache: ModelCache::lit(&lights)? });
            return Ok(None);
        }
        if let (Some(group), Some(m)) = (s.houses.pop(), models) {
            self.houses.extend(m.cache.instanced(&m.assets, &[group]));
            return Ok(None);
        }
        let fields = Fields::new(install, &s.world, &s.net).map_err(|e| eprintln!("grain: {e:#}")).ok();
        let land = smr_game::passes::ground_picture(SIDE, s.world.map_half(), |view, eye| {
            land.draw_ground(view, eye);
            land.draw_plain_water(view);
            if let Some(f) = &fields {
                f.draw(view, -Vec3::Z, 0.0, None);
            }
            self.houses.iter().for_each(|h| h.draw(view, Some(eye)));
        });
        Ok(Some(Picture {
            land: smr_game::passes::kept(&land),
            cities: cities(&s.world),
            large: s.world.cities.iter().map(|c| c.level >= LARGE).collect(),
        }))
    }
}

type Key = (String, Layout);

enum Work {
    Beside(Receiver<anyhow::Result<Survey>>),
    Here(Box<Making>),
}

#[derive(Default)]
pub struct Preview {
    /// What is being made, and what tells it to stop.
    pending: Option<(Key, Arc<AtomicBool>, Work)>,
    /// When it was asked for, when its land was worked out, and when the last frame was done with it.
    times: Option<[Instant; 3]>,
    cache: Vec<(Key, Option<Picture>)>,
    /// What was shown last.
    last: Option<Key>,
    models: Option<Models>,
}

impl Drop for Preview {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Preview {
    /// Nothing that is not there yet is wanted any more.
    pub fn stop(&mut self) {
        if let Some((_, stop, _)) = self.pending.take() {
            stop.store(true, Relaxed);
        }
    }

    /// Go on with what is being made, for a small part of a frame.
    fn work(&mut self, install: &Path) {
        let Some((key, stop, mut work)) = self.pending.take() else { return };
        let began = Instant::now();
        let [asked, mut ready, before] = self.times.unwrap_or([began; 3]);
        let share = began.duration_since(before).as_secs_f32().clamp(SHARE[0], SHARE[1]);
        let done = loop {
            work = match work {
                Work::Beside(told) => match told.try_recv() {
                    Err(TryRecvError::Empty) => break Err(Work::Beside(told)),
                    Err(e) => break Ok(Err(e.into())),
                    Ok(Err(e)) => break Ok(Err(e)),
                    Ok(Ok(survey)) => {
                        ready = Instant::now();
                        Work::Here(Box::new(Making { survey, land: None, houses: Vec::new() }))
                    }
                },
                Work::Here(mut making) => match making.step(install, &mut self.models) {
                    Ok(Some(picture)) => break Ok(Ok(picture)),
                    Ok(None) => Work::Here(making),
                    Err(e) => break Ok(Err(e)),
                },
            };
            if began.elapsed().as_secs_f32() > share {
                break Err(work);
            }
        };
        self.times = Some([asked, ready, Instant::now()]);
        match done {
            Err(work) => self.pending = Some((key, stop, work)),
            Ok(made) => {
                let [land, all] = [ready, Instant::now()].map(|t| t.duration_since(asked).as_secs_f32());
                eprintln!("preview of {}: {all:.1} s, {land:.1} of them for its land", key.0);
                let picture = made.map_err(|e| eprintln!("Preview of {}: {e:#}", key.0)).ok();
                // Three sizes with both choices of city placement.
                if self.cache.len() == 6 {
                    self.cache.remove(0);
                }
                self.cache.push((key, picture));
            }
        }
    }

    /// The map of `layout` in `r`; until there is one the last of this scenario, else `thumb`, the
    /// picture that came with it. Tells whether it is the right one.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        tex: &mut ui::UiTex,
        install: &Path,
        folder: &str,
        layout: Layout,
        thumb: Option<&Texture2D>,
        r: Rect,
        mouse: Vec2,
    ) -> bool {
        let wanted = |k: &Key| k.0 == folder && k.1 == layout;
        if self.pending.as_ref().is_some_and(|p| !wanted(&p.0)) {
            self.stop();
        }
        self.work(install);
        let hit = self.cache.iter().position(|c| wanted(&c.0));
        if let Some((key, Some(picture))) = hit.map(|k| &self.cache[k]) {
            picture.draw(tex, r, mouse);
            self.last = Some(key.clone());
            return true;
        }
        if hit.is_none() && self.pending.is_none() {
            let ((tell, told), stop) = (channel(), Arc::new(AtomicBool::new(false)));
            let key = (folder.to_owned(), layout);
            let at_hand = self.models.as_ref().map(|m| m.source.clone());
            DESK.put(Wish { install: install.to_owned(), key: key.clone(), at_hand, widest: widest(), stop: stop.clone(), tell });
            self.pending = Some((key, stop, Work::Beside(told)));
            self.times = Some([Instant::now(); 3]);
        }
        let last = self.last.as_ref().filter(|k| k.0 == folder && hit.is_none());
        let last = last.and_then(|k| self.cache.iter().find(|c| c.0 == *k)?.1.as_ref());
        if let Some(picture) = last {
            picture.draw(tex, r, Vec2::NEG_ONE);
        } else if let Some(t) = thumb.filter(|_| hit.is_none()) {
            draw_texture_ex(t, r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(r.size()), ..Default::default() });
        } else {
            draw_rectangle(r.x, r.y, r.w, r.h, ui::DARK);
        }
        // over another picture too: it is not the map that will be played
        let message = if hit.is_some() { "Preview unavailable" } else { "Drawing map..." };
        let (x, y) = (ui::middle(message, 14., Face::Bold, r.x, r.w), r.y + r.h * 0.5);
        let plate = Rect::new(x - 12., y - 18., ui::said(message, 14., Face::Bold) + 24., 27.);
        draw_rectangle(plate.x, plate.y, plate.w, plate.h, ui::DARK);
        ui::bright(message, x, y);
        hit.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn north_is_up_and_the_playable_square_fills_the_preview() {
        for half in [13440., 20160., 26880.] {
            assert_eq!(project([-half, half], half), Vec2::ZERO);
            assert_eq!(project([0., 0.], half), Vec2::splat(0.5));
            assert_eq!(project([half, -half], half), Vec2::ONE);
        }
    }

    #[test]
    fn only_the_unmodified_map_uses_its_artwork() {
        let original = Layout::default();
        assert_eq!(artwork(original, Some(1)), Some(1));
        assert_eq!(artwork(original, None::<u8>), None);
        for size in 0..smr_game::bigmap::SIZES {
            let layout = Layout { size, ..original };
            assert_eq!(artwork(layout, Some(1)), (size == 0).then_some(1));
            assert_eq!(artwork(layout.with_enhanced_sites("US_East", true), Some(1)), None);
            assert_eq!(artwork(Layout { land: true, ..layout }, Some(1)), None);
            assert_eq!(artwork(Layout { cities: true, ..layout }, Some(1)), None);
        }
    }

    #[test]
    fn hover_selects_the_nearest_marker_only_inside_the_preview() {
        let r = Rect::new(20., 40., 200., 100.);
        let cities = [(vec2(0., 0.5), "A".into()), (vec2(0.06, 0.5), "B".into())];
        assert_eq!(hovered(&cities, r, vec2(24., 90.)), Some(0));
        assert_eq!(hovered(&cities, r, vec2(28., 90.)), Some(1));
        assert_eq!(hovered(&cities, r, vec2(19., 90.)), None);
        assert_eq!(hovered(&cities, r, vec2(32., 101.)), None);
    }

    #[test]
    fn only_the_newest_wish_is_taken_up() {
        let desk = Desk::default();
        let wish = |name: &str| {
            let ((tell, told), stop) = (channel(), Arc::new(AtomicBool::new(false)));
            let key = (name.to_string(), Layout::default());
            (Wish { install: PathBuf::new(), key, at_hand: None, widest: 2048, stop: stop.clone(), tell }, told, stop)
        };
        let [(a, told_a, _), (b, told_b, _), (c, told_c, stop_c), (d, ..)] = ["A", "B", "C", "D"].map(wish);
        desk.put(a);
        desk.put(b);
        assert_eq!(desk.take().key.0, "B");
        // nobody works on A, and that is told at once
        assert!(matches!(told_a.try_recv(), Err(TryRecvError::Disconnected)) && told_b.try_recv().is_err());
        // one that is called off is passed over
        stop_c.store(true, Relaxed);
        desk.put(c);
        std::thread::scope(|s| {
            let next = s.spawn(|| desk.take().key.0);
            while !matches!(told_c.try_recv(), Err(TryRecvError::Disconnected)) {
                std::thread::yield_now();
            }
            desk.put(d);
            assert_eq!(next.join().unwrap(), "D");
        });
    }

    #[test]
    #[ignore = "needs the original game"]
    fn work_that_is_called_off_ends() {
        let ((tell, _told), stop) = (channel(), Arc::new(AtomicBool::new(false)));
        let layout = Layout { size: 2, ..Layout::default() };
        let wish =
            Wish { install: smr_game::world::install_dir(), key: ("Germany".into(), layout), at_hand: None, widest: 2048, stop, tell };
        assert!(survey(&wish).is_ok());
        wish.stop.store(true, Relaxed);
        assert_eq!(survey(&wish).err().unwrap().to_string(), "no longer wanted");
    }

    #[test]
    #[ignore = "needs the original game"]
    fn every_map_of_the_game_has_its_artwork() {
        let install = smr_game::world::install_dir();
        for (folder, _) in smr_game::world::scenarios(&install) {
            let files = smr_game::world::ScenarioFiles::find(&install, &folder).unwrap();
            assert!(files.thumbnail().is_some(), "{folder}");
        }
    }

    #[test]
    #[ignore = "needs the original game"]
    fn preview_matches_launch_for_both_placements_at_every_size() {
        let install = smr_game::world::install_dir();
        for size in 0..smr_game::bigmap::SIZES {
            for enhanced in [false, true] {
                let layout = Layout { size, seed: 2741, ..Layout::default() }.with_enhanced_sites("US_East", enhanced);
                let preview = cities(&World::load_layout(&install, "US_East", layout).unwrap());
                let launched = World::load_layout(&install, "US_East", layout).unwrap();
                assert_eq!(preview.len(), launched.cities.len());
                for ((p, name), city) in preview.iter().zip(&launched.cities) {
                    assert_eq!(name, &city.name);
                    let [x, y] = launched.to_grid(city.pos);
                    let grid = (launched.grid - 1) as f32;
                    let expected = (vec2(x, y) / grid - 0.15) / 0.7;
                    assert!(p.distance(expected) < 0.00001, "{name}, {size}, {enhanced}");
                }
            }
        }
    }
}
