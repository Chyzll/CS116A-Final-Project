use glam::Vec3;
use image::{Rgb, RgbImage};

pub struct Film {
    width: u32, // horizontal resolution, in pixels
    height: u32, // vertical resolution, in pixels
    pixels: Vec<Vec3>, // row-major; (0, 0) is the top-left pixel
}

impl Film {
    pub fn new(width: u32, height: u32) -> Self { // all pixels black
        Self { width, height, pixels: vec![Vec3::ZERO; (width * height) as usize] }
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Vec3 {
        let index = (y * self.width + x) as usize;
        self.pixels[index]
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Vec3) {
        let index = (y * self.width + x) as usize;
        self.pixels[index] = color;
    }

    pub fn save(&self, path: &str) { // convert to 8-bit RGB, write PNG
        let mut image = RgbImage::new(self.width, self.height);
        for y in 0..self.height { // loop over rows (top to bottom)
            for x in 0..self.width { // loop over columns (left to right)
                let color = self.get_pixel(x, y);
                let red = linear_to_srgb(color.x);
                let green = linear_to_srgb(color.y);
                let blue = linear_to_srgb(color.z);
                image.put_pixel(x, y, Rgb([red, green, blue]));
            }
        }
        image.save(path).unwrap();
    }
}

// Stage 2
// Convert linear lighting to display sRGB only after averaging samples.
fn linear_to_srgb(value: f32) -> u8 {
    let clamped = value.clamp(0.0, 1.0);
    let encoded = if clamped <= 0.0031308 {
        12.92 * clamped
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_film_is_black() {
        let film = Film::new(10, 10);

        assert_eq!(film.get_pixel(0, 0), Vec3::ZERO);
        assert_eq!(film.get_pixel(9, 9), Vec3::ZERO);
    }

    #[test]
    fn test_set_get_pixel() {
        let mut film = Film::new(10, 10);

        let red = Vec3::new(1.0, 0.0, 0.0);

        film.set_pixel(4, 6, red);

        assert_eq!(film.get_pixel(4, 6), red);
    }

    #[test]
    fn test_save_image() {
        let mut film = Film::new(10, 10);

        film.set_pixel(5, 5, Vec3::new(1.0, 0.0, 0.0));

        let path = "film_test.png";

        film.save(path);

        assert!(std::path::Path::new(path).exists());

        std::fs::remove_file(path).unwrap();
    }
}
