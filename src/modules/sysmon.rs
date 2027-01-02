use std::cmp::Ordering;

use eframe::egui::{self, Align, Align2, Layout, Pos2, Rect, ScrollArea, Sense, Ui};
use sysinfo::{Disks, Networks, ProcessesToUpdate, System};

use crate::module::{Module, ModuleCtx};
use crate::theme;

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

fn format_traffic(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1e9 {
        format!("{:.1} GB", b / 1e9)
    } else if b >= 1e6 {
        format!("{:.1} MB", b / 1e6)
    } else if b >= 1e3 {
        format!("{:.0} KB", b / 1e3)
    } else {
        format!("{:.0} B", b)
    }
}

fn core_cell(ui: &mut Ui, width: f32, index: usize, usage: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 18.0), Sense::hover());
    let painter = ui.painter();
    let label = format!("{:>2}", index);
    painter.text(
        Pos2::new(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::mono(10.5),
        theme::TEXT_3,
    );
    let bar_left = rect.left() + 24.0;
    let bar_right = rect.right() - 38.0;
    let bar = Rect::from_min_max(
        Pos2::new(bar_left, rect.center().y - 2.0),
        Pos2::new(bar_right, rect.center().y + 2.0),
    );
    painter.rect_filled(bar, egui::Rounding::same(2.0), theme::SURFACE_2);
    let fraction = (usage / 100.0).clamp(0.0, 1.0);
    if fraction > 0.001 {
        let fill_w = (bar.width() * fraction).clamp(4.0_f32.min(bar.width()), bar.width());
        let fill = Rect::from_min_size(bar.min, egui::vec2(fill_w, bar.height()));
        painter.rect_filled(fill, egui::Rounding::same(2.0), theme::GREEN);
    }
    painter.text(
        Pos2::new(rect.right(), rect.center().y),
        Align2::RIGHT_CENTER,
        format!("{usage:.0}%"),
        theme::semibold(11.0),
        theme::TEXT_2,
    );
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
        theme::label(
            ui,
            format!("CPU {cpu:.0}%"),
            theme::semibold(14.0),
            theme::TEXT,
        );
    }

    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let cpu = self.sys.global_cpu_usage();
        let total = self.sys.total_memory() as f64;
        let used = self.sys.used_memory() as f64;
        let mem_fraction = if total > 0.0 {
            (used / total) as f32
        } else {
            0.0
        };

        let mut rx = 0u64;
        let mut tx = 0u64;
        for network in self.networks.values() {
            rx += network.received();
            tx += network.transmitted();
        }

        let width = ui.available_width();
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(width);

                let gap = 10.0;
                let card_w = (width - gap) * 0.5;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    theme::stat_card(
                        ui,
                        card_w,
                        82.0,
                        "Processor",
                        &format!("{cpu:.0}%"),
                        cpu / 100.0,
                        theme::GREEN,
                    );
                    theme::stat_card(
                        ui,
                        card_w,
                        82.0,
                        "Memory",
                        &format!("{:.1} / {:.1} GB", used / 1e9, total / 1e9),
                        mem_fraction,
                        theme::INDIGO,
                    );
                });

                ui.add_space(2.0);
                let mini_gap = 8.0;
                let mini_w = (width - mini_gap * 2.0) / 3.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = mini_gap;
                    theme::mini_stat(
                        ui,
                        mini_w,
                        46.0,
                        "Cores",
                        &format!("{}", self.sys.cpus().len()),
                        theme::ORANGE,
                    );
                    theme::mini_stat(
                        ui,
                        mini_w,
                        46.0,
                        "Download",
                        &format_traffic(rx),
                        theme::BLUE,
                    );
                    theme::mini_stat(
                        ui,
                        mini_w,
                        46.0,
                        "Upload",
                        &format_traffic(tx),
                        theme::INDIGO,
                    );
                });

                ui.add_space(4.0);
                theme::section_label(ui, "Cores");
                theme::card(ui, |ui| {
                    let inner_w = ui.available_width();
                    let col_gap = 14.0;
                    let cell_w = (inner_w - col_gap) * 0.5;
                    let cpus = self.sys.cpus();
                    for (row, pair) in cpus.chunks(2).enumerate() {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = col_gap;
                            for (col, core) in pair.iter().enumerate() {
                                core_cell(ui, cell_w, row * 2 + col, core.cpu_usage());
                            }
                        });
                    }
                });

                if !self.disks.list().is_empty() {
                    ui.add_space(4.0);
                    theme::section_label(ui, "Disks");
                    theme::card(ui, |ui| {
                        for (i, disk) in self.disks.list().iter().enumerate() {
                            if i > 0 {
                                ui.add_space(6.0);
                            }
                            let total = disk.total_space() as f64;
                            let available = disk.available_space() as f64;
                            let used_fraction = if total > 0.0 {
                                ((total - available) / total) as f32
                            } else {
                                0.0
                            };
                            ui.horizontal(|ui| {
                                theme::label(
                                    ui,
                                    disk.mount_point().display().to_string(),
                                    theme::regular(12.5),
                                    theme::TEXT,
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    theme::label(
                                        ui,
                                        format!("{:.0} GB free", available / 1e9),
                                        theme::regular(11.5),
                                        theme::TEXT_2,
                                    );
                                });
                            });
                            ui.add_space(4.0);
                            theme::progress_bar(ui, used_fraction, theme::ORANGE, 4.0);
                        }
                    });
                }

                ui.add_space(4.0);
                theme::section_label(ui, "Top processes");
                theme::card(ui, |ui| {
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
                    for (i, (name, cpu)) in processes.into_iter().take(6).enumerate() {
                        if i > 0 {
                            theme::divider(ui);
                        }
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(name)
                                        .font(theme::regular(12.5))
                                        .color(theme::TEXT),
                                )
                                .truncate()
                                .selectable(false),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                theme::label(
                                    ui,
                                    format!("{cpu:.1}%"),
                                    theme::semibold(12.0),
                                    if cpu >= 10.0 {
                                        theme::YELLOW
                                    } else {
                                        theme::TEXT_2
                                    },
                                );
                            });
                        });
                    }
                });
                ui.add_space(6.0);
            });
    }
}
