//! Credentials never enter the public catalog or MCP tool responses.
use crate::{catalog, vault, workspace::{self,Workspace}};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use zeroize::{Zeroize,ZeroizeOnDrop,Zeroizing};
use age::x25519;
use std::{collections::HashSet,sync::Mutex,time::{Duration,Instant}};
use sha2::{Digest,Sha256};
use tauri::{Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;

#[derive(Clone,Serialize,Deserialize,Zeroize,ZeroizeOnDrop,PartialEq)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Entry {pub id:String,pub name:String,pub kind:String,pub server_id:String,pub repository_id:String,pub username:String,pub url:String,pub secret:String}
#[derive(Clone,Serialize,Deserialize,Zeroize,ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
pub struct Document {pub version:u8,pub entries:Vec<Entry>}
impl Document {
 pub fn empty()->Self {Self{version:1,entries:vec![]}}
 pub fn count(&self)->usize {self.entries.len()}
 pub fn validate(&self)->Result<(),String> {
  let mut ids=HashSet::new();
  if self.version!=1 || self.entries.len()>2000 {return Err("Zugangstresor zu groß oder unbekannte Version".into());}
  for e in &self.entries {
   if e.id.is_empty() || e.id.len()>100 || !ids.insert(&e.id) || e.name.trim().is_empty() || e.name.len()>200 || e.username.len()>500 || e.server_id.len()>100 || e.repository_id.len()>100 || e.secret.is_empty() || e.secret.len()>32768 || !["password","token","api-key"].contains(&e.kind.as_str()) {return Err("Ungültiger Zugang".into());}
   if !e.url.is_empty() {
    let u=url::Url::parse(&e.url).map_err(|_|"Ungültige Dienst-URL")?;
    if e.url.len()>4096 || !["https","http"].contains(&u.scheme()) || u.host_str().is_none() || !u.username().is_empty() || u.password().is_some() || u.query().is_some() || u.fragment().is_some() {return Err("Dienst-URL darf keine Zugangsdaten oder Parameter enthalten".into());}
   }
  }
  Ok(())
 }
 pub fn select(&self,id:&str)->Self {Self{version:1,entries:self.entries.iter().filter(|e|e.server_id==id).cloned().collect()}}
 pub fn merge(&mut self,other:&Self)->Result<(),String> {
  for e in &other.entries {
   if self.entries.iter().any(|old|{let mut candidate=e.clone();candidate.id=old.id.clone();old==&candidate}) {continue;}
   let mut next=e.clone();
   if self.entries.iter().any(|old|old.id==next.id) {let mut bytes=[0u8;16];getrandom::fill(&mut bytes).map_err(|_|"Zufallsquelle fehlt")?;next.id=bytes.iter().map(|b|format!("{b:02x}")).collect();}
   self.entries.push(next);
  }
  self.validate()
 }
 pub fn encrypt(&self,key:&x25519::Identity)->Result<Vec<u8>,String> {
  self.validate()?;
  let bytes=Zeroizing::new(serde_json::to_vec(self).map_err(|_|"Zugangstresor konnte nicht gespeichert werden")?);
  if bytes.len()>3_000_000 {return Err("Zugangstresor größer als 3 MB".into());}
  workspace::encrypt(key,&bytes)
 }
}
fn read(key:&x25519::Identity,w:&Workspace)->Result<Document,String> {
 let path=w.directory.join("credentials.age");
 if !path.exists() {return Ok(Document::empty());}
 let plain=workspace::decrypt(key,&workspace::read_bytes(&path,4_000_000)?)?;
 let doc:Document=serde_json::from_slice(&plain).map_err(|_|"Zugangstresor beschädigt")?;
 doc.validate()?;Ok(doc)
}
pub fn snapshot(w:&Workspace)->Result<Document,String> {w.with_key(|key|read(key,w))}
pub fn list(w:&Workspace)->Result<Value,String> {let d=snapshot(w)?;Ok(json!(d.entries.iter().map(|e|json!({"id":e.id,"name":e.name,"kind":e.kind,"serverId":e.server_id,"repositoryId":e.repository_id,"username":e.username,"url":e.url})).collect::<Vec<_>>()))}
pub fn save(w:&Workspace,mut entry:Entry)->Result<(),String> {
 let c:catalog::Catalog=serde_json::from_str(&w.read_catalog()?.ok_or("Katalog fehlt")?).map_err(|_|"Katalog ungültig")?;
 if !entry.server_id.is_empty() {
  let s=c.servers.iter().find(|s|s.id==entry.server_id).ok_or("Server fehlt")?;
  if !entry.repository_id.is_empty() && !s.repositories.iter().any(|r|r.id==entry.repository_id) {return Err("Git-Zuordnung fehlt".into());}
 } else if !entry.repository_id.is_empty() {return Err("Git-Zugang benötigt einen Server".into());}
 w.with_key(|key| {
  let mut d=read(key,w)?;
  if let Some(old)=d.entries.iter_mut().find(|old|old.id==entry.id) {
   if entry.secret.is_empty() {entry.secret=old.secret.clone();}
   *old=entry;
  } else {d.entries.push(entry);}
  vault::write_bytes_atomic(&w.directory.join("credentials.age"),&d.encrypt(key)?)
 })
}
pub fn merge(w:&Workspace,document:&Document)->Result<(),String> {w.with_key(|key|{let mut d=read(key,w)?;d.merge(document)?;vault::write_bytes_atomic(&w.directory.join("credentials.age"),&d.encrypt(key)?)})}
pub fn remove(w:&Workspace,id:&str)->Result<(),String> {w.with_key(|key|{let mut d=read(key,w)?;d.entries.retain(|e|e.id!=id);vault::write_bytes_atomic(&w.directory.join("credentials.age"),&d.encrypt(key)?)})}
pub fn reveal(w:&Workspace,id:&str)->Result<Zeroizing<String>,String> {let d=snapshot(w)?;let entry=d.entries.iter().find(|e|e.id==id).ok_or("Zugang fehlt")?;Ok(Zeroizing::new(entry.secret.clone()))}
#[derive(Default)]
pub struct Clipboard(pub Mutex<Option<([u8;32],Instant)>>);
impl Clipboard {
 pub fn copy(&self,app:&tauri::AppHandle,secret:&str)->Result<(),String> {
  let mut pending=self.0.lock().map_err(|_|"Zwischenablage blockiert")?;
  if !app.state::<std::sync::Arc<crate::master::Master>>().allowed() {return Err("APP_LOCKED".into());}
  app.clipboard().write_text(secret).map_err(|_|"Zwischenablage nicht verfügbar")?;
  *pending=Some((Sha256::digest(secret.as_bytes()).into(),Instant::now()+Duration::from_secs(30)));Ok(())
 }
 pub fn clear(&self,app:&tauri::AppHandle,force:bool) {
  let Ok(mut pending)=self.0.lock() else {return};
  if let Some((hash,deadline))=*pending {
   if !force && Instant::now()<deadline {return;}
   if let Ok(text)=app.clipboard().read_text() {let text=Zeroizing::new(text);if <[u8;32]>::from(Sha256::digest(text.as_bytes()))==hash {let _=app.clipboard().clear();}}
   *pending=None;
  }
 }
}
#[cfg(test)] mod tests {
 use super::*;
 fn entry()->Entry {Entry{id:"one".into(),name:"API".into(),kind:"token".into(),server_id:"".into(),repository_id:"".into(),username:"".into(),url:"https://example.com".into(),secret:"test-only-secret".into()}}
 #[test] fn encrypted_roundtrip_metadata_and_lock() {let t=tempfile::tempdir().unwrap();let w=Workspace::new(t.path().into());let key=x25519::Identity::generate();w.activate(key).unwrap();w.save_catalog("{\"version\":1,\"servers\":[],\"keys\":[]}").unwrap();save(&w,entry()).unwrap();assert!(!list(&w).unwrap().to_string().contains("test-only-secret"));assert!(!String::from_utf8_lossy(&std::fs::read(t.path().join("credentials.age")).unwrap()).contains("test-only-secret"));assert_eq!(&*reveal(&w,"one").unwrap(),"test-only-secret");let mut edit=entry();edit.secret.clear();edit.name="changed".into();save(&w,edit).unwrap();assert_eq!(&*reveal(&w,"one").unwrap(),"test-only-secret");w.lock();assert!(list(&w).is_err());assert!(reveal(&w,"one").is_err());}
 #[test] fn collisions_preserve_both_and_urls_reject_secrets() {let mut d=Document{version:1,entries:vec![entry()]};let mut other=d.clone();other.entries[0].secret="another".into();d.merge(&other).unwrap();assert_eq!(d.count(),2);assert_ne!(d.entries[0].id,d.entries[1].id);d.merge(&other).unwrap();assert_eq!(d.count(),2);d.entries[0].url="https://token@example.com".into();assert!(d.validate().is_err());}
}
