#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod bridge;
mod commands;
mod comparison_ui;
mod design;
mod fonts;
mod forms;
mod navigation;
mod preferences;
mod search;
mod system_appearance;
mod team_ui;
mod terminal;
mod vault_ui;
mod wire;
mod workspace_ui;
use base64::Engine;
use navigation::{SearchState, Section};
#[cfg(feature = "ui-test")]
mod ui_command_test;
#[cfg(feature = "ui-test")]
mod ui_comparison_test;
#[cfg(feature = "ui-test")]
mod ui_large_rpc_test;
#[cfg(feature = "ui-test")]
mod ui_live_test;
#[cfg(feature = "ui-test")]
mod ui_lock_test;
#[cfg(feature = "ui-test")]
mod ui_team_live;
#[cfg(feature = "ui-test")]
mod ui_team_test;
#[cfg(feature = "ui-test")]
mod ui_test;
#[cfg(feature = "ui-test")]
mod ui_theme_test;
use bridge::Bridge;
use eframe::egui::{self, RichText};
use forms::{Form, Kind, list, s};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    path::PathBuf,
    time::{Duration, Instant},
};
use zeroize::Zeroize;
struct App {
    ssh_connected: bool,
    ssh_server: String,
    ssh_pending: Vec<u8>,
    remote_poll: Instant,
    vnc_connected: bool,
    vnc_server: String,
    vnc_password: String,
    vnc_texture: Option<egui::TextureHandle>,
    vnc_size: [usize; 2],
    vnc_pending: Option<egui::ColorImage>,
    vnc_input: Value,
    vnc_keys: Vec<Value>,
    vnc_modifiers: u8,
    clipboard: Option<arboard::Clipboard>,
    clipboard_owner: Option<([u8; 32], Instant)>,
    #[cfg(feature = "ui-test")]
    test_frames: usize,
    #[cfg(feature = "ui-test")]
    test_started: bool,
    #[cfg(feature = "ui-test")]
    test_captured: bool,
    update: Option<Value>,
    bridge: Option<Bridge>,
    snapshot: Value,
    status: Value,
    selected: String,
    section: Section,
    search: SearchState,
    sidebar_open: bool,
    sidebar_initialized: bool,
    environment: String,
    credential_kind: String,
    credential_server: String,
    copy_requested: bool,
    ssh_session: String,
    vnc_session: String,
    terminal: terminal::Terminal,
    collection: String,
    favorites: bool,
    archived: bool,
    password: String,
    confirm: String,
    error: String,
    message: String,
    form: Option<Form>,
    busy: HashSet<String>,
    last_poll: Instant,
    last_activity: Instant,
    epoch: u64,
    unlocked: bool,
    dark: bool,
    system_appearance: system_appearance::SystemAppearance,
    preferences: preferences::Preferences,
    preferences_dir: PathBuf,
    commands: commands::Commands,
    teams: team_ui::Teams,
    secret: String,
    secret_until: Instant,
    output: Option<(String, String)>,
    pending_preview: Option<Value>,
    scan: Option<Value>,
    show_archived_notes: bool,
}
impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let dir = directories::ProjectDirs::from("de", "StickelbroeckLabs", "ITOrganizerProNative")
            .map(|d| d.config_dir().to_path_buf())
            .unwrap_or_else(std::env::temp_dir);
        let preferences = preferences::Preferences::load(&dir);
        let dark = preferences.theme.dark(cc.egui_ctx.system_theme());
        cc.egui_ctx.set_fonts(fonts::definitions());
        let mut app = Self {
            ssh_connected: false,
            ssh_server: String::new(),
            ssh_pending: Vec::new(),
            remote_poll: Instant::now(),
            vnc_connected: false,
            vnc_server: String::new(),
            vnc_password: String::new(),
            vnc_texture: None,
            vnc_size: [0, 0],
            vnc_pending: None,
            vnc_input: json!({}),
            vnc_keys: Vec::new(),
            vnc_modifiers: 0,
            clipboard: arboard::Clipboard::new().ok(),
            clipboard_owner: None,
            #[cfg(feature = "ui-test")]
            test_frames: 0,
            #[cfg(feature = "ui-test")]
            test_started: false,
            #[cfg(feature = "ui-test")]
            test_captured: false,
            update: None,
            bridge: None,
            snapshot: json!({}),
            status: json!({}),
            selected: String::new(),
            section: "Übersicht".into(),
            search: SearchState::default(),
            sidebar_open: true,
            sidebar_initialized: false,
            environment: String::new(),
            credential_kind: String::new(),
            credential_server: String::new(),
            copy_requested: false,
            ssh_session: String::new(),
            vnc_session: String::new(),
            terminal: terminal::Terminal::default(),
            collection: String::new(),
            favorites: false,
            archived: false,
            password: String::new(),
            confirm: String::new(),
            error: String::new(),
            message: String::new(),
            form: None,
            busy: HashSet::new(),
            last_poll: Instant::now() - Duration::from_secs(10),
            last_activity: Instant::now(),
            epoch: 0,
            unlocked: false,
            dark,
            system_appearance: system_appearance::SystemAppearance::start(cc.egui_ctx.clone()),
            preferences,
            preferences_dir: dir,
            commands: commands::Commands::default(),
            teams: team_ui::Teams::default(),
            secret: String::new(),
            secret_until: Instant::now(),
            output: None,
            pending_preview: None,
            scan: None,
            show_archived_notes: false,
        };
        app.style(&cc.egui_ctx);
        match Bridge::start(cc.egui_ctx.clone()) {
            Ok(b) => app.bridge = Some(b),
            Err(e) => app.error = e,
        }
        app.call("status", json!({}));
        app
    }
    fn style(&self, ctx: &egui::Context) {
        design::apply(
            ctx,
            self.dark,
            self.preferences.density,
            self.preferences.reduce_motion,
        );
    }
    fn save_preferences(&mut self, ctx: &egui::Context) {
        self.dark = self.preferences.theme.dark(self.system_theme(ctx));
        self.style(ctx);
        if let Err(error) = self.preferences.save(&self.preferences_dir) {
            self.error = format!("Anzeigeeinstellungen konnten nicht gespeichert werden: {error}");
        }
    }
    fn system_theme(&self, ctx: &egui::Context) -> Option<egui::Theme> {
        self.system_appearance
            .current()
            .or_else(|| ctx.system_theme())
    }
    fn call(&mut self, method: &str, mut args: Value) {
        if team_ui::data_mutation(method) {
            if !self.can_edit() {
                self.error = "Dieser Arbeitsbereich ist schreibgeschützt. Rolle, Verbindung und unbestätigte Vorgänge unter Arbeitsbereiche prüfen.".into();
                return;
            }
            if args.get("contextId").is_none() {
                let context = &self.snapshot["context"];
                args["contextId"] = json!(if s(context, "id").is_empty() {
                    "local".into()
                } else {
                    s(context, "id")
                });
                args["baseRevision"] = json!(context["revision"].as_u64().unwrap_or(0));
            }
        }
        if let Some(b) = &self.bridge {
            if self.busy.insert(method.into()) {
                b.call(method, args, self.epoch);
            }
        }
    }
    fn clear_clipboard(&mut self) {
        if let (Some((expected, _)), Some(clipboard)) =
            (self.clipboard_owner.take(), self.clipboard.as_mut())
        {
            if let Ok(mut text) = clipboard.get_text() {
                let actual: [u8; 32] = Sha256::digest(text.as_bytes()).into();
                if actual == expected {
                    // Publishing an empty text value also works with clipboard
                    // managers that restore the previous value when ownership is lost.
                    let _ = clipboard.set_text(String::new());
                }
                text.zeroize();
            }
        }
    }
    fn apply_snapshot(&mut self, value: Value) {
        self.unlocked = true;
        self.snapshot = value;
        self.teams.context_invalid = false;
        if self.selected.is_empty()
            || !list(&self.snapshot, "servers")
                .iter()
                .any(|server| s(server, "id") == self.selected)
        {
            self.selected = list(&self.snapshot, "servers")
                .iter()
                .find(|server| server["archived"] != true)
                .map(|server| s(server, "id"))
                .unwrap_or_default();
        }
    }
    fn end_form(&mut self) {
        if let Some(form) = self.form.take() {
            let token = s(&form.args, "editToken");
            if !token.is_empty() {
                self.call("team-edit-end", json!({"editToken":token}));
            }
        }
    }
    fn clear_context(&mut self, keep_form: bool) {
        self.message.clear();
        self.error.clear();
        self.clear_clipboard();
        self.ssh_connected = false;
        self.vnc_connected = false;
        self.ssh_session.clear();
        self.vnc_session.clear();
        self.terminal = terminal::Terminal::default();
        self.copy_requested = false;
        self.ssh_pending.zeroize();
        self.vnc_password.zeroize();
        self.vnc_texture = None;
        self.vnc_pending = None;
        self.vnc_input = json!({});
        self.vnc_keys.clear();
        self.vnc_modifiers = 0;
        self.ssh_server.clear();
        self.vnc_server.clear();
        self.epoch += 1;
        self.busy.clear();
        self.snapshot = json!({});
        self.commands.clear();
        self.search = SearchState::default();
        self.collection.clear();
        self.environment.clear();
        self.credential_server.clear();
        self.credential_kind.clear();
        self.selected.clear();
        if !keep_form {
            self.form = None;
        }
        self.secret.zeroize();
        self.output = None;
        self.scan = None;
        self.pending_preview = None;
        self.teams = team_ui::Teams::default();
        self.teams.context_invalid = true;
    }
    fn clear(&mut self) {
        self.clear_context(false);
        self.unlocked = false;
        self.password.zeroize();
        self.confirm.zeroize();
    }
    fn receive(&mut self) {
        let replies = self
            .bridge
            .as_ref()
            .map(|b| b.rx.try_iter().collect::<Vec<_>>())
            .unwrap_or_default();
        for reply in replies {
            if reply.epoch != self.epoch
                && !matches!(
                    reply.method.as_str(),
                    "fatal" | "locked" | "workspace-changed"
                )
            {
                continue;
            }
            self.busy.remove(&reply.method);
            if !reply.session.is_empty()
                && ((reply.method.starts_with("ssh-") && reply.session != self.ssh_session)
                    || (reply.method.starts_with("vnc-") && reply.session != self.vnc_session))
            {
                continue;
            }
            if reply.method == "ssh-resize" && !self.ssh_connected {
                continue;
            }
            match reply.value {
                Err(e) => {
                    if reply.method.starts_with("team-comparison-") {
                        self.teams.submission = None;
                        if let Some(detail) = &mut self.teams.detail {
                            detail.requested = None;
                        }
                    }
                    if reply.method == "team-edit-end" {
                        continue;
                    }
                    if reply.method == "team-edit-begin" {
                        if self.form.as_ref().is_some_and(|f| f.edit_requested) {
                            self.form = None;
                            self.error = "Der Ausgangsstand hat sich geändert. Formular erneut öffnen; Eingaben waren noch nicht freigegeben.".into();
                            self.call("snapshot", json!({}));
                        }
                        continue;
                    }
                    if reply.method == "team-select" {
                        self.teams.switching = false;
                        self.call("snapshot", json!({}));
                    }
                    if team_ui::data_mutation(&reply.method) || reply.method.starts_with("team-") {
                        self.call("snapshot", json!({}));
                        self.call("status", json!({}));
                    }
                    if reply.method == "reveal-credential" {
                        self.copy_requested = false;
                    }
                    if e.contains("APP_LOCKED") || reply.method == "fatal" {
                        self.clear();
                        if reply.method == "fatal" {
                            // Closing stdin revokes backend grants and sessions as well.
                            self.bridge = None;
                        }
                    }
                    if reply.method == "ssh-io" {
                        self.ssh_connected = false;
                    }
                    if reply.method == "vnc-io" {
                        self.vnc_connected = false;
                    }
                    self.error = e.clone();
                    if let Some(f) = &mut self.form {
                        f.error = e;
                    }
                }
                Ok(v) => match reply.method.as_str() {
                    "workspace-changed" => {
                        if self.teams.switching {
                            self.clear_clipboard();
                            self.secret.zeroize();
                        } else {
                            self.clear_context(true);
                            if let Some(form) = &mut self.form {
                                form.error = "Teamzugang wurde geändert. Deine Eingaben bleiben geöffnet; Rolle und Mitgliedschaft unter Arbeitsbereiche prüfen.".into();
                            }
                            self.call("snapshot", json!({}));
                            self.call("status", json!({}));
                        }
                    }
                    "team-edit-begin" => {
                        if let Some(form) = &mut self.form {
                            if v["requestId"].as_u64() == Some(form.id) {
                                form.args["editToken"] = v["editToken"].clone();
                            } else {
                                self.call("team-edit-end", json!({"editToken":v["editToken"]}));
                            }
                        } else {
                            self.call("team-edit-end", json!({"editToken":v["editToken"]}));
                        }
                    }
                    "team-edit-end" => {}
                    "team-preview-invitation" => {
                        if let Some(form) = &mut self.form {
                            if form.id == v["requestId"].as_u64().unwrap_or(0) {
                                form.invitation_preview =
                                    Some((s(&v, "fingerprint"), s(&v, "address")));
                            }
                        }
                    }
                    "team-prepare" => {
                        self.teams.page = team_ui::WorkspacePage::Spaces;
                        if std::mem::take(&mut self.teams.prepare_create) {
                            self.team_create_form(&v);
                        }
                        self.section = Section::Workspaces;
                        self.call("snapshot", json!({}));
                        self.call("status", json!({}));
                    }
                    "team-create" | "team-join" => {
                        self.teams.page = team_ui::WorkspacePage::Spaces;
                        self.form = None;
                        self.error.clear();
                        self.section = Section::Workspaces;
                        self.message = if reply.method == "team-create" {
                            "Gemeinsamer Arbeitsbereich erstellt. Zum Öffnen auswählen."
                        } else {
                            "Beitritt bestätigt. Zum Öffnen auswählen."
                        }
                        .into();
                        self.call("snapshot", json!({}));
                        self.call("status", json!({}));
                    }
                    "team-invitation-code" => {
                        self.secret.zeroize();
                        self.secret = v.as_str().unwrap_or_default().into();
                        self.secret_until = Instant::now() + Duration::from_secs(15);
                    }
                    "team-compare" => {
                        self.teams.comparison = Some(v);
                        self.teams.choices.clear();
                        self.teams.comparison_entries = false;
                        self.teams.detail = None;
                        self.teams.submission = None;
                        self.section = Section::Workspaces;
                        self.error.clear();
                        self.message.clear();
                        self.call("snapshot", json!({}));
                    }
                    "team-comparison-page" => {
                        if self
                            .teams
                            .comparison
                            .as_ref()
                            .is_some_and(|old| old["comparisonId"] == v["comparisonId"])
                        {
                            self.teams.comparison = Some(v);
                        }
                    }
                    "team-comparison-value" => self.receive_comparison_value(v),
                    "team-comparison-choices" => {
                        if self
                            .teams
                            .comparison
                            .as_ref()
                            .is_some_and(|old| old["comparisonId"] == v["comparisonId"])
                        {
                            self.advance_comparison_submit();
                        }
                    }
                    "team-select"
                    | "team-refresh"
                    | "team-invite"
                    | "team-revoke-member"
                    | "team-cancel-invitation"
                    | "team-resolve"
                    | "team-retry"
                    | "team-discard"
                    | "team-remove" => {
                        self.teams.switching = false;
                        if reply.method != "team-refresh" {
                            self.form = None;
                        }
                        if matches!(reply.method.as_str(), "team-resolve" | "team-discard") {
                            self.teams.comparison = None;
                            self.teams.choices.clear();
                            self.teams.detail = None;
                            self.teams.submission = None;
                        }
                        if reply.method == "team-select" {
                            self.section = Section::Overview;
                        }
                        self.apply_snapshot(v);
                        self.error.clear();
                        self.message = "Arbeitsbereich aktualisiert.".into();
                        self.call("status", json!({}));
                    }
                    "locked" => {
                        self.clear();
                        self.call("status", json!({}));
                    }
                    "status" => {
                        let open = v["workspace"]["unlocked"] == true;
                        if !open && self.unlocked {
                            self.clear();
                        }
                        let changed = open
                            && self.status["workspace"]["catalogRevision"]
                                != v["workspace"]["catalogRevision"];
                        self.status = v;
                        if changed && !self.teams.switching {
                            self.call("snapshot", json!({}));
                        }
                    }
                    "unlock" | "snapshot" => {
                        self.apply_snapshot(v);
                        self.password.zeroize();
                        self.confirm.zeroize();
                        if reply.method == "unlock" {
                            self.error.clear();
                        }
                    }
                    "lock" | "restore-backup" => {
                        self.clear();
                        self.call("status", json!({}));
                    }
                    "ssh-open" => {
                        self.error.clear();
                        self.ssh_connected = true;
                        self.ssh_server = s(&v, "serverId");
                        self.ssh_session = s(&v, "sessionId");
                        self.terminal = terminal::Terminal::default();
                        self.ssh_pending.zeroize();
                    }
                    "ssh-resize" => {}
                    "ssh-io" => {
                        if self.ssh_session == s(&v, "sessionId") {
                            self.ssh_connected = v["connected"] == true;
                            if let Ok(bytes) = base64::engine::general_purpose::STANDARD
                                .decode(s(&v, "outputBase64"))
                            {
                                self.ssh_pending.extend(self.terminal.feed(&bytes));
                            }
                        }
                    }
                    "vnc-open" => {
                        self.error.clear();
                        self.vnc_connected = true;
                        self.vnc_server = s(&v, "serverId");
                        self.vnc_session = s(&v, "sessionId");
                        self.vnc_texture = None;
                        self.vnc_pending = None;
                        self.vnc_keys.clear();
                        self.vnc_modifiers = 0;
                        self.vnc_input = json!({});
                    }
                    "vnc-io" => {
                        if self.vnc_session != s(&v, "sessionId") {
                            continue;
                        }
                        self.vnc_connected = v["connected"] == true;
                        if !s(&v, "error").is_empty() {
                            self.error = s(&v, "error");
                        }
                        if let Some(frame) = v["frame"].as_str() {
                            let width = v["width"].as_u64().unwrap_or(0) as usize;
                            let height = v["height"].as_u64().unwrap_or(0) as usize;
                            if width > 0
                                && height > 0
                                && width.saturating_mul(height) <= 4_000_000
                                && frame.len() == width * height * 8
                            {
                                let bytes: Option<Vec<u8>> = frame
                                    .as_bytes()
                                    .chunks_exact(2)
                                    .map(|b| Some((hex_digit(b[0])? << 4) | hex_digit(b[1])?))
                                    .collect();
                                if let Some(bytes) = bytes {
                                    let image = egui::ColorImage::from_rgba_unmultiplied(
                                        [width, height],
                                        &bytes,
                                    );
                                    if let Some(texture) = &mut self.vnc_texture {
                                        texture.set(image.clone(), egui::TextureOptions::LINEAR);
                                    }
                                    self.vnc_size = [width, height];
                                    if self.vnc_texture.is_none() {
                                        self.vnc_pending = Some(image);
                                    }
                                }
                            }
                        }
                    }
                    "remote-close" | "activity" => {}
                    "save-server" => {
                        self.selected = v.as_str().unwrap_or_default().into();
                        self.section = "Übersicht".into();
                        self.end_form();
                        self.error.clear();
                        self.message = "Server gespeichert.".into();
                        self.call("snapshot", json!({}));
                        self.call("status", json!({}));
                    }
                    "preview-import" | "preview-backup" | "preview-previous" => {
                        self.form = None;
                        self.pending_preview = Some(
                            json!({"kind":if reply.method=="preview-previous"{"preview-backup"}else{&reply.method},"value":v}),
                        );
                    }
                    "host-scan" => {
                        self.scan = Some(v);
                    }
                    "generate-password" => {
                        if let Some(form) = &mut self.form {
                            if v["requestId"].as_u64() == Some(form.id) {
                                if let Some(field) =
                                    form.fields.iter_mut().find(|field| field.name == "secret")
                                {
                                    field.value.zeroize();
                                    field.value = s(&v, "password");
                                }
                            }
                        }
                    }
                    "reveal-credential" => {
                        let value = v.as_str().unwrap_or("").to_owned();
                        if std::mem::take(&mut self.copy_requested) {
                            self.copy_text(value, true);
                        } else {
                            self.secret = value;
                            self.secret_until = Instant::now() + Duration::from_secs(15);
                        }
                    }
                    "check-update" => {
                        self.update = Some(v);
                    }
                    "download-update" => {
                        self.message = s(&v, "message");
                    }
                    "mcp-test" => {
                        self.output = Some((
                            "MCP-Verbindungstest".into(),
                            serde_json::to_string_pretty(&v).unwrap_or_default(),
                        ));
                    }
                    "ssh-test" => {
                        self.output = Some((
                            "Ergebnis der SSH-Prüfung".into(),
                            serde_json::to_string_pretty(&v).unwrap_or_default(),
                        ))
                    }
                    "grant" | "grant-catalog" => {
                        self.form = None;
                        self.output = Some((
                            "KI-Client verbinden".into(),
                            format!(
                                "Diesen MCP-Eintrag im gewählten Client konfigurieren. Die App muss geöffnet und entsperrt bleiben.\n\n{}",
                                serde_json::to_string_pretty(&v["configuration"])
                                    .unwrap_or_default()
                            ),
                        ));
                        self.call("status", json!({}));
                    }
                    "import-ssh" if v.get("servers").is_some() => {
                        if let Some(mut old) = self.form.take() {
                            if let Ok(args) = old.payload() {
                                let mut form = Form::new("SSH-Import prüfen", "import-ssh").args(json!({"text":args["text"]})).confirm("Diese Einträge importieren. Vorhandene Ziele überspringen.");
                                for key in ["contextId", "baseRevision", "editToken"] {
                                    if let Some(value) = args.get(key) {
                                        form.args[key] = value.clone();
                                    }
                                }
                                form.edit_requested = !s(&form.args, "editToken").is_empty();
                                form.notice = Some(format!(
                                    "{}\n\n{}",
                                    list(&v, "servers")
                                        .iter()
                                        .map(|server| format!(
                                            "{} — {}:{}",
                                            s(server, "name"),
                                            s(server, "host"),
                                            server["port"]
                                        ))
                                        .collect::<Vec<_>>()
                                        .join("\n"),
                                    s(&v, "warnings")
                                ));
                                self.form = Some(form);
                            }
                        }
                    }
                    _ => {
                        self.end_form();
                        self.error.clear();
                        self.message =
                            if reply.method.starts_with("export-") || reply.method == "backup" {
                                "Datei erfolgreich geschrieben und abgeschlossen."
                            } else {
                                "Änderung erfolgreich gespeichert."
                            }
                            .into();
                        self.call("snapshot", json!({}));
                        self.call("status", json!({}));
                    }
                },
            }
        }
        if self
            .clipboard_owner
            .is_some_and(|(_, until)| Instant::now() >= until)
        {
            self.clear_clipboard();
        }
        if Instant::now() > self.secret_until {
            self.secret.zeroize();
        }
    }
    fn theme(&mut self, ui: &mut egui::Ui) {
        let before = self.preferences.clone();
        ui.horizontal_wrapped(|ui| {
            for theme in [
                preferences::Theme::System,
                preferences::Theme::Light,
                preferences::Theme::Dark,
            ] {
                let response =
                    ui.selectable_value(&mut self.preferences.theme, theme, theme.label());
                team_ui::track(ui, &format!("theme-{}", theme.label()), &response);
            }
        });
        if self.preferences != before {
            self.save_preferences(ui.ctx());
        }
    }
    fn appearance(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Darstellung und Bedienung")
                .size(20.0)
                .strong(),
        );
        ui.label("Diese Einstellungen gelten für dieses Gerät.");
        ui.strong("Farbschema");
        self.theme(ui);
        let before = self.preferences.clone();
        ui.strong("Abstände");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(
                &mut self.preferences.density,
                preferences::Density::Comfortable,
                "Komfortabel",
            );
            ui.selectable_value(
                &mut self.preferences.density,
                preferences::Density::Compact,
                "Kompakt",
            );
        });
        ui.checkbox(&mut self.preferences.reduce_motion, "Bewegung reduzieren");
        if self.preferences != before {
            self.save_preferences(ui.ctx());
        }
        ui.add_space(8.0);
        ui.strong("Tastatur");
        ui.label("Strg/Cmd + Umschalt + P: Befehle und schnelle Navigation");
        ui.label("Strg/Cmd + K: Serversuche; im Terminal mit Umschalt");
        ui.label("In der Befehlsübersicht: Pfeile zum Auswählen, Eingabe zum Öffnen, Escape zum Schließen.");
    }
    fn brand(&self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.label(RichText::new("IT-Organizer").font(egui::FontId::new(
            22.0,
            egui::FontFamily::Name("Red Hat Medium".into()),
        )));
        ui.weak("Server und Zugänge");
    }
    fn server(&self) -> Value {
        list(&self.snapshot, "servers")
            .into_iter()
            .find(|v| s(v, "id") == self.selected)
            .unwrap_or(Value::Null)
    }
    fn add_server(&mut self) {
        self.form = Some(forms::server(Value::Null, &self.snapshot));
    }
    fn file_form(&mut self, title: &str, method: &str, save: bool, ext: &str, args: Value) {
        let dialog = rfd::FileDialog::new().set_title(title).add_filter(
            ext,
            if ext == "itserver" {
                &["itserver", "itkey"][..]
            } else {
                std::slice::from_ref(&ext)
            },
        );
        let path = if save {
            dialog.save_file()
        } else {
            dialog.pick_file()
        };
        if let Some(path) = path {
            let mut form = Form::new(title, method).field(
                "password",
                "Passphrase für diese Datei",
                "",
                Kind::Password,
            );
            if save {
                form = form.field(
                    "passwordRepeat",
                    "Passphrase wiederholen",
                    "",
                    Kind::Password,
                );
            }
            if args.get("private").is_some() {
                form = form.field(
                    "private",
                    "Private Schlüssel und zugehörige Zugänge",
                    "false",
                    Kind::Bool,
                );
            }
            form.args = args;
            form.args["path"] = json!(path.to_string_lossy());
            self.form = Some(form);
        }
    }
    fn lock_screen(&mut self, ui: &mut egui::Ui) {
        let exists = self.status["workspace"]["exists"]
            .as_bool()
            .unwrap_or(false);
        let busy = self.busy.contains("unlock");
        let ready = !busy
            && self.bridge.is_some()
            && self.status.get("workspace").is_some()
            && !self.has_dialog();
        let top_space = (ui.available_height() - 440.0).max(20.0) / 3.0;
        egui::ScrollArea::vertical().show(ui,|ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(top_space);
                ui.set_max_width(470.0);
                self.brand(ui);
                ui.add_space(20.0);
                self.theme(ui);
                ui.add_space(20.0);
                ui.heading(if exists {"Arbeitsbereich entsperren"} else {"Arbeitsbereich einrichten"});
                ui.label(if exists {"Deine Daten werden nach Eingabe der Master-Passphrase entschlüsselt."} else {"Lege eine Master-Passphrase fest. Danach fügst du deinen ersten eigenen Server hinzu."});
                ui.add_space(16.0);
                let label=ui.label("Master-Passphrase");
                let response=ui.add(egui::TextEdit::singleline(&mut self.password).password(true).desired_width(420.0)).labelled_by(label.id);
                let mut enter=response.lost_focus() && ui.input(|input|input.key_pressed(egui::Key::Enter));
                if ready && !enter && ui.memory(|memory|memory.focused().is_none()) {response.request_focus();}
                #[cfg(feature="ui-test")]
                ui.ctx().data_mut(|data| data.insert_temp(egui::Id::unique("test-lock-password-id"),response.id));
                if !exists {
                    let label=ui.label("Passphrase wiederholen");
                    let confirmation=ui.add(egui::TextEdit::singleline(&mut self.confirm).password(true).desired_width(420.0)).labelled_by(label.id);
                    #[cfg(feature="ui-test")]
                    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::unique("test-lock-confirmation-id"),confirmation.id));
                    enter |= confirmation.lost_focus() && ui.input(|input|input.key_pressed(egui::Key::Enter));
                    ui.small("Mindestens 12 Zeichen. Ohne Passphrase ist eine Wiederherstellung nur aus einer lesbaren Sicherung möglich.");
                }
                let unlock=ui.add_enabled_ui(ready,|ui|design::primary_sized(ui,if exists {"Entsperren"} else {"Arbeitsbereich anlegen"},egui::vec2(420.0,40.0))).inner;
                #[cfg(feature="ui-test")]
                ui.ctx().data_mut(|data| data.insert_temp(egui::Id::unique("test-lock-form-visible"),ui.clip_rect().contains_rect(response.rect) && ui.clip_rect().contains_rect(unlock.rect)));
                let clicked=unlock.clicked();
                if ready && (clicked || enter) {
                    if !exists && self.password!=self.confirm {self.error="Die Passphrasen stimmen nicht überein.".into();}
                    else {self.call("unlock",json!({"password":self.password,"create":!exists}));self.password.zeroize();self.confirm.zeroize();}
                }
                if ui.button("Sicherung wiederherstellen").clicked() {self.file_form("Sicherung öffnen","preview-backup",false,"itbackup",json!({}));}
                if exists && ui.button("Vorherigen Stand prüfen").clicked() {self.form=Some(Form::new("Vorherigen Stand öffnen","preview-previous").field("password","Master-Passphrase dieses Stands","",Kind::Password));}
                if busy {ui.spinner();ui.label("Arbeitsbereich wird entschlüsselt …");}
                if !self.error.is_empty() {ui.colored_label(design::Palette::new(self.dark).danger,&self.error);}
            });
        });
    }
    fn import_key(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("SSH-Schlüssel wählen")
            .pick_file()
        {
            let f = Form::new("SSH-Schlüssel importieren", "import-key")
                .field(
                    "name",
                    "Name",
                    path.file_name().unwrap_or_default().to_string_lossy(),
                    Kind::Text,
                )
                .field(
                    "password",
                    "Schlüssel-Passphrase, falls verschlüsselt",
                    "",
                    Kind::Password,
                );
            self.form=Some(f.args(json!({"path":path.to_string_lossy(),"serverId":if self.section=="Alle Schlüssel"{""}else{&self.selected}})));
        }
    }
    fn note_form(&mut self, n: Value) {
        let f = Form::from_entity(
            "Notiz speichern",
            "save-note",
            "note",
            if n.is_null() { json!({}) } else { n },
        )
        .input("title", "Titel", Kind::Text)
        .input("text", "Dokumentation", Kind::Long);
        self.form = Some(f.args(json!({"serverId":self.selected})));
    }
    fn notes(&mut self, ui: &mut egui::Ui, server: &Value) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Dokumentation");
            if ui.button("Notiz hinzufügen").clicked() {
                self.note_form(Value::Null);
            }
            ui.checkbox(&mut self.show_archived_notes, "Archiv anzeigen");
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.search.notes)
                .hint_text("Dokumentation durchsuchen"),
        );
        let query = search::Query::new(&self.search.notes);
        for n in list(server, "notes") {
            if !query.note(&n) {
                continue;
            }
            if n["archived"] == true && !self.show_archived_notes {
                continue;
            }
            ui.push_id(s(&n, "id"), |ui| {
                ui.add_space(12.0);
                ui.separator();
                ui.heading(s(&n, "title"));
                ui.label(s(&n, "text"));
                ui.weak(s(&n, "date"));
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Bearbeiten").clicked() {
                        self.note_form(n.clone());
                    }
                    if ui
                        .button(if n["archived"] == true {
                            "Wiederherstellen"
                        } else {
                            "Archivieren"
                        })
                        .clicked()
                    {
                        self.call(
                            "archive-note",
                            json!({
                            "serverId":self.selected,"id":n["id"]
                            }),
                        );
                    }
                    if ui.button("Anhang hinzufügen").clicked() {
                        if let Some(path) = rfd::FileDialog::new().pick_file() {
                            self.call("attach",json!({
                                "serverId":self.selected,"noteId":n["id"],"path":path.to_string_lossy()
                            }));
                        }
                    }
                });
                for file in list(&n, "attachments") {
                    ui.horizontal(|ui| {
                        ui.label(s(&file, "name"));
                        if ui.button("Exportieren").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_file_name(s(&file, "name"))
                                .save_file()
                            {
                                self.call(
                                    "export-attachment",
                                    json!({
                                    "id":file["id"],"path":path.to_string_lossy()
                                    }),
                                );
                            }
                        }
                        if ui.button("Entfernen").clicked() {
                            let mut f = Form::new("Anhang entfernen", "remove-attachment")
                                .confirm("Diesen Anhang aus dem Arbeitsbereich entfernen.");
                            f.args = json!({
                            "id":file["id"]
                            });
                            self.form = Some(f);
                        }
                    });
                }
            });
        }
    }
    fn git(&mut self, ui: &mut egui::Ui, server: &Value) {
        ui.horizontal(|ui| {
            ui.heading("Git-Repositories");
            if ui.button("Repository zuordnen").clicked() {
                self.repo_form(json!({"branch":"main","account":"git"}));
            }
        });
        for r in list(server, "repositories") {
            ui.separator();
            ui.strong(s(&r, "name"));
            ui.monospace(s(&r, "remote"));
            ui.label(format!("{} · {}", s(&r, "path"), s(&r, "branch")));
            ui.label(s(&r, "notes"));
            ui.horizontal_wrapped(|ui| {
                if ui.button("Bearbeiten").clicked() {
                    self.repo_form(r.clone());
                }
                if ui.button("Zugang hinzufügen").clicked() {
                    self.credential_form(
                        json!({"serverId":self.selected,"repositoryId":r["id"],"kind":"token"}),
                    );
                }
                if ui.button("Zuordnung entfernen").clicked() {
                    let mut f = Form::new("Git-Zuordnung entfernen", "remove-repository").confirm(
                        "Nur die Zuordnung entfernen. Das entfernte Repository bleibt bestehen.",
                    );
                    f.args = json!({"serverId":self.selected,"id":r["id"]});
                    self.form = Some(f);
                }
            });
        }
        ui.add_space(20.0);
        self.credentials(ui, &self.selected.clone());
    }
    fn repo_form(&mut self, r: Value) {
        let f = Form::from_entity("Repository speichern", "save-repository", "repository", r)
            .input("name", "Name", Kind::Text)
            .input("remote", "Git-Remote ohne Passwort oder Token", Kind::Text)
            .input("path", "Checkout-Pfad auf dem Server", Kind::Text)
            .input("branch", "Branch", Kind::Text)
            .input("account", "Git-Konto", Kind::Text)
            .input(
                "keyId",
                "SSH-Schlüssel",
                forms::options(&self.snapshot, "keys"),
            )
            .input("notes", "Notizen", Kind::Long);
        self.form = Some(f.args(json!({"serverId":self.selected})));
    }
    fn reminders(&mut self, ui: &mut egui::Ui, server: Value) {
        ui.horizontal(|ui| {
            ui.heading("Wartung und Prüfungen");
            if !server.is_null() && ui.button("Termin hinzufügen").clicked() {
                self.reminder_form(
                    json!({"kind":"maintenance","repeatDays":0}),
                    s(&server, "id"),
                );
            }
        });
        let servers = if server.is_null() {
            list(&self.snapshot, "servers")
        } else {
            vec![server]
        };
        for s1 in servers {
            for r in list(&s1, "reminders") {
                ui.separator();
                ui.strong(s(&r, "title"));
                ui.label(format!(
                    "{} · {} · {}",
                    s(&s1, "name"),
                    s(&r, "due"),
                    if r["done"] == true {
                        "Erledigt"
                    } else {
                        "Offen"
                    }
                ));
                ui.horizontal_wrapped(|ui| {
                    if r["done"] != true && ui.button("Erledigt").clicked() {
                        self.call(
                            "complete-reminder",
                            json!({"serverId":s1["id"],"id":r["id"]}),
                        );
                    }
                    if ui.button("Bearbeiten").clicked() {
                        self.reminder_form(r.clone(), s(&s1, "id"));
                    }
                    if ui.button("Löschen").clicked() {
                        let mut f = Form::new("Termin löschen", "delete-reminder")
                            .confirm("Diesen Termin entfernen.");
                        f.args = json!({"serverId":s1["id"],"id":r["id"]});
                        self.form = Some(f);
                    }
                });
            }
        }
    }
    fn reminder_form(&mut self, r: Value, id: String) {
        let f = Form::from_entity("Termin speichern", "save-reminder", "reminder", r)
            .input("title", "Aufgabe", Kind::Text)
            .input(
                "kind",
                "Art",
                Kind::Choice(
                    [
                        ("maintenance", "Wartung"),
                        ("access", "Zugänge prüfen"),
                        ("rotation", "Schlüsselrotation"),
                    ]
                    .map(|(a, b)| (a.into(), b.into()))
                    .into(),
                ),
            )
            .input("due", "Fällig am (JJJJ-MM-TT)", Kind::Text)
            .input("owner", "Verantwortlich", Kind::Text)
            .input(
                "repeatDays",
                "Wiederholung in Tagen, 0 = einmalig",
                Kind::Number,
            );
        self.form = Some(f.args(json!({"serverId":id})));
    }
    fn templates(&mut self, ui: &mut egui::Ui) {
        ui.heading("Servervorlagen");
        for template in list(&self.snapshot, "templates") {
            ui.horizontal(|ui| {
                ui.strong(s(&template, "name"));
                if ui.button("Verwenden").clicked() {
                    let mut server = template.clone();
                    server.as_object_mut().unwrap().remove("id");
                    server["host"] = json!("");
                    server["name"] = json!("");
                    self.form = Some(forms::server(server, &self.snapshot));
                }
                if ui.button("Entfernen").clicked() {
                    self.call("delete-template", json!({"id":template["id"]}));
                }
            });
        }
        ui.weak("Vorlagen enthalten nur Grundeinstellungen. Adressen, Schlüssel, Zugänge und Dokumentation werden nicht kopiert.");
    }
    fn grant_catalog(&mut self) {
        self.form = Some(
            Form::new("Bestandsverwaltung per MCP freigeben", "grant-catalog")
                .field("label", "KI-Client", "Codex", Kind::Text)
                .field("minutes", "Gültigkeit in Minuten (1–60)", 15, Kind::Number),
        );
    }
    fn ai(&mut self, ui: &mut egui::Ui, server: Value) {
        ui.heading("KI-Freigaben");
        ui.label("Codex und Claude Code greifen über den lokalen MCP-Broker zu. Private Schlüssel werden nicht an den KI-Client übergeben. Jede Änderung erfordert eine Einzelbestätigung.");
        if server.is_null() {
            ui.label("Bestandsverwaltung erlaubt Lesen und Importieren aller Servermetadaten und Notizen. Jeder Import benötigt eine Vorschau und deine Bestätigung. Private Schlüssel und Zugangstresor bleiben ausgeschlossen.");
            if ui.button("Bestandsverwaltung per MCP freigeben").clicked() {
                self.grant_catalog();
            }
        }
        if !server.is_null() && ui.button("Für KI freigeben").clicked() {
            let mut f = Form::new("KI-Zugriff freigeben", "grant")
                .field(
                    "label",
                    "KI-Client",
                    "Codex",
                    Kind::Choice(vec![
                        ("Codex".into(), "Codex".into()),
                        ("Claude Code".into(), "Claude Code".into()),
                    ]),
                )
                .field("minutes", "Gültigkeit in Minuten", 15, Kind::Number)
                .field(
                    "scope",
                    "Umfang",
                    "diagnostics",
                    Kind::Choice(vec![
                        ("diagnostics".into(), "Lesende Diagnose".into()),
                        ("git".into(), "Diagnose und Git lesen".into()),
                        (
                            "write".into(),
                            "Zusätzlich Änderungen mit Einzelbestätigung".into(),
                        ),
                    ]),
                );
            f.args = json!({"serverId":self.selected});
            self.form = Some(f);
        }
        for g in list(&self.status["broker"], "grants") {
            if !server.is_null() && g["serverId"] != server["id"] {
                continue;
            }
            ui.separator();
            ui.strong(s(&g, "label"));
            ui.label(format!("Erlaubt: {}", g["scopes"]));
            if ui.button("MCP-Verbindung testen").clicked() {
                self.call("mcp-test", json!({"id":g["id"]}));
            }
            if ui.button("Widerrufen").clicked() {
                self.call("revoke", json!({"id":g["id"]}));
            }
        }
        ui.add_space(15.0);
        ui.heading("Zugriffsprotokoll");
        for entry in list(&self.snapshot, "audit")
            .into_iter()
            .filter(|v| server.is_null() || v["serverId"] == server["id"])
            .take(50)
        {
            ui.horizontal_wrapped(|ui| {
                ui.weak(s(&entry, "at"));
                ui.label(format!(
                    "{}  {}  {}",
                    s(&entry, "client"),
                    s(&entry, "action"),
                    s(&entry, "result")
                ));
            });
        }
        if ui.button("Protokoll exportieren").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name("zugriffsprotokoll.json")
                .save_file()
            {
                self.call("export-audit",json!({"path":path.to_string_lossy(),"id":if server.is_null(){String::new()}else{s(&server,"id")}}));
            }
        }
    }
    fn export_server(&mut self, server: &Value) {
        self.file_form(
            "Server verschlüsselt exportieren",
            "export-server",
            true,
            "itserver",
            json!({"id":server["id"],"private":true}),
        );
    }
    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("Einstellungen");
        ui.add_space(16.0);
        design::surface(ui).show(ui, |ui| self.appearance(ui));
        ui.add_space(24.0);
        ui.strong("Bestandsverwaltung per MCP");
        ui.label("Server, öffentliche Schlüsselzuordnungen und Notizen aus einer KI-Sitzung übernehmen. Gilt für den gesamten Bestand, auch ohne eingerichteten SSH-Zugang. Jeder Import wird mit Vorschau einzeln bestätigt.");
        if ui.button("Bestandsverwaltung per MCP freigeben").clicked() {
            self.grant_catalog();
        }
        ui.add_space(14.0);
        ui.strong("Sicherungen und Systemwechsel");
        ui.label("Die vollständige Sicherung enthält Server, Schlüssel, Zugänge, Dokumentation, Anhänge und Protokolle. KI-Freigaben werden nicht übertragen.");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Sicherung erstellen").clicked() {
                self.file_form(
                    "Komplettsicherung erstellen",
                    "backup",
                    true,
                    "itbackup",
                    json!({}),
                );
            }
            if ui.button("Sicherung prüfen / wiederherstellen").clicked() {
                self.file_form(
                    "Sicherung öffnen",
                    "preview-backup",
                    false,
                    "itbackup",
                    json!({}),
                );
            }
        });
        let settings = self.snapshot["settings"].clone();
        if !s(&settings, "lastBackupPath").is_empty() {
            ui.label(format!(
                "Letzte Sicherung: {}",
                s(&settings, "lastBackupPath")
            ));
        }
        ui.add_space(20.0);
        if ui
            .button("Sperrzeit und automatische Sicherungen")
            .clicked()
        {
            let f = Form::from_entity(
                "Sicherheit und Sicherungsplan",
                "save-settings",
                "settings",
                settings,
            )
            .input(
                "idleMinutes",
                "Automatische Sperre nach Minuten (1–60)",
                Kind::Number,
            )
            .input(
                "backupDirectory",
                "Sicherungsverzeichnis (leer = deaktiviert)",
                Kind::Text,
            )
            .field(
                "backupPassphrase",
                "Sicherungs-Passphrase (leer = beibehalten)",
                "",
                Kind::Password,
            )
            .input(
                "backupHours",
                "Sicherungsintervall in Stunden",
                Kind::Number,
            )
            .input(
                "backupRetention",
                "Anzahl automatischer Sicherungen",
                Kind::Number,
            );
            self.form = Some(f);
        }
        ui.small("Automatische Sicherungen laufen, solange die App geöffnet und entsperrt ist.");
        if ui.button("Master-Passphrase ändern").clicked() {
            self.form = Some(
                Form::new("Master-Passphrase ändern", "change-password")
                    .field("current", "Bisherige Passphrase", "", Kind::Password)
                    .field(
                        "password",
                        "Neue Passphrase (mindestens 12 Zeichen)",
                        "",
                        Kind::Password,
                    ),
            );
        }
        if ui
            .button("Vorherigen verschlüsselten Stand prüfen")
            .clicked()
        {
            self.form = Some(
                Form::new("Vorherigen Stand öffnen", "preview-previous").field(
                    "password",
                    "Master-Passphrase dieses Stands",
                    "",
                    Kind::Password,
                ),
            );
        }
        if ui
            .button("Wiederherstellungsinventar exportieren")
            .clicked()
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name("IT-Organizer-Inventar.json")
                .save_file()
            {
                self.form = Some(Form::new("Inventar exportieren", "export-inventory").args(json!({
                    "path":path.to_string_lossy()
                })).confirm("Serveradressen, Benutzernamen und Fingerprints unverschlüsselt exportieren. Das Inventar enthält keine Passwörter oder privaten Schlüssel."));
            }
        }
        ui.add_space(20.0);
        ui.strong("Updates von stickelbroeck.com");
        if ui.button("Nach signierten Updates suchen").clicked() {
            self.call("check-update", json!({}));
        }
        if let Some(update) = self.update.clone() {
            if update["available"] == true {
                ui.label(format!("Version {} verfügbar", s(&update, "version")));
                ui.label(s(&update, "notes"));
                if ui
                    .button("Geprüftes Installationspaket herunterladen")
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(s(&update, "fileName"))
                        .save_file()
                    {
                        self.call("download-update", json!({"path":path.to_string_lossy()}));
                    }
                }
            } else {
                ui.label(s(&update, "message"));
            }
        }
        ui.small(
            "Der Download wird kryptografisch geprüft. Installation nach dem Schließen der App.",
        );
        let monitor = &self.status["systemLock"];
        if monitor["supported"] == true
            && (monitor["sessionConnected"] != true || monitor["systemConnected"] != true)
        {
            ui.colored_label(ui.visuals().warn_fg_color, "Betriebssystem-Sperrüberwachung ist nicht vollständig verbunden. Die automatische Inaktivitätssperre bleibt aktiv.");
        } else if monitor["supported"] != true {
            ui.label("Auf diesem System ist die Desktop-Sperrüberwachung noch nicht verfügbar. Die App sperrt nach Inaktivität.");
        }
        if !s(&self.status, "backupError").is_empty() {
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("Automatische Sicherung: {}", s(&self.status, "backupError")),
            );
        }
        ui.add_space(25.0);
        ui.strong("IT-Organizer Pro · Stickelbroeck Labs");
        ui.label(format!(
            "Version {} · Native Desktop-Ausgabe",
            env!("CARGO_PKG_VERSION")
        ));
        ui.weak(format!(
            "Datenverzeichnis: {}",
            s(&self.status["workspace"], "directory")
        ));
        ui.small("Sicherungen aus früheren Ausgaben lassen sich oben importieren.");
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(mut form) = self.form.take() {
            let mutation = team_ui::data_mutation(&form.method);
            if mutation && form.args.get("contextId").is_none() {
                let context = &self.snapshot["context"];
                form.args["contextId"] = json!(if s(context, "id").is_empty() {
                    "local".into()
                } else {
                    s(context, "id")
                });
                form.args["baseRevision"] = json!(context["revision"].as_u64().unwrap_or(0));
            }
            let needs_lease =
                team_ui::lease_required(&form.method) && s(&form.args, "contextId") != "local";
            if needs_lease
                && !form.edit_requested
                && !self.busy.contains("team-edit-begin")
                && self.can_edit()
            {
                form.edit_requested = true;
                self.call("team-edit-begin",json!({"requestId":form.id,"contextId":form.args["contextId"],"baseRevision":form.args["baseRevision"]}));
            }
            let awaiting = needs_lease && s(&form.args, "editToken").is_empty();
            let writable = !mutation || self.can_edit();
            let invitation_ready = form.method != "team-join"
                || form
                    .fields
                    .iter()
                    .find(|f| f.name == "invitation")
                    .is_some_and(|f| {
                        form.invitation_preview.as_ref().is_some_and(|(hash, _)| {
                            *hash == format!("{:x}", Sha256::digest(f.value.as_bytes()))
                        })
                    });
            if matches!(form.method.as_str(), "change-password" | "restore-backup")
                && !form.fields.iter().any(|f| f.name == "passwordRepeat")
            {
                form = form.field(
                    "passwordRepeat",
                    "Neue Passphrase wiederholen",
                    "",
                    Kind::Password,
                );
            }
            let mut cancel = false;
            let mut submit = false;
            egui::Modal::new(egui::Id::unique("form"))
                .frame(design::dialog(ctx))
                .show(ctx, |ui| {
                    let busy = self.busy.contains(&form.method);
                    ui.add_enabled_ui(!busy && !awaiting && writable, |ui| {
                        form.ui(ui);
                    });
                    if awaiting && writable {ui.horizontal(|ui|{ui.spinner();ui.label("Ausgangsstand wird gesichert …");});}
                    if !writable {ui.label("Dieser Arbeitsbereich ist schreibgeschützt. Deine Eingaben bleiben erhalten.");}
                    if busy {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Vorgang läuft …");
                        });
                    }
                    ui.horizontal(|ui| {
                        let save = ui
                            .add_enabled_ui(
                                !busy && !awaiting && writable && invitation_ready && (form.confirmation.is_none() || form.confirmed),
                                |ui| design::primary(ui, form.submit_label()),
                            )
                            .inner;
                        team_ui::track(ui,"form-submit",&save);
                        submit=save.clicked();
                        let cancel_button=ui.button(if busy {
                                "Dialog schließen"
                            } else {
                                "Abbrechen"
                            });
                        team_ui::track(ui,"form-cancel",&cancel_button);
                        if cancel_button.clicked() {
                            cancel = true;
                        }
                        if mutation && !s(&self.snapshot["context"],"pending").is_empty() {
                            let review=ui.button("Gespeicherten Entwurf prüfen");team_ui::track(ui,"form-review",&review);
                            if review.clicked(){cancel=true; self.section=Section::Workspaces;self.teams.page=team_ui::WorkspacePage::People;}
                        }
                    });
                    if ui.input_mut(|input| {
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                    }) {
                        cancel = true;
                    }
                });
            if cancel {
                let token = s(&form.args, "editToken");
                if !token.is_empty() {
                    self.call("team-edit-end", json!({"editToken":token}));
                }
            } else {
                if let Some(request) = form.generate_request.take() {
                    self.call("generate-password", request);
                }
                if let Some(request) = form.invitation_request.take() {
                    self.call("team-preview-invitation", request);
                }
                if submit && !self.busy.contains(&form.method) {
                    match form.payload() {
                        Ok(mut args) => {
                            if form.method == "grant" {
                                let scope = s(&args, "scope");
                                args.as_object_mut().unwrap().remove("scope");
                                args["scopes"] = json!(match scope.as_str() {
                                    "write" => vec!["diagnostics", "git", "write"],
                                    "git" => vec!["diagnostics", "git"],
                                    _ => vec!["diagnostics"],
                                });
                            }
                            self.call(&form.method, args);
                        }
                        Err(e) => form.error = e,
                    }
                }
                self.form = Some(form);
            }
            return;
        }
        if let Some(preview) = self.pending_preview.clone() {
            let mut close = false;
            egui::Modal::new(egui::Id::unique("preview")).frame(design::dialog(ctx)).show(ctx,|ui|{
                ui.set_width(500.0);
                ui.heading("Inhalt prüfen");
                let v=&preview["value"];
                ui.label(format!("{} Server · {} Schlüssel · {} private Schlüssel · {} Zugänge · {} Anhänge",list(v,"servers").len(),v["keys"],v["privateKeys"],v["credentials"],v["attachments"]));
                for s1 in list(v,"servers"){
                    ui.label(s(&s1,"name"));

                }
                if s(&preview,"kind")=="preview-backup"{
                    ui.label("Bei einer Wiederherstellung wird der gesamte neue Arbeitsbereich ersetzt. Seine vorherige verschlüsselte Fassung bleibt erhalten.");
                    if ui.button("Wiederherstellung vorbereiten").clicked(){
                        let mut f=Form::new("Arbeitsbereich wiederherstellen","restore-backup").field("password","Neue Master-Passphrase","",Kind::Password).confirm("Aktuellen Datenbestand durch diese Sicherung ersetzen.");
                        f.args=json!({
                            "id":v["id"]
                        });
                        self.form=Some(f);
                        close=true;

                    }
                }else{
                    ui.label(format!("Namenskonflikte: {}",v["conflicts"]));
                    if ui.button("Als neue Einträge importieren").clicked(){
                        self.call("apply-import",json!({
                            "id":v["id"],"mode":"copy"
                        }));
                        close=true;

                    }
                    if ui.button("Vorhandene überspringen").clicked(){
                        self.call("apply-import",json!({
                            "id":v["id"],"mode":"skip"
                        }));
                        close=true;

                    }
                    if ui.button("Ersetzen vorbereiten").clicked(){
                        let mut f=Form::new("Server ersetzen","apply-import").confirm("Betroffene Server vollständig ersetzen. Lokale Notizen und Zuordnungen werden nicht zusammengeführt.");
                        f.args=json!({
                            "id":v["id"],"mode":"replace"
                        });
                        self.form=Some(f);
                        close=true;

                    }
                }
                if ui.button("Schließen").clicked(){
                    close=true;

                }
            });

            if close {
                self.pending_preview = None;
            }
            return;
        }
        if let Some(scan) = self.scan.clone() {
            let mut close = false;
            egui::Modal::new(egui::Id::unique("hostscan"))
                .frame(design::dialog(ctx))
                .show(ctx, |ui| {
                    ui.set_max_width(600.0);
                    ui.heading("Hostschlüssel unabhängig prüfen");
                    ui.label(s(&scan, "notice"));
                    ui.label(format!("{}:{}", s(&scan, "host"), scan["port"]));
                    ui.monospace(s(&scan, "fingerprint"));
                    if ui
                        .button("Fingerprint stimmt mit unabhängigem Zugang überein")
                        .clicked()
                    {
                        self.call(
                        "host-confirm",
                        json!({
                        "scanId":scan["scanId"],"fingerprint":scan["fingerprint"],"confirmed":true
                        }),
                    );
                        close = true;
                    }
                    if ui.button("Abbrechen").clicked() {
                        close = true;
                    }
                });

            if close {
                self.scan = None;
            }
            return;
        }
        if !self.secret.is_empty() {
            let mut close = false;
            egui::Modal::new(egui::Id::unique("secret"))
                .frame(design::dialog(ctx))
                .show(ctx, |ui| {
                    ui.heading("Geheimer Wert");
                    ui.small("Wird nach 15 Sekunden oder beim Schließen ausgeblendet.");
                    ui.add(
                        egui::TextEdit::multiline(&mut self.secret.as_str()).desired_width(460.0),
                    );
                    let copy = ui.button("Für 30 Sekunden kopieren");
                    team_ui::track(ui, "secret-copy", &copy);
                    if copy.clicked() {
                        if let Some(clipboard) = self.clipboard.as_mut() {
                            match clipboard.set_text(self.secret.clone()) {
                                Ok(()) => {
                                    self.clipboard_owner = Some((
                                        Sha256::digest(self.secret.as_bytes()).into(),
                                        Instant::now() + Duration::from_secs(30),
                                    ));
                                }
                                Err(e) => self.error = format!("Zwischenablage: {e}"),
                            }
                        } else {
                            self.error = "Zwischenablage ist nicht verfügbar.".into();
                        }
                    }
                    ui.small("Ein Verlauf deiner System-Zwischenablage kann Kopien behalten.");
                    let close_button = ui.button("Schließen");
                    team_ui::track(ui, "secret-close", &close_button);
                    if close_button.clicked()
                        || ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
                    {
                        close = true;
                    }
                });
            if close {
                self.secret.zeroize();
            }
            return;
        }
        if let Some((title, mut text)) = self.output.clone() {
            let mut close = false;
            egui::Modal::new(egui::Id::unique("output"))
                .frame(design::dialog(ctx))
                .show(ctx, |ui| {
                    ui.set_max_width(700.0);
                    ui.heading(title);
                    egui::ScrollArea::vertical()
                        .max_height(480.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut text)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(640.0),
                            );
                        });
                    if ui.button("Schließen").clicked() {
                        close = true;
                    }
                });
            if close {
                self.output = None;
            }
            return;
        }
        if let Some(p) = list(&self.status["broker"], "pending").first().cloned() {
            egui::Modal::new(egui::Id::unique("approval")).frame(design::dialog(ctx)).show(ctx,|ui|{
                ui.set_max_width(700.0);
                let catalog = s(&p,"kind") == "catalog";
                ui.heading(if catalog { "KI möchte den Bestand aktualisieren" } else { "KI möchte einen Befehl ausführen" });
                ui.label(format!("{} · {}",s(&p,"label"),list(&self.snapshot,"servers").iter().find(|server|server["id"]==p["serverId"]).map(|server|s(server,"name")).unwrap_or_else(||s(&p,"serverId"))));
                ui.label(if catalog { "Prüfe alle Ergänzungen und Änderungen (vorher / nachher). Es werden nur die angezeigten Katalogdaten lokal gespeichert. Die Bestätigung gilt genau einmal." } else { "Prüfe den vollständigen Befehl und mögliche Auswirkungen. Die Freigabe gilt genau einmal." });
                egui::ScrollArea::both().max_height(350.0).show(ui, |ui| {
 ui.monospace(s(&p,"command"));

                });
                ui.horizontal(|ui|{
                    if ui.button("Ablehnen").clicked(){
                        self.call("approve",json!({
                            "id":p["id"],"allow":false
                        }));

                    }
                    if ui.button(if catalog { "Diese Änderungen einmal übernehmen" } else { "Diesen Befehl einmal erlauben" }).clicked(){
                        self.call("approve",json!({
                            "id":p["id"],"allow":true
                        }));

                    }
                });

            });
        }
    }
}
impl Drop for App {
    fn drop(&mut self) {
        self.clear_clipboard();
        self.password.zeroize();
        self.secret.zeroize();
    }
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.receive();
        #[cfg(feature = "ui-test")]
        ui_test::drive(self, ui.ctx());
        let ctx = ui.ctx().clone();
        {
            let dark = self.preferences.theme.dark(self.system_theme(&ctx));
            if dark != self.dark {
                self.dark = dark;
                self.style(&ctx);
            }
        }
        if self.unlocked && !self.has_dialog() && ctx.input(|i| commands::shortcut(&i.events)) {
            ctx.input_mut(|i| {
                i.consume_key(
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                    egui::Key::P,
                );
            });
            self.open_commands(&ctx);
        }
        if self.unlocked
            && !self.commands.open
            && !self.has_dialog()
            && ctx.input(|i| {
                navigation::search_shortcut(
                    &i.events,
                    matches!(self.section, Section::Ssh | Section::Vnc),
                )
            })
        {
            self.sidebar_open = true;
            self.sidebar_initialized = true;
            self.search.focus_requested = true;
            ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("server-search")));
        }
        if self.last_poll.elapsed() > Duration::from_secs(2) {
            self.call("status", json!({}));
            self.last_poll = Instant::now();
        }
        if self.unlocked
            && self.last_activity.elapsed() > Duration::from_secs(5)
            && ctx.input(|i| !i.events.is_empty())
        {
            self.call("activity", json!({}));
            self.last_activity = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_millis(100));
        if self.unlocked {
            if !self.sidebar_initialized {
                self.sidebar_open = ctx.content_rect().width() >= 1000.0;
                self.sidebar_initialized = true;
            }
            egui::Panel::bottom("statusbar")
                .resizable(false)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.small(
                            if self.busy.iter().any(|m| {
                                !matches!(
                                    m.as_str(),
                                    "status" | "activity" | "ssh-io" | "vnc-io" | "ssh-resize"
                                )
                            }) {
                                "Vorgang läuft …"
                            } else if self.snapshot["context"]["shared"] == true {
                                "Gemeinsamer verschlüsselter Bestand"
                            } else {
                                "Lokaler verschlüsselter Arbeitsbereich"
                            },
                        );
                        if self.ssh_connected || self.vnc_connected {
                            self.session_shortcuts(ui);
                        } else {
                            ui.small(format!(
                                "{} Server · {} Schlüssel",
                                list(&self.snapshot, "servers").len(),
                                list(&self.snapshot, "keys").len()
                            ));
                        }
                        if self.busy.iter().any(|m| {
                            !matches!(
                                m.as_str(),
                                "status" | "activity" | "ssh-io" | "vnc-io" | "ssh-resize"
                            )
                        }) {
                            ui.spinner();
                        }
                    });
                });
            if self.sidebar_open {
                egui::Panel::left("sidebar")
                    .resizable(true)
                    .default_size(280.0)
                    .size_range(220.0..=420.0)
                    .frame(
                        egui::Frame::new()
                            .fill(design::Palette::new(self.dark).navigation)
                            .inner_margin(12),
                    )
                    .show(ui, |ui| {
                        self.sidebar(ui);
                    });
            }
            egui::Panel::top("toolbar")
                .resizable(false)
                .frame(
                    egui::Frame::new()
                        .fill(design::Palette::new(self.dark).navigation)
                        .inner_margin(egui::Margin::symmetric(16, 8)),
                )
                .show(ui, |ui| self.header(ui));
            if self.snapshot["context"]["shared"] == true
                && (!s(&self.snapshot["context"], "pending").is_empty()
                    || self.snapshot["context"]["connection"] != "online")
            {
                egui::Panel::top("workspace-state")
                    .resizable(false)
                    .show(ui, |ui| self.workspace_notice(ui));
            }
            if !self.error.is_empty() || !self.message.is_empty() {
                egui::Panel::top("notice")
                    .resizable(false)
                    .frame(
                        egui::Frame::new()
                            .fill(design::Palette::new(self.dark).surface)
                            .inner_margin(egui::Margin::symmetric(20, 10)),
                    )
                    .show(ui, |ui| {
                        let error = !self.error.is_empty();
                        ui.horizontal_wrapped(|ui| {
                            if error {
                                ui.colored_label(design::Palette::new(self.dark).danger, "Fehler");
                            }
                            ui.add(
                                egui::Label::new(if error { &self.error } else { &self.message })
                                    .wrap(),
                            );
                            if ui.small_button("Schließen").clicked() {
                                if error {
                                    self.error.clear();
                                } else {
                                    self.message.clear();
                                }
                            }
                        });
                    });
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::central_panel(ui.style()).inner_margin(
                    if ctx.content_rect().width() < 1000.0 {
                        16.0
                    } else {
                        28.0
                    },
                ))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.main_view(ui));
                });
        } else {
            egui::CentralPanel::default().show(ui, |ui| self.lock_screen(ui));
        }
        if self.vnc_connected && self.section != "VNC Viewer" && self.vnc_modifiers != 0 {
            for (bit, code) in [(1, 0xffe1u32), (2, 0xffe3), (4, 0xffe9), (8, 0xffeb)] {
                if self.vnc_modifiers & bit != 0 {
                    self.vnc_keys.push(json!({"code":code,"down":false}));
                }
            }
            self.vnc_modifiers = 0;
        }
        if self.unlocked && self.remote_poll.elapsed() > Duration::from_millis(100) {
            if self.ssh_connected && !self.busy.contains("ssh-io") {
                let mut input = std::mem::take(&mut self.ssh_pending);
                let mut chunk = input.drain(..input.len().min(65536)).collect::<Vec<_>>();
                self.ssh_pending = input;
                self.call("ssh-io", json!({"sessionId":self.ssh_session,"inputBase64":base64::engine::general_purpose::STANDARD.encode(&chunk)}));
                chunk.zeroize();
            }
            if self.vnc_connected && !self.busy.contains("vnc-io") {
                let mut args = std::mem::replace(&mut self.vnc_input, json!({}));
                if !self.vnc_keys.is_empty() {
                    args["keys"] = json!(std::mem::take(&mut self.vnc_keys));
                }
                args["sessionId"] = json!(self.vnc_session);
                self.call("vnc-io", args);
            }
            self.remote_poll = Instant::now();
        }
        self.dialogs(&ctx);
        self.command_palette(&ctx);
        #[cfg(feature = "ui-test")]
        ui_test::capture(self, &ctx);
    }
}
fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
fn vnc_key(key: egui::Key) -> Option<u32> {
    Some(match key {
        egui::Key::Enter => 0xff0d,
        egui::Key::Backspace => 0xff08,
        egui::Key::Tab => 0xff09,
        egui::Key::Escape => 0xff1b,
        egui::Key::ArrowLeft => 0xff51,
        egui::Key::ArrowUp => 0xff52,
        egui::Key::ArrowRight => 0xff53,
        egui::Key::ArrowDown => 0xff54,
        egui::Key::Delete => 0xffff,
        egui::Key::Home => 0xff50,
        egui::Key::End => 0xff57,
        egui::Key::PageUp => 0xff55,
        egui::Key::PageDown => 0xff56,
        _ => return None,
    })
}
fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("IT-Organizer Pro")
        .with_inner_size([1280.0, 860.0])
        .with_min_inner_size([820.0, 620.0]);
    if let Ok(image) =
        image::load_from_memory(include_bytes!("../../../assets/stickelbroeck-mark.png"))
    {
        let rgba = image.to_rgba8();
        viewport = viewport.with_icon(egui::IconData {
            width: rgba.width(),
            height: rgba.height(),
            rgba: rgba.into_raw(),
        });
    }
    #[cfg(feature = "ui-test")]
    if std::env::var("ITOP_UI_SIZE").unwrap_or_default() == "small" {
        viewport = viewport.with_inner_size([820.0, 620.0]);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let result = eframe::run_native(
        "de.stickelbroeck.itorganizer.native",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    );
    #[cfg(windows)]
    if let Err(error) = &result {
        let details = error.to_string();
        let advice = if details.to_lowercase().contains("opengl") {
            "Bitte den Grafiktreiber installieren oder aktualisieren. Die Oberfläche benötigt OpenGL 2.0 oder neuer."
        } else {
            "Die Oberfläche konnte nicht gestartet werden. Bitte die folgende Meldung bei der Fehlerbeschreibung angeben."
        };
        rfd::MessageDialog::new()
            .set_title("IT-Organizer Pro – Start fehlgeschlagen")
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("{advice}\n\n{details}"))
            .show();
    }
    result
}
