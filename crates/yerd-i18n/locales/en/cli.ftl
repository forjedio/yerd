### yerd CLI output (keys: cli-*).

cli-language-current = Language: { $name } ({ $code })
cli-language-set = Language set to { $name } ({ $code }).

cli-prompt-hint-default-yes = Y/n
cli-prompt-hint-default-no = y/N

## Client errors (error.rs)

cli-error-daemon-not-running = daemon not running — start `yerdd` ({ $cause })
cli-error-ipc = ipc: { $cause }
cli-error-platform = platform: { $cause }
cli-error-fingerprint = invalid CA fingerprint: expected 64 lowercase hex characters

## Top-level dispatch (lib.rs, main.rs)

cli-main-runtime-failed = cannot build tokio runtime: { $cause }
cli-lib-unix-only = { $command } is only available on macOS and Linux
cli-lib-service-saved = saved - restart to apply: yerd service restart { $service }
cli-lib-update-channel-preview = showing the { $channel } channel; your saved preference is unchanged - add --yes to switch
cli-lib-unexpected-response = unexpected response: { $response }
cli-lib-unexpected-status-response = unexpected response to Status: { $response }
cli-lib-unexpected-daemon-response = unexpected daemon response
cli-lib-restart-timeout = timed out waiting for the daemon to come back up
cli-lib-lan-enable-restart-unconfirmed = LAN enable was saved, but the daemon restart could not be confirmed: { $cause }
cli-lib-lan-disable-restart-unconfirmed = LAN disable was saved, but the daemon restart could not be confirmed: { $cause }
cli-lib-lan-restart-manually = restart it manually so the change takes effect.
cli-lib-lan-enabled = LAN exposure enabled and the daemon restarted.
cli-lib-lan-next-macos = Next: install the LAN redirect (one-time, needs root):
cli-lib-lan-next-macos-ports = (this also requires `sudo yerd elevate ports` — run it first if you haven't).
cli-lib-lan-next-linux =
    Ensure `sudo yerd elevate ports` has been run so 80/443 bind, and open
    80/443/1053 to your LAN in the host firewall (see `yerd lan status`).
cli-lib-lan-provision = Then provision a device with:  yerd remote-setup
cli-lib-lan-check = Check exposure at any time with:  yerd lan status
cli-lib-lan-disabled = LAN exposure disabled and the daemon restarted (listeners are back on loopback).
cli-lib-lan-forwarder-remove = The macOS LAN port forwarder is separate privileged state — remove it with:
cli-lib-lan-forwarder-residual = Until you do, `yerd lan status` will flag it as residual.
cli-lib-lan-status-off = LAN exposure: OFF (sites are served on loopback only).
cli-lib-lan-status-enable-hint = Enable it with:  yerd lan enable
cli-lib-lan-status-residual-note = Note: if you previously ran `sudo yerd elevate lan`, remove the residual LAN forwarder with `sudo yerd unelevate lan`.
cli-lib-lan-status-on = LAN exposure: ON (configured).
cli-lib-lan-status-address = {"  "}LAN address:      { $ip }
cli-lib-lan-status-address-unknown = {"  "}LAN address:      <discovery failed — answers fall back to loopback>
cli-lib-lan-status-bootstrap-listening = {"  "}Bootstrap:        listening (run `yerd remote-setup` to provision a device)
cli-lib-lan-status-bootstrap-unbound = {"  "}Bootstrap:        NOT bound (port busy? check `lan_setup_port`)
cli-lib-lan-status-macos-redirect = {"  "}macOS redirect:   run `sudo yerd elevate lan` (and `elevate ports`) if 80/443 aren't reachable from the LAN yet.
cli-lib-lan-status-linux-firewall = {"  "}Linux:            ensure `sudo yerd elevate ports` is applied and the host firewall allows TCP 80/443, port 1053 (UDP and TCP), the remote-setup port (`lan_setup_port`, default TCP 7073) and the open sites' ports (TCP 7400-7599) from your LAN.

## Sites open on the LAN (lan_cmd.rs)

cli-lan-open-url = { $site } is open on the LAN at { $url }
cli-lan-open-scan = Scan this on a phone on the same network:
cli-lan-open-inactive = { $site } has LAN port { $port }, but it isn't served yet: LAN mode is off, or this computer's LAN address wasn't found. Run `yerd lan status` to see which.
cli-lan-open-unbound = { $site } has LAN port { $port }, but the port couldn't be bound. Free the port, then run `yerd lan open { $site }` again.
cli-lan-closed = { $site } is no longer served on the LAN.
cli-lan-status-sites = {"  "}Open sites:
cli-lan-status-sites-none = {"  "}Open sites:       none (open one with `yerd lan open <site>`)
cli-lan-status-site-idle = {"    "}{ $site }  port { $port } (not served right now)
cli-lan-warning-env-url = Warning: { $key } in .env points at a .{ $tld } host, so links or assets built from it won't load on the device.
cli-lan-warning-vite = Note: the site uses Vite, whose dev server stays on this machine, so live reload won't reach the device. Stop the dev server (`npm run dev`) and run `npm run build` to serve built assets.
cli-lib-update-json-unsupported = --json is not supported with `update --yes` (apply); use it for the check-only `yerd update`
cli-lib-update-channel-set = update channel set to { $channel }
cli-lib-unexpected-setting-channel = unexpected response setting update channel
cli-lib-unexpected-checking-updates = unexpected response checking for updates
cli-lib-unexpected-staging-update = unexpected response staging the update
cli-lib-unexpected-starting-install = unexpected response starting install
cli-lib-unexpected-polling-install = unexpected response polling install
cli-lib-unexpected-starting-login = unexpected response starting login
cli-lib-unexpected-polling-login = unexpected response polling login
cli-lib-update-stable-unknown = unknown
cli-lib-update-prerelease-force = you're on pre-release { $current } (ahead of stable { $stable }); automated downgrade isn't supported yet - reinstall the stable build manually
cli-lib-update-prerelease = on pre-release { $current }, ahead of stable { $stable } - staying put (use --force to force a downgrade once supported)
cli-lib-update-up-to-date = already up to date ({ $current })
cli-lib-update-unverified = couldn't verify the update information: the update server's data didn't match its signature. Try again in a few minutes.
cli-lib-update-the-update = the update
cli-lib-update-downloading = downloading and verifying { $target }…
cli-lib-update-applier-failed = applier task failed: { $cause }
cli-lib-install-cancelled = install cancelled
cli-tinker-no-site-here = the current directory is not inside a Yerd site; name the site, e.g. `yerd tinker my-app -e 'User::count()'`
cli-tinker-read-stdin-failed = couldn't read the code from stdin: { $error }
cli-tinker-cancelling = cancelling the run (press Ctrl-C again to stop waiting)
cli-tinker-cancelled = run cancelled
cli-tinker-unexpected = unexpected response from the daemon
cli-open-unknown-site = no site named '{ $site }'; run `yerd sites` to see the registered sites
cli-open-no-site-here = the current directory is not inside a Yerd site; name the site, e.g. `yerd edit my-app`
cli-open-opened = opened { $site } in { $app }
cli-open-opened-system-editor = opened { $site } with the system default app
cli-open-opened-system-terminal = opened { $site } in the default terminal
cli-open-system-default = the system default
cli-open-fell-back = { $missing } is not installed, so { $app } was used instead; choose another app in Settings
cli-open-unexpected = unexpected response from the daemon
cli-lib-login-cancelled = login cancelled
cli-lib-backup-unreadable = cannot read backup file { $path }: { $cause }
cli-lib-backup-not-file = cannot read backup file { $path }: not a file
cli-lib-db-restore-needs-yes = refusing to replace a database without confirmation; re-run with --yes to proceed non-interactively
cli-lib-db-restore-confirm = Replace database { $name }? If it exists, its current state is saved as a snapshot first, then it is dropped and recreated before the restore. Type 'yes' to confirm:
cli-lib-db-restore-confirm-no-snapshot = Replace database { $name }? It is dropped and recreated before the restore, and no snapshot of its current state is taken. Type 'yes' to confirm:
cli-lib-db-drop-needs-yes = refusing to drop a database without confirmation; re-run with --yes to proceed non-interactively
cli-lib-db-drop-confirm = Drop database { $name }? This can't be undone. Type 'yes' to confirm:
cli-lib-db-snapshot-delete-needs-yes = refusing to delete a snapshot without confirmation; re-run with --yes to proceed non-interactively
cli-lib-db-snapshot-delete-confirm = Delete snapshot { $id } of database { $name }? This can't be undone. Type 'yes' to confirm:
cli-lib-s3-drop-bucket-needs-yes = refusing to delete a bucket without confirmation; re-run with --yes to proceed non-interactively
cli-lib-s3-drop-bucket-confirm = Delete bucket { $name } and every object in it? This can't be undone. Type 'yes' to confirm:
cli-lib-db-snapshot-keep-saved = saved - keeping { $count } unnamed snapshot(s) per database from the next snapshot
cli-lib-path-unresolvable = cannot resolve { $path }: { $cause }
cli-lib-cwd-unresolvable = cannot resolve current directory: { $cause }
cli-lib-creating-app = Creating { $name } in { $path }
cli-lib-link-no-name = cannot derive a site name from '{ $path }'; run `yerd link <name> { $path }` to set one explicitly
cli-lib-doctor-daemon-down-title = Daemon not running
cli-lib-doctor-daemon-down-detail = Could not reach the yerd daemon over its IPC socket.
cli-lib-doctor-daemon-down-remedy = start the daemon: yerdd
cli-lib-php-path-hint = → ensure { $path } is on your PATH for the `php` command
cli-lib-php-path-provides = {"  "}(also provides `php<ver>` and `phpcover`/`php<ver>cover` for pcov coverage)
cli-lib-php-path-shadowed = {"  "}note: `php` currently resolves to { $existing } - put { $path } earlier on PATH to override

## Site scoping and secrets (site_scope.rs, secret.rs)

cli-scope-daemon-unavailable = could not reach the yerd daemon to check for a site-pinned PHP version — using the global default
cli-secret-stdin-unreadable = could not read the token from stdin: { $cause }
cli-secret-missing = no token given - pass it as an argument or on stdin
