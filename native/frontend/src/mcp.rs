//! MCP grants are issued locally. Only the result of a decision from our own
//! backend can request a session or select a credential in this window.
use super::*;

fn grant_form(title: &str, method: &str, args: Value, notice: &str) -> Form {
    let mut form = Form::new(title, method)
        .args(args)
        .field("label", "KI-Client", "Codex", Kind::Text)
        .field("minutes", "Gültigkeit in Minuten (1–60)", 15, Kind::Number);
    form.notice = Some(notice.to_owned());
    form
}

fn connection_form(server: &Value, protocol: &str) -> Form {
    grant_form(
        &format!("{protocol}-Sitzung per MCP anfragen"),
        "grant",
        json!({"serverId":server["id"], "scopes":["connect"], "protocol":protocol}),
        &format!(
            "Jeden Start für „{}“ bestätigst du einzeln. Die Sitzung öffnet sich in der App. Der KI-Client erhält weder Zugangsdaten noch Zugriff auf die Sitzung.",
            s(server, "name")
        ),
    )
}

fn vault_form() -> Form {
    grant_form(
        "Passwortmanager per MCP freigeben",
        "grant-catalog",
        json!({"scope":"vault"}),
        "Der KI-Client darf das Öffnen, Anlegen und Ändern von Zugängen anfragen. Du bestätigst jeden Vorgang in der App. Lass neue Passwörter lokal erzeugen, damit auch der KI-Client sie nicht kennt.",
    )
}

fn supports(server: &Value, protocol: &str) -> bool {
    match protocol {
        "VNC" => server["vnc"].is_object(),
        "SSH" | "RDP" => server["protocol"] == protocol,
        _ => false,
    }
}

fn approved_server<'a>(snapshot: &'a Value, action: &Value) -> Option<&'a Value> {
    let id = action["serverId"].as_str().filter(|id| !id.is_empty())?;
    let protocol = action["protocol"].as_str()?;
    action["mcpBinding"].as_str().filter(|b| !b.is_empty())?;
    snapshot["servers"].as_array()?.iter().find(|server| {
        server["id"] == id
            && server["archived"] != true
            && server["host"] == action["host"]
            && server["port"] == action["port"]
            && supports(server, protocol)
    })
}

impl App {
    pub(super) fn grant_catalog(&mut self) {
        self.form = Some(grant_form(
            "Bestandsverwaltung per MCP freigeben",
            "grant-catalog",
            json!({}),
            "Der KI-Client kann Änderungen an Servern, öffentlichen Schlüsseln und Notizen vorschlagen. Nur du siehst die Vorschau und bestätigst jeden Import.",
        ));
    }

    pub(super) fn mcp_workspace_grants(&mut self, ui: &mut egui::Ui) {
        ui.label("Du prüfst jede Änderung in der App. Zum Bearbeiten kannst du die ID beim Eintrag kopieren. Prüfe vor dem Teilen, ob eine importierte ID vertrauliche Angaben enthält.");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Bestandsverwaltung per MCP freigeben").clicked() {
                self.grant_catalog();
            }
            if ui.button("Passwortmanager per MCP freigeben").clicked() {
                self.form = Some(vault_form());
            }
        });
        ui.weak("Für SSH, RDP oder VNC öffne die KI-Freigaben des jeweiligen Servers.");
    }

    pub(super) fn mcp_id_button(&mut self, ui: &mut egui::Ui, entry: &Value) {
        if ui
            .add(egui::Button::new("ID für MCP kopieren").frame_when_inactive(false))
            .on_hover_text(s(entry, "id"))
            .clicked()
        {
            self.copy_text(s(entry, "id"), false);
        }
    }

    pub(super) fn mcp_server_grants(&mut self, ui: &mut egui::Ui, server: &Value) {
        if server["archived"] == true {
            ui.weak("Für archivierte Server sind keine neuen Freigaben möglich.");
            return;
        }
        ui.label("Du bestätigst jede Anfrage zum Öffnen einer Sitzung hier in der App.");
        ui.horizontal_wrapped(|ui| {
            for protocol in ["SSH", "RDP", "VNC"] {
                if !supports(server, protocol) {
                    continue;
                }
                let unavailable = match protocol {
                    "RDP" if self.snapshot["rdpAvailable"] != true => {
                        Some("Für RDP über MCP wird das integrierte FreeRDP-Modul benötigt.")
                    }
                    "SSH" if workspace_ui::ssh_step(&self.snapshot, server) != workspace_ui::SshStep::Connect => {
                        Some("Zuerst SSH-Benutzer, Schlüssel und Hostbestätigung einrichten.")
                    }
                    _ => None,
                };
                let button = egui::Button::new(format!("{protocol}-Sitzung freigeben"));
                if ui.add_enabled(unavailable.is_none(), button)
                    .on_disabled_hover_text(unavailable.unwrap_or_default())
                    .clicked()
                {
                    self.form = Some(connection_form(server, protocol));
                }
            }
            self.mcp_id_button(ui, server);
        });
        if !server["vnc"].is_object() {
            ui.weak("Für VNC zuerst unter Verbindungen ein Profil einrichten.");
        }
        if server["protocol"] == "SSH" && ui.button("SSH-Befehle separat freigeben").clicked() {
            self.form = Some(grant_form(
                "SSH-Befehle freigeben",
                "grant",
                json!({"serverId":server["id"]}),
                "Diagnose und Git-Status laufen ohne Rückfrage auf dem Zielserver. Weitere Befehle bestätigst du einzeln. MCP meldet den Status ohne Befehlsausgabe.",
            ).field(
                "scope",
                "Umfang",
                "diagnostics",
                Kind::Choice(vec![
                    ("diagnostics".into(), "Diagnose".into()),
                    ("git".into(), "Diagnose und Git-Status".into()),
                    ("write".into(), "Zusätzlich Befehle mit Einzelbestätigung".into()),
                ]),
            ));
        }
    }

    pub(super) fn approved_mcp_action(&mut self, action: &Value) -> Result<(), &'static str> {
        let Some(kind) = action["action"].as_str() else {
            return Ok(());
        };
        if !self.unlocked || self.teams.switching || self.teams.context_invalid {
            return Err("Arbeitsbereich gewechselt oder gesperrt. Bitte erneut anfragen.");
        }
        let stale = "Eintrag geändert oder nicht verfügbar. Bitte erneut anfragen.";
        match kind {
            "vault" => {
                let id = action["credentialId"]
                    .as_str()
                    .filter(|id| !id.is_empty())
                    .ok_or(stale)?;
                let credential = self.snapshot["credentials"]
                    .as_array()
                    .and_then(|entries| entries.iter().find(|entry| entry["id"] == id))
                    .ok_or(stale)?;
                // Select the row only. Never invoke reveal, copy, TOTP or URL actions.
                self.select_credential(id.to_owned(), s(credential, "name"));
            }
            "connect" => {
                let server = approved_server(&self.snapshot, action).ok_or(stale)?.clone();
                if self.form.is_some() {
                    return Err("Bitte zuerst den offenen Dialog schließen und die Sitzung erneut anfragen.");
                }
                let id = s(&server, "id");
                let binding = &action["mcpBinding"];
                if action["protocol"] == "RDP" {
                    self.open_rdp_with_binding(&server, Some(binding));
                } else {
                    let ssh = action["protocol"] == "SSH";
                    let (section, method) = if ssh {
                        (Section::Ssh, "ssh-open")
                    } else {
                        (Section::Vnc, "vnc-open")
                    };
                    if self.busy.contains(method) {
                        return Err("Eine Verbindung wird bereits aufgebaut. Bitte später erneut anfragen.");
                    }
                    self.resume_for_server(section, &server);
                    self.enter_remote(section);
                    self.selected = id;
                    let connected = if ssh {
                        self.ssh_connected && self.ssh_server == self.selected
                    } else {
                        self.vnc_connected && self.vnc_server == self.selected
                    };
                    if !connected {
                        self.call(
                            method,
                            json!({"id":server["id"],"parallel":true,"mcpBinding":binding}),
                        );
                    }
                }
            }
            _ => return Err(stale),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grants_are_separate_and_do_not_send_entry_contents() {
        let server = json!({"id":"s","name":"private","host":"private.test","user":"private"});
        for protocol in ["SSH", "RDP", "VNC"] {
            let args = connection_form(&server, protocol).payload().unwrap();
            assert_eq!(args, json!({
                "serverId":"s", "scopes":["connect"], "protocol":protocol,
                "label":"Codex", "minutes":15
            }));
        }
        assert_eq!(
            vault_form().payload().unwrap(),
            json!({"scope":"vault","label":"Codex","minutes":15})
        );
    }

    #[test]
    fn local_launch_requires_a_current_matching_profile_and_binding() {
        let mut snapshot = json!({"servers":[
            {"id":"s","protocol":"SSH","host":"h","port":22,"vnc":{"host":"v"}}
        ]});
        let mut action = json!({
            "serverId":"s","protocol":"SSH","host":"h","port":22,"mcpBinding":"binding"
        });
        assert!(approved_server(&snapshot, &action).is_some());
        for (field, value) in [
            ("serverId", json!("other")),
            ("host", json!("other")),
            ("port", json!(23)),
            ("protocol", json!("RDP")),
            ("protocol", json!("unknown")),
            ("mcpBinding", json!("")),
        ] {
            let mut changed = action.clone();
            changed[field] = value;
            assert!(approved_server(&snapshot, &changed).is_none());
        }
        action["protocol"] = json!("VNC");
        assert!(approved_server(&snapshot, &action).is_some());
        snapshot["servers"][0]["vnc"] = Value::Null;
        assert!(approved_server(&snapshot, &action).is_none());
        snapshot["servers"][0]["protocol"] = json!("RDP");
        action["protocol"] = json!("RDP");
        assert!(approved_server(&snapshot, &action).is_some());
        snapshot["servers"][0]["archived"] = json!(true);
        assert!(approved_server(&snapshot, &action).is_none());
    }
}
