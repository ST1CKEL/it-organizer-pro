//! Fluent-inspired native tokens shared by every workspace and dialog.
use crate::preferences::Density;
use eframe::egui::{self, Color32, RichText, Stroke};

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub canvas: Color32,
    pub navigation: Color32,
    pub surface: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub border: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub accent: Color32,
    pub danger: Color32,
    pub warning: Color32,
}
impl Palette {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                canvas: Color32::from_rgb(31, 31, 31),
                navigation: Color32::from_rgb(32, 32, 32),
                surface: Color32::from_rgb(41, 41, 41),
                text: Color32::from_rgb(245, 245, 245),
                secondary: Color32::from_rgb(189, 189, 189),
                border: Color32::from_rgb(82, 82, 82),
                hover: Color32::from_rgb(56, 56, 56),
                selected: Color32::from_rgb(31, 48, 65),
                accent: Color32::from_rgb(71, 158, 245),
                danger: Color32::from_rgb(241, 112, 123),
                warning: Color32::from_rgb(250, 188, 111),
            }
        } else {
            Self {
                canvas: Color32::from_rgb(250, 250, 250),
                navigation: Color32::from_rgb(245, 245, 245),
                surface: Color32::WHITE,
                text: Color32::from_rgb(36, 36, 36),
                secondary: Color32::from_rgb(97, 97, 97),
                border: Color32::from_rgb(209, 209, 209),
                hover: Color32::from_rgb(235, 235, 235),
                selected: Color32::from_rgb(235, 243, 252),
                accent: Color32::from_rgb(15, 108, 189),
                danger: Color32::from_rgb(177, 14, 28),
                warning: Color32::from_rgb(138, 69, 0),
            }
        }
    }
}
pub(super) fn apply(ctx: &egui::Context, dark: bool, density: Density, reduce_motion: bool) {
    let p = Palette::new(dark);
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    let mut style = egui::Style::default();
    style.visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    style.spacing.item_spacing = egui::vec2(
        8.0,
        if density == Density::Compact {
            6.0
        } else {
            8.0
        },
    );
    style.spacing.button_padding = egui::vec2(
        12.0,
        if density == Density::Compact {
            4.0
        } else {
            6.0
        },
    );
    style.spacing.interact_size.y = if density == Density::Compact {
        28.0
    } else {
        34.0
    };
    style.spacing.window_margin = egui::Margin::same(24);
    style.spacing.menu_margin = egui::Margin::same(8);
    style.animation_time = if reduce_motion { 0.0 } else { 0.12 };
    for (name, size) in [
        (egui::TextStyle::Body, 16.0),
        (egui::TextStyle::Small, 13.0),
        (egui::TextStyle::Monospace, 14.0),
    ] {
        style.text_styles.insert(
            name.clone(),
            if name == egui::TextStyle::Monospace {
                egui::FontId::monospace(size)
            } else {
                egui::FontId::proportional(size)
            },
        );
    }
    let medium = egui::FontFamily::Name("Red Hat Medium".into());
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(15.0, medium.clone()),
    );
    style
        .text_styles
        .insert(egui::TextStyle::Heading, egui::FontId::new(28.0, medium));
    style.visuals.override_text_color = Some(p.text);
    style.visuals.weak_text_color = Some(p.secondary);
    style.visuals.panel_fill = p.canvas;
    style.visuals.window_fill = p.surface;
    style.visuals.faint_bg_color = p.navigation;
    style.visuals.extreme_bg_color = p.surface;
    style.visuals.text_edit_bg_color = Some(p.surface);
    style.visuals.code_bg_color = p.navigation;
    style.visuals.hyperlink_color = p.accent;
    style.visuals.error_fg_color = p.danger;
    style.visuals.warn_fg_color = p.warning;
    style.visuals.selection.bg_fill = p.selected;
    style.visuals.selection.stroke = Stroke::new(1.5, p.accent);
    style.visuals.window_corner_radius = egui::CornerRadius::same(8);
    style.visuals.menu_corner_radius = egui::CornerRadius::same(4);
    style.visuals.window_stroke = Stroke::new(1.0, p.border);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(4);
    for (widget, fill) in [
        (&mut style.visuals.widgets.inactive, p.surface),
        (&mut style.visuals.widgets.hovered, p.hover),
        (&mut style.visuals.widgets.active, p.selected),
        (&mut style.visuals.widgets.open, p.selected),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.fg_stroke = Stroke::new(1.0, p.text);
        widget.bg_stroke = Stroke::new(1.0, p.border);
        widget.corner_radius = egui::CornerRadius::same(4);
        widget.expansion = 0.0;
    }
    style.visuals.widgets.active.bg_stroke = Stroke::new(2.0, p.accent);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.secondary);
    ctx.set_global_style(style);
}
pub(super) fn primary(ui: &mut egui::Ui, label: &str) -> egui::Response {
    primary_sized(ui, label, egui::Vec2::ZERO)
}
pub(super) fn primary_sized(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> egui::Response {
    ui.scope(|ui| {
        let widget = &mut ui.style_mut().visuals.widgets.inactive;
        widget.weak_bg_fill = Color32::from_rgb(15, 108, 189);
        widget.bg_fill = widget.weak_bg_fill;
        widget.bg_stroke = Stroke::NONE;
        ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(17, 94, 163);
        ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::from_rgb(12, 59, 94);
        ui.add(egui::Button::new(RichText::new(label).color(Color32::WHITE)).min_size(size))
    })
    .inner
}
pub(super) fn nav(ui: &mut egui::Ui, selected: bool, label: &str, height: f32) -> egui::Response {
    let response = ui.add_sized(
        [ui.available_width(), height],
        egui::Button::selectable(selected, label)
            .right_text("")
            .stroke(Stroke::NONE)
            .wrap(),
    );
    if selected {
        let p = Palette::new(ui.visuals().dark_mode);
        let rect = egui::Rect::from_min_max(
            response.rect.left_top() + egui::vec2(0.0, 10.0),
            response.rect.left_bottom() + egui::vec2(3.0, -10.0),
        );
        ui.painter().rect_filled(rect, 2.0, p.accent);
    }
    response
}
pub(super) fn tab(ui: &mut egui::Ui, selected: bool, label: &str) -> egui::Response {
    let response = ui.add(
        egui::Button::selectable(selected, label)
            .stroke(Stroke::NONE)
            .frame_when_inactive(false),
    );
    if selected {
        let y = response.rect.bottom() - 1.0;
        ui.painter().line_segment(
            [
                egui::pos2(response.rect.left() + 8.0, y),
                egui::pos2(response.rect.right() - 8.0, y),
            ],
            Stroke::new(3.0, Palette::new(ui.visuals().dark_mode).accent),
        );
    }
    response
}
pub(super) fn surface(ui: &egui::Ui) -> egui::Frame {
    let p = Palette::new(ui.visuals().dark_mode);
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(8)
        .inner_margin(20)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn luminance(c: Color32) -> f64 {
        let v = [c.r(), c.g(), c.b()].map(|x| {
            let x = x as f64 / 255.0;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        });
        v[0] * 0.2126 + v[1] * 0.7152 + v[2] * 0.0722
    }
    fn contrast(a: Color32, b: Color32) -> f64 {
        let a = luminance(a);
        let b = luminance(b);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    #[test]
    fn text_status_and_action_tokens_are_readable_in_both_themes() {
        for dark in [false, true] {
            let p = Palette::new(dark);
            for bg in [p.canvas, p.navigation, p.surface, p.selected] {
                for fg in [p.text, p.secondary, p.accent, p.danger, p.warning] {
                    assert!(contrast(fg, bg) >= 4.5, "{fg:?} on {bg:?}");
                }
            }
        }
        for bg in [
            Color32::from_rgb(15, 108, 189),
            Color32::from_rgb(17, 94, 163),
            Color32::from_rgb(12, 59, 94),
        ] {
            assert!(contrast(Color32::WHITE, bg) >= 4.5);
        }
    }
}

pub(super) fn dialog(ctx: &egui::Context) -> egui::Frame {
    egui::Frame::popup(&ctx.global_style())
        .inner_margin(24)
        .corner_radius(8)
}
