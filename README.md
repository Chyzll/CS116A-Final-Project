# A Textured and Normal-Mapped Scene: CS 116A Final Project (Option H)

![Hero image: a medieval arming sword in a marble rock on a grass field](renders/hero.png)

**Duy Luu** · CS 116A, Fall 2026 · [Video](https://drive.google.com/file/d/1uVc6dGnw6Lm--1zEaQD-kDksUuydIbpn/view?usp=sharing) · [Poster (PDF)](poster/poster.pdf)

A CPU ray tracer in Rust that renders a 3D-scanned 15th-century arming sword (glTF) in a Perlin-noise
marble rock on a grass floor,
with color maps, normal maps and mip-mapping.

## Build and run

Needs Rust 1.85 or newer (edition 2024). From the repository root:

```
cargo test --release
cargo run --release -- all
```

`all` writes every image to `renders/`: `hero.png`, the before/after pair (`before_flat.png`,
`after_textured.png`), the mip-mapping comparison (`mip_off.png`, `mip_on.png`,
`mip_reference_64spp.png`), and the bug and its fix (`bug_normal_map_as_srgb.png`, `bug_fixed.png`).

## Measurement: mip-mapping

RMSE of 1-sample-per-pixel renders against a 64-sample render without mip-mapping:

| | RMSE | Render time |
|---|---|---|
| Mip-mapping off | 0.0137 | 0.02 s |
| Mip-mapping on | 0.0103 (25% lower) | 0.02 s |

Conditions: 1280x720, 1 sample per pixel (reference: 64), 75,002 triangles, 24 threads,
Intel Core Ultra 9 285K, release build.

## Bug and fix: normal map decoded as sRGB

Decoding the normal map's bytes as sRGB colors bends every normal: a flat texel (128, 128, 255)
should mean (0, 0, 1), but the sRGB curve turns it into (0.22, 0.22, 1.0), and after the 2c - 1 remap
every normal tilts 39 degrees the same way: the leather grip loses its relief and the flat blade is
shaded as if turned toward the light, so it washes out white. A normal map holds
directions, not colors, so the fix is to decode it as linear data (`ColorSpace::Linear` in
`gltf_loader::load`).

| Bug | Fixed |
|---|---|
| ![Normal map decoded as sRGB](renders/bug_normal_map_as_srgb.png) | ![Normal map decoded as linear](renders/bug_fixed.png) |

## Lectures and code

| Technique | Lecture | Code |
|---|---|---|
| glTF mesh, UV and node-transform loading | Meshes | `src/gltf_loader.rs` (`load`), `src/mesh.rs` (`MeshData::transform`) |
| BVH (median split, slab test) and parallel rows | BVH | `src/bvh.rs`, `src/mesh.rs` (`local_surface`), `src/render.rs` |
| Bilinear color maps, sRGB decoding | Texture Mapping | `src/texture.rs` (`bilinear`, `from_bytes`) |
| Tangent generation and tangent-space normal mapping | Mesh Rendering | `src/mesh.rs` (`generate_tangents`), `src/material.rs` (`normal_from_map`) |
| Perlin noise, turbulence, marble and noise bump | Texture Mapping | `src/noise.rs` |
| Mip pyramid, trilinear filtering, ray-cone level selection | Texture Mapping | `src/texture.rs` (`half`, `sample`, `level_for`), `src/material.rs` (`footprint_width`) |

## Assets and credits

- Sword: "German Arming Sword" (15th century, Oakeshott Collection OC007), 3D scan by The Oakeshott
  Institute, https://sketchfab.com/3d-models/german-arming-sword-4c8da04032aa4d0386620148bb227ddc,
  licensed CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). Unmodified glTF download in
  `assets/model/model.glb`.
- Ground: "Aerial Grass Rock", Poly Haven, https://polyhaven.com/a/aerial_grass_rock, CC0.
  Diffuse and OpenGL normal maps, 2K, in `assets/ground/`.

## References

1. L. Williams, "Pyramidal parametrics," *SIGGRAPH* 1983. https://doi.org/10.1145/964967.801126
2. J. F. Blinn, "Simulation of wrinkled surfaces," *SIGGRAPH* 1978. https://doi.org/10.1145/965139.507101
3. K. Perlin, "An image synthesizer," *SIGGRAPH* 1985. https://doi.org/10.1145/325165.325247
4. T. Akenine-Moller et al., "Texture Level of Detail Strategies for Real-Time Ray Tracing," *Ray Tracing Gems*, 2019, ch. 20. https://doi.org/10.1007/978-1-4842-4427-2_20
5. T. L. Kay and J. T. Kajiya, "Ray tracing complex scenes," *SIGGRAPH* 1986. https://doi.org/10.1145/15886.15916
6. K. Perlin, "Improving noise," *ACM TOG* 21(3), 2002. https://doi.org/10.1145/566654.566636

## Other resources

- E. Lengyel, "Computing Tangent Space Basis Vectors for an Arbitrary Mesh" (tangent generation).
- The Khronos glTF 2.0 specification (normal-map and UV conventions).
- LearnOpenGL, "Normal Mapping".
