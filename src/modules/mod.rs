use crate::module::Module;

pub mod clock;
pub mod logview;
pub mod settings;
pub mod snippets;
pub mod sysmon;
pub mod terminal;

/// Wire up all available modules. Add a new tool by implementing `Module`
/// in its own file and pushing `Box::new(<your_module>::new())` here.
pub fn build_modules() -> Vec<Box<dyn Module>> {
    vec![
        Box::new(clock::Clock::new()),
        Box::new(sysmon::SysMon::new()),
        Box::new(terminal::Terminal::new()),
        Box::new(logview::LogView::new()),
        Box::new(snippets::Snippets::new()),
        Box::new(settings::Settings::new()),
    ]
}
