# Gestaltung von IT-Organizer Pro

![Produktzeichen auf dunklem und hellem Grund](assets/app-icon/preview.png)

Das **Schlüsselsignal** ist das eigene Zeichen von IT-Organizer Pro. Ein sechseckiges **O** umschließt ein **i** mit einem Schlüsseleinschnitt. Der gelbgrüne Punkt erinnert an die Leuchte eines Servers. Auf der Startseite taucht das Zeichen auf dem oberen Modul der [Serverillustration](assets/app-icon/workspace.svg) wieder auf. Auf dem Sperrbildschirm sitzt Ping auf einem animierten Terminal im Pixelstil.

Für kleine Symbole von 16 bis 32 Pixeln gibt es eine [vereinfachte Zeichnung](assets/app-icon/it-organizer-small.svg). Die [SVG-Quellen und Exporte](assets/app-icon/README.md) dokumentieren Größen, Herkunft und Lizenz. Das Logo von Stickelbroeck Labs kennzeichnet den Herausgeber unter **Einstellungen → App-Info**.

## Native Arbeitsfläche

Links stehen die Serversuche und die nach Kunden oder Sammlungen geordneten Einträge. Ein Klick auf den Sammlungsnamen zeigt die zugehörigen Server. Der Pfeil daneben klappt den Zweig ein oder aus. Wer bereits weiß, wonach er sucht, öffnet mit **Strg+Umschalt+P** oder **Cmd+Umschalt+P** die globale Suche.

![Native Serveransicht mit Beispieldaten im dunklen Modus](pages/assets/serveransicht.webp)

Im Serverkopf stehen Zieladresse und Verbindungsaktionen. Reiter führen zu Verbindungen, Zugängen, Schlüsseln und Dokumentation. SSH, VNC und eingebettete RDP-Sitzungen öffnen eigene Reiter. Dort ist der Verbindungszustand ablesbar. Die Leuchte im Produktzeichen ist ein festes Gestaltungselement.

In schmalen Fenstern lässt sich die Serverliste einklappen. Die Karten auf der Startseite und in den Einstellungen passen sich der verfügbaren Breite an. Die [Bedienungsanleitung](native/README.md#bedienung) beschreibt die Navigation mit Maus und Tastatur.

## Farben und Schrift

Die dunkelgrüne Seitenleiste bleibt in beiden Darstellungen erhalten. Unter **System** folgt die App der Farbvorgabe des Betriebssystems. **Hell** und **Dunkel** lassen sich auch direkt auswählen.

| Element | Hell | Dunkel |
| --- | --- | --- |
| Hintergrund | `#F6F8F7` | `#111515` |
| Inhaltsflächen | `#FFFFFF` | `#202626` |
| Haupttext | `#13251F` | `#F8FBFA` |
| Hauptaktion | Weiß auf `#05583B` | `#053E2A` auf Weiß |

**Red Hat Text** gliedert die Oberfläche in drei Schriftstärken. **Source Code Pro** hält Zeichen in Adressen und Terminalausgaben auf gleicher Breite. Die App bindet die [Schriften](native/frontend/src/fonts.rs) lokal ein. Die [Lizenztexte](assets/fonts/) liegen bei den Schriftdateien.

Die nativen [Farben und Bedienelemente](native/frontend/src/design.rs) und [Symbole](native/frontend/src/design/icons.rs) sind in Rust definiert. [Gestaltungsverlauf und Prüfergebnisse](native/DESIGN-2026.md#aktuelle-arbeitsfläche) dokumentieren die Entwicklung der Arbeitsfläche.

## Historische Classic-Ausgabe

IT-Organizer Classic 0.6.0 verwendete eine Tauri-Oberfläche mit Inter und JetBrains Mono. In der dunklen Ansicht hoben sich türkisfarbene Aktionen von blauschwarzen Flächen ab. Die Übersicht ordnete Zugang und Serverdaten links an, Zuordnungen, Notizen und KI-Freigaben rechts. In schmalen Fenstern standen diese Bereiche untereinander.

Das [Classic-Handbuch](docs/CLASSIC.md), die [Stilvorlagen](classic/styles.css) und die [Bedienicons](classic/icons.js) beschreiben diese frühere Ausgabe.
