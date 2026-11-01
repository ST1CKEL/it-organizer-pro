# Öffentliche Fluent- und Team-Entwicklungsvorschau

1. November 2026 · Linux x64

Diese Ausgabe ergänzt ein eigenständiges blaues Serverregister-Icon und die App-Info mit dem originalen Stickelbroeck-Labs-Herausgeberlogo. Die dafür erneut geprüften Pakete und der Umfang der gezielten Prüfungen stehen im beiliegenden Prüfbericht; die frühere weitergehende Funktionsabnahme ist dort separat verlinkt.

Die native App enthält die Fluent-orientierte Oberfläche, persönliche Anzeigeeinstellungen, Befehlsübersicht, SSH-Terminal, direkte und getunnelte VNC-Verbindungen sowie den verschlüsselten Passwort-/Schlüsseltresor. Gemeinsame Bestände unterstützen Rollen, Einladungen und den ausdrücklichen Vergleich konkurrierender Änderungen. Große Unicode-Dokumente, begrenzte Konfliktvergleiche, Systemdarstellung und Tastaturbedienung in kleinen Fenstern sind überarbeitet. Die verbleibenden Abnahmegrenzen stehen im Prüfbericht. Linux- und Windows-Pakete werden getrennt angeboten. macOS ist für diesen Stand noch nicht freigegeben.

App-Archiv entpacken und `IT-Organizer-Pro` starten. Optional legt `install-launcher.sh` einen Menüeintrag an. Benötigt X11 oder Wayland, OpenGL 2.0 oder neuer und ein Desktop-Portal für Dateidialoge. Die .NET-Laufzeit ist enthalten. Vor dem Wechsel eine verschlüsselte Komplettsicherung erstellen und die bisherige App schließen. Die App startet ohne Beispieldaten; Website-Bilder zeigen künstliche Daten.

Der lokale Bestand benötigt keinen Dienst. Gemeinsame Bestände benötigen einen selbst gehosteten Teamdienst; das separat angebotene Linux-Paket enthält seine eigene Laufzeit und eine Einrichtungsanleitung. Es wird kein öffentlicher Teamdienst betrieben und kein Dienst automatisch gestartet. Alle Mitglieder erhalten den gesamten geteilten Tresor einschließlich Passwörtern und privater SSH-Schlüssel. Entzug kann bereits empfangene Daten nicht zurückrufen. Der Dienst wird für Mitgliedschaft und Berechtigungen als vertrauenswürdig vorausgesetzt.

Die neue App liest bisherige native Bestände. Vor der ersten Speicherung des erweiterten Tresorformats wird eine verschlüsselte Rückfallkopie angelegt. Vollständige Sicherungen gemeinsamer Bestände enthalten Daten und Zuordnungen, aber keine Teamidentitäten oder Zugriffstoken; Wiederherstellen erzeugt einen lokalen Bestand.

## English

This build adds a distinct blue server-register app icon and App-Info with the original Stickelbroeck Labs publisher logo. The included report separates fresh visual, keyboard and production checks from the previous broader functional acceptance.

Linux development preview from November 1, 2026. Includes Fluent-inspired native UI, SSH terminals, direct/tunneled VNC, encrypted credentials and shared workspaces with roles, invitations and conflict comparison. Includes improvements to large Unicode documents, bounded conflict comparison, system appearance and keyboard use in small windows. See the validation report for acceptance limits; Linux and Windows packages are offered separately; macOS is not released for this build.

Extract the app archive and launch `IT-Organizer-Pro`. The .NET runtime is bundled. Requires X11 or Wayland, OpenGL 2.0 or newer and a desktop portal for file dialogs. Create an encrypted complete backup and close the previous app before switching versions. Website images show synthetic data.

Local workspaces need no service. Shared workspaces require a separately operated, trusted team service; the optional Linux service download includes its runtime and setup guide. No public service is provided or started automatically. Every member can decrypt the entire shared vault, including passwords and private SSH keys. Revocation cannot recall previously received data. Complete backups preserve data and associations, exclude team access credentials, and restore as a local workspace.

Download: https://stickelbroeck.com/#it-organizer-pro
