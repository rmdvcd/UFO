use crate::module::{Module, ModuleCtx};
use crate::state::Snippet;
use crate::theme::{self, Icon};
use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, Rounding, ScrollArea, Ui};

pub struct Snippets {
    adding: bool,
    new_title: String,
    new_body: String,
    new_tags: String,
}

impl Snippets {
    pub fn new() -> Self {
        Self {
            adding: false,
            new_title: String::new(),
            new_body: String::new(),
            new_tags: String::new(),
        }
    }
}

impl Module for Snippets {
    fn id(&self) -> &'static str {
        "snippets"
    }
    fn title(&self) -> &'static str {
        "Snippets"
    }
    fn icon(&self) -> &'static str {
        "📋"
    }
    fn render_collapsed(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx) {
        let count = ctx.state.snippets.len();
        let text = if count == 1 {
            "1 snippet".to_string()
        } else {
            format!("{count} snippets")
        };
        theme::label(ui, text, theme::semibold(14.0), theme::TEXT);
    }
    fn render_expanded(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx) {
        let width = ui.available_width();

        if !self.adding && ctx.state.snippets.is_empty() {
            let height = (ui.available_height() - 8.0).max(136.0);
            let resp = theme::empty_state(
                ui,
                height,
                Icon::Plus,
                theme::YELLOW,
                "No snippets.",
                "Save code and text you reuse.",
            );
            if resp.clicked() {
                self.adding = true;
            }
            return;
        }

        if self.adding {
            theme::card(ui, |ui| {
                let field_width = ui.available_width();
                theme::text_field(ui, &mut self.new_title, "Title", field_width);
                ui.add_space(6.0);
                theme::multiline_field(ui, &mut self.new_body, "Body", field_width, 3);
                ui.add_space(6.0);
                theme::text_field(
                    ui,
                    &mut self.new_tags,
                    "Tags (comma separated)",
                    field_width,
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if theme::button(ui, "Save", theme::ButtonKind::Primary).clicked()
                        && !self.new_title.trim().is_empty()
                    {
                        ctx.state.snippets.push(Snippet {
                            id: format!("s{}_{}", ctx.time_secs as u64, ctx.state.snippets.len()),
                            title: self.new_title.trim().to_string(),
                            body: self.new_body.clone(),
                            tags: self.new_tags.clone(),
                        });
                        self.new_title.clear();
                        self.new_body.clear();
                        self.new_tags.clear();
                        self.adding = false;
                        ctx.state.save();
                    }
                    if theme::button(ui, "Cancel", theme::ButtonKind::Ghost).clicked() {
                        self.adding = false;
                    }
                });
            });
            ui.add_space(8.0);
        } else {
            ui.horizontal(|ui| {
                let count = ctx.state.snippets.len();
                let text = if count == 1 {
                    "1 snippet saved".to_string()
                } else {
                    format!("{count} snippets saved")
                };
                theme::label(ui, text, theme::regular(12.0), theme::TEXT_2);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::circle_button(ui, Icon::Plus, 28.0, theme::YELLOW)
                        .on_hover_text("New snippet")
                        .clicked()
                    {
                        self.adding = true;
                    }
                    theme::label(ui, "Add snippet", theme::regular(12.0), theme::TEXT_2);
                });
            });
            ui.add_space(2.0);
        }

        let mut to_remove: Option<usize> = None;
        let list_height = ui.available_height().max(60.0);
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(list_height)
            .show(ui, |ui| {
                ui.set_width(width);
                for (i, s) in ctx.state.snippets.iter().enumerate() {
                    Frame::none()
                        .fill(theme::SURFACE)
                        .rounding(Rounding::same(12.0))
                        .inner_margin(Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.set_min_width((width - 24.0).max(20.0));
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&s.title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::TEXT),
                                    )
                                    .truncate()
                                    .selectable(false),
                                );
                                for tag in
                                    s.tags.split(',').map(str::trim).filter(|t| !t.is_empty())
                                {
                                    theme::chip(ui, tag, theme::TEXT_2, theme::SURFACE_2);
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if theme::icon_button(ui, Icon::Trash, 22.0, false)
                                        .on_hover_text("Delete")
                                        .clicked()
                                    {
                                        to_remove = Some(i);
                                    }
                                    if theme::icon_button(ui, Icon::Copy, 22.0, false)
                                        .on_hover_text("Copy")
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(s.body.clone());
                                    }
                                });
                            });
                            if !s.body.trim().is_empty() {
                                ui.add_space(4.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&s.body)
                                            .font(theme::mono(11.5))
                                            .color(theme::TEXT_2),
                                    )
                                    .selectable(false),
                                );
                            }
                        });
                    ui.add_space(8.0);
                }
            });
        if let Some(i) = to_remove {
            ctx.state.snippets.remove(i);
            ctx.state.save();
        }
    }
}
