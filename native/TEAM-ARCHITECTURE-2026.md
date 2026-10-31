# Gemeinsame Bestände: Entwurf für die nächste Ausbaustufe

Status: Koordinationsdienst, HTTP-Client und age-Helfer sind als Entwicklungsgrundlage implementiert und auf Linux geprüft. Die Anbindung an den nativen Tresor und die Oberfläche ist noch offen; die veröffentlichte Fluent-Vorschau enthält keine Teamfunktion. Protokoll, Rechte, Grenzen und reproduzierbare Tests: [Team-Grundlage](team/README.md).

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

Die vorhandene age-Bibliothek verschlüsselt im neuen Pipe-Helfer an mehrere öffentliche X25519-Empfänger. Einladen und Entziehen ändern Mitgliedschaft und verschlüsselten Bestand in derselben Dienstrevision. Die Rollen werden serverseitig durchgesetzt; alle Mitglieder erhalten Lesezugriff auf den vollständigen freigegebenen Tresor einschließlich Geheimnissen und privatem Schlüsselmaterial. Die spätere Oberfläche muss dies vor einer Freigabe erklären. Der Dienst bleibt für Mitgliedschaft und Berechtigungen vertrauenswürdig. Es wird kein eigenes Verschlüsselungsverfahren entworfen.

## Nächster Integrationsschritt

Der gemeinsame Dateninhalt braucht eine explizite Projektion der vorhandenen Server, Schlüssel, Zugänge, Vorlagen und Anhänge. Persönliche Einstellungen, Sicherungspassphrasen/-pfade, SSH-Hostbestätigungen und lokale Auditdaten dürfen nicht mit übertragen werden. Teamtoken und private age-Identität gehören ausschließlich in den verschlüsselten lokalen Cache, nicht in normale Ansichten, MCP-Daten oder exportierte Komplettsicherungen. Eine wiederhergestellte Sicherung ist zunächst ein lokaler Bestand und meldet sich nicht automatisch wieder beim Dienst an.

Gemeinsame Änderungen müssen vor dem lokalen Commit per Dienstrevision bestätigt werden. Bei unklarer Netzwerkantwort bleiben Vorgangskennung und Entwurf erhalten; bei 412 erhält die Oberfläche einen Vergleich statt einer stillen Überschreibung. Jede Formularbearbeitung ist an ihren Ausgangsstand zu binden. Hintergrundaktualisierungen dürfen offene Formulare nicht unbemerkt umbasieren. Sperren muss laufende Netzwerk-/Verschlüsselungsarbeit abbrechen können, bevor es auf die lokale Arbeitsbereichssperre wartet. Die bisherige exklusive Dateisperre darf nicht entfernt werden.

## Erforderliche Abnahme

Zwei getrennte Clients und echte Loopback-/TLS-Anfragen: gemeinsamer Lese-/Schreibstand; korrektes Verhalten gleichzeitiger Änderungen; alle Rollen; Einladen, Ablauf, Wiederverwendung und Widerruf; Abbruch während Schreiben/Sperren; Datenerhalt nach Neustart; Sicherung und Wiederherstellung einschließlich Zuordnungen; Trennung von Geheimnissen und normalen Ansichts-/MCP-Daten. Danach die vollständige native Bedienung beider Clients prüfen.
