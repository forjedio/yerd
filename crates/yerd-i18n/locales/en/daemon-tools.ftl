### Daemon (yerdd) tools messages (keys: daemon-*).

daemon-tools-error-download = download failed: { $detail }
daemon-tools-error-integrity = integrity check failed: { $detail }
daemon-tools-error-unpack = unpack failed: { $detail }
daemon-tools-error-unsupported-host = { $tool } is not available for this platform
daemon-tools-error-needs-php = { $tool } (requires an installed PHP) is not available for this platform
daemon-tools-error-needs-composer = { $tool } (install Composer first) is not available for this platform
daemon-tools-error-unknown = unknown tool { $id }

daemon-tools-installing = Installing { $tool }…
daemon-tools-installed = Installed { $tool }
daemon-tools-install-error = Error: { $error }
daemon-tools-fetching-release = Fetching { $tool } release info…
daemon-tools-downloading = Downloading { $asset }…
daemon-tools-installed-version = Installed { $tool } { $version }
daemon-tools-extracting = Extracting…

daemon-tools-node-resolving = Resolving Node { $selector }
daemon-tools-node-downloading = Downloading { $asset }
daemon-tools-node-verifying = Verifying SHA-256
daemon-tools-node-unpacking = Unpacking

daemon-tools-rustup-no-home = cannot determine your home directory
daemon-tools-rustup-updating = Updating the stable Rust toolchain with { $rustup }…
daemon-tools-rustup-init-missing = rustup-init finished but { $path } is missing
daemon-tools-rustup-downloading-init = Downloading rustup-init…
daemon-tools-rustup-verifying = Verifying…
daemon-tools-rustup-running-init = Running rustup-init (stable, default profile)…

daemon-tools-go-missing = Go isn't installed. Laravel Go needs Go { $min } or newer: run `yerd install tool go`, or click Install on the Go card in Yerd's Tooling.
daemon-tools-go-path-unknown = Yerd couldn't read your login shell's PATH, so it can't tell which Go the site will use. Laravel Go needs { $min } or newer; `yerd install tool go` installs one that always comes first.
daemon-tools-go-version-unknown = Yerd couldn't read the version of the Go at { $path }. Laravel Go needs { $min } or newer; if the site doesn't start, run `yerd install tool go`.
daemon-tools-go-managed-too-old = Yerd's Go { $version } is older than { $min }, which Laravel Go needs. Run `yerd install tool go` to update it (or use Update on the Go row in Yerd's Tooling once it shows an update).
daemon-tools-go-external-too-old = Go { $version } installed at { $path }, needs { $min } or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH.
daemon-tools-go-create-fix = click Install Go in New site or Tooling, or run `yerd install tool go`.
daemon-tools-go-create-missing = Go isn't installed. Laravel Go needs Go { $min } or newer: click Install Go in New site or on the Go card in Tooling, or run `yerd install tool go`.
daemon-tools-go-create-path-unknown = Yerd couldn't read your login shell's PATH to find Go. Laravel Go needs { $min } or newer: { $fix }
daemon-tools-go-create-version-unknown = Yerd couldn't read the version of the Go at { $path }. Laravel Go needs { $min } or newer: { $fix }
daemon-tools-go-create-managed-too-old = Go { $version } installed, needs { $min } or newer: click Update Go in New site, or use Update on the Go row in Yerd's Tooling, or run `yerd install tool go`.
daemon-tools-go-create-external-too-old = Go { $version } installed at { $path }, needs { $min } or newer: click Install Go in New site or Tooling (Yerd's Go goes ahead of it on the PATH), or run `yerd install tool go`.

daemon-tools-laravel-cli-version-mismatch = the downloaded Laravel CLI reports version { $reported }, expected { $version }
daemon-tools-laravel-cli-install-failed = couldn't install the Laravel CLI: { $error }
daemon-tools-laravel-cli-go-fix = click Update Laravel CLI in New site, or run `yerd install tool laravel-cli` (or use Update on the Laravel CLI row in Yerd's Tooling once it shows an update).
daemon-tools-laravel-cli-too-old = Laravel CLI { $version } installed, needs { $min } or newer for Laravel Go: { $fix }
daemon-tools-laravel-cli-version-unknown = Yerd couldn't read the Laravel CLI's version. Laravel Go needs { $min } or newer: { $fix }

daemon-adminer-not-installed = Adminer isn't installed. Run `yerd install tool adminer`, or click Install on the Adminer card in Yerd's Tooling.
daemon-adminer-unsupported = Adminer can't open this database engine. Use its own client instead, for example `clickhouse-client`.
daemon-adminer-not-routed = Adminer is installed, but Yerd couldn't write the files it needs to serve it (see the daemon log). Reinstall it with `yerd install tool adminer`.
daemon-adminer-files-failed = Adminer was downloaded, but Yerd couldn't write the files it needs to serve it (see the daemon log), so it isn't served yet. Run `yerd install tool adminer` to try again.
daemon-adminer-domain-in-use = { $domain } is used by { $owner }, so Adminer isn't served there. Give Adminer another domain with `yerd adminer domain <domain>`, or on the Adminer row in Yerd's Tooling.
daemon-adminer-php-missing = Adminer runs on your default PHP version ({ $php }), which isn't installed. Install it with `yerd install php { $php }`.
daemon-adminer-invalid-database = invalid database name { $name }: { $detail }
daemon-adminer-unreachable = Yerd's web proxy isn't running or .{ $tld } names don't resolve, so Adminer can't be opened. Run `yerd doctor` to see why.
daemon-web-tool-invalid-domain = { $domain } can't be used as a web tool domain: { $detail }
daemon-web-tool-wildcard-domain = a web tool domain can't be a wildcard
daemon-web-tool-domain-claimed = { $domain } is already used by { $owner }. Pick a domain no site or proxy uses.
