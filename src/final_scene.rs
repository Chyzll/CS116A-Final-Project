use glam::{Mat4, Quat, Vec2, Vec3};
use std::{path::Path, time::Instant, sync::Arc};

use crate::{
    camera::Camera,
    film::Film,
    gltf_loader,
    material::{Material, Settings},
    mesh::{MeshData, TriangleMesh},
    noise::{Marble, Perlin},
    render::render,
    scene::{PointLight, Scene},
    shape::Transform,
    sphere::Sphere,
    texture::{ColorSpace, MipTexture}
};

const MODEL: &str = "assets/model/model.glb";
const MODEL_HEIGHT: f32 = 1.3;
const MODEL_SINK: f32 = 0.35;
const GROUND_COLOR: &str = "assets/ground/color.jpg";
const GROUND_NORMAL: &str = "assets/ground/normal.jpg";

const ROCK_CENTER: Vec3 = Vec3::new(0.0, 0.05, 0.0);
const ROCK_SCALE: Vec3 = Vec3::new(0.75, 0.42, 0.6);
const FLOOR_HALF_SIZE: f32 = 60.0;
const FLOOR_TILES: f32 = 60.0;

fn model_rotation() -> Quat {
    Quat::from_rotation_y(0.6) * Quat::from_rotation_z(std::f32::consts::PI)
}

struct Built {
    scene: Scene,
    triangles: usize,
}

fn place_model(meshes: &mut [MeshData]) {
    let rotation = Mat4::from_quat(model_rotation());
    let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for mesh in meshes.iter_mut() {
        mesh.transform(rotation);
        for &position in &mesh.positions {
            low = low.min(position);
            high = high.max(position);
        }
    }
    let scale = MODEL_HEIGHT / (high.y - low.y);
    let rock_top = ROCK_CENTER.y + ROCK_SCALE.y;
    let base = Vec3::new((low.x + high.x) * 0.5, low.y, (low.z + high.z) * 0.5);
    let placement = Mat4::from_translation(Vec3::new(0.0, rock_top - MODEL_SINK, 0.0)) * Mat4::from_scale(Vec3::splat(scale)) * Mat4::from_translation(-base);

    for mesh in meshes.iter_mut() {
        mesh.transform(placement);
    }
}

fn floor() -> Result<MeshData, String> {
    let mut material = Material::new(Vec3::ONE, Vec3::splat(0.05), 16.0);
    material.color_map = Some(Arc::new(MipTexture::load(Path::new(GROUND_COLOR), ColorSpace::Srgb)?));
    material.normal_map = Some(Arc::new(MipTexture::load(Path::new(GROUND_NORMAL), ColorSpace::Linear)?));

    let half = FLOOR_HALF_SIZE;
    Ok(MeshData {
        positions: vec![
            Vec3::new(-half, 0., half),
            Vec3::new(half, 0., half),
            Vec3::new(half, 0., -half),
            Vec3::new(-half, 0., -half),
        ],
        normals: vec![Vec3::Y; 4],
        uvs: vec![Vec2::new(0., FLOOR_TILES), Vec2::new(FLOOR_TILES, FLOOR_TILES), Vec2::new(FLOOR_TILES, 0.), Vec2::ZERO],
        tangents: vec![],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        material,
    })
}

fn rock() -> Sphere {
    let mut material = Material::new(Vec3::ONE, Vec3::splat(0.08), 24.0);
    material.marble = Some(Marble {
        noise: Perlin::new(116),
        frequency: 3.0,
        warp: 5.0,
        base: Vec3::new(0.36, 0.34, 0.32),
        vein: Vec3::new(0.05, 0.05, 0.06),
        bump: 0.5,
    });
    Sphere::with_transform(Transform::new(ROCK_CENTER, Quat::from_rotation_y(0.5), ROCK_SCALE), material)
}

fn build(model: &Path, settings: Settings, normal_space: ColorSpace) -> Result<Built, String> {
    let mut meshes = gltf_loader::load(model, normal_space)?;
    place_model(&mut meshes);
    meshes.push(floor()?);
    let mut scene = Scene {
        shapes: vec![Box::new(rock())],
        ambient: Vec3::splat(0.10),
        background: Vec3::new(0.62, 0.66, 0.70),
        zenith: Vec3::new(0.22, 0.34, 0.55),
        lights: vec![
            // Warm Light from front left
            PointLight {position: Vec3::new(-3.0, 1.4, 2.4), intensity: Vec3::new(1.05, 0.95, 0.80)},
            // Cool light from right
            PointLight {position: Vec3::new(3.5, 2.5, 3.0), intensity: Vec3::new(0.16, 0.20, 0.28)},
        ],
        settings,
    };
    let mut triangles = 0;
    for mesh_data in meshes {
        let mesh = TriangleMesh::new(mesh_data);
        triangles += mesh.triangle_count();
        scene.shapes.push(Box::new(mesh));
    }
    Ok(Built {scene, triangles})
}

struct View {
    eye: Vec3,
    target: Vec3,
    fov: f32,
}

const HERO: View = View {eye: Vec3::new(0.9, 0.9, 3.3), target: Vec3::new(0.0, 0.75, 0.0), fov: 32.0};
/// Low camera looking down the floor, where the far grass aliases without mips.
const FLOOR: View = View {eye: Vec3::new(0.0, 0.45, 4.0), target: Vec3::new(0.0, 0.2, -6.0), fov: 50.0};
/// Close-up of the grip and crossguard, where the normal-map bugs show most.
const CLOSE: View = View {eye: Vec3::new(0.3, 1.3, 0.7), target: Vec3::new(0.0, 1.2, 0.0), fov: 30.0};

fn shoot(built: &Built, view: &View, width: u32, height: u32, grid: u32, output: &str) -> Film {
    let camera = Camera::new(view.eye, view.target, Vec3::Y, view.fov, width as f32 / height as f32);
    let start = Instant::now();
    let film = render(&camera, &built.scene, width, height, grid);
    let seconds = start.elapsed().as_secs_f32();
    film.save(output);
    println!(
        "{output}: {width}x{height}, {} spp, {} triangles, {} threads, {seconds:.2} s",
        grid * grid,
        built.triangles,
        rayon::current_num_threads()
    );
    film
}

/// Root-mean-square difference between two films of the same size.
fn rmse(image: &Film, reference: &Film, width: u32, height: u32) -> f32 {
    let mut sum = 0.0;
    for y in 0..height {
        for x in 0..width {
            sum += (image.get_pixel(x, y) - reference.get_pixel(x, y)).length_squared() / 3.0;
        }
    }
    (sum / (width * height) as f32).sqrt()
}

pub fn run(args: &[String]) -> Result<(), String> {
    let mut shot = "hero";
    let mut model = MODEL.to_string();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--model" => model = rest.next().ok_or("--model needs a path")?.clone(),
            "preview" | "hero" | "pair" | "mip" | "bug" | "all" => shot = arg,
            _ => return Err("Usage: cargo run --release -- [preview|hero|pair|mip|bug|all] [--model FILE.glb]".into()),
        }
    }
    let model = Path::new(&model);
    std::fs::create_dir_all("renders").map_err(|error| error.to_string())?;
    let all = shot == "all";
    let normal = Settings::default();

    if shot == "preview" {
        // Small and quick: for tuning the camera and placement, and the BVH speed-up measurement.
        let built = build(model, normal, ColorSpace::Linear)?;
        shoot(&built, &HERO, 320, 180, 3, "renders/preview.png");
    }
    if shot == "hero" || all {
        let built = build(model, normal, ColorSpace::Linear)?;
        shoot(&built, &HERO, 1920, 1080, 3, "renders/hero.png");
    }
    if shot == "pair" || all {
        // Same camera, same mesh: flat-shaded base renderer vs. every texture on.
        let flat = build(model, Settings { textures: false, ..normal }, ColorSpace::Linear)?;
        shoot(&flat, &HERO, 1280, 720, 3, "renders/before_flat.png");
        let textured = build(model, normal, ColorSpace::Linear)?;
        shoot(&textured, &HERO, 1280, 720, 3, "renders/after_textured.png");
    }
    if shot == "mip" || all {
        // One sample per pixel shows the aliasing; 64 samples without mips is the reference.
        let (width, height) = (1280, 720);
        let off = build(model, Settings { mip_mapping: false, ..normal }, ColorSpace::Linear)?;
        let reference = shoot(&off, &FLOOR, width, height, 8, "renders/mip_reference_64spp.png");
        let aliased = shoot(&off, &FLOOR, width, height, 1, "renders/mip_off.png");
        let on = build(model, normal, ColorSpace::Linear)?;
        let filtered = shoot(&on, &FLOOR, width, height, 1, "renders/mip_on.png");
        println!(
            "RMSE vs 64-spp reference: mip off {:.4}, mip on {:.4}",
            rmse(&aliased, &reference, width, height),
            rmse(&filtered, &reference, width, height)
        );
    }
    if shot == "bug" || all {
        // The gamma bug: normal-map bytes decoded as if they were sRGB colors.
        let srgb = build(model, normal, ColorSpace::Srgb)?;
        shoot(&srgb, &CLOSE, 1280, 720, 3, "renders/bug_normal_map_as_srgb.png");
        let no_fix = build(model, Settings { fix_backfacing_normals: false, ..normal }, ColorSpace::Linear)?;
        shoot(&no_fix, &CLOSE, 1280, 720, 3, "renders/bug_no_normal_fix.png");
        let fixed = build(model, normal, ColorSpace::Linear)?;
        shoot(&fixed, &CLOSE, 1280, 720, 3, "renders/bug_fixed.png");
    }
    Ok(())
}
