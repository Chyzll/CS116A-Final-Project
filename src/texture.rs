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

