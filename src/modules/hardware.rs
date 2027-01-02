use std::sync::{Arc, Mutex};

#[cfg(target_os = "linux")]
use std::fs;
#[cfg(target_os = "linux")]
use std::path::Path;

use eframe::egui::{ProgressBar, RichText, ScrollArea, Slider, Ui};

use crate::cmd;
use crate::module::{Module, ModuleCtx};

#[derive(Clone)]
struct FanReading {
    label: String,
    rpm: u32,
    pwm_pct: Option<f32>,
}

/// Fans (read-only), temperature sensors, and RGB lighting through the OpenRGB CLI.
pub struct Hardware {
    fans: Vec<FanReading>,
    temps: Vec<(String, f32)>,
    acc: f32,
    openrgb: bool,
    rgb_device: u32,
    rgb_color: [u8; 3],
    rgb_log: Arc<Mutex<String>>,
}

impl Hardware {
    pub fn new() -> Self {
        Self {
            fans: Vec::new(),
            temps: Vec::new(),
            // Start "due" so the first refresh happens on the first frame.
            acc: 2.0,
            openrgb: cmd::exists("openrgb"),
            rgb_device: 0,
            rgb_color: [0x40, 0xB0, 0xFF],
            rgb_log: Arc::new(Mutex::new(String::new())),
        }
    }
}

/// Runs the OpenRGB CLI off the UI thread and stores its output in `log`.
fn run_openrgb(log: Arc<Mutex<String>>, args: Vec<String>) {
    std::thread::spawn(move || {
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let text = cmd::run_capture("openrgb", &refs).unwrap_or_else(|e| format!("error: {e}"));
        if let Ok(mut l) = log.lock() {
            *l = text;
        }
    });
}

#[cfg(target_os = "linux")]
fn read_string(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

#[cfg(target_os = "linux")]
fn read_parse<T: std::str::FromStr>(path: &Path) -> Option<T> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// Reads fan RPM and PWM from the Linux hwmon interface.
#[cfg(target_os = "linux")]
fn read_fans() -> Vec<FanReading> {
    let mut out = Vec::new();
    let Ok(chips) = fs::read_dir("/sys/class/hwmon") else {
        return out;
    };
    for chip in chips.flatten() {
        let dir = chip.path();
        let chip_name = read_string(&dir.join("name")).unwrap_or_else(|| "hwmon".into());
        for i in 1..=10u32 {
            let Some(rpm) = read_parse::<u32>(&dir.join(format!("fan{i}_input"))) else {
                continue;
            };
            let label = read_string(&dir.join(format!("fan{i}_label")))
                .unwrap_or_else(|| format!("fan{i}"));
            let pwm_pct = read_parse::<f32>(&dir.join(format!("pwm{i}"))).map(|v| v / 255.0 * 100.0);
            out.push(FanReading {
                label: format!("{chip_name} · {label}"),
                rpm,
                pwm_pct,
            });
        }
    }
    out
}

/// Fan RPM is not readable without vendor software on Windows.
#[cfg(not(target_os = "linux"))]
fn read_fans() -> Vec<FanReading> {
    Vec::new()
}

fn read_temps() -> Vec<(String, f32)> {
    let components = sysinfo::Components::new_with_refreshed_list();
    components
        .list()
        .iter()
        // sysinfo 0.32 reports NaN when a sensor has no reading.
        .filter(|c| !c.temperature().is_nan())
        .map(|c| (c.label().to_string(), c.temperature()))
        .collect()
}

impl Module for Hardware {
    fn id(&self) -> &'static str {
        "hardware"
    }

    fn title(&self) -> &'static str {
        "Fans & RGB"
    }

    fn icon(&self) -> &'static str {
        "🌀"
    }

    fn update(&mut self, dt: f32, _ctx: &mut ModuleCtx) {
        self.acc += dt;
        if self.acc >= 2.0 {
            self.acc = 0.0;
            self.fans = read_fans();
            self.temps = read_temps();
        }
    }

    fn render_collapsed(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        match self.fans.iter().map(|f| f.rpm).max() {
            Some(rpm) => ui.label(format!("fans {rpm} RPM max")),
            None => ui.label("fans n/a"),
        };
    }

    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.label(RichText::new("Fans").strong());
                if self.fans.is_empty() {
                    ui.label(
                        RichText::new(
                            "No fan sensors found. Linux: hwmon (lm-sensors, nct6775, it87). \
                             Windows: fan RPM needs vendor software, not readable generically.",
                        )
                        .weak()
                        .small(),
                    );
                }
                for fan in &self.fans {
                    ui.horizontal(|ui| {
                        ui.label(fan.label.as_str());
                        ui.add(
                            ProgressBar::new((fan.rpm as f32 / 4000.0).min(1.0))
                                .desired_width(140.0)
                                .text(format!("{} RPM", fan.rpm)),
                        );
                        if let Some(p) = fan.pwm_pct {
                            ui.label(format!("PWM {p:.0}%"));
                        }
                    });
                }
                ui.label(
                    RichText::new(
                        "Fan speed is read-only here: writing PWM needs root and board-specific support.",
                    )
                    .weak()
                    .small(),
                );

                ui.collapsing("Temperatures", |ui| {
                    if self.temps.is_empty() {
                        ui.label("No temperature sensors reported.");
                    }
                    for (label, t) in &self.temps {
                        ui.label(format!("{label}: {t:.0} °C"));
                    }
                });

                ui.separator();
                ui.label(RichText::new("RGB lighting").strong());
                if !self.openrgb {
                    ui.label(
                        RichText::new(
                            "OpenRGB not found. Install it from openrgb.org (the `openrgb` \
                             CLI must be in PATH) to control RGB from UFO.",
                        )
                        .weak()
                        .small(),
                    );
                } else {
                    ui.horizontal(|ui| {
                        ui.label("Device");
                        ui.add(Slider::new(&mut self.rgb_device, 0..=31));
                    });
                    ui.horizontal(|ui| {
                        ui.color_edit_button_srgb(&mut self.rgb_color);
                        if ui.button("Apply static color").clicked() {
                            let hex = format!(
                                "{:02X}{:02X}{:02X}",
                                self.rgb_color[0], self.rgb_color[1], self.rgb_color[2]
                            );
                            run_openrgb(
                                Arc::clone(&self.rgb_log),
                                vec![
                                    "--noautoconnect".into(),
                                    "--device".into(),
                                    self.rgb_device.to_string(),
                                    "--mode".into(),
                                    "static".into(),
                                    "--color".into(),
                                    hex,
                                ],
                            );
                        }
                        if ui.button("List devices").clicked() {
                            run_openrgb(
                                Arc::clone(&self.rgb_log),
                                vec!["--noautoconnect".into(), "--list-devices".into()],
                            );
                        }
                    });
                    let log = self
                        .rgb_log
                        .lock()
                        .map(|l| l.clone())
                        .unwrap_or_default();
                    if !log.is_empty() {
                        ui.label(RichText::new(log).monospace().small());
                    }
                }
            });
    }
}
