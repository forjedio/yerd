//! CLI surface (clap-derived).

use std::path::PathBuf;

/// Top-level parser. `yerd` is a thin `yerd-ipc` client of the `yerdd` daemon.
#[derive(clap::Parser, Debug)]
#[command(name = "yerd", version, about = "Yerd CLI - talks to the yerdd daemon")]
pub struct Cli {
    /// Emit machine-readable JSON instead of human-readable text.
    #[arg(long, global = true)]
    pub json: bool,
    /// Subcommand to run.
    #[command(subcommand)]
    pub command: Command,
}

/// CLI subcommands. Each maps to exactly one [`yerd_ipc::Request`].
#[derive(clap::Subcommand, Debug, Clone)]
pub enum Command {
    /// Check that the daemon is alive.
    Ping,
    /// List every parked or linked site.
    Sites,
    /// Park a directory: each of its child directories becomes a `.test` site.
    Park {
        /// Directory to park.
        path: PathBuf,
    },
    /// Link a single directory as a named site. With one argument, infers
    /// whichever of name/path is missing; with none, links the current
    /// directory under its folder name.
    Link {
        /// A site name (bare word), or a directory to link (its folder name
        /// becomes the site name). Omit entirely to link the current
        /// directory.
        name_or_path: Option<String>,
        /// Directory to serve, when the first argument is a name. Omit to
        /// use the current directory.
        path: Option<PathBuf>,
    },
    /// Remove a linked site by name.
    Unlink {
        /// Site name to remove.
        name: String,
    },
    /// Un-park a directory: removes it from the parked set so its child
    /// directories stop being served. Linked sites are untouched.
    Unpark {
        /// Directory to un-park (run `yerd list parked` to see the exact paths).
        path: PathBuf,
    },
    /// Set the PHP version. One argument (`yerd use 8.5`) sets the **global**
    /// default - the terminal `php` shim and the site fallback. Two arguments
    /// (`yerd use <site> 8.5`) pin a single site's version, and
    /// `yerd use <site> --default` clears that pin so the site follows the
    /// global default.
    Use {
        /// A PHP version (global) or a site name (with `version` or `--default`).
        first: String,
        /// PHP version for the named site; omit to set the global default.
        version: Option<String>,
        /// Clear the named site's PHP pin, so it follows the global default.
        #[arg(long, conflicts_with = "version")]
        default: bool,
    },
    /// Manage per-version PHP settings (currently: custom extensions).
    Php {
        /// What to manage.
        #[command(subcommand)]
        action: PhpAction,
    },
    /// Set a global PHP ini default (e.g. `yerd set php memory_limit 512M`).
    Set {
        /// What to set.
        #[command(subcommand)]
        target: SetTarget,
    },
    /// Reset a global PHP ini default to PHP's built-in value.
    Unset {
        /// What to reset.
        #[command(subcommand)]
        target: UnsetTarget,
    },
    /// Install a PHP version or developer tool.
    Install {
        /// What to install.
        #[command(subcommand)]
        target: InstallTarget,
    },
    /// Restart a component's process (currently: a PHP FPM pool).
    Restart {
        /// What to restart.
        #[command(subcommand)]
        target: RestartTarget,
    },
    /// Uninstall a component, or yerd itself.
    ///
    /// With a subcommand (`php`/`tool`) removes that component via the daemon.
    /// With no subcommand, fully uninstalls yerd from this machine: config,
    /// data, downloads, the PATH entry, the daemon service, and - when run with
    /// `sudo` - the system-level trust/resolver/port changes from `elevate`.
    /// Prompts for confirmation first unless `--yes` is given.
    Uninstall {
        /// What to uninstall; omit to uninstall yerd entirely.
        #[command(subcommand)]
        target: Option<UninstallTarget>,
        /// Skip the confirmation prompt (only affects the full uninstall).
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// List installed components (currently: PHP versions).
    List {
        /// What to list.
        #[command(subcommand)]
        target: ListTarget,
    },
    /// Check for a Yerd self-update, or update an installed component.
    ///
    /// `yerd update` (no subcommand) reports whether a newer Yerd is available
    /// on your channel; `yerd update php [version]` upgrades PHP patches.
    Update {
        /// What to update. Omit to check for a Yerd self-update.
        #[command(subcommand)]
        target: Option<UpdateTarget>,
        /// Apply the self-update: download, verify, and install the new version,
        /// then restart. Without it, only check and report.
        #[arg(long)]
        yes: bool,
        /// Use the edge (pre-release / RC) channel for this run. With `--yes`,
        /// also makes edge the saved default.
        #[arg(long, conflicts_with = "stable")]
        edge: bool,
        /// Use the stable channel for this run. With `--yes`, also resets the
        /// saved default to stable.
        #[arg(long)]
        stable: bool,
        /// Allow a downgrade (e.g. moving from a newer pre-release to stable).
        #[arg(long, requires = "yes")]
        force: bool,
    },
    /// List local managed services and their status.
    Services,
    /// List installable dev tools (Composer, Node, Bun, pnpm, Laravel, WP-CLI,
    /// cloudflared, ngrok, zrok, rustup, Go, Laravel CLI, Adminer) and their
    /// install status.
    Tools,
    /// Manage installed Node versions and defaults.
    Node {
        /// What to do.
        #[command(subcommand)]
        action: NodeAction,
    },
    /// Manage a local service (redis, mysql, mariadb, postgres, mongodb, clickhouse, meilisearch,
    /// elasticsearch, versitygw).
    Service {
        /// What to do.
        #[command(subcommand)]
        action: ServiceAction,
    },
    /// Manage databases inside a running SQL service (mysql, mariadb, postgres, clickhouse).
    Db {
        /// What to do.
        #[command(subcommand)]
        action: DbAction,
    },
    /// Open a running SQL service in Adminer, already signed in, or show or
    /// change the domain Adminer answers on.
    Adminer {
        /// What to do.
        #[command(subcommand)]
        action: AdminerAction,
    },
    /// Manage buckets in the running S3 storage service (versitygw).
    S3 {
        /// What to do.
        #[command(subcommand)]
        action: S3Action,
    },
    /// Publish a local site to the internet via a Cloudflare Tunnel.
    Tunnel {
        /// What to do.
        #[command(subcommand)]
        action: TunnelAction,
    },
    /// Inspect emails captured by the built-in mail server.
    Mail {
        /// What to do.
        #[command(subcommand)]
        action: MailAction,
    },
    /// Show a snapshot of daemon, proxy, DNS, ports, CA, and PHP health.
    Status,
    /// Diagnose common problems; `yerd doctor fix` attempts safe repairs.
    Doctor {
        /// Optional action; omit to only report, `fix` to attempt repairs.
        #[command(subcommand)]
        action: Option<DoctorAction>,
    },
    /// Serve a site over HTTPS (promotes a parked site to a linked entry).
    Secure {
        /// Site name.
        name: String,
    },
    /// Stop serving a site over HTTPS.
    Unsecure {
        /// Site name.
        name: String,
    },
    /// Set the directory a site is served from (its web root), e.g.
    /// `yerd root myapp public` for a Laravel app. With `--auto` (or no path),
    /// reset the site to automatic framework detection.
    Root {
        /// Site name.
        name: String,
        /// Served directory, relative to the site's folder (or an absolute path
        /// inside it). Omit with `--auto` to reset to auto-detection.
        path: Option<String>,
        /// Reset the site to automatic web-root detection.
        #[arg(long)]
        auto: bool,
    },
    /// Route all requests through a site's front controller (`index.php`), or
    /// execute named `.php` files directly. Frameworks served from a subdir
    /// (Laravel, ...) default `on`; plain and `WordPress` sites default `off`.
    FrontController {
        /// Site name.
        name: String,
        /// `on` funnels every request through `index.php`; `off` executes the
        /// named `.php` directly.
        state: OnOff,
    },
    /// Manage a site's or whole-host proxy's routable domains (add/remove
    /// domains, subdomains and wildcards, and change the primary domain).
    Domain {
        /// What to do.
        #[command(subcommand)]
        action: DomainAction,
    },
    /// Manage reverse proxies: a whole-host proxy (`reverb.test` → a running
    /// service) or a path rule on an existing site (`app.test/app` → a service).
    Proxy {
        /// What to do.
        #[command(subcommand)]
        action: ProxyAction,
    },
    /// Manage a site's routing rules: URIs under a path prefix that match no
    /// real file are handled by a target inside the site (`/api` →
    /// `api/index.php`, or `/` → `index.html` for a JavaScript SPA).
    Route {
        /// What to do.
        #[command(subcommand)]
        action: RouteAction,
    },
    /// Manage a site's or whole-host proxy's custom response headers, added to
    /// every response it serves except those from path-prefix proxy rules (for
    /// example `Access-Control-Allow-Origin` for CORS).
    Header {
        /// What to do.
        #[command(subcommand)]
        action: HeaderAction,
    },
    /// Work on several branches of a Laravel site at once: each git worktree is
    /// served as its own site at `<branch>.<site>.test`.
    Worktree {
        /// What to do.
        #[command(subcommand)]
        action: WorktreeAction,
    },
    /// Manage a site's on-demand processes: commands such as `npm run dev` or
    /// `php artisan horizon` that Yerd starts when the site is first
    /// requested, holds the request until they are ready, and stops after the
    /// site has been idle.
    Processes {
        /// What to do.
        #[command(subcommand)]
        action: ProcessesAction,
    },
    /// Grant yerd OS-level privileges (run via `sudo`). No subcommand = all.
    Elevate {
        /// Which privilege to grant; omit to grant all.
        #[command(subcommand)]
        target: Option<ElevateTarget>,
    },
    /// Revert what `elevate` configured (run via `sudo`). No subcommand = all.
    Unelevate {
        /// Which privilege to revert; omit to revert all.
        #[command(subcommand)]
        target: Option<UnelevateTarget>,
    },
    /// Change the TLD Yerd serves sites on (run via `sudo`).
    Tld {
        /// What to do.
        #[command(subcommand)]
        action: TldAction,
    },
    /// Add or remove yerd's shim directory (`php`, `composer`, …) from your
    /// shell's PATH. Local - does not talk to the daemon.
    Path {
        /// What to do.
        #[command(subcommand)]
        action: PathAction,
    },
    /// Register and control the daemon service for a headless install. Local -
    /// does not talk to the daemon.
    Daemon {
        /// What to do.
        #[command(subcommand)]
        action: DaemonAction,
    },
    /// Run a script under the default PHP version with pcov coverage enabled -
    /// the discoverable front door to the `phpcover` shim. Everything after
    /// `coverage` is passed straight through to PHP. To pin a specific version,
    /// use the `php<version>cover` shim (e.g. `php8.4cover`) instead. Local -
    /// execs PHP directly and does not talk to the daemon. (Unix only.)
    Coverage {
        /// Arguments forwarded verbatim to PHP, e.g. `artisan test --coverage`.
        #[arg(
            trailing_var_arg = true,
            allow_hyphen_values = true,
            num_args = 0..,
            value_name = "ARGS"
        )]
        args: Vec<std::ffi::OsString>,
    },
    /// Run a tool under the project's selected PHP or Node version. PHP uses
    /// the site's pinned version; Node uses .nvmrc or .node-version (nearest
    /// directory; .nvmrc wins in the same directory), then the saved site
    /// preference, then the global default. Use --site <name> to select a
    /// named project's root. Node resolution requires a running daemon.
    /// Everything after the tool is passed through, so Yerd flags must come
    /// before it (e.g. `yerd exec --site blog npm install`). Bare managed
    /// commands still use the global default. -h/--help go to the tool; use
    /// `yerd help exec` for this command's own help. (Unix only.)
    // `disable_help_flag` because clap otherwise matches `-h`/`--help` before
    // `trailing_var_arg` starts collecting, so `yerd exec composer --help`
    // would print yerd's help instead of Composer's.
    #[command(disable_help_flag = true)]
    Exec {
        /// Resolve this site's project instead of the current directory.
        /// An unknown name is an error.
        #[arg(long, value_name = "NAME")]
        site: Option<String>,
        /// Which tool to run.
        tool: ExecTool,
        /// Arguments forwarded verbatim to the tool, e.g. `artisan test`.
        #[arg(
            trailing_var_arg = true,
            allow_hyphen_values = true,
            num_args = 0..,
            value_name = "ARGS"
        )]
        args: Vec<std::ffi::OsString>,
    },
    /// Run PHP code once in a Laravel site's application context, through
    /// `php artisan tinker` with the site's PHP version. Prints the code's
    /// output and the value of its last expression; an exception exits 1.
    /// Ctrl-C cancels the run.
    Tinker {
        /// Site name. Defaults to the site containing the current directory.
        site: Option<String>,
        /// The code to run, e.g. `User::count()`, or `-` to read it from stdin.
        #[arg(
            short = 'e',
            long = "execute",
            value_name = "CODE",
            allow_hyphen_values = true
        )]
        execute: String,
    },
    /// Open a site's folder in your preferred editor (the site's own editor
    /// override first, then the global one), set in the desktop app's
    /// Settings. Falls back to the best detected editor, then the system
    /// default, and says so when the chosen editor is not installed.
    Edit {
        /// Site name. Defaults to the site containing the current directory.
        site: Option<String>,
    },
    /// Open a terminal at a site's folder in your preferred terminal, set in
    /// the desktop app's Settings. Falls back to the system default terminal,
    /// and says so when the chosen terminal is not installed.
    Term {
        /// Site name. Defaults to the site containing the current directory.
        site: Option<String>,
    },
    /// Print the absolute path of the binary `yerd exec` would use, resolved
    /// the same way (current directory's site, or `--site <name>`). With
    /// `--json`, reports the version and which site it came from too. Local -
    /// does not run anything. (Unix only.)
    Which {
        /// Which tool to report.
        tool: WhichTool,
        /// Report the binary for this site instead of the current directory's.
        #[arg(long, value_name = "NAME")]
        site: Option<String>,
    },
    /// Serve Yerd's tools to AI agents over MCP on stdin/stdout. Not meant to be
    /// run by hand: an agent spawns it. Register it once, e.g.
    /// `claude mcp add --scope user yerd -- yerd mcp`. Tools are served only
    /// when AI agents (MCP) is enabled in Yerd's Integrations and security settings.
    Mcp,
    /// Set up the project in the current directory from its `.yerd.toml`.
    /// With a file, applies it (links the folder, sets PHP, HTTPS, domains,
    /// headers, proxy rules, Node and services). Without one, runs a short
    /// wizard prefilled from the current site, writes the file, then applies it.
    Init {
        /// Write the site's current settings to `.yerd.toml` and delete
        /// `.yerd.local.toml`, instead of applying the file.
        #[arg(long)]
        export: bool,
    },
    /// Import every site another tool knows on this machine into Yerd: parks
    /// its parked folders, links its sites, writes each project's settings to
    /// a new `.yerd.toml` and recreates its proxies. Shows the plan first and
    /// asks before changing anything; the other tool's files are only read.
    Migrate {
        /// The tool to import from.
        tool: MigrateTool,
        /// Import without asking. Processes are not trusted, so they are
        /// skipped with a warning.
        #[arg(long)]
        yes: bool,
    },
    /// Expose your `.test` sites to other devices on the LAN, or check/disable
    /// that exposure. See `yerd remote-setup` to provision a device.
    Lan {
        /// What to do.
        #[command(subcommand)]
        action: LanAction,
    },
    /// Show or set the interface language of the CLI and the desktop app.
    /// Without an argument, prints the current language.
    Language {
        /// The language to switch to.
        #[arg(value_enum)]
        language: Option<LanguageArg>,
    },
    /// Mint a one-time bootstrap command to provision another device (installs
    /// Yerd's CA and points its `.test` resolver here). Requires LAN mode on.
    RemoteSetup,
    /// Outbound network settings for Yerd's own downloads, updates, and the
    /// tools it runs.
    Network {
        /// What to configure.
        #[command(subcommand)]
        action: NetworkAction,
    },
    /// Turn the bundled Xdebug on or off for a PHP version's sites, or show
    /// its state. Use `phpdebug` / `php<ver>debug` for a single CLI run.
    Xdebug {
        /// What to do.
        #[command(subcommand)]
        action: XdebugAction,
    },
    /// Serve a Laravel Rust site with Yerd: turn on running its `npm run dev`
    /// on the first request, turn it off, or show its port and the manual
    /// command.
    LaravelRust {
        /// What to do.
        #[command(subcommand)]
        action: LaravelRustAction,
    },
    /// Serve a Laravel Go site with Yerd: turn on running its `npm run dev`
    /// on the first request, turn it off, or show its port, the manual
    /// command and whether the Go it needs is available.
    LaravelGo {
        /// What to do.
        #[command(subcommand)]
        action: LaravelGoAction,
    },
}

/// `yerd laravel-go <action>`.
#[derive(clap::Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum LaravelGoAction {
    /// Let Yerd run the site's `npm run dev` on its port when the site is
    /// first requested (the default for a newly detected site).
    On {
        /// Site name.
        site: String,
    },
    /// Stop Yerd running the site's dev server; run it yourself instead.
    Off {
        /// Site name.
        site: String,
    },
    /// Show the site's port, whether Yerd runs it, any Go problem and any
    /// setup hint.
    Status {
        /// Site name.
        site: String,
    },
    /// Create a new Laravel Go site with the official Laravel CLI
    /// (`laravel new <name> --go`), wired to the chosen database. Needs Go
    /// 1.27 or newer and Laravel CLI 0.5.0 or newer (`yerd install tool go`,
    /// `yerd install tool laravel-cli`).
    New {
        /// The app and site name: a letter, then letters, digits or `-`.
        name: String,
        /// The folder to create the project in (defaults to the current
        /// directory). A parked folder serves it automatically; any other
        /// folder links it.
        #[arg(long)]
        path: Option<PathBuf>,
        /// The database to use. `postgres` and `mysql` use Yerd's service and
        /// create a database named after the site.
        #[arg(long, value_enum, default_value = "sqlite")]
        database: DatabaseArg,
        /// Serve the new site over HTTPS.
        #[arg(long)]
        secure: bool,
    },
}

/// `yerd laravel-rust <action>`.
#[derive(clap::Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum LaravelRustAction {
    /// Let Yerd run the site's `npm run dev` on its port when the site is
    /// first requested (the default for a newly detected site).
    On {
        /// Site name.
        site: String,
    },
    /// Stop Yerd running the site's dev server; run it yourself instead.
    Off {
        /// Site name.
        site: String,
    },
    /// Show the site's port, whether Yerd runs it, and any setup hint.
    Status {
        /// Site name.
        site: String,
    },
    /// Create a new Laravel Rust site with the official Laravel CLI
    /// (`laravel new <name> --rust`), wired to the chosen database. Needs
    /// Rust 1.99 or newer.
    New {
        /// The app and site name: a letter, then letters, digits or `-`.
        name: String,
        /// The folder to create the project in (defaults to the current
        /// directory). A parked folder serves it automatically; any other
        /// folder links it.
        #[arg(long)]
        path: Option<PathBuf>,
        /// The database to use. `postgres` and `mysql` use Yerd's service and
        /// create a database named after the site.
        #[arg(long, value_enum, default_value = "sqlite")]
        database: DatabaseArg,
        /// Serve the new site over HTTPS.
        #[arg(long)]
        secure: bool,
    },
}

/// A tool `yerd migrate` imports from.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrateTool {
    /// Laravel Herd (macOS).
    Herd,
    /// Laravel Valet (macOS).
    Valet,
    /// Lerd.
    Lerd,
    /// Flock.
    Flock,
}

impl MigrateTool {
    /// The wire tool.
    #[must_use]
    pub fn wire(self) -> yerd_ipc::MigrationTool {
        match self {
            Self::Herd => yerd_ipc::MigrationTool::Herd,
            Self::Valet => yerd_ipc::MigrationTool::Valet,
            Self::Lerd => yerd_ipc::MigrationTool::Lerd,
            Self::Flock => yerd_ipc::MigrationTool::Flock,
        }
    }
}

/// A database for `yerd laravel-rust new` and `yerd laravel-go new`
/// (`--database`).
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseArg {
    /// `SQLite`, a file inside the project.
    Sqlite,
    /// `PostgreSQL`, via Yerd's service.
    Postgres,
    /// `MySQL`, via Yerd's service.
    Mysql,
}

/// `yerd xdebug <action>`.
#[derive(clap::Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum XdebugAction {
    /// Load Xdebug into a version's FPM pool (downloads it on first use) and
    /// restart that pool.
    On {
        /// PHP version (e.g. `8.4`); defaults to the default PHP.
        version: Option<String>,
        /// Xdebug modes, comma-separated: debug, develop, coverage, profile,
        /// trace, gcstats. Keeps the current modes when omitted.
        #[arg(long, value_name = "MODES", value_delimiter = ',')]
        mode: Option<Vec<String>>,
        /// Start a session only when a trigger (cookie, query or env) is
        /// present.
        #[arg(long, conflicts_with = "always")]
        trigger: bool,
        /// Start a session on every request (the default).
        #[arg(long)]
        always: bool,
    },
    /// Stop loading Xdebug into a version's FPM pool and restart that pool.
    Off {
        /// PHP version (e.g. `8.4`); defaults to the default PHP.
        version: Option<String>,
    },
    /// Show each installed version's Xdebug state.
    Status,
}

/// `yerd network <action>`.
#[derive(clap::Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum NetworkAction {
    /// Outbound HTTP proxy (corporate networks).
    Proxy {
        /// What to do.
        #[command(subcommand)]
        action: OutboundProxyAction,
    },
}

/// `yerd network proxy <action>`.
#[derive(clap::Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum OutboundProxyAction {
    /// Show the mode, the proxy in use and where it came from, and the bypass
    /// list.
    Status,
    /// Use a manual proxy, e.g. `http://user:pass@proxy.corp:3128`. HTTPS
    /// requests use the same proxy unless `--https` is given.
    Set {
        /// Proxy for `http://` (and, by default, `https://`) requests.
        url: String,
        /// A different proxy for `https://` requests.
        #[arg(long, value_name = "URL")]
        https: Option<String>,
        /// Hosts to reach directly, comma-separated (e.g. `corp.com,10.0.0.0/8`).
        /// Loopback and the site TLD are always bypassed.
        #[arg(long = "no-proxy", value_name = "HOSTS", value_delimiter = ',')]
        no_proxy: Option<Vec<String>>,
    },
    /// Detect the proxy automatically (environment, System Settings or GNOME,
    /// then your login shell). The default.
    System,
    /// Connect directly, ignoring any proxy environment.
    Off,
    /// Re-detect the proxy and fetch Yerd's release manifest through it.
    Test,
}

/// `yerd lan <action>`.
#[derive(clap::Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum LanAction {
    /// Turn LAN exposure on (persists + restarts the daemon to re-bind).
    Enable,
    /// Turn LAN exposure off (persists + restarts the daemon to re-bind).
    Disable,
    /// Show LAN exposure state: configured vs effective, the LAN IP, the
    /// sites open on the LAN with a QR code each, and the next privileged step
    /// if any.
    Status,
    /// Serve a site on its own LAN port at `http://<lan-ip>:<port>`, so a
    /// phone can open it without resolving `.test`. Prints the URL and a QR
    /// code. The port is saved and kept.
    Open {
        /// Site name (for example `app` or `app.test`).
        site: String,
    },
    /// Stop serving a site on its LAN port and forget the port.
    Close {
        /// Site name (for example `app` or `app.test`).
        site: String,
    },
}

/// A language `yerd language` can switch to.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageArg {
    /// English.
    En,
    /// French.
    Fr,
    /// Spanish.
    Es,
    /// Dutch.
    Nl,
    /// German.
    De,
    /// Simplified Chinese.
    Zh,
}

impl LanguageArg {
    /// The domain language this argument names.
    #[must_use]
    pub fn language(self) -> yerd_core::Language {
        match self {
            Self::En => yerd_core::Language::En,
            Self::Fr => yerd_core::Language::Fr,
            Self::Es => yerd_core::Language::Es,
            Self::Nl => yerd_core::Language::Nl,
            Self::De => yerd_core::Language::De,
            Self::Zh => yerd_core::Language::Zh,
        }
    }
}

/// A tool `yerd exec` can run under a project's selected PHP or Node version.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecTool {
    /// The PHP CLI itself.
    Php,
    /// The bundled Composer phar, run under that PHP.
    Composer,
    /// Managed Node.js.
    Node,
    /// npm bundled with the selected Node.
    Npm,
    /// npx bundled with the selected Node.
    Npx,
}

/// A tool `yerd which` can report the path of. Deliberately separate from
/// [`ExecTool`] so `yerd which composer` - which would have to mean the phar,
/// not a binary - is rejected at parse time rather than silently answered.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhichTool {
    /// The PHP CLI binary.
    Php,
    /// Managed Node.js binary.
    Node,
    /// Selected npm entry point.
    Npm,
    /// Selected npx entry point.
    Npx,
}

/// A binary on/off toggle argument (e.g. `yerd front-controller <name> on`).
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnOff {
    /// Turn the setting on.
    On,
    /// Turn the setting off.
    Off,
}

impl OnOff {
    /// `true` for [`OnOff::On`].
    #[must_use]
    pub fn is_on(self) -> bool {
        matches!(self, OnOff::On)
    }
}

/// Action of `yerd path`.
#[derive(clap::Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathAction {
    /// Add yerd's bin dir to your shell startup file (idempotent).
    Install,
    /// Remove the yerd PATH block from your shell startup file.
    Uninstall,
    /// Print the shell snippet without modifying any file (for manual `eval`).
    Print,
}

/// Action of `yerd tld`.
#[derive(clap::Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum TldAction {
    /// Serve sites on `*.<name>` instead of the current TLD (run via `sudo`).
    Set {
        /// The new TLD: a single label that is not a public TLD, `local`,
        /// `localhost`, `onion`, `invalid`, a number (`123`, `0x1f`) or an
        /// `xn--` label.
        name: String,
    },
    /// Go back to the default `.test` TLD (run via `sudo`).
    Reset,
}

impl TldAction {
    /// The TLD this action switches to; `reset` means `test`.
    #[must_use]
    pub fn target(&self) -> &str {
        match self {
            Self::Set { name } => name,
            Self::Reset => "test",
        }
    }
}

/// Action of `yerd daemon`.
#[derive(clap::Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DaemonAction {
    /// Register the daemon to start at boot and start it now (headless installs
    /// only). Linux: a systemd user service plus linger. macOS: a system
    /// launchd daemon, so run it with `sudo`.
    Install,
    /// Start the registered daemon (macOS headless installs need `sudo`).
    Start,
    /// Stop the running daemon (run as yourself, not with `sudo`).
    Stop,
}

/// Action of `yerd proxy`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum ProxyAction {
    /// Add a proxy. Two arguments create a whole-host proxy
    /// (`yerd proxy add reverb http://localhost:8080`); three attach a path rule
    /// to an existing site (`yerd proxy add myapp /app http://127.0.0.1:8080`).
    Add {
        /// A proxy name, which may be dotted (`api.account`), or a site name
        /// (path rule).
        first: String,
        /// The upstream URL (whole-host), or the path prefix (path rule).
        second: String,
        /// The upstream URL, when the second argument is a path prefix.
        third: Option<String>,
    },
    /// Remove a proxy. One argument removes a whole-host proxy
    /// (`yerd proxy remove reverb`); two remove a site's path rule
    /// (`yerd proxy remove myapp /app`).
    Remove {
        /// A whole-host proxy name, possibly dotted, or a site name (with a
        /// path prefix).
        target: String,
        /// The path prefix, when removing a site's path rule.
        prefix: Option<String>,
    },
    /// Change a proxy's upstream in place, keeping its domains, wildcards and
    /// HTTPS setting. Two arguments update a whole-host proxy
    /// (`yerd proxy edit grafana http://localhost:3001`); three update a site's
    /// path rule (`yerd proxy edit codestash /live http://127.0.0.1:8082`).
    Edit {
        /// A proxy name, which may be dotted (`api.account`), or a site name
        /// (path rule).
        first: String,
        /// The new upstream URL (whole-host), or the path prefix (path rule).
        second: String,
        /// The new upstream URL, when the second argument is a path prefix.
        third: Option<String>,
    },
    /// List whole-host proxies and per-site path rules.
    List,
}

/// Action of `yerd route`.
///
/// Distinct from [`ProxyAction`]: a proxy rule forwards to a running HTTP
/// service, a routing rule resolves to a file inside the site's own web root.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum RouteAction {
    /// Add a routing rule. Requests under `prefix` that match no real file are
    /// handled by `target`, a path relative to the site's web root. A `.php`
    /// target runs as a nested front controller; anything else is served as a
    /// static file.
    Add {
        /// Site name.
        site: String,
        /// Path prefix, e.g. `/api` (or `/` to catch everything).
        prefix: String,
        /// Target relative to the site's web root, e.g. `api/index.php`.
        target: String,
    },
    /// Remove a routing rule from a site by its path prefix.
    Remove {
        /// Site name.
        site: String,
        /// Path prefix to remove.
        prefix: String,
    },
    /// List routing rules. A site whose web root holds an `index.html` and no
    /// `index.php` already gets SPA routing automatically, with no rule.
    List {
        /// Site name; omit to list every site's rules.
        site: Option<String>,
    },
}

/// Action of `yerd worktree`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum WorktreeAction {
    /// Create a worktree and set it up: its `.env`, database, dependencies and
    /// build. `add <branch> [base]` creates the branch when it does not exist;
    /// any other arguments go to `git worktree add`, and the path may be left
    /// out. Ctrl-C cancels the setup.
    Add {
        /// A branch and optional base, or arguments for `git worktree add`.
        /// Yerd's own options may come anywhere before `--`: `--site <name>`
        /// (default: the site around the current directory), `--build
        /// auto|skip|script:<name>|worker:<name>`, `--db
        /// share|auto|empty|clone-main|clone-<branch>|reseed|reuse|reset`,
        /// `--no-migrate` and `--json`.
        #[arg(
            trailing_var_arg = true,
            allow_hyphen_values = true,
            required = true,
            num_args = 1..,
            value_name = "ARGS"
        )]
        args: Vec<String>,
    },
    /// List the worktrees Yerd serves, and the databases kept from removed ones.
    List,
    /// Remove a worktree Yerd created, with its site. Its branch is kept, and
    /// so is its database unless you choose to drop it. On a terminal, asks
    /// first. Without one, uncommitted changes are refused unless `--force` is
    /// given, and the database is dropped only with `--drop-database`.
    Remove {
        /// The worktree's folder. Defaults to the one around the current
        /// directory.
        path: Option<PathBuf>,
        /// Discard uncommitted changes.
        #[arg(long)]
        force: bool,
        /// Also drop the worktree's own database, if Yerd created it.
        #[arg(long)]
        drop_database: bool,
    },
    /// Wait until a worktree is set up. Exits 0 when it is ready, 3 when it is
    /// not a worktree Yerd manages, 4 when setup failed or has not been run,
    /// and 5 when the time is up.
    Wait {
        /// The worktree's folder. Defaults to the one around the current
        /// directory.
        path: Option<PathBuf>,
        /// The longest to wait, in seconds.
        #[arg(
            long,
            value_name = "SECONDS",
            default_value_t = yerd_ipc::DEFAULT_WORKTREE_TIMEOUT_SECONDS,
            value_parser = clap::value_parser!(u32).range(1..=1800)
        )]
        timeout: u32,
    },
    /// Set up a worktree, or carry on with a setup that failed or was
    /// cancelled. An option left out keeps what was asked for before.
    Setup {
        /// The worktree's folder. Defaults to the one around the current
        /// directory.
        path: Option<PathBuf>,
        /// What to build: `auto`, `skip`, `script:<name>` or `worker:<name>`.
        #[arg(long)]
        build: Option<yerd_ipc::WorktreeBuild>,
        /// The database: `share`, `auto`, `empty`, `clone-main`,
        /// `clone-<branch>`, `reseed`, `reuse` or `reset`.
        #[arg(long, value_name = "MODE")]
        db: Option<yerd_ipc::WorktreeDbMode>,
        /// Run migrations, also when they were turned off before.
        #[arg(long, conflicts_with = "no_migrate")]
        migrate: bool,
        /// Do not run migrations.
        #[arg(long)]
        no_migrate: bool,
    },
    /// Switch a worktree between its own database and the main site's.
    Db {
        /// What to do.
        #[command(subcommand)]
        action: WorktreeDbAction,
    },
    /// Show or set where new worktrees go when no path is given. Without an
    /// argument, prints the current one.
    Location {
        /// Where new worktrees go.
        #[arg(value_enum)]
        location: Option<WorktreeLocationArg>,
    },
}

/// Action of `yerd worktree db`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum WorktreeDbAction {
    /// Give a worktree its own database.
    Isolate {
        /// The worktree's folder. Defaults to the one around the current
        /// directory.
        path: Option<PathBuf>,
        /// What the database starts with: `empty`, `clone-main`,
        /// `clone-<branch>`, `auto`, `reseed`, `reuse` or `reset`.
        #[arg(long, value_name = "MODE", default_value = "empty")]
        db: yerd_ipc::WorktreeDbMode,
        /// Do not run migrations.
        #[arg(long)]
        no_migrate: bool,
    },
    /// Use the main site's database again. The worktree's own is kept.
    Share {
        /// The worktree's folder. Defaults to the one around the current
        /// directory.
        path: Option<PathBuf>,
    },
}

/// Where `yerd worktree add` puts a worktree when no path is given.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreeLocationArg {
    /// Inside the project, at `<project>/<project>-<branch>`.
    Inside,
    /// Beside the project, at `<project>-<branch>`.
    Sibling,
}

impl WorktreeLocationArg {
    /// The domain location this argument names.
    #[must_use]
    pub fn location(self) -> yerd_ipc::WorktreeLocation {
        match self {
            Self::Inside => yerd_ipc::WorktreeLocation::Inside,
            Self::Sibling => yerd_ipc::WorktreeLocation::Sibling,
        }
    }
}

/// Action of `yerd processes`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum ProcessesAction {
    /// List every site's processes with their state, or one site's.
    List {
        /// Site name; omit to list every site with processes.
        site: Option<String>,
    },
    /// Start a site's processes and wait until they are ready (up to two
    /// minutes). With no process name, warms the site as a first request
    /// would and also starts its `always` and `manual` processes.
    Start {
        /// Site name.
        site: String,
        /// Process name; omit for the whole site.
        name: Option<String>,
    },
    /// Stop a site's processes. Naming an `on_request` process stops the
    /// site's whole `on_request` set (they warm up together); naming an
    /// `always` or `manual` process stops just that one.
    Stop {
        /// Site name.
        site: String,
        /// Process name; omit to stop every process on the site.
        name: Option<String>,
    },
    /// Restart one running process on its own, leaving the rest of the site
    /// running (for example Horizon, to pick up changed code). A stopped
    /// process is started instead. Waits until the new process is ready.
    Restart {
        /// Site name.
        site: String,
        /// Process name.
        name: String,
    },
    /// Print the tail of a process's log.
    Logs {
        /// Site name.
        site: String,
        /// Process name.
        name: String,
        /// How many trailing lines to print.
        #[arg(short = 'n', long, default_value_t = 100)]
        lines: u32,
    },
    /// Add a process to a site.
    Add {
        /// Site name.
        site: String,
        /// Process name (`[a-z0-9][a-z0-9_-]*`, at most 32 characters).
        name: String,
        /// The command line, run through your login shell (quote it).
        command: String,
        /// Process options.
        #[command(flatten)]
        options: ProcessOptions,
    },
    /// Change a process definition. Only the flags given change.
    Edit {
        /// Site name.
        site: String,
        /// The current process name.
        name: String,
        /// Rename the process.
        #[arg(long = "name", value_name = "NEW_NAME")]
        new_name: Option<String>,
        /// The new command line (quote it).
        #[arg(long, allow_hyphen_values = true)]
        command: Option<String>,
        /// Run from the site's document root again instead of `--cwd`.
        #[arg(long, conflicts_with = "cwd")]
        no_cwd: bool,
        /// Process options.
        #[command(flatten)]
        options: ProcessOptions,
    },
    /// Remove a process from a site, stopping it first.
    Remove {
        /// Site name.
        site: String,
        /// Process name.
        name: String,
    },
    /// Show or change a site's idle timeout and wake setting. With no flags,
    /// shows the site's processes and settings. `default` clears the site's
    /// override so the global default (`yerd processes defaults`) applies.
    Settings {
        /// Site name.
        site: String,
        /// Minutes without requests before `on_request` processes stop, or
        /// `default`.
        #[arg(
            long,
            visible_alias = "idle-minutes",
            value_name = "MINUTES|default",
            value_parser = crate::processes_cmd::parse_count
        )]
        idle_timeout: Option<crate::processes_cmd::OrDefault<u32>>,
        /// Whether tunnel and LAN requests may start processes: `on`, `off`
        /// or `default`.
        #[arg(
            long,
            visible_alias = "wake-on-share",
            value_name = "on|off|default",
            value_parser = crate::processes_cmd::parse_switch
        )]
        wake_on_shared: Option<crate::processes_cmd::OrDefault<bool>>,
    },
    /// Show or change the global defaults every site uses unless it overrides
    /// them. With no flags, shows them. Any value may be `default` to restore
    /// the built-in value.
    Defaults {
        /// Idle minutes before `on_request` processes stop.
        #[arg(long, value_name = "N|default", value_parser = crate::processes_cmd::parse_count)]
        idle_minutes: Option<crate::processes_cmd::OrDefault<u32>>,
        /// Seconds a non-browser request is held while processes start.
        #[arg(long, value_name = "N|default", value_parser = crate::processes_cmd::parse_count)]
        hold_secs: Option<crate::processes_cmd::OrDefault<u32>>,
        /// Seconds a failed start shows its error before requests retry it.
        #[arg(long, value_name = "N|default", value_parser = crate::processes_cmd::parse_count)]
        failure_cooldown_secs: Option<crate::processes_cmd::OrDefault<u32>>,
        /// Seconds one `run` process may take.
        #[arg(long, value_name = "N|default", value_parser = crate::processes_cmd::parse_count)]
        run_timeout_secs: Option<crate::processes_cmd::OrDefault<u32>>,
        /// Seconds a `daemon` with no readiness check must stay alive to count
        /// as ready.
        #[arg(long, value_name = "N|default", value_parser = crate::processes_cmd::parse_count)]
        alive_secs: Option<crate::processes_cmd::OrDefault<u32>>,
        /// Seconds between the stop signal and a forced kill.
        #[arg(long, value_name = "N|default", value_parser = crate::processes_cmd::parse_count)]
        stop_grace_secs: Option<crate::processes_cmd::OrDefault<u32>>,
        /// MiB a process log may reach before it is rotated to
        /// `<name>.log.1`.
        #[arg(long, value_name = "N|default", value_parser = crate::processes_cmd::parse_count)]
        log_max_mb: Option<crate::processes_cmd::OrDefault<u32>>,
        /// Whether tunnel and LAN requests may start processes: `true`,
        /// `false` or `default`.
        #[arg(
            long,
            value_name = "true|false|default",
            value_parser = crate::processes_cmd::parse_switch
        )]
        wake_on_shared: Option<crate::processes_cmd::OrDefault<bool>>,
        /// Restore built-in values: every field with no value, or one field
        /// (e.g. `--reset idle-minutes`). Repeatable.
        #[arg(
            long,
            value_name = "FIELD",
            num_args = 0..=1,
            default_missing_value = "all",
            value_parser = crate::processes_cmd::parse_reset
        )]
        reset: Vec<crate::processes_cmd::ResetArg>,
    },
}

/// Definition flags shared by `yerd processes add` and `edit`.
#[derive(clap::Args, Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcessOptions {
    /// `daemon` keeps running while the site is warm; `run` must exit 0
    /// before the site serves.
    #[arg(long, value_enum)]
    pub kind: Option<ProcessKindArg>,
    /// `on-request` starts with the first request and stops when idle;
    /// `always` starts with Yerd; `manual` starts only with `yerd processes
    /// start`.
    #[arg(long, value_enum)]
    pub mode: Option<ProcessModeArg>,
    /// Working directory relative to the site's document root.
    #[arg(long, value_name = "DIR")]
    pub cwd: Option<String>,
    /// How a `daemon` proves it is ready: `tcp:<port>`, `file:<path>`,
    /// `delay:<secs>`, or `default` (still running after the global
    /// `alive_secs`).
    #[arg(long, value_name = "CHECK", value_parser = crate::processes_cmd::parse_ready)]
    pub ready: Option<crate::processes_cmd::OrDefault<yerd_core::site_process::Readiness>>,
    /// The graceful stop signal: `term`, `int` or `quit` (any case, `SIG`
    /// prefix optional).
    #[arg(long, value_name = "SIGNAL", value_parser = crate::processes_cmd::parse_stop_signal)]
    pub stop_signal: Option<yerd_core::site_process::StopSignal>,
    /// Seconds between the stop signal and a forced kill, or `default` for
    /// the global `stop_grace_secs`.
    #[arg(long, value_name = "SECS|default", value_parser = crate::processes_cmd::parse_count)]
    pub stop_grace: Option<crate::processes_cmd::OrDefault<u32>>,
}

/// `--kind` of `yerd processes add|edit`.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessKindArg {
    /// One-shot: must exit 0 before the site serves.
    Run,
    /// Long-running.
    Daemon,
}

/// `--mode` of `yerd processes add|edit`.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessModeArg {
    /// Started by the first request, stopped when the site is idle.
    #[value(alias = "on_request")]
    OnRequest,
    /// Started with Yerd and never idle-stopped.
    Always,
    /// Started and stopped only by `yerd processes start|stop`.
    Manual,
}

/// Action of `yerd header`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum HeaderAction {
    /// Set a header on every response for the site or whole-host proxy,
    /// including errors and redirects, except responses from path-prefix proxy
    /// rules. Replaces a same-named header from PHP, the upstream or Yerd, and
    /// replaces the existing entry for that name.
    Set {
        /// Site or whole-host proxy name.
        site: String,
        /// Header name, e.g. `Access-Control-Allow-Origin`.
        name: String,
        /// Header value, e.g. `https://app.test`.
        value: String,
    },
    /// Remove a header from a site or whole-host proxy by name
    /// (case-insensitive).
    Remove {
        /// Site or whole-host proxy name.
        site: String,
        /// Header name to remove.
        name: String,
    },
    /// List custom response headers.
    List {
        /// Site or proxy name; omit to list every site's and proxy's headers.
        site: Option<String>,
    },
}

/// Action of `yerd domain`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum DomainAction {
    /// List a site's domains (primary marked), or all sites' domains with no
    /// argument.
    List {
        /// Site name; omit to list every site's domains.
        site: Option<String>,
    },
    /// Add a domain to a site or whole-host proxy: an exact host
    /// (`api.myapp.test`) or a single-label wildcard (`*.myapp.test`).
    Add {
        /// Site or proxy name.
        site: String,
        /// Full domain FQDN under the configured TLD.
        domain: String,
    },
    /// Remove a domain from a site or whole-host proxy. At least one exact
    /// domain must remain.
    Remove {
        /// Site or proxy name.
        site: String,
        /// Full domain FQDN to remove.
        domain: String,
    },
    /// Set a site's or whole-host proxy's primary (canonical) domain. Must be an
    /// exact domain; it is added if not already present.
    Primary {
        /// Site or proxy name.
        site: String,
        /// Full domain FQDN to make primary.
        domain: String,
    },
    /// Reset a site's or whole-host proxy's domains to the default (its
    /// `{name}.{tld}` apex only).
    Reset {
        /// Site or proxy name.
        site: String,
    },
}

/// Action of `yerd service`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum ServiceAction {
    /// List installable versions per service (queries the distribution).
    Available,
    /// Install a service version (downloads a prebuilt build).
    Install {
        /// Service id: `redis`, `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`,
        /// `meilisearch`, `elasticsearch`, or `versitygw`.
        service: String,
        /// Version to install, e.g. `8` (see `yerd service available`).
        version: String,
    },
    /// Switch a service to a different version (upgrade or downgrade). Installs
    /// the new version, restarts onto it, and removes the old one.
    ChangeVersion {
        /// Service id.
        service: String,
        /// Version to switch to, e.g. `9.1.0` (see `yerd service available`).
        version: String,
    },
    /// Update a service to the newest patch of its release line. Keeps its
    /// data; restarts it only if it was running.
    Update {
        /// Service id.
        service: String,
    },
    /// Uninstall a service version. Keeps the datadir unless `--purge`.
    Uninstall {
        /// Service id.
        service: String,
        /// Version to remove.
        version: String,
        /// Also delete the engine's stored data (destructive). Refused while
        /// another installed version still uses the same data directory.
        #[arg(long)]
        purge: bool,
    },
    /// Start a service. Keeps its auto-start setting, but saves it on for a
    /// service with no saved settings yet (see `yerd service set-autostart`).
    Start {
        /// Service id.
        service: String,
    },
    /// Stop a service without changing its auto-start (see `yerd service set-autostart`).
    Stop {
        /// Service id.
        service: String,
    },
    /// Restart a service.
    Restart {
        /// Service id.
        service: String,
    },
    /// Set the port a service listens on (applies on next start/restart).
    SetPort {
        /// Service id.
        service: String,
        /// Loopback port.
        port: u16,
        /// Set the native-protocol port of a service that has one (`ClickHouse`)
        /// instead of its HTTP port.
        #[arg(long)]
        native: bool,
    },
    /// Set a service configuration override (applies on the next restart).
    ///
    /// Only the name and value shape are checked; whether the engine accepts
    /// the setting is the engine's business. Not every service supports
    /// overrides.
    Set {
        /// Service id.
        service: String,
        /// Directive name, e.g. `max_connections`.
        key: String,
        /// Directive value, e.g. `500`.
        value: String,
    },
    /// Remove a service configuration override (applies on the next restart).
    Unset {
        /// Service id.
        service: String,
        /// Directive name to remove.
        key: String,
    },
    /// Show a service's stored configuration overrides.
    Overrides {
        /// Service id.
        service: String,
    },
    /// Show the last lines of a service's log.
    Logs {
        /// Service id.
        service: String,
        /// Number of trailing lines to show.
        #[arg(long, default_value_t = 100)]
        lines: u32,
    },
    /// Add a new service instance (a DB/cache/search engine, or a per-site app
    /// server like `reverb`).
    Add {
        /// Service type id: `redis`, `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`,
        /// `meilisearch`, `elasticsearch`, `versitygw`, or `reverb`.
        #[arg(long = "type")]
        type_id: String,
        /// Linked site name (required for a per-site type like `reverb`).
        #[arg(long)]
        site: Option<String>,
        /// Explicit loopback port (defaults to the next free one).
        #[arg(long)]
        port: Option<u16>,
        /// Version to install (for a versioned type).
        #[arg(long)]
        version: Option<String>,
        /// Start this instance with Yerd. Omit to use the type's default
        /// (engines start with Yerd; per-site app servers do not).
        #[arg(long)]
        autostart: Option<OnOff>,
    },
    /// Remove a per-site service instance (e.g. `reverb:blog`).
    Remove {
        /// Instance wire id.
        service: String,
        /// Also delete the instance's stored state.
        #[arg(long)]
        purge: bool,
    },
    /// Set whether a service starts with Yerd.
    SetAutostart {
        /// Instance wire id.
        service: String,
        /// `on` to enable, `off` to disable.
        state: OnOff,
    },
    /// Re-link a per-site instance (e.g. `reverb`) to a different site.
    SetSite {
        /// Current instance wire id.
        service: String,
        /// The new site to link to.
        site: String,
    },
}

/// Action of `yerd tunnel`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum TunnelAction {
    /// Share a site publicly through a tunnel provider: a Cloudflare quick
    /// link (a random `*.trycloudflare.com` URL), ngrok, or zrok. Without
    /// `--provider` the default provider is used (`yerd tunnel default`).
    Share {
        /// Site name (e.g. `app` or `app.test`).
        site: String,
        /// The provider to share through.
        #[arg(long, value_enum)]
        provider: Option<TunnelProviderArg>,
        /// ngrok only: don't use the configured static domain; the share gets
        /// the URL ngrok assigns to the account instead.
        #[arg(long)]
        random_url: bool,
    },
    /// Stop sharing a site. Without `--provider` every share of the site is
    /// stopped, except its own-domain (named tunnel) mapping.
    Stop {
        /// Site name whose share to stop.
        site: String,
        /// Stop only the share through this provider.
        #[arg(long, value_enum)]
        provider: Option<TunnelProviderArg>,
    },
    /// Show live tunnels and `cloudflared` install status.
    Status {
        /// Also print a QR code for each share's public URL, to open it on a
        /// phone.
        #[arg(long)]
        qr: bool,
    },
    /// Log in to a Cloudflare account (opens a browser) for Named Tunnels.
    Login,
    /// Create a named tunnel on the logged-in account.
    Create {
        /// The tunnel name to create.
        name: String,
    },
    /// Delete a named tunnel from the account and forget it locally.
    Delete {
        /// The tunnel name to delete.
        name: String,
    },
    /// List the named tunnels recorded locally.
    List,
    /// Route a public hostname to a named tunnel (creates the DNS record).
    Route {
        /// Tunnel name (or UUID) to route to.
        tunnel: String,
        /// Public hostname to create (on your Cloudflare domain).
        hostname: String,
    },
    /// Set (or clear, with `--clear`) a site's persisted public hostname.
    SetHost {
        /// Site name.
        site: String,
        /// The public hostname to assign. Required unless `--clear` is given, so
        /// forgetting it can't silently clear the mapping.
        #[arg(required_unless_present = "clear")]
        hostname: Option<String>,
        /// Clear the site's hostname instead of setting one.
        #[arg(long, conflicts_with = "hostname")]
        clear: bool,
    },
    /// Set (or clear, with `--clear`) a site's share password. Visitors to the
    /// shared site must then sign in with HTTP basic auth (any username).
    Password {
        /// Site name.
        site: String,
        /// The share password. Required unless `--clear` is given, so forgetting
        /// it can't silently remove protection.
        #[arg(required_unless_present = "clear")]
        password: Option<String>,
        /// Remove the site's share password instead of setting one.
        #[arg(long, conflicts_with = "password")]
        clear: bool,
    },
    /// Start the named tunnel if it is not running, exposing every site that has
    /// a hostname set. Never restarts a live tunnel. Requires login and a
    /// created tunnel.
    Publish,
    /// Stop the named tunnel until the daemon next starts (takes every named
    /// site offline). Clear every hostname to keep it offline across restarts.
    Unpublish,
    /// Show tunnel providers, their readiness and settings.
    Providers,
    /// Configure ngrok (authtoken and static domain).
    Ngrok {
        /// The ngrok setting to change.
        #[command(subcommand)]
        action: NgrokAction,
    },
    /// Enable or disable this machine for zrok.
    Zrok {
        /// The zrok action.
        #[command(subcommand)]
        action: ZrokAction,
    },
    /// Set the provider new shares use by default.
    Default {
        /// The provider.
        provider: TunnelProviderArg,
    },
}

/// Action of `yerd tunnel ngrok`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum NgrokAction {
    /// Save (or clear, with `--clear`) the ngrok authtoken. When the token is
    /// omitted it is read from stdin, which keeps it out of shell history.
    Token {
        /// The authtoken. Read from stdin when omitted.
        token: Option<String>,
        /// Remove the saved authtoken instead of setting one.
        #[arg(long, conflicts_with = "token")]
        clear: bool,
    },
    /// Save (or clear, with `--clear`) the ngrok static domain.
    Domain {
        /// The static domain (`name.ngrok-free.app`). Required unless `--clear`
        /// is given.
        #[arg(required_unless_present = "clear")]
        domain: Option<String>,
        /// Remove the saved static domain instead of setting one.
        #[arg(long, conflicts_with = "domain")]
        clear: bool,
    },
}

/// Action of `yerd tunnel zrok`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum ZrokAction {
    /// Enable this machine with a zrok account token, in Yerd's own zrok
    /// environment. When the token is omitted it is read from stdin.
    Enable {
        /// The zrok account token. Read from stdin when omitted.
        token: Option<String>,
    },
    /// Disable Yerd's zrok environment, releasing this machine from the
    /// account.
    Disable,
}

/// A tunnel provider argument (`yerd tunnel default <provider>`,
/// `--provider`).
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TunnelProviderArg {
    /// Cloudflare Tunnel.
    Cloudflare,
    /// ngrok.
    Ngrok,
    /// zrok.
    Zrok,
}

impl TunnelProviderArg {
    /// The wire provider.
    #[must_use]
    pub fn provider(self) -> yerd_core::tunnel_provider::TunnelProvider {
        use yerd_core::tunnel_provider::TunnelProvider;
        match self {
            Self::Cloudflare => TunnelProvider::Cloudflare,
            Self::Ngrok => TunnelProvider::Ngrok,
            Self::Zrok => TunnelProvider::Zrok,
        }
    }
}

/// Action of `yerd adminer`.
#[derive(clap::Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum AdminerAction {
    /// Open Adminer in your browser, signed in to a running SQL service.
    /// Prints the single-use login URL, valid for 30 seconds.
    Open {
        /// Service id: `mysql`, `mariadb`, or `postgres`.
        service: String,
        /// The database to open. Defaults to the server overview.
        database: Option<String>,
    },
    /// Show the domain Adminer answers on, or move it to another one (for
    /// example `db.test`). Setting `adminer.test` restores the default.
    Domain {
        /// The new domain. Omit it to show the current one.
        domain: Option<String>,
    },
}

/// Action of `yerd db`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum DbAction {
    /// List the databases in a running SQL service.
    List {
        /// Service id: `mysql`, `mariadb`, `postgres`, or `clickhouse`.
        service: String,
    },
    /// Create a database.
    Create {
        /// Service id.
        service: String,
        /// Database name (letters, digits, underscores; must start with a
        /// letter or underscore).
        name: String,
    },
    /// Drop a database (irreversible).
    Drop {
        /// Service id.
        service: String,
        /// Database name to drop.
        name: String,
        /// Skip the confirmation prompt.
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Back a database up to a SQL file (gzip-compressed when the file name ends in `.gz`).
    /// `ClickHouse` writes its own `.zip` archive instead.
    Backup {
        /// Service id.
        service: String,
        /// Database name to dump.
        name: String,
        /// Destination `.sql` or `.sql.gz` file, or a `.zip` archive for `ClickHouse`
        /// (relative paths resolve against your current directory).
        path: PathBuf,
    },
    /// Replace a database with a `.sql` or `.sql.gz` file, or a `ClickHouse` `.zip`
    /// archive (saves a snapshot of the current state, then drops and recreates the
    /// database).
    Restore {
        /// Service id.
        service: String,
        /// Database name to restore into.
        name: String,
        /// Source `.sql` or `.sql.gz` file to replay, or a `ClickHouse` `.zip` archive
        /// (relative paths resolve against your current directory).
        path: PathBuf,
        /// Skip the confirmation prompt.
        #[arg(short = 'y', long)]
        yes: bool,
        /// Don't save a snapshot of the current state before dropping the database.
        #[arg(long)]
        no_snapshot: bool,
    },
    /// Import a `.sql` or `.sql.gz` file into a database, creating it when missing.
    /// Not available for `ClickHouse`, whose backups are `.zip` archives.
    Import {
        /// Service id.
        service: String,
        /// Database name to import into (never dropped; the file's own statements still run).
        name: String,
        /// Source `.sql` or `.sql.gz` file (relative paths resolve against your current
        /// directory).
        path: PathBuf,
    },
    /// Take, list, restore and delete compressed database snapshots.
    Snapshot {
        /// What to do.
        #[command(subcommand)]
        action: DbSnapshotAction,
    },
}

/// Action of `yerd db snapshot`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum DbSnapshotAction {
    /// Take a gzip snapshot of a database.
    Create {
        /// Service id.
        service: String,
        /// Database name to snapshot.
        name: String,
        /// Optional snapshot name (letters, digits, `-` and `_`); named snapshots are
        /// never pruned.
        snapshot_name: Option<String>,
    },
    /// List a database's snapshots, newest first.
    List {
        /// Service id.
        service: String,
        /// Database name.
        name: String,
    },
    /// Replace a database with one of its snapshots (saves a snapshot of the
    /// current state, then drops and recreates it).
    Restore {
        /// Service id.
        service: String,
        /// Database name.
        name: String,
        /// Snapshot id, as shown by `yerd db snapshot list`.
        id: String,
        /// Skip the confirmation prompt.
        #[arg(short = 'y', long)]
        yes: bool,
        /// Don't save a snapshot of the current state before dropping the database.
        #[arg(long)]
        no_snapshot: bool,
    },
    /// Delete one snapshot.
    Delete {
        /// Service id.
        service: String,
        /// Database name.
        name: String,
        /// Snapshot id, as shown by `yerd db snapshot list`.
        id: String,
        /// Skip the confirmation prompt.
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Set how many unnamed snapshots to keep per database (all databases).
    Keep {
        /// Number of unnamed snapshots to keep (1 or more).
        count: u32,
    },
}

/// Action of `yerd s3`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum S3Action {
    /// List the buckets.
    Buckets,
    /// Create a bucket.
    CreateBucket {
        /// Bucket name (3-63 lowercase letters, digits, hyphens and dots).
        name: String,
    },
    /// Delete a bucket and every object in it (irreversible).
    DropBucket {
        /// Bucket name to delete.
        name: String,
        /// Skip the confirmation prompt.
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Show a bucket's object count and total size.
    BucketStats {
        /// Bucket name.
        name: String,
    },
    /// Show the endpoint and access keys for S3 clients.
    Creds {
        /// Also print the secret key.
        #[arg(long)]
        show_secret: bool,
    },
}

/// Action of `yerd mail`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum MailAction {
    /// List captured emails (newest first).
    List,
    /// Show one captured email's headers and body by id.
    Show {
        /// The email id (from `yerd mail list`).
        id: String,
    },
    /// Delete every captured email.
    Clear,
}

/// Action of `yerd doctor`.
#[derive(clap::Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoctorAction {
    /// Attempt safe, unprivileged repairs (e.g. restart a crashed FPM pool).
    Fix,
}

/// Action of `yerd php`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum PhpAction {
    /// Manage custom PHP extensions (`.so`) loaded in both web (FPM) and CLI.
    Ext {
        /// The extension action.
        #[command(subcommand)]
        action: PhpExtAction,
    },
    /// Manage free-form per-version ini directives (e.g. `xdebug.mode`),
    /// applied to that version's web (FPM) pool and CLI.
    Ini {
        /// The ini directive action.
        #[command(subcommand)]
        action: PhpIniAction,
    },
    /// Manage per-version FPM pool settings (worker ceiling), applied to that
    /// version's web (FPM) pool only.
    Pool {
        /// The pool setting action.
        #[command(subcommand)]
        action: PhpPoolAction,
    },
    /// Print the tail of a PHP version's FPM log for the running daemon:
    /// fatal errors, timeouts and worker crashes that never reach the app.
    Logs {
        /// PHP version, e.g. `8.3`.
        version: String,
        /// How many trailing lines to print.
        #[arg(short = 'n', long, default_value_t = 100, value_parser = clap::value_parser!(u32).range(1..))]
        lines: u32,
    },
}

/// Action of `yerd php pool`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum PhpPoolAction {
    /// Set an FPM pool setting for one installed PHP version. The only
    /// setting is `max_children`, the ceiling on concurrent PHP workers,
    /// accepted between 1 and 1024 (default 16). The pool is on-demand, so a
    /// higher ceiling costs nothing while idle.
    Set {
        /// PHP version, e.g. `8.3`.
        version: String,
        /// Setting name: `max_children`.
        name: String,
        /// Setting value, e.g. `32`.
        value: String,
    },
    /// Reset an FPM pool setting for one installed PHP version to its
    /// built-in default.
    Unset {
        /// PHP version, e.g. `8.3`.
        version: String,
        /// Setting name: `max_children`.
        name: String,
    },
    /// List per-version settings overrides, custom ini directives, and pool
    /// settings.
    List,
}

/// Action of `yerd php ini`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum PhpIniAction {
    /// Set an ini directive for one installed PHP version. The name and value
    /// are shape-validated; whether the directive means anything is up to PHP.
    Set {
        /// PHP version, e.g. `8.3`.
        version: String,
        /// Directive name, e.g. `xdebug.mode`.
        name: String,
        /// Directive value, e.g. `debug`.
        value: String,
    },
    /// Remove an ini directive for one installed PHP version.
    Unset {
        /// PHP version, e.g. `8.3`.
        version: String,
        /// Directive name, e.g. `xdebug.mode`.
        name: String,
    },
    /// List per-version settings overrides and custom ini directives.
    List,
}

/// Action of `yerd php ext`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum PhpExtAction {
    /// Register a custom extension for a PHP version. The `.so` is load-probed
    /// against that version before it is saved.
    Add {
        /// PHP version, e.g. `8.5`.
        version: String,
        /// Absolute path to the `.so`.
        path: PathBuf,
        /// Load as a Zend extension (e.g. xdebug / opcache style) rather than a
        /// plain extension.
        #[arg(long)]
        zend: bool,
        /// Name used to display and remove the extension; defaults to the `.so`
        /// basename.
        #[arg(long)]
        name: Option<String>,
    },
    /// Remove a registered extension by name for a version.
    Remove {
        /// PHP version, e.g. `8.5`.
        version: String,
        /// The extension's registered name.
        name: String,
    },
    /// List registered custom extensions, grouped by version.
    List,
}

/// Target of `yerd set`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum SetTarget {
    /// Set a global PHP ini default applied to every installed version.
    Php {
        /// Setting name, e.g. `memory_limit`.
        setting: String,
        /// Setting value, e.g. `512M`.
        value: String,
        /// Apply only to this installed PHP version (overrides the global
        /// default for that version).
        #[arg(long = "only", value_name = "VERSION")]
        only: Option<String>,
    },
}

/// Target of `yerd unset`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum UnsetTarget {
    /// Reset a global PHP ini default to PHP's built-in value.
    Php {
        /// Setting name, e.g. `memory_limit`.
        setting: String,
        /// Reset only this version's override; the global default applies
        /// again.
        #[arg(long = "only", value_name = "VERSION")]
        only: Option<String>,
    },
}

/// Target of `yerd restart`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum RestartTarget {
    /// Restart a PHP FPM pool. Omit the version to restart every running pool.
    Php {
        /// PHP version, e.g. `8.5`; omit to restart all running pools.
        version: Option<String>,
    },
    /// Restart the daemon itself (briefly interrupts all sites + this command).
    Daemon,
}

/// Target of `yerd uninstall`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum UninstallTarget {
    /// Uninstall a PHP version (removes its files; blocked if in use).
    Php {
        /// PHP version, e.g. `8.5`.
        version: String,
    },
    /// Uninstall a dev tool (`composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`,
    /// `cloudflared`, `ngrok`, `zrok`, `go`, `adminer`).
    Tool {
        /// Tool id: `composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`,
        /// `cloudflared`, `ngrok`, `zrok`, `go`, or `adminer`.
        id: String,
    },
}

/// Target of `yerd install`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum InstallTarget {
    /// Install a PHP version (downloads a prebuilt static build).
    Php {
        /// PHP version, e.g. `8.5`.
        version: String,
        /// Confirm you want an out-of-support legacy version (7.4 / 8.0 / 8.1).
        /// Required for legacy minors: they get no security support, no code
        /// coverage (phpcover), and no yerd-dumps, and cannot be the default.
        #[arg(long)]
        legacy: bool,
    },
    /// Install a dev tool (`composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`,
    /// `cloudflared`, `ngrok`, `zrok`, `rustup`, `go`, `laravel-cli`, `adminer`)
    /// at its latest release.
    ///
    /// Run it again to update a tool. For a rustup already on your machine it
    /// updates the stable Rust toolchain (`rustup update stable`).
    /// `laravel-cli` is the official Laravel CLI that New site uses for
    /// Laravel Rust and Go; it is not put on your PATH, where `laravel` stays
    /// the Laravel Installer.
    Tool {
        /// Tool id: `composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`,
        /// `cloudflared`, `ngrok`, `zrok`, `rustup`, `go`, `laravel-cli`, or
        /// `adminer`.
        id: String,
        /// Optional Node release selector, e.g. 24, v24.1.0, lts/* or lts/iron.
        version: Option<String>,
    },
}

/// Target of `yerd list`.
#[derive(clap::Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListTarget {
    /// List installed PHP versions and the global default.
    Php {
        /// Poll the distribution now to refresh "update available" status
        /// (otherwise served from the daemon's cache, no network).
        #[arg(long)]
        check: bool,
        /// List the versions installable from the distribution instead, tagging
        /// ones already installed. Takes precedence over `--check`.
        #[arg(long)]
        available: bool,
    },
    /// List the registered parked directory roots (including empty ones, which
    /// produce no sites and so don't appear in `yerd sites`).
    Parked,
}

/// Target of `yerd update`.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum UpdateTarget {
    /// Update a PHP version (omit the version to update all installed).
    Php {
        /// PHP version, e.g. `8.5`; omit to update every installed version.
        version: Option<String>,
    },
}

/// A single privilege managed by `yerd elevate` / `yerd unelevate`.
#[derive(clap::Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElevateTarget {
    /// Trust the local CA in the OS system store.
    Trust,
    /// Route `*.<tld>` queries to yerd's DNS responder.
    Resolver,
    /// Serve privileged ports 80/443: setcap on Linux, the launchd port
    /// forwarder on macOS.
    Ports,
    /// Install the macOS LAN port forwarder so other devices reach 80/443
    /// (macOS only; on Linux this reuses the `ports` setcap grant). Run after
    /// `yerd lan enable`.
    Lan,
}

/// A single privilege `yerd unelevate` reverts. Mirrors [`ElevateTarget`]
/// variant for variant, with help that describes the undo.
#[derive(clap::Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnelevateTarget {
    /// Remove the local CA from the system trust store.
    Trust,
    /// Stop routing `*.<tld>` to Yerd's DNS server.
    Resolver,
    /// Remove access to ports 80/443.
    Ports,
    /// Uninstall the macOS LAN port forwarder.
    Lan,
}

impl From<UnelevateTarget> for ElevateTarget {
    fn from(target: UnelevateTarget) -> Self {
        match target {
            UnelevateTarget::Trust => Self::Trust,
            UnelevateTarget::Resolver => Self::Resolver,
            UnelevateTarget::Ports => Self::Ports,
            UnelevateTarget::Lan => Self::Lan,
        }
    }
}

/// Node version management.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum NodeAction {
    /// Select an installed version globally, or for a named site.
    Use {
        /// Numeric major, minor, or exact version (optional v prefix), `node`,
        /// `lts/*`, or `lts/<codename>`.
        version: String,
        /// Save a preference for this site instead of the global default.
        #[arg(long)]
        site: Option<String>,
    },
    /// Clear a site's saved preference, so it follows its project file or the
    /// global default.
    Unset {
        /// Site whose preference is cleared.
        #[arg(long)]
        site: String,
    },
    /// Uninstall one installed release (refused while it is the global default).
    Uninstall {
        /// Exact installed version, e.g. 22.12.0.
        version: String,
    },
    /// List installed versions and the global default.
    List,
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use clap::Parser;

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(args).unwrap()
    }

    #[test]
    fn parses_init_with_and_without_export() {
        for (args, want) in [
            (&["yerd", "init"][..], false),
            (&["yerd", "init", "--export"][..], true),
        ] {
            assert!(
                matches!(parse(args).command, Command::Init { export } if export == want),
                "{args:?}"
            );
        }
    }

    #[test]
    fn parses_laravel_rust_subcommands() {
        let cases = [
            (
                "on",
                LaravelRustAction::On {
                    site: "rusty".into(),
                },
            ),
            (
                "off",
                LaravelRustAction::Off {
                    site: "rusty".into(),
                },
            ),
            (
                "status",
                LaravelRustAction::Status {
                    site: "rusty".into(),
                },
            ),
        ];
        for (verb, want) in cases {
            let Command::LaravelRust { action } =
                parse(&["yerd", "laravel-rust", verb, "rusty"]).command
            else {
                panic!("expected laravel-rust {verb}");
            };
            assert_eq!(action, want, "{verb}");
        }
        assert!(Cli::try_parse_from(["yerd", "laravel-rust", "on"]).is_err());
    }

    #[test]
    fn php_logs_rejects_zero_lines() {
        assert!(Cli::try_parse_from(["yerd", "php", "logs", "8.4", "-n", "1"]).is_ok());
        assert!(Cli::try_parse_from(["yerd", "php", "logs", "8.4", "-n", "0"]).is_err());
    }

    #[test]
    fn parses_laravel_go_actions() {
        let cases = [
            (
                "on",
                LaravelGoAction::On {
                    site: "shop".into(),
                },
            ),
            (
                "off",
                LaravelGoAction::Off {
                    site: "shop".into(),
                },
            ),
            (
                "status",
                LaravelGoAction::Status {
                    site: "shop".into(),
                },
            ),
        ];
        for (verb, want) in cases {
            let Command::LaravelGo { action } =
                parse(&["yerd", "laravel-go", verb, "shop"]).command
            else {
                panic!("expected laravel-go {verb}");
            };
            assert_eq!(action, want, "{verb}");
        }
        assert!(Cli::try_parse_from(["yerd", "laravel-go", "on"]).is_err());
        assert!(Cli::try_parse_from(["yerd", "laravel-go", "new"]).is_err());
    }

    #[test]
    fn parses_laravel_go_new() {
        let cases: [(&[&str], LaravelGoAction); 2] = [
            (
                &["yerd", "laravel-go", "new", "blog"],
                LaravelGoAction::New {
                    name: "blog".into(),
                    path: None,
                    database: DatabaseArg::Sqlite,
                    secure: false,
                },
            ),
            (
                &[
                    "yerd",
                    "laravel-go",
                    "new",
                    "blog",
                    "--database",
                    "mysql",
                    "--path",
                    "/x",
                    "--secure",
                ],
                LaravelGoAction::New {
                    name: "blog".into(),
                    path: Some(PathBuf::from("/x")),
                    database: DatabaseArg::Mysql,
                    secure: true,
                },
            ),
        ];
        for (args, want) in cases {
            let Command::LaravelGo { action } = parse(args).command else {
                panic!("expected laravel-go new for {args:?}");
            };
            assert_eq!(action, want, "{args:?}");
        }
        assert!(Cli::try_parse_from([
            "yerd",
            "laravel-go",
            "new",
            "blog",
            "--database",
            "mariadb"
        ])
        .is_err());
    }

    #[test]
    fn parses_laravel_rust_new() {
        let cases: [(&[&str], LaravelRustAction); 3] = [
            (
                &["yerd", "laravel-rust", "new", "blog"],
                LaravelRustAction::New {
                    name: "blog".into(),
                    path: None,
                    database: DatabaseArg::Sqlite,
                    secure: false,
                },
            ),
            (
                &[
                    "yerd",
                    "laravel-rust",
                    "new",
                    "blog",
                    "--database",
                    "postgres",
                ],
                LaravelRustAction::New {
                    name: "blog".into(),
                    path: None,
                    database: DatabaseArg::Postgres,
                    secure: false,
                },
            ),
            (
                &[
                    "yerd",
                    "laravel-rust",
                    "new",
                    "blog",
                    "--path",
                    "/x",
                    "--secure",
                    "--database",
                    "mysql",
                ],
                LaravelRustAction::New {
                    name: "blog".into(),
                    path: Some(PathBuf::from("/x")),
                    database: DatabaseArg::Mysql,
                    secure: true,
                },
            ),
        ];
        for (args, want) in cases {
            let Command::LaravelRust { action } = parse(args).command else {
                panic!("expected laravel-rust new for {args:?}");
            };
            assert_eq!(action, want, "{args:?}");
        }
        assert!(Cli::try_parse_from([
            "yerd",
            "laravel-rust",
            "new",
            "blog",
            "--database",
            "mariadb"
        ])
        .is_err());
        assert!(Cli::try_parse_from(["yerd", "laravel-rust", "new"]).is_err());
    }

    #[test]
    fn parses_s3_subcommands() {
        let cli = parse(&["yerd", "s3", "creds", "--show-secret"]);
        let Command::S3 {
            action: S3Action::Creds { show_secret },
        } = cli.command
        else {
            panic!("expected s3 creds");
        };
        assert!(show_secret);

        let cli = parse(&["yerd", "--json", "s3", "buckets"]);
        assert!(cli.json);
        assert!(matches!(
            cli.command,
            Command::S3 {
                action: S3Action::Buckets
            }
        ));

        for (args, want) in [
            (&["yerd", "s3", "drop-bucket", "media"][..], false),
            (&["yerd", "s3", "drop-bucket", "-y", "media"][..], true),
            (&["yerd", "s3", "drop-bucket", "media", "--yes"][..], true),
        ] {
            let cli = parse(args);
            let Command::S3 {
                action: S3Action::DropBucket { name, yes },
            } = cli.command
            else {
                panic!("expected s3 drop-bucket");
            };
            assert_eq!(name, "media");
            assert_eq!(yes, want, "{args:?}");
        }

        assert!(Cli::try_parse_from(["yerd", "s3", "create-bucket"]).is_err());
    }

    #[test]
    fn parses_yes_on_db_drop_and_snapshot_delete() {
        for (args, want) in [
            (
                &["yerd", "db", "drop", "-y", "postgres", "scratch_db"][..],
                true,
            ),
            (
                &["yerd", "db", "drop", "--yes", "postgres", "scratch_db"][..],
                true,
            ),
            (&["yerd", "db", "drop", "postgres", "scratch_db"][..], false),
        ] {
            let cli = parse(args);
            let Command::Db {
                action: DbAction::Drop { service, name, yes },
            } = cli.command
            else {
                panic!("expected db drop");
            };
            assert_eq!(service, "postgres");
            assert_eq!(name, "scratch_db");
            assert_eq!(yes, want, "{args:?}");
        }

        for (args, want) in [
            (
                &[
                    "yerd",
                    "db",
                    "snapshot",
                    "delete",
                    "mysql",
                    "shop",
                    "20261209T143005123Z",
                    "-y",
                ][..],
                true,
            ),
            (
                &[
                    "yerd",
                    "db",
                    "snapshot",
                    "delete",
                    "mysql",
                    "shop",
                    "20261209T143005123Z",
                    "--yes",
                ][..],
                true,
            ),
            (
                &[
                    "yerd",
                    "db",
                    "snapshot",
                    "delete",
                    "mysql",
                    "shop",
                    "20261209T143005123Z",
                ][..],
                false,
            ),
        ] {
            let cli = parse(args);
            let Command::Db {
                action:
                    DbAction::Snapshot {
                        action:
                            DbSnapshotAction::Delete {
                                service,
                                name,
                                id,
                                yes,
                            },
                    },
            } = cli.command
            else {
                panic!("expected db snapshot delete");
            };
            assert_eq!(service, "mysql");
            assert_eq!(name, "shop");
            assert_eq!(id, "20261209T143005123Z");
            assert_eq!(yes, want, "{args:?}");
        }
    }

    /// `yerd exec php -v` must work without a `--` separator: the flags after
    /// the tool belong to the tool, not to yerd.
    #[test]
    fn exec_captures_hyphenated_tool_args() {
        let cli = parse(&["yerd", "exec", "php", "-v"]);
        let Command::Exec { site, tool, args } = cli.command else {
            panic!("expected Exec");
        };
        assert_eq!(site, None);
        assert_eq!(tool, ExecTool::Php);
        assert_eq!(args, vec!["-v"]);
    }

    #[test]
    fn exec_takes_site_before_the_tool() {
        let cli = parse(&["yerd", "exec", "--site", "blog", "composer", "install"]);
        let Command::Exec { site, tool, args } = cli.command else {
            panic!("expected Exec");
        };
        assert_eq!(site.as_deref(), Some("blog"));
        assert_eq!(tool, ExecTool::Composer);
        assert_eq!(args, vec!["install"]);
    }

    /// A `--json` *after* the tool is the tool's own flag - it must be
    /// forwarded, not consumed by yerd's global one.
    #[test]
    fn exec_forwards_a_trailing_json_flag_to_the_tool() {
        let cli = parse(&["yerd", "exec", "composer", "show", "--json"]);
        assert!(!cli.json, "--json after the tool belongs to the tool");
        let Command::Exec { args, .. } = cli.command else {
            panic!("expected Exec");
        };
        assert_eq!(args, vec!["show", "--json"]);
    }

    #[test]
    fn exec_takes_yerds_json_flag_before_the_tool() {
        let cli = parse(&["yerd", "--json", "exec", "php", "-v"]);
        assert!(cli.json);
    }

    #[test]
    fn which_parses_php_with_an_optional_site() {
        let cli = parse(&["yerd", "which", "php"]);
        let Command::Which { tool, site } = cli.command else {
            panic!("expected Which");
        };
        assert_eq!(tool, WhichTool::Php);
        assert_eq!(site, None);

        let cli = parse(&["yerd", "which", "php", "--site", "blog"]);
        let Command::Which { site, .. } = cli.command else {
            panic!("expected Which");
        };
        assert_eq!(site.as_deref(), Some("blog"));
    }

    /// `which` only knows how to report a binary, and Composer is a phar - so
    /// it must be rejected at parse time rather than answered misleadingly.
    #[test]
    fn which_rejects_composer() {
        assert!(Cli::try_parse_from(["yerd", "which", "composer"]).is_err());
    }

    #[test]
    fn edit_and_term_take_an_optional_site() {
        assert!(matches!(
            parse(&["yerd", "edit", "blog"]).command,
            Command::Edit { site: Some(ref s) } if s == "blog"
        ));
        assert!(matches!(
            parse(&["yerd", "edit"]).command,
            Command::Edit { site: None }
        ));
        assert!(matches!(
            parse(&["yerd", "term"]).command,
            Command::Term { site: None }
        ));
        assert!(matches!(
            parse(&["yerd", "--json", "term", "shop"]).command,
            Command::Term { site: Some(ref s) } if s == "shop"
        ));
        assert!(Cli::try_parse_from(["yerd", "term", "a", "b"]).is_err());
    }

    #[test]
    fn tunnel_install_is_no_longer_a_subcommand() {
        assert!(Cli::try_parse_from(["yerd", "tunnel", "install"]).is_err());
    }

    #[test]
    fn daemon_parses_its_three_verbs() {
        for (verb, want) in [
            ("install", DaemonAction::Install),
            ("start", DaemonAction::Start),
            ("stop", DaemonAction::Stop),
        ] {
            let cli = parse(&["yerd", "daemon", verb]);
            let Command::Daemon { action } = cli.command else {
                panic!("expected Daemon");
            };
            assert_eq!(action, want);
        }
        assert!(Cli::try_parse_from(["yerd", "daemon"]).is_err());
        assert!(Cli::try_parse_from(["yerd", "daemon", "uninstall"]).is_err());
    }

    #[test]
    fn exec_rejects_an_unknown_tool() {
        assert!(Cli::try_parse_from(["yerd", "exec", "artisan"]).is_err());
    }

    #[test]
    fn tunnel_password_parses_a_value_or_clear() {
        let cli = parse(&["yerd", "tunnel", "password", "app", "s3cret"]);
        let Command::Tunnel {
            action:
                TunnelAction::Password {
                    site,
                    password,
                    clear,
                },
        } = cli.command
        else {
            panic!("expected Tunnel Password");
        };
        assert_eq!(site, "app");
        assert_eq!(password.as_deref(), Some("s3cret"));
        assert!(!clear);

        let cli = parse(&["yerd", "tunnel", "password", "app", "--clear"]);
        let Command::Tunnel {
            action: TunnelAction::Password {
                password, clear, ..
            },
        } = cli.command
        else {
            panic!("expected Tunnel Password");
        };
        assert_eq!(password, None);
        assert!(clear);
    }

    /// Omitting both the password and `--clear` must fail rather than silently
    /// removing protection, and giving both is contradictory.
    #[test]
    fn tunnel_password_requires_exactly_one_of_value_or_clear() {
        assert!(Cli::try_parse_from(["yerd", "tunnel", "password", "app"]).is_err());
        assert!(
            Cli::try_parse_from(["yerd", "tunnel", "password", "app", "x", "--clear"]).is_err()
        );
    }

    #[test]
    fn tunnel_provider_commands_parse() {
        let cli = parse(&["yerd", "tunnel", "ngrok", "token", "--clear"]);
        assert!(matches!(
            cli.command,
            Command::Tunnel {
                action: TunnelAction::Ngrok {
                    action: NgrokAction::Token {
                        token: None,
                        clear: true
                    }
                }
            }
        ));
        let cli = parse(&["yerd", "tunnel", "ngrok", "token"]);
        assert!(matches!(
            cli.command,
            Command::Tunnel {
                action: TunnelAction::Ngrok {
                    action: NgrokAction::Token {
                        token: None,
                        clear: false
                    }
                }
            }
        ));
        let cli = parse(&["yerd", "tunnel", "default", "zrok"]);
        assert!(matches!(
            cli.command,
            Command::Tunnel {
                action: TunnelAction::Default {
                    provider: TunnelProviderArg::Zrok
                }
            }
        ));
        let cli = parse(&["yerd", "tunnel", "zrok", "enable"]);
        assert!(matches!(
            cli.command,
            Command::Tunnel {
                action: TunnelAction::Zrok {
                    action: ZrokAction::Enable { token: None }
                }
            }
        ));
    }

    #[test]
    fn tunnel_share_and_stop_take_a_provider() {
        let cli = parse(&[
            "yerd",
            "tunnel",
            "share",
            "app",
            "--provider",
            "ngrok",
            "--random-url",
        ]);
        assert!(matches!(
            cli.command,
            Command::Tunnel {
                action: TunnelAction::Share {
                    provider: Some(TunnelProviderArg::Ngrok),
                    random_url: true,
                    ..
                }
            }
        ));
        let cli = parse(&["yerd", "tunnel", "stop", "app", "--provider", "zrok"]);
        assert!(matches!(
            cli.command,
            Command::Tunnel {
                action: TunnelAction::Stop {
                    provider: Some(TunnelProviderArg::Zrok),
                    ..
                }
            }
        ));
        let cli = parse(&["yerd", "tunnel", "share", "app"]);
        assert!(matches!(
            cli.command,
            Command::Tunnel {
                action: TunnelAction::Share {
                    provider: None,
                    random_url: false,
                    ..
                }
            }
        ));
        assert!(
            Cli::try_parse_from(["yerd", "tunnel", "share", "app", "--provider", "bogus"]).is_err()
        );
    }

    #[test]
    fn tunnel_provider_commands_reject_bad_input() {
        for args in [
            &["yerd", "tunnel", "ngrok", "domain"][..],
            &[
                "yerd",
                "tunnel",
                "ngrok",
                "domain",
                "x.ngrok.app",
                "--clear",
            ][..],
            &["yerd", "tunnel", "ngrok", "token", "tok", "--clear"][..],
            &["yerd", "tunnel", "default", "bogus"][..],
        ] {
            assert!(Cli::try_parse_from(args).is_err(), "{args:?}");
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn processes_add_and_edit_parse_their_flags() {
        use crate::processes_cmd::OrDefault;
        use yerd_core::site_process::{Readiness, StopSignal};
        let cli = parse(&[
            "yerd",
            "processes",
            "add",
            "blog",
            "vite",
            "npm run dev",
            "--mode",
            "on_request",
            "--ready",
            "tcp:5173",
            "--stop-signal",
            "SIGINT",
            "--stop-grace",
            "default",
        ]);
        let Command::Processes {
            action:
                ProcessesAction::Add {
                    site,
                    name,
                    command,
                    options,
                },
        } = cli.command
        else {
            panic!("expected processes add");
        };
        assert_eq!((site.as_str(), name.as_str()), ("blog", "vite"));
        assert_eq!(command, "npm run dev");
        assert_eq!(options.mode, Some(ProcessModeArg::OnRequest));
        assert_eq!(options.ready, Some(OrDefault::Value(Readiness::Tcp(5173))));
        assert_eq!(options.stop_signal, Some(StopSignal::Int));
        assert_eq!(options.stop_grace, Some(OrDefault::Default));

        let cli = parse(&[
            "yerd",
            "processes",
            "edit",
            "blog",
            "vite",
            "--name",
            "web",
            "--command",
            "-x run",
            "--no-cwd",
            "--kind",
            "run",
        ]);
        let Command::Processes {
            action:
                ProcessesAction::Edit {
                    name,
                    new_name,
                    command,
                    no_cwd,
                    options,
                    ..
                },
        } = cli.command
        else {
            panic!("expected processes edit");
        };
        assert_eq!(name, "vite");
        assert_eq!(new_name.as_deref(), Some("web"));
        assert_eq!(command.as_deref(), Some("-x run"));
        assert!(no_cwd);
        assert_eq!(options.kind, Some(ProcessKindArg::Run));

        for args in [
            &[
                "yerd",
                "processes",
                "edit",
                "blog",
                "vite",
                "--cwd",
                "a",
                "--no-cwd",
            ][..],
            &[
                "yerd",
                "processes",
                "add",
                "blog",
                "vite",
                "x",
                "--ready",
                "http:1",
            ][..],
            &[
                "yerd",
                "processes",
                "settings",
                "blog",
                "--idle-timeout",
                "0",
            ][..],
            &["yerd", "processes", "defaults", "--reset", "bogus"][..],
        ] {
            assert!(Cli::try_parse_from(args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn processes_settings_and_defaults_accept_default_and_bare_reset() {
        use crate::processes_cmd::{OrDefault, ResetArg};
        use yerd_core::site_process::SiteProcessDefaultField;
        let cli = parse(&[
            "yerd",
            "processes",
            "settings",
            "blog",
            "--idle-timeout",
            "default",
            "--wake-on-share",
            "off",
        ]);
        let Command::Processes {
            action:
                ProcessesAction::Settings {
                    idle_timeout,
                    wake_on_shared,
                    ..
                },
        } = cli.command
        else {
            panic!("expected processes settings");
        };
        assert_eq!(idle_timeout, Some(OrDefault::Default));
        assert_eq!(wake_on_shared, Some(OrDefault::Value(false)));

        let cli = parse(&[
            "yerd",
            "processes",
            "defaults",
            "--reset",
            "--reset",
            "hold-secs",
            "--idle-minutes",
            "20",
            "--wake-on-shared",
            "false",
            "--log-max-mb",
            "25",
        ]);
        let Command::Processes {
            action:
                ProcessesAction::Defaults {
                    idle_minutes,
                    wake_on_shared,
                    log_max_mb,
                    reset,
                    ..
                },
        } = cli.command
        else {
            panic!("expected processes defaults");
        };
        assert_eq!(idle_minutes, Some(OrDefault::Value(20)));
        assert_eq!(log_max_mb, Some(OrDefault::Value(25)));
        assert_eq!(wake_on_shared, Some(OrDefault::Value(false)));
        assert_eq!(
            reset,
            vec![
                ResetArg::All,
                ResetArg::Field(SiteProcessDefaultField::HoldSecs)
            ]
        );

        let cli = parse(&[
            "yerd",
            "processes",
            "defaults",
            "--log-max-mb",
            "default",
            "--reset",
            "log-max-mb",
        ]);
        let Command::Processes {
            action: ProcessesAction::Defaults {
                log_max_mb, reset, ..
            },
        } = cli.command
        else {
            panic!("expected processes defaults");
        };
        assert_eq!(log_max_mb, Some(OrDefault::Default));
        assert_eq!(
            reset,
            vec![ResetArg::Field(SiteProcessDefaultField::LogMaxMb)]
        );

        let cli = parse(&["yerd", "processes", "defaults", "--reset"]);
        let Command::Processes {
            action: ProcessesAction::Defaults { reset, .. },
        } = cli.command
        else {
            panic!("expected processes defaults");
        };
        assert_eq!(reset, vec![ResetArg::All]);
    }
}
