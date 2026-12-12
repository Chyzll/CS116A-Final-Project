use glam::{Mat4, Vec2, Vec3, Vec4};
use gltf::image::Format;
use std::{collections::HashMap, path::Path, sync::Arc};

use crate::{material::Material, mesh::MeshData, texture::{ColorSpace, MipTexture}};

// This loads triangle primitives of a .gltf or .glb file with node transforms baked in
// normal_space is Linear for correct results; Srgb reproduces the gamma bug
pub fn load(path : &Path, normal_space: ColorSpace) -> Result<Vec<MeshData>, String> {
    let (document, buffers, images) = gltf::import(path).map_err(|error| format!("{}: {error}", path.display()))?;

    // Decoding each image once per color space, even when several materials share it
    let mut cache: HashMap<(usize, ColorSpace), Arc<MipTexture>> = HashMap::new();
    let mut texture = |index: usize, space: ColorSpace| -> Result<Arc<MipTexture>, String> {
        if let Some(cached) = cache.get(&(index, space)) {
            return Ok(cached.clone());
        }
        let image = &images[index];
        let channels = match image.format {
            Format::R8 => 1,
            Format::R8G8 => 2,
            Format::R8G8B8 => 3,
            Format::R8G8B8A8 => 4,
            other => return Err(format!("texture {index}: unsupported format {other:?}")),
        };
        let decoded = Arc::new(MipTexture::from_bytes(image.width, image.height, &image.pixels, channels, space));
        cache.insert((index, space), decoded.clone());
        Ok(decoded)
    };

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
            let tangents = reader.read_tangents().map(|tangents| tangents.map(Vec4::from).collect()).unwrap_or_default();
            let indices: Vec<u32> = match reader.read_indices() {
                Some(indices) => indices.into_u32().collect(),
                None => (0..positions.len() as u32).collect(),
            };

            let triangles = indices.chunks_exact(3).map(|corners| [corners[0], corners[1], corners[2]]).collect();

            let source = primitive.material();
            let pbr = source.pbr_metallic_roughness();
            let [red, green, blue, _alpha] = pbr.base_color_factor();

            let mut material = Material::new(Vec3::new(red, green, blue), Vec3::splat(0.2), 40.0);
            if let Some(info) = pbr.base_color_texture() {
                material.color_map = Some(texture(info.texture().source().index(), ColorSpace::Srgb)?);
            }
            if let Some(info) = source.normal_texture() {
                material.normal_map = Some(texture(info.texture().source().index(), normal_space)?);
            }

            let mut data = MeshData {positions, normals, uvs, tangents, triangles, material};
            data.transform(world);
            meshes.push(data);
        }
    }
    if meshes.is_empty() {
        return Err(format!("{}: no triangle meshes", path.display()));
    }
    Ok(meshes)
}