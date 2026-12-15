# Teamgruppen und KI-Leserechte

## Eine Gruppe für einen Kunden einrichten

1. Starte den [Teamdienst](team/README.md) oder verwende die HTTPS-Adresse und den Initialisierungsschlüssel eurer Administration. Wähle in der App den **lokalen Bestand**.
2. Öffne **Werkzeuge → Arbeitsbereiche → Bestände → Gruppe für Kunden oder Server anlegen**. Gib Dienstadresse, Gruppenname, deinen Namen und den Initialisierungsschlüssel ein.
3. Wähle den Kunden aus. Dafür verwendet die App die Sammlung des Servers. Der Klick ersetzt die Auswahl durch die aktiven Server dieses Kunden. Passe die Auswahl bei Bedarf an. Für eine Gruppe mit nur einem Server genügt ein einzelner Haken.
4. Name, Host, Port und Protokoll gehören zur Auswahl. Benutzername, VNC-Profil ohne Anmeldedaten, Guacamole-Link, Termine und einzelne Notizen sind optional. Prüfe mit **Inventarvorschau prüfen** insbesondere Links und Freitexte, bevor du die Gruppe erstellst. Tresoreinträge, SSH-Schlüssel, RDP-Zugangszuordnungen, Anhänge und Git-Verknüpfungen bleiben lokal.
5. Öffne die neue Gruppe. Unter **Mitglieder und Einladungen** lädst du Personen mit ihrem öffentlichen Empfangsschlüssel ein. Diese erhalten ihn in ihrer App unter **Zugang zum Beitreten vorbereiten**. Übermittelt den Einladungscode vertraulich.

**Eine Gruppe ist ein eigener verschlüsselter Arbeitsbereich.** Alle Mitglieder können seinen gesamten Inhalt entschlüsseln, auch später hinzugefügte Kennwörter und private Schlüssel. Wer nur einzelne Server sehen darf, braucht eine entsprechend kleinere Gruppe. Die Auswahl ist eine einmalige Kopie. Weitere Änderungen synchronisieren sich innerhalb der geöffneten Gruppe. Neue lokale Server gelangen nicht automatisch in die Gruppe.

| Rolle | Rechte innerhalb der Gruppe |
| --- | --- |
| Lesen | Bestand und Verlauf seit dem Beitritt ansehen |
| Bearbeiten | Zusätzlich Daten und Verbindungsprofile ändern |
| Administration | Zusätzlich Mitglieder verwalten und ältere Revisionen wiederherstellen |

Die Rechte am Zielserver und im Guacamole-Portal verwaltest du dort separat. Bereits gelesene Daten lassen sich durch einen Entzug nicht zurückholen.

## Änderungen zurücknehmen und sichern

Öffne **Arbeitsbereiche → Mitglieder und Einladungen → Verlauf laden**. Der Dienst behält bis zu zwölf vorherige Revisionen. Über **Wiederherstellen** veröffentlicht die Administration einen alten Datenbestand als neue Revision. Die App verschlüsselt ihn für die heutigen Mitglieder und gültigen Einladungen. Auch frühere Geheimnisse werden dabei erneut zugänglich. Mitgliedschaften, lokale Hostbestätigungen und Zugriffsprotokolle bleiben unverändert.

Unter **Sicherungsplan öffnen** oder **Einstellungen → Sicherungen → Sicherungsplan bearbeiten** wählst du pro Bestand Verzeichnis, Sicherungs-Passphrase, Intervall und Aufbewahrung. Die App sichert den lokalen und den gerade geöffneten gemeinsamen Bestand, solange sie entsperrt ist. Verwahre die Passphrase getrennt. Eine portable Sicherung wird als lokaler Bestand wiederhergestellt. Eine Teammitgliedschaft lässt sich damit nicht wiederherstellen.

## Einen KI-Client gezielt lesen lassen

Öffne **Werkzeuge → KI-Freigaben → Nur lesen** für einen Kunden oder beim einzelnen Server **KI-Freigaben → Leserechte für diesen Server**. Wähle Clientname, Laufzeit von 1 bis 60 Minuten und die benötigten Rechte. Übernimm die angezeigte MCP-Konfiguration in den Client. Die App muss geöffnet und entsperrt bleiben.

| Werkzeug | Freigegebene Daten |
| --- | --- |
| `server_search` | Kennung, Name, Kunde und Protokoll. Filter über `customer` und `query`. |
| `open_maintenance` | Offene Wartungen mit Fälligkeit, Überfälligkeit und Wiederholungsintervall. |
| `expiring_certificates` | Offene Termine vom Typ **Zertifikatsablauf** bis einschließlich heute plus `days` Tage, standardmäßig 30. Die App prüft die eingetragenen Termine und kontaktiert keine Zertifikatsserver. |
| `compare_servers` | Unterschiede bei Protokoll, Port, Betriebssystem, Rolle und Umgebung zweier Server über `leftId` und `rightId`. |
| `draft_documentation` | Textentwurf aus den ausgewählten Betriebsdaten. Der Client kann ihn mit diesem Recht nicht speichern. |
| `approved_logs` | Bis zu 20 lokale Zugriffsereignisse des Servers mit Zeitpunkt, Aktion und Ergebnis. Vor jeder Antwort ist eine Einzelbestätigung nötig. |

Für Dokumentation und Protokoll ist bei mehreren Servern die `serverId` erforderlich. Die Serversuche liefert die Kennungen. Listen liefern bis zu 50 Treffer pro Seite. Verwende den zurückgegebenen `nextOffset` als `offset` der nächsten Anfrage.

**Jede Antwort vor der Weitergabe prüfen** ist anfangs aktiviert. Die Vorschau zeigt die tatsächlichen Antwortdaten. Lehne vertrauliche Angaben ab. Kundennamen und Serverfelder sollten keine Geheimnisse enthalten. Notizen, Anmeldedaten, Schlüssel, Rohprotokolle und Befehlsausgaben sind von diesen Leserechten ausgeschlossen. Der Lesezugriff öffnet keine Verbindung zum Zielsystem. Die separaten Funktionen für Bestandsimport und SSH haben eigene, weitergehende Berechtigungen.

Unter **KI-Freigaben** findest du die aktiven Rechte, **Widerrufen** und das Zugriffsprotokoll. Die Freigabe erfasst nur die bei der Bestätigung ausgewählten Server. Sperren und Arbeitsbereichswechsel beenden sie.
