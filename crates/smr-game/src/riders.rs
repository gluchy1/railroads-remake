//! The people in the windows of our cars, all of them: soft dark shapes against the lamps, seen from the
//! side, since they sit along the car or work at a rack. Nobody looks out at us.
use crate::bake::stuff::ramp;

pub type Light = [f32; 3];

pub fn mix(c: Light, to: Light, much: f32) -> Light {
    [0, 1, 2].map(|i| c[i] + (to[i] - c[i]) * much.clamp(0.0, 1.0))
}

/// What is on the head.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    Bare,
    /// A cap with a peak: boys, and those who work on the train.
    Cap,
    /// Hats of men: before 1870, up to 1910 and up to 1950.
    Tall,
    Bowler,
    Soft,
    /// Women: in a bonnet, before 1890; with their hair pinned up; in a round hat of 1925; with long hair.
    Bonnet,
    Bun,
    Round,
    Long,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    Sits,
    /// At a rack, one arm up.
    Sorts,
}

/// The coat of a man who works on the train.
pub const UNIFORM: usize = 6;

const SOFT: f32 = 0.2;

/// Lay someone over what is seen in a window. `u` is how far a point is from the middle of the head to
/// where that person looks, `v` how far below it, both in half heads: about 0.9 units of the car.
pub fn rider(mut c: Light, [u, v]: [f32; 2], who: Who, coat: usize, pose: Pose) -> Light {
    let oval = |x: f32, y: f32, w: f32, h: f32| {
        let off = ((u - x) / w).hypot((v - y) / h);
        ramp(off, 1.0 + SOFT / w.min(h), 1.0 - SOFT / w.min(h))
    };
    let above = |v0: f32| ramp(v, v0 + SOFT, v0 - SOFT);
    // dark and brown, since the lamp is behind them: only a hint of their colours
    const COATS: [Light; 7] = [
        [84.0, 60.0, 46.0],
        [104.0, 60.0, 46.0],
        [92.0, 72.0, 50.0],
        [78.0, 66.0, 58.0],
        [110.0, 66.0, 56.0],
        [72.0, 54.0, 44.0],
        [64.0, 60.0, 62.0],
    ];
    let coat = COATS[coat];
    let (skin, dark): (Light, Light) = ([134.0, 90.0, 62.0], [66.0, 46.0, 34.0]);
    // the trunk is narrow from the side, the back leans on the seat, the knees are in front
    c = mix(c, coat, oval(-0.45, 4.6, 1.3, 3.2).max(oval(-0.3, 2.6, 1.0, 1.2)));
    let arm = coat.map(|k| k * 1.2);
    match pose {
        Pose::Sits => {
            c = mix(c, coat.map(|k| k * 0.85), oval(1.6, 6.3, 2.3, 0.85));
            c = mix(c, arm, oval(-0.35, 3.7, 0.46, 1.5).max(oval(0.65, 5.1, 1.25, 0.4)) * 0.7);
        }
        Pose::Sorts => c = mix(c, arm, oval(0.75, 2.5, 1.3, 0.42).max(oval(2.0, 2.0, 0.5, 0.3))),
    }
    // neck, head, chin and nose: one outline without a face in it
    c = mix(c, skin.map(|k| k * 0.8), oval(-0.18, 1.2, 0.45, 0.75));
    c = mix(c, skin, oval(0.0, 0.0, 0.84, 1.06).max(oval(0.4, 0.62, 0.42, 0.4)).max(oval(0.84, 0.14, 0.2, 0.18)));
    let hair = oval(-0.32, -0.16, 0.76, 1.0) * ramp(u, 0.35, -0.05);
    c = mix(c, dark, hair.max(oval(-0.12, -0.42, 0.94, 0.84) * above(-0.42)));
    let brim = ramp((v + 0.78).abs(), 0.26, 0.06) * ramp((u - 0.02).abs(), 1.28, 1.08);
    match who {
        Who::Bare => c,
        Who::Cap => mix(c, dark, oval(-0.1, -0.74, 1.04, 0.48).max(oval(0.86, -0.5, 0.5, 0.12))),
        Who::Tall => {
            let crown = ramp((u + 0.05).abs(), 0.86 + SOFT * 0.5, 0.86 - SOFT * 0.5) * above(-0.7) * ramp(v, -2.5, -2.3);
            mix(c, dark, crown.max(brim))
        }
        Who::Bowler => mix(c, dark, (oval(-0.05, -0.95, 0.9, 0.85) * above(-0.7)).max(brim)),
        Who::Soft => mix(c, dark, (oval(-0.05, -1.1, 0.9, 0.85) * above(-0.7)).max(brim)),
        Who::Bonnet => {
            let back = oval(-0.4, -0.2, 1.1, 1.25) * ramp(u, 0.5, 0.2);
            mix(c, [118.0, 76.0, 54.0], back.max(oval(0.15, -0.95, 0.8, 0.42)).max(oval(0.1, 1.15, 0.3, 0.3)))
        }
        Who::Bun => mix(c, dark, oval(-0.98, 0.0, 0.46, 0.5)),
        Who::Round => mix(c, [112.0, 62.0, 48.0], oval(-0.14, -0.34, 1.04, 1.0) * above(-0.12)),
        Who::Long => mix(c, dark, oval(-0.55, 0.45, 0.6, 1.25)),
    }
}

/// The same in a room of so much light: 1 for an electric lamp, less for an oil one.
pub fn rider_in(light: f32, c: Light, at: [f32; 2], who: Who, coat: usize, pose: Pose) -> Light {
    rider(c.map(|v| v / light), at, who, coat, pose).map(|v| v * light)
}

/// The back of the seat somebody at the same place leans on, or nobody. `top`: where it ends.
pub fn seat(c: Light, [u, v]: [f32; 2], top: f32, cloth: Light) -> Light {
    // it leans back a little, and is round at the top
    let mid = -2.05 + 0.05 * (v - 5.0);
    let off = (u - mid).hypot((top + 0.45 - v).max(0.0));
    let c = mix(c, cloth, ramp(off, 0.45 + SOFT, 0.45 - SOFT));
    mix(c, cloth.map(|k| k * 1.35), ramp((u - mid - 0.28).abs(), 0.2, 0.08) * ramp(v, top + 0.3, top + 0.6) * 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_is_seen_from_the_side() {
        let all = [Who::Bare, Who::Cap, Who::Tall, Who::Bowler, Who::Soft, Who::Bonnet, Who::Bun, Who::Round, Who::Long];
        for (coat, who) in all.into_iter().chain([Who::Cap]).enumerate() {
            for pose in [Pose::Sits, Pose::Sorts] {
                let dark = |u: f32, v: f32| rider([255.0; 3], [u, v], who, coat % 7, pose)[0] < 200.0;
                assert!(dark(0.0, 0.0) && dark(-0.4, 4.0), "{who:?}");
                // the nose is in front, and the knees or an arm
                assert!(dark(0.92, 0.14) && !dark(-1.9, 0.14), "{who:?}");
                let front = if pose == Pose::Sits { 6.3 } else { 2.2 };
                assert!(dark(2.1, front) && !dark(-2.1, front), "{who:?}");
            }
        }
    }
}
