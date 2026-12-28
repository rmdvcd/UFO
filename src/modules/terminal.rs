use crate::module::{Module, ModuleCtx};
use eframe::egui::{RichText, ScrollArea, TextEdit, Ui};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::thread;

pub struct Terminal {
    cmd: String,
    output: String,
    running: bool,
    rx: Option<Receiver<String>>,
}

impl Terminal {
    pub fn new() -> Self {
        Self {
            cmd: String::new(),
            output: String::new(),
            running: false,
            rx: None,
        }
    }
}

#[cfg(any(windows, target_os = "linux"))]
fn run_cmd(cmd: &str) -> String {
    #[cfg(windows)]
    let mut c = Command::new("cmd");
    #[cfg(windows)]
    c.args(["/C", cmd]);
    #[cfg(target_os = "linux")]
    let mut c = Command::new("sh");
    #[cfg(target_os = "linux")]
    c.args(["-c", cmd]);

    c.stdout(Stdio::piped());
    c.stderr(Stdio::piped());

    match c.output() {
        Ok(o) => {
            let mut s = String::from_utf8_lossy(&o.stdout).to_string();
            let err = String::from_utf8_lossy(&o.stderr).to_string();
            if !err.is_empty() {
                s.push_str(&err);
            }
            s
        }
        Err(e) => format!("error: {e}"),
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn run_cmd(_cmd: &str) -> String {
    "UFO supports Windows and Linux only.".to_string()
}

impl Module for Terminal {
    fn id(&self) -> &'static str {
        "terminal"
    }
    fn title(&self) -> &'static str {
        "Terminal"
    }
    fn icon(&self) -> &'static str {
        "🖥"
    }
    fn update(&mut self, _dt: f32, _ctx: &mut ModuleCtx) {
        let mut received: Option<String> = None;
        if let Some(rx) = &self.rx {
            if let Ok(out) = rx.try_recv() {
                received = Some(out);
            }
        }
        if let Some(out) = received {
            self.output.push_str(&out);
            self.output.push('\n');
            self.running = false;
            self.rx = None;
        }
    }
    fn render_collapsed(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        ui.label("shell");
    }
    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        ui.horizontal(|ui| {
            ui.label("$");
            ui.add(
                TextEdit::singleline(&mut self.cmd)
                    .hint_text("command (non-interactive)")
                    .desired_width(260.0),
            );
            if ui.button("Run").clicked() && !self.running {
                let cmd = self.cmd.clone();
                let (tx, rx) = channel();
                self.rx = Some(rx);
                self.running = true;
                thread::spawn(move || {
                    let out = run_cmd(&cmd);
                    let _ = tx.send(out);
                });
            }
            if ui.button("Clear").clicked() {
                self.output.clear();
            }
        });
        ui.separator();
        ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
            ui.monospace(RichText::new(&self.output).small());
        });
        ui.label(
            RichText::new("Interactive PTY (portable-pty) planned.")
                .weak()
                .small(),
        );
    }
}
