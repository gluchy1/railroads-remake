//! What the thinking of the rivals takes, counted on the thread that plays the game. The game itself
//! never reads it; `smr-check` asks for it when it sets rivals against each other.

use std::cell::RefCell;
use std::time::Instant;

/// The work of one rival.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Work {
    /// Trains looked at in short and in full, plans made, and lines tried on the ground.
    pub quick: u64,
    pub looks: u64,
    pub plans: u64,
    pub tries: u64,
    /// What its difficulty gave it (or took) with its income, which the books do not say.
    pub gifts: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Tally {
    who: usize,
    /// By the number of the railroad.
    pub work: Vec<Work>,
    /// Milliseconds all rivals took in each tick.
    pub times: Vec<f32>,
}

impl Tally {
    fn of(&mut self, p: usize) -> &mut Work {
        if self.work.len() <= p {
            self.work.resize(p + 1, Work::default());
        }
        &mut self.work[p]
    }
}

thread_local! {
    static TALLY: RefCell<Option<Tally>> = const { RefCell::new(None) };
}

/// Counts from here on, on this thread.
pub fn begin() {
    TALLY.set(Some(Tally::default()));
}

/// Stops counting; what there is.
pub fn end() -> Tally {
    TALLY.take().unwrap_or_default()
}

fn with(f: impl FnOnce(&mut Tally)) {
    TALLY.with_borrow_mut(|t| {
        if let Some(t) = t {
            f(t);
        }
    });
}

/// Rival `p` thinks now.
pub(crate) fn turn(p: usize) {
    with(|t| t.who = p);
}

pub(crate) fn count(f: impl FnOnce(&mut Work)) {
    with(|t| f(t.of(t.who)));
}

pub(crate) fn gift(p: usize, amount: i64) {
    with(|t| t.of(p).gifts += amount);
}

/// Does `work` of the rivals and notes how long it took.
pub(crate) fn timed(work: impl FnOnce()) {
    let since = TALLY.with_borrow(|t| t.is_some()).then(Instant::now);
    work();
    if let Some(since) = since {
        with(|t| t.times.push(since.elapsed().as_secs_f32() * 1000.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_counts_only_when_asked() {
        count(|w| w.quick += 1);
        assert_eq!(end().work, []);
        begin();
        turn(2);
        count(|w| w.quick += 1);
        gift(1, -2_000);
        timed(|| count(|w| w.quick += 1));
        let t = end();
        assert_eq!((t.work.len(), t.work[2].quick, t.work[1].gifts, t.times.len()), (3, 2, -2_000, 1));
        timed(|| ());
        assert!(end().times.is_empty());
    }
}
