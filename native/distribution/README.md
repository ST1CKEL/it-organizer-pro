# Website-Downloads

Ziel: https://stickelbroeck.com/#it-organizer-pro

Die native Linux-Vorschau `2026-10-31-fluent-afb3f8c` ist als öffentliche Entwicklungsvorschau angeboten. Produktcode und die vier Programme entsprechen dem geprüften Stand `afb3f8c`; die Veröffentlichungsdokumentation kennzeichnet die offenen Funktionen und Plattformprüfungen ausdrücklich. Das 2026-Gesamtziel bleibt offen.

- Download: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-10-31-fluent-afb3f8c/linux/IT-Organizer-Pro-2026-Fluent-preview-linux-x64.tar.gz
- SHA-256: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-10-31-fluent-afb3f8c/linux/SHA256SUMS-v2
- Prüfbericht: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-10-31-fluent-afb3f8c/linux/VALIDATION-v2.txt

## Wiederholbare Vorbereitung

`website-release.json` hält die deutsch/englischen Produkttexte, Downloadpfade und erwarteten Ausgangsdateien der Website fest. `apply-website-release.py <website-source>` wendet die begrenzte Änderung auf einen separaten, aktuellen Quellabzug an und bricht bei veränderten Ausgangsdateien ab. Weitere Produkte werden dabei nicht bearbeitet.

`prepare-public-preview.py` erzeugt unter `native/output/website-release/<releaseId>/linux/` das öffentliche Archiv, Prüfsummen, Prüfbericht und `release.json`. Die Programme müssen mit den vorher geprüften SHA-256-Werten übereinstimmen. Die vorhandenen lokalen Pakete werden nicht ersetzt. Bestehende Veröffentlichungskandidaten werden überprüft und wiederverwendet. Für eine neue Ausgabe eine neue Release-ID und neue Pfade verwenden; veröffentlichte Dateien nie überschreiben.

Die Website wird auf dem vorhandenen Host über Docker Compose und Caddy betrieben. Für die Vorbereitung wurden ausschließlich `src`, `public` und die erforderlichen Builddateien übertragen. SSH-Identitäten, Signierschlüssel und Umgebungsdateien gehören nicht in den Quellabzug oder das Downloadpaket. Die bisher eingesetzten Next-/React-Versionen wurden für diesen Build beibehalten: Next 15.5.28 sowie React/React DOM 19.3.1. Der Container verwendet eine npm-Lockdatei.

Vor dem Umschalten: Website-Build und Typprüfung; Prüfung von Deutsch/Englisch, Tastaturfokus und schmaler Darstellung; Prüfsummenprüfung nach Übertragung; separate Containerprüfung von Health-Endpunkt, Downloadinhalt, Bildern und Rechtstextseiten. Der Dateidienst bedient bereits den Downloadpfad. Nur der Website-Container wird neu erstellt.

`deploy-website.py --stage <server-stage> --expected-image <vorherige-image-id>` läuft auf dem Website-Host. Es verlangt den erfolgreichen Build und unveränderte Ausgangsdateien, erhält das vorige Image als Rückfallstand und stellt Image und geänderte Dateien bei einem Fehler wieder her. Der Host und Zugang werden nicht im Skript hinterlegt. Der tatsächliche ursprüngliche Quellabzug und die Deploymentprotokolle bleiben getrennt von der öffentlichen App-Verteilung gespeichert.

## Nachweis dieser Veröffentlichung

Gesunder Website-Container; öffentliche Downloadlinks über HTTPS; tatsächlicher Browserdownload mit anschließendem Größen-/SHA-256-Abgleich sowie Vergleich aller vier Programme und der ausführbaren Dateirechte. Die sichtbaren Website-Texte außerhalb des Organizer-Bereichs wurden vor der Bereitstellung mit der Live-Seite verglichen. Auch die lokale Website-Arbeitskopie wurde bei unverändertem Ausgangsstand aktualisiert.

Nachweise: `native/output/website-evidence/`. Die bisherigen Tauri-Downloads sind auf der Website in einem eigenen Abschnitt erreichbar. Die bestehenden Update-Manifeste wurden bei dieser Vorschauveröffentlichung nicht ersetzt.
