//! Hand off a validated endpoint to a desktop client. The vault stays in this process.
use serde_json::Value;
use std::net::Ipv6Addr;
use std::process::{Command, Stdio};

pub(super) fn target(server: &Value) -> Result<String, &'static str> {
    if server["protocol"] != "RDP" || server["archived"] == true {
        return Err("Für RDP einen aktiven RDP-Server auswählen.");
    }
    let invalid = "Für RDP einen Hostnamen oder eine IP-Adresse ohne Port und Pfad angeben.";
    let host = server["host"].as_str().ok_or(invalid)?;
    let address = if let Ok(ip) = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host)
        .parse::<Ipv6Addr>()
    {
        format!("[{ip}]")
    } else {
        if host.len() > 254
            || !host
                .strip_suffix('.')
                .unwrap_or(host)
                .split('.')
                .all(|label| {
                    (1..=63).contains(&label.len())
                        && !label.starts_with('-')
                        && !label.ends_with('-')
                        && label
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
                })
        {
            return Err(invalid);
        }
        host.to_owned()
    };
    let port = match server.get("port") {
        None => 3389,
        Some(p) => p
            .as_u64()
            .filter(|n| (1..=65535).contains(n))
            .ok_or("Bitte einen RDP-Port zwischen 1 und 65535 eintragen.")?,
    };
    Ok(format!("{address}:{port}"))
}

#[cfg(target_os = "linux")]
fn clients(address: &str) -> Vec<Command> {
    let uri = format!("rdp://{address}");
    let mut remmina = Command::new("remmina");
    remmina.args(["--connect", &uri]);
    let mut krdc = Command::new("krdc");
    krdc.arg(&uri);
    vec![remmina, krdc]
}

#[cfg(target_os = "windows")]
fn clients(address: &str) -> Vec<Command> {
    let Some(root) = std::env::var_os("SystemRoot") else {
        return vec![];
    };
    let mut mstsc = Command::new(std::path::PathBuf::from(root).join(r"System32\mstsc.exe"));
    mstsc
        .arg(format!("/v:{address}"))
        .args(["/prompt", "/public"]);
    vec![mstsc]
}

#[cfg(target_os = "macos")]
fn clients(address: &str) -> Vec<Command> {
    let mut open = Command::new("/usr/bin/open");
    open.arg(format!("rdp://full%20address=s:{address}"));
    vec![open]
}

fn launch(server: &Value) -> Result<(), &'static str> {
    for mut cmd in clients(&target(server)?) {
        match cmd
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(mut child) => {
                // macOS open exits as soon as Launch Services accepts or rejects the URL.
                if cfg!(target_os = "macos") {
                    return if child.wait().is_ok_and(|status| status.success()) {
                        Ok(())
                    } else {
                        Err(
                            "Kein Programm für RDP-Links gefunden. Bitte die Windows App für macOS prüfen.",
                        )
                    };
                }
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return Ok(());
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => {
                return Err(
                    "RDP-Client konnte nicht gestartet werden. Bitte Installation und Berechtigungen prüfen.",
                );
            }
        }
    }
    Err(if cfg!(target_os = "linux") {
        "Kein RDP-Client gefunden. Bitte Remmina mit RDP-Erweiterung oder KRDC installieren."
    } else {
        "Kein RDP-Client gefunden. Bitte die Remotedesktop-App prüfen."
    })
}

pub(super) fn quick_form() -> super::Form {
    use super::forms::Kind;
    super::Form::new("RDP-Schnellverbindung", "quick-rdp")
        .field("host", "Name oder IP-Adresse", "", Kind::Text)
        .field("port", "Port", 3389, Kind::Number)
        .args(serde_json::json!({"protocol":"RDP"}))
        .hint("Die Anmeldung erfolgt im RDP-Client. Der Organizer speichert das Ziel nicht.")
}

impl super::App {
    pub(super) fn quick_rdp(&mut self) {
        self.form = Some(if self.snapshot["rdpAvailable"] == true {
            use super::forms::Kind;
            let form = super::Form::new("RDP-Schnellverbindung", "rdp-open")
                .args(serde_json::json!({"quick":true,"protocol":"RDP"}))
                .field("host", "Name oder IP-Adresse", "", Kind::Text)
                .field("port", "Port", 3389, Kind::Number)
                .field("username", "Windows-Konto", "", Kind::Text)
                .field("password", "Passwort", "", Kind::Password)
                .hint("Ziel und Zugang gelten nur für diese Sitzung und werden nicht gespeichert.");
            super::rdp_tabs::display_options(form)
        } else {
            quick_form()
        });
    }

    pub(super) fn start_rdp(&mut self, server: &Value) -> Result<(), &'static str> {
        launch(server)?;
        self.error.clear();
        self.message = "RDP-Client aufgerufen. Bitte dort anmelden.".into();
        Ok(())
    }

    pub(super) fn external_rdp(&mut self, server: &Value) {
        if let Err(message) = self.start_rdp(server) {
            self.error = message.into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn quick_connection_is_local_and_needs_no_saved_entry() {
        let mut form = quick_form();
        assert!(!crate::team_ui::data_mutation(&form.method));
        assert!(target(&form.payload().unwrap()).is_err());
        form.fields[0].value = "test.example".into();
        let data = form.payload().unwrap();
        assert_eq!(
            data,
            json!({"host":"test.example","port":3389,"protocol":"RDP"})
        );
        assert_eq!(target(&data).unwrap(), "test.example:3389");
        form.fields[1].value = "abc".into();
        assert!(form.payload().is_err());
    }

    #[test]
    fn addresses_and_client_args_never_include_credentials() {
        for (host, expected) in [
            ("rdp.example", "rdp.example"),
            ("192.0.2.5", "192.0.2.5"),
            ("[2001:db8::1]", "[2001:db8::1]"),
            ("::1", "[::1]"),
        ] {
            let mut server = json!({"protocol":"RDP","host":host,"user":"secret-user","password":"secret-password"});
            assert_eq!(target(&server).unwrap(), format!("{expected}:3389"));
            server["port"] = json!(53389);
            let address = target(&server).unwrap();
            assert_eq!(address, format!("{expected}:53389"));
            let options = clients(&address);
            assert!(!options.is_empty());
            for cmd in options {
                let args: Vec<_> = cmd.get_args().map(|s| s.to_str().unwrap()).collect();
                assert!(args.iter().any(|a| a.ends_with(&address)));
                assert!(args.iter().all(|a| !a.contains("secret")));
            }
        }
    }

    #[test]
    fn rejects_archived_or_ambiguous_targets() {
        for host in [
            "",
            ".",
            "..",
            "-x",
            "user@host",
            "host:22",
            "rdp://host",
            "x/y",
            "x?y",
            "x#y",
            "x%2fy",
            "x /admin",
            "x\ny",
            "a;cmd",
            "[host]",
            "[::1]:22",
            "x\\y",
            "a..b",
        ] {
            assert!(
                target(&json!({"host":host,"protocol":"RDP"})).is_err(),
                "{host}"
            );
        }
        for port in [
            json!(0),
            json!(-1),
            json!(65536),
            json!("3389"),
            Value::Null,
        ] {
            assert!(target(&json!({"host":"a","port":port,"protocol":"RDP"})).is_err());
        }
        assert!(target(&json!({"host":"a","protocol":"RDP","archived":true})).is_err());
        assert!(target(&json!({"host":"a","protocol":"SSH"})).is_err());
    }
}
