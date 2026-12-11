use glam::Vec3;

use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{Shape, ShapeData, Transform};

pub struct Plane {
    pub data: ShapeData,
}

impl Plane {
    pub fn new(transform: Transform, material: Material) -> Self {
        let data = ShapeData { transform, material };
        Self {data}
    }
}

impl Shape for Plane {
    fn data(&self) -> &ShapeData {
        &self.data
    }

    fn local_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, Vec3)> {
        let d = *ray.get_direction();
        if d.y.abs() <= 1e-7 * d.length() {
            return None;
        }
        let t = -ray.get_origin().y / d.y;
        if !t.is_finite() || t < t_min || t > t_max {
            return None;
        }
        Some((t, Vec3::Y))
    }
}
