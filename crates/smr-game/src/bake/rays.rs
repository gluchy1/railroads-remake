//! How much of the sky and of its near surroundings a point of a car sees.
use macroquad::math::{Vec3, Vec3A};

#[derive(Clone, Copy)]
struct Node {
    low: Vec3A,
    high: Vec3A,
    /// The first of its triangles, or its second child (the first one follows it).
    at: u32,
    /// How many triangles, zero for a node with children.
    count: u32,
}

/// All that throws shade, in a tree of boxes.
pub struct Solid {
    nodes: Vec<Node>,
    /// A corner and the two edges from it.
    triangles: Vec<[Vec3A; 3]>,
}

impl Solid {
    pub fn new(triangles: impl IntoIterator<Item = [Vec3; 3]>) -> Self {
        let mut all: Vec<[Vec3; 3]> = triangles.into_iter().collect();
        let mut nodes = Vec::with_capacity(all.len());
        if !all.is_empty() {
            let count = all.len();
            grow(&mut nodes, &mut all, 0, count);
        }
        let triangles = all.into_iter().map(|[a, b, c]| [a, b - a, c - a].map(Vec3A::from)).collect();
        Self { nodes, triangles }
    }

    /// How far a ray goes until it hits, `most` if it does not before. Below zero: what it hits it hits
    /// from behind.
    pub fn hit(&self, from: Vec3, dir: Vec3, most: f32) -> f32 {
        if self.nodes.is_empty() {
            return most;
        }
        let (from, dir) = (Vec3A::from(from), Vec3A::from(dir));
        let inv = dir.recip();
        let (mut near, mut side) = (most, 1.0);
        let enters = |n: &Node, near: f32| {
            let (a, b) = ((n.low - from) * inv, (n.high - from) * inv);
            let (t0, t1) = (a.min(b).max_element().max(0.0), a.max(b).min_element());
            if t0 <= t1 && t0 < near { t0 } else { f32::MAX }
        };
        let mut stack = [0u32; 48];
        let mut deep = 0;
        let mut at = 0usize;
        if enters(&self.nodes[0], near) == f32::MAX {
            return most;
        }
        loop {
            let n = &self.nodes[at];
            let mut next = None;
            if n.count > 0 {
                for [a, e1, e2] in &self.triangles[n.at as usize..(n.at + n.count) as usize] {
                    let p = dir.cross(*e2);
                    let det = e1.dot(p);
                    if det.abs() < 1e-9 {
                        continue;
                    }
                    let inv = 1.0 / det;
                    let s = from - *a;
                    let u = s.dot(p) * inv;
                    if !(0.0..=1.0).contains(&u) {
                        continue;
                    }
                    let q = s.cross(*e1);
                    let v = dir.dot(q) * inv;
                    let t = e2.dot(q) * inv;
                    if v >= 0.0 && u + v <= 1.0 && t > 0.0 && t < near {
                        near = t;
                        side = det.signum();
                    }
                }
            } else {
                let (a, b) = (at + 1, n.at as usize);
                let (ta, tb) = (enters(&self.nodes[a], near), enters(&self.nodes[b], near));
                let (first, second, tf, ts) = if ta <= tb { (a, b, ta, tb) } else { (b, a, tb, ta) };
                if ts < f32::MAX && deep < stack.len() {
                    stack[deep] = second as u32;
                    deep += 1;
                }
                if tf < f32::MAX {
                    next = Some(first);
                }
            }
            at = match next {
                Some(n) => n,
                None => loop {
                    if deep == 0 {
                        return near * side;
                    }
                    deep -= 1;
                    let n = stack[deep] as usize;
                    if enters(&self.nodes[n], near) < f32::MAX {
                        break n;
                    }
                },
            };
        }
    }

    /// Does a point lie in one of the bodies? They may lie in each other.
    pub fn within(&self, p: Vec3) -> bool {
        // out of it a ray comes through one face more than it goes in by. One may meet an edge: ask another
        let out = |x: f32, y: f32| self.leaves(p, Vec3::new(x, y, 0.9)) > 0;
        let (a, b) = (out(0.313, 0.231), out(-0.271, 0.353));
        if a == b { a } else { out(0.117, -0.419) }
    }

    fn leaves(&self, from: Vec3, dir: Vec3) -> i32 {
        let (from, dir) = (Vec3A::from(from), Vec3A::from(dir));
        let inv = dir.recip();
        let mut stack = vec![0u32];
        let mut out = 0;
        while let Some(at) = stack.pop() {
            let Some(n) = self.nodes.get(at as usize) else { break };
            let (a, b) = ((n.low - from) * inv, (n.high - from) * inv);
            if a.min(b).max_element().max(0.0) > a.max(b).min_element() {
                continue;
            }
            if n.count == 0 {
                stack.extend([at + 1, n.at]);
                continue;
            }
            for [a, e1, e2] in &self.triangles[n.at as usize..(n.at + n.count) as usize] {
                let p = dir.cross(*e2);
                let det = e1.dot(p);
                let s = from - *a;
                let q = s.cross(*e1);
                let [u, v, t] = [s.dot(p), dir.dot(q), e2.dot(q)].map(|k| k / det);
                if det.abs() > 1e-9 && u >= 0.0 && v >= 0.0 && u + v < 1.0 && t > 0.0 {
                    out -= det.signum() as i32;
                }
            }
        }
        out
    }
}

fn grow(nodes: &mut Vec<Node>, all: &mut [[Vec3; 3]], from: usize, count: usize) {
    let own = &mut all[from..from + count];
    let bounds = |t: &[[Vec3; 3]]| t.iter().flatten().fold([Vec3::MAX, Vec3::MIN], |[a, b], &p| [a.min(p), b.max(p)]);
    let [low, high] = bounds(own);
    let me = nodes.len();
    nodes.push(Node { low: low.into(), high: high.into(), at: from as u32, count: count as u32 });
    if count <= 3 {
        return;
    }
    let skin = |[a, b]: [Vec3; 2]| {
        let d = b - a;
        d.x * d.y + d.y * d.z + d.z * d.x
    };
    // the cheapest cut along each axis through the sorted middles
    let mut best = (f32::MAX, 0, 0);
    let middle = |t: &[Vec3; 3], k: usize| t[0][k] + t[1][k] + t[2][k];
    for axis in 0..3 {
        own.sort_by(|a, b| middle(a, axis).total_cmp(&middle(b, axis)));
        let step = (count / 16).max(1);
        for cut in (step..count).step_by(step) {
            let cost = skin(bounds(&own[..cut])) * cut as f32 + skin(bounds(&own[cut..])) * (count - cut) as f32;
            if cost < best.0 {
                best = (cost, axis, cut);
            }
        }
    }
    let (_, axis, cut) = best;
    own.sort_by(|a, b| middle(a, axis).total_cmp(&middle(b, axis)));
    grow(nodes, all, from, cut);
    nodes[me].at = nodes.len() as u32;
    nodes[me].count = 0;
    grow(nodes, all, from + cut, count - cut);
}

/// Rays a point sends out. Its neighbours send theirs elsewhere, and what they find is mixed.
pub const RAYS: usize = 16;
/// Beyond this nothing takes light away.
const FAR: f32 = 30.0;
/// This near it takes the dirt too.
const NEAR: f32 = 3.4;

/// Directions over a surface that looks up, dense towards the top as the light on it counts.
fn fan(turn: f32, lift: f32) -> [Vec3; RAYS] {
    std::array::from_fn(|k| {
        // a grid of 4 by 4, moved a little in each point
        let u = ((k / 4) as f32 + 0.15 + 0.7 * lift) / 4.0;
        let v = ((k % 4) as f32 + 0.5 * (k / 4 % 2) as f32 + turn) / 4.0;
        let (r, a) = (u.sqrt(), v * std::f32::consts::TAU);
        Vec3::new(r * a.cos(), r * a.sin(), (1.0 - u).max(0.0).sqrt())
    })
}

/// The light from there: the sky, less of it over the horizon, and what the ballast gives back.
fn sky(up: f32) -> f32 {
    if up > 0.0 { 0.72 + 0.28 * up } else { 0.42 - 0.12 * up.max(-1.0) }
}

/// Of the light that would fall on a point, how much does, and how open its near surroundings are.
/// `turn` and `lift` from 0 to 1 are other ones for each neighbour.
pub fn open(solid: &Solid, at: Vec3, n: Vec3, [turn, lift]: [f32; 2]) -> [f32; 2] {
    let u = if n.z.abs() < 0.9 { Vec3::Z.cross(n).normalize() } else { Vec3::X.cross(n).normalize() };
    let v = n.cross(u);
    let from = at + n * 0.03;
    let (mut light, mut all, mut near) = (0.0, 0.0, 0.0);
    let mut out = false;
    for d in fan(turn, lift) {
        let dir = u * d.x + v * d.y + n * d.z;
        let s = sky(dir.z);
        // the ground is not far below
        let ground = if dir.z < -0.02 { (at.z.max(0.0) + 0.5) / -dir.z } else { FAR };
        let t = solid.hit(from, dir, FAR.min(ground));
        if t < 0.0 && !out {
            // in a body, or in a hole of one that lies in another
            if solid.within(from) {
                return [0.0; 2];
            }
            out = true;
        }
        let t = t.abs();
        // what is farther away gives some light back itself
        let clear = if t >= FAR.min(ground) { 1.0 } else { (t / FAR).sqrt() * 0.75 };
        light += s * clear;
        all += s;
        near += (t / NEAR).min(1.0);
    }
    [light / all, near / RAYS as f32]
}

/// Can a triangle be seen from anywhere? Not if it lies in another body or close behind one.
pub fn seen(solid: &Solid, [a, b, c]: [Vec3; 3], n: Vec3) -> bool {
    /// Beyond every car, and the most there is between two faces that hide each other.
    const OUT: f32 = 400.0;
    const GAP: f32 = 6.0;
    let u = if n.z.abs() < 0.9 { Vec3::Z.cross(n).normalize() } else { Vec3::X.cross(n).normalize() };
    let v = n.cross(u);
    let steps = (((b - a).length().max((c - a).length()).max((c - b).length()) / 2.6).ceil() as usize).clamp(2, 16);
    (0..=steps).any(|i| {
        (0..=steps - i).any(|j| {
            // a little inside
            let [s, t] = [i, j].map(|k| (k as f32 / steps as f32) * 0.94 + 0.02);
            let from = a + (b - a) * s + (c - a) * t + n * 0.03;
            let k = (i * 7 + j * 3) as f32 * 0.37;
            !solid.within(from)
                && fan(k.fract(), (k * 1.7).fract()).iter().any(|d| solid.hit(from, u * d.x + v * d.y + n * d.z, OUT) >= GAP)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slab(low: Vec3, high: Vec3) -> Vec<[Vec3; 3]> {
        let c = |k: usize| Vec3::new([low.x, high.x][k & 1], [low.y, high.y][k >> 1 & 1], [low.z, high.z][k >> 2]);
        [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]]
            .into_iter()
            .flat_map(|[a, b, d, e]| [[c(a), c(b), c(d)], [c(a), c(d), c(e)]])
            .collect()
    }

    /// The mean of a grid of neighbours, as the pictures have it.
    fn mean(s: &Solid, at: Vec3, n: Vec3) -> [f32; 2] {
        let all: Vec<_> = (0..64).map(|k| open(s, at, n, [(k % 8) as f32 / 8.0, (k / 8) as f32 / 8.0])).collect();
        [0, 1].map(|i| all.iter().map(|o| o[i]).sum::<f32>() / 64.0)
    }

    #[test]
    fn a_ray_finds_the_nearest_of_many() {
        let boxes = (0..40).flat_map(|k| {
            let x = k as f32 * 3.0;
            slab(Vec3::new(x, -1.0, -1.0), Vec3::new(x + 1.0, 1.0, 1.0))
        });
        let s = Solid::new(boxes);
        for k in 0..39 {
            let from = Vec3::new(k as f32 * 3.0 + 1.5, 0.2, 0.1);
            assert!((s.hit(from, Vec3::X, 100.0) - 1.5).abs() < 1e-4 && (s.hit(from, -Vec3::X, 100.0) - 0.5).abs() < 1e-4);
        }
        assert_eq!(s.hit(Vec3::new(0.5, 0.0, 5.0), Vec3::Z, 9.0), 9.0);
        assert_eq!(Solid::new([]).hit(Vec3::ZERO, Vec3::X, 7.0), 7.0);
        assert!((s.hit(Vec3::new(3.4, 0.0, 0.0), Vec3::X, 9.0) + 0.6).abs() < 1e-4, "from inside");
        assert!(s.within(Vec3::new(3.4, 0.0, 0.0)) && !s.within(Vec3::new(2.4, 0.0, 0.0)));
    }

    #[test]
    fn a_corner_is_darker_than_the_open_and_the_inside_is_dark() {
        let ground = slab(Vec3::new(-40.0, -40.0, 19.0), Vec3::new(40.0, 40.0, 20.0));
        let wall = slab(Vec3::new(-1.0, -40.0, 20.0), Vec3::new(0.0, 40.0, 60.0));
        let s = Solid::new(ground.into_iter().chain(wall));
        let up = |x: f32| mean(&s, Vec3::new(x, 0.0, 20.0), Vec3::Z);
        let [far, close, foot] = [39.0, 4.0, 0.3].map(up);
        assert!(far[0] > 0.98 && far[1] > 0.99, "{far:?}");
        assert!(close[0] < far[0] - 0.1 && close[0] > foot[0] && foot[0] < 0.72, "{close:?} {foot:?}");
        // half of the near surroundings of its foot is the wall
        assert!((0.4..0.72).contains(&foot[1]) && close[1] > 0.95, "{foot:?} {close:?}");
        let inside = mean(&s, Vec3::new(5.0, 0.0, 19.5), Vec3::Z);
        assert!(inside[1] < 0.05, "{inside:?}");
    }
}
