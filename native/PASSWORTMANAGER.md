# Passwortmanager

Öffne in der Seitenleiste **Passwortmanager**, um alle Zugänge des gewählten Arbeitsbereichs zu sehen. Bei einem Server findest du unter **Zugänge** die ihm zugeordneten Konten.

## Persönlichen oder gemeinsamen Tresor wählen

Prüfe vor dem Speichern oder Importieren den Arbeitsbereich oben im Fenster.

- **Lokaler Bestand** enthält deine persönlichen Zugänge. Ein Wechsel zu einem Team kopiert sie nicht automatisch.
- **Team-Tresor** enthält die gemeinsam verwendeten Zugänge dieses Teams. Mitglieder mit Leserechten können auch frühere Passwörter anzeigen und TOTP-Codes anfordern. Für Änderungen brauchst du Schreibrechte und eine Verbindung zum Teamdienst.
- Bei einer vollständigen Freigabe des lokalen Bestands an ein neues Team werden auch Geheimnisse, TOTP-Schlüssel und Passwortverläufe übertragen. Prüfe deshalb die Freigabe vor dem Bestätigen. Für die Weitergabe von reinen Serverdaten gibt es die Inventarauswahl.

Die Zuordnung eines Zugangskontos zu bestimmten Servern steuert, wo du es auswählen kannst. Über den Lesezugriff entscheidet die Mitgliedschaft im Tresor. Verwende getrennte Teams, wenn unterschiedliche Personenkreise Zugriff haben sollen.

## Einen Zugang anlegen oder ändern

1. Wähle **Zugang hinzufügen** und gib eine eindeutige Bezeichnung ein, etwa „Berlin · Wartung“.
2. Wähle Passwort, Token oder API-Schlüssel. Trage bei Bedarf Server und Konto ein. Für einen Dienst kannst du unter **Repository und Dienst-URL** eine Webadresse ohne Anmeldedaten oder Abfrageparameter speichern.
3. Trage das Geheimnis ein oder öffne **Passwort erzeugen**. Die Voreinstellung erzeugt 24 Zeichen. Für klassisches VNC gibt es einen Modus mit acht ASCII-Zeichen.
4. Speichere den Zugang. Änderungen im Passwortmanager wirken nur auf den Tresor. Ändere das Passwort auch beim jeweiligen Dienst.

Unter **Kopieren** kannst du das Konto oder das Geheimnis direkt übernehmen. Ein Klick auf die Bezeichnung öffnet die Details. Ein angezeigtes Passwort verschwindet nach 15 Sekunden. Die App versucht, kopierte Geheimnisse nach 30 Sekunden aus der Zwischenablage zu löschen, sofern der Inhalt noch unverändert ist. Auf dem Mac markiert die App kopierte Geheimnisse als vertraulich. Ein Zwischenablageverlauf kann trotzdem Kopien behalten, wenn er diese Markierung ignoriert.

Beim Bearbeiten lässt du das Passwortfeld leer, um den bisherigen Wert zu behalten.

## Mehrere Konten und Projektgruppen

Lege für jedes Konto einen eigenen Zugang an. Bei zwei Konten für denselben Server kannst du beispielsweise „Berlin · Wartung“ und „Berlin · Administration“ getrennt speichern.

### Einen Zugang mehreren Servern zuordnen

1. Öffne den Zugang über **Bearbeiten** und wähle bei Bedarf einen Hauptserver.
2. Öffne **Weitere Server und Projektgruppen**. Markiere einzelne Server oder wähle über **Gruppe auswählen** die derzeit aktiven Server eines Projekts.
3. Prüfe die Auswahl, bestätige die zusätzliche Zuordnung und speichere.

Es bleibt ein einzelner Zugang mit einem gemeinsamen Passwortverlauf. Eine Passwortänderung wirkt auf alle seine Zuordnungen. Später zum Projekt hinzugefügte Server erhalten den Zugang erst nach deiner Auswahl. Vorhandene Zuordnungen bleiben bei einem Projektwechsel bestehen, bis du sie entfernst. Du kannst bis zu 256 weitere Server wählen. Ein Zugang für ein bestimmtes Git-Repository bleibt diesem Server vorbehalten.

### Anmeldung auswählen

Für eine integrierte RDP-Sitzung öffnest du **Verbindungen → Mit Optionen verbinden …** und wählst unter **Serverzugang** das gewünschte Konto oder **Einmalig eingeben**. Diese Auswahl gilt für die aktuelle Verbindung. Unter **RDP-Profil bearbeiten** kannst du einen Standardzugang speichern. Windows-Konten können auch die Form `DOMÄNE\Benutzer` oder `Benutzer@Domäne` haben.

Ein RD-Gateway benötigt einen eigenen, dem Gateway zugeordneten Passwortzugang. Trenne eine bestehende Sitzung vor einem Kontowechsel. Klassisches VNC bietet die Passwortauswahl im VNC-Profil. Der Zugriff auf SSH-Schlüssel bleibt getrennt.

## Passwörter prüfen und zurückverfolgen

Die Filter über der Liste lassen sich mit der Suche und dem Serverfilter kombinieren.

| Filter | Bedeutung |
| --- | --- |
| **Schwach** | Die lokale Schätzung bewertet das Passwort als schwach oder sehr schwach. Sie berücksichtigt unter anderem Länge, Zeichenvielfalt, Wiederholungen und häufige Muster. |
| **Mehrfach verwendet** | Mindestens zwei Passworteinträge im selben Tresor enthalten exakt denselben aktuellen Wert. Ein einzelner Zugang für mehrere Server zählt nur einmal. |
| **Ablauf** | Die Erinnerung ist fällig oder das Ablaufdatum bereits überschritten. |
| **TOTP** | Für den Zugang ist ein Authenticator eingerichtet. |

Die Prüfung erfolgt lokal. Es werden keine Passwörter oder Prüfsummen an einen externen Prüfservice gesendet. Eine gute Bewertung sagt nichts über frühere Datenlecks aus.

Bei einer Passwortänderung speichert die App die letzten fünf ersetzten Passwörter im verschlüsselten Tresor. Öffne in den Details **Passwortverlauf** und wähle **Anzeigen** neben dem gewünschten Zeitpunkt. Unter **Bearbeiten → Authenticator, Ablauf und Passwortverlauf** kannst du den Verlauf beim nächsten Speichern löschen. Frühere Sicherungen und Teamrevisionen können ältere Stände enthalten.

## Ablaufdatum und Erinnerungen

Öffne im Zugangsformular **Authenticator, Ablauf und Passwortverlauf**. Trage bei **Gültig bis** ein Datum wie `2027-04-30` ein. Die Erinnerung erscheint standardmäßig 14 Tage vorher. Du kannst 0 bis 365 Tage einstellen. Bei 0 beginnt sie am Ablaufdatum.

Auf der Startseite führt **Zugänge prüfen** direkt zu den fälligen Einträgen. Die Erinnerung erscheint innerhalb der geöffneten App. Sie sperrt das Konto nicht automatisch. Aktualisiere das Datum nach der Passwortänderung oder entferne es.

## TOTP-Authenticator einrichten

1. Aktiviere beim Dienst die zeitbasierte Zwei-Faktor-Anmeldung. Lass dir den manuellen Einrichtungsschlüssel anzeigen.
2. Öffne den Zugang über **Bearbeiten → Authenticator, Ablauf und Passwortverlauf**.
3. Trage den Base32-Schlüssel oder die vollständige `otpauth://totp/`-Adresse ein. Speichere den Zugang.
4. Öffne die Details und wähle **TOTP-Code anzeigen**. Bestätige den angezeigten Code beim Dienst. Bewahre dessen Wiederherstellungscodes getrennt auf.

Der Code entsteht lokal nach [RFC 6238](https://www.rfc-editor.org/rfc/rfc6238.html). Bei einem reinen Base32-Schlüssel gelten sechs Stellen, SHA-1 und 30 Sekunden. Über eine Einrichtungsadresse sind auch SHA-256, SHA-512, sieben oder acht Stellen und Zeiträume von 10 bis 300 Sekunden möglich. Der Dialog zeigt die Restzeit. Fordere nach Ablauf einen neuen Code an. Prüfe bei abgelehnten Codes zuerst die Systemzeit.

Ein leeres Eingabefeld behält den eingerichteten Schlüssel. Um ihn zu ersetzen, trage den neuen Schlüssel ein. Über **Gespeicherten TOTP-Schlüssel entfernen** löschst du ihn beim Speichern aus dem aktuellen Eintrag. Ändere zuvor die Anmeldung beim Dienst, damit du weiterhin Zugriff hast.

**Beide Faktoren im selben Tresor** bedeuten, dass alle Personen mit Zugriff auf diesen Tresor Passwort und Einmalcode verwenden können. Falls du die Faktoren trennen möchtest, verwende einen separaten Authenticator.

## Aus KeePass, Bitwarden oder Devolutions importieren

Erstelle im jeweiligen Programm einen Klartext-Export der benötigten Zugänge. Wähle einen privaten Speicherort und entferne die Exportdatei nach erfolgreicher Prüfung. Die App liest ausschließlich die ausgewählte Datei und verändert sie nicht.

| Herkunft | Lesbare Exportformate und Felder |
| --- | --- |
| [KeePass](https://keepass.info/help/base/importexport.html) | CSV mit Titel bzw. Account, Benutzername und Passwort oder KeePass-2-XML mit aktuellen Einträgen. XML-Verläufe und der markierte Papierkorb werden ausgelassen. |
| [Bitwarden](https://bitwarden.com/help/export-your-data/) | Unverschlüsselte JSON- oder CSV-Exporte mit Logins. Unterstützte TOTP-Schlüssel werden übernommen. |
| [Devolutions Remote Desktop Manager](https://docs.devolutions.net/powershell/powershell-commands/export-rdmsession/) | CSV mit Name, Benutzername und Passwort sowie lesbare XML- oder JSON-Verbindungseinträge mit diesen Klartextfeldern. Eine getrennte Domäne wird dem Benutzernamen vorangestellt. Exportumfang und Feldnamen hängen von Version und Exportoptionen ab. |

1. Wechsle zum gewünschten Tresor und öffne **Passwortmanager → Zugänge importieren**.
2. Wähle eine CSV-, JSON- oder XML-Datei bis 8 MB aus. CSV unterstützt Komma, Semikolon oder Tabulator mit Kopfzeile.
3. Prüfe in der Vorschau das Ziel, die Anzahl neuer Zugänge, die TOTP-Anzahl und ausgelassene Daten. Die Vorschau zeigt keine Zugangswerte. Sie gilt fünf Minuten und verfällt bei einer Sperre, einer Änderung des Bestands oder einer Änderung der Datei.
4. Bestätige den Import. Neue Zugänge erhalten zunächst keine Serverzuordnung. Ordne sie anschließend über **Bearbeiten** den passenden Servern zu.

Gleiche Einträge mit identischer Bezeichnung, Konto, Webadresse, Passwort und TOTP-Einrichtung werden übersprungen. Ein geändertes Passwort kann zu einem zusätzlichen Eintrag führen. Bestehende Konten werden nicht überschrieben.

Die App übernimmt von gültigen Webadressen nur Schema, Host und gegebenenfalls Port. Pfade und Abfrageparameter können Geheimnisse enthalten. Notizen, Passkeys, Anhänge, Karten und fremde Passwortverläufe werden ausgelassen. Einträge ohne lesbares Passwort können nicht importiert werden. Verschlüsselte Datenbanken wie KDBX, verschlüsselte Bitwarden-Exporte und proprietäre RDM-Geheimnisse erfordern einen passenden Export im Quellprogramm.

## Aktionen über MCP

Unter **Einstellungen → Sicherheit → Passwortmanager per MCP freigeben** erlaubst du einem Client, das Öffnen, Anlegen und Bearbeiten von Zugängen anzufragen. Bestätige jeden Vorgang in der App. Beim Öffnen wird nur der Eintrag ausgewählt. Passwörter, Verlauf, TOTP-Codes und Kontodaten gibt die App nicht an MCP zurück. Lasse neue Passwörter mit `generate: true` lokal erzeugen. [MCP-Freigaben](TEAM-MCP.md)

## Sicherung und Weitergabe

Verwende für eine vollständige Wiederherstellung die verschlüsselte Sicherung des jeweiligen Arbeitsbereichs und die Master-Passphrase zum Zeitpunkt der Sicherung. Ältere Dateien benötigen die damals vergebene Sicherungs-Passphrase. Ein einzelnes Serverpaket mit privaten Daten übernimmt nur die direkt zugeordneten aktuellen Zugangsdaten. TOTP-Schlüssel, Passwortverläufe und Zuordnungen weiterer Server bleiben dabei im Tresor.
