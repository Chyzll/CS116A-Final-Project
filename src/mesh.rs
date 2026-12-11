use glam::{Mat3, Mat4, Vec2, Vec3, Vec4};

use crate::{
    material::Material, 
    ray::Ray,
    polymesh::PolyMesh,
    shape::{LocalHit, Shape, ShapeData, Transform},
};

pub struct MeshData {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub triangles: Vec<[u32; 3]>,
    pub material: Material,
}

impl MeshData {
    pub fn transform(&mut self, m: Mat4) {
        let linear = Mat3::from_mat4(m);
        let normal_matrix = linear.inverse().transpose();
        for position in &mut self.positions {
            *position = m.transform_point3(*position);
        }
        for normal in &mut self.normals {
            *normal = (normal_matrix * *normal).normalize_or_zero();
        }
    }
}

fn face_normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    (b - a).cross(c - a)
}