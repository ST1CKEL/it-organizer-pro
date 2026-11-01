# Testumgebungen für die native Ausgabe 1.1.0

Stand: 31. Oktober 2026. Alle Bestände, Passphrasen, Schlüssel und Gegenstellen dieser Abnahme sind künstlich. Der produktive Organizer-Bestand wurde nicht geöffnet.

## Windows 11 x64

Eine neue Windows-11-Enterprise-Evaluation wurde unter QEMU/KVM installiert und regulär aktiviert. Die Installationsdatei stammt aus dem [Microsoft Evaluation Center](https://www.microsoft.com/en-us/evalcenter/download-windows-11-enterprise). ISO-SHA-256: `bc3f24086ebadc94489066b5ad78089e2cf5c3491e90e790bb81a2b199c10e38`.

Die VM liegt außerhalb des Repositorys unter `~/.local/share/it-organizer-dev/vms/windows11/`. Sie verwendet vier virtuelle CPUs, 8 GiB RAM, eine dünn belegte 80-GiB-Systemplatte, UEFI Secure Boot und TPM 2.0. Gastversion: Windows NT 10.0.26300.0. Es sind keine Host-Datenträger oder persönlichen Verzeichnisse eingebunden.

Start auf dem Testhost:

```sh
~/.local/share/it-organizer-dev/vms/windows11/start.sh
```

Die Konsole ist ausschließlich auf `127.0.0.1:5991` erreichbar. WinRM ist ausschließlich von `127.0.0.1:55985` weitergeleitet; die Steuerung verwendet NTLM mit Nachrichtenverschlüsselung. Die zufälligen lokalen Testzugangsdaten liegen nur in der privaten VM-Konfiguration mit eingeschränkten Dateirechten. Sie gehören nicht in Git, Protokolle oder Pakete.

`control.py` führt vorbereitete PowerShell-Dateien im Gast aus. `interactive` verwendet eine geplante Aufgabe in der tatsächlich angemeldeten Desktopsitzung. Bildschirm, Maus und virtuelle Tastatur werden außerdem direkt über den lokalen QMP-Socket bedient. Dateien werden nur aus dem eigenen Test-Payload-Ordner über einen zeitweiligen Loopback-HTTP-Dienst bereitgestellt.

Der generische virtuelle Grafikadapter stellt OpenGL 1.1 bereit. Für die Bedienprüfung wurde ein separater, app-lokaler Mesa-Softwaretreiber verwendet; er gehört nicht zum Produktpaket. Die Mesa-26.2.5-Datei des [Maintainer-Projekts mesa-dist-win](https://github.com/pal1000/mesa-dist-win/releases) wurde gegen den veröffentlichten SHA-256-Wert `2471864068672b82032d8f8cccfb8da8e196b1b06b316b99838b47c35d738a17` geprüft. Die Prüfung ersetzt keine Hardware-GPU-Abnahme.

Die frische VM deckte eine fehlende Visual-C++-Laufzeit auf. Die drei Rust-Programme werden deshalb mit statischer CRT gebaut; `native/scripts/check-windows-runtime.py` kontrolliert ihre PE-Importe beim Paketbau. Der Paketstart wurde ohne systemweite oder app-lokale `VCRUNTIME140.dll` geprüft. Bei fehlender geeigneter Grafikunterstützung zeigt die App eine native Fehlermeldung.

Die SSH-Gegenstelle auf dem Host führt Bash, vim und htop in einem isolierten Debian-Testcontainer ohne Netzwerk aus. Der VNC-Testdesktop ist ein begrenzter RFB-Server mit künstlichem Bild und protokollierten Eingaben. Beide lauschen nur auf Loopback. Der Gast erreicht sie über die QEMU-NAT-Adresse `10.0.2.2`; für Tunnel ist das VNC-Ziel `127.0.0.1` aus Sicht des Test-SSH-Servers.

Bildschirmaufnahmen und maschinenlesbare Ergebnisse liegen lokal unter `native/output/windows-vm-evidence/`. Die VM bleibt als lokale Testinstallation erhalten; die temporären Gegenstellen werden nach der Prüfung beendet.

Nach der GitHub-Runner-Sperre wurde das aktuelle Windows-Paket zusätzlich lokal in einem isolierten rootless Podman-Container gebaut. Basis ist das Maintainer-Image von [cargo-xwin](https://github.com/rust-cross/cargo-xwin), Digest `sha256:10fa1f350addf9c59345954f9d6eb10e353ba481c6130757a5c95d8daad37191`, ergänzt um Rust 1.98.1. clang 19/cargo-xwin 0.23.1 verwenden das Microsoft-SDK; .NET 10.0.402 veröffentlicht das selbstständige Backend für win-x64. Nur ein Archiv der benötigten getrackten Quelldateien und ein eigener Build-Cache sind eingebunden. Konfiguration und Ablauf liegen im privaten Nachbarordner `windows-build/` des Testlabors. Die EXE-Dateien wurden anschließend tatsächlich in der frischen Windows-VM ausgeführt; dort ist weiterhin keine systemweite Visual-C++-Laufzeit installiert.

## macOS auf Apple Silicon und Intel

Die beiden Mac-Tests laufen auf getrennten Apple-gehosteten macOS-15-VMs: `macos-15` (ARM64) und `macos-15-intel` (x64). Eine lokale Apple-Silicon-VM auf dem AMD-Testhost wurde nicht vorgetäuscht. Die [QEMU-vmapple-Dokumentation](https://www.qemu.org/docs/master/system/arm/vmapple.html) beschreibt die dafür benötigte Apple-/HVF-Umgebung.

Die Workflow-Datei `.github/workflows/native-ui-vm.yml` erzeugt diese kurzlebigen VMs. Sie startet ein entpacktes App-Paket, prüft die native Oberfläche bei verschiedenen Fenstergrößen und in beiden Darstellungen sowie die echte Betriebssystem-Zwischenablage mit 15-/30-Sekunden-Fristen. Ein separat aktivierter, nicht ausgelieferter UI-Testtreiber bedient anschließend die normale Sitzungsimplementierung gegen lokale SSH-/RFB-Gegenstellen: echte Bash-, vim- und htop-Prozesse, drei VNC-Verbindungswege, Eingaben, Größenänderungen, Sitzungswechsel, reguläres Ende, Sperren und vollständiger Verbindungsabbau. Eine verschlüsselte Sicherung wird tatsächlich zurückgespielt.

Die VMs werden nach dem Job verworfen. Die Workflow-Artefakte werden 14 Tage auf GitHub aufbewahrt und zusätzlich nach `native/output/gui-macos-arm64/` beziehungsweise `native/output/gui-macos-x64/` heruntergeladen. Der genaue geprüfte Quellstand und die Ergebnisse stehen in `native/VALIDATION.md` und dem Paketprotokoll.

## Linux

Fedora 44 x64 mit KDE ist der lokale Linux-Testdesktop. Die gleichen nativen Darstellungs-, Zwischenablage- und Live-Sitzungsprüfungen laufen dort mit temporären Tresoren. Die SSH-Testprogramme verwenden den isolierten Debian-Container `localhost/itop-tui-test`. Ein zusätzlicher Ubuntu-24.04-CI-Job führt Backend-, Frontend-, Migration-, SSH-/VNC-/MCP- und Paketprüfungen aus.

## Aussagegrenzen

Automatisierte Desktop-Prüfungen und durchgesehene Aufnahmen werden als solche protokolliert. Nicht ausgeführte manuelle Szenarien werden nicht als bestanden markiert. Betriebssystem-Herausgebersignaturen, Apple-Notarisierung und öffentliche Veröffentlichung sind separate Schritte.

Der Nutzer hat den Abschluss mit lokal verfügbaren Prüfungen gewählt. Die Windows-VM ist heruntergefahren und bleibt lokal erhalten; temporäre SSH-/VNC-/HTTP-Gegenstellen sind beendet. Weitere GitHub-Jobs werden im abgeschlossenen lokalen Umfang nicht gestartet. Die finalen Mac-Pakete und offenen manuellen Durchläufe bleiben für einen späteren Auftrag dokumentiert.

## Aktueller Windows-Fluent-/Teamstand (1. November 2026)

Produktcode `28757a8` wurde erneut lokal gebaut und in derselben VM ausgeführt. 20 Frontend- und 63 Windows-Backend-/Arbeitsbereichstests, 26 native Ansichten, zwei Tastaturabläufe, der reguläre Produktionsstart/-schluss mit Backend sowie Team-/SSH-/VNC-/Restore-Abläufe bestanden. Der neue rohe UTF-8-Test reproduziert zuerst den alten Windows-Codepagefehler und besteht mit der Korrektur. Im normalen Team-UI-Ablauf wird der Unicode-Arbeitsbereichsname ebenfalls geprüft. Alle Sockets, Shellprozesse und der Gastdienst schließen vollständig; die VM ist anschließend regulär heruntergefahren.

Der reproduzierbare Hosttreiber ist `native/tests/windows_team_test.py`, der Gastablauf `native/tests/windows_team_lab.ps1`. Parameter: `--control-dir <private-VM-Steuerung> --build-dir <Windows-Build> --package <Windows-ZIP> --mesa <separater-Testtreiber> --output <Nachweise>`. Die private Steuerung stellt die bestehenden `ps`-/`interactive`-Funktionen bereit; ihre Zugangsdaten bleiben außerhalb von Repository, Payload und Protokollen. Nutzdaten entstehen nur in neuen temporären Gastordnern. Der zeitweilige Transferdienst bindet ausschließlich an Host-Loopback. Das Produktpaket enthält weder Testtreiber noch Mesa.

`package-ci.py` akzeptiert getrennte `--output-root`, `--publish-dir`, `--rust-root` und optional `--cargo-home`/`--code-commit`. Ein vorhandener nichtleerer Ausgabeordner sowie ein tatsächliches UI-Testfrontend werden vor dem Paketieren abgewiesen. Windows-spezifische Rust-Lizenzdateien kommen aus dem verwendeten Buildcache. Aktuelle Nachweise: `native/output/windows-team-evidence/utf8-desktop/`. Öffentliche Windows- und Linux-Vorschauen stehen auf stickelbroeck.com; vollständige manuelle Abnahme und Mac-Erneuerung bleiben offen.
