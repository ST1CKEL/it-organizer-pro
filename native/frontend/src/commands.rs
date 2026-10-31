//! Local command navigation. Entries contain only visible metadata, never secrets.
use super::*;
#[derive(Default)]
pub(super) struct Commands {
    pub open: bool,
    pub query: String,
    cursor: usize,
    focus: bool,
    previous_focus: Option<egui::Id>,
}
impl Commands {
    pub fn clear(&mut self) {
        self.query.zeroize();
        *self = Self::default();
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Action {
    Navigate(Section),
    Server(String),
    Session(Section),
    NewServer,
    NewCredential,
    NewNote,
    EditServer,
    CopyAddress,
    ConnectSsh,
    OpenVnc,
    Lock,
}
#[derive(Clone)]
struct Entry {
    label: String,
    detail: String,
    action: Action,
}
fn entries(snapshot: &Value, selected: &str, ssh: bool, vnc: bool) -> Vec<Entry> {
    let mut result = Vec::new();
    let mut push = |label: &str, detail: &str, action| {
        result.push(Entry {
            label: label.into(),
            detail: detail.into(),
            action,
        })
    };
    if ssh {
        push(
            "Laufendes SSH-Terminal",
            "Zur bestehenden Sitzung wechseln",
            Action::Session(Section::Ssh),
        );
    }
    if vnc {
        push(
            "Laufender VNC-Desktop",
            "Zur bestehenden Sitzung wechseln",
            Action::Session(Section::Vnc),
        );
    }
    for (section, label) in [
        (Section::AllCredentials, "Passwortmanager"),
        (Section::AllKeys, "SSH-Schlüssel"),
        (Section::AllMaintenance, "Alle Termine"),
        (Section::AllAi, "KI-Freigaben"),
        (Section::Templates, "Vorlagen"),
        (Section::Settings, "Einstellungen"),
        (Section::Workspaces, "Arbeitsbereiche"),
    ] {
        push(label, "Arbeitsbereich öffnen", Action::Navigate(section));
    }
    let editable = snapshot["context"]["readOnly"] != true;
    if editable {
        push(
            "Server hinzufügen",
            "Neuen Server anlegen",
            Action::NewServer,
        );
        push(
            "Zugang hinzufügen",
            "Neuen Zugang im Passwortmanager anlegen",
            Action::NewCredential,
        );
    }
    let server = list(snapshot, "servers")
        .into_iter()
        .find(|s| s["id"] == selected);
    if let Some(server) = server {
        let name = s(&server, "name");
        for (label, action) in [
            ("Server bearbeiten", Action::EditServer),
            ("Adresse kopieren", Action::CopyAddress),
            ("Notiz hinzufügen", Action::NewNote),
        ] {
            if !editable && matches!(action, Action::EditServer | Action::NewNote) {
                continue;
            }
            push(label, &name, action);
        }
        if server["archived"] != true {
            if s(&server, "protocol") == "SSH" {
                push("SSH verbinden", &name, Action::ConnectSsh);
            }
            push("VNC öffnen", &name, Action::OpenVnc);
        }
        for section in [
            Section::Overview,
            Section::Connections,
            Section::Credentials,
            Section::Keys,
            Section::Notes,
            Section::Git,
            Section::Maintenance,
            Section::History,
        ] {
            push(section.as_str(), &name, Action::Navigate(section));
        }
    }
    push(
        "App sperren",
        "Arbeitsbereich und laufende Verbindungen schließen",
        Action::Lock,
    );
    let mut servers = list(snapshot, "servers");
    servers.sort_by(|a, b| navigation::natural_cmp(&s(a, "name"), &s(b, "name")));
    for server in servers {
        let detail = format!(
            "{}{}{}",
            s(&server, "host"),
            if s(&server, "project").is_empty() {
                String::new()
            } else {
                format!(" / {}", s(&server, "project"))
            },
            if server["archived"] == true {
                " / Archiv"
            } else {
                ""
            }
        );
        result.push(Entry {
            label: s(&server, "name"),
            detail,
            action: Action::Server(s(&server, "id")),
        });
    }
    result
}
fn matching(entries: Vec<Entry>, query: &str) -> Vec<Entry> {
    let query = search::Query::new(query);
    entries
        .into_iter()
        .filter(|entry| query.matches(&format!("{} {}", entry.label, entry.detail)))
        .collect()
}
pub(super) fn shortcut(events: &[egui::Event]) -> bool {
    events.iter().any(|event| matches!(event,egui::Event::Key { key:egui::Key::P, pressed:true, repeat:false, modifiers,.. } if modifiers.command && modifiers.shift && !modifiers.alt))
}
impl App {
    pub(super) fn has_dialog(&self) -> bool {
        self.form.is_some()
            || self.pending_preview.is_some()
            || self.scan.is_some()
            || !self.secret.is_empty()
            || self.output.is_some()
            || !list(&self.status["broker"], "pending").is_empty()
    }
    pub(super) fn open_commands(&mut self, ctx: &egui::Context) {
        if !self.unlocked || self.has_dialog() {
            return;
        }
        if !self.commands.open {
            self.commands.previous_focus = ctx.memory(|m| m.focused());
            self.commands.query.zeroize();
            self.commands.cursor = 0;
        }
        self.commands.open = true;
        self.commands.focus = true;
        // Move focus before drawing the workspace: the opening key cannot reach a PTY/VNC session.
        ctx.memory_mut(|m| m.request_focus(egui::Id::unique("command-search")));
    }
    fn close_commands(&mut self, ctx: &egui::Context) {
        let previous = self.commands.previous_focus;
        self.commands.clear();
        if let Some(id) = previous {
            ctx.memory_mut(|m| m.request_focus(id));
        }
    }
    pub(super) fn command_palette(&mut self, ctx: &egui::Context) {
        if !self.commands.open {
            return;
        }
        if !self.unlocked || self.has_dialog() {
            self.close_commands(ctx);
            return;
        }
        let (escape, up, down, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            )
        });
        if escape {
            self.close_commands(ctx);
            return;
        }
        let mut chosen = None;
        let response=egui::Modal::new(egui::Id::unique("commands")).frame(design::dialog(ctx)).show(ctx,|ui| {
            ui.set_width((ctx.content_rect().width()-80.0).clamp(260.0,620.0));
            ui.horizontal(|ui| { ui.heading("Befehle");ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui| {ui.weak("Strg/Cmd + Umschalt + P");}); });
            let search=ui.add(egui::TextEdit::singleline(&mut self.commands.query).id(egui::Id::unique("command-search")).hint_text("Server, Bereich oder Aktion suchen …").desired_width(f32::INFINITY));
            if self.commands.focus {search.request_focus();self.commands.focus=false;}
            if search.changed() {self.commands.cursor=0;}
            let entries=matching(entries(&self.snapshot,&self.selected,self.ssh_connected,self.vnc_connected),&self.commands.query);
            if down {self.commands.cursor=(self.commands.cursor+1).min(entries.len().saturating_sub(1));}
            if up {self.commands.cursor=self.commands.cursor.saturating_sub(1);}
            self.commands.cursor=self.commands.cursor.min(entries.len().saturating_sub(1));
            ui.separator();
            egui::ScrollArea::vertical().id_salt("command-results").max_height((ctx.content_rect().height()-250.0).clamp(100.0,400.0)).auto_shrink([false,false]).show(ui,|ui| {
                if entries.is_empty() {ui.label("Keine passenden Server oder Befehle. Versuche einen anderen Suchbegriff.");}
                for (index,entry) in entries.iter().enumerate() {
                    let selected=index==self.commands.cursor;
                    let response=design::nav(ui,selected,&format!("{}\n{}",entry.label,entry.detail),52.0);
                    if response.clicked() {chosen=Some(entry.action.clone());}
                    if selected && (up || down || search.changed()) {response.scroll_to_me(Some(egui::Align::Center));}
                }
            });
            ui.separator();
            ui.small(format!("{} Treffer · ↑ ↓ Auswählen · Eingabe Öffnen · Esc Schließen",entries.len()));
            if enter {chosen=entries.get(self.commands.cursor).map(|entry|entry.action.clone());}
        });
        if let Some(action) = chosen {
            self.close_commands(ctx);
            self.run_command(action);
        } else if response.should_close() {
            self.close_commands(ctx);
        }
    }
    fn run_command(&mut self, action: Action) {
        if !self.unlocked {
            return;
        }
        let server = self.server();
        match action {
            Action::Navigate(section) => self.section = section,
            Action::Server(id) => {
                if let Some(server) = list(&self.snapshot, "servers")
                    .iter()
                    .find(|server| server["id"] == id)
                {
                    let archived = server["archived"] == true;
                    self.reset_server_filters();
                    self.archived = archived;
                    self.selected = id;
                    self.section = Section::Overview;
                }
            }
            Action::Session(section) => self.show_session(section),
            Action::NewServer => self.add_server(),
            Action::NewCredential => self.credential_form(json!({"kind":"password"})),
            Action::Lock => {
                self.clear();
                self.call("lock", json!({}));
            }
            Action::EditServer if !server.is_null() => {
                self.form = Some(forms::server(server, &self.snapshot))
            }
            Action::NewNote if !server.is_null() => self.note_form(Value::Null),
            Action::CopyAddress if !server.is_null() => self.copy_text(
                format!(
                    "{}{}:{}",
                    if s(&server, "user").is_empty() {
                        String::new()
                    } else {
                        format!("{}@", s(&server, "user"))
                    },
                    s(&server, "host"),
                    server["port"]
                ),
                false,
            ),
            Action::ConnectSsh if !server.is_null() && server["archived"] != true => {
                self.start_ssh(&server)
            }
            Action::OpenVnc if !server.is_null() && server["archived"] != true => {
                self.section = Section::Vnc;
                if !server["vnc"].is_object() {
                    self.vnc_form(&server);
                }
            }
            _ => {}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_results_search_visible_fields_and_keep_context_safe() {
        let snapshot = json!({"servers":[{"id":"opaque-id","name":"München 2","host":"192.0.2.5","project":"Produktion","protocol":"SSH","password":"secret-not-searchable"},{"id":"old","name":"Archiv","archived":true,"host":"old.example","protocol":"SSH"}],"credentials":[{"name":"hidden-credential","value":"hidden-value"}]});
        let all = entries(&snapshot, "opaque-id", true, true);
        let results = matching(all.clone(), "muenchen produktion");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].action, Action::Server("opaque-id".into()));
        for value in [
            "secret-not-searchable",
            "opaque-id",
            "hidden-credential",
            "hidden-value",
        ] {
            assert!(matching(all.clone(), value).is_empty());
        }
        assert!(all.iter().any(|e| e.action == Action::ConnectSsh));
        assert!(
            all.iter()
                .any(|e| e.action == Action::Session(Section::Ssh))
        );
        assert!(
            !entries(&snapshot, "old", false, false)
                .iter()
                .any(|e| e.action == Action::ConnectSsh || e.action == Action::OpenVnc)
        );
    }
    #[test]
    fn readonly_workspace_keeps_navigation_and_copy_without_edit_commands() {
        let snapshot = json!({"context":{"readOnly":true},"servers":[{"id":"server","name":"Production","host":"192.0.2.8","protocol":"SSH"}]});
        let actions = entries(&snapshot, "server", false, false)
            .into_iter()
            .map(|e| e.action)
            .collect::<Vec<_>>();
        assert!(actions.contains(&Action::CopyAddress));
        assert!(actions.contains(&Action::Server("server".into())));
        assert!(actions.contains(&Action::Navigate(Section::Workspaces)));
        assert!(!actions.iter().any(|a| matches!(
            a,
            Action::NewServer | Action::NewCredential | Action::EditServer | Action::NewNote
        )));
    }
    #[test]
    fn shortcut_requires_explicit_command_shift_and_does_not_repeat() {
        let key = |modifiers, repeat| egui::Event::Key {
            key: egui::Key::P,
            physical_key: None,
            pressed: true,
            repeat,
            modifiers,
        };
        assert!(!shortcut(&[key(egui::Modifiers::COMMAND, false)]));
        assert!(shortcut(&[key(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            false
        )]));
        assert!(!shortcut(&[key(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            true
        )]));
        assert!(!shortcut(&[key(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT | egui::Modifiers::ALT,
            false
        )]));
    }
}
