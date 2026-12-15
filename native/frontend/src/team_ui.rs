//! Shared workspaces use visible metadata only. Invitation codes use the existing timed secret dialog.
use super::*;
use design::Icon;
use std::collections::BTreeMap;

#[derive(Default, PartialEq, Eq)]
pub(super) enum WorkspacePage {
    #[default]
    Spaces,
    People,
}

#[derive(Default)]
pub(super) struct Teams {
    pub switching: bool,
    pub prepare_create: bool,
    pub prepare_inventory: bool,
    pub comparison: Option<Value>,
    pub history: Option<Value>,
    pub choices: BTreeMap<String, String>,
    pub comparison_entries: bool,
    pub detail: Option<comparison_ui::Detail>,
    pub submission: Option<std::collections::VecDeque<Value>>,
    pub context_invalid: bool,
    pub page: WorkspacePage,
}
pub(super) fn track(ui: &egui::Ui, key: &str, response: &egui::Response) {
    #[cfg(feature = "ui-test")]
    ui.ctx().data_mut(|data| {
        data.insert_temp(egui::Id::unique(("team-action", key)), response.id);
        data.insert_temp(egui::Id::unique(("team-enabled", key)), response.enabled());
    });
    #[cfg(not(feature = "ui-test"))]
    let _ = (ui, key, response);
}
pub(super) fn button(ui: &mut egui::Ui, key: &str, label: &str) -> egui::Response {
    workspace_action(ui, key, |ui| ui.button(label))
}

fn workspace_action(
    ui: &mut egui::Ui,
    key: &str,
    render: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    // Keep keyboard focus on the same action when status labels change the row.
    let response = ui
        .scope_builder(
            egui::UiBuilder::new().scope_id(egui::Id::unique(("workspace-action", key))),
            render,
        )
        .inner;
    track(ui, key, &response);
    response
}

fn workspace_panel(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
    let inset = if ui.available_width() < 440.0 { 14 } else { 20 };
    design::surface(ui).inner_margin(inset).show(ui, |ui| {
        ui.set_width(ui.available_width());
        content(ui);
    });
}

pub(super) fn field_label(field: &str) -> &str {
    match field {
        "owner" => "Verantwortlich",
        "host" => "Adresse",
        "purpose" => "Zweck",
        "secret" => "Geheimnis",
        "user" => "Benutzer",
        "project" => "Sammlung",
        "network" => "Netzwerk",
        "os" => "Betriebssystem",
        "keyId" => "Schlüsselzuordnung",
        "content" => "Anhangsinhalt",
        "pem" | "passphrase" => "Privates Schlüsselmaterial",
        "history" => "Verlauf",
        "services" => "Dienste",
        "vnc.host" => "VNC-Zieladresse",
        "vnc.port" => "VNC-Port",
        "vnc.gatewayId" => "SSH-Gateway",
        "vnc.credentialId" => "VNC-Zugang",
        _ if field.starts_with("notes[") && field.ends_with(".text") => "Notiztext",
        _ if field.starts_with("notes[") && field.ends_with(".title") => "Notiztitel",
        _ if field.starts_with("notes[") => "Notiz",
        _ if field.starts_with("repositories[") => "Git-Repository",
        _ if field.starts_with("reminders[") => "Termin",
        _ => field,
    }
}
pub(super) fn data_mutation(method: &str) -> bool {
    matches!(
        method,
        "save-server"
            | "archive-server"
            | "favorite"
            | "save-note"
            | "archive-note"
            | "attach"
            | "remove-attachment"
            | "save-repository"
            | "remove-repository"
            | "save-vnc-profile"
            | "save-rdp-profile"
            | "save-credential"
            | "apply-vault-import"
            | "delete-credential"
            | "assign-key"
            | "generate-key"
            | "import-key"
            | "save-key"
            | "archive-key"
            | "delete-key"
            | "rotate-key"
            | "apply-import"
            | "import-ssh"
            | "save-reminder"
            | "complete-reminder"
            | "delete-reminder"
            | "save-template"
            | "delete-template"
            | "team-invite"
            | "team-revoke-member"
            | "team-cancel-invitation"
            | "team-restore-revision"
    )
}
pub(super) fn lease_required(method: &str) -> bool {
    data_mutation(method) && !method.starts_with("team-")
}
pub(super) fn role_label(role: &str) -> &'static str {
    match role {
        "reader" => "Lesen",
        "editor" => "Bearbeiten",
        _ => "Administration",
    }
}
pub(super) fn connection_label(connection: &str) -> &'static str {
    match connection {
        "online" => "Verbunden",
        "offline" => "Offline-Kopie",
        "revoked" => "Zugang entzogen",
        "conflict" => "Änderungen vergleichen",
        "local" | "" => "Auf diesem Gerät",
        _ => "Verbindung prüfen",
    }
}
pub(super) fn collection_label(collection: &str) -> &'static str {
    match collection {
        "servers" => "Server",
        "keys" => "Schlüssel",
        "credentials" => "Zugang",
        "templates" => "Vorlage",
        "attachments" => "Anhang",
        "privateKeys" => "Privater Schlüssel",
        _ => "Eintrag",
    }
}
fn value_text(value: &Value) -> String {
    if value.is_null() {
        return "Nicht vorhanden".into();
    }
    let text = value
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| serde_json::to_string_pretty(value).unwrap_or_default());
    if text.chars().count() > 2400 {
        format!(
            "{}\n… Anzeige gekürzt",
            text.chars().take(2400).collect::<String>()
        )
    } else {
        text
    }
}
pub(super) fn three_values(ui: &mut egui::Ui, value: &Value, kind: &str) -> Option<String> {
    let mut requested = None;
    let mut render = |ui: &mut egui::Ui, key: &str| {
        ui.add(egui::Label::new(value_text(&value[key])).wrap());
        if value["valueInfo"][key]["truncated"] == true {
            ui.weak("Vorschau gekürzt");
            if button(
                ui,
                &format!("read-{kind}-{}-{key}", s(value, "key")),
                "Vollständig lesen",
            )
            .clicked()
            {
                requested = Some(key.to_owned());
            }
        }
    };
    let secondary = design::Palette::new(ui.visuals().dark_mode).secondary;
    egui::Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let values = [
                ("Vorher", "before"),
                ("Mein Entwurf", "mine"),
                ("Gemeinsamer Stand", "theirs"),
            ];
            if ui.available_width() >= 850.0 {
                ui.columns(3, |columns| {
                    for (column, (label, key)) in columns.iter_mut().zip(values) {
                        // `columns` uses a justified layout. Keep document text left
                        // aligned so long lines never stretch into the adjacent value.
                        column.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.label(RichText::new(label).small().color(secondary));
                            render(ui, key);
                        });
                    }
                });
            } else {
                for (label, key) in values {
                    if ui.available_width() >= 440.0 {
                        ui.horizontal_top(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(160.0, 20.0),
                                egui::Layout::left_to_right(egui::Align::Min),
                                |ui| {
                                    ui.set_min_width(160.0);
                                    ui.label(RichText::new(label).small().color(secondary));
                                },
                            );
                            ui.vertical(|ui| render(ui, key));
                        });
                    } else {
                        ui.label(RichText::new(label).small().color(secondary));
                        render(ui, key);
                    }
                }
            }
        });
    requested
}

impl App {
    pub(super) fn can_edit(&self) -> bool {
        !self.teams.switching
            && !self.teams.context_invalid
            && self.snapshot["context"]["readOnly"] != true
    }
    pub(super) fn workspace_picker(&mut self, ui: &mut egui::Ui) {
        let context = &self.snapshot["context"];
        let active = s(context, "id");
        let mut chosen = if active.is_empty() {
            "local".into()
        } else {
            active.clone()
        };
        let mut manage = false;
        ui.add_enabled_ui(!self.teams.switching, |ui| {
            let name = if self.teams.switching {
                "Arbeitsbereich wird geöffnet …"
            } else {
                context["name"]
                    .as_str()
                    .filter(|name| !name.is_empty())
                    .unwrap_or("Lokaler Bestand")
            };
            let width = (ui.available_width() - 400.0).clamp(164.0, 210.0);
            ui.set_max_width(width);
            let picker = egui::ComboBox::from_id_salt("workspace-picker")
                .width(width)
                .truncate()
                .selected_text(name)
                .show_ui(ui, |ui| {
                    ui.set_max_width(360.0);
                    ui.selectable_value(&mut chosen, "local".into(), "Lokaler Bestand");
                    for profile in context["profiles"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|p| p["joined"] == true)
                    {
                        ui.selectable_value(&mut chosen, s(profile, "id"), s(profile, "name"));
                    }
                    ui.separator();
                    if ui.button("Arbeitsbereiche verwalten").clicked() {
                        manage = true;
                        ui.close();
                    }
                })
                .response
                .accessible_name(format!("Arbeitsbereich, {name}")).on_hover_text(name);
            #[cfg(feature = "ui-test")]
            ui.ctx().data_mut(|data| {
                data.insert_temp(
                    egui::Id::unique("test-workspace-picker-visible"),
                    ui.clip_rect().contains_rect(picker.rect),
                )
            });
            #[cfg(not(feature = "ui-test"))]
            let _ = picker;
        });
        if manage {
            self.teams.page = if context["shared"] == true {
                WorkspacePage::People
            } else {
                WorkspacePage::Spaces
            };
            self.section = Section::Workspaces;
        } else if chosen != active && !(active.is_empty() && chosen == "local") {
            self.select_workspace(&chosen, false);
        }
    }
    pub(super) fn select_workspace(&mut self, id: &str, offline: bool) {
        if self.has_dialog() {
            return;
        }
        self.clear_context(false);
        self.teams.switching = true;
        self.call("team-select", json!({"id":id,"offline":offline}));
    }
    pub(super) fn workspace_notice(&mut self, ui: &mut egui::Ui) {
        let context = self.snapshot["context"].clone();
        if context["shared"] != true {
            return;
        }
        let pending = s(&context, "pending");
        let connection = s(&context, "connection");
        if pending.is_empty() && connection == "online" {
            return;
        }
        let palette = design::Palette::new(self.dark);
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(
                if connection == "revoked" {
                    palette.danger
                } else {
                    palette.warning
                },
                if !pending.is_empty() {
                    "Unbestätigter Vorgang"
                } else {
                    connection_label(&connection)
                },
            );
            ui.label(if !pending.is_empty() {
                "Dein Entwurf bleibt verschlüsselt gespeichert."
            } else if connection == "revoked" {
                "Mitgliedschaft prüfen lassen oder zum lokalen Bestand wechseln."
            } else {
                "Gemeinsame Daten sind derzeit schreibgeschützt."
            });
            if ui.button("Arbeitsbereich prüfen").clicked() {
                self.teams.page = WorkspacePage::People;
                self.section = Section::Workspaces;
            }
        });
    }
    pub(super) fn workspaces(&mut self, ui: &mut egui::Ui) {
        #[cfg(feature = "ui-test")]
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                egui::Id::unique("team-visible-page"),
                if self.teams.comparison.is_some() {
                    "comparison"
                } else if self.teams.page == WorkspacePage::Spaces {
                    "spaces"
                } else {
                    "people"
                }
                .to_owned(),
            )
        });
        if self.teams.comparison.is_some() {
            self.team_comparison(ui);
            return;
        }
        ui.set_max_width(ui.available_width().min(1040.0));
        ui.horizontal(|ui| {
            design::title_icon(ui, Icon::Users, 44.0);
            ui.heading("Arbeitsbereiche");
        });
        ui.add_space(4.0);
        let context = self.snapshot["context"].clone();
        ui.horizontal_wrapped(|ui| {
            if design::tab(ui, self.teams.page == WorkspacePage::Spaces, "Bestände").clicked() {
                self.teams.page = WorkspacePage::Spaces;
            }
            ui.add_enabled_ui(context["shared"] == true, |ui| {
                if design::tab(
                    ui,
                    self.teams.page == WorkspacePage::People,
                    "Mitglieder und Einladungen",
                )
                .clicked()
                {
                    self.teams.page = WorkspacePage::People;
                }
            });
        });
        ui.separator();
        ui.add_space(8.0);
        if self.teams.page == WorkspacePage::Spaces {
            workspace_panel(ui, |ui| self.workspace_setup(ui, &context));
            ui.add_space(12.0);
            workspace_panel(ui, |ui| self.workspace_profiles(ui, &context));
        } else if context["shared"] == true {
            workspace_panel(ui, |ui| {
                design::section_heading(ui, Icon::Folder, &s(&context, "name"));
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!(
                        "{} · {}",
                        connection_label(&s(&context, "connection")),
                        role_label(&s(&context, "role"))
                    ));
                    if button(ui, "refresh", "Dienststand aktualisieren").clicked() {
                        self.call("team-refresh", json!({}));
                    }
                });
                if !s(&context, "pending").is_empty() {
                    self.team_recovery(ui, &context);
                }
                ui.horizontal_wrapped(|ui| {
                    let plan = &self.snapshot["settings"];
                    if s(plan, "backupDirectory").is_empty() {
                        ui.weak("Für diese Gruppe ist auf diesem Gerät keine automatische Sicherung eingerichtet.");
                    } else {
                        ui.weak(format!("Automatische Sicherung alle {} Stunden bei geöffnetem Bereich.", plan["backupHours"]));
                    }
                    if ui.link("Sicherungsplan öffnen").clicked() {
                        self.section = Section::Settings;
                        self.settings_page = settings_ui::Page::Backups;
                    }
                });
            });
            ui.add_space(12.0);
            workspace_panel(ui, |ui| self.workspace_members(ui, &context));
            ui.add_space(12.0);
            workspace_panel(ui, |ui| self.workspace_history(ui, &context));
        }
    }

    fn workspace_history(&mut self, ui: &mut egui::Ui, context: &Value) {
        design::section_heading(ui, Icon::Folder, "Änderungsverlauf");
        ui.weak("Der Teamdienst hält bis zu zwölf frühere Stände verschlüsselt vor. Sichtbar sind nur Revisionen seit deinem Beitritt.");
        if ui.add_enabled(context["connection"] == "online", egui::Button::new("Verlauf laden")).clicked() {
            self.call("team-history", json!({}));
        }
        let Some(history) = &self.teams.history else { return };
        if history["contextId"] != context["id"] || history["revision"] != context["revision"] {
            ui.weak("Der Bestand hat sich geändert. Verlauf erneut laden.");
            return;
        }
        let admin = context["role"] == "admin" && self.can_edit();
        for change in list(history, "entries") {
            let revision = &change["revision"];
            let action = match s(&change, "action").as_str() {
                "write" => "Bestand geändert".into(),
                "create" => "Bereich erstellt".into(),
                "invite" => "Einladung ausgestellt".into(),
                "join" => "Beitritt".into(),
                "revoke" => "Zugang entzogen".into(),
                "cancel" => "Einladung abgebrochen".into(),
                "restore" => format!("Revision {} wiederhergestellt", change["restoredFrom"]),
                _ => "Früherer Stand".into(),
            };
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("Revision {revision}"));
                ui.label(action);
                ui.weak(format!("{}  {}", s(&change, "member"), s(&change, "at")));
                if *revision == context["revision"] {
                    ui.strong("Aktuell");
                } else if admin && button(ui, &format!("restore-{revision}"), "Wiederherstellen…").clicked() {
                    self.form = Some(Form::new("Revision wiederherstellen", "team-restore-revision")
                        .args(json!({"revision":revision, "contextId":context["id"], "baseRevision":context["revision"]}))
                        .confirm(&format!("Den gesamten Bereich durch Revision {revision} ersetzen? Auch frühere Passwörter und Schlüssel werden für alle heutigen Mitglieder und offenen Einladungen verfügbar. Die Mitgliedschaft bleibt erhalten. Der Dienst legt eine neue Revision an.")));
                }
            });
        }
    }

    fn workspace_setup(&mut self, ui: &mut egui::Ui, context: &Value) {
        design::section_heading(ui, Icon::Users, "Gemeinsame Arbeitsbereiche");
        ui.weak("Lege je Kunde oder Server eine eigene Gruppe an. Jeder Bereich hat eigene Schlüssel, Mitglieder und Rollen. Änderungen werden innerhalb des Bereichs synchronisiert.");
        ui.add_space(4.0);
        let actions = |ui: &mut egui::Ui| {
            let create = design::primary_icon(ui, Icon::Plus, "Gemeinsamen Bereich erstellen");
            track(ui, "create", &create);
            if create.clicked() {
                self.teams.prepare_create = true;
                self.teams.prepare_inventory = false;
                self.call("team-prepare", json!({}));
            }
            if context["shared"] != true
                && button(ui, "prepare-inventory", "Gruppe für Kunden oder Server anlegen").clicked()
            {
                self.teams.prepare_create = true;
                self.teams.prepare_inventory = true;
                self.call("team-prepare", json!({}));
            }
            if button(ui, "prepare-join", "Zugang zum Beitreten vorbereiten").clicked() {
                self.teams.prepare_create = false;
                self.teams.prepare_inventory = false;
                self.call("team-prepare", json!({}));
            }
        };
        if ui.available_width() < 530.0 {
            ui.vertical(actions);
        } else {
            ui.horizontal_wrapped(actions);
        }
    }

    fn workspace_profiles(&mut self, ui: &mut egui::Ui, context: &Value) {
        let p = design::Palette::new(ui.visuals().dark_mode);
        design::section_heading(ui, Icon::Folder, "Verfügbare Bestände");
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Lokaler Bestand").font(design::bold(16.0)));
            if context["shared"] != true {
                ui.colored_label(p.accent, "Ausgewählt");
            } else if button(ui, "open-local", "Öffnen").clicked() {
                self.select_workspace("local", false);
            }
        });
        ui.weak("Funktioniert ohne Teamdienst und Benutzerkonto.");
        for profile in list(context, "profiles") {
            let id = s(&profile, "id");
            ui.separator();
            ui.push_id(&id, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(s(&profile, "name")).font(design::bold(16.0)));
                    if context["id"] == id {
                        ui.colored_label(p.accent, "Ausgewählt");
                    }
                    if profile["joined"] == true {
                        if button(ui, &format!("open-{id}"), "Öffnen").clicked() {
                            self.select_workspace(&id, false);
                        }
                        if profile["cached"] == true
                            && button(ui, &format!("offline-{id}"), "Offline-Kopie öffnen").clicked()
                        {
                            self.select_workspace(&id, true);
                        }
                    } else {
                        if s(&profile, "pending") != "join" && ui.button("Einrichten").clicked() {
                            self.team_create_form(&profile);
                        }
                        if s(&profile, "pending") != "create"
                            && button(ui, &format!("join-{id}"), "Einladung einfügen").clicked()
                        {
                            self.team_join_form(&profile);
                        }
                    }
                    ui.menu_button("Weitere", |ui| {
                        if ui.button(RichText::new("Lokalen Zugang entfernen").color(p.danger)).clicked() {
                            self.form = Some(Form::new("Lokalen Zugang entfernen", "team-remove").args(json!({"id":id}))
                                .confirm("Diesen lokalen Zugang einschließlich Cache und unbestätigten Entwürfen entfernen. Die Mitgliedschaft beim Dienst bleibt bestehen."));
                            ui.close();
                        }
                    });
                });
                let address = s(&profile, "address");
                if !address.is_empty() {
                    ui.add(egui::Label::new(RichText::new(address).weak()).wrap());
                }
                if profile["revoked"] == true {
                    ui.colored_label(p.danger, "Zugang wurde entzogen");
                }
                if profile["joined"] != true {
                    ui.label("Gib der einladenden Person diesen öffentlichen Empfangsschlüssel.");
                    let recipient = s(&profile, "recipient");
                    ui.add(
                        egui::TextEdit::singleline(&mut recipient.as_str())
                            .font(egui::TextStyle::Monospace)
                            .desired_width(f32::INFINITY),
                    );
                    if ui.button((Icon::Copy.atom(16.0), "Empfangsschlüssel kopieren")).clicked() {
                        self.copy_text(recipient, false);
                    }
                    if !s(&profile, "pending").is_empty() {
                        ui.weak("Einrichtung oder Beitritt ist noch unbestätigt. Mit denselben Angaben erneut prüfen.");
                    }
                }
            });
        }
    }

    fn workspace_members(&mut self, ui: &mut egui::Ui, context: &Value) {
        let p = design::Palette::new(ui.visuals().dark_mode);
        design::section_heading(ui, Icon::Users, "Mitglieder");
        ui.label("Alle Mitglieder können Passwörter und private Schlüssel lesen. Die Rolle Lesen beschränkt Änderungen am Bestand, nicht Rechte auf entfernten Servern.");
        let admin = context["role"] == "admin" && self.can_edit();
        for member in list(context, "members") {
            ui.separator();
            ui.push_id(s(&member, "id"), |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(s(&member, "name")).font(design::bold(16.0)));
                    ui.weak(role_label(&s(&member, "role")));
                    if context["memberId"] == member["id"] {
                        ui.colored_label(p.accent, "Dein Zugang");
                    } else if admin
                        && button(ui, &format!("revoke-{}", s(&member, "id")), "Zugang entziehen").clicked()
                    {
                        self.form = Some(Form::new("Teamzugang entziehen", "team-revoke-member")
                            .args(json!({"id":member["id"]}))
                            .confirm(&format!("{} den weiteren Zugriff auf diesen gemeinsamen Bestand entziehen. Bereits empfangene Daten können nicht zurückgerufen werden.", s(&member,"name"))));
                    }
                });
            });
        }
        ui.add_space(4.0);
        ui.add_enabled_ui(admin, |ui| {
            let invite = workspace_action(ui, "invite", |ui| {
                design::primary_icon(ui, Icon::Plus, "Mitglied einladen")
            });
            if invite.clicked() {
                let mut form = Form::new("Mitglied einladen", "team-invite")
                    .field("name", "Name", "", Kind::Text)
                    .field("recipient", "Öffentlicher Empfangsschlüssel der Person", "", Kind::Text)
                    .field("role", "Rolle", "reader", Kind::Choice(vec![("reader".into(),"Lesen".into()),("editor".into(),"Bearbeiten".into()),("admin".into(),"Administration".into())]))
                    .field("hours", "Gültigkeit in Stunden (1–168)", 24, Kind::Number)
                    .confirm("Den vollständigen Bestand einschließlich aller Passwörter und privaten Schlüssel für diese Person freigeben.");
                form.notice = Some("Lesen erlaubt den Zugriff auf alle Geheimnisse. Nur Bearbeiten und Administration dürfen Bestandsdaten ändern; nur Administration verwaltet Mitglieder.".into());
                self.form = Some(form);
            }
        });
        ui.add_space(8.0);
        ui.separator();
        design::section_heading(ui, Icon::Key, "Offene Einladungen");
        let invitations = list(context, "invitations");
        if invitations.is_empty() {
            ui.weak("Keine offenen Einladungen.");
        }
        for invitation in invitations {
            ui.push_id(s(&invitation, "id"), |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(s(&invitation, "name")).font(design::bold(16.0)));
                    ui.weak(role_label(&s(&invitation, "role")));
                    ui.add_enabled_ui(admin, |ui| {
                        if button(
                            ui,
                            &format!("show-{}", s(&invitation, "id")),
                            "Einladungscode anzeigen",
                        )
                        .clicked()
                        {
                            self.call("team-invitation-code", json!({"id":invitation["id"]}));
                        }
                        if ui.button("Abbrechen").clicked() {
                            self.form = Some(
                                Form::new("Einladung abbrechen", "team-cancel-invitation")
                                    .args(json!({"id":invitation["id"]}))
                                    .confirm(&format!(
                                        "Die Einladung für {} ungültig machen.",
                                        s(&invitation, "name")
                                    )),
                            );
                        }
                    });
                });
            });
        }
    }
    pub(super) fn team_create_form(&mut self, profile: &Value) {
        let retry = profile["pending"] == "create";
        let inventory = std::mem::take(&mut self.teams.prepare_inventory) && !retry;
        let kind = if retry { Kind::ReadOnly } else { Kind::Text };
        let mut form = Form::new(if inventory {"Kunden- oder Servergruppe anlegen"} else {"Gemeinsamen Arbeitsbereich erstellen"}, "team-create")
            .args(json!({"profileId":profile["id"]}))
            .field("address", "Adresse des Teamdienstes", s(profile,"address"), kind.clone())
            .field("name", "Name des Arbeitsbereichs", if retry {s(profile,"name")} else {String::new()}, kind.clone())
            .field("memberName", "Dein Name", s(profile,"memberName"), kind)
            .field("bootstrap", "Initialisierungsschlüssel des Teamdienstes", "", Kind::Password);
        if inventory {
            form.inventory = Some(Default::default());
            form = form.confirm("Die geprüften Daten als eigenständigen verschlüsselten Arbeitsbereich beim angegebenen Teamdienst freigeben.");
            form.notice = Some("Die Gruppe startet mit einer einmaligen Kopie der Auswahl. Lade danach Mitglieder mit der passenden Rolle ein. Zugangstresor, Schlüssel, Anhänge, RDP-Anmeldeprofile, Git-Zuordnungen und Protokolle bleiben lokal.".into());
        } else if retry && profile["pendingInventory"] == true {
            form = form.confirm("Die bereits geprüfte und verschlüsselte Inventarkopie beim angezeigten Teamdienst erneut einreichen.");
            form.notice = Some("Der erste Versuch blieb unbestätigt. Prüfe die Dienstadresse und gib den Initialisierungsschlüssel erneut ein.".into());
        } else {
            form = form.field("shareLocal", "Meine lokalen Server, Schlüssel und Zugänge kopieren", "false", Kind::Bool)
                .confirm("Alle Mitglieder dieses Bereichs dürfen sämtliche darin gespeicherten Geheimnisse und privaten Schlüssel lesen.");
            form.notice = Some(if retry {"Einrichtung ist noch unbestätigt. Dieselben Angaben und den Initialisierungsschlüssel erneut verwenden."}
                else {"Die Dienstadresse und den Initialisierungsschlüssel erhältst du von eurer Administration. Außerhalb dieses Geräts ist HTTPS erforderlich. Ohne Kopie startet der Bereich leer."}.into());
        }
        self.form = Some(form);
    }
    fn team_join_form(&mut self, profile: &Value) {
        let mut form = Form::new("Gemeinsamem Arbeitsbereich beitreten", "team-join")
            .args(json!({"profileId":profile["id"]}))
            .field("_recipient", "Dein öffentlicher Empfangsschlüssel", s(profile,"recipient"), Kind::ReadOnly)
            .field("invitation", "Einladungscode", "", Kind::Password)
            .confirm("Der Einladung dieses Teamdienstes vertrauen und dem gemeinsamen Arbeitsbereich beitreten.");
        form.notice = Some("Die Einladung muss für den hier angezeigten Empfangsschlüssel erstellt worden sein. Der Code wird nur für diesen Beitritt verwendet.".into());
        self.form = Some(form);
    }
    fn team_recovery(&mut self, ui: &mut egui::Ui, context: &Value) {
        ui.add_space(10.0);
        ui.colored_label(
            design::Palette::new(self.dark).warning,
            "Unbestätigter Vorgang",
        );
        ui.label("Der Entwurf bleibt verschlüsselt erhalten. Eine unterbrochene Verbindung kann nach einer bereits erfolgten Speicherung auftreten.");
        let kind = s(context, "pending");
        let revision = context["pendingDetails"]["restoredFrom"].as_u64().unwrap_or(0);
        if revision != 0 {
            ui.label(format!("Wiederherstellung von Revision {revision}. Bei einem Konflikt den Entwurf verwerfen und im aktuellen Verlauf neu bestätigen."));
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Erneut prüfen").clicked() { self.call("team-retry", json!({})); }
            if kind == "write" && revision == 0 && button(ui,"compare","Änderungen vergleichen").clicked() { self.call("team-compare", json!({})); }
            if kind != "write" && ui.button("Mitgliederänderung erneut bestätigen").clicked() {
                self.form = Some(Form::new("Mitgliederänderung erneut prüfen", "team-retry").args(json!({"rebaseMembership":true}))
                    .confirm(&format!("Die Mitgliederänderung für {} mit dem aktuellen Dienststand erneut versuchen. Andere Bestandsänderungen bleiben erhalten.",s(&context["pendingDetails"],"name"))));
            }
            if ui.button("Entwurf verwerfen").clicked() {
                self.form = Some(Form::new("Lokalen Entwurf verwerfen", "team-discard")
                    .confirm("Den lokalen Entwurf verwerfen und den aktuellen Stand des Dienstes übernehmen. Bereits dort gespeicherte Änderungen bleiben bestehen."));
            }
        });
    }
    pub(super) fn team_comparison(&mut self, ui: &mut egui::Ui) {
        if self.comparison_busy_or_detail(ui) {
            return;
        }
        let value = self.teams.comparison.clone().unwrap();
        ui.horizontal_wrapped(|ui| {
            ui.heading("Änderungen vergleichen");
            if ui
                .add(egui::Button::new("Vergleich aktualisieren").frame_when_inactive(false))
                .clicked()
            {
                self.call("team-compare", json!({}));
            }
            if ui.link("Zurück zu Arbeitsbereichen").clicked() {
                self.teams.comparison = None;
                self.teams.choices.clear();
                self.teams.detail = None;
            }
        });
        ui.weak("Änderungen an verschiedenen Feldern werden zusammengeführt. Bei einem Widerspruch wählst du die gewünschte Fassung.");
        let conflicts = list(&value, "conflicts");
        let total = value["conflictsTotal"]
            .as_u64()
            .map(|n| n as usize)
            .unwrap_or(conflicts.len());
        let show_entries = self.teams.comparison_entries || total == 0;
        ui.horizontal_wrapped(|ui| {
            if design::tab(ui, show_entries, "Geänderte Einträge").clicked() {
                self.teams.comparison_entries = true;
            }
            if total > 0
                && design::tab(ui, !show_entries, &format!("Widersprüche ({total})")).clicked()
            {
                self.teams.comparison_entries = false;
            }
        });
        self.comparison_navigation(ui, &value, !show_entries);
        let height = (ui.clip_rect().bottom() - ui.next_widget_position().y - 86.0).max(96.0);
        let offset = if show_entries {
            &value["entryOffset"]
        } else {
            &value["conflictOffset"]
        };
        egui::ScrollArea::vertical()
            .id_salt((
                "team-review-rows",
                value["comparisonId"].as_str(),
                show_entries,
                offset.as_u64(),
            ))
            .max_height(height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if show_entries {
                    for entry in list(&value, "entries") {
                        let mut read = None;
                        ui.push_id(s(&entry, "key"), |ui| {
                            egui::CollapsingHeader::new(format!(
                                "{}: {}",
                                collection_label(&s(&entry, "collection")),
                                s(&entry, "title")
                            ))
                            .show(ui, |ui| {
                                read = three_values(ui, &entry, "entry");
                            });
                        });
                        if let Some(side) = read {
                            self.open_comparison_value("entry", &entry, &side);
                        }
                    }
                } else {
                    for conflict in &conflicts {
                        let mut read = None;
                        ui.push_id(s(conflict, "key"), |ui| {
                            ui.add_space(4.0);
                            ui.strong(format!(
                                "{} · {}",
                                s(conflict, "title"),
                                field_label(&s(conflict, "field"))
                            ));
                            if conflict["hidden"] == true {
                                ui.weak("Geheimer Inhalt bleibt verborgen.");
                            }
                            read = three_values(ui, conflict, "conflict");
                            let choice = self.teams.choices.entry(s(conflict, "key")).or_default();
                            ui.horizontal_wrapped(|ui| {
                                let mine =
                                    ui.radio_value(choice, "mine".into(), "Meinen Wert übernehmen");
                                track(ui, &format!("mine-{}", s(conflict, "key")), &mine);
                                let theirs = ui.radio_value(
                                    choice,
                                    "theirs".into(),
                                    "Gemeinsamen Wert übernehmen",
                                );
                                track(ui, &format!("theirs-{}", s(conflict, "key")), &theirs);
                            });
                        });
                        if let Some(side) = read {
                            self.open_comparison_value("conflict", conflict, &side);
                        }
                    }
                }
            });
        if total == 0 {
            ui.label("Keine widersprüchlichen Felder. Deine Änderungen können mit dem gemeinsamen Stand zusammengeführt werden.");
        }
        let selected = self
            .teams
            .choices
            .values()
            .filter(|v| v.as_str() == "mine" || v.as_str() == "theirs")
            .count();
        let ready = selected == total;
        let allowed = self.snapshot["context"]["role"] != "reader"
            && self.snapshot["context"]["connection"] != "revoked";
        design::dialog_footer(ui, |ui| {
            let apply = ui
                .add_enabled_ui(
                    ready
                        && allowed
                        && !self.busy.contains("team-resolve")
                        && !self.busy.contains("team-comparison-choices"),
                    |ui| design::primary(ui, "Geprüfte Änderungen übernehmen"),
                )
                .inner;
            track(ui, "apply-merge", &apply);
            if apply.clicked() {
                self.submit_comparison(&value);
            }
            if total > 0 {
                ui.label(format!("{selected} von {total} entschieden"));
            }
        });
        if !ready {
            ui.small("Für jedes widersprüchliche Feld eine Fassung auswählen.");
        }
    }
}
