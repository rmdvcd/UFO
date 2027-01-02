// UFO intentionally supports Windows and Linux only.
#[cfg(not(any(windows, target_os = "linux")))]
compile_error!("UFO supports Windows and Linux only.");

mod app;
mod cmd;
mod config;
mod module;
mod modules;
mod paths;
mod state;
mod theme;
mod util;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("UFO")
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_inner_size(egui::vec2(
                config::COLLAPSED_WIDTH,
                config::MIN_COLLAPSED_HEIGHT,
            ))
            .with_min_inner_size(egui::vec2(
                config::COLLAPSED_WIDTH,
                config::MIN_COLLAPSED_HEIGHT,
            )),
        ..Default::default()
    };

    eframe::run_native(
        "UFO",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
