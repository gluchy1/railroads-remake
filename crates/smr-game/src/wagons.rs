//! Tenders, wagons and engineers as they are seen. Besides its wheels a wagon plays one animation
//! of its KFM: it sways as the train goes or stands, loaded or
//! empty, and is loaded and emptied; the original moves it on.
//! The original has a bump on the way too (BumpyFidget), which nothing in it starts.
use crate::actors::Act;
use crate::cues::{BEFORE, Coming, Played};

/// EventCodes of RRT_TrainCars.xml: the wheels; standing and going, each loaded and empty;
/// loading from each of a station's tracks; unloading.
pub const EVENTS: [i32; 9] = [1, 5100, 5200, 5101, 5201, 3550, 3650, 3750, 5300];
pub const WHEELS: usize = 0;
const STAND: usize = 1;
pub const EMPTY: usize = STAND + 1;
const GO: usize = 3;
pub const LOAD: usize = 5;
const UNLOAD: usize = 8;

/// EventCodes ConductorWindow and ConductorWave of RRT_Trains.xml: the engineer looks out as the
/// train sets off and waves when it comes to stand.
pub const ENGINEER: [i32; 2] = [6, 7];
/// How much larger than the engine he is.
pub const ENGINEER_SCALE: f32 = 1.15;

#[derive(Clone, Debug, PartialEq)]
pub struct Wagon {
    act: usize,
    at: f32,
    /// How fast it is loaded from each track, as last set.
    pace: [f32; 3],
    /// How solid it is: it comes into sight over half a second.
    pub solid: f32,
    /// What is to come up of that animation, and which moment it is seen at.
    pub coming: Coming,
    pub acts: Vec<Act>,
}

impl Default for Wagon {
    fn default() -> Self {
        Self { act: STAND + 1, at: BEFORE, pace: [1.0; 3], solid: 0.0, coming: Coming::default(), acts: Vec::new() }
    }
}

impl Wagon {
    /// Cargo comes in from `track`: at an annex as the animation has it, in a city `turn` seconds
    /// of loading set the pace. There the original divides the wrong way round and
    /// starts from the pace of the last time, so a wagon fills ever more slowly to the eye.
    pub fn load(&mut self, track: usize, turn: Option<f32>, lasts: f32) {
        if let Some(pace) = self.pace.get_mut(track) {
            *pace = turn.map_or(1.0, |t| *pace * t / lasts.max(0.1));
            (self.act, self.at) = (LOAD + track, BEFORE);
        }
    }

    pub fn unload(&mut self) {
        (self.act, self.at) = (UNLOAD, BEFORE);
    }

    fn pace(&self) -> f32 {
        if (LOAD..UNLOAD).contains(&self.act) { self.pace[self.act - LOAD] } else { 1.0 }
    }

    /// Go on by `dt` seconds; `lasts` tells how long an animation takes. Tells what it plays.
    pub fn tick(&mut self, going: bool, loaded: bool, dt: f32, lasts: impl Fn(usize) -> f32) -> Played {
        if going || self.act < LOAD || self.at >= lasts(self.act) {
            let act = if going { GO } else { STAND } + usize::from(!loaded);
            if act != self.act {
                (self.act, self.at) = (act, BEFORE);
            }
        }
        self.solid = (self.solid + 2.0 * dt).min(1.0);
        let pace = self.pace();
        Played { pace, ..Played::on(self.act, &mut self.at, dt * pace) }
    }
}

/// Line up what is seen of a train's wagons with its cars now, each of a good: when one is taken
/// out or put on, the others go on as they were.
pub fn line_up(seen: &mut Vec<(usize, Wagon)>, goods: impl Iterator<Item = usize>) {
    let mut old = std::mem::take(seen).into_iter();
    seen.extend(goods.map(|g| {
        let same = old.clone().position(|o| o.0 == g).and_then(|k| old.nth(k));
        same.unwrap_or_else(|| (g, Wagon::default()))
    }));
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Engineer {
    going: Option<bool>,
    at: f32,
}

impl Engineer {
    pub fn tick(&mut self, going: bool, dt: f32) {
        self.at = match self.going {
            // first seen when he is long done with it
            None => 60.0,
            Some(was) if was != going => 0.0,
            _ => self.at + dt,
        };
        self.going = Some(going);
    }

    pub fn act(&self) -> Act {
        (usize::from(self.going == Some(false)), self.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LASTS: [f32; 9] = [1.0, 2.0, 0.033, 2.667, 2.667, 2.0, 2.0, 2.0, 0.667];

    #[test]
    fn a_wagon_is_loaded_and_emptied_where_it_stands() {
        let mut w = Wagon::default();
        let tick = |w: &mut Wagon, going, loaded, dt| w.tick(going, loaded, dt, |a| LASTS[a]);
        let at = |w: &Wagon| (w.act, (w.at * 100.0).round() / 100.0);
        tick(&mut w, true, false, 0.25);
        assert_eq!((w.act, w.solid), (GO + 1, 0.5), "it sets off empty, half in sight");
        tick(&mut w, false, false, 0.25);
        assert_eq!((w.act, w.solid), (STAND + 1, 1.0));
        // at an annex: two seconds
        w.load(1, None, 2.0);
        tick(&mut w, false, true, 1.9);
        assert_eq!(w.act, LOAD + 1);
        tick(&mut w, false, true, 0.2);
        tick(&mut w, false, true, 0.2);
        assert_eq!(w.act, STAND, "loaded");
        w.unload();
        tick(&mut w, false, false, 0.5);
        assert_eq!(w.act, UNLOAD);
        tick(&mut w, false, false, 0.2);
        tick(&mut w, false, false, 0.2);
        assert_eq!(w.act, STAND + 1);
        // in a city: half as fast each time
        w.load(0, Some(1.0), 2.0);
        assert_eq!(tick(&mut w, false, true, 1.0), Played { file: LOAD, from: BEFORE, to: 0.5 + BEFORE, pace: 0.5 });
        assert_eq!(at(&w), (LOAD, 0.5));
        w.load(0, Some(1.0), 2.0);
        tick(&mut w, false, true, 1.0);
        assert_eq!(at(&w), (LOAD, 0.25));
        // it does not wait for the end when the train leaves
        tick(&mut w, true, true, 0.1);
        assert_eq!(w.act, GO);
    }

    #[test]
    fn the_wagons_left_go_on_as_they_were() {
        let mut seen = Vec::new();
        line_up(&mut seen, [4, 4, 7].into_iter());
        seen[1].1.unload();
        seen[2].1.load(2, None, 2.0);
        let was = seen.clone();
        line_up(&mut seen, [4, 4, 7, 5].into_iter());
        assert_eq!(seen[..3], was[..]);
        assert_eq!(seen[3], (5, Wagon::default()));
        line_up(&mut seen, [4, 7, 5].into_iter());
        assert_eq!((&seen[0], &seen[1]), (&was[0], &was[2]));
    }

    #[test]
    fn the_engineer_waves_when_the_train_stops() {
        let mut e = Engineer::default();
        e.tick(true, 0.1);
        assert_eq!(e.act(), (0, 60.0), "long at the window");
        e.tick(false, 0.1);
        e.tick(false, 0.1);
        assert_eq!(e.act(), (1, 0.1));
        e.tick(true, 0.1);
        assert_eq!(e.act(), (0, 0.0));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn wheels_roll_as_far_as_they_are_round() {
        let assets = crate::assets::Assets::open(&crate::world::install_dir()).unwrap();
        for (kfm, high) in [("Goods_Car_v1.kfm", 9.95), ("Passenger_Car_TGV.kfm", 15.25), ("4_2_0_Norris_Tender_Car.kfm", 3.97)] {
            let body = crate::actors::Body::load(&assets, kfm, &super::EVENTS).unwrap();
            let way = body.rolls(super::WHEELS).unwrap();
            assert!((way / std::f32::consts::TAU - high).abs() < 0.1, "{kfm}: {way}");
        }
    }
}
