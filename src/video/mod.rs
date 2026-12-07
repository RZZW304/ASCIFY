//! Video decoding and frame extraction via FFmpeg CLI.
//!
//! Uses `ffmpeg` to decode video into raw RGB24 frames piped to stdout,
//! avoiding loading the entire video into RAM.

use crate::converter::AsciiFrame;
use crate::settings::ConversionSettings;
use std::io::Read;
use std::process::{Command, Stdio};

/// Information about a video file.
#[derive(Debug, Clone)]
pub struct VideoInfo {
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub duration_secs: f32,
    pub frame_count: u64,
}

/// A single decoded frame.
#[derive(Debug, Clone)]
pub struct VideoFrame {
    pub index: u64,
    pub pts_secs: f32,
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>, // width * height * 3
}

/// Decodes video frames on demand using ffmpeg rawvideo pipe.
pub struct VideoDecoder {
    info: VideoInfo,
}

impl VideoDecoder {
    /// Probe video info using ffprobe.
    pub fn probe(path: &str) -> Result<VideoInfo, VideoError> {
        let width = probe_int(path, "select_streams=v:0", "width")?;
        let height = probe_int(path, "select_streams=v:0", "height")?;
        let fps = probe_float(path, "select_streams=v:0", "r_frame_rate")?;
        let duration = probe_float(path, "select_streams=v:0", "duration")?;
        let frame_count = probe_int(path, "select_streams=v:0", "nb_frames")?;

        Ok(VideoInfo {
            path: path.to_string(),
            width,
            height,
            fps,
            duration_secs: duration,
            frame_count: frame_count as u64,
        })
    }

    pub fn new(path: &str) -> Result<Self, VideoError> {
        let info = Self::probe(path)?;
        Ok(Self { info })
    }

    pub fn info(&self) -> &VideoInfo {
        &self.info
    }

    /// Extract frames at given timestamps (seconds), returning decoded frames.
    pub fn extract_frames(&self, timestamps: &[f32]) -> Result<Vec<VideoFrame>, VideoError> {
        let mut out = Vec::with_capacity(timestamps.len());
        for (i, &t) in timestamps.iter().enumerate() {
            let rgb = self.seek_frame(t)?;
            out.push(VideoFrame {
                index: i as u64,
                pts_secs: t,
                width: self.info.width,
                height: self.info.height,
                rgb,
            });
        }
        Ok(out)
    }

    /// Seek to a timestamp and decode one frame.
    pub fn seek_frame(&self, secs: f32) -> Result<Vec<u8>, VideoError> {
        let w = self.info.width;
        let h = self.info.height;
        let frame_size = (w * h * 3) as usize;

        let status = Command::new("ffmpeg")
            .args([
                "-hide_banner", "-loglevel", "error",
                "-ss", &format!("{:.4}", secs),
                "-i", &self.info.path,
                "-frames:v", "1",
                "-f", "rawvideo",
                "-pix_fmt", "rgb24",
                "-s", &format!("{}x{}", w, h),
                "-",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .stdin(Stdio::null())
            .spawn()
            .map_err(|e| VideoError::Io(format!("ffmpeg spawn: {}", e)))?;

        let mut stdout = status.stdout.ok_or(VideoError::NoStdout)?;
        let mut buf = Vec::with_capacity(frame_size);
        // Read exactly frame_size bytes.
        let mut total = 0usize;
        let mut tmp = [0u8; 8192];
        while total < frame_size {
            let n = stdout.read(&mut tmp).map_err(|e| VideoError::Io(e.to_string()))?;
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&tmp[..n]);
            total += n;
        }
        if buf.len() < frame_size {
            return Err(VideoError::ShortFrame {
                got: buf.len(),
                expected: frame_size,
            });
        }
        buf.truncate(frame_size);
        Ok(buf)
    }

    /// Iterate all frames via a rawvideo pipe, calling a closure for each.
    /// Useful for full-video conversion/export without RAM bloat.
    pub fn for_each_frame<F>(&self, mut cb: F) -> Result<(), VideoError>
    where
        F: FnMut(u64, &[u8]) -> Result<(), VideoError>,
    {
        let w = self.info.width;
        let h = self.info.height;
        let frame_size = (w * h * 3) as usize;

        let mut child = Command::new("ffmpeg")
            .args([
                "-hide_banner", "-loglevel", "error",
                "-i", &self.info.path,
                "-f", "rawvideo",
                "-pix_fmt", "rgb24",
                "-s", &format!("{}x{}", w, h),
                "-",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .stdin(Stdio::null())
            .spawn()
            .map_err(|e| VideoError::Io(format!("ffmpeg spawn: {}", e)))?;

        let stdout = child.stdout.take().ok_or(VideoError::NoStdout)?;
        use std::io::BufReader;
        let mut reader = BufReader::new(stdout);
        let mut buf = vec![0u8; frame_size];
        let mut idx: u64 = 0;
        loop {
            let mut filled = 0usize;
            while filled < frame_size {
                let n = reader.read(&mut buf[filled..]).map_err(|e| VideoError::Io(e.to_string()))?;
                if n == 0 {
                    break;
                }
                filled += n;
            }
            if filled < frame_size {
                break;
            }
            cb(idx, &buf)?;
            idx += 1;
        }
        let _status = child.wait().map_err(|e| VideoError::Io(e.to_string()))?;
        Ok(())
    }
}

fn probe_arg(path: &str, select: &str, field: &str) -> Result<String, VideoError> {
    let output = Command::new("ffprobe")
        .args([
            "-v", "error",
            "-select_streams", select,
            "-show_entries", &format!("stream={}", field),
            "-of", "default=noprint_wrappers=1:nokey=1",
            path,
        ])
        .output()
        .map_err(|e| VideoError::Io(format!("ffprobe spawn: {}", e)))?;
    let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if s.is_empty() {
        Err(VideoError::ProbeField(field.to_string()))
    } else {
        Ok(s)
    }
}

fn probe_int(path: &str, select: &str, field: &str) -> Result<u32, VideoError> {
    let s = probe_arg(path, select, field)?;
    s.trim().parse::<u32>().map_err(|_| VideoError::ProbeField(field.to_string()))
}

fn probe_float(path: &str, select: &str, field: &str) -> Result<f32, VideoError> {
    let s = probe_arg(path, select, field)?;
    s.trim().parse::<f32>().map_err(|_| VideoError::ProbeField(field.to_string()))
}

/// Convert a decoded video frame to an ASCII frame using the converter.
pub fn frame_to_ascii(
    settings: &ConversionSettings,
    frame: &VideoFrame,
) -> AsciiFrame {
    let mut converter = crate::converter::Converter::new(settings);
    let rgb = image::ImageBuffer::from_raw(frame.width, frame.height, frame.rgb.clone())
        .ok_or(VideoError::BadBuffer)
        .map(|img: image::RgbImage| converter.convert_image(&img))
        .unwrap_or_else(|_| AsciiFrame {
            width: 0,
            height: 0,
            rows: vec![],
            colors: None,
            background: settings.background_color.to_rgb(),
        });
    rgb
}

#[derive(Debug)]
pub enum VideoError {
    Io(String),
    NoStdout,
    ShortFrame { got: usize, expected: usize },
    ProbeField(String),
    BadBuffer,
    FfmpegNotFound,
}

impl std::fmt::Display for VideoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VideoError::Io(s) => write!(f, "IO error: {}", s),
            VideoError::NoStdout => write!(f, "ffmpeg produced no stdout"),
            VideoError::ShortFrame { got, expected } => {
                write!(f, "short frame: got {} expected {}", got, expected)
            }
            VideoError::ProbeField(field) => write!(f, "ffprobe missing field: {}", field),
            VideoError::BadBuffer => write!(f, "bad frame buffer"),
            VideoError::FfmpegNotFound => write!(f, "ffmpeg not found"),
        }
    }
}

impl std::error::Error for VideoError {}
