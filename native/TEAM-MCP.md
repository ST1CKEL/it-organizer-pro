# Teamgruppen und MCP-Freigaben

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

Unter **Einstellungen → Sicherungen → Sicherungsplan bearbeiten** wählst du pro Bestand Verzeichnis, Intervall und Aufbewahrung. Die App sichert den lokalen und den gerade geöffneten gemeinsamen Bestand, solange sie entsperrt ist. Für alle neuen Komplettsicherungen benötigst du die Master-Passphrase dieses Geräts vom Sicherungszeitpunkt. Eine portable Sicherung wird als lokaler Bestand wiederhergestellt. Teammitgliedschaft, Gerätebindung und Sicherungspläne bleiben auf dem Ursprungsgerät.

## Einem KI-Client Aktionen erlauben

Wähle unter **KI-Freigaben** die gewünschte Aktion, den Clientnamen und eine Laufzeit von 1 bis 60 Minuten. Übernimm die angezeigte MCP-Konfiguration in den Client und behandle die Profildatei vertraulich. Für Sitzungen öffnest du die Freigaben direkt am Server. Die App muss geöffnet und entsperrt sein. Eine ausdrücklich offline geöffnete Teamkopie lässt keine MCP-Freigabe zu.

| Freigabe | Was der Client anfragen kann | Was der Client erfährt |
| --- | --- | --- |
| SSH-, VNC- oder RDP-Sitzung | `open_connection` startet nach deiner Bestätigung den lokalen Tab für das ausgewählte Ziel. Für RDP ist das integrierte Modul erforderlich. | Ob du den Start bestätigt hast. Den Verbindungsstatus siehst du im Tab. |
| Passwortmanager | `vault_open` wählt den Eintrag in der App aus. `vault_save` legt ihn an oder bearbeitet ihn. Du bestätigst jeden Vorgang. | Bestätigung oder Speicherstatus, bei Neuanlage zusätzlich eine zufällig erzeugte ID. |
| Bestandsverwaltung | `catalog_preview_import` bereitet Änderungen an Servern, öffentlichen Schlüsseln oder Notizen vor. `catalog_apply_import` zeigt dir die Vorschau zur Bestätigung. | Befristete Vorschau-ID und Speicherstatus. |
| Separate SSH-Befehle | Je nach Umfang feste Diagnose, Git-Status oder ein von dir einzeln bestätigter Befehl. | Erfolgsstatus ohne Ausgabe des Zielservers. |

**Gespeicherte Einträge bleiben in der App.** Die bisherigen Lesewerkzeuge sind abgeschaltet. Mit **ID für MCP kopieren** kannst du eine einzelne Kennung für eine Bearbeitung weitergeben. Prüfe, ob eine importierte Kennung selbst sensible Angaben enthält. Verbindungsziele und private Schlüsselzuordnungen änderst du in der App.

Für ein neues Passwort übergibst du an `vault_save` etwa `{"name":"Neuer Zugang","generate":true}`. Der Organizer erzeugt das Passwort lokal. Für eine Änderung gibst du `credentialId` und die zu ändernden Felder an. Bei einer Umbenennung bleiben Geheimnis und Zuordnungen erhalten. Wenn du dem Client ein Passwort als `secret` gibst, kennt er diesen Wert bereits.

Unter **KI-Freigaben** siehst du aktive Rechte und das Zugriffsprotokoll. **Widerrufen**, Sperren, Ablauf und Arbeitsbereichswechsel beenden die Freigabe. Bereits genehmigte lokale Aktionen bleiben unter deiner Kontrolle. Prüfe vorgeschlagene SSH-Befehle besonders sorgfältig. Sie können mit den Rechten des Zielkontos Daten ändern oder versenden.
