# Archiv der Web-Ausgabe 0.3.0

Dieser Quellstand gehört zur stillgelegten Web-Ausgabe. Er wird zur Nachvollziehbarkeit versioniert und ist kein unterstützter Build oder laufender Dienst. Die aktuelle Desktop-App liegt unter [`native/`](../../native/README.md).

Zum Archiv gehören:

- `Cargo.toml`, `Cargo.lock` und `src/main.rs`: damaliger HTTP-/MCP-Dienst.
- [`scripts/prepare-web.mjs`](../scripts/prepare-web.mjs): damaliges Kopierskript für die Web-Oberfläche.
- [`tests/web-integration.py`](../tests/web-integration.py): damalige HTTP-Integrationsprüfung mit temporären Testdaten.
- [`deploy/`](../deploy/README.md): frühere Container- und Veröffentlichungskonfiguration.

## Prüfung am 1. November 2026

`cargo check --locked --manifest-path classic/web/Cargo.toml` scheitert mit dem aktuellen Repository-Stand. Der Dienst bindet Rust-Dateien aus `classic/src-tauri/src/` ein, deren Schnittstellen inzwischen verändert wurden. Unter anderem fehlen die Module `workspace`, `platform`, `credentials`, `crypto` und `attachments`; Konstruktoren und die Wiederherstellungsschnittstelle sind ebenfalls inkompatibel.

Das historische Docker-Rezept erzeugt die statischen Dateien samt Lizenzhinweisen im Build über `prepare-web.mjs`. Es übernimmt kein lokales `public/`-Verzeichnis. Die Oberfläche bleibt auf die Tauri-Laufzeit in `native.js` angewiesen und ist damit weiterhin keine eigenständige Web-App.

Der HTTP-Integrationstest setzt eine unter `classic/web/target/debug/it-organizer-web` gebaute Binärdatei voraus und verwendet unter Linux `/dev/shm`. Er wurde bei dieser Prüfung nicht ausgeführt, weil sich der aktuelle Quellstand nicht bauen lässt. Eine noch vorhandene alte Binärdatei würde keinen Test des eingecheckten Quellstands belegen. Die Python- und JavaScript-Syntaxprüfungen der archivierten Skripte bestehen; das belegt keine lauffähige Web-Ausgabe.

Die Containerdateien sind ebenfalls historisch. Es wurde kein Container gebaut oder gestartet und kein Dienst bereitgestellt. Vor einer etwaigen eigenständigen Wiederaufnahme müssten Backend-Schnittstellen, Frontend-Anbindung und Deployment zusammen überarbeitet und erneut geprüft werden.
