//! The master passphrase wraps a random data key. Changing it does not rewrite all data.
use crate::{
    vault::{self, Vault},
    workspace::{self, Workspace},
};
use age::{secrecy::ExposeSecret, x25519};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};
use zeroize::Zeroizing;
const LEGACY_PROOF: &[u8] = b"it-organizer-master-v1";
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    version: u8,
    identity: String,
}
impl Drop for Envelope {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.identity.zeroize();
    }
}
struct Attempts {
    failures: u32,
    retry: Option<Instant>,
}
pub struct Master {
    path: PathBuf,
    pub workspace: Arc<Workspace>,
    attempts: Mutex<Attempts>,
    operation: Mutex<()>,
    generation: AtomicU64,
    opening: AtomicBool,
    published_generation: AtomicU64,
}
struct Opening<'a>(&'a AtomicBool);
impl Drop for Opening<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
pub fn validate_passphrase(password: &str) -> Result<(), String> {
    if !(12..=1024).contains(&password.chars().count()) || password.len() > 4096 {
        return Err(
            "Die Passphrase muss 12 bis 1024 Zeichen enthalten (maximal 4096 UTF-8-Bytes).".into(),
        );
    }
    Ok(())
}
pub fn wrapped_identity(identity: &x25519::Identity, password: &str) -> Result<Vec<u8>, String> {
    if password.is_empty() || password.len() > 4096 {
        return Err("Ungültige Passphrase".into());
    }
    let plain = Zeroizing::new(
        serde_json::to_vec(&Envelope {
            version: 2,
            identity: identity.to_string().expose_secret().to_owned(),
        })
        .map_err(|_| "Master-Zugang ungültig")?,
    );
    crate::crypto::encrypt_password(&plain, password)
}
pub(crate) fn recovery_identity(path:&std::path::Path,password:&str)->Result<x25519::Identity,String> {
    if password.is_empty() || password.len()>4096 {return Err("Ungültige Passphrase".into());}
    let plain=crate::crypto::decrypt_password(&workspace::read_bytes(path,16384)?,password)?;
    let e:Envelope=serde_json::from_slice(&plain).map_err(|_|"Diese ältere Rückfallkopie benötigt eine portable Komplettsicherung.")?;
    if e.version!=2 {return Err("Nicht unterstützte Rückfallkopie".into());}
    e.identity.parse().map_err(|_|"Master-Zugang beschädigt".into())
}
impl Master {
    pub fn new(path: PathBuf, workspace: Arc<Workspace>) -> Self {
        Self {
            path,
            workspace,
            attempts: Mutex::new(Attempts {
                failures: 0,
                retry: None,
            }),
            operation: Mutex::new(()),
            generation: AtomicU64::new(0),
            opening: AtomicBool::new(false),
            published_generation: AtomicU64::new(u64::MAX),
        }
    }
    pub fn exists(&self) -> bool {
        self.path.exists()
    }
    pub fn allowed(&self) -> bool {
        !self.opening.load(Ordering::SeqCst)
            && self.published_generation.load(Ordering::SeqCst)
                == self.generation.load(Ordering::SeqCst)
            && self.workspace.is_unlocked()
    }
    pub fn is_opening(&self) -> bool {
        self.opening.load(Ordering::SeqCst)
    }
    pub fn deny(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
    }
    pub fn lock(&self) {
        self.deny();
        self.workspace.lock();
    }
    fn decode(&self, password: &str) -> Result<Zeroizing<Vec<u8>>, String> {
        if password.is_empty() || password.len() > 4096 {
            return Err("Ungültige Passphrase".into());
        }
        let mut state = self.attempts.lock().map_err(|_| "Anmeldung blockiert")?;
        if state.retry.is_some_and(|t| t > Instant::now()) {
            return Err("Zu viele Fehlversuche. Bitte eine Minute warten.".into());
        }
        let bytes = workspace::read_bytes(&self.path, 16384)?;
        match crate::crypto::decrypt_password(&bytes, password) {
            Ok(p) => {
                state.failures = 0;
                state.retry = None;
                Ok(p)
            }
            Err(_) => {
                state.failures += 1;
                if state.failures >= 5 {
                    state.retry = Some(Instant::now() + Duration::from_secs(60));
                }
                Err("Master-Passphrase falsch oder Zugangsdatei beschädigt. Eine Komplettsicherung kann über Wiederherstellen geöffnet werden.".into())
            }
        }
    }
    pub fn verify(&self, password: &str) -> Result<(), String> {
        let plain = self.decode(password)?;
        if plain.as_slice() == LEGACY_PROOF {
            return Ok(());
        }
        let e: Envelope = serde_json::from_slice(&plain).map_err(|_| "Master-Zugang beschädigt")?;
        if e.version != 2 || e.identity.parse::<x25519::Identity>().is_err() {
            return Err("Master-Zugang beschädigt".into());
        }
        Ok(())
    }
    pub fn unlock(&self, passphrase: String, create: bool, vault: &Vault) -> Result<(), String> {
        let _operation = self
            .operation
            .lock()
            .map_err(|_| "Anmeldung läuft bereits")?;
        self.opening.store(true, Ordering::SeqCst);
        let _opening = Opening(&self.opening);
        let generation = self.generation.load(Ordering::SeqCst);
        let password = Zeroizing::new(passphrase);
        // An interrupted first setup or migration must roll back before deciding whether
        // a master exists. The same journal is also recovered during application startup.
        crate::backup::recover_if_needed(&self.workspace.directory)?;
        if create {
            validate_passphrase(&password)?;
            if self.exists() {
                return Err("Ein Master-Zugang existiert bereits.".into());
            }
        }
        if create
            && !self.path.with_file_name("keys.age").exists()
            && (vault.path.exists() || self.path.with_file_name("catalog.age").exists())
        {
            return Err("Verschlüsselte Daten vorhanden, aber Master-Zugang fehlt. Bitte Komplettsicherung wiederherstellen.".into());
        }
        let decoded = if create {
            None
        } else {
            Some(self.decode(&password)?)
        };
        let legacy = decoded
            .as_ref()
            .is_some_and(|p| p.as_slice() == LEGACY_PROOF);
        let identity = if create || legacy {
            x25519::Identity::generate()
        } else {
            let e: Envelope = serde_json::from_slice(decoded.as_ref().unwrap())
                .map_err(|_| "Master-Zugang beschädigt")?;
            if e.version != 2 {
                return Err("Master-Version nicht unterstützt".into());
            }
            e.identity.parse().map_err(|_| "Datenschlüssel ungültig")?
        };
        let encoded = identity.to_string();
        if create || legacy {
            let legacy_path = self.path.with_file_name("keys.age");
            let document = if legacy_path.exists() {
                let old = Vault::new(legacy_path);
                old.unlock(password.to_string(), false)?;
                old.snapshot()?
            } else {
                crate::vault::Document::empty()
            };
            let mut items = self.workspace.prepare_legacy_migration(&identity)?;
            let encrypted = Vault::encrypt_snapshot(&document, encoded.expose_secret().to_owned())?;
            items.push(("vault.age", encrypted));
            items.push(("master.age", wrapped_identity(&identity, &password)?));
            // The durable rollback journal covers the wrapped key and every ciphertext.
            // A disk failure must never leave a first setup with an orphaned vault.
            crate::backup::update_workspace_transaction(&self.workspace.directory, &items)?;
        }
        // A damaged vault must not grant a partial session. Recovery remains available at the locked gate.
        if generation != self.generation.load(Ordering::SeqCst) {
            return Err("Entsperren durch Systemsperre abgebrochen".into());
        }
        vault.unlock(encoded.expose_secret().to_owned(), false)?;
        if let Err(e) = self.workspace.activate(identity) {
            self.workspace.lock();
            vault.lock();
            return Err(e);
        }
        if generation != self.generation.load(Ordering::SeqCst) {
            self.workspace.lock();
            vault.lock();
            return Err("Entsperren durch Systemsperre abgebrochen".into());
        }
        if let Err(e) = self.workspace.cleanup_legacy() {
            self.lock();
            vault.lock();
            return Err(format!(
                "Migration konnte alte Dateien nicht entfernen: {e}"
            ));
        }
        vault.touch(self.workspace.remaining_seconds());
        self.published_generation
            .store(generation, Ordering::SeqCst);
        Ok(())
    }
    pub fn replace<T>(&self, operation: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        let _op = self
            .operation
            .lock()
            .map_err(|_| "Master-Zugang blockiert")?;
        self.lock();
        operation()
    }
    pub fn change(&self, current: String, next: String) -> Result<(), String> {
        let _op = self
            .operation
            .lock()
            .map_err(|_| "Master-Zugang blockiert")?;
        let current = Zeroizing::new(current);
        let next = Zeroizing::new(next);
        validate_passphrase(&next)?;
        if !self.allowed() {
            return Err("APP_LOCKED".into());
        }
        self.verify(&current)?;
        let encoded = self.workspace.identity_string()?;
        let identity = encoded
            .parse::<x25519::Identity>()
            .map_err(|_| "Datenschlüssel ungültig")?;
        vault::write_bytes_atomic(&self.path, &wrapped_identity(&identity, &next)?)
    }
}
// Kept for reading legacy web archives; never used for desktop data in version 0.4.
#[allow(dead_code)]
pub fn proof_bytes(password: &str) -> Result<Vec<u8>, String> {
    validate_passphrase(password)?;
    crate::crypto::encrypt_password(LEGACY_PROOF, password)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration_encrypts_metadata_and_rewrap_preserves_data() {
        let dir = tempfile::tempdir().unwrap();
        let old = Vault::new(dir.path().join("keys.age"));
        old.unlock("previous-master-passphrase".into(), true)
            .unwrap();
        let private = ssh_key::PrivateKey::random(
            &mut ssh_key::rand_core::OsRng,
            ssh_key::Algorithm::Ed25519,
        )
        .unwrap();
        let fingerprint = private.fingerprint(ssh_key::HashAlg::Sha256).to_string();
        old.store("migration-test", &private).unwrap();
        std::fs::write(
            dir.path().join("catalog.json"),
            include_str!("../tests/catalog-fixture.json"),
        )
        .unwrap();
        vault::write_bytes_atomic(
            &dir.path().join("master.age"),
            &proof_bytes("previous-master-passphrase").unwrap(),
        )
        .unwrap();
        let w = Arc::new(Workspace::new(dir.path().into()));
        let v = Vault::new(dir.path().join("vault.age"));
        let m = Master::new(dir.path().join("master.age"), w.clone());
        m.unlock("previous-master-passphrase".into(), false, &v)
            .unwrap();
        assert!(!dir.path().join("catalog.json").exists());
        assert!(!dir.path().join("keys.age").exists());
        let before = std::fs::read(dir.path().join("catalog.age")).unwrap();
        m.change(
            "previous-master-passphrase".into(),
            "new-long-master-passphrase".into(),
        )
        .unwrap();
        assert_eq!(
            before,
            std::fs::read(dir.path().join("catalog.age")).unwrap()
        );
        m.lock();
        v.lock();
        assert!(m
            .unlock("previous-master-passphrase".into(), false, &v)
            .is_err());
        m.unlock("new-long-master-passphrase".into(), false, &v)
            .unwrap();
        assert!(w.read_catalog().unwrap().unwrap().contains("apps-01"));
        assert!(v.get("migration-test", &fingerprint).is_ok());
    }
    #[test]
    fn passphrase_boundaries_are_unicode_consistent() {
        assert!(validate_passphrase(&"ä".repeat(12)).is_ok());
        assert!(validate_passphrase(&"x".repeat(1024)).is_ok());
        assert!(validate_passphrase(&"x".repeat(1025)).is_err());
        assert!(validate_passphrase(&"ä".repeat(6)).is_err());
    }
}
