mod bvh;
mod camera;
mod film;
mod material;
mod mesh;
mod noise;
mod ray;
mod render;
mod scene;
mod shape;
mod sphere;
mod texture;

mod final_scene;
mod gltf_loader;

fn main() -> Result<(), String> { 
    let args: Vec<String> = std::env::args().skip(1).collect(); 
    final_scene::run(&args) 
}
