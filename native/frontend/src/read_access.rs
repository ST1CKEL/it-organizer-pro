use super::*;
use std::collections::BTreeMap;

const SCOPES: [(&str, &str); 6] = [
    ("search", "Serversuche nach Kunde und Name"),
    ("maintenance", "Offene Wartungstermine"),
    ("certificates", "Dokumentierte Zertifikatsabläufe"),
    ("compare", "Server vergleichen"),
    ("documentation", "Dokumentation entwerfen"),
    ("logs", "Zugriffsprotokoll mit Einzelbestätigung"),
];

pub(super) fn label(key: &str) -> Option<&'static str> {
    SCOPES.iter().find(|(id, _)| *id == key).map(|(_, text)| *text)
}

pub(super) fn bind_scopes(args: &mut Value) {
    let mut scopes = vec![];
    for (key, _) in SCOPES {
        if args.as_object_mut().unwrap().remove(key) == Some(Value::Bool(true)) {
            scopes.push(key);
        }
    }
    args["scopes"] = json!(scopes);
}

fn read_form(project: Option<&str>, servers: &[&Value]) -> Form {
    let ids: Vec<_> = servers.iter().map(|server| s(server, "id")).collect();
    let (target, args) = if let Some(project) = project {
        (
            format!("Kunde {project} · {} aktive Server", ids.len()),
            json!({"project":project,"serverIds":ids}),
        )
    } else {
        (
            format!("Server {}", s(servers[0], "name")),
            json!({"serverId":ids[0],"serverIds":ids}),
        )
    };
    let mut form = Form::new("Leserechte für KI freigeben", "grant-read")
        .args(args)
        .field("label", "KI-Client", "Codex", Kind::Text)
        .field("minutes", "Gültigkeit in Minuten (1–60)", 15, Kind::Number);
    for (key, title) in SCOPES {
        if key != "compare" || ids.len() >= 2 {
            form = form.field(key, title, key == "search", Kind::Bool);
        }
    }
    form = form
        .field("confirmEach", "Jede Antwort vor der Weitergabe prüfen", true, Kind::Bool)
        .confirm("Nur die gewählten Daten an diesen KI-Client freigeben. Bereits gelesene Daten können nicht zurückgerufen werden.");
    form.notice = Some(format!(
        "{target}\nDie Auswahl gilt für die aktuellen Server. Sichtbar sind je nach Recht Namen und Kennungen, Kunde, Protokoll, Port, System, Rolle, Umgebung und Termindaten. Logs enthalten nur Zeitpunkt, Aktion und Ergebnis. Sie benötigen immer eine Einzelbestätigung."
    ));
    form
}

impl App {
    pub(super) fn read_access_controls(&mut self, ui: &mut egui::Ui, server: &Value) {
        ui.strong("Nur lesen");
        ui.weak("Ohne SSH-Verbindung, Befehle, Notizen oder Zugangsdaten.");
        if server.is_null() {
            let mut customers = BTreeMap::<String, Vec<&Value>>::new();
            for entry in self.snapshot["servers"].as_array().into_iter().flatten() {
                if entry["archived"] != true {
                    customers.entry(s(entry, "project")).or_default().push(entry);
                }
            }
            if customers.is_empty() {
                ui.weak("Für Leserechte zuerst einen Server anlegen.");
            } else {
                ui.menu_button("Kunde oder Sammlung auswählen", |ui| {
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        for (project, servers) in customers {
                            if ui.button(format!("{project} · {}", servers.len())).clicked() {
                                self.form = Some(read_form(Some(&project), &servers));
                                ui.close();
                            }
                        }
                    });
                });
                ui.weak("Für einen einzelnen Server die KI-Freigaben in dessen Ansicht öffnen.");
            }
        } else if server["archived"] != true && ui.button("Leserechte für diesen Server").clicked() {
            self.form = Some(read_form(None, &[server]));
        }
        ui.separator();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_form_freezes_targets_and_requires_confirmation() {
        let a = json!({"id":"a","name":"Server A"});
        let b = json!({"id":"b","name":"Server B"});
        let mut single = read_form(None, &[&a]).payload().unwrap();
        assert_eq!(single["serverId"], "a");
        assert_eq!(single["serverIds"], json!(["a"]));
        assert!(single.get("compare").is_none());
        bind_scopes(&mut single);
        assert_eq!(single["scopes"], json!(["search"]));
        assert_eq!(single["confirmEach"], true);
        assert_eq!(single["confirmed"], false);
        let mut group = read_form(Some("Kunde"), &[&a, &b]).payload().unwrap();
        assert_eq!(group["project"], "Kunde");
        assert_eq!(group["serverIds"], json!(["a", "b"]));
        group["compare"] = json!(true);
        bind_scopes(&mut group);
        assert_eq!(group["scopes"], json!(["search", "compare"]));
    }
}
