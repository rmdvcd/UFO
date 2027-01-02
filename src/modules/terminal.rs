use crate::module::{Module, ModuleCtx};
use crate::theme;
use eframe::egui::{self, Frame, Margin, RichText, Rounding, ScrollArea, TextEdit, Ui};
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
        theme::label(ui, "Shell", theme::semibold(14.0), theme::TEXT);
    }
    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let width = ui.available_width();
        let input_width = (width - 140.0).max(140.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            Frame::none()
                .fill(theme::SURFACE)
                .rounding(Rounding::same(theme::RADIUS_CONTROL))
                .inner_margin(Margin::symmetric(10.0, 7.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        theme::label(ui, "$", theme::mono(12.5), theme::GREEN);
                        ui.add(
                            TextEdit::singleline(&mut self.cmd)
                                .frame(false)
                                .hint_text(
                                    RichText::new("command (non-interactive)")
                                        .font(theme::regular(12.5))
                                        .color(theme::TEXT_3),
                                )
                                .font(theme::regular(13.0))
                                .text_color(theme::TEXT)
                                .margin(Margin::ZERO)
                                .desired_width((input_width - 50.0).max(40.0)),
                        );
                    });
                });

            if theme::button(ui, "Run", theme::ButtonKind::Primary).clicked() && !self.running {
                let cmd = self.cmd.clone();
                let (tx, rx) = channel();
                self.rx = Some(rx);
                self.running = true;
                thread::spawn(move || {
                    let out = run_cmd(&cmd);
                    let _ = tx.send(out);
                });
            }
            if theme::button(ui, "Clear", theme::ButtonKind::Ghost).clicked() {
                self.output.clear();
            }
        });

        ui.add_space(8.0);
        let output_height = (ui.available_height() - 22.0).max(60.0);
        Frame::none()
            .fill(theme::SURFACE)
            .rounding(Rounding::same(theme::RADIUS_CARD))
            .inner_margin(Margin::same(12.0))
            .show(ui, |ui| {
                ui.set_width((width - 24.0).max(20.0));
                ui.set_height((output_height - 24.0).max(20.0));
                ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.output.trim().is_empty() {
                            theme::label(
                                ui,
                                "Output will appear here.",
                                theme::mono(12.0),
                                theme::TEXT_3,
                            );
                        } else {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(self.output.trim_end())
                                        .font(theme::mono(12.0))
                                        .color(theme::TEXT_2),
                                )
                                .selectable(false),
                            );
                        }
                    });
            });
        ui.add_space(4.0);
        theme::label(
            ui,
            if self.running {
                "Running command…"
            } else {
                "Non-interactive shell · one command at a time"
            },
            theme::regular(10.5),
            theme::TEXT_3,
        );
    }
}
