//! Bridges and tunnels on track pieces.

use crate::assets::Assets;
use crate::network::Curve;
use crate::world::{World, read_xml};
use anyhow::Result;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct PieceDef {
    pub model: String,
    /// Tunnel portal plane (`szModel2`).
    pub model2: Option<String>,
    pub repeat: u32,
    pub cost: i64,
    /// X extent of the model bounding box (world units).
    pub len: f32,
}

#[derive(Clone, Debug, Default)]
pub struct StructType {
    pub name: String,
    pub depth: [f32; 2],
    pub span: [f32; 2],
    /// Radians.
    pub angle: [f32; 2],
    pub years: [u32; 2],
    pub overlap: bool,
    pub pieces: Vec<PieceDef>,
    /// Since 1.1, of a tunnel with own track beside it: on its right, on its left, on both sides.
    pub beside: [Vec<PieceDef>; 3],
}

impl StructType {
    /// The pieces for own track at `side`: 1 right, 2 left, 3 both. A type without such ones
    /// keeps the plain (in 1.1 it stays unbuilt).
    pub fn list(&self, side: usize) -> &[PieceDef] {
        side.checked_sub(1).map(|s| &self.beside[s]).filter(|l| !l.is_empty()).unwrap_or(&self.pieces)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Structures {
    /// `nTolerance`: embankment up to this height, bridge above (100).
    pub bridge_tol: f32,
    /// `nTolerance`: cut up to this cover, tunnel above (300).
    pub tunnel_tol: f32,
    pub bridges: Vec<StructType>,
    pub tunnels: Vec<StructType>,
}

impl Structures {
    /// Length of a bridge or tunnel along its track.
    pub fn span_len(&self, span: &Span) -> f32 {
        let defs = match span.kind {
            Kind::Bridge => &self.bridges,
            Kind::Tunnel => &self.tunnels,
        };
        let list = defs[span.ty].list(span.side);
        span.pieces.iter().map(|&k| list[k].len).sum()
    }

    /// From where to where the bridges among `spans` reach, as shares of a track `long`.
    pub fn bridged(&self, spans: &[Span], long: f32) -> Vec<(f32, f32)> {
        let bridges = spans.iter().filter(|s| s.kind == Kind::Bridge);
        bridges.map(|s| (s.start / long, (s.start + self.span_len(s)) / long)).collect()
    }
}

/// A bridge or tunnel as it is drawn: its pieces end to end from `start`, each `stretch` times as long.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub kind: Kind,
    pub ty: usize,
    pub side: usize,
    pub start: f32,
    pub pieces: Vec<usize>,
    pub stretch: f32,
}

impl Structures {
    /// What to draw for `spans`. Every dip in the ground gets a bridge of its own, in whole pieces, so over
    /// dips close together they run into each other, each with its wide ends. Those of one type are drawn
    /// as one bridge that reaches as far as they all do.
    pub fn drawn(&self, spans: &[Span]) -> Vec<Drawn> {
        let mut out: Vec<(Drawn, f32)> = Vec::new();
        // from one end to the other, so that none is met by two
        let mut spans: Vec<&Span> = spans.iter().collect();
        spans.sort_by(|a, b| a.start.total_cmp(&b.start));
        for s in spans {
            let end = s.start + self.span_len(s);
            let met =
                out.iter_mut().find(|(d, to)| s.kind == Kind::Bridge && (d.kind, d.ty) == (s.kind, s.ty) && s.start < *to && d.start < end);
            let Some((d, to)) = met else {
                out.push((Drawn { kind: s.kind, ty: s.ty, side: s.side, start: s.start, pieces: s.pieces.clone(), stretch: 1.0 }, end));
                continue;
            };
            (d.start, *to) = (d.start.min(s.start), to.max(end));
            (d.pieces, d.stretch) = nearest(self.types(d.kind)[d.ty].list(d.side), *to - d.start);
        }
        out.into_iter().map(|(d, _)| d).collect()
    }
}

/// The pieces whose length comes nearest to `long`, and how much they are stretched to fill it.
fn nearest(pieces: &[PieceDef], long: f32) -> (Vec<usize>, f32) {
    let all = |s: f32| fit(pieces, s).filter(|f| f.1 > 0.0);
    // (the next shorter one: the longest that `fit` gives for less)
    let over = all(long);
    let under = (1..40).rev().filter_map(|k| all(long * k as f32 / 40.0)).find(|f| f.1 < long);
    let off = |f: &(Vec<usize>, f32)| (long / f.1).ln().abs();
    let best = over.into_iter().chain(under).min_by(|a, b| off(a).total_cmp(&off(b)));
    best.map_or((Vec::new(), 1.0), |(list, len)| (list, long / len))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    Bridge,
    Tunnel,
}

/// A bridge or tunnel on one track piece.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Span {
    pub kind: Kind,
    /// Index into `Structures::bridges` / `tunnels`.
    pub ty: usize,
    /// Arc length along the piece where the first model starts (may be < 0: it sticks out).
    pub start: f32,
    /// Piece indices of the type, in build order.
    pub pieces: Vec<usize>,
    pub cost: i64,
    /// Where a tunnel has own track beside it (`StructType::list`).
    #[serde(default)]
    pub side: usize,
}

/// Sample classes of the original.
pub const GROUND: u8 = 0;
pub const BRIDGE: u8 = 1;
pub const FILL: u8 = 2;
pub const CUT: u8 = 3;
pub const TUNNEL: u8 = 4;

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub t: f32,
    pub class: u8,
    /// |z − h|
    pub diff: f32,
    pub heading: f32,
    pub pitch: f32,
}

fn load_types(install: &Path, assets: &Assets, file: &str, tag: &str, scenario: &Path, default_tol: f32) -> Result<(f32, Vec<StructType>)> {
    let xml = read_xml(&crate::files::file(install, &format!("Assets/XML/{file}")))?;
    let tol = xml.tree.number::<f32>("nTolerance")?.unwrap_or(default_tol);
    let allowed: Vec<String> = if scenario.exists() {
        read_xml(scenario)?.tree.named(tag).filter_map(|b| b.value("szName")).map(str::to_string).collect()
    } else {
        Vec::new()
    };
    let mut out = Vec::new();
    for b in xml.tree.named(tag) {
        let Some(name) = b.value("szName") else { continue };
        if !allowed.is_empty() && !allowed.iter().any(|a| a == name) {
            continue;
        }
        let num = |k: &str, d: f32| b.number::<f32>(k).ok().flatten().unwrap_or(d);
        let list = |name: &str| -> Result<Vec<PieceDef>> {
            let mut pieces = Vec::new();
            for p in b.child(name).into_iter().flat_map(|l| l.named("Piece")) {
                let Some(model) = p.value("szModel") else { continue };
                let len = crate::model::Model::load(assets, model).map_or(100.0, |m| m.max[0] - m.min[0]);
                pieces.push(PieceDef {
                    model: model.to_string(),
                    model2: p.value("szModel2").filter(|s| !s.is_empty()).map(str::to_string),
                    repeat: p.number::<u32>("nRepeat")?.unwrap_or(1).max(1),
                    cost: p.number::<i64>("nCost")?.unwrap_or(0),
                    len,
                });
            }
            Ok(pieces)
        };
        out.push(StructType {
            name: name.to_string(),
            depth: [num("nDepthStart", 0.0), num("nDepthEnd", 1e8)],
            span: [num("nSpanStart", 0.0), num("nSpanEnd", 1e8)],
            angle: [num("nAngleStart", 0.0).to_radians(), num("nAngleEnd", 360.0).to_radians()],
            years: [num("nGameYearStart", 0.0) as u32, num("nGameYearEnd", 99_999_999.0) as u32],
            overlap: b.value("bUseForOverlaps").is_some_and(|v| v == "1"),
            pieces: list("Pieces")?,
            beside: [list("PiecesL")?, list("PiecesR")?, list("PiecesC")?],
        });
    }
    // the game keeps types in a std::map keyed by name
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok((tol, out))
}

impl Structures {
    /// Global bridge and tunnel types, limited to the scenario's lists when given.
    pub fn load(install: &Path, bridges: Option<&Path>, tunnels: Option<&Path>) -> Result<Self> {
        let assets = Assets::open(install)?;
        let none = Path::new("");
        let (bridge_tol, bridges) = load_types(install, &assets, "RRT_Bridges.xml", "Bridge", bridges.unwrap_or(none), 125.0)?;
        let (tunnel_tol, tunnels) = load_types(install, &assets, "RRT_Tunnels.xml", "Tunnel", tunnels.unwrap_or(none), 500.0)?;
        Ok(Self { bridge_tol, tunnel_tol, bridges, tunnels })
    }

    pub fn types(&self, kind: Kind) -> &[StructType] {
        match kind {
            Kind::Bridge => &self.bridges,
            Kind::Tunnel => &self.tunnels,
        }
    }
}

/// Terrain height with water: max(ground, water surface),
/// and whether the spot is wet.
pub fn surface(world: &World, p: [f32; 2]) -> (f32, bool) {
    world.surface_at(p)
}

/// Pitch of the track where its height changes by `dz` per unit of t: the original divides by the
/// derivative of a fourth axis, which is the piece's length, not by the speed along the ground.
pub fn pitch(curve: &Curve, dz: f32) -> f32 {
    dz.atan2(curve.length)
}

/// Samples along a curve classified as in
/// N = trunc(30·length/1000 + 1), window [i−8, i+8).
pub fn sample(world: &World, s: &Structures, curve: &Curve) -> Vec<Sample> {
    let n = ((30.0 * curve.length * 0.001 + 1.0) as usize).max(1);
    let raw: Vec<([f32; 3], f32, bool)> = (0..=n)
        .map(|i| {
            let p = curve.point(i as f32 / n as f32);
            let (h, wet) = world.base_at([p[0], p[1]]);
            (p, h, wet)
        })
        .collect();
    let mut out: Vec<Sample> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let (p, h, wet) = raw[i];
            let lo = i.saturating_sub(8);
            let hi = (i + 8).min(n + 1);
            let cover = raw[lo..hi].iter().map(|(q, h, _)| h - q[2]).fold(f32::MIN, f32::max);
            // since version 1.1 ground level with the track covers it, and a cut is 0.15 deep at least
            let covered = cover > 0.0 || cover == 0.0 && !crate::network::shaping();
            let class = if wet {
                BRIDGE
            } else if covered {
                if cover > s.tunnel_tol { TUNNEL } else { CUT }
            } else if p[2] > h {
                if p[2] - h < s.bridge_tol { FILL } else { BRIDGE }
            } else {
                GROUND
            };
            let d = curve.derivative(t);
            Sample {
                t,
                class,
                diff: (p[2] - h).abs().max(if class == CUT { 0.15 } else { 0.0 }),
                heading: curve.heading(t),
                pitch: pitch(curve, d[2]),
            }
        })
        .collect();
    if !crate::network::shaping() {
        return out;
    }
    // ours, with our shaping: a short bank between two stretches of bridge is bridged too
    let step = curve.length / (out.len().max(2) - 1) as f32;
    let mut last: Option<usize> = None;
    for i in 0..out.len() {
        if out[i].class != BRIDGE {
            continue;
        }
        if let Some(a) = last
            && (i - a) as f32 * step <= BRIDGE_GAP
            && out[a + 1..i].iter().all(|x| x.class == FILL || x.class == GROUND)
        {
            out[a + 1..i].iter_mut().for_each(|x| x.class = BRIDGE);
        }
        last = Some(i);
    }
    out
}

/// Longest stretch of bank or ground a bridge carries on across.
const BRIDGE_GAP: f32 = 300.0;

/// Smallest c, then k, with
/// c·Σ min(repeat_i, k)·len_i ≥ span. Returns the piece list and its length.
fn fit(pieces: &[PieceDef], span: f32) -> Option<(Vec<usize>, f32)> {
    if pieces.is_empty() {
        return None;
    }
    let max_k = pieces.iter().map(|p| p.repeat).max().unwrap_or(1);
    for c in 1..=512u32 {
        for k in 1..=max_k {
            let one: f32 = pieces.iter().map(|p| p.repeat.min(k) as f32 * p.len).sum();
            if c as f32 * one >= span {
                let mut list = Vec::new();
                for _ in 0..c {
                    for (i, p) in pieces.iter().enumerate() {
                        list.extend(std::iter::repeat_n(i, p.repeat.min(k) as usize));
                    }
                }
                return Some((list, c as f32 * one));
            }
            // more repeats cannot grow the sum once every piece is at its limit
            if pieces.iter().all(|p| p.repeat <= k) {
                break;
            }
        }
    }
    None
}

/// Bridges and tunnels for each run of class 1 / 4 samples.
/// Runs without a fitting type get no structure and cost nothing.
/// `prefer`: the bridge type of the track this piece goes on from, kept where it can stand (ours).
/// `beside`: own track on the right and on the left of its tunnels (`Network::beside_tunnel`).
pub fn find(
    s: &Structures,
    curve: &Curve,
    samples: &[Sample],
    year: u32,
    overlap: bool,
    prefer: Option<usize>,
    beside: &[Vec<usize>; 2],
) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let beside = usize::from(!beside[0].is_empty()) + 2 * usize::from(!beside[1].is_empty());
    let mut before = prefer;
    for (kind, class) in [(Kind::Bridge, BRIDGE), (Kind::Tunnel, TUNNEL)] {
        let mut i = 0;
        while i < samples.len() {
            if samples[i].class != class {
                i += 1;
                continue;
            }
            let start = i;
            while i < samples.len() && samples[i].class == class {
                i += 1;
            }
            let run = &samples[start..i];
            let t0 = run[0].t;
            let t1 = samples.get(i).map_or(1.0, |x| x.t);
            let depth = run.iter().map(|x| x.diff).fold(0.0, f32::max);
            let span = (t1 - t0) * curve.length;
            let angle = crate::network::turn(run[0].heading, run[run.len() - 1].heading);
            let types = s.types(kind);
            let fits = |ty: &StructType| {
                (ty.depth[0]..=ty.depth[1]).contains(&depth)
                    && (ty.span[0]..=ty.span[1]).contains(&span)
                    && (ty.angle[0]..=ty.angle[1]).contains(&angle)
                    && (ty.years[0]..=ty.years[1]).contains(&year)
                    // only a bridge asks for the ones over track
                    && ty.overlap == (overlap && kind == Kind::Bridge)
            };
            let same = before.filter(|&k| crate::network::shaping() && kind == Kind::Bridge && types.get(k).is_some_and(fits));
            let pick = same.or_else(|| types.iter().position(fits));
            let Some(ty) = pick else { continue };
            let side = if kind == Kind::Tunnel { beside } else { 0 };
            let list = types[ty].list(side);
            let Some((pieces, len)) = fit(list, span) else { continue };
            if kind == Kind::Bridge {
                before = Some(ty);
            }
            let cost = pieces.iter().map(|&p| list[p].cost).sum();
            out.push(Span { kind, ty, start: (t0 + t1) * 0.5 * curve.length - len * 0.5, pieces, cost, side });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::install_dir;

    /// Bridges that run into each other are drawn as one; others, and tunnels, as they are.
    #[test]
    fn bridges_that_overlap_are_drawn_as_one() {
        let piece = |len: f32, repeat: u32| PieceDef { model: String::new(), model2: None, repeat, cost: 1, len };
        let ty = StructType { pieces: vec![piece(100.0, 1), piece(50.0, 9), piece(100.0, 1)], ..Default::default() };
        let s = Structures { bridges: vec![ty.clone(), ty.clone()], tunnels: vec![ty], ..Default::default() };
        let span = |kind, ty, start| Span { kind, ty, start, pieces: vec![0, 1, 2], cost: 3, side: 0 };
        use Kind::{Bridge, Tunnel};
        let three = [span(Bridge, 0, 0.0), span(Bridge, 0, 120.0), span(Bridge, 0, 230.0)];
        let one = s.drawn(&three);
        assert_eq!(one.len(), 1);
        let long: f32 = one[0].pieces.iter().map(|&k| s.bridges[0].list(0)[k].len).sum::<f32>() * one[0].stretch;
        assert!((one[0].start, (long - 480.0).abs() < 0.1) == (0.0, true), "{one:?}");
        assert!((0.9..1.1).contains(&one[0].stretch) && one[0].pieces.iter().filter(|&&k| k != 1).count() == 2, "{one:?}");
        for apart in [
            [span(Bridge, 0, 0.0), span(Bridge, 0, 300.0)],
            [span(Bridge, 0, 0.0), span(Bridge, 1, 100.0)],
            [span(Tunnel, 0, 0.0), span(Tunnel, 0, 100.0)],
        ] {
            assert!(s.drawn(&apart).iter().zip(&apart).all(|(d, a)| (d.start, &d.pieces, d.stretch) == (a.start, &a.pieces, 1.0)));
        }
    }

    /// The mark of track over a crossing chooses among bridges only.
    #[test]
    #[ignore = "needs the original game"]
    fn track_over_a_crossing_gets_its_tunnel() {
        let mut g = crate::game::Game::new(crate::world::World::load_us_east(&install_dir()).unwrap());
        g.demo_tunnel().unwrap();
        let p = g.net.pieces.iter().find(|p| p.spans.iter().any(|s| s.kind == Kind::Tunnel)).unwrap();
        let s = &g.world.structures;
        let samples = sample(&g.world, s, &p.curve);
        let count =
            |over| find(s, &p.curve, &samples, 1830, over, None, &Default::default()).iter().filter(|s| s.kind == Kind::Tunnel).count();
        assert!(count(false) > 0);
        assert_eq!(count(true), count(false));
    }

    #[test]
    #[ignore = "needs the original game"]
    fn us_east_bridge_types_and_lengths() {
        let install = install_dir();
        if !install.exists() {
            return;
        }
        let scen = install.join("Assets/XML/_SCENARIOS_/US_East");
        let s =
            Structures::load(&install, Some(&scen.join("RRT_Bridges_US_East.xml")), Some(&scen.join("RRT_Tunnels_US_East.xml"))).unwrap();
        let names: Vec<_> = s.bridges.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["Metal1", "Metal2", "Metal3", "Stone01", "Stone01 Overlap"]);
        assert_eq!((s.bridge_tol, s.tunnel_tol), (100.0, 300.0));
        let stone = s.bridges.iter().find(|b| b.name == "Stone01").unwrap();
        let lens: Vec<f32> = stone.pieces.iter().map(|p| p.len.round()).collect();
        eprintln!("Stone01 piece lengths {lens:?}");
        // Shortest Stone01 bridge is 1 080 units for $20 000
        let (pieces, len) = fit(&stone.pieces, 10.0).unwrap();
        let cost: i64 = pieces.iter().map(|&p| stone.pieces[p].cost).sum();
        assert!((len - 1080.0).abs() < 15.0, "length {len}");
        assert_eq!(cost, 20_000);
    }
}
