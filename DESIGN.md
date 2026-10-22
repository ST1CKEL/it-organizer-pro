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
