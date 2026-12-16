### Desktop app tray, native menus and window titles (keys: desktop-*).

desktop-tray-open = Yerd öffnen
desktop-tray-update-yerd = Yerd aktualisieren
desktop-tray-update-php = PHP aktualisieren
desktop-tray-update-node = Node aktualisieren
desktop-tray-daemon-running = ● Daemon läuft
desktop-tray-daemon-stopped = ○ Daemon gestoppt
desktop-tray-check-updates = Nach Updates suchen
desktop-tray-start-daemon = Daemon starten
desktop-tray-restart-daemon = Daemon neu starten
desktop-tray-stop-daemon = Daemon stoppen
desktop-tray-default-php = Standard-PHP:
desktop-tray-new-laravel-site = Neue Laravel-Site…
desktop-tray-link-site = Ordner verknüpfen
desktop-tray-park-directory = Ordner parken
desktop-tray-jump-to-site = Zu Site springen…
desktop-tray-mail = E-Mails
desktop-tray-mail-unread = E-Mails ({ $count })
desktop-tray-mail-unread-many = E-Mails (99+)
desktop-tray-dumps = Dumps
desktop-tray-sites = Sites
desktop-tray-services = Dienste
desktop-tray-about = Über Yerd
desktop-tray-quit = Yerd beenden
desktop-tray-starting = Wird gestartet…
desktop-tray-restarting = Wird neu gestartet…
desktop-tray-stopping = Wird gestoppt…

desktop-menu-file = Ablage
desktop-menu-edit = Bearbeiten
desktop-menu-view = Darstellung
desktop-menu-window = Fenster
desktop-menu-close = Schließen
desktop-menu-minimize = Im Dock ablegen
desktop-menu-zoom = Zoomen
desktop-menu-about = Über { $app }
desktop-menu-services = Dienste
desktop-menu-hide = { $app } ausblenden
desktop-menu-hide-others = Andere ausblenden
desktop-menu-quit = { $app } beenden
desktop-menu-undo = Widerrufen
desktop-menu-redo = Wiederholen
desktop-menu-cut = Ausschneiden
desktop-menu-copy = Kopieren
desktop-menu-paste = Einsetzen
desktop-menu-select-all = Alles auswählen
desktop-menu-fullscreen = Vollbildmodus ein/aus

desktop-window-dumps = Yerd Dumps
desktop-window-mails = E-Mails

## Daemon start diagnostics hints (one actionable line each).

desktop-hint-pending-approval = Erlaube Yerd unter Systemeinstellungen → Anmeldeobjekte; danach verbindet es sich automatisch.
desktop-hint-translocated = Yerd läuft von einem temporären Ort aus. Verschiebe Yerd.app in deinen Programme-Ordner und versuche es dann erneut.
desktop-hint-yerdd-missing = Der mitgelieferte Daemon (yerdd) wurde nicht gefunden. Installiere Yerd neu.
desktop-hint-dns-port = Ein anderer Dienst belegt den DNS-Port. Ändere `dns_port` in yerd.toml oder stoppe den konkurrierenden Resolver.
desktop-hint-already-running = Ein anderer Yerd-Daemon läuft bereits.
desktop-hint-older-daemon = Der Hintergrund-Daemon läuft mit einer älteren Yerd-Version und kann die aktuelle Konfiguration nicht lesen; vielleicht ist das Upgrade noch nicht abgeschlossen. Registriere ihn neu (schalte das Anmeldeobjekt des Daemons in den Einstellungen aus und wieder ein) oder entferne alte Kopien von Yerd.app.
desktop-hint-detached-spawn = systemd --user wurde in dieser Sitzung nicht erkannt, daher wurde der Daemon losgelöst gestartet und startet nicht bei der Anmeldung.
desktop-hint-start-error = Startfehler: { $error }
