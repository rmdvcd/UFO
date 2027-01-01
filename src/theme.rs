//! Visual language shared by every screen.
//!
//! The palette, typography and control shapes follow the Nusa notch:
//! pure black surfaces, a single bright status accent, iOS-like greys,
//! rounded cards/controls, and crisp semibold labels.

use std::ops::RangeInclusive;
use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, Context, CursorIcon, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Layout, Margin, Pos2, Rect, Response, RichText, Rounding, Sense, Shape, Stroke, Ui,
    Vec2,
};

pub const BG: Color32 = Color32::from_rgb(0, 0, 0);
pub const SURFACE: Color32 = Color32::from_rgb(28, 28, 30);
pub const SURFACE_2: Color32 = Color32::from_rgb(44, 44, 46);
pub const SURFACE_3: Color32 = Color32::from_rgb(58, 58, 60);
pub const TEXT: Color32 = Color32::WHITE;
pub const TEXT_2: Color32 = Color32::from_rgb(142, 142, 147);
pub const TEXT_3: Color32 = Color32::from_rgb(99, 99, 102);

pub const GREEN: Color32 = Color32::from_rgb(32, 232, 82);
pub const YELLOW: Color32 = Color32::from_rgb(255, 214, 10);
pub const INDIGO: Color32 = Color32::from_rgb(94, 92, 230);
pub const RED: Color32 = Color32::from_rgb(255, 69, 58);
pub const ORANGE: Color32 = Color32::from_rgb(255, 159, 10);
pub const BLUE: Color32 = Color32::from_rgb(10, 132, 255);

pub const RADIUS_CARD: f32 = 14.0;
pub const RADIUS_CONTROL: f32 = 10.0;
pub const PANEL_PAD_X: f32 = 34.0;

const SEMIBOLD_FAMILY: &str = "semibold";

fn semibold_family() -> FontFamily {
    FontFamily::Name(Arc::from(SEMIBOLD_FAMILY))
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, semibold_family())
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// Load a native UI font when available (Segoe UI on Windows, DejaVu on Linux)
/// and configure egui's dark theme with the Nusa palette.
pub fn install(ctx: &Context) {
    install_fonts(ctx);

    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BG;
    visuals.window_fill = BG;
    visuals.extreme_bg_color = SURFACE;
    visuals.faint_bg_color = SURFACE;
    visuals.code_bg_color = SURFACE;
    visuals.selection.bg_fill = INDIGO;
    visuals.selection.stroke = Stroke::new(1.0_f32, TEXT);
    visuals.hyperlink_color = BLUE;
    visuals.window_rounding = Rounding::same(14.0);
    visuals.menu_rounding = Rounding::same(12.0);
    visuals.slider_trailing_fill = true;

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = SURFACE;
    widgets.noninteractive.weak_bg_fill = SURFACE;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, SURFACE_2);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.noninteractive.rounding = Rounding::same(RADIUS_CONTROL);

    widgets.inactive.bg_fill = SURFACE_2;
    widgets.inactive.weak_bg_fill = SURFACE_2;
    widgets.inactive.bg_stroke = Stroke::NONE;
    widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.inactive.rounding = Rounding::same(RADIUS_CONTROL);

    widgets.hovered.bg_fill = SURFACE_3;
    widgets.hovered.weak_bg_fill = SURFACE_3;
    widgets.hovered.bg_stroke = Stroke::NONE;
    widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.hovered.rounding = Rounding::same(RADIUS_CONTROL);

    widgets.active.bg_fill = INDIGO;
    widgets.active.weak_bg_fill = INDIGO;
    widgets.active.bg_stroke = Stroke::NONE;
    widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.active.rounding = Rounding::same(RADIUS_CONTROL);

    widgets.open.bg_fill = SURFACE_3;
    widgets.open.weak_bg_fill = SURFACE_3;
    widgets.open.bg_stroke = Stroke::NONE;
    widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.open.rounding = Rounding::same(RADIUS_CONTROL);

    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size = egui::vec2(32.0, 28.0);
        style.spacing.scroll.bar_width = 4.0;
        style.spacing.scroll.floating = true;
    });
}

fn read_font(paths: &[&str]) -> Option<Vec<u8>> {
    paths.iter().find_map(|path| std::fs::read(path).ok())
}

fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    let sans = read_font(&[
        r"C:\Windows\Fonts\segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ]);
    let bold = read_font(&[
        r"C:\Windows\Fonts\seguisb.ttf",
        r"C:\Windows\Fonts\segoeuib.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation2/LiberationSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    ]);
    let mono = read_font(&[
        r"C:\Windows\Fonts\CascadiaMono.ttf",
        r"C:\Windows\Fonts\consola.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    ]);

    let proportional_fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mono_fallback = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    if let Some(bytes) = sans {
        fonts
            .font_data
            .insert("ufo_sans".to_owned(), FontData::from_owned(bytes));
        let family = fonts.families.entry(FontFamily::Proportional).or_default();
        family.insert(0, "ufo_sans".to_owned());
    }

    let mut semi_family = Vec::new();
    if let Some(bytes) = bold {
        fonts
            .font_data
            .insert("ufo_semibold".to_owned(), FontData::from_owned(bytes));
        semi_family.push("ufo_semibold".to_owned());
    }
    semi_family.extend(
        fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or(proportional_fallback),
    );
    fonts.families.insert(semibold_family(), semi_family);

    if let Some(bytes) = mono {
        fonts
            .font_data
            .insert("ufo_mono".to_owned(), FontData::from_owned(bytes));
        let family = fonts.families.entry(FontFamily::Monospace).or_default();
        family.insert(0, "ufo_mono".to_owned());
        if family.len() == 1 {
            family.extend(mono_fallback);
        }
    }

    ctx.set_fonts(fonts);
}

/// A text label using the theme fonts/colours.
pub fn label(ui: &mut Ui, text: impl Into<String>, font: FontId, color: Color32) -> Response {
    ui.add(
        egui::Label::new(RichText::new(text).font(font).color(color))
            .selectable(false)
            .sense(Sense::hover()),
    )
}

/// A muted section heading used between groups of controls.
pub fn section_label(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    label(ui, text, semibold(11.5), TEXT_2);
    ui.add_space(1.0);
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let width = ui.available_width();
    Frame::none()
        .fill(SURFACE)
        .rounding(Rounding::same(RADIUS_CARD))
        .inner_margin(Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_width((width - 28.0).max(0.0));
            add(ui)
        })
        .inner
}

pub fn divider(ui: &mut Ui) {
    ui.add_space(2.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, Rounding::ZERO, SURFACE_2);
    ui.add_space(2.0);
}

// ---------------------------------------------------------------------------
// Painting primitives
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    ChevronLeft,
    ChevronRight,
    Pin,
    PinOn,
    Plus,
    Copy,
    Trash,
    Clock,
    Activity,
    Terminal,
    Logs,
    Note,
    Settings,
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

pub fn paint_icon(
    painter: &egui::Painter,
    rect: Rect,
    icon: Icon,
    color: Color32,
    stroke_width: f32,
) {
    let c = rect.center();
    let u = rect.width().min(rect.height()) / 16.0;
    let stroke = Stroke::new(stroke_width.max(1.0), color);
    let p = |x: f32, y: f32| Pos2::new(c.x + x * u, c.y + y * u);

    match icon {
        Icon::ChevronLeft => {
            painter.line_segment([p(2.2, -4.2), p(-2.0, 0.0)], stroke);
            painter.line_segment([p(-2.0, 0.0), p(2.2, 4.2)], stroke);
        }
        Icon::ChevronRight => {
            painter.line_segment([p(-2.2, -4.2), p(2.0, 0.0)], stroke);
            painter.line_segment([p(2.0, 0.0), p(-2.2, 4.2)], stroke);
        }
        Icon::Pin | Icon::PinOn => {
            let filled = icon == Icon::PinOn;
            if filled {
                let body = vec![p(-2.7, -4.2), p(2.7, -4.2), p(1.8, 0.2), p(-1.8, 0.2)];
                painter.add(Shape::convex_polygon(body, color, Stroke::NONE));
            }
            painter.line_segment([p(-4.2, -4.8), p(4.2, -4.8)], stroke);
            painter.line_segment([p(-3.0, -4.8), p(-2.1, 0.6)], stroke);
            painter.line_segment([p(3.0, -4.8), p(2.1, 0.6)], stroke);
            painter.line_segment([p(-4.0, 0.6), p(4.0, 0.6)], stroke);
            painter.line_segment([p(0.0, 0.6), p(0.0, 6.0)], stroke);
        }
        Icon::Plus => {
            painter.line_segment([p(-4.6, 0.0), p(4.6, 0.0)], stroke);
            painter.line_segment([p(0.0, -4.6), p(0.0, 4.6)], stroke);
        }
        Icon::Copy => {
            painter.rect_stroke(
                Rect::from_min_max(p(-5.0, -5.0), p(2.2, 4.2)),
                Rounding::same(1.8 * u),
                stroke,
            );
            painter.rect_stroke(
                Rect::from_min_max(p(-1.8, -2.6), p(5.0, 5.4)),
                Rounding::same(1.8 * u),
                stroke,
            );
        }
        Icon::Trash => {
            painter.line_segment([p(-5.0, -4.4), p(5.0, -4.4)], stroke);
            painter.line_segment([p(-1.8, -6.0), p(1.8, -6.0)], stroke);
            painter.line_segment([p(-3.6, -4.4), p(-2.8, 5.4)], stroke);
            painter.line_segment([p(3.6, -4.4), p(2.8, 5.4)], stroke);
            painter.line_segment([p(-2.8, 5.4), p(2.8, 5.4)], stroke);
            painter.line_segment([p(-1.2, -2.0), p(-1.0, 3.0)], stroke);
            painter.line_segment([p(1.2, -2.0), p(1.0, 3.0)], stroke);
        }
        Icon::Clock => {
            painter.circle_stroke(c, 6.0 * u, stroke);
            painter.line_segment([c, p(0.0, -3.6)], stroke);
            painter.line_segment([c, p(2.8, 0.8)], stroke);
        }
        Icon::Activity => {
            painter.line_segment([p(-4.6, 4.8), p(-4.6, -0.6)], stroke);
            painter.line_segment([p(0.0, 4.8), p(0.0, -5.2)], stroke);
            painter.line_segment([p(4.6, 4.8), p(4.6, -2.6)], stroke);
        }
        Icon::Terminal => {
            painter.rect_stroke(
                Rect::from_min_max(p(-6.2, -5.0), p(6.2, 5.0)),
                Rounding::same(2.0 * u),
                stroke,
            );
            painter.line_segment([p(-3.4, -1.8), p(-0.8, 0.0)], stroke);
            painter.line_segment([p(-0.8, 0.0), p(-3.4, 1.8)], stroke);
            painter.line_segment([p(1.0, 2.4), p(4.0, 2.4)], stroke);
        }
        Icon::Logs => {
            for y in [-3.6, 0.0, 3.6] {
                painter.circle_filled(p(-4.8, y), 0.9 * u, color);
                painter.line_segment([p(-1.6, y), p(5.2, y)], stroke);
            }
        }
        Icon::Note => {
            painter.rect_stroke(
                Rect::from_min_max(p(-5.0, -5.6), p(5.0, 5.6)),
                Rounding::same(1.8 * u),
                stroke,
            );
            painter.line_segment([p(-2.4, -1.0), p(2.4, -1.0)], stroke);
            painter.line_segment([p(-2.4, 2.0), p(1.0, 2.0)], stroke);
        }
        Icon::Settings => {
            painter.circle_stroke(c, 2.3 * u, stroke);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::new(a.cos(), a.sin());
                painter.line_segment([c + dir * 4.2 * u, c + dir * 6.2 * u], stroke);
            }
        }
    }
}

/// Nusa's green status ring with a small lightning bolt.
pub fn status_ring(ui: &mut Ui, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let c = rect.center();
    let painter = ui.painter();
    let radius = size * 0.41;
    painter.circle_stroke(c, radius, Stroke::new((size * 0.115).max(1.6), GREEN));

    let u = size / 20.0;
    let bolt = Color32::from_rgb(235, 255, 242);
    let upper = vec![
        Pos2::new(c.x + 1.6 * u, c.y - 6.6 * u),
        Pos2::new(c.x - 3.4 * u, c.y + 0.6 * u),
        Pos2::new(c.x - 0.2 * u, c.y + 0.6 * u),
    ];
    let lower = vec![
        Pos2::new(c.x - 1.6 * u, c.y + 6.6 * u),
        Pos2::new(c.x + 3.4 * u, c.y - 0.6 * u),
        Pos2::new(c.x + 0.2 * u, c.y - 0.6 * u),
    ];
    painter.add(Shape::convex_polygon(upper, bolt, Stroke::NONE));
    painter.add(Shape::convex_polygon(lower, bolt, Stroke::NONE));
    resp
}

// ---------------------------------------------------------------------------
// Widgets
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(ui: &mut Ui, text: &str, kind: ButtonKind) -> Response {
    let font = semibold(12.5);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), TEXT);
    let width = (galley.size().x + 28.0).max(48.0);
    let height = 30.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(resp.id, resp.hovered(), 0.10);
    let pressed = resp.is_pointer_button_down_on();

    let (normal, hovered, fg) = match kind {
        ButtonKind::Primary => (INDIGO, Color32::from_rgb(118, 116, 245), TEXT),
        ButtonKind::Secondary => (SURFACE_2, SURFACE_3, TEXT),
        ButtonKind::Ghost => (BG, SURFACE, TEXT_2),
        ButtonKind::Danger => (
            Color32::from_rgb(54, 28, 28),
            Color32::from_rgb(82, 36, 34),
            RED,
        ),
    };
    let fill = mix(normal, hovered, hover);
    let fill = if pressed { mix(fill, BG, 0.12) } else { fill };
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(RADIUS_CONTROL), fill);
    painter.text(
        rect.center() - egui::vec2(0.0, 0.5),
        Align2::CENTER_CENTER,
        text,
        font,
        fg,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn icon_button(ui: &mut Ui, icon: Icon, size: f32, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(resp.id, resp.hovered() || active, 0.10);
    let painter = ui.painter();
    if hover > 0.01 {
        let fill = if active {
            SURFACE_2
        } else {
            mix(BG, SURFACE, hover)
        };
        painter.circle_filled(rect.center(), size * 0.5, fill);
    }
    let color = if active || resp.hovered() {
        TEXT
    } else {
        TEXT_2
    };
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(size * 0.62));
    paint_icon(painter, icon_rect, icon, color, 1.9);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn circle_button(ui: &mut Ui, icon: Icon, size: f32, fill: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(resp.id, resp.hovered(), 0.10);
    let bg = mix(fill, mix(fill, TEXT, 0.22), hover);
    let painter = ui.painter();
    painter.circle_filled(rect.center(), size * 0.5, bg);
    paint_icon(
        painter,
        Rect::from_center_size(rect.center(), Vec2::splat(size * 0.52)),
        icon,
        BG,
        2.0,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Rounded pill used for tags and small metadata.
pub fn chip(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    let font = semibold(10.5);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), fg);
    let width = galley.size().x + 14.0;
    let height = 20.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(6.0), bg);
    painter.text(
        rect.center() - egui::vec2(0.0, 0.5),
        Align2::CENTER_CENTER,
        text,
        font,
        fg,
    );
    resp
}

/// A compact rounded progress bar without text.
pub fn progress_bar(ui: &mut Ui, fraction: f32, color: Color32, height: f32) -> Response {
    let width = ui.available_width();
    progress_bar_sized(ui, width, fraction, color, height)
}

pub fn progress_bar_sized(
    ui: &mut Ui,
    width: f32,
    fraction: f32,
    color: Color32,
    height: f32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width.max(1.0), height), Sense::hover());
    let painter = ui.painter();
    let rounding = Rounding::same(height * 0.5);
    painter.rect_filled(rect, rounding, SURFACE_2);
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.001 {
        let fill_w = (rect.width() * fraction).clamp(height.min(rect.width()), rect.width());
        let fill_rect = Rect::from_min_size(rect.min, egui::vec2(fill_w, height));
        painter.rect_filled(fill_rect, rounding, color);
    }
    resp
}

/// iOS-like switch.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(40.0, 24.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *on, 0.14);
    let bg = mix(SURFACE_2, GREEN, t);
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(12.0), bg);
    let travel = (rect.width() - 24.0).max(0.0);
    let cx = rect.left() + 12.0 + travel * t;
    painter.circle_filled(Pos2::new(cx, rect.center().y), 9.0, TEXT);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Custom slider matching the Nusa look: dark rail, indigo fill, white knob.
pub fn slider(ui: &mut Ui, value: &mut f32, range: RangeInclusive<f32>, width: f32) -> Response {
    let (rect, mut resp) =
        ui.allocate_exact_size(egui::vec2(width.max(40.0), 22.0), Sense::click_and_drag());
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(f32::EPSILON);
    let knob_r = 8.0;
    let track_left = rect.left() + knob_r;
    let track_right = rect.right() - knob_r;

    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - track_left) / (track_right - track_left).max(1.0)).clamp(0.0, 1.0);
            let new_value = min + t * span;
            if (new_value - *value).abs() > f32::EPSILON {
                *value = new_value;
                resp.mark_changed();
            }
        }
    }

    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let cx = track_left + (track_right - track_left) * t;
    let rail = Rect::from_min_max(
        Pos2::new(track_left, rect.center().y - 2.0),
        Pos2::new(track_right, rect.center().y + 2.0),
    );
    let painter = ui.painter();
    painter.rect_filled(rail, Rounding::same(2.0), SURFACE_2);
    let fill = Rect::from_min_max(rail.min, Pos2::new(cx, rail.max.y));
    painter.rect_filled(fill, Rounding::same(2.0), INDIGO);
    let knob_radius = if resp.dragged() || resp.hovered() {
        knob_r + 0.7
    } else {
        knob_r
    };
    painter.circle_filled(Pos2::new(cx, rect.center().y), knob_radius, TEXT);
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Framed single-line input with a subtle indigo focus ring.
pub fn text_field(ui: &mut Ui, value: &mut String, hint: &str, width: f32) -> Response {
    let frame = Frame::none()
        .fill(SURFACE)
        .rounding(Rounding::same(RADIUS_CONTROL))
        .inner_margin(Margin::symmetric(10.0, 7.0));
    let out = frame.show(ui, |ui| {
        ui.add_sized(
            [(width - 20.0).max(20.0), 20.0],
            egui::TextEdit::singleline(value)
                .frame(false)
                .hint_text(RichText::new(hint).font(regular(12.5)).color(TEXT_3))
                .font(regular(13.0))
                .text_color(TEXT)
                .margin(Margin::ZERO),
        )
    });
    let resp = out.inner;
    if resp.has_focus() {
        ui.painter().rect_stroke(
            out.response.rect,
            Rounding::same(RADIUS_CONTROL),
            Stroke::new(1.0_f32, INDIGO),
        );
    }
    resp
}

pub fn multiline_field(
    ui: &mut Ui,
    value: &mut String,
    hint: &str,
    width: f32,
    rows: usize,
) -> Response {
    let frame = Frame::none()
        .fill(SURFACE)
        .rounding(Rounding::same(RADIUS_CONTROL))
        .inner_margin(Margin::symmetric(10.0, 7.0));
    let out = frame.show(ui, |ui| {
        ui.add_sized(
            [(width - 20.0).max(20.0), (rows as f32 * 19.0)],
            egui::TextEdit::multiline(value)
                .frame(false)
                .hint_text(RichText::new(hint).font(regular(12.5)).color(TEXT_3))
                .font(mono(12.0))
                .text_color(TEXT)
                .desired_rows(rows)
                .margin(Margin::ZERO),
        )
    });
    let resp = out.inner;
    if resp.has_focus() {
        ui.painter().rect_stroke(
            out.response.rect,
            Rounding::same(RADIUS_CONTROL),
            Stroke::new(1.0_f32, INDIGO),
        );
    }
    resp
}

// ---------------------------------------------------------------------------
// Empty state (Nusa's dashed card with a coloured round icon)
// ---------------------------------------------------------------------------

fn rounded_rect_points(rect: Rect, radius: f32) -> Vec<Pos2> {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let mut points = Vec::with_capacity(40);
    let corners = [
        (
            Pos2::new(rect.right() - r, rect.top() + r),
            -std::f32::consts::FRAC_PI_2,
        ), // top-right
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0), // bottom-right
        (
            Pos2::new(rect.left() + r, rect.bottom() - r),
            std::f32::consts::FRAC_PI_2,
        ), // bottom-left
        (
            Pos2::new(rect.left() + r, rect.top() + r),
            std::f32::consts::PI,
        ), // top-left
    ];
    for (center, start) in corners {
        for step in 0..=6 {
            let angle = start + std::f32::consts::FRAC_PI_2 * (step as f32 / 6.0);
            points.push(Pos2::new(
                center.x + angle.cos() * r,
                center.y + angle.sin() * r,
            ));
        }
    }
    points.push(points[0]);
    points
}

fn dashed_rounded_rect(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    stroke: Stroke,
    dash: f32,
    gap: f32,
) {
    let points = rounded_rect_points(rect, radius);
    let period = dash + gap;
    let mut distance = 0.0;
    for pair in points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let seg = a.distance(b);
        if seg <= f32::EPSILON {
            continue;
        }
        let dir = (b - a) / seg;
        let mut pos = 0.0;
        while pos < seg {
            let phase = (distance + pos) % period;
            let in_dash = phase < dash;
            let run = if in_dash {
                dash - phase
            } else {
                period - phase
            };
            let end = (pos + run).min(seg);
            if in_dash {
                painter.line_segment([a + dir * pos, a + dir * end], stroke);
            }
            pos = end;
        }
        distance += seg;
    }
}

/// A clickable dashed card with a round icon, title and subtitle, like the
/// empty Shelf / Notes pages in Nusa.
pub fn empty_state(
    ui: &mut Ui,
    height: f32,
    icon: Icon,
    icon_fill: Color32,
    title: &str,
    subtitle: &str,
) -> Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter();
    let border = if hovered {
        mix(SURFACE_3, TEXT_2, 0.35)
    } else {
        SURFACE_3
    };
    dashed_rounded_rect(
        painter,
        rect.shrink(0.5),
        RADIUS_CARD,
        Stroke::new(1.0_f32, border),
        4.5,
        4.0,
    );

    let center = rect.center();
    let top = center.y - 36.0;
    let circle = Pos2::new(center.x, top + 14.0);
    painter.circle_filled(circle, 14.0, icon_fill);
    paint_icon(
        painter,
        Rect::from_center_size(circle, Vec2::splat(17.0)),
        icon,
        BG,
        2.0,
    );
    painter.text(
        Pos2::new(center.x, top + 42.0),
        Align2::CENTER_CENTER,
        title,
        semibold(14.0),
        TEXT,
    );
    painter.text(
        Pos2::new(center.x, top + 60.0),
        Align2::CENTER_CENTER,
        subtitle,
        regular(11.5),
        TEXT_2,
    );
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

// ---------------------------------------------------------------------------
// Expansion helpers
// ---------------------------------------------------------------------------

/// The animated panel shape: a rounded notch floating at the top edge, with
/// all four corners curved like Nusa's panel captures.
pub fn panel_frame(radius: f32, margin: Margin) -> Frame {
    Frame::none()
        .fill(BG)
        .rounding(Rounding::same(radius))
        .inner_margin(margin)
}

/// Centered page dots. Returns the index of a clicked dot.
pub fn page_dots(ui: &mut Ui, height: f32, current: usize, len: usize) -> Option<usize> {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    if len == 0 {
        return None;
    }
    let slot = 18.0;
    let total = slot * len as f32;
    let start_x = rect.center().x - total * 0.5 + slot * 0.5;
    let mut clicked = None;
    for i in 0..len {
        let cx = start_x + i as f32 * slot;
        let hit = Rect::from_center_size(Pos2::new(cx, rect.center().y), Vec2::new(18.0, 20.0));
        let resp = ui.interact(hit, ui.id().with(("page_dot", i)), Sense::click());
        let hovered = resp.hovered();
        if resp.clicked() {
            clicked = Some(i);
        }
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let (dot_w, color) = if i == current {
            (14.0, TEXT)
        } else if hovered {
            (4.0, TEXT_2)
        } else {
            (4.0, TEXT_3)
        };
        let dot = Rect::from_center_size(Pos2::new(cx, rect.center().y), Vec2::new(dot_w, 4.0));
        ui.painter().rect_filled(dot, Rounding::same(2.0), color);
    }
    clicked
}

/// One entry of Nusa's rounded icon dock.
#[derive(Clone, Copy, Debug)]
pub struct PageTab {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: Icon,
    pub accent: Color32,
}

/// The dark capsule dock Nusa reveals when the pointer reaches the bottom
/// edge: one icon per page, the active one tinted with its accent colour and
/// a thin separator before Settings.
pub fn page_dock(ui: &mut Ui, height: f32, tabs: &[PageTab], current: usize) -> Option<usize> {
    let width = ui.available_width();
    let (area, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    if tabs.is_empty() {
        return None;
    }

    let item_w = 26.0;
    let sep_w = 9.0;
    let pad_x = 10.0;
    let has_separator = tabs
        .iter()
        .enumerate()
        .any(|(i, tab)| i > 0 && tab.id == "settings");
    let total = pad_x * 2.0 + item_w * tabs.len() as f32 + if has_separator { sep_w } else { 0.0 };
    let capsule_h = 24.0_f32.min(height - 2.0).max(18.0);
    let capsule = Rect::from_center_size(area.center(), egui::vec2(total, capsule_h));
    ui.painter()
        .rect_filled(capsule, Rounding::same(capsule_h * 0.5), SURFACE);

    let mut x = capsule.left() + pad_x;
    let mut clicked = None;
    for (i, tab) in tabs.iter().enumerate() {
        if i > 0 && tab.id == "settings" {
            let line_x = x + sep_w * 0.5;
            ui.painter().line_segment(
                [
                    Pos2::new(line_x, capsule.center().y - 6.0),
                    Pos2::new(line_x, capsule.center().y + 6.0),
                ],
                Stroke::new(1.0_f32, SURFACE_3),
            );
            x += sep_w;
        }

        let center = Pos2::new(x + item_w * 0.5, capsule.center().y);
        let hit = Rect::from_center_size(center, egui::vec2(item_w, capsule_h));
        let resp = ui
            .interact(hit, ui.id().with(("page_dock", i)), Sense::click())
            .on_hover_text(tab.title);
        let active = i == current;
        let hovered = resp.hovered() && !active;
        if hovered {
            ui.painter()
                .rect_filled(hit.shrink(1.0), Rounding::same(7.0), SURFACE_2);
        }
        let color = if active {
            tab.accent
        } else if resp.hovered() {
            TEXT
        } else {
            TEXT_2
        };
        paint_icon(
            ui.painter(),
            Rect::from_center_size(center, Vec2::splat(14.0)),
            tab.icon,
            color,
            if active { 2.1 } else { 1.8 },
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(i);
        }
        x += item_w;
    }
    clicked
}

/// Left/right chevrons painted in the panel padding (like Nusa's page arrows).
pub fn nav_arrow(ui: &mut Ui, id: &'static str, icon: Icon, center: Pos2) -> Response {
    let hit = Rect::from_center_size(center, Vec2::new(22.0, 30.0));
    let resp = ui.interact(hit, ui.id().with(id), Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(resp.id, resp.hovered(), 0.10);
    let painter = ui.painter();
    if hover > 0.01 {
        painter.circle_filled(center, 13.0, mix(BG, SURFACE, hover));
    }
    let color = if resp.hovered() { TEXT } else { TEXT_2 };
    paint_icon(
        painter,
        Rect::from_center_size(center, Vec2::splat(14.0)),
        icon,
        color,
        1.7,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Small labelled metric card used by the System Monitor.
pub fn stat_card(
    ui: &mut Ui,
    width: f32,
    height: f32,
    label: &str,
    value: &str,
    fraction: f32,
    accent: Color32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(RADIUS_CARD), SURFACE);
    painter.text(
        Pos2::new(rect.left() + 14.0, rect.top() + 12.0),
        Align2::LEFT_TOP,
        label,
        regular(11.5),
        TEXT_2,
    );
    let value_size = if value.len() > 9 { 20.0 } else { 25.0 };
    painter.text(
        Pos2::new(rect.left() + 14.0, rect.top() + 28.0),
        Align2::LEFT_TOP,
        value,
        semibold(value_size),
        TEXT,
    );
    let bar = Rect::from_min_max(
        Pos2::new(rect.left() + 14.0, rect.bottom() - 17.0),
        Pos2::new(rect.right() - 14.0, rect.bottom() - 12.0),
    );
    painter.rect_filled(bar, Rounding::same(2.5), SURFACE_2);
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.001 {
        let fill_w = (bar.width() * fraction).clamp(5.0_f32.min(bar.width()), bar.width());
        let fill = Rect::from_min_size(bar.min, Vec2::new(fill_w, bar.height()));
        painter.rect_filled(fill, Rounding::same(2.5), accent);
    }
    resp
}

/// A compact card that holds a label/value pair (network, cores, disk...).
pub fn mini_stat(
    ui: &mut Ui,
    width: f32,
    height: f32,
    label: &str,
    value: &str,
    accent: Color32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(RADIUS_CONTROL), SURFACE);
    let dot = Pos2::new(rect.left() + 13.0, rect.center().y);
    painter.circle_filled(dot, 3.0, accent);
    painter.text(
        Pos2::new(rect.left() + 23.0, rect.top() + 7.0),
        Align2::LEFT_TOP,
        label,
        regular(10.5),
        TEXT_2,
    );
    painter.text(
        Pos2::new(rect.left() + 23.0, rect.top() + 21.0),
        Align2::LEFT_TOP,
        value,
        semibold(12.5),
        TEXT,
    );
    resp
}

/// A single row inside a card: left label, optional secondary line, right value.
pub fn setting_row(
    ui: &mut Ui,
    title: &str,
    description: &str,
    right: impl FnOnce(&mut Ui) -> Response,
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            label(ui, title, regular(13.0), TEXT);
            if !description.is_empty() {
                label(ui, description, regular(10.5), TEXT_3);
            }
        });
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            right(ui);
        });
    });
}
