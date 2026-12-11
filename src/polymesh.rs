use crate::{
    ray::Ray,
    shape::{Shape, ShapeData},
};
use glam::Vec3;

pub struct Triangle {
    pub vertex: [usize; 3],
    pub normal: [Option<usize>; 3],
}

pub struct PolyMesh {
    pub data: ShapeData,
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
}

// Ray e + t*d against triangle (a, b, c) -> (t, beta, gamma) of the hit.
pub fn hit_triangle(
    a: Vec3, b: Vec3, c: Vec3, e: Vec3, d: Vec3, t_min: f32, t_max: f32,
) -> Option<(f32, f32, f32)> {
    let e1 = b - a; // the two edge vectors
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p); // determinant of the 3x3 system
    if det.abs() < 1e-8 { return None; } // ray parallel to the plane
    let inv = 1.0 / det;
    let s = e - a;
    let beta = s.dot(p) * inv; // Cramer's rule, one unknown at a time
    if beta < 0.0 || beta > 1.0 { return None; }
    let q = s.cross(e1);
    let gamma = d.dot(q) * inv;
    if gamma < 0.0 || beta + gamma > 1.0 { return None; }
    let t = e2.dot(q) * inv;
    if t < t_min || t > t_max { return None; }
    Some((t, beta, gamma))
}

impl Triangle {
    fn hit(&self, mesh: &PolyMesh, ray: &Ray, min: f32, max: f32) -> Option<(f32, Vec3)> {
        let [a, b, c] = self.vertex.map(|i| mesh.vertices[i]);
        let (t, beta, gamma) = hit_triangle(
            a, b, c, *ray.get_origin(), *ray.get_direction(), min, max,
        )?;
        if !t.is_finite() { return None; }

        let flat = (b - a).cross(c - a).normalize();
        let [na, nb, nc] = self.normal.map(|i| i.map_or(flat, |j| mesh.normals[j]));
        let normal = na * (1.0 - beta - gamma) + nb * beta + nc * gamma;
        Some((t, normal.try_normalize().unwrap_or(flat)))
    }
}

impl Shape for PolyMesh {
    fn data(&self) -> &ShapeData {
        &self.data
    }

    fn local_hit(&self, ray: &Ray, min: f32, max: f32) -> Option<(f32, Vec3)> {
        let mut closest = max;
        let mut result = None;
        for triangle in &self.triangles {
            if let Some(hit) = triangle.hit(self, ray, min, closest) {
                closest = hit.0;
                result = Some(hit);
            }
        }
        result
    }
}
