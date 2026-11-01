# Archiv der Web-Ausgabe 0.3.0

Dieser Quellstand gehört zur stillgelegten Web-Ausgabe. Er wird zur Nachvollziehbarkeit versioniert und ist kein unterstützter Build oder laufender Dienst. Die aktuelle Desktop-App liegt unter [`native/`](../native/README.md).

Zum Archiv gehören:

- `Cargo.toml`, `Cargo.lock` und `src/main.rs`: damaliger HTTP-/MCP-Dienst.
- [`scripts/prepare-web.mjs`](../scripts/prepare-web.mjs): damaliges Kopierskript für die Web-Oberfläche.
- [`tests/web-integration.py`](../tests/web-integration.py): damalige HTTP-Integrationsprüfung mit temporären Testdaten.
- [`deploy/`](../deploy/README.md): frühere Container- und Veröffentlichungskonfiguration.

## Prüfung am 1. November 2026

`cargo check --locked --manifest-path web/Cargo.toml` scheitert mit dem aktuellen Repository-Stand. Der Dienst bindet Rust-Dateien aus `src-tauri/src/` ein, deren Schnittstellen inzwischen verändert wurden. Unter anderem fehlen die Module `workspace`, `platform`, `credentials`, `crypto` und `attachments`; Konstruktoren und die Wiederherstellungsschnittstelle sind ebenfalls inkompatibel.

Auch die heutige Desktop-Oberfläche lässt sich mit `prepare-web.mjs` nicht als Web-App betreiben: Das Skript kopiert nicht alle inzwischen benötigten JavaScript-Module, und `native.js` setzt eine Tauri-Laufzeit voraus. Die Desktop-Anbindung wird durch dieses Archiv nicht verändert.

Der HTTP-Integrationstest setzt eine unter `web/target/debug/it-organizer-web` gebaute Binärdatei voraus und verwendet unter Linux `/dev/shm`. Er wurde bei dieser Prüfung nicht ausgeführt, weil sich der aktuelle Quellstand nicht bauen lässt. Eine noch vorhandene alte Binärdatei würde keinen Test des eingecheckten Quellstands belegen. Die Python- und JavaScript-Syntaxprüfungen der archivierten Skripte bestehen; das belegt keine lauffähige Web-Ausgabe.

Die Containerdateien sind ebenfalls historisch. Es wurde kein Container gebaut oder gestartet und kein Dienst bereitgestellt. Vor einer etwaigen eigenständigen Wiederaufnahme müssten Backend-Schnittstellen, Frontend-Anbindung und Deployment zusammen überarbeitet und erneut geprüft werden.
