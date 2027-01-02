//! Puts the cars of `goods` on the bogies of the game's second models. The game's own animations go on
//! moving their loads and show or hide them.
use crate::actors::Body;
use crate::freight::hang;
use crate::goods::{Kind, build};
use crate::model::{Binding, SubMesh};
use crate::steel::{Made, Painted, SCALE, Shape, Size, put};
use crate::wagon_model::Mesh;
use macroquad::math::{Mat4, Vec3};
use std::sync::Arc;

/// The game's cars that ours take the place of.
const CARS: &[(&str, Kind)] = &[
    ("steel_car", Kind::Steel),
    ("goods_car", Kind::Goods),
    ("lumber_car", Kind::Logs),
    ("paper_car", Kind::Paper),
    ("auto_car", Kind::OldAutos),
    ("livestock_car", Kind::Stock),
    ("swine_car", Kind::Pigs),
    ("grain_car", Kind::Grain),
    ("dairy_car", Kind::Milk),
];

pub(crate) fn kind(file: &str) -> Option<Kind> {
    let stem = crate::assets::stem(file).to_ascii_lowercase();
    let name = stem.strip_suffix("_v2").unwrap_or(&stem);
    CARS.iter().find(|c| c.0 == name).map(|c| c.1)
}

/// `late`: one of those sold from 1950 on.
fn sold(file: &str, late: bool) -> Option<Kind> {
    Some(match kind(file)? {
        Kind::Grain if late => Kind::Hopper,
        Kind::OldAutos if late => Kind::Autos,
        kind => kind,
    })
}

/// The colour it is sold in.
pub(crate) fn own_paint(file: &str, late: bool) -> Option<[u8; 3]> {
    sold(file, late).map(Kind::paint)
}

pub(crate) fn make(size: Size, file: &str, late: bool) -> Option<Made> {
    let kind = sold(file, late)?;
    let main = size.chosen().unwrap_or(kind.paint());
    let built = crate::bake::kept(&size.shape(file), || build(kind, size.len() / SCALE));
    let mut meshes = built.meshes.into_iter();
    let (shell, load, doors) = (meshes.next().unwrap_or_default(), meshes.next(), meshes.next());
    let painted = Painted { doors: doors.map(|d| [d, Mesh::default()]), dark: Mesh::default() };
    let shape = Shape { shell, windows: Mesh::default(), load, painted, layers: None, gear: None };
    let name = |map: &str| format!("{}|{map}", size.shape(file));
    let baked = built.baked;
    let pictures = vec![
        (format!("{}|diff", size.key(file)), baked.layers.colour(main, main)),
        (name("nrml"), baked.normal),
        (name("spec"), baked.shine),
        (name("emsk"), baked.mirror),
    ];
    Some(Made { shape: Arc::new(shape), pictures })
}

pub(crate) fn dress(body: &mut Body, size: Size, file: &str, made: &Shape) {
    let m = &body.model;
    let world = m.worlds(&m.rest_locals());
    let Some(at) = m.parts.iter().position(crate::freight::is_body) else { return };
    let sways = m.nodes.iter().position(|n| n.name == "b_base").unwrap_or(m.parts[at].node);
    let name = |map: &str| Some(format!("{}|{map}", size.shape(file)));
    let diff = format!("{}|diff", size.key(file));
    let laid = |p: &SubMesh, mesh: &Mesh, bone: usize, turn: f32| {
        let mut p = p.clone();
        put(&mut p, mesh, &world, bone, size.centre(), &diff, turn);
        (p.normal_map, p.spec_map, p.env_mask) = (name("nrml"), name("spec"), name("emsk"));
        p
    };
    let ours = |p: &SubMesh, mesh: &Mesh, bone: usize| laid(p, mesh, bone, 1.0);
    let node = |name: &str| m.nodes.iter().position(|n| n.name == name);
    let whole = matches!(kind(file), Some(Kind::Stock | Kind::Pigs));
    let lie = |k: usize, was: &SubMesh, load: &Mesh, turn: f32| match was.binding {
        Binding::Rigid(node) => laid(was, load, node, turn),
        Binding::Skin(..) if whole => laid(was, load, sways, turn),
        Binding::Skin(..) => falling(body, k, laid(was, load, sways, turn), kind(file) == Some(Kind::Logs)),
    };
    let mut parts = Vec::new();
    for (k, was) in m.parts.iter().enumerate() {
        if !crate::freight::is_body(was) {
            parts.push(was.clone());
        } else if k == at {
            parts.push(ours(was, &made.shell, sways));
            if let Some([doors, _]) = &made.painted.doors {
                let mut p = ours(was, doors, sways);
                // (the doors of the stock car, for once)
                hang(&mut p, was, &world, ["b_bone_01", "b_bone_02"].map(node), |v| if v[0] < 0.0 { 0.0 } else { 1.0 });
                parts.push(p);
            }
            if let (Some(load), Some(Kind::Grain)) = (&made.load, kind(file)) {
                // two bones raise and sink the grain, one at each end
                let mut p = ours(was, load, sways);
                hang(&mut p, was, &world, ["b_bone_01", "b_bone_02"].map(node), |v| (v[1] / 40.0 + 0.5).clamp(0.0, 1.0));
                parts.push(p);
            }
        } else if let Some(load) = &made.load {
            // every second car has it the other way round
            parts.extend([1.0, -1.0].into_iter().enumerate().map(|(one, turn)| {
                let mut part = lie(k, was, load, turn);
                part.surface.turn = Some([one as u8, 2]);
                part
            }));
        }
    }
    let m = &mut body.model;
    m.parts = parts;
    m.min = [-42.0, size.back(), -0.3];
    m.max = [42.0, size.back() + size.len(), 112.0];
}

/// The load `p` in place of the game's, its part `k`, whose pieces fall into the car one by one.
pub(crate) fn falling(body: &Body, k: usize, mut p: SubMesh, logs: bool) -> SubMesh {
    let mut of = bodies(&p);
    if logs {
        only_long(&mut p, &of);
    } else {
        together(&p, &mut of);
    }
    scattered(body, k, p, &of)
}

/// The bodies a mesh is made of: for each corner the number of its own.
pub(crate) fn bodies(p: &SubMesh) -> Vec<usize> {
    let mut known = std::collections::HashMap::new();
    let place: Vec<usize> =
        p.positions.iter().enumerate().map(|(i, v)| *known.entry(v.map(|c| (c * 64.0).round() as i32)).or_insert(i)).collect();
    let mut up: Vec<usize> = (0..p.positions.len()).collect();
    fn top(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    for t in &p.triangles {
        let [a, b, c] = t.map(|i| top(&mut up, place[i as usize]));
        up[b] = a;
        let c = top(&mut up, c);
        up[c] = a;
    }
    place.iter().map(|&i| top(&mut up, i)).collect()
}

/// Bodies that stick in each other, like wheels in a motor car, are one piece.
fn together(p: &SubMesh, of: &mut [usize]) {
    let mut boxes = std::collections::BTreeMap::<usize, [Vec3; 2]>::new();
    for (b, v) in of.iter().zip(&p.positions) {
        let v = Vec3::from(*v);
        let s = boxes.entry(*b).or_insert([v, v]);
        *s = [s[0].min(v), s[1].max(v)];
    }
    let mut to: std::collections::BTreeMap<usize, usize> = boxes.keys().map(|&b| (b, b)).collect();
    let all: Vec<(usize, [Vec3; 2])> = boxes.into_iter().collect();
    for (i, (a, x)) in all.iter().enumerate() {
        for (b, y) in &all[..i] {
            let (low, high) = (x[0].max(y[0]) + 1.0, x[1].min(y[1]));
            let (one, other) = (to[a], to[b]);
            if low.cmplt(high).all() && one != other {
                to.values_mut().filter(|t| **t == one).for_each(|t| *t = other);
            }
        }
    }
    of.iter_mut().for_each(|b| *b = to[b]);
}

/// Logs fall on the car as a second load, which gives way to the first: leave the chains out of that.
fn only_long(p: &mut SubMesh, of: &[usize]) {
    let mut spans = std::collections::HashMap::<usize, [f32; 2]>::new();
    for (b, v) in of.iter().zip(&p.positions) {
        let s = spans.entry(*b).or_insert([f32::MAX, f32::MIN]);
        *s = [s[0].min(v[1]), s[1].max(v[1])];
    }
    p.triangles.retain(|t| {
        let [low, high] = spans[&of[t[0] as usize]];
        high - low > 60.0
    });
}

/// The game's load `k` is of pieces that each fall into the car by a bone of its own. Give each piece of
/// ours, `p`, the bone of the nearest one. They end up where they belong once the car is loaded.
fn scattered(body: &Body, k: usize, mut p: SubMesh, body_of: &[usize]) -> SubMesh {
    let was = &body.model.parts[k];
    let Binding::Skin(bones, weights, own) = &was.binding else { return p };
    let act = crate::wagons::LOAD;
    let pose = body.pose(&[(act, body.lasts(act))]);
    let rows = &pose.0[k].bones;
    let matrix = |b: usize| Mat4::from_cols_array_2d(&[rows[b * 3], rows[b * 3 + 1], rows[b * 3 + 2], [0.0, 0.0, 0.0, 1.0]]).transpose();
    // where each bone has its pieces
    let mut middles = vec![(Vec3::ZERO, 0.0f32); bones.len()];
    for (v, w) in was.rest.iter().zip(weights) {
        let Some(&(b, _)) = w.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
        let at = matrix(b.into()).transform_point3(Vec3::from(*v));
        middles[usize::from(b)].0 += at;
        middles[usize::from(b)].1 += 1.0;
    }
    let long = |all: &mut dyn Iterator<Item = f32>| all.fold(1.0f32, |a, y| a.max(y.abs()));
    let reach = long(&mut middles.iter().filter(|m| m.1 > 0.0).map(|m| m.0.y / m.1));
    let own_reach = long(&mut p.positions.iter().map(|v| v[1]));
    let mut bone_of = std::collections::HashMap::<usize, usize>::new();
    let mut spans = std::collections::HashMap::<usize, (Vec3, f32)>::new();
    for (&b, v) in body_of.iter().zip(&p.positions) {
        let s = spans.entry(b).or_default();
        s.0 += Vec3::from(*v);
        s.1 += 1.0;
    }
    for (piece, (sum, n)) in spans {
        let mid = sum / n * Vec3::new(1.0, reach / own_reach, 1.0);
        let far = |m: &(Vec3, f32)| if m.1 > 0.0 { (m.0 / m.1 - mid).length_squared() } else { f32::MAX };
        let near = (0..middles.len()).min_by(|&a, &b| far(&middles[a]).total_cmp(&far(&middles[b]))).unwrap_or(0);
        bone_of.insert(piece, near);
    }
    let backs: Vec<Mat4> = (0..bones.len()).map(|b| matrix(b).inverse()).collect();
    let of: Vec<usize> = body_of.iter().map(|b| bone_of[b]).collect();
    p.rest = p.positions.iter().zip(&of).map(|(v, &b)| backs[b].transform_point3(Vec3::from(*v)).to_array()).collect();
    p.rest_normals =
        p.normals.iter().zip(&of).map(|(n, &b)| backs[b].transform_vector3(Vec3::from(*n)).normalize_or_zero().to_array()).collect();
    p.binding = Binding::Skin(bones.clone(), of.iter().map(|&b| vec![(b as u16, 1.0)]).collect(), own.clone());
    p.spread.clone_from(&was.spread);
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::Car;

    #[test]
    fn it_knows_the_games_second_cars() {
        assert_eq!(kind("Steel_Car.kfm"), Some(Kind::Steel));
        assert_eq!([kind("Lumber_Car_v2.KFM"), kind("Paper_Car_v2.kfm")], [Some(Kind::Logs), Some(Kind::Paper)]);
        for other in ["Steel_Car_v1.kfm", "Food_Car_v2.kfm", "Gold_Car.kfm", ""] {
            assert_eq!(kind(other), None, "{other}");
        }
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_games_animations_show_and_hide_their_loads() {
        let assets = crate::assets::Assets::open(&crate::world::install_dir()).unwrap();
        for &(name, kind) in CARS {
            for (style, len) in [("_freight_1900", 211.0), ("_freight_1950", 211.0), ("_freight_1950", crate::steel::LONG_FREIGHT)] {
                let file = format!("{name}_v2.kfm");
                let body = Some(crate::economy::Body { style: style.into(), len, back: -len * 0.5, height: 0 });
                let size = Size::of(&Car { body, ..Car::empty(0) }, None).unwrap();
                assert!(size.fits(&file) && !size.painted());
                let made = crate::steel::make(size, &file, None).unwrap();
                let mut body = Body::load(&assets, &file, &crate::wagons::EVENTS).unwrap();
                let wheels = body.model.parts.iter().filter(|p| !crate::freight::is_body(p)).count();
                crate::steel::dress(&mut body, size, [0.0; 2], &file, &made.shape);
                let ours: Vec<usize> = (0..body.model.parts.len()).filter(|&k| crate::freight::is_body(&body.model.parts[k])).collect();
                assert_eq!(body.model.parts.len() - ours.len(), wheels);
                for p in ours.iter().map(|&k| &body.model.parts[k]) {
                    for name in [&p.texture, &p.normal_map, &p.spec_map, &p.env_mask].into_iter().flatten() {
                        assert!(made.pictures.iter().any(|m| m.0 == *name), "{file}: {name}");
                    }
                }
                // from where to where a part reaches at the end of an animation, and how solid it is
                let seen = |k: usize, act: usize| {
                    let p = &body.model.parts[k];
                    let held = &body.pose(&[(act, body.lasts(act))]).0[k];
                    let place = |v: usize| {
                        let weights = match &p.binding {
                            Binding::Rigid(_) => vec![(0, 1.0)],
                            Binding::Skin(_, w, _) => w[v].clone(),
                        };
                        let one = |&(b, w): &(u16, f32)| {
                            let row = |r: usize| {
                                macroquad::math::Vec4::from(held.bones[b as usize * 3 + r]).dot(Vec3::from(p.rest[v]).extend(1.0))
                            };
                            Vec3::new(row(0), row(1), row(2)) * w
                        };
                        weights.iter().map(one).sum::<Vec3>()
                    };
                    let all: Vec<Vec3> = p.triangles.iter().flatten().map(|&i| place(i as usize)).collect();
                    let low = all.iter().copied().fold(Vec3::MAX, Vec3::min);
                    (low, all.iter().copied().fold(Vec3::MIN, Vec3::max), held.solid)
                };
                let inside = |(low, high, _): &(Vec3, Vec3, f32)| {
                    low.x > -44.0 && high.x < 44.0 && low.y > -len * 0.5 - 2.0 && high.y < len * 0.5 + 2.0 && low.z > 8.0 && high.z < 122.0
                };
                for &k in &ours[..1] {
                    assert!(inside(&seen(k, 1)), "{file}: {:?}", seen(k, 1));
                }
                let load = crate::wagons::LOAD;
                match kind {
                    Kind::Milk => assert_eq!(ours.len(), 1),
                    // it sinks out of sight
                    Kind::Grain => assert!(seen(ours[1], 1).1.z > seen(ours[1], 2).1.z + 10.0, "{file}"),
                    _ => {
                        let first = ours[if matches!(kind, Kind::Stock | Kind::Pigs) { 2 } else { 1 }];
                        let (full, empty) = (seen(first, 1), seen(first, 2));
                        if matches!(kind, Kind::Stock | Kind::Pigs) {
                            // its doors slide along the sides, out of the doorway and over their rails
                            let p = &body.model.parts[ours[1]];
                            let Binding::Skin(_, weights, _) = &p.binding else { panic!("{file}") };
                            for side in [-1.0f32, 1.0] {
                                let v = p.positions.iter().position(|v| v[0] * side > 30.0).unwrap();
                                let b = usize::from(weights[v][0].0) * 3;
                                let along = |act: usize| {
                                    let row = body.pose(&[(act, 0.0)]).0[ours[1]].bones[b + 1];
                                    macroquad::math::Vec4::from(row).dot(Vec3::from(p.rest[v]).extend(1.0))
                                };
                                let way = (along(2) - along(1)) * side;
                                assert!(way > 30.0 && way < 45.0, "{file}: {way}");
                            }
                        }
                        assert!(inside(&full) && full.2 == 1.0 && empty.2 == 0.0, "{file}: {full:?} {empty:?}");
                        let fallen = seen(ours[ours.len() - 1], load);
                        // (logs have given way to those that stay by then)
                        assert!(inside(&fallen) && (fallen.2 == 1.0 || kind == Kind::Logs), "{file}: {fallen:?}");
                    }
                }
            }
        }
    }
}
