# Lizenzprüfung für Classic und das Webarchiv

Vor der Installation von npm-Paketen im Projektstamm `python3 scripts/check-classic-licenses.py` ausführen. Voraussetzung ist Python 3.11 oder neuer. Unter Windows heißt der Befehl `python`. Die normale Prüfung läuft offline. Sie ist auch in die npm-Installation, die Vorbereitung der Oberflächen, die Buildskripte für Classic, den Cargo-Build beider Projekte und die historische Docker-Buildstufe eingebunden.

`classic/licenses.json` bindet die Freigabe an die Prüfsummen der Manifeste, der Lockdateien und des mitgelieferten GLib-Quellbaums. Die Lockdateien enthalten die Integritätswerte der einzelnen Pakete. Pro Paket stehen zuerst der deklarierte Lizenz-Ausdruck und danach die ausgewählte Lizenz. Bei Alternativen gilt die Reihenfolge MIT, BSD und Apache-2.0. Verknüpfungen mit `AND` bleiben erhalten. Nur die in der Prüfung benannten weiteren Lizenzformen sind zulässig. Unbekannte Ausdrücke, geänderte Pakete und abweichende Quellen stoppen die Prüfung. Für die verwendeten Grafiken läuft zusätzlich die Classic-Prüfung.

## Änderungen prüfen

1. Kontrolliere die Änderungen der Abhängigkeiten und der Paketquellen. Lade für beide Projekte die festgelegten Cargo-Archive.

   ```sh
   cargo fetch --locked --manifest-path classic/src-tauri/Cargo.toml
   cargo fetch --locked --manifest-path classic/web/Cargo.toml
   python3 scripts/check-classic-licenses.py --verify-archives --verify-npm
   ```

   Die letzte Zeile prüft den bisher freigegebenen Stand. Sie vergleicht Cargo-Archive im lokalen Cache anhand der SHA-256-Werte und der enthaltenen Manifeste. Die npm-Archive lädt sie von registry.npmjs.org und prüft SHA-512 sowie Namen, Version und Lizenz aus der enthaltenen package.json.

2. Für beabsichtigte Änderungen erzeugt `python3 scripts/check-classic-licenses.py --propose > licenses-candidate.json` einen separaten Vorschlag mit denselben Archivprüfungen. Vergleiche ihn mit `classic/licenses.json`. Prüfe vor der Übernahme die Originaltexte und die Weitergabebedingungen aller betroffenen Komponenten. Ein Vorschlag ändert keine Freigabe.
3. Übernimm den geprüften Stand und wiederhole die Prüfung, `npm ci` und `npm test`. Bei einem Lizenzwechsel auch die [mitgelieferten Hinweise und den Quellzugang](deploy/README.md) kontrollieren.

Die Liste enthält auch Werkzeuge und optionale Plattformabhängigkeiten. Die Prüfung deckt keine Pakete des Betriebssystems oder der Container-Basisimages ab. Sie ersetzt keine Kontrolle der tatsächlich ausgelieferten Dateien.
