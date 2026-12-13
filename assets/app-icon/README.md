# IT-Organizer Pro: Serverregister

Eigenständiges Produktzeichen der nativen Desktop-App: drei versetzte Registerelemente mit zwei Servereinschüben. Die grüne Staffelung greift die Fluent-Farben der App auf. Das unveränderte Herausgeberlogo bleibt unter `assets/stickelbroeck-mark.png` und erscheint in der App-Info.

## Quelldateien und Exporte

- `it-organizer.svg`: Master mit 1024 × 1024 Einheiten, transparentem Hintergrund, Lichtkanten und dezenten Tiefenschatten.
- `it-organizer-small.svg`: vereinfachte, kräftigere Silhouette für 16, 24 und 32 Pixel.
- `icon-*.png`: RGBA-Dateien mit 16, 24, 32, 48, 64, 128, 256, 512 und 1024 Pixeln.
- `it-organizer.ico`: sieben einzelne, optisch passende Größen von 16 bis 256 Pixeln für die Windows-EXE.
- `it-organizer.icns`: Standard- und Retina-Repräsentationen von 16 bis 1024 Pixeln für das macOS-Bundle.
- `preview.png`: große Ansichten und Desktop-Größen in tatsächlicher Auflösung auf hellen und dunklen Flächen.

Palette: Tannengrün `#06462D`, Smaragdgrün `#058452`, Mintgrün `#52DB95`, Lichtkante `#DDFFF0`. Schrift gehört ausschließlich zur Vorschautafel; das Icon selbst enthält keine Schrift.

## Erneut exportieren

Für den optionalen Export im Projektstamm wird Sharp benötigt. Die folgenden Befehle installieren es in einem temporären Verzeichnis und lassen die Projektabhängigkeiten unverändert.

```sh
export_dir="$(mktemp -d)"
npm install --prefix "$export_dir" --no-save sharp@0.35.6
export NODE_PATH="$export_dir/node_modules"
node native/scripts/export-app-icon.cjs
node native/scripts/export-app-icon.cjs --check
```

Die grünen Exporte entstanden auf macOS mit Node.js, Sharp 0.35.6 und librsvg 2.63.4. Der Schalter `--check` vergleicht die Dateien byteweise. Andere Renderer-Versionen und Systemschriften auf der Vorschautafel können abweichen. Das ältere Skript `native/scripts/export-app-icon.py` verwendet ImageMagick und Pillow und erzeugt abweichende Dateien. Die installierte App und die Paket-Builds verwenden die eingebetteten Exporte und benötigen keine Bildbearbeitungswerkzeuge.

Das native Fenster verwendet `icon-256.png`; Linux-Pakete liefern dieselbe Datei als `icon.png`. Das Windows-Buildskript bettet die ICO-Datei als Ressource ein und unterstützt dabei auch das Windows-Ziel beim Cross-Build. macOS-Pakete verwenden die ICNS-Datei aus diesem Verzeichnis. Die ältere Tauri-Ausgabe besitzt weiterhin ihre bisherigen Assets.
