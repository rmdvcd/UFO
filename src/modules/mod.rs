use crate::module::Module;

pub mod clock;
pub mod downloads;
pub mod files;
pub mod gpu;
pub mod hardware;
pub mod logview;
pub mod player;
pub mod settings;
pub mod snippets;
pub mod sysmon;
pub mod system_ui;
pub mod terminal;

/// Wire up all available modules. Add a new tool by implementing `Module`
/// in its own file and pushing `Box::new(<your_module>::new())` here.
pub fn build_modules() -> Vec<Box<dyn Module>> {
    vec![
        Box::new(clock::Clock::new()),
        Box::new(sysmon::SysMon::new()),
        Box::new(gpu::Gpu::new()),
        Box::new(hardware::Hardware::new()),
        Box::new(player::Player::new()),
        Box::new(files::Files::new()),
        Box::new(downloads::Downloads::new()),
        Box::new(terminal::Terminal::new()),
        Box::new(logview::LogView::new()),
        Box::new(snippets::Snippets::new()),
        Box::new(system_ui::SystemUi::new()),
        Box::new(settings::Settings::new()),
    ]
}
