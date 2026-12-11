use glam::Vec3;

use crate::camera::Camera;
use crate::film::Film;
use crate::material::shade_pixel;

use crate::scene::Scene;
use crate::scene::RAY_EPSILON;

pub fn render(camera: &Camera, scene: &Scene, width: u32, height: u32) -> Film {
    let mut film = Film::new(width, height);

    // Loop through every pixel in the image
    const GRID: u32 = 3;
    for y in 0..height { // loop over rows (top to bottom)
        for x in 0..width { // loop over columns (left to right)
            let mut color = Vec3::ZERO;
            for sy in 0..GRID {
                for sx in 0..GRID {
                    let s = (x as f32 + (sx as f32 + 0.5) / GRID as f32) / width as f32;
                    let t = 1.0 - (y as f32 + (sy as f32 + 0.5) / GRID as f32) / height as f32;
                    let ray = camera.get_ray(s, t);
                    color += match scene.hit(&ray, RAY_EPSILON, f32::INFINITY) {
                        Some(hit) => shade_pixel(scene, &ray, &hit, 0.0),
                        None => scene.sky(*ray.get_direction()),
                    };
                }
            }
            film.set_pixel(x, y, color / (GRID * GRID) as f32);

            /*
            // Convert pixel coordinates into normalized camera coordinates
            let s = (x as f32 + 0.5) / width as f32;
            let t = 1.0 - (y as f32 + 0.5) / height as f32;

            // Fire one ray through this pixel
            let ray = camera.get_ray(s, t);

            // Start with the background color
            let mut pixel_color = background_color;

            // Keep track of the closest object hit
            let mut closest_distance = f32::INFINITY;

            // Test the ray against every sphere
            for sphere in spheres {
                if let Some(hit) = sphere.hit( // If hit the sphere call the hit function in sphere.rs
                    * ray.get_origin(),
                    * ray.get_direction(),
                    0.001,
                    closest_distance,
                ) { // If the ray hits the sphere, update the closest distance and pixel color
                    closest_distance = hit.distance;
                    pixel_color = sphere.material.diffuse; // Use the sphere's diffuse color for the pixel
                }
            }

            // Store the final color in the film
            film.set_pixel(x, y, pixel_color);
            */
        }
    }

    film // return the film with the rendered image
}

