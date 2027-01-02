use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use directories::UserDirs;
use eframe::egui::{self, Color32, Key, ProgressBar, RichText, ScrollArea, TextEdit, Ui};

use crate::cmd;
use crate::module::{Module, ModuleCtx};
use crate::util::fmt_bytes;

#[derive(Clone, Debug, Default, PartialEq)]
enum Status {
    #[default]
    Running,
    Done,
    Failed(String),
    Cancelled,
}

#[derive(Clone, Default)]
struct Progress {
    downloaded: u64,
    total: Option<u64>,
    status: Status,
}

struct Job {
    url: String,
    file: PathBuf,
    progress: Arc<Mutex<Progress>>,
    cancel: Arc<AtomicBool>,
}

impl Job {
    fn snapshot(&self) -> Progress {
        self.progress
            .lock()
            .map(|p| p.clone())
            .unwrap_or_default()
    }
}

/// Multi-job HTTP(S) downloader. Each job streams to disk on its own thread and
/// reports progress through a shared mutex, so the UI never blocks.
pub struct Downloads {
    url_input: String,
    dir: PathBuf,
    jobs: Vec<Job>,
    error: Option<String>,
}

impl Downloads {
    pub fn new() -> Self {
        let dir = UserDirs::new()
            .and_then(|u| u.download_dir().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            url_input: String::new(),
            dir,
            jobs: Vec::new(),
            error: None,
        }
    }

    fn start(&mut self, url: String) {
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            self.error = Some("URL must start with http:// or https://".into());
            return;
        }
        if let Err(e) = std::fs::create_dir_all(&self.dir) {
            self.error = Some(format!("Cannot create {}: {e}", self.dir.display()));
            return;
        }
        let reserved: Vec<PathBuf> = self.jobs.iter().map(|j| j.file.clone()).collect();
        let file = unique_path(&self.dir, &file_name_from_url(&url), &reserved);
        let progress = Arc::new(Mutex::new(Progress::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let url = url.clone();
            let file = file.clone();
            let progress = Arc::clone(&progress);
            let cancel = Arc::clone(&cancel);
            std::thread::spawn(move || run_download(&url, &file, &progress, &cancel));
        }
        self.jobs.push(Job {
            url,
            file,
            progress,
            cancel,
        });
        self.error = None;
    }
}

fn run_download(url: &str, file: &Path, progress: &Mutex<Progress>, cancel: &AtomicBool) {
    let result = download_inner(url, file, progress, cancel);
    let status = match result {
        Ok(()) => Status::Done,
        Err(_) if cancel.load(Ordering::Relaxed) => Status::Cancelled,
        Err(e) => Status::Failed(e),
    };
    if status != Status::Done {
        // Never leave partial files behind.
        let _ = std::fs::remove_file(file);
    }
    set_status(progress, status);
}

fn download_inner(
    url: &str,
    file: &Path,
    progress: &Mutex<Progress>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let resp = ureq::get(url)
        .timeout(Duration::from_secs(30))
        .call()
        .map_err(|e| e.to_string())?;
    let total = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok());
    if let Ok(mut p) = progress.lock() {
        p.total = total;
    }

    let mut reader = resp.into_reader();
    let mut out = std::fs::File::create(file).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        if let Ok(mut p) = progress.lock() {
            p.downloaded += n as u64;
        }
    }
    out.flush().map_err(|e| e.to_string())?;
    Ok(())
}

fn set_status(progress: &Mutex<Progress>, status: Status) {
    if let Ok(mut p) = progress.lock() {
        p.status = status;
    }
}

/// Derives a safe local file name from the last path segment of a URL.
pub fn file_name_from_url(url: &str) -> String {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let after_scheme = path.split_once("://").map_or(path, |(_, rest)| rest);
    let mut segments: Vec<&str> = after_scheme.split('/').filter(|s| !s.is_empty()).collect();
    // A bare host ("https://example.com") has no file name.
    let raw = if segments.len() <= 1 {
        "download"
    } else {
        segments.pop().unwrap_or("download")
    };
    sanitize(&raw.replace("%20", "_"))
}

fn sanitize(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "._-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.trim_matches('.').is_empty() {
        "download".to_string()
    } else {
        cleaned
    }
}

/// Returns `dir/name`, adding ` (n)` before the extension if it is taken on disk
/// or by another job that has not created its file yet.
pub fn unique_path(dir: &Path, name: &str, reserved: &[PathBuf]) -> PathBuf {
    let is_free = |p: &PathBuf| !p.exists() && !reserved.contains(p);
    let candidate = dir.join(name);
    if is_free(&candidate) {
        return candidate;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    for n in 1..10_000 {
        let c = dir.join(format!("{stem} ({n}){ext}"));
        if is_free(&c) {
            return c;
        }
    }
    candidate
}

impl Module for Downloads {
    fn id(&self) -> &'static str {
        "downloads"
    }

    fn title(&self) -> &'static str {
        "Download Manager"
    }

    fn icon(&self) -> &'static str {
        "⬇"
    }

    fn render_collapsed(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let active = self
            .jobs
            .iter()
            .filter(|j| j.snapshot().status == Status::Running)
            .count();
        ui.label(format!("⬇ {active} active"));
    }

    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let mut start: Option<String> = None;
        let mut clear = false;
        let mut open_dir = false;
        let mut copy: Option<String> = None;

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let field = ui.add(
                        TextEdit::singleline(&mut self.url_input)
                            .hint_text("https://…")
                            .desired_width(ui.available_width() - 90.0),
                    );
                    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    if ui.button("Download").clicked() || enter {
                        start = Some(self.url_input.trim().to_string());
                    }
                });
                ui.label(
                    RichText::new(format!("Saves to {}", self.dir.display()))
                        .weak()
                        .small(),
                );
                if let Some(err) = &self.error {
                    ui.label(RichText::new(err.as_str()).color(Color32::from_rgb(255, 140, 120)));
                }

                ui.horizontal(|ui| {
                    if ui.small_button("Clear finished").clicked() {
                        clear = true;
                    }
                    if ui.small_button("Open folder").clicked() {
                        open_dir = true;
                    }
                });
                ui.separator();

                if self.jobs.is_empty() {
                    ui.label(RichText::new("No downloads yet.").weak());
                }
                for job in &self.jobs {
                    let p = job.snapshot();
                    let name = job
                        .file
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    ui.label(RichText::new(name).strong());
                    match &p.status {
                        Status::Running => {
                            match p.total {
                                Some(t) if t > 0 => {
                                    ui.add(
                                        ProgressBar::new(p.downloaded as f32 / t as f32).text(
                                            format!(
                                                "{} / {}",
                                                fmt_bytes(p.downloaded),
                                                fmt_bytes(t)
                                            ),
                                        ),
                                    );
                                }
                                _ => {
                                    ui.label(format!("{} received", fmt_bytes(p.downloaded)));
                                }
                            }
                            ui.horizontal(|ui| {
                                if ui.small_button("Cancel").clicked() {
                                    job.cancel.store(true, Ordering::Relaxed);
                                }
                                if ui.small_button("📋 Copy URL").clicked() {
                                    copy = Some(job.url.clone());
                                }
                            });
                        }
                        Status::Done => {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("✔ done · {}", fmt_bytes(p.downloaded)))
                                        .weak(),
                                );
                                if ui.small_button("📋 Copy URL").clicked() {
                                    copy = Some(job.url.clone());
                                }
                            });
                        }
                        Status::Failed(e) => {
                            ui.label(
                                RichText::new(format!("✖ {e}"))
                                    .color(Color32::from_rgb(255, 140, 120)),
                            );
                        }
                        Status::Cancelled => {
                            ui.label(RichText::new("cancelled").weak());
                        }
                    }
                }
            });

        if clear {
            self.jobs.retain(|j| j.snapshot().status == Status::Running);
        }
        if open_dir {
            cmd::open_path(&self.dir);
        }
        if let Some(text) = copy {
            ui.ctx().copy_text(text);
        }
        if let Some(url) = start.filter(|u| !u.is_empty()) {
            self.start(url);
            if self.error.is_none() {
                self.url_input.clear();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_name_from_url_strips_query_and_decodes_spaces() {
        assert_eq!(
            file_name_from_url("https://x.com/a/b/file%20name.zip?token=1"),
            "file_name.zip"
        );
    }

    #[test]
    fn bare_host_gets_generic_name() {
        assert_eq!(file_name_from_url("https://example.com"), "download");
        assert_eq!(file_name_from_url("https://example.com/"), "download");
    }

    #[test]
    fn unsafe_characters_are_replaced() {
        assert_eq!(sanitize("a<b>:c.txt"), "a_b__c.txt");
        assert_eq!(sanitize(".."), "download");
    }

    #[test]
    fn unique_path_avoids_reserved_names() {
        let dir = Path::new("/nonexistent-ufo-test-dir");
        let reserved = vec![dir.join("f.zip")];
        assert_eq!(
            unique_path(dir, "f.zip", &reserved),
            dir.join("f (1).zip")
        );
        assert_eq!(unique_path(dir, "g.zip", &[]), dir.join("g.zip"));
    }
}
