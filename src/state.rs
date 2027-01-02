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
    /// Media player queue (file paths). Filled from the Files module.
    #[serde(default)]
    pub playlist: Vec<String>,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_is_empty() {
        let s = AppState::default();
        assert!(s.snippets.is_empty());
        assert!(s.playlist.is_empty());
    }

    #[test]
    fn snippet_serde_roundtrip() {
        let snip = Snippet {
            id: "s1".to_string(),
            title: "hello".to_string(),
            body: "echo hi".to_string(),
            tags: "shell".to_string(),
        };
        let json = serde_json::to_string(&snip).expect("serialize snippet");
        let back: Snippet = serde_json::from_str(&json).expect("deserialize snippet");
        assert_eq!(snip.id, back.id);
        assert_eq!(snip.title, back.title);
        assert_eq!(snip.body, back.body);
        assert_eq!(snip.tags, back.tags);
    }

    #[test]
    fn appstate_serde_roundtrip() {
        let mut s = AppState::default();
        s.snippets.push(Snippet {
            id: "s1".to_string(),
            title: "t".to_string(),
            body: "b".to_string(),
            tags: String::new(),
        });
        s.playlist.push("/music/a.mp3".to_string());
        let json = serde_json::to_string(&s).expect("serialize state");
        let back: AppState = serde_json::from_str(&json).expect("deserialize state");
        assert_eq!(s.snippets.len(), back.snippets.len());
        assert_eq!(s.snippets[0].title, back.snippets[0].title);
        assert_eq!(back.playlist, s.playlist);
    }

    #[test]
    fn playlist_defaults_when_missing_from_old_files() {
        let old: AppState =
            serde_json::from_str(r#"{"snippets":[]}"#).expect("parse legacy state");
        assert!(old.playlist.is_empty());
    }
}
