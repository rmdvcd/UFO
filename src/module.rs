use crate::config::Config;
use crate::state::AppState;
use eframe::egui::Ui;

/// Shared context handed to every module each frame.
pub struct ModuleCtx<'a> {
    pub state: &'a mut AppState,
    pub config: &'a mut Config,
    pub time_secs: f64,
}

/// A single page/tool that lives inside the notch.
pub trait Module {
    fn id(&self) -> &'static str;
    fn title(&self) -> &'static str;
    #[allow(dead_code)]
    fn icon(&self) -> &'static str {
        "•"
    }
    /// Called once per frame for background work (timers, refresh, etc.).
    fn update(&mut self, _dt: f32, _ctx: &mut ModuleCtx) {}
    /// Small presentation shown in the collapsed pill.
    fn render_collapsed(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx);
    /// Full presentation shown when the notch is expanded.
    fn render_expanded(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx);
}
