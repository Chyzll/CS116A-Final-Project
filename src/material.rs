use glam::Vec3;
use std::sync::Arc;

use crate::ray::Ray;
use crate::scene::Scene;
use crate::shape::Hit;
use crate::texture::MipTexture;

#[derive(Clone)]
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
    //sRGB color map multiplied into diffuse
    pub color_map: Option<Arc<MipTexture>>,
}

impl Material {
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self {diffuse, specular, shininess, color_map: None}
    }

    /// Plain diffuse material for the tests.
    #[cfg(test)]
    pub fn lambert(diffuse: Vec3) -> Self {
        Self::new(diffuse, Vec3::ZERO, 1.0)
    }
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub textures: bool,
    pub mip_mapping: bool,
    pub fix_backfacing_normals: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            textures: true,
            mip_mapping: true,
            fix_backfacing_normals: true,
        }
    }
}

// Albedo and shading normal after every texture has been applied
pub struct Surface {
    pub albedo: Vec3,
    pub normal: Vec3,
}

pub fn evaluate_surface(scene: &Scene, hit: &Hit, _view: Vec3, _spread: f32) -> Surface {
    let material = hit.material;
    let mut surface = Surface {albedo: material.diffuse, normal: hit.normal};
    if !scene.settings.textures {
        return surface;
    }
    if let Some(map) = &material.color_map {
        surface.albedo *= map.sample(hit.uv, 0.0);
    }
    surface
}

pub fn shade_pixel(scene: &Scene, ray: &Ray, hit: &Hit, spread: f32) -> Vec3 {
    let view = (-*ray.get_direction()).normalize();
    let surface = evaluate_surface(scene, hit, view, spread);
    let normal = surface.normal;
    let material = hit.material;
    let mut color = scene.ambient * surface.albedo;

    for light in &scene.lights {
        let to_light = light.position - hit.point;
        if to_light.length_squared() <= 1e-12 {
            continue;
        }
        let direction = to_light.normalize();

        // Lights behind the real surface won't reach it, no matter what the bumped normal says
        if hit.geometric.dot(direction) <= 0.0 {
            continue;
        }
        let n_dot_l = normal.dot(direction).max(0.0);
        if n_dot_l <= 0.0 || scene.is_shadowed(hit.point, hit.geometric, light) {
            continue;
        }
        let halfway = (direction + view).normalize_or_zero();
        let specular = if halfway.length_squared() > 0.0 {
            normal.dot(halfway).max(0.0).powf(material.shininess)
        } else {
            0.0
        };
        color += light.intensity * (surface.albedo * n_dot_l + material.specular * specular);
    }

    color
}
