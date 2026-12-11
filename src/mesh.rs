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

pub struct TriangleMesh {
    pub data: ShapeData,
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    triangles: Vec<[u32; 3]>,
}

impl TriangleMesh {
    pub fn new(mut mesh: MeshData) -> Self {
        let positions = &mesh.positions;
        mesh.triangles.retain(|tri| {
            let [a, b, c] = tri.map(|i| positions[i as usize]);
            face_normal(a, b, c).length_squared() > 1e-20
        });
        Self {
            data: ShapeData {transform: Transform::identity(), material: mesh.material},
            positions: mesh.positions,
            normals: mesh.normals,
            uvs: mesh.uvs,
            triangles: mesh.triangles,
        }
    }

    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    fn corners(&self, triangle: usize) -> [Vec3; 3] {
        self.triangles[triangle].map(|i| self.positions[i as usize])
    }

    fn surface(&self, triangle: usize, t: f32, beta: f32, gamma: f32) -> LocalHit {
        let index = self.triangles[triangle].map(|i| i as usize);
        let weight = [1.0 - beta - gamma, beta, gamma];
        let [a, b, c] = self.corners(triangle);
        let area = face_normal(a, b, c);
        let geometric = area.normalize();
        let normal = if self.normals.is_empty() {
            geometric
        } else {
            (0..3).map(|k| self.normals[index[k]] * weight[k]).sum::<Vec3>().try_normalize().unwrap_or(geometric)
        };
        let (uv, uv_density) = if self.uvs.is_empty() {
            (Vec2::ZERO, 0.0)
        } else {
            let (u0, u1, u2) = index.map(|i| self.uvs[i]);
            let uv = u0 * weight[0] + u1 * weight[1] + u2 * weight[2];
            let uv_area = (u1 - u0).perp_dot(u2 - u0).abs();
            (uv, uv_area / area.length())
        };
        LocalHit {
            t,
            normal,
            geometric,
            uv,
            tangent: Vec4::ZERO, // TODO: compute tangent
            uv_density,
        }
    }
}

impl Shape for TriangleMesh {
    fn data(&self) -> &ShapeData {
        &self.data
    }

    fn local_hit(&self, ray: &Ray, t_min:f32) -> Option<(f32, Vec3)> {
        self.local_surface(ray, t_min, t_max).map(|s| (s.t, s.normal))
    }

    fn local_surface(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let (e, d) = (*ray.get_origin(), *ray.get_direction());
        let mut closest = t_max;
        let mut best = None;
        for i in 0..self.triangles.len() {
            let [a, b, c] = self.corners(i);
            if let Some((t, beta, gamma)) = hit_triangle(a, b, c, e, d, t_min, closest) {
                closest = t;
                best = Some((i, t, beta, gamma));
            }
        }
        let (triangle, t, beta, gamma) = best?;
        Some(self.surface(triangle, t, beta, gamma))
    }
}

#[cfg(test)] 
mod tests { 
    use super::*; 

    /// A unit quad in the XY plane facing +Z, with the image upright: v = 0 at the top (+Y). 
    fn quad() -> MeshData {
        MeshData {
        positions: vec![Vec3::new(0., 0., 0.), Vec3::new(1., 0., 0.),
        Vec3::new(1., 1., 0.), Vec3::new(0., 1., 0.)],
        normals: vec![Vec3::Z; 4],
        uvs: vec![Vec2::new(0., 1.), Vec2::new(1., 1.), Vec2::new(1.,0.), Vec2::new(0., 0.)],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        material: Material::lambert(Vec3::ONE),
    }

    }
    #[test]
    fn hit_reports_uv_and_density() {
        let mesh = TriangleMesh::new(quad());
        let ray = Ray::new(Vec3::new(0.25, 0.75, 1.0), -Vec3::Z);
        let s = mesh.local_surface(&ray, 0.0, 10.0).unwrap();
        assert!((s.t - 1.0).abs() < 1e-6);
        assert!(s.uv.abs_diff_eq(Vec2::new(0.25, 0.25), 1e-6));
        assert!((s.uv_density - 1.0).abs() < 1e-6);
    }
}