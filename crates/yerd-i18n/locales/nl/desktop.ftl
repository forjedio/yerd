### Desktop app tray, native menus and window titles (keys: desktop-*).

desktop-tray-open = Yerd openen
desktop-tray-update-yerd = Yerd bijwerken
desktop-tray-update-php = PHP bijwerken
desktop-tray-update-node = Node bijwerken
desktop-tray-daemon-running = ● Daemon actief
desktop-tray-daemon-stopped = ○ Daemon gestopt
desktop-tray-check-updates = Controleren op updates
desktop-tray-start-daemon = Daemon starten
desktop-tray-restart-daemon = Daemon herstarten
desktop-tray-stop-daemon = Daemon stoppen
desktop-tray-default-php = Standaard-PHP:
desktop-tray-new-laravel-site = Nieuwe Laravel-site…
desktop-tray-link-site = Site koppelen
desktop-tray-park-directory = Map parkeren
desktop-tray-jump-to-site = Naar site springen…
desktop-tray-mail = Mail
desktop-tray-mail-unread = Mail ({ $count })
desktop-tray-mail-unread-many = Mail (99+)
desktop-tray-dumps = Dumps
desktop-tray-sites = Sites
desktop-tray-services = Services
desktop-tray-about = Over
desktop-tray-quit = Yerd afsluiten
desktop-tray-starting = Starten…
desktop-tray-restarting = Herstarten…
desktop-tray-stopping = Stoppen…

desktop-menu-file = Archief
desktop-menu-edit = Wijzig
desktop-menu-view = Weergave
desktop-menu-window = Venster
desktop-menu-close = Sluiten
desktop-menu-minimize = Minimaliseren
desktop-menu-zoom = Zoomen
desktop-menu-about = Over { $app }
desktop-menu-services = Voorzieningen
desktop-menu-hide = Verberg { $app }
desktop-menu-hide-others = Verberg andere
desktop-menu-quit = Stop { $app }
desktop-menu-undo = Herstel
desktop-menu-redo = Opnieuw
desktop-menu-cut = Knip
desktop-menu-copy = Kopieer
desktop-menu-paste = Plak
desktop-menu-select-all = Selecteer alles
desktop-menu-fullscreen = Schakel schermvullende weergave in/uit

desktop-window-dumps = Yerd Dumps
desktop-window-mails = Mails

## Daemon start diagnostics hints (one actionable line each).

desktop-hint-pending-approval = Sta Yerd toe onder Systeeminstellingen → Inlogonderdelen; daarna maakt het vanzelf verbinding.
desktop-hint-translocated = Yerd draait vanaf een tijdelijke locatie. Verplaats Yerd.app naar je map Applications en probeer het opnieuw.
desktop-hint-yerdd-missing = De meegeleverde daemon (yerdd) is niet gevonden. Installeer Yerd opnieuw.
desktop-hint-dns-port = Een andere service bezet de DNS-poort. Wijzig `dns_port` in yerd.toml of stop de conflicterende resolver.
desktop-hint-already-running = Er draait al een andere Yerd-daemon.
desktop-hint-older-daemon = De daemon op de achtergrond draait een oudere versie van Yerd en kan de huidige configuratie niet lezen; mogelijk is de upgrade nog niet klaar. Registreer hem opnieuw (zet het inlogonderdeel van de daemon in Instellingen uit en weer aan) of verwijder oude kopieën van Yerd.app.
desktop-hint-detached-spawn = systemd --user is in deze sessie niet gevonden, dus de daemon is los gestart en draait niet bij het inloggen.
desktop-hint-start-error = Startfout: { $error }
