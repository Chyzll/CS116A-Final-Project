use glam::{Vec2, Vec3};
use std::path::Path;

// COlor maps are stored in sRGB and need to be linearized
// Normal maps hold plain numbers
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorSpace {
    Srgb,
    Linear,
}

fn srgb_to_linear(encoded: f32) -> f32 {
    if encoded <= 0.04045 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

struct Level {
    width: usize,
    height: usize,
    texels: Vec<Vec3>, // row-major, top row first, linear values
}

impl Level {
    // one steo if the Williams' pyramid where each texel is the avg of the 2x2 block below it
    fn half(&self) -> Option<Level> {
        if self.width == 1 && self.height == 1 {
            return None;
        }
        let (width, height) = ((self.width / 2).max(1), (self.height / 2).max(1));
        let texel_at = |x: usize, y: usize| {
            self.texels[y.min(self.height - 1) * self.width + x.min(self.width - 1)]
        };
        let mut texels = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let (source_x, source_y) = (2 * x, 2 * y);
                texels.push(
                    (texel_at(source_x, source_y)
                        + texel_at(source_x + 1, source_y)
                        + texel_at(source_x, source_y + 1)
                        + texel_at(source_x + 1, source_y + 1))
                        * 0.25,
                );
            }
        }
        Some(Level { width, height, texels })
    }
}

// image texture with its full mip pyramid where level 0 = full resolution
pub struct MipTexture {
    levels: Vec<Level>,
}

impl MipTexture {
    pub fn load(path: &Path, space: ColorSpace) -> Result<Self, String> {
        let image = image::open(path).map_err(|error| format!("{}: {error}", path.display()))?.to_rgb8();
        Ok(Self::from_bytes(image.width(), image.height(), image.as_raw(), 3, space))
    }

    pub fn from_bytes(width: u32, height: u32, pixels: &[u8], channels: usize, space: ColorSpace) -> Self {
        let decode = |byte: u8| {
            let value = byte as f32 / 255.0;
            match space {
                ColorSpace::Srgb => srgb_to_linear(value),
                ColorSpace::Linear => value,
            }
        };
        let texels = pixels
            .chunks_exact(channels)
            .map(|pixel| match channels {
                1 | 2 => Vec3::splat(decode(pixel[0])),
                _ => Vec3::new(decode(pixel[0]), decode(pixel[1]), decode(pixel[2])),
            })
            .collect();
        Self::from_texels(width as usize, height as usize, texels)
    }

    pub fn from_texels(width: usize, height: usize, texels: Vec<Vec3>) -> Self {
        assert!(width > 0 && height > 0 && texels.len() == width * height);
        let mut levels = vec![Level { width, height, texels }];
        while let Some(next) = levels.last().unwrap().half() {
            levels.push(next);
        }
        Self { levels }
    }

    fn texel(&self, level: usize, x: i64, y: i64) -> Vec3 {
        let level_data = &self.levels[level];
        let x = x.rem_euclid(level_data.width as i64) as usize;
        let y = y.rem_euclid(level_data.height as i64) as usize;
        level_data.texels[y * level_data.width + x]
    }

    // bilinear filtering: blending the four texels whose centers surround (u,v) where v = 0 is the top of the image in glTF
    pub fn bilinear(&self, level: usize, uv: Vec2) -> Vec3 {
        let level_data = &self.levels[level];

        //position in texel units, measured from enter of the texel at (0,0)
        let x = uv.x * level_data.width as f32 - 0.5;
        let y = uv.y * level_data.height as f32 - 0.5;

        let (left, top) = (x.floor(), y.floor());
        let (blend_x, blend_y) = (x - left, y - top);
        let (left, top) = (left as i64, top as i64);

        let top_row = self.texel(level, left, top).lerp(self.texel(level, left + 1, top), blend_x);
        let bottom_row = self.texel(level, left, top + 1).lerp(self.texel(level, left + 1, top + 1), blend_x);
        top_row.lerp(bottom_row, blend_y)
    }

    // trilinear filtering: bilinear on the two levels around 'lod', blended by its fraction
    pub fn sample(&self, uv: Vec2, lod: f32) -> Vec3 {
        let lod = lod.clamp(0.0, (self.levels.len() - 1) as f32);
        let lower = lod.floor() as usize;
        let upper = (lower + 1).min(self.levels.len() - 1);
        self.bilinear(lower, uv).lerp(self.bilinear(upper, uv), lod - lower as f32)
    }

    /// Mip level for a ray footprint. `uv_density` is UV area per world area at the hit,
    /// `width` is the footprint width in world units. Texels across the footprint =
    /// width * sqrt(texels per world area); each level halves that, so the level is its log2.
    pub fn level_for(&self, uv_density: f32, width: f32) -> f32 {
        if uv_density <= 0.0 || width <= 0.0 {
            return 0.0;
        }
        let base = &self.levels[0];
        let texels_per_area = uv_density * (base.width * base.height) as f32;
        (width * texels_per_area.sqrt()).log2().max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp(width: usize, height: usize) -> MipTexture {
        let texels = (0..width * height).map(|index| Vec3::splat(index as f32)).collect();
        MipTexture::from_texels(width, height, texels)
    }

    #[test]
    fn pyramid_halves_down_to_one_texel() {
        let texture = ramp(8, 4);
        let sizes: Vec<_> = texture.levels.iter().map(|level| (level.width, level.height)).collect();
        assert_eq!(sizes, [(8, 4), (4, 2), (2, 1), (1, 1)]);
        // A box filter keeps the average: the last level is the mean of the image.
        assert_eq!(texture.levels[3].texels[0], Vec3::splat((0..32).sum::<usize>() as f32 / 32.0));
    }

    #[test]
    fn bilinear_hits_texel_centers_and_wraps() {
        let texture = ramp(4, 2);
        assert_eq!(texture.bilinear(0, Vec2::new(0.125, 0.25)), Vec3::splat(0.0));
        assert_eq!(texture.bilinear(0, Vec2::new(0.375, 0.75)), Vec3::splat(5.0));
        assert_eq!(texture.bilinear(0, Vec2::new(1.125, 0.25)), texture.bilinear(0, Vec2::new(0.125, 0.25)));
        // Halfway between texels 0 and 1.
        assert_eq!(texture.bilinear(0, Vec2::new(0.25, 0.25)), Vec3::splat(0.5));
    }

    #[test]
    fn srgb_bytes_are_linearized() {
        let color = MipTexture::from_bytes(1, 1, &[188, 188, 188], 3, ColorSpace::Srgb);
        assert!((color.levels[0].texels[0].x - 0.5).abs() < 0.01);
        let normal = MipTexture::from_bytes(1, 1, &[128, 128, 255], 3, ColorSpace::Linear);
        assert!((normal.levels[0].texels[0].x - 0.502).abs() < 0.001);
    }

    #[test]
    fn level_is_log2_of_texels_covered() {
        let texture = ramp(256, 256);
        // UVs 0..1 over a 1x1 surface: 256 texels per unit length.
        assert_eq!(texture.level_for(1.0, 1.0 / 256.0), 0.0);
        assert!((texture.level_for(1.0, 4.0 / 256.0) - 2.0).abs() < 1e-5);
        assert_eq!(texture.level_for(0.0, 1.0), 0.0);
    }
}
