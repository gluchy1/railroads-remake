//! Random numbers drawn apart from each other. With one generator for all, a rival that thinks
//! once more shifts every event, patent and mission after it, and two games from the same start
//! cannot be compared. So the news, the patents, the mayors and each rival have one of their own.
//! Rivals by the original's rules keep to the game's single generator.

use crate::game::Game;

/// Who draws.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Draws {
    Events,
    Patents,
    Mayors,
    Rival(usize),
}

impl Draws {
    fn number(self) -> usize {
        match self {
            Draws::Events => 0,
            Draws::Patents => 1,
            Draws::Mayors => 2,
            Draws::Rival(p) => 3 + p,
        }
    }
}

/// The states of these generators.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Streams {
    seed: u32,
    at: Vec<u32>,
    /// Whose is in use.
    #[serde(skip)]
    now: Option<usize>,
}

impl Streams {
    fn new(seed: u32) -> Self {
        Self { seed, at: Vec::new(), now: None }
    }

    fn of(&mut self, who: Draws) -> &mut u32 {
        let k = who.number();
        while self.at.len() <= k {
            self.at.push(mixed(self.seed, self.at.len() as u32 + 1));
        }
        &mut self.at[k]
    }
}

/// Seeds next to each other give states far from each other.
fn mixed(seed: u32, n: u32) -> u32 {
    let x = seed ^ n.wrapping_mul(0x9E37_79B9);
    let x = (x ^ (x >> 16)).wrapping_mul(0x85EB_CA6B);
    let x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    x ^ (x >> 16)
}

impl Game {
    /// Sets the generators up from the game's own, before anything is drawn.
    pub(crate) fn part_draws(&mut self) {
        if self.streams.is_none() && self.clever() {
            self.streams = Some(Streams::new(self.rng));
        }
    }

    /// Does `act` with what it draws taken from the generator of `who`.
    pub(crate) fn drawing<T>(&mut self, who: Draws, act: impl FnOnce(&mut Self) -> T) -> T {
        if !self.clever() {
            return act(self);
        }
        self.part_draws();
        let k = Some(who.number());
        let Some(s) = self.streams.as_mut().filter(|s| s.now != k) else { return act(self) };
        let before = std::mem::replace(&mut s.now, k);
        let game = std::mem::replace(&mut self.rng, *s.of(who));
        let done = act(self);
        let own = std::mem::replace(&mut self.rng, game);
        if let Some(s) = &mut self.streams {
            *s.of(who) = own;
            s.now = before;
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{Link, SHAWAN};

    // (it was the same for 20 seeds and 31 years)
    const TILL: u64 = 1_500;
    const SEEDS: [u32; 2] = [3, 71_000];

    #[test]
    fn the_generators_are_far_apart() {
        let mut firsts: Vec<u32> = (0..50).flat_map(|seed| (1..15).map(move |n| mixed(seed, n))).collect();
        firsts.sort_unstable();
        firsts.dedup();
        assert_eq!(firsts.len(), 50 * 14);
    }

    /// The same start with rivals that think half as often: other railroads, the same news and
    /// patents on the same days.
    #[test]
    #[ignore = "needs the original game"]
    fn the_news_does_not_hang_on_what_the_rivals_do() {
        let _smart = crate::ways::Smart::on();
        let install = crate::world::install_dir();
        let run = |seed: u32, pace: f32, old: u8| {
            let mut g = Game::new(crate::world::World::load_us_east(&install).unwrap());
            g.rng = seed;
            (g.rules.pace, g.rules.old_rivals) = (pace, old);
            g.add_ai(3);
            g.start_cities(None);
            let mut told = Vec::new();
            while g.ticks < TILL {
                g.step();
                let papers = g.links.iter().filter(|l| matches!(&l.1, Link::Page(p) if p.title == SHAWAN)).count();
                told.push((g.ticks, g.events.event_in, g.events.patent_in, g.events.used.clone(), papers));
            }
            told.dedup();
            (told, g.streams.is_some(), g.net.pieces.len())
        };
        for seed in SEEDS {
            let (a, b) = (run(seed, 1.0, 0), run(seed, 0.5, 0));
            let first = a.0.iter().zip(&b.0).find(|(a, b)| a != b);
            assert!(first.is_none(), "seed {seed}: {first:?}");
            assert!(a.1 && b.1);
            assert_ne!(a.2, b.2);
        }
        // by the original's rules all of it comes from one generator
        assert!(!run(3, 1.0, 1).1);
    }
}
