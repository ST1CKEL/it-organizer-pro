//! Opt-in visual harness; excluded from distributed builds.
use super::*;
pub fn drive(app: &mut App, ctx: &egui::Context) {
    if std::env::var_os("ITOP_UI_SHOT").is_none() {
        return;
    }
    let data = PathBuf::from(std::env::var("ITOP_DATA_DIR").unwrap());
    assert!(
        data.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("itop-ui-")
            && data.parent().unwrap().canonicalize().unwrap()
                == std::env::temp_dir().canonicalize().unwrap(),
        "UI tests require an isolated temporary directory"
    );
    app.test_frames += 1;
    if !app.test_started && app.status.get("workspace").is_some() {
        app.test_started = true;
        app.dark = std::env::var("ITOP_UI_THEME").unwrap_or_default() != "light";
        app.preferences.theme = if std::env::var("ITOP_UI_THEME").unwrap_or_default() == "system" {
            preferences::Theme::System
        } else if app.dark {
            preferences::Theme::Dark
        } else {
            preferences::Theme::Light
        };
        app.preferences.density =
            if std::env::var("ITOP_UI_DENSITY").unwrap_or_default() == "compact" {
                preferences::Density::Compact
            } else {
                preferences::Density::Comfortable
            };
        app.style(ctx);
        if !matches!(
            std::env::var("ITOP_UI_VIEW").unwrap_or_default().as_str(),
            "locked" | "lock-keyboard"
        ) {
            app.call("unlock", json!({"password":"ui-test-passphrase-only", "create":app.status["workspace"]["exists"] != true}));
        }
    }
    if std::env::var_os("ITOP_UI_SYSTEM_THEME_CONFIG").is_some() {
        super::ui_theme_test::drive(app, ctx);
        return;
    }
    if std::env::var_os("ITOP_UI_LARGE_RPC_REPORT").is_some() {
        super::ui_large_rpc_test::drive(app, ctx);
        return;
    }
    if std::env::var_os("ITOP_UI_COMPARISON_CONFIG").is_some() {
        super::ui_comparison_test::drive(app, ctx);
        return;
    }
    if std::env::var_os("ITOP_UI_TEAM_CONFIG").is_some() {
        super::ui_team_live::drive(app, ctx);
        return;
    }
    if std::env::var_os("ITOP_UI_LIVE_CONFIG").is_some() {
        super::ui_live_test::drive(app, ctx);
        return;
    }
    if app.unlocked {
        match std::env::var("ITOP_UI_VIEW").unwrap_or_default().as_str() {
            "server" | "ssh" | "vnc" | "credentials" | "keys" | "credential-form" | "vnc-form"
            | "settings" | "app-info" | "commands" => {
                if list(&app.snapshot, "servers").is_empty() {
                    app.snapshot["servers"] = json!([
                        {"id":"visual-1", "name":"Produktionsserver Berlin", "host":"192.0.2.10", "port":22, "user":"deploy", "protocol":"SSH", "project":"Produktion", "purpose":"Webanwendungen und zentrale Dienste", "notes":[], "repositories":[], "reminders":[]},
                        {"id":"visual-2", "name":"Backup und Archiv", "host":"192.0.2.20", "project":"Infrastruktur"},
                        {"id":"visual-3", "name":"Entwicklung – sehr langer Servername zum Prüfen", "host":"192.0.2.30", "project":"Entwicklung"}
                    ]);
                    app.snapshot["servers"][0]["keyId"] = json!("visual-key");
                    app.snapshot["servers"][0]["repositories"] =
                        json!([{"id":"visual-repo","name":"Webportal","keyId":"visual-key"}]);
                    app.snapshot["keys"] = json!([{"id":"visual-key","name":"Administration Produktion","fingerprint":"SHA256:BeispielNurFuerDarstellungspruefung","publicKey":"visual-only","archived":false}]);
                    app.snapshot["privateKeyIds"] = json!(["visual-key"]);
                    app.snapshot["credentials"] = json!([
                        {"id":"visual-credential","name":"VNC-Konsole","kind":"password","serverId":"visual-1","repositoryId":"","username":"administrator","url":""},
                        {"id":"visual-token","name":"Deployment API","kind":"token","serverId":"visual-1","repositoryId":"visual-repo","username":"deploy-bot","url":"https://example.invalid/api"}
                    ]);
                    app.snapshot["servers"][0]["notes"] = json!([{"id":"visual-note","title":"Betrieb und Wartung","text":"Webportal und zentrale Dienste. Wartungsfenster am Samstag abstimmen.","date":"2026-10-31"}]);
                    if let Ok(path) = std::env::var("ITOP_UI_TERMINAL_INPUT") {
                        if let Ok(bytes) = std::fs::read(path) {
                            app.terminal.feed(&bytes);
                        }
                    } else {
                        app.terminal.feed(b"\x1b[32mTerminal-Darstellungspruefung\x1b[0m\r\nCursor, Farben und Unicode werden nativ dargestellt.\r\n");
                    }
                }
                if app.selected.is_empty() {
                    app.selected = "visual-1".into();
                }
                app.section = match std::env::var("ITOP_UI_VIEW").unwrap_or_default().as_str() {
                    "ssh" => "SSH-Konsole",
                    "vnc" => "VNC Viewer",
                    "credentials" => "Alle Zugänge",
                    "keys" => "Alle Schlüssel",
                    "settings" | "app-info" => "Einstellungen",
                    _ => "Übersicht",
                }
                .into();
                if app.form.is_none() {
                    match std::env::var("ITOP_UI_VIEW").unwrap_or_default().as_str() {
                        "credential-form" => {
                            app.credential_form(json!({"serverId":"visual-1","kind":"password"}))
                        }
                        "vnc-form" => {
                            let server = app.server();
                            app.vnc_form(&server);
                        }
                        _ => {}
                    }
                }
            }
            "form" if app.form.is_none() => app.add_server(),
            "catalog-grant" if app.form.is_none() => app.grant_catalog(),
            "catalog-approval" => {
                app.status["broker"]["pending"] = json!([{
                    "id":"visual-only", "serverId":"", "label":"Codex", "kind":"catalog",
                    "command":serde_json::to_string_pretty(&json!({
                        "keys":[], "servers":[{"action":"add", "before":null,
                        "after":{"name":"Beispielserver", "host":"192.0.2.10", "port":22,
                        "user":"root", "os":"Debian 13", "services":["Docker", "Nginx"],
                        "notes":[{"title":"Grundinventar", "text":"Per SSH geprüft; keine Geheimnisse erfasst."}]}}]
                    })).unwrap()
                }]);
            }
            _ => {}
        }
    }
    if app.unlocked && std::env::var_os("ITOP_UI_SHOW_SIDEBAR").is_some() {
        app.sidebar_open = true;
        app.sidebar_initialized = true;
    }
    if app.unlocked && std::env::var_os("ITOP_UI_ACTIVE_SESSIONS").is_some() {
        app.ssh_connected = true;
        app.ssh_server = "visual-1".into();
        app.vnc_connected = true;
        app.vnc_server = "visual-3".into();
        // These are static rendering fixtures, never backend sessions.
        app.remote_poll = Instant::now();
    }
    if app.unlocked
        && std::env::var("ITOP_UI_VIEW").unwrap_or_default() == "commands"
        && !app.commands.open
    {
        app.open_commands(ctx);
        app.commands.query = std::env::var("ITOP_UI_COMMAND_QUERY").unwrap_or_default();
    }
    super::ui_command_test::drive(app, ctx);
    super::ui_team_test::fixture(app, ctx);
    super::ui_lock_test::drive(app, ctx);
    clipboard_test(app);
}
static CLIPBOARD_TEST: std::sync::Mutex<(u8, Option<Instant>)> = std::sync::Mutex::new((0, None));
fn clipboard_test(app: &mut App) {
    if std::env::var_os("ITOP_UI_CLIPBOARD_TEST").is_none() {
        return;
    }
    let mut state = CLIPBOARD_TEST.lock().unwrap();
    const SECRET: &str = "itop-vm-artificial-secret";
    if state.0 == 0 && app.unlocked {
        app.secret = SECRET.into();
        app.secret_until = Instant::now() + Duration::from_secs(15);
        app.copy_text(SECRET.into(), true);
        assert_eq!(app.clipboard.as_mut().unwrap().get_text().unwrap(), SECRET);
        eprintln!("VM clipboard stage 1: copied");
        state.0 = 1;
        state.1 = Some(Instant::now());
    }
    if state.0 == 1 && state.1.unwrap().elapsed() >= Duration::from_secs(17) {
        assert!(app.secret.is_empty(), "15-second secret display timeout");
        assert_eq!(
            app.clipboard.as_mut().unwrap().get_text().unwrap(),
            SECRET,
            "clipboard remains before 30 seconds"
        );
        eprintln!("VM clipboard stage 2: display timeout");
        state.0 = 2;
    }
    if state.0 == 2 && state.1.unwrap().elapsed() >= Duration::from_secs(32) {
        assert_ne!(
            app.clipboard.as_mut().unwrap().get_text().ok().as_deref(),
            Some(SECRET),
            "30-second clipboard cleanup"
        );
        eprintln!("VM clipboard stage 3: clipboard timeout");
        app.copy_text(SECRET.into(), true);
        app.clipboard
            .as_mut()
            .unwrap()
            .set_text("separately-copied-test-text".to_owned())
            .unwrap();
        app.clear_clipboard();
        assert_eq!(
            app.clipboard.as_mut().unwrap().get_text().unwrap(),
            "separately-copied-test-text",
            "unrelated clipboard content survives"
        );
        eprintln!("VM clipboard stage 4: preserved unrelated text");
        app.copy_text(SECRET.into(), true);
        app.clear();
        assert_ne!(
            app.clipboard.as_mut().unwrap().get_text().ok().as_deref(),
            Some(SECRET),
            "locking frontend clears owned clipboard"
        );
        app.call("lock", json!({}));
        std::fs::write(std::env::var("ITOP_UI_REPORT").unwrap(),r#"{"secretTimeout15s":true,"clipboardTimeout30s":true,"unrelatedClipboardPreserved":true,"lockClearsClipboard":true}"#).unwrap();
        println!("PASS native VM clipboard, real 15/30-second timers, ownership and lock cleanup");
        state.0 = 3;
    }
}
pub fn capture(app: &mut App, ctx: &egui::Context) {
    if std::env::var_os("ITOP_UI_LIVE_CONFIG").is_some()
        || std::env::var_os("ITOP_UI_TEAM_CONFIG").is_some()
        || std::env::var_os("ITOP_UI_COMPARISON_CONFIG").is_some()
        || std::env::var_os("ITOP_UI_LARGE_RPC_REPORT").is_some()
        || std::env::var_os("ITOP_UI_SYSTEM_THEME_CONFIG").is_some()
        || std::env::var_os("ITOP_UI_COMMAND_TEST").is_some()
        || std::env::var("ITOP_UI_VIEW").unwrap_or_default() == "lock-keyboard"
    {
        return;
    }
    let clipboard_mode = std::env::var_os("ITOP_UI_CLIPBOARD_TEST").is_some();
    if !clipboard_mode
        && std::env::var("ITOP_UI_VIEW").unwrap_or_default() != "locked"
        && !app.unlocked
    {
        return;
    }
    if std::env::var_os("ITOP_UI_CLIPBOARD_TEST").is_some() && CLIPBOARD_TEST.lock().unwrap().0 < 3
    {
        return;
    }
    if let Ok(path) = std::env::var("ITOP_UI_SHOT") {
        if std::env::var("ITOP_UI_VIEW").as_deref() == Ok("app-info")
            && ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("test-app-info-visible"))) == Some(true)
        {
            let ready = PathBuf::from(&path).with_extension("ready");
            if !ready.exists() {
                std::fs::write(ready, "App-Info is fully visible").unwrap();
            }
        }
        if app.test_frames > 20
            && app.last_activity.elapsed() > Duration::from_secs(3)
            && !app.test_captured
            && app.busy.is_empty()
        {
            app.test_captured = true;
            if !clipboard_mode {
                if let Ok(path) = std::env::var("ITOP_UI_REPORT") {
                    std::fs::write(path,json!({"lockFormVisible":ctx.data(|data|data.get_temp::<bool>(egui::Id::unique("test-lock-form-visible"))),"unlocked":app.unlocked,"workspacePickerVisible":ctx.data(|data|data.get_temp::<bool>(egui::Id::unique("test-workspace-picker-visible"))),"section":app.section.as_str(),"servers":list(&app.snapshot,"servers").len(),"sidebarToolsVisible":ctx.data(|data|data.get_temp::<bool>(egui::Id::unique("test-sidebar-tools-visible"))),"sidebarSearchVisible":ctx.data(|data|data.get_temp::<bool>(egui::Id::unique("test-sidebar-search-visible"))),"sidebarSelectionVisible":ctx.data(|data|data.get_temp::<bool>(egui::Id::unique("test-sidebar-selection-visible"))),"appInfoVisible":ctx.data(|d|d.get_temp::<bool>(egui::Id::unique("test-app-info-visible"))),"publisherLinkKeyboardFocus":ctx.data(|d|d.get_temp::<bool>(egui::Id::unique("test-publisher-link-focus")))}).to_string()).unwrap();
                }
            }
            let ctx = ctx.clone();
            ctx.clone()
                .send_viewport_cmd(egui::ViewportCommand::Screenshot(
                    egui::ScreenshotCallback::new(move |shot| {
                        let rgba: Vec<u8> = shot.pixels.iter().flat_map(|p| p.to_array()).collect();
                        image::save_buffer(
                            &path,
                            &rgba,
                            shot.size[0] as u32,
                            shot.size[1] as u32,
                            image::ColorType::Rgba8,
                        )
                        .unwrap();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }),
                ));
        }
    }
}
