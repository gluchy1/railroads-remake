//! What our cars run on. Every bogie turns to where its rails go, every single axle of a long car keeps
//! on them, and the wheels turn by the way they roll. In the game bogies are fast to their car, so that in
//! a bend the wheels of a long one leave the rails, and all wheels turn twice as fast as they should.
use crate::meshes::Pose;
use crate::model::{Binding, Model, SubMesh};
use macroquad::math::{Mat4, Vec3, vec3};

/// A bone of a part of the model.
type Bone = [usize; 2];

/// Two axles with the frame around them, or a single one.
#[derive(Clone, Debug)]
pub struct Truck {
    /// Where its middle and its axles are along the car.
    pub pin: f32,
    axles: Vec<Axle>,
    /// What goes with it, its wheels too.
    bones: Vec<Bone>,
}

#[derive(Clone, Copy, Debug)]
struct Axle {
    at: f32,
    /// How high it lies over the rails: the radius of its wheels.
    high: f32,
    /// The bones of its wheels.
    bones: [Option<Bone>; 4],
}

/// How far a truck may go from its place under the car: to the side, up, and how much it may turn.
const SIDE: f32 = 9.0;
const UP: f32 = 3.0;
const TURN: f32 = 0.35;

/// A body of a mesh with its corners: they are far more than the few that a car runs on.
struct Piece {
    corners: Vec<usize>,
    low: Vec3,
    high: Vec3,
}

impl Piece {
    fn all(p: &SubMesh) -> Vec<Self> {
        let mut all = std::collections::BTreeMap::<usize, Self>::new();
        for (i, (b, v)) in crate::shown::bodies(p).into_iter().zip(&p.positions).enumerate() {
            let v = Vec3::from(*v);
            let piece = all.entry(b).or_insert_with(|| Self { corners: Vec::new(), low: v, high: v });
            (piece.low, piece.high) = (piece.low.min(v), piece.high.max(v));
            piece.corners.push(i);
        }
        all.into_values().collect()
    }

    fn middle(&self) -> Vec3 {
        (self.low + self.high) * 0.5
    }

    /// Is it as long as it is high, and stands on the rails? Then it is a wheel.
    fn is_wheel(&self) -> bool {
        let size = self.high - self.low;
        self.low.z.abs() < 1.5 && size.z > 15.0 && (size.y - size.z).abs() < 0.12 * size.z
    }
}

/// The parts of a car with its wheels, and with what stands around them.
pub(crate) fn gear(m: &Model) -> Vec<usize> {
    let of_wheels = |p: &SubMesh| {
        let picture = p.texture.as_deref().unwrap_or_default().to_ascii_lowercase();
        let named = match &p.binding {
            Binding::Skin(bones, ..) => bones.iter().any(|b| m.nodes[b.0].name.starts_with(WHEEL)),
            Binding::Rigid(node) => m.nodes[*node].name == "WHEEL_Layer",
        };
        named || picture.contains("wheel") || picture.starts_with("2w_") || picture.starts_with("4w_")
    };
    (0..m.parts.len()).filter(|&k| !m.parts[k].triangles.is_empty() && of_wheels(&m.parts[k])).collect()
}

/// The inner side of a wheel of the game's cars, from the middle of the track. Those of its second
/// passenger car stand further out, beside the rails: bring them in, and what is around them.
const INNER: f32 = 20.6;

pub(crate) fn onto_the_rails(m: &mut Model) {
    let world = m.worlds(&m.rest_locals());
    for k in gear(m) {
        let p = &mut m.parts[k];
        let wheels: Vec<Piece> = Piece::all(p).into_iter().filter(Piece::is_wheel).collect();
        let inner = wheels.iter().map(|w| w.low.x.abs().min(w.high.x.abs())).fold(f32::MAX, f32::min);
        if wheels.is_empty() || inner < INNER + 1.0 {
            continue;
        }
        let by = inner - INNER;
        let back: Vec<_> = p.bones(&world).iter().map(crate::model::Xf::back).collect();
        for i in 0..p.positions.len() {
            let x = p.positions[i][0];
            let bone = match &p.binding {
                Binding::Skin(_, weights, _) => weights[i].first().map_or(0, |w| usize::from(w.0)),
                Binding::Rigid(_) => 0,
            };
            let off = -x.signum() * by * (x.abs() / 10.0).min(1.0);
            let rest = back[bone].apply_dir([off, 0.0, 0.0]);
            p.positions[i][0] += off;
            (0..3).for_each(|a| p.rest[i][a] += rest[a]);
        }
    }
}

/// The bogies of the game's second coaches are clean and bluish: under a painted car they take some dust
/// and grease, as those of its freight cars have.
pub(crate) fn soil(m: &mut Model) {
    const DUSTY: [f32; 4] = [0.80, 0.73, 0.61, 1.0];
    for k in gear(m) {
        let p = &mut m.parts[k];
        if p.texture.as_deref().is_some_and(|t| t.to_ascii_lowercase().starts_with("wheelsandhitch_late")) {
            p.colors.iter_mut().for_each(|c| *c = std::array::from_fn(|i| c[i] * DUSTY[i]));
        }
    }
}

/// What the game calls the bones of its wheels.
const WHEEL: &str = "b_wheel";

/// Give each truck of a car bones of its own.
pub(crate) fn part(m: &mut Model) -> Vec<Truck> {
    let pieces: Vec<(usize, Vec<Piece>)> = gear(m).into_iter().map(|k| (k, Piece::all(&m.parts[k]))).collect();
    let mut axles: Vec<Axle> = Vec::new();
    for w in pieces.iter().flat_map(|p| &p.1).filter(|p| p.is_wheel()) {
        let at = w.middle().y;
        if !axles.iter().any(|a| (a.at - at).abs() < 3.0) {
            axles.push(Axle { at, high: 0.0, bones: [None; 4] });
        }
        // (the disc of a wheel is larger than its tread, and so is the flange)
        let axle = axles.iter_mut().find(|a| (a.at - at).abs() < 3.0).unwrap();
        axle.high = axle.high.max(w.middle().z);
    }
    axles.sort_by(|a, b| a.at.total_cmp(&b.at));
    let pairs = axles.len() == 4;
    let mut trucks: Vec<Truck> = axles
        .chunks(if pairs { 2 } else { 1 })
        .map(|a| Truck { pin: a.iter().map(|a| a.at).sum::<f32>() / a.len() as f32, axles: a.to_vec(), bones: Vec::new() })
        .collect();
    let reach = if pairs { 16.0 } else { 27.0 };
    for (k, pieces) in pieces {
        let p = &mut m.parts[k];
        if let Binding::Rigid(node) = p.binding {
            p.binding = Binding::Skin(vec![(node, crate::model::Xf::ID)], vec![vec![(0, 1.0)]; p.positions.len()], None);
        }
        let Binding::Skin(bones, weights, _) = &mut p.binding else { continue };
        let was = std::mem::take(bones);
        let rolls = |b: u16| m.nodes[was[usize::from(b)].0].name.starts_with(WHEEL);
        // (the wheels of the game's second car for wood hang on no bone and never turned)
        let stiff = !(0..was.len()).any(|b| rolls(b as u16)) && pieces.iter().any(Piece::is_wheel);
        let spread = std::mem::take(&mut p.spread);
        // what each new bone was, the truck it is of and the axle it turns with
        let mut now: Vec<(usize, Option<usize>, Option<usize>)> = Vec::new();
        for piece in pieces {
            let (low, high, mid) = (piece.low, piece.high, piece.middle());
            let of = trucks.iter().position(|t| low.y > t.axles[0].at - reach && high.y < t.axles[t.axles.len() - 1].at + reach);
            let turns = of.and_then(|t| {
                // (what lies around an axle no further out than its wheels)
                let around = |a: &Axle| (mid.y - a.at).abs() < 0.6 && (mid.z - a.high).abs() < 0.6 && low.x.abs().max(high.x.abs()) < 26.0;
                let near = |a: &Axle| (mid.y - a.at).abs() < a.high * 1.2;
                let turns = piece.corners.first().and_then(|&i| weights[i].first()).is_some_and(|w| rolls(w.0));
                trucks[t].axles.iter().position(|a| if stiff { around(a) } else { turns && near(a) })
            });
            for i in piece.corners {
                for (b, _) in &mut weights[i] {
                    let new = (usize::from(*b), of, turns);
                    let at = now.iter().position(|n| *n == new).unwrap_or_else(|| {
                        now.push(new);
                        now.len() - 1
                    });
                    *b = at as u16;
                }
            }
        }
        *bones = now.iter().map(|n| was[n.0]).collect();
        if !spread.is_empty() {
            p.spread = now.iter().map(|n| spread[n.0]).collect();
        }
        for (b, (_, of, turns)) in now.into_iter().enumerate() {
            let Some(t) = of.map(|t| &mut trucks[t]) else { continue };
            t.bones.push([k, b]);
            if let Some(free) = turns.and_then(|a| t.axles[a].bones.iter_mut().find(|b| b.is_none())) {
                *free = Some([k, b]);
            }
        }
    }
    trucks
}

/// Put both bogies so `far` from the middle of the car.
pub(crate) fn part_by(m: &mut Model, trucks: &mut [Truck], middle: f32, far: f32) {
    for t in trucks.iter_mut().filter(|t| t.axles.len() == 2) {
        let by = middle + far * (t.pin - middle).signum() - t.pin;
        t.pin += by;
        t.axles.iter_mut().for_each(|a| a.at += by);
        for &[part, bone] in &t.bones {
            let p = &mut m.parts[part];
            let Binding::Skin(bones, weights, _) = &p.binding else { continue };
            p.spread.resize(bones.len(), 0.0);
            p.spread[bone] += by;
            let of = |w: &Vec<(u16, f32)>| w.first().is_some_and(|w| usize::from(w.0) == bone);
            p.positions.iter_mut().zip(weights).filter(|(_, w)| of(w)).for_each(|(v, _)| v[1] += by);
        }
    }
}

/// Where a car with such trucks stands on the rails, first its front.
pub fn pivots(trucks: &[Truck]) -> Option<[f32; 2]> {
    let (back, front) = (trucks.first()?.pin, trucks.last()?.pin);
    // the middle one of three goes as far to one side in a bend as those at the ends to the other
    let share = if trucks.len() == 3 { std::f32::consts::FRAC_1_SQRT_2 } else { 1.0 };
    (front - back > 20.0).then_some([front * share, back * share])
}

/// The car has gone `way`. `rail`: the place of the rails at a place along the car, seen from the car.
pub fn run(trucks: &[Truck], pose: &mut Pose, way: f32, rail: impl Fn(f32) -> Option<Vec3>) {
    let mut lay = |[part, bone]: Bone, by: Mat4| {
        let Some(rows) = pose.0.get_mut(part).and_then(|h| h.bones.get_mut(bone * 3..bone * 3 + 3)) else { return };
        let was = Mat4::from_cols(rows[0].into(), rows[1].into(), rows[2].into(), Vec3::ZERO.extend(1.0)).transpose();
        let now = (by * was).transpose();
        (rows[0], rows[1], rows[2]) = (now.x_axis.into(), now.y_axis.into(), now.z_axis.into());
    };
    for t in trucks {
        for a in &t.axles {
            let at = vec3(0.0, a.at, a.high);
            let turned = (way / a.high) % std::f32::consts::TAU;
            let by = Mat4::from_translation(at) * Mat4::from_rotation_x(-turned) * Mat4::from_translation(-at);
            a.bones.iter().flatten().for_each(|&b| lay(b, by));
        }
        // (cars on two axles stand on them)
        let half = (t.axles[t.axles.len() - 1].at - t.axles[0].at) * 0.5;
        if trucks.len() == 2 && half == 0.0 {
            continue;
        }
        let ends = if half == 0.0 { [t.pin; 2] } else { [t.pin - half, t.pin + half] };
        let [Some(a), Some(b)] = ends.map(&rail) else { continue };
        let (mid, d) = ((a + b) * 0.5, b - a);
        let turn = |a: f32, b: f32| if half == 0.0 { 0.0 } else { a.atan2(b).clamp(-TURN, TURN) };
        let off = vec3(mid.x.clamp(-SIDE, SIDE), 0.0, mid.z.clamp(-UP, UP));
        let by = Mat4::from_translation(off + Vec3::Y * t.pin)
            * Mat4::from_rotation_z(-turn(d.x, d.y))
            * Mat4::from_rotation_x(turn(d.z, d.y))
            * Mat4::from_translation(-Vec3::Y * t.pin);
        t.bones.iter().for_each(|&b| lay(b, by));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::Body;
    use crate::model::Couplings;
    use crate::steel::{LONG, LONG_FREIGHT, Size};

    /// Every kind of car we have, short and long, with its length.
    fn all_cars(mut each: impl FnMut(&str, &str, Body, [f32; 2])) {
        const COACHES: &[&str] = &["Passenger", "Mail"];
        const SETS: &[(&str, &str, &[&str])] = &[
            ("_v1", "_america_1830", COACHES),
            ("_v1", "_europe_1830", COACHES),
            ("_v1", "_europe_1845", COACHES),
            ("_v1", "_europe_1860", COACHES),
            ("_v1", "_wood", COACHES),
            ("_v2", "_wood_bogies", COACHES),
            ("_v2", "_heavy", COACHES),
            ("_v2", "_steel", COACHES),
            ("_v2", "_europe_early", COACHES),
            ("_v2", "_europe_late", COACHES),
            ("_v1", "_freight_1830", &["Food", "Coal", "Ore", "Oil", "Steel", "Goods", "Lumber", "Livestock", "Swine", "Fish"]),
            ("_v1", "_freight_europe_1830", &["Food", "Coal", "Ore", "Steel", "Goods", "Lumber", "Livestock", "Swine", "Fish"]),
            ("_v2", "_freight_europe_1900", &["Fish"]),
            (
                "_v2",
                "_freight_1900",
                &[
                    "Food",
                    "Coal",
                    "Ore",
                    "Oil",
                    "Steel",
                    "Goods",
                    "Lumber",
                    "Paper",
                    "Auto",
                    "Livestock",
                    "Grain",
                    "Dairy",
                    "Swine",
                    "Fish",
                ],
            ),
            ("_v2", "_freight_1935", &["Food", "Fish"]),
            ("_v2", "_freight_1950", &["Auto", "Grain"]),
        ];
        let assets = crate::assets::Assets::open(&crate::world::install_dir()).unwrap();
        for (v, style, name) in SETS.iter().flat_map(|(v, style, names)| names.iter().map(move |n| (*v, *style, *n))) {
            let file = format!("{name}_Car{v}.kfm");
            let hooks = Couplings::load(&assets, &format!("{name}_Car_dummies{v}.nif"), &file).unwrap();
            let long = if COACHES.contains(&name) { LONG } else { LONG_FREIGHT };
            let lengths = match style {
                "_wood" => vec![(hooks.length(), hooks.back)],
                "_wood_bogies" => vec![(long, -long * 0.5)],
                _ => vec![(hooks.length(), hooks.back), (long, -long * 0.5)],
            };
            for (len, back) in lengths {
                let body = Some(crate::economy::Body { style: style.into(), len, back, height: 0 });
                let size = Size::of(&crate::economy::Car { body, ..crate::economy::Car::empty(0) }, None).unwrap();
                let mut c = hooks;
                let by = size.fit(&mut c);
                let made = crate::steel::make(size, &file, None).unwrap();
                let mut body = Body::load(&assets, &file, &crate::wagons::EVENTS).unwrap();
                crate::steel::dress(&mut body, size, by, &file, &made.shape);
                each(&format!("{file} {style} {len:.0}"), style, body, [back, back + len]);
            }
        }
    }

    /// The corners of what turns with the bones `of`, in this pose.
    fn corners(m: &Model, pose: &Pose, of: impl Fn(Bone) -> bool) -> Vec<(Bone, Vec3)> {
        let mut all = Vec::new();
        for (k, p) in m.parts.iter().enumerate() {
            let Binding::Skin(_, weights, _) = &p.binding else { continue };
            for (v, w) in p.rest.iter().zip(weights) {
                let bone = [k, usize::from(w[0].0)];
                if of(bone) {
                    let row = |i: usize| {
                        let r = pose.0[k].bones[bone[1] * 3 + i];
                        r[0] * v[0] + r[1] * v[1] + r[2] * v[2] + r[3]
                    };
                    all.push((bone, vec3(row(0), row(1), row(2))));
                }
            }
        }
        all
    }

    fn middle(of: &[Vec3]) -> [Vec3; 2] {
        let (low, high) = of.iter().fold((of[0], of[0]), |(a, b), v| (a.min(*v), b.max(*v)));
        [(low + high) * 0.5, low]
    }

    #[test]
    #[ignore = "needs the original game"]
    fn all_wheels_stand_on_the_rails_and_roll() {
        all_cars(|name, _, body, [back, front]| {
            let trucks = &body.trucks;
            let axles: Vec<&Axle> = trucks.iter().flat_map(|t| &t.axles).collect();
            assert!((2..=4).contains(&axles.len()), "{name}: {trucks:?}");
            let [ahead, behind] = pivots(trucks).unwrap();
            assert!(front > ahead && ahead > behind && behind > back, "{name}");
            // a bend as sharp as any on the map, and the straight
            for r in [450.0f32, 1e6] {
                // the car stands on its pivots
                let on = |y: f32| (r * r - y * y).sqrt();
                let deep = (on(ahead) + on(behind)) * 0.5;
                let aside = |y: f32| if r < 1e5 { on(y - (ahead + behind) * 0.5) - deep } else { 0.0 };
                let rail = |y: f32| Some(vec3(aside(y), y, 0.0));
                let stand = |way: f32| {
                    let mut pose = body.pose(&[(crate::wagons::WHEELS, 0.0)]);
                    run(trucks, &mut pose, way, rail);
                    pose
                };
                let (one, other) = (stand(0.0), stand(1.0));
                for a in &axles {
                    let of = |pose: &Pose| {
                        corners(&body.model, pose, |b| a.bones.contains(&Some(b))).into_iter().map(|c| c.1).collect::<Vec<_>>()
                    };
                    let (now, then) = (of(&one), of(&other));
                    let [mid, low] = middle(&now);
                    assert!((-1.2..0.3).contains(&low.z), "{name}: {low}");
                    let off = mid.x - rail(mid.y).unwrap().x;
                    assert!(off.abs() < 1.6, "{name}, radius {r}: {off} off the rails at {}", mid.y);
                    // its top goes on twice as fast as the car, and its foot stands still
                    let top = (0..now.len()).max_by(|&a, &b| now[a].z.total_cmp(&now[b].z)).unwrap();
                    let turned = (then[top] - now[top]).y;
                    assert!((turned - now[top].z / mid.z + 1.0).abs() < 0.1, "{name}: {turned}");
                    // between the inner sides of the rails there is place for the flanges
                    let inner = now.iter().filter(|v| v.z < 2.0).map(|v| (v.x - mid.x).abs()).fold(f32::MAX, f32::min);
                    assert!(r < 1e5 || (19.5..21.4).contains(&inner), "{name}: {inner}");
                }
            }
        });
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_old_cars_have_a_box_at_each_end_of_an_axle() {
        all_cars(|name, _, body, _| {
            if !name.contains("_freight") || !name.contains("_v1") {
                return;
            }
            let axles: Vec<&Axle> = body.trucks.iter().flat_map(|t| &t.axles).collect();
            let own: Vec<Bone> = axles.iter().flat_map(|a| a.bones).flatten().collect();
            let still = corners(&body.model, &body.pose(&[(crate::wagons::WHEELS, 0.0)]), |b| !own.contains(&b));
            for (a, side) in axles.iter().flat_map(|a| [(a, -1.0), (a, 1.0)]) {
                let of_box = |v: Vec3| (v.y - a.at).abs() < 3.5 && (v.z - a.high).abs() < 3.5 && (26.0..32.5).contains(&(v.x * side));
                assert!(still.iter().filter(|c| of_box(c.1)).count() > 8, "{name}: {}", a.at);
            }
        });
    }

    #[test]
    #[ignore = "needs the original game"]
    fn nothing_of_a_car_is_in_the_way_of_its_wheels() {
        all_cars(|name, _, body, _| {
            let m = &body.model;
            let axles: Vec<&Axle> = body.trucks.iter().flat_map(|t| &t.axles).collect();
            let own = body.trucks.iter().flat_map(|t| &t.axles).flat_map(|a| a.bones).flatten().collect::<Vec<_>>();
            // (the game's bogies touch their wheels)
            let theirs = |k: usize| m.parts[k].texture.as_deref().is_some_and(|t| t.to_ascii_lowercase().ends_with(".dds"));
            for (k, p) in m.parts.iter().enumerate().filter(|p| !theirs(p.0)) {
                let turns = |i: u32| matches!(&p.binding, Binding::Skin(_, w, _) if own.contains(&[k, usize::from(w[i as usize][0].0)]));
                for t in p.triangles.iter().filter(|t| !turns(t[0])) {
                    let [a, b, c] = t.map(|i| Vec3::from(p.positions[i as usize]));
                    let n = (((b - a).length().max((c - a).length())).ceil() as usize).clamp(1, 400);
                    for (i, j) in (0..=n).flat_map(|i| (0..=n - i).map(move |j| (i, j))) {
                        let v = a + (b - a) * (i as f32 / n as f32) + (c - a) * (j as f32 / n as f32);
                        let into = |w: &&&Axle| w.high - (v.y - w.at).hypot(v.z - w.high);
                        let hit = axles.iter().find(|w| (20.6..24.6).contains(&v.x.abs()) && into(w) > 1.4);
                        assert!(hit.is_none(), "{name}: {v} {hit:?}");
                    }
                }
            }
        });
    }
}
