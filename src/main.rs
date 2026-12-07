mod app;
mod converter;
mod export;
mod fonts;
mod gui;
mod image;
mod settings;
mod video;

use eframe::egui;

fn main() -> eframe::Result {
    eframe::run_native(
        "ASCIFY",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
