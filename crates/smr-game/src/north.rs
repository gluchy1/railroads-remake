//! A light catch at north for the view turned with the mouse (ours, off by default). Turned slowly
//! past north the view stays there for the next few pixels, and let go close to it, it settles on it.
//! A quick turn goes by as if there were none of this, and whatever else turns the view has its way.

use std::f32::consts::{PI, TAU};

const NORTH: f32 = PI / 2.0;
/// Let go this close to north, six pixels, the view settles on it.
const REACH: f32 = 3.25 * PI / 180.0;
/// So much further the mouse has to turn to leave north again.
const NOTCH: f32 = REACH;
/// Turned faster than this, in radians a second, the view passes north and stays where it is let go.
const SLOW: f32 = 60.0 * PI / 180.0;
/// Seconds over which the speed is measured.
const SPAN: f32 = 0.1;
/// Less than this off north is north.
const LEAST: f32 = 0.02 * PI / 180.0;

/// How far left of north heading `yaw` is, from -π to π.
fn off(yaw: f32) -> f32 {
    (yaw - NORTH + PI).rem_euclid(TAU) - PI
}

/// The heading `off` beside north.
fn beside(off: f32) -> f32 {
    NORTH + off
}

#[derive(Default)]
pub struct Catch {
    /// The button is down and turns the view: how fast, in radians a second.
    held: Option<f32>,
    /// How far the mouse has gone on since it was caught at north.
    caught: Option<f32>,
    /// It was turned away from north and has not been far from it since: that is meant.
    nudged: bool,
    settles: bool,
    /// The heading it left. Another one comes from the keys, the compass or a loaded game.
    yaw: f32,
}

impl Catch {
    /// The new heading of a view at `yaw` in a frame of `dt` seconds. `by`: how far to the right the
    /// mouse turns it in this frame, `None` when no button that turns it is down.
    pub fn turn(&mut self, yaw: f32, by: Option<f32>, dt: f32) -> f32 {
        if yaw != self.yaw {
            (self.caught, self.settles) = (None, false);
        }
        let new = match (by, self.held) {
            // (a button only pressed is a click until the mouse moves)
            (Some(by), held) if by != 0.0 || held.is_some() => self.pull(yaw, by, held, dt),
            (None, Some(speed)) => {
                self.held = None;
                let near = (LEAST..=REACH).contains(&off(yaw).abs());
                self.settles = near && speed < SLOW && !self.nudged && yaw == self.yaw;
                self.caught = None;
                yaw
            }
            _ => yaw,
        };
        self.yaw = if self.settles { self.settle(new, dt) } else { new };
        self.yaw
    }

    fn pull(&mut self, yaw: f32, by: f32, held: Option<f32>, dt: f32) -> f32 {
        self.settles = false;
        let was = off(yaw);
        if held.is_none() {
            (self.nudged, self.caught) = (was.abs() < LEAST, None);
        }
        // until it is known to be slow it counts as fast
        let speed = held.unwrap_or(2.0 * SLOW);
        let speed = speed + (by.abs() / dt.max(1e-4) - speed) * (dt / SPAN).min(1.0);
        self.held = Some(speed);
        let slow = speed < SLOW;
        if let Some(gone) = self.caught {
            let gone = gone + by;
            if slow && gone.abs() <= NOTCH {
                self.caught = Some(gone);
                return NORTH;
            }
            // away slowly it goes on from north, without a jump; quickly as if it had not been held
            self.caught = None;
            return beside(if slow { NOTCH.copysign(gone) - gone } else { -gone });
        }
        let now = was - by;
        self.nudged &= now.abs() <= REACH;
        if slow && by != 0.0 && was.abs() < NORTH && was * now < 0.0 && now.abs() <= NOTCH {
            self.caught = Some(-now);
            return NORTH;
        }
        yaw - by
    }

    fn settle(&mut self, yaw: f32, dt: f32) -> f32 {
        let left = off(yaw) * (1.0 - (dt * 6.0).min(1.0));
        if left.abs() < LEAST {
            self.settles = false;
            return NORTH;
        }
        beside(left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A view `from` degrees left of north, turned `speed` degrees a second for `by` degrees in frames of
    /// `1 / fps`, held still for `rest` seconds, let go and left alone for two: how far off north it is
    /// when let go and at the end.
    fn run(from: f32, by: f32, speed: f32, rest: f32, fps: f32) -> (f32, f32) {
        let (mut c, mut yaw, dt) = (Catch::default(), beside(from.to_radians()), 1.0 / fps);
        yaw = c.turn(yaw, None, dt);
        // whole pixels, half a degree each
        let (pixels, mut done) = ((by.abs() * 2.0) as i32, 0);
        for frame in 1.. {
            let to = ((speed * 2.0 * dt * frame as f32) as i32).min(pixels);
            yaw = c.turn(yaw, Some(((to - done) as f32 * 0.5).copysign(by).to_radians()), dt);
            done = to;
            if done == pixels {
                break;
            }
        }
        (0..(rest * fps) as i32).for_each(|_| yaw = c.turn(yaw, Some(0.0), dt));
        let let_go = off(yaw).to_degrees();
        (0..(2.0 * fps) as i32).for_each(|_| yaw = c.turn(yaw, None, dt));
        (let_go, off(yaw).to_degrees())
    }

    const RATES: [f32; 4] = [30.0, 60.0, 144.0, 240.0];

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn a_view_let_go_near_north_settles_on_it() {
        for fps in RATES {
            for (from, by) in [(30.0, 27.0), (-30.0, -28.0), (20.0, 17.5), (12.0, 10.0)] {
                let (let_go, end) = run(from, by, 40.0, 0.2, fps);
                assert!(near(let_go, from - by), "{fps}: it does not pull while it is turned: {let_go}");
                assert_eq!(end, 0.0, "{fps}: {from} {by}");
            }
            // further off it stays
            for (from, by) in [(30.0, 26.0), (-30.0, -25.0), (90.0, 40.0)] {
                assert!(near(run(from, by, 40.0, 0.2, fps).1, from - by), "{fps}: {from} {by}");
            }
        }
    }

    #[test]
    fn slowly_past_north_it_stays_there_for_a_few_pixels() {
        for fps in RATES {
            for way in [1.0, -1.0] {
                for past in [0.5, 1.0, 2.0, 3.0] {
                    assert_eq!(run(10.0 * way, (10.0 + past) * way, 30.0, 0.0, fps), (0.0, 0.0), "{fps}: {past}");
                }
                // pulled on it comes away with no jump, and stays where it is let go
                let (let_go, end) = run(10.0 * way, 13.5 * way, 30.0, 0.0, fps);
                assert!(near(let_go, -0.25 * way), "{fps}: {let_go}");
                assert_eq!(end, 0.0);
                let (let_go, end) = run(10.0 * way, 20.0 * way, 30.0, 0.0, fps);
                assert!(near(let_go, -6.75 * way) && near(end, let_go), "{fps}: {let_go} {end}");
            }
        }
    }

    #[test]
    fn a_quick_turn_is_as_it_always_was() {
        for fps in RATES {
            for speed in [150.0, 300.0, 900.0] {
                for (from, by) in [(60.0, 120.0), (-60.0, -90.0), (4.0, 50.0), (30.0, 29.0), (30.0, 32.0), (1.0, 30.0)] {
                    let (let_go, end) = run(from, by, speed, 0.0, fps);
                    assert!(near(let_go, from - by) && near(end, let_go), "{fps}, {speed}: {from} {by}: {let_go} {end}");
                }
            }
        }
    }

    #[test]
    fn from_north_it_is_turned_as_little_as_wanted() {
        for fps in RATES {
            for by in [0.5, 1.0, 2.5, -2.0, 20.0] {
                let (let_go, end) = run(0.0, by, 20.0, 0.3, fps);
                assert!(near(let_go, -by) && near(end, -by), "{fps}: {by}: {let_go} {end}");
            }
        }
    }

    /// The keys, the compass and a loaded game turn the view at any time.
    #[test]
    fn other_hands_have_their_way() {
        let dt = 1.0 / 60.0;
        let at = |deg: f32| beside(deg.to_radians());
        let slowly = |c: &mut Catch, mut yaw: f32, n: usize, by: f32| {
            (0..n).for_each(|_| yaw = c.turn(yaw, Some(by.to_radians()), dt));
            yaw
        };
        // turned while it settles
        let mut c = Catch::default();
        let yaw = slowly(&mut c, at(12.0), 20, 0.5);
        let yaw = (0..2).fold(yaw, |y, _| c.turn(y, None, dt));
        assert!(off(yaw).to_degrees() < 2.0 && off(yaw) > 0.0);
        let other = yaw + 0.01;
        assert_eq!((0..60).fold(other, |y, _| c.turn(y, None, dt)), other);
        // turned in the very frame in which the button comes up
        let mut c = Catch::default();
        let yaw = slowly(&mut c, at(12.0), 20, 0.5) + 0.01;
        assert_eq!((0..60).fold(yaw, |y, _| c.turn(y, None, dt)), yaw);
        // turned away while it is caught
        let mut c = Catch::default();
        let yaw = slowly(&mut c, at(5.0), 22, 0.25);
        assert_eq!(off(yaw), 0.0);
        let yaw = slowly(&mut c, at(1.0), 1, -0.25);
        assert!(near(off(yaw).to_degrees(), 1.25));
        // a click turns nothing
        let mut c = Catch::default();
        let yaw = slowly(&mut c, at(2.0), 30, 0.0);
        assert_eq!((0..60).fold(yaw, |y, _| c.turn(y, None, dt)), at(2.0));
        // and one that nobody touches stays to the last digit
        let mut c = Catch::default();
        for yaw in [0.3, at(1.0), at(-2.0), NORTH, 9.7] {
            assert_eq!((0..30).fold(yaw, |y, _| c.turn(y, None, dt)), yaw);
        }
    }

    /// Any number of turns round, and south is no north.
    #[test]
    fn north_is_north_after_many_turns() {
        for k in [-3.0, -1.0, 1.0, 4.0] {
            let (mut c, mut yaw) = (Catch::default(), beside(0.2) + k * TAU);
            for _ in 0..50 {
                yaw = c.turn(yaw, Some(0.0045), 1.0 / 60.0);
            }
            assert_eq!(off(yaw), 0.0, "{k}");
        }
        let (mut c, mut yaw) = (Catch::default(), beside(PI - 0.05));
        (0..40).for_each(|_| yaw = c.turn(yaw, Some(-0.0045), 1.0 / 60.0));
        assert!((yaw - beside(PI - 0.05 + 0.18)).abs() < 1e-4);
    }
}
