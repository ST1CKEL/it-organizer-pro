use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub const MAX_CATALOG_BYTES: u64 = 5_000_000;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub version: u8,
    pub servers: Vec<Server>,
    pub keys: Vec<Key>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub templates: Vec<Template>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Server {
    pub id: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub favorite: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub archived: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub owner: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reminders: Vec<Reminder>,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub protocol: String,
    pub project: String,
    pub environment: String,
    pub os: String,
    pub role: String,
    pub purpose: String,
    pub services: Vec<String>,
    pub network: String,
    #[serde(rename = "keyId")]
    pub key_id: String,
    pub evidence: String,
    pub source: String,
    pub notes: Vec<Note>,
    pub history: Vec<History>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repositories: Vec<Repository>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub id: String,
    pub name: String,
    pub fingerprint: String,
    pub r#type: String,
    pub purpose: String,
    pub created: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub archived: bool,
    #[serde(
        rename = "publicKey",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub public_key: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub archived: bool,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<Attachment>,
    pub source: String,
    pub date: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub size: u64,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct History {
    pub text: String,
    pub date: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Repository {
    pub id: String,
    pub name: String,
    pub remote: String,
    pub path: String,
    pub branch: String,
    #[serde(rename = "keyId")]
    pub key_id: String,
    pub account: String,
    pub notes: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Template {
    pub id: String, pub name: String, pub user: String, pub protocol: String, pub port: u16,
    pub project: String, pub environment: String, pub os: String, pub role: String,
    pub purpose: String, pub services: Vec<String>, pub network: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all="camelCase")]
pub struct Reminder {
    pub id: String, pub title: String, pub kind: String, pub due: String, pub owner: String,
    pub done: bool, pub repeat_days: u16,
}
pub fn valid_date(date: &str) -> bool {
    let parts: Vec<_> = date.split('-').collect();
    if parts.len()!=3 || parts[0].len()!=4 || parts[1].len()!=2 || parts[2].len()!=2 { return false; }
    let nums=parts.iter().map(|s|s.parse::<u32>()).collect::<Result<Vec<_>,_>>();
    let Ok(n)=nums else {return false};
    if n[0]<1970 || n[0]>9999 || !(1..=12).contains(&n[1]) {return false;}
    let leap=n[0]%4==0 && (n[0]%100!=0 || n[0]%400==0);
    let days=[31,if leap {29}else{28},31,30,31,30,31,31,30,31,30,31];
    n[2]>=1 && n[2]<=days[n[1] as usize-1]
}

pub fn validate(text: &str) -> Result<String, String> {
    if text.len() as u64 > MAX_CATALOG_BYTES {
        return Err("Die Katalogdatei ist größer als 5 MB.".into());
    }
    let catalog: Catalog = serde_json::from_str(text)
        .map_err(|_| "Die Datei enthält keinen gültigen Katalog (Version 1).")?;
    if catalog.version != 1 || catalog.servers.len() > 10000 || catalog.keys.len() > 10000 {
        return Err("Nicht unterstützter Katalogumfang oder Dateiversion.".into());
    }
    let mut template_ids=HashSet::new();
    if catalog.templates.len()>500 {return Err("Zu viele Vorlagen".into());}
    for t in &catalog.templates {
        if t.id.is_empty() || !template_ids.insert(&t.id) || t.name.trim().is_empty() || t.name.len()>200 || t.port==0 || !["SSH","RDP","HTTPS"].contains(&t.protocol.as_str()) || t.services.len()>100 {return Err("Ungültige Servervorlage".into());}
    }
    let mut keys = HashSet::new();
    let mut fingerprints = HashSet::new();
    for key in &catalog.keys {
        if !key.public_key.is_empty() {
            let public = ssh_key::PublicKey::from_openssh(&key.public_key)
                .map_err(|_| "Ungültiger öffentlicher SSH-Schlüssel")?;
            if public.fingerprint(ssh_key::HashAlg::Sha256).to_string() != key.fingerprint {
                return Err(
                    "Fingerprint stimmt nicht mit dem öffentlichen Schlüssel überein.".into(),
                );
            }
        }
        if key.id.is_empty() || !keys.insert(&key.id) || !fingerprints.insert(&key.fingerprint) {
            return Err("Doppelte oder fehlende Schlüsselkennung.".into());
        }
    }
    let mut servers = HashSet::new();
    for server in &catalog.servers {
        let mut reminder_ids=HashSet::new();
        if server.owner.len()>200 || server.reminders.len()>100 {return Err("Zu viele Termine oder Verantwortlicher zu lang".into());}
        for r in &server.reminders {
            if r.id.is_empty() || !reminder_ids.insert(&r.id) || r.title.trim().is_empty() || r.title.len()>200 || r.owner.len()>200 || !valid_date(&r.due) || r.repeat_days>3650 || !["maintenance","access","rotation"].contains(&r.kind.as_str()) {return Err("Ungültiger Wartungstermin".into());}
        }
        let mut note_ids = HashSet::new();
        for note in &server.notes {
            if note.id.is_empty() || !note_ids.insert(&note.id) || note.attachments.len() > 100 {
                return Err("Ungültige Dokumentation".into());
            }
            for a in &note.attachments {
                if a.id.len() != 32
                    || !a.id.bytes().all(|b| b.is_ascii_hexdigit())
                    || a.name.is_empty()
                    || a.name.len() > 255
                    || a.name.contains(['/', '\\'])
                    || a.name.chars().any(char::is_control)
                    || a.size > 1_048_576
                {
                    return Err("Ungültiger Dokumentanhang".into());
                }
            }
        }
        let mut repository_ids = HashSet::new();
        for repo in &server.repositories {
            if repo.id.is_empty()
                || repo.name.trim().is_empty()
                || !repository_ids.insert(&repo.id)
                || (!repo.key_id.is_empty() && !keys.contains(&repo.key_id))
                || (!repo.path.is_empty() && !repo.path.starts_with('/'))
                || repo.path.chars().any(char::is_control)
                || repo.remote.chars().any(char::is_control)
                || (repo.remote.is_empty() && repo.path.is_empty())
            {
                return Err("Ungültiges Git-Repository.".into());
            }
            if !repo.remote.is_empty() {
                if (repo.remote.contains("://")
                    && !repo.remote.starts_with("https://")
                    && !repo.remote.starts_with("ssh://"))
                    || repo.remote.contains(['?', '#'])
                {
                    return Err("Nicht unterstützte oder mit Parametern versehene Git-URL.".into());
                }
                if repo.remote.starts_with("https://") || repo.remote.starts_with("ssh://") {
                    let url =
                        url::Url::parse(&repo.remote).map_err(|_| "Ungültige Repository-URL")?;
                    if url.password().is_some()
                        || (url.scheme() == "https" && !url.username().is_empty())
                        || url.host_str().is_none()
                        || url.query().is_some()
                        || url.fragment().is_some()
                    {
                        return Err(
                            "Repository-URLs dürfen keine Tokens oder Passwörter enthalten.".into(),
                        );
                    }
                } else if repo.remote.contains(char::is_whitespace)
                    || !repo.remote.contains(':')
                    || repo.remote.starts_with('-')
                {
                    return Err("Ungültige Repository-URL.".into());
                }
            }
        }
        if server.id.is_empty()
            || !servers.insert(&server.id)
            || server.port == 0
            || !["SSH", "RDP", "HTTPS"].contains(&server.protocol.as_str())
            || !["documented", "suggested"].contains(&server.evidence.as_str())
            || (!server.key_id.is_empty() && !keys.contains(&server.key_id))
        {
            return Err("Ungültiger Server oder beschädigte Schlüsselzuordnung.".into());
        }
    }
    serde_json::to_string_pretty(&catalog)
        .map_err(|_| "Der Katalog konnte nicht serialisiert werden.".into())
}

pub fn metadata_only(text: &str) -> Result<String, String> {
    let mut c: Catalog = serde_json::from_str(&validate(text)?).map_err(|_| "Katalog ungültig")?;
    for server in &mut c.servers {
        for note in &mut server.notes {
            note.attachments.clear();
        }
    }
    serde_json::to_string_pretty(&c).map_err(|e| e.to_string())
}
pub fn read_limited(path: &Path, limit: u64) -> Result<String, String> {
    let bytes = crate::workspace::read_bytes(path, limit)?;
    String::from_utf8(bytes).map_err(|_| "Die Datei muss UTF-8-Text enthalten.".into())
}

pub fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let parent = path.parent().ok_or("Ungültiger Dateipfad.")?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temp.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
    }
    temp.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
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

pub fn save(path: &Path, text: &str) -> Result<(), String> {
    let normalized = validate(text)?;
    if path.exists() {
        let old = read_limited(path, MAX_CATALOG_BYTES)?;
        // Keep the previous file before replacing anything, including during recovery.
        write_atomic(&path.with_file_name("catalog.previous.json"), &old)?;
    }
    write_atomic(path, &normalized)
}

pub fn catalog_path(dir: &Path) -> PathBuf {
    dir.join("catalog.json")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn catalog() -> String {
        include_str!("../tests/catalog-fixture.json").to_string()
    }
    #[test]
    fn reminders_dates_and_safe_templates_validate() {
        assert!(!valid_date("2026-02-29"));assert!(valid_date("2028-02-29"));assert!(!valid_date("2026-13-01"));
        let mut c:serde_json::Value=serde_json::from_str(&catalog()).unwrap();
        c["servers"][0]["archived"]=true.into();c["servers"][0]["owner"]="Martin".into();
        c["servers"][0]["reminders"]=serde_json::json!([{"id":"r1","title":"Review","kind":"access","due":"2026-10-22","owner":"Martin","repeatDays":30,"done":false}]);
        assert!(validate(&c.to_string()).is_ok());c["servers"][0]["reminders"][0]["due"]="2026-02-31".into();assert!(validate(&c.to_string()).is_err());
    }
    #[test]
    fn favorites_are_optional_and_survive_normalization() {
        let mut value: serde_json::Value = serde_json::from_str(&catalog()).unwrap();
        assert!(validate(&value.to_string()).is_ok());
        value["servers"][0]["favorite"] = true.into();
        let normalized: serde_json::Value = serde_json::from_str(&validate(&value.to_string()).unwrap()).unwrap();
        assert_eq!(normalized["servers"][0]["favorite"], true);
        value["servers"][0]["favorite"] = "true".into();
        assert!(validate(&value.to_string()).is_err());
    }
    #[test]
    fn native_roundtrip_retains_relationships() {
        let dir = tempfile::tempdir().unwrap();
        let path = catalog_path(dir.path());
        save(&path, &catalog()).unwrap();
        let loaded = read_limited(&path, MAX_CATALOG_BYTES).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&loaded).unwrap(),
            serde_json::from_str::<serde_json::Value>(&catalog()).unwrap()
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }
    #[test]
    fn invalid_save_preserves_current_and_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = catalog_path(dir.path());
        save(&path, &catalog()).unwrap();
        save(&path, &catalog()).unwrap();
        let before = fs::read(&path).unwrap();
        let backup = fs::read(dir.path().join("catalog.previous.json")).unwrap();
        assert!(save(&path, "{\"version\":1}").is_err());
        assert_eq!(before, fs::read(&path).unwrap());
        assert_eq!(
            backup,
            fs::read(dir.path().join("catalog.previous.json")).unwrap()
        );
    }
    #[test]
    fn replacement_retains_previous_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let path = catalog_path(dir.path());
        save(&path, &catalog()).unwrap();
        let mut changed: serde_json::Value = serde_json::from_str(&catalog()).unwrap();
        changed["servers"][0]["name"] = "renamed".into();
        save(&path, &changed.to_string()).unwrap();
        assert!(fs::read_to_string(&path).unwrap().contains("renamed"));
        assert!(
            !fs::read_to_string(dir.path().join("catalog.previous.json"))
                .unwrap()
                .contains("renamed")
        );
    }
    #[test]
    fn malformed_relations_and_private_fields_are_rejected() {
        let mut broken: serde_json::Value = serde_json::from_str(&catalog()).unwrap();
        broken["servers"][0]["keyId"] = "missing".into();
        assert!(validate(&broken.to_string()).is_err());
        let mut secret: serde_json::Value = serde_json::from_str(&catalog()).unwrap();
        secret["keys"][0]["privateKey"] = "not-accepted".into();
        assert!(validate(&secret.to_string()).is_err());
    }
    #[test]
    fn read_limits_and_invalid_utf8_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("file");
        fs::write(&path, "12345").unwrap();
        assert!(read_limited(&path, 4).is_err());
        fs::write(&path, [0xff, 0xfe]).unwrap();
        assert!(read_limited(&path, 100).is_err());
    }
}
