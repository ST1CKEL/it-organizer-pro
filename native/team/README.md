# Gemeinsame Arbeitsbereiche

Die [Kurzanleitung zu Teamgruppen und MCP](../TEAM-MCP.md) beschreibt die Bedienung. Lokale Tresore kontaktieren keinen Teamdienst. Es wird kein öffentlicher Teamdienst bereitgestellt.

## Lokal ausführen

Der Build benötigt .NET SDK 10.0.402 und die im Repository verwendete Rust-Werkzeugkette. Der Dienst benötigt keine zusätzlichen NuGet-Pakete.

Ein separat gebautes Linux-Paket benötigt kein installiertes SDK: `IT-Organizer-Team-Service --data-dir /absoluter/pfad/team-speicher --urls http://127.0.0.1:48721`. Die Paketdatei `LIESMICH.md` beschreibt Einrichtung und Grenzen. Reproduzierbarer Paketbau: `bash native/scripts/build-team-service-linux.sh`; Ausgabe unter `native/output/`. Der Dienst wird bewusst separat gestartet.

```sh
dotnet run --project native/team/service -- \
  --data-dir /absoluter/pfad/zum/team-speicher \
  --urls http://127.0.0.1:48721
curl --fail http://127.0.0.1:48721/health
```

Der Dienst legt `bootstrap.token` mit einem zufälligen Initialisierungsschlüssel im privaten Datenverzeichnis an. Er erlaubt ausschließlich das Anlegen eines neuen gemeinsamen Bestands. Mitgliedertoken und Einladungstoken sind getrennte, vom Client erzeugte Zufallswerte. Ein Client muss seine Identität und den Mitgliedertoken vor dem ersten Netzaufruf im lokalen verschlüsselten Zustand sichern. Mitglieder und Einladungen verwaltet die Administration in der Desktop-App. Token niemals als Prozessargument oder URL-Parameter übergeben.

HTTP bindet ausschließlich an eine wörtliche Loopback-IP, einschließlich IPv6. Für andere Bindungen ist HTTPS mit einem konfigurierten Zertifikat erforderlich, beispielsweise `--urls https://0.0.0.0:48721 --Kestrel:Certificates:Default:Path /pfad/server.pfx`. Ein erforderliches Zertifikatspasswort über die geschützte Dienstkonfiguration bereitstellen. `Kestrel:Endpoints` wird abgewiesen, damit diese Konfiguration die Bindungsprüfung nicht umgeht. Der Client benötigt eine HTTPS-Dienstwurzel ohne Anmeldedaten, Pfad, Query oder Fragment; nur wörtliche Loopback-IPs erlauben HTTP. Er folgt keinen Weiterleitungen, benutzt keine Proxy-Umgebungsvariablen und prüft Zertifikate mit dem normalen Betriebssystemvertrauen.

## Protokoll und Rechte

| Anfrage | Berechtigung / Vorbedingung |
| --- | --- |
| `POST /v1/teams` | Initialisierungsschlüssel; erster Benutzer wird Administration |
| `GET /v1/teams/{id}` | aktives Mitglied |
| `GET /v1/teams/{id}/head` | aktives Mitglied; Revision und Mitglieder ohne vollständigen Datenbestand |
| `GET /v1/teams/{id}/history` | Aktives Mitglied, nur Metadaten von Revisionen während der eigenen Mitgliedschaft |
| `GET /v1/teams/{id}/history/{revision}` | Aktuelle Administration mit damaliger Mitgliedschaft, liefert die verschlüsselte Revision |
| `PUT /v1/teams/{id}` | Bearbeitung oder Administration; `If-Match` |
| `POST /v1/teams/{id}/invitations` | Administration; `If-Match` |
| `POST /v1/teams/{id}/invitations/{invitation}/accept` | Einladungstoken und zugehöriger öffentlicher Empfänger |
| `POST /v1/teams/{id}/invitations/{invitation}/cancel` | Administration; `If-Match`; neu verschlüsselter Bestand |
| `POST /v1/teams/{id}/members/{member}/revoke` | Administration; `If-Match`; neu verschlüsselter Bestand |

`Authorization: Bearer …` enthält den jeweils erforderlichen Token. Antworten tragen `Cache-Control: no-store`. Normale Bestandsantworten enthalten ausschließlich verschlüsselte Bytes, Revision, Namen/Rollen/öffentliche Empfänger aktiver Mitglieder, offene Einladungen und Dienstzeit. Der Dienst speichert SHA-256-Hashes der zufälligen 256-Bit-Zugriffstoken; normale Antworten enthalten diese Hashes nicht. JSON akzeptiert keine unbekannten Felder und keine numerischen Rollen. Die Rollen heißen `reader`, `editor`, `admin`.

**Alle Mitglieder können den vollständigen freigegebenen Tresor entschlüsseln, einschließlich Passwörtern und privatem Schlüsselmaterial.** Lesen bedeutet, dass Änderungen am gemeinsamen Bestand abgewiesen werden. Die Rolle begrenzt keine bereits freigegebenen SSH-Schlüssel und keine Rechte auf einem entfernten Rechner. Die Einladungsansicht erklärt diese Freigabe ausdrücklich. Der Koordinationsdienst ist für Mitgliedschaft, Berechtigungen und Verfügbarkeit vertrauenswürdig; der Entwurf behauptet keinen Schutz vor einer böswillig veränderten Dienstimplementierung.

Bestände sind mit der bereits verwendeten age-Bibliothek an alle aktiven sowie noch gültig eingeladenen öffentlichen X25519-Empfänger verschlüsselt. Die private age-Identität verbleibt beim Client. Der Dienst entschlüsselt den Bestand nicht und prüft strukturell nur Formatkennung und Größenlimit. Das Einladen, Abbrechen und Entziehen veröffentlicht Mitgliedschaft und neuen verschlüsselten Bestand gemeinsam in einer atomaren Revision. Beim Entzug muss der Client den Empfänger aus der Verschlüsselung entfernen. Ein entzogener Token kann anschließend keinen Bestand mehr abrufen. Bereits empfangene Revisionen lassen sich nicht zurückrufen.

Einladungen gelten zwischen einer Minute und sieben Tagen und sind an einen öffentlichen Empfänger gebunden. Sie vergeben allein die hinterlegte Rolle. Ein exakt wiederholtes Annehmen mit derselben Mitgliedskennung und demselben Tokenhash bestätigt den vorherigen Erfolg; eine zweite Mitgliedschaft entsteht nicht. Abgebrochene/abgelaufene Einladungen können nicht angenommen werden. Die letzte Administration lässt sich nicht entfernen.

GET liefert ein starkes ETag wie `"5"`. Schreiben verlangt genau diese kanonische Versionskennung in `If-Match`. Ohne Vorbedingung folgt 428, bei veraltetem Stand 412 `REVISION_CONFLICT`; der Dienst schreibt nichts. Exakt wiederholte Änderungen mit gleicher Vorgangskennung werden für die letzten 64 Vorgänge bestätigt, auch wenn inzwischen weitere Änderungen vorliegen. Wiederverwendung einer Vorgangskennung mit anderem Inhalt ist unzulässig. Die Clientintegration muss Entwürfe und noch unbestätigte Vorgänge verschlüsselt erhalten und bei Konflikt einen sichtbaren Vergleich anbieten. Eine Netzwerkunterbrechung ist kein Beweis, dass ein Schreibvorgang nicht übernommen wurde.

## Grenzen und Lebenszyklus

Bei Änderungen speichert der Dienst die bisherige age-Datei unter `team-<id>.json.age-<revision>`. Der Verlauf umfasst bis zu zwölf vorherige Revisionen. Zur Wiederherstellung lädt der Client die ausgewählte Revision, entschlüsselt und prüft den Datenbestand und verschlüsselt ihn für die aktuelle Empfängerliste. Der Dienst verlangt für einen Schreibvorgang mit `restoredFrom` die Administrationsrolle und den aktuellen Stand in `If-Match`. Er verwaltet die Metadaten der Änderungen einschließlich Mitgliedsname, Zeitpunkt und Quellrevision. Bei bestehenden Bereichen beginnt der Verlauf mit der ersten Änderung nach dem Dienstupdate. Plane pro Bereich zusätzlich bis zu zwölf verschlüsselte Datenbestände ein.

- 40 MB Klartext, 41 MB age-Bestand, 56 MB JSON-Anfrage/-Antwort. Bis zu 64 aktive Mitglieder einschließlich offener Einladungen. Historische Mitgliedschaften und Einladungen sind ebenfalls begrenzt.
- Der Zugriffsschlüssel wird geprüft, bevor der Dienst den Anfrageinhalt liest. Ohne gültigen Schlüssel endet eine Anfrage sofort mit 401 und belegt keinen Verarbeitungsplatz. Anfrageinhalte müssen mit mindestens 4 KB/s eintreffen.
- Je IP-Adresse vier gleichzeitig bearbeitete Anfragen, insgesamt acht mit einer Warteschlange für acht weitere; Überlast ergibt 429.
- Dienstfehler (500) protokolliert der Dienst mit Fehlertyp, Aufrufstelle und einer zufälligen Fehler-ID, aber ohne Fehlermeldung und ohne übermittelte Werte. Die Fehler-ID steht in der Antwort (`X-Error-Id`) und in der Meldung der App, damit Betreiber den Protokolleintrag finden. `/health` meldet die Version des Dienstes. Keine automatischen Schreibwiederholungen im HTTP-Client. Abbruch und ein 20-Sekunden-Zeitlimit umfassen auch das Lesen der Antwort; Abbruch beendet den Verschlüsselungshelfer.
- Exklusive Betriebssystem-Dateisperre pro Dienstverzeichnis; private Dateien/Verzeichnis auf Unix; keine symbolischen Dateiverweise. Atomare Speicherung mit vorheriger verschlüsselter Revision. Beschädigte Hauptdateien werden als Dienstfehler abgewiesen und niemals still aus einer älteren Revision ersetzt.
- Geheimnisse reisen zum Rust-Helfer nur über anonyme Pipes. Fehler geben keine übermittelten Werte aus. Temporäre Bytepuffer werden soweit möglich geleert; dies ist keine Garantie vollständiger Speicherbereinigung verwalteter Zeichenketten.
- MCP darf keine gespeicherten Werte abrufen. Eine ausdrücklich geöffnete Offline-Kopie lässt keine MCP-Freigabe zu.

## Native Backend-Anbindung

Der neue interne AES-Tresor kann neben dem lokalen Bestand bis zu 16 private Teamprofile enthalten. Vor seiner ersten Speicherung als Format 3 entsteht eine verschlüsselte `.pre-v3`-Rückfallkopie. Bestehende Datenformate 1/2 bleiben lesbar; gewöhnliche Sicherungen enthalten weiter Bestandsdaten im Format 2. Eine Änderung der Masterpassphrase verschlüsselt auch die Rückfall- und Wiederherstellungskopien neu.

Jedes Profil speichert Mitgliedertoken und private age-Identität ausschließlich im lokalen verschlüsselten Tresor. Die App verschlüsselt lokale Kopien und unbestätigte Entwürfe einschließlich der Verwaltungsdaten zusätzlich mit AES-256-GCM. Sie leitet den Dateischlüssel über HKDF-SHA-256 aus der privaten Teamidentität ab und bindet jede Datei an Profil und Verwendungszweck. Ein neuer Entwurf schreibt zuerst unveränderliche Dateien mit eigener Vorgangskennung und aktiviert diese anschließend atomar im Tresor. Eine fehlgeschlagene Ersetzung beschädigt dadurch keinen vorherigen Entwurf. Der gemeinsame Dateninhalt enthält Server, Schlüssel, Zugänge, Vorlagen und Anhänge; persönliche Einstellungen, SSH-Hostbestätigungen, Auditdaten und Team-Zugangsdaten sind ausgeschlossen.

Die interne native JSON-RPC-Schnittstelle bietet Vorbereitung, Einrichtung/Beitritt, ausdrückliche Auswahl eines lokalen/gemeinsamen Bestands, Aktualisieren, Einladen/Entziehen/Abbrechen, erneute Prüfung unbestätigter Vorgänge, Vergleich/Zusammenführung sowie das Entfernen eines lokalen Zugangs. Nach Entsperren ist zunächst der lokale Bestand aktiv. Eine Offline-Kopie wird ausdrücklich gewählt und ist als schreibgeschützt gekennzeichnet. Gemeinsame Änderungen verlangen einen bestätigten Ausgangsstand; das Backend und der Dienst prüfen die Rolle. Neue SSH-/VNC-Verbindungen und MCP-Ausführungen prüfen den Teamzugang erneut. Auswahlwechsel, Sperren und ein bekannter Entzug beenden die Sitzungen und bisherigen MCP-Freigaben.

Gemeinsame Formulare erhalten mit `team-edit-begin` einen begrenzten Bearbeitungskontext. Der ursprüngliche verschlüsselte Stand bleibt während Hintergrundaktualisierungen erhalten. Änderungen an unterschiedlichen Feldern werden bei ausdrücklicher Übernahme gemeinsam erhalten; widersprüchliche Felder verlangen jeweils die Wahl des eigenen oder gemeinsamen Werts. Private Schlüssel, Kennwörter und Anhangsinhalte erscheinen im Vergleich ausschließlich verborgen. Zusammengeführte Daten werden erneut vollständig auf Zuordnungen und Gültigkeit geprüft. Bei einer erneuten konkurrierenden Änderung bleibt der neue Entwurf erhalten.

Vollständige Sicherungen des ausgewählten Bestands erhalten Daten und Zuordnungen, enthalten aber weder Team-Identitäten noch Zugriffstoken. Wiederherstellen erzeugt einen lokalen Bestand und meldet sich nicht automatisch beim Dienst an. Ein lokal entfernter Zugang ist kein Entzug der Mitgliedschaft beim Dienst.

Die Anfragen an den Koordinator laufen außerhalb der lokalen Tresorsperre. Sperren und ausdrücklich gewählte Arbeitsbereichswechsel brechen sie vor dem Warten auf lokale Speicherung ab. Die native stdio-Schreibwarteschlange lässt Status und Sperren während einer Übertragung weiter zu. Eine verspätete erfolgreiche Antwort kann keinen gesperrten Tresor wiederherstellen; die nächste Anmeldung kann den zuvor gespeicherten Vorgang erneut bestätigen.

## Bedienung in der nativen App

Die App-Leiste zeigt den ausgewählten Bestand, Verbindung und Rolle. Unter **Verwalten** beziehungsweise **Arbeitsbereiche** stehen Bestände und Mitglieder in getrennten Ansichten. Der lokale Bestand bleibt direkt auswählbar; Offline-Kopien werden ausdrücklich geöffnet und als schreibgeschützt bezeichnet.

Für einen neuen gemeinsamen Bestand **Gemeinsamen Bereich erstellen** wählen. Adresse und Initialisierungsschlüssel stammen von eurer Administration. Standardmäßig startet der Bestand leer. Das Kopieren des lokalen Bestands einschließlich privater Schlüssel verlangt eine ausdrückliche Bestätigung.

Unter **Arbeitsbereiche → Gruppe für Kunden oder Server anlegen** entsteht ein separater verschlüsselter Teambestand. Wähle den Kunden, einzelne Server, zusätzliche Inventarfelder und bei Bedarf einzelne Notizen. Die Vorschau zeigt Namen, Adressen, Ports, Protokolle sowie die ausgewählten Feldwerte und vollständigen Notiztexte. Prüfe die Texte auf vertrauliche Angaben und bestätige die Freigabe. SSH-Schlüssel, gespeicherte Zugangsdaten, Git-Repositories und Anhänge bleiben im lokalen Bestand. Spätere Änderungen am lokalen Inventar werden nicht automatisch in die freigegebene Kopie übernommen.

Für einen Beitritt zuerst **Zugang zum Beitreten vorbereiten** wählen und den öffentlichen Empfangsschlüssel an die einladende Person geben. Diese erstellt im gewählten gemeinsamen Bestand eine Einladung mit Rolle und Ablauf. **Einladungscode anzeigen** zeigt den Code für 15 Sekunden; Kopieren ist auf 30 Sekunden begrenzt. Der Beitretende fügt den Code beim vorbereiteten Zugang ein und prüft vor dem Bestätigen die angezeigte Adresse des Teamdienstes. Eine nachträglich geänderte Eingabe erfordert eine neue Prüfung.

Gemeinsame Datenformulare sichern vor der ersten Eingabe ihre ursprüngliche Basis. Hintergrundaktualisierungen verändern die Eingaben nicht. Bei einem widersprüchlichen Schreibversuch bleibt das Formular geöffnet und der Entwurf dauerhaft verschlüsselt gespeichert. **Gespeicherten Entwurf prüfen** führt zum Vergleich; bei jedem widersprüchlichen Feld ist eine ausdrückliche Auswahl erforderlich. Unterschiedliche Felder bleiben gemeinsam erhalten. Die App zeigt im Vergleich keine Geheimnisse an.

Arbeitsbereichswechsel bereinigen angezeigte Geheimnisse, eigene Clipboard-Werte, Suche und laufende SSH- und VNC-Sitzungen. Eine bekannte entzogene Mitgliedschaft beendet diese Verbindungen, blendet Geheimnisse aus und schaltet den gemeinsamen Bestand schreibgeschützt. Bereits empfangene Daten können weiterhin nicht technisch zurückgerufen werden.

Separat gestartete RDP-Clients und Guacamole laufen unabhängig von der App weiter. Entziehe bei Bedarf auch die Berechtigungen auf den Zielsystemen und im Portal. Bei einer vollständigen Freigabe wird der Guacamole-Link mit dem jeweiligen Server geteilt. Bei einer ausgewählten Gruppe ist der Link optional.

## Reproduzierbare Prüfung

```sh
ITOP_DOTNET=/pfad/zu/dotnet bash native/team/check-linux.sh
```

Die Prüfung verwendet synthetische Identitäten und ein temporäres Datenverzeichnis, echte Kestrel-HTTP-/TLS-Sockets und den gebauten Rust-Helfer. Die TLS-Teilprozesse vertrauen einer eigenen Test-CA über die Linux-Zertifikatsspeicherkonfiguration; ein zweiter Prozess muss dasselbe Zertifikat ohne dieses Vertrauen ablehnen. Es wird kein Zertifikats-Callback zum Umgehen der Prüfung verwendet. Alle Testdienste, Prozesse und Daten werden anschließend entfernt. Windows/macOS sind durch diese Linux-Prüfung nicht abgenommen.

Zusätzlich gegen ein getrennt gebautes, selbstständiges Linux-Paket:

```sh
python3 native/team/tests/native_rpc_test.py /absoluter/pfad/Organizer.Backend
```

Hierfür muss der Debug-Koordinator zuvor gebaut sein (`dotnet build native/team/service`). Zwei tatsächliche Paketprozesse kommunizieren über stdio mit dem Koordinator. Ein lokaler Testproxy verzögert einen Commit absichtlich bis nach dem Sperren; die erneute Bestätigung darf keine zweite Revision erzeugen. Der Test startet und beendet ausschließlich seine eigenen Prozesse und verwendet keine produktiven Bestände.

Mit `--service /absoluter/pfad/IT-Organizer-Team-Service` prüft derselbe Ablauf stattdessen den selbstständigen Dienst aus dem Downloadpaket ohne installierte .NET-Laufzeit.

Die zusätzliche Desktopprüfung `native/tests/gui_team_test.py` startet in einem getrennten Grafikdesktop zwei Frontends und einen echten Koordinator. Produktive Schaltflächen und Formularwerte werden über egui-Tastaturereignisse bedient; Testvorgaben füllen die Einrichtungsdaten. Sie prüft Einrichtung/Beitritt, tatsächliche 15-/30-Sekunden-Fristen, Formularbasis bei paralleler Änderung, Konfliktauswahl, echte SSH-/VNC-Sitzungen, vollständigen Abbau beim Kontextwechsel sowie den Entzug im zweiten Frontend. Das opt-in Testmodul ist im Produktionsfrontend nicht enthalten.
