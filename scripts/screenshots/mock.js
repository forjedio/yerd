/*
 * Mocked Tauri IPC for the docs screenshots, injected as an init script before
 * the GUI loads. It defines `window.__TAURI_INTERNALS__` and answers the app's
 * commands from fixtures; options come from `window.__SHOT`.
 *
 * The `gui` profile backs the general GUI shots (overview, sites, PHP, services,
 * mail, share, settings, doctor): a fuller environment than the Insights and
 * site-process shots use, closer to the docs' original screenshots.
 *
 * `daemon: "down"` keeps the daemon unreachable after a first two non-unreachable
 * status errors (so App.vue skips its auto-start); `onboarding: true` keeps it
 * unreachable on a never-set-up machine until start_daemon is called.
 *
 * `worktrees: true` (with `gui`) adds three git worktrees of acme-shop, a kept
 * database and the worktree commands; without it `list_worktrees` answers as an
 * older daemon would, so Settings shows no Git worktrees group.
 *
 * Unanswered commands log `unmocked: <cmd> <args>` at debug level; the harness
 * reports those as warnings.
 *
 * `QR_ROWS` holds each LAN URL's QR modules as hex rows (25 wide), generated with
 * the qrcode crate at EcLevel::M as the bridge renders them, so the codes scan.
 */
(() => {
  const shot = globalThis.__SHOT || {};
  const theme = shot.theme || "dark";
  const recording = shot.recording !== false;
  const insightsSite = shot.site || "acme";

  const report = {
    daemon_pid: 3557, uptime_secs: 17940, daemon_rss_bytes: 40000000, tld: "test",
    http: { requested: 80, bound: 80, fell_back: false }, https: { requested: 443, bound: 443, fell_back: false },
    dns_addr: "127.0.0.1:5353",
    ca: { path: "/ca.pem", fingerprint: "x", trusted_system: true, trusted_php: true },
    resolver_installed: true, default_php: "8.4",
    php: [
      { version: "8.4", installed_patch: "8.4.15", state: "running", pid: 2, listen: "x", rss_bytes: 1, update_available: null },
      { version: "8.5", installed_patch: "8.5.0", state: "running", pid: 3, listen: "x", rss_bytes: 1, update_available: null },
    ],
    sites: { parked: 0, linked: 12, secured: 12 }, load_avg: [100, 100, 100], daemon_version: "2.x.x",
    services: [],
    mail: { enabled: true, port: 1025, listening: true, count: 5, unread: 2 },
    shared_sites: 1,
    boot_id: 1, symlink_protection: true, mcp_enabled: false,
    language: shot.lang ?? "en",
    ...(shot.lan ? { lan_enabled: true, lan_ip: "192.168.1.42", lan_setup_bound: true } : {}),
  };
  const site = (name, php, framework, extra = {}) => ({
    name, document_root: `/Users/dev/Sites/${name}`, php, secure: true, kind: "linked", framework,
    ...(framework === "laravel" ? { web_subpath: "public", is_laravel: true, uses_front_controller: true } : {}),
    ...extra,
  });
  let sites = [
    site("acme", "8.4", "laravel", { favourite: true }),
    site("acme-api", "8.4", "laravel"),
    site("acme-shop", "8.4", "laravel"),
    site("api", "8.4", "laravel"),
    site("blog", "8.3", "wordpress"),
    site("crm", "8.4", "laravel", { favourite: true }),
    site("docs", "8.4", "laravel"),
    site("invoicing", "8.5", "laravel"),
    site("marketing", "8.4", "wordpress"),
    site("portal", "8.5", "laravel"),
    site("storefront", "8.4", "laravel_rust"),
    site("status", "8.4", null),
    site("wiki", "8.4", null),
  ];

  const MIN = 60_000;
  const BASE = new Date(2026, 10, 27, 10, 5).getTime();
  const NOW = BASE + 58 * MIN + 20_000;
  if (shot.toolUpdates) Object.assign(report, { tool_updates: 1, tools_checked_at: Math.floor(NOW / 1000) - 7200 });

  const dumpEvents = (() => {
    const out = [];
    let id = 0;
    let req = 0;
    const file = (rel) => `/Users/dev/Sites/acme/${rel}`;
    const request = (t, method, uri, status, ms, cards, s = "acme") => {
      req += 1;
      const rid = `req-${String(req).padStart(4, "0")}`;
      for (const [i, c] of cards.entries()) {
        id += 1;
        out.push({ id, category: c.category, ts_ms: t + i * 7, site: s, request_id: rid, payload: c.payload });
      }
      id += 1;
      out.push({ id, category: "request", ts_ms: t + ms, site: s, request_id: rid, payload: { method, uri, status, duration_ms: ms, ip: "127.0.0.1" } });
    };
    const q = (sql, time_ms, row_count, rel, line) => ({ category: "query", payload: { sql, time_ms, row_count, connection: "pgsql", file: file(rel), line } });
    request(NOW - 160_000, "GET", "/login", 200, 64, [
      { category: "view", payload: { name: "auth.login", file: file("app/Http/Controllers/Auth/LoginController.php"), line: 21 } },
    ]);
    request(NOW - 150_000, "POST", "/login", 302, 122, [
      q(`select * from "users" where "email" = 'admin@example.test' limit 1`, 2.84, 1, "app/Http/Controllers/Auth/LoginController.php", 34),
      { category: "log", payload: { level: "info", message: "User signed in", context: { user_id: 7 }, file: file("app/Http/Controllers/Auth/LoginController.php"), line: 41 } },
    ]);
    request(NOW - 120_000, "GET", "/cart", 200, 71, [
      q(`select * from "carts" where "user_id" = 7 limit 1`, 1.12, 1, "app/Http/Controllers/CartController.php", 19),
      q(`select * from "products"`, 18.9, 1240, "app/Http/Controllers/CartController.php", 23),
      { category: "view", payload: { name: "cart.index", file: file("app/Http/Controllers/CartController.php"), line: 31 } },
    ]);
    request(NOW - 95_000, "POST", "/checkout", 500, 512, [
      q(`select count(*) as aggregate from "orders" where "status" = 'pending' and "created_at" > '2026-11-27 10:00:00'`, 182.4, 1, "app/Actions/Checkout/ReserveStock.php", 58),
      { category: "log", payload: { level: "error", message: "Stock reservation failed", context: { order: 1043, sku: "TEE-BLK-M" }, file: file("app/Actions/Checkout/ReserveStock.php"), line: 71 } },
    ]);
    request(NOW - 70_000, "GET", "/dashboard", 200, 92, [
      { category: "cache", payload: { event: "hit", key: "team:7:settings", file: file("app/Support/Settings.php"), line: 31 } },
      q(`select * from "orders" where "team_id" = 7 order by "created_at" desc limit 10`, 3.4, 10, "app/Http/Controllers/DashboardController.php", 18),
      { category: "dump", payload: { value_text: 'array:3 [\n  "open" => 12\n  "paid" => 148\n  "refunded" => 3\n]', file: file("app/Http/Controllers/DashboardController.php"), line: 24 } },
      { category: "view", payload: { name: "dashboard.index", file: file("app/Http/Controllers/DashboardController.php"), line: 30 } },
    ]);
    request(NOW - 40_000, "GET", "/orders/1042", 200, 318, [
      { category: "cache", payload: { event: "hit", key: "team:7:settings", file: file("app/Support/Settings.php"), line: 31 } },
      q(`select * from "orders" where "id" = 1042 limit 1`, 9.6, 1, "app/Http/Controllers/OrderController.php", 36),
      { category: "dump", payload: { value_text: 'App\\Models\\Order {#1042\n  id: 1042\n  status: "paid"\n  total: 12900\n  currency: "EUR"\n}', file: file("app/Http/Controllers/OrderController.php"), line: 38 } },
      q(`select * from "order_items" where "order_id" = 1042`, 3.4, 6, "app/Http/Controllers/OrderController.php", 42),
      { category: "job", payload: { name: String.raw`App\Jobs\SyncOrderToErp`, connection: "redis", status: "queued", file: file("app/Http/Controllers/OrderController.php"), line: 47 } },
      { category: "view", payload: { name: "orders.show", file: file("app/Http/Controllers/OrderController.php"), line: 49 } },
    ]);
    request(NOW - 30_000, "GET", "/", 200, 40, [
      { category: "view", payload: { name: "welcome" } },
    ], "blog");
    return out;
  })();
  const dumpCounts = { dumps: 2, queries: 8, jobs: 1, views: 6, requests: 7, logs: 2, cache: 2, http: 0 };
  const dumpsStatus = {
    type: "dumps_status", enabled: true, port: 2304, running: true, persist: true,
    extensions: [
      { version: "7.4", present: false, legacy: true },
      { version: "8.3", present: true },
      { version: "8.4", present: true },
      { version: "8.5", present: false },
    ],
    counts: dumpCounts,
    features: { dumps: true, queries: true, jobs: true, views: true, requests: true, logs: true, cache: true, http: false },
  };

  const emptyOverview = (f) => {
    const o = f.overviewFixture();
    return {
      ...o,
      kpis: { ...o.kpis, requests: 0, per_minute: 0, static_skipped: 0, failed_pct: 0, s5xx: 0, s4xx: 0, queries_avg: 0, queries_max: 0 },
      cold: 0, series: [], breakdown: [], routes: [], queries: [], issues: [],
    };
  };

  const GAP_MINUTES = new Set([44, 45, 46, 47, 52, 53]);
  const withGaps = (o) => ({
    ...o,
    series: o.series.map((p, i) => (GAP_MINUTES.has(i) ? { t_ms: p.t_ms, count: 0, errors: 0 } : p)),
  });
  const richDetail = (d) => ({
    ...d,
    lifecycle: { booted_us: 2_400, controller_us: 17_800, handled_us: 255_000 },
    issues: [
      ...d.issues,
      { kind: "duplicate", key: "0000000000000002", event_indices: [1], count: 2, time_ms: 9.6, file: "/Users/dev/Sites/acme/app/Http/Middleware/LoadTeam.php", line: 31, hint: "" },
      { kind: "too_many_queries", key: "0000000000000003", event_indices: [], count: 52, time_ms: 201, hint: "" },
    ],
  });

  const builtInProcessDefaults = {
    idle_minutes: 15, hold_secs: 30, failure_cooldown_secs: 10, run_timeout_secs: 600,
    alive_secs: 3, stop_grace_secs: 10, wake_on_shared: true, log_max_mb: 10,
  };
  const proc = (spec, state, extra = {}) => ({
    spec: { kind: "daemon", mode: "on_request", stop_signal: "term", ...spec },
    state, restarts: 0, stop_grace_secs: spec.stop_grace_secs ?? 10, ...extra,
  });
  const siteProcesses = [
    {
      site: "acme-shop", idle_timeout_minutes: 15, wake_on_shared: true, phase: "ready",
      processes: [
        proc({ name: "migrate", command: "php artisan migrate --force", kind: "run" }, "exited", { exit_code: 0 }),
        proc({ name: "vite", command: "npm run dev", readiness: { file: "public/hot" } }, "running", { pid: 48213 }),
        proc({ name: "horizon", command: "php artisan horizon" }, "running", { pid: 48231 }),
        proc({ name: "schedule", command: "php artisan schedule:work", mode: "manual" }, "stopped"),
      ],
    },
  ];
  const rustCommand = "[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev";
  siteProcesses.push({
    site: "storefront", idle_timeout_minutes: 30, wake_on_shared: true, phase: "ready",
    processes: [
      proc({ name: "laravel-rust", command: rustCommand, readiness: { tcp: 8100 } }, "running", { pid: 51877 }),
    ],
  });
  const rustLog = [
    "[server] [nodemon] starting `cargo run`",
    "[vite]   VITE+ v8.3.8001  ready in 286 ms",
    "[vite]   ➜  Local:   http://localhost:5173/",
    "[server]    Compiling laravel-rust v0.1.4",
    "[server]    Compiling app v0.1.0 (/Users/dev/Sites/storefront)",
    "[server]     Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 42s",
    "[server]      Running `target/debug/app`",
    "[server] 2026-11-27T11:01:12Z  INFO laravel::server: listening on 127.0.0.1:8100",
    "[queue]  2026-11-27T11:01:13Z  INFO laravel::queue: worker started queue=default",
    "[server] GET     200  /  12.4ms",
    "[server] GET     200  /products  18.9ms",
    "[server] POST    302  /cart  9.1ms",
  ];
  let createPolls = 0;
  const goCreateLog = [
    "$ laravel new orders --go",
    "Creating a \"laravel/go\" project at \"./orders\"",
    "Installing dependencies from lock file",
    "added 198 packages in 8s",
    "go: downloading go.laravel.com v0.2.0",
    "go: downloading github.com/jackc/pgx/v5 v5.7.6",
    "go: downloading modernc.org/sqlite v1.40.1",
    "go: downloading github.com/air-verse/air v1.63.0",
  ];
  const laravelCreateLog = [
    "  - Locking laravel/fortify (v1.31.1)",
    "  - Locking laravel/framework (v12.38.1)",
    "  - Locking pestphp/pest (v4.1.3)",
    "Writing lock file",
    "Installing dependencies from lock file (including require-dev)",
    "Package operations: 112 installs, 0 updates, 0 removals",
    "  - Downloading laravel/framework (v12.38.1)",
    "  - Installing laravel/framework (v12.38.1): Extracting archive",
  ];
  const wordpressCreateLog = [
    "Creating database wp_journal on MySQL 8.4.5",
    "Database wp_journal created",
    "Downloading WordPress 6.8.3 (en_US)...",
    "md5 hash verified: 5c4f2b1f0a7e1c2d8a9b3c6d7e8f9a01",
    "Success: WordPress downloaded.",
    "Success: Generated 'wp-config.php' file.",
  ];
  const tinkerLog = [
    String.raw`Illuminate\Support\Collection^ {#6431`,
    "  #items: array:3 [",
    '    "paid" => 18',
    '    "pending" => 4',
    '    "refunded" => 1',
    "  ]",
    "  #escapeWhenCastingToString: false",
    "}",
  ];
  const rustCreateLog = [
    "Downloading the Laravel CLI 0.5.0",
    "$ laravel new orders --rust",
    "Creating a \"laravel/rust\" project at \"./orders\"",
    "Installing dependencies from lock file",
    "added 214 packages in 9s",
    "   Compiling proc-macro2 v1.0.101",
    "   Compiling serde v1.0.228",
    "   Compiling tokio v1.48.0",
    "   Compiling hyper v1.7.0",
    "   Compiling axum v0.8.6",
    "   Compiling sqlx-core v0.8.6",
    "   Compiling laravel-rust v0.1.4",
  ];
  const createLogs = new Map([["laravel", laravelCreateLog], ["wordpress", wordpressCreateLog], ["go", goCreateLog]]);
  const createLog = createLogs.get(shot.createFramework) ?? rustCreateLog;
  const worktreeLog = [
    "$ git worktree add -b feature/reports acme-shop-feature-reports develop",
    "Preparing worktree (new branch 'feature/reports')",
    "HEAD is now at 4c1f9a2 Add the order export",
    "$ composer install --no-interaction",
    "Installing dependencies from lock file (including require-dev)",
    "Package operations: 112 installs, 0 updates, 0 removals",
    "  - Installing laravel/framework (v12.38.1): Extracting archive",
    "  - Installing pestphp/pest (v4.1.3): Extracting archive",
  ];
  const viteLog = [
    "> dev",
    "> vite",
    "",
    "  VITE v7.1.4  ready in 412 ms",
    "",
    "  ➜  Local:   http://localhost:5173/",
    "  ➜  Network: use --host to expose",
    "",
    "  LARAVEL v12.28.1  plugin v2.0.1",
    "",
    "  ➜  APP_URL: https://acme-shop.test",
    "11:01:42 [vite] (client) hmr update /resources/js/pages/Checkout.vue",
    "11:02:05 [vite] (client) hmr update /resources/css/app.css",
    "11:02:58 [vite] (client) page reload resources/views/layouts/app.blade.php",
  ];

  const svc = (service, display_name, version, port, extra = {}) => ({
    service, display_name, installed_versions: [version], selected_version: version,
    state: "running", pid: 40000 + (port % 1000), listen: `127.0.0.1:${port}`, port,
    enabled: true, supports_databases: false, type_id: service, ...extra,
  });
  let services = [
    svc("mysql", "MySQL", "8.4.7", 3306, { supports_databases: true, supports_overrides: true }),
    svc("redis", "Redis", "8.2.3", 6379, { supports_overrides: true }),
    svc("meilisearch", "Meilisearch", "1.26.0", 7700),
    ...(shot.mongoInstalled === false ? [] : [svc("mongodb", "MongoDB", "8.0.38", 27017)]),
  ];
  report.services = services;

  const gui = shot.gui === true;
  const DAY = 86_400;
  const NOW_S = Math.floor(NOW / 1000);
  let groups = { order: [], members: {} };
  let tunnels = [];
  const worktreeParent = "acme-shop";
  const worktreeFixtures = shot.worktrees ? [
    {
      label: "feature-checkout", branch: "feature/checkout", state: "ready", created_by_yerd: true,
      database: { service: "mysql", name: "acme_shop_feature_checkout" },
    },
    { label: "fix-invoice-totals", branch: "fix/invoice-totals", state: "failed", created_by_yerd: true, failure: "Migrating" },
    {
      label: "agent-search", branch: "agent/search", state: "needs_setup", created_by_yerd: false,
      path: "/Users/dev/Code/worktrees/acme-shop-agent-search",
    },
  ].map((w) => ({
    path: `/Users/dev/Sites/${worktreeParent}/${worktreeParent}-${w.label}`, ...w,
    parent: worktreeParent, site: `${worktreeParent}-${w.label}`, domain: `${w.label}.${worktreeParent}.test`,
  })) : [];
  const keptWorktreeDatabases = [
    { parent: worktreeParent, branch: "feature/search", database: { service: "mysql", name: "acme_shop_feature_search" } },
  ];
  let worktreeLocation = "inside";
  const worktreeSite = ({ site: name, path, domain, label, failure, ...worktree }, i) => site(name, "8.4", "laravel", {
    document_root: path, primary_domain: domain, added_at: NOW_S - (3 - i) * 3600, worktree,
  });
  const applyGuiProfile = () => {
    const parkedSite = (name, php, framework, extra = {}) => site(name, php, framework, { kind: "parked", ...extra });
    sites = [
      parkedSite("acme-shop", "8.4", "laravel", {
        favourite: true, added_at: NOW_S - 40 * DAY,
        primary_domain: "acme-shop.test",
        domains: ["acme-shop.test", "shop.test", "admin.acme-shop.test", "*.acme-shop.test"],
      }),
      parkedSite("crm", "8.4", "laravel", { favourite: true, added_at: NOW_S - 30 * DAY }),
      site("invoicing", "8.4", "laravel", { favourite: true, document_root: "/Users/dev/Code/invoicing", added_at: NOW_S - 20 * DAY }),
      parkedSite("portal", "8.4", "symfony", { web_subpath: "public", uses_front_controller: true, added_at: NOW_S - 12 * DAY }),
      parkedSite("api", "8.4", "laravel", { favourite: true, added_at: NOW_S - 9 * DAY }),
      parkedSite("blog", "8.3", "wordpress", { favourite: true, is_wordpress: true, wp_auto_login: true, wp_auto_login_user: "alex", added_at: NOW_S - 6 * DAY }),
      parkedSite("docs", "8.4", "statamic", { secure: false, web_subpath: "public", uses_front_controller: true, added_at: NOW_S - 4 * DAY }),
      parkedSite("marketing", "8.3", "wordpress", { is_wordpress: true, added_at: NOW_S - 2 * DAY }),
      parkedSite("status-page", "8.4", null, { secure: false, uses_front_controller: false, added_at: NOW_S - DAY }),
      site("legacy-app", "7.4", null, { secure: false, document_root: "/Users/dev/Code/legacy-app", added_at: NOW_S - 50 * DAY }),
    ];
    groups = { order: ["Client work"], members: { "acme-shop": "Client work", crm: "Client work", invoicing: "Client work", portal: "Client work" } };
    sites.push(...worktreeFixtures.map(worktreeSite));
    report.sites = { parked: 9, linked: 1 + worktreeFixtures.length, secured: 7 + worktreeFixtures.length };
    report.default_php = "8.4";
    report.php = [
      { version: "7.4", installed_patch: "7.4.33", state: "stopped", pid: null, listen: null, rss_bytes: null, update_available: null },
      { version: "8.3", installed_patch: "8.3.27", state: "running", pid: 5, listen: "x", rss_bytes: 34_300_000, update_available: "8.3.28" },
      { version: "8.4", installed_patch: "8.4.14", state: "running", pid: 2, listen: "x", rss_bytes: 39_100_000, update_available: null },
    ];
    services = [
      svc("mysql", "MySQL", "8.4.5", 3306, { supports_databases: true, supports_overrides: true, pid: 7306 }),
      svc("postgres", "PostgreSQL", "17.5", 5432, { supports_databases: true, supports_overrides: true, state: "stopped", pid: null, listen: null }),
      svc("redis", "Redis (Valkey)", "8.1.1", 6379, { supports_overrides: true }),
      svc("meilisearch", "Meilisearch", "1.15.2", 7700),
      svc("reverb:acme-shop", "Reverb", "1.6.0", 8080, { type_id: "reverb", site: "acme-shop", installed_versions: [], selected_version: null }),
    ];
    if (shot.newEngines) {
      services.splice(
        4, 0,
        svc("clickhouse", "ClickHouse", "26.8.78.4", 8123, { supports_databases: true, supports_overrides: true, secondary_port: 9000 }),
        svc("elasticsearch", "Elasticsearch", "9.6.0", 9200, { supports_overrides: true }),
      );
    }
    if (shot.serviceUpdates) {
      services[0].update_available = "8.4.13.1";
      report.service_updates = 1;
    }
    report.services = services;
    report.shared_sites = 1;
    report.mail = { enabled: true, port: 2525, listening: true, count: 6, unread: 2 };
    tunnels = [{ site: "blog", kind: "quick", state: "running", url: "https://quiet-river-4821.trycloudflare.com" }];
    if (shot.shares) {
      report.shared_sites = 5;
      tunnels = [
        { site: "acme-shop", kind: "quick", state: "running", provider: "cloudflare", url: "https://quiet-harbor-lantern-sheets.trycloudflare.com", protected: true },
        { site: "acme-shop", kind: "quick", state: "running", provider: "ngrok", url: "https://7c2e-203-0-113-42.ngrok-free.app", protected: true },
        { site: "blog", kind: "quick", state: "running", provider: "cloudflare", url: "https://amber-forest-relay-notes.trycloudflare.com" },
        { site: "invoicing", kind: "quick", state: "running", provider: "zrok", url: "https://k3x9p2m7q1ab.share.zrok.io" },
        { site: "yerd-alex", kind: "named", state: "running", provider: "cloudflare", hostname: "yerd-alex" },
      ];
    }
    if (shot.settings) {
      report.port_redirect = true;
      report.http = { requested: 8080, bound: 8080, fell_back: false };
      report.https = { requested: 8443, bound: 8443, fell_back: false };
      report.mcp_enabled = true;
    }
    if (shot.permissions) {
      report.ca.trusted_system = false;
      report.resolver_installed = false;
    }
  };
  if (gui) applyGuiProfile();
  const cloudflaredStatus = gui
    ? { installed: true, version: "2026.10.0", source: "managed", logged_in: true }
    : { installed: true, version: "2025.11.1", source: "managed", logged_in: false };
  const tunnelProviders = {
    type: "tunnel_providers",
    default_provider: "cloudflare",
    providers: [
      { provider: "cloudflare", readiness: "ready", version: "2026.10.0", source: "managed", configured: true, domain: "acme-dev.com" },
      { provider: "ngrok", readiness: "ready", version: "3.39.13", source: "managed", configured: true, authtoken_hint: "2XF8••••••••••••••••Qm4d", domain: "acme-demo.ngrok-free.app" },
      { provider: "zrok", readiness: "ready", version: "2.0.11", source: "managed", configured: true },
    ],
  };
  const namedTunnels = {
    type: "named_tunnels",
    tunnels: [{ name: "yerd-alex", uuid: "6f1c2a9e-4b7d-4e2a-9c51-0d3e8b7a2f14" }],
    sites: shot.shares ? [{ site: "api", hostname: "api.acme-dev.com" }, { site: "crm", hostname: "crm.acme-dev.com", protected: true }] : [],
    zone: "acme-dev.com",
  };
  const guiLog = [
    "2026-11-27T05:49:00Z  INFO yerd_gui: Yerd 2.x.x starting (macOS 15.6, aarch64)",
    "2026-11-27T05:49:00Z  INFO yerd_gui::tray: tray icon ready (variant auto)",
    "2026-11-27T05:49:00Z  INFO yerd_gui::autostart: daemon login item enabled (approved)",
    "2026-11-27T05:49:00Z  INFO yerd_gui::ipc: connected to yerdd 2.x.x (protocol 1)",
    "2026-11-27T05:49:00Z  INFO yerd_gui::forward: port forwarder healthy (80 -> 8080, 443 -> 8443)",
    "2026-11-27T06:58:00Z  INFO yerd_gui::commands: open_in_browser https://acme-shop.test",
    "2026-11-27T08:02:00Z  INFO yerd_gui::commands: open_site_in_editor acme-shop (phpstorm)",
    "2026-11-27T08:54:00Z  INFO yerd_gui::update: checked stable channel: up to date (2.x.x)",
    "2026-11-27T09:02:00Z  INFO yerd_gui::commands: secure_site docs",
    "2026-11-27T09:03:00Z  INFO yerd_gui::commands: open_in_browser https://docs.test",
    "2026-11-27T09:27:00Z  INFO yerd_gui::commands: create_database acme_shop_testing (mysql)",
    "2026-11-27T09:49:00Z  INFO yerd_gui::windows: opened mails window",
    "2026-11-27T09:50:00Z  INFO yerd_gui::commands: open_in_browser https://api.test/horizon",
    "2026-11-27T10:03:00Z  INFO yerd_gui::commands: set_site_php legacy-app 7.4",
    "2026-11-27T10:04:00Z  INFO yerd_gui::commands: start_php_pool 7.4",
    "2026-11-27T10:18:00Z  INFO yerd_gui::commands: restart_service redis",
    "2026-11-27T10:25:00Z  INFO yerd_gui::update: checked stable channel: up to date (2.x.x)",
    "2026-11-27T10:27:00Z  INFO yerd_gui::commands: get_gui_logs",
  ];
  const diagnosticsJson = JSON.stringify({
    schema: 1, generatedAtUnix: 1795516202, appVersion: "2.x.x", hostOs: "macos", arch: "aarch64",
    daemonReachable: true, serviceManager: "launchd (SMAppService)", serviceStatus: "state = running, pid = 3557",
    pendingApproval: false, translocated: false, daemonRegisteredVersion: "2.x.x", daemonVersionConflict: null,
    paths: {
      config: "/Users/alex/.yerd/config", data: "/Users/alex/.yerd", state: "/Users/alex/.yerd/state",
      cache: "/Users/alex/Library/Caches/yerd", runtime: "/Users/alex/.yerd/run", socket: "/Users/alex/.yerd/run/yerdd.sock",
      socketExists: true, yerdd: "/Applications/Yerd.app/Contents/MacOS/yerdd",
      guiLog: "/Users/alex/Library/Logs/yerd/yerd-gui.log", daemonLog: "/Users/alex/.yerd/logs/yerdd.log",
      spawnLog: "/Users/alex/.yerd/logs/yerdd-spawn.log",
    },
    services: { mysql: { version: "8.4.5", port: 3306, enabled: true }, redis: { version: "8.1.1", port: 6379, enabled: true } },
    recentErrors: [],
  }, null, 2);
  const nodeReleases = [
    { version: "24.11.1", lts: true, codename: "Krypton", default: true, uninstall_blocked: false },
    { version: "22.21.0", lts: true, codename: "Jod", default: false, uninstall_blocked: false },
  ];
  const phpVersions = {
    type: "php_versions", installed: ["7.4", "8.3", "8.4"], default: "8.4",
    updates: [{ version: "8.3", installed: "8.3.27", latest: "8.3.28" }],
    settings: {
      memory_limit: "512M", upload_max_filesize: "64M", post_max_size: "64M", max_execution_time: "120",
      max_input_time: "60", error_reporting: "E_ALL", max_file_uploads: "20", display_errors: "",
    },
    version_settings: {
      "8.4": { memory_limit: "1G", upload_max_filesize: "256M", post_max_size: "256M" },
      "8.3": { memory_limit: "1G" },
      "7.4": { memory_limit: "256M" },
    },
    directives: { "8.4": { "apc.shm_size": "128M", "opcache.enable": "1" } },
    pool: { "8.4": { max_children: "32" } },
    ffi_versions: ["8.3", "8.4"],
    xdebug: { "8.4": { enabled: true, modes: ["debug", "develop"], start: "trigger" } },
    xdebug_versions: ["8.3", "8.4"],
  };
  const phpExtensions = {
    "8.4": [
      { name: "excimer", path: "/Users/dev/.local/lib/php/8.4/excimer.so", zend: false, present: true },
      { name: "scrypt", path: "/opt/homebrew/lib/php/pecl/20240924/scrypt.so", zend: false, present: true },
    ],
    "8.3": [{ name: "scrypt", path: "/opt/homebrew/lib/php/pecl/20230831/scrypt.so", zend: false, present: true }],
  };
  const guiTools = [
    { id: "composer", display_name: "Composer", installed: true, version: "2.8.12", update_available: "2.9.1", binaries: ["composer"] },
    { id: "laravel", display_name: "Laravel installer", installed: true, version: "5.20.0", binaries: ["laravel"] },
    { id: "wp-cli", display_name: "WP-CLI", installed: true, version: "2.12.0", binaries: ["wp"] },
    { id: "cloudflared", display_name: "cloudflared", installed: true, version: "2026.10.0", binaries: ["cloudflared"] },
    { id: "ngrok", display_name: "ngrok", installed: true, version: "3.39.13", binaries: ["ngrok"] },
    { id: "zrok", display_name: "zrok", installed: true, version: "2.0.11", binaries: ["zrok2"] },
    { id: "adminer", display_name: "Adminer", installed: true, version: "6.3.2", binaries: [], web_tool: { domain: "adminer.test", conflict: null } },
    { id: "bun", display_name: "Bun", installed: false, external: true, external_path: "/opt/homebrew/bin/bun", version: "1.3.2", binaries: ["bun", "bunx"] },
    { id: "pnpm", display_name: "pnpm", installed: false, version: null, binaries: ["pnpm", "pnpx"] },
  ];
  const nodeSite = (name) => {
    if (name === "api") return { site: name, preference: "24", project_file: { kind: "nvmrc", selector: "22" }, effective: "22.21.0", source: "nvmrc" };
    if (name === "crm") return { site: name, preference: "22", effective: "22.21.0", source: "site" };
    if (name === "legacy-app") return { site: name, project_file: { kind: "nvmrc", selector: "18" }, source: "nvmrc", error: "Node 18 is not installed", missing: "18" };
    return { site: name, effective: "24.11.1", source: "default" };
  };
  const toolLog = [
    "Fetching the latest Composer release",
    "Downloading composer.phar: 3.1 MB",
    "Verifying SHA-256 checksum",
    "Checksum OK (composer 2.9.1)",
    "Installing into ~/.yerd/tools/composer/2.9.1",
    "Linking composer into ~/.yerd/bin",
    "Rebuilding the Laravel installer against Composer 2.9.1",
    "  - Locking laravel/installer (v5.20.0)",
    "  - Installing symfony/console (v7.3.6)",
    "  - Installing laravel/prompts (v0.3.7)",
  ];
  const guiDatabases = [
    "acme_shop", "acme_shop_test_1", "acme_shop_test_2", "acme_shop_test_3", "acme_shop_test_4",
    "api", "api_test_1", "api_test_2", "crm", "invoicing", "invoicing_test_1",
    "blog", "marketing", "portal", "legacy_app",
  ].map((name) => ({ name }));
  const serviceOverrides = {
    mysql: { max_allowed_packet: "256M", max_connections: "500", sql_mode: "STRICT_TRANS_TABLES,NO_ZERO_DATE" },
    clickhouse: { max_concurrent_queries: "50", max_server_memory_usage: "4294967296" },
    elasticsearch: { "action.destructive_requires_name": "false", "cluster.routing.allocation.disk.threshold_enabled": "false" },
  };
  const mysqlLog = [
    "2026-11-24T06:21:04.741Z 0 [System] [MY-011323] [Server] X Plugin ready for connections. Socket: /tmp/yerd-mysqlx.sock",
    "2026-11-24T06:21:04.742Z 0 [System] [MY-010931] [Server] /Users/dev/.yerd/services/mysql/8.4.5/bin/mysqld: ready for connections. Version: '8.4.5'  socket: '/tmp/yerd-mysql.sock'  port: 3306  MySQL Community Server - GPL.",
    "2026-11-24T09:12:37.554Z 48 [Warning] [MY-013360] [Server] Plugin mysql_native_password reported: ''mysql_native_password' is deprecated and will be removed in a future release.'",
    "2026-11-24T09:58:02.019Z 112 [ERROR] [MY-013183] [InnoDB] Lock wait timeout exceeded; try restarting transaction (table `acme_shop`.`orders`)",
    "2026-11-24T10:04:41.880Z 0 [System] [MY-010116] [Server] Received SIGHUP from pid 3557, reloading privileges",
    "2026-11-24T10:22:15.306Z 131 [Note] [MY-010914] [Server] Aborted connection 131 to db: 'crm' user: 'root' host: 'localhost' (Got an error reading communication packets).",
    "2026-11-24T10:29:51.774Z 0 [System] [MY-013172] [Server] Received SHUTDOWN from user <via user signal>. Shutting down mysqld (Version: 8.4.5).",
    "2026-11-24T10:29:53.102Z 0 [System] [MY-010116] [Server] mysqld (mysqld 8.4.5) starting as process 7306",
    "2026-11-24T10:29:53.811Z 0 [System] [MY-010931] [Server] ready for connections. Version: '8.4.5'  socket: '/tmp/yerd-mysql.sock'  port: 3306  MySQL Community Server - GPL.",
  ];
  const MAIL_DAY = Math.floor(new Date(2026, 10, 27).getTime() / 1000);
  const at = (h, m, dayOffset = 0) => MAIL_DAY + dayOffset * 86_400 + h * 3600 + m * 60;
  const guiMails = [
    { id: "m1", from: "Acme Shop <orders@acme-shop.test>", to: ["jamie.rivera@example.com"], subject: "Your order #AC-10482 is confirmed", date_epoch: at(10, 28), read: false, site: "acme-shop" },
    { id: "m2", from: "CRM <no-reply@crm.test>", to: ["sam.taylor@example.com"], subject: "Reset your password", date_epoch: at(10, 16), read: false, site: "crm" },
    { id: "m3", from: "Invoicing <billing@invoicing.test>", to: ["accounts@northwind.example"], subject: "Invoice INV-2048 is due in 3 days", date_epoch: at(9, 38), read: true, site: "invoicing" },
    { id: "m4", from: "Acme Shop <hello@acme-shop.test>", to: ["jamie.rivera@example.com"], subject: "Welcome to Acme Shop, Jamie", date_epoch: at(8, 55), read: true, site: "acme-shop" },
    { id: "m5", from: "API <security@api.test>", to: ["dev-team@example.com"], subject: "A new personal access token was created", date_epoch: at(16, 40, -1), read: true, site: "api" },
    { id: "m6", from: "Blog <wordpress@blog.test>", to: ["editor@example.com"], subject: "[Blog] New comment on \"Shipping faster with Yerd\"", date_epoch: at(14, 12, -1), read: true, site: "blog" },
  ];
  const orderHtml = `<!doctype html><html><body style="margin:0;background:#f4f4f5;font-family:-apple-system,Helvetica,Arial,sans-serif">
<div style="max-width:560px;margin:24px auto;background:#fff;border-radius:12px;overflow:hidden">
<div style="background:#f26a1b;color:#fff;padding:18px 24px;display:flex;justify-content:space-between;align-items:center"><strong style="font-size:18px">Acme Shop</strong><span style="font-size:12px">Order #AC-10482</span></div>
<div style="padding:24px"><span style="background:#dcfce7;color:#166534;font-size:11px;padding:4px 8px;border-radius:999px">Payment received</span>
<h1 style="font-size:22px;margin:14px 0 6px">Thanks for your order, Jamie!</h1>
<p style="color:#52525b;font-size:13px;line-height:1.5">We're packing your items now. You'll get another email with tracking details as soon as your parcel is on its way.</p>
<img src="https://mail.acme-analytics.io/open/AC-10482.gif" width="1" height="1" alt="">
<table style="width:100%;border-collapse:collapse;font-size:13px;margin-top:12px">
<tr><td style="padding:10px 0"><strong>Enamel Camp Mug</strong><br><span style="color:#71717a">Ember orange · Qty 2</span></td><td style="text-align:right"><strong>£24.00</strong></td></tr>
<tr><td style="padding:10px 0"><strong>Everyday Organic Tee</strong><br><span style="color:#71717a">Ocean blue · M · Qty 1</span></td><td style="text-align:right"><strong>£28.00</strong></td></tr>
<tr><td style="padding:10px 0"><strong>Single Origin Beans</strong><br><span style="color:#71717a">Colombia · 500g · Qty 1</span></td><td style="text-align:right"><strong>£14.50</strong></td></tr>
</table></div></div></body></html>`;
  const resetHtml = `<!doctype html><html><body style="margin:0;background:#f4f4f5;font-family:-apple-system,Helvetica,Arial,sans-serif">
<div style="max-width:480px;margin:32px auto;background:#fff;border-radius:12px;border-top:4px solid #7c3aed;padding:28px 24px">
<p style="color:#7c3aed;font-weight:600;margin:0 0 14px">CRM</p><h1 style="font-size:22px;margin:0 0 10px">Reset your password</h1>
<p style="color:#3f3f46;font-size:14px;line-height:1.5">We received a request to reset the password for your account. This link expires in 60 minutes. If you didn't ask for this, you can ignore this email.</p>
<a style="display:inline-block;margin-top:8px;background:#7c3aed;color:#fff;padding:10px 18px;border-radius:6px;text-decoration:none;font-weight:600">Reset password</a></div></body></html>`;
  const welcomeHtml = `<!doctype html><html><head><style>
body{margin:0;background:#f4f4f5;font-family:-apple-system,Helvetica,Arial,sans-serif;color:#18181b}
.card{max-width:520px;margin:28px auto;background:#fff;border-radius:12px;padding:28px 26px}
.brand{color:#f26a1b;font-weight:700;margin:0 0 16px}.lead{color:#52525b;font-size:14px;line-height:1.55}
.cta{display:inline-block;margin-top:10px;background:#f26a1b;color:#fff;padding:10px 18px;border-radius:6px;text-decoration:none;font-weight:600}
.foot{color:#a1a1aa;font-size:12px;margin-top:22px}
@media (prefers-color-scheme: dark){body{background:#09090b;color:#fafafa}.card{background:#18181b}.lead{color:#a1a1aa}.foot{color:#71717a}}
</style></head><body><div class="card"><p class="brand">Acme Shop</p>
<h1 style="font-size:22px;margin:0 0 10px">Welcome to Acme Shop, Jamie</h1>
<p class="lead">Your account is ready. Save your favourite products, track every order and check out faster next time.</p>
<p class="lead">As a thank you for joining, here's 10% off your first order with the code <strong>WELCOME10</strong>.</p>
<a class="cta">Start shopping</a><p class="foot">You're receiving this because you created an account at acme-shop.test.</p></div></body></html>`;
  const mailHtml = new Map([["m1", orderHtml], ["m2", resetHtml], ["m4", welcomeHtml]]);
  const mailDetail = (id) => {
    const m = guiMails.find((x) => x.id === id) ?? guiMails[0];
    const order = m.id === "m1";
    return {
      id: m.id, from: m.from, to: m.to, subject: m.subject, date_epoch: m.date_epoch,
      headers: [
        { name: "Return-Path", value: "<orders@acme-shop.test>" },
        { name: "Received", value: "from acme-shop.test (localhost [127.0.0.1]) by yerd-mail; Tue, 24 Nov 2026 10:28:00 GMT" },
        { name: "Date", value: "Tue, 24 Nov 2026 10:28:00 GMT" },
        { name: "From", value: m.from },
        { name: "To", value: m.to.join(", ") },
        { name: "Subject", value: m.subject },
        { name: "Message-ID", value: "<000006.a1f9c2@acme-shop.test>" },
        { name: "MIME-Version", value: "1.0" },
        { name: "Content-Type", value: "multipart/alternative; boundary=\"_=_swift_1764_a3e9_=_\"" },
        { name: "X-Mailer", value: "Symfony Mailer" },
      ],
      html_body: mailHtml.get(m.id) ?? null,
      text_body: m.subject,
      attachments: order ? [{ filename: "invoice-AC-10482.pdf", content_type: "application/pdf", size: 48_230, data: "" }] : [],
    };
  };
  const guiProxies = [
    { name: "account", target: "http://127.0.0.1:48087", secure: true, primary_domain: "account.test", domains: ["account.test", "account-dev.test", "*.account-dev.test"] },
    { name: "api.account", target: "http://127.0.0.1:9011", secure: true },
    { name: "grafana", target: "http://localhost:3000", secure: true },
    { name: "mailpit", target: "http://localhost:8025", secure: false },
    { name: "storybook", target: "http://localhost:6006", secure: true },
  ];
  const guiProxyRules = [
    { site: "acme-shop", prefix: "/app", target: "http://127.0.0.1:8080" },
    { site: "crm", prefix: "/realtime", target: "http://127.0.0.1:6001" },
    { site: "portal", prefix: "/vite", target: "http://localhost:5173" },
  ];
  const releaseItem = (title, author = "RichardAnderson") => ({ title, author, url: "https://github.com/forjedio/yerd/pull/1" });
  const releaseNotes = {
    type: "release_notes",
    current: {
      version: "2.x.x", tag: "v2.x.x", published_at: "2026-11-26T10:00:00Z", prerelease: false,
      summary: "Adminer, LAN QR codes, your own TLD and service updates",
      features: [
        ["Patch updates for installed services"], ["Adminer as a one-click database manager"],
        ["LAN panel, per-site LAN ports and QR codes", "zeuslcf"], ["Choose your own TLD"],
        ["Import site settings from Herd, Valet, Lerd, Flock and EnvKit"], ["Quick site panel from the macOS menu bar"],
        ["Runtimes and services together on the Overview"], ["Tooling as a tile grid, with Update all"],
        ["Simplified Chinese", "JaguarJack"], ["Accept settings a declarative Linux system provides", "kylekanderson"],
        ...Array.from({ length: 6 }, (_, i) => [`Feature ${i + 11}`]),
      ].map(([t, a]) => releaseItem(t, a)),
      fixes: [
        ["Linked sites follow the default PHP version", "thakurcoderz"], ["FPM runs legacy PHP extensions", "keithwhyman"],
        ["Show why a Laravel site's scaffolding failed", "thakurcoderz"], ["Keep the GUI on its page while the daemon restarts"],
        ...Array.from({ length: 10 }, (_, i) => [`Fix ${i + 5}`]),
      ].map(([t, a]) => releaseItem(t, a)),
      others: [],
    },
    earlier: [
      ["2.1.1", "2026-11-25", "Insights, on-demand processes, Laravel Rust and Go"],
      ["2.1.0", "2026-11-24", "A redesigned desktop app, screen by screen"],
      ["2.0.5", "2026-08-02", "Faster site detection"],
      ["2.0.4", "2026-07-25", "LAN sharing for remote devices"],
      ["2.0.3", "2026-07-11", "Proxy manager"],
    ].map(([version, date, summary]) => ({
      version, tag: `v${version}`, published_at: `${date}T10:00:00Z`, prerelease: false, summary,
      features: [releaseItem(summary)], fixes: [], others: [],
    })),
  };
  const contributors = [
    ["RichardAnderson", 178], ["andreas-altern8", 3], ["saeedvaziry", 2], ["totov", 2], ["jmsobe", 2],
    ["kraveir0", 1], ["ralphschindler", 1], ["Thiritin", 2], ["zeuslcf", 7], ["thakurcoderz", 5],
    ["JaguarJack", 1], ["kylekanderson", 1], ["keithwhyman", 1],
  ].map(([login, commits]) => ({ login, commits, avatar_url: `https://avatars.githubusercontent.com/${login}` }));
  const addable = (type_id, display_name, available_versions, default_port, extra = {}) => ({
    type_id, display_name, multiplicity: "single", requires_site: false, requires_version: true,
    already_installed: services.some((s) => s.service === type_id), available_versions,
    default_port, suggested_port: default_port, ...extra,
  });
  const addableTypes = [
    addable("mysql", "MySQL", ["8.0.44", "8.4.7", "9.5.0"], 3306),
    addable("mariadb", "MariaDB", ["10.11.15", "11.4.9", "11.8.5"], 3306, { suggested_port: 3307 }),
    addable("postgres", "PostgreSQL", ["16.11", "17.7", "18.1"], 5432),
    addable("redis", "Redis", ["7.4.7", "8.2.3"], 6379),
    addable("meilisearch", "Meilisearch", ["1.26.0"], 7700),
    addable("mongodb", "MongoDB", ["7.0.48", "8.0.38", "8.2.12", "8.3.17", "9.0.8"], 27017, {
      license_notice: "MongoDB Community Server is licensed by MongoDB, Inc. under the SSPL (https://www.mongodb.com/legal/licensing/server-side-public-license); Yerd downloads it directly from MongoDB's official servers and does not redistribute it.",
    }),
    addable("clickhouse", "ClickHouse", ["26.3.9.8", "26.8.78.4", "26.12.2.5"], 8123),
    addable("elasticsearch", "Elasticsearch", ["8.19.9", "9.6.0"], 9200, {
      license_notice: "Elasticsearch is licensed by Elasticsearch B.V. under the Elastic License 2.0 (https://www.elastic.co/licensing/elastic-license); Yerd downloads it directly from Elastic's official servers and does not redistribute it.",
    }),
    addable("versitygw", "S3 storage", ["1.0.20"], 7070),
    addable("reverb", "Reverb", [], 8080, { multiplicity: "per_site", requires_site: true, requires_version: false }),
  ];

  const DAEMON_CMDS = new Set(["status", "ping", "list_sites", "list_services", "list_php", "list_parked", "list_groups", "insights_status", "tunnel_status", "contributors", "release_notes", "list_proxies"]);
  const ipcError = (message, code) => Object.assign(new Error(message), { code });
  let statusCalls = 0;
  let daemonStarted = false;
  const daemonDown = (cmd) => {
    if (shot.onboarding) return !daemonStarted;
    if (shot.daemon !== "down") return false;
    if (cmd === "status" && ++statusCalls <= 2) throw ipcError("busy", "internal");
    return true;
  };
  const applyOnboarding = () => {
    report.ca = { ...report.ca, trusted_system: false, trusted_php: false };
    report.resolver_installed = false;
    report.http = { requested: 80, bound: 8080, fell_back: true };
    report.https = { requested: 443, bound: 8443, fell_back: true };
    report.php = [];
    report.sites = { parked: 0, linked: 0, secured: 0 };
    report.services = [];
    report.mail = { enabled: true, port: 1025, listening: true, count: 0, unread: 0 };
    report.shared_sites = 0;
  };
  if (shot.onboarding) applyOnboarding();
  let fx = null;
  const load = async () => (fx ??= await import("/src/components/insights/fixtures.ts"));
  const onSite = (args) => (args?.site ?? insightsSite) === "acme";
  const pluginReply = (cmd) => {
    if (cmd.includes("theme")) return theme;
    if (cmd.includes("is_focused")) return true;
    if (cmd === "plugin:dialog|open") return shot.pickDir ?? null;
    if (cmd.startsWith("plugin:path")) return "/Users/dev";
    if (cmd.startsWith("plugin:app|version")) return "2.x.x";
    return null;
  };
  const availablePhp = () => {
    if (gui && !shot.onboarding) {
      return { type: "available_php", available: ["8.2", "8.3", "8.4", "8.5"], installed: ["7.4", "8.3", "8.4"], legacy: ["7.4", "8.0", "8.1"] };
    }
    return { type: "available_php", available: ["8.2", "8.3", "8.4", "8.5"], installed: shot.onboarding ? [] : ["8.3", "8.4", "8.5"] };
  };
  const cliTools = [
    { id: "composer", display_name: "Composer", installed: true, version: "2.9.2", binaries: ["composer"] },
    { id: "laravel", display_name: "Laravel installer", installed: true, version: "5.24.0", binaries: ["laravel"] },
    { id: "node", display_name: "Node.js", installed: true, version: "24.11.1", binaries: ["node", "npm", "npx"] },
    { id: "wp-cli", display_name: "WP-CLI", installed: true, version: "2.12.0", binaries: ["wp"] },
    { id: "rustup", display_name: "rustup", installed: false, external: true, version: "1.28.2", binaries: ["rustup"],
      components: [{ name: "cargo", version: "1.100.1" }, { name: "rustc", version: "1.100.1" }] },
    { id: "go", display_name: "Go", installed: true, version: "1.27.4", binaries: ["go", "gofmt"] },
    { id: "laravel-cli", display_name: "Laravel CLI", installed: true, version: "0.5.0", binaries: [] },
  ];
  const listDatabases = (args) => {
    if (!gui) return { type: "databases", databases: ["acme", "acme_shop", "crm", "invoicing"].map((name) => ({ name })) };
    if (args?.service === "clickhouse") return { type: "databases", databases: ["analytics", "default", "events", "page_views"].map((name) => ({ name })) };
    return { type: "databases", databases: args?.service === "postgres" ? [] : guiDatabases };
  };
  const firstPage = (args, log) => ((args?.cursor ?? 0) === 0 ? log : []);
  const jobStatus = (args) => {
    if (args?.jobId === "job-tinker") {
      return { type: "job_progress", state: "succeeded", phase: "Done", log: firstPage(args, tinkerLog), next_cursor: tinkerLog.length, error: null };
    }
    if (args?.jobId === "job-worktree") {
      return { type: "job_progress", state: "running", phase: "Installing dependencies", log: firstPage(args, worktreeLog), next_cursor: worktreeLog.length, error: null };
    }
    if (args?.jobId === "job-tool") {
      return { type: "job_progress", state: "running", phase: "Installing", log: firstPage(args, toolLog), next_cursor: toolLog.length, error: null };
    }
    createPolls += 1;
    const done = shot.createState === "done" && createPolls > 2;
    return {
      type: "job_progress",
      state: done ? "succeeded" : "running",
      phase: done ? "Done" : (shot.createPhase ?? "Scaffolding"),
      log: firstPage(args, createLog),
      next_cursor: createLog.length,
      error: null,
    };
  };
  const projectConfigDraft = (args) => {
    const folder = String(args?.path ?? "").replace(/\/+$/, "");
    const slug = folder.split("/").pop() || null;
    return {
      type: "project_config", file: `${folder}/.yerd.toml`, exists: false, site: null, name: null,
      contents: `name = "${slug}"\n`, processes: [], processes_digest: null, processes_trusted: false,
    };
  };
  const migration = shot.migration ?? null;
  const migrationCandidates = (args) => {
    if (!migration) return { type: "migration_candidates", candidates: [], bulk_available: [] };
    const candidates = [
      { site: "portal", path: "/Users/dev/Sites/portal", tools: ["lerd"] },
      { site: "docs", path: "/Users/dev/Sites/docs", tools: ["lerd"] },
    ].filter((c) => !args?.root || c.path.startsWith(args.root));
    return { type: "migration_candidates", candidates, bulk_available: ["lerd"] };
  };
  const migrationPreview = (args) => {
    const folder = String(args?.path ?? "").replace(/\/+$/, "");
    const slug = folder.split("/").pop() || "";
    const r = migration?.reasons ?? {};
    const base = { type: "migration_preview", file: `${folder}/.yerd.toml`, project_file_exists: false };
    if (slug === "storefront") {
      return {
        ...base, site: null, detected: ["herd"], tool: "herd",
        contents: 'name = "storefront"\nphp = "8.3"\nsecure = true\ndomains = ["admin.storefront"]\n\n[services]\nmysql = "8.4"\nredis = "*"\n',
        unmapped: [
          { setting: "integrations", value: "forge", reason: r.notInFile },
          { setting: "app_server", value: "octane", reason: r.runtime },
        ],
      };
    }
    if (slug === "portal" || slug === "docs") {
      return {
        ...base, site: slug, detected: ["lerd"], tool: "lerd",
        contents: `php = "8.3"\nnode = "22"\nsecure = true\ndomains = ["api.${slug}"]\n\n[services]\npostgres = "17"\nredis = "*"\n`,
        unmapped: [
          { setting: "db", value: "postgres", reason: r.database },
          { setting: "workers", value: "reverb", reason: r.runtime },
        ],
      };
    }
    return { ...base, site: null, detected: [], tool: null, contents: null, unmapped: [] };
  };
  const migrationPlan = (args) => {
    const r = migration?.reasons ?? {};
    const site = (name, path, action, extra = {}) => ({ name, path, action, project_file_exists: false, ...extra });
    return {
      type: "migration_plan",
      plan: {
        tool: args?.tool ?? "lerd",
        source_found: true,
        parked: [{ path: "/Users/dev/Lerd", already_parked: false }, { path: "/Users/dev/Sites", already_parked: true }],
        sites: [
          site("billing", "/Users/dev/Lerd/billing", "skip", {
            contents: 'php = "8.4"\nsecure = true\n\n[services]\nmysql = "8.4"\n\n[processes.queue]\nkind = "daemon"\ncommand = "php artisan queue:work --queue=default --tries=3 --timeout=60"\n',
            unmapped: [{ setting: "db", value: "mysql", reason: r.database }],
            processes: [{ name: "queue", kind: "daemon", command: "php artisan queue:work --queue=default --tries=3 --timeout=60", mode: "on_request", stop_signal: "term" }],
            processes_digest: "sha256:4c1f",
          }),
          site("helpdesk", "/Users/dev/Lerd/helpdesk", "skip", { contents: 'php = "8.3"\nnode = "20"\n' }),
          site("docs", "/Users/dev/Sites/docs", "already_site", {
            contents: 'php = "8.3"\nnode = "22"\nsecure = true\n',
            unmapped: [{ setting: "workers", value: "reverb", reason: r.runtime }],
          }),
          site("shop-api", "/Users/dev/Code/shop-api", "link", { project_file_exists: true }),
          site("crm", "/Users/dev/Code/crm-v2", "skip", { conflict: r.nameTaken }),
        ],
        proxies: [{ name: "minio", url: "http://127.0.0.1:9000", secure: true }],
      },
    };
  };
  const listWorktrees = (args) => {
    if (!shot.worktrees) return { type: "ok" };
    const listed = worktreeFixtures.filter((w) => !args?.site || w.parent === args.site);
    return {
      type: "worktrees",
      worktrees: listed.map(({ label, ...info }) => info),
      kept_databases: keptWorktreeDatabases,
      location: worktreeLocation,
    };
  };
  const worktreeRemove = (args) => {
    const i = worktreeFixtures.findIndex((w) => w.path === args?.path);
    const removed = i < 0 ? undefined : worktreeFixtures.splice(i, 1)[0];
    sites = sites.filter((s) => s.document_root !== args?.path);
    if (!removed?.database) return { type: "worktree_removed", database: { outcome: "none" } };
    return { type: "worktree_removed", database: { outcome: args?.dropDatabase ? "dropped" : "kept", database: removed.database } };
  };
  const worktreeHandlers = shot.worktrees ? {
    worktree_add: () => ({ type: "worktree_provision", provisioned: false, ready: false, state: "adding", job_id: "job-worktree" }),
    worktree_wait: (args) => ({ type: "worktree_provision", provisioned: true, ready: true, state: "ready", path: args?.path }),
    worktree_setup: () => ({ type: "job_started", job_id: "job-worktree" }),
    worktree_set_database: () => ({ type: "job_started", job_id: "job-worktree" }),
    worktree_remove: worktreeRemove,
    set_worktree_location: (args) => {
      worktreeLocation = args?.location ?? worktreeLocation;
      return { type: "ok" };
    },
    job_cancel: () => ({ type: "ok" }),
  } : {};
  const platform = () => "macos";
  const lanSites = shot.lan ? [
    { site: "acme-shop", port: 7400, url: "http://192.168.1.42:7400", listening: true },
    { site: "blog", port: 7401, url: "http://192.168.1.42:7401", listening: true, warnings: [{ kind: "local_env_url", key: "WP_HOME" }] },
  ] : [];
  const QR_ROWS = {
    "http://192.168.1.42:7400": "1fd497f,1053841,175485d,1748f5d,175705d,1046841,1fd557f,cc00,13fe297,99db9e,1ce1ef9,61e29f,1ed8dc1,11b1a32,1b78b8f,152d515,12ff5f6,1a712,1fd1559,105e511,17577fb,175546b,174b017,10472f7,1fd7f49",
    "http://192.168.1.42:7401": "1fd497f,1050841,175d85d,1745f5d,175405d,104e841,1fd557f,5c00,13f5297,15a5b9e,b6fef9,a3829f,1548dc1,1301a32,1f58b8f,1419515,15d75f6,16712,1fd9559,1052511,17577fb,175146b,1747017,104f2f7,1fdaf49",
  };
  const qrSvg = (args) => {
    const rows = (QR_ROWS[args?.text] ?? QR_ROWS["http://192.168.1.42:7400"]).split(",").map((h) => Number.parseInt(h, 16).toString(2).padStart(25, "0"));
    const size = rows.length + 8;
    const cells = rows.flatMap((row, y) => [...row].map((bit, x) => (bit === "1" ? `M${x + 4} ${y + 4}h1v1h-1z` : ""))).join("");
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}" shape-rendering="crispEdges"><rect width="${size}" height="${size}" fill="#ffffff"/><path fill="#000000" d="${cells}"/></svg>`;
  };
  const noReply = () => null;
  const handlers = new Map(Object.entries({
    status: () => ({ type: "status", report }),
    ping: () => ({ type: "pong" }),
    list_lan_sites: () => ({ type: "lan_sites", active: !!shot.lan, running: !!shot.lan, sites: lanSites }),
    mint_remote_setup_code: () => ({
      type: "remote_setup", code: "4f8a2c61d93e07b5a1c6e84f2d09b73a", url: "http://192.168.1.42:7073/remote-setup?code=4f8a2c61d93e07b5a1c6e84f2d09b73a",
      script_sha256: "9b1f0c4e7a2d58e3b6c1f0a94d27e85c3a6b0f1d9e4c27a85b3f6d0e1c9a4b72", expires_in_secs: 900,
    }),
    qr_svg: qrSvg,
    client_language: () => shot.lang ?? "en",
    gui_log: noReply,
    setup_state: () => ({ onboarded: !shot.onboarding, isSetUp: !shot.onboarding }),
    start_daemon: () => {
      if (shot.startFails) throw ipcError("yerdd exited with status 1", "internal");
      daemonStarted = true;
      return null;
    },
    daemon_diagnostics: (args) => ({
      startError: args?.startError ?? null,
      hints: ["The background daemon is running an older version of Yerd and can't read the current config - it may not have finished upgrading. Re-register it (toggle the daemon login item off then on in Settings) or remove any old Yerd.app copies."],
      yerddPath: "/Applications/Yerd.app/Contents/MacOS/yerdd", translocated: false,
      socketPath: "/Users/dev/Library/Application Support/yerd/yerd.sock", socketResponding: false,
      lastConnectError: "connection refused", serviceManager: "launchd", serviceStatus: "not running",
      pendingApproval: false, logPath: "/Users/dev/Library/Logs/yerd/yerdd.log", logTail: [],
      spawnLogTail: ["yerdd 2.0.4: config schema 34 is incompatible with supported version 33", "yerdd exited with status 1"],
      repairLogTail: [],
    }),
    daemon_self_repair_busy: () => false,
    daemon_version_conflict: noReply,
    get_autostart: () => ({ daemon: true, daemonSupported: true, gui: true, guiMinimized: !shot.settings, daemonPendingApproval: false, guiPendingApproval: false }),
    cli_path_status: () => ({ installed: !!shot.settings, target: "/usr/local/bin/yerd" }),
    get_app_lifecycle: () => ({ startDaemonWithApp: true, stopDaemonOnQuit: false }),
    get_tray_icon_variant: () => "auto",
    available_php: availablePhp,
    available_node: () => ({ type: "available_node", majors: [
      { major: 26, latest: "26.1.0", codename: "Lithium", eol: false, update_available: false },
      { major: 25, latest: "25.2.1", eol: false, update_available: false },
      { major: 24, latest: "24.11.1", codename: "Krypton", eol: false, installed_latest: "24.11.1", update_available: false },
      { major: 23, latest: "23.11.1", eol: true, update_available: false },
      { major: 22, latest: "22.21.0", codename: "Jod", eol: false, installed_latest: "22.21.0", update_available: false },
      { major: 20, latest: "20.19.5", codename: "Iron", eol: false, update_available: false },
    ] }),
    install_tool_streamed: () => ({ type: "job_started", job_id: "job-tool" }),
    cached_update_status: () => ({ type: "update_status", current: "2.x.x", latest_stable: "2.x.x", latest_edge: null, channel: "stable", available: false, target: null, ahead_of_stable: false, source: "cached", checked_at_epoch: Math.floor(NOW / 1000) - 3600 }),
    tunnel_status: () => ({ type: "tunnels", tunnels, cloudflared: cloudflaredStatus }),
    list_tunnel_providers: () => tunnelProviders,
    list_named_tunnels: () => namedTunnels,
    diagnose: () => ({ type: "diagnoses", items: shot.diagnoses ?? [] }),
    get_gui_logs: () => ({ guiPath: "/Users/alex/Library/Logs/yerd/yerd-gui.log", guiLog, daemonPath: "/Users/alex/.yerd/logs/yerdd.log", daemonLog: mysqlLog }),
    get_diagnostics: () => diagnosticsJson,
    contributors: () => ({ type: "contributors", contributors, total: 14 }),
    release_notes: () => releaseNotes,
    host_platform: platform,
    get_title_bar_style: () => "auto",
    list_sites: () => ({ type: "sites", sites }),
    list_parked: () => ({ type: "parked", paths: shot.createState || gui ? ["/Users/dev/Sites"] : [] }),
    list_groups: () => ({ type: "groups", ...groups }),
    insights_status: () => ({ type: "insights_status", sites: recording ? ["acme", "acme-api", "crm", "portal"] : [], thresholds: { n_plus_one_min: 5, duplicate_min: 2, slow_query_ms: 100, large_read_rows: 1000, max_queries: 50 }, capture_enabled: true, open_issues: recording ? 5 : 0 }),
    insights_overview: (args, f) => ({ type: "insights_overview", overview: onSite(args) && recording ? withGaps(f.overviewFixture()) : emptyOverview(f) }),
    list_insights_requests: (args, f) => {
      const list = onSite(args) && recording ? f.requestsFixture() : [];
      if (args?.sort === "slowest") list.sort((a, b) => b.duration_ms - a.duration_ms);
      return { type: "insights_requests", requests: list };
    },
    get_insights_request: (_args, f) => ({ type: "insights_request", request: richDetail(f.detailFixture()) }),
    dumps_status: () => dumpsStatus,
    list_dumps: (args) => {
      const since = args?.since ?? 0;
      const latest = dumpEvents.length;
      return { type: "dumps", events: dumpEvents.filter((e) => e.id > since), removed_ids: [], counts: dumpCounts, latest_id: latest, min_live_id: 1 };
    },
    get_external_apps: () => ({
      editors: [{ id: "phpstorm", label: "PhpStorm" }, { id: "zed", label: "Zed" }, { id: "vscode", label: "VS Code" }],
      terminals: [{ id: "terminal", label: "Terminal" }, { id: "iterm2", label: "iTerm2" }, { id: "ghostty", label: "Ghostty" }],
    }),
    get_external_app_prefs: () => ({
      editor: { kind: "known", id: "phpstorm", label: "PhpStorm", installed: true },
      terminal: { kind: "known", id: "iterm2", label: "iTerm2", installed: true },
      site_editors: {},
    }),
    list_desktop_apps: () => [],
    protocol_version: () => 1,
    get_network_settings: () => ({ type: "network_settings", settings: { mode: "system", no_proxy: [], effective: { mode: "off", source: "macos_system_settings", bypass: ["localhost", "127.0.0.1", ".test"] } } }),
    list_response_headers: () => ({ type: "response_headers", headers: gui ? [
      { site: "account", name: "Access-Control-Allow-Origin", value: "https://app.test" },
      { site: "account", name: "Access-Control-Allow-Credentials", value: "true" },
      { site: "acme-shop", name: "Access-Control-Allow-Origin", value: "https://admin.acme-shop.test" },
      { site: "acme-shop", name: "X-Robots-Tag", value: "noindex, nofollow" },
    ] : [] }),
    list_routes: () => ({ type: "routes", rules: gui ? [
      { site: "portal", prefix: "/api", target: "api/index.php" },
      { site: "portal", prefix: "/reports", target: "reports/index.html" },
    ] : [] }),
    node_sites: () => ({ type: "node_sites", sites: gui ? sites.map((s) => nodeSite(s.name)) : [] }),
    available_wordpress_versions: () => ({ type: "wordpress_versions", versions: [
      { branch: "6.8", latest: "6.8.3", min_php: "7.2", max_php: "8.4" },
      { branch: "6.7", latest: "6.7.4", min_php: "7.2", max_php: "8.3" },
    ] }),
    wordpress_admin_users: () => ({ type: "wordpress_admin_users", users: [{ login: "alex", display_name: "Alex Morgan" }, { login: "sam", display_name: "Sam Lee" }] }),
    suggest_site_name: (args) => String(args?.folder ?? "").toLowerCase(),
    list_php: () => (gui ? phpVersions : { type: "php_versions", installed: ["8.3", "8.4", "8.5"], default: "8.4" }),
    list_php_extensions: () => ({ type: "php_extensions", by_version: gui ? phpExtensions : {} }),
    list_node: () => ({ type: "node_versions", installed: gui || shot.createFramework === "laravel" ? nodeReleases : [] }),
    node_site: (args) => (gui ? { type: "node_site", ...nodeSite(args?.site) } : { type: "node_site" }),
    list_site_processes: () => ({ type: "site_processes", sites: gui ? [] : siteProcesses }),
    site_process_logs: (args) => ({ type: "site_process_logs", lines: args?.site === "storefront" ? rustLog : viteLog }),
    laravel_rust_status: () => ({
      type: "laravel_rust_status",
      status: {
        site: "storefront", port: 8100, managed: true,
        manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev",
        trust_proxies_hint: 'middleware.trust_proxies(["127.0.0.1", "::1"]);',
      },
    }),
    get_site_process_defaults: () => ({ type: "site_process_defaults", defaults: builtInProcessDefaults, built_in: builtInProcessDefaults }),
    get_platform: platform,
    platform,
    list_tools: () => ({ type: "tools", tools: gui ? guiTools : cliTools }),
    check_tool_updates: () => ({ type: "tools", tools: gui ? guiTools : cliTools }),
    list_services: () => ({ type: "services", services }),
    addable_service_types: () => ({ type: "addable_services", types: addableTypes }),
    available_services: () => ({
      type: "available_services",
      services: addableTypes.map((t) => ({
        service: t.type_id, available: t.available_versions,
        installed: services.filter((s) => s.service === t.type_id).flatMap((s) => s.installed_versions),
      })),
    }),
    list_db_snapshots: () => ({ type: "db_snapshots", keep: 10, snapshots: [
      { id: "20261127T104107214Z-before-migration", name: "before-migration", created_at: 1795776067, size_bytes: 18874368 },
      { id: "20261127T090003508Z", created_at: 1795770003, size_bytes: 18350080 },
      { id: "20261126T174512093Z-pre-import", name: "pre-import", created_at: 1795715112, size_bytes: 17301504 },
      { id: "20261126T090004761Z", created_at: 1795683604, size_bytes: 17039360 },
      { id: "20261125T090002330Z", created_at: 1795597202, size_bytes: 16515072 },
    ] }),
    list_databases: listDatabases,
    service_overrides: (args) => ({ type: "service_overrides", overrides: (gui && serviceOverrides[args?.service]) || {} }),
    service_logs: () => ({ type: "service_logs", lines: mysqlLog }),
    list_mails: () => ({ type: "mails", mails: gui ? guiMails : [] }),
    get_mail: (args) => ({ type: "mail", mail: mailDetail(args?.id) }),
    list_proxies: () => ({ type: "proxies", proxies: gui ? guiProxies : [], rules: gui ? guiProxyRules : [] }),
    create_site: () => ({ type: "job_started", job_id: "job-create" }),
    run_tinker: () => ({ type: "job_started", job_id: "job-tinker" }),
    job_status: jobStatus,
    daemon_info: () => ({
      type: "info", dns_addr: "127.0.0.1:5353", tld: "test",
      ca_path: "~/Library/Application Support/yerd/ca/root.pem",
      ca_fingerprint: "sha256:3f9a1c27d4e8b6055a7c19e2f0b84d6a93c51e7f28d0b46a1e9c37f5b2d8a604",
      http_port: 80, https_port: 443, fallback_http: 8080, fallback_https: 8443, dns_port: 5353,
    }),
    project_config_draft: projectConfigDraft,
    migration_candidates: migrationCandidates,
    migration_preview: migrationPreview,
    migration_plan: migrationPlan,
    mark_mails_read: () => ({ type: "ok" }),
    set_autostart_daemon: noReply,
    set_autostart_gui: noReply,
    set_gui_minimized: noReply,
    list_worktrees: listWorktrees,
    ...worktreeHandlers,
  }));
  let cbId = 0;
  const callbacks = {};
  const label = shot.window || "main";
  globalThis.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label }, currentWebview: { label, windowLabel: label } },
    transformCallback: (cb) => { const id = ++cbId; callbacks[id] = cb; return id; },
    unregisterCallback: () => {},
    convertFileSrc: (s) => s,
    invoke: async (cmd, args) => {
      if (cmd.startsWith("plugin:")) return pluginReply(cmd);
      const f = await load();
      if (DAEMON_CMDS.has(cmd) && daemonDown(cmd)) throw ipcError("daemon unreachable", "unreachable");
      const handler = handlers.get(cmd);
      if (handler) return handler(args, f);
      console.debug("unmocked:", cmd, JSON.stringify(args ?? {}));
      return { type: "ok" };
    },
  };
  const seedStorage = () => {
    localStorage.setItem("yerd.theme", theme);
    localStorage.setItem("yerd.insights.site", insightsSite);
    localStorage.setItem("yerd.insights.range", "1h");
    localStorage.setItem("yerd.insights.paused", JSON.stringify(recording ? ["invoicing"] : []));
    if (shot.mailScheme === "opposite") {
      localStorage.setItem("yerd.mail.previewScheme", theme === "dark" ? "light" : "dark");
    }
    if (shot.trayRecent) {
      localStorage.setItem("yerd.trayPanel.recent", JSON.stringify(shot.trayRecent));
    }
    if (shot.tinkerHistory) {
      localStorage.setItem("yerd.tinker.acme-shop", JSON.stringify([
        "Order::query()\n    ->where('created_at', '>=', now()->subDay())\n    ->selectRaw('status, count(*) as total')\n    ->groupBy('status')\n    ->pluck('total', 'status')",
        "User::where('email', 'jamie.rivera@example.com')->first()",
        "Product::whereNull('sku')->count()",
        "config('services.stripe.webhook.tolerance')",
        "Cache::forget('catalog:featured')",
        String.raw`dispatch_sync(new App\Jobs\RebuildSearchIndex);`,
      ]));
    }
  };
  try {
    seedStorage();
  } catch {}
})();
