use super::*;
use design::Icon;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum Page {
    #[default]
    Appearance,
    Backups,
    Security,
    About,
}

impl Page {
    pub const ALL: [Self; 4] = [Self::Appearance, Self::Backups, Self::Security, Self::About];

    pub fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Darstellung",
            Self::Backups => "Sicherungen",
            Self::Security => "Sicherheit",
            Self::About => "App-Info",
        }
    }
}

fn secondary_action(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(text).frame_when_inactive(false).wrap())
}

#[cfg(any(target_os = "macos", test))]
pub(super) fn consume_shortcut(events: &mut Vec<egui::Event>) -> bool {
    let before = events.len();
    events.retain(|event| {
        !matches!(event,
            egui::Event::Key { key: egui::Key::Comma, pressed: true, repeat: false, modifiers, .. }
            if modifiers.matches_exact(egui::Modifiers::MAC_CMD)
        )
    });
    before != events.len()
}

impl App {
    pub(super) fn settings(&mut self, ui: &mut egui::Ui) {
        ui.set_max_width(ui.available_width().min(1040.0));
        ui.horizontal(|ui| {
            design::title_icon(ui, Icon::Settings, 44.0);
            ui.heading("Einstellungen");
        });
        ui.add_space(4.0);
        if ui.available_width() < 450.0 {
            egui::ComboBox::from_id_salt("settings-section")
                .selected_text(self.settings_page.label())
                .show_ui(ui, |ui| {
                    for page in Page::ALL {
                        ui.selectable_value(&mut self.settings_page, page, page.label());
                    }
                })
                .response
                .accessible_name(format!(
                    "Einstellungsbereich, {}",
                    self.settings_page.label()
                ));
        } else {
            ui.horizontal(|ui| {
                for page in Page::ALL {
                    if design::tab(ui, self.settings_page == page, page.label()).clicked() {
                        self.settings_page = page;
                    }
                }
            });
        }
        ui.separator();
        ui.add_space(8.0);

        let page = self.settings_page;
        let panel = |app: &mut Self, ui: &mut egui::Ui, details: bool| {
            ui.set_width(ui.available_width());
            match (page, details) {
                (Page::Appearance, false) => app.appearance(ui),
                (Page::Appearance, true) => Self::keyboard_shortcuts(ui),
                (Page::Backups, false) => app.backup_settings(ui),
                (Page::Backups, true) => app.backup_schedule(ui),
                (Page::Security, false) => app.security_settings(ui),
                (Page::Security, true) => app.catalog_access(ui),
                (Page::About, false) => app.about_settings(ui),
                (Page::About, true) => app.publisher_info(ui),
            }
        };
        let content = ui.scope(|ui| {
            let width = ui.available_width();
            let inset = if width < 400.0 || (740.0..820.0).contains(&width) { 14 } else { 20 };
            let frame = design::surface(ui).inner_margin(inset);
            if width >= 740.0 {
                design::paired_surfaces(ui, frame, 0.5, |left, right| {
                    panel(self, left, false);
                    panel(self, right, true);
                });
            } else {
                frame.show(ui, |ui| panel(self, ui, false));
                ui.add_space(12.0);
                frame.show(ui, |ui| panel(self, ui, true));
            }
        });
        #[cfg(feature = "ui-test")]
        if page == Page::About {
            let visible = ui.clip_rect().contains_rect(content.response.rect);
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::unique("test-app-info-visible"), visible));
            if std::env::var("ITOP_UI_VIEW").as_deref() == Ok("app-info") {
                content.response.scroll_to_me(Some(egui::Align::Center));
            }
        }
        #[cfg(not(feature = "ui-test"))]
        let _ = content;
    }

    fn appearance(&mut self, ui: &mut egui::Ui) {
        design::section_heading(ui, Icon::Monitor, "Anzeige und Bedienung");
        ui.weak("Die Auswahl gilt für dieses Gerät.");
        ui.add_space(8.0);
        ui.label(RichText::new("Farbschema").font(design::bold(15.0)));
        self.theme(ui);
        let before = self.preferences.clone();
        ui.add_space(8.0);
        ui.label(RichText::new("Abstände").font(design::bold(15.0)));
        design::segments(ui, |ui| {
            for (density, label) in [
                (preferences::Density::Comfortable, "Komfortabel"),
                (preferences::Density::Compact, "Kompakt"),
            ] {
                let selected = self.preferences.density == density;
                if design::segment(ui, selected, None, label).clicked() {
                    self.preferences.density = density;
                }
            }
        });
        ui.add_space(4.0);
        ui.separator();
        ui.checkbox(&mut self.preferences.reduce_motion, "Bewegung reduzieren");
        ui.checkbox(
            &mut self.preferences.show_server_cat,
            "Serverkatze Ping anzeigen",
        );
        if self.preferences != before {
            self.save_preferences(ui.ctx());
        }
    }

    fn keyboard_shortcuts(ui: &mut egui::Ui) {
        design::section_heading(ui, Icon::Keyboard, "Tastatur");
        use design::Shortcut;
        for (label, shortcut) in [
            ("Befehlsübersicht", Shortcut::COMMANDS),
            ("Sitzungen", Shortcut::SESSIONS),
            ("Serversuche", Shortcut::SERVERS),
            ("Suche in SSH, VNC und RDP", Shortcut::REMOTE),
            #[cfg(target_os = "macos")]
            ("Einstellungen", Shortcut::SETTINGS),
        ] {
            if ui.available_width() >= 264.0 {
                ui.horizontal(|ui| {
                    ui.label(label);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        shortcut.show(ui);
                    });
                });
            } else {
                ui.label(label);
                shortcut.show(ui);
            }
        }
        ui.separator();
        ui.weak("In der Befehlsübersicht mit den Pfeiltasten auswählen, mit Eingabe öffnen und mit Escape schließen.");
    }

    fn backup_settings(&mut self, ui: &mut egui::Ui) {
        let workspace_name = s(&self.snapshot["context"], "name");
        let workspace_id = s(&self.snapshot["context"], "id");
        design::section_heading(ui, Icon::Shield, "Bestand sichern");
        ui.weak(&workspace_name);
        ui.label("Die Sicherung enthält Server, Schlüssel, Zugänge, Dokumentation, Anhänge und Protokolle. KI-Freigaben werden nicht übertragen. Zum Öffnen brauchst du die Master-Passphrase vom Zeitpunkt der Sicherung.");
        ui.add_space(4.0);
        if design::primary_icon(ui, Icon::Plus, "Sicherung erstellen").clicked() {
            self.file_form(
                &format!("Komplettsicherung für {workspace_name}"),
                "backup",
                true,
                "itbackup",
                json!({"backupContext":workspace_id}),
            );
        }
        let settings = &self.snapshot["settings"];
        let path = s(settings, "lastBackupPath");
        if path.is_empty() {
            ui.weak("Noch keine erfolgreiche Sicherung für diesen Bestand.");
        } else {
            ui.label(RichText::new("Letzte erfolgreiche Sicherung").font(design::bold(15.0)));
            ui.label(s(settings, "lastBackupAt"));
            ui.label(egui::RichText::new(path).monospace());
        }
        ui.add_space(4.0);
        ui.separator();
        design::section_heading(ui, Icon::Import, "Wiederherstellung");
        if ui.button("Sicherung prüfen / wiederherstellen").clicked() {
            self.file_form(
                "Sicherung öffnen",
                "preview-backup",
                false,
                "itbackup",
                json!({}),
            );
        }
        if secondary_action(ui, "Vorherigen verschlüsselten Stand prüfen").clicked() {
            self.previous_backup_form();
        }
        if secondary_action(ui, "Wiederherstellungsinventar exportieren").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name("IT-Organizer-Inventar.json")
                .save_file()
            {
                self.form = Some(Form::new("Inventar exportieren", "export-inventory").args(json!({
                    "path":path.to_string_lossy()
                })).confirm("Serveradressen, Benutzernamen und Fingerprints unverschlüsselt exportieren. Das Inventar enthält keine Passwörter oder privaten Schlüssel."));
            }
        }
    }

    fn backup_schedule(&mut self, ui: &mut egui::Ui) {
        design::section_heading(ui, Icon::Calendar, "Automatische Sicherungen");
        let settings = self.snapshot["settings"].clone();
        let workspace_id = s(&self.snapshot["context"], "id");
        let directory = s(&settings, "backupDirectory");
        if directory.is_empty() {
            ui.label("Für diesen Bestand ausgeschaltet.");
        } else {
            let next = s(&settings, "nextBackupAt");
            ui.weak("Sicherungsordner");
            ui.monospace(&directory);
            ui.weak("Nächster Termin");
            ui.label(if next.is_empty() {
                "Jetzt fällig"
            } else {
                &next
            });
        }
        let failure = s(&self.status, "backupError");
        if !failure.is_empty() {
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("Automatische Sicherung fehlgeschlagen: {failure}"),
            );
            if ui.button("Erneut versuchen").clicked() {
                self.call("retry-backup", json!({}));
            }
        }
        ui.add_space(4.0);
        if ui.button((Icon::Edit.atom(16.0), "Sicherungsplan bearbeiten")).clicked() {
            let f = Form::from_entity(
                "Automatische Sicherungen",
                "save-settings",
                "settings",
                json!({
                    "backupDirectory": settings["backupDirectory"],
                    "backupHours": settings["backupHours"],
                    "backupRetention": settings["backupRetention"],
                }),
            )
            .input(
                "backupDirectory",
                "Sicherungsverzeichnis (leer = deaktiviert)",
                Kind::Text,
            )
            .input(
                "backupHours",
                "Sicherungsintervall in Stunden",
                Kind::Number,
            )
            .input(
                "backupRetention",
                "Anzahl automatischer Sicherungen",
                Kind::Number,
            );
            self.form = Some(f.args(json!({"backupContext":workspace_id})));
        }
        ui.weak("Der Plan läuft bei entsperrtem Tresor. Jede neue Sicherung verwendet die aktuelle Master-Passphrase.");
    }

    pub(super) fn previous_backup_form(&mut self) {
        self.form = Some(
            Form::new("Vorherigen Stand öffnen", "preview-previous").field(
                "password",
                "Master-Passphrase dieses Stands",
                "",
                Kind::Password,
            ),
        );
    }

    fn security_settings(&mut self, ui: &mut egui::Ui) {
        design::section_heading(ui, Icon::Lock, "Arbeitsbereich sperren");
        let settings = &self.snapshot["settings"];
        if let Some(minutes) = settings["idleMinutes"].as_u64() {
            ui.label(format!(
                "Die App sperrt nach {minutes} Minuten ohne Eingabe."
            ));
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if design::primary_icon(ui, Icon::Edit, "Sperrzeit ändern").clicked() {
                self.form = Some(
                    Form::from_entity(
                        "Sperrzeit ändern",
                        "save-settings",
                        "settings",
                        json!({"idleMinutes": settings["idleMinutes"]}),
                    )
                    .input(
                        "idleMinutes",
                        "Automatische Sperre nach Minuten (1–60)",
                        Kind::Number,
                    )
                    .args(json!({"backupContext": self.snapshot["context"]["id"]})),
                );
            }
            if secondary_action(ui, "Master-Passphrase ändern").clicked() {
                self.form = Some(
                    Form::new("Master-Passphrase ändern", "change-password")
                        .field("current", "Bisherige Passphrase", "", Kind::Password)
                        .field(
                            "password",
                            "Neue Passphrase (mindestens 15 Zeichen, nur hier verwenden)",
                            "",
                            Kind::Password,
                        ),
                );
            }
        });
        let device = &self.status["workspace"]["deviceUnlock"];
        let enabled = device["enabled"] == true;
        let name = s(device, "name");
        if !name.is_empty() {
            ui.add_space(10.0);
            ui.strong(format!("Geräteentsperrung · {name}"));
            if cfg!(target_os = "macos") {
                if device["available"] != true {
                    ui.label("Touch ID ist derzeit nicht verfügbar. Prüfe in den Systemeinstellungen, ob ein Fingerabdruck eingerichtet ist.");
                }
                ui.weak("Die Secure Enclave schützt den zusätzlichen Schlüssel auf diesem Mac. Änderst du die gespeicherten Fingerabdrücke, musst du Touch ID für die App neu einrichten. Deine Master-Passphrase bleibt gültig.");
            } else {
                ui.weak("Optional für dieses Benutzerkonto. Der Systemschlüsselbund schützt einen zusätzlichen Schlüssel. Die Master-Passphrase bleibt gültig und wird nach einer Änderung erneut benötigt.");
            }
            if cfg!(target_os = "linux") && device["available"] != true {
                ui.label("Erfordert Secret Service, secret-tool und die mitgelieferte Polkit-Richtlinie. Einrichtung siehe LIESMICH.");
            }
            if !cfg!(target_os = "macos") {
                ui.weak("Programme mit Zugriff auf das angemeldete Systemkonto können unter Umständen auf den Schlüssel zugreifen.");
            }
            let title = if enabled { "Geräteentsperrung deaktivieren" } else { "Geräteentsperrung einrichten" };
            if ui.add_enabled(enabled || device["available"] == true, egui::Button::new(title)).clicked() {
                self.form = Some(Form::new(title, "configure-device")
                    .field("password", "Master-Passphrase", "", Kind::Password)
                    .args(json!({"enable":!enabled})));
            }
            ui.add_space(8.0);
        }
        let monitor = &self.status["systemLock"];
        if monitor["supported"] == true
            && (monitor["sessionConnected"] != true || monitor["systemConnected"] != true)
        {
            ui.colored_label(ui.visuals().warn_fg_color, "Betriebssystem-Sperrüberwachung ist nicht vollständig verbunden. Die automatische Inaktivitätssperre bleibt aktiv.");
        } else if monitor["supported"] != true {
            ui.label("Auf diesem System ist die Desktop-Sperrüberwachung noch nicht verfügbar. Die App sperrt nach Inaktivität.");
        }
    }

    fn catalog_access(&mut self, ui: &mut egui::Ui) {
        design::section_heading(ui, Icon::Shield, "KI-Freigaben per MCP");
        self.mcp_workspace_grants(ui);
        if ui.link("Alle KI-Freigaben ansehen").clicked() {
            self.section = Section::AllAi;
        }
    }

    fn about_settings(&mut self, ui: &mut egui::Ui) {
        self.branding.product(ui);
        ui.label(format!(
            "Native Desktop-Ausgabe · Version {}",
            self.status["workspace"]["version"].as_str().unwrap_or("…")
        ));
        ui.separator();
        self.update_controls(ui);
    }

    fn publisher_info(&self, ui: &mut egui::Ui) {
        self.branding.publisher(ui);
        ui.separator();
        ui.weak("Datenverzeichnis");
        ui.monospace(s(&self.status["workspace"], "directory"));
    }

    fn update_controls(&mut self, ui: &mut egui::Ui) {
        design::section_heading(ui, Icon::Import, "Updates");
        ui.weak("Stabiler Kanal auf stickelbroeck-labs.de");
        let checking = self.busy.contains("check-update");
        let downloading = self.busy.contains("download-update");
        if ui
            .add_enabled_ui(!checking && !downloading, |ui| {
                design::primary_icon(ui, Icon::Search, "Nach Updates suchen")
            })
            .inner
            .clicked()
        {
            self.update = None;
            self.update_error = None;
            self.call("check-update", json!({}));
        }
        if checking || downloading {
            ui.horizontal_wrapped(|ui| {
                ui.spinner();
                ui.label(if checking {
                    "Update wird gesucht …"
                } else {
                    "Paket wird geladen und geprüft …"
                });
            });
        }
        if let Some(error) = &self.update_error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        if let Some(update) = &self.update {
            if update["available"] == true {
                ui.strong(format!("Version {} verfügbar", s(update, "version")));
                if let Some(notes) = update["notes"].as_str().filter(|s| !s.is_empty()) {
                    ui.label(notes);
                }
                if cfg!(any(windows, target_os = "linux")) {
                    ui.small("Die App prüft das Paket, installiert das Update und startet neu. Offene Sitzungen werden geschlossen.");
                    let install = ui
                        .add_enabled_ui(!self.foreground_operation_running(), |ui| {
                            design::primary(ui, "Update installieren und neu starten")
                        })
                        .inner;
                    if install
                        .on_disabled_hover_text("Ein anderer Vorgang läuft noch.")
                        .clicked()
                    {
                        self.update_error = None;
                        self.call("install-update", json!({"frontendPid": std::process::id()}));
                    }
                } else {
                    ui.small("Der Download wird vor dem Speichern geprüft. Schließe die App vor der Installation.");
                    if ui
                        .add_enabled(
                            !downloading,
                            egui::Button::new("Update-Paket herunterladen"),
                        )
                        .clicked()
                        && let Some(path) = rfd::FileDialog::new()
                            .set_file_name(s(update, "fileName"))
                            .save_file()
                    {
                        self.update_error = None;
                        self.call("download-update", json!({"path":path.to_string_lossy()}));
                    }
                }
            } else {
                ui.label(s(update, "message"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_consumes_only_a_fresh_command_comma() {
        use egui::Modifiers;
        let comma = |modifiers, pressed, repeat| egui::Event::Key {
            key: egui::Key::Comma,
            physical_key: None,
            pressed,
            repeat,
            modifiers,
        };
        let cmd = Modifiers::MAC_CMD | Modifiers::COMMAND;
        let other = vec![
            comma(Modifiers::NONE, true, false),
            comma(Modifiers::CTRL, true, false),
            comma(cmd | Modifiers::CTRL, true, false),
            comma(cmd | Modifiers::ALT, true, false),
            comma(cmd | Modifiers::SHIFT, true, false),
            comma(cmd, true, true),
            comma(cmd, false, false),
        ];
        let mut events = other.clone();
        events.insert(0, comma(cmd, true, false));
        assert!(consume_shortcut(&mut events));
        assert_eq!(events, other);
        assert!(!consume_shortcut(&mut events));
    }
}
