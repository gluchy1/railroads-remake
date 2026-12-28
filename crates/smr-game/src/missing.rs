//! What a map's lists name and the game cannot find or read (`smr-check --files`): players' maps
//! were put together by hand.

use crate::assets::{Assets, plain, stem};
use crate::files::Folder;
use crate::model::Model;
use crate::world::{self, World};
use std::collections::HashSet;
use std::path::Path;

struct Search {
    assets: Assets,
    /// Each file is looked at once.
    seen: HashSet<String>,
    faults: Vec<String>,
}

impl Search {
    fn fault(&mut self, whose: &str, what: String) {
        self.faults.push(format!("{whose}: {what}"));
    }

    /// Is it a name, and not seen before?
    fn first(&mut self, name: &str) -> bool {
        !name.is_empty() && self.seen.insert(name.to_lowercase())
    }

    fn picture(&mut self, whose: &str, name: &str) {
        if !self.first(name) {
        } else if !self.assets.contains(name) {
            self.fault(whose, format!("no {name}"));
        } else if !self
            .assets
            .read(name)
            .is_ok_and(|b| if name.to_lowercase().ends_with(".dds") { crate::dds::readable(&b) } else { crate::tga::decode(&b).is_some() })
        {
            self.fault(whose, format!("{name} is not a picture"));
        }
    }

    /// The file a vehicle's couplings are in, where its list names one.
    fn couplings(&mut self, whose: &str, name: &str) {
        if self.first(name) && !self.assets.contains(name) {
            self.fault(whose, format!("no {name}"));
        }
    }

    /// A model, its animations and the pictures on it.
    fn model(&mut self, whose: &str, name: &str) {
        if !self.first(name) {
            return;
        }
        let mut nif = name.to_string();
        if !plain(name) {
            // (wagons' lists leave out the variant)
            let Some(kfm) = [name.to_string(), format!("{}_v1.kfm", stem(name))].into_iter().find(|n| self.assets.contains(n)) else {
                return self.fault(whose, format!("no {name}"));
            };
            match self.assets.read(&kfm).and_then(|b| smr_animation::decode_kfm(&b)) {
                Ok(k) => {
                    let gone: Vec<&str> =
                        k.animations.iter().map(|a| a.kf_file_name.as_str()).filter(|f| !self.assets.contains(f)).collect();
                    if let Some(first) = gone.first() {
                        let what = format!("{kfm} without {} of {} animations ({first})", gone.len(), k.animations.len());
                        self.fault(whose, what);
                    }
                    nif = k.nif_file_name;
                }
                Err(e) => return self.fault(whose, format!("{kfm}: {e:#}")),
            }
        }
        match Model::load(&self.assets, &nif) {
            Err(e) => self.fault(whose, format!("{name}: {e:#}")),
            Ok(m) => {
                let whose = format!("{whose}, {name}");
                for t in m.parts.iter().flat_map(|p| [&p.texture, &p.normal_map, &p.spec_map, &p.env_mask]).flatten() {
                    self.picture(&whose, t);
                }
            }
        }
    }
}

impl Search {
    /// Cities of an unknown kind, without buildings, or with goods the map has not.
    fn cities(&mut self, install: &Path, world: &World) -> anyhow::Result<()> {
        let list = world.files.cities.as_deref().map(world::read_xml).transpose()?;
        for c in list.iter().flat_map(|l| l.tree.named("City")) {
            if let Some(k) = c.value("Type").filter(|k| !world.city_types.iter().any(|t| t.name.eq_ignore_ascii_case(k))) {
                self.fault(&format!("city {}", c.value("szName").unwrap_or_default()), format!("no kind {k}"));
            }
        }
        let mut land = world.clone();
        let net = crate::network::Network::default();
        let mut towns = crate::towns::Towns::new(install, world, &net)?;
        towns.tick(&mut land, &net);
        for (k, p) in crate::producers::producers(world).iter().enumerate().take(world.cities.len()) {
            let whose = format!("city {}", world.cities[k].name);
            let kind = world.city_type(p.level);
            if kind.is_none() {
                self.fault(&whose, format!("no kind of size {}", p.level));
            }
            if towns.houses(k) == 0 {
                self.fault(&whose, "no buildings".into());
            }
            // (a village of the game sends and takes nothing)
            if p.recipes.is_empty() && kind.is_some_and(|t| !t.recipes.is_empty()) {
                self.fault(&whose, "none of its goods are on the map".into());
            }
        }
        Ok(())
    }
}

/// Sound scripts and the files they mean, without their endings.
fn sounds(install: &Path) -> Vec<(String, String)> {
    let list = |f: &str, thing: &str, name: &str, of: &str| -> Vec<(String, String)> {
        let all = std::iter::once(crate::files::file(install, &format!("Assets/XML/Audio/{f}"))).chain(crate::files::lists(install, f));
        let text: String = all.filter_map(|p| std::fs::read_to_string(p).ok()).collect();
        let field = |of: &str, tag: &str| Some(of.split_once(&format!("<{tag}>"))?.1.split_once('<')?.0.trim().to_string());
        text.split(&format!("<{thing}>")).skip(1).filter_map(|e| Some((field(e, name)?, field(e, of)?))).collect()
    };
    let files = list("AudioDefines.xml", "SoundData", "SoundID", "Filename");
    let scripts = list("Audio3DScripts.xml", "Script3DSound", "ScriptID", "SoundID");
    scripts.into_iter().map(|(name, id)| (name, files.iter().rev().find(|f| f.0 == id).map_or(id, |f| f.1.clone()))).collect()
}

/// `install` may be a player's map; what is wrong with the files its lists name.
pub fn check(install: &Path, world: &World) -> anyhow::Result<Vec<String>> {
    let mut s = Search { assets: Assets::open(install)?, seen: HashSet::new(), faults: Vec::new() };
    let tenders = world::tender_models(install);
    for e in &world.engines {
        let whose = format!("engine {}", e.name);
        if e.kfm.is_empty() {
            s.fault(&whose, "no model".into());
        }
        s.model(&whose, &e.kfm);
        s.couplings(&whose, &e.dummies);
        match e.tender.as_ref().map(|t| (t, tenders.iter().find(|x| x.name == *t))) {
            Some((_, Some(t))) => {
                s.model(&whose, &t.kfm);
                s.couplings(&whose, &t.dummies);
            }
            Some((t, None)) => s.fault(&whose, format!("no tender {t}")),
            None => {}
        }
        [&e.icon, &e.image].into_iter().flatten().for_each(|p| s.picture(&whose, p));
    }
    for m in world::engineer_models(install) {
        s.model("engineer", &m);
    }
    let mut pulls: Vec<&str> = world.engines.iter().map(|e| e.car.as_str()).collect();
    pulls.sort();
    pulls.dedup();
    for c in &world.car_types {
        for v in &pulls {
            let (kfm, dummies) = world::car_variant(&s.assets, &c.kfm, &c.dummies, v);
            s.model(&format!("wagon {}", c.name), &kfm);
            s.couplings(&format!("wagon {}", c.name), &dummies);
        }
    }
    let icons = Folder::new(install, "Resource/Railroad/GoodIcons");
    for (k, g) in world.goods.iter().enumerate() {
        let whose = format!("good {}", g.name);
        if !world.car_types.iter().any(|c| c.good == k) && world.industry_types.iter().any(|t| t.outputs.contains(&g.name)) {
            s.fault(&whose, "no wagon".into());
        }
        let p = &g.pictures;
        if !p.text.is_empty() && s.assets.good_icon(&icons, &p.text).is_none() {
            s.fault(&whose, format!("no {} among the icons", p.text));
        }
        [&p.large, &p.small, &p.tiny, &p.cars[0].0, &p.cars[1].0].into_iter().for_each(|p| s.picture(&whose, p));
    }
    for t in &world.industry_types {
        let whose = format!("industry {}", t.name);
        s.model(&whose, &t.kfm);
        [&t.grow, &t.secondary].into_iter().flatten().for_each(|m| s.model(&whose, m));
        [&t.stamp, &t.picture, &t.auction, &t.icon].into_iter().flatten().for_each(|p| s.picture(&whose, p));
    }
    for d in world.depots.all() {
        let whose = format!("station {}", d.name);
        [&d.kfm, &d.create].into_iter().filter(|m| !m.is_empty()).for_each(|m| s.model(&whose, m));
    }
    if let Some(file) = &world.files.cities {
        let known = crate::cities::CityModels::load(install, file)?;
        known.models.iter().for_each(|m| s.model("building", &m.nif));
        for c in &world.cities {
            if let Some(l) = c.landmark.as_ref().filter(|l| !known.models.iter().any(|m| m.nif.eq_ignore_ascii_case(l))) {
                s.fault(&format!("city {}", c.name), format!("no landmark {l}"));
            }
        }
    }
    s.cities(install, world)?;
    for t in world.structures.bridges.iter().chain(&world.structures.tunnels) {
        for p in &t.pieces {
            [Some(&p.model), p.model2.as_ref()].into_iter().flatten().for_each(|m| s.model(&format!("bridge or tunnel {}", t.name), m));
        }
    }
    let growing = crate::clutter::ClutterSets::load(install)?;
    growing.trees.iter().chain(&growing.rocks).chain(&growing.shrubs).for_each(|m| s.model("tree, rock or shrub", &m.nif));
    growing.textures.iter().flatten().flatten().for_each(|t| s.picture("tree, rock or shrub", t));
    for k in &world.decor.kinds {
        let nif = s.assets.read(&k.model).ok().filter(|_| plain(&k.model)).and_then(|b| smr_nif::Nif::parse(&b).ok());
        if !nif.is_some_and(|n| crate::decor::of_air(&n)) {
            s.model(&format!("decoration {}", k.name), &k.model);
        }
    }
    for e in &world.events {
        e.image.iter().for_each(|p| s.picture(&format!("event {}", e.title), p));
    }
    for (name, faces, paddle) in &world.portraits {
        [faces, paddle].into_iter().for_each(|p| s.picture(&format!("rival {name}"), p));
    }
    let common = sounds(&crate::files::base(install));
    let heard: Vec<_> = common.iter().cloned().chain(sounds(install)).collect();
    let songs = world.cities.iter().flat_map(|c| &c.songs).map(|x| &x.0).chain(world.ages.iter().flat_map(|a| &a.songs));
    for song in songs.filter(|x| !x.is_empty()) {
        let file = heard.iter().rev().find(|h| h.0 == *song).map_or("", |h| &h.1);
        if s.first(song) && !s.assets.contains(&format!("{file}.mp3")) {
            s.fault("song", format!("no {song} ({file})"));
        }
    }
    for (script, file) in heard.iter().filter(|h| !common.contains(h)) {
        if ![".wav", "-000.wav", ".mp3"].iter().any(|e| s.assets.contains(&format!("{file}{e}"))) {
            s.fault("sound", format!("no {script} ({file})"));
        }
    }
    Ok(s.faults)
}
