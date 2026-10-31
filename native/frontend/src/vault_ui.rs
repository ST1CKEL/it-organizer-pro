use super::*;

impl App {
    pub(super) fn keys(&mut self, ui: &mut egui::Ui, server: Value) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("SSH-Schlüssel");
            if ui.button("Importieren").clicked() {
                self.import_key();
            }
            if ui.button("Ed25519 erzeugen").clicked() {
                let mut f = Form::new("SSH-Schlüssel erzeugen", "generate-key").field(
                    "name",
                    "Name",
                    "",
                    Kind::Text,
                );
                f.args =
                    json!({"serverId":if server.is_null(){String::new()}else{s(&server,"id")}});
                self.form = Some(f);
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.search.keys)
                .hint_text("Schlüsselname oder Fingerprint suchen"),
        );
        let keyids = list(&self.snapshot, "privateKeyIds");
        let keys = list(&self.snapshot, "keys");
        let query = search::Query::new(&self.search.keys);
        for key in keys {
            if !query.fields(
                &key,
                &["name", "fingerprint", "purpose", "type", "publicKey"],
            ) {
                continue;
            }
            if !server.is_null()
                && s(&server, "keyId") != s(&key, "id")
                && !list(&server, "repositories")
                    .iter()
                    .any(|r| s(r, "keyId") == s(&key, "id"))
            {
                continue;
            }
            ui.push_id(s(&key,"id"),|ui|{
                ui.add_space(12.0);
                ui.separator();
                ui.strong(format!("{}{}",s(&key,"name"),if key["archived"]==true{
                    " · Archiv"
                }else{
                    ""
                }));
                ui.monospace(s(&key,"fingerprint"));
                ui.weak(if keyids.contains(&key["id"]){
                    "Privater Schlüssel im verschlüsselten Tresor"
                }else if s(&key,"publicKey").is_empty(){
                    "Nur übernommene Metadaten – Schlüsseldatei noch importieren"
                }else{
                    "Öffentlicher Schlüssel"
                });
                for server in list(&self.snapshot,"servers") {
                    let mut uses=Vec::new();
                    if server["keyId"]==key["id"]{uses.push((String::new(),"SSH-Zugang".to_owned()));}
                    for repo in list(&server,"repositories"){if repo["keyId"]==key["id"]{uses.push((s(&repo,"id"),format!("Git: {}",s(&repo,"name"))));}}
                    for (repository_id,label) in uses {ui.horizontal_wrapped(|ui| {
                        if ui.link(format!("{} / {}",s(&server,"name"),label)).clicked(){self.selected=s(&server,"id");self.section=Section::Keys;}
                        if ui.small_button("Zuordnung lösen").clicked(){self.form=Some(Form::new("Schlüsselzuordnung lösen","assign-key").confirm("Diese Zuordnung lösen; der Schlüssel bleibt im Tresor.").args(json!({"keyId":key["id"],"serverId":server["id"],"repositoryId":repository_id,"remove":true})));}
                    });}
                }
                if ui.add_enabled(key["archived"]!=true,egui::Button::new("Server / Git zuordnen")).clicked(){self.assign_key_form(&key);}
                ui.horizontal_wrapped(|ui|{
                    if ui.button("Bearbeiten").clicked(){
                        let f=Form::new("Schlüssel bearbeiten","save-key").field("name","Name",s(&key,"name"),Kind::Text).field("purpose","Zweck",s(&key,"purpose"),Kind::Text);
                        self.form=Some(f.args(json!({
                            "id":key["id"]
                        })));

                    }
                    if ui.button("Öffentlich exportieren").clicked(){
                        if let Some(path)=rfd::FileDialog::new().set_file_name(format!("{}.pub",s(&key,"name"))).save_file(){
                            self.call("export-public",json!({
                                "id":key["id"],"path":path.to_string_lossy()
                            }));

                        }
                    }
                    if ui.button("Schlüsselpaket exportieren").clicked(){
                        self.file_form("Schlüsselpaket exportieren","export-key",true,"itkey",json!({
                            "id":key["id"],"private":true
                        }));

                    }
                    if ui.add_enabled(keyids.contains(&key["id"]), egui::Button::new("Privaten Schlüssel exportieren")).clicked() {
                        self.file_form("Privaten Schlüssel exportieren", "export-private-key", true, "key", json!({"id":key["id"]}));
                        if let Some(form) = &mut self.form {  form.notice = Some("Passphrasengeschützte OpenSSH-Datei für SSH-Clients. Für ältere PEM-Formate stattdessen Schlüsselpaket exportieren wählen.".into()); }
                    }
                    ui.menu_button("Mehr",|ui|{
                        if ui.button("Archivstatus ändern").clicked(){
                            self.call("archive-key",json!({
                                "id":key["id"]
                            }));
                            ui.close();

                        }
                        if ui.button("Rotieren").clicked(){
                            let mut f=Form::new("Schlüssel rotieren","rotate-key").field("name","Neuer Schlüsselname",format!("{}-neu",s(&key,"name")),Kind::Text).confirm("Alle lokalen Zuordnungen auf den neuen Schlüssel ändern. Den öffentlichen Schlüssel muss ich selbst auf den Zielsystemen hinterlegen.");
                            f.args=json!({
                                "id":key["id"]
                            });
                            self.form=Some(f);
                            ui.close();

                        }
                        if ui.button("Lokal entfernen").clicked(){
                            let mut f=Form::new("Schlüssel entfernen","delete-key").confirm("Schlüsselmaterial und lokale Zuordnungen entfernen. Das widerruft keinen Zugang auf dem Zielserver.");
                            f.args=json!({
                                "id":key["id"]
                            });
                            self.form=Some(f);
                            ui.close();

                        }
                    });

                });

            });
        }
    }
    pub(super) fn copy_text(&mut self, mut text: String, secret: bool) {
        if let Some(clipboard) = &mut self.clipboard {
            match clipboard.set_text(text.clone()) {
                Ok(()) => {
                    if secret {
                        self.clipboard_owner = Some((
                            Sha256::digest(text.as_bytes()).into(),
                            Instant::now() + Duration::from_secs(30),
                        ));
                    }
                    self.message = if secret {
                        "Geheimnis für 30 Sekunden kopiert."
                    } else {
                        "Kopiert."
                    }
                    .into();
                }
                Err(error) => self.error = format!("Zwischenablage: {error}"),
            }
        } else {
            self.error = "Zwischenablage ist nicht verfügbar.".into();
        }
        text.zeroize();
    }
    pub(super) fn credentials(&mut self, ui: &mut egui::Ui, server_id: &str) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Passwortmanager");
            if ui.button("+ Zugang hinzufügen").clicked() {
                self.credential_form(json!({"serverId":server_id,"kind":"password"}));
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.search.credentials)
                .hint_text("Bezeichnung, Konto, Server oder Repository suchen")
                .desired_width(f32::INFINITY),
        );
        let servers = list(&self.snapshot, "servers");
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("credential-kind")
                .selected_text(match self.credential_kind.as_str() {
                    "password" => "Passwörter",
                    "token" => "Tokens",
                    "api-key" => "API-Schlüssel",
                    _ => "Alle Arten",
                })
                .show_ui(ui, |ui| {
                    for (value, label) in [
                        ("", "Alle Arten"),
                        ("password", "Passwörter"),
                        ("token", "Tokens"),
                        ("api-key", "API-Schlüssel"),
                    ] {
                        ui.selectable_value(&mut self.credential_kind, value.into(), label);
                    }
                });
            if server_id.is_empty() {
                let label = servers
                    .iter()
                    .find(|s| s["id"] == self.credential_server)
                    .map(|v| s(v, "name"))
                    .unwrap_or_else(|| {
                        if self.credential_server == "unassigned" {
                            "Ohne Serverzuordnung".into()
                        } else {
                            "Alle Server".into()
                        }
                    });
                egui::ComboBox::from_id_salt("credential-server")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.credential_server,
                            String::new(),
                            "Alle Server",
                        );
                        ui.selectable_value(
                            &mut self.credential_server,
                            "unassigned".into(),
                            "Ohne Serverzuordnung",
                        );
                        for server in &servers {
                            ui.selectable_value(
                                &mut self.credential_server,
                                s(server, "id"),
                                s(server, "name"),
                            );
                        }
                    });
            }
            if ui.small_button("Filter zurücksetzen").clicked() {
                self.search.credentials.clear();
                self.credential_kind.clear();
                self.credential_server.clear();
            }
        });
        let query = search::Query::new(&self.search.credentials);
        let mut entries = list(&self.snapshot, "credentials");
        entries.sort_by(|a, b| navigation::natural_cmp(&s(a, "name"), &s(b, "name")));
        let mut visible = 0;
        for c in entries {
            let server = servers.iter().find(|v| v["id"] == c["serverId"]);
            let repository = server
                .and_then(|v| v["repositories"].as_array())
                .and_then(|v| v.iter().find(|v| v["id"] == c["repositoryId"]));
            let label = format!(
                "{} {} {} {} {}",
                s(&c, "name"),
                s(&c, "username"),
                s(&c, "url"),
                server.map(|v| s(v, "name")).unwrap_or_default(),
                repository.map(|v| s(v, "name")).unwrap_or_default()
            );
            if !query.matches(&label)
                || !server_id.is_empty() && s(&c, "serverId") != server_id
                || !self.credential_kind.is_empty() && s(&c, "kind") != self.credential_kind
                || server_id.is_empty()
                    && !self.credential_server.is_empty()
                    && if self.credential_server == "unassigned" {
                        server.is_some()
                    } else {
                        s(&c, "serverId") != self.credential_server
                    }
            {
                continue;
            }
            visible += 1;
            ui.push_id(s(&c, "id"), |ui| {
                ui.separator();
                ui.strong(s(&c, "name"));
                ui.horizontal_wrapped(|ui| {
                    ui.label(match s(&c, "kind").as_str() {
                        "token" => "Token",
                        "api-key" => "API-Schlüssel",
                        _ => "Passwort",
                    });
                    ui.monospace(s(&c, "username"));
                    if let Some(server) = server {
                        if ui.link(s(server, "name")).clicked() {
                            self.selected = s(server, "id");
                            self.section = Section::Credentials;
                        }
                    } else {
                        ui.weak("Ohne Serverzuordnung");
                    }
                    if let Some(repo) = repository {
                        ui.label(format!("Git: {}", s(repo, "name")));
                    }
                });
                if !s(&c, "url").is_empty() {
                    ui.weak(s(&c, "url"));
                }
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            !s(&c, "username").is_empty(),
                            egui::Button::new("Konto kopieren"),
                        )
                        .clicked()
                    {
                        self.copy_text(s(&c, "username"), false);
                    }
                    let ready = !self.busy.contains("reveal-credential");
                    if ui
                        .add_enabled(ready, egui::Button::new("Geheimnis kopieren"))
                        .clicked()
                    {
                        self.copy_requested = true;
                        self.call("reveal-credential", json!({"id":c["id"]}));
                    }
                    if ui
                        .add_enabled(ready, egui::Button::new("Anzeigen"))
                        .clicked()
                    {
                        self.copy_requested = false;
                        self.call("reveal-credential", json!({"id":c["id"]}));
                    }
                    if ui.button("Bearbeiten").clicked() {
                        self.credential_form(c.clone());
                    }
                    ui.menu_button("Mehr", |ui| {
                        if ui.button("Löschen").clicked() {
                            self.form = Some(
                                Form::new("Zugang löschen", "delete-credential")
                                    .confirm("Diesen Zugang aus dem lokalen Tresor löschen.")
                                    .args(json!({"id":c["id"]})),
                            );
                            ui.close();
                        }
                    });
                });
            });
        }
        if visible == 0 {
            ui.add_space(16.0);
            ui.label("Keine passenden Zugänge. Filter zurücksetzen oder einen Zugang hinzufügen.");
        }
    }
    pub(super) fn assign_key_form(&mut self, key: &Value) {
        self.form = Some(
            Form::new("SSH-Schlüssel zuordnen", "assign-key")
                .field(
                    "serverId",
                    "Server",
                    self.selected.clone(),
                    forms::options(&self.snapshot, "servers"),
                )
                .field(
                    "repositoryId",
                    "Git-Repository (optional)",
                    "",
                    forms::repository_options(&self.snapshot),
                )
                .args(json!({"keyId":key["id"]})),
        );
    }
    pub(super) fn credential_form(&mut self, c: Value) {
        let f = Form::from_entity("Zugang speichern", "save-credential", "credential", c)
            .input("name", "Bezeichnung", Kind::Text)
            .input(
                "kind",
                "Art",
                Kind::Choice(
                    [
                        ("password", "Passwort"),
                        ("token", "Token"),
                        ("api-key", "API-Schlüssel"),
                    ]
                    .map(|(a, b)| (a.into(), b.into()))
                    .into(),
                ),
            )
            .input(
                "serverId",
                "Server",
                forms::options(&self.snapshot, "servers"),
            )
            .input(
                "repositoryId",
                "Git-Repository (optional)",
                forms::repository_options(&self.snapshot),
            )
            .input("username", "Konto", Kind::Text)
            .input("url", "Dienst-URL ohne Token", Kind::Text)
            .field(
                "secret",
                "Passwort / Token (beim Bearbeiten leer lassen zum Beibehalten)",
                "",
                Kind::Password,
            );
        let mut f = f;
        f.fields.sort_by_key(|field| match field.name.as_str() {
            "name" => 0,
            "kind" => 1,
            "serverId" => 2,
            "username" => 3,
            "secret" => 4,
            "repositoryId" => 5,
            _ => 6,
        });
        for field in &mut f.fields {
            if matches!(field.name.as_str(), "repositoryId" | "url") {
                field.advanced = true;
                if !field.value.is_empty() {
                    f.advanced = true;
                }
            }
        }
        f.generator = Some(forms::Generator::default());
        self.form = Some(f);
    }
}
