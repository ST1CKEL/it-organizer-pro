# Prüfstand – native Ausgaben

Ausgangsstand: 23. Oktober 2026; die Ergänzung zu 1.1.0 steht am Ende. Lokal geprüft auf Fedora 44, x86_64, grafische KDE-Sitzung. Die Tests arbeiten mit künstlichen Schlüsseln und temporären Verzeichnissen. Der vorhandene produktive Tauri-Tresor wurde nicht geöffnet oder verändert.

## Ergebnisse

- 44 C#-Integrationsprüfungen erfolgreich: leerer Start, Verschlüsselung der Metadaten, echte Ed25519-Schlüssel, Geheimnistrennung, Datenerhalt bei Bearbeitung, Anhänge, Git, Termine, Vorlagen, Paketimport, manipulierte/falsch entschlüsselte Backups, Restore, Passwortwechsel einschließlich Wiederherstellungskopie, Exportpfadschutz, automatische Sicherung und Altdaten-Konvertierung.
- 16 SSH/MCP-Integrationsprüfungen erfolgreich gegen einen lokalen Paramiko-Testserver: echter SSH-Handshake, unabhängig verglichener Fingerprint, Schlüsselanmeldung, MCP-Initialisierung und Umfang, verweigerte Werkzeuge, einzelne Schreibbestätigung, Einmaligkeit, Widerruf, sofortige Sperrbenachrichtigung an die Oberfläche und Sperren während einer blockierten SSH-Verbindung.
- 3 Rust-Formulartests erfolgreich: Erhalt verschachtelter Serverdaten, Export ohne private Daten als Voreinstellung, Passphrasenabgleich ohne Übertragen des Wiederholungsfeldes.
- 2 age-Kompatibilitätstests erfolgreich: tatsächlicher Prozess-/Pipe-Import, falsche Passphrase, manipulierte Datei und Ablehnung überhöhter scrypt-Kosten.
- Neue Update-Prüfung akzeptiert einen unabhängigen öffentlichen Minisign-Testvektor. Änderung von Inhalt oder signiertem Kommentar wird abgewiesen.
- Native Oberfläche auf dem Linux-Desktop gerendert: leerer Arbeitsbereich, Serveransicht, kleine Fenstergröße und Formulare sowie heller Sperrbildschirm. Screenshots liegen lokal unter `native/evidence/` und enthalten ausschließlich Testdaten.
- Das gebündelte Release-Backend wurde ohne DOTNET_ROOT geprüft: Start, echte Schlüssel, Sicherung, Altformat-Import über den mitgelieferten Helfer, Sperren/Entsperren und sauberes Beenden waren erfolgreich.
- Linux-Paket enthält Frontend, C#-Backend samt .NET-Laufzeit und age-Importprogramm. Kein WebView und kein laufender HTTP-Dienst.

## Ergänzung: Bestandsverwaltung per MCP (23. Oktober 2026)

- 35 zusätzliche Prüfungen über echtes stdio-MCP und die lokale Named Pipe: Freigabe für leeren Bestand, Trennung von SSH-Rechten, Vorschau ohne Speicherung, Bindung an Freigabe, Einzelbestätigung, Ablehnung, Wiederholschutz, atomare Schlüsselzuordnung, verschlüsselte Speicherung, Duplikaterkennung, Erhalt manueller Notizen/Git/Zugangsdaten, Schutz vor Geheimnisexport, veraltete Vorschau, ungültige Daten, Widerruf und Sperre.
- Die bisherigen 44 Backend-, 16 SSH/MCP- und 3 Frontend-Prüfungen erneut erfolgreich.
- Die zwei vorbereiteten Pakete der konkreten Bestandsaufnahme wurden ausschließlich in einem temporären Tresor über MCP importiert: sechs Produkte, zwölf Notizen, ein öffentlicher Schlüssel und fünf Serverzuordnungen. Wiederholte Vorschau meldet keine Änderungen. Der produktive App-Bestand blieb unverändert.
- Einstellungen, Katalogfreigabe und Importbestätigung über den isolierten UI-Testmodus gerendert und visuell geprüft. Screenshots: `native/output/mcp/evidence/` (nur künstliche Beispieldaten).
- Aktualisiertes Linux-Paket liegt separat unter `native/output/mcp/IT-Organizer-Pro/`; die bereits laufende Installation wurde nicht ersetzt. Keine neue Windows-/macOS-Ausführung nachgewiesen.

## Abhängigkeitsprüfung

`dotnet list ... package --vulnerable --include-transitive` meldet keine bekannten verwundbaren Pakete aus der abgefragten NuGet-Quelle.

`cargo audit` meldet keine bekannten Schwachstellen, aber vier **Wartungshinweise**, die nicht ignoriert oder aus der Prüfung ausgeblendet werden:

- RUSTSEC-2026-0370, -0371 und -0372: `zvariant`, `zbus_names` und `zvariant_derive` sind in zbus 6 aufgegangen. Der aktuelle eframe/AccessKit-/rfd-Abhängigkeitsbaum verwendet noch zbus 5. Die Bildschirmleser- und Desktop-Portal-Unterstützung wurde nicht allein zum Unterdrücken dieser Meldung entfernt.
- RUSTSEC-2026-0374: `basic-toml` wird als Build-Abhängigkeit über die Lokalisierung des age-Kompatibilitätsprogramms eingebunden. Es verarbeitet dort Build-Konfiguration, keine importierten Nutzersicherungen.

Bei Updates dieser Bibliotheken erneut prüfen und auf die gepflegten Nachfolger umstellen. Es wurde keine neue Kryptografie implementiert: AES-GCM/PBKDF2 stammen aus .NET, Ed25519/Blake2b aus Bouncy Castle, SSH aus SSH.NET, age aus der bisherigen Rust-Bibliothek.

## Noch nicht nachgewiesen / Grenzen

- Keine manuelle Windows-/macOS-Prüfung. Die neue CI-Konfiguration baut diese Systeme separat; ein erfolgreicher Build ersetzt keine Bedien- und Systemintegrationstests.
- Keine Betriebssystem-Herausgebersignatur für Windows und keine Apple-Notarisierung. CI-Mac-Pakete erhalten lediglich eine Ad-hoc-Signatur.
- Kein Standby-Inhibitor unter Linux und noch keine Windows-/macOS-System-Sperrereignisse. Die Inaktivitätssperre ist vorhanden.
- Updates werden geprüft heruntergeladen und anschließend manuell installiert. Der native Update-Feed ist noch nicht veröffentlicht; der vorhandene stabile Download bleibt bestehen.
- Keine unabhängige externe Sicherheitsprüfung und kein Nachweis gegen ein bereits kompromittiertes Betriebssystem.

## Ergänzung: Navigation und Benutzerverbindungen (23. Oktober 2026)

- Flache Serverliste, vergrößerte Schrift und Hell-/Dunkel-Kontraste, direkt sichtbarer Passwortmanager und Serverreiter. Die native Gestaltung ist von der bisherigen CI gelöst. Isolierte Bildschirmaufnahmen mit künstlichen Daten: `native/output/remote-evidence/navigation-dark.png`, `console-small.png` (820 × 620) und `vnc-light.png`.
- Acht Gruppen von Loopback-Prüfungen in `native/tests/remote_test.py`: Ablehnung unbestätigter SSH-Hosts, echte interaktive SSH-Shell, passphrasengeschützter OpenSSH-Export mit unabhängigem Paramiko-Parser/Identitätsvergleich/falscher Passphrase/0600-Rechten, VNC-Bild sowie Maus/Tastatur/Mausrad, VNC-DES-Challenge, explizites Trennen und Sperr-Abbruch, Ablehnung übergroßer Framebuffer und sofortige Sperre während blockierter SSH-PTY-Anforderung. Erfolgreich gegen Debug-Backend und gebündeltes Linux-Release. Keine echten Serverzugänge verwendet.
- 44 vorhandene Backend-, 16 SSH/MCP-, 35 Katalog-MCP-, drei Frontend- und zwei age-Kompatibilitätsprüfungen erfolgreich. Der Katalogtest wurde nach einem Zeitablauf bei gleichzeitigem Build separat erneut erfolgreich ausgeführt.
- Linux-Paket aktualisiert, neuer OpenSSH-Exporthelfer mitgeliefert, Archiv-Prüfsumme bestätigt. Paket-Smoketest ohne DOTNET_ROOT erfolgreich. Ausführbare Dateien werden atomar ersetzt; eine bereits laufende App verwendet ihre bisherige Version bis zum Neustart. Der produktive Datenbestand wurde nicht geöffnet oder geändert.
- Grenzen: SSH-Konsole ist zeilenbasiert, kein VT-Vollbildterminal. VNC unterstützt RFB 3.7/3.8 mit Raw-Encoding, klassisches Passwort oder keine Anmeldung; kein TLS/VeNCrypt, kein automatischer Tunnel und kein dynamischer Auflösungswechsel. Standard-Schlüsselexport benötigt OpenSSH-Eingabe; ältere PEM-Formate können im verschlüsselten Organizer-Paket exportiert werden. Keine neue manuelle Windows-/macOS-Prüfung.

## Serverarbeitsfläche 1.1.0 (31. Oktober 2026)

Umgesetzt: serverzentrierte Navigation mit einklappbarer und veränderbarer Liste, Umgebungsfilter und natürliche Sortierung; getrennte Suchzustände; Passwort-/Tokenfilter, direkte Kopieraktionen und kryptografischer Generator; Schlüsselverwendungen mit Zuordnung in beiden Richtungen; natives VT-Terminal; verschlüsselte VNC-Profile einschließlich separater SSH-Gateways und gespeicherter Passwörter.

Lokal erfolgreich auf Fedora 44 x64:

- 65 Backendprüfungen: bisherige 44 plus 21 für Generatoroptionen, Geheimnistrennung, VNC-Referenzen, Schlüsselzuordnung, Paketimport, Komplettsicherung, Vorlagen und Datenversion-1-Übernahme mit verschlüsselter Upgrade-Kopie und Passphrasenwechsel.
- Neun Rust-Prüfungen: Formulardaten, Exportvorgaben, Passphrasenabgleich, natürliche Sortierung sowie Terminal-Cursor, Farben, Alternate Screen, geteilte UTF-8-Sequenzen, Eingaben, Abfragen, Bracketed Paste, begrenzter Verlauf sowie tatsächlicher egui-Tastaturfokus für Tab/Pfeile/Escape und AltGr.
- Zwölf SSH/VNC-Gruppen gegen lokale Paramiko-/RFB-Server: xterm-PTY, Fenstergrößenänderung, binäre Ein-/Ausgabe, veraltete Sitzungskennungen, gespeicherte VNC-Passwörter durch denselben Server und einen separaten Gateway, unabhängige SSH-Sitzung, Trennen, Sperren, reguläres Shell-Ende und bestehender Schlüsselexport.
- Alle 16 SSH/MCP- und 35 Katalog-MCP-Prüfungen sowie beide age-Kompatibilitätsprüfungen erfolgreich.
- Vier zusätzliche TUI-Szenarien mit echten Bash-, vim- und htop-Prozessen in einem isolierten Debian-Testcontainer, erreichbar ausschließlich über den lokalen SSH-Testserver: Shell, vim-Eingabe/Speichern/Größenänderung, htop-Ausgabe/Tastaturbeendigung und Sperr-Abbruch.
- Selbstständiges Linux-Paket gestartet und ohne DOTNET_ROOT geprüft: Schlüssel, verschlüsselte Sicherung, Sperren/Entsperren und sauberes Beenden.
- Native Bildschirmaufnahmen für Übersicht, Passwortmanager, Schlüsselverwendungen, Zugangs-/VNC-Formulare und Terminal mit aufgezeichneter TUI-Ausgabe; Hell/Dunkel und 820 × 620 Pixel geprüft. `native/output/workspace-evidence/` enthält ausschließlich Testdaten. Die Terminalaufnahme ist eine Darstellungsprüfung aufgezeichneter Ausgabe.

Die CI-Matrix prüft Linux x64, Windows x64 und macOS Intel/ARM. SSH-/VNC-/MCP-Prüfungen und ein Smoke-Test des gebündelten Backends sind jetzt für alle vier Varianten eingerichtet; echte TUI-Programme zusätzlich für Linux.

Offene Abnahme: tatsächliche Bedienung der neuen Ausgabe auf Windows und beiden Mac-Architekturen, plattformspezifische Zwischenablage sowie vollständige manuelle Tastaturprüfung. Erfolgreiche Builds oder automatisierte Protokolltests ersetzen diese Abnahme nicht. Windows-Herausgebersignatur, Apple-Notarisierung und Veröffentlichung sind weiterhin separat.

Der produktive Datenbestand wurde für diese Arbeiten nicht geöffnet. Der vorgefundene Git-Arbeitsstand wurde unter `/tmp/itop-before-workspace-1v2fphln/` gesichert. Frühere Web-/Tauri-Änderungen wurden nicht in den nativen Ausbau einbezogen.
