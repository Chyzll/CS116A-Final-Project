use glam::{Mat4, Vec3};
use std::fmt;

pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Ray { 
            origin: origin,
            direction: direction,
        }
    }

    // Evaluate method, calculates the point along the ray at a given parameter t
    pub fn evaluate(&self, t: f32) -> Vec3 {
        self.origin + self.direction * t
    }

    pub fn transform(&self, matrix: &Mat4) -> Ray {
        let transformed_origin = matrix.transform_point3(self.origin);
        let transformed_direction = matrix.transform_vector3(self.direction);
        Ray::new(transformed_origin, transformed_direction)
    }

    // Accessor methods to get the origin and direction of the ray
    pub fn get_origin(&self) -> &Vec3 {
        &self.origin
    }

    pub fn get_direction(&self) -> &Vec3 {
        &self.direction
    }
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Ray(origin: {:?}, direction: {:?})", self.origin, self.direction)
    }
}

// testing
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray_evaluate() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);
        let ray = Ray::new(origin, direction);

        let t = 2.0;
        let expected_point = Vec3::new(9.0, 12.0, 15.0);
        assert_eq!(ray.evaluate(t), expected_point);
    }

    #[test]
    fn test_ray_transform() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);
        let ray = Ray::new(origin, direction);
        let matrix = Mat4::IDENTITY;
        let transformed_ray = ray.transform(&matrix);
        // assertions to verify the transformation
        assert_eq!(transformed_ray.get_origin(), &origin);
        assert_eq!(transformed_ray.get_direction(), &direction);
    }

    #[test]
    fn test_ray_display() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);
        let ray = Ray::new(origin, direction);
        let expected_output = format!("Ray(origin: {:?}, direction: {:?})", origin, direction);
        assert_eq!(format!("{}", ray), expected_output);
    }

    #[test]
    fn test_get_origin() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);
        let ray = Ray::new(origin, direction);
        assert_eq!(ray.get_origin(), &origin);
    }

    #[test]
    fn test_get_direction() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);
        let ray = Ray::new(origin, direction);
        assert_eq!(ray.get_direction(), &direction);
    }
}