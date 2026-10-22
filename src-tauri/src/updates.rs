use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use tauri::{Emitter, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

const MANIFEST_URL: &str = "https://stickelbroeck.com/updates/it-organizer-pro/latest.json";
const MAX_MANIFEST_BYTES: usize = 256 * 1024;
const MAX_PACKAGE_BYTES: usize = 256 * 1024 * 1024;

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    phase: &'static str,
    downloaded: usize,
    total: Option<u64>,
    error: Option<String>,
    cancellable: bool,
}
impl Default for Progress {
    fn default() -> Self {
        Self {
            phase: "idle",
            downloaded: 0,
            total: None,
            error: None,
            cancellable: false,
        }
    }
}
#[derive(Default)]
pub struct Updates {
    pending: Mutex<Option<Update>>,
    busy: AtomicBool,
    cancelled: AtomicBool,
    progress: Mutex<Progress>,
}
impl Updates {
    fn status(&self, app: &tauri::AppHandle, progress: Progress) {
        if let Ok(mut current) = self.progress.lock() {
            *current = progress.clone();
        }
        let _ = app.emit("app-update-progress", &progress);
    }
    fn phase(&self, app: &tauri::AppHandle, phase: &'static str, cancellable: bool) {
        let mut current = self.progress.lock().map(|p| p.clone()).unwrap_or_default();
        current.phase = phase;
        current.cancellable = cancellable;
        current.error = None;
        self.status(app, current);
    }
    fn failure(&self, app: &tauri::AppHandle, error: &str) {
        let mut current = self.progress.lock().map(|p| p.clone()).unwrap_or_default();
        current.phase = if self.cancelled.load(Ordering::SeqCst) {
            "cancelled"
        } else {
            "error"
        };
        current.cancellable = false;
        current.error = Some(error.to_owned());
        self.status(app, current);
    }
    fn start(&self) -> Result<Busy<'_>, String> {
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err("Eine Update-Aktion läuft bereits.".into());
        }
        self.cancelled.store(false, Ordering::SeqCst);
        Ok(Busy(&self.busy))
    }
    fn ensure_active(&self, app: &tauri::AppHandle) -> Result<(), String> {
        if self.cancelled.load(Ordering::SeqCst) {
            return Err("Update abgebrochen.".into());
        }
        if app
            .state::<std::sync::Arc<crate::workspace::Workspace>>()
            .has_pending()
        {
            return Err("Ungespeicherte Änderungen zuerst erfolgreich speichern.".into());
        }
        if !app
            .state::<std::sync::Arc<crate::master::Master>>()
            .allowed()
        {
            return Err("APP_LOCKED".into());
        }
        Ok(())
    }
}
struct Busy<'a>(&'a AtomicBool);
impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
fn trusted_url(url: &url::Url) -> bool {
    url.scheme() == "https"
        && url.host_str() == Some("stickelbroeck.com")
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && url.path().starts_with("/downloads/it-organizer-pro/")
        && !url.path().contains('%')
}
fn client(seconds: u64) -> Result<reqwest::Client, String> {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    reqwest::Client::builder()
        .user_agent(concat!("IT-Organizer-Pro/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        // A same-origin URL may redirect elsewhere. Reject redirects entirely;
        // our static release feed never needs them.
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(std::time::Duration::from_secs(10))
        .read_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(seconds))
        .build()
        .map_err(|e| e.to_string())
}
fn check_length(length: Option<u64>, limit: usize) -> Result<(), String> {
    if length.is_some_and(|n| n > limit as u64) {
        return Err(format!(
            "Update-Datei überschreitet das Größenlimit von {} MiB.",
            limit as f64 / 1_048_576.0
        ));
    }
    Ok(())
}
fn append_bounded(buffer: &mut Vec<u8>, chunk: &[u8], limit: usize) -> Result<(), String> {
    if chunk.len() > limit.saturating_sub(buffer.len()) {
        return Err("Update-Datei überschreitet das Größenlimit.".into());
    }
    buffer
        .try_reserve(chunk.len())
        .map_err(|_| "Nicht genügend Arbeitsspeicher für das Update.")?;
    buffer.extend_from_slice(chunk);
    Ok(())
}
async fn fetch(
    app: &tauri::AppHandle,
    state: &Updates,
    url: url::Url,
    limit: usize,
    phase: &'static str,
) -> Result<Vec<u8>, String> {
    state.ensure_active(app)?;
    let request = client(if phase == "checking" { 30 } else { 180 })?.get(url.clone());
    let future = request.send();
    tokio::pin!(future);
    let mut response = loop {
        tokio::select! {
            result = &mut future => break result.map_err(|e| format!("Update-Verbindung fehlgeschlagen: {e}"))?,
            _ = tokio::time::sleep(std::time::Duration::from_millis(100)) => state.ensure_active(app)?,
        }
    };
    // Do not let any error/redirect page be interpreted as a release manifest.
    if !response.status().is_success() || response.url() != &url {
        return Err(format!(
            "Update-Server antwortet mit HTTP {}.",
            response.status().as_u16()
        ));
    }
    let total = response.content_length();
    check_length(total, limit)?;
    let mut bytes = Vec::new();
    let mut last_event = std::time::Instant::now();
    loop {
        state.ensure_active(app)?;
        let future = response.chunk();
        tokio::pin!(future);
        let chunk = loop {
            tokio::select! {
                result = &mut future => break result.map_err(|e| format!("Update-Download fehlgeschlagen: {e}"))?,
                _ = tokio::time::sleep(std::time::Duration::from_millis(100)) => state.ensure_active(app)?,
            }
        };
        let Some(chunk) = chunk else {
            break;
        };
        append_bounded(&mut bytes, &chunk, limit)?;
        if last_event.elapsed() >= std::time::Duration::from_millis(100) {
            state.status(
                app,
                Progress {
                    phase,
                    downloaded: bytes.len(),
                    total,
                    error: None,
                    cancellable: true,
                },
            );
            last_event = std::time::Instant::now();
        }
    }
    if total.is_some_and(|n| n != bytes.len() as u64) {
        return Err("Update-Download ist unvollständig.".into());
    }
    state.status(
        app,
        Progress {
            phase,
            downloaded: bytes.len(),
            total,
            error: None,
            cancellable: true,
        },
    );
    Ok(bytes)
}
#[cfg(target_os = "linux")]
fn portable() -> bool {
    !matches!(
        tauri::utils::platform::bundle_type(),
        Some(tauri::utils::config::BundleType::Rpm)
    )
}
#[tauri::command]
pub fn app_update_status(state: State<'_, Updates>) -> serde_json::Value {
    state
        .progress
        .lock()
        .ok()
        .and_then(|p| serde_json::to_value(&*p).ok())
        .unwrap_or(serde_json::Value::Null)
}
#[tauri::command]
pub fn cancel_app_update(state: State<'_, Updates>) -> Result<(), String> {
    let cancellable = state
        .progress
        .lock()
        .map(|p| p.cancellable)
        .unwrap_or(false);
    if state.busy.load(Ordering::SeqCst) && cancellable {
        state.cancelled.store(true, Ordering::SeqCst);
        Ok(())
    } else {
        Err("In dieser Phase kann das Update nicht abgebrochen werden.".into())
    }
}
#[tauri::command]
pub async fn check_app_update(
    app: tauri::AppHandle,
    state: State<'_, Updates>,
) -> Result<serde_json::Value, String> {
    crate::platform::require_updates()?;
    let _busy = state.start()?;
    // A failed new check must not leave an older, apparently current selection installable.
    *state
        .pending
        .lock()
        .map_err(|_| "Update-Speicher blockiert")? = None;
    state.status(
        &app,
        Progress {
            phase: "checking",
            cancellable: true,
            ..Default::default()
        },
    );
    let result: Result<serde_json::Value, String> = async {
        let bytes = fetch(&app, &state, MANIFEST_URL.parse().unwrap(), MAX_MANIFEST_BYTES, "checking").await?;
        let manifest = serde_json::from_slice(&bytes).map_err(|_| "Update-Manifest ist ungültig.")?;
        let mut builder = app.updater_builder();
        #[cfg(target_os = "linux")]
        if portable() { builder = builder.target(format!("linux-{}-portable", std::env::consts::ARCH)); }
        // restore_update additionally requires the signature to bind the announced version.
        let update = builder.build().map_err(|e| e.to_string())?.restore_update(manifest).map_err(|e| format!("Update-Manifest ist ungültig: {e}"))?;
        if update.as_ref().is_some_and(|u| !trusted_url(&u.download_url)) {
            return Err("Unerwartete Update-Quelle.".into());
        }
        state.ensure_active(&app)?;
        let result = match &update {
            Some(u) => serde_json::json!({"available":true,"current":u.current_version,"version":u.version,"notes":u.body}),
            None => serde_json::json!({"available":false,"current":app.package_info().version.to_string()}),
        };
        state.phase(&app, if update.is_some() { "available" } else { "current" }, false);
        *state.pending.lock().map_err(|_| "Update-Speicher blockiert")? = update;
        Ok(result)
    }.await;
    if let Err(e) = &result {
        state.failure(&app, e);
    }
    result
}
#[tauri::command]
pub async fn install_app_update(
    app: tauri::AppHandle,
    state: State<'_, Updates>,
    version: String,
) -> Result<(), String> {
    crate::platform::require_updates()?;
    let _busy = state.start()?;
    let result: Result<(), String> = async {
        state.ensure_active(&app)?;
        let update = state
            .pending
            .lock()
            .map_err(|_| "Update-Speicher blockiert")?
            .clone()
            .ok_or("Zuerst nach Updates suchen.")?;
        if update.version != version || !trusted_url(&update.download_url) {
            return Err("Die Update-Auswahl ist nicht mehr gültig.".into());
        }
        state.status(
            &app,
            Progress {
                phase: "downloading",
                cancellable: true,
                ..Default::default()
            },
        );
        let bytes = fetch(
            &app,
            &state,
            update.download_url.clone(),
            MAX_PACKAGE_BYTES,
            "downloading",
        )
        .await?;
        state.phase(&app, "verifying", true);
        // Both portable and package installation are behind authenticated bytes and version.
        update
            .verify(&bytes)
            .map_err(|e| format!("Signaturprüfung fehlgeschlagen: {e}"))?;
        state.ensure_active(&app)?;
        state.phase(&app, "installing", false);
        let installation_app = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if !installation_app
                .state::<std::sync::Arc<crate::master::Master>>()
                .allowed()
            {
                return Err("APP_LOCKED".to_owned());
            }
            #[cfg(target_os = "linux")]
            if portable() {
                return replace_portable(
                    &std::env::current_exe().map_err(|e| e.to_string())?,
                    &bytes,
                );
            }
            update
                .install(bytes)
                .map_err(|e| format!("Installation fehlgeschlagen: {e}"))
        })
        .await
        .map_err(|e| e.to_string())??;
        crate::lock_all(&app, "update");
        app.restart();
    }
    .await;
    if let Err(e) = &result {
        state.failure(&app, e);
    }
    result
}
#[cfg(target_os = "linux")]
fn replace_portable(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    use std::{io::Write, os::unix::fs::PermissionsExt};
    if !bytes.starts_with(b"\x7fELF") {
        return Err("Ungültiges Desktop-Update.".into());
    }
    let parent = path.parent().ok_or("App-Verzeichnis fehlt")?;
    let mut staged = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("App-Verzeichnis ist nicht beschreibbar: {e}"))?;
    staged.write_all(bytes).map_err(|e| e.to_string())?;
    staged
        .as_file()
        .set_permissions(std::fs::Permissions::from_mode(0o755))
        .map_err(|e| e.to_string())?;
    staged.as_file().sync_all().map_err(|e| e.to_string())?;
    staged.persist(path).map_err(|e| e.to_string())?;
    std::fs::File::open(parent)
        .and_then(|f| f.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_external_or_plaintext_sources() {
        for value in [
            "http://stickelbroeck.com/downloads/it-organizer-pro/a",
            "https://other.test/downloads/it-organizer-pro/a",
            "https://stickelbroeck.com/other/a",
            "https://stickelbroeck.com:8443/downloads/it-organizer-pro/a",
            "https://evil@stickelbroeck.com/downloads/it-organizer-pro/a",
            "https://stickelbroeck.com/downloads/it-organizer-pro/a?redirect=https://evil.test",
            "https://stickelbroeck.com/downloads/it-organizer-pro/a#x",
            "https://stickelbroeck.com/downloads/it-organizer-pro/%2f..%2fapp",
        ] {
            assert!(!trusted_url(&value.parse().unwrap()), "{value}");
        }
        assert!(trusted_url(
            &"https://stickelbroeck.com/downloads/it-organizer-pro/0.4.0/linux/app"
                .parse()
                .unwrap()
        ));
    }
    #[test]
    fn bounds_announced_and_chunked_response_sizes() {
        assert!(check_length(Some(1025), 1024).is_err());
        assert!(check_length(None, 1024).is_ok());
        let mut buffer = vec![1, 2];
        append_bounded(&mut buffer, &[3, 4], 4).unwrap();
        assert!(append_bounded(&mut buffer, &[5], 4).is_err());
        assert_eq!(buffer, [1, 2, 3, 4]);
    }
    #[test]
    fn operation_is_exclusive_and_resets_cancellation() {
        let state = Updates::default();
        let busy = state.start().unwrap();
        assert!(state.start().is_err());
        state.cancelled.store(true, Ordering::SeqCst);
        drop(busy);
        let _busy = state.start().unwrap();
        assert!(!state.cancelled.load(Ordering::SeqCst));
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn portable_replacement_is_atomic_and_rejects_non_executables() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app");
        std::fs::write(&path, b"old").unwrap();
        assert!(replace_portable(&path, b"broken").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
        replace_portable(&path, b"\x7fELFnew").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"\x7fELFnew");
    }
    #[test]
    fn rsa_import_export_remains_available_without_private_rsa_arithmetic() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("test-rsa");
        let result = std::process::Command::new("ssh-keygen")
            .args(["-q", "-t", "rsa", "-b", "2048", "-N", "", "-f"])
            .arg(&path)
            .status()
            .unwrap();
        assert!(result.success());
        let pem = zeroize::Zeroizing::new(std::fs::read_to_string(&path).unwrap());
        let key = ssh_key::PrivateKey::from_openssh(&*pem).unwrap();
        assert!(matches!(key.algorithm(), ssh_key::Algorithm::Rsa { .. }));
        let fingerprint = key.fingerprint(ssh_key::HashAlg::Sha256);
        let encrypted = key
            .encrypt(&mut ssh_key::rand_core::OsRng, b"generated test password")
            .unwrap();
        let exported = encrypted.to_openssh(ssh_key::LineEnding::LF).unwrap();
        let imported = ssh_key::PrivateKey::from_openssh(&*exported)
            .unwrap()
            .decrypt(b"generated test password")
            .unwrap();
        assert_eq!(imported.fingerprint(ssh_key::HashAlg::Sha256), fingerprint);
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn glib_variant_string_iterator_backport_handles_all_paths() {
        use glib::variant::ToVariant;
        let strings = ["alpha", "beta", "gamma", "delta"];
        let variant = strings.to_variant();
        assert_eq!(
            variant.array_iter_str().unwrap().collect::<Vec<_>>(),
            strings
        );
        assert_eq!(
            variant.array_iter_str().unwrap().rev().collect::<Vec<_>>(),
            ["delta", "gamma", "beta", "alpha"]
        );
        assert_eq!(variant.array_iter_str().unwrap().nth(1), Some("beta"));
        assert_eq!(variant.array_iter_str().unwrap().nth_back(1), Some("gamma"));
        assert_eq!(variant.array_iter_str().unwrap().last(), Some("delta"));
    }
}
