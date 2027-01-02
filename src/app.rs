use std::time::Duration;

use chrono::Local;
use eframe::egui::{
    self, Align, Color32, Context, Layout, Margin, Pos2, Rect, Shadow, Ui, UiBuilder, Vec2,
    ViewportCommand,
};
use eframe::{CreationContext, Frame as EframeFrame};

use crate::config::{Config, COLLAPSED_WIDTH, MAX_WIDTH, MIN_COLLAPSED_HEIGHT, MIN_WIDTH};
use crate::module::{Module, ModuleCtx};
use crate::modules::build_modules;
use crate::state::AppState;
use crate::theme::{self, Icon};

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn wrap_index(current: usize, direction: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    (current as isize + direction).rem_euclid(len as isize) as usize
}

fn clamped_geometry(config: &Config, expand_t: f32) -> (f32, f32) {
    let expanded_w = config.width.clamp(MIN_WIDTH, MAX_WIDTH);
    let collapsed_w = COLLAPSED_WIDTH.min(expanded_w);
    let collapsed_h = config.collapsed_h.clamp(MIN_COLLAPSED_HEIGHT, 80.0);
    let expanded_h = config.expanded_h.clamp(collapsed_h + 80.0, 800.0);
    let t = smoothstep(expand_t);
    let width = collapsed_w + (expanded_w - collapsed_w) * t;
    let height = collapsed_h + (expanded_h - collapsed_h) * t;
    (width, height)
}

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

        theme::install(&cc.egui_ctx);

        Self {
            last_width: COLLAPSED_WIDTH,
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
        self.current = wrap_index(self.current, direction, len);
        self.config.start_module = self.modules[self.current].id().to_string();
        self.dismissed = false;
    }

    fn update_window(&mut self, ctx: &Context, should_open: bool, dt: f32) {
        let speed = if should_open { 5.5 } else { 8.0 };
        let step = (dt * speed).clamp(0.0, 1.0);
        self.expand_t = if should_open {
            (self.expand_t + step).min(1.0)
        } else {
            (self.expand_t - step).max(0.0)
        };

        let (width, height) = clamped_geometry(&self.config, self.expand_t);
        let desired_size = egui::vec2(width, height);

        if (self.last_width - width).abs() > 0.5 {
            // Keep the notch centered while it grows from the pill into the panel.
            self.positioned = false;
            self.last_width = width;
        }

        if self
            .last_size
            .is_none_or(|last| (last - desired_size).length() > 0.5)
        {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(desired_size));
            self.last_size = Some(desired_size);
        }

        if !self.positioned {
            if let Some(monitor_size) = ctx.input(|i| i.viewport().monitor_size) {
                let x = ((monitor_size.x - width) * 0.5).max(0.0);
                // Flush with the top edge, like a notch.
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(x, 0.0)));
                self.positioned = true;
            }
        }

        if self.applied_click_through != Some(self.config.click_through) {
            // See README: a single-window click-through overlay cannot also detect hover.
            ctx.send_viewport_cmd(ViewportCommand::MousePassthrough(self.config.click_through));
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
    ) {
        if modules.is_empty() {
            theme::label(
                ui,
                "No modules registered",
                theme::regular(12.5),
                theme::TEXT,
            );
            return;
        }
        let mut module_ctx = ModuleCtx {
            state,
            config,
            time_secs,
        };

        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(14.0);
            theme::status_ring(ui, 19.0);
            ui.add_space(8.0);
            let remaining_w = ui.available_width();
            let remaining_h = ui.available_height().max(20.0);
            ui.allocate_ui_with_layout(
                egui::vec2(remaining_w, remaining_h),
                Layout::centered_and_justified(egui::Direction::LeftToRight),
                |ui| {
                    let module = &mut modules[*current];
                    module.render_collapsed(ui, &mut module_ctx);
                },
            );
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
            theme::label(
                ui,
                "No modules registered",
                theme::regular(12.5),
                theme::TEXT,
            );
            return;
        }
        let len = modules.len();
        let mut nav: Option<isize> = None;
        let mut jump: Option<usize> = None;
        let mut toggle_pin = false;

        // Top bar: page title on the left, clock + status ring + pin on the right.
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            theme::label(
                ui,
                modules[*current].title(),
                theme::semibold(15.0),
                theme::TEXT,
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let pin_icon = if *pinned { Icon::PinOn } else { Icon::Pin };
                if theme::icon_button(ui, pin_icon, 22.0, *pinned)
                    .on_hover_text("Keep expanded")
                    .clicked()
                {
                    toggle_pin = true;
                }
                theme::status_ring(ui, 18.0);
                let now = Local::now();
                theme::label(
                    ui,
                    now.format("%-I:%M%p").to_string().to_uppercase(),
                    theme::semibold(13.0),
                    theme::TEXT,
                );
            });
        });
        ui.add_space(8.0);

        // Pin the dock + page dots to the bottom and give the module a fixed
        // content rectangle, so pages with little or a lot of content behave
        // the same.
        let nav_h = 42.0;
        let content_rect = Rect::from_min_size(
            ui.cursor().min,
            egui::vec2(
                ui.available_width(),
                (ui.available_height() - nav_h).max(40.0),
            ),
        );
        let nav_rect = Rect::from_min_max(
            egui::pos2(ui.max_rect().left(), content_rect.bottom()),
            ui.max_rect().right_bottom(),
        );
        let arrow_y = content_rect.center().y;

        if len > 1 {
            let arrow_offset = theme::PANEL_PAD_X - 15.0;
            let left_center = Pos2::new(ui.max_rect().left() - arrow_offset, arrow_y);
            if theme::nav_arrow(ui, "nav_prev", Icon::ChevronLeft, left_center).clicked() {
                nav = Some(-1);
            }
            let right_center = Pos2::new(ui.max_rect().right() + arrow_offset, arrow_y);
            if theme::nav_arrow(ui, "nav_next", Icon::ChevronRight, right_center).clicked() {
                nav = Some(1);
            }
        }

        {
            let mut module_ctx = ModuleCtx {
                state,
                config,
                time_secs,
            };
            ui.allocate_new_ui(
                UiBuilder::new()
                    .max_rect(content_rect)
                    .layout(Layout::top_down(Align::Min)),
                |ui| {
                    ui.set_width(content_rect.width());
                    let module = &mut modules[*current];
                    module.render_expanded(ui, &mut module_ctx);
                },
            );
        }

        let tabs: Vec<theme::PageTab> = modules
            .iter()
            .map(|module| {
                let (icon, accent) = match module.id() {
                    "clock" => (Icon::Clock, theme::GREEN),
                    "sysmon" => (Icon::Activity, theme::BLUE),
                    "terminal" => (Icon::Terminal, theme::INDIGO),
                    "logview" => (Icon::Logs, theme::ORANGE),
                    "snippets" => (Icon::Note, theme::YELLOW),
                    "gpu" => (Icon::Activity, theme::RED),
                    "hardware" => (Icon::Activity, theme::GREEN),
                    "player" => (Icon::Note, theme::ORANGE),
                    "files" => (Icon::Copy, theme::BLUE),
                    "downloads" => (Icon::Copy, theme::INDIGO),
                    "system" => (Icon::Settings, theme::YELLOW),
                    _ => (Icon::Settings, theme::TEXT),
                };
                theme::PageTab {
                    id: module.id(),
                    title: module.title(),
                    icon,
                    accent,
                }
            })
            .collect();
        let navigation = ui.allocate_new_ui(
            UiBuilder::new()
                .max_rect(nav_rect)
                .layout(Layout::top_down(Align::Center)),
            |ui| {
                ui.set_width(nav_rect.width());
                ui.spacing_mut().item_spacing.y = 0.0;
                let dock = theme::page_dock(ui, 26.0, &tabs, *current);
                let dots = theme::page_dots(ui, 16.0, *current, len);
                (dock, dots)
            },
        );
        if let Some(index) = navigation.inner.0.or(navigation.inner.1) {
            jump = Some(index);
        }

        if toggle_pin {
            *pinned = !*pinned;
        }
        if let Some(direction) = nav {
            *current = wrap_index(*current, direction, len);
            *dismissed = false;
        }
        if let Some(index) = jump {
            *current = index;
            *dismissed = false;
        }
        if toggle_pin || nav.is_some() || jump.is_some() {
            config.start_module = modules[*current].id().to_string();
        }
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
            }
            if next || scroll_x > 2.0 {
                self.select_relative(1);
            }
            if escape {
                self.pinned = false;
                self.dismissed = true;
                self.hover_grace = 0.0;
            }
        }

        let should_open =
            !self.dismissed && (self.pinned || pointer_inside || self.hover_grace > 0.0);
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

        let show_expanded = self.expand_t > 0.45;
        let radius = MIN_COLLAPSED_HEIGHT * 0.5
            + (24.0 - MIN_COLLAPSED_HEIGHT * 0.5) * smoothstep(self.expand_t);
        let margin = if show_expanded {
            Margin {
                left: theme::PANEL_PAD_X,
                right: theme::PANEL_PAD_X,
                top: 12.0,
                bottom: 2.0,
            }
        } else {
            Margin::ZERO
        };
        let frame = theme::panel_frame(radius, margin).shadow(Shadow {
            offset: egui::vec2(0.0, 6.0),
            blur: 18.0,
            spread: 0.0,
            color: Color32::from_black_alpha(100),
        });

        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            if show_expanded {
                let opacity = smoothstep(((self.expand_t - 0.35) / 0.65).clamp(0.0, 1.0));
                ui.set_opacity(opacity);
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
                let opacity = 1.0 - smoothstep((self.expand_t / 0.45).clamp(0.0, 1.0));
                ui.set_opacity(opacity);
                Self::render_collapsed_ui(
                    ui,
                    &mut self.modules,
                    &mut self.current,
                    &mut self.state,
                    &mut self.config,
                    self.time_secs,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoothstep_endpoints_and_midpoint() {
        assert_eq!(smoothstep(0.0), 0.0);
        assert_eq!(smoothstep(1.0), 1.0);
        assert!((smoothstep(0.5) - 0.5).abs() < 1e-6);
        assert!(smoothstep(0.25) < smoothstep(0.5));
        assert!(smoothstep(0.5) < smoothstep(0.75));
    }

    #[test]
    fn wrap_index_wraps_both_ways() {
        assert_eq!(wrap_index(0, 1, 6), 1);
        assert_eq!(wrap_index(5, 1, 6), 0);
        assert_eq!(wrap_index(0, -1, 6), 5);
        assert_eq!(wrap_index(3, -1, 6), 2);
        assert_eq!(wrap_index(2, -10, 6), 4);
        assert_eq!(wrap_index(4, 10, 6), 2);
        assert_eq!(wrap_index(0, 1, 0), 0);
    }

    #[test]
    fn clamped_geometry_respects_bounds() {
        let narrow = Config {
            width: 100.0,
            ..Config::default()
        };
        let (width, collapsed) = clamped_geometry(&narrow, 0.0);
        assert_eq!(width, COLLAPSED_WIDTH);
        assert_eq!(collapsed, MIN_COLLAPSED_HEIGHT);
        let (expanded_width, _) = clamped_geometry(&narrow, 1.0);
        assert_eq!(expanded_width, MIN_WIDTH);

        let wide = Config {
            width: 5000.0,
            ..Config::default()
        };
        let (width, expanded) = clamped_geometry(&wide, 1.0);
        assert_eq!(width, MAX_WIDTH);
        assert_eq!(expanded, 440.0);

        let small = Config {
            collapsed_h: 10.0,
            expanded_h: 100.0,
            ..Config::default()
        };
        let (_, collapsed) = clamped_geometry(&small, 0.0);
        let (_, expanded) = clamped_geometry(&small, 1.0);
        assert_eq!(collapsed, 34.0);
        assert_eq!(expanded, 114.0);

        let tall = Config {
            expanded_h: 2000.0,
            ..Config::default()
        };
        let (_, expanded) = clamped_geometry(&tall, 1.0);
        assert_eq!(expanded, 800.0);
    }
}
