//! What the drawings of cars have in common: a mesh and colours.
use macroquad::math::Vec3;

pub(crate) type Rgb = [u8; 3];

#[derive(Clone, Default)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub triangles: Vec<[u32; 3]>,
}

impl Mesh {
    pub(crate) fn face(&mut self, points: &[Vec3], normal: Vec3, map: impl Fn(Vec3) -> [f32; 2]) {
        let base = self.positions.len() as u32;
        for &p in points {
            self.positions.push(p.to_array());
            self.normals.push(normal.to_array());
            self.uvs.push(map(p));
        }
        let reverse = (points[1] - points[0]).cross(points[2] - points[0]).dot(normal) < 0.;
        for i in base + 1..self.positions.len() as u32 - 1 {
            self.triangles.push(if reverse { [base, i + 1, i] } else { [base, i, i + 1] });
        }
    }
}
