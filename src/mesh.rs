use glam::{Mat3, Mat4, Vec2, Vec3, Vec4};

use crate::{
    material::Material,
    ray::Ray,
    shape::{LocalHit, Shape, ShapeData, Transform},
    bvh::{Aabb, Bvh},
};

// Indexed triangle data as glTF stores it: one entry per vertex in every attribute list.
pub struct MeshData {
    pub positions: Vec<Vec3>,
    /// Empty = flat shading.
    pub normals: Vec<Vec3>,
    /// Empty = no UVs (no textures).
    pub uvs: Vec<Vec2>,
    pub triangles: Vec<[u32; 3]>,
    pub material: Material,
}

impl MeshData {
    /// Bake a placement into the vertices, so the mesh itself needs no transform.
    pub fn transform(&mut self, matrix: Mat4) {
        let linear = Mat3::from_mat4(matrix);
        let normal_matrix = linear.inverse().transpose();
        for position in &mut self.positions {
            *position = matrix.transform_point3(*position);
        }
        for normal in &mut self.normals {
            *normal = (normal_matrix * *normal).normalize_or_zero();
        }
    }
}

// Ray origin + distance * direction against triangle (corner0, corner1, corner2), solved
// with Cramer's rule -> (distance, beta, gamma) of the hit. From my Stage 3 mesh code.
fn hit_triangle(
    corner0: Vec3,
    corner1: Vec3,
    corner2: Vec3,
    origin: Vec3,
    direction: Vec3,
    t_min: f32,
    t_max: f32,
) -> Option<(f32, f32, f32)> {
    let edge1 = corner1 - corner0; // the two edge vectors
    let edge2 = corner2 - corner0;
    let direction_cross_edge2 = direction.cross(edge2);
    let determinant = edge1.dot(direction_cross_edge2); // determinant of the 3x3 system
    if determinant.abs() < 1e-8 {
        return None; // ray parallel to the plane
    }
    let inverse_determinant = 1.0 / determinant;
    let origin_offset = origin - corner0;
    let beta = origin_offset.dot(direction_cross_edge2) * inverse_determinant; // one unknown at a time
    if beta < 0.0 || beta > 1.0 {
        return None;
    }
    let offset_cross_edge1 = origin_offset.cross(edge1);
    let gamma = direction.dot(offset_cross_edge1) * inverse_determinant;
    if gamma < 0.0 || beta + gamma > 1.0 {
        return None;
    }
    let distance = edge2.dot(offset_cross_edge1) * inverse_determinant;
    if distance < t_min || distance > t_max {
        return None;
    }
    Some((distance, beta, gamma))
}

// Unnormalized: its length is twice the triangle's area.
fn face_normal(corner0: Vec3, corner1: Vec3, corner2: Vec3) -> Vec3 {
    (corner1 - corner0).cross(corner2 - corner0)
}

// A triangle mesh with per-vertex normals and UVs, accelerated using the BVH
pub struct TriangleMesh {
    pub data: ShapeData,
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    triangles: Vec<[u32; 3]>,
    bvh: Bvh,
}

impl TriangleMesh {
    pub fn new(mut mesh: MeshData) -> Self {
        // Degenerate triangles (zero area) have no normal and no UV gradient: drop them.
        let positions = &mesh.positions;
        mesh.triangles.retain(|triangle| {
            let [corner0, corner1, corner2] = triangle.map(|index| positions[index as usize]);
            face_normal(corner0, corner1, corner2).length_squared() > 1e-20
        });

        let boxes: Vec<Aabb> = mesh.triangles.iter().map(|triangle| {triangle.iter().fold(Aabb::EMPTY, |bounds, &index| bounds.grow(mesh.positions[index as usize]))}).collect();

        Self {
            data: ShapeData { transform: Transform::identity(), material: mesh.material },

            bvh: Bvh::build(&boxes),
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
        self.triangles[triangle].map(|index| self.positions[index as usize])
    }

    /// Everything the shader needs at barycentric (beta, gamma) on one triangle.
    fn surface(&self, triangle: usize, distance: f32, beta: f32, gamma: f32) -> LocalHit {
        let vertex = self.triangles[triangle].map(|index| index as usize);
        let weight = [1.0 - beta - gamma, beta, gamma];
        let [corner0, corner1, corner2] = self.corners(triangle);
        let area = face_normal(corner0, corner1, corner2);
        let geometric = area.normalize();
        let normal = if self.normals.is_empty() {
            geometric
        } else {
            (0..3)
                .map(|corner| self.normals[vertex[corner]] * weight[corner])
                .sum::<Vec3>()
                .try_normalize()
                .unwrap_or(geometric)
        };
        let (uv, uv_density) = if self.uvs.is_empty() {
            (Vec2::ZERO, 0.0)
        } else {
            let [uv0, uv1, uv2] = vertex.map(|index| self.uvs[index]);
            let uv = uv0 * weight[0] + uv1 * weight[1] + uv2 * weight[2];
            let uv_area = (uv1 - uv0).perp_dot(uv2 - uv0).abs();
            (uv, uv_area / area.length())
        };
        LocalHit { distance, normal, geometric, uv, tangent: Vec4::ZERO, uv_density }
    }
}

impl Shape for TriangleMesh {
    fn data(&self) -> &ShapeData {
        &self.data
    }

    // The BVH only offers triangles whose boxes the ray enters; each is tested 
    // with hit_triangle, shrinking t_max as hits are found. 
    fn local_surface(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> { 
        let (origin, direction) = (*ray.get_origin(), *ray.get_direction()); 
        let (distance, (triangle, beta, gamma)) = self.bvh.closest(origin, direction, t_min, t_max, |candidate, closest| { 
            let [corner0, corner1, corner2] = self.corners(candidate); 
            let (distance, beta, gamma) = hit_triangle(corner0, corner1, corner2, origin, direction, t_min, closest)?; 
            Some((distance, (candidate, beta, gamma))) 
        })?; 
        Some(self.surface(triangle, distance, beta, gamma)) 
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unit quad in the XY plane facing +Z, with the image upright: v = 0 at the top (+Y).
    fn quad() -> MeshData {
        MeshData {
            positions: vec![Vec3::new(0., 0., 0.), Vec3::new(1., 0., 0.), Vec3::new(1., 1., 0.), Vec3::new(0., 1., 0.)],
            normals: vec![Vec3::Z; 4],
            uvs: vec![Vec2::new(0., 1.), Vec2::new(1., 1.), Vec2::new(1., 0.), Vec2::new(0., 0.)],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            material: Material::lambert(Vec3::ONE),
        }
    }

    #[test]
    fn hit_reports_uv_and_density() {
        let mesh = TriangleMesh::new(quad());
        let ray = Ray::new(Vec3::new(0.25, 0.75, 1.0), -Vec3::Z);
        let surface = mesh.local_surface(&ray, 0.0, 10.0).unwrap();
        assert!((surface.distance - 1.0).abs() < 1e-6);
        assert!(surface.uv.abs_diff_eq(Vec2::new(0.25, 0.25), 1e-6));
        assert!((surface.uv_density - 1.0).abs() < 1e-6);
    }

    #[test]
    fn bvh_matches_brute_force() {
        // A soup of 500 small triangles scattered in a cube, against 300 rays.
        let mut state = 12345u32;
        let mut random = move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as f32 / u32::MAX as f32
        };
        let mut positions = vec![];
        let mut triangles = vec![];
        for triangle in 0..500u32 {
            let center = Vec3::new(random(), random(), random()) * 10.0;
            for _ in 0..3 {
                positions.push(center + Vec3::new(random(), random(), random()) - 0.5);
            }
            triangles.push([3 * triangle, 3 * triangle + 1, 3 * triangle + 2]);
        }
        let mesh = TriangleMesh::new(MeshData {
            positions,
            normals: vec![],
            uvs: vec![],
            triangles,
            material: Material::lambert(Vec3::ONE),
        });
        for _ in 0..300 {
            let origin = Vec3::new(random(), random(), random()) * 14.0 - 2.0;
            let direction = (Vec3::new(random(), random(), random()) * 10.0 - origin).normalize();
            let ray = Ray::new(origin, direction);
            let brute = (0..mesh.triangle_count())
                .filter_map(|triangle| {
                    let [corner0, corner1, corner2] = mesh.corners(triangle);
                    hit_triangle(corner0, corner1, corner2, origin, direction, 1e-4, f32::INFINITY)
                        .map(|(distance, _, _)| distance)
                })
                .fold(f32::INFINITY, f32::min);
            let fast = mesh.local_surface(&ray, 1e-4, f32::INFINITY).map_or(f32::INFINITY, |surface| surface.distance);
            assert_eq!(brute, fast);
        }
    }
}
