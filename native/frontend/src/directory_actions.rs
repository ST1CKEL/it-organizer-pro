use super::*;
use remote_tabs::SessionLink;
use design::Icon;
use std::collections::HashMap;

#[derive(Clone)]
pub(super) struct ServerDrag(pub String, pub u64);

pub(super) fn group_sessions(tabs: Vec<SessionLink>) -> HashMap<String, Vec<SessionLink>> {
    let mut groups = HashMap::<String, Vec<SessionLink>>::new();
    for tab in tabs {
        if !tab.server.is_empty() && !tab.session.is_empty() {
            groups.entry(tab.server.clone()).or_default().push(tab);
        }
    }
    groups
}

// Keep clicks bound to the displayed sessions. If a connection ends while the
// menu is open, a connect action must never move into the old target's place.
fn session_set(id: egui::Id, links: &[SessionLink]) -> egui::Id {
    links.iter().fold(id, |id, link| {
        id.with((link.section.as_str(), &link.session))
    })
}

fn session_choices<'a>(ui: &mut egui::Ui, links: &'a [SessionLink]) -> Option<&'a SessionLink> {
    ui.set_max_width(320.);
    ui.weak("Zur Sitzung wechseln");
    let mut choice = None;
    egui::ScrollArea::vertical()
        .max_height(122.)
        .auto_shrink([true, true])
        .show(ui, |ui| {
            for link in links {
                let icon = if link.section == Section::Ssh {
                    Icon::Terminal
                } else {
                    Icon::Monitor
                };
                let button = egui::Button::new((icon.atom(16.), link.title.as_str())).truncate();
                if ui.add(button).on_hover_text(&link.title).clicked() {
                    choice = Some(link);
                    ui.close();
                }
            }
        });
    choice
}

pub(super) const SESSION_BUTTON_WIDTH: f32 = 44.;

fn session_button<'a>(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    name: &str,
    links: &'a [SessionLink],
) -> Option<&'a SessionLink> {
    let (first, rest) = links.split_first()?;
    let mut badge = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(session_set(ui.scope_id().with("session-jump"), links))
            .max_rect(rect),
    );
    badge.spacing_mut().button_padding = egui::vec2(3., 1.);
    badge.spacing_mut().item_spacing.x = 3.;
    badge.spacing_mut().interact_size = rect.size();
    let palette = design::Palette::new(ui.visuals().dark_mode);
    let inactive = &mut badge.visuals_mut().widgets.inactive;
    inactive.weak_bg_fill = palette.selected;
    inactive.fg_stroke.color = palette.accent;
    inactive.bg_stroke = egui::Stroke::NONE;
    let hint = if rest.is_empty() {
        format!("Zur offenen Sitzung wechseln\n{}", first.title)
    } else {
        format!("{} offene Sitzungen · Sitzung auswählen", links.len())
    };
    let button = egui::Button::new((Icon::Monitor.atom(16.), links.len().to_string()));
    let response = badge
        .add_sized(rect.size(), button)
        .accessible_name(format!("{name}, {hint}"))
        .on_hover_text(hint);
    if rest.is_empty() {
        return response.clicked().then_some(first);
    }
    let popup = egui::Popup::menu(&response);
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_has_popup(egui::accesskit::HasPopup::Menu);
        node.set_expanded(popup.is_open());
    });
    popup.show(|ui| session_choices(ui, links))?.inner
}

pub(super) fn environment_color(env: &str, palette: &design::Palette) -> egui::Color32 {
    match search::normalize(env).trim() {
        "prod" | "produktion" | "production" | "produktiv" | "live" => palette.danger,
        "staging" | "abnahme" | "qa" | "preprod" | "test" => palette.warning,
        "entwicklung" | "dev" | "development" | "labor" | "lab" => palette.accent,
        _ => palette.secondary,
    }
}

impl App {
    pub(super) fn directory_session_jump(
        &mut self,
        ui: &mut egui::Ui,
        row: egui::Rect,
        name: &str,
        links: &[SessionLink],
    ) {
        let rect = egui::Rect::from_center_size(
            row.right_center() - egui::vec2(SESSION_BUTTON_WIDTH * 0.5 + 8., 0.),
            egui::vec2(SESSION_BUTTON_WIDTH, (row.height() - 2.).min(28.)),
        );
        if let Some(link) = session_button(ui, rect, name, links) {
            self.focus_session(link.section, &link.session);
        }
    }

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

    pub(super) fn server_context(
        &mut self,
        response: &egui::Response,
        entry: &server_list::Entry,
        links: &[SessionLink],
    ) {
        let id = session_set(egui::Popup::default_response_id(response), links);
        egui::Popup::context_menu(response).id(id).show(|ui| {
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
                if !links.is_empty() {
                    if let Some(link) = session_choices(ui, links) {
                        self.focus_session(link.section, &link.session);
                    }
                    ui.separator();
                }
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
        self.gateway_mfa_help(ui);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_links_keep_tab_order_and_never_merge_servers_with_the_same_title() {
        let links = group_sessions(vec![
            SessionLink::fixture("a", "SSH · Test", Section::Ssh, "1"),
            SessionLink::fixture("b", "SSH · Test", Section::Ssh, "2"),
            SessionLink::fixture("a", "RDP · Test", Section::Rdp, ""),
            SessionLink::fixture("a", "VNC · Test", Section::Vnc, "3"),
        ]);
        assert_eq!(links["a"].len(), 2);
        assert_eq!(links["a"][0].session, "1");
        assert_eq!(links["a"][1].section, Section::Vnc);
        assert_eq!(links["b"].len(), 1);
        assert_eq!(links["b"][0].session, "2");
    }

    #[test]
    fn session_button_only_jumps_to_a_single_unchanged_target() {
        let ctx = egui::Context::default();
        let links = group_sessions(vec![
            SessionLink::fixture("a", "SSH · Test", Section::Ssh, "1"),
            SessionLink::fixture("a", "SSH 2 · Test", Section::Ssh, "2"),
        ]);
        let links = &links["a"];
        let rect =
            egui::Rect::from_min_size(egui::pos2(150., 12.), egui::vec2(SESSION_BUTTON_WIDTH, 26.));
        let frame = |targets: &[SessionLink], pressed: Option<bool>| {
            let mut input = egui::RawInput::default();
            if let Some(pressed) = pressed {
                input.events.push(egui::Event::PointerMoved(rect.center()));
                input.events.push(egui::Event::PointerButton {
                    pos: rect.center(),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            let mut choice = None;
            let mut output = ctx.run_ui(input, |ui| {
                choice = session_button(ui, rect, "Test", targets).map(|link| link.session.clone());
            });
            output.textures_delta.clear();
            choice
        };
        assert_eq!(frame(&[], None), None);
        frame(&links[..1], None);
        assert_eq!(frame(&links[..1], Some(true)), None);
        assert_eq!(frame(&links[..1], Some(false)).as_deref(), Some("1"));
        frame(&links[..1], Some(true));
        assert_eq!(frame(&links[1..], Some(false)), None);
        frame(links, None);
        frame(links, Some(true));
        assert_eq!(frame(links, Some(false)), None);
        assert!(egui::Popup::is_any_open(&ctx));
        assert_eq!(frame(&links[1..], None), None);
        frame(&links[1..], None);
        assert!(!egui::Popup::is_any_open(&ctx));
    }
}
