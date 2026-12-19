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
        let (heading, hint, label, approve) = match request["kind"].as_str() {
            Some("connect") => (
                "KI möchte eine Sitzung öffnen",
                "Prüfe Ziel und Verbindung. Die Sitzung öffnet sich nur in dieser App. Der KI-Client erhält keinen Zugriff auf die Sitzung.",
                "Verbindung", "Sitzung einmal öffnen",
            ),
            Some("vault") => (
                "KI möchte einen Zugang öffnen",
                "Der Passwortmanager zeigt dir den Eintrag mit verborgenem Passwort. Es wird nichts kopiert oder an den KI-Client weitergegeben.",
                "Zugang", "Im Passwortmanager öffnen",
            ),
            Some("vault-save") => (
                "KI möchte einen Zugang speichern",
                "Prüfe den Eintrag und die Änderungen. Der KI-Client erhält keine gespeicherten Werte zurück.",
                "Vorgesehene Änderungen", "Zugang einmal speichern",
            ),
            Some("catalog") => (
                "KI möchte den Bestand aktualisieren",
                "Prüfe alle Ergänzungen und Änderungen. Diese Vorschau bleibt in der App.",
                "Vorgesehene Änderungen", "Diese Änderungen einmal übernehmen",
            ),
            Some("command") => (
                "KI möchte einen Befehl ausführen",
                "Prüfe den vollständigen Befehl und mögliche Auswirkungen. Die Freigabe gilt genau einmal.",
                "Angeforderter Befehl", "Diesen Befehl einmal erlauben",
            ),
            _ => ("Unbekannte KI-Anfrage", "Diese Anfrage kann nur abgelehnt werden.", "Anfrage", ""),
        };
        let finish_form = request["kind"] == "connect" && self.form.is_some();
        design::modal(ctx, "approval").show(ctx, |ui| {
            ui.set_width(design::dialog_width(ctx, 640.0));
            design::dialog_header(ui, heading);
            egui::ScrollArea::vertical()
                .id_salt(s(request, "id"))
                .max_height((ctx.content_rect().height() - 210.0).clamp(48.0, 390.0))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let p = design::Palette::new(ui.visuals().dark_mode);
                        design::icon(ui, design::Icon::Shield, 18.0, p.accent);
                        ui.label(RichText::new(s(request, "label")).font(design::bold(16.0)));
                        ui.weak(format!("Noch {}", remaining_time(request)));
                    });
                    ui.add(egui::Label::new(self.grant_target(request)).wrap());
                    ui.label(hint);
                    reading_area(ui, |ui| {
                        ui.label(RichText::new(label).font(design::bold(14.0)));
                        ui.separator();
                        read_only_text(ui, label, request["command"].as_str().unwrap_or_default());
                    });
                });
            if finish_form {
                ui.weak("Schließe zuerst das offene Formular, um die Sitzung zu starten.");
            }
            // Mouse-down and release must address the same request even when another expires.
            ui.push_id(s(request, "id"), |ui| {
                if self.busy.contains("approve") {
                    ui.disable();
                }
                design::dialog_footer(ui, |ui| {
                    if ui.button("Ablehnen").clicked() {
                        self.call("approve", json!({"id":request["id"], "allow":false}));
                    }
                    if finish_form {
                        if ui.button("Zurück zum Formular").clicked() {
                            self.review_approval = None;
                        }
                    } else if !approve.is_empty() && ui.button(approve).clicked() {
                        self.call("approve", json!({"id":request["id"], "allow":true}));
                    }
                });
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
