use std::path::PathBuf;

/// Directory where `config.json` and `state.json` are stored.
pub fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("", "", "UFO")
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}
