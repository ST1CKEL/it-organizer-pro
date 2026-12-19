//! Native workspace colors, typography and shared controls.
use crate::preferences::Density;
use eframe::egui::{self, Color32, RichText, Stroke};

mod icons;
pub(super) use icons::{Icon, icon};

pub(super) const COMMAND_KEYS: &str = if cfg!(target_os = "macos") {
    "Cmd + Umschalt + P"
} else {
    "Strg + Umschalt + P"
};

// Keep the shortcut inside its search control, without adding extra focus targets.
#[derive(Clone, Copy)]
pub(super) struct Shortcut {
    letter: &'static str,
    shift: bool,
}

impl Shortcut {
    pub const COMMANDS: Self = Self { letter: "P", shift: true };
    pub const SESSIONS: Self = Self { letter: "O", shift: true };
    pub const SERVERS: Self = Self { letter: "K", shift: false };
    pub const REMOTE: Self = Self { letter: "K", shift: true };
    #[cfg(target_os = "macos")]
    pub const SETTINGS: Self = Self { letter: ",", shift: false };

    pub fn show(self, ui: &mut egui::Ui) {
        let modifier = if cfg!(target_os = "macos") { "Cmd" } else { "Strg" };
        let shift = if self.shift { " + Umschalt" } else { "" };
        let key = if self.letter == "," { "Komma" } else { self.letter };
        let description = format!("{modifier}{shift} + {key}");
        let (rect, response) = ui.allocate_exact_size(egui::vec2(self.width(), 22.0), egui::Sense::hover());
        self.paint(ui, rect.right_center());
        response.accessible_name(&description).on_hover_text(description);
    }

    const MODIFIER_WIDTH: f32 = if cfg!(target_os = "macos") { 20.0 } else { 34.0 };

    pub fn width(self) -> f32 {
        Self::MODIFIER_WIDTH + 23.0 + if self.shift { 23.0 } else { 0.0 }
    }

    pub fn paint(self, ui: &egui::Ui, right: egui::Pos2) {
        let p = Palette::new(ui.visuals().dark_mode);
        let painter = ui.painter();
        let fill = if ui.visuals().dark_mode { p.hover } else { p.surface };
        let mut x = right.x - self.width();
        let mut cap = |width: f32| {
            let center = egui::pos2(x + width * 0.5, right.y);
            let rect = egui::Rect::from_center_size(center, egui::vec2(width, 20.0));
            painter.rect_filled(rect, 5, fill);
            painter.rect_stroke(rect, 5, (1.0, p.border), egui::StrokeKind::Inside);
            x += width + 3.0;
            center
        };
        let stroke = egui::Stroke::new(1.25, p.secondary);
        let mut font = egui::TextStyle::Button.resolve(ui.style());
        font.size = 12.0;
        let shift = |center: egui::Pos2| {
            let shape = [
                (0.0, -5.5), (5.5, 0.0), (2.6, 0.0), (2.6, 5.0),
                (-2.6, 5.0), (-2.6, 0.0), (-5.5, 0.0),
            ];
            let points = shape.map(|(x, y)| center + egui::vec2(x, y));
            painter.add(egui::Shape::closed_line(points.to_vec(), stroke));
        };
        if self.shift && cfg!(target_os = "macos") {
            shift(cap(20.0));
        }
        let center = cap(Self::MODIFIER_WIDTH);
        if cfg!(target_os = "macos") {
            // The embedded typefaces lack the Command glyph. Draw its four loops.
            let mut path = Vec::with_capacity(52);
            for corner in 0..4 {
                let turn = egui::emath::Rot2::from_angle(corner as f32 * std::f32::consts::FRAC_PI_2);
                for step in 0..=12 {
                    let (sin, cos) = (step as f32 * std::f32::consts::FRAC_PI_8).sin_cos();
                    path.push(center + turn * egui::vec2(4.0 - 2.0 * cos, 4.0 + 2.0 * sin));
                }
            }
            painter.add(egui::Shape::closed_line(path, stroke));
        } else {
            painter.text(center, egui::Align2::CENTER_CENTER, "Strg", font.clone(), p.secondary);
            if self.shift {
                shift(cap(20.0));
            }
        }
        painter.text(cap(20.0), egui::Align2::CENTER_CENTER, self.letter, font, p.secondary);
    }
}

pub(super) fn bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("Red Hat Bold".into()))
}

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub canvas: Color32,
    pub navigation: Color32,
    pub surface: Color32,
    pub field: Color32,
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
                canvas: Color32::from_rgb(17, 21, 21),
                navigation: Color32::from_rgb(7, 46, 34),
                surface: Color32::from_rgb(32, 38, 38),
                field: Color32::from_rgb(11, 26, 22),
                text: Color32::from_rgb(248, 251, 250),
                secondary: Color32::from_rgb(196, 208, 204),
                border: Color32::from_rgb(62, 79, 74),
                hover: Color32::from_rgb(24, 58, 46),
                selected: Color32::from_rgb(24, 76, 56),
                accent: Color32::from_rgb(143, 236, 188),
                danger: Color32::from_rgb(255, 170, 161),
                warning: Color32::from_rgb(248, 197, 119),
            }
        } else {
            Self {
                canvas: Color32::from_rgb(246, 248, 247),
                navigation: Color32::from_rgb(239, 243, 241),
                surface: Color32::WHITE,
                field: Color32::WHITE,
                text: Color32::from_rgb(19, 37, 31),
                secondary: Color32::from_rgb(77, 94, 88),
                border: Color32::from_rgb(212, 223, 218),
                hover: Color32::from_rgb(236, 244, 239),
                selected: Color32::from_rgb(222, 241, 230),
                accent: Color32::from_rgb(6, 97, 63),
                danger: Color32::from_rgb(177, 14, 28),
                warning: Color32::from_rgb(138, 69, 0),
            }
        }
    }
}
pub(super) fn apply(ctx: &egui::Context, dark: bool, density: Density, reduce_motion: bool) {
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    let mut style = egui::Style::default();
    style.visuals = visuals(dark);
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
        (egui::TextStyle::Body, 15.0),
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
        .insert(egui::TextStyle::Heading, bold(27.0));
    ctx.set_global_style(style);
}
pub(super) fn visuals(dark: bool) -> egui::Visuals {
    let p = Palette::new(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.override_text_color = Some(p.text);
    visuals.weak_text_color = Some(p.secondary);
    visuals.panel_fill = p.canvas;
    visuals.window_fill = p.surface;
    visuals.faint_bg_color = p.navigation;
    visuals.extreme_bg_color = p.field;
    visuals.text_edit_bg_color = Some(p.field);
    visuals.code_bg_color = p.navigation;
    visuals.hyperlink_color = p.accent;
    visuals.error_fg_color = p.danger;
    visuals.warn_fg_color = p.warning;
    visuals.selection.bg_fill = p.selected;
    visuals.text_cursor.stroke = Stroke::new(1.7, p.accent);
    visuals.selection.stroke = Stroke::new(1.5, p.accent);
    visuals.window_corner_radius = egui::CornerRadius::same(14);
    visuals.menu_corner_radius = egui::CornerRadius::same(10);
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.noninteractive.bg_fill = p.navigation;
    visuals.widgets.noninteractive.weak_bg_fill = p.navigation;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);
    for (widget, fill) in [
        (&mut visuals.widgets.inactive, p.surface),
        (&mut visuals.widgets.hovered, p.hover),
        (&mut visuals.widgets.active, p.selected),
        (&mut visuals.widgets.open, p.selected),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.fg_stroke = Stroke::new(1.0, p.text);
        widget.bg_stroke = Stroke::new(1.0, p.border);
        widget.corner_radius = egui::CornerRadius::same(8);
        widget.expansion = 0.0;
    }
    visuals.widgets.active.bg_stroke = Stroke::new(1.5, p.accent);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.secondary.gamma_multiply(0.65));
    visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);
    visuals
}
pub(super) fn primary(ui: &mut egui::Ui, label: &str) -> egui::Response {
    primary_button(ui, egui::Button::new(label))
}
pub(super) fn primary_sized(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> egui::Response {
    let centered = (egui::Atom::grow(), label, egui::Atom::grow());
    primary_button(ui, egui::Button::new(centered).min_size(size))
}

pub(super) fn primary_icon(ui: &mut egui::Ui, icon: Icon, label: &str) -> egui::Response {
    primary_button(ui, egui::Button::new((icon.atom(16.0), label)))
}

// White actions on dark surfaces, forest green actions on white.
fn action_colors(dark: bool) -> (Color32, [Color32; 3]) {
    if dark {
        (
            Color32::from_rgb(5, 62, 42),
            [
                Color32::WHITE,
                Color32::from_rgb(225, 248, 235),
                Color32::from_rgb(192, 230, 207),
            ],
        )
    } else {
        (
            Color32::WHITE,
            [
                Color32::from_rgb(5, 88, 59),
                Color32::from_rgb(6, 107, 71),
                Color32::from_rgb(4, 65, 43),
            ],
        )
    }
}

fn primary_button(ui: &mut egui::Ui, button: egui::Button<'_>) -> egui::Response {
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        let (ink, [normal, hover, pressed]) = action_colors(visuals.dark_mode);
        visuals.override_text_color = Some(ink);
        let widgets = &mut visuals.widgets;
        for (widget, fill) in [
            (&mut widgets.inactive, normal),
            (&mut widgets.hovered, hover),
            (&mut widgets.active, pressed),
            (&mut widgets.open, pressed),
        ] {
            widget.weak_bg_fill = fill;
            widget.bg_fill = fill;
            widget.bg_stroke = Stroke::NONE;
            widget.fg_stroke.color = ink;
        }
        let response = ui.add(button);
        if response.has_focus() {
            let accent = Palette::new(ui.visuals().dark_mode).accent;
            ui.painter().rect_stroke(response.rect.expand(3.0), 9, (1.5, accent), egui::StrokeKind::Inside);
        }
        response
    })
    .inner
}
pub(super) fn title_icon(ui: &mut egui::Ui, icon: Icon, size: f32) {
    let (tile, _) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::hover());
    let painter = ui.painter();
    let radius = (size * 0.27).round() as u8;
    let dark = ui.visuals().dark_mode;
    let fill = action_colors(false).1[0];
    painter.add(surface_shadow(dark).as_shape(tile, radius));
    painter.rect_filled(tile, radius, fill);
    let edge = if dark { 75 } else { 42 };
    painter.rect_stroke(
        tile.shrink(0.75), radius - 1, (1.0, Color32::from_white_alpha(edge)),
        egui::StrokeKind::Inside,
    );
    icon.paint(painter, tile.shrink(size * 0.23), Color32::WHITE);
}

pub(super) fn icon_tile(ui: &egui::Ui, tile: egui::Rect, icon: Icon) {
    let p = Palette::new(ui.visuals().dark_mode);
    let r = (tile.width() * 0.26) as u8;
    let painter = ui.painter();
    painter.rect_filled(tile, r, p.selected.gamma_multiply(0.76));
    let inset = tile.width() * 0.23;
    icon.paint(painter, tile.shrink(inset), p.accent);
}

/// Used inside the horizontal action bar of a server tab.
pub(super) fn subheading(ui: &mut egui::Ui, symbol: Icon, title: &str) {
    let p = Palette::new(ui.visuals().dark_mode);
    icon(ui, symbol, 22.0, p.accent);
    ui.heading(RichText::new(title).font(bold(22.0)));
}

pub(super) fn section_heading(ui: &mut egui::Ui, symbol: Icon, title: &str) {
    let p = Palette::new(ui.visuals().dark_mode);
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = 24.0;
        ui.spacing_mut().item_spacing.x = 9.0;
        icon(ui, symbol, 21.0, p.accent);
        section_title(ui, title);
    });
}

pub(super) fn segments(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
    let p = Palette::new(ui.visuals().dark_mode);
    egui::Frame::new()
        .fill(if ui.visuals().dark_mode { p.field } else { p.navigation })
        .corner_radius(10)
        .inner_margin(4)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.spacing_mut().button_padding = egui::vec2(9.0, 4.0);
                ui.spacing_mut().interact_size.y = 30.0;
                content(ui);
            });
        });
}

pub(super) fn segment(
    ui: &mut egui::Ui,
    active: bool,
    icon: Option<Icon>,
    label: &str,
) -> egui::Response {
    let p = Palette::new(ui.visuals().dark_mode);
    let text = RichText::new(label).color(if active { p.accent } else { p.secondary });
    let button = match icon {
        Some(icon) => egui::Button::new((icon.atom(16.0), text)),
        None => egui::Button::new(text),
    }.selected(active).frame_when_inactive(active);
    ui.add(if active { button.fill(p.surface).stroke((1.0, p.border)) } else { button })
}

pub(super) fn search_field(
    ui: &mut egui::Ui,
    edit: egui::TextEdit<'_>,
    description: &str,
) -> egui::Response {
    let p = Palette::new(ui.visuals().dark_mode);
    let response = ui
        .add(edit.margin(egui::Margin { left: 34, right: 10, top: 7, bottom: 7 }))
        .accessible_name(description);
    let icon = egui::Rect::from_center_size(
        response.rect.left_center() + egui::vec2(17.0, 0.0),
        egui::Vec2::splat(16.0),
    );
    Icon::Search.paint(
        ui.painter(),
        icon,
        if response.has_focus() { p.accent } else { p.secondary },
    );
    response
}

fn home_glyph(painter: &egui::Painter, rect: egui::Rect, color: Color32) {
    let scale = rect.width().min(rect.height()) / 20.0;
    let point = |x, y| rect.center() + egui::vec2(x, y) * scale;
    let stroke = Stroke::new(1.7 * scale, color);
    painter.add(egui::Shape::line(vec![point(-9.0, -0.5), point(0.0, -8.0), point(9.0, -0.5)], stroke));
    painter.add(egui::Shape::line(vec![
        point(-6.5, -2.0), point(-6.5, 7.5), point(-2.0, 7.5), point(-2.0, 2.0),
        point(2.0, 2.0), point(2.0, 7.5), point(6.5, 7.5), point(6.5, -2.0),
    ], stroke));
}

fn server_glyph(painter: &egui::Painter, rect: egui::Rect, color: Color32) {
    let size = rect.width().min(rect.height() * 1.17);
    let stroke = Stroke::new((size * 0.085).clamp(1.0, 2.0), color);
    for offset in [-0.24, 0.24] {
        let center = rect.center() + egui::vec2(0.0, size * offset);
        let unit = egui::Rect::from_center_size(center, egui::vec2(size, size * 0.35));
        painter.rect_stroke(unit, 1, stroke, egui::StrokeKind::Inside);
        painter.circle_filled(center + egui::vec2(size * 0.25, 0.0), size * 0.06, color);
    }
}

pub(super) fn nav<'a>(
    ui: &mut egui::Ui,
    selected: bool,
    label: impl egui::IntoAtoms<'a>,
    height: f32,
) -> egui::Response {
    let response = ui.add_sized(
        [ui.available_width(), height],
        egui::Button::selectable(selected, label)
            .right_text("")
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
    tab_with_width(ui, selected, label, None)
}
pub(super) fn tab_with_width(
    ui: &mut egui::Ui,
    selected: bool,
    label: &str,
    width: Option<f32>,
) -> egui::Response {
    let palette = Palette::new(ui.visuals().dark_mode);
    let text = if selected {
        RichText::new(label).font(bold(15.0)).color(palette.accent)
    } else {
        RichText::new(label).color(palette.secondary)
    };
    let button = egui::Button::selectable(selected, text).frame_when_inactive(false);
    let response = if let Some(width) = width {
        let text_width = ui
            .painter()
            .layout_no_wrap(
                label.to_owned(),
                if selected { bold(15.0) } else { egui::TextStyle::Button.resolve(ui.style()) },
                palette.text,
            )
            .size()
            .x;
        if text_width + 2.0 * ui.spacing().button_padding.x <= width {
            ui.add(button)
        } else {
            ui.add_sized([width, 28.0], button.truncate())
        }
    } else {
        ui.add(button)
    };
    if selected {
        let y = response.rect.bottom() - 1.0;
        ui.painter().line_segment(
            [
                egui::pos2(response.rect.left() + 8.0, y),
                egui::pos2(response.rect.right() - 8.0, y),
            ],
            Stroke::new(2.5, palette.accent),
        );
    }
    response
}
pub(super) fn surface_shadow(dark: bool) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, 2],
        blur: 9,
        spread: 0,
        color: if dark {
            Color32::from_black_alpha(44)
        } else {
            Color32::from_rgba_unmultiplied(5, 47, 33, 17)
        },
    }
}

pub(super) fn surface(ui: &egui::Ui) -> egui::Frame {
    let p = Palette::new(ui.visuals().dark_mode);
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border.gamma_multiply(0.82)))
        .shadow(surface_shadow(ui.visuals().dark_mode))
        .corner_radius(14)
        .inner_margin(20)
}

/// Paint both backgrounds after measuring their contents. No second layout pass
/// is needed, so clicks and keyboard actions are only handled once.
pub(super) fn paired_surfaces(
    ui: &mut egui::Ui,
    frame: egui::Frame,
    left_fraction: f32,
    contents: impl FnOnce(&mut egui::Ui, &mut egui::Ui),
) {
    let bounds = ui.available_rect_before_wrap();
    let gap = 20.0;
    let split = bounds.left() + ((bounds.width() - gap) * left_fraction).round();
    let mut left = ui.new_child(egui::UiBuilder::new().max_rect(bounds.with_max_x(split)));
    let mut right = ui.new_child(egui::UiBuilder::new().max_rect(bounds.with_min_x(split + gap)));
    let mut a = frame.begin(&mut left);
    let mut b = frame.begin(&mut right);
    a.content_ui.set_width(a.content_ui.available_width());
    b.content_ui.set_width(b.content_ui.available_width());
    contents(&mut a.content_ui, &mut b.content_ui);
    let bottom = a.content_ui.min_rect().bottom().max(b.content_ui.min_rect().bottom());
    a.content_ui.expand_to_include_y(bottom);
    b.content_ui.expand_to_include_y(bottom);
    let first = a.end(&mut left).rect;
    let second = b.end(&mut right).rect;
    ui.advance_cursor_after_rect(first.union(second));
}

pub(super) fn section_title(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).font(bold(18.0)));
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
    fn paired_cards_end_at_the_taller_content_even_with_unequal_spacing() {
        let context = egui::Context::default();
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            let top = ui.cursor().top();
            paired_surfaces(ui, egui::Frame::new().inner_margin(10), 0.55, |a, b| {
                a.spacing_mut().item_spacing.y = 14.0;
                b.spacing_mut().item_spacing.y = 0.0;
                a.allocate_space(egui::vec2(50.0, 100.0));
                b.allocate_space(egui::vec2(30.0, 64.0));
                assert_eq!(b.min_rect().left() - a.min_rect().right(), 40.0);
            });
            assert_eq!(ui.min_rect().bottom() - top, 120.0);
        });
        output.textures_delta.clear();
    }

    #[test]
    fn light_workspace_pairs_white_surfaces_with_a_dark_navigation_rail() {
        let page = Palette::new(false);
        let rail = Palette::new(true);
        assert_eq!(page.surface, Color32::WHITE);
        assert_eq!(page.field, page.surface);
        assert!(rail.navigation.g() > rail.navigation.r());
        assert!(rail.navigation.g() > rail.navigation.b());
        assert!(contrast(rail.navigation, page.surface) > 10.0);
        assert!(contrast(rail.navigation, rail.text) > 10.0);
        for dark in [false, true] {
            let p = Palette::new(dark);
            let v = visuals(dark);
            assert_eq!(v.text_cursor.stroke.color, p.accent);
            assert_eq!(v.hyperlink_color, p.accent);
            assert_eq!(v.text_edit_bg_color, Some(p.field));
            let (_, [action, _, _]) = action_colors(dark);
            assert!(contrast(action, p.surface) >= 4.5);
        }
    }

    #[test]
    fn text_status_and_action_tokens_are_readable_in_both_themes() {
        for dark in [false, true] {
            let p = Palette::new(dark);
            for bg in [p.canvas, p.navigation, p.surface, p.selected, p.field, p.hover] {
                for fg in [p.text, p.secondary, p.accent, p.danger, p.warning] {
                    assert!(contrast(fg, bg) >= 4.5, "{fg:?} on {bg:?}");
                }
            }
            let (ink, fills) = action_colors(dark);
            for bg in fills {
                assert!(contrast(ink, bg) >= 4.5, "{ink:?} on {bg:?}");
            }
        }
    }
}

pub(super) fn modal(ctx: &egui::Context, key: &'static str) -> egui::Modal {
    #[cfg(feature = "ui-test")]
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("test-current-dialog"), key));
    let style = ctx.global_style();
    let palette = Palette::new(style.visuals.dark_mode);
    let dim = if style.visuals.dark_mode { 155 } else { 82 };
    let frame = egui::Frame::popup(&style)
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(egui::Margin::symmetric(22, 18))
        .corner_radius(14);
    egui::Modal::new(egui::Id::unique(key))
        .frame(frame)
        .backdrop_color(Color32::from_rgba_unmultiplied(1, 15, 9, dim))
}

pub(super) fn dialog_width(ctx: &egui::Context, preferred: f32) -> f32 {
    (ctx.content_rect().width() - 64.0).clamp(1.0, preferred)
}

pub(super) fn dialog_header(ui: &mut egui::Ui, title: &str) {
    ui.heading(RichText::new(title).font(bold(23.0)));
    ui.add_space(4.0);
}

/// Put the first action at the trailing edge. Let long actions wrap on compact windows.
pub(super) fn dialog_footer<T>(ui: &mut egui::Ui, actions: impl FnOnce(&mut egui::Ui) -> T) -> T {
    ui.add_space(4.0);
    ui.separator();
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    let layout = egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true);
    let row = ui.allocate_ui_with_layout(size, layout, actions);
    #[cfg(feature = "ui-test")]
    ui.ctx().data_mut(|d| d.insert_temp(
        egui::Id::unique("test-dialog-footer-visible"),
        ui.clip_rect().contains_rect(row.response.rect),
    ));
    row.inner
}
