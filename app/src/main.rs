mod app;
mod audio;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 320.0]),
        ..Default::default()
    };

    eframe::run_native(
        "HardForge",
        options,
        Box::new(|_cc| Ok(Box::new(app::HardForgeApp::new()))),
    )
}
