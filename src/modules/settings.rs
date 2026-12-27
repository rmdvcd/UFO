use eframe::egui::{RichText, Slider, Ui, ViewportCommand};
use crate::module::{Module, ModuleCtx};

pub struct Settings;

impl Settings {
    pub fn new() -> Self {
        Self
    }
}

impl Module for Settings {
    fn id(&self) -> &'static str {
        "settings"
    }
    fn title(&self) -> &'static str {
        "Settings"
    }
    fn icon(&self) -> &'static str {
        "⚙"
    }
    fn render_collapsed(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        ui.label("settings");
    }
    fn render_expanded(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx) {
        ui.checkbox(
            &mut ctx.config.click_through,
            "Click-through when collapsed (needs hover layer — see README)",
        );
        ui.add(Slider::new(&mut ctx.config.width, 320.0..=900.0).text("Width"));
        ui.add(
            Slider::new(&mut ctx.config.expanded_h, 240.0..=800.0).text("Expanded height"),
        );
        ui.horizontal(|ui| {
            if ui.button("Save now").clicked() {
                ctx.config.save();
            }
            if ui.button("Reset data").clicked() {
                ctx.state.snippets.clear();
                ctx.state.save();
            }
            if ui.button("Quit").clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
        });
        ui.label(
            RichText::new("UFO — Rust + egui notch for developers on Windows and Linux")
                .weak()
                .small(),
        );
    }
}
