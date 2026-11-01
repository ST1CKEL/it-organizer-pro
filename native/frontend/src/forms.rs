use eframe::egui;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use zeroize::Zeroize;
#[derive(Clone)]
pub enum Kind {
    Text,
    ReadOnly,
    Password,
    Long,
    Number,
    Bool,
    Choice(Vec<(String, String)>),
}
pub struct Field {
    pub name: String,
    pub label: String,
    pub value: String,
    pub kind: Kind,
    pub advanced: bool,
}
pub struct Form {
    pub id: u64,
    pub generator: Option<Generator>,
    pub generate_request: Option<Value>,
    pub title: String,
    pub method: String,
    pub entity: String,
    pub data: Value,
    pub args: Value,
    pub fields: Vec<Field>,
    pub confirmation: Option<String>,
    pub confirmed: bool,
    pub advanced: bool,
    pub error: String,
    pub notice: Option<String>,
    pub edit_requested: bool,
    pub invitation_request: Option<Value>,
    pub invitation_preview: Option<(String, String)>,
}
pub struct Generator {
    pub length: usize,
    pub lower: bool,
    pub upper: bool,
    pub digits: bool,
    pub symbols: bool,
    pub vnc: bool,
}
impl Default for Generator {
    fn default() -> Self {
        Self {
            length: 24,
            lower: true,
            upper: true,
            digits: true,
            symbols: true,
            vnc: false,
        }
    }
}
pub fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").into()
}
pub fn list(v: &Value, k: &str) -> Vec<Value> {
    v[k].as_array().cloned().unwrap_or_default()
}
impl Form {
    pub fn new(title: &str, method: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self {
            id: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            generator: None,
            generate_request: None,
            title: title.into(),
            method: method.into(),
            entity: String::new(),
            data: json!({}),
            args: json!({}),
            fields: vec![],
            confirmation: None,
            confirmed: false,
            advanced: false,
            error: String::new(),
            notice: None,
            edit_requested: false,
            invitation_request: None,
            invitation_preview: None,
        }
    }
    pub fn field(mut self, name: &str, label: &str, value: impl ToString, kind: Kind) -> Self {
        self.fields.push(Field {
            name: name.into(),
            label: label.into(),
            value: value.to_string(),
            kind,
            advanced: false,
        });
        self
    }
    pub fn from_entity(title: &str, method: &str, entity: &str, data: Value) -> Self {
        let mut form = Self::new(title, method);
        form.entity = entity.into();
        form.data = data;
        form
    }
    pub fn input(mut self, name: &str, label: &str, kind: Kind) -> Self {
        let value = match &self.data[name] {
            Value::Number(n) => n.to_string(),
            Value::Array(a) => a
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", "),
            _ => s(&self.data, name),
        };
        self.fields.push(Field {
            name: name.into(),
            label: label.into(),
            value,
            kind,
            advanced: false,
        });
        self
    }
    pub fn args(mut self, args: Value) -> Self {
        self.args = args;
        self
    }
    pub fn confirm(mut self, text: &str) -> Self {
        self.confirmation = Some(text.into());
        self
    }
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.set_min_width((ui.ctx().content_rect().width() - 64.0).clamp(200.0, 440.0));
        ui.set_max_width(620.0);
        ui.heading(&self.title);
        ui.add_space(12.0);
        let max = (ui.ctx().content_rect().height() - 230.0).max(200.0);
        egui::ScrollArea::vertical().id_salt(self.id).max_height(max).show(ui, |ui| {
            if let Some(notice) = &self.notice {
                ui.label(notice);
                ui.separator();
            }
            let mut show_advanced = self.advanced;
            let mut advanced_switch_shown = false;
            for field in &mut self.fields {
                if field.advanced && !advanced_switch_shown {
                    ui.push_id("advanced-fields-toggle", |ui| {
                        ui.checkbox(&mut show_advanced, if self.method=="save-credential"{"Repository und Dienst-URL"}else{"Zugang und weitere Angaben"});
                    });
                    advanced_switch_shown = true;
                }
                if field.advanced && !show_advanced {
                    continue;
                }
                ui.push_id(&field.name, |ui| {
                    ui.label(&field.label);
                    match &field.kind {
                        Kind::ReadOnly => {
                            ui.add(egui::TextEdit::singleline(&mut field.value.as_str()).desired_width(f32::INFINITY));
                        }
                        Kind::Bool => {
                            let mut checked = field.value == "true";
                            ui.checkbox(&mut checked, "Einschließen");
                            field.value = checked.to_string();
                        }
                        Kind::Long => {
                            ui.add(
                                egui::TextEdit::multiline(&mut field.value)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(7),
                            );
                        }
                        Kind::Password => {
                            ui.add(
                                egui::TextEdit::singleline(&mut field.value)
                                    .password(true)
                                    .desired_width(f32::INFINITY),
                            );
                        }
                        Kind::Choice(options) => {
                            let label = options
                                .iter()
                                .find(|(id, _)| id == &field.value)
                                .map(|(_, n)| n.as_str())
                                .unwrap_or("Bitte wählen");
                            egui::ComboBox::from_id_salt(&field.name)
                                .width(ui.available_width().min(400.0))
                                .selected_text(label)
                                .show_ui(ui, |ui| {
                                    for (id, name) in options {
                                        ui.selectable_value(&mut field.value, id.clone(), name);
                                    }
                                });
                        }
                        _ => {
                            let field_response=ui.add(
                                egui::TextEdit::singleline(&mut field.value)
                                    .desired_width(f32::INFINITY),
                            );
                            super::team_ui::track(ui,&format!("field-{}",field.name),&field_response);
                        }
                    }
                    ui.add_space(4.0);
                });
            }
            self.advanced = show_advanced;
            if let Some(generator) = &mut self.generator {
                egui::CollapsingHeader::new("Passwort erzeugen").default_open(true).show(ui, |ui| {
                    ui.checkbox(&mut generator.vnc, "Klassisches VNC: 8 ASCII-Zeichen");
                    ui.add_enabled_ui(!generator.vnc, |ui| {
                        ui.horizontal(|ui| { ui.label("Länge"); ui.add(egui::DragValue::new(&mut generator.length).range(8..=256)); });
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut generator.lower, "a–z"); ui.checkbox(&mut generator.upper, "A–Z");
                            ui.checkbox(&mut generator.digits, "0–9"); ui.checkbox(&mut generator.symbols, "Sonderzeichen");
                        });
                    });
                    if ui.button("Neues Passwort ins Formular einsetzen").clicked() {
                        self.generate_request = Some(json!({"requestId":self.id,"length":generator.length,
                            "lower":generator.lower,"upper":generator.upper,"digits":generator.digits,
                            "symbols":generator.symbols,"vnc":generator.vnc}));
                    }
                    ui.small("Wird erst mit Zugang speichern übernommen. Ändert kein Passwort auf dem Server.");
                });
            }
            if let Some(text) = &self.confirmation {
                if self.method=="team-join" {
                    let code=self.fields.iter().find(|f|f.name=="invitation").map(|f|f.value.as_str()).unwrap_or_default();
                    let fingerprint=format!("{:x}",Sha256::digest(code.as_bytes()));
                    if let Some((_,address))=self.invitation_preview.as_ref().filter(|(hash,_)|*hash==fingerprint){ui.strong(format!("Teamdienst: {address}"));}
                    else {
                        let preview=ui.add_enabled(!code.is_empty(),egui::Button::new("Einladung prüfen"));super::team_ui::track(ui,"form-invite-preview",&preview);
                        if preview.clicked(){self.invitation_request=Some(serde_json::json!({"requestId":self.id,"invitation":code}));}
                        ui.small("Vor dem Beitritt die Adresse des Teamdienstes prüfen.");
                    }
                }
                ui.add_space(10.0);
                ui.checkbox(&mut self.confirmed, text);
            }
            if let Some(id) = ui.memory(|memory| memory.focused())
                && let Some(response) = ui.ctx().read_response(id)
                && response.layer_id == ui.layer_id()
                && response.gained_focus()
            {
                // TextEdit only scrolls its cursor when already visible. Tab
                // must also reveal fully clipped fields, choices and controls.
                ui.scroll_to_rect(response.rect.expand2(egui::vec2(0.0,28.0)),None);
            }
        });
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        ui.add_space(12.0);
    }
    pub fn submit_label(&self) -> &'static str {
        if self.method == "team-create" {
            "Arbeitsbereich erstellen"
        } else if self.method == "team-join" {
            "Einladung annehmen"
        } else if self.method == "team-invite" {
            "Einladung erstellen"
        } else if self.method == "team-revoke-member" {
            "Zugang entziehen"
        } else if self.method == "team-cancel-invitation" {
            "Einladung abbrechen"
        } else if self.method == "team-remove" {
            "Lokalen Zugang entfernen"
        } else if self.method.starts_with("save-") {
            "Speichern"
        } else if self.method.starts_with("preview-") {
            "Inhalt prüfen"
        } else if self.method.starts_with("export-") || self.method == "backup" {
            "Exportieren"
        } else if self.method == "import-ssh" && self.confirmation.is_none() {
            "Vorschau anzeigen"
        } else {
            "Bestätigen"
        }
    }
    pub fn payload(&mut self) -> Result<Value, String> {
        let mut data = self.data.clone();
        if let Some(repeat) = self.fields.iter().find(|f| f.name == "passwordRepeat") {
            if self
                .fields
                .iter()
                .find(|f| f.name == "password")
                .is_some_and(|f| f.value != repeat.value)
            {
                return Err("Die Passphrasen stimmen nicht überein.".into());
            }
        }
        for f in &self.fields {
            if f.name == "passwordRepeat" || f.name.starts_with('_') {
                continue;
            }
            let value = match f.kind {
                Kind::Bool => json!(f.value == "true"),
                Kind::Number => json!(
                    f.value
                        .parse::<i64>()
                        .map_err(|_| format!("{}: ganze Zahl eingeben.", f.label))?
                ),
                _ if f.name == "services" => json!(
                    f.value
                        .split(',')
                        .map(str::trim)
                        .filter(|x| !x.is_empty())
                        .collect::<Vec<_>>()
                ),
                _ => json!(f.value),
            };
            data[&f.name] = value;
        }
        let mut args = self.args.clone();
        if self.entity.is_empty() {
            for (k, v) in data.as_object().unwrap() {
                args[k] = v.clone();
            }
        } else {
            args[&self.entity] = data;
        }
        if self.confirmation.is_some() {
            args["confirmed"] = json!(self.confirmed);
        }
        Ok(args)
    }
}
impl Drop for Form {
    fn drop(&mut self) {
        for field in &mut self.fields {
            if matches!(field.kind, Kind::Password) {
                field.value.zeroize();
            }
        }
    }
}
pub fn options(snapshot: &Value, key: &str) -> Kind {
    let mut options = vec![(String::new(), "Nicht zugeordnet".into())];
    options.extend(
        list(snapshot, key)
            .iter()
            .map(|v| (s(v, "id"), s(v, "name"))),
    );
    Kind::Choice(options)
}
pub fn server(data: Value, snapshot: &Value) -> Form {
    let editing = data.get("id").is_some();
    let data = if data.is_null() {
        json!({"name":"","host":"","port":22,"user":"","protocol":"SSH","project":"Meine Server","environment":"Unbekannt","services":[]})
    } else {
        data
    };
    let mut form = Form::from_entity(
        if editing {
            "Server bearbeiten"
        } else {
            "Server hinzufügen"
        },
        "save-server",
        "server",
        data,
    )
    .input("name", "Servername", Kind::Text)
    .input("host", "Adresse", Kind::Text)
    .input(
        "protocol",
        "Protokoll",
        Kind::Choice(["SSH", "HTTPS", "RDP"].map(|x| (x.into(), x.into())).into()),
    )
    .input("port", "Port", Kind::Number)
    .input("user", "Benutzer", Kind::Text)
    .input("keyId", "SSH-Schlüssel", options(snapshot, "keys"))
    .input("project", "Sammlung", Kind::Text)
    .input("environment", "Umgebung", Kind::Text)
    .input("os", "Betriebssystem", Kind::Text)
    .input("role", "Rolle", Kind::Text)
    .input("purpose", "Zweck", Kind::Text)
    .input("owner", "Verantwortlich", Kind::Text)
    .input("network", "Netzwerk / VPN", Kind::Text)
    .input("services", "Dienste, durch Komma getrennt", Kind::Text);
    for f in form.fields.iter_mut().skip(2) {
        f.advanced = true;
    }
    form.advanced = editing;
    form
}

pub fn repository_options(snapshot: &Value) -> Kind {
    let mut choices = vec![(String::new(), "Nicht zugeordnet".into())];
    for server in list(snapshot, "servers") {
        for repo in list(&server, "repositories") {
            choices.push((
                s(&repo, "id"),
                format!("{} / {}", s(&server, "name"), s(&repo, "name")),
            ));
        }
    }
    Kind::Choice(choices)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editing_server_preserves_nested_data() {
        let data = json!({"id":"server-1","name":"Server","host":"192.0.2.1","port":22,"user":"deploy","protocol":"SSH","project":"Own","environment":"Test","services":["SSH"],"notes":[{"id":"note-1","title":"Keep"}],"repositories":[]});
        let mut form = server(data.clone(), &json!({"keys":[]}));
        let payload = form.payload().unwrap();
        assert_eq!(payload["server"]["notes"], data["notes"]);
        assert_eq!(payload["server"]["port"], 22);
        assert_eq!(payload["server"]["services"], json!(["SSH"]));
    }
    #[test]
    fn export_defaults_exclude_private_material() {
        let mut form = Form::new("Export", "export-server")
            .field("private", "Secret", "false", Kind::Bool)
            .args(json!({"id":"s", "private":true}));
        assert_eq!(form.payload().unwrap()["private"], false);
    }
    #[test]
    fn password_repeat_cannot_be_accidentally_submitted_or_mismatched() {
        let mut form = Form::new("Backup", "backup")
            .field("password", "Password", "secret", Kind::Password)
            .field("passwordRepeat", "Repeat", "wrong", Kind::Password);
        assert!(form.payload().is_err());
        form.fields[1].value = "secret".into();
        let args = form.payload().unwrap();
        assert!(args.get("passwordRepeat").is_none());
    }
}
