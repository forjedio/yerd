### yerd CLI output (keys: cli-*).

cli-language-current = Sprache: { $name } ({ $code })
cli-language-set = Sprache auf { $name } ({ $code }) gesetzt.

cli-prompt-hint-default-yes = J/n
cli-prompt-hint-default-no = j/N

## Client errors (error.rs)

cli-error-daemon-not-running = Daemon läuft nicht: starte `yerdd` ({ $cause })
cli-error-ipc = IPC: { $cause }
cli-error-platform = Plattform: { $cause }
cli-error-fingerprint = ungültiger CA-Fingerabdruck: 64 hexadezimale Kleinbuchstaben-Zeichen erwartet

## Top-level dispatch (lib.rs, main.rs)

cli-main-runtime-failed = Tokio-Runtime kann nicht erstellt werden: { $cause }
cli-lib-unix-only = { $command } ist nur unter macOS und Linux verfügbar
cli-lib-service-saved = gespeichert - zum Übernehmen neu starten: yerd service restart { $service }
cli-lib-update-channel-preview = zeige den Kanal { $channel }; deine gespeicherte Einstellung bleibt unverändert - füge --yes hinzu, um zu wechseln
cli-lib-unexpected-response = unerwartete Antwort: { $response }
cli-lib-unexpected-status-response = unerwartete Antwort auf Status: { $response }
cli-lib-unexpected-daemon-response = unerwartete Antwort vom Daemon
cli-lib-restart-timeout = Zeitüberschreitung beim Warten auf den Neustart des Daemons
cli-lib-lan-enable-restart-unconfirmed = Die LAN-Aktivierung wurde gespeichert, aber der Neustart des Daemons konnte nicht bestätigt werden: { $cause }
cli-lib-lan-disable-restart-unconfirmed = Die LAN-Deaktivierung wurde gespeichert, aber der Neustart des Daemons konnte nicht bestätigt werden: { $cause }
cli-lib-lan-restart-manually = starte ihn manuell neu, damit die Änderung wirksam wird.
cli-lib-lan-enabled = LAN-Freigabe aktiviert und Daemon neu gestartet.
cli-lib-lan-next-macos = Als Nächstes: Installiere die LAN-Weiterleitung (einmalig, braucht Root):
cli-lib-lan-next-macos-ports = (dafür ist auch `sudo yerd elevate ports` nötig - führe das zuerst aus, falls noch nicht geschehen).
cli-lib-lan-next-linux =
    Stelle sicher, dass `sudo yerd elevate ports` ausgeführt wurde, damit 80/443 gebunden werden, und öffne
    80/443/1053 für dein LAN in der Firewall des Hosts (siehe `yerd lan status`).
cli-lib-lan-provision = Richte dann ein Gerät ein mit:  yerd remote-setup
cli-lib-lan-check = Prüfe die Freigabe jederzeit mit:  yerd lan status
cli-lib-lan-disabled = LAN-Freigabe deaktiviert und Daemon neu gestartet (die Listener sind wieder auf Loopback).
cli-lib-lan-forwarder-remove = Der LAN-Port-Forwarder von macOS ist ein separater privilegierter Zustand - entferne ihn mit:
cli-lib-lan-forwarder-residual = Bis dahin meldet `yerd lan status` ihn als Überrest.
cli-lib-lan-status-off = LAN-Freigabe: AUS (Sites werden nur auf Loopback ausgeliefert).
cli-lib-lan-status-enable-hint = Aktiviere sie mit:  yerd lan enable
cli-lib-lan-status-residual-note = Hinweis: Falls du früher `sudo yerd elevate lan` ausgeführt hast, entferne den übrig gebliebenen LAN-Forwarder mit `sudo yerd unelevate lan`.
cli-lib-lan-status-on = LAN-Freigabe: AN (konfiguriert).
cli-lib-lan-status-address = {"  "}LAN-Adresse:      { $ip }
cli-lib-lan-status-address-unknown = {"  "}LAN-Adresse:      <Erkennung fehlgeschlagen - Antworten fallen auf Loopback zurück>
cli-lib-lan-status-bootstrap-listening = {"  "}Bootstrap:        lauscht (führe `yerd remote-setup` aus, um ein Gerät einzurichten)
cli-lib-lan-status-bootstrap-unbound = {"  "}Bootstrap:        NICHT gebunden (Port belegt? prüfe `lan_setup_port`)
cli-lib-lan-status-macos-redirect = {"  "}Weiterleitung:    führe `sudo yerd elevate lan` (und `elevate ports`) aus, falls 80/443 aus dem LAN noch nicht erreichbar sind.
cli-lib-lan-status-linux-firewall = {"  "}Linux:            stelle sicher, dass `sudo yerd elevate ports` angewendet ist und die Firewall des Hosts aus deinem LAN die TCP-Ports 80/443, Port 1053 (UDP und TCP), den Remote-Setup-Port (`lan_setup_port`, standardmäßig TCP 7073) und die Ports der geöffneten Sites (TCP 7400-7599) zulässt.

## Im lokalen Netzwerk geöffnete Sites (lan_cmd.rs)

cli-lan-open-url = { $site } ist im lokalen Netzwerk unter { $url } geöffnet
cli-lan-open-scan = Scanne das mit einem Handy im selben Netzwerk:
cli-lan-open-inactive = { $site } hat den LAN-Port { $port }, wird aber noch nicht bereitgestellt: Der LAN-Modus ist aus oder die LAN-Adresse dieses Rechners wurde nicht gefunden. Führe `yerd lan status` aus, um zu sehen, was davon zutrifft.
cli-lan-open-unbound = { $site } hat den LAN-Port { $port }, aber der Port konnte nicht geöffnet werden. Gib den Port frei und führe dann `yerd lan open { $site }` erneut aus.
cli-lan-closed = { $site } wird im lokalen Netzwerk nicht mehr bereitgestellt.
cli-lan-status-sites = {"  "}Offene Sites:
cli-lan-status-sites-none = {"  "}Offene Sites:     keine (öffne eine mit `yerd lan open <site>`)
cli-lan-status-site-idle = {"    "}{ $site }  Port { $port } (wird gerade nicht bereitgestellt)
cli-lan-warning-env-url = Achtung: { $key } in .env zeigt auf einen .{ $tld }-Host, daher laden Links oder Assets, die daraus erzeugt werden, auf dem Gerät nicht.
cli-lan-warning-vite = Hinweis: Die Site nutzt Vite, dessen Dev-Server auf diesem Rechner bleibt, daher erreicht Live-Reload das Gerät nicht. Beende den Dev-Server (`npm run dev`) und führe `npm run build` aus, um gebaute Assets bereitzustellen.
cli-lib-update-json-unsupported = --json wird mit `update --yes` (Anwenden) nicht unterstützt; nutze es für die reine Prüfung mit `yerd update`
cli-lib-update-channel-set = Update-Kanal auf { $channel } gesetzt
cli-lib-unexpected-setting-channel = unerwartete Antwort beim Setzen des Update-Kanals
cli-lib-unexpected-checking-updates = unerwartete Antwort bei der Suche nach Updates
cli-lib-unexpected-staging-update = unerwartete Antwort beim Vorbereiten des Updates
cli-lib-unexpected-starting-install = unerwartete Antwort beim Starten der Installation
cli-lib-unexpected-polling-install = unerwartete Antwort beim Abfragen der Installation
cli-lib-unexpected-starting-login = unerwartete Antwort beim Starten der Anmeldung
cli-lib-unexpected-polling-login = unerwartete Antwort beim Abfragen der Anmeldung
cli-lib-update-stable-unknown = unbekannt
cli-lib-update-prerelease-force = du nutzt die Vorabversion { $current } (neuer als die stabile { $stable }); ein automatisches Downgrade wird noch nicht unterstützt - installiere die stabile Version manuell neu
cli-lib-update-prerelease = Vorabversion { $current }, neuer als die stabile { $stable } - keine Änderung (nutze --force, um ein Downgrade zu erzwingen, sobald das unterstützt wird)
cli-lib-update-up-to-date = bereits aktuell ({ $current })
cli-lib-update-unverified = Update-Informationen konnten nicht überprüft werden: Die Daten des Update-Servers passten nicht zu ihrer Signatur. Versuche es in ein paar Minuten erneut.
cli-lib-update-the-update = das Update
cli-lib-update-downloading = { $target } wird heruntergeladen und geprüft…
cli-lib-update-applier-failed = Installationsaufgabe fehlgeschlagen: { $cause }
cli-lib-install-cancelled = Installation abgebrochen
cli-tinker-no-site-here = das aktuelle Verzeichnis liegt in keiner Yerd-Site; gib die Site an, z. B. `yerd tinker my-app -e 'User::count()'`
cli-tinker-read-stdin-failed = der Code konnte nicht von stdin gelesen werden: { $error }
cli-tinker-cancelling = Ausführung wird abgebrochen (erneut Strg-C drücken, um nicht länger zu warten)
cli-tinker-cancelled = Ausführung abgebrochen
cli-tinker-unexpected = unerwartete Antwort vom Daemon
cli-open-unknown-site = keine Site namens '{ $site }'; führe `yerd sites` aus, um die registrierten Sites zu sehen
cli-open-no-site-here = das aktuelle Verzeichnis liegt in keiner Yerd-Site; gib die Site an, z. B. `yerd edit my-app`
cli-open-opened = { $site } in { $app } geöffnet
cli-open-opened-system-editor = { $site } mit der Standard-App des Systems geöffnet
cli-open-opened-system-terminal = { $site } im Standard-Terminal geöffnet
cli-open-system-default = die Standard-App des Systems
cli-open-fell-back = { $missing } ist nicht installiert, daher wurde stattdessen { $app } verwendet; wähle in den Einstellungen eine andere App
cli-open-unexpected = unerwartete Antwort vom Daemon
cli-lib-login-cancelled = Anmeldung abgebrochen
cli-lib-backup-unreadable = Sicherungsdatei { $path } kann nicht gelesen werden: { $cause }
cli-lib-backup-not-file = Sicherungsdatei { $path } kann nicht gelesen werden: keine Datei
cli-lib-db-restore-needs-yes = Ersetzen der Datenbank ohne Bestätigung verweigert; führe den Befehl mit --yes erneut aus, um ohne Rückfrage fortzufahren
cli-lib-db-restore-confirm = Datenbank { $name } ersetzen? Falls sie existiert, wird ihr aktueller Stand zuerst als Snapshot gespeichert, dann wird sie vor der Wiederherstellung gelöscht und neu angelegt. Gib 'ja' ein, um zu bestätigen:
cli-lib-db-restore-confirm-no-snapshot = Datenbank { $name } ersetzen? Sie wird vor der Wiederherstellung gelöscht und neu angelegt, und es wird kein Snapshot ihres aktuellen Stands gespeichert. Gib 'ja' ein, um zu bestätigen:
cli-lib-db-drop-needs-yes = Löschen der Datenbank ohne Bestätigung verweigert; führe den Befehl mit --yes erneut aus, um ohne Rückfrage fortzufahren
cli-lib-db-drop-confirm = Datenbank { $name } löschen? Das kann nicht rückgängig gemacht werden. Gib 'ja' ein, um zu bestätigen:
cli-lib-db-snapshot-delete-needs-yes = Löschen des Snapshots ohne Bestätigung verweigert; führe den Befehl mit --yes erneut aus, um ohne Rückfrage fortzufahren
cli-lib-db-snapshot-delete-confirm = Snapshot { $id } der Datenbank { $name } löschen? Das kann nicht rückgängig gemacht werden. Gib 'ja' ein, um zu bestätigen:
cli-lib-s3-drop-bucket-needs-yes = Löschen des Buckets ohne Bestätigung verweigert; führe den Befehl mit --yes erneut aus, um ohne Rückfrage fortzufahren
cli-lib-s3-drop-bucket-confirm = Bucket { $name } mit allen darin enthaltenen Objekten löschen? Das kann nicht rückgängig gemacht werden. Gib 'ja' ein, um zu bestätigen:
cli-lib-db-snapshot-keep-saved = gespeichert - ab dem nächsten Snapshot werden pro Datenbank { $count } unbenannte Snapshots aufbewahrt
cli-lib-path-unresolvable = { $path } kann nicht aufgelöst werden: { $cause }
cli-lib-cwd-unresolvable = aktuelles Verzeichnis kann nicht aufgelöst werden: { $cause }
cli-lib-creating-app = Erstelle { $name } in { $path }
cli-lib-link-no-name = aus '{ $path }' lässt sich kein Site-Name ableiten; führe `yerd link <name> { $path }` aus, um ihn ausdrücklich festzulegen
cli-lib-doctor-daemon-down-title = Daemon läuft nicht
cli-lib-doctor-daemon-down-detail = Der yerd-Daemon ist über seinen IPC-Socket nicht erreichbar.
cli-lib-doctor-daemon-down-remedy = starte den Daemon: yerdd
cli-lib-php-path-hint = → stelle sicher, dass { $path } für den Befehl `php` in deinem PATH ist
cli-lib-php-path-provides = {"  "}(stellt auch `php<ver>` und `phpcover`/`php<ver>cover` für pcov-Coverage bereit)
cli-lib-php-path-shadowed = {"  "}Hinweis: `php` verweist derzeit auf { $existing } - setze { $path } im PATH weiter nach vorn, um das zu überschreiben

## Site scoping and secrets (site_scope.rs, secret.rs)

cli-scope-daemon-unavailable = der yerd-Daemon ist nicht erreichbar, um eine Site-spezifische PHP-Version zu prüfen - die globale Standardversion wird verwendet
cli-secret-stdin-unreadable = das Token konnte nicht von stdin gelesen werden: { $cause }
cli-secret-missing = kein Token angegeben - übergib es als Argument oder über stdin
