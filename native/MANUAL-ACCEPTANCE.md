# Manuelle Abnahme 1.1.0

Diese Prüfung ergänzt die automatisierten Tests. Sie ist getrennt auf Linux x64, Windows x64, macOS Intel und macOS Apple Silicon auszuführen. Einen Test-SSH-Server und VNC-Testdesktop verwenden; der produktive Organizer-Bestand gehört nicht in die Abnahme.

## Vorbereitung

Paket entpacken und vor dem Start `ITOP_DATA_DIR` auf einen neuen Testordner setzen. Die Oberfläche reicht diesen Ordner an das gebündelte Backend weiter. Für einen abschließenden Pakettest keine Entwicklungslaufzeit konfigurieren.

Windows (PowerShell im entpackten Programmordner):

```powershell
$env:ITOP_DATA_DIR = Join-Path $env:LOCALAPPDATA "ITOrganizer-1.1-Abnahme"
.\IT-Organizer-Pro.exe
```

Linux (entpackter Programmordner):

```sh
ITOP_DATA_DIR="$PWD/abnahme-daten" ./IT-Organizer-Pro
```

macOS (Ordner neben dem entpackten App-Paket):

```sh
ITOP_DATA_DIR="$PWD/abnahme-daten" "./IT-Organizer Pro.app/Contents/MacOS/IT-Organizer-Pro"
```

## Szenarien

1. Leeren Bestand einrichten, Hell/Dunkel wechseln, sperren und erneut entsperren. App schließen und wieder öffnen; Testbestand und Darstellung bleiben erhalten.
2. Server `apps-2` und `apps-10` in verschiedenen Sammlungen/Umgebungen anlegen. Namen/Adresse suchen, Filter kombinieren und zurücksetzen. Trefferzahl und natürliche Reihenfolge prüfen. Pfeiltasten aus der Suche und aus der Liste, Tab und Strg/Cmd+K verwenden.
3. Fenster auf 820 × 620 Pixel verkleinern, Serverliste ein-/ausklappen und ihre Breite verändern. Lange Namen, Hauptreiter und globale Werkzeuge bleiben erreichbar; Formulare lassen sich scrollen und vollständig per Tastatur bedienen.
4. Einen Testschlüssel importieren oder erzeugen. Vom Schlüssel aus einem Server und Git-Repository zuordnen. Verwendung auf beiden Seiten prüfen, einzelne Zuordnung lösen und sicherstellen, dass Schlüsselmaterial und andere Zuordnungen erhalten bleiben.
5. Passwort mit 24 Zeichen erzeugen; Länge/Zeichengruppen und VNC-Modus mit acht Zeichen ausprobieren. Abbrechen speichert nichts. Zugang speichern, mit leerem Geheimnisfeld bearbeiten und erneut anzeigen: der Wert bleibt erhalten. Nach Name, Konto, Server und Repository suchen, nach Art/Server filtern.
6. Konto und Geheimnis getrennt kopieren. Anzeige verschwindet nach 15 Sekunden. Nach 30 Sekunden oder beim Sperren wird nur ein noch unveränderter, von der App kopierter Geheimniswert gelöscht. Vor Ablauf einen anderen Text kopieren: dieser bleibt erhalten. Für diesen Test ausschließlich künstliche Werte verwenden.
7. Host-Fingerprint über die Testserverkonsole unabhängig vergleichen und bestätigen. SSH verbinden; Shell, Unicode einschließlich € und deutsche AltGr-Zeichen, Tab-Vervollständigung, Pfeile, Strg+C/D und vim/htop prüfen. Fenstergröße ändern, Text auswählen/kopieren/einfügen und mit Strg/Cmd+Umschalt+K zur Serversuche zurückkehren. Reguläres `exit` beendet die Sitzung, die letzte Ausgabe bleibt sichtbar.
8. VNC-Profil zum selben Server mit SSH-Tunnel und anschließend über einen separaten verwalteten Gateway einrichten. Gespeichertes Passwort auswählen. Bild, Maus, Mausrad, Tab/Pfeile/Escape und Tastatureingaben prüfen. Gateway nicht bestätigt oder ohne privaten Schlüssel: nachvollziehbare Fehlermeldung. Direkte VNC-Verbindung separat im Testnetz prüfen.
9. SSH und VNC parallel öffnen, in der Serverliste wechseln und zur aktiven Sitzung zurückkehren. Liste wechseln erhält die Sitzungen; ausdrücklich mit anderem Ziel verbinden ersetzt nur die betreffende Sitzung. VNC trennen erhält die unabhängige SSH-Konsole. App sperren und beenden schließt alle Sitzungen/Tunnel und entfernt die dargestellten Inhalte.
10. Komplettsicherung außerhalb des Testdatenordners erstellen, prüfen und in einen zweiten leeren Testordner wiederherstellen. Server, Notizen, Schlüssel, Zugänge und VNC-Zuordnungen vergleichen. Ein Serverpaket ohne externen Gateway importieren: Gateway muss erneut gewählt werden; enthaltene Passwortzuordnung muss zum importierten Server passen.

11. Ein freigegebenes RDP-Testziel über **RDP-Schnellverbindung** mit separatem Port öffnen. Das Zertifikat über einen zweiten Kanal vergleichen. Im RDP-Client anmelden und den Desktop bedienen. Nach der Abmeldung den Tresor erneut öffnen. Die Schnellverbindung darf keinen Server und keinen Zugang angelegt haben.
12. Dasselbe Ziel als Server anlegen. Beim Wechsel von SSH zu RDP den Standardport 3389 und den Erhalt eines eigenen Ports prüfen. **RDP verbinden** am Server und unter **Befehle** testen. Im Tab anmelden. Bei einer vertrauenswürdigen Kette alle Stellen des optionalen SHA-256-Fingerabdrucks an der Serverkonsole abgleichen. Unter Windows muss ein selbst signiertes Endzertifikat auch mit passendem Fingerabdruck scheitern. Nach erneutem Verbinden eine zweite Sitzung öffnen, die Tabs wechseln und die Eingaben auf beiden Desktops prüfen. Beim Sperren müssen beide Sitzungsprozesse enden. Für archivierte Server darf der Verbindungsbefehl nicht angeboten werden.
    - Ab Windows 1.1.8 die zweite Freigabe am Gateway selbst um 38 bis 45 Sekunden verzögern. NPS-Entscheidung, Gateway-Kanal, Domänenanmeldung und bedienbaren Desktop belegen. Bei Ablehnung und bei Abbruch vor der Entscheidung darf auch später keine Sitzung entstehen. Zusätzlich eine aktive Sitzung am Ziel trennen und dieselbe Sitzung mehrfach aus einer frisch gestarteten App mit 35 Sekunden Verzögerung vor TLS wieder aufnehmen. Bei automatischer Größe das erste Bild abwarten, nach zehn Sekunden Maus und Tastatur testen. Auf dem Ziel nach Anzeigetreiberfehlern suchen. Für jeden Versuch am Gateway die Kanalabschlüsse und die verbleibenden HTTPS-Verbindungen einschließlich `CloseWait` erfassen.
    - Ab 1.1.10 die MFA-Anfrage im isolierten Labor einmal ablehnen, einmal unbeantwortet lassen und den Dienst für einen gesonderten Versuch am Gateway unerreichbar machen. Jeweils die Fehlermeldung mit den Gateway-Ereignissen abgleichen. Die kopierte Diagnose darf nur Version, Code, Verbindungsweg, Schritt und Dauer enthalten. **Anmeldung prüfen …** darf ohne ausdrücklichen Verbindungsstart keine weitere Anfrage auslösen.
    - Nach jedem Versuch auf freie Gateway-Kanäle und beendete RDP-Hilfsprozesse prüfen. Nach einer erfolgreichen Freigabe mit mehr als 40 Sekunden Wartezeit Eingabe testen, den Tab schließen und die Kontrolle wiederholen.
    - Ab Windows 1.1.9 unter **Gateways** das Skript für lange MFA-Freigaben speichern, mit `native/rdp/RdGatewayMfa.ps1` aus dem Release-Tag vergleichen und die unveränderte Ausgangslage am RD-Gateway protokollieren. Nur im Testlabor die [Anpassung und Rücknahme](rdp/README.md#lange-mfa-freigaben-am-rd-gateway) durchführen. Eine frische MFA-Entscheidung erst nach mindestens 45 Sekunden erteilen. Zeit ab Zustellung messen, ohne zusätzliche Netzverzögerung. Freigabe mit bedienbarem Desktop, Ablehnung, manuellen Abbruch und Rücknahme des Wertes prüfen. Erst- und Zweitfaktor, CAP, RAP sowie die Zertifikatsprüfung unverändert lassen.
    - Ab Windows 1.1.7 die erste Anmeldung nach dem Start über das RD-Gateway mit einem AD-Konto und einer erst nach mindestens 35 Sekunden bestätigten MFA-Anfrage prüfen. Nach fünf Sekunden die Warteanzeige kontrollieren. Das erste Bild und Eingaben müssen ohne Neuversuch ankommen. Getrennt mit verweigerter Freigabe und Abbruch während der Anmeldung testen. Eine späte Antwort darf einen geschlossenen Tab nicht wieder öffnen. Am Gateway und am Ziel prüfen, dass keine Verbindung zurückbleibt.
    - Ab Windows 1.1.6 über RD-Gateway mit AD-Konto und zweitem Faktor anmelden. Eine abgelehnte Freigabe darf keine Sitzung am Ziel erzeugen. Nach Freigabe sofort nach dem ersten Bild trennen und mehrfach erneut verbinden. Auch während eines Bildaufbaus, beim Sperren und beim Beenden der App testen. Pro Verbindung am Gateway die Freigabe und Trennung zuordnen und auf beiden Servern prüfen, dass kein Kanal in `CLOSE_WAIT` verbleibt. Eine getrennte Windows-Sitzung darf zur Wiederaufnahme bestehen bleiben.
    - Ab Windows 1.1.5 ein isoliertes Testnetz mit eigener Test-CA, Windows-Server und RD-Gateway verwenden. Zunächst ohne verfügbare Sperrinformationen verbinden. Beide Endpunkte müssen vor ihrer jeweiligen Anmeldung mit einer eindeutigen Meldung zum fehlenden Sperrstatus abbrechen.
    - Gültige Sperrlisten im Benutzerkontext bereitstellen. Direkte und vermittelte Anmeldung prüfen. Der richtige Ziel-Fingerabdruck muss funktionieren, ein abweichender muss die Sitzung verhindern.
    - Ausschließlich im Labor das Zielzertifikat widerrufen und die neue Sperrliste verteilen. Mit und ohne gespeicherten Fingerabdruck müssen beide Wege den Widerruf am Server melden. Danach mit gültigem Ersatzzertifikat wieder verbinden.
    - Das Gateway-Zertifikat im Labor widerrufen und die neue Sperrliste bereitstellen. Der direkte Zugang bleibt möglich. Beim Gateway muss die App den Widerruf ohne Ausnahme, automatische Wiederholung oder direkten Ersatzweg melden. Ergebnis mit der Windows-Kettenprüfung und den Anmeldeereignissen beider Endpunkte abgleichen.
13. Bei einem Team mit Guacamole einen HTTPS-Verbindungslink ohne Anmeldedaten eintragen und unter **Verbindungen** im Browser öffnen. Auf einem zweiten Teamgerät die Zuordnung prüfen. Beim Löschen des Links müssen die übrigen Serverdaten erhalten bleiben. Die Zugriffsrechte auf das Ziel im Portal getrennt prüfen.

14. Dem Ziel unter **Verbindungen → RDP-Profil bearbeiten** ein gespeichertes Passwort zuweisen. Ein RD-Gateway mit HTTPS-Port und eigenem Konto anlegen. Beim Ziel Gateway und Gateway-Zugang auswählen. Prüfen, dass ein zweiter Server dasselbe Gateway verwenden kann. Das Gateway sperren und sicherstellen, dass danach keine direkte Verbindung entsteht. Port, Gateway-Adresse und Konto im Testbestand einzeln ändern und die aufgehobenen Zuordnungen kontrollieren.
15. Bei einer aktiven Sitzung die Windows-Sicherheitsansicht aufrufen, einen Tab trennen, dann den Arbeitsbereich wechseln. Auch bei langsamen oder abgebrochenen Verbindungsversuchen dürfen keine internen Sitzungen im Hintergrund verbleiben.

16. **Server hinzufügen → Aus .rdp-Datei übernehmen …** mit UTF-8 und UTF-16 prüfen. Einen abweichenden Port und eine Domäne verwenden. Bis zum Bestätigen darf kein Eintrag entstehen. Bei einem Profil mit Gateway muss die App die direkte Übernahme ablehnen.
17. Eine RDP-Schnellverbindung öffnen. Über **Als Server speichern …** den Eintrag prüfen. Es dürfen weder Benutzer noch Passwort oder Fingerabdruck vorbelegt sein. **Nur ansehen** bei geteilter Ansicht für einen Tab aktivieren. Maus, Tastatur und Einfügen dürfen dort keine Eingaben mehr auslösen. Danach den Modus beenden und den Task-Manager per Menü am Ziel öffnen.
18. Am Testdesktop mit harmlosen Beispieldaten einmal ein PNG nach Bestätigung speichern. Inhalt, Größe und Schutz vor Überschreiben prüfen. Die Aufnahme einer zweiten Sitzung sowie eine geteilte Ansicht ausschließen.
19. SSH, VNC und RDP öffnen. Unter **Sitzungen** nach Protokoll suchen, mit Eingabe wechseln, **Andere trennen …** abbrechen und dann bestätigen. Der gewählte Tab muss erhalten bleiben. **Alle trennen …** mit Suchfilter und laufendem SFTP prüfen. Während des Transfers darf die App SSH nicht gesammelt trennen.

20. Im Schnellzugriff einen Server einmal anklicken und die Details kontrollieren. Zurück auf der Startseite per Doppelklick verbinden. **Zum Tab** und Monitor in der Serverliste müssen ohne erneute Anmeldung zur offenen Sitzung führen. Bei zwei Sitzungen desselben Servers den zweiten Eintrag im Auswahlmenü wählen.
21. Zwei Tabs über das Kontextmenü in dieselbe Gruppe aufnehmen und einen anheften. Die Gruppe über **Strg+Umschalt+O** oder **Cmd+Umschalt+O** suchen. Mit den Pfeiltasten wechseln, über die Eingabetaste öffnen. Beim Trennen der Gruppe muss der angeheftete Tab erhalten bleiben. Sperren und entsperren. Es darf keine Verbindung automatisch starten. Gespeicherte Server erneut verbinden und nach einem App-Neustart wiederholen. Namen und Gruppen müssen wieder erscheinen, die Anheftung muss aufgehoben sein.
    - Zwei SSH-Tabs desselben Servers unterschiedlich benennen. Den ersten schließen. Der zweite behält seinen Namen. Ein neuer SSH-Tab übernimmt den ersten Namen. VNC und RDP desselben Servers bleiben unabhängig.
    - Alle Tabs der Gruppe schließen. Die Gruppe muss unter **Auswählen …** weiterhin angeboten werden. Bei allen zugehörigen Tabs beide Felder leeren, **Speichern** wählen und die App neu starten. Die Namen und die Gruppe müssen entfernt sein.
    - In einem anderen Arbeitsbereich und bei einer ungespeicherten RDP-Schnellverbindung dürfen die Zuordnungen nicht erscheinen. Bei der Schnellverbindung einen vorübergehenden Namen testen.
22. Zwei aktive RDP-Tabs über **Teilen** öffnen. **Anordnung → Untereinander** und **Seiten tauschen** prüfen. Der erste Klick auf die jeweils inaktive Seite muss lokal bleiben. Die nächste Eingabe darf nur den ausgewählten Desktop erreichen. Mit **Einzeln** zurückkehren. Beide Sitzungen müssen offen bleiben.

## Protokoll

Für jede Plattform Paket-SHA-256, Betriebssystemversion, Architektur, Datum, Prüfer und Ergebnis je Szenario erfassen. Fehler mit genauen Schritten und ausschließlich künstlichen Testdaten dokumentieren. Ein nicht ausgeführtes Szenario bleibt offen.

| Ziel | Tatsächliche Desktop-/VM-Prüfung | Verbleibende Abnahme |
|---|---|---|
| Linux x64 | Auf Fedora KDE wurden Seitenleiste, VNC-Eingaben, Sicherung, Wiederherstellung, Serverimport und Zwischenablage am Produktionsfenster geprüft. 35 Formularfelder waren per Tab erreichbar. Orca und Speech Dispatcher gaben die Feldnamen aus. | Den geprüften Umfang, die Korrekturen und verbleibende Grenzen nennt der [Linux-Prüfbericht](../docs/APP-REVIEW-2026-11-21.md#oberflächenprüfung-unter-linux). |
| Windows x64 | Frische KVM-VM; nativer Paketstart ohne VC-Laufzeit; Shell/vim/htop, drei VNC-Wege, Maus/Tasten, Restore und Zwischenablage bestanden | aktuelles lokal gebautes Paket, Startfehlerdialog und Clipboard-Korrektur zusätzlich bestanden; vollständiger manueller Durchlauf bleibt offen |
| macOS Apple Silicon | In der Apple-gehosteten VM bestanden Paketstart, native Ansichten, Live-SSH/VNC/Restore und Zwischenablage. Auf dem physischen MacBook Pro bestanden Sitzungssperre und Ruhezustand. Das reguläre ARM64-Paket wurde in allen zehn Bedienszenarien geprüft, darunter Komplettsicherung, Wiederherstellung und Serverimport. | Seitenleistenbreite, VNC-Maustaste und Mausrad sowie die im [Prüfbericht](../docs/APP-REVIEW-2026-11-21.md#oberflächenprüfung-auf-dem-macbook-pro) ausgewiesenen Sicht- und VoiceOver-Prüfungen. Für den schnellen Benutzerwechsel fehlt ein zweites Konto. |
| macOS Intel | Apple-gehostete VM; Paketstart, native Ansichten, Live-SSH/VNC/Restore, echte Zwischenablage bestanden | letztes Paket und erneuter Start nach allen Korrekturen; vollständiger manueller Durchlauf |

Der frühere Abschluss umfasste die damals lokal verfügbaren Geräte. Für das inzwischen verfügbare MacBook Pro sind die einzelnen Prüfungen am Produktionsfenster im aktuellen Bericht dokumentiert. Der frühere Stand der übrigen Plattformen und die GitHub-Abrechnungsblockade stehen in [VALIDATION.md](VALIDATION.md).

Windows-Herausgebersignatur und Apple-Notarisierung sind separate Veröffentlichungsschritte.

Gerätesperre je Zielsystem in einer eigenen Testsitzung mit `python native/tests/remote_test.py --desktop-lock` prüfen. Der Test öffnet lokale SSH- und VNC-Verbindungen, prüft deren Abbruch beim Sperren und verlangt nach der Desktop-Anmeldung die Master-Passphrase. Windows sperrt die Testsitzung automatisch. Unter macOS und Linux fordert der Test zum manuellen Sperren auf. Zusätzlich Ruhezustand und Aufwecken, unter Windows das Trennen der Remotedesktopsitzung und unter macOS den schnellen Benutzerwechsel prüfen. Bei getrennter Überwachung muss in den Einstellungen ein Hinweis erscheinen.

Am 21. November 2026 wurde die Gerätesperre in einer isolierten Windows-11-VM (Build 26300) mit dem selbstenthaltenden Backend geprüft. Vor der Windows-Sperre lieferte die direkte RFB-Verbindung den erwarteten Pixelwert `112233FF`. Nach `LockWorkStation` war der Bestand gesperrt, der RFB-Server sah den Verbindungsabbruch und das Backend wies VNC-Eingaben und einen Entsperrversuch mit korrekter Passphrase ab. Die virtuelle Grafikhardware unterstützte weder S3 noch Modern Standby.

Für den Hardwaretest unter macOS oder Linux `python native/tests/remote_test.py --standby` in der grafischen Testsitzung starten. Nach `READY standby` den Rechner in den Ruhezustand versetzen, mindestens fünf Sekunden warten, aufwecken und wieder anmelden. Auf dem physischen MacBook Pro mit macOS 27.0.1 bestanden am 21. November 2026 sowohl die Sitzungssperre als auch dieser Hardwaretest. Der Testtreiber maß mindestens 88,61 Sekunden Schlafzeit. [Prüfbericht mit Energieprotokoll](../docs/APP-REVIEW-2026-11-21.md#nachprüfung-auf-physischen-geräten-am-21-november-2026)

## Weiterer Ausbau 2026

Die getrennte Fluent-Vorschau ist ein Entwicklungsstand. 29 Linux-/Windows-Ansichten, Befehlsnavigation und Einrichten/Entsperren mit egui-Tastaturereignissen sowie reale SSH-/VNC-Szenarien sind automatisiert geprüft. Das ist keine vollständige manuelle Plattformabnahme.

Auf dem MacBook Pro erreichte Tab im regulären Paket alle 23 geprüften Server-, Zugangs- und Notizfelder. Die Wiederherstellungsvorschau mit 48 Servern ließ sich im kleinsten Fenster scrollen und bedienen. Die gesprochenen Feldnamen in VoiceOver bleiben offen. Der aktuelle Prüfbericht enthält die Ergebnisse zu Auswahl, Fehlern und Bestätigungen. Auf Linux wurden die Server-, Zugangs-, Notiz-, Git- und Wartungsformulare mit Tab und Orca geprüft. Auf Windows ist der vollständige Tastatur- und Bedienhilfendurchlauf weiterhin offen. Der Linux-KDE-Farbschemawechsel mit erhaltenem Formular und gleichzeitigen SSH-/VNC-Verbindungen sowie die Rollen-, Mehrclient- und Konfliktabläufe der Windows- und Linux-Teamfrontends sind nachgewiesen. [Aktueller Prüfbericht](../docs/APP-REVIEW-2026-11-21.md) · [Entwicklungsziele](DESIGN-2026.md)

Vorheriger Windows-Fluent-/Teamstand (1. November, `28757a8`): 20 Frontendtests, 63 Windows-Backend-/Arbeitsbereichstests, 26 Ansichten, zwei Tastaturabläufe, Produktionsfenster mit Backend und regulärem Schließen sowie Team-/SSH-/VNC-/Restore-Abläufe tatsächlich bestanden. Die VM nutzt einen separaten Software-Grafiktreiber; das Paket enthält ihn nicht. Unicode wird über rohe UTF-8-stdiorundläufe einschließlich Geheimnis/Passphrase geprüft. Das öffentliche Windows-Vorschaupaket ist im [Distributionsstand](distribution/README.md) dokumentiert.

## Aktueller lokaler Abschluss (1. November 2026)

Produktcode `c4e85e5`: Linux und Windows bestehen je 26 Frontendprüfungen und 29 Darstellungen mit zwei Tastaturabläufen. Das reguläre Linux-Paket besteht zehn zusätzliche Prüfungen über echte X11-Tastaturereignisse einschließlich sichtbarer Serverauswahl und Formularfeldern bei 820×620. Windows bestätigt sechs tatsächliche Appfarbschemawechsel mit erhaltenem Formular, Einstellungen und laufenden SSH-/VNC-Sitzungen. Team-, SSH/vim/htop-, VNC-, Restore- und große Formular-/Protokollabläufe sind tatsächlich ausgeführt. Dies erfüllt den vereinbarten lokalen Prüfumfang; die oben zurückgestellten handbedienten und Mac-Prüfungen werden damit nicht als ausgeführt markiert. Aktuelle Archive und Grenzen: [Downloadstand](distribution/README.md).
