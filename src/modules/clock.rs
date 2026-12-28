use crate::module::{Module, ModuleCtx};
use chrono::Local;
use eframe::egui::{RichText, Ui};

pub struct Clock;

impl Clock {
    pub fn new() -> Self {
        Self
    }
}

impl Module for Clock {
    fn id(&self) -> &'static str {
        "clock"
    }
    fn title(&self) -> &'static str {
        "Clock"
    }
    fn icon(&self) -> &'static str {
        "🕒"
    }
    fn render_collapsed(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let now = Local::now();
        ui.label(RichText::new(now.format("%H:%M").to_string()).strong());
    }
    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let now = Local::now();
        ui.heading(now.format("%A, %B %d").to_string());
        ui.label(
            RichText::new(now.format("%H:%M:%S").to_string())
                .size(28.0)
                .strong(),
        );
        ui.label(now.format("%Y-%m-%d %H:%M:%S %z").to_string());
    }
}
