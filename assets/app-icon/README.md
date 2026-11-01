# IT-Organizer Pro: Serverregister

Eigenständiges Produktzeichen der nativen Desktop-App: drei versetzte Registerelemente mit zwei Servereinschüben. Die blaue Staffelung greift die Fluent-Farben der App auf. Das unveränderte Herausgeberlogo bleibt unter `assets/stickelbroeck-mark.png` und erscheint in der App-Info.

## Quelldateien und Exporte

- `it-organizer.svg`: Master mit 1024 × 1024 Einheiten, transparentem Hintergrund, Lichtkanten und dezenten Tiefenschatten.
- `it-organizer-small.svg`: vereinfachte, kräftigere Silhouette für 16, 24 und 32 Pixel.
- `icon-*.png`: RGBA-Dateien mit 16, 24, 32, 48, 64, 128, 256, 512 und 1024 Pixeln.
- `it-organizer.ico`: sieben einzelne, optisch passende Größen von 16 bis 256 Pixeln für die Windows-EXE.
- `it-organizer.icns`: Standard- und Retina-Repräsentationen von 16 bis 1024 Pixeln für das macOS-Bundle.
- `preview.png`: große Ansichten und Desktop-Größen in tatsächlicher Auflösung auf hellen und dunklen Flächen.

Palette: Tiefblau `#0B3B66`, App-Blau `#0F6CBD`, Hellblau `#479EF5`, Lichtkante `#D9EFFF`. Schrift gehört ausschließlich zur Vorschautafel; das Icon selbst enthält keine Schrift.

## Erneut exportieren

```sh
python3 native/scripts/export-app-icon.py
python3 native/scripts/export-app-icon.py --check
```

Benötigt ImageMagick mit RSVG und Pillow; die geprüften Exporte entstanden mit ImageMagick 7.1.2-34, RSVG 2.62.4 und Pillow 12.3.0. Andere Renderer-Versionen können abweichendes Antialiasing erzeugen. Die PNG-, ICO- und ICNS-Dateien werden versioniert und direkt in Builds verwendet. Die installierte App und die Paket-Builds benötigen keine Bildbearbeitungswerkzeuge.

Das native Fenster verwendet `icon-256.png`; Linux-Pakete liefern dieselbe Datei als `icon.png`. Das Windows-Buildskript bettet die ICO-Datei als Ressource ein und unterstützt dabei auch das Windows-Ziel beim Cross-Build. macOS-Pakete verwenden die ICNS-Datei aus diesem Verzeichnis. Die ältere Tauri-Ausgabe besitzt weiterhin ihre bisherigen Assets.
