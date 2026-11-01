# Windows-Entwicklungsvorschau: Fluent und gemeinsame Bestände

1. November 2026 · Windows x64

Diese Ausgabe ergänzt das eigene Serverregister-Icon in Fenster und EXE sowie die App-Info mit originalem Herausgeberlogo. Der beiliegende Bericht trennt die aktuellen Darstellungs-/Tastatur-/Produktionsprüfungen von der früheren weitergehenden Funktionsabnahme.

Archiv vollständig entpacken. Im Ordner `windows-x64/IT-Organizer-Pro` die Datei `IT-Organizer-Pro.exe` starten. Die .NET-Laufzeit und die benötigte C-Laufzeit der Rust-Programme sind enthalten. Die Oberfläche benötigt einen Grafiktreiber mit OpenGL 2.0 oder neuer. Das Paket ist nicht mit einer Windows-Herausgebersignatur versehen.

Enthalten sind die Fluent-orientierte Oberfläche, Befehlsübersicht, SSH-Terminal, direkte oder getunnelte VNC-Verbindungen, verschlüsselte Zugänge/Schlüssel und gemeinsame Bestände mit Rollen, Einladungen und Konfliktvergleich. Große Unicode-Dokumente, begrenzte Konfliktvergleiche und Tastaturbedienung in kleinen Fenstern sind überarbeitet; dies ist eine Entwicklungsvorschau. Die Abnahmegrenzen stehen im Prüfbericht. macOS ist für diesen Stand noch nicht freigegeben.

Die Prüfung erfolgte tatsächlich in einer Windows-11-x64-VM. Für deren virtuellen Grafikadapter wurde ein separater Mesa-Softwaretreiber verwendet; er gehört nicht zum Download. Das ersetzt keine Hardware-GPU-Abnahme. Shell, vim und htop laufen auf der isolierten Linux-SSH-Gegenstelle; VNC verwendet authentisierte RFB-Testgegenstellen.

Der lokale Bestand benötigt keinen Teamdienst. Gemeinsame Bestände brauchen einen selbst gehosteten, vertrauenswürdigen Dienst. Auf der Downloadseite steht dafür ein optionales Linux-Paket; es wird kein öffentlicher Dienst bereitgestellt oder automatisch gestartet. Alle Mitglieder erhalten den gesamten geteilten Tresor einschließlich Passwörtern und privaten SSH-Schlüsseln. Die Rolle Lesen verhindert Änderungen; Entzug kann bereits empfangene Daten nicht zurückrufen.

Vor dem Wechsel eine verschlüsselte Komplettsicherung erstellen und die bisherige App schließen. Die App liest bestehende native Bestände und erstellt vor dem erweiterten Speicherformat eine verschlüsselte Rückfallkopie. Sicherungen gemeinsamer Bestände enthalten Daten und Zuordnungen, aber keine Teamidentitäten oder Zugriffstoken; Wiederherstellen erzeugt einen lokalen Bestand. Der stabile Update-Feed bleibt unverändert. Das Programm startet ohne Beispieldaten.

## English

This build adds the product icon to the window and executable and the original publisher logo to App-Info. Fresh visual, keyboard and production checks are documented separately from previous broader functional acceptance.

Extract the full archive. Run `windows-x64/IT-Organizer-Pro/IT-Organizer-Pro.exe`. .NET and the Rust programs' C runtime are bundled. Requires OpenGL 2.0 or newer; no Windows publisher signature. This development preview includes Fluent-inspired UI, SSH, direct/tunneled VNC, encrypted credentials and shared workspaces. Full acceptance remains incomplete; macOS is not released for this build.

Actually tested in a Windows 11 x64 VM using a separate software graphics fixture, which is not included in the package. SSH runs real Linux shell/vim/htop processes; VNC uses authenticated RFB test endpoints. Shared workspaces require a separately operated trusted service; an optional Linux service package is offered on the website. No public service is provided. Every member can decrypt all shared secrets and private keys. Revocation cannot recall previously received data. Create an encrypted complete backup and close the old app before switching versions.

Download: https://stickelbroeck.com/#it-organizer-pro
