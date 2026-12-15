use super::*;
use design::Icon;

#[derive(Clone)]
pub(super) struct ServerDrag(pub String, pub u64);

pub(super) fn environment_color(env: &str, palette: &design::Palette) -> egui::Color32 {
    match search::normalize(env).trim() {
        "prod" | "produktion" | "production" | "produktiv" | "live" => palette.danger,
        "staging" | "abnahme" | "qa" | "preprod" | "test" => palette.warning,
        "entwicklung" | "dev" | "development" | "labor" | "lab" => palette.accent,
        _ => palette.secondary,
    }
}

impl App {
    pub(super) fn connect_entry(&mut self, id: &str, requested: &str) {
        let Some(server) = self.snapshot["servers"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|v| v["id"] == id && v["archived"] != true)
            .cloned()
        else {
            return;
        };
        self.selected = id.into();
        self.section = Section::Overview;
        let protocol = if requested.is_empty() {
            s(&server, "protocol")
        } else {
            requested.into()
        };
        match protocol.as_str() {
            "RDP" if server["protocol"] == "RDP" => self.open_rdp(&server),
            "SSH" if server["protocol"] == "SSH" => self.start_ssh(&server),
            "VNC" => {
                self.open_vnc(&server);
                if !self.session_workspace() && !s(&server["vnc"], "credentialId").is_empty() {
                    self.call("vnc-open", json!({"id":id, "parallel":true}));
                }
            }
            _ => self.section = Section::Connections,
        }
    }

    pub(super) fn server_context(&mut self, response: &egui::Response, entry: &server_list::Entry) {
        response.context_menu(|ui| {
            let Some(server) = self.snapshot["servers"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|v| v["id"] == entry.id)
                .cloned()
            else {
                return;
            };
            ui.set_max_width(320.0);
            ui.add(egui::Label::new(RichText::new(&entry.name).strong()).truncate());
            ui.separator();
            if !entry.archived {
                let protocol = s(&server, "protocol");
                if matches!(protocol.as_str(), "SSH" | "RDP")
                    && ui.button(format!("{protocol} verbinden")).clicked()
                {
                    self.connect_entry(&entry.id, &protocol);
                    ui.close();
                }
                if ui.button("VNC öffnen").clicked() {
                    self.connect_entry(&entry.id, "VNC");
                    ui.close();
                }
            }
            for (section, title) in [
                (Section::Connections, "Verbindungen"),
                (Section::Credentials, "Zugänge"),
                (Section::Notes, "Dokumentation"),
                (Section::Maintenance, "Wartung"),
            ] {
                if ui.button(title).clicked() {
                    self.selected.clone_from(&entry.id);
                    self.section = section;
                    ui.close();
                }
            }
            if ui.button("Adresse kopieren").clicked() {
                self.copy_text(workspace_ui::endpoint(&server), false);
                ui.close();
            }
            if self.can_edit() {
                ui.separator();
                if ui
                    .button(if entry.favorite {
                        "Aus Favoriten entfernen"
                    } else {
                        "Zu Favoriten hinzufügen"
                    })
                    .clicked()
                {
                    self.call("favorite", json!({"id":entry.id}));
                    ui.close();
                }
                if ui.button("Server bearbeiten …").clicked() {
                    self.form = Some(forms::server(server, &self.snapshot));
                    ui.close();
                }
            }
        });
    }

    pub(super) fn folder_drop(&mut self, ui: &mut egui::Ui, target: &egui::Response, group: &str) {
        if !self.can_edit() || self.archived {
            return;
        }
        if target.dnd_hover_payload::<ServerDrag>().is_some() {
            ui.painter().rect_stroke(
                target.rect,
                5,
                (1.5, design::Palette::new(self.dark).accent),
                egui::StrokeKind::Inside,
            );
        }
        if let Some(payload) = target.dnd_release_payload::<ServerDrag>()
            && payload.1 == self.epoch
            && let Some(server) = self.snapshot["servers"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|v| v["id"] == payload.0 && v["project"] != group && v["archived"] != true)
        {
            let mut moved = server.clone();
            moved["project"] = json!(group);
            let name = s(server, "name");
            let destination = collection_ui::group_label(group);
            self.form = Some(Form::new("Server verschieben", "save-server")
                .confirm(&format!("„{name}“ nach „{destination}“ verschieben? Die Zuordnung zum Kunden ändert sich."))
                .args(json!({"server":moved})));
        }
    }

    pub(super) fn recent_panel(&mut self, ui: &mut egui::Ui) {
        let rows: Vec<_> = self.snapshot["recent"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|visit| {
                let server = self.snapshot["servers"]
                    .as_array()?
                    .iter()
                    .find(|v| v["id"] == visit["id"] && v["archived"] != true)?;
                let protocol = s(visit, "protocol");
                if visit["protocol"] != server["protocol"]
                    && (protocol != "VNC" || !server["vnc"].is_object())
                {
                    return None;
                }
                Some((
                    s(server, "id"),
                    s(server, "name"),
                    s(server, "host"),
                    protocol,
                ))
            })
            .collect();
        if rows.is_empty() {
            return;
        }
        ui.add_space(10.0);
        design::surface(ui).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.strong("Zuletzt verbunden");
                if ui.small_button("Verlauf leeren").clicked() {
                    self.call("clear-recent", json!({}));
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (id, name, host, protocol) in rows {
                    let icon = if protocol == "SSH" {
                        Icon::Terminal
                    } else {
                        Icon::Monitor
                    };
                    if ui
                        .button((icon.atom(16.), format!("{name} · {protocol}")))
                        .on_hover_text(host)
                        .clicked()
                    {
                        self.connect_entry(&id, &protocol);
                    }
                }
            });
        });
    }

    pub(super) fn gateways_page(&mut self, ui: &mut egui::Ui) {
        ui.set_max_width(980.0);
        ui.horizontal_wrapped(|ui| {
            design::title_icon(ui, Icon::Server, 44.);
            ui.heading("Gateways");
            if self.can_edit() && design::primary_icon(ui, Icon::Plus, "RD-Gateway").clicked() {
                self.form = Some(forms::server(json!({"protocol":"HTTPS","role":"RD-Gateway","project":"Meine Server","port":443,"environment":"Unbekannt","services":[]}), &self.snapshot));
            }
        });
        ui.add(
            egui::Label::new("Konten und Ziele unter „Verbindungen“ am Server zuordnen.").wrap(),
        );
        ui.add_space(10.);
        let can_edit = self.can_edit();
        let servers = self.snapshot["servers"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut open = None;
        for (title, rd) in [("RD-Gateways", true), ("SSH-Gateways für VNC", false)] {
            design::surface(ui).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.strong(title);
                let mut count = 0;
                for g in servers.iter().filter(|g| {
                    g["archived"] != true
                        && if rd {
                            rdp_tabs::gateway(g)
                        } else {
                            g["protocol"] == "SSH"
                        }
                }) {
                    let users: Vec<_> = servers
                        .iter()
                        .filter(|v| {
                            v["archived"] != true
                                && if rd {
                                    v["rdp"]["gatewayId"] == g["id"]
                                } else {
                                    v["vnc"]["transport"] == "ssh"
                                        && (v["vnc"]["gatewayId"] == g["id"]
                                            || (s(&v["vnc"], "gatewayId").is_empty()
                                                && v["id"] == g["id"]))
                                }
                        })
                        .collect();
                    if !rd && users.is_empty() {
                        continue;
                    }
                    count += 1;
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if ui.link(s(g, "name")).clicked() {
                            open = Some(s(g, "id"));
                        }
                        ui.monospace(workspace_ui::endpoint(g));
                        ui.weak(if users.len() == 1 {
                            "1 Ziel".into()
                        } else {
                            format!("{} Ziele", users.len())
                        });
                        if can_edit && ui.small_button("Bearbeiten").clicked() {
                            self.form = Some(forms::server(g.clone(), &self.snapshot));
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        for target in users {
                            if ui.button(s(target, "name")).clicked() {
                                open = Some(s(target, "id"));
                            }
                        }
                    });
                }
                if count == 0 {
                    ui.weak("Noch keine Gateways eingerichtet.");
                }
            });
            ui.add_space(10.);
        }
        if let Some(id) = open {
            self.open_directory_server(id, false, Section::Connections);
        }
    }
}
