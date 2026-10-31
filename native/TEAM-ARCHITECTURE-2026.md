# Gemeinsame Bestände: Entwurf für die nächste Ausbaustufe

Status: noch nicht implementiert. Dieser Entwurf beschreibt den weiter offenen Teil des bestätigten Gesamtumfangs; die Fluent-Vorschau enthält noch keine Teamfunktion.

## Verbindliche Eigenschaften

- Lokale Einzeltresore funktionieren weiterhin ohne Dienst oder Benutzerkonto. Gemeinsame Bestände sind ausdrücklich gewählte Arbeitsbereiche.
- Ein selbst betreibbarer Koordinationsdienst verwaltet Mitglieder und versionierte verschlüsselte Bestände. Gleichzeitige Clients bearbeiten denselben Bestand; ein exportiertes Dateipaket erfüllt dies nicht.
- Rollen: Administration verwaltet Mitglieder und Daten; Bearbeitung ändert Bestandsdaten; Lesen hat keinen Schreibzugriff. Welche Geheimnisse eine Rolle lesen beziehungsweise für Verbindungen verwenden darf, muss die Rechteprüfung ausdrücklich abbilden und die Oberfläche vor einer Freigabe erklären.
- Einladungen sind begrenzt gültig und einmal verwendbar. Entzug verhindert weitere Zugriffe. Änderungen der Mitgliedschaft, Zugangsdaten und Schlüsselverteilung müssen gemeinsam geprüft werden. Bereits übermittelte Daten können technisch nicht zurückgerufen werden.
- Neue Änderungen verlangen den zuvor gelesenen Versionsstand. Veraltete Änderungen werden zurückgewiesen und bleiben als bearbeitbarer Entwurf beim Client erhalten. Eine sichtbare Vergleichsansicht ersetzt einen stillen letzten Schreibzugriff. HTTP-Transport: starke ETags und `If-Match` gemäß [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html#name-if-match).
- Außerhalb von Loopback ausschließlich TLS mit normaler Zertifikatsprüfung. Kein automatischer Zertifikats-Bypass. Zugriffstoken erscheinen nicht in URLs, normalen Snapshots, MCP-Daten oder Protokollen.
- Berechtigungen werden im Dienst und im Backend durchgesetzt. Ausgeblendete Schaltflächen allein sind keine Rechteprüfung. Die bestehenden MCP-Werkzeuge erhalten dadurch keine zusätzlichen Rechte.
- Fehler, Netzunterbrechung und Widerruf dürfen keine stillen lokalen Ersatzbestände, verlorenen Änderungen oder weiterverwendbaren Freigaben erzeugen. Sperren/Arbeitsbereichswechsel beendet die zugehörigen Sitzungen.

## Ausgangspunkte im bestehenden Code

`Workspace.Change` arbeitet bereits auf einer geprüften Kopie und speichert atomar. Das bleibt die Grundlage des lokalen Commits. Die exklusive lokale Dateisperre bleibt erhalten; gemeinsame Nutzung entsteht durch das Koordinationsprotokoll, nicht durch das Entfernen dieser Sperre.

`Workspace.Snapshot` trennt normale Ansichten von privatem Schlüsselmaterial und Geheimnissen. Diese Trennung muss auch für Mitgliedschaften, Zugriffstoken, lokale Schlüssel und gemeinsame Sicherungen gelten. Teamanmeldung und SSH-Hostbestätigung sind unterschiedliche Vertrauensentscheidungen.

Die vorhandene age-Bibliothek ist als Grundlage für eine Verschlüsselung an mehrere Mitglieder zu prüfen. Schlüsselverteilung, Mitgliedsidentitäten, Widerruf und Wiederherstellung müssen vor der Clientintegration konkret implementiert und getestet werden. Es wird kein eigenes Verschlüsselungsverfahren entworfen.

## Erforderliche Abnahme

Zwei getrennte Clients und echte Loopback-/TLS-Anfragen: gemeinsamer Lese-/Schreibstand; korrektes Verhalten gleichzeitiger Änderungen; alle Rollen; Einladen, Ablauf, Wiederverwendung und Widerruf; Abbruch während Schreiben/Sperren; Datenerhalt nach Neustart; Sicherung und Wiederherstellung einschließlich Zuordnungen; Trennung von Geheimnissen und normalen Ansichts-/MCP-Daten. Danach die vollständige native Bedienung beider Clients prüfen.
