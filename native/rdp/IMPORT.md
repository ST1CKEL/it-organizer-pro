# Einen Server aus einer .rdp-Datei anlegen

1. Öffne **Server hinzufügen** und wähle **Aus .rdp-Datei übernehmen …**.
2. Wähle eine lokale Datei in UTF-8 oder UTF-16 mit höchstens 256 KiB. Kopiere sie bei Bedarf in einen lokalen Ordner ohne Verknüpfungen. Auf macOS muss sie auf dem Startvolume oder dem zugehörigen Datenvolume liegen.
3. Prüfe Servername, Adresse, Port und Benutzer. Die Datei ersetzt diese Felder und setzt das Protokoll auf RDP. Die Sammlung bleibt erhalten. Der Name stammt aus dem Dateinamen oder ersatzweise aus der Adresse. Ohne Portangabe gilt 3389. Eine getrennt angegebene Domäne ergänzt den Benutzernamen zu `DOMÄNE\Benutzer`.
4. Bestätige die Prüfung und wähle **Speichern**. Mit **Abbrechen** verwirfst du den Entwurf. Die Verbindung startest du später selbst über **RDP verbinden**.

Die App übernimmt keine Passwörter, Befehle, Laufwerksfreigaben oder Zertifikatsvorgaben. Sie prüft keine Dateisignatur. Vergleiche das Ziel bei unbekannter Herkunft mit einer vertrauenswürdigen Angabe.

Dateien mit Gateway-Adresse, aktivem oder unklarem Gateway-Modus und Vorgaben zur Sitzungsvermittlung werden abgelehnt. Lege in diesem Fall das Ziel und das [RD-Gateway](README.md) manuell an und ordne das Gateway im RDP-Profil zu. Die Windows-Modi [0 und 4](https://learn.microsoft.com/en-us/windows/win32/termserv/imsrdpclienttransportsettings-gatewayusagemethod) deaktivieren das Gateway.
