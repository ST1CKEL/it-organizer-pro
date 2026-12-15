# Optionaler RDP-Zugang im Browser

Für direkte RDP-Verbindungen brauchst du diesen Dienst nicht. [Apache Guacamole](https://guacamole.apache.org/doc/1.6.0/gug/guacamole-docker.html) verwaltet eigene Benutzer und Verbindungen auf einem zentralen Linux-Rechner. Es gibt keinen automatischen Zugriff auf den IT-Organizer-Tresor.

## Einmalig einrichten

Auf einem frischen System mit Python 3, Docker und Docker Compose im Ordner `deploy/guacamole/` ausführen. Für Podman ersetze `prepare.py docker` durch `prepare.py podman` und `docker compose` durch `podman-compose`.

```bash
export ITOP_GUAC_DIR="$HOME/.config/itop-guacamole"
python3 prepare.py docker
docker compose up -d
docker compose ps
```

Das Skript erzeugt die [PostgreSQL-Tabellen](https://guacamole.apache.org/doc/1.6.0/gug/postgresql-auth.html) für den ersten Start und ersetzt die Standardanmeldung vor dem ersten Zugriff. Halte den Konfigurationsordner privat (Modus `0700`). Nur einzelne Dateien werden für die Container lesbar eingebunden.

1. Öffne [Guacamole auf dem Server](http://127.0.0.1:8088/guacamole/) und verwende die Zugangsdaten aus `$ITOP_GUAC_DIR/admin.txt`. Registriere deine [TOTP-App](https://guacamole.apache.org/doc/1.6.0/gug/totp-auth.html) per QR-Code. Ändere das Passwort und entferne anschließend `admin.txt`.
2. Lege unter **Einstellungen** für jede Person ein eigenes Konto an. Erstelle Gruppen und gib ihnen nur die benötigten Verbindungen frei. [Benutzer und Gruppen verwalten](https://guacamole.apache.org/doc/1.6.0/gug/administration.html)
3. Lege je Zielrechner eine Verbindung mit Protokoll **RDP** an. Der Rechner muss von `guacd` aus erreichbar sein. Verwende den zum Zertifikat passenden Hostnamen und persönliche Windows-Zugänge. Lass die Zertifikatsprüfung aktiv.

## Betrieb

Nur der Webdienst lauscht auf dem Host, ausschließlich auf `127.0.0.1:8088`. PostgreSQL und `guacd` haben keine veröffentlichten Ports. Für weitere Arbeitsplätze richte auf dem Server einen [HTTPS-Reverse-Proxy mit WebSocket-Unterstützung](https://guacamole.apache.org/doc/1.6.0/gug/reverse-proxy.html) im internen Netz oder VPN ein. Begrenze ausgehende RDP-Verbindungen auf die vorgesehenen Ziele.

Für spätere Starts setze `ITOP_GUAC_DIR` wie oben und verwende nur `docker compose up -d`. Mit `docker compose down` stoppst du den Dienst. Das Volume `pgdata` enthält Benutzer, TOTP-Daten und Verbindungen. Sichere die Datenbank und den privaten Konfigurationsordner verschlüsselt. Die Option `down -v` löscht das Volume.
