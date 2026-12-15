use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum SshStep {
    User,
    Key,
    Host,
    Connect,
}

impl SshStep {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::User => "SSH-Benutzer eintragen",
            Self::Key => "SSH-Schlüssel einrichten",
            Self::Host => "Hostschlüssel prüfen",
            Self::Connect => "SSH verbinden",
        }
    }
}

pub(super) fn endpoint(server: &Value) -> String {
    let user = server["user"].as_str().unwrap_or_default();
    let host = server["host"].as_str().unwrap_or_default();
    let mut address = String::new();
    if !user.is_empty() {
        address.push_str(user);
        address.push('@');
    }
    if host.contains(':') && !host.starts_with('[') {
        address.push_str(&format!("[{host}]"));
    } else {
        address.push_str(host);
    }
    if let Some(port) = server["port"].as_u64() {
        address.push_str(&format!(":{port}"));
    }
    address
}

pub(super) fn ssh_step(snapshot: &Value, server: &Value) -> SshStep {
    if server["user"].as_str().unwrap_or_default().trim().is_empty() {
        return SshStep::User;
    }
    let key = &server["keyId"];
    if !snapshot["privateKeyIds"].as_array().is_some_and(|ids| ids.contains(key))
        || !snapshot["keys"].as_array().is_some_and(|keys| {
            keys.iter().any(|k| k["id"] == *key && k["archived"] != true)
        }) {
        return SshStep::Key;
    }
    if !snapshot["hostPins"].as_array().is_some_and(|pins| pins.iter().any(|pin|
        pin["host"] == server["host"] && pin["port"] == server["port"]))
    {
        return SshStep::Host;
    }
    SshStep::Connect
}

impl App {
    pub(super) fn main_view(&mut self, ui: &mut egui::Ui) {
        #[cfg(feature = "ui-test")]
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                egui::Id::unique("team-visible-section"),
                self.section.as_str().to_owned(),
            )
        });
        ui.add_space(4.0);
        if self.teams.switching {
            ui.spinner();
            ui.heading("Arbeitsbereich wird geöffnet …");
            return;
        }
        if self.section == Section::Home {
            self.home(ui);
            return;
        }
        if self.section == Section::Collection {
            self.collection_page(ui);
            return;
        }
        if self.section == Section::Gateways {
            self.gateways_page(ui);
            return;
        }
        if self.section == Section::Workspaces {
            self.workspaces(ui);
            return;
        }
        if self.section == "Einstellungen" {
            self.settings(ui);
            return;
        }
        if self.section == "Alle Zugänge" {
            self.credentials(ui, "");
            return;
        }
        if self.section == "Alle Schlüssel" {
            self.keys(ui, Value::Null);
            return;
        }
        if self.section == "Alle Termine" {
            self.reminders(ui, Value::Null);
            return;
        }
        if self.section == "Alle KI-Freigaben" {
            self.ai(ui, Value::Null);
            return;
        }
        if self.section == "Vorlagen" {
            self.templates(ui);
            return;
        }
        if self.section == Section::Rdp && let Some(server) = self.rdp.quick_server(&self.selected).cloned() {
            self.rdp_view(ui, &server);
            return;
        }
        let server = self.server();
        if server.is_null() {
            self.empty_server_view(ui);
            return;
        }
        if !self.session_workspace() {
            self.server_header(ui, &server);
            ui.separator();
        }
        match self.section.as_str() {
            "Übersicht" => self.overview(ui, &server),
            "Verbindungen" => self.connections(ui, &server),
            "SSH-Konsole" => self.ssh_console(ui, &server),
            "VNC Viewer" => self.vnc_view(ui, &server),
            "Remotedesktop" => self.rdp_view(ui, &server),
            "Schlüssel" => self.keys(ui, server),
            "Zugänge" => self.credentials(ui, &s(&server, "id")),
            "Dokumentation" => self.notes(ui, &server),
            "Git" => self.git(ui, &server),
            "KI-Freigaben" => self.ai(ui, server),
            "Wartung" => self.reminders(ui, server),
            "Verlauf" => {
                let history = list(&server, "history");
                design::surface(ui).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    design::section_heading(ui, design::Icon::Calendar, "Verlauf");
                    if history.is_empty() {
                        ui.weak("Zu diesem Server gibt es noch keine Einträge.");
                    }
                    for h in history.iter().rev() {
                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            ui.weak(s(h, "date"));
                            ui.label(s(h, "text"));
                        });
                    }
                });
            }
            _ => {}
        }
    }
    fn server_header(&mut self, ui: &mut egui::Ui, server: &Value) {
        let width = ui.available_width();
        let compact = width < 670.0;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 14.0;
            if width >= 920.0 {
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width - 510.0, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_min_width(ui.available_width());
                            self.server_identity(ui, server);
                        },
                    );
                    self.server_actions(ui, server, false);
                });
            } else {
                self.server_identity(ui, server);
                self.server_actions(ui, server, compact);
            }
            if !compact {
                self.server_sections(ui, false);
            }
        });
    }

    fn server_identity(&mut self, ui: &mut egui::Ui, server: &Value) {
        let palette = design::Palette::new(ui.visuals().dark_mode);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            design::title_icon(ui, design::Icon::Server, 52.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.spacing_mut().interact_size.y = ui.text_style_height(&egui::TextStyle::Small);
                let name = server["name"].as_str().unwrap_or_default();
                let title_size = if ui.available_width() < 370.0 { 23.0 } else { 27.0 };
                ui.add(egui::Label::new(RichText::new(name).font(design::bold(title_size))).truncate());
                ui.horizontal_wrapped(|ui| {
                    if let Some(protocol) = server["protocol"].as_str().filter(|s| !s.is_empty()) {
                        ui.label(RichText::new(protocol).font(design::bold(13.0)).color(palette.secondary));
                    }
                    let address = endpoint(server);
                    if !address.is_empty() && ui.add(
                        egui::Button::new((
                            RichText::new(&address).monospace().color(palette.secondary),
                            design::Icon::Copy.atom(14.0),
                        ))
                            .truncate()
                            .small()
                            .frame_when_inactive(false),
                    )
                        .accessible_name(format!("Adresse kopieren: {address}"))
                        .on_hover_text(format!("{address} kopieren"))
                        .clicked()
                    {
                        self.copy_text(address, false);
                    }
                    if let Some(environment) = server["environment"].as_str().filter(|s| !s.is_empty()) {
                        ui.weak(environment).accessible_name(format!("Umgebung {environment}"));
                    }
                    if server["archived"] == true {
                        ui.strong("Archiviert");
                    }
                });
            });
        });
    }

    fn server_actions(&mut self, ui: &mut egui::Ui, server: &Value, compact: bool) {
        let archived = server["archived"] == true;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().button_padding.x = 8.0;
            ui.spacing_mut().item_spacing.x = 6.0;
            if server["protocol"] == "SSH" && !archived {
                let current = self.ssh_connected && server["id"] == self.ssh_server;
                let step = ssh_step(&self.snapshot, server);
                let label = if current {
                    "SSH-Sitzung öffnen"
                } else {
                    step.label()
                };
                if ui
                    .add_enabled_ui(current || !self.busy.contains("ssh-open"), |ui| {
                        design::primary_icon(ui, design::Icon::Terminal, label)
                    })
                    .inner
                    .clicked()
                {
                    self.start_ssh(server);
                }
            }
            if !archived && self.can_edit() && server["protocol"] == "HTTPS"
                && s(server, "role").eq_ignore_ascii_case("RD-Gateway")
                && design::primary_icon(ui, design::Icon::Key, "Gateway-Passwort hinzufügen").clicked()
            {
                self.rdp_password(server);
            }
            if !archived && server["protocol"] == "RDP" {
                let label = if self.rdp.contains(&s(server, "id")) {
                    "RDP-Sitzung öffnen"
                } else if self.snapshot["rdpAvailable"] != true {
                    "RDP extern öffnen"
                } else {
                    "RDP verbinden"
                };
                let connect = design::primary_icon(ui, design::Icon::Monitor, label);
                #[cfg(feature = "ui-test")]
                {
                    let visible = ui.clip_rect().contains_rect(connect.rect);
                    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::unique("test-rdp-visible"), visible));
                }
                if connect.clicked() {
                    self.open_rdp(server);
                }
            }
            if !archived {
                let open = if server["protocol"] == "SSH" || server["protocol"] == "RDP" {
                    ui.add(egui::Button::new((design::Icon::Monitor.atom(16.0), "VNC öffnen")))
                } else {
                    design::primary_icon(ui, design::Icon::Monitor, "VNC öffnen")
                };
                if open.clicked() {
                    self.open_vnc(server);
                }
            }
            if self.vnc_connected && server["id"] == self.vnc_server {
                ui.small("VNC verbunden");
            }
            if !compact {
                self.server_edit_button(ui, server);
            }
            self.server_menu(ui, server, compact);
            if compact {
                self.server_sections(ui, true);
            }
        });
    }

    fn server_sections(&mut self, ui: &mut egui::Ui, compact: bool) {
        let main = [
            Section::Overview,
            Section::Connections,
            Section::Credentials,
            Section::Keys,
            Section::Notes,
        ];
        let more = [
            Section::Git,
            Section::Maintenance,
            Section::Ai,
            Section::History,
        ];
        let current = match self.section {
            Section::Ssh | Section::Vnc | Section::Rdp => Section::Connections,
            other => other,
        };
        if compact {
            egui::ComboBox::from_id_salt("server-section")
                .selected_text(self.section.as_str())
                .width(115.0)
                .show_ui(ui, |ui| {
                    for section in main.into_iter().chain(more) {
                        if ui
                            .selectable_label(current == section, section.as_str())
                            .clicked()
                        {
                            self.section = section;
                        }
                    }
                })
                .response
                .accessible_name(format!("Serverbereich, {}", self.section))
                .on_hover_text("Serverbereich wechseln");
        } else {
            ui.horizontal_wrapped(|ui| {
                for section in main {
                    if design::tab(ui, current == section, section.as_str()).clicked() {
                        self.section = section;
                    }
                }
                let label = if more.contains(&current) {
                    current.as_str()
                } else {
                    "Weitere Bereiche"
                };
                navigation::quiet_menu(ui, label, |ui| {
                    for section in more {
                        if ui
                            .selectable_label(current == section, section.as_str())
                            .clicked()
                        {
                            self.section = section;
                            ui.close();
                        }
                    }
                });
            });
        }
    }
    fn favorite_button(&mut self, ui: &mut egui::Ui, server: &Value) {
        let label = if server["favorite"] == true { "Aus Favoriten entfernen" } else { "Zu Favoriten hinzufügen" };
        if ui.add_enabled(self.can_edit(), egui::Button::new(label)).clicked() {
            self.call("favorite", json!({"id":server["id"]}));
            if egui::containers::menu::is_in_menu(ui) { ui.close(); }
        }
    }
    fn server_edit_button(&mut self, ui: &mut egui::Ui, server: &Value) {
        let edit = ui.add_enabled(
            self.can_edit(),
            egui::Button::new((design::Icon::Edit.atom(16.0), "Bearbeiten")).frame_when_inactive(false),
        );
        team_ui::track(ui, "server-edit", &edit);
        if edit.clicked() {
            self.form = Some(forms::server(server.clone(), &self.snapshot));
            if egui::containers::menu::is_in_menu(ui) { ui.close(); }
        }
    }
    fn server_menu(&mut self, ui: &mut egui::Ui, server: &Value, compact: bool) {
        navigation::quiet_menu(ui, "Mehr", |ui| {
            if compact {
                self.server_edit_button(ui, server);
            }
            self.favorite_button(ui, server);
            if ui.button("Adresse kopieren").clicked() {
                self.copy_text(endpoint(server), false);
                ui.close();
            }
            if ui.button("Server verschlüsselt exportieren").clicked() {
                self.export_server(server);
                ui.close();
            }
            let archive_label = if server["archived"] == true { "Wiederherstellen" } else { "Archivieren" };
            if ui.add_enabled(self.can_edit(), egui::Button::new(archive_label)).clicked() {
                self.form = Some(Form::new("Serverarchiv ändern", "archive-server")
                    .args(json!({"id":server["id"]}))
                    .confirm("Dokumentation und Zugänge bleiben erhalten. KI-Freigaben werden widerrufen."));
                ui.close();
            }
            if ui.add_enabled(self.can_edit(), egui::Button::new("Als Vorlage speichern")).clicked() {
                self.form = Some(Form::new("Vorlage speichern", "save-template").field("name","Name",s(server,"name"),Kind::Text)
                    .args(json!({"id": server["id"]})));
                ui.close();
            }
        });
    }
    pub(super) fn start_ssh(&mut self, server: &Value) {
        if server["archived"] == true || server["protocol"] != "SSH" { return; }
        self.resume_for_server(Section::Ssh, server);
        if self.ssh_connected && server["id"] == self.ssh_server {
            self.enter_remote(Section::Ssh);
            return;
        }
        let step = ssh_step(&self.snapshot, server);
        if matches!(step, SshStep::User | SshStep::Key) && !self.can_edit() {
            self.error = "Für den SSH-Zugang muss jemand mit Schreibrechten Benutzer und privaten Schlüssel zuordnen.".into();
            return;
        }
        match step {
            SshStep::User => self.form = Some(forms::server(server.clone(), &self.snapshot)),
            SshStep::Key => {
                self.section = Section::Keys;
                if self.snapshot["keys"].as_array().is_some_and(|keys| keys.iter().any(|key| {
                    key["archived"] != true && self.snapshot["privateKeyIds"].as_array()
                        .is_some_and(|ids| ids.contains(&key["id"]))
                })) {
                    self.form = Some(forms::server(server.clone(), &self.snapshot));
                }
            }
            SshStep::Host => self.call("host-scan", json!({"id":server["id"]})),
            SshStep::Connect => {
                self.enter_remote(Section::Ssh);
                self.call("ssh-open", json!({"id":server["id"], "parallel":true}));
            }
        }
    }
    fn session_header(&mut self, ui: &mut egui::Ui, server: &Value, connected: bool) {
        let ssh = self.section == Section::Ssh;
        let target = if ssh {
            endpoint(server)
        } else if server["vnc"]["host"].is_string() {
            endpoint(&server["vnc"])
        } else {
            s(server, "host")
        };
        let opening = self.busy.contains(if ssh { "ssh-open" } else { "vnc-open" });
        let status = if connected { "Verbunden" } else if opening { "Verbindet …" } else { "Beendet" };
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if connected || opening {
                    let action = if connected { "Trennen" } else { "Abbrechen" };
                    if ui.add_enabled(!self.busy.contains("remote-close"), egui::Button::new(action)).clicked()
                        && self.disconnect_remote(self.section)
                    {
                        self.return_from_session();
                    }
                } else if ui.add_enabled(server["archived"] != true, egui::Button::new("Erneut verbinden")).clicked() {
                    self.start_ssh(server);
                }
                if connected && ssh {
                    if ui.selectable_label(self.sessions.files.is_some(), "SFTP").clicked() {
                        if self.sessions.files.take().is_none() {
                            self.sessions.files = Some(Value::Null);
                            self.sftp_list(String::new());
                        }
                    }
                    if ui.add_enabled(!opening, egui::Button::new("+ SSH")).on_hover_text("Weiteres Terminal öffnen").clicked() {
                        self.call("ssh-open", json!({"id":server["id"],"parallel":true}));
                    }
                }
                ui.small(status);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let icon = if ssh { design::Icon::Terminal } else { design::Icon::Monitor };
                    let palette = design::Palette::new(ui.visuals().dark_mode);
                    design::icon(ui, icon, 18.0, palette.accent);
                    let title = if ssh { "SSH-Terminal" } else { "VNC Viewer" };
                    ui.label(RichText::new(title).font(design::bold(16.0)));
                    ui.add(egui::Label::new(RichText::new(&target).monospace()).truncate())
                        .on_hover_text(&target);
                });
            });
        });
        ui.separator();
    }

    pub(super) fn ssh_console(&mut self, ui: &mut egui::Ui, server: &Value) {
        if self.session_workspace() {
            let connected = self.ssh_connected;
            self.session_header(ui, server, connected);
            if self.session_workspace() {
                if connected && self.sessions.files.is_some() {
                    self.sftp_panel(ui);
                } else {
                    ui.push_id(self.ssh_session.clone(), |ui| self.ssh_terminal(ui, connected));
                }
            }
            return;
        }
        let opening = self.busy.contains("ssh-open");
        design::surface(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            design::section_heading(ui, design::Icon::Terminal, "SSH-Terminal");
            if self.ssh_connected {
                ui.label("Die neue Verbindung öffnet sich in einem eigenen Tab.");
            }
            ui.horizontal_wrapped(|ui| {
                if opening {
                    ui.spinner();
                    ui.label("Verbindet …");
                    if ui.add_enabled(!self.busy.contains("remote-close"), egui::Button::new("Abbrechen")).clicked() {
                        self.disconnect_remote(Section::Ssh);
                    }
                } else if ui.add_enabled_ui(server["archived"] != true, |ui| {
                    design::primary_icon(ui, design::Icon::Terminal, "Verbinden")
                }).inner.clicked() {
                    self.start_ssh(server);
                }
                if ui.button("Zugang einrichten").clicked() {
                    self.section = Section::Connections;
                }
            });
        });
        #[cfg(feature = "ui-test")]
        if std::env::var("ITOP_UI_VIEW").as_deref() == Ok("ssh") {
            ui.label("Darstellungsprüfung mit künstlicher Sitzung.");
            self.terminal.ui(ui, false);
        }
    }

    fn ssh_terminal(&mut self, ui: &mut egui::Ui, here: bool) {
        let local_input = self.has_dialog() || self.commands.open;
        let actions = self.terminal.ui(ui, here && !local_input);
        self.ssh_pending.extend(actions.input);
        if let Some((columns, rows)) = actions.resized && !self.ssh_session.is_empty() {
            self.call(
                "ssh-resize",
                json!({"sessionId":self.ssh_session,"columns":columns,"rows":rows}),
            );
        }
        if let Some(text) = actions.copy {
            self.copy_text(text, false);
        }
        if actions.paste {
            if let Some(clipboard) = &mut self.clipboard {
                if let Ok(mut text) = clipboard.get_text() {
                    self.ssh_pending.extend(self.terminal.paste(&text));
                    text.zeroize();
                }
            }
        }
    }
    pub(super) fn connections(&mut self, ui: &mut egui::Ui, server: &Value) {
        ui.add_space(10.0);
        design::surface(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().button_padding.x = 8.0;
            let protocol = server["protocol"].as_str().unwrap_or_default();
            let title = if protocol.is_empty() {
                "Serverzugang".to_owned()
            } else {
                format!("{protocol}-Zugang")
            };
            design::section_heading(ui, design::Icon::Terminal, &title);
            ui.add(egui::Label::new(RichText::new(endpoint(server)).monospace()).selectable(true).wrap());
            if let Some(network) = server["network"].as_str().filter(|s| !s.is_empty()) {
                ui.weak(network);
            }
            if protocol == "SSH" {
                self.ssh_details(ui, server, true);
            } else if protocol == "RDP" {
                self.rdp_settings(ui, server);
            }
            if server["archived"] != true {
                ui.horizontal_wrapped(|ui| {
                    let url = server["guacamoleUrl"].as_str().filter(|s| !s.is_empty());
                    if let Some(url) = url {
                        ui.label("Guacamole");
                        ui.hyperlink_to(url, url);
                    }
                    if self.can_edit() && ui.link(if url.is_some() { "Link bearbeiten" } else { "Guacamole verknüpfen" }).clicked() {
                        self.form = Some(Form::from_entity("Guacamole verknüpfen", "save-server", "server", server.clone())
                            .input("guacamoleUrl", "Portal- oder Verbindungslink", Kind::Text)
                            .hint("HTTPS-Link ohne Anmeldedaten oder Parameter. Zum Entfernen das Feld leeren."));
                    }
                });
            }
            ui.add_space(4.0);
            ui.separator();
            design::section_heading(ui, design::Icon::Monitor, "VNC");
            let profile = &server["vnc"];
            if profile.is_object() {
                Self::vnc_target(ui, profile);
            } else {
                ui.weak("Für VNC ein Ziel, einen direkten Zugang oder SSH-Gateway und optional ein gespeichertes Passwort wählen.");
            }
            ui.horizontal_wrapped(|ui| {
                if server["archived"] != true && ui.button("VNC öffnen").clicked() {
                    self.enter_remote(Section::Vnc);
                }
                if ui.add_enabled(
                    self.can_edit(),
                    egui::Button::new((design::Icon::Edit.atom(15.0), "VNC-Profil bearbeiten"))
                        .frame_when_inactive(false),
                ).clicked() {
                    self.vnc_form(server);
                }
            });
        });
    }

    fn vnc_target(ui: &mut egui::Ui, profile: &Value) {
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::Label::new(RichText::new(endpoint(profile)).monospace()).selectable(true).wrap());
            ui.weak(if profile["transport"] == "ssh" { "SSH-Tunnel" } else { "Direkt" });
        });
    }

    pub(super) fn vnc_form(&mut self, server: &Value) {
        let profile = if server["vnc"].is_object() {
            server["vnc"].clone()
        } else {
            json!({"transport":"ssh","host":"127.0.0.1","port":5900,"gatewayId":"","credentialId":""})
        };
        let mut gateways = vec![(String::new(), "Dieser Server".into())];
        gateways.extend(
            list(&self.snapshot, "servers")
                .iter()
                .filter(|v| v["archived"] != true && s(v, "protocol") == "SSH")
                .map(|v| (s(v, "id"), s(v, "name"))),
        );
        if !s(&profile, "gatewayId").is_empty()
            && !gateways
                .iter()
                .any(|(id, _)| *id == s(&profile, "gatewayId"))
        {
            gateways.push((
                s(&profile, "gatewayId"),
                "Gateway fehlt – erneut auswählen".into(),
            ));
        }
        let mut credentials = vec![(
            String::new(),
            "Bei Verbindung eingeben / ohne Passwort".into(),
        )];
        credentials.extend(
            list(&self.snapshot, "credentials")
                .iter()
                .filter(|c| vault_ui::linked_to(c, &s(server, "id")) && s(c, "kind") == "password")
                .map(|v| (s(v, "id"), s(v, "name"))),
        );
        if !s(&profile, "credentialId").is_empty()
            && !credentials
                .iter()
                .any(|(id, _)| *id == s(&profile, "credentialId"))
        {
            credentials.push((
                s(&profile, "credentialId"),
                "Passworteintrag fehlt – erneut auswählen".into(),
            ));
        }
        let form = Form::from_entity(
            "VNC-Verbindung einrichten",
            "save-vnc-profile",
            "profile",
            profile,
        )
        .input(
            "transport",
            "Verbindungsweg",
            Kind::Choice(vec![
                ("ssh".into(), "SSH-Tunnel".into()),
                ("direct".into(), "Direkte Verbindung".into()),
            ]),
        )
        .input(
            "host",
            "VNC-Zieladresse",
            Kind::Text,
        )
        .hint("Im SSH-Tunnel die Adresse aus Sicht des Gateways verwenden. Für dessen eigenen Desktop gilt 127.0.0.1. Bei direkter Verbindung die erreichbare Zieladresse eintragen.")
        .input("port", "VNC-Port", Kind::Number)
        .input(
            "gatewayId",
            "Tunnel-Gateway",
            Kind::Choice(gateways),
        )
        .input(
            "credentialId",
            "VNC-Passwort",
            Kind::Choice(credentials),
        )
        .starts_section("Anmeldung")
        .hint("Klassisches VNC verwendet höchstens acht Latin-1-Zeichen.")
        .args(json!({"id":server["id"]}));
        self.form = Some(form);
    }
    pub(super) fn open_vnc(&mut self, server: &Value) {
        self.resume_for_server(Section::Vnc, server);
        self.enter_remote(Section::Vnc);
        if !self.session_workspace() && !server["vnc"].is_object() && self.can_edit() {
            self.vnc_form(server);
        }
    }

    pub(super) fn vnc_view(&mut self, ui: &mut egui::Ui, server: &Value) {
        if self.session_workspace() {
            self.vnc_draft.clear();
            self.session_header(ui, server, true);
            if self.session_workspace() {
                self.vnc_desktop(ui);
            }
            return;
        }
        let profile = &server["vnc"];
        self.vnc_draft.bind(server);
        design::surface(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            design::section_heading(ui, design::Icon::Monitor, "VNC Viewer");
            if profile.is_object() {
                Self::vnc_target(ui, profile);
            }
            if ui.add_enabled(
                self.can_edit(),
                egui::Button::new((design::Icon::Edit.atom(15.0), "Verbindung einrichten")),
            ).clicked() {
                self.vnc_form(server);
            }
            if s(profile, "credentialId").is_empty() {
                let secret = ui.add(
                    egui::TextEdit::singleline(&mut *self.vnc_draft.password)
                        .password(true)
                        .hint_text("VNC-Passwort (falls erforderlich)")
                        .desired_width(ui.available_width().min(360.0)),
                );
                forms::clear_secret_history(&secret);
            }
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled_ui(
                        server["archived"] != true && (profile.is_object() || self.can_edit()) && !self.busy.contains("vnc-open"),
                        |ui| design::primary_icon(ui, design::Icon::Monitor, "VNC verbinden"),
                    )
                    .inner
                    .clicked()
                {
                    if profile.is_object() {
                        self.call(
                            "vnc-open",
                            json!({"id":server["id"],"parallel":true,"password":self.vnc_draft.password.as_str()}),
                        );
                        self.vnc_draft.password.zeroize();
                    } else {
                        self.vnc_form(server);
                    }
                }
                if self.busy.contains("vnc-open") {
                    ui.spinner();
                    ui.label("Verbindet …");
                    if ui.add_enabled(!self.busy.contains("remote-close"), egui::Button::new("Abbrechen")).clicked() {
                        self.disconnect_remote(Section::Vnc);
                    }
                }
            });
            if self.vnc_connected {
                ui.label("Der neue Desktop öffnet sich in einem eigenen Tab.");
            }
        });
    }

    fn vnc_desktop(&mut self, ui: &mut egui::Ui) {
        if let Some(image) = self.vnc_pending.take() {
            self.vnc_texture = Some(ui.ctx().load_texture(
                "vnc-desktop",
                image,
                egui::TextureOptions::LINEAR,
            ));
        }
        if let Some(texture) = &self.vnc_texture {
            if self.has_dialog() || self.commands.open || egui::Popup::is_any_open(ui.ctx()) {
                self.vnc_input.desktop_region(ui, texture, false, 0, false, true);
            } else {
                self.vnc_input.desktop(ui, texture, true);
            }
        } else {
            ui.spinner();
            ui.label("Desktop wird geladen …");
        }
    }
    pub(super) fn overview(&mut self, ui: &mut egui::Ui, server: &Value) {
        let compact = ui.spacing().interact_size.y <= 28.0;
        let wide = ui.available_width() >= 740.0;
        let mut pending: Vec<_> = server["reminders"].as_array().into_iter().flatten()
            .filter(|r| r["done"] != true)
            .collect();
        pending.sort_by(|a, b| maintenance::reminder_order(a, b));

        ui.add_space(if compact { 4.0 } else { 10.0 });
        ui.scope(|ui| {
            let frame = design::surface(ui).inner_margin(if compact || !wide { 16 } else { 20 });
            ui.spacing_mut().item_spacing.y = if compact { 12.0 } else { 18.0 };
            if wide {
                design::paired_surfaces(ui, frame, 0.5, |left, right| {
                    self.server_properties(left, server);
                    self.overview_access(right, server);
                });
            } else {
                frame.show(ui, |ui| self.server_properties(ui, server));
                frame.show(ui, |ui| self.overview_access(ui, server));
            }
            if wide && !pending.is_empty() {
                design::paired_surfaces(ui, frame, 0.5, |left, right| {
                    self.overview_documentation(left, server);
                    self.overview_reminders(right, &pending);
                });
            } else {
                frame.show(ui, |ui| self.overview_documentation(ui, server));
                if !pending.is_empty() {
                    frame.show(ui, |ui| self.overview_reminders(ui, &pending));
                }
            }
        });
    }

    fn overview_section(ui: &mut egui::Ui, icon: design::Icon, title: &str) {
        ui.set_width(ui.available_width());
        let compact = ui.spacing().interact_size.y <= 28.0;
        ui.spacing_mut().item_spacing = egui::vec2(8.0, if compact { 6.0 } else { 9.0 });
        design::section_heading(ui, icon, title);
        ui.spacing_mut().interact_size.y = if compact { 21.0 } else { 24.0 };
    }

    fn server_properties(&self, ui: &mut egui::Ui, server: &Value) {
        let services = server["services"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        let port = server["port"].as_u64().map(|port| port.to_string());
        let fields = [
            ("Host", server["host"].as_str(), true),
            ("Port", port.as_deref(), true),
            ("Benutzer", server["user"].as_str(), true),
            ("Sammlung", server["project"].as_str(), false),
            ("Verantwortlich", server["owner"].as_str(), false),
            ("Rolle", server["role"].as_str(), false),
            ("Betriebssystem", server["os"].as_str(), false),
            ("Netzwerk / VPN", server["network"].as_str(), false),
            ("Dienste", Some(services.as_str()), false),
        ];
        Self::overview_section(ui, design::Icon::Server, "Serverdaten");
        if let Some(purpose) = server["purpose"].as_str().filter(|s| !s.is_empty()) {
            ui.add(egui::Label::new(purpose).wrap());
            ui.separator();
        }
        let label_width = (ui.available_width() * 0.32).clamp(110.0, 144.0);
        let value_width = (ui.available_width() - label_width - 12.0).max(1.0);
        egui::Grid::new(("facts", &self.selected))
            .num_columns(2)
            .min_col_width(label_width.min(value_width))
            .max_col_width(value_width)
            .min_row_height(ui.spacing().interact_size.y)
            .striped(false)
            .spacing(egui::vec2(12.0, ui.spacing().item_spacing.y))
            .show(ui, |ui| {
                for (label, value, technical) in fields {
                    if let Some(value) = value.filter(|v| !v.is_empty()) {
                        ui.weak(label);
                        let text = if technical {
                            RichText::new(value).monospace()
                        } else {
                            RichText::new(value).text_style(egui::TextStyle::Button)
                        };
                        ui.add(egui::Label::new(text).wrap().selectable(true));
                        ui.end_row();
                    }
                }
            });
    }

    fn overview_access(&mut self, ui: &mut egui::Ui, server: &Value) {
        Self::overview_section(ui, design::Icon::Key, "Zugänge");
        if server["protocol"] == "SSH" {
            self.ssh_details(ui, server, false);
            ui.separator();
        } else if server["protocol"] == "RDP" {
            let label = if self.snapshot["rdpAvailable"] != true {
                "Remotedesktop · externer Client"
            } else if s(&server["rdp"], "credentialId").is_empty() {
                "RDP im Tab · manuelle Anmeldung"
            } else {
                "RDP im Tab · automatische Anmeldung"
            };
            ui.label(label);
            if ui.link("RDP-Profil und Gateway").clicked() {
                self.section = Section::Connections;
            }
        } else if let Some(protocol) = server["protocol"].as_str().filter(|s| !s.is_empty()) {
            ui.label(format!("Dokumentierter Zugang über {protocol}"));
        } else {
            ui.weak("Kein Zugangsprotokoll eingetragen.");
        }
        let credentials: Vec<_> = self.snapshot["credentials"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|entry| entry["serverId"] == server["id"])
            .collect();
        let label = match credentials.len() {
            0 => "Keine gespeicherten Zugänge".to_owned(),
            1 => "1 gespeicherter Zugang".to_owned(),
            count => format!("{count} gespeicherte Zugänge"),
        };
        let palette = design::Palette::new(ui.visuals().dark_mode);
        if ui.link(RichText::new(&label).font(design::bold(14.0)).color(palette.accent))
            .on_hover_text("Zugänge dieses Servers öffnen")
            .clicked()
        {
            self.search.credentials.clear();
            self.credential_kind.clear();
            self.section = Section::Credentials;
        }
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.spacing_mut().button_padding = egui::vec2(3.0, 2.0);
        for credential in credentials.into_iter().take(3) {
            let name = s(credential, "name");
            let account = s(credential, "username");
            let (icon, kind) = match credential["kind"].as_str() {
                Some("api-key") => (design::Icon::Key, "API-Schlüssel"),
                Some("token") => (design::Icon::Key, "Token"),
                _ => (design::Icon::Lock, "Passwort"),
            };
            let description = if account.is_empty() {
                format!("{name} · {kind}")
            } else {
                format!("{name} · {kind} · {account}")
            };
            let row = egui::Button::new((icon.atom(15.0), name.as_str()))
                .right_text(RichText::new(&account).monospace().color(palette.secondary))
                .frame_when_inactive(false)
                .truncate();
            if ui.add_sized([ui.available_width(), ui.spacing().interact_size.y], row)
                .accessible_name(format!("Zugang öffnen, {description}"))
                .on_hover_text(description)
                .clicked()
            {
                self.search.credentials.clear();
                self.credential_kind.clear();
                self.vault_selection.credential = s(credential, "id");
                self.section = Section::Credentials;
            }
        }
    }

    fn overview_documentation(&mut self, ui: &mut egui::Ui, server: &Value) {
        Self::overview_section(ui, design::Icon::File, "Dokumentation");
        if let Some(note) = documentation_ui::latest_note(server) {
            ui.horizontal_wrapped(|ui| {
                let accent = design::Palette::new(ui.visuals().dark_mode).accent;
                if ui.link(RichText::new(s(note, "title")).font(design::bold(15.0)).color(accent))
                    .on_hover_text("Notiz in der Dokumentation öffnen").clicked()
                {
                    self.documents.open_from_overview(server, Some(note));
                    self.section = Section::Notes;
                }
                let date = note["date"].as_str().unwrap_or_default();
                if !date.is_empty() {
                    let color = design::Palette::new(ui.visuals().dark_mode).secondary;
                    if ui.available_width() >= 112.0 {
                        design::icon(ui, design::Icon::Calendar, 14.0, color);
                    }
                    ui.label(RichText::new(maintenance::display_date(date)).small().color(color));
                }
            });
            let text = note["text"].as_str().unwrap_or_default();
            let preview = documentation_ui::excerpt(text);
            if !preview.is_empty() {
                if preview.len() == text.len() {
                    ui.label(preview);
                } else {
                    ui.label(format!("{preview}…"));
                }
            }
        } else {
            let archived = server["notes"].as_array().is_some_and(|notes| !notes.is_empty());
            if archived {
                ui.weak("Alle Notizen dieses Servers sind archiviert.");
            } else if !self.can_edit() {
                ui.weak("Noch keine Dokumentation zu diesem Server.");
            }
            if archived && ui.link("Notizarchiv öffnen").clicked() {
                self.documents.open_from_overview(server, None);
                self.section = Section::Notes;
            }
            if self.can_edit() && ui.link(if archived { "Notiz hinzufügen" } else { "Erste Notiz hinzufügen" }).clicked() {
                self.note_form(Value::Null);
            }
        }
    }

    fn overview_reminders(&mut self, ui: &mut egui::Ui, pending: &[&Value]) {
        Self::overview_section(ui, design::Icon::Calendar, "Offene Termine");
        let today = self.status["today"].as_str().unwrap_or_default();
        for r in pending.iter().copied().take(3) {
            ui.horizontal_wrapped(|ui| {
                use maintenance::DueGroup;
                let group = DueGroup::of(r, today);
                if group == DueGroup::Overdue {
                    ui.colored_label(ui.visuals().warn_fg_color, group.label());
                } else if group == DueGroup::Today {
                    ui.strong(group.label());
                }
                ui.weak(maintenance::display_date(r["due"].as_str().unwrap_or_default()));
                ui.label(RichText::new(s(r, "title")).text_style(egui::TextStyle::Button));
                if let Some(owner) = r["owner"].as_str().filter(|s| !s.is_empty()) {
                    ui.weak(format!("Verantwortlich: {owner}"));
                }
            });
        }
        if ui.link("Wartung öffnen").clicked() {
            self.section = "Wartung".into();
        }
    }

    fn ssh_details(&mut self, ui: &mut egui::Ui, server: &Value, detailed: bool) {
        let key = self.snapshot["keys"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|key| key["id"] == server["keyId"]);
        let active = server["archived"] != true;
        if let Some(key) = key {
            ui.horizontal_wrapped(|ui| {
                if ui.link(s(key, "name")).clicked() {
                    self.section = Section::Keys;
                }
                let private = self.snapshot["privateKeyIds"]
                    .as_array()
                    .is_some_and(|ids| ids.contains(&key["id"]));
                ui.weak(if key["archived"] == true {
                    "Schlüssel archiviert"
                } else if private {
                    "Privater SSH-Schlüssel"
                } else {
                    "Nur öffentlicher Schlüssel"
                });
            });
            if detailed {
                ui.add(egui::Label::new(RichText::new(s(key, "fingerprint")).monospace()).selectable(true).wrap());
            }
        } else {
            ui.label("Noch kein SSH-Schlüssel zugeordnet.");
        }
        let pin = self.snapshot["hostPins"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|pin| pin["host"] == server["host"] && pin["port"] == server["port"]);
        if let Some(pin) = pin {
            ui.horizontal_wrapped(|ui| {
                let color = design::Palette::new(ui.visuals().dark_mode).secondary;
                design::icon(ui, design::Icon::Shield, 16.0, color);
                ui.label(RichText::new("Hostschlüssel bestätigt").small().color(color));
            });
            if detailed {
                ui.add(egui::Label::new(RichText::new(s(pin, "fingerprint")).monospace()).selectable(true).wrap());
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                let warning = ui.visuals().warn_fg_color;
                design::icon(ui, design::Icon::Shield, 16.0, warning);
                ui.label(RichText::new("Hostschlüssel noch nicht bestätigt").small().color(warning));
            });
        }
        if detailed {
            ui.horizontal_wrapped(|ui| {
                if active && ui.button("SSH-Terminal öffnen").clicked() {
                    self.start_ssh(server);
                }
                if ui.add_enabled(active && !self.busy.contains("host-scan"), egui::Button::new("Hostschlüssel prüfen")).clicked() {
                    self.call("host-scan", json!({"id":server["id"]}));
                }
                let ready = active && ssh_step(&self.snapshot, server) == SshStep::Connect;
                if ui.add_enabled(ready && !self.busy.contains("ssh-test"), egui::Button::new("SSH-Anmeldung testen"))
                    .on_disabled_hover_text("Für den Test werden ein SSH-Benutzer, ein privater Schlüssel und ein bestätigter Hostschlüssel benötigt.")
                    .clicked() {
                    self.call("ssh-test", json!({"id":server["id"]}));
                }
                if ui.add_enabled(self.can_edit(), egui::Button::new("Schlüssel zuordnen")).clicked() {
                    self.form = Some(forms::server(server.clone(), &self.snapshot));
                }
            });
        }
    }

}

#[cfg(test)]
mod workflow_tests {
    use super::*;

    #[test]
    fn addresses_keep_ipv6_and_port_unambiguous() {
        for host in ["2001:db8::8", "[2001:db8::8]"] {
            assert_eq!(endpoint(&json!({"host":host,"user":"ops","port":2200})), "ops@[2001:db8::8]:2200");
        }
        assert_eq!(endpoint(&json!({"host":"server.local","port":22})), "server.local:22");
    }

    #[test]
    fn vnc_password_only_survives_on_original_target_and_profile() {
        let mut draft = VncDraft::default();
        let mut server = json!({"id":"a","vnc":{"host":"first","port":5900}});
        draft.bind(&server);
        draft.password.push_str("test");
        draft.bind(&server);
        assert_eq!(draft.password.as_str(), "test");
        server["id"] = json!("b");
        draft.bind(&server);
        assert!(draft.password.is_empty());
        draft.password.push_str("other");
        server["vnc"]["port"] = json!(5901);
        draft.bind(&server);
        assert!(draft.password.is_empty());
    }

    #[test]
    fn first_connection_walks_the_actual_prerequisites() {
        let mut server = json!({"id":"x","host":"example.test","port":22,"keyId":"key"});
        let mut snapshot = json!({});
        assert_eq!(ssh_step(&snapshot, &server), SshStep::User);
        server["user"] = json!("deploy");
        assert_eq!(ssh_step(&snapshot, &server), SshStep::Key);
        snapshot["privateKeyIds"] = json!(["key"]);
        snapshot["keys"] = json!([{"id":"key"}]);
        assert_eq!(ssh_step(&snapshot, &server), SshStep::Host);
        snapshot["hostPins"] = json!([{"host":"example.test","port":22}]);
        assert_eq!(ssh_step(&snapshot, &server), SshStep::Connect);
    }

    #[test]
    fn earliest_open_reminder_precedes_later_and_completed_ones() {
        let mut reminders = [json!({"due":"2027-02-01"}), json!({"done":true,"due":"2021-01-01"}),
            json!({"due":"2026-12-01"}), json!({"due":"2027-04-01"}), json!({"due":"2026-01-01"})];
        reminders.sort_by(maintenance::reminder_order);
        assert_eq!(reminders[0]["due"], "2026-01-01");
        assert_eq!(reminders.last().unwrap()["done"], true);
    }
}
