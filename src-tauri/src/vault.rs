use age::secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use ssh_key::{HashAlg, LineEnding, PrivateKey, PublicKey};
use std::{
    fs,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

const AUTO_LOCK: Duration = Duration::from_secs(15 * 60);
const MAX_VAULT: u64 = 10_000_000;
#[derive(Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
struct SecretEntry {
    id: String,
    private_key: String,
}
#[derive(Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
pub(crate) struct Document {
    version: u8,
    entries: Vec<SecretEntry>,
}
struct Unlocked {
    passphrase: SecretString,
    document: Document,
    deadline: Instant,
}
pub struct Vault {
    pub path: PathBuf,
    unlocked: Mutex<Option<Unlocked>>,
}

pub fn key_metadata(public: &PublicKey) -> serde_json::Value {
    let algorithm = public.algorithm().as_str().to_string();
    let display = if algorithm == "ssh-ed25519" {
        "Ed25519"
    } else if algorithm == "ssh-rsa" {
        "RSA"
    } else {
        "ECDSA"
    };
    serde_json::json!({"fingerprint":public.fingerprint(HashAlg::Sha256).to_string(),"type":display,"publicKey":public.to_openssh().unwrap_or_default()})
}
pub fn parse_private(text: &str, password: &str) -> Result<PrivateKey, String> {
    let key = PrivateKey::from_openssh(text)
        .map_err(|_| "Unterstützt werden private Schlüssel im OpenSSH-Format.")?;
    if key.is_encrypted() {
        if let ssh_key::Kdf::Bcrypt { salt, rounds } = key.kdf() {
            if *rounds == 0 || *rounds > 128 || !(16..=64).contains(&salt.len()) {
                return Err("OpenSSH-Datei verlangt zu viel Rechenzeit oder ungültige KDF-Parameter. Maximal 128 bcrypt-Runden werden unterstützt.".into());
            }
        }
        key.decrypt(password).map_err(|_|"Schlüssel-Passphrase ist falsch oder das Verschlüsselungsformat wird nicht unterstützt.".into())
    } else {
        Ok(key)
    }
}
impl Document {
    pub(crate) fn empty() -> Self {
        Self {
            version: 1,
            entries: vec![],
        }
    }
    pub(crate) fn select(&self, ids: &std::collections::HashSet<String>) -> Self {
        Self {
            version: 1,
            entries: self
                .entries
                .iter()
                .filter(|e| ids.contains(&e.id))
                .cloned()
                .collect(),
        }
    }
    pub(crate) fn remap_ids(&mut self, map: &std::collections::HashMap<String, String>) {
        for entry in &mut self.entries {
            if let Some(id) = map.get(&entry.id) {
                entry.id = id.clone();
            }
        }
    }
    pub(crate) fn merge(&mut self, other: &Self) {
        for e in &other.entries {
            self.entries.retain(|old| old.id != e.id);
            self.entries.push(e.clone());
        }
    }
    pub(crate) fn count(&self) -> usize {
        self.entries.len()
    }
    pub(crate) fn validate_for_catalog(
        &self,
        catalog: &crate::catalog::Catalog,
    ) -> Result<(), String> {
        if self.version != 1 || self.entries.len() > 10000 {
            return Err("Ungültige Tresor-Sicherung".into());
        }
        let mut ids = std::collections::HashSet::new();
        for entry in &self.entries {
            if !ids.insert(&entry.id) {
                return Err("Doppelte private Schlüsselkennung".into());
            }
            let private = PrivateKey::from_openssh(&entry.private_key)
                .map_err(|_| "Ungültiger privater Schlüssel in der Sicherung")?;
            if private.is_encrypted() {
                return Err("Nicht unterstützte interne Schlüsselverschlüsselung".into());
            }
            if let Some(key) = catalog.keys.iter().find(|k| k.id == entry.id) {
                if private.fingerprint(HashAlg::Sha256).to_string() != key.fingerprint {
                    return Err("Schlüsselzuordnung in der Sicherung widersprüchlich".into());
                }
            }
        }
        Ok(())
    }
}
impl Vault {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            unlocked: Mutex::new(None),
        }
    }
    pub fn status(&self) -> Result<serde_json::Value, String> {
        let mut guard = self.unlocked.lock().map_err(|_| "Tresor blockiert")?;
        if guard.as_ref().is_some_and(|u| Instant::now() >= u.deadline) {
            *guard = None;
        }
        Ok(
            serde_json::json!({"exists":self.path.exists(),"unlocked":guard.is_some(),"keyIds":guard.as_ref().map(|u|u.document.entries.iter().map(|e|e.id.clone()).collect::<Vec<_>>()).unwrap_or_default(),"lockInSeconds":guard.as_ref().map(|u|u.deadline.saturating_duration_since(Instant::now()).as_secs()).unwrap_or(0)}),
        )
    }
    pub fn unlock(&self, passphrase: String, create: bool) -> Result<(), String> {
        let input = Zeroizing::new(passphrase);
        if input.len() > 4096 || input.is_empty() {
            return Err("Die Tresor-Passphrase muss mindestens 12 Zeichen enthalten.".into());
        }
        let secret = SecretString::from(input.to_string());
        let document = if create {
            if self.path.exists() {
                return Err("Ein Tresor existiert bereits. Bitte entsperren.".into());
            }
            Document {
                version: 1,
                entries: vec![],
            }
        } else {
            let encrypted = crate::workspace::read_bytes(&self.path, MAX_VAULT)?;
            if encrypted.len() as u64 > MAX_VAULT {
                return Err("Tresordatei ist zu groß.".into());
            }
            let plain =
                if let Ok(identity) = secret.expose_secret().parse::<age::x25519::Identity>() {
                    crate::workspace::decrypt(&identity, &encrypted)?
                } else {
                    crate::crypto::decrypt_password(&encrypted, secret.expose_secret())?
                };
            serde_json::from_slice::<Document>(&plain).map_err(|_| "Tresorinhalt ist ungültig.")?
        };
        if document.version != 1 {
            return Err("Nicht unterstützte Tresorversion.".into());
        }
        if create {
            self.persist(&secret, &document)?;
        }
        *self.unlocked.lock().map_err(|_| "Tresor blockiert")? = Some(Unlocked {
            passphrase: secret,
            document,
            deadline: Instant::now() + AUTO_LOCK,
        });
        Ok(())
    }
    fn persist(&self, passphrase: &SecretString, document: &Document) -> Result<(), String> {
        let plain = Zeroizing::new(
            serde_json::to_vec(document).map_err(|_| "Tresor konnte nicht serialisiert werden.")?,
        );
        let encrypted =
            if let Ok(identity) = passphrase.expose_secret().parse::<age::x25519::Identity>() {
                crate::workspace::encrypt(&identity, &plain)?
            } else {
                crate::crypto::encrypt_password(&plain, passphrase.expose_secret())?
            };
        write_bytes_atomic(&self.path, &encrypted)
    }
    pub(crate) fn snapshot(&self) -> Result<Document, String> {
        let mut state = self.unlocked.lock().map_err(|_| "Tresor blockiert")?;
        if state.as_ref().is_some_and(|u| Instant::now() >= u.deadline) {
            *state = None;
        }
        Ok(state
            .as_ref()
            .ok_or("Bitte für eine vollständige Sicherung zuerst den Tresor entsperren.")?
            .document
            .clone())
    }
    pub(crate) fn encrypt_snapshot(
        document: &Document,
        passphrase: String,
    ) -> Result<Vec<u8>, String> {
        let password = Zeroizing::new(passphrase);
        crate::master::validate_passphrase(&password)?;
        let plain = Zeroizing::new(
            serde_json::to_vec(document).map_err(|_| "Tresor konnte nicht serialisiert werden")?,
        );
        if let Ok(identity) = password.parse::<age::x25519::Identity>() {
            crate::workspace::encrypt(&identity, &plain)
        } else {
            crate::crypto::encrypt_password(&plain, &password)
        }
    }
    pub fn touch(&self, seconds: u64) {
        if let Ok(mut state) = self.unlocked.lock() {
            if let Some(u) = state.as_mut() {
                u.deadline = Instant::now() + Duration::from_secs(seconds);
            }
        }
    }
    pub fn remove(&self, id: &str) -> Result<(), String> {
        let mut state = self.unlocked.lock().map_err(|_| "Tresor blockiert")?;
        if state.as_ref().is_some_and(|u| Instant::now() >= u.deadline) {
            *state = None;
        }
        let u = state.as_mut().ok_or("APP_LOCKED")?;
        let mut next = u.document.clone();
        next.entries.retain(|e| e.id != id);
        self.persist(&u.passphrase, &next)?;
        u.document = next;
        Ok(())
    }
    pub fn replace_snapshot(&self, document: Document) -> Result<(), String> {
        let mut state = self.unlocked.lock().map_err(|_| "Tresor blockiert")?;
        if state.as_ref().is_some_and(|u| Instant::now() >= u.deadline) {
            *state = None;
        }
        let u = state.as_mut().ok_or("APP_LOCKED")?;
        self.persist(&u.passphrase, &document)?;
        u.document = document;
        Ok(())
    }
    pub fn lock(&self) {
        if let Ok(mut state) = self.unlocked.lock() {
            *state = None;
        }
    }
    pub fn store(&self, id: &str, key: &PrivateKey) -> Result<(), String> {
        let mut state = self.unlocked.lock().map_err(|_| "Tresor blockiert")?;
        if state.as_ref().is_some_and(|u| Instant::now() >= u.deadline) {
            *state = None;
        }
        let unlocked = state
            .as_mut()
            .ok_or("Bitte zuerst den Tresor entsperren.")?;
        let encoded = key
            .to_openssh(LineEnding::LF)
            .map_err(|_| "OpenSSH-Export fehlgeschlagen.")?;
        let mut next = unlocked.document.clone();
        next.entries.retain(|entry| entry.id != id);
        next.entries.push(SecretEntry {
            id: id.into(),
            private_key: encoded.to_string(),
        });
        self.persist(&unlocked.passphrase, &next)?;
        unlocked.document = next;
        Ok(())
    }
    pub fn get(&self, id: &str, expected_fingerprint: &str) -> Result<Zeroizing<String>, String> {
        let mut state = self.unlocked.lock().map_err(|_| "Tresor blockiert")?;
        if state.as_ref().is_some_and(|u| Instant::now() >= u.deadline) {
            *state = None;
        }
        let unlocked = state
            .as_ref()
            .ok_or("Tresor ist gesperrt. Bitte in der Desktop-App entsperren.")?;
        let entry = unlocked
            .document
            .entries
            .iter()
            .find(|e| e.id == id)
            .ok_or("Für diesen Zugang liegt kein privater Schlüssel im Tresor.")?;
        let key = PrivateKey::from_openssh(&entry.private_key)
            .map_err(|_| "Gespeicherter Schlüssel ist ungültig.")?;
        if key.fingerprint(HashAlg::Sha256).to_string() != expected_fingerprint {
            return Err("Schlüssel-Fingerprint stimmt nicht mit der Zuordnung überein.".into());
        }
        Ok(Zeroizing::new(entry.private_key.clone()))
    }
    pub fn export_encrypted_key(
        &self,
        id: &str,
        fingerprint: &str,
        passphrase: String,
    ) -> Result<Zeroizing<String>, String> {
        let password = Zeroizing::new(passphrase);
        crate::master::validate_passphrase(&password)?;
        let raw = self.get(id, fingerprint)?;
        let key = PrivateKey::from_openssh(&*raw).map_err(|_| "Ungültiger privater Schlüssel")?;
        key.encrypt(&mut ssh_key::rand_core::OsRng, password.as_bytes())
            .map_err(|_| "Schlüsselverschlüsselung fehlgeschlagen.")?
            .to_openssh(LineEnding::LF)
            .map_err(|_| "OpenSSH-Export fehlgeschlagen.".into())
    }
}
pub fn write_bytes_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let parent = path.parent().ok_or("Ungültiger Dateipfad")?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temp.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
    }
    temp.write_all(bytes).map_err(|e| e.to_string())?;
    temp.as_file().sync_all().map_err(|e| e.to_string())?;
    temp.persist(path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        fs::File::open(parent)
            .and_then(|f| f.sync_all())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encrypted_vault_roundtrip_lock_and_key_exports() {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::new(dir.path().join("vault.age"));
        let password = "test-master-passphrase-unique";
        v.unlock(password.into(), true).unwrap();
        let key = PrivateKey::random(&mut ssh_key::rand_core::OsRng, ssh_key::Algorithm::Ed25519)
            .unwrap();
        let fp = key.fingerprint(HashAlg::Sha256).to_string();
        v.store("test", &key).unwrap();
        let bytes = fs::read(&v.path).unwrap();
        assert!(!bytes.windows(16).any(|w| w == b"OPENSSH PRIVATE "));
        assert!(v.get("test", "SHA256:wrong").is_err());
        v.lock();
        assert!(v.get("test", &fp).is_err());
        assert!(v.unlock("incorrect-passphrase".into(), false).is_err());
        v.unlock(password.into(), false).unwrap();
        assert_eq!(
            parse_private(&v.get("test", &fp).unwrap(), "")
                .unwrap()
                .fingerprint(HashAlg::Sha256)
                .to_string(),
            fp
        );
        let exported = v
            .export_encrypted_key("test", &fp, "separate-export-passphrase".into())
            .unwrap();
        let encrypted = PrivateKey::from_openssh(&*exported).unwrap();
        assert!(encrypted.is_encrypted());
        assert!(encrypted.decrypt("incorrect").is_err());
        assert_eq!(
            encrypted
                .decrypt("separate-export-passphrase")
                .unwrap()
                .fingerprint(HashAlg::Sha256)
                .to_string(),
            fp
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&v.path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }
}
