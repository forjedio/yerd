### yerd CLI response rendering in map.rs (keys: cli-map-*).

## Usage errors

cli-map-php-legacy-not-default = PHP { $version } ist eine Legacy-Version ohne Support und kann nicht globaler Standard sein (`yerd use`). Sie kann weiterhin einzelne Sites ausliefern (`yerd use <site> { $version }`) und über `php{ $version }` laufen.
cli-map-use-default-needs-site = `--default` hebt die festgelegte PHP-Version einer einzelnen Site auf: `yerd use <site> --default`. Um PHP { $version } als globalen Standard zu setzen, führe `yerd use { $version }` aus.
cli-map-php-legacy-needs-flag = PHP { $version } ist eine Legacy-Version ohne Support. Sie kann ungepatchte Sicherheitslücken enthalten, hat keine Code-Coverage (phpcover) und keine yerd-dumps und kann nicht als Standard gesetzt werden. Führe den Befehl mit `--legacy` erneut aus, um sie trotzdem zu installieren: `yerd install php { $version } --legacy`.
cli-map-tool-version-node-only = nur Node unterstützt eine Werkzeug-Versionsauswahl
cli-map-node-exact-version = erwartet wird eine exakte installierte Node-Version wie 22.12.0, erhalten: { $version }
cli-map-update-php-no-flags = --yes/--edge/--stable/--force gelten für `yerd update` (ohne Unterbefehl); `yerd update php` akzeptiert keine davon
cli-map-service-no-overrides = { $service } unterstützt keine Konfigurations-Overrides
cli-map-managed-by-yerd = { $key } wird von Yerd verwaltet: { $hint }
cli-map-proxy-edit-missing-url = Upstream-URL für Regel { $site }{ $prefix } fehlt: Verwendung ist yerd proxy edit <site> <prefix> <url>
cli-map-invalid-prefix = ungültiges Pfad-Präfix { $prefix }: muss mit '/' beginnen
cli-map-invalid-domain = ungültige Domain { $domain }: { $reason }
cli-map-domain-empty = darf nicht leer sein
cli-map-domain-needs-tld = muss eine vollständige Domain inklusive TLD sein
cli-map-domain-empty-label = enthält ein leeres Label
cli-map-domain-wildcard-leftmost = '*' ist nur als ganz linkes Label erlaubt
cli-map-domain-bad-chars = Labels dürfen nur [a-z0-9-] enthalten (oder ein führendes '*')
cli-map-token-required = Token erforderlich
cli-map-no-token-action = diese Tunnel-Aktion nimmt kein Token an
cli-map-invalid-php-version = ungültige PHP-Version { $input }: { $error }
cli-map-ext-path-utf8 = der Erweiterungspfad muss gültiges UTF-8 sein
cli-map-unknown-php-setting = unbekannte PHP-Einstellung { $setting }; unterstützt: { $supported }
cli-map-invalid-site-name = ungültiger Site-Name { $name }: { $error }
cli-map-invalid-target-name = ungültiger Site- oder Proxy-Name { $name }: { $error }

## Tunnels and secrets

cli-map-cleanup-unknown = ein Cloudflare-Quick-Link wurde eventuell gestartet und ist noch öffentlich - prüfe `yerd tunnel status` und stoppe ihn mit `yerd tunnel stop <site> --provider cloudflare`
cli-map-unsupported-provider = Der laufende Yerd-Daemon unterstützt das Teilen über { $provider } noch nicht - starte Yerd neu und versuche es erneut
cli-map-cleanup-failed = { $site } ist über seinen Cloudflare-Quick-Link eventuell noch öffentlich - stoppe ihn mit `yerd tunnel stop { $site } --provider cloudflare`
cli-map-prompt-ngrok-token = Füge deinen ngrok-Authtoken ein:{ " " }
cli-map-prompt-zrok-token = Füge dein zrok-Konto-Token ein:{ " " }

## Service notes

cli-map-meilisearch-note = Meilisearch-Indizes werden nicht zwischen Versionen übernommen; baue sie mit Laravel Scout neu auf (scout:sync-index-settings und scout:import). Die Daten der vorherigen Version bleiben bis zu uninstall --purge erhalten.
cli-map-release-line-note = { $name } { $new } nutzt ein eigenes Datenverzeichnis (leer, sofern du { $new } nicht schon einmal ausgeführt hast); deine Daten von { $old } bleiben in data-{ $old } und sind wieder da, wenn du zu { $old } zurückwechselst.
cli-map-service-updated = { $service } wurde auf den neuesten Patch seiner Release-Linie aktualisiert

## Shared words

cli-map-unknown = unbekannt
cli-map-yes = ja
cli-map-no = nein
cli-map-not-installed = nicht installiert
cli-map-default-tag = (Standard)
cli-map-default-suffix = { $value } (Standard)
cli-map-installed-suffix = { $value } (installiert)
cli-map-primary-suffix = { $domain } (primär)
cli-map-apex-shadowed-by = Apex verdeckt durch { $by }
cli-map-managed-by = (verwaltet von { $service })
cli-map-state-running = läuft
cli-map-state-stopped = gestoppt
cli-map-state-failed = fehlgeschlagen

## Table column headings

cli-map-col-name = NAME
cli-map-col-kind = TYP
cli-map-col-php = PHP
cli-map-col-secure = SICHER
cli-map-col-served = AUSGELIEFERT
cli-map-col-docroot = WEB-ROOT
cli-map-col-front-ctrl = FRONT-CTRL
cli-map-col-domain = DOMAIN
cli-map-col-wordpress = WORDPRESS
cli-map-col-id = ID
cli-map-col-from = VON
cli-map-col-subject = BETREFF
cli-map-col-service = DIENST
cli-map-col-state = ZUSTAND
cli-map-col-port = PORT
cli-map-col-version = VERSION
cli-map-col-enabled = AKTIVIERT
cli-map-col-installed = INSTALLIERT
cli-map-col-update = UPDATE
cli-map-col-available = VERFÜGBAR
cli-map-col-tool = WERKZEUG
cli-map-col-status = STATUS
cli-map-col-commands = BEFEHLE
cli-map-col-location = ORT
cli-map-col-site = SITE
cli-map-col-provider = ANBIETER
cli-map-col-url = URL
cli-map-col-binary = PROGRAMM
cli-map-col-settings = EINSTELLUNGEN
cli-map-col-exposed-site = FREIGEGEBENE SITE
cli-map-col-hostname = HOSTNAME
cli-map-col-created = ERSTELLT
cli-map-col-size = GRÖSSE

## Network

cli-map-network-mode = Modus: { $mode }
cli-map-network-manual = manuell: http { $http } / https { $https }
cli-map-network-same-as-http = wie http
cli-map-network-in-use = aktiv: http { $http } / https { $https } (aus { $source })
cli-map-network-direct = direkt
cli-map-network-bypass = Ausnahmen: { $list }
cli-map-network-in-use-direct = aktiv: direkt (kein Proxy)
cli-map-network-your-bypass = deine Ausnahmen: { $list }
cli-map-network-via = über { $via } ({ $source })
cli-map-network-request-failed = Anfrage fehlgeschlagen

## Sites and domains

cli-map-domains-no-site = keine Site namens { $name } (die Domains eines Proxys listet `yerd proxy list`)
cli-map-domains-none = Noch keine Sites.
cli-map-sites-none = keine Sites
cli-map-site-parked = geparkt
cli-map-site-linked = verknüpft
cli-map-site-direct = direkt
cli-map-parked-none = keine geparkten Ordner

## Self-update

cli-map-update-current = Aktuell:
cli-map-update-latest-stable = Neueste stabile:
cli-map-update-latest-edge = Neueste Edge:
cli-map-update-channel = Kanal:
cli-map-update-status = Status:
cli-map-update-source = Quelle:
cli-map-update-available = Update verfügbar: { $version }
cli-map-update-up-to-date-prerelease = aktuell (Vorabversion, neuer als die stabile)
cli-map-update-up-to-date = aktuell
cli-map-update-source-cached = zwischengespeichert (offline - zuletzt bekannte Werte)
cli-map-update-source-live = live
cli-map-update-source-unverified = zwischengespeichert (Update-Manifest hat die Signaturprüfung nicht bestanden - zuletzt bekannte Werte)

## Node

cli-map-node-none = keine Node-Versionen installiert
cli-map-node-installed = installierte Node-Versionen:

## Generic replies

cli-map-no-log-output = keine Protokollausgabe
cli-map-no-overrides = keine Overrides
cli-map-no-databases = keine Datenbanken
cli-map-no-snapshots = keine Snapshots
cli-map-snapshot-keep = pro Datenbank werden die { $count } neuesten unbenannten Snapshots aufbewahrt; benannte Snapshots werden nie entfernt
cli-map-db-job-snapshot = Snapshot
cli-map-db-job-restore = Wiederherstellung
cli-map-db-job-import = Import
cli-map-no-buckets = keine Buckets
cli-map-bucket-stats = { $objects } Objekte, { $size } ({ $bytes } Bytes)
cli-map-bucket-dropped = Bucket gelöscht - { $objects } Objekte entfernt
cli-map-s3-endpoint = Endpunkt: { $endpoint }
cli-map-s3-access-key = Access Key: { $key }
cli-map-s3-secret-key = Secret Key: { $key }
cli-map-s3-secret-hidden = (verborgen - übergib --show-secret)
cli-map-unexpected-response = unerwartete Antwort vom Daemon

## PHP and Xdebug

cli-map-php-none-installed = keine PHP-Versionen installiert (Standard: { $default }) - `yerd install php { $default }`
cli-map-xdebug-on-modes = an   Modi: { $modes }  Start: { $start }
cli-map-xdebug-on-not-loaded = an (auf dieser Plattform nicht verfügbar, nicht geladen)
cli-map-xdebug-off = aus
cli-map-xdebug-not-available = nicht verfügbar
cli-map-xdebug-ide-port = Deine IDE sollte standardmäßig auf Port { $port } lauschen (passe sie an ein eventuelles `xdebug.client_port`-Override an).
cli-map-php-update-available = Update verfügbar: { $installed } → { $latest }
cli-map-php-settings = Einstellungen:
cli-map-php-overrides = (überschreibt { $value })
cli-map-php-overrides-default = (überschreibt Standard { $default })
cli-map-php-default = PHP-Standard
cli-map-php-global = global { $value }
cli-map-php-none-available = keine installierbaren PHP-Versionen für diese Plattform gefunden
cli-map-php-legacy-heading = Legacy (ohne Support - keine Coverage, keine Dumps, nicht als Standard möglich):
cli-map-php-ext-none = keine eigenen PHP-Erweiterungen registriert
cli-map-php-ext-missing = (fehlt!)

## Proxies, headers and routes

cli-map-proxies-none = keine Proxys konfiguriert
cli-map-proxies-whole-host = Host-Proxys:
cli-map-proxies-domains = Domains: { $list }
cli-map-proxies-path-rules = Pfadregeln:
cli-map-headers-none-for = keine Antwort-Header für { $site } konfiguriert
cli-map-headers-none = keine Antwort-Header konfiguriert
cli-map-headers-title = Antwort-Header:
cli-map-routes-none-for = keine Routing-Regeln für { $site } konfiguriert
cli-map-routes-none = keine Routing-Regeln konfiguriert
cli-map-routes-title = Routing-Regeln:

## Laravel Rust and Go

cli-map-laravel-rust-app-on = { $site }: Laravel-Rust-App auf 127.0.0.1:{ $port }
cli-map-laravel-go-app-on = { $site }: Laravel-Go-App auf 127.0.0.1:{ $port }
cli-map-laravel-go-problem = Go braucht Aufmerksamkeit: { $problem }
cli-map-app-managed = Yerd führt `npm run dev` bei der ersten Anfrage aus (Prozess { $process }), nach einem einmaligen `npm install`, falls node_modules fehlt. Oder führe es selbst aus: { $command }
cli-map-app-unmanaged-start = Yerd führt es nicht aus. Starte es im Site-Ordner mit:
cli-map-app-unmanaged-let = oder lass Yerd es ausführen: { $command }
cli-map-laravel-rust-trust-proxies = src/app.rs enthält keinen trust_proxies-Aufruf, daher vertraut die App Yerds X-Forwarded-*-Headern (HTTPS und Host) nicht. Füge hinzu:
cli-map-laravel-go-trust-proxies = bootstrap/app.go setzt m.Proxies nicht, daher ignoriert die App Yerds X-Forwarded-*-Header und erzeugt unter HTTPS http://-URLs. Füge in der Middleware-Funktion hinzu:

## Remote setup

cli-map-remote-setup-intro = Führe das auf dem ANDEREN Gerät aus (braucht sudo, curl und openssl):
cli-map-remote-setup-how =
    So funktioniert es: Yerds eigenständiger Installer wird über HTTP heruntergeladen,
    dann wird geprüft, ob sein SHA-256 mit dem AUF DIESEM BILDSCHIRM übereinstimmt (der
    Vertrauensanker), und erst dann wird er ausgeführt - er installiert die eingebettete CA
    (Systemspeicher plus Firefox/Chromium/Brave unter Linux) und leitet die Domains der Yerd-Sites auf diesen
    Host. Stimmt der Hash nicht, bricht die '&&'-Kette ab, bevor sudo läuft. Der Code läuft
    in { $minutes } Minuten ab und ist nur einmal gültig. Der Hash macht das Ganze sicher -
    überspringe ihn nicht. Zum späteren Rückgängigmachen auf dem Gerät:
    sudo bash yerd-setup.sh uninstall

## Mail

cli-map-mails-none = keine abgefangenen E-Mails
cli-map-mail-no-subject = (kein Betreff)
cli-map-mail-from = Von:
cli-map-mail-to = An:
cli-map-mail-subject = Betreff:
cli-map-mail-html-only = (reine HTML-Nachricht - öffne sie im GUI-Viewer)
cli-map-mail-empty = (leere Nachricht)

## Services and tools

cli-map-services-none = keine Dienste
cli-map-services-none-available = keine Dienste verfügbar
cli-map-tools-none = keine Werkzeuge
cli-map-tool-installed = installiert
cli-map-tool-external = extern
cli-map-tool-external-version = extern { $version }
cli-map-tool-found = gefunden
cli-map-tool-found-version = gefunden { $version }
cli-map-tool-not-installed-found-needs = nicht installiert ({ $found }, benötigt { $min }+)
cli-map-tool-not-installed-found = nicht installiert ({ $found })

## Tunnels

cli-map-tunnels-cloudflared-missing = nicht installiert (führe `yerd install tool cloudflared` aus)
cli-map-tunnels-none = keine aktiven Tunnel
cli-map-tunnel-password = (Passwort)
cli-map-tunnel-static-domain = (statische Domain)
cli-map-tunnel-online = online
cli-map-tunnel-retrying = fehlgeschlagen, neuer Versuch
cli-map-tunnel-connecting = verbindet
cli-map-tunnel-reconnecting = verbindet neu
cli-map-provider-ready = bereit
cli-map-provider-needs-setup = Einrichtung nötig
cli-map-provider-update = Update auf { $version } in den Werkzeugen
cli-map-provider-account-connected = Konto verbunden
cli-map-provider-no-account = kein Konto
cli-map-provider-no-token = kein Token
cli-map-provider-token = Token { $hint }
cli-map-provider-token-domain = { $token }, Domain { $domain }
cli-map-provider-enabled = aktiviert
cli-map-provider-not-enabled = nicht aktiviert
cli-map-provider-default = Standard für neue Freigaben: { $provider }
cli-map-named-tunnels-none = keine benannten Tunnel
cli-map-named-tunnels-zone = autorisierte Domain: { $zone }

## Status

cli-map-status-label-daemon = daemon
cli-map-status-label-version = version
cli-map-status-label-tld = tld
cli-map-status-label-http = http
cli-map-status-label-https = https
cli-map-status-label-ports = ports
cli-map-status-label-dns = dns
cli-map-status-label-ca = ca
cli-map-status-label-resolver = resolver
cli-map-status-label-load = last
cli-map-status-label-sites = sites
cli-map-status-label-php = php
cli-map-status-daemon-running = läuft (PID { $pid }, seit { $uptime }{ $rss })
cli-map-status-http-unbound = liefert nicht aus - { $port } konnte nicht gebunden werden (führe `yerd doctor` aus)
cli-map-status-https-unbound = liefert nicht aus - { $port } konnte nicht gebunden werden
cli-map-status-ports-conflict = Konflikt: ein anderer Prozess nutzt 80/443 (führe `yerd doctor` aus)
cli-map-status-stale-redirect = veraltete Weiterleitung: der Forwarder zielt auf einen toten Port (führe `sudo yerd elevate ports` aus, danach `sudo yerd elevate lan`, falls LAN an ist; siehe `yerd doctor`)
cli-map-status-stale-lan-redirect = veraltete LAN-Weiterleitung: andere Geräte landen auf einem toten Port (führe `sudo yerd elevate lan` aus; siehe `yerd doctor`)
cli-map-status-dns-unbound = löst nicht auf - Port { $port } konnte nicht gebunden werden (führe `yerd doctor` aus)
cli-map-status-ca-trusted = vertraut: { $trusted }  ({ $path })
cli-map-status-resolver-installed = installiert: { $installed }
cli-map-status-resolver-hint = nicht installiert: Sites sind unter http://localhost{ $port }/~<name>.{ $tld } erreichbar
cli-map-status-sites = { $parked } geparkt, { $linked } verknüpft, { $secured } gesichert
cli-map-status-php-none = keine installiert
cli-map-port-redirected = umgeleitet
cli-map-port-fallback = Ausweich-Port

## Doctor

cli-map-doctor-no-findings = keine Befunde
cli-map-doctor-no-fixes = keine automatischen Korrekturen anwendbar
cli-map-doctor-applied-fixes = angewendete Korrekturen:
cli-map-doctor-needs-attention = braucht noch Aufmerksamkeit:
