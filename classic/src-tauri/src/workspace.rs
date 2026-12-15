//! All application metadata is encrypted with a random workspace identity.
//! Only master.age wraps that identity with a user passphrase; no decrypted temporary files.
use age::{secrecy::ExposeSecret, x25519};
use serde_json::Value;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

const MAX_DOCUMENT: u64 = 32_000_000;
struct Open {
    identity: x25519::Identity,
    last_activity: Instant,
    idle_minutes: u64,
}
struct DraftGate {
    recipient: x25519::Recipient,
    token: Zeroizing<String>,
    deadline: Option<Instant>,
}
struct Session {
    open: Option<Open>,
    pending_catalog: Option<Vec<u8>>,
    draft_gate: Option<DraftGate>,
}
pub struct Workspace {
    pub directory: PathBuf,
    session: Mutex<Session>,
}
pub fn read_bytes(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    let file = options
        .open(path)
        .map_err(|e| format!("Datei konnte nicht geöffnet werden: {e}"))?;
    let meta = file.metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > limit {
        return Err("Keine reguläre Datei oder Größenbegrenzung überschritten.".into());
    }
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > limit {
        return Err("Größenbegrenzung überschritten.".into());
    }
    Ok(bytes)
}
pub fn encrypt(identity: &x25519::Identity, plain: &[u8]) -> Result<Vec<u8>, String> {
    age::encrypt(&identity.to_public(), plain)
        .map_err(|_| "Daten konnten nicht verschlüsselt werden.".into())
}
pub fn decrypt(
    identity: &x25519::Identity,
    encrypted: &[u8],
) -> Result<Zeroizing<Vec<u8>>, String> {
    age::decrypt(identity, encrypted)
        .map(Zeroizing::new)
        .map_err(|_| "Verschlüsselte Daten beschädigt oder Schlüssel unpassend.".into())
}
impl Workspace {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            session: Mutex::new(Session {
                open: None,
                pending_catalog: None,
                draft_gate: None,
            }),
        }
    }
    pub fn activate(&self, identity: x25519::Identity) -> Result<(), String> {
        let security_path = self.directory.join("security.age");
        let idle = if security_path.exists() {
            let plain = decrypt(&identity, &read_bytes(&security_path, 4096)?)?;
            let value: Value = serde_json::from_slice(&plain)
                .map_err(|_| "Sicherheitseinstellungen beschädigt")?;
            let minutes = value["idleMinutes"]
                .as_u64()
                .ok_or("Automatische Sperre ungültig")?;
            if !(1..=120).contains(&minutes) {
                return Err("Automatische Sperre ungültig".into());
            }
            minutes
        } else {
            15
        };
        let mut s = self.session.lock().map_err(|_| "Datenspeicher blockiert")?;
        let mut random = [0u8; 32];
        getrandom::fill(&mut random).map_err(|_| "Zufallsquelle fehlt")?;
        s.draft_gate = Some(DraftGate {
            recipient: identity.to_public(),
            token: Zeroizing::new(random.iter().map(|b| format!("{b:02x}")).collect()),
            deadline: None,
        });
        s.open = Some(Open {
            identity,
            last_activity: Instant::now(),
            idle_minutes: idle,
        });
        Ok(())
    }
    pub fn lock(&self) {
        if let Ok(mut s) = self.session.lock() {
            s.open = None;
            if let Some(g) = s.draft_gate.as_mut() {
                if g.deadline.is_none() {
                    g.deadline = Some(Instant::now() + Duration::from_secs(10));
                }
            }
        }
    }
    pub fn has_session(&self) -> bool {
        self.session
            .lock()
            .map(|s| s.open.is_some())
            .unwrap_or(false)
    }
    pub fn is_unlocked(&self) -> bool {
        self.remaining_seconds() > 0
    }
    pub fn remaining_seconds(&self) -> u64 {
        self.session
            .lock()
            .ok()
            .and_then(|s| {
                s.open.as_ref().map(|o| {
                    Duration::from_secs(o.idle_minutes * 60)
                        .saturating_sub(o.last_activity.elapsed())
                        .as_secs()
                })
            })
            .unwrap_or(0)
    }
    pub fn idle_minutes(&self) -> u64 {
        self.session
            .lock()
            .ok()
            .and_then(|s| s.open.as_ref().map(|o| o.idle_minutes))
            .unwrap_or(15)
    }
    pub fn touch(&self) -> Result<u64, String> {
        let mut s = self.session.lock().map_err(|_| "Datenspeicher blockiert")?;
        let o = s.open.as_mut().ok_or("APP_LOCKED")?;
        if o.last_activity.elapsed() >= Duration::from_secs(o.idle_minutes * 60) {
            return Err("APP_LOCKED".into());
        }
        o.last_activity = Instant::now();
        Ok(o.idle_minutes * 60)
    }
    pub fn set_idle(&self, minutes: u64) -> Result<(), String> {
        if !(1..=120).contains(&minutes) {
            return Err("Automatische Sperre: 1 bis 120 Minuten wählen.".into());
        }
        let mut s = self.session.lock().map_err(|_| "Datenspeicher blockiert")?;
        s.open.as_mut().ok_or("APP_LOCKED")?.idle_minutes = minutes;
        Ok(())
    }
    pub fn identity_string(&self) -> Result<Zeroizing<String>, String> {
        self.with_key(|key| Ok(Zeroizing::new(key.to_string().expose_secret().to_owned())))
    }
    pub(crate) fn with_key<T>(
        &self,
        f: impl FnOnce(&x25519::Identity) -> Result<T, String>,
    ) -> Result<T, String> {
        let s = self.session.lock().map_err(|_| "Datenspeicher blockiert")?;
        let o = s.open.as_ref().ok_or("APP_LOCKED")?;
        if o.last_activity.elapsed() >= Duration::from_secs(o.idle_minutes * 60) {
            return Err("APP_LOCKED".into());
        }
        f(&o.identity)
    }
    fn path(&self, name: &str) -> Result<PathBuf, String> {
        if name.is_empty()
            || name.len() > 100
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-._".contains(&c))
            || name.starts_with('.')
        {
            return Err("Ungültiger Dokumentname".into());
        }
        Ok(self.directory.join(format!("{name}.age")))
    }
    pub fn read_json(&self, name: &str) -> Result<Option<Value>, String> {
        let path = self.path(name)?;
        self.with_key(|key| {
            if !path.exists() {
                return Ok(None);
            }
            let plain = decrypt(key, &read_bytes(&path, MAX_DOCUMENT)?)?;
            serde_json::from_slice(&plain)
                .map(Some)
                .map_err(|_| "Verschlüsselter Dokumentinhalt ungültig".into())
        })
    }
    pub fn write_json(&self, name: &str, value: &Value) -> Result<(), String> {
        let plain = Zeroizing::new(serde_json::to_vec(value).map_err(|_| "Dokument ungültig")?);
        if plain.len() as u64 > MAX_DOCUMENT - 4096 {
            return Err("Dokument zu groß".into());
        }
        let path = self.path(name)?;
        self.with_key(|key| crate::vault::write_bytes_atomic(&path, &encrypt(key, &plain)?))
    }
    pub fn read_catalog(&self) -> Result<Option<String>, String> {
        let s = self.session.lock().map_err(|_| "Datenspeicher blockiert")?;
        let o = s.open.as_ref().ok_or("APP_LOCKED")?;
        if o.last_activity.elapsed() >= Duration::from_secs(o.idle_minutes * 60) {
            return Err("APP_LOCKED".into());
        }
        let disk = self.directory.join("catalog.age");
        let draft = self.directory.join("catalog-draft.age");
        let bytes = if let Some(b) = &s.pending_catalog {
            b.clone()
        } else if draft.exists() {
            read_bytes(&draft, MAX_DOCUMENT)?
        } else if disk.exists() {
            read_bytes(&disk, MAX_DOCUMENT)?
        } else {
            return Ok(None);
        };
        let plain = decrypt(&o.identity, &bytes)?;
        let text = std::str::from_utf8(&plain).map_err(|_| "Katalog ungültig")?;
        crate::catalog::validate(text).map(Some)
    }
    pub fn save_catalog(&self, text: &str) -> Result<(), String> {
        let normalized = Zeroizing::new(crate::catalog::validate(text)?);
        let mut s = self.session.lock().map_err(|_| "Datenspeicher blockiert")?;
        let o = s.open.as_ref().ok_or("APP_LOCKED")?;
        if o.last_activity.elapsed() >= Duration::from_secs(o.idle_minutes * 60) {
            return Err("APP_LOCKED".into());
        }
        let encrypted = encrypt(&o.identity, normalized.as_bytes())?;
        // Retain ciphertext even when the device is full or read-only. Locking drops only the key.
        s.pending_catalog = Some(encrypted.clone());
        let path = self.directory.join("catalog.age");
        let draft = self.directory.join("catalog-draft.age");
        crate::vault::write_bytes_atomic(&draft,&encrypted).map_err(|e|format!("Änderung nur im Arbeitsspeicher verschlüsselt gesichert. App geöffnet lassen und Speicherplatz prüfen: {e}"))?;
        if path.exists() {
            crate::vault::write_bytes_atomic(
                &self.directory.join("catalog.previous.age"),
                &read_bytes(&path, MAX_DOCUMENT)?,
            )?;
        }
        crate::vault::write_bytes_atomic(&path, &encrypted)?;
        fs::remove_file(draft).map_err(|e| e.to_string())?;
        s.pending_catalog = None;
        Ok(())
    }
    pub fn has_pending(&self) -> bool {
        self.session
            .lock()
            .map(|s| s.pending_catalog.is_some())
            .unwrap_or(true)
            || self.directory.join("catalog-draft.age").exists()
    }
    pub fn invalidate_draft_gate(&self) {
        if let Ok(mut s) = self.session.lock() {
            s.draft_gate = None;
        }
    }
    pub fn clear_pending(&self) {
        if let Ok(mut s) = self.session.lock() {
            s.pending_catalog = None;
            s.draft_gate = None;
        }
    }
    pub fn draft_token(&self) -> Result<String, String> {
        if !self.is_unlocked() {
            return Err("APP_LOCKED".into());
        }
        self.session
            .lock()
            .map_err(|_| "Datenspeicher blockiert")?
            .draft_gate
            .as_ref()
            .map(|g| g.token.to_string())
            .ok_or("APP_LOCKED".into())
    }
    pub fn stage_draft(&self, text: String, token: String) -> Result<(), String> {
        use subtle::ConstantTimeEq;
        let text = Zeroizing::new(text);
        let token = Zeroizing::new(token);
        let normalized = Zeroizing::new(crate::catalog::validate(&text)?);
        let mut s = self.session.lock().map_err(|_| "Datenspeicher blockiert")?;
        let gate = s.draft_gate.as_ref().ok_or("Entwurfssitzung fehlt")?;
        if gate.deadline.is_some_and(|t| t < Instant::now())
            || gate.token.len() != token.len()
            || !bool::from(gate.token.as_bytes().ct_eq(token.as_bytes()))
        {
            return Err("Entwurfssitzung abgelaufen".into());
        }
        let encrypted = age::encrypt(&gate.recipient, normalized.as_bytes())
            .map_err(|_| "Entwurf konnte nicht verschlüsselt werden")?;
        s.pending_catalog = Some(encrypted.clone());
        crate::vault::write_bytes_atomic(&self.directory.join("catalog-draft.age"), &encrypted)
            .map_err(|e| {
                format!(
                    "Entwurf im Arbeitsspeicher verschlüsselt erhalten. App geöffnet lassen: {e}"
                )
            })
    }
    pub fn expire_draft_gate(&self) {
        if let Ok(mut s) = self.session.lock() {
            if s.draft_gate
                .as_ref()
                .is_some_and(|g| g.deadline.is_some_and(|t| t < Instant::now()))
            {
                s.draft_gate = None;
            }
        }
    }
    /// Prepare every counterpart before a transaction changes any on-disk files.
    /// Legacy originals remain intact until the wrapped key and all data commit together.
    pub fn prepare_legacy_migration(
        &self,
        identity: &x25519::Identity,
    ) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
        let mut prepared = Vec::new();
        for (old, new, limit) in [
            ("catalog.json", "catalog.age", 5_000_000),
            ("catalog.previous.json", "catalog.previous.age", 5_000_000),
            ("agent-audit.json", "agent-audit.age", 3_000_000),
        ] {
            let path = self.directory.join(old);
            if path.exists() {
                let bytes = Zeroizing::new(read_bytes(&path, limit)?);
                prepared.push((new, encrypt(identity, &bytes)?));
            }
        }
        Ok(prepared)
    }
    pub fn cleanup_legacy(&self) -> Result<(), String> {
        // Old restore generations may contain plaintext metadata too. Encrypt before unlinking.
        for entry in fs::read_dir(&self.directory).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if (name.starts_with(".restore-recovery-") || name.starts_with(".restore-stage-"))
                && entry.file_type().map_err(|e| e.to_string())?.is_dir()
            {
                for old in ["catalog.json", "catalog.previous.json", "agent-audit.json"] {
                    let path = entry.path().join(old);
                    if path.exists() {
                        let bytes = Zeroizing::new(read_bytes(&path, MAX_DOCUMENT)?);
                        self.with_key(|key| {
                            crate::vault::write_bytes_atomic(
                                &path.with_file_name(format!("legacy-{old}.age")),
                                &encrypt(key, &bytes)?,
                            )
                        })?;
                        fs::remove_file(path).map_err(|e| e.to_string())?;
                    }
                }
            }
        }
        for old in [
            "catalog.json",
            "catalog.previous.json",
            "agent-audit.json",
            "keys.age",
        ] {
            let path = self.directory.join(old);
            if path.exists() {
                fs::remove_file(path).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration_preparation_never_changes_legacy_or_encrypted_files() {
        let dir = tempfile::tempdir().unwrap();
        let w = Workspace::new(dir.path().into());
        let key = x25519::Identity::generate();
        let fixture = include_str!("../tests/catalog-fixture.json");
        fs::write(dir.path().join("catalog.json"), fixture).unwrap();
        fs::write(dir.path().join("catalog.age"), b"existing-encrypted-data").unwrap();
        let prepared = w.prepare_legacy_migration(&key).unwrap();
        assert_eq!(prepared.len(), 1);
        assert_eq!(prepared[0].0, "catalog.age");
        assert_eq!(decrypt(&key, &prepared[0].1).unwrap().as_slice(), fixture.as_bytes());
        fs::create_dir(dir.path().join("agent-audit.json")).unwrap();
        assert!(w.prepare_legacy_migration(&key).is_err());
        assert_eq!(fs::read_to_string(dir.path().join("catalog.json")).unwrap(), fixture);
        assert_eq!(fs::read(dir.path().join("catalog.age")).unwrap(), b"existing-encrypted-data");
        assert!(!dir.path().join("agent-audit.age").exists());
    }
    #[test]
    fn late_save_requires_session_token_and_remains_encrypted_when_locked() {
        let d = tempfile::tempdir().unwrap();
        let w = Workspace::new(d.path().into());
        let key = x25519::Identity::generate();
        let encoded = key.to_string();
        w.activate(key).unwrap();
        let token = w.draft_token().unwrap();
        w.lock();
        let text = include_str!("../tests/catalog-fixture.json");
        assert!(w.stage_draft(text.into(), "wrong".into()).is_err());
        w.stage_draft(text.into(), token).unwrap();
        assert!(w.read_catalog().is_err());
        w.activate(encoded.expose_secret().parse().unwrap())
            .unwrap();
        assert!(w.read_catalog().unwrap().unwrap().contains("apps-01"));
        w.clear_pending();
        assert!(w.stage_draft(text.into(), "wrong".into()).is_err());
    }
    #[test]
    fn read_rejects_symlinks_and_fifos_without_blocking() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let d = tempfile::tempdir().unwrap();
            fs::write(d.path().join("file"), "safe").unwrap();
            symlink(d.path().join("file"), d.path().join("link")).unwrap();
            assert!(read_bytes(&d.path().join("link"), 100).is_err());
            let p = std::ffi::CString::new(d.path().join("fifo").to_str().unwrap()).unwrap();
            unsafe {
                libc::mkfifo(p.as_ptr(), 0o600);
            }
            assert!(read_bytes(&d.path().join("fifo"), 100).is_err());
        }
    }
    #[test]
    fn metadata_and_failed_save_draft_survive_lock_without_plaintext() {
        let dir = tempfile::tempdir().unwrap();
        let w = Workspace::new(dir.path().into());
        let key = x25519::Identity::generate();
        let encoded = key.to_string();
        w.activate(key).unwrap();
        let fixture = include_str!("../tests/catalog-fixture.json");
        w.save_catalog(fixture).unwrap();
        assert!(!read_bytes(&dir.path().join("catalog.age"), MAX_DOCUMENT)
            .unwrap()
            .windows(7)
            .any(|w| w == b"apps-01"));
        fs::remove_file(dir.path().join("catalog.age")).unwrap();
        fs::create_dir(dir.path().join("catalog.age")).unwrap();
        assert!(w.save_catalog(fixture).is_err());
        assert!(w.has_pending());
        w.lock();
        assert!(w.read_catalog().is_err());
        w.activate(encoded.expose_secret().parse().unwrap())
            .unwrap();
        assert!(w.read_catalog().unwrap().unwrap().contains("apps-01"));
    }
}
