use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use eframe::egui::{Color32, ProgressBar, RichText, ScrollArea, Slider, TextEdit, Ui};
use rodio::{OutputStream, OutputStreamHandle, Sink, Source};

use crate::module::{Module, ModuleCtx};
use crate::util::{file_name, fmt_time};

/// Deferred UI actions, applied after layout so borrows stay simple.
enum Action {
    Play(usize),
    Toggle,
    Stop,
    Next,
    Prev,
    Remove(usize),
    Clear,
    Add(String),
}

/// Audio player. The queue lives in `AppState::playlist`, which the Files
/// module can also append to.
pub struct Player {
    // Must stay alive for as long as we want audio output.
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    current: Option<usize>,
    elapsed: f32,
    duration: Option<f32>,
    volume: f32,
    error: Option<String>,
    new_path: String,
}

impl Player {
    pub fn new() -> Self {
        let (stream, handle, error) = match OutputStream::try_default() {
            Ok((stream, handle)) => (Some(stream), Some(handle), None),
            Err(e) => (None, None, Some(format!("No audio output device: {e}"))),
        };
        Self {
            _stream: stream,
            handle,
            sink: None,
            current: None,
            elapsed: 0.0,
            duration: None,
            volume: 0.8,
            error,
            new_path: String::new(),
        }
    }

    fn is_playing(&self) -> bool {
        self.sink
            .as_ref()
            .is_some_and(|s| !s.is_paused() && !s.empty())
    }

    fn play_index(&mut self, playlist: &[String], index: usize) {
        let Some(path) = playlist.get(index) else {
            return;
        };
        self.stop();
        let Some(handle) = self.handle.as_ref() else {
            return;
        };
        let decoder = match File::open(path)
            .map_err(|e| e.to_string())
            .and_then(|f| rodio::Decoder::new(BufReader::new(f)).map_err(|e| e.to_string()))
        {
            Ok(decoder) => decoder,
            Err(e) => {
                self.error = Some(format!("Cannot play {}: {e}", file_name(path)));
                return;
            }
        };
        self.duration = decoder.total_duration().map(|d| d.as_secs_f32());
        match Sink::try_new(handle) {
            Ok(sink) => {
                sink.set_volume(self.volume);
                sink.append(decoder);
                self.sink = Some(sink);
                self.current = Some(index);
                self.elapsed = 0.0;
                self.error = None;
            }
            Err(e) => self.error = Some(format!("Audio sink error: {e}")),
        }
    }

    fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self.current = None;
        self.elapsed = 0.0;
        self.duration = None;
    }

    fn toggle(&mut self) {
        if let Some(sink) = &self.sink {
            if sink.is_paused() {
                sink.play();
            } else {
                sink.pause();
            }
        }
    }
}

impl Module for Player {
    fn id(&self) -> &'static str {
        "player"
    }

    fn title(&self) -> &'static str {
        "Media Player"
    }

    fn icon(&self) -> &'static str {
        "🎵"
    }

    fn update(&mut self, dt: f32, ctx: &mut ModuleCtx) {
        let finished = match &self.sink {
            Some(sink) => {
                if !sink.is_paused() && !sink.empty() {
                    self.elapsed += dt;
                }
                sink.empty()
            }
            None => false,
        };
        if finished {
            // Track ended: advance the queue or go idle.
            self.sink = None;
            match self.current.map(|i| i + 1) {
                Some(next) if next < ctx.state.playlist.len() => {
                    self.play_index(&ctx.state.playlist, next)
                }
                _ => {
                    self.current = None;
                    self.elapsed = 0.0;
                    self.duration = None;
                }
            }
        }
    }

    fn render_collapsed(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx) {
        let label = match self.current.and_then(|i| ctx.state.playlist.get(i)) {
            Some(path) => format!(
                "{} {}",
                if self.is_playing() { "▶" } else { "⏸" },
                file_name(path)
            ),
            None => format!("{} tracks", ctx.state.playlist.len()),
        };
        ui.label(label);
    }

    fn render_expanded(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx) {
        let mut action: Option<Action> = None;

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if let Some(err) = &self.error {
                    ui.label(RichText::new(err.as_str()).color(Color32::from_rgb(255, 140, 120)));
                }

                let now = self
                    .current
                    .and_then(|i| ctx.state.playlist.get(i))
                    .map_or("Nothing playing".to_string(), |p| file_name(p));
                ui.label(RichText::new(now).strong());

                let total = self.duration.map_or("--:--".to_string(), fmt_time);
                let frac = match self.duration {
                    Some(d) if d > 0.0 => (self.elapsed / d).clamp(0.0, 1.0),
                    _ => 0.0,
                };
                ui.add(ProgressBar::new(frac).text(format!(
                    "{} / {}",
                    fmt_time(self.elapsed),
                    total
                )));

                ui.horizontal(|ui| {
                    if ui.button("⏮").clicked() {
                        action = Some(Action::Prev);
                    }
                    let playing = self.is_playing();
                    if ui.button(if playing { "⏸" } else { "▶" }).clicked() {
                        action = Some(Action::Toggle);
                    }
                    if ui.button("⏹").clicked() {
                        action = Some(Action::Stop);
                    }
                    if ui.button("⏭").clicked() {
                        action = Some(Action::Next);
                    }
                    if ui
                        .add(Slider::new(&mut self.volume, 0.0..=1.0).show_value(false).text("Vol"))
                        .changed()
                    {
                        if let Some(sink) = &self.sink {
                            sink.set_volume(self.volume);
                        }
                    }
                });

                ui.separator();
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.new_path)
                            .hint_text("/path/to/song.mp3")
                            .desired_width(220.0),
                    );
                    if ui.button("Add").clicked() {
                        action = Some(Action::Add(self.new_path.trim().to_string()));
                        self.new_path.clear();
                    }
                    if ui.small_button("Clear").clicked() {
                        action = Some(Action::Clear);
                    }
                });
                ui.label(
                    RichText::new("mp3 · wav · flac · ogg. Add files from the Files module too.")
                        .weak()
                        .small(),
                );

                for (i, path) in ctx.state.playlist.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let selected = self.current == Some(i);
                        let label = format!(
                            "{} {}",
                            if selected { "▶" } else { " " },
                            file_name(path)
                        );
                        if ui
                            .selectable_label(selected, label)
                            .on_hover_text(path.as_str())
                            .clicked()
                        {
                            action = Some(Action::Play(i));
                        }
                        if ui.small_button("×").clicked() {
                            action = Some(Action::Remove(i));
                        }
                    });
                }
            });

        match action {
            Some(Action::Play(i)) => self.play_index(&ctx.state.playlist, i),
            Some(Action::Toggle) => self.toggle(),
            Some(Action::Stop) => self.stop(),
            Some(Action::Next) => {
                let next = self.current.map_or(0, |i| i + 1);
                if next < ctx.state.playlist.len() {
                    self.play_index(&ctx.state.playlist, next);
                }
            }
            Some(Action::Prev) => {
                if let Some(prev) = self.current.and_then(|i| i.checked_sub(1)) {
                    self.play_index(&ctx.state.playlist, prev);
                }
            }
            Some(Action::Remove(i)) => {
                match self.current {
                    Some(c) if c == i => self.stop(),
                    Some(c) if c > i => self.current = Some(c - 1),
                    _ => {}
                }
                ctx.state.playlist.remove(i);
                ctx.state.save();
            }
            Some(Action::Clear) => {
                self.stop();
                ctx.state.playlist.clear();
                ctx.state.save();
            }
            Some(Action::Add(path)) => {
                if Path::new(&path).is_file() {
                    if !ctx.state.playlist.contains(&path) {
                        ctx.state.playlist.push(path);
                        ctx.state.save();
                    }
                    self.error = None;
                } else if !path.is_empty() {
                    self.error = Some(format!("Not a file: {path}"));
                }
            }
            None => {}
        }
    }
}
