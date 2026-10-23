# Einstieg und Darstellung 0.6.0

Neue Arbeitsbereiche werden mit einem leeren Katalog angelegt. Die Demo-Auswahl und die Beispieldaten-Fabrik wurden aus der ausgelieferten Oberfläche entfernt. Testdaten liegen ausschließlich in Test-Fixtures und werden im isolierten Desktop-Test ausdrücklich geladen. Bereits gespeicherte Kataloge werden beibehalten; eine Ersteinrichtung mit vorhandenen Daten weist auf die Übernahme hin.

Hell und Dunkel stehen vor und nach dem Entsperren bereit. Ohne manuelle Auswahl folgt die Darstellung dem Betriebssystem. Ausschließlich die Darstellungspräferenz wird lokal im Webview gespeichert; Nutzdaten bleiben im verschlüsselten Arbeitsbereich.

Die leere Ansicht führt zum ersten Server. Neue Server benötigen zunächst nur Name und Adresse. Zusätzliche Serverangaben, weitere Serverbereiche und globale Werkzeuge werden bei Bedarf aufgeklappt. Die Übersicht stellt Zugang und Zuordnungen in den Vordergrund; Verwaltung und Export finden sich unter „Mehr“.

## Prüfung unter Linux

- 50 JavaScript-Tests erfolgreich, einschließlich Darstellung mit und ohne verfügbaren Einstellungsspeicher.
- 45 Rust-Tests erfolgreich.
- 33 Desktop-Prüfungen in einem temporären Arbeitsbereich erfolgreich: Sperrbildschirm ohne Demo-Auswahl, Katalog ohne Server und Schlüssel, unverändert leer nach erneutem Entsperren, Moduswechsel sowie Anlegen des ersten Servers ausschließlich mit Name und Adresse.
- Bestehende Abläufe für Schlüssel, Zugangstresor, Git, Serverexport, Komplettsicherung, Wiederherstellung und KI-Freigaben weiterhin erfolgreich.
- Screenshots der Einrichtung, leeren Ansichten, Serverübersicht und des neuen Serverdialogs geprüft. Die Tastaturnavigation berücksichtigt eingeklappte Bereiche.

Prüfberichte und Screenshots liegen lokal unter `output/security-review/0.6.0/`. Die echte Datenablage wurde für diese Tests weder gelesen noch verändert. Die Änderungen wurden noch nicht als Website-Update veröffentlicht. Windows-/macOS-Pakete enthalten weiterhin den zuvor gebauten Vorschau-Stand; die Konfiguration für einen nächsten Build ist auf 0.6.0-beta.1 angehoben.
