# macOS-Veröffentlichung vom 3. November 2026

**Stand: veröffentlicht und über den tatsächlichen öffentlichen Download geprüft.** Die Produktseite bietet die Mac-Version samt Prüfsumme und Prüfbericht auf Deutsch und Englisch an.

[Mac-Paket](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-03-macos-arm64-63d55e5/macos/IT-Organizer-Pro-1.1.0-preview-macos-arm64.zip) · [SHA-256](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-03-macos-arm64-63d55e5/macos/SHA256SUMS) · [öffentlicher Prüfbericht](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-03-macos-arm64-63d55e5/macos/VALIDATION.txt)

## Paket

- Quellstand: `63d55e59c46764afa9a3a890bca93e5c97019423`, Version 1.1.0, macOS Apple Silicon (ARM64).
- App: `~/Library/Developer/IT-Organizer-Pro/builds/63d55e5/macos-arm64/IT-Organizer Pro.app`.
- Lokale Kopie des öffentlichen Pakets: `native/output/website-release/2026-11-03-macos-arm64-63d55e5/macos/IT-Organizer-Pro-1.1.0-preview-macos-arm64.zip`.
- Größe: 48.908.702 Bytes.
- SHA-256: `5fa9fed922a2a8b73ad93204e326251df096f1d6b6dd92d39356bb5f744fb7b3`.
- Neben dem ZIP liegen `SHA256SUMS`, `VALIDATION.txt` und `release.json`. Alle drei in SHA256SUMS aufgeführten Dateien wurden geprüft.
- Ad hoc signiert, nicht Apple-notarisiert. Kein Intel-Build und keine Freigabe für ältere macOS-Versionen.

## Prüfung

Der neue Quellstand korrigiert die macOS-Signierreihenfolge: erst verschachtelte Programme/Bibliotheken, dann das vollständige Bundle. Der neue Regressionstest prüft beide Mac-Architekturen mit beiden Verzeichnisreihenfolgen.

Frisch erfolgreich: Paketierungsregression, 28 Rust-Oberflächentests, 6 Migrations-/Kryptografietests, tatsächliches Paket mit Schlüssel-/Sicherungs-/Altformat-/Sperrprüfungen, UTF-8 über echte Pipes, 12 SSH-/VNC-/Schlüsselexportprüfungen und 35 Katalog-MCP-Prüfungen. Die fertige App wurde über LaunchServices in einem leeren temporären Bestand gestartet und regulär geschlossen; das gebündelte Backend wurde dabei ebenfalls beendet.

Strenge Signaturprüfung am endgültigen Ausgabeort und nach ZIP-Entpacken erfolgreich. Alle fünf enthaltenen Programme sind ARM64, das Produkt-Icon ist korrekt, und der Produktionsbuild enthält keinen UI-Testtreiber. Die 33 Grafikansichten und zwei Tastaturabläufe aus der vorherigen Prüfung beziehen sich auf unveränderten Anwendungscode; sie wurden diesmal nicht wiederholt.

Nachweise: `native/evidence/macos-release-2026-11-03/`, insbesondere `package-verification.json`, `production-launch.json` und die Testprotokolle.

## Bereitstellung und öffentlicher Nachweis

Das Paket wurde zunächst in ein getrenntes Serververzeichnis hochgeladen, mit `SHA256SUMS` geprüft und anschließend atomar unter dem neuen, unveränderlichen Pfad `/downloads/it-organizer-pro/previews/2026-11-03-macos-arm64-63d55e5/macos/` freigegeben. Der öffentliche HTTPS-Download stimmt in Größe, SHA-256, allen fünf Programmen und ausführbaren ZIP-Dateirechten mit dem lokal geprüften Paket überein. Auch alle drei Metadaten-/Prüfdateien stimmen bytegenau überein.

Für die Website wurde der aktuelle Quellstand auf dem Host separat gesichert und gebaut. Genau eine Datei wurde aktiviert: `src/content/projects/it-organizer-release.ts`. Die Änderung ergänzt drei Mac-Links, die Plattform und die deutsch/englischen Hinweise. Die anderen 83 gesicherten Quelldateien blieben unverändert; bisherige Linux-/Windows-Downloads und die Updatekanäle wurden nicht ersetzt.

Build und Typprüfung, separater Loopback-Prüfcontainer einschließlich Health-Endpunkt, Linux-/Windows-Links, Galerie und Rechtstextseiten waren erfolgreich. Die Aktivierung nutzte das bestehende Rollback-Verfahren und erhielt das alte Image. Neues Live-Image: `sha256:d420dcec083ed7cfbada05ad8d3fa2caa6a10b8334fbe9216c8bd319b9fe7b47`; Container gesund. Die tatsächliche öffentliche Browseransicht zeigt den Mac-Download und die korrekten Hinweise in beiden Sprachen.

Der begrenzte Website-Datensatz steht in `native/distribution/macos-release-2026-11-03.json`. `apply-website-release.py` akzeptiert hierfür `--record`; der bisherige Standarddatensatz bleibt erhalten.

Lokale Nachweise: `website-publication-receipt.json`, `public-download-verification.json`, `publication-status.json` und `website-published.png` unter `native/evidence/macos-release-2026-11-03/`.
