//! Ours: bridges with room for the longest cars. One kind of the game's has its railings 56 units from the
//! middle of the track, in pieces of 154 that are straight even where the track bends. Our cars of 300 units
//! reach through them in curves of a radius under 550, by as much as 31. With such cars in the game the
//! railings bend with the track, and where that is not enough both sides of the bridge are drawn further
//! apart. The track, its price and its rules stay as they are.
use crate::model::Model;
use crate::network::Curve;

/// Half a car's width, and the air between it and the railing.
const WIDE: f32 = 39.3;
const AIR: f32 = 3.0;
/// From the middle of a long car to where its round corners begin, and to the pins of its bogies.
const END: f32 = crate::steel::LONG * 0.5 - 15.0;
const PIN: f32 = 94.0;
/// The floor of a car over the rails.
const FLOOR: f32 = 26.0;
/// So far along the track from one place to the next at which it is worked out.
const STEP: f32 = 20.0;

/// How far from the middle of a track the long cars on it reach, all along it.
pub struct Reach(Vec<f32>);

impl Reach {
    pub fn of(curve: &Curve) -> Self {
        let off = |s: f32| {
            let p = curve.point_past(s);
            // the car with its front, its middle and its back here, and between these
            let car = |k: i32| {
                let middle = s - END * k as f32 * 0.5;
                let [a, b] = [PIN, -PIN].map(|by| curve.point_past(middle + by));
                let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
                ((p[1] - b[1]) * dx - (p[0] - b[0]) * dy).abs() / dx.hypot(dy).max(1.0)
            };
            (-2..=2).map(car).fold(0.0, f32::max) + WIDE + AIR
        };
        Self((0..=(curve.length / STEP).ceil() as usize).map(|k| off(k as f32 * STEP)).collect())
    }

    fn at(&self, s: f32) -> f32 {
        let k = (s / STEP).clamp(0.0, (self.0.len() - 1) as f32);
        let (i, t) = (k as usize, k.fract());
        self.0[i] + (self.0[(i + 1).min(self.0.len() - 1)] - self.0[i]) * t
    }

    /// Do long cars come close to railings that are `free` from the middle? All other bridges stay as they are.
    pub fn is_near(&self, free: f32) -> bool {
        // (straight pieces of railing lie nearer on the outside of the curve)
        const STRAIGHT: f32 = 6.0;
        self.0.iter().any(|most| most + STRAIGHT > free)
    }

    /// Where a point of a bridge goes that is `y` from the middle, if its railings are `free` from it.
    pub fn moved(&self, s: f32, y: f32, free: f32) -> f32 {
        let more = (self.at(s) - free).max(0.0);
        y + y.signum() * more * (y.abs() / free).min(1.0)
    }
}

/// The same bridge with no edge longer along the track than this, so that it bends with it.
pub fn finer(model: &Model) -> Model {
    const LONGEST: f32 = 40.0;
    let mut m = model.clone();
    for p in &mut m.parts {
        let mut left = std::mem::take(&mut p.triangles);
        while let Some(t) = left.pop() {
            let long = |k: usize| (p.positions[t[k] as usize][0] - p.positions[t[(k + 1) % 3] as usize][0]).abs();
            let k = (0..3).max_by(|&a, &b| long(a).total_cmp(&long(b))).unwrap();
            if long(k) <= LONGEST {
                p.triangles.push(t);
                continue;
            }
            // (each edge is cut by its own length alone, so the triangles on both sides of it still meet)
            let [a, b, c] = [0, 1, 2].map(|i| t[(k + i) % 3]);
            let new = p.positions.len() as u32;
            fn add<const N: usize>(all: &mut Vec<[f32; N]>, a: u32, b: u32) {
                let (a, b) = (all[a as usize], all[b as usize]);
                all.push(std::array::from_fn(|i| (a[i] + b[i]) * 0.5));
            }
            add(&mut p.positions, a, b);
            add(&mut p.normals, a, b);
            add(&mut p.uvs, a, b);
            left.extend([[a, new, c], [new, b, c]]);
        }
    }
    m
}

/// How far from the middle the railings of a bridge are, or what else stands beside the cars.
pub fn free(model: &Model) -> f32 {
    let beside = |p: &&[f32; 3]| (FLOOR..110.0).contains(&p[2]) && p[1].abs() > WIDE;
    model.parts.iter().flat_map(|p| &p.positions).filter(beside).map(|p| p[1].abs()).fold(f32::MAX, f32::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Track on a circle, a sixth of it.
    fn bend(radius: f32) -> Curve {
        let turn = std::f32::consts::FRAC_PI_3;
        Curve::new([0.0; 3], 0.0, [radius * turn.sin(), radius * (1.0 - turn.cos()), 0.0], turn).unwrap()
    }

    #[test]
    fn a_bridge_gets_wider_in_a_sharp_curve_alone() {
        let straight = Curve::new([0.0; 3], 0.0, [900.0, 0.0, 0.0], 0.0).unwrap();
        for (curve, free) in [(straight, 56.0), (bend(900.0), 56.0), (bend(300.0), 79.0), (bend(300.0), f32::MAX)] {
            let r = Reach::of(&curve);
            assert!(!r.is_near(free));
            for y in [-86.0, -56.0, 0.0, 20.0, 71.0] {
                assert_eq!(r.moved(curve.length * 0.5, y, free), y);
            }
        }
        let c = bend(220.0);
        let r = Reach::of(&c);
        assert!(r.is_near(56.0));
        let [rail, truss, inner] = [56.0, 86.0, 28.0].map(|y| r.moved(c.length * 0.5, y, 56.0) - y);
        assert!(rail > 5.0 && rail < 12.0 && (truss - rail).abs() < 0.001 && (inner - rail * 0.5).abs() < 0.001, "{rail} {truss} {inner}");
        assert_eq!(r.moved(c.length * 0.5, -56.0, 56.0), -56.0 - rail);
    }

    /// The test of it all: no car meets a railing, however sharp the curve, and the game's bridge would.
    #[test]
    #[ignore = "needs the original game"]
    fn long_cars_stay_within_the_railings() {
        let assets = crate::assets::Assets::open(&crate::world::install_dir()).unwrap();
        let model = Model::load(&assets, "Bridge_pratt01_03.nif").unwrap();
        let (fine, free, long) = (finer(&model), free(&model), model.max[0] - model.min[0]);
        for radius in [180.0, 220.0, 300.0, 400.0, 500.0] {
            let c = bend(radius);
            let r = Reach::of(&c);
            assert!(r.is_near(free), "{radius}");
            let deep = |m: &Model, wide: bool| {
                let mut most = 0.0f32;
                for piece in 0..(c.length / long).ceil() as usize {
                    let place = |v: [f32; 3]| {
                        let s = (piece as f32 * long + v[0] - m.min[0]).clamp(0.0, c.length);
                        let (p, yaw) = (c.point(s / c.length), c.heading(s / c.length));
                        let y = if wide { r.moved(s, v[1], free) } else { v[1] };
                        [p[0] - yaw.sin() * y, p[1] + yaw.cos() * y, v[2]]
                    };
                    for (p, t) in m.parts.iter().flat_map(|p| p.triangles.iter().map(move |t| (p, t))) {
                        let t = t.map(|i| place(p.positions[i as usize]));
                        for (i, j) in (0..=10).flat_map(|i| (0..=10 - i).map(move |j| (i as f32 * 0.1, j as f32 * 0.1))) {
                            let v: [f32; 3] = std::array::from_fn(|k| t[0][k] * i + t[1][k] * j + t[2][k] * (1.0 - i - j));
                            if !(FLOOR..110.0).contains(&v[2]) {
                                continue;
                            }
                            for s in (0..).map(|k| k as f32 * 25.0).take_while(|s| *s < c.length) {
                                let [a, b] = [PIN, -PIN].map(|by| c.point_past(s + by));
                                let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
                                let (x, y) = (v[0] - (a[0] + b[0]) * 0.5, v[1] - (a[1] + b[1]) * 0.5);
                                let [along, off] = [x * dx + y * dy, y * dx - x * dy].map(|v| (v / dx.hypot(dy)).abs());
                                if along < END {
                                    most = most.max(WIDE - off);
                                }
                            }
                        }
                    }
                }
                most
            };
            assert!(radius > 400.0 || deep(&model, false) > 1.0, "{radius}");
            assert!(deep(&fine, true) <= 0.0, "{radius}: {}", deep(&fine, true));
        }
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_sides_of_the_games_bridges() {
        let assets = crate::assets::Assets::open(&crate::world::install_dir()).unwrap();
        let sides = |name: &str| free(&Model::load(&assets, &format!("{name}.nif")).unwrap());
        for (name, at) in [("Bridge_pratt01_03", 56.0), ("Bridge_Stone01_02", 66.0), ("Bridge_DeckGirder01_03", 79.0)] {
            assert!((sides(name) - at).abs() < 1.0, "{name}: {}", sides(name));
        }
        for open in ["Bridge_Masonry01_03", "WoodenTrestle_03"] {
            assert_eq!(sides(open), f32::MAX, "{open}");
        }
    }
}
