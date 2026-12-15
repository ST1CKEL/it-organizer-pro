//! Fail closed for capabilities that currently depend on Linux primitives.
pub const SSH_EXECUTION: bool = cfg!(target_os = "linux");
pub const DESKTOP_UPDATES: bool = cfg!(target_os = "linux");
pub const SSH_UNAVAILABLE: &str = "KI-Freigaben und native SSH-Prüfungen sind in der Windows-/macOS-Vorschau noch nicht verfügbar.";
pub const UPDATES_UNAVAILABLE: &str = "Für diese Vorschau sind automatische Updates noch nicht eingerichtet. Neue Vorschau-Versionen werden separat bereitgestellt.";

pub fn require_ssh() -> Result<(), String> {
    if SSH_EXECUTION { Ok(()) } else { Err(SSH_UNAVAILABLE.into()) }
}

pub fn require_updates() -> Result<(), String> {
    if DESKTOP_UPDATES { Ok(()) } else { Err(UPDATES_UNAVAILABLE.into()) }
}
