# Prüfstand – native Ausgaben

## Desktop 1.2.0 am 19. Dezember 2026

[GitHub-Release](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.2.0) · [Paketprüfsummen](distribution/README.md#version-120) · [Quellstand 84820c4](https://github.com/ST1CKEL/it-organizer-pro/tree/84820c4fceaaf6288192c936b7f688b7f6540e79)

Die vier signierten Archive stammen vom selben Quellstand. Die Prüfungen liefen mit separaten Testbeständen. Die SHA-256-Werte der 15 GitHub-Dateien stimmen mit den für KICO vorbereiteten Dateien überein. Die vier Paketsignaturen und die Signatur der Prüfsummenliste wurden gegen den bisherigen Herausgeberschlüssel geprüft.

- **macOS** – Die beiden bisherigen Versionen 1.1.0 erstellten jeweils Testtresore und Sicherungen. Die Pakete für Apple Silicon und Intel migrierten die Bestände und öffneten Sicherungen beider Generationen. Der Austausch neuer Sicherungen zwischen den Architekturen gelang in beide Richtungen. Je Paket bestanden 209 Integrationsprüfungen für MCP, Bestandsverwaltung und Verbindungen. Alle neun Programmdateien und Bibliotheken pro App enthalten nativen Code für die Zielarchitektur. Der zusätzliche lokale Intel-Test lief unter Rosetta. Auf den GitHub-Runnern liefen die Tests nativ. Die Tests haben keine Fingerabdrücke angemeldet.
- **Linux** – Die Updatetests über eine getrennte KICO-Instanz führten 1.1.2 und 1.1.11 auf 1.2.0. Der neue Build lädt unter Debian 12 alle fünf Programme mit den vorhandenen Systembibliotheken. Unter Ubuntu 24.04 und Arch Linux ließen sich Testtresore öffnen und das RDP-Modul starten. Die Oberfläche benötigt wie 1.1.11 glibc 2.35. Der Inhalt des veröffentlichten Quellarchivs stimmt nach dem Entpacken mit einem getrennten Export überein.
- **Windows** – In der Windows-11-VM blieben bei der Migration von 1.1.10 die Serverkennung, der Testzugang und die Tabzuordnung erhalten. Die Updateprobe wurde erfolgreich wiederholt. Alle zwölf ausführbaren Dateien und Bibliotheken enthalten das bisherige Authenticode-Zertifikat.

Der [plattformübergreifende CI-Lauf](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/50477718147) verwendet denselben Produktcode. Für Xcode 16 wurde im [Pakettest](https://github.com/ST1CKEL/it-organizer-pro/commit/3c76b9c29d31c976712f2b3563a439ac1285042e) die Reihenfolge der `lipo`-Argumente korrigiert.

## Tresor, Komplettsicherungen und MCP am 19. Dezember 2026

Lokale Entwicklungsvorschau für macOS ARM64. Die Prüfungen verwenden künstliche Daten und temporäre Verzeichnisse.

- Die Backend-Tests prüfen die Umstellung von PBKDF2 auf Argon2id, den zufälligen Datenschlüssel, die Authentifizierung der Datei und des verschlüsselten Schlüssels, lokale Wartezeiten, Passwortwechsel sowie die Wiederherstellung auf einem leeren Zielgerät. Eine alte Sicherung bleibt beim Öffnen unverändert.
- 131 native Teamprüfungen und 19 Vergleichsprüfungen bestanden. Sie umfassen verschlüsselte Teamdateien, vertauschte Dateien, Wiederherstellung mit Vorgängerkopie sowie unabhängige Sicherungspläne unter dem Masterpasswort. Die Linux-spezifische TLS-Prüfung ist auf macOS ausgenommen.
- 149 Oberflächentests liefen jeweils mit und ohne das Merkmal `ui-test`. Hinzu kommen sechs Rust-Tests des Migrationsmoduls.
- Die MCP-Tests verwenden echte lokale Prozesse und temporäre Freigaben. Sie prüfen abgewiesene Leseoperationen, Einzelbestätigung, Widerruf, geänderte Ziele, verborgene Befehlsausgabe und lokale Passworterzeugung. SSH und VNC liefen gegen lokale Testgegenstellen. Bei RDP wurden Startanforderung und Zielprüfung getestet. Eine Live-Anmeldung an einem Windows-Server und eine Entsperrung mit echtem Fingerabdruck stehen für diesen Stand aus.

## macOS 1.1.10 auf Apple Silicon am 18. Dezember 2026

Lokale Entwicklungsvorschau auf Basis von `efd8f91`, getestet unter macOS 27.2.1 auf ARM64. Der Build verwendete .NET SDK 10.0.402, Rust 1.98.1 und Python 3.12.16. Die installierte App und der persönliche Arbeitsbereich blieben unverändert.

- Die Backend-Suite einschließlich Geräteentsperrung mit Testanbieter sowie der gesonderte RDP-Test für verzögerte Anmeldungen bestanden. 148 Frontend-Tests und sechs Migrationstests waren erfolgreich. Elf ausgewählte grafische Szenarien prüften unter anderem kleine Fenster, die RDP-Schnellverbindung, Sicherheitseinstellungen, Sperrbildschirm und Tastaturabläufe.
- Das Paket ließ sich mit und ohne integriertes RDP bauen und ad hoc signieren. Die Pakettests verwendeten temporäre Arbeitsbereiche für Teamidentität, Schlüssel, Sicherung, Sperren, erneutes Öffnen und Sitzungsnamen. Beim portablen Paket bestanden zusätzlich der Import einer Classic-Testsicherung sowie die lokalen SSH-, VNC- und MCP-Tests.
- Das [portable RDP-Modul](rdp/README.md#macos) bestand die vier Gateway-Tests mit In-Memory-Verbindungen und 16 lokale TLS-Fälle. Eine angepasste FreeRDP-Beispielgegenstelle auf `127.0.0.1` prüfte mit einem Wegwerfkonto die NLA-Anmeldung und die Ablehnung eines falschen Passworts. Bei Anforderung von einem und zwei Monitoren wurden synthetische Vollbilder mit 1280 × 720 Pixeln, Teilbilder mit 32 × 32 Pixeln, Mausbewegung, Tastendruck und Loslassen sowie das reguläre Trennen geprüft.
- Die Touch-ID-Erweiterung erkannte den Sensor und die Secure Enclave ohne Anmeldedialog. Der Zugriff auf einen temporären biometrisch gebundenen Schlüssel scheiterte bei gesperrter Interaktion wie erwartet. Ein separater Testschlüssel bestätigte die Ver- und Entschlüsselung mit CryptoKit HPKE und die Ablehnung einer falschen Bindungs-ID. Tests mit einem simulierten Anbieter prüften die ausdrückliche Einrichtung, Abbruch, bestehende Bindung und Entsperrung mit Passphrase.
- Neun isolierte Tests des Sperrbildschirms mit temporären Tresoren und simulierter Touch-ID-Bestätigung prüften die Auswahl vor und nach der Passworteingabe, Maus und Tastatur, den zweiten Versuch nach einer falschen Passphrase, beide Abbruchwege, den normalen Login und die sichtbare Fehlermeldung bei abgelehnter Bestätigung.
- Eine Entsperrung mit echtem Fingerabdruck, ein Intel-Mac, reale Mehrmonitor-Hardware und eine Verbindung zu Windows Server über RD-Gateway mit MFA waren nicht Teil der Prüfung. Die Vorschau wurde weder notarisiert noch veröffentlicht.

## Linux 1.1.11 am 18. Dezember 2026

Das signierte [Linux-x64-Paket](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.11-linux) aus [be9354d](https://github.com/ST1CKEL/it-organizer-pro/tree/be9354d71e77e636656572c5a49f6b3ce93a0964) umfasst 57.376.269 Bytes. Die SHA-256-Prüfsumme lautet `f5a26f1e06ac851706e350eedeea0fd35eb835a8d27cb645cc719a98db517b5c`.

### Windows Server, Active Directory und Duo

Der Test steuerte das unveränderte Linux-Backend über die Desktop-Schnittstelle. Er öffnete je eine RDP-Sitzung zu Windows Server 2025 direkt und über ein isoliertes RD-Gateway. Für den zweiten Lauf war der direkte Netzwerkpfad gesperrt. Die Ereignisprotokolle bestätigten die AD-Anmeldung am Gateway und am Ziel. Duo protokollierte eine bestätigte Push-Anfrage. Das Plug-in meldete den Erfolg nach 10,86 Sekunden. Vom Verbindungsaufruf bis zum ersten Bild mit 1280 × 720 Pixeln vergingen 23,61 Sekunden. Die Zeiten sind Einzelmessungen.

In beiden Sitzungen öffnete **Win+R** den Dialog **Ausführen** und **Esc** schloss ihn. Die Texterkennung bestätigte jeden Zustand anhand von zwei aufeinanderfolgenden Bildern. Über das Gateway erkannte sie den geschlossenen Dialog nach 1,12 Sekunden. Ein separater [Oberflächentest](frontend/src/rdp_tabs.rs) prüfte die Rückgabe des Tastaturfokus und dass der Menüklick lokal bleibt. Im Serverlauf wurden die Tasten direkt über die Desktop-Schnittstelle gesendet.

Während der Gateway-Sitzung waren ein Kanal und zwei TCP-Verbindungen aktiv. Nach Ereignis 303 zeigte der laufende Gateway-Dienst in drei Messungen zwischen 1,44 und 8,18 Sekunden weder aktive Kanäle noch verbundene oder in `CLOSE_WAIT` verbliebene Testsockets. Der RDP-Prozess endete. Anschließend wurde die getrennte Sitzung auf dem Ziel abgemeldet.

### Paket und Aktualisierung

Unter Ubuntu 24.04 und Arch Linux öffnete das Backend einen Testtresor und meldete internes RDP ohne installierte FreeRDP- oder WinPR-Bibliotheken. Auf Debian 12 beschränkte sich die Prüfung auf das Auflösen der dynamischen Verweise der fünf Programme. Der [lokale RDP-Test](rdp/test_embedded.py) prüfte unter anderem die automatische Anmeldung nach erneutem Entsperren, einen falschen Zertifikatfingerabdruck und das Verhalten bei verweigerter Versiegelung des RDP-Moduls.

Die unveränderten Linux-Backends 1.1.2 und 1.1.10 luden das signierte Archiv vom isolierten KICO-Testdienst und prüften die Signatur. Für 1.1.11 antwortete der Dienst mit HTTP 204. Diese Prüfung umfasste den Download und die Verifikation, ohne die Anwendung zu ersetzen oder neu zu starten.

## Linux 1.1.10 am 18. Dezember 2026

Das [Linux-x64-Archiv](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.10-linux) aus [7d3885a](https://github.com/ST1CKEL/it-organizer-pro/tree/7d3885a031b9d4553e01a3ce35ea118ec6fb55ad) umfasst 56.244.791 Bytes. Die SHA-256-Prüfsumme lautet `d7250091c5578657a5c4238a63b1bff51fb8914577a9279370a4cb4b0d7c455b`. Von GitHub und KICO wurden alle sechs Linux-Dateien erneut heruntergeladen. Die Dateien waren paarweise bytegleich. Die beiden Minisign-Signaturen und alle vier Einträge der [Prüfsummenliste](https://download.kico-dev.de/it-organizer-pro/1.1.10/SHA256SUMS-linux) stimmen.

### Automatisches Update unter Fedora 45

Die unveränderte Oberfläche aus dem veröffentlichten 1.1.2-Archiv lief unter Xvfb mit einem separaten Benutzerverzeichnis und einem verschlüsselten Testbestand. Der Test betätigte unter **Einstellungen → App-Info** die Schaltfläche **Update installieren und neu starten**. Er maß bis zum Prozesswechsel von Oberfläche und Backend und prüfte anschließend den angezeigten Versionsstand. Die Zeiten sind Einzelmessungen.

| Ausgangslage | Isolierter KICO-Testdienst | Öffentlicher KICO-Dienst |
| --- | --- | --- |
| 1.1.2 direkt auf 1.1.10 | 2,09 s | 4,40 s |
| 1.1.0 mit Original-Assistent auf 1.1.2, danach In-App-Update | 2,04 s für den zweiten Schritt | 4,21 s für den zweiten Schritt |

Alle vier Durchläufe bestätigten dieselben 19 Dateien und Berechtigungen. Der verschlüsselte Tresor und eine zusätzliche persönliche Testdatei blieben bytegleich. Die ursprüngliche Passphrase öffnete den Bestand mit derselben Server-ID. Die erneute Suche unter 1.1.10 ergab HTTP 204.

Im isolierten Test führte ein geändertes Bit im Download zur Ablehnung. Ein erster, unveröffentlichter Build scheiterte bei der Startbestätigung. Die Rücknahme stellte die 19 ursprünglichen Dateien und Rechte wieder her. Der [korrigierte Paketbau](distribution/README.md#paketbau-für-den-wechsel-von-112) erhält das genaue Lesefenster des alten Updaters. Der entpackte Inhalt von `System.IO.Pipes.dll` stimmt mit dem .NET-Laufzeitpaket 10.0.16 überein.

### Integriertes RDP und Systembibliotheken

Das aktualisierte Backend öffnete über die Desktop-Schnittstelle mit einem eigenen Testbestand echte NLA-Sitzungen zum lokalen FreeRDP-Shadow-Server. Der [Test](rdp/test_embedded.py) prüfte die Schnellverbindung, das Ablehnen eines falschen Fingerabdrucks und die automatische Anmeldung mit einem gespeicherten Profil nach erneutem Entsperren. Er empfing Bildwechsel mit 1280 × 720 Pixeln, sendete Maus- und Tastaturereignisse, forderte Layouts für einen und zwei Monitore an und prüfte den Sitzungsabbau. Die laufende Moduldatei stimmte mit der SHA-256 in `BUILD-INFO.json` überein. FreeRDP und WinPR hatten die Version 3.34.2.

Ein alter Helfer im Programmordner blieb ungenutzt. Bei defekter FreeRDP-Bibliothek war internes RDP deaktiviert und der Tresor weiterhin zugänglich. Die dynamischen Verweise aller fünf Programme ließen sich in Debian 12 und Ubuntu 24.04 auflösen. Unter Ubuntu öffnete das Backend einen Testbestand ohne FreeRDP. Die vollständige Oberfläche wurde unter Fedora geprüft. Windows Server, Active Directory und MFA über ein RD-Gateway waren in diesem Linux-Test nicht beteiligt.

## Windows 1.1.10 am 18. Dezember 2026

Das signierte [Windows-x64-Paket](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.10) wurde aus [2734a7d](https://github.com/ST1CKEL/it-organizer-pro/tree/2734a7d9fb19a7f5d8fb24d4253afc98f4d6950c) erstellt. Das ZIP enthält 23 Dateien und ist 27.963.399 Bytes groß. SHA-256 ist `b4f8c17a01677d60e7d806a0913a3aec94a21b3b84ecdd549699bf0b3f1b69f8`.

### Paket und automatische Prüfungen

- Zwei getrennte Builds des unsignierten RDP-Moduls ergaben acht bytegleiche Dateien. Gegenüber 1.1.9 änderten sich `libfreerdp3.dll` und der Lizenzhinweis. Die [Quellen und Prüfsummen](rdp/PROVENANCE.md) beschreiben den Nachbau.
- Sechs EXE-Dateien und sechs DLLs wurden mit dem selbst ausgestellten Herausgeberzertifikat signiert. Der Abgleich mit den unsignierten Programmen, die RFC-3161-Zeitstempel sowie die Minisign-Signaturen von ZIP und Prüfsummenliste bestanden die Prüfung.
- 144 Oberflächentests und 105 RDP-Prüfungen mit Testprozess deckten unter anderem die Diagnose, den Verbindungsabbruch und das Ausbleiben automatischer Wiederholungen ab. Unter Linux bestanden 16 lokale TLS- und NLA-Fälle sowie die Tests mit einem und zwei Monitoren, Eingabe und Transportverlust.
- 41 lokale KICO-Tests prüften Versionsauswahl, Paketintegrität und Rücknahme. Zwei HTTPS-Testrunden mit parallelen Anfragen und eigenen Testsignaturen prüften die Updatewege für 1.1.1 bis 1.1.10. Für 1.1.9 wurde direkt 1.1.10 angeboten. Für 1.1.10 gab es kein weiteres Update.

### Verbindungsabbau unter kontrollierten Bedingungen

Im [Gateway-Test](rdp/test_gateway.c) blieb TLS nach der vollständigen WebSocket-Schlussantwort geöffnet. Vor der Änderung wartete der Client noch 251 ms. Danach endete der Leseversuch im selben Millisekundentakt. Bei bereits empfangenem TLS-Abschluss schrieb der Client keine weiteren Gateway-Anwendungsdaten. Die reguläre TLS-Abschlussnachricht blieb erhalten. Diese Messungen stammen aus lokalen TLS-1.3-Verbindungen im Speicher. Sie beschreiben keine garantierte Dauer im Netzwerk.

### In der App von 1.1.9 auf 1.1.10

Die Windows-11-VM lud das vollständige signierte ZIP über einen isolierten HTTPS-Dienst mit den für KICO vorbereiteten Metadaten. Nach dem automatischen Neustart meldeten Frontend und Backend 1.1.10. Alle 23 Dateien entsprachen dem Paket, der verschlüsselte Tresor blieb bytegleich. Die Prüfung dieses Installationsvorgangs fand vor der öffentlichen Freigabe statt.

### Active Directory und Duo am RD-Gateway

Domänencontroller, Zielserver und RD-Gateway liefen in getrennten Windows-Server-2025-VMs. Der Client konnte nur über das Gateway zum RDP-Ziel gelangen. Gateway und Ziel verwendeten unterschiedliche Domänenkonten. Das Duo-Plug-in am Gateway verlangte MFA und sperrte den Zugriff bei Nichterreichbarkeit. Die Laborkonfiguration nutzte weder Entra MFA noch den zentralen NPS aus dem früheren Test.

Die folgenden Werte stammen aus dem Windows-Anwendungsprotokoll des Gateway-Plug-ins, jeweils vom Benutzernamenseintrag bis zur Entscheidung. Die in der App angezeigte Dauer misst den vollständigen Verbindungsversuch ab dem Start am Client.

| Fall | Dauer im Plug-in | Ergebnis |
| --- | ---: | --- |
| Verbindung zum Duo-Endpunkt am Gateway blockiert | 0,189 s | Kein Push, kein Zugang. Die API-Prüfung bestätigte vor und nach der Sperre HTTP 200 und währenddessen einen Verbindungsfehler. |
| Duo erreichbar, Anwendung für alle gesperrt | 0,251 s | Der echte Duo-Dienst verweigerte den Zugriff wegen der Anwendungsrichtlinie. Im Duo-Protokoll kam genau eine Ablehnung ohne Push hinzu. |

Beide Versuche erreichten die Domäne erfolgreich (Ereignis 4776 mit Status 0x0, am Gateway 4624 vom Typ 3). Das Gateway meldete jeweils Ereignis 201 mit Fehler 23003. Es gab keine Anmeldung am RDP-Ziel, keinen automatischen Folgeversuch und anschließend weder einen offenen Gateway-Kanal noch einen laufenden RDP-Hilfsprozess. Das Labor bildete einen sofortigen Verbindungsfehler nach. Ein längerer Ausfall bei Cisco wurde nicht simuliert.

**Anzeige und Zwischenablage** – In beiden Fällen zeigte die App die verweigerte Zugriffsprüfung mit den möglichen MFA-Ursachen. Die tatsächliche Ursache war anhand der Dienstprotokolle zu erkennen. Nach dem Ausfalltest enthielt die kopierte Windows-Diagnose ausschließlich App-Version, RDP-19, Verbindungsweg, Schritt und Dauer. **Anmeldung prüfen …** öffnete den Dialog mit getrennten Konten für Gateway und Ziel. Öffnen und Abbrechen starteten keine neue Verbindung.

**Hinweis zum Verbindungsende** – Beim Ausfalltest endete der lokale TCP-Vermittler regulär. Bei der Ablehnung durch die Anwendungsrichtlinie meldete er rund 238 ms nach dem Ende der Gegenrichtung einen Schreibfehler (`Broken pipe`) für 24 Byte. Eine reguläre TLS-Abschlussnachricht hatte im separaten Labortest dieselbe Länge. Der Inhalt der verschlüsselten Daten in der VM ist damit nicht nachgewiesen. Die Kontrolle am Gateway ergab null aktive Kanäle, null bestehende Testverbindungen und keinen Socket im Zustand `CLOSE_WAIT`.

**Testgrenzen** – Die Ablehnung durch die Duo-Richtlinie ist von einer manuellen Ablehnung am Telefon zu unterscheiden. Eine bestätigte Duo-Anmeldung mit Desktop, eine manuelle Ablehnung und ein unbeantworteter echter Push wurden für dieses Paket bisher nicht geprüft.

## Windows 1.1.9 am 18. Dezember 2026

Geprüft wurde das signierte [Windows-x64-Paket](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.9) aus [Commit c8324e01517ff97843d4c753afa7fdac37f10f8b](https://github.com/ST1CKEL/it-organizer-pro/tree/c8324e01517ff97843d4c753afa7fdac37f10f8b). Das ZIP umfasst 27.940.415 Bytes. SHA-256 ist `752cd3080b09db1a6d918a5ebb2a58c227ba883503a2de8c4a46d89fa8f8c154`.

### Testaufbau

Vier getrennte VMs dienten als Windows-11-Client (Enterprise Evaluation, Build 26300, .NET 10.0.16 x64), Domänencontroller, RDP-Ziel mit zentralem Netzwerkrichtlinienserver (NPS) und Microsoft RD-Gateway. Die drei Server liefen mit Windows Server 2025, Build 26100. Der Client nutzte Mesa außerhalb der App. Die isolierte Windows-Evaluierung war nicht aktiviert. Die Lizenzkonfiguration blieb unverändert.

Das Gateway und das Ziel verlangten getrennte AD-Konten. Die direkte Gegenprobe mit einem deaktivierten Domänenkonto scheiterte am Domänencontroller und am Ziel mit `0xc0000072`. Der zusätzliche Prozessbeobachter erfasste den rasch beendeten Helfer beim Negativtest mit 1.1.8 nicht vollständig. Die wiederholte Anmeldung im Tab bestätigte die Ablehnung. Anschließend wurde das Konto mit demselben Kennwort aktiviert. Die Test-PKI stellte Zertifikate und signierte Sperrlisten für beide Endpunkte bereit.

Die Verbindungsrichtlinie (RD CAP) lag auf dem zentralen NPS. Der lokale NPS leitete die Anfragen weiter. Die beiden RADIUS-Zeitwerte blieben bei 60 Sekunden. Eine separate Ressourcenrichtlinie (RD RAP) beschränkte den Zugriff auf das Testziel. Nach der ersten Anmeldung prüfte ein NPS-Testanbieter für jede Anfrage eine eigene, außerhalb der Windows-Gäste signierte Entscheidung. Microsoft Entra MFA und Duo wurden nicht getestet.

### Was bei verspäteter MFA passiert

Die Messung beginnt am zweiten Faktor. Es gab keine zusätzliche Wartezeit vor TLS. Der Testanbieter prüfte auch die Bindung der Signatur an die jeweilige Anfrage. Eine Freigabe am NPS (6272) galt erst nach den Gateway-Ereignissen 200, 300 und 302 sowie einer bestätigten Eingabe am Ziel als erfolgreicher Desktopzugriff.

| Client | IasTimeout am Gateway, dezimal | Bis zur signierten Entscheidung | Ergebnis |
| --- | ---: | ---: | --- |
| 1.1.8 | fehlte | 47,149 s | NPS und Proxy meldeten 6272, keine Gateway-Entscheidung. Die App meldete eine Zeitüberschreitung. |
| Microsoft mstsc | fehlte | 47,317 s | NPS und Proxy meldeten 6272. Der Client meldete `0x204`, kein Tunnel. |
| 1.1.8 | 75 | 47,386 s | Keine Gateway-Entscheidung und kein Tunnel. |
| 1.1.8 | 75 | 2,615 s | Auch die schnelle Freigabe erreichte das Gateway nicht rechtzeitig. |
| 1.1.8 | 75000 | 50,897 s | Desktop bedienbar, Trennung mit Ereignis 303 und ohne verbleibende HTTPS-Verbindung. |
| 1.1.8 | nach Rücknahme wieder fehlend | 4,591 s | Wiederaufnahme und Eingabe in derselben Sitzung erfolgreich. |

Die erste Anmeldung über das Gateway in 1.1.8 nutzte NTLMv2. Der Microsoft-Client und die anschließenden Anmeldungen über IT-Organizer verwendeten Kerberos. Konto, Richtlinien und zweiter Faktor blieben gleich. Am Gateway waren nach den fehlgeschlagenen Versuchen HTTPS-Verbindungen in `CLOSE_WAIT` zu sehen, die beim jeweiligen Dienstneustart verschwanden. Es gab dabei keine RDP-Kanäle.

### Lokale Einstellung des Gateways

Die Windows-Ereignisaufzeichnung zeigte beim Dienststart den Abruf von `IasTimeout` durch den Prozess von `TSGateway`. Beim ersten Start fehlte der Wert. Beim späteren Abruf des neu gesetzten DWORD meldete Windows Erfolg. Die [Microsoft-Anleitung für die zentralen RADIUS-Zeiten](https://learn.microsoft.com/en-us/entra/identity/authentication/howto-mfa-nps-extension-rdg) betrifft eine andere Einstellung. Für `IasTimeout` haben wir keine öffentlich dokumentierte Vorgabe gefunden. Die Wirkung von 75 und 75000 in diesem Aufbau spricht für Millisekunden. Eine allgemeine Aussage über die Einheit, den Standardwert oder andere Serverversionen lässt sich daraus nicht ableiten.

Das [Skript](rdp/RdGatewayMfa.ps1) ist in der signierten Desktop-App enthalten. Seine SHA-256-Prüfsumme im Windows-Paket lautet `eef2a17b7fcdc48c16919a9e981b30970bfb4efa1a2c3946f52f9b448a3c0215`. Der [Ablauf für die Administration](rdp/README.md#lange-mfa-freigaben-am-rd-gateway) trennt die Änderung des Werts vom Dienstneustart. Bei der ersten Rücknahme dauerte der reguläre Neustart des Dienstes rund 76 Sekunden.

Unter Windows PowerShell 5.1 las der Statusaufruf den ursprünglichen Zustand aus. `-Action Apply -WhatIf` änderte nichts. `-Action Apply` setzte den fehlenden Eintrag auf 75000, der nächste identische Aufruf meldete `Changed = False`. Nach dem regulären Neustart las der Dienst die Einstellung erfolgreich. Die Prüfung von CAP, RAP und NPS ergab unveränderte Richtlinien.

### Update und Skriptexport

Die veröffentlichte 1.1.8 erhielt die neuen KICO-Metadaten und das signierte ZIP über einen isolierten HTTPS-Dienst. Nach **Update installieren und neu starten** lief 1.1.9 ohne separaten Assistenten aus demselben Verzeichnis. Alle 23 Dateien entsprachen dem Release-ZIP. Der verschlüsselte Tresor war bytegleich und die erneute Updatesuche lieferte HTTP 204. Unter **Gateways → MFA bestätigt, aber kein Desktop?** speicherte der Windows-Dateidialog das Skript mit 3.656 Bytes. Die exportierte Datei, die eingebettete Datei im signierten Programm, der Quellstand und das am Gateway geprüfte Skript stimmten bytegenau überein.

### MFA mit der aktualisierten App

- **Freigabe** – Die externe Entscheidung erfolgte nach 47,764 Sekunden. Der zentrale NPS bestätigte sie nach 47,828 Sekunden. Der lokale Proxy meldete 6272, das Gateway 200, 300 und 302. Der erste sichtbare Desktop erschien nach 93,47 Sekunden seit dem Aufruf einschließlich der Wartezeit vor der TCP-Verbindung. Die bestehende AD-Sitzung wurde bei automatischer Auflösung von 976 × 536 Pixeln bedienbar. Das Testfenster bestätigte Eingabe 3, blieb unter **Nur ansehen** bei 3 und bestätigte nach Freigabe der Bedienung Eingabe 4.
- **Trennung** – Das Gateway bestätigte den Kanalabschluss mit 303. Die lokale TCP-Weiterleitung meldete nach Datenstromende auf der Serverseite noch einen fehlgeschlagenen Schreibversuch von 24 Bytes. Der Helfer beendete sich mit Exitcode 0. Es blieb weder ein Gateway-Kanal noch ein zugehöriger Socket in `CLOSE_WAIT`.
- **Ablehnung** – Die externen Entscheidungen nach 51,256 und 47,708 Sekunden wurden nach 51,313 und 48,391 Sekunden am NPS bestätigt. NPS und Proxy meldeten jeweils 6273. Das Gateway meldete 201. Die App zeigte die Zugriffsverweigerung im Tab an. Es gab weder einen Tunnel noch eine Anmeldung am Ziel. Die lokale TCP-Weiterleitung registrierte auch bei beiden Ablehnungen nach dem Verbindungsende noch einen Schreibversuch von 24 Bytes.
- **Abbruch** – Der Client schloss die Verbindung 0,509 Sekunden nach dem Klick auf **Abbrechen** während der laufenden MFA. Am Gateway blieb sie bis zur Entscheidung in `CLOSE_WAIT`. Die anschließende Freigabe nach 47,582 Sekunden (NPS nach 47,625 Sekunden) führte zu 200 und unmittelbar danach zur Abmeldung. Es folgten weder Ressourcenfreigabe noch Tunnel oder Anmeldung am Ziel. Der Helfer blieb beendet.
- **Direkte Verbindung** – Die direkte AD-Anmeldung mit 1.1.9 gelang im Tab. Der Helfer verband sich nur zum Ziel auf TCP 3389. Zwei weitere HTTPS-Verbindungen zum Gateway gehörten zum Windows-Sicherheitsdienst. Es gab dabei keinen neuen RDP-Tunnel. Das Testfenster bestätigte Eingabe 5 in derselben Sitzung. Die Sitzung ließ sich regulär trennen.

Für alle zehn Entscheidungen wurde die Signatur unabhängig überprüft. Für alle drei geöffneten Gateway-Tunnel der Testreihe lag das zugehörige Abschlussereignis 303 vor.

### Rücknahme am Testgateway

Nach den Tests zeigte das mit der exportierten Datei bytegleiche Skript den DWORD-Wert 75000 an. Bei `-Action RestoreDefault -WhatIf` blieb er unverändert. `-Action RestoreDefault` entfernte ihn und meldete `Changed = True`. Die Wiederholung meldete `Changed = False`. Der abschließende Status zeigte den ursprünglichen Zustand ohne Eintrag. Nach dem regulären Neustart bestätigte die Windows-Ereignisaufzeichnung den erfolglosen Lesezugriff auf den entfernten Wert (`0xC0000034`). Gateway, NPS und Webdienst liefen wieder. Am Gateway gab es keine offenen Kanäle, etablierten HTTPS-Verbindungen oder Verbindungen in `CLOSE_WAIT`.

### Automatische Prüfungen

- Unter Windows und Linux bestanden jeweils 88 RDP-Prüfungen. Dazu gehörten zwei gleichzeitige Verbindungen mit getrennten Freigabe- und Ablehnungsentscheidungen nach mehr als 40 Sekunden.
- Unter Linux bestanden alle 16 TLS-Prüfungen sowie die lokalen Verbindungs-, Anzeige- und Gateway-Tests. Bei einem ersten Lauf neben parallelen Builds lief eine Prüfung in ein Zeitlimit. Der separate Lauf bestand mit unverändertem Code.
- 141 Tests der Oberfläche sowie sechs Tests der Migrationskomponenten bestanden. Der erneute Bau des Windows-RDP-Moduls ergab dieselben unsignierten Dateien wie bei 1.1.8.
- Die Prüfung des ZIP und der Prüfsummen mit Minisign sowie der Authenticode-Signaturen und RFC-3161-Zeitstempel aller sechs Programme und sechs DLLs war erfolgreich. Das selbst ausgestellte Herausgeberzertifikat kann eine Windows-Warnung auslösen.

## Windows 1.1.8 am 18. Dezember 2026

Geprüft wurde das signierte [Windows-x64-Paket](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.8) aus [diesem Quellstand](https://github.com/ST1CKEL/it-organizer-pro/tree/5f226f8559569de47bf9badbf771e948ba6fce70). Das ZIP umfasst 27.934.456 Bytes. SHA-256 ist `3ec4acf61e4fcd6455cc8058ec4697d57e4cfcb6c5113f16d713c3d2931ea494`.

### Vorprüfung

Die 85 RDP-Prüfungen mit simuliertem Helfer unter Windows und Linux deckten unter anderem die verspätete Freigabe, den Abbruch während der Anmeldung, die Sperre des Tresors und die Fehlermeldungen für Gateway und Ziel ab. Weitere 16 TLS-Prüfungen umfassten auch das Beenden des Helfers, während der HTTPS-Testserver seine Antwort zurückhielt. Die Tests am lokalen FreeRDP-Server bestanden mit einem und zwei Monitoren.

Ein [separater Test](rdp/test_gateway.c) baute den gepatchten Gateway-Code unter Linux gegen FreeRDP 3.34.2. Er prüfte im Speicher die HTTP- und WebSocket-Abschlüsse vor und nach Kanalöffnung, den Erhalt des Treiberfehlers bei der Trennung und die Frist bei fehlender Tunnelantwort. Für die letzte Messung wurde die Antwortfrist auf 100 ms verkürzt. Im ausgelieferten Windows-Modul gilt eine Frist von 120 Sekunden je Antwort während des Aufbaus.

Zwei getrennte Builds des Windows-RDP-Moduls ergaben identische Bytes für den Helfer, die sechs DLLs und die Lizenzdatei. Alle zwölf ausgelieferten Programme und Bibliotheken bestanden die Prüfung von Authenticode-Signatur und RFC-3161-Zeitstempel. Die Minisign-Signaturen des ZIP und der Prüfsummenliste wurden separat verifiziert.

### Update von 1.1.7 auf 1.1.8

Die frisch installierte Windows-11-Enterprise-VM (Evaluierung, Build 26300, .NET 10.0.16 x64) verwendete Mesa außerhalb des App-Ordners. Die isolierte Windows-Evaluierung war nicht aktiviert und zeigte einen Lizenzhinweis. Die Lizenzkonfiguration blieb unverändert.

Über einen isolierten HTTPS-Dienst mit den KICO-Metadaten aktualisierte die veröffentlichte 1.1.7 die Installation nach **Update installieren und neu starten** ohne weitere Rückfrage. Oberfläche und Backend liefen danach aus demselben Verzeichnis mit Version 1.1.8. Die Prüfsummen aller 23 Dateien entsprachen dem Release-ZIP. Der verschlüsselte Tresor blieb bytegleich, beide RDP-Profile und der Gateway-Eintrag waren nach dem Entsperren sichtbar. Eine erneute Updatesuche lieferte HTTP 204. Die temporäre Test-CA des Updatedienstes und seine lokale Namensauflösung wurden vor den Verbindungsversuchen entfernt.

### Active Directory und zweiter Faktor

Drei weitere VMs mit Windows Server 2025 stellten die Domäne, den Zielserver mit zentralem Netzwerkrichtlinienserver (NPS) und das RD-Gateway bereit. Ziel und Gateway waren Mitglieder derselben Domäne. Für beide TLS-Verbindungen gab es eine Test-PKI mit signierten Sperrlisten. Der Windows-Client erreichte das Gateway über eine TCP-Weiterleitung. Die TLS-Verbindung endete am Gateway.

Für die Anmeldung am Ziel diente ein eigenes Domänenkonto. Bei der Gegenprobe mit 1.1.7 lehnten Domänencontroller und Ziel das deaktivierte Konto mit `0xc0000072` ab. Danach wurde das Konto mit demselben Kennwort aktiviert.

Für das Gateway diente ein zweites Domänenkonto. Der lokale NPS leitete die Anfragen zur Entscheidung an den zentralen NPS weiter. Beide Zeitwerte für die RADIUS-Weiterleitung waren auf 60 Sekunden eingestellt. Zusätzlich zur Kennwortprüfung verlangte der Testanbieter eine neue, separat signierte Entscheidung für jede Anfrage. Der private Schlüssel für den zweiten Faktor lag außerhalb der Windows-Gäste. Microsoft Entra MFA und Duo wurden nicht geprüft.

Der erste Versuch scheiterte vor der zweiten Prüfung. Der Testanbieter erkannte die von AD gelieferte kanonische Schreibweise des Kontos nicht. Nach Korrektur der Namenszuordnung im Testanbieter blieben die Prüfung des Kontos und seiner Gruppenmitgliedschaft aktiv. Das installierte Paket blieb unverändert.

### Anmeldung und Wiederaufnahme

Nach schneller Freigabe funktionierten Kennwortprüfung, MFA, Tunnelaufbau und AD-Anmeldung im eingebetteten Desktop. Der Test am Ziel bestätigte Eingaben nach automatischer Anpassung auf 976 × 536 Pixel. Die erste reguläre Trennung und die anschließende Wiederaufnahme derselben Sitzung gelangen. Nach einer weiteren bestätigten Eingabe trennte der Zielserver die Sitzung mit `tsdiscon`. Die App meldete „Die RDP-Sitzung wurde beendet.“ Das Gateway bestätigte den Abschluss in beiden Fällen mit Ereignis 303. Bei beiden Trennungen blieb kein zugehöriger HTTPS-Socket offen.

Die folgenden Versuche starteten jeweils aus einer frisch geöffneten App mit 35 Sekunden Verzögerung vor TLS. Beim ersten Versuch fuhr die Windows-Evaluierung automatisch herunter (Ereignis 1074, `wlms.exe`). Der Kanal wurde geschlossen. Dieser Versuch zählt nicht als Wiederaufnahme. Nach dem regulären Start derselben VM wurden Programmdateien und Sperrlisten erneut geprüft.

| Wartezeit vor TLS | Zweite Prüfung am zentralen NPS | Erstes sichtbares Desktopbild ab Start des Versuchs | Eingabe am Ziel |
| --- | ---: | ---: | --- |
| 35 s | 3,532 s | 43,7 s | Test 3 bestätigt |
| 35 s | 24,937 s | 63,7 s | Test 4 bestätigt |

Beide Wiederaufnahmen erreichten dieselbe Windows-Sitzung. Nach mehr als 15 Sekunden im sichtbaren Desktop bestätigte die Testanwendung jeweils die Eingabe bei 976 × 536 Pixeln. Die dynamische Anpassung war aktiv. Der Server verwendete weiterhin `RdpIdd.dll`. Bei beiden Versuchen gab es keinen protokollierten Treiberfehler. Die regulären Trennungen hinterließen keine offenen Kanäle oder HTTPS-Verbindungen.

Die direkte AD-Anmeldung an derselben Sitzung nutzte TCP 3389. Das Testfenster bestätigte Eingabe 5, blieb unter **Nur ansehen** bei 5 und bestätigte nach Freigabe der Bedienung Eingabe 6. Nach der Trennung lief kein RDP-Helfer mehr. Der verschlüsselte Tresor blieb bytegleich.

### Ablehnung, Abbruch und ausbleibende Antwort

- Bei der schnellen signierten Ablehnung nach rund drei Sekunden meldeten beide NPS-Stationen 6273 und das Gateway 201. Die App zeigte „Das RD-Gateway hat den Zugriff verweigert.“ und nannte Anmeldedaten, MFA und Zugriffsrichtlinien als mögliche Ursachen.
- Beim Klick auf **Abbrechen** nach rund zehn Sekunden endete der RDP-Helfer innerhalb einer Sekunde. Die spätere Freigabe nach 20,4 Sekunden erreichte noch die Gateway-Richtlinie (200). Die Ressourcenfreigabe (300), der Tunnel (302) und die Zielanmeldung blieben aus. Der zugehörige HTTPS-Socket verschwand selbstständig.
- Bei 41,282 Sekunden bis zur Bestätigung am zentralen NPS meldeten zentraler NPS und lokaler Proxy jeweils 6272. Das Gateway meldete keine Zugriffsentscheidung. Bei einer Ablehnung nach 41,125 Sekunden meldeten beide NPS-Stationen 6273, das Gateway wiederum keine Entscheidung. In beiden Fällen entstand kein Kanal. Die App beendete die Anmeldung nach ihrer Antwortfrist mit einem Hinweis auf die ausbleibende Antwort des Gateways. Sie erhielt keine Information, anhand derer sie die zwei Entscheidungen unterscheiden konnte.

Trotz der eingestellten 60 Sekunden für die RADIUS-Weiterleitung fehlte in beiden Fällen die Entscheidung des Gateways. Die App kann eine fehlende Autorisierung des Gateways nicht ersetzen. Eine allgemeine Zeitgrenze für MFA lässt sich aus den Versuchen nicht ableiten.

### Verbindungszustände am Gateway

Das signierte Paket öffnete fünf Kanäle (302). Zu jedem lag ein Abschluss (303) vor, auch beim Herunterfahren der Windows-VM. Bei den zwei Anfragen mit rund 41 Sekunden bis zur NPS-Entscheidung gab es keine Kanalöffnung und keine Anmeldung am Ziel. Nach Ende dieser Anfragen zeigte Windows am Gateway für je einen HTTPS-Socket `CLOSE_WAIT`. Die Sockets verschwanden ohne Eingriff nach etwa 24 Minuten bei der Zustimmung und 19 Minuten bei der Ablehnung. Diese Zeit wurde am Gateway ab dem Ende des jeweiligen Datenstroms ermittelt.

### Getrennte Vergleichsversuche

Zwei isolierte Testverzeichnisse enthielten jeweils einen abweichenden, unsignierten RDP-Helfer. Die übrigen 22 Dateien stimmten mit dem signierten Paket überein. Beide Varianten dienten nur der Diagnose. Keine davon wurde in die aktualisierte Installation oder das Release-ZIP übernommen.

- Mit RDG über zwei HTTPS-Verbindungen ohne WebSocket bestätigte der zentrale NPS nach 40,969 Sekunden die signierte Freigabe. Der Proxy bestätigte sie ebenfalls. Das Gateway öffnete keinen Kanal. Der Versuch endete nach rund 120 Sekunden.
- Mit RPC über HTTPS protokollierte Windows die Anmeldungen am Gateway. Es kam keine Anfrage beim zentralen NPS an. Der Versuch endete nach rund 121 Sekunden ohne Tunnel. Auf diesem Weg ließ sich eine verzögerte MFA daher nicht prüfen.

Abschließend nahm auch die veröffentlichte 1.1.7 dieselbe Sitzung zweimal mit jeweils 35 Sekunden Verzögerung vor TLS und schneller zweiter Freigabe auf. In beiden Fällen funktionierte die Eingabe. Beim zweiten Versuch blieb die Auflösung trotz automatischer Anpassung bis zum Ende auf 1280 × 720 Pixeln. Der frühere Treiberabsturz trat in diesem Durchlauf auch mit 1.1.7 nicht auf. Die erfolgreichen Versuche mit 1.1.8 belegen daher keinen ursächlichen Zusammenhang zwischen der geänderten Wartezeit und dem Ausbleiben des Absturzes.

Insgesamt wurden zwölf verschiedene signierte Entscheidungen geprüft. Alle sieben geöffneten Kanäle der beiden signierten Versionen hatten einen bestätigten Abschluss. Die experimentellen Verbindungen öffneten keinen Kanal.

## Windows 1.1.7 am 18. Dezember 2026

Geprüft wurde das signierte [Windows-x64-Paket](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.7) aus [diesem Quellstand](https://github.com/ST1CKEL/it-organizer-pro/tree/9ff739f8afe49d82f49cbb8f45475f023e0328b4). SHA-256 des ZIP mit 27.938.286 Bytes ist `bb8b183fd1a5d86c209ecd4dfabd960f23e85afbe7b9acb2b05c151d49349c20`.

### Aktualisierung und Bedienung

In einer frisch installierten Windows-11-Enterprise-VM (Evaluierung, Build 26300, .NET 10.0.16 x64) lief das Update von der veröffentlichten 1.1.6 über einen isolierten HTTPS-Testdienst mit den KICO-Metadaten. Nach **Update installieren und neu starten** startete 1.1.7 am bisherigen Ort ohne weiteren Assistenten. Oberfläche und Backend meldeten die neue Version. Alle 23 Dateien stimmten mit dem signierten Paket überein. Der verschlüsselte Tresor blieb bytegleich, die zwei RDP-Profile und der Gateway-Eintrag waren nach dem Entsperren sichtbar. Eine erneute Updatesuche lieferte HTTP 204. Die VM nutzte Mesa-Softwaregrafik außerhalb des App-Ordners. Die Windows-Evaluierung zeigte einen Hinweis auf die abgelaufene Lizenz. Die Lizenzkonfiguration blieb unverändert.

### Start, Abbruch und parallele Sitzungen

Unter Windows und Linux bestanden jeweils 80 Prüfungen mit simuliertem RDP-Helfer (`--test-rdp-slow`). Nach 32 Sekunden Wartezeit erreichte die Anmeldung das erste Bild. Bei blockiertem Prozessstart reagierte ein zweiter Tab weiter auf Eingaben. Der abgebrochene Versuch übergab dem nachträglich gestarteten Helfer keine Anmeldedaten. Die Tresorsperre beendete eine laufende Anmeldung. Unter Linux bestanden zusätzlich 15 TLS-Prüfungen sowie die Verbindungen mit einem lokalen FreeRDP-Server mit einem und zwei Monitoren.

### Active Directory und MFA über das RD-Gateway

Vier getrennte VMs dienten als Windows-11-Client, Domänencontroller, RDP-Ziel in der Domäne und Microsoft RD-Gateway. Die drei Server liefen mit Windows Server 2025. Der Client prüfte die Zertifikatsketten von Ziel und Gateway mit einer signierten Testsperrliste im Benutzer- und Computerkontext.

Am Ziel war ein Domänenkonto erforderlich. Bei der Gegenprobe mit 1.1.6 und dem deaktivierten Konto protokollierten Domänencontroller und Ziel die Ablehnung mit `0xc0000072`. Anschließend wurde dasselbe Konto mit unverändertem Kennwort aktiviert.

Am Gateway prüfte Windows das Kennwort eines separaten lokalen Kontos. Eine NPS-Autorisierungserweiterung im Labor verlangte pro Anmeldung eine neue, mit einem getrennt verwahrten Schlüssel signierte Entscheidung. Microsoft Entra MFA und Duo wurden nicht getestet. Der Testanbieter gehört ausschließlich zur Laborumgebung.

### Verbindungsaufbau über 30 Sekunden

Beide Versionen starteten mit demselben Profil jeweils in einem neuen Backendprozess. Der Prüfaufbau verzögerte die Weiterleitung vor TLS um 17 Sekunden und die Freigabe am Gateway um mindestens weitere 17 Sekunden. Die Dauer ab dem ersten Aufruf von `rdp-open` stammt von der monotonen Uhr im Windows-Client. Die Zeit für die zweite Prüfung wurde gesondert am Gateway gemessen.

| Version | Zweite Prüfung am Gateway | Ergebnis des ersten Versuchs |
| --- | ---: | --- |
| 1.1.6 | 20,640 s | Nach 30,044 s Abbruch ohne Sitzung. Die Gateway-Freigabe kam erst danach. Das Ziel erhielt keine Anmeldung. |
| 1.1.7 | 21,578 s | Nach 52,649 s verbunden, nach 52,709 s vollständiges Bild mit 1280 × 720 Pixeln. Trennung nach weiteren 268 ms bestätigt. |

Bei 1.1.7 bestätigten Domänencontroller und Ziel die Anmeldung. Das Gateway protokollierte die Ereignisse 200, 300, 302 und 303. In der Oberfläche funktionierten mit 17 Sekunden Verzögerung vor TLS und 19,938 Sekunden zweiter Prüfung sowohl Mausklicks als auch Tastatureingaben im eingebetteten Desktop. Der RDP-Helfer kommunizierte dabei nur mit dem Gateway über TCP 443.

### Erstverbindung nach dem Update

Für die erste Gateway-Verbindung aus der jeweils frisch gestarteten aktualisierten App wartete die Weiterleitung 35 Sekunden vor TLS. Bei zwei Versuchen mit anschließender schneller MFA-Freigabe bestätigten Gateway und Ziel den Zugriff. Bei der Wiederaufnahme der bestehenden Sitzung protokollierte der Windows Server jeweils einen Ausfall von `RdpIdd.dll` und `SetErrorInfo(0x11)`. Die Verbindung endete serverseitig. Das Gateway protokollierte beide Kanalabschlüsse mit 303.

Mit direkter AD-Anmeldung aus der aktualisierten App funktionierten Eingaben in derselben Sitzung. **Nur ansehen** unterband Eingaben bis zur erneuten Freigabe. Nach Abmeldung der getrennten Testsitzung gelang aus einer frisch gestarteten App der erste Verbindungsaufbau über das Gateway mit derselben Verzögerung von 35 Sekunden und einer zweiten Prüfung von 3,562 Sekunden. Die neue Domänensitzung nahm Maus- und Tastatureingaben im Tab an und ließ sich regulär trennen.

### Freigabe, Ablehnung und Abbruch

- Bei verzögerter Ablehnung des zweiten Faktors meldeten NPS und Gateway 6273 und 201. Weder Tunnel noch Zielanmeldung kamen zustande. Die App zeigte einen allgemeinen RDP-Verbindungsfehler. Der Text unterscheidet eine verweigerte MFA nicht von anderen fehlgeschlagenen Anmeldungen.
- Bei **Abbrechen** während der MFA vergingen vom Klick bis zum Ende des clientseitigen Datenstroms an der lokalen Weiterleitung rund 183 ms. Der Helfer beendete sich. Die spätere Ablehnung erzeugte keine Sitzung.
- Beim allerersten Versuch ohne künstliche Netzverzögerung bestätigte der Netzwerkrichtlinienserver (NPS) die zweite Prüfung erst nach 38,219 Sekunden mit 6272. Das Gateway meldete keine Zugriffsentscheidung. Es gab weder einen Kanal noch eine Zielanmeldung. Der Tab zeigte die Wartezeit und ließ sich nach rund 154 Sekunden schließen. Mit Freigabe nach 3,531 Sekunden funktionierte dasselbe Profil. Aus diesen Messungen lässt sich keine allgemeine Zeitgrenze des Gateways ableiten.

Die pauschale Anmeldefrist der App ist entfallen. Für den TCP-Aufbau gelten weiterhin zehn Sekunden und für einzelne HTTP-Antworten des Gateways bis zu 120 Sekunden. Der MFA-Anbieter und das Gateway können eigene Fristen haben. Bleibt die Antwort im Tunnel aus, lässt sich die Anmeldung im Tab abbrechen.

### Verbindungszustand am Ende

Alle zehn signierten Zweitentscheidungen wurden geprüft. Acht waren positiv und zwei negativ. Zu allen sechs geöffneten Gateway-Kanälen (302) lag ein Abschluss (303) vor. Am Messende zeigten die Server weder aktive Gateway-Kanäle noch etablierte Verbindungen. Nach den regulären Trennungen blieb kein offener Socket.

Vier eingehende HTTPS-Verbindungen blieben im Gateway-Gast nach dem Empfang von FIN im Zustand `CLOSE_WAIT`. Sie stammten aus dem Abbruch nach der 38-Sekunden-MFA (mindestens 21 Minuten), dem Vergleich mit 1.1.6 (mindestens zwölf Minuten) und den zwei Treiberfehlern (mindestens zehn bzw. sieben Minuten). Die Ursache des ausstehenden TCP-Abschlusses im Gateway ist offen. Der Zustand ist von einem aktiven RDP-Kanal zu unterscheiden.

## Windows 1.1.6 am 18. Dezember 2026

Geprüft wurde das signierte [Windows-x64-Paket](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.6) aus [diesem Quellstand](https://github.com/ST1CKEL/it-organizer-pro/tree/7f97d2168604df9e1b08dc20b063d0a42d48b669). SHA-256 des ZIP mit 27.938.958 Bytes ist `b58f564a80248ff30d9dc83ff7d3b16dc80e28f5b7a407c28dcd638063441492`.

### Aktualisierung und Bedienung

Unter Windows 11 Enterprise x64 (Build 26300, .NET 10.0.16) hat die veröffentlichte 1.1.5 über eine isolierte HTTPS-Nachbildung des KICO-Kanals das signierte ZIP geladen. Nach **Update installieren und neu starten** lief die App am selben Installationsort mit neuer Prozesskennung. Oberfläche und Backend meldeten 1.1.6. Alle 23 Paketdateien und die 193 Dateien der Laufzeit stimmten mit den Referenzwerten überein. Der verschlüsselte Testtresor blieb bytegleich, alle drei Testeinträge waren sichtbar. Die erneute Updatesuche lieferte HTTP 204.

Mit der automatischen Mesa-Auswahl brach der erste Start von 1.1.5 in QEMU mit `0x80070057` ab. Mit explizit gewähltem llvmpipe funktionierten Start und Neustart. Die Softwaregrafik lag im Testsystem außerhalb des App-Ordners und gehört nicht zum Paket.

### Trennen und Wiederverbinden

Der Backendtest mit simuliertem RDP-Helfer bestand unter Windows und Linux jeweils 73 Prüfungen. Darunter waren das Trennen während einer Bildantwort von 1 MiB, eine noch laufende Anmeldung, sofortiges Wiederöffnen, Tresorsperre und ein blockierter oder fehlerhaft beendeter Helfer. Zusätzlich bestand der Linux-Helfer 15 TLS-Prüfungen und zwei Verbindungen mit einem lokalen FreeRDP-Server.

### Active Directory und MFA über ein Microsoft RD-Gateway

Vier isolierte Windows-VMs umfassten Client, Domänencontroller, RDP-Ziel in der Domäne sowie ein separates RD-Gateway. Der Client überprüfte die Zertifikate beider Endpunkte mit einer signierten Testsperrliste. Über das Gateway war am Client ausschließlich dessen TCP-Port 443 zu sehen. Der Zielserver protokollierte die Verbindung vom Gateway.

- Mit dem Vorabstand wies der Domänencontroller das deaktivierte AD-Konto zweimal mit `0xc0000072` ab. Nach Aktivierung gelang die direkte Anmeldung mit unverändertem Kennwort. Das Ziel hatte kein gleichnamiges lokales Ersatzkonto.
- Am Gateway prüfte Windows das Kennwort eines separaten lokalen Kontos. Eine NPS-Autorisierungserweiterung im Labor forderte zusätzlich pro Versuch eine frisch signierte Entscheidung eines getrennten Schlüsselinhabers an. Ablehnung führte zu NPS 6273 und Gateway 201, ohne Tunnel oder Zielanmeldung. Zustimmung führte zu NPS 6272, Gateway 200/300/302 und einer neuen Authentifizierung des Domänenkontos am Ziel. Die Erweiterung gehört ausschließlich zur Testumgebung. Microsoft Entra MFA und Duo wurden nicht getestet.
- Beim ersten freigegebenen Versuch mit dem **unveröffentlichten Vorabstand** meldete Windows am Ziel einen Absturz von `RdpIdd.dll` und schaltete den Microsoft Remote Display Adapter offline. Es folgten `PreDisconnect(17)` und [SetErrorInfo 0x11](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-rdpbcgr/a21a1bd9-2303-49c1-90ec-3932435c248c). Das Gateway schloss den Kanal. Mit demselben Profil und erneuter Freigabe funktionierte der Zugriff ohne Eingriff am Server. Direkt und über das Gateway kamen Mausklicks und Tastatureingaben im eingebetteten Tab an. „Nur ansehen“ unterband die Eingaben, bis der Modus wieder ausgeschaltet wurde.

### Kontrolle des Gateway-Kanals

Zu jeder Sitzung wurden die Anmeldeereignisse am Ziel mit den Gateway-Ereignissen 302 und 303, aktiven Gateway-Kanälen und TCP-Zuständen auf beiden Servern verglichen. **Ein beendeter Prozess oder das Gateway-Ereignis 303 allein reicht für diesen Nachweis nicht aus.**

Der erste interne 1.1.6-Build trennte RDP vor dem Abbau des Transports. Die logischen Kanäle verschwanden, aber bei jeweils drei von sechs schnellen Trennungen sowie einmal beim Beenden des Backends verblieb am Gateway ein HTTPS-Socket in `CLOSE_WAIT`. Die Vermittlung zwischen den isolierten VMs ließ nach dem ersten TCP-Verbindungsende in einer Serie 0,5 Sekunden, in der anderen 15 Sekunden Nachlauf zu. Die sieben zugehörigen Quellports wurden vor dem Test des endgültigen Pakets einzeln festgehalten und getrennt ausgewertet.

Das endgültige Windows-Paket ergänzt in FreeRDP den [Schließdialog des Gateways](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsgu/5ea5a3d9-6838-4eb9-8a32-c9cc961dbf84). Beim ersten Anlauf endete `rdp-open` nach 30 Sekunden vor dem ersten Bild. Die Anmeldefrist beginnt bereits vor dem Prozessstart. Der Helfer war erst nach rund zwölf Sekunden sichtbar. Die MFA-Freigabe dauerte rund 2,8 Sekunden. Der Tunnel wurde geschlossen. Die Ursache des verzögerten Starts ist ungeklärt.

Zwei vollständige Serien mit dem endgültigen Paket lieferten **zwölf von zwölf** vollständige Bilder (1280 × 720, jeweils 3.686.400 Bytes). Das Testprogramm forderte weniger als eine Millisekunde nach dem ersten Bild die Trennung an. Innerhalb der Serie startete es nach der Bestätigung sofort die nächste Verbindung im selben Backend. Jede Verbindung erhielt ihre eigene MFA-Freigabe.

| Prüfung | Beobachtung |
| --- | --- |
| 0,5 Sekunden Nachlauf | 6/6 getrennt, Bestätigung spätestens nach 562 ms |
| 15 Sekunden Nachlauf | 6/6 getrennt, Bestätigung spätestens nach 290 ms |
| Backend-Eingabestrom bei laufender Verbindung geschlossen | Helfer nach 284 ms beendet, Gateway-Trennung bestätigt |
| Interaktiver Tab über das Gateway | Ablehnung und Freigabe mit demselben Profil geprüft. Die wiederaufgenommene AD-Sitzung reagierte auf Eingaben und ließ sich trennen |
| Direkter Tab nach dem Update | Ausschließlich TCP 3389, Eingabeprüfung und Trennung erfolgreich. Zwischen Klick und Beginn der TCP-Weiterleitung lagen einmal rund 29 Sekunden |

Im Gateway-Gast blieben **keine neuen offenen Kanäle oder TCP-Verbindungen** zurück. Die sieben vorher dokumentierten Ports des Vorabstands waren weiter sichtbar. In beiden vollständigen Serien kam bei allen zwölf Kurzverbindungen das erste TCP-Abschlusssignal als RST+ACK vom Gateway-Gast. Die TCP-Vermittlung konnte nach dem Verbindungsende noch einzelne Datenblöcke von 24 bis 30 Bytes nicht zustellen. Die Messung belegt den Kanalabbau. Sie beweist weder einen beidseitigen FIN-Austausch noch den Empfang jeder verschlüsselten Abschlussnachricht.

**Vergleich mit der veröffentlichten 1.1.5** – Auch hier griff einmal die 30-Sekunden-Frist bei der ersten Anmeldung. In zwei anschließenden Sechserserien trat der ursprünglich beobachtete dauerhafte Restkanal nicht erneut auf. In allen zwölf Messungen mit 1.1.5 kam die Trennbestätigung vor dem Prozessende, bei der endgültigen 1.1.6 in allen zwölf Messungen danach. Bei 1.1.5 sah das Gateway zuerst ein eingehendes FIN+ACK und sendete danach RST+ACK. Die Stichprobe zeigt den geänderten Ablauf und das Ergebnis unter diesen Laborbedingungen. Sie schließt sporadische Fehler in anderen Umgebungen nicht aus.

## Windows 1.1.5 am 17. Dezember 2026

Geprüft wurde das signierte [Windows-x64-Paket](https://github.com/ST1CKEL/it-organizer-pro/releases/tag/v1.1.5) mit [diesem App-Quellstand](https://github.com/ST1CKEL/it-organizer-pro/tree/ce39164c7629f914ef3d301dc5d81e5f252ab9e5). Das ZIP hat den SHA-256-Wert `ac2a5cef69ba325d8062d5aec1283ef78d7b89543b6d4d8ac9fa289ad3bb11bd`. Alle zwölf Programmdateien bestanden den Vergleich mit den unsignierten Originalen sowie die Prüfung der Authenticode-Signaturen und RFC-3161-Zeitstempel. Minisign bestätigte ZIP und Prüfsummen.

### Aktualisierung und Bedienung

Auf Windows 11 x64 (Build 26300, .NET 10.0.16) lud die veröffentlichte 1.1.4 über eine isolierte HTTPS-Nachbildung des KICO-Kanals das vollständige Update. Die App startete ohne gesonderten Assistenten am bisherigen Ort neu. Alle 23 Dateien stimmten mit dem signierten Paket überein. Der verschlüsselte Testtresor blieb bytegleich, die Profile blieben erhalten. Die nächste Suche meldete keine neuere Ausgabe (HTTP 204). Ping erschien auf dem Sperrbildschirm und reagierte auf der Startseite auf einen Klick.

### Zertifikatsprüfung im Windows-Modul

Der Backendtest mit simuliertem RDP-Prozess bestand unter Windows alle 55 Prüfungen, darunter die Kennung `CRL1` und die Zuordnung der Zertifikatsfehler zur betroffenen Gegenstelle. Eine separate Prüfung verwendete den echten signierten `itop-rdp.exe` aus dem aktualisierten Verzeichnis und lokale TLS-Gegenstellen mit kurzlebigen Testketten.

| Prüfung | Beobachtung |
| --- | --- |
| 12 Varianten je Zielserver und Gateway | 24 von 24 erwarteten Ergebnissen. Die fünf positiven Kontrollen erreichten den nächsten Protokollschritt. Die Gegenstelle beendete dort den Test. |
| Widerruf von Endzertifikat oder Zwischenzertifizierungsstelle | Beide Endpunkte blockierten vor weiteren Anwendungsdaten. Auch der korrekte Ziel-Fingerabdruck erlaubte keine Ausnahme. |
| Fehlende oder abgelaufene Sperrliste auf je einer Kettenstufe | Die Meldung zum unbekannten Sperrstatus unterschied Zielserver und Gateway. |
| Abgelaufenes, selbst signiertes oder namensfalsches Endzertifikat | Abweisung mit dem erwarteten Fehlercode für jeden Endpunkt. |
| Ziel-Fingerabdruck abweichend | Am Ziel abgewiesen. Das Gateway wertete den Ziel-Fingerabdruck nicht als eigenen aus. |

Bei den 19 Negativkontrollen wurden nach dem TLS-Aufbau keine Anwendungsdaten gesendet. Es gab keinen Abruf an den überwachten Sperrlistenadressen und keine ungeplante Direktverbindung am Gateway vorbei. Alle 22 temporären Laborwurzeln und 40 Sperrlisten des Tests wurden wieder entfernt. Diese lokalen TLS-Fälle prüfen die Entscheidung vor der Anmeldung. Sie belegen für sich allein keine vollständige Remotedesktop-Sitzung.

### Anmeldungen am Windows-Server und am RD-Gateway

Ein isolierter Windows-11-Client, ein Windows-Server mit NLA und ein weiterer Windows-Server mit der RD-Gateway-Rolle verwendeten eigene Testkonten und eine Test-CA. Die Gegenproben mit 1.1.4 liefen separat auf demselben Client. Die Zertifikate, Windows-Kettenprüfungen, tatsächlich geladenen RDP-Dateien, Netzwerkpfade und Ereignisse auf beiden Servern dienten als unabhängige Kontrollen.

| Ausgangslage | Ergebnis mit 1.1.5 |
| --- | --- |
| Keine Sperrliste im Benutzerkontext | Direkt und über Gateway blockiert, jeweils mit und ohne korrekten Ziel-Fingerabdruck. Die Oberfläche benannte die Gegenstelle. Keine Anmeldung am Ziel und kein Gateway-Tunnel. |
| Erste Sperrliste, alle Zertifikate gültig | Beide interaktiven Tabs lieferten den Windows-Desktop. Vom Client direkt nur TCP 3389, über das Gateway nur TCP 443. Eingaben erreichten den Server und pausierten bei „Nur ansehen“. Ein falscher Ziel-Fingerabdruck wurde abgewiesen. |
| Zweite Sperrliste, Ziel widerrufen | Direkter Zugriff auch mit passendem Fingerabdruck blockiert. Das gültige Gateway öffnete den Tunnel für die Zielprüfung. Keine neue RDP-Authentifizierung am Ziel. Die veröffentlichte 1.1.4 erhielt mit und ohne passenden Fingerabdruck weiterhin ein Bild. |
| Gültiges Ersatzzertifikat am Ziel | Altes Profil mit bisherigem Fingerabdruck abgewiesen. Neuer Fingerabdruck akzeptiert. Auch ohne gespeicherten Fingerabdruck waren beide Verbindungswege wieder möglich. |
| Dritte Sperrliste, zusätzlich Gateway widerrufen | Zugang über das Gateway mit und ohne korrekten Ziel-Fingerabdruck blockiert. Keine neue Gateway-Freigabe, kein Tunnel und keine Anmeldung am Ziel. 1.1.4 lieferte auf demselben Weg noch ein Desktopbild. Der direkte Zugriff auf das gültige Ersatzzertifikat blieb mit 1.1.5 möglich. |

**Beobachtung beim Trennen** – Nach einem unmittelbar nach dem ersten Bild beendeten erfolgreichen Backend-Test war der Clientprozess beendet. Ein Gateway-Kanal blieb serverseitig in `CLOSE_WAIT` und wurde nach 338 Sekunden für den Zertifikatswechsel administrativ getrennt. Bei den interaktiven Tests bestätigten die Windows-Ereignisse die reguläre Trennung. Auch der Tunnel zum widerrufenen Ziel wurde regulär geschlossen. Diese Messung prüft neue Verbindungen mit lokalen Sperrinformationen. Sie trifft keine Aussage über laufende Sitzungen nach einer späteren Sperrlistenänderung, Active Directory oder MFA.

### Ergänzende lokale Prüfungen

139 Rust-Frontendtests, die Backend- und Migrationsprüfungen, die Paket-, Signatur-, Grafik- und Lizenztests sowie zwei identische Builds des Windows-RDP-Moduls wurden erfolgreich abgeschlossen. Unter Fedora 45 bestanden mit dem Linux-Entwicklungshelfer alle 15 TLS-Fälle und zwei lokale NLA-Sitzungen mit einem und zwei angeforderten Monitoren. Die verbindliche Windows-Widerrufsprüfung betrifft den integrierten Windows-Client. Die stabilen Ausgaben für Linux und macOS wurden bei dieser Freigabe nicht ersetzt.

## Dauerhafte Tabnamen und Gruppen am 16. Dezember 2026

Der Linux-Test von [`10cf076`](https://github.com/ST1CKEL/it-organizer-pro/commit/10cf076e7d017a8d56729088e2cb85523fb10a59) verwendete leere Testtresore und lokale Gegenstellen. Die [Bedienung](rdp/README.md#mehrere-sitzungen-verwalten) und die [manuellen Prüfschritte](MANUAL-ACCEPTANCE.md) beschreiben auch das Zurücksetzen.

- In der gepackten Linux-Vorschau mit FreeRDP 3.34.2 wurde der verbundene RDP-Tab „Labor Desktop“ in „Wartung“ umbenannt und „Betrieb“ zugeordnet. Nach regulärem Beenden und Entsperren war keine Sitzung geöffnet. Beim erneuten Verbinden erschienen Name und Gruppe wieder. Nach dem Leeren beider Felder und einem weiteren Neustart waren die gespeicherten Zuordnungen leer.
- Der Pakettest startete das Backend zweimal neu und prüfte parallele SSH-Tabs, VNC und RDP. Der grafische Neustarttest bediente den Editor mit einer simulierten Terminal-Sitzung und echtem Tresor. Ein zusätzlicher Test mit laufendem SSH-Terminal und VNC auf demselben Server prüfte die Trennung nach Protokoll und die Wiederverbindung.
- Lokal bestanden 128 Frontendtests, sechs Migrationstests, 250 Backendprüfungen, 210 Teamprüfungen und 81 Oberflächenszenarien. Geprüft wurden unter anderem getrennte Einstellungen zweier Teammitglieder, Passphrasenwechsel und der Ausschluss persönlicher Tabnamen aus portablen Sicherungen. Mit dem optionalen RDP-Modul bestanden 15 TLS-Fälle und der Bildschirmtest für ein und zwei Monitore.

Die [automatischen Desktop-Prüfungen](https://github.com/ST1CKEL/it-organizer-pro/actions/workflows/main-checks.yml) bauen die Standardpakete ohne optionales FreeRDP-Modul. Die Ergebnisse pro Betriebssystem sind im jeweiligen Lauf aufgeführt.

## Erweiterte Sitzungsverwaltung am 15. Dezember 2026

Der [Funktionsvergleich](https://github.com/ST1CKEL/it-organizer-pro/blob/main/docs/RDM-VERGLEICH.md) beschreibt die erneute Prüfung mit einem leeren, netzisolierten Profil der installierten Linux-Ausgabe von Remote Desktop Manager Free. Die Entwicklungsvorschau ergänzt die gemeinsame Sitzungsübersicht, den Import einzelner RDP-Profile, das Anlegen eines Servers aus der Schnellverbindung, den Ansichtsmodus, zusätzliche Tastenkombinationen und einzelne PNG-Bilder.

- Unter Linux bestanden 108 Rust-Frontendtests, sechs Migrationstests und 225 Backendprüfungen. Geprüft wurden unter anderem die Bestätigung nach Änderung eines importierten Ziels, das Zurückweisen von Gateway-Vorgaben, die Freigabe gedrückter Tasten beim Wechsel zu **Nur ansehen**, die Reihenfolge der Tastenkombinationen und der Schutz bestehender Bilddateien.
- Im isolierten X11-Test bestanden alle 81 Prüfungen der Oberfläche, darunter Tests zu RDP, Gateways, SFTP, Startseite, Verzeichnis, Sammlung, Tastatursperre und Formularantworten. Die reale FreeRDP-Bibliothek bestand 15 lokale TLS-Fälle und die Shadow-Tests mit einem und zwei Monitoren, Vollbildern, Teilbildern, Eingabe, Aktualisierung und Verbindungsabbruch.
- Ein zusätzlicher Linux-Test mit zwei isolierten virtuellen Desktops und einer instrumentierten Kopie der Oberfläche prüfte das Serverformular ohne Loginübernahme, die Einfügesperre im Ansichtsmodus, ein vollständiges PNG mit 1280 × 720 Pixeln, GIF, Größenwechsel, zwei Sitzungen und die einmalige Wiederverbindung. Der Test übergab den PNG-Pfad direkt. Die native Dateiauswahl bleibt Teil der manuellen Abnahme.
- Der SSH-/VNC-Test mit lokalem Testkonto umfasste Bash, vim, htop, drei VNC-Wege, Tabwechsel, getrenntes Schließen, Sperren und vollständige Wiederherstellung. Eine separate Ansicht mit vier simulierten Sitzungen zeigte die Suche und die Bestätigung im 820 × 620 Pixel großen Fenster.
- Der lokale Linux-Paketbau mit RDP und der zugehörige Quellenexport bestanden die Prüfsummenkontrolle. Eine separate Quellkopie von `a4238b6` bestand 54 Python- und 54 JavaScript-Tests sowie die Lizenz-, Grafik- und Syntaxprüfungen.

Die ersten GitHub-Läufe für [`a4238b6`](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/49598175928) führten die 108 Frontendtests unter Windows und Linux erfolgreich aus. Der anschließende Paketbau stoppte bei ILLink 10.0.15, weil für die eingebettete Laufzeit Version 10.0.13 geprüft war. Der [Folgelauf](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/49599410855) mit festgelegter SDK-Version bestand die 108 Frontendtests unter Windows, Linux und macOS arm64. Beim Paketieren erkannte der Lizenzabgleich ein zusätzliches Windows-Laufzeitpaket und abweichende SDK-Hinweise unter Linux und macOS. Die CI installiert nun die vier geprüften SDK-Archive in einem eigenen Ordner. Der [Lizenzbericht](../OPEN-SOURCE.md) beschreibt das zusätzliche Paket und die gesonderten Windows-Bedingungen.

Der unten beschriebene Windows-11-Test erfolgte vor diesen Ergänzungen. Die [Abnahme der neuen Bedienabläufe](MANUAL-ACCEPTANCE.md) an echten Windows-Desktops steht aus. Die [automatischen Plattformtests](https://github.com/ST1CKEL/it-organizer-pro/actions/workflows/main-checks.yml) verwenden die Standardpakete ohne eingebetteten FreeRDP-Helfer. Der stabile Updatekanal bleibt unverändert.

## Ausbau von Remotedesktop, Tresor, Team und MCP am 15. Dezember 2026

Die lokale Vorschau basiert auf `3a1c307` mit Änderungen im Arbeitsverzeichnis. Alle Prüfungen verwendeten isolierte Testbestände. Die Paketversionen 1.1.2 für Linux und 1.1.0 für Windows stammen aus den jeweiligen Versionsdateien. Die Archive mit dem Zusatz `suite-vorschau` sind eigenständige Testausgaben außerhalb des stabilen Updatekanals. Das Windows-Paket ist unsigniert. Vor dem Öffnen bestehender Daten eine verschlüsselte Sicherung erstellen.

| Prüfbereich | Ergebnis |
| --- | --- |
| Linux x64 | 91 Frontendtests, 225 Backendprüfungen, 78 Oberflächenszenarien und drei Tastaturabläufe. Zehn Ansichten wurden mit dem letzten Build wiederholt. Weitere elf Prüfungen mit der normalen Anwendung decken unter anderem den expliziten Start des externen RDP-Clients, das Speichern und das erneute Öffnen ab. |
| Windows 11 Enterprise, Build 26300, KVM | 91 Frontendtests, 214 Backendprüfungen und sechs gerenderte Ansichten für Gateways, SFTP, Tresorprüfung, Verlauf, Kunden und RDP. Für die virtuelle Grafikkarte wurde ein separater Mesa-Treiber im Labor verwendet. Die zusätzlichen Linux-Prüfungen betreffen Dateipfade, Updates und Desktopsperre. |
| RDP unter Windows | Der Windows-Client verband sich über NLA mit einem isolierten FreeRDP-Shadow-Desktop. Nach unabhängigem Fingerabdruckvergleich lieferte die Schnellverbindung 1280 × 720 Pixel und blieb aus dem Verlauf. Nach dem Speichern des Profils, Sperren und Entsperren genügte die Server-ID für die erneute Anmeldung. Das Bild enthielt 3.686.400 RGBA-Bytes und das Ziel erschien im Verlauf. |
| RDP unter Linux | 15 TLS-Fälle und Live-Tests mit Vollbilddaten, Bildausschnitten, Eingaben, Layoutanforderungen und Transportabbruch. Mit einem erweiterten Shadow-Testserver funktionierten zwei Sitzungen nebeneinander, dynamische Auflösung, einmalige Texteingabe, GIF-Aufnahme und ein einzelner Neuversuch nach Netzabbruch. |
| SSH, SFTP und VNC | 16 Prüfungen am Linux-Paket einschließlich paralleler Verbindungen, Binärtransfer, Überschreibschutz und Sperren. Im virtuellen Desktop liefen Bash, Vim und htop über SSH. Die drei VNC-Wege direkt, über denselben SSH-Server und über ein separates Gateway blieben beim Tabwechsel erhalten. |
| Teamdienst | 200 Prüfungen und 13 Mehrprozessprüfungen. Der separat verpackte Dienst antwortete lokal auf `/health`. Für diese Prüfung wurde kein dauerhaft erreichbarer Server eingerichtet. |
| MCP | 46 Prüfungen zu begrenzten Leserechten und 47 Katalogprüfungen am Linux-Paket. Die Tests verwendeten den lokalen Protokollclient und keine externen KI-Dienste. |

### Grenzen der Prüfung

- Die Systementsperrung wurde mit einem Testschlüsselspeicher geprüft. Die echten Dialoge von Windows Hello, Touch ID und Linux-Polkit sowie ein neuer macOS-Build stehen noch aus. Die Tests für die Reihenfolge der macOS-Signierung verwenden eine Simulation.
- Zwei virtuelle Monitorflächen liegen im selben Fenster. Physische Mehrmonitorplätze und Microsofts RD-Gateway mit MFA wurden nicht abgenommen. Der vorangegangene Gateway-Test mit rdpgw ist unten beschrieben.
- Die [Sitzungsaufnahme](rdp/README.md) erzeugt eine unverschlüsselte GIF-Datei. Der Texttransfer ist auf bestätigtes Einfügen zum Ziel beschränkt.
- Der [Teamdienst](TEAM-MCP.md) teilt einen vollständigen Gruppenbestand mit seinen Mitgliedern. Die initiale Serverauswahl ist eine Kopie. Weitere Änderungen werden nur innerhalb der jeweiligen Gruppe synchronisiert.
- Die [Importprüfung](PASSWORTMANAGER.md) bezieht sich auf lesbare Exporte, nicht auf verschlüsselte Quelldatenbanken.

## Eingebettetes RDP am 15. Dezember 2026

Die lokale Entwicklungsvorschau verwendet FreeRDP 3.34.2. Alle Verbindungsprüfungen liefen mit eigenen Testkonten, isolierten Datenverzeichnissen und lokalen, temporären Gegenstellen.

- **Linux als Client** · Zwei Sitzungen zu Windows 11 und einem Linux-Testdesktop liefen gleichzeitig in der Produktionsoberfläche. Beide Zertifikate wurden unabhängig mit den Testservern abgeglichen und über den Dialog bestätigt. Automatische Anmeldung, Tabwechsel, Mausklicks, Texteingabe und Sperren wurden geprüft. Beim Sperren endeten beide Prozesse. Keines der beiden Testpasswörter stand in der Befehlszeile, der Prozessumgebung oder im Klartext in der Tresordatei.
- **Windows als Client** · In der frischen Windows-11-KVM (Enterprise Evaluation, Build 26300) bestanden 78 Rust-Tests. Der Windows-Prozess verband sich per NLA mit dem Linux-Testdesktop, empfing 1280 × 720 Pixel und endete bei der Tresorsperre. Ein erster Versuch in der interaktiven Testsitzung brach beim Verbindungsaufbau ab. Zwei Wiederholungen und die Bedienung im echten Programmfenster gelangen. Der Grafikadapter der VM benötigte für die GUI einen separaten Mesa-Testtreiber. Dieser Treiber ist im ZIP nicht enthalten.
- **Gateway** · Unter Linux gelang eine echte Sitzung vom Backend über [rdpgw](https://github.com/bolkedebruin/rdpgw) zu FreeRDP Shadow mit getrennten Konten für Gateway und Ziel. Das RDP-Profil ließ sich über die GUI erneut speichern. Der Test verwendete eine temporäre CA und einen getrennten Fingerabdruck des Zielservers. Unbekannte Gateway-CA, falsches Gateway-Passwort und falscher Zielpin wurden abgewiesen. Die lokale TLS-Testreihe prüfte 15 Fälle einschließlich abgelehnter Verbindungen ohne NLA und fehlender direkter Ausweichverbindung.
- **Weitere Prüfungen unter Linux** · 78 Rust-Tests, 75 GUI-Szenarien im Verlauf der Entwicklung, Tastaturtest der Produktionsoberfläche, 165 Backend-Prüfungen einschließlich 31 RDP-Prüfungen, 182 Team-Prüfungen, 46 MCP-Prüfungen und API-Vertragstest.
- **Grenzen** · Kein Test auf macOS, mit Microsofts RD-Gateway-Rolle, einem Gateway mit interaktivem zweiten Faktor oder einem produktiven Team-Bestand. Der Windows-Test verwendete eine direkte RDP-Verbindung mit geprüftem Zertifikatsfingerabdruck. Die Vorschau gehört nicht zum stabilen Updatekanal.

## Früherer Stand mit externem RDP-Client am 15. Dezember 2026

Geprüft wurde der lokale Entwicklungsstand auf Basis von `3a1c307`. Die Tests verwendeten temporäre Bestände mit synthetischen Daten. Das Linux-Paket trägt 1.1.2, der Windows-Build die im Projekt hinterlegte 1.1.0. Beide sind lokale Vorschauen. Der macOS-Prüfstand vom 13. Dezember umfasst die neuen RDP-Funktionen noch nicht.

### Fedora 45 x86_64

- 73 Frontend-Tests und 75 Oberflächenszenarien bestanden. Dazu gehören die RDP-Schnellverbindung, gespeicherte RDP-Profile, der Passwortmanager und die kleine Darstellung mit 820 × 620 Pixeln.
- Am echten Linux-Paket starteten der Serverknopf und die Schnellverbindung Remmina. Beide übergaben ausschließlich das RDP-Ziel mit dem Testport 53389. Der per Gastkonsole abgeglichene Zertifikatsfingerabdruck und die Anmeldefelder waren sichtbar. Nach der Schnellverbindung blieb der neu geöffnete Testtresor leer.
- Der Klick am gespeicherten Server führte zur Anmeldung mit dem temporären Windows-Testkonto. Die VM bestätigte eine aktive RDP-Sitzung und Remmina zeigte den Windows-Desktop. Nach dem Trennen über den Remmina-Tab beendeten sich Client, Organizer und Backend regulär.
- Die Produktionsoberfläche bestand die Tastaturprüfung einschließlich RDP-Übergabe, Fensterkennung, Symbol, Linkfokus und regulärem Schließen. Die Zeitgrenzen für Geheimnisanzeige und Zwischenablage sowie der Erhalt fremder Zwischenablageinhalte wurden im isolierten X11-Desktop getestet. Das KDE-Farbschema wurde unter KWin und Wayland während laufender SSH- und VNC-Sitzungen gewechselt.
- 43 Katalog-MCP-Prüfungen und 17 SSH/MCP-Integrationsprüfungen bestanden. Das vollständige Teamprotokoll, zwei grafische Clients, ein Vergleich mit 110 Konflikten und elf Prüfungen mit gepacktem Backend und gepacktem Teamdienst bestanden ebenfalls.

### Windows 11 Enterprise Evaluation x64

Die frische QEMU/KVM-VM verwendete Build 26300. Der virtuelle Grafikadapter benötigte für die Fensterprüfungen einen separaten Mesa-Softwaretreiber im Testordner. Der Treiber gehört nicht zum ZIP.

- Die 73 Frontend-Tests sowie die Backend-, Arbeitsbereichs- und Protokollprüfungen bestanden. Der Produktionsprozess öffnete ein Fenster mit dem zugehörigen Backend. Beide Prozesse beendeten sich nach dem Schließen des Fensters. Der Test wartet auf die Eingabebereitschaft, um ein zu frühes Schließen während des Grafikstarts zu vermeiden.
- In der Produktionsoberfläche öffnete der Befehl **RDP verbinden** den Windows-Client `mstsc.exe`. Der Test kontrollierte Ziel, Port und die Optionen `/prompt` und `/public` am gestarteten Prozess.
- Die Prüfungen für UTF-8-Daten, Teambeitritt und Konfliktlösung, SSH mit Bash, vim und htop, drei VNC-Verbindungswege, vollständige Wiederherstellung, große Antworten und einen Wechsel des Windows-Farbschemas bei aktiven Sitzungen bestanden.
- Für alle 72 Ansichten und drei zusätzlichen Abläufe wurden die Bilder und Einzelberichte geprüft. Ein Lauf brach beim Löschen einer noch gesperrten `instance.lock` im temporären Testordner ab. Die ersten 64 Ergebnisse blieben erhalten. Die übrigen elf Fälle bestanden beim Nachlauf auf derselben VM. Das Testskript wartet beim Aufräumen jetzt auf die Dateifreigabe und lässt bei der Auswertung die `.ready`-Markierungen der Fenster aus. Der vollständige Ablauf wurde nach diesen Änderungen nicht noch einmal am Stück ausgeführt.

### Vergleich mit Devolutions und optionales Portal

In der installierten Linux-Ausgabe von Devolutions Remote Desktop Manager Free 2027.1.0.5 wurden Schnellverbindung, Profilfelder, verknüpfte Anmeldedaten, Anzeigeoptionen und RD Gateway in einem leeren, vom Netzwerk getrennten Profil angesehen. Bei diesem früheren Test öffneten Schnellverbindung und Serverprofile noch ausschließlich den externen Client. Für die spätere integrierte Vorschau gilt der Prüfstand oben.

Die optionale Guacamole-Konfiguration bestand einen isolierten Podman-Test mit PostgreSQL, geändertem Erstzugang, TOTP-Registrierung, Anmeldung, Neustart und RDP-Protokollauswahl durch guacd. Der Organizer übergab einen Testlink mit Verbindungskennung unverändert an einen lokalen Browser-Ersatz. Der Test umfasste keine vollständige Browser-Sitzung am Zielserver. Der Dienst wurde anschließend entfernt.

## Design der nativen App

Am 13. Dezember 2026 wurde die überarbeitete Oberfläche auf macOS ARM64 mit temporären Testbeständen geprüft.

- Alle 66 Rust-Frontend-Tests bestanden. Neue Prüfungen decken unter anderem die Kontraste in beiden Farbschemata, die Höhe nebeneinanderliegender Karten und die Ziele der Startseitenkarten in breiten und schmalen Fenstern ab.
- Alle 72 Szenarien aus `gui_fluent_test.py` bestanden. Sie umfassen 69 Ansichten und drei Abläufe für Befehle, Passphrasen und verspätete Formularantworten. Die Startseite wurde auch mit leerem Bestand, einem einzelnen Server, ausschließlich archivierten Servern und mit Leserechten geprüft.
- Die [Icon-Exporte](../assets/app-icon/README.md#erneut-exportieren) stimmten byteweise mit den erzeugten Dateien überein. Der lokale Paketierungstest bestand. Die App für Apple Silicon startete mit dem gebündelten Backend und beide Prozesse beendeten sich beim Schließen. Nach der Installation wurden die lokale Ad-hoc-Signatur, der erneute Start und die beibehaltenen Anzeigeeinstellungen geprüft.

Der lokale Build verwendet weiterhin Version 1.1.0. Der Test umfasst keine Veröffentlichung im Updatekanal oder Apple-Notarisierung.

## MCP-Verbindungen auf macOS ARM64

Am 10. Dezember 2026 brach die erste Katalog-Importvorschau (`catalog_preview_import`) auf dem ARM64-Runner mit `Socket is not connected` ab. Der Broker öffnet jetzt die nächste Named Pipe, bevor er die aktuelle Anfrage verarbeitet. So bleibt der gemeinsame Unix-Socket auch bei schnell aufeinanderfolgenden Anfragen erreichbar. Nach einem vorübergehenden Socketfehler nimmt der Broker wieder Verbindungen an. [Ursprünglicher Fehlerlauf](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/48547540717/job/149155683193)

Der Regressionstest startet drei Clients parallel mit demselben Katalogprofil. Jeder sendet acht Pings. Der Test prüft alle 24 Antworten auf ID und Erfolg sowie einen abschließenden Ping des ursprünglichen Clients. Auf macOS ARM64 bestanden alle 36 Katalog-MCP-Prüfungen. Für Commit `0be07a5` waren die JavaScript-Prüfungen und alle vier Plattformjobs für Linux x64, Windows x64, macOS Intel und macOS ARM64 erfolgreich. [ARM64-Testprotokoll](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/48552266262/job/149172533154) · [Vollständiger CI-Lauf](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/48552266262)

Auch für den anschließenden Doku-Commit `524d420` bestanden alle fünf Jobs. [CI-Lauf zur MCP-Dokumentation](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/48560712974)

## Eigenständiges Produkt-Icon und App-Info (1. November 2026)

Die native App verwendet ein eigenes blaues Serverregister. Das unveränderte Stickelbroeck-Labs-Logo steht im Bereich **Einstellungen → App-Info** auf einer dunkelblauen Logofläche. Die ältere Tauri-Ausgabe und bestehende öffentliche Downloadarchive wurden dafür nicht ersetzt.

- 28 Rust-Frontendprüfungen erfolgreich. Zwei neue Prüfungen kontrollieren das tatsächlich dekodierte Produkt-Icon einschließlich Transparenz sowie den unveränderten SHA-256 des originalen Herausgeberlogos.
- Die Exporte lassen sich mit `native/scripts/export-app-icon.py --check` aus den SVG-Quellen bytegleich erzeugen. Neun quadratische RGBA-PNGs von 16 bis 1024 Pixeln besitzen transparente Außenbereiche. Alle sieben ICO-Repräsentationen stimmen mit den optisch angepassten PNGs überein; sämtliche elf ICNS-Repräsentationen einschließlich 16 Pixeln und Retina-Größen sind dekodierbar. Die Vorschautafel wurde auf hellen und dunklen Flächen visuell geprüft.
- Das getrennte selbstständige Linux-Paket unter `native/output/icon-preview/` wurde tatsächlich gebaut und gestartet. Vier App-Info-Aufnahmen decken Hell/Dunkel und 1280×860/820×620 ab; der gesamte Infobereich bleibt sichtbar. Ein tatsächliches Shift+Tab-Ereignis erreicht den Website-Link, ohne ihn zu öffnen. Das tatsächliche X11-Fenster-Icon entspricht pixelgenau dem neuen 256-Pixel-Asset. Das Produktionsfrontend enthält keinen Testtreiber, startet genau sein gebündeltes Backend und beendet beide Prozesse beim regulären Schließen.
- Windows-Produktions- und UI-Testfrontend wurden mit statischer CRT im vorhandenen cargo-xwin-/LLVM-Container gebaut. Alle sieben eingebetteten `RT_ICON`-Ressourcen entsprechen exakt der ICO-Datei; die Rust-Programme bestehen die vorhandene Prüfung auf ungebündelte Visual-C++-Laufzeiten. In der tatsächlichen Windows-11-VM bestehen vier App-Info-Darstellungen, der Linkfokus per Shift+Tab sowie Produktionsstart mit gebündeltem Backend und reguläres Schließen. Windows extrahiert das neue 32-Pixel-Icon aus der EXE. Der separate Software-Grafiktreiber liegt ausschließlich im temporären VM-Testverzeichnis. Der erste VM-Startversuch ohne `GALLIUM_DRIVER=llvmpipe` scheiterte bei alter und neuer App gleich; mit der vorhandenen Test-Grafikeinstellung bestehen die neuen UI- und Produktionsprüfungen.
- Die macOS-Paketstruktur wurde mit einem ausdrücklich nicht ausführbaren Paketierungsfixture geprüft: `CFBundleIconFile` verweist auf die tatsächlich kopierte neue ICNS-Datei; auch das erzeugte ZIP enthält deren exakte Bytes. Die Signieraufrufe wurden in diesem Strukturtest ersetzt. Das ist kein macOS-Build, keine Signaturprüfung und kein tatsächlicher Mac-Darstellungstest; diese Plattformabnahme bleibt offen.

Nachweise: `native/output/icon-evidence/` mit Rust-/Buildprotokollen, `linux/branding-result.json`, vier Linux-Aufnahmen, `windows-resource.json`, `windows/result.json`, vier tatsächlichen Windows-Aufnahmen und `macos-structure.json`. Die SVG-Quellen, plattformbezogenen Icon-Container, PNG-Größen und Vorschautafel stehen versioniert unter [`assets/app-icon/`](../assets/app-icon/README.md). Die App lädt Logo und Icon lokal; Backend-Schnittstellen und Datenformate bleiben erhalten.

Die anschließend erneut paketierten Quellen aus `b8bfa23` sind als `2026-11-01-fluent-icon` auf stickelbroeck.com veröffentlicht. 28 Frontend- und 77 Backend-/Arbeitsbereichs-/Protokollprüfungen sowie die gezielten Linux-/Windows-Paketprüfungen bestehen erneut. Die öffentlichen HTTPS-Downloads sind in Größe, SHA-256 und allen fünf Programmdateien abgeglichen. Build, separate Website-Containerprüfung, gesunder Live-Container, neue Bilder, Deutsch/Englisch, mobile Darstellung und Linkfokus sind geprüft. Die aktuelle Veröffentlichung ersetzt keine unveränderlichen früheren Archive; weitergehende Funktionsnachweise bleiben als frühere Abnahme separat verlinkt. Details: [Website-Downloads](distribution/README.md).

## Vorheriger lokaler Abschluss und Downloadausgabe (1. November 2026)

Produktcode `c4e85e5`; Abschluss entsprechend der Nutzerentscheidung mit den lokal verfügbaren Prüfungen. Je 26 Rust-Prüfungen und 29 Darstellungen mit zwei Tastaturabläufen auf Linux und Windows. Das reguläre, tatsächlich gebündelte Linux-Programm besteht zehn Prüfungen mit echten X11-Tastaturereignissen: Einrichtung, breite/kleine Formulare, richtige Tab-Reihenfolge, sichtbare Zusatzfelder und Serverauswahl, verschlüsselte Wiederöffnung mit vollständigem Werteabgleich sowie reguläres Schließen beider Programme. Der zeitweise verlorene Scrollauftrag bei frisch geladener Liste wird bis zur sichtbaren Auswahl wiederholt; bewusstes Scrollen/Zeigen beendet die Nachführung.

Windows 11 / KVM bestätigt 42 Backend-, 21 Arbeitsbereichs- und elf Protokollprüfungen, Produktionsstart ohne installierte VC-Laufzeit und reguläres Schließen. Alle acht Phasen Encoding, Tests, Production, Views, Team, Live, LargeRpc und SystemTheme erfolgreich: zwei Teamfrontends, tatsächliche Fristen, Rollen/Entzug, echte Bash/vim/htop-Prozesse, drei authentisierte VNC-Wege, Backup-Restore, große Ansicht über 40 MB und Formularanfrage über 5 MB sowie fataler Antwortfehler mit Bereinigung. Sechs tatsächliche Windows-Appfarbschemawechsel erhalten Einstellungen, Entwurf und aktive SSH/VNC-Sitzungskennungen. Die dokumentierte UISettings-Farbabfrage ersetzt die hierbei nachweislich im hellen Modus stehen gebliebene bisherige Erkennung. Alle Testgegenstellen schließen vollständig; die OS-Einstellung wird wiederhergestellt.

Neue Paketnachweise: `native/output/admin-ui-evidence/final-packaged-keyboard/`, `navigation-visual/`, `final-package-smoke.log` und `final-package-team-rpc.log` sowie `native/output/final-desktop-windows-evidence/`. Eigenständiger Linux-Paketlauf und elf Teamdienst-/stdiorundläufe am neuen Backend erfolgreich. Die vorhandenen Backend-/Migrations-/SSH-/MCP- und großen Vergleichsprüfungen sind in den nachfolgenden Abschnitten dokumentiert. Die normale Bestands-/Updatekennung stimmt auf 1.1.0 überein; der native Feed meldet ausdrücklich noch kein automatisches Update, der bisherige stabile Feed bleibt erhalten.

Die Entwicklungsvorschauen `2026-11-01-fluent-native` werden auf stickelbroeck.com mit SHA-256 und getrennten Prüfberichten angeboten. Beide tatsächlichen Browserdownloads stimmen in Größe, SHA-256 und allen fünf Programmdateien mit den geprüften Paketen überein. Ausschließlich die Organizer-Inhaltsdatei der Website wurde geändert; neues Image, Links, Bilder und Rechtstextseiten bestehen die getrennte Vorprüfung und öffentliche Aktivierung. Der vorherige Containerstand ist als Rückfall erhalten. Mac-Pakete, vollständige handbediente Bedienhilfen-/Tastaturabnahme, Hardware-Grafikabnahme unter Windows und Herausgebersignaturen bleiben ausdrücklich zurückgestellt. Keine GitHub Actions gestartet. Produktiver Tresor und die laufende ältere Linux-App bleiben unverändert.

## Sichtbare Tastaturführung in Formularen (1. November 2026)

Zusatzfelder stehen unmittelbar hinter ihrem stabilen Aufklappschalter. Neue Formulare besitzen einen eigenen Scrollzustand; beim Fokuswechsel wird auch ein vollständig verdecktes Feld einschließlich Beschriftung sichtbar. Der reguläre Linux-Release-Build wurde ohne UI-Testfunktion auf einem eigenen authentifizierten Xvfb-Display mit echten X11-Tastaturereignissen geprüft: Einrichtung, zwei Server bei 1280×860 und 820×620, Protokoll-/Port-/Benutzer-/Sammlungs-/Umgebungsfelder, sichtbares aktives Feld per Screenshot/OCR, Speichern und verschlüsselte Wiederöffnung mit vollständigem Werteabgleich. Reguläres Fensterschließen beendet Frontend und genau sein Backend erfolgreich. Alle neun Prüfungen bestehen; produktiver Desktop, Tresor und laufende ältere App bleiben unberührt.

25 Rust-Prüfungen und 29 native Ansichten mit zwei Tastaturabläufen bestehen weiterhin. Die echte Formularbearbeitung eines Bestands mit einer Ansicht über 40 MB und einer Anfrage über 5 MB bewahrt sämtliche Dokumentation einschließlich Prüfsumme und verschlüsselter Wiederöffnung. Nachweise: `native/output/admin-ui-evidence/` mit `keyboard-regression/result.json`, Screenshots/OCR, `frontend-final-tests.log`, `visual/result.json` und `large-rpc/result.json`. Wiederholbarer Produktionsprogrammtest: `native/tests/gui_admin_test.py`. Dies ergänzt die vorhandenen Tests; eine vollständige handbediente Bedienhilfenabnahme wird nicht behauptet.

Ausgangsstand: 23. Oktober 2026; die Ergänzung zu 1.1.0 steht am Ende. Lokal geprüft auf Fedora 44, x86_64, grafische KDE-Sitzung. Die Tests arbeiten mit künstlichen Schlüsseln und temporären Verzeichnissen. Der vorhandene produktive Tauri-Tresor wurde nicht geöffnet oder verändert.

## Ergebnisse

- 44 C#-Integrationsprüfungen erfolgreich: leerer Start, Verschlüsselung der Metadaten, echte Ed25519-Schlüssel, Geheimnistrennung, Datenerhalt bei Bearbeitung, Anhänge, Git, Termine, Vorlagen, Paketimport, manipulierte/falsch entschlüsselte Backups, Restore, Passwortwechsel einschließlich Wiederherstellungskopie, Exportpfadschutz, automatische Sicherung und Altdaten-Konvertierung.
- 16 SSH/MCP-Integrationsprüfungen erfolgreich gegen einen lokalen Paramiko-Testserver: echter SSH-Handshake, unabhängig verglichener Fingerprint, Schlüsselanmeldung, MCP-Initialisierung und Umfang, verweigerte Werkzeuge, einzelne Schreibbestätigung, Einmaligkeit, Widerruf, sofortige Sperrbenachrichtigung an die Oberfläche und Sperren während einer blockierten SSH-Verbindung.
- 3 Rust-Formulartests erfolgreich: Erhalt verschachtelter Serverdaten, Export ohne private Daten als Voreinstellung, Passphrasenabgleich ohne Übertragen des Wiederholungsfeldes.
- 2 age-Kompatibilitätstests erfolgreich: tatsächlicher Prozess-/Pipe-Import, falsche Passphrase, manipulierte Datei und Ablehnung überhöhter scrypt-Kosten.
- Neue Update-Prüfung akzeptiert einen unabhängigen öffentlichen Minisign-Testvektor. Änderung von Inhalt oder signiertem Kommentar wird abgewiesen.
- Native Oberfläche auf dem Linux-Desktop gerendert: leerer Arbeitsbereich, Serveransicht, kleine Fenstergröße und Formulare sowie heller Sperrbildschirm. Screenshots liegen lokal unter `native/evidence/` und enthalten ausschließlich Testdaten.
- Das gebündelte Release-Backend wurde ohne DOTNET_ROOT geprüft: Start, echte Schlüssel, Sicherung, Altformat-Import über den mitgelieferten Helfer, Sperren/Entsperren und sauberes Beenden waren erfolgreich.
- Linux-Paket enthält Frontend, C#-Backend samt .NET-Laufzeit und age-Importprogramm. Kein WebView und kein laufender HTTP-Dienst.

## Ergänzung: Bestandsverwaltung per MCP (23. Oktober 2026)

- 35 zusätzliche Prüfungen über echtes stdio-MCP und die lokale Named Pipe: Freigabe für leeren Bestand, Trennung von SSH-Rechten, Vorschau ohne Speicherung, Bindung an Freigabe, Einzelbestätigung, Ablehnung, Wiederholschutz, atomare Schlüsselzuordnung, verschlüsselte Speicherung, Duplikaterkennung, Erhalt manueller Notizen/Git/Zugangsdaten, Schutz vor Geheimnisexport, veraltete Vorschau, ungültige Daten, Widerruf und Sperre.
- Die bisherigen 44 Backend-, 16 SSH/MCP- und 3 Frontend-Prüfungen erneut erfolgreich.
- Die zwei vorbereiteten Pakete der konkreten Bestandsaufnahme wurden ausschließlich in einem temporären Tresor über MCP importiert: sechs Produkte, zwölf Notizen, ein öffentlicher Schlüssel und fünf Serverzuordnungen. Wiederholte Vorschau meldet keine Änderungen. Der produktive App-Bestand blieb unverändert.
- Einstellungen, Katalogfreigabe und Importbestätigung über den isolierten UI-Testmodus gerendert und visuell geprüft. Screenshots: `native/output/mcp/evidence/` (nur künstliche Beispieldaten).
- Aktualisiertes Linux-Paket liegt separat unter `native/output/mcp/IT-Organizer-Pro/`; die bereits laufende Installation wurde nicht ersetzt. Keine neue Windows-/macOS-Ausführung nachgewiesen.

## Abhängigkeitsprüfung

`dotnet list ... package --vulnerable --include-transitive` meldet keine bekannten verwundbaren Pakete aus der abgefragten NuGet-Quelle.

`cargo audit` meldet keine bekannten Schwachstellen, aber vier **Wartungshinweise**, die nicht ignoriert oder aus der Prüfung ausgeblendet werden:

- RUSTSEC-2026-0370, -0371 und -0372: `zvariant`, `zbus_names` und `zvariant_derive` sind in zbus 6 aufgegangen. Der aktuelle eframe/AccessKit-/rfd-Abhängigkeitsbaum verwendet noch zbus 5. Die Bildschirmleser- und Desktop-Portal-Unterstützung wurde nicht allein zum Unterdrücken dieser Meldung entfernt.
- RUSTSEC-2026-0374: `basic-toml` wird als Build-Abhängigkeit über die Lokalisierung des age-Kompatibilitätsprogramms eingebunden. Es verarbeitet dort Build-Konfiguration, keine importierten Nutzersicherungen.

Bei Updates dieser Bibliotheken erneut prüfen und auf die gepflegten Nachfolger umstellen. Es wurde keine neue Kryptografie implementiert: AES-GCM/PBKDF2 stammen aus .NET, Ed25519/Blake2b aus Bouncy Castle, SSH aus SSH.NET, age aus der bisherigen Rust-Bibliothek.

## Historische Grenzen vom 23. Oktober 2026

- Keine manuelle Windows-/macOS-Prüfung. Die neue CI-Konfiguration baut diese Systeme separat; ein erfolgreicher Build ersetzt keine Bedien- und Systemintegrationstests.
- Keine Betriebssystem-Herausgebersignatur für Windows und keine Apple-Notarisierung. CI-Mac-Pakete erhalten lediglich eine Ad-hoc-Signatur.
- Kein Standby-Inhibitor unter Linux und noch keine Windows-/macOS-System-Sperrereignisse. Die Inaktivitätssperre ist vorhanden.
- Updates werden geprüft heruntergeladen und anschließend manuell installiert. Der native Update-Feed ist noch nicht veröffentlicht; der vorhandene stabile Download bleibt bestehen.
- Keine unabhängige externe Sicherheitsprüfung und kein Nachweis gegen ein bereits kompromittiertes Betriebssystem.

## Ergänzung: Navigation und Benutzerverbindungen (23. Oktober 2026)

- Flache Serverliste, vergrößerte Schrift und Hell-/Dunkel-Kontraste, direkt sichtbarer Passwortmanager und Serverreiter. Die native Gestaltung ist von der bisherigen CI gelöst. Isolierte Bildschirmaufnahmen mit künstlichen Daten: `native/output/remote-evidence/navigation-dark.png`, `console-small.png` (820 × 620) und `vnc-light.png`.
- Acht Gruppen von Loopback-Prüfungen in `native/tests/remote_test.py`: Ablehnung unbestätigter SSH-Hosts, echte interaktive SSH-Shell, passphrasengeschützter OpenSSH-Export mit unabhängigem Paramiko-Parser/Identitätsvergleich/falscher Passphrase/0600-Rechten, VNC-Bild sowie Maus/Tastatur/Mausrad, VNC-DES-Challenge, explizites Trennen und Sperr-Abbruch, Ablehnung übergroßer Framebuffer und sofortige Sperre während blockierter SSH-PTY-Anforderung. Erfolgreich gegen Debug-Backend und gebündeltes Linux-Release. Keine echten Serverzugänge verwendet.
- 44 vorhandene Backend-, 16 SSH/MCP-, 35 Katalog-MCP-, drei Frontend- und zwei age-Kompatibilitätsprüfungen erfolgreich. Der Katalogtest wurde nach einem Zeitablauf bei gleichzeitigem Build separat erneut erfolgreich ausgeführt.
- Linux-Paket aktualisiert, neuer OpenSSH-Exporthelfer mitgeliefert, Archiv-Prüfsumme bestätigt. Paket-Smoketest ohne DOTNET_ROOT erfolgreich. Ausführbare Dateien werden atomar ersetzt; eine bereits laufende App verwendet ihre bisherige Version bis zum Neustart. Der produktive Datenbestand wurde nicht geöffnet oder geändert.
- Grenzen: SSH-Konsole ist zeilenbasiert, kein VT-Vollbildterminal. VNC unterstützt RFB 3.7/3.8 mit Raw-Encoding, klassisches Passwort oder keine Anmeldung; kein TLS/VeNCrypt, kein automatischer Tunnel und kein dynamischer Auflösungswechsel. Standard-Schlüsselexport benötigt OpenSSH-Eingabe; ältere PEM-Formate können im verschlüsselten Organizer-Paket exportiert werden. Keine neue manuelle Windows-/macOS-Prüfung.

## Serverarbeitsfläche 1.1.0 (31. Oktober 2026)

Umgesetzt: serverzentrierte Navigation mit einklappbarer und veränderbarer Liste, Umgebungsfilter und natürliche Sortierung; getrennte Suchzustände; Passwort-/Tokenfilter, direkte Kopieraktionen und kryptografischer Generator; Schlüsselverwendungen mit Zuordnung in beiden Richtungen; natives VT-Terminal; verschlüsselte VNC-Profile einschließlich separater SSH-Gateways und gespeicherter Passwörter.

Lokal erfolgreich auf Fedora 44 x64:

- 65 Backendprüfungen: bisherige 44 plus 21 für Generatoroptionen, Geheimnistrennung, VNC-Referenzen, Schlüsselzuordnung, Paketimport, Komplettsicherung, Vorlagen und Datenversion-1-Übernahme mit verschlüsselter Upgrade-Kopie und Passphrasenwechsel.
- Zehn Rust-Prüfungen: Formulardaten, Exportvorgaben, Passphrasenabgleich, natürliche Sortierung sowie Terminal-Cursor, Farben, Alternate Screen, geteilte UTF-8-Sequenzen, Eingaben, Abfragen, Bracketed Paste, begrenzter Verlauf sowie tatsächlicher egui-Tastaturfokus für Tab/Pfeile/Escape und AltGr sowie globale Suchkürzel bei zusammengefassten Tastendruck-/Loslassereignissen.
- Zwölf SSH/VNC-Gruppen gegen lokale Paramiko-/RFB-Server: xterm-PTY, Fenstergrößenänderung, binäre Ein-/Ausgabe, veraltete Sitzungskennungen, gespeicherte VNC-Passwörter durch denselben Server und einen separaten Gateway, unabhängige SSH-Sitzung, Trennen, Sperren, reguläres Shell-Ende und bestehender Schlüsselexport.
- Alle 16 SSH/MCP- und 35 Katalog-MCP-Prüfungen sowie beide age-Kompatibilitätsprüfungen erfolgreich.
- Vier zusätzliche TUI-Szenarien mit echten Bash-, vim- und htop-Prozessen in einem isolierten Debian-Testcontainer, erreichbar ausschließlich über den lokalen SSH-Testserver: Shell, vim-Eingabe/Speichern/Größenänderung, htop-Ausgabe/Tastaturbeendigung und Sperr-Abbruch.
- Selbstständiges Linux-Paket gestartet und ohne DOTNET_ROOT geprüft: Schlüssel, verschlüsselte Sicherung, Sperren/Entsperren und sauberes Beenden.
- Native Bildschirmaufnahmen für Übersicht, Passwortmanager, Schlüsselverwendungen, Zugangs-/VNC-Formulare und Terminal mit aufgezeichneter TUI-Ausgabe; Hell/Dunkel und 820 × 620 Pixel geprüft. `native/output/workspace-evidence/` enthält ausschließlich Testdaten. Die Terminalaufnahme ist eine Darstellungsprüfung aufgezeichneter Ausgabe.

Die CI-Matrix prüft Linux x64, Windows x64 und macOS Intel/ARM. SSH-/VNC-/MCP-Prüfungen und ein Smoke-Test des gebündelten Backends sind jetzt für alle vier Varianten eingerichtet; echte TUI-Programme zusätzlich für Linux.

Die ergänzenden Desktop-/VM-Prüfungen und die verbleibende Paketblockade sind im folgenden Abschnitt dokumentiert. Windows-Herausgebersignatur, Apple-Notarisierung und Veröffentlichung sind weiterhin separat.

Der produktive Datenbestand wurde für diese Arbeiten nicht geöffnet. Der vorgefundene Git-Arbeitsstand wurde unter `/tmp/itop-before-workspace-1v2fphln/` gesichert. Frühere Web-/Tauri-Änderungen wurden nicht in den nativen Ausbau einbezogen.


## Tatsächliche Desktop- und VM-Prüfung (31. Oktober 2026)

- Eine frische Windows-11-Enterprise-Evaluation x64 wurde unter QEMU/KVM mit UEFI Secure Boot und TPM installiert und aktiviert. Beide Mac-Architekturen wurden in getrennten Apple-gehosteten macOS-15-VMs ausgeführt. Aufbau, Isolation und Neustart: [Testlabor](../docs/NATIVE-1.1.0-TESTLAB.md).
- Alle vier Pakete des Zwischenstands `30f60b5` wurden erfolgreich gebaut und mit Backend-, Frontend-, Migration-, SSH-/VNC-/MCP- sowie gebündelten Laufzeitprüfungen ausgeführt: [CI-Lauf 41224238864](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/41224238864). Architektur, ZIP-Inhalt und GitHub-Artefaktprüfsummen wurden lokal kontrolliert. Diese Pakete enthalten noch nicht alle späteren Korrekturen.
- Auf beiden Mac-Architekturen erfolgreich: nativer Paketstart mit Bildschirmaufnahme; sieben native Ansichten in Hell/Dunkel und kleinen Fenstern; echte OS-Zwischenablage mit 15-/30-Sekunden-Fristen, Erhalt anderer Inhalte und Sperrbereinigung. Zusätzlich laufen echte Bash-, vim- und htop-Prozesse durch SSH und den nativen Terminalparser. vim-Eingabe, Speichern, Größenänderung und htop-Beendigung wurden tatsächlich ausgeführt. Alle drei VNC-Wege verwenden echte RFB-Verbindungen und gespeicherte Passwörter. Bild, Eingaben, paralleles SSH, Auswahlwechsel, Trennen, reguläres Shell-Ende, Sperren und vollständiger Abbau sämtlicher Testverbindungen wurden geprüft. Eine verschlüsselte Komplettsicherung wurde tatsächlich wiederhergestellt. Quelle `56dfd30`, [VM-Lauf 41226876219](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/41226876219). Lokale Ergebnisse und durchgesehene Aufnahmen: `native/output/gui-macos-arm64-final/` und `gui-macos-x64-final/`.
- In der Windows-VM tatsächlich über Bildschirm, virtuelle Maus/Tastatur und native Zwischenablage geprüft: leeren Bestand einrichten, entsperren/sperren, Hell/Dunkel, Suche und Auswahl; Schlüsselanmeldung mit unabhängig verglichenem Host-Fingerprint; Bash, vim-Eingabe/Speichern und htop; direkte VNC-Verbindung, SSH-Tunnel zum selben Server und separater verwalteter Gateway; VNC-Bild, Maus und Tasten einschließlich Tab/Pfeil/Escape; Erhalt der unabhängigen SSH-Sitzung. Drei aktive Testverbindungen waren nach App-Sperre vollständig geschlossen. Eine verschlüsselte Komplettsicherung mit vier Servern, Schlüsseln, Zugängen und Profilzuordnungen wurde im Gast wiederhergestellt. Separate Konto-/Geheimniskopie, tatsächliches Ausblenden nach 15 Sekunden, Löschen nach 30 Sekunden, Erhalt separat kopierten Texts und Sperrbereinigung waren erfolgreich. Nachweise: `native/output/windows-vm-evidence/`. Die virtuelle Grafikkarte verwendet einen separaten Mesa-Softwaretreiber.
- Die frische Windows-VM deckte eine fehlende `VCRUNTIME140.dll` auf. Die drei Rust-Programme werden jetzt mit statischer CRT gebaut. PE-Importprüfung und tatsächlicher Paketstart ohne systemweite oder app-lokale VC-Laufzeit waren erfolgreich. Ein nativer Startfehlerdialog für ungeeignete Grafiktreiber wurde ergänzt und in der VM durch vorübergehendes Entfernen des separaten Test-Grafiktreibers tatsächlich geprüft.
- Die Live-Mac-Prüfung deckte eine Ausnahme beim regulären SSH-Ende mit gleichzeitiger Größenänderung auf. Der Backend-Fix besteht auf beiden Mac-Architekturen. Der lokale Loopback-Test wiederholt das parallele Ende/Resize zusätzlich zwölfmal. Die globale Suchkombination verwendet nun die Modifikatoren des einzelnen Tastaturereignisses, auch wenn das Loslassen im selben Frame ankommt.
- Die reale KDE-Zwischenablageprüfung deckte die Wiederherstellung des letzten Werts durch den Clipboard-Manager nach einer bloßen Freigabe auf. Das Löschen veröffentlicht jetzt einen leeren Textwert. Geprüft in einem getrennten virtuellen KDE-/Wayland-Desktop mit eigenem Clipboard-Manager, separatem D-Bus und temporären Konfigurationsverzeichnissen: echte 15-/30-Sekunden-Fristen, Erhalt fremden Texts und Bereinigung beim Sperren erfolgreich. Der vorhandene gesperrte Hostdesktop wurde dafür nicht entsperrt. Alle zehn Rust-Tests und der gebündelte Linux-Laufzeittest bestehen. Der abschließende Navigationsstand ist `71051ff`.

### Abschluss mit lokal verfügbaren Prüfungen

Auf Wunsch des Nutzers wird der Arbeitsumfang mit den lokal verfügbaren Prüfungen abgeschlossen; weitere GitHub-Jobs werden dafür nicht gestartet. Linux- und Windows-Pakete, lokale Nachweise und Dokumentation sind fertiggestellt. Die ursprüngliche vollständige Plattformabnahme bleibt offen. Neue GitHub-Jobs wurden vor Runner-Zuweisung abgewiesen: „The job was not started because recent account payments have failed or your spending limit needs to be increased.“ Betroffen ist unter anderem der [Mac-VM-Lauf 41227650469](https://github.com/ST1CKEL/it-organizer-pro/actions/runs/41227650469). Die letzten Mac-Pakete mit sämtlichen Korrekturen sowie deren abschließender Paketstart müssen nach Freigabe der Runner erzeugt und geprüft werden. Das aktuelle Windows-Paket konnte inzwischen unabhängig von Actions lokal mit Rust 1.98.1, clang 19/cargo-xwin und dem Microsoft-SDK gebaut werden; seine zehn Rust- und 62 Backendprüfungen (drei betriebssystemspezifische Prüfungen entfallen) bestehen als echte Windows-Prozesse in der frischen VM. Paketstart und Grafikfehlerdialog sind ebenfalls tatsächlich geprüft. Die letzte Clipboard-Korrektur ist auf Linux und Windows tatsächlich geprüft; ihre erneute Mac-Ausführung ist offen. Auf Windows liegt ein neuer nativer Bericht mit allen vier erfolgreichen Clipboard-/Sperrprüfungen unter `native/output/windows-vm-evidence/current-clipboard-report.json` vor. Der Stand `71051ff` berechnet den Platz für globale Navigationsaktionen aus den tatsächlichen Schrifthöhen. Sieben native Windows-Aufnahmen dieses Stands sind ebenfalls erfolgreich erzeugt worden: Hell/Dunkel, kleine Fenster, Zugangs-/VNC-Formulare, Schlüssel, Passwortmanager und Terminal. Der opt-in Testtreiber ist im ausgelieferten Frontend nicht enthalten. `native/output/windows-local-build.json` hält den lokalen Buildweg fest. Vollständige manuelle Formular-/Tastaturabnahme je Plattform bleibt getrennt von den automatisierten Desktop-Szenarien protokolliert.

Es wurde keine öffentliche Ausgabe oder Aktualisierung des stabilen Update-Feeds veröffentlicht. Die isolierten Testdaten und VMs enthalten keine produktiven Zugänge.


## Nachbesserung: Suche und Sitzungsnavigation (31. Oktober 2026)

- Die gemeinsame Wortsuche für Server, Zugänge, Schlüssel und Dokumentation kombiniert Begriffe über sichtbare Felder hinweg, berücksichtigt deutsche Umlaut-Umschriften und unterstützt kopierte Zugangsadressen. Interne Kennungen, JSON-Feldnamen und archivierte Dokumentation erzeugen keine falschen Servertreffer. Vier neue Tests decken diese Fälle zusätzlich ab; insgesamt 14 Rust-Prüfungen erfolgreich unter Linux.
- Suchkopf und globale Werkzeuge sind in der Seitenleiste fest angeordnet. Nur die Serverliste scrollt. Bei Größenänderungen bleibt die Auswahl im sichtbaren Listenausschnitt. Vier isolierte native Linux-Aufnahmen, darunter 820 × 620 in Hell/Dunkel, prüfen die tatsächlichen Sichtgrenzen von Suche, Auswahl und Sperrschaltfläche.
- Laufende SSH-/VNC-Sitzungen sind über benannte Schaltflächen in der Statusleiste erreichbar. Der bestehende Live-Test mit echten Bash/vim/htop-Prozessen und drei VNC-Verbindungswegen prüft zusätzlich, dass dieser Rücksprung die Sitzungskennungen erhält und keine neue Verbindung anfordert.
- Trennen ist während einer laufenden Trennanfrage gesperrt. Der Live-Test prüft, dass eine nicht übertragene zweite Anfrage keine weiter bestehende Sitzung aus der Oberfläche verschwinden lässt. Alle Live-Szenarien einschließlich Restore und vollständigem Abbau erfolgreich. Nachweise: `native/output/improvements-evidence/`.
- Der aktuelle Frontendstand `8082fb9` wurde erneut mit statischer CRT für Windows gebaut. Alle 14 Rust-Prüfungen bestehen als native Prozesse in der lokalen Windows-11-VM. Vier zusätzliche native Ansichten zeigen die neue Navigation in Hell/Dunkel, bei 820 × 620 Pixeln und mit beiden laufenden Sitzungen; die tatsächlichen Sichtgrenzen von Suche, Auswahl und globalen Werkzeugen werden geprüft. Aufnahmen und Ergebnisse liegen unter `native/output/improvements-evidence/windows/`. Backend und beide Exporthelfer sind bytegleich zum zuvor vollständig geprüften Windows-Paket. Das Produktionspaket enthält den opt-in Bildschirmtesttreiber nicht.
- Das aktualisierte Linux-Paket wurde erneut gebaut und besteht den gebündelten Laufzeittest. Die Linux-/Windows-Archive enthalten den aktuellen Prüfbericht und separate SHA-256-Prüfsummen. Beim Ergänzen der Dokumentation bleiben die geprüften Windows-Programme bytegleich erhalten.
- Backend, Datenformat und MCP-Berechtigungen wurden bei dieser Nachbesserung nicht verändert. Die frühere vollständige Mac-/manuelle Plattformabnahme bleibt zurückgestellt; weitere GitHub-Jobs werden nicht gestartet.

## Fluent-Ausbau 2026: erster geprüfter Entwicklungsstand

Produktcode `afb3f8c` auf `codex/fluent-2026`. Dieser Abschnitt betrifft eine getrennte Linux-Vorschau und erklärt den vollständigen Ausbau nicht für abgeschlossen. Windows/macOS wurden für diesen neuen Gestaltungsstand noch nicht erneut ausgeführt. Die bisherigen 1.1.0-Archive bleiben unverändert.

- Gemeinsame helle/dunkle Fluent-orientierte Tokens, abgestufte neutrale Flächen, blaue Hauptaktionen, Auswahlindikatoren, Unterstrichreiter und Dialograhmen. Die vorhandenen Schriften bleiben lokal eingebunden. Zugang und Dokumentation stehen bei ausreichender Breite nebeneinander, sonst untereinander.
- Gerätepräferenzen für System/Hell/Dunkel, komfortable/kompakte Dichte und reduzierte Bewegung. Unit-Prüfungen testen bisherige `appearance`-Dateien, atomisches Speichern/Ersetzen, beschädigte JSON-Einstellungen, fehlende Felder und die Systemfarbschema-Zuordnung. Der tatsächliche Wechsel des Betriebssystemfarbschemas ist noch gesondert zu prüfen.
- Die Befehlsübersicht durchsucht sichtbare Metadaten und kontextbezogene Aktionen. Sie übernimmt den Fokus vor dem Zeichnen der Arbeitsfläche; offene Formulare, Geheimnisse und Bestätigungen verhindern ihr Öffnen. Die native UI-Prüfung führt gefilterte Pfeil-/Eingabenavigation, Eingabe ohne Treffer, Escape und Bereinigung beim Sperren aus. Die Tests nutzen egui-Ereignisse im tatsächlichen App-Fenster und ersetzen keine vollständige OS-Tastatur-/Screenreader-Abnahme.
- 19 Rust-Prüfungen erfolgreich. Zusätzliche Farbkontrastprüfung: normaler, ergänzender, Akzent-, Fehler- und Warntext auf allen relevanten neutralen/ausgewählten Flächen mindestens 4,5:1; ebenso Text der Hauptaktion in Ruhe-, Hover- und gedrücktem Zustand. Das beweist die geprüften Tokens und keinen pauschalen Nachweis vollständiger Barrierefreiheit.
- 18 native Darstellungsprüfungen erfolgreich: Serverübersicht, Passwortmanager, Schlüssel, Zugang und VNC-Formular, Einstellungen, Befehlsübersicht und Sperrbildschirm. Hell/Dunkel, kleine Fenster, kompakte Dichte und lange Namen sind enthalten. Sichtgrenzen für Suche, Auswahl, globale Werkzeuge und Sperrformular werden ausdrücklich geprüft. Zentrale Aufnahmen wurden durchgesehen. Nachweise: `native/output/fluent-evidence/`.
- Eine zusätzliche echte UI-/Backend-Prüfung gibt eine künstliche Passphrase in die beiden nativen Felder ein, erstellt per Eingabetaste einen temporären Tresor, sperrt ihn und entsperrt ihn erneut per Eingabetaste. Die Prüfung deckte einen Fehler zwischen Autofokus und Fokusverlust auf; der Fokus wird jetzt nach der Erkennung der Eingabetaste behandelt. Das Wiederholungsfeld unterstützt ebenfalls die Eingabetaste. Alle Formularwerte sind nach Übermittlung geleert.
- Live-Prüfung mit echten Bash/vim/htop-Prozessen und allen drei VNC-Verbindungswegen erfolgreich: Eingaben, Größenänderung, parallele Sitzungen, Serverwechsel, Rücksprung ohne Neuverbindung, geschütztes Trennen, normales Shell-Ende, Sperren, vollständiger Abbau und Komplettsicherungs-Restore. Backend und Datenformat wurden für diesen Gestaltungsstand nicht verändert.
- Eigenständige Linux-Vorschau gebaut, Produktions-Build auf Ausschluss des opt-in UI-Testtreibers geprüft und gebündelter Backend-Laufzeittest erfolgreich. Ausgabe unter `native/output/fluent-preview/`; Quellstand und Entwicklungsstatus stehen im Paket. Keine Veröffentlichung.
- Zusätzlich das tatsächliche Produktionsfrontend in einem getrennten Grafikdesktop mit temporärem Datenverzeichnis gestartet: Grafikinitialisierung und Start genau des mitgelieferten Backends erfolgreich, keine Startfehler, sämtliche Testprozesse anschließend beendet. Diese Startprüfung verwendet keinen UI-Testtreiber. Das Beenden per Testsignal ist kein Nachweis eines manuellen Fensterschließens. Nachweis: `native/output/fluent-evidence/production-launch.json`.

Offen bleiben die weiteren Verwaltungs-/Verbindungsabläufe, echte gemeinsame Bestände und die erneute Plattform-/vollständige Bedienabnahme. Der Gesamtumfang steht in [DESIGN-2026.md](DESIGN-2026.md), die Zusammenarbeit im ausdrücklich noch nicht implementierten [Team-Entwurf](TEAM-ARCHITECTURE-2026.md).

## Öffentliche Download-Vorschau auf stickelbroeck.com

Auf ausdrücklichen Nutzerwunsch ist die Linux-Fluent-Vorschau nun auf [stickelbroeck.com](https://stickelbroeck.com/#it-organizer-pro) zum Herunterladen angeboten. Dies ergänzt den Veröffentlichungsstand der vorigen Abschnitte; der vollständige Funktions-/Plattformausbau bleibt offen.

- Unveränderlicher Pfad `previews/2026-10-31-fluent-afb3f8c/linux/` mit Archiv, SHA-256-Prüfsummen und öffentlichem Prüfbericht. Öffentlicher Archiv-SHA-256: `260d8d88614eca46a7c69a2db1d40357ca66911defb106e137dc8c11f925f342`. Die Veröffentlichungsdokumentation wurde ergänzt; alle vier Programme stimmen bytegleich mit dem zuvor geprüften Produktcode `afb3f8c` überein.
- Die Produktseite beschreibt den tatsächlich vorhandenen nativen Stand und kennzeichnet gemeinsame Bestände und die aktuelle Windows-/Mac-Freigabe als offen. Aktuelle Bilder verwenden ausschließlich künstliche Testdaten. Die vorherige Tauri-Ausgabe ist gesondert erreichbar.
- Website-Build einschließlich Typprüfung erfolgreich. Im Browser Deutsch/Englisch, bisherige Downloads, Tastaturfokus und eine 375 px schmale Darstellung ohne horizontalen Überlauf geprüft. Vor Aktivierung ein eigener Container mit dem neuen Image: Health-Endpunkt, Produktdownload, beide neuen Bilder sowie Impressum und Datenschutz erfolgreich.
- Der bestehende Website-Container wurde mit Rückfallstand ersetzt und ist gesund. Die öffentliche Produktseite wurde nach Aktivierung geprüft. Ein tatsächlicher Klick auf den öffentlichen Download speicherte das Archiv im Browser; Dateigröße, SHA-256, alle vier Programme und ausführbare Dateirechte stimmen mit dem lokalen Veröffentlichungskandidaten überein.
- Quellen und Verfahren: [Distribution](distribution/README.md). Nachweise: `native/output/website-evidence/`, insbesondere `deployment-result.json`, `download-result.json` und `public-download-page.jpg`. Die Veröffentlichung ersetzt nicht die ausstehende vollständige Plattformabnahme.

Der öffentliche Prüfbericht und seine Prüfsummenliste liegen in Fassung `VALIDATION-v2.txt` / `SHA256SUMS-v2` vor; ein nicht öffentlich erreichbarer Quellcode-Verweis wurde entfernt. Das angebotene App-Archiv und seine SHA-256-Prüfsumme bleiben unverändert.

## Teamgrundlage und konsistente Versionskennung (31. Oktober 2026)

Dieser Stand ergänzt ausschließlich die Entwicklungsquellen. Der Koordinationsdienst ist nicht öffentlich bereitgestellt; die veröffentlichte Linux-Fluent-Vorschau bleibt bytegleich. Die native Teamfunktion ist noch nicht verfügbar. Protokoll, Vertrauensmodell und nächste Integrationsschritte stehen in [team/README.md](team/README.md) und [TEAM-ARCHITECTURE-2026.md](TEAM-ARCHITECTURE-2026.md).

- 65 Integrationsprüfungen erfolgreich gegen echte lokale Kestrel-HTTP-/TLS-Sockets und den gebauten Release-age-Helfer: getrennte Clients, serverseitige Rollen, einmalige/empfängergebundene Einladungen einschließlich Ablauf und Abbruch, Schutz der letzten Administration, gleichzeitige Änderungen mit genau einem erfolgreichen Commit, starke kanonische ETags, Wiederholschutz und bestätigte Wiederholung nach verlorener Antwort. Veraltete oder unberechtigte Änderungen lassen den gespeicherten Stand unverändert.
- Der entzogene Mitgliedertoken erhält keinen Bestand mehr. Neu verschlüsselte Daten sind mit der entzogenen age-Identität nicht lesbar, bleiben aber für aktive Mitglieder entschlüsselbar. Die Lesefreigabe umfasst ausdrücklich den gesamten geteilten Tresor; sie begrenzt keine Rechte bereits übermittelter SSH-Schlüssel. Der Dienst ist für Mitgliedschaft und Berechtigungen vertrauenswürdig.
- Private Dateirechte, exklusive Sperre aus einem zweiten tatsächlichen OS-Prozess, Datenerhalt nach Neustart, verschlüsselte vorherige Revision, Ablehnung beschädigter Hauptdateien und symbolischer Dateiverweise sowie Datenerhalt bei fehlgeschlagenem Austausch der Wiederherstellungskopie geprüft. Keine Klartext-Tresorinhalte, privaten Identitäten oder rohen Mitgliedertoken in Dienstdateien; normale Antworten enthalten auch keine Tokenhashes.
- Echte TLS-Verbindung mit eigener Test-CA über die Linux-Zertifikatskonfiguration erfolgreich; derselbe Endpunkt wird ohne dieses Vertrauen abgewiesen. Kein Zertifikats-Bypass. Der Client folgt keinen Weiterleitungen, begrenzt Antworten, akzeptiert keine schwachen Versionsbestätigungen, reflektiert keine beliebigen Dienstfehler und bricht auch eine nach den Antwort-Headern blockierte Übertragung ab. Abbruch eines laufenden Verschlüsselungshelfers beendet und erntet dessen Prozess zeitnah.
- Vier neue Rust-Prüfungen erfolgreich: mehrere age-Empfänger und Entzug, Manipulation/Abschneiden, Options-/Größenvalidierung, leere Daten und age-Streamgrenzen. Beide vorhandenen Prozess-/Pipe-Kompatibilitätsprüfungen bestehen weiterhin. Reproduzierbar: `ITOP_DOTNET=/pfad/zu/dotnet bash native/team/check-linux.sh`.
- Native Updateprüfung, Arbeitsbereichsstatus und MCP-Initialisierung verwenden dieselbe Versionskennung aus der Backend-Assembly. Die veraltete Update-/MCP-Kennung `1.0.0` wurde korrigiert. 66 Tresor-/Arbeitsbereichsprüfungen, 16 echte SSH/MCP-Prüfungen, 35 Katalog-MCP-Prüfungen und 19 Frontendprüfungen erfolgreich. MCP-Werkzeugumfang und Freigaben bleiben unverändert.
- Erneute öffentliche HTTP-Prüfung: Produktseite enthält den aktuellen Download und Prüfbericht; Archiv (42.744.007 Bytes), `VALIDATION-v2.txt` und `SHA256SUMS-v2` jeweils HTTP 200. Es wurde kein neues App-Archiv erzeugt oder aktiviert.

Lokale Nachweise: `native/output/team-evidence/`. Sämtliche Teamtests verwenden synthetische Daten und temporäre Verzeichnisse; der produktive Tresor und die laufende Vorschau bleiben unberührt. Offen sind insbesondere native Arbeitsbereichsauswahl, verschlüsselter lokaler Cache, Formular-/Konfliktvergleich, Trennung lokaler Hostbestätigungen und Einstellungen, Sicherungs-/Wiederherstellungsintegration sowie vollständige Bedien- und Plattformabnahme. Dieser Zwischenstand erfüllt den Gesamtumfang noch nicht.

## Native Backend-Anbindung gemeinsamer Bestände (31. Oktober 2026)

Dieser Abschnitt ergänzt den vorherigen Entwicklungsstand. Die Backend-Anbindung einschließlich verschlüsselter Profile/Caches, privater Einstellungen/Hostbestätigungen, dauerhaftem Entwurf, feldweisem Vergleich und Sicherung/Wiederherstellung ist jetzt implementiert. Die native Team-Oberfläche und ihre Bedienabnahme sind weiterhin offen. Das öffentliche Vorschauarchiv und der produktive Tresor bleiben unverändert.

- 47 zusätzliche Prüfungen verwenden drei getrennte native `Workspace`-/`Api`-Instanzen mit echten HTTP-Anfragen und dem age-Helfer. Geprüft: exakte verschlüsselte Format-3-Rückfallkopie, private Authentisierung nur im internen Tresor, Einrichtung/Beitritt, Rollen und Zuordnungen, Trennung persönlicher Daten, gemeinsamer Änderungsstand, explizite Offline-Kopie, weiterhin unabhängiger lokaler Bestand, bekannte Widerrufe und Entfernen des lokalen Zugangs.
- Eine offene Bearbeitung hält ihren ursprünglichen verschlüsselten Stand, während Hintergrundaktualisierungen weiterlaufen. Unterschiedliche Felder werden ohne Verlust beider Änderungen zusammengeführt. Widersprüchliche Kennwörter erscheinen auf allen Seiten des Vergleichs ausschließlich verborgen; eine ausdrückliche Auswahl wird korrekt übernommen. Veraltete Formulare werden ohne passenden Bearbeitungskontext abgewiesen und können auch nach einem Wechsel keine Daten in den lokalen Bestand schreiben.
- Ein absichtlich fehlgeschlagener Austausch der lokalen Wiederherstellungskopie beim Ersetzen eines ausstehenden Entwurfs erhält die ursprüngliche Vorgangskennung, den weiterhin entschlüsselbaren Originalentwurf und das Ziel eines eingeschobenen Dateiverweises. Die neue Schreibweise benutzt unveränderliche Dateien pro Vorgang und aktiviert sie erst mit dem atomar gespeicherten Tresorstand.
- Sperren während eines tatsächlich blockierten gemeinsamen Schreibens reagiert binnen einer Sekunde. Netzwerkantworten können keinen gesperrten Bestand wiederherstellen. Der gespeicherte Vorgang übersteht Entsperren und wird anschließend bestätigt. Ein parallel angelegter MCP-Zugang blockiert das Lesen des lokalen Zustands nicht; Sperren bricht auch dessen wartenden Auditschritt ab und entfernt sein Anmeldeprofil. Der Test fand eine mögliche Sperrreihenfolge in der bisherigen Freigabeanlage; der Auditschritt wartet jetzt außerhalb des lokalen Lesegatters.
- Vollständige Sicherung des gemeinsamen Bestands mit Server-/Schlüssel-/Zugangszuordnungen tatsächlich exportiert und als lokaler Tresor wiederhergestellt. Teamidentitäten und Zugriffstoken fehlen darin. Die Masterpassphrase wurde mit vorhandenen Teamprofilen geändert; Hauptdatei, vorherige Revision und Rückfallkopie akzeptieren die alte Passphrase nicht mehr. Der Teamzugang bleibt mit der neuen Passphrase nutzbar.
- 65 Dienst-/Transportprüfungen und die vier neuen age-Prüfungen bestehen weiterhin; beide bisherigen age-Prozess-/Pipe-Prüfungen ebenfalls. Normale Aktualisierungen verwenden einen authentisierten Metadatenendpunkt und übertragen unveränderte verschlüsselte Bestände nicht erneut. Ein unveränderter Stand schreibt auch den lokalen Tresor nicht neu.
- Getrenntes selbstständiges Linux-Entwicklungspaket unter `native/output/team-dev/` gebaut. Der neue age-Helfer wird mitgeliefert; Lizenzsammlung und Windows-/Mac-Paketlisten berücksichtigen ihn und die internen .NET-Projektverweise. Paketlauf ohne installiertes .NET verwendet den tatsächlichen Helfer und erhält sein verschlüsseltes Profil über Sperren/Entsperren.
- Elf zusätzliche Prüfungen starten zwei tatsächliche gebündelte Backend-Prozesse über stdio sowie den realen Koordinator. Einrichtung, Beitritt, Schreiben und Kontextbenachrichtigungen erfolgreich. Ein Testproxy lässt den Dienst erst nach erfolgreichem Sperren schreiben; Status und Sperren bleiben währenddessen bedienbar. Der gesperrte Prozess übernimmt keine verspäteten Daten. Nach erneutem Entsperren bestätigt derselbe gespeicherte Vorgang den bereits erfolgten Commit, ohne eine zweite Revision zu erzeugen. Entzug erreicht den zweiten Paketprozess. Reproduzierbar: `native/team/tests/native_rpc_test.py`.
- 66 vorhandene Tresor-/Arbeitsbereichsprüfungen, 16 SSH/MCP-, 35 Katalog-MCP- und alle bisherigen SSH-/VNC-Loopbackgruppen erfolgreich. Der MCP-Werkzeugumfang wurde nicht erweitert. Keine neuen GitHub-Jobs gestartet und keine neue Windows-/Mac-Bedienabnahme behauptet.

Aktuelle Nachweise: `native/output/team-evidence/complete-backend-check.log`, `native-integration.log`, `package-rpc.log`, `package-smoke.log`, `backend-after-teams.log`, `network-after-teams.log`, `remote-after-teams.log` und `catalog-after-teams.log`. Diese Backend- und Paketprozessprüfungen ersetzen weder zwei tatsächlich bediente native Frontends noch die offene Plattformabnahme.

Der Entwicklungscode `f36fcd4` wurde anschließend erneut separat paketiert. Beide tatsächlichen Paketprozesse bestehen die elf stdio-/Teamprüfungen erneut; der eigenständige Laufzeittest mit Helfer und Format-3-Profil ist ebenfalls erfolgreich. Das tatsächliche Produktionsfrontend dieses Pakets wurde danach in einem getrennten virtuellen KDE-/Wayland-Desktop mit temporären Daten gestartet: Grafikinitialisierung, Start genau des mitgelieferten Backends und vollständiges Beenden der Testprozesse erfolgreich (`production-launch.json`, `production.exit=0`). Kein UI-Testtreiber und kein produktiver Tresor wurden verwendet. Das Beenden per Testsignal belegt keine manuelle Fensterschließ-Abnahme. `final-package-rpc.log`, `final-package-smoke.log` und `final-package-build.log` halten den letzten Paketlauf fest; die UI für gemeinsame Bestände bleibt ausstehend.

## Fluent-Oberfläche für gemeinsame Bestände (1. November 2026)

Die Arbeitsbereichsauswahl, getrennte Bestands-/Mitgliederansichten, Einrichtung, Beitritt, Rollen, Einladungen und Konfliktvergleich sind jetzt im nativen Frontend implementiert. Die folgenden Linux-Prüfungen ergänzen die bisherigen Backendnachweise; sie schließen die vollständige Plattformabnahme nicht ab.

- 20 Rust-Frontendprüfungen erfolgreich, einschließlich schreibgeschützter Befehlsnavigation. 65 Dienst-/Transportprüfungen sowie jetzt 48 native Teamprüfungen erfolgreich. Die zusätzliche Einladungsprüfung zeigt vor dem Beitritt die normalisierte Dienstadresse, gibt keinen Token aus und verändert den Tresor nicht.
- Zwei tatsächliche native Frontends kommunizieren mit getrennten temporären Tresoren über den echten Koordinator. Einrichtung, Einladung und Beitritt werden über produktive Schaltflächen bedient; die Prüfung verwendet egui-Tastaturereignisse. Die Einrichtungsdaten sind Testvorgaben. Der 15-Sekunden-Anzeigeschutz und die 30-Sekunden-Clipboard-Frist werden tatsächlich abgewartet.
- Gleichzeitige Bearbeitung desselben Serverfelds: Hintergrundaktualisierungen erhalten die eingegebenen Werte. Der abgewiesene Schreibversuch bleibt als verschlüsselter Entwurf erhalten. Die ausdrückliche Auswahl des eigenen Feldwerts im Vergleich führt zu einem von beiden Frontends sichtbaren Ergebnis. Geheimnisse bleiben im Vergleich verborgen.
- Tatsächliche SSH-Shell und authentisierte VNC-Verbindung im gemeinsamen Bestand geöffnet. Der Wechsel zum lokalen Bestand beendet beide Sitzungen, entfernt Sitzungskennungen und eigene Clipboard-Werte und erhält die lokalen Daten. Beim erneuten Online-Öffnen bleiben die Aktionen erreichbar. Der Test fand wechselnde automatische Widgetkennungen nach einer Statusänderung; feste Aktionskennungen verhindern den Fokuswechsel zur Offline-Kopie.
- Der Entzug über das erste Frontend erreicht das zweite automatisch. Angezeigtes Geheimnis und eigener Clipboard-Wert verschwinden, die Ansicht wird schreibgeschützt. Alle SSH-/VNC-Testendpunkte und gestarteten Prozesse werden vollständig geschlossen.
- 26 Darstellungsfälle in Hell/Dunkel, kleinen Fenstern und kompakter Dichte sowie zwei Tastaturabläufe geprüft. Die vorhandene Prüfung echter Bash-/vim-/htop-Prozesse und aller drei VNC-Transporte besteht ebenfalls. Bilder verwenden ausschließlich künstliche Daten; die UI-Testmodule werden aus Produktionspaketen ausgeschlossen.
- Der separat paketierte Linux-Koordinator mit enthaltener .NET-Laufzeit besteht gemeinsam mit zwei gebündelten Backend-Prozessen die elf stdio-/Teamprüfungen ohne `DOTNET_ROOT`, einschließlich verlorener Antwort, spätem Commit nach Sperren und Entzug. Ein Teamdienst wird weder von der App automatisch gestartet noch öffentlich betrieben.

Nachweise: `native/output/team-ui-evidence/`, insbesondere `live/result.json`, die beiden Frontendprotokolle, `backend-team-tests.log`, `unit-tests.log`, Darstellungsberichte und `service-rpc.log`. Die Prüfung ersetzt keine vollständige manuelle Tastatur-/Bedienhilfenabnahme oder neue Windows-/Mac-Abnahme. Produktiver Tresor und laufende frühere App bleiben unberührt. Das 2026-Gesamtziel bleibt offen.

## Veröffentlichung der geprüften Linux-Teamvorschau (1. November 2026)

Produktcode `13de383`: eigenständige App und separat startbarer Teamdienst erneut gebaut. Elf Teamprüfungen gegen die beiden tatsächlichen App-Backends und den selbstständigen Dienst erfolgreich; Paketlauf ohne `DOTNET_ROOT` sowie Start des tatsächlichen Produktionsfrontends mit gebündeltem Backend im getrennten KDE-/Wayland-Desktop ebenfalls erfolgreich. Alle 26 Darstellungsfälle und die beiden Tastaturabläufe wurden mit den festen Aktionskennungen erneut erfolgreich ausgeführt. Die Produktionsprogramme enthalten keinen opt-in UI-Testtreiber.

Die Website bietet unter `previews/2026-11-01-fluent-teams/linux/` App, optionalen Teamdienst, `SHA256SUMS` und `VALIDATION.txt` an. Das App-Archiv hat 43.386.471 Bytes und SHA-256 `072a74b6c88813d5368e41dcc249bc80ed81bb369f334a96b31a6451ebf19620`. Alle vier Dateien wurden öffentlich über HTTPS heruntergeladen und mit den lokalen Kandidaten verglichen. Der zusätzliche tatsächliche Browserdownload stimmt in Größe, Prüfsumme, den fünf Programmdateien und ausführbaren Dateirechten überein.

Der Website-Build einschließlich Typprüfung, der getrennte Container mit Health-/Produkt-/Rechtstextseiten und neuem Bild sowie die sichtbaren deutschen/englischen Downloadtexte sind erfolgreich geprüft. Bei der Aktivierung wurden ausschließlich die Organizer-Inhaltsdatei und ein zusätzliches Testdatenbild geändert; das vorherige Image ist als Rückfallstand erhalten. Website-Container gesund, temporärer Prüfcontainer beendet. Die lokale Website-Arbeitskopie wurde nur bei unverändertem Ausgangsstand mit Sicherung aktualisiert. Ältere Downloads und der stabile Update-Feed bleiben erhalten.

Zusätzliche Nachweise: `native/output/team-ui-evidence/package-rpc.log`, `package-smoke.log`, `production-launch.json`, `final-all/result.json`, `deployment-result.json`, `preflight.json` und `public-download/`. Die öffentliche Bereitstellung dieser Linux-Entwicklungsvorschau schließt das 2026-Gesamtziel und die offene vollständige Plattform-/Bedienabnahme nicht ab.

## Aktueller Fluent-/Teamstand unter Windows (1. November 2026)

Produktcode `28757a8` wurde lokal als eigenständiges Windows-x64-Paket gebaut und tatsächlich in der vorhandenen Windows-11-VM (NT 10.0.26300.0) ausgeführt. Es wurde kein GitHub-Job gestartet. Der virtuelle Grafikadapter verwendet den separat geprüften Mesa-Testtreiber außerhalb des Produktpakets; eine Hardware-GPU-Abnahme wird nicht behauptet. Im Gast ist keine systemweite Visual-C++-Laufzeit vorhanden. Alle vier Rust-Programme bestehen die zusätzliche PE-Importprüfung.

- Die visuelle Kontrolle des ersten Windows-Teamablaufs fand einen echten Codepagefehler: der in der Oberfläche eingegebene Name `Teamprüfung – gemeinsame Infrastruktur` kam beschädigt beim Backend an. Das vorherige Paket scheitert reproduzierbar am neuen Test mit wörtlichen UTF-8-Bytes. Das Backend setzt jetzt vor beiden stdio-Einstiegspunkten ausdrücklich UTF-8 ohne BOM. Umlaute, Eurozeichen, CJK und Emoji einschließlich geteilter Vierbytefolge, Unicode-Passphrase, Kontoname und Geheimnis bleiben nach Speichern/Entsperren unverändert. Der tatsächliche Team-UI-Treiber prüft außerdem den unveränderten Namen.
- 20 Rust-Frontendprüfungen, 42 Backend- und 21 Arbeitsbereichsprüfungen erfolgreich auf Windows. Die drei Linux-spezifischen Dateirechte-/Symlinkprüfungen werden nicht als Windows-Ergebnisse gezählt. Alle 26 Darstellungsfälle und zwei Tastaturabläufe erfolgreich; Aufnahmen in Hell/Dunkel und kleinen Fenstern durchgesehen.
- Das tatsächliche Produktionsfrontend öffnet ein Fenster und startet genau sein gebündeltes Backend mit dem eigenen Testdatenordner. Reguläres Schließen beendet Frontend und Backend vollständig. Keine UI-Testfunktionen im ausgelieferten Frontend. Der Paketierer lehnt einen tatsächlich gebauten UI-Testfrontend-Stand vor dem Schreiben eines Pakets ab und verlangt einen leeren Ausgabeordner. Die Lizenzsammlung berücksichtigt auch den Windows-Buildcache.
- Zwei tatsächlich ausgeführte Windows-Frontends und der selbstständige Windows-Koordinator bestehen Einrichtung, Beitritt, Rollen, Einladungen, tatsächlich abgewartete 15-/30-Sekunden-Fristen, parallele Bearbeitung, Entwurferhalt, Konfliktauswahl, SSH/VNC, Kontextwechsel und Entzug. Der zweite Client wird schreibgeschützt und entfernt Geheimnis/Clipboard. Die korrigierte Unicodebezeichnung ist auch in den Aufnahmen unverändert.
- Echte Bash-/vim-/htop-Prozesse in der isolierten SSH-Testgegenstelle, PTY-Größenänderung, Eingaben und Sitzungswechsel erfolgreich. Fünf authentisierte VNC-Sitzungen über direkte Verbindung, denselben SSH-Server und separaten Gateway; Maus/Tasten, parallele Sitzungen, reguläres Ende, Sperren und vollständiger Abbau erfolgreich. Verschlüsselte Komplettsicherung mit Zuordnungen tatsächlich wiederhergestellt. Sämtliche Netzendpunkte und Test-Shellprozesse beendet.
- Die POSIX-Testgegenstelle beendet interaktive Container-Shells jetzt mit SIGHUP und räumt bei Bedarf ausschließlich ihre eigene, privat gespeicherte Containerkennung auf. Interaktives Bash ignorierte das bisherige SIGTERM; dies betraf den Testprozessabbau. Eine Paket- oder Produktverbindung wird dadurch nicht verdeckt: die Testprüfung verlangt weiterhin geschlossene SSH-/VNC-Sockets vor dem allgemeinen Fixture-Aufräumen.
- Linux: alle 66 Backend-/Arbeitsbereichs-, 16 SSH/MCP- und 35 Katalog-MCP-Prüfungen sowie der tatsächliche Zwei-Frontend-Teamablauf erneut erfolgreich. Der neue rohe UTF-8-Prozesstest besteht sowohl gegen das korrigierte Debug-Backend als auch gegen das unveränderte öffentlich angebotene Linux-Backend. Der bisherige Linux-Stand verarbeitet UTF-8 bereits korrekt. Produktiver Tresor und laufende frühere Linux-App bleiben unberührt.

Nachweise: `native/output/windows-team-evidence/utf8-desktop/result.json`, `encoding-before-fix.log`, `utf8-desktop/encoding-result.json`, `utf8-desktop/views-result.json`, `utf8-desktop/live-result.json`, `utf8-desktop/production-result.json` sowie die Linux-Protokolle in demselben Ordner. Der Windows-Testdienst und alle temporären Tresore wurden entfernt; die VM ist regulär heruntergefahren. Private VM-Steuerungsdaten bleiben außerhalb des Repositorys.

Die öffentliche Windows-Vorschau steht neben Linux auf stickelbroeck.com: `previews/2026-11-01-fluent-teams/windows/`. Archivgröße 40.580.645 Bytes, SHA-256 `96efafe224b23023b8671254a4b3cf9d0ca80ec55d9dfc23ec2c5a6a261a9c0f`. Drei öffentliche HTTPS-Dateien sowie der tatsächliche Browserdownload sind in Größe und Prüfsumme mit dem Kandidaten abgeglichen; alle fünf Programme stimmen mit dem VM-Paket überein. Website-Build/Typprüfung, separater Prüfcontainer und deutsche/englische Downloadtexte erfolgreich. Nur die Organizer-Inhaltsdatei wurde aktiviert; vorheriges Image bleibt Rückfallstand. Linux-Dateien und stabiler Update-Feed unverändert. Öffentliche Nachweise: `public-download/` und `deployment-result.json` im genannten Belegordner.

Das ist weiterhin eine Entwicklungsvorschau. Vollständige handbediente Tastatur-/Bedienhilfenprüfung, tatsächlicher Systemfarbschemawechsel und die im Gesamtplan offenen Abläufe bleiben offen. Die neue Mac-Abnahme bleibt entsprechend der Vereinbarung zu lokal verfügbaren Prüfungen zurückgestellt. Kein Windows-Herausgebersignatur-/Notarisierungsnachweis und kein Abschluss des 2026-Gesamtziels.

## Große Vergleiche, Unicode und saubere Linux-Archive (1. November 2026)

Der native Teamvergleich liefert begrenzte Seiten und redigierte Vollwerte in Unicode-sicheren Abschnitten. Entscheidungen bleiben beim Blättern erhalten und werden vor der bestätigten Übernahme in Paketen zu 100 übertragen. Vollständige Daten bilden weiterhin die Grundlage der Zusammenführung. Entwurf, Arbeitsbereich, Sperrgeneration und Dienstrevision begrenzen die Vergleichskennung; Sperren, Entzug und Abschluss verwerfen sie. Ein beim Vergleich bekannt werdender HTTP-401 entzieht den Kontext unmittelbar. Ein erfolgreiches ausdrückliches Wiederverbinden beendet den Offline-Modus und erlaubt wieder Hintergrundaktualisierungen.

- 65 Dienst-/Protokoll-, 57 native Team- und 19 Vergleichsprüfungen erfolgreich. Gültige Dokumentation erzeugt im alten vollständigen Vergleich mehr als 40 MB; alle 80 Einträge und Widersprüche sind über die neuen Seiten vollständig erreichbar. 2000 Entscheidungen lassen sich in begrenzten Paketen übertragen. Vollwertabschnitte erhalten UTF-16-Surrogatpaare und werden verlustfrei zusammengesetzt. Kennungen bleiben nach Sperren/Entsperren, Auflösen oder Entzug ungültig; Geheimnisse bleiben auch beim Vollwertabruf verborgen.
- 21 Frontendprüfungen einschließlich eingebetteter Glyphen für Umlaute, Euro, CJK, Hangul und Emoji erfolgreich. Red Hat Text und Source Code Pro bleiben primär. Die OFL-Ersatzschriften sind eingebettet, Herkunft/Modifikation/Hashes dokumentiert und Lizenzen in den Paketierern ergänzt. Keine Abhängigkeit von Systemschriften oder einem Font-Download beim Start.
- Tatsächliches Linux-Frontend gegen lokalen Koordinator: 110 gleichzeitige Notizkonflikte, vollständigen langen Unicode-Wert abschnittsweise lesen, Vor-/Zurückblättern mit erhaltener Auswahl und mehr als ein Auswahlpaket erfolgreich. Alle 110 Notizen bleiben nach bestätigter Übernahme vollständig im gewählten Entwurf. Der Notiztitel steht im Vergleich statt nur der technischen Feldkennung.
- 29 Ansichten und zwei Tastaturabläufe erfolgreich; betroffene Vergleichsansichten nach der Korrektur von gedehntem Blocksatz erneut geprüft. CJK und Schlüssel-Emoji sind in der Leseansicht tatsächlich sichtbar. Die Vergleichsspalten bleiben bei langen Werten getrennt. Der bestehende Zwei-Frontend-Ablauf besteht weiterhin Einrichtung/Beitritt, Rollen, tatsächliche 15-/30-Sekunden-Fristen, parallele Bearbeitung, SSH/VNC, Kontextwechsel und Entzug. Alle Testverbindungen geschlossen.
- Bestehende 45 Backend-/21 Arbeitsbereichs-, 16 SSH/MCP- und 35 Katalog-MCP-Prüfungen erfolgreich. Produktiver Tresor und die laufende frühere Linux-App bleiben unberührt. GitHub Actions wurde nicht gestartet.
- Der Linux-Paketierer archiviert ausschließlich einen frischen Zwischenordner. Ein tatsächlich gebautes Archiv enthält weder eine künstliche Tresordatei noch eine alte UI-Testdatei aus dem vorhandenen Ausgabeordner; beide lokalen Dateien bleiben dort unverändert. Generierte Installationsdateien werden atomar ersetzt. Nachweis: `native/output/package-isolation-evidence/`.

Aktuelle Nachweise: `native/output/comparison-evidence/` mit Backend-/Frontendprotokollen, `large-live/result.json`, `live/result.json`, `visual/result.json` und `final-visual/`. Diese neue Vergleichs-/Schriftversion ist damit unter Linux geprüft; eine erneute Windows-VM-Prüfung dieser Änderungen und die vollständige Bedienabnahme werden hier nicht behauptet. Die zuvor öffentlich angebotenen Linux-/Windows-Vorschauen und der stabile Update-Feed bleiben unverändert. Das Gesamtziel bleibt offen.

Produktcode `db25d1d`: getrenntes Linux-Archiv unter `native/output/comparison-preview/IT-Organizer-Pro-2026-comparison-preview-linux-x64.tar.gz` gebaut (54.351.949 Bytes, SHA-256 `b73281b207ead2a132ecf320fa028af216dbb9ff630efd8fffecf42186785773`). Erneute Archivprüfung mit künstlichen lokalen Zusatzdateien erfolgreich; beide Fontlizenzen und alle fünf Programme enthalten. Der Paketlauf ohne installierte .NET-Laufzeit besteht Identität/Helfer, Schlüssel, verschlüsselte Sicherung und Sperren/Öffnen. Das tatsächliche Produktionsfrontend initialisiert Grafik und genau das gebündelte Backend im getrennten KDE-/Wayland-Desktop; Testbereinigung beendet beide. Das ist kein Nachweis handbedienten Fensterschließens. Kein UI-Testtreiber im Produktionsprogramm. `sourceModified` bleibt ausdrücklich wahr: die vorhandene lokale Backend-Lockdatei wird nicht in diesen Commit übernommen; zusätzlich wurden nur die Zeilenenden des übernommenen Lizenztexts vereinheitlicht. Nachweise: `package-result.json`, `package-smoke.log`, `production/production-launch.json` im genannten Belegordner.

Die Website und ihre drei bisherigen Linux-/Windows-Archivlinks wurden erneut über HTTPS abgerufen (HTTP 200; unveränderte Größen); Nachweis `public-page-current.json`. Dieses neue lokale Paket wurde nicht öffentlich bereitgestellt. Als konkreter weiterer Robustheitspunkt bleibt die Angleichung großer normaler nativer Anfrage-/Antwortgrößen an die bereits zulässigen Bestandsgrößen offen; die neue Vergleichsübertragung ist separat begrenzt und geprüft. Dazu kommen die oben dokumentierten offenen Bedien- und Plattformprüfungen.

## Große normale Datenübertragung und Fehlerabschluss (1. November 2026)

Die zuvor genannte Größenlücke ist im nativen Transport korrigiert: Anfragen dürfen bis zu 56 Millionen UTF-16-Einheiten enthalten; der Frontend-Sender begrenzt den vollständigen UTF-8-Frame einschließlich LF auf 56 Millionen Bytes. Derselbe Bytewert begrenzt Backend-Antworten im Frontend. Das erhält die vollständigen Inhalte gültiger 40-MB-Bestände einschließlich zusätzlicher Ansichtsmetadaten. Der Backend-Leser arbeitet gepuffert und behält bereits eingelesene Folgeanfragen; die Frontend-Begrenzung greift vor dem Lesen einer beliebig großen vollständigen Antwort. Übergroße ausgehende Anfragen schreiben keinen Teilframe und lassen folgende Anfragen zu. Ungültiges UTF-8, ungültiges Antwort-JSON, Größenfehler und Verbindungsende werden sichtbar behandelt. Ein fataler Fehler bereinigt auch den Bridge-Besitz, damit das Backend EOF erhält und Freigaben/Sitzungen beendet. Die bisherigen MCP-Grenzen von 100.000 bzw. 200.000 Zeichen und der Berechtigungsumfang bleiben erhalten.

- 45 Backend-, 21 Arbeitsbereichs- und elf neue Protokollprüfungen erfolgreich. Ein tatsächlicher Backend-Prozess öffnet einen gültigen verschlüsselten Bestand von 39.800.000 Klartextbytes mit 80 Notizen und 20.000 Auditzeilen. Die normale Ansicht hat 40.280.148 Bytes. Ein Server mit mehr als 5 MB Inhalt lässt sich vollständig speichern und nach Sperren wieder öffnen. Folgeanfragen, CRLF, geteilte Unicode-Daten, EOF, Größenfehler und Abbruch eines wartenden Lesers sind geprüft.
- 24 Rust-Frontendprüfungen erfolgreich. Der Leser verwirft einen übergroßen kontinuierlichen Strom nach begrenzten Lesevorgängen; UTF-8 bleibt über einzelne Bytegrenzen erhalten. Der Sender schreibt bei einer Größenablehnung keine Daten und überträgt die nächste Anfrage korrekt.
- Tatsächliches Linux-Frontend mit derselben großen Ansicht: Name über das normale Serverformular per Tastatur geändert, vollständiger Server über die Bridge gespeichert, gesperrt und erneut geöffnet. Die Prüfsumme über Kennungen und sämtliche Notizbytes bleibt unverändert. Geheimnisse fehlen weiterhin in der normalen Ansicht. Ein separater fehlerhafter Testprozess beweist tatsächliche UI-Sperre, Geheimnis-/Clipboard-Bereinigung und geschlossenen Backend-stdin nach einer ungültigen Antwort.
- 16 SSH/MCP- und 35 Katalog-MCP-Prüfungen sowie 65 Dienst-, 57 native Team- und 19 Vergleichsprüfungen erfolgreich. Tatsächlicher Desktopdurchlauf mit Bash/vim/htop, Größenänderungen, allen drei VNC-Verbindungen, Eingaben, Sitzungswechsel und vollständiger Sicherungswiederherstellung erfolgreich. Der erste Versuch nutzte eine Gegenstelle ohne vim; der zweite fand durch den isolierten XDG-Datenpfad das vorhandene Podman-Image nicht. Der erfolgreiche Durchlauf nutzt den bereits vorhandenen Podman-Wrapper für den privaten Containerbestand und das Image `localhost/itop-tui-test:latest`. Der direkte Desktop-Test prüft fehlende lokale TUI-Programme jetzt vor dem Verbindungsaufbau. Diese Vorversuche werden nicht als erfolgreiche App-Abnahme gezählt.

Nachweise: `native/output/rpc-size-evidence/` mit den Testprotokollen, `large-ui/fixture.json`, `large-ui/result.json`, `large-ui/fault-result.json` und `live/live-result.json`. Der produktive Tresor und die laufende frühere Linux-App bleiben erhalten. Kein GitHub-Job; die öffentlichen Downloads wurden nicht geändert. Eine neue Windows-/Mac-Abnahme dieser Änderungen wird nicht behauptet.

Die Quellprüfung für den nächsten offenen Personalisierungspunkt zeigt zudem: winit 0.30.13 liefert unter Linux für `system_theme()` immer `None`. Die bisherige Einstellung System kann deshalb unter Linux keinen tatsächlichen Desktop-Farbschemawechsel verfolgen. Dafür bleibt eine echte Linux-Integration mit Laufzeitprüfung umzusetzen; die bisherigen Zuordnungs-Unit-Tests belegen diese Systemintegration nicht. Weitere offene Abnahmepunkte bleiben in `DESIGN-2026.md` und `MANUAL-ACCEPTANCE.md` erhalten.

Produktcode `38ad0bd`: eigenständiges Linux-Paket unter `native/output/rpc-preview/IT-Organizer-Pro-2026-rpc-preview-linux-x64.tar.gz` gebaut (54.361.324 Bytes, SHA-256 `7853084371d60e890d6c949adea8838a19f0895c0fa39f077af826c911a2a7ed`). Der Paketlauf ohne installierte Laufzeit besteht Identität/Helfer, Schlüssel, verschlüsselte Sicherung und Sperren/Öffnen. Der große Formularablauf besteht erneut gegen das tatsächlich gebündelte Backend; vollständige Notiz-Prüfsumme und erneutes Entsperren unverändert. Der Fehlerabschluss mit tatsächlichem Backend-EOF besteht ebenfalls. Produktionsfrontend ohne UI-Testcode startet Grafik und genau sein gebündeltes Backend im getrennten KDE-/Wayland-Desktop; beide Testprozesse werden beendet. Das belegt den Programmstart und die Testbereinigung, kein handbedientes Fensterschließen. Zwei tatsächliche Teamfrontends bestehen nach der Transportänderung erneut Einrichtung/Beitritt, Rollen, Clipboard-Fristen, parallele Bearbeitung, Vergleich, SSH/VNC, Kontextwechsel und Entzug. Alle Testendpunkte geschlossen. Nachweise: `package-result.json`, `package-smoke.log`, `package-large-ui/`, `production/` und `team-live/result.json` in `native/output/rpc-size-evidence/`. Das neue Paket ist weiterhin nur lokal; die frühere produktive App und die öffentlichen Downloads bleiben unverändert. Die bestehende uncommittete Backend-Lockdatei bleibt bytegleich erhalten.

## Tatsächliches Linux-Systemfarbschema (1. November 2026)

Die im vorigen Abschnitt belegte Linux-Lücke ist korrigiert. Das Frontend liest und beobachtet unter Linux die standardisierte Einstellung `org.freedesktop.appearance/color-scheme` über das Desktop-Portal. [Portalvertrag](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html). Bekannte Werte wählen Hell/Dunkel, unbekannte Werte bleiben ohne Systemvorgabe. Feste persönliche Vorgaben haben Vorrang. Portalzugriffe laufen außerhalb des UI-Threads mit begrenzten Wartezeiten, Wiederholung und Beendigung beim App-Ende. Ein regelmäßiger zusätzlicher Lesezugriff erlaubt die Wiederaufnahme nach einem Dienstwechsel. Windows/macOS verwenden weiter die bestehende winit-Erkennung. Die eingebundenen Linux-Bibliotheken waren bereits mit denselben Versionen im Lockfile enthalten; nur die direkten Abhängigkeiten wurden ergänzt. Keine Backend-/MCP-Schnittstelle geändert.

- Der neue tatsächliche Desktop-Test scheitert vor der Anbindung reproduzierbar: Portal Hell, App dunkel, `system None`. Nach der Korrektur bestehen sechs Schritte im privaten KDE-/Wayland-Desktop: System Hell/Dunkel, feste Vorgaben über die realen Einstellungsschaltflächen per Tastatur, Rückkehr zu System und tatsächlicher Portal-Neustart mit anderer D-Bus-Kennung. Die Beobachtungen lesen den tatsächlichen App-Stil; es werden keine egui-Systemfarben injiziert.
- Eine per Tastatur eingegebene ungespeicherte Serverbezeichnung bleibt beim Wechsel erhalten. Serverauswahl, gespeicherte Farbvorgabe, kompakte Dichte und reduzierte Bewegung bleiben unverändert. Gleichzeitig geöffnete tatsächliche SSH-/VNC-Verbindungen behalten ihre Sitzungskennungen durch sämtliche Desktop-Schritte einschließlich Dienstneustart. Eine tatsächliche VNC-Passwortauthentisierung ist nachgewiesen; danach sind alle Testendpunkte und Shellprozesse geschlossen.
- Ein eigener Frontendprozess ohne erreichbaren Sitzungsbus besteht Start/Entsperren sowie System-Fallback und manuelle Hell-/Dunkelauswahl in drei weiteren Schritten. Kein Warten auf das Portal im UI-Thread; reguläres Testfenster-Ende erfolgreich. Das ist ein gezielt fehlendes Portal, keine Behauptung einer Prüfung sämtlicher Linux-Desktops.
- 25 Frontendprüfungen und die bisherigen 29 Ansichten samt zwei Tastaturabläufen erfolgreich. Die tatsächlichen hellen/dunklen Aufnahmen wurden durchgesehen. Die Produktgestaltung bleibt unverändert; der gleiche Farbschema-Pfad läuft auch in UI-Tests.

Nachweise: `native/output/system-theme-evidence/before-fix/`, `connected/result.json`, `connected/desktop/`, `connected/missing/`, `frontend-tests.log` und `visual/result.json`. Der produktive Desktop, Tresor und die laufende frühere Linux-App bleiben unverändert. Der neue Stand ist noch nicht im Website-Download. Der aktuelle Windows-Systemfarbschemawechsel und die vollständige Bedienabnahme bleiben offen; die Mac-Prüfung bleibt entsprechend der Vereinbarung zu lokalen Prüfungen zurückgestellt. Das Gesamtziel ist damit weiterhin nicht vollständig abgenommen.

Produktcode `822007a`: neues eigenständiges Linux-Archiv unter `native/output/system-theme-preview/IT-Organizer-Pro-2026-system-theme-preview-linux-x64.tar.gz` gebaut (54.677.116 Bytes, SHA-256 `77e6472db6d3f3cd90bb12fb1d103cc9ee3303c4045665f9ff02f87bf8d707d4`). Paketlauf ohne installierte .NET-Laufzeit erfolgreich. Das tatsächliche Produktionsprogramm ohne UI-Testtreiber öffnet Grafik und genau das gebündelte Backend; Spectacle-Aufnahmen aus dem privaten KDE-Desktop zeigen den echten Einrichtungsbildschirm bei System/Hell und System/Dunkel. Die Aufnahmen wurden durchgesehen. Eine reguläre Schließanforderung über KWin an ausschließlich die PID dieses Testfensters beendet das Frontend mit Exitcode 0 und anschließend das Backend vollständig. Damit ist der Produktionsabschluss des zusätzlichen Beobachters nachgewiesen; ein vollständig handbedienter Gesamtdurchlauf wird daraus nicht abgeleitet. Der KWin-Test verlangt private temporäre XDG-Verzeichnisse und ändert keine fremden Fenster. Nachweise: `package-result.json`, `package-smoke.log`, `production/production-launch.json`, `production/production-light.png` und `production/production-dark.png` in `native/output/system-theme-evidence/`. Das Archiv enthält ausschließlich generierte Dateien, keinen UI-Testtreiber und keine Tresordatei. Die lokale Backend-Lockdatei bleibt bytegleich im ursprünglichen uncommitteten Stand. Die öffentlichen Downloads wurden nicht geändert.
