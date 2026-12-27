use eframe::egui::{Align, Layout, RichText, ScrollArea, TextEdit, Ui};
use crate::module::{Module, ModuleCtx};
use crate::state::Snippet;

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
        ui.label(format!("{} snippets", ctx.state.snippets.len()));
    }
    fn render_expanded(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx) {
        if ui.button(if self.adding { "Close" } else { "+ Add snippet" }).clicked() {
            self.adding = !self.adding;
        }
        if self.adding {
            ui.add(TextEdit::singleline(&mut self.new_title).hint_text("title"));
            ui.add(
                TextEdit::multiline(&mut self.new_body)
                    .hint_text("body")
                    .desired_rows(4),
            );
            ui.add(
                TextEdit::singleline(&mut self.new_tags).hint_text("tags (comma separated)"),
            );
            if ui.button("Save").clicked() && !self.new_title.trim().is_empty() {
                ctx.state.snippets.push(Snippet {
                    id: format!(
                        "s{}_{}",
                        ctx.time_secs as u64,
                        ctx.state.snippets.len()
                    ),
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
        }
        ui.separator();
        let mut to_remove: Option<usize> = None;
        ScrollArea::vertical().show(ui, |ui| {
            for (i, s) in ctx.state.snippets.iter().enumerate() {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong(&s.title);
                        if !s.tags.is_empty() {
                            ui.label(RichText::new(&s.tags).weak().small());
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Copy").clicked() {
                                ui.ctx().copy_text(s.body.clone());
                            }
                            if ui.button("✕").clicked() {
                                to_remove = Some(i);
                            }
                        });
                    });
                    ui.monospace(RichText::new(&s.body).small());
                });
            }
        });
        if let Some(i) = to_remove {
            ctx.state.snippets.remove(i);
            ctx.state.save();
        }
    }
}
