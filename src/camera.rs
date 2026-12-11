use glam::Vec3;
use crate::ray::Ray;

pub struct Camera {
    origin: Vec3, // camera's position

    // orthonormal basis
    u: Vec3, // right vector
    v: Vec3, // up vector
    w: Vec3, // backwards vector

    viewport_width: f32, // width of the viewport
    viewport_height: f32, // height of the viewport
}

impl Camera {
    // Create a new camera with the given parameters
    // Mostly taken from the slides from lecture 5
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vertical_fov_degrees: f32, aspect_ratio: f32) -> Self {
        let theta = vertical_fov_degrees.to_radians();
        let h = (theta * 0.5).tan();
        let viewport_height = 2.0 * h;
        let viewport_width = aspect_ratio * viewport_height;

        // orthonormal basis (right-handed; the camera looks down -w)
        let w = (eye - target).normalize(); // backwards
        let u = up.cross(w).normalize(); // right
        let v = w.cross(u); // true up (already unit length)

        Self {origin: eye, u, v, w, viewport_width, viewport_height}
    }

    // Create a ray from the camera through the viewport at normalized coordinates (s, t)
    pub fn get_ray(&self, s: f32, t: f32) -> Ray {
        let horizontal = self.u * self.viewport_width; // we take right vector and scale it by the viewport width
        let vertical = self.v * self.viewport_height; // we take up vector and scale it by the viewport height
        let lower_left_corner = self.origin - (horizontal * 0.5) - (vertical * 0.5) - self.w; // lower left corner of the viewport in world space

        let direction = lower_left_corner + horizontal * s + vertical * t - self.origin;
        Ray::new(self.origin, direction.normalize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function for comparing Vec3 values with floating point tolerance
    fn vec3_approx_equal(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 0.0001
    }

    #[test]
    fn test_center_ray() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            90.0,
            1.0,
        );

        let ray = camera.get_ray(0.5, 0.5);

        let expected_direction = Vec3::new(0.0, 0.0, -1.0);

        assert!(vec3_approx_equal(
            *ray.get_direction(),
            expected_direction
        ));
    }

    #[test]
    fn test_lower_left_ray() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            90.0,
            1.0,
        );

        let ray = camera.get_ray(0.0, 0.0);

        let expected_direction =
            Vec3::new(-1.0, -1.0, -1.0).normalize();

        assert!(vec3_approx_equal(
            *ray.get_direction(),
            expected_direction
        ));
    }

    #[test]
    fn test_lower_right_ray() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            90.0,
            1.0,
        );

        let ray = camera.get_ray(1.0, 0.0);

        let expected_direction =
            Vec3::new(1.0, -1.0, -1.0).normalize();

        assert!(vec3_approx_equal(
            *ray.get_direction(),
            expected_direction
        ));
    }

    #[test]
    fn test_upper_left_ray() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            90.0,
            1.0,
        );

        let ray = camera.get_ray(0.0, 1.0);

        let expected_direction =
            Vec3::new(-1.0, 1.0, -1.0).normalize();

        assert!(vec3_approx_equal(
            *ray.get_direction(),
            expected_direction
        ));
    }

    #[test]
    fn test_upper_right_ray() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            90.0,
            1.0,
        );

        let ray = camera.get_ray(1.0, 1.0);

        let expected_direction =
            Vec3::new(1.0, 1.0, -1.0).normalize();

        assert!(vec3_approx_equal(
            *ray.get_direction(),
            expected_direction
        ));
    }

    #[test]
    fn test_ray_origin() {
        let eye = Vec3::new(2.0, 3.0, 4.0);

        let camera = Camera::new(
            eye,
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::Y,
            60.0,
            1.0,
        );

        let ray = camera.get_ray(0.5, 0.5);

        assert!(vec3_approx_equal(
            *ray.get_origin(),
            eye
        ));
    }
}