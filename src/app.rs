use std::time::Duration;

use eframe::egui::{
    self, Color32, Context, Frame, Margin, RichText, Rounding, Shadow, Stroke, Ui, Vec2,
    ViewportCommand,
};
use eframe::{CreationContext, Frame as EframeFrame};

use crate::config::Config;
use crate::module::{Module, ModuleCtx};
use crate::modules::build_modules;
use crate::state::AppState;

/// Owns the notch window, its animation state, and the pluggable module host.
pub struct App {
    config: Config,
    state: AppState,
    modules: Vec<Box<dyn Module>>,
    current: usize,

    /// 0 = collapsed pill, 1 = fully expanded panel.
    expand_t: f32,
    pinned: bool,
    dismissed: bool,
    hover_grace: f32,
    time_secs: f64,

    last_size: Option<Vec2>,
    last_width: f32,
    positioned: bool,
    applied_click_through: Option<bool>,
}

impl App {
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let config = Config::load();
        let state = AppState::load();
        let modules = build_modules();
        let current = modules
            .iter()
            .position(|module| module.id() == config.start_module)
            .unwrap_or(0);

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgba_unmultiplied(15, 20, 28, 248);
        visuals.window_fill = visuals.panel_fill;
        visuals.extreme_bg_color = Color32::from_rgba_unmultiplied(8, 12, 18, 255);
        cc.egui_ctx.set_visuals(visuals);
        cc.egui_ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(6.0, 6.0);
            style.spacing.button_padding = egui::vec2(5.0, 2.0);
        });

        Self {
            last_width: config.width,
            config,
            state,
            modules,
            current,
            expand_t: 0.0,
            pinned: false,
            dismissed: false,
            hover_grace: 0.0,
            time_secs: 0.0,
            last_size: None,
            positioned: false,
            applied_click_through: None,
        }
    }

    fn select_relative(&mut self, direction: isize) {
        let len = self.modules.len();
        if len == 0 {
            return;
        }
        self.current = (self.current as isize + direction).rem_euclid(len as isize) as usize;
        self.config.start_module = self.modules[self.current].id().to_string();
        self.dismissed = false;
    }

    fn update_window(&mut self, ctx: &Context, should_open: bool, dt: f32) {
        let speed = if should_open { 7.0 } else { 9.0 };
        let step = (dt * speed).clamp(0.0, 1.0);
        self.expand_t = if should_open {
            (self.expand_t + step).min(1.0)
        } else {
            (self.expand_t - step).max(0.0)
        };

        // Smoothstep makes the small window feel less mechanical than a linear resize.
        let t = self.expand_t;
        let eased = t * t * (3.0 - 2.0 * t);
        let width = self.config.width.clamp(320.0, 900.0);
        let collapsed_h = self.config.collapsed_h.clamp(36.0, 80.0);
        let expanded_h = self
            .config
            .expanded_h
            .clamp(collapsed_h + 80.0, 800.0);
        let height = collapsed_h + (expanded_h - collapsed_h) * eased;
        let desired_size = egui::vec2(width, height);

        if (self.last_width - width).abs() > 0.5 {
            // Keep the notch centered when its width is changed in Settings.
            self.positioned = false;
            self.last_width = width;
        }

        if self
            .last_size
            .map_or(true, |last| (last - desired_size).length() > 0.5)
        {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(desired_size));
            self.last_size = Some(desired_size);
        }

        if !self.positioned {
            if let Some(monitor_size) = ctx.input(|i| i.viewport().monitor_size) {
                let x = ((monitor_size.x - width) * 0.5).max(0.0);
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(x, 8.0)));
                self.positioned = true;
            }
        }

        if self.applied_click_through != Some(self.config.click_through) {
            // See README: a single-window click-through overlay cannot also detect hover.
            ctx.send_viewport_cmd(ViewportCommand::MousePassthrough(
                self.config.click_through,
            ));
            self.applied_click_through = Some(self.config.click_through);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_collapsed_ui(
        ui: &mut Ui,
        modules: &mut [Box<dyn Module>],
        current: &mut usize,
        state: &mut AppState,
        config: &mut Config,
        time_secs: f64,
        pinned: &mut bool,
    ) {
        if modules.is_empty() {
            ui.label("No modules registered");
            return;
        }
        let len = modules.len();
        let mut module_ctx = ModuleCtx {
            state,
            config,
            time_secs,
        };

        ui.horizontal(|ui| {
            if ui.small_button("‹").clicked() {
                *current = (*current + len - 1) % len;
            }
            if ui.small_button("›").clicked() {
                *current = (*current + 1) % len;
            }
            module_ctx.config.start_module = modules[*current].id().to_string();

            let module = &mut modules[*current];
            ui.label(RichText::new(module.icon()).size(16.0));
            module.render_collapsed(ui, &mut module_ctx);

            if ui
                .small_button(if *pinned { "●" } else { "○" })
                .on_hover_text("Keep expanded")
                .clicked()
            {
                *pinned = !*pinned;
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_expanded_ui(
        ui: &mut Ui,
        modules: &mut [Box<dyn Module>],
        current: &mut usize,
        state: &mut AppState,
        config: &mut Config,
        time_secs: f64,
        pinned: &mut bool,
        dismissed: &mut bool,
    ) {
        if modules.is_empty() {
            ui.label("No modules registered");
            return;
        }
        let len = modules.len();
        let mut module_ctx = ModuleCtx {
            state,
            config,
            time_secs,
        };

        ui.horizontal(|ui| {
            if ui.small_button("‹").clicked() {
                *current = (*current + len - 1) % len;
            }
            if ui.small_button("›").clicked() {
                *current = (*current + 1) % len;
            }
            module_ctx.config.start_module = modules[*current].id().to_string();

            let module = &modules[*current];
            ui.label(RichText::new(module.icon()).size(18.0));
            ui.heading(RichText::new(module.title()).strong());

            if ui
                .small_button(if *pinned { "●" } else { "○" })
                .on_hover_text("Keep expanded")
                .clicked()
            {
                *pinned = !*pinned;
            }
            if ui.small_button("×").on_hover_text("Close (Esc)").clicked() {
                *pinned = false;
                *dismissed = true;
            }
        });
        ui.separator();

        modules[*current].render_expanded(ui, &mut module_ctx);

        ui.separator();
        ui.horizontal(|ui| {
            for i in 0..modules.len() {
                if ui
                    .small_button(if i == *current { "●" } else { "○" })
                    .on_hover_text(modules[i].title())
                    .clicked()
                {
                    *current = i;
                    module_ctx.config.start_module = modules[i].id().to_string();
                }
            }
            ui.label(RichText::new("← → switch · Esc close").weak().small());
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut EframeFrame) {
        let dt = ctx.input(|i| {
            let dt = if i.stable_dt > 0.0 {
                i.stable_dt
            } else {
                i.predicted_dt
            };
            if dt > 0.0 {
                dt.min(0.1)
            } else {
                1.0 / 60.0
            }
        });
        self.time_secs += dt as f64;

        let screen_rect = ctx.screen_rect();
        let pointer_inside = ctx
            .pointer_hover_pos()
            .map(|pointer| screen_rect.contains(pointer))
            .unwrap_or(false);
        let pointer_down = ctx.input(|i| i.pointer.any_down());

        if pointer_inside || pointer_down {
            self.hover_grace = 0.16;
        } else {
            self.hover_grace = (self.hover_grace - dt).max(0.0);
            self.dismissed = false;
        }

        let text_focused = ctx.memory(|memory| memory.focused().is_some());
        let (previous, next, escape, scroll_x) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Escape),
                i.raw_scroll_delta.x,
            )
        });

        if !text_focused {
            if previous || scroll_x < -2.0 {
                self.select_relative(-1);
                self.pinned = true;
            }
            if next || scroll_x > 2.0 {
                self.select_relative(1);
                self.pinned = true;
            }
            if escape {
                self.pinned = false;
                self.dismissed = true;
                self.hover_grace = 0.0;
            }
        }

        let should_open = !self.dismissed
            && (self.pinned || pointer_inside || self.hover_grace > 0.0);
        self.update_window(ctx, should_open, dt);

        {
            let mut module_ctx = ModuleCtx {
                state: &mut self.state,
                config: &mut self.config,
                time_secs: self.time_secs,
            };
            for module in &mut self.modules {
                module.update(dt, &mut module_ctx);
            }
        }

        let show_expanded = self.expand_t > 0.02;
        let accent = Color32::from_rgba_unmultiplied(
            (self.config.accent[0] * 255.0).round() as u8,
            (self.config.accent[1] * 255.0).round() as u8,
            (self.config.accent[2] * 255.0).round() as u8,
            (self.config.accent[3] * 255.0).round() as u8,
        );
        let frame = Frame::none()
            .fill(Color32::from_rgba_unmultiplied(15, 20, 28, 248))
            .stroke(Stroke::new(1.0, accent))
            .rounding(Rounding::same(14.0))
            .inner_margin(if show_expanded {
                Margin::symmetric(12.0, 10.0)
            } else {
                Margin::symmetric(10.0, 5.0)
            })
            .shadow(Shadow {
                offset: egui::vec2(0.0, 4.0),
                blur: 16.0,
                spread: 0.0,
                color: Color32::from_black_alpha(110),
            });

        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            if show_expanded {
                Self::render_expanded_ui(
                    ui,
                    &mut self.modules,
                    &mut self.current,
                    &mut self.state,
                    &mut self.config,
                    self.time_secs,
                    &mut self.pinned,
                    &mut self.dismissed,
                );
            } else {
                Self::render_collapsed_ui(
                    ui,
                    &mut self.modules,
                    &mut self.current,
                    &mut self.state,
                    &mut self.config,
                    self.time_secs,
                    &mut self.pinned,
                );
            }
        });

        // Modules such as the clock and log viewer need a regular repaint even when idle.
        ctx.request_repaint_after(Duration::from_millis(33));
    }

    fn on_exit(&mut self) {
        self.config.start_module = self.modules[self.current].id().to_string();
        self.config.save();
        self.state.save();
    }
}
