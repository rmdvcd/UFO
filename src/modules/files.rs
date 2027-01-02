use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use directories::UserDirs;
use eframe::egui::{
    self, Color32, ColorImage, RichText, ScrollArea, TextEdit, TextureHandle, TextureOptions, Ui,
};

use crate::module::{Module, ModuleCtx};
use crate::util::{file_name, fmt_bytes};

const PREVIEW_BYTES: u64 = 16 * 1024;
const THUMB_SIDE: u32 = 640;
const IMAGE_EXT: [&str; 5] = ["png", "jpg", "jpeg", "gif", "bmp"];
const AUDIO_EXT: [&str; 5] = ["mp3", "wav", "flac", "ogg", "oga"];
const MAX_ENTRIES: usize = 1000;

struct Entry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    size: u64,
}

enum Preview {
    Empty,
    Text(String),
    Image(TextureHandle),
    Info(String),
}

/// File browser with a Quick Look pane (text, image thumbnails, metadata).
///
/// Keys (when no text field is focused): ↑ ↓ move, Enter opens a folder or
/// toggles Quick Look, Space toggles Quick Look, Backspace goes to the parent.
pub struct Files {
    dir: PathBuf,
    path_input: String,
    entries: Vec<Entry>,
    selected: usize,
    error: Option<String>,
    quicklook: bool,
    preview: Preview,
    preview_for: Option<PathBuf>,
}

impl Files {
    pub fn new() -> Self {
        let dir = UserDirs::new()
            .map(|u| u.home_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let mut files = Self {
            path_input: dir.display().to_string(),
            dir,
            entries: Vec::new(),
            selected: 0,
            error: None,
            quicklook: false,
            preview: Preview::Empty,
            preview_for: None,
        };
        files.load();
        files
    }

    fn load(&mut self) {
        match fs::read_dir(&self.dir) {
            Ok(read) => {
                let mut entries: Vec<Entry> = read
                    .flatten()
                    .filter_map(|e| {
                        let meta = e.metadata().ok()?;
                        Some(Entry {
                            name: e.file_name().to_string_lossy().into_owned(),
                            path: e.path(),
                            is_dir: meta.is_dir(),
                            size: meta.len(),
                        })
                    })
                    .collect();
                entries.sort_by(|a, b| {
                    b.is_dir
                        .cmp(&a.is_dir)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                });
                entries.truncate(MAX_ENTRIES);
                self.entries = entries;
                self.error = None;
            }
            Err(e) => {
                self.entries.clear();
                self.error = Some(format!("{}: {e}", self.dir.display()));
            }
        }
        self.selected = 0;
        self.preview_for = None;
    }

    fn navigate(&mut self, dir: PathBuf) {
        self.dir = dir;
        self.path_input = self.dir.display().to_string();
        self.load();
    }

    fn go_up(&mut self) {
        if let Some(parent) = self.dir.parent().map(Path::to_path_buf) {
            self.navigate(parent);
        }
    }

    /// Enter / double-click: open folders, toggle Quick Look for files.
    fn activate_selected(&mut self) {
        let Some(entry) = self.entries.get(self.selected) else {
            return;
        };
        if entry.is_dir {
            let path = entry.path.clone();
            self.navigate(path);
        } else {
            self.quicklook = !self.quicklook;
        }
    }

    fn build_preview(&mut self, ctx: &egui::Context, path: &Path, is_dir: bool) {
        self.preview_for = Some(path.to_path_buf());
        self.preview = if is_dir {
            Preview::Info("Folder — press Enter to open.".into())
        } else {
            let ext = extension_lower(path);
            if IMAGE_EXT.contains(&ext.as_str()) {
                match load_thumbnail(path) {
                    Ok(img) => Preview::Image(ctx.load_texture(
                        path.display().to_string(),
                        img,
                        TextureOptions::LINEAR,
                    )),
                    Err(e) => Preview::Info(format!("Cannot preview image: {e}")),
                }
            } else if AUDIO_EXT.contains(&ext.as_str()) {
                Preview::Info("Audio file — add it to the playlist to play it.".into())
            } else {
                match read_text_head(path) {
                    Some(text) => Preview::Text(text),
                    None => Preview::Info("Binary file — no text preview.".into()),
                }
            }
        };
    }
}

fn extension_lower(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn is_audio(path: &Path) -> bool {
    AUDIO_EXT.contains(&extension_lower(path).as_str())
}

/// Decodes and downsizes an image so the preview stays cheap to draw.
fn load_thumbnail(path: &Path) -> Result<ColorImage, String> {
    let img = image::open(path).map_err(|e| e.to_string())?;
    let rgba = img.thumbnail(THUMB_SIDE, THUMB_SIDE).to_rgba8();
    let (w, h) = rgba.dimensions();
    let raw = rgba.into_raw();
    Ok(ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        &raw,
    ))
}

/// Reads the first bytes of a file as text; `None` if it looks binary.
fn read_text_head(path: &Path) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    let mut buf = Vec::new();
    file.take(PREVIEW_BYTES).read_to_end(&mut buf).ok()?;
    if buf.contains(&0) {
        return None;
    }
    Some(String::from_utf8_lossy(&buf).into_owned())
}

impl Module for Files {
    fn id(&self) -> &'static str {
        "files"
    }

    fn title(&self) -> &'static str {
        "Files & Quick Look"
    }

    fn icon(&self) -> &'static str {
        "🗂"
    }

    fn render_collapsed(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        ui.label(format!(
            "{} · {} items",
            file_name(&self.dir.display().to_string()),
            self.entries.len()
        ));
    }

    fn render_expanded(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx) {
        // Keyboard navigation only when no text field has focus.
        let text_focused = ui.ctx().memory(|m| m.focused().is_some());
        if !text_focused {
            let (up, down, enter, back, space) = ui.input(|i| {
                (
                    i.key_pressed(egui::Key::ArrowUp),
                    i.key_pressed(egui::Key::ArrowDown),
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Backspace),
                    i.key_pressed(egui::Key::Space),
                )
            });
            if down && self.selected + 1 < self.entries.len() {
                self.selected += 1;
            }
            if up && self.selected > 0 {
                self.selected -= 1;
            }
            if enter {
                self.activate_selected();
            }
            if space {
                self.quicklook = !self.quicklook;
            }
            if back {
                self.go_up();
            }
        }

        let mut go_up = false;
        let mut go_to: Option<PathBuf> = None;
        let mut select: Option<usize> = None;
        let mut activate: Option<usize> = None;
        let mut add_playlist: Option<String> = None;
        let mut copy: Option<String> = None;
        let mut toggle_quicklook = false;

        ui.horizontal(|ui| {
            if ui
                .small_button("⬆")
                .on_hover_text("Parent folder")
                .clicked()
            {
                go_up = true;
            }
            ui.add(
                TextEdit::singleline(&mut self.path_input)
                    .desired_width(ui.available_width() - 50.0),
            );
            if ui.small_button("Go").clicked() {
                go_to = Some(PathBuf::from(self.path_input.trim()));
            }
        });

        if let Some(err) = &self.error {
            ui.label(RichText::new(err.as_str()).color(Color32::from_rgb(255, 140, 120)).small());
        }

        ScrollArea::vertical()
            .max_height(if self.quicklook { 150.0 } else { 300.0 })
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self.entries.is_empty() && self.error.is_none() {
                    ui.label(RichText::new("Empty folder").weak());
                }
                for (i, e) in self.entries.iter().enumerate() {
                    let label = if e.is_dir {
                        format!("📁 {}", e.name)
                    } else {
                        format!("📄 {}   {}", e.name, fmt_bytes(e.size))
                    };
                    let resp = ui.selectable_label(i == self.selected, label);
                    if resp.double_clicked() {
                        activate = Some(i);
                    } else if resp.clicked() {
                        select = Some(i);
                    }
                }
            });

        if let Some(i) = select {
            self.selected = i;
        }
        if let Some(i) = activate {
            self.selected = i;
            self.activate_selected();
        }

        let selected = self
            .entries
            .get(self.selected)
            .map(|e| (e.path.clone(), e.is_dir));

        ui.horizontal(|ui| {
            let ql_label = if self.quicklook {
                "✖ Quick Look"
            } else {
                "👁 Quick Look"
            };
            if ui.small_button(ql_label).on_hover_text("Space").clicked() {
                toggle_quicklook = true;
            }
            if let Some((path, is_dir)) = &selected {
                if !*is_dir {
                    if is_audio(path) && ui.small_button("➕ Playlist").clicked() {
                        add_playlist = Some(path.display().to_string());
                    }
                    if ui.small_button("📋 Copy path").clicked() {
                        copy = Some(path.display().to_string());
                    }
                }
            }
        });

        if toggle_quicklook {
            self.quicklook = !self.quicklook;
        }

        if self.quicklook {
            if let Some((path, is_dir)) = &selected {
                if self.preview_for.as_deref() != Some(path.as_path()) {
                    self.build_preview(ui.ctx(), path, *is_dir);
                }
            }
            ui.separator();
            ScrollArea::vertical()
                .max_height(200.0)
                .auto_shrink([false, false])
                .show(ui, |ui| match &self.preview {
                    Preview::Empty => {
                        ui.label(RichText::new("Select a file.").weak());
                    }
                    Preview::Text(text) => {
                        ui.label(RichText::new(text.as_str()).monospace().small());
                    }
                    Preview::Image(texture) => {
                        let size = texture.size_vec2();
                        let scale = (ui.available_width() / size.x).min(1.0);
                        ui.add(egui::Image::new((texture.id(), size * scale)));
                    }
                    Preview::Info(text) => {
                        ui.label(RichText::new(text.as_str()).weak());
                    }
                });
        }

        if let Some(path) = add_playlist {
            if !ctx.state.playlist.contains(&path) {
                ctx.state.playlist.push(path);
                ctx.state.save();
            }
        }
        if let Some(text) = copy {
            ui.ctx().copy_text(text);
        }
        if go_up {
            self.go_up();
        }
        if let Some(path) = go_to {
            if path.is_dir() {
                self.navigate(path);
            } else {
                self.error = Some(format!("Not a folder: {}", path.display()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_audio_extensions_case_insensitively() {
        assert!(is_audio(Path::new("Song.MP3")));
        assert!(!is_audio(Path::new("notes.txt")));
    }
}
