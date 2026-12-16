# Was der Wechsel von Remote Desktop Manager mit sich bringt

Stand 15. Dezember 2026. Dieser Vergleich bezieht sich auf die native Entwicklungsvorschau von IT-Organizer Pro und auf Devolutions Remote Desktop Manager Free 2027.1.0.5 unter Linux. Er konzentriert sich auf Serververwaltung, Sitzungen und Zugänge. Die stabilen Downloads von IT-Organizer Pro können abweichen.

## Vom ersten Import zur Sitzung

1. Öffne **Server hinzufügen → Aus .rdp-Datei übernehmen …**. Prüfe Adresse, Port und Benutzer. Speichere den neuen Eintrag im gewünschten Arbeitsbereich. Dateien mit Gatewayvorgaben erfordern die manuelle Einrichtung. [Importgrenzen](../native/rdp/IMPORT.md)
2. Ordne im Servereintrag unter **Verbindungen → RDP-Profil bearbeiten** bei Bedarf einen Zugang und ein eigenes RD-Gateway zu. Der integrierte Tab erfordert das [FreeRDP-Modul](../native/rdp/README.md#bauen).
3. Öffne weitere Sitzungen. **Sitzungen** zeigt auch SSH und VNC. Mit Rechtsklick auf den Tab kannst du ihn benennen, gruppieren oder anheften. **Andere trennen …** behält den gewählten Tab und alle angehefteten Tabs. Vor dem Trennen zeigt die App alle betroffenen Sitzungen.
4. Zum Beobachten eines Desktops aktiviere **Nur ansehen**. Für ein Bild zur Fehlerdokumentation öffne die ungeteilte Gesamtansicht und wähle **Sitzung → Bildschirmfoto speichern …**. Die Datei enthält alle sichtbaren Daten und liegt unverschlüsselt außerhalb des Tresors.

## Funktionsvergleich

| Aufgabe | In RDM beobachtet oder dokumentiert | In IT-Organizer Pro verfügbar und noch offen |
| --- | --- | --- |
| Bestehende Verbindungen übernehmen | Die Linux-Ausgabe bot für eine Testdatei den Import oder eine Dateiverknüpfung an. Außerdem waren Formate für andere Clients auswählbar. | Lokale Übernahme eines einzelnen RDP-Ziels zur Prüfung. Keine dauerhafte Dateiverknüpfung. Separater [Import von Passwortdaten](../native/PASSWORTMANAGER.md). |
| Server und Anmeldedaten trennen | Verknüpfte Anmeldedaten, Gateway, Schnellverbindung, Speichern als neuer Eintrag | Dauerhafte Zuordnung zu Server und Gateway, einmalige Auswahl und Übernahme einer Schnellverbindung als neuer Server ohne Anmeldedaten oder Zertifikatsausnahme |
| Sitzungen organisieren | Liste geöffneter Sitzungen, einzelne, andere oder alle Tabs schließen, Tab-Gruppen, Anheften und Umbenennen | Gemeinsame [Sitzungsübersicht](../native/rdp/README.md#mehrere-sitzungen-verwalten) mit Suche, Tastatursteuerung, Gruppen, eigenen Tabnamen und Anheften. Wechsel über Startseite oder Serververzeichnis. Namen und Gruppen bleiben pro Arbeitsbereich, gespeichertem Server und Protokoll auf dem Gerät erhalten. Auch parallele SSH-Tabs können eigene Namen tragen. |
| Desktops anordnen | Abdocken, Kacheln bis 2 × 2, gespeicherte Layouts, dynamische Auflösung | Einzelansicht, zwei RDP-Tabs neben- oder untereinander mit Seitenwechsel, Vollbild, zwei virtuelle Monitore, Skalierung und dynamische Größenänderung mit passenden Gegenstellen. Keine frei schwebenden Fenster oder gespeicherten Raster. |
| Eingaben steuern | Je nach Plattform und Sitzung Ansichtsmodus, Tastenkombinationen und Zwischenablage | Lokale Eingabesperre je RDP-Tab, vier zusätzliche Windows-Tastenkombinationen und Strg+Alt+Entf. Eine Textzeile kann einmalig nach Freigabe gesendet werden. Keine dauerhafte Zwischenablage- oder Laufwerksumleitung. |
| Verbindungsabbruch | Ein getrennter Tab bot unter anderem den Neuaufbau mit aktualisierten Anmeldedaten an. | Optional ein zeitversetzter Neuversuch mit gespeichertem Konto. Kein dauerhaft geparkter RDP-Tab nach Abbruch. |
| Ein Bild oder einen Ablauf dokumentieren | Bildschirmfoto und je nach Ausgabe Videoaufzeichnung | [PNG oder zeitlich begrenztes GIF](../native/rdp/README.md#bildschirmfoto-speichern) mit eigener Bestätigung pro Sitzung, ohne Ton. Keine zentrale Aufzeichnungsablage. |
| Im Team arbeiten | Die Herstellerdokumentation beschreibt zentrale Datenquellen, Rechte und Berichte. | [Selbst betriebener Teamdienst](../native/team/README.md) mit Rollen und verschlüsselten gemeinsamen Beständen, [begrenzte MCP-Freigaben](../native/TEAM-MCP.md). Bei Bedarf ein [separates Guacamole-Portal](../deploy/guacamole/README.md). |

## Aussagekraft der Prüfung

Die installierte RDM-Free-Ausgabe lief in einem leeren Testprofil mit isoliertem Netzwerk. Die Importvorschau wurde mit einer synthetischen Datei bis zur Auswahl des Ziels geprüft. Nach einer absichtlich erfolglosen lokalen Verbindung ließen sich ein Tab umbenennen, anheften und in ein eigenes Fenster verschieben. Andere Einträge in den Menüs belegen die verfügbaren Optionen. Eine angemeldete RDM-Sitzung wurde bei diesem Vergleich nicht geprüft.

Die [Sitzungsaktionen](https://docs.devolutions.net/rdm/ribbon-menu-bar/actions), die [Liste geöffneter Sitzungen](https://docs.devolutions.net/rdm/ribbon-menu-bar/view/opened-sessions) und die [Menüübersicht](https://docs.devolutions.net/rdm/ribbon-menu-bar) ergänzen die Beobachtungen. Die Dokumentation umfasst mehrere Plattformen und Ausgaben. Funktionen können je nach Lizenz, Protokoll und Betriebssystem abweichen. Die Implementierung verwendet eigene Bedienelemente und übernimmt keine Dateien aus RDM.

Der [Prüfbericht](../native/VALIDATION.md) trennt die bisherigen Plattformtests von den neuen Ergänzungen. Die [Abnahmeliste](../native/MANUAL-ACCEPTANCE.md) beschreibt die Prüfungen an echten Zielsystemen.
