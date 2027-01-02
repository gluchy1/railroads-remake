//! Keys of the animations: values at times, and the way from one to the next as Gamebryo goes it:
//! straight, along a curve whose slopes are kept with the keys or worked out of its neighbours, or
//! all at once.

use smr_nif::{Get, Value};

#[derive(Clone, Copy, Debug)]
struct Key<const N: usize> {
    time: f32,
    value: [f32; N],
    /// How steep the curve comes into it and goes out of it, for the whole way between two keys.
    into: [f32; N],
    out: [f32; N],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Way {
    #[default]
    Straight,
    Bent,
    Step,
}

/// A number, a place or a colour over time.
#[derive(Clone, Debug, Default)]
pub(crate) struct Curve<const N: usize> {
    keys: Vec<Key<N>>,
    way: Way,
}

fn number<const N: usize>(v: Option<&Value>) -> Option<[f32; N]> {
    match v? {
        Value::Float(f) if N == 1 => Some([*f; N]),
        Value::Int(i) if N == 1 => Some([*i as f32; N]),
        Value::Floats(f) if f.len() == N => Some(std::array::from_fn(|i| f[i])),
        _ => None,
    }
}

/// Tension, continuity and bias of a key (nif.xml has the last two the other way round).
fn tcb(k: &Value) -> [f32; 3] {
    k.get("TBC").map_or([0.0; 3], |t| ["t", "b", "c"].map(|n| t.float(n)))
}

impl<const N: usize> Curve<N> {
    /// The same all the time.
    pub fn constant(value: [f32; N]) -> Self {
        Self { keys: vec![Key { time: 0.0, value, into: [0.0; N], out: [0.0; N] }], way: Way::Straight }
    }

    /// Straight from each of these to the next.
    pub fn straight(keys: impl Iterator<Item = (f32, [f32; N])>) -> Self {
        Self { keys: keys.map(|(time, value)| Key { time, value, into: [0.0; N], out: [0.0; N] }).collect(), way: Way::Straight }
    }

    /// A group of keys of a NIF.
    pub fn read(group: Option<&Value>) -> Self {
        let Some(g) = group else { return Self::default() };
        let list = g.list("Keys");
        let slope = |k: &Value, name: &str| number(k.get(name)).unwrap_or([0.0; N]);
        let key = |k: &Value| {
            Some(Key { time: k.float("Time"), value: number(k.get("Value"))?, into: slope(k, "Forward"), out: slope(k, "Backward") })
        };
        let mut keys: Vec<Key<N>> = list.iter().filter_map(key).collect();
        let way = match g.int("Interpolation") {
            2 => Way::Bent,
            3 if keys.len() == list.len() => {
                bend(&mut keys, &list.iter().map(tcb).collect::<Vec<_>>());
                Way::Bent
            }
            5 => Way::Step,
            _ => Way::Straight,
        };
        Self { keys, way }
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// The value at `t`: the first key's before it, the last one's after it.
    pub fn at(&self, t: f32) -> Option<[f32; N]> {
        let next = self.keys.partition_point(|k| k.time <= t);
        let Some(a) = next.checked_sub(1).map(|i| &self.keys[i]) else { return self.keys.first().map(|k| k.value) };
        let Some(b) = self.keys.get(next).filter(|_| self.way != Way::Step) else { return Some(a.value) };
        let x = (t - a.time) / (b.time - a.time);
        Some(std::array::from_fn(|i| {
            let (p, q) = (a.value[i], b.value[i]);
            if self.way == Way::Bent { hermite(x, p, a.out[i], q, b.into[i]) } else { p + (q - p) * x }
        }))
    }
}

/// From `p` to `q`, going out at `out` and coming in at `into`.
fn hermite(x: f32, p: f32, out: f32, q: f32, into: f32) -> f32 {
    let way = q - p;
    ((way * 3.0 - (out + out + into) + (out + into - way - way) * x) * x + out) * x + p
}

/// The slopes of keys that have a tension, a continuity and a bias.
fn bend<const N: usize>(keys: &mut [Key<N>], how: &[[f32; 3]]) {
    let n = keys.len();
    if n < 2 {
        return;
    }
    let was: Vec<(f32, [f32; N])> = keys.iter().map(|k| (k.time, k.value)).collect();
    // past the ends it goes on as straight as it came
    let beyond = |end: usize, by: usize| std::array::from_fn(|i| 2.0 * was[end].1[i] - was[by].1[i]);
    for (k, key) in keys.iter_mut().enumerate() {
        let ends = k == 0 || k == n - 1;
        let before = if k == 0 { beyond(0, 1) } else { was[k - 1].1 };
        let after = if k == n - 1 { beyond(n - 1, n - 2) } else { was[k + 1].1 };
        let (d0, d1) = if ends { (1.0, 1.0) } else { (was[k].0 - was[k - 1].0, was[k + 1].0 - was[k].0) };
        let [t, c, b] = how[k];
        let half = (1.0 - t) * 0.5;
        let share = 2.0 / (d0 + d1);
        for i in 0..N {
            let (from, to) = (key.value[i] - before[i], after[i] - key.value[i]);
            key.into[i] = half * ((1.0 - c) * (1.0 + b) * from + (1.0 + c) * (1.0 - b) * to) * share * d0;
            key.out[i] = half * ((1.0 + c) * (1.0 + b) * from + (1.0 - c) * (1.0 - b) * to) * share * d1;
        }
    }
}

type Quat = [f32; 4];

/// Turns over time, as quaternions (w, x, y, z).
#[derive(Clone, Debug, Default)]
pub(crate) struct Turns {
    keys: Vec<(f32, Quat)>,
    /// What the way bends towards out of a key and into it; none of straight ones.
    bends: Vec<[Quat; 2]>,
    step: bool,
}

impl Turns {
    /// The quaternion keys of a `NiTransformData`.
    pub fn read(data: &impl Get) -> Self {
        let list = data.list("Quaternion Keys");
        let mut keys: Vec<(f32, Quat)> = list.iter().filter_map(|k| Some((k.float("Time"), number(k.get("Value"))?))).collect();
        // each on the same side as the one before
        for k in 1..keys.len() {
            if dot(keys[k].1, keys[k - 1].1) < 0.0 {
                keys[k].1 = keys[k].1.map(|c| -c);
            }
        }
        let way = data.int("Rotation Type");
        let n = keys.len();
        let bends = if n < 2 || n != list.len() || !(2..=3).contains(&way) {
            Vec::new()
        } else {
            let bend = |k: usize| {
                let (before, this, after) = (keys[k.saturating_sub(1)], keys[k], keys[(k + 1).min(n - 1)]);
                // the logarithms of the way here and of the way on
                let (from, to) = (log(mul(conj(before.1), this.1)), log(mul(conj(this.1), after.1)));
                let toward = |v: [f32; 3]| mul(this.1, exp(v));
                if way == 2 {
                    let q = toward(std::array::from_fn(|i| -0.25 * (to[i] - from[i])));
                    return [q, q];
                }
                let [t, c, b] = tcb(&list[k]);
                let all = after.0 - before.0;
                let (d0, d1) = ((this.0 - before.0) / all * (1.0 - t), (after.0 - this.0) / all * (1.0 - t));
                let out = |i: usize| d0 * ((1.0 + b) * (1.0 + c) * from[i] + (1.0 - b) * (1.0 - c) * to[i]);
                let into = |i: usize| d1 * ((1.0 + b) * (1.0 - c) * from[i] + (1.0 - b) * (1.0 + c) * to[i]);
                [toward(std::array::from_fn(|i| 0.5 * (out(i) - to[i]))), toward(std::array::from_fn(|i| 0.5 * (from[i] - into(i))))]
            };
            (0..n).map(bend).collect()
        };
        Self { keys, bends, step: way == 5 }
    }

    pub fn at(&self, t: f32) -> Option<Quat> {
        let next = self.keys.partition_point(|k| k.0 <= t);
        let Some(a) = next.checked_sub(1) else { return self.keys.first().map(|k| k.1) };
        let (from, p) = self.keys[a];
        let Some(&(to, q)) = self.keys.get(next).filter(|_| !self.step) else { return Some(p) };
        let x = (t - from) / (to - from);
        Some(match self.bends.get(a..=next) {
            Some([out, into]) => slerp(2.0 * (1.0 - x) * x, slerp(x, p, q), slerp(x, out[0], into[1])),
            _ => slerp(x, p, q),
        })
    }
}

fn dot(a: Quat, b: Quat) -> f32 {
    (0..4).map(|i| a[i] * b[i]).sum()
}

fn conj([w, x, y, z]: Quat) -> Quat {
    [w, -x, -y, -z]
}

fn mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

/// The axis of a turn, as long as half its angle.
fn log(q: Quat) -> [f32; 3] {
    let v = [q[1], q[2], q[3]];
    let half = q[0].clamp(-1.0, 1.0).acos();
    let k = if half.sin().abs() > 1e-4 { half / half.sin() } else { 1.0 };
    v.map(|c| c * k)
}

fn exp(v: [f32; 3]) -> Quat {
    let half = v.iter().map(|c| c * c).sum::<f32>().sqrt();
    let k = if half > 1e-4 { half.sin() / half } else { 1.0 };
    [half.cos(), v[0] * k, v[1] * k, v[2] * k]
}

/// The way between two turns, as evenly as the original's quick way to do it.
fn slerp(x: f32, a: Quat, b: Quat) -> Quat {
    let bow = 1.0 - dot(a, b) * 0.822_796_9;
    let bow = bow * bow * 0.585_492_2;
    let even = |x: f32| (bow * ((x + x - 3.0) * x + 1.0) + 1.0) * x;
    let x = if x > 0.5 { 1.0 - even(1.0 - x) } else { even(x) };
    let q: Quat = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * x);
    let len = dot(q, q).sqrt().max(1e-12);
    q.map(|c| c / len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(way: i64, keys: Vec<Value>) -> Value {
        Value::Struct(vec![("Interpolation", Value::Int(way)), ("Keys", Value::List(keys))])
    }

    fn key(time: f32, value: Value, more: Vec<(&'static str, Value)>) -> Value {
        let all = [("Time", Value::Float(time)), ("Value", value)];
        Value::Struct(all.into_iter().chain(more).collect())
    }

    #[test]
    fn a_curve_starts_and_stops_gently() {
        let flat = || vec![("Forward", Value::Float(0.0)), ("Backward", Value::Float(0.0))];
        let g = group(2, vec![key(1.0, Value::Float(0.0), flat()), key(3.0, Value::Float(8.0), flat())]);
        let c = Curve::<1>::read(Some(&g));
        let at = |t: f32| c.at(t).unwrap()[0];
        assert_eq!([at(0.0), at(1.0), at(2.0), at(3.0), at(9.0)], [0.0, 0.0, 4.0, 8.0, 8.0]);
        assert!((at(1.5) - 1.25).abs() < 1e-5 && (at(2.5) - 6.75).abs() < 1e-5, "{} {}", at(1.5), at(2.5));
        // the same keys taken straight, and all at once
        let plain =
            |way: i64| Curve::<1>::read(Some(&group(way, vec![key(1.0, Value::Float(0.0), vec![]), key(3.0, Value::Float(8.0), vec![])])));
        assert_eq!((plain(1).at(1.5), plain(5).at(2.9), plain(5).at(3.0)), (Some([2.0]), Some([0.0]), Some([8.0])));
        assert_eq!(Curve::<1>::default().at(1.0), None);
        assert_eq!(Curve::constant([4.0, 5.0]).at(7.0), Some([4.0, 5.0]));
    }

    #[test]
    fn keys_with_a_tension_run_smoothly_through() {
        let tcb = |t: f32| vec![("TBC", Value::Struct(["t", "b", "c"].map(|n| (n, Value::Float(if n == "t" { t } else { 0.0 }))).into()))];
        let keys = |t: f32| (0..4).map(|k| key(k as f32, Value::Float((k * k) as f32), tcb(t))).collect();
        let c = Curve::<1>::read(Some(&group(3, keys(0.0))));
        // as steep into a key as out of it: half the way from its neighbour to the other one
        assert_eq!((c.keys[1].into, c.keys[1].out, c.keys[2].out), ([2.0], [2.0], [4.0]));
        assert_eq!((c.keys[0].out, c.keys[3].into), ([1.0], [5.0]));
        // full tension stops at each
        let c = Curve::<1>::read(Some(&group(3, keys(1.0))));
        assert!(c.keys.iter().all(|k| k.into == [0.0] && k.out == [0.0]));
    }

    #[test]
    fn turns_go_evenly() {
        let about_z = |a: f32| [(a * 0.5).cos(), 0.0, 0.0, (a * 0.5).sin()];
        let angle = |q: Quat| 2.0 * q[3].atan2(q[0]);
        let of = |way: i64, angles: &[f32]| {
            let k = angles.iter().enumerate().map(|(k, a)| key(k as f32, Value::Floats(about_z(*a)[..].into()), vec![])).collect();
            Turns::read(&Value::Struct(vec![("Rotation Type", Value::Int(way)), ("Quaternion Keys", Value::List(k))]))
        };
        for way in [1, 2, 3] {
            // a steady turn stays one, whatever the kind of its keys
            let t = of(way, &[0.0, 0.5, 1.0, 1.5]);
            for k in 0..=10 {
                let x = 1.0 + k as f32 * 0.1;
                assert!((angle(t.at(x).unwrap()) - x * 0.5).abs() < 0.004, "{way} at {x}: {}", angle(t.at(x).unwrap()));
            }
            assert_eq!((t.at(-1.0), t.at(9.0)), (Some(about_z(0.0)), Some(about_z(1.5))));
        }
        // there and back: the smooth one lingers at the turning point
        let (straight, bent) = (of(1, &[0.0, 1.0, 0.0]), of(3, &[0.0, 1.0, 0.0]));
        assert!(angle(bent.at(0.9).unwrap()) > angle(straight.at(0.9).unwrap()) + 0.02);
    }
}
