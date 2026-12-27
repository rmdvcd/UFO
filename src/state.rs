use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("", "", "UFO")
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Snippet {
    pub id: String,
    pub title: String,
    pub body: String,
    pub tags: String,
}

#[derive(Serialize, Deserialize, Default)]
pub struct AppState {
    pub snippets: Vec<Snippet>,
}

impl AppState {
    pub fn load() -> Self {
        let p = data_dir().join("state.json");
        std::fs::read_to_string(&p)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if std::fs::create_dir_all(data_dir()).is_err() {
            return;
        }
        let p = data_dir().join("state.json");
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, s);
        }
    }
}
