//! Product identity and the unchanged publisher mark have separate roles.
use eframe::egui::{self, Color32, RichText};

const PRODUCT_ICON: &[u8] = include_bytes!("../../../assets/app-icon/icon-256.png");
const PUBLISHER_LOGO: &[u8] = include_bytes!("../../../assets/stickelbroeck-mark.png");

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
    publisher: egui::TextureHandle,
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
            publisher: ctx.load_texture(
                "stickelbroeck-labs-publisher",
                pixels,
                egui::TextureOptions::LINEAR,
            ),
        }
    }

    pub fn info(&self, ui: &mut egui::Ui) {
        let panel = crate::design::surface(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("App-Info").size(20.0).strong());
            ui.add_space(12.0);
            ui.label(RichText::new("IT-Organizer Pro").size(22.0).strong());
            ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
            ui.weak("Native Desktop-Ausgabe");
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                let size = self.publisher.size_vec2();
                egui::Frame::new()
                    .fill(Color32::from_rgb(11, 59, 102))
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
        });
        #[cfg(feature = "ui-test")]
        {
            let visible = ui.clip_rect().contains_rect(panel.response.rect);
            ui.ctx().data_mut(|d| {
                d.insert_temp(egui::Id::unique("test-app-info-visible"), visible);
            });
            if std::env::var("ITOP_UI_VIEW").as_deref() == Ok("app-info") {
                panel.response.scroll_to_me(Some(egui::Align::Center));
            }
        }
        #[cfg(not(feature = "ui-test"))]
        let _ = panel;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn product_icon_has_transparency_and_is_distinct_from_publisher() {
        let icon = app_icon();
        assert_eq!((icon.width, icon.height), (256, 256));
        assert!(icon.rgba.chunks_exact(4).any(|pixel| pixel[3] == 0));
        assert_ne!(PRODUCT_ICON, PUBLISHER_LOGO);
    }

    #[test]
    fn original_publisher_logo_is_preserved() {
        assert_eq!(
            format!("{:x}", Sha256::digest(PUBLISHER_LOGO)),
            "32ed078065624d8f75874116b2b98e368f9271c3a576e84ee109b9fd1e6efa04"
        );
    }
}
