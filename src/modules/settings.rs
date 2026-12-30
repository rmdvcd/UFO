use crate::config::{MAX_WIDTH, MIN_WIDTH};
use crate::module::{Module, ModuleCtx};
use crate::theme;
use eframe::egui::{Align, Layout, ScrollArea, Ui, ViewportCommand};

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
        theme::label(ui, "Settings", theme::semibold(14.0), theme::TEXT);
    }
    fn render_expanded(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx) {
        let width = ui.available_width();
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 4.0;
                theme::section_label(ui, "Window");
                theme::card(ui, |ui| {
                    let slider_width = ui.available_width();

                    ui.horizontal(|ui| {
                        theme::label(ui, "Width", theme::regular(13.0), theme::TEXT);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            theme::label(
                                ui,
                                format!("{:.0} px", ctx.config.width),
                                theme::semibold(12.0),
                                theme::TEXT_2,
                            );
                        });
                    });
                    ui.add_space(2.0);
                    theme::slider(
                        ui,
                        &mut ctx.config.width,
                        MIN_WIDTH..=MAX_WIDTH,
                        slider_width,
                    );

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        theme::label(ui, "Expanded height", theme::regular(13.0), theme::TEXT);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            theme::label(
                                ui,
                                format!("{:.0} px", ctx.config.expanded_h),
                                theme::semibold(12.0),
                                theme::TEXT_2,
                            );
                        });
                    });
                    ui.add_space(2.0);
                    theme::slider(ui, &mut ctx.config.expanded_h, 240.0..=800.0, slider_width);

                    ui.add_space(8.0);
                    theme::divider(ui);
                    ui.add_space(2.0);
                    theme::setting_row(
                        ui,
                        "Click-through",
                        "Ignore pointer input while collapsed (see README)",
                        |ui| theme::toggle(ui, &mut ctx.config.click_through),
                    );
                });

                ui.add_space(4.0);
                theme::section_label(ui, "Data");
                theme::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        if theme::button(ui, "Save now", theme::ButtonKind::Secondary).clicked() {
                            ctx.config.save();
                        }
                        if theme::button(ui, "Reset data", theme::ButtonKind::Danger).clicked() {
                            ctx.state.snippets.clear();
                            ctx.state.save();
                        }
                        if theme::button(ui, "Quit", theme::ButtonKind::Danger).clicked() {
                            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                        }
                    });
                });

                ui.add_space(8.0);
                theme::label(
                    ui,
                    "UFO 0.1 · Rust + egui · Nusa-inspired notch",
                    theme::regular(10.5),
                    theme::TEXT_3,
                );
            });
    }
}
