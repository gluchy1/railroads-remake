//! Where the windows of buildings are, so that they alone are lit at night. The original has no lights for
//! them, but it knows its glass: the mask of what reflects has the panes in it, as a rule each
//! between its bars. It has tanks, roofs and gutters in it too, and sometimes no glass at all, so
//! [`GLASS`] says for every picture which part of it to believe. Only places are written down here; the
//! shapes are read from the player's own files.

use crate::assets::Assets;
use crate::dds::{self, Rgba};
use crate::panes_table::GLASS;

/// How the glass is told from what is around it. Brightness is that of the brightest colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum By {
    /// The mask of reflections is at least so bright there, and the picture at most so: snow on a sill
    /// reflects too.
    Mask(u8, u8),
    /// The mask is at most so bright: windows in a roof that shines.
    Hole(u8),
    /// The picture itself is at most so bright there: dark panes between light bars.
    Dark(u8),
    /// It has at least so much more blue than red.
    Blue(i8),
    /// The dial of a clock that fills the area: what is at least so bright of it, not its hands.
    Dial(u8),
    /// There is none, whatever was said before.
    None,
}

/// Left, top, right and bottom in 1024ths of the picture, whatever its size.
pub(crate) type Area = [u16; 4];

pub(crate) const ALL: &[Area] = &[[0, 0, 1024, 1024]];

/// A picture, and where on it there is glass of which kind.
pub(crate) struct Glass {
    pub picture: &'static str,
    pub of: &'static [(By, &'static [Area])],
}

/// The groups of windows that light up one after another, a colour of the picture for each.
const GROUPS: usize = 4;

fn glass(picture: &str) -> Option<&'static Glass> {
    GLASS.iter().find(|g| g.picture == picture)
}

/// Is there glass on this picture (its name in small letters)?
pub fn known(picture: &str) -> bool {
    glass(picture).is_some()
}

/// The windows on `picture`: in each colour those of one group, as bright as they are when lit. `mask`
/// is its mask of reflections. Nothing for a picture that a mod has put in its place: its windows
/// may be elsewhere.
pub fn picture(assets: &Assets, picture: &str, mask: &str) -> Option<Rgba> {
    let glass = glass(picture).filter(|_| assets.is_stock(picture) && assets.is_stock(mask))?;
    let read = |name: &str| dds::decode(&assets.read(name).ok()?).ok();
    // (some of them need no mask)
    let masked = glass.of.iter().any(|o| matches!(o.0, By::Mask(..) | By::Hole(_)));
    let none = || (!masked).then(|| Rgba { width: 1, height: 1, pixels: vec![0; 4] });
    let (own, mask) = (read(picture)?, read(mask).or_else(none)?);
    Some(paint(glass.of, &own, &mask))
}

fn texel(of: &Rgba, x: usize, y: usize, size: [usize; 2]) -> [f32; 3] {
    let (x, y) = (x * of.width / size[0], y * of.height / size[1]);
    let p = &of.pixels[(y * of.width + x) * 4..][..3];
    [p[0], p[1], p[2]].map(f32::from)
}

fn level(of: &Rgba, x: usize, y: usize, size: [usize; 2]) -> f32 {
    texel(of, x, y, size).into_iter().fold(0.0, f32::max)
}

/// How much of each texel is glass, 0 to 1.
fn cover(of: &[(By, &[Area])], own: &Rgba, mask: &Rgba) -> Vec<f32> {
    let size @ [w, h] = [own.width, own.height];
    let mut cover = vec![0.0f32; w * h];
    for (by, areas) in of {
        for &[x0, y0, x1, y1] in *areas {
            let on = |v: u16, side: usize| usize::from(v) * side / 1024;
            let (left, top, right, bottom) = (on(x0, w), on(y0, h), on(x1, w), on(y1, h));
            for y in top..bottom {
                for x in left..right {
                    let at = &mut cover[y * w + x];
                    // (the edges of the panes are soft)
                    let over = |v: f32, least: u8, soft: f32| (v - f32::from(least)) / soft + 1.0;
                    let c = match *by {
                        By::Mask(least, most) => {
                            let c = over(level(mask, x, y, size), least, 0.4 * f32::from(least));
                            if level(own, x, y, size) > f32::from(most) { 0.0 } else { c }
                        }
                        By::Hole(most) => over(-level(mask, x, y, size), 0, 14.0) + f32::from(most) / 14.0,
                        By::Dark(most) => over(-level(own, x, y, size), 0, 14.0) + f32::from(most) / 14.0,
                        By::Blue(least) => {
                            let [r, _, b] = texel(own, x, y, size);
                            (b - r - f32::from(least)) / 10.0 + 1.0
                        }
                        By::Dial(least) => {
                            let from = |v: usize, a: usize, b: usize| (2 * v + 1) as f32 / (a + b) as f32 - 1.0;
                            let out = (from(x, left, right) * (left + right) as f32 / (right - left) as f32)
                                .hypot(from(y, top, bottom) * (top + bottom) as f32 / (bottom - top) as f32);
                            if out > 1.0 { 0.0 } else { over(level(own, x, y, size), least, 40.0) }
                        }
                        By::None => {
                            *at = 0.0;
                            continue;
                        }
                    };
                    *at = at.max(c.clamp(0.0, 1.0));
                }
            }
        }
    }
    cover
}

/// A window: the texels from left to right and top to bottom that its panes are in.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Window {
    from: [usize; 2],
    to: [usize; 2],
}

/// Is this texel of glass beside one of the wall?
fn edge(cover: &[f32], w: usize, h: usize, x: usize, y: usize) -> bool {
    let wall = |x: usize, y: usize| cover[y * w + x] < 0.5;
    (x > 0 && wall(x - 1, y)) || (x + 1 < w && wall(x + 1, y)) || (y > 0 && wall(x, y - 1)) || (y + 1 < h && wall(x, y + 1))
}

/// The window that each texel belongs to (from 1 on, 0: none). Panes with no more than a bar between
/// them are one window.
fn windows(cover: &[f32], w: usize, h: usize) -> (Vec<u32>, Vec<Window>) {
    let bar = (w / 170).max(2);
    let mut of = vec![0u32; cover.len()];
    let mut all = Vec::new();
    let mut todo = Vec::new();
    for start in 0..cover.len() {
        if cover[start] < 0.5 || of[start] != 0 {
            continue;
        }
        let id = all.len() as u32 + 1;
        let mut window = Window { from: [w, h], to: [0, 0] };
        of[start] = id;
        todo.push(start);
        while let Some(k) = todo.pop() {
            let (x, y) = (k % w, k / w);
            window.from = [window.from[0].min(x), window.from[1].min(y)];
            window.to = [window.to[0].max(x), window.to[1].max(y)];
            // (from amid the glass there is nothing to see beyond its neighbours)
            let far = if edge(cover, w, h, x, y) { bar } else { 1 };
            for ny in y.saturating_sub(far)..=(y + far).min(h - 1) {
                for nx in x.saturating_sub(far)..=(x + far).min(w - 1) {
                    let n = ny * w + nx;
                    if of[n] == 0 && cover[n] >= 0.5 {
                        of[n] = id;
                        todo.push(n);
                    }
                }
            }
        }
        all.push(window);
    }
    (of, all)
}

/// A number from 0 to 1 that is always the same for `k` and `salt`.
fn chance(k: u32, salt: u32) -> f32 {
    let mut v = k.wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x85EB_CA77);
    v = (v ^ v >> 15).wrapping_mul(0x2C1B_3C6D);
    v = (v ^ v >> 12).wrapping_mul(0x297A_2D39);
    (v ^ v >> 15) as f32 / u32::MAX as f32
}

/// How bright the room behind a window is, `a` from left to right and `b` from top to bottom: brightest
/// under its lamp, with a blind half down here and there and curtains in others.
fn room(id: u32, a: f32, b: f32) -> f32 {
    let lamp = 0.3 + 0.4 * chance(id, 1);
    let mut light = 1.0 - 0.38 * ((a - lamp) * 0.9).hypot((b - 0.35) * 0.8);
    if chance(id, 2) < 0.3 && b < 0.2 + 0.35 * chance(id, 3) {
        light *= 0.72;
    }
    if chance(id, 4) < 0.35 {
        light *= 0.72 + 0.28 * ((0.5 - (a - 0.5).abs()) * 5.0).clamp(0.0, 1.0);
    }
    light * (0.68 + 0.32 * chance(id, 5))
}

fn paint(of: &[(By, &[Area])], own: &Rgba, mask: &Rgba) -> Rgba {
    let (w, h) = (own.width, own.height);
    let cover = cover(of, own, mask);
    let (at, all) = windows(&cover, w, h);
    let group = |id: u32| (chance(id, 6) * GROUPS as f32) as usize % GROUPS;
    let mut pixels = vec![0u8; w * h * 4];
    // the light that falls on the frame and the sill: the nearest window of each texel there, and how far
    let reach = (w / 128).max(2);
    let mut frame = vec![(u32::MAX, 0u32); w * h];
    for k in (0..w * h).filter(|&k| at[k] != 0 && edge(&cover, w, h, k % w, k / w)) {
        let (x, y) = (k % w, k / w);
        for ny in y.saturating_sub(reach)..=(y + reach).min(h - 1) {
            for nx in x.saturating_sub(reach)..=(x + reach).min(w - 1) {
                let far = (nx.abs_diff(x).pow(2) + ny.abs_diff(y).pow(2)) as u32;
                let n = &mut frame[ny * w + nx];
                *n = (*n).min((far, at[k]));
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            let k = y * w + x;
            let (mut id, mut light) = (at[k], 0.0);
            if id == 0 && frame[k].0 <= (reach * reach) as u32 {
                id = frame[k].1;
                light = 0.10 * (1.0 - (frame[k].0 as f32).sqrt() / (reach + 1) as f32);
            }
            if id == 0 {
                continue;
            }
            let Window { from, to } = all[id as usize - 1];
            let along = |v: usize, k: usize| ((v.max(from[k]) - from[k]) as f32 + 0.5) / (to[k] + 1 - from[k]) as f32;
            light = f32::max(light, cover[k]) * room(id, along(x, 0).min(1.0), along(y, 1).min(1.0));
            pixels[k * 4 + group(id)] = (light * 255.0) as u8;
        }
    }
    Rgba { width: w, height: h, pixels }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grey(side: usize, level: impl Fn(usize, usize) -> u8) -> Rgba {
        let pixels = (0..side * side).flat_map(|k| [level(k % side, k / side); 3].into_iter().chain([255])).collect();
        Rgba { width: side, height: side, pixels }
    }

    #[test]
    fn only_the_glass_is_lit_and_a_window_as_one() {
        // two windows, one with a bar through it, and a roof that reflects as well
        let glass =
            |x: usize, y: usize| (100..140).contains(&y) && ((40..60).contains(&x) || (61..80).contains(&x) || (150..170).contains(&x));
        let mask = grey(256, |x, y| if glass(x, y) || y < 40 { 200 } else { 0 });
        let own = grey(256, |_, _| 90);
        let all = |of: &[(By, &[Area])]| {
            let cover = cover(of, &own, &mask);
            windows(&cover, 256, 256).1.len()
        };
        let of: &[(By, &[Area])] = &[(By::Mask(70, 255), ALL), (By::None, &[[0, 0, 1024, 200]])];
        assert_eq!((all(&of[..1]), all(of)), (3, 2));
        let lit = paint(of, &own, &mask);
        for y in 0..256 {
            for x in 0..256 {
                let of: Vec<usize> = (0..4).filter(|c| lit.pixels[(y * 256 + x) * 4 + c] > 0).collect();
                let near =
                    glass(x, y) || (97..143).contains(&y) && (37..83).contains(&x) || (97..143).contains(&y) && (147..173).contains(&x);
                assert!(near || of.is_empty(), "the wall is lit at {x}, {y}");
                assert!(!glass(x, y) || of.len() == 1, "no one light at {x}, {y}");
                // the frame takes little
                assert!(glass(x, y) || of.iter().all(|c| lit.pixels[(y * 256 + x) * 4 + c] < 30));
            }
        }
        let group = |x: usize| (0..4).find(|c| lit.pixels[(120 * 256 + x) * 4 + c] > 0);
        assert_eq!(group(50), group(70));
    }

    #[test]
    fn every_picture_is_in_the_table_once() {
        for g in GLASS {
            assert_eq!(GLASS.iter().filter(|o| o.picture == g.picture).count(), 1, "{}", g.picture);
            assert_eq!(g.picture, g.picture.to_lowercase());
            for &[x0, y0, x1, y1] in g.of.iter().flat_map(|o| o.1) {
                assert!(x0 < x1 && y0 < y1 && x1 <= 1024 && y1 <= 1024, "{}", g.picture);
            }
        }
    }

    #[test]
    #[ignore = "needs the original game"]
    fn every_picture_of_the_table_has_windows_and_walls() {
        let a = Assets::open(&crate::world::install_dir()).unwrap();
        for g in GLASS {
            let name = g.picture.trim_end_matches(".dds").trim_end_matches("diff").trim_end_matches(['_', '-']);
            let masks = ["_emsk", "-emsk", "0_emsk", "_envmsk", "_env_mask"].map(|m| format!("{name}{m}.dds"));
            let mask = masks.iter().find(|m| a.read(m).is_ok()).map_or("", String::as_str);
            let lit = picture(&a, g.picture, mask).unwrap_or_else(|| panic!("{} stays dark", g.picture));
            // (the frames take a little of the light)
            let glass = lit.pixels.chunks(4).filter(|p| p.iter().any(|&v| v > 60)).count() as f32 / (lit.width * lit.height) as f32;
            assert!(glass > 0.0 && glass < 0.5, "{}: {glass} of it glass", g.picture);
        }
    }
}
