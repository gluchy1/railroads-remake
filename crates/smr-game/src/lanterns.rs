//! Lanterns on posts, in the streets of the towns and around their monuments. A gate or a tower has no windows and no
//! lamps on its walls: at night it stands in the light of the lanterns in front of it, as gas ones
//! did at the Brandenburg Gate by the 1850s.

use crate::earthworks::GRAVEL;
use crate::paving::{Plot, away, in_town, inside};
use crate::world::World;
use macroquad::prelude::*;

/// How far from its walls those of a monument stand, how far others, how far from each other these
/// are at least, and how many a town has at most.
const OUT: f32 = 38.0;
const KERB: f32 = 7.5;
const APART: f32 = 105.0;
const MOST: usize = 110;
/// How high their light is, and all of one.
const LIGHT: f32 = 37.0;
const TOP: f32 = 45.0;

/// Where the lanterns of a town stand: before the long sides of its monuments, and along the
/// pavements of its streets, the more the larger the `share` of lit places is. `others`: houses of the towns
/// next to it.
pub fn places(plots: &[Plot], others: &[Plot], monuments: &[usize], share: f32, world: &World) -> Vec<Vec3> {
    let free = |p: &Vec2| {
        let at = world.to_grid(p.to_array()).map(|v| v.round().clamp(0.0, world.grid as f32 - 1.0) as usize);
        let ground = world.material[world.index(at[0], at[1])] != GRAVEL && !world.is_wet_at(p.to_array());
        ground && !plots.iter().chain(others).any(|q| inside(q, *p, 5.0))
    };
    let mut all: Vec<Vec2> = monuments.iter().flat_map(|&k| before(&plots[k])).filter_map(|tries| tries.into_iter().find(&free)).collect();
    for (_, plot) in plots.iter().enumerate().filter(|(n, p)| !monuments.contains(n) && in_town(plots, p)) {
        for k in 0..4 {
            // the same ones every time, also when the town has grown
            let seed = seed(plot, k);
            let [some, along] = [seed >> 22, (seed >> 12) & 1023].map(|v| v as f32 / 1023.0);
            // towards the corners: in the middle is the door
            let along = if along < 0.5 { 0.06 + 0.5 * along } else { 0.44 + 0.5 * along };
            let p = plot[k].lerp(plot[(k + 1) % 4], along) + away(plot, k) * KERB;
            if some < share && all.len() < MOST && all.iter().all(|q| q.distance(p) > APART) && free(&p) {
                all.push(p);
            }
        }
    }
    all.into_iter().map(|p| p.extend(world.surface_at(p.to_array()).0)).collect()
}

/// A number that stays with a house, a different one for each `which`.
pub fn seed(plot: &Plot, which: usize) -> u32 {
    let middle = ((plot[0] + plot[2]) / 2.0).round();
    let mix = |h: u32, v: u32| (h ^ v).wrapping_mul(0x85eb_ca6b).rotate_left(13);
    let n = mix(mix(which as u32 + 1, middle.x as i32 as u32), middle.y as i32 as u32);
    (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d)
}

/// Two places before each long side, each with others further in, should it be taken.
fn before(plot: &Plot) -> Vec<[Vec2; 3]> {
    let long = usize::from(plot[0].distance(plot[1]) < plot[1].distance(plot[2]));
    [long, long + 2]
        .into_iter()
        .flat_map(|k| {
            let at = move |t: f32| plot[k].lerp(plot[(k + 1) % 4], t) + away(plot, k) * OUT;
            [[0.08, 0.2, 0.35].map(at), [0.92, 0.8, 0.65].map(at)]
        })
        .collect()
}

/// Those on a platform are so much higher, above the heads of a crowd and its doors.
pub const TALLER: f32 = 14.0;

/// Half the width of the glass below and above.
const GLASS_HALF: [f32; 2] = [2.2, 3.7];

/// Where the light of a lantern is.
pub fn light(foot: Vec3) -> Vec3 {
    foot + Vec3::Z * LIGHT
}

/// Posts of cast iron, each with a lantern of four panes and a roof, `taller` than those in the streets.
pub fn posts(feet: &[Vec3], taller: f32) -> Option<Mesh> {
    const IRON: [f32; 3] = [0.10, 0.115, 0.105];
    const GLASS: [f32; 3] = [0.56, 0.57, 0.52];
    // the half width at a height, up to the next one, and what that piece is of
    let rings = [(0.0, 2.6), (4.0, 2.2), (5.0, 1.0), (32.0, 0.8), (33.0, GLASS_HALF[0]), (41.0, GLASS_HALF[1]), (41.0, 4.3), (TOP, 0.3)];
    let mut mesh = Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None };
    for foot in feet {
        for (k, pair) in rings.windows(2).enumerate() {
            let c = if k == 4 { GLASS } else { IRON };
            for side in 0..4 {
                let turn = |s: usize| Vec2::from_angle(std::f32::consts::FRAC_PI_2 * (s as f32 + 0.5)) * std::f32::consts::SQRT_2;
                let shade = [1.25, 1.0, 0.7, 0.85][side];
                let color = Color::new(c[0] * shade, c[1] * shade, c[2] * shade, 1.0);
                let first = mesh.vertices.len() as u16;
                for (s, (z, wide)) in [(side, pair[0]), (side + 1, pair[0]), (side + 1, pair[1]), (side, pair[1])] {
                    let z = if z > 5.0 { z + taller } else { z };
                    mesh.vertices.push(Vertex::new2(*foot + (turn(s) * wide).extend(z), Vec2::ZERO, color));
                }
                mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
            }
        }
    }
    (!feet.is_empty()).then_some(mesh)
}

/// Posts that stand close together, to be drawn.
pub struct Group {
    middle: Vec3,
    reach: f32,
    meshes: Vec<Mesh>,
}

impl Group {
    pub fn new(feet: &[Vec3], taller: f32) -> Option<Self> {
        let (low, high) = feet.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| (l.min(*p), h.max(*p)));
        let meshes: Vec<Mesh> = feet.chunks(24).filter_map(|f| posts(f, taller)).collect();
        (!meshes.is_empty()).then(|| Self { middle: (low + high) * 0.5, reach: low.distance(high) * 0.5 + 2.0 * TOP, meshes })
    }

    /// By day as well; `dark`: how much of the night it is.
    pub fn draw(&self, camera: &Camera3D, seen: &crate::frustum::Frustum, dark: f32) {
        // from farther away they are thinner than a dot of the screen
        if camera.position.distance(self.middle) > self.reach + 9000.0 || !seen.sees_sphere(self.middle, self.reach) {
            return;
        }
        for mesh in &self.meshes {
            if dark <= 0.0 {
                draw_mesh(mesh);
                continue;
            }
            let shade = |v: &Vertex| {
                let [r, g, b] = crate::light::at_night([0, 1, 2].map(|k| v.color[k] as f32 / 255.0), dark);
                Vertex { color: Color::new(r, g, b, 1.0).into(), ..*v }
            };
            draw_mesh(&Mesh { vertices: mesh.vertices.iter().map(shade).collect(), indices: mesh.indices.clone(), texture: None });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_stand_before_each_long_side() {
        for turned in [false, true] {
            let mut gate = [vec2(0.0, 0.0), vec2(200.0, 0.0), vec2(200.0, 40.0), vec2(0.0, 40.0)];
            if turned {
                gate.rotate_left(1);
            }
            let all: Vec<Vec2> = before(&gate).into_iter().flatten().collect();
            assert_eq!(all.len(), 12);
            assert!(all.iter().all(|p| (p.y == -OUT || p.y == 40.0 + OUT) && (0.0..200.0).contains(&p.x)), "{all:?}");
            assert!(all.iter().all(|p| !inside(&gate, *p, 6.0)) && inside(&gate, vec2(100.0, 20.0), 0.0));
        }
    }

    #[test]
    fn a_model_without_a_size_is_nowhere() {
        assert!(!inside(&[vec2(5.0, 5.0); 4], vec2(900.0, 0.0), 6.0));
        let house = [vec2(0.0, 0.0), vec2(40.0, 0.0), vec2(40.0, 40.0), vec2(0.0, 40.0)];
        assert!(inside(&house, vec2(44.0, 20.0), 6.0) && !inside(&house, vec2(50.0, 20.0), 6.0));
        assert_eq!(seed(&house, 3), seed(&house.map(|p| p + 0.001), 3));
    }
}
