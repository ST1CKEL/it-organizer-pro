//! Uses metadata from the unlocked workspace. TOTP seeds, old passwords and
//! imported records never travel back to the UI as part of a snapshot.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, PartialEq, Eq, Clone, Copy, Debug)]
pub(super) enum Review {
    #[default]
    All,
    Weak,
    Reused,
    Due,
    Otp,
}

fn metadata<'a>(snapshot: &'a Value, c: &Value) -> &'a Value {
    &snapshot["credentialHealth"][c["id"].as_str().unwrap_or_default()]
}

fn matches_review(review: Review, health: &Value, today: &str) -> bool {
    match review {
        Review::All => true,
        Review::Weak => matches!(health["strength"].as_u64(), Some(0 | 1)),
        Review::Reused => health["reused"] == true,
        Review::Due => health["remindOn"]
            .as_str()
            .is_some_and(|date| !date.is_empty() && date <= today),
        Review::Otp => health["hasTotp"] == true,
    }
}

fn display_date(value: &str) -> String {
    let parts: Vec<_> = value.split('-').collect();
    if let [year, month, day] = parts.as_slice() {
        format!("{day}.{month}.{year}")
    } else {
        value.to_owned()
    }
}

fn strength(health: &Value) -> Option<&'static str> {
    match health["strength"].as_u64()? {
        0 => Some("Sehr schwach"),
        1 => Some("Schwach"),
        2 => Some("Mittel"),
        3 => Some("Stark"),
        _ => None,
    }
}

pub(super) struct CredentialOptions {
    expires: String,
    days: u32,
    seed: zeroize::Zeroizing<String>,
    has_totp: bool,
    remove_totp: bool,
    has_history: bool,
    clear_history: bool,
    original: BTreeSet<String>,
    shared: BTreeSet<String>,
    confirmed: bool,
}

impl CredentialOptions {
    pub fn new(snapshot: &Value, c: &Value) -> Self {
        let health = metadata(snapshot, c);
        let shared: BTreeSet<String> = c["serverIds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        Self {
            expires: s(c, "expiresOn"),
            days: c["reminderDays"].as_u64().unwrap_or(14) as u32,
            seed: Default::default(),
            has_totp: health["hasTotp"] == true,
            remove_totp: false,
            has_history: health["history"].as_array().is_some_and(|v| !v.is_empty()),
            clear_history: false,
            original: shared.clone(),
            shared,
            confirmed: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, snapshot: &Value, fields: &[forms::Field]) {
        let field = |key| {
            fields
                .iter()
                .find(|f| f.name == key)
                .map_or("", |f| f.value.as_str())
        };
        if field("kind") == "password" && !field("secret").is_empty() {
            ui.small(format!("{} Zeichen · Die lokale Prüfung auf Stärke und Wiederverwendung erfolgt beim Speichern.", field("secret").chars().count()));
        }
        if snapshot["context"]["shared"] == true {
            ui.label("Im Team-Tresor können Mitglieder auch den zweiten Faktor und frühere Passwörter lesen.");
        }
        ui.collapsing("Authenticator, Ablauf und Passwortverlauf", |ui| {
            ui.label(if self.has_totp { "TOTP-Schlüssel ersetzen (leer lassen zum Beibehalten)" } else { "TOTP-Schlüssel (optional)" });
            let response = ui.add(egui::TextEdit::singleline(&mut *self.seed).password(true)
                .desired_width(f32::INFINITY).hint_text("Base32 oder otpauth://totp/…"));
            forms::clear_secret_history(&response);
            ui.small("Der Authenticator erzeugt Einmalcodes lokal. Wer den Tresor öffnen kann, hat dann beide Faktoren.");
            if self.has_totp {
                ui.checkbox(&mut self.remove_totp, "Gespeicherten TOTP-Schlüssel entfernen");
            }
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.label("Gültig bis");
                ui.add(egui::TextEdit::singleline(&mut self.expires).desired_width(115.0).hint_text("JJJJ-MM-TT"));
                if !self.expires.is_empty() && ui.button("Entfernen").clicked() { self.expires.clear(); }
            });
            if !self.expires.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Auf der Startseite");
                    ui.add(egui::DragValue::new(&mut self.days).range(0..=365));
                    ui.label("Tage vor Ablauf erinnern");
                });
            }
            ui.small("Die letzten fünf ersetzten Passwörter bleiben im verschlüsselten Tresor.");
            if self.has_history {
                ui.checkbox(&mut self.clear_history, "Passwortverlauf beim Speichern löschen");
            }
        });
        let primary = field("serverId");
        self.shared.remove(primary);
        let count = self.shared.len();
        egui::CollapsingHeader::new(format!("Weitere Server und Projektgruppen ({count})"))
            .id_salt("vault-assignments").show(ui, |ui| {
            ui.small("Nur ausgewählte Server erhalten eine Zuordnung. Später hinzugefügte Projektmitglieder bleiben unberücksichtigt.");
            if !field("repositoryId").is_empty() {
                ui.label("Für mehrere Server zuerst die Repository-Zuordnung entfernen.");
            }
            let mut groups = BTreeMap::<&str, Vec<&Value>>::new();
            for server in snapshot["servers"].as_array().into_iter().flatten() {
                let id = server["id"].as_str().unwrap_or_default();
                if id.is_empty() || id == primary || (server["archived"] == true && !self.shared.contains(id)) { continue; }
                groups.entry(server["project"].as_str().unwrap_or("Ohne Projekt")).or_default().push(server);
            }
            if groups.is_empty() { ui.weak("Keine weiteren Server vorhanden"); }
            for (project, servers) in groups {
                ui.push_id(project, |ui| {
                    let all = servers.iter().all(|v| self.shared.contains(&s(v, "id")));
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(project);
                        if ui.small_button(if all { "Alle abwählen" } else { "Gruppe auswählen" }).clicked() {
                            for v in &servers {
                                let id = s(v,"id");
                                if all { self.shared.remove(&id); }
                                else if v["archived"] != true { self.shared.insert(id); }
                            }
                            self.confirmed = false;
                        }
                    });
                    for server in servers {
                        let id = s(server,"id");
                        let mut checked = self.shared.contains(&id);
                        let label = format!("{} · {}", s(server, "name"), workspace_ui::endpoint(server));
                        if ui.checkbox(&mut checked, label).changed() {
                            if checked { self.shared.insert(id); } else { self.shared.remove(&id); }
                            self.confirmed = false;
                        }
                    }
                });
            }
        });
        if !self.shared.is_subset(&self.original) {
            ui.checkbox(
                &mut self.confirmed,
                format!(
                    "Diesen Zugang für {} weitere Server zuordnen",
                    self.shared.len()
                ),
            );
        }
    }

    pub fn apply(&self, data: &mut Value, args: &mut Value) -> Result<(), String> {
        if !self.shared.is_subset(&self.original) && !self.confirmed {
            return Err("Die Zuordnung zu weiteren Servern bestätigen.".into());
        }
        if self.shared.len() > 256 || !self.shared.is_empty() && !s(data, "repositoryId").is_empty()
        {
            return Err("Bis zu 256 weitere Server ohne Repository auswählen.".into());
        }
        data["expiresOn"] = json!(self.expires.trim());
        data["reminderDays"] = json!(self.days);
        data["serverIds"] = json!(self.shared);
        data["totp"] = json!(self.seed.as_str());
        args["confirmSharing"] = json!(self.confirmed);
        args["clearHistory"] = json!(self.clear_history);
        args["removeTotp"] = json!(self.remove_totp);
        Ok(())
    }
}

impl App {
    pub(super) fn vault_matches(&self, c: &Value) -> bool {
        matches_review(
            self.vault_selection.review,
            metadata(&self.snapshot, c),
            self.status["today"].as_str().unwrap_or_default(),
        )
    }

    pub(super) fn expiry_reminders(&mut self, ui: &mut egui::Ui) {
        let today = self.status["today"].as_str().unwrap_or_default();
        let count = self.snapshot["credentialHealth"]
            .as_object()
            .into_iter()
            .flat_map(|map| map.values())
            .filter(|health| matches_review(Review::Due, health, today))
            .count();
        if count == 0 {
            return;
        }
        let label = if count == 1 {
            "Ein Zugang läuft bald ab oder ist abgelaufen".into()
        } else {
            format!("{count} Zugänge laufen bald ab oder sind abgelaufen")
        };
        ui.horizontal_wrapped(|ui| {
            ui.strong(label);
            if ui.button("Zugänge prüfen").clicked() {
                self.section = Section::AllCredentials;
                self.credential_kind.clear();
                self.credential_server.clear();
                self.search.credentials.clear();
                self.vault_selection.review = Review::Due;
            }
        });
        ui.add_space(8.0);
    }

    pub(super) fn vault_toolbar(&mut self, ui: &mut egui::Ui, id: &str) {
        let today = self.status["today"].as_str().unwrap_or_default();
        let global = id.is_empty();
        let mut counts = [0usize; 5];
        let filters = [
            (Review::All, "Alle"),
            (Review::Weak, "Schwach"),
            (Review::Reused, "Mehrfach verwendet"),
            (Review::Due, "Ablauf"),
            (Review::Otp, "TOTP"),
        ];
        for c in self.snapshot["credentials"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if !global && !vault_ui::linked_to(c, id) {
                continue;
            }
            let health = metadata(&self.snapshot, c);
            for (n, &(filter, _)) in filters.iter().enumerate() {
                counts[n] += usize::from(matches_review(filter, health, today));
            }
        }
        ui.horizontal_wrapped(|ui| {
            if counts[0] > 0 {
                for ((filter, label), count) in filters.into_iter().zip(counts) {
                    ui.selectable_value(
                        &mut self.vault_selection.review,
                        filter,
                        format!("{label} · {count}"),
                    );
                }
            }
            if global
                && self.can_edit()
                && ui
                    .add_enabled(
                        !self.busy.contains("preview-vault-import"),
                        egui::Button::new("Zugänge importieren"),
                    )
                    .on_hover_text("Klartext-Export aus KeePass, Bitwarden oder Devolutions")
                    .clicked()
                && let Some(file) = rfd::FileDialog::new()
                    .set_title("Klartext-Export aus KeePass, Bitwarden oder Devolutions auswählen")
                    .add_filter("Exportdateien", &["csv", "json", "xml"])
                    .pick_file()
            {
                self.call(
                    "preview-vault-import",
                    json!({"path":file.to_string_lossy()}),
                );
            }
        });
    }

    pub(super) fn vault_badges(&self, c: &Value, subtitle: &mut String) {
        let health = metadata(&self.snapshot, c);
        if matches_review(Review::Weak, health, "") {
            subtitle.push_str(" · Schwach");
        }
        if health["reused"] == true {
            subtitle.push_str(" · Mehrfach verwendet");
        }
        if health["hasTotp"] == true {
            subtitle.push_str(" · TOTP");
        }
        if let Some(expires) = c["expiresOn"].as_str().filter(|v| !v.is_empty()) {
            subtitle.push_str(&format!(" · Ablauf {}", display_date(expires)));
        }
        if let Some(ids) = c["serverIds"].as_array().filter(|v| !v.is_empty()) {
            subtitle.push_str(&format!(" · {} weitere Server", ids.len()));
        }
    }

    pub(super) fn vault_details(&mut self, ui: &mut egui::Ui, c: &Value) {
        let h = metadata(&self.snapshot, c);
        let mut reveal = None;
        let mut otp = false;
        ui.horizontal_wrapped(|ui| {
            if let Some(label) = strength(h) {
                ui.label(format!("Stärke · {label}")).on_hover_text(
                    "Lokale Schätzung anhand von Länge, Vielfalt und bekannten Mustern.",
                );
            }
            if h["reused"] == true {
                ui.strong("Gleiches Passwort in mehreren Zugängen");
            }
            if let Some(expires) = c["expiresOn"].as_str().filter(|v| !v.is_empty()) {
                let today = self.status["today"].as_str().unwrap_or_default();
                let title = if expires < today {
                    "Abgelaufen am"
                } else {
                    "Gültig bis"
                };
                ui.label(format!("{title} {}", display_date(expires)));
            }
            if h["hasTotp"] == true {
                let button = ui.add_enabled(
                    !self.busy.contains("totp-code"),
                    egui::Button::new("TOTP-Code anzeigen"),
                );
                #[cfg(feature = "ui-test")]
                ui.ctx().data_mut(|d| {
                    d.insert_temp(
                        egui::Id::unique("vault-totp-visible"),
                        ui.clip_rect().contains_rect(button.rect),
                    )
                });
                otp = button.clicked();
            }
        });
        if let Some(ids) = c["serverIds"].as_array().filter(|v| !v.is_empty()) {
            ui.horizontal_wrapped(|ui| {
                ui.weak("Weitere Server");
                for v in self.snapshot["servers"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|v| ids.contains(&v["id"]))
                {
                    if ui.link(s(v, "name")).clicked() {
                        self.selected = s(v, "id");
                        self.section = Section::Credentials;
                    }
                }
            });
        }
        if let Some(entries) = h["history"].as_array().filter(|v| !v.is_empty()) {
            ui.collapsing(format!("Passwortverlauf ({})", entries.len()), |ui| {
                for entry in entries {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("Ersetzt am {}", s(entry, "label")));
                        if ui
                            .add_enabled(
                                !self.busy.contains("reveal-credential"),
                                egui::Button::new("Anzeigen"),
                            )
                            .clicked()
                        {
                            reveal =
                                Some(json!({"id": c["id"], "replacedAt": entry["replacedAt"]}));
                        }
                    });
                }
            });
        }
        if otp {
            self.call("totp-code", json!({"id":c["id"]}));
        }
        if let Some(args) = reveal {
            self.copy_requested = false;
            self.call("reveal-credential", args);
        }
    }

    pub(super) fn show_totp(&mut self, mut value: Value) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        let until = Duration::from_secs(value["validUntil"].as_u64().unwrap_or_default());
        let remaining = until.saturating_sub(now);
        if remaining.is_zero() {
            self.error = "Code bereits abgelaufen. Einen neuen Code anfordern.".into();
            return;
        }
        if let Value::String(code) = value["value"].take() {
            self.vault_selection.code = true;
            self.secret.zeroize();
            self.secret = code;
            self.secret_until = Instant::now() + remaining.min(Duration::from_secs(300));
        }
    }

    pub(super) fn confirm_vault_import(&mut self, summary: &Value) {
        if self.has_dialog() || !self.can_edit() {
            self.error = "Bitte die Importvorschau erneut öffnen.".into();
            return;
        }
        let confirmation = if self.snapshot["context"]["shared"] == true {
            format!(
                "In den Team-Tresor „{}“ importieren. Alle Mitglieder mit Lesezugriff können die Passwörter und TOTP-Codes verwenden.",
                s(&self.snapshot["context"], "name")
            )
        } else {
            "In meinen persönlichen Tresor importieren.".to_owned()
        };
        let mut form = Form::new("Zugänge importieren", "apply-vault-import")
            .args(json!({"id":summary["id"]}))
            .confirm(&confirmation);
        form.notice = Some(format!(
            "{}\nNeue Zugänge · {}\nDavon mit TOTP · {}\nDuplikate · {}\nÜbersprungene Einträge · {}\nAusgelassene Zusatzfelder · {}\n\nNeue Zugänge erhalten keine Serverzuordnung. Bestehende Einträge bleiben unverändert. Bei Webadressen entfällt der Pfad. Die Originaldatei bleibt im Klartext auf dem Gerät.",
            s(summary, "format"),
            summary["added"],
            summary["totp"],
            summary["duplicates"],
            summary["skipped"],
            summary["omitted"]
        ));
        self.form = Some(form);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reviews_use_only_per_vault_metadata_and_include_the_start_of_the_reminder() {
        let c = json!({"id":"a","kind":"password"});
        let snapshot = json!({"credentialHealth":{"a":{"strength":1,"reused":true,"hasTotp":true,"remindOn":"2028-02-29"}}});
        let h = metadata(&snapshot, &c);
        for review in [Review::Weak, Review::Reused, Review::Otp] {
            assert!(matches_review(review, h, ""));
            assert!(!matches_review(review, &Value::Null, ""));
        }
        assert!(!matches_review(Review::Due, h, "2028-02-28"));
        assert!(matches_review(Review::Due, h, "2028-02-29"));
        assert!(matches_review(Review::Due, h, "2028-03-01"));
        assert_eq!(display_date("2028-02-29"), "29.02.2028");
    }

    #[test]
    fn additional_servers_require_explicit_confirmation_and_repository_is_exclusive() {
        let mut options = CredentialOptions::new(&Value::Null, &json!({}));
        options.shared.insert("web".into());
        let mut args = json!({});
        let mut data = json!({"serverId":"db"});
        assert!(options.apply(&mut data, &mut args).is_err());
        options.confirmed = true;
        options.apply(&mut data, &mut args).unwrap();
        assert_eq!(data["serverIds"], json!(["web"]));
        assert_eq!(args["confirmSharing"], true);
        data["repositoryId"] = json!("repo");
        assert!(options.apply(&mut data, &mut args).is_err());
    }

    #[test]
    fn editing_preserves_expiry_and_existing_otp_without_sending_the_seed_to_the_form() {
        let snapshot =
            json!({"credentialHealth":{"a":{"hasTotp":true,"history":[{"replacedAt":123}]}}});
        let c = json!({"id":"a","expiresOn":"2028-03-01","reminderDays":7,"serverIds":["remote"]});
        let mut form = Form::from_entity(
            "Zugang speichern",
            "save-credential",
            "credential",
            c.clone(),
        );
        form.vault_options = Some(CredentialOptions::new(&snapshot, &c));
        let out = form.payload().unwrap();
        assert_eq!(out["credential"]["expiresOn"], "2028-03-01");
        assert_eq!(out["credential"]["reminderDays"], 7);
        assert_eq!(out["credential"]["totp"], "");
        assert_eq!(out["removeTotp"], false);
        assert_eq!(out["clearHistory"], false);
        assert_eq!(out["credential"]["serverIds"], json!(["remote"]));
    }
}
