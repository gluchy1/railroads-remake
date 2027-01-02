//! The fish on the sides of the cars that carry them: its nose to the left, blue above and silver
//! below, within a light edge that keeps it clear of a car in any colour.
use crate::bake::stuff::{NOISE, ramp};
use crate::bake::{Canvas, Lay};
use crate::wagon_model::Rgb;
use std::f32::consts::PI;

const BACK: Rgb = [38, 84, 118];
const BELLY: Rgb = [146, 178, 190];
const EDGE: Rgb = [232, 232, 222];
const DARK: Rgb = [24, 40, 54];

/// Straight between points: what `at` gives on the way through them.
fn through(points: &[[f32; 2]], at: f32) -> f32 {
    let on = points.windows(2).find(|w| at >= w[0][0] && at < w[1][0]);
    on.map_or(0.0, |w| w[0][1] + (w[1][1] - w[0][1]) * (at - w[0][0]) / (w[1][0] - w[0][0]))
}

/// Half the height of the body without its fins, `u` from the nose (0) to the end of the tail (1).
fn body(u: f32) -> f32 {
    if !(0.0..0.8).contains(&u) {
        return 0.0;
    }
    0.16 * (PI * (u / 0.8).powf(0.66)).sin().max(0.0).powf(0.8) + 0.03 * ramp(u, 0.3, 0.8)
}

/// How far a place is inside the fish, below zero outside, in lengths of it. `v` goes up from its middle.
fn inside(u: f32, v: f32) -> f32 {
    let fin = if v > 0.0 {
        through(&[[0.28, 0.0], [0.36, 0.075], [0.6, 0.012], [0.64, 0.0]], u)
    } else {
        through(&[[0.27, 0.0], [0.37, 0.06], [0.38, 0.0], [0.54, 0.0], [0.62, 0.05], [0.64, 0.0]], u)
    };
    let trunk = if (0.0..0.8).contains(&u) { body(u) + fin - v.abs() } else { -2.4 * (-u).max(u - 0.8).hypot(v) };
    // the tail, cut in behind
    let wide = 0.03 + (u - 0.76) * 0.66;
    let tail = (wide - v.abs()).min(u - 0.74).min(0.9 + 0.55 * v.abs() - u);
    trunk.max(tail)
}

/// Paint one around `x`, `z` that is `long`.
pub(crate) fn fish(p: &mut Canvas, lay: &Lay, [x, z]: [f32; 2], long: f32) {
    let soft = p.texel() / long;
    let area = [[x - long * 0.55, x + long * 0.55], [z - long * 0.3, z + long * 0.3]];
    p.over(lay, area, |d, _, a, b| {
        let (u, v) = ((a - x) / long + 0.5, (b - z) / long);
        let deep = inside(u, v);
        let on = |by: f32| (by / soft + 0.5).clamp(0.0, 1.0);
        // (worn as the letters are)
        let paint = 0.68 + 0.3 * ramp(NOISE.rough(a * 0.8, b * 0.8), 0.3, 0.55);
        d.mix(EDGE, paint * on(deep + 0.028));
        let much = paint * on(deep);
        let back = ramp(v, -0.05, 0.03).max(ramp(u, 0.7, 0.8));
        let mixed = [0, 1, 2].map(|k| (f32::from(BELLY[k]) + (f32::from(BACK[k]) - f32::from(BELLY[k])) * back) as u8);
        d.mix(mixed, much);
        // the gill, scales, rays in the tail
        let line = |off: f32, wide: f32| on(wide - off.abs());
        let arc = |at: f32| u - at + 2.2 * v * v;
        let gill = line(arc(0.24), 0.008) * on(0.1 - v.abs());
        let mut scales = 0.0f32;
        for k in 0..5 {
            let at = 0.34 + 0.085 * k as f32;
            let wave = ((v * 34.0 + 0.5 * (k % 2) as f32).fract().abs() - 0.5).abs() * 0.03;
            scales = scales.max(line(arc(at) + wave, 0.005) * on(body(u) * 0.78 - v.abs()));
        }
        let rays = on(u - 0.82) * line(((v.abs() / (u - 0.7).max(0.05)) * 5.0).fract() * 0.05 - 0.025, 0.004);
        d.mix(DARK, much * (0.75 * gill + 0.4 * scales + 0.35 * rays).min(0.8));
        let mouth = on(0.006 - (v + 0.03 + 0.3 * u).abs()) * on(0.06 - u);
        d.mix(DARK, 0.7 * much * mouth);
        let eye = (u - 0.115).hypot(v - 0.028);
        d.mix(EDGE, much * on(0.026 - eye));
        d.mix(DARK, much * on(0.014 - eye));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_as_long_as_it_says_with_a_forked_tail() {
        assert!(inside(0.3, 0.0) > 0.1 && inside(0.02, 0.0) > 0.0 && inside(0.97, 0.14) > 0.0);
        assert!(inside(0.97, 0.0) < 0.0 && inside(-0.02, 0.0) < 0.0 && inside(1.01, 0.0) < 0.0 && inside(0.3, 0.27) < 0.0);
    }
}
