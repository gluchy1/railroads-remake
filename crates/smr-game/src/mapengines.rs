//! "Engines from player maps" among the mods (ours): the engines that only a player's map has, on sale
//! in every game. What such an engine needs is copied out of its map to where the system keeps what can
//! be made again, a folder for each map laid out like a mod: its model with the movements and pictures,
//! its tender, its sounds and the wagons made for it alone.
//!
//! An engine stays on its map when the game or a mod has one of that name, when a file of it is missing,
//! or when one has the name of another file of the game: laid over the game it would change that too.
//! Goods, industries, buildings and the land stay as well. They belong to the lists of a map, which a
//! saved game counts on.

use crate::assets::{Assets, plain, stem};
use crate::files::{self, Map, Mod};
use crate::lists::without_mods;
use crate::maps::{Bringer, bringers};
use crate::model::{Couplings, Model};
use crate::world::{self, Names, ScenarioFiles, engine_id, read_xml};
use anyhow::{Context, Result, ensure};
use smr_data::XmlElement;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

/// Goes up when more or less is taken from a map.
const VERSION: u32 = 1;

const TRAINS: &str = "RRT_Trains.xml";
const CARS: &str = "RRT_TrainCars.xml";

/// Where the engines of all maps are kept, in a folder for each.
pub(crate) fn store() -> PathBuf {
    crate::maps::cache("MapEngines")
}

fn inside(dir: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    all.sort();
    all
}

fn is_part(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "part")
}

/// The folders there are by now.
pub(crate) fn unpacked() -> Vec<PathBuf> {
    inside(&store()).into_iter().filter(|p| p.is_dir() && !is_part(p)).collect()
}

/// The folder for the engines of a map: of its own for another version of it, and when other mods are
/// there, which may have the same engines.
fn folder(store: &Path, map: &Path, mods: &[Mod]) -> Option<PathBuf> {
    let mut all = vec![map.to_path_buf()];
    crate::installers::all_files(map, &mut all);
    let size: u64 = all.iter().filter_map(|p| std::fs::metadata(p).ok()).filter(|m| m.is_file()).map(|m| m.len()).sum();
    let mut others = DefaultHasher::new();
    mods.iter().filter(|m| m.id != files::OF_MAPS).for_each(|m| m.id.hash(&mut others));
    let name = if map.is_dir() { map.file_name() } else { map.file_stem() };
    Some(store.join(format!("{} {VERSION}-{size:x}-{:x}", name?.to_str()?, others.finish())))
}

/// Those that failed since the program was started.
static FAILED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// The maps whose engines are still to be taken. What was kept of maps that are gone goes.
pub fn waiting(install: &Path) -> Vec<Job> {
    let (store, mods) = (store(), files::mods(install));
    let maps = bringers(&files::folders_with_maps(&mods));
    let all: Vec<Job> = maps.into_iter().filter_map(|map| Some(Job { to: folder(&store, &map.place, &mods)?, map })).collect();
    for old in inside(&store).into_iter().filter(|p| !all.iter().any(|j| j.to == *p)) {
        let _ = std::fs::remove_dir_all(old);
    }
    let failed = FAILED.lock().unwrap();
    all.into_iter().filter(|j| !j.to.is_dir() && !failed.contains(&j.to)).collect()
}

/// A map to take the engines of.
pub struct Job {
    map: Bringer,
    to: PathBuf,
}

impl Job {
    pub fn name(&self) -> String {
        self.map.place.file_name().unwrap_or_default().to_string_lossy().into_owned()
    }

    /// `done` goes from 0 to 1000.
    pub fn run(&self, install: &Path, done: &AtomicU32) -> Result<()> {
        done.store(0, Ordering::Relaxed);
        let [land, part] = ["land.part", "part"].map(|end| PathBuf::from(format!("{}.{end}", self.to.display())));
        let clear = || [&land, &part].into_iter().filter(|p| p.exists()).try_for_each(std::fs::remove_dir_all);
        let made = clear().context("the cache cannot be written").and_then(|_| {
            std::fs::create_dir_all(&part).with_context(|| part.display().to_string())?;
            for at in self.map.open(install, &land, done)? {
                take(install, &at, &self.to, &part)?;
            }
            Ok(std::fs::rename(&part, &self.to)?)
        });
        let _ = clear();
        if made.is_err() {
            FAILED.lock().unwrap().push(self.to.clone());
        }
        made
    }
}

fn base(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).trim().to_lowercase()
}

fn with(e: &XmlElement, field: &str, says: &str) -> XmlElement {
    let mut e = e.clone();
    if let Some(c) = e.children.iter_mut().find(|c| c.name == field) {
        c.children.clear();
        c.text = says.into();
    }
    e
}

fn element(name: &str, says: &str) -> XmlElement {
    let (name, text) = (name.into(), says.into());
    XmlElement { name, attributes: BTreeMap::new(), text, children: Vec::new(), tail: String::new() }
}

/// The things of a list by what they are called.
fn called<'a>(list: &'a XmlElement, thing: &str, name: &str) -> Vec<(&'a str, &'a XmlElement)> {
    let mut all = Vec::new();
    list.descendants(thing, &mut all);
    all.into_iter().filter_map(|e| Some((e.value(name)?, e))).collect()
}

/// The sounds a map brings: its scripts that the game has not, by name, each with its list and the
/// recording it plays.
struct Sounds {
    scripts: HashMap<String, (&'static str, XmlElement, XmlElement)>,
}

impl Sounds {
    fn new(install: &Path, map: &Map) -> Self {
        let own = |name: &str| map.file(name).and_then(|p| read_xml(p).ok()).map(|x| x.tree);
        let records = own("AudioDefines.xml");
        let records: HashMap<&str, &XmlElement> = records.iter().flat_map(|l| called(l, "SoundData", "SoundID")).collect();
        let mut scripts = HashMap::new();
        for (list, thing) in [("Audio2DScripts.xml", "Script2DSound"), ("Audio3DScripts.xml", "Script3DSound")] {
            let known = read_xml(&files::file(install, &format!("Assets/XML/Audio/{list}"))).map(|x| x.tree);
            let known: HashSet<&str> = known.iter().flat_map(|l| called(l, thing, "ScriptID")).map(|s| s.0).collect();
            let theirs = own(list);
            for (name, script) in theirs.iter().flat_map(|l| called(l, thing, "ScriptID")).filter(|s| !known.contains(s.0)) {
                if let Some(record) = script.value("SoundID").and_then(|id| records.get(id)) {
                    scripts.insert(name.to_string(), (list, script.clone(), (*record).clone()));
                }
            }
        }
        Self { scripts }
    }
}

/// All that the engines of a map are made of.
struct Taken<'a> {
    /// The map with the game below it, and the game alone with the mods in use.
    map: &'a Assets,
    game: &'a Assets,
    /// Files taken from other maps.
    others: HashMap<String, PathBuf>,
    files: BTreeSet<String>,
}

impl Taken<'_> {
    /// An engine as the list of its map has it, and its tender, with the files of both and the sounds
    /// they make.
    fn engine(
        &self,
        t: &XmlElement,
        tenders: &HashMap<&str, &XmlElement>,
        whose: &str,
        files: &mut BTreeSet<String>,
        scripts: &mut BTreeSet<String>,
    ) -> Result<(XmlElement, Option<XmlElement>)> {
        smr_data::TrainDefinition::from_xml(t, TRAINS)?;
        let mut vehicle = |e: &XmlElement| {
            self.vehicle(e.value("szModel").unwrap_or_default(), e.value("szDummyModel").unwrap_or_default(), files, scripts)
        };
        vehicle(t)?;
        let pulls = t.value("szTenderCar").unwrap_or_default();
        let tender = tenders.get(pulls);
        ensure!(pulls.is_empty() || tender.is_some(), "no tender {pulls}");
        tender.map(|t| vehicle(t)).transpose()?;
        let pictures = [t.value("szNewTrainImage"), t.child("BitmapIcon").and_then(|b| b.value("szFile"))];
        files.extend(pictures.into_iter().flatten().map(base).filter(|p| self.map.contains(p)));
        // (the game or another map may call another tender so)
        let own = format!("{pulls} of {whose}");
        Ok(match tender {
            Some(car) => (with(t, "szTenderCar", &own), Some(with(car, "szName", &own))),
            None => (t.clone(), None),
        })
    }

    /// Notes the files of these names. Fails at one that is another file in the game or on another map.
    fn note(&mut self, names: &BTreeSet<String>) -> Result<()> {
        let mut new = Vec::new();
        for name in names {
            let bytes = self.map.read(name)?;
            if self.game.contains(name) {
                ensure!(self.game.read(name)? == bytes, "the game has another {name}");
                if self.game.is_stock(name) {
                    continue;
                }
            }
            if let Some(other) = self.others.get(name) {
                ensure!(std::fs::read(other)? == bytes, "another map has another {name}");
            }
            new.push(name.clone());
        }
        self.files.extend(new);
        Ok(())
    }

    /// The files of an engine, a tender or a wagon, and the sounds its movements make.
    fn vehicle(&self, kfm: &str, dummies: &str, out: &mut BTreeSet<String>, scripts: &mut BTreeSet<String>) -> Result<()> {
        let there = |name: &str| self.map.contains(name);
        ensure!(!kfm.is_empty() && there(kfm), "no model {kfm}");
        out.insert(base(kfm));
        let mut nif = kfm.to_string();
        if !plain(kfm) {
            let moves = smr_animation::decode_kfm(&self.map.read(kfm)?)?;
            for kf in moves.animations.iter().map(|a| &a.kf_file_name).filter(|f| there(f)) {
                out.insert(base(kf));
                let cues = crate::anim::Sequence::load(self.map, kf).map(|s| s.cues).unwrap_or_default();
                scripts.extend(cues.into_iter().flat_map(|c| c.starts).filter_map(|s| match s {
                    crate::cues::Start::Sound(s) => Some(s.to_string()),
                    _ => None,
                }));
            }
            nif = moves.nif_file_name;
        }
        out.insert(base(&nif));
        ensure!(Couplings::load(self.map, dummies, kfm).is_some(), "no hookups for {kfm}");
        if !dummies.is_empty() {
            out.insert(base(&format!("{}.nif", stem(dummies))));
        }
        let model = Model::load(self.map, &nif)?;
        let pictures = model.parts.iter().flat_map(|p| [&p.texture, &p.normal_map, &p.spec_map, &p.env_mask]).flatten();
        out.extend(pictures.filter(|t| there(t)).map(|t| base(t)));
        // and those of its other paints (`ModelCache::skins`)
        for own in model.parts.iter().filter_map(|p| p.texture.as_ref()?.to_lowercase().strip_suffix("_diff.dds").map(String::from)) {
            let paint = |n: u32| ["diff", "nrml", "spec", "emsk"].map(|k| format!("{own}_{k}_v{n}.dds")).into_iter().filter(|t| there(t));
            out.extend((1..).map(|n| paint(n).collect::<Vec<_>>()).take_while(|p| !p.is_empty()).flatten().map(|t| base(&t)));
        }
        Ok(())
    }
}

/// Takes the engines that only the map `at` has into `part`, which will be the folder `to`.
fn take(install: &Path, at: &Path, to: &Path, part: &Path) -> Result<()> {
    let map = files::map(at).context("not a map")?;
    let theirs = without_mods(at, TRAINS)?;
    // what every other game has already, and what was taken before
    let game = files::base(install);
    let others: Vec<PathBuf> = unpacked().into_iter().filter(|p| p != to).chain([part.to_path_buf()]).collect();
    let more = others.iter().map(|o| o.join("Lists").join(TRAINS)).filter(|p| p.is_file());
    let more = files::mods(&game).iter().filter(|m| m.id != files::OF_MAPS).flat_map(|m| m.lists(TRAINS)).chain(more).collect::<Vec<_>>();
    let id = |t: &XmlElement| t.value("szName").filter(|n| !n.is_empty()).map(|n| engine_id(n).to_lowercase());
    let mut known: HashSet<String> = without_mods(&game, TRAINS)?.named("Train").filter_map(id).collect();
    for list in more.iter().filter_map(|p| read_xml(p).ok()) {
        known.extend(list.tree.named("Train").filter_map(id));
    }
    let new: Vec<&XmlElement> = theirs.named("Train").filter(|t| id(t).is_some_and(|n| known.insert(n))).collect();
    if new.is_empty() {
        return Ok(());
    }
    let cars = without_mods(at, CARS)?;
    let tenders: HashMap<&str, &XmlElement> = called(&cars, "TenderCar", "szName").into_iter().collect();
    let common = without_mods(&game, CARS)?;
    let names = Names::load(at, ScenarioFiles::find(at, "").ok().as_ref());
    let sounds = Sounds::new(&game, &map);
    let (map_files, game_files) = (Assets::open(at)?, Assets::open(&game)?);
    let mut kept = Vec::new();
    others.iter().for_each(|o| crate::installers::all_files(&o.join("CustomAssets"), &mut kept));
    let others = kept.into_iter().filter_map(|p| Some((base(p.to_str()?), p))).collect();
    let mut all = Taken { map: &map_files, game: &game_files, others, files: BTreeSet::new() };
    // what the folder adds to each list
    let mut lists: BTreeMap<&str, Vec<XmlElement>> = BTreeMap::new();
    let mut styles: BTreeSet<String> = BTreeSet::new();
    let whose = to.file_name().unwrap_or_default().to_string_lossy().into_owned();
    for t in new {
        let text = |k: &str| t.value(k).unwrap_or_default();
        let (mut files, mut scripts) = (BTreeSet::new(), BTreeSet::new());
        let engine = all.engine(t, &tenders, &whose, &mut files, &mut scripts);
        match engine.and_then(|e| all.note(&files).map(|_| e)) {
            Ok((engine, tender)) => {
                lists.entry(TRAINS).or_default().push(engine);
                if let Some(t) = tender.filter(|t| !lists.get(CARS).is_some_and(|known| known.contains(t))) {
                    lists.entry(CARS).or_default().push(t);
                }
            }
            Err(e) => {
                eprintln!("{whose}: {} stays on its map: {e:#}", engine_id(text("szName")));
                continue;
            }
        }
        let name = vec![element("Tag", text("szName")), element("Text", &names.of(text("szName")))];
        lists.entry("Names_ENU.xml").or_default().push(XmlElement { children: name, ..element("TextKey", "") });
        styles.extend(t.value("szCar").filter(|s| !s.is_empty()).map(String::from));
        let fields = t.children.iter().chain(t.child("SpeedSounds").into_iter().flat_map(|s| &s.children));
        scripts.extend(fields.map(|f| f.text.trim().to_string()));
        for (list, script, record) in scripts.iter().filter_map(|s| sounds.scripts.get(s)) {
            let file = record.value("Filename").unwrap_or_default();
            let recordings = map_files.recordings(file).into_iter().collect();
            if all.note(&recordings).is_ok() {
                for (list, thing) in [(*list, script), ("AudioDefines.xml", record)] {
                    let known = lists.entry(list).or_default();
                    if !known.contains(thing) {
                        known.push(thing.clone());
                    }
                }
            }
        }
    }
    // the game's wagons as they are made for these engines alone; the others pull the game's own
    for (_, car) in called(&common, "TrainCar", "szName") {
        for style in &styles {
            let text = |k: &str| car.value(k).unwrap_or_default();
            let (kfm, dummies) = world::car_variant(&map_files, text("szModel"), text("szDummyModel"), style);
            let own = stem(&kfm).to_lowercase().ends_with(&style.to_lowercase()) && !game_files.contains(&kfm);
            let mut files = BTreeSet::new();
            if own && let Err(e) = all.vehicle(&kfm, &dummies, &mut files, &mut BTreeSet::new()).and_then(|_| all.note(&files)) {
                eprintln!("{whose}: {kfm} stays on its map: {e:#}");
            }
        }
    }
    let assets = part.join("CustomAssets");
    std::fs::create_dir_all(&assets)?;
    for name in &all.files {
        std::fs::write(assets.join(name), map_files.read(name)?)?;
    }
    for (list, things) in lists {
        let to = part.join("Lists").join(list);
        // (an archive may hold several maps)
        let before = read_xml(&to).map(|x| x.tree.children).unwrap_or_default();
        crate::installers::write_list(&to, "List", &[before, things].concat())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::install_dir;

    /// A map of the game's own files: an engine that only it has is taken with what the game lacks, the
    /// others stay on it.
    #[test]
    #[ignore = "needs the original game"]
    fn only_new_engines_that_change_nothing_else_are_taken() {
        let install = install_dir();
        if !install.exists() {
            return;
        }
        let top = std::env::temp_dir().join(format!("smr-map-engines-{}", std::process::id()));
        let map = top.join("Lake");
        std::fs::create_dir_all(&map).unwrap();
        let game = Assets::open(&install).unwrap();
        let trains = without_mods(&install, TRAINS).unwrap();
        let mikado = trains.named("Train").find(|t| t.value("szName") == Some("TAG_NAME_MIKADO")).unwrap();
        let model = mikado.value("szModel").unwrap();
        let named = |name: &str, model: &str| with(&with(mikado, "szName", name), "szModel", model);
        // its name, a model the map lacks, a picture that is another one in the game
        let paint = Model::load(&game, &game.kfm_nif(model).unwrap()).unwrap().parts.iter().find_map(|p| p.texture.clone()).unwrap();
        let list = [
            named("TAG_NAME_LAKE_ENGINE", "Lake_Engine.kfm"),
            named("TAG_NAME_MIKADO", "Lake_Engine.kfm"),
            named("TAG_NAME_NOWHERE", "Nowhere.kfm"),
        ];
        crate::installers::write_list(&map.join("RRT_Trains_Lake.xml"), "RRTTrains", &list).unwrap();
        std::fs::write(map.join("Lake_Engine.kfm"), game.read(model).unwrap()).unwrap();
        let scenario = [element("TrainsXMLFile", "RRT_Trains_Lake.xml")];
        crate::installers::write_list(&map.join("RRT_Scenario_User_Lake.xml"), "RRTScenario", &scenario).unwrap();
        let taken = |to: &str| {
            let to = top.join(to);
            let job = Job { map: bringers(std::slice::from_ref(&top)).pop().unwrap(), to: to.clone() };
            job.run(&install, &AtomicU32::new(0)).unwrap();
            let names = |list: &str, thing: &str| {
                let list = read_xml(&to.join("Lists").join(list)).map(|x| x.tree);
                list.iter().flat_map(|l| called(l, thing, "szName")).map(|t| t.0.to_string()).collect::<Vec<_>>()
            };
            let files: Vec<String> = inside(&to.join("CustomAssets")).iter().map(|p| base(p.to_str().unwrap())).collect();
            (names(TRAINS, "Train"), names(CARS, "TenderCar"), files)
        };
        let first = taken("a");
        std::fs::write(map.join(base(&paint)), "another").unwrap();
        let second = taken("b");
        std::fs::remove_dir_all(&top).unwrap();
        let tender = mikado.value("szTenderCar").filter(|t| !t.is_empty()).map(|t| format!("{t} of a"));
        assert_eq!(first, (vec!["TAG_NAME_LAKE_ENGINE".into()], tender.into_iter().collect(), vec!["lake_engine.kfm".into()]));
        assert_eq!(second, (vec![], vec![], vec![]), "its picture would change the Mikado of every game");
    }
}
