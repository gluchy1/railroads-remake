//! Smoke, steam, sparks and dust: the particle effects of RRT_Effects.xml, moved as the original's
//! NiPSys classes move them. The text keys of the animations start them (`cues`): one stays on its
//! node until its animation ends, then the last of it drifts off. Some are models with an animation
//! of their own, or have one among their particles: the flash of a power plant, rings on the water.

use crate::actors::{Act, Actor, Body};
use crate::anim::Sequence;
use crate::assets::Assets;
use crate::cues::{Coming, Played, Start, rolled_over};
use crate::curve::Curve;
use crate::frustum::Frustum;
use crate::meshes::Drawn;
use crate::model::{Model, Xf};
use crate::render_model::ModelCache;
use crate::sliding::{Rows, Slides};
use macroquad::prelude::*;
use smr_nif::{Block, Get, Nif, Value};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

/// How long an effect goes on (fDuration).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lasts {
    /// Until its animation ends.
    Loop,
    /// The length of its own animation.
    Once,
    Secs(f32),
}

#[derive(Clone, Debug)]
struct Def {
    nif: String,
    scale: f32,
    rate: f32,
    lasts: Lasts,
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    Box([f32; 3]),
    Cylinder(f32, f32),
    Sphere(f32),
}

/// A pull along `axis` (NiPSysGravityModifier).
#[derive(Clone, Debug)]
struct Pull {
    from: Xf,
    axis: Vec3,
    strength: f32,
    decay: f32,
}

thread_local!(static WIND: std::cell::Cell<Option<Vec2>> = const { std::cell::Cell::new(None) });

/// One wind for all smoke, with Detailed Towns. In the original what pulls it aside is turned with the
/// works or the engine it comes from, so that it blows another way at each: None.
pub fn set_wind(way: Option<Vec2>) {
    WIND.set(way);
}

/// A pull of what stands somewhere, the part of it along the ground turned into the wind.
fn blown(pull: Vec3, wind: Option<Vec2>) -> Vec3 {
    wind.map_or(pull, |way| (way * pull.truncate().length()).extend(pull.z))
}

/// What slows the particles along `axis` (NiPSysDragModifier).
#[derive(Clone, Debug)]
struct Drag {
    axis: Vec3,
    share: f32,
}

/// Turning of the particles (NiPSysRotationModifier).
#[derive(Clone, Copy, Debug)]
struct Spin {
    speed: [f32; 2],
    angle: [f32; 2],
    either_way: bool,
}

/// One particle system of an effect.
#[derive(Clone, Debug)]
pub struct System {
    /// The emitter from the effect's root, and the scale of the particles.
    emitter: Xf,
    scale: f32,
    shape: Shape,
    speed: [f32; 2],
    declination: [f32; 2],
    planar: [f32; 2],
    radius: [f32; 2],
    life: [f32; 2],
    color: [f32; 4],
    /// Births a second over the time of the animation, and when there are any.
    births: Curve<1>,
    open: Vec<(f32, f32)>,
    stop: f32,
    again: bool,
    /// Starting over clears what is there (NiPSysResetOnLoopCtlr).
    clears: bool,
    grow: f32,
    fade: f32,
    colors: Curve<4>,
    pulls: Vec<Pull>,
    drags: Vec<Drag>,
    spin: Option<Spin>,
    most: usize,
    pub texture: String,
    pub glow: Option<String>,
    /// Added to what is behind instead of covering it.
    pub adds: bool,
    /// Lit by the sun as solid things are; otherwise its colours are what one sees.
    pub lit: bool,
    /// The picture may lie turned, and move.
    slides: Slides,
}

/// What an effect is made of.
#[derive(Default)]
struct Kit {
    systems: Vec<Rc<System>>,
    body: Option<Rc<Body>>,
}

#[derive(Clone, Copy, Debug)]
struct Particle {
    at: Vec3,
    v: Vec3,
    age: f32,
    life: f32,
    radius: f32,
    angle: f32,
    spin: f32,
}

/// A particle as it is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub at: Vec3,
    pub radius: f32,
    pub angle: f32,
    pub color: [f32; 4],
}

struct Cloud {
    system: Rc<System>,
    particles: Vec<Particle>,
}

struct Effect {
    kind: Rc<str>,
    /// Whose it is, which animation started it and on which node.
    owner: Weak<()>,
    act: usize,
    node: usize,
    /// Its root in the world.
    at: Xf,
    time: f32,
    rate: f32,
    /// When it stops by itself.
    ends: f32,
    /// Nothing new comes out of it any more, or just now (in a tunnel).
    dying: bool,
    quiet: bool,
    /// Out of view it waits as it is.
    waits: bool,
    clouds: Vec<Cloud>,
    /// Its model, and that on the map once it was to be drawn.
    body: Option<Rc<Body>>,
    actor: Option<Actor>,
}

impl Effect {
    /// Whether it still belongs to `owner`.
    fn of(&self, owner: &Rc<()>) -> bool {
        !self.dying && std::ptr::eq(self.owner.as_ptr(), Rc::as_ptr(owner))
    }
}

/// A model on the map whose animations start effects and sounds.
pub struct Stage<'a> {
    pub model: &'a Model,
    pub acts: &'a [Option<Sequence>],
    /// Where it stands; None while nothing of it is in view.
    pub root: Option<Mat4>,
    /// Nothing comes out of its effects just now (in a tunnel).
    pub quiet: bool,
}

fn pair(b: &Block, name: &str) -> [f32; 2] {
    [b.float(name), b.float(&format!("{name} Variation"))]
}

fn vec3_of(v: &[f32]) -> Vec3 {
    vec3(v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0), v.get(2).copied().unwrap_or(0.0))
}

/// What an interpolator goes through: the keys of its data.
fn keys(nif: &Nif, i: &Block) -> Option<Value> {
    nif.blocks.get(i.link("Data")?)?.get("Data").cloned()
}

/// The parts of the effect whose file is `name`: a NIF, or a KFM that names one.
fn kit(assets: &Assets, name: &str) -> anyhow::Result<Kit> {
    if name.to_lowercase().ends_with(".kfm") {
        let first = smr_animation::decode_kfm(&assets.read(name)?)?.animations.first().map_or(0, |a| a.event_code & 0xffff);
        let body = Body::load(assets, name, &[first]).map(Rc::new);
        let nif = body.as_ref().and_then(|b| Nif::parse(&assets.read(&b.nif).ok()?).ok());
        return Ok(Kit { systems: nif.map(|n| systems(&n)).unwrap_or_default(), body });
    }
    let nif = Nif::parse(&assets.read(name)?)?;
    // (without an animation it is a box the artist left there)
    let body = Sequence::inside(&nif).and_then(|s| {
        Some(Body {
            nif: name.to_string(),
            model: Model::load(assets, name).ok()?,
            acts: vec![Some(s)],
            passes: HashMap::new(),
            trucks: Vec::new(),
        })
    });
    Ok(Kit { systems: systems(&nif), body: body.map(Rc::new) })
}

/// The blocks of a file and what they hang on.
struct Tree<'a> {
    nif: &'a Nif,
    parent: Vec<Option<usize>>,
}

/// How the particles of a system are drawn.
struct Paint {
    texture: String,
    glow: Option<String>,
    adds: bool,
    lit: bool,
    slides: Slides,
}

impl<'a> Tree<'a> {
    fn new(nif: &'a Nif) -> Self {
        let mut parent = vec![None; nif.blocks.len()];
        for (i, b) in nif.blocks.iter().enumerate() {
            for c in b.list("Children") {
                if let Value::Link(l) = c
                    && let Some(p) = usize::try_from(*l).ok().and_then(|l| parent.get_mut(l))
                {
                    *p = Some(i);
                }
            }
        }
        Self { nif, parent }
    }

    /// Where a node is from the root.
    fn world(&self, i: usize) -> Xf {
        let mut x = crate::model::local_xf(&self.nif.blocks[i]);
        let mut p = self.parent[i];
        while let Some(k) = p {
            // the root's own place is given by the node the effect stands on
            if self.parent[k].is_some() {
                x = crate::model::local_xf(&self.nif.blocks[k]).then(&x);
            }
            p = self.parent[k];
        }
        x
    }

    /// A property holds for everything under the node that has it.
    fn property(&self, i: usize, ty: &str) -> Option<&'a Block> {
        let mut p = Some(i);
        while let Some(k) = p {
            let own = self.nif.blocks[k].list("Properties").iter().find_map(|l| {
                let Value::Link(l) = l else { return None };
                self.nif.blocks.get(usize::try_from(*l).ok()?).filter(|b| b.ty == ty)
            });
            if own.is_some() {
                return own;
            }
            p = self.parent[k];
        }
        None
    }

    fn paint(&self, i: usize) -> Option<Paint> {
        let tex = self.property(i, "NiTexturingProperty")?;
        let picture = |slot: &str| {
            let l = tex.get(slot)?.link("Source")?;
            Some(self.nif.blocks.get(l)?.text("File Name").rsplit(['/', '\\']).next()?.to_string())
        };
        let flags = self.property(i, "NiAlphaProperty").map_or(0x10ed, |a| a.int("Flags"));
        Some(Paint {
            texture: picture("Base Texture")?,
            glow: picture("Glow Texture"),
            adds: flags >> 5 & 15 == 0,
            lit: self.property(i, "NiVertexColorProperty").is_none_or(|v| v.int("Lighting Mode") != 0),
            slides: Slides::read(self.nif, tex),
        })
    }

    /// Particles the way of before Gamebryo 2, one controller for all of it (the reefs).
    fn old_system(&self, i: usize) -> Option<System> {
        let b = &self.nif.blocks[i];
        let linked = |b: &Block, field: &str| b.link(field).and_then(|k| self.nif.blocks.get(k));
        let c = std::iter::successors(linked(b, "Controller"), |c| linked(c, "Next Controller"))
            .find(|c| c.ty == "NiParticleSystemController")?;
        let mods: Vec<&Block> = std::iter::successors(linked(c, "Particle Extra"), |m| linked(m, "Next Modifier")).take(16).collect();
        let find = |ty: &str| mods.iter().find(|m| m.ty == ty).copied();
        let own = self.world(i);
        let life = [c.float("Lifetime"), c.float("Lifetime Random")];
        // (without its rate it spreads as many as there may be over a life)
        let rate =
            if c.int("Emit Flags") & 1 != 0 { c.float("Emit Rate") } else { c.int("Num Particles") as f32 / (life[0] + life[1]).max(1e-3) };
        let Paint { texture, glow, adds, lit, slides } = self.paint(i)?;
        Some(System {
            emitter: c.link("Emitter").map_or(own, |e| self.world(e)),
            scale: own.scale,
            shape: Shape::Box(vec3_of(c.floats("Start Random")).to_array()),
            speed: [c.float("Speed"), c.float("Speed Random")],
            declination: [c.float("Vertical Direction"), c.float("Vertical Angle")],
            planar: [c.float("Horizontal Direction"), c.float("Horizontal Angle")],
            radius: [c.float("Size"), 0.0],
            life,
            color: c.floats("Unknown Color?").try_into().unwrap_or([1.0; 4]),
            births: Curve::constant([rate]),
            open: vec![(c.float("Emit Start Time"), c.float("Emit Stop Time"))],
            stop: c.float("Stop Time"),
            again: c.int("Flags") >> 1 & 3 == 0,
            clears: false,
            grow: find("NiParticleGrowFade").map_or(0.0, |m| m.float("Grow")),
            fade: find("NiParticleGrowFade").map_or(0.0, |m| m.float("Fade")),
            colors: Curve::read(find("NiParticleColorModifier").and_then(|m| linked(m, "Color Data")).and_then(|d| d.get("Data"))),
            pulls: Vec::new(),
            drags: Vec::new(),
            spin: None,
            most: c.int("Num Particles") as usize,
            texture,
            glow,
            adds,
            lit,
            slides,
        })
    }
}

/// The particle systems of a file.
fn systems(nif: &Nif) -> Vec<Rc<System>> {
    let tree = Tree::new(nif);
    let world = |i: usize| tree.world(i);
    let mut out = Vec::new();
    for (i, b) in nif.blocks.iter().enumerate() {
        if ["NiParticles", "NiAutoNormalParticles", "NiRotatingParticles"].contains(&b.ty.as_str()) {
            out.extend(tree.old_system(i).map(Rc::new));
        }
        if b.ty != "NiParticleSystem" {
            continue;
        }
        let mods: Vec<&Block> = b
            .list("Modifiers")
            .iter()
            .filter_map(|l| if let Value::Link(l) = l { nif.blocks.get(usize::try_from(*l).ok()?) } else { None })
            .filter(|m| m.int("Active") != 0)
            .collect();
        let find = |ty: &str| mods.iter().find(|m| m.ty == ty).copied();
        let Some(e) = mods.iter().find(|m| m.ty.ends_with("Emitter")) else { continue };
        let shape = match e.ty.as_str() {
            "NiPSysBoxEmitter" => Shape::Box([e.float("Width"), e.float("Height"), e.float("Depth")]),
            "NiPSysCylinderEmitter" => Shape::Cylinder(e.float("Radius"), e.float("Height")),
            _ => Shape::Sphere(e.float("Radius")),
        };
        let mut controllers = Vec::new();
        let mut c = b.link("Controller");
        while let Some(k) = c.and_then(|k| nif.blocks.get(k)) {
            controllers.push(k);
            c = k.link("Next Controller");
        }
        let Some(ec) = controllers.iter().find(|c| c.ty == "NiPSysEmitterCtlr") else { continue };
        let stop = ec.float("Stop Time");
        let driver = |field: &str| ec.link(field).and_then(|i| nif.blocks.get(i));
        let mut seen: Vec<(f32, bool)> = Vec::new();
        if let Some(i) = driver("Visibility Interpolator") {
            seen.extend(keys(nif, i).iter().flat_map(|d| d.list("Keys")).map(|k| (k.float("Time"), k.int("Value") != 0)));
            if seen.is_empty() {
                seen.push((0.0, i.int("Bool Value") != 0));
            }
        }
        let mut open: Vec<(f32, f32)> = Vec::new();
        for (n, k) in seen.iter().enumerate().filter(|(_, k)| k.1) {
            let (from, to) = (if n == 0 { 0.0 } else { k.0 }, seen.get(n + 1).map_or(stop, |k| k.0));
            match open.last_mut() {
                Some(l) if l.1 >= from => l.1 = to,
                _ => open.push((from, to)),
            }
        }
        let Some(Paint { texture, glow, adds, lit, slides }) = tree.paint(i) else { continue };
        let colors = Curve::read(find("NiPSysColorModifier").and_then(|m| keys(nif, m)).as_ref());
        let own = world(i);
        let place = |m: &Block, what: &str| m.link(what).map_or(own, world);
        out.push(Rc::new(System {
            emitter: e.link("Emitter Object").map_or(own, world),
            scale: own.scale,
            shape,
            speed: pair(e, "Speed"),
            declination: pair(e, "Declination"),
            planar: pair(e, "Planar Angle"),
            radius: [e.float("Initial Radius"), e.float("Radius Variation")],
            life: pair(e, "Life Span"),
            color: e.floats("Initial Color").try_into().unwrap_or([1.0; 4]),
            births: driver("Interpolator")
                .map(|i| {
                    let k = Curve::read(keys(nif, i).as_ref());
                    if k.is_empty() { Curve::constant([i.float("Float Value")]) } else { k }
                })
                .unwrap_or_default(),
            open,
            stop,
            again: ec.int("Flags") >> 1 & 3 == 0,
            clears: controllers.iter().any(|c| c.ty == "NiPSysResetOnLoopCtlr"),
            grow: find("NiPSysGrowFadeModifier").map_or(0.0, |m| m.float("Grow Time")),
            fade: find("NiPSysGrowFadeModifier").map_or(0.0, |m| m.float("Fade Time")),
            colors,
            pulls: mods
                .iter()
                .filter(|m| m.ty == "NiPSysGravityModifier")
                .map(|m| {
                    let from = place(m, "Gravity Object");
                    Pull {
                        from,
                        axis: Vec3::from(from.apply_dir(vec3_of(&m.floats("Gravity Axis")).into())),
                        strength: m.float("Strength"),
                        decay: m.float("Decay"),
                    }
                })
                .collect(),
            drags: mods
                .iter()
                .filter(|m| m.ty == "NiPSysDragModifier")
                .map(|m| Drag {
                    axis: Vec3::from(place(m, "Parent").apply_dir(vec3_of(&m.floats("Drag Axis")).into())).normalize_or_zero(),
                    share: m.float("Percentage"),
                })
                .collect(),
            spin: find("NiPSysRotationModifier").map(|m| Spin {
                speed: pair(m, "Initial Rotation Speed"),
                angle: pair(m, "Initial Rotation Angle"),
                either_way: m.int("Random Rot Speed Sign") != 0,
            }),
            most: b.link("Data").and_then(|d| nif.blocks.get(d)).map_or(0, |d| d.int("Num Vertices") as usize),
            texture,
            glow,
            adds,
            lit,
            slides,
        }));
    }
    out
}

/// Between -1 and 1, and between -½ and ½.
fn either() -> f32 {
    macroquad::rand::gen_range(-1.0f32, 1.0)
}
fn half() -> f32 {
    macroquad::rand::gen_range(-0.5f32, 0.5)
}

impl System {
    /// Ages of the particles born while the animation goes from `from` to `to`, not wrapped.
    fn born(&self, from: f32, to: f32) -> Vec<f32> {
        let mut out = Vec::new();
        let len = self.stop.max(1e-3);
        let (first, last) = if self.again { ((from / len) as i32, (to / len) as i32) } else { (0, 0) };
        for round in first..=last {
            let base = round as f32 * len;
            for &(a, b) in &self.open {
                let (s, e) = ((from - base).max(a), (to - base).min(b));
                let rate = self.births.at((s + e) * 0.5).map_or(0.0, |r| r[0]);
                if e <= s || rate <= 0.0 {
                    continue;
                }
                let (n0, n1) = (((s - a) * rate) as i32, ((e - a) * rate) as i32);
                out.extend((n0 + 1..=n1).map(|n| (to - base - a - n as f32 / rate).max(0.0)));
            }
        }
        out
    }

    /// the original with the emitter's shape.
    fn birth(&self, root: &Xf, age: f32) -> Option<Particle> {
        let life = self.life[0] + half() * self.life[1];
        if age > life {
            return None;
        }
        let em = root.then(&self.emitter);
        let size = root.scale * self.scale;
        let speed = self.speed[0] + half() * self.speed[1];
        let (d, p) = (self.declination[0] + either() * self.declination[1], self.planar[0] + either() * self.planar[1]);
        let dir = [d.sin() * p.cos(), d.sin() * p.sin(), d.cos()];
        let turn = || macroquad::rand::gen_range(0.0f32, std::f32::consts::TAU);
        let share = || macroquad::rand::gen_range(0.0f32, 1.0);
        let from = match self.shape {
            Shape::Box(s) => s.map(|s| half() * s),
            Shape::Cylinder(r, h) => {
                let (r, a) = (r * share(), turn());
                [r * a.cos(), r * a.sin(), half() * h]
            }
            Shape::Sphere(r) => {
                let (r, a, b) = (r * share(), turn(), turn());
                [r * b.sin() * a.cos(), r * b.sin() * a.sin(), r * b.cos()]
            }
        };
        let (angle, spin) = self.spin.map_or((0.0, 0.0), |s| {
            let v = s.speed[0] + either() * s.speed[1];
            (s.angle[0] + either() * s.angle[1], if s.either_way && share() <= 0.5 { -v } else { v })
        });
        Some(Particle {
            at: em.apply(from).into(),
            v: Vec3::from(em.apply_dir(dir)) * speed * size,
            age: 0.0,
            life,
            radius: (self.radius[0] + either() * self.radius[1]) * size,
            angle,
            spin,
        })
    }

    /// Move a particle on by `dt`; false when its life is over.
    fn go(&self, root: &Xf, p: &mut Particle, dt: f32) -> bool {
        p.age += dt;
        if p.age > p.life {
            return false;
        }
        p.angle += p.spin * dt;
        let size = root.scale * self.scale;
        for g in &self.pulls {
            let axis = blown(Vec3::from(root.apply_dir(g.axis.into())), WIND.get());
            // (it weakens with the distance along the axis)
            let near = if g.decay == 0.0 {
                1.0
            } else {
                (-g.decay * ((Vec3::from(root.then(&g.from).trans) - p.at).dot(axis) / size).abs()).exp()
            };
            p.v += axis * (g.strength * 1.6 * near * dt * size);
        }
        for d in &self.drags {
            let axis = Vec3::from(root.apply_dir(d.axis.into()));
            p.v -= axis * p.v.dot(axis) * (d.share * 30.0 * dt).min(1.0);
        }
        p.at += p.v * dt;
        true
    }

    fn look(&self, p: &Particle) -> Puff {
        let grown = if self.grow > 0.0 { (p.age / self.grow).min(1.0) } else { 1.0 };
        let left = if self.fade > 0.0 { ((p.life - p.age) / self.fade).min(1.0) } else { 1.0 };
        Puff {
            at: p.at,
            radius: p.radius * grown.min(left).max(1e-4),
            angle: p.angle,
            color: self.colors.at(p.age / p.life).unwrap_or(self.color),
        }
    }
}

/// What the particles of a decoration's model go by among the effects.
fn beside(nif: &str) -> String {
    format!("decoration {}", nif.to_lowercase())
}

/// All the effects there are now.
pub struct Effects {
    defs: HashMap<String, Def>,
    files: HashMap<String, Kit>,
    live: Vec<Effect>,
    /// Sounds the animations started, and where, until somebody plays them.
    pub heard: Vec<(Rc<str>, Vec3)>,
}

impl Effects {
    pub fn load(assets: &Assets, xml: &str) -> Self {
        let mut defs = HashMap::new();
        for info in xml.split("<EffectInfo>").skip(1) {
            let tag = |name: &str| {
                let (_, rest) = info.split_once(&format!("<{name}>"))?;
                Some(rest.split_once("</")?.0.trim().to_string())
            };
            let (Some(kind), Some(nif)) = (tag("Type"), tag("Path")) else { continue };
            let number = |name| tag(name).and_then(|v| v.parse().ok()).unwrap_or(1.0f32);
            let lasts = match tag("fDuration").as_deref() {
                None | Some("LOOP") => Lasts::Loop,
                Some("ONCE") => Lasts::Once,
                Some(n) => n.parse().map_or(Lasts::Loop, Lasts::Secs),
            };
            defs.insert(kind.to_uppercase(), Def { nif, scale: number("fScale"), rate: number("fUpdateRate"), lasts });
        }
        let mut files = HashMap::new();
        for d in defs.values() {
            let key = d.nif.to_lowercase();
            if !files.contains_key(&key) {
                let k = kit(assets, &d.nif).map_err(|e| eprintln!("effect {}: {e:#}", d.nif)).unwrap_or_default();
                files.insert(key, k);
            }
        }
        Self { defs, files, live: Vec::new(), heard: Vec::new() }
    }

    /// Pictures the particles are made of.
    pub fn textures(&self) -> Vec<String> {
        let mut t: Vec<String> =
            self.files.values().flat_map(|k| &k.systems).flat_map(|s| std::iter::once(s.texture.clone()).chain(s.glow.clone())).collect();
        t.sort();
        t.dedup();
        t
    }

    /// Start effect `kind` of the animation `act` of `owner` on `node`, which is at `at` now: a lasting one that is there already goes on.
    fn start(&mut self, kind: &Rc<str>, owner: &Rc<()>, act: usize, node: usize, at: Xf) {
        let Some(d) = self.defs.get(&**kind) else { return };
        if d.lasts == Lasts::Loop && self.live.iter().any(|e| e.of(owner) && (e.act, e.node) == (act, node) && e.kind == *kind) {
            return;
        }
        let Some(Kit { systems, body }) = self.files.get(&d.nif.to_lowercase()).filter(|k| !k.systems.is_empty() || k.body.is_some())
        else {
            return;
        };
        let ends = match d.lasts {
            Lasts::Loop => f32::INFINITY,
            Lasts::Once => systems.iter().map(|s| s.stop).fold(body.as_ref().map_or(0.0, |b| b.lasts(0)), f32::max),
            Lasts::Secs(s) => s,
        };
        self.live.push(Effect {
            kind: kind.clone(),
            owner: Rc::downgrade(owner),
            act,
            node,
            at: Xf { scale: (at.scale * d.scale).abs(), ..at },
            time: 0.0,
            rate: d.rate,
            ends,
            dying: false,
            quiet: false,
            waits: false,
            clouds: systems.iter().map(|s| Cloud { system: s.clone(), particles: Vec::new() }).collect(),
            body: body.clone(),
            actor: None,
        });
    }

    /// Lasting effect `kind` of `owner` standing by itself at `at`: started, or moved there.
    pub fn place(&mut self, kind: &str, owner: &Rc<()>, at: Vec3) {
        match self.live.iter_mut().find(|e| e.of(owner)) {
            Some(e) => e.at.trans = at.to_array(),
            None => self.start(&kind.into(), owner, 0, 0, Xf { trans: at.to_array(), ..Xf::ID }),
        }
    }

    /// Learn the particles that the model of a decoration brings along.
    pub fn know(&mut self, assets: &Assets, nif: &str) {
        let key = beside(nif);
        if self.defs.contains_key(&key) || nif.to_lowercase().ends_with(".kfm") {
            return;
        }
        let systems = assets.read(nif).and_then(|b| Nif::parse(&b)).map(|n| systems(&n)).unwrap_or_default();
        if !systems.is_empty() {
            self.files.insert(key.clone(), Kit { systems, body: None });
            self.defs.insert(key.clone(), Def { nif: key, scale: 1.0, rate: 1.0, lasts: Lasts::Loop });
        }
    }

    /// The particles of decoration `nif`, which is `owner` and stands at `at`, `seen` or not.
    pub(crate) fn stand_by(&mut self, nif: &str, owner: &Rc<()>, at: Xf, seen: bool) {
        let kind = beside(nif);
        if !self.defs.contains_key(&kind) {
            return;
        }
        match self.live.iter_mut().find(|e| e.of(owner)) {
            Some(e) => e.waits = !seen,
            None => self.start(&kind.into(), owner, 0, 0, at),
        }
    }

    pub fn clear(&mut self) {
        self.live.clear();
        self.heard.clear();
    }

    /// Go on by `dt` seconds with the animations `played` of a model, seen in `view`: the effects
    /// and sounds they start (`coming`: what is to come up of them). Tells which moment each of
    /// them has got to.
    pub fn act(&mut self, coming: &mut Coming, on: &Stage, played: &[Played], dt: f32, view: &Frustum) -> Vec<Act> {
        // another model in its place, as when a train gets a new engine, has nothing of the old one
        let model = on.model.nodes.as_ptr() as usize;
        if coming.model != model {
            *coming = Coming::of(model);
        }
        if dt <= 0.0 {
            return coming.acts(played, on.acts);
        }
        let ended = coming.step(played, dt);
        let up = if (on.root.is_some() || !coming.met()) && coming.due() { coming.bring(on.acts) } else { Vec::new() };
        let acts = coming.acts(played, on.acts);
        let mut own: Vec<&mut Effect> =
            if coming.smokes { self.live.iter_mut().filter(|e| e.of(&coming.owner)).collect() } else { Vec::new() };
        // (and the original as the point it stands on leaves the screen)
        let there = on.root.filter(|r| view.sees_sphere(r.w_axis.truncate(), 0.0));
        own.retain_mut(|e| {
            e.dying = there.is_none() || ended.contains(&e.act);
            !e.dying
        });
        coming.smokes = !own.is_empty();
        let Some(root) = on.root else { return acts };
        let starts: Vec<(usize, &Start)> = up
            .into_iter()
            .chain(rolled_over(played, on.acts))
            .filter_map(|(act, k)| Some((act, on.acts[act].as_ref()?.cues.get(k)?)))
            .flat_map(|(act, c)| c.starts.iter().map(move |s| (act, s)))
            .collect();
        for (_, s) in &starts {
            if let Start::Sound(script) = s {
                self.heard.push((script.clone(), root.w_axis.truncate()));
            }
        }
        if there.is_none() || own.is_empty() && !starts.iter().any(|s| matches!(s.1, Start::Effect(..))) {
            return acts;
        }
        let mut locals = on.model.rest_locals();
        for &(k, t) in &acts {
            if let Some(s) = on.acts.get(k).and_then(Option::as_ref) {
                s.sample(on.model, t, &mut locals);
            }
        }
        let scale = root.x_axis.truncate().length();
        let axes = [root.x_axis, root.y_axis, root.z_axis].map(|a| (a.truncate() / scale).to_array());
        let root = Xf { rot: std::array::from_fn(|r| std::array::from_fn(|c| axes[c][r])), trans: root.w_axis.truncate().into(), scale };
        let place = |node: usize| root.then(&on.model.place(&locals, node));
        for e in own {
            e.at = Xf { scale: e.at.scale, ..place(e.node) };
            e.quiet = on.quiet;
        }
        for (act, s) in starts {
            let Start::Effect(node, kind) = s else { continue };
            let Some(node) = on.model.node(node) else { continue };
            let at = place(node);
            if view.sees_sphere(at.trans.into(), 0.0) {
                self.start(kind, &coming.owner, act, node, at);
                coming.smokes = true;
            }
        }
        acts
    }

    pub fn tick(&mut self, dt: f32) {
        self.live.retain_mut(|e| {
            if e.waits && e.owner.strong_count() > 0 {
                return true;
            }
            let (from, dt) = (e.time, dt * e.rate);
            e.time += dt;
            e.dying |= e.time >= e.ends || e.owner.strong_count() == 0;
            for c in &mut e.clouds {
                let s = c.system.clone();
                if s.clears && s.again && !e.dying && (from / s.stop) as i32 != (e.time / s.stop) as i32 {
                    c.particles.clear();
                }
                c.particles.retain_mut(|p| s.go(&e.at, p, dt));
                if e.dying || e.quiet {
                    continue;
                }
                for age in s.born(from, e.time) {
                    if c.particles.len() >= s.most {
                        break;
                    }
                    if let Some(mut p) = s.birth(&e.at, age)
                        && s.go(&e.at, &mut p, age)
                    {
                        c.particles.push(p);
                    }
                }
            }
            !e.dying || e.clouds.iter().any(|c| !c.particles.is_empty())
        });
    }

    /// Get their models ready to be drawn for `view`.
    pub fn stand(&mut self, cache: &mut ModelCache, assets: &Assets, view: &Frustum) {
        for e in &mut self.live {
            let Some(body) = &e.body else { continue };
            let root = e.at.matrix();
            let actor = e.actor.get_or_insert_with(|| Actor::new(cache, assets, body.clone(), root));
            actor.root = root;
            actor.pose(&[(0, e.time)], view);
        }
    }

    pub fn models(&self) -> impl Iterator<Item = Drawn<'_>> {
        self.live.iter().filter_map(|e| e.actor.as_ref()?.drawn())
    }

    /// All the particles there are to draw: the system, how its picture lies, the middle of its
    /// particles, and they.
    pub(crate) fn puffs(&self) -> impl Iterator<Item = (&System, Rows, Vec3, Vec<Puff>)> {
        self.live.iter().filter(|e| !e.waits).flat_map(|e| {
            e.clouds.iter().filter(|c| !c.particles.is_empty()).map(|c| {
                let s = &*c.system;
                let middle = c.particles.iter().map(|p| p.at).sum::<Vec3>() / c.particles.len() as f32;
                (s, s.slides.at(e.time).rows(), middle, c.particles.iter().map(|p| s.look(p)).collect())
            })
        })
    }

    pub fn count(&self) -> usize {
        self.live.iter().flat_map(|e| &e.clouds).map(|c| c.particles.len()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gait;
    use crate::world::{World, install_dir};

    fn load() -> Option<(Assets, Effects)> {
        let install = install_dir();
        let assets = Assets::open(&install).ok()?;
        let xml = std::fs::read(install.join("Assets/XML/RRT_Effects.xml")).ok()?;
        let e = Effects::load(&assets, &String::from_utf8_lossy(&xml));
        Some((assets, e))
    }

    #[test]
    fn all_smoke_goes_with_one_wind() {
        let (a, b) = (vec3(0.6, 0.0, 0.8), vec3(0.0, -0.6, 0.8));
        assert_eq!((blown(a, None), blown(b, None)), (a, b));
        let wind = Some(vec2(-1.0, 0.0));
        assert!(blown(a, wind).distance(blown(b, wind)) < 1e-6 && blown(a, wind).z == 0.8);
        // what only falls or rises is not blown aside
        assert_eq!(blown(Vec3::NEG_Z, wind).truncate().length(), 0.0);
    }

    #[test]
    #[ignore = "needs the original game"]
    fn smoke_rises_from_an_engine_and_drifts_off() {
        let Some((_, mut e)) = load() else { return };
        assert!(e.defs.len() > 60, "{}", e.defs.len());
        let at = Xf { trans: [1000.0, 0.0, 100.0], scale: 2.0, ..Xf::ID };
        let smoke: Rc<str> = "FX_AMERICAN_SSTACK_COAL01HEAVY".into();
        let engine = Rc::new(());
        let mut most = 0;
        for _ in 0..1200 {
            // a lasting effect does not start twice
            e.start(&smoke, &engine, 1, 5, at);
            e.tick(1.0 / 60.0);
            most = most.max(e.count());
        }
        assert_eq!(e.live.len(), 1);
        assert!((10..400).contains(&most), "{most}");
        let (n, high): (Vec<f32>, Vec<f32>) = e.puffs().flat_map(|p| p.3).map(|p| (p.at.x, p.at.z)).unzip();
        assert!(high.iter().all(|z| *z > 95.0) && high.iter().any(|z| *z > 160.0), "{high:?}");
        assert!(n.iter().all(|x| (x - 1000.0).abs() < 200.0));
        // the engine is gone: what is there drifts off, nothing new comes
        drop(engine);
        (0..1200).for_each(|_| e.tick(1.0 / 60.0));
        assert_eq!((e.count(), e.live.len()), (0, 0));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn some_effects_are_models() {
        let Some((_, mut e)) = load() else { return };
        let sorted = |mut v: Vec<String>| {
            v.sort();
            v
        };
        let has = |what: fn(&Kit) -> bool| sorted(e.files.iter().filter(|f| what(f.1)).map(|f| f.0.clone()).collect());
        let models = ["fx_building_flag_a.kfm", "fx_building_zap.kfm", "fx_water_ripple_rings01.nif"];
        assert_eq!(has(|k| k.body.is_some()), models);
        assert_eq!(has(|k| k.systems.is_empty()), [models[0], models[2]], "the flash has sparks too");
        // four rings on the water spread and fade, one after another
        let rings = e.files[models[2]].body.clone().unwrap();
        let ring = |t: f32, k: usize| {
            let p = &rings.pose(&[(0, t)]).0[k];
            (Vec3::from_slice(&p.bones[0]).length(), p.solid)
        };
        assert_eq!(rings.model.parts.len(), 4);
        assert!((rings.lasts(0) - 3.33).abs() < 0.01);
        assert!(ring(0.05, 0).1 < 0.01 && ring(0.5, 0).1 > 0.99 && ring(3.2, 0).1 < 0.01);
        assert!(ring(2.0, 0).0 > 2.0 * ring(0.5, 0).0, "{:?} {:?}", ring(0.5, 0), ring(2.0, 0));
        // they are there as long as what makes them
        let boat = Rc::new(());
        e.start(&"FX_BRIDGE_WATER_RIPPLE".into(), &boat, 1, 3, Xf::ID);
        (0..300).for_each(|_| e.tick(0.1));
        assert_eq!(e.live.len(), 1);
        drop(boat);
        e.tick(0.1);
        assert_eq!(e.live.len(), 0);
    }

    #[test]
    #[ignore = "needs the original game"]
    fn a_new_engine_has_nothing_of_the_old_one() {
        let Some((_, mut e)) = load() else { return };
        let mut bodies: Vec<_> = e.files.values().filter_map(|k| k.body.clone()).collect();
        bodies.sort_by_key(|b| b.model.nodes.len());
        let (small, big) = (bodies[0].clone(), bodies.last().unwrap().clone());
        assert!(small.model.nodes.len() < big.model.nodes.len());
        let view = Frustum::new(Mat4::orthographic_rh_gl(-1e4, 1e4, -1e4, 1e4, -1e4, 1e4));
        let mut coming = Coming::default();
        let run = |e: &mut Effects, coming: &mut Coming, b: &Body, from: f32| {
            let on = Stage { model: &b.model, acts: &[], root: Some(Mat4::IDENTITY), quiet: false };
            e.act(coming, &on, &[Played { file: 1, from, to: from + 0.1, pace: 1.0 }], 0.1, &view);
            e.tick(0.1);
        };
        run(&mut e, &mut coming, &big, 0.0);
        e.start(&"FX_AMERICAN_SSTACK_COAL01HEAVY".into(), &coming.owner, 1, big.model.nodes.len() - 1, Xf::ID);
        coming.smokes = true;
        run(&mut e, &mut coming, &big, 0.1);
        assert!(coming.smokes && e.live.len() == 1);
        run(&mut e, &mut coming, &small, 0.2);
        assert!(!coming.smokes);
        (0..1200).for_each(|_| e.tick(1.0 / 60.0));
        assert_eq!(e.live.len(), 0, "the old smoke drifts off");
    }

    #[test]
    #[ignore = "needs the original game"]
    fn dust_rides_along_new_track() {
        let Some((_, mut fx)) = load() else { return };
        let track = Rc::new(());
        for i in 0..60 {
            fx.place("FX_TRACK_LAYING_DUST", &track, vec3(i as f32 * 1000.0 / 60.0, 0.0, 0.0));
            fx.tick(1.0 / 60.0);
        }
        assert_eq!(fx.live.len(), 1, "one cloud that moves");
        let at: Vec<Vec3> = fx.puffs().flat_map(|p| p.3).map(|p| p.at).collect();
        assert!(at.len() > 5 && at.iter().any(|p| p.x > 700.0), "{} puffs, the first at {:?}", at.len(), at.first());
        drop(track);
        (0..600).for_each(|_| fx.tick(0.05));
        assert_eq!(fx.count(), 0, "it settles");
    }

    #[test]
    #[ignore = "needs the original game"]
    fn engines_have_the_nodes_and_effects_their_animations_name() {
        let Some((assets, e)) = load() else { return };
        let (mut engines, mut known, mut lost) = (0, 0, Vec::new());
        for kfm in World::load_us_east(&install_dir()).unwrap().engines.into_iter().map(|e| e.kfm) {
            let engine = Body::load(&assets, &kfm, &gait::EVENTS).unwrap();
            engines += 1;
            // (idle wheels and a bell are not for all)
            assert!(engine.acts.iter().enumerate().all(|(k, a)| a.is_some() || [0, 9].contains(&k)), "{kfm}");
            for s in engine.acts.into_iter().flatten().flat_map(|a| a.cues).flat_map(|c| c.starts) {
                let Start::Effect(node, kind) = s else { continue };
                if engine.model.node(&node).is_some() && e.defs.contains_key(&*kind) {
                    known += 1
                } else {
                    lost.push(format!("{kfm} {node} {kind}"))
                }
            }
        }
        // the Mac version has one more, the Holiday Special
        assert_eq!(engines, 40 + usize::from(crate::locate::mac_version(&crate::world::install_dir())));
        // (the files themselves have a few misspelt ones)
        assert!(lost.len() * 20 < known, "{known} known, {lost:#?}");
    }
}
