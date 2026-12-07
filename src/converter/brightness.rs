//! Brightness / luminance calculation.

use image::{GrayImage, Luma, RgbImage};

/// Convert an RGB image to a grayscale luminance image using ITU-R BT.601 luma.
pub fn to_gray(rgb: &RgbImage) -> GrayImage {
    let (w, h) = rgb.dimensions();
    let mut gray = GrayImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let p = rgb.get_pixel(x, y);
            // BT.601 luma: Y = 0.299R + 0.587G + 0.114B
            let lum = (0.299 * p.0[0] as f32 + 0.587 * p.0[1] as f32 + 0.114 * p.0[2] as f32) as u8;
            gray.put_pixel(x, y, Luma([lum]));
        }
    }
    gray
}

/// Average brightness of a pixel (0..=255).
pub fn pixel_brightness(p: &image::Rgb<u8>) -> u8 {
    (0.299 * p.0[0] as f32 + 0.587 * p.0[1] as f32 + 0.114 * p.0[2] as f32) as u8
}
