use crate::{
    material::Settings,
    ray::Ray,
    shape::{Hit, Shape},
};
use glam::Vec3;

pub const RAY_EPSILON: f32 = 0.0001;

pub struct PointLight {
    pub position: Vec3,
    /// RGB light intensity; classic Blinn-Phong without distance attenuation.
    pub intensity: Vec3,
}

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<PointLight>,
    pub ambient: Vec3,
    /// Sky color at the horizon and straight up; misses blend between them.
    pub background: Vec3,
    pub zenith: Vec3,
    pub settings: Settings,
}

impl Scene {
    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>> {
        let mut closest = t_max;
        let mut result = None;
        for shape in &self.shapes {
            if let Some(hit) = shape.hit(ray, t_min, closest) {
                closest = hit.distance;
                result = Some(hit);
            }
        }
        result
    }

    pub fn sky(&self, direction: Vec3) -> Vec3 {
        self.background.lerp(self.zenith, direction.normalize().y.max(0.0).sqrt())
    }

    pub fn is_shadowed(&self, point: Vec3, normal: Vec3, light: &PointLight) -> bool {
        let origin = point + normal * RAY_EPSILON;
        let to_light = light.position - origin;
        let distance = to_light.length();
        if distance <= RAY_EPSILON {
            return false;
        }
        let ray = Ray::new(origin, to_light / distance);
        self.shapes.iter().any(|shape| {
            shape
                .hit(&ray, RAY_EPSILON, distance - RAY_EPSILON)
                .is_some()
        })
    }
}
