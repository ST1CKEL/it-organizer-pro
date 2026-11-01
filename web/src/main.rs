#[path = "../../src-tauri/src/agent.rs"]
mod agent;
#[path = "../../src-tauri/src/backup.rs"]
mod backup;
#[path = "../../src-tauri/src/catalog.rs"]
mod catalog;
#[path = "../../src-tauri/src/master.rs"]
mod master;
#[path = "../../src-tauri/src/vault.rs"]
mod vault;
use axum::{
    extract::{DefaultBodyLimit, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;
struct Runtime {
    token: String,
    password: Zeroizing<String>,
}
struct App {
    data: PathBuf,
    runtime: PathBuf,
    origin: String,
    master: master::Master,
    vault: Arc<vault::Vault>,
    backups: backup::Backups,
    broker: Arc<agent::Broker>,
    session: Mutex<Option<Runtime>>,
    operation: Mutex<()>,
    failures: Mutex<(u32, Instant)>,
    setup_digest: Option<String>,
}
fn random() -> String {
    let mut b = [0; 32];
    getrandom::fill(&mut b).expect("Zufallsquelle");
    b.iter().map(|b| format!("{b:02x}")).collect()
}
fn digest(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn text<'a>(args: &'a Value, name: &str) -> &'a str {
    args[name].as_str().unwrap_or("")
}
fn file(name: &str, bytes: &[u8], mime: &str) -> Value {
    json!({"file":{"name":name,"base64":STANDARD.encode(bytes),"mime":mime}})
}
impl App {
    fn authenticated(&self, headers: &HeaderMap) -> bool {
        if !self.master.allowed() {
            self.vault.lock();
            self.broker.revoke_all();
            if let Ok(mut s) = self.session.lock() {
                *s = None;
            }
            return false;
        }
        let cookie = headers
            .get(header::COOKIE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        let supplied = cookie
            .split(';')
            .filter_map(|s| s.trim().strip_prefix("it_organizer_session="))
            .next()
            .unwrap_or("");
        self.session
            .lock()
            .ok()
            .and_then(|s| {
                s.as_ref()
                    .map(|s| bool::from(s.token.as_bytes().ct_eq(supplied.as_bytes())))
            })
            .unwrap_or(false)
    }
    fn persist(&self) -> Result<(), String> {
        let session = self.session.lock().map_err(|_| "Sitzung blockiert")?;
        let s = session.as_ref().ok_or("APP_LOCKED")?;
        let bytes = self.backups.create(&self.vault, s.password.to_string())?;
        vault::write_bytes_atomic(&self.data.join("workspace.itbackup"), &bytes)
    }
    fn invoke(&self, command: &str, args: &Value) -> Result<Value, String> {
        match command {
            "app_info" => Ok(
                json!({"version":"0.3.0","catalogPath":"Verschlüsselter Web-Arbeitsbereich","web":true}),
            ),
            "load_catalog" => Ok(json!(catalog::read_limited(
                &self.runtime.join("catalog.json"),
                catalog::MAX_CATALOG_BYTES
            )?)),
            "save_catalog" => {
                catalog::save(&self.runtime.join("catalog.json"), text(args, "json"))?;
                self.persist()?;
                Ok(Value::Null)
            }
            "vault_status" => {
                self.backups.expire();
                self.vault.status()
            }
            "vault_unlock" => {
                let s = self.session.lock().map_err(|_| "Sitzung fehlt")?;
                let password = &s.as_ref().ok_or("APP_LOCKED")?.password;
                if text(args, "passphrase") != password.as_str() {
                    return Err("Verwende die zentrale Master-Passphrase.".into());
                }
                self.vault.unlock(password.to_string(), false)?;
                Ok(Value::Null)
            }
            "vault_lock" => {
                self.broker.revoke_all();
                self.vault.lock();
                Ok(Value::Null)
            }
            "import_ssh_key" => {
                let source = Zeroizing::new(text(args, "text").to_owned());
                if source.len() > 500000 {
                    return Err("Schlüsseldatei zu groß".into());
                }
                let private = if args["private"] == true {
                    Some(vault::parse_private(&source, text(args, "passphrase"))?)
                } else {
                    None
                };
                let public = if let Some(k) = &private {
                    k.public_key().clone()
                } else {
                    ssh_key::PublicKey::from_openssh(&source)
                        .map_err(|_| "Ungültiger öffentlicher Schlüssel")?
                };
                let c: catalog::Catalog = serde_json::from_str(&catalog::read_limited(
                    &self.runtime.join("catalog.json"),
                    catalog::MAX_CATALOG_BYTES,
                )?)
                .map_err(|_| "Katalog ungültig")?;
                let mut meta = vault::key_metadata(&public);
                let fp = meta["fingerprint"].as_str().unwrap();
                if let Some(id) = args["expectedKeyId"].as_str() {
                    if !c.keys.iter().any(|k| k.id == id && k.fingerprint == fp) {
                        return Err(
                            "Der Schlüssel passt nicht zum ausgewählten Fingerprint.".into()
                        );
                    }
                }
                let id = c
                    .keys
                    .iter()
                    .find(|k| k.fingerprint == fp)
                    .map(|k| k.id.clone())
                    .unwrap_or_else(|| format!("key-{}", random()));
                if let Some(k) = private {
                    self.vault.store(&id, &k)?;
                    self.persist()?;
                }
                meta["id"] = id.into();
                meta["name"] = text(args, "filename")
                    .chars()
                    .take(100)
                    .collect::<String>()
                    .into();
                meta["privateStored"] = args["private"].clone();
                Ok(meta)
            }
            "export_private_key" => {
                let c: catalog::Catalog = serde_json::from_str(&catalog::read_limited(
                    &self.runtime.join("catalog.json"),
                    catalog::MAX_CATALOG_BYTES,
                )?)
                .map_err(|_| "Katalog ungültig")?;
                let key = c
                    .keys
                    .iter()
                    .find(|k| k.id == text(args, "keyId"))
                    .ok_or("Schlüssel fehlt")?;
                let bytes = self.vault.export_encrypted_key(
                    &key.id,
                    &key.fingerprint,
                    text(args, "passphrase").into(),
                )?;
                Ok(file(
                    "id_export_openssh",
                    bytes.as_bytes(),
                    "application/octet-stream",
                ))
            }
            "create_full_backup" => Ok(file(
                "it-organizer-pro.itbackup",
                &self
                    .backups
                    .create(&self.vault, text(args, "passphrase").into())?,
                "application/octet-stream",
            )),
            "preview_full_backup" => {
                let bytes = STANDARD
                    .decode(text(args, "base64"))
                    .map_err(|_| "Ungültige Sicherungsdatei")?;
                self.backups
                    .preview(&bytes, text(args, "passphrase").into())
            }
            "discard_full_backup" => {
                self.backups.discard(text(args, "id"));
                Ok(Value::Null)
            }
            "restore_full_backup" => {
                let password = Zeroizing::new(text(args, "newMaster").to_owned());
                self.broker.revoke_all();
                self.vault.lock();
                self.backups
                    .restore(text(args, "id"), password.to_string())?;
                self.vault.unlock(password.to_string(), false)?;
                let archive = self.backups.create(&self.vault, password.to_string())?;
                backup::commit_workspace(&self.data, archive, master::proof_bytes(&password)?)?;
                self.master.lock();
                self.vault.lock();
                *self.session.lock().map_err(|_| "Sitzung fehlt")? = None;
                self.broker.reload_audit();
                Ok(Value::Null)
            }
            "agent_state" => Ok(self.broker.state()),
            "create_agent_grant" => {
                let scopes: Vec<String> = serde_json::from_value(args["scopes"].clone())
                    .map_err(|_| "Ungültige Werkzeuge")?;
                let result = self.broker.create(
                    text(args, "serverId").into(),
                    text(args, "label").into(),
                    args["minutes"].as_u64().unwrap_or(5),
                    scopes,
                    std::env::current_exe().map_err(|e| e.to_string())?,
                )?;
                let token = self.broker.web_token(text(&result, "id"))?;
                let endpoint = format!("{}/it-organizer/mcp", self.origin);
                let codex=format!("[mcp_servers.it_organizer]\nurl = {}\nhttp_headers = {{ Authorization = {} }}\n",serde_json::to_string(&endpoint).unwrap(),serde_json::to_string(&format!("Bearer {token}")).unwrap());
                Ok(
                    json!({"id":result["id"],"remote":true,"codex":codex,"claude":{"mcpServers":{"it-organizer":{"type":"http","url":endpoint,"headers":{"Authorization":format!("Bearer {token}")}}}}}),
                )
            }
            "revoke_agent_grant" => {
                self.broker.revoke(text(args, "id"));
                Ok(Value::Null)
            }
            "decide_agent_request" => {
                self.broker
                    .decide(text(args, "id"), args["allow"] == true)?;
                Ok(Value::Null)
            }
            _ => Err("Unbekannte Aktion".into()),
        }
    }
}
fn response(status: StatusCode, value: Value) -> Response {
    (status, [(header::CACHE_CONTROL, "no-store")], Json(value)).into_response()
}
async fn invoke(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    Json(input): Json<Value>,
) -> Response {
    if headers.get("x-it-organizer").and_then(|h| h.to_str().ok()) != Some("1")
        || headers.get(header::ORIGIN).and_then(|h| h.to_str().ok()) != Some(app.origin.as_str())
    {
        return response(
            StatusCode::FORBIDDEN,
            json!({"error":"Ungültiger Anfrageursprung"}),
        );
    }
    let command = input["command"].as_str().unwrap_or("").to_owned();
    let args = input["args"].clone();
    let result=tokio::task::spawn_blocking(move||{
  let _guard=app.operation.lock().map_err(|_|(StatusCode::SERVICE_UNAVAILABLE,"Arbeitsbereich blockiert".to_string()))?;
  if command=="master_status"{return Ok((json!({"value":{"exists":app.master.exists(),"unlocked":app.authenticated(&headers),"existingVault":app.master.exists(),"web":true}}),None))}
  if command=="master_unlock"{
   let mut failures=app.failures.lock().map_err(|_|(StatusCode::SERVICE_UNAVAILABLE,"Anmeldung blockiert".into()))?;
   if failures.1.elapsed()>Duration::from_secs(60){*failures=(0,Instant::now())}
   if failures.0>=8{return Err((StatusCode::TOO_MANY_REQUESTS,"Zu viele Anmeldeversuche. Bitte eine Minute warten.".into()))}
   failures.0+=1;
   let create=args["create"]==true;let password=Zeroizing::new(text(&args,"passphrase").to_owned());
   if create{
    let expected=app.setup_digest.as_deref().ok_or((StatusCode::FORBIDDEN,"Einrichtung ist nicht freigegeben".into()))?;
    if !bool::from(expected.as_bytes().ct_eq(digest(text(&args,"setupCode")).as_bytes())){return Err((StatusCode::FORBIDDEN,"Einrichtungscode ungültig".into()))}
   }
   if !create{app.master.verify(&password).map_err(|_|(StatusCode::UNAUTHORIZED,"Master-Passphrase falsch".into()))?;}
   app.master.lock();app.broker.revoke_all();app.vault.lock();*app.session.lock().unwrap()=None;
   if app.master.exists()&&app.data.join("workspace.itbackup").exists(){
    // Decrypt the persisted archive before authenticating. Runtime files live only on tmpfs.
    let bytes=fs::read(app.data.join("workspace.itbackup")).map_err(|_|(StatusCode::INTERNAL_SERVER_ERROR,"Arbeitsbereich nicht lesbar".into()))?;
    let p=app.backups.preview(&bytes,password.to_string()).map_err(|_|(StatusCode::UNAUTHORIZED,"Master-Passphrase falsch oder Arbeitsbereich beschädigt.".into()))?;
    app.backups.restore(text(&p,"id"),password.to_string()).map_err(|e|(StatusCode::INTERNAL_SERVER_ERROR,e))?;
   }
   app.master.unlock(password.to_string(),create,&app.vault).map_err(|e|(StatusCode::UNAUTHORIZED,e))?;
   if !app.runtime.join("catalog.json").exists(){catalog::save(&app.runtime.join("catalog.json"),r#"{"version":1,"servers":[],"keys":[]}"#).map_err(|e|(StatusCode::INTERNAL_SERVER_ERROR,e))?;}
   let token=random();*app.session.lock().unwrap()=Some(Runtime{token:token.clone(),password});
   app.persist().map_err(|e|(StatusCode::INTERNAL_SERVER_ERROR,e))?;failures.0=0;
   let secure=if app.origin.starts_with("https:"){ "; Secure" }else{""};
   return Ok((json!({"value":null}),Some(format!("it_organizer_session={token}; Path=/it-organizer/; HttpOnly; SameSite=Strict; Max-Age=900{secure}"))))
  }
  if !app.authenticated(&headers){return Err((StatusCode::UNAUTHORIZED,"APP_LOCKED".into()))}
  if command=="master_lock"{app.master.lock();app.broker.revoke_all();app.vault.lock();*app.session.lock().unwrap()=None;return Ok((json!({"value":null}),Some("it_organizer_session=; Path=/it-organizer/; HttpOnly; SameSite=Strict; Max-Age=0; Secure".into())))}
  let value=app.invoke(&command,&args).map_err(|e|(StatusCode::BAD_REQUEST,e))?;
  Ok((if value.get("file").is_some(){value}else{json!({"value":value})},None))
 }).await;
    match result {
        Ok(Ok((value, cookie))) => {
            let mut r = response(StatusCode::OK, value);
            if let Some(cookie) = cookie {
                if let Ok(v) = HeaderValue::from_str(&cookie) {
                    r.headers_mut().insert(header::SET_COOKIE, v);
                }
            }
            r
        }
        Ok(Err((status, error))) => response(status, json!({"error":error})),
        Err(_) => response(
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error":"Interner Fehler"}),
        ),
    }
}
async fn mcp(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    Json(input): Json<Value>,
) -> Response {
    if let Some(origin) = headers.get(header::ORIGIN) {
        if origin.to_str().ok() != Some(app.origin.as_str()) {
            return response(
                StatusCode::FORBIDDEN,
                json!({"error":"Ungültiger Ursprung"}),
            );
        }
    }
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .unwrap_or("")
        .to_owned();
    if !app.master.allowed() || !app.broker.web_authorized(&token) {
        return response(
            StatusCode::UNAUTHORIZED,
            json!({"error":"Freigabe abgelaufen oder widerrufen"}),
        );
    }
    if input.get("id").is_none() {
        return StatusCode::ACCEPTED.into_response();
    }
    let result = tokio::task::spawn_blocking(move || {
        let value = app.broker.web_rpc(&token, &input);
        if let Ok(_guard) = app.operation.lock() {
            if app.master.allowed() {
                let _ = app.persist();
            }
        }
        value
    })
    .await;
    match result {
        Ok(value) => response(StatusCode::OK, value),
        Err(_) => response(
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error":"MCP-Anfrage fehlgeschlagen"}),
        ),
    }
}
#[tokio::main]
async fn main() {
    let data = PathBuf::from(std::env::var("IT_ORGANIZER_DATA").unwrap_or("/data".into()));
    let runtime =
        PathBuf::from(std::env::var("IT_ORGANIZER_RUNTIME").unwrap_or("/run/organizer".into()));
    for dir in [&data, &runtime] {
        fs::create_dir_all(dir).expect("Datenverzeichnis");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).expect("Verzeichnisrechte")
        }
    }
    backup::recover_if_needed(&data).expect("Persistente Wiederherstellung");
    backup::recover_if_needed(&runtime).expect("Temporäre Wiederherstellung");
    let vault = Arc::new(vault::Vault::new(runtime.join("keys.age")));
    let broker = Arc::new(agent::Broker::new(
        runtime.join("catalog.json"),
        vault.clone(),
        runtime.clone(),
        Arc::new(|| {}),
    ));
    let app = Arc::new(App {
        master: master::Master::new(data.join("master.age")),
        backups: backup::Backups::new(runtime.clone()),
        broker,
        vault,
        data,
        runtime,
        origin: std::env::var("IT_ORGANIZER_ORIGIN").expect("IT_ORGANIZER_ORIGIN fehlt"),
        session: Mutex::new(None),
        operation: Mutex::new(()),
        failures: Mutex::new((0, Instant::now())),
        setup_digest: std::env::var("IT_ORGANIZER_SETUP_SHA256").ok(),
    });
    let timer = app.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(5)).await;
            let Ok(_operation) = timer.operation.try_lock() else {
                continue;
            };
            if !timer.master.allowed() {
                timer.vault.lock();
                timer.broker.revoke_all();
                if let Ok(mut session) = timer.session.lock() {
                    *session = None;
                }
            }
        }
    });
    let static_dir = std::env::var("IT_ORGANIZER_STATIC").unwrap_or("/app/public".into());
    let router = Router::new()
        .route("/api/health", get(|| async { Json(json!({"ok":true})) }))
        .route("/api/invoke", post(invoke))
        .route("/mcp", post(mcp))
        .fallback_service(tower_http::services::ServeDir::new(static_dir))
        .layer(DefaultBodyLimit::max(35_000_000))
        .layer(tower_http::set_header::SetResponseHeaderLayer::overriding(
            header::HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .with_state(app);
    let bind = std::env::var("IT_ORGANIZER_BIND").unwrap_or("0.0.0.0:8080".into());
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .expect("HTTP-Bind");
    axum::serve(listener, router).await.expect("Webdienst");
}
