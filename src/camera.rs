use glam::Vec3;
use crate::ray::Ray;

pub struct Camera {
    origin: Vec3, // camera's position

    // orthonormal basis (u, v, w in the lecture slides)
    right: Vec3,
    up: Vec3,
    backward: Vec3, // the camera looks down -backward

    viewport_width: f32, // width of the viewport
    viewport_height: f32, // height of the viewport
}

impl Camera {
    // Create a new camera with the given parameters
    // Mostly taken from the slides from lecture 5
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vertical_fov_degrees: f32, aspect_ratio: f32) -> Self {
        let fov_radians = vertical_fov_degrees.to_radians();
        let half_height = (fov_radians * 0.5).tan();
        let viewport_height = 2.0 * half_height;
        let viewport_width = aspect_ratio * viewport_height;

        // orthonormal basis (right-handed; the camera looks down -backward)
        let backward = (eye - target).normalize();
        let right = up.cross(backward).normalize();
        let true_up = backward.cross(right); // already unit length

        Self { origin: eye, right, up: true_up, backward, viewport_width, viewport_height }
    }

    // Angle (radians, small-angle) one pixel subtends, the spread of a primary ray's cone
    pub fn spread_angle(&self, image_height: u32) -> f32 {
        self.viewport_height / image_height as f32
    }

    // Create a ray from the camera through the viewport. `across` and `upward` run from
    // 0 to 1: (0, 0) is the lower-left corner of the viewport and (1, 1) the upper-right.
    pub fn get_ray(&self, across: f32, upward: f32) -> Ray {
        let horizontal = self.right * self.viewport_width; // we take right vector and scale it by the viewport width
        let vertical = self.up * self.viewport_height; // we take up vector and scale it by the viewport height
        let lower_left_corner = self.origin - (horizontal * 0.5) - (vertical * 0.5) - self.backward; // lower left corner of the viewport in world space

        let direction = lower_left_corner + horizontal * across + vertical * upward - self.origin;
        Ray::new(self.origin, direction.normalize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function for comparing Vec3 values with floating point tolerance
    fn vec3_approx_equal(actual: Vec3, expected: Vec3) -> bool {
        (actual - expected).length() < 0.0001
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
