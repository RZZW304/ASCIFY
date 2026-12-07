#![allow(dead_code)]

mod app;
mod converter;
mod export;
mod fonts;
mod gui;
mod image;
mod settings;
mod video;

fn main() -> eframe::Result {
    eframe::run_native(
        "ASCIFY",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([1400.0, 900.0]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
