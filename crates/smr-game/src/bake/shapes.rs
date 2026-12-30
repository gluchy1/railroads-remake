//! Closed bodies that cars are put together from. Every face is marked with its part, see `mark`.
use crate::wagon_model::Mesh;
use macroquad::math::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

pub type Mark = [f32; 2];

/// A bar from `a` to `b`, `wide` across and `high` along `up`.
pub fn bar(m: &mut Mesh, a: Vec3, b: Vec3, up: Vec3, [wide, high]: [f32; 2], mark: Mark) {
    let dir = (b - a).normalize();
    let across = dir.cross(up).normalize();
    let up = across.cross(dir);
    let (w, h) = (across * wide * 0.5, up * high * 0.5);
    let ring = |p: Vec3| [p - w - h, p + w - h, p + w + h, p - w + h];
    let (near, far) = (ring(a), ring(b));
    for (i, n) in [-up, across, up, -across].into_iter().enumerate() {
        let j = (i + 1) % 4;
        m.face(&[near[i], near[j], far[j], far[i]], n, |_| mark);
    }
    m.face(&near, -dir, |_| mark);
    m.face(&far, dir, |_| mark);
}

pub fn block(m: &mut Mesh, c: Vec3, size: Vec3, mark: Mark) {
    let half = Vec3::X * size.x * 0.5;
    bar(m, c - half, c + half, Vec3::Z, [size.y, size.z], mark);
}

/// A rod or a handrail through these points, bent at each. It has three sides and looks round.
pub fn rods(m: &mut Mesh, points: &[Vec3], radius: f32, mark: Mark) {
    let last = points.len() - 1;
    let way = |k: usize| (points[k + 1] - points[k]).normalize();
    let first = way(0);
    let mut up = if first.z.abs() > 0.9 { vec3(0.0, points[0].y.signum(), 0.0) } else { Vec3::Z };
    let mut before = first;
    let mut ring = |k: usize| {
        let along = match k {
            0 => first,
            k if k == last => way(k - 1),
            k => (way(k - 1) + way(k)).normalize(),
        };
        up = Quat::from_rotation_arc(before, along) * up;
        up = (up - along * up.dot(along)).normalize();
        before = along;
        let across = along.cross(up);
        // wider where it bends, to stay as thick
        let bend = if k == 0 || k == last { 1.0 } else { 1.0 / along.dot(way(k)).max(0.5) };
        [90.0f32, 210.0, 330.0]
            .map(|a| across * a.to_radians().cos() + up * a.to_radians().sin())
            .map(|n| (points[k] + n * radius * 1.25 * bend, n))
    };
    let rings: Vec<[(Vec3, Vec3); 3]> = (0..=last).map(&mut ring).collect();
    for r in rings.windows(2) {
        for i in 0..3 {
            let j = (i + 1) % 3;
            let corners = [r[0][i], r[0][j], r[1][j], r[1][i]];
            m.face(&corners.map(|c| c.0), corners.iter().map(|c| c.1).sum(), |_| mark);
            let from = m.normals.len() - 4;
            for (to, c) in m.normals[from..].iter_mut().zip(corners) {
                *to = c.1.to_array();
            }
        }
    }
    m.face(&rings[0].map(|c| c.0), -first, |_| mark);
    m.face(&rings[last].map(|c| c.0), way(last - 1), |_| mark);
}

/// A round body around the line from `a` along `axis`: `rings` of (along, radius) from tip to tip.
/// `mark` is given the number of the piece between two rings.
pub fn turned(m: &mut Mesh, a: Vec3, axis: Vec3, rings: &[(f32, f32)], sides: usize, mark: impl Fn(usize) -> Mark) {
    let u = if axis.z.abs() > 0.9 { Vec3::X } else { Vec3::Z };
    let v = axis.cross(u).normalize();
    let out = |k: usize| {
        let (s, c) = (TAU * (k % sides) as f32 / sides as f32).sin_cos();
        u * c + v * s
    };
    let at = |(x, r): (f32, f32), k: usize| a + axis * x + out(k) * r;
    // of each piece between two rings, as (along, outward)
    let leans: Vec<(f32, f32)> = rings
        .windows(2)
        .map(|p| {
            let (dx, dr) = (p[1].0 - p[0].0, p[1].1 - p[0].1);
            let l = dx.hypot(dr);
            (-dr / l, dx / l)
        })
        .collect();
    // round where two pieces nearly go on, sharp where they do not
    let lean = |piece: usize, other: Option<usize>| match other.and_then(|o| leans.get(o)) {
        Some(&(x, r)) if x * leans[piece].0 + r * leans[piece].1 > 0.75 => {
            let (x, r) = (x + leans[piece].0, r + leans[piece].1);
            (x / x.hypot(r), r / x.hypot(r))
        }
        _ => leans[piece],
    };
    for (i, p) in rings.windows(2).enumerate() {
        let (first, last) = (lean(i, i.checked_sub(1)), lean(i, Some(i + 1)));
        for k in 0..sides {
            let mut points = Vec::with_capacity(4);
            for (ring, lean, k) in [(p[0], first, k), (p[0], first, k + 1), (p[1], last, k + 1), (p[1], last, k)] {
                if ring.1 > 0.0 || !points.iter().any(|q: &(Vec3, Vec3)| q.0 == at(ring, 0)) {
                    let n = if ring.1 > 0.0 { axis * lean.0 + out(k) * lean.1 } else { axis * lean.0.signum() };
                    points.push((at(ring, k), n));
                }
            }
            let flat = (axis * leans[i].0 + (out(k) + out(k + 1)).normalize() * leans[i].1).normalize();
            let only: Vec<Vec3> = points.iter().map(|p| p.0).collect();
            m.face(&only, flat, |_| mark(i));
            let from = m.normals.len() - points.len();
            for (to, (_, n)) in m.normals[from..].iter_mut().zip(points) {
                *to = n.to_array();
            }
        }
    }
}

/// A round bar or tank with flat ends.
pub fn drum(m: &mut Mesh, a: Vec3, b: Vec3, radius: f32, sides: usize, mark: Mark) {
    let long = (b - a).length();
    let rings = [(0.0, 0.0), (0.0, radius), (long, radius), (long, 0.0)];
    turned(m, a, (b - a) / long, &rings, sides, |_| mark);
}

/// The same with bulging ends.
pub fn tank(m: &mut Mesh, a: Vec3, b: Vec3, radius: f32, sides: usize, mark: Mark) {
    let long = (b - a).length();
    let (r, e) = (radius, radius * 0.35);
    let rings = [(0.0, 0.0), (e * 0.3, r * 0.66), (e, r), (long - e, r), (long - e * 0.3, r * 0.66), (long, 0.0)];
    turned(m, a, (b - a) / long, &rings, sides, |_| mark);
}

/// A flat body: an outline without dents moved along `by`. `face` marks the two faces, `rim` what is
/// between them.
pub fn plate(m: &mut Mesh, outline: &[Vec3], by: Vec3, face: Mark, rim: Mark) {
    let n = by.normalize();
    let far: Vec<Vec3> = outline.iter().map(|&p| p + by).collect();
    m.face(outline, -n, |_| face);
    m.face(&far, n, |_| face);
    let mid = outline.iter().sum::<Vec3>() / outline.len() as f32;
    for i in 0..outline.len() {
        let j = (i + 1) % outline.len();
        let (a, b) = (outline[i], outline[j]);
        let out = (b - a).cross(by).normalize();
        let out = if out.dot((a + b) * 0.5 - mid) < 0.0 { -out } else { out };
        m.face(&[a, b, far[j], far[i]], out, |_| rim);
    }
}

/// A cross section from the outside to the middle, and with its other half.
pub fn both(half: &[(f32, f32)]) -> Vec<(f32, f32)> {
    half.iter().copied().chain(half.iter().rev().filter(|p| p.0 > 0.01).map(|p| (-p.0, p.1))).collect()
}

/// A body along X between two profiles of (y, z) with as many points, without dents. `smooth` says of
/// each point whether the sheet is rolled there, `mark` marks what follows a point; both ends are
/// marked by `ends`.
pub fn loft(
    m: &mut Mesh,
    [x0, x1]: [f32; 2],
    [p0, p1]: [&[(f32, f32)]; 2],
    smooth: impl Fn(usize) -> bool,
    mark: impl Fn(usize) -> Mark,
    ends: Mark,
) {
    let n = p0.len();
    let point = |x: f32, p: (f32, f32)| vec3(x, p.0, p.1);
    let mid = p0.iter().map(|&p| point(x0, p)).chain(p1.iter().map(|&p| point(x1, p))).sum::<Vec3>() / (2 * n) as f32;
    let quads: Vec<[Vec3; 4]> =
        (0..n).map(|i| [point(x0, p0[i]), point(x1, p1[i]), point(x1, p1[(i + 1) % n]), point(x0, p0[(i + 1) % n])]).collect();
    let flat: Vec<Vec3> = quads
        .iter()
        .map(|q| {
            let n = (q[2] - q[0]).cross(q[3] - q[1]).normalize();
            if n.dot(q[0] + q[2] - mid * 2.0) < 0.0 { -n } else { n }
        })
        .collect();
    let round = |a: usize, b: usize| (flat[a] + flat[b]).normalize();
    // all faces turn the same way around
    let turn: f32 = quads.iter().zip(&flat).map(|(q, n)| (q[1] - q[0]).cross(q[2] - q[0]).dot(*n)).sum();
    for (i, q) in quads.iter().enumerate() {
        let from = if smooth(i) { round((i + n - 1) % n, i) } else { flat[i] };
        let to = if smooth((i + 1) % n) { round(i, (i + 1) % n) } else { flat[i] };
        // in two halves, since the four corners need not lie flat
        for t in [[0, 1, 2], [0, 2, 3]] {
            let own = t.map(|k| q[k]);
            let across = (own[1] - own[0]).cross(own[2] - own[0]) * turn.signum();
            if across.length() < 1e-5 {
                continue;
            }
            let across = across.normalize();
            m.face(&own, across, |_| mark(i));
            let at = m.normals.len() - 3;
            // corners 0 and 1 lie at point i, 2 and 3 at the next one
            for (n, k) in m.normals[at..].iter_mut().zip(t) {
                let smooth = if k < 2 { from } else { to };
                *n = if smooth.dot(across) > 0.05 { smooth } else { across }.to_array();
            }
        }
    }
    for (p, x, s) in [(p0, x0, -1.0), (p1, x1, 1.0)] {
        let cap: Vec<Vec3> = p.iter().map(|&p| point(x, p)).collect();
        let s = if x1 > x0 { s } else { -s };
        m.face(&cap, Vec3::X * s, |_| ends);
    }
}

/// A sheet on the side `s` of the car with openings: `out` is how far out its face lies, `thick` how
/// deep the openings are. They must not touch or lie over each other. `rim` marks their insides.
pub fn wall(m: &mut Mesh, s: f32, [out, thick]: [f32; 2], [xs, zs]: super::Area, holes: &[super::Area], face: Mark, rim: Mark) {
    let lines = |k: usize, [from, to]: [f32; 2]| {
        let mut all: Vec<f32> = holes.iter().flat_map(|h| h[k]).chain([from, to]).collect();
        all.sort_by(f32::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 0.001);
        all
    };
    let (x, z) = (lines(0, xs), lines(1, zs));
    let at = |x: f32, deep: f32, z: f32| vec3(x, s * (out - deep), z);
    let open = |i: usize, j: usize| {
        let (a, b) = ((x[i] + x[i + 1]) * 0.5, (z[j] + z[j + 1]) * 0.5);
        holes.iter().any(|h| a > h[0][0] && a < h[0][1] && b > h[1][0] && b < h[1][1])
    };
    let n = Vec3::Y * s;
    let inner = |a: usize, b: usize| a + 1 < x.len() && b + 1 < z.len();
    for i in 0..x.len() - 1 {
        for j in 0..z.len() - 1 {
            if open(i, j) {
                continue;
            }
            let (x0, x1, z0, z1) = (x[i], x[i + 1], z[j], z[j + 1]);
            for (deep, n, mark) in [(0.0, n, face), (thick, -n, rim)] {
                m.face(&[at(x0, deep, z0), at(x1, deep, z0), at(x1, deep, z1), at(x0, deep, z1)], n, |_| mark);
            }
            // the rim where nothing goes on
            let side = |i: Option<usize>, j: Option<usize>| match (i, j) {
                (Some(i), Some(j)) if inner(i, j) => open(i, j),
                _ => true,
            };
            for (gone, a, b, n) in [
                (side(i.checked_sub(1), Some(j)), (x0, z0), (x0, z1), -Vec3::X),
                (side(Some(i + 1), Some(j)), (x1, z0), (x1, z1), Vec3::X),
                (side(Some(i), j.checked_sub(1)), (x0, z0), (x1, z0), -Vec3::Z),
                (side(Some(i), Some(j + 1)), (x0, z1), (x1, z1), Vec3::Z),
            ] {
                if gone {
                    m.face(&[at(a.0, 0.0, a.1), at(b.0, 0.0, b.1), at(b.0, thick, b.1), at(a.0, thick, a.1)], n, |_| rim);
                }
            }
        }
    }
}

/// A grab iron on a wall that looks to `out`, `off` from it.
pub fn grab(m: &mut Mesh, c: Vec3, along: Vec3, out: Vec3, [long, off]: [f32; 2], radius: f32, mark: Mark) {
    let (l, o) = (along * long * 0.5, out * off);
    rods(m, &[c - l - out * 0.1, c - l + o, c + l + o, c + l - out * 0.1], radius, mark);
}

/// A ladder off the wall: `foot` is its lowest middle on the wall, which looks to `out`.
pub fn ladder(m: &mut Mesh, foot: Vec3, out: Vec3, [wide, high]: [f32; 2], rungs: usize, mark: Mark) {
    let across = Vec3::Z.cross(out);
    for s in [-0.5, 0.5] {
        let at = foot + across * s * wide + out * 0.8;
        bar(m, at, at + Vec3::Z * high, across, [0.36, 0.7], mark);
        let top = foot + across * s * wide + Vec3::Z * high * 0.92;
        rods(m, &[top - out * 0.1, top + out * 0.7], 0.2, mark);
    }
    for k in 0..rungs {
        let at = foot + Vec3::Z * high * (k as f32 + 0.5) / rungs as f32 + out * 0.9;
        rods(m, &[at - across * wide * 0.5, at + across * wide * 0.5], 0.2, mark);
    }
}

/// The hand brake's wheel, open between its spokes.
pub fn wheel(m: &mut Mesh, c: Vec3, axis: Vec3, radius: f32, mark: Mark) {
    const SIDES: usize = 10;
    let u = if axis.z.abs() > 0.9 { Vec3::X } else { Vec3::Z };
    let v = axis.cross(u);
    let at = |k: usize, r: f32| {
        let (s, co) = (TAU * (k % SIDES) as f32 / SIDES as f32).sin_cos();
        c + (u * co + v * s) * r
    };
    let t = axis * 0.24;
    let rim = 0.5;
    for k in 0..SIDES {
        let [o0, o1, i0, i1] = [at(k, radius), at(k + 1, radius), at(k, radius - rim), at(k + 1, radius - rim)];
        let out = ((o0 + o1) * 0.5 - c).normalize();
        m.face(&[o0 - t, o1 - t, o1 + t, o0 + t], out, |_| mark);
        m.face(&[i0 - t, i1 - t, i1 + t, i0 + t], -out, |_| mark);
        m.face(&[i0 + t, i1 + t, o1 + t, o0 + t], axis, |_| mark);
        m.face(&[i0 - t, i1 - t, o1 - t, o0 - t], -axis, |_| mark);
    }
    for k in 0..5 {
        rods(m, &[c, at(k * 2, radius - rim * 0.5)], 0.18, mark);
    }
}

/// The bogies as far as they take light from the car above them: `pins` are their middles.
pub fn bogies(pins: [f32; 2]) -> Mesh {
    let mut m = Mesh::default();
    for x in pins {
        for a in [-7.0, 7.0] {
            for y in [-9.5, 9.5] {
                drum(&mut m, vec3(x + a, y - 0.8, 5.6), vec3(x + a, y + 0.8, 5.6), 5.4, 10, [0.0; 2]);
            }
            block(&mut m, vec3(x + a, 0.0, 5.6), vec3(1.6, 19.0, 1.6), [0.0; 2]);
        }
        for y in [-12.4, 12.4] {
            block(&mut m, vec3(x, y, 6.4), vec3(17.0, 2.0, 3.0), [0.0; 2]);
        }
        block(&mut m, vec3(x, 0.0, 7.0), vec3(4.0, 24.0, 3.0), [0.0; 2]);
    }
    m
}

/// Every edge of a closed body is there once in each direction, and it is not turned inside out.
#[cfg(test)]
pub fn closed(m: &Mesh) -> Result<(), String> {
    let mut edges = std::collections::HashMap::<_, i32>::new();
    for t in &m.triangles {
        let p = t.map(|i| Vec3::from(m.positions[i as usize]));
        let face = (p[1] - p[0]).cross(p[2] - p[0]);
        if face.length() > 1e-3 && t.iter().any(|&i| face.dot(Vec3::from(m.normals[i as usize])) <= 0.0) {
            return Err(format!("a face turned in at {:?}", p[0]));
        }
        let key = p.map(|v| (v * 512.0).round().as_ivec3());
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            *edges.entry((key[a], key[b])).or_default() += 1;
            *edges.entry((key[b], key[a])).or_default() -= 1;
        }
    }
    match edges.iter().find(|e| *e.1 != 0) {
        Some(((a, b), _)) => Err(format!("open between {:?} and {:?}", a.as_vec3() / 512.0, b.as_vec3() / 512.0)),
        None => Ok(()),
    }
}
