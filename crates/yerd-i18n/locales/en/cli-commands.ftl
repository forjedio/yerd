### yerd CLI daemon, init and processes commands (keys: cli-commands-*).

## yerd daemon

cli-commands-daemon-unsupported-os = `yerd daemon` is only supported on macOS and Linux
cli-commands-daemon-install-unsupported-os = `yerd daemon install` is only supported on macOS and Linux
cli-commands-daemon-start-unsupported-os = `yerd daemon start` is only supported on macOS and Linux
cli-commands-daemon-package-install = this yerd belongs to the desktop app, which manages the daemon itself; `yerd daemon install` is for headless installs
cli-commands-daemon-linux-install-as-root = run `yerd daemon install` as your own user, not with sudo: it registers a systemd user service
cli-commands-daemon-systemd-unsafe-path = { $path } contains whitespace or one of % $ " ' \, which systemd's ExecStart= would rewrite; reinstall to a plain path (set YERD_INSTALL_DIR for the install script) and retry
cli-commands-daemon-linux-desktop-installed = the desktop app is installed ({ $path }) and manages the daemon; uninstall one of the two installs first
cli-commands-daemon-unit-other-install = { $unit } already runs { $exec }, from another Yerd install (the desktop app?); uninstall that install first
cli-commands-daemon-unit-foreign = { $unit } exists but was not written by Yerd; remove it and retry
cli-commands-daemon-no-user-manager = no systemd --user manager is reachable for this user, so the daemon can't be registered; log in to a full session (or enable linger) and retry. The running daemon was left alone
cli-commands-daemon-unit-not-writable = { $error }; the running daemon was left alone
cli-commands-daemon-install-needs-root =
    registering the daemon to start at boot needs root. Run:
    {"  "}sudo { $yerd } daemon install
cli-commands-daemon-install-needs-sudo-uid = run `yerd daemon install` through sudo from the account the daemon should run as
cli-commands-daemon-macos-desktop-installed = the desktop app is installed (Yerd.app in /Applications or ~/Applications) and manages the daemon; uninstall one of the two installs first
cli-commands-daemon-macos-desktop-agent = the desktop app's daemon is registered with launchd for this user; uninstall the desktop app first
cli-commands-daemon-job-other-account = the daemon job is registered for another account ({ $user }, running { $yerdd }); uninstall that install first
cli-commands-daemon-hand-started-running = a daemon you started by hand is running; run `yerd daemon stop` (as yourself, without sudo) first
cli-commands-daemon-job-other-install = the registered daemon job runs { $yerdd } as { $user }, not this install; start it with that install's yerd, or re-register with `sudo <this yerd> daemon install`
cli-commands-daemon-job-unreadable = the registered daemon job's plist can't be read as one Yerd wrote; re-register with `sudo <this yerd> daemon install`
cli-commands-daemon-job-not-registered = no headless daemon job is registered; run `sudo { $yerd } daemon install` first
cli-commands-daemon-start-needs-sudo-uid = run `yerd daemon start` through sudo from the account the daemon runs as
cli-commands-daemon-run-as-user = run `yerd daemon { $verb }` as yourself, without sudo: the daemon runs as your user
cli-commands-daemon-start-needs-root =
    the daemon is a system launchd job, so starting it needs root. Run:
    {"  "}sudo { $yerd } daemon start
cli-commands-daemon-linger-hint =
    linger is off, so the daemon only runs while you are logged in. To start it at boot with nobody logged in, run:
    {"  "}sudo loginctl enable-linger { $user }
cli-commands-daemon-stopped = daemon stopped
cli-commands-daemon-still-running = the daemon is still running after the stop request
cli-commands-daemon-no-unit-dir = cannot resolve the systemd user unit directory ($HOME is unset)
cli-commands-daemon-cannot-read = cannot read { $path }: { $error }
cli-commands-daemon-yerdd-missing = { $path } is missing; reinstall with the install script
cli-commands-daemon-old-did-not-exit = the old daemon did not exit; stop it and retry
cli-commands-daemon-register-failed = registering the daemon failed: { $error }
cli-commands-daemon-register-failed-not-restarted = registering the daemon failed: { $error }; the daemon could not be started again: { $restart }
cli-commands-daemon-system-unit-other-yerdd = { $unit } runs { $exec }, not this install's { $yerdd }, so `yerd update` here won't update the running daemon
cli-commands-daemon-registered-systemd = registered the systemd user service `yerd` ({ $unit }) running { $yerdd }
cli-commands-daemon-running = the daemon is running
cli-commands-daemon-linger-on = linger is on, so it starts at boot without a login
cli-commands-daemon-start-failed = starting the daemon failed: { $error }
cli-commands-daemon-started = daemon started
cli-commands-daemon-registered-launchd = registered the launchd system job { $label } ({ $plist }); the daemon runs as { $user } and starts at boot
cli-commands-daemon-already-running = the daemon is already running
cli-commands-daemon-no-parent-dir = { $path } has no parent directory
cli-commands-daemon-cannot-create = cannot create { $path }: { $error }
cli-commands-daemon-cannot-write = cannot write { $path }: { $error }
cli-commands-daemon-cannot-write-to = cannot write to { $path }: { $error }
cli-commands-daemon-helper-failed = yerd-helper could not register the daemon job (exit { $code })
cli-commands-daemon-helper-signalled = yerd-helper was killed by a signal

## yerd init

cli-commands-init-answer-yes-or-no = please answer y or n
cli-commands-init-no-cwd = cannot resolve the current directory: { $error }
cli-commands-init-aborted = aborted ({ $error })
cli-commands-init-applying = Applying { $file }
cli-commands-init-no-file = no { $file } here - run `yerd init` in a terminal to create one
cli-commands-init-nothing-written = Nothing written.
cli-commands-init-exported = Exported the settings of { $site } to { $file }
cli-commands-init-export-no-site = no site serves this folder, so there is nothing to export - run `yerd link` or `yerd init` here first
cli-commands-init-unexpected-reading = unexpected response reading { $file }
cli-commands-init-processes-intro = { $file } defines { $count } command(s) that Yerd will run for this site as you:
cli-commands-init-site-root = the site root
cli-commands-init-process-line = { $name } ({ $kind }, { $mode }, in { $cwd })
cli-commands-init-allow-processes = Allow these commands to run for this site?
cli-commands-init-node-pin-note = { $file } pins Node { $selector }; it wins over a node version set here.
cli-commands-init-ask-site-name = Site name
cli-commands-init-invalid-site-name = { $name } is not a valid site name
cli-commands-init-ask-php = PHP version
cli-commands-init-ask-https = Serve over HTTPS?
cli-commands-init-ask-node = Node version (blank = not managed, `{ $clear }` clears)
cli-commands-init-ask-services = Services (comma list of engine[@version], e.g. mysql@8.4, redis)
cli-commands-init-ask-domains = Extra domains without the TLD (comma list, e.g. admin.acme, *.acme)
cli-commands-init-ask-extensions = Required PHP extensions (comma list, e.g. redis, imagick)
cli-commands-init-confirm-write = Write { $file } and apply it?
cli-commands-init-domain-has-tld = { $domain } already ends in .{ $tld }; enter it without the TLD
cli-commands-init-service-listed-twice = { $engine } is listed twice
cli-commands-init-unexpected-starting = unexpected response starting the { $what }
cli-commands-init-unexpected-polling = unexpected response polling the { $what }
cli-commands-init-job-cancelled = { $what } cancelled
cli-commands-init-cancelling = cancelling the { $what } (Ctrl-C again to stop waiting)
cli-commands-init-cancel-failed = couldn't cancel the { $what }: { $problem }
cli-commands-init-unexpected-response = unexpected response

## yerd processes

cli-commands-processes-must-be-positive = must be greater than zero
cli-commands-processes-not-a-count = { $value } is not a whole number or `default`
cli-commands-processes-not-a-switch = { $value } is not on, off or default
cli-commands-processes-not-a-readiness = { $value } is not tcp:<port>, file:<path>, delay:<secs> or default
cli-commands-processes-tcp-port-zero = tcp port must be greater than zero
cli-commands-processes-not-a-tcp-port = { $value } is not a TCP port
cli-commands-processes-file-needs-path = file: needs a path
cli-commands-processes-delay-zero = delay must be greater than zero
cli-commands-processes-not-seconds = { $value } is not a number of seconds
cli-commands-processes-not-a-signal = { $value } is not term, int or quit
cli-commands-processes-not-a-field = { $value } is not one of: { $fields }
cli-commands-processes-nothing-to-change = nothing to change: pass at least one flag (see yerd processes edit --help)
cli-commands-processes-invalid-name = invalid process name { $name }: { $error }
cli-commands-processes-invalid-process = invalid process: { $error }
cli-commands-processes-no-such-process = site { $site } has no process named { $name }
cli-commands-processes-none-for-site = no processes configured for { $site }
cli-commands-processes-none = no processes configured
cli-commands-processes-origin-site = site
cli-commands-processes-origin-default = default
cli-commands-processes-on = on
cli-commands-processes-off = off
cli-commands-processes-site-header = { $site }: { $phase }, idle timeout { $minutes } min ({ $idle_origin }), tunnel/LAN wake { $wake } ({ $wake_origin })
cli-commands-processes-error = error: { $error }
cli-commands-processes-none-defined = no processes defined
cli-commands-processes-col-name = NAME
cli-commands-processes-col-kind = KIND
cli-commands-processes-col-mode = MODE
cli-commands-processes-col-state = STATE
cli-commands-processes-col-pid = PID
cli-commands-processes-col-command = COMMAND
cli-commands-processes-detail-ready = ready: { $ready }
cli-commands-processes-detail-cwd = cwd: { $cwd }
cli-commands-processes-detail-stop = stop: { $signal } then kill after { $secs } s
cli-commands-processes-detail-restarts = restarts: { $count }
cli-commands-processes-detail-exit-code = exit code: { $code }
cli-commands-processes-phase-cold = cold
cli-commands-processes-phase-warming-up = warming up
cli-commands-processes-phase-ready = ready
cli-commands-processes-phase-failed = failed
cli-commands-processes-phase-stopping = stopping
cli-commands-processes-state-stopped = stopped
cli-commands-processes-state-starting = starting
cli-commands-processes-state-running = running
cli-commands-processes-state-exited = exited
cli-commands-processes-state-failed = failed
cli-commands-processes-state-stopping = stopping
cli-commands-processes-defaults-title = Site process defaults:
cli-commands-processes-built-in = (built-in)
cli-commands-processes-built-in-was = (built-in: { $value })
cli-commands-processes-no-log-output = no log output
cli-commands-processes-starting = starting processes for { $site }; waiting until they are ready...
cli-commands-processes-restarting = restarting { $name } for { $site }; waiting until it is ready...

cli-commands-adminer-open-failed = couldn't open your browser ({ $error }); open the URL above yourself within 30 seconds
cli-commands-adminer-domain-in-use = in use by { $owner }, so Adminer isn't served there; change it with `yerd adminer domain <domain>`
cli-commands-adminer-domain-set = Adminer now answers on { $domain }
cli-commands-adminer-domain-saved = Domain saved: Adminer will answer on { $domain } once it's installed

## Importing settings from other tools
cli-commands-link-import-hint = { $path } has settings from { $tools }. Run `yerd init` in that folder to import them.
cli-commands-park-import-hint = { $count } projects here have settings from { $tools }.
cli-commands-park-import-bulk = `yerd migrate { $tool }` imports every site { $name } knows on this machine. To import one project only, run `yerd init` in its folder.
cli-commands-park-import-each = Run `yerd init` in each project folder to import it.
cli-commands-init-no-file-detected = no { $file } here, but this folder has settings from { $tools } - run `yerd init` in a terminal to import them, or `yerd migrate <tool>` to import every site a tool knows
cli-commands-init-import-found = This folder has settings from { $tools }.
cli-commands-init-import-pick = Import from which tool?
cli-commands-init-import-pick-invalid = Enter a number from 1 to { $count }.
cli-commands-init-import-preview = They would be written to { $file } as:
cli-commands-init-import-confirm = Import these settings? (no starts the wizard)
cli-commands-migrate-unexpected = unexpected reply to the import plan request
cli-commands-migrate-not-found = No { $tool } setup found on this machine.
cli-commands-migrate-unreadable = A { $tool } setup was found on this machine but couldn't be read:
cli-commands-migrate-parked-heading = Parked folders:
cli-commands-migrate-already-parked = already parked
cli-commands-migrate-sites-heading = Sites:
cli-commands-migrate-proxies-heading = Proxies:
cli-commands-migrate-notes-heading = Not imported:
cli-commands-migrate-not-imported = not imported:
cli-commands-migrate-action-link = will be linked
cli-commands-migrate-action-already = already a Yerd site
cli-commands-migrate-action-parked = served from its parked folder
cli-commands-migrate-writes = writes { $file }
cli-commands-migrate-has-file = already has { $file }, left unchanged
cli-commands-migrate-applies-file = has a { $file }, it will be applied
cli-commands-migrate-skipped = skipped: { $reason }
cli-commands-migrate-https = HTTPS
cli-commands-migrate-nothing = Nothing to import.
cli-commands-migrate-confirm = Import { $sites } site(s), { $parked } parked folder(s) and { $proxies } proxy(ies)?
cli-commands-migrate-processes-intro = { $count } site(s) declare processes. Yerd runs these commands for you:
cli-commands-migrate-allow-processes = Allow these commands to run?
cli-commands-migrate-declined = Nothing was imported.
cli-commands-migrate-dry-run = Dry run: nothing was changed. Run `yerd migrate { $tool }` in a terminal to confirm, or add `--yes` to import without asking.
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
