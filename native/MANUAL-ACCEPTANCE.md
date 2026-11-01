# Manuelle Abnahme 1.1.0

Diese Prüfung ergänzt die automatisierten Tests. Sie ist getrennt auf Linux x64, Windows x64, macOS Intel und macOS Apple Silicon auszuführen. Einen Test-SSH-Server und VNC-Testdesktop verwenden; der produktive Organizer-Bestand gehört nicht in die Abnahme.

## Vorbereitung

Paket entpacken und vor dem Start `ITOP_DATA_DIR` auf einen neuen Testordner setzen. Die Oberfläche reicht diesen Ordner an das gebündelte Backend weiter. Für einen abschließenden Pakettest keine Entwicklungslaufzeit konfigurieren.

Windows (PowerShell im entpackten Programmordner):

```powershell
$env:ITOP_DATA_DIR = Join-Path $env:LOCALAPPDATA "ITOrganizer-1.1-Abnahme"
.\IT-Organizer-Pro.exe
```

Linux (entpackter Programmordner):

```sh
ITOP_DATA_DIR="$PWD/abnahme-daten" ./IT-Organizer-Pro
```

macOS (Ordner neben dem entpackten App-Paket):

```sh
ITOP_DATA_DIR="$PWD/abnahme-daten" "./IT-Organizer Pro.app/Contents/MacOS/IT-Organizer-Pro"
```

## Szenarien

1. Leeren Bestand einrichten, Hell/Dunkel wechseln, sperren und erneut entsperren. App schließen und wieder öffnen; Testbestand und Darstellung bleiben erhalten.
2. Server `apps-2` und `apps-10` in verschiedenen Sammlungen/Umgebungen anlegen. Namen/Adresse suchen, Filter kombinieren und zurücksetzen. Trefferzahl und natürliche Reihenfolge prüfen. Pfeiltasten aus der Suche und aus der Liste, Tab und Strg/Cmd+K verwenden.
3. Fenster auf 820 × 620 Pixel verkleinern, Serverliste ein-/ausklappen und ihre Breite verändern. Lange Namen, Hauptreiter und globale Werkzeuge bleiben erreichbar; Formulare lassen sich scrollen und vollständig per Tastatur bedienen.
4. Einen Testschlüssel importieren oder erzeugen. Vom Schlüssel aus einem Server und Git-Repository zuordnen. Verwendung auf beiden Seiten prüfen, einzelne Zuordnung lösen und sicherstellen, dass Schlüsselmaterial und andere Zuordnungen erhalten bleiben.
5. Passwort mit 24 Zeichen erzeugen; Länge/Zeichengruppen und VNC-Modus mit acht Zeichen ausprobieren. Abbrechen speichert nichts. Zugang speichern, mit leerem Geheimnisfeld bearbeiten und erneut anzeigen: der Wert bleibt erhalten. Nach Name, Konto, Server und Repository suchen, nach Art/Server filtern.
6. Konto und Geheimnis getrennt kopieren. Anzeige verschwindet nach 15 Sekunden. Nach 30 Sekunden oder beim Sperren wird nur ein noch unveränderter, von der App kopierter Geheimniswert gelöscht. Vor Ablauf einen anderen Text kopieren: dieser bleibt erhalten. Für diesen Test ausschließlich künstliche Werte verwenden.
7. Host-Fingerprint über die Testserverkonsole unabhängig vergleichen und bestätigen. SSH verbinden; Shell, Unicode einschließlich € und deutsche AltGr-Zeichen, Tab-Vervollständigung, Pfeile, Strg+C/D und vim/htop prüfen. Fenstergröße ändern, Text auswählen/kopieren/einfügen und mit Strg/Cmd+Umschalt+K zur Serversuche zurückkehren. Reguläres `exit` beendet die Sitzung, die letzte Ausgabe bleibt sichtbar.
8. VNC-Profil zum selben Server mit SSH-Tunnel und anschließend über einen separaten verwalteten Gateway einrichten. Gespeichertes Passwort auswählen. Bild, Maus, Mausrad, Tab/Pfeile/Escape und Tastatureingaben prüfen. Gateway nicht bestätigt oder ohne privaten Schlüssel: nachvollziehbare Fehlermeldung. Direkte VNC-Verbindung separat im Testnetz prüfen.
9. SSH und VNC parallel öffnen, in der Serverliste wechseln und zur aktiven Sitzung zurückkehren. Liste wechseln erhält die Sitzungen; ausdrücklich mit anderem Ziel verbinden ersetzt nur die betreffende Sitzung. VNC trennen erhält die unabhängige SSH-Konsole. App sperren und beenden schließt alle Sitzungen/Tunnel und entfernt die dargestellten Inhalte.
10. Komplettsicherung außerhalb des Testdatenordners erstellen, prüfen und in einen zweiten leeren Testordner wiederherstellen. Server, Notizen, Schlüssel, Zugänge und VNC-Zuordnungen vergleichen. Ein Serverpaket ohne externen Gateway importieren: Gateway muss erneut gewählt werden; enthaltene Passwortzuordnung muss zum importierten Server passen.

## Protokoll

Für jede Plattform Paket-SHA-256, Betriebssystemversion, Architektur, Datum, Prüfer und Ergebnis je Szenario erfassen. Fehler mit genauen Schritten und ausschließlich künstlichen Testdaten dokumentieren. Ein nicht ausgeführtes Szenario bleibt offen.

| Ziel | Tatsächliche Desktop-/VM-Prüfung | Verbleibende Abnahme |
|---|---|---|
| Linux x64 | Native Ansichten, Bash/vim/htop, drei VNC-Wege, Restore und echte KDE-Zwischenablage bestanden | vollständiger manueller Formular-/Tastaturdurchlauf |
| Windows x64 | Frische KVM-VM; nativer Paketstart ohne VC-Laufzeit; Shell/vim/htop, drei VNC-Wege, Maus/Tasten, Restore und Zwischenablage bestanden | aktuelles lokal gebautes Paket, Startfehlerdialog und Clipboard-Korrektur zusätzlich bestanden; vollständiger manueller Durchlauf bleibt offen |
| macOS Apple Silicon | Apple-gehostete VM; Paketstart, native Ansichten, Live-SSH/VNC/Restore, echte Zwischenablage bestanden | letztes Paket und erneuter Start nach allen Korrekturen; vollständiger manueller Durchlauf |
| macOS Intel | Apple-gehostete VM; Paketstart, native Ansichten, Live-SSH/VNC/Restore, echte Zwischenablage bestanden | letztes Paket und erneuter Start nach allen Korrekturen; vollständiger manueller Durchlauf |

Der Nutzer hat den Abschluss mit den lokal verfügbaren Prüfungen gewählt. Die offenen Mac-Pakete und manuellen Durchläufe sind zurückgestellt. Die konkreten Quellstände, Nachweise und die GitHub-Abrechnungsblockade stehen in [VALIDATION.md](VALIDATION.md). Automatisierte Desktop-Szenarien und durchgesehene Aufnahmen werden nicht als vollständig handbedienter Durchlauf aller zehn Szenarien ausgegeben.

Windows-Herausgebersignatur und Apple-Notarisierung sind separate Veröffentlichungsschritte. Die bestehende fehlende System-Sperrereignisüberwachung auf Windows/macOS bleibt in den Einstellungen dokumentiert; manuelle App-Sperre und Inaktivitätssperre werden hier geprüft.

## Weiterer Ausbau 2026

Die getrennte Fluent-Vorschau ist ein Entwicklungsstand. 29 Linux-/Windows-Ansichten, Befehlsnavigation und Einrichten/Entsperren mit egui-Tastaturereignissen sowie reale SSH-/VNC-Szenarien sind automatisiert geprüft. Das ist keine vollständige manuelle Plattformabnahme.

Noch auszuführen: vollständige reale Tastatur- und Bedienhilfenbedienung aller Formulare, Auswahl-/Fehler-/Bestätigungsabläufe, die zurückgestellte Mac-Prüfung des neuen Gestaltungsstands. Der tatsächliche Linux-KDE-Farbschemawechsel einschließlich persönlicher Vorgaben, erhaltenem Formular und gleichzeitigen SSH-/VNC-Verbindungen ist nachgewiesen; Details im aktuellen Prüfbericht. Zwei tatsächlich ausgeführte Windows- und Linux-Teamfrontends bestehen Rollen-/Mehrclient-/Konfliktabläufe. Gesamtziel und weiter offene Funktionen: `DESIGN-2026.md`.

Vorheriger Windows-Fluent-/Teamstand (1. November, `28757a8`): 20 Frontendtests, 63 Windows-Backend-/Arbeitsbereichstests, 26 Ansichten, zwei Tastaturabläufe, Produktionsfenster mit Backend und regulärem Schließen sowie Team-/SSH-/VNC-/Restore-Abläufe tatsächlich bestanden. Die VM nutzt einen separaten Software-Grafiktreiber; das Paket enthält ihn nicht. Unicode wird über rohe UTF-8-stdiorundläufe einschließlich Geheimnis/Passphrase geprüft. Das öffentliche Windows-Vorschaupaket ist im [Distributionsstand](distribution/README.md) dokumentiert.

## Aktueller lokaler Abschluss (1. November 2026)

Produktcode `c4e85e5`: Linux und Windows bestehen je 26 Frontendprüfungen und 29 Darstellungen mit zwei Tastaturabläufen. Das reguläre Linux-Paket besteht zehn zusätzliche Prüfungen über echte X11-Tastaturereignisse einschließlich sichtbarer Serverauswahl und Formularfeldern bei 820×620. Windows bestätigt sechs tatsächliche Appfarbschemawechsel mit erhaltenem Formular, Einstellungen und laufenden SSH-/VNC-Sitzungen. Team-, SSH/vim/htop-, VNC-, Restore- und große Formular-/Protokollabläufe sind tatsächlich ausgeführt. Dies erfüllt den vereinbarten lokalen Prüfumfang; die oben zurückgestellten handbedienten und Mac-Prüfungen werden damit nicht als ausgeführt markiert. Aktuelle Archive und Grenzen: [Downloadstand](distribution/README.md).
