# RDP-Modul vor der Weitergabe prüfen

Die folgenden Angaben beziehen sich ausschließlich auf das RDP-Modul der lokalen Linux- und Windows-Vorschau vom 15. Dezember 2026. **Die geprüfte Windows-ZIP vor einer Veröffentlichung neu bauen.** Die MIT-Projektlizenz gilt für den eigenen Quellcode. Die mitgelieferten Bibliotheken behalten ihre jeweiligen Lizenzen.

## Geprüfter Stand

| Paket | SHA-256 des Archivs |
| --- | --- |
| IT-Organizer-Pro-1.1.0-windows-x64-suite-vorschau.zip | `b29614d4f9472b228f4aa21d2a03e74b99c9b2c5a0a8b654e5319d6f15d3edb7` |
| IT-Organizer-Pro-1.1.2-linux-x64-suite-vorschau.tar.gz | `cc14abb4bea96eddd9f3980492a6e217ad230dc1e7e73c737499a966400f1f81` |

Beide Archive nennen den Basiscommit `3a1c307f71eac8251917b9e780b0ec6306293c17`. Der Linux-Build meldet lokale Änderungen, im Windows-Build fehlt diese Angabe. Der Basiscommit allein genügt daher nicht zum Nachbau. Für die Veröffentlichung den vollständigen Quellstand inklusive `native/rdp/` taggen und aus einer sauberen Arbeitskopie bauen. Zu jedem Build Quellrevisionen, Compiler, CMake-Optionen, Paketversionen, Prüfsummen und Testprotokoll aufbewahren. Vor der Weitergabe absolute Buildpfade und lokale Daten aus den Metadaten entfernen.

### Linux x64

`itop-rdp` benötigt laut ELF-Importen `libfreerdp-client3.so.3`, `libfreerdp3.so.3`, `libwinpr3.so.3` und `libc.so.6`. Es gibt keine mitgelieferten Shared Objects und keinen eingebetteten Suchpfad. Die Distribution stellt die Bibliotheken bereit. Für den geprüften Build wurden FreeRDP und WinPR 3.34.2 verwendet. Bei künftig gebündelten oder statisch eingebundenen Komponenten die Lizenzprüfung erneut durchführen.

### Windows x64

Das ZIP enthält neun DLLs. Die sechs DLLs außerhalb von FreeRDP und WinPR wurden bytegenau mit signaturgeprüften Fedora-45-Paketen verglichen. Die drei selbst übersetzten DLLs enthalten die Versionszeichenfolge 3.34.2. Ihr Bezug auf die unveränderten Quellen stammt aus der Buildbeschreibung. Ein bitidentischer Nachbau wurde nicht geprüft.

| Datei | Herkunft | Maßnahme |
| --- | --- | --- |
| `libfreerdp3.dll`, `libfreerdp-client3.dll`, `libwinpr3.dll` | [FreeRDP 3.34.2](https://github.com/FreeRDP/FreeRDP/tree/f7bb5b712d625c4213db35ec2b3d2688cf971ff7), MinGW-w64 | Apache-2.0 mitliefern. Die Android-spezifische cpufeatures-Komponente wird in diesem Build nicht verwendet. |
| `libcrypto-3-x64.dll`, `libssl-3-x64.dll` | `mingw64-openssl-3.2.4-5.fc45.noarch` | Apache-2.0 ist enthalten. Die [Upstream-Unterstützung](https://www.openssl-library.org/roadmap/) für 3.2 endete am 23.11.2025. Eine gepflegte Version, z. B. den aktuellen 3.5-LTS-Patchstand, neu bauen, Versionshinweise aktualisieren und die Verbindungen erneut testen. |
| `libgcc_s_seh-1.dll` | `mingw64-libgcc-16.2.1-3.fc45.x86_64` | GPL und GCC Runtime Library Exception sind enthalten. Bei separater DLL die passenden Quellen bereitstellen, siehe unten. |
| `libwinpthread-1.dll` | `mingw64-winpthreads-14.0.0-3.fc45.noarch` | Das RPM enthält im allgemeinen COPYING den ZPL-Text. Die fehlenden [MIT- und Lockless-BSD-Hinweise](https://github.com/mingw-w64/mingw-w64/blob/v14.0.0/mingw-w64-libraries/winpthreads/COPYING) zusätzlich übernehmen. |
| `liburiparser-1.dll` | `mingw64-uriparser-1.0.3-1.fc45.noarch` | BSD-3-Clause ist enthalten. Im geprüften Build steht `WITH_URIPARSER=OFF`, keine Bibliothek importiert die DLL. Beim Neubau weglassen und die Funktionen erneut prüfen. |
| `zlib1.dll` | `mingw64-zlib-1.3.2-2.fc45.noarch` | Der [zlib-Hinweis](https://www.zlib.net/zlib_license.html) ist enthalten. |

Die Lizenztexte von `mingw64-crt-14.0.0-3.fc45.noarch` sind ebenfalls enthalten. Für jede neue Version die passenden Originaltexte sammeln. Bei [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0#redistribution) auch einschlägige NOTICE-Angaben berücksichtigen und geänderte Dateien kennzeichnen.

**Bindung an die geprüften Dateien.** Für jede beigelegte Windows-DLL prüft `check_distribution.py` zusätzlich den SHA-256-Wert aus `WINDOWS_DLL_HASHES`. Diese Zuordnung identifiziert die untersuchten Dateien. Auch eine bekannte Datei kann an einer anderen Bedingung wie dem OpenSSL-Support scheitern. Bei einem Neubau zuerst Herkunft, konkrete Lizenztexte, Version und Quellbezug dokumentieren. Erst anschließend die betreffenden Prüfsummen ändern und die Tests mit dem tatsächlichen Paket wiederholen.

## Windows-Build vorbereiten

Bei separat mitgeliefertem libgcc die [GCC-FAQ](https://www.gnu.org/licenses/gcc-exception-3.1-faq.html) und [GPLv3 § 6](https://www.gnu.org/licenses/gpl-3.0.html#section6) beachten. Die Ausnahme für kompilierte Programme entbindet bei separater Weitergabe der Laufzeitbibliothek nicht von der Quellbereitstellung. Für die geprüfte DLL enthält das folgende signierte Fedora-Quellpaket den Quelltext, Patches und das Buildrezept. Das passende Paket als eigenen kostenlosen Download direkt neben dem Windows-Archiv anbieten und den Zugang sicherstellen. Bei einer anderen DLL zuerst den tatsächlichen Ursprung und die dazugehörigen Quellen prüfen und das Hashpaar in `check_distribution.py` aktualisieren.

```bash
dnf --repo=fedora-source --repo=updates-source download mingw-gcc-16.2.1-3.fc45.src
rpmkeys --checksig mingw-gcc-16.2.1-3.fc45.src.rpm
sha256sum mingw-gcc-16.2.1-3.fc45.src.rpm
```

Der geprüfte SHA-256-Wert des Quellpakets lautet `5fad5e76958d738ebcf1d8e2f0bffbf2236b67227a0a29324c758723b633be4d`. Die Verfügbarkeit in den Fedora-Spiegeln kann sich ändern.

## Prüfung im Build

Im **frischen** Windows-Ausgabeordner neben `itop-rdp.exe` die passenden vollständigen Lizenztexte mit Quell- und Versionsangaben wie `FreeRDP and WinPR 3.34.2` und der tatsächlichen OpenSSL-Version zu `RDP-NOTICES.txt` zusammenstellen. Für Winpthreads 14.0.0 den hier abgelegten Originaltext zusätzlich einfügen. `OUT` bezeichnet unten den jeweiligen Ordner mit den fertigen Programmdateien. Die Befehle laufen vom Projektstamm mit Bash, Python 3.11+ und GNU objdump mit PE- und ELF-Unterstützung.

```bash
set -e
printf '\n=== Winpthreads 14.0.0 ===\n' >> "$OUT/RDP-NOTICES.txt"
cat native/rdp/winpthreads-14.0.0-COPYING.txt >> "$OUT/RDP-NOTICES.txt"
python3 native/rdp/check_distribution.py "$OUT/itop-rdp.exe" \
    --libgcc-source mingw-gcc-16.2.1-3.fc45.src.rpm > "$OUT/RDP-BUILD.json"
```

Für Linux genügt im Build mit RDP-Modul folgender Befehl.

```bash
python3 native/rdp/check_distribution.py "$OUT/itop-rdp" > "$OUT/RDP-BUILD.json"
```

Bei einem Fehler den Paketbau anhalten und im Bericht unter `problems` nachsehen. Die Prüfung erstellt ein SHA-256-Inventar, verfolgt reguläre Importe und kontrolliert ausgewählte Hinweise der geprüften Versionen. Sie erkennt weder alle Laufzeitimporte noch statisch eingebundenen Fremdcode und ersetzt keine vollständige Lizenz- oder Sicherheitsprüfung. Die Windows-Vorschau ohne Anpassungen löst vier Befunde aus. Ein Probelauf mit ergänzten Hinweisen, passendem Quellpaket und ohne die ungenutzte DLL meldete nur noch den veralteten OpenSSL-Stand.

`native/scripts/package-ci.py` führt diese Prüfung für eingebettetes RDP unter Windows und Linux vor dem Erstellen des ZIP aus. Für eine mitgelieferte GCC-DLL den Parameter `--rdp-libgcc-source` mit dem passenden Quellarchiv übergeben. Das Skript protokolliert dessen Prüfsumme. Die Bereitstellung des separaten Downloads gehört zur Veröffentlichung. Auch `native/scripts/build-linux.sh` prüft den RDP-Helfer vor dem Archivieren.
