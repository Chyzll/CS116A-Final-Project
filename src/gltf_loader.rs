use glam::{Mat4, Vec2, Vec3};
use std::path::Path;

use crate::{material::Material, mesh::MeshData};

// This loads triangle primitives of a .gltf or .glb file with node transforms baked in
pub fn load(path : &Path) -> Result<Vec<MeshData>, String> {
    let (document, buffers, _images) = gltf::import(path).map_err(|error| format!("{}: {error}", path.display()))?;
    
    let scene = document.default_scene().or_else(|| document.scenes().next()).ok_or("glTF file has no scene!!!")?;
    let mut meshes = Vec::new();
    let mut stack: Vec<(gltf::Node, Mat4)> = scene.nodes().map(|node| (node, Mat4::IDENTITY)).collect();

    while let Some((node, parent)) = stack.pop() {
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        for child in node.children() {
            stack.push((child, world));
        }
        let Some(mesh) = node.mesh() else { continue };
        for primitive in mesh.primitives() {
            if primitive.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }
            let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
            let positions: Vec<Vec3> = reader.read_positions().ok_or("primitive has no positions")?.map(Vec3::from).collect();
            let normals = reader.read_normals().map(|normals| normals.map(Vec3::from).collect()).unwrap_or_default();
            let uvs = reader.read_tex_coords(0).map(|uvs| uvs.into_f32().map(Vec2::from).collect()).unwrap_or_default();
            let indices: Vec<u32> = match reader.read_indices() {
                Some(indices) => indices.into_u32().collect(),
                None => (0..positions.len() as u32).collect(),
            };

            let triangles = indices.chunks_exact(3).map(|corners| [corners[0], corners[1], corners[2]]).collect();

            let source = primitive.material();
            let pbr = source.pbr_metallic_roughness();
            let [red, green, blue, _alpha] = pbr.base_color_factor();
            let material = Material::new(Vec3::new(red, green, blue), Vec3::splat(0.2), 40.0);

            let mut data = MeshData {positions, normals, uvs, triangles, material};
            data.transform(world);
            meshes.push(data);
        }
    }
    if meshes.is_empty() {
        return Err(format!("{}: no triangle meshes", path.display()));
    }
    Ok(meshes)
}