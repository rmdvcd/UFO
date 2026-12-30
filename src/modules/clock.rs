use crate::module::{Module, ModuleCtx};
use crate::theme;
use chrono::Local;
use eframe::egui::Ui;

pub struct Clock;

impl Clock {
    pub fn new() -> Self {
        Self
    }
}

fn utc_offset_label() -> String {
    let seconds = Local::now().offset().local_minus_utc();
    let sign = if seconds >= 0 { '+' } else { '-' };
    let abs = seconds.abs();
    format!("UTC{}{:02}:{:02}", sign, abs / 3600, (abs % 3600) / 60)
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
        theme::label(
            ui,
            now.format("%I:%M %p").to_string().to_uppercase(),
            theme::semibold(14.0),
            theme::TEXT,
        );
    }
    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let now = Local::now();
        let top_gap = (ui.available_height() * 0.25).max(8.0);
        ui.add_space(top_gap);
        ui.vertical_centered(|ui| {
            theme::label(
                ui,
                now.format("%H:%M").to_string(),
                theme::semibold(68.0),
                theme::TEXT,
            );
            ui.add_space(2.0);
            theme::label(
                ui,
                now.format("%A, %B %d").to_string(),
                theme::regular(15.0),
                theme::TEXT_2,
            );
            ui.add_space(14.0);
            theme::chip(
                ui,
                &format!("Local time · {}", utc_offset_label()),
                theme::TEXT_2,
                theme::SURFACE,
            );
        });
    }
}
