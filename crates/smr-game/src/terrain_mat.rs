//! Terrain materials as the original builds them:
//! atlas plane-1 colour -> one of 38 materials, cliff projection flip by slope,
//! 5x5 weight kernel per grid sample, at most 6 materials per triangle, and
//! triangles batched by their material set.

use crate::world::World;

/// Palette and texture names, indexed by material.
pub const MATERIALS: [([u8; 3], &str); 38] = [
    ([0, 204, 0], "Grass_Patch01.dds"),
    ([0, 153, 0], "Grass_Detail01.dds"),
    ([255, 128, 0], "Grass_Rocky01.dds"),
    ([255, 153, 0], "Grass_Rocky02.dds"),
    ([0, 178, 0], "Grass_transition01.dds"),
    ([255, 255, 0], "Sand.dds"),
    ([153, 255, 0], "sand2.dds"),
    ([204, 255, 0], "Beach_Grassy01.dds"),
    ([204, 204, 204], "Mountain01.dds"),
    ([229, 229, 229], "Ice_Mountain01.dds"),
    ([178, 178, 178], "Mountain3.dds"),
    ([255, 255, 255], "Ice01.dds"),
    ([229, 229, 255], "snow2.dds"),
    ([153, 128, 102], "dirt.dds"),
    ([178, 153, 128], "dirt2.dds"),
    ([128, 128, 128], "gravel.dds"),
    ([255, 0, 0], "brick_red.dds"),
    ([255, 0, 26], "brick_red.dds"),
    ([128, 0, 0], "cliff.dds"),
    ([128, 0, 26], "cliff.dds"),
    ([128, 26, 0], "cliff2.dds"),
    ([128, 26, 26], "cliff2.dds"),
    ([128, 51, 0], "cliff3.dds"),
    ([128, 51, 26], "cliff3.dds"),
    ([0, 255, 26], "ForestGrass.dds"),
    ([0, 255, 51], "grass_long.dds"),
    ([0, 255, 77], "grass_yellow.dds"),
    ([0, 255, 102], "grass_yellow2.dds"),
    ([153, 102, 0], "CrackedDesertGround.dds"),
    ([153, 102, 26], "CrackedDesertGround2.dds"),
    ([204, 0, 0], "DesertCliff.dds"),
    ([204, 0, 26], "DesertCliff.dds"),
    ([178, 0, 0], "DesertCliff2.dds"),
    ([178, 0, 26], "DesertCliff2.dds"),
    ([178, 128, 0], "Shrub_Ground2.dds"),
    ([153, 102, 128], "Road.dds"),
    ([153, 102, 102], "city_stone.dds"),
    ([153, 102, 77], "Vineyard_cobblestone.dds"),
];

/// Normal map of each material (table, filled).
pub const NORMALS: [&str; 38] = {
    const GRASS: &str = "Grass_normal.dds";
    const DIRT: &str = "dirt_normal.dds";
    const ROCK: &str = "Mountain01_normal.dds";
    const CLIFF: &str = "cliff_normal.dds";
    const DESERT: &str = "desertCliff_normal.dds";
    const DESERT2: &str = "desertCliff2_normal.dds";
    [
        GRASS,
        GRASS,
        DIRT,
        DIRT,
        DIRT,
        DIRT,
        DIRT,
        GRASS,
        ROCK,
        ROCK,
        ROCK,
        DIRT,
        DIRT,
        DIRT,
        "dirt2_normal.dds",
        DIRT,
        CLIFF,
        CLIFF,
        CLIFF,
        CLIFF,
        CLIFF,
        CLIFF,
        CLIFF,
        CLIFF,
        DIRT,
        GRASS,
        GRASS,
        GRASS,
        "CrackedDesertGround_normal.dds",
        "CrackedDesertGround2_normal.dds",
        DESERT,
        DESERT,
        DESERT2,
        DESERT2,
        "shrub_ground_normal.dds",
        DIRT,
        DIRT,
        "Vineyard_cobblestone_NORM.dds",
    ]
};

pub const ROAD: u8 = 35;
/// Under a city's buildings, and where one stood.
pub const CITY_STONE: u8 = 36;
pub const CITY_LEFT: u8 = 2;
/// Most materials one triangle may blend (ps_2_0 path).
pub const MAX_PER_TRIANGLE: usize = 6;
/// `fTerrainTextureScale` = 1 / (spacing * 10): a texture repeats every 10 samples.
pub const TEXTURE_SCALE: f32 = 1.0 / 640.0;

/// Cliff materials come in pairs: even = XZ projection, odd = YZ projection.
pub fn is_cliff(m: u8) -> bool {
    matches!(m, 16..=23 | 30..=33)
}

/// Texture projection: 0 = top-down (x, -y), 1 = (x, z), 2 = (y, z).
pub fn uv_mode(m: u8) -> u8 {
    if is_cliff(m) { 1 + (m & 1) } else { 0 }
}

/// Material index for an atlas colour: exact palette entry, else the nearest one
/// (the game rounds byte/255 onto an 11^3 lookup, which lands on the same entry).
pub fn material_of(c: [u8; 3]) -> u8 {
    let mut best = (u32::MAX, 0u8);
    for (i, (k, _)) in MATERIALS.iter().enumerate() {
        let d: u32 = (0..3).map(|j| (k[j] as i32 - c[j] as i32).unsigned_abs().pow(2)).sum();
        if d < best.0 {
            best = (d, i as u8);
        }
    }
    best.1
}

/// Cliff projection follows the slope: YZ when the slope faces along x.
pub fn flip_cliff(m: u8, n: [f32; 3]) -> u8 {
    if !is_cliff(m) {
        return m;
    }
    let even = m & !1;
    if n[1].abs() <= n[0].abs() { even + 1 } else { even }
}

/// 5x5 kernels (general, road), row-major dy, dx in -2..=2.
const K_GENERAL: [u8; 25] = [0, 3, 5, 3, 0, 3, 16, 25, 16, 3, 5, 25, 40, 25, 5, 3, 16, 25, 16, 3, 0, 3, 5, 3, 0];
const K_ROAD: [u8; 25] = [0, 0, 0, 0, 0, 0, 3, 25, 0, 0, 0, 25, 201, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Per-sample material weights (sparse, unnormalised, 0..=255 each).
pub struct Weights {
    pub per_sample: Vec<Vec<(u8, u8)>>,
}

pub fn sample_materials(world: &World, normal: &dyn Fn(usize, usize) -> [f32; 3]) -> Vec<u8> {
    let mut mats = vec![0u8; world.grid * world.grid];
    for r in 0..world.grid {
        for c in 0..world.grid {
            let i = world.index(c, r);
            mats[i] = flip_cliff(material_of(world.material[i]), normal(c, r));
        }
    }
    mats
}

pub fn weights(mats: &[u8]) -> Weights {
    let mut per_sample = Vec::with_capacity(mats.len());
    for r in 0..mats.len().isqrt() {
        for c in 0..mats.len().isqrt() {
            per_sample.push(sample_weights(mats, c, r));
        }
    }
    Weights { per_sample }
}

/// Only those of samples in columns and rows `a..b` and of the two around them that the kernel
/// reaches, worked out on all cores; the others have none.
pub fn weights_within(world: &World, (a, b): (usize, usize)) -> Weights {
    let n = world.grid;
    let rows = |more: usize| (a.saturating_sub(more)..(b + more).min(n)).collect::<Vec<_>>();
    let mut mats = vec![0u8; n * n];
    let wide = rows(4);
    let one = |&r: &usize| wide.iter().map(|&c| flip_cliff(material_of(world.material[r * n + c]), world.slope(c, r))).collect::<Vec<_>>();
    for (r, row) in wide.iter().zip(crate::crew::map(&wide, one)) {
        mats[r * n + wide[0]..][..row.len()].copy_from_slice(&row);
    }
    let mut per_sample = vec![Vec::new(); n * n];
    let near = rows(2);
    let blends = crate::crew::map(&near, |&r| near.iter().map(|&c| sample_weights(&mats, c, r)).collect::<Vec<_>>());
    for (r, row) in near.iter().zip(blends) {
        near.iter().zip(row).for_each(|(c, w)| per_sample[r * n + c] = w);
    }
    Weights { per_sample }
}

/// 5×5 kernel blend of the materials around sample (c, r).
fn sample_weights(mats: &[u8], c: usize, r: usize) -> Vec<(u8, u8)> {
    let n = mats.len().isqrt();
    let mut acc = [0u16; 38];
    let (c, r) = (c as i32, r as i32);
    for dy in -2..=2i32 {
        for dx in -2..=2i32 {
            let (cc, rr) = ((c + dx).clamp(0, n as i32 - 1), (r + dy).clamp(0, n as i32 - 1));
            let m = mats[rr as usize * n + cc as usize];
            let k = ((dy + 2) * 5 + dx + 2) as usize;
            acc[m as usize] += if m == ROAD { K_ROAD[k] } else { K_GENERAL[k] } as u16;
        }
    }
    acc.iter().enumerate().filter(|(_, w)| **w > 0).map(|(m, w)| (m as u8, (*w).min(255) as u8)).collect()
}

/// Recompute the materials and weights of samples in columns `c0..c1`, rows `r0..r1`
/// (weights two samples further, where the kernel reaches).
pub fn update_region(
    world: &World,
    normal: &dyn Fn(usize, usize) -> [f32; 3],
    mats: &mut [u8],
    w: &mut Weights,
    (c0, c1, r0, r1): (usize, usize, usize, usize),
) {
    for r in r0..r1.min(world.grid) {
        for c in c0..c1.min(world.grid) {
            let i = world.index(c, r);
            mats[i] = flip_cliff(material_of(world.material[i]), normal(c, r));
        }
    }
    for r in r0.saturating_sub(2)..(r1 + 2).min(world.grid) {
        for c in c0.saturating_sub(2)..(c1 + 2).min(world.grid) {
            w.per_sample[world.index(c, r)] = sample_weights(mats, c, r);
        }
    }
}

impl Weights {
    pub fn get(&self, i: usize, m: u8) -> u8 {
        self.per_sample[i].iter().find(|(k, _)| *k == m).map_or(0, |(_, w)| *w)
    }

    fn distance(&self, a: usize, b: usize) -> u32 {
        let mut d = 0u32;
        for &(m, w) in &self.per_sample[a] {
            d += (w as i32 - self.get(b, m) as i32).pow(2) as u32;
        }
        for &(m, w) in &self.per_sample[b] {
            if self.get(a, m) == 0 {
                d += (w as u32).pow(2);
            }
        }
        d
    }

    /// Materials of a triangle, a bit each, dropping the weakest (least sum of squares) beyond 6.
    pub fn triangle_set(&self, tri: [usize; 3]) -> u64 {
        let mut set = tri.iter().flat_map(|&v| &self.per_sample[v]).fold(0u64, |s, p| s | 1 << p.0);
        while set.count_ones() as usize > MAX_PER_TRIANGLE {
            let weight = |m: &u8| tri.iter().map(|&v| (self.get(v, *m) as u32).pow(2)).sum::<u32>();
            let weakest = materials(set).min_by_key(weight).unwrap_or(0);
            set &= !(1 << weakest);
        }
        set
    }
}

/// The materials of a set of bits, in order.
pub fn materials(set: u64) -> impl Iterator<Item = u8> {
    (0..64u8).filter(move |m| set >> m & 1 == 1)
}

/// Two triangles per quad, split along the diagonal whose corners blend more alike.
pub fn quad_triangles(w: &Weights, c: usize, r: usize) -> [[usize; 3]; 2] {
    square_triangles(w, c, r, 1)
}

/// The same of a square of `step` samples a side.
fn square_triangles(w: &Weights, c: usize, r: usize, step: usize) -> [[usize; 3]; 2] {
    let n = w.per_sample.len().isqrt();
    let i = |c, r| r * n + c;
    let (a, b, cc, d) = (i(c, r), i(c + step, r), i(c, r + step), i(c + step, r + step));
    if w.distance(a, d) <= w.distance(b, cc) { [[a, b, d], [a, d, cc]] } else { [[a, b, cc], [b, d, cc]] }
}

/// Triangles of the whole grid grouped by material set.
pub fn batches(w: &Weights) -> Vec<(Vec<u8>, Vec<[usize; 3]>)> {
    let n = w.per_sample.len().isqrt() - 1;
    batches_region(w, (0, n, 0, n), 1)
}

/// Triangles of the quads in columns `c0..c1`, rows `r0..r1` grouped by material set; `step`
/// samples along a side of them.
pub fn batches_region(w: &Weights, (c0, c1, r0, r1): (usize, usize, usize, usize), step: usize) -> Vec<(Vec<u8>, Vec<[usize; 3]>)> {
    let mut out: Vec<(u64, Vec<[usize; 3]>)> = Vec::new();
    // neighbours mostly share their set
    let mut last = 0;
    let side = w.per_sample.len().isqrt() - 1;
    for r in (r0..r1.min(side)).step_by(step) {
        for c in (c0..c1.min(side)).step_by(step) {
            for t in square_triangles(w, c, r, step) {
                let set = w.triangle_set(t);
                if out.get(last).is_none_or(|b| b.0 != set) {
                    last = out.iter().position(|b| b.0 == set).unwrap_or_else(|| {
                        out.push((set, Vec::new()));
                        out.len() - 1
                    });
                }
                out[last].1.push(t);
            }
        }
    }
    merge_subsets(out).into_iter().map(|(set, tris)| (materials(set).collect(), tris)).collect()
}

/// Fold each set into a larger set that contains it, so fewer batches are drawn
/// (a triangle then blends the extra materials at zero weight).
fn merge_subsets(mut list: Vec<(u64, Vec<[usize; 3]>)>) -> Vec<(u64, Vec<[usize; 3]>)> {
    list.sort_by_key(|b| std::cmp::Reverse((b.0.count_ones(), b.1.len())));
    let mut out: Vec<(u64, Vec<[usize; 3]>)> = Vec::new();
    for (set, tris) in list {
        match out.iter_mut().find(|(big, _)| set & !big == 0) {
            Some((_, t)) => t.extend(tris),
            None => out.push((set, tris)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the original game"]
    fn a_part_of_the_map_is_blended_like_all_of_it() {
        let world = World::load_layout(&crate::world::install_dir(), "Germany", Default::default()).unwrap();
        let all = weights(&sample_materials(&world, &|c, r| world.slope(c, r)));
        for (a, b) in [(60, 541), (0, 100), (550, 601)] {
            let part = weights_within(&world, (a, b));
            assert!((a..b).all(|r| (a..b).all(|c| part.per_sample[world.index(c, r)] == all.per_sample[world.index(c, r)])));
        }
    }

    #[test]
    fn palette_and_projection() {
        assert_eq!(material_of([0, 204, 0]), 0);
        assert_eq!(material_of([230, 230, 230]), 9);
        assert_eq!(material_of([0, 255, 76]), 26);
        assert_eq!(uv_mode(18), 1);
        assert_eq!(uv_mode(19), 2);
        assert_eq!(uv_mode(5), 0);
        // slope facing along x -> YZ projection (odd)
        assert_eq!(flip_cliff(18, [0.9, 0.1, 0.4]), 19);
        assert_eq!(flip_cliff(19, [0.1, 0.9, 0.4]), 18);
        assert_eq!(K_GENERAL.iter().map(|&k| k as u32).sum::<u32>(), 248);
    }

    #[test]
    #[ignore = "needs the original game"]
    fn us_east_batches_respect_the_limit() {
        let install = crate::world::install_dir();
        let Ok(world) = World::load_us_east(&install) else { return };
        let mats = sample_materials(&world, &|_, _| [0.0, 0.0, 1.0]);
        let w = weights(&mats);
        let b = batches(&w);
        assert!(b.iter().map(|b| &b.0).all(|k| !k.is_empty() && k.len() <= MAX_PER_TRIANGLE));
        let tris: usize = b.iter().map(|b| &b.1).map(|v| v.len()).sum();
        assert_eq!(tris, (world.grid - 1) * (world.grid - 1) * 2);
        eprintln!("{} material sets", b.len());
    }
}
