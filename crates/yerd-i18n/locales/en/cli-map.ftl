### yerd CLI response rendering in map.rs (keys: cli-map-*).

## Usage errors

cli-map-php-legacy-not-default = PHP { $version } is an out-of-support legacy version and cannot be the global default (`yerd use`). It can still serve individual sites (`yerd use <site> { $version }`) and run via `php{ $version }`.
cli-map-use-default-needs-site = `--default` clears one site's PHP pin: `yerd use <site> --default`. To set the global default to PHP { $version }, run `yerd use { $version }`.
cli-map-php-legacy-needs-flag = PHP { $version } is an out-of-support legacy version. It may contain unpatched security vulnerabilities, has no code coverage (phpcover) and no yerd-dumps, and cannot be set as the default. Re-run with `--legacy` to install it anyway: `yerd install php { $version } --legacy`.
cli-map-tool-version-node-only = only Node supports a tool version selector
cli-map-node-exact-version = expected an exact installed Node version such as 22.12.0, got { $version }
cli-map-update-php-no-flags = --yes/--edge/--stable/--force apply to `yerd update` (no subcommand); `yerd update php` takes none of them
cli-map-service-no-overrides = { $service } does not support configuration overrides
cli-map-managed-by-yerd = { $key } is managed by Yerd: { $hint }
cli-map-proxy-edit-missing-url = missing upstream URL for rule { $site }{ $prefix }: usage is yerd proxy edit <site> <prefix> <url>
cli-map-invalid-prefix = invalid path prefix { $prefix }: must begin with '/'
cli-map-invalid-domain = invalid domain { $domain }: { $reason }
cli-map-domain-empty = must not be empty
cli-map-domain-needs-tld = must be a full domain including the TLD
cli-map-domain-empty-label = contains an empty label
cli-map-domain-wildcard-leftmost = '*' is only allowed as the leftmost label
cli-map-domain-bad-chars = labels may only contain [a-z0-9-] (or a leading '*')
cli-map-token-required = token required
cli-map-no-token-action = this tunnel action takes no token
cli-map-invalid-php-version = invalid PHP version { $input }: { $error }
cli-map-ext-path-utf8 = extension path must be valid UTF-8
cli-map-unknown-php-setting = unknown PHP setting { $setting }; supported: { $supported }
cli-map-invalid-site-name = invalid site name { $name }: { $error }
cli-map-invalid-target-name = invalid site or proxy name { $name }: { $error }

## Tunnels and secrets

cli-map-cleanup-unknown = a Cloudflare quick link may have been started and still be public - check `yerd tunnel status` and stop it with `yerd tunnel stop <site> --provider cloudflare`
cli-map-unsupported-provider = The running Yerd daemon doesn't support { $provider } sharing yet - restart Yerd and try again
cli-map-cleanup-failed = { $site } may still be public through its Cloudflare quick link - stop it with `yerd tunnel stop { $site } --provider cloudflare`
cli-map-prompt-ngrok-token = Paste your ngrok authtoken:{ " " }
cli-map-prompt-zrok-token = Paste your zrok account token:{ " " }

## Service notes

cli-map-meilisearch-note = Meilisearch indexes do not transfer between versions; rebuild them with Laravel Scout (scout:sync-index-settings and scout:import). The previous version's data is retained until uninstall --purge.
cli-map-release-line-note = { $name } { $new } uses its own data directory (empty unless you've run { $new } before); your { $old } data stays in data-{ $old } and comes back if you switch back to { $old }.
cli-map-service-updated = Updated { $service } to the newest patch of its release line

## Shared words

cli-map-unknown = unknown
cli-map-yes = yes
cli-map-no = no
cli-map-not-installed = not installed
cli-map-default-tag = (default)
cli-map-default-suffix = { $value } (default)
cli-map-installed-suffix = { $value } (installed)
cli-map-primary-suffix = { $domain } (primary)
cli-map-apex-shadowed-by = apex shadowed by { $by }
cli-map-managed-by = (managed by { $service })
cli-map-state-running = running
cli-map-state-stopped = stopped
cli-map-state-failed = failed

## Table column headings

cli-map-col-name = NAME
cli-map-col-kind = KIND
cli-map-col-php = PHP
cli-map-col-secure = SECURE
cli-map-col-served = SERVED
cli-map-col-docroot = DOCROOT
cli-map-col-front-ctrl = FRONT-CTRL
cli-map-col-domain = DOMAIN
cli-map-col-wordpress = WORDPRESS
cli-map-col-id = ID
cli-map-col-from = FROM
cli-map-col-subject = SUBJECT
cli-map-col-service = SERVICE
cli-map-col-state = STATE
cli-map-col-port = PORT
cli-map-col-version = VERSION
cli-map-col-enabled = ENABLED
cli-map-col-installed = INSTALLED
cli-map-col-update = UPDATE
cli-map-col-available = AVAILABLE
cli-map-col-tool = TOOL
cli-map-col-status = STATUS
cli-map-col-commands = COMMANDS
cli-map-col-location = LOCATION
cli-map-col-site = SITE
cli-map-col-provider = PROVIDER
cli-map-col-url = URL
cli-map-col-binary = BINARY
cli-map-col-settings = SETTINGS
cli-map-col-exposed-site = EXPOSED SITE
cli-map-col-hostname = HOSTNAME
cli-map-col-created = CREATED
cli-map-col-size = SIZE

## Network

cli-map-network-mode = mode: { $mode }
cli-map-network-manual = manual: http { $http } / https { $https }
cli-map-network-same-as-http = same as http
cli-map-network-in-use = in use: http { $http } / https { $https } (from { $source })
cli-map-network-direct = direct
cli-map-network-bypass = bypass: { $list }
cli-map-network-in-use-direct = in use: direct (no proxy)
cli-map-network-your-bypass = your bypass entries: { $list }
cli-map-network-via = via { $via } ({ $source })
cli-map-network-request-failed = request failed

## Sites and domains

cli-map-domains-no-site = no site named { $name } (a proxy's domains are listed by `yerd proxy list`)
cli-map-domains-none = No sites yet.
cli-map-sites-none = no sites
cli-map-site-parked = parked
cli-map-site-linked = linked
cli-map-site-direct = direct
cli-map-parked-none = no parked folders

## Self-update

cli-map-update-current = Current:
cli-map-update-latest-stable = Latest stable:
cli-map-update-latest-edge = Latest edge:
cli-map-update-channel = Channel:
cli-map-update-status = Status:
cli-map-update-source = Source:
cli-map-update-available = update available: { $version }
cli-map-update-up-to-date-prerelease = up to date (on a pre-release ahead of stable)
cli-map-update-up-to-date = up to date
cli-map-update-source-cached = cached (offline - last known values)
cli-map-update-source-live = live
cli-map-update-source-unverified = cached (the update manifest failed its signature check - last known values)

## Node

cli-map-node-none = no Node releases installed
cli-map-node-installed = installed Node releases:

## Generic replies

cli-map-no-log-output = no log output
cli-map-no-overrides = no overrides
cli-map-no-databases = no databases
cli-map-no-snapshots = no snapshots
cli-map-snapshot-keep = keeping the { $count } newest unnamed snapshot(s) per database; named snapshots are never pruned
cli-map-db-job-snapshot = snapshot
cli-map-db-job-restore = restore
cli-map-db-job-import = import
cli-map-no-buckets = no buckets
cli-map-bucket-stats = { $objects } objects, { $size } ({ $bytes } bytes)
cli-map-bucket-dropped = deleted bucket - { $objects } objects removed
cli-map-s3-endpoint = endpoint: { $endpoint }
cli-map-s3-access-key = access key: { $key }
cli-map-s3-secret-key = secret key: { $key }
cli-map-s3-secret-hidden = (hidden - pass --show-secret)
cli-map-unexpected-response = unexpected response from daemon

## PHP and Xdebug

cli-map-php-none-installed = no PHP versions installed (default: { $default }) - `yerd install php { $default }`
cli-map-xdebug-on-modes = on   modes: { $modes }  start: { $start }
cli-map-xdebug-on-not-loaded = on (not available on this platform, not loaded)
cli-map-xdebug-off = off
cli-map-xdebug-not-available = not available
cli-map-xdebug-ide-port = Your IDE should listen on port { $port } by default (match any `xdebug.client_port` override).
cli-map-php-update-available = update available: { $installed } → { $latest }
cli-map-php-settings = settings:
cli-map-php-overrides = (overrides { $value })
cli-map-php-overrides-default = (overrides default { $default })
cli-map-php-default = PHP default
cli-map-php-global = global { $value }
cli-map-php-none-available = no installable PHP versions found for this platform
cli-map-php-legacy-heading = Legacy (out of support - no coverage, no dumps, cannot be default):
cli-map-php-ext-none = no custom PHP extensions registered
cli-map-php-ext-missing = (missing!)

## Proxies, headers and routes

cli-map-proxies-none = no proxies configured
cli-map-proxies-whole-host = Whole-host proxies:
cli-map-proxies-domains = domains: { $list }
cli-map-proxies-path-rules = Path rules:
cli-map-headers-none-for = no response headers configured for { $site }
cli-map-headers-none = no response headers configured
cli-map-headers-title = Response headers:
cli-map-routes-none-for = no routing rules configured for { $site }
cli-map-routes-none = no routing rules configured
cli-map-routes-title = Routing rules:

## Laravel Rust and Go

cli-map-laravel-rust-app-on = { $site }: Laravel Rust app on 127.0.0.1:{ $port }
cli-map-laravel-go-app-on = { $site }: Laravel Go app on 127.0.0.1:{ $port }
cli-map-laravel-go-problem = Go needs attention: { $problem }
cli-map-app-managed = Yerd runs `npm run dev` on the first request (process { $process }), after a one-time `npm install` when node_modules is missing. Run it yourself instead: { $command }
cli-map-app-unmanaged-start = Yerd does not run it. Start it in the site folder with:
cli-map-app-unmanaged-let = or let Yerd run it: { $command }
cli-map-laravel-rust-trust-proxies = src/app.rs has no trust_proxies call, so the app will not trust Yerd's X-Forwarded-* headers (HTTPS and host). Add:
cli-map-laravel-go-trust-proxies = bootstrap/app.go doesn't set m.Proxies, so the app ignores Yerd's X-Forwarded-* headers and builds http:// URLs on HTTPS. Add inside the Middleware func:

## Remote setup

cli-map-remote-setup-intro = Run this on the OTHER device (needs sudo, curl, and openssl):
cli-map-remote-setup-how =
    How it works: it downloads Yerd's self-contained installer over HTTP, checks
    its SHA-256 matches the one ON THIS SCREEN (the trust anchor), then runs it -
    installing the embedded CA (system store plus Firefox/Chromium/Brave on Linux)
    and pointing Yerd's site domains at this host. If the hash does not match, the '&&' chain
    stops before sudo runs. The code expires in { $minutes } minutes and is single-use.
    The hash is what makes this safe - do not skip it. To undo on the device
    later:  sudo bash yerd-setup.sh uninstall

## Mail

cli-map-mails-none = no captured emails
cli-map-mail-no-subject = (no subject)
cli-map-mail-from = From:
cli-map-mail-to = To:
cli-map-mail-subject = Subject:
cli-map-mail-html-only = (HTML-only message - open it in the GUI viewer)
cli-map-mail-empty = (empty message)

## Services and tools

cli-map-services-none = no services
cli-map-services-none-available = no services available
cli-map-tools-none = no tools
cli-map-tool-installed = installed
cli-map-tool-external = external
cli-map-tool-external-version = external { $version }
cli-map-tool-found = found
cli-map-tool-found-version = found { $version }
cli-map-tool-not-installed-found-needs = not installed ({ $found }, needs { $min }+)
cli-map-tool-not-installed-found = not installed ({ $found })

## Tunnels

cli-map-tunnels-cloudflared-missing = not installed (run `yerd install tool cloudflared`)
cli-map-tunnels-none = no active tunnels
cli-map-tunnel-password = (password)
cli-map-tunnel-static-domain = (static domain)
cli-map-tunnel-online = online
cli-map-tunnel-retrying = failed, retrying
cli-map-tunnel-connecting = connecting
cli-map-tunnel-reconnecting = reconnecting
cli-map-provider-ready = ready
cli-map-provider-needs-setup = needs setup
cli-map-provider-update = update { $version } in Tooling
cli-map-provider-account-connected = account connected
cli-map-provider-no-account = no account
cli-map-provider-no-token = no token
cli-map-provider-token = token { $hint }
cli-map-provider-token-domain = { $token }, domain { $domain }
cli-map-provider-enabled = enabled
cli-map-provider-not-enabled = not enabled
cli-map-provider-default = default for new shares: { $provider }
cli-map-named-tunnels-none = no named tunnels
cli-map-named-tunnels-zone = authorized domain: { $zone }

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
cli-map-status-label-load = load
cli-map-status-label-sites = sites
cli-map-status-label-php = php
cli-map-status-daemon-running = running (pid { $pid }, up { $uptime }{ $rss })
cli-map-status-http-unbound = not serving - couldn't bind { $port } (run `yerd doctor`)
cli-map-status-https-unbound = not serving - couldn't bind { $port }
cli-map-status-ports-conflict = conflict: another process is using 80/443 (run `yerd doctor`)
cli-map-status-stale-redirect = stale redirect: forwarder targets a dead port (run `sudo yerd elevate ports`, then `sudo yerd elevate lan` if LAN is on; see `yerd doctor`)
cli-map-status-stale-lan-redirect = stale LAN redirect: other devices reach a dead port (run `sudo yerd elevate lan`; see `yerd doctor`)
cli-map-status-dns-unbound = not resolving - couldn't bind port { $port } (run `yerd doctor`)
cli-map-status-ca-trusted = trusted: { $trusted }  ({ $path })
cli-map-status-resolver-installed = installed: { $installed }
cli-map-status-resolver-hint = not installed: reach sites at http://localhost{ $port }/~<name>.{ $tld }
cli-map-status-sites = { $parked } parked, { $linked } linked, { $secured } secured
cli-map-status-php-none = none installed
cli-map-port-redirected = redirected
cli-map-port-fallback = fallback

## Doctor

cli-map-doctor-no-findings = no findings
cli-map-doctor-no-fixes = no automatic fixes were applicable
cli-map-doctor-applied-fixes = applied fixes:
cli-map-doctor-needs-attention = still needs attention:
