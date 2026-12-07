//! Application state and update logic.

use crate::converter::{AsciiFrame, Converter};
use crate::export;
use crate::fonts::FontManager;
use crate::image::LoadedImage;
use crate::settings::{AppMode, AppSettings, ColorMode, ConversionSettings};
use crate::video::{frame_to_ascii, VideoDecoder};
use egui::{ColorImage, TextureHandle, TextureOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Background conversion job handle so we can cancel and track progress.
#[derive(Debug, Clone, Default)]
pub struct ConversionJob {
    pub running: Arc<AtomicBool>,
    pub progress: Arc<Mutex<f32>>, // 0..=1
    pub status: Arc<Mutex<String>>,
}

impl ConversionJob {
    fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            progress: Arc::new(Mutex::new(0.0)),
            status: Arc::new(Mutex::new(String::new())),
        }
    }
}

/// Per-frame preview cache for video (bounded).
#[derive(Debug, Clone)]
pub struct VideoPreview {
    pub frames: Vec<(f32 /* secs */, AsciiFrame)>,
    pub fps: f32,
    pub duration: f32,
    pub playing: bool,
    pub current_index: usize,
    pub last_tick: std::time::Instant,
}

pub struct App {
    pub settings: AppSettings,
    pub converter: Converter,
    pub fonts: FontManager,

    // Current media
    pub mode: AppMode,
    pub loaded_image: Option<LoadedImage>,
    pub image_ascii: Option<AsciiFrame>,

    pub video_decoder: Option<VideoDecoder>,
    pub video_info: Option<crate::video::VideoInfo>,
    pub video_preview: Option<VideoPreview>,
    pub video_frame_texture: Option<TextureHandle>,

    // UI state
    pub open_file_dialog: bool,
    pub status_message: String,
    pub job: ConversionJob,

    // Textures for image previews
    pub original_texture: Option<TextureHandle>,
    pub ascii_texture: Option<TextureHandle>,

    // Settings snapshot for dirty-checking (avoid recomputing every frame)
    last_settings: ConversionSettings,

    // Last video frame index uploaded to a texture (avoid re-uploading every frame)
    last_video_index: Option<usize>,

    // Video export frames collected
    pub export_frames: Option<Vec<AsciiFrame>>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = AppSettings::load();
        let last_settings = settings.conversion.clone();
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let mut fonts = FontManager::new();
        fonts.apply_to_context(&cc.egui_ctx);

        let mut app = Self {
            settings,
            converter: Converter::new(&AppSettings::default().conversion),
            fonts,
            mode: AppMode::Image,
            loaded_image: None,
            image_ascii: None,
            video_decoder: None,
            video_info: None,
            video_preview: None,
            video_frame_texture: None,
            open_file_dialog: false,
            status_message: "Ready".into(),
            job: ConversionJob::new(),
            original_texture: None,
            ascii_texture: None,
            last_settings,
            last_video_index: None,
            export_frames: None,
        };
        app.recompute_image_ascii();
        app
    }

    pub fn recompute_image_ascii(&mut self) {
        if let Some(img) = &self.loaded_image {
            let frame = self.converter.convert_image(&img.image);
            self.image_ascii = Some(frame);
            self.ascii_texture = None; // will be rebuilt in UI
        }
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
    }

    /// Open an image file.
    pub fn open_image(&mut self, path: &std::path::Path) {
        match LoadedImage::from_file(path) {
            Ok(loaded) => {
                self.mode = AppMode::Image;
                self.loaded_image = Some(loaded);
                self.settings.conversion.app_mode = AppMode::Image;
                self.settings.last_input_path = Some(path.to_string_lossy().to_string());
                self.settings.save();
                self.recompute_image_ascii();
                self.video_decoder = None;
                self.video_preview = None;
                self.set_status(format!("Loaded image: {}", path.display()));
            }
            Err(e) => self.set_status(format!("Failed to load image: {}", e)),
        }
    }

    /// Open a video file.
    pub fn open_video(&mut self, path: &std::path::Path) {
        match VideoDecoder::new(&path.to_string_lossy()) {
            Ok(decoder) => {
                let info = decoder.info().clone();
                self.mode = AppMode::Video;
                self.video_decoder = Some(decoder);
                self.video_info = Some(info.clone());
                self.settings.conversion.app_mode = AppMode::Video;
                self.settings.last_input_path = Some(path.to_string_lossy().to_string());
                self.loaded_image = None;
                self.image_ascii = None;
                self.build_video_preview();
                self.set_status(format!(
                    "Loaded video: {} {}x{} {:.1}fps {:.1}s",
                    path.display(),
                    info.width,
                    info.height,
                    info.fps,
                    info.duration_secs
                ));
            }
            Err(e) => self.set_status(format!("Failed to load video: {}", e)),
        }
    }

    /// Build a small preview sampling of video frames.
    pub fn build_video_preview(&mut self) {
        let decoder = match &self.video_decoder {
            Some(d) => d,
            None => return,
        };
        self.last_video_index = None;
        let info = decoder.info();
        let fps = self.settings.conversion.video_fps;
        let sample_count = 12;
        let duration = info.duration_secs.max(1.0);
        let mut timestamps = Vec::new();
        for i in 0..sample_count {
            let t = duration * (i as f32) / (sample_count as f32).max(1.0);
            timestamps.push(t);
        }
        let frames = match decoder.extract_frames(&timestamps) {
            Ok(frames) => frames,
            Err(e) => {
                self.set_status(format!("Frame extraction failed: {}", e));
                return;
            }
        };
        let mut preview_frames = Vec::new();
        for (t, frame) in timestamps.iter().zip(frames.iter()) {
            let ascii = frame_to_ascii(&self.settings.conversion, frame);
            preview_frames.push((*t, ascii));
        }
        self.video_preview = Some(VideoPreview {
            frames: preview_frames,
            fps,
            duration,
            playing: false,
            current_index: 0,
            last_tick: std::time::Instant::now(),
        });
        self.set_status("Video preview ready".to_string());
    }

    /// Rebuild all video preview frames with current settings.
    pub fn rebuild_video_preview(&mut self) {
        self.build_video_preview();
    }

    /// Convert the full video to a list of ASCII frames (streaming, cancellable).
    pub fn convert_full_video(&mut self) -> Option<Vec<AsciiFrame>> {
        let decoder = self.video_decoder.as_mut()?;
        let settings = self.settings.conversion.clone();
        let job = self.job.clone();
        job.running.store(true, Ordering::SeqCst);
        *job.progress.lock().unwrap() = 0.0;
        *job.status.lock().unwrap() = "Converting video...".into();

        let mut frames_out: Vec<AsciiFrame> = Vec::new();
        let mut converter = Converter::new(&settings);
        let info = decoder.info();
        let frame_size = (info.width * info.height * 3) as usize;

        let result = decoder.for_each_frame(|idx, rgb| {
            if !job.running.load(Ordering::SeqCst) {
                return Err(crate::video::VideoError::Io("cancelled".into()));
            }
            let img = match image::ImageBuffer::from_raw(info.width, info.height, rgb.to_vec()) {
                Some(img) => img,
                None => return Ok(()),
            };
            let frame = converter.convert_image(&img);
            frames_out.push(frame);
            let prog = (idx as f32) / (info.frame_count.max(1) as f32);
            *job.progress.lock().unwrap() = prog.clamp(0.0, 1.0);
            *job.status.lock().unwrap() = format!("Converting frame {}", idx);
            Ok(())
        });

        job.running.store(false, Ordering::SeqCst);
        *job.status.lock().unwrap() = if result.is_ok() {
            "Conversion complete".into()
        } else {
            "Conversion cancelled or failed".into()
        };

        if result.is_ok() && !frames_out.is_empty() {
            Some(frames_out)
        } else {
            None
        }
    }

    pub fn cancel_conversion(&mut self) {
        self.job.running.store(false, Ordering::SeqCst);
    }

    /// Export the current image ASCII in the chosen format.
    pub fn export_image(&mut self, fmt: &str) {
        let frame = match &self.image_ascii {
            Some(f) => f,
            None => {
                self.set_status("No ASCII image to export.");
                return;
            }
        };
        let suggested = format!("ascii.{}", fmt);
        if let Some(path) = rfd::FileDialog::new().set_file_name(&suggested).save_file() {
            let res = match fmt {
                "txt" => export::export_txt(frame, &path),
                "png" => export::export_png(frame, &self.settings.conversion, &path),
                "html" => export::export_html(frame, &self.settings.conversion, &path),
                "svg" => export::export_svg(frame, &self.settings.conversion, &path),
                _ => {
                    self.set_status(format!("Unsupported image format: {}", fmt));
                    return;
                }
            };
            match res {
                Ok(()) => self.set_status(format!("Exported to {}", path.display())),
                Err(e) => self.set_status(format!("Export failed: {}", e)),
            }
        }
    }

    /// Convert full video and store frames for export.
    pub fn prepare_export_frames(&mut self) -> Option<Vec<crate::converter::AsciiFrame>> {
        self.convert_full_video()
    }

    /// Export the converted video frames to MP4 or GIF.
    pub fn export_video(&mut self, fmt: &str) {
        let frames = match &self.export_frames {
            Some(f) => f.clone(),
            None => match self.convert_full_video() {
                Some(f) => {
                    self.export_frames = Some(f.clone());
                    f
                }
                None => {
                    self.set_status("No video frames to export.");
                    return;
                }
            },
        };
        let suggested = format!("ascii.{}", fmt);
        if let Some(path) = rfd::FileDialog::new().set_file_name(&suggested).save_file() {
            match export::export_video(&frames, &self.settings.conversion, &path) {
                Ok(()) => self.set_status(format!("Exported video to {}", path.display())),
                Err(e) => self.set_status(format!("Video export failed: {}", e)),
            }
        }
    }

    /// Export video as a TXT frame sequence (one file per frame).
    pub fn export_video_txt(&mut self) {
        let frames = match &self.export_frames {
            Some(f) => f.clone(),
            None => match self.convert_full_video() {
                Some(f) => {
                    self.export_frames = Some(f.clone());
                    f
                }
                None => {
                    self.set_status("No video frames to export.");
                    return;
                }
            },
        };
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            let mut ok = 0;
            for (i, frame) in frames.iter().enumerate() {
                let path = dir.join(format!("frame_{:06}.txt", i));
                if export::export_txt(frame, &path).is_ok() {
                    ok += 1;
                }
            }
            self.set_status(format!("Exported {} TXT frames", ok));
        }
    }

    /// Upload an image::RgbImage to an egui texture.
    pub fn upload_texture(ctx: &egui::Context, label: &str, img: &image::RgbImage) -> TextureHandle {
        let (w, h) = img.dimensions();
        let mut pixels = Vec::with_capacity((w * h) as usize * 4);
        for p in img.pixels() {
            pixels.push(p.0[0]);
            pixels.push(p.0[1]);
            pixels.push(p.0[2]);
            pixels.push(255);
        }
        let color_image = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pixels);
        ctx.load_texture(label, color_image, TextureOptions::default())
    }

    /// Update the ascii texture from current image_ascii.
    pub fn ensure_ascii_texture(&mut self, ctx: &egui::Context) {
        if self.ascii_texture.is_none() {
            if let Some(frame) = &self.image_ascii {
                let rgb = export::render_to_rgb(frame, &self.settings.conversion);
                self.ascii_texture = Some(Self::upload_texture(ctx, "ascii_preview", &rgb));
            }
        }
    }

    /// Update the original image texture.
    pub fn ensure_original_texture(&mut self, ctx: &egui::Context) {
        if self.original_texture.is_none() {
            if let Some(img) = &self.loaded_image {
                self.original_texture = Some(Self::upload_texture(ctx, "original_preview", &img.image));
            }
        }
    }

    /// Update video preview texture for current frame index.
    /// Only re-uploads when the frame index actually changed.
    pub fn ensure_video_texture(&mut self, ctx: &egui::Context) {
        if let Some(preview) = &self.video_preview {
            if self.last_video_index == Some(preview.current_index) {
                return;
            }
            if let Some((_, frame)) = preview.frames.get(preview.current_index) {
                let rgb = export::render_to_rgb(frame, &self.settings.conversion);
                let tex = Self::upload_texture(ctx, &format!("video_preview_{}", preview.current_index), &rgb);
                self.video_frame_texture = Some(tex);
                self.last_video_index = Some(preview.current_index);
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Only recompute the ASCII output when conversion settings actually changed.
        // This prevents re-converting + re-uploading textures every single frame.
        if self.settings.conversion != self.last_settings {
            self.last_settings = self.settings.conversion.clone();
            self.recompute_image_ascii();
            self.ascii_texture = None; // force texture re-upload next frame
        }

        // Reapply fonts if settings changed is handled manually.
        crate::gui::draw_ui(self, ctx);

        // Handle video playback ticking
        if self.mode == AppMode::Video {
            if let Some(preview) = self.video_preview.as_mut() {
                if preview.playing {
                    let now = std::time::Instant::now();
                    let dt = now.duration_since(preview.last_tick).as_secs_f32();
                    let interval = 1.0 / (preview.fps * self.settings.conversion.video_speed).max(0.1);
                    if dt >= interval {
                        preview.last_tick = now;
                        preview.current_index += 1;
                        if preview.current_index >= preview.frames.len() {
                            preview.current_index = 0;
                        }
                        // request repaint for animation
                        ctx.request_repaint_after(std::time::Duration::from_millis(
                            (interval * 1000.0) as u64,
                        ));
                    }
                }
            }
        }

    }
}
