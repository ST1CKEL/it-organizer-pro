//! Product identity and the unchanged publisher mark have separate roles.
mod ping;

use eframe::egui::{self, Color32, RichText};
pub(super) use ping::{LockCat, LockGesture};

const PRODUCT_ICON: &[u8] = include_bytes!("../../../assets/app-icon/icon-256.png");
const PUBLISHER_LOGO: &[u8] = include_bytes!("../../../assets/stickelbroeck-mark.png");
const LOCK_ART: &[u8] = include_bytes!("../../../assets/app-icon/workspace.png");

pub(super) fn app_icon() -> egui::IconData {
    let image = image::load_from_memory(PRODUCT_ICON)
        .expect("Bundled native product icon")
        .to_rgba8();
    egui::IconData {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    }
}

pub(super) struct Branding {
    product: egui::TextureHandle,
    publisher: egui::TextureHandle,
    lock_art: Option<egui::TextureHandle>,
}

impl Branding {
    pub fn new(ctx: &egui::Context) -> Self {
        let image = image::load_from_memory(PUBLISHER_LOGO)
            .expect("Bundled Stickelbroeck Labs logo")
            .to_rgba8();
        let pixels = egui::ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            image.as_raw(),
        );
        Self {
            lock_art: None,
            product: {
                let icon = app_icon();
                ctx.load_texture(
                    "it-organizer-product",
                    egui::ColorImage::from_rgba_unmultiplied(
                        [icon.width as usize, icon.height as usize],
                        &icon.rgba,
                    ),
                    egui::TextureOptions::LINEAR,
                )
            },
            publisher: ctx.load_texture(
                "stickelbroeck-labs-publisher",
                pixels,
                egui::TextureOptions::LINEAR,
            ),
        }
    }

    pub fn workspace_art(&mut self, ui: &egui::Ui) -> &egui::TextureHandle {
        self.lock_art.get_or_insert_with(|| {
            let image = image::load_from_memory(LOCK_ART)
                .expect("Bundled lock illustration")
                .to_rgba8();
            let pixels = egui::ColorImage::from_rgba_unmultiplied(
                [image.width() as usize, image.height() as usize],
                image.as_raw(),
            );
            ui.ctx().load_texture("workspace-lock", pixels, egui::TextureOptions::LINEAR)
        })
    }

    pub fn lock_background(&mut self, ui: &egui::Ui, rect: egui::Rect) -> LockCat {
        let art = self.workspace_art(ui);
        let scale = (rect.size() / art.size_vec2()).max_elem();
        let size = art.size_vec2() * scale;
        let uv = egui::Rect::from_center_size(egui::pos2(0.5, 0.5), rect.size() / size);
        ui.painter().image(art.id(), rect, uv, Color32::WHITE);
        LockCat::Server(egui::Rect::from_center_size(rect.center(), size))
    }

    pub fn product(&self, ui: &mut egui::Ui) -> egui::Rect {
        ui.horizontal(|ui| {
            ui.add(egui::Image::new((
                self.product.id(),
                egui::Vec2::splat(36.0),
            )));
            ui.label(RichText::new("IT-Organizer Pro").font(crate::design::bold(21.0))).rect
        })
        .inner
    }

    pub fn home_button(&self, ui: &mut egui::Ui) -> egui::Response {
        let icon = egui::Image::new((self.product.id(), egui::Vec2::splat(32.0)));
        let name = RichText::new("IT-Organizer Pro").font(crate::design::bold(18.0));
        ui.scope(|ui| {
            ui.spacing_mut().button_padding = egui::vec2(4.0, 2.0);
            ui.add(egui::Button::new((icon, name)).frame_when_inactive(false))
        })
            .inner
            .accessible_name("Zur Startseite")
            .on_hover_text("Zur Startseite")
    }

    pub fn publisher(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let size = self.publisher.size_vec2();
            egui::Frame::new()
                .fill(crate::design::Palette::new(true).selected)
                .corner_radius(10)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.add(
                        egui::Image::new((self.publisher.id(), size * (48.0 / size.x)))
                            .alt_text("Original-Logo von Stickelbroeck Labs"),
                    );
                });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.weak("Entwickelt von");
                ui.strong("Stickelbroeck Labs");
                let link = ui.hyperlink_to("stickelbroeck.com", "https://stickelbroeck.com/");
                crate::team_ui::track(ui, "publisher-website", &link);
                #[cfg(feature = "ui-test")]
                {
                    let focused = link.has_focus();
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(egui::Id::unique("test-publisher-link-focus"), focused);
                    });
                }
            });
        });
    }
}

/// The workspace summary shares the login artwork. Reserve the text area first
/// so long labels, accessibility scaling and wrapping never overlap the image.
pub(super) fn workspace_summary(
    ui: &mut egui::Ui,
    art: &egui::TextureHandle,
    show_server_cat: bool,
    content: impl FnOnce(&mut egui::Ui),
) {
    let wide = ui.available_width() >= 470.0;
    let roomy = ui.available_width() >= 730.0 && ui.spacing().interact_size.y > 28.0;
    let (gap, inset) = if roomy { (30, 26) } else { (20, 18) };
    let pine = Color32::from_rgb(6, 48, 34);
    let panel = egui::Frame::new()
        .corner_radius(15)
        .fill(pine)
        .shadow(crate::design::surface_shadow(ui.visuals().dark_mode))
        .inner_margin(egui::Margin::symmetric(gap, inset))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let width = ui.available_width();
            let reserve = if wide { (width * 0.35).min(width - 295.0) } else { 0.0 };
            ui.scope(|ui| {
                ui.set_max_width(width - reserve);
                ui.style_mut().visuals = crate::design::visuals(true);
                content(ui);
            }).response.rect.right()
        });
    let rect = panel.response.rect;
    let text_end = panel.inner + 12.0;
    let width = (rect.height() * 1.34).min(rect.right() - text_end);
    if wide && width >= 120.0 {
        let illustration = rect.with_min_x(rect.right() - width);
        let aspect = art.size_vec2().x / art.size_vec2().y;
        let crop = (aspect * rect.height() / width).min(0.94);
        let uv = egui::Rect::from_center_size(egui::pos2(0.5, 0.525), egui::vec2(1.0, crop));
        let corners = egui::CornerRadius { nw: 0, sw: 0, ne: 15, se: 15 };
        let image = egui::epaint::RectShape::filled(illustration, corners, Color32::WHITE)
            .with_texture(art.id(), uv);
        let painter = ui.painter();
        painter.add(image);
        let mut fade = egui::Mesh::default();
        let edge = illustration.left() + width * 0.18;
        let start = (illustration.left() - 475.0).max(text_end);
        // On small windows the illustration may start immediately after the text.
        // Keep the first edge continuous even when there is no space for a fade.
        let blend = ((illustration.left() - start) / 140.0).clamp(0.0, 1.0);
        let shade = pine.lerp_to_gamma(Color32::from_rgb(2, 24, 16), blend);
        for (x, color) in [
            (start, pine),
            (illustration.left(), shade),
            (edge, Color32::TRANSPARENT),
        ] {
            fade.colored_vertex(egui::pos2(x, rect.top()), color);
            fade.colored_vertex(egui::pos2(x, rect.bottom()), color);
        }
        fade.indices.extend([0, 1, 2, 2, 1, 3, 2, 3, 4, 4, 3, 5]);
        painter.add(fade);
        // Continue a few circuit traces through the unused space on wide windows.
        let span = edge - start;
        let point = |x: f32, y: f32| egui::pos2(start + x * span, rect.top() + rect.height() * y);
        let trace = |start_x, y, kink, end_y| {
            let elbow = point(kink, y);
            let end = point(1.0, end_y);
            let turn_x = (elbow.x + (end.y - elbow.y).abs() * 1.8).min(end.x);
            [point(start_x, y), elbow, egui::pos2(turn_x, end.y), end]
        };
        let middle = trace(0.08, 0.46, 0.36, 0.53);
        let bottom = trace(0.17, 0.84, 0.62, 0.70);
        if span > 185.0 {
            let mint = crate::design::Palette::new(true).accent;
            for path in [
                trace(0.48, 0.14, 0.61, 0.32),
                trace(0.20, 0.25, 0.44, 0.39),
                middle,
                trace(0.39, 0.73, 0.51, 0.61),
                bottom,
            ] {
                let node = path[0];
                painter.add(egui::Shape::line(
                    path.to_vec(),
                    egui::Stroke::new(1.0, mint.gamma_multiply(0.20)),
                ));
                painter.circle_filled(node, 5.0, mint.gamma_multiply(0.06));
                painter.circle_filled(node, 2.0, mint.gamma_multiply(0.62));
            }
        }
        if show_server_cat {
            ping::show(ui, rect.with_min_x(start), bottom[0], middle);
        }
    }
    let border = Color32::from_rgb(36, 90, 62);
    ui.painter().rect_stroke(rect, 15, (1.0, border), egui::StrokeKind::Inside);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_icon_has_transparency_and_opaque_signal() {
        let icon = app_icon();
        assert_eq!((icon.width, icon.height), (256, 256));
        assert!(icon.rgba.chunks_exact(4).any(|pixel| pixel[3] == 0));
        let signal = (93 * 256 + 128) * 4;
        assert!(icon.rgba[signal + 1] > 220 && icon.rgba[signal + 3] == 255);
    }

    #[test]
    fn original_publisher_logo_is_preserved() {
        use sha2::{Digest, Sha256};
        assert_ne!(PRODUCT_ICON, PUBLISHER_LOGO);
        assert_eq!(
            format!("{:x}", Sha256::digest(PUBLISHER_LOGO)),
            "32ed078065624d8f75874116b2b98e368f9271c3a576e84ee109b9fd1e6efa04"
        );
    }
}
