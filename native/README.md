# IT-Organizer Pro – native Desktop-Ausgabe

C#/.NET 10 enthält die Daten- und Sicherheitslogik. Rust/egui stellt die native Oberfläche dar. Die Anwendung benötigt keinen Browser, keinen Webserver und kein Benutzerkonto. Es werden keine Beispieldaten angelegt.

Für Linux x64, Windows x64 und macOS ab Version 15 (Apple Silicon und Intel) gibt es fertige Desktop-Pakete. Im Downloadkatalog stehen die stabilen Versionen je Plattform. Die Mac-Apps tragen eine Ad-hoc-Signatur und werden ohne Apple-Notarisierung angeboten. [Downloadkatalog](https://stickelbroeck-labs.de/projekte/it-organizer-pro/#downloads) · [Prüfsummen und Plattformtests](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/distribution/README.md)

## Version 1.2.2

Auf dem neuen Sperrbildschirm sitzt Ping auf einem animierten Terminal. Beim Tippen hält sie sich die Augen zu. In hohen Fenstern steht das Terminal über dem Formular. Unter **Einstellungen → Darstellung** kannst du Ping ausblenden oder die Bewegung reduzieren.

Beim Update von **1.2.0** bleibt das Tresorformat gleich.

### Umstieg von Versionen vor 1.2.0

Vor dem Wechsel sichere den bisherigen Bestand und bewahre die zugehörige Passphrase auf. Beim ersten Entsperren mit der Master-Passphrase aktualisiert die App den Tresor und die zugehörigen lokalen Rückfallkopien. Ältere Ausgaben können das neue Format nicht öffnen. Richte die Geräteentsperrung danach erneut ein.

- Der Tresor schützt seine Daten mit einem zufälligen 256-Bit-Schlüssel und AES-GCM. Argon2id schützt den Schlüssel mit der Master-Passphrase.
- Neue Komplettsicherungen brauchen auf dem Zielgerät die Master-Passphrase vom Zeitpunkt der Sicherung. Bei alten Sicherungen gilt die damalige Sicherungs-Passphrase.
- MCP kann nach lokaler Freigabe Verbindungen öffnen und Einträge anlegen oder ändern. Gespeicherte Inhalte und Sitzungsdaten bleiben in der App. Richte benötigte Freigaben neu ein.
- Unter macOS 15 oder neuer enthalten die Pakete für Apple Silicon und Intel das RDP-Modul. Auf Macs mit Touch ID und Secure Enclave ist nach der ersten Anmeldung eine Entsperrung per Fingerabdruck möglich.

## Linux x64 mit RDP · 1.2.2

**Update ab 1.1.2** – Sichere den Arbeitsbereich, speichere Änderungen und beende offene Verbindungen. Wähle **Einstellungen → App-Info → Nach Updates suchen → Update installieren und neu starten**. Kontrolliere nach dem Neustart unter **App-Info**, ob 1.2.2 angezeigt wird. Du brauchst Schreibzugriff auf den Programmordner.

**Neu installieren** – Entpacke das [Linux-Paket](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.2.2) in einen eigenen Ordner. [Prüfsummen und Signaturen](https://github.com/ST1CKEL/it-organizer-pro/blob/v1.2.2/native/distribution/README.md#version-122) · [Start unter Linux](#start-unter-linux)

**RDP im Tab** – Öffne die RDP-Schnellverbindung oder doppelklicke auf einen RDP-Server. Das Paket enthält FreeRDP und WinPR 3.34.2. Die Änderung am Verbindungsmodul soll nach dem Trennen über ein RD-Gateway auch die HTTPS-Verbindung beenden.

**Tastatur** – Unter **Sitzung → Tastenkombination senden → Ausführen öffnen · Win+R** kannst du den Windows-Dialog „Ausführen“ öffnen, auch wenn Linux die Tastenkombination selbst verwendet. Danach soll die Tastatur wieder den aktiven Remotedesktop bedienen. Zum Schließen drücke **Esc** oder wähle im selben Menü **Escape · Esc**.

## Windows x64 mit RDP · 1.2.2

**RDP-Diagnose** – Wenn die Anmeldung scheitert, zeigt die App den Verbindungsschritt, die Wartezeit und passende Hinweise. Mit **Diagnose kopieren** erhältst du Version, Fehlercode, Verbindungsweg, Schritt und Dauer. Namen, Serveradressen und Zugangsdaten bleiben außen vor. Der RDP-Client erkennt beim Verbindungsabbau, wenn das Gateway den Kanal bereits geschlossen hat.

**MFA am Gateway** – Bei langen MFA-Anfragen zeigt der RDP-Tab an, dass die Anmeldung weiterläuft. Unter **Gateways** kannst du ein [PowerShell-Skript für die Gateway-Administration](rdp/README.md#lange-mfa-freigaben-am-rd-gateway) speichern. Die Wartezeit am Gateway lässt sich auf dem getesteten Windows Server 2025 separat anpassen. Das Update ändert keine Servereinstellungen.

**Nach einer fehlgeschlagenen Anmeldung** – Über **Anmeldung prüfen …** kannst du bei einem gespeicherten Server die Einstellungen kontrollieren. Erst wenn du eine neue Verbindung startest, kann eine neue MFA-Anfrage entstehen. Bestätige nur die aktuelle Anfrage. Wenn das Gateway lediglich den Zugriff verweigert, kann die App eine Ablehnung, eine ausgebliebene Antwort und einen Ausfall des MFA-Dienstes nicht sicher unterscheiden. Die genaue Ursache steht gegebenenfalls im Gateway- oder MFA-Protokoll.

**Vor dem Update** – Windows braucht für interne RDP-Sitzungen aktuelle Sperrinformationen für beide Endpunkte und die ausstellenden Zwischenzertifikate. Bei widerrufenen oder nicht prüfbaren Zertifikaten stoppt die App die Verbindung zum betroffenen Endpunkt. Auch ein gespeicherter Fingerabdruck erlaubt keine Ausnahme. [Voraussetzungen und Abhilfe](rdp/README.md#zertifikate-und-rd-gateway)

**Update ab 1.1.4** – Sichere deinen Arbeitsbereich unter **Einstellungen → Sicherungen** und beende offene Sitzungen. Wähle **Einstellungen → App-Info → Nach Updates suchen → Update installieren und neu starten**. KICO liefert 1.2.2 ohne separaten Assistenten. Solange Daten ankommen, läuft der Paketdownload ohne feste Gesamtdauer. Prüfe nach dem Neustart unter **App-Info**, ob 1.2.2 angezeigt wird. Bei älteren Versionen die angebotenen Zwischenschritte einzeln installieren und erneut nach Updates suchen.

**Neu installieren** – Lade das [vollständige Windows-Paket](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.2.2) herunter und entpacke es in einen leeren, beschreibbaren Ordner. Starte unter `windows-x64/IT-Organizer-Pro` die Datei `IT-Organizer-Pro.exe`. Lass alle Dateien zusammen. Das Paket enthält FreeRDP und WinPR 3.34.2 sowie OpenSSL 3.5.10 LTS. Per Doppelklick auf einen RDP-Server oder über **RDP-Schnellverbindung** öffnet sich die Sitzung in einem Tab.

Die App nutzt eine installierte [.NET 10 Runtime für Windows x64](https://dotnet.microsoft.com/de-de/download/dotnet/10.0) ab 10.0.16 innerhalb der 10.0-Reihe oder die geprüfte Laufzeit im Benutzerprofil. Fehlen beide, lädt sie einmalig rund 37 MB direkt von Microsoft. Bei gesperrtem Zugriff auf `builds.dotnet.microsoft.com` installiere die Laufzeit vorab.

Der Herausgeber verwendet ein selbst ausgestelltes Authenticode-Zertifikat. Windows kann eine Warnung zum unbekannten Herausgeber anzeigen. Vor dem Ausführen die [Signaturhinweise und Prüfsummen](https://github.com/ST1CKEL/it-organizer-pro/blob/v1.2.2/native/distribution/README.md) beachten. Bei abweichenden Werten abbrechen.

## Weitere Plattformen und bisherige Prüfstände

Die native App verbindet die dunkelgrüne Navigation mit weißen Inhaltsflächen im hellen Modus und Anthrazit im dunklen Modus. Auf der Startseite erreichst du Favoriten, Termine und Werkzeuge direkt. Serverübersicht und Einstellungen passen die Anordnung der Karten an die Fensterbreite an. [Gestaltung und Bedienung](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/DESIGN-2026.md#aktuelle-arbeitsfläche)

Vor dem ersten Öffnen eines bestehenden Tresors eine verschlüsselte Sicherung erstellen. Ältere Programmstände können neue Felder ablehnen. Die macOS-Ausgabe 1.2.2 unterstützt [RDP im Tab](rdp/README.md#macos) mit einem eigenen Verbindungsmodul. [Prüfbericht](VALIDATION.md)

Am 10. Dezember 2026 lieferte der stabile Updatekanal **1.1.2 für Linux und Windows** sowie **1.1.0 für macOS auf Apple Silicon und Intel**. In den dokumentierten Updatetests unter Fedora 45 und Windows 11 ließ sich der verschlüsselte Arbeitsbereich nach dem Neustart mit der bisherigen Passphrase öffnen. [Paketdaten und Updatetests](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/distribution/README.md)

Auf `main` behebt der Quellstand `0be07a5` einen Verbindungsabbruch bei der MCP-Importvorschau auf Apple Silicon. Alle fünf CI-Jobs für diesen Stand waren erfolgreich. [Prüfbericht zum MCP-Fix](VALIDATION.md#mcp-verbindungen-auf-macos-arm64)

## Bedienung

**Für den täglichen Betrieb** findest du hier die Anleitungen für [Passwortmanager, TOTP und Import](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/PASSWORTMANAGER.md), [Teamgruppen und MCP](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/TEAM-MCP.md) sowie [RDP, Ansichten und Aufnahme](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/rdp/README.md).

**Serverkatze Ping** sitzt auf dem Sperrbildschirm auf einem kleinen Terminal. Die Animation zeigt vorgegebene Befehle und Antworten. Sie führt keine Befehle aus und zeigt keine Eingaben an. Bei wenig Platz sitzt Ping neben dem App-Namen. Mit **Bewegung reduzieren** bleibt der Terminalinhalt statisch.

Sobald `scp nas:lachs /napf/` bei 100 % ankommt, angelt sich Ping den Lachs mit der Pfote aus dem Terminal und verputzt ihn in drei Bissen. Wenn du anfängst zu tippen, lässt sie den Fisch sofort los und hält sich die Augen zu.

Ping winkt dir zweimal zum Abschied, wenn du den Arbeitsbereich sperrst oder die automatische Sperre greift. Mit **Bewegung reduzieren** hebt sie kurz eine Pfote und hält sie still.

Wenn Ping wach ist, folgt sie dem Mauszeiger im Fenster mit den Augen. Kommst du ihr zu nahe, schnappt sie einmal mit der linken oder rechten Pfote nach dem Zeiger. Bewegst du ihn weg und wieder zu ihr, versucht sie es erneut. Verlässt der Zeiger das Fenster, schaut sie wieder geradeaus.

Nach einer Minute ohne Eingabe schläft Ping auf dem Sperrbildschirm ein. Über ihrem Kopf erscheinen drei kleine Z. Bewegst du die Maus im Fenster oder drückst eine Taste, wacht sie auf, gähnt und streckt die Vorderpfoten aus. Mit **Bewegung reduzieren** schaut Ping geradeaus, lässt die Pfoten unten und wechselt direkt zwischen Schlafen und Wachsein.

Sobald du deine Passphrase eingibst, einfügst oder wiederholst, hält sich Ping die Augen zu. Bei einer falschen Passphrase oder einer veränderten Tresordatei blinzelt sie kurz zwischen den Pfoten hervor. Sobald du erneut tippst, hält sie sich die Augen wieder zu.

Entsperrst du deinen Arbeitsbereich mit der richtigen Passphrase, begrüßt dich Ping auf der Startseite mit einem kleinen Freudensprung und einem Pixelherz. Mit **Bewegung reduzieren** lächelt sie im Sitzen und zeigt das Herz.

Danach schläft Ping neben der Servergrafik. Klicke sie an oder wähle sie mit Tab aus und drücke die Leertaste. Ping fängt ein Datenpaket und antwortet mit einem Terminalwitz. Die App führt dabei keinen Befehl aus. Unter **Einstellungen → Darstellung** kannst du Ping auf beiden Bildschirmen ausblenden. Mit **Bewegung reduzieren** wechseln die Posen sofort und die Antwort erscheint ohne Animation.

Ein Doppelklick im Serververzeichnis startet SSH oder RDP und führt bei fehlenden Angaben zur Einrichtung. Über den Rechtsklick öffnest du Verbindungen, Zugänge, Dokumentation und Wartung, kopierst eine Adresse oder änderst den Favoritenstatus. Ziehe einen Server auf einen anderen Kundenordner und bestätige den Wechsel. Dabei ändert sich die Sammlung im aktuellen Arbeitsbereich. Bereits angelegte Teamgruppen und explizite Passwortzuordnungen bleiben bestehen.

Ein Klick auf den Kundennamen öffnet die Tabelle mit den Ansichten **Windows**, **Linux**, **Netzwerk**, **Weitere** und **Doku**. Die App wertet Rolle und Betriebssystem aus. Fehlt das Betriebssystem, ordnet sie RDP unter Windows und SSH unter Linux ein. Doku zeigt Einträge mit einer Beschreibung oder aktiven Notizen. Rot markiert Produktion, Gelb Staging und Test, Grün Entwicklung und Labor.

**Zuletzt verbunden** auf der Startseite öffnet gespeicherte Ziele erneut. Der Verlauf liegt lokal verschlüsselt in `recent.dat`, getrennt nach Arbeitsbereich. Er enthält höchstens 100 Verbindungen insgesamt. Pro Arbeitsbereich zeigt die App bis zu zwölf Ziele an. **Verlauf leeren** entfernt die Einträge des aktuellen Bereichs. Temporäre RDP-Ziele gehören nicht zum Verlauf.

Die native Arbeitsfläche orientiert sich am Devolutions Remote Desktop Manager. Die obere Leiste enthält den Arbeitsbereichswechsler, **Global suchen**, **Importieren** und **Sperren**. Die **Einstellungen** haben vier Seiten. Unter **Darstellung** wählst du Farbschema, Abstände und reduzierte Bewegung. **Sicherungen** enthält Sicherungsplan und Wiederherstellung. **Sicherheit** bündelt Sperrzeit, Master-Passphrase und Freigaben für die Bestandsverwaltung. **App-Info** zeigt Version, Herausgeber und Updateprüfung. Die Gerätepräferenzen liegen in `preferences.json`. Die App berücksichtigt beim Lesen auch eine frühere `appearance`-Datei.

Unter Linux folgt **System** dem Farbschema des Desktop-Portals, unter Windows der App-Farbvorgabe aus UISettings. Änderungen werden während der Nutzung übernommen. **Hell** und **Dunkel** bleiben feste Vorgaben. Ein fehlender Einstellungsdienst blockiert weder den Start noch die manuelle Auswahl; nach Rückkehr des Dienstes wird wieder aktualisiert. Formularinhalte und laufende Sitzungen bleiben beim Wechsel erhalten.

**Global suchen** in der App-Leiste oder **Strg/Cmd+Umschalt+P** öffnet die Befehlsübersicht. Du kannst Server, Kundensammlungen, Notizen, Termine, Git-Einträge, Vorlagen, Kontonamen, SSH-Schlüssel und Aktionen suchen. Die Suche erfasst sichtbare Dokumentation. Hinterlege dort keine Passwörter. Mit `MCP` findest du die KI-Freigaben. Auch einzelne Einstellungsseiten lassen sich direkt öffnen, etwa mit `Sperrzeit` oder `Sicherungsplan`. Die Pfeiltasten wählen einen Treffer, die Eingabetaste öffnet ihn und Escape schließt die Übersicht. Laufende Sitzungen lassen sich hier wieder aufrufen. Geheime Werte sind von der Suche ausgeschlossen. Während der Bearbeitung eines Formulars, der Anzeige eines Geheimnisses oder einer Bestätigung bleibt die Übersicht geschlossen.

Für gemeinsame Bestände mit Rollen, Einladungen, Konfliktvergleich und Versionsverlauf betreibt das Team einen eigenen [Koordinationsdienst](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/team/README.md). Unter **Arbeitsbereiche → Gruppe für Kunden oder Server anlegen** kannst du ausgewählte Server und Verbindungsdaten ohne Tresoreinträge teilen. Jede Gruppe erhält einen eigenen verschlüsselten Bestand. Alle Mitglieder können dessen gesamten Inhalt einschließlich später hinzugefügter Passwörter und privater Schlüssel lesen. Der lokale Einzelbestand funktioniert eigenständig. [Anleitung zu Gruppen, Sicherungen und KI-Freigaben](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/TEAM-MCP.md)

## Start unter Linux

Das TAR.GZ-Archiv in einen dauerhaften Ordner entpacken und `IT-Organizer-Pro` starten. Die .NET-Laufzeit liegt im Paket. `install-launcher.sh` erstellt optional einen Eintrag im Anwendungsmenü (benötigt Python 3). Die App selbst benötigt kein Python. Die Oberfläche benötigt einen Grafiktreiber mit OpenGL 2.0 oder neuer und eine X11- oder Wayland-Sitzung. Für Dateidialoge verwendet sie ein XDG-Desktop-Portal und für die Erkennung der Bildschirmsperre `dbus-monitor`.

Die Oberfläche setzt glibc ab 2.35 voraus. Für RDP im Tab benötigt das Linux-Paket zusätzlich OpenSSL 3 (`libssl.so.3` und `libcrypto.so.3`) und zlib (`libz.so.1`) aus der Distribution. FreeRDP musst du nicht separat installieren. Der RDP-Prozess benötigt Zugriff auf `/proc` und muss aus einem versiegelten Speicherbereich (`memfd`) starten dürfen. Falls er nicht starten kann, bleibt der Tresor nutzbar.

Diese Ausgabe verwendet ein eigenes Datenverzeichnis. Der bisherige Tauri-Arbeitsbereich wird weder geöffnet noch geändert. Unter Linux liegt der neue Bestand üblicherweise unter `~/.local/share/StickelbroeckLabs/ITOrganizerProNative/`.

## Start unter Windows und macOS

Unter Windows das ZIP vollständig in einen dauerhaften Ordner entpacken und `IT-Organizer-Pro.exe` aus diesem Ordner starten. Ein Grafiktreiber mit OpenGL 2.0 oder neuer ist erforderlich. Das Paket enthält die Laufzeitbibliotheken.

Verwende auf einem Mac mit Apple-Chip das native Paket `macos-aarch64` und auf einem Intel-Mac `macos-x86_64`. Beide Varianten enthalten die App, ihre Hilfsprogramme und das RDP-Modul in der jeweiligen Prozessorarchitektur. Für den Betrieb ist Rosetta nicht erforderlich.

Unter macOS das passende ZIP entpacken und `IT-Organizer Pro.app` in den Programme-Ordner verschieben. Die Pakete setzen mindestens macOS 15 voraus. Details zu Signaturen und den geprüften Paketen stehen im [Veröffentlichungsprotokoll](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/distribution/README.md).

Die frühere Vorschau vom 3. November erschien für Apple Silicon. [Prüfbericht zur November-Vorschau](https://github.com/ST1CKEL/it-organizer-pro/blob/main/docs/MACOS-RELEASE-2026-11-03.md)

### Lokaler Build unter macOS

```bash
bash native/scripts/build-macos.sh
npm start
```

Das Skript prüft den Paketstart mit temporären Daten. Für **RDP im Tab** folge vor dem Build der [Anleitung für das portable RDP-Modul](rdp/README.md#macos). Ohne Modul benötigt die Schnellverbindung einen externen Client für RDP-Links.

`native/scripts/build-macos.sh` erstellt auf einem Apple-Silicon-Mac ein ARM64-Paket, auf einem Intel-Mac ein x64-Paket. Benötigt werden Xcode Command Line Tools, .NET SDK 10.0.402, Rust (geprüft mit 1.98.1) und Python ab 3.11. `DOTNET_BIN`, `CARGO_BIN` und `PYTHON_BIN` erlauben eigene Werkzeugpfade; .NET wird auch unter `~/.local/share/it-organizer-dev/dotnet/` und Cargo unter `~/.cargo/bin/` gesucht. Falls das mit Xcode gelieferte `python3` zu alt ist, sucht das Skript auch nach versionierten Befehlen wie `python3.12` im Suchpfad.

Mit `ITOP_MAC_ARCH=x86_64` lässt sich auf Apple Silicon auch die Intel-Ausgabe bauen. Installiere dafür das Rust-Ziel `x86_64-apple-darwin` und für den Starttest Rosetta. Ein Release benötigt die geprüften RDP-Quellarchive in `ITOP_RDP_INPUTS` und die Option `--stable-candidate`.

Das Skript legt die App, das ZIP und dessen SHA-256-Prüfsumme unter `~/Library/Developer/IT-Organizer-Pro/builds/<Git-Kurzkennung>/` ab. Dort findest du `macos-arm64/IT-Organizer Pro.app` oder `macos-x64/IT-Organizer Pro.app`. Der Ordner liegt außerhalb synchronisierter Dokumente, weil Dateianbieter nach dem Signieren Finder-Metadaten anfügen können. Das kann die Signaturprüfung verhindern. Die App enthält die .NET-Laufzeit und ist lokal ad hoc signiert. Eine Apple-Developer-Signatur und Notarisierung stehen aus.

`npm start` sucht zuerst den Build der aktuellen Git-Kurzkennung und danach das Paket unter `native/output/`. Das Skript überschreibt keine vorhandenen Pakete. Für einen weiteren Build desselben Commits setze `ITOP_OUTPUT_ROOT` beim Bauen und Starten auf denselben freien, nicht synchronisierten Ordner. Dann sucht der Starter ausschließlich dort.

Im entsperrten Arbeitsbereich öffnet **Cmd+Komma** die Einstellungen. In Dialogen und aktiven SSH-, VNC- oder RDP-Ansichten ist das Kürzel ausgesetzt. **Cmd+Umschalt+O** öffnet die Sitzungsübersicht.

## Einrichten und umziehen

1. Beim ersten Start eine Master-Passphrase mit 15 bis 1.024 Zeichen eingeben, wiederholen und **Arbeitsbereich anlegen** wählen. Beim nächsten Start genügt die Passphrase und die Eingabetaste. **Sicherung wiederherstellen** ist direkt am Sperrbildschirm erreichbar, bei vorhandenem Bestand auch **Vorherigen Stand prüfen**.
2. Im leeren Bestand **Server hinzufügen** oder **Serverpaket importieren** wählen. Für einen neuen Server Name und Adresse eingeben und bei Bedarf Zugang, Sammlung und weitere Angaben ergänzen.
3. Schlüssel, Passwörter/Tokens, Notizen, Anhänge und Git-Repositories dem Server zuordnen.
4. Unter **Einstellungen → Sicherungen** eine verschlüsselte Komplettsicherung erstellen. Die beim Erstellen gültige Master-Passphrase getrennt von der Sicherung aufbewahren.
5. Auf einem anderen System die Sicherung mit dieser Master-Passphrase öffnen. Bei älteren Sicherungen gilt die damalige Sicherungs-Passphrase. Vorschau prüfen und die Master-Passphrase für das Zielgerät festlegen. Die vollständige Wiederherstellung ersetzt den Zielbestand; die vorherige verschlüsselte Fassung bleibt als Wiederherstellungskopie erhalten.

Komplettsicherungen (`.itbackup`) und Serverpakete (`.itserver`) der bisherigen Ausgaben 0.3–0.6 werden gelesen. Das kleine Rust-Kompatibilitätsprogramm `itop-legacy-import` entschlüsselt ausschließlich das frühere age-Dateiformat. Neue Datenhaltung, Validierung und alle neuen Sicherheitsfunktionen laufen in C#. Schlüssel, die früher nur als Metadaten dokumentiert waren, bleiben solche: Die App erfindet weder Schlüsselmaterial noch Verbindungsnachweise.

Neue Sicherungen und Pakete verwenden ein eigenes versioniertes Format und können von der alten App nicht gelesen werden. Das Format ist unabhängig von Windows, macOS und Linux; Betriebssystempfade müssen nach einem Umzug angepasst werden. Nach der Wiederherstellung einer portablen Sicherung ist der Sicherungsplan am Zielgerät ausgeschaltet. KI-Freigaben werden nie übertragen.

**Einstellungen → Sicherungen** zeigt für den ausgewählten Bestand den letzten Erfolg, das Sicherungsziel und den nächsten Termin. Der lokale Bestand und jedes Team haben auf diesem Gerät eigene Sicherungspläne und Aufbewahrungsgrenzen. Alle neuen Komplettsicherungen verwenden die aktuelle Master-Passphrase dieses Geräts, auch nach Entsperrung per Fingerabdruck. Bei entsperrter App laufen der lokale Plan und der Plan des geöffneten Teams. Eine manuelle Sicherung verschiebt den automatischen Termin nicht. Neue Teamzugänge starten ohne Plan. Beim Umstieg von einem geräteweiten Plan übernehmen bereits eingerichtete Teamzugänge dessen Konfiguration und sichern beim nächsten fälligen Lauf neu. Frühere Dateien bleiben erhalten.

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

## Einstellungen und Dialoge

Unter **Einstellungen** findest du **Darstellung**, **Sicherungen**, **Sicherheit** und **App-Info**. Bei wenig Platz wechselst du den Bereich über das Auswahlfeld oben auf der Seite. Unter **Sicherungen → Wiederherstellung** kannst du eine Sicherungsdatei öffnen und die Auswirkungen auf den lokalen Bestand prüfen.

In Server-, Zugangs- und VNC-Formularen stehen zusammengehörige Felder unter einer Überschrift. Weitere Angaben lassen sich bei Bedarf einblenden. Bei langen Formularen scrollt der Inhalt, während die Abschlussaktionen erreichbar bleiben.

## Serverarbeitsfläche, Terminal und VNC

Nach dem Entsperren öffnet sich die **Startseite**. Im Schnellzugriff stehen bis zu fünf aktive Server mit ihren Hostnamen. Favoriten sind mit einem Stern gekennzeichnet und stehen zuerst. Daneben oder darunter findest du die drei frühesten offenen Termine. Ein Klick auf eine Aufgabe öffnet die Wartung des zugehörigen Servers. Die Karten unter **Werkzeuge** führen direkt zu SSH-Schlüsseln, Servervorlagen und Arbeitsbereichen. Über den App-Namen oder den Eintrag **Startseite** in der Seitenleiste kommst du zurück.

Bei leerem Bestand kannst du den ersten Server mit Name und Adresse anlegen. Unter **Import und Teamzugang** kannst du ein Serverpaket öffnen, den Inhalt deiner SSH-Konfiguration einfügen oder dich mit einem Team verbinden. Zum Anlegen und Importieren brauchst du Schreibrechte. Sind alle Server archiviert, führt die Startseite direkt zum Archiv.

Das größenverstellbare Serververzeichnis gruppiert Server nach Sammlung. Der Pfeil klappt die Gruppe auf und zu. Der Sammlungsname öffnet eine Tabelle mit Name, Host, Umgebung und laufenden SSH-, VNC- und RDP-Sitzungen. Ein Klick auf eine Spaltenüberschrift sortiert die Tabelle, ein weiterer kehrt die Reihenfolge um. In schmalen Fenstern wählst du die Sortierung im Auswahlfeld. Du kannst innerhalb der Sammlung suchen, nur offene Sitzungen anzeigen und über eine Zeile die Serverdetails öffnen.

Unter **Serververzeichnis** steht die Anzahl aktiver oder archivierter Server. Sobald du suchst oder filterst, zeigt die Zeile Treffer und Gesamtzahl. Das **+** neben der Überschrift öffnet das Serverformular. **Aktiv** und **Archiv** wechseln den Bestand. Unter **Filter** wählst du Sammlung, Umgebung und Favoriten. Die gewählten Filter stehen unter den Registern. Das Kreuz im Suchfeld löscht nur den Suchtext. Die Verzeichnissuche und diese Filter gelten auch für die geöffnete Sammlung und bleiben beim Wechsel ins Archiv erhalten. **Filter → Filter zurücksetzen** löscht die Verzeichnissuche und die gewählten Filter. Findet die Suche nur im anderen Bestand Treffer, führt ein Klick dorthin. **Strg/Cmd+K** fokussiert die Verzeichnissuche außerhalb aktiver Remote-Eingaben. In beiden Suchfeldern wählen die Pfeiltasten einen Server und die Eingabetaste öffnet ihn. Bei kleinen Fenstern öffnet das Symbol links neben dem App-Namen das Verzeichnis.

Die Suche kombiniert mehrere Wörter über die sichtbaren Angaben hinweg, etwa `produktion berlin nginx`. Deutsche Umlaute und ihre Umschrift werden gleich behandelt (`München` / `muenchen`, `Straße` / `strasse`). Interne Kennungen und JSON-Feldnamen erzeugen keine Treffer. Die gleiche Wortsuche steht bei Zugängen, Schlüsseln und Dokumentation zur Verfügung. Bei einer ausgefilterten aktuellen Auswahl bringt **Auswahl zeigen** den Server zurück in die Liste. Beim Scrollen bleiben die Suche oben sowie **Startseite**, **Passwortmanager**, **Werkzeuge** und **Einstellungen** unten sichtbar. Unter **Werkzeuge** findest du SSH-Schlüssel, Gateways, alle Termine, Vorlagen, KI-Freigaben und Arbeitsbereiche.

Über der Arbeitsfläche zeigen Reiter die offenen SSH-, RDP- und VNC-Sitzungen mit ihrem Servernamen. In der Sitzung stehen Zieladresse, Verbindungsstatus und **Trennen** direkt über dem Terminal oder Desktop. Der linke Reiter führt zum zuvor geöffneten Serverbereich, zur Sammlung oder zur globalen Ansicht zurück. Nach dem Ende der Shell lässt sich die letzte Terminalausgabe im als **beendet** gekennzeichneten SSH-Reiter nachlesen.

Der Serverkopf zeigt Adresse, Umgebung und bei SSH den nächsten Schritt, etwa **Hostschlüssel prüfen** oder **SSH verbinden**. **Mehr** enthält unter anderem **Adresse kopieren** und den verschlüsselten Export. In einer schmalen Arbeitsfläche findest du hier auch **Bearbeiten** und wechselst über das Auswahlfeld neben **Mehr** den Serverbereich. Bei mehr Platz sind Übersicht, Verbindungen, Zugänge, Schlüssel und Dokumentation als Register sichtbar. Git, Wartung, KI-Freigaben und Verlauf stehen unter **Weitere Bereiche**.

Unter **Dokumentation** stehen die neuesten Notizen zuerst. Suche nach Titel, Text, Datum oder Dateiname. **Mit Anhängen** und **Archiv anzeigen** lassen sich kombinieren. **Vollständige Notiz lesen** öffnet einen langen Text. Unter **Git** kannst du nach Name, Remote, Pfad, Branch, Konto oder Notizen suchen und die Remote-Adresse direkt kopieren.

Die Serverübersicht zeigt die drei frühesten offenen Termine. **Wartung** führt zu allen Terminen des Servers. Unter **Alle Termine** kannst du den Bestand nach Aufgabe, Server, Verantwortlichen, Terminart oder Datum durchsuchen. **Bis heute fällig** zeigt offene Aufgaben mit heutigem oder früherem Fälligkeitsdatum. Der Servername am Termin öffnet dessen Wartungsansicht.

**SSH verbinden** öffnet ein natives Terminal mit Farben, Cursorsteuerung, Unicode, Auswahl, Größenänderung und bis zu 10.000 Zeilen Verlauf. Shell, vim und htop sind unterstützt. Ins Terminal klicken, um zu schreiben. Strg+C unterbricht den entfernten Prozess; Strg+Umschalt+C kopiert eine Auswahl, Strg+Umschalt+V oder das Kontextmenü fügt ein. Auf macOS gelten zusätzlich Cmd+C/V. Strg/Cmd+Umschalt+K gibt den Fokus an die Serversuche zurück; Tab, Pfeile und Escape bleiben sonst beim Terminal. Das Terminal verwendet den privaten SSH-Schlüssel des Servers und dessen bestätigten Host-Fingerprint. Beim Bestätigen merkt sich die App auch den Typ des Hostschlüssels, etwa Ed25519 oder RSA, und bietet beim Verbinden nur diesen Typ an. So legt der Server den bestätigten Schlüssel vor, auch wenn er weitere Schlüsseltypen besitzt. Früher bestätigte Hostschlüssel gelten ohne diese Einschränkung weiter; eine erneute Bestätigung ergänzt den Typ. Bis zu zwölf SSH- und VNC-Sitzungen können gleichzeitig bestehen. **+ SSH** öffnet ein weiteres Terminal desselben Servers. Ein Wechsel zwischen Tabs lässt die übrigen Verbindungen geöffnet. Ein Mittelklick auf einen Tab fragt vor dem Trennen nach. Die Tresorsperre trennt alle Sitzungen.

**SFTP** im SSH-Tab öffnet die Dateiansicht auf dem Zielserver. Die Verbindung verwendet denselben privaten SSH-Schlüssel und bestätigten Hostschlüssel. Über **Hochladen** sendest du eine lokale Datei ins angezeigte Verzeichnis. **Speichern** lädt eine reguläre Datei vom Server herunter. Es gilt ein Limit von 1 GiB pro Datei. Vorhandene Zieldateien bleiben erhalten. Die Ansicht zeigt maximal 2.000 Einträge. Nach Abbruch können auf dem Ziel temporäre Dateien mit der Endung `.part` verbleiben. Der erneute Klick auf **SFTP** führt zurück zum Terminal.

**VNC öffnen → Verbindung einrichten** speichert ein verschlüsseltes Profil: direkte Verbindung oder SSH-Tunnel, Zieladresse, VNC-Port (Standard 5900), SSH-Gateway und optional ein gespeichertes Passwort dieses Zielservers. Beim Tunnel zum selben Server ist das VNC-Ziel normalerweise `127.0.0.1`. Für einen anderen Gateway dessen verwalteten SSH-Server und die von dort erreichbare interne VNC-Adresse wählen. Der Gateway benötigt einen privaten Schlüssel und einen unabhängig bestätigten Host-Fingerprint. Der lokale Tunnel bindet ausschließlich an `127.0.0.1` mit automatisch gewähltem Port. VNC und Tunnel werden gemeinsam beendet; eine unabhängige SSH-Konsole bleibt beim VNC-Trennen erhalten.

Der Viewer unterstützt RFB 3.7/3.8 mit Raw-Encoding, klassische Passwortanmeldung oder Server ohne Anmeldung, Maus, Tastatur und Mausrad. Das Bild wird an die verfügbare Fläche angepasst. Klassische VNC-Passwörter verwenden höchstens acht Latin-1-Zeichen; überlange oder nicht darstellbare Werte werden abgewiesen. Ohne gespeicherten Zugang kann das Passwort für den Verbindungsaufbau eingegeben werden. Direkte VNC-Bildübertragung ist unverschlüsselt; dafür ein vertrauenswürdiges Netz oder VPN verwenden. TLS/VeNCrypt, VNC-Zwischenablage und dynamische Auflösungswechsel sind nicht Teil dieser Ausgabe. Maximal vier Millionen Bildpunkte.

Im **Passwortmanager** kannst du nach Bezeichnung, Konto, Dienst-URL, Server und Repository suchen. Über **Filter** grenzt du die Liste auf eine Zugangsart, einen Server oder Einträge ohne Serverzuordnung ein. Unter **Kopieren** wählst du direkt in der Zeile zwischen **Konto** und **Geheimnis**. Wähle die Bezeichnung, um die Zuordnung zu prüfen, das Geheimnis anzuzeigen oder den Zugang zu bearbeiten. Die Anzeige schließt nach 15 Sekunden. Ein kopiertes Geheimnis wird nach 30 Sekunden aus der Zwischenablage gelöscht, sofern es dort noch unverändert liegt. Im Zugangsformular erzeugt **Passwort erzeugen** standardmäßig 24 Zeichen mit wählbarer Länge und Zeichengruppen. Der VNC-Modus erzeugt acht ASCII-Zeichen. **Speichern** übernimmt den Wert in den Tresor.

Unter **SSH-Schlüssel** zeigt jede Zeile Name, Schlüsselstatus und Anzahl der Verwendungen. Wähle einen Namen, um den Fingerprint und die verknüpften Server und Git-Repositories zu sehen. **Server / Git zuordnen** öffnet die Zielauswahl. Prüfe den bisherigen Schlüssel des gewählten Servers oder Repositories und bestätige den Wechsel. **Zuordnung lösen** entfernt die gewählte Verwendung.

**Importieren → SSH-Schlüssel** in der App-Leiste legt den Schlüssel im Tresor des aktuellen Arbeitsbereichs ab. Über **Schlüssel hinzufügen → Importieren und zuordnen** im Schlüsselbereich eines Servers kannst du den importierten Schlüssel als dessen SSH-Zugang verwenden. Prüfe im Dialog den Servernamen und den bisherigen Schlüssel und bestätige die Zuordnung.

Im Menü **Exportieren** des ausgewählten Schlüssels findest du den öffentlichen Schlüssel, das verschlüsselte Schlüsselpaket (`.itkey`) und bei vorhandenem privaten Material den privaten Export. **Privaten Schlüssel exportieren** erzeugt eine mit eigener Passphrase geschützte OpenSSH-Datei (`.key`). Das Backend übergibt das Material über Pipes an das gebündelte Exportmodul und prüft vor dem Schreiben den Fingerprint. Für ältere importierte PEM-Formate verwende das Schlüsselpaket mit aktivierter Option für private Schlüssel.

## Geräteentsperrung

Unter **Einstellungen → Sicherheit** kannst du die zusätzliche Anmeldung für dein lokales Benutzerkonto aktivieren oder entfernen. Bestätige die Einrichtung mit deiner Master-Passphrase und der Systemanmeldung. Am Sperrbildschirm erscheint anschließend die zusätzliche Anmeldeoption. Nach Änderung der Master-Passphrase oder Wiederherstellung des Tresors ist eine neue Einrichtung nötig. Bewahre die Passphrase unabhängig davon sicher auf.

Die lokale Datei `device-unlock.json` enthält den verschlüsselten Tresorschlüssel. Ein zusätzlicher Zufallsschlüssel wird vom Betriebssystem geschützt. Bei Windows und Linux prüft die App die Nutzerbestätigung separat. Andere Programme mit Zugriff auf das angemeldete Systemkonto können unter Umständen auf denselben Schlüssel zugreifen. Auf gemeinsam genutzten Betriebssystemkonten sollte diese Option deaktiviert bleiben.

- **Windows 11** benötigt ein eingerichtetes [Windows Hello](https://learn.microsoft.com/en-us/windows/win32/api/userconsentverifierinterop/nf-userconsentverifierinterop-iuserconsentverifierinterop-requestverificationforwindowasync). Die Speicherung verwendet [DPAPI im Benutzerkontext](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata).
- **macOS** benötigt einen Mac mit Secure Enclave und eingerichtetem Touch ID. Wähle **Entsperren und Touch ID einrichten**, gib deine Master-Passphrase ein und drücke die Eingabetaste. Hast du die Passphrase bereits eingegeben, wähle direkt die Schaltfläche. Bestätige anschließend mit deinem Fingerabdruck. Mit **Einrichtung abbrechen** oder **Esc** kehrst du vor dem Absenden zur normalen Anmeldung zurück. Nach erfolgreicher Einrichtung erscheint beim nächsten Sperren **Mit Touch ID entsperren**. Die App verwendet [Apples Secure Enclave](https://developer.apple.com/documentation/cryptokit/secureenclave/p256/keyagreement/privatekey) mit [Bindung an die aktuellen Fingerabdrücke](https://developer.apple.com/documentation/security/secaccesscontrolcreateflags/biometrycurrentset). Wenn sich diese ändern, entsperre mit deiner Passphrase und richte Touch ID unter **Einstellungen → Sicherheit** erneut ein.
- **Linux** benötigt Secret Service, `secret-tool`, einen aktiven [Polkit](https://www.freedesktop.org/software/polkit/docs/latest/polkit.8.html)-Agenten und die [Polkit-Aktion aus dem Quellcode](https://github.com/ST1CKEL/it-organizer-pro/blob/v1.2.2/native/linux/de.stickelbroeck.it-organizer.unlock.policy). Sie erlaubt nur eine erneute Authentifizierung des aktiven lokalen Benutzers. Die Administration installiert die Richtlinie einmalig aus dem Ordner mit der geprüften Richtliniendatei.

```bash
sudo install -o root -g root -m 0644 de.stickelbroeck.it-organizer.unlock.policy /usr/share/polkit-1/actions/
```

Die App installiert keine systemweite Richtlinie automatisch. Ohne passende Systemdienste bleibt die Master-Passphrase verfügbar.

## Remotedesktop per RDP

Die Desktop-Pakete für Linux, Windows und macOS enthalten ein eigenes Modul auf Basis von [FreeRDP](https://github.com/FreeRDP/FreeRDP). Das Linux-Paket ab 1.1.11 enthält FreeRDP und WinPR direkt im Modul. Dem Windows-Paket liegen die Bibliotheken als DLLs bei. [Bau des Moduls](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/rdp/README.md)

Die [Sitzungsübersicht](rdp/README.md#mehrere-sitzungen-verwalten) führt die offenen SSH-, VNC- und RDP-Tabs zusammen. Per Rechtsklick kannst du Tabs anheften, benennen und gruppieren. Für gespeicherte Server bleiben Tabnamen und Gruppen nach dem Neustart auf diesem Gerät erhalten. Sie sind im lokalen Tresor verschlüsselt und erscheinen beim nächsten Verbinden wieder. **Strg+Umschalt+O** beziehungsweise **Cmd+Umschalt+O** öffnet die Suche nach Name, Gruppe oder Protokoll. Das Monitorsymbol neben einem Server führt zu seinen offenen Tabs. Im internen RDP-Tab findest du **Nur ansehen** und unter **Sitzung** die Tastenkombinationen und das [Bildschirmfoto](rdp/README.md#bildschirmfoto-speichern).

Über **Server hinzufügen → Aus .rdp-Datei übernehmen …** kannst du [ein lokales Verbindungsprofil prüfen](rdp/IMPORT.md). Die Schnellverbindung bietet über **Sitzung → Als Server speichern …** ein Formular mit Adresse und Port.

### Einen Server im Tab öffnen

1. Wähle **Server hinzufügen** und das Protokoll **RDP**. Trage Adresse und Port getrennt ein. Der Standardport ist 3389.
2. Unter **Verbindungen → Passwort hinzufügen** kannst du ein Windows-Konto mit Passwort speichern. Als Konto funktionieren auch `DOMÄNE\Benutzer` und `Benutzer@Domäne`. Schon gespeicherte Passwörter müssen dem Server zugeordnet sein.
3. Wähle unter **Verbindungen → RDP-Profil bearbeiten → Serverzugang** den passenden Zugang und speichere. Ohne Zuordnung fragt der Organizer die Anmeldedaten bei jedem Verbindungsaufbau ab.
4. Klicke **RDP verbinden**. Prüfe bei einer Zertifikatsmeldung den betroffenen Endpunkt und lasse die Ursache beheben. Bei einem Zertifikatswechsel den neuen SHA-256-Fingerabdruck unabhängig vergleichen, etwa mit der Serverkonsole. Einen im Profil hinterlegten Wert erst nach Prüfung aller 64 Stellen ändern.
5. Klicke in den Desktop, um Maus und Tastatur zu verwenden. Für die Windows-Sicherheitsansicht gibt es **Strg+Alt+Entf**. Über die Serverliste öffnest du weitere Desktops. Über die Tableiste wechselst du zwischen Eintragsdetails und laufenden Sitzungen.

Pro Server ist ein Tab möglich, insgesamt bis zu sechs RDP-Tabs. **Trennen** schließt die ausgewählte Verbindung. Tresorsperre, Wechsel des Arbeitsbereichs oder Beenden der App trennen alle internen Sitzungen. Programme in einer getrennten Windows-Sitzung können auf dem Ziel weiterlaufen. Zum Beenden dort abmelden.

### Ein RD-Gateway für mehrere Server verwenden

1. Öffne bei einem RDP-Server **Verbindungen → RD-Gateway anlegen**. Gib dem Gateway einen Namen und trage die HTTPS-Adresse als Hostnamen, den Port (standardmäßig 443) und das Gateway-Konto ein.
2. Speichere beim neuen Gateway unter **Gateway-Passwort hinzufügen** einen eigenen Zugang. Das Gateway steht als HTTPS-Server mit der Rolle `RD-Gateway` im Verzeichnis.
3. Gehe zum Zielserver zurück. Wähle unter **Verbindungen → RDP-Profil bearbeiten** das Gateway und dessen Zugang. Speichere die Auswahl. Wiederhole diesen Schritt für weitere Server. **Direkt verbinden** entfernt die Gateway-Zuordnung.

Das Gateway braucht ein gültiges Zertifikat für seinen Hostnamen. Windows prüft die Vertrauenskette und den Sperrstatus, Linux und macOS den von FreeRDP verwendeten CA-Speicher. Ein bestätigter Fingerabdruck gilt nur für den Zielserver. Fällt das Gateway aus, wird die Verbindung abgebrochen. Nach Änderungen von Zieladresse, Port oder zugehörigen Konten die Zuordnung vor der nächsten Verbindung kontrollieren. Vollständige Sicherungen enthalten die Profile. Beim Import einzelner Server erfolgt die Zuordnung neu.

Das integrierte Modul benötigt Netzwerkauthentifizierung (NLA). Unter **Mit Optionen verbinden** wählst du Konto und Bildschirmaufteilung. Über **F11** schaltest du Vollbild um. **Teilen** zeigt zwei RDP-Tabs nebeneinander oder untereinander. Über **Anordnung** tauschst du die Seiten. Ein Klick auf die inaktive Seite wählt sie aus. **Einzeln** zeigt wieder einen Desktop. Zwei virtuelle Monitore erscheinen im selben Fenster. Die dynamische Anpassung setzt Serverunterstützung für Display Control voraus.

Unter **Sitzung** kannst du eine Textzeile einmalig einfügen, einen einzelnen Neuversuch bei Verbindungsabbruch erlauben oder eine Aufnahme freigeben. Aufnahmen sind unverschlüsselte GIF-Dateien. Sie können sichtbare Anmeldedaten enthalten. Nur mit Berechtigung und an einem privaten Speicherort aufzeichnen. Laufwerke, Drucker und Audio werden nicht umgeleitet. Gespeicherte Passwörter gelangen vom Backend über eine anonyme Pipe an den Sitzungsprozess. MCP kann den lokalen Start anfragen. Bildschirm, Eingaben und Anmeldedaten bleiben dem Client verborgen.

### Schnellverbindung und externer Client

Die **RDP-Schnellverbindung** auf der Startseite öffnet mit FreeRDP einen internen Tab ohne gespeichertes Ziel. Für die externe Variante in der globalen Suche **RDP-Schnellverbindung extern** wählen. Für gespeicherte Ziele ohne Gateway und festen Fingerabdruck ist auch **Extern öffnen** möglich. Ohne installiertes Modul ist nur der externe Modus verfügbar. Der Organizer übergibt dem externen Client ausschließlich Host und Port. Die Anmeldung und Zertifikatsprüfung erfolgen dann im Client. Dieser kann einen eigenen Verlauf führen. Sperren und Beenden des Organizers lassen die externe Sitzung geöffnet.

Unter Linux startet zuerst Remmina mit RDP-Erweiterung, bei fehlendem Programm KRDC. Windows verwendet die [Remotedesktopverbindung](https://learn.microsoft.com/de-de/windows-server/administration/windows-commands/mstsc) mit Anmeldeaufforderung. Unter macOS wird ein Client für [Microsofts RDP-Links](https://learn.microsoft.com/en-us/windows-server/remote/remote-desktop-services/remote-desktop-uri) benötigt.

**Optionaler Browserzugang für Teams**

Mit **Verbindungen → Guacamole verknüpfen** hinterlegst du einen HTTPS-Link zum Portal oder zur Verbindung. HTTP ist nur auf dem lokalen Rechner erlaubt. Verwende Links ohne Anmeldedaten oder Abfrageparameter. Lösche den Feldinhalt zum Entfernen. Der Link wird mit dem Server in einem gemeinsamen Bestand und bei vollständigem Export weitergegeben. Guacamole verwaltet Anmeldungen und Zugriffsrechte separat. Die Einrichtung liegt im Quellcode unter `deploy/guacamole/README.md`.

## SSH und KI-Freigaben

Öffne am gewünschten Server **KI-Freigaben** und wähle das Protokoll. Die Freigabe gilt für dieses Ziel und für 1–60 Minuten. Der Client kann mit `open_connection` den Start einer SSH-, VNC- oder RDP-Sitzung anfragen. Prüfe jede Anfrage in der App. Die Sitzung läuft in der App, der Client erhält nur den Bestätigungsstatus. SSH braucht eine bestätigte Hostidentität, VNC ein gespeichertes Profil und RDP das integrierte Modul. Vergleiche SSH-Fingerprints über einen unabhängigen Zugang.

**SSH-Befehle separat freigeben** erlaubt festgelegte Diagnosen und optional den Git-Status ohne weitere Nachfrage. Für `request_change` musst du den konkreten Befehl bestätigen. Der Client erhält einen Erfolgsstatus ohne Befehlsausgabe. Prüfe auch das Ziel und mögliche Nebenwirkungen. Ein Befehl kann auf dem Ziel Daten verändern oder versenden. Ein Widerruf kann gestartete Prozesse auf dem Ziel nicht zuverlässig beenden.

Die App muss geöffnet und entsperrt bleiben. Übernimm die angezeigte MCP-Konfiguration in den gewünschten Client. Das lokale Clientprofil enthält einen kurzlebigen Zugriffstoken. Halte die Datei privat. Der Broker prüft die Freigabe über eine lokale Named Pipe für dasselbe Betriebssystemkonto. Sperren, Bestandswechsel, Änderung der Master-Passphrase, Widerruf und Ablauf beenden die Freigabe. Bereits bestätigte lokale Tabs bedienst du selbst. [Werkzeuge und Rechte](TEAM-MCP.md)

## Bestandsverwaltung per MCP

Unter **Einstellungen → Sicherheit** oder in den globalen **KI-Freigaben** wählst du **Bestandsverwaltung per MCP freigeben** oder **Passwortmanager per MCP freigeben**. Die beiden Rechte sind getrennt. Lesewerkzeuge für Serverdaten, Notizen, Protokolle oder gespeicherte Geheimnisse stehen nicht zur Verfügung. Beim Bearbeiten kannst du die Kennung mit **ID für MCP kopieren** gezielt weitergeben. Prüfe importierte Kennungen vorher auf vertrauliche Angaben.

- `catalog_preview_import` nimmt einen `batch` mit bis zu 100 Servern und 100 öffentlichen Schlüsseln bei insgesamt höchstens 60 KB entgegen. Nur die App zeigt die Änderungen. Der Client erhält eine fünf Minuten gültige `previewId`.
- `catalog_apply_import` verbraucht diese Kennung einmalig und wartet bis zu zwei Minuten auf die Bestätigung in der App. Bei zwischenzeitlichen Änderungen an Servern oder Schlüsseln ist eine neue Vorschau erforderlich.
- `vault_open` öffnet einen Eintrag über `credentialId` lokal. `vault_save` legt einen Zugang an oder bearbeitet einen vorhandenen. Verwende für ein neues Passwort `generate: true`, damit nur die App das Passwort erzeugt. Ein als `secret` übermitteltes Passwort ist dem Client bereits bekannt. Beide Aktionen erfordern deine Bestätigung.

Neue Server brauchen `id`, `name` und `host`. Weitere Felder sind etwa `port`, `protocol`, `user`, `project`, `services` und `notes`. Für Änderungen genügt die bestehende ID mit den gewünschten Feldern. Lasse bei vorhandenen Servern `host`, `port`, `protocol`, `user` und `keyId` weg. Verbindungsziele und private Schlüsselzuordnungen änderst du direkt in der App. Notizen benötigen `id`, `title` und `text`. Dieselbe Notiz-ID erhält die Anhänge. Öffentliche Schlüssel benötigen `id`, `name` und `publicKey`.

Aus einer lokalen Bestandsaufnahme lassen sich Importargumente vorbereiten:

```bash
python3 scripts/prepare-inventory-import.py /pfad/server-bestand.json \
  --public-key /pfad/schluessel.pub --output /pfad/importpakete
```

Das Hilfsprogramm liest ausschließlich den angegebenen öffentlichen Schlüssel und Bestandsprotokolle innerhalb des Quellordners. Es verändert keinen Organizer-Bestand. Die erzeugten JSON-Dateien enthalten Betriebsdokumentation im Klartext und werden als Argumente an `catalog_preview_import` übergeben; es sind keine verschlüsselten `.itserver`-Pakete. Jedes Paket erst nach vorheriger Übernahme des letzten Pakets vorschauen, damit seine Bestandsrevision aktuell ist.

## Speicherung und Schutzgrenzen

Beim Anlegen und Wiederherstellen eines Arbeitsbereichs erzeugt die App einen zufälligen 256-Bit-Datenschlüssel. AES-256-GCM verschlüsselt und authentifiziert den Bestand. Die App verschlüsselt den Datenschlüssel getrennt mit AES-256-GCM. Den dafür benötigten Schlüssel leitet sie mit Argon2id v1.3 und einem zufälligen Salt von 32 Byte aus der Master-Passphrase ab. Die Parameter sind 64 MiB Speicher, drei Durchläufe und vier Spuren gemäß [RFC 9106, Abschnitt 4](https://www.rfc-editor.org/rfc/rfc9106.html#section-4). Jede neue Verschlüsselung erhält eine zufällige 96-Bit-Nonce. Format, Schlüsselparameter, verschlüsselter Schlüssel und Verwendungszweck sind gegen Änderungen geschützt.

**Komplettsicherungen enthalten den verschlüsselten Datenschlüssel und die privaten SSH-Schlüssel des gewählten Bestands.** Die Master-Passphrase und die Gerätebindung werden nie exportiert. Bei Einzelpaketen für Server und Schlüssel vergibst du weiterhin eine eigene Passphrase. Verteile keine Komplettsicherung zusammen mit der Master-Passphrase.

**Schutz bei Dateidiebstahl.** Nach drei Fehlversuchen begrenzt die laufende App weitere Anmeldeversuche und Sicherungsvorschauen mit Wartezeiten von zwei bis 60 Sekunden. Wer eine Datei kopiert, kann sie unabhängig von der App prüfen. Argon2id erhöht den Aufwand für jeden Versuch. Wähle eine lange, einmalige Passphrase, etwa aus mehreren zufällig ausgewählten Wörtern. Die Mindestlänge allein bietet keine Garantie. [NIST zu Offline-Versuchen](https://pages.nist.gov/800-63-4/sp800-63b.html#appA)

Der verschlüsselte Verlauf liegt in `recent.dat`. Lokale Teamkopien, Zwischenstände und Entwürfe erhalten zusätzlichen AES-GCM-Schutz für ihre Verwaltungsdaten. Die App speichert über temporäre Dateien und atomaren Austausch. Sie weist Dateiverweise beim Schreiben und Exporte in das interne Datenverzeichnis ab. Selbst ausgewählte Importdateien dürfen über Verweise erreichbar sein. Dateinamen, Größen, Änderungszeiten, Anzeigeeinstellungen und temporäre MCP-Clientprofile sind außerhalb des Tresors sichtbar. Bewusst exportierte Inventare, Anhänge oder Sitzungsaufnahmen können Klartext enthalten.

Private Schlüssel werden nicht im normalen Oberflächen-Snapshot ausgegeben. Verwaltete C#-Strings können im Speicher nicht zuverlässig überschrieben werden; die Anwendung behauptet keine vollständige Speicherlöschung. Ein kompromittiertes Benutzerkonto oder Betriebssystem wird durch einen lokalen Tresor nicht abgesichert. Die Dateiverschlüsselung ersetzt keine vertrauenswürdige Geräteumgebung.

Die Inaktivitätssperre ist einstellbar. Die App sperrt den Bestand auch bei Bildschirmsperre oder Standby. Unter Linux hört sie auf D-Bus, unter Windows auf Sitzungs- und Energieereignisse von Windows und unter macOS auf Bildschirm-, Sitzungs- und Ruhezustandsmeldungen über AppKit. Die Einstellungen zeigen an, wenn die Überwachung ausfällt. Nach dem Aufwachen und Entsperren des Desktops muss die Master-Passphrase erneut eingegeben werden.

Eine Änderung der Master-Passphrase erzeugt einen neuen Datenschlüssel und schützt auch die lokalen Rückfallkopien neu. Bereits exportierte Sicherungen behalten ihre damalige Passphrase. Archivieren oder Entfernen lokaler Schlüssel widerruft keinen Eintrag in `authorized_keys` auf dem Server.

## Formatwechsel und Wiederherstellung

**Vorherigen Stand prüfen** öffnet die geräteinterne Rückfallkopie. Die Vorschau zeigt die lokalen Server, Teamzugänge und offenen Teamvorgänge. Beim Wiederherstellen übernimmt die App auch die Sicherungspläne und die zum Gerätestand gehörenden verschlüsselten Teamdateien. Nach der Bestätigung den Tresor mit der neu gewählten Master-Passphrase öffnen und das Team zum Synchronisieren auswählen.

Eine portable `.itbackup` enthält den gewählten Bestand. Beim Wiederherstellen auf einem bereits eingerichteten Gerät ersetzt sie dessen lokalen Bestand und entfernt die dort eingerichteten Teamprofile. Für einen Vergleich mit dem aktuellen Bestand die Vorschau bei entsperrtem Tresor öffnen.

Die erneuerten lokalen Sicherungspläne und Teamdateien setzen diese native Ausgabe voraus. Wer zu einem früheren nativen Programmstand zurückkehren möchte, braucht eine Kopie des vollständigen Datenverzeichnisses vom Stand vor der Umstellung.

**Erster Start mit einem früheren nativen Bestand.** Sichere vor der Umstellung das vollständige Datenverzeichnis bei geschlossener App. Das erste Entsperren mit der bisherigen Master-Passphrase aktualisiert den Tresor von PBKDF2 auf die neue Verschlüsselungshülle (Version 2). Bisherige kürzere Passphrasen bleiben gültig. Ändere eine schwache Passphrase unter **Einstellungen → Sicherheit**. Richte Touch ID oder die andere Geräteentsperrung anschließend erneut ein. Ältere Versionen können den umgestellten Tresor und neue Sicherungen nicht mehr öffnen.

Die interne Datenversion ist unabhängig von der Verschlüsselungshülle. Die Umstellung einer Datenversion 1 bewahrt den Ausgangsstand als neu verschlüsselte `workspace.itvault.pre-v2` auf. Die erste Speicherung mit Teamprofilen legt `.pre-v3` an. Beim vollständigen Ersetzen archiviert die App vorhandene Rückfallkopien unter `.pre-v2.restore-<Kennung>` bzw. `.pre-v3.restore-<Kennung>`. Für solche Archive bleibt die damalige Master-Passphrase erforderlich. Eine Vorgängerkopie aus einer früheren Wiederherstellung mit abweichender Passphrase bleibt bei der Umstellung unverändert, bis die nächste Speicherung sie ersetzt.

Komplettsicherungen erhalten VNC-Profile und alle enthaltenen Server-/Zugangszuordnungen. Serverpakete erhalten enthaltene Passwortzuordnungen nur mit aktivierter Option für private Daten. Beim Import werden enthaltene Kennungen neu zugeordnet. Ein externer Gateway oder nicht enthaltener Zugang wird nicht automatisch anhand ähnlicher Daten zugeordnet: im importierten VNC-Profil ausdrücklich erneut auswählen. Vorlagen enthalten keine VNC-Identitäten.

Beim **Ersetzen** zeigt der Importdialog je Server die Auswirkungen auf Notizen, Git-Repositories und Zugänge an. Standardmäßig behält er die vorhandenen Zugangsdaten und ergänzt die aus dem Paket. Das Entfernen lokaler Zugänge erfordert eine eigene Auswahl und die Bestätigung. **Als neue Einträge importieren** erzeugt eigenständige Kopien. **Vorhandene überspringen** übernimmt nur die Daten neu hinzugefügter Server.

## Lizenzen beim Bauen

Python 3.11 oder neuer wird für die automatische Prüfung auch beim direkten Kompilieren benötigt. Im vollständigen Quellbaum mit `python3 native/scripts/collect-licenses.py --check-locks` den Stand ohne Netzwerk prüfen. Unter Windows `python` verwenden. Der Paketbau ergänzt Lizenztexte und prüft das konkrete Zielsystem.

Zum Linux-Archiv gehört ein separates Archiv mit der Endung `-frontend-sources.tar.gz`. Es enthält den Frontend-Quellstand, die unveränderten Quellen von `wayland-protocols-plasma` und `option-ext`, Prüfsummen und eine Anleitung zum Neubau. Die KWin-Schnittstelle wird aus `blur.xml` unter LGPL-2.1-or-later generiert. Die Lizenztexte stehen in `licenses/THIRD-PARTY-NOTICES.txt`. Bei der Weitergabe das zugehörige Quellarchiv zugänglich halten.

## App-Info und Produktzeichen

Unter **Einstellungen → App-Info** stehen Produktname, tatsächlich kompilierte Version und Herausgeber. Das originale Stickelbroeck-Labs-Logo wird lokal eingebunden und bleibt in Hell und Dunkel lesbar. Die Website öffnet sich erst durch Anklicken des Links; er ist auch per Tastatur erreichbar.

Die native App verwendet ein sechseckiges O mit Schlüssel und Statusleuchte als Fenster-, Launcher- und Paket-Icon. [SVG-Quellen, Exporte und Vorschautafel](https://github.com/ST1CKEL/it-organizer-pro/blob/main/assets/app-icon/README.md) liegen getrennt vom Herausgeberlogo vor. Windows bettet die ICO-Datei in die EXE ein; der Cross-Build benötigt dafür `llvm-rc`, native Windows-Builds den Windows-SDK-Ressourcencompiler. Das Buildskript prüft das tatsächliche Zielbetriebssystem.

## Updates

Ältere Ausgaben laden Version 1.2.2 noch bei KICO Dev. Nach Installation und Neustart erfolgen alle weiteren Updateprüfungen und Downloads über stickelbroeck-labs.de.

Unter **Einstellungen → App-Info → Nach Updates suchen** prüft die native App ab Version 1.2.2 den stabilen Kanal von Stickelbroeck Labs für die installierte Version, das Betriebssystem und die Prozessorarchitektur. Der [Update-Dienst](https://stickelbroeck-labs.de/updates/v1/apps/it-organizer-pro) führt den Produktkanal unter der Kennung `it-organizer-pro`. Für die Prüfung überträgt die App diese Produkt- und Plattformangaben. Wenn für das System noch kein Release veröffentlicht wurde, zeigt die App das ausdrücklich an.

Bei einer neueren Version zeigt die App die Versionsnummer und die Release-Hinweise. Vor der Installation prüft sie Paketgröße, SHA-256 und die Minisign-Signatur mit dem eingebetteten Veröffentlichungsschlüssel. Die Signatur bindet das Archiv an Produkt, Version und Zielplattform.

**Windows und Linux x64 ab 1.1.2.** Unter Windows installieren ältere Ausgaben zunächst die angebotenen Zwischenschritte. Offene Änderungen speichern und **Update installieren und neu starten** wählen. Die App schließt die laufenden Sitzungen. Der Updater ersetzt die Paketdateien im vorhandenen Programmordner und startet die App mit demselben Arbeitsbereich neu. Der Programmordner muss für den angemeldeten Benutzer beschreibbar sein.

**Einmaliger Wechsel von Windows 1.1.1 auf 1.1.2.** Version 1.1.1 öffnen, offene Änderungen speichern und den signierten Update-Assistenten starten. Den angezeigten Programmpfad bestätigen. Der Assistent lädt und prüft das Release aus dem stabilen Kanal. [Update-Assistent für 1.1.1](https://download.kico-dev.de/it-organizer-pro/1.1.2/IT-Organizer-Update-1.1.2.exe)

**Linux 1.1.0.** Zuerst mit dem [signierten Assistenten](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/distribution/README.md#linux-x86_64-112) auf 1.1.2 aktualisieren und anschließend in der App nach Updates suchen. [Stabiler Linux-Kanal](https://update.kico-dev.de/v1/apps/it-organizer-pro/latest?os=linux&arch=x86_64&channel=stable)

**macOS.** Mit **Update-Paket herunterladen** den Speicherort auswählen, die App nach dem geprüften Download schließen und das Paket installieren. [Release-Anleitung](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/distribution/README.md)

Die vollständige plattformweise Bedienabnahme steht in der [Abnahmecheckliste](MANUAL-ACCEPTANCE.md).

## Entwicklung und Prüfungen

- `dotnet run --project native/tests/Organizer.Tests.csproj` – Tresor, CRUD, Backups, Wiederherstellung, Migration, Pfadschutz und unabhängiger Minisign-Testvektor.
- `bash native/team/check-linux.sh` – prüft gemeinsame Arbeitsbereiche mit mehreren Clients, TLS, Rollen, Einladungen, Konflikten und age-Verschlüsselung. [Stand und Ausführung](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/team/README.md)
- `python3 native/tests/remote_test.py` – lokale SSH-Shell, VNC-Handschlag/Bild/Eingaben, VNC-Passwortprüfung, Sperr-Abbruch und verschlüsselter OpenSSH-Export mit unabhängiger Paramiko-Prüfung. Benötigt Paramiko/cryptography sowie den Debug-Backend-Build und `itop-key-export` im selben Verzeichnis.
- `python3 native/tests/read_mcp_test.py` prüft gesperrte Lesewege, Zielbindung, lokale Sitzungsfreigabe und das Schreiben im Passwortmanager mit synthetischen Testdaten.
- `python3 native/tests/catalog_mcp_test.py` – echte stdio-/Named-Pipe-MCP-Prüfung von Katalogfreigabe, Vorschau, Einzelbestätigung, Duplikaten, Datenerhalt, Widerruf und Sperre; benötigt einen Debug-Backend-Build und `ssh-keygen`, keine echten Serverzugänge.
- `cargo test --locked --manifest-path native/frontend/Cargo.toml` – Formular-Datenerhalt, natürliche Sortierung, Terminalsequenzen, UTF-8, Eingaben und Verlauf.
- `python native/tests/network_test.py` – echter lokaler SSH- und MCP-Test; benötigt Paramiko und einen Debug-Backend-Build. Ausschließlich künstliche Schlüssel und temporäre Verzeichnisse.
- `python3 native/tests/tui_test.py` – Linux-PTY mit echten Bash-, vim- und htop-Prozessen; alternativ `ITOP_TUI_CONTAINER` mit dem über `native/tests/Containerfile.tui` gebauten Podman-Testimage.
- Die Python-Netzwerktests verwenden `native/tests/requirements.txt` und unterstützen `ITOP_TEST_BACKEND` für Paketprüfungen.
- `native/scripts/build-linux.sh` – eigenständiges Linux-x64-Paket; benötigt .NET SDK 10.0.402 und Rust 1.98.1 oder neuer.
- `ITOP_RDP_INPUTS=/pfad/zu/den/quellarchiven bash native/scripts/build-linux.sh --stable-candidate` baut das Linux-Paket mit eingebettetem RDP. [Quellen und Voraussetzungen](https://github.com/ST1CKEL/it-organizer-pro/blob/v1.2.2/native/rdp/README.md#linux)
- `ITOP_OUTPUT_ROOT=/absoluter/vorschauordner ITOP_ARCHIVE_NAME=fluent-preview.tar.gz native/scripts/build-linux.sh` baut eine getrennte Linux-Vorschau. Die Ausgabe enthält Quellstand und Entwicklungsstatus in `BUILD-INFO.json`; der Produktions-Build enthält keinen UI-Testtreiber.
- `python3 native/tests/gui_fluent_test.py --frontend /pfad/zum/ui-test-frontend --backend /pfad/zum/backend --output /pfad/zu/nachweisen` prüft 78 native Ansichten, darunter RDP-Profil und Schnellverbindung, Startseite, gefiltertes Serververzeichnis, Sammlungen, Einstellungen, Server- und Zugangsformulare sowie Prüf- und Wiederherstellungsdialoge in hellen, dunklen und schmalen Fenstern. Drei zusätzliche Abläufe prüfen die Tastaturbedienung der Befehlsübersicht, das Anlegen und Entsperren per Passphrase sowie den Umgang mit verspäteten Formularantworten. `--only szenario-name` wählt einen einzelnen Fall. Die Prüfung läuft auf einem getrennten Grafikdesktop mit temporären Beständen.
- `python3 native/tests/gui_branding_test.py --frontend /pfad/zum/ui-test-frontend --production-frontend /pfad/zum/paket/IT-Organizer-Pro --backend /pfad/zum/paket/Organizer.Backend --xvfb /pfad/zu/Xvfb --output /pfad/zu/nachweisen` prüft vier App-Info-Darstellungen, den Herausgeberlink mit echtem Shift+Tab sowie das tatsächliche X11-Fenster-Icon, den gebündelten Backendstart und reguläres Schließen des Produktionspakets. Benötigt python-xlib, Pillow, Xvfb und xauth; Display, D-Bus und Daten werden temporär getrennt angelegt.
- `uv run --no-project --with python-xlib==0.33 --with pillow==12.3.0 python native/tests/gui_admin_test.py --frontend /pfad/zum/produktionsfrontend --backend /pfad/zum/backend --xvfb /pfad/zu/Xvfb --output /pfad/zu/nachweisen` prüft das reguläre Linux-Programm mit echten X11-Tastaturereignissen: Einrichtung, erweiterte Serverfelder, sichtbaren Fokus bei 1280×860 und 820×620, Speicherung und verschlüsselte Wiederöffnung sowie reguläres Schließen beider Programme. Benötigt Xvfb, xauth und Tesseract mit englischen Sprachdaten. Display, D-Bus, XDG-Verzeichnisse und Bestand werden getrennt angelegt; kein Zugriff auf den produktiven Desktop.
- `python3 native/tests/gui_comparison_test.py --frontend /pfad/zum/ui-test-frontend --backend /pfad/zum/backend --output /pfad/zu/nachweisen` prüft gegen einen tatsächlichen lokalen Koordinator 110 Notizkonflikte: vollständige Unicode-Werte, Vor-/Zurückblättern mit erhaltener Auswahl und Übernahme in mehreren Auswahlpaketen. Erfordert den gebauten Koordinator und einen getrennten Grafikdesktop; ausschließlich temporäre Bestände.
- `python3 native/tests/gui_large_rpc_test.py --frontend /pfad/zum/ui-test-frontend --backend /pfad/zum/backend --fixture-builder /pfad/zu/Organizer.Tests.dll --output /pfad/zu/nachweisen` prüft eine tatsächliche Ansicht über 40 MB und eine Serverbearbeitung über 5 MB durch das normale Formular: Tastatureingabe, Speichern, vollständige Notiz-Prüfsumme, Sperren und erneutes Entsperren. Der Fixture-Builder stammt aus `native/tests`; ausschließlich im getrennten Grafikdesktop und mit temporärem Bestand ausführen.
- `python3 native/tests/gui_system_theme_test.py --frontend /pfad/zum/ui-test-frontend --backend /pfad/zum/backend --output /pfad/zu/nachweisen` prüft im getrennten Linux-KDE-Desktop echte Portal-Farbschemawechsel, persönliche Vorgaben per Tastatur, erhaltene Formulareingaben und aktive SSH-/VNC-Verbindungen, Dienstneustart sowie fehlendes Portal. Erfordert die Python-Testabhängigkeiten und private, gemeinsame XDG-Verzeichnisse unter einem temporären `itop-*`-Ordner; der Test lehnt den produktiven Desktop ab. Nur der Portalprozess dieses Testdesktops wird neu gestartet. `--initial-only` dient der isolierten Prüfung des anfänglichen Systemfarbschemas.
- `python3 native/tests/gui_team_test.py --frontend /pfad/zum/ui-test-frontend --backend /pfad/zum/backend --output /pfad/zu/nachweisen` prüft zwei tatsächliche Frontends gegen den lokalen Koordinator: Einrichtung/Beitritt, Rollen, Clipboard-Fristen, parallele Bearbeitung und Vergleich, echte SSH-/VNC-Sitzungen, Kontextwechsel und Entzug. Erfordert einen gebauten Koordinator, die Python-Testabhängigkeiten und einen getrennten Grafikdesktop; [Bedienung und Stand](https://github.com/ST1CKEL/it-organizer-pro/blob/main/native/team/README.md).
- `python3 native/tests/gui_production_smoke.py --frontend /pfad/zum/IT-Organizer-Pro --output /pfad/zu/nachweisen` prüft unter Linux den tatsächlichen Produktionsstart mit Grafikinitialisierung und gebündeltem Backend in einem temporären Bestand. In einem getrennten Grafikdesktop ausführen; die Testprozesse werden anschließend beendet. `--kwin-close` prüft im privaten KWin-Desktop das reguläre Schließen genau dieses Prozessfensters und das anschließende Backend-Ende. `--theme-screenshots` erstellt dort zusätzlich über Spectacle Aufnahmen tatsächlicher Desktop-Farbschemawechsel, ohne UI-Testcode im Programm.
- `ui-test` ist ein ausdrücklich aktiviertes Rust-Testfeature für Bildschirmaufnahmen. Veröffentlichte Builds enthalten es nicht. Testdaten werden nie in einen Produktiv-Arbeitsbereich eingefügt.

Lokale Prüfungen ersetzen keine unabhängige Sicherheitsprüfung. Windows- und macOS-Builds sowie deren Signierung/Notarisierung müssen separat geprüft werden. Der bisherige stabile Download wird durch diesen Arbeitsstand nicht ersetzt.
