//! A place of its own on the picture for every face of a car. Neighbours of the same part are folded
//! flat together into patches, so a rolled sheet or a bent rail stays in one piece, and the patches
//! are packed next to each other with a margin around each.
use crate::wagon_model::Mesh;
use macroquad::math::{Vec2, Vec3, vec2};
use std::collections::HashMap;

/// Which faces show the same piece of the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Share {
    /// The car looks the same turned half around: letters are read on both sides.
    Turned,
    /// One side is the other in a mirror. It must have no letters.
    Mirrored,
}

impl Share {
    pub fn other(self, p: Vec3) -> Vec3 {
        match self {
            Self::Turned => Vec3::new(-p.x, -p.y, p.z),
            Self::Mirrored => Vec3::new(p.x, -p.y, p.z),
        }
    }
}

/// A corner of a triangle: on the patch in texels, on the car, and which way it looks.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub on: Vec2,
    pub at: Vec3,
    pub n: Vec3,
}

/// A border of a patch, in texels. `bend`: above zero where the car has an outer edge there, below in
/// a hollow, zero where the sheet goes on.
#[derive(Clone, Copy, Debug)]
pub struct Border {
    pub from: Vec2,
    pub to: Vec2,
    pub bend: f32,
}

#[derive(Debug)]
pub struct Patch {
    pub part: u8,
    /// Which of the meshes it is of.
    pub mesh: usize,
    pub triangles: Vec<[Corner; 3]>,
    pub borders: Vec<Border>,
    /// Its rectangle on the picture with the margin.
    pub origin: [usize; 2],
    pub size: [usize; 2],
    /// Texels a unit.
    pub px: f32,
    /// From its texels to units right and up as one sees it from outside: `zero` and a turn.
    zero: Vec2,
    turn: Vec2,
}

impl Patch {
    /// Where a texel of it lies, right and up: on the car itself where it is flat, rolled out where not.
    pub fn flat(&self, on: Vec2) -> Vec2 {
        let v = vec2(on.x - self.zero.x, self.zero.y - on.y) / self.px;
        vec2(self.turn.x, -self.turn.y).rotate(v)
    }

    /// Which way on the picture is up on the car.
    pub fn up(&self) -> Vec2 {
        vec2(-self.turn.y, -self.turn.x)
    }
}

/// How a face is marked by its `uvs`: the part, and how it is laid out.
pub const ALIKE: f32 = 1.0;
pub const ROUND: f32 = 2.0;

struct Face {
    mesh: usize,
    triangle: usize,
    at: [Vec3; 3],
    n: [Vec3; 3],
    flat: Vec3,
    area: f32,
    part: u8,
    how: f32,
    /// Its corners by their place on the car.
    own: [u32; 3],
    /// The side of the car, zero for a face in the middle.
    side: i8,
}

type Spot = [i32; 3];

fn spot(p: Vec3) -> Spot {
    (p * 256.0).round().as_ivec3().to_array()
}

/// Right and up as one sees it who looks at a face from outside.
pub fn axes(n: Vec3) -> [Vec3; 2] {
    let right = if n.z.abs() < 0.9 { Vec3::Z.cross(n) } else { Vec3::X - n * n.x };
    let right = right.normalize();
    [right, n.cross(right)]
}

fn faces(meshes: &[&mut Mesh], seen: impl Fn(usize, [Vec3; 3], Vec3) -> bool) -> Vec<Face> {
    let mut known: HashMap<Spot, u32> = HashMap::new();
    let mut all = Vec::new();
    for (mesh, m) in meshes.iter().enumerate() {
        for (triangle, t) in m.triangles.iter().enumerate() {
            let at = t.map(|i| Vec3::from(m.positions[i as usize]));
            let n = t.map(|i| Vec3::from(m.normals[i as usize]));
            let across = (at[1] - at[0]).cross(at[2] - at[0]);
            let area = across.length() * 0.5;
            let own = at.map(|p| {
                let next = known.len() as u32;
                *known.entry(spot(p)).or_insert(next)
            });
            if area < 1e-5 || own[0] == own[1] || own[1] == own[2] || own[2] == own[0] {
                continue;
            }
            let flat = across / (area * 2.0);
            if !seen(mesh, at, flat) {
                continue;
            }
            let ys = at.map(|p| p.y);
            let side = i8::from(ys.iter().all(|&y| y >= -0.01)) - i8::from(ys.iter().all(|&y| y <= 0.01));
            let [part, how] = m.uvs[t[0] as usize];
            all.push(Face { mesh, triangle, at, n, flat, area, part: part.round() as u8, how, own, side });
        }
    }
    all
}

/// Faces folded flat: where each corner of the car lies, in units to the right and up.
struct Flat {
    faces: Vec<usize>,
    on: HashMap<u32, Vec2>,
    /// How it was turned since.
    turn: Vec2,
}

/// Do two triangles lie on each other?
fn overlap(a: &[Vec2; 3], b: &[Vec2; 3]) -> bool {
    let apart = |a: &[Vec2; 3], b: &[Vec2; 3]| {
        (0..3).any(|i| {
            let e = a[(i + 1) % 3] - a[i];
            let n = vec2(-e.y, e.x).normalize_or_zero();
            let reach = |t: &[Vec2; 3]| {
                let d = t.map(|p| (p - a[i]).dot(n));
                [d[0].min(d[1]).min(d[2]), d[0].max(d[1]).max(d[2])]
            };
            let ([a0, a1], [b0, b1]) = (reach(a), reach(b));
            a1 <= b0 + 0.004 || b1 <= a0 + 0.004
        })
    };
    !apart(a, b) && !apart(b, a)
}

fn fold(all: &[Face]) -> Vec<Flat> {
    let mut beside: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    let key = |a: u32, b: u32| (a.min(b), a.max(b));
    for (k, f) in all.iter().enumerate() {
        for i in 0..3 {
            beside.entry(key(f.own[i], f.own[(i + 1) % 3])).or_default().push(k);
        }
    }
    let mut order: Vec<usize> = (0..all.len()).collect();
    // (of two sides the one whose right is the front comes first)
    let rank = |k: usize| ((all[k].area * -64.0).round() as i32, all[k].side, k);
    order.sort_by_key(|&k| rank(k));
    let mut taken = vec![false; all.len()];
    let mut flats = Vec::new();
    for first in order {
        if taken[first] {
            continue;
        }
        taken[first] = true;
        let f = &all[first];
        if f.how == ROUND {
            flats.push(press(all, &beside, &mut taken, first));
            continue;
        }
        let [right, up] = axes(f.flat);
        let lay = |p: Vec3| vec2(p.dot(right), p.dot(up));
        let mut flat = Flat { faces: vec![first], on: f.own.into_iter().zip(f.at.map(lay)).collect(), turn: Vec2::X };
        let mut bent = false;
        let mut k = 0;
        while k < flat.faces.len() {
            let f = &all[flat.faces[k]];
            k += 1;
            for i in 0..3 {
                let (a, b) = (f.own[i], f.own[(i + 1) % 3]);
                for &o in &beside[&key(a, b)] {
                    let g = &all[o];
                    if taken[o] || g.part != f.part || g.side != f.side || g.how != f.how || g.mesh != f.mesh {
                        continue;
                    }
                    let turn = f.flat.dot(g.flat);
                    // small bars are folded around their edges, big sheets only where they are rolled
                    let small = f.area.max(g.area) < 6.0;
                    if turn < if small { -0.2 } else { 0.8 } {
                        continue;
                    }
                    let (Some(&pa), Some(&pb)) = (flat.on.get(&a), flat.on.get(&b)) else { continue };
                    let Some(third) = (0..3).find(|&j| g.own[j] != a && g.own[j] != b) else { continue };
                    let c = g.own[third];
                    // the corner beyond the common edge, as far along and off it as on the car
                    let place = |k: u32| (0..3).find(|&j| f.own[j] == k).map(|j| f.at[j]);
                    let (Some(va), Some(vb)) = (place(a), place(b)) else { continue };
                    let along = (vb - va).normalize();
                    let t = (g.at[third] - va).dot(along);
                    let off = (g.at[third] - va - along * t).length();
                    let dir = (pb - pa).normalize();
                    // (the triangles turn left, so what is beyond is to the right)
                    let pc = pa + dir * t + vec2(dir.y, -dir.x) * off;
                    if flat.on.get(&c).is_some_and(|q| q.distance(pc) > 0.03) {
                        continue;
                    }
                    bent |= turn < 0.9999;
                    let own = [pa, pb, pc];
                    let on = |f: &Face| f.own.map(|k| flat.on[&k]);
                    if bent && flat.faces.iter().any(|&h| overlap(&own, &on(&all[h]))) {
                        continue;
                    }
                    flat.on.entry(c).or_insert(pc);
                    taken[o] = true;
                    flat.faces.push(o);
                }
            }
        }
        flats.push(flat);
    }
    flats
}

/// A round end is pressed flat instead: the farther from its middle the more it is spread.
fn press(all: &[Face], beside: &HashMap<(u32, u32), Vec<usize>>, taken: &mut [bool], first: usize) -> Flat {
    let mut faces = vec![first];
    let mut k = 0;
    while k < faces.len() {
        let f = &all[faces[k]];
        k += 1;
        for i in 0..3 {
            let (a, b) = (f.own[i], f.own[(i + 1) % 3]);
            for &o in &beside[&(a.min(b), a.max(b))] {
                if !taken[o] && all[o].part == f.part && all[o].how == ROUND && all[o].mesh == f.mesh {
                    taken[o] = true;
                    faces.push(o);
                }
            }
        }
    }
    let n = faces.iter().map(|&f| all[f].flat * all[f].area).sum::<Vec3>().normalize_or(Vec3::Z);
    let [right, up] = axes(n);
    let corners = || faces.iter().flat_map(|&f| all[f].own.into_iter().zip(all[f].at));
    let count = corners().count() as f32;
    let mid = corners().map(|c| c.1).sum::<Vec3>() / count;
    let top = corners().map(|c| (c.1 - mid).dot(n)).fold(f32::MIN, f32::max);
    let on = corners().map(|(k, p)| {
        let flat = vec2((p - mid).dot(right), (p - mid).dot(up));
        let middle = vec2(mid.dot(right), mid.dot(up));
        // as long as the way over the bulge
        let (r, deep) = (flat.length(), top - (p - mid).dot(n));
        (k, middle + if r > 0.01 { flat * (r.hypot(deep * 1.1) / r) } else { flat })
    });
    let on = on.collect();
    Flat { faces, on, turn: Vec2::X }
}

/// Turn it so that it fills its rectangle best, lying down.
fn settle(flat: &mut Flat, all: &[Face]) {
    let bounds = |turn: Vec2| {
        let mut b = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
        for p in flat.on.values() {
            let q = turn.rotate(*p);
            b = [b[0].min(q.x), b[1].max(q.x), b[2].min(q.y), b[3].max(q.y)];
        }
        [b[1] - b[0], b[3] - b[2]]
    };
    let size = |[w, h]: [f32; 2]| w.max(0.3) * h.max(0.3);
    let mut best = (Vec2::X, size(bounds(Vec2::X)) * 0.85);
    if flat.faces.len() < 200 {
        for &f in &flat.faces {
            for i in 0..3 {
                let e = flat.on[&all[f].own[(i + 1) % 3]] - flat.on[&all[f].own[i]];
                let turn = vec2(e.x, -e.y).normalize_or(Vec2::X);
                let s = size(bounds(turn));
                if s < best.1 * 0.999 {
                    best = (turn, s);
                }
            }
        }
    }
    let [w, h] = bounds(best.0);
    let turn = if h > w * 1.02 { vec2(0.0, 1.0).rotate(best.0) } else { best.0 };
    if turn != Vec2::X {
        for p in flat.on.values_mut() {
            *p = turn.rotate(*p);
        }
        flat.turn = turn;
    }
}

/// Skyline packing: each rectangle goes where it lies lowest. None: they do not fit.
fn pack(sizes: &[[usize; 2]], [wide, high]: [usize; 2]) -> Option<Vec<[usize; 2]>> {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&k| (std::cmp::Reverse(sizes[k][1]), std::cmp::Reverse(sizes[k][0]), k));
    // from where on, and how far down it is taken
    let mut line: Vec<(usize, usize)> = vec![(0, 0)];
    let mut out = vec![[0, 0]; sizes.len()];
    for k in order {
        let [w, h] = sizes[k];
        let mut best: Option<(usize, usize, usize)> = None;
        for i in 0..line.len() {
            let x = line[i].0;
            if x + w > wide {
                break;
            }
            let y = line[i..].iter().take_while(|s| s.0 < x + w).map(|s| s.1).max().unwrap_or(0);
            if y + h <= high && best.is_none_or(|b| (y, x) < (b.0, b.1)) {
                best = Some((y, x, i));
            }
        }
        let (y, x, i) = best?;
        out[k] = [x, y];
        let end = x + w;
        let mut after = line[i].1;
        let mut j = i;
        while j < line.len() && line[j].0 < end {
            after = line[j].1;
            j += 1;
        }
        let ends = line.get(j).map_or(wide, |s| s.0);
        line.splice(i..j, [(x, y + h)].into_iter().chain((ends > end).then_some((end, after))));
        line.dedup_by(|b, a| b.1 == a.1);
    }
    Some(out)
}

/// Texels around a patch that go on with its paint: the smaller pictures for afar take some of them.
fn margin(size: [f32; 2]) -> usize {
    let least = size[0].min(size[1]);
    if least > 60.0 {
        6
    } else if least > 16.0 {
        3
    } else {
        2
    }
}

/// Lay out the faces of `meshes` on a picture of `size`, with `most` texels a unit at best, and
/// `fine` of that for each part. Their `uvs`, which said what part a face is, say then where it lies.
/// Faces that are not `seen` are left out of the meshes.
pub fn unwrap(
    meshes: &mut [&mut Mesh],
    share: Share,
    size: [usize; 2],
    most: f32,
    fine: impl Fn(u8) -> f32,
    seen: impl Fn(usize, [Vec3; 3], Vec3) -> bool,
) -> Vec<Patch> {
    let all = faces(meshes, seen);
    let mut flats = fold(&all);
    // the same shape on the other side, or farther along the car, gets the same place
    let mut known: HashMap<(u8, Vec<Spot>), usize> = HashMap::new();
    let mut twins: Vec<Option<(usize, Vec3, bool)>> = Vec::with_capacity(flats.len());
    for (k, flat) in flats.iter().enumerate() {
        let part = all[flat.faces[0]].part;
        let alike = all[flat.faces[0]].how == ALIKE;
        let places: Vec<Vec3> = flat.faces.iter().flat_map(|&f| all[f].at).collect();
        let key = |turned: bool| {
            let moved = |p: Vec3| if turned { share.other(p) } else { p };
            let from = if alike { places.iter().map(|&p| moved(p).x).fold(f32::MAX, f32::min) } else { 0.0 };
            // each corner, and which way its faces look: of a body in a wall other sides may be seen
            let sides = flat.faces.iter().flat_map(|&f| all[f].at.map(|p| p + all[f].flat * 0.25));
            let mut spots: Vec<Spot> = places.iter().copied().chain(sides).map(|p| spot(moved(p) - Vec3::X * from)).collect();
            spots.sort_unstable();
            spots.dedup();
            ((part, spots), from)
        };
        let mut twin = None;
        for turned in [false, true] {
            let (key, from) = key(turned);
            // (its own shape turned is not a twin of it)
            if let Some(&other) = known.get(&key) {
                let to = if alike {
                    flats[other].faces.iter().flat_map(|&f| all[f].at).map(|p| p.x).fold(f32::MAX, f32::min) - from
                } else {
                    0.0
                };
                twin = Some((other, Vec3::X * to, turned));
                break;
            }
        }
        if twin.is_none() {
            known.insert(key(false).0, k);
        }
        twins.push(twin);
    }
    let own: Vec<usize> = (0..flats.len()).filter(|&k| twins[k].is_none()).collect();
    for &k in &own {
        settle(&mut flats[k], &all);
    }
    let bounds: Vec<[Vec2; 2]> =
        own.iter().map(|&k| flats[k].on.values().fold([Vec2::MAX, Vec2::MIN], |[a, b], &p| [a.min(p), b.max(p)])).collect();
    let mut px = most;
    let (sizes, places) = loop {
        let sizes: Vec<_> = own
            .iter()
            .zip(&bounds)
            .map(|(&k, [a, b])| {
                let p = px * fine(all[flats[k].faces[0]].part);
                let s = ((*b - *a) * p).max(Vec2::splat(1.0)).to_array();
                let m = margin(s);
                (p, m, s.map(|v| v.ceil() as usize + 2 * m))
            })
            .collect();
        if let Some(places) = pack(&sizes.iter().map(|s| s.2).collect::<Vec<_>>(), size) {
            break (sizes, places);
        }
        px *= 0.97;
    };
    // where each corner lies on the picture
    let mut on: Vec<HashMap<u32, Vec2>> = flats.iter().map(|_| HashMap::new()).collect();
    let mut patches = Vec::with_capacity(own.len());
    let mut beside: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (k, f) in all.iter().enumerate() {
        for i in 0..3 {
            let (a, b) = (f.own[i], f.own[(i + 1) % 3]);
            beside.entry((a.min(b), a.max(b))).or_default().push(k);
        }
    }
    for (i, &k) in own.iter().enumerate() {
        let (p, m, rect) = sizes[i];
        let [low, high] = bounds[i];
        let flat = &flats[k];
        // rows go down
        let place = |v: Vec2| vec2((v.x - low.x) * p, (high.y - v.y) * p) + m as f32;
        let own: HashMap<u32, Vec2> = flat.on.iter().map(|(&c, &v)| (c, place(v))).collect();
        let zero = place(Vec2::ZERO);
        let triangles = flat
            .faces
            .iter()
            .map(|&f| {
                let f = &all[f];
                [0, 1, 2].map(|i| Corner { on: own[&f.own[i]], at: f.at[i], n: f.n[i] })
            })
            .collect();
        let mut borders = Vec::new();
        for &f in &flat.faces {
            let f = &all[f];
            for i in 0..3 {
                let (a, b) = (f.own[i], f.own[(i + 1) % 3]);
                let mut bend = 0.0f32;
                let mut inside = false;
                for &o in &beside[&(a.min(b), a.max(b))] {
                    let g = &all[o];
                    if std::ptr::eq(f, g) {
                        continue;
                    }
                    let mid = (g.at[0] + g.at[1] + g.at[2]) / 3.0 - f.at[i];
                    let sharp = 1.0 - f.flat.dot(g.flat);
                    let this = if mid.dot(f.flat) < 0.0 { sharp } else { -sharp };
                    inside |= flat.faces.contains(&o) && sharp < 0.05;
                    if this.abs() > bend.abs() {
                        bend = this;
                    }
                }
                if !inside {
                    borders.push(Border { from: own[&a], to: own[&b], bend });
                }
            }
        }
        let corner = Vec2::from(places[i].map(|v| v as f32));
        on[k] = own.iter().map(|(&c, &v)| (c, v + corner)).collect();
        let first = &all[flat.faces[0]];
        patches.push(Patch {
            part: first.part,
            mesh: first.mesh,
            triangles,
            borders,
            origin: places[i],
            size: rect,
            px: p,
            zero,
            turn: flat.turn,
        });
    }
    // write it into the meshes, where a corner of two patches becomes two
    let mut new: Vec<Mesh> = meshes.iter().map(|_| Mesh::default()).collect();
    let mut made: HashMap<(usize, u32, usize), u32> = HashMap::new();
    let mut rows: Vec<(usize, usize, [u32; 3])> = Vec::with_capacity(all.len());
    for (k, flat) in flats.iter().enumerate() {
        let by_place: Option<(HashMap<Spot, Vec2>, Vec3, bool)> = twins[k].map(|(other, by, turned)| {
            let there = flats[other].faces.iter().flat_map(|&f| all[f].own.into_iter().zip(all[f].at));
            (there.map(|(c, p)| (spot(p), on[other][&c])).collect(), by, turned)
        });
        for &f in &flat.faces {
            let f = &all[f];
            let old = meshes[f.mesh].triangles[f.triangle];
            let corners = [0, 1, 2].map(|i| {
                let uv = match &by_place {
                    None => on[k][&f.own[i]],
                    Some((there, by, turned)) => {
                        let p = if *turned { share.other(f.at[i]) } else { f.at[i] } + *by;
                        near(there, p)
                    }
                };
                *made.entry((f.mesh, old[i], k)).or_insert_with(|| {
                    let m = &mut new[f.mesh];
                    m.positions.push(f.at[i].to_array());
                    m.normals.push(f.n[i].to_array());
                    m.uvs.push([uv.x / size[0] as f32, uv.y / size[1] as f32]);
                    m.positions.len() as u32 - 1
                })
            });
            rows.push((f.mesh, f.triangle, corners));
        }
    }
    rows.sort_unstable();
    for (mesh, _, corners) in rows {
        new[mesh].triangles.push(corners);
    }
    for (m, new) in meshes.iter_mut().zip(new) {
        **m = new;
    }
    patches
}

/// The place of a corner that may be a hair off.
fn near(there: &HashMap<Spot, Vec2>, p: Vec3) -> Vec2 {
    let s = spot(p);
    if let Some(v) = there.get(&s) {
        return *v;
    }
    let apart = |q: &Spot| (0..3).map(|k| (q[k] - s[k]).abs()).max().unwrap_or(0);
    there.iter().min_by_key(|(q, _)| (apart(q), **q)).map_or(Vec2::ZERO, |(_, v)| *v)
}
