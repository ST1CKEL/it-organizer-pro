# Prüfstand – native Ausgabe 1.0.0

Stand: 23. Oktober 2026. Lokal geprüft auf Fedora 44, x86_64, grafische KDE-Sitzung. Die Tests arbeiten mit künstlichen Schlüsseln und temporären Verzeichnissen. Der vorhandene produktive Tauri-Tresor wurde nicht geöffnet oder verändert.

## Ergebnisse

- 44 C#-Integrationsprüfungen erfolgreich: leerer Start, Verschlüsselung der Metadaten, echte Ed25519-Schlüssel, Geheimnistrennung, Datenerhalt bei Bearbeitung, Anhänge, Git, Termine, Vorlagen, Paketimport, manipulierte/falsch entschlüsselte Backups, Restore, Passwortwechsel einschließlich Wiederherstellungskopie, Exportpfadschutz, automatische Sicherung und Altdaten-Konvertierung.
- 16 SSH/MCP-Integrationsprüfungen erfolgreich gegen einen lokalen Paramiko-Testserver: echter SSH-Handshake, unabhängig verglichener Fingerprint, Schlüsselanmeldung, MCP-Initialisierung und Umfang, verweigerte Werkzeuge, einzelne Schreibbestätigung, Einmaligkeit, Widerruf, sofortige Sperrbenachrichtigung an die Oberfläche und Sperren während einer blockierten SSH-Verbindung.
- 3 Rust-Formulartests erfolgreich: Erhalt verschachtelter Serverdaten, Export ohne private Daten als Voreinstellung, Passphrasenabgleich ohne Übertragen des Wiederholungsfeldes.
- 2 age-Kompatibilitätstests erfolgreich: tatsächlicher Prozess-/Pipe-Import, falsche Passphrase, manipulierte Datei und Ablehnung überhöhter scrypt-Kosten.
- Neue Update-Prüfung akzeptiert einen unabhängigen öffentlichen Minisign-Testvektor. Änderung von Inhalt oder signiertem Kommentar wird abgewiesen.
- Native Oberfläche auf dem Linux-Desktop gerendert: leerer Arbeitsbereich, Serveransicht, kleine Fenstergröße und Formulare sowie heller Sperrbildschirm. Screenshots liegen lokal unter `native/evidence/` und enthalten ausschließlich Testdaten.
- Das gebündelte Release-Backend wurde ohne DOTNET_ROOT geprüft: Start, echte Schlüssel, Sicherung, Altformat-Import über den mitgelieferten Helfer, Sperren/Entsperren und sauberes Beenden waren erfolgreich.
- Linux-Paket enthält Frontend, C#-Backend samt .NET-Laufzeit und age-Importprogramm. Kein WebView und kein laufender HTTP-Dienst.

## Abhängigkeitsprüfung

`dotnet list ... package --vulnerable --include-transitive` meldet keine bekannten verwundbaren Pakete aus der abgefragten NuGet-Quelle.

`cargo audit` meldet keine bekannten Schwachstellen, aber vier **Wartungshinweise**, die nicht ignoriert oder aus der Prüfung ausgeblendet werden:

- RUSTSEC-2026-0370, -0371 und -0372: `zvariant`, `zbus_names` und `zvariant_derive` sind in zbus 6 aufgegangen. Der aktuelle eframe/AccessKit-/rfd-Abhängigkeitsbaum verwendet noch zbus 5. Die Bildschirmleser- und Desktop-Portal-Unterstützung wurde nicht allein zum Unterdrücken dieser Meldung entfernt.
- RUSTSEC-2026-0374: `basic-toml` wird als Build-Abhängigkeit über die Lokalisierung des age-Kompatibilitätsprogramms eingebunden. Es verarbeitet dort Build-Konfiguration, keine importierten Nutzersicherungen.

Bei Updates dieser Bibliotheken erneut prüfen und auf die gepflegten Nachfolger umstellen. Es wurde keine neue Kryptografie implementiert: AES-GCM/PBKDF2 stammen aus .NET, Ed25519/Blake2b aus Bouncy Castle, SSH aus SSH.NET, age aus der bisherigen Rust-Bibliothek.

## Noch nicht nachgewiesen / Grenzen

- Keine manuelle Windows-/macOS-Prüfung. Die neue CI-Konfiguration baut diese Systeme separat; ein erfolgreicher Build ersetzt keine Bedien- und Systemintegrationstests.
- Keine Betriebssystem-Herausgebersignatur für Windows und keine Apple-Notarisierung. CI-Mac-Pakete erhalten lediglich eine Ad-hoc-Signatur.
- Kein Standby-Inhibitor unter Linux und noch keine Windows-/macOS-System-Sperrereignisse. Die Inaktivitätssperre ist vorhanden.
- Updates werden geprüft heruntergeladen und anschließend manuell installiert. Der native Update-Feed ist noch nicht veröffentlicht; der vorhandene stabile Download bleibt bestehen.
- Keine unabhängige externe Sicherheitsprüfung und kein Nachweis gegen ein bereits kompromittiertes Betriebssystem.
