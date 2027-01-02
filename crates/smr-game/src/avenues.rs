//! Trees in the towns: two rows that lead up to a monument, others in line before the houses where the
//! street is wide enough, and larger ones with shrubs where the town ends. They are the trees of the map.

use crate::clutter::{ClutterSets, Instance};
use crate::earthworks::GRAVEL;
use crate::paving::{Plot, away, in_town, inside};
use crate::world::World;
use macroquad::prelude::*;

/// The rows before a monument: how far from the middle of the way, from the walls, and from tree to
/// tree, and how many there are in one at most.
const ROW: f32 = 52.0;
const FROM: f32 = 78.0;
const STEP: f32 = 66.0;
const LONG: usize = 5;
/// How wide a crown is to each side, as a part of the height of the tree.
const CROWN: f32 = 0.36;
/// What stays free between a crown by a house and the walls across the street, and around track.
const WAY: f32 = 12.0;
const TRACK: f32 = 16.0;
/// How many of the houses in a town have a tree by their side, and how many of those at its edge
/// have some behind them.
const BY_HOUSES: f32 = 0.7;
const AT_EDGE: f32 = 0.7;
/// How much of the colour of the ground their leaves take.
const SOIL: f32 = 0.4;

/// A tree or shrub to stand somewhere.
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub at: Vec2,
    pub tall: f32,
    pub shrub: bool,
    pub seed: u32,
}

impl Tree {
    fn crown(&self) -> f32 {
        self.tall * CROWN
    }
}

/// Numbers from 0 to 1, the same ones every time.
struct Chance(u32);

impl Chance {
    fn at(p: Vec2, which: u32) -> Self {
        let mix = |h: u32, v: f32| (h ^ (v.round() as i32 as u32)).wrapping_mul(0x85eb_ca6b).rotate_left(13);
        Self(mix(mix(which.wrapping_mul(0x9e37_79b9) + 1, p.x), p.y))
    }
    fn next(&mut self) -> f32 {
        self.0 = (self.0 ^ (self.0 >> 15)).wrapping_mul(0x2c1b_3c6d).wrapping_add(0x3039);
        ((self.0 >> 12) & 0xffff) as f32 / 65535.0
    }
    fn within(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next()
    }
}

/// Where the trees of a town stand. `others`: what stands there besides its houses. `lanterns`: which keep their
/// place. `ground`: whether one can grow there. `woods`: how wooded the country is there, 0 to 1.
pub fn places(
    plots: &[Plot],
    monuments: &[usize],
    others: &[Plot],
    lanterns: &[Vec3],
    ground: impl Fn(Vec2) -> bool,
    woods: impl Fn(Vec2) -> f32,
) -> Vec<Tree> {
    let mut all: Vec<Tree> = Vec::new();
    let free = |all: &[Tree], t: &Tree, own: Option<usize>, way: f32| {
        let crown = t.crown();
        !plots.iter().enumerate().any(|(n, q)| inside(q, t.at, crown + if own == Some(n) { 1.0 } else { way }))
            && !others.iter().any(|q| inside(q, t.at, crown + 6.0))
            && !lanterns.iter().any(|l| l.truncate().distance(t.at) < crown * 0.6 + 6.0)
            && !all.iter().any(|o| o.at.distance(t.at) < (crown + o.crown()) * if t.shrub || o.shrub { 0.7 } else { 0.95 })
            && ground(t.at)
            && (0..8).all(|k| ground(t.at + Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * (crown + TRACK)))
    };
    // those of rows are all alike
    let in_line = |at: Vec2| {
        let mut c = Chance::at(at, 1);
        Tree { at, tall: c.within(72.0, 80.0), shrub: false, seed: c.0 }
    };
    // the rows: each ends where something is in the way
    for plot in monuments.iter().map(|&k| &plots[k]) {
        let long = usize::from(plot[0].distance(plot[1]) < plot[1].distance(plot[2]));
        for side in [long, long + 2] {
            let (a, b) = (plot[side], plot[(side + 1) % 4]);
            let (out, along) = (away(plot, side), (b - a).normalize_or_zero());
            let row = ROW.max(a.distance(b) * 0.36);
            for x in [-row, row] {
                let of_row = all.len();
                for k in 0..LONG {
                    let at = (a + b) / 2.0 + out * (FROM + STEP * k as f32) + along * x;
                    let tree = in_line(at);
                    if !free(&all, &tree, None, 4.0) {
                        break;
                    }
                    all.push(tree);
                }
                // one alone is no row
                if all.len() == of_row + 1 {
                    all.pop();
                }
            }
        }
    }
    let middle = |p: &Plot| (p[0] + p[2]) / 2.0;
    for (n, plot) in plots.iter().enumerate().filter(|(n, _)| !monuments.contains(n)) {
        let mut c = Chance::at(middle(plot), 2);
        let town = in_town(plots, plot);
        let ahead = |side: usize, far: f32| (plot[side] + plot[(side + 1) % 4]) / 2.0 + away(plot, side) * far;
        let open = [0, 1, 2, 3].map(|k| !plots.iter().chain(others).any(|q| inside(q, ahead(k, 110.0), 60.0)));
        // the town ends where no other house stands further out that way
        let ends = [0, 1, 2, 3].map(|k| {
            let from = middle(plot);
            let far = |q: &Plot| (middle(q) - from).length() < 700.0 && (middle(q) - from).normalize_or_zero().dot(away(plot, k)) > 0.75;
            open[k] && !plots.iter().any(far)
        });
        // by the house, before the middle of its wall, so that those of a street or square are in line
        if town && c.next() < BY_HOUSES {
            let first = (c.next() * 3.99) as usize;
            let mut sides = [0, 1, 2, 3].map(|k| (first + k) % 4);
            sides.sort_by_key(|&k| !open[k]);
            for side in sides.into_iter().filter(|&k| !ends[k]) {
                let mut tree = in_line(ahead(side, 0.0));
                tree.at = ahead(side, tree.crown() + 3.0);
                if free(&all, &tree, Some(n), WAY) {
                    all.push(tree);
                    break;
                }
            }
        }
        // behind it
        for side in (0..4).filter(|&k| ends[k]) {
            let (a, b, out) = (plot[side], plot[(side + 1) % 4], away(plot, side));
            // in bare country there are few, and these are low and keep close to the house
            let woods = woods(ahead(side, 60.0));
            if c.next() > if town { AT_EDGE } else { 0.4 } * (0.55 + 0.45 * woods) {
                continue;
            }
            for k in 0..2 + (c.next() * (1.0 + 3.0 * woods)) as usize {
                let shrub = (k % 2 == 1) == (woods > 0.15);
                let tall = if shrub { c.within(24.0, 36.0) } else { c.within(62.0, 90.0 + 60.0 * woods) };
                let at = a.lerp(b, c.within(-0.3, 1.3)) + out * (tall * CROWN + c.within(4.0, 20.0 + 50.0 * woods));
                let tree = Tree { at, tall, shrub, seed: c.0 };
                if free(&all, &tree, Some(n), 5.0) {
                    all.push(tree);
                }
            }
        }
    }
    all
}

/// The ground of an industry: a square about its middle, `half_diag` from there to its corners.
pub fn ground_of([x, y]: [f32; 2], half_diag: f32) -> Plot {
    let h = half_diag * std::f32::consts::FRAC_1_SQRT_2;
    [vec2(x - h, y - h), vec2(x + h, y - h), vec2(x + h, y + h), vec2(x - h, y + h)]
}

/// Whether a tree can grow there: neither on track with its gravel nor in water nor beyond the map.
pub fn grows(world: &World, p: Vec2) -> bool {
    world.material[sample(world, p)] != GRAVEL && !world.is_wet_at(p.to_array())
}

/// How high a model is, and how wide to one side as a part of that.
fn shape(points: &[Vec3]) -> (f32, f32) {
    if points.is_empty() {
        return (0.0, 0.0);
    }
    let (low, high) = points.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| (l.min(*p), h.max(*p)));
    let size = high - low;
    // (one that hangs below its origin is measured whole)
    (high.z.max(size.z * 0.3).max(1.0), size.x.max(size.y) * 0.5 / size.z.max(1.0))
}

/// The trees with the models of the map: (0 tree / 2 shrub, model) and where they stand. Around a
/// town grow the kinds of the country about it; of these the round ones stand in it, if there are any.
pub fn planted(
    world: &World,
    sets: &ClutterSets,
    towns: &[Vec<Tree>],
    mut points: impl FnMut(&str) -> Option<Vec<Vec3>>,
) -> crate::clutter::Placement {
    let mut shapes = |list: &[crate::clutter::ClutterModel]| -> Vec<(f32, f32)> {
        list.iter().map(|m| points(&m.nif).map_or((0.0, 0.0), |p| shape(&p))).collect()
    };
    let (trees, shrubs) = (shapes(&sets.trees), shapes(&sets.shrubs));
    let round = |k: &usize| (0.27..0.62).contains(&trees[*k].1);
    let mut out: std::collections::BTreeMap<(u8, usize), Vec<Instance>> = Default::default();
    for town in towns.iter().filter(|t| !t.is_empty()) {
        let middle = town.iter().map(|t| t.at).sum::<Vec2>() / town.len() as f32;
        let near: Vec<usize> = around(world, sets, middle).into_iter().filter(|&k| trees[k].0 > 0.0).collect();
        let kinds: Vec<usize> = [near.iter().copied().filter(round).collect(), (0..trees.len()).filter(round).collect(), near]
            .into_iter()
            .find(|k: &Vec<usize>| !k.is_empty())
            .unwrap_or_default();
        // (those with a colour are trees of the desert)
        let low: Vec<usize> =
            (0..shrubs.len()).filter(|&k| shrubs[k].0 > 0.0 && sets.shrubs[k].nif.to_lowercase().starts_with("shrub")).collect();
        for t in town {
            let (kind, list, sizes, some) = if t.shrub { (2, &sets.shrubs, &shrubs, &low) } else { (0, &sets.trees, &trees, &kinds) };
            if some.is_empty() {
                continue;
            }
            let k = some[(t.seed >> 8) as usize % some.len()];
            // a wide model is kept lower, so that no crown reaches into a wall
            let tall = t.tall * (CROWN / sizes[k].1).min(1.0);
            let at = t.at.extend(world.surface_at(t.at.to_array()).0);
            let mut one = crate::clutter::single(&list[k], at.to_array(), tall / sizes[k].0, t.seed);
            // some of the colour of the ground, so that it belongs there
            let ground = soil(world, t.at);
            for (c, g) in one.tint.iter_mut().zip(ground) {
                *c += (g - *c) * SOIL;
            }
            out.entry((kind, k)).or_default().push(one);
        }
    }
    out.into_iter().collect()
}

/// The place of a point in the lists of the map.
fn sample(world: &World, p: Vec2) -> usize {
    let g = world.to_grid(p.to_array()).map(|v| v.round().clamp(0.0, world.grid as f32 - 1.0) as usize);
    world.index(g[0], g[1])
}

/// The colour of the ground there, 0 to 1.
fn soil(world: &World, p: Vec2) -> [f32; 3] {
    world.tint.get(sample(world, p)).map_or([1.0; 3], |c| c.map(|v| v as f32 / 255.0))
}

/// How wooded the country around a place is: 1 from an eighth of it on.
pub fn woods(world: &World, p: Vec2) -> f32 {
    const NEAR: f32 = 900.0;
    let around = (0..150).map(|k| p + Vec2::from_angle(k as f32 * 2.4) * (NEAR * (k as f32 / 150.0).sqrt()));
    let trees = around.filter(|&q| world.clutter_tree.get(sample(world, q)).is_some_and(|&t| t > 1)).count();
    (trees as f32 / 20.0).min(1.0)
}

/// The kinds of trees that grow around a place.
fn around(world: &World, sets: &ClutterSets, p: Vec2) -> Vec<usize> {
    const FAR: f32 = 1800.0;
    let mut found = Vec::new();
    if world.clutter_tree.len() == world.grid * world.grid {
        for k in 0..900 {
            let at = p + Vec2::from_angle(k as f32 * 2.4) * (FAR * (k as f32 / 900.0).sqrt());
            let uid = world.clutter_tree[sample(world, at)];
            if let Some(k) = sets.trees.iter().position(|m| m.uid == uid)
                && !found.contains(&k)
            {
                found.push(k);
            }
        }
    }
    found.sort_unstable();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn house(x: f32, y: f32, wide: f32, deep: f32) -> Plot {
        [vec2(x, y), vec2(x + wide, y), vec2(x + wide, y + deep), vec2(x, y + deep)]
    }

    #[test]
    fn trees_keep_off_walls_track_and_each_other() {
        let mut plots: Vec<Plot> =
            (0..5).flat_map(|r| (0..5).map(move |c| house(c as f32 * 140.0, r as f32 * 140.0, 80.0, 80.0))).collect();
        plots.push(house(900.0, 300.0, 180.0, 50.0));
        let track = |p: Vec2| (p.y - 250.0).abs() > 20.0;
        let yard = ground_of([900.0, 500.0], 90.0);
        let all = places(&plots, &[25], &[yard], &[], track, |_| 1.0);
        assert!(all.len() > 25, "{}", all.len());
        for (n, t) in all.iter().enumerate() {
            assert!(!plots.iter().any(|p| inside(p, t.at, t.crown())), "{t:?}");
            assert!(!inside(&yard, t.at, t.crown()));
            assert!((t.at.y - 250.0).abs() > 20.0 + t.crown());
            assert!(all[..n].iter().all(|o| o.at.distance(t.at) > 0.6 * (o.crown() + t.crown())));
        }
        // fewer in bare country
        assert!(places(&plots, &[25], &[yard], &[], track, |_| 0.0).len() < all.len());
        // the same ones again
        let again = places(&plots, &[25], &[yard], &[], track, |_| 1.0);
        assert!(all.iter().zip(&again).all(|(a, b)| a.at == b.at && a.seed == b.seed) && all.len() == again.len());
    }

    #[test]
    fn two_rows_lead_to_a_monument() {
        let all = places(&[house(0.0, 0.0, 200.0, 40.0)], &[0], &[], &[], |_| true, |_| 1.0);
        assert_eq!(all.len(), 4 * LONG);
        assert!(all.chunks(LONG).all(|row| row.iter().all(|t| (t.at.x - row[0].at.x).abs() < 0.01)));
    }
}
