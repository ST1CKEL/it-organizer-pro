# Ausbau 2026: Fluent 2 und vollständige Arbeitsabläufe

Ziel: die native App gestalterisch und funktional auf den Stand 2026 bringen. Der Nutzer hat schnelle Bedienung, zusätzliche Verbindungs-/Verwaltungsfunktionen und Zusammenarbeit mit gemeinsamen Beständen ausdrücklich in den Umfang aufgenommen. Die vorhandenen Funktionen aus 1.1.0 bleiben Bestandteil der Abnahme. Die frühere Vereinbarung, mit lokal verfügbaren Prüfungen zu arbeiten, gilt weiter; öffentliche Veröffentlichung ist ein eigener Schritt. Inzwischen hat der Nutzer ausdrücklich die Downloadbereitstellung auf https://stickelbroeck.com/ verlangt; geprüfte Entwicklungsvorschauen werden dort mit ihrem tatsächlichen Funktions- und Plattformstand angeboten.

## Designstand vom 13. Dezember 2026

Das dunkelgrüne Design ist auf Apple Silicon lokal installiert und geprüft. Die [aktuellen Prüfergebnisse](VALIDATION.md#design-der-nativen-app) dokumentieren die Abnahme für diesen Stand. Die folgenden Angaben zu `c4e85e5` beschreiben die frühere Linux- und Windows-Vorschau.

## Früherer Abschluss im vereinbarten lokalen Prüfumfang

Produktcode `c4e85e5`: Umsetzung und lokal verfügbare Abnahme sind abgeschlossen. Linux und Windows bestehen jeweils 26 Frontendprüfungen, 29 Ansichten, zwei Tastaturabläufe und reale Verbindungs-/Sicherungsprüfungen. Das reguläre Linux-Paket besteht zusätzlich zehn Prüfungen über echte X11-Tastaturereignisse; Windows bestätigt sechs tatsächliche Appfarbschemawechsel mit erhaltenem Entwurf und SSH/VNC. Nutzerdaten und die bisher laufende App bleiben unverändert. Prüfnachweise und Grenzen stehen in `VALIDATION.md`; die Downloadbereitstellung ist in `distribution/README.md` dokumentiert.

Die vom Nutzer zurückgestellten aktuellen Mac-Pakete und vollständig handbedienten Tastatur-/Bedienhilfendurchläufe bleiben offen. Der lokale Abschluss ist keine plattformübergreifende Freigabe oder Herausgebersignatur. Die unten aufgeführten früheren Zwischenstände bleiben als Verlauf erhalten.

## Aktuelle Arbeitsfläche

Die native Arbeitsfläche orientiert sich am Devolutions Remote Desktop Manager. Ein Klick auf einen Sammlungsnamen zeigt die Server dieser Sammlung mit Host, Umgebung und offener Sitzung. Der Pfeil daneben klappt den Zweig ein oder aus. Der Verzeichniskopf zeigt die Bestandsgröße und bei einer Suche die Trefferzahl. Sammlungszeilen und Einrückungen gliedern den Baum. Globale Ziele sind im festen Fuß der Seitenleiste erreichbar. Über **Filter** lassen sich Sammlung, Umgebung und Favoriten eingrenzen. [Oberflächenreferenz von Devolutions](https://docs.devolutions.net/rdm/user-interface)

SSH und VNC öffnen eigene Reiter mit Ziel, Verbindungszustand und Trennaktion. Beim Zurückwechseln erscheint die vorherige Verwaltungsansicht. Im Schlüsseltresor lassen sich Status und Verwendungen in der Liste vergleichen. Fingerprint, Zuordnungen und Export gehören zur Auswahl. Der globale SSH-Import legt den Schlüssel im Tresor ab. Im Serverkontext zeigt der Dialog das Ziel und die bisherige Zuordnung.

Die dunkelgrüne Seitenleiste (`#072E22`) bündelt das Produktzeichen, die Serversuche, die Sammlungen und die globalen Ziele. In der Darstellung **Hell** sind die App-Leiste, die Eingabefelder und die Inhaltsflächen weiß. Ein Hintergrund in `#F6F8F7` und feine Trennlinien gliedern die Arbeitsfläche. Primäre Aktionen verwenden `#05583B` mit weißer Schrift. Die Darstellung **Dunkel** kombiniert dieselbe Navigation mit anthrazitfarbenen Arbeitsflächen und hellen Hauptaktionen. Red Hat Text in drei Schriftstärken gliedert die Oberfläche. Source Code Pro kennzeichnet technische Adressen und Terminalausgaben.

Die Startseite, die Serverübersicht und die Einstellungen richten nebeneinanderliegende Karten am längeren Inhalt aus. In schmalen Fenstern stehen die Karten untereinander und nutzen jeweils nur die nötige Höhe. Die Suche, die Befehlsübersicht und die Einstellungen zeigen Tastenkürzel in derselben Form. Die Startseite bietet bei leerem Bestand den Import und den Teamzugang an. Bei vorhandenem Bestand führen die Werkzeugkarten direkt zu SSH-Schlüsseln, Servervorlagen und Arbeitsbereichen.

Im Serverkopf steht die nächste Verbindungsaktion als gefüllte Schaltfläche. Ein Klick auf die Adresse kopiert sie. Die Übersicht zeigt bis zu drei gespeicherte Zugänge. Ein Klick öffnet den gewählten Eintrag und setzt die Such- und Typfilter zurück. Die Sammlungstabelle hebt offene Sitzungen mit Protokollnamen und Farbpunkt hervor. Im Tresor erscheinen die weiteren Aktionen beim ausgewählten Eintrag. Auf kleinen Flächen wechseln die Serverbereiche von einer Reiterleiste zu einem Auswahlmenü.

Beim Entsperren erhält das Passphrasenfeld den Tastaturfokus. Die Wiederherstellung ist direkt unter der Hauptaktion erreichbar. Das Farbschema lässt sich bereits hier ändern. Die lokal eingebettete [Serverillustration](../assets/workspace-lock.png) steht neben dem Formular, sofern die Fensterproportionen genügend Platz bieten. Das Motiv erscheint auch im Kopf der Startseite und bei der Einrichtung des ersten Servers.

Die Startseite zeigt bis zu fünf aktive Server mit ihren Adressen, zuerst die Favoriten. Daneben stehen bis zu drei offene Termine mit Datum und Fälligkeitsstatus. Die Titelzeile zählt alle aktiven Server und offenen Termine. In schmalen Arbeitsflächen folgen die Termine unter der Serverliste. Ein Termin führt direkt zur Wartung des Servers. In der Terminübersicht lassen sich offene, fällige und erledigte Aufgaben filtern. Der App-Name führt zurück zur Startseite.

Die Einstellungsseiten folgen derselben Gliederung wie die Serverübersicht. Auf breiten Flächen stehen ergänzende Angaben wie Tastenkürzel und Sicherungsplan neben den Bedienelementen. Auf schmalen Flächen folgen sie darunter. Dialoge verwenden einen gemeinsamen Rahmen, einen Titel und eine Aktionszeile. Änderbare Felder sind nach Aufgabe gruppiert. Fingerprints, Ausgaben und angeforderte Änderungen haben eine eigene Lesefläche.

## Ursprüngliche Gestaltungsentscheidung

An Fluent 2 orientierte native Oberfläche: neutrale, gestufte Arbeitsflächen, gezielte blaue Akzente, erkennbare Auswahl, klare Befehlsleiste und nachvollziehbare Zustände. Red Hat Text bleibt die lokal mitgelieferte Oberflächenschrift, Source Code Pro die Terminal-/Codeschrift. Es werden keine Microsoft-Schriften vorausgesetzt. Native Fensterdekoration und betriebssystemspezifische Dialoge bleiben erhalten.

Farben: helle Arbeitsfläche `#FAFAFA`, Navigation `#F5F5F5`, erhöhte Fläche `#FFFFFF`, Text `#242424`, Akzent `#0F6CBD`; dunkel `#1F1F1F`, `#202020`, `#292929`, Text `#F5F5F5`, Akzenttext `#479EF5`. Statusfarben stehen ausschließlich für benannte Zustände. Abstände folgen einem 4-/8-Pixel-Raster, Steuerelemente haben 4 px Rundung, Dialoge 8 px. Hierarchie entsteht durch Fläche, Abstand und Schriftgewicht.

```text
App-Leiste: Navigation | aktueller Ort | Befehle | Import
Serververzeichnis      Arbeitsfläche des gewählten Servers
Suche und Filter       Name, Adresse, Zustand, Hauptaktion
Gruppierte Server      Übersicht / Verbindungen / Zugänge / Schlüssel / Dokumentation
Globale Werkzeuge      Zugehörige Inhalte und konkrete nächste Schritte
Status und laufende Sitzungen
```

Prüfung gegen das Briefing: keine dekorativen Kennzahlen oder flächendeckenden Kacheln; zentrale Arbeitsfläche für echte Administration. Fluent dient als Gestaltungs- und Interaktionssystem, kein Web- oder Windows-Zwang. Ein primärer Befehl pro Kontext; seltenere Befehle in Überlaufmenüs. Suche ersetzt keine verständliche Navigation.

Grundlagen: [Prinzipien](https://fluent2.microsoft.design/design-principles), [Farben](https://fluent2.microsoft.design/color), [Typografie](https://fluent2.microsoft.design/typography), [Navigation](https://fluent2.microsoft.design/components/web/react/core/nav/usage), [Schaltflächen](https://fluent2.microsoft.design/components/web/react/core/button/usage).

## Vollständiger Arbeitsumfang und Nachweise

Die folgenden Implementierungs- und Prüfpunkte sind im vereinbarten lokalen Umfang belegt; zurückgestellte Abnahmen werden gesondert genannt.

- [x] Gemeinsame Fluent-Tokens und wiederverwendbare Komponenten; alle Server-, Tresor-, Formular-, Einstellungs-, Sperr- und Fehleransichten konsistent.
- [x] Personalisierung: System/Hell/Dunkel, Dichte und reduzierte Bewegung; dauerhafte, geheimnisfreie Einstellungen und Übernahme bisheriger Präferenzen.
- [x] Befehlsübersicht mit Suche, Tastaturbedienung, direkter Server-/Bereichsnavigation und sicheren kontextbezogenen Aktionen.
- [x] Vollständige Bedienwege für Server-/Sammlungsverwaltung, Suche/Filter, Dokumentation/Anhänge, Termine, Schlüssel und Zugänge einschließlich leerer, beschäftigter und fehlerhafter Zustände.
- [x] Erweiterte Verbindungs-/Verwaltungsabläufe: gut sichtbare Voraussetzungen und Sitzungszustände, Profilpflege, SSH/VNC/Gateway, Wiederverbindung und nachvollziehbarer Abbau; echte Shell/vim/htop-Prüfung bleibt erforderlich.
- [x] Zusammenarbeit und gemeinsame Bestände: explizite Arbeitsbereichsauswahl, Benutzer/Rollen/Rechte, Einladungen und Entzug, gemeinsamer Änderungsstand, Konflikterkennung und Prüfung gleichzeitiger Änderungen. Ein Dateiexport ersetzt keinen gemeinsamen Bestand. Lokale Einzeltresore müssen ohne Teamdienst weiter funktionieren. Zugangsdaten dürfen nicht in normale Ansichts- oder MCP-Daten gelangen.
- [x] Tastatur, Fokus, Kontrast, kleine Fenster, lange Inhalte sowie helle/dunkle Darstellung tatsächlich prüfen; bestehende native Tests und Migration dürfen nicht regressieren.
- [x] Öffentliche Linux-/Windows-Fluent-Vorschauen auf stickelbroeck.com mit Archiven, Prüfsummen, Prüfberichten und aktuellen Bildern; tatsächlicher Browserdownload verifiziert. Die endgültige App-Veröffentlichung folgt dem noch offenen Gesamtumfang.
- [x] Versions- und Updatekennung des nativen Backends vereinheitlichen; Vorschau- und stabile Updatekanäle passend zum veröffentlichten Paket prüfen.
- [x] Nutzbare lokale Pakete, aktualisierte Bedien-/Prüfdokumentation und nachvollziehbare verbleibende Plattformgrenzen. Die aktuelle Mac-Abnahme ist auf Nutzerwunsch zurückgestellt und wird nicht aus alten Ergebnissen abgeleitet.

- [ ] Zurückgestellt: aktuelle macOS-Pakete beider Architekturen, vollständige handbediente Tastatur-/Bedienhilfenabnahme und Herausgebersignaturen.

## Ausgangsbasis

Quellstand `76ad499`: native Serverarbeitsfläche, Schlüssel-/Passworttresor, vt100-Terminal, direkte/getunnelte VNC-Verbindungen und verschlüsselte Migration/Sicherungen vorhanden. 14 Frontendprüfungen und zusätzliche aktuelle Linux-/Windows-Ansichten belegt in `VALIDATION.md`. Der gemeinsame Bestand existiert noch nicht; `Workspace` schützt den Einzeltresor absichtlich mit exklusiver Dateisperre.

## Nachgewiesener Zwischenstand

Produktcode `afb3f8c`: gemeinsame Gestaltung und Komponenten, persönliche Darstellung und Befehlsübersicht implementiert; 19 Frontendprüfungen, 18 Linux-Ansichten, Befehls- und Passphrasen-Ereignisabläufe sowie echte SSH-/VNC-/Restore-Szenarien erfolgreich. Die getrennte Linux-Vorschau ist unter `native/output/fluent-preview/` erzeugt. Die oben genannten vollständigen Abnahmepunkte bleiben bis zur jeweiligen Funktions- und Plattformprüfung offen. Details: `VALIDATION.md`.

Nächste Arbeit: weitere Verwaltungs-/Verbindungsbedienung, abschließende Abnahme und Pakete. Koordinationsdienst, HTTP-Client, age-Helfer, [native Backend-Anbindung und Team-Oberfläche](team/README.md) sind mit echten HTTP-/TLS- und Mehrclientprüfungen vorhanden. Verschlüsselte lokale Profile/Caches, dauerhafte Entwürfe, Formularbasis, feldweiser Konfliktvergleich und Sicherungsintegration sind implementiert. Zwei tatsächliche Linux-Frontends prüfen die sichtbaren Bedienwege einschließlich paralleler Formularbearbeitung, Clipboard-Fristen, echter SSH-/VNC-Verbindungen, Kontextwechsel und Entzug. Vollständige abschließende Bedien-/Plattformabnahme und neue veröffentlichungsfähige Pakete bleiben offen. Die [Team-Architektur](TEAM-ARCHITECTURE-2026.md) hält den Stand fest.

Die öffentliche Downloadbereitstellung ist im [Distributionsverfahren](distribution/README.md) und im Prüfbericht dokumentiert. Die Teamfunktion ist seit der Linux-Vorschau vom 1. November auch im öffentlich angebotenen Paket enthalten; der optionale Teamdienst wird separat angeboten. Diese Bereitstellung wird nicht als Fertigstellung des Gesamtziels gewertet. Die native Updateprüfung und der Arbeitsbereichsstatus beziehen ihre Versionskennung inzwischen gemeinsam aus der Backend-Assembly; der stabile native Update-Feed bleibt unverändert.

## Bediengestaltung gemeinsamer Bestände

Die vorhandenen Fluent-Flächen bleiben: `#FAFAFA`, `#F5F5F5`, `#FFFFFF`, Text `#242424`, Akzent `#0F6CBD` und die bereits geprüften dunklen Entsprechungen. Red Hat Text führt durch Oberfläche und Rollen; Source Code Pro kennzeichnet Empfangsschlüssel und technische Vergleichswerte. Keine zusätzliche Akzentfarbe, dekorativen Kennzahlen oder gleichförmigen Karten.

```text
App-Leiste                 Aktueller Bereich und Befehle
Arbeitsbereichsauswahl     Verbindungszustand, Rolle, Verwalten
Serverliste                Arbeitsbereiche
                           Lokaler Bestand und vorbereitete/gemeinsame Zugänge
                           Gewählter Bereich: Mitglieder und Einladungen
                           Unbestätigt: Prüfen oder Änderungen vergleichen
```

Listen und Aktionen sind links ausgerichtet. Der Vergleich stellt vorherigen, eigenen und gemeinsamen Wert nebeneinander dar, bei kleinen Fenstern untereinander. Widersprüche verlangen eine ausdrückliche Auswahl; Geheimnisse bleiben verborgen. Einladungen erklären den Lesezugriff auf sämtliche Geheimnisse und privaten Schlüssel vor dem Erstellen. Der Wechsel des Arbeitsbereichs schließt Sitzungen und bereinigt Clipboard/Geheimnisanzeigen; Bearbeitungsformulare erhalten ihre ursprüngliche Basis vor der ersten Eingabe. Diese Entscheidungen sind auf Serververwaltung und gemeinsames Arbeiten bezogen und erweitern die vorhandene native Gestaltung.

Windows ergänzt seit Produktcode `28757a8` die öffentliche Linux-Vorschau: tatsächliche Windows-11-VM, 20 Frontend- und 63 Backend-/Arbeitsbereichsprüfungen, 26 Ansichten, zwei Tastaturabläufe, zwei Teamfrontends sowie echte SSH-/VNC-/Restore-Szenarien. Der gefundene stdio-Codepagefehler ist mit UTF-8 korrigiert. Die vollständige Bedienabnahme bleibt offen; Details und Grenzen stehen im Prüfbericht.

## Große Konfliktvergleiche

Die vorhandenen Fluent-Farben (`#FAFAFA`, `#F5F5F5`, `#FFFFFF`, `#242424`, `#0F6CBD`) und Schriften bleiben erhalten. Die Arbeitsfläche zeigt geänderte Einträge und Widersprüche in umschaltbaren Ansichten mit getrennten Seitensteuerungen. Vorhandene Widersprüche stehen beim Öffnen im Vordergrund. Eigene Entscheidungen bleiben beim Blättern erhalten; ein neuer gemeinsamer Stand verlangt einen neuen Vergleich. Große Werte zeigen eine ausdrücklich benannte Vorschau und lassen sich vollständig in einer eigenen Leseansicht durchblättern. Vorher, eigener Entwurf und gemeinsamer Stand bleiben gleichrangig und links ausgerichtet.

Der Schwerpunkt ist die überprüfbare Änderung, nicht eine technische Datenmenge oder zusätzliche Karten. Die Auswahl wird erst nach ausdrücklichem Übernehmen angewandt; auch sehr viele Entscheidungen dürfen die Übertragungsgrenze nicht überschreiten. Geheimnisse bleiben in Vorschau und Vollansicht verborgen. Das erweitert den vorhandenen Vergleich und erhält seine bisherige Anordnung in kleinen und großen Fenstern.

Red Hat Text und Source Code Pro bleiben die primären Schriften. Eingebettete OFL-Ersatzschriften ergänzen CJK, Hangul und monochrome Emoji unabhängig von installierten Systemschriften. Herkunft, Bearbeitung und Prüfsummen stehen in `assets/fonts/UNICODE-FALLBACKS.json`; beide Lizenztexte liegen auch in den Paketen. Vergleichsspalten verwenden linksbündigen Text, um gedehnten Blocksatz bei langen Dokumenten zu vermeiden.

## Automatisches Farbschema unter Linux

Die bestehenden hellen und dunklen Fluent-Tokens und beide primären Schriften bleiben unverändert. Die Auswahl System/Hell/Dunkel bleibt bei den Anzeigeeinstellungen; keine zusätzliche Navigation oder technische Statuskarte. System folgt unter Linux dem standardisierten Desktop-Portal, Hell und Dunkel haben Vorrang. Ein Wechsel betrifft ausschließlich die Gestaltung; Auswahl, Formularinhalt, Dichte, Bewegungspräferenz und Sitzungen bleiben erhalten. Ein fehlendes Portal darf Start und manuelle Auswahl nicht verzögern; ein später wieder verfügbarer Dienst wird erneut berücksichtigt. Diese Erweiterung vervollständigt die bestehende Gerätepräferenz und führt kein neues Gestaltungsmuster ein.

## Formulare mit zusätzlichen Angaben

Die bestehenden Fluent-Farben und Schriften bleiben erhalten. Basisfelder stehen zuerst; der Schalter für weitere Angaben folgt unmittelbar vor den zugehörigen Zusatzfeldern. Sein Ort und seine Kennung bleiben beim Öffnen und Schließen stabil. Tab führt vom Schalter in die eingeblendeten Felder, anschließend zum übrigen Formular. Bei kleinen Fenstern bleibt die vertikale Formularrolle zuständig. Diese Anordnung verbessert den vorhandenen Server- und Zugangsablauf, ohne weitere Navigation oder Flächen einzuführen.

Ein neu fokussiertes Steuerelement wird mit Abstand für seine Beschriftung in den sichtbaren Ausschnitt gerollt. Neue Formulare besitzen einen eigenen Scrollzustand; beim Blättern innerhalb desselben Formulars bleibt er erhalten. Tastaturnavigation darf Eingaben nicht in vollständig verdeckten Feldern belassen.

## Produkt-Icon und App-Info

Das native Produktzeichen zeigt drei grüne Registerelemente mit zwei abstrahierten Servereinschüben. Tannengrün `#06462D`, Smaragdgrün `#058452`, Mintgrün `#52DB95` und Lichtkanten in `#DDFFF0` greifen die Farben der Serverillustration auf. Die Größen 16–32 Pixel verwenden eine vereinfachte, kräftigere Zeichnung; größere Varianten behalten die zurückhaltende räumliche Staffelung. SVG-Master, Exporte und Vorschautafel liegen unter [`assets/app-icon/`](../assets/app-icon/README.md).

Fenster, Linux-Launcher, Windows-EXE und macOS-Bundle verwenden das Produktzeichen. Das unveränderte Stickelbroeck-Labs-Logo kennzeichnet den Herausgeber im Bereich **App-Info** unten in den Einstellungen. Seine dunkelblaue Logofläche erhält den weißen Bestandteil auch im hellen Farbschema. App-Name und tatsächlich kompilierte Version stehen davor; die Website ist ein per Tastatur erreichbarer Link. Logo und Icon sind lokal eingebunden.

## Automatisches Farbschema unter Windows

Dieselben Fluent-Tokens und die vorhandene Auswahl System/Hell/Dunkel bleiben erhalten. System liest die tatsächliche App-Farbvorgabe über die dokumentierte Windows-UISettings-Schnittstelle; die Vordergrundhelligkeit bestimmt die passende Fläche. Die Abfrage erfolgt außerhalb des UI-Threads und beendet sich beim Schließen. Persönliche Vorgaben haben weiterhin Vorrang; Entwürfe und Sitzungen bleiben erhalten. Grundlage: [Microsofts Win32-Empfehlung](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-windows-themes).

Die vorhandene Serverliste führt eine neue Auswahl oder geänderte Fensterhöhe so lange nach, bis die gewählte Zeile tatsächlich sichtbar ist. Ein früher Layoutdurchlauf darf die Nachführung nicht verbrauchen, bevor die Liste ihren Inhalt kennt. Bewusstes Scrollen oder Ziehen in der Liste beendet die Nachführung; die Liste darf dabei nicht zurückspringen. Gestaltung und Reihenfolge bleiben unverändert.
