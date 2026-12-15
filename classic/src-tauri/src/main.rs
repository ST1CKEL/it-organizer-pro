#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod agent;
mod attachments;
mod backup;
mod catalog;
mod credentials;
mod crypto;
mod master;
mod platform;
mod system_lock;
mod updates;
mod vault;
mod workspace;
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;

struct Storage {
    path: PathBuf,
    write_lock: Mutex<()>,
    #[cfg(feature = "smoke-test")]
    _temp: Option<tempfile::TempDir>,
}

pub(crate) fn lock_all(app: &tauri::AppHandle, reason: &str) {
    let master = app.state::<Arc<master::Master>>();
    master.deny();
    app.state::<credentials::Clipboard>().clear(app,true);
    app.state::<Arc<agent::Broker>>().begin_lock();
    let _ = app.emit("app-locked", serde_json::json!({"reason":reason}));
    master.workspace.lock();
    app.state::<Arc<vault::Vault>>().lock();
    app.state::<Arc<backup::Backups>>().clear();
    app.state::<Arc<agent::Broker>>().lock();
}
#[tauri::command]
fn master_status(
    app: tauri::AppHandle,
    master: State<'_, Arc<master::Master>>,
    vault: State<'_, Arc<vault::Vault>>,
) -> serde_json::Value {
    let unlocked = master.allowed();
    if !unlocked && !master.is_opening() && master.workspace.has_session() {
        lock_all(&app, "inactivity");
    }
    serde_json::json!({"exists":master.exists(),"unlocked":unlocked,"existingVault":vault.path.exists(),"existingCatalog":master.workspace.directory.join("catalog.json").exists()||master.workspace.directory.join("catalog.age").exists(),"web":false,"recoverable":true,"idleMinutes":master.workspace.idle_minutes(),"remainingSeconds":master.workspace.remaining_seconds(),"pendingSave":master.workspace.has_pending(),"systemLock":system_lock::status()})
}
#[tauri::command]
async fn master_unlock(
    app: tauri::AppHandle,
    master: State<'_, Arc<master::Master>>,
    vault: State<'_, Arc<vault::Vault>>,
    passphrase: String,
    create: bool,
) -> Result<(), String> {
    let m = master.inner().clone();
    let v = vault.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        m.unlock(passphrase, create, &v)?;
        app.state::<Arc<agent::Broker>>().reload_audit();
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn master_lock(app: tauri::AppHandle) {
    lock_all(&app, "manual");
}
#[tauri::command]
fn master_activity(
    master: State<'_, Arc<master::Master>>,
    vault: State<'_, Arc<vault::Vault>>,
) -> Result<(), String> {
    let seconds = master.workspace.touch()?;
    vault.touch(seconds);
    Ok(())
}
#[tauri::command]
async fn change_master_passphrase(
    master: State<'_, Arc<master::Master>>,
    current_passphrase: String,
    new_passphrase: String,
) -> Result<(), String> {
    let m = master.inner().clone();
    tauri::async_runtime::spawn_blocking(move || m.change(current_passphrase, new_passphrase))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
fn set_security_preferences(
    workspace: State<'_, Arc<workspace::Workspace>>,
    vault: State<'_, Arc<vault::Vault>>,
    idle_minutes: u64,
) -> Result<(), String> {
    workspace.set_idle(idle_minutes)?;
    workspace.write_json("security", &serde_json::json!({"idleMinutes":idle_minutes}))?;
    vault.touch(workspace.remaining_seconds());
    Ok(())
}
fn guarded_handler<R: tauri::Runtime>(
    handler: impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static,
) -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
    move |invoke| {
        #[cfg(feature = "smoke-test")]
        if std::env::var_os("IT_ORGANIZER_SMOKE_REPORT").is_some()
            && ["smoke_report", "smoke_capture", "smoke_window_size"].contains(&invoke.message.command())
        {
            return handler(invoke);
        }
        if ![
            "master_status",
            "master_unlock",
            "preview_full_backup",
            "restore_full_backup",
            "discard_full_backup",
            "stage_catalog_draft",
        ]
        .contains(&invoke.message.command())
            && !invoke
                .message
                .webview_ref()
                .state::<Arc<master::Master>>()
                .allowed()
        {
            invoke.resolver.reject("APP_LOCKED");
            true
        } else {
            handler(invoke)
        }
    }
}

#[tauri::command]
fn app_info(app: tauri::AppHandle, state: State<'_, Storage>) -> serde_json::Value {
    serde_json::json!({"catalogPath":state.path.display().to_string(),"version":app.package_info().version.to_string(),
        "platform":std::env::consts::OS,"architecture":std::env::consts::ARCH,
        "experimental":!cfg!(target_os="linux"),"sshExecution":platform::SSH_EXECUTION,
        "desktopUpdates":platform::DESKTOP_UPDATES})
}
#[tauri::command]
fn catalog_session(
    workspace: State<'_, Arc<workspace::Workspace>>,
) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({"token":workspace.draft_token()?}))
}
#[tauri::command]
fn stage_catalog_draft(
    workspace: State<'_, Arc<workspace::Workspace>>,
    json: String,
    token: String,
) -> Result<(), String> {
    workspace.stage_draft(json, token)
}
#[tauri::command]
fn load_catalog(workspace: State<'_, Arc<workspace::Workspace>>) -> Result<Option<String>, String> {
    workspace.read_catalog()
}
#[tauri::command]
fn save_catalog(
    broker: State<'_, Arc<agent::Broker>>,
    storage: State<'_, Storage>,
    workspace: State<'_, Arc<workspace::Workspace>>,
    json: String,
) -> Result<(), String> {
    let _guard=storage.write_lock.lock().map_err(|_|"Speichern blockiert")?;
    let normalized=catalog::validate(&json)?;
    broker.save_catalog(&workspace,&normalized)
}
#[tauri::command]
async fn pick_text_file(app: tauri::AppHandle, kind: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let picker = app.dialog().file();
        let file = match kind.as_str() {
            "catalog" => picker
                .set_title("Katalog wiederherstellen")
                .add_filter("IT-Organizer-Katalog", &["json"])
                .blocking_pick_file(),
            "transfer" => picker
                .set_title("Einzelpaket importieren")
                .add_filter("IT-Organizer-Einzelpaket", &["json"])
                .blocking_pick_file(),
            "ssh" => picker
                .set_title("SSH-Konfiguration auswählen")
                .blocking_pick_file(),
            _ => return Err("Unbekannte Dateiaktion.".into()),
        };
        let Some(file) = file else {
            return Ok(None);
        };
        if !app.state::<Arc<master::Master>>().allowed() {
            return Err("APP_LOCKED".into());
        }
        let path = file
            .into_path()
            .map_err(|_| "Nur lokale Dateien werden unterstützt.")?;
        let text = catalog::read_limited(
            &path,
            if kind == "ssh" {
                500_000
            } else {
                catalog::MAX_CATALOG_BYTES
            },
        )?;
        if kind == "catalog" {
            catalog::metadata_only(&text).map(Some)
        } else if kind == "transfer" {
            validate_transfer(&text).map(Some)
        } else if text.contains("PRIVATE KEY-----") {
            Err(
                "Private Schlüssel werden nicht importiert. Bitte eine SSH-Konfiguration wählen."
                    .into(),
            )
        } else {
            Ok(Some(text))
        }
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn export_catalog(app: tauri::AppHandle, json: String) -> Result<bool, String> {
    let normalized = catalog::metadata_only(&json)?;
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Katalog exportieren (unverschlüsselt)")
            .set_file_name("it-organizer-pro-katalog.json")
            .add_filter("JSON-Katalog", &["json"])
            .blocking_save_file()
        else {
            return Ok(false);
        };
        if !app.state::<Arc<master::Master>>().allowed() {
            return Err("APP_LOCKED".into());
        }
        let path = file
            .into_path()
            .map_err(|_| "Nur lokale Dateien werden unterstützt.")?;
        catalog::write_atomic(&path, &normalized)?;
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn copy_text(app: tauri::AppHandle, text: String) -> Result<(), String> {
    if text.len() > 10000 {
        return Err("Der Text ist zu lang.".into());
    }
    app.clipboard()
        .write_text(text)
        .map_err(|_| "Die Zwischenablage ist nicht verfügbar.".into())
}

#[tauri::command]
fn agent_setup_status(broker:State<'_,Arc<agent::Broker>>,server_id:String)->Result<serde_json::Value,String>{broker.setup_status(&server_id)}
#[tauri::command]
async fn test_agent_setup(broker:State<'_,Arc<agent::Broker>>,grant_id:String)->Result<serde_json::Value,String>{let b=broker.inner().clone();tauri::async_runtime::spawn_blocking(move||b.test_setup(&grant_id)).await.map_err(|e|e.to_string())?}
#[tauri::command]
fn list_credentials(workspace:State<'_,Arc<workspace::Workspace>>)->Result<serde_json::Value,String>{credentials::list(&workspace)}
#[tauri::command]
fn save_credential(workspace:State<'_,Arc<workspace::Workspace>>,storage:State<'_,Storage>,entry:credentials::Entry)->Result<(),String>{let _guard=storage.write_lock.lock().map_err(|_|"Speichern blockiert")?;credentials::save(&workspace,entry)}
#[tauri::command]
fn delete_credential(workspace:State<'_,Arc<workspace::Workspace>>,storage:State<'_,Storage>,id:String)->Result<(),String>{let _guard=storage.write_lock.lock().map_err(|_|"Speichern blockiert")?;credentials::remove(&workspace,&id)}
#[tauri::command]
fn reveal_credential(workspace:State<'_,Arc<workspace::Workspace>>,id:String)->Result<String,String>{Ok(credentials::reveal(&workspace,&id)?.to_string())}
#[tauri::command]
fn copy_credential(app:tauri::AppHandle,workspace:State<'_,Arc<workspace::Workspace>>,clipboard:State<'_,credentials::Clipboard>,id:String)->Result<(),String>{let secret=credentials::reveal(&workspace,&id)?;clipboard.copy(&app,&secret)}

fn validate_transfer(text: &str) -> Result<String, String> {
    if text.len() as u64 > catalog::MAX_CATALOG_BYTES {
        return Err("Einzelpaket ist zu groß.".into());
    }
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|_| "Ungültige JSON-Datei")?;
    if value["format"] != "it-organizer-transfer"
        || value["version"] != 1
        || !["server", "key"].contains(&value["kind"].as_str().unwrap_or(""))
    {
        return Err("Keine unterstützte IT-Organizer-Einzeldatei.".into());
    }
    catalog::validate(&value["catalog"].to_string())?;
    Ok(text.into())
}
#[tauri::command]
async fn create_full_backup(app: tauri::AppHandle, passphrase: String) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let passphrase = zeroize::Zeroizing::new(passphrase);
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Verschlüsselte Komplettsicherung speichern")
            .set_file_name("it-organizer-pro.itbackup")
            .add_filter("Komplettsicherung", &["itbackup"])
            .blocking_save_file()
        else {
            return Ok(false);
        };
        let state = app.state::<Storage>();
        let _guard = state
            .write_lock
            .lock()
            .map_err(|_| "Datenspeicher blockiert")?;
        let bytes = app
            .state::<Arc<backup::Backups>>()
            .create(&app.state::<Arc<vault::Vault>>(), passphrase.to_string())?;
        let path = file.into_path().map_err(|_| "Nur lokale Dateien")?;
        vault::write_bytes_atomic(&path, &bytes)?;
        app.state::<Arc<backup::Backups>>().note_success(&path)?;
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn preview_full_backup(
    app: tauri::AppHandle,
    passphrase: String,
) -> Result<Option<serde_json::Value>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let ticket = app.state::<Arc<backup::Backups>>().generation_ticket();
        let passphrase = zeroize::Zeroizing::new(passphrase);
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Komplettsicherung öffnen")
            .add_filter("Komplettsicherung", &["itbackup", "age"])
            .blocking_pick_file()
        else {
            return Ok(None);
        };
        app.state::<Arc<backup::Backups>>().ensure_ticket(ticket)?;
        let path = file.into_path().map_err(|_| "Nur lokale Dateien")?;
        if fs::metadata(&path).map_err(|e| e.to_string())?.len() > 25_000_000 {
            return Err("Sicherung größer als 25 MB".into());
        }
        app.state::<Arc<backup::Backups>>()
            .preview_at(
                &workspace::read_bytes(&path, backup::MAX_BACKUP)?,
                passphrase.to_string(),
                false,
                ticket,
            )
            .map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn recovery_inventory(backups:State<'_,Arc<backup::Backups>>)->Result<serde_json::Value,String>{backups.inventory()}
#[tauri::command]
async fn preview_recovery(app:tauri::AppHandle,kind:String,id:String,passphrase:String)->Result<serde_json::Value,String>{
    tauri::async_runtime::spawn_blocking(move|| {
        let storage=app.state::<Storage>();let _guard=storage.write_lock.lock().map_err(|_|"Speichern blockiert")?;
        app.state::<Arc<backup::Backups>>().preview_local(&kind,&id,passphrase,&app.state::<Arc<vault::Vault>>())
    }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
async fn restore_full_backup(
    app: tauri::AppHandle,
    id: String,
    new_master: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Storage>();
        let _guard = state
            .write_lock
            .lock()
            .map_err(|_| "Datenspeicher blockiert")?;
        let broker = app.state::<Arc<agent::Broker>>();
        broker.lock();
        app.state::<Arc<vault::Vault>>().lock();
        let result = app
            .state::<Arc<master::Master>>()
            .replace(|| app.state::<Arc<backup::Backups>>().restore(&id, new_master));
        if result.is_err() {
            backup::recover_if_needed(state.path.parent().ok_or("Datenverzeichnis fehlt")?)?;
        }
        lock_all(&app, "restore");
        result
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn discard_full_backup(backups: State<'_, Arc<backup::Backups>>, id: String) {
    backups.discard(&id);
}

#[tauri::command]
fn vault_status(
    backups: State<'_, Arc<backup::Backups>>,
    vault: State<'_, Arc<vault::Vault>>,
    broker: State<'_, Arc<agent::Broker>>,
) -> Result<serde_json::Value, String> {
    backups.expire();
    let status = vault.status()?;
    if status["unlocked"] != true {
        broker.revoke_all();
    }
    Ok(status)
}
#[tauri::command]
async fn vault_unlock(
    broker: State<'_, Arc<agent::Broker>>,
    vault: State<'_, Arc<vault::Vault>>,
    passphrase: String,
    create: bool,
) -> Result<(), String> {
    broker.revoke_all();
    let v = vault.inner().clone();
    let _ = (passphrase, create);
    tauri::async_runtime::spawn_blocking(move || {
        if v.status()?["unlocked"] == true {
            Ok(())
        } else {
            Err("Bitte App mit der Master-Passphrase entsperren.".into())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn vault_lock(vault: State<'_, Arc<vault::Vault>>, broker: State<'_, Arc<agent::Broker>>) {
    broker.revoke_all();
    vault.lock();
}
#[tauri::command]
async fn import_ssh_key(
    app: tauri::AppHandle,
    state: State<'_, Storage>,
    vault: State<'_, Arc<vault::Vault>>,
    private: bool,
    passphrase: String,
    expected_key_id: Option<String>,
) -> Result<Option<serde_json::Value>, String> {
    let workspace = app.state::<Arc<workspace::Workspace>>().inner().clone();
    let _ = &state;
    let v = vault.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let password = zeroize::Zeroizing::new(passphrase);
        let Some(file) = app
            .dialog()
            .file()
            .set_title(if private {
                "Privaten OpenSSH-Schlüssel importieren"
            } else {
                "Öffentlichen SSH-Schlüssel importieren"
            })
            .blocking_pick_file()
        else {
            return Ok(None);
        };
        let file = file.into_path().map_err(|_| "Nur lokale Dateien")?;
        let text = zeroize::Zeroizing::new(catalog::read_limited(&file, 500000)?);
        let key = if private {
            Some(vault::parse_private(&text, &password)?)
        } else {
            None
        };
        let public = if let Some(key) = key.as_ref() {
            key.public_key().clone()
        } else {
            ssh_key::PublicKey::from_openssh(&text)
                .map_err(|_| "Keine gültige öffentliche OpenSSH-Schlüsseldatei")?
        };
        let mut result = vault::key_metadata(&public);
        let fp = result["fingerprint"].as_str().unwrap();
        let existing = if let Some(text) = workspace.read_catalog()? {
            let c: catalog::Catalog =
                serde_json::from_str(&catalog::validate(&text)?).map_err(|_| "Katalog ungültig")?;
            if let Some(expected) = expected_key_id.as_ref() {
                if !c
                    .keys
                    .iter()
                    .any(|k| &k.id == expected && k.fingerprint == fp)
                {
                    return Err(
                        "Die gewählte Datei gehört nicht zum erwarteten Fingerprint.".into(),
                    );
                }
            }
            c.keys
                .into_iter()
                .find(|k| k.fingerprint == fp)
                .map(|k| k.id)
        } else {
            None
        };
        let id = if let Some(id) = existing {
            id
        } else {
            let mut bytes = [0; 16];
            getrandom::fill(&mut bytes).map_err(|_| "Zufallsquelle fehlt")?;
            format!(
                "key-{}",
                bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
            )
        };
        if let Some(key) = key {
            v.store(&id, &key)?;
        }
        result["id"] = id.into();
        result["name"] = file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("SSH-Schlüssel")
            .into();
        result["privateStored"] = private.into();
        Ok(Some(result))
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn export_private_key(
    app: tauri::AppHandle,
    state: State<'_, Storage>,
    vault: State<'_, Arc<vault::Vault>>,
    key_id: String,
    passphrase: String,
) -> Result<bool, String> {
    let workspace = app.state::<Arc<workspace::Workspace>>().inner().clone();
    let _ = &state;
    let v = vault.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let c: catalog::Catalog =
            serde_json::from_str(&workspace.read_catalog()?.ok_or("Katalog fehlt")?)
                .map_err(|_| "Katalog ungültig")?;
        let key = c
            .keys
            .iter()
            .find(|k| k.id == key_id)
            .ok_or("Schlüssel fehlt")?;
        let password = zeroize::Zeroizing::new(passphrase);
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Privaten Schlüssel verschlüsselt exportieren")
            .set_file_name("id_export_openssh")
            .blocking_save_file()
        else {
            return Ok(false);
        };
        let encrypted = v.export_encrypted_key(&key.id, &key.fingerprint, password.to_string())?;
        if !app.state::<Arc<master::Master>>().allowed() {
            return Err("APP_LOCKED".into());
        }
        vault::write_bytes_atomic(
            &file.into_path().map_err(|_| "Nur lokale Dateien")?,
            encrypted.as_bytes(),
        )?;
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn export_text_file(
    app: tauri::AppHandle,
    text: String,
    kind: String,
) -> Result<bool, String> {
    match kind.as_str() {
        "transfer" => {
            validate_transfer(&text)?;
        }
        "public-key" => {
            ssh_key::PublicKey::from_openssh(&text)
                .map_err(|_| "Ungültiger öffentlicher Schlüssel")?;
        }
        _ => return Err("Unbekannter Exporttyp".into()),
    }
    tauri::async_runtime::spawn_blocking(move || {
        let picker = app.dialog().file().set_title("Eintrag exportieren");
        let picker = if kind == "public-key" {
            picker
                .set_file_name("id_export.pub")
                .add_filter("Öffentlicher SSH-Schlüssel", &["pub"])
        } else {
            picker
                .set_file_name("it-organizer-einzelpaket.json")
                .add_filter("IT-Organizer-Einzelpaket", &["json"])
        };
        let Some(file) = picker.blocking_save_file() else {
            return Ok(false);
        };
        if !app.state::<Arc<master::Master>>().allowed() {
            return Err("APP_LOCKED".into());
        }
        catalog::write_atomic(&file.into_path().map_err(|_| "Nur lokale Dateien")?, &text)?;
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn agent_state(broker: State<'_, Arc<agent::Broker>>) -> serde_json::Value {
    broker.state()
}
#[tauri::command]
fn create_agent_grant(
    broker: State<'_, Arc<agent::Broker>>,
    server_id: String,
    label: String,
    minutes: u64,
    scopes: Vec<String>,
) -> Result<serde_json::Value, String> {
    broker.create(
        server_id,
        label,
        minutes,
        scopes,
        std::env::current_exe().map_err(|e| e.to_string())?,
    )
}
#[tauri::command]
fn revoke_agent_grant(broker: State<'_, Arc<agent::Broker>>, id: String) {
    broker.revoke(&id);
}
#[tauri::command]
fn decide_agent_request(
    broker: State<'_, Arc<agent::Broker>>,
    id: String,
    allow: bool,
) -> Result<(), String> {
    broker.decide(&id, allow)
}
#[tauri::command]
async fn import_note_attachment(
    app: tauri::AppHandle,
    server_id: String,
    note_id: String,
) -> Result<Option<serde_json::Value>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Dokumentanhang auswählen (maximal 1 MiB)")
            .blocking_pick_file()
        else {
            return Ok(None);
        };
        attachments::import(
            &app.state::<Arc<workspace::Workspace>>(),
            &server_id,
            &note_id,
            &file.into_path().map_err(|_| "Nur lokale Dateien")?,
        )
        .map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn export_note_attachment(app: tauri::AppHandle, id: String) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Dokumentanhang speichern")
            .set_file_name("dokumentanhang")
            .blocking_save_file()
        else {
            return Ok(false);
        };
        if !app.state::<Arc<master::Master>>().allowed() {
            return Err("APP_LOCKED".into());
        }
        let (_, bytes) = attachments::get(&app.state::<Arc<workspace::Workspace>>(), &id)?;
        vault::write_bytes_atomic(&file.into_path().map_err(|_| "Nur lokale Dateien")?, &bytes)?;
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn delete_note_attachment(
    workspace: State<'_, Arc<workspace::Workspace>>,
    id: String,
) -> Result<(), String> {
    attachments::remove(&workspace, &id)
}
#[tauri::command]
async fn generate_private_key(
    app: tauri::AppHandle,
    key_id: String,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if key_id.is_empty()
            || key_id.len() > 100
            || !key_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        {
            return Err("Ungültige Schlüsselkennung".into());
        }
        let v = app.state::<Arc<vault::Vault>>();
        if v.status()?["keyIds"]
            .as_array()
            .is_some_and(|a| a.iter().any(|id| id == &key_id))
        {
            return Err("Schlüsselkennung bereits vorhanden".into());
        }
        let key = ssh_key::PrivateKey::random(
            &mut ssh_key::rand_core::OsRng,
            ssh_key::Algorithm::Ed25519,
        )
        .map_err(|_| "Schlüssel konnte nicht erzeugt werden")?;
        v.store(&key_id, &key)?;
        let mut result = vault::key_metadata(key.public_key());
        result["id"] = key_id.into();
        result["name"] = "Neuer Ed25519-Schlüssel".into();
        Ok(result)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn delete_private_key(app: tauri::AppHandle, key_id: String) -> Result<(), String> {
    let w = app.state::<Arc<workspace::Workspace>>();
    let c: catalog::Catalog = serde_json::from_str(&w.read_catalog()?.ok_or("Katalog fehlt")?)
        .map_err(|_| "Katalog ungültig")?;
    if c.servers
        .iter()
        .any(|s| s.key_id == key_id || s.repositories.iter().any(|r| r.key_id == key_id))
    {
        return Err("Schlüssel ist noch einem Server oder Git-Repository zugeordnet.".into());
    }
    app.state::<Arc<vault::Vault>>().remove(&key_id)
}
#[tauri::command]
fn backup_status(backups: State<'_, Arc<backup::Backups>>) -> Result<serde_json::Value, String> {
    backups.status()
}
#[tauri::command]
async fn verify_full_backup(
    app: tauri::AppHandle,
    passphrase: String,
) -> Result<Option<serde_json::Value>, String> {
    let result = preview_full_backup(app.clone(), passphrase).await?;
    if let Some(value) = &result {
        if let Some(id) = value["id"].as_str() {
            app.state::<Arc<backup::Backups>>().discard(id);
        }
    }
    Ok(result)
}
#[tauri::command]
async fn set_backup_schedule(
    app: tauri::AppHandle,
    enabled: bool,
    interval_hours: u64,
    retention: u64,
    passphrase: String,
) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let password = zeroize::Zeroizing::new(passphrase);
        let directory = if enabled {
            let Some(file) = app
                .dialog()
                .file()
                .set_title("Ordner für automatische verschlüsselte Sicherungen")
                .blocking_pick_folder()
            else {
                return Ok(false);
            };
            Some(file.into_path().map_err(|_| "Nur lokale Ordner")?)
        } else {
            None
        };
        app.state::<Arc<backup::Backups>>().configure(
            enabled,
            interval_hours,
            retention,
            directory,
            password.to_string(),
        )?;
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn export_server_package(
    app: tauri::AppHandle,
    server_id: String,
    include_private_keys: bool,
    passphrase: String,
) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let password = zeroize::Zeroizing::new(passphrase);
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Verschlüsseltes Serverpaket exportieren")
            .set_file_name("server.itserver")
            .add_filter("Verschlüsseltes Serverpaket", &["itserver"])
            .blocking_save_file()
        else {
            return Ok(false);
        };
        let bytes = app.state::<Arc<backup::Backups>>().create_package(
            &app.state::<Arc<vault::Vault>>(),
            &server_id,
            include_private_keys,
            password.to_string(),
        )?;
        vault::write_bytes_atomic(&file.into_path().map_err(|_| "Nur lokale Dateien")?, &bytes)?;
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn preview_server_package(
    app: tauri::AppHandle,
    passphrase: String,
) -> Result<Option<serde_json::Value>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let ticket = app.state::<Arc<backup::Backups>>().generation_ticket();
        let password = zeroize::Zeroizing::new(passphrase);
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Verschlüsseltes Serverpaket öffnen")
            .add_filter("Verschlüsseltes Serverpaket", &["itserver"])
            .blocking_pick_file()
        else {
            return Ok(None);
        };
        app.state::<Arc<backup::Backups>>().ensure_ticket(ticket)?;
        let bytes = workspace::read_bytes(
            &file.into_path().map_err(|_| "Nur lokale Dateien")?,
            backup::MAX_BACKUP,
        )?;
        app.state::<Arc<backup::Backups>>()
            .preview_at(&bytes, password.to_string(), true, ticket)
            .map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn import_server_package(
    app: tauri::AppHandle,
    id: String,
    replace: bool,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let storage=app.state::<Storage>();let _guard=storage.write_lock.lock().map_err(|_|"Import blockiert")?;
        // Replacements can change or restore a previously archived target. Never revive old grants.
        app.state::<Arc<agent::Broker>>().import_catalog(||app.state::<Arc<backup::Backups>>().import_package(&id,replace,&app.state::<Arc<vault::Vault>>()))
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn connection_scan(
    broker: State<'_, Arc<agent::Broker>>,
    server_id: String,
) -> Result<serde_json::Value, String> {
    let b = broker.inner().clone();
    tauri::async_runtime::spawn_blocking(move || b.scan_host(&server_id))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
fn connection_trust(
    broker: State<'_, Arc<agent::Broker>>,
    scan_id: String,
    fingerprint: String,
) -> Result<serde_json::Value, String> {
    broker.confirm_host(&scan_id, &fingerprint)
}
#[tauri::command]
async fn connection_test(
    broker: State<'_, Arc<agent::Broker>>,
    server_id: String,
) -> Result<serde_json::Value, String> {
    let b = broker.inner().clone();
    tauri::async_runtime::spawn_blocking(move || b.test_connection(&server_id))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
fn agent_revoke_all(broker: State<'_, Arc<agent::Broker>>) {
    broker.revoke_all();
}
#[tauri::command]
async fn agent_export_audit(
    app: tauri::AppHandle,
    server_id: Option<String>,
) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Zugriffsprotokoll exportieren (unverschlüsselt)")
            .set_file_name("it-organizer-zugriffsprotokoll.json")
            .add_filter("JSON-Protokoll", &["json"])
            .blocking_save_file()
        else {
            return Ok(false);
        };
        if !app.state::<Arc<master::Master>>().allowed() {
            return Err("APP_LOCKED".into());
        }
        let value = app
            .state::<Arc<agent::Broker>>()
            .audit_export(server_id.as_deref())?;
        catalog::write_atomic(
            &file.into_path().map_err(|_| "Nur lokale Dateien")?,
            &serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?,
        )?;
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[cfg(feature = "smoke-test")]
#[tauri::command]
async fn smoke_verify_update(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_updater::UpdaterExt;
    if std::env::var_os("IT_ORGANIZER_SMOKE_REPORT").is_none() {
        return Err("Nur Testmodus".into());
    }
    let update = app
        .updater_builder()
        .target("linux-x86_64-portable")
        .timeout(std::time::Duration::from_secs(30))
        .version_comparator(|_, _| true)
        .build()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Release fehlt")?;
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    if !bytes.starts_with(b"\x7fELF") {
        return Err("Release ist keine native App".into());
    }
    let mut tampered = bytes.clone();
    tampered[100] ^= 1;
    if update.verify(&tampered).is_ok() {
        return Err("Manipulierte Datei akzeptiert".into());
    }
    let mut wrong_version = update.clone();
    wrong_version.version = "9999.0.0".into();
    if wrong_version.verify(&bytes).is_ok() {
        return Err("Manipulierte Versionsnummer akzeptiert".into());
    }
    Ok(())
}
#[cfg(feature = "smoke-test")]
#[tauri::command]
async fn smoke_backup_preview(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    if std::env::var_os("IT_ORGANIZER_SMOKE_REPORT").is_none() {
        return Err("Nur Testmodus".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let service = app.state::<Arc<backup::Backups>>();
        let bytes = service.create(
            &app.state::<Arc<vault::Vault>>(),
            "smoke-backup-passphrase".into(),
        )?;
        service.preview(&bytes, "smoke-backup-passphrase".into())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[cfg(feature = "smoke-test")]
#[tauri::command]
fn smoke_seed_private(
    workspace: State<'_, Arc<workspace::Workspace>>,
    vault: State<'_, Arc<vault::Vault>>,
) -> Result<(), String> {
    if std::env::var_os("IT_ORGANIZER_SMOKE_REPORT").is_none() {
        return Err("Nur im isolierten Testlauf verfügbar".into());
    }
    let key =
        ssh_key::PrivateKey::random(&mut ssh_key::rand_core::OsRng, ssh_key::Algorithm::Ed25519)
            .map_err(|e| e.to_string())?;
    let mut value: serde_json::Value =
        serde_json::from_str(&workspace.read_catalog()?.ok_or("Katalog fehlt")?)
            .map_err(|e| e.to_string())?;
    let id = value["keys"][0]["id"]
        .as_str()
        .ok_or("Testschlüssel fehlt")?
        .to_string();
    let meta = vault::key_metadata(key.public_key());
    value["keys"][0]["fingerprint"] = meta["fingerprint"].clone();
    value["keys"][0]["publicKey"] = meta["publicKey"].clone();
    vault.store(&id, &key)?;
    workspace.save_catalog(&value.to_string())
}
#[cfg(feature = "smoke-test")]
#[tauri::command]
async fn smoke_mcp_call(
    broker: State<'_, Arc<agent::Broker>>,
    grant_id: String,
    tool: String,
    arguments: serde_json::Value,
) -> Result<serde_json::Value, String> {
    if std::env::var_os("IT_ORGANIZER_SMOKE_REPORT").is_none() {
        return Err("Nur im isolierten Testlauf verfügbar".into());
    }
    let profile = broker.smoke_profile(&grant_id)?;
    tauri::async_runtime::spawn_blocking(move||{
  use std::{process::{Command,Stdio},io::Write};
  let content:serde_json::Value=serde_json::from_str(&catalog::read_limited(&profile,8192)?).map_err(|e|e.to_string())?;
  let mut child=Command::new(std::env::current_exe().map_err(|e|e.to_string())?).args(["--mcp","--grant-file"]).arg(profile).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e|e.to_string())?;
  let mut input=child.stdin.take().ok_or("MCP-Eingabe fehlt")?;
  for request in [serde_json::json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"native-test","version":"1"}}}),serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),serde_json::json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":tool,"arguments":arguments}})]{writeln!(input,"{request}").map_err(|e|e.to_string())?;}drop(input);
  let output=child.wait_with_output().map_err(|e|e.to_string())?;let text=String::from_utf8_lossy(&output.stdout);
  let responses=text.lines().map(serde_json::from_str::<serde_json::Value>).collect::<Result<Vec<_>,_>>().map_err(|_|"MCP schrieb Nicht-JSON auf stdout")?;
  Ok(serde_json::json!({"exitCode":output.status.code(),"responses":responses,"tokenLeaked":text.contains(content["token"].as_str().unwrap_or("MISSING")),"privateLeaked":text.contains("BEGIN OPENSSH PRIVATE KEY")}))
 }).await.map_err(|e|e.to_string())?
}
#[cfg(feature = "smoke-test")]
#[tauri::command]
fn smoke_seed_catalog(workspace: State<'_, Arc<workspace::Workspace>>) -> Result<(), String> {
    if std::env::var_os("IT_ORGANIZER_SMOKE_REPORT").is_none() {
        return Err("Nur im isolierten Testlauf verfügbar".into());
    }
    workspace.save_catalog(include_str!("../tests/catalog-fixture.json"))
}
#[cfg(feature = "smoke-test")]
#[tauri::command]
fn smoke_report(app: tauri::AppHandle, report: serde_json::Value) -> Result<(), String> {
    let path = std::env::var("IT_ORGANIZER_SMOKE_REPORT").map_err(|e| e.to_string())?;
    fs::write(
        path,
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    app.exit(if report["ok"] == true { 0 } else { 1 });
    Ok(())
}
#[cfg(feature = "smoke-test")]
#[tauri::command]
fn smoke_window_size(
    app: tauri::AppHandle,
    width: u32,
    height: u32,
    pixel_ratio: f64,
) -> Result<(), String> {
    if std::env::var_os("IT_ORGANIZER_SMOKE_REPORT").is_none() {
        return Err("Nur Testmodus".into());
    }
    let window = app.get_webview_window("main").ok_or("Fenster fehlt")?;
    if width == 1 {
        return window.unmaximize().map_err(|e| e.to_string());
    }
    if width == 0 {
        return window.maximize().map_err(|e| e.to_string());
    }
    if !(780..=2560).contains(&width) || !(600..=1400).contains(&height) {
        return Err("Ungültige Testgröße".into());
    }
    if !(1.0..=4.0).contains(&pixel_ratio) {
        return Err("Ungültige Pixelskalierung".into());
    }
    window
        .set_min_size(Some(tauri::PhysicalSize::new(
            (780.0 * pixel_ratio) as u32,
            (600.0 * pixel_ratio) as u32,
        )))
        .map_err(|e| e.to_string())?;
    window
        .set_size(tauri::PhysicalSize::new(
            (width as f64 * pixel_ratio).round() as u32,
            (height as f64 * pixel_ratio).round() as u32,
        ))
        .map_err(|e| e.to_string())
}
#[cfg(all(feature = "smoke-test", target_os = "linux"))]
#[tauri::command]
async fn smoke_capture(app: tauri::AppHandle, name: String) -> Result<(), String> {
    use webkit2gtk::WebViewExt;
    if ![
        "empty-light", "empty-dark", "setup-light", "overview-light", "new-server-light",
        "credentials",
        "maintenance",
        "recovery",
        "fleet",
        "overview",
        "overview-wide",
        "overview-compact",
        "settings",
        "keys",
        "server-keys",
        "access",
        "knowledge",
        "git",
        "agent",
        "approval",
        "backup",
    ]
    .contains(&name.as_str())
    {
        return Err("Unbekannte Testansicht".into());
    }
    let report =
        PathBuf::from(std::env::var("IT_ORGANIZER_SMOKE_REPORT").map_err(|e| e.to_string())?);
    let path = report.with_file_name(format!("native-{name}.png"));
    let (send, receive) = std::sync::mpsc::channel();
    app.get_webview_window("main")
        .ok_or("App-Fenster fehlt")?
        .with_webview(move |handle| {
            handle.inner().snapshot(
                webkit2gtk::SnapshotRegion::Visible,
                webkit2gtk::SnapshotOptions::NONE,
                None::<&webkit2gtk::gio::Cancellable>,
                move |result| {
                    let result = result.map_err(|e| e.to_string()).and_then(|surface| {
                        let mut file = fs::File::create(path).map_err(|e| e.to_string())?;
                        surface.write_to_png(&mut file).map_err(|e| e.to_string())
                    });
                    let _ = send.send(result);
                },
            );
        })
        .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        receive
            .recv_timeout(std::time::Duration::from_secs(10))
            .map_err(|e| e.to_string())?
    })
    .await
    .map_err(|e| e.to_string())?
}
fn main() {
    #[cfg(not(target_os = "linux"))]
    if std::env::args().nth(1).as_deref() == Some("--mcp") {
        eprintln!("{}", platform::SSH_UNAVAILABLE);
        std::process::exit(1);
    }
    #[cfg(target_os = "linux")]
    {
        let args = std::env::args().collect::<Vec<_>>();
        if args.get(1).map(String::as_str) == Some("--mcp") {
            let result = if args.get(2).map(String::as_str) == Some("--grant-file") {
                args.get(3)
                    .map(PathBuf::from)
                    .ok_or("Freigabedatei fehlt".to_string())
                    .and_then(agent::run_mcp)
            } else {
                Err("Aufruf: --mcp --grant-file <Datei>".into())
            };
            if let Err(error) = result {
                eprintln!("IT-Organizer MCP: {error}");
                std::process::exit(1);
            }
            return;
        }
    }
    // WebKitGTK DMA-BUF fails with this machine's NVIDIA driver. Keep the
    // workaround specific to that driver and respect an explicit override.
    #[cfg(target_os = "linux")]
    if std::path::Path::new("/sys/module/nvidia").exists()
        && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
    {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    let mut builder = tauri::Builder::default().manage(credentials::Clipboard::default());
    if std::env::var_os("IT_ORGANIZER_SMOKE_REPORT").is_none() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    }
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Updates::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            #[cfg(feature = "smoke-test")]
            let temporary = if std::env::var_os("IT_ORGANIZER_SMOKE_REPORT").is_some() {
                Some(tempfile::tempdir()?)
            } else {
                None
            };
            #[cfg(feature = "smoke-test")]
            let dir = temporary
                .as_ref()
                .map(|t| t.path().to_path_buf())
                .unwrap_or(app.path().app_data_dir()?);
            #[cfg(not(feature = "smoke-test"))]
            let dir = app.path().app_data_dir()?;
            fs::create_dir_all(&dir)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
            }
            backup::recover_if_needed(&dir).map_err(std::io::Error::other)?;
            let workspace = Arc::new(workspace::Workspace::new(dir.clone()));
            app.manage(workspace.clone());
            app.manage(Arc::new(backup::Backups::new(
                dir.clone(),
                workspace.clone(),
            )));
            app.manage(Storage {
                path: dir.join("catalog.age"),
                write_lock: Mutex::new(()),
                #[cfg(feature = "smoke-test")]
                _temp: temporary,
            });
            let vault = Arc::new(vault::Vault::new(dir.join("vault.age")));
            let handle = app.handle().clone();
            let broker = Arc::new(agent::Broker::new(
                workspace.clone(),
                vault.clone(),
                dir.clone(),
                Arc::new(move || {
                    let _ = handle.emit("agent-state-changed", ());
                }),
            ));
            #[cfg(target_os = "linux")]
            broker.start().map_err(std::io::Error::other)?;
            app.manage(Arc::new(master::Master::new(
                dir.join("master.age"),
                workspace.clone(),
            )));
            app.manage(vault);
            app.manage(broker);
            system_lock::start(app.handle().clone());
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut ticks = 0u64;
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    let w = handle.state::<Arc<workspace::Workspace>>();
                    handle.state::<Arc<backup::Backups>>().expire();
                    w.expire_draft_gate();
                    handle.state::<credentials::Clipboard>().clear(&handle,false);
                    if w.has_session() && !w.is_unlocked() {
                        lock_all(&handle, "inactivity");
                    }
                    ticks += 1;
                    if ticks % 60 == 0 && w.is_unlocked() {
                        let h = handle.clone();
                        std::thread::spawn(move || {
                            let _ = h
                                .state::<Arc<backup::Backups>>()
                                .scheduled(&h.state::<Arc<vault::Vault>>());
                        });
                    }
                }
            });
            Ok(())
        })
        .on_page_load(|webview, payload| {
            #[cfg(feature = "smoke-test")]
            if payload.event() == tauri::webview::PageLoadEvent::Finished
                && std::env::var_os("IT_ORGANIZER_SMOKE_REPORT").is_some()
            {
                let _ = webview.eval(include_str!("../../tests/native-smoke.js"));
            }
            #[cfg(not(feature = "smoke-test"))]
            let _ = (webview, payload);
        });
    #[cfg(feature = "smoke-test")]
    let builder = builder.invoke_handler(guarded_handler(tauri::generate_handler![
        agent_setup_status,test_agent_setup,recovery_inventory,preview_recovery,list_credentials,save_credential,delete_credential,reveal_credential,copy_credential,
        master_status,
        master_unlock,
        master_lock,
        master_activity,
        change_master_passphrase,
        set_security_preferences,
        import_note_attachment,
        export_note_attachment,
        delete_note_attachment,
        generate_private_key,
        delete_private_key,
        backup_status,
        verify_full_backup,
        set_backup_schedule,
        export_server_package,
        preview_server_package,
        import_server_package,
        connection_scan,
        connection_trust,
        connection_test,
        agent_revoke_all,
        agent_export_audit,
        updates::app_update_status,
        updates::cancel_app_update,
        app_info,
        updates::check_app_update,
        updates::install_app_update,
        catalog_session,
        stage_catalog_draft,
        load_catalog,
        save_catalog,
        pick_text_file,
        export_catalog,
        copy_text,
        create_full_backup,
        preview_full_backup,
        restore_full_backup,
        discard_full_backup,
        vault_status,
        vault_unlock,
        vault_lock,
        import_ssh_key,
        export_private_key,
        export_text_file,
        agent_state,
        create_agent_grant,
        revoke_agent_grant,
        decide_agent_request,
        smoke_report,
        smoke_seed_catalog,
        smoke_verify_update,
        smoke_seed_private,
        smoke_backup_preview,
        smoke_mcp_call,
        smoke_capture,
        smoke_window_size
    ]));
    #[cfg(not(feature = "smoke-test"))]
    let builder = builder.invoke_handler(guarded_handler(tauri::generate_handler![
        agent_setup_status,test_agent_setup,recovery_inventory,preview_recovery,list_credentials,save_credential,delete_credential,reveal_credential,copy_credential,
        master_status,
        master_unlock,
        master_lock,
        master_activity,
        change_master_passphrase,
        set_security_preferences,
        import_note_attachment,
        export_note_attachment,
        delete_note_attachment,
        generate_private_key,
        delete_private_key,
        backup_status,
        verify_full_backup,
        set_backup_schedule,
        export_server_package,
        preview_server_package,
        import_server_package,
        connection_scan,
        connection_trust,
        connection_test,
        agent_revoke_all,
        agent_export_audit,
        updates::app_update_status,
        updates::cancel_app_update,
        app_info,
        updates::check_app_update,
        updates::install_app_update,
        catalog_session,
        stage_catalog_draft,
        load_catalog,
        save_catalog,
        pick_text_file,
        export_catalog,
        copy_text,
        create_full_backup,
        preview_full_backup,
        restore_full_backup,
        discard_full_backup,
        vault_status,
        vault_unlock,
        vault_lock,
        import_ssh_key,
        export_private_key,
        export_text_file,
        agent_state,
        create_agent_grant,
        revoke_agent_grant,
        decide_agent_request,
    ]));
    builder
        .run(tauri::generate_context!())
        .expect("IT-Organizer Pro konnte nicht gestartet werden");
}
