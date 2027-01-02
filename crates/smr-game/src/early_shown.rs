//! Puts the cars of `early_flat` on the game's first models for steel, goods and wood. The game's own
//! animations go on showing and hiding their loads, and let crates and logs fall on them.
use crate::actors::Body;
use crate::early_flat::{build, load, places};
use crate::early_model::Gear;
use crate::model::{Binding, Node, SubMesh, Xf};
use crate::steel::{Made, Painted, SCALE, Shape, Size, put};
use crate::wagon_model::Mesh;
use std::sync::Arc;

/// `top`: how high the roof of a car is behind this engine.
pub(crate) fn make(size: Size, file: &str, top: f32, european: bool) -> Option<Made> {
    let load = load(file)?;
    let long = size.len() / SCALE;
    let car = crate::bake::kept(&size.shape(file), || build(load, long, top, european));
    let mut meshes = car.meshes.into_iter();
    let [shell, frame, wheels, cargo] = std::array::from_fn(|_| meshes.next().unwrap_or_default());
    let pictures = crate::freight::pictures(size, file, car.baked, [size.chosen().unwrap_or(load.paint(european)); 2]);
    let gear = Gear { wheels, at: places(load, long, top, european).axles, frame };
    let painted = Painted { doors: None, dark: Mesh::default() };
    let shape = Shape { shell, windows: Mesh::default(), load: Some(cargo), painted, layers: None, gear: Some(gear) };
    Some(Made { shape: Arc::new(shape), pictures })
}

pub(crate) fn dress(body: &mut Body, size: Size, file: &str, made: &Shape) {
    let (Some(gear), Some(cargo)) = (&made.gear, &made.load) else { return };
    rolling(body, gear);
    let m = &body.model;
    let world = m.worlds(&m.rest_locals());
    // (the logs of the lumber car come before the car itself, which alone is seen when it is empty)
    let empty = body.pose(&[(crate::wagons::EMPTY, 0.0)]);
    let bodies = || m.parts.iter().enumerate().filter(|p| crate::freight::is_body(p.1));
    let Some((at, was)) = bodies().find(|p| empty.0[p.0].solid > 0.5) else { return };
    let sways = m.node("b_base").unwrap_or(was.node);
    let name = |map: &str| Some(format!("{}|{map}", size.shape(file)));
    let diff = format!("{}|diff", size.key(file));
    let mapped = |mut p: SubMesh| {
        p.texture = Some(diff.clone());
        (p.normal_map, p.spec_map, p.env_mask) = (name("nrml"), name("spec"), name("emsk"));
        p
    };
    let laid = |was: &SubMesh, mesh: &Mesh, bone: usize| {
        let mut p = was.clone();
        put(&mut p, mesh, &world, bone, size.centre(), "", 1.0);
        mapped(p)
    };
    let mut parts = vec![laid(was, &made.shell, sways)];
    let logs = load(file) == Some(crate::early_flat::Load::Logs);
    for (k, was) in bodies().filter(|p| p.0 != at) {
        // every second car has it the other way round
        for (turn, mesh) in [cargo.clone(), around(cargo)].iter().enumerate() {
            let mut p = match was.binding {
                Binding::Rigid(node) => laid(was, mesh, node),
                Binding::Skin(..) => crate::shown::falling(body, k, laid(was, mesh, sways), logs),
            };
            p.surface.turn = Some([turn as u8, 2]);
            parts.push(p);
        }
    }
    if let Some(wheels) = m.parts.iter().find(|p| !crate::freight::is_body(p)) {
        parts.extend(crate::steel::roll(wheels, m, &world, size, gear).map(mapped));
    }
    let m = &mut body.model;
    m.parts = parts;
    m.min = [-45.0, size.back() - 1.0, -1.0];
    m.max = [45.0, size.back() + size.len() + 1.0, 115.0];
}

/// The same load turned half around on its place, which need not be the middle of the car.
fn around(load: &Mesh) -> Mesh {
    let (low, high) = load.positions.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
    let mut m = load.clone();
    m.positions.iter_mut().for_each(|p| (p[0], p[1]) = (low + high - p[0], -p[1]));
    m.normals.iter_mut().for_each(|n| (n[0], n[1]) = (-n[0], -n[1]));
    m
}

/// The wheels of the game's first car for wood hang on no bone and never turn. Give it those of the
/// others.
fn rolling(body: &mut Body, gear: &Gear) {
    let nodes = &mut body.model.nodes;
    if nodes.iter().any(|n| n.name.starts_with("b_wheel")) {
        return;
    }
    let mut add = |name: String, trans: [f32; 3]| {
        // (no animation of its file means it)
        let local = Xf { trans, ..Xf::ID };
        nodes.push(Node { name, first: true, block: usize::MAX, parent: None, local, ground: None });
    };
    add("WHEEL_Layer".into(), [0.0; 3]);
    for (k, x) in gear.at.iter().enumerate() {
        add(format!("b_wheel_{:02}", k + 1), [0.0, x * SCALE, crate::early_model::AXLE * SCALE]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::Car;
    use macroquad::math::Vec3;

    #[test]
    fn a_load_turned_around_lies_on_the_same_place() {
        let c = build(crate::early_flat::Load::Goods, 85.1, 40.93, true);
        let (one, other) = (&c.meshes[3], around(&c.meshes[3]));
        let span = |m: &Mesh, k: usize| m.positions.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[k]), b.max(p[k])));
        let ((a, b), (c, d)) = (span(one, 0), span(&other, 0));
        assert!((a - c).abs() < 0.01 && (b - d).abs() < 0.01 && a + b < -5.0, "{a} {b} {c} {d}");
        assert_ne!(one.positions, other.positions);
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_games_animations_show_and_hide_the_loads_of_the_first_flat_cars() {
        let assets = crate::assets::Assets::open(&crate::world::install_dir()).unwrap();
        for file in ["Steel_Car_v1.kfm", "Goods_Car_v1.kfm", "Lumber_Car_v1.kfm"] {
            for (style, len) in
                [("_freight_1830", 199.9), ("_freight_europe_1830", 173.8), ("_freight_europe_1830", crate::steel::LONG_FREIGHT)]
            {
                let at = format!("{file} {style} {len}");
                let body = Some(crate::economy::Body { style: style.into(), len, back: -len * 0.5, height: 1 });
                let size = Size::of(&Car { body, ..Car::empty(0) }, None).unwrap();
                assert!(size.fits(file) && !size.fits(&file.replace("_v1", "_v2")) && size.painted_as(file), "{at}");
                let made = crate::steel::make(size, file, None).unwrap();
                let mut body = Body::load(&assets, file, &crate::wagons::EVENTS).unwrap();
                crate::steel::dress(&mut body, size, [0.0; 2], file, &made.shape);
                for name in body.model.parts.iter().flat_map(|p| [&p.texture, &p.normal_map, &p.spec_map, &p.env_mask]).flatten() {
                    assert!(made.pictures.iter().any(|m| m.0 == *name), "{at}: {name}");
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
                        let row = |b: u16, r: usize| {
                            macroquad::math::Vec4::from(held.bones[usize::from(b) * 3 + r]).dot(Vec3::from(p.rest[v]).extend(1.0))
                        };
                        weights.iter().map(|&(b, w)| Vec3::new(row(b, 0), row(b, 1), row(b, 2)) * w).sum::<Vec3>()
                    };
                    let all: Vec<Vec3> = p.triangles.iter().flatten().map(|&i| place(i as usize)).collect();
                    let low = all.iter().copied().fold(Vec3::MAX, Vec3::min);
                    (low, all.iter().copied().fold(Vec3::MIN, Vec3::max), held.solid)
                };
                let inside = |(low, high, _): &(Vec3, Vec3, f32)| {
                    low.x > -44.0 && high.x < 44.0 && low.y > -len * 0.5 - 2.0 && high.y < len * 0.5 + 2.0 && low.z > 3.0 && high.z < 122.0
                };
                // the car itself is there, full and empty
                for act in [1, 2] {
                    let shell = seen(0, act);
                    assert!(inside(&shell) && shell.2 == 1.0, "{at}: {shell:?}");
                }
                let loads: Vec<usize> = (1..body.model.parts.len()).filter(|&k| body.model.parts[k].surface.turn.is_some()).collect();
                let lies: Vec<_> = loads.iter().filter(|&&k| seen(k, 1).2 == 1.0).collect();
                assert_eq!(lies.len(), 2, "{at}: one for every second car");
                for &&k in &lies {
                    let (full, empty) = (seen(k, 1), seen(k, 2));
                    assert!(inside(&full) && full.0.z > 24.0 && full.1.z > 55.0 && empty.2 == 0.0, "{at}: {full:?} {empty:?}");
                }
                for &k in &loads {
                    // once it is loaded all of it lies on the car
                    let fallen = seen(k, crate::wagons::LOAD);
                    assert!(inside(&fallen), "{at}: {fallen:?}");
                }
            }
        }
    }
}
