# Native Ausgabe 1.0.0 – Build-Ergebnis

23. Oktober 2026. C#/.NET-Backend und Rust/egui-Oberfläche, getrennt von der bisherigen Tauri-Ausgabe.

[Plattform-Build 39966333305](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/39966333305) für Implementierungsstand `70f3aa06b418c5017eaa259824959c4aa39f3ec6`: **alle vier Jobs erfolgreich**.

| Plattform | Paket | Prüfung |
|---|---|---|
| Linux x64 | `native/output/IT-Organizer-Pro-1.0.0-linux-x64.tar.gz` | Lokal auf Fedora 44 gestartet; eigenständige Laufzeit, Oberflächenprüfung, 65 automatisierte Prüfungen und zusätzlicher Pakettest. CI-Build auch auf Ubuntu 24.04 erfolgreich. |
| Windows x64 | `native/output/IT-Organizer-Pro-1.0.0-windows-x64.zip` | Auf Windows gebaut; Backend-, Formular- und Migrationstests erfolgreich. Keine manuelle Bedienprüfung und keine Herausgebersignatur. |
| macOS Apple Silicon | `native/output/IT-Organizer-Pro-1.0.0-macos-arm64.zip` | Auf macOS ARM64 gebaut; Backend-, Formular- und Migrationstests sowie Ad-hoc-Code-Sign-Prüfung erfolgreich. Nicht manuell geprüft, nicht notarisiert. |
| macOS Intel | `native/output/IT-Organizer-Pro-1.0.0-macos-x64.zip` | Auf macOS Intel gebaut; Backend-, Formular- und Migrationstests sowie Ad-hoc-Code-Sign-Prüfung erfolgreich. Nicht manuell geprüft, nicht notarisiert. |

Die CI-Archive wurden heruntergeladen, gegen den von GitHub angegebenen SHA-256-Digest geprüft und auf ZIP-Integrität kontrolliert. Zusätzlich wurden die Binärarchitekturen von Mac Intel und Windows geprüft. Die lokalen Pakete und `native/output/SHA256SUMS.txt` sind Build-Ausgaben und werden nicht in Git gespeichert. GitHub bewahrt die CI-Artefakte 14 Tage auf.

Die Linux-Anwendung ist unter **IT-Organizer Pro Native** im lokalen Anwendungsmenü registriert. Sie verwendet ein eigenes Datenverzeichnis und beginnt ohne Beispieldaten. Die vorhandene produktive Installation wurde nicht migriert oder ersetzt.

Der native Update-Endpunkt auf stickelbroeck.com antwortet derzeit mit „noch kein Update veröffentlicht“. Der tatsächliche Prüfaufruf aus dem gebündelten Backend wurde erfolgreich ausgeführt. Die bisherigen Website-Downloads und der bestehende Update-Kanal wurden nicht verändert.

Abhängigkeiten, Schutzgrenzen und offene Plattformintegration: [Prüfstand](../native/VALIDATION.md). Bedienung und Datenübernahme: [Anleitung](../native/README.md).
