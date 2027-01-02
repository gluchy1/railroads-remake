//! Models that stand on the map and move in place (industries, stations): a KFM's model with
//! its animations.
use crate::anim::Sequence;
use crate::assets::Assets;
use crate::cues::{Coming, Played};
use crate::frustum::Frustum;
use crate::fx::{Effects, Stage};
use crate::meshes::{Drawn, GpuModel, Pose};
use crate::model::Model;
use crate::render_model::ModelCache;
use crate::world::World;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::rc::Rc;

/// An animation of a `Body` and the seconds into it.
pub type Act = (usize, f32);

/// Light added to the station, industry or train that is chosen.
pub const CHOSEN: Vec3 = vec3(0.3, 0.2, 0.2);

/// A model with its animations, in the order of the events asked for.
pub struct Body {
    pub nif: String,
    pub model: Model,
    pub acts: Vec<Option<Sequence>>,
    /// Which of them may pass into which, and the seconds that takes.
    pub passes: HashMap<[usize; 2], f32>,
    /// What one of our cars runs on.
    pub trucks: Vec<crate::trucks::Truck>,
}

impl Body {
    pub fn load(assets: &Assets, kfm: &str, events: &[i32]) -> Option<Self> {
        let say = |e: anyhow::Error| eprintln!("{kfm}: {e:#}");
        if crate::assets::plain(kfm) {
            let model = Model::load(assets, kfm).map_err(say).ok()?;
            return Some(Self {
                nif: kfm.to_string(),
                model,
                acts: events.iter().map(|_| None).collect(),
                passes: HashMap::new(),
                trucks: Vec::new(),
            });
        }
        let k = assets.read(kfm).and_then(|b| smr_animation::decode_kfm(&b)).map_err(say).ok()?;
        let file = |path: &str| path.rsplit(['/', '\\']).next().unwrap_or_default().to_string();
        let nif = file(&k.nif_file_name);
        let model = Model::load(assets, &nif).map_err(say).ok()?;
        // (an event's number is in the low half; the high one is its place in the artist's file)
        let known: Vec<_> = events.iter().map(|code| k.animations.iter().find(|a| a.event_code & 0xffff == *code)).collect();
        let act = |a: &Option<&smr_animation::Animation>| a.and_then(|a| Sequence::load(assets, &file(&a.kf_file_name)).map_err(say).ok());
        let mut passes = HashMap::new();
        for (i, a) in known.iter().enumerate().filter_map(|(i, a)| Some((i, (*a)?))) {
            let next = |b: &Option<&smr_animation::Animation>| b.is_some_and(|b| a.transitions.iter().any(|t| t.animation == b.event_code));
            passes.extend((0..known.len()).filter(|&j| next(&known[j])).map(|j| ([i, j], k.unknown_float_2.value())));
        }
        Some(Self { nif, model, acts: known.iter().map(act).collect(), passes, trucks: Vec::new() })
    }

    /// How it stands with these animations laid over each other.
    pub fn pose(&self, acts: &[Act]) -> Pose {
        self.pose_on(acts, None)
    }

    /// The same where it stands on the map: some parts may follow the ground.
    fn pose_on(&self, acts: &[Act], on: Option<(Mat4, &World)>) -> Pose {
        let playing: Vec<_> = acts.iter().filter_map(|&(act, t)| Some((self.acts[act].as_ref()?, t))).collect();
        self.model.posed(&playing, on)
    }

    /// The way the wheels of a tender or wagon roll in one round of animation `act`, by how high their
    /// axles are; None without wheels of their own. `RunLength` is about half of that.
    pub fn rolls(&self, act: usize) -> Option<f32> {
        let (m, s) = (&self.model, self.acts[act].as_ref()?);
        let mut locals = m.rest_locals();
        s.sample(m, s.start, &mut locals);
        let worlds = m.worlds(&locals);
        let wheel = |name: &str| name.to_ascii_lowercase().starts_with("b_") && name.to_ascii_lowercase().contains("wheel");
        let high: Vec<f32> = m.nodes.iter().zip(&worlds).filter(|(n, _)| wheel(&n.name)).map(|(_, at)| at.trans[2]).collect();
        let mean = high.iter().sum::<f32>() / high.len().max(1) as f32;
        (mean > 0.0).then_some(mean * std::f32::consts::TAU)
    }

    /// Seconds an animation takes, 0 of one it does not have.
    pub fn lasts(&self, act: usize) -> f32 {
        self.acts[act].as_ref().map_or(0.0, |s| s.stop - s.start)
    }
}

/// A body on the map.
pub struct Actor {
    pub body: Rc<Body>,
    pub root: Mat4,
    gpu: Rc<GpuModel>,
    /// None until it took one.
    pose: Option<Pose>,
    coming: Coming,
}

impl Actor {
    pub fn new(cache: &mut ModelCache, assets: &Assets, body: Rc<Body>, root: Mat4) -> Self {
        Self { gpu: cache.posed(assets, &body.nif, &body.model, None), body, root, pose: None, coming: Coming::default() }
    }

    /// Take the pose of these animations laid over each other; one off the screen waits with it.
    pub fn pose(&mut self, acts: &[Act], view: &Frustum) {
        if self.pose.is_none() || self.seen(view) {
            self.pose = Some(self.body.pose(acts));
        }
    }

    /// Go on by `dt` seconds with the animations `played`, seen in `view`: its pose, and the effects
    /// and sounds they start. `map`: the ground some of its parts may follow.
    pub fn play(&mut self, fx: &mut Effects, played: &[Played], map: Option<&World>, view: &Frustum, dt: f32) {
        let seen = self.seen(view);
        let on = Stage { model: &self.body.model, acts: &self.body.acts, root: seen.then_some(self.root), quiet: false };
        let acts = fx.act(&mut self.coming, &on, played, dt, view);
        if seen || self.pose.is_none() {
            self.pose = Some(self.body.pose_on(&acts, map.map(|m| (self.root, m))));
        }
    }

    /// Take the pose `share` of the way from the animation it leaves, as it was last seen, to the
    /// beginning of another.
    pub fn pass(&mut self, [from, to]: [usize; 2], share: f32, view: &Frustum) {
        if self.pose.is_some() && !self.seen(view) {
            return;
        }
        let left = self.coming.acts(&[Played { file: from, from: 0.0, to: 0.0, pace: 1.0 }], &self.body.acts)[0];
        if let (Some(a), Some(b)) = (&self.body.acts[from], &self.body.acts[to]) {
            self.pose = Some(self.body.model.passing((a, left.1), (b, 0.0), share));
        }
    }

    pub fn seen(&self, view: &Frustum) -> bool {
        self.gpu.seen_at(view, self.root)
    }

    pub fn drawn(&self) -> Option<Drawn<'_>> {
        let pose = Some(self.pose.as_ref()?);
        Some(Drawn { pose, at: self.root, ..(&*self.gpu).into() })
    }

    /// The same, lit up where it is the thing chosen.
    pub fn shown(&self, chosen: bool) -> Option<Drawn<'_>> {
        self.drawn().map(|d| Drawn { hilight: if chosen { CHOSEN } else { Vec3::ZERO }, ..d })
    }
}
