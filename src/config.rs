use crate::paths::data_dir;
use serde::{Deserialize, Serialize};

/// Bounds for the expanded notch width, shared by the window, Settings and layout code.
pub const MIN_WIDTH: f32 = 360.0;
pub const MAX_WIDTH: f32 = 900.0;
/// Compact pill size, flush with the top edge like a notch.
pub const COLLAPSED_WIDTH: f32 = 176.0;
pub const MIN_COLLAPSED_HEIGHT: f32 = 34.0;

pub const DEFAULT_WIDTH: f32 = 460.0;
pub const DEFAULT_COLLAPSED_H: f32 = 34.0;
pub const DEFAULT_EXPANDED_H: f32 = 440.0;

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub width: f32,
    pub collapsed_h: f32,
    pub expanded_h: f32,
    pub click_through: bool,
    pub accent: [f32; 4],
    pub start_module: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            collapsed_h: DEFAULT_COLLAPSED_H,
            expanded_h: DEFAULT_EXPANDED_H,
            click_through: false,
            accent: [0.4, 0.7, 1.0, 1.0],
            start_module: "clock".to_string(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let p = data_dir().join("config.json");
        std::fs::read_to_string(&p)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if std::fs::create_dir_all(data_dir()).is_err() {
            return;
        }
        let p = data_dir().join("config.json");
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_values() {
        let c = Config::default();
        assert_eq!(c.width, DEFAULT_WIDTH);
        assert_eq!(c.collapsed_h, DEFAULT_COLLAPSED_H);
        assert_eq!(c.expanded_h, DEFAULT_EXPANDED_H);
        assert!(!c.click_through);
        assert_eq!(c.accent, [0.4, 0.7, 1.0, 1.0]);
        assert_eq!(c.start_module, "clock");
    }

    #[test]
    fn config_serde_roundtrip() {
        let c = Config::default();
        let json = serde_json::to_string(&c).expect("serialize config");
        let back: Config = serde_json::from_str(&json).expect("deserialize config");
        assert_eq!(c.width, back.width);
        assert_eq!(c.collapsed_h, back.collapsed_h);
        assert_eq!(c.expanded_h, back.expanded_h);
        assert_eq!(c.click_through, back.click_through);
        assert_eq!(c.accent, back.accent);
        assert_eq!(c.start_module, back.start_module);
    }

    #[test]
    fn config_clone_is_equal() {
        let c = Config::default();
        let c2 = c.clone();
        assert_eq!(c.width, c2.width);
        assert_eq!(c.accent, c2.accent);
        assert_eq!(c.start_module, c2.start_module);
    }
}
