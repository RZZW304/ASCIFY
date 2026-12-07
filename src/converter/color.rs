//! Color mode helpers.

use crate::settings::RgbColor;

/// Blend foreground tint onto a pixel color based on luminance.
/// Used for monochrome tinted modes (e.g. green terminal).
pub fn tint_pixel(pixel: [u8; 3], tint: RgbColor, strength: f32) -> [u8; 3] {
    let strength = strength.clamp(0.0, 1.0);
    let lum = (0.299 * pixel[0] as f32 + 0.587 * pixel[1] as f32 + 0.114 * pixel[2] as f32) / 255.0;
    let t = strength * lum;
    [
        (tint.r as f32 * t + pixel[0] as f32 * (1.0 - t)) as u8,
        (tint.g as f32 * t + pixel[1] as f32 * (1.0 - t)) as u8,
        (tint.b as f32 * t + pixel[2] as f32 * (1.0 - t)) as u8,
    ]
}
