//! Graphical user interface built with egui.

use crate::app::App;
use crate::settings::{
    AppMode, CharacterSet, ColorMode, ColorPreset, DensityPreset, FontStyle, RgbColor,
};
use egui::*;

pub fn draw_ui(app: &mut App, ctx: &Context) {
    // Drag-and-drop handling (via raw input, rebuilt each frame by egui).
    for file in ctx.input(|i| i.raw.dropped_files.clone()) {
        if let Some(path) = file.path {
            if is_video_ext(&path) {
                app.open_video(&path);
            } else if crate::image::is_supported_image(&path) {
                app.open_image(&path);
            }
        }
    }

    TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
        draw_bottom_panel(app, ui);
    });

    SidePanel::left("left_panel").default_width(260.0).show(ctx, |ui| {
        draw_sidebar(app, ui);
    });

    CentralPanel::default().show(ctx, |ui| {
        draw_central(app, ui);
    });
}

fn is_video_ext(path: &std::path::Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str(),
        "mp4" | "mkv" | "avi" | "mov" | "webm"
    )
}

fn draw_bottom_panel(app: &mut App, ui: &mut Ui) {
    ui.separator();
    ui.horizontal(|ui| {
        if let Some(path) = &app.settings.last_input_path {
            ui.label(ec("File: "));
            ui.monospace(path.as_str());
        }
    });
    if app.job.running.load(std::sync::atomic::Ordering::SeqCst) {
        ui.horizontal(|ui| {
            ui.label(ec("Progress: "));
            let progress = *app.job.progress.lock().unwrap();
            ui.add(ProgressBar::new(progress).desired_width(200.0));
            if ui.button(ec("Cancel")).clicked() {
                app.cancel_conversion();
            }
            ui.separator();
            ui.label(ec(&*app.job.status.lock().unwrap()));
        });
    } else {
        ui.horizontal(|ui| {
            ui.label(ec("Status: "));
            ui.label(&app.status_message);
        });
    }
}

fn draw_sidebar(app: &mut App, ui: &mut Ui) {
    ui.heading(ec("ASCIFY"));
    ui.separator();

    // Mode
    ui.group(|ui| {
        ui.label(ec("Mode"));
        ui.radio_value(&mut app.mode, AppMode::Image, ec("Image"));
        ui.radio_value(&mut app.mode, AppMode::Video, ec("Video"));
    });

    ui.separator();

    // Open file
    if ui.button(ec("Open file…")).clicked() {
        if let Some(path) = rfd::FileDialog::new().pick_file() {
            if is_video_ext(&path) {
                app.open_video(&path);
            } else {
                app.open_image(&path);
            }
        }
    }
    ui.label(ec("Supports drag & drop."));
    ui.separator();

    // Character density
    ui.collapsing(ec("Character density"), |ui| {
        ui.horizontal(|ui| {
            for preset in [
                DensityPreset::VeryLow,
                DensityPreset::Low,
                DensityPreset::Medium,
                DensityPreset::High,
                DensityPreset::Maximum,
            ] {
                if ui
                    .selectable_label(
                        app.settings.conversion.density_preset == preset,
                        ec(preset.label()),
                    )
                    .clicked()
                {
                    app.settings.conversion.density_preset = preset;
                    app.settings.conversion.apply_color_preset();
                }
            }
        });
        ui.add(
            Slider::new(
                &mut app.settings.conversion.custom_density_count,
                1..=256,
            )
            .text(ec("Custom count")),
        );
        ui.checkbox(
            &mut app.settings.conversion.reverse_mapping,
            ec("Reverse mapping"),
        );
    });

    ui.separator();

    // Character set
    ui.collapsing(ec("Character set"), |ui| {
        ui.label(ec("Alphabet"));
        egui::ComboBox::from_id_salt("charset")
            .selected_text(app.settings.conversion.character_set.label())
            .show_ui(ui, |ui| {
                for set in [
                    CharacterSet::Classic,
                    CharacterSet::Extended,
                    CharacterSet::Binary,
                    CharacterSet::Matrix,
                    CharacterSet::Blocks,
                    CharacterSet::Numbers,
                    CharacterSet::Letters,
                    CharacterSet::Hacker,
                    CharacterSet::Symbols,
                ] {
                    if ui
                        .selectable_label(
                            app.settings.conversion.character_set == set,
                            ec(set.label()),
                        )
                        .clicked()
                    {
                        app.settings.conversion.character_set = set.clone();
                    }
                }
                if ui
                    .selectable_label(
                        matches!(app.settings.conversion.character_set, CharacterSet::Custom(_)),
                        ec("Custom"),
                    )
                    .clicked()
                {
                    app.settings.conversion.character_set =
                        CharacterSet::Custom(app.settings.conversion.custom_chars.clone());
                }
            });
        ui.text_edit_singleline(&mut app.settings.conversion.custom_chars);
        ui.label(ec("Alphabet preview:"));
        ui.monospace(app.settings.conversion.alphabet());
    });

    ui.separator();

    // Font selection
    ui.collapsing(ec("Font"), |ui| {
        ui.label(ec("Style"));
        egui::ComboBox::from_id_salt("font")
            .selected_text(app.settings.conversion.font_style.label())
            .show_ui(ui, |ui| {
                for style in FontStyle::all() {
                    if ui
                        .selectable_label(
                            app.settings.conversion.font_style == *style,
                            ec(style.label()),
                        )
                        .clicked()
                    {
                        app.settings.conversion.font_style = *style;
                    }
                }
            });
        ui.add(
            Slider::new(&mut app.settings.conversion.font_size, 8.0..=72.0)
                .text(ec("Size")),
        );
        ui.checkbox(
            &mut app.settings.conversion.bold_font,
            ec("Bold"),
        );

        // Font gallery: small preview of every font
        ui.separator();
        ui.label(ec("Font gallery"));
        ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
            Grid::new("font_gallery").num_columns(4).striped(true).show(ui, |ui| {
                for style in FontStyle::all() {
                    let fid = app.fonts.font_id(*style, 16.0, app.settings.conversion.bold_font);
                    ui.vertical_centered(|ui| {
                        ui.add(Label::new(ec(style.preview_text()).font(fid)));
                        ui.label(ec(style.label()));
                    });
                    ui.end_row();
                }
            });
        });

        // Large preview
        ui.separator();
        ui.label(ec("Preview"));
        let preview_fid = app
            .fonts
            .font_id(app.settings.conversion.font_style, app.settings.conversion.font_size, app.settings.conversion.bold_font);
        let preview_text = app.settings.conversion.alphabet();
        let preview_chars: String = preview_text.chars().take(24).collect();
        ui.add(Label::new(ec(&preview_chars).font(preview_fid)));
        ui.label(ec("ABCDEF abcdef 0123456789"));
    });

    ui.separator();

    // Color mode
    ui.collapsing(ec("Color"), |ui| {
        ui.radio_value(
            &mut app.settings.conversion.color_mode,
            ColorMode::Monochrome,
            ec("Monochrome"),
        );
        ui.radio_value(
            &mut app.settings.conversion.color_mode,
            ColorMode::FullColor,
            ec("Full Color"),
        );
        egui::ComboBox::from_id_salt("color_preset")
            .selected_text(app.settings.conversion.color_preset.label())
            .show_ui(ui, |ui| {
                for preset in [
                    ColorPreset::Classic,
                    ColorPreset::MatrixGreen,
                    ColorPreset::Amber,
                    ColorPreset::FullColor,
                    ColorPreset::Custom,
                ] {
                    if ui
                        .selectable_label(
                            app.settings.conversion.color_preset == preset,
                            ec(preset.label()),
                        )
                        .clicked()
                    {
                        app.settings.conversion.color_preset = preset;
                        app.settings.conversion.apply_color_preset();
                    }
                }
            });
        ui.horizontal(|ui| {
            ui.label(ec("Foreground"));
            let c = app.settings.conversion.foreground_color;
            let mut fg = [
                c.r as f32 / 255.0,
                c.g as f32 / 255.0,
                c.b as f32 / 255.0,
                1.0,
            ];
            if ui.color_edit_button_rgba_premultiplied(&mut fg).changed() {
                app.settings.conversion.foreground_color = RgbColor::new(
                    (fg[0].clamp(0.0, 1.0) * 255.0) as u8,
                    (fg[1].clamp(0.0, 1.0) * 255.0) as u8,
                    (fg[2].clamp(0.0, 1.0) * 255.0) as u8,
                );
            }
        });
        ui.horizontal(|ui| {
            ui.label(ec("Background"));
            let c = app.settings.conversion.background_color;
            let mut bg = [
                c.r as f32 / 255.0,
                c.g as f32 / 255.0,
                c.b as f32 / 255.0,
                1.0,
            ];
            if ui.color_edit_button_rgba_premultiplied(&mut bg).changed() {
                app.settings.conversion.background_color = RgbColor::new(
                    (bg[0].clamp(0.0, 1.0) * 255.0) as u8,
                    (bg[1].clamp(0.0, 1.0) * 255.0) as u8,
                    (bg[2].clamp(0.0, 1.0) * 255.0) as u8,
                );
            }
        });
    });

    ui.separator();

    // Output resolution
    ui.collapsing(ec("Output resolution"), |ui| {
        ui.add(
            Slider::new(&mut app.settings.conversion.output_width, 10..=400)
                .text(ec("Width")),
        );
        ui.add(
            Slider::new(&mut app.settings.conversion.output_height, 10..=400)
                .text(ec("Height")),
        );
        ui.checkbox(
            &mut app.settings.conversion.preserve_aspect_ratio,
            ec("Preserve aspect ratio"),
        );
        ui.add(
            Slider::new(&mut app.settings.conversion.char_aspect_ratio, 0.1..=2.0)
                .text(ec("Char aspect (h/w)")),
        );
    });

    if app.mode == AppMode::Video {
        ui.separator();
        ui.collapsing(ec("Video"), |ui| {
            ui.add(
                Slider::new(&mut app.settings.conversion.video_fps, 1.0..=60.0)
                    .text(ec("Output FPS")),
            );
            ui.add(
                Slider::new(&mut app.settings.conversion.video_speed, 0.1..=2.0)
                    .text(ec("Playback speed")),
            );
        });
    }

    ui.separator();

    // Export
    ui.group(|ui| {
        ui.label(ec("Export"));
        ui.horizontal(|ui| {
            if app.mode == AppMode::Image {
                if ui.button(ec("TXT")).clicked() {
                    app.export_image("txt");
                }
                if ui.button(ec("PNG")).clicked() {
                    app.export_image("png");
                }
                if ui.button(ec("HTML")).clicked() {
                    app.export_image("html");
                }
                if ui.button(ec("SVG")).clicked() {
                    app.export_image("svg");
                }
            } else {
                if ui.button(ec("MP4")).clicked() {
                    app.export_video("mp4");
                }
                if ui.button(ec("GIF")).clicked() {
                    app.export_video("gif");
                }
                if ui.button(ec("TXT frames")).clicked() {
                    app.export_video_txt();
                }
            }
        });
    });
}

fn draw_central(app: &mut App, ui: &mut Ui) {
    match app.mode {
        AppMode::Image => draw_image_central(app, ui),
        AppMode::Video => draw_video_central(app, ui),
    }
}

fn draw_image_central(app: &mut App, ui: &mut Ui) {
    ui.heading(ec("Image to ASCII"));
    ui.separator();

    if app.loaded_image.is_none() {
        ui.centered_and_justified(|ui| {
            ui.label(ec("Open an image or video to get started."));
        });
        return;
    }

    // Recompute only happens in App::update when settings actually change.
    app.ensure_original_texture(ui.ctx());
    app.ensure_ascii_texture(ui.ctx());

    ui.horizontal(|ui| {
        // Original preview
        ui.vertical(|ui| {
            ui.label(ec("Original"));
            if let Some(tex) = &app.original_texture {
                let avail = ui.available_size_before_wrap();
                ui.add(
                    egui::Image::new(tex)
                        .max_size(avail)
                        .fit_to_original_size(1.0),
                );
            } else if let Some(img) = &app.loaded_image {
                ui.label(ec(format!("{}x{}", img.width, img.height)));
            }
        });
        ui.separator();
        // ASCII preview
        ui.vertical(|ui| {
            ui.label(ec("ASCII output"));
            if let Some(tex) = &app.ascii_texture {
                let avail = ui.available_size_before_wrap();
                ui.add(
                    egui::Image::new(tex)
                        .max_size(avail)
                        .fit_to_original_size(1.0),
                );
            } else {
                ui.label(ec("Generating..."));
            }
        });
    });

    ui.separator();
    if let Some(frame) = &app.image_ascii {
        ui.label(ec(format!(
            "ASCII size: {}x{}  chars: {}",
            frame.width,
            frame.height,
            frame.char_count()
        )));
    }
}

fn draw_video_central(app: &mut App, ui: &mut Ui) {
    ui.heading(ec("Video to ASCII"));
    ui.separator();

    if app.video_decoder.is_none() {
        ui.centered_and_justified(|ui| {
            ui.label(ec("Open a video file to get started."));
        });
        return;
    }

    app.ensure_video_texture(ui.ctx());

    // Video preview
    if let Some(tex) = &app.video_frame_texture {
        let avail = ui.available_size_before_wrap();
        ui.add(
            egui::Image::new(tex)
                .max_size(avail)
                .fit_to_original_size(1.0),
        );
    } else {
        ui.label(ec("Decoding frame..."));
    }

    ui.separator();

    // Playback controls
    ui.horizontal(|ui| {
        let playing = app
            .video_preview
            .as_ref()
            .map(|p| p.playing)
            .unwrap_or(false);
        let btn = if playing { ec("Pause") } else { ec("Play") };
        if ui.button(btn).clicked() {
            if let Some(p) = app.video_preview.as_mut() {
                p.playing = !playing;
                p.last_tick = std::time::Instant::now();
            }
        }
        if ui.button(ec("Restart")).clicked() {
            if let Some(p) = app.video_preview.as_mut() {
                p.current_index = 0;
            }
        }
        ui.separator();
        ui.label(ec("Frame: "));
        if let Some(p) = &app.video_preview {
            ui.label(ec(format!("{} / {}", p.current_index + 1, p.frames.len())));
        }
        ui.separator();
        ui.label(ec("Seconds: "));
        if let Some(p) = &app.video_preview {
            if let Some((t, _)) = p.frames.get(p.current_index) {
                ui.label(ec(format!("{:.2}", t)));
            }
        }
    });

    // Timeline slider
    if let Some(p) = app.video_preview.as_mut() {
        let mut idx = p.current_index as f32;
        ui.add(Slider::new(&mut idx, 0.0..=(p.frames.len() - 1) as f32).integer());
        p.current_index = idx as usize;
        if p.current_index >= p.frames.len() {
            p.current_index = p.frames.len() - 1;
        }
    }

    ui.separator();
    ui.horizontal(|ui| {
        if ui.button(ec("Rebuild preview")).clicked() {
            app.rebuild_video_preview();
        }
        if ui.button(ec("Convert full video")).clicked() {
            app.convert_full_video();
        }
        if let Some(frames) = &app.export_frames {
            ui.label(ec(format!("{} frames ready for export", frames.len())));
        }
    });

    if let Some(info) = &app.video_info {
        ui.label(ec(format!(
            "{}x{}  {:.1} fps  {:.1}s",
            info.width, info.height, info.fps, info.duration_secs
        )));
    }
}

fn ec(s: impl Into<egui::RichText>) -> egui::RichText {
    s.into()
}

pub fn settings_changed(app: &App) -> bool {
    // Placeholder; actual change detection handled via recompute calls.
    let _ = app;
    false
}

mod color_helpers {
    use crate::settings::RgbColor;
    impl RgbColor {
        pub fn to_rgba_f32(self) -> [f32; 4] {
            [
                self.r as f32 / 255.0,
                self.g as f32 / 255.0,
                self.b as f32 / 255.0,
                1.0,
            ]
        }
        pub fn from_rgba_f32(v: [f32; 4]) -> Self {
            Self::new(
                (v[0].clamp(0.0, 1.0) * 255.0) as u8,
                (v[1].clamp(0.0, 1.0) * 255.0) as u8,
                (v[2].clamp(0.0, 1.0) * 255.0) as u8,
            )
        }
    }
}
