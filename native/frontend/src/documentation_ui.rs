use super::*;

#[derive(Default)]
pub(super) struct Documents {
    server_id: String,
    note_query: String,
    repository_query: String,
    include_archive: bool,
    attachments_only: bool,
    expanded_note: Option<String>,
}

impl Documents {
    fn bind(&mut self, server: &Value) {
        if server["id"] != self.server_id {
            *self = Self {
                server_id: s(server, "id"),
                ..Default::default()
            };
        }
    }

    pub(super) fn open_from_overview(&mut self, server: &Value, latest: Option<&Value>) {
        self.bind(server);
        self.note_query.clear();
        self.include_archive = latest.is_none();
        self.attachments_only = false;
        self.expanded_note = latest.map(|note| s(note, "id"));
    }
}

fn entries<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value[key].as_array().map(Vec::as_slice).unwrap_or_default()
}

fn note_date(note: &Value) -> &str {
    note["date"].as_str().unwrap_or_default()
}

pub(super) fn latest_note(server: &Value) -> Option<&Value> {
    entries(server, "notes")
        .iter()
        .filter(|note| note["archived"] != true)
        .max_by_key(|note| note_date(note))
}

fn matching_notes<'a>(documents: &Documents, notes: &'a [Value]) -> Vec<&'a Value> {
    let search = search::Query::new(&documents.note_query);
    let mut results: Vec<_> = notes
        .iter()
        .rev()
        .filter(|note| documents.include_archive || note["archived"] != true)
        .filter(|note| !documents.attachments_only || !entries(note, "attachments").is_empty())
        .filter(|note| search.note(note))
        .collect();
    results.sort_by_key(|note| std::cmp::Reverse(note_date(note)));
    results
}

/// Keep the list scannable for both long paragraphs and multi-line instructions.
pub(super) fn excerpt(text: &str) -> &str {
    let mut lines = 1;
    for (count, (position, ch)) in text.char_indices().enumerate() {
        if count >= 300 || (ch == '\n' && lines == 3) {
            return &text[..position];
        }
        if ch == '\n' {
            lines += 1;
        }
    }
    text
}

fn document_header(
    ui: &mut egui::Ui,
    icon: design::Icon,
    title: &str,
    action: &str,
    writable: bool,
) -> bool {
    let add = |ui: &mut egui::Ui| {
        ui.add_enabled_ui(writable, |ui| design::primary_icon(ui, design::Icon::Plus, action))
            .inner
            .clicked()
    };
    let clicked = if ui.available_width() < 430.0 {
        ui.horizontal(|ui| design::subheading(ui, icon, title));
        add(ui)
    } else {
        ui.horizontal(|ui| {
            design::subheading(ui, icon, title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add)
                .inner
        })
        .inner
    };
    ui.add_space(4.0);
    clicked
}

fn search_field(ui: &mut egui::Ui, query: &mut String, hint: &str, compact_hint: &str) {
    let width = ui.available_width().min(480.0);
    let edit = egui::TextEdit::singleline(query)
        .hint_text(if width < 440.0 { compact_hint } else { hint })
        .desired_width(width);
    design::search_field(ui, edit, hint).on_hover_text(hint);
}

fn document_list(
    ui: &mut egui::Ui,
    server: &Value,
    rows: &[&Value],
    mut render: impl FnMut(&mut egui::Ui, &Value),
) {
    let inset = if ui.available_width() < 490.0 { 14 } else { 20 };
    design::surface(ui)
        .inner_margin(egui::Margin::symmetric(inset, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().button_padding.x = 8.0;
            for (index, row) in rows.iter().enumerate() {
                if index > 0 {
                    ui.separator();
                }
                ui.push_id((server["id"].as_str(), row["id"].as_str()), |ui| render(ui, row));
            }
        });
}

fn empty_message(ui: &mut egui::Ui, message: &str) {
    design::surface(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.weak(message);
    });
}

impl App {
    pub(super) fn notes(&mut self, ui: &mut egui::Ui, server: &Value) {
        self.documents.bind(server);
        let notes = entries(server, "notes");
        let writable = self.can_edit();
        if document_header(ui, design::Icon::File, "Dokumentation", "Notiz hinzufügen", writable) {
            self.note_form(Value::Null);
        }
        if notes.is_empty() {
            empty_message(ui, "Für diesen Server sind noch keine Notizen hinterlegt.");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            search_field(
                ui,
                &mut self.documents.note_query,
                "Titel, Text, Datum oder Dateinamen suchen",
                "Notizen und Anhänge suchen …",
            );
            ui.checkbox(&mut self.documents.attachments_only, "Mit Anhängen");
            ui.checkbox(&mut self.documents.include_archive, "Archiv anzeigen");
            if (!self.documents.note_query.is_empty()
                || self.documents.attachments_only
                || self.documents.include_archive)
                && ui.small_button("Filter zurücksetzen").clicked()
            {
                self.documents.note_query.clear();
                self.documents.attachments_only = false;
                self.documents.include_archive = false;
            }
        });
        ui.add_space(6.0);
        let results = matching_notes(&self.documents, notes);
        if results.is_empty() {
            empty_message(
                ui,
                if notes.iter().all(|note| note["archived"] == true)
                    && !self.documents.include_archive
                {
                    "Alle Notizen sind archiviert. Mit „Archiv anzeigen“ kannst du sie durchsuchen."
                } else {
                    "Keine Notiz entspricht der Suche und den gewählten Filtern."
                },
            );
            return;
        }
        document_list(ui, server, &results, |ui, note| self.note_row(ui, server, note, writable));
    }

    fn note_row(&mut self, ui: &mut egui::Ui, server: &Value, note: &Value, writable: bool) {
        ui.horizontal_wrapped(|ui| {
            design::section_title(ui, s(note, "title"));
            if !note_date(note).is_empty() {
                ui.label(RichText::new(maintenance::display_date(note_date(note))).small().weak());
            }
            if note["archived"] == true {
                ui.weak("Archiviert");
            } else {
                self.mcp_id_button(ui, note);
            }
        });
        let text = note["text"].as_str().unwrap_or_default();
        let preview = excerpt(text);
        let expanded = self.documents.expanded_note.as_deref() == note["id"].as_str();
        if preview.len() < text.len() {
            if expanded {
                if ui.link("Notiz einklappen").clicked() {
                    self.documents.expanded_note = None;
                }
                egui::ScrollArea::vertical()
                    .id_salt("note-text")
                    .max_height(240.0)
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(text).selectable(true).wrap());
                    });
            } else {
                ui.label(format!("{preview}…"));
                if ui.link("Vollständige Notiz lesen").clicked() {
                    self.documents.expanded_note = Some(s(note, "id"));
                }
            }
        } else if !text.is_empty() {
            ui.add(egui::Label::new(text).selectable(true).wrap());
        }
        for file in entries(note, "attachments") {
            self.attachment_row(ui, file, writable);
        }
        ui.add_enabled_ui(writable, |ui| ui.horizontal_wrapped(|ui| {
            if ui.add(egui::Button::new((design::Icon::Edit.atom(15.0), "Bearbeiten"))).clicked() {
                self.note_form(note.clone());
            }
            if ui.add(egui::Button::new("Anhang hinzufügen").frame_when_inactive(false)).clicked()
                && let Some(path) = rfd::FileDialog::new().pick_file()
            {
                self.call("attach", json!({"serverId":server["id"],"noteId":note["id"],"path":path.to_string_lossy()}));
            }
            let archive = if note["archived"] == true { "Wiederherstellen" } else { "Archivieren" };
            if ui.add(egui::Button::new(archive).frame_when_inactive(false)).clicked() {
                self.call("archive-note", json!({"serverId":server["id"],"id":note["id"]}));
            }
        }));
    }

    fn attachment_row(&mut self, ui: &mut egui::Ui, file: &Value, writable: bool) {
        let name = s(file, "name");
        ui.push_id(s(file, "id"), |ui| {
            ui.horizontal_wrapped(|ui| {
                let color = design::Palette::new(ui.visuals().dark_mode).secondary;
                design::icon(ui, design::Icon::File, 16.0, color);
                ui.label(&name);
                if let Some(size) = file["size"].as_u64() {
                    let size = if size < 1024 {
                        format!("{size} B")
                    } else {
                        format!("{} KiB", size.div_ceil(1024))
                    };
                    ui.weak(size);
                }
                if ui
                    .add(egui::Button::new("Exportieren").small().frame_when_inactive(false))
                    .accessible_name(format!("{name} exportieren"))
                    .clicked()
                    && let Some(path) = rfd::FileDialog::new().set_file_name(&name).save_file()
                {
                    self.call(
                        "export-attachment",
                        json!({"id":file["id"],"path":path.to_string_lossy()}),
                    );
                }
                if ui
                    .add_enabled(writable, egui::Button::new("Entfernen").small().frame_when_inactive(false))
                    .accessible_name(format!("{name} entfernen"))
                    .clicked()
                {
                    self.form = Some(
                        Form::new("Anhang entfernen", "remove-attachment")
                            .confirm(&format!("„{name}“ aus dem Arbeitsbereich entfernen."))
                            .args(json!({"id":file["id"]})),
                    );
                }
            })
        });
    }

    pub(super) fn git(&mut self, ui: &mut egui::Ui, server: &Value) {
        self.documents.bind(server);
        let writable = self.can_edit();
        if document_header(ui, design::Icon::Git, "Git-Repositories", "Repository zuordnen", writable) {
            self.repo_form(json!({"branch":"main","account":"git"}));
        }
        let repositories = entries(server, "repositories");
        if repositories.is_empty() {
            empty_message(ui, "Diesem Server sind noch keine Git-Repositories zugeordnet.");
        } else {
            ui.horizontal_wrapped(|ui| {
                search_field(
                    ui,
                    &mut self.documents.repository_query,
                    "Name, Remote, Pfad, Branch, Konto oder Notizen suchen",
                    "Repositories suchen …",
                );
                if !self.documents.repository_query.is_empty()
                    && ui.small_button("Suche zurücksetzen").clicked()
                {
                    self.documents.repository_query.clear();
                }
            });
            ui.add_space(6.0);
            let query = search::Query::new(&self.documents.repository_query);
            let mut matches: Vec<_> = repositories
                .iter()
                .filter(|r| {
                    query.fields(r, &["name", "remote", "path", "branch", "account", "notes"])
                })
                .collect();
            matches.sort_by(|a, b| {
                navigation::natural_cmp(
                    a["name"].as_str().unwrap_or_default(),
                    b["name"].as_str().unwrap_or_default(),
                )
            });
            if matches.is_empty() {
                empty_message(ui, "Keine Repositories für diese Suche gefunden.");
            } else {
                document_list(ui, server, &matches, |ui, repo| {
                    self.repository_row(ui, server, repo, writable);
                });
            }
        }
        ui.add_space(4.0);
        if ui.link("Zugänge dieses Servers öffnen").clicked() {
            self.search.credentials.clear();
            self.credential_kind.clear();
            self.section = Section::Credentials;
        }
    }

    fn repository_row(&mut self, ui: &mut egui::Ui, server: &Value, repo: &Value, writable: bool) {
        let remote = repo["remote"].as_str().filter(|r| !r.is_empty());
        ui.horizontal_wrapped(|ui| {
            design::section_title(ui, s(repo, "name"));
            if let Some(remote) = remote
                && ui.add(egui::Button::new((design::Icon::Copy.atom(14.0), "Remote kopieren"))
                    .frame_when_inactive(false)).clicked()
            {
                self.copy_text(remote.into(), false);
            }
            self.mcp_id_button(ui, repo);
        });
        let key = entries(&self.snapshot, "keys").iter().find(|key| key["id"] == repo["keyId"]);
        let max_width = (ui.available_width() - 132.0).max(64.0);
        egui::Grid::new("repository-fields")
            .num_columns(2)
            .min_col_width(110.0_f32.min(max_width))
            .max_col_width(max_width)
            .spacing(egui::vec2(12.0, 7.0))
            .show(ui, |ui| {
                for (field, label) in [
                    ("remote", "Remote"),
                    ("path", "Checkout"),
                    ("branch", "Branch"),
                    ("account", "Git-Konto"),
                ] {
                    if let Some(value) = repo[field].as_str().filter(|s| !s.is_empty()) {
                        ui.weak(label);
                        ui.add(egui::Label::new(RichText::new(value).monospace()).selectable(true).wrap());
                        ui.end_row();
                    }
                }
                if let Some(key) = key {
                    ui.weak("SSH-Schlüssel");
                    ui.add(egui::Label::new(s(key, "name")).wrap());
                    ui.end_row();
                }
            });
        if let Some(notes) = repo["notes"].as_str().filter(|s| !s.is_empty()) {
            ui.label(notes);
        }
        ui.add_enabled_ui(writable, |ui| ui.horizontal_wrapped(|ui| {
            if ui.add(egui::Button::new((design::Icon::Edit.atom(15.0), "Bearbeiten"))).clicked() {
                self.repo_form(repo.clone());
            }
            if ui.add(egui::Button::new("Zugang hinzufügen").frame_when_inactive(false)).clicked() {
                self.credential_form(json!({"serverId":server["id"],"repositoryId":repo["id"],"kind":"token"}));
            }
            if ui.add(egui::Button::new("Zuordnung entfernen").frame_when_inactive(false)).clicked() {
                self.form = Some(Form::new("Git-Zuordnung entfernen", "remove-repository")
                    .confirm(&format!("„{}“ von diesem Server lösen. Gespeicherte Zugänge bleiben beim Server. Seine KI-Freigaben werden widerrufen.", s(repo, "name")))
                    .args(json!({"serverId":server["id"],"id":repo["id"]})));
            }
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documentation_uses_edited_dates_attachment_names_and_archive_visibility() {
        let server = json!({"id":"one", "notes":[
            {"id":"updated","title":"Plan","date":"2026-11-29","attachments":[{"name":"Prüfung.pdf"}]},
            {"id":"older","title":"Plan","date":"2025-01-01"},
            {"id":"same-day","title":"Bericht","date":"2026-11-29"},
            {"id":"archived","title":"Plan","date":"2026-11-30","archived":true,"attachments":[{"name":"Prüfung.pdf"}]}]});
        let mut documents = Documents::default();
        documents.bind(&server);
        let notes = entries(&server, "notes");
        assert_eq!(latest_note(&server).unwrap()["id"], "same-day");
        let results = matching_notes(&documents, notes);
        assert_eq!(
            results.iter().map(|n| &n["id"]).collect::<Vec<_>>(),
            [&json!("same-day"), &json!("updated"), &json!("older")]
        );
        documents.attachments_only = true;
        documents.note_query = "plan pruefung".into();
        assert_eq!(matching_notes(&documents, notes), [&notes[0]]);
        documents.include_archive = true;
        assert_eq!(matching_notes(&documents, notes), [&notes[3], &notes[0]]);
        documents.repository_query = "one".into();
        documents.bind(&json!({"id":"two"}));
        assert!(documents.note_query.is_empty() && documents.repository_query.is_empty());
        assert!(!documents.include_archive && !documents.attachments_only);
    }

    #[test]
    fn excerpts_preserve_unicode_and_short_multiline_notes() {
        assert_eq!(excerpt("A\nB\nC"), "A\nB\nC");
        assert_eq!(excerpt("A\nB\nC\nD"), "A\nB\nC");
        let long = "🔧".repeat(301);
        assert_eq!(excerpt(&long), "🔧".repeat(300));
    }
}
