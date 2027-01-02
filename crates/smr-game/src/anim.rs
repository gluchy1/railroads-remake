//! KF animation sequences (NiControllerSequence) sampled onto a `Model`'s nodes.
//! Supports key-based transform interpolators (quaternion or XYZ Euler rotation keys)
//! and compressed cubic B-spline transform interpolators.

use crate::assets::Assets;
use crate::curve::{Curve, Turns};
use crate::model::{Model, Node, SubMesh, Xf};
use crate::sliding::{Slide, Slider, Slides, Span, runs};
use anyhow::{Context, Result};
use smr_nif::{Block, Get, Nif, Value};

#[derive(Clone, Debug)]
enum Rot {
    None,
    Quat(Turns),
    Euler([Curve<1>; 3]),
}

#[derive(Clone, Debug)]
enum Track {
    Keys {
        trans: Curve<3>,
        rot: Rot,
        scale: Curve<1>,
        default: Defaults,
    },
    Spline {
        start: f32,
        stop: f32,
        /// Control points per channel (decompressed); empty = use the default.
        trans: Vec<[f32; 3]>,
        rot: Vec<[f32; 4]>,
        scale: Vec<f32>,
        default: Defaults,
    },
}

/// Interpolator's own constant values; FLT_MAX-like entries mean "not animated".
#[derive(Clone, Copy, Debug)]
struct Defaults {
    trans: Option<[f32; 3]>,
    rot: Option<[f32; 4]>,
    scale: Option<f32>,
}

/// Whom a movement is for.
#[derive(Clone, Debug)]
pub enum Of {
    /// The first node with this name, as a KF says it.
    Name(String),
    /// The node at this place of the same file, which moves by itself in a time of its own.
    Own(usize, Span),
}

impl Of {
    pub(crate) fn is(&self, n: &Node) -> bool {
        match self {
            Self::Name(name) => n.first && n.name == *name,
            Self::Own(block, _) => n.block == *block,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Sequence {
    pub name: String,
    pub start: f32,
    pub stop: f32,
    /// 0 = loop, 1 = reverse, 2 = clamp.
    pub cycle: i64,
    tracks: Vec<(Of, Track)>,
    /// Strength of a shape's material (NiAlphaController): node and keys.
    fades: Vec<(Of, Curve<1>)>,
    /// What a shape's material gives off (NiMaterialColorController): node and keys.
    glows: Vec<(Of, Curve<3>)>,
    /// How the picture on a shape moves (NiTextureTransformController).
    slides: Vec<(Of, Slider)>,
    /// Nodes the sequence switches off (NiVisController held at 0), e.g. an empty wagon's load.
    pub hidden: Vec<Of>,
    /// Nodes it switches on and off: from when, and whether they show then.
    switched: Vec<(Of, Vec<(f32, bool)>)>,
    /// Its text keys.
    pub cues: Vec<crate::cues::Cue>,
}

fn valid(v: f32) -> bool {
    v.is_finite() && v.abs() < 1e30
}

fn defaults(b: &Block) -> Defaults {
    let t = b.floats("Translation");
    let r = b.floats("Rotation");
    let s = b.get("Scale").map_or(f32::MAX, |_| b.float("Scale"));
    Defaults {
        trans: (t.len() == 3 && t.iter().all(|&v| valid(v))).then(|| [t[0], t[1], t[2]]),
        rot: (r.len() == 4 && r.iter().all(|&v| valid(v))).then(|| [r[0], r[1], r[2], r[3]]),
        scale: valid(s).then_some(s),
    }
}

pub(crate) fn palette_string(pal: &[u8], off: i64) -> String {
    let Ok(o) = usize::try_from(off) else { return String::new() };
    if o >= pal.len() {
        return String::new();
    }
    let end = pal[o..].iter().position(|&c| c == 0).map_or(pal.len(), |e| o + e);
    String::from_utf8_lossy(&pal[o..end]).into_owned()
}

pub(crate) fn bytes_in(v: &Value) -> Option<&[u8]> {
    match v {
        Value::Bytes(b) => Some(b),
        Value::Struct(f) => f.iter().find_map(|(_, v)| bytes_in(v)),
        _ => None,
    }
}

/// How an interpolator moves its node.
fn track(nif: &Nif, ib: &Block) -> Option<Track> {
    match ib.ty.as_str() {
        "NiTransformInterpolator" | "NiKeyframeController" => {
            let data = ib.link("Data").and_then(|d| nif.blocks.get(d));
            let (trans, rot, scale) = match data {
                None => (Curve::default(), Rot::None, Curve::default()),
                Some(d) => {
                    let rot = if d.int("Num Rotation Keys") == 0 {
                        Rot::None
                    } else if d.int("Rotation Type") == 4 {
                        let g = d.list("XYZ Rotations");
                        Rot::Euler(std::array::from_fn(|a| Curve::read(g.get(a))))
                    } else {
                        Rot::Quat(Turns::read(d))
                    };
                    (Curve::read(d.get("Translations")), rot, Curve::read(d.get("Scales")))
                }
            };
            Some(Track::Keys { trans, rot, scale, default: defaults(ib) })
        }
        "NiBSplineCompTransformInterpolator" => {
            let n = ib.link("Basis Data").and_then(|i| nif.blocks.get(i)).map_or(0, |b| b.int("Num Control Points") as usize);
            let short = |v: &Value| if let Value::Int(i) = v { *i as i16 } else { 0 };
            let shorts: Vec<i16> = ib
                .link("Spline Data")
                .and_then(|i| nif.blocks.get(i))
                .map(|d| d.list("Short Control Points").iter().map(short).collect())
                .unwrap_or_default();
            let channel = |name: &str, dim: usize| -> Vec<f32> {
                let off = ib.int(&format!("{name} Offset"));
                if off < 0 || off >= 0xFFFF || n == 0 {
                    return Vec::new();
                }
                let (b, m) = (ib.float(&format!("{name} Bias")), ib.float(&format!("{name} Multiplier")));
                let off = off as usize;
                (0..n * dim).map(|k| shorts.get(off + k).map_or(0.0, |&s| b + m * (s as f32 / 32767.0))).collect()
            };
            Some(Track::Spline {
                start: ib.float("Start Time"),
                stop: ib.float("Stop Time"),
                trans: channel("Translation", 3).chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
                rot: channel("Rotation", 4).chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect(),
                scale: channel("Scale", 1),
                default: defaults(ib),
            })
        }
        _ => None,
    }
}

impl Sequence {
    /// The first sequence in a KF file.
    pub fn load(assets: &Assets, kf: &str) -> Result<Self> {
        let nif = Nif::parse(&assets.read(kf)?).with_context(|| format!("parsing {kf}"))?;
        let seq = nif.blocks.iter().find(|b| b.ty == "NiControllerSequence").context("no NiControllerSequence")?;
        let pal: Vec<u8> = seq
            .link("String Palette")
            .and_then(|i| nif.blocks.get(i))
            .and_then(|p| p.get("Palette"))
            .and_then(bytes_in)
            .map(<[u8]>::to_vec)
            .unwrap_or_default();
        let mut tracks = Vec::new();
        let mut hidden = Vec::new();
        let mut fades = Vec::new();
        let mut glows = Vec::new();
        let mut slides = Vec::new();
        let mut switched = Vec::new();
        for cb in seq.list("Controlled Blocks") {
            let node = Of::Name(match cb.get("Node Name Offset") {
                Some(_) => palette_string(&pal, cb.int("Node Name Offset")),
                None => cb.text("Node Name"),
            });
            let Some(ib) = cb.link("Interpolator").and_then(|i| nif.blocks.get(i)) else { continue };
            let controller = match cb.get("Controller Type Offset") {
                Some(_) => palette_string(&pal, cb.int("Controller Type Offset")),
                None => cb.text("Controller Type"),
            };
            let what = || match cb.get("Variable 1 Offset") {
                Some(_) => palette_string(&pal, cb.int("Variable 1 Offset")),
                None => cb.text("Variable 1"),
            };
            if ib.ty == "NiPoint3Interpolator" && controller == "NiMaterialColorController" {
                let keys = Curve::read(ib.link("Data").and_then(|d| nif.blocks.get(d)).and_then(|d| d.get("Data")));
                let still = || {
                    ib.get("Point 3 Value")
                        .and_then(|v| if let Value::Floats(f) = v { <[f32; 3]>::try_from(&f[..]).ok() } else { None })
                        .unwrap_or_default()
                };
                if what() == "SELF_ILLUM" {
                    glows.push((node, if keys.is_empty() { Curve::constant(still()) } else { keys }));
                }
                continue;
            }
            if ib.ty == "NiFloatInterpolator" {
                let keys = Curve::read(ib.link("Data").and_then(|d| nif.blocks.get(d)).and_then(|d| d.get("Data")));
                if controller == "NiAlphaController" && !keys.is_empty() {
                    fades.push((node, keys));
                } else if controller == "NiTextureTransformController" {
                    let keys = if keys.is_empty() { Curve::constant([ib.float("Float Value")]) } else { keys };
                    slides.extend(Slider::named(&what()).map(|part| (node, Slider { part, keys, span: None })));
                }
                continue;
            }
            if ib.ty == "NiBoolInterpolator" {
                let data = ib.link("Data").and_then(|d| nif.blocks.get(d)).and_then(|d| d.get("Data"));
                let keys: Vec<(f32, bool)> =
                    data.map(|d| d.list("Keys").iter().map(|k| (k.float("Time"), k.int("Value") != 0)).collect()).unwrap_or_default();
                if controller == "NiVisController" && !keys.is_empty() {
                    switched.push((node, keys));
                } else if controller == "NiVisController" && ib.int("Bool Value") == 0 {
                    hidden.push(node);
                }
                continue;
            }
            tracks.extend(track(&nif, ib).map(|t| (node, t)));
        }
        let cues = crate::cues::Cue::read(&nif, seq);
        Ok(Self {
            name: seq.text("Name"),
            start: seq.float("Start Time"),
            stop: seq.float("Stop Time"),
            cycle: seq.int("Cycle Type"),
            tracks,
            fades,
            glows,
            slides,
            hidden,
            switched,
            cues,
        })
    }

    /// What a NIF has its own nodes and shapes do, over and over, without a KF.
    pub(crate) fn inside(nif: &Nif) -> Option<Self> {
        let linked = |b: &Block, field: &str| b.link(field).and_then(|i| nif.blocks.get(i));
        let listed = |b: &Block, field: &str| -> Vec<&Block> {
            b.list(field)
                .iter()
                .filter_map(|l| if let Value::Link(l) = l { nif.blocks.get(usize::try_from(*l).ok()?) } else { None })
                .collect()
        };
        // (files older than 10.1.0.104 have the keys in the controller, without an interpolator)
        let driven = |b: &Block, by: [&str; 2]| -> Option<(&Block, Span)> {
            let c = std::iter::successors(linked(b, "Controller"), |c| linked(c, "Next Controller"))
                .find(|c| by.contains(&c.ty.as_str()) && runs(nif, c))?;
            Some((linked(c, "Interpolator").unwrap_or(c), Span::of(c)))
        };
        let mut s = Self::default();
        for (i, b) in nif.blocks.iter().enumerate() {
            if let Some((ib, span)) = driven(b, ["NiTransformController", "NiKeyframeController"]) {
                s.tracks.extend(track(nif, ib).map(|t| (Of::Own(i, span), t)));
                s.stop = s.stop.max(span.stop);
            }
            for p in listed(b, "Properties") {
                if let Some((ib, span)) = driven(p, ["NiAlphaController"; 2]) {
                    s.fades.push((Of::Own(i, span), Curve::read(linked(ib, "Data").and_then(|d| d.get("Data")))));
                    s.stop = s.stop.max(span.stop);
                }
                if p.ty == "NiTexturingProperty" {
                    for mut slider in Slides::read(nif, p).own {
                        let span = slider.span.take().unwrap_or_default();
                        s.slides.push((Of::Own(i, span), slider));
                        s.stop = s.stop.max(span.stop);
                    }
                }
            }
        }
        (s.stop > 0.0).then_some(s)
    }

    /// The keys' time of what is for `of`, `time` seconds after the beginning.
    fn at(&self, of: &Of, time: f32) -> f32 {
        match of {
            Of::Name(_) => Span { start: self.start, stop: self.stop, cycle: self.cycle },
            Of::Own(_, span) => *span,
        }
        .at(time)
    }

    /// Let it move the node `name` too: where that is so many seconds after the beginning.
    pub(crate) fn lead(&mut self, name: &str, places: &[(f32, [f32; 3])]) {
        let trans = Curve::straight(places.iter().map(|&(t, at)| (self.start + t, at)));
        let default = Defaults { trans: None, rot: None, scale: None };
        self.tracks.push((Of::Name(name.to_string()), Track::Keys { trans, rot: Rot::None, scale: Curve::default(), default }));
    }

    /// How solid part `p` of `m` is at sequence time `time`, if the sequence says: it fades it, or
    /// hides or switches off what it hangs on.
    pub(crate) fn solid(&self, m: &Model, p: &SubMesh, time: f32) -> Option<f32> {
        let off = |(of, keys): &(Of, Vec<(f32, bool)>)| {
            let t = self.at(of, time);
            !keys.iter().rev().find(|k| k.0 <= t).or(keys.first()).is_none_or(|k| k.1) && m.hangs(p, std::slice::from_ref(of))
        };
        if m.hangs(p, &self.hidden) || self.switched.iter().any(off) {
            return Some(0.0);
        }
        let (of, keys) = self.fades.iter().find(|(of, _)| p.material.iter().any(|&n| of.is(&m.nodes[n])))?;
        keys.at(self.at(of, time)).map(|v| v[0])
    }

    /// What it gives off at sequence time `time`, if the sequence says.
    pub(crate) fn glow(&self, m: &Model, p: &SubMesh, time: f32) -> Option<[f32; 3]> {
        let (of, keys) = self.glows.iter().find(|(of, _)| p.material.iter().any(|&n| of.is(&m.nodes[n])))?;
        keys.at(self.at(of, time))
    }

    /// Move its picture as it is at sequence time `time`.
    pub(crate) fn slide(&self, m: &Model, p: &SubMesh, time: f32, on: &mut Slide) {
        for (of, s) in self.slides.iter().filter(|(of, _)| p.picture.iter().any(|&n| of.is(&m.nodes[n]))) {
            s.put(self.at(of, time), on);
        }
    }

    /// Node local transforms of `model` at sequence time `time` (seconds, wrapped).
    pub(crate) fn sample(&self, model: &Model, time: f32, locals: &mut [Xf]) {
        for (of, track) in &self.tracks {
            let Some(i) = model.nodes.iter().position(|n| of.is(n)) else { continue };
            let (tr, rot, sc) = track.eval(self.at(of, time));
            let x = &mut locals[i];
            if let Some(v) = tr {
                x.trans = v;
            }
            if let Some(r) = rot {
                x.rot = r;
            }
            if let Some(s) = sc {
                x.scale = s;
            }
        }
    }
}

fn normalize4(q: [f32; 4]) -> [f32; 4] {
    let l = q.iter().map(|c| c * c).sum::<f32>().sqrt().max(1e-12);
    q.map(|c| c / l)
}

/// Gamebryo quaternion (w, x, y, z) -> row-major matrix applied to column vectors.
pub(crate) fn quat_matrix(q: [f32; 4]) -> [[f32; 3]; 3] {
    let [w, x, y, z] = normalize4(q);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
        [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
        [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

fn mul3(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

/// Euler XYZ keys: rotate about X, then Y, then Z.
pub(crate) fn euler_matrix(x: f32, y: f32, z: f32) -> [[f32; 3]; 3] {
    let (sx, cx) = x.sin_cos();
    let (sy, cy) = y.sin_cos();
    let (sz, cz) = z.sin_cos();
    let rx = [[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]];
    let ry = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
    let rz = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
    mul3(rz, mul3(ry, rx))
}

/// Clamped uniform cubic B-spline through `n` control points at u in [0, 1].
fn bspline<const N: usize>(cp: &[[f32; N]], u: f32) -> [f32; N] {
    let n = cp.len();
    if n < 4 {
        return cp.first().copied().unwrap_or([0.0; N]);
    }
    const P: usize = 3;
    let span_count = (n - P) as f32;
    let knot = |j: usize| -> f32 { (j as f32 - P as f32).clamp(0.0, span_count) };
    let x = (u.clamp(0.0, 1.0) * span_count).min(span_count - 1e-4);
    let k = (x.floor() as usize + P).min(n - 1);
    // de Boor
    let mut d: Vec<[f32; N]> = (0..=P).map(|j| cp[j + k - P]).collect();
    for r in 1..=P {
        for j in (r..=P).rev() {
            let i = j + k - P;
            let (a0, a1) = (knot(i), knot(i + P + 1 - r));
            let alpha = if a1 > a0 { (x - a0) / (a1 - a0) } else { 0.0 };
            d[j] = std::array::from_fn(|c| (1.0 - alpha) * d[j - 1][c] + alpha * d[j][c]);
        }
    }
    d[P]
}

type Sample = (Option<[f32; 3]>, Option<[[f32; 3]; 3]>, Option<f32>);

impl Track {
    fn eval(&self, t: f32) -> Sample {
        match self {
            Track::Keys { trans, rot, scale, default } => {
                let tr = trans.at(t).or(default.trans);
                let r = match rot {
                    Rot::Quat(k) => k.at(t).map(quat_matrix),
                    Rot::Euler(axes) => {
                        let a = axes.each_ref().map(|k| k.at(t).map_or(0.0, |v| v[0]));
                        axes.iter().any(|k| !k.is_empty()).then(|| euler_matrix(a[0], a[1], a[2]))
                    }
                    Rot::None => None,
                }
                .or(default.rot.map(quat_matrix));
                let s = scale.at(t).map(|v| v[0]).or(default.scale);
                (tr, r, s)
            }
            Track::Spline { start, stop, trans, rot, scale, default } => {
                let u = if stop > start { (t - start) / (stop - start) } else { 0.0 };
                let tr = if trans.is_empty() { default.trans } else { Some(bspline(trans, u)) };
                let r = if rot.is_empty() { default.rot } else { Some(normalize4(bspline(rot, u))) };
                let s = if scale.is_empty() {
                    default.scale
                } else {
                    let v: Vec<[f32; 1]> = scale.iter().map(|&s| [s]).collect();
                    Some(bspline(&v, u)[0])
                };
                (tr, r.map(quat_matrix), s)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::install_dir;

    #[test]
    fn bspline_hits_end_points() {
        let cp = [[0.0f32], [1.0], [2.0], [3.0], [4.0], [5.0]];
        assert!((bspline(&cp, 0.0)[0] - 0.0).abs() < 1e-4);
        assert!((bspline(&cp, 1.0)[0] - 5.0).abs() < 1e-2);
        // a straight line of control points stays a straight line
        assert!((bspline(&cp, 0.5)[0] - 2.5).abs() < 1e-3);
    }

    #[test]
    #[ignore = "needs the original game"]
    fn belts_run_and_light_drifts() {
        let install = install_dir();
        if !install.exists() {
            return;
        }
        let a = Assets::open(&install).unwrap();
        // a saw mill at work moves logs on its conveyor; chemicals flow at any time
        for (kfm, event, part) in [("LumberMill.kfm", 121, "conveyor"), ("ChemicalPlant.kfm", 111, "Editable Poly")] {
            let b = crate::actors::Body::load(&a, kfm, &[event]).unwrap();
            let s = b.acts[0].as_ref().unwrap();
            let k = b.model.parts.iter().position(|p| p.path.last().is_some_and(|n| n == part)).unwrap();
            let down = |i: usize| b.model.posed(&[(s, s.stop * i as f32 / 20.0)], None).0[k].slide;
            let all: Vec<_> = (0..20).map(down).collect();
            assert!(all.iter().all(|r| r[0] == crate::sliding::STILL[0]), "{kfm} moves along V alone");
            let (low, high) = all.iter().fold((f32::MAX, f32::MIN), |(a, b), r| (a.min(r[1][2]), b.max(r[1][2])));
            assert!(high - low > 0.5, "{kfm}: {low}..{high}");
        }
        // by themselves: the rays in the roundhouse and the water of rapids
        let drifts = |nif: &str, part: &str| {
            let m = Model::load(&a, nif).unwrap();
            let p = m.parts.iter().find(|p| p.path.last().is_some_and(|n| n == part)).unwrap();
            p.slides.at(0.2).rows() != p.slides.at(1.0).rows()
        };
        assert!(drifts("Roundhouse.nif", "LightRays"));
        assert!(drifts("River_Rocks01.nif", "water") && !drifts("River_Rocks01.nif", "Editable Poly"));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn what_has_the_same_material_fades_together() {
        let install = install_dir();
        if !install.exists() {
            return;
        }
        let a = Assets::open(&install).unwrap();
        // a KF names one shape of a material, by a name that several shapes may have
        let m = Model::load(&a, "TerminalUS_Creation.nif").unwrap();
        let solid = |kf: &str, time: f32| -> Vec<Option<f32>> {
            let s = Sequence::load(&a, kf).unwrap();
            m.parts.iter().map(|p| s.solid(&m, p, time)).collect()
        };
        let (bridge, house) = ([0, 1, 2, 3, 6, 7], [4, 5, 8, 9]);
        let gone = |only: &[usize]| (0..10).map(|k| only.contains(&k).then_some(0.0)).collect::<Vec<Option<f32>>>();
        assert_eq!(solid("TerminalUS_Creation_Depot_Layer_Depot_Decay.kf", 1.0), gone(&house));
        assert_eq!(solid("TerminalUS_Creation_Overpass_Layer_Overpass_Hidden.kf", 0.0), gone(&bridge));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_froth_of_a_reef_moves_and_the_reef_stays() {
        let install = install_dir();
        if !install.exists() {
            return;
        }
        let a = Assets::open(&install).unwrap();
        // all its shapes are called "Editable Mesh"
        let name = "reef_anim_curve1.nif";
        let s = Sequence::inside(&Nif::parse(&a.read(name).unwrap()).unwrap()).unwrap();
        let m = Model::load(&a, name).unwrap();
        let [then, later] = [1.0, 3.0].map(|t| m.posed(&[(&s, t)], None).0);
        for ((p, a), b) in m.parts.iter().zip(&then).zip(&later) {
            if p.path[1].starts_with("froth") {
                assert_ne!(a.slide, b.slide, "{:?}", p.path);
            } else {
                assert_eq!([a.slide, b.slide], [crate::sliding::STILL; 2], "{:?}", p.path);
            }
        }
    }

    #[test]
    #[ignore = "needs the original game"]
    fn grasshopper_wheels_move() {
        let install = install_dir();
        if !install.exists() {
            return;
        }
        let a = Assets::open(&install).unwrap();
        let m = Model::load(&a, "0_4_0_Grasshopper.nif").unwrap();
        let seq = Sequence::load(&a, "0_4_0_grasshopper_wheel_layer_wheels_normal.kf").unwrap();
        let rest = m.rest_locals();
        // the rest pose reproduces the bind-pose geometry
        let posed = m.pose(&rest);
        for (p, (pos, _)) in m.parts.iter().zip(&posed) {
            for (a, b) in p.positions.iter().zip(pos) {
                assert!((0..3).all(|k| (a[k] - b[k]).abs() < 1e-2), "{a:?} vs {b:?}");
            }
        }
        let (mut l0, mut l1) = (rest.clone(), rest.clone());
        seq.sample(&m, 0.0, &mut l0);
        seq.sample(&m, (seq.stop - seq.start) * 0.25, &mut l1);
        let wheel = m.node("Bone_wheel_front").unwrap();
        assert_ne!(l0[wheel].rot, l1[wheel].rot, "front wheel turns");
        let before = m.pose(&l0);
        let after = m.pose(&l1);
        let moved = before[1].0.iter().zip(&after[1].0).filter(|(a, b)| (0..3).any(|k| (a[k] - b[k]).abs() > 0.5)).count();
        eprintln!("{} {}..{}: {moved} vertices move", seq.name, seq.start, seq.stop);
        assert!(moved > 10);
    }
}
