# Schlüsselsignal für IT-Organizer Pro

![Produktzeichen auf dunklem und hellem Grund](preview.png)

Das sechseckige **O** bildet den Rahmen. Das **i** trägt einen schrägen Einschnitt wie ein Schlüssel. Sein gelbgrüner Punkt erinnert an die Statusleuchte eines Servers. Auf dem Sperrbildschirm erscheint das gleiche Motiv auf dem oberen Servermodul.

## Herkunft und Lizenz

Die Vektordateien wurden für dieses Projekt mit KI-Unterstützung direkt als SVG-Code entworfen. Die Formen bestehen aus selbst definierten Pfaden und Farbverläufen. Das Zeichen enthält weder externe Bilder noch Schriftzeichen, Vorlagen oder fremde Symbolbibliotheken. Die Vorschautafel verwendet das im Projekt enthaltene [Red Hat Text](../fonts/LICENSE).

Für die SVG-Dateien, die daraus exportierten Grafiken und die Vorschautafel gilt die [MIT-Projektlizenz](../../LICENSE), soweit Rechte daran bestehen. Copyright-Hinweis und Erlaubnistext bei der Weitergabe beilegen. Die Lizenz der Schrift bleibt erhalten. Die Verwendung als Marke erfordert eine gesonderte Prüfung.

## Dateien

| Datei | Verwendung |
| --- | --- |
| [it-organizer.svg](it-organizer.svg) | Master auf einem Raster aus 128 Einheiten, transparente Außenfläche |
| [it-organizer-small.svg](it-organizer-small.svg) | Angepasste Silhouette, weniger Schattierung und stärkerer Kontrast bei 16, 24 und 32 Pixeln |
| `icon-*.png` | Neun Größen von 16 bis 1024 Pixeln, darunter 256 für die App und 128 für die Projektseite |
| `it-organizer.ico` | Sieben Windows-Formate bis 256 Pixel |
| `it-organizer.icns` | Elf macOS-Repräsentationen für Standard- und Retina-Displays |
| [workspace.svg](workspace.svg) und `workspace.png` | Serverillustration für Anmeldung und Startseite |

## Erneut exportieren

Der Export läuft im Projektstamm mit Node.js und Sharp. Für die fertige App werden diese Werkzeuge nicht benötigt.

```sh
export_dir="$(mktemp -d)"
npm install --prefix "$export_dir" --no-save sharp@0.35.6
export NODE_PATH="$export_dir/node_modules"
node native/scripts/export-app-icon.cjs
node native/scripts/export-app-icon.cjs --check
python3 native/tests/app_icon_test.py
```

Der JavaScript-Export aktualisiert auch `pages/assets/app-icon.png`. Der Bytevergleich wurde unter Linux mit Sharp 0.35.6 und librsvg 2.63.4 geprüft. Andere Renderer können abweichende Pixel erzeugen. Der plattformunabhängige Python-Test prüft die SVG-Verweise, die PNG-Größen, die Website-Kopie sowie jedes im ICO und ICNS enthaltene PNG.

## Weitere Projektgrafiken

Der Export erzeugt auch die [Classic-Plattformicons](../../classic/src-tauri/icons/). Die kleine Variante gilt dort bis 32 Pixel. Die iOS-Exporte erhalten einen dunklen Hintergrund. Die Android-Vordergründe lassen außen Platz für die Systemmaske.

Der [Verbindungshintergrund](../network.svg) und die [34 Bedienicons](../../classic/icons.js) sind weitere hier entworfene SVG-Pfade unter MIT. Die [Serveransicht](../../pages/assets/serveransicht.webp) zeigt die eigene Linux-Oberfläche mit Testdaten. Das Stickelbroeck-Labs-Logo ist davon unabhängig und wird vom Export nicht verändert.

Nach Änderungen zuerst Quelle, Lizenz und fertige Bilder prüfen. Anschließend die betroffenen SHA-256-Werte in [artwork-evidence.json](../../scripts/artwork-evidence.json) gezielt aktualisieren. Bei Textdateien vor dem Hashen CRLF auf LF normalisieren. Der reguläre Build übernimmt keine neuen Prüfsummen automatisch.
