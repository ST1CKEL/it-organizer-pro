# IT-Organizer Pro

IT-Organizer Pro bündelt Server, SSH-Schlüssel, Zugangsdaten, Git-Repositories und Betriebsdokumentation in einer lokalen Desktop-App. Wer einen Server öffnet, findet dort auch die zugehörigen Notizen, Wartungstermine und Verbindungen. Der persönliche Arbeitsbereich liegt verschlüsselt auf dem Gerät. Für einen gemeinsamen Bestand kann ein Team einen eigenen Koordinationsdienst betreiben.

Die Projektwebsite führt zu den Downloads, der Installation für dein Betriebssystem und dem Handbuch. [IT-Organizer Pro auf GitHub Pages](https://st1ckel.github.io/it-organizer-pro/)

## Installieren und starten

Wähle im Downloadkatalog das Paket für dein System. Die vorgebauten Pakete enthalten die .NET-Laufzeit. [Downloadkatalog](https://kico-dev.de/#it-organizer-pro) · [Paketversionen, Prüfsummen und Signaturen](native/distribution/README.md)

| System | Installation |
| --- | --- |
| Linux x86_64 | TAR.GZ in einen dauerhaften Ordner entpacken und dort `IT-Organizer-Pro` starten. Das mitgelieferte `install-launcher.sh` legt auf Wunsch einen Menüeintrag an. |
| Windows x64 | ZIP vollständig entpacken. Im Programmordner `IT-Organizer-Pro.exe` öffnen. |
| macOS 15 oder neuer | ZIP für Apple Silicon oder Intel laden, entpacken und `IT-Organizer Pro.app` öffnen. Die Pakete sind ad hoc signiert. Eine Apple-Notarisierung steht aus. |

1. Lege beim ersten Start eine Master-Passphrase fest und wähle **Arbeitsbereich anlegen**.
2. Wähle **Server hinzufügen** und gib Name und Adresse ein. Schlüssel, Zugänge oder Notizen kannst du danach im Servereintrag ergänzen.
3. Erstelle unter **Einstellungen → Sicherungen** eine verschlüsselte Komplettsicherung. Bewahre die Sicherungs-Passphrase getrennt von der Datei auf.

Für den Umzug von einem anderen Gerät oder von IT-Organizer Classic öffnest du am Sperrbildschirm **Sicherung wiederherstellen**. Prüfe die Vorschau vor der Bestätigung. Beim Wiederherstellen ersetzt die App den lokalen Zielbestand. [Einrichten und umziehen](native/README.md#einrichten-und-umziehen) · [Wiederherstellung im Detail](native/README.md#formatwechsel-und-wiederherstellung)

## Mit dem Organizer arbeiten

- **Server verwalten.** Sammlungen und Favoriten ordnen das Verzeichnis. Einträge verbinden SSH-Schlüssel, Zugangsdaten, Notizen, Anhänge, Git-Repositories und Wartungsaufgaben mit dem jeweiligen Server. [Bedienungsanleitung](native/README.md)
- **Eine Verbindung öffnen.** Starte ein SSH-Terminal oder eine VNC-Sitzung aus dem Servereintrag. VNC unterstützt auch Verbindungen über ein SSH-Gateway. [Terminal und VNC](native/README.md#serverarbeitsfläche-terminal-und-vnc)
- **Im Team arbeiten.** Gemeinsame Bestände unterstützen Rollen, Einladungen und den Vergleich gleichzeitig bearbeiteter Einträge. Der Teamdienst wird separat betrieben. [Teamdienst einrichten](native/team/README.md)

## Aus dem Quellcode bauen

Das Backend unter `native/backend/` verwendet C# und .NET 10, die Oberfläche unter `native/frontend/` Rust und egui. Der Linux-x64-Paketbau benötigt Git, Bash, das .NET 10 SDK, Rust mit Cargo, eine C/C++-Werkzeugkette und Python ab 3.11. Die CI verwendet .NET SDK 10.0.402 und Rust 1.98.1. Führe die Befehle im Repository-Hauptverzeichnis aus.

```bash
bash native/scripts/build-linux.sh
./native/output/linux/IT-Organizer-Pro/IT-Organizer-Pro
```

Alternativ öffnet `npm start` das bereits gebaute native Paket. Unter Linux kann auch der Projektstarter **IT-Organizer Pro.desktop** verwendet werden. Mit `npm run install:launcher` erscheint die App im persönlichen Anwendungsmenü. Die npm-Skripte setzen Node.js ab Version 22 voraus.

Die Backend-, Oberflächen- und Migrationstests lassen sich einzeln starten.

```bash
dotnet run --project native/tests/Organizer.Tests.csproj
cargo test --locked --manifest-path native/frontend/Cargo.toml
cargo test --locked --manifest-path native/migration/Cargo.toml
```

Bei Pushes auf `main` und Pull Requests gegen `main` prüft GitHub Actions zuerst das JavaScript der Classic-Ausgabe. Anschließend baut und testet der native Workflow die Desktop-App für Linux, Windows und beide Mac-Architekturen. [Nativer Build-Workflow](.github/workflows/native-desktop.yml) · [CI-Ergebnisse](https://github.com/ST1CKEL/it-organizer-pro/actions/workflows/main-checks.yml) · [Prüfstand](native/VALIDATION.md)

## Frühere Ausgaben

IT-Organizer Classic 0.6.0 verwendet Tauri und ein eigenes Datenverzeichnis. Nach dem Build öffnet `npm run start:classic` diese Ausgabe. Der frühere Webdienst 0.3.0 ist archiviert. [Classic-Handbuch und Build](docs/CLASSIC.md) · [Webarchiv](web/README.md)

## Mitwirken und Lizenz

Fehlermeldungen, Änderungsvorschläge und Pull Requests sind willkommen. Für vertrauliche Sicherheitsmeldungen gibt es einen eigenen Meldeweg. [Mitwirken](CONTRIBUTING.md) · [Sicherheitsmeldungen](SECURITY.md)

Der Projektcode steht unter der MIT-Lizenz. Für mitgelieferte Schriften und Fremdcode gelten die jeweiligen Lizenztexte. [Projektlizenz](LICENSE) · [Schriftlizenzen](assets/fonts/) · [Lizenz des mitgelieferten GLib-Bindings](src-tauri/vendor/glib/LICENSE)
