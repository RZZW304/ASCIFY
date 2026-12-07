//! Export functionality for ASCII art (images and video).

use crate::converter::AsciiFrame;
use crate::settings::{AppMode, ConversionSettings, RgbColor};
use image::{ImageBuffer, Rgb};
use std::path::Path;

/// Export an ASCII frame to a plain text file.
pub fn export_txt(frame: &AsciiFrame, path: &Path) -> std::io::Result<()> {
    std::fs::write(path, frame.to_string())
}

/// Export an ASCII frame to an HTML file with inline colors.
pub fn export_html(frame: &AsciiFrame, settings: &ConversionSettings, path: &Path) -> std::io::Result<()> {
    let bg = settings.background_color.to_hex();
    let mut html = String::new();
    html.push_str("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>ASCII Art</title></head>\n");
    html.push_str(&format!(
        "<body style=\"background-color:{}; color:#{:02X}{:02X}{:02X}; font-family:monospace; white-space:pre; line-height:1.2; padding:1em;\">\n<pre>",
        bg, settings.foreground_color.r, settings.foreground_color.g, settings.foreground_color.b
    ));
    for (y, row) in frame.rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if let Some(colors) = &frame.colors {
                let idx = y * frame.width + x;
                let c = colors.get(idx).copied().unwrap_or([0, 0, 0]);
                html.push_str(&format!(
                    "<span style=\"color:#{:02X}{:02X}{:02X};\">{}</span>",
                    c[0], c[1], c[2],
                    escape_html(ch)
                ));
            } else {
                html.push_str(&escape_html(ch));
            }
        }
        html.push('\n');
    }
    html.push_str("</pre></body></html>\n");
    std::fs::write(path, html)
}

/// Export an ASCII frame to an SVG file.
pub fn export_svg(frame: &AsciiFrame, settings: &ConversionSettings, path: &Path) -> std::io::Result<()> {
    let cell_w = 10.0;
    let cell_h = 16.0;
    let width = frame.width as f32 * cell_w;
    let height = frame.height as f32 * cell_h;
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.1}\" height=\"{:.1}\">\n",
        width, height
    ));
    // background rect
    let bg = settings.background_color;
    svg.push_str(&format!(
        "<rect width=\"{:.1}\" height=\"{:.1}\" fill=\"#{:02X}{:02X}{:02X}\" />\n",
        width, height, bg.r, bg.g, bg.b
    ));
    for (y, row) in frame.rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let color = frame.colors
                .as_ref()
                .and_then(|c| c.get(y * frame.width + x))
                .copied()
                .unwrap_or(settings.foreground_color.to_rgb());
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"14\" fill=\"#{:02X}{:02X}{:02X}\">{}</text>\n",
                x as f32 * cell_w,
                (y as f32 + 0.8) * cell_h,
                color[0], color[1], color[2],
                escape_html(ch)
            ));
        }
    }
    svg.push_str("</svg>\n");
    std::fs::write(path, svg)
}

/// Render an ASCII frame to an RGB image using the bitmap font.
pub fn render_to_rgb(frame: &AsciiFrame, settings: &ConversionSettings) -> ImageBuffer<Rgb<u8>, Vec<u8>> {
    let cell_w = 8u32;
    let cell_h = 12u32;
    let w = frame.width as u32 * cell_w;
    let h = frame.height as u32 * cell_h;
    let bg = settings.background_color.to_rgb();
    let mut img = ImageBuffer::from_pixel(w, h, Rgb(bg));
    for (y, row) in frame.rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let color = frame.colors
                .as_ref()
                .and_then(|c| c.get(y * frame.width + x))
                .copied()
                .unwrap_or(settings.foreground_color.to_rgb());
            draw_char(&mut img, x as u32 * cell_w, y as u32 * cell_h, cell_w, cell_h, ch, color);
        }
    }
    img
}

/// Export an ASCII frame to a PNG image by rendering text with a bitmap font.
pub fn export_png(frame: &AsciiFrame, settings: &ConversionSettings, path: &Path) -> std::io::Result<()> {
    let img = render_to_rgb(frame, settings);
    // Ensure extension
    let mut p = path.to_path_buf();
    if p.extension().map(|e| e == "png").unwrap_or(false) {
        // ok
    } else {
        p.set_extension("png");
    }
    img.save(&p).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
}

/// Export video: render each frame to PNG, then encode with ffmpeg to MP4 or GIF.
pub fn export_video(
    frames: &[AsciiFrame],
    settings: &ConversionSettings,
    path: &Path,
) -> std::io::Result<()> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let tmp_dir = std::env::temp_dir().join("ascify_export");
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir)?;

    for (i, frame) in frames.iter().enumerate() {
        let frame_path = tmp_dir.join(format!("frame_{:06}.png", i));
        export_png(frame, settings, &frame_path)?;
    }

    match ext {
        "mp4" => encode_mp4(&tmp_dir, path, settings.video_fps),
        "gif" => encode_gif(&tmp_dir, path, settings.video_fps),
        _ => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "unsupported video export format",
        )),
    }
}

fn encode_mp4(tmp_dir: &Path, out: &Path, fps: f32) -> std::io::Result<()> {
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-hide_banner", "-loglevel", "error", "-y",
            "-framerate", &format!("{:.2}", fps),
            "-i", &tmp_dir.join("frame_%06d.png").to_string_lossy(),
            "-c:v", "libx264",
            "-pix_fmt", "yuv420p",
            "-movflags", "+faststart",
            out.to_string_lossy().as_ref(),
        ])
        .status()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, format!("ffmpeg: {}", e)))?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::new(std::io::ErrorKind::Other, "ffmpeg mp4 encode failed"))
    }
}

fn encode_gif(tmp_dir: &Path, out: &Path, fps: f32) -> std::io::Result<()> {
    let delay = (100.0 / fps.max(0.1)).round() as i32;
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-hide_banner", "-loglevel", "error", "-y",
            "-framerate", &format!("{:.2}", fps),
            "-i", &tmp_dir.join("frame_%06d.png").to_string_lossy(),
            "-vf", &format!("fps={:.2},split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse", fps),
            "-loop", "0",
            out.to_string_lossy().as_ref(),
        ])
        .status()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, format!("ffmpeg: {}", e)))?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::new(std::io::ErrorKind::Other, "ffmpeg gif encode failed"))
    }
}

/// Bitmap font char rendering. 8x12 cell, glyph drawn within.
fn draw_char(
    img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>,
    ox: u32,
    oy: u32,
    cell_w: u32,
    cell_h: u32,
    ch: char,
    color: [u8; 3],
) {
    let glyph = bitmap_glyph(ch);
    let gh = glyph.len() as u32;
    let gw = 8u32;
    // center glyph in cell
    let gx = ox + (cell_w.saturating_sub(gw)) / 2;
    let gy = oy + (cell_h.saturating_sub(gh)) / 2;
    for (yy, byte) in glyph.iter().enumerate() {
        for bit in 0..8u32 {
            if (byte >> (7 - bit)) & 1 == 1 {
                let px = gx + bit;
                let py = gy + yy as u32;
                if px < img.width() && py < img.height() {
                    img.put_pixel(px, py, Rgb(color));
                }
            }
        }
    }
}

/// Compact bitmap glyphs: rows of bytes (each byte = 8 pixels, MSB first).
/// Only a subset of printable ASCII defined; others fall back to a filled block.
fn bitmap_glyph(ch: char) -> Vec<u8> {
    match ch {
        'A' => vec![0b00111100, 0b01000010, 0b01000010, 0b01111110, 0b01000010, 0b01000010],
        'B' => vec![0b01111110, 0b01000001, 0b01000001, 0b01111110, 0b01000001, 0b01111110],
        'C' => vec![0b00111110, 0b01000000, 0b01000000, 0b01000000, 0b01000000, 0b00111110],
        'D' => vec![0b01111110, 0b01000001, 0b01000001, 0b01000001, 0b01000001, 0b01111110],
        'E' => vec![0b01111111, 0b01000000, 0b01000000, 0b01111111, 0b01000000, 0b01111111],
        'F' => vec![0b01111111, 0b01000000, 0b01000000, 0b01111111, 0b01000000, 0b01000000],
        'G' => vec![0b00111110, 0b01000000, 0b01000000, 0b01011110, 0b01000001, 0b00111110],
        'H' => vec![0b01000001, 0b01000001, 0b01000001, 0b01111111, 0b01000001, 0b01000001],
        'I' => vec![0b01111111, 0b00010000, 0b00010000, 0b00010000, 0b00010000, 0b01111111],
        'J' => vec![0b00000001, 0b00000001, 0b00000001, 0b01000001, 0b01000001, 0b00111110],
        'K' => vec![0b01000001, 0b01000010, 0b01000100, 0b01001000, 0b01000100, 0b01000010],
        'L' => vec![0b01000000, 0b01000000, 0b01000000, 0b01000000, 0b01000000, 0b01111111],
        'M' => vec![0b01000001, 0b01100011, 0b01010011, 0b01001011, 0b01000101, 0b01000001],
        'N' => vec![0b01000001, 0b01100001, 0b01010001, 0b01001001, 0b01000101, 0b01000001],
        'O' => vec![0b00111110, 0b01000001, 0b01000001, 0b01000001, 0b01000001, 0b00111110],
        'P' => vec![0b01111110, 0b01000001, 0b01000001, 0b01111110, 0b01000000, 0b01000000],
        'Q' => vec![0b00111110, 0b01000001, 0b01000001, 0b01000101, 0b01010001, 0b00011110],
        'R' => vec![0b01111110, 0b01000001, 0b01000001, 0b01111110, 0b01001000, 0b01000100],
        'S' => vec![0b00111110, 0b01000000, 0b00111110, 0b00000001, 0b01000001, 0b00111110],
        'T' => vec![0b01111111, 0b00010000, 0b00010000, 0b00010000, 0b00010000, 0b00010000],
        'U' => vec![0b01000001, 0b01000001, 0b01000001, 0b01000001, 0b01000001, 0b00111110],
        'V' => vec![0b01000001, 0b01000001, 0b01000001, 0b01000001, 0b00100010, 0b00010000],
        'W' => vec![0b01000001, 0b01000001, 0b01010101, 0b01010101, 0b01010101, 0b00101010],
        'X' => vec![0b01000001, 0b00100010, 0b00010000, 0b00010000, 0b00100010, 0b01000001],
        'Y' => vec![0b01000001, 0b00100010, 0b00010000, 0b00010000, 0b00010000, 0b00010000],
        'Z' => vec![0b01111111, 0b00001000, 0b00010000, 0b00100000, 0b01000000, 0b01111111],
        '0' => vec![0b00111110, 0b01000001, 0b01001001, 0b01010001, 0b01100001, 0b00111110],
        '1' => vec![0b00000001, 0b00000011, 0b00000101, 0b00001001, 0b00010001, 0b01111111],
        '2' => vec![0b01111110, 0b00000001, 0b00000001, 0b00111110, 0b01000000, 0b01111111],
        '3' => vec![0b01111110, 0b00000001, 0b00011110, 0b00000001, 0b00000001, 0b01111110],
        '4' => vec![0b00000001, 0b00000101, 0b00001001, 0b00010001, 0b01111111, 0b00000001],
        '5' => vec![0b01111111, 0b01000000, 0b01111110, 0b00000001, 0b00000001, 0b01111110],
        '6' => vec![0b00111110, 0b01000000, 0b01111110, 0b01000001, 0b01000001, 0b00111110],
        '7' => vec![0b01111111, 0b00000001, 0b00000010, 0b00000100, 0b00001000, 0b00010000],
        '8' => vec![0b00111110, 0b01000001, 0b00111110, 0b01000001, 0b01000001, 0b00111110],
        '9' => vec![0b00111110, 0b01000001, 0b00111111, 0b00000001, 0b00000001, 0b00111110],
        ' ' => vec![],
        '.' => vec![0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000001],
        ',' => vec![0b00000000, 0b00000000, 0b00000000, 0b00000001, 0b00000010],
        ':' => vec![0b00000000, 0b00010000, 0b00000000, 0b00010000, 0b00000000],
        ';' => vec![0b00000000, 0b00010000, 0b00000000, 0b00010000, 0b00000010],
        '!' => vec![0b00010000, 0b00010000, 0b00010000, 0b00000000, 0b00010000],
        '?' => vec![0b00111110, 0b00000001, 0b00000100, 0b00001000, 0b00000000, 0b00010000],
        '-' => vec![0b00000000, 0b00000000, 0b00011110, 0b00000000, 0b00000000],
        '=' => vec![0b00000000, 0b00011110, 0b00000000, 0b00011110, 0b00000000],
        '+' => vec![0b00000000, 0b00010000, 0b00111110, 0b00010000, 0b00000000],
        '*' => vec![0b00010000, 0b00101010, 0b00011110, 0b00101010, 0b00010000],
        '#' => vec![0b00100010, 0b00100010, 0b01111111, 0b00100010, 0b00100010],
        '@' => vec![0b00111110, 0b01000001, 0b01011101, 0b01010101, 0b01000101, 0b00011010],
        '%' => vec![0b01000010, 0b00100100, 0b00010000, 0b00100100, 0b01000010],
        '&' => vec![0b00111110, 0b01000001, 0b00101010, 0b00010100, 0b01001001, 0b00110110],
        _ => {
            // fallback: small filled block
            vec![0b00011000, 0b00011000, 0b00011000, 0b00011000]
        }
    }
}

fn escape_html(ch: char) -> String {
    match ch {
        '<' => "&lt;".into(),
        '>' => "&gt;".into(),
        '&' => "&amp;".into(),
        '"' => "&quot;".into(),
        '\'' => "&#39;".into(),
        c => c.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{AppMode, ColorMode, ConversionSettings};
    use crate::settings::ColorPreset;

    fn test_frame() -> AsciiFrame {
        AsciiFrame {
            width: 3,
            height: 2,
            rows: vec!["@#.".to_string(), ":- ".to_string()],
            colors: Some(vec![
                [255, 0, 0], [0, 255, 0], [0, 0, 255],
                [255, 255, 0], [0, 0, 0], [255, 255, 255],
            ]),
            background: [0, 0, 0],
        }
    }

    fn settings() -> ConversionSettings {
        ConversionSettings {
            app_mode: AppMode::Image,
            color_mode: ColorMode::FullColor,
            color_preset: ColorPreset::FullColor,
            ..ConversionSettings::default()
        }
    }

    #[test]
    fn test_export_txt() {
        let frame = test_frame();
        let path = std::env::temp_dir().join("ascify_test_txt.txt");
        export_txt(&frame, &path).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert_eq!(content, "@#.\n:- ");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_export_png() {
        let frame = test_frame();
        let path = std::env::temp_dir().join("ascify_test_png.png");
        export_png(&frame, &settings(), &path).unwrap();
        assert!(path.exists());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_export_html() {
        let frame = test_frame();
        let path = std::env::temp_dir().join("ascify_test_html.html");
        export_html(&frame, &settings(), &path).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("@"));
        assert!(content.contains("span"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_export_svg() {
        let frame = test_frame();
        let path = std::env::temp_dir().join("ascify_test_svg.svg");
        export_svg(&frame, &settings(), &path).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("<svg"));
        assert!(content.contains("<text"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_export_video_mp4() {
        let frames = vec![test_frame(), test_frame()];
        let settings = settings();
        let path = std::env::temp_dir().join("ascify_test_video.mp4");
        let _ = std::fs::remove_file(&path);
        export_video(&frames, &settings, &path).unwrap();
        assert!(path.exists());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_export_video_gif() {
        let frames = vec![test_frame(), test_frame()];
        let settings = settings();
        let path = std::env::temp_dir().join("ascify_test_video.gif");
        let _ = std::fs::remove_file(&path);
        export_video(&frames, &settings, &path).unwrap();
        assert!(path.exists());
        let _ = std::fs::remove_file(&path);
    }
}
