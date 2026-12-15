use super::{design, dialog_ui};
use eframe::egui::{self, RichText};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use zeroize::Zeroize;
#[path = "rdp_import.rs"]
mod rdp_import;

#[derive(Clone)]
pub enum Kind {
    Text,
    ReadOnly,
    Fingerprint,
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
    section: Option<&'static str>,
    hint: Option<&'static str>,
}
// Do not retain earlier passphrases in egui's per-widget undo history.
pub(super) fn clear_secret_history(response: &egui::Response) {
    if let Some(mut state) = egui::text_edit::TextEditState::load(&response.ctx, response.id) {
        state.clear_undoer();
        state.store(&response.ctx, response.id);
    }
}

impl Field {
    fn ui(&mut self, ui: &mut egui::Ui) -> bool {
        if let Some(title) = self.section {
            ui.add_space(3.0);
            ui.separator();
            let icon = match title {
                "Anmeldung" => design::Icon::Key,
                _ => design::Icon::Folder,
            };
            design::section_heading(ui, icon, title);
        }
        ui.push_id(self.name.clone(), |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let caption = RichText::new(&self.label).font(design::bold(14.0));
            let response = if matches!(self.kind, Kind::Bool) {
                let mut value = self.value == "true";
                let check = ui.checkbox(&mut value, &self.label);
                self.value = value.to_string();
                check
            } else if ui.available_width() >= 472.0 && !matches!(self.kind, Kind::Long) {
                let label_width = (ui.available_width() * 0.31).min(186.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    let label = ui
                        .allocate_ui_with_layout(
                            egui::vec2(label_width, 0.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_width(label_width);
                                ui.add_space((ui.spacing().interact_size.y - 18.0).max(0.0) / 2.0);
                                ui.add(egui::Label::new(caption).wrap())
                            },
                        )
                        .inner;
                    ui.vertical(|ui| self.input(ui)).inner.labelled_by(label.id)
                })
                .inner
            } else {
                let label = ui.label(caption);
                self.input(ui).labelled_by(label.id)
            };
            let response = response.accessible_name(&self.label);
            super::team_ui::track(ui, &format!("field-{}", self.name), &response);
            response.changed()
        }).inner
    }

    fn input(&mut self, ui: &mut egui::Ui) -> egui::Response {
        let p = design::Palette::new(ui.visuals().dark_mode);
        let compact = ui.spacing().interact_size.y <= 28.0;
        let padding = if compact { 5 } else { 8 };
        let response = match &self.kind {
            Kind::Fingerprint => ui.add(
                egui::Label::new(RichText::new(&self.value).monospace()).selectable(true).wrap(),
            ),
            Kind::ReadOnly => ui.add(
                egui::TextEdit::singleline(&mut self.value.as_str())
                    .margin(egui::Margin::symmetric(11, padding))
                    .text_color(p.secondary)
                    .desired_width(f32::INFINITY),
            ),
            Kind::Long => ui.add(
                egui::TextEdit::multiline(&mut self.value)
                    .margin(egui::Margin::symmetric(11, padding))
                    .desired_width(f32::INFINITY)
                    .desired_rows(if ui.ctx().content_rect().height() < 700.0 { 5 } else { 7 }),
            ),
            Kind::Choice(options) => {
                let selected = options
                    .iter()
                    .find(|(id, _)| id == &self.value)
                    .map_or("Bitte wählen", |(_, label)| label.as_str());
                let width = ui.available_width();
                egui::ComboBox::from_id_salt(&self.name)
                    .width(width)
                    .wrap()
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        // Keep complete choices visible, including the two import modes.
                        ui.set_max_width(width);
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        for (id, label) in options {
                            ui.selectable_value(&mut self.value, id.clone(), label);
                        }
                    })
                    .response
            }
            _ => {
                let secret = matches!(self.kind, Kind::Password);
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.value)
                        .password(secret)
                        .margin(egui::Margin {
                            left: if secret { 36 } else { 11 },
                            right: 11,
                            top: padding,
                            bottom: padding,
                        })
                        .desired_width(f32::INFINITY),
                );
                if secret {
                    clear_secret_history(&response);
                    design::Icon::Lock.paint(
                        ui.painter(),
                        egui::Rect::from_center_size(
                            response.rect.left_center() + egui::vec2(18.0, 0.0),
                            egui::Vec2::splat(17.0),
                        ),
                        if response.has_focus() { p.accent } else { p.secondary },
                    );
                }
                response
            }
        };
        if let Some(hint) = self.hint {
            ui.add(egui::Label::new(RichText::new(hint).small().color(p.secondary)).wrap());
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_description(hint));
        }
        response
    }
}

fn disclosure(ui: &mut egui::Ui, label: &str, open: &mut bool) {
    let expanded = *open;
    let p = design::Palette::new(ui.visuals().dark_mode);
    let arrow = egui::Atom::paint(egui::vec2(12.0, 12.0), move |ui, icon| {
        let center = icon.rect.center();
        let corners = if expanded {
            [(-4.0, -2.0), (0.0, 2.0), (4.0, -2.0)]
        } else {
            [(-2.0, -4.0), (2.0, 0.0), (-2.0, 4.0)]
        };
        let points = corners.map(|(x, y)| center + egui::vec2(x, y));
        ui.painter().add(egui::Shape::line(
            points.to_vec(),
            (1.5, icon.fallback_text_color),
        ));
    });
    let button = ui
        .add(
            egui::Button::new((arrow, RichText::new(label).color(p.accent)))
                .min_size(egui::vec2(ui.available_width(), ui.spacing().interact_size.y))
                .right_text("")
                .frame_when_inactive(false),
        )
        .accessible_name(label);
    if button.clicked() {
        *open = !*open;
    }
    ui.ctx()
        .accesskit_node_builder(button.id, |node| node.set_expanded(*open));
}

fn form_notice(ui: &mut egui::Ui, notice: &str) {
    dialog_ui::reading_area(ui, |ui| {
        ui.add(egui::Label::new(notice).wrap());
    });
}

pub struct Form {
    pub(super) vault_options: Option<super::vault_tools::CredentialOptions>,
    pub id: u64,
    pub generator: Option<Generator>,
    pub rdp_gateways: std::collections::HashMap<String, (String, u64)>,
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
    error: String,
    error_revision: u64,
    pub notice: Option<String>,
    repository_server: Option<String>,
    pub edit_requested: bool,
    pub invitation_request: Option<Value>,
    pub invitation_preview: Option<(String, String)>,
    pub inventory: Option<super::inventory_ui::InventoryDraft>,
}
pub struct Generator {
    expanded: bool,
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
            expanded: false,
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
            vault_options: None,
            generator: None,
            rdp_gateways: Default::default(),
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
            error_revision: 0,
            notice: None,
            repository_server: None,
            edit_requested: false,
            invitation_request: None,
            invitation_preview: None,
            inventory: None,
        }
    }
    pub fn field(mut self, name: &str, label: &str, value: impl ToString, kind: Kind) -> Self {
        self.fields.push(Field {
            name: name.into(),
            label: label.into(),
            value: value.to_string(),
            kind,
            advanced: false,
            section: None,
            hint: None,
        });
        self
    }
    pub fn from_entity(title: &str, method: &str, entity: &str, data: Value) -> Self {
        let mut form = Self::new(title, method);
        form.entity = entity.into();
        form.data = data;
        form
    }
    pub fn input(self, name: &str, label: &str, kind: Kind) -> Self {
        let value = match &self.data[name] {
            Value::Number(n) => n.to_string(),
            Value::Array(a) => a
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", "),
            _ => s(&self.data, name),
        };
        self.field(name, label, value, kind)
    }
    /// Assign a heading to the field that begins a group.
    pub fn starts_section(mut self, title: &'static str) -> Self {
        self.fields
            .last_mut()
            .expect("heading requires a field")
            .section = Some(title);
        self
    }
    pub fn hint(mut self, hint: &'static str) -> Self {
        self.fields.last_mut().expect("hint requires a field").hint = Some(hint);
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
    pub fn report_error(&mut self, message: String) {
        self.error = message;
        self.error_revision += 1;
    }
    pub fn ui(&mut self, ui: &mut egui::Ui, snapshot: &Value) {
        let compact = ui.spacing().interact_size.y <= 28.0;
        design::dialog_header(ui, &self.title);
        let error_space = if self.error.is_empty() { 0.0 } else { 80.0 };
        let max_height = (ui.ctx().content_rect().height() - 208.0 - error_space).max(64.0);
        egui::ScrollArea::vertical().id_salt(self.id).max_height(max_height).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = if compact { 7.0 } else { 10.0 };
            if self.method == "save-server" && self.entity == "server"
                && self.data.get("id").is_none() && self.data["role"] != "RD-Gateway"
            {
                rdp_import::button(self, ui);
            }
            let assignment = self.method == "assign-key" && self.args["remove"] != true;
            if let Some(notice) = &self.notice && !assignment {
                form_notice(ui, notice);
            }
            let mut toggle_shown = false;
            let mut protocol_change = None;
            let mut show_key = true;
            let mut gateway = String::new();
            let mut changed_gateway = false;
            let mut stored_rdp = false;
            for field in &mut self.fields {
                if stored_rdp && matches!(field.name.as_str(), "username" | "password") {
                    if field.name == "password" { field.value.zeroize(); }
                    continue;
                }
                if field.name == "keyId" && !show_key {
                    continue;
                }
                if field.advanced && !toggle_shown {
                    let label = if self.method == "save-credential" { "Repository und Dienst-URL" } else { "Zugang und weitere Angaben" };
                    ui.push_id("advanced-fields-toggle", |ui| disclosure(ui, label, &mut self.advanced));
                    toggle_shown = true;
                }
                if !field.advanced || self.advanced {
                    if self.method == "rdp-open" && field.name == "credentialId" {
                        field.ui(ui);
                        stored_rdp = !field.value.is_empty();
                    } else if self.method == "save-rdp-profile" && field.name == "gatewayId" {
                        let before = field.value.clone();
                        field.ui(ui);
                        gateway = field.value.clone();
                        changed_gateway = before != gateway;
                    } else if self.method == "save-rdp-profile" && field.name == "gatewayCredentialId" {
                        if changed_gateway || gateway.is_empty() { field.value.clear(); }
                        if !gateway.is_empty() {
                            super::rdp_tabs::gateway_choices(field, snapshot, &gateway);
                            field.ui(ui);
                        }
                    } else if self.method == "save-server" && field.name == "protocol" {
                        let before = field.value.clone();
                        field.ui(ui);
                        show_key = field.value == "SSH";
                        if field.value != before {
                            self.confirmed = false;
                            protocol_change = Some((before, field.value.clone()));
                        }
                    } else {
                        if field.name == "port" && let Some((before, after)) = &protocol_change {
                            field.value = port_after_switch(&field.value, before, after).into();
                        }
                        if field.ui(ui) && self.method == "save-server"
                            && matches!(field.name.as_str(), "name" | "host" | "port" | "user")
                        {
                            self.confirmed = false;
                        }
                    }
                }
            }
            if let Some(options) = &mut self.vault_options {
                options.ui(ui, snapshot, &self.fields);
            }
            if let Some(inventory) = &mut self.inventory && inventory.ui(ui, snapshot) {
                self.confirmed = false;
            }
            if let Some(generator) = &mut self.generator {
                ui.push_id("form-generator", |ui| disclosure(ui, "Passwort erzeugen", &mut generator.expanded));
                if generator.expanded {
                    dialog_ui::reading_area(ui, |ui| {
                        ui.checkbox(&mut generator.vnc, "Klassisches VNC: 8 ASCII-Zeichen");
                        ui.add_enabled_ui(!generator.vnc, |ui| {
                            ui.horizontal(|ui| {
                                let label = ui.label("Länge");
                                ui.add(egui::DragValue::new(&mut generator.length).range(8..=256))
                                    .labelled_by(label.id);
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.checkbox(&mut generator.lower, "a–z");
                                ui.checkbox(&mut generator.upper, "A–Z");
                                ui.checkbox(&mut generator.digits, "0–9");
                                ui.checkbox(&mut generator.symbols, "Sonderzeichen");
                            });
                        });
                        let button = egui::Button::new((
                            design::Icon::Key.atom(16.0),
                            "Neues Passwort ins Formular einsetzen",
                        ));
                        if ui.add(button).clicked() {
                            self.generate_request = Some(json!({"requestId":self.id,"length":generator.length,
                                "lower":generator.lower,"upper":generator.upper,"digits":generator.digits,
                                "symbols":generator.symbols,"vnc":generator.vnc}));
                        }
                        ui.label(RichText::new(
                            "Erst beim Speichern wird das Passwort in den Zugang übernommen. Das Passwort auf dem Server bleibt unverändert.",
                        ).small().weak());
                    });
                }
            }
            if assignment {
                self.sync_repository_choices(snapshot);
                super::vault_ui::review_assignment(self, snapshot);
                if let Some(notice) = &self.notice {
                    form_notice(ui, notice);
                }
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
                let ready = self.inventory.as_ref().is_none_or(|inventory| inventory.preview.is_some())
                    && (!assignment || self.args["expectedKeyId"].is_string());
                dialog_ui::reading_area(ui, |ui| {
                    ui.add_enabled(ready, egui::Checkbox::new(&mut self.confirmed, text));
                });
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
            // A second failed submission can have the same message. Give each
            // failure one live node and keep it stable on subsequent repaints.
            egui::ScrollArea::vertical()
                .id_salt(("form-error-scroll", self.id))
                .max_height(72.0)
                .show(ui, |ui| {
                    ui.push_id(("form-error", self.id, self.error_revision), |ui| {
                        let color = ui.visuals().error_fg_color;
                        let error = ui.add(egui::Label::new(RichText::new(&self.error).color(color)).wrap());
                        ui.ctx().accesskit_node_builder(error.id, |node| {
                            node.set_role(egui::Role::Alert);
                            node.set_label(self.error.as_str());
                            node.set_live(egui::accesskit::Live::Assertive);
                        });
                    });
                });
        }
    }
    pub fn submit_label(&self) -> &'static str {
        if matches!(self.method.as_str(), "rdp-record" | "rdp-snapshot") {
            "Speicherort wählen"
        } else if self.method == "rdp-paste" {
            "Einmal einfügen"
        } else if self.method == "quick-rdp" || self.method == "rdp-open" {
            "RDP verbinden"
        } else if self.method == "team-create" {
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
        if self.method == "save-server" && self.confirmation.is_some() {
            if !self.confirmed {
                return Err("Bitte die übernommenen Verbindungsdaten zuerst prüfen.".into());
            }
            if data["protocol"] == "RDP" {
                super::rdp::target(&data)?;
            }
        }
        let mut args = self.args.clone();
        if let Some(options) = &self.vault_options {
            options.apply(&mut data, &mut args)?;
        }
        if let Some(inventory) = &self.inventory {
            let preview = inventory.preview.as_ref().ok_or("Inventarvorschau zuerst prüfen.")?;
            args["inventory"] = inventory.selection();
            args["inventoryDigest"] = preview["digest"].clone();
        }
        if self.entity.is_empty() {
            for (k, v) in data.as_object_mut().unwrap() {
                args[k] = v.take();
            }
        } else {
            args[&self.entity] = data;
        }
        if self.method == "rdp-open" {
            if args["quick"] == true { super::rdp::target(&args)?; }
            if s(&args, "credentialId").is_empty() {
                if s(&args, "username").trim().is_empty() || args["password"].as_str().is_none_or(str::is_empty) {
                    return Err("Für diese Anmeldung Benutzername und Passwort eingeben.".into());
                }
            } else if let Some(fields) = args.as_object_mut() {
                fields.remove("password");
                fields.remove("username");
            }
        }
        if self.method == "save-rdp-profile" && self.confirmation.is_none() {
            let gateway = s(&args, "gatewayId");
            if gateway.is_empty() {
                args["gatewayCredentialId"] = json!("");
            } else {
                let (host, port) = self.rdp_gateways.get(&gateway).ok_or("Bitte das RD-Gateway erneut auswählen.")?;
                args["gatewayHost"] = json!(host);
                args["gatewayPort"] = json!(port);
            }
            args["fingerprint"] = json!(s(&args, "fingerprint").replace([' ', ':', '-'], ""));
        }
        if self.confirmation.is_some() && self.method != "save-server" {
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
fn port_after_switch<'a>(port: &'a str, before: &str, after: &str) -> &'a str {
    let default = |protocol: &str| match protocol {
        "RDP" => "3389",
        "HTTPS" => "443",
        _ => "22",
    };
    if before != after && (port.is_empty() || port == default(before)) {
        default(after)
    } else {
        port
    }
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
    .input("project", "Sammlung", Kind::Text).starts_section("Inventar")
    .input("environment", "Umgebung", Kind::Text)
    .input("os", "Betriebssystem", Kind::Text)
    .input("role", "Rolle", Kind::Text)
    .input("purpose", "Zweck", Kind::Text)
    .input("owner", "Verantwortlich", Kind::Text)
    .input("network", "Netzwerk / VPN", Kind::Text)
    .input("services", "Dienste, durch Komma getrennt", Kind::Text);
    for f in form.fields.iter_mut().skip(4) {
        f.advanced = true;
    }
    form.advanced = editing;
    form
}

impl Form {
    pub fn sync_repository_choices(&mut self, snapshot: &Value) {
        if !matches!(self.method.as_str(), "assign-key" | "save-credential") {
            return;
        }
        let Some(server_id) = self.fields.iter().find(|f| f.name == "serverId").map(|f| f.value.as_str()) else {
            return;
        };
        if self.repository_server.as_deref() == Some(server_id) {
            return;
        }
        let server_id = server_id.to_owned();
        let none_label = if self.method == "assign-key" { "SSH-Zugang des Servers" } else { "Nicht zugeordnet" };
        let mut choices = vec![(String::new(), none_label.into())];
        if let Some(server) = snapshot["servers"].as_array().and_then(|servers|
            servers.iter().find(|s| s["id"] == server_id))
            && let Some(repositories) = server["repositories"].as_array()
        {
            choices.extend(repositories.iter().map(|repo| (s(repo, "id"), s(repo, "name"))));
        }
        if let Some(field) = self.fields.iter_mut().find(|f| f.name == "repositoryId") {
            if self.repository_server.is_some() || !choices.iter().any(|(id, _)| id == &field.value) {
                field.value.clear();
            }
            field.kind = Kind::Choice(choices);
        }
        self.repository_server = Some(server_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_form_error_is_announced_once_even_when_the_message_repeats() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::fonts::definitions());
        ctx.enable_accesskit();
        let mut form = Form::new("Server", "save-server");
        let alert = |form: &mut Form| {
            let mut output = ctx.run_ui(Default::default(), |ui| form.ui(ui, &Value::Null));
            output.textures_delta.clear();
            let tree = output.platform_output.accesskit_update.unwrap();
            let mut alerts = tree.nodes.into_iter().filter(|(_, node)| {
                node.live() == Some(egui::accesskit::Live::Assertive)
            });
            let result = alerts.next().map(|(id, node)| {
                assert_eq!(node.role(), egui::Role::Alert);
                (id, node.label().unwrap().to_owned())
            });
            assert!(alerts.next().is_none());
            result
        };
        assert!(alert(&mut form).is_none());
        form.report_error("Port: ganze Zahl eingeben.".into());
        let first = alert(&mut form).unwrap();
        assert_eq!(first.1, "Port: ganze Zahl eingeben.");
        assert_eq!(alert(&mut form).unwrap(), first);
        form.report_error(first.1.clone());
        let repeated = alert(&mut form).unwrap();
        assert_eq!(repeated.1, first.1);
        assert_ne!(repeated.0, first.0);
        form.report_error("Servername ist bereits vergeben.".into());
        let changed = alert(&mut form).unwrap();
        assert_ne!(changed.0, repeated.0);
        assert_eq!(changed.1, "Servername ist bereits vergeben.");
    }

    #[test]
    fn protocol_and_port_are_visible_on_create_and_keep_custom_ports() {
        let form = server(Value::Null, &Value::Null);
        for name in ["protocol", "port"] {
            assert!(form.fields.iter().any(|f| f.name == name && !f.advanced));
        }
        assert_eq!(port_after_switch("22", "SSH", "RDP"), "3389");
        assert_eq!(port_after_switch("3389", "RDP", "SSH"), "22");
        assert_eq!(port_after_switch("", "SSH", "RDP"), "3389");
        assert_eq!(port_after_switch("3333", "SSH", "RDP"), "3333");
        assert_eq!(port_after_switch("22", "RDP", "RDP"), "22");
    }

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
    fn repositories_follow_server_and_reset_on_change() {
        let snapshot = json!({"servers":[{"id":"one","repositories":[{"id":"a","name":"A"}]},
            {"id":"two","repositories":[{"id":"b","name":"B"}]}]});
        let mut form = Form::new("Zugang", "save-credential")
            .field("serverId", "Server", "one", Kind::Text)
            .field("repositoryId", "Repository", "a", Kind::Choice(vec![]));
        form.sync_repository_choices(&snapshot);
        assert_eq!(form.fields[1].value, "a");
        form.fields[0].value = "two".into();
        form.sync_repository_choices(&snapshot);
        assert!(form.fields[1].value.is_empty());
        let Kind::Choice(choices) = &form.fields[1].kind else { panic!() };
        assert_eq!(choices.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["", "b"]);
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
