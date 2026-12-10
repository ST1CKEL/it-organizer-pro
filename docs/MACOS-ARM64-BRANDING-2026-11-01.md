# macOS ARM64 – Aktualisierung vom 1. November 2026

Aktueller GitHub-Stand: `ddeb992` (vollständige Kennung in `BUILD-INFO.json`). Die beiden Änderungen seit dem [ersten Mac-Build](MACOS-ARM64-2026-11-01.md) wurden geprüft und per Fast-forward übernommen. Die lokalen macOS-Anpassungen blieben erhalten.

## Übernommene Änderungen

- Eigenständiges blaues Serverregister als Produktzeichen, getrennt vom Herausgeberlogo.
- Neues macOS-ICNS mit elf Standard-/Retina-Repräsentationen von 16 bis 1024 Pixeln.
- App-Info unter Einstellungen: Produktname, kompilierte Version **1.1.0**, unverändertes Stickelbroeck-Labs-Logo und Website-Link.
- Die Änderungen an der Veröffentlichung wurden nur gelesen; es wurde nichts veröffentlicht.

## macOS-Anpassung

Der Dateianbieter des lokalen Dokumente-Ordners hängt nach dem Build wiederholt `com.apple.FinderInfo` an `.app`-Ordner an. Dadurch schlägt `codesign --verify --deep --strict` trotz unveränderter signierter Inhalte fehl. Das Entfernen des Attributs im synchronisierten Ordner hält nicht dauerhaft vor.

`native/scripts/build-macos.sh` verwendet deshalb standardmäßig den nicht synchronisierten Ausgabeordner `~/Library/Developer/IT-Organizer-Pro/builds/<Git-Kurzkennung>/`. Es prüft die Signatur zusätzlich nach dem Verschieben an den endgültigen Ausgabeort. Falls vorhanden, entfernt es ausschließlich FinderInfo und ResourceFork aus dem neu erzeugten Bundle; Quarantäne-, Herkunfts- und andere Attribute bleiben erhalten. Bestehende Pakete werden nicht überschrieben.

Der Pakettest `native/tests/release_smoke.py` akzeptiert jetzt `--output-root`, damit er auch diesen Ausgabeort direkt prüfen kann.

## Aktuelles Paket

- App: `~/Library/Developer/IT-Organizer-Pro/builds/ddeb992/macos-arm64/IT-Organizer Pro.app`
- ZIP: `~/Library/Developer/IT-Organizer-Pro/builds/ddeb992/macos-arm64.zip`
- Prüfsumme: dieselbe ZIP-Datei mit Endung `.sha256`.
- Nachweise: `native/evidence/macos-arm64-branding/`.

Zum erneuten Bauen, aus dem Projektordner:

```bash
PYTHON_BIN="$PWD/native/output/test-venv/bin/python" \
  ITOP_OUTPUT_ROOT="$HOME/Library/Developer/IT-Organizer-Pro/builds/ddeb992-rebuild" \
  bash native/scripts/build-macos.sh
```

## Neu ausgeführte Prüfungen

| Prüfung | Ergebnis | Nachweis unter `native/evidence/macos-arm64-branding/` |
|---|---|---|
| Rust-Oberfläche | 28 Tests erfolgreich, einschließlich Produktzeichen und unverändertem Herausgeberlogo | `frontend-tests.log` |
| Nativer macOS-Build | Eigenständiges ARM64-Paket mit gebündelter .NET-Laufzeit erfolgreich gebaut | `final-build.log` |
| Oberfläche | 33 Ansichten und 2 Tastaturprüfungen erfolgreich | `gui-tests.log`, `gui/result.json` |
| Neue App-Info | Hell/Dunkel, jeweils normale und minimale Fenstergröße; vollständig sichtbar und visuell geprüft | `gui/app-info-*.png` |
| ICNS-Paket | Alle elf Repräsentationen stimmen mit den versionierten PNG-Dateien überein | `package-checks.json`, `packaged-icon.png` |
| Paketintegrität | Alle fünf Programme ARM64; Bundle-Version korrekt; kein UI-Testtreiber; SHA-256 und ZIP-Integrität korrekt | `package-checks.json` |
| Signatur | Strenge Ad-hoc-Signaturprüfung am endgültigen Ausgabeort und nach ZIP-Entpacken erfolgreich; später nochmals geprüft | `package-checks.json` |
| Laufzeit | Leerer Bestand, verschlüsselte Teamidentität, Schlüssel, Sicherung, Altformat-Import, Sperren/Wiederöffnen und sauberes Backend-Ende erfolgreich | `final-package-smoke.log` |
| Unicode | Umlaute, Euro, CJK, Emoji und fragmentierte UTF-8-Eingaben mit dem finalen Paket erfolgreich | `final-package-unicode.log` |
| Produktions-App | LaunchServices-Start, Entsperren eines künstlichen Prüfbestands, Einstellungen samt App-Info per Accessibility geprüft; normales Fensterschließen beendet auch das Backend | `production-launch.json` |

Der Testbestand war temporär. Es wurden keine produktiven Daten verändert. Backend-, SSH-/VNC-, MCP- und Teamquellen sind gegenüber dem ausführlich geprüften ersten Mac-Build unverändert; dessen Netzwerkprüfungen wurden in dieser Aktualisierung nicht wiederholt. Der Linux-spezifische X11-Test für den Tastaturfokus des Herausgeberlinks wurde nicht als macOS-Prüfung ausgeführt.

Das Paket bleibt eine Entwicklungsvorschau für **Apple Silicon**, lokal **ad hoc signiert und nicht notarisiert**. Intel-Macs, ältere macOS-Versionen und Gatekeeper nach Internetdownload sind durch diese lokale Prüfung nicht abgedeckt.
