//! ASCII conversion engine.
//!
//! Core logic: load image -> resize -> brightness -> char mapping -> color -> ASCII string.
//! Designed to be reusable independently of the GUI.

pub mod brightness;
pub mod mapping;
pub mod color;

use crate::settings::{AppMode, CharacterSet, ColorMode, ConversionSettings};
use image::{GenericImageView, GrayImage, ImageBuffer, RgbImage};
use rayon::prelude::*;

/// Result of converting a single frame/image to ASCII.
#[derive(Debug, Clone)]
pub struct AsciiFrame {
    pub width: usize,
    pub height: usize,
    /// Characters row by row, no trailing newline on last row.
    pub rows: Vec<String>,
    /// Per-character RGB colors (full color mode). Same length as total chars.
    pub colors: Option<Vec<[u8; 3]>>,
    pub background: [u8; 3],
}

impl AsciiFrame {
    pub fn to_string(&self) -> String {
        self.rows.join("\n")
    }

    pub fn char_count(&self) -> usize {
        self.rows.iter().map(|r| r.len()).sum()
    }
}

/// Main converter.
pub struct Converter {
    settings: ConversionSettings,
}

impl Converter {
    pub fn new(settings: &ConversionSettings) -> Self {
        Self {
            settings: settings.clone(),
        }
    }

    pub fn update_settings(&mut self, settings: &ConversionSettings) {
        self.settings = settings.clone();
    }

    /// Convert an in-memory RGB image to an ASCII frame.
    pub fn convert_image(&self, img: &RgbImage) -> AsciiFrame {
        let (orig_w, orig_h) = img.dimensions();
        let (w, h) = self.output_dimensions(orig_w, orig_h);
        let resized = image::imageops::resize(img, w, h, image::imageops::FilterType::Triangle);
        let gray = brightness::to_gray(&resized);
        self.build_frame(&gray, &resized)
    }

    /// Convert a raw RGB frame buffer (width x height x 3) to ASCII.
    pub fn convert_rgb_buffer(&self, buf: &[u8], width: u32, height: u32) -> AsciiFrame {
        let img = match ImageBuffer::from_raw(width, height, buf.to_vec()) {
            Some(img) => img,
            None => {
                // fallback: build empty
                return AsciiFrame {
                    width: 0,
                    height: 0,
                    rows: vec![],
                    colors: None,
                    background: self.settings.background_color.to_rgb(),
                };
            }
        };
        self.convert_image(&img)
    }

    fn output_dimensions(&self, orig_w: u32, orig_h: u32) -> (u32, u32) {
        let target_w = self.settings.output_width.max(1);
        let target_h = self.settings.output_height.max(1);

        if self.settings.preserve_aspect_ratio && orig_w > 0 && orig_h > 0 {
            // Account for character aspect ratio (chars taller than wide).
            // char_aspect_ratio = char_height / char_width (e.g. 0.5 means char is half as tall as wide? 
            // Actually typical terminal char is ~2x taller than wide, so ratio ~2.0.
            // To preserve visual proportions: out_w / out_h = (orig_w/orig_h) * (char_w/char_h)
            let char_w_over_h = 1.0 / self.settings.char_aspect_ratio.max(0.01);
            let aspect = (orig_w as f32 / orig_h as f32) * char_w_over_h;

            let h_from_w = (target_w as f32 / aspect).round() as u32;
            let w_from_h = (target_h as f32 * aspect).round() as u32;

            // Fit within target box
            if h_from_w <= target_h {
                (target_w, h_from_w.max(1))
            } else {
                (w_from_h.max(1), target_h)
            }
        } else {
            (target_w, target_h)
        }
    }

    fn build_frame(&self, gray: &GrayImage, rgb: &RgbImage) -> AsciiFrame {
        let (w, h) = (gray.width() as usize, gray.height() as usize);
        let alphabet = self.settings.alphabet();
        let reverse = self.settings.reverse_mapping;

        // Precompute brightness thresholds per character slot.
        let char_count = self.settings.char_count().max(1).min(alphabet.len());
        let effective_alphabet: String = alphabet.chars().take(char_count).collect();

        let full_color = self.settings.color_mode == ColorMode::FullColor;

        let rows: Vec<String> = (0..h)
            .into_par_iter()
            .map(|y| {
                let mut row = String::with_capacity(w);
                for x in 0..w {
                    let lum = gray.get_pixel(x as u32, y as u32).0[0];
                    let idx = mapping::brightness_to_index(lum, char_count, reverse);
                    let ch = effective_alphabet.chars().nth(idx).unwrap_or(' ');
                    row.push(ch);
                }
                row
            })
            .collect();

        let colors = if full_color {
            Some(
                rows.iter()
                    .enumerate()
                    .flat_map(|(y, row)| {
                        row.chars().enumerate().map(move |(x, _)| {
                            let p = rgb.get_pixel(x as u32, y as u32);
                            [p.0[0], p.0[1], p.0[2]]
                        })
                    })
                    .collect(),
            )
        } else {
            None
        };

        AsciiFrame {
            width: w,
            height: h,
            rows,
            colors,
            background: self.settings.background_color.to_rgb(),
        }
    }

    /// Convert and render to a colored egui-compatible mesh description.
    /// Returns (text, per-char colors) for the GUI to paint.
    pub fn render(&self, img: &RgbImage) -> AsciiFrame {
        self.convert_image(img)
    }
}

impl Default for Converter {
    fn default() -> Self {
        Self::new(&ConversionSettings::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    #[test]
    fn test_dimensions_preserve_aspect() {
        let mut s = ConversionSettings::default();
        s.preserve_aspect_ratio = true;
        s.output_width = 100;
        s.output_height = 50;
        s.char_aspect_ratio = 0.5;
        let c = Converter::new(&s);
        let (w, h) = c.output_dimensions(200, 100);
        assert!(w > 0 && h > 0);
        assert!(w <= 100 && h <= 50);
    }

    #[test]
    fn test_binary_alphabet() {
        let s = ConversionSettings {
            character_set: CharacterSet::Binary,
            ..ConversionSettings::default()
        };
        let c = Converter::new(&s);
        let img = ImageBuffer::from_pixel(2, 2, Rgb([0, 0, 0]));
        let frame = c.convert_image(&img);
        // all black -> darkest char -> '0'
        assert!(frame.width > 0 && frame.height > 0);
        assert!(frame.rows.iter().all(|r| r.chars().all(|ch| ch == '0')));
        assert!(frame.rows.iter().all(|r| r.len() == frame.width));
    }
}
