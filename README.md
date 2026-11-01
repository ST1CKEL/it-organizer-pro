# IT-Organizer Pro

Die neue native Desktop-Ausgabe liegt in [`native/`](native/README.md): **C#/.NET 10 für das Backend, Rust/egui für die Oberfläche**, ohne HTML oder WebView. Sie startet leer, verwendet einen eigenen verschlüsselten Arbeitsbereich und kann Sicherungen der bisherigen App importieren.

Unter Linux: `native/output/linux/IT-Organizer-Pro/IT-Organizer-Pro` starten oder den Menüeintrag **IT-Organizer Pro Native** verwenden. Den Ordner erzeugt `native/scripts/build-linux.sh`; Laufzeit und Importmodul sind im Paket enthalten. Funktionsumfang, Systemwechsel und Grenzen stehen in der [nativen Anleitung](native/README.md), die Prüfungen im [Prüfstand](native/VALIDATION.md). Native Plattform-Builds laufen über [GitHub Actions](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/39966333305).

Das [Build-Ergebnis für Linux, Windows und beide Mac-Architekturen](docs/NATIVE-1.0.0-BUILD.md) dokumentiert Pakete, durchgeführte Prüfungen und noch offene Plattformtests.

Der Ausbau **1.1.0** ergänzt die serverzentrierte Arbeitsfläche, ein natives SSH-Terminal, VNC über SSH-Gateways und einen komfortableren Tresor. Bedienung und Formatwechsel: [native Anleitung](native/README.md). Tatsächlich ausgeführte Prüfungen und offene Plattformabnahmen: [Prüfstand](native/VALIDATION.md).

Die aktuelle **native Linux-Fluent-Vorschau 2026** steht auf [stickelbroeck.com zum Download](https://stickelbroeck.com/#it-organizer-pro), mit Prüfsummen und Prüfbericht. Sie ist ein Entwicklungsstand; gemeinsame Bestände und der vollständige 2026-Ausbau sind noch in Arbeit. [Bereitstellung und Nachweise](native/distribution/README.md).

## Automatische Prüfungen auf GitHub

Jeder Push auf `main` startet den Workflow **Main checks**, unabhängig von den geänderten Dateien. Er installiert die festgeschriebenen npm-Abhängigkeiten, prüft JavaScript-Syntax und Tests und bereitet die Desktop-Oberfläche vor. Anschließend ruft er den vorhandenen nativen Workflow auf: Backend-, Rust-, Migrations- und Verbindungsprüfungen sowie Paket-Builds und Laufzeitprüfungen für Linux x64, Windows x64 und macOS Intel/ARM. Der Workflow lässt sich auch manuell starten. Ein neuer Push beendet noch laufende Prüfungen des vorherigen Stands desselben Zweigs.

Status und Protokolle stehen unter [GitHub Actions](https://github.com/ST1CKEL/it-organizer-pro/actions/workflows/main-checks.yml). Die bisherigen Auslöser für native Änderungen auf den Entwicklungszweigen gelten weiterhin. Die gesonderten Vorschau- und macOS-GUI-Workflows behalten ihre bisherigen manuellen beziehungsweise gezielten Auslöser.

## Dokumentation der bisherigen Tauri-Ausgabe 0.6.0

Die folgenden Abschnitte beziehen sich auf die bisherige Architektur und ihre Dateiformate. Diese Installation sowie ihr Datenverzeichnis bleiben bei der nativen Neuentwicklung erhalten.

Lokale Desktop-App von [Stickelbroeck Labs](https://stickelbroeck.com/#it-organizer-pro). Server bilden das Verzeichnis; ihre Untermenüs zeigen Übersicht, Schlüssel, Zugänge, Dokumentation, Git, KI-Freigaben und Verlauf. Die App benötigt keinen Webserver. Nutzdaten werden nicht auf stickelbroeck.com hochgeladen; dort liegen Produktinformationen, Downloads und Updates.

## Starten

Unter Linux `output/linux/IT-Organizer-Pro` starten oder den eingerichteten Menüeintrag verwenden. Das Fedora-Paket heißt `IT-Organizer-Pro-0.6.0-1.x86_64.rpm`. Die derzeit gebauten Pakete sind für Linux x86_64 mit Fedora 44, GTK 3 und WebKitGTK 4.1 vorgesehen. Node.js ist zum Benutzen nicht erforderlich. Eine zweite Instanz aktiviert das vorhandene Fenster.

Für Windows x64 sowie macOS Intel und Apple Silicon ist ein separater, experimenteller Build-Workflow eingerichtet. Build-Status, Grenzen und Anleitung: [Windows-/macOS-Vorschau](docs/DESKTOP-PREVIEW.md). Eine manuelle Prüfung auf diesen Betriebssystemen steht noch aus. Das Sicherungsformat ist unabhängig vom Betriebssystem; auf dem Zielsystem wird zusätzlich eine passende App-Version benötigt. Der native SSH-/MCP-Broker und die Integration der Gerätesperre sind derzeit für Linux umgesetzt.

Beim ersten Start eine Master-Passphrase festlegen. Ein neuer Arbeitsbereich startet ohne Server, Schlüssel oder Beispieldaten. **Server hinzufügen** benötigt zunächst nur Name und Adresse; weitere Angaben lassen sich bei Bedarf aufklappen. **Sicherung wiederherstellen** bleibt am Sperrbildschirm verfügbar. Ein bereits vorhandener lokaler Katalog wird beibehalten; die Einrichtung weist darauf hin.

**Hell / Dunkel** lässt sich am Sperrbildschirm und oben im Arbeitsbereich umschalten. Ohne eigene Auswahl folgt die App der Systemeinstellung. Die gewählte Darstellung bleibt auf dem Gerät gespeichert.

Die Seitenleiste zeigt Server und ihre wichtigsten Bereiche. KI-Freigabe, Wartung und Verlauf stehen beim Server unter **Weitere Bereiche**; globale Termine, KI-Freigaben, Klärung und Schlüssel unter **Weitere Werkzeuge**. **Mehr** beim Server enthält Verwaltung und Export. Serverdaten lassen sich in der Übersicht aufklappen.

## Master-Zugang und lokale Verschlüsselung

Eine zentrale Master-Passphrase entsperrt den Arbeitsbereich. Neue Passphrasen haben 12 bis 1.024 Unicode-Zeichen, höchstens 4.096 UTF-8-Bytes. Die Eingabe wird nicht normalisiert: Großschreibung, Leerzeichen und Unicode-Zeichen sind Bestandteil der Passphrase. Bereits vorhandene ältere Passphrasen bleiben beim Entsperren kompatibel.

Der Arbeitsbereich besitzt einen zufällig erzeugten Verschlüsselungsschlüssel. Die Master-Passphrase schützt diesen Schlüssel mit age-Passwortverschlüsselung. Katalog, vorherige Katalogfassung, private Schlüssel, Hostschlüsselbestätigungen, Zugriffsprotokolle, Anhänge und Einstellungen werden verschlüsselt gespeichert. Entschlüsselte Inhalte werden im laufenden Prozess verarbeitet. Private SSH-Schlüssel gelangen nicht in die Oberfläche.

**Einstellungen → Sicherheit** bietet einen Passphrasenwechsel und eine Sperrzeit von 1, 5, 15, 30 oder 60 Minuten ohne Aktivität. Beim Wechsel wird der Arbeitsbereichsschlüssel neu geschützt; vorhandene Exporte behalten ihre bisherigen Export-Passphrasen. Unter Linux überwacht die App zusätzlich Gerätesperre und Standby. Die Einstellungen zeigen an, ob die jeweiligen Systemsignale verfügbar sind. Wenn die Überwachung auf einer Sitzung nicht verfügbar ist, die App vor dem Verlassen manuell sperren.

Sperren verwirft entschlüsselte Tresor- und Sicherungsvorschauen und widerruft KI-Freigaben. Eine Master-Passphrase kann nicht zurückgesetzt werden. Mit einer lesbaren Komplettsicherung lässt sich der Arbeitsbereich über den Sperrbildschirm wiederherstellen, auch wenn der bisherige Tresor oder Katalog beschädigt ist.

Ersteinrichtung und Migration schreiben Master-Zugang, Tresor und Metadaten über ein gemeinsames Wiederherstellungsjournal. Eine unterbrochene Einrichtung wird vor dem nächsten Versuch auf den vorherigen Stand zurückgesetzt. Vorhandene Daten aus 0.3.1 werden beim erfolgreichen Entsperren migriert. Der bisher unverschlüsselte Katalog und dessen lokale Rückfallfassungen werden dabei in verschlüsselte Daten übernommen. Vorherige Installationen oder außerhalb der App angelegte JSON-Exporte werden dadurch nicht nachträglich verschlüsselt.

## Server, Schlüssel und Git

Der Stern neben einem Servernamen speichert ihn als Favorit. Favoriten erscheinen innerhalb ihrer Sammlung zuerst; Namen werden natürlich sortiert (apps-2 vor apps-10). In der Seitenleiste lassen sich Favoriten, Sammlung, Umgebung und Zugangsart kombinieren. Die Suche bezieht auch Rolle, Netzwerkhinweise, Notizen und Git-Konten ein. „Suche und Filter zurücksetzen“ zeigt wieder alle Server. Mit den Pfeiltasten durch das Serververzeichnis navigieren; Ctrl/Cmd+K fokussiert die Suche. Favoriten werden verschlüsselt gespeichert und mit Sicherungen übertragen.

Server mit Konto, Port, Protokoll, Sammlung und Schlüsselzuordnung erfassen. Git-Repositories besitzen Remote-URL, Checkout-Pfad auf dem Server, Branch, Konto und eigene Schlüsselzuordnung. Ein Git-Schlüssel erscheint auch unter den Schlüsseln des zugeordneten Servers. Zugangsdaten in Remote-URLs werden abgelehnt. HTTPS-Tokens, Passwörter und API-Schlüssel können im separaten Zugangstresor erfasst und einem Server sowie optional einem Git-Repository zugeordnet werden. Die App verwendet diese Werte nicht automatisch für SSH- oder Git-Befehle.

Private OpenSSH-Schlüssel liest das native Backend direkt über den Dateidialog, gegebenenfalls mit der vorhandenen Schlüssel-Passphrase. Öffentliche Schlüssel und SHA-256-Fingerprints werden aus dem Schlüssel berechnet. Abgeleitete Fingerprints sind in der Oberfläche schreibgeschützt. Zusätzlich lassen sich neue Ed25519-Schlüssel direkt im verschlüsselten Tresor erzeugen.

**Schlüssel rotieren** erzeugt einen neuen Schlüssel und zeigt alle betroffenen Server- und Git-Zuordnungen zur Auswahl. Den neuen öffentlichen Schlüssel anschließend selbst auf dem Zielserver bzw. beim Git-Anbieter hinterlegen und die Anmeldung prüfen. Die App ändert keine entfernten `authorized_keys`. Archivierte Schlüssel bleiben als Zuordnung sichtbar, können aber nicht für SSH-Prüfungen oder neue KI-Zugriffe verwendet werden und werden nicht für neue Zuordnungen vorgeschlagen. Bei verwendeten Schlüsseln muss diese Auswirkung ausdrücklich bestätigt werden. Wiederherstellen aus dem Archiv aktiviert die lokale Verwendung erneut. **Lokal entfernen** entfernt Zuordnungen, Metadaten und den privaten Anteil aus dieser App. Ein Widerruf auf Servern und bei Git-Anbietern bleibt eine gesonderte Aufgabe.

Der private Einzelexport ist passwortgeschütztes OpenSSH; öffentliche Schlüssel lassen sich als `.pub` exportieren. Gewöhnliche JSON-Pakete enthalten öffentliche Metadaten, Git-Zuordnungen und Notizen, jedoch keine privaten Schlüssel oder Anhänge. Beim JSON-Import werden gleiche Fingerprints zusammengeführt; Serverkonflikte lassen sich überspringen, als Kopie übernehmen oder vollständig ersetzen. Vor dem Ersetzen werden vorhandene und eingehende Notizen, Anhänge, Git-Zuordnungen und Verlaufseinträge gegenübergestellt; lokale Inhalte werden nicht automatisch zusammengeführt. Der Verlust bisheriger Inhalte benötigt eine eigene Bestätigung.

**Server exportieren** erstellt ein verschlüsseltes `.itserver`-Paket mit dem ausgewählten Server, seiner Dokumentation, Anhängen und den erforderlichen Schlüsselmetadaten. Private Schlüssel können eingeschlossen werden. Der Import zeigt Umfang und Konflikte vor der Übernahme an. Bestehende Server werden nur nach einer Gegenüberstellung der Inhalte und ausdrücklicher Bestätigung vollständig ersetzt. Gleiche Fingerprints werden vorhandenen Schlüsseln zugeordnet; Kennungen mit anderem Schlüsselmaterial erhalten neue IDs. Andere Server behalten dadurch ihre bisherigen Schlüsselzuordnungen.

SSH-Konfigurationsimporte unterstützen konkrete Host-Blöcke mit `HostName`, `User`, `Port` und `IdentityFile`. Wiederholte Blöcke desselben Hostnamens ergänzen fehlende Angaben; je Feld bleibt der erste ausdrücklich gesetzte Wert gültig. Includes, Muster, Match-Blöcke und ausführbare Direktiven werden nicht ausgeführt. Schlüsselpfade aus einer Konfiguration bleiben Hinweise, keine bestätigten Zuordnungen.

## Passwörter und Tokens

**Alle Zugänge** zeigt den Zugangstresor; beim Server finden sich passende Einträge unter **Zugänge** und **Git**. Geheimnisse liegen separat in `credentials.age`, mit demselben zufälligen Arbeitsbereichsschlüssel verschlüsselt wie der übrige Tresor. Listen enthalten nur Metadaten. **Anzeigen** blendet den Wert nach 15 Sekunden, beim Schließen und bei App-Sperre aus. **Kopieren** erfolgt im nativen Backend und räumt nach 30 Sekunden oder beim Sperren die Zwischenablage auf, sofern sie noch diesen Wert enthält. Zwischenablage-Verwalter können ältere Kopien behalten.

Ein leeres Geheimnisfeld beim Bearbeiten behält den bisherigen Wert. Entfernte Server- oder Git-Zuordnungen löschen keine geheimen Werte; verwaiste Einträge bleiben unter **Alle Zugänge** auffindbar und können neu zugeordnet werden. JSON-Exporte enthalten keine Einträge aus diesem Tresor. Komplettsicherungen enthalten alle Einträge; Serverpakete enthalten zugehörige Einträge nur bei aktivierter Option für private Schlüssel und Zugangsdaten. KI-Werkzeuge erhalten keine Passwort-/Token-Abfrage.

## Serverarchiv und Vorlagen

Beim Server **Mehr → Verwalten** öffnen. Archivieren erhält Dokumentation, Git-Zuordnungen, Termine und Tresoreinträge; vorhandene KI-Freigaben werden endgültig widerrufen. Im Filter **Bestand → Archivierte Server** lassen sich Server wiederherstellen. Für KI-Zugriff ist danach eine neue Freigabe erforderlich.

Duplizieren und Vorlagen übernehmen ausschließlich Grundeinstellungen wie Betriebssystem, Rolle, Dienste, Port und Sammlung. Zieladresse, SSH-Schlüssel, Zugangsdaten, Notizen, Git-Zuordnungen und Termine werden separat erfasst. Vorlagen lassen sich in den Einstellungen verwenden oder löschen und sind Teil des verschlüsselten Katalogs und der Komplettsicherung.

## Wartung und Zugangsprüfungen

Unter **Wartung** beim Server bzw. global unter **Termine** Aufgaben für Wartung, Zugangsprüfung oder Schlüsselrotation mit Fälligkeit und Verantwortlichem erfassen. Überfällige Aufgaben werden hervorgehoben. Erledigung wird im Serververlauf protokolliert; wiederkehrende Aufgaben erhalten einen neuen Termin ab dem Erledigungstag. Archivierte Server erscheinen nicht in der globalen Liste offener Termine. Rotationstermine sind eigene organisatorische Vorgaben, keine automatische Ablaufzeit normaler SSH-Schlüssel. Erinnerungen erscheinen in der App; es gibt keine Hintergrundbenachrichtigung bei geschlossener App.

## Wiederherstellungsübersicht

**Einstellungen → Sicherungen und Rückfallkopien** zeigt bis zu 100 bekannte manuelle/geplante Sicherungen, die vorherige Katalogversion und lokale Kopien vor einer Wiederherstellung oder Migration. Fehlende Dateien werden gekennzeichnet; andere Sicherungsdateien können manuell geöffnet werden. Sicherungen benötigen ihre Sicherungs-Passphrase, ältere vollständige lokale Rückfallkopien die damals gültige Master-Passphrase.

Vor dem Ersetzen werden Inhaltszahlen und gegenüber dem aktuellen entsperrten Katalog hinzugefügte, entfernte sowie geänderte Server, Schlüssel und Vorlagen gezeigt. Notizen und Git-Änderungen zählen als Änderung des zugehörigen Servers. Geheimnisse werden nicht als Differenz ausgegeben. Die vorherige Katalogfassung wird mit aktuellem Tresor und aktuellen Anhängen kombiniert; fehlende Schlüsselzuordnungen oder Anhänge führen zum Abbruch. Sehr alte lokale Rückfallkopien vor Einführung des zufälligen Arbeitsbereichsschlüssels benötigen eine portable Komplettsicherung. Lokale Kopien schützen nicht vor einem Datenträgerausfall.

## Verbindung prüfen

Unter **Verbindungsdetails → Hostschlüssel prüfen** fragt die App mögliche Hostschlüssel ab. Die Netzwerkantwort allein bestätigt keine Serveridentität. Den gewünschten Fingerprint über einen unabhängigen Zugang, etwa die Serverkonsole, vergleichen und erst danach in der App bestätigen. Diese Bestätigung wird verschlüsselt gespeichert und an Zieladresse und Port gebunden.

**SSH-Anmeldung testen** verwendet den tatsächlich zugeordneten privaten Schlüssel. Die Prüfung unterscheidet unter anderem fehlende oder geänderte Hostschlüssel, DNS-/Netzwerkprobleme, Zeitüberschreitung und abgelehnte Anmeldung. Sie berücksichtigt keine fremden SSH-Konfigurationen und nutzt keinen Passwort-Fallback. Die Verbindung benötigt die dokumentierten Netzwerkvoraussetzungen, etwa ein VPN. Andere Protokolle lassen sich dokumentieren; die native Anmeldeprüfung unterstützt SSH.

## Notizen und Anhänge

Notizen pro Server anlegen, bearbeiten, durchsuchen und archivieren. Das Archiv kann eingeblendet werden; archivierte Notizen lassen sich wiederherstellen. Anhänge werden mit dem Arbeitsbereich verschlüsselt gespeichert: höchstens 1 MiB pro Datei und 5 MiB insgesamt. Die App öffnet Anhänge nicht automatisch, sondern exportiert sie auf ausdrücklichen Wunsch über einen Dateidialog.

Komplettsicherungen und verschlüsselte Serverpakete enthalten Anhänge. JSON-Dateien übertragen keine Anhanginhalte oder lokalen Anhangreferenzen.

## Komplettsicherung und Systemwechsel

Unter **Einstellungen → Sicherungen → Sicherung erstellen** eine eigene Sicherungs-Passphrase vergeben. Die `.itbackup`-Datei ist vollständig mit age-Passwortverschlüsselung geschützt und enthält:

- den Katalog mit Servern, öffentlichen Schlüsseln, Git-Zuordnungen, Notizen, Archiven und Verlauf;
- private Tresorschlüssel und Dokumentanhänge;
- Zugriffsprotokoll, bestätigte Hostschlüssel und Sicherheitseinstellungen.

Mit **Sicherung prüfen** werden Entschlüsselung, Struktur, Schlüssel- und Anhangzuordnungen geprüft, ohne den Arbeitsbereich zu ersetzen. Die letzte erfolgreiche Sicherung mit Zeitpunkt und Ziel ist in den Einstellungen sichtbar.

Eine Sicherungsdatei auf das andere System übertragen und dort **Sicherung wiederherstellen** verwenden. Nach Eingabe der Sicherungs-Passphrase erscheint eine Vorschau. Erst **Datenbestand ersetzen** mit ausdrücklicher Bestätigung ersetzt die App-Daten. Dabei eine neue Master-Passphrase für den Zielarbeitsbereich festlegen. Die App erzeugt einen neuen Arbeitsbereichsschlüssel, verschlüsselt die übernommenen Daten neu und bleibt zunächst gesperrt. Eine Vorschau läuft nach fünf Minuten ab und wird auch beim Sperren verworfen.

Ein Wiederherstellungsjournal ermöglicht nach Abbruch die Rückkehr zum bisherigen Datenbestand. Vorherige Dateien bleiben verschlüsselt in lokalen `.restore-recovery-…`-Verzeichnissen erhalten; zu älteren gesicherten Arbeitsbereichen gehört die jeweilige damalige Master-Passphrase. Sicherungsdatei und Sicherungs-Passphrase getrennt aufbewahren.

Aktive KI-Freigaben und deren Berechtigungsdateien werden nicht übertragen. Clients auf dem Zielgerät neu verbinden und freigeben. App-Binärdateien, Betriebssystem-Schlüsselbund und externe Repository-Dateien gehören nicht zur Sicherung. Dokumentierte Checkout-Pfade bleiben als Angaben zum Server erhalten. Automatische Sicherungsziele und Zeitpläne nach einer Wiederherstellung neu einrichten.

### Automatische Sicherungen

Ein Zielverzeichnis, Intervall, Aufbewahrungsanzahl und eine Sicherungs-Passphrase festlegen. Die Passphrase wird ausschließlich im verschlüsselten Arbeitsbereich gespeichert. Sicherungen laufen nur, solange die App geöffnet und entsperrt ist. Eine im gesperrten Zustand fällige Sicherung wird nach dem Entsperren nachgeholt. Der Erfolg wird erst nach einer Prüfung der geschriebenen Datei vermerkt.

Die Aufbewahrungsregel entfernt nur ältere, automatisch erzeugte Sicherungen des jeweiligen Zeitplans. Manuell erstellte Dateien bleiben erhalten. Ein Ziel auf einem anderen Datenträger schützt zusätzlich vor dem Ausfall des App-Datenträgers. Für den späteren Systemwechsel wird weiterhin die Sicherungs-Passphrase benötigt.

## Codex und Claude Code freigeben

Beim Server **KI-Freigabe → Für KI freigeben** wählen. Voraussetzungen: SSH als Protokoll, ein echter privater Server-Schlüssel im Tresor und ein unabhängig geprüfter, in der App bestätigter Hostschlüssel. Ein Assistent prüft Voraussetzungen und führt über die Rechteauswahl zum gewählten Client. Standardmäßig ist nur lesende Diagnose ausgewählt. Er liefert einen kopierbaren CLI-Einrichtungsbefehl sowie die manuelle Konfiguration für Codex (`~/.codex/config.toml` bzw. `CODEX_HOME`) oder Claude Code (`~/.claude.json`, Benutzerkonfiguration). Erst das eigene Ausführen des Befehls ergänzt die Client-Konfiguration. Der lokale MCP-Test startet den echten App-Prozess, prüft Protokoll, Werkzeugliste und Autorisierung; er bestätigt weder die Anmeldung des externen Clients noch die SSH-Erreichbarkeit. Offizielle Konfiguration: [Codex MCP](https://learn.chatgpt.com/docs/extend/mcp?surface=cli), [Claude Code MCP](https://code.claude.com/docs/en/mcp).

Eine Freigabe gilt für einen Server/Client und ausgewählte Werkzeuge. Gewählte Laufzeiten von 5–60 Minuten werden durch die verbleibende App-Sitzung begrenzt. Eine spätere Verlängerung der App-Sitzung verlängert bestehende Freigaben nicht. Die zentrale Ansicht **KI-Freigaben** zeigt Server, Client, Rechte und Restzeit; dort können alle Freigaben gemeinsam widerrufen werden.

Die Verbindung verwendet stdio-MCP und einen lokalen geschützten Unix-Socket. Derselbe Server und Client behalten einen stabilen Konfigurationseintrag; eine erneute Freigabe ersetzt die bisherige. Die App muss geöffnet und entsperrt bleiben.

- `server_context`: dokumentierter Serverkontext ohne private Schlüssel.
- `ssh_diagnose`: fest vorgegebene lesende Diagnosebefehle.
- `git_inspect`: Status und letzte Commits am zugeordneten Checkout auf dem Server.
- `request_ssh_action`: Änderungen oder Deployments anfragen; jeder exakte Befehl benötigt eine eigene Bestätigung im App-Fenster. Abbruch, Ablauf oder Widerruf verhindern die Freigabe.

SSH prüft Hostschlüssel strikt, liest keine benutzerdefinierten SSH-Konfigurationen und verwendet weder Passwort-Fallback noch Agent-Forwarding. Private Schlüssel werden unter Linux über `memfd` bereitgestellt, ohne temporäre Klartext-Schlüsseldatei. Git-Remote-Schlüssel werden dokumentiert und nicht auf den Server weitergereicht. Ausgaben freigegebener Befehle gelangen zum KI-Client und können Betriebsdaten enthalten; Befehle entsprechend prüfen.

Das verschlüsselte Protokoll verknüpft Anfrage, Entscheidung und Ausführung über Vorgangskennungen und Befehlshashes. Es enthält keine privaten Schlüssel, Berechtigungstokens oder Befehlsausgaben. Pro Server lassen sich die zugehörigen Ereignisse ansehen und als unverschlüsselte JSON-Datei exportieren. Die Aufbewahrung ist auf 5.000 Ereignisse begrenzt. Speicherfehler werden sichtbar angezeigt. Das Protokoll ist kein manipulationssicheres Revisionsprotokoll.

Sperren, Neustart, Widerruf, Ablauf und Änderungen am freigegebenen Ziel machen die Berechtigung ungültig. Laufende lokale SSH-Verbindungen werden beendet; bereits auf dem Server abgekoppelte Hintergrundprozesse können weiterlaufen. Der Broker verhindert eine allgemeine Schlüsselabfrage durch KI-Clients. Er isoliert nicht gegenüber Schadsoftware unter demselben Betriebssystemkonto.

## Datenhaltung und Speicherfehler

Unter Linux standardmäßig `~/.local/share/de.it-organizer.pro/`, abhängig von `XDG_DATA_HOME`. Der genaue Katalogpfad steht in den Einstellungen. Verzeichnisrechte sind 0700, Dateien 0600. Verschlüsselte Dateien werden atomar geschrieben; die vorherige Katalogfassung bleibt verschlüsselt erhalten. Ein beschädigter Katalog wird nicht durch Beispieldaten ersetzt.

Die Statusleiste unterscheidet laufende, erfolgreiche und fehlgeschlagene Speichervorgänge. Überlappende Vorgänge können den Status neuerer Änderungen nicht zurücksetzen. Wartende Schreibaufträge aus einer gesperrten oder neu geladenen Sitzung werden verworfen. Ein fehlgeschlagener Speichervorgang wird dauerhaft mit einer Aktion zum erneuten Speichern angezeigt. Der neueste Katalog bleibt als verschlüsselter Entwurf im Prozess erhalten, auch über eine App-Sperre hinweg. Eine kurze, an die bisherige Sitzung gebundene Übergabe fängt das Zusammentreffen einer Gerätesperre mit einem bereits eingeleiteten Speichervorgang ab. Updates und ersetzende Importe werden bei Speicherfehlern angehalten.

**Wenn der Datenträger nicht beschreibbar ist, die App bis zum erfolgreichen Speichern geöffnet lassen.** Ein verschlüsselter Entwurf im Arbeitsspeicher übersteht keinen Prozessabbruch oder Stromausfall. Für die Rettung auf einen anderen Datenträger kann ein JSON-Katalog exportiert werden; diese Datei ist unverschlüsselt und enthält keine privaten Schlüssel oder Anhanginhalte.

## Downloads und Updates

Downloads stehen auf [stickelbroeck.com](https://stickelbroeck.com/#it-organizer-pro). Es gibt keinen gehosteten App-Arbeitsbereich.

Unter **Einstellungen → Updates → Nach Updates suchen** wird `https://stickelbroeck.com/updates/it-organizer-pro/latest.json` abgerufen. Installation erst nach Bestätigung. Der native Updater prüft die Ed25519/Minisign-Signatur einschließlich gebundener Versionsnummer. Zulässige Paketquelle ist ausschließlich `https://stickelbroeck.com/downloads/it-organizer-pro/`; Weiterleitungen auf fremde Quellen werden nicht verfolgt. Manifest und Paketdownload haben Größen- und Zeitgrenzen. Der Downloadfortschritt wird angezeigt und kann vor Beginn der Installation abgebrochen werden.

Linux RPM nutzt die native Paketinstallation mit Systembestätigung. Die entpackte Linux-App ersetzt ihre ausführbare Datei atomar in einem beschreibbaren App-Verzeichnis. Nicht beschreibbare Verzeichnisse führen zu einer Fehlermeldung. Nach erfolgreicher Installation startet die App neu und verlangt den Master-Zugang. Lokale App-Daten bleiben erhalten.

`npm run build` erzeugt Pakete, Signaturen, `SHA256SUMS` und das Update-Manifest unter `output/release/`. Der produktbezogene private Signierschlüssel liegt ausschließlich lokal unter `~/.local/share/it-organizer-release/updater.key` (0600). Für spätere Releases getrennt sichern und niemals veröffentlichen. Alternativ `TAURI_SIGNING_PRIVATE_KEY` auf eine Schlüsseldatei setzen. Der öffentliche Schlüssel ist in der Tauri-Konfiguration eingebettet.

Die frühere Web-Bereitstellung wurde stillgelegt. Quell- und Deployment-Dateien unter `web/` und `deploy/` bleiben als historische Referenz erhalten; sie werden nicht als Online-App veröffentlicht. Die Desktop-Oberfläche besitzt keinen Web-Backend-Fallback.

## Entwicklung und Prüfung

Node.js 22+, Rust sowie GTK-3-/WebKitGTK-4.1-Entwicklungsbibliotheken sind erforderlich. Abhängigkeiten sind in den Lockdateien festgehalten.

```bash
npm ci
npm run build
npm start
npm run check
npm test
npm run test:native
npm run smoke:native
```

`npm run dev` startet ohne Entwicklungs-Webserver. Die native Integrationsprüfung startet ein echtes Fenster mit einem isolierten temporären Datenverzeichnis. Sie prüft unter anderem Erststart, Master-Zugang und Passphrasenwechsel, Sperre, Navigation, Formulare, Notizarchive, Schlüsselverwaltung, Git-Zuordnungen, stdio-MCP, Einzelbestätigungen und Komplettsicherung. Screenshots und Ergebnis stehen unter `output/native-*.png` und `output/native-smoke.json`. Anschließend wird die Produktions-App ohne Testfunktionen gebaut.

Rust-Tests prüfen Verschlüsselung, Migration, Wiederherstellung, falsche Passwörter, Entwurfsrettung, Ressourcenlimits und tatsächliches SSH gegen einen temporären lokalen Test-sshd mit eigenen Testschlüsseln. Es werden dafür keine realen Serverzugänge verwendet. JavaScript-Tests prüfen Datenbeziehungen, sichere Importe, Unicode-Passphrasengrenzen und die Entwurfsübergabe beim Zusammentreffen von Speichern und Sperren.

Auf Linux-Systemen mit NVIDIA setzt die App standardmäßig `WEBKIT_DISABLE_DMABUF_RENDERER=1` gegen die hier beobachteten GBM-Renderfehler; explizit gesetzte Werte bleiben erhalten.
