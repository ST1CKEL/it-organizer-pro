#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod bridge;
mod forms;
#[cfg(feature = "ui-test")]
mod ui_test;
use bridge::Bridge;
use eframe::egui::{self, Color32, RichText};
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
    section: String,
    query: String,
    detail_query: String,
    search_section: String,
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
    theme_path: PathBuf,
    logo: Option<egui::TextureHandle>,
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
        let theme_path = dir.join("appearance");
        let dark = std::fs::read_to_string(&theme_path)
            .map(|v| v.trim() == "dark")
            .unwrap_or(true);
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "Red Hat Text".into(),
            egui::FontData::from_static(include_bytes!(
                "../../../assets/fonts/RedHatText-Regular.otf"
            ))
            .into(),
        );
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .insert(0, "Red Hat Text".into());
        fonts.font_data.insert(
            "Source Code Pro".into(),
            egui::FontData::from_static(include_bytes!(
                "../../../assets/fonts/SourceCodePro-Regular.otf"
            ))
            .into(),
        );
        fonts
            .families
            .get_mut(&egui::FontFamily::Monospace)
            .unwrap()
            .insert(0, "Source Code Pro".into());
        cc.egui_ctx.set_fonts(fonts);
        let mut app = Self {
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
            query: String::new(),
            detail_query: String::new(),
            search_section: String::new(),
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
            theme_path,
            logo: None,
            secret: String::new(),
            secret_until: Instant::now(),
            output: None,
            pending_preview: None,
            scan: None,
            show_archived_notes: false,
        };
        if let Ok(image) =
            image::load_from_memory(include_bytes!("../../../assets/stickelbroeck-mark.png"))
        {
            let rgba = image.to_rgba8();
            app.logo = Some(cc.egui_ctx.load_texture(
                "Stickelbroeck Labs",
                egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    &rgba,
                ),
                Default::default(),
            ));
        }
        app.style(&cc.egui_ctx);
        match Bridge::start(cc.egui_ctx.clone()) {
            Ok(b) => app.bridge = Some(b),
            Err(e) => app.error = e,
        }
        app.call("status", json!({}));
        app
    }
    fn style(&self, ctx: &egui::Context) {
        ctx.set_visuals(if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });
        let mut style = (*ctx.global_style()).clone();
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        style.spacing.interact_size.y = 34.0;
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(25.0));
        style.visuals.selection.bg_fill = if self.dark {
            Color32::from_rgb(18, 76, 84)
        } else {
            Color32::from_rgb(199, 230, 233)
        };
        style.visuals.selection.stroke.color = if self.dark {
            Color32::from_rgb(72, 218, 222)
        } else {
            Color32::from_rgb(0, 100, 110)
        };
        style.visuals.override_text_color = Some(if self.dark {
            Color32::from_rgb(218, 228, 237)
        } else {
            Color32::from_rgb(27, 42, 54)
        });
        style.visuals.weak_text_color = Some(if self.dark {
            Color32::from_rgb(148, 168, 185)
        } else {
            Color32::from_rgb(88, 107, 123)
        });
        style.visuals.widgets.noninteractive.fg_stroke.color = if self.dark {
            Color32::from_rgb(218, 228, 237)
        } else {
            Color32::from_rgb(27, 42, 54)
        };
        style.visuals.hyperlink_color = style.visuals.selection.stroke.color;
        if self.dark {
            style.visuals.panel_fill = Color32::from_rgb(14, 21, 28);
            style.visuals.window_fill = Color32::from_rgb(20, 29, 38);
        }
        ctx.set_global_style(style);
    }
    fn call(&mut self, method: &str, args: Value) {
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
                    let _ = clipboard.clear();
                }
                text.zeroize();
            }
        }
    }
    fn clear(&mut self) {
        self.clear_clipboard();
        self.epoch += 1;
        self.busy.clear();
        self.snapshot = json!({});
        self.selected.clear();
        self.form = None;
        self.secret.zeroize();
        self.output = None;
        self.scan = None;
        self.pending_preview = None;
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
            if reply.epoch != self.epoch && reply.method != "fatal" && reply.method != "locked" {
                continue;
            }
            self.busy.remove(&reply.method);
            match reply.value {
                Err(e) => {
                    if e.contains("APP_LOCKED") || reply.method == "fatal" {
                        self.clear();
                    }
                    self.error = e.clone();
                    if let Some(f) = &mut self.form {
                        f.error = e;
                    }
                }
                Ok(v) => match reply.method.as_str() {
                    "locked" => {
                        self.clear();
                        self.call("status", json!({}));
                    }
                    "status" => {
                        let open = v["workspace"]["unlocked"] == true;
                        if !open && self.unlocked {
                            self.clear();
                        }
                        self.status = v;
                    }
                    "unlock" | "snapshot" => {
                        self.unlocked = true;
                        self.snapshot = v;
                        self.password.zeroize();
                        self.confirm.zeroize();
                        if reply.method == "unlock" {
                            self.error.clear();
                        }
                        if self.selected.is_empty()
                            || !list(&self.snapshot, "servers")
                                .iter()
                                .any(|server| s(server, "id") == self.selected)
                        {
                            self.selected = list(&self.snapshot, "servers")
                                .iter()
                                .find(|s| s["archived"] != true)
                                .map(|v| s(v, "id"))
                                .unwrap_or_default();
                        }
                    }
                    "lock" | "restore-backup" => {
                        self.clear();
                        self.call("status", json!({}));
                    }
                    "activity" => {}
                    "save-server" => {
                        self.selected = v.as_str().unwrap_or_default().into();
                        self.section = "Übersicht".into();
                        self.form = None;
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
                    "reveal-credential" => {
                        self.secret = v.as_str().unwrap_or("").into();
                        self.secret_until = Instant::now() + Duration::from_secs(15);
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
                    "grant" => {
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
                        self.form = None;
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
        ui.horizontal(|ui| {
            let mut dark = self.dark;
            ui.selectable_value(&mut dark, false, "Hell");
            ui.selectable_value(&mut dark, true, "Dunkel");
            if dark != self.dark {
                self.dark = dark;
                self.style(ui.ctx());
                if let Some(dir) = self.theme_path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let _ = std::fs::write(&self.theme_path, if dark { "dark" } else { "light" });
            }
        });
    }
    fn brand(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Some(image) = &self.logo {
                egui::Frame::new()
                    .fill(Color32::from_rgb(14, 21, 28))
                    .corner_radius(4.0)
                    .inner_margin(5.0)
                    .show(ui, |ui| {
                        ui.image((image.id(), egui::vec2(27.0, 32.0)));
                    });
            }
            ui.vertical(|ui| {
                ui.label(RichText::new("Stickelbroeck Labs").strong().size(17.0));
                ui.small("IT-Organizer Pro");
            });
        });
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
    fn sidebar(&mut self, ui: &mut egui::Ui) {
        self.brand(ui);
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.strong("Server");
            if ui.button("+ Hinzufügen").clicked() {
                self.add_server();
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text("Server suchen …")
                .desired_width(f32::INFINITY),
        );
        let servers = list(&self.snapshot, "servers");
        if !servers.is_empty() {
            let mut groups = servers.iter().map(|v| s(v, "project")).collect::<Vec<_>>();
            groups.sort();
            groups.dedup();
            egui::ComboBox::from_id_salt("collection")
                .selected_text(if self.collection.is_empty() {
                    "Alle Sammlungen"
                } else {
                    &self.collection
                })
                .width(240.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.collection, String::new(), "Alle Sammlungen");
                    for group in groups {
                        ui.selectable_value(&mut self.collection, group.clone(), group);
                    }
                });
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.favorites, "Favoriten");
                ui.checkbox(&mut self.archived, "Archiv");
            });
        }
        let available = (ui.available_height() - 200.0).max(80.0);
        egui::ScrollArea::vertical()
            .max_height(available)
            .id_salt("server-tree")
            .show(ui, |ui| {
                if servers.is_empty() {
                    ui.add_space(20.0);
                    ui.weak("Deine Server erscheinen hier.");
                }
                let mut sorted = servers.clone();
                sorted.sort_by_key(|v| {
                    (
                        !v["favorite"].as_bool().unwrap_or(false),
                        s(v, "project"),
                        s(v, "name").to_lowercase(),
                    )
                });
                let mut group = String::new();
                for server in sorted {
                    if (server["archived"] == true) != self.archived
                        || self.favorites && server["favorite"] != true
                        || !self.collection.is_empty() && s(&server, "project") != self.collection
                        || !server
                            .to_string()
                            .to_lowercase()
                            .contains(&self.query.to_lowercase())
                    {
                        continue;
                    }
                    if group != s(&server, "project") {
                        group = s(&server, "project");
                        ui.add_space(12.0);
                        ui.small(&group);
                    }
                    let id = s(&server, "id");
                    let selected = self.selected == id
                        && !self.section.starts_with("Alle ")
                        && self.section != "Einstellungen";
                    if ui
                        .selectable_label(
                            selected,
                            format!(
                                "{}{}",
                                if server["favorite"] == true {
                                    "•  "
                                } else {
                                    ""
                                },
                                s(&server, "name")
                            ),
                        )
                        .clicked()
                    {
                        self.selected = id.clone();
                        self.section = "Übersicht".into();
                    }
                    if selected {
                        ui.indent(&id, |ui| {
                            for section in
                                ["Übersicht", "Schlüssel", "Zugänge", "Dokumentation", "Git"]
                            {
                                if ui
                                    .selectable_label(self.section == section, section)
                                    .clicked()
                                {
                                    self.section = section.into();
                                }
                            }
                            egui::CollapsingHeader::new("Weitere Bereiche")
                                .id_salt(&id)
                                .show(ui, |ui| {
                                    for section in ["KI-Freigaben", "Wartung", "Verlauf"] {
                                        if ui
                                            .selectable_label(self.section == section, section)
                                            .clicked()
                                        {
                                            self.section = section.into();
                                        }
                                    }
                                });
                        });
                    }
                }
            });
        ui.separator();
        if ui
            .selectable_label(self.section == "Alle Zugänge", "Alle Zugänge")
            .clicked()
        {
            self.section = "Alle Zugänge".into();
        }
        egui::CollapsingHeader::new("Weitere Werkzeuge").show(ui, |ui| {
            for section in [
                "Alle Schlüssel",
                "Alle Termine",
                "Alle KI-Freigaben",
                "Vorlagen",
            ] {
                if ui
                    .selectable_label(self.section == section, section)
                    .clicked()
                {
                    self.section = section.into();
                }
            }
        });
        if ui
            .selectable_label(self.section == "Einstellungen", "Einstellungen")
            .clicked()
        {
            self.section = "Einstellungen".into();
        }
        if ui.button("App sperren").clicked() {
            self.clear();
            self.call("lock", json!({}));
        }
    }
    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.weak(if self.selected.is_empty() {
                "Arbeitsbereich".into()
            } else {
                format!("{} / {}", s(&self.server(), "name"), self.section)
            });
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
                self.theme(ui);
            });
        });
    }
    fn lock_screen(&mut self, ui: &mut egui::Ui) {
        let exists = self.status["workspace"]["exists"]
            .as_bool()
            .unwrap_or(false);
        ui.vertical_centered(|ui|{
            ui.add_space((ui.available_height()-440.0).max(20.0)/3.0);
            ui.set_max_width(470.0);
            self.brand(ui);
            ui.add_space(22.0);
            self.theme(ui);
            ui.add_space(22.0);
            ui.heading(if exists{
                "Arbeitsbereich entsperren"
            }else{
                "Arbeitsbereich einrichten"
            });
            ui.label(if exists{
                "Deine Daten werden nach Eingabe der Master-Passphrase entschlüsselt."
            }else{
                "Lege eine Master-Passphrase fest. Danach fügst du deinen ersten eigenen Server hinzu."
            });
            ui.add_space(15.0);
            ui.label("Master-Passphrase");
            let response=ui.add(egui::TextEdit::singleline(&mut self.password).password(true).desired_width(420.0));
            if !exists{
                ui.label("Passphrase wiederholen");
                ui.add(egui::TextEdit::singleline(&mut self.confirm).password(true).desired_width(420.0));
                ui.small("Mindestens 12 Zeichen. Ohne Passphrase ist eine Wiederherstellung nur aus einer lesbaren Sicherung möglich.");

            }let enter=response.lost_focus()&&ui.input(|i|i.key_pressed(egui::Key::Enter));
            if (ui.add_enabled(!self.busy.contains("unlock")&&self.bridge.is_some()&&self.status.get("workspace").is_some(),egui::Button::new(if exists{
                "Entsperren"
            }else{
                "Arbeitsbereich anlegen"
            }).min_size(egui::vec2(420.0,40.0))).clicked()||enter)&&!self.busy.contains("unlock"){
                if !exists&&self.password!=self.confirm{
                    self.error="Die Passphrasen stimmen nicht überein.".into();

                }else{
                    self.call("unlock",json!({
                        "password":self.password,"create":!exists
                    }));
                    self.password.zeroize();
                    self.confirm.zeroize();

                }
            }
            if ui.button("Sicherung wiederherstellen").clicked(){
                self.file_form("Sicherung öffnen","preview-backup",false,"itbackup",json!({

                }));

            }
            if exists && ui.button("Vorherigen Stand prüfen").clicked(){
                self.form=Some(Form::new("Vorherigen Stand öffnen","preview-previous").field("password","Master-Passphrase dieses Stands","",Kind::Password));

            }
            if self.busy.contains("unlock"){
                ui.spinner();
                ui.label("Arbeitsbereich wird entschlüsselt …");

            }
            if !self.error.is_empty(){
                ui.colored_label(Color32::from_rgb(220,95,75),&self.error);

            }
        });
    }
    fn main_view(&mut self, ui: &mut egui::Ui) {
        if self.search_section != self.section {
            self.detail_query.clear();
            self.search_section = self.section.clone();
        }
        ui.add_space(12.0);
        if self.section == "Einstellungen" {
            self.settings(ui);
            return;
        }
        if self.section == "Alle Zugänge" {
            self.credentials(ui, "");
            return;
        }
        if self.section == "Alle Schlüssel" {
            self.keys(ui, Value::Null);
            return;
        }
        if self.section == "Alle Termine" {
            self.reminders(ui, Value::Null);
            return;
        }
        if self.section == "Alle KI-Freigaben" {
            self.ai(ui, Value::Null);
            return;
        }
        if self.section == "Vorlagen" {
            self.templates(ui);
            return;
        }
        let server = self.server();
        if server.is_null() {
            ui.add_space(70.0);
            ui.heading(if list(&self.snapshot, "servers").is_empty() {
                "Dein erster Server"
            } else {
                "Server auswählen"
            });
            ui.label("Füge einen Server hinzu. Schlüssel, Zugänge und Dokumentation ordnest du ihm anschließend zu.");
            ui.add_space(12.0);
            if ui.button("+ Server hinzufügen").clicked() {
                self.add_server();
            }
            return;
        }
        ui.horizontal_wrapped(|ui|{
            ui.heading(s(&server,"name"));
            if ui.button(if server["favorite"]==true{
                "Favorisiert"
            }else{
                "Favorit"
            }).clicked(){
                self.call("favorite",json!({
                    "id":self.selected
                }));

            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                ui.menu_button("Mehr",|ui|{
                    if ui.button("Server verschlüsselt exportieren").clicked(){
                        self.export_server(&server);
                        ui.close();

                    }
                    if ui.button(if server["archived"]==true{
                        "Wiederherstellen"
                    }else{
                        "Archivieren"
                    }).clicked(){
                        let mut f=Form::new("Serverarchiv ändern","archive-server").confirm("Dokumentation und Zugänge bleiben erhalten. KI-Freigaben werden widerrufen.");
                        f.args=json!({
                            "id":self.selected
                        });
                        self.form=Some(f);
                        ui.close();

                    }
                    if ui.button("Als Vorlage speichern").clicked(){
                        let mut f=Form::new("Vorlage speichern","save-template").field("name","Name",s(&server,"name"),Kind::Text);
                        f.args=json!({
                            "id":self.selected
                        });
                        self.form=Some(f);
                        ui.close();

                    }
                });
                if ui.button("Bearbeiten").clicked(){
                    self.form=Some(forms::server(server.clone(),&self.snapshot));

                }
            });

        });

        if !s(&server, "purpose").is_empty() {
            ui.label(s(&server, "purpose"));
        }
        ui.add_space(18.0);
        match self.section.as_str() {
            "Übersicht" => self.overview(ui, &server),
            "Schlüssel" => self.keys(ui, server),
            "Zugänge" => {
                self.connection(ui, &server);
                ui.separator();
                self.credentials(ui, &s(&server, "id"));
            }
            "Dokumentation" => self.notes(ui, &server),
            "Git" => self.git(ui, &server),
            "KI-Freigaben" => self.ai(ui, server),
            "Wartung" => self.reminders(ui, server),
            "Verlauf" => {
                for h in list(&server, "history").iter().rev() {
                    ui.horizontal_wrapped(|ui| {
                        ui.weak(s(h, "date"));
                        ui.label(s(h, "text"));
                    });
                }
            }
            _ => {}
        }
    }
    fn overview(&mut self, ui: &mut egui::Ui, server: &Value) {
        self.connection(ui, server);
        ui.add_space(16.0);
        egui::CollapsingHeader::new("Serverdaten").show(ui, |ui| {
            egui::Grid::new("facts")
                .num_columns(2)
                .spacing(egui::vec2(24.0, 12.0))
                .show(ui, |ui| {
                    for (key, label) in [
                        ("host", "Adresse"),
                        ("user", "Benutzer"),
                        ("os", "Betriebssystem"),
                        ("role", "Rolle"),
                        ("environment", "Umgebung"),
                        ("project", "Sammlung"),
                        ("owner", "Verantwortlich"),
                    ] {
                        ui.weak(label);
                        ui.label(if s(server, key).is_empty() {
                            "Nicht angegeben".into()
                        } else {
                            s(server, key)
                        });
                        ui.end_row();
                    }
                });
        });
        ui.add_space(20.0);
        let notes = list(server, "notes");
        if let Some(note) = notes.iter().rev().find(|n| n["archived"] != true) {
            ui.horizontal(|ui| {
                ui.strong("Letzte Notiz");
                if ui.link("Dokumentation öffnen").clicked() {
                    self.section = "Dokumentation".into();
                }
            });
            ui.label(RichText::new(s(note, "title")).strong());
            ui.label(s(note, "text").chars().take(600).collect::<String>());
            ui.weak(s(note, "date"));
        } else {
            ui.weak("Noch keine Dokumentation zu diesem Server.");
            if ui.button("Erste Notiz hinzufügen").clicked() {
                self.note_form(Value::Null);
            }
        }
        let pending = list(server, "reminders")
            .into_iter()
            .filter(|v| v["done"] != true)
            .collect::<Vec<_>>();
        if !pending.is_empty() {
            ui.add_space(20.0);
            ui.strong("Offene Termine");
            for r in pending.iter().take(3) {
                ui.label(format!("{}  —  {}", s(r, "due"), s(r, "title")));
            }
            if ui.link("Wartung öffnen").clicked() {
                self.section = "Wartung".into();
            }
        }
    }
    fn connection(&mut self, ui: &mut egui::Ui, server: &Value) {
        egui::Frame::group(ui.style()).inner_margin(18.0).show(ui,|ui|{
            ui.strong("Zugang");
            ui.horizontal_wrapped(|ui|{
                ui.label(RichText::new(format!("{}{}:{}",if s(server,"user").is_empty(){
                    String::new()
                }else{
                    format!("{}@",s(server,"user"))
                },s(server,"host"),server["port"])).monospace().size(19.0));
                ui.weak(s(server,"protocol"));

            });
            let key=list(&self.snapshot,"keys").into_iter().find(|k|s(k,"id")==s(server,"keyId"));
            if let Some(key)=key{
                ui.label(format!("Schlüssel: {}{}",s(&key,"name"),if key["archived"]==true{
                    " (archiviert)"
                }else{
                    ""
                }));
                ui.weak(s(&key,"fingerprint"));

            }else{
                ui.weak("Noch kein SSH-Schlüssel zugeordnet.");

            }
            if !s(server,"network").is_empty(){
                ui.label(s(server,"network"));

            }let pin=list(&self.snapshot,"hostPins").into_iter().find(|p|s(p,"host")==s(server,"host")&&p["port"]==server["port"]);
            if let Some(pin)=pin{
                ui.label("Hostschlüssel bestätigt");
                ui.weak(s(&pin,"fingerprint"));

            }else{
                ui.weak("Hostschlüssel noch nicht bestätigt.");

            }
            ui.small("Dokumentierter Zugang. Eine erfolgreiche Prüfung bestätigt die Verbindung nur zum Prüfzeitpunkt.");
            if s(server,"protocol")=="SSH"{
                ui.horizontal_wrapped(|ui|{
                    if ui.button("Hostschlüssel prüfen").clicked(){
                        self.call("host-scan",json!({
                            "id":self.selected
                        }));

                    }
                    if ui.button("SSH-Anmeldung testen").clicked(){
                        self.call("ssh-test",json!({
                            "id":self.selected
                        }));

                    }
                    if ui.button("Schlüssel zuordnen").clicked(){
                        self.form=Some(forms::server(server.clone(),&self.snapshot));

                    }
                });

            }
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
    fn keys(&mut self, ui: &mut egui::Ui, server: Value) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("SSH-Schlüssel");
            if ui.button("Importieren").clicked() {
                self.import_key();
            }
            if ui.button("Ed25519 erzeugen").clicked() {
                let mut f = Form::new("SSH-Schlüssel erzeugen", "generate-key").field(
                    "name",
                    "Name",
                    "",
                    Kind::Text,
                );
                f.args =
                    json!({"serverId":if server.is_null(){String::new()}else{s(&server,"id")}});
                self.form = Some(f);
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.detail_query)
                .hint_text("Schlüsselname oder Fingerprint suchen"),
        );
        let keyids = list(&self.snapshot, "privateKeyIds");
        let keys = list(&self.snapshot, "keys");
        for key in keys {
            if !key
                .to_string()
                .to_lowercase()
                .contains(&self.detail_query.to_lowercase())
            {
                continue;
            }
            if !server.is_null()
                && s(&server, "keyId") != s(&key, "id")
                && !list(&server, "repositories")
                    .iter()
                    .any(|r| s(r, "keyId") == s(&key, "id"))
            {
                continue;
            }
            ui.push_id(s(&key,"id"),|ui|{
                ui.add_space(12.0);
                ui.separator();
                ui.strong(format!("{}{}",s(&key,"name"),if key["archived"]==true{
                    " · Archiv"
                }else{
                    ""
                }));
                ui.monospace(s(&key,"fingerprint"));
                ui.weak(if keyids.contains(&key["id"]){
                    "Privater Schlüssel im verschlüsselten Tresor"
                }else if s(&key,"publicKey").is_empty(){
                    "Nur übernommene Metadaten – Schlüsseldatei noch importieren"
                }else{
                    "Öffentlicher Schlüssel"
                });
                ui.horizontal_wrapped(|ui|{
                    if ui.button("Bearbeiten").clicked(){
                        let f=Form::new("Schlüssel bearbeiten","save-key").field("name","Name",s(&key,"name"),Kind::Text).field("purpose","Zweck",s(&key,"purpose"),Kind::Text);
                        self.form=Some(f.args(json!({
                            "id":key["id"]
                        })));

                    }
                    if ui.button("Öffentlich exportieren").clicked(){
                        if let Some(path)=rfd::FileDialog::new().set_file_name(format!("{}.pub",s(&key,"name"))).save_file(){
                            self.call("export-public",json!({
                                "id":key["id"],"path":path.to_string_lossy()
                            }));

                        }
                    }
                    if ui.button("Verschlüsselt exportieren").clicked(){
                        self.file_form("Schlüsselpaket exportieren","export-key",true,"itkey",json!({
                            "id":key["id"],"private":true
                        }));

                    }
                    ui.menu_button("Mehr",|ui|{
                        if ui.button("Archivstatus ändern").clicked(){
                            self.call("archive-key",json!({
                                "id":key["id"]
                            }));
                            ui.close();

                        }
                        if ui.button("Rotieren").clicked(){
                            let mut f=Form::new("Schlüssel rotieren","rotate-key").field("name","Neuer Schlüsselname",format!("{}-neu",s(&key,"name")),Kind::Text).confirm("Alle lokalen Zuordnungen auf den neuen Schlüssel ändern. Den öffentlichen Schlüssel muss ich selbst auf den Zielsystemen hinterlegen.");
                            f.args=json!({
                                "id":key["id"]
                            });
                            self.form=Some(f);
                            ui.close();

                        }
                        if ui.button("Lokal entfernen").clicked(){
                            let mut f=Form::new("Schlüssel entfernen","delete-key").confirm("Schlüsselmaterial und lokale Zuordnungen entfernen. Das widerruft keinen Zugang auf dem Zielserver.");
                            f.args=json!({
                                "id":key["id"]
                            });
                            self.form=Some(f);
                            ui.close();

                        }
                    });

                });

            });
        }
    }
    fn credentials(&mut self, ui: &mut egui::Ui, server_id: &str) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Passwörter und Tokens");
            if ui.button("Zugang hinzufügen").clicked() {
                self.credential_form(json!({"serverId":server_id,"kind":"password"}));
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.detail_query)
                .hint_text("Zugang oder Konto suchen"),
        );
        let entries = list(&self.snapshot, "credentials");
        for c in entries {
            if !c
                .to_string()
                .to_lowercase()
                .contains(&self.detail_query.to_lowercase())
            {
                continue;
            }
            if !server_id.is_empty() && s(&c, "serverId") != server_id {
                continue;
            }
            ui.push_id(s(&c, "id"), |ui| {
                ui.separator();
                ui.strong(s(&c, "name"));
                ui.weak(format!("{} · {}", s(&c, "kind"), s(&c, "username")));
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Anzeigen").clicked() {
                        self.call("reveal-credential", json!({"id":c["id"]}));
                    }
                    if ui.button("Bearbeiten").clicked() {
                        self.credential_form(c.clone());
                    }
                    if ui.button("Löschen").clicked() {
                        let mut f = Form::new("Zugang löschen", "delete-credential")
                            .confirm("Diesen Zugang aus dem lokalen Tresor löschen.");
                        f.args = json!({"id":c["id"]});
                        self.form = Some(f);
                    }
                });
            });
        }
    }
    fn credential_form(&mut self, c: Value) {
        let f = Form::from_entity("Zugang speichern", "save-credential", "credential", c)
            .input("name", "Bezeichnung", Kind::Text)
            .input(
                "kind",
                "Art",
                Kind::Choice(
                    [
                        ("password", "Passwort"),
                        ("token", "Token"),
                        ("api-key", "API-Schlüssel"),
                    ]
                    .map(|(a, b)| (a.into(), b.into()))
                    .into(),
                ),
            )
            .input(
                "serverId",
                "Server",
                forms::options(&self.snapshot, "servers"),
            )
            .input(
                "repositoryId",
                "Git-Repository (optional)",
                forms::repository_options(&self.snapshot),
            )
            .input("username", "Konto", Kind::Text)
            .input("url", "Dienst-URL ohne Token", Kind::Text)
            .field(
                "secret",
                "Passwort / Token (beim Bearbeiten leer lassen zum Beibehalten)",
                "",
                Kind::Password,
            );
        self.form = Some(f);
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
            egui::TextEdit::singleline(&mut self.detail_query)
                .hint_text("Dokumentation durchsuchen"),
        );
        for n in list(server, "notes") {
            if !n
                .to_string()
                .to_lowercase()
                .contains(&self.detail_query.to_lowercase())
            {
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
    fn ai(&mut self, ui: &mut egui::Ui, server: Value) {
        ui.heading("KI-Freigaben");
        ui.label("Codex und Claude Code greifen über den lokalen MCP-Broker zu. Private Schlüssel werden nicht an den KI-Client übergeben. Jede Änderung erfordert eine Einzelbestätigung.");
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
            ui.colored_label(Color32::from_rgb(200,110,50), "Betriebssystem-Sperrüberwachung ist nicht vollständig verbunden. Die automatische Inaktivitätssperre bleibt aktiv.");
        } else if monitor["supported"] != true {
            ui.label("Auf diesem System ist die Desktop-Sperrüberwachung noch nicht verfügbar. Die App sperrt nach Inaktivität.");
        }
        if !s(&self.status, "backupError").is_empty() {
            ui.colored_label(
                Color32::from_rgb(220, 95, 75),
                format!("Automatische Sicherung: {}", s(&self.status, "backupError")),
            );
        }
        ui.add_space(25.0);
        ui.strong("IT-Organizer Pro · Stickelbroeck Labs");
        ui.label("Version 1.0.0 · Native Desktop-Ausgabe");
        ui.weak(format!(
            "Datenverzeichnis: {}",
            s(&self.status["workspace"], "directory")
        ));
        ui.small("Sicherungen aus früheren Ausgaben lassen sich oben importieren.");
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(mut form) = self.form.take() {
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
            egui::Modal::new(egui::Id::unique("form")).show(ctx, |ui| {
                let busy = self.busy.contains(&form.method);
                ui.add_enabled_ui(!busy, |ui| {
                    submit = form.ui(ui);
                });
                if busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Vorgang läuft …");
                    });
                }
                if ui
                    .button(if busy {
                        "Dialog schließen"
                    } else {
                        "Abbrechen"
                    })
                    .clicked()
                {
                    cancel = true;
                }
            });
            if !cancel {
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
            egui::Modal::new(egui::Id::unique("preview")).show(ctx,|ui|{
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
            egui::Modal::new(egui::Id::unique("hostscan")).show(ctx, |ui| {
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
            egui::Modal::new(egui::Id::unique("secret")).show(ctx, |ui| {
                ui.heading("Geheimer Wert");
                ui.small("Wird nach 15 Sekunden oder beim Schließen ausgeblendet.");
                ui.add(egui::TextEdit::multiline(&mut self.secret.as_str()).desired_width(460.0));
                if ui.button("Für 30 Sekunden kopieren").clicked() {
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
                if ui.button("Schließen").clicked() {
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
            egui::Modal::new(egui::Id::unique("output")).show(ctx, |ui| {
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
            egui::Modal::new(egui::Id::unique("approval")).show(ctx,|ui|{
                ui.set_max_width(700.0);
                ui.heading("KI möchte einen Befehl ausführen");
                ui.label(format!("{} · {}",s(&p,"label"),list(&self.snapshot,"servers").iter().find(|server|server["id"]==p["serverId"]).map(|server|s(server,"name")).unwrap_or_else(||s(&p,"serverId"))));
                ui.label("Prüfe den vollständigen Befehl und mögliche Auswirkungen. Die Freigabe gilt genau einmal.");
                egui::ScrollArea::both().max_height(350.0).show(ui, |ui| {
 ui.monospace(s(&p,"command"));

                });
                ui.horizontal(|ui|{
                    if ui.button("Ablehnen").clicked(){
                        self.call("approve",json!({
                            "id":p["id"],"allow":false
                        }));

                    }
                    if ui.button("Diesen Befehl einmal erlauben").clicked(){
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
        ctx.request_repaint_after(Duration::from_millis(250));
        if self.unlocked {
            egui::Panel::bottom("statusbar")
                .resizable(false)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.small(
                            if self.busy.iter().any(|m| m != "status" && m != "activity") {
                                "Vorgang läuft …"
                            } else {
                                "Lokaler verschlüsselter Arbeitsbereich"
                            },
                        );
                        ui.small(format!(
                            "{} Server · {} Schlüssel",
                            list(&self.snapshot, "servers").len(),
                            list(&self.snapshot, "keys").len()
                        ));
                        if !self.busy.is_empty() {
                            ui.spinner();
                        }
                        if !self.error.is_empty() {
                            ui.colored_label(Color32::from_rgb(225, 110, 85), &self.error);
                        } else if !self.message.is_empty() {
                            ui.small(&self.message);
                        }
                    });
                });
            egui::Panel::left("sidebar")
                .default_size(280.0)
                .size_range(240.0..=400.0)
                .show(ui, |ui| {
                    self.sidebar(ui);
                });
            egui::Panel::top("toolbar")
                .resizable(false)
                .show(ui, |ui| self.header(ui));
            egui::CentralPanel::default()
                .frame(egui::Frame::central_panel(ui.style()).inner_margin(24.0))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.main_view(ui));
                });
        } else {
            egui::CentralPanel::default().show(ui, |ui| self.lock_screen(ui));
        }
        self.dialogs(&ctx);
        #[cfg(feature = "ui-test")]
        ui_test::capture(self, &ctx);
    }
}
fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("IT-Organizer Pro · Stickelbroeck Labs")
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
    eframe::run_native(
        "de.stickelbroeck.itorganizer.native",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
