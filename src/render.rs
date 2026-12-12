use glam::Vec3;
use rayon::prelude::*;

use crate::camera::Camera;
use crate::film::Film;
use crate::material::shade_pixel;
use crate::scene::{RAY_EPSILON, Scene};

// Rendering in a grid x grid samples per pixel, rows are shaded in parallel by the rayon
pub fn render(camera: &Camera, scene: &Scene, width: u32, height: u32, grid: u32) -> Film {
    let spread = camera.spread_angle(height) / grid as f32;
    let rows: Vec<Vec<Vec3>> = (0..height).into_par_iter().map(|y| {
        (0..width).map(|x| {
            let mut color = Vec3::ZERO;
            for sample_row in 0..grid {
                for sample_column in 0..grid {
                    let across = (x as f32 + (sample_column as f32 + 0.5) / grid as f32) / width as f32;
                    let upward = 1.0 - (y as f32 + (sample_row as f32 + 0.5) / grid as f32) / height as f32;

                    let ray = camera.get_ray(across, upward);
                    color += match scene.hit(&ray, RAY_EPSILON, f32::INFINITY) {
                        Some(hit) => shade_pixel(scene, &ray, &hit, spread),
                        None => scene.sky(*ray.get_direction()),
                    };
                }
            }
            color / (grid * grid) as f32
        })
        .collect()
    })
    .collect();

    let mut film = Film::new(width, height);
    for (y, row) in rows.into_iter().enumerate() {
        for (x, color) in row.into_iter().enumerate() {
            film.set_pixel(x as u32, y as u32, color);
        }
    }
    film // returning the final image
}