# Stickelbroeck Labs CI

Grundlage für die Aufteilung ist die vom Nutzer bereitgestellte dunkle Designvorlage. Logo, Schriften und CI-Farben stammen von https://stickelbroeck.com/ und dem dort eingebundenen Stylesheet.

- Hintergrund #080B0F, Flächen #0D1117, heller Text #F5F7FA.
- Türkis #0EA5A8 für Aktionen, #22D3D6 für aktive Symbole und Hervorhebungen.
- Inter für Oberfläche und Überschriften; JetBrains Mono für technische Angaben.
- Originales Logo-Mark aus `/assets/branding/logo-mark-dark.png`.

Die Assets werden lokal mitgeliefert. Es werden beim App-Start keine Schriften oder Logos aus dem Netz geladen. Die Schriftlizenzen liegen unter `assets/fonts`.

Links steht das Serververzeichnis, rechts der Serverkopf. Die Übersicht zeigt Zugang und Serverdaten in der linken Spalte, Zuordnungen, letzte Notiz und KI-Freigaben in der rechten. Schmale Fenster ordnen die Inhalte untereinander an. Das Netzwerk im Kopf ist rein dekorativ und zeigt keinen Verbindungsstatus.

Die Toolbar bietet Suche, Einstellungen, offene Punkte und Import. Aktionen bleiben funktional; Serverdaten, Berechtigungen und Speichermodell werden durch die Gestaltung nicht geändert.

## Bedienung ab 0.4.0

Der Sperrbildschirm verwendet dieselbe CI. Beim ersten Start sind der leere Arbeitsbereich, ausdrücklich ausgewählte Demodaten und das Wiederherstellen einer Sicherung getrennte Einstiege. Eine beschädigte Installation versperrt den Wiederherstellungsweg nicht.

Einstellungen sind in Sicherheit, Sicherungen und Updates gegliedert. Der seltenere unverschlüsselte JSON-Austausch steht in einem aufklappbaren Abschnitt. Sicherheitsbeschreibungen nennen den tatsächlichen Zustand, etwa eine fehlende Überwachung von Gerätesperre oder Standby. Fehlgeschlagenes Speichern bleibt als handlungsfähige Meldung sichtbar; ein kurz eingeblendeter Hinweis genügt dafür nicht.

Die zentrale Ansicht für KI-Freigaben ergänzt die serverbezogene Ansicht. Sie zeigt Zielserver, Client, Rechte und Restzeit. Bestätigungen zeigen immer den konkreten Befehl und sein Ziel. Das Prüfen eines Hostschlüssels verlangt den ausdrücklichen Vergleich über einen unabhängigen Zugang.

Notizen haben Bearbeitung, Suche und ein ausblendbares Archiv. Anhänge erscheinen direkt an der jeweiligen Notiz. Schlüsselaktionen zeigen betroffene Server- und Git-Zuordnungen; lokale Archivierung oder Entfernung wird sprachlich von einem Widerruf auf dem Zielserver unterschieden. Öffentliche Fingerprints aus importierten oder erzeugten Schlüsseln sind schreibgeschützt.

Neue Bedienungselemente verwenden bestehende Flächen, Abstände, Schriften und Symbole. Türkis kennzeichnet Aktionen und Auswahl, Bernstein Fehler oder ausstehende Bestätigungen. Es gibt keine dekorativen Erfolgsmetriken, vorgetäuschten Verbindungszustände oder zusätzlichen Werbetexte.

## Native Desktop-Oberfläche ab Oktober 2026

Die native Ausgabe löst sich von der exakten CI: Red Hat Text für Bedienelemente, Source Code Pro für technische Ausgaben, 16 px Standardschrift, 14 px ergänzende Angaben. Dunkle Flächen verwenden Schieferblau (#18202B/#1E2835), heller Text #DAE4ED; der helle Modus #F7F9FC mit #1B2A36. Blau-Türkis kennzeichnet die Auswahl. Die Produktbezeichnung steht vor der Unternehmensmarke.

Die Serverliste bleibt eine flache, nach Sammlung gruppierte Liste. Serverbereiche liegen als Reiter im Hauptfenster; zusätzliche Bereiche werden über Weitere Bereiche geöffnet. Passwortmanager und Schlüssel sind zentral erreichbar. Lange Namen umbrechen, kleine Fenster erlauben Scrollen, die Werkzeugnavigation vermeidet verschachtelte Serverbäume. SSH und VNC sind Arbeitsbereiche innerhalb der Anwendung, keine externen Startknöpfe.

## Serverarbeitsfläche 1.1.0

Eine veränderbare, einklappbare Serverliste führt zur Arbeitsfläche des ausgewählten Servers. Adresse und Verbindungsaktionen stehen im Kopf; fünf Hauptreiter ordnen Übersicht, Verbindungen, Zugänge, Schlüssel und Dokumentation. Globale Tresoransichten sind eigenständige Arbeitsbereiche. Treffermengen und Filterzustände sind sichtbar; Daten und bestätigte Verbindungen werden sprachlich unterschieden.

Die bestehende native Farb- und Schriftgestaltung bleibt erhalten. Das Terminal verwendet einen ruhigen dunklen Hintergrund, Source Code Pro, native Zellendarstellung und die vom entfernten Programm gelieferten ANSI-Farben. Kleine Fenster klappen die Serverliste zunächst ein; Terminal und VNC nutzen die verbleibende Arbeitsfläche. Generator und Zuordnungen bleiben direkt in den betreffenden Formularen und Detailansichten.

## Nativer Ausbau 2026 in Richtung Fluent 2

Der neue Entwicklungsstand verwendet neutrale Flächen, blaue Hauptaktionen, klare Auswahlindikatoren und einheitliche Dialoge. Red Hat Text und Source Code Pro bleiben lokal eingebunden. Die Befehlsübersicht ergänzt die serverzentrierte Navigation; persönliche Darstellungseinstellungen berücksichtigen Systemfarbschema, Dichte und reduzierte Bewegung. Der vollständige Ausbau mit weiteren Verwaltungsabläufen und Zusammenarbeit wird anhand von [native/DESIGN-2026.md](native/DESIGN-2026.md) verfolgt.
