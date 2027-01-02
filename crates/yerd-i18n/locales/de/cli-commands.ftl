### yerd CLI daemon, init and processes commands (keys: cli-commands-*).

## yerd daemon

cli-commands-daemon-unsupported-os = `yerd daemon` wird nur unter macOS und Linux unterstützt
cli-commands-daemon-install-unsupported-os = `yerd daemon install` wird nur unter macOS und Linux unterstützt
cli-commands-daemon-start-unsupported-os = `yerd daemon start` wird nur unter macOS und Linux unterstützt
cli-commands-daemon-package-install = dieses yerd gehört zur Desktop-App, die den Daemon selbst verwaltet; `yerd daemon install` ist für Headless-Installationen gedacht
cli-commands-daemon-linux-install-as-root = führe `yerd daemon install` als dein eigener Benutzer aus, nicht mit sudo: es registriert einen systemd-Benutzerdienst
cli-commands-daemon-systemd-unsafe-path = { $path } enthält Leerzeichen oder eines der Zeichen % $ " ' \, die systemds ExecStart= umschreiben würde; installiere in einen einfachen Pfad neu (setze YERD_INSTALL_DIR für das Installationsskript) und versuche es erneut
cli-commands-daemon-linux-desktop-installed = die Desktop-App ist installiert ({ $path }) und verwaltet den Daemon; deinstalliere zuerst eine der beiden Installationen
cli-commands-daemon-unit-other-install = { $unit } führt bereits { $exec } aus, aus einer anderen Yerd-Installation (der Desktop-App?); deinstalliere diese Installation zuerst
cli-commands-daemon-unit-foreign = { $unit } existiert, wurde aber nicht von Yerd geschrieben; entferne es und versuche es erneut
cli-commands-daemon-no-user-manager = für diesen Benutzer ist kein systemd --user-Manager erreichbar, daher kann der Daemon nicht registriert werden; melde dich in einer vollständigen Sitzung an (oder aktiviere Linger) und versuche es erneut. Der laufende Daemon wurde nicht angetastet
cli-commands-daemon-unit-not-writable = { $error }; der laufende Daemon wurde nicht angetastet
cli-commands-daemon-install-needs-root =
    den Daemon für den Start beim Booten zu registrieren, erfordert root. Führe aus:
    {"  "}sudo { $yerd } daemon install
cli-commands-daemon-install-needs-sudo-uid = führe `yerd daemon install` über sudo aus dem Konto aus, unter dem der Daemon laufen soll
cli-commands-daemon-macos-desktop-installed = die Desktop-App ist installiert (Yerd.app in /Applications oder ~/Applications) und verwaltet den Daemon; deinstalliere zuerst eine der beiden Installationen
cli-commands-daemon-macos-desktop-agent = der Daemon der Desktop-App ist für diesen Benutzer bei launchd registriert; deinstalliere zuerst die Desktop-App
cli-commands-daemon-job-other-account = der Daemon-Job ist für ein anderes Konto registriert ({ $user }, führt { $yerdd } aus); deinstalliere diese Installation zuerst
cli-commands-daemon-hand-started-running = ein von dir manuell gestarteter Daemon läuft; führe zuerst `yerd daemon stop` aus (als du selbst, ohne sudo)
cli-commands-daemon-job-other-install = der registrierte Daemon-Job führt { $yerdd } als { $user } aus, nicht diese Installation; starte ihn mit dem yerd jener Installation oder registriere neu mit `sudo <this yerd> daemon install`
cli-commands-daemon-job-unreadable = die plist des registrierten Daemon-Jobs lässt sich nicht als von Yerd geschrieben lesen; registriere neu mit `sudo <this yerd> daemon install`
cli-commands-daemon-job-not-registered = es ist kein Headless-Daemon-Job registriert; führe zuerst `sudo { $yerd } daemon install` aus
cli-commands-daemon-start-needs-sudo-uid = führe `yerd daemon start` über sudo aus dem Konto aus, unter dem der Daemon läuft
cli-commands-daemon-run-as-user = führe `yerd daemon { $verb }` als du selbst aus, ohne sudo: der Daemon läuft unter deinem Benutzer
cli-commands-daemon-start-needs-root =
    der Daemon ist ein launchd-Systemjob, daher erfordert sein Start root. Führe aus:
    {"  "}sudo { $yerd } daemon start
cli-commands-daemon-linger-hint =
    Linger ist deaktiviert, daher läuft der Daemon nur, solange du angemeldet bist. Um ihn beim Booten ohne Anmeldung zu starten, führe aus:
    {"  "}sudo loginctl enable-linger { $user }
cli-commands-daemon-stopped = Daemon gestoppt
cli-commands-daemon-still-running = der Daemon läuft nach der Stopp-Anfrage noch
cli-commands-daemon-no-unit-dir = das systemd-Verzeichnis für Benutzer-Units lässt sich nicht ermitteln ($HOME ist nicht gesetzt)
cli-commands-daemon-cannot-read = { $path } kann nicht gelesen werden: { $error }
cli-commands-daemon-yerdd-missing = { $path } fehlt; installiere mit dem Installationsskript neu
cli-commands-daemon-old-did-not-exit = der alte Daemon wurde nicht beendet; stoppe ihn und versuche es erneut
cli-commands-daemon-register-failed = Registrieren des Daemons fehlgeschlagen: { $error }
cli-commands-daemon-register-failed-not-restarted = Registrieren des Daemons fehlgeschlagen: { $error }; der Daemon konnte nicht wieder gestartet werden: { $restart }
cli-commands-daemon-system-unit-other-yerdd = { $unit } führt { $exec } aus, nicht das { $yerdd } dieser Installation, daher aktualisiert `yerd update` hier den laufenden Daemon nicht
cli-commands-daemon-registered-systemd = systemd-Benutzerdienst `yerd` ({ $unit }) registriert, führt { $yerdd } aus
cli-commands-daemon-running = der Daemon läuft
cli-commands-daemon-linger-on = Linger ist aktiviert, daher startet er beim Booten ohne Anmeldung
cli-commands-daemon-start-failed = Starten des Daemons fehlgeschlagen: { $error }
cli-commands-daemon-started = Daemon gestartet
cli-commands-daemon-registered-launchd = launchd-Systemjob { $label } ({ $plist }) registriert; der Daemon läuft als { $user } und startet beim Booten
cli-commands-daemon-already-running = der Daemon läuft bereits
cli-commands-daemon-no-parent-dir = { $path } hat kein übergeordnetes Verzeichnis
cli-commands-daemon-cannot-create = { $path } kann nicht erstellt werden: { $error }
cli-commands-daemon-cannot-write = { $path } kann nicht geschrieben werden: { $error }
cli-commands-daemon-cannot-write-to = in { $path } kann nicht geschrieben werden: { $error }
cli-commands-daemon-helper-failed = yerd-helper konnte den Daemon-Job nicht registrieren (Exit-Code { $code })
cli-commands-daemon-helper-signalled = yerd-helper wurde durch ein Signal beendet

## yerd init

cli-commands-init-answer-yes-or-no = bitte antworte mit j oder n
cli-commands-init-no-cwd = das aktuelle Verzeichnis lässt sich nicht ermitteln: { $error }
cli-commands-init-aborted = abgebrochen ({ $error })
cli-commands-init-applying = { $file } wird angewendet
cli-commands-init-no-file = hier gibt es keine { $file } - führe `yerd init` in einem Terminal aus, um eine zu erstellen
cli-commands-init-nothing-written = Nichts geschrieben.
cli-commands-init-exported = Einstellungen von { $site } nach { $file } exportiert
cli-commands-init-export-no-site = keine Site liefert diesen Ordner aus, es gibt also nichts zu exportieren - führe hier zuerst `yerd link` oder `yerd init` aus
cli-commands-init-unexpected-reading = unerwartete Antwort beim Lesen von { $file }
cli-commands-init-processes-intro =
    { $count ->
        [one] { $file } definiert { $count } Befehl, den Yerd für diese Site unter deinem Benutzer ausführt:
       *[other] { $file } definiert { $count } Befehle, die Yerd für diese Site unter deinem Benutzer ausführt:
    }
cli-commands-init-site-root = dem Site-Stammverzeichnis
cli-commands-init-process-line = { $name } ({ $kind }, { $mode }, in { $cwd })
cli-commands-init-allow-processes = Diese Befehle für diese Site ausführen lassen?
cli-commands-init-node-pin-note = { $file } legt Node { $selector } fest; das hat Vorrang vor einer hier gesetzten Node-Version.
cli-commands-init-ask-site-name = Site-Name
cli-commands-init-invalid-site-name = { $name } ist kein gültiger Site-Name
cli-commands-init-ask-php = PHP-Version
cli-commands-init-ask-https = Über HTTPS ausliefern?
cli-commands-init-ask-node = Node-Version (leer = nicht verwaltet, `{ $clear }` entfernt sie)
cli-commands-init-ask-services = Dienste (kommagetrennte Liste von engine[@version], z. B. mysql@8.4, redis)
cli-commands-init-ask-domains = Zusätzliche Domains ohne TLD (kommagetrennte Liste, z. B. admin.acme, *.acme)
cli-commands-init-ask-extensions = Benötigte PHP-Erweiterungen (kommagetrennte Liste, z. B. redis, imagick)
cli-commands-init-confirm-write = { $file } schreiben und anwenden?
cli-commands-init-domain-has-tld = { $domain } endet bereits auf .{ $tld }; gib es ohne TLD ein
cli-commands-init-service-listed-twice = { $engine } ist doppelt aufgeführt
cli-commands-init-unexpected-starting = unerwartete Antwort beim Starten des { $what }-Jobs
cli-commands-init-unexpected-polling = unerwartete Antwort beim Abfragen des { $what }-Jobs
cli-commands-init-job-cancelled = { $what }-Job abgebrochen
cli-commands-init-cancelling = { $what }-Job wird abgebrochen (erneut Strg-C, um nicht mehr zu warten)
cli-commands-init-cancel-failed = { $what }-Job konnte nicht abgebrochen werden: { $problem }
cli-commands-init-unexpected-response = unerwartete Antwort

## yerd processes

cli-commands-processes-must-be-positive = muss größer als null sein
cli-commands-processes-not-a-count = { $value } ist keine ganze Zahl und nicht `default`
cli-commands-processes-not-a-switch = { $value } ist nicht on, off oder default
cli-commands-processes-not-a-readiness = { $value } ist nicht tcp:<port>, file:<path>, delay:<secs> oder default
cli-commands-processes-tcp-port-zero = der TCP-Port muss größer als null sein
cli-commands-processes-not-a-tcp-port = { $value } ist kein TCP-Port
cli-commands-processes-file-needs-path = file: braucht einen Pfad
cli-commands-processes-delay-zero = delay muss größer als null sein
cli-commands-processes-not-seconds = { $value } ist keine Anzahl von Sekunden
cli-commands-processes-not-a-signal = { $value } ist nicht term, int oder quit
cli-commands-processes-not-a-field = { $value } ist keiner von: { $fields }
cli-commands-processes-nothing-to-change = nichts zu ändern: gib mindestens eine Option an (siehe yerd processes edit --help)
cli-commands-processes-invalid-name = ungültiger Prozessname { $name }: { $error }
cli-commands-processes-invalid-process = ungültiger Prozess: { $error }
cli-commands-processes-no-such-process = die Site { $site } hat keinen Prozess namens { $name }
cli-commands-processes-none-for-site = keine Prozesse für { $site } konfiguriert
cli-commands-processes-none = keine Prozesse konfiguriert
cli-commands-processes-origin-site = Site
cli-commands-processes-origin-default = Standard
cli-commands-processes-on = an
cli-commands-processes-off = aus
cli-commands-processes-site-header = { $site }: { $phase }, Leerlauf-Timeout { $minutes } min ({ $idle_origin }), Aufwecken per Tunnel/LAN { $wake } ({ $wake_origin })
cli-commands-processes-error = Fehler: { $error }
cli-commands-processes-none-defined = keine Prozesse definiert
cli-commands-processes-col-name = NAME
cli-commands-processes-col-kind = ART
cli-commands-processes-col-mode = MODUS
cli-commands-processes-col-state = STATUS
cli-commands-processes-col-pid = PID
cli-commands-processes-col-command = BEFEHL
cli-commands-processes-detail-ready = bereit: { $ready }
cli-commands-processes-detail-cwd = Verzeichnis: { $cwd }
cli-commands-processes-detail-stop = Stopp: { $signal }, nach { $secs } s dann kill
cli-commands-processes-detail-restarts = Neustarts: { $count }
cli-commands-processes-detail-exit-code = Exit-Code: { $code }
cli-commands-processes-phase-cold = kalt
cli-commands-processes-phase-warming-up = wird vorbereitet
cli-commands-processes-phase-ready = bereit
cli-commands-processes-phase-failed = fehlgeschlagen
cli-commands-processes-phase-stopping = wird gestoppt
cli-commands-processes-state-stopped = gestoppt
cli-commands-processes-state-starting = startet
cli-commands-processes-state-running = läuft
cli-commands-processes-state-exited = beendet
cli-commands-processes-state-failed = fehlgeschlagen
cli-commands-processes-state-stopping = wird gestoppt
cli-commands-processes-defaults-title = Standardwerte für Site-Prozesse:
cli-commands-processes-built-in = (integriert)
cli-commands-processes-built-in-was = (integriert: { $value })
cli-commands-processes-no-log-output = keine Protokollausgabe
cli-commands-processes-starting = Prozesse für { $site } werden gestartet; warten, bis sie bereit sind ...
cli-commands-processes-restarting = { $name } für { $site } wird neu gestartet; warten, bis er bereit ist ...

cli-commands-adminer-open-failed = dein Browser konnte nicht geöffnet werden ({ $error }); öffne die URL oben innerhalb von 30 Sekunden selbst
cli-commands-adminer-domain-in-use = wird von { $owner } verwendet, deshalb wird Adminer dort nicht ausgeliefert; ändere sie mit `yerd adminer domain <domain>`
cli-commands-adminer-domain-set = Adminer ist jetzt unter { $domain } erreichbar
cli-commands-adminer-domain-saved = Domain gespeichert: Adminer ist unter { $domain } erreichbar, sobald es installiert ist

## Einstellungen aus anderen Tools importieren
cli-commands-link-import-hint = { $path } hat Einstellungen von { $tools }. Führe `yerd init` in diesem Ordner aus, um sie zu importieren.
cli-commands-park-import-hint = { $count } Projekte hier haben Einstellungen von { $tools }.
cli-commands-park-import-bulk = `yerd migrate { $tool }` importiert jede Site, die { $name } auf diesem Rechner kennt. Um nur ein Projekt zu importieren, führe `yerd init` in seinem Ordner aus.
cli-commands-park-import-each = Führe `yerd init` in jedem Projektordner aus, um ihn zu importieren.
cli-commands-init-no-file-detected = hier gibt es keine { $file }, aber dieser Ordner hat Einstellungen von { $tools } - führe `yerd init` in einem Terminal aus, um sie zu importieren, oder `yerd migrate <tool>`, um jede Site zu importieren, die ein Tool kennt
cli-commands-init-import-found = Dieser Ordner hat Einstellungen von { $tools }.
cli-commands-init-import-pick = Aus welchem Tool importieren?
cli-commands-init-import-pick-invalid = Gib eine Zahl von 1 bis { $count } ein.
cli-commands-init-import-preview = Sie würden so in { $file } geschrieben:
cli-commands-init-import-confirm = Diese Einstellungen importieren? (Nein startet den Assistenten)
cli-commands-migrate-unexpected = unerwartete Antwort auf die Anfrage nach dem Importplan
cli-commands-migrate-not-found = Keine { $tool }-Installation auf diesem Rechner gefunden.
cli-commands-migrate-unreadable = Eine { $tool }-Installation wurde auf diesem Rechner gefunden, konnte aber nicht gelesen werden:
cli-commands-migrate-parked-heading = Geparkte Ordner:
cli-commands-migrate-already-parked = bereits geparkt
cli-commands-migrate-sites-heading = Sites:
cli-commands-migrate-proxies-heading = Proxys:
cli-commands-migrate-notes-heading = Nicht importiert:
cli-commands-migrate-not-imported = nicht importiert:
cli-commands-migrate-action-link = wird verknüpft
cli-commands-migrate-action-already = bereits eine Yerd-Site
cli-commands-migrate-action-parked = aus seinem geparkten Ordner bereitgestellt
cli-commands-migrate-writes = schreibt { $file }
cli-commands-migrate-has-file = hat bereits eine { $file }, unverändert gelassen
cli-commands-migrate-applies-file = hat eine { $file }, sie wird angewendet
cli-commands-migrate-skipped = übersprungen: { $reason }
cli-commands-migrate-https = HTTPS
cli-commands-migrate-nothing = Nichts zu importieren.
cli-commands-migrate-confirm = { $sites } Site(s), { $parked } geparkte(n) Ordner und { $proxies } Proxy(s) importieren?
cli-commands-migrate-processes-intro = { $count } Site(s) deklarieren Prozesse. Yerd führt diese Befehle für dich aus:
cli-commands-migrate-allow-processes = Diese Befehle ausführen lassen?
cli-commands-migrate-declined = Es wurde nichts importiert.
cli-commands-migrate-dry-run = Probelauf: Es wurde nichts geändert. Führe `yerd migrate { $tool }` in einem Terminal aus, um zu bestätigen, oder hänge `--yes` an, um ohne Nachfrage zu importieren.
cli-commands-worktree-needs-value = { $flag } needs a value
cli-commands-worktree-no-site = the current directory is not inside a site; name one with `--site`
cli-commands-worktree-isolate-share = `share` does not isolate the database; use `yerd worktree db share`
cli-commands-worktree-ready = { $path } is ready.
cli-commands-worktree-none = No worktrees.
cli-commands-worktree-col-parent = PARENT
cli-commands-worktree-col-branch = BRANCH
cli-commands-worktree-col-database = DATABASE
cli-commands-worktree-col-path = PATH
cli-commands-worktree-kept = Kept database { $database } (branch { $branch }); add the branch again with `--db reuse` to use it.
cli-commands-worktree-removed = Removed the worktree. Its branch was kept.
cli-commands-worktree-database-kept = Kept the database { $database }.
cli-commands-worktree-database-dropped = Dropped the database { $database }.
cli-commands-worktree-ask-database = Use the kept database (reuse), start it over and lose its data (reset), or use the main site's (share)?
cli-commands-worktree-ask-remove = Remove { $path }? Any SQLite database file in the folder is deleted too.
cli-commands-worktree-ask-drop = Also drop the database { $database }?
cli-commands-worktree-ask-discard = Discard the uncommitted changes and remove it anyway?
