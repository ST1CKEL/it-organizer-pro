# Herkunft und Weitergabe des RDP-Moduls

Stand 18. Dezember 2026. Die MIT-Projektlizenz gilt für den eigenen Quellcode. Beigefügte Bibliotheken behalten ihre jeweiligen Lizenzen.

## Windows x64

Die Vorschau vom 15. Dezember mit OpenSSL 3.2.4 ist überholt. Für den neuen Build werden OpenSSL, WinPR, FreeRDP und der Helfer gemeinsam aus dem Quellcode gebaut. Das Modul besteht aus `itop-rdp.exe`, sechs DLLs und `RDP-NOTICES.txt`.

| Dateien | Herkunft und Hinweise |
| --- | --- |
| `libcrypto-3-x64.dll`, `libssl-3-x64.dll` | [OpenSSL 3.5.10](https://openssl-library.org/source/) vom 1. Dezember 2026, Apache-2.0. Das [Supportende der LTS-Reihe 3.5](https://openssl-library.org/roadmap/) ist der 8. April 2030. Vor jeder Freigabe [Sicherheitshinweise](https://openssl-library.org/news/vulnerabilities-3.5/) und aktuelle Patches prüfen. |
| `libfreerdp3.dll`, `libfreerdp-client3.dll`, `libwinpr3.dll` | [FreeRDP und WinPR 3.34.2](https://github.com/FreeRDP/FreeRDP/tree/f7bb5b712d625c4213db35ec2b3d2688cf971ff7), Apache-2.0. Display Control ist aktiv. Smartcard-Emulation, uriparser und die Android-Komponente cpufeatures sind nicht enthalten. |
| `libwinpthread-1.dll` | Fedora 45, `mingw64-winpthreads-14.0.0-3.fc45.noarch`. Die [MIT- und Lockless-BSD-Hinweise](https://github.com/mingw-w64/mingw-w64/blob/v14.0.0/mingw-w64-libraries/winpthreads/COPYING) liegen zusätzlich im Quellbaum. |

Der Build übernimmt die Lizenztexte von OpenSSL, FreeRDP, MinGW-w64, Winpthreads und GCC in `RDP-NOTICES.txt`. Bei [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0#redistribution) einschlägige NOTICE-Angaben beibehalten und Änderungen an den Originaldateien kennzeichnen. Die GCC-Laufzeit wird mit `-static-libgcc` eingebunden. Für die [GCC Runtime Library Exception](https://www.gnu.org/licenses/gcc-exception-3.1-faq.html) den Build mit der dokumentierten Toolchain beibehalten. Es wird keine separate GCC-DLL verteilt. Falls eine spätere Variante wieder eine solche DLL enthält, auch die passenden Quellen prüfen und gemäß [GPLv3 § 6](https://www.gnu.org/licenses/gpl-3.0.html#section6) bereitstellen. Die DLLs für zlib und uriparser entfallen.

Für 1.1.10 erkennt der Windows-Patch beide Richtungen des WebSocket-Abschlusses, beantwortet leere Ping-Nachrichten mit einem leeren Pong und beendet die Anwendungsdatenübertragung bei erkanntem TLS-Schluss auf der Schreibverbindung. Der TLS-Abschluss bleibt bei OpenSSL. Die Lizenzbeilage nennt die zusätzlich geänderte Datei `websocket.c`. Der Helfer und fünf weitere Bibliotheken sind gegenüber 1.1.9 unverändert. SHA-256 der geänderten unsignierten Dateien

| Datei | SHA-256 |
| --- | --- |
| `libfreerdp3.dll` | `c3387a753a505ec21921779f42d50c0d6185dbd36d32452fb729036ea272bde9` |
| `RDP-NOTICES.txt` | `039ddb14ce7c3002d9c7b14216e123941d3a5fdbc518778713cf6eb2beab3184` |

Für 1.1.8 und 1.1.9 erkennt der Helfer den Abbruch während der Anmeldung am Ende des Eingabestroms. Der Windows-Patch begrenzt das Warten auf die jeweilige Antwort während des Tunnelaufbaus und schließt HTTP bzw. WebSocket auch vor der Kanalöffnung sowie bei Trennung durch den Zielserver. Die übrigen fünf Bibliotheken sind unverändert. SHA-256 der unsignierten Dateien

| Datei | SHA-256 |
| --- | --- |
| `itop-rdp.exe` | `91533dfbb6c8d921284f83c74176be91ec1fd7517497e9e96b7ef61ebadfa102` |
| `libfreerdp3.dll` | `d96d747d7a03b8a98bf42288175636a58cd692d001e51ceb1ba1a4cf34f75877` |
| `RDP-NOTICES.txt` | `b4766435ddef5b179d1e0120e0b06bec7dae8006b70ae807af745187861248c2` |

Für 1.1.7 setzt der Helfer die Antwortfrist für das RD-Gateway getrennt von der TCP-Verbindungsfrist. SHA-256 der unsignierten `itop-rdp.exe` ist `4b7cc0bc71d74720dc10e4154051940525002a720538c9b2cbb7f93ad61aa762`. Die sechs DLLs und die Lizenzbeilage sind bytegleich mit den unsignierten Dateien von 1.1.6.

Für 1.1.6 hat sich das Trennen im eigenen Helfer geändert. SHA-256 der unsignierten `itop-rdp.exe` ist `c46fe238aad11a1952921a52943f74aba089410a2bf3d2afb1418c1c1952dc72`. Die Widerrufsprüfung bleibt unverändert.

Der Windows-Build wendet nach Prüfung der unveränderten Quellarchive den [FreeRDP-Patch](freerdp-3.34.2-rdg-close.patch) auf `rdg.c`, `http.c` und ab 1.1.10 auch `websocket.c` in `libfreerdp/core/gateway/` an. Die Änderungen an diesen Dateien stehen wie FreeRDP unter Apache-2.0. Der Patch ergänzt die clientseitige [Kanalschließung gemäß MS-TSGU 3.7.5.4](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsgu/5ea5a3d9-6838-4eb9-8a32-c9cc961dbf84) und erhält unvollständige Antworten beim Trennen. Die geänderten Dateien und die Paketbeilage vermerken die Anpassung. Für 1.1.6 und 1.1.7 war die SHA-256 der unsignierten `libfreerdp3.dll` `0073c6ae33e4f6886dc4badb03451cd9e308c040ae76af5468638208fcbafbbd`, die der `RDP-NOTICES.txt` ist `86bca493b5e33844e104f0a7f2030b87b51c03c17c498e3948d434a27461e327`. Die übrigen fünf Bibliotheken entsprechen dem bisherigen Build.

Für 1.1.5 ändert sich nur der eigene Helfer. Er verlangt über Windows CryptoAPI den Widerrufsstatus aller Zertifikate außer der Stammzertifizierungsstelle. SHA-256 der unsignierten `itop-rdp.exe` ist `e11bd8b74db6f0e448e405e699cbe4f59a8ebd906b4bea0652a61b0e943d6774`. Die sechs DLLs und die Hinweise behalten ihre geprüften Hashwerte. Die Signierung ändert die Hashwerte der Programmdateien im ZIP.

### Nachbau auf Fedora 45 x64

Aus dem Projektverzeichnis in Bash ausführen. Benötigt werden Python 3.11 oder neuer, Bash, GNU Make, Perl mit den OpenSSL-Buildmodulen, GnuPG, RPM mit Fedora-Schlüsseln, rpm2cpio, cpio, tar, GNU patch, GNU Binutils, CMake und Ninja. Das Skript entpackt die festgelegte MinGW-Toolchain in ein temporäres Verzeichnis. Die Eingabedateien getrennt vom späteren App-Archiv aufbewahren.

```bash
set -euo pipefail
inputs=$(mktemp -d)
curl -fLsS https://codeload.github.com/FreeRDP/FreeRDP/tar.gz/f7bb5b712d625c4213db35ec2b3d2688cf971ff7 \
    -o "$inputs/FreeRDP-3.34.2.tar.gz"
for file in openssl-3.5.10.tar.gz{,.asc}; do
    curl -fLsS "https://github.com/openssl/openssl/releases/download/openssl-3.5.10/$file" -o "$inputs/$file"
done
curl -fLsS https://openssl-library.org/source/pubkeys.asc -o "$inputs/pubkeys.asc"
mapfile -t rpms < <(awk '/\.rpm$/ {sub(/\.rpm$/, "", $2); print $2}' native/rdp/windows-inputs.sha256)
dnf --repo=fedora --repo=updates download --destdir "$inputs" "${rpms[@]}"
bash native/rdp/build-windows.sh "$inputs" native/output/rdp-windows
```

Optional lässt sich der [Gateway-Test](test_gateway.c) unter Linux mit GNU C, OpenSSL ab 3.0 samt Kommandozeilenprogramm, pkg-config und den Entwicklungsdateien von FreeRDP und WinPR 3.34.2 ausführen. `bash native/rdp/test_gateway.sh "$inputs"` prüft zuerst die Archivsumme und wendet den gleichen Patch wie der Windows-Build auf eine temporäre Kopie an. Anschließend prüft er ohne Netzwerk die ausbleibende Antwort, die Schließung über WebSocket und HTTP sowie den Abbruch vor und nach Kanalöffnung. Zwei TLS-1.3-Gegenstellen im Speicher prüfen mit einem temporären Zertifikat den WebSocket-Abschluss und die davon getrennte TLS-Schlussmeldung. Dabei kommt die OpenSSL-Bibliothek des Linux-Testsystems zum Einsatz. Die reale Windows-Prüfung ist [separat dokumentiert](../VALIDATION.md).

`windows-inputs.sha256` legt Quellarchive und RPMs fest. Der OpenSSL-Release muss zusätzlich eine gültige Signatur mit dem Hauptschlüssel `B146647E45A7B33947AB226B2A2C87D161692D40` oder einem zugehörigen Signaturunterschlüssel besitzen. Für FreeRDP gelten der festgelegte Commit und die Archivprüfsumme. Die RPMs müssen die Fedora-Signaturprüfung bestehen. Wenn ein Archiv im laufenden Paketbestand fehlt, die exakte Version aus dem Archiv der Distribution verwenden.

### Paketprüfung und Freigabe

```bash
python3 native/rdp/check_distribution.py native/output/rdp-windows/itop-rdp.exe
rustup target add x86_64-pc-windows-gnu
bash native/scripts/build-windows-rdp.sh native/output/rdp-windows native/output/rdp-candidate
```

Der zweite Schritt baut den Stand von `HEAD` in einem frischen Verzeichnis. Dazu müssen die oben geprüfte MinGW-Toolchain einschließlich `x86_64-w64-mingw32-gcc` und `windres` im Suchpfad, Rust 1.98.1 und das in `global.json` festgelegte .NET SDK verfügbar sein. Die Rust-Programme des Releases nutzen das GNU-Ziel. Die MinGW- und GCC-Hinweise in `RDP-NOTICES.txt` gelten auch für diese Programme.

Der Paketbau prüft die regulären Importe, die SHA-256-Werte des unsignierten Helfers, der Bibliotheken und der Lizenzdatei sowie OpenSSL-Version und Supportfrist. Bei Fehlern den Bericht unter `problems` auswerten. Prüfsummen erst nach erneuter Quellen-, Lizenz- und Buildprüfung anpassen. Das ZIP enthält `RDP-BUILD.json`. Die statische Prüfung kann nachgeladene oder statisch eingebundene Komponenten nicht vollständig erkennen. Die extrahierte App in einer Windows-VM mit synthetischen Testdaten prüfen, einschließlich NLA, Zertifikatsablehnung, Bild, Eingaben und Sitzungsende.

Seit 1.1.3 verwenden Windows-Pakete eine separat installierte .NET-Laufzeit. Der [Paketprüfer](../scripts/check-windows-bundle.py) prüft den Programmstarter, die enthaltenen Dateien und den Laufzeitverweis am veröffentlichten Backend. Für den Wechsel von 1.1.2, Signaturen und den Test des Update-Assistenten siehe [Verteilung](../distribution/README.md).

## Linux x64

### Stabiles Paket ab 1.1.11

Der [Linux-Build](build-linux-stable.sh) prüft die SHA-256-Werte der unveränderten Archive FreeRDP 3.34.2 und OpenSSL 3.5.10 anhand der [gemeinsamen Eingabedatei](windows-inputs.sha256). Für die Bezugsquellen siehe [Nachbau auf Fedora](#nachbau-auf-fedora-45-x64). Aus OpenSSL entstehen nur Header für die Binärschnittstelle der Version 3. Die Bibliotheken für TLS und Kryptografie, zlib, libm und libc kommen vom Linux-System. Für den Paketbau werden keine DLLs oder vorinstallierten FreeRDP-Module übernommen.

Der Helfer enthält FreeRDP, FreeRDP-Client und WinPR 3.34.2 einschließlich des [Gateway-Patches](freerdp-3.34.2-rdg-close.patch). Die geänderten Dateien sind rdg.c, http.c und websocket.c. Der [Gateway-Test](test_gateway.c) läuft vor dem Einbetten mit den erzeugten Bibliotheken. Die Apache-2.0-Lizenztexte, die Hinweise zu den Änderungen und der Hinweis von Unicode, Inc. aus winpr/libwinpr/crt/unicode_builtin.c stehen unter `licenses/THIRD-PARTY-NOTICES.txt`. Die Prüfung mit `check_distribution.py --linux-stable` kontrolliert Patch, Lizenzdatei, Binärformat und die erlaubten dynamischen Abhängigkeiten. Die Freigabe erfordert einen neuen Build bei Änderungen am eingebetteten FreeRDP- oder WinPR-Code.

### Frühere Pakete

Das stabile TAR.GZ von 1.1.10 enthält den aus `itop-rdp.c` gebauten Helfer als Ressource von `Organizer.Backend`. Der Build auf Fedora 45 verwendet die Header von FreeRDP und WinPR 3.34.2. Der Helfer lädt `libfreerdp-client3.so.3`, `libfreerdp3.so.3`, `libwinpr3.so.3` und `libc.so.6` vom Zielsystem. Die FreeRDP- und WinPR-Bibliotheken unter Apache-2.0 verbleiben bei der Distribution. Das Paket enthält den MIT-Projekttext in `LIESMICH.md` und den Hinweis auf die Systembibliotheken in `licenses/THIRD-PARTY-NOTICES.txt`.

Der Paketbau prüft die dynamischen Importe vor dem Einbetten und protokolliert die SHA-256 des Helfers in `BUILD-INFO.json`. [Der Integrationstest](test_embedded.py) vergleicht sie im laufenden Prozess und kontrolliert die Schreib- und Größensperren des Kernels. Für das Frontend und die drei Rust-Hilfsprogramme dienten die dynamischen Bibliotheken `libc` und `libm` aus Debian 12 (glibc 2.36) als Linkziel. Das Archiv enthält keine Kopie dieser Bibliotheken.

Die Vorschau vom 15. Dezember 2026 (`IT-Organizer-Pro-1.1.2-linux-x64-suite-vorschau.tar.gz`, SHA-256 `cc14abb4bea96eddd9f3980492a6e217ad230dc1e7e73c737499a966400f1f81`) verwendet FreeRDP und WinPR 3.34.2. Die Distribution stellt `libfreerdp-client3.so.3`, `libfreerdp3.so.3`, `libwinpr3.so.3` und `libc.so.6` bereit. Der geprüfte Helfer hat keinen eingebetteten Suchpfad. `native/scripts/build-linux.sh` und `native/scripts/package-ci.py` prüfen das Modul vor dem Archivieren. Bei künftig gebündelten oder statisch eingebundenen Komponenten die Lizenzprüfung erneut durchführen.

```bash
python3 native/rdp/check_distribution.py "$OUT/itop-rdp" > "$OUT/RDP-BUILD.json"
```

## macOS

Der [portable Mac-Build](build-macos.sh) prüft die Archive von FreeRDP und WinPR 3.34.2 sowie OpenSSL 3.5.10 anhand der [festgelegten SHA-256-Werte](windows-inputs.sha256). [Bezugsquellen und Build](README.md#macos)

Der Helfer enthält die statischen Bibliotheken, die Kanäle `drdynvc` und `disp` sowie den [Gateway-Patch](freerdp-3.34.2-rdg-close.patch) für `rdg.c`, `http.c` und `websocket.c`. Die Lizenztexte für FreeRDP, WinPR, die Unicode-Konvertierung und OpenSSL liegen in der App unter `Contents/Resources/licenses/RDP-NOTICES.txt`. Bei einem Bibliotheksupdate muss der Helfer neu gebaut werden.

Der Build testet die Gateway-Schließung und die TLS-Prüfung mit temporären Zertifikaten. Nach dem Signieren des Helfers prüft `check_distribution.py` die Architektur, die dynamischen Abhängigkeiten, Versionsangaben, den Patch und die Lizenzbeilage. Erst danach wird die gesamte App signiert und geprüft.
