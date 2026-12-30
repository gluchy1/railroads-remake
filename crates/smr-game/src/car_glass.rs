//! The glass of baked cars: one picture with a place for each window, and a face over it for each on the car.
use crate::riders::Light;
use crate::steel::Picture;
use crate::wagon_model::Mesh;
use macroquad::math::{Vec3, vec3};

pub struct Sheet<'a> {
    pub size: [usize; 2],
    /// Places on it: left, top, width and height.
    pub panes: &'a [[f32; 4]],
}

impl Sheet<'_> {
    /// Where a point of a pane lies, `a` to the right and `b` up.
    fn on(&self, k: usize, a: f32, b: f32) -> [f32; 2] {
        let [x, y, w, h] = self.panes[k];
        [(x + 0.5 + a * (w - 1.0)) / self.size[0] as f32, (y + 0.5 + (1.0 - b) * (h - 1.0)) / self.size[1] as f32]
    }

    /// A pane in the side `s` of the car, which reads the same from both sides.
    pub fn side(&self, m: &mut Mesh, s: f32, [x, y, z]: [f32; 3], [w, h]: [f32; 2], k: usize) {
        let points = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(a, b)| vec3(x + a * w, s * y, z + b * h));
        m.face(&points, Vec3::Y * s, |p| self.on(k, 0.5 - s * (p.x - x) / w, (p.z - z) / h + 0.5));
    }

    /// The same in both ends, in the middle.
    pub fn ends(&self, m: &mut Mesh, x: f32, z: f32, [w, h]: [f32; 2], k: usize) {
        for s in [-1.0, 1.0] {
            let points = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(a, b)| vec3(s * x, a * w, z + b * h));
            m.face(&points, Vec3::X * s, |p| self.on(k, 0.5 + s * p.y / w, (p.z - z) / h + 0.5));
        }
    }

    /// The glass of an empty car and that of a full one with its lamps on. `view` says what one sees in a
    /// pane at `a` to the right and `b` down.
    pub fn pictures(&self, view: impl Fn(usize, f32, f32, bool) -> Light) -> Vec<Picture> {
        let [wide, high] = self.size;
        let picture = |full: bool| {
            let mut out = [30, 28, 26, 255].repeat(wide * high);
            for (i, texel) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let (x, y) = ((i % wide) as f32 + 0.5, (i / wide) as f32 + 0.5);
                let inside = |[l, t, w, h]: &[f32; 4]| x > l - 2.0 && x < l + w + 2.0 && y > t - 2.0 && y < t + h + 2.0;
                let Some(k) = self.panes.iter().position(inside) else { continue };
                let [l, t, w, h] = self.panes[k];
                let c = view(k, ((x - l) / w).clamp(0.0, 1.0), ((y - t) / h).clamp(0.0, 1.0), full);
                for (to, c) in texel.iter_mut().zip(c) {
                    *to = c as u8;
                }
            }
            Picture::Packed(crate::dds::pack(wide, high, &out))
        };
        vec![picture(false), picture(true)]
    }
}
