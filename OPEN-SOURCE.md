# Lizenzen und Weitergabe von IT-Organizer Pro

Stand der Prüfung am 15. Dezember 2026. Diese Übersicht beschreibt den Quellbaum und die lokal geprüften Entwicklungspakete. Sie ist keine juristische Freigabe. Frühere Downloads können andere Dateien und Versionsstände enthalten.

**Der Quellcode wird unter dem Namen IT-Organizer Pro veröffentlicht.** Die [öffentliche Markenrecherche](docs/MARKENRECHERCHE-2026-12-15.md) dokumentiert ähnliche Zeichen und offen gebliebene Fragen. Die Entscheidung, den Namen und das Produktzeichen beizubehalten, ist keine markenrechtliche Freigabe. Die Entwicklungsvorschau hat eigene [Prüfpunkte für Binärpakete](#was-vor-einer-veröffentlichung-noch-zu-prüfen-ist). Die [Projektwebsite](.github/workflows/pages.yml) wird bei Änderungen auf `main` geprüft und separat manuell bereitgestellt.

## Eigener Code und Grafiken

Für den eigenen Code, die Dokumentation und die nachfolgend genannten Projektgrafiken gilt die [MIT-Lizenz](LICENSE), soweit daran Rechte bestehen. Wer Kopien oder wesentliche Teile weitergibt, muss den Copyright-Vermerk und den Erlaubnistext beibehalten. Das gilt auch bei kommerzieller Weitergabe. [Lizenztext der Open Source Initiative](https://opensource.org/license/mit)

| Bestandteil | Herkunft und Freigabe |
| --- | --- |
| [App-Zeichen, kleine Variante und Servermotiv](assets/app-icon/README.md) | Direkt im Projekt als SVG mit KI-Unterstützung entworfen, ohne externe Bildbestandteile. Die resultierenden PNG-, ICO- und ICNS-Dateien sowie die Kopie auf der Projektseite stehen unter der Projektlizenz. |
| [Classic-Symbole](classic/icons.js), [Netzwerkhintergrund](assets/network.svg) und [Plattformicons](classic/src-tauri/icons/) | 34 selbst definierte Bedienicons, ein gezeichneter Hintergrund und die plattformspezifischen Ableitungen des App-Zeichens unter MIT. Die [Serveransicht der Projektseite](pages/assets/serveransicht.webp) ist ein eigener Linux-Screenshot mit Beispieldaten. |
| [Stickelbroeck-Labs-Logo](assets/stickelbroeck-mark.png) und [SVG](assets/stickelbroeck.svg) | Der Herausgeber hat die Änderung und Weitergabe des Logos unter MIT am 15. Dezember 2026 ausdrücklich bestätigt. In der nativen App kennzeichnet es den Herausgeber. |
| [Bisherige grüne Serverillustration](assets/workspace-lock.png) | Die Änderung und Weitergabe unter MIT wurde am selben Tag bestätigt. Die neue App verwendet die individuell gezeichnete [SVG-Illustration](assets/app-icon/workspace.svg). |

Die Zusage des Herausgebers ist die Grundlage für die Einordnung der Bestandsbilder. Sie ist kein unabhängiger Nachweis einer lückenlosen Rechtekette. Für spätere Beiträge nur Dateien übernehmen, deren Herkunft und Nutzungsrechte dokumentiert sind.

## Name und Erkennbarkeit

Die Erlaubnis zum Kopieren der Dateien und die Benutzung eines Zeichens als Herkunftshinweis sind getrennt zu prüfen. Aus dem Entwurf folgt weder Exklusivität noch die Gewissheit, dass es keine ähnlichen Zeichen gibt. Eine frühere App namens [IT Organizer](https://appshunter.io/ios/app/it-organizer/id354016094) hatte ähnliche Funktionen. Der archivierte Eintrag belegt eine frühere Verwendung und lässt die heutige Rechtslage offen.

Für die Bewertung älterer Rechte zählen auch die konkrete Nutzung und das Schutzgebiet. Das [DPMA](https://www.dpma.de/recherchieren/schutzrechte-recherchieren/marken-recherchieren) nennt hierfür auch EUIPO und WIPO. Der urheberrechtliche Schutz einer KI-unterstützten Gestaltung hängt in Deutschland unter anderem vom persönlichen schöpferischen Beitrag ab. [§ 2 UrhG](https://www.gesetze-im-internet.de/urhg/__2.html)

## Was automatisch geprüft wird

Ziel ist die bevorzugte Auswahl von MIT, BSD oder Apache-2.0, sofern die jeweilige Lizenz eine solche Wahl zulässt. Bei kombinierten Bedingungen gelten die zusätzlichen Lizenzteile weiter. Es gibt keine pauschale Freigabe für proprietäre Komponenten. Unbekannte Paketversionen, Integritätswerte, Lizenzen und nicht geprüfte Grafiken stoppen den jeweiligen Build. Ein Versionswechsel erfordert den Abgleich von Herkunft, Paketinhalt, Lizenz, Originalhinweisen und eventuellen Quellpflichten. Erst danach die belegten Versionen und Prüfsummen im Repository ändern.

| Bereich | Umfang und Nachweis |
| --- | --- |
| [Native App und Teamdienst](native/scripts/license-evidence.json) | Beide Rust-Lockdateien mit 549 verschiedenen Cargo-Paketversionen. Davon 467 mit MIT, 47 mit Apache-2.0 und 6 mit BSD als allein ausgewählter Lizenz. Vier reguläre NuGet-Pakete in fünf Lockdateien plus 22 zusätzliche Einträge für Laufzeiten, App-Hosts und ILLink je nach Zielplattform. Alle 26 Paketmanifeste deklarieren MIT. Für ältere Pakete mit eingebetteter Windows-Laufzeit gelten zusätzliche Bedingungen. |
| [Classic, Web und npm](classic/licenses.json) | 657 Rust-Paketversionen einschließlich des lokalen GLib-Bindings sowie zwölf npm-Pakete. [Die Anleitung](classic/LICENSE-CHECK.md) beschreibt die erneute Archivprüfung. Der Paketbericht nennt auch die genauen Bezugsquellen der MPL-Komponenten. |
| [Grafiken, Fonts und Hinweise](scripts/artwork-evidence.json) | SHA-256 der MIT-Lizenz, der vollständigen Asset-Verzeichnisse, der Classic-Bedienicons und der Lizenzbeigaben. Der [Prüfer](scripts/check-artwork.py) kontrolliert je Build den benötigten Teilbestand. Er erkennt fehlende, neue, veränderte oder verlinkte Dateien. |
| [Paketinhalt](native/scripts/package-ci.py) | Zugelassene Publish-Dateien je Plattform, separater [RDP-Prüfer](native/rdp/check_distribution.py) unter Linux und Windows. Der RDP-Prüfer gleicht die Windows-DLLs mit den tatsächlich untersuchten Dateien ab. Windows-Systemkomponenten und externe Clients werden nicht als private Kopie gebündelt. |

Die [SDK-Auswahl](global.json) legt für lokale Builds aus dem Repository und für GitHub Actions .NET SDK 10.0.402 fest. Das SDK wählt standardmäßig die geprüften Pakete einschließlich ILLink 10.0.13 aus. Das [Windows-Backend](native/backend/Organizer.Backend.csproj) verwendet bei einem Publish für `win-x64` den [Sicherheitsstand 10.0.16](https://dotnet.microsoft.com/en-us/download/dotnet/10.0). Ein weiteres installiertes SDK darf diese Auswahl nicht still ändern. Für ein SDK-Update zuerst Laufzeitpakete, ILLink, App-Hosts und Lizenztexte des neuen Standes prüfen und die Nachweise zusammen mit der SDK-Auswahl aktualisieren. [Microsoft zur SDK-Auswahl](https://learn.microsoft.com/en-us/dotnet/core/tools/global-json)

Die [CI-Installation](native/scripts/setup-dotnet-ci.py) lädt für Linux x64, macOS arm64 und x64 sowie Windows x64 jeweils das Originalarchiv. Sie vergleicht vor dem Entpacken dessen SHA-512-Wert mit dem im Projekt hinterlegten Wert aus [Microsofts Versionsübersicht](https://builds.dotnet.microsoft.com/dotnet/release-metadata/10.0/releases.json). Der Lizenzbericht prüft die SDK-Texte und die beim Publish aufgelösten Laufzeitpakete separat.

Beim nativen Windows-Build kann das SDK zusätzlich Microsoft.WindowsDesktop.App.Runtime.win-x64 wiederherstellen. Für die Originalpakete [10.0.13](https://www.nuget.org/packages/Microsoft.WindowsDesktop.App.Runtime.win-x64/10.0.13) und [10.0.16](https://www.nuget.org/packages/Microsoft.WindowsDesktop.App.Runtime.win-x64/10.0.16) wurden mit `dotnet nuget verify --all` die Signaturen von Microsoft und NuGet.org geprüft. Die Lizenzdatei `LICENSE` enthält den MIT-Text mit der Zuordnung zur .NET Foundation und den Mitwirkenden. Der Prüfer vergleicht den NuGet-Inhaltshash und den Text einschließlich des Microsoft-Vermerks mit den geprüften Werten. Die Wiederherstellung allein sagt nichts darüber aus, welche Dateien im fertigen Programm enthalten sind.

Die Vorprüfung benötigt Python ab 3.11 und funktioniert ohne Netz und Paketcache. Die nativen Buildskripte, Cargo-Buildskripte und [MSBuild](native/Directory.Build.targets) führen sie aus. Bei Cargo gilt die normale Zwischenspeicherung mit Neuprüfung bei geänderten Eingaben. .NET prüft zusätzlich die wiederhergestellten Abhängigkeiten. Im macOS-Staging erfolgt die Prüfung aus dem vollständigen Projektstamm und beim Paketieren. Die Berichte der nativen Pakete prüfen die tatsächlich ausgewählten Paketversionen und Lizenztexte im Build-Cache. Der Classic-Check läuft auch in den npm-Skripten und in der Docker-Buildstufe. Die CI prüft die Eingaben vor dem Bauen.

Die Zahlen beschreiben die jeweiligen Lockbestände einschließlich optionaler Ziele und Werkzeuge. Die Bestände überschneiden sich. Ein Nachweis über die Identität einer Datei allein belegt weder ihre Urheberschaft noch alle Rechte an ihrem Inhalt. Extern installierte Programme, statisch eingebettete Fremdteile in bereits kompilierten Dateien, Systembibliotheken und Container-Basisimages außerhalb dieser Listen erfordern eine eigene Prüfung.

## Schriften und Fremdcode

| Bestandteil | Was mitgeliefert oder geprüft wird |
| --- | --- |
| Red Hat Text, Source Code Pro, Inter und JetBrains Mono | [Lizenzdateien](assets/fonts/) zusammen mit den Schriften weitergeben. Die Schriftdateien stehen unter der [SIL Open Font License](https://openfontlicense.org/open-font-license-official-text/). |
| Unicode-Ersatzschrift und Noto Emoji | [Herkunft und Prüfsummen](assets/fonts/UNICODE-FALLBACKS.json) dokumentieren insbesondere die umbenannte CJK-Ableitung. Die zugehörigen OFL-Texte beibehalten. |
| Native App | [Der Lizenzsammler](native/scripts/collect-licenses.py) erfasst pro Ziel den Cargo-Abhängigkeitsbaum samt Buildwerkzeugen, die Rust-Standardbibliothek, NuGet-Pakete und die .NET-Laufzeit. Für `self_cell` wird die Apache-2.0-Option verwendet. Für `option-ext` ist der Link zum entsprechenden Quellarchiv angegeben. Die [MPL-FAQ, Frage 8](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) erläutert den Quellzugang. |
| Teamdienst | Das Linux-Buildskript erfasst beide .NET-Laufzeitpakete einschließlich ASP.NET Core und die Pakete aus dem tatsächlichen Publish-Vorgang. |
| FreeRDP, WinPR und Windows-Laufzeitbibliotheken | [Herkunft, Nachbau und Prüfung](native/rdp/PROVENANCE.md). Für mitgelieferte Apache-Komponenten gelten die Bedingungen zur [Weitergabe einschließlich NOTICE](https://www.apache.org/licenses/LICENSE-2.0#redistribution). |
| Classic und Web | [GLib, Änderungen, stdext und Schriften](classic/THIRD-PARTY.md). Der vollständige Lockbestand samt Lizenzauswahl und Bezugsquellen wird in `THIRD-PARTY.txt` ergänzt. Vor einer Weitergabe die tatsächlich übernommenen Texte, Installer und Container-Basisimages separat prüfen. Der archivierte Webserver kompiliert im Prüfstand nicht. [Paketinformationen](classic/deploy/README.md) |

## Was vor einer Veröffentlichung noch zu prüfen ist

- **Linux** verwendet über Winit die aus [KDEs blur.xml](https://raw.githubusercontent.com/KDE/plasma-wayland-protocols/master/src/protocols/blur.xml) generierte KWin-Schnittstelle. Diese XML-Datei trägt LGPL-2.1-or-later. Die Schnittstellennamen sind im Linux-Frontend nachweisbar. Der Lizenzbericht enthält den Text und die Zuordnungen. Der [Quellenexport](native/scripts/export-linux-sources.py) erzeugt zu jedem Linux-Archiv eine eigene Quelldatei mit dem zugehörigen Frontend, Lockdateien, Buildprüfung, Originalquellen von `wayland-protocols-plasma` und `option-ext` sowie einer Anleitung zum Austausch. Zwei lokale Neubauten mit überschriebenen Quellen gelangen. Das zugehörige Archiv dauerhaft neben der Binärdatei anbieten. Die rechtliche Einordnung der generierten Bindungen bleibt offen. [LGPL 2.1, insbesondere §§ 5 und 6](https://opensource.org/license/lgpl-2-1)
- **Windows x64 ab 1.1.3** setzt eine [separat installierte .NET-Laufzeit](https://learn.microsoft.com/en-us/dotnet/core/deploying/single-file/overview) voraus. Laut [Microsofts Lizenzübersicht](https://github.com/dotnet/core/blob/main/license-information-windows.md) unterliegen insbesondere CoreCLR und die eingebettete Windows-Laufzeit der [Microsoft .NET Library License](https://dotnet.microsoft.com/en-us/dotnet_library_license.htm). Die gesonderten Weitergabebedingungen betreffen weiterhin ältere Pakete mit dieser Laufzeit. 1.1.3 enthält den MIT-lizenzierten Programmstarter aus `Microsoft.NETCore.App.Host.win-x64`, die eigenen Assemblies und die geprüften verwalteten Bibliotheken. Der [Paketprüfer](native/scripts/check-windows-bundle.py) prüft den Maschinencode des Starters, die Dateiliste im .NET-Bundle und den Verweis auf Microsoft.NETCore.App 10.0.16. Die Windows-Laufzeit für den CI-Test bleibt außerhalb des Pakets. Auch das [automatische KICO-Update von 1.1.2](native/distribution/README.md#windows-x64-mit-rdp--113) enthält keine Windows-Laufzeit. Fehlt eine passende Installation, lädt der Client das unveränderte Microsoft-Archiv direkt vom Hersteller ins Benutzerprofil und prüft die SHA-512 des Archivs sowie die einzelnen Dateien. Die lokale Rückfallkopie stammt aus der Installation des Benutzers.
- **Linux-RDP ab 1.1.11** enthält FreeRDP und WinPR 3.34.2 unter Apache-2.0 als statisch eingebundene Bibliotheken. Der [Gateway-Patch](native/rdp/freerdp-3.34.2-rdg-close.patch) gehört zum [Nachbau](native/rdp/README.md#linux). Das [Buildskript](native/rdp/build-linux-stable.sh) erfasst die Änderungen am Gateway-Code, den Lizenztext und die Hinweise zur Unicode-Konvertierung von WinPR. Der Build verwendet aus dem OpenSSL-Quellarchiv 3.5.10 nur die Header. OpenSSL 3 und zlib stellt das Zielsystem zur Laufzeit bereit.
- **Windows-RDP und Windows-Hilfsprogramme** verwenden [OpenSSL 3.5.10 LTS](https://openssl-library.org/source/) sowie FreeRDP/WinPR 3.34.2. Der [Nachbau](native/rdp/PROVENANCE.md) erfasst sechs DLLs und die zugehörigen Lizenztexte. Für die GitHub-Ausgabe werden die Rust-Programme mit MinGW-w64 gebaut. Der [Update-Assistent](native/backend/WindowsRdpTransition.cs) ist eine umbenannte Kopie des signierten Backends. Die zugehörigen Lizenzhinweise des ZIPs gehören auch zur Weitergabe des Assistenten.
- **macOS** erfordert eine Prüfung der konkret verwendeten SDK-Bedingungen und der Hinweise zu [objc2](https://raw.githubusercontent.com/madsmtm/objc2/d7d2fa23ceaa5e6096c923b081040e5d81b3b9df/LICENSE.md) sowie einen Test auf einem Mac.
- **Alle Systeme** aus einem reproduzierbaren Quellstand bauen. Lizenzberichte, Hinweise mit `REVIEW`, mitgelieferte Dateien und Quelllinks am tatsächlichen Archiv prüfen. Quellstand, Prüfsummen und erforderliche Fremdquellen zusammen archivieren. Die Tests erkennen technische Lücken und entscheiden keine Rechtsfragen.

## Lokale Prüfungen ohne Veröffentlichung

```sh
python3 scripts/check-artwork.py
python3 scripts/check-classic-licenses.py
python3 native/scripts/collect-licenses.py --check-locks
python3 native/tests/distribution_policy_test.py
python3 native/tests/source_export_test.py
python3 native/tests/app_icon_test.py
python3 native/tests/collect_licenses_test.py
python3 native/tests/package_ci_test.py
python3 native/rdp/test_distribution.py
npm test
```
