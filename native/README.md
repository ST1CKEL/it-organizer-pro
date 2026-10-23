# IT-Organizer Pro – native Desktop-Ausgabe

C#/.NET 10 enthält die Daten- und Sicherheitslogik. Rust/egui stellt die native Oberfläche dar. Die Anwendung benötigt keinen Browser, keinen Webserver und kein Benutzerkonto. Es werden keine Beispieldaten angelegt.

## Start unter Linux

Archiv in einen dauerhaften Ordner entpacken und `IT-Organizer-Pro` starten. Die .NET-Laufzeit liegt im Paket. `install-launcher.sh` erstellt optional einen Eintrag im Anwendungsmenü (benötigt Python 3). Die App selbst benötigt kein Python. Linux benötigt einen grafischen Desktop mit OpenGL, X11 oder Wayland. Für Dateidialoge muss ein XDG-Desktop-Portal verfügbar sein; für System-Sperrereignisse `dbus-monitor`.

Diese Ausgabe verwendet ein eigenes Datenverzeichnis. Der bisherige Tauri-Arbeitsbereich wird weder geöffnet noch geändert. Unter Linux liegt der neue Bestand üblicherweise unter `~/.local/share/StickelbroeckLabs/ITOrganizerProNative/`.

## Einrichten und umziehen

1. Eine Master-Passphrase mit mindestens 12 Zeichen festlegen. Der Bestand beginnt vollständig leer.
2. Einen Server über Name und Adresse anlegen. Zugang, Sammlung und weitere Angaben bei Bedarf ergänzen.
3. Schlüssel, Passwörter/Tokens, Notizen, Anhänge und Git-Repositories dem Server zuordnen.
4. Unter Einstellungen eine verschlüsselte Komplettsicherung erstellen. Die Sicherungs-Passphrase sicher und getrennt aufbewahren.
5. Auf einem anderen System die Sicherung öffnen, Vorschau prüfen und eine neue Master-Passphrase festlegen. Die vollständige Wiederherstellung ersetzt den Zielbestand; die vorherige verschlüsselte Fassung bleibt als Wiederherstellungskopie erhalten.

Komplettsicherungen (`.itbackup`) und Serverpakete (`.itserver`) der bisherigen Ausgaben 0.3–0.6 werden gelesen. Das kleine Rust-Kompatibilitätsprogramm `itop-legacy-import` entschlüsselt ausschließlich das frühere age-Dateiformat. Neue Datenhaltung, Validierung und alle neuen Sicherheitsfunktionen laufen in C#. Schlüssel, die früher nur als Metadaten dokumentiert waren, bleiben solche: Die App erfindet weder Schlüsselmaterial noch Verbindungsnachweise.

Neue Sicherungen und Pakete verwenden ein eigenes versioniertes Format und können von der alten App nicht gelesen werden. Das Format ist unabhängig von Windows, macOS und Linux; Betriebssystempfade müssen nach einem Umzug angepasst werden. Die automatische Sicherung wird bei Wiederherstellung bewusst deaktiviert. KI-Freigaben werden nie übertragen.

## Funktionen

- Server und Sammlungen, Favoriten, Archiv, Suche, Vorlagen ohne Identitäten oder Zugangsdaten.
- Übersicht und Unterbereiche für SSH-Schlüssel, Zugänge, Dokumentation, Git, Wartung und Verlauf.
- Ed25519-Schlüsselerzeugung; Import von öffentlichen und privaten SSH-Schlüsseln, auch passphrasengeschützten; öffentliche Exporte und verschlüsselte Einzelpakete; lokale Rotation und Archivierung.
- Passwörter, API-Schlüssel und Tokens; zeitlich begrenztes Anzeigen und Kopieren. Die App löscht nach 30 Sekunden nur den selbst kopierten Inhalt, sofern er noch aktuell ist. Ein System-Zwischenablageverlauf kann eigene Kopien behalten.
- Notizen mit Archiv, Suche und verschlüsselten Anhängen; maximal 5 MB pro Anhang, insgesamt 20 MB. Der gesamte entschlüsselte Arbeitsbereich ist auf 40 MB begrenzt.
- Git-Zuordnungen mit Remote, Branch, Serverpfad, Schlüssel und separaten Zugangsdaten.
- Wiederkehrende Wartungs- und Zugangsprüfungen, Verantwortliche, lokaler Verlauf und KI-Zugriffsprotokoll.
- Einzelimport/-export mit Vorschau und Konfliktentscheidung; SSH-Konfigurationsimport ohne Ausführen von ProxyCommand, Includes oder anderen Direktiven.
- Vollständige verschlüsselte Sicherungen, automatische Sicherungen im entsperrten Zustand, Wiederherstellungskopie und unverschlüsseltes Notfallinventar ohne Geheimnisse.
- Heller und dunkler Modus, je Gerät gespeichert.

## SSH und KI-Freigaben

Vor einer SSH-Anmeldung muss der Host-Fingerprint über einen unabhängigen Zugang verglichen und bestätigt werden. Die App zeigt keinen erfundenen Online-Status.

Eine KI-Freigabe gilt für genau einen Server, einen gewählten Umfang und 1–60 Minuten. Der lokale MCP-Broker unterstützt `server_context`, feste Diagnosebefehle, Git-Status/-Historie dokumentierter Checkouts und `request_change`. Änderungen und Deployments benötigen die Einzelbestätigung des vollständigen Befehls in der App. Die App muss geöffnet und entsperrt bleiben. Sperren, Widerrufen oder Ablauf entzieht den Zugriff und bricht laufende SSH-Verbindungen ab. Ein bereits gestarteter entfernter Prozess lässt sich dadurch nicht zuverlässig rückgängig machen oder beenden.

Die App zeigt den MCP-Startbefehl zur Übernahme in Codex oder Claude Code. Der Client erhält keine privaten Schlüssel und keine allgemeinen Tresorabfragen. Die Verbindung nutzt eine lokale Named Pipe mit Beschränkung auf denselben Betriebssystembenutzer. Das Clientprofil ist ein kurzlebiger Berechtigungsnachweis und gehört nicht in Git, Chats oder geteilte Ordner. Dokumentation wird im freigegebenen Serverkontext sichtbar: dort keine unabsichtlich freizugebenden Geheimnisse notieren.

## Speicherung und Schutzgrenzen

Der komplette Arbeitsbereich wird mit AES-256-GCM authentifiziert verschlüsselt. Der Schlüssel wird mit PBKDF2-SHA256, 600.000 Iterationen und zufälligem Salt aus der Master-Passphrase abgeleitet. Neue Verschlüsselungen verwenden zufällige Nonces. Writes erfolgen über temporäre Datei, Flush und atomaren Austausch. Mutationen werden zuerst vollständig validiert. Dateiverweise und Exporte in den internen Datenordner werden abgewiesen.

Private Schlüssel werden nicht im normalen Oberflächen-Snapshot ausgegeben. Verwaltete C#-Strings können im Speicher nicht zuverlässig überschrieben werden; die Anwendung behauptet keine vollständige Speicherlöschung. Ein kompromittiertes Benutzerkonto oder Betriebssystem wird durch einen lokalen Tresor nicht abgesichert. Die Dateiverschlüsselung ersetzt keine vertrauenswürdige Geräteumgebung.

Die Inaktivitätssperre ist einstellbar. Unter Linux werden Bildschirm-Sperr- und Standby-Signale überwacht; eine fehlende Verbindung wird in Einstellungen angezeigt. Es gibt derzeit keinen Standby-Verzögerungsinhibitor. Auf Windows/macOS ist diese Systemereignisüberwachung noch nicht implementiert; die Inaktivitätssperre bleibt verfügbar.

Eine Änderung der Master-Passphrase verschlüsselt auch die lokale Wiederherstellungskopie neu. Bereits exportierte Sicherungen behalten ihre eigene bisherige Passphrase. Archivieren oder Entfernen lokaler Schlüssel widerruft keinen Eintrag in `authorized_keys` auf dem Server.

## Updates

Die native Ausgabe prüft ausschließlich `https://stickelbroeck.com/updates/it-organizer-pro/native.json` und die zugehörige Minisign-Signatur. Der bestehende Stickelbroeck-Veröffentlichungsschlüssel ist eingebettet. Downloads sind auf HTTPS und den Downloadpfad dieser Domain beschränkt; Weiterleitungen werden abgewiesen. Größe und SHA-256 werden gegen das signierte Manifest geprüft. Der neue Feed wird erst für eine veröffentlichte native Ausgabe angelegt. Bis dahin meldet die App, dass kein natives Update veröffentlicht wurde.

Das geprüfte Paket wird an einen gewählten Ort heruntergeladen. Die Installation erfolgt nach Schließen der App. Ein automatischer Austausch einer laufenden Installation ist nicht implementiert.

## Entwicklung und Prüfungen

- `dotnet run --project native/tests/Organizer.Tests.csproj` – Tresor, CRUD, Backups, Wiederherstellung, Migration, Pfadschutz und unabhängiger Minisign-Testvektor.
- `cargo test --locked --manifest-path native/frontend/Cargo.toml` – Formular-Datenerhalt und Exportoptionen.
- `python native/tests/network_test.py` – echter lokaler SSH- und MCP-Test; benötigt Paramiko und einen Debug-Backend-Build. Ausschließlich künstliche Schlüssel und temporäre Verzeichnisse.
- `native/scripts/build-linux.sh` – eigenständiges Linux-x64-Paket; benötigt .NET SDK 10 und Rust 1.98.1 oder neuer.
- `ui-test` ist ein ausdrücklich aktiviertes Rust-Testfeature für Bildschirmaufnahmen. Veröffentlichte Builds enthalten es nicht. Testdaten werden nie in einen Produktiv-Arbeitsbereich eingefügt.

Lokale Prüfungen ersetzen keine unabhängige Sicherheitsprüfung. Windows- und macOS-Builds sowie deren Signierung/Notarisierung müssen separat geprüft werden. Der bisherige stabile Download wird durch diesen Arbeitsstand nicht ersetzt.
