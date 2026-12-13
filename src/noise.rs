use glam::Vec3;

/// Perlin gradient noise (Perlin 1985), with the quintic fade curve and
/// 12-edge gradient set from Perlin's 2002 "Improving noise".
#[derive(Clone)]
pub struct Perlin {
    permutation: [usize; 512],
}

/// Smooth 0..1 curve, 6t^5 - 15t^4 + 10t^3, so the noise has no visible grid creases.
fn fade(offset: f32) -> f32 {
    offset * offset * offset * (offset * (offset * 6.0 - 15.0) + 10.0)
}

fn lerp(amount: f32, start: f32, end: f32) -> f32 {
    start + amount * (end - start)
}

/// Dot product of (x, y, z) with one of 12 gradient directions picked by the hash.
fn gradient(hash: usize, x: f32, y: f32, z: f32) -> f32 {
    let bits = hash & 15;
    let first = if bits < 8 { x } else { y };
    let second = if bits < 4 { y } else if bits == 12 || bits == 14 { x } else { z };
    (if bits & 1 == 0 { first } else { -first }) + (if bits & 2 == 0 { second } else { -second })
}

impl Perlin {
    /// A shuffled permutation of 0..256 (repeated twice to skip a wrap) from a small xorshift.
    pub fn new(seed: u32) -> Self {
        let mut state = seed.max(1);
        let mut table: Vec<usize> = (0..256).collect();
        for index in (1..256).rev() {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            table.swap(index, state as usize % (index + 1));
        }
        let mut permutation = [0; 512];
        for (index, slot) in permutation.iter_mut().enumerate() {
            *slot = table[index % 256];
        }
        Self { permutation }
    }

    /// Noise in roughly [-1, 1]; exactly 0 at every integer lattice point.
    pub fn noise(&self, point: Vec3) -> f32 {
        let cell = point.floor();
        // Position inside the unit cell, each coordinate 0..1.
        let (x, y, z) = (point.x - cell.x, point.y - cell.y, point.z - cell.z);
        let cell_x = (cell.x as i32 & 255) as usize;
        let cell_y = (cell.y as i32 & 255) as usize;
        let cell_z = (cell.z as i32 & 255) as usize;
        let (fade_x, fade_y, fade_z) = (fade(x), fade(y), fade(z));
        let perm = &self.permutation;
        // Hash each of the cell's 8 corners; the digits say which corner (0 = low, 1 = high in x, y).
        let (hash_x0, hash_x1) = (perm[cell_x] + cell_y, perm[cell_x + 1] + cell_y);
        let (hash00, hash01, hash10, hash11) = (
            perm[hash_x0] + cell_z,
            perm[hash_x0 + 1] + cell_z,
            perm[hash_x1] + cell_z,
            perm[hash_x1 + 1] + cell_z,
        );
        lerp(
            fade_z,
            lerp(
                fade_y,
                lerp(fade_x, gradient(perm[hash00], x, y, z), gradient(perm[hash10], x - 1.0, y, z)),
                lerp(fade_x, gradient(perm[hash01], x, y - 1.0, z), gradient(perm[hash11], x - 1.0, y - 1.0, z)),
            ),
            lerp(
                fade_y,
                lerp(fade_x, gradient(perm[hash00 + 1], x, y, z - 1.0), gradient(perm[hash10 + 1], x - 1.0, y, z - 1.0)),
                lerp(
                    fade_x,
                    gradient(perm[hash01 + 1], x, y - 1.0, z - 1.0),
                    gradient(perm[hash11 + 1], x - 1.0, y - 1.0, z - 1.0),
                ),
            ),
        )
    }

    /// Perlin's turbulence: sum of |noise| over octaves, each twice the frequency and half the weight.
    pub fn turbulence(&self, point: Vec3, octaves: u32) -> f32 {
        (0..octaves)
            .map(|octave| {
                let frequency = (1 << octave) as f32;
                self.noise(point * frequency).abs() / frequency
            })
            .sum()
    }

    /// Fractal sum without the absolute value: smooth lumps for bump heights.
    pub fn fbm(&self, point: Vec3, octaves: u32) -> f32 {
        (0..octaves)
            .map(|octave| {
                let frequency = (1 << octave) as f32;
                self.noise(point * frequency) / frequency
            })
            .sum()
    }
}

/// Perlin's marble: a sine stripe pattern bent by turbulence, plus a noise bump on the normal.
#[derive(Clone)]
pub struct Marble {
    pub noise: Perlin,
    /// Stripes per world unit.
    pub frequency: f32,
    /// How far turbulence bends the stripes.
    pub warp: f32,
    pub base: Vec3,
    pub vein: Vec3,
    /// Bump strength; 0 turns the bump off.
    pub bump: f32,
}

impl Marble {
    pub fn color(&self, point: Vec3) -> Vec3 {
        let scaled = point * self.frequency;
        let stripe = (scaled.x + scaled.y * 0.5 + self.warp * self.noise.turbulence(scaled, 6)).sin();
        let mix = (0.5 + 0.5 * stripe).powf(0.35); // thin dark veins, wide light base
        self.vein.lerp(self.base, mix)
    }

    /// Bump mapping from a 3D height field (Blinn 1978, Perlin 1985): tilt the normal
    /// against the part of the height gradient that lies in the surface.
    pub fn bumped_normal(&self, point: Vec3, normal: Vec3) -> Vec3 {
        if self.bump == 0.0 {
            return normal;
        }
        let bump_frequency = self.frequency * 4.0;
        let height = |sample_point: Vec3| self.noise.fbm(sample_point * bump_frequency, 5);
        // Central differences, one small step along each axis.
        let step = 0.1 / bump_frequency;
        let gradient = Vec3::new(
            height(point + Vec3::X * step) - height(point - Vec3::X * step),
            height(point + Vec3::Y * step) - height(point - Vec3::Y * step),
            height(point + Vec3::Z * step) - height(point - Vec3::Z * step),
        ) / (2.0 * step * bump_frequency);
        let in_surface = gradient - normal * normal.dot(gradient);
        (normal - in_surface * self.bump).try_normalize().unwrap_or(normal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_on_lattice_and_bounded() {
        let perlin = Perlin::new(7);
        assert_eq!(perlin.noise(Vec3::new(3.0, -2.0, 5.0)), 0.0);
        for index in 0..2000 {
            let point = Vec3::new(index as f32 * 0.37, index as f32 * 0.11, index as f32 * -0.23);
            assert!(perlin.noise(point).abs() <= 1.1);
        }
    }

    #[test]
    fn same_seed_same_noise() {
        let point = Vec3::new(0.3, 1.7, -4.2);
        assert_eq!(Perlin::new(3).noise(point), Perlin::new(3).noise(point));
        assert_ne!(Perlin::new(3).noise(point), Perlin::new(4).noise(point));
    }
}
