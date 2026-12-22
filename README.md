# <img src="assets/app-icon/icon-64.png" width="48" height="48" alt=""> IT-Organizer Pro

**Serververwaltung, Passwortmanager und Remotedesktop für Linux, Windows und macOS.** Öffne einen Server und finde seine Zugänge, SSH-Schlüssel, Git-Repositories und Wartungsnotizen an einem Ort. Der persönliche Arbeitsbereich liegt verschlüsselt auf deinem Gerät. Für gemeinsame Bestände kannst du einen eigenen Teamdienst betreiben.

[Downloads](https://stickelbroeck-labs.de/projekte/it-organizer-pro/#downloads) · [Installation](#installieren-und-starten) · [Handbuch](native/README.md) · [Selbst bauen](#aus-dem-quellcode-bauen) · [MIT-Lizenz](LICENSE)

[![IT-Organizer Pro im dunklen Modus mit Serververzeichnis, Zugängen und Wartungsnotiz. Alle Daten sind Beispiele.](pages/assets/serveransicht.webp)](pages/assets/serveransicht.webp)

## Version 1.2.2

Bisherige Installationen erhalten Version 1.2.2 über KICO Dev. Nach der Installation bezieht die App ihre Updates und Pakete direkt von Stickelbroeck Labs. Die Signaturprüfung bleibt unverändert.

Auf dem neuen Sperrbildschirm sitzt Ping auf einem animierten Terminal. Beim Tippen hält sie sich die Augen zu. In hohen Fenstern steht das Terminal über dem Formular. Unter **Einstellungen → Darstellung** kannst du Ping ausblenden oder die Bewegung reduzieren.

Beim Update von **1.2.0** bleibt das Tresorformat gleich.

### Umstieg von Versionen vor 1.2.0

Vor dem Wechsel sichere den bisherigen Bestand und bewahre die zugehörige Passphrase auf. Beim ersten Entsperren mit der Master-Passphrase aktualisiert die App den Tresor und die zugehörigen lokalen Rückfallkopien. Ältere Ausgaben können das neue Format nicht öffnen. Richte die Geräteentsperrung danach erneut ein.

- Der Tresor schützt seine Daten mit einem zufälligen 256-Bit-Schlüssel und AES-GCM. Argon2id schützt den Schlüssel mit der Master-Passphrase.
- Neue Komplettsicherungen brauchen auf dem Zielgerät die Master-Passphrase vom Zeitpunkt der Sicherung. Bei alten Sicherungen gilt die damalige Sicherungs-Passphrase.
- MCP kann nach lokaler Freigabe Verbindungen öffnen und Einträge anlegen oder ändern. Gespeicherte Inhalte und Sitzungsdaten bleiben in der App. Richte benötigte Freigaben neu ein.
- Unter macOS 15 oder neuer enthalten die Pakete für Apple Silicon und Intel das RDP-Modul. Auf Macs mit Touch ID und Secure Enclave ist nach der ersten Anmeldung eine Entsperrung per Fingerabdruck möglich.

## Linux 1.2.2 mit integriertem RDP

[Linux x64 herunterladen](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.2.2) · [Installation](native/README.md#start-unter-linux) · [Signaturen und Updates](native/distribution/README.md#version-122) · [Prüfstand](native/VALIDATION.md)

Über **Sitzung → Tastenkombination senden** kannst du **Win+R** und **Esc** direkt an den Windows-Desktop schicken. Nach der Auswahl hat der aktive RDP-Tab wieder den Tastaturfokus. Beim Trennen schließt das integrierte Modul auch die HTTPS-Verbindung zum RD-Gateway.

Ab 1.1.2 öffnest du **Einstellungen → App-Info → Nach Updates suchen**. Wähle **Update installieren und neu starten**. Das Linux-Paket enthält FreeRDP und WinPR. Die Linux-Oberfläche benötigt glibc ab 2.35. Für RDP brauchst du zusätzlich OpenSSL 3 und zlib aus deiner Distribution.

## Windows 1.2.2 mit integriertem RDP

[Windows x64 herunterladen](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.2.2) · [Installation und Update ab 1.1.4](native/README.md#windows-x64-mit-rdp--122)

**RDP-Diagnose** – Wenn die Anmeldung scheitert, zeigt die App den Verbindungsschritt, die Wartezeit und passende Hinweise. Mit **Diagnose kopieren** erhältst du Version, Fehlercode, Verbindungsweg, Schritt und Dauer. Namen, Serveradressen und Zugangsdaten bleiben außen vor. Der RDP-Client erkennt beim Verbindungsabbau, wenn das Gateway den Kanal bereits geschlossen hat.

**MFA am Gateway** – Bei langen MFA-Anfragen zeigt der RDP-Tab an, dass die Anmeldung weiterläuft. Unter **Gateways** kannst du ein [PowerShell-Skript für die Gateway-Administration](native/rdp/README.md#lange-mfa-freigaben-am-rd-gateway) speichern. Die Wartezeit am Gateway lässt sich auf dem getesteten Windows Server 2025 separat anpassen. Das Update ändert keine Servereinstellungen.

**Vor dem Update** – Für RDP im Tab müssen Windows aktuelle Sperrinformationen für den Server und gegebenenfalls das RD-Gateway vorliegen. Bei Widerruf oder unbekanntem Status stoppt die Anmeldung auch mit gespeichertem Fingerabdruck. [Zertifikate vorbereiten und Fehler beheben](native/rdp/README.md#zertifikate-und-rd-gateway)

**Update ab 1.1.4** – Sichere deinen Arbeitsbereich, schließe Sitzungen und wähle **Einstellungen → App-Info → Nach Updates suchen → Update installieren und neu starten**. KICO liefert das vollständige Paket direkt. Ältere Versionen bieten zuerst die nötigen Zwischenschritte an. [Update und Signaturen](native/distribution/README.md#version-122)

Die App nutzt eine vorhandene [.NET 10 Runtime für Windows x64](https://dotnet.microsoft.com/de-de/download/dotnet/10.0) ab 10.0.16 innerhalb der 10.0-Reihe. Bei Bedarf lädt sie einmalig rund 37 MB direkt von Microsoft in das Benutzerprofil.

## Funktionsübersicht

Der Quellstand auf `main` enthält Funktionen, die in den [stabilen Downloads](native/distribution/README.md) noch fehlen können. Sichere einen vorhandenen Arbeitsbereich vor dem ersten Start der Vorschau.

| Aufgabe | Einstieg |
| --- | --- |
| Mehrere Server gleichzeitig bedienen | [Sitzungen suchen, anheften und gruppieren](native/rdp/README.md#mehrere-sitzungen-verwalten), [SSH, VNC und SFTP](native/README.md#serverarbeitsfläche-terminal-und-vnc) |
| Windows-Server verbinden | [.rdp-Datei übernehmen](native/rdp/IMPORT.md), [RDP-Tabs mit FreeRDP und RD-Gateway](native/rdp/README.md) |
| Passwörter, Schlüssel und TOTP verwalten | [Tresore, Sicherheit und Import](native/PASSWORTMANAGER.md) |
| Server und Zugänge gemeinsam pflegen | [Teamdienst selbst betreiben](native/team/README.md), [Gruppen und Rechte](native/TEAM-MCP.md) |
| Sitzungen und Änderungen über MCP anfragen | [MCP einrichten und Freigaben begrenzen](native/README.md#bestandsverwaltung-per-mcp) |

## Installieren und starten

Wähle im [Downloadkatalog](https://stickelbroeck-labs.de/projekte/it-organizer-pro/#downloads) das Paket für dein System. Für Windows x64 gilt die Anleitung oben. [Paketversionen, Prüfsummen und Signaturen](native/distribution/README.md) · [Projektwebsite](https://st1ckel.github.io/it-organizer-pro/)

| System | Installation |
| --- | --- |
| Linux x86_64 | TAR.GZ in einen dauerhaften Ordner entpacken und dort `IT-Organizer-Pro` starten. Das mitgelieferte `install-launcher.sh` legt auf Wunsch einen Menüeintrag an. |
| Windows x64 | ZIP vollständig entpacken. Im Programmordner `IT-Organizer-Pro.exe` öffnen. |
| macOS 15 oder neuer | ZIP für Apple Silicon oder Intel laden, entpacken und `IT-Organizer Pro.app` öffnen. Die Pakete sind ad hoc signiert. Eine Apple-Notarisierung steht aus. |

1. Lege beim ersten Start eine Master-Passphrase fest und wähle **Arbeitsbereich anlegen**.
2. Wähle **Server hinzufügen** und gib Name und Adresse ein. Schlüssel, Zugänge oder Notizen kannst du danach im Servereintrag ergänzen.
3. Erstelle unter **Einstellungen → Sicherungen** eine verschlüsselte Komplettsicherung. In der Entwicklungsvorschau öffnet die Master-Passphrase vom Zeitpunkt der Sicherung die Datei. Ältere Sicherungen benötigen ihre bisherige Sicherungs-Passphrase.

Für den Umzug von einem anderen Gerät oder von IT-Organizer Classic öffnest du am Sperrbildschirm **Sicherung wiederherstellen**. Prüfe die Vorschau vor der Bestätigung. Beim Wiederherstellen ersetzt die App den lokalen Zielbestand. [Einrichten und umziehen](native/README.md#einrichten-und-umziehen) · [Wiederherstellung im Detail](native/README.md#formatwechsel-und-wiederherstellung)

## Mit dem Organizer arbeiten

In der Entwicklungsvorschau öffnet ein Klick auf einen Server im **Schnellzugriff** die Details. Ein Doppelklick verbindet dich oder bringt dich zum laufenden Tab. Das Monitorsymbol neben dem Server im Verzeichnis zeigt alle offenen Sitzungen dieses Servers.

[Funktionsvergleich mit Remote Desktop Manager und offene Punkte](docs/RDM-VERGLEICH.md)

- **Server verwalten.** Sammlungen und Favoriten ordnen das Verzeichnis. Einträge verbinden SSH-Schlüssel, Zugangsdaten, Notizen, Anhänge, Git-Repositories und Wartungsaufgaben mit dem jeweiligen Server. [Bedienungsanleitung](native/README.md)
- **Passwörter verwalten.** Erzeuge Passwörter und ordne Zugänge, Token und API-Schlüssel dem passenden Server oder Dienst zu.
- **Remotedesktop öffnen.** Im aktuellen Quellstand gibt es auf der Startseite eine **RDP-Schnellverbindung**. Für gespeicherte Ziele unter **Server hinzufügen** das Protokoll **RDP** wählen. Mit dem FreeRDP-Modul öffnet **RDP verbinden** einen Tab. Unter **Verbindungen** lassen sich ein gespeicherter Zugang und ein eigenes RD-Gateway zuordnen. Die Schnellverbindung öffnet ebenfalls einen Tab. Der externe Client bleibt über die globale Suche verfügbar. [RDP einrichten](native/README.md#remotedesktop-per-rdp) · [Optionaler zentraler Browserzugang](deploy/guacamole/README.md)
- **SSH und VNC verwenden.** Starte ein SSH-Terminal oder eine VNC-Sitzung aus dem Servereintrag. VNC unterstützt auch Verbindungen über ein SSH-Gateway. [Terminal und VNC](native/README.md#serverarbeitsfläche-terminal-und-vnc)
- **KI-Modelle anbinden.** Suche in **Befehle** nach **MCP**. Vergib zeitlich begrenzte Freigaben für SSH, VNC, RDP oder Änderungen. Die Entwicklungsvorschau lässt dich in der App bestätigen und gibt keine gespeicherten Einträge an MCP aus. [MCP einrichten](native/README.md#bestandsverwaltung-per-mcp)
- **Im Team arbeiten.** Gemeinsame Bestände unterstützen Rollen, Einladungen und den Vergleich gleichzeitig bearbeiteter Einträge. Der Teamdienst wird separat betrieben. [Teamdienst einrichten](native/team/README.md)

## Aus dem Quellcode bauen

Das Backend unter `native/backend/` verwendet C# und .NET 10, die Oberfläche unter `native/frontend/` Rust und egui. Der Linux-x64-Paketbau benötigt Git, Bash, das [.NET SDK 10.0.402](global.json), Rust mit Cargo, eine C/C++-Werkzeugkette und Python ab 3.11. Die CI verwendet Rust 1.98.1. Die SDK-Version ist festgelegt, damit die automatisch ausgewählten Laufzeitpakete zu den geprüften Lizenznachweisen passen. Führe die Befehle im Repository-Hauptverzeichnis aus.

```bash
bash native/scripts/build-linux.sh
./native/output/linux/IT-Organizer-Pro/IT-Organizer-Pro
```

Auf **macOS ab Version 15** baut das [Mac-Skript](native/README.md#lokaler-build-unter-macos) eine App für die Architektur des Macs. Für [RDP im Tab](native/rdp/README.md#macos) gib beim Build den Ordner mit den geprüften Quellarchiven über `ITOP_RDP_INPUTS` an. Ohne diese Angabe öffnet die Schnellverbindung einen installierten RDP-Client.

```bash
bash native/scripts/build-macos.sh
npm start
```

`npm start` öffnet das bereits gebaute native Paket. Unter Linux kann auch der Projektstarter **IT-Organizer Pro.desktop** verwendet werden. Mit `npm run install:launcher` erscheint die App im persönlichen Anwendungsmenü. Die npm-Skripte setzen Node.js ab Version 22 voraus.

Die Backend-, Oberflächen- und Migrationstests lassen sich einzeln starten.

```bash
dotnet run --project native/tests/Organizer.Tests.csproj
cargo test --locked --manifest-path native/frontend/Cargo.toml
cargo test --locked --manifest-path native/migration/Cargo.toml
```

Die [Lizenz- und Herkunftsprüfung](OPEN-SOURCE.md) läuft beim Build automatisch. Du kannst sie vorab ohne Paketcache mit `python3 native/scripts/collect-licenses.py --check-locks` ausführen. Für das stabile Linux-Paket mit eingebettetem RDP verwende die [Anleitung mit den festgelegten Quellarchiven](native/rdp/README.md#linux). Die Entwicklungsvorschau kann die FreeRDP-Bibliotheken der Distribution verwenden.

Bei Pushes auf `main` und Pull Requests gegen `main` prüft GitHub Actions zuerst Classic, Python, die Lizenzen und die Grafiken. Anschließend baut und testet der native Workflow die Desktop-App für Linux, Windows und beide Mac-Architekturen. Nur ein manuell gestarteter Lauf stellt die Pakete als Actions-Artefakte bereit. [Nativer Build-Workflow](.github/workflows/native-desktop.yml) · [CI-Ergebnisse](https://github.com/ST1CKEL/it-organizer-pro/actions/workflows/main-checks.yml) · [Prüfstand](native/VALIDATION.md)

## Frühere Ausgaben

IT-Organizer Classic 0.6.0 verwendet Tauri und ein eigenes Datenverzeichnis. Nach dem Build öffnet `npm run start:classic` diese Ausgabe. Der frühere Webdienst 0.3.0 ist archiviert. [Classic-Handbuch und Build](docs/CLASSIC.md) · [Webarchiv](classic/web/README.md)

## Mitwirken und Lizenz

Fehlermeldungen, Änderungsvorschläge und Pull Requests sind willkommen. Für vertrauliche Sicherheitsmeldungen gibt es einen eigenen Meldeweg. [Mitwirken](CONTRIBUTING.md) · [Sicherheitsmeldungen](SECURITY.md)

Der Projektcode steht unter der MIT-Lizenz. Für mitgelieferte Schriften und Fremdcode gelten die jeweiligen Lizenztexte. Für Windows-Pakete mit eingebetteter .NET-Laufzeit sind [zusätzliche Bedingungen zu prüfen](OPEN-SOURCE.md#was-vor-einer-veröffentlichung-noch-zu-prüfen-ist). [Projektlizenz](LICENSE) · [Schriftlizenzen](assets/fonts/) · [Lizenz des mitgelieferten GLib-Bindings](classic/src-tauri/vendor/glib/LICENSE)

[Produktzeichen und SVG-Quellen](assets/app-icon/README.md) · [Lizenzen und Prüfung vor der Weitergabe](OPEN-SOURCE.md) · [Namens- und Bildrecherche](docs/MARKENRECHERCHE-2026-12-15.md)
