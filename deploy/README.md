# Historische Web- und Tauri-Veröffentlichung

Diese Dateien dokumentieren die stillgelegte Web-Ausgabe 0.3.0 und die frühere Tauri-Veröffentlichung 0.6.0. Die aktuelle native C#-/Rust-Vorschau wird über [`native/distribution/`](../native/distribution/README.md) bereitgestellt. Die folgenden Angaben sind kein aktueller Veröffentlichungsauftrag.

`Dockerfile.web` und `compose.web.yaml` bleiben als historische Referenz erhalten. Der Web-Quellstand lässt sich mit den heutigen gemeinsamen Rust-Modulen nicht mehr bauen. Bekannte Grenzen und Prüfstand: [`web/README.md`](../web/README.md). Weder Container noch bestehende Datenverzeichnisse werden beim Einchecken dieser Dateien gestartet oder verändert.

## Frühere Desktop-Veröffentlichung

Produkt: https://stickelbroeck.com/#it-organizer-pro
Downloads: https://stickelbroeck.com/downloads/it-organizer-pro/<Version>/linux/
Update-Manifest: https://stickelbroeck.com/updates/it-organizer-pro/latest.json

Die App läuft ausschließlich lokal. Der frühere Web-Container it-organizer-web ist gestoppt und seine Neustartregel deaktiviert. /opt/it-organizer/data und eine geschützte Archivkopie bleiben erhalten. Die alte URL auf kico-dev.de leitet zum Produkteintrag weiter. Die Web-Compose-Datei dient nur als historische Referenz und soll nicht gestartet werden.

Veröffentlichung: npm run build erzeugt output/release. Zuerst den vollständigen Versionsordner nach /opt/kico-dev/downloads/it-organizer-pro/ übertragen. Prüfsummen verifizieren. Erst danach latest.json atomar ersetzen. Das Manifest verweist ausschließlich auf unveränderliche Versionspfade unter stickelbroeck.com. Den privaten Signierschlüssel niemals übertragen.

Die Caddy-Routen auf stickelbroeck.com reichen /downloads/it-organizer-pro/* und /updates/it-organizer-pro/* an den statischen Download-Dienst durch, jeweils ohne das erste Pfadsegment. JSON erhält Cache-Control: no-store. Andere Produkte bleiben unverändert. Caddy admin ist deaktiviert; Konfiguration erst validieren, anschließend Edge-Container neu starten.

Damals veröffentlichte Plattform der Tauri-Ausgabe: Linux x86_64 (RPM und entpackte Desktop-App). Der aktuelle native Plattformstand steht in der oben verlinkten Dokumentation.
