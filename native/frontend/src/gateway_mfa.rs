use super::App;
use eframe::egui;
use std::io::{self, Write};
use std::path::Path;

const SCRIPT: &[u8] = include_bytes!("../../rdp/RdGatewayMfa.ps1");

fn gateway_manual_url() -> String {
    let version = super::rdp_diagnosis::app_version();
    let suffix = if cfg!(target_os = "linux") {
        "-linux"
    } else {
        ""
    };
    format!(
        "https://github.com/ST1CKEL/it-organizer-pro/blob/v{version}{suffix}/native/rdp/README.md#lange-mfa-freigaben-am-rd-gateway"
    )
}

fn save_script(path: &Path) -> io::Result<()> {
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ps1"))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Bitte eine Datei mit der Endung .ps1 wählen.",
        ));
    }
    // Only the packaged public script is exported. Do not put workspace
    // names, accounts or credentials into a file intended for another host.
    let mut file = std::fs::File::create_new(path)?;
    file.write_all(SCRIPT)?;
    file.sync_all()
}

impl App {
    pub(super) fn gateway_mfa_help(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("MFA bestätigt, aber kein Desktop?", |ui| {
            ui.label("Lass die Administration im Gateway-Protokoll prüfen, ob der Zugriff erlaubt und eine Verbindung zum RDP-Server geöffnet wurde. Bei einem MFA-Plug-in am Gateway hilft auch das Protokoll des Anbieters.");
            ui.label("Bei einem zentralen Netzwerkrichtlinienserver (NPS) kann die Wartezeit am Gateway zu kurz sein. Prüfe, ob der NPS die Freigabe meldet und das Gateway sie übernimmt. Das folgende Skript betrifft diese NPS-Konfiguration.");
            ui.label("Für Windows Server 2025 (Build 26100) kannst du das Prüfskript speichern. Es enthält keine Zugangsdaten. Die App führt es nicht aus.");
            ui.horizontal_wrapped(|ui| {
                if ui.button("PowerShell-Skript speichern …").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_title("Skript für die Gateway-Administration speichern")
                        .add_filter("PowerShell", &["ps1"])
                        .set_file_name("RdGatewayMfa.ps1")
                        .save_file()
                {
                    match save_script(&path) {
                        Ok(()) => self.message = "Skript gespeichert. Ohne Parameter liest es am Gateway nur den aktuellen Wert.".into(),
                        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => self.error = "Datei vorhanden. Bitte einen neuen Namen wählen.".into(),
                        Err(e) => self.error = format!("Skript konnte nicht gespeichert werden. {e}"),
                    }
                }
                ui.hyperlink_to("Anleitung und Rücknahme", gateway_manual_url());
            });
            ui.weak("Die Einstellung ist nicht öffentlich dokumentiert. Änderungen und einen Dienstneustart nur am Gateway im Wartungsfenster vornehmen.");
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_link_targets_the_platform_release() {
        #[cfg(target_os = "linux")]
        let tag = format!("v{}-linux", include_str!("../../linux-version.txt").trim());
        #[cfg(not(target_os = "linux"))]
        let tag = format!("v{}", env!("CARGO_PKG_VERSION"));
        assert!(gateway_manual_url().contains(&format!("/blob/{tag}/native/rdp/README.md#")));
    }

    #[test]
    fn script_export_uses_only_packaged_bytes_and_never_replaces_files() {
        let dir = std::env::temp_dir().join(format!("itop-gw-export-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let other = dir.join("other.cmd");
        assert!(save_script(&other).is_err());
        assert!(!other.exists());
        let target = dir.join("gateway.ps1");
        save_script(&target).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), SCRIPT);
        std::fs::write(&target, b"existing").unwrap();
        assert_eq!(
            save_script(&target).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"existing");
        std::fs::remove_file(&target).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }
}
