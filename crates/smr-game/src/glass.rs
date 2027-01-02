//! The report pages as smoked glass, an option: the map is seen through them at all times
//! alike, and they get a little darker at night. Light plates become dark ones, dark letters light ones; pictures,
//! faces and the colours of the railroads stay. The metal is as grey as the original's (217 215 214).

use macroquad::prelude::*;
use std::cell::Cell;

thread_local!(static NIGHT: Cell<Option<f32>> = const { Cell::new(None) });

/// What is drawn from here on is glass, `Some` with 0 at day to 1 at night, or as it always was.
pub fn set(night: Option<f32>) {
    NIGHT.set(night);
}

pub fn on() -> bool {
    NIGHT.get().is_some()
}

/// How far the glass goes from the day's colour `a` to the darkest, `b`, at night.
const DARKER: f32 = 0.25;

/// As much of the map is seen at night as by day: only the colour changes.
fn mixed(a: [f32; 4], b: [f32; 4], night: f32) -> Color {
    let [r, g, b] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * DARKER * night);
    let a = a[3];
    Color::new(r, g, b, a)
}

fn times(a: Color, b: Color) -> Color {
    Color::new(a.r * b.r, a.g * b.g, a.b * b.b, a.a * b.a)
}

/// The tint for a picture of the pages, by its name.
pub fn metal(name: &str, tint: Color) -> Color {
    let Some(night) = NIGHT.get() else { return tint };
    let (day, dark) = match name {
        // what fills the window
        "panel_tile01.tga" => ([0.5, 0.495, 0.49, 0.34], [0.2, 0.198, 0.196, 0.5]),
        // the columns the plates stand in
        "panel_dark.tga" => ([0.24, 0.237, 0.234, 0.3], [0.1, 0.099, 0.098, 0.34]),
        // the plates themselves
        "panel_bevel.tga" | "panel_clean.tga" | "report/competition/CS_light_frame.tga" => {
            ([0.29, 0.287, 0.284, 0.46], [0.15, 0.148, 0.146, 0.56])
        }
        "report/competition/CS_dark_plate.tga" | "report/competition/CS_darker_plate.tga" => {
            ([0.27, 0.267, 0.264, 0.4], [0.15, 0.148, 0.146, 0.44])
        }
        "panel_bevel_highlighted.tga" => ([0.33, 0.326, 0.32, 0.5], [0.18, 0.177, 0.174, 0.58]),
        "panel_button.tga" => ([0.4, 0.396, 0.392, 0.58], [0.24, 0.237, 0.234, 0.62]),
        // the field under a train's buttons, and the lines between the rows
        "panel_color.tga" => ([0.72, 0.72, 0.72, 0.8], [0.52, 0.52, 0.52, 0.8]),
        "report_separator.tga" | "report_separator_thin.tga" => ([0.8, 0.795, 0.79, 0.55], [0.6, 0.595, 0.59, 0.5]),
        // frames, tabs and the title's plate: steel
        _ => ([0.56, 0.555, 0.55, 0.92], [0.38, 0.376, 0.372, 0.92]),
    };
    times(tint, mixed(day, dark, night))
}

/// Buttons, scroll bars and pointers: the silver of the original, not as bright. Their letters stay dark.
pub fn steel(tint: Color) -> Color {
    NIGHT.get().map_or(tint, |n| times(tint, mixed([0.76, 0.757, 0.754, 1.0], [0.58, 0.577, 0.574, 1.0], n)))
}

/// The brushed metal and the shine on the plates: a breath of them.
pub fn brush(tint: Color) -> Color {
    NIGHT.get().map_or(tint, |n| times(tint, mixed([0.8, 0.8, 0.8, 0.16], [0.5, 0.5, 0.5, 0.12], n)))
}

/// Dark letters on silver, as on the buttons.
pub fn plain<T>(draw: impl FnOnce() -> T) -> T {
    let was = NIGHT.replace(None);
    let out = draw();
    NIGHT.set(was);
    out
}

/// The strip of picture at the head of a page: calmer.
pub fn head(tint: Color) -> Color {
    NIGHT.get().map_or(tint, |n| times(tint, mixed([1.0, 1.0, 1.0, 0.95], [0.72, 0.72, 0.72, 0.95], n)))
}

/// White paper: a veil that keeps the map from the letters.
pub fn paper(c: Color) -> Color {
    let light = (c.r + c.g + c.b) / 3.0;
    NIGHT.get().map_or(c, |n| {
        if light > 0.98 { mixed([0.075, 0.074, 0.073, 0.44], [0.03, 0.03, 0.029, 0.46], n) } else { Color::new(1.0, 1.0, 1.0, 0.035) }
    })
}

/// A small sign that lies on a picture.
pub fn sign(c: Color) -> Color {
    NIGHT.get().map_or(c, |_| Color::new(0.11, 0.108, 0.1, 1.0))
}

/// Letters: the dark ones light, a little less so at night.
pub fn ink(c: Color) -> Color {
    let Some(night) = NIGHT.get() else { return c };
    let light = 0.3 * c.r + 0.59 * c.g + 0.11 * c.b;
    if c.r.max(c.g).max(c.b) < 0.2 {
        let v = 0.95 - 0.04 * night;
        return Color::new(v, v, v * 0.985, c.a);
    }
    // the colour of a railroad, bright enough on dark
    let k = ((0.64 - light) / (1.0 - light)).max(0.0);
    Color::new(c.r + (1.0 - c.r) * k, c.g + (1.0 - c.g) * k, c.b + (1.0 - c.b) * k, c.a)
}

/// What lies under the letters: light no more.
pub fn shade(c: Color) -> Color {
    if on() { Color::new(0.0, 0.0, 0.0, 0.8 * c.a) } else { c }
}

/// The chosen row: `lighter` than the others, with a bright edge and a bar at its left. Nothing on the light pages,
/// whose own pictures show it.
pub fn mark(r: Rect, lighter: f32) {
    if on() {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 0.97, 0.9, lighter));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.95, 0.9, 0.78, 0.55));
        draw_rectangle(r.x, r.y, 4.0, r.h, Color::new(0.97, 0.88, 0.66, 0.95));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glass_is_as_clear_at_night_and_a_little_darker() {
        let at = |night| {
            set(Some(night));
            let all = (metal("panel_bevel.tga", WHITE), paper(WHITE));
            set(None);
            all
        };
        let (day, night) = (at(0.0), at(1.0));
        assert_eq!((day.0.a, day.1.a), (night.0.a, night.1.a));
        assert!(night.0.r < day.0.r && night.0.r > 0.8 * day.0.r);
        assert_eq!(metal("panel_bevel.tga", WHITE), WHITE);
    }
}
