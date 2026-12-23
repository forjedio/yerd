### yerd CLI response rendering in map.rs (keys: cli-map-*).

## Usage errors

cli-map-php-legacy-not-default = PHP { $version } is een legacy-versie zonder ondersteuning en kan niet de globale standaard zijn (`yerd use`). Hij kan nog steeds afzonderlijke sites serveren (`yerd use <site> { $version }`) en draaien via `php{ $version }`.
cli-map-use-default-needs-site = `--default` haalt de PHP-pin van één site weg: `yerd use <site> --default`. Voer `yerd use { $version }` uit om PHP { $version } als globale standaard in te stellen.
cli-map-php-legacy-needs-flag = PHP { $version } is een legacy-versie zonder ondersteuning. Hij kan ongepatchte beveiligingslekken bevatten, heeft geen code coverage (phpcover) en geen yerd-dumps, en kan niet als standaard worden ingesteld. Voer opnieuw uit met `--legacy` om hem toch te installeren: `yerd install php { $version } --legacy`.
cli-map-tool-version-node-only = alleen Node ondersteunt een versiekeuze voor tools
cli-map-node-exact-version = verwachtte een exacte geïnstalleerde Node-versie zoals 22.12.0, kreeg { $version }
cli-map-update-php-no-flags = --yes/--edge/--stable/--force gelden voor `yerd update` (zonder subopdracht); `yerd update php` accepteert geen van deze
cli-map-service-no-overrides = { $service } ondersteunt geen configuratie-overrides
cli-map-managed-by-yerd = { $key } wordt beheerd door Yerd: { $hint }
cli-map-proxy-edit-missing-url = upstream-URL ontbreekt voor regel { $site }{ $prefix }: gebruik yerd proxy edit <site> <prefix> <url>
cli-map-invalid-prefix = ongeldig padprefix { $prefix }: moet beginnen met '/'
cli-map-invalid-domain = ongeldig domein { $domain }: { $reason }
cli-map-domain-empty = mag niet leeg zijn
cli-map-domain-needs-tld = moet een volledig domein zijn, inclusief de TLD
cli-map-domain-empty-label = bevat een leeg label
cli-map-domain-wildcard-leftmost = '*' is alleen toegestaan als meest linkse label
cli-map-domain-bad-chars = labels mogen alleen [a-z0-9-] bevatten (of een '*' vooraan)
cli-map-token-required = token vereist
cli-map-no-token-action = deze tunnelactie accepteert geen token
cli-map-invalid-php-version = ongeldige PHP-versie { $input }: { $error }
cli-map-ext-path-utf8 = extensiepad moet geldige UTF-8 zijn
cli-map-unknown-php-setting = onbekende PHP-instelling { $setting }; ondersteund: { $supported }
cli-map-invalid-site-name = ongeldige sitenaam { $name }: { $error }
cli-map-invalid-target-name = ongeldige site- of proxynaam { $name }: { $error }

## Tunnels and secrets

cli-map-cleanup-unknown = er is mogelijk een snelle Cloudflare-link gestart die nog openbaar is - controleer `yerd tunnel status` en stop hem met `yerd tunnel stop <site> --provider cloudflare`
cli-map-unsupported-provider = De draaiende Yerd-daemon ondersteunt delen via { $provider } nog niet - herstart Yerd en probeer het opnieuw
cli-map-cleanup-failed = { $site } is mogelijk nog openbaar via de snelle Cloudflare-link - stop hem met `yerd tunnel stop { $site } --provider cloudflare`
cli-map-prompt-ngrok-token = Plak je ngrok-authtoken:{ " " }
cli-map-prompt-zrok-token = Plak je zrok-accounttoken:{ " " }

## Service notes

cli-map-meilisearch-note = Meilisearch-indexen worden niet overgezet tussen versies; bouw ze opnieuw op met Laravel Scout (scout:sync-index-settings en scout:import). De data van de vorige versie blijft bewaard tot uninstall --purge.
cli-map-release-line-note = { $name } { $new } gebruikt een eigen datamap (leeg, tenzij je { $new } al eerder hebt gedraaid); je { $old }-data blijft in data-{ $old } en komt terug als je terugschakelt naar { $old }.
cli-map-service-updated = { $service } is bijgewerkt naar de nieuwste patch van zijn releaselijn

## Shared words

cli-map-unknown = onbekend
cli-map-yes = ja
cli-map-no = nee
cli-map-not-installed = niet geïnstalleerd
cli-map-default-tag = (standaard)
cli-map-default-suffix = { $value } (standaard)
cli-map-installed-suffix = { $value } (geïnstalleerd)
cli-map-primary-suffix = { $domain } (primair)
cli-map-apex-shadowed-by = apex overschaduwd door { $by }
cli-map-managed-by = (beheerd door { $service })
cli-map-state-running = actief
cli-map-state-stopped = gestopt
cli-map-state-failed = mislukt

## Table column headings

cli-map-col-name = NAAM
cli-map-col-kind = SOORT
cli-map-col-php = PHP
cli-map-col-secure = BEVEILIGD
cli-map-col-served = GESERVEERD
cli-map-col-docroot = WEBROOT
cli-map-col-front-ctrl = FRONT-CTRL
cli-map-col-domain = DOMEIN
cli-map-col-wordpress = WORDPRESS
cli-map-col-id = ID
cli-map-col-from = VAN
cli-map-col-subject = ONDERWERP
cli-map-col-service = SERVICE
cli-map-col-state = STATUS
cli-map-col-port = POORT
cli-map-col-version = VERSIE
cli-map-col-enabled = INGESCHAKELD
cli-map-col-installed = GEÏNSTALLEERD
cli-map-col-update = UPDATE
cli-map-col-available = BESCHIKBAAR
cli-map-col-tool = TOOL
cli-map-col-status = STATUS
cli-map-col-commands = OPDRACHTEN
cli-map-col-location = LOCATIE
cli-map-col-site = SITE
cli-map-col-provider = PROVIDER
cli-map-col-url = URL
cli-map-col-binary = BINARY
cli-map-col-settings = INSTELLINGEN
cli-map-col-exposed-site = GEDEELDE SITE
cli-map-col-hostname = HOSTNAAM
cli-map-col-created = AANGEMAAKT
cli-map-col-size = GROOTTE

## Network

cli-map-network-mode = modus: { $mode }
cli-map-network-manual = handmatig: http { $http } / https { $https }
cli-map-network-same-as-http = zelfde als http
cli-map-network-in-use = in gebruik: http { $http } / https { $https } (bron: { $source })
cli-map-network-direct = direct
cli-map-network-bypass = uitzonderingen: { $list }
cli-map-network-in-use-direct = in gebruik: direct (geen proxy)
cli-map-network-your-bypass = jouw uitzonderingen: { $list }
cli-map-network-via = via { $via } ({ $source })
cli-map-network-request-failed = verzoek mislukt

## Sites and domains

cli-map-domains-no-site = geen site met de naam { $name } (de domeinen van een proxy staan in `yerd proxy list`)
cli-map-domains-none = Nog geen sites.
cli-map-sites-none = geen sites
cli-map-site-parked = geparkeerd
cli-map-site-linked = gekoppeld
cli-map-site-direct = direct
cli-map-parked-none = geen geparkeerde mappen

## Self-update

cli-map-update-current = Huidig:
cli-map-update-latest-stable = Nieuwste stable:
cli-map-update-latest-edge = Nieuwste edge:
cli-map-update-channel = Kanaal:
cli-map-update-status = Status:
cli-map-update-source = Bron:
cli-map-update-available = update beschikbaar: { $version }
cli-map-update-up-to-date-prerelease = up-to-date (op een pre-release die voorloopt op stable)
cli-map-update-up-to-date = up-to-date
cli-map-update-source-cached = gecachet (offline - laatst bekende waarden)
cli-map-update-source-live = live
cli-map-update-source-unverified = gecachet (updatemanifest kwam niet door de handtekeningcontrole - laatst bekende waarden)

## Node

cli-map-node-none = geen Node-releases geïnstalleerd
cli-map-node-installed = geïnstalleerde Node-releases:

## Generic replies

cli-map-no-log-output = geen loguitvoer
cli-map-no-overrides = geen overrides
cli-map-no-databases = geen databases
cli-map-no-snapshots = geen snapshots
cli-map-snapshot-keep = de { $count } nieuwste naamloze snapshot(s) per database worden bewaard; snapshots met een naam worden nooit opgeruimd
cli-map-db-job-snapshot = snapshot
cli-map-db-job-restore = herstel
cli-map-db-job-import = import
cli-map-no-buckets = geen buckets
cli-map-bucket-stats = { $objects } { $objects ->
        [one] object
       *[other] objecten
    }, { $size } ({ $bytes } { $bytes ->
        [one] byte
       *[other] bytes
    })
cli-map-bucket-dropped = bucket verwijderd - { $objects } { $objects ->
        [one] object verwijderd
       *[other] objecten verwijderd
    }
cli-map-s3-endpoint = endpoint: { $endpoint }
cli-map-s3-access-key = access key: { $key }
cli-map-s3-secret-key = secret key: { $key }
cli-map-s3-secret-hidden = (verborgen - geef --show-secret mee)
cli-map-unexpected-response = onverwacht antwoord van de daemon

## PHP and Xdebug

cli-map-php-none-installed = geen PHP-versies geïnstalleerd (standaard: { $default }) - `yerd install php { $default }`
cli-map-xdebug-on-modes = aan   modi: { $modes }  start: { $start }
cli-map-xdebug-on-not-loaded = aan (niet beschikbaar op dit platform, niet geladen)
cli-map-xdebug-off = uit
cli-map-xdebug-not-available = niet beschikbaar
cli-map-xdebug-ide-port = Je IDE moet standaard luisteren op poort { $port } (stem af op een eventuele override van `xdebug.client_port`).
cli-map-php-update-available = update beschikbaar: { $installed } → { $latest }
cli-map-php-settings = instellingen:
cli-map-php-overrides = (overschrijft { $value })
cli-map-php-overrides-default = (overschrijft standaard { $default })
cli-map-php-default = PHP-standaard
cli-map-php-global = globaal { $value }
cli-map-php-none-available = geen installeerbare PHP-versies gevonden voor dit platform
cli-map-php-legacy-heading = Legacy (zonder ondersteuning - geen coverage, geen dumps, kan geen standaard zijn):
cli-map-php-ext-none = geen aangepaste PHP-extensies geregistreerd
cli-map-php-ext-missing = (ontbreekt!)

## Proxies, headers and routes

cli-map-proxies-none = geen proxy's geconfigureerd
cli-map-proxies-whole-host = Proxy's voor hele host:
cli-map-proxies-domains = domeinen: { $list }
cli-map-proxies-path-rules = Padregels:
cli-map-headers-none-for = geen response-headers geconfigureerd voor { $site }
cli-map-headers-none = geen response-headers geconfigureerd
cli-map-headers-title = Response-headers:
cli-map-routes-none-for = geen routeringsregels geconfigureerd voor { $site }
cli-map-routes-none = geen routeringsregels geconfigureerd
cli-map-routes-title = Routeringsregels:

## Laravel Rust and Go

cli-map-laravel-rust-app-on = { $site }: Laravel Rust-app op 127.0.0.1:{ $port }
cli-map-laravel-go-app-on = { $site }: Laravel Go-app op 127.0.0.1:{ $port }
cli-map-laravel-go-problem = Go heeft aandacht nodig: { $problem }
cli-map-app-managed = Yerd voert `npm run dev` uit bij het eerste verzoek (proces { $process }), na een eenmalige `npm install` als node_modules ontbreekt. Voer het in plaats daarvan zelf uit: { $command }
cli-map-app-unmanaged-start = Yerd voert het niet uit. Start het in de sitemap met:
cli-map-app-unmanaged-let = of laat Yerd het uitvoeren: { $command }
cli-map-laravel-rust-trust-proxies = src/app.rs heeft geen trust_proxies-aanroep, dus de app vertrouwt de X-Forwarded-*-headers van Yerd (HTTPS en host) niet. Voeg toe:
cli-map-laravel-go-trust-proxies = bootstrap/app.go stelt m.Proxies niet in, dus de app negeert de X-Forwarded-*-headers van Yerd en bouwt http://-URL's op HTTPS. Voeg toe binnen de Middleware-func:

## Remote setup

cli-map-remote-setup-intro = Voer dit uit op het ANDERE apparaat (vereist sudo, curl en openssl):
cli-map-remote-setup-how =
    Zo werkt het: het downloadt het zelfstandige installatieprogramma van Yerd via HTTP,
    controleert of de SHA-256 overeenkomt met die OP DIT SCHERM (het vertrouwensanker),
    en voert het dan uit - dat installeert de ingebouwde CA (systeemstore plus
    Firefox/Chromium/Brave op Linux) en laat de domeinen van Yerd-sites naar deze host wijzen. Als de hash
    niet overeenkomt, stopt de '&&'-keten voordat sudo draait. De code verloopt over { $minutes } { $minutes ->
        [one] minuut
       *[other] minuten
    } en is eenmalig te gebruiken.
    De hash is wat dit veilig maakt - sla hem niet over. Om het later op het apparaat
    ongedaan te maken:  sudo bash yerd-setup.sh uninstall

## Mail

cli-map-mails-none = geen opgevangen e-mails
cli-map-mail-no-subject = (geen onderwerp)
cli-map-mail-from = Van:
cli-map-mail-to = Aan:
cli-map-mail-subject = Onderwerp:
cli-map-mail-html-only = (alleen-HTML-bericht - open het in de viewer van de GUI)
cli-map-mail-empty = (leeg bericht)

## Services and tools

cli-map-services-none = geen services
cli-map-services-none-available = geen services beschikbaar
cli-map-tools-none = geen tools
cli-map-tool-installed = geïnstalleerd
cli-map-tool-external = extern
cli-map-tool-external-version = extern { $version }
cli-map-tool-found = gevonden
cli-map-tool-found-version = gevonden { $version }
cli-map-tool-not-installed-found-needs = niet geïnstalleerd ({ $found }, vereist { $min }+)
cli-map-tool-not-installed-found = niet geïnstalleerd ({ $found })

## Tunnels

cli-map-tunnels-cloudflared-missing = niet geïnstalleerd (voer `yerd install tool cloudflared` uit)
cli-map-tunnels-none = geen actieve tunnels
cli-map-tunnel-password = (wachtwoord)
cli-map-tunnel-static-domain = (statisch domein)
cli-map-tunnel-online = online
cli-map-tunnel-retrying = mislukt, opnieuw proberen
cli-map-tunnel-connecting = verbinden
cli-map-tunnel-reconnecting = opnieuw verbinden
cli-map-provider-ready = gereed
cli-map-provider-needs-setup = moet worden ingesteld
cli-map-provider-update = werk { $version } bij in Tools
cli-map-provider-account-connected = account gekoppeld
cli-map-provider-no-account = geen account
cli-map-provider-no-token = geen token
cli-map-provider-token = token { $hint }
cli-map-provider-token-domain = { $token }, domein { $domain }
cli-map-provider-enabled = ingeschakeld
cli-map-provider-not-enabled = niet ingeschakeld
cli-map-provider-default = standaard voor nieuwe delingen: { $provider }
cli-map-named-tunnels-none = geen benoemde tunnels
cli-map-named-tunnels-zone = geautoriseerd domein: { $zone }

## Status

cli-map-status-label-daemon = daemon
cli-map-status-label-version = versie
cli-map-status-label-tld = tld
cli-map-status-label-http = http
cli-map-status-label-https = https
cli-map-status-label-ports = poorten
cli-map-status-label-dns = dns
cli-map-status-label-ca = ca
cli-map-status-label-resolver = resolver
cli-map-status-label-load = belasting
cli-map-status-label-sites = sites
cli-map-status-label-php = php
cli-map-status-daemon-running = actief (pid { $pid }, uptime { $uptime }{ $rss })
cli-map-status-http-unbound = serveert niet - kan niet binden aan { $port } (voer `yerd doctor` uit)
cli-map-status-https-unbound = serveert niet - kan niet binden aan { $port }
cli-map-status-ports-conflict = conflict: een ander proces gebruikt 80/443 (voer `yerd doctor` uit)
cli-map-status-stale-redirect = verouderde omleiding: de forwarder wijst naar een dode poort (voer `sudo yerd elevate ports` uit, en daarna `sudo yerd elevate lan` als LAN aan staat; zie `yerd doctor`)
cli-map-status-stale-lan-redirect = verouderde LAN-omleiding: andere apparaten bereiken een dode poort (voer `sudo yerd elevate lan` uit; zie `yerd doctor`)
cli-map-status-dns-unbound = resolvet niet - kan niet binden aan poort { $port } (voer `yerd doctor` uit)
cli-map-status-ca-trusted = vertrouwd: { $trusted }  ({ $path })
cli-map-status-resolver-installed = geïnstalleerd: { $installed }
cli-map-status-resolver-hint = niet geïnstalleerd: bereik sites via http://localhost{ $port }/~<name>.{ $tld }
cli-map-status-sites = { $parked } geparkeerd, { $linked } gekoppeld, { $secured } beveiligd
cli-map-status-php-none = geen geïnstalleerd
cli-map-port-redirected = doorgestuurd
cli-map-port-fallback = fallback

## Doctor

cli-map-doctor-no-findings = geen bevindingen
cli-map-doctor-no-fixes = er waren geen automatische oplossingen van toepassing
cli-map-doctor-applied-fixes = toegepaste oplossingen:
cli-map-doctor-needs-attention = vereist nog aandacht:
