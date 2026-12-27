use std::cmp::Ordering;

use eframe::egui::{ProgressBar, RichText, Ui};
use sysinfo::{Disks, Networks, ProcessesToUpdate, System};

use crate::module::{Module, ModuleCtx};

pub struct SysMon {
    sys: System,
    disks: Disks,
    networks: Networks,
    acc: f32,
}

impl SysMon {
    pub fn new() -> Self {
        Self {
            sys: System::new_all(),
            disks: Disks::new_with_refreshed_list(),
            networks: Networks::new_with_refreshed_list(),
            acc: 0.0,
        }
    }
}

impl Module for SysMon {
    fn id(&self) -> &'static str {
        "sysmon"
    }

    fn title(&self) -> &'static str {
        "System Monitor"
    }

    fn icon(&self) -> &'static str {
        "📊"
    }

    fn update(&mut self, dt: f32, _ctx: &mut ModuleCtx) {
        self.acc += dt;
        if self.acc >= 1.0 {
            self.acc = 0.0;
            self.sys.refresh_cpu_usage();
            self.sys.refresh_memory();
            self.sys.refresh_processes(ProcessesToUpdate::All, true);
            self.disks.refresh();
            self.networks.refresh();
        }
    }

    fn render_collapsed(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let cpu = self.sys.global_cpu_usage();
        ui.label(format!("CPU {:.0}%", cpu));
    }

    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let cpu = self.sys.global_cpu_usage();
        ui.label(RichText::new("CPU").strong());
        ui.add(ProgressBar::new(cpu / 100.0).text(format!("{:.0}%", cpu)));

        ui.collapsing("Cores", |ui| {
            for cpu in self.sys.cpus() {
                ui.horizontal(|ui| {
                    ui.add(
                        ProgressBar::new(cpu.cpu_usage() / 100.0).desired_width(140.0),
                    );
                    ui.label(format!("{:.0}%", cpu.cpu_usage()));
                });
            }
        });

        let total = self.sys.total_memory() as f64;
        let used = self.sys.used_memory() as f64;
        ui.label(RichText::new("Memory").strong());
        ui.add(
            ProgressBar::new(if total > 0.0 {
                (used / total) as f32
            } else {
                0.0
            })
                .text(format!("{:.1} / {:.1} GB", used / 1e9, total / 1e9)),
        );

        ui.collapsing("Disks", |ui| {
            for disk in self.disks.list() {
                let total = disk.total_space() as f64;
                let available = disk.available_space() as f64;
                ui.label(format!(
                    "{}  {:.1}/{:.1} GB free",
                    disk.mount_point().display(),
                    available / 1e9,
                    total / 1e9
                ));
            }
        });

        let mut rx = 0u64;
        let mut tx = 0u64;
        for (_name, network) in self.networks.iter() {
            rx += network.received();
            tx += network.transmitted();
        }
        ui.label(format!(
            "Network  down {:.1} MB  up {:.1} MB",
            rx as f64 / 1e6,
            tx as f64 / 1e6
        ));

        ui.collapsing("Top processes (CPU)", |ui| {
            let mut processes: Vec<(String, f32)> = self
                .sys
                .processes()
                .values()
                .map(|process| {
                    (
                        process.name().to_string_lossy().into_owned(),
                        process.cpu_usage(),
                    )
                })
                .collect();
            processes.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal));
            for (name, cpu) in processes.into_iter().take(6) {
                ui.label(format!("{:<22} {:.1}%", name, cpu));
            }
        });
    }
}
