/**
 * TypeScript mirrors of the `yerd-ipc` wire JSON.
 *
 * These are a *contract*, pinned by hand to the Rust source. Each type notes
 * its origin so review catches drift; `tests/wire_stability.rs` and the
 * `Request`/`Response` enums are the source of truth:
 *   - crates/yerd-ipc/src/request.rs   (Request - not consumed here; the GUI
 *     never builds raw Requests, the bridge does - kept for reference)
 *   - crates/yerd-ipc/src/response.rs  (Response, PhpUpdate, ErrorCode)
 *   - crates/yerd-ipc/src/status.rs    (StatusReport and friends)
 *   - crates/yerd-core/src/site.rs     (Site, SiteKind)
 *
 * Wire conventions: enums are internally tagged on `type`, `snake_case`;
 * `PhpVersion` serialises as the string `"8.5"`; `Option<T>` is `T | null`.
 */

// ── core domain ────────────────────────────────────────────────────────────

/** A PHP minor version on the wire is the bare string, e.g. `"8.5"`. */
export type PhpVersion = string;

/** crates/yerd-core/src/site.rs - SiteKind. */
export type SiteKind = "parked" | "linked";

/** crates/yerd-core/src/site.rs - Site (serialised field order is fixed). */
export interface Site {
  name: string;
  document_root: string;
  /** Served web root, relative to document_root (e.g. "public" for Laravel).
   *  Omitted on the wire when empty (= serve the document root itself), so it is
   *  optional here. */
  web_subpath?: string;
  php: PhpVersion;
  secure: boolean;
  kind: SiteKind;
  /** WordPress one-click admin login toggle. Omitted on the wire when false. */
  wp_auto_login?: boolean;
  /** WordPress login/username to sign in as, or absent for "earliest admin". */
  wp_auto_login_user?: string;
  /** Stored front-controller override: absent = auto (derive from detection),
   *  otherwise the explicit user choice. Read `SiteEntry.uses_front_controller`
   *  for the effective value to display. */
  front_controller?: boolean;
}

/** crates/yerd-core/src/detect.rs - SiteFramework. */
export type SiteFramework =
  | "laravel"
  | "laravel_rust"
  | "laravel_go"
  | "wordpress"
  | "symfony"
  | "statamic"
  | "craft"
  | "drupal"
  | "other";

/**
 * One entry in `Response::Sites` - `Site` plus a WordPress-detection flag
 * served from the daemon's in-memory cache (`SiteEntry` in response.rs,
 * `#[serde(flatten)]`, so this is a flat object on the wire - no nested
 * `site` key). Omitted on the wire when absent.
 */
export interface SiteEntry extends Site {
  /** Whether the site's PHP version is pinned. Absent when it follows the global default. */
  php_pinned?: boolean;
  is_wordpress?: boolean;
  /** Primary (canonical) domain FQDN, present only when it differs from the
   *  default `{name}.{tld}` apex (omitted otherwise). */
  primary_domain?: string;
  /** Full effective routable domain set as FQDNs, in router order (apex-first,
   *  so the primary is not necessarily first - match `primary_domain` by value).
   *  Present only for a customised site (omitted for a default apex-only site). */
  domains?: string[];
  /** Another site's name that claims this site's apex label, when shadowed. */
  apex_shadowed_by?: string;
  /** Effective front-controller mode the daemon resolved (stored override or
   *  detected default). `true` funnels through `index.php`; `false` executes
   *  named `.php` directly. Always present; absent only from an older daemon. */
  uses_front_controller?: boolean;
  /** Whether an `artisan` marker was found at the site's project root, i.e. it
   *  is a Laravel app (eligible to link a Reverb instance). */
  is_laravel?: boolean;
  /** Whether the user starred this site. Omitted when false. */
  favourite?: boolean;
  /** The framework detected at the site's project root, when recognised. */
  framework?: SiteFramework;
  /** Unix seconds when the site was linked or created, or first discovered in
   *  a parked folder. Absent when unknown. */
  added_at?: number;
  /** The site's own LAN port when it is open on the LAN. Omitted otherwise. */
  lan_port?: number;
  /** The git worktree this site serves. Omitted for an ordinary site. */
  worktree?: SiteWorktree;
}

/** crates/yerd-core/src/worktree - WorktreeState. */
export type WorktreeState =
  | "adding"
  | "pending"
  | "provisioned"
  | "ready"
  | "failed"
  | "needs_setup"
  | "missing";

/** Where new worktrees go: inside the project folder or beside it. */
export type WorktreeLocation = "inside" | "sibling";

/** A worktree's database mode (`WorktreeDbMode`). */
export type WorktreeDbMode =
  | "share"
  | "auto"
  | "empty"
  | "reuse"
  | "reset"
  | "reseed"
  | `clone-${string}`;

/** What to build once a worktree's dependencies are installed (`WorktreeBuild`). */
export type WorktreeBuild = "auto" | "skip" | `script:${string}` | `worker:${string}`;

/** A worktree's database on one of Yerd's services. */
export interface WorktreeDatabaseName {
  /** The service instance id (`mysql`). */
  service: string;
  name: string;
}

/** crates/yerd-ipc/src/worktree.rs - SiteWorktree. */
export interface SiteWorktree {
  /** The main checkout's site. Omitted when that site is gone. */
  parent?: string;
  /** The checked-out branch, or the folder name when detached. */
  branch: string;
  state: WorktreeState;
  /** Whether Yerd created it. Only such a worktree can be removed by Yerd. */
  created_by_yerd: boolean;
  /** Its own database, which Yerd created. Omitted when it shares the
   *  parent's or uses SQLite. */
  database?: WorktreeDatabaseName;
}

/** crates/yerd-ipc/src/worktree.rs - WorktreeInfo. */
export interface WorktreeInfo extends SiteWorktree {
  /** The worktree's folder, which the other worktree requests take. */
  path: string;
  /** The site that serves it. Omitted while its folder is missing. */
  site?: string;
  /** The worktree's own domain, with the TLD. */
  domain: string;
  /** Why the last setup failed: the failing step, or `interrupted`. */
  failure?: string;
}

/** A database kept from a removed worktree, which a new worktree of the same
 *  branch can reuse. */
export interface KeptWorktreeDatabase {
  parent?: string;
  branch: string;
  database: WorktreeDatabaseName;
}

/** crates/yerd-ipc/src/worktree.rs - WorktreeAddSpec. An absent `db` shares the
 *  parent's database. */
export interface WorktreeAddSpec {
  site: string;
  branch?: string;
  base?: string;
  git_args?: string[];
  build?: WorktreeBuild;
  db?: WorktreeDbMode;
  migrate?: boolean;
  wait?: boolean;
  timeout_seconds?: number;
}

/** crates/yerd-ipc/src/worktree.rs - WorktreeProvision. */
export interface WorktreeProvision {
  provisioned: boolean;
  ready: boolean;
  state: WorktreeState;
  job_id?: string;
  path?: string;
  output?: string[];
  note?: string;
}

/** What removing a worktree did with its database. */
export type WorktreeDatabaseOutcome =
  | { outcome: "none" }
  | { outcome: "kept"; database: WorktreeDatabaseName }
  | { outcome: "dropped"; database: WorktreeDatabaseName };

/** `Response::Worktrees`. */
export interface WorktreesReply {
  worktrees: WorktreeInfo[];
  kept_databases?: KeptWorktreeDatabase[];
  location: WorktreeLocation;
}

/** `Response::WorktreeRemoved`. */
export interface WorktreeRemoved {
  database: WorktreeDatabaseOutcome;
  warnings?: string[];
}

/** crates/yerd-ipc/src/lan.rs - why a site may not work fully on another
 *  device. */
export type LanWarning =
  /** `APP_URL` or `ASSET_URL` in the site's `.env` points at a `.test` host. */
  | { kind: "local_env_url"; key: string }
  /** The site uses Vite, whose dev server and live reload stay on this machine. */
  | { kind: "vite" };

/** crates/yerd-ipc/src/lan.rs - a site open on the LAN. */
export interface LanSite {
  site: string;
  /** The site's saved LAN port (7400-7599). */
  port: number;
  /** `http://<lan-ip>:<port>`, present while LAN mode is on and the LAN
   *  address is known. */
  url?: string;
  /** Whether the daemon is listening on the port right now. */
  listening: boolean;
  warnings?: LanWarning[];
}

/** A freshly minted remote-setup code (`Response::RemoteSetup`). */
export interface RemoteSetupCode {
  code: string;
  url: string;
  script_sha256: string;
  expires_in_secs: number;
}

/** crates/yerd-ipc/src/response.rs - WordPressAdminUser, for the auto-login
 *  user picker (`Response::WordpressAdminUsers`). */
export interface WordPressAdminUser {
  login: string;
  display_name: string;
}

// ── status payloads (status.rs) ────────────────────────────────────────────

export interface PortStatus {
  requested: number;
  bound: number;
  fell_back: boolean;
}

export interface CaStatus {
  path: string;
  fingerprint: string;
  /** Tri-state: true / false / null = "probe could not determine" (NOT false). */
  trusted_system: boolean | null;
  /**
   * Whether the bundled PHP trusts the Yerd CA (managed `cacert.pem` present +
   * contains the CA). Optional/`null` when the feature is off or undeterminable.
   */
  php_trusts_ca?: boolean | null;
}

export interface SiteCounts {
  parked: number;
  linked: number;
  secured: number;
}

export type PoolRunState = "running" | "stopped" | "failed";

/** crates/yerd-ipc/src/status.rs - ServiceRunState. */
export type ServiceRunState = "running" | "stopped" | "failed";

/** crates/yerd-ipc/src/status.rs - ServiceStatus (integer-only fields). */
export interface ServiceStatus {
  service: string;
  display_name: string;
  installed_versions: string[];
  selected_version: string | null;
  state: ServiceRunState;
  pid: number | null;
  listen: string | null;
  port: number;
  enabled: boolean;
  supports_databases: boolean;
  /** The engine's second loopback port (ClickHouse's native protocol port).
   *  Omitted by the daemon for engines that bind one port. */
  secondary_port?: number;
  /** Whether the engine accepts free-form configuration overrides. Omitted by
   *  the daemon when false, and absent entirely from an older daemon. */
  supports_overrides?: boolean;
  /** The newer patch label on the installed release line, from the daemon's
   *  cached update check. Absent when up to date or unknown. */
  update_available?: string | null;
  /** A single-instance engine whose config entry outlived its last installed
   *  version, which blocks Add Service. Omitted by the daemon when false. */
  stale_entry?: boolean;
  /** Service type id (`"redis"`, `"reverb"`), distinct from `service` (the
   *  instance wire id, e.g. `"reverb:blog"`). Falls back to `service` when
   *  omitted by an older daemon. */
  type_id?: string;
  /** Linked site for a per-site instance; absent for single-instance engines. */
  site?: string | null;
  /** Last failure message when `state` is `"failed"`. */
  error?: string | null;
}

/** crates/yerd-ipc/src/status.rs - ServiceAvailability. */
export interface ServiceAvailability {
  service: string;
  available: string[];
  installed: string[];
  /** The newest label of each patch line and variant; absent from older daemons and when empty. */
  latest?: string[];
}

/** crates/yerd-ipc/src/status.rs - AddableServiceType (the "Add Service" dialog
 *  catalog). */
export interface AddableServiceType {
  type_id: string;
  display_name: string;
  multiplicity: "single" | "per_site";
  requires_site: boolean;
  requires_version: boolean;
  already_installed: boolean;
  available_versions: string[];
  default_port: number;
  suggested_port: number;
  /** A licence notice to show before installing (MongoDB's SSPL line); absent
   *  for every other type. */
  license_notice?: string;
  /** The newest label of each patch line and variant; absent from older daemons and when empty. */
  latest_versions?: string[];
}

/** crates/yerd-ipc/src/status.rs - WordPressVersionInfo. */
export interface WordPressVersionInfo {
  branch: string;
  latest: string;
  min_php: PhpVersion;
  max_php: PhpVersion;
}

export interface PhpPoolStatus {
  version: PhpVersion;
  installed_patch: string | null;
  state: PoolRunState;
  pid: number | null;
  listen: string | null;
  rss_bytes: number | null;
  update_available: string | null;
}

/** crates/yerd-ipc/src/status.rs - MailStatus. */
export interface MailStatus {
  enabled: boolean;
  port: number;
  /** Whether the SMTP listener actually bound (enabled && !listening = port busy). */
  listening: boolean;
  count: number;
  /** Captured emails not yet marked read (absent against an older daemon). */
  unread?: number;
}

/** crates/yerd-ipc/src/status.rs - MailSummary. */
export interface MailSummary {
  id: string;
  from: string;
  to: string[];
  subject: string;
  /** Unix epoch seconds; 0 when the Date header was absent/unparseable. */
  date_epoch: number;
  /** Whether the email has been marked read (absent against an older daemon). */
  read?: boolean;
  /** Site attributed from the SMTP EHLO/HELO host; absent when unknown. */
  site?: string;
}

/** crates/yerd-ipc/src/status.rs - MailHeader. */
export interface MailHeader {
  name: string;
  value: string;
}

/** crates/yerd-ipc/src/status.rs - MailAttachment. */
export interface MailAttachment {
  filename: string;
  content_type: string;
  /** Decoded byte count (before base64 encoding). */
  size: number;
  /** Standard (padded) base64-encoded attachment bytes. */
  data: string;
}

/** crates/yerd-ipc/src/status.rs - MailDetail. */
export interface MailDetail {
  id: string;
  from: string;
  to: string[];
  subject: string;
  date_epoch: number;
  headers: MailHeader[];
  /** Decoded text/html body (cid: images already rewritten to data: URLs). */
  html_body: string | null;
  text_body: string | null;
  /** Non-inline attachments. Omitted on the wire (and therefore undefined here)
   *  when the message has none, or when talking to an older daemon. */
  attachments?: MailAttachment[];
}

export interface StatusReport {
  daemon_pid: number;
  uptime_secs: number;
  /** Daemon process RSS in bytes (covers the in-process proxy + DNS). null = unknown. */
  daemon_rss_bytes: number | null;
  tld: string;
  http: PortStatus;
  https: PortStatus;
  dns_addr: string;
  ca: CaStatus;
  /** Tri-state - null means "unknown", never coerce to false. */
  resolver_installed: boolean | null;
  /** macOS: is the port forwarder carrying 80/443 to the rootless ports? true =
   *  privileged ports served via the redirect, false = not, null/undefined =
   *  unknown / not applicable (Linux binds directly after setcap). Omitted on the
   *  wire when not set (the Rust field is `#[serde(default, skip_serializing_if)]`,
   *  so it can be absent against a Linux/older daemon). */
  port_redirect?: boolean | null;
  /** True when a non-Yerd process is listening on a privileged web port (80/443)
   *  - a foreign squatter. Confirmed via the proxy's Server marker, so it never
   *  misreads Yerd as foreign. false = no conflict, null/undefined = not probed.
   *  Cross-platform (unlike port_redirect). */
  foreign_web_listener?: boolean | null;
  /** macOS: absolute path of the backup Yerd saved when installing the resolver
   *  replaced a pre-existing /etc/resolver/<tld>. Omitted (undefined) when nothing
   *  was replaced or the backup is older than the daemon's reporting window. */
  resolver_backup?: string | null;
  /** The address the configured TLD's resolver points at, present only when it
   *  differs from `dns_addr` (a stale or foreign resolver). */
  resolver_points_to?: string;
  default_php: PhpVersion;
  php: PhpPoolStatus[];
  sites: SiteCounts;
  /** Each entry is load × 100 (hundredths); render via formatLoadAvg. */
  load_avg: [number, number, number] | null;
  /** The daemon's own version (e.g. "2.0.1"). Empty/absent against a daemon
   *  predating version reporting (the Rust field is `#[serde(default)]`); render
   *  "unknown" in that case. */
  daemon_version: string;
  /** Per-service status. Omitted (undefined) by a daemon with no services
   *  (the Rust field is `#[serde(default, skip_serializing_if)]`). */
  services?: ServiceStatus[];
  /** Built-in mail-capture status. Omitted (undefined) by a daemon predating
   *  the feature (the Rust field is `#[serde(default, skip_serializing_if)]`, so
   *  it is never `null` on the wire - mirrors the `services?` convention). */
  mail?: MailStatus;
  /** Set when the daemon could bind neither the desired nor the fallback web
   *  ports: it runs degraded (no HTTP/HTTPS proxy). Carries the fallback ports
   *  it failed on. Omitted (undefined) on a healthy daemon. */
  web_unbound?: { http: number; https: number } | null;
  /** Set when the daemon couldn't bind its DNS responder port: it runs degraded
   *  (`*.test` names won't resolve through Yerd). Carries the configured DNS port
   *  it failed on. Omitted (undefined) on a healthy daemon. */
  dns_unbound?: number | null;
  /** A per-process id that changes on every (re)start. Clients use a *change* in
   *  it to confirm a restart completed (the re-exec preserves the pid). Omitted
   *  by a daemon predating the field. */
  boot_id?: number | null;
  /** Number of sites currently shared publicly (quick tunnels + named-tunnel
   *  exposed sites). Omitted/`0` when nothing is shared. */
  shared_sites?: number;
  /** Whether the proxy's symlink-escape protection is on. `true` = protection
   *  active (block symlinks resolving outside a site's document root); `false` =
   *  the user has opted out. Defaults to `true` (protected) when omitted by a
   *  daemon predating the field. */
  symlink_protection?: boolean;
  /** Sites whose apex label is shadowed by another site's explicit domain.
   *  Omitted/empty on a healthy config. */
  shadows?: DomainShadow[];
  /** Whether `yerd mcp` serves Yerd's tools to local AI agents. Defaults to
   *  `false` (opt-in) when omitted by a daemon predating the field. */
  mcp_enabled?: boolean;
  /** macOS: destination ports the installed loopback port forwarder (or a
   *  legacy pf anchor) carries 80/443 to. Compare with `http.bound`/`https.bound` to detect a
   *  stale redirect that black-holes on-host access. Omitted when not installed,
   *  unreadable, or not macOS. */
  port_redirect_targets?: { http: number; https: number } | null;
  /** macOS: same as `port_redirect_targets` for the LAN (`dev.yerd.lan`) anchor.
   *  A stale target here black-holes other devices while LAN mode is on. */
  lan_redirect_targets?: { http: number; https: number } | null;
  /** macOS: whether a pf redirect from an older Yerd is still installed, so
   *  80/443 still go through pf instead of the launchd port forwarder. Omitted
   *  when not macOS or undeterminable. */
  legacy_pf_redirect?: boolean | null;
  /** Installed Node releases with a newer patch (cached check). Absent when 0. */
  node_updates?: number;
  /** Installed tools (Node excluded) with a newer release (cached check).
   *  Absent when 0. */
  tool_updates?: number;
  /** Installed service engines with a newer patch label on their release
   *  line (cached check). Absent when 0. */
  service_updates?: number;
  /** Unix seconds of the last tool update check; absent if never checked since
   *  the daemon started. */
  tools_checked_at?: number | null;
  /** The interface language the daemon renders in. Omitted by a daemon
   *  predating the field, in which case the GUI keeps its own language. */
  language?: Language;
  /** Whether LAN mode is configured on. Applied on the daemon's next start. */
  lan_enabled?: boolean;
  /** The host's LAN IPv4, present while LAN mode is active. */
  lan_ip?: string;
  /** Whether the remote-setup listener bound. Omitted while LAN mode is off. */
  lan_setup_bound?: boolean;
}

/** An interface language Yerd ships. Mirrors `yerd_core::Language`. */
export type Language = "en" | "fr" | "es" | "nl" | "de" | "zh";

/** One apex-shadow relationship: `site`'s apex is claimed by `shadowed_by`. */
export interface DomainShadow {
  site: string;
  shadowed_by: string;
}

export type Severity = "ok" | "warn" | "fail";

export type DiagnosisCode =
  | "daemon_down"
  | "port_fallback"
  | "web_ports_unbound"
  | "foreign_web_listener"
  | "dns_port_unbound"
  | "ca_not_trusted"
  | "ca_not_trusted_by_browsers"
  | "resolver_not_installed"
  | "resolver_points_elsewhere"
  | "stale_resolver"
  | "tld_not_resolving"
  | "no_php_installed"
  | "default_php_not_installed"
  | "fpm_pool_failed"
  | "php_update_available"
  | "no_sites"
  | "resolver_backup_saved"
  | "service_failed"
  | "service_override_invalid"
  | "bin_dir_not_on_path"
  | "php_ca_not_trusted"
  | "symlink_protection_disabled"
  | "domain_shadowed"
  | "port_redirect_stale"
  | "lan_redirect_stale"
  | "legacy_port_redirect"
  | "outbound_proxy_unreachable"
  | "outbound_proxy_pac_unsupported"
  | "stale_service_entry"
  | "all_good";

export interface Diagnosis {
  code: DiagnosisCode;
  severity: Severity;
  title: string;
  detail: string;
  remedy: string | null;
}

export interface FixResult {
  code: DiagnosisCode;
  ok: boolean;
  message: string;
}

export interface FixReport {
  performed: FixResult[];
  manual: Diagnosis[];
}

// ── dumps (dump.rs) ─────────────────────────────────────────────────────────

/** crates/yerd-ipc/src/dump.rs - DumpCategory (the viewer tabs). */
export type DumpCategory =
  | "dump"
  | "query"
  | "job"
  | "view"
  | "request"
  | "log"
  | "cache"
  | "http";

/**
 * crates/yerd-ipc/src/dump.rs - DumpEvent. `payload` is category-specific and
 * opaque to the daemon; the viewer renders it per `category` (see the
 * `yerd-php-ext` architecture doc for the per-category shape).
 */
export interface DumpEvent {
  id: number;
  category: DumpCategory;
  /** Capture time, Unix epoch milliseconds. */
  ts_ms: number;
  /** Originating `.test` site; may be empty. */
  site: string;
  /** Stable per-request id, so the viewer groups rows by request. */
  request_id: string;
  payload: Record<string, unknown>;
}

/** crates/yerd-ipc/src/dump.rs - DumpCounts (current per-category buffer counts). */
export interface DumpCounts {
  dumps: number;
  queries: number;
  jobs: number;
  views: number;
  requests: number;
  logs: number;
  cache: number;
  http: number;
}

/** crates/yerd-ipc/src/dump.rs - DumpExtStatus (per-version extension presence). */
export interface DumpExtStatus {
  version: PhpVersion;
  present: boolean;
  /** True for legacy (< 8.2) versions, which never capture dumps. */
  legacy?: boolean;
}

// ── insights (insights.rs) ──────────────────────────────────────────────────

/** crates/yerd-ipc/src/insights.rs - InsightsRange. */
export type InsightsRange = "5m" | "1h" | "24h";

/** crates/yerd-ipc/src/insights.rs - InsightsSort. */
export type InsightsSort = "recent" | "slowest";

/** crates/yerd-ipc/src/insights.rs - InsightsRouteKind. */
export type InsightsRouteKind = "template" | "script" | "path";

/** crates/yerd-ipc/src/insights.rs - InsightsIssueKind. */
export type InsightsIssueKind = "n_plus_one" | "duplicate" | "slow_query" | "large_read" | "too_many_queries";

/** crates/yerd-ipc/src/insights.rs - InsightsTimePart. */
export type InsightsTimePart = "app" | "db" | "http" | "wait";

/** crates/yerd-ipc/src/insights.rs - InsightsThresholds. */
export interface InsightsThresholds {
  n_plus_one_min: number;
  duplicate_min: number;
  slow_query_ms: number;
  large_read_rows: number;
  max_queries: number;
}

/** crates/yerd-ipc/src/insights.rs - InsightsKpis. Optional fields are omitted when unknown. */
export interface InsightsKpis {
  p50_ms?: number;
  p95_ms?: number;
  p50_delta_ms?: number;
  p95_spike_ms?: number;
  /** Unix epoch milliseconds. */
  p95_spike_at_ms?: number;
  requests: number;
  per_minute: number;
  static_skipped: number;
  failed_pct: number;
  s5xx: number;
  s4xx: number;
  queries_avg?: number;
  queries_max: number;
  /** `METHOD label`. */
  queries_max_route?: string;
}

/** crates/yerd-ipc/src/insights.rs - InsightsPoint. */
export interface InsightsPoint {
  t_ms: number;
  count: number;
  p50_ms?: number;
  p95_ms?: number;
  errors: number;
}

/** crates/yerd-ipc/src/insights.rs - InsightsSlice. */
export interface InsightsSlice {
  part: InsightsTimePart;
  /** Fraction of the total, 0..1. */
  share: number;
  mean_ms: number;
}

/** crates/yerd-ipc/src/insights.rs - InsightsRoute. */
export interface InsightsRoute {
  method: string;
  label: string;
  kind: InsightsRouteKind;
  name?: string;
  action?: string;
  requests: number;
  p50_ms?: number;
  p95_ms?: number;
  share: number;
  queries_per_request?: number;
  issue_kinds?: InsightsIssueKind[];
}

/** crates/yerd-ipc/src/insights.rs - InsightsQuery. */
export interface InsightsQuery {
  fingerprint: string;
  count: number;
  total_ms: number;
  mean_ms: number;
  route_label?: string;
}

/** crates/yerd-ipc/src/insights.rs - InsightsIssue. `key` is 16 lowercase hex chars. */
export interface InsightsIssue {
  key: string;
  kind: InsightsIssueKind;
  sql?: string;
  hint: string;
  file?: string;
  line?: number;
  route_method?: string;
  route_label?: string;
  occurrences: number;
  affected_requests: number;
  impact_ms: number;
  max_in_request: number;
  last_request_id?: string;
  last_request_ts_ms?: number;
  dismissed?: boolean;
}

/** crates/yerd-ipc/src/insights.rs - InsightsOverview. */
export interface InsightsOverview {
  range: InsightsRange;
  kpis: InsightsKpis;
  cold: number;
  dropped_requests: number;
  dropped_frames: number;
  ext_seen: boolean;
  ext_available: boolean;
  series: InsightsPoint[];
  breakdown: InsightsSlice[];
  routes: InsightsRoute[];
  queries: InsightsQuery[];
  issues: InsightsIssue[];
}

/** crates/yerd-ipc/src/insights.rs - InsightsRequestSummary. */
export interface InsightsRequestSummary {
  id: string;
  ts_ms: number;
  method: string;
  path: string;
  route_label: string;
  route_name?: string;
  route_action?: string;
  status: number;
  duration_ms: number;
  ext_duration_ms?: number;
  bytes: number;
  content_type?: string;
  cold?: boolean;
  aborted?: boolean;
  traced?: boolean;
  queries: number;
  dumps: number;
  logs: number;
  issue_kinds?: InsightsIssueKind[];
  db_ms?: number;
  http_ms?: number;
  wait_ms?: number;
  app_ms?: number;
}

/** crates/yerd-ipc/src/insights.rs - InsightsEvent. */
export interface InsightsEvent {
  idx: number;
  category: DumpCategory;
  t_us?: number;
  dur_us?: number;
  payload: Record<string, unknown>;
}

/** crates/yerd-ipc/src/insights.rs - InsightsRequestIssue. */
export interface InsightsRequestIssue {
  kind: InsightsIssueKind;
  key: string;
  event_indices: number[];
  count: number;
  time_ms: number;
  file?: string;
  line?: number;
  hint: string;
  /** Whether the site's issue with this key is dismissed. Absent means false. */
  dismissed?: boolean;
}

/** crates/yerd-ipc/src/insights.rs - InsightsLifecycle. Microseconds from PHP request start. */
export interface InsightsLifecycle {
  booted_us?: number;
  controller_us?: number;
  handled_us?: number;
}

/** crates/yerd-ipc/src/insights.rs - InsightsRequestDetail. */
export interface InsightsRequestDetail {
  summary: InsightsRequestSummary;
  events: InsightsEvent[];
  issues: InsightsRequestIssue[];
  truncated?: boolean;
  lifecycle?: InsightsLifecycle;
}

// ── site creation (create.rs) ───────────────────────────────────────────────
// Unlike most requests, the GUI *does* build this payload (the wizard), so the
// spec types live here and are sent via `createSite`.

/** StarterKit unit variants (externally tagged enum). */
export type StarterKitTag = "none" | "react" | "vue" | "livewire" | "svelte";
/** StarterKit: a unit tag, or a community kit `{ community: "<package>" }`. */
export type StarterKit = StarterKitTag | { community: string };

export type AuthProvider = "laravel" | "work_os" | "none";
export type Testing = "pest" | "php_unit";
export type Database = "sqlite" | "mysql" | "mariadb" | "pgsql" | "sqlsrv";
export type JsRuntime = "npm" | "bun" | "pnpm" | "skip";

/** crates/yerd-ipc/src/create.rs - LaravelOptions. */
export interface LaravelOptions {
  starter_kit: StarterKit;
  auth: AuthProvider;
  livewire_class_components: boolean;
  teams: boolean;
  testing: Testing;
  database: Database;
  js: JsRuntime;
  git: boolean;
  boost: boolean;
  /** Installed Node release to build with and save as the site's preference. Omitted for the default. */
  node?: string;
}

export type WordPressDbEngine = "mysql" | "mariadb";

/** crates/yerd-ipc/src/create.rs - WordPressDatabase. */
export interface WordPressDatabase {
  engine: WordPressDbEngine;
  name: string;
}

/** crates/yerd-ipc/src/create.rs - WordPressOptions. */
export interface WordPressOptions {
  /** `null` installs the latest stable release. */
  core_version: string | null;
  locale: string;
  admin_user: string;
  admin_email: string;
  admin_password: string;
  site_title: string;
  table_prefix: string;
  database: WordPressDatabase;
}

/**
 * Framework is internally tagged on `framework`. The Rust variant is spelled
 * `Wordpress` (one capital) so `rename_all = "snake_case"` produces the wire
 * tag `"wordpress"` rather than `"word_press"` - see create.rs's doc comment.
 */
export type Framework =
  | { framework: "laravel"; options: LaravelOptions }
  | { framework: "wordpress"; options: WordPressOptions }
  | { framework: "laravel_rust"; options: LaravelRustOptions }
  | { framework: "laravel_go"; options: LaravelGoOptions }
  | { framework: ComposerFramework };

/** crates/yerd-ipc/src/create.rs - LaravelRustDatabase. */
export type LaravelRustDatabase = "sqlite" | "postgres" | "mysql";

/** crates/yerd-ipc/src/create.rs - LaravelRustOptions. */
export interface LaravelRustOptions {
  database: LaravelRustDatabase;
}

/** crates/yerd-ipc/src/create.rs - LaravelGoOptions (the same database choices as Laravel Rust). */
export interface LaravelGoOptions {
  database: LaravelRustDatabase;
}

/** Frameworks scaffolded with `composer create-project`, which take no options. */
export type ComposerFramework = "codeigniter" | "cakephp" | "slim";

/** crates/yerd-ipc/src/create.rs - CreateSiteSpec. */
export interface CreateSiteSpec {
  name: string;
  /** Directory the new project dir is created inside (parked root or any folder). */
  parent_dir: string;
  php: PhpVersion;
  secure: boolean;
  framework: Framework;
}

/** crates/yerd-ipc/src/create.rs - JobState. */
export type JobState = "running" | "succeeded" | "failed" | "cancelled";

// ── response variants (response.rs) ────────────────────────────────────────

export interface PhpUpdate {
  version: PhpVersion;
  installed: string;
  latest: string;
}

/** One registered custom PHP extension (see the `php_extensions` response). */
export interface PhpExtInfo {
  name: string;
  path: string;
  zend: boolean;
  /** Whether the `.so` currently exists on disk (false = broken registration). */
  present: boolean;
}

/** One Xdebug mode (a member of the `xdebug.mode` list). `off` is not a mode:
 *  turning Xdebug off is the toggle's job. */
export type XdebugMode =
  | "debug"
  | "develop"
  | "coverage"
  | "profile"
  | "trace"
  | "gcstats";

/** When Xdebug starts a session: on every request, or only with a trigger. */
export type XdebugStart = "always" | "trigger";

/** One PHP version's Xdebug settings (see the `php_versions` response). */
export interface XdebugSettings {
  enabled: boolean;
  modes: XdebugMode[];
  start: XdebugStart;
}

export type ErrorCode =
  | "not_found"
  | "already_exists"
  | "invalid_path"
  | "port_in_use"
  | "extension_load_failed"
  | "legacy_restricted"
  | "xdebug_unavailable"
  | "invalid_setting"
  | "project_file_invalid"
  | "process_start_failed"
  | "process_refused"
  | "tld_elevation_required"
  | "worktree_dirty"
  | "database_kept"
  | "internal";

/** One whole-host reverse proxy (`{name}.{tld}` → `target`). Reply element of a
 *  `"proxies"` response. */
export interface ProxyEntry {
  name: string;
  target: string;
  secure: boolean;
  /** Primary (canonical) domain FQDN, present only when it differs from the
   *  default `{name}.{tld}` apex (omitted otherwise). */
  primary_domain?: string;
  /** Full effective routable domain set as FQDNs, in router order (apex-first,
   *  so the primary is not necessarily first - match `primary_domain` by value).
   *  Present only for a customised proxy (omitted for a default apex-only one). */
  domains?: string[];
}

/** One per-site path-prefix reverse-proxy rule (`{site}{prefix}` → `target`).
 *  Reply element of a `"proxies"` response. */
export interface ProxyRuleEntry {
  site: string;
  prefix: string;
  target: string;
  /** Display name of the per-site service that owns this rule (e.g. `Reverb`
   *  for its `/app` rule). The daemon refuses to edit it, since the service
   *  re-points it at its own port. Omitted for an ordinary rule. */
  managed_by?: string;
}

/** One per-site path-prefix routing rule (`{site}{prefix}` → a file at `target`,
 *  relative to the site's web root). Reply element of a `"routes"` response.
 *  Unlike {@link ProxyRuleEntry}, whose target is an upstream URL, this resolves
 *  inside the site itself. */
export interface RouteRuleEntry {
  site: string;
  prefix: string;
  target: string;
}

/** One per-site custom response header, added to every response the site
 *  serves. Reply element of a `"response_headers"` response. */
export interface ResponseHeaderEntry {
  site: string;
  name: string;
  value: string;
}

/** A project directory's `.yerd.toml`: the existing file, or a draft rendered
 *  from the site there (or defaults). Reply to `project_config_draft` and
 *  `export_project_config`. */
export interface ProjectConfig {
  /** Absolute path of the `.yerd.toml`. */
  file: string;
  /** Whether the file exists on disk (always true after an export). */
  exists: boolean;
  /** The site at the project directory, if it is one. */
  site: string | null;
  /** The file's declared `name`, if any. */
  name: string | null;
  /** The file's TOML text. */
  contents: string;
  /** The file's `[[processes]]`, in declaration order (empty when none). */
  processes: SiteProcessSpec[];
  /** `sha256:<hex>` of the file's `[[processes]]` block, or null when it has
   *  none. Echoed as `applyProjectConfig`'s `trustProcesses` once the user
   *  confirms the commands. */
  processes_digest: string | null;
  /** Whether the site already trusts exactly this `[[processes]]` block. */
  processes_trusted: boolean;
}

/** The `project_config` reply as sent: the process keys are omitted when
 *  empty, so {@link ProjectConfig} fills them in. */
export type ProjectConfigWire = Omit<
  ProjectConfig,
  "processes" | "processes_digest" | "processes_trusted"
> & {
  processes?: SiteProcessSpec[];
  processes_digest?: string;
  processes_trusted?: boolean;
};

/** A tool whose per-site settings Yerd can import. */
export type MigrationTool = "herd" | "valet" | "lerd" | "flock" | "envkit";

/** A setting that was not imported, with the daemon's localised reason. */
export interface MigrationNote {
  setting: string;
  value: string;
  reason: string;
}

/** Another tool's settings for a project folder, translated to a
 *  `.yerd.toml`. Reply to `migration_preview`. `tool` and `contents` are null
 *  when nothing was detected, several tools match and none was named, or the
 *  folder already has a `.yerd.toml`. */
export interface MigrationPreview {
  file: string;
  project_file_exists: boolean;
  site: string | null;
  detected: MigrationTool[];
  tool: MigrationTool | null;
  contents: string | null;
  unmapped: MigrationNote[];
  processes: SiteProcessSpec[];
  processes_digest: string | null;
  processes_trusted: boolean;
}

/** The `migration_preview` reply as sent: the process keys are omitted when
 *  empty. */
export type MigrationPreviewWire = Omit<
  MigrationPreview,
  "processes" | "processes_digest" | "processes_trusted"
> & {
  processes?: SiteProcessSpec[];
  processes_digest?: string;
  processes_trusted?: boolean;
};

/** A site whose settings another tool can import. */
export interface MigrationCandidate {
  site: string;
  path: string;
  tools: MigrationTool[];
}

/** Reply to `migration_candidates`. `bulk_available` lists the tools whose
 *  registry was found on this machine, so a bulk import is offered. */
export interface MigrationCandidates {
  candidates: MigrationCandidate[];
  bulk_available: MigrationTool[];
}

/** A parked folder in a bulk import plan. */
export interface MigrationParkedDir {
  path: string;
  already_parked: boolean;
}

/** What a bulk import does for one site. */
export type MigrationSiteAction = "link" | "already_site" | "skip";

/** One site in a bulk import plan. Optional keys are omitted on the wire when
 *  empty. */
export interface MigrationPlanSite {
  name: string;
  path: string;
  action: MigrationSiteAction;
  conflict?: string;
  project_file_exists: boolean;
  contents?: string;
  unmapped?: MigrationNote[];
  processes?: SiteProcessSpec[];
  processes_digest?: string;
}

/** One whole-host proxy in a bulk import plan. */
export interface MigrationPlanProxy {
  name: string;
  url: string;
  secure: boolean;
  conflict?: string;
  unmapped?: MigrationNote[];
}

/** A bulk import dry run. Reply to `migration_plan`. */
export interface MigrationPlan {
  tool: MigrationTool;
  source_found: boolean;
  parked: MigrationParkedDir[];
  sites: MigrationPlanSite[];
  proxies: MigrationPlanProxy[];
  unmapped?: MigrationNote[];
}

/** Whether a site process is a one-shot step or a long-running daemon. */
export type ProcessKind = "run" | "daemon";

/** When a site process is started. */
export type ProcessMode = "on_request" | "always" | "manual";

/** The graceful signal sent to a process group on stop. */
export type StopSignal = "term" | "int" | "quit";

/** How a `daemon` process proves it is ready; absent means "still alive
 *  after the global `alive_secs`". */
export type Readiness = { tcp: number } | { file: string } | { delay: number };

/** One site process definition (mirrors `yerd_ipc::SiteProcessSpec`). */
export interface SiteProcessSpec {
  name: string;
  command: string;
  /** Working directory relative to the site's document root. */
  cwd?: string;
  kind: ProcessKind;
  mode: ProcessMode;
  readiness?: Readiness;
  stop_signal: StopSignal;
  /** Per-process stop grace override, in seconds; absent uses the global default. */
  stop_grace_secs?: number;
}

/** A site's warm-up phase. */
export type SiteProcessPhase = "cold" | "warming_up" | "ready" | "failed" | "stopping";

/** One process's run state. */
export type ProcessRunState = "stopped" | "starting" | "running" | "exited" | "failed" | "stopping";

/** One process's definition plus its live status. */
export interface SiteProcessStatus {
  spec: SiteProcessSpec;
  state: ProcessRunState;
  pid?: number;
  exit_code?: number;
  restarts: number;
  last_error?: string;
  /** The stop grace in effect: the override or the global default. */
  stop_grace_secs: number;
}

/** One site's processes, overrides and phase. Reply element of a
 *  `"site_processes"` response. */
export interface SiteProcessesEntry {
  site: string;
  /** The idle timeout in effect, in minutes. */
  idle_timeout_minutes: number;
  /** The site's override; absent means the global default applies. */
  idle_timeout_override?: number;
  /** Whether tunnel and LAN traffic may start processes, in effect. */
  wake_on_shared: boolean;
  /** The site's override; absent means the global default applies. */
  wake_on_shared_override?: boolean;
  phase: SiteProcessPhase;
  last_error?: string;
  processes: SiteProcessStatus[];
}

/** The global site-process defaults (mirrors `yerd_core::SiteProcessDefaults`). */
export interface SiteProcessDefaults {
  idle_minutes: number;
  hold_secs: number;
  failure_cooldown_secs: number;
  run_timeout_secs: number;
  alive_secs: number;
  stop_grace_secs: number;
  wake_on_shared: boolean;
  /** MiB a process log may reach before it is rotated to `<name>.log.1`. */
  log_max_mb: number;
}

/** One field of {@link SiteProcessDefaults}, named to reset it. */
export type SiteProcessDefaultField = keyof SiteProcessDefaults;

/** The defaults in effect plus the built-in values a reset restores. */
export interface SiteProcessDefaultsState {
  defaults: SiteProcessDefaults;
  built_in: SiteProcessDefaults;
}

/** A Laravel Rust site's serving state (mirrors `yerd_ipc::LaravelRustStatus`). */
export interface LaravelRustStatus {
  site: string;
  /** The loopback port Yerd proxies the site to. */
  port: number;
  /** Whether the site has the Yerd-managed `laravel-rust` process. */
  managed: boolean;
  /** The command that serves the site on its port when run by hand. */
  manual_command: string;
  /** Present when `src/app.rs` has no `trust_proxies` call: the line to add. */
  trust_proxies_hint?: string;
}

/** A Laravel Go site's serving state (mirrors `yerd_ipc::LaravelGoStatus`). */
export interface LaravelGoStatus {
  site: string;
  /** The loopback port Yerd proxies the site to. */
  port: number;
  /** Whether the site has the Yerd-managed `laravel-go` process. */
  managed: boolean;
  /** The command that serves the site on its port when run by hand. */
  manual_command: string;
  /** Present when `bootstrap/app.go` sets no `m.Proxies`: the line to add. */
  trust_proxies_hint?: string;
  /** Present when the Go the server would run is missing, too old or
   *  unknown: the daemon's message, with the fix. */
  go_problem?: string;
}

/**
 * Response is internally tagged on `type`. The bridge returns the decoded
 * Response directly; helpers below narrow it. A `Response::Error` is converted
 * to a thrown `IpcError` by the client layer, so views never see `type:error`.
 */
export type Response =
  | { type: "pong" }
  | { type: "sites"; sites: SiteEntry[] }
  | { type: "lan_site"; site: LanSite }
  | { type: "lan_sites"; active: boolean; running: boolean; sites: LanSite[] }
  | {
      type: "remote_setup";
      code: string;
      url: string;
      script_sha256: string;
      expires_in_secs: number;
    }
  | { type: "ok" }
  | { type: "error"; code: ErrorCode; message: string }
  | { type: "parked"; paths: string[] }
  | { type: "proxies"; proxies: ProxyEntry[]; rules: ProxyRuleEntry[] }
  | { type: "routes"; rules: RouteRuleEntry[] }
  | { type: "response_headers"; headers: ResponseHeaderEntry[] }
  | ({ type: "project_config" } & ProjectConfigWire)
  | ({ type: "migration_preview" } & MigrationPreviewWire)
  | ({ type: "migration_candidates" } & MigrationCandidates)
  | { type: "migration_plan"; plan: MigrationPlan }
  | { type: "site_processes"; sites: SiteProcessesEntry[] }
  | { type: "site_process_logs"; lines: string[] }
  | ({ type: "site_process_defaults" } & SiteProcessDefaultsState)
  | { type: "laravel_rust_status"; status: LaravelRustStatus }
  | { type: "laravel_go_status"; status: LaravelGoStatus }
  | { type: "adminer_url"; url: string }
  | ({ type: "worktrees" } & WorktreesReply)
  | ({ type: "worktree_provision" } & WorktreeProvision)
  | ({ type: "worktree_removed" } & WorktreeRemoved)
  | {
      type: "info";
      dns_addr: string;
      tld: string;
      ca_path: string;
      ca_fingerprint: string;
      /** Rootless bound ports; `#[serde(default)]` on the Rust side → may be
       *  absent (0) against an older daemon. */
      http_port?: number;
      https_port?: number;
      /** Configured rootless fallback ports (what Settings edits). Distinct from
       *  `http_port`/`https_port`, which are the *bound* ports. `#[serde(default)]`
       *  → may be absent (0) against an older daemon. */
      fallback_http?: number;
      fallback_https?: number;
      /** Configured DNS responder port (what Settings edits). Distinct from
       *  `dns_addr`, which is the *bound* address. `#[serde(default)]` → may be
       *  absent (0) against an older daemon. */
      dns_port?: number;
    }
  | {
      type: "php_versions";
      installed: PhpVersion[];
      default: PhpVersion;
      updates?: PhpUpdate[];
      settings?: Record<string, string>;
      /** Sparse per-version overrides of `settings`, keyed by version string
       *  (e.g. `"8.3"`). Absent when no overrides are set / older daemon. */
      version_settings?: Record<PhpVersion, Record<string, string>>;
      /** Free-form per-version ini directives keyed by version string. Absent
       *  when none are set / older daemon. */
      directives?: Record<PhpVersion, Record<string, string>>;
      /** Per-version FPM pool overrides (currently only `max_children`) keyed
       *  by version string. A version that is absent runs the built-in
       *  default of 16. Absent when none are set / older daemon. */
      pool?: Record<PhpVersion, Record<string, string>>;
      /** Installed versions whose PHP build includes the FFI extension. Absent
       *  when none do / older daemon. */
      ffi_versions?: PhpVersion[];
      /** Whether libvips (needed by php-vips) was found on the host. Absent
       *  when the daemon doesn't check on this OS / older daemon. */
      libvips_found?: boolean | null;
      /** Per-version Xdebug settings keyed by version string. Only versions
       *  whose settings differ from the default (off, debug, always) appear.
       *  Absent when none are configured / older daemon. */
      xdebug?: Record<PhpVersion, XdebugSettings>;
      /** Installed versions a bundled Xdebug is published for on this host.
       *  Absent when none / older daemon. */
      xdebug_versions?: PhpVersion[];
    }
  | {
      type: "available_php";
      available: PhpVersion[];
      installed: PhpVersion[];
      /** Installable legacy (< 8.2) minors from php-legacy.json; omitted when none. */
      legacy?: PhpVersion[];
    }
  | {
      type: "php_extensions";
      /** Registered extensions keyed by version string (e.g. `"8.5"`). */
      by_version: Record<PhpVersion, PhpExtInfo[]>;
    }
  | { type: "status"; report: StatusReport }
  | { type: "diagnoses"; items: Diagnosis[] }
  | { type: "doctor_fix"; report: FixReport }
  | { type: "services"; services: ServiceStatus[] }
  | { type: "available_services"; services: ServiceAvailability[] }
  | { type: "addable_services"; types: AddableServiceType[] }
  | { type: "service_instance_id"; id: string }
  | { type: "wordpress_versions"; versions: WordPressVersionInfo[] }
  | { type: "wordpress_login_token"; token: string }
  | { type: "wordpress_admin_users"; users: WordPressAdminUser[] }
  | { type: "service_logs"; lines: string[] }
  | { type: "php_logs"; lines: string[] }
  | { type: "service_overrides"; overrides: Record<string, string> }
  | { type: "databases"; databases: DatabaseSummary[] }
  | { type: "db_snapshots"; snapshots: DbSnapshotSummary[]; keep: number }
  | { type: "buckets"; buckets: BucketSummary[] }
  | { type: "bucket_stats"; objects: number; bytes: number }
  | { type: "bucket_dropped"; objects_removed: number }
  | { type: "s3_credentials"; endpoint: string; access_key: string; secret_key?: string }
  | {
      type: "dumps";
      events: DumpEvent[];
      removed_ids: number[];
      counts: DumpCounts;
      latest_id: number;
      /** Smallest id still buffered; drop any held id below this. */
      min_live_id: number;
    }
  | {
      type: "dumps_status";
      enabled: boolean;
      port: number;
      running: boolean;
      /** Whether logs persist across requests (off = clear on each new request). */
      persist: boolean;
      extensions: DumpExtStatus[];
      counts: DumpCounts;
      /** Resolved per-feature flags (every key present). */
      features: Record<string, boolean>;
    }
  | {
      type: "insights_status";
      sites: string[];
      thresholds: InsightsThresholds;
      capture_enabled: boolean;
      open_issues: number;
    }
  | { type: "insights_overview"; overview: InsightsOverview }
  | { type: "insights_requests"; requests: InsightsRequestSummary[] }
  | { type: "insights_request"; request: InsightsRequestDetail }
  | { type: "mails"; mails: MailSummary[] }
  | { type: "mail"; mail: MailDetail }
  | { type: "tools"; tools: ToolStatus[] }
  | { type: "node_versions"; installed: NodeRelease[] }
  | { type: "available_node"; majors: MajorLine[] }
  | {
      type: "node_site";
      /** The saved site preference (a selector), when one is set. */
      preference?: string;
      /** The nearest `.nvmrc` / `.node-version` inside the site, when found. */
      project_file?: NodeProjectFile;
      /** The exact installed release the site resolves to. */
      effective?: string;
      /** Where `effective` came from. */
      source?: NodeSource;
      /** Why no release could be resolved (missing release, unreadable file, unknown site). */
      error?: string;
      /** The chosen selector that matches no installed release, so it can be installed. */
      missing?: string;
    }
  | { type: "node_sites"; sites: NodeSiteEntry[] }
  | {
      type: "release_notes";
      /** The running release's notes; absent when none are published. */
      current?: ReleaseNotesEntry;
      /** Earlier stable releases, newest first. */
      earlier: ReleaseNotesEntry[];
    }
  | {
      type: "contributors";
      /** Human contributors, most contributions first. */
      contributors: Contributor[];
      /** How many contributors are listed. */
      total: number;
    }
  | { type: "network_settings"; settings: NetworkSettings }
  | { type: "network_test"; result: NetworkTestResult }
  | { type: "job_started"; job_id: string }
  | {
      type: "job_progress";
      state: JobState;
      phase: string;
      /** Log lines newer than the polled cursor, oldest first. */
      log: string[];
      next_cursor: number;
      error: string | null;
    }
  | {
      type: "update_status";
      /** The running Yerd version. */
      current: string;
      /** Highest stable version available, or null if none/unknown. */
      latest_stable: string | null;
      /** Highest edge (pre-release-inclusive) version available, or null. */
      latest_edge: string | null;
      /** The channel this check resolved against. */
      channel: UpdateChannel;
      /** Whether a newer version is available on `channel`. */
      available: boolean;
      /** The version `channel` would update to, or null when up to date. */
      target: string | null;
      /** Running a pre-release ahead of stable (stable would be a downgrade). */
      ahead_of_stable: boolean;
      /** Whether these figures are from a live fetch or a cached fallback. */
      source: "live" | "cached" | "unverified";
      /** Unix epoch (seconds) when this result was obtained, for a "last
       *  checked …" display. Absent/undefined when never checked. */
      checked_at_epoch?: number;
    }
  | {
      type: "tunnels";
      tunnels: TunnelInfo[];
      cloudflared: CloudflaredStatus;
    }
  | {
      type: "tunnel_providers";
      providers: TunnelProviderStatus[];
      default_provider: TunnelProvider;
    }
  | {
      type: "named_tunnels";
      tunnels: NamedTunnelMeta[];
      sites: SiteHostname[];
      /** Authorized Cloudflare zone (domain), when resolvable. */
      zone?: string;
    }
  | ({ type: "groups" } & GroupsState);

/** crates/yerd-config/src/schema.rs - GroupsSection (mirrored on the wire by the
 *  daemon's `Response::Groups`). Groups are a GUI organisational overlay for the
 *  Sites view; they do not affect routing. */
export interface GroupsState {
  /** Group display names, in display order (the index is the ordering). */
  order: string[];
  /** Per-site membership: site name → group name. A site absent from the map is
   *  ungrouped (the synthetic "Unallocated" bucket). */
  members: Record<string, string>;
}

/** Self-update release channel (mirrors `yerd_ipc::Channel`). */
export type UpdateChannel = "stable" | "edge";

/** crates/yerd-ipc/src/status.rs - ToolStatus. */
export interface ToolStatus {
  id: string;
  display_name: string;
  installed: boolean;
  version: string | null;
  binaries: string[];
  /**
   * Not Yerd-managed but available on the user's PATH (Homebrew / fnm / global
   * install). Skipped on the wire when false (hence optional). Mutually
   * exclusive with `installed`.
   */
  external?: boolean;
  /**
   * Where the external tool was found on the user's PATH (e.g.
   * `/opt/homebrew/bin/node`), when `external` is true. Also set when a copy
   * older than the tool's minimum was found (then `external` is false and
   * `external_version` says what was found). Not guaranteed to be absolute. Skipped on the wire (key absent, not null) when there's nothing
   * to report.
   */
  external_path?: string;
  /** Newer published version of a managed, installed tool; absent otherwise. */
  update_available?: string;
  /**
   * Versions of the other commands a tool bundles (e.g. `cargo` and `rustc`
   * for rustup). Empty for most tools and skipped on the wire (hence optional).
   */
  components?: ToolComponent[];
  /**
   * Version of a copy found on the user's PATH, set only for tools whose
   * version Yerd checks (only `go` today). Present with `external` false when
   * the copy is older than the tool's minimum. Absent otherwise.
   */
  external_version?: string;
  /**
   * The web tool this tool is served as (only `adminer` today): its domain and
   * the site or proxy shadowing it. Absent for every other tool.
   */
  web_tool?: WebToolStatus;
  /** The default toolchain a detected rustup reports (`rustup default`), set
   *  only when it isn't a stable channel (e.g. `1.85.0-aarch64-apple-darwin`),
   *  so `rustup update stable` won't move it. Only on `rustup`. */
  default_toolchain?: string | null;
}

/** crates/yerd-ipc/src/status.rs - WebToolStatus. */
export interface WebToolStatus {
  /** The full domain the tool answers, e.g. `adminer.test`. */
  domain: string;
  /** The site or proxy that claims this domain and wins over the tool. */
  conflict: string | null;
}

/** crates/yerd-ipc/src/status.rs - ToolComponent. A command bundled with a tool. */
export interface ToolComponent {
  /** The command name, e.g. `cargo`. */
  name: string;
  /** Its reported version, or null when it couldn't be read. */
  version: string | null;
}

// ── node versions (crates/yerd-ipc/src/node.rs, crates/yerd-core/src/node.rs) ──

/** crates/yerd-core/src/node.rs - NodeSource. Where a site's Node version comes from. */
export type NodeSource = "nvmrc" | "node-version" | "site" | "default";

/** crates/yerd-ipc/src/node.rs - NodePreferenceRef. A saved per-project preference. */
export interface NodePreferenceRef {
  /** Canonical project root the preference is keyed by. */
  root: string;
  /** The registered site with that root, when there is one. */
  site?: string;
}

/** crates/yerd-ipc/src/node.rs - NodeRelease. One installed Node release. */
export interface NodeRelease {
  /** Exact version, e.g. `22.12.0`. */
  version: string;
  lts: boolean;
  /** LTS codename (e.g. `Jod`), when known. */
  codename?: string;
  /** This release is what the effective global default resolves to. */
  default: boolean;
  /** Uninstalling is refused: others remain and the global default would no longer resolve. */
  uninstall_blocked: boolean;
  /** Saved preferences an uninstall of this release would clear. Omitted when empty. */
  clears_preferences?: NodePreferenceRef[];
  /** Newer patch of this release's major from the daemon's last check; only on the highest installed patch. */
  update?: string;
}

/** crates/yerd-core/src/node.rs - MajorLine. One major from the nodejs.org index. */
export interface MajorLine {
  major: number;
  /** Newest installable patch of this major. */
  latest: string;
  codename?: string;
  /** End-of-life status; absent when the release schedule is unavailable. */
  eol?: boolean;
  /** Highest installed patch of this major, when any is installed. */
  installed_latest?: string;
  update_available: boolean;
}

/** crates/yerd-ipc/src/node.rs - NodeProjectFile. */
export interface NodeProjectFile {
  /** Only ever `nvmrc` or `node-version`. */
  kind: NodeSource;
  selector: string;
}

/** crates/yerd-ipc/src/node.rs - NodeSiteEntry. One site's Node resolution,
 *  with the same optional fields as the `node_site` response. */
export interface NodeSiteEntry {
  site: string;
  preference?: string;
  project_file?: NodeProjectFile;
  effective?: string;
  source?: NodeSource;
  error?: string;
  missing?: string;
}

// ── about (about.rs) ──────────────────────────────────────────────────────────

/** crates/yerd-ipc/src/about.rs - ReleaseNoteItem. One change in a release. */
export interface ReleaseNoteItem {
  title: string;
  /** GitHub login of the author, without the `@`. */
  author?: string;
  /** Pull request URL. */
  url?: string;
}

/** crates/yerd-ipc/src/about.rs - ReleaseNotesEntry. One release's categorised notes. */
export interface ReleaseNotesEntry {
  /** Bare semver version, e.g. `2.1.0`. */
  version: string;
  /** Release tag, e.g. `v2.1.0`. */
  tag: string;
  /** RFC 3339 publish time. */
  published_at: string;
  prerelease: boolean;
  /** The first feature, else fix, else other title. */
  summary: string;
  features: ReleaseNoteItem[];
  fixes: ReleaseNoteItem[];
  others: ReleaseNoteItem[];
}

/** crates/yerd-ipc/src/about.rs - Contributor. One human contributor. */
export interface Contributor {
  login: string;
  avatar_url: string;
  /** Commits GitHub credits to this contributor. */
  commits: number;
}

/** One user database in a SQL service (mirrors the daemon's `DatabaseSummary`). */
export interface DatabaseSummary {
  name: string;
}

/** One database snapshot (mirrors the daemon's `DbSnapshotSummary`). */
export interface DbSnapshotSummary {
  /** The snapshot id (its file name without `.sql.gz`). */
  id: string;
  /** The user-given name, when the snapshot has one. */
  name?: string;
  /** Creation time, seconds since the Unix epoch (UTC). */
  created_at: number;
  /** Size of the compressed snapshot file in bytes. */
  size_bytes: number;
}

/** One bucket in the S3 gateway (mirrors the daemon's `BucketSummary`). */
export interface BucketSummary {
  name: string;
}

/** The S3 gateway endpoint and root credentials; `secret_key` only when requested. */
export interface S3Credentials {
  endpoint: string;
  access_key: string;
  secret_key?: string;
}

/** A bucket's object count and total size in bytes. */
export interface BucketStats {
  objects: number;
  bytes: number;
}

// ── tunnels (status.rs - Cloudflare Tunnel integration) ──────────────────────

/** crates/yerd-ipc/src/status.rs - TunnelKind. */
export type TunnelKind = "quick" | "named";

/** crates/yerd-ipc/src/status.rs - TunnelRunState. */
export type TunnelRunState = "running" | "failed" | "connecting" | "reconnecting";

/** crates/yerd-ipc/src/status.rs - TunnelInfo. */
export interface TunnelInfo {
  site: string;
  kind: TunnelKind;
  state: TunnelRunState;
  /** Public URL of a per-site share once captured; absent otherwise. */
  url?: string;
  /** Configured public hostname of a Named tunnel; absent otherwise. */
  hostname?: string;
  /** Most recent error reported for the tunnel; absent when none. */
  last_error?: string;
  /** Whether the shared site has a share password; absent means false. */
  protected?: boolean;
  /** Preflight warnings computed when the share started; absent when none. */
  warnings?: string[];
  /** The provider serving this share; absent means Cloudflare. ngrok and zrok
   *  shares report kind `quick`. */
  provider?: TunnelProvider;
  /** Whether an ngrok share serves the configured static domain; absent means false. */
  static_domain?: boolean;
}

/** crates/yerd-ipc/src/status.rs - CloudflaredSource. */
export type CloudflaredSource = "managed" | "system";

/** crates/yerd-ipc/src/status.rs - CloudflaredStatus. */
export interface CloudflaredStatus {
  installed: boolean;
  /** Installed cloudflared version when known; absent otherwise. */
  version?: string;
  /** Where the installed binary came from; absent when not installed. */
  source?: CloudflaredSource;
  /** Whether a Cloudflare account is logged in (Phase 2). */
  logged_in: boolean;
  /** Newer published release of the Yerd-managed binary; absent for a PATH binary. */
  update_available?: string;
}

/** crates/yerd-core/src/tunnel_provider.rs - TunnelProvider. */
export type TunnelProvider = "cloudflare" | "ngrok" | "zrok";

/** crates/yerd-core/src/tunnel_provider.rs - ProviderReadiness. */
export type ProviderReadiness = "not_installed" | "needs_setup" | "ready";

/** crates/yerd-ipc/src/status.rs - TunnelProviderStatus. */
export interface TunnelProviderStatus {
  provider: TunnelProvider;
  readiness: ProviderReadiness;
  /** Binary version without a leading `v`, when known. */
  version?: string;
  /** Where the binary came from; absent when not installed. */
  source?: CloudflaredSource;
  /** Binary path, only for a copy found on PATH. */
  path?: string;
  /** Newer release of the Yerd-managed binary. */
  update_available?: string;
  /** Cloudflare: logged in; ngrok: token saved; zrok: enabled. */
  configured: boolean;
  /** ngrok only: the saved authtoken, masked. */
  authtoken_hint?: string;
  /** ngrok only: the saved static domain. */
  domain?: string;
}

/** crates/yerd-ipc/src/status.rs - NamedTunnelMeta. */
export interface NamedTunnelMeta {
  name: string;
  uuid: string;
}

/** crates/yerd-ipc/src/status.rs - SiteHostname (a site enabled in the named tunnel). */
export interface SiteHostname {
  site: string;
  hostname: string;
  /** Whether the site has a share password; absent means false. */
  protected?: boolean;
}

// Narrowed aliases for the variants the views actually read.
export type InfoResponse = Extract<Response, { type: "info" }>;
export type SitesResponse = Extract<Response, { type: "sites" }>;
export type DbSnapshotsResponse = Extract<Response, { type: "db_snapshots" }>;
export type ParkedResponse = Extract<Response, { type: "parked" }>;
export type ProxiesResponse = Extract<Response, { type: "proxies" }>;
export type RoutesResponse = Extract<Response, { type: "routes" }>;
export type PhpVersionsResponse = Extract<Response, { type: "php_versions" }>;
export type UpdateStatusResponse = Extract<Response, { type: "update_status" }>;
export type AvailablePhpResponse = Extract<Response, { type: "available_php" }>;
export type StatusResponse = Extract<Response, { type: "status" }>;
export type DiagnosesResponse = Extract<Response, { type: "diagnoses" }>;
export type DoctorFixResponse = Extract<Response, { type: "doctor_fix" }>;
export type ServicesResponse = Extract<Response, { type: "services" }>;
export type AvailableServicesResponse = Extract<Response, { type: "available_services" }>;
export type ServiceLogsResponse = Extract<Response, { type: "service_logs" }>;
export type DumpsResponse = Extract<Response, { type: "dumps" }>;
export type DumpsStatusResponse = Extract<Response, { type: "dumps_status" }>;
export type InsightsStatusResponse = Extract<Response, { type: "insights_status" }>;
export type MailsResponse = Extract<Response, { type: "mails" }>;
export type MailResponse = Extract<Response, { type: "mail" }>;
export type NodeVersionsResponse = Extract<Response, { type: "node_versions" }>;
export type AvailableNodeResponse = Extract<Response, { type: "available_node" }>;
export type NodeSiteResponse = Extract<Response, { type: "node_site" }>;
export type ReleaseNotesResponse = Extract<Response, { type: "release_notes" }>;
export type ContributorsResponse = Extract<Response, { type: "contributors" }>;

/** How the daemon picks its outbound proxy. */
export type OutboundProxyMode = "system" | "manual" | "off";

/** Where the resolved outbound proxy came from. */
export type ProxySource =
  | "manual"
  | "daemon_env"
  | "macos_system_settings"
  | "gnome_settings"
  | "login_shell"
  | "none";

/** The proxy the daemon is actually using. URLs are redacted (`***`). */
export interface EffectiveProxy {
  mode: OutboundProxyMode;
  source: ProxySource;
  http_proxy?: string;
  https_proxy?: string;
  /** Effective bypass list, loopback and the site TLD included. */
  bypass: string[];
}

/** Saved outbound-proxy settings plus what they resolve to. URLs are redacted. */
export interface NetworkSettings {
  mode: OutboundProxyMode;
  http_proxy?: string;
  https_proxy?: string;
  /** User bypass entries. */
  no_proxy: string[];
  effective?: EffectiveProxy;
}

/** Result of a connection test through the resolved proxy. */
export interface NetworkTestResult {
  ok: boolean;
  url: string;
  status?: number;
  error?: string;
  /** Redacted proxy the request went through; absent for a direct request. */
  via?: string;
  source: ProxySource;
}
export type JobStartedResponse = Extract<Response, { type: "job_started" }>;
export type JobProgressResponse = Extract<Response, { type: "job_progress" }>;
export type TunnelsResponse = Extract<Response, { type: "tunnels" }>;
export type NamedTunnelsResponse = Extract<Response, { type: "named_tunnels" }>;
export type TunnelProvidersResponse = Extract<Response, { type: "tunnel_providers" }>;
export type GroupsResponse = Extract<Response, { type: "groups" }>;

/** Privilege targets for the OS-elevated `yerd elevate` host command. */
export type ElevateTarget = "trust" | "resolver" | "ports";

/**
 * Login-autostart state for the General tab (host command `get_autostart`).
 * `daemonSupported` is false when no per-user service manager exists (e.g. a
 * Linux box without systemd `--user`), in which case the daemon toggle is
 * disabled in the UI.
 */
export interface AutostartState {
  daemon: boolean;
  daemonSupported: boolean;
  /**
   * Linux only: the system configuration (for example NixOS) provides the
   * `yerd.service` unit and decides whether it starts at login, so the toggle
   * is read-only. `daemonSupported` is then false.
   */
  daemonSystemManaged: boolean;
  gui: boolean;
  guiMinimized: boolean;
  /** macOS only: registered but awaiting approval in System Settings → Login Items. */
  daemonPendingApproval: boolean;
  /** macOS only: the GUI login item is registered but awaiting approval in Login Items. */
  guiPendingApproval: boolean;
}

/**
 * Daemon start/stop-with-the-app preferences, read by `get_app_lifecycle` and
 * written by `set_start_daemon_with_app` / `set_stop_daemon_on_quit`.
 */
export interface AppLifecycle {
  startDaemonWithApp: boolean;
  stopDaemonOnQuit: boolean;
}

/** Which external application preference: the editor or the terminal. */
export type AppKind = "editor" | "terminal";

/** One host-detected editor or terminal (host command `get_external_apps`). */
export interface AppOption {
  /** Catalogue id, such as `phpstorm` or `iterm2`. */
  id: string;
  label: string;
}

/** The editors and terminals detected on the host, best first. */
export interface AppsView {
  editors: AppOption[];
  terminals: AppOption[];
}

/**
 * One stored preference slot (host command `get_external_app_prefs`). A custom
 * app carries only its name: its path or desktop id stays on the host.
 */
export interface PrefView {
  kind: "system" | "known" | "custom";
  /** The catalogue id, for `known` only. */
  id: string | null;
  /** The app's name; empty for `system`. */
  label: string;
  /** Whether the app can be launched on this host. */
  installed: boolean;
}

/** Every stored preference slot; `null` is unset (auto, or the default). */
export interface PrefsView {
  editor: PrefView | null;
  terminal: PrefView | null;
  /** Per-site editor overrides keyed by lowercase site name. */
  site_editors: Record<string, PrefView>;
}

/** What an open-in-editor or open-terminal action launched. */
export interface LaunchOutcome {
  /** The app launched, or `null` for the system default. */
  app: string | null;
  /** A stored choice skipped because it is not installed. */
  missing: string | null;
}

/** An installed application entry offered by the Linux app picker. */
export interface DesktopApp {
  id: string;
  name: string;
}

/**
 * Tray icon appearance (host commands `get_tray_icon_variant` /
 * `set_tray_icon_variant`). `"auto"` (default) keeps the per-OS default: macOS
 * auto-tints a monochrome template, other OSes show the full color app icon.
 */
export type TrayIconVariant = "auto" | "light-y" | "dark-y" | "full";

/**
 * Title bar control style (host commands `get_title_bar_style` /
 * `set_title_bar_style`). `"auto"` (default) matches the host OS convention,
 * resolved client-side from `host_platform`. Drawn entirely by the frontend -
 * the Rust side only persists the preference.
 */
export type TitleBarStyle = "auto" | "macos" | "linux" | "windows";

/**
 * Why the daemon isn't up (host command `daemon_diagnostics`). Gathered when a
 * start attempt fails to connect - covers both the ran-and-crashed case
 * (`logTail`) and the never-launched cases (`startError`, `translocated`,
 * `yerddPath === null`, `pendingApproval`). `hints` are ready-to-show
 * plain-English cause+fix lines computed host-side.
 */
export interface DaemonDiagnostics {
  startError: string | null;
  hints: string[];
  yerddPath: string | null;
  translocated: boolean;
  socketPath: string;
  socketResponding: boolean;
  lastConnectError: string | null;
  serviceManager: string;
  serviceStatus: string | null;
  pendingApproval: boolean;
  logPath: string | null;
  logTail: string[];
  spawnLogTail: string[];
  /** GUI daemon-registration self-repair trail ({cache}/yerd-gui-repair.log) -
   *  macOS upgrade re-registration attempts + outcomes (incl. technical errors). */
  repairLogTail: string[];
}

/**
 * Whether the bundled `yerd` CLI is symlinked onto PATH (macOS host command
 * `cli_path_status`). On Linux the package (`.deb`/`.pkg.tar.zst`) already puts
 * `yerd` on PATH, so the control is hidden there.
 */
export interface CliPathStatus {
  installed: boolean;
  target: string;
}

/**
 * First-run decision inputs (host command `setup_state`). The welcome journey
 * shows only when `!onboarded && !isSetUp` and the daemon is unreachable.
 */
export interface SetupState {
  onboarded: boolean;
  isSetUp: boolean;
}

/**
 * The GUI diagnostic logs surfaced in Settings → GUI Logs (host command
 * `get_gui_logs`): the per-session GUI host log plus a tail of the daemon's own
 * rolling log. Paths are shown so the dialog can say where each lives.
 */
export interface GuiLogs {
  guiPath: string | null;
  guiLog: string[];
  daemonPath: string | null;
  daemonLog: string[];
}
