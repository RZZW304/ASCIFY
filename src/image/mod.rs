//! Image loading and preprocessing.

use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, RgbImage};
use std::io::Cursor;

/// Load an image from a file path into an RGB buffer.
pub fn load_image(path: &std::path::Path) -> Result<RgbImage, ImageError> {
    let data = std::fs::read(path).map_err(ImageError::Io)?;
    load_image_from_bytes(&data)
}

/// Maximum image dimension on load (prevents GUI freeze on huge images).
const MAX_LOAD_DIMENSION: u32 = 1200;

/// Load an image from raw bytes (supports PNG, JPG, WEBP, BMP, GIF).
/// Downsizes images larger than MAX_LOAD_DIMENSION to keep the GUI responsive.
pub fn load_image_from_bytes(data: &[u8]) -> Result<RgbImage, ImageError> {
    let img = image::load_from_memory(data).map_err(ImageError::Decode)?;
    let rgb = img.to_rgb8();
    let (w, h) = rgb.dimensions();
    if w > MAX_LOAD_DIMENSION || h > MAX_LOAD_DIMENSION {
        let scale = (MAX_LOAD_DIMENSION as f32) / (w.max(h) as f32);
        let new_w = (w as f32 * scale).round() as u32;
        let new_h = (h as f32 * scale).round() as u32;
        return Ok(resize_image(&rgb, new_w, new_h));
    }
    Ok(rgb)
}

/// Detect image format from bytes.
pub fn detect_format(data: &[u8]) -> Option<ImageFormat> {
    image::guess_format(data).ok()
}

/// Resize an RGB image to the given dimensions.
pub fn resize_image(img: &RgbImage, width: u32, height: u32) -> RgbImage {
    image::imageops::resize(img, width, height, FilterType::Triangle)
}

/// Supported image extensions.
pub fn is_supported_image(path: &std::path::Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif"
    )
}

#[derive(Debug)]
pub enum ImageError {
    Io(std::io::Error),
    Decode(image::ImageError),
    Unsupported,
}

impl std::fmt::Display for ImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImageError::Io(e) => write!(f, "IO error: {}", e),
            ImageError::Decode(e) => write!(f, "Decode error: {}", e),
            ImageError::Unsupported => write!(f, "Unsupported format"),
        }
    }
}

impl std::error::Error for ImageError {}

/// A loaded image ready for conversion and preview.
#[derive(Debug, Clone)]
pub struct LoadedImage {
    pub path: Option<String>,
    pub image: RgbImage,
    pub width: u32,
    pub height: u32,
}

impl LoadedImage {
    pub fn from_file(path: &std::path::Path) -> Result<Self, ImageError> {
        let image = load_image(path)?;
        let (width, height) = image.dimensions();
        Ok(Self {
            path: path.to_str().map(|s| s.to_string()),
            image,
            width,
            height,
        })
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, ImageError> {
        let image = load_image_from_bytes(data)?;
        let (width, height) = image.dimensions();
        Ok(Self {
            path: None,
            image,
            width,
            height,
        })
    }
}
