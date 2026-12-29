// UFO intentionally supports Windows and Linux only.
#[cfg(not(any(windows, target_os = "linux")))]
compile_error!("UFO supports Windows and Linux only.");

mod app;
mod config;
mod module;
mod modules;
mod paths;
mod state;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("UFO")
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_inner_size(egui::vec2(520.0, 42.0))
            .with_min_inner_size(egui::vec2(config::MIN_WIDTH, 42.0)),
        ..Default::default()
    };

    eframe::run_native(
        "UFO",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
