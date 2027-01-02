use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui::{ProgressBar, RichText, ScrollArea, Slider, Ui};

use crate::cmd;
use crate::module::{Module, ModuleCtx};

/// One detected GPU. Optional fields are `None` when the driver does not expose them.
#[derive(Clone, Debug, Default)]
pub struct GpuInfo {
    pub index: u32,
    pub vendor: &'static str,
    pub name: String,
    pub util_pct: f32,
    pub mem_used_mb: f32,
    pub mem_total_mb: f32,
    pub temp_c: Option<f32>,
    pub power_w: Option<f32>,
    pub power_limit_w: Option<f32>,
    pub power_min_w: Option<f32>,
    pub power_max_w: Option<f32>,
    pub clock_mhz: Option<f32>,
    pub mem_clock_mhz: Option<f32>,
    pub fan_pct: Option<f32>,
}

#[derive(Default)]
struct Shared {
    gpus: Vec<GpuInfo>,
    message: String,
}

/// GPU monitor and basic settings (NVIDIA via `nvidia-smi`, AMD via Linux sysfs).
pub struct Gpu {
    shared: Arc<Mutex<Shared>>,
    /// Slider value per GPU, indexed like the detected list.
    targets: Vec<f32>,
}

impl Gpu {
    pub fn new() -> Self {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let poll = Arc::clone(&shared);
        std::thread::spawn(move || poll_forever(poll));
        Self {
            shared,
            targets: Vec::new(),
        }
    }

    fn snapshot(&self) -> (Vec<GpuInfo>, String) {
        self.shared
            .lock()
            .map(|s| (s.gpus.clone(), s.message.clone()))
            .unwrap_or_default()
    }
}

fn poll_forever(shared: Arc<Mutex<Shared>>) {
    loop {
        let mut gpus = probe_nvidia();
        gpus.extend(probe_amd());
        if let Ok(mut s) = shared.lock() {
            s.gpus = gpus;
        }
        std::thread::sleep(Duration::from_millis(1500));
    }
}

const NVIDIA_QUERY: &str = "index,name,utilization.gpu,memory.used,memory.total,\
temperature.gpu,power.draw,power.limit,power.min_limit,power.max_limit,\
clocks.gr,clocks.mem,fan.speed";

fn probe_nvidia() -> Vec<GpuInfo> {
    let query = format!("--query-gpu={NVIDIA_QUERY}");
    match cmd::run_capture("nvidia-smi", &[query.as_str(), "--format=csv,noheader,nounits"]) {
        Ok(out) => out.lines().filter_map(parse_nvidia_line).collect(),
        Err(_) => Vec::new(),
    }
}

/// Parses one CSV line produced by the `NVIDIA_QUERY` fields. `[N/A]` values become `None`.
pub fn parse_nvidia_line(line: &str) -> Option<GpuInfo> {
    let f: Vec<&str> = line.split(',').map(str::trim).collect();
    if f.len() < 13 {
        return None;
    }
    let num = |s: &str| s.parse::<f32>().ok();
    Some(GpuInfo {
        index: f[0].parse().ok()?,
        vendor: "NVIDIA",
        name: f[1].to_string(),
        util_pct: num(f[2]).unwrap_or(0.0),
        mem_used_mb: num(f[3]).unwrap_or(0.0),
        mem_total_mb: num(f[4]).unwrap_or(0.0),
        temp_c: num(f[5]),
        power_w: num(f[6]),
        power_limit_w: num(f[7]),
        power_min_w: num(f[8]),
        power_max_w: num(f[9]),
        clock_mhz: num(f[10]),
        mem_clock_mhz: num(f[11]),
        fan_pct: num(f[12]),
    })
}

#[cfg(target_os = "linux")]
fn probe_amd() -> Vec<GpuInfo> {
    let mut out: Vec<GpuInfo> = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/class/drm") else {
        return out;
    };
    for entry in entries.flatten() {
        let card = entry.file_name().to_string_lossy().into_owned();
        // Skip connectors such as card0-HDMI-A-1.
        if !card.starts_with("card") || card.contains('-') {
            continue;
        }
        let dev = entry.path().join("device");
        let Some(util) = read_parse::<f32>(&dev.join("gpu_busy_percent")) else {
            continue;
        };
        let mb = 1024.0 * 1024.0;
        let used = read_parse::<f32>(&dev.join("mem_info_vram_used")).unwrap_or(0.0) / mb;
        let total = read_parse::<f32>(&dev.join("mem_info_vram_total")).unwrap_or(0.0) / mb;
        let mut temp_c = None;
        let mut power_w = None;
        if let Ok(hwmons) = fs::read_dir(dev.join("hwmon")) {
            for hw in hwmons.flatten() {
                let p = hw.path();
                temp_c = temp_c.or_else(|| read_parse::<f32>(&p.join("temp1_input")).map(|v| v / 1000.0));
                power_w = power_w.or_else(|| read_parse::<f32>(&p.join("power1_average")).map(|v| v / 1e6));
            }
        }
        let index = out.len() as u32;
        out.push(GpuInfo {
            index,
            vendor: "AMD",
            name: format!("GPU ({card})"),
            util_pct: util,
            mem_used_mb: used,
            mem_total_mb: total,
            temp_c,
            power_w,
            ..Default::default()
        });
    }
    out
}

#[cfg(not(target_os = "linux"))]
fn probe_amd() -> Vec<GpuInfo> {
    Vec::new()
}

#[cfg(target_os = "linux")]
fn read_parse<T: std::str::FromStr>(path: &Path) -> Option<T> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn set_power_limit(shared: Arc<Mutex<Shared>>, index: u32, watts: f32) {
    std::thread::spawn(move || {
        let idx = index.to_string();
        let watts_text = format!("{watts:.0}");
        let msg = match cmd::run_capture(
            "nvidia-smi",
            &["-i", idx.as_str(), "-pl", watts_text.as_str()],
        ) {
            Ok(_) => format!("GPU {index}: power limit set to {watts_text} W."),
            Err(e) => format!("GPU {index}: failed ({e}). This usually needs admin/root rights."),
        };
        if let Ok(mut s) = shared.lock() {
            s.message = msg;
        }
    });
}

fn fmt_opt(value: Option<f32>, unit: &str) -> String {
    match value {
        Some(v) => format!("{v:.0} {unit}"),
        None => "n/a".to_string(),
    }
}

impl Module for Gpu {
    fn id(&self) -> &'static str {
        "gpu"
    }

    fn title(&self) -> &'static str {
        "GPU"
    }

    fn icon(&self) -> &'static str {
        "🎮"
    }

    fn render_collapsed(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let (gpus, _) = self.snapshot();
        match gpus.first() {
            Some(g) => ui.label(format!("GPU {:.0}% · {}", g.util_pct, fmt_opt(g.temp_c, "°C"))),
            None => ui.label("no GPU"),
        };
    }

    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let (gpus, message) = self.snapshot();
        if gpus.is_empty() {
            ui.label("No GPU detected.");
            ui.label(
                RichText::new(
                    "NVIDIA needs nvidia-smi in PATH. AMD needs the Linux amdgpu driver (sysfs).",
                )
                .weak()
                .small(),
            );
            return;
        }
        if self.targets.len() != gpus.len() {
            self.targets = gpus
                .iter()
                .map(|g| g.power_limit_w.unwrap_or(0.0))
                .collect();
        }

        let mut apply: Option<(u32, f32)> = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (i, gpu) in gpus.iter().enumerate() {
                    ui.label(RichText::new(format!("{} · {}", gpu.vendor, gpu.name)).strong());
                    ui.add(
                        ProgressBar::new(gpu.util_pct / 100.0)
                            .text(format!("Load {:.0}%", gpu.util_pct)),
                    );
                    let vram = if gpu.mem_total_mb > 0.0 {
                        gpu.mem_used_mb / gpu.mem_total_mb
                    } else {
                        0.0
                    };
                    ui.add(ProgressBar::new(vram).text(format!(
                        "VRAM {:.0} / {:.0} MB",
                        gpu.mem_used_mb, gpu.mem_total_mb
                    )));
                    ui.label(format!(
                        "Temp {}   Power {}   Fan {}",
                        fmt_opt(gpu.temp_c, "°C"),
                        fmt_opt(gpu.power_w, "W"),
                        fmt_opt(gpu.fan_pct, "%")
                    ));
                    ui.label(format!(
                        "Clocks {} core · {} mem",
                        fmt_opt(gpu.clock_mhz, "MHz"),
                        fmt_opt(gpu.mem_clock_mhz, "MHz")
                    ));

                    if gpu.vendor == "NVIDIA" && gpu.power_limit_w.is_some() {
                        let lo = gpu.power_min_w.unwrap_or(50.0);
                        let hi = gpu.power_max_w.unwrap_or(400.0).max(lo + 1.0);
                        ui.add(
                            Slider::new(&mut self.targets[i], lo..=hi)
                                .suffix(" W")
                                .text("Power limit"),
                        );
                        if ui.button("Apply power limit").clicked() {
                            apply = Some((gpu.index, self.targets[i]));
                        }
                    }
                    ui.separator();
                }
                ui.label(
                    RichText::new(
                        "Clock/voltage offsets and fan curves need vendor tools (NVML / \
                         Afterburner-class software) and are not exposed here.",
                    )
                    .weak()
                    .small(),
                );
                if !message.is_empty() {
                    ui.label(RichText::new(message.as_str()).small());
                }
            });

        if let Some((index, watts)) = apply {
            set_power_limit(Arc::clone(&self.shared), index, watts);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nvidia_csv_line() {
        let line = "0, NVIDIA GeForce RTX 3060, 12, 1024, 12288, 45, 38.50, 170.00, 100.00, 170.00, 1777, 7001, 30";
        let gpu = parse_nvidia_line(line).expect("valid line");
        assert_eq!(gpu.index, 0);
        assert_eq!(gpu.name, "NVIDIA GeForce RTX 3060");
        assert_eq!(gpu.util_pct, 12.0);
        assert_eq!(gpu.mem_total_mb, 12288.0);
        assert_eq!(gpu.power_limit_w, Some(170.0));
        assert_eq!(gpu.fan_pct, Some(30.0));
    }

    #[test]
    fn unsupported_fields_become_none() {
        let line = "1, Tesla T4, 0, 0, 15360, 40, [N/A], [N/A], [N/A], [N/A], 300, 5001, [N/A]";
        let gpu = parse_nvidia_line(line).expect("valid line");
        assert_eq!(gpu.power_w, None);
        assert_eq!(gpu.fan_pct, None);
    }

    #[test]
    fn rejects_short_lines() {
        assert!(parse_nvidia_line("0, only two").is_none());
    }
}
