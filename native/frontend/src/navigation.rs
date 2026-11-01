use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Section {
    #[default]
    Overview,
    Connections,
    Ssh,
    Vnc,
    Credentials,
    Keys,
    Notes,
    Git,
    Ai,
    Maintenance,
    History,
    AllCredentials,
    AllKeys,
    AllMaintenance,
    AllAi,
    Templates,
    Settings,
    Workspaces,
}
impl Section {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Overview => "Übersicht",
            Self::Connections => "Verbindungen",
            Self::Ssh => "SSH-Konsole",
            Self::Vnc => "VNC Viewer",
            Self::Credentials => "Zugänge",
            Self::Keys => "Schlüssel",
            Self::Notes => "Dokumentation",
            Self::Git => "Git",
            Self::Ai => "KI-Freigaben",
            Self::Maintenance => "Wartung",
            Self::History => "Verlauf",
            Self::AllCredentials => "Alle Zugänge",
            Self::AllKeys => "Alle Schlüssel",
            Self::AllMaintenance => "Alle Termine",
            Self::AllAi => "Alle KI-Freigaben",
            Self::Templates => "Vorlagen",
            Self::Settings => "Einstellungen",
            Self::Workspaces => "Arbeitsbereiche",
        }
    }
    pub fn starts_with(self, value: &str) -> bool {
        self.as_str().starts_with(value)
    }
}
impl From<&str> for Section {
    fn from(value: &str) -> Self {
        match value {
            "Übersicht" => Self::Overview,
            "Verbindungen" => Self::Connections,
            "SSH-Konsole" => Self::Ssh,
            "VNC Viewer" => Self::Vnc,
            "Zugänge" => Self::Credentials,
            "Schlüssel" => Self::Keys,
            "Dokumentation" => Self::Notes,
            "Git" => Self::Git,
            "KI-Freigaben" => Self::Ai,
            "Wartung" => Self::Maintenance,
            "Verlauf" => Self::History,
            "Alle Zugänge" => Self::AllCredentials,
            "Alle Schlüssel" => Self::AllKeys,
            "Alle Termine" => Self::AllMaintenance,
            "Alle KI-Freigaben" => Self::AllAi,
            "Vorlagen" => Self::Templates,
            "Einstellungen" => Self::Settings,
            "Arbeitsbereiche" => Self::Workspaces,
            _ => Self::Overview,
        }
    }
}
impl PartialEq<&str> for Section {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}
impl std::fmt::Display for Section {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[derive(Default)]
pub(super) struct SearchState {
    pub servers: String,
    pub credentials: String,
    pub keys: String,
    pub notes: String,
    pub row_focus: Option<egui::Id>,
    pub last_selected: String,
    pub focus_requested: bool,
    pub list_height: f32,
    pub pending_reveal: bool,
}

impl App {
    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("sidebar-tools")
            .resizable(false)
            .show(ui, |ui| self.sidebar_tools(ui));
        self.sidebar_body(ui);
    }
    fn sidebar_body(&mut self, ui: &mut egui::Ui) {
        self.brand(ui);
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.strong("Server");
            if ui
                .add_enabled(self.can_edit(), egui::Button::new("+ Hinzufügen"))
                .clicked()
            {
                self.add_server();
            }
        });
        let search = ui.add(
            egui::TextEdit::singleline(&mut self.search.servers)
                .id(egui::Id::unique("server-search"))
                .hint_text("Server, Adresse, Dokumentation …")
                .desired_width(f32::INFINITY),
        );
        #[cfg(feature = "ui-test")]
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                egui::Id::unique("test-sidebar-search-visible"),
                ui.clip_rect().contains_rect(search.rect),
            )
        });
        if search.gained_focus() || self.search.focus_requested {
            search.request_focus();
            search.scroll_to_me(Some(egui::Align::Min));
            self.search.focus_requested = false;
        }
        let servers = list(&self.snapshot, "servers");
        let mut groups = servers.iter().map(|v| s(v, "project")).collect::<Vec<_>>();
        groups.retain(|value| !value.is_empty());
        groups.sort_by(|a, b| natural_cmp(a, b));
        groups.dedup();
        egui::ComboBox::from_id_salt("collection")
            .width(ui.available_width())
            .selected_text(if self.collection.is_empty() {
                "Alle Sammlungen"
            } else {
                &self.collection
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.collection, String::new(), "Alle Sammlungen");
                for group in groups {
                    ui.selectable_value(&mut self.collection, group.clone(), group);
                }
            });
        ui.horizontal(|ui| {
            ui.menu_button(
                if !self.environment.is_empty() || self.favorites || self.archived {
                    "Filter aktiv"
                } else {
                    "Filter"
                },
                |ui| {
                    ui.checkbox(&mut self.favorites, "Nur Favoriten");
                    ui.checkbox(&mut self.archived, "Archivierte Server");
                    ui.separator();
                    ui.strong("Umgebung");
                    ui.selectable_value(&mut self.environment, String::new(), "Alle Umgebungen");
                    let mut environments = servers
                        .iter()
                        .map(|v| s(v, "environment"))
                        .filter(|value| !value.is_empty())
                        .collect::<Vec<_>>();
                    environments.sort();
                    environments.dedup();
                    for environment in environments {
                        ui.selectable_value(
                            &mut self.environment,
                            environment.clone(),
                            environment,
                        );
                    }
                },
            );
            if ui.small_button("Zurücksetzen").clicked() {
                self.reset_server_filters();
            }
        });
        let query = search::Query::new(&self.search.servers);
        let mut visible = servers
            .iter()
            .filter(|server| {
                (server["archived"] == true) == self.archived
                    && (!self.favorites || server["favorite"] == true)
                    && (self.collection.is_empty() || s(server, "project") == self.collection)
                    && (self.environment.is_empty() || s(server, "environment") == self.environment)
                    && query.server(server)
            })
            .cloned()
            .collect::<Vec<_>>();
        visible.sort_by(|a, b| {
            natural_cmp(&s(a, "project"), &s(b, "project"))
                .then_with(|| (b["favorite"] == true).cmp(&(a["favorite"] == true)))
                .then_with(|| natural_cmp(&s(a, "name"), &s(b, "name")))
        });
        ui.small(format!("{} von {} Servern", visible.len(), servers.len()));
        let navigation_focus = search.has_focus()
            || ui.memory(|memory| {
                memory
                    .focused()
                    .is_some_and(|id| Some(id) == self.search.row_focus)
            });
        if navigation_focus && !visible.is_empty() {
            let direction = ui.input(|i| {
                if i.key_pressed(egui::Key::ArrowDown) {
                    1
                } else if i.key_pressed(egui::Key::ArrowUp) {
                    -1
                } else {
                    0
                }
            });
            if direction != 0 {
                let index = visible
                    .iter()
                    .position(|v| s(v, "id") == self.selected)
                    .map(|n| n as isize)
                    .unwrap_or(if direction > 0 {
                        -1
                    } else {
                        visible.len() as isize
                    });
                self.selected = s(
                    &visible[(index + direction).clamp(0, visible.len() as isize - 1) as usize],
                    "id",
                );
                self.section = Section::Overview;
            }
        }
        let hidden_selection = !self.selected.is_empty()
            && !self.section.starts_with("Alle ")
            && !matches!(self.section, Section::Settings | Section::Templates)
            && servers.iter().any(|server| server["id"] == self.selected)
            && !visible.iter().any(|server| server["id"] == self.selected);
        if hidden_selection {
            ui.weak("Die Auswahl liegt außerhalb der Filter.");
            if ui.small_button("Auswahl zeigen").clicked() {
                self.reset_server_filters();
                self.archived = self.server()["archived"] == true;
                self.search.last_selected.clear();
            }
        }
        let list_height = ui.available_height().max(0.0);
        let reveal_selection = self.search.last_selected != self.selected
            || (self.search.list_height - list_height).abs() > 1.0;
        self.search.list_height = list_height;
        self.search.pending_reveal |= reveal_selection;
        if ui.rect_contains_pointer(ui.available_rect_before_wrap())
            && ui.input(|i| {
                i.raw
                    .events
                    .iter()
                    .any(|event| matches!(event, egui::Event::MouseWheel { .. }))
                    || i.pointer.any_down()
            })
        {
            self.search.pending_reveal = false;
        }
        egui::ScrollArea::vertical()
            .id_salt("server-list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if visible.is_empty() {
                    ui.label(if servers.is_empty() {
                        "Hier beginnt dein Serverbestand."
                    } else {
                        "Keine Server passen zu diesen Filtern."
                    });
                }
                let mut group = String::new();
                for server in visible {
                    if group != s(&server, "project") {
                        group = s(&server, "project");
                        ui.add_space(10.0);
                        ui.strong(&group);
                    }
                    let id = s(&server, "id");
                    ui.push_id(("server-row", &id), |ui| {
                        let selected = self.selected == id
                            && !self.section.starts_with("Alle ")
                            && !matches!(self.section, Section::Settings | Section::Workspaces);
                        let label = format!(
                            "{}{}\n{}",
                            if server["favorite"] == true {
                                "★  "
                            } else {
                                ""
                            },
                            s(&server, "name"),
                            s(&server, "host")
                        );
                        let response = design::nav(
                            ui,
                            selected,
                            &label,
                            if self.preferences.density == preferences::Density::Compact {
                                44.0
                            } else {
                                52.0
                            },
                        );
                        if response.has_focus() {
                            self.search.row_focus = Some(response.id);
                        }
                        #[cfg(feature = "ui-test")]
                        if selected {
                            ui.ctx().data_mut(|data| {
                                data.insert_temp(
                                    egui::Id::unique("test-sidebar-selection-visible"),
                                    ui.clip_rect().contains_rect(response.rect),
                                )
                            });
                        }
                        if selected && self.search.pending_reveal {
                            if ui.clip_rect().contains_rect(response.rect) {
                                self.search.pending_reveal = false;
                            } else {
                                // A first layout may still clamp against an
                                // empty list's scroll range. Retry until seen.
                                response.scroll_to_me(Some(egui::Align::Center));
                            }
                        }
                        if response.clicked() {
                            self.selected = id.clone();
                            self.section = Section::Overview;
                            self.search.row_focus = Some(response.id);
                            response.request_focus();
                        }
                    });
                }
            });
        self.search.last_selected = self.selected.clone();
    }
    pub(super) fn reset_server_filters(&mut self) {
        self.search.servers.clear();
        self.collection.clear();
        self.environment.clear();
        self.favorites = false;
        self.archived = false;
    }
    fn sidebar_tools(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        for (section, label) in [
            (Section::AllCredentials, "Passwortmanager"),
            (Section::AllKeys, "SSH-Schlüssel"),
            (Section::Workspaces, "Arbeitsbereiche"),
        ] {
            if design::nav(ui, self.section == section, label, 34.0).clicked() {
                self.section = section;
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("Einstellungen").clicked() {
                self.section = Section::Settings;
            }
            ui.menu_button("Weitere", |ui| {
                for section in [Section::AllMaintenance, Section::AllAi, Section::Templates] {
                    if ui
                        .selectable_label(self.section == section, section.as_str())
                        .clicked()
                    {
                        self.section = section;
                        ui.close();
                    }
                }
            });
        });
        let lock = ui.add_sized(
            [ui.available_width(), 34.0],
            egui::Button::new("App sperren"),
        );
        #[cfg(feature = "ui-test")]
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                egui::Id::unique("test-sidebar-tools-visible"),
                ui.clip_rect().contains_rect(lock.rect),
            )
        });
        if lock.clicked() {
            self.clear();
            self.call("lock", json!({}));
        }
    }
    pub(super) fn show_session(&mut self, section: Section) {
        let id = match section {
            Section::Ssh if self.ssh_connected => &self.ssh_server,
            Section::Vnc if self.vnc_connected => &self.vnc_server,
            _ => return,
        };
        if list(&self.snapshot, "servers")
            .iter()
            .any(|server| server["id"] == *id)
        {
            self.selected = id.clone();
            self.section = section;
        }
    }
    pub(super) fn session_shortcuts(&mut self, ui: &mut egui::Ui) {
        for (section, label, id, connected) in [
            (
                Section::Ssh,
                "SSH",
                self.ssh_server.clone(),
                self.ssh_connected,
            ),
            (
                Section::Vnc,
                "VNC",
                self.vnc_server.clone(),
                self.vnc_connected,
            ),
        ] {
            if !connected {
                continue;
            }
            let name = list(&self.snapshot, "servers")
                .iter()
                .find(|server| server["id"] == id)
                .map(|server| s(server, "name"));
            let title = name
                .as_ref()
                .map(|name| format!("{label}: {name}"))
                .unwrap_or_else(|| format!("{label} verbunden"));
            let width = ui.available_width().clamp(80.0, 210.0);
            let response = ui
                .add_enabled_ui(name.is_some(), |ui| {
                    ui.add_sized(
                        [width, 24.0],
                        egui::Button::new(title.clone()).small().truncate(),
                    )
                })
                .inner
                .on_hover_text(format!("{title} – zur laufenden Sitzung wechseln"));
            if response.clicked() {
                self.show_session(section);
            }
        }
    }
    pub(super) fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let toggle = ui.add_sized([34.0, 34.0], egui::Button::new(""));
            let center = toggle.rect.center();
            for y in [-5.0, 0.0, 5.0] {
                ui.painter().line_segment(
                    [center + egui::vec2(-7.0, y), center + egui::vec2(7.0, y)],
                    egui::Stroke::new(1.5, ui.visuals().text_color()),
                );
            }
            toggle.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    ui.is_enabled(),
                    "Serverliste ein- oder ausblenden",
                )
            });
            let toggle = toggle.on_hover_text("Serverliste ein- oder ausblenden");
            if toggle.clicked() {
                self.sidebar_open = !self.sidebar_open;
            }
            let breadcrumb = if self.section.starts_with("Alle ")
                || ["Vorlagen", "Einstellungen", "Arbeitsbereiche"].contains(&self.section.as_str())
            {
                self.section.as_str().to_owned()
            } else if self.selected.is_empty() {
                "Arbeitsbereich".into()
            } else {
                format!("{} / {}", s(&self.server(), "name"), self.section)
            };
            ui.allocate_ui_with_layout(
                egui::vec2((ui.available_width() - 200.0).max(20.0), 34.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.add(egui::Label::new(breadcrumb).truncate());
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button("Importieren", |ui| {
                    if ui.button("Server- oder Schlüsselpaket").clicked() {
                        self.file_form(
                            "Paket importieren",
                            "preview-import",
                            false,
                            "itserver",
                            json!({}),
                        );
                        ui.close();
                    }
                    if ui.button("SSH-Schlüssel").clicked() {
                        self.import_key();
                        ui.close();
                    }
                    if ui.button("SSH-Konfiguration").clicked() {
                        let mut f = Form::new("SSH-Konfiguration importieren", "import-ssh").field(
                            "text",
                            "Inhalt aus ~/.ssh/config",
                            "",
                            Kind::Long,
                        );
                        f.confirmation = None;
                        self.form = Some(f);
                        ui.close();
                    }
                    if ui.button("Komplettsicherung wiederherstellen").clicked() {
                        self.file_form(
                            "Sicherung öffnen",
                            "preview-backup",
                            false,
                            "itbackup",
                            json!({}),
                        );
                        ui.close();
                    }
                });
                if ui
                    .add(egui::Button::new("Befehle").frame_when_inactive(false))
                    .on_hover_text("Server, Bereiche und Aktionen suchen (Strg/Cmd + Umschalt + P)")
                    .clicked()
                {
                    self.open_commands(ui.ctx());
                }
            });
        });
        self.workspace_picker(ui);
    }
}

pub(super) fn search_shortcut(events: &[egui::Event], remote: bool) -> bool {
    events.iter().any(|event| {
        matches!(event,
        egui::Event::Key { key: egui::Key::K, pressed: true, modifiers, .. }
        if modifiers.command && (!remote || modifiers.shift))
    })
}

// Compare digit runs without parsing integers, including arbitrarily long server numbers.
pub(super) fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let a = a.to_lowercase();
    let b = b.to_lowercase();
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is_ascii_digit() && b[j].is_ascii_digit() {
            let (start_a, start_b) = (i, j);
            while i < a.len() && a[i].is_ascii_digit() {
                i += 1;
            }
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            let aa = &a[start_a..i];
            let bb = &b[start_b..j];
            let aa = &aa[aa
                .iter()
                .position(|v| *v != b'0')
                .unwrap_or(aa.len().saturating_sub(1))..];
            let bb = &bb[bb
                .iter()
                .position(|v| *v != b'0')
                .unwrap_or(bb.len().saturating_sub(1))..];
            let order = aa.len().cmp(&bb.len()).then_with(|| aa.cmp(bb));
            if !order.is_eq() {
                return order;
            }
        } else {
            let order = a[i].cmp(&b[j]);
            if !order.is_eq() {
                return order;
            }
            i += 1;
            j += 1;
        }
    }
    a.len().cmp(&b.len())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_shortcut_keeps_key_event_modifiers_after_release() {
        let mut key = egui::Event::Key {
            key: egui::Key::K,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        };
        assert!(search_shortcut(&[key.clone()], false));
        assert!(!search_shortcut(&[key.clone()], true));
        if let egui::Event::Key { modifiers, .. } = &mut key {
            modifiers.shift = true;
        }
        let release = egui::Event::Key {
            key: egui::Key::K,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        assert!(search_shortcut(&[key, release.clone()], true));
        assert!(!search_shortcut(&[release], false));
    }
    #[test]
    fn natural_server_names() {
        assert!(natural_cmp("apps-2", "apps-10").is_lt());
        assert!(natural_cmp("Apps-9", "apps-12").is_lt());
        assert!(natural_cmp("a99999999999999999999", "a100000000000000000000").is_lt());
    }
}
