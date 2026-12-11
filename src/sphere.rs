use glam::{Quat, Vec3};

use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{Shape, ShapeData, Transform};

pub struct Sphere {
    pub data: ShapeData,
    //pub center: Vec3,
    //pub radius: f32,
    //pub material: Material,
}

impl Sphere { // center c, radius r
    pub fn new(center: Vec3, radius: f32, material: Material) -> Self {
        assert!(radius > 0.0);
        Self::with_transform(
            Transform::new(center, Quat::IDENTITY, Vec3::splat(radius)),
            material,
        )
    }

    pub fn with_transform(transform: Transform, material: Material) -> Self {
        Self {
            data: ShapeData {transform, material},
        }
    }

    /*
    pub fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let ec = e - self.center;

        let a = d.dot(d); // A
        let b = 2.0 * d.dot(ec); // B
        let c = ec.dot(ec) - self.radius * self.radius; // C

        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 { return None; } // ray misses
        let sq = discriminant.sqrt();

        let mut t = (-b - sq) / (2.0 * a); // near root first
        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a); // else the far root
            if t < t_min || t > t_max { return None; } // return none if both roots are out of bounds
        }
        let p = e + t * d;
        Some(Hit { distance: t, point: p, normal: (p - self.center) / self.radius })
    }
    */
}

impl Shape for Sphere {
    fn data(&self) -> &ShapeData {
        &self.data
    }

    fn local_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, Vec3)> {
        let e = *ray.get_origin();
        let d = *ray.get_direction();
        let a = d.length_squared();
        if a <= 0.0 {
            return None;
        }
        let half_b = d.dot(e);
        let c = e.length_squared() - 1.0;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let root = discriminant.sqrt();
        let mut t = (-half_b - root) / a;
        if t < t_min || t > t_max {
            t = (-half_b + root) / a;
            if t < t_min || t > t_max {
                return None;
            }
        }
        Some((t, ray.evaluate(t).normalize()))
    }
}
