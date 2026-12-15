//! Short review and result dialogs share a title, a bounded reading area and an action row.
use super::*;

pub(super) fn reading_area(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
    let p = design::Palette::new(ui.visuals().dark_mode);
    design::surface(ui)
        .fill(p.navigation)
        .inner_margin(egui::Margin::symmetric(14, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            content(ui);
        });
}

fn read_only_text(ui: &mut egui::Ui, label: &str, mut text: &str) {
    let response = ui.add(
        egui::TextEdit::multiline(&mut text)
            .font(egui::TextStyle::Monospace)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::same(3))
            .desired_rows(1)
            .desired_width(f32::INFINITY),
    )
    .accessible_name(label);
    forms::clear_secret_history(&response);
    if response.has_focus() {
        let p = design::Palette::new(ui.visuals().dark_mode);
        ui.painter().rect_stroke(response.rect, 5, (1.5, p.accent), egui::StrokeKind::Inside);
    }
}

fn escape(ui: &egui::Ui) -> bool {
    ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
}

impl App {
    pub(super) fn host_key_dialog(&mut self, ctx: &egui::Context, scan: &Value) {
        let close = design::modal(ctx, "hostscan").show(ctx, |ui| {
            ui.set_width(design::dialog_width(ctx, 590.0));
            design::dialog_header(ui, "Hostschlüssel unabhängig prüfen");
            egui::ScrollArea::vertical()
                .max_height((ctx.content_rect().height() - 210.0).clamp(48.0, 360.0))
                .show(ui, |ui| {
                    ui.add(egui::Label::new(s(scan, "notice")).wrap());
                    ui.add_space(4.0);
                    reading_area(ui, |ui| {
                        ui.label(RichText::new("Server").font(design::bold(14.0)));
                        let address = format!("{}:{}", s(scan, "host"), scan["port"]);
                        ui.add(egui::Label::new(RichText::new(address).monospace()).wrap().selectable(true));
                        ui.add_space(4.0);
                        ui.separator();
                        ui.label(RichText::new("Fingerprint").font(design::bold(14.0)));
                        ui.add(
                            egui::Label::new(RichText::new(s(scan, "fingerprint")).monospace())
                                .wrap()
                                .selectable(true),
                        );
                    });
                });
            let done = design::dialog_footer(ui, |ui| {
                let confirm = ui.button("Fingerprint stimmt mit unabhängigem Zugang überein");
                let cancel = ui.add(egui::Button::new("Abbrechen").frame_when_inactive(false));
                if confirm.clicked() {
                    self.call("host-confirm", json!({
                        "scanId":scan["scanId"], "fingerprint":scan["fingerprint"], "confirmed":true
                    }));
                }
                confirm.clicked() || cancel.clicked()
            });
            done || escape(ui)
        });
        if close.inner {
            self.scan = None;
        }
    }

    pub(super) fn secret_dialog(&mut self, ctx: &egui::Context) {
        let close = design::modal(ctx, "secret").show(ctx, |ui| {
            ui.set_width(design::dialog_width(ctx, 480.0));
            let code = self.vault_selection.code;
            design::dialog_header(ui, if code { "TOTP-Einmalcode" } else { "Geheimer Wert" });
            ui.horizontal_wrapped(|ui| {
                let p = design::Palette::new(ui.visuals().dark_mode);
                design::icon(ui, design::Icon::Lock, 17.0, p.accent);
                if code {
                    ui.label(format!("Noch {} Sekunden gültig", self.secret_until.saturating_duration_since(Instant::now()).as_secs() + 1));
                } else {
                    ui.label("Wird nach 15 Sekunden oder beim Schließen ausgeblendet.");
                }
            });
            reading_area(ui, |ui| {
                if code {
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(&self.secret).monospace().strong().size(30.0));
                    });
                    return;
                }
                egui::ScrollArea::vertical()
                    .max_height((ctx.content_rect().height() - 260.0).clamp(40.0, 220.0))
                    .show(ui, |ui| read_only_text(ui, "Geheimer Wert", &self.secret));
            });
            ui.label(
                RichText::new("Der Verlauf deiner Zwischenablage kann Kopien behalten.")
                    .small()
                    .weak(),
            );
            let done = design::dialog_footer(ui, |ui| {
                let copy = design::primary_icon(ui, design::Icon::Copy, if code { "Code kopieren" } else { "Für 30 Sekunden kopieren" });
                team_ui::track(ui, "secret-copy", &copy);
                if copy.clicked() {
                    self.copy_text(self.secret.clone(), true);
                    if code && let Some((_, until)) = &mut self.clipboard_owner {
                        *until = (*until).min(self.secret_until);
                        self.message = "Einmalcode kopiert. Die Zwischenablage wird spätestens nach 30 Sekunden geleert.".into();
                    }
                }
                let close = ui.add(egui::Button::new("Schließen").frame_when_inactive(false));
                team_ui::track(ui, "secret-close", &close);
                close.clicked()
            });
            done || escape(ui)
        });
        if close.inner {
            self.secret.zeroize();
        }
    }

    pub(super) fn approval_dialog(&mut self, ctx: &egui::Context, request: &Value) {
        let catalog = request["kind"] == "catalog";
        let read = request["kind"] == "read";
        design::modal(ctx, "approval").show(ctx, |ui| {
            ui.set_width(design::dialog_width(ctx, 640.0));
            design::dialog_header(ui, if read {
                "KI möchte Daten lesen"
            } else if catalog {
                "KI möchte den Bestand aktualisieren"
            } else {
                "KI möchte einen Befehl ausführen"
            });
            egui::ScrollArea::vertical()
                .max_height((ctx.content_rect().height() - 210.0).clamp(48.0, 390.0))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let p = design::Palette::new(ui.visuals().dark_mode);
                        design::icon(ui, design::Icon::Shield, 18.0, p.accent);
                        ui.label(RichText::new(s(request, "label")).font(design::bold(16.0)));
                        ui.weak(format!("Noch {}", remaining_time(request)));
                    });
                    ui.add(egui::Label::new(self.grant_target(request)).wrap());
                    ui.label(if read {
                        "Prüfe die gesamte Antwort. Nur diese Daten werden einmalig weitergegeben."
                    } else if catalog {
                        "Prüfe alle Ergänzungen und Änderungen (vorher / nachher). Es werden nur die angezeigten Katalogdaten lokal gespeichert. Die Bestätigung gilt genau einmal."
                    } else {
                        "Prüfe den vollständigen Befehl und mögliche Auswirkungen. Die Freigabe gilt genau einmal."
                    });
                    reading_area(ui, |ui| {
                        let label = if read { "Werkzeug und Antwort" } else if catalog { "Vorgesehene Änderungen" } else { "Angeforderter Befehl" };
                        ui.label(RichText::new(label).font(design::bold(14.0)));
                        ui.separator();
                        read_only_text(ui, label, request["command"].as_str().unwrap_or_default());
                    });
                });
            design::dialog_footer(ui, |ui| {
                if ui.button("Ablehnen").clicked() {
                    self.call("approve", json!({"id":request["id"], "allow":false}));
                }
                let approve = if read { "Diese Antwort einmal freigeben" } else if catalog { "Diese Änderungen einmal übernehmen" } else { "Diesen Befehl einmal erlauben" };
                if ui.button(approve).clicked() {
                    self.call("approve", json!({"id":request["id"], "allow":true}));
                }
            });
        });
    }
}

pub(super) fn output(ctx: &egui::Context, title: &str, text: &str) -> bool {
    design::modal(ctx, "output")
        .show(ctx, |ui| {
            ui.set_width(design::dialog_width(ctx, 620.0));
            design::dialog_header(ui, title);
            reading_area(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("result-text", title))
                    .max_height((ctx.content_rect().height() - 190.0).clamp(48.0, 430.0))
                    .show(ui, |ui| read_only_text(ui, title, text));
            });
            design::dialog_footer(ui, |ui| design::primary(ui, "Schließen").clicked()) || escape(ui)
        })
        .inner
}
