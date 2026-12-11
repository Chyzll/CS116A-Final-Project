use glam::{Vec2, Vec4};

use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{LocalHit, Shape, ShapeData, Transform};

/// A unit sphere at the origin in object space; its transform places, sizes and squashes it.
pub struct Sphere {
    pub data: ShapeData,
}

impl Sphere {
    pub fn with_transform(transform: Transform, material: Material) -> Self {
        Self {
            data: ShapeData { transform, material },
        }
    }
}

impl Shape for Sphere {
    fn data(&self) -> &ShapeData {
        &self.data
    }

    /// Solve |origin + distance * direction|^2 = 1, written as the quadratic
    /// a_term * distance^2 + 2 * half_b_term * distance + c_term = 0.
    fn local_surface(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let origin = *ray.get_origin();
        let direction = *ray.get_direction();
        let a_term = direction.length_squared();
        if a_term <= 0.0 {
            return None;
        }
        let half_b_term = direction.dot(origin);
        let c_term = origin.length_squared() - 1.0;
        let discriminant = half_b_term * half_b_term - a_term * c_term;
        if discriminant < 0.0 {
            return None; // the ray misses
        }
        let root = discriminant.sqrt();
        let mut distance = (-half_b_term - root) / a_term; // near root first
        if distance < t_min || distance > t_max {
            distance = (-half_b_term + root) / a_term; // else the far root
            if distance < t_min || distance > t_max {
                return None;
            }
        }
        // On a unit sphere at the origin, the outward normal is the hit point itself.
        let normal = ray.evaluate(distance).normalize();
        // No UVs: the rock's marble is evaluated at the 3D hit point instead.
        Some(LocalHit { distance, normal, geometric: normal, uv: Vec2::ZERO, tangent: Vec4::ZERO, uv_density: 0.0 })
    }
}
