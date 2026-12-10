### yerd CLI path, node, exec and multi-call shims (keys: cli-shims-*).

cli-shims-dirs-unresolved = cannot resolve yerd directories: { $error }
cli-shims-path-bin-dir-fallback = yerd's bin directory
cli-shims-path-unsupported-platform = `yerd path` is not yet supported on this platform — add { $hint } to PATH manually
cli-shims-path-shell-undetected = could not detect your shell from $SHELL. Add this to your shell's startup file:
cli-shims-path-home-unset = $HOME is not set
cli-shims-path-added-after-tool = added { $dir } to your PATH. Open a new terminal to use installed tools.
cli-shims-path-file-changed = file changed on disk since it was read
cli-shims-path-already-configured = PATH already configured — nothing to do.
cli-shims-path-no-block = no yerd PATH block found — nothing to remove.
cli-shims-path-added-to = Added to { $file }
cli-shims-path-removed-from = Removed from { $file }
cli-shims-path-dirs-joiner = {" "}and{" "}
cli-shims-path-now-on-path = { $count ->
    [one] { $dirs } is now on PATH for new shells. Open a new terminal, or run:
   *[other] { $dirs } are now on PATH for new shells. Open a new terminal, or run:
}
cli-shims-path-open-new-terminal = Open a new terminal for the change to take effect.
cli-shims-node-daemon-unreachable = cannot reach the yerd daemon to resolve the Node project — is it running?
cli-shims-node-no-site = no site named '{ $name }' — run `yerd sites`
cli-shims-node-missing-tool = missing managed { $tool } at { $path } — reinstall Node { $version }
cli-shims-node-exec-failed = failed to exec managed { $tool }: { $error }
cli-shims-node-list-default = { $version } (default)
cli-shims-composer-missing = Composer is not installed — install it from the Tooling page (or run `yerd install tool composer`)
cli-shims-no-supported-default-php = No supported default PHP version. Legacy versions (7.4 / 8.0 / 8.1) can't be the default - install a supported version (e.g. `yerd install php 8.4`), or invoke a legacy version explicitly, e.g. `php7.4`.
cli-shims-no-php-installed = no PHP installed - run `yerd install php <version>`
cli-shims-exec-no-site = no site named '{ $name }' — run `yerd sites` to see the registered sites
cli-shims-exec-daemon-unreachable = cannot reach the yerd daemon to look up that site — is it running?
cli-shims-exec-pinned-php-missing = this site is pinned to PHP { $version }, which is not installed — run `yerd install php { $version }`
cli-shims-exec-resolution-failed = php resolution task failed: { $error }
cli-shims-php-binary-missing = PHP binary not found at { $path } ({ $error }) — reinstall with `yerd install php`
cli-shims-exec-failed = failed to exec { $path }: { $error }
cli-shims-debug-missing-cli-ini = Yerd's CLI php.ini is missing. If Yerd is running, restart it (`yerd restart daemon`, or quit and reopen the app); if it isn't, start Yerd (open the app, or start its background service). Wait for it to finish starting, then retry
cli-shims-debug-php-binary-missing = PHP binary not found at { $path } ({ $error }) - reinstall with `yerd install php { $version }`
cli-shims-debug-not-downloaded = Xdebug isn't downloaded for PHP { $version } yet - run `yerd xdebug on { $version }` once. That also turns on web debugging and restarts that version's pool; run `yerd xdebug off { $version }` afterwards if you only want the CLI (the download is kept)
cli-shims-debug-not-built = Xdebug isn't built for PHP { $version } on this platform
cli-shims-debug-read-cli-ini-failed = cannot read Yerd's CLI php.ini { $path }: { $error }
cli-shims-debug-already-loaded-named = Xdebug is already loaded for PHP { $version } by a hand-registered extension - remove it with `yerd php ext remove { $version } { $name }` or use plain `php`
cli-shims-debug-already-loaded = Xdebug is already loaded for PHP { $version } by a hand-registered extension - remove it with `yerd php ext remove { $version } <name>` (see `yerd php ext list`) or use plain `php`
cli-shims-debug-unsafe-ini-path = cannot load Xdebug: { $path } isn't safe to use as an ini value (it must be valid UTF-8 with no control characters) - move Yerd's data directory to a path without those
cli-shims-write-failed = cannot write { $path }: { $error }
cli-shims-debug-legacy = Xdebug is not built for legacy PHP { $version } (< 8.2). Use a supported PHP version.
cli-shims-debug-php-not-installed = PHP { $version } is not installed - run `yerd install php { $version }`
cli-shims-php-binary-missing-version = PHP binary not found at { $path } ({ $error }) — reinstall with `yerd install php { $version }`
cli-shims-cover-pcov-legacy = pcov is not built for out-of-support legacy PHP { $version } (< 8.2), so coverage is never available there
cli-shims-cover-pcov-missing = pcov not installed for PHP { $version } — reinstall PHP or wait for the background fetch
cli-shims-cover-read-cli-ini-failed = cannot read Yerd's CLI php.ini: { $error }
cli-shims-cover-unsafe-ini-path = cannot enable pcov: { $path } isn't safe to use as an ini value (no control characters, `;`, or `#`, and it must be valid UTF-8) - move Yerd's data directory to a path without those
cli-shims-cover-legacy = code coverage is not available for PHP { $version }: pcov is not built for out-of-support legacy versions (< 8.2). Use a supported PHP version.
cli-shims-php-not-installed = PHP { $version } is not installed — run `yerd install php { $version }`
cli-shims-cli-cover-ignored = YERD_COVER=1 ignored ({ $reason }); running without coverage
cli-shims-laravel-missing = the Laravel installer is not installed — install it from the Tooling page (or run `yerd install tool laravel`)
cli-shims-wp-cli-missing = WP-CLI is not installed — install it from the Tooling page (or run `yerd install tool wp-cli`)
cli-shims-wp-prepend-unavailable = couldn't write WP-CLI's launch helper ({ $error }); subcommands that re-launch WP-CLI may fail. Updating WP-CLI to 3.0 or later avoids this
cli-shims-tool-not-installed = { $tool } is not installed
cli-shims-tool-no-node-default = no default Node version is set
cli-shims-tool-config-too-new = yerd.toml was written by a newer Yerd (config schema v{ $found }, this yerd reads v{ $current }); update Yerd so its CLI matches the daemon
cli-shims-tool-config-unreadable = could not read yerd.toml: { $error }
cli-shims-tool-unavailable = { $name } is not available ({ $error }) — reinstall it from the Tooling page
cli-shims-tool-exec-failed = failed to exec { $path } ({ $error }) — reinstall { $name } from the Tooling page
cli-shims-service-not-installed = { $service } is not installed - run `yerd service install { $id } <version>` (see `yerd service available`)
cli-shims-service-client-missing = `{ $name }` is not included in the installed { $service } { $version } build
