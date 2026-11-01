# IT-Organizer Pro – native Desktop-Ausgabe 1.1.0

C#/.NET 10 enthält die Daten- und Sicherheitslogik. Rust/egui stellt die native Oberfläche dar. Die Anwendung benötigt keinen Browser, keinen Webserver und kein Benutzerkonto. Es werden keine Beispieldaten angelegt.

## Entwicklungsstand 2026

Die geprüften Linux-/Windows-Fluent-/Team-Vorschauen vom 1. November sind auf [stickelbroeck.com](https://stickelbroeck.com/#it-organizer-pro) mit Prüfsummen und Prüfbericht erhältlich. Für gemeinsame Bestände steht dort zusätzlich der separat startbare Linux-Teamdienst bereit. [Download-Bereitstellung](distribution/README.md).

Die native Oberfläche wird an Fluent 2 ausgerichtet: neutrale helle/dunkle Flächen, blaue Hauptaktionen, erkennbare Navigation und einheitliche Dialoge. Red Hat Text und Source Code Pro werden weiterhin lokal mitgeliefert. Unter **Einstellungen → Darstellung und Bedienung** lassen sich System/Hell/Dunkel, komfortable oder kompakte Abstände und reduzierte Bewegung auswählen. Die Gerätepräferenzen werden in `preferences.json` gespeichert; eine bisherige `appearance`-Datei wird beim Lesen berücksichtigt. Dort stehen keine Tresordaten oder Geheimnisse.

Unter Linux folgt **System** dem Farbschema des Desktop-Portals, unter Windows der App-Farbvorgabe aus UISettings. Änderungen werden während der Nutzung übernommen. **Hell** und **Dunkel** bleiben feste Vorgaben. Ein fehlender Einstellungsdienst blockiert weder den Start noch die manuelle Auswahl; nach Rückkehr des Dienstes wird wieder aktualisiert. Formularinhalte und laufende Sitzungen bleiben beim Wechsel erhalten.

**Befehle** in der App-Leiste oder **Strg/Cmd+Umschalt+P** öffnet die Befehlsübersicht. Sie durchsucht sichtbare Servernamen, Adressen, Sammlungen und Aktionen. Pfeile und Eingabe öffnen einen Treffer, Escape schließt die Übersicht. Laufende Sitzungen lassen sich ohne Neuverbindung aufrufen. Geheime Werte sind nicht Teil dieser Suche. Bei geöffneten Formularen, Geheimnisanzeigen und Bestätigungsdialogen bleibt die Übersicht geschlossen.

Gemeinsame Bestände mit Rollen, Einladungen und Konfliktvergleich sind in beiden Vorschaupaketen enthalten. Umfang und Abnahmegrenzen: [Ausbau 2026](DESIGN-2026.md). Der lokale Einzelbestand funktioniert ohne Teamdienst.

## Start unter Linux

Archiv in einen dauerhaften Ordner entpacken und `IT-Organizer-Pro` starten. Die .NET-Laufzeit liegt im Paket. `install-launcher.sh` erstellt optional einen Eintrag im Anwendungsmenü (benötigt Python 3). Die App selbst benötigt kein Python. Die native Oberfläche benötigt auf allen Plattformen einen Grafiktreiber mit OpenGL 2.0 oder neuer. Linux benötigt X11 oder Wayland. Windows-Builds binden die C-Laufzeit der Rust-Programme statisch ein; eine zusätzliche Visual-C++-Installation ist dafür nicht erforderlich. Fehlt unter Windows ein geeigneter Grafiktreiber, zeigt die App beim Start eine Fehlermeldung. Für Dateidialoge muss ein XDG-Desktop-Portal verfügbar sein; für System-Sperrereignisse `dbus-monitor`.

Diese Ausgabe verwendet ein eigenes Datenverzeichnis. Der bisherige Tauri-Arbeitsbereich wird weder geöffnet noch geändert. Unter Linux liegt der neue Bestand üblicherweise unter `~/.local/share/StickelbroeckLabs/ITOrganizerProNative/`.

## Einrichten und umziehen

1. Eine Master-Passphrase mit mindestens 12 Zeichen festlegen. Der Bestand beginnt vollständig leer.
2. Einen Server über Name und Adresse anlegen. Zugang, Sammlung und weitere Angaben bei Bedarf ergänzen.
3. Schlüssel, Passwörter/Tokens, Notizen, Anhänge und Git-Repositories dem Server zuordnen.
4. Unter Einstellungen eine verschlüsselte Komplettsicherung erstellen. Die Sicherungs-Passphrase sicher und getrennt aufbewahren.
5. Auf einem anderen System die Sicherung öffnen, Vorschau prüfen und eine neue Master-Passphrase festlegen. Die vollständige Wiederherstellung ersetzt den Zielbestand; die vorherige verschlüsselte Fassung bleibt als Wiederherstellungskopie erhalten.

Komplettsicherungen (`.itbackup`) und Serverpakete (`.itserver`) der bisherigen Ausgaben 0.3–0.6 werden gelesen. Das kleine Rust-Kompatibilitätsprogramm `itop-legacy-import` entschlüsselt ausschließlich das frühere age-Dateiformat. Neue Datenhaltung, Validierung und alle neuen Sicherheitsfunktionen laufen in C#. Schlüssel, die früher nur als Metadaten dokumentiert waren, bleiben solche: Die App erfindet weder Schlüsselmaterial noch Verbindungsnachweise.

Neue Sicherungen und Pakete verwenden ein eigenes versioniertes Format und können von der alten App nicht gelesen werden. Das Format ist unabhängig von Windows, macOS und Linux; Betriebssystempfade müssen nach einem Umzug angepasst werden. Die automatische Sicherung wird bei Wiederherstellung bewusst deaktiviert. KI-Freigaben werden nie übertragen.

## Funktionen

- Server und Sammlungen, Favoriten, Archiv, Suche, Vorlagen ohne Identitäten oder Zugangsdaten.
- Übersicht und Unterbereiche für SSH-Schlüssel, Zugänge, Dokumentation, Git, Wartung und Verlauf.
- Ed25519-Schlüsselerzeugung; Import von öffentlichen und privaten SSH-Schlüsseln, auch passphrasengeschützten; öffentliche Exporte und verschlüsselte Einzelpakete; lokale Rotation und Archivierung.
- Passwörter, API-Schlüssel und Tokens; zeitlich begrenztes Anzeigen und Kopieren. Die App löscht nach 30 Sekunden nur den selbst kopierten Inhalt, sofern er noch aktuell ist. Ein System-Zwischenablageverlauf kann eigene Kopien behalten.
- Notizen mit Archiv, Suche und verschlüsselten Anhängen; maximal 5 MB pro Anhang, insgesamt 20 MB. Der gesamte entschlüsselte Arbeitsbereich ist auf 40 MB begrenzt.
- Git-Zuordnungen mit Remote, Branch, Serverpfad, Schlüssel und separaten Zugangsdaten.
- Wiederkehrende Wartungs- und Zugangsprüfungen, Verantwortliche, lokaler Verlauf und KI-Zugriffsprotokoll.
- Einzelimport/-export mit Vorschau und Konfliktentscheidung; SSH-Konfigurationsimport ohne Ausführen von ProxyCommand, Includes oder anderen Direktiven.
- Vollständige verschlüsselte Sicherungen, automatische Sicherungen im entsperrten Zustand, Wiederherstellungskopie und unverschlüsseltes Notfallinventar ohne Geheimnisse.
- Heller und dunkler Modus, je Gerät gespeichert.

## Serverarbeitsfläche, Terminal und VNC

Links steht eine größenverstellbare Serverliste mit Suche, Sammlung, Umgebung, Favoriten und Archiv. Trefferzahlen und natürliche Sortierung erleichtern die Auswahl; Pfeiltasten navigieren aus der Suche und der Liste, Strg/Cmd+K fokussiert die Suche außerhalb aktiver Remote-Eingaben. Bei kleinen Fenstern startet die Liste eingeklappt und lässt sich über **Serverliste** öffnen. Globale Ansichten für Passwortmanager, SSH-Schlüssel und Einstellungen bleiben direkt erreichbar.

Die Suche kombiniert mehrere Wörter über die sichtbaren Angaben hinweg, etwa `produktion berlin nginx`. Deutsche Umlaute und ihre Umschrift werden gleich behandelt (`München` / `muenchen`, `Straße` / `strasse`). Interne Kennungen und JSON-Feldnamen erzeugen keine Treffer. Die gleiche Wortsuche steht bei Zugängen, Schlüsseln und Dokumentation zur Verfügung. Bei einer ausgefilterten aktuellen Auswahl bringt **Auswahl zeigen** den Server zurück in die Liste. Suchkopf und globale Werkzeuge bleiben beim Scrollen der Serverliste sichtbar.

Laufende SSH- und VNC-Sitzungen sind unten im Fenster als Schaltflächen mit Servernamen erreichbar. Ein Klick kehrt zur bestehenden Sitzung zurück und baut keine neue Verbindung auf. Während einer Trennanfrage ist ein weiteres Trennen kurz gesperrt, damit die Oberfläche nur tatsächlich angeforderte Abbrüche anzeigt.

Der Serverkopf zeigt Adresse und direkte Aktionen für SSH, VNC und Bearbeitung. **Übersicht**, **Verbindungen**, **Zugänge**, **Schlüssel** und **Dokumentation** bilden die Arbeitsfläche. Weitere Bereiche enthalten Git, Wartung, KI-Freigaben und Verlauf. Die Übersicht nennt Schlüsselbestand, Hostschlüsselbestätigung, zugeordnete Zugänge, Dokumentation und offene Termine. Fehlende Angaben lassen sich über die zugehörigen Aktionen ergänzen.

**SSH verbinden** öffnet ein natives Terminal mit Farben, Cursorsteuerung, Unicode, Auswahl, Größenänderung und bis zu 10.000 Zeilen Verlauf. Shell, vim und htop sind unterstützt. Ins Terminal klicken, um zu schreiben. Strg+C unterbricht den entfernten Prozess; Strg+Umschalt+C kopiert eine Auswahl, Strg+Umschalt+V oder das Kontextmenü fügt ein. Auf macOS gelten zusätzlich Cmd+C/V. Strg/Cmd+Umschalt+K gibt den Fokus an die Serversuche zurück; Tab, Pfeile und Escape bleiben sonst beim Terminal. Das Terminal verwendet den privaten SSH-Schlüssel des Servers und dessen bestätigten Host-Fingerprint. Je eine SSH- und VNC-Verbindung können gleichzeitig bestehen. Ein Serverwechsel in der Liste beendet keine Verbindung; eine neue Verbindung ersetzt die jeweilige bisherige Sitzung. Trennen, App-Sperre und Beenden schließen sie.

**VNC öffnen → Verbindung einrichten** speichert ein verschlüsseltes Profil: direkte Verbindung oder SSH-Tunnel, Zieladresse, VNC-Port (Standard 5900), SSH-Gateway und optional ein gespeichertes Passwort dieses Zielservers. Beim Tunnel zum selben Server ist das VNC-Ziel normalerweise `127.0.0.1`. Für einen anderen Gateway dessen verwalteten SSH-Server und die von dort erreichbare interne VNC-Adresse wählen. Der Gateway benötigt einen privaten Schlüssel und einen unabhängig bestätigten Host-Fingerprint. Der lokale Tunnel bindet ausschließlich an `127.0.0.1` mit automatisch gewähltem Port. VNC und Tunnel werden gemeinsam beendet; eine unabhängige SSH-Konsole bleibt beim VNC-Trennen erhalten.

Der Viewer unterstützt RFB 3.7/3.8 mit Raw-Encoding, klassische Passwortanmeldung oder Server ohne Anmeldung, Maus, Tastatur und Mausrad. Das Bild wird an die verfügbare Fläche angepasst. Klassische VNC-Passwörter verwenden höchstens acht Latin-1-Zeichen; überlange oder nicht darstellbare Werte werden abgewiesen. Ohne gespeicherten Zugang kann das Passwort für den Verbindungsaufbau eingegeben werden. Direkte VNC-Bildübertragung ist unverschlüsselt; dafür ein vertrauenswürdiges Netz oder VPN verwenden. TLS/VeNCrypt, VNC-Zwischenablage und dynamische Auflösungswechsel sind nicht Teil dieser Ausgabe. Maximal vier Millionen Bildpunkte.

**Passwortmanager** sucht nach Bezeichnung, Konto, Server und Repository und filtert nach Art und Server einschließlich fehlender Zuordnungen. Konto und Geheimnis lassen sich getrennt kopieren; Geheimnisse werden nach 15 Sekunden ausgeblendet, eigene Zwischenablageinhalte nach 30 Sekunden gelöscht, sofern unverändert. Im Zugangsformular erzeugt **Passwort erzeugen** standardmäßig 24 Zeichen mit wählbarer Länge und Zeichengruppen. Der VNC-Modus erzeugt acht ASCII-Zeichen. Erst **Speichern** übernimmt den Wert; ein entferntes Passwort wird dadurch nicht geändert.

**SSH-Schlüssel** zeigt sämtliche Server- und Git-Verwendungen mit direkten Links. **Server / Git zuordnen** ergänzt eine Zuordnung; **Zuordnung lösen** entfernt nur die gewählte Verwendung. Privates Schlüsselmaterial bleibt im Backend.

**Privaten Schlüssel exportieren** beim Schlüssel erzeugt eine mit eigener Passphrase geschützte OpenSSH-Datei (`.key`). Das Schlüsselmaterial wird direkt zwischen Backend und gebündeltem Exportmodul über Pipes verarbeitet; es entstehen keine temporären unverschlüsselten Schlüsseldateien. Der Fingerprint wird vor dem Schreiben mit dem Original verglichen. Dieser Standardexport verarbeitet OpenSSH-Schlüssel. Für ältere importierte PEM-Formate ist weiterhin das verschlüsselte `.itkey`-Schlüsselpaket mit aktivierter Option für private Schlüssel verfügbar. Rein öffentliche Schlüssel oder Metadaten haben keinen privaten Export.

## SSH und KI-Freigaben

Vor einer SSH-Anmeldung muss der Host-Fingerprint über einen unabhängigen Zugang verglichen und bestätigt werden. Die App zeigt keinen erfundenen Online-Status.

Eine KI-Freigabe gilt für genau einen Server, einen gewählten Umfang und 1–60 Minuten. Der lokale MCP-Broker unterstützt `server_context`, feste Diagnosebefehle, Git-Status/-Historie dokumentierter Checkouts und `request_change`. Änderungen und Deployments benötigen die Einzelbestätigung des vollständigen Befehls in der App. Die App muss geöffnet und entsperrt bleiben. Sperren, Widerrufen oder Ablauf entzieht den Zugriff und bricht laufende SSH-Verbindungen ab. Ein bereits gestarteter entfernter Prozess lässt sich dadurch nicht zuverlässig rückgängig machen oder beenden.

Die App zeigt den MCP-Startbefehl zur Übernahme in Codex oder Claude Code. Der Client erhält keine privaten Schlüssel und keine allgemeinen Tresorabfragen. Die Verbindung nutzt eine lokale Named Pipe mit Beschränkung auf denselben Betriebssystembenutzer. Das Clientprofil ist ein kurzlebiger Berechtigungsnachweis und gehört nicht in Git, Chats oder geteilte Ordner. Dokumentation wird im freigegebenen Serverkontext sichtbar: dort keine unabsichtlich freizugebenden Geheimnisse notieren.

## Bestandsverwaltung per MCP

Unter **Einstellungen → Bestandsverwaltung per MCP freigeben** oder in den globalen **KI-Freigaben** einen Clientnamen und 1–60 Minuten wählen. Die App zeigt die lokale MCP-Konfiguration. Diese Freigabe funktioniert auch bei einem leeren Bestand und benötigt weder SSH-Schlüsselmaterial noch eine Serververbindung. Sie erlaubt Zugriff auf die Metadaten und Dokumentation des gesamten Bestands; deshalb keine Geheimnisse in Notizen hinterlegen. Sie erlaubt keine SSH-Befehle und keinen Zugriff auf Zugangstresor, private Schlüssel, Anhänge oder Hostschlüsselbestätigungen.

Der Client erhält vier Werkzeuge:

- `catalog_list`: Server- und öffentliche Schlüsselmetadaten, je Liste bis zu 100 Einträge ab `offset`.
- `catalog_get_server`: Metadaten und Notizen eines Servers anhand seiner `serverId`.
- `catalog_preview_import`: Vorschau eines `batch` mit optionalen Listen `servers` und `keys`. Noch keine Speicherung.
- `catalog_apply_import`: Übernahme anhand der `previewId`. Wartet bis zu zwei Minuten auf die Einzelbestätigung der vollständigen Vorher-/Nachher-Vorschau in der App.

Server benötigen stabile `id`, `name` und `host`. Optional sind `port`, `user`, `protocol`, `project`, `environment`, `os`, `role`, `purpose`, `owner`, `network`, `keyId`, `services` und `notes`. Fehlende optionale Felder bleiben bei vorhandenen Servern erhalten. Neue Server nutzen die normalen App-Standardwerte und bleiben zunächst als vorgeschlagen markiert; technische Nachweise können in Notizen dokumentiert werden. Dienste werden ergänzt, nicht gelöscht. Notizen benötigen stabile `id`, `title` und `text`; `source` ist optional. Gleiche Notiz-ID aktualisiert die Notiz und erhält vorhandene Anhänge, andere Notizen bleiben erhalten. Ein öffentlicher Schlüssel benötigt `id`, `name` und `publicKey`; Fingerprints werden aus dem Schlüssel abgeleitet. `keyId` ordnet den Server einem importierten oder bereits vorhandenen Schlüssel zu. Private Schlüssel bei Bedarf separat direkt in der App importieren.

Server werden anhand ID, Name oder Zugangsziel zugeordnet, Schlüssel anhand Fingerprint. Mehrdeutige Zuordnungen, doppelte Eingabe-IDs und archivierte Ziele werden abgewiesen. Gleiche Daten erzeugen keine Duplikate. Pro Import sind höchstens 100 Server, 100 Schlüssel und 60 KB Eingabedaten erlaubt. Große Dokumentationen auf mehrere Pakete aufteilen. Eine Vorschau gilt fünf Minuten und nur für die ursprüngliche Freigabe. Sie wird beim Übernahmeversuch verbraucht. Zwischenzeitliche Änderungen an Servern oder Schlüsselmetadaten erfordern eine neue Vorschau. Sperren, Ablauf oder Widerruf verhindern die Übernahme. Änderungen werden mit einem Audit-Eintrag atomar im verschlüsselten Bestand gespeichert; betroffene SSH-Freigaben werden widerrufen. Die Oberfläche aktualisiert sich nach MCP-Änderungen automatisch.

Aus einer lokalen Bestandsaufnahme lassen sich Importargumente vorbereiten:

```bash
python3 scripts/prepare-inventory-import.py /pfad/server-bestand.json \
  --public-key /pfad/schluessel.pub --output /pfad/importpakete
```

Das Hilfsprogramm liest ausschließlich den angegebenen öffentlichen Schlüssel und Bestandsprotokolle innerhalb des Quellordners. Es verändert keinen Organizer-Bestand. Die erzeugten JSON-Dateien enthalten Betriebsdokumentation im Klartext und werden als Argumente an `catalog_preview_import` übergeben; es sind keine verschlüsselten `.itserver`-Pakete. Jedes Paket erst nach vorheriger Übernahme des letzten Pakets vorschauen, damit seine Bestandsrevision aktuell ist.

## Speicherung und Schutzgrenzen

Der komplette Arbeitsbereich wird mit AES-256-GCM authentifiziert verschlüsselt. Der Schlüssel wird mit PBKDF2-SHA256, 600.000 Iterationen und zufälligem Salt aus der Master-Passphrase abgeleitet. Neue Verschlüsselungen verwenden zufällige Nonces. Writes erfolgen über temporäre Datei, Flush und atomaren Austausch. Mutationen werden zuerst vollständig validiert. Dateiverweise und Exporte in den internen Datenordner werden abgewiesen.

Private Schlüssel werden nicht im normalen Oberflächen-Snapshot ausgegeben. Verwaltete C#-Strings können im Speicher nicht zuverlässig überschrieben werden; die Anwendung behauptet keine vollständige Speicherlöschung. Ein kompromittiertes Benutzerkonto oder Betriebssystem wird durch einen lokalen Tresor nicht abgesichert. Die Dateiverschlüsselung ersetzt keine vertrauenswürdige Geräteumgebung.

Die Inaktivitätssperre ist einstellbar. Unter Linux werden Bildschirm-Sperr- und Standby-Signale überwacht; eine fehlende Verbindung wird in Einstellungen angezeigt. Es gibt derzeit keinen Standby-Verzögerungsinhibitor. Auf Windows/macOS ist diese Systemereignisüberwachung noch nicht implementiert; die Inaktivitätssperre bleibt verfügbar.

Eine Änderung der Master-Passphrase verschlüsselt auch die lokale Wiederherstellungskopie neu. Bereits exportierte Sicherungen behalten ihre eigene bisherige Passphrase. Archivieren oder Entfernen lokaler Schlüssel widerruft keinen Eintrag in `authorized_keys` auf dem Server.

## Formatwechsel und Wiederherstellung

1.1.0 verwendet innerhalb der bisherigen AES-GCM-Hülle die Datenversion 2. Vorhandene native Datenversion 1 wird beim Lesen im Speicher übernommen. Vor der ersten geänderten Speicherung bleibt die ursprüngliche verschlüsselte Datei als `workspace.itvault.pre-v2` erhalten, zusätzlich zur laufenden `.previous`-Kopie. Ein Passphrasenwechsel schützt auch diese aktive Rückfallkopie mit der neuen Passphrase. Beim vollständigen Ersetzen wird eine vorhandene Upgrade-Kopie unter `.pre-v2.restore-<Kennung>` archiviert; dafür bleibt die damalige Master-Passphrase erforderlich. Ältere native Programme können Datenversion 2 nicht lesen.

Komplettsicherungen erhalten VNC-Profile und alle enthaltenen Server-/Zugangszuordnungen. Serverpakete erhalten enthaltene Passwortzuordnungen nur mit aktivierter Option für private Daten. Beim Import werden enthaltene Kennungen neu zugeordnet. Ein externer Gateway oder nicht enthaltener Zugang wird nicht automatisch anhand ähnlicher Daten zugeordnet: im importierten VNC-Profil ausdrücklich erneut auswählen. Vorlagen enthalten keine VNC-Identitäten.

## App-Info und Produktzeichen

Unter **Einstellungen → App-Info** stehen Produktname, tatsächlich kompilierte Version und Herausgeber. Das originale Stickelbroeck-Labs-Logo wird lokal eingebunden und bleibt in Hell und Dunkel lesbar. Die Website öffnet sich erst durch Anklicken des Links; er ist auch per Tastatur erreichbar.

Die native App verwendet ein eigenständiges blaues Serverregister als Fenster-, Launcher- und Paket-Icon. [SVG-Quellen, Exporte und Vorschautafel](../assets/app-icon/README.md) liegen getrennt vom Herausgeberlogo vor. Windows bettet die ICO-Datei in die EXE ein; der Cross-Build benötigt dafür `llvm-rc`, native Windows-Builds den Windows-SDK-Ressourcencompiler. Das Buildskript prüft das tatsächliche Zielbetriebssystem.

## Updates

Die native Ausgabe prüft ausschließlich `https://stickelbroeck.com/updates/it-organizer-pro/native.json` und die zugehörige Minisign-Signatur. Der bestehende Stickelbroeck-Veröffentlichungsschlüssel ist eingebettet. Downloads sind auf HTTPS und den Downloadpfad dieser Domain beschränkt; Weiterleitungen werden abgewiesen. Größe und SHA-256 werden gegen das signierte Manifest geprüft. Der neue Feed wird erst für eine veröffentlichte native Ausgabe angelegt. Bis dahin meldet die App, dass kein natives Update veröffentlicht wurde.

Das geprüfte Paket wird an einen gewählten Ort heruntergeladen. Die Installation erfolgt nach Schließen der App. Ein automatischer Austausch einer laufenden Installation ist nicht implementiert.

Die vollständige plattformweise Bedienabnahme steht in der [Abnahmecheckliste](MANUAL-ACCEPTANCE.md).

## Entwicklung und Prüfungen

- `dotnet run --project native/tests/Organizer.Tests.csproj` – Tresor, CRUD, Backups, Wiederherstellung, Migration, Pfadschutz und unabhängiger Minisign-Testvektor.
- `bash native/team/check-linux.sh` – Entwicklungsgrundlage für gemeinsame Arbeitsbereiche: echte Mehrclient-/TLS-Prüfung, Rollen, Einladungen, Konflikte und age-Verschlüsselung. Noch nicht in die App integriert; [Stand und Ausführung](team/README.md).
- `python3 native/tests/remote_test.py` – lokale SSH-Shell, VNC-Handschlag/Bild/Eingaben, VNC-Passwortprüfung, Sperr-Abbruch und verschlüsselter OpenSSH-Export mit unabhängiger Paramiko-Prüfung. Benötigt Paramiko/cryptography sowie den Debug-Backend-Build und `itop-key-export` im selben Verzeichnis.
- `python3 native/tests/catalog_mcp_test.py` – echte stdio-/Named-Pipe-MCP-Prüfung von Katalogfreigabe, Vorschau, Einzelbestätigung, Duplikaten, Datenerhalt, Widerruf und Sperre; benötigt einen Debug-Backend-Build und `ssh-keygen`, keine echten Serverzugänge.
- `cargo test --locked --manifest-path native/frontend/Cargo.toml` – Formular-Datenerhalt, natürliche Sortierung, Terminalsequenzen, UTF-8, Eingaben und Verlauf.
- `python native/tests/network_test.py` – echter lokaler SSH- und MCP-Test; benötigt Paramiko und einen Debug-Backend-Build. Ausschließlich künstliche Schlüssel und temporäre Verzeichnisse.
- `python3 native/tests/tui_test.py` – Linux-PTY mit echten Bash-, vim- und htop-Prozessen; alternativ `ITOP_TUI_CONTAINER` mit dem über `native/tests/Containerfile.tui` gebauten Podman-Testimage.
- Die Python-Netzwerktests verwenden `native/tests/requirements.txt` und unterstützen `ITOP_TEST_BACKEND` für Paketprüfungen.
- `native/scripts/build-linux.sh` – eigenständiges Linux-x64-Paket; benötigt .NET SDK 10 und Rust 1.98.1 oder neuer.
- `ITOP_OUTPUT_ROOT=/absoluter/vorschauordner ITOP_ARCHIVE_NAME=fluent-preview.tar.gz native/scripts/build-linux.sh` baut eine getrennte Linux-Vorschau. Die Ausgabe enthält Quellstand und Entwicklungsstatus in `BUILD-INFO.json`; der Produktions-Build enthält keinen UI-Testtreiber.
- `python3 native/tests/gui_fluent_test.py --frontend /pfad/zum/ui-test-frontend --backend /pfad/zum/backend --output /pfad/zu/nachweisen` prüft 33 native Ansichten einschließlich Arbeitsbereichen, Mitgliedern, Vergleich, Beitritt und App-Info sowie Befehls- und Passphraseneingaben mit egui-Tastaturereignissen. `--only szenario-name` führt einzelne Szenarien aus. In einem getrennten Grafikdesktop ausführen; sämtliche Bestände werden temporär angelegt.
- `python3 native/tests/gui_branding_test.py --frontend /pfad/zum/ui-test-frontend --production-frontend /pfad/zum/paket/IT-Organizer-Pro --backend /pfad/zum/paket/Organizer.Backend --xvfb /pfad/zu/Xvfb --output /pfad/zu/nachweisen` prüft vier App-Info-Darstellungen, den Herausgeberlink mit echtem Shift+Tab sowie das tatsächliche X11-Fenster-Icon, den gebündelten Backendstart und reguläres Schließen des Produktionspakets. Benötigt python-xlib, Pillow, Xvfb und xauth; Display, D-Bus und Daten werden temporär getrennt angelegt.
- `uv run --no-project --with python-xlib==0.33 --with pillow==12.3.0 python native/tests/gui_admin_test.py --frontend /pfad/zum/produktionsfrontend --backend /pfad/zum/backend --xvfb /pfad/zu/Xvfb --output /pfad/zu/nachweisen` prüft das reguläre Linux-Programm mit echten X11-Tastaturereignissen: Einrichtung, erweiterte Serverfelder, sichtbaren Fokus bei 1280×860 und 820×620, Speicherung und verschlüsselte Wiederöffnung sowie reguläres Schließen beider Programme. Benötigt Xvfb, xauth und Tesseract mit englischen Sprachdaten. Display, D-Bus, XDG-Verzeichnisse und Bestand werden getrennt angelegt; kein Zugriff auf den produktiven Desktop.
- `python3 native/tests/gui_comparison_test.py --frontend /pfad/zum/ui-test-frontend --backend /pfad/zum/backend --output /pfad/zu/nachweisen` prüft gegen einen tatsächlichen lokalen Koordinator 110 Notizkonflikte: vollständige Unicode-Werte, Vor-/Zurückblättern mit erhaltener Auswahl und Übernahme in mehreren Auswahlpaketen. Erfordert den gebauten Koordinator und einen getrennten Grafikdesktop; ausschließlich temporäre Bestände.
- `python3 native/tests/gui_large_rpc_test.py --frontend /pfad/zum/ui-test-frontend --backend /pfad/zum/backend --fixture-builder /pfad/zu/Organizer.Tests.dll --output /pfad/zu/nachweisen` prüft eine tatsächliche Ansicht über 40 MB und eine Serverbearbeitung über 5 MB durch das normale Formular: Tastatureingabe, Speichern, vollständige Notiz-Prüfsumme, Sperren und erneutes Entsperren. Der Fixture-Builder stammt aus `native/tests`; ausschließlich im getrennten Grafikdesktop und mit temporärem Bestand ausführen.
- `python3 native/tests/gui_system_theme_test.py --frontend /pfad/zum/ui-test-frontend --backend /pfad/zum/backend --output /pfad/zu/nachweisen` prüft im getrennten Linux-KDE-Desktop echte Portal-Farbschemawechsel, persönliche Vorgaben per Tastatur, erhaltene Formulareingaben und aktive SSH-/VNC-Verbindungen, Dienstneustart sowie fehlendes Portal. Erfordert die Python-Testabhängigkeiten und private, gemeinsame XDG-Verzeichnisse unter einem temporären `itop-*`-Ordner; der Test lehnt den produktiven Desktop ab. Nur der Portalprozess dieses Testdesktops wird neu gestartet. `--initial-only` dient der isolierten Prüfung des anfänglichen Systemfarbschemas.
- `python3 native/tests/gui_team_test.py --frontend /pfad/zum/ui-test-frontend --backend /pfad/zum/backend --output /pfad/zu/nachweisen` prüft zwei tatsächliche Frontends gegen den lokalen Koordinator: Einrichtung/Beitritt, Rollen, Clipboard-Fristen, parallele Bearbeitung und Vergleich, echte SSH-/VNC-Sitzungen, Kontextwechsel und Entzug. Erfordert einen gebauten Koordinator, die Python-Testabhängigkeiten und einen getrennten Grafikdesktop; [Bedienung und Stand](team/README.md).
- `python3 native/tests/gui_production_smoke.py --frontend /pfad/zum/IT-Organizer-Pro --output /pfad/zu/nachweisen` prüft unter Linux den tatsächlichen Produktionsstart mit Grafikinitialisierung und gebündeltem Backend in einem temporären Bestand. In einem getrennten Grafikdesktop ausführen; die Testprozesse werden anschließend beendet. `--kwin-close` prüft im privaten KWin-Desktop das reguläre Schließen genau dieses Prozessfensters und das anschließende Backend-Ende. `--theme-screenshots` erstellt dort zusätzlich über Spectacle Aufnahmen tatsächlicher Desktop-Farbschemawechsel, ohne UI-Testcode im Programm.
- `ui-test` ist ein ausdrücklich aktiviertes Rust-Testfeature für Bildschirmaufnahmen. Veröffentlichte Builds enthalten es nicht. Testdaten werden nie in einen Produktiv-Arbeitsbereich eingefügt.

Lokale Prüfungen ersetzen keine unabhängige Sicherheitsprüfung. Windows- und macOS-Builds sowie deren Signierung/Notarisierung müssen separat geprüft werden. Der bisherige stabile Download wird durch diesen Arbeitsstand nicht ersetzt.
