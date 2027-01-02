//! The voices of the herds: now and then a cow or a sheep near the place looked at calls, from where it
//! stands. The recordings are the game's own, those of its farms, as quiet as the quietest there. It has
//! none of wolves and bears, so these are silent.

use crate::sound::{Ears, Playing, Sfx, tick_loose};
use macroquad::math::Vec3;
use macroquad::rand::gen_range;
use smr_game::animals::Sort;

/// Who calls, and with which scripts of the game.
const VOICES: [(Sort, &[&str]); 2] =
    [(Sort::Cow, &["AS3D_IMPROV_CATTLE_VOX_LOW_LP"]), (Sort::Sheep, &["AS3D_IMPROV_SHEEP_LOW_BLEAT_VOX", "AS3D_IMPROV_SHEEP_VOX_LOW2"])];
/// Those further away are not heard (the scripts end at 2000).
const REACH: f32 = 1700.0;
/// Seconds between two calls of a sort, for a whole herd; few animals call less often.
const PAUSE: [f32; 2] = [7.0, 19.0];
const HERD: f32 = 8.0;
/// How much longer the pauses are at night, when most of them sleep.
const NIGHT: f32 = 3.0;
/// Seconds until it is looked again whether any are near.
const LOOK: f32 = 1.5;

/// Seconds to the next call among so many near ones; `chance`: 0..1.
fn pause(near: usize, night: f32, chance: f32) -> f32 {
    let few = (HERD / near.max(1) as f32).clamp(1.0, 3.0);
    (PAUSE[0] + (PAUSE[1] - PAUSE[0]) * chance) * few * (1.0 + NIGHT * night.clamp(0.0, 1.0))
}

#[derive(Default)]
pub struct AnimalSounds {
    /// Of each sort: seconds to its next call, none while no animal of it is near.
    next: [Option<f32>; VOICES.len()],
    look: f32,
    loose: Vec<Playing>,
}

impl AnimalSounds {
    /// Every script an animal may use.
    pub fn scripts() -> impl Iterator<Item = String> {
        VOICES.iter().flat_map(|v| v.1).map(|s| s.to_string())
    }

    /// Once a frame. `on`: no screen hides the world; `night`: 0 by day, 1 at night; `near`: the animals of
    /// a sort that close to a place.
    pub fn tick<I>(&mut self, sfx: &Sfx, ears: &Ears, (on, night): (bool, f32), near: impl Fn(Sort, Vec3, f32) -> I, dt: f32)
    where
        I: Iterator<Item = Vec3>,
    {
        tick_loose(&mut self.loose, ears, dt);
        if !on {
            self.next = Default::default();
            return;
        }
        if ears.held {
            return;
        }
        self.look -= dt;
        let look = self.look <= 0.0;
        if look {
            self.look = LOOK;
        }
        for (next, (sort, scripts)) in self.next.iter_mut().zip(VOICES) {
            let due = next.as_mut().is_some_and(|left| {
                *left -= dt;
                *left <= 0.0
            });
            if !due && !look {
                continue;
            }
            let all: Vec<Vec3> = near(sort, ears.at, REACH).collect();
            if all.is_empty() {
                *next = None;
            } else if due {
                let (at, script) = (all[gen_range(0, all.len())], scripts[gen_range(0, scripts.len())]);
                if std::env::var_os("SMR_ANIMALS").is_some() {
                    eprintln!("call {sort:?} of {} at {:.0}", all.len(), at.distance(ears.at));
                }
                self.loose.extend(Playing::once(sfx, script, at));
                *next = Some(pause(all.len(), night, gen_range(0.0, 1.0)));
            } else if next.is_none() {
                // who comes to a herd does not hear it at once
                *next = Some(pause(all.len(), night, gen_range(0.0, 1.0)) * 0.4);
            }
        }
    }

    /// Silent and still until the next [`Self::tick`].
    pub fn hold(&mut self) {
        self.loose.iter_mut().for_each(Playing::hold);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_herd_calls_more_often_than_one_cow_and_less_at_night() {
        assert_eq!(pause(8, 0.0, 0.0), PAUSE[0]);
        assert_eq!(pause(200, 0.0, 1.0), PAUSE[1], "a big herd is not louder than a small one");
        assert!(pause(1, 0.0, 0.5) > 2.0 * pause(8, 0.0, 0.5));
        assert!(pause(8, 1.0, 0.5) > 3.0 * pause(8, 0.0, 0.5));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_game_has_their_recordings() {
        let sfx = Sfx::load(&smr_game::world::install_dir(), AnimalSounds::scripts().collect());
        for s in AnimalSounds::scripts() {
            assert!(sfx.has(&s), "{s}");
        }
    }
}
