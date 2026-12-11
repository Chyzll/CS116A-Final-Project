use crate::{material::Material, ray::Ray};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};

/// Affine translation, rotation and scale, with cached inverse for ray tracing.
#[derive(Clone, Copy)]
pub struct Transform {
    object_to_world: Mat4,
    world_to_object: Mat4,
}

impl Transform {
    pub fn new(translation: Vec3, rotation: Quat, scale: Vec3) -> Self {
        assert!(translation.is_finite() && rotation.is_finite() && scale.is_finite());
        assert!(scale.abs().min_element() > 1e-6, "Scale must be invertible");
        assert!(rotation.length_squared() > 1e-6, "Rotation must be nonzero");
        
        let object_to_world =
            Mat4::from_scale_rotation_translation(scale, rotation.normalize(), translation);
        Self {
            object_to_world,
            world_to_object: object_to_world.inverse(),
        }
    }

    pub fn identity() -> Self {
        Self::new(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE)
    }

    pub fn local_ray(&self, ray: &Ray) -> Ray {
        ray.transform(&self.world_to_object)
    }

    pub fn world_normal(&self, normal: Vec3) -> Vec3 {
        self.world_to_object
            .transpose()
            .transform_vector3(normal)
            .normalize()
    }

    pub fn world_vector(&self, vector: Vec3) -> Vec3 {
        self.object_to_world.transform_vector3(vector)
    }

    pub fn world_point(&self, point: Vec3) -> Vec3 {
        self.object_to_world.transform_point3(point)
    }
}

pub struct ShapeData {
    pub transform: Transform,
    pub material: Material,
}

// What a shape knows about its own surface at a hit, in object space
pub struct LocalHit {
    pub t: f32,

    // Interpolated (shading) normal
    pub normal: Vec3,

    // True face normal, used for shadow ray offsets
    pub geometric: Vec3,
    pub uv: Vec2,

    // xyz = direction of increasing u, w = +1 or -1 (mirrored UVs). ZERO is when there are no UVs.
    pub tangent: Vec4,

    // UV area divided by the surface area of the hit triangle. Equal to 0 when there are no UVS
    pub uv_density: f32,
}

/// All geometry and shading information at the closest intersection, in world space.
pub struct Hit<'a> {
    pub distance: f32,
    pub point: Vec3,

    // shading normal thats facing the incoming ray
    pub normal: Vec3,

    // face normal that facing the incoming ray
    pub geometric: Vec3,
    pub uv: Vec2,
    pub tangent: Vec4,
    pub uv_density: f32,
    pub material: &'a Material,
}

pub trait Shape: Send + Sync {
    fn data(&self) -> &ShapeData;

    fn local_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, Vec3)>;

    fn local_surface(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let (distance, local_normal) = self.local_hit(ray, t_min, t_max)?;
        Some(LocalHit {
            t: distance,
            normal: local_normal,
            geometric: local_normal,
            uv: Vec2::ZERO,
            tangent: Vec4::ZERO,
            uv_density: 0.0,
        })
    }

    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>> {
        let data = self.data();
        let local_ray = data.transform.local_ray(ray);
        let local_hit = self.local_surface(&local_ray, t_min, t_max)?;
        
        let mut geometric = data.transform.world_normal(local_hit.geometric);
        let mut normal = data.transform.world_normal(local_hit.normal);
        let mut tangent = data.transform.world_vector(local_hit.tangent.truncate()).normalize_or_zero().extend(local_hit.tangent.w);

        if geometric.dot(*ray.get_direction()) > 0.0 {
            geometric = -geometric;
            normal = -normal;
            tangent.w = -tangent.w;
        }
        Some(Hit {
            distance: local_hit.t,
            point: data.transform.world_point(local_ray.evaluate(local_hit.t)),
            normal,
            geometric,
            uv: local_hit.uv,
            tangent,
            uv_density: local_hit.uv_density,
            material: &data.material,
        })
    }
}