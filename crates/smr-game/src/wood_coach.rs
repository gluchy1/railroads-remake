//! The American coach of wood of 1860 to 1900: close rows of tall windows with round heads and coloured
//! glass at their top, an open platform with a railing and steps at each end. See `wood_car`.
use crate::bake::shapes::{block, grab, plate, rods, wall, wheel};
use crate::bake::stuff::{GRIME, NOISE, ramp};
use crate::bake::{Area, Built, Canvas, Plan, Share, alike, around, bake, cover, mark};
use crate::car_glass::Sheet;
use crate::raise::Raise;
use crate::riders::{Light, Pose, Who, mix, rider, seat};
use crate::wagon_model::Mesh;
use crate::wood_car::*;
use macroquad::math::{Vec3, vec3};

const WINDOW: [f32; 2] = [5.4, 9.4];
const WINDOW_Z: f32 = 27.95;
/// From window to window.
const PITCH: f32 = 8.2;
/// The board for letters under the roof starts at the heads of the windows.
const LETTERS: f32 = 33.05;
/// The sash one sees around the glass.
const SASH: f32 = 0.4;

struct Coach {
    car: Wood,
    windows: Vec<f32>,
}

fn row(count: i32, step: f32) -> Vec<f32> {
    (0..count).map(|i| (i as f32 - (count - 1) as f32 * 0.5) * step).collect()
}

impl Coach {
    fn new(length: f32, raise: Raise) -> Self {
        let mut car = Wood::new(length, 11.0, raise);
        let windows = row(((2.0 * (car.body - 5.2) / PITCH) as i32).max(2), PITCH);
        car.lights = row(((2.0 * (car.body - 5.0) / 16.4) as i32).max(2), 16.4);
        car.vents = if length > 118.0 { vec![-36.0, 0.0, 36.0] } else { vec![-16.4, 0.0, 16.4] };
        car.stove = 6.5 - car.body;
        Self { car, windows }
    }

    fn window(&self, x: f32) -> Area {
        around(x, self.car.z(WINDOW_Z), WINDOW[0] + 2.0 * SASH, WINDOW[1] + 2.0 * SASH)
    }
}

fn shell(k: &Coach) -> Mesh {
    let mut mesh = Mesh::default();
    let (m, c) = (&mut mesh, &k.car);
    let eave = c.z(EAVE_Z);
    block(m, vec3(0.0, 0.0, (FOOT + eave) * 0.5), vec3(c.body * 2.0, (SIDE - DEEP) * 2.0 + 0.1, eave - FOOT), mark(END));
    let holes: Vec<Area> = k.windows.iter().map(|&x| k.window(x)).collect();
    for s in [-1.0, 1.0] {
        wall(m, s, [SIDE, DEEP], [[-c.body, c.body], [FOOT, eave]], &holes, mark(WALL), mark(LEAF));
        for [[x0, x1], [z0, z1]] in &holes {
            let at = vec3((x0 + x1) * 0.5, s * (SIDE - DEEP - 0.1), (z0 + z1) * 0.5);
            block(m, at, vec3(x1 - x0 + 0.2, 0.4, z1 - z0 + 0.2), alike(LEAF));
            arch(m, s, [at.x, *z0, *z1], (x1 - x0) * 0.5, 1.5, [0.62, 0.8], alike(TRIM));
        }
        belt(m, c, s, [-c.body - 0.35, c.body + 0.35], BELT, mark(TRIM));
        let z = c.z(LETTERS);
        block(m, vec3(0.0, s * (SIDE - 0.1), (z + eave) * 0.5), vec3(c.body * 2.0, 0.5, eave - z), mark(FASCIA));
    }
    roof(m, c);
    frame(m, c);
    end_door(m, c);
    platforms(m, c);
    mesh
}

fn platforms(m: &mut Mesh, c: &Wood) {
    let mid = (c.body + c.deck) * 0.5;
    for s in [-1.0, 1.0] {
        block(m, vec3(s * (mid + 0.3), 0.0, 12.9), vec3(c.deck - c.body + 0.8, 23.8, 0.8), mark(DECK));
        for t in [-1.0, 1.0] {
            let at = |x: f32, y: f32, z: f32| vec3(s * x, s * t * y, z);
            // steps of boards between iron cheeks
            for x in [c.body + 0.5, c.deck - 1.7] {
                let side = [at(x, 11.4, 13.2), at(x, 15.2, 13.2), at(x, 18.3, 6.2), at(x, 18.3, 4.9), at(x, 15.6, 4.9), at(x, 11.4, 10.6)];
                plate(m, &side, Vec3::X * s * 0.35, alike(STEP), alike(STEP));
            }
            let (x, wide) = ((c.body + c.deck) * 0.5 - 0.4, c.deck - c.body - 2.0);
            for (y, z) in [(14.1, 10.5), (15.6, 8.0), (17.1, 5.5)] {
                block(m, at(x, y, z), vec3(wide, 2.7, 0.45), alike(STEP));
                block(m, at(x, y - 1.3, z + 1.2), vec3(wide, 0.2, 2.2), alike(STEP));
            }
            // the railing: bent pipes with posts between
            let x = c.deck - 0.5;
            let loop_ = [at(x, 4.4, 13.0), at(x, 4.4, 21.5), at(x, 5.3, 22.4), at(x, 14.5, 22.4), at(x, 15.4, 21.5), at(x, 15.4, 13.0)];
            rods(m, &loop_, 0.23, alike(RAIL));
            for y in [7.2, 9.9, 12.6] {
                rods(m, &[at(x, y, 13.0), at(x, y, 22.3)], 0.14, alike(RAIL));
            }
            rods(m, &[at(x, 4.4, 15.0), at(x, 15.4, 15.0)], 0.14, alike(RAIL));
            // what one holds on to when climbing up
            let x = c.body;
            let hold = [
                at(x + 0.1, 15.9, c.z(23.4)),
                at(x + 1.0, 16.1, c.z(23.2)),
                at(x + 1.1, 17.0, 21.0),
                at(x + 1.1, 17.1, 14.6),
                at(x, 17.0, 13.9),
            ];
            rods(m, &hold, 0.2, alike(RAIL));
            grab(m, vec3(s * (c.body - 2.2), s * t * SIDE, 18.4), Vec3::Z, Vec3::Y * s * t, [7.4, 0.9], 0.18, alike(RAIL));
        }
    }
    // the wheel of the hand brake
    let x = c.deck - 1.7;
    rods(m, &[vec3(x, 7.6, 12.9), vec3(x, 7.6, 25.4)], 0.3, alike(RAIL));
    wheel(m, vec3(x, 7.6, 25.4), Vec3::Z, 2.2, alike(RAIL));
}

const GLASS: Sheet = Sheet {
    size: [1024, 256],
    panes: &[
        [0.0, 0.0, 81.0, 141.0],
        [85.0, 0.0, 81.0, 141.0],
        [170.0, 0.0, 81.0, 141.0],
        [255.0, 0.0, 81.0, 141.0],
        [340.0, 0.0, 81.0, 141.0],
        [425.0, 0.0, 81.0, 141.0],
        [510.0, 0.0, 81.0, 141.0],
        [595.0, 0.0, 81.0, 141.0],
        [680.0, 0.0, 81.0, 141.0],
        [765.0, 0.0, 81.0, 141.0],
        [850.0, 0.0, 81.0, 141.0],
        [935.0, 0.0, 81.0, 141.0],
        // the door, and the small ones under the roof
        [0.0, 146.0, 60.0, 109.0],
        [64.0, 146.0, 620.0, 109.0],
    ],
};
const DOOR: usize = 12;
const LIGHTS: usize = 13;

fn glass(k: &Coach) -> Mesh {
    let mut m = Mesh::default();
    let c = &k.car;
    for (i, &x) in k.windows.iter().enumerate() {
        // others sit at the other side
        for (s, pane) in [(-1.0, i * 5 % 12), (1.0, (i * 5 + 7) % 12)] {
            GLASS.side(&mut m, s, [x, SIDE - DEEP + 0.14, c.z(WINDOW_Z)], WINDOW, pane);
        }
    }
    lights(&mut m, c, &GLASS, LIGHTS);
    GLASS.ends(&mut m, c.body + 0.12, c.z(28.2), [4.4, 8.0], DOOR);
    m
}

/// A coach of this length between the couplings: itself and its glass, and the pictures of the glass, dark
/// and lit.
pub fn build(length: f32, raise: Raise) -> Built {
    let k = Coach::new(length, raise);
    let mut shell = shell(&k);
    let plan = Plan { size: [2048, 1024], share: Share::Turned, most: 14.0, fine: &fine, also: &[&k.car.wheels()], loose: 1 };
    let baked = bake(&mut [&mut shell], &plan, |p| coat(p, &k));
    Built { meshes: vec![shell, glass(&k)], baked, more: GLASS.pictures(view) }
}

fn coat(p: &mut Canvas, k: &Coach) {
    let c = &k.car;
    paint(p, c);
    let w = p.lay(&[WALL]);
    let [low, _] = BELT.map(|z| c.z(z));
    for &x in &k.windows {
        // dirt runs down from the sills over the moulding
        p.runs(&w, [[x - 3.4, x + 3.4], [low - 6.0, low]], GRIME, 0.3, x * 0.37);
    }
    // the shade under the moulding
    p.over(&w, [[-c.body, c.body], [low - 1.0, low]], |d, _, _, b| d.light(1.0 - 0.2 * ramp(b, low - 1.0, low)));
    // thin lines along the lower boards, with a turn in each corner
    let to = c.body - 2.6;
    let frame = [[-to, to], [15.0, low - 1.6]];
    p.over(&w, frame.map(|r| [r[0] - 0.4, r[1] + 0.4]), |d, _, a, b| {
        let (dx, dy) = (frame[0][1] - a.abs(), (b - frame[1][0]).min(frame[1][1] - b));
        let corner = 1.5 - (dx - 0.0).hypot(dy);
        let off = if dx < 1.5 && dy < 1.5 { corner.abs() } else { dx.min(dy).abs() };
        let worn = 0.45 + 0.45 * ramp(NOISE.rough(a * 0.5, b * 0.7), 0.3, 0.55);
        d.mix_second(ramp(off, 0.16, 0.05) * worn);
    });
    for x in [-c.body + 6.5, c.body - 11.6] {
        p.write_by(&w, [x, 17.2], 2.1, 1.0, "446", |d, much| d.mix_second(much));
    }
    let f = p.lay(&[FASCIA]);
    for z in [34.55, 36.0] {
        let line = [[-c.body, c.body], [c.z(z) - 0.09, c.z(z) + 0.09]];
        p.over(&f, line, |d, _, a, b| {
            d.mix_second(cover(line, a, b, 0.1) * (0.5 + 0.4 * ramp(NOISE.rough(a * 0.5, b), 0.3, 0.55)));
        });
    }
}

/// The seats in each window: where a head is, which way it looks, and who sits there: how high, how big
/// and what is on the head.
type Seat = (f32, f32, Option<(f32, f32, Who)>);
const SEATS: [&[Seat]; 12] = [
    &[(0.5, 1.0, Some((0.52, 1.0, Who::Bowler)))],
    &[(0.52, -1.0, Some((0.55, 0.95, Who::Bun)))],
    &[(0.46, 1.0, Some((0.54, 1.02, Who::Tall)))],
    &[(0.55, 1.0, None)],
    &[(0.24, 1.0, Some((0.66, 0.76, Who::Cap))), (0.72, -1.0, Some((0.56, 0.94, Who::Bonnet)))],
    &[(0.5, -1.0, Some((0.53, 1.0, Who::Bare)))],
    &[(0.45, 1.0, Some((0.55, 0.94, Who::Bonnet)))],
    &[(0.54, -1.0, Some((0.53, 1.0, Who::Bowler)))],
    &[(0.48, 1.0, Some((0.56, 0.95, Who::Bun)))],
    &[(0.55, -1.0, Some((0.53, 1.04, Who::Bare)))],
    &[(0.45, -1.0, None)],
    &[(0.48, -1.0, Some((0.62, 0.8, Who::Cap)))],
];

/// What one sees in a window at `a` to the right and `b` down.
fn view(k: usize, a: f32, b: f32, full: bool) -> Light {
    match k {
        LIGHTS => return deck_light(a, b, full),
        DOOR => return through_door(a, b, full),
        _ => {}
    }
    const SOFT: f32 = 0.014;
    let wide = WINDOW[0] / WINDOW[1];
    let own = |n: usize| NOISE.pick(k * 3 + 1, n);
    let shape = |x: f32, y: f32, w: f32, h: f32, r: f32| {
        let (dx, dy) = (((a - x).abs() - w) * wide + r, (b - y).abs() - h + r);
        ramp(dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r, SOFT, -SOFT)
    };
    // varnished walls in the light of oil lamps
    let mut c = if full {
        let glow = (1.0 - ((a - 0.5) * 0.7).hypot((b - 0.3) * 0.9)).clamp(0.0, 1.0);
        mix([170.0, 112.0, 54.0], [255.0, 222.0, 146.0], glow * 1.1)
    } else {
        [25.0, 27.0, 27.0].map(|v| v * (1.3 - 0.6 * b))
    };
    let dark: Light = if full { [66.0, 38.0, 22.0] } else { [13.0, 13.0, 13.0] };
    // a window of the other side with the evening or the day in it
    let far = shape(0.2 + 0.6 * own(5), 0.5, 0.3, 0.17, 0.02);
    c = mix(c, if full { [142.0, 122.0, 92.0] } else { [84.0, 95.0, 96.0] }, far * if full { 0.35 } else { 0.6 });
    // a lamp with its shade here and there
    if full && k % 3 == 1 {
        let x = 0.3 + 0.4 * own(8);
        c = mix(c, [255.0, 244.0, 204.0], ramp(((a - x) * wide).hypot(b - 0.26), 0.13, 0.03));
        c = mix(c, dark, shape(x, 0.215, 0.12, 0.012, 0.008) * 0.8);
    }
    for (i, &(x, way, who)) in SEATS[k].iter().enumerate() {
        let at = |y: f32, size: f32| [(a - x) * wide / (0.112 * size) * way, (b - y) / (0.112 * size)];
        c = seat(c, at(0.54, 1.0), 1.9, if full { [118.0, 48.0, 34.0] } else { [38.0, 24.0, 22.0] });
        if let Some((y, size, who)) = who.filter(|_| full) {
            c = rider(c, at(y, size), who, (k * 2 + i) % 6, Pose::Sits);
        }
    }
    // a blind of cloth, lower in some
    let foot = [0.0, 0.3, 0.0, 0.5, 0.0, 0.0, 0.36, 0.0, 0.27, 0.0, 0.44, 0.0][k];
    if foot > 0.0 {
        let cloth = if full { [206.0, 152.0, 82.0] } else { [84.0, 72.0, 50.0] };
        let fold = 0.94 + 0.06 * (a * 60.0).sin();
        c = mix(c, cloth.map(|v| v * fold), ramp(b, foot + SOFT, foot - SOFT) * 0.92);
        c = mix(c, dark, ramp((b - foot).abs(), 0.012, 0.004) * 0.8);
    }
    // the shade of the frame, the bar where the two sashes meet
    let edge = (a.min(1.0 - a) * wide).min(b).min(1.0 - b);
    c = c.map(|v| v * (0.6 + 0.4 * ramp(edge, 0.0, 0.05)));
    let wood = if full { [104.0, 62.0, 32.0] } else { [70.0, 45.0, 27.0] };
    c = mix(c, wood, ramp((b - 0.56).abs(), 0.022, 0.012));
    // coloured glass in the head, set in lead
    const HEAD: f32 = 0.2;
    if b < HEAD + 0.02 {
        let bar = (a * 6.0).fract() - 0.5;
        let round = ((bar.abs() * 2.0).powi(2) * 0.055 + 0.045 - b).abs();
        let lead = ramp(bar.abs(), 0.44, 0.47).max(ramp(round, 0.012, 0.004));
        let tint: Light = match ((a * 6.0) as usize + k) % 3 {
            _ if b < (bar.abs() * 2.0).powi(2) * 0.055 + 0.045 => [206.0, 150.0, 82.0],
            0 => [158.0, 160.0, 108.0],
            1 => [206.0, 184.0, 132.0],
            _ => [178.0, 168.0, 120.0],
        };
        let tint = if full { tint.map(|v| v * 1.1) } else { tint.map(|v| 16.0 + v * 0.27) };
        c = mix(mix(tint, dark, lead * 0.75), wood, ramp((b - HEAD).abs(), 0.022, 0.012));
    }
    sky(c, a, b, full)
}

fn through_door(a: f32, b: f32, full: bool) -> Light {
    let c = if full {
        mix([150.0, 98.0, 48.0], [252.0, 214.0, 140.0], 1.1 - (a - 0.5).hypot((b - 0.3) * 1.2))
    } else {
        [24.0, 27.0, 28.0].map(|v| v * (1.3 - 0.6 * b))
    };
    let edge = (a.min(1.0 - a) * 0.55).min(b).min(1.0 - b);
    sky(c.map(|v| v * (0.55 + 0.45 * ramp(edge, 0.0, 0.05))), a, b, full)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::shapes::closed;
    use crate::raise::Raise;

    #[test]
    fn it_is_closed_and_keeps_to_its_size() {
        let low = Raise { repeat: [21.03, 0.0], band: ([35.6, 35.95], 0.0), roof: ([36.95, 40.4], 0.0) };
        let high = Raise { repeat: [21.03, 2.2], band: ([35.6, 35.95], 0.9), roof: ([36.95, 40.4], 1.0) };
        for (length, raise, most) in [(82.4, low, 3500), (98.0, high, 3900), (139.5, high, 5000)] {
            let k = Coach::new(length, raise);
            let m = shell(&k);
            assert_eq!(closed(&m), Ok(()), "{length}");
            let reach = |k: usize| m.positions.iter().map(|p| p[k].abs()).fold(0.0, f32::max);
            assert!((reach(0) - length * 0.5).abs() < 0.01 && reach(1) < 19.4 && reach(2) < 49.5 + raise.by());
            assert!(m.positions.iter().all(|p| p[2] > 4.5));
            let drawn: usize = build(length, raise).meshes.iter().map(|m| m.triangles.len()).sum();
            assert!(drawn < most, "{length}: {drawn} triangles");
        }
    }
}
