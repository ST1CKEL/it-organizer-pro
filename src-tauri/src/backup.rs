//! Portable authenticated backups and individually encrypted server packages.
use crate::{
    catalog, master,
    vault::{self, Document, Vault},
    workspace::{self, Workspace},
};
use age::{secrecy::ExposeSecret, x25519};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroizing;
const FILES: [&str; 11] = [
    "credentials.age",
    "catalog.age",
    "catalog.previous.age",
    "catalog-draft.age",
    "vault.age",
    "agent-audit.age",
    "master.age",
    "host-pins.age",
    "security.age",
    "backup-settings.age",
    "attachments.age",
];
pub const MAX_BACKUP: u64 = 25_000_000;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Archive {
    format: String,
    version: u8,
    created: u64,
    app_version: String,
    catalog: Value,
    vault: Option<Document>,
    #[serde(default)]
    credentials: Option<crate::credentials::Document>,
    audit: Vec<Value>,
    #[serde(default)]
    host_pins: Option<Value>,
    #[serde(default)]
    security: Option<Value>,
    #[serde(default)]
    attachments: Option<Value>,
}
struct Pending {
    id: String,
    archive: Archive,
    deadline: Instant,
}
pub struct Backups {
    directory: PathBuf,
    workspace: Arc<Workspace>,
    pending: Mutex<Option<Pending>>,
    operation: Mutex<()>,
    retry: Mutex<Option<Instant>>,
    generation: AtomicU64,
}
fn random() -> Result<String, String> {
    let mut data = [0; 16];
    getrandom::fill(&mut data).map_err(|_| "Zufallsquelle fehlt")?;
    Ok(data.iter().map(|b| format!("{b:02x}")).collect())
}
pub fn time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn private_directory(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    }
    Ok(())
}
impl Backups {
    pub fn new(directory: PathBuf, workspace: Arc<Workspace>) -> Self {
        Self {
            directory,
            workspace,
            pending: Mutex::new(None),
            operation: Mutex::new(()),
            retry: Mutex::new(None),
            generation: AtomicU64::new(0),
        }
    }
    pub fn generation_ticket(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }
    pub fn ensure_ticket(&self, ticket: u64) -> Result<(), String> {
        if ticket == self.generation.load(Ordering::SeqCst) {
            Ok(())
        } else {
            Err("Dateiauswahl durch Sperre abgebrochen. Bitte erneut öffnen.".into())
        }
    }
    pub fn expire(&self) {
        if let Ok(mut p) = self.pending.lock() {
            if p.as_ref().is_some_and(|p| p.deadline <= Instant::now()) {
                *p = None;
            }
        }
    }
    pub fn clear(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut p) = self.pending.lock() {
            *p = None;
        }
    }
    pub fn discard(&self, id: &str) {
        if let Ok(mut p) = self.pending.lock() {
            if p.as_ref().is_some_and(|p| p.id == id) {
                *p = None;
            }
        }
    }
    fn snapshot(&self, vault: &Vault) -> Result<Archive, String> {
        let text = self
            .workspace
            .read_catalog()?
            .unwrap_or_else(|| "{\"version\":1,\"servers\":[],\"keys\":[]}".into());
        let catalog: catalog::Catalog =
            serde_json::from_str(&catalog::validate(&text)?).map_err(|_| "Katalog ungültig")?;
        let document = vault.snapshot()?;
        document.validate_for_catalog(&catalog)?;
        let audit = self
            .workspace
            .read_json("agent-audit")?
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default();
        Ok(Archive {
            format: "it-organizer-complete-backup".into(),
            version: 1,
            created: time(),
            app_version: env!("CARGO_PKG_VERSION").into(),
            catalog: serde_json::to_value(catalog).map_err(|e| e.to_string())?,
            vault: Some(document),
            credentials: Some(crate::credentials::snapshot(&self.workspace)?),
            audit,
            host_pins: self.workspace.read_json("host-pins")?,
            security: self.workspace.read_json("security")?,
            attachments: self.workspace.read_json("attachments")?,
        })
    }
    fn encrypt_archive(archive: &Archive, password: &str) -> Result<Vec<u8>, String> {
        master::validate_passphrase(password)?;
        let plain = Zeroizing::new(
            serde_json::to_vec(archive)
                .map_err(|_| "Sicherung konnte nicht serialisiert werden")?,
        );
        if plain.len() as u64 > MAX_BACKUP - 4096 {
            return Err("Sicherung überschreitet 25 MB".into());
        }
        crate::crypto::encrypt_password(&plain, password)
    }
    pub fn create(&self, vault: &Vault, password: String) -> Result<Vec<u8>, String> {
        let password = Zeroizing::new(password);
        Self::encrypt_archive(&self.snapshot(vault)?, &password)
    }
    pub fn create_package(
        &self,
        vault: &Vault,
        server_id: &str,
        include_private: bool,
        password: String,
    ) -> Result<Vec<u8>, String> {
        let password = Zeroizing::new(password);
        let mut archive = self.snapshot(vault)?;
        archive.format = "it-organizer-server-package".into();
        archive.audit.clear();
        archive.host_pins = None;
        archive.security = None;
        let mut c: catalog::Catalog =
            serde_json::from_value(archive.catalog).map_err(|_| "Katalog ungültig")?;
        c.servers.retain(|s| s.id == server_id);
        let s = c.servers.first().ok_or("Server fehlt")?;
        let ids = std::iter::once(s.key_id.clone())
            .chain(s.repositories.iter().map(|r| r.key_id.clone()))
            .collect::<std::collections::HashSet<_>>();
        c.keys.retain(|k| ids.contains(&k.id));
        let attachment_ids = c
            .servers
            .iter()
            .flat_map(|s| s.notes.iter())
            .flat_map(|n| n.attachments.iter())
            .map(|a| a.id.clone())
            .collect::<std::collections::HashSet<_>>();
        if let Some(Value::Object(map)) = archive.attachments.as_mut() {
            map.retain(|id, _| attachment_ids.contains(id));
        }
        c.templates.clear();
        archive.credentials=if include_private {archive.credentials.map(|d|d.select(server_id))}else{None};
        archive.catalog = serde_json::to_value(c).map_err(|e| e.to_string())?;
        archive.vault = if include_private {
            archive.vault.map(|v| v.select(&ids))
        } else {
            None
        };
        Self::encrypt_archive(&archive, &password)
    }
    pub fn preview(&self, bytes: &[u8], password: String) -> Result<Value, String> {
        self.preview_kind(bytes, password, false)
    }
    pub fn preview_kind(
        &self,
        bytes: &[u8],
        password: String,
        package: bool,
    ) -> Result<Value, String> {
        self.preview_at(bytes, password, package, self.generation_ticket())
    }
    pub fn preview_at(
        &self,
        bytes: &[u8],
        password: String,
        package: bool,
        generation: u64,
    ) -> Result<Value, String> {
        self.ensure_ticket(generation)?;
        let _op = self
            .operation
            .try_lock()
            .map_err(|_| "Eine Sicherung wird bereits geprüft")?;
        if self
            .retry
            .lock()
            .map_err(|_| "Prüfung blockiert")?
            .is_some_and(|t| t > Instant::now())
        {
            return Err("Bitte vor dem nächsten Versuch kurz warten".into());
        }
        let password = Zeroizing::new(password);
        if password.len() > 4096 || bytes.len() as u64 > MAX_BACKUP {
            return Err("Passphrase oder Sicherung zu groß".into());
        }
        // Rate-limit expensive scrypt work even on the locked recovery screen.
        *self.retry.lock().map_err(|_| "Prüfung blockiert")? =
            Some(Instant::now() + Duration::from_secs(2));
        let plain = crate::crypto::decrypt_password(bytes, &password)?;
        let archive: Archive = serde_json::from_slice(&plain)
            .map_err(|_| "Keine unterstützte IT-Organizer-Sicherung")?;
        self.accept_archive(archive,package,generation)
    }
    fn accept_archive(&self,archive:Archive,package:bool,generation:u64)->Result<Value,String> {
        if archive.version != 1
            || archive.format
                != if package {
                    "it-organizer-server-package"
                } else {
                    "it-organizer-complete-backup"
                }
        {
            return Err("Falscher Sicherungstyp oder nicht unterstützte Version".into());
        }
        let c: catalog::Catalog =
            serde_json::from_str(&catalog::validate(&archive.catalog.to_string())?)
                .map_err(|_| "Katalog ungültig")?;
        if package && c.servers.len() != 1 {
            return Err("Serverpaket muss genau einen Server enthalten".into());
        }
        if let Some(security) = &archive.security {
            if security.as_object().is_none_or(|m| m.len() != 1)
                || !security["idleMinutes"]
                    .as_u64()
                    .is_some_and(|n| (1..=120).contains(&n))
            {
                return Err("Sicherheitseinstellungen in Sicherung ungültig".into());
            }
        }
        if let Some(pins) = &archive.host_pins {
            crate::agent::validate_host_pins(pins)?;
        }
        if let Some(d)=&archive.credentials {
            d.validate()?;
            if package && d.entries.iter().any(|e|e.server_id!=c.servers[0].id) {return Err("Serverpaket enthält fremde Zugänge".into());}
        }
        if let Some(v) = &archive.vault {
            v.validate_for_catalog(&c)?;
        }
        crate::attachments::validate_archive(&c, archive.attachments.as_ref())?;
        if archive.audit.len() > 5000
            || serde_json::to_vec(&archive.audit)
                .map_err(|e| e.to_string())?
                .len()
                > 3_000_000
        {
            return Err("Zugriffsprotokoll zu groß".into());
        }
        let (server_conflict, key_conflict) = if package {
            let existing = self.workspace.read_catalog()?.unwrap_or_else(|| "{}".into());
            let value: Value = serde_json::from_str(&existing).map_err(|_| "Katalog ungültig")?;
            (
                value["servers"].as_array().is_some_and(|a| a.iter().any(|s| s["id"] == archive.catalog["servers"][0]["id"])),
                value["keys"].as_array().is_some_and(|a| a.iter().any(|k| c.keys.iter().any(|n| k["id"] == n.id && k["fingerprint"] != n.fingerprint))),
            )
        } else { (false, false) };
        let diff=self.workspace.read_catalog().ok().flatten().and_then(|s|serde_json::from_str::<Value>(&s).ok()).map(|current|catalog_diff(&current,&archive.catalog));
        let id = random()?;
        let preview = json!({
            "differences":diff,
            "id":id,"created":archive.created,"version":archive.app_version,
            "name":c.servers.first().map(|s|s.name.clone()),
            "serverId":if package {c.servers.first().map(|s|s.id.clone())} else {None},
            "servers":c.servers.len(),"keys":c.keys.len(),
            "credentials":archive.credentials.as_ref().map(|d|d.count()).unwrap_or(0),
            "privateKeys":archive.vault.as_ref().map(Document::count).unwrap_or(0),
            "repositories":c.servers.iter().map(|s|s.repositories.len()).sum::<usize>(),
            "notes":c.servers.iter().map(|s|s.notes.len()).sum::<usize>(),
            "attachments":c.servers.iter().flat_map(|s|&s.notes).map(|n|n.attachments.len()).sum::<usize>(),
            "history":c.servers.iter().map(|s|s.history.len()).sum::<usize>(),
            "auditEntries":archive.audit.len(),
            "conflict":server_conflict||key_conflict,"serverConflict":server_conflict,"keyConflict":key_conflict
        });
        let mut pending = self
            .pending
            .lock()
            .map_err(|_| "Wiederherstellung blockiert")?;
        if generation != self.generation.load(Ordering::SeqCst) {
            return Err("Sicherungsprüfung durch Sperre abgebrochen".into());
        }
        *pending = Some(Pending {
            id,
            archive,
            deadline: Instant::now() + Duration::from_secs(300),
        });
        Ok(preview)
    }
    pub fn restore(&self, id: &str, new_master: String) -> Result<(), String> {
        let password = Zeroizing::new(new_master);
        master::validate_passphrase(&password)?;
        let _op = self
            .operation
            .lock()
            .map_err(|_| "Wiederherstellung blockiert")?;
        let p = self
            .pending
            .lock()
            .map_err(|_| "Wiederherstellung blockiert")?
            .take()
            .ok_or("Bitte Sicherung erneut auswählen")?;
        if p.id != id
            || p.deadline <= Instant::now()
            || p.archive.format != "it-organizer-complete-backup"
        {
            return Err("Wiederherstellungsvorschau abgelaufen oder falscher Typ".into());
        }
        let identity = x25519::Identity::generate();
        let vault = p.archive.vault.unwrap_or_else(Document::empty);
        let mut items = vec![
            (
                "catalog.age",
                workspace::encrypt(
                    &identity,
                    catalog::validate(&p.archive.catalog.to_string())?.as_bytes(),
                )?,
            ),
            (
                "vault.age",
                Vault::encrypt_snapshot(&vault, identity.to_string().expose_secret().to_owned())?,
            ),
            (
                "master.age",
                master::wrapped_identity(&identity, &password)?,
            ),
            (
                "agent-audit.age",
                workspace::encrypt(
                    &identity,
                    &serde_json::to_vec(&p.archive.audit).map_err(|e| e.to_string())?,
                )?,
            ),
        ];
        if let Some(d)=&p.archive.credentials {items.push(("credentials.age",d.encrypt(&identity)?));}
        for (name, value) in [
            ("host-pins.age", p.archive.host_pins),
            ("security.age", p.archive.security),
            ("attachments.age", p.archive.attachments),
        ] {
            if let Some(v) = value {
                items.push((
                    name,
                    workspace::encrypt(
                        &identity,
                        &serde_json::to_vec(&v).map_err(|e| e.to_string())?,
                    )?,
                ));
            }
        }
        // Preserve pre-migration/corrupt legacy metadata as ciphertext, with the new recovery master.
        let mut legacy = serde_json::Map::new();
        for name in ["catalog.json", "catalog.previous.json", "agent-audit.json"] {
            let path = self.directory.join(name);
            if path.exists() {
                legacy.insert(
                    name.into(),
                    json!(workspace::read_bytes(&path, 10_000_000)?),
                );
            }
        }
        if !legacy.is_empty() {
            vault::write_bytes_atomic(
                &self
                    .directory
                    .join(format!("legacy-recovery-{}.age", random()?)),
                &workspace::encrypt(
                    &identity,
                    &serde_json::to_vec(&legacy).map_err(|e| e.to_string())?,
                )?,
            )?;
        }
        self.workspace.invalidate_draft_gate();
        restore_transaction(&self.directory, &items, None)?;
        // Cleanup can run without opening the live session; recovery is still locked.
        let cleanup = Workspace::new(self.directory.clone());
        cleanup.activate(identity)?;
        let cleanup_result = cleanup.cleanup_legacy();
        cleanup.lock();
        cleanup_result?;
        self.workspace.clear_pending();
        Ok(())
    }
    pub fn import_package(&self, id: &str, replace: bool, vault: &Vault) -> Result<Value, String> {
        let _op = self.operation.lock().map_err(|_| "Import blockiert")?;
        let mut guard = self.pending.lock().map_err(|_| "Import blockiert")?;
        let p = guard.as_ref().ok_or("Serverpaket erneut auswählen")?;
        if p.id != id
            || p.deadline <= Instant::now()
            || p.archive.format != "it-organizer-server-package"
        {
            return Err("Importvorschau abgelaufen".into());
        }
        let mut current: Value = serde_json::from_str(
            &self
                .workspace
                .read_catalog()?
                .unwrap_or_else(|| "{\"version\":1,\"servers\":[],\"keys\":[]}".into()),
        )
        .map_err(|_| "Katalog ungültig")?;
        let mut incoming = p.archive.catalog.clone();
        let mut remap = std::collections::HashMap::new();
        for key in incoming["keys"].as_array_mut().ok_or("Schlüssel fehlen")? {
            let keys = current["keys"].as_array_mut().ok_or("Schlüssel fehlen")?;
            let old_id = key["id"].as_str().ok_or("Schlüssel-ID fehlt")?.to_owned();
            if let Some(existing) = keys.iter().find(|k| k["fingerprint"] == key["fingerprint"]) {
                remap.insert(
                    old_id,
                    existing["id"]
                        .as_str()
                        .ok_or("Schlüssel-ID fehlt")?
                        .to_owned(),
                );
            } else {
                let id = if keys.iter().any(|k| k["id"] == old_id) {
                    format!("key-{}", random()?)
                } else {
                    old_id.clone()
                };
                remap.insert(old_id, id.clone());
                key["id"] = id.into();
                keys.push(key.clone());
            }
        }
        for server in incoming["servers"].as_array_mut().ok_or("Server fehlt")? {
            if let Some(id) = server["keyId"].as_str().and_then(|id| remap.get(id)) {
                server["keyId"] = id.clone().into();
            }
            if let Some(repos) = server.get_mut("repositories").and_then(Value::as_array_mut) {
                for repo in repos {
                    if let Some(id) = repo["keyId"].as_str().and_then(|id| remap.get(id)) {
                        repo["keyId"] = id.clone().into();
                    }
                }
            }
        }
        let server = &incoming["servers"][0];
        let servers = current["servers"].as_array_mut().ok_or("Server fehlen")?;
        if servers.iter().any(|s| s["id"] == server["id"]) {
            if !replace {
                return Err("Server bereits vorhanden. Ersetzen ausdrücklich bestätigen.".into());
            }
            servers.retain(|s| s["id"] != server["id"]);
        }
        servers.push(server.clone());
        catalog::validate(&current.to_string())?;
        let mut attachments = self
            .workspace
            .read_json("attachments")?
            .unwrap_or(json!({}));
        if let Some(Value::Object(incoming)) = &p.archive.attachments {
            let map = attachments.as_object_mut().ok_or("Anhänge ungültig")?;
            for (id, value) in incoming {
                if map.get(id).is_some_and(|old| old != value) {
                    return Err(
                        "Anhang-ID existiert mit anderem Inhalt. Import abgebrochen.".into(),
                    );
                }
                map.insert(id.clone(), value.clone());
            }
        }
        let merged_catalog: catalog::Catalog =
            serde_json::from_value(current.clone()).map_err(|_| "Katalog ungültig")?;
        crate::attachments::validate_archive(&merged_catalog, Some(&attachments))?;
        self.workspace.write_json("attachments", &attachments)?;
        let before = vault.snapshot()?;
        let mut merged = before.clone();
        if let Some(v) = &p.archive.vault {
            let mut imported = v.clone();
            imported.remap_ids(&remap);
            merged.merge(&imported);
        }
        merged.validate_for_catalog(&merged_catalog)?;
        vault.replace_snapshot(merged)?;
        if let Some(d)=&p.archive.credentials {crate::credentials::merge(&self.workspace,d)?;}
        if let Err(e) = self.workspace.save_catalog(&current.to_string()) {
            if e == "APP_LOCKED" {
                return Err("Import durch Sperre abgebrochen. Nach Entsperren erneut importieren; bereits übernommene Schlüssel bleiben verschlüsselt erhalten.".into());
            }
            return Err(format!("Import als verschlüsselter Entwurf erhalten; die zugehörigen Schlüssel sind gesichert. Nach Entsperren erneut speichern: {e}"));
        }
        *guard = None;
        Ok(current)
    }
    pub fn inventory(&self)->Result<Value,String> {
        use sha2::{Digest,Sha256};
        let settings=self.workspace.read_json("backup-settings")?.unwrap_or(json!({}));
        let mut rows=vec![];
        let mut history=settings["history"].as_array().cloned().unwrap_or_default();
        if let Some(path)=settings["lastPath"].as_str() {if !history.iter().any(|v|v["path"]==path) {history.push(json!({"path":path,"created":settings["lastSuccess"]}));}}
        for item in history.iter().rev().take(100) {
            if let Some(path)=item["path"].as_str() {let metadata=fs::symlink_metadata(path).ok();rows.push(json!({"id":format!("{:x}",Sha256::digest(path.as_bytes())),"kind":"file","label":"Komplettsicherung","path":path,"created":item["created"],"available":metadata.is_some_and(|m|m.is_file()&&m.len()<=MAX_BACKUP)}));}
        }
        let previous=self.directory.join("catalog.previous.age");
        if let Ok(m)=fs::symlink_metadata(previous) {if m.is_file(){rows.push(json!({"id":"previous","kind":"previous","label":"Vorherige Katalogversion","created":m.modified().ok().and_then(|d|d.duration_since(UNIX_EPOCH).ok()).map(|d|d.as_secs()).unwrap_or(0),"available":true}));}}
        for entry in fs::read_dir(&self.directory).map_err(|_|"Rückfallkopien nicht lesbar")?.filter_map(Result::ok).take(1000) {
            let name=entry.file_name().to_string_lossy().to_string();
            if let Some(id)=name.strip_prefix(".restore-recovery-") {
                if id.len()==32 && id.bytes().all(|b|b.is_ascii_hexdigit()) && entry.file_type().is_ok_and(|t|t.is_dir()) {
                    if !["master.age","catalog.age","vault.age"].iter().any(|n|entry.path().join(n).exists()) {continue;}
                    let m=entry.metadata().map_err(|_|"Rückfallkopie nicht lesbar")?;
                    rows.push(json!({"id":id,"kind":"generation","label":"Arbeitsbereich vor Wiederherstellung / Migration","created":m.modified().ok().and_then(|d|d.duration_since(UNIX_EPOCH).ok()).map(|d|d.as_secs()).unwrap_or(0),"available":(["master.age","catalog.age","vault.age"].iter().all(|n|fs::symlink_metadata(entry.path().join(n)).is_ok_and(|m|m.is_file())))}));
                }
            }
        }
        Ok(json!(rows))
    }
    pub fn preview_local(&self,kind:&str,id:&str,password:String,vault:&Vault)->Result<Value,String> {
        let generation=self.generation_ticket();
        let item=self.inventory()?.as_array().and_then(|a|a.iter().find(|v|v["id"]==id&&v["kind"]==kind)).cloned().ok_or("Rückfallkopie fehlt")?;
        if item["available"]!=true {return Err("Sicherungsdatei nicht verfügbar".into());}
        if kind=="file" {return self.preview_at(&workspace::read_bytes(Path::new(item["path"].as_str().ok_or("Pfad fehlt")?),MAX_BACKUP)?,password,false,generation);}
        let _op=self.operation.try_lock().map_err(|_|"Eine Sicherung wird bereits geprüft")?;
        if self.retry.lock().map_err(|_|"Prüfung blockiert")?.is_some_and(|t|t>Instant::now()) {return Err("Bitte vor dem nächsten Versuch kurz warten".into());}
        *self.retry.lock().map_err(|_|"Prüfung blockiert")?=Some(Instant::now()+Duration::from_secs(2));
        let password=Zeroizing::new(password);
        let mut archive=if kind=="previous" {
            let mut a=self.snapshot(vault)?;
            let previous=self.workspace.with_key(|key|workspace::decrypt(key,&workspace::read_bytes(&self.directory.join("catalog.previous.age"),6_000_000)?))?;
            let prior:Value=serde_json::from_slice(&previous).map_err(|_|"Vorheriger Katalog beschädigt")?;
            if prior["keys"].as_array().is_none_or(|keys|keys.iter().any(|k|!a.catalog["keys"].as_array().is_some_and(|current|current.iter().any(|c|c["id"]==k["id"]&&c["fingerprint"]==k["fingerprint"])))) {return Err("Vorherige Schlüsselzuordnungen fehlen im aktuellen Bestand. Bitte eine Komplettsicherung verwenden.".into());}
            a.catalog=prior;a
        } else if kind=="generation" {
            let directory=self.directory.join(format!(".restore-recovery-{id}"));
            if !fs::symlink_metadata(&directory).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink()) {return Err("Ungültige Rückfallkopie".into());}
            let identity=master::recovery_identity(&directory.join("master.age"),&password)?;
            let old_vault=Vault::new(directory.join("vault.age"));
            old_vault.unlock(identity.to_string().expose_secret().to_owned(),false)?;
            let old=Arc::new(Workspace::new(directory.clone()));old.activate(identity)?;
            let a=Backups::new(directory,old.clone()).snapshot(&old_vault)?;
            old.lock();old_vault.lock();a
        } else {return Err("Unbekannte Rückfallkopie".into());};
        archive.created=item["created"].as_u64().unwrap_or(0);
        archive.app_version="Lokale Rückfallkopie".into();
        self.ensure_ticket(generation)?;
        self.accept_archive(archive,false,generation)
    }
    pub fn status(&self) -> Result<Value, String> {
        Ok(self
            .workspace
            .read_json("backup-settings")?
            .unwrap_or_else(|| json!({"enabled":false,"intervalHours":24,"retention":7}))
            .as_object()
            .map(|m| {
                let mut m = m.clone();
                m.remove("passphrase");
                m.remove("scheduleId");
                Value::Object(m)
            })
            .unwrap_or(json!({})))
    }
    pub fn note_success(&self, path: &Path) -> Result<(), String> {
        let mut value = self
            .workspace
            .read_json("backup-settings")?
            .unwrap_or(json!({}));
        remember_backup(&mut value,path);
        value["lastSuccess"] = time().into();
        value["lastPath"] = path.display().to_string().into();
        value["lastError"] = Value::Null;
        self.workspace.write_json("backup-settings", &value)
    }
    pub fn configure(
        &self,
        enabled: bool,
        interval: u64,
        retention: u64,
        directory: Option<PathBuf>,
        passphrase: String,
    ) -> Result<(), String> {
        if !(1..=720).contains(&interval) || !(1..=100).contains(&retention) {
            return Err("Sicherungsintervall oder Aufbewahrung ungültig".into());
        }
        let password = Zeroizing::new(passphrase);
        let mut value = self
            .workspace
            .read_json("backup-settings")?
            .unwrap_or(json!({}));
        if enabled {
            master::validate_passphrase(&password)?;
            let dir = directory.ok_or("Sicherungsordner fehlt")?;
            if !dir.is_dir() {
                return Err("Sicherungsordner fehlt".into());
            }
            value["directory"] = dir.display().to_string().into();
            if value["scheduleId"].as_str().is_none() {
                value["scheduleId"] = random()?.into();
            }
            value["passphrase"] = password.to_string().into();
        } else {
            value
                .as_object_mut()
                .ok_or("Einstellungen ungültig")?
                .remove("passphrase");
        }
        value["enabled"] = enabled.into();
        value["intervalHours"] = interval.into();
        value["retention"] = retention.into();
        value["nextDue"] = (time() + interval * 3600).into();
        self.workspace.write_json("backup-settings", &value)
    }
    pub fn scheduled(&self, vault: &Vault) -> Result<(), String> {
        let _op = self
            .operation
            .try_lock()
            .map_err(|_| "Sicherung bereits aktiv")?;
        let Some(mut settings) = self.workspace.read_json("backup-settings")? else {
            return Ok(());
        };
        if settings["enabled"] != true || settings["nextDue"].as_u64().unwrap_or(u64::MAX) > time()
        {
            return Ok(());
        }
        let dir = PathBuf::from(
            settings["directory"]
                .as_str()
                .ok_or("Sicherungsordner fehlt")?,
        );
        let password = Zeroizing::new(
            settings["passphrase"]
                .as_str()
                .ok_or("Sicherungs-Passphrase fehlt")?
                .to_owned(),
        );
        let result = (|| {
            let bytes = self.create(vault, password.to_string())?;
            let schedule_id = settings["scheduleId"]
                .as_str()
                .ok_or("Sicherungsplan-Kennung fehlt")?;
            if schedule_id.len() != 32 || !schedule_id.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("Sicherungsplan-Kennung ungültig".into());
            }
            let prefix = format!("it-organizer-auto-{schedule_id}-");
            let path = dir.join(format!("{prefix}{}-{}.itbackup", time(), random()?));
            vault::write_bytes_atomic(&path, &bytes)?;
            // Verify the bytes that actually reached the device before recording success or pruning.
            let reread = workspace::read_bytes(&path, MAX_BACKUP)?;
            let plain = crate::crypto::decrypt_password(&reread, &password)?;
            let _: Archive =
                serde_json::from_slice(&plain).map_err(|_| "Sicherungsprüfung fehlgeschlagen")?;
            let mut files = fs::read_dir(&dir)
                .map_err(|e| e.to_string())?
                .filter_map(Result::ok)
                .filter(|e| {
                    e.file_type().is_ok_and(|t| t.is_file())
                        && e.file_name().to_str().is_some_and(|n| {
                            n.strip_prefix(&prefix)
                                .and_then(|n| n.strip_suffix(".itbackup"))
                                .is_some_and(|n| {
                                    n.split_once('-').is_some_and(|(t, id)| {
                                        !t.is_empty()
                                            && t.bytes().all(|b| b.is_ascii_digit())
                                            && id.len() == 32
                                            && id.bytes().all(|b| b.is_ascii_hexdigit())
                                    })
                                })
                        })
                })
                .collect::<Vec<_>>();
            files.sort_by_key(|e| e.file_name());
            let remove = files
                .len()
                .saturating_sub(settings["retention"].as_u64().unwrap_or(7) as usize);
            for entry in files.into_iter().take(remove) {
                fs::remove_file(entry.path()).map_err(|e| e.to_string())?;
            }
            Ok::<_, String>(path)
        })();
        settings["nextDue"] =
            (time() + settings["intervalHours"].as_u64().unwrap_or(24) * 3600).into();
        match &result {
            Ok(path) => {
                remember_backup(&mut settings,path);
                settings["lastSuccess"] = time().into();
                settings["lastPath"] = path.display().to_string().into();
                settings["lastError"] = Value::Null;
            }
            Err(e) => settings["lastError"] = e.clone().into(),
        };
        self.workspace.write_json("backup-settings", &settings)?;
        result.map(|_| ())
    }
}
fn remember_backup(settings:&mut Value,path:&Path) {
    let mut history=settings["history"].as_array().cloned().unwrap_or_default();
    let path=path.display().to_string();history.retain(|v|v["path"]!=path);
    history.push(json!({"path":path,"created":time()}));
    if history.len()>100 {history.drain(..history.len()-100);}
    settings["history"]=json!(history);
}
fn catalog_diff(current:&Value,incoming:&Value)->Value {
    let mut result=json!({});
    for kind in ["servers","keys","templates"] {
        let empty=vec![];let before=current[kind].as_array().unwrap_or(&empty);let after=incoming[kind].as_array().unwrap_or(&empty);
        let names=|items:Vec<&Value>|items.into_iter().map(|v|v["name"].as_str().unwrap_or("Ohne Namen").to_string()).collect::<Vec<_>>();
        result[kind]=json!({"added":names(after.iter().filter(|v|!before.iter().any(|b|b["id"]==v["id"])).collect()),"removed":names(before.iter().filter(|v|!after.iter().any(|a|a["id"]==v["id"])).collect()),"changed":names(after.iter().filter(|v|before.iter().any(|b|b["id"]==v["id"]&&b!=*v)).collect())});
    }
    result
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    id: String,
    old_files: Vec<String>,
}
/// Atomically update selected workspace files while preserving all other encrypted state.
/// First setup and legacy migration use the same crash-recovery journal as a full restore.
pub(crate) fn update_workspace_transaction(
    directory: &Path,
    items: &[(&str, Vec<u8>)],
) -> Result<(), String> {
    update_workspace_transaction_inner(directory, items, None)
}
fn update_workspace_transaction_inner(
    directory: &Path,
    items: &[(&str, Vec<u8>)],
    fail_after: Option<usize>,
) -> Result<(), String> {
    recover_if_needed(directory)?;
    let mut complete = items.to_vec();
    for name in FILES {
        if !items.iter().any(|(n, _)| *n == name) && directory.join(name).exists() {
            complete.push((name, workspace::read_bytes(&directory.join(name), 32_000_000)?));
        }
    }
    match restore_transaction(directory, &complete, fail_after) {
        Ok(()) => Ok(()),
        Err(error) => {
            // Also roll back without restarting, so retrying setup uses the original state.
            // If storage is still unavailable, retain the journal for the next retry/startup.
            recover_if_needed(directory).map_err(|recovery| {
                format!("Einrichtung unterbrochen. Vorheriger Stand konnte noch nicht wiederhergestellt werden: {recovery}. Speicherplatz und Schreibrechte prüfen und erneut versuchen.")
            })?;
            Err(error)
        }
    }
}
fn restore_transaction(
    directory: &Path,
    items: &[(&str, Vec<u8>)],
    fail_after: Option<usize>,
) -> Result<(), String> {
    recover_if_needed(directory)?;
    let id = random()?;
    let staging = directory.join(format!(".restore-stage-{id}"));
    let recovery = directory.join(format!(".restore-recovery-{id}"));
    private_directory(&staging)?;
    private_directory(&recovery)?;
    let mut old_files = vec![];
    for name in FILES {
        let path = directory.join(name);
        if path.exists() {
            let bytes = workspace::read_bytes(&path, 32_000_000)?;
            vault::write_bytes_atomic(&recovery.join(name), &bytes)?;
            old_files.push(name.into());
        }
    }
    for (name, bytes) in items {
        if !FILES.contains(name) {
            return Err("Unbekannter Sicherungsbestandteil".into());
        }
        vault::write_bytes_atomic(&staging.join(name), bytes)?;
    }
    let journal = Journal { id, old_files };
    catalog::write_atomic(
        &directory.join("restore-journal.json"),
        &serde_json::to_string(&journal).map_err(|e| e.to_string())?,
    )?;
    for (index, (name, _)) in items.iter().enumerate() {
        let bytes = workspace::read_bytes(&staging.join(name), 32_000_000)?;
        vault::write_bytes_atomic(&directory.join(name), &bytes)?;
        if fail_after == Some(index) {
            return Err("Simulierter Abbruch".into());
        }
    }
    for name in FILES {
        if !items.iter().any(|(n, _)| *n == name) && directory.join(name).exists() {
            fs::remove_file(directory.join(name)).map_err(|e| e.to_string())?;
        }
    }
    fs::remove_file(directory.join("restore-journal.json")).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        fs::File::open(directory)
            .and_then(|f| f.sync_all())
            .map_err(|e| e.to_string())?;
    }
    let _ = fs::remove_dir_all(staging);
    Ok(())
}
pub fn recover_if_needed(directory: &Path) -> Result<(), String> {
    let path = directory.join("restore-journal.json");
    if !path.exists() {
        return Ok(());
    }
    let journal: Journal = serde_json::from_str(&catalog::read_limited(&path, 4096)?)
        .map_err(|_| "Wiederherstellungsjournal beschädigt")?;
    if journal.id.len() != 32
        || !journal.id.chars().all(|c| c.is_ascii_hexdigit())
        || journal
            .old_files
            .iter()
            .any(|f| !FILES.contains(&f.as_str()))
    {
        return Err("Ungültiges Wiederherstellungsjournal".into());
    }
    let recovery = directory.join(format!(".restore-recovery-{}", journal.id));
    // Load all previous bytes before replacing anything; repeatable after another interruption.
    let mut previous = vec![];
    for name in &journal.old_files {
        previous.push((
            name,
            workspace::read_bytes(&recovery.join(name), 32_000_000)
                .map_err(|_| "Die vorherige Fassung zur Wiederherstellung fehlt")?,
        ));
    }
    for (name, bytes) in previous {
        vault::write_bytes_atomic(&directory.join(name), &bytes)?;
    }
    for name in FILES {
        if !journal.old_files.iter().any(|f| f == name) && directory.join(name).exists() {
            fs::remove_file(directory.join(name)).map_err(|e| e.to_string())?;
        }
    }
    fs::remove_file(path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        fs::File::open(directory)
            .and_then(|f| f.sync_all())
            .map_err(|e| e.to_string())?;
    }
    let _ = fs::remove_dir_all(directory.join(format!(".restore-stage-{}", journal.id)));
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_workspace_transaction_preserves_unrelated_state_and_rolls_back_failures() {
        for failure in [None, Some(0), Some(1)] {
            let dir = tempfile::tempdir().unwrap();
            fs::write(dir.path().join("vault.age"), b"old-vault").unwrap();
            fs::write(dir.path().join("master.age"), b"old-master").unwrap();
            fs::write(dir.path().join("host-pins.age"), b"retained-pins").unwrap();
            let result = update_workspace_transaction_inner(
                dir.path(),
                &[("vault.age", b"new-vault".to_vec()), ("master.age", b"new-master".to_vec())],
                failure,
            );
            assert_eq!(result.is_err(), failure.is_some());
            assert_eq!(fs::read(dir.path().join("host-pins.age")).unwrap(), b"retained-pins");
            assert_eq!(fs::read(dir.path().join("vault.age")).unwrap(), if failure.is_some() { b"old-vault" } else { b"new-vault" });
            assert_eq!(fs::read(dir.path().join("master.age")).unwrap(), if failure.is_some() { b"old-master" } else { b"new-master" });
            assert!(!dir.path().join("restore-journal.json").exists());
        }
    }
    #[test]
    fn interrupted_fresh_setup_recovers_before_retry_and_keeps_the_new_key_usable() {
        let identity = age::x25519::Identity::generate();
        let password = "fresh-setup-passphrase";
        let items = [
            ("vault.age", Vault::encrypt_snapshot(&Document::empty(), identity.to_string().expose_secret().to_owned()).unwrap()),
            ("master.age", master::wrapped_identity(&identity, password).unwrap()),
        ];
        for failure in 0..items.len() {
            let dir = tempfile::tempdir().unwrap();
            // Simulate a process exiting before the normal in-process rollback runs.
            assert!(restore_transaction(dir.path(), &items, Some(failure)).is_err());
            let w = Arc::new(Workspace::new(dir.path().into()));
            let v = Vault::new(dir.path().join("vault.age"));
            let m = master::Master::new(dir.path().join("master.age"), w.clone());
            m.unlock(password.into(), true, &v).unwrap();
            assert!(m.allowed());
            assert!(!dir.path().join("restore-journal.json").exists());
            w.save_catalog(include_str!("../tests/catalog-fixture.json")).unwrap();
            m.lock();
            v.lock();
            m.unlock(password.into(), false, &v).unwrap();
            assert!(w.read_catalog().unwrap().unwrap().contains("apps-01"));
        }
    }
    #[test]
    fn interrupted_legacy_migration_preserves_originals_and_retries_successfully() {
        let dir = tempfile::tempdir().unwrap();
        let password = "legacy-setup-passphrase";
        let old = Vault::new(dir.path().join("keys.age"));
        old.unlock(password.into(), true).unwrap();
        let private = ssh_key::PrivateKey::random(&mut ssh_key::rand_core::OsRng, ssh_key::Algorithm::Ed25519).unwrap();
        let fingerprint = private.fingerprint(ssh_key::HashAlg::Sha256).to_string();
        old.store("legacy-test", &private).unwrap();
        fs::write(dir.path().join("catalog.json"), include_str!("../tests/catalog-fixture.json")).unwrap();
        let proof = master::proof_bytes(password).unwrap();
        vault::write_bytes_atomic(&dir.path().join("master.age"), &proof).unwrap();
        let w = Arc::new(Workspace::new(dir.path().into()));
        let identity = age::x25519::Identity::generate();
        let mut items = w.prepare_legacy_migration(&identity).unwrap();
        items.push(("vault.age", Vault::encrypt_snapshot(&old.snapshot().unwrap(), identity.to_string().expose_secret().to_owned()).unwrap()));
        items.push(("master.age", master::wrapped_identity(&identity, password).unwrap()));
        assert!(restore_transaction(dir.path(), &items, Some(1)).is_err());
        assert!(dir.path().join("keys.age").exists());
        assert!(dir.path().join("catalog.json").exists());
        assert_eq!(fs::read(dir.path().join("master.age")).unwrap(), proof);
        let v = Vault::new(dir.path().join("vault.age"));
        let m = master::Master::new(dir.path().join("master.age"), w.clone());
        m.unlock(password.into(), false, &v).unwrap();
        assert!(m.allowed());
        assert!(v.get("legacy-test", &fingerprint).is_ok());
        assert!(w.read_catalog().unwrap().unwrap().contains("apps-01"));
        assert!(!dir.path().join("keys.age").exists());
        assert!(!dir.path().join("catalog.json").exists());
        assert!(!dir.path().join("restore-journal.json").exists());
    }
    fn setup(dir: &Path) -> (Arc<Workspace>, Vault, crate::master::Master) {
        let w = Arc::new(Workspace::new(dir.into()));
        let v = Vault::new(dir.join("vault.age"));
        let m = crate::master::Master::new(dir.join("master.age"), w.clone());
        m.unlock("test-master-passphrase".into(), true, &v).unwrap();
        w.save_catalog(include_str!("../tests/catalog-fixture.json"))
            .unwrap();
        (w, v, m)
    }
    #[test]
    fn credentials_travel_only_in_encrypted_private_packages_and_restore() {
        let dir=tempfile::tempdir().unwrap();let (w,v,_m)=setup(dir.path());let b=Backups::new(dir.path().into(),w.clone());
        let c:Value=serde_json::from_str(&w.read_catalog().unwrap().unwrap()).unwrap();let sid=c["servers"][0]["id"].as_str().unwrap();
        let entry=crate::credentials::Entry{id:"credential-test".into(),name:"API Test".into(),kind:"token".into(),server_id:sid.into(),repository_id:"".into(),username:"deploy".into(),url:"".into(),secret:"fixture-secret-not-public".into()};
        crate::credentials::save(&w,entry).unwrap();
        assert!(!w.read_catalog().unwrap().unwrap().contains("fixture-secret"));
        for include in [false,true] {
            let bytes=b.create_package(&v,sid,include,"test-package-passphrase".into()).unwrap();
            let plain=crate::crypto::decrypt_password(&bytes,"test-package-passphrase").unwrap();
            let archive:Archive=serde_json::from_slice(&plain).unwrap();
            assert_eq!(archive.credentials.as_ref().map(|d|d.count()).unwrap_or(0),usize::from(include));
        }
        let bytes=b.create(&v,"test-backup-passphrase".into()).unwrap();
        let target=tempfile::tempdir().unwrap();let tw=Arc::new(Workspace::new(target.path().into()));let tb=Backups::new(target.path().into(),tw.clone());
        let preview=tb.preview(&bytes,"test-backup-passphrase".into()).unwrap();assert_eq!(preview["credentials"],1);
        tb.restore(preview["id"].as_str().unwrap(),"new-master-passphrase".into()).unwrap();let tv=Vault::new(target.path().join("vault.age"));let tm=master::Master::new(target.path().join("master.age"),tw.clone());tm.unlock("new-master-passphrase".into(),false,&tv).unwrap();
        assert_eq!(&*crate::credentials::reveal(&tw,"credential-test").unwrap(),"fixture-secret-not-public");
    }
    #[test]
    fn recovery_inventory_preview_diff_and_readonly_generations() {
        let dir=tempfile::tempdir().unwrap();let (w,v,_m)=setup(dir.path());let b=Backups::new(dir.path().into(),w.clone());
        let mut c:Value=serde_json::from_str(&w.read_catalog().unwrap().unwrap()).unwrap();c["servers"][0]["name"]="Renamed".into();w.save_catalog(&c.to_string()).unwrap();
        let before=fs::read(dir.path().join("catalog.age")).unwrap();
        assert!(b.inventory().unwrap().as_array().unwrap().iter().any(|r|r["kind"]=="previous"));
        let p=b.preview_local("previous","previous","".into(),&v).unwrap();assert_eq!(p["differences"]["servers"]["changed"].as_array().unwrap().len(),1);
        assert_eq!(before,fs::read(dir.path().join("catalog.age")).unwrap());
        let recovery=dir.path().join(".restore-recovery-0123456789abcdef0123456789abcdef");fs::create_dir(&recovery).unwrap();
        for name in ["master.age","catalog.age","vault.age"] {fs::copy(dir.path().join(name),recovery.join(name)).unwrap();}
        *b.retry.lock().unwrap()=None;
        let p=b.preview_local("generation","0123456789abcdef0123456789abcdef","test-master-passphrase".into(),&v).unwrap();assert_eq!(p["differences"]["servers"]["changed"],json!([]));
        assert_eq!(fs::read_dir(&recovery).unwrap().count(),3);assert_eq!(before,fs::read(dir.path().join("catalog.age")).unwrap());
        assert!(b.preview_local("generation","../../",String::new(),&v).is_err());
        let path=dir.path().join("saved.itbackup");fs::write(&path,b.create(&v,"test-backup-passphrase".into()).unwrap()).unwrap();b.note_success(&path).unwrap();assert!(b.inventory().unwrap().as_array().unwrap().iter().any(|r|r["kind"]=="file"&&r["available"]==true));fs::remove_file(path).unwrap();assert!(b.inventory().unwrap().as_array().unwrap().iter().any(|r|r["kind"]=="file"&&r["available"]==false));
    }
    #[test]
    fn complete_restore_encrypts_every_file_and_accepts_new_master() {
        let source = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        let (w, v, _) = setup(source.path());
        let b = Backups::new(source.path().into(), w.clone());
        w.write_json(
            "agent-audit",
            &json!([{"serverId":"apps-01","action":"test"}]),
        )
        .unwrap();
        let bytes = b.create(&v, "test-backup-passphrase".into()).unwrap();
        assert!(!bytes.windows(7).any(|w| w == b"apps-01"));
        std::fs::copy(
            source.path().join("master.age"),
            target.path().join("master.age"),
        )
        .unwrap();
        std::fs::write(target.path().join("vault.age"), b"corrupt encrypted vault").unwrap();
        let tw = Arc::new(Workspace::new(target.path().into()));
        let target_backup = Backups::new(target.path().into(), tw.clone());
        let p = target_backup
            .preview(&bytes, "test-backup-passphrase".into())
            .unwrap();
        // Reject an unusable new password before consuming the authenticated preview or mutating files.
        assert!(target_backup
            .restore(p["id"].as_str().unwrap(), "x".repeat(1025))
            .is_err());
        assert_eq!(
            std::fs::read(target.path().join("vault.age")).unwrap(),
            b"corrupt encrypted vault"
        );
        target_backup
            .restore(
                p["id"].as_str().unwrap(),
                "restored-master-passphrase".into(),
            )
            .unwrap();
        let tv = Vault::new(target.path().join("vault.age"));
        let tm = crate::master::Master::new(target.path().join("master.age"), tw.clone());
        tm.unlock("restored-master-passphrase".into(), false, &tv)
            .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&tw.read_catalog().unwrap().unwrap()).unwrap(),
            serde_json::from_str::<Value>(&w.read_catalog().unwrap().unwrap()).unwrap()
        );
        assert!(!target.path().join("catalog.json").exists());
        for entry in fs::read_dir(target.path()).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                assert!(!fs::read(entry.path())
                    .unwrap()
                    .windows(7)
                    .any(|b| b == b"apps-01"));
            }
        }
    }
    #[test]
    fn backup_preview_is_cleared_on_lock_and_expires_without_frontend() {
        let dir = tempfile::tempdir().unwrap();
        let (w, v, _) = setup(dir.path());
        let b = Backups::new(dir.path().into(), w);
        let bytes = b.create(&v, "test-backup-passphrase".into()).unwrap();
        let p = b.preview(&bytes, "test-backup-passphrase".into()).unwrap();
        b.clear();
        assert!(b
            .restore(
                p["id"].as_str().unwrap(),
                "restored-master-passphrase".into()
            )
            .is_err());
        assert!(b.pending.lock().unwrap().is_none());
    }
    #[test]
    fn scheduled_rotation_only_prunes_its_own_verified_backups() {
        let d = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let (w, v, _) = setup(d.path());
        let b = Backups::new(d.path().into(), w.clone());
        b.configure(
            true,
            1,
            1,
            Some(out.path().into()),
            "schedule-backup-passphrase".into(),
        )
        .unwrap();
        let unrelated = out
            .path()
            .join("it-organizer-auto-another-installation.itbackup");
        fs::write(&unrelated, b"unrelated").unwrap();
        for _ in 0..2 {
            let mut settings = w.read_json("backup-settings").unwrap().unwrap();
            settings["nextDue"] = 0.into();
            w.write_json("backup-settings", &settings).unwrap();
            b.scheduled(&v).unwrap();
        }
        assert!(unrelated.exists());
        assert_eq!(fs::read_dir(out.path()).unwrap().count(), 2);
        assert!(b.status().unwrap()["lastSuccess"].as_u64().is_some());
        assert!(b.status().unwrap().get("passphrase").is_none());
    }
    #[test]
    fn restore_rolls_back_all_files_after_interruption() {
        for failure in 0..3 {
            let d = tempfile::tempdir().unwrap();
            for name in FILES {
                fs::write(d.path().join(name), format!("old-{name}")).unwrap();
            }
            let next = FILES.map(|n| (n, format!("new-{n}").into_bytes()));
            assert!(restore_transaction(d.path(), &next, Some(failure)).is_err());
            recover_if_needed(d.path()).unwrap();
            recover_if_needed(d.path()).unwrap();
            for name in FILES {
                assert_eq!(
                    fs::read_to_string(d.path().join(name)).unwrap(),
                    format!("old-{name}")
                );
            }
        }
    }
    #[test]
    fn encrypted_server_package_keeps_only_related_keys_and_reports_preview_impact() {
        let source = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        let (w, v, _) = setup(source.path());
        let mut source_catalog: Value =
            serde_json::from_str(include_str!("../tests/catalog-fixture.json")).unwrap();
        let attachment_id = "0123456789abcdef0123456789abcdef";
        let attachment = json!({"id":attachment_id,"name":"runbook.txt","size":3});
        let server = &mut source_catalog["servers"][0];
        server["notes"][0]["attachments"] = json!([attachment.clone()]);
        server["notes"].as_array_mut().unwrap().push(json!({
            "id":"archived-note","title":"Previous runbook","archived":true,
            "text":"Retained instructions","source":"Manual","date":"22.10.2026",
            "attachments":[attachment]
        }));
        server["repositories"] = json!([{
            "id":"repo-apps","name":"Application","remote":"https://example.com/app.git",
            "path":"/srv/app","branch":"main","keyId":"key-admin","account":"git","notes":""
        }]);
        server["history"].as_array_mut().unwrap().push(json!({
            "text":"Runbook archived","date":"22.10.2026"
        }));
        w.save_catalog(&source_catalog.to_string()).unwrap();
        w.write_json("attachments", &json!({
            attachment_id:{"name":"runbook.txt","size":3,"bytes":[1,2,3]}
        })).unwrap();
        let b = Backups::new(source.path().into(), w);
        let bytes = b.create_package(
            &v, "srv-apps", true, "server-package-passphrase".into()
        ).unwrap();
        let (tw, tv, _) = setup(target.path());
        tw.save_catalog("{\"version\":1,\"servers\":[],\"keys\":[]}").unwrap();
        let tb = Backups::new(target.path().into(), tw.clone());
        let p = tb.preview_kind(&bytes, "server-package-passphrase".into(), true).unwrap();
        assert_eq!(p["serverId"], "srv-apps");
        assert_eq!(p["servers"], 1);
        assert_eq!(p["keys"], 2); // Both the server and repository key, without unrelated keys.
        assert_eq!(p["notes"], 2); // Includes archived notes.
        assert_eq!(p["repositories"], 1);
        assert_eq!(p["attachments"], 2); // Two note associations to one stored file.
        assert_eq!(p["history"], 2);
        assert_eq!(p["serverConflict"], false);
        assert_eq!(p["keyConflict"], false);
        assert_eq!(p["conflict"], false);
        let imported = tb.import_package(p["id"].as_str().unwrap(), false, &tv).unwrap();
        assert_eq!(imported["servers"].as_array().unwrap().len(), 1);
        assert_eq!(imported["keys"].as_array().unwrap().len(), 2);
        assert_eq!(tw.read_json("attachments").unwrap().unwrap().as_object().unwrap().len(), 1);

        // Server replacement consent must never be inferred from a key-only ID collision.
        for (server_conflict, key_conflict) in [(true, false), (false, true), (true, true)] {
            let mut existing = source_catalog.clone();
            if !server_conflict {
                existing["servers"][0]["id"] = json!("different-server-id");
                // A matching display name alone is not a server-package conflict.
                assert_eq!(existing["servers"][0]["name"], "apps-01");
            }
            if key_conflict {
                existing["keys"][0]["fingerprint"] = json!("SHA256:different-existing-key");
            }
            tw.save_catalog(&existing.to_string()).unwrap();
            let previewer = Backups::new(target.path().into(), tw.clone());
            let preview = previewer.preview_kind(
                &bytes, "server-package-passphrase".into(), true
            ).unwrap();
            assert_eq!(preview["serverConflict"], server_conflict);
            assert_eq!(preview["keyConflict"], key_conflict);
            assert_eq!(preview["conflict"], server_conflict || key_conflict);
            assert_eq!(preview["notes"], 2);
            assert_eq!(preview["repositories"], 1);
            assert_eq!(preview["attachments"], 2);
            assert_eq!(preview["history"], 2);
        }
    }
}
