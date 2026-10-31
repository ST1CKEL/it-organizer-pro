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

## Historische Grenzen vom 23. Oktober 2026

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
- Zehn Rust-Prüfungen: Formulardaten, Exportvorgaben, Passphrasenabgleich, natürliche Sortierung sowie Terminal-Cursor, Farben, Alternate Screen, geteilte UTF-8-Sequenzen, Eingaben, Abfragen, Bracketed Paste, begrenzter Verlauf sowie tatsächlicher egui-Tastaturfokus für Tab/Pfeile/Escape und AltGr sowie globale Suchkürzel bei zusammengefassten Tastendruck-/Loslassereignissen.
- Zwölf SSH/VNC-Gruppen gegen lokale Paramiko-/RFB-Server: xterm-PTY, Fenstergrößenänderung, binäre Ein-/Ausgabe, veraltete Sitzungskennungen, gespeicherte VNC-Passwörter durch denselben Server und einen separaten Gateway, unabhängige SSH-Sitzung, Trennen, Sperren, reguläres Shell-Ende und bestehender Schlüsselexport.
- Alle 16 SSH/MCP- und 35 Katalog-MCP-Prüfungen sowie beide age-Kompatibilitätsprüfungen erfolgreich.
- Vier zusätzliche TUI-Szenarien mit echten Bash-, vim- und htop-Prozessen in einem isolierten Debian-Testcontainer, erreichbar ausschließlich über den lokalen SSH-Testserver: Shell, vim-Eingabe/Speichern/Größenänderung, htop-Ausgabe/Tastaturbeendigung und Sperr-Abbruch.
- Selbstständiges Linux-Paket gestartet und ohne DOTNET_ROOT geprüft: Schlüssel, verschlüsselte Sicherung, Sperren/Entsperren und sauberes Beenden.
- Native Bildschirmaufnahmen für Übersicht, Passwortmanager, Schlüsselverwendungen, Zugangs-/VNC-Formulare und Terminal mit aufgezeichneter TUI-Ausgabe; Hell/Dunkel und 820 × 620 Pixel geprüft. `native/output/workspace-evidence/` enthält ausschließlich Testdaten. Die Terminalaufnahme ist eine Darstellungsprüfung aufgezeichneter Ausgabe.

Die CI-Matrix prüft Linux x64, Windows x64 und macOS Intel/ARM. SSH-/VNC-/MCP-Prüfungen und ein Smoke-Test des gebündelten Backends sind jetzt für alle vier Varianten eingerichtet; echte TUI-Programme zusätzlich für Linux.

Die ergänzenden Desktop-/VM-Prüfungen und die verbleibende Paketblockade sind im folgenden Abschnitt dokumentiert. Windows-Herausgebersignatur, Apple-Notarisierung und Veröffentlichung sind weiterhin separat.

Der produktive Datenbestand wurde für diese Arbeiten nicht geöffnet. Der vorgefundene Git-Arbeitsstand wurde unter `/tmp/itop-before-workspace-1v2fphln/` gesichert. Frühere Web-/Tauri-Änderungen wurden nicht in den nativen Ausbau einbezogen.


## Tatsächliche Desktop- und VM-Prüfung (31. Oktober 2026)

- Eine frische Windows-11-Enterprise-Evaluation x64 wurde unter QEMU/KVM mit UEFI Secure Boot und TPM installiert und aktiviert. Beide Mac-Architekturen wurden in getrennten Apple-gehosteten macOS-15-VMs ausgeführt. Aufbau, Isolation und Neustart: [Testlabor](../docs/NATIVE-1.1.0-TESTLAB.md).
- Alle vier Pakete des Zwischenstands `30f60b5` wurden erfolgreich gebaut und mit Backend-, Frontend-, Migration-, SSH-/VNC-/MCP- sowie gebündelten Laufzeitprüfungen ausgeführt: [CI-Lauf 41224238864](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/41224238864). Architektur, ZIP-Inhalt und GitHub-Artefaktprüfsummen wurden lokal kontrolliert. Diese Pakete enthalten noch nicht alle späteren Korrekturen.
- Auf beiden Mac-Architekturen erfolgreich: nativer Paketstart mit Bildschirmaufnahme; sieben native Ansichten in Hell/Dunkel und kleinen Fenstern; echte OS-Zwischenablage mit 15-/30-Sekunden-Fristen, Erhalt anderer Inhalte und Sperrbereinigung. Zusätzlich laufen echte Bash-, vim- und htop-Prozesse durch SSH und den nativen Terminalparser. vim-Eingabe, Speichern, Größenänderung und htop-Beendigung wurden tatsächlich ausgeführt. Alle drei VNC-Wege verwenden echte RFB-Verbindungen und gespeicherte Passwörter. Bild, Eingaben, paralleles SSH, Auswahlwechsel, Trennen, reguläres Shell-Ende, Sperren und vollständiger Abbau sämtlicher Testverbindungen wurden geprüft. Eine verschlüsselte Komplettsicherung wurde tatsächlich wiederhergestellt. Quelle `56dfd30`, [VM-Lauf 41226876219](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/41226876219). Lokale Ergebnisse und durchgesehene Aufnahmen: `native/output/gui-macos-arm64-final/` und `gui-macos-x64-final/`.
- In der Windows-VM tatsächlich über Bildschirm, virtuelle Maus/Tastatur und native Zwischenablage geprüft: leeren Bestand einrichten, entsperren/sperren, Hell/Dunkel, Suche und Auswahl; Schlüsselanmeldung mit unabhängig verglichenem Host-Fingerprint; Bash, vim-Eingabe/Speichern und htop; direkte VNC-Verbindung, SSH-Tunnel zum selben Server und separater verwalteter Gateway; VNC-Bild, Maus und Tasten einschließlich Tab/Pfeil/Escape; Erhalt der unabhängigen SSH-Sitzung. Drei aktive Testverbindungen waren nach App-Sperre vollständig geschlossen. Eine verschlüsselte Komplettsicherung mit vier Servern, Schlüsseln, Zugängen und Profilzuordnungen wurde im Gast wiederhergestellt. Separate Konto-/Geheimniskopie, tatsächliches Ausblenden nach 15 Sekunden, Löschen nach 30 Sekunden, Erhalt separat kopierten Texts und Sperrbereinigung waren erfolgreich. Nachweise: `native/output/windows-vm-evidence/`. Die virtuelle Grafikkarte verwendet einen separaten Mesa-Softwaretreiber.
- Die frische Windows-VM deckte eine fehlende `VCRUNTIME140.dll` auf. Die drei Rust-Programme werden jetzt mit statischer CRT gebaut. PE-Importprüfung und tatsächlicher Paketstart ohne systemweite oder app-lokale VC-Laufzeit waren erfolgreich. Ein nativer Startfehlerdialog für ungeeignete Grafiktreiber wurde ergänzt und in der VM durch vorübergehendes Entfernen des separaten Test-Grafiktreibers tatsächlich geprüft.
- Die Live-Mac-Prüfung deckte eine Ausnahme beim regulären SSH-Ende mit gleichzeitiger Größenänderung auf. Der Backend-Fix besteht auf beiden Mac-Architekturen. Der lokale Loopback-Test wiederholt das parallele Ende/Resize zusätzlich zwölfmal. Die globale Suchkombination verwendet nun die Modifikatoren des einzelnen Tastaturereignisses, auch wenn das Loslassen im selben Frame ankommt.
- Die reale KDE-Zwischenablageprüfung deckte die Wiederherstellung des letzten Werts durch den Clipboard-Manager nach einer bloßen Freigabe auf. Das Löschen veröffentlicht jetzt einen leeren Textwert. Geprüft in einem getrennten virtuellen KDE-/Wayland-Desktop mit eigenem Clipboard-Manager, separatem D-Bus und temporären Konfigurationsverzeichnissen: echte 15-/30-Sekunden-Fristen, Erhalt fremden Texts und Bereinigung beim Sperren erfolgreich. Der vorhandene gesperrte Hostdesktop wurde dafür nicht entsperrt. Alle zehn Rust-Tests und der gebündelte Linux-Laufzeittest bestehen. Der abschließende Navigationsstand ist `71051ff`.

### Abschluss mit lokal verfügbaren Prüfungen

Auf Wunsch des Nutzers wird der Arbeitsumfang mit den lokal verfügbaren Prüfungen abgeschlossen; weitere GitHub-Jobs werden dafür nicht gestartet. Linux- und Windows-Pakete, lokale Nachweise und Dokumentation sind fertiggestellt. Die ursprüngliche vollständige Plattformabnahme bleibt offen. Neue GitHub-Jobs wurden vor Runner-Zuweisung abgewiesen: „The job was not started because recent account payments have failed or your spending limit needs to be increased.“ Betroffen ist unter anderem der [Mac-VM-Lauf 41227650469](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/41227650469). Die letzten Mac-Pakete mit sämtlichen Korrekturen sowie deren abschließender Paketstart müssen nach Freigabe der Runner erzeugt und geprüft werden. Das aktuelle Windows-Paket konnte inzwischen unabhängig von Actions lokal mit Rust 1.98.1, clang 19/cargo-xwin und dem Microsoft-SDK gebaut werden; seine zehn Rust- und 62 Backendprüfungen (drei betriebssystemspezifische Prüfungen entfallen) bestehen als echte Windows-Prozesse in der frischen VM. Paketstart und Grafikfehlerdialog sind ebenfalls tatsächlich geprüft. Die letzte Clipboard-Korrektur ist auf Linux und Windows tatsächlich geprüft; ihre erneute Mac-Ausführung ist offen. Auf Windows liegt ein neuer nativer Bericht mit allen vier erfolgreichen Clipboard-/Sperrprüfungen unter `native/output/windows-vm-evidence/current-clipboard-report.json` vor. Der Stand `71051ff` berechnet den Platz für globale Navigationsaktionen aus den tatsächlichen Schrifthöhen. Sieben native Windows-Aufnahmen dieses Stands sind ebenfalls erfolgreich erzeugt worden: Hell/Dunkel, kleine Fenster, Zugangs-/VNC-Formulare, Schlüssel, Passwortmanager und Terminal. Der opt-in Testtreiber ist im ausgelieferten Frontend nicht enthalten. `native/output/windows-local-build.json` hält den lokalen Buildweg fest. Vollständige manuelle Formular-/Tastaturabnahme je Plattform bleibt getrennt von den automatisierten Desktop-Szenarien protokolliert.

Es wurde keine öffentliche Ausgabe oder Aktualisierung des stabilen Update-Feeds veröffentlicht. Die isolierten Testdaten und VMs enthalten keine produktiven Zugänge.


## Nachbesserung: Suche und Sitzungsnavigation (31. Oktober 2026)

- Die gemeinsame Wortsuche für Server, Zugänge, Schlüssel und Dokumentation kombiniert Begriffe über sichtbare Felder hinweg, berücksichtigt deutsche Umlaut-Umschriften und unterstützt kopierte Zugangsadressen. Interne Kennungen, JSON-Feldnamen und archivierte Dokumentation erzeugen keine falschen Servertreffer. Vier neue Tests decken diese Fälle zusätzlich ab; insgesamt 14 Rust-Prüfungen erfolgreich unter Linux.
- Suchkopf und globale Werkzeuge sind in der Seitenleiste fest angeordnet. Nur die Serverliste scrollt. Bei Größenänderungen bleibt die Auswahl im sichtbaren Listenausschnitt. Vier isolierte native Linux-Aufnahmen, darunter 820 × 620 in Hell/Dunkel, prüfen die tatsächlichen Sichtgrenzen von Suche, Auswahl und Sperrschaltfläche.
- Laufende SSH-/VNC-Sitzungen sind über benannte Schaltflächen in der Statusleiste erreichbar. Der bestehende Live-Test mit echten Bash/vim/htop-Prozessen und drei VNC-Verbindungswegen prüft zusätzlich, dass dieser Rücksprung die Sitzungskennungen erhält und keine neue Verbindung anfordert.
- Trennen ist während einer laufenden Trennanfrage gesperrt. Der Live-Test prüft, dass eine nicht übertragene zweite Anfrage keine weiter bestehende Sitzung aus der Oberfläche verschwinden lässt. Alle Live-Szenarien einschließlich Restore und vollständigem Abbau erfolgreich. Nachweise: `native/output/improvements-evidence/`.
- Der aktuelle Frontendstand `8082fb9` wurde erneut mit statischer CRT für Windows gebaut. Alle 14 Rust-Prüfungen bestehen als native Prozesse in der lokalen Windows-11-VM. Vier zusätzliche native Ansichten zeigen die neue Navigation in Hell/Dunkel, bei 820 × 620 Pixeln und mit beiden laufenden Sitzungen; die tatsächlichen Sichtgrenzen von Suche, Auswahl und globalen Werkzeugen werden geprüft. Aufnahmen und Ergebnisse liegen unter `native/output/improvements-evidence/windows/`. Backend und beide Exporthelfer sind bytegleich zum zuvor vollständig geprüften Windows-Paket. Das Produktionspaket enthält den opt-in Bildschirmtesttreiber nicht.
- Das aktualisierte Linux-Paket wurde erneut gebaut und besteht den gebündelten Laufzeittest. Die Linux-/Windows-Archive enthalten den aktuellen Prüfbericht und separate SHA-256-Prüfsummen. Beim Ergänzen der Dokumentation bleiben die geprüften Windows-Programme bytegleich erhalten.
- Backend, Datenformat und MCP-Berechtigungen wurden bei dieser Nachbesserung nicht verändert. Die frühere vollständige Mac-/manuelle Plattformabnahme bleibt zurückgestellt; weitere GitHub-Jobs werden nicht gestartet.
