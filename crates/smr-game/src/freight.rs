//! Our freight cars on the bogies of the game's second models. The game's own animations move their
//! doors and their load.
use crate::bake::Baked;
use crate::freight_model::Kind;
use crate::model::{Binding, Model, SubMesh, Xf};
use crate::steel::{Made, Painted, Picture, SCALE, Shape, Size, put};
use crate::wagon_model::Mesh;
use crate::{hopper, steel_reefer, tank_car, wooden_reefer};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Load {
    /// In a closed car.
    Boxed,
    Coal,
    Ore,
    Oil,
    /// From 1900 on in a refrigerator car. The older cars for it are in `early_stock`.
    Fish,
}

/// The game's cars that ours take the place of. Those that show their load are in `shown`, the others
/// stay.
const CARS: &[(&str, Load)] =
    &[("food_car", Load::Boxed), ("coal_car", Load::Coal), ("ore_car", Load::Ore), ("oil_car", Load::Oil), ("fish_car", Load::Fish)];

pub(crate) fn load(file: &str) -> Option<Load> {
    let stem = crate::assets::stem(file).to_ascii_lowercase();
    let name = stem.strip_suffix("_v2").or(stem.strip_suffix("_v1")).unwrap_or(&stem);
    CARS.iter().find(|c| c.0 == name).map(|c| c.1)
}

impl Load {
    fn kind(self, wooden: bool) -> Kind {
        match self {
            Self::Boxed | Self::Fish if wooden => Kind::WoodenBox,
            Self::Boxed | Self::Fish => Kind::SteelBox,
            Self::Coal => Kind::CoalHopper,
            Self::Ore => Kind::OreHopper,
            Self::Oil => Kind::Tank,
        }
    }

    /// The main colour: yellow or orange, blue, oxide red, black, for fish as light as ice.
    fn paint(self, wooden: bool) -> [u8; 3] {
        match self {
            Self::Boxed if wooden => [226, 176, 30],
            Self::Boxed => [222, 146, 30],
            // (green ones were lost against the grass)
            Self::Coal => [42, 68, 104],
            Self::Ore => [104, 50, 38],
            Self::Oil => [54, 59, 68],
            Self::Fish if wooden => [198, 206, 200],
            Self::Fish => [136, 170, 182],
        }
    }

    /// The second one, where a car has it: the letters of the refrigerator cars, dark on light paint, and
    /// the dome of the tank car.
    fn second(self, main: [u8; 3]) -> [u8; 3] {
        match self {
            Self::Boxed | Self::Fish if main.iter().map(|&c| u32::from(c)).sum::<u32>() > 300 => [38, 36, 38],
            _ => [214, 201, 172],
        }
    }
}

/// The colour the car for `file` is sold in.
pub(crate) fn own_paint(file: &str, wooden: bool) -> Option<[u8; 3]> {
    load(file).map(|l| l.paint(wooden))
}

pub(crate) fn make(size: Size, file: &str, wooden: bool) -> Option<Made> {
    let load = load(file)?;
    let kind = load.kind(wooden);
    let (length, height) = (size.len() / SCALE, kind.height());
    let built = crate::bake::kept(&size.shape(file), || match kind {
        Kind::WoodenBox => wooden_reefer::build(length, height, load == Load::Fish),
        Kind::SteelBox => steel_reefer::build(length, height, load == Load::Fish),
        Kind::CoalHopper | Kind::OreHopper => hopper::build(length, height, kind == Kind::OreHopper),
        Kind::Tank => tank_car::build(length, height),
    });
    let mut meshes = built.meshes.into_iter();
    let [shell, door, heap] = std::array::from_fn(|_| meshes.next().unwrap_or_default());
    let there = |m: Mesh| Some(m).filter(|m| !m.triangles.is_empty());
    let painted = Painted { doors: there(door).map(|d| [d, Mesh::default()]), dark: Mesh::default() };
    let shape = Shape { shell, windows: Mesh::default(), load: there(heap), painted, layers: None, gear: None };
    let main = size.chosen().unwrap_or(load.paint(wooden));
    Some(Made { shape: Arc::new(shape), pictures: pictures(size, file, built.baked, [main, load.second(main)]) })
}

pub(crate) fn pictures(size: Size, file: &str, baked: Baked, [main, second]: [[u8; 3]; 2]) -> Vec<(String, Picture)> {
    let name = |map: &str| format!("{}|{map}", size.shape(file));
    vec![
        (format!("{}|diff", size.key(file)), baked.layers.colour(main, second)),
        (name("nrml"), baked.normal),
        (name("spec"), baked.shine),
        (name("emsk"), baked.mirror),
    ]
}

/// The kind of a car from before 1900 and the colour it is sold in.
fn first(load: Load, european: bool) -> Option<(crate::early_freight::Kind, [u8; 3])> {
    use crate::early_freight::Kind;
    Some(match load {
        Load::Fish => return None,
        Load::Boxed if european => (Kind::Van, [144, 52, 46]),
        Load::Coal if european => (Kind::Wagon, [106, 112, 118]),
        Load::Ore if european => (Kind::OreWagon, [122, 68, 52]),
        Load::Boxed => (Kind::Boxcar, [148, 60, 48]),
        Load::Coal => (Kind::Coal, [140, 64, 50]),
        Load::Ore => (Kind::Ore, [92, 92, 88]),
        Load::Oil => (Kind::Oil, [92, 60, 44]),
    })
}

pub(crate) fn first_paint(file: &str, european: bool) -> Option<[u8; 3]> {
    let flat = || crate::early_flat::load(file).map(|l| l.paint(european));
    let live = || crate::early_stock::load(file).map(|l| l.paint(european));
    load(file).and_then(|l| first(l, european)).map(|f| f.1).or_else(flat).or_else(live)
}

/// One from before 1900, on the game's first car.
pub(crate) fn make_first(size: Size, file: &str, top: f32, european: bool) -> Option<Made> {
    use crate::early_freight::{build, places};
    use crate::steel::{dot, grey, room};
    let (kind, paint) = first(load(file)?, european)?;
    let long = size.len() / SCALE;
    let car = crate::bake::kept(&size.shape(file), || build(kind, long, top));
    let mut meshes = car.meshes.into_iter();
    let [shell, frame, wheels, door, load] = std::array::from_fn(|_| meshes.next().unwrap_or_default());
    let places = places(kind, long, top);
    let name = |map: &str| format!("{}|{map}", size.shape(file));
    let mut pictures = pictures(size, file, car.baked, [size.chosen().unwrap_or(paint); 2]);
    let doors = (!places.doors.is_empty()).then(|| {
        pictures.extend([(name("room"), room()), (name("flat"), dot([128, 128, 255, 255])), (name("matt"), dot(grey(0)))]);
        [door, crate::steel::doorways(&places.doors, places.wall)]
    });
    let load = Some(load).filter(|m| !m.triangles.is_empty());
    let gear = crate::early_model::Gear { wheels, at: places.axles, frame };
    let painted = Painted { doors, dark: Mesh::default() };
    let shape = Shape { shell, windows: Mesh::default(), load, painted, layers: None, gear: Some(gear) };
    Some(Made { shape: Arc::new(shape), pictures })
}

/// The same for the first cars: one bone moves both doors, and what lies in an open car sinks just
/// into its floor.
fn dress_first(m: &mut Model, size: Size, file: &str, made: &Shape, gear: &crate::early_model::Gear) {
    let world = m.worlds(&m.rest_locals());
    let Some(at) = m.parts.iter().position(is_body) else { return };
    let node = |name: &str| m.nodes.iter().position(|n| n.name == name);
    let sways = node("b_base").unwrap_or(m.parts[at].node);
    let was = m.parts[at].clone();
    let name = |map: &str| Some(format!("{}|{map}", size.shape(file)));
    let diff = Some(format!("{}|diff", size.key(file)));
    let mapped = |mut p: SubMesh| {
        p.texture.clone_from(&diff);
        (p.normal_map, p.spec_map, p.env_mask) = (name("nrml"), name("spec"), name("emsk"));
        p
    };
    let part = |mesh: &Mesh| {
        let mut p = was.clone();
        put(&mut p, mesh, &world, sways, size.centre(), "", 1.0);
        mapped(p)
    };
    let mut parts = vec![part(&made.shell)];
    if let Some([door, doorway]) = &made.painted.doors {
        let mut room = part(doorway);
        (room.texture, room.normal_map, room.spec_map, room.env_mask) = (name("room"), name("flat"), name("matt"), name("matt"));
        let mut door = part(door);
        hang(&mut door, &was, &world, ["b_doors"; 2].map(node), |_| 0.0);
        parts.extend([room, door]);
    }
    if let Some(load) = &made.load {
        // how far the game lets it down, and where the floor is
        const DROP: f32 = 46.0;
        const FLOOR: f32 = 28.6;
        let mut heap = part(load);
        hang(&mut heap, &was, &world, ["b_base", "b_bone_02"].map(node), |v| ((v[2] - FLOOR) / DROP).clamp(0.0, 1.0));
        parts.push(heap);
    }
    if let Some(wheels) = m.parts.iter().find(|p| !is_body(p)) {
        parts.extend(crate::steel::roll(wheels, m, &world, size, gear).map(mapped));
    }
    m.parts = parts;
    m.min = [-45.0, size.centre() - size.len() * 0.5 - 1.0, -1.0];
    m.max = [45.0, size.centre() + size.len() * 0.5 + 1.0, 115.0];
}

/// The part of the car itself, not its wheels.
pub(crate) fn is_body(p: &SubMesh) -> bool {
    // (those of the first cars: "4w_spring_1850")
    let picture = p.texture.as_deref().unwrap_or_default().to_ascii_lowercase();
    !picture.contains("wheel") && !picture.starts_with("4w_") && !picture.starts_with("2w_")
}

pub(crate) fn dress(m: &mut Model, size: Size, file: &str, made: &Shape) {
    if let Some(gear) = &made.gear {
        return dress_first(m, size, file, made, gear);
    }
    let world = m.worlds(&m.rest_locals());
    let Some(at) = m.parts.iter().position(is_body) else { return };
    let node = |name: &str| m.nodes.iter().position(|n| n.name == name);
    let sways = node("b_base").unwrap_or(m.parts[at].node);
    let was = m.parts[at].clone();
    let name = |map: &str| Some(format!("{}|{map}", size.shape(file)));
    let doors = made.painted.doors.as_ref();
    // its doors open to the other end than those of the game's car
    let turn = if doors.is_some() { -1.0 } else { 1.0 };
    let part = |mesh: &Mesh, diff: Option<String>| {
        let mut p = was.clone();
        put(&mut p, mesh, &world, sways, size.centre(), &diff.unwrap_or_default(), turn);
        (p.normal_map, p.spec_map, p.env_mask) = (name("nrml"), name("spec"), name("emsk"));
        p
    };
    let diff = Some(format!("{}|diff", size.key(file)));
    let mut parts = vec![part(&made.shell, diff.clone())];
    if let Some([mesh, _]) = doors {
        let mut door = part(mesh, diff.clone());
        if let Some(slide) = node(crate::doors::SLIDE) {
            put(&mut door, mesh, &world, slide, size.centre(), diff.as_deref().unwrap_or_default(), turn);
        } else {
            let bones = ["b_door_01", "b_door_02"].map(node);
            hang(&mut door, &was, &world, bones, |v| if v[0] < 0.0 { 0.0 } else { 1.0 });
        }
        parts.push(door);
    }
    if let Some(load) = &made.load {
        let mut heap = part(load, diff);
        // two bones carry it, one at each end
        hang(&mut heap, &was, &world, ["b_bone_01", "b_bone_02"].map(node), |v| (v[1] / 40.0 + 0.5).clamp(0.0, 1.0));
        parts.push(heap);
    }
    let mut old = std::mem::take(&mut m.parts);
    old.retain(|p| !is_body(p));
    parts.extend(old);
    m.parts = parts;
}

/// Let two of the bones of the game's car move this, each vertex so much by the `second`.
pub(crate) fn hang(p: &mut SubMesh, was: &SubMesh, world: &[Xf], nodes: [Option<usize>; 2], second: impl Fn([f32; 3]) -> f32) {
    let Binding::Skin(bones, _, own) = &was.binding else { return };
    let find = |node: Option<usize>| bones.iter().position(|b| Some(b.0) == node);
    let [Some(a), Some(b)] = nodes.map(find) else { return };
    let back = was.bones(world)[a].back();
    p.rest = p.positions.iter().map(|&v| back.apply(v)).collect();
    p.rest_normals = p.normals.iter().map(|&v| back.apply_dir(v)).collect();
    let share = |&v: &[f32; 3]| {
        let k = second(v);
        [(a as u16, 1.0 - k), (b as u16, k)].into_iter().filter(|w| w.1 > 0.0).collect()
    };
    p.binding = Binding::Skin(bones.clone(), p.positions.iter().map(share).collect(), own.clone());
    p.spread.clone_from(&was.spread);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::Body;
    use crate::economy::Car;
    use crate::steel::LONG_FREIGHT;

    #[test]
    fn only_five_of_the_games_cars_change() {
        assert_eq!(load("Food_Car.kfm"), Some(Load::Boxed));
        assert_eq!([load("coal_car_v2.KFM"), load("Ore_Car_v2.kfm")], [Some(Load::Coal), Some(Load::Ore)]);
        assert_eq!(load("Oil_Car_v2.kfm"), Some(Load::Oil));
        assert_eq!(load("Coal_Car_v1.kfm"), Some(Load::Coal));
        assert_eq!(load("Fish_Car_v2.kfm"), Some(Load::Fish));
        for other in ["Pharm_Car.kfm", "Goods_Car_v2.kfm", "Grain_Car.Kfm", "Steel_Car.kfm", "Passenger_Car_v2.kfm", ""] {
            assert_eq!(load(other), None, "{other}");
        }
    }

    #[test]
    fn food_takes_the_colour_of_its_train_with_letters_one_can_read() {
        let grey = |c: [u8; 3]| c.iter().map(|&v| i32::from(v)).sum::<i32>() / 3;
        let all = crate::car_paint::ALL.iter().map(|p| p.rgb);
        for main in all.chain([true, false].map(|wooden| Load::Boxed.paint(wooden))) {
            assert!((grey(main) - grey(Load::Boxed.second(main))).abs() > 60, "{main:?}");
        }
        let size = |style: &str, cars| {
            let body = Some(crate::economy::Body { style: style.into(), len: 211.6, back: -105.8, height: 0 });
            Size::of(&Car { body, ..Car::empty(0) }, cars).unwrap()
        };
        for (style, file) in [
            ("_freight_1830", "Oil_Car_v1.kfm"),
            ("_freight_europe_1830", "Coal_Car_v1.kfm"),
            ("_freight_1900", "Steel_Car_v2.kfm"),
            ("_freight_1950", "Grain_Car_v2.kfm"),
        ] {
            assert!(size(style, None).painted_as(file) && size(style, None).own_paint(file).is_some(), "{file}");
        }
        for style in ["_freight_1900", "_freight_1935"] {
            assert_eq!([None, Some(1)].map(|c| size(style, c).chosen()), [None, Some(crate::car_paint::MAROON.rgb)]);
        }
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_first_cars_roll_open_and_empty_with_the_games_animations() {
        let assets = crate::assets::Assets::open(&crate::world::install_dir()).unwrap();
        for (file, style, len) in [
            ("Food_Car_v1.kfm", "_freight_1830", 197.0),
            ("Coal_Car_v1.kfm", "_freight_1830", 188.6),
            ("Ore_Car_v1.kfm", "_freight_1830", 188.6),
            ("Oil_Car_v1.kfm", "_freight_1830", LONG_FREIGHT),
            ("Food_Car_v1.kfm", "_freight_1830", LONG_FREIGHT),
            ("Mail_Car_v1.kfm", "_america_1830", 177.1),
            ("Mail_Car_v1.kfm", "_europe_1845", 300.0),
            ("Passenger_Car_v1.kfm", "_europe_1830", 180.2),
            ("Passenger_Car_v1.kfm", "_europe_1845", 300.0),
            ("Passenger_Car_v1.kfm", "_europe_1860", 180.2),
            ("Mail_Car_v1.kfm", "_europe_1860", 300.0),
        ] {
            let body = Some(crate::economy::Body { style: style.into(), len, back: -len * 0.5, height: 0 });
            let size = Size::of(&Car { body, ..Car::empty(0) }, None).unwrap();
            assert!(size.fits(file) && !size.fits(&file.replace("_v1", "_v2")));
            let made = crate::steel::make(size, file, None).unwrap();
            let mut body = Body::load(&assets, file, &crate::wagons::EVENTS).unwrap();
            let turning = body.model.nodes.iter().filter(|n| n.name.starts_with("b_wheel")).count();
            crate::steel::dress(&mut body, size, [0.0; 2], file, &made.shape);
            // where the corners of part `k` are in the first moment of an animation
            let all = |k: usize, act: usize, t: f32| -> Vec<[f32; 3]> {
                let p = &body.model.parts[k];
                let rows = &body.pose(&[(act, t)]).0[k].bones;
                let one = |(v, r): (usize, &[f32; 3])| {
                    let weights = match &p.binding {
                        Binding::Rigid(_) => vec![(0, 1.0)],
                        Binding::Skin(_, w, _) => w[v].clone(),
                    };
                    [0, 1, 2].map(|row| {
                        let moved = |&(b, w): &(u16, f32)| {
                            let m = rows[b as usize * 3 + row];
                            w * (m[0] * r[0] + m[1] * r[1] + m[2] * r[2] + m[3])
                        };
                        weights.iter().map(moved).sum::<f32>()
                    })
                };
                p.rest.iter().enumerate().map(one).collect()
            };
            let span = |v: &[[f32; 3]], k: usize| v.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[k]), b.max(p[k])));
            let parts: Vec<usize> = (0..body.model.parts.len()).filter(|&k| !body.model.parts[k].triangles.is_empty()).collect();
            let gear = made.shape.gear.as_ref().unwrap();
            // the wheels stand on the rails, each pair in its place, and turn with the game's
            let axles = gear.at.len();
            let wheels = parts.iter().copied().find(|&k| body.model.parts[k].spread.len() == axles).unwrap();
            let still = all(wheels, 1, 0.0);
            let each = still.len() / axles;
            for (pair, x) in still.chunks(each).zip(&gear.at) {
                let ((back, front), (low, high)) = (span(pair, 1), span(pair, 2));
                assert!(((back + front) * 0.5 - x * SCALE).abs() < 0.3, "{file} {back} {front} {x}");
                let most = if style == "_europe_1860" { 26.0..28.5 } else { 19.0..22.0 };
                assert!((-1.5..0.3).contains(&low) && most.contains(&high), "{file} {low} {high}");
            }
            assert!(turning > 1 && all(wheels, 0, 0.4) != all(wheels, 0, 0.0), "{file}");
            let whole = parts.iter().map(|&k| span(&all(k, 1, 0.0), 1)).fold((f32::MAX, f32::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
            assert!((whole.1 - whole.0 - len).abs() < 4.0, "{file} {whole:?}");
            let moves = |k: usize, row: usize| {
                let (full, empty) = (span(&all(k, 1, 0.0), row), span(&all(k, 2, 0.0), row));
                (empty.0 - full.0, empty.1)
            };
            match (file, load(file)) {
                (_, Some(Load::Boxed)) => assert_eq!(parts.iter().filter(|&&k| (moves(k, 1).0 + 55.0).abs() < 1.0).count(), 1),
                (_, Some(Load::Coal | Load::Ore)) => {
                    // it ends within the floor
                    let ends: Vec<f32> = parts.iter().map(|&k| moves(k, 2)).filter(|m| m.0 < -5.0).map(|m| m.1).collect();
                    assert!(matches!(ends[..], [z] if (27.0..29.5).contains(&z)), "{ends:?}");
                }
                ("Mail_Car_v1.kfm", _) if style == "_america_1830" => {
                    assert_eq!(parts.iter().filter(|&&k| (moves(k, 1).0 + 52.0).abs() < 2.0).count(), 1);
                }
                _ => {}
            }
        }
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_games_animations_open_the_doors_and_empty_the_hopper() {
        let assets = crate::assets::Assets::open(&crate::world::install_dir()).unwrap();
        for (file, style, len) in [
            ("Food_Car_v2.kfm", "_freight_1900", 211.6),
            ("Food_Car_v2.kfm", "_freight_1935", 211.6),
            ("Coal_Car_v2.kfm", "_freight_1900", 211.0),
            ("Ore_Car_v2.kfm", "_freight_1935", 204.6),
            ("Oil_Car_v2.kfm", "_freight_1935", 223.2),
            ("Food_Car_v2.kfm", "_freight_1900", LONG_FREIGHT),
            ("Food_Car_v2.kfm", "_freight_1935", LONG_FREIGHT),
            ("Coal_Car_v2.kfm", "_freight_1935", LONG_FREIGHT),
            ("Ore_Car_v2.kfm", "_freight_1900", LONG_FREIGHT),
            ("Oil_Car_v2.kfm", "_freight_1935", LONG_FREIGHT),
        ] {
            let body = Some(crate::economy::Body { style: style.into(), len, back: -len * 0.5, height: 0 });
            let size = Size::of(&Car { body, ..Car::empty(0) }, Some(3)).unwrap();
            assert!(size.fits(file) && size.painted_as(file), "{file}");
            let made = crate::steel::make(size, file, None).unwrap();
            let mut body = Body::load(&assets, file, &crate::wagons::EVENTS).unwrap();
            let wheels = body.model.parts.iter().filter(|p| !is_body(p)).count();
            crate::steel::dress(&mut body, size, [0.0; 2], file, &made.shape);
            assert_eq!(body.model.parts.iter().filter(|p| !is_body(p)).count(), wheels);
            for p in body.model.parts.iter().filter(|p| is_body(p)) {
                for name in [&p.texture, &p.normal_map, &p.spec_map, &p.env_mask].into_iter().flatten() {
                    assert!(made.pictures.iter().any(|m| m.0 == *name), "{name}");
                }
            }
            // along the car and up, of part `k` in the first moment of an animation
            let spans = |k: usize, act: usize| {
                let p = &body.model.parts[k];
                let rows = &body.pose(&[(act, 0.0)]).0[k].bones;
                let at = |v: usize, row: usize| {
                    let weights = match &p.binding {
                        Binding::Rigid(_) => vec![(0, 1.0)],
                        Binding::Skin(_, w, _) => w[v].clone(),
                    };
                    let r = p.rest[v];
                    let one = |(b, w): (u16, f32)| {
                        let m = rows[b as usize * 3 + row];
                        w * (m[0] * r[0] + m[1] * r[1] + m[2] * r[2] + m[3])
                    };
                    weights.into_iter().map(one).sum::<f32>()
                };
                [1, 2].map(|row| {
                    let all = (0..p.rest.len()).map(|v| at(v, row));
                    (all.clone().fold(f32::MAX, f32::min), all.fold(f32::MIN, f32::max))
                })
            };
            let [(back, front), (low, high)] = spans(0, 1);
            assert!((front - back - len).abs() < 1.0 && low > 8.0 && high < 122.0, "{file} {back} {front} {low} {high}");
            match load(file).unwrap() {
                Load::Boxed | Load::Fish => {
                    // open they are beside where they were
                    let ([shut, _], [open, _]) = (spans(1, 1), spans(1, 2));
                    assert!(open.1 < shut.0 + 1.5 && open.0 > back, "{shut:?} {open:?}");
                }
                Load::Coal | Load::Ore => {
                    let ([_, full], [_, empty]) = (spans(1, 1), spans(1, 2));
                    assert!(full.1 > 85.0 && empty.1 < 60.0, "{full:?} {empty:?}");
                }
                Load::Oil => assert_eq!(body.model.parts.len(), 1 + wheels),
            }
        }
    }
}
