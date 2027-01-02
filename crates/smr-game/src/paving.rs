//! The streets of the towns. The original lays the same stones under all of a town; here the ground
//! knows how far it is to the next house, by which its shader draws a pavement along the walls, a
//! kerb and a street between the houses.

use crate::earthworks::GRAVEL;
use crate::world::{SPACING, World};
use macroquad::prelude::*;
use std::hash::{Hash, Hasher};

/// The side of the picture of the whole map, and how far from a house it still knows the way.
const SIDE: usize = 4096;
pub const FAR: f32 = 160.0;
/// How far into a house it knows the way back out.
const IN: f32 = 20.0;
/// Houses nearer to each other than about three of these share one pavement.
const JOIN: f32 = 7.0;
/// How wide the pavement around a landmark is; that of a house is a third of it.
const AROUND: f32 = 20.0;
/// Half of the widest street: what lies farther from the houses on both sides is open ground.
const HALF: f32 = 58.0;

/// The ground a house stands on: its corners, one after another.
pub type Plot = [Vec2; 4];

/// How the streets of the towns are laid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Laid {
    /// How far from the middle of a large town out to a village there are set stones, pavements with
    /// a kerb, and asphalt: 0 nowhere, 1 everywhere. Before the stones comes broken stone.
    pub stones: f32,
    pub walks: f32,
    pub asphalt: f32,
    /// The colours of the stones, of the pavements, of broken stone and of plain earth.
    pub color: [f32; 3],
    pub flags: [f32; 3],
    pub broken: [f32; 3],
    pub earth: [f32; 3],
}

pub struct Paving {
    pub sheet: Texture2D,
    /// The size of a dot on the map, and half the map's.
    dot: f32,
    half: f32,
    /// Of each town what it was drawn for, and where.
    towns: Vec<(u64, [usize; 4])>,
    /// The houses and the track all of it was drawn for last.
    of: Option<(u64, u64)>,
    /// The track it was drawn for, and what that leaves of the ground of each town.
    track: (u64, Vec<u64>),
}

/// A town as one: the corners of the ground it draws on, the part of a large town it is, its middle, and
/// how far most of it reaches.
struct Whole {
    low: Vec2,
    high: Vec2,
    size: f32,
    middle: Vec2,
    reach: f32,
}

impl Whole {
    fn of(plots: &[Plot]) -> Option<Self> {
        let corners = || plots.iter().flatten().copied();
        let middles = || plots.iter().map(|p| (p[0] + p[2]) / 2.0);
        let count = plots.len().max(1) as f32;
        let middle = middles().sum::<Vec2>() / count;
        Some(Self {
            low: corners().reduce(Vec2::min)? - FAR,
            high: corners().reduce(Vec2::max)? + FAR,
            size: (count / 60.0).min(1.0),
            middle,
            reach: 1.6 * (middles().map(|p| p.distance_squared(middle)).sum::<f32>() / count).sqrt().max(1.0),
        })
    }

    fn meet(a: &Option<Self>, b: &Option<Self>) -> bool {
        a.as_ref().zip(b.as_ref()).is_some_and(|(a, b)| a.low.cmple(b.high).all() && b.low.cmple(a.high).all())
    }
}

impl Paving {
    pub fn new(world: &World) -> Self {
        let wide = world.grid as f32 * SPACING;
        let sheet = Texture2D::from_rgba8(SIDE as u16, SIDE as u16, &vec![0; SIDE * SIDE * 4]);
        sheet.set_filter(FilterMode::Linear);
        Self { sheet, dot: wide / SIDE as f32, half: wide / 2.0, towns: Vec::new(), of: None, track: (0, Vec::new()) }
    }

    /// One over the width of the map, for the shader.
    pub fn scale(&self) -> f32 {
        0.5 / self.half
    }

    /// Draw the towns anew that have changed; `towns` has the houses of each and stands for `of`, `squares`
    /// has its landmark.
    /// `track` stands for all track there is: none of it is paved over.
    pub fn lay(&mut self, world: &World, towns: &[Vec<Plot>], squares: &[Option<[f32; 2]>], of: u64, track: u64) {
        if self.of.replace((of, track)) == Some((of, track)) {
            return;
        }
        if self.track.0 != track || self.track.1.len() != towns.len() {
            self.track = (track, towns.iter().map(|plots| ground(world, plots, FAR)).collect());
        }
        self.towns.resize(towns.len(), (0, [0; 4]));
        let whole: Vec<Option<Whole>> = towns.iter().map(|plots| Whole::of(plots)).collect();
        for (n, ((plots, was), ground)) in towns.iter().zip(&mut self.towns).zip(&self.track.1).enumerate() {
            let mut now = std::hash::DefaultHasher::new();
            plots.iter().flatten().for_each(|p| [p.x.to_bits(), p.y.to_bits()].hash(&mut now));
            ground.hash(&mut now);
            // (those close by have a part of the same ground)
            let beside: Vec<usize> = (0..towns.len()).filter(|&k| k != n && Whole::meet(&whole[n], &whole[k])).collect();
            beside.iter().flat_map(|&k| towns[k].iter().flatten()).for_each(|p| [p.x.to_bits(), p.y.to_bits()].hash(&mut now));
            let now = now.finish();
            if was.0 == now {
                continue;
            }
            let bounds = |p: Vec2| (p + self.half) / self.dot;
            let low = plots.iter().flatten().copied().reduce(Vec2::min).map_or(Vec2::ZERO, |p| bounds(p - FAR));
            let high = plots.iter().flatten().copied().reduce(Vec2::max).map_or(Vec2::ZERO, |p| bounds(p + FAR));
            let clip = |v: f32| (v.max(0.0) as usize).min(SIDE);
            let own = [clip(low.x), clip(low.y), clip(high.x.ceil()), clip(high.y.ceil())];
            let mut all = own;
            // over what was there before
            if plots.is_empty() {
                all = was.1;
            } else if was.1[2] > was.1[0] {
                all = [all[0].min(was.1[0]), all[1].min(was.1[1]), all[2].max(was.1[2]), all[3].max(was.1[3])];
            }
            let (wide, tall) = (all[2] - all[0], all[3] - all[1]);
            if wide > 0 && tall > 0 {
                let from = vec2(all[0] as f32, all[1] as f32) * self.dot - self.half;
                let mut near = distances(&together(plots), from, wide, tall, self.dot);
                // each spot belongs to the town whose houses are nearest, also where this one was before
                let to = from + vec2(wide as f32, tall as f32) * self.dot;
                let meets = |t: &Whole| t.low.cmple(to).all() && t.high.cmpge(from).all();
                let mut of = vec![n; near.len()];
                for k in (0..towns.len()).filter(|&k| k != n && whole[k].as_ref().is_some_and(meets)) {
                    let others = distances(&together(&towns[k]), from, wide, tall, self.dot);
                    for ((d, of), o) in near.iter_mut().zip(&mut of).zip(others) {
                        if o < *d {
                            (*d, *of) = (o, k);
                        }
                    }
                }
                // (a village has no such place)
                let mark = |k: usize| {
                    let at = Vec2::from((*squares.get(k)?)?);
                    let middle = |p: &Plot| (p[0] + p[2]) * 0.5;
                    let near = |a: &&Plot, b: &&Plot| middle(a).distance_squared(at).total_cmp(&middle(b).distance_squared(at));
                    towns[k].iter().min_by(near).filter(|_| whole[k].as_ref().is_some_and(|t| t.size > 0.45)).copied()
                };
                let marks: Vec<Option<Plot>> = (0..towns.len()).map(mark).collect();
                let between = between(&near, wide, self.dot);
                let mut bytes = Vec::with_capacity(wide * tall * 4);
                for (k, d) in near.iter().enumerate() {
                    let p = from + (vec2((k % wide) as f32, (k / wide) as f32) + 0.5) * self.dot;
                    let (size, middle, reach) = whole[of[k]].as_ref().map_or((0.0, p, 1.0), |t| (t.size * 255.0, t.middle, t.reach));
                    // above a half the pavement of the landmark, below it whether this is between houses
                    let square = marks[of[k]].map_or(0.0, |plot| (1.0 - 0.5 * outside(&plot, p) / AROUND).clamp(0.0, 1.0));
                    let last = if square < 0.5 { (0.45 * between[k]).max(0.5 - 8.0 * (0.5 - square)) } else { square };
                    let on = if *d < FAR { free(world, p) } else { 0.0 };
                    bytes.extend([
                        (on * 255.0) as u8,
                        ((d + IN) / (FAR + IN) * 255.0) as u8,
                        (size * (1.0 - 0.6 * (p.distance(middle) / reach).min(1.0).powi(2))) as u8,
                        (last * 255.0) as u8,
                    ]);
                }
                let image = Image { bytes, width: wide as u16, height: tall as u16 };
                self.sheet.update_part(&image, all[0] as i32, all[1] as i32, wide as i32, tall as i32);
            }
            *was = (now, own);
        }
    }
}

/// Stands for where there is track on the ground of a town, so far around its houses.
pub fn ground(world: &World, plots: &[Plot], around: f32) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    let corners = || plots.iter().flatten().copied();
    if let (Some(low), Some(high)) = (corners().reduce(Vec2::min), corners().reduce(Vec2::max)) {
        let on = |p: Vec2| world.to_grid(p.to_array()).map(|v| v.clamp(0.0, world.grid as f32 - 1.0) as usize);
        let ([c0, r0], [c1, r1]) = (on(low - around), on(high + around));
        for (r, c) in (r0.min(r1)..=r0.max(r1)).flat_map(|r| (c0.min(c1)..=c0.max(c1)).map(move |c| (r, c))) {
            (world.material[world.index(c, r)] == GRAVEL).hash(&mut h);
        }
    }
    h.finish()
}

/// Those of `others` that are near the houses, `within` that far.
pub fn near<'a>(plots: &[Plot], others: impl IntoIterator<Item = &'a Plot>, within: f32) -> Vec<Plot> {
    let corners = || plots.iter().flatten().copied();
    let (Some(low), Some(high)) = (corners().reduce(Vec2::min), corners().reduce(Vec2::max)) else { return Vec::new() };
    let near = |p: &Vec2| p.cmpge(low - within).all() && p.cmple(high + within).all();
    others.into_iter().filter(|plot| plot.iter().any(near)).copied().collect()
}

/// The houses of the other towns near those of town `n`.
pub fn neighbours(towns: &[Vec<Plot>], n: usize, within: f32) -> Vec<Plot> {
    near(&towns[n], towns.iter().enumerate().filter(|(k, _)| *k != n).flat_map(|(_, all)| all), within)
}

/// The houses that make up the town. A hut on its own has no street.
fn together(plots: &[Plot]) -> Vec<Plot> {
    plots.iter().filter(|p| in_town(plots, p)).copied().collect()
}

/// Whether a house has at least two of the others nearby.
pub fn in_town(plots: &[Plot], house: &Plot) -> bool {
    const NEARBY: f32 = 260.0;
    let middle = |p: &Plot| (p[0] + p[2]) / 2.0;
    plots.iter().filter(|o| middle(o).distance(middle(house)) < NEARBY).count() > 2
}

/// How much of the ground there can be paved: all but track with its gravel, and water.
fn free(world: &World, p: Vec2) -> f32 {
    let last = world.grid - 1;
    let g = world.to_grid(p.to_array()).map(|v| v.clamp(0.0, last as f32));
    let [c, r] = g.map(|v| v as usize);
    let (fx, fy) = (g[0].fract(), g[1].fract());
    let at = |c: usize, r: usize| {
        let (c, r) = (c.min(last), r.min(last));
        f32::from(world.material[world.index(c, r)] != GRAVEL && !world.is_wet(c, r))
    };
    let top = at(c, r) * (1.0 - fx) + at(c + 1, r) * fx;
    let low = at(c, r + 1) * (1.0 - fx) + at(c + 1, r + 1) * fx;
    top * (1.0 - fy) + low * fy
}

/// Which dots lie between houses (1) and which beyond the last of them (0): the houses grown by half a
/// street and shrunk by the same again, which leaves the gaps between them filled.
fn between(near: &[f32], wide: usize, dot: f32) -> Vec<f32> {
    let tall = near.len() / wide;
    // the squares of the ways to the open ground: first along the columns, then along the rows
    let most = (wide + tall) as f32;
    let mut way: Vec<f32> = near.iter().map(|d| if *d > HALF { 0.0 } else { most }).collect();
    for k in wide..way.len() {
        way[k] = way[k].min(way[k - wide] + 1.0);
    }
    for k in (0..way.len() - wide).rev() {
        way[k] = way[k].min(way[k + wide] + 1.0);
    }
    let reach = (HALF / dot).ceil() as usize;
    let mut all = Vec::with_capacity(way.len());
    for row in way.chunks(wide) {
        for x in 0..wide {
            // (no farther than half a street is asked for)
            let mut best = row[x] * row[x];
            for step in 1..=reach {
                let off = (step * step) as f32;
                if off >= best {
                    break;
                }
                let side = |x: Option<&f32>| x.map_or(f32::INFINITY, |v| v * v + off);
                best = best.min(side(x.checked_sub(step).map(|x| &row[x]))).min(side(row.get(x + step)));
            }
            all.push(((best.sqrt() * dot - HALF + 10.0) / 8.0).clamp(0.0, 1.0));
        }
    }
    all
}

/// How far a place is from the walls of a house; less than nothing inside.
fn outside(plot: &Plot, p: Vec2) -> f32 {
    let (along, up) = (plot[1] - plot[0], plot[3] - plot[0]);
    let p = p - plot[0];
    let (u, v) = (p.dot(along.normalize_or_zero()), p.dot(up.normalize_or_zero()));
    let (u, v) = ((-u).max(u - along.length()), (-v).max(v - up.length()));
    vec2(u.max(0.0), v.max(0.0)).length() + u.max(v).min(0.0)
}

/// How far it is from each dot to the next house, up to `FAR`; less than nothing inside of one. The
/// ways to several houses melt into one, so that a row of them has one straight pavement.
fn distances(plots: &[Plot], from: Vec2, wide: usize, tall: usize, dot: f32) -> Vec<f32> {
    let mut near = vec![0.0f32; wide * tall];
    for plot in plots {
        let low = ((plot.iter().copied().reduce(Vec2::min).unwrap() - FAR - from) / dot).max(Vec2::ZERO);
        let top = ((plot.iter().copied().reduce(Vec2::max).unwrap() + FAR - from) / dot).ceil().max(Vec2::ZERO);
        for y in low.y as usize..(top.y as usize).min(tall) {
            for x in low.x as usize..(top.x as usize).min(wide) {
                let d = outside(plot, from + (vec2(x as f32, y as f32) + 0.5) * dot);
                near[y * wide + x] += (-d.max(-IN) / JOIN).exp();
            }
        }
    }
    near.iter_mut().for_each(|n| *n = (-JOIN * n.ln()).clamp(-IN, FAR));
    near
}

/// The way out of a house over one of its sides.
pub(crate) fn away(plot: &Plot, side: usize) -> Vec2 {
    let middle = (plot[0] + plot[2]) / 2.0;
    let out = (plot[(side + 1) % 4] - plot[side]).perp().normalize_or_zero();
    if out.dot(plot[side] - middle) > 0.0 { out } else { -out }
}

/// Whether a point is on a plot, or that near to it. A model without a size is nowhere.
pub fn inside(plot: &Plot, p: Vec2, near: f32) -> bool {
    plot[0].distance_squared(plot[2]) > 1.0 && (0..4).all(|k| away(plot, k).dot(p - plot[k]) < near)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hut_on_its_own_has_no_street() {
        let house = |x: f32| [vec2(x, 0.0), vec2(x + 80.0, 0.0), vec2(x + 80.0, 60.0), vec2(x, 60.0)];
        assert_eq!(together(&[0.0, 120.0, 240.0, 900.0].map(house)).len(), 3);
    }

    #[test]
    fn a_street_lies_between_houses() {
        let house = |x: f32| [vec2(x, 200.0), vec2(x + 80.0, 200.0), vec2(x + 80.0, 400.0), vec2(x, 400.0)];
        let (wide, tall, dot) = (200, 150, 4.0);
        let found = between(&distances(&[200.0, 340.0].map(house), Vec2::ZERO, wide, tall, dot), wide, dot);
        let at = |x: f32, y: f32| found[(y / dot) as usize * wide + (x / dot) as usize];
        assert_eq!(at(310.0, 300.0), 1.0);
        // beside them, before them and out in the country
        assert_eq!([at(170.0, 300.0), at(450.0, 300.0), at(240.0, 170.0), at(700.0, 100.0)], [0.0; 4]);
    }

    #[test]
    fn towns_close_together_know_of_each_other() {
        let house = |x: f32| [vec2(x, 0.0), vec2(x + 80.0, 0.0), vec2(x + 80.0, 60.0), vec2(x, 60.0)];
        let towns = [vec![house(0.0), house(120.0)], vec![house(300.0), house(900.0)], Vec::new()];
        assert_eq!(neighbours(&towns, 0, 150.0), [house(300.0)]);
        assert_eq!(neighbours(&towns, 1, 150.0), [house(120.0)]);
        assert!(neighbours(&towns, 0, 50.0).is_empty() && neighbours(&towns, 2, 150.0).is_empty());
        let [a, b, c] = [&towns[0], &towns[1], &towns[2]].map(|t| Whole::of(t));
        assert!(Whole::meet(&a, &b) && !Whole::meet(&a, &c));
    }

    #[test]
    fn the_way_to_the_next_house() {
        let turned = |p: Vec2| Vec2::from_angle(0.5).rotate(p) + 300.0;
        let house = [vec2(0.0, 0.0), vec2(100.0, 0.0), vec2(100.0, 50.0), vec2(0.0, 50.0)].map(turned);
        let near = distances(&[house], Vec2::ZERO, 100, 100, 6.0);
        let at = |p: Vec2| {
            let d = turned(p) / 6.0;
            near[d.y as usize * 100 + d.x as usize]
        };
        assert_eq!((at(vec2(50.0, 25.0)), near[0]), (-IN, FAR));
        assert!((at(vec2(50.0, -40.0)) - 40.0).abs() < 7.0);
        assert!((at(vec2(140.0, 25.0)) - 40.0).abs() < 7.0);
    }
}
