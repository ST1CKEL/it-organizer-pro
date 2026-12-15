use crate::{
    catalog::Catalog,
    workspace::{read_bytes, Workspace},
};
use serde_json::{json, Value};
use std::path::Path;
pub const MAX_FILE: u64 = 1_048_576;
const MAX_TOTAL: u64 = 5 * 1_048_576;
pub fn validate_archive(catalog: &Catalog, attachments: Option<&Value>) -> Result<(), String> {
    let mut total = 0u64;
    if let Some(value) = attachments {
        let map = value.as_object().ok_or("Anhänge ungültig")?;
        for (id, entry) in map {
            if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("Anhang-ID ungültig".into());
            }
            let bytes = entry["bytes"].as_array().ok_or("Anhanginhalt fehlt")?;
            if bytes.len() as u64 > MAX_FILE
                || bytes.iter().any(|b| !b.as_u64().is_some_and(|v| v <= 255))
                || entry["size"].as_u64() != Some(bytes.len() as u64)
            {
                return Err("Anhanginhalt ungültig oder zu groß".into());
            }
            total += bytes.len() as u64;
        }
        if total > MAX_TOTAL {
            return Err("Anhänge überschreiten insgesamt 5 MiB".into());
        }
    }
    for a in catalog
        .servers
        .iter()
        .flat_map(|s| &s.notes)
        .flat_map(|n| &n.attachments)
    {
        let stored = attachments
            .and_then(|v| v.get(&a.id))
            .ok_or("Ein Dokumentanhang fehlt in der Sicherung")?;
        if stored["size"].as_u64() != Some(a.size) || stored["name"] != a.name {
            return Err("Anhangzuordnung widersprüchlich".into());
        }
    }
    Ok(())
}
pub fn import(w: &Workspace, server: &str, note: &str, path: &Path) -> Result<Value, String> {
    let c: Catalog = serde_json::from_str(&w.read_catalog()?.ok_or("Katalog fehlt")?)
        .map_err(|_| "Katalog ungültig")?;
    if !c
        .servers
        .iter()
        .any(|s| s.id == server && s.notes.iter().any(|n| n.id == note))
    {
        return Err("Notiz zuerst speichern".into());
    }
    let bytes = zeroize::Zeroizing::new(read_bytes(path, MAX_FILE)?);
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("Dateiname ungültig")?;
    if name.len() > 255 || name.contains(['/', '\\']) || name.chars().any(char::is_control) {
        return Err("Dateiname ungültig".into());
    }
    let mut random = [0u8; 16];
    getrandom::fill(&mut random).map_err(|_| "Zufallsquelle fehlt")?;
    let id = random
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let mut all = w.read_json("attachments")?.unwrap_or(json!({}));
    all.as_object_mut().ok_or("Anhänge ungültig")?.insert(
        id.clone(),
        json!({"name":name,"size":bytes.len(),"bytes":&*bytes}),
    );
    validate_archive(&c, Some(&all))?;
    w.write_json("attachments", &all)?;
    Ok(json!({"id":id,"name":name,"size":bytes.len()}))
}
pub fn get(w: &Workspace, id: &str) -> Result<(String, zeroize::Zeroizing<Vec<u8>>), String> {
    let all = w.read_json("attachments")?.ok_or("Anhang fehlt")?;
    let item = all.get(id).ok_or("Anhang fehlt")?;
    let bytes =
        serde_json::from_value::<Vec<u8>>(item["bytes"].clone()).map_err(|_| "Anhang ungültig")?;
    if bytes.len() as u64 > MAX_FILE {
        return Err("Anhang zu groß".into());
    }
    Ok((
        item["name"].as_str().ok_or("Dateiname fehlt")?.to_owned(),
        zeroize::Zeroizing::new(bytes),
    ))
}
pub fn remove(w: &Workspace, id: &str) -> Result<(), String> {
    let c: Catalog = serde_json::from_str(&w.read_catalog()?.ok_or("Katalog fehlt")?)
        .map_err(|_| "Katalog ungültig")?;
    if c.servers
        .iter()
        .flat_map(|s| &s.notes)
        .flat_map(|n| &n.attachments)
        .any(|a| a.id == id)
    {
        return Err("Anhang zuerst aus der Notiz entfernen und speichern".into());
    }
    let mut all = w.read_json("attachments")?.unwrap_or(json!({}));
    all.as_object_mut().ok_or("Anhänge ungültig")?.remove(id);
    w.write_json("attachments", &all)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attachment_roundtrip_is_encrypted_and_mismatches_rejected() {
        let d = tempfile::tempdir().unwrap();
        let w = Workspace::new(d.path().into());
        w.activate(age::x25519::Identity::generate()).unwrap();
        w.save_catalog(include_str!("../tests/catalog-fixture.json"))
            .unwrap();
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/catalog-fixture.json")).unwrap();
        let file = d.path().join("test.txt");
        std::fs::write(&file, "private attachment fixture").unwrap();
        let meta = import(
            &w,
            fixture["servers"][0]["id"].as_str().unwrap(),
            fixture["servers"][0]["notes"][0]["id"].as_str().unwrap(),
            &file,
        )
        .unwrap();
        let id = meta["id"].as_str().unwrap();
        assert_eq!(
            get(&w, id).unwrap().1.as_slice(),
            b"private attachment fixture"
        );
        assert!(!std::fs::read(d.path().join("attachments.age"))
            .unwrap()
            .windows(18)
            .any(|b| b == b"private attachment"));
        let mut broken = fixture;
        broken["servers"][0]["notes"][0]["attachments"] = json!([meta]);
        let c: Catalog = serde_json::from_value(broken).unwrap();
        assert!(validate_archive(&c, None).is_err());
        w.lock();
        assert!(get(&w, id).is_err());
    }
}
