# Zu IT-Organizer Pro beitragen

Fehlerberichte, Verbesserungen und Pull Requests sind willkommen. Gib bei einem Fehler die Ausgabe (nativ oder Classic), die App-Version, das Betriebssystem und die Schritte zum Nachvollziehen an. Verwende für Beispiele und Screenshots einen leeren Arbeitsbereich mit erfundenen Daten. [Fehler und Wünsche auf GitHub](https://github.com/ST1CKEL/it-organizer-pro/issues) · [Sicherheitsprobleme vertraulich melden](SECURITY.md)

## Änderungen entwickeln

Erstelle einen Branch vom aktuellen `main`. Die native Oberfläche liegt in `native/frontend/`, das Backend in `native/backend/` und der optionale Teamdienst in `native/team/`. Die JavaScript-Dateien im Projektstamm und `src-tauri/` gehören zur Classic-Ausgabe. [Native Bauanleitung](native/README.md)

Führe die Prüfungen für den geänderten Teil im Projektstamm aus.

| Bereich | Befehl |
| --- | --- |
| Native Oberfläche | `cargo test --locked --manifest-path native/frontend/Cargo.toml` |
| Migration | `cargo test --locked --manifest-path native/migration/Cargo.toml` |
| .NET-Backend | `dotnet run --project native/tests/Organizer.Tests.csproj` |
| Teamdienst unter Linux | `bash native/team/check-linux.sh` |
| JavaScript und Startskripte | `npm ci && npm run check && npm test` |

Beschreibe im Pull Request die Änderung aus Sicht der Anwender, die ausgeführten Tests und bei plattformspezifischen Änderungen das geprüfte Betriebssystem. Lege neue Testdaten künstlich an. Der eigene Projektcode steht unter der [MIT-Lizenz](LICENSE). Übernommene Schriften und Bibliotheken behalten ihre jeweiligen Lizenztexte.
