# Integrierter Remotedesktop

[Bedienung](../README.md#remotedesktop-per-rdp) · [Prüfstand](../VALIDATION.md)

Jeder RDP-Tab verwendet einen eigenen Prozess. Die Pakete für Linux, Windows und macOS ab 1.2.0 enthalten [FreeRDP und WinPR](https://github.com/FreeRDP/FreeRDP) 3.34.2. Windows startet den Helfer im Programmverzeichnis. Linux startet die im Backend enthaltene Kopie. Ohne Modul bleibt die externe Schnellverbindung verfügbar. Externe Clients verwenden ihre eigenen Zertifikatsrichtlinien.

## Verbindung aufbauen

Wähle die Verbindung passend zur Aufgabe.

- **RDP-Schnellverbindung** auf der Startseite öffnet einen internen Tab. Trage Hostname oder IP-Adresse, Port (normalerweise 3389), Windows-Konto und Passwort ein. Diese Verbindung verwendet keine gespeicherten Konten und kein Gateway. Die App legt weder ein Serverprofil noch einen Passwort-Eintrag an.
- **RDP verbinden** verwendet das Profil eines gespeicherten Servers. Öffne zuvor **Verbindungen → RDP-Profil bearbeiten**, um einen Zugang dauerhaft zuzuordnen. Ohne Zuordnung fragt die App nach Benutzer und Passwort. Unterstützt werden unter anderem `DOMÄNE\Benutzer` und `Benutzer@Domäne`.
- **Mit Optionen verbinden …** unter **Verbindungen** lässt dich ein anderes Konto, ein separates Gateway-Konto oder ein Bildschirmlayout nur für diese Sitzung auswählen. Die Liste enthält Passwort-Einträge des jeweiligen Servers und ausdrücklich für ihn freigegebene gemeinsame Zugänge. **Einmalig eingeben** verwendet die von Hand eingegebenen Anmeldedaten.
- **Extern öffnen** übergibt bei geeigneten Zielen lediglich Adresse und Port an einen Systemclient. Fehlt das integrierte Modul, verwendet auch die Schnellverbindung den externen Client. Dessen Einstellungen, Verlauf und Zertifikatsprüfung gelten unabhängig vom Organizer. Das Sperren des Tresors lässt eine solche Sitzung geöffnet.

Aus einer bestehenden [lokalen .rdp-Datei](IMPORT.md) kannst du unter **Server hinzufügen** ein neues Formular ausfüllen. Kontrolliere das Ziel und speichere es ausdrücklich.

Eine aktive Schnellverbindung lässt sich über **Sitzung → Als Server speichern …** in das Formular übernehmen. Die App füllt nur Adresse und Port aus und schlägt die Adresse als Namen vor. Prüfe bei Teamarbeit den gewählten Arbeitsbereich. Benutzer, Passwort und einmalige Zertifikatsbestätigung werden nicht übernommen. Die bisherige Sitzung bleibt ein eigener Tab.

### Zertifikate und RD-Gateway

Interne Verbindungen benötigen Netzwerkauthentifizierung (NLA). **Ab Windows 1.1.5** prüft die App bei jedem neuen Verbindungsaufbau den Hostnamen, die Vertrauenskette, die Gültigkeit und den Widerrufsstatus des RDP-Servers und des gewählten RD-Gateways. Das Gateway wird vor seiner Anmeldung geprüft. Die Prüfung des Zielservers erfolgt im Tunnel vor der Anmeldung am Ziel. Die App weicht bei Fehlern auf keinem der beiden Wege automatisch auf eine andere Verbindung aus.

**Vorbereitung für die Administration** – Verwende für jeden Endpunkt ein gültiges Serverzertifikat mit passendem DNS-Namen und vertrauenswürdiger Zertifizierungsstelle. Stelle die Zwischenzertifikate und aktuelle, signierte Sperrinformationen im Windows-Kontext des angemeldeten Benutzers bereit. Berücksichtige alle Zertifikate bis auf die vertrauenswürdige Stammzertifizierungsstelle. Verteile neue Sperrlisten regelmäßig vor Ablauf und nach einem Widerruf. Die App ruft beim Verbinden keine vom Gegenüber angegebenen URLs ab. Ein Widerruf wird erkennbar, sobald aktualisierte Sperrinformationen vorliegen. Laufende Sitzungen werden nicht fortlaufend neu geprüft.

| Meldung | Nächster Schritt |
| --- | --- |
| Widerrufen | Zugang gesperrt lassen. Betroffenes Zertifikat durch die Administration ersetzen lassen. |
| Sperrstatus unbekannt | Aktuelle Sperrlisten für Server und Zwischenzertifizierungsstellen im Windows-Benutzerkontext bereitstellen. Direkt vertraute, selbst signierte Serverzertifikate durch überprüfbare Zertifikate ersetzen. |
| Nicht vertrauenswürdig | Aussteller und vollständige Kette durch die Administration prüfen lassen. |
| Abgelaufen oder noch nicht gültig | Systemzeit und Gültigkeit der Kette prüfen. |
| Name stimmt nicht überein | Den im Zertifikat eingetragenen Servernamen verwenden. |
| Fingerabdruck stimmt nicht überein | Bei einem geplanten Tausch alle 64 SHA-256-Stellen unabhängig vergleichen, etwa über die Serverkonsole. Erst dann das Profil ändern. |

Ein gespeicherter Fingerabdruck ist unter Windows eine zusätzliche Einschränkung. Er hebt keine fehlgeschlagene Prüfung auf. Unter Linux und macOS kann bei unbekanntem Zielzertifikat weiterhin die Abfrage zum unabhängigen Vergleich erscheinen. Die Bestätigung ist dort für ein Profil oder einmalig für eine Schnellverbindung möglich und die Abfrage verfällt nach fünf Minuten.

Für einen Zugang über HTTPS unter **Verbindungen → RD-Gateway anlegen** einen Server mit der Rolle **RD-Gateway** anlegen. Beim Gateway ein eigenes Passwort hinterlegen. Dann am Zielserver im RDP-Profil dieses Gateway und seinen Zugang auswählen. Für das Gateway ist ein regulär vertrauenswürdiges Zertifikat erforderlich. Der Fingerabdruck des Zielservers gilt ausschließlich für das Ziel. Bei einem Gateway-Fehler bricht der Aufbau ab. Die App weicht dabei nicht auf eine Direktverbindung aus.

## Anmeldung und Wiederaufnahme prüfen

### Diagnose bei einer fehlgeschlagenen Anmeldung

Ab 1.1.10 zeigt die App bei Fehlern aus dem RDP-Modul den Verbindungsschritt und die bisherige Gesamtdauer. Diese Zeit beginnt beim Verbindungsversuch in der App. Sie enthält auch den Verbindungsaufbau und kann länger sein als die Zeit bis zur Entscheidung im MFA-Dienst.

Mit **Diagnose kopieren** übernimmst du die App-Version, den Fehlercode, den Verbindungsweg, den Schritt und die Dauer in die Zwischenablage. Konten, Adressen, Passwörter und der Meldungstext werden dabei ausgelassen. Bei gespeicherten Servern führt **Anmeldung prüfen …** zurück zur Auswahl der Zugangsdaten. Das Öffnen des Dialogs löst keine weitere Anmeldung aus.

| Code | Was das RD-Gateway meldet | Was du prüfen kannst |
| --- | --- | --- |
| RDP-19 | Zugriff verweigert | Berechtigungen prüfen und den Versuch anhand der Uhrzeit mit dem Gateway- und MFA-Protokoll abgleichen. Eine Ablehnung, eine unbeantwortete Anfrage und ein unerreichbarer MFA-Dienst können dieselbe Meldung auslösen. |
| RDP-20 | Rechtzeitige Antwort fehlt | Keine alte Anfrage bestätigen. Bei bereits erteilter Freigabe den Weg der Antwort bis zum Gateway prüfen lassen. |
| RDP-21 | Keine Verbindung zum Ziel | Zieladresse, Freigabe und Erreichbarkeit vom Gateway aus prüfen lassen. Blieb die MFA-Anfrage aus, auch den Weg zum Anbieter prüfen. |

### Lange MFA-Freigaben am RD-Gateway

**MFA bestätigt, aber der Desktop fehlt?** Die App wartet auf die Antwort des RD-Gateways. Bestätige nur die aktuelle, selbst ausgelöste Anfrage. Eine Freigabe am Telefon kann beim Netzwerkrichtlinienserver (NPS) angekommen sein, während das Gateway bereits aufgehört hat, auf die Entscheidung zu warten. Eine längere Wartezeit am Client allein hilft in diesem Fall nicht.

Für die Administration gibt es ab 1.1.9 unter **Gateways → MFA bestätigt, aber kein Desktop? → PowerShell-Skript speichern** das [Skript RdGatewayMfa.ps1](RdGatewayMfa.ps1). Die App exportiert ausschließlich das mitgelieferte Skript. Sie führt es nicht aus und ändert kein Gateway.

1. Ordne im Sicherheitsprotokoll des zentralen NPS und des lokalen Proxys die Ereignisse 6272 (Freigabe) bzw. 6273 (Ablehnung) anhand von Zeit und Konto dem jeweiligen Versuch zu. Prüfe am Gateway unter **TerminalServices-Gateway → Operational** die Verbindungsentscheidung 200 bzw. 201 sowie die Ressourcenfreigabe 300 und den Kanal 302. Bei bestehendem Kanal auch das Ziel prüfen.
2. Prüfe bei zentraler RD-CAP die [RADIUS-Zeiten der Remoteservergruppe](https://learn.microsoft.com/en-us/entra/identity/authentication/howto-mfa-nps-extension-rdg). Im Test waren Antwort- und Wiederholungsfrist jeweils 60 Sekunden. Das Skript verändert diese Einstellungen nicht.
3. Fehlt trotz bestätigter NPS-Entscheidung bei längerer MFA das Gateway-Ereignis, prüfe die Wartezeit des Gateway-Dienstes. Der folgende Ablauf gilt für **Windows Server 2025, Build 26100**. Der Wert `IasTimeout` ist nicht öffentlich dokumentiert. Die Wirkung wurde auf dem [Testsystem](../VALIDATION.md#windows-119-am-18-dezember-2026) gemessen. Vor einer Übernahme auf anderen Systemen zuerst in der eigenen Testumgebung prüfen.

#### Am Gateway prüfen

Das Skript prüfen und in einer lokalen PowerShell auf dem Gateway starten. Ohne Argument liest es nur den Ist-Zustand. Der Installationsordner der App und die Zugangsdaten werden nicht benötigt.

```powershell
.\RdGatewayMfa.ps1
.\RdGatewayMfa.ps1 -Action Apply -WhatIf
```

Der Eintrag liegt in der 64-Bit-Registrierung unter `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\TerminalServerGateway\Config\Core`. Notiere insbesondere `Before.Present`, Typ und Wert. Im Labor fehlte der Eintrag zunächst. Der getestete Wert ist **DWORD 75000 dezimal**. Die Messung spricht für Millisekunden. Mit dem Wert 75 schlug bereits eine kurze Freigabe fehl. Das Skript überschreibt keine abweichende Konfiguration.

#### Im Wartungsfenster anwenden

Ein Dienstneustart kann alle Gateway-Verbindungen trennen. Sichere einen unabhängigen Verwaltungszugang, beende aktive Sitzungen und arbeite lokal mit administrativen Rechten. Führe nach erfolgreicher Änderung (`Changed = True`) den Dienstneustart getrennt aus. Die normale AD-Anmeldung, MFA, CAP, RAP und Zertifikatsprüfung bleiben erforderlich.

```powershell
.\RdGatewayMfa.ps1 -Action Apply
```

```powershell
Restart-Service -Name TSGateway
Get-Service -Name TSGateway
.\RdGatewayMfa.ps1
```

Prüfe mit einem Testkonto die Freigabe erst nach mindestens 45 Sekunden, die Eingabe am Ziel, die Ablehnung und den Abbruch. Kontrolliere beim Trennen für jeden geöffneten Kanal (302) den Abschluss (303). Eine längere Wartezeit kann mehr gleichzeitig wartende Anfragen verursachen. Die Fristen des jeweiligen MFA-Anbieters und des NPS gelten weiterhin.

#### Zurücknehmen

Nur wenn der Eintrag ursprünglich fehlte und durch den obigen Schritt gesetzt wurde, kann `RestoreDefault` den getesteten DWORD-Wert wieder entfernen. Prüfe erneut den Status und starte den Dienst bei einer Änderung im Wartungsfenster neu.

```powershell
.\RdGatewayMfa.ps1 -Action RestoreDefault -WhatIf
.\RdGatewayMfa.ps1 -Action RestoreDefault
```

### Anzeige und Trennung

**Anzeige bricht beim Wiederverbinden ab.** Bei [SetErrorInfo 0x11](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-rdpbcgr/a21a1bd9-2303-49c1-90ec-3932435c248c) meldet der Server einen Startfehler des Anzeigetreibers. Teste eine feste Größe, etwa 1280 × 720, und prüfe am Ziel die Systemereignisse zu `RdpIdd.dll`. Eine getrennte Windows-Sitzung kann ungespeicherte Arbeit enthalten. Die App meldet sie deshalb nicht eigenständig ab.

**Trennung kontrollieren.** Gleiche jeden geöffneten Kanal (302) mit seinem Abschluss (303) ab. Prüfe getrennt davon die HTTPS-Verbindungen am Gateway mit `Get-NetTCPConnection -LocalPort 443`. Bei `CloseWait` hat die Gegenstelle den Datenstrom beendet. Prüfe, ob der betreffende Eintrag auch nach der ausstehenden MFA-Entscheidung bestehen bleibt. Ein offener TCP-Eintrag allein belegt keinen aktiven RDP-Kanal.

## Am Remotedesktop arbeiten

Ab 1.1.7 gilt beim Öffnen eines Tabs keine gemeinsame Zeitgrenze für den Start des RDP-Moduls, die Gateway-Freigabe und die Anmeldung am Ziel. Nach fünf Sekunden zeigt der Tab die bisherige Wartezeit an. Bei einem Gateway-Profil erinnert er an mögliche MFA-Anfragen. Der Hinweis erscheint unabhängig davon, ob der Anbieter bereits eine Anfrage gesendet hat.

Falls keine Antwort kommt, kannst du **Abbrechen** wählen. Auch beim Sperren des Tresors oder Schließen des Tabs wird ein laufender Versuch verworfen. Ein verspätet gestarteter Helfer erhält dann keine Anmeldedaten. Die Netzwerkfristen bleiben getrennt. Für den TCP-Aufbau setzt die App zehn Sekunden. Im stabilen Linux-Paket ab 1.1.11 und unter Windows ab 1.1.8 gelten bis zu 120 Sekunden pro HTTP- oder Protokollantwort beim Aufbau des Gateway-Tunnels. Diese Frist endet mit dem Aufbau und begrenzt die laufende Sitzung nicht. Das Gateway und der MFA-Dienst können eigene, kürzere Fristen haben.

Pro gespeichertem Server kann ein Tab geöffnet sein. Insgesamt sind bis zu sechs interne RDP-Sitzungen gleichzeitig möglich. Klicke in das Bild, um die Tastatur an diesen Desktop zu richten. **Sitzung → Strg+Alt+Entf** sendet die Tastenkombination an das Ziel.

- **Vollbild** oder **F11** vergrößert die Ansicht. Über **Fenster** oder erneut **F11** kehrst du zurück.
- **Bildschirme → Automatisch anpassen** fordert nach dem Vergrößern oder Verkleinern des Fensters eine passende Auflösung an. Beim Start und bei der Wiederverbindung wartet die App zunächst auf das erste Bild und anschließend fünf Sekunden, damit der Server seinen Anzeigetreiber initialisieren kann. Währenddessen skaliert der Tab lokal. Stimmt die Auflösung bereits, entfällt die Anforderung. Bei einer Sitzung mit einem Monitor lässt sich die Anpassung über **Sitzung → An Fenstergröße anpassen** umschalten. Ohne Unterstützung für Display Control skaliert der Organizer das Bild lokal. Als feste Startgrößen stehen 1280 × 720 und 1920 × 1080 bereit.
- **Zwei Monitore · je 1280 × 720** beantragt zwei nebeneinander angeordnete virtuelle Monitore beim Server. **Beide**, **Links** und **Rechts** wechseln zwischen dem Gesamtbild und den jeweiligen Hälften im selben Fenster. Unterstützt der Server nur eine zusammenhängende Arbeitsfläche, zeigen die Tasten deren Hälften. Die App verteilt keine Fenster automatisch auf physische Bildschirme.
- **Teilen** zeigt bei zwei verbundenen RDP-Tabs sofort beide Desktops. Bei mehr als zwei Tabs wählst du über **Teilen …** den zweiten Desktop. **Anordnung** bietet **Nebeneinander**, **Untereinander** und **Seiten tauschen**.
- Die Umrandung und der Hinweis **Aktiv** zeigen, welchen Desktop du bedienst. Ein erster Klick auf die andere Seite wählt sie nur aus. Klicke erneut ins Bild, um dort zu arbeiten. **Einzeln** vergrößert die gewählte Seite. Die andere Sitzung bleibt verbunden.

**Sitzung → Bei Netzabbruch einmal neu verbinden** ist freiwillig und nur mit gespeichertem Serverzugang verfügbar. Nach einem erkannten Transportabbruch der aktiven Sitzung wartet die App drei Sekunden. Mit **Abbrechen** kannst du den Neuversuch verhindern. Ein einzelner erneuter Verbindungsaufbau verbraucht die Freigabe. Die App wiederholt keine abgewiesene Anmeldung. Manuell eingegebene Passwörter werden für diesen Zweck nicht aufbewahrt.

**Trennen** beendet den Tab. Tresorsperre, Wechsel des Arbeitsbereichs und Beenden der App schließen die internen Verbindungen. Auf dem Ziel können die Programme nach einer Trennung weiterlaufen. Melde dich auf dem Ziel ab, wenn du dort die Windows-Sitzung beenden möchtest.

### Mehrere Sitzungen verwalten

Im **Schnellzugriff** der Startseite öffnet ein Klick auf den Server die Details. Ein Doppelklick oder die Schaltfläche daneben verbindet dich. Wenn bereits eine Sitzung läuft, springst du in den offenen Tab. Bei mehreren Sitzungen bevorzugt die Startseite das Standardprotokoll des Servers.

Im **Serververzeichnis** zeigt ein Monitor mit Zahl die laufenden Sitzungen. Ein Klick darauf öffnet den Tab oder eine Auswahl. Über das Kontextmenü des Servers kannst du ebenfalls zu einer Sitzung wechseln.

**Sitzungen** in der Tableiste öffnet die Übersicht. Das geht auch mit **Strg+Umschalt+O** unter Linux und Windows oder **Cmd+Umschalt+O** auf dem Mac außerhalb des RDP-Vollbilds. Suche nach Server, Tabname, Gruppe oder Protokoll. Wähle den Treffer mit den Pfeiltasten und drücke die Eingabetaste. Alternativ findest du **Offene Sitzungen** in der globalen Suche.

- **Anheften** im Rechtsklick-Menü stellt einen Tab nach vorn. In der Übersicht übernimmt das Stecknadelsymbol dieselbe Aufgabe. **Loslösen** hebt die Markierung auf.
- Öffne **Tabname und Gruppe …** per Rechtsklick oder wähle den Stift in der Übersicht. Gib beispielsweise „Protokoll“ und „Wartung“ ein und wähle **Speichern**. Unter **Auswählen …** findest du auch Gruppen geschlossener Tabs. Um einen eigenen Namen oder eine Zuordnung zu entfernen, leere das jeweilige Feld und speichere erneut. Der Servername bleibt sichtbar.
- Für gespeicherte Server merkt sich die App Name und Gruppe getrennt nach Arbeitsbereich und Protokoll. Beim nächsten Verbinden erscheinen sie automatisch wieder, auch nach einem Neustart. Öffnest du mehrere SSH-Tabs auf demselben Server, erhält jeder seinen eigenen Platz. Schließt du den ersten Tab, behält der zweite seinen Namen. Der nächste Tab bekommt den ersten freien Platz.
- Die Zuordnungen liegen verschlüsselt auf diesem Gerät. Sie bleiben bei einem Wechsel der Tresorpassphrase erhalten. Andere Teammitglieder sehen sie nicht. Portable Sicherungen enthalten sie ebenfalls nicht. Bei einer RDP-Schnellverbindung ohne gespeichertes Ziel gelten die Angaben nur bis zum Schließen. Auch das Anheften endet mit dem Tab. Nach dem Entsperren oder einem Neustart stellst du die Verbindung selbst her.
- **Andere trennen …** lässt den gewählten Tab offen. **Gruppe trennen …** betrifft alle Tabs der gewählten Gruppe. Bei allen gemeinsamen Aktionen bleiben angeheftete Tabs offen. Über **Trennen …** oder einen Mittelklick auf den einzelnen Tab kannst du auch eine angeheftete Sitzung nach Bestätigung schließen.
- Die Suchfilter ändern den Umfang der gemeinsamen Aktionen nicht. Prüfe vor dem Bestätigen die Liste. Hat sich zwischenzeitlich eine Sitzung geändert, musst du die Auswahl erneut prüfen. Beim Sperren, Arbeitsbereichswechsel und Beenden werden auch angeheftete Sitzungen geschlossen.
- Während einer SFTP-Übertragung bleibt das Trennen betroffener SSH-Sitzungen gesperrt. Warte laufende SSH- und VNC-Verbindungsversuche ab oder brich sie im Verbindungsfenster ab. Eine RDP-Aufnahme musst du vor dem Verwalten beenden.
- **Nur ansehen** sperrt für diesen RDP-Tab die lokale Weiterleitung von Maus, Tastatur und Zwischenablage. Das Bild bleibt sichtbar. Die Einstellung ändert keine Berechtigungen auf dem Server. Bei geteilter Ansicht gilt sie für den ausgewählten Tab.
- Mit **Sitzung → Tastenkombination senden** erreichst du am Ziel den Task-Manager, den Fensterwechsel, den Desktop und den Explorer. **Strg+Alt+Entf** steht direkt im Sitzungsmenü.
- Unter Linux ab 1.1.11 findest du dort auch **Ausführen öffnen · Win+R** und **Escape · Esc**. So sendest du die Tasten gezielt an den aktiven Remotedesktop, auch wenn Linux sie lokal abfängt. Nach der Auswahl erhält der Desktop den Tastaturfokus zurück. Der Klick zum Schließen des Menüs bleibt lokal.

### Text einmalig übertragen

1. Prüfe den lokalen Inhalt der Zwischenablage und das Ziel. Aktiviere das gewünschte Eingabefeld auf dem Remotedesktop.
2. Wähle **Sitzung → Text einmalig einfügen …** und bestätige die angezeigte Gegenstelle.
3. **Einmal einfügen** überträgt die aktuelle Textzeile als Unicode-Tastatureingabe. Es sind höchstens 1024 Zeichen ohne Steuerzeichen und Zeilenumbrüche zulässig. Je nach Zielprogramm kann die Eingabe sichtbar sein.

Eine dauerhafte Zwischenablagefreigabe gibt es nicht. Der Remotedesktop kann die lokale Zwischenablage weder lesen noch beschreiben. Dateien, Laufwerke, Drucker und Audio werden nicht umgeleitet.

### Bildschirmfoto speichern

Wähle in der ungeteilten Gesamtansicht **Sitzung → Bildschirmfoto speichern …**. Bestätige deine Berechtigung und wähle einen privaten Speicherort. Das nächste vollständige Bild des ausgewählten Remotedesktops wird als **unverschlüsselte PNG-Datei** gespeichert. Auch sichtbare Zugangsdaten können darauf erscheinen. Vorhandene Dateien bleiben unverändert.

Beim Wechsel der Sitzung, bei einer Auflösungsänderung, einer Trennung oder nach fünf Sekunden ohne vollständiges Bild verfällt der Auftrag. Die App erzeugt keine automatische Bildserie und kopiert das Bild nicht in die Zwischenablage.

### Aufnahme und Datenschutz

Öffne die Einzelansicht des vollständigen Desktops und wähle **Sitzung → Bildschirm aufnehmen …**. Bestätige für genau diese Sitzung, dass du zur Aufnahme berechtigt bist und die erforderlichen Einwilligungen eingeholt hast. Wähle anschließend einen neuen Dateinamen an einem privaten Speicherort.

**Die GIF-Datei ist unverschlüsselt und liegt außerhalb des Tresors.** Sie kann alle sichtbaren Informationen einschließlich Passwörtern und personenbezogener Daten enthalten. Vermeide während der Aufnahme vertrauliche Eingaben und öffentliche oder automatisch synchronisierte Ordner. Lösche die Datei, sobald sie nicht mehr benötigt wird. Bestehende Dateien werden nicht überschrieben.

Die App zeichnet nur die Bildfläche des gewählten Remotedesktops ohne Ton auf, mit bis zu zwei Bildern pro Sekunde. **Stopp** zeigt die verstrichene Zeit und beendet die Aufnahme. Sie endet auch beim Wechsel der Sitzung, beim Teilen der Ansicht, bei einer Auflösungsänderung, beim Sperren, bei einer Trennung oder nach spätestens zehn Minuten. Ab rund 128 MiB schließt der Encoder die Datei automatisch. Eine Wiederverbindung startet keine neue Aufnahme.

## Bauen

Beachte die [Hinweise zu Herkunft und Nachbau](PROVENANCE.md). Führe die folgenden Befehle im Projektstamm aus. Für dynamische Auflösungswechsel benötigt der RDP-Helfer den FreeRDP-Client mit den Kanälen `drdynvc` und `disp`. Der Helfer lädt nur den Kanal für die Bildschirmsteuerung. Builds ohne diese Erweiterung unterstützen die Startauflösung, lokale Skalierung und die anfängliche Mehrmonitoranforderung.

### Linux

**Stabiles Paket ab 1.1.11.** Lege die beiden festgelegten Quellarchive `FreeRDP-3.34.2.tar.gz` und `openssl-3.5.10.tar.gz` in ein eigenes Verzeichnis. Verwende die [Werkzeugkette für das Linux-Paket](../../README.md#aus-dem-quellcode-bauen) mit GCC, Binutils, CMake, Ninja, Perl, Make, pkg-config, `patch`, OpenSSL 3 samt Kommandozeilenprogramm und den Entwicklungsdateien von zlib. Übergib den absoluten Pfad zum Verzeichnis mit den Archiven.

```bash
ITOP_RDP_INPUTS=/pfad/zu/den/quellarchiven bash native/scripts/build-linux.sh --stable-candidate
```

Der [Build des RDP-Moduls](build-linux-stable.sh) prüft die Quellarchive, wendet den [Gateway-Patch](freerdp-3.34.2-rdg-close.patch) an und bindet FreeRDP, FreeRDP-Client und WinPR 3.34.2 statisch ein. Aus dem OpenSSL-Archiv werden nur die Header für die Binärschnittstelle verwendet. Das Zielsystem stellt OpenSSL 3 (`libssl.so.3` und `libcrypto.so.3`), zlib (`libz.so.1`) und glibc ab 2.34 bereit. Eine separate FreeRDP-Installation entfällt. Der Paketbau nimmt das Modul als Ressource in `Organizer.Backend` auf. Dadurch bleiben die 19 Dateinamen mit dem Aktualisierer aus 1.1.2 kompatibel. Ein Update oder eine Wiederherstellung tauscht Backend und RDP-Modul gemeinsam aus.

Beim ersten Entsperren prüft ein kurzer Testprozess die Bibliotheken. Linux benötigt dafür ein zugängliches `/proc` und muss die Ausführung aus einem versiegelten `memfd` zulassen. Falls das fehlschlägt, bleiben interne Sitzungen deaktiviert. Eine alte Datei namens `itop-rdp` neben dem Backend wird ignoriert. Nach Installation der Systembibliotheken die Anwendung neu starten.

Der Integrationstest verwendet dieselbe lokale Testumgebung wie `test_shadow.py`. Er vergleicht den laufenden Prozess mit der Prüfsumme des eingebetteten Moduls. Die Option `--decoy` benötigt zusätzlich `libseccomp.so.2`. Sie prüft einen alten Helfer im Programmordner und blockiert die Versiegelung per `F_ADD_SEALS` in einem separaten Testprozess. In diesem Fall muss der Tresor ohne internes RDP zugänglich bleiben.

```bash
paket=native/output/linux/IT-Organizer-Pro
python3 native/rdp/test_embedded.py "$paket" --decoy \
  --worker-sha256 "$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["rdpWorkerSha256"])' "$paket/BUILD-INFO.json")"
```

**Entwicklungsvorschau.** Für den optionalen Helfer werden ein C-Compiler, Python 3, pkg-config und die Entwicklungsdateien von FreeRDP und WinPR ab 3.33.0 innerhalb der Serie 3 benötigt. Auf Fedora stellen `freerdp-devel` und `libwinpr-devel` die Header bereit. Die Vorschau bindet die Bibliotheken dynamisch ein. Auf dem Zielrechner müssen die passenden Laufzeitbibliotheken verfügbar sein.

```bash
pkg-config --modversion freerdp3 winpr3
ITOP_RDP=1 bash native/scripts/build-linux.sh
python3 native/rdp/test_tls.py --worker native/output/linux/IT-Organizer-Pro/itop-rdp
```

Der Entwicklungsbuild ohne `--stable-candidate` erkennt die Entwicklungsdateien automatisch. `ITOP_RDP=1` verlangt das Modul ausdrücklich. `ITOP_RDP=0` erzeugt ein Archiv ohne Modul. Ein bereits vorhandener Ausgabeordner kann zusätzliche Dateien behalten. Zum Vergleichen ein frisches `ITOP_OUTPUT_ROOT` wählen.

### macOS

**Portables Modul für macOS.** Zusätzlich zur [Mac-Werkzeugkette](../README.md#lokaler-build-unter-macos) brauchst du CMake, Ninja, Perl, Make und den Befehl `openssl`. Lade die beiden festgelegten Quellarchive in einen eigenen Ordner. Du kannst einen vorhandenen Ordner mit den gleichen Archiven wiederverwenden.

```bash
inputs="$(mktemp -d)"
curl -fLsS https://codeload.github.com/FreeRDP/FreeRDP/tar.gz/f7bb5b712d625c4213db35ec2b3d2688cf971ff7 -o "$inputs/FreeRDP-3.34.2.tar.gz"
curl -fLsS https://github.com/openssl/openssl/releases/download/openssl-3.5.10/openssl-3.5.10.tar.gz -o "$inputs/openssl-3.5.10.tar.gz"
ITOP_RDP_INPUTS="$inputs" bash native/scripts/build-macos.sh --stable-candidate
npm start
```

Der Build prüft beide SHA-256-Werte und bindet FreeRDP, WinPR und OpenSSL statisch in den Helfer ein. Auf dem Ziel-Mac genügt die vollständige App. `RDP-BUILD.json` nennt die Bibliotheken, die Prüfsumme des signierten Helfers und die Versionen. [Herkunft und Tests](PROVENANCE.md#macos)

Für die Vertrauensprüfung verwendet das portable Modul den OpenSSL-Zertifikatsbestand mit `/etc/ssl/cert.pem` als Standarddatei. Ein ausschließlich im macOS-Schlüsselbund hinterlegtes Unternehmenszertifikat reicht für ein internes RD-Gateway unter Umständen nicht aus. Lass in diesem Fall die Zertifikatskette und den verwendeten CA-Bestand durch die Administration prüfen.

**Weitere Buildvarianten.** Ohne Quellordner verwendet die App den externen Client. Mit `ITOP_RDP=0` lässt sich das interne Modul auch bei gesetztem Quellordner abschalten. Für die dynamisch verknüpfte Entwicklungsversion setze `ITOP_RDP=1` und lasse `ITOP_RDP_INPUTS` frei. Dafür müssen FreeRDP und WinPR ab 3.33 innerhalb der Serie 3 über `pkg-config` auffindbar sein. Diese Variante benötigt dieselben Bibliotheken auf dem Ziel-Mac.

### Windows x64

Für die paketierbare Vorschau den [Windows-Nachbau](PROVENANCE.md#nachbau-auf-fedora-45-x64) verwenden. `native/rdp/build-windows.sh` prüft die Eingaben, baut OpenSSL 3.5.10 und FreeRDP/WinPR 3.34.2 mit Display Control und stellt den Helfer mit sechs DLLs und den Lizenztexten bereit. Die DLLs gemeinsam mit dem Helfer aktualisieren. Keine DLLs aus anderen installierten RDP-Programmen übernehmen.

Die Windows-Zertifikatsprüfung nutzt den lokalen Vertrauensspeicher, die Serverauthentifizierung und die [SSL-Richtlinie der CryptoAPI](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certverifycertificatechainpolicy). Die [Kettenprüfung](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certgetcertificatechain) kombiniert `CERT_CHAIN_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT` mit `CERT_CHAIN_REVOCATION_CHECK_CACHE_ONLY`. Die optionale Beschaffung weiterer Zertifikate bleibt ebenfalls auf den lokalen Speicher beschränkt.

## Sitzungsablauf

Das verschlüsselte Profil enthält Referenzen auf getrennte Passwort-Einträge für Ziel und Gateway, einen optionalen SHA-256-Fingerabdruck und eine Bindung an die Endpunkte. Die Authentifizierung erfolgt per NLA. Ein hinterlegter Fingerabdruck muss auch dann passen, wenn das Zertifikat sonst vertrauenswürdig ist. Für das Gateway ist eine gültige Vertrauenskette erforderlich.

Der Prozess verwendet ausschließlich anonyme Standard-Ein- und Ausgabepipes. Er öffnet keinen lokalen Serverport. Aufrufe über MCP sind nicht vorgesehen. Alle Ganzzahlen sind Little Endian.

- Unter Windows sendet die App ab 1.1.5 zuerst `CRL1`. Ein älterer Helfer lehnt diese Kennung als unzulässige Feldlänge ab. Der neue Windows-Helfer prüft den Widerruf auch bei älteren Clients ohne diese Kennung. Der plattformübergreifende Vorspann umfasst die vier ASCII-Bytes `RDP2` und vier 16-Bit-Werte für Breite, Höhe, Monitoranzahl und Display Control. Ältere Clients dürfen diesen Vorspann weglassen. Dann werden nur vollständige Bilder übertragen. Es folgen neun UTF-8-Felder mit jeweils einer vorangestellten 32-Bit-Bytelänge und höchstens 65.536 Bytes. Die Reihenfolge ist Host, Dezimalport, Benutzer, Passwort, Fingerabdruck, Gateway-Host, Gateway-Port, Gateway-Benutzer und Gateway-Passwort.
- Eingaben bestehen aus vier 16-Bit-Werten für Typ, Flags, X oder Tastencode und Y. Typ 0 fordert ein Bild an, 1 sendet Mausereignisse, 2 Scancodes, 3 UTF-16-Codeeinheiten und 4 trennt die Verbindung. Typ 5 fordert ein geändertes Layout mit Monitoranzahl, Breite und Höhe an. Typ 0 mit Flag 1 fordert ein ganzes Bild für den Beginn einer Aufnahme an.
- Zu Verbindungsbeginn und auf jede Bildanforderung folgt ein Kopf aus drei 32-Bit-Werten. Typ 1 meldet die ausgehandelte Auflösung. Typ 2 liefert Breite, Höhe und RGBA-Pixel. Typ 3 signalisiert ein unverändertes Bild. Typ 4 liefert außerhalb von Windows 64 Hexadezimalzeichen für den Zertifikatsvergleich. Typ 5 meldet einen numerischen Fehler. Typ 6 liefert einen geänderten Bildausschnitt. Die zwei Werte nach dem Typ enthalten die vier 16-Bit-Werte X, Y, Breite und Höhe, gefolgt von RGBA-Pixeln dieses Rechtecks. Die Obergrenze beträgt 4 Millionen Pixel und 8192 Pixel pro Achse.

Ab 1.1.6 entwertet das Backend beim Schließen sofort die Sitzungskennung. Es liest eine bereits laufende Bildantwort zu Ende, verwirft die Pixel und sendet Kommando 4. Der Helfer signalisiert FreeRDP die lokale Trennung, damit es die [RDP-Trennanforderung](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-rdpbcgr/27915739-8f77-487e-9927-55008af7fd68) vor dem Abbau des Transports sendet. Ein erneutes Öffnen desselben Eintrags wartet auf den Prozessabschluss. Andere Tabs bleiben bedienbar.

Linux verwendet ab 1.1.11 denselben [FreeRDP-Patch](freerdp-3.34.2-rdg-close.patch) wie Windows, um auch den HTTPS-Transport zum RD-Gateway geordnet zu schließen. Der [Gateway-Test](../VALIDATION.md#linux-1111-am-18-dezember-2026) prüfte den RDP-Kanal und die zugehörigen TCP-Verbindungen getrennt.

Für einen offenen Kanal am HTTP-basierten RD-Gateway sendet das angepasste Modul die Anforderung `CLOSE_CHANNEL`. Es verarbeitet die restlichen Kontrollmeldungen und verwirft weitere Bilddaten, während es bis zu 1,2 Sekunden auf die Antwort oder das Transportende wartet. Danach gibt es den HTTPS-Transport frei. Eine lokale Bestätigung von `rdp-close` besagt, dass der Helfer regulär beendet wurde. Zur Kontrolle am Gateway die Ereignisse 302 und 303 sowie die aktiven Kanäle und TCP-Verbindungen gemeinsam prüfen.

Das angepasste Modul für Windows ab 1.1.10 und Linux ab 1.1.11 beendet die bis zu 250 ms lange Lesephase für den [WebSocket-Abschluss](https://www.rfc-editor.org/rfc/rfc6455.html#section-5.5.1), sobald beide Close-Nachrichten vorliegen. Erkennt es auf der zum Senden genutzten TLS-Verbindung bereits den Abschluss, sendet es darüber keine weiteren RDG-, HTTP- oder WebSocket-Nachrichten. Die [TLS-Schlussmeldung](https://www.rfc-editor.org/rfc/rfc8446.html#section-6.1) bleibt erhalten. Hat ein TCP-Vermittler seine Gegenseite schon geschlossen, kann er beim Weiterleiten noch `Broken pipe` melden. Aus dieser Meldung allein lassen sich weder der Inhalt der verschlüsselten Daten noch der Anmeldestatus ableiten.

Reagiert der Helfer drei Sekunden lang nicht, beendet das Backend den Prozess und meldet das fehlgeschlagene Trennen. Ein bereits wartender Verbindungsversuch bricht ebenfalls ab. Prüfe in diesem Fall den Sitzungsstatus am Server und am Gateway, bevor du es erneut versuchst. Ab 1.1.8 schließt das Backend nach vollständiger Übergabe der Anmeldedaten bei einem Abbruch den Eingabekanal. Der Helfer erkennt das Ende während der Anmeldung und fordert FreeRDP zum Abbruch auf. Steht die HTTP-Verbindung schon, schließt das angepasste Modul den WebSocket oder den HTTP-Datenstrom auch vor der Kanalfreigabe. Bei einem Fehler am Ziel schließt es zusätzlich einen bereits geöffneten Gateway-Kanal. Die dreisekündige Grenze für das Beenden des Helfers bleibt bestehen.

Beim internen Aufruf `rdp-io` mit `binary: true` folgt auf die JSON-Antwort ein Block von exakt `payloadLength` Bytes. Die Oberfläche prüft Abmessungen und Grenzen und aktualisiert nur den betroffenen Texturbereich. Andere Antworten bleiben zeilenbasiertes JSON.

## Tests

Die Tests in `native/tests/RdpTests.cs` verwenden einen separaten Testprozess. `test_tls.py` prüft unter Linux die wirkliche Bibliothek mit temporären lokalen Zertifikaten und Loopback-Gegenstellen. Die [manuelle Abnahme](../MANUAL-ACCEPTANCE.md) beschreibt den zusätzlichen Test mit zwei Desktops und Gateway.

Der Linux-Test `test_shadow.py` benötigt Xvfb, `xvfb-run`, `xauth`, `xsetroot`, `xmessage`, `ss`, OpenSSL und `freerdp-shadow-cli`. Er startet einen eigenen virtuellen Desktop ohne TCP-Zugriff und einen NLA-Server auf der Loopback-Adresse. Das zufällige Testkonto und die temporären Zertifikate werden anschließend entfernt. Der Test prüft vollständige Bilder, kleine Bildausschnitte, unveränderte Bilder, Eingaben, Layout-Anforderungen, erzwungene Aktualisierung und den Abbruch eines laufenden Transports. Die tatsächliche Übernahme eines dynamischen Layouts setzt eine Gegenstelle mit Display Control voraus.

```bash
bash native/rdp/build.sh native/output/rdp-test
python3 native/rdp/test_tls.py --worker native/output/rdp-test/itop-rdp
python3 native/rdp/test_shadow.py --worker native/output/rdp-test/itop-rdp
dotnet run --project native/tests/Organizer.Tests.csproj -- --test-rdp
# Simulierte Freigabe und Ablehnung über das RD-Gateway nach 46 Sekunden
dotnet run --project native/tests/Organizer.Tests.csproj -- --test-rdp-slow
cargo test --locked --manifest-path native/frontend/Cargo.toml rdp
```
