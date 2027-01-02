//! The game's car for fish has lids on its roof that turn. Ours has doors in its sides: give them a bone
//! that slides while those turn.
use crate::actors::Body;
use crate::model::{Node, Xf};

/// What the bone is called.
pub(crate) const SLIDE: &str = "b_slide";

/// The animations of a wagon that stands full.
const FULL: usize = 1;
/// How many moments of an animation are looked at.
const STEPS: usize = 24;

/// How far apart two places of a bone are, whether it turned or moved.
fn apart(a: &Xf, b: &Xf) -> f32 {
    let turned: f32 = (0..9).map(|k| (a.rot[k / 3][k % 3] - b.rot[k / 3][k % 3]).powi(2)).sum();
    let moved: f32 = (0..3).map(|k| (a.trans[k] - b.trans[k]).powi(2)).sum();
    turned.sqrt() + moved.sqrt() / 20.0
}

/// Give the game's car `body` a bone that goes `by` along it as its own doors open, and comes back as they
/// shut. None: it has no doors.
pub(crate) fn slide(body: &mut Body, by: f32) -> Option<usize> {
    let m = &body.model;
    let base = m.nodes.iter().position(|n| n.name == "b_base")?;
    let named = |start: &str| m.nodes.iter().position(|n| n.first && n.name.starts_with(start));
    let door = named("b_door").or_else(|| named("b_bone"))?;
    let at = |s: &crate::anim::Sequence, t: f32| {
        let mut locals = m.rest_locals();
        s.sample(m, t, &mut locals);
        locals[door]
    };
    let shut = at(body.acts.get(FULL)?.as_ref()?, 0.0);
    // (along the car as the bone that carries it lies at rest)
    let way = m.worlds(&m.rest_locals())[base].back().apply_dir([0.0, by, 0.0]);
    let mut keys = Vec::new();
    for s in &body.acts {
        keys.push(s.as_ref().map(|s| {
            let long = s.stop - s.start;
            let moments: Vec<(f32, Xf)> = (0..=STEPS).map(|k| long * 0.999 * k as f32 / STEPS as f32).map(|t| (t, at(s, t))).collect();
            let open = |x: &Xf| if apart(x, &shut) > 0.1 { 1.0 } else { 0.0 };
            let [from, to] = [open(&moments[0].1), open(&moments[STEPS].1)];
            let all: f32 = moments.windows(2).map(|w| apart(&w[0].1, &w[1].1)).sum();
            let mut gone = 0.0;
            let mut before = moments[0].1;
            let key = |(t, x): (f32, Xf)| {
                gone += apart(&before, &x);
                before = x;
                let share = from + (to - from) * if all > 0.0 { gone / all } else { 0.0 };
                (t, way.map(|v| v * share))
            };
            moments.into_iter().map(key).collect::<Vec<_>>()
        }));
    }
    for (s, keys) in body.acts.iter_mut().zip(keys) {
        if let (Some(s), Some(keys)) = (s, keys) {
            s.lead(SLIDE, &keys);
        }
    }
    let node = Node { name: SLIDE.into(), first: true, block: usize::MAX, parent: Some(base), local: Xf::ID, ground: None };
    body.model.nodes.push(node);
    Some(body.model.nodes.len() - 1)
}
