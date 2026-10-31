use super::*;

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
        let server = self.server();
        if server.is_null() {
            ui.add_space(70.0);
            ui.heading(if list(&self.snapshot, "servers").is_empty() {
                "Dein erster Server"
            } else {
                "Server auswählen"
            });
            ui.label("Füge einen Server hinzu. Schlüssel, Zugänge und Dokumentation ordnest du ihm anschließend zu.");
            ui.add_space(12.0);
            if ui
                .add_enabled_ui(self.can_edit(), |ui| {
                    design::primary(ui, "Server hinzufügen")
                })
                .inner
                .clicked()
            {
                self.add_server();
            }
            return;
        }
        ui.heading(s(&server, "name"));
        ui.monospace(format!(
            "{}{}:{}",
            if s(&server, "user").is_empty() {
                String::new()
            } else {
                format!("{}@", s(&server, "user"))
            },
            s(&server, "host"),
            server["port"]
        ));
        ui.horizontal_wrapped(|ui| {
            let active = server["archived"] != true;
            if ui
                .add_enabled_ui(active && s(&server, "protocol") == "SSH", |ui| {
                    design::primary(ui, "SSH verbinden")
                })
                .inner
                .clicked()
            {
                self.start_ssh(&server);
            }
            if ui
                .add_enabled(active, egui::Button::new("VNC öffnen"))
                .clicked()
            {
                self.section = Section::Vnc;
                if !server["vnc"].is_object() {
                    self.vnc_form(&server);
                }
            }
            if self.ssh_connected && self.ssh_server == s(&server, "id") {
                ui.small("SSH verbunden");
            }
            if self.vnc_connected && self.vnc_server == s(&server, "id") {
                ui.small("VNC verbunden");
            }
        });
        ui.horizontal_wrapped(|ui|{
            if ui.button(if server["favorite"]==true{
                "Favorisiert"
            }else{
                "Favorit"
            }).clicked(){
                self.call("favorite",json!({
                    "id":self.selected
                }));

            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                ui.menu_button("Mehr",|ui|{
                    if ui.button("Server verschlüsselt exportieren").clicked(){
                        self.export_server(&server);
                        ui.close();

                    }
                    if ui.button(if server["archived"]==true{
                        "Wiederherstellen"
                    }else{
                        "Archivieren"
                    }).clicked(){
                        let mut f=Form::new("Serverarchiv ändern","archive-server").confirm("Dokumentation und Zugänge bleiben erhalten. KI-Freigaben werden widerrufen.");
                        f.args=json!({
                            "id":self.selected
                        });
                        self.form=Some(f);
                        ui.close();

                    }
                    if ui.button("Als Vorlage speichern").clicked(){
                        let mut f=Form::new("Vorlage speichern","save-template").field("name","Name",s(&server,"name"),Kind::Text);
                        f.args=json!({
                            "id":self.selected
                        });
                        self.form=Some(f);
                        ui.close();

                    }
                });
                let edit=ui.add_enabled(self.can_edit(),egui::Button::new("Bearbeiten"));
                team_ui::track(ui,"server-edit",&edit);
                if edit.clicked(){
                    self.form=Some(forms::server(server.clone(),&self.snapshot));

                }
            });

        });

        if !s(&server, "purpose").is_empty() {
            ui.label(s(&server, "purpose"));
        }
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            for section in [
                "Übersicht",
                "Verbindungen",
                "Zugänge",
                "Schlüssel",
                "Dokumentation",
            ] {
                if design::tab(
                    ui,
                    self.section == section
                        || section == "Verbindungen"
                            && matches!(self.section, Section::Ssh | Section::Vnc),
                    section,
                )
                .clicked()
                {
                    self.section = section.into();
                }
            }
            let secondary = ["Git", "Wartung", "KI-Freigaben", "Verlauf"];
            let label = if secondary.contains(&self.section.as_str()) {
                self.section.as_str()
            } else {
                "Weitere Bereiche"
            };
            ui.menu_button(label.to_owned(), |ui| {
                for section in secondary {
                    if ui
                        .selectable_label(self.section == section, section)
                        .clicked()
                    {
                        self.section = section.into();
                        ui.close();
                    }
                }
            });
        });
        ui.separator();
        ui.add_space(12.0);
        match self.section.as_str() {
            "Übersicht" => self.overview(ui, &server),
            "Verbindungen" => self.connections(ui, &server),
            "SSH-Konsole" => self.ssh_console(ui, &server),
            "VNC Viewer" => self.vnc_view(ui, &server),
            "Schlüssel" => self.keys(ui, server),
            "Zugänge" => {
                self.connection(ui, &server);
                ui.separator();
                self.credentials(ui, &s(&server, "id"));
            }
            "Dokumentation" => self.notes(ui, &server),
            "Git" => self.git(ui, &server),
            "KI-Freigaben" => self.ai(ui, server),
            "Wartung" => self.reminders(ui, server),
            "Verlauf" => {
                for h in list(&server, "history").iter().rev() {
                    ui.horizontal_wrapped(|ui| {
                        ui.weak(s(h, "date"));
                        ui.label(s(h, "text"));
                    });
                }
            }
            _ => {}
        }
    }
    pub(super) fn start_ssh(&mut self, server: &Value) {
        self.section = Section::Ssh;
        if !self.ssh_connected || self.ssh_server != s(server, "id") {
            self.call("ssh-open", json!({"id":server["id"]}));
        }
    }
    pub(super) fn disconnect_remote(&mut self, section: Section) -> bool {
        let kind = match section {
            Section::Ssh => "ssh",
            Section::Vnc => "vnc",
            _ => return false,
        };
        if self.busy.contains("remote-close") {
            return false;
        }
        self.call("remote-close", json!({"kind":kind}));
        match section {
            Section::Ssh => {
                self.ssh_connected = false;
                self.ssh_session.clear();
                self.terminal = terminal::Terminal::default();
                self.ssh_pending.zeroize();
            }
            Section::Vnc => {
                self.vnc_connected = false;
                self.vnc_session.clear();
                self.vnc_texture = None;
                self.vnc_pending = None;
                self.vnc_input = json!({});
                self.vnc_keys.clear();
                self.vnc_modifiers = 0;
            }
            _ => unreachable!(),
        }
        true
    }
    pub(super) fn ssh_console(&mut self, ui: &mut egui::Ui, server: &Value) {
        let here = self.ssh_connected && self.ssh_server == s(server, "id");
        ui.horizontal_wrapped(|ui| {
            ui.heading("SSH-Terminal");
            if ui
                .add_enabled(
                    !here && !self.busy.contains("ssh-open"),
                    egui::Button::new("Verbinden"),
                )
                .clicked()
            {
                self.start_ssh(server);
            }
            if ui
                .add_enabled(
                    (here || self.busy.contains("ssh-open")) && !self.busy.contains("remote-close"),
                    egui::Button::new("Trennen / Abbrechen"),
                )
                .clicked()
            {
                self.disconnect_remote(Section::Ssh);
            }
            if ui.button("Zugang einrichten").clicked() {
                self.section = Section::Connections;
            }
            ui.label(if here { "Verbunden" } else { "Nicht verbunden" });
        });
        if self.ssh_connected && !here {
            ui.label("Die aktive Sitzung gehört zu einem anderen Server. Verbinden ersetzt sie.");
        }
        if self.ssh_server == s(server, "id") && !self.ssh_session.is_empty() {
            let actions = self.terminal.ui(ui, here);
            self.ssh_pending.extend(actions.input);
            if let Some((columns, rows)) = actions.resized {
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
        } else {
            #[cfg(feature = "ui-test")]
            if std::env::var("ITOP_UI_VIEW").unwrap_or_default() == "ssh" {
                ui.label("Darstellungsprüfung mit künstlicher Sitzung; keine Verbindung.");
                self.terminal.ui(ui, false);
            }
            ui.label("Verbinden öffnet eine interaktive Shell. vim und htop laufen direkt in dieser Arbeitsfläche.");
        }
    }
    pub(super) fn connections(&mut self, ui: &mut egui::Ui, server: &Value) {
        ui.heading("Verbindungen einrichten");
        self.connection(ui, server);
        ui.add_space(16.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button("SSH-Terminal öffnen").clicked() {
                self.start_ssh(server);
            }
            if ui.button("VNC öffnen").clicked() {
                self.section = Section::Vnc;
            }
            if ui.button("VNC-Profil bearbeiten").clicked() {
                self.vnc_form(server);
            }
        });
        let profile = &server["vnc"];
        if profile.is_object() {
            ui.label(format!(
                "VNC: {}:{} · {}",
                s(profile, "host"),
                profile["port"],
                if s(profile, "transport") == "ssh" {
                    "SSH-Tunnel"
                } else {
                    "Direkt"
                }
            ));
        } else {
            ui.label("Für VNC ein Ziel, einen direkten Zugang oder SSH-Gateway und optional ein gespeichertes Passwort wählen.");
        }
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
                .filter(|c| c["serverId"] == server["id"] && s(c, "kind") == "password")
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
        let mut form = Form::from_entity(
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
            "VNC-Zieladresse (aus Sicht des Gateways)",
            Kind::Text,
        )
        .input("port", "VNC-Port", Kind::Number)
        .input(
            "gatewayId",
            "SSH-Gateway (für Tunnel)",
            Kind::Choice(gateways),
        )
        .input(
            "credentialId",
            "Gespeichertes VNC-Passwort",
            Kind::Choice(credentials),
        )
        .args(json!({"id":server["id"]}));
        form.notice=Some("Derselbe Server: Ziel 127.0.0.1. Anderer Gateway: interne Zieladresse eintragen. Direkte Verbindung: erreichbare Adresse eintragen. Klassisches VNC verwendet höchstens acht Latin-1-Zeichen.".into());
        self.form = Some(form);
    }
    pub(super) fn vnc_view(&mut self, ui: &mut egui::Ui, server: &Value) {
        ui.heading("VNC Viewer");
        ui.label(format!("Remote-Desktop für {}", s(server, "host")));
        let here = self.vnc_connected && self.vnc_server == s(server, "id");
        let profile = &server["vnc"];
        ui.horizontal_wrapped(|ui| {
            if ui.button("Verbindung einrichten").clicked() {
                self.vnc_form(server);
            }
            if profile.is_object() {
                ui.label(format!(
                    "{}:{} · {}",
                    s(profile, "host"),
                    profile["port"],
                    if s(profile, "transport") == "ssh" {
                        "SSH-Tunnel"
                    } else {
                        "Direkt"
                    }
                ));
            }
        });
        if s(profile, "credentialId").is_empty() {
            ui.add(
                egui::TextEdit::singleline(&mut self.vnc_password)
                    .password(true)
                    .hint_text("VNC-Passwort (falls erforderlich)")
                    .desired_width(240.0),
            );
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !here && !self.busy.contains("vnc-open"),
                    egui::Button::new("VNC verbinden"),
                )
                .clicked()
            {
                if profile.is_object() {
                    self.call(
                        "vnc-open",
                        json!({"id":server["id"],"password":self.vnc_password}),
                    );
                    self.vnc_password.zeroize();
                } else {
                    self.vnc_form(server);
                }
            }
            if ui
                .add_enabled(
                    (here || self.busy.contains("vnc-open")) && !self.busy.contains("remote-close"),
                    egui::Button::new("Trennen / Abbrechen"),
                )
                .clicked()
            {
                self.disconnect_remote(Section::Vnc);
            }
            ui.label(if here { "Verbunden" } else { "Nicht verbunden" });
        });
        if self.vnc_connected && !here {
            ui.label(
                "Die aktive VNC-Sitzung gehört zu einem anderen Server. Verbinden ersetzt sie.",
            );
        }
        if let Some(image) = self.vnc_pending.take() {
            self.vnc_texture = Some(ui.ctx().load_texture(
                "vnc-desktop",
                image,
                egui::TextureOptions::LINEAR,
            ));
        }
        if here {
            ui.label("Verbunden. Bild anklicken, um Maus und Tastatur zu bedienen.");
            if let Some(texture) = &self.vnc_texture {
                let size = egui::vec2(self.vnc_size[0] as f32, self.vnc_size[1] as f32);
                let height =
                    (ui.ctx().content_rect().bottom() - ui.cursor().top() - 70.0).max(100.0);
                let display = size
                    * (ui.available_width() / size.x)
                        .min(height / size.y)
                        .min(1.0);
                let response = ui.add(
                    egui::Image::new(texture)
                        .fit_to_exact_size(display)
                        .sense(egui::Sense::click_and_drag()),
                );
                #[cfg(feature = "ui-test")]
                if std::env::var_os("ITOP_UI_LIVE_CONFIG").is_some() {
                    response.scroll_to_me(Some(egui::Align::Max));
                }
                if response.clicked() {
                    response.request_focus();
                }
                let mut args = json!({});
                if response.hovered() || response.dragged() || response.has_focus() {
                    if let Some(pos) = ui.input(|i| i.pointer.hover_pos()) {
                        let x = ((pos.x - response.rect.left()) / display.x * size.x) as i32;
                        let y = ((pos.y - response.rect.top()) / display.y * size.y) as i32;
                        let buttons = ui.input(|i| {
                            (if i.pointer.primary_down() { 1 } else { 0 })
                                | (if i.pointer.middle_down() { 2 } else { 0 })
                                | (if i.pointer.secondary_down() { 4 } else { 0 })
                        });
                        args = json!({"x":x, "y":y, "buttons":buttons});
                        let scroll: f32 = ui.input(|i| {
                            i.events
                                .iter()
                                .filter_map(|event| match event {
                                    egui::Event::MouseWheel { delta, .. } => Some(delta.y),
                                    _ => None,
                                })
                                .sum()
                        });
                        if response.hovered() && scroll.abs() > 0.0 {
                            args["scroll"] = json!(if scroll > 0.0 { 1 } else { -1 });
                        }
                    }
                }
                if response.has_focus() {
                    ui.memory_mut(|memory| {
                        memory.set_focus_lock_filter(
                            response.id,
                            egui::EventFilter {
                                tab: true,
                                horizontal_arrows: true,
                                vertical_arrows: true,
                                escape: true,
                            },
                        )
                    });
                    let mut keys = Vec::new();
                    let modifiers = ui.input(|i| i.modifiers);
                    let mask = (if modifiers.shift { 1 } else { 0 })
                        | (if modifiers.ctrl { 2 } else { 0 })
                        | (if modifiers.alt { 4 } else { 0 })
                        | (if modifiers.mac_cmd { 8 } else { 0 });
                    for (bit, code) in [(1, 0xffe1u32), (2, 0xffe3), (4, 0xffe9), (8, 0xffeb)] {
                        if (mask & bit) != (self.vnc_modifiers & bit) {
                            keys.push(json!({"code":code, "down":mask & bit != 0}));
                        }
                    }
                    self.vnc_modifiers = mask;
                    for event in ui.input(|i| i.events.clone()) {
                        match event {
                            egui::Event::Text(text) | egui::Event::Paste(text) => {
                                for ch in text.chars() {
                                    let code = if ch as u32 <= 255 {
                                        ch as u32
                                    } else {
                                        0x01000000 | ch as u32
                                    };
                                    keys.push(json!({"code":code,"down":true}));
                                    keys.push(json!({"code":code,"down":false}));
                                }
                            }
                            egui::Event::Key {
                                key,
                                pressed,
                                modifiers,
                                ..
                            } => {
                                let code = vnc_key(key).or_else(|| {
                                    let name = key.name();
                                    if (modifiers.ctrl || modifiers.alt || modifiers.mac_cmd)
                                        && name.len() == 1
                                    {
                                        Some(name.as_bytes()[0].to_ascii_lowercase() as u32)
                                    } else {
                                        None
                                    }
                                });
                                if let Some(code) = code {
                                    keys.push(json!({"code":code,"down":pressed}));
                                }
                            }
                            _ => {}
                        }
                    }
                    if !keys.is_empty() {
                        args["keys"] = json!(keys);
                    }
                }
                if !response.has_focus() && self.vnc_modifiers != 0 {
                    for (bit, code) in [(1, 0xffe1u32), (2, 0xffe3), (4, 0xffe9), (8, 0xffeb)] {
                        if self.vnc_modifiers & bit != 0 {
                            self.vnc_keys.push(json!({"code":code,"down":false}));
                        }
                    }
                    self.vnc_modifiers = 0;
                }
                if let Some(keys) = args.get("keys").and_then(Value::as_array) {
                    if self.vnc_keys.len() + keys.len() <= 256 {
                        self.vnc_keys.extend(keys.iter().cloned());
                    }
                }
                if args.get("x").is_some() {
                    args.as_object_mut().unwrap().remove("keys");
                    self.vnc_input = args;
                }
            } else {
                ui.spinner();
                ui.label("Desktop wird geladen …");
            }
        } else {
            ui.label("Nicht verbunden. VNC muss auf dem Zielserver erreichbar sein.");
        }
    }
    pub(super) fn overview(&mut self, ui: &mut egui::Ui, server: &Value) {
        if ui.available_width() >= 820.0 {
            ui.columns(2, |columns| {
                design::surface(&columns[0]).show(&mut columns[0], |ui| {
                    ui.set_min_width(ui.available_width());
                    self.overview_access(ui, server);
                });
                design::surface(&columns[1]).show(&mut columns[1], |ui| {
                    ui.set_min_width(ui.available_width());
                    self.overview_documentation(ui, server);
                });
            });
        } else {
            design::surface(ui).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                self.overview_access(ui, server);
            });
            ui.add_space(16.0);
            design::surface(ui).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                self.overview_documentation(ui, server);
            });
        }
        ui.add_space(20.0);
        egui::CollapsingHeader::new("Serverdaten").show(ui, |ui| {
            egui::Grid::new("facts")
                .num_columns(2)
                .spacing(egui::vec2(24.0, 12.0))
                .show(ui, |ui| {
                    for (key, label) in [
                        ("host", "Adresse"),
                        ("user", "Benutzer"),
                        ("os", "Betriebssystem"),
                        ("role", "Rolle"),
                        ("environment", "Umgebung"),
                        ("project", "Sammlung"),
                        ("owner", "Verantwortlich"),
                    ] {
                        ui.weak(label);
                        ui.label(if s(server, key).is_empty() {
                            "Nicht angegeben".into()
                        } else {
                            s(server, key)
                        });
                        ui.end_row();
                    }
                });
        });
    }
    fn overview_access(&mut self, ui: &mut egui::Ui, server: &Value) {
        ui.label(RichText::new("Zugang und Zuordnungen").size(20.0).strong());
        ui.add_space(8.0);
        let key = list(&self.snapshot, "keys")
            .into_iter()
            .find(|key| key["id"] == server["keyId"]);
        if let Some(key) = key {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .link(format!("SSH-Schlüssel: {}", s(&key, "name")))
                    .clicked()
                {
                    self.section = Section::Keys;
                }
                ui.weak(if key["archived"] == true {
                    "Archiviert"
                } else if list(&self.snapshot, "privateKeyIds").contains(&key["id"]) {
                    "Privater Schlüssel vorhanden"
                } else {
                    "Privaten Schlüssel noch importieren"
                });
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.label("Noch kein SSH-Schlüssel zugeordnet.");
                if ui.link("Schlüssel auswählen").clicked() {
                    self.form = Some(forms::server(server.clone(), &self.snapshot));
                }
            });
        }
        let pinned = list(&self.snapshot, "hostPins")
            .iter()
            .any(|pin| pin["host"] == server["host"] && pin["port"] == server["port"]);
        ui.horizontal_wrapped(|ui| {
            ui.label(if pinned {
                "Hostschlüssel bestätigt"
            } else {
                "Hostschlüssel noch nicht bestätigt"
            });
            if !pinned && ui.link("Prüfen").clicked() {
                self.call("host-scan", json!({"id":server["id"]}));
            }
        });
        let credentials = list(&self.snapshot, "credentials")
            .into_iter()
            .filter(|c| c["serverId"] == server["id"])
            .collect::<Vec<_>>();
        ui.horizontal_wrapped(|ui| {
            if ui
                .link(format!("{} gespeicherte Zugänge", credentials.len()))
                .clicked()
            {
                self.section = Section::Credentials;
            }
            for credential in credentials.iter().take(3) {
                ui.label(format!(
                    "{} ({})",
                    s(credential, "name"),
                    s(credential, "username")
                ));
            }
        });
    }
    fn overview_documentation(&mut self, ui: &mut egui::Ui, server: &Value) {
        let notes = list(server, "notes");
        if let Some(note) = notes.iter().rev().find(|n| n["archived"] != true) {
            ui.horizontal(|ui| {
                ui.strong("Letzte Notiz");
                if ui.link("Dokumentation öffnen").clicked() {
                    self.section = "Dokumentation".into();
                }
            });
            ui.label(RichText::new(s(note, "title")).strong());
            ui.label(s(note, "text").chars().take(600).collect::<String>());
            ui.weak(s(note, "date"));
        } else {
            ui.weak("Noch keine Dokumentation zu diesem Server.");
            if ui.button("Erste Notiz hinzufügen").clicked() {
                self.note_form(Value::Null);
            }
        }
        let pending = list(server, "reminders")
            .into_iter()
            .filter(|v| v["done"] != true)
            .collect::<Vec<_>>();
        if !pending.is_empty() {
            ui.add_space(20.0);
            ui.strong("Offene Termine");
            for r in pending.iter().take(3) {
                ui.label(format!("{}  —  {}", s(r, "due"), s(r, "title")));
            }
            if ui.link("Wartung öffnen").clicked() {
                self.section = "Wartung".into();
            }
        }
    }
    pub(super) fn connection(&mut self, ui: &mut egui::Ui, server: &Value) {
        egui::Frame::group(ui.style()).inner_margin(18.0).show(ui,|ui|{
            ui.strong("Zugang");
            ui.horizontal_wrapped(|ui|{
                ui.label(RichText::new(format!("{}{}:{}",if s(server,"user").is_empty(){
                    String::new()
                }else{
                    format!("{}@",s(server,"user"))
                },s(server,"host"),server["port"])).monospace().size(19.0));
                ui.weak(s(server,"protocol"));

            });
            let key=list(&self.snapshot,"keys").into_iter().find(|k|s(k,"id")==s(server,"keyId"));
            if let Some(key)=key{
                ui.label(format!("Schlüssel: {}{}",s(&key,"name"),if key["archived"]==true{
                    " (archiviert)"
                }else{
                    ""
                }));
                ui.weak(s(&key,"fingerprint"));

            }else{
                ui.weak("Noch kein SSH-Schlüssel zugeordnet.");

            }
            if !s(server,"network").is_empty(){
                ui.label(s(server,"network"));

            }let pin=list(&self.snapshot,"hostPins").into_iter().find(|p|s(p,"host")==s(server,"host")&&p["port"]==server["port"]);
            if let Some(pin)=pin{
                ui.label("Hostschlüssel bestätigt");
                ui.weak(s(&pin,"fingerprint"));

            }else{
                ui.weak("Hostschlüssel noch nicht bestätigt.");

            }
            ui.small("Dokumentierter Zugang. Eine erfolgreiche Prüfung bestätigt die Verbindung nur zum Prüfzeitpunkt.");
            if s(server,"protocol")=="SSH"{
                ui.horizontal_wrapped(|ui|{
                    if ui.button("Hostschlüssel prüfen").clicked(){
                        self.call("host-scan",json!({
                            "id":self.selected
                        }));

                    }
                    if ui.button("SSH-Anmeldung testen").clicked(){
                        self.call("ssh-test",json!({
                            "id":self.selected
                        }));

                    }
                    if ui.button("Schlüssel zuordnen").clicked(){
                        self.form=Some(forms::server(server.clone(),&self.snapshot));

                    }
                });

            }
        });
    }
}
