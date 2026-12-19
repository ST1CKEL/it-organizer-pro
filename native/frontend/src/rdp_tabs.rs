//! Each RDP desktop owns its texture, input state and backend session.
//! Saved credentials and their decryption stay in the backend.
use super::*;
use crate::vnc_pointer::{InputEvent, VncInput};
#[path = "rdp_record.rs"]
mod recording;
#[path = "rdp_split.rs"]
mod split;
use recording::{Recording, Snapshot};

#[derive(Default)]
pub(super) struct Tabs {
    pub tabs: Vec<Desktop>,
    diagnosis: Option<rdp_diagnosis::Notice>,
    next_request: u64,
    pub fullscreen: bool,
    split: Option<split::Split>,
}

pub(super) struct Desktop {
    pub server: String,
    quick: Option<Value>,
    display: Display,
    monitor: u8,
    retry: Option<Value>,
    retry_at: Option<Instant>,
    reconnect: bool,
    recording: Option<Recording>,
    snapshot: Option<Snapshot>,
    view_only: bool,
    target: Value,
    // Unlike the per-attempt request, this ID survives an automatic reconnect.
    pub(super) tab_id: u64,
    pub(super) request: u64,
    pub(super) session: String,
    texture: Option<egui::TextureHandle>,
    input: VncInput,
    encoder: Encoder,
    opening_since: Instant,
    poll: Instant,
}

fn opening_status(elapsed: Duration, gateway: bool) -> String {
    let seconds = elapsed.as_secs();
    if seconds < 5 {
        "Verbindung wird aufgebaut …".into()
    } else if gateway && seconds >= 40 {
        format!("Verbindungsaufbau seit {seconds} s · MFA schon bestätigt? Bitte weiter warten.")
    } else if gateway {
        format!("Verbindungsaufbau seit {seconds} s · Bestätige nur die aktuelle MFA-Anfrage.")
    } else {
        format!("Verbindungsaufbau seit {seconds} s")
    }
}

impl Desktop {
    pub(super) fn is_recording(&self) -> bool {
        self.recording.is_some()
    }
}

impl Tabs {
    pub fn quick_server(&self, id: &str) -> Option<&Value> {
        self.tabs.iter().find(|t| t.server == id)?.quick.as_ref()
    }
    pub fn contains(&self, id: &str) -> bool {
        self.tabs.iter().any(|tab| tab.server == id)
    }
    pub fn has_session(&self, session: &str) -> bool {
        !session.is_empty() && self.tabs.iter().any(|tab| tab.session == session)
    }
}

fn binding(server: &Value) -> Value {
    json!([
        server["host"],
        server["port"],
        server["user"],
        server["rdp"]
    ])
}

fn server_in<'a>(snapshot: &'a Value, id: &str) -> Option<&'a Value> {
    snapshot["servers"]
        .as_array()?
        .iter()
        .find(|s| s["id"] == id && s["archived"] != true)
}

fn passwords(snapshot: &Value, id: &str) -> Vec<(String, String)> {
    vault_ui::credentials_for(snapshot, id)
        .filter(|c| c["kind"] == "password" && s(c, "repositoryId").is_empty())
        .map(|c| {
            let mut label = s(c, "name");
            if let Some(user) = c["username"].as_str().filter(|u| !u.is_empty()) {
                label.push_str(" · ");
                label.push_str(user);
            }
            (s(c, "id"), label)
        })
        .collect()
}

pub(super) fn gateway(v: &Value) -> bool {
    v["protocol"] == "HTTPS"
        && v["archived"] != true
        && s(v, "role").eq_ignore_ascii_case("RD-Gateway")
}

fn profile(server: &Value) -> Value {
    let p = &server["rdp"];
    json!({"id": server["id"], "host": server["host"], "port":server["port"], "credentialId": s(p,"credentialId"), "gatewayId": s(p,"gatewayId"),
           "gatewayCredentialId": s(p,"gatewayCredentialId"), "fingerprint": s(p,"fingerprint")})
}

// Explicitly copy only the endpoint. A temporary identity, one-off certificate
// decision or login must never migrate into a saved or shared server profile.
fn quick_server_form(server: &Value, snapshot: &Value) -> Form {
    let mut form = forms::server(
        json!({"protocol":"RDP","host":server["host"],"port":server["port"],"name":server["host"],
               "user":"","project":"Meine Server","environment":"Unbekannt","services":[]}),
        snapshot,
    );
    form.notice = Some("Nur Adresse und Port werden aus der Schnellverbindung übernommen. Prüfe den Namen und den aktuellen Arbeitsbereich vor dem Speichern. Anmeldung und Zertifikat bleiben getrennt.".into());
    form
}

fn settings_form(server: &Value, snapshot: &Value) -> Form {
    let p = profile(server);
    let mut credentials = vec![("".into(), "Bei jeder Verbindung eingeben".into())];
    credentials.extend(passwords(snapshot, &s(server, "id")));
    let mut gateways = vec![("".into(), "Direkt verbinden".into())];
    gateways.extend(
        snapshot["servers"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|v| gateway(v))
            .map(|v| {
                (
                    s(v, "id"),
                    format!("{} · {}", s(v, "name"), workspace_ui::endpoint(v)),
                )
            }),
    );
    let mut form = Form::new("RDP-Profil bearbeiten", "save-rdp-profile")
        .args(json!({"id":server["id"],"host":server["host"],"port":server["port"]}))
        .field("credentialId","Serverzugang",s(&p,"credentialId"),Kind::Choice(credentials))
        .hint("Für die automatische Anmeldung einen Passwort-Eintrag dieses Servers auswählen.")
        .field("gatewayId","RD-Gateway",s(&p,"gatewayId"),Kind::Choice(gateways))
        .field("gatewayCredentialId","Gateway-Zugang",s(&p,"gatewayCredentialId"),Kind::Choice(vec![]))
        .field("fingerprint","SHA-256",s(&p,"fingerprint"),Kind::Text)
        .hint(if cfg!(windows) {
            "Optionaler SHA-256-Fingerabdruck mit 64 Hexadezimalzeichen. Windows prüft immer die Zertifikatskette, den Hostnamen und den Sperrstatus."
        } else {
            "Optionaler Fingerabdruck des Serverzertifikats mit 64 Hexadezimalzeichen. Ohne Vorgabe gelten Zertifikatskette und Hostname."
        });
    form.rdp_gateways = snapshot["servers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|v| gateway(v))
        .map(|v| {
            (
                s(v, "id"),
                (s(v, "host"), v["port"].as_u64().unwrap_or(443)),
            )
        })
        .collect();
    form.notice = Some(workspace_ui::endpoint(server));
    form
}

pub(super) fn gateway_choices(field: &mut forms::Field, snapshot: &Value, gateway: &str) {
    let mut options = passwords(snapshot, gateway);
    let title = if options.is_empty() {
        "Zuerst ein Passwort beim Gateway anlegen"
    } else {
        "Passwort des Gateways auswählen"
    };
    options.insert(0, ("".into(), title.into()));
    field.kind = Kind::Choice(options);
}

fn connection_args(server: &Value, snapshot: &Value) -> Value {
    let mut args = json!({"id":server["id"],"host":server["host"],"port":server["port"],
        "gatewayHost":"","gatewayPort":0});
    if let Some(g) = server_in(snapshot, &s(&server["rdp"], "gatewayId")) {
        args["gatewayHost"] = g["host"].clone();
        args["gatewayPort"] = g["port"].clone();
    }
    args
}

fn readable_fingerprint(hash: &str) -> String {
    hash.as_bytes()
        .chunks(8)
        .map(String::from_utf8_lossy)
        .collect::<Vec<_>>()
        .join(" ")
}

fn certificate_form(server: &Value, fingerprint: &str) -> Form {
    let mut args = profile(server);
    let previous = s(&args, "fingerprint");
    args["fingerprint"] = json!(fingerprint);
    let mut form = Form::new("RDP-Zertifikat prüfen", "save-rdp-profile")
        .args(args)
        .field(
            "_host",
            "Server",
            workspace_ui::endpoint(server),
            Kind::ReadOnly,
        );
    if !previous.is_empty() {
        form = form.field(
            "_old",
            "Bisheriges SHA-256",
            readable_fingerprint(&previous),
            Kind::Fingerprint,
        );
    }
    form = form.field("_new","SHA-256",readable_fingerprint(fingerprint),Kind::Fingerprint)
        .confirm("Ich habe den vollständigen Fingerabdruck unabhängig verglichen und möchte ihn für diesen Server speichern.");
    form.notice = Some("Die Zertifikatsprüfung hat die Anmeldung gestoppt. Vergleiche den Fingerabdruck direkt am Server oder mit der Administration. Bei Abweichungen abbrechen.".into());
    form
}

impl App {
    pub(super) fn rdp_settings(&mut self, ui: &mut egui::Ui, server: &Value) {
        let p = profile(server);
        let id = s(server, "id");
        let account = passwords(&self.snapshot, &id)
            .into_iter()
            .find(|(k, _)| *k == p["credentialId"]);
        let route = server_in(&self.snapshot, &s(&p, "gatewayId")).map_or_else(
            || "Direkt".into(),
            |g| format!("Über {} · {}", s(g, "name"), workspace_ui::endpoint(g)),
        );
        ui.horizontal_wrapped(|ui| {
            ui.label(route);
            ui.separator();
            ui.label(account.map_or_else(
                || "Manuelle Anmeldung".into(),
                |(_, a)| format!("Automatisch mit {a}"),
            ));
        });
        if !s(&p, "fingerprint").is_empty() {
            ui.small("Serverzertifikat hinterlegt")
                .on_hover_text(s(&p, "fingerprint"));
        }
        if self.snapshot["rdpAvailable"] != true {
            #[cfg(target_os = "linux")]
            ui.weak("RDP im Tab ist nicht verfügbar. Das Linux-Paket ab 1.1.11 enthält FreeRDP. Prüfe OpenSSL 3, zlib und die Ausführung über memfd. Starte die App danach neu. Im externen Client richtest du Gateway und Anmeldung selbst ein.");
            #[cfg(not(target_os = "linux"))]
            ui.weak("Das FreeRDP-Modul fehlt. Im externen Client musst du Gateway und Anmeldung selbst einrichten.");
        }
        if server["archived"] == true {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if self.can_edit() {
                if ui.button("RDP-Profil bearbeiten").clicked() {
                    self.form = Some(settings_form(server, &self.snapshot));
                }
                if ui.button("Passwort hinzufügen").clicked() {
                    self.rdp_password(server);
                }
                if ui.button("RD-Gateway anlegen").clicked() {
                    let mut form = Form::from_entity("RD-Gateway anlegen", "save-server","server",
                        json!({"protocol":"HTTPS","role":"RD-Gateway","project":s(server,"project"),"services":["RD-Gateway"]}))
                        .field("name","Name","",Kind::Text)
                        .field("host","Adresse","",Kind::Text)
                        .field("port","HTTPS-Port",443,Kind::Number)
                        .field("user","Gateway-Konto","",Kind::Text);
                    form.notice = Some("Nach dem Speichern beim Gateway ein Passwort hinzufügen. Danach kannst du es in mehreren RDP-Profilen auswählen.".into());
                    self.form = Some(form);
                }
            }
            if self.snapshot["rdpAvailable"] == true && !self.rdp.contains(&id)
                && ui.button("Mit Optionen verbinden …").clicked()
            {
                self.form = Some(login_form(server, &self.snapshot));
            }
            if ui.button("Zugänge anzeigen").clicked() {
                self.search.credentials.clear();
                self.section = Section::Credentials;
            }
            if s(&p, "gatewayId").is_empty() && s(&p, "fingerprint").is_empty() && ui.button("Extern öffnen")
                .on_hover_text("Nur Adresse und Port übergeben. Die Sitzung bleibt beim Sperren des Tresors geöffnet.")
                .clicked() {
                self.external_rdp(server);
            }
        });
    }

    pub(super) fn rdp_password(&mut self, server: &Value) {
        self.credential_form(json!({"kind":"password", "serverId":server["id"],"username":s(server,"user"),
            "name":format!("{} · {}",if gateway(server) {"Gateway"} else {"RDP"},s(server,"name"))}));
    }

    pub(super) fn open_rdp(&mut self, server: &Value) {
        self.open_rdp_with_binding(server, None);
    }

    pub(super) fn open_rdp_with_binding(&mut self, server: &Value, binding: Option<&Value>) {
        let id = s(server, "id");
        let Ok(_) = rdp::target(server) else {
            self.error = "Gültigen RDP-Server mit Adresse und Port auswählen.".into();
            return;
        };
        if self.rdp.contains(&id) {
            self.enter_remote(Section::Rdp);
            self.selected = id;
        } else if self.snapshot["rdpAvailable"] != true {
            if binding.is_none() && s(&server["rdp"], "gatewayId").is_empty()
                && s(&server["rdp"], "fingerprint").is_empty()
            {
                self.external_rdp(server);
            } else {
                self.error = "Für dieses Profil wird das FreeRDP-Modul benötigt.".into();
            }
        } else if s(&server["rdp"], "credentialId").is_empty() {
            let mut form = login_form(server, &self.snapshot);
            if let Some(binding) = binding {
                form.args["mcpBinding"] = binding.clone();
            }
            self.form = Some(form);
        } else {
            let mut args = connection_args(server, &self.snapshot);
            if let Some(binding) = binding {
                args["mcpBinding"] = binding.clone();
            }
            self.connect_rdp(args);
        }
    }

    pub(super) fn connect_rdp(&mut self, mut args: Value) {
        self.rdp.next_request += 1;
        let request = self.rdp.next_request;
        let quick = args["quick"] == true;
        if quick && s(&args, "id").is_empty() {
            args["id"] = json!(format!("quick-rdp-{request}"));
        }
        let id = s(&args, "id");
        let ephemeral = quick.then(|| {
            json!({"id":id, "name":args["host"], "host":args["host"],
            "port":args["port"],"protocol":"RDP","user":args["username"]})
        });
        let Some(server) = ephemeral
            .as_ref()
            .or_else(|| server_in(&self.snapshot, &id))
        else {
            return;
        };
        if self.rdp.contains(&id) {
            return;
        }
        let display = Display::new(&s(&args, "display"));
        args["layout"] = display.initial();
        let credential = args["credentialId"]
            .as_str()
            .unwrap_or_else(|| server["rdp"]["credentialId"].as_str().unwrap_or(""));
        // Retry state is an allow-list. A manually typed login is never retained.
        let retry = (!quick && !credential.is_empty()).then(|| {
            let mut next = connection_args(server, &self.snapshot);
            next["credentialId"] = json!(credential);
            if let Some(gateway) = args.get("gatewayCredentialId") {
                next["gatewayCredentialId"] = gateway.clone();
            }
            next["layout"] = display.initial();
            next
        });
        let target = binding(server);
        self.rdp.tabs.push(Desktop {
            tab_id: request,
            request,
            server: id.clone(),
            target,
            quick: ephemeral,
            display,
            monitor: 0,
            retry,
            retry_at: None,
            reconnect: false,
            recording: None,
            snapshot: None,
            view_only: false,
            session: String::new(),
            texture: None,
            input: Default::default(),
            encoder: Default::default(),
            opening_since: Instant::now(),
            poll: Instant::now(),
        });
        self.error.clear();
        self.message.clear();
        self.rdp.diagnosis = None;
        self.enter_remote(Section::Rdp);
        self.selected = id;
        if let Some(b) = &self.bridge {
            b.call("rdp-open", args, self.epoch, Some(request));
        }
    }

    pub(super) fn sync_rdp(&mut self) {
        let stale: Vec<_> = self
            .rdp
            .tabs
            .iter()
            .filter(|tab| {
                tab.quick.is_none()
                    && server_in(&self.snapshot, &tab.server)
                        .is_none_or(|s| s["protocol"] != "RDP" || binding(s) != tab.target)
            })
            .map(|t| t.server.clone())
            .collect();
        for id in stale {
            self.close_rdp(&id);
        }
    }

    fn drop_rdp_tab(&mut self, server: &str) {
        let partner = self
            .rdp
            .tabs
            .iter()
            .find(|t| t.server == server)
            .and_then(|t| self.rdp.split?.other(t.tab_id));
        if partner.is_some() {
            self.rdp.change_split(None);
        }
        self.rdp.tabs.retain(|t| t.server != server);
        if self.section == Section::Rdp && self.selected == server {
            if let Some(tab) = self
                .rdp
                .tabs
                .iter()
                .find(|t| Some(t.tab_id) == partner)
                .or_else(|| self.rdp.tabs.last())
            {
                self.selected = tab.server.clone();
            } else {
                self.return_from_session();
            }
        }
    }

    pub(super) fn remove_rdp(&mut self, session: &str) {
        if let Some(t) = self.rdp.tabs.iter().find(|t| t.session == session) {
            self.close_rdp(&t.server.clone());
        }
    }

    pub(super) fn close_rdp(&mut self, server: &str) {
        if let Some(t) = self.rdp.tabs.iter().find(|t| t.server == server) {
            let args = if t.session.is_empty() {
                json!({"id":server})
            } else {
                json!({"sessionId":t.session})
            };
            // Each close addresses a distinct worker, even for simultaneous invalidations.
            if let Some(b) = &self.bridge {
                b.call("rdp-close", args, self.epoch, None);
            }
            self.drop_rdp_tab(server);
        }
    }

    pub(super) fn rdp_failed(
        &mut self,
        request: Option<u64>,
        details: Option<rdp_diagnosis::Details>,
        message: &str,
    ) -> bool {
        let Some(t) = self
            .rdp
            .tabs
            .iter()
            .find(|t| t.session.is_empty() && Some(t.request) == request)
        else {
            return false;
        };
        let server = t.server.clone();
        self.rdp.diagnosis = details.and_then(|details| {
            rdp_diagnosis::Notice::new(
                details,
                t.opening_since.elapsed(),
                message,
                t.quick.is_none().then(|| server.clone()),
            )
        });
        self.drop_rdp_tab(&server);
        true
    }

    pub(super) fn rdp_diagnosis(&mut self, ui: &mut egui::Ui) {
        let Some(notice) = self.rdp.diagnosis.as_ref() else {
            return;
        };
        if !notice.matches(&self.error) {
            self.rdp.diagnosis = None;
            return;
        }
        let server = notice.server.as_deref().and_then(|id| {
            server_in(&self.snapshot, id).filter(|s| {
                s["protocol"] == "RDP"
                    && !self.rdp.contains(id)
                    && self.snapshot["rdpAvailable"] == true
                    && !self.has_dialog()
            })
        });
        match notice.show(ui, server.is_some()) {
            Some(rdp_diagnosis::Action::Copy) => {
                self.copy_text(notice.summary(), false);
                if let Some(notice) = self.rdp.diagnosis.as_mut()
                    && notice.matches(&self.error)
                {
                    notice.copied = true;
                    self.message.clear();
                }
            }
            Some(rdp_diagnosis::Action::Review) => {
                if let Some(server) = server {
                    // Re-resolve the current profile. Never repeat a login or
                    // reuse manually typed credentials from the failed request.
                    self.form = Some(login_form(server, &self.snapshot));
                    self.rdp.diagnosis = None;
                    self.error.clear();
                }
            }
            None => {}
        }
    }

    pub(super) fn rdp_opened(&mut self, request: Option<u64>, v: Value) {
        let Some(t) = self
            .rdp
            .tabs
            .iter_mut()
            .find(|t| t.session.is_empty() && Some(t.request) == request)
        else {
            return;
        };
        let id = t.server.clone();
        if v["id"] == id
            && let Some(session) = v["sessionId"].as_str().filter(|s| !s.is_empty())
        {
            t.session = session.into();
            return;
        }
        if let Some(quick) = &t.quick
            && let Some(cert) = v["certificate"].as_str().filter(|v| v.len() == 64)
            && v["id"] == id
        {
            let form = quick_challenge(quick, cert, t.display.mode);
            self.drop_rdp_tab(&id);
            if !self.has_dialog() {
                self.form = Some(form);
            } else {
                self.error =
                    "Schnellverbindung abgebrochen. Zertifikatsprüfung erforderlich.".into();
            }
            return;
        }
        self.drop_rdp_tab(&id);
        if let Some(cert) = v["certificate"].as_str().filter(|v| v.len() == 64)
            && let Some(server) = server_in(&self.snapshot, &id)
            && v["id"] == id
        {
            if self.can_edit() && !self.has_dialog() {
                self.form = Some(certificate_form(server, cert));
            } else {
                self.error = format!(
                    "RDP-Zertifikat für {} prüfen lassen. SHA-256 {cert}",
                    workspace_ui::endpoint(server)
                );
            }
        } else {
            self.error = "Ungültige Antwort beim Aufbau der RDP-Verbindung.".into();
        }
    }

    pub(super) fn rdp_fullscreen(&mut self, ctx: &egui::Context) -> bool {
        if !self.unlocked || self.section != Section::Rdp || !self.rdp.contains(&self.selected) {
            self.rdp.fullscreen = false;
        } else if !self.has_dialog()
            && !self.commands.open
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F11))
        {
            self.rdp.fullscreen = !self.rdp.fullscreen;
        }
        let active = self.rdp.fullscreen;
        // The egui flag survives clearing a workspace and restores the local window on lock.
        let changed = ctx.data_mut(|d| {
            let id = egui::Id::unique("rdp-fullscreen");
            let previous = d.get_temp::<bool>(id).unwrap_or_default();
            d.insert_temp(id, active);
            previous != active
        });
        if changed {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(active));
        }
        active
    }

    pub(super) fn rdp_consent(&mut self, method: &str, args: &Value) {
        if args["confirmed"] != true || self.section != Section::Rdp {
            return;
        }
        let Some(t) = self.rdp.tabs.iter_mut().find(|t| {
            !t.session.is_empty() && t.session == args["sessionId"] && t.server == self.selected
        }) else {
            return;
        };
        if method == "rdp-snapshot"
            && t.snapshot.is_none()
            && self.rdp.split.is_none()
            && t.monitor == 0
            && let Some(texture) = &t.texture
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Privates Bildschirmfoto speichern")
                .add_filter("PNG-Bild", &["png"])
                .set_file_name("RDP-Bildschirmfoto.png")
                .save_file()
            {
                t.snapshot = Some(Snapshot::new(path.with_extension("png"), texture.size()));
            }
        } else if method == "rdp-record"
            && t.recording.is_none()
            && self.rdp.split.is_none()
            && t.monitor == 0
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Private Bildschirmaufnahme speichern")
                .add_filter("Animiertes GIF", &["gif"])
                .set_file_name("RDP-Aufnahme.gif")
                .save_file()
            {
                match Recording::start(&path.with_extension("gif")) {
                    Ok(r) => t.recording = Some(r),
                    Err(_) => self.error = "Aufnahme konnte nicht angelegt werden. Neuen Dateinamen und Schreibrechte prüfen.".into(),
                }
            }
        } else if method == "rdp-paste" && !t.view_only {
            match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                Ok(mut text) => {
                    let result = paste(&mut t.input, &text);
                    text.zeroize();
                    if !result {
                        self.error = "Nur eine Textzeile mit bis zu 1.024 Zeichen einfügen. Steuerzeichen sind gesperrt.".into();
                    }
                }
                Err(_) => self.error = "Kein Text in der Zwischenablage verfügbar.".into(),
            }
        }
    }

    pub(super) fn rdp_view(&mut self, ui: &mut egui::Ui, server: &Value) {
        let id = s(server, "id");
        let popup = egui::Popup::is_any_open(ui.ctx());
        let editable = self.can_edit();
        let mut close = false;
        let Some(index) = self.rdp.tabs.iter().position(|t| t.server == id) else {
            self.section = Section::Connections;
            return;
        };
        let active = self.rdp.tabs[index].tab_id;
        let mut layout = self.rdp.valid_split(active);
        if layout != self.rdp.split {
            self.rdp.change_split(layout);
        }
        let targets = self
            .rdp
            .tabs
            .iter()
            .filter(|t| t.can_tile())
            .filter_map(|t| {
                let v = t
                    .quick
                    .as_ref()
                    .or_else(|| server_in(&self.snapshot, &t.server))?;
                let name = s(v, "name");
                let name = match self.sessions.rdp_alias(&t.server) {
                    Some(alias) => format!("{alias} · {name}"),
                    None => name,
                };
                Some(split::Target {
                    tab: t.tab_id,
                    name,
                    endpoint: rdp::target(v).unwrap_or_default(),
                })
            })
            .collect::<Vec<_>>();
        let choices = targets
            .iter()
            .filter(|target| target.tab != active)
            .collect::<Vec<_>>();
        let t = &mut self.rdp.tabs[index];
        let opening = t.session.is_empty();
        let target = workspace_ui::endpoint(server);
        ui.horizontal_wrapped(|ui| {
            ui.strong(s(server, "name")).on_hover_text(&target);
            let gateway = server_in(&self.snapshot, &s(&server["rdp"], "gatewayId"));
            if let Some(g) = gateway {
                ui.label(format!("über {}", s(g, "name")));
            }
            if opening {
                ui.spinner();
                if t.retry_at.is_some() {
                    ui.label("Einmaliger Neuversuch in Kürze …");
                } else {
                    ui.label(opening_status(t.opening_since.elapsed(), gateway.is_some()));
                }
            } else {
                if ui.button(if self.rdp.fullscreen { "Fenster" } else { "Vollbild" }).on_hover_text("F11").clicked() {
                    self.rdp.fullscreen = !self.rdp.fullscreen;
                    ui.ctx().request_repaint();
                }
                split::toolbar(ui, t, &choices, &mut layout);
                if t.display.monitors == 2 {
                    for (n,title) in [(0,"Beide"), (1,"Links"), (2,"Rechts")] {
                        if ui.selectable_value(&mut t.monitor, n, title).changed() { t.input.release(); }
                    }
                }
                if let Some(recording) = &t.recording {
                    let secs = recording.started.elapsed().as_secs();
                    if ui.button(egui::RichText::new(format!("● Stopp {secs}s")).color(egui::Color32::LIGHT_RED)).clicked() {
                        t.recording = None;
                        self.message = "Aufnahme beendet. GIF wird abgeschlossen.".into();
                    }
                }
                if ui.checkbox(&mut t.view_only, "Nur ansehen")
                    .on_hover_text("Maus, Tastatur und Einfügen für diese Sitzung lokal sperren.")
                    .changed() && t.view_only
                {
                    t.encoder.stop_input(&mut t.input);
                }
                ui.menu_button("Sitzung", |ui| {
                    if let Some(quick) = &t.quick
                        && ui.add_enabled(editable && t.recording.is_none(), egui::Button::new("Als Server speichern …"))
                            .on_hover_text("Adresse und Port in einen neuen Servereintrag übernehmen.")
                            .on_disabled_hover_text("Erfordert Schreibrechte und eine beendete Aufnahme.")
                            .clicked()
                    {
                        self.form = Some(quick_server_form(quick, &self.snapshot));
                        ui.close();
                    }
                    let can_send = !t.view_only && t.encoder.queued.is_empty() && !t.input.has_events();
                    if ui.add_enabled(can_send, egui::Button::new("Strg+Alt+Entf")).clicked() {
                        chord(&mut t.input, &[0xffe3, 0xffe9, 0xffff]);
                        ui.close();
                    }
                    ui.add_enabled_ui(can_send, |ui| {
                        ui.menu_button("Tastenkombination senden", |ui| {
                            for (label, keys) in SHORTCUTS {
                                if ui.button(*label).clicked() {
                                    chord(&mut t.input, keys);
                                    ui.close();
                                }
                            }
                        });
                    });
                    if ui.add_enabled(can_send, egui::Button::new("Text einmalig einfügen …")).clicked() {
                        let mut form = Form::new("Text an Remotedesktop senden", "rdp-paste")
                            .args(json!({"sessionId":t.session}))
                            .confirm("Ich erlaube, die aktuelle Textzeile einmalig an das aktive Eingabefeld zu senden.");
                        form.notice = Some(format!("Ziel {target}. Vorher den Inhalt der Zwischenablage prüfen. Keine Dateien oder Zeilenumbrüche. Die Gegenstelle erhält keinen Zugriff auf die Zwischenablage."));
                        self.form = Some(form);
                        ui.close();
                    }
                    if t.snapshot.is_none() && t.recording.is_none() && t.texture.is_some()
                        && self.rdp.split.is_none() && t.monitor == 0
                        && ui.button("Bildschirmfoto speichern …").clicked()
                    {
                        let mut form = Form::new("Bildschirmfoto freigeben", "rdp-snapshot")
                            .args(json!({"sessionId":t.session}))
                            .confirm("Ich darf dieses Bildschirmfoto speichern und habe die erforderlichen Einwilligungen eingeholt.");
                        form.notice = Some(format!("Die App speichert das nächste vollständige Bild von {target} als unverschlüsselte PNG-Datei. Auch sichtbare Passwörter und persönliche Daten sind enthalten. Wähle einen privaten Speicherort."));
                        self.form = Some(form);
                        ui.close();
                    }
                    if t.snapshot.is_none() && t.recording.is_none() && t.texture.is_some() && self.rdp.split.is_none() && t.monitor == 0
                        && ui.button("Bildschirm aufnehmen …").clicked()
                    {
                        let mut form = Form::new("Aufnahme freigeben", "rdp-record")
                            .args(json!({"sessionId":t.session}))
                            .confirm("Ich bin zur Aufnahme berechtigt und habe die erforderlichen Einwilligungen eingeholt.");
                        form.notice = Some(format!("Der gesamte Remotedesktop {target} einschließlich sichtbarer Geheimnisse wird lokal als unverschlüsseltes GIF gespeichert. Einen privaten Speicherort wählen. Ohne Ton, maximal 10 Minuten. Die Aufnahme endet bei Sitzungswechsel, Sperre oder Auflösungswechsel."));
                        self.form = Some(form);
                        ui.close();
                    }
                    if t.retry.is_some() {
                        ui.checkbox(&mut t.reconnect, "Bei Netzabbruch einmal neu verbinden");
                    }
                    if let Some(tex) = &t.texture {
                        let [w,h] = tex.size();
                        ui.weak(format!("{w} × {h} Pixel"));
                    }
                    if t.display.monitors == 1 {
                        ui.checkbox(&mut t.display.dynamic, "An Fenstergröße anpassen")
                            .on_hover_text("Fordert eine neue Auflösung an. Ohne Display-Control-Unterstützung skaliert die App lokal.");
                    }
                });
            }
            close = ui.button(if opening { "Abbrechen" } else { "Trennen" }).clicked();
        });
        if close {
            self.close_rdp(&id);
            return;
        }
        // The click closing a popup or moving a pane must stay local, even
        // when the newly displayed desktop covers the same coordinates.
        let controls = !popup && !egui::Popup::is_any_open(ui.ctx()) && layout == self.rdp.split;
        if layout != self.rdp.split {
            self.rdp.change_split(layout);
            ui.ctx().request_repaint();
        }
        if self.has_dialog() || self.commands.open {
            return;
        }
        if let Some(pair) = layout {
            let (next, panes) =
                split::panes(ui, &mut self.rdp.tabs, &targets, active, pair, controls);
            if active != next || panes != layout {
                self.rdp.change_split(panes);
                if let Some(tab) = self.rdp.tabs.iter().find(|t| t.tab_id == next) {
                    self.selected.clone_from(&tab.server);
                }
                ui.ctx().request_repaint();
            }
        } else {
            self.rdp.tabs[index].render(ui, controls, false);
        }
    }

    pub(super) fn poll_rdp(&mut self, ctx: &egui::Context) {
        let visible = self.section == Section::Rdp && !self.has_dialog() && !self.commands.open;
        let busy = self.busy.contains("rdp-io");
        // Expire the one-shot permission when leaving the active desktop.
        let cancelled: Vec<_> = self
            .rdp
            .tabs
            .iter()
            .filter(|t| {
                t.retry_at.is_some_and(|when| {
                    !visible || t.server != self.selected || when.elapsed() > Duration::from_secs(5)
                })
            })
            .map(|t| t.server.clone())
            .collect();
        for id in cancelled {
            self.drop_rdp_tab(&id);
        }
        let mut next: Option<(Instant, usize)> = None;
        for (i, t) in self.rdp.tabs.iter_mut().enumerate() {
            if let Some(when) = t.retry_at
                && visible
                && t.server == self.selected
                && when <= Instant::now()
            {
                if let (Some(b), Some(args)) = (&self.bridge, t.retry.take()) {
                    t.opening_since = Instant::now();
                    b.call("rdp-open", args, self.epoch, Some(t.request));
                }
                t.retry_at = None;
            }
            if t.session.is_empty() {
                continue;
            }
            let active = visible
                && (t.server == self.selected
                    || self.rdp.split.is_some_and(|pair| pair.contains(t.tab_id)));
            if !visible || t.server != self.selected || !ctx.input(|i| i.focused) {
                t.encoder.stop_input(&mut t.input);
            }
            let show_all = active && self.rdp.split.is_none() && t.monitor == 0;
            if t.snapshot.as_ref().is_some_and(|shot| {
                !shot.valid(
                    show_all,
                    t.texture.as_ref().map_or([0, 0], egui::TextureHandle::size),
                )
            }) {
                t.snapshot = None;
                self.message = "Bildschirmfoto abgebrochen.".into();
            }
            if let Some(recording) = &mut t.recording {
                match if show_all {
                    recording.tick()
                } else {
                    Ok(false)
                } {
                    Ok(true) => {}
                    Ok(false) => {
                        self.message = "Aufnahme beendet.".into();
                        t.recording = None;
                    }
                    Err(()) => {
                        self.error = "Fehler beim Schreiben der Aufnahme.".into();
                        t.recording = None;
                    }
                }
            }
            let interval = if active {
                Duration::from_millis(40)
            } else {
                Duration::from_secs(5)
            };
            if active {
                ctx.request_repaint_after(
                    interval
                        .saturating_sub(t.poll.elapsed())
                        .max(Duration::from_millis(10)),
                );
            }
            if !busy
                && (!t.encoder.queued.is_empty()
                    || t.input.has_events()
                    || t.poll.elapsed() >= interval)
                && next.is_none_or(|(last, _)| t.poll < last)
            {
                next = Some((t.poll, i));
            }
        }
        if let Some((_, i)) = next {
            let t = &mut self.rdp.tabs[i];
            let mut events = t.encoder.batch(&mut t.input);
            // A pending mouse-up can belong to the desktop before a resize.
            if let Some(texture) = &t.texture {
                let [w, h] = texture.size();
                for event in events.iter_mut().filter(|e| e[0] == 1) {
                    event[2] = event[2].min((w - 1) as u16);
                    event[3] = event[3].min((h - 1) as u16);
                }
            }
            t.poll = Instant::now();
            let full = t.snapshot.is_some()
                || t.recording
                    .as_ref()
                    .is_some_and(Recording::needs_full_frame);
            let mut args = json!({"sessionId":t.session,"events":events,"binary":true,"full":full});
            if let Some(layout) = t.display.pending() {
                args["layout"] = layout;
            }
            self.call("rdp-io", args);
        }
    }

    pub(super) fn rdp_frame(
        &mut self,
        ctx: &egui::Context,
        session: &str,
        v: &Value,
        bytes: &[u8],
    ) {
        if v["sessionId"] != session {
            return;
        }
        let visible = self.unlocked
            && self.section == Section::Rdp
            && !self.has_dialog()
            && !self.commands.open
            && self.rdp.split.is_none();
        let Some(t) = self.rdp.tabs.iter_mut().find(|t| t.session == session) else {
            return;
        };
        if v["transportLost"] == true {
            if t.reconnect
                && t.retry.is_some()
                && t.server == self.selected
                && self.section == Section::Rdp
            {
                t.reconnect = false;
                self.rdp.next_request += 1;
                t.request = self.rdp.next_request;
                t.retry_at = Some(Instant::now() + Duration::from_secs(3));
                t.session.clear();
                t.input = Default::default();
                t.encoder = Default::default();
                t.texture = None;
                t.recording = None;
                t.snapshot = None;
                t.display.reset();
            } else {
                self.remove_rdp(session);
                self.error = "RDP-Netzwerkverbindung unterbrochen.".into();
            }
            return;
        }
        if bytes.is_empty() && v["payloadLength"] == 0 {
            return;
        }
        let previous = t.texture.as_ref().map(egui::TextureHandle::size);
        let Some((size, pos, patch)) = validate_patch(v, bytes, previous) else {
            let id = t.server.clone();
            self.close_rdp(&id);
            self.error = "Ungültiges RDP-Bild. Verbindung getrennt.".into();
            return;
        };
        if previous.is_none() {
            t.display.first_frame(size);
        }
        if let Some(recording) = &mut t.recording
            && !recording.update(size, pos, patch, bytes)
        {
            t.recording = None;
            self.message = "Auflösung geändert. Aufnahme beendet.".into();
        }
        if let Some(shot) = t.snapshot.take() {
            if !shot.valid(visible && t.server == self.selected && t.monitor == 0, size) {
                self.message = "Bildschirmfoto abgebrochen.".into();
            } else if patch != size {
                t.snapshot = Some(shot);
            } else if shot.save(bytes).is_ok() {
                self.message = "Bildschirmfoto gespeichert.".into();
            } else {
                self.error = "Bildschirmfoto konnte nicht gespeichert werden. Neuen Dateinamen und Schreibrechte prüfen.".into();
            }
        }
        let image = egui::ColorImage::from_rgba_premultiplied(patch, bytes);
        if let Some(texture) = &mut t.texture {
            if patch == size {
                if previous != Some(size) {
                    t.input.release();
                }
                texture.set(image, egui::TextureOptions::LINEAR);
            } else {
                texture.set_partial(pos, image, egui::TextureOptions::LINEAR);
            }
        } else {
            t.texture = Some(ctx.load_texture(session, image, egui::TextureOptions::LINEAR));
        }
    }
}

type Patch = ([usize; 2], [usize; 2], [usize; 2]);

fn validate_patch(v: &Value, bytes: &[u8], previous: Option<[usize; 2]>) -> Option<Patch> {
    let n = |k: &str| v[k].as_u64().filter(|n| *n <= 8192).map(|n| n as usize);
    let [w, h] = [n("width")?, n("height")?];
    let [x, y, pw, ph] = [n("x")?, n("y")?, n("patchWidth")?, n("patchHeight")?];
    if pw == 0
        || ph == 0
        || w * h > 4_000_000
        || x + pw > w
        || y + ph > h
        || pw * ph * 4 != bytes.len()
        || ([pw, ph] != [w, h] && previous != Some([w, h]))
    {
        return None;
    }
    Some(([w, h], [x, y], [pw, ph]))
}

const SHORTCUTS: &[(&str, &[u32])] = &[
    (
        "Task-Manager · Strg+Umschalt+Esc",
        &[0xffe3, 0xffe1, 0xff1b],
    ),
    ("Fenster wechseln · Alt+Tab", &[0xffe9, 0xff09]),
    ("Desktop zeigen · Win+D", &[0xffeb, b'd' as u32]),
    ("Explorer öffnen · Win+E", &[0xffeb, b'e' as u32]),
    ("Ausführen öffnen · Win+R", &[0xffeb, b'r' as u32]),
    ("Escape · Esc", &[0xff1b]),
];

fn chord(input: &mut VncInput, keys: &[u32]) {
    input.release();
    for &key in keys {
        input.key(key, true);
    }
    for &key in keys.iter().rev() {
        input.key(key, false);
    }
    input.focus_after_shortcut = true;
}

fn paste(input: &mut VncInput, text: &str) -> bool {
    if text.is_empty()
        || text.chars().count() > 1024
        || text
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}'))
        || input.has_events()
    {
        return false;
    }
    input.release();
    for ch in text.chars() {
        let code = 0x01000000 | ch as u32;
        input.key(code, true);
        input.key(code, false);
    }
    true
}

pub(super) fn display_options(form: Form) -> Form {
    form.field(
        "display",
        "Bildschirme",
        "auto",
        Kind::Choice(
            [
                ("auto", "Automatisch anpassen"),
                ("hd", "1280 × 720"),
                ("full", "1920 × 1080"),
                ("dual", "Zwei Monitore · je 1280 × 720"),
            ]
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect(),
        ),
    )
    .hint(
        "Wenn der Server den Auflösungswechsel nicht unterstützt, skaliert die App das Bild lokal.",
    )
}

fn login_form(server: &Value, snapshot: &Value) -> Form {
    let mut form = Form::new("RDP-Anmeldung", "rdp-open").args(connection_args(server, snapshot));
    let mut accounts = passwords(snapshot, &s(server, "id"));
    if !accounts.is_empty() {
        accounts.insert(0, ("".into(), "Einmalig eingeben".into()));
        form = form.field(
            "credentialId",
            "Serverzugang",
            s(&server["rdp"], "credentialId"),
            Kind::Choice(accounts),
        );
    }
    let gateway = s(&server["rdp"], "gatewayId");
    if !gateway.is_empty() {
        form = form.field(
            "gatewayCredentialId",
            "Gateway-Zugang",
            s(&server["rdp"], "gatewayCredentialId"),
            Kind::Choice(passwords(snapshot, &gateway)),
        );
    }
    form = form
        .field("username", "Windows-Konto", s(server, "user"), Kind::Text)
        .hint(r"Benutzername, DOMÄNE\Benutzer oder Benutzer@Domäne")
        .field("password", "Passwort", "", Kind::Password)
        .hint("Gilt nur für diese Sitzung.");
    form.notice = Some(workspace_ui::endpoint(server));
    display_options(form)
}

fn quick_challenge(server: &Value, cert: &str, mode: &str) -> Form {
    Form::new("RDP-Zertifikat prüfen", "rdp-open").args(json!({
        "quick":true,"id":server["id"],"host":server["host"],"port":server["port"],
        "username":server["user"],"protocol":"RDP","display":mode,"fingerprint":cert
    })).field("_host", "Server", workspace_ui::endpoint(server),Kind::ReadOnly)
        .field("_new","SHA-256",readable_fingerprint(cert),Kind::Fingerprint)
        .field("password","Passwort erneut eingeben","",Kind::Password)
        .confirm("Ich habe den vollständigen Fingerabdruck unabhängig verglichen. Nur für diese Verbindung zulassen.")
}

struct Display {
    mode: &'static str,
    monitors: usize,
    dynamic: bool,
    desired: [usize; 2],
    sent: [usize; 2],
    changed: Instant,
    first_image: Option<Instant>,
}

impl Display {
    fn new(mode: &str) -> Self {
        let mode = match mode {
            "dual" => "dual",
            "full" => "full",
            "hd" => "hd",
            _ => "auto",
        };
        Self {
            mode,
            monitors: if mode == "dual" { 2 } else { 1 },
            dynamic: mode == "auto",
            desired: [0; 2],
            sent: [0; 2],
            changed: Instant::now(),
            first_image: None,
        }
    }
    fn initial(&self) -> Value {
        let (w, h) = match self.mode {
            "dual" => (2560, 720),
            "full" => (1920, 1080),
            _ => (1280, 720),
        };
        json!({"width":w,"height":h,"monitors":self.monitors,"dynamic":self.monitors==1})
    }
    fn reset(&mut self) {
        self.first_image = None;
        self.desired = [0; 2];
        self.sent = [0; 2];
        self.changed = Instant::now();
    }
    fn first_frame(&mut self, size: [usize; 2]) {
        // A resumed Windows session may still be starting its remote display
        // driver. Start the settling period at the first image, not at login.
        self.first_image = Some(Instant::now());
        self.sent = size;
    }
    fn observe(&mut self, available: egui::Vec2) {
        if !self.dynamic || !available.is_finite() {
            return;
        }
        let w = available.x.clamp(640.0, 2560.0);
        let h = available.y.clamp(480.0, 1440.0);
        let size = [(w as usize) & !7, (h as usize) & !7];
        if self.desired != size {
            self.desired = size;
            self.changed = Instant::now();
        }
    }
    fn pending(&mut self) -> Option<Value> {
        if !self.dynamic
            || self.desired.contains(&0)
            || self.desired == self.sent
            || self.first_image?.elapsed() < Duration::from_secs(5)
            || self.changed.elapsed() < Duration::from_millis(650)
        {
            return None;
        }
        self.sent = self.desired;
        Some(json!({"width":self.sent[0],"height":self.sent[1],"monitors":self.monitors}))
    }
}

// Reuse the desktop's bounded pointer / focus / drag queue. RDP uses transitions
// for mouse buttons, XT scan codes for shortcuts, and UTF-16 for ordinary text.
#[derive(Default)]
struct Encoder {
    buttons: u8,
    cursor: Option<(u16, u16)>,
    queued: std::collections::VecDeque<[u16; 4]>,
    // Releases for presses already sent, independent of any buffered but unsent input.
    releases: Vec<[u16; 4]>,
    sent_pos: [u16; 2],
}

impl Encoder {
    fn batch(&mut self, input: &mut VncInput) -> Vec<[u16; 4]> {
        if self.queued.is_empty() {
            for event in input.batch() {
                self.encode(event);
            }
        }
        let events: Vec<_> = self.queued.drain(..self.queued.len().min(256)).collect();
        for &[kind, flags, code, y] in &events {
            if kind == 1 {
                self.sent_pos = [code, y];
                let button = flags & 0x7000;
                if button != 0 {
                    self.releases.retain(|e| e[0] != 1 || e[1] != button);
                    if flags & 0x8000 != 0 {
                        self.releases.push([1, button, 0, 0]);
                    }
                }
            } else {
                let up = [kind, flags | 0x8000, code, 0];
                self.releases.retain(|e| e != &up);
                if flags & 0x8000 == 0 {
                    self.releases.push(up);
                }
            }
        }
        events
    }

    fn stop_input(&mut self, input: &mut VncInput) {
        *input = VncInput::default();
        self.queued.clear();
        // Preserve only releases. In particular, never finish typing queued clipboard text.
        for mut up in self.releases.iter().rev().copied() {
            if up[0] == 1 {
                up[2..].copy_from_slice(&self.sent_pos);
            }
            self.queued.push_back(up);
        }
        self.buttons = 0;
        self.cursor = None;
    }
    fn encode(&mut self, event: InputEvent) {
        match event {
            InputEvent::Pointer { x, y, buttons, .. } => {
                let (x, y) = (x as u16, y as u16);
                let changed = buttons ^ self.buttons;
                // Some RDP servers only relocate the pointer on an explicit
                // move event. A touch or first click may arrive without one.
                if changed == 0 || self.cursor != Some((x, y)) {
                    self.queued.push_back([1, 0x0800, x, y]);
                    self.cursor = Some((x, y));
                }
                for (bit, flag) in [(1, 0x1000), (2, 0x4000), (4, 0x2000)] {
                    if changed & bit != 0 {
                        let press = if buttons & bit != 0 { 0x8000 } else { 0 };
                        self.queued.push_back([1, flag | press, x, y]);
                    }
                }
                if buttons & 24 != 0 && changed & 24 != 0 {
                    self.queued.push_back([
                        1,
                        if buttons & 8 != 0 { 0x0278 } else { 0x0388 },
                        x,
                        y,
                    ]);
                }
                self.buttons = buttons;
            }
            InputEvent::Key { code, down } => {
                let flags = if down { 0 } else { 0x8000 };
                if let Some(scan) = scan_code(code) {
                    self.queued
                        .push_back([2, flags | (scan & 0x100), scan & 0xff, 0]);
                } else if down && let Some(ch) = char::from_u32(code & 0x00ff_ffff) {
                    for &unit in ch.encode_utf16(&mut [0; 2]).iter() {
                        self.queued.push_back([3, 0, unit, 0]);
                        self.queued.push_back([3, 0x8000, unit, 0]);
                    }
                }
            }
        }
    }
}

fn scan_code(code: u32) -> Option<u16> {
    Some(match code {
        0xffe1 => 0x2a,
        0xffe3 => 0x1d,
        0xffe9 => 0x38,
        0xffeb => 0x15b,
        0xff1b => 1,
        0xff08 => 14,
        0xff09 => 15,
        0xff0d => 28,
        0xff50 => 0x147,
        0xff51 => 0x14b,
        0xff52 => 0x148,
        0xff53 => 0x14d,
        0xff54 => 0x150,
        0xff55 => 0x149,
        0xff56 => 0x151,
        0xff57 => 0x14f,
        0xff63 => 0x152,
        0xffff => 0x153,
        0xffbe..=0xffc7 => 0x3b + (code - 0xffbe) as u16,
        0xffc8 => 0x57,
        0xffc9 => 0x58,
        0x20 => 0x39,
        _ => {
            let key = u8::try_from(code).ok()?;
            for (base, keys) in [
                (2, b"1234567890".as_slice()),
                (16, b"qwertyuiop"),
                (30, b"asdfghjkl"),
                (44, b"zxcvbnm"),
            ] {
                if let Some(index) = keys.iter().position(|k| *k == key) {
                    return Some(base + index as u16);
                }
            }
            return None;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Value {
        json!({"servers":[
            {"id":"s","host":"desk","protocol":"RDP","port":3389,"rdp":{"credentialId":"pc","gatewayId":"g","gatewayCredentialId":"gc"}},
            {"id":"g","host":"edge","protocol":"HTTPS","role":"RD-Gateway","port":443},
            {"id":"web","host":"web","protocol":"HTTPS","port":443},
            {"id":"old","host":"old","protocol":"HTTPS","role":"RD-Gateway","port":443,"archived":true}],
            "credentials":[
                {"id":"pc","kind":"password","serverId":"s","name":"Server"},
                {"id":"gc","kind":"password","serverId":"g","name":"Gateway"},
                {"id":"tk","kind":"token","serverId":"s"},
                {"id":"git","kind":"password","serverId":"s","repositoryId":"repo"}]})
    }

    #[test]
    fn delayed_open_shows_elapsed_time_and_only_suggests_mfa_for_gateways() {
        assert_eq!(
            opening_status(Duration::from_secs(2), true),
            "Verbindung wird aufgebaut …"
        );
        let waiting = Duration::from_secs(37);
        assert!(opening_status(waiting, true).contains("37 s"));
        assert!(opening_status(waiting, true).contains("MFA"));
        assert!(!opening_status(waiting, false).contains("MFA"));
        let late = Duration::from_secs(46);
        assert!(opening_status(late, true).contains("46 s"));
        assert!(opening_status(late, true).contains("weiter warten"));
        assert!(!opening_status(late, false).contains("MFA"));
    }

    #[test]
    fn saving_quick_session_keeps_only_the_endpoint() {
        let v = json!({"id":"quick-rdp-1","host":"test.example","port":3391,"user":"one-off",
            "password":"unused","rdp":{"fingerprint":"temporary","credentialId":"private"}});
        let mut form = quick_server_form(&v, &sample());
        let payload = form.payload().unwrap();
        let server = &payload["server"];
        assert_eq!(rdp::target(server).unwrap(), "test.example:3391");
        assert_eq!(server["name"], "test.example");
        assert_eq!(server["user"], "");
        for key in [
            "id",
            "password",
            "username",
            "rdp",
            "fingerprint",
            "credentialId",
        ] {
            assert!(server.get(key).is_none());
        }
    }

    #[test]
    fn separate_gateway_and_login_come_from_active_records_only() {
        let v = sample();
        let server = &v["servers"][0];
        let mut f = settings_form(server, &v);
        assert!(team_ui::data_mutation(&f.method) && team_ui::lease_required(&f.method));
        assert_eq!(passwords(&v, "s"), vec![("pc".into(), "Server".into())]);
        assert_eq!(passwords(&v, "g"), vec![("gc".into(), "Gateway".into())]);
        assert_eq!(f.rdp_gateways.len(), 1);
        let mut expected = connection_args(server, &v);
        for name in ["credentialId", "gatewayId", "gatewayCredentialId"] {
            expected[name] = server["rdp"][name].clone();
        }
        expected["fingerprint"] = json!("");
        assert_eq!(f.payload().unwrap(), expected);
        f.fields[1].value = "web".into();
        assert!(f.payload().is_err());
        f.fields[1].value.clear();
        let direct = f.payload().unwrap();
        assert_eq!(direct["gatewayCredentialId"], "");
        assert!(direct.get("gatewayHost").is_none());
    }

    #[test]
    fn fingerprint_confirmation_preserves_profile_and_does_not_connect() {
        let v = sample();
        let server = &v["servers"][0];
        let pin = "ab12".repeat(16);
        let mut form = certificate_form(server, &pin);
        assert_eq!(form.method, "save-rdp-profile");
        assert!(form.confirmation.is_some() && !form.confirmed);
        form.confirmed = true;
        let payload = form.payload().unwrap();
        assert_eq!(payload["fingerprint"], pin);
        assert_eq!(payload["credentialId"], "pc");
        assert_eq!(payload["gatewayCredentialId"], "gc");
        assert_eq!(payload["confirmed"], true);
        assert!(payload.get("_new").is_none());
    }

    #[test]
    fn per_tab_input_releases_buttons_and_extended_keys_in_order() {
        let mut input = VncInput::default();
        input.buttons_at([44, 20], 4);
        input.key(0xffe3, true);
        input.key(0xffff, true);
        input.release();
        let mut encoder = Encoder::default();
        assert_eq!(
            encoder.batch(&mut input),
            vec![
                [1, 0x0800, 44, 20],
                [1, 0xa000, 44, 20],
                [2, 0, 29, 0],
                [2, 0x100, 0x53, 0],
                [1, 0x2000, 44, 20],
                [2, 0x8000, 29, 0],
                [2, 0x8100, 0x53, 0]
            ]
        );
        assert!(encoder.batch(&mut input).is_empty());
        assert_eq!(encoder.buttons, 0);
    }

    #[test]
    fn read_only_retains_only_releases_for_transmitted_input() {
        let mut input = VncInput::default();
        let mut encoder = Encoder::default();
        input.buttons_at([18, 19], 1);
        input.key(0xffe3, true);
        input.key(0xffff, true);
        assert_eq!(encoder.batch(&mut input).len(), 4);
        input.key(0xff09, true);
        encoder.stop_input(&mut input);
        assert_eq!(
            encoder.batch(&mut input),
            vec![
                [2, 0x8100, 0x53, 0],
                [2, 0x8000, 0x1d, 0],
                [1, 0x1000, 18, 19]
            ]
        );
        assert!(encoder.releases.is_empty());
        assert!(paste(&mut input, &"🚀".repeat(300)));
        assert_eq!(encoder.batch(&mut input).len(), 256);
        assert!(!encoder.queued.is_empty());
        encoder.stop_input(&mut input);
        assert!(encoder.batch(&mut input).is_empty());
    }

    #[test]
    fn view_only_renders_without_forwarding_pointer_or_keys() {
        let ctx = egui::Context::default();
        let texture = ctx.load_texture(
            "monitor",
            egui::ColorImage::filled([64, 32], egui::Color32::BLACK),
            egui::TextureOptions::LINEAR,
        );
        let mut input = VncInput::default();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 320.0));
        for pressed in [true, false] {
            let raw = egui::RawInput {
                screen_rect: Some(rect),
                events: vec![
                    egui::Event::PointerMoved(rect.center()),
                    egui::Event::PointerButton {
                        pos: rect.center(),
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                    egui::Event::Text("x".into()),
                ],
                ..Default::default()
            };
            let mut output = ctx.run_ui(raw, |ui| {
                input.desktop_region(ui, &texture, false, 0, true, true);
                assert_eq!(ui.min_rect().size(), rect.size());
            });
            output.textures_delta.clear();
            assert!(!input.has_events());
        }
    }

    #[test]
    fn menu_run_restores_remote_focus_before_escape_without_forwarding_the_click() {
        let ctx = egui::Context::default();
        let texture = ctx.load_texture(
            "desktop",
            egui::ColorImage::filled([160, 90], egui::Color32::BLACK),
            egui::TextureOptions::LINEAR,
        );
        let mut input = VncInput::default();
        let mut encoder = Encoder::default();
        let mut frame = |menu: bool, events| {
            let raw = egui::RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(320., 180.),
                )),
                ..Default::default()
            };
            let mut output = ctx.run_ui(raw, |ui| {
                if menu && ui.ctx().current_pass_index() == 0 {
                    let (_, run) = SHORTCUTS
                        .iter()
                        .find(|(s, _)| s.ends_with("Win+R"))
                        .unwrap();
                    chord(&mut input, run);
                }
                input.desktop_region(ui, &texture, false, 0, true, menu);
            });
            output.textures_delta.clear();
            encoder.batch(&mut input)
        };
        let click = egui::Event::PointerButton {
            pos: egui::pos2(90., 70.),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        };
        assert_eq!(
            frame(true, vec![click]),
            [
                [2, 0x100, 0x5b, 0],
                [2, 0, 0x13, 0],
                [2, 0x8000, 0x13, 0],
                [2, 0x8100, 0x5b, 0],
            ]
        );
        assert!(frame(false, vec![]).is_empty());
        let escape = |pressed| egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: Some(egui::Key::Escape),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        assert_eq!(frame(false, vec![escape(true)]), [[2, 0, 1, 0]]);
        assert_eq!(frame(false, vec![escape(false)]), [[2, 0x8000, 1, 0]]);
        assert!(frame(false, vec![]).is_empty());
        assert!(encoder.releases.is_empty());
    }

    #[test]
    fn shortcuts_press_in_order_and_release_in_reverse() {
        for (_, keys) in SHORTCUTS {
            let mut input = VncInput::default();
            let mut encoder = Encoder::default();
            chord(&mut input, keys);
            let events = encoder.batch(&mut input);
            assert_eq!(events.len(), keys.len() * 2);
            for (i, key) in keys.iter().enumerate() {
                let scan = scan_code(*key).unwrap();
                assert_eq!(events[i], [2, scan & 0x100, scan & 0xff, 0]);
                assert_eq!(
                    events[events.len() - 1 - i],
                    [2, 0x8000 | (scan & 0x100), scan & 0xff, 0]
                );
            }
            assert!(encoder.releases.is_empty());
        }
    }

    #[test]
    fn unicode_input_is_independent_of_keyboard_layout_and_bounded() {
        let mut input = VncInput::default();
        for ch in "zü🚀".repeat(40).chars() {
            let code = 0x01000000 | ch as u32;
            input.key(code, true);
            input.key(code, false);
        }
        let mut encoder = Encoder::default();
        let first = encoder.batch(&mut input);
        assert_eq!(first.len(), 256);
        assert_eq!(
            &first[..6],
            &[
                [3, 0, 122, 0],
                [3, 0x8000, 122, 0],
                [3, 0, 252, 0],
                [3, 0x8000, 252, 0],
                [3, 0, 0xd83d, 0],
                [3, 0x8000, 0xd83d, 0]
            ]
        );
        assert_eq!(encoder.batch(&mut input).len(), 64);
    }

    #[test]
    fn rejects_truncated_and_oversize_desktops() {
        let v = json!({"width":1,"height":1,"x":0,"y":0,"patchWidth":1,"patchHeight":1});
        let data = [1, 2, 3, 255];
        assert_eq!(validate_patch(&v, &data, None).unwrap().0, [1, 1]);
        assert!(validate_patch(&v, &data[..3], None).is_none());
        let mut delta = v;
        delta["width"] = json!(2);
        delta["x"] = json!(1);
        assert!(validate_patch(&delta, &data, None).is_none());
        assert_eq!(
            validate_patch(&delta, &data, Some([2, 1])).unwrap().1,
            [1, 0]
        );
        delta["x"] = json!(2);
        assert!(validate_patch(&delta, &data, Some([2, 1])).is_none());
        delta["width"] = json!(u64::MAX);
        assert!(validate_patch(&delta, &data, None).is_none());
    }

    #[test]
    fn one_off_paste_is_bounded_and_always_uses_unicode() {
        let mut input = VncInput::default();
        assert!(!paste(&mut input, "abc\ndef"));
        assert!(!paste(&mut input, &"a".repeat(1025)));
        assert!(paste(&mut input, "é"));
        assert_eq!(
            Encoder::default().batch(&mut input),
            vec![[3, 0, 233, 0], [3, 0x8000, 233, 0]]
        );
    }

    #[test]
    fn resize_is_coalesced_and_monitor_layout_is_bounded() {
        let mut display = Display::new("auto");
        display.observe(egui::vec2(5120., 2880.));
        display.changed -= Duration::from_secs(40);
        assert!(display.pending().is_none());
        display.first_frame([1280, 720]);
        assert!(display.pending().is_none());
        display.first_image = Some(Instant::now() - Duration::from_secs(6));
        display.observe(egui::vec2(1280., 720.));
        display.changed -= Duration::from_secs(1);
        assert!(display.pending().is_none());
        display.observe(egui::vec2(5120., 2880.));
        assert!(display.pending().is_none());
        display.changed -= Duration::from_secs(1);
        assert_eq!(
            display.pending().unwrap(),
            json!({"width":2560,"height":1440,"monitors":1})
        );
        assert!(display.pending().is_none());
        display.reset();
        display.observe(egui::vec2(800., 600.));
        display.changed -= Duration::from_secs(1);
        assert!(display.pending().is_none());
        assert_eq!(Display::new("dual").initial()["monitors"], 2);
    }

    #[test]
    fn cropped_monitor_preserves_aspect_and_remote_pointer_offset() {
        let ctx = egui::Context::default();
        let image = egui::ColorImage::filled([1280, 360], egui::Color32::BLACK);
        let texture = ctx.load_texture("virtual monitors", image, egui::TextureOptions::LINEAR);
        for (monitor, expected_x) in [(1, 320), (2, 960)] {
            let mut input = VncInput::default();
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 360.0));
            for events in [vec![], vec![egui::Event::PointerMoved(rect.center())]] {
                let raw = egui::RawInput {
                    screen_rect: Some(rect),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(raw, |ui| {
                    input.desktop_region(ui, &texture, false, monitor, true, false);
                    assert_eq!(ui.min_rect().size(), rect.size());
                });
                output.textures_delta.clear();
            }
            assert_eq!(
                Encoder::default().batch(&mut input),
                vec![[1, 0x0800, expected_x, 180]]
            );
        }
    }

    #[test]
    fn multiple_accounts_are_scoped_to_the_chosen_server() {
        let mut v = sample();
        v["credentials"][0]["serverIds"] = json!(["s", "g"]);
        assert_eq!(passwords(&v, "g").len(), 2);
        let mut form = login_form(&v["servers"][0], &v);
        let args = form.payload().unwrap();
        assert_eq!(args["credentialId"], "pc");
        assert_eq!(args["gatewayCredentialId"], "gc");
        assert_eq!(args["display"], "auto");
    }
}
