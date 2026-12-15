# Windows- und macOS-Vorschau

IT-Organizer Pro 0.5.1-beta.1 für Windows x64 (Setup.exe), macOS
Apple Silicon und macOS Intel (jeweils DMG und komprimiertes App-Bundle).

Stand 22.10.2026: Alle drei nativen Builds sind erfolgreich abgeschlossen.
Pro Plattform bestanden 46 JavaScript- und 42 Rust-Tests. Der
[Build-Lauf](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/39844660463)
verwendet den Quellcommit `0a5492f62cfd820c250f4977c8f5a53346db5c7e`.
Die Installationsdateien liegen lokal unter `output/preview/`; Prüfsummen,
App-Kennung und die tatsächlichen Binärarchitekturen wurden nach dem Download
kontrolliert. Beide Mac-Builds prüften zusätzlich App-Signatur und DMG.
Prüfprotokolle liegen unter `output/security-review/desktop-preview/`.
Die Dateien wurden noch nicht auf stickelbroeck.com veröffentlicht.

Diese Versionen sind experimentell. Ein erfolgreicher Build und automatisierte
Tests ersetzen keine Prüfung von Installation, Darstellung, Dateidialogen,
Zwischenablage und Wiederherstellung auf einem echten Arbeitsplatz.

## Daten und Funktionsumfang

Die Vorschau verwendet die App-Kennung `de.it-organizer.pro.preview` und damit
einen eigenen lokalen Arbeitsbereich. Für den Systemwechsel eine verschlüsselte
Komplettsicherung (.itbackup) auf dem bisherigen System erstellen und prüfen;
in der Vorschau über „Sicherung wiederherstellen“ importieren. Das Original
behalten, bis Einträge, Anhänge und Zugänge auf dem Zielsystem geprüft wurden.

Server, Schlüssel, verschlüsselte Zugänge, Git-Zuordnungen, Dokumentation,
Termine, Vorlagen und Sicherungen verwenden denselben Anwendungscode wie Linux.
Manuelles Sperren und die Inaktivitätssperre sind eingerichtet.

Noch deaktiviert sind KI-Freigaben/MCP und native SSH-Prüfungen. Die Erkennung
von Betriebssystem-Sperre und Standby ist noch nicht implementiert. Vor dem
Sperren oder Zuklappen des Geräts die App selbst sperren. Private Schlüssel
werden nicht als unverschlüsselte temporäre Dateien für SSH bereitgestellt.

Automatische Updates sind in der Vorschau deaktiviert. Der stabile Linux-Feed
wird nicht geändert. Ein eigener signierter Vorschau-Feed und eine getestete
Installation sind vor Aktivierung des Updaters erforderlich.

## Signaturen und Installation

Das Windows-Setup ist noch nicht mit einem Windows-Herausgeberzertifikat
signiert. Es installiert für den aktuellen Benutzer; fehlt WebView2, wird
dessen Bootstrapper beim Installieren heruntergeladen.

Die Mac-App wird ad hoc signiert, ohne Apple Developer ID oder Notarisierung.
macOS kann eine heruntergeladene App deshalb blockieren. Diese Vorschau enthält
keine Anweisung, Gatekeeper oder andere Schutzfunktionen global abzuschalten.
Das konfigurierte Minimum ist macOS 12; Kompatibilität mit älteren Versionen
als dem Build-Rechner wurde nicht getestet.

SHA256SUMS erkennt beschädigte Übertragungen, ist aber kein Ersatz für eine
Herausgebersignatur. `build-info.json` nennt Quellcommit, Zielarchitektur und
Signaturstatus. Auf dem Mac prüft der Build zusätzlich App-Signatur und DMG.

## Builds ausführen

Der manuell startbare Workflow `.github/workflows/desktop-preview.yml` baut auf
Windows Server 2025 sowie separaten Intel- und ARM-Mac-Rechnern. Er führt zuerst
JavaScript- und native Rust-Tests aus. Er benötigt keine privaten Signierschlüssel
und veröffentlicht weder einen GitHub-Release noch Downloads auf der Website.
Die Build-Artefakte werden 14 Tage aufbewahrt.

Installiere auf dem jeweiligen Betriebssystem Python ab 3.11, Node.js 22, Rust 1.98.1 und die
[nativen Tauri-Buildvoraussetzungen](https://v2.tauri.app/start/prerequisites/)
und führe danach `npm ci`, `npm run check`, `npm test` und
`npm run prepare:frontend` aus. Anschließend die nativen Tests mit
`cargo test --locked --release --features custom-protocol --manifest-path classic/src-tauri/Cargo.toml`
und den passenden Build starten:

```text
node classic/scripts/build-preview.mjs x86_64-pc-windows-msvc
node classic/scripts/build-preview.mjs aarch64-apple-darwin
node classic/scripts/build-preview.mjs x86_64-apple-darwin
```

Ergebnisse liegen unter `output/preview/<plattform>/`. Das Linux-Release-Skript
ist hierfür nicht geeignet. Vor einer Download-Freigabe Build-Protokolle und
Artefakte prüfen; die Vorschau sichtbar von der stabilen Linux-Version trennen.

Grundlagen: [GitHub-Runner](https://docs.github.com/en/actions/reference/runners/github-hosted-runners),
[Tauri-Pipelines](https://v2.tauri.app/distribute/pipelines/github/),
[Windows-Installer](https://v2.tauri.app/distribute/windows-installer/),
[macOS-App-Bundles](https://v2.tauri.app/distribute/macos-application-bundle/).

## Oberfläche 0.6.0

Der aktuelle Quellstand enthält den vereinfachten Einstieg und Hell-/Dunkelmodus. Die Build-Konfiguration ist dafür auf `0.6.0-beta.1` gesetzt. Die oben dokumentierten, bereits erzeugten Vorschaupakete bleiben auf `0.5.1-beta.1`; für die neue Oberfläche wurden noch keine Windows-/macOS-Pakete gebaut.
