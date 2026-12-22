#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod bridge;
mod branding;
mod collection_ui;
mod commands;
mod comparison_ui;
mod design;
mod dialog_ui;
mod directory_actions;
mod documentation_ui;
mod fonts;
mod forms;
mod gateway_mfa;
mod home_ui;
mod import_ui;
mod inventory_ui;
mod lock_ui;
mod maintenance;
mod navigation;
mod preferences;
mod preview_ui;
mod mcp;
mod rdp;
mod rdp_diagnosis;
mod remote_tabs;
mod rdp_tabs;
mod search;
mod server_list;
mod settings_ui;
mod system_appearance;
mod team_ui;
mod terminal;
mod vault_ui;
mod vault_tools;
mod vnc_pointer;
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
#[derive(Default)]
struct VncDraft {
    target: String,
    profile: Value,
    password: zeroize::Zeroizing<String>,
}
impl VncDraft {
    fn bind(&mut self, server: &Value) {
        if server["id"] != self.target || self.profile != server["vnc"] {
            self.password.zeroize();
            self.target = s(server, "id");
            self.profile = server["vnc"].clone();
        }
    }
    fn clear(&mut self) {
        self.password.zeroize();
        self.target.clear();
        self.profile = Value::Null;
    }
}
struct App {
    branding: branding::Branding,
    ssh_connected: bool,
    ssh_server: String,
    ssh_pending: Vec<u8>,
    remote_poll: Instant,
    sessions: remote_tabs::Sessions,
    rdp: rdp_tabs::Tabs,
    vnc_connected: bool,
    vnc_server: String,
    vnc_draft: VncDraft,
    vnc_texture: Option<egui::TextureHandle>,
    vnc_size: [usize; 2],
    vnc_pending: Option<egui::ColorImage>,
    vnc_input: vnc_pointer::VncInput,
    clipboard: Option<arboard::Clipboard>,
    clipboard_owner: Option<([u8; 32], Instant)>,
    #[cfg(feature = "ui-test")]
    test_frames: usize,
    #[cfg(feature = "ui-test")]
    test_started: bool,
    #[cfg(feature = "ui-test")]
    test_captured: bool,
    update: Option<Value>,
    update_error: Option<String>,
    bridge: Option<Bridge>,
    snapshot: Value,
    status: Value,
    selected: String,
    section: Section,
    session_origin: Option<(Section, String)>,
    settings_page: settings_ui::Page,
    search: SearchState,
    sidebar_open: bool,
    sidebar_initialized: bool,
    environment: String,
    maintenance_filter: maintenance::AgendaFilter,
    credential_kind: String,
    credential_server: String,
    vault_selection: vault_ui::Selection,
    copy_requested: bool,
    review_approval: Option<String>,
    ssh_session: String,
    vnc_session: String,
    terminal: terminal::Terminal,
    collection: Option<String>,
    favorites: bool,
    archived: bool,
    password: String,
    confirm: String,
    enrolling_touch_id: bool,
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
    documents: documentation_ui::Documents,
    home_index: Option<home_ui::HomeIndex>,
    #[cfg(all(windows, feature = "windows-runtime"))]
    startup: Option<bridge::kico_start::Startup>,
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
            branding: branding::Branding::new(&cc.egui_ctx),
            ssh_connected: false,
            ssh_server: String::new(),
            ssh_pending: Vec::new(),
            remote_poll: Instant::now(),
            sessions: Default::default(),
            rdp: Default::default(),
            vnc_connected: false,
            vnc_server: String::new(),
            vnc_draft: VncDraft::default(),
            vnc_texture: None,
            vnc_size: [0, 0],
            vnc_pending: None,
            vnc_input: Default::default(),
            clipboard: arboard::Clipboard::new().ok(),
            clipboard_owner: None,
            #[cfg(feature = "ui-test")]
            test_frames: 0,
            #[cfg(feature = "ui-test")]
            test_started: false,
            #[cfg(feature = "ui-test")]
            test_captured: false,
            update: None,
            update_error: None,
            bridge: None,
            snapshot: json!({}),
            status: json!({}),
            selected: String::new(),
            section: Section::Home,
            session_origin: None,
            settings_page: settings_ui::Page::default(),
            search: SearchState::default(),
            sidebar_open: true,
            sidebar_initialized: false,
            environment: String::new(),
            maintenance_filter: Default::default(),
            credential_kind: String::new(),
            credential_server: String::new(),
            vault_selection: Default::default(),
            copy_requested: false,
            review_approval: None,
            ssh_session: String::new(),
            vnc_session: String::new(),
            terminal: terminal::Terminal::default(),
            collection: None,
            favorites: false,
            archived: false,
            password: String::new(),
            confirm: String::new(),
            enrolling_touch_id: false,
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
            documents: Default::default(),
            home_index: None,
            #[cfg(all(windows, feature = "windows-runtime"))]
            startup: None,
        };
        app.style(&cc.egui_ctx);
        #[cfg(all(windows, feature = "windows-runtime"))]
        {
            app.startup = Some(bridge::kico_start::Startup::new(cc.egui_ctx.clone()));
        }
        #[cfg(not(all(windows, feature = "windows-runtime")))]
        {
            match Bridge::start(cc.egui_ctx.clone()) {
                Ok(b) => app.bridge = Some(b),
                Err(e) => app.error = e,
            }
            app.call("status", json!({}));
        }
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
    fn call(&mut self, method: &str, args: Value) {
        let origin = args.get("requestId").and_then(Value::as_u64);
        self.dispatch(method, args, origin);
    }
    fn foreground_operation_running(&self) -> bool {
        self.busy.iter().any(|method| {
            !matches!(method.as_str(), "status" | "activity" | "ssh-io" | "vnc-io" | "rdp-io" | "ssh-resize")
        })
    }
    fn dispatch(&mut self, method: &str, mut args: Value, form_id: Option<u64>) {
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
                b.call(method, args, self.epoch, form_id);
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
    fn apply_snapshot(&mut self, mut value: Value) {
        if self.snapshot["context"]["id"].is_string()
            && self.snapshot["context"]["id"] != value["context"]["id"]
        {
            self.clear_context(false);
        }
        self.unlocked = true;
        self.search.server_list = None;
        self.home_index = None;
        self.commands.invalidate_index();
        self.sessions.read_tab_labels(&mut value);
        self.snapshot = value;
        self.sync_rdp();
        self.teams.context_invalid = false;
        let servers = self.snapshot["servers"].as_array().map(Vec::as_slice).unwrap_or_default();
        if !servers.iter().any(|server| server["id"] == self.selected)
            && self.rdp.quick_server(&self.selected).is_none() {
            self.selected.clear();
            if self.section != Section::Home
                && let Some(server) = servers.iter().find(|server| server["archived"] != true)
            {
                self.selected = s(server, "id");
            }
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
        self.rdp = Default::default();
        self.sessions = Default::default();
        self.ssh_connected = false;
        self.vnc_connected = false;
        self.ssh_session.clear();
        self.vnc_session.clear();
        self.session_origin = None;
        if matches!(self.section, Section::Ssh | Section::Vnc | Section::Rdp) {
            self.section = Section::Overview;
        }
        self.terminal = terminal::Terminal::default();
        self.copy_requested = false;
        self.review_approval = None;
        if let Some(broker) = self.status.get_mut("broker") {
            *broker = Value::Null;
        }
        self.ssh_pending.zeroize();
        self.vnc_draft.clear();
        self.vnc_texture = None;
        self.vnc_pending = None;
        self.vnc_input = Default::default();
        self.ssh_server.clear();
        self.vnc_server.clear();
        self.epoch += 1;
        // The installer waits for the application process, independently of the workspace.
        self.busy.retain(|method| method == "install-update");
        self.snapshot = json!({});
        self.home_index = None;
        self.commands.clear();
        self.update = None;
        self.update_error = None;
        self.search = SearchState::default();
        if self.section == Section::Collection {
            self.section = Section::Overview;
        }
        self.documents = Default::default();
        self.reset_server_filters();
        self.credential_server.clear();
        self.credential_kind.clear();
        self.vault_selection = Default::default();
        self.maintenance_filter = Default::default();
        self.selected.clear();
        if !keep_form || self.form.as_ref().is_some_and(|f| matches!(f.method.as_str(), "rdp-open" | "rdp-paste" | "rdp-record" | "rdp-snapshot" | "team-restore-revision" | "grant" | "grant-catalog" | "save-credential" | "apply-vault-import")) {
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
        self.section = Section::Home;
        self.unlocked = false;
        self.enrolling_touch_id = false;
        self.password.zeroize();
        self.confirm.zeroize();
    }
    fn receive(&mut self, ctx: &egui::Context) {
        let replies = self
            .bridge
            .as_ref()
            .map(|b| b.rx.try_iter().collect::<Vec<_>>())
            .unwrap_or_default();
        for reply in replies {
            if reply.epoch != self.epoch
                && !matches!(
                    reply.method.as_str(),
                    "fatal" | "locked" | "workspace-changed" | "install-update"
                )
            {
                continue;
            }
            self.busy.remove(&reply.method);
            if self.background_reply(&reply.method, &reply.session, &reply.value) { continue; }
            if reply.method == "rdp-io" && !self.rdp.has_session(&reply.session) {
                continue;
            }
            if reply.method == "ssh-resize" && !self.ssh_connected {
                continue;
            }
            let owns_form = reply.method != "rdp-open" && self.form.as_ref().is_some_and(|form| reply.form_id == Some(form.id));
            match reply.value {
                Err(e) => {
                    if reply.method == "status" && self.unlocked {
                        self.enrolling_touch_id = false;
                    }
                    // The backend reports the same failure for a wrong passphrase and a modified vault.
                    if reply.method == "unlock" && self.preferences.show_server_cat
                        && e == "Passphrase stimmt nicht oder die Datei wurde verändert."
                    {
                        branding::LockGesture::Peek.start(ctx);
                    }
                    if matches!(reply.method.as_str(), "check-update" | "download-update" | "install-update")
                        && !e.contains("APP_LOCKED")
                    {
                        self.update_error = Some(e);
                        continue;
                    }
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
                        if owns_form {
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
                            self.busy.remove("install-update");
                            self.bridge = None;
                        }
                    }
                    if reply.method == "save-tab-label" && self.tab_save_failed(&e) {
                        continue;
                    }
                    if reply.method == "rdp-io" {
                        self.remove_rdp(&reply.session);
                    }
                    if reply.method == "rdp-open"
                        && !self.rdp_failed(reply.form_id, reply.rdp_diagnosis, &e)
                    {
                        continue;
                    }
                    if reply.method == "ssh-io" {
                        self.ssh_connected = false;
                    }
                    if reply.method == "vnc-io" {
                        self.vnc_connected = false;
                    }
                    self.error = e.clone();
                    if let Some(f) = self.form.as_mut().filter(|_| owns_form) {
                        f.report_error(e);
                    }
                }
                Ok(v) => match reply.method.as_str() {
                    "save-tab-label" => self.tab_labels_saved(v),
                    "workspace-changed" => {
                        if self.teams.switching {
                            self.clear_clipboard();
                            self.secret.zeroize();
                        } else {
                            let restoring = self.busy.contains("team-restore-revision")
                                || (self.busy.contains("team-retry")
                                    && self.snapshot["context"]["pendingDetails"]["restoredFrom"].as_u64().unwrap_or(0) > 0);
                            self.clear_context(true);
                            if restoring {
                                self.teams.page = team_ui::WorkspacePage::People;
                                self.message = "Aktuellen Stand im Änderungsverlauf prüfen.".into();
                            }
                            if let Some(form) = &mut self.form {
                                form.report_error("Teamzugang wurde geändert. Deine Eingaben bleiben geöffnet; Rolle und Mitgliedschaft unter Arbeitsbereiche prüfen.".into());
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
                    "team-preview-inventory" => {
                        if owns_form && let Some(inventory) = self.form.as_mut().and_then(|f| f.inventory.as_mut()) {
                            inventory.receive(v);
                        }
                    }
                    "team-prepare" => {
                        self.teams.page = team_ui::WorkspacePage::Spaces;
                        if std::mem::take(&mut self.teams.prepare_create) && self.form.is_none() {
                            self.team_create_form(&v);
                        }
                        self.section = Section::Workspaces;
                        self.call("snapshot", json!({}));
                        self.call("status", json!({}));
                    }
                    "team-create" | "team-join" => {
                        self.teams.page = team_ui::WorkspacePage::Spaces;
                        if owns_form { self.end_form(); }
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
                    "team-history" => self.teams.history = Some(v),
                    "team-select"
                    | "team-refresh"
                    | "team-restore-revision"
                    | "team-invite"
                    | "team-revoke-member"
                    | "team-cancel-invitation"
                    | "team-resolve"
                    | "team-retry"
                    | "team-discard"
                    | "team-remove" => {
                        self.teams.switching = false;
                        if owns_form && reply.method != "team-refresh" {
                            self.end_form();
                        }
                        if matches!(reply.method.as_str(), "team-resolve" | "team-discard") {
                            self.teams.comparison = None;
                            self.teams.choices.clear();
                            self.teams.detail = None;
                            self.teams.submission = None;
                        }
                        if reply.method == "team-select" {
                            self.show_home();
                        }
                        self.apply_snapshot(v);
                        self.error.clear();
                        self.message = "Arbeitsbereich aktualisiert.".into();
                        self.call("status", json!({}));
                    }
                    "locked" => {
                        // Failed enrollment locks the workspace before the RPC error
                        // arrives. Clearing the session invalidates that later reply.
                        let interrupted = self.enrolling_touch_id && self.busy.contains("unlock");
                        // Manual locks already cleared the UI. Automatic locks arrive while open.
                        let wave = self.preferences.show_server_cat
                            && (self.unlocked || self.busy.contains("lock"))
                            && !self.busy.contains("restore-backup");
                        self.clear();
                        if interrupted {
                            self.error = "Touch ID konnte nicht eingerichtet werden. Versuche es erneut oder entsperre mit deiner Master-Passphrase.".into();
                        }
                        if wave {
                            branding::LockGesture::Wave.start(ctx);
                        }
                        self.call("status", json!({}));
                    }
                    "status" => {
                        let open = v["workspace"]["unlocked"] == true;
                        if open && self.unlocked && self.enrolling_touch_id {
                            self.enrolling_touch_id = false;
                            if v["workspace"]["deviceUnlock"]["enabled"] == true {
                                self.message = "Touch ID ist eingerichtet. Du kannst es beim nächsten Entsperren verwenden.".into();
                            } else {
                                self.error = "Touch ID ist nicht aktiviert. Prüfe die Einrichtung unter Einstellungen → Sicherheit.".into();
                            }
                        }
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
                    "unlock" | "device-unlock" | "snapshot" => {
                        self.apply_snapshot(v);
                        self.password.zeroize();
                        self.confirm.zeroize();
                        if matches!(reply.method.as_str(), "unlock" | "device-unlock") {
                            self.error.clear();
                        }
                        if reply.method == "unlock" && self.enrolling_touch_id {
                            self.call("status", json!({}));
                        }
                        if reply.method == "unlock" && self.status["workspace"]["exists"] == true
                            && self.preferences.show_server_cat
                        {
                            branding::LockCat::welcome(ctx);
                        }
                    }
                    "lock" | "restore-backup" => {
                        self.clear();
                        self.call("status", json!({}));
                    }
                    "ssh-open" => {
                        self.call("snapshot", json!({}));
                        if owns_form { self.end_form(); }
                        self.error.clear();
                        self.park_ssh();
                        self.ssh_connected = true;
                        self.ssh_server = s(&v, "serverId");
                        self.ssh_session = s(&v, "sessionId");
                        self.terminal = terminal::Terminal::default();
                        self.ssh_pending.zeroize();
                    }
                    "sftp" => self.sftp_reply(v),
                    "ssh-resize" => {}
                    "ssh-io" => self.ssh_bytes(&v),
                    "rdp-open" => {
                        if v["sessionId"].is_string() && self.rdp.quick_server(&s(&v, "id")).is_none() {
                            self.call("snapshot", json!({}));
                        }
                        self.rdp_opened(reply.form_id, v);
                    }
                    "rdp-io" => self.rdp_frame(ctx, &reply.session, &v, &reply.pixels),
                    "rdp-close" => {}
                    "vnc-open" => {
                        self.call("snapshot", json!({}));
                        self.error.clear();
                        self.park_vnc();
                        self.vnc_connected = true;
                        self.vnc_server = s(&v, "serverId");
                        self.vnc_session = s(&v, "sessionId");
                        self.vnc_texture = None;
                        self.vnc_pending = None;
                        self.vnc_input = Default::default();
                    }
                    "vnc-io" => self.vnc_frame(&v),
                    "approve" => {
                        self.review_approval = None;
                        if let Err(message) = self.approved_mcp_action(&v) {
                            self.error = message.into();
                        }
                        self.call("status", json!({}));
                    }
                    "remote-close" | "activity" => {}
                    "save-server" => {
                        if owns_form || (reply.form_id.is_none() && self.form.is_none()) {
                            self.selected = v.as_str().unwrap_or_default().into();
                            self.section = Section::Overview;
                        }
                        if owns_form { self.end_form(); }
                        self.error.clear();
                        self.message = "Server gespeichert.".into();
                        self.call("snapshot", json!({}));
                        self.call("status", json!({}));
                    }
                    "preview-import" | "preview-backup" | "preview-previous" => {
                        if reply.form_id.is_some() && !owns_form { continue; }
                        if owns_form { self.end_form(); }
                        self.pending_preview = Some(
                            json!({"kind":&reply.method,"value":v}),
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
                        self.vault_selection.code = false;
                        let Value::String(value) = v else { continue; };
                        if std::mem::take(&mut self.copy_requested) {
                            self.copy_text(value, true);
                        } else {
                            self.secret.zeroize();
                            self.secret = value;
                            self.secret_until = Instant::now() + Duration::from_secs(15);
                        }
                    }
                    "totp-code" => self.show_totp(v),
                    "preview-vault-import" => self.confirm_vault_import(&v),
                    "retry-backup" => {
                        self.call("status", json!({}));
                        self.call("snapshot", json!({}));
                    }
                    "check-update" => {
                        self.update = Some(v);
                    }
                    "download-update" => {
                        self.message = s(&v, "message");
                    }
                    "install-update" => {
                        if v["installing"] == true {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            return;
                        }
                        self.update_error = Some("Der Installer konnte den Neustart nicht vorbereiten.".into());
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
                        if owns_form { self.end_form(); }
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
                        if !owns_form { continue; }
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
                        if owns_form { self.end_form(); }
                        self.error.clear();
                        self.message = if reply.method == "apply-import" {
                            let imported = v["added"].as_u64().unwrap_or_default();
                            let replaced = v["replaced"].as_u64().unwrap_or_default();
                            let skipped = v["skipped"].as_u64().unwrap_or_default();
                            if imported + skipped == 0 {
                                "Paketimport abgeschlossen.".into()
                            } else {
                                format!("Serverimport abgeschlossen. {} hinzugefügt, {replaced} ersetzt, {skipped} übersprungen.", imported.saturating_sub(replaced))
                            }
                        } else if reply.method == "apply-vault-import" {
                            format!("{} Zugänge importiert. Die Klartextdatei bitte sicher entfernen.", v["added"])
                        } else if reply.method == "save-rdp-profile" {
                            "RDP-Profil gespeichert. Mit „RDP verbinden“ starten.".into()
                        } else if reply.method.starts_with("export-") || reply.method == "backup" {
                            "Datei erfolgreich geschrieben und abgeschlossen.".into()
                        } else {
                            "Änderung erfolgreich gespeichert.".into()
                        };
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
        design::segments(ui, |ui| {
            for (theme, icon) in [
                (preferences::Theme::System, design::Icon::Monitor),
                (preferences::Theme::Light, design::Icon::Sun),
                (preferences::Theme::Dark, design::Icon::Moon),
            ] {
                let active = self.preferences.theme == theme;
                let response = design::segment(ui, active, Some(icon), theme.label());
                if response.clicked() {
                    self.preferences.theme = theme;
                }
                team_ui::track(ui, &format!("theme-{}", theme.label()), &response);
            }
        });
        if self.preferences != before {
            self.save_preferences(ui.ctx());
        }
    }
    fn server(&self) -> Value {
        self.selected_server().cloned().unwrap_or(Value::Null)
    }
    fn selected_server(&self) -> Option<&Value> {
        self.snapshot["servers"].as_array()?.iter().find(|server| server["id"] == self.selected)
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
            let mut form = Form::new(title, method);
            if method == "backup" {
                form = form.confirm(
                    "Sicherung mit der aktuellen Master-Passphrase schützen. Zum Wiederherstellen brauchst du genau diese Passphrase.",
                );
            } else {
                let label = if method == "preview-backup" {
                    "Damalige Master-Passphrase (bei älteren Sicherungen die Sicherungs-Passphrase)"
                } else {
                    "Passphrase für diese Datei"
                };
                form = form.field("password", label, "", Kind::Password);
            }
            if save && method != "backup" {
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
    fn import_key(&mut self, server: Option<&Value>) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("SSH-Schlüssel wählen")
            .pick_file()
        {
            self.form = Some(vault_ui::import_form(&path, server, &self.snapshot));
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
    fn templates(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            design::title_icon(ui, design::Icon::File, 44.0);
            ui.heading("Servervorlagen");
        });
        ui.add_space(10.0);
        design::surface(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.weak("Vorlagen enthalten nur Grundeinstellungen. Adressen, Schlüssel, Zugänge und Dokumentation werden nicht kopiert.");
            let templates = list(&self.snapshot, "templates");
            let editable = self.can_edit();
            if templates.is_empty() {
                ui.separator();
                design::section_heading(ui, design::Icon::Server, "Noch keine Servervorlagen");
                ui.weak("Öffne einen Server, um seine Grundeinstellungen als Vorlage zu speichern.");
            }
            for template in templates {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(s(&template, "name")).font(design::bold(15.0)));
                    if ui.add_enabled(editable, egui::Button::new("Verwenden"))
                        .on_disabled_hover_text("Du brauchst Schreibrechte, um einen Server anzulegen.")
                        .clicked()
                    {
                        let mut server = template.clone();
                        server.as_object_mut().unwrap().remove("id");
                        server["host"] = json!("");
                        server["name"] = json!("");
                        self.form = Some(forms::server(server, &self.snapshot));
                    }
                    if ui.add_enabled(editable, egui::Button::new("Entfernen").frame_when_inactive(false))
                        .on_disabled_hover_text("Du brauchst Schreibrechte, um Vorlagen zu entfernen.")
                        .clicked()
                    {
                        self.call("delete-template", json!({"id":template["id"]}));
                    }
                });
            }
        });
    }
    fn ai(&mut self, ui: &mut egui::Ui, server: Value) {
        ui.horizontal(|ui| {
            if server.is_null() {
                design::title_icon(ui, design::Icon::Shield, 44.0);
                ui.heading("KI-Freigaben");
            } else {
                design::subheading(ui, design::Icon::Shield, "KI-Freigaben");
            }
        });
        ui.add_space(10.0);
        design::surface(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            design::section_heading(ui, design::Icon::Key, "Zugriff über MCP");
            self.ai_access(ui, &server);
        });
        ui.add_space(10.0);
        design::surface(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            design::section_heading(ui, design::Icon::File, "Zugriffsprotokoll");
            self.ai_log(ui, &server);
        });
    }

    fn ai_access(&mut self, ui: &mut egui::Ui, server: &Value) {
        ui.label("Über MCP kann ein KI-Client Aktionen anfragen. Gespeicherte Einträge, Zugangsdaten und Sitzungsinhalte bleiben für ihn verborgen.");
        if server.is_null() {
            self.mcp_workspace_grants(ui);
        } else {
            self.mcp_server_grants(ui, server);
        }
        for g in list(&self.status["broker"], "grants") {
            if !server.is_null() && g["serverId"] != server["id"] {
                continue;
            }
            ui.separator();
            ui.label(RichText::new(s(&g, "label")).font(design::bold(15.0)));
            ui.label(format!("{} · noch {}", self.grant_target(&g), remaining_time(&g)));
            let scopes = g["scopes"].as_array().into_iter().flatten().filter_map(|scope|
                match scope.as_str()? {
                    "catalog" => Some("Bestandsänderungen mit Bestätigung"),
                    "vault" => Some("Öffnen und Bearbeiten mit Bestätigung"),
                    "connect" => Some("Sitzung mit Bestätigung öffnen"),
                    "diagnostics" => Some("Diagnose"),
                    "git" => Some("Git-Status"),
                    "write" => Some("Befehle mit Bestätigung"),
                    _ => None,
                }).collect::<Vec<_>>().join(", ");
            ui.label(scopes);
            ui.horizontal_wrapped(|ui| {
                if ui.button("MCP-Verbindung testen").clicked() {
                    self.call("mcp-test", json!({"id":g["id"]}));
                }
                if ui.button("Widerrufen").clicked() {
                    self.call("revoke", json!({"id":g["id"]}));
                }
            });
        }
    }

    fn ai_log(&mut self, ui: &mut egui::Ui, server: &Value) {
        let mut entries = list(&self.snapshot, "audit")
            .into_iter()
            .filter(|v| server.is_null() || v["serverId"] == server["id"])
            .take(50)
            .peekable();
        if entries.peek().is_none() {
            ui.weak("Noch keine protokollierten Zugriffe.");
        }
        for entry in entries {
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.weak(s(&entry, "at"));
                ui.label(format!(
                    "{}  {}  {}",
                    format!("{} · {}", s(&entry, "client"), self.grant_target(&entry)),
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
                self.call("export-audit",json!({"path":path.to_string_lossy(),"id":if server.is_null(){String::new()}else{s(server,"id")}}));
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
    fn grant_target(&self, value: &Value) -> String {
        if matches!(value["kind"].as_str(), Some("vault" | "vault-save")) || value["scopes"][0] == "vault" {
            return "Passwortmanager".into();
        }
        let id = &value["serverId"];
        if id.as_str().unwrap_or_default().is_empty() {
            return if value["kind"] == "catalog" || value["scopes"][0] == "catalog" {
                "Bestandsverwaltung".into()
            } else {
                "Arbeitsbereich".into()
            };
        }
        let name = self.snapshot["servers"].as_array().and_then(|servers|
            servers.iter().find(|server| &server["id"] == id))
            .map(|server| s(server, "name")).unwrap_or_else(|| s(value, "serverId"));
        match value["protocol"].as_str() {
            Some(protocol) if !protocol.is_empty() => format!("{name} · {protocol}"),
            _ => name,
        }
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.sessions.manager_open() {
            self.manage_sessions(ctx);
            return;
        }
        let requests = self.status["broker"]["pending"].as_array();
        let request_count = requests.map_or(0, Vec::len);
        let pending = requests.and_then(|requests| requests.iter()
            .min_by_key(|p| (p["expires"].as_i64(), p["id"].as_str()))).cloned();
        if let Some(id) = &self.review_approval {
            if let Some(request) = requests.and_then(|r| r.iter().find(|p| p["id"] == *id)).cloned() {
                self.approval_dialog(ctx, &request);
                return;
            }
            self.review_approval = None;
        }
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
            design::modal(ctx, "form")
                .show(ctx, |ui| {
                    let width = if form.fields.len() <= 2 && form.inventory.is_none() { 464.0 } else { 580.0 };
                    ui.set_width(design::dialog_width(ctx, width));
                    let busy = self.busy.contains(&form.method);
                    if let Some(request) = &pending {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("{request_count} offene KI-Anfrage(n) · {} · noch {}",
                                self.grant_target(request), remaining_time(request)));
                            if ui.button("Anfrage prüfen").clicked() {
                                self.review_approval = Some(s(request, "id"));
                            }
                        });
                    }
                    ui.add_enabled_ui(!busy && !awaiting && writable, |ui| {
                        form.sync_repository_choices(&self.snapshot);
                        form.ui(ui, &self.snapshot);
                        form.sync_repository_choices(&self.snapshot);
                    });
                    if awaiting && writable {ui.horizontal(|ui|{ui.spinner();ui.label("Ausgangsstand wird gesichert …");});}
                    if !writable {ui.label("Dieser Arbeitsbereich ist schreibgeschützt. Deine Eingaben bleiben erhalten.");}
                    if busy {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Vorgang läuft …");
                        });
                    }
                    design::dialog_footer(ui, |ui| {
                        let save = ui
                            .add_enabled_ui(
                                !busy && !awaiting && writable && invitation_ready &&
                                form.inventory.as_ref().is_none_or(|i| i.preview.is_some()) && (form.confirmation.is_none() || form.confirmed),
                                |ui| design::primary(ui, form.submit_label()),
                            )
                            .inner;
                        team_ui::track(ui,"form-submit",&save);
                        submit=save.clicked();
                        let cancel_button=ui.add(egui::Button::new(if busy {
                                "Dialog schließen"
                            } else {
                                "Abbrechen"
                            }).frame_when_inactive(false));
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
                if let Some(inventory) = &mut form.inventory && std::mem::take(&mut inventory.requested) {
                    self.dispatch("team-preview-inventory", json!({"profileId":form.args["profileId"],
                        "inventory":inventory.selection()}), Some(form.id));
                }
                if submit && !self.busy.contains(&form.method) {
                    match form.payload() {
                        Ok(args) if matches!(form.method.as_str(), "rdp-paste" | "rdp-record" | "rdp-snapshot") => {
                            self.rdp_consent(&form.method, &args);
                            return;
                        }
                        Ok(args) if form.method == "rdp-open" => {
                            self.connect_rdp(args);
                            return;
                        }
                        Ok(args) if form.method == "quick-rdp" => {
                            match self.start_rdp(&args) {
                                Ok(()) => return,
                                Err(e) => form.report_error(e.into()),
                            }
                        }
                        Ok(mut args) => {
                            if form.method == "grant" && args.get("scope").is_some() {
                                let scope = s(&args, "scope");
                                args.as_object_mut().unwrap().remove("scope");
                                args["scopes"] = json!(match scope.as_str() {
                                    "write" => vec!["diagnostics", "git", "write"],
                                    "git" => vec!["diagnostics", "git"],
                                    _ => vec!["diagnostics"],
                                });
                            }
                            self.dispatch(&form.method, args, Some(form.id));
                        }
                        Err(e) => form.report_error(e),
                    }
                }
                self.form = Some(form);
            }
            return;
        }
        if let Some(preview) = self.pending_preview.take() {
            let value = &preview["value"];
            let kind = s(&preview, "kind");
            let dismissed = preview_ui::show(ctx, &kind, value, |ui| {
                if kind == "preview-import" {
                    if self.can_edit() {
                        self.import_actions(ui, value)
                    } else {
                        ui.weak("Nur Vorschau. Zum Importieren brauchst du Schreibrechte.");
                        false
                    }
                } else if design::primary(ui, "Wiederherstellung vorbereiten").clicked() {
                    self.form = Some(Form::new("Arbeitsbereich wiederherstellen", "restore-backup")
                        .field("password", "Neue Master-Passphrase (mindestens 15 Zeichen)", "", Kind::Password)
                        .confirm("Den lokalen Gerätebestand durch den geprüften Stand ersetzen.")
                        .args(json!({"id": value["id"]})));
                    true
                } else {
                    false
                }
            });
            if !dismissed {
                self.pending_preview = Some(preview);
            }
            return;
        }
        if let Some(scan) = self.scan.clone() {
            self.host_key_dialog(ctx, &scan);
        } else if !self.secret.is_empty() {
            self.secret_dialog(ctx);
        } else if let Some((title, text)) = &self.output {
            if dialog_ui::output(ctx, title, text) {
                self.output = None;
            }
        } else if let Some(request) = pending {
            self.approval_dialog(ctx, &request);
        }
    }
}
fn remaining_time(value: &Value) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let left = value["expires"].as_u64().unwrap_or_default().saturating_sub(now);
    format!("{}:{:02} min", left / 60, left % 60)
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
        #[cfg(all(windows, feature = "windows-runtime"))]
        if self.starting(ui) {
            return;
        }
        self.receive(ui.ctx());
        let rdp_fullscreen = self.rdp_fullscreen(ui.ctx());
        if self.busy.contains("install-update") {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_space((ui.available_height() * 0.5 - 55.0).max(0.0));
                ui.vertical_centered(|ui| {
                    ui.spinner();
                    ui.heading("Update wird vorbereitet");
                    ui.label("Das Paket wird geladen und geprüft. Anschließend startet die App neu.");
                });
            });
            return;
        }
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
        if !rdp_fullscreen {
            self.session_shortcut(&ctx);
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
        #[cfg(target_os = "macos")]
        if self.unlocked
            && !self.commands.open
            && !self.has_dialog()
            && !self.session_workspace()
            && !egui::Popup::is_any_open(&ctx)
            && ctx.input_mut(|input| settings_ui::consume_shortcut(&mut input.events))
        {
            self.section = Section::Settings;
        }
        if self.unlocked
            && !self.commands.open
            && !self.has_dialog()
            && ctx.input(|i| {
                navigation::search_shortcut(
                    &i.events,
                    matches!(self.section, Section::Ssh | Section::Vnc | Section::Rdp),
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
            let sidebar_visible = self.sidebar_open && !rdp_fullscreen;
            if sidebar_visible {
                egui::Panel::left("sidebar")
                    .resizable(true)
                    .default_size(288.0)
                    .size_range(248.0..=420.0)
                    .frame(
                        egui::Frame::new()
                            .fill(design::Palette::new(true).navigation)
                            .inner_margin(12),
                    )
                    .show(ui, |ui| {
                        // The pine navigation rail keeps its contrast in both appearances.
                        ui.style_mut().visuals = design::visuals(true);
                        self.sidebar(ui);
                    });
            }
            egui::Panel::bottom("statusbar")
                .resizable(false)
                .frame(
                    egui::Frame::new()
                        .fill(design::Palette::new(self.dark).surface)
                        .inner_margin(egui::Margin::symmetric(16, 6)),
                )
                .show(ui, |ui| {
                    ui.spacing_mut().interact_size.y = 18.0;
                    ui.horizontal_wrapped(|ui| {
                        let p = design::Palette::new(self.dark);
                        design::icon(ui, design::Icon::Shield, 16.0, p.accent);
                        let context = &self.snapshot["context"];
                        if context["shared"] == true {
                            ui.label(RichText::new("Gemeinsamer verschlüsselter Bestand").small().color(p.secondary));
                            ui.small(team_ui::connection_label(&s(context, "connection")));
                            if context["connection"] != "revoked" {
                                ui.small(team_ui::role_label(&s(context, "role")));
                            }
                        } else {
                            ui.label(RichText::new("Lokaler verschlüsselter Bestand").small().color(p.secondary));
                        }
                        if !s(&self.status, "backupError").is_empty()
                            && ui.small_button("Sicherungsfehler prüfen").clicked()
                        {
                            self.section = Section::Settings;
                            self.settings_page = settings_ui::Page::Backups;
                        }
                        if self.foreground_operation_running() {
                            ui.spinner();
                            ui.small("Vorgang läuft …");
                        }
                        let totals = format!(
                            "{} Server · {} Schlüssel",
                            self.snapshot["servers"].as_array().map_or(0, Vec::len),
                            self.snapshot["keys"].as_array().map_or(0, Vec::len)
                        );
                        let totals = RichText::new(totals).small().color(design::Palette::new(self.dark).secondary);
                        if ui.available_width() >= 180.0 {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(totals));
                        } else {
                            ui.label(totals);
                        }
                    });
                });
            if !rdp_fullscreen {
                egui::Panel::top("toolbar")
                    .resizable(false)
                    .frame(
                        egui::Frame::new()
                            .fill(design::Palette::new(self.dark).surface)
                            .inner_margin(egui::Margin::symmetric(14, 12)),
                    )
                    .show(ui, |ui| self.header(ui, sidebar_visible));
            }
            // Locking from the toolbar clears the workspace immediately.
            if !self.unlocked {
                ctx.request_discard("replace the navigation rail with the lock screen");
                return;
            }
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
                        self.rdp_diagnosis(ui);
                    });
            }
            if !rdp_fullscreen && (self.sessions.any() || self.ssh_connected || !self.ssh_session.is_empty() || self.vnc_connected || !self.rdp.tabs.is_empty()) {
                egui::Panel::top("open-sessions")
                    .resizable(false)
                    .frame(
                        egui::Frame::new()
                            .fill(design::Palette::new(self.dark).navigation)
                            .inner_margin(egui::Margin::symmetric(10, 3)),
                    )
                    .show(ui, |ui| self.session_tabs(ui));
            }
            let session_workspace = self.session_workspace();
            let mut margin = egui::Margin::same(if session_workspace {
                8
            } else if ctx.content_rect().width() < 1000.0 {
                14
            } else {
                26
            });
            // Let the expanded scrollbar use the existing right margin. Its hit
            // area must not cover the last action on a card or shrink the layout.
            let mut scroll_margin = egui::Margin::ZERO;
            if !session_workspace && self.section != Section::Collection {
                scroll_margin.right = (ui.spacing().scroll.bar_width.ceil() as i8 + 2).min(margin.right);
                margin.right -= scroll_margin.right;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::central_panel(ui.style()).inner_margin(margin))
                .show(ui, |ui| {
                    if session_workspace || self.section == Section::Collection {
                        self.main_view(ui);
                        return;
                    }
                    let scroll_id = (
                        "workspace-content",
                        self.snapshot["context"]["id"].as_str(),
                        &self.selected,
                        self.section.as_str(),
                        (self.section == Section::Settings).then_some(self.settings_page),
                    );
                    egui::ScrollArea::vertical()
                        .id_salt(scroll_id)
                        .content_margin(scroll_margin)
                        .show(ui, |ui| self.main_view(ui));
                });
        } else {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(design::Palette::new(self.dark).surface))
                .show(ui, |ui| self.lock_screen(ui));
        }
        if self.unlocked { self.poll_rdp(&ctx); }
        if self.section != Section::Vnc { self.vnc_draft.clear(); }
        if self.vnc_connected && (self.section != Section::Vnc || self.selected != self.vnc_server) {
            self.vnc_input.release();
        }
        if self.unlocked && self.remote_poll.elapsed() > Duration::from_millis(100) {
            self.poll_terminals();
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
        egui::Key::Insert => 0xff63,
        egui::Key::F1 | egui::Key::F2 | egui::Key::F3 | egui::Key::F4 |
        egui::Key::F5 | egui::Key::F6 | egui::Key::F7 | egui::Key::F8 |
        egui::Key::F9 | egui::Key::F10 | egui::Key::F11 | egui::Key::F12 =>
            0xffbe + (key as u32 - egui::Key::F1 as u32),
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
    viewport = viewport.with_icon(branding::app_icon());
    #[cfg(feature = "ui-test")]
    match std::env::var("ITOP_UI_SIZE").as_deref() {
        Ok("small") => viewport = viewport.with_inner_size([820.0, 620.0]),
        Ok("portrait") => viewport = viewport.with_inner_size([820.0, 1000.0]),
        _ => {}
    }
    #[cfg(feature = "ui-test")]
    if std::env::var_os("ITOP_UI_OFFSET_WINDOW").is_some() {
        viewport = viewport.with_position([150.0, 100.0]);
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
