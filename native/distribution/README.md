# Website-Downloads

Ziel: https://stickelbroeck.com/#it-organizer-pro

Die native Linux-Vorschau `2026-11-01-fluent-teams` ist als öffentliche Entwicklungsvorschau angeboten. Produktcode und die fünf App-Programme entsprechen dem geprüften Stand `13de383`; die Veröffentlichungsdokumentation kennzeichnet die offenen Funktionen und Plattformprüfungen ausdrücklich. Das 2026-Gesamtziel bleibt offen.

- Download: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-teams/linux/IT-Organizer-Pro-2026-Fluent-preview-linux-x64.tar.gz
- Optionaler Teamdienst: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-teams/linux/IT-Organizer-Team-Service-preview-linux-x64.tar.gz
- SHA-256: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-teams/linux/SHA256SUMS
- Prüfbericht: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-teams/linux/VALIDATION.txt

Das App-Archiv ist 43.386.471 Bytes groß; SHA-256: `072a74b6c88813d5368e41dcc249bc80ed81bb369f334a96b31a6451ebf19620`. Gemeinsame Bestände benötigen einen separat betriebenen Teamdienst; es wird kein öffentlicher Dienst eingerichtet. Die vorherige Vorschau bleibt unter ihrer bisherigen unveränderlichen Adresse erhalten.

## Wiederholbare Vorbereitung

`website-release.json` hält die deutsch/englischen Produkttexte, Downloadpfade und erwarteten Ausgangsdateien der Website fest. `apply-website-release.py <website-source>` wendet die begrenzte Änderung auf einen separaten, aktuellen Quellabzug an und bricht bei veränderten Ausgangsdateien ab. Weitere Produkte werden dabei nicht bearbeitet.

`prepare-public-preview.py` erzeugt unter `native/output/website-release/<releaseId>/linux/` das öffentliche Archiv, Prüfsummen, Prüfbericht und `release.json`. Die Programme müssen mit den vorher geprüften SHA-256-Werten übereinstimmen. Die vorhandenen lokalen Pakete werden nicht ersetzt. Bestehende Veröffentlichungskandidaten werden überprüft und wiederverwendet. Für eine neue Ausgabe eine neue Release-ID und neue Pfade verwenden; veröffentlichte Dateien nie überschreiben.

Die Website wird auf dem vorhandenen Host über Docker Compose und Caddy betrieben. Für die Vorbereitung wurden ausschließlich `src`, `public` und die erforderlichen Builddateien übertragen. Beim neuen Stand wurden ausschließlich die Organizer-Inhaltsdatei und ein zusätzliches Bild aktiviert. SSH-Identitäten, Signierschlüssel und Umgebungsdateien gehören nicht in den Quellabzug oder das Downloadpaket. Die bisher eingesetzten Next-/React-Versionen wurden für diesen Build beibehalten: Next 15.5.28 sowie React/React DOM 19.3.1. Der Container verwendet eine npm-Lockdatei.

Vor dem Umschalten: Website-Build und Typprüfung; Prüfung von Deutsch/Englisch, Tastaturfokus und schmaler Darstellung; Prüfsummenprüfung nach Übertragung; separate Containerprüfung von Health-Endpunkt, Downloadinhalt, Bildern und Rechtstextseiten. Der Dateidienst bedient bereits den Downloadpfad. Nur der Website-Container wird neu erstellt.

`deploy-website.py --stage <server-stage> --expected-image <vorherige-image-id> --expected-link <releaseId> --expected-text <erwarteter-Hinweis>` läuft auf dem Website-Host. Es verlangt den erfolgreichen Build und unveränderte Ausgangsdateien, erhält das vorige Image als Rückfallstand und stellt Image und geänderte Dateien bei einem Fehler wieder her. Der Host und Zugang werden nicht im Skript hinterlegt. Der tatsächliche ursprüngliche Quellabzug und die Deploymentprotokolle bleiben getrennt von der öffentlichen App-Verteilung gespeichert.

## Nachweis dieser Veröffentlichung

Gesunder Website-Container; öffentliche Downloadlinks über HTTPS; tatsächlicher Browserdownload mit anschließendem Größen-/SHA-256-Abgleich sowie Vergleich aller fünf App-Programme und der ausführbaren Dateirechte. Die sichtbaren Website-Texte außerhalb des Organizer-Bereichs wurden vor der Bereitstellung mit der Live-Seite verglichen. Auch die lokale Website-Arbeitskopie wurde bei unverändertem Ausgangsstand aktualisiert.

Nachweise: `native/output/team-ui-evidence/` (neuer Stand) und `native/output/website-evidence/` (vorige Veröffentlichung). Die bisherigen Tauri-Downloads sind auf der Website in einem eigenen Abschnitt erreichbar. Die bestehenden Update-Manifeste wurden bei dieser Vorschauveröffentlichung nicht ersetzt.

## Windows-Fluent-/Teamvorschau

Zusätzliches öffentliches Paket: `2026-11-01-fluent-teams/windows/IT-Organizer-Pro-2026-Fluent-preview-windows-x64.zip`, Produktcode `28757a8`. Größe 40.580.645 Bytes, SHA-256 `96efafe224b23023b8671254a4b3cf9d0ca80ec55d9dfc23ec2c5a6a261a9c0f`. Im selben Ordner stehen `SHA256SUMS` und `VALIDATION.txt`. Alle fünf Programme sind identisch mit dem tatsächlich geprüften Windows-VM-Paket; der Download enthält keinen UI-Testtreiber oder Mesa.

`prepare-windows-preview.py` verlangt die tatsächlichen Ergebnisse aller sechs Windows-Prüfphasen, geschlossene Endpunkte, die erwarteten Programmkennungen und den passenden Quell-ZIP-Hash. Es erzeugt ein unveränderliches öffentliches ZIP mit eigenem Hinweis/Prüfbericht; bereits erzeugte Kandidaten werden ausschließlich geprüft. Website-Texte unterscheiden Linux, Windows und den optionalen Linux-Teamdienst. Der Windows-Download wurde zusätzlich im Browser heruntergeladen und in Größe, SHA-256 und allen fünf Programmen abgeglichen. Nur die Organizer-Inhaltsdatei wurde bei dieser Website-Aktualisierung aktiviert; Nachweise unter `native/output/windows-team-evidence/`.
