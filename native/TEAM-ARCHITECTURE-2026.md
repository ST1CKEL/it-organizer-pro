# Gemeinsame Bestände: Architektur und Abnahmestand

Status: Koordinationsdienst, HTTP-Client, age-Helfer, Backend-Anbindung und native Bedienoberfläche sind implementiert. Zwei tatsächliche Linux-Frontends bestehen den gemeinsamen Arbeitsablauf einschließlich Konflikt, echten Sitzungen, Clipboard und Entzug. Die öffentliche Linux-Entwicklungsvorschau vom 1. November enthält diese Funktionen; der Teamdienst wird als separates Paket angeboten. Die vollständige Plattformfreigabe bleibt offen. Protokoll, Rechte, Grenzen und reproduzierbare Tests: [Team-Grundlage](team/README.md).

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

Die vorhandene age-Bibliothek verschlüsselt im neuen Pipe-Helfer an mehrere öffentliche X25519-Empfänger. Einladen und Entziehen ändern Mitgliedschaft und verschlüsselten Bestand in derselben Dienstrevision. Die Rollen werden serverseitig durchgesetzt; alle Mitglieder erhalten Lesezugriff auf den vollständigen freigegebenen Tresor einschließlich Geheimnissen und privatem Schlüsselmaterial. Die Oberfläche erklärt dies vor einer Freigabe. Der Dienst bleibt für Mitgliedschaft und Berechtigungen vertrauenswürdig. Es wird kein eigenes Verschlüsselungsverfahren entworfen.

## Native Integration und offene Abnahme

Die explizite gemeinsame Datenprojektion, private lokale Profile, getrennte verschlüsselte Caches/Entwürfe und Sicherung als lokaler Bestand sind im Backend implementiert. Persönliche Einstellungen, Sicherungspassphrasen/-pfade, SSH-Hostbestätigungen und lokale Auditdaten werden nicht mit übertragen. Teamtoken und private age-Identität fehlen in normalen Ansichten, MCP-Daten und exportierten Komplettsicherungen.

Die native UI bietet Arbeitsbereichsauswahl, Rollen, Mitglieder und Einladungen sowie sichtbare Wiederholung und Konfliktbehandlung. Sie sichert den Bearbeitungskontext per `team-edit-begin` vor der ersten Eingabe. Die ursprüngliche Formularbasis bleibt bei Hintergrundaktualisierungen erhalten; Geheimnisse fehlen im Vergleich. Die Einladung erklärt den Zugriff auf den vollständigen Tresor und die Bedeutung der Rolle Lesen. Clipboard-Fristen, Tastaturbedienung der zentralen Aktionen, kleine Fenster, Kontextwechsel und Entzug sind auf Linux mit tatsächlichen Frontends geprüft. Der Backendpfad mit Abbruch vor der lokalen Sperre, dauerhaftem Entwurf und erneutem Bestätigen verspäteter Commits ist separat nachgewiesen. Weitere Plattformen und die vollständige Bedienabnahme bleiben zu prüfen; die selbstständigen Linux-Vorschaupakete bestehen die Laufzeit- und Mehrclientprüfungen.

Der Vergleich besitzt eine flüchtige Kennung, gebunden an Entwurf, Arbeitsbereich, Sperrgeneration und Dienstrevision. `team-comparison-page` liefert höchstens 24 Einträge und 16 Widersprüche mit gekennzeichneten Vorschauen; `team-comparison-value` liest ausschließlich bereits redigierte Vergleichswerte in Abschnitten von höchstens 8192 UTF-16-Einheiten mit erhaltenen Surrogatpaaren. Die Oberfläche sendet Entscheidungen in Paketen zu 100 über `team-comparison-choices`. Erst bestätigtes `team-resolve` berechnet die Zusammenführung erneut aus den vollständigen Daten und prüft die Dienstrevision. Vorschauen werden niemals als Nutzdaten gespeichert. Sperren, Kontextwechsel, bekannter Entzug und abgeschlossene Übernahme verwerfen die Kennung. Die Methoden sind interne native RPCs und erweitern keine MCP-Freigabe.

## Erforderliche Abnahme

Zwei getrennte Clients und echte Loopback-/TLS-Anfragen: gemeinsamer Lese-/Schreibstand; korrektes Verhalten gleichzeitiger Änderungen; alle Rollen; Einladen, Ablauf, Wiederverwendung und Widerruf; Abbruch während Schreiben/Sperren; Datenerhalt nach Neustart; Sicherung und Wiederherstellung einschließlich Zuordnungen; Trennung von Geheimnissen und normalen Ansichts-/MCP-Daten. Danach die vollständige native Bedienung beider Clients prüfen.
