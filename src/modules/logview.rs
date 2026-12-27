use eframe::egui::{RichText, ScrollArea, TextEdit, Ui};
use crate::module::{Module, ModuleCtx};

pub struct LogView {
    path: String,
    lines: Vec<String>,
    enabled: bool,
    acc: f32,
}

impl LogView {
    pub fn new() -> Self {
        Self {
            path: String::new(),
            lines: Vec::new(),
            enabled: false,
            acc: 0.0,
        }
    }
    fn tail(&mut self) {
        match std::fs::read_to_string(&self.path) {
            Ok(content) => {
                let all: Vec<&str> = content.lines().collect();
                let start = all.len().saturating_sub(300);
                self.lines = all[start..].iter().map(|s| s.to_string()).collect();
            }
            Err(_) => {
                self.lines = vec!["(cannot read file)".to_string()];
            }
        }
    }
}

impl Module for LogView {
    fn id(&self) -> &'static str {
        "logview"
    }
    fn title(&self) -> &'static str {
        "Log Viewer"
    }
    fn icon(&self) -> &'static str {
        "📜"
    }
    fn update(&mut self, dt: f32, _ctx: &mut ModuleCtx) {
        if self.enabled {
            self.acc += dt;
            if self.acc >= 1.0 {
                self.acc = 0.0;
                self.tail();
            }
        }
    }
    fn render_collapsed(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        ui.label("logs");
    }
    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        ui.horizontal(|ui| {
            ui.label("Path:");
            ui.add(
                TextEdit::singleline(&mut self.path)
                    .desired_width(240.0)
                    .hint_text("/var/log/system.log"),
            );
            let label = if self.enabled { "Stop" } else { "Tail" };
            if ui.button(label).clicked() {
                self.enabled = !self.enabled;
                if self.enabled {
                    self.tail();
                }
            }
        });
        ui.separator();
        ScrollArea::vertical()
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for l in &self.lines {
                    ui.monospace(RichText::new(l).small());
                }
            });
    }
}
