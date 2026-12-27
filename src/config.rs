use serde::{Deserialize, Serialize};
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("", "", "UFO")
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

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
            width: 520.0,
            collapsed_h: 42.0,
            expanded_h: 470.0,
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
        assert_eq!(c.width, 520.0);
        assert_eq!(c.collapsed_h, 42.0);
        assert_eq!(c.expanded_h, 470.0);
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
