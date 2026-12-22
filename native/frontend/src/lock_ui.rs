use super::*;

const ENROLL_TOUCH_ID: &str = "Entsperren und Touch ID einrichten";

impl App {
    pub(super) fn lock_screen(&mut self, ui: &mut egui::Ui) {
        let bounds = ui.available_rect_before_wrap();
        let mut panel = bounds;
        let mut cat = None;
        let split = bounds.width() >= 780.0 && bounds.height() >= 450.0
            && bounds.width() / bounds.height() >= 1.05;
        // In portrait, put the scene above the form if there's room for both.
        let stacked = !split && bounds.width() >= 680.0 && bounds.height() >= 780.0;
        if split || stacked {
            let mut art = bounds;
            if stacked {
                // Reserve the confirmation field and the appearance switcher during setup.
                art.set_height((bounds.height() * 0.42).min(bounds.height() - 500.0));
                panel.min.y = art.bottom();
            } else {
                art.set_width((bounds.width() * 0.45).min(bounds.height() * 0.88));
                panel.min.x = art.right();
            }
            cat = Some(branding::lock_background(ui, art, self.preferences.show_server_cat));
            let inset = art.shrink((art.size().min_elem() * 0.07).clamp(22.0, 44.0));
            let mut brand = ui.new_child(egui::UiBuilder::new().max_rect(inset));
            brand.visuals_mut().override_text_color = Some(egui::Color32::WHITE);
            self.branding.product(&mut brand);
        }
        let mut right = ui.new_child(egui::UiBuilder::new().max_rect(panel));
        let exists = self.status["workspace"]["exists"].as_bool();
        let form_height = if exists != Some(true) {
            390.0
        } else if cfg!(target_os = "macos") && self.status["workspace"]["deviceUnlock"]["available"] == true {
            366.0
        } else {
            310.0
        };
        egui::ScrollArea::vertical().show(&mut right, |ui| {
            let width = (ui.available_width() - 48.0).clamp(1.0, 408.0);
            let top = ((panel.height() - form_height - 82.0) * 0.45).max(12.0);
            ui.vertical_centered(|ui| {
                ui.add_space(top);
                ui.allocate_ui_with_layout(
                    egui::vec2(width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(width);
                        if !split && !stacked {
                            let title = self.branding.product(ui);
                            let space = title
                                .with_min_x(title.right() + 8.0)
                                .with_max_x(ui.max_rect().right());
                            if space.width() >= 60.0 {
                                cat = Some(branding::LockCat::BesideTitle(space));
                            }
                            ui.add_space(12.0);
                        }
                        if self.bridge.is_none() {
                            ui.heading("Arbeitsbereich nicht erreichbar");
                            ui.colored_label(ui.visuals().error_fg_color, &self.error);
                            #[cfg(windows)]
                            {
                                ui.add_space(8.0);
                                ui.label("Prüfe, ob die .NET 10 Runtime für Windows x64 ab 10.0.16 installiert ist. Danach kannst du die Verbindung erneut versuchen.");
                                ui.hyperlink_to(
                                    ".NET 10 bei Microsoft herunterladen",
                                    "https://dotnet.microsoft.com/de-de/download/dotnet/10.0",
                                );
                                ui.add_space(8.0);
                            }
                            if design::primary(ui, "Erneut verbinden").clicked() {
                                match Bridge::start(ui.ctx().clone()) {
                                    Ok(bridge) => {
                                        self.bridge = Some(bridge);
                                        self.status = Value::Null;
                                        self.error.clear();
                                        self.call("status", json!({}));
                                    }
                                    Err(error) => self.error = error,
                                }
                            }
                        } else if let Some(exists) = exists {
                            self.passphrase_form(ui, exists);
                        } else {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label("Arbeitsbereich wird geladen …");
                            });
                            if !self.error.is_empty() {
                                ui.colored_label(ui.visuals().error_fg_color, &self.error);
                            }
                        }
                    },
                );
                ui.add_space(((panel.height() - ui.min_rect().height()) - 90.0).max(12.0));
                ui.allocate_ui_with_layout(
                    egui::vec2(254.0, 38.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.theme(ui),
                );
                ui.add_space(16.0);
            });
        });
        // Draw after the form so typing, pasting and clearing take effect in this frame.
        if self.preferences.show_server_cat && let Some(cat) = cat {
            let cover = !self.password.is_empty()
                || !self.confirm.is_empty()
                || self.busy.contains("unlock");
            cat.paint(ui, cover);
        }
    }
    fn passphrase_form(&mut self, ui: &mut egui::Ui, exists: bool) {
        let busy = self.busy.contains("unlock") || self.busy.contains("device-unlock");
        let ready = !busy && !self.has_dialog();
        let device = &self.status["workspace"]["deviceUnlock"];
        let upgrade = self.status["workspace"]["upgradeRequired"] == true;
        let can_unlock = exists && !upgrade && device["available"] == true && device["enabled"] == true;
        let can_enroll = cfg!(target_os = "macos")
            && !upgrade
            && exists
            && device["available"] == true
            && device["enabled"] == false;
        if self.enrolling_touch_id && !can_enroll && !busy {
            self.enrolling_touch_id = false;
            self.password.zeroize();
        }
        ui.heading(if self.enrolling_touch_id {
            "Touch ID einrichten"
        } else if exists {
            "Arbeitsbereich entsperren"
        } else {
            "Arbeitsbereich einrichten"
        });
        ui.weak(if !exists {
            "Schütze Bestand und Sicherungen mit einer langen, einzigartigen Passphrase aus zufälligen Wörtern."
        } else if upgrade {
            "Mit der Master-Passphrase aktualisierst du die Verschlüsselung. Ältere App-Versionen können den Bestand danach nicht mehr öffnen. Richte die Geräteentsperrung anschließend neu ein."
        } else if cfg!(target_os = "macos") && can_unlock {
            "Verwende Touch ID oder gib deine Master-Passphrase ein."
        } else if self.enrolling_touch_id {
            "Gib deine Master-Passphrase ein und drücke die Eingabetaste. Bestätige danach mit deinem Fingerabdruck."
        } else if can_enroll {
            "Gib deine Master-Passphrase ein oder wähle zuerst „Entsperren und Touch ID einrichten“."
        } else if cfg!(target_os = "macos") && device["enabled"] == true && device["available"] != true {
            "Touch ID ist derzeit nicht verfügbar. Gib deine Master-Passphrase ein."
        } else {
            "Gib deine Passphrase ein, um auf deine Server zuzugreifen."
        });
        ui.add_space(16.0);
        let password = password_input(
            ui,
            "Master-Passphrase",
            (!exists).then_some("15 bis 1.024 Zeichen"),
            &mut self.password,
        );
        let pressed_enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
        let password_enter = password.lost_focus() && pressed_enter;
        if ready && !password_enter && ui.memory(|memory| memory.focused().is_none()) {
            password.request_focus();
        }
        #[cfg(feature = "ui-test")]
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::unique("test-lock-password-id"), password.id)
        });

        let mut enter = password_enter;
        if !exists {
            ui.add_space(6.0);
            let repeat = password_input(ui, "Passphrase wiederholen", None, &mut self.confirm);
            #[cfg(feature = "ui-test")]
            ui.ctx().data_mut(|data| {
                data.insert_temp(egui::Id::unique("test-lock-confirmation-id"), repeat.id)
            });
            if password_enter && self.confirm.is_empty() {
                repeat.request_focus();
                enter = false;
            } else {
                enter |= repeat.lost_focus() && pressed_enter;
            }
        }
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        ui.add_space(14.0);
        let unlock = ui
            .add_enabled_ui(ready, |ui| {
                design::primary_sized(
                    ui,
                    if self.enrolling_touch_id {
                        ENROLL_TOUCH_ID
                    } else if exists {
                        "Entsperren"
                    } else {
                        "Arbeitsbereich anlegen"
                    },
                    egui::vec2(ui.available_width(), 44.0),
                )
            })
            .inner;
        #[cfg(feature = "ui-test")]
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                egui::Id::unique("test-lock-form-visible"),
                ui.clip_rect().contains_rect(password.rect)
                    && ui.clip_rect().contains_rect(unlock.rect),
            )
        });
        let mut submit = unlock.clicked() || enter;
        if can_unlock || can_enroll {
            ui.add_space(6.0);
            let label = if self.enrolling_touch_id {
                "Einrichtung abbrechen".to_owned()
            } else if can_enroll {
                ENROLL_TOUCH_ID.to_owned()
            } else {
                format!("Mit {} entsperren", s(device, "name"))
            };
            let action = ui.add_enabled(
                ready,
                egui::Button::new(label)
                    .wrap()
                    .min_size(egui::vec2(ui.available_width(), 36.0)),
            );
            if can_unlock && action.clicked() {
                self.error.clear();
                self.password.zeroize();
                self.call("device-unlock", json!({}));
                return;
            }
            if ready && can_enroll {
                let cancel = self.enrolling_touch_id
                    && (action.clicked() || ui.input(|input| input.key_pressed(egui::Key::Escape)));
                if cancel {
                    self.enrolling_touch_id = false;
                    self.password.zeroize();
                    self.error.clear();
                    password.request_focus();
                    return;
                }
                if action.clicked() && !submit {
                    self.enrolling_touch_id = true;
                    self.error.clear();
                    if self.password.is_empty() {
                        password.request_focus();
                        return;
                    }
                    submit = true;
                }
            }
        }
        if ready && submit {
            let issue = if exists && self.password.is_empty() {
                Some("Gib deine Master-Passphrase ein.")
            } else if !exists && !(15..=1024).contains(&self.password.chars().count()) {
                Some("Die Master-Passphrase muss 15 bis 1.024 Zeichen enthalten.")
            } else if !exists && self.password != self.confirm {
                Some("Die Passphrasen stimmen nicht überein.")
            } else {
                None
            };
            if let Some(issue) = issue {
                self.error = issue.into();
            } else {
                self.error.clear();
                let mut args = json!({"password": self.password, "create": !exists});
                if self.enrolling_touch_id {
                    args["enrollTouchId"] = json!(true);
                }
                self.call("unlock", args);
                self.password.zeroize();
                self.confirm.zeroize();
            }
        }
        if busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(if self.enrolling_touch_id {
                    "Bestätige die Einrichtung mit Touch ID …"
                } else if exists {
                    "Bestand wird entschlüsselt …"
                } else {
                    "Bestand wird angelegt …"
                });
            });
        }
        ui.add_space(14.0);
        ui.separator();
        ui.add_space(4.0);
        ui.add_enabled_ui(ready, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .link("Sicherung wiederherstellen")
                    .on_hover_text("Einen gesicherten Bestand auf diesem Gerät öffnen.")
                    .clicked()
                {
                    self.file_form(
                        "Sicherung öffnen",
                        "preview-backup",
                        false,
                        "itbackup",
                        json!({}),
                    );
                }
                if exists {
                    if ui.available_width() > 176.0 {
                        ui.separator();
                    }
                    if ui.link("Vorherigen Stand prüfen").clicked() {
                        self.previous_backup_form();
                    }
                }
            });
        });
    }
}

fn password_input(
    ui: &mut egui::Ui,
    label: &str,
    hint: Option<&str>,
    value: &mut String,
) -> egui::Response {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        let caption = ui
            .horizontal_wrapped(|ui| {
                let caption = ui.label(RichText::new(label).font(design::bold(14.0)));
                if let Some(hint) = hint {
                    ui.label(RichText::new(hint).small().weak());
                }
                caption
            })
            .inner;
        let response = ui
            .add(
                egui::TextEdit::singleline(value)
                    .id(egui::Id::unique(("workspace-passphrase", label)))
                    .password(true)
                    .margin(egui::Margin { left: 40, right: 12, top: 12, bottom: 12 })
                    .desired_width(f32::INFINITY),
            )
            .labelled_by(caption.id);
        crate::forms::clear_secret_history(&response);
        let p = design::Palette::new(ui.visuals().dark_mode);
        let icon = egui::Rect::from_center_size(
            egui::pos2(response.rect.left() + 21.0, response.rect.center().y),
            egui::Vec2::splat(18.0),
        );
        design::Icon::Lock.paint(ui.painter(), icon, if response.has_focus() { p.accent } else { p.secondary });
        if let Some(hint) = hint {
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_description(hint));
        }
        response
    })
    .inner
}
