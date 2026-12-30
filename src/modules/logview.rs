use crate::module::{Module, ModuleCtx};
use crate::theme;
use eframe::egui::{self, Frame, Margin, RichText, Rounding, ScrollArea, Ui};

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
        theme::label(ui, "Logs", theme::semibold(14.0), theme::TEXT);
    }
    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let width = ui.available_width();
        let input_width = (width - 68.0).max(140.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            theme::text_field(ui, &mut self.path, "Path to log file…", input_width);
            let (label, kind) = if self.enabled {
                ("Stop", theme::ButtonKind::Danger)
            } else {
                ("Tail", theme::ButtonKind::Primary)
            };
            if theme::button(ui, label, kind).clicked() {
                self.enabled = !self.enabled;
                if self.enabled {
                    self.tail();
                }
            }
        });

        ui.add_space(8.0);
        let output_height = (ui.available_height() - 22.0).max(60.0);
        if self.lines.is_empty() {
            let height = (output_height - 20.0).max(80.0);
            theme::empty_state(
                ui,
                height,
                theme::Icon::Logs,
                theme::INDIGO,
                "No lines to show",
                "Choose a log file above and press Tail.",
            );
        } else {
            Frame::none()
                .fill(theme::SURFACE)
                .rounding(Rounding::same(theme::RADIUS_CARD))
                .inner_margin(Margin::same(12.0))
                .show(ui, |ui| {
                    ui.set_width((width - 24.0).max(20.0));
                    ui.set_height((output_height - 24.0).max(20.0));
                    ScrollArea::vertical()
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for line in &self.lines {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(line)
                                            .font(theme::mono(11.5))
                                            .color(theme::TEXT_2),
                                    )
                                    .selectable(false),
                                );
                            }
                        });
                });
        }
        ui.add_space(4.0);
        theme::label(
            ui,
            if self.enabled {
                "Following · refreshed every second"
            } else {
                "Shows the last 300 lines of a file"
            },
            theme::regular(10.5),
            theme::TEXT_3,
        );
    }
}
