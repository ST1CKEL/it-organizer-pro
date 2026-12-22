# Verteilung und Updates

## Version 1.2.2

[Pakete für alle vier Plattformen](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.2.2) · [SHA256SUMS](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.2/SHA256SUMS) · [Signatur der Prüfsummen](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.2/SHA256SUMS.minisig) · [Linux-Frontend-Quellen](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.2/IT-Organizer-Pro-1.2.2-linux-x86_64-frontend-sources.tar.gz)

Ältere Clients laden das signierte Paket bei KICO Dev. Version 1.2.2 fragt den [Labs-Katalog](https://stickelbroeck-labs.de/updates/v1/apps/it-organizer-pro) ab und akzeptiert die Paketadresse nur mit dem exakten HTTPS-Pfad unter stickelbroeck-labs.de/updates. [Installation und Umstieg](../README.md#version-121). Vor dem Entpacken die Prüfsummenliste und die Signatur des gewählten Archivs prüfen. Für Apple Silicon lauten die Befehle

```bash
minisign -VH -P RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg -m SHA256SUMS
minisign -VH -P RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg -m IT-Organizer-Pro-1.2.2-macos-aarch64.zip
```

Die signierten Kommentare müssen `it-organizer-pro 1.2.2 checksums` und `it-organizer-pro 1.2.2 macos aarch64` lauten. Die Mac-Pakete sind ad hoc signiert und nicht von Apple notarisiert. Windows verwendet das bisherige selbst ausgestellte Herausgeberzertifikat.

## Version 1.2.1

[Pakete für alle vier Plattformen](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.2.1) · [SHA256SUMS](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.1/SHA256SUMS) · [Signatur der Prüfsummen](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.1/SHA256SUMS.minisig) · [Linux-Frontend-Quellen](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.1/IT-Organizer-Pro-1.2.1-linux-x86_64-frontend-sources.tar.gz)

Der neue Sperrbildschirm mit Ping ist für Linux x86_64, Windows x64, macOS Apple Silicon und macOS Intel verfügbar. [Installation und Umstieg](../README.md#version-121). Vor dem Entpacken die Prüfsummenliste und die Signatur des gewählten Archivs prüfen. Für Apple Silicon lauten die Befehle

```bash
minisign -VH -P RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg -m SHA256SUMS
minisign -VH -P RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg -m IT-Organizer-Pro-1.2.1-macos-aarch64.zip
```

Die signierten Kommentare müssen `it-organizer-pro 1.2.1 checksums` und `it-organizer-pro 1.2.1 macos aarch64` lauten. Die Mac-Pakete sind ad hoc signiert und nicht von Apple notarisiert. Windows verwendet das bisherige selbst ausgestellte Herausgeberzertifikat.

## Version 1.2.0

[Pakete und Prüfsummen auf GitHub](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.2.0) · [KICO-Katalog](https://kico-dev.de/#it-organizer-pro) · [Umstieg und Geräteentsperrung](../README.md#umstieg-von-versionen-vor-120)

Die Archive für Linux x86_64, Windows x64, macOS Apple Silicon und macOS Intel tragen dieselbe Versionsnummer. Wähle die Datei für dein Betriebssystem und deine Prozessorarchitektur. Auf dem Mac das geprüfte ZIP entpacken, die bisherige App schließen und das vollständige App-Bundle ersetzen. Die Mac-Pakete sind ad hoc signiert und nicht von Apple notarisiert. Windows verwendet das bisherige selbst ausgestellte Herausgeberzertifikat.

Vergleiche vor dem Entpacken die SHA-256-Prüfsumme mit der veröffentlichten Prüfsumme. Prüfe zusätzlich die zugehörige Minisign-Signatur mit dem im Projekt hinterlegten öffentlichen Schlüssel. Für Apple Silicon lautet der Befehl beispielsweise

```bash
minisign -VH -P RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg -m IT-Organizer-Pro-1.2.0-macos-aarch64.zip
```

Der signierte Kommentar muss zum Paket passen. Für das Beispiel lautet er `it-organizer-pro 1.2.0 macos aarch64`. Sichere den Bestand vor der Migration. Bewahre die alte Sicherung auf, bis du die neue Komplettsicherung mit der Master-Passphrase erfolgreich geprüft hast.

### Geprüfte Downloads für 1.2.0

[SHA256SUMS](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.0/SHA256SUMS) · [Signatur der Prüfsummen](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.0/SHA256SUMS.minisig) · [Linux-Frontend-Quellen](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.0/IT-Organizer-Pro-1.2.0-linux-x86_64-frontend-sources.tar.gz) · [Prüfbericht](../VALIDATION.md#desktop-120-am-19-dezember-2026)

| Paket | SHA-256 |
| --- | --- |
| [macOS Apple Silicon](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.0/IT-Organizer-Pro-1.2.0-macos-aarch64.zip) | `f829bbc2345791574f47bf38f7bbbb9d11b5956ddb83a0ed3ad1dd3cf1060c98` |
| [macOS Intel](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.0/IT-Organizer-Pro-1.2.0-macos-x86_64.zip) | `24a785a79dc02e9661f997f70f7b2273d3eada69d3cc7057ffb8b6587c3026ff` |
| [Windows x64](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.0/IT-Organizer-Pro-1.2.0-windows-x86_64.zip) | `270ab9e5d10d4c829f3687fdceb80781a1f1588bf309155c60d5204e73ae2933` |
| [Linux x86_64](https://github.com/ST1CKEL/it-organizer-pro/releases/download/v1.2.0/IT-Organizer-Pro-1.2.0-linux-x86_64.tar.gz) | `e624d7d91d3602e5807a88c1d9a7b75698368523fcd76d69a361ce758cebb92e` |

## Linux x64 mit RDP · 1.1.11

[Version 1.1.11 auf GitHub](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.11-linux) · [KICO-Paket](https://download.kico-dev.de/it-organizer-pro/1.1.11/IT-Organizer-Pro-1.1.11-linux-x86_64.tar.gz) · [Prüfsummen](https://download.kico-dev.de/it-organizer-pro/1.1.11/SHA256SUMS-linux) · [Signatur der Prüfsummen](https://download.kico-dev.de/it-organizer-pro/1.1.11/SHA256SUMS-linux.minisig) · [Frontend-Quellen](https://download.kico-dev.de/it-organizer-pro/1.1.11/IT-Organizer-Pro-1.1.11-linux-x86_64-frontend-sources.tar.gz)

- **Ab 1.1.2** ist das Update auf 1.1.11 in der Linux-App vorgesehen. Vorher sichern und offene Sitzungen schließen. Unter **Einstellungen → App-Info → Nach Updates suchen** die Installation mit Neustart bestätigen. Für den ersten Download hat 1.1.2 fünf Minuten Zeit. Bei einem Zeitabbruch das vollständige Archiv herunterladen, überprüfen und in einen neuen Ordner entpacken. Den bisherigen Tresor mit demselben Benutzerkonto und der bisherigen Passphrase öffnen.
- **Bei 1.1.0** installiert der [einmalige Assistent](#linux-x86_64-112) zuerst 1.1.2. Anschließend in der neu gestarteten App noch einmal nach Updates suchen.
- **RDP** enthält FreeRDP und WinPR 3.34.2 mit einer Anpassung zum Schließen des Gateway-Kanals und der HTTPS-Verbindung. Linux benötigt glibc ab 2.34, OpenSSL 3 und zlib. Für Ziel und Gateway gelten die [Linux-Zertifikatsprüfungen](../rdp/README.md#zertifikate-und-rd-gateway). [Nachbau](../rdp/README.md#linux) · [Prüfstand](../VALIDATION.md)

Zur manuellen Prüfung alle sechs Linux-Dateien in einem Verzeichnis speichern. Die Signatur des Archivs lässt sich auch einzeln mit dem im Projekt hinterlegten öffentlichen Schlüssel prüfen.

```bash
pub=RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg
minisign -VH -P "$pub" -m IT-Organizer-Pro-1.1.11-linux-x86_64.tar.gz
minisign -VH -P "$pub" -m SHA256SUMS-linux && sha256sum --check SHA256SUMS-linux
```

### Paketbau für den Wechsel von 1.1.2

Der laufende Linux-Updater aus 1.1.2 lädt `System.IO.Pipes.dll` nach dem Austausch über den ursprünglichen Dateipfad. Er liest dabei 64.014 Bytes ab Position 17.449.033 des neuen Backends. Der [Paketbau](../scripts/build-linux.sh) mit `--stable-candidate` legt die aktuelle Bibliothek vor dem Signieren in dieses Lesefenster. [Die Prüfung](../scripts/linux-update-layout.py) vergleicht alle entpackten Inhalte mit der SDK-Ausgabe und prüft das Lesefenster der alten Version. Nur die Anordnung und die Kompression ändern sich. Der Updater ab 1.1.10 öffnet die Startbestätigung bereits vor dem Dateiaustausch.

Für spätere Pakete den direkten Wechsel nur mit dem veröffentlichten 1.1.2-Client prüfen. Falls eine neue Laufzeit nicht in dieses Fenster passt, muss KICO die alte Version zuerst auf das kompatible Paket 1.1.10 führen. Für 1.1.0 bleibt der frühere Schritt über 1.1.2 erhalten.

## Windows x64 mit RDP · 1.1.10

**Update in der App.** Sichere den Arbeitsbereich, speichere Änderungen und beende offene Verbindungen. Wähle in 1.1.4 bis 1.1.9 **Einstellungen → App-Info → Nach Updates suchen → Update installieren und neu starten**. Entsperre nach dem Neustart deinen Arbeitsbereich und kontrolliere die Version unter **App-Info**. Der Programmordner muss beschreibbar sein. Frühere Versionen erhalten nacheinander die benötigten Zwischenschritte über 1.1.3 und 1.1.4. Nach jedem Neustart erneut suchen.

**Neuinstallation.** Das vollständige [GitHub-ZIP](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.10) und das [KICO-ZIP](https://download.kico-dev.de/it-organizer-pro/1.1.10/IT-Organizer-Pro-1.1.10-windows-x86_64.zip) sind bytegleich. In einen leeren Ordner entpacken und `windows-x64/IT-Organizer-Pro/IT-Organizer-Pro.exe` starten. Die App verwendet eine installierte .NET 10 Runtime x64 ab 10.0.16 innerhalb der 10.0-Reihe oder die geprüfte Laufzeit im Benutzerprofil. Fehlen beide, lädt sie rund 37 MB direkt von Microsoft und prüft das Archiv und alle 193 Dateien. Die Laufzeit wird dabei nur für dieses Benutzerkonto eingerichtet.

**Wichtig für RDP im Tab** – Bereite vor dem Wechsel die [Zertifikate und aktuellen Sperrlisten](../rdp/README.md#zertifikate-und-rd-gateway) für Zielserver und Gateway vor. Ein Fingerabdruck kann einen fehlenden oder ungültigen Nachweis nicht ersetzen. Der Sperrbildschirm und die Startseite enthalten die neue Serverkatze Ping.

### Langsame Verbindungen und Abbruch

- Ab 1.1.4 erhält die App direkt das vollständige [Windows-Paket mit Prüfsummen](https://download.kico-dev.de/it-organizer-pro/1.1.10/SHA256SUMS). Für 1.1.10 gibt es kein separates Startpaket.

- Die installierte 1.1.3 begrenzt den ersten Paketdownload auf fünf Minuten. Deshalb liefert KICO bei diesem Wechsel zuerst ein signiertes Startpaket von 583.319 Bytes. Sollte bereits das scheitern, das vollständige ZIP für die Neuinstallation verwenden.
- Das Hauptpaket lädt anschließend ohne feste Gesamtdauer. Windows zeigt den Fortschritt an. Nach 90 Sekunden ohne Daten endet der Versuch. Bei Abbruch öffnet sich die geprüfte Sicherung von 1.1.3. Bei einem Fehler erscheint zuerst ein Hinweis. Mit **OK** öffnest du die Sicherung. Schließe diese und starte die App am bisherigen Ort, um den Download von vorn zu beginnen.
- Ab 1.1.4 entfällt auch für den ersten Paketdownload die feste Gesamtdauer. Ankommende Daten erneuern die 90 Sekunden für den Empfang. Wachsende Bytezähler erneuern die Wartezeit von 150 Sekunden für den Updateprozess. Die Katalogprüfung hat weiterhin 25 Sekunden Zeit. Nur ein vollständig geprüftes Paket und ein unverändert entsperrter Arbeitsbereich erlauben die Installation.

### Pakete und Signaturen ab 1.1.4

| Paket | Bytes | SHA-256 |
| --- | ---: | --- |
| [1.1.10 · Direktdownload und Update](https://download.kico-dev.de/it-organizer-pro/1.1.10/SHA256SUMS) | 27.963.399 | `b4f8c17a01677d60e7d806a0913a3aec94a21b3b84ecdd549699bf0b3f1b69f8` |
| [1.1.9 · Direktdownload und Update](https://download.kico-dev.de/it-organizer-pro/1.1.9/SHA256SUMS) | 27.940.415 | `752cd3080b09db1a6d918a5ebb2a58c227ba883503a2de8c4a46d89fa8f8c154` |
| [1.1.8 · Direktdownload und Update](https://download.kico-dev.de/it-organizer-pro/1.1.8/SHA256SUMS) | 27.934.456 | `3ec4acf61e4fcd6455cc8058ec4697d57e4cfcb6c5113f16d713c3d2931ea494` |
| [1.1.7 · Direktdownload und Update](https://download.kico-dev.de/it-organizer-pro/1.1.7/SHA256SUMS) | 27.938.286 | `bb8b183fd1a5d86c209ecd4dfabd960f23e85afbe7b9acb2b05c151d49349c20` |
| [1.1.6 · Direktdownload und Update](https://download.kico-dev.de/it-organizer-pro/1.1.6/SHA256SUMS) | 27.938.958 | `b58f564a80248ff30d9dc83ff7d3b16dc80e28f5b7a407c28dcd638063441492` |
| [1.1.5 · Direktdownload und Update](https://download.kico-dev.de/it-organizer-pro/1.1.5/SHA256SUMS) | 27.936.454 | `ac2a5cef69ba325d8062d5aec1283ef78d7b89543b6d4d8ac9fa289ad3bb11bd` |
| [1.1.4 · Vollständiges Paket](https://download.kico-dev.de/it-organizer-pro/1.1.4/manual/SHA256SUMS) | 27.925.516 | `4533939186ef1ff29840c3bc7ad53832274c325a14d89514a4a890f105c1d3ae` |
| [1.1.4 · Startpaket für die App](https://download.kico-dev.de/it-organizer-pro/1.1.4/SHA256SUMS) | 583.319 | `c07b3f06518e9441480adf3d4839334b1e64e96373cceee7b626033a1045ddb9` |

Für eine manuelle Prüfung das vollständige ZIP und die zugehörige `.zip.minisig` zusammen herunterladen. In PowerShell mit [Minisign](https://jedisct1.github.io/minisign/) prüfen.

```powershell
Get-FileHash -Algorithm SHA256 .\IT-Organizer-Pro-1.1.10-windows-x86_64.zip
minisign -VH -P RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg -m IT-Organizer-Pro-1.1.10-windows-x86_64.zip
```

Der signierte Kommentar lautet `it-organizer-pro 1.1.10 windows x86_64`. Die sechs EXE-Dateien und sechs DLLs tragen Authenticode-Signaturen mit RFC-3161-Zeitstempeln. Das selbst ausgestellte Herausgeberzertifikat hat den SHA-256-Fingerabdruck `9975d603f4b1dd1acea832c643bbf4b5f5dc9e8db695f10cdc49bd181b6cc611`. Windows kann vor einem unbekannten Herausgeber warnen. Das Zertifikat nicht als Stammzertifizierungsstelle installieren.

### Nachbau von 1.1.10

Den [Quellstand des Pakets](https://github.com/ST1CKEL/it-organizer-pro/tree/2734a7d9fb19a7f5d8fb24d4253afc98f4d6950c) auschecken, das [Windows-Modul](../rdp/PROVENANCE.md#nachbau-auf-fedora-45-x64) bauen und `bash native/scripts/build-windows-rdp.sh native/output/rdp-windows native/output/windows-1110` ausführen. Die Änderungen am Verbindungsabbau betreffen die Gateway- und WebSocket-Verarbeitung in FreeRDP. Die ausgelieferten sechs Programme und sechs DLLs sind zusätzlich signiert und mit Zeitstempeln versehen.

### Nachbau von 1.1.9

Den [Quellstand des Pakets](https://github.com/ST1CKEL/it-organizer-pro/tree/c8324e01517ff97843d4c753afa7fdac37f10f8b) auschecken, das [Windows-Modul](../rdp/PROVENANCE.md#nachbau-auf-fedora-45-x64) bauen und `bash native/scripts/build-windows-rdp.sh native/output/rdp-windows native/output/windows-119` ausführen. Das erneut gebaute RDP-Modul ist bytegleich mit dem unsignierten Modul aus 1.1.8. Die Oberfläche enthält das [PowerShell-Skript für das RD-Gateway](../rdp/RdGatewayMfa.ps1) als feste Datei. Die sechs Programme und sechs DLLs im veröffentlichten ZIP sind zusätzlich signiert und mit Zeitstempeln versehen.

### Nachbau von 1.1.8

Den [Quellstand des Pakets](https://github.com/ST1CKEL/it-organizer-pro/tree/5f226f8559569de47bf9badbf771e948ba6fce70) auschecken, das [Windows-Modul](../rdp/PROVENANCE.md#nachbau-auf-fedora-45-x64) bauen und `bash native/scripts/build-windows-rdp.sh native/output/rdp-windows native/output/windows-118` aufrufen. Das Modul enthält den angepassten FreeRDP-Code für den Aufbau und das Schließen von Gateway-Verbindungen. Die sechs Programme und sechs DLLs im veröffentlichten ZIP sind zusätzlich signiert und mit Zeitstempeln versehen.

### Nachbau von 1.1.7

Den [Quellstand des Pakets](https://github.com/ST1CKEL/it-organizer-pro/tree/9ff739f8afe49d82f49cbb8f45475f023e0328b4) auschecken und das [Windows-Modul](../rdp/PROVENANCE.md#nachbau-auf-fedora-45-x64) bauen. Danach im Projektverzeichnis `bash native/scripts/build-windows-rdp.sh native/output/rdp-windows native/output/windows-117` ausführen. Die beiden Builds des RDP-Moduls ergaben identische Bytes für den Helfer, die sechs DLLs und die Lizenzdatei. Die zwölf Programme und Bibliotheken des Release-ZIP wurden anschließend signiert und mit Zeitstempeln versehen.

### Nachbau von 1.1.6

Den [Quellstand des Pakets](https://github.com/ST1CKEL/it-organizer-pro/tree/7f97d2168604df9e1b08dc20b063d0a42d48b669) auschecken und das [Windows-Modul](../rdp/PROVENANCE.md#nachbau-auf-fedora-45-x64) bauen. Danach im Projektverzeichnis `bash native/scripts/build-windows-rdp.sh native/output/rdp-windows native/output/windows-116` ausführen. Die beiden unabhängigen Builds des RDP-Moduls ergaben identische Dateien für Helfer, Bibliotheken und Lizenztexte. Für das veröffentlichte ZIP wurden anschließend alle zwölf Programme und Bibliotheken signiert und mit Zeitstempeln versehen.

### Nachbau von 1.1.5

Den [Quellstand des Pakets](https://github.com/ST1CKEL/it-organizer-pro/tree/ce39164c7629f914ef3d301dc5d81e5f252ab9e5) auschecken. Zuerst das [Windows-Modul](../rdp/PROVENANCE.md#nachbau-auf-fedora-45-x64) mit den festgelegten Quelldateien und RPMs erstellen. Anschließend aus diesem Commit `bash native/scripts/build-windows-rdp.sh native/output/rdp-windows native/output/windows-115` aufrufen. Das Skript baut aus dem eingecheckten Stand. Die App enthält zwölf Programmdateien. Zum Vergleich mit dem signierten ZIP die Authenticode-Signaturen und Zeitstempel berücksichtigen. Die beiden RDP-Builds lieferten identische Bytes für den Helfer, die sechs DLLs und die Lizenzdatei.

### Nachbau des früheren Übergangs von 1.1.3 auf 1.1.4

Der [App-Quellstand](https://github.com/ST1CKEL/it-organizer-pro/tree/2ccb12d79bb8378bff707706aae9a70339d341ff) wird mit [build-windows-rdp.sh](../scripts/build-windows-rdp.sh), dem [geprüften RDP-Modul](../rdp/PROVENANCE.md) und dem Cargo-Feature `windows-runtime` gebaut. Das vollständige Paket enthält 23 Dateien. Die App verwendet bei Bedarf die private .NET-Laufzeit aus der bisherigen KICO-Installation.

Der [Starter](../bootstrap/main.rs) akzeptiert die drei veröffentlichten Originalstände von 1.1.3. Er prüft die Programme vor der Sicherung im Benutzerprofil und lässt das bisherige Backend den Start bestätigen. Das vorläufige Paket enthält für das vorgeschriebene Dateilayout fünf Hilfsprogramme, die mit Windows-Fehlercode 1618 enden, und sechs DLLs, die das Laden ablehnen. Der signierte Starter prüft Länge und SHA-256 des vollständigen Archivs vor dem Entpacken. Er prüft zusätzlich alle 23 Zieldateien und tauscht die Oberfläche zuletzt aus. Erst wenn das neue Backend den Arbeitsbereich mit Version 1.1.4 bestätigt, wird die Sicherung entfernt.

Für den Nachbau aus dem Tag `v1.1.4` ist die Git-Historie bis zum App-Quellstand erforderlich. Das [Bauskript](../scripts/build-kico-bootstrap.py) prüft das signierte Hauptpaket und dessen Begleitsignatur. Die Befehle `guard` und `guard-dll` erzeugen zunächst die temporären Programme. Der Schritt `build` prüft ihre signierten Gegenstücke und erzeugt den Starter. `package` prüft auch dessen Signatur und erstellt das Startpaket. Für die Paketprüfung die veröffentlichte ZIP-Datei und ihre Signatur in denselben Ordner legen.

```bash
ITOP_KICO_BOOTSTRAP_PAYLOAD=/pfad/IT-Organizer-Pro-1.1.4-windows-x86_64.zip python3 native/tests/kico_bootstrap_test.py
```

## Windows x64 mit RDP · 1.1.3

Die folgenden Angaben dokumentieren den früheren Übergang von 1.1.2 auf 1.1.3. Für einen Nachbau den [damaligen Quellstand](https://github.com/ST1CKEL/it-organizer-pro/tree/a6bbaa0cff9e320b1382837246a6ce3764db14db) verwenden.

**In Version 1.1.2 über KICO aktualisieren**

1. Offene Sitzungen beenden und unter **Einstellungen → Sicherungen** eine verschlüsselte Komplettsicherung anlegen.
2. Unter **Einstellungen → App-Info** auf **Nach Updates suchen** und anschließend auf **Update installieren und neu starten** klicken. Die App prüft die Signatur und installiert die neue Version einschließlich RDP. Ein separater Assistent ist dafür nicht erforderlich.
3. Nach dem Neustart den bisherigen Arbeitsbereich entsperren. In **App-Info** steht jetzt **1.1.3**.

Die App bevorzugt eine installierte .NET 10 Runtime x64 ab 10.0.16. Fehlt sie, lädt sie einmalig rund 37 MB direkt von `builds.dotnet.microsoft.com`, prüft das Archiv und alle 193 Dateien und legt sie unter `%LOCALAPPDATA%\StickelbroeckLabs\ITOrganizerProRuntime\10.0.16-x64` ab. Die App zeigt den Fortschritt im Hauptfenster an. Der Laufzeit-Download hat keine feste Gesamtdauer. Wenn 90 Sekunden lang keine Daten ankommen, bricht er ab. Für den Verbindungsaufbau gelten eigene Zeitlimits. Bei gesperrtem Microsoft-Zugriff kann die IT die [Laufzeit](https://dotnet.microsoft.com/de-de/download/dotnet/10.0) vorab installieren.

**Langsame Verbindungen und Abbruch**

- Nur das signierte Startpaket von rund 527 kB muss innerhalb von fünf Minuten eintreffen. Diese Grenze steckt in der bereits installierten 1.1.2. Falls selbst dieser Schritt scheitert, das [manuelle Paket](https://kico-dev.de/#it-organizer-pro) separat herunterladen.
- Vor der großen Übertragung sichert die App die geprüften Originalprogramme von 1.1.2 unter `%LOCALAPPDATA%\StickelbroeckLabs\ITOrganizerProRecovery`. Das bisherige Backend öffnet den Arbeitsbereich und bestätigt den Start. Bis dahin kann die alte App das Update zurückrollen.
- Das Hauptpaket von rund 28 MB lädt anschließend ohne feste Gesamtdauer. Windows zeigt den Fortschritt und erlaubt das Abbrechen. Nach 90 Sekunden ohne neue Daten bricht der Download ab. Verbindungsaufbau und lokale Einrichtung haben eigene Fristen.
- Bei Abbruch während eines der beiden großen Downloads öffnet sich die gesicherte 1.1.2. Für einen neuen Versuch diese schließen und die App über den bisherigen Installationspfad starten. Der unterbrochene Download beginnt von vorn. Die Sicherung wird erst entfernt, wenn das Backend der 1.1.3 erfolgreich geantwortet hat.
- Eine bereits installierte 1.1.3 benötigt dieses Übergangspaket nicht und erhält kein erneutes Update auf dieselbe Versionsnummer.

**Manuelle Installation**

Die [Windows-Ausgabe auf GitHub](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.3) enthält den RDP-Client, FreeRDP und WinPR 3.34.2 sowie OpenSSL 3.5.10 LTS. Für den Start wird die **[.NET 10 Runtime für Windows x64](https://dotnet.microsoft.com/de-de/download/dotnet/10.0)** ab 10.0.16 innerhalb der 10.0-Reihe benötigt. Wähle bei Microsoft unter „.NET Runtime“ den x64-Installer. Ein SDK ist nicht erforderlich.

**Neu installieren** — Das ZIP in einen leeren, beschreibbaren Ordner entpacken. Unter `windows-x64/IT-Organizer-Pro` die Datei `IT-Organizer-Pro.exe` starten. Alle Dateien zusammenlassen. Per Doppelklick auf einen RDP-Server oder über **RDP-Schnellverbindung** öffnet sich die Sitzung in einem Tab.

**Optional mit dem Assistenten von 1.1.2 wechseln**

1. Unter **Einstellungen → Sicherungen** eine verschlüsselte Komplettsicherung anlegen und die bisherige App schließen.
2. Von der [Release-Seite](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.3) diese drei Dateien mit ihren Originalnamen gemeinsam in einen separaten Ordner laden. Das ZIP bleibt geschlossen.
   - `IT-Organizer-Pro-1.1.3-windows-x86_64.zip`
   - `IT-Organizer-Pro-1.1.3-windows-x86_64.zip.minisig`
   - `IT-Organizer-Update-1.1.3.exe`
3. Den Update-Assistenten starten, die bisherige `IT-Organizer-Pro.exe` auswählen und das Update bestätigen. Der Assistent prüft die alte Installation, die Signatur und alle Paketdateien. Er startet anschließend die aktualisierte App. Bei einem fehlgeschlagenen Austausch versucht er, die ursprünglichen Dateien wiederherzustellen.
4. Den Arbeitsbereich wie gewohnt entsperren. Bei einer älteren Ausgabe oder einem veränderten Programmordner die neue Ausgabe separat installieren. Keine DLLs aus früheren Vorschauen übernehmen.

Das automatische Startpaket und das [KICO-Hauptpaket](https://download.kico-dev.de/it-organizer-pro/1.1.3/payload/IT-Organizer-Pro-1.1.3-windows-x86_64.zip) verwenden das Layout mit 14 Dateien. Beide tragen denselben Dateinamen wie das manuelle ZIP mit 23 Dateien. **Für den Assistenten ausschließlich das manuelle Paket verwenden.** Die [automatischen Prüfsummen](https://download.kico-dev.de/it-organizer-pro/1.1.3/SHA256SUMS), die [Prüfsummen des Hauptpakets](https://download.kico-dev.de/it-organizer-pro/1.1.3/payload/SHA256SUMS) und die [manuellen Prüfsummen](https://download.kico-dev.de/it-organizer-pro/1.1.3/manual/SHA256SUMS) haben eigene Signaturen.

**Technik und Quellcode**

- `native/scripts/build-kico-bootstrap.py` prüft die Signatur des Hauptpakets und baut das kleine Startpaket. In der Übergangsphase melden die vier zusätzlichen Programme „Installation läuft“ als Windows-Fehlercode 1618. Sie verarbeiten keine Anmeldedaten oder Befehle. Der Starter führt eine geprüfte Kopie aus `%LOCALAPPDATA%\StickelbroeckLabs\ITOrganizerProBootstrap` aus, damit Windows die bisherige Programmdatei freigibt.
- Der signierte Starter enthält die Länge und SHA-256 des Hauptpakets sowie die Prüfsummen aller Zieldateien. Er prüft das Archiv vor dem Entpacken, akzeptiert pro Ziel nur den bekannten Anfangs- oder Endzustand und tauscht die Oberfläche zuletzt aus. Dadurch kann ein unterbrochener Austausch am bisherigen Installationsort erneut gestartet werden. Die vollständige Oberfläche richtet anschließend neun zusätzliche RDP-Dateien aus dem signierten Originalpaket ein.
- Der [Quellcode der KICO-Ergänzung](https://download.kico-dev.de/it-organizer-pro/1.1.3/IT-Organizer-Pro-1.1.3-KICO-Quellcode.zip) enthält beide Bauanleitungen. Das Hauptpaket basiert auf dem Tag `v1.1.3` und `native/scripts/build-kico-113.py` mit der Option `kico-112`. Normale Builds benötigen diese Option nicht.
- Neu gebaute Clients aus `main` verwenden auch für den ersten Paketdownload ein erneuerbares Leerlauflimit von 90 Sekunden. Der Updateprozess wartet bei steigendem Bytezähler länger als sieben Minuten. Die Katalogprüfung bleibt auf 25 Sekunden begrenzt. Nur die vollständige Paketprüfung und eine unverändert entsperrte Sitzung erlauben die Installation. Diese Änderung im Quellcode wirkt sich nicht rückwirkend auf installierte Binärdateien aus.

Der Herausgeber verwendet ein selbst ausgestelltes Authenticode-Zertifikat. Windows kann eine Warnung zum unbekannten Herausgeber anzeigen. Vor dem Ausführen die [Signaturhinweise](https://github.com/ST1CKEL/it-organizer-pro/blob/v1.1.3/native/distribution/README.md) und die Prüfsummen beachten. Bei abweichenden Werten abbrechen.

### Signaturen prüfen

Alle sechs EXE-Dateien und sechs DLLs des GitHub-Pakets sowie der bytegleiche, separat benannte Backend-Assistent werden mit dem vorhandenen Herausgeberzertifikat von Martin Stickelbroeck signiert und mit RFC-3161-Zeitstempeln versehen. Der SHA-256-Fingerabdruck des DER-Zertifikats ist `9975d603f4b1dd1acea832c643bbf4b5f5dc9e8db695f10cdc49bd181b6cc611`. Das Zertifikat nicht als vertrauenswürdige Stammzertifizierungsstelle installieren.

Aus dem Downloadordner lassen sich in PowerShell die Werte mit den veröffentlichten SHA-256-Prüfsummen vergleichen. Mit [Minisign](https://jedisct1.github.io/minisign/) lässt sich die Signatur des gesamten ZIPs unabhängig vom Assistenten prüfen.

```powershell
Get-FileHash -Algorithm SHA256 .\IT-Organizer-Update-1.1.3.exe, .\IT-Organizer-Pro-1.1.3-windows-x86_64.zip
minisign -VH -P RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg -m IT-Organizer-Pro-1.1.3-windows-x86_64.zip
```

Der signierte Kommentar muss `it-organizer-pro 1.1.3 windows x86_64` lauten. Die Paketdatei `RDP-BUILD.json` enthält die SHA-256-Werte der signierten Moduldateien und die Referenzwerte der ursprünglichen Builds. Der bisherige Windows-Workflow mit 14 Dateien dient als Kontrollbuild. Für die Ausgabe mit 23 Dateien den [RDP-Bauablauf](../rdp/PROVENANCE.md) verwenden. Die gesonderte SignPath-Konfiguration ist `native/distribution/signpath-windows-rdp.xml`.

## Stabile Downloads

Wähle das Paket für dein Betriebssystem und deine Prozessorarchitektur im [KICO-Downloadkatalog](https://kico-dev.de/#it-organizer-pro). Der Update-Dienst nennt für jede Plattform die Version, die Archivadresse, die Dateigröße und den SHA-256-Wert. Dieselben Daten verwendet die Updateprüfung in der App.

| Plattform | Stabile Paketdaten |
| --- | --- |
| Linux x86_64 | [Version, Download und Prüfsumme](https://update.kico-dev.de/v1/apps/it-organizer-pro/latest?os=linux&arch=x86_64&channel=stable) |
| Windows x64 | [Version, Download und Prüfsumme](https://update.kico-dev.de/v1/apps/it-organizer-pro/latest?os=windows&arch=x86_64&channel=stable) |
| macOS ab 15, Apple Silicon | [Version, Download und Prüfsumme](https://update.kico-dev.de/v1/apps/it-organizer-pro/latest?os=macos&arch=aarch64&channel=stable) |
| macOS ab 15, Intel | [Version, Download und Prüfsumme](https://update.kico-dev.de/v1/apps/it-organizer-pro/latest?os=macos&arch=x86_64&channel=stable) |

Die folgenden Abschnitte dokumentieren einzelne Veröffentlichungen und ihre damaligen Prüfergebnisse.

## Linux x86_64 1.1.2

Version 1.1.2 installiert geprüfte Updates im vorhandenen Programmordner und startet die App mit demselben Arbeitsbereich neu. Unter **Einstellungen → App-Info** nach Updates suchen, offene Änderungen speichern und **Update installieren und neu starten** wählen. Die Installation läuft mit dem normalen Benutzerkonto. [Linux-Paket](https://download.kico-dev.de/it-organizer-pro/1.1.2/IT-Organizer-Pro-1.1.2-linux-x86_64.tar.gz) · [Prüfsummen](https://download.kico-dev.de/it-organizer-pro/1.1.2/SHA256SUMS)

Für den einmaligen Wechsel von 1.1.0 den signierten Assistenten herunterladen und im Downloadverzeichnis ausführen. Er verwendet standardmäßig `~/.local/opt/it-organizer-pro/IT-Organizer-Pro`. Bei einem anderen Installationsort kann der vollständige Pfad zur Programmdatei nach `--upgrade-from-1.1.0` angegeben werden. Nach der Paketprüfung fordert der Assistent zum Schließen der laufenden App auf, installiert 1.1.2 und öffnet sie wieder. [Update-Assistent für Linux 1.1.0](https://download.kico-dev.de/it-organizer-pro/1.1.2/IT-Organizer-Update-1.1.2-linux-x86_64) · [Minisign-Signatur des Assistenten](https://download.kico-dev.de/it-organizer-pro/1.1.2/IT-Organizer-Update-1.1.2-linux-x86_64.minisig)

```bash
chmod u+x ./IT-Organizer-Update-1.1.2-linux-x86_64
./IT-Organizer-Update-1.1.2-linux-x86_64
```

Beide Updatewege wurden unter Fedora 45 gegen den öffentlichen stabilen Kanal geprüft. Beim Wechsel von der veröffentlichten 1.1.0 startete der Assistent die neue Version im bisherigen Programmordner. Die verschlüsselte Bestandsdatei war danach bytegleich. In einem separaten Testclient mit Versionskennung 1.1.0 führte die neue In-App-Schaltfläche denselben Wechsel vollständig aus. Die ursprüngliche Passphrase öffnete den Testbestand mit derselben Server-ID.

## Windows x64 1.1.2

Die fünf Windows-Programme tragen die Authenticode-Signatur von Martin Stickelbroeck und je einen RFC-3161-Zeitstempel. Das KICO-signierte ZIP umfasst 51.906.887 Bytes und hat die SHA-256-Prüfsumme `144726d694bd29e1d5f38aac50e635356db76fc7f4658a63731bd1ed694bd51f`. Der stabile Windows-Kanal bietet 1.1.1 diese Version an und antwortet für 1.1.2 mit HTTP 204. [Windows-ZIP](https://download.kico-dev.de/it-organizer-pro/1.1.2/IT-Organizer-Pro-1.1.2-windows-x86_64.zip) · [Prüfsummen](https://download.kico-dev.de/it-organizer-pro/1.1.2/SHA256SUMS) · [Windows-Build](https://github.com/ST1CKEL/it-organizer-pro-windows/actions/runs/47650536669)

Der einmalige Update-Assistent erkennt die offene 1.1.1 und zeigt den Programmpfad zur Bestätigung an. Sein SHA-256-Wert lautet `ca55a53b4e5ce1c48889047a8089e3fc8da35546d94c19db94b5266b4c89f50f`. Die EXE entspricht bytegenau dem signierten Backend im Release-ZIP. Für künftige Windows-Updates bietet 1.1.2 unter **Einstellungen → App-Info** die Aktion **Update installieren und neu starten** an. [Update-Assistent für 1.1.1](https://download.kico-dev.de/it-organizer-pro/1.1.2/IT-Organizer-Update-1.1.2.exe)

Unter Windows 11 wechselte die veröffentlichte 1.1.1 mit dem separat gestarteten Update-Assistenten auf 1.1.2. In einem zweiten Durchlauf verwendete ein eigens gebauter Testclient mit Versionskennung 1.1.1 und dem neuen Updater den Knopf **Update installieren und neu starten**. Beide bezogen das signierte Paket aus dem öffentlichen stabilen Kanal. Die App startete jeweils am bisherigen Speicherort neu, öffnete denselben verschlüsselten Bestand mit der bisherigen Passphrase und bestätigte anschließend den aktuellen Versionsstand. [Testclient-Build](https://github.com/ST1CKEL/it-organizer-pro-windows/actions/runs/47650539289)

## Windows x64 1.1.1

Der Windows-Build enthält fünf Programme mit der Produktversion 1.1.1. Jedes trägt eine Authenticode-Signatur von Martin Stickelbroeck mit dem bereits für den signierten 1.1.0-Direktdownload verwendeten Zertifikat und einem RFC-3161-Zeitstempel. Das Zertifikat ist selbst ausgestellt. [Quellstand](https://github.com/ST1CKEL/it-organizer-pro-windows/commit/42fdd3ad2d71285c001b333a9676f9fc9ade5c51) · [Windows-Build](https://github.com/ST1CKEL/it-organizer-pro-windows/actions/runs/47646255972)

Das fertige ZIP umfasst 51.891.605 Bytes und hat den SHA-256-Wert `75c86d544c125bc7a91781479279ee74d6b123206516e7fe42a9d8fc6ffd3669`. Für den stabilen Kanal trägt es zusätzlich die KICO-Archivsignatur mit dem signierten Kommentar `it-organizer-pro 1.1.1 windows x86_64`. [Windows-ZIP](https://download.kico-dev.de/it-organizer-pro/1.1.1/IT-Organizer-Pro-1.1.1-windows-x86_64.zip) · [Prüfsumme](https://download.kico-dev.de/it-organizer-pro/1.1.1/SHA256SUMS)

Der stabile Windows-x64-Feed bietet Version 1.1.0 das Update an. Für Version 1.1.1 antwortet er mit HTTP 204. Linux x64 und macOS auf Intel und Apple Silicon erhalten weiter ihre plattformspezifischen Pakete der Version 1.1.0.

Im Live-Test unter Windows 11 lud die veröffentlichte Version 1.1.0 das Update über **Einstellungen → App-Info** und bestätigte Paketgröße, Prüfsumme und Herausgebersignatur. Nach dem Schließen der App und manuellen Entpacken des ZIPs öffnete 1.1.1 denselben verschlüsselten Arbeitsbereich mit der bisherigen Passphrase. ID, Name und Adresse des Testservers blieben erhalten. Die abschließende Updateprüfung meldete „Für dieses System ist keine neuere Ausgabe verfügbar.“ Windows bestätigte für alle fünf Programme den erwarteten Zertifikatfingerabdruck und einen gültigen Sectigo-Zeitstempel. Mit dem Standard-Vertrauensspeicher meldete Windows für das selbst ausgestellte Zertifikat `UntrustedRoot`.

## Stabiles KICO-Release 1.1.0 vom 5. Dezember 2026

Der KICO-Katalog und die Update-Funktion liefern pro Plattform dasselbe Archiv im Kanal `stable`. Der Updater prüft die Archivsignatur mit dem im Client hinterlegten öffentlichen Schlüssel. [Offizielle Produktseite](https://stickelbroeck.com/#it-organizer-pro) · [Downloadkatalog](https://kico-dev.de/#it-organizer-pro)

| Plattform | Download | SHA-256 |
|---|---|---|
| Linux x86_64 | [TAR.GZ](https://download.kico-dev.de/it-organizer-pro/1.1.0/IT-Organizer-Pro-1.1.0-linux-x86_64.tar.gz) | `692a1efcd5a664065f1cd8c745b0a368726fc1d25e094274d6ff16dd7c5786e1` |
| Windows x64 | [ZIP](https://download.kico-dev.de/it-organizer-pro/1.1.0/IT-Organizer-Pro-1.1.0-windows-x86_64.zip) | `172fe80b7ca28b07ad0ce2e1d357455915e3be6c1c690d704e330efd70abd7c9` |
| macOS 15 oder neuer, Apple Silicon | [ZIP](https://download.kico-dev.de/it-organizer-pro/1.1.0/IT-Organizer-Pro-1.1.0-macos-aarch64.zip) | `5a92be8cd2b2d10f017b51f6ed44382978444c70e6377c423a5109581b1b8e57` |
| macOS 15 oder neuer, Intel | [ZIP](https://download.kico-dev.de/it-organizer-pro/1.1.0/IT-Organizer-Pro-1.1.0-macos-x86_64.zip) | `fe991c42bea9ad830e9f8788721fd996bb76b07c9899e05c4d9db68742f2f7e1` |

Ein isolierter Testbuild mit Versionskennung 1.0.9 hat je Plattform das öffentliche Paket vollständig heruntergeladen und dessen Größe, SHA-256 und Herausgebersignatur geprüft. Die veröffentlichte Version 1.1.0 hat gemeldet „Für dieses System ist keine neuere Ausgabe verfügbar.“

Für Windows 1.1.0 gibt es zusätzlich einen Direktdownload. Seine fünf EXE-Dateien tragen eine Authenticode-Signatur von Martin Stickelbroeck mit selbst ausgestelltem Zertifikat. Das ursprüngliche KICO-Archiv für automatische Updates hat den in der Tabelle angegebenen Hash. [Windows-Direktdownload](https://download.kico-dev.de/it-organizer-pro/1.1.0/IT-Organizer-Pro-1.1.0-windows-x86_64-authenticode.zip) · [Signierrichtlinie und Zertifikat](https://github.com/ST1CKEL/it-organizer-pro-windows#code-signing-policy)

Windows 11 erkannte bei allen fünf EXE-Dateien das Herausgeberzertifikat und den Sectigo-Zeitstempel. In den Standard-Vertrauensspeichern war das selbst ausgestellte Zertifikat unbekannt (`UntrustedRoot`). Die separate Prüfung gegen den veröffentlichten Zertifikatfingerabdruck war erfolgreich. Bei einer Testkopie mit einem veränderten Byte meldete Windows `HashMismatch`.

Für Apple Silicon und Intel werden die macOS-Apps ohne Apple Developer ID und ohne Apple-Notarisierung angeboten. Der Paketbau versieht die Apps mit einer lokalen Ad-hoc-Signatur und prüft diese vor dem Packen. Beide ZIP-Archive erhalten zusätzlich die KICO-Updatesignatur.

## Ein natives Update für KICO vorbereiten

Der native Updater erwartet die App-ID `it-organizer-pro` im Kanal `stable`. Das Werkzeug `prepare-kico-release.py` erstellt lokal einen Release-Ordner mit den geprüften Archiven und den Katalogdaten der Ausgabe. Es verwendet den im Projekt hinterlegten öffentlichen Herausgeberschlüssel. Benötigt werden Python ab 3.10 und das Paket `cryptography`. [Öffentlicher KICO-Katalog](https://update.kico-dev.de/v1/apps) · [KICO-Schnittstellen](https://update.kico-dev.de/.well-known/kico-update-server)

1. Baue die neue Version mit dem nativen Paketbau. Der lokale Linux-Build liefert ein TAR.GZ mit `BUILD-INFO.json`, der plattformbezogene CI-Build ein ZIP mit `build-status.json`. Mit `package-ci.py PLATTFORM --stable-candidate` kennzeichnet der Paketer ein ZIP als Kandidaten für den stabilen Kanal. Die Versionsnummer im Archiv muss der angekündigten Version entsprechen. Für macOS übernimmt die Release-Vorbereitung die Mindestversion aus der signierten `Info.plist`.
2. Signiere die fertigen Archivbytes in der Signierumgebung mit dem bestehenden Herausgeberschlüssel. Der signierte Kommentar lautet exakt `it-organizer-pro VERSION OS ARCH`. Für Linux x64 beispielsweise `minisign -S -s /pfad/zum/herausgeberschluessel -m linux-x64.tar.gz -t 'it-organizer-pro 1.2.0 linux x86_64'`. Die Signatur darf als vierzeilige Minisign-Datei oder als deren Base64-Darstellung vorliegen. [Minisign-Anleitung](https://jedisct1.github.io/minisign/)
3. Bereite die geforderten Plattformen zusammen vor. Jede Plattform erhält genau ein Archiv für Download und Updater. Derzeit erzeugt das Projekt Pakete für `linux x86_64`, `windows x86_64`, `macos x86_64` und `macos aarch64`.

```bash
python3 native/distribution/prepare-kico-release.py \
  --version 1.2.0 --notes 'Überarbeitetes Serververzeichnis' \
  --artifact linux x86_64 linux-x64.tar.gz linux-x64.tar.gz.minisig \
  --artifact windows x86_64 windows-x64.zip windows-x64.zip.minisig
```

Das Beispiel erzeugt `native/output/kico/it-organizer-pro/1.2.0/`. Die Datei `release.json` enthält die Felder des öffentlichen Katalogobjekts `latest`, darunter Dateigröße, SHA-256, URL und Signatur für jedes Archiv. Sie dient als Datengrundlage für den KICO-Publisher auf dem Server. Die Übernahme in dessen Verwaltung erfolgt beim späteren Veröffentlichungsschritt. Dort müssen sowohl `/v1/apps/it-organizer-pro/latest` als auch `/v1/tauri/it-organizer-pro/…` dasselbe signierte Archiv auf `download.kico-dev.de` anbieten.

`python3 native/tests/kico_release_test.py` prüft die lokale Vorbereitung mit temporären Archiven und einem eigenen Testschlüssel.

## Windows mit dem eigenen Zertifikat signieren

Martin Stickelbroeck prüft und genehmigt die Freigabe. Der manuelle Workflow **Windows release candidate** baut die unsignierten Programme auf einem Windows-Runner. Für Version 1.1.0 diente das ursprüngliche, per Minisign geprüfte KICO-Archiv als Ausgangsstand. Vor jeder Freigabe die Herkunft des ZIPs und seinen erwarteten SHA-256-Wert prüfen.

Das erste Herausgeberzertifikat gilt bis 5. Dezember 2029. Die verschlüsselte PKCS#12-Datei und das zugehörige öffentliche PEM liegen beim Herausgeber im privaten Verzeichnis `~/.local/share/it-organizer-release/windows-authenticode/`. Das Passwort liegt im Desktop-Schlüsselbund unter dem Zertifikatfingerabdruck. Beide sind für künftige Signierungen erforderlich. Die Signierung benötigt Python 3 und `osslsigncode` (geprüft mit Version 2.13).

```bash
set -o pipefail
identity_dir="$HOME/.local/share/it-organizer-release/windows-authenticode"
fingerprint=9975d603f4b1dd1acea832c643bbf4b5f5dc9e8db695f10cdc49bd181b6cc611
secret-tool lookup application it-organizer-pro purpose windows-authenticode certificate-sha256 "$fingerprint" |
  python3 native/scripts/sign-windows-release.py windows-x64.zip windows-x64-authenticode.zip \
    --pkcs12 "$identity_dir/identity.p12" --pass-file - \
    --certificate "$identity_dir/certificate.pem" --fingerprint "$fingerprint" \
    --timestamp-url https://timestamp.sectigo.com
```

Das Skript prüft alle fünf oder zwölf Windows-Programmdateien gegen den ursprünglichen PE-Inhalt, den festgelegten Zertifikatfingerabdruck und das Vertrauen in den RFC-3161-Zeitstempel. Windows behandelt das Herausgeberzertifikat auf Geräten mit den Standardeinstellungen als unbekannt. Das öffentliche DER-Zertifikat und die Prüfsummen stehen beim Direktdownload. Für ein höher versioniertes KICO-Update anschließend das fertige Archiv mit dem separaten KICO-Herausgeberschlüssel signieren.

## Website-Downloads

Ziel: https://stickelbroeck.com/#it-organizer-pro

## macOS Apple Silicon vom 3. November 2026

`2026-11-03-macos-arm64-63d55e5`, Quellstand `63d55e5`, ist veröffentlicht und auf der Produktseite auf Deutsch und Englisch verlinkt. Version 1.1.0 enthält die Korrektur der macOS-Signierreihenfolge. Das Paket ist eigenständig, ad hoc signiert und nicht Apple-notarisiert; Intel und ältere macOS-Versionen sind nicht freigegeben.

- [Mac-App](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-03-macos-arm64-63d55e5/macos/IT-Organizer-Pro-1.1.0-preview-macos-arm64.zip)
- [Prüfsummen](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-03-macos-arm64-63d55e5/macos/SHA256SUMS), [öffentlicher Prüfbericht](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-03-macos-arm64-63d55e5/macos/VALIDATION.txt)
- 48.908.702 Bytes, SHA-256 `5fa9fed922a2a8b73ad93204e326251df096f1d6b6dd92d39356bb5f744fb7b3`.

Frisch geprüft: Paketierungsregression, 28 Rust-Frontend- und 6 Migrations-/Kryptografietests, Paket-/Sicherungs-/Altformatprüfung, Unicode, 12 SSH-/VNC-/Schlüsselexportprüfungen, 35 Katalog-MCP-Prüfungen sowie tatsächlicher Mac-App-Start und reguläres Schließen mit beendetem Backend. Signaturen am endgültigen Ausgabeort und nach ZIP-Entpacken gültig. Die zuvor geprüften 33 Grafikansichten und zwei Tastaturabläufe betreffen unveränderten Anwendungscode.

Öffentlicher HTTPS-Download in Größe, SHA-256, allen fünf Programmen und ausführbaren Dateirechten identisch mit dem geprüften Paket. Website separat gebaut und vorgeprüft, genau eine Organizer-Inhaltsdatei aktiviert, Live-Container gesund, beide Sprachansichten im Browser bestätigt. Bestehende Downloads und Updatekanäle bleiben erhalten. [Vollständiger lokaler Veröffentlichungsbericht](../../docs/MACOS-RELEASE-2026-11-03.md).

`macos-release-2026-11-03.json` ist der begrenzte Website-Datensatz für diese Ergänzung; `apply-website-release.py <source> --record <record>` erlaubt die Auswahl.

## Aktuelle Icon- und App-Info-Vorschau vom 1. November 2026

`2026-11-01-fluent-icon`, Produktcode `b8bfa23`, ist auf [stickelbroeck.com](https://stickelbroeck.com/#it-organizer-pro) veröffentlicht. Die App besitzt ein eigenes Serverregister-Icon für Fenster und Pakete; das originale Stickelbroeck-Labs-Logo steht in der App-Info. Die Produktseite enthält die Icon-Vorschau und zwei neue App-Info-Aufnahmen.

| Paket | Bytes | SHA-256 |
|---|---:|---|
| Linux x64 | 54.587.154 | `9ab6393b415cfff74d79b85f5bc349b2a72485dc943b2edb06e3d40078e33d76` |
| Windows x64 | 51.610.102 | `e85fa58cad3c94b375bff7d5652d2ef7b73b8f9c016a31734996226eabe9543e` |

- [Linux-App](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-icon/linux/IT-Organizer-Pro-2026-Fluent-preview-linux-x64.tar.gz)
- [Windows-App](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-icon/windows/IT-Organizer-Pro-2026-Fluent-preview-windows-x64.zip)
- [Linux-Prüfbericht](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-icon/linux/VALIDATION.txt), [Windows-Prüfbericht](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-icon/windows/VALIDATION.txt)

Erneut geprüft: 28 Rust-Frontend- und 77 Backend-/Arbeitsbereichs-/Protokollprüfungen auf Linux, je vier tatsächliche App-Info-Darstellungen auf Linux und Windows, echter Tastaturfokus auf den Website-Link und Start/Schließen beider Produktionspakete mit gebündeltem Backend. Linux-Fenster-Icon, sieben eingebettete Windows-Icon-Größen und die Windows-Icon-Extraktion sind geprüft. Die weitergehende vorherige Funktionsabnahme steht getrennt in den unten verlinkten Berichten; sie wurde für diese visuelle Änderung nicht vollständig wiederholt. Aktuelle Mac-Pakete werden weiterhin nicht angeboten.

`website-release.json` kennzeichnet diese Ausgabe mit `validationScope: native-branding`. `prepare-branding-preview.py` verlangt die frischen Plattformnachweise, Quellarchiv-Hashes und alle fünf tatsächlich geprüften Programmdateien. Es erzeugt neue, unveränderliche Archive und kontrolliert die Programmdateien auch nach dem Verpacken. Die bisherigen vollständigen Vorbereitungspfade werden für diesen Prüfungsumfang ausdrücklich abgewiesen.

Veröffentlichung: vier Website-Dateien geändert, Build und separate Container-Vorprüfung erfolgreich, Live-Container gesund. Deutsch/Englisch, neue Galerie, mobile Downloadansicht und echter Tastaturfokus im Browser geprüft. Die tatsächlichen öffentlichen HTTPS-Downloads einschließlich aller fünf Programme stimmen mit den lokalen Paketen überein. Frühere Downloadpfade, optionaler Teamdienst und beide Updatekanäle bleiben erhalten. Nachweise: `native/output/icon-publication/`.

## Vorherige native Funktionsabnahme vom 1. November 2026

`2026-11-01-fluent-native`, Produktcode `c4e85e5`, ist auf [stickelbroeck.com](https://stickelbroeck.com/#it-organizer-pro) öffentlich angeboten. Linux und Windows bestehen je 26 Frontendprüfungen und 29 Darstellungsfälle mit zwei Tastaturabläufen. Das tatsächliche Linux-Paket besteht zehn zusätzliche X11-Tastaturprüfungen. Die Windows-VM besteht alle acht Phasen einschließlich großer Formulare und sechs echter Systemfarbschemawechsel. Der vereinbarte lokale Prüfumfang ist abgeschlossen; aktuelle Mac-Pakete, vollständig handbediente Abnahme und Herausgebersignaturen bleiben zurückgestellt.

| Paket | Bytes | SHA-256 |
|---|---:|---|
| Linux x64 | 54.527.503 | `ae3dfdd45b06e057adbee5e683e43d64a65efb1aa4447fe9ba21d27e43a9aa76` |
| Windows x64 | 51.526.592 | `77d25f8553ee02a7232acc7d18dcca8145f18fef4e222a0c73e330ed4cc60f5d` |

- [Linux-App](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-native/linux/IT-Organizer-Pro-2026-Fluent-preview-linux-x64.tar.gz)
- [Windows-App](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-native/windows/IT-Organizer-Pro-2026-Fluent-preview-windows-x64.zip)
- [Linux-Prüfbericht](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-native/linux/VALIDATION.txt), [Windows-Prüfbericht](https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-native/windows/VALIDATION.txt)

Beide Browserdownloads stimmen in Größe, SHA-256 und allen fünf Programmdateien mit den tatsächlich geprüften Paketen überein. Der optionale Linux-Teamdienst ist weiter separat erhältlich; elf stdio-/Teamprüfungen mit dem neuen gebündelten Backend erfolgreich. Frühere Downloads und beide Updatekanäle bleiben unverändert. Neue Pakete werden unter einer neuen Adresse atomar bereitgestellt, niemals über bestehende öffentliche Dateien geschrieben. Die lokalen Kandidaten `fluent-workspace` und `fluent-desktop` wurden nicht veröffentlicht.

Website: ausschließlich die Organizer-Inhaltsdatei geändert; erfolgreicher Build, eigener Loopback-Prüfcontainer, gesunder Live-Container und öffentlicher Downloadinhalt verifiziert. `preflight-website.py --stage <stage> --release-id <id>` prüft das konkrete Image einschließlich Links, Bildern und Rechtstextseiten. Die Aktivierung verlangt diesen passenden Image-Nachweis und erhält den vorherigen Stand zur Rücknahme. Aktuelle Nachweise: `native/output/workspace-release-evidence/`, `native/output/final-desktop-windows-evidence/` und `native/output/admin-ui-evidence/`.

## Frühere Fluent-/Team-Veröffentlichungen

Die native Linux-Vorschau `2026-11-01-fluent-teams` ist als öffentliche Entwicklungsvorschau angeboten. Produktcode und die fünf App-Programme entsprechen dem geprüften Stand `13de383`; die Veröffentlichungsdokumentation kennzeichnet die offenen Funktionen und Plattformprüfungen ausdrücklich. Das 2026-Gesamtziel bleibt offen.

- Download: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-teams/linux/IT-Organizer-Pro-2026-Fluent-preview-linux-x64.tar.gz
- Optionaler Teamdienst: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-teams/linux/IT-Organizer-Team-Service-preview-linux-x64.tar.gz
- SHA-256: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-teams/linux/SHA256SUMS
- Prüfbericht: https://stickelbroeck.com/downloads/it-organizer-pro/previews/2026-11-01-fluent-teams/linux/VALIDATION.txt

Das App-Archiv ist 43.386.471 Bytes groß; SHA-256: `072a74b6c88813d5368e41dcc249bc80ed81bb369f334a96b31a6451ebf19620`. Gemeinsame Bestände benötigen einen separat betriebenen Teamdienst; es wird kein öffentlicher Dienst eingerichtet. Die vorherige Vorschau bleibt unter ihrer bisherigen unveränderlichen Adresse erhalten.

## Wiederholbare Vorbereitung

Für die aktuelle, auf Icon/App-Info begrenzte Ausgabe ist `prepare-branding-preview.py` der im Release-Datensatz ausgewiesene Einstieg. Die folgenden bisherigen Werkzeuge dienen weiterhin den Ausgaben mit vollständiger Plattformabnahme.

`website-release.json` hält die deutsch/englischen Produkttexte, Downloadpfade und erwarteten Ausgangsdateien der Website fest. `apply-website-release.py <website-source>` wendet die begrenzte Änderung auf einen separaten, aktuellen Quellabzug an und bricht bei veränderten Ausgangsdateien ab. Weitere Produkte werden dabei nicht bearbeitet.

`prepare-public-preview.py` erzeugt unter `native/output/website-release/<releaseId>/linux/` das öffentliche Archiv, Prüfsummen, Prüfbericht und `release.json`. Die Programme müssen mit den vorher geprüften SHA-256-Werten übereinstimmen. Die vorhandenen lokalen Pakete werden nicht ersetzt. Bestehende Veröffentlichungskandidaten werden überprüft und wiederverwendet. Für eine neue Ausgabe eine neue Release-ID und neue Pfade verwenden; veröffentlichte Dateien nie überschreiben.

Die Website wird auf dem vorhandenen Host über Docker Compose und Caddy betrieben. Für die Vorbereitung wurden ausschließlich `src`, `public` und die erforderlichen Builddateien übertragen. Beim neuen Stand wurden ausschließlich die Organizer-Inhaltsdatei und ein zusätzliches Bild aktiviert. SSH-Identitäten, Signierschlüssel und Umgebungsdateien gehören nicht in den Quellabzug oder das Downloadpaket. Die bisher eingesetzten Next-/React-Versionen wurden für diesen Build beibehalten: Next 15.5.28 sowie React/React DOM 19.3.1. Der Container verwendet eine npm-Lockdatei.

Vor dem Umschalten: Website-Build und Typprüfung; Prüfung von Deutsch/Englisch, Tastaturfokus und schmaler Darstellung; Prüfsummenprüfung nach Übertragung; separate Containerprüfung von Health-Endpunkt, Downloadinhalt, Bildern und Rechtstextseiten. Der Dateidienst bedient bereits den Downloadpfad. Nur der Website-Container wird neu erstellt.

`deploy-website.py --stage <server-stage> --expected-image <vorherige-image-id> --expected-link <releaseId> --expected-text <erwarteter-Hinweis>` läuft auf dem Website-Host. Es verlangt den erfolgreichen Build und unveränderte Ausgangsdateien, erhält das vorige Image als Rückfallstand und stellt Image und geänderte Dateien bei einem Fehler wieder her. Der Host und Zugang werden nicht im Skript hinterlegt. Der tatsächliche ursprüngliche Quellabzug und die Deploymentprotokolle bleiben getrennt von der öffentlichen App-Verteilung gespeichert.

## Nachweis dieser Veröffentlichung

Gesunder Website-Container; öffentliche Downloadlinks über HTTPS; tatsächlicher Browserdownload mit anschließendem Größen-/SHA-256-Abgleich sowie Vergleich aller fünf App-Programme und der ausführbaren Dateirechte. Die sichtbaren Website-Texte außerhalb des Organizer-Bereichs wurden vor der Bereitstellung mit der Live-Seite verglichen. Auch die lokale Website-Arbeitskopie wurde bei unverändertem Ausgangsstand aktualisiert.

Nachweise: `native/output/team-ui-evidence/` (neuer Stand) und `native/output/website-evidence/` (vorige Veröffentlichung). Die bisherigen Tauri-Downloads sind auf der Website in einem eigenen Abschnitt erreichbar. Die bestehenden Update-Manifeste wurden bei dieser Vorschauveröffentlichung nicht ersetzt.

## Windows-Fluent-/Teamvorschau

Zusätzliches öffentliches Paket: `2026-11-01-fluent-teams/windows/IT-Organizer-Pro-2026-Fluent-preview-windows-x64.zip`, Produktcode `28757a8`. Größe 40.580.645 Bytes, SHA-256 `96efafe224b23023b8671254a4b3cf9d0ca80ec55d9dfc23ec2c5a6a261a9c0f`. Im selben Ordner stehen `SHA256SUMS` und `VALIDATION.txt`. Alle fünf Programme sind identisch mit dem tatsächlich geprüften Windows-VM-Paket; der Download enthält keinen UI-Testtreiber oder Mesa.

`prepare-windows-preview.py` verlangt die tatsächlichen Ergebnisse aller sechs Windows-Prüfphasen, geschlossene Endpunkte, die erwarteten Programmkennungen und den passenden Quell-ZIP-Hash. Es erzeugt ein unveränderliches öffentliches ZIP mit eigenem Hinweis/Prüfbericht; bereits erzeugte Kandidaten werden ausschließlich geprüft. Website-Texte unterscheiden Linux, Windows und den optionalen Linux-Teamdienst. Der Windows-Download wurde zusätzlich im Browser heruntergeladen und in Größe, SHA-256 und allen fünf Programmen abgeglichen. Nur die Organizer-Inhaltsdatei wurde bei dieser Website-Aktualisierung aktiviert; Nachweise unter `native/output/windows-team-evidence/`.
