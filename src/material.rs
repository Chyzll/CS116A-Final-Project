use glam::{Vec3, Vec4};
use std::sync::Arc;

use crate::noise::Marble;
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
    /// Tangent-space normal map (linear, OpenGL convention: green = up the image).
    pub normal_map: Option<Arc<MipTexture>>,
    /// Procedural color and bump, evaluated at the 3D hit point.
    pub marble: Option<Marble>,
}

impl Material {
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self {diffuse, specular, shininess, color_map: None, normal_map: None, marble: None}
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

/// Ray-cone footprint (Akenine-Moller et al. 2019): the cone around a primary ray is
/// `distance * spread` wide at the hit, stretched by 1 / |cos| on a tilted surface.
pub fn footprint_width(hit: &Hit, view: Vec3, spread: f32) -> f32 {
    hit.distance * spread / hit.normal.dot(view).abs().max(0.05)
}

/// Rotate a normal-map texel from tangent space (T, B, N) into world space.
pub fn normal_from_map(normal: Vec3, tangent: Vec4, texel: Vec3) -> Vec3 {
    let tangent_dir = tangent.truncate();
    // Gram-Schmidt: make T perpendicular to N
    let Some(tangent_dir) = (tangent_dir - normal * normal.dot(tangent_dir)).try_normalize() else {
        return normal;
    };
    let bitangent = normal.cross(tangent_dir) * tangent.w; // w = -1 on mirrored UVs
    let mapped = texel * 2.0 - Vec3::ONE; // [0, 1] -> [-1, 1]
    (tangent_dir * mapped.x + bitangent * mapped.y + normal * mapped.z).try_normalize().unwrap_or(normal)
}

/// A perturbed normal can point away from the viewer, which shades as a black spot.
/// Push it back toward the viewer until it sits just above the horizon.
pub fn face_viewer(normal: Vec3, view: Vec3) -> Vec3 {
    const MIN_COS: f32 = 0.05;
    let cos_view = normal.dot(view);
    if cos_view >= MIN_COS { normal } else { (normal + view * (MIN_COS - cos_view)).normalize() }
}

// Albedo and shading normal after every texture has been applied
pub struct Surface {
    pub albedo: Vec3,
    pub normal: Vec3,
}

pub fn evaluate_surface(scene: &Scene, hit: &Hit, view: Vec3, spread: f32) -> Surface {
    let material = hit.material;
    let mut surface = Surface {albedo: material.diffuse, normal: hit.normal};
    if !scene.settings.textures {
        return surface;
    }
    let width = footprint_width(hit, view, spread);
    let fetch = |map: &MipTexture| {
        if !scene.settings.mip_mapping {
            return map.sample(hit.uv, 0.0);
        }
        map.sample(hit.uv, map.level_for(hit.uv_density, width))
    };
    if let Some(map) = &material.color_map {
        surface.albedo *= fetch(map);
    }
    if let Some(map) = &material.normal_map {
        surface.normal = normal_from_map(hit.normal, hit.tangent, fetch(map));
    }
    if let Some(marble) = &material.marble {
        surface.albedo = marble.color(hit.point);
        surface.normal = marble.bumped_normal(hit.point, surface.normal);
    }
    if scene.settings.fix_backfacing_normals {
        surface.normal = face_viewer(surface.normal, view);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_normal_map_texel_keeps_the_normal() {
        let normal = Vec3::Z;
        let flat = Vec3::new(0.5, 0.5, 1.0);
        assert!(normal_from_map(normal, Vec4::new(1.0, 0.0, 0.0, 1.0), flat).abs_diff_eq(normal, 1e-6));
    }

    #[test]
    fn green_tilts_toward_the_bitangent() {
        // Texel pointing straight along +green: the result is N x T (times w).
        let up = normal_from_map(Vec3::Z, Vec4::new(1.0, 0.0, 0.0, 1.0), Vec3::new(0.5, 1.0, 0.5));
        assert!(up.abs_diff_eq(Vec3::Y, 1e-6));
        let mirrored = normal_from_map(Vec3::Z, Vec4::new(1.0, 0.0, 0.0, -1.0), Vec3::new(0.5, 1.0, 0.5));
        assert!(mirrored.abs_diff_eq(-Vec3::Y, 1e-6));
    }

    #[test]
    fn normals_facing_away_are_pulled_back() {
        let view = Vec3::Z;
        let fixed = face_viewer(Vec3::new(1.0, 0.0, -0.5).normalize(), view);
        assert!(fixed.dot(view) > 0.0);
        assert_eq!(face_viewer(Vec3::Z, view), Vec3::Z);
    }
}
