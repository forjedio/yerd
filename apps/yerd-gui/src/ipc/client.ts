/**
 * Typed front-end IPC client.
 *
 * Each function wraps a single Tauri command exposed by `src-tauri`
 * (commands.rs), which in turn performs exactly one `yerd-ipc` request against
 * the daemon. The bridge converts `Response::Error` into a rejected command, so
 * callers here only ever see the success variant or a thrown {@link IpcError}.
 */
import { invoke as tauriInvoke } from "@tauri-apps/api/core";

import { t } from "@/i18n";
import type {
  AppLifecycle,
  AutostartState,
  CliPathStatus,
  AvailablePhpResponse,
  CreateSiteSpec,
  DaemonDiagnostics,
  BucketStats,
  DatabaseSummary,
  DbSnapshotsResponse,
  Diagnosis,
  DoctorFixResponse,
  DumpCounts,
  DumpsResponse,
  DumpsStatusResponse,
  ElevateTarget,
  GroupsState,
  GuiLogs,
  AppKind,
  AppsView,
  DesktopApp,
  LaunchOutcome,
  PrefsView,
  PrefView,
  InsightsOverview,
  InsightsRange,
  InsightsRequestDetail,
  InsightsRequestSummary,
  InsightsSort,
  InsightsStatusResponse,
  InsightsThresholds,
  InfoResponse,
  JobProgressResponse,
  Language,
  LanSite,
  MailDetail,
  MailSummary,
  MajorLine,
  MigrationCandidates,
  MigrationPlan,
  MigrationPreview,
  MigrationTool,
  NetworkSettings,
  NetworkTestResult,
  NodeRelease,
  NodeSiteEntry,
  NodeSiteResponse,
  ReleaseNotesResponse,
  RemoteSetupCode,
  ContributorsResponse,
  OutboundProxyMode,
  AddableServiceType,
  S3Credentials,
  PhpExtInfo,
  PhpVersion,
  PhpVersionsResponse,
  LaravelRustStatus,
  LaravelGoStatus,
  ProjectConfig,
  ProxyEntry,
  ProxyRuleEntry,
  Response,
  ResponseHeaderEntry,
  SiteProcessDefaultField,
  SiteProcessDefaults,
  SiteProcessDefaultsState,
  SiteProcessesEntry,
  SiteProcessSpec,
  RouteRuleEntry,
  ServiceAvailability,
  ServiceStatus,
  SetupState,
  SiteEntry,
  NamedTunnelsResponse,
  StatusReport,
  TitleBarStyle,
  ToolStatus,
  TrayIconVariant,
  TunnelProvider,
  TunnelProvidersResponse,
  TunnelsResponse,
  UpdateChannel,
  UpdateStatusResponse,
  WordPressAdminUser,
  WordPressVersionInfo,
  WorktreeAddSpec,
  WorktreeBuild,
  WorktreeDbMode,
  WorktreeLocation,
  WorktreeProvision,
  WorktreeRemoved,
  WorktreesReply,
  XdebugMode,
  XdebugStart,
} from "./types";

/** A normalised IPC/host failure surfaced to the UI (toasts, banners). */
export class IpcError extends Error {
  /** Machine-readable category when the daemon supplied one. */
  readonly code: string;
  /** True when the daemon socket could not be reached at all. */
  readonly unreachable: boolean;

  constructor(message: string, code = "internal") {
    super(message);
    this.name = "IpcError";
    this.code = code;
    this.unreachable =
      code === "unreachable" || /daemon (is )?unreachable|not running/i.test(message);
  }
}

/** The bridge serialises its `GuiError` as `{ code, message }`. */
interface WireError {
  code?: string;
  message?: string;
}

function toIpcError(e: unknown): IpcError {
  if (e instanceof IpcError) return e;
  if (typeof e === "string") return new IpcError(e);
  if (e && typeof e === "object") {
    const w = e as WireError;
    if (w.message) return new IpcError(w.message, w.code ?? "internal");
  }
  return new IpcError(String(e));
}

/** Low-level invoke that normalises every rejection to {@link IpcError}. */
async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await tauriInvoke<T>(cmd, args);
  } catch (e) {
    throw toIpcError(e);
  }
}

/** Defensive: if a `type:error` ever slips through, throw it like any failure. */
function ensureOk(r: Response): Response {
  if (r.type === "error") throw new IpcError(r.message, r.code);
  return r;
}

// ── daemon liveness ────────────────────────────────────────────────────────

export async function ping(): Promise<boolean> {
  const r = ensureOk(await call<Response>("ping"));
  return r.type === "pong";
}

// ── sites ──────────────────────────────────────────────────────────────────

export async function listSites(): Promise<SiteEntry[]> {
  const r = ensureOk(await call<Response>("list_sites"));
  return r.type === "sites" ? r.sites : [];
}

export async function park(path: string): Promise<void> {
  ensureOk(await call<Response>("park", { path }));
}

/** The registered parked roots, including empty ones (no derived sites). */
export async function listParked(): Promise<string[]> {
  const r = ensureOk(await call<Response>("list_parked"));
  return r.type === "parked" ? r.paths : [];
}

/** Combined sites + parked roots + groups, the shape backing the shared
 * `"sites"` cached resource. One definition so the Sites view, the Overview, and
 * the command palette all key the same cache and can never drift apart. The
 * `groups` leg is fault-tolerant: a GUI newer than its daemon (an unknown
 * `list_groups` request before the bundled daemon restarts) must not reject the
 * whole `Promise.all` and take down the Overview / command palette, which never
 * needed groups - so it degrades to empty. */
export async function sitesAndParked(): Promise<{
  sites: SiteEntry[];
  parked: string[];
  groups: GroupsState;
}> {
  const [sites, parked, groups] = await Promise.all([
    listSites(),
    listParked(),
    listGroups().catch(() => ({ order: [], members: {} }) as GroupsState),
  ]);
  return { sites, parked, groups };
}

// ── site groups ──────────────────────────────────────────────────────────────

/** The user-defined groups (ordered) and per-site membership. */
export async function listGroups(): Promise<GroupsState> {
  const r = ensureOk(await call<Response>("list_groups"));
  return r.type === "groups" ? { order: r.order, members: r.members } : { order: [], members: {} };
}

/** Create a new group (appended last). Rejects empty/duplicate/reserved names. */
export async function createGroup(name: string): Promise<void> {
  ensureOk(await call<Response>("create_group", { name }));
}

/** Delete a group; its sites fall back to "Unallocated". */
export async function deleteGroup(name: string): Promise<void> {
  ensureOk(await call<Response>("delete_group", { name }));
}

/** Replace the group display order (must be a permutation of existing groups). */
export async function setGroupOrder(order: string[]): Promise<void> {
  ensureOk(await call<Response>("set_group_order", { order }));
}

/** Rename a group, preserving its position and moving its members. */
export async function renameGroup(from: string, to: string): Promise<void> {
  ensureOk(await call<Response>("rename_group", { from, to }));
}

/** Set or clear a site's group (`null` = Unallocated). */
export async function setSiteGroup(site: string, group: string | null): Promise<void> {
  ensureOk(await call<Response>("set_site_group", { site, group }));
}

/** Star (`true`) or unstar (`false`) a site. Idempotent. */
export async function setSiteFavourite(site: string, favourite: boolean): Promise<void> {
  ensureOk(await call<Response>("set_site_favourite", { site, favourite }));
}

/**
 * Un-park a directory root: removes it from the parked set and re-scans. Pass a
 * path verbatim from {@link listParked} - the daemon matches it exactly (no
 * canonicalisation), so a folder deleted from disk is still removable.
 */
export async function unpark(path: string): Promise<void> {
  ensureOk(await call<Response>("unpark", { path }));
}

export async function link(name: string, path: string): Promise<void> {
  ensureOk(await call<Response>("link", { name, path }));
}

export async function unlink(name: string): Promise<void> {
  ensureOk(await call<Response>("unlink", { name }));
}

export async function setPhp(name: string, version: PhpVersion): Promise<void> {
  ensureOk(await call<Response>("set_php", { name, version }));
}

/** Clears a site's PHP pin so it follows the global default again. */
export async function clearPhp(name: string): Promise<void> {
  ensureOk(await call<Response>("clear_php", { name }));
}

export async function setSecure(name: string, secure: boolean): Promise<void> {
  ensureOk(await call<Response>("set_secure", { name, secure }));
}

/**
 * Set a site's served web root. `path` may be relative to the site folder
 * (e.g. "public") or an absolute path inside it; the daemon validates
 * containment and stores the relative remainder. Pass `null` to reset the site
 * to automatic framework detection.
 */
export async function setWebRoot(name: string, path: string | null): Promise<void> {
  ensureOk(await call<Response>("set_web_root", { name, path }));
}

// ── domains ──────────────────────────────────────────────────────────────────

/** Add a routable domain (exact or `*.`-wildcard, a full FQDN) to a site. The
 *  daemon validates shape + TLD membership and rejects a domain already claimed
 *  by another site. */
export async function addDomain(name: string, domain: string): Promise<void> {
  ensureOk(await call<Response>("add_domain", { name, domain }));
}

/** Remove a domain from a site. The daemon rejects removing the last exact
 *  (non-wildcard) domain. */
export async function removeDomain(name: string, domain: string): Promise<void> {
  ensureOk(await call<Response>("remove_domain", { name, domain }));
}

/** Set a site's primary (canonical) domain; auto-adds it if absent. Must be an
 *  exact domain - the daemon rejects a wildcard. For a WordPress site this also
 *  rewrites its `siteurl`/`home`. */
export async function setPrimaryDomain(name: string, domain: string): Promise<void> {
  ensureOk(await call<Response>("set_primary_domain", { name, domain }));
}

/** Clear a site's domain customization, returning it to the default apex-only
 *  `{name}.{tld}`. */
export async function resetDomains(name: string): Promise<void> {
  ensureOk(await call<Response>("reset_domains", { name }));
}

// ── proxies ──────────────────────────────────────────────────────────────────

/** Whole-host proxies plus per-site path-prefix rules. HTTPS on a whole-host
 *  proxy is toggled via {@link setSecure} (the daemon handles proxies there). */
export async function listProxies(): Promise<{ proxies: ProxyEntry[]; rules: ProxyRuleEntry[] }> {
  const r = ensureOk(await call<Response>("list_proxies"));
  return r.type === "proxies" ? { proxies: r.proxies, rules: r.rules } : { proxies: [], rules: [] };
}

/** Register a whole-host reverse proxy (`{name}.{tld}` → `url`). The daemon
 *  validates the name + URL and rejects collisions / `.test` loop targets. New
 *  proxies start over HTTP; enable HTTPS with {@link setSecure}. */
export async function addProxy(name: string, url: string): Promise<void> {
  ensureOk(await call<Response>("add_proxy", { name, url }));
}

export async function removeProxy(name: string): Promise<void> {
  ensureOk(await call<Response>("remove_proxy", { name }));
}

/** Add a path-prefix rule to an existing site (`site.test/prefix` → `url`),
 *  leaving every other path served by PHP. */
export async function addProxyRule(site: string, prefix: string, url: string): Promise<void> {
  ensureOk(await call<Response>("add_proxy_rule", { site, prefix, url }));
}

export async function removeProxyRule(site: string, prefix: string): Promise<void> {
  ensureOk(await call<Response>("remove_proxy_rule", { site, prefix }));
}

/** Replace a whole-host proxy's upstream in place; its domains and HTTPS
 *  setting are kept. The daemon validates the URL exactly as on add. */
export async function updateProxy(name: string, url: string): Promise<void> {
  ensureOk(await call<Response>("update_proxy", { name, url }));
}

/** Replace a site path rule's upstream in place; its site and prefix are kept. */
export async function updateProxyRule(site: string, prefix: string, url: string): Promise<void> {
  ensureOk(await call<Response>("update_proxy_rule", { site, prefix, url }));
}

// ── routing rules ────────────────────────────────────────────────────────────

/** Every site's path-prefix routing rules. Unlike a proxy rule, a routing rule's
 *  target is a file inside the site's own web root. */
export async function listRoutes(): Promise<RouteRuleEntry[]> {
  const r = ensureOk(await call<Response>("list_routes"));
  return r.type === "routes" ? r.rules : [];
}

/** Add a routing rule: URIs under `prefix` that match no real file are handled
 *  by `target`, a path relative to the site's web root. The daemon validates
 *  both and rejects an absolute target or one containing `..`. */
export async function addRouteRule(site: string, prefix: string, target: string): Promise<void> {
  ensureOk(await call<Response>("add_route_rule", { site, prefix, target }));
}

export async function removeRouteRule(site: string, prefix: string): Promise<void> {
  ensureOk(await call<Response>("remove_route_rule", { site, prefix }));
}

// ── response headers ─────────────────────────────────────────────────────────

/** Every site's custom response headers, in each site's configured order. */
export async function listResponseHeaders(): Promise<ResponseHeaderEntry[]> {
  const r = ensureOk(await call<Response>("list_response_headers"));
  return r.type === "response_headers" ? r.headers : [];
}

/** Set a custom response header on a site, replacing any entry with the same
 *  name. The daemon validates the name and value. */
export async function setResponseHeader(site: string, name: string, value: string): Promise<void> {
  ensureOk(await call<Response>("set_response_header", { site, name, value }));
}

export async function removeResponseHeader(site: string, name: string): Promise<void> {
  ensureOk(await call<Response>("remove_response_header", { site, name }));
}

// ── project file (.yerd.toml) ────────────────────────────────────────────────

function projectConfigOf(r: Response, cmd: string): ProjectConfig {
  if (r.type !== "project_config") throw new IpcError(`unexpected response to ${cmd}`);
  return {
    file: r.file,
    exists: r.exists,
    site: r.site,
    name: r.name,
    contents: r.contents,
    processes: r.processes ?? [],
    processes_digest: r.processes_digest ?? null,
    processes_trusted: r.processes_trusted ?? false,
  };
}

/** The site name Yerd derives from a project folder name (public suffix
 *  stripped, rest slugified), or `null` when nothing valid remains. Computed
 *  by the same Rust function `yerd link` and the daemon use. */
export async function suggestSiteName(folder: string): Promise<string | null> {
  return call<string | null>("suggest_site_name", { folder });
}

/** The `.yerd.toml` in `path`, or a draft from the site there when the folder
 *  has none (`exists: false`). An invalid file throws `project_file_invalid`. */
export async function projectConfigDraft(path: string): Promise<ProjectConfig> {
  return projectConfigOf(
    ensureOk(await call<Response>("project_config_draft", { path })),
    "project_config_draft",
  );
}

/** Start applying the existing `.yerd.toml` in `path`; returns the job id to
 *  poll. A folder without one throws `not_found`. `trustProcesses` is the
 *  draft's `processes_digest` once the user confirmed its commands; without
 *  it the file's processes are skipped unless the site already trusts them. */
export async function applyProjectConfig(
  path: string,
  trustProcesses?: string,
  contents?: string,
): Promise<string> {
  const args: { path: string; trustProcesses?: string; contents?: string } = { path };
  if (trustProcesses !== undefined) args.trustProcesses = trustProcesses;
  if (contents !== undefined) args.contents = contents;
  const r = ensureOk(await call<Response>("apply_project_config", args));
  if (r.type !== "job_started") throw new IpcError("unexpected response to apply_project_config");
  return r.job_id;
}

// ── settings import from other tools ─────────────────────────────────────────

/** Another tool's settings for the folder at `path`, translated to a
 *  `.yerd.toml`; `tool` picks one when several match. Accepting it is
 *  {@link applyProjectConfig} with the preview's `contents`. */
export async function migrationPreview(path: string, tool?: MigrationTool): Promise<MigrationPreview> {
  const args = tool === undefined ? { path } : { path, tool };
  const r = ensureOk(await call<Response>("migration_preview", args));
  if (r.type !== "migration_preview") throw new IpcError("unexpected response to migration_preview");
  return {
    file: r.file,
    project_file_exists: r.project_file_exists,
    site: r.site,
    detected: r.detected,
    tool: r.tool,
    contents: r.contents,
    unmapped: r.unmapped,
    processes: r.processes ?? [],
    processes_digest: r.processes_digest ?? null,
    processes_trusted: r.processes_trusted ?? false,
  };
}

/** The sites (all, or only those under `root`) whose settings another tool
 *  can import, and the tools a bulk import is offered for. */
export async function migrationCandidates(root?: string): Promise<MigrationCandidates> {
  const args = root === undefined ? {} : { root };
  const r = ensureOk(await call<Response>("migration_candidates", args));
  if (r.type !== "migration_candidates") {
    throw new IpcError("unexpected response to migration_candidates");
  }
  return { candidates: r.candidates, bulk_available: r.bulk_available };
}

/** A dry run of importing every site `tool` knows on this machine. */
export async function migrationPlan(tool: MigrationTool): Promise<MigrationPlan> {
  const r = ensureOk(await call<Response>("migration_plan", { tool }));
  if (r.type !== "migration_plan") throw new IpcError("unexpected response to migration_plan");
  return r.plan;
}

/** Start the bulk import for `tool`; returns the job id to poll.
 *  `trustProcesses` maps each folder to the process digest the user allowed. */
export async function applyMigration(
  tool: MigrationTool,
  trustProcesses: Record<string, string> = {},
): Promise<string> {
  const r = ensureOk(await call<Response>("apply_migration", { tool, trustProcesses }));
  if (r.type !== "job_started") throw new IpcError("unexpected response to apply_migration");
  return r.job_id;
}

/** Write a site's current settings to `.yerd.toml` in its folder. */
export async function exportProjectConfig(site: string): Promise<ProjectConfig> {
  return projectConfigOf(
    ensureOk(await call<Response>("export_project_config", { site })),
    "export_project_config",
  );
}

// ── site processes ───────────────────────────────────────────────────────────

/** Every site with process definitions or overrides; callers filter by site. */
export async function listSiteProcesses(): Promise<SiteProcessesEntry[]> {
  const r = ensureOk(await call<Response>("list_site_processes"));
  return r.type === "site_processes" ? r.sites : [];
}

/** Start one process, or warm the whole site when `name` is omitted. The
 *  daemon replies once they are ready or failed, which can take minutes. */
export async function startSiteProcesses(site: string, name?: string): Promise<void> {
  ensureOk(await call<Response>("start_site_processes", { site, name: name ?? null }));
}

/** Stop one process, or every running one on the site when `name` is omitted. */
export async function stopSiteProcesses(site: string, name?: string): Promise<void> {
  ensureOk(await call<Response>("stop_site_processes", { site, name: name ?? null }));
}

/** Restart one running process on its own, leaving the rest of the site
 *  running. The daemon replies once the new process is ready or failed. */
export async function restartSiteProcess(site: string, name: string): Promise<void> {
  ensureOk(await call<Response>("restart_site_process", { site, name }));
}

/** The last `lines` lines of one process's log, oldest first. */
export async function siteProcessLogs(site: string, name: string, lines: number): Promise<string[]> {
  const r = ensureOk(await call<Response>("site_process_logs", { site, name, lines }));
  return r.type === "site_process_logs" ? r.lines : [];
}

/** Add a process definition to a site. The daemon validates it. */
export async function addSiteProcess(site: string, process: SiteProcessSpec): Promise<void> {
  ensureOk(await call<Response>("add_site_process", { site, process }));
}

/** Replace the site's process `name` with `process`, which may rename it. */
export async function updateSiteProcess(
  site: string,
  name: string,
  process: SiteProcessSpec,
): Promise<void> {
  ensureOk(await call<Response>("update_site_process", { site, name, process }));
}

/** Remove a process definition, stopping it first. */
export async function removeSiteProcess(site: string, name: string): Promise<void> {
  ensureOk(await call<Response>("remove_site_process", { site, name }));
}

/** A change to a site's process overrides. An omitted value keeps the
 *  current override; a reset flag clears it so the global default applies. */
export interface SiteProcessSettingsPatch {
  idleTimeoutMinutes?: number;
  wakeOnShared?: boolean;
  resetIdleTimeout?: boolean;
  resetWakeOnShared?: boolean;
}

/** Change a site's idle timeout and wake overrides. */
export async function setSiteProcessSettings(
  site: string,
  patch: SiteProcessSettingsPatch,
): Promise<void> {
  ensureOk(
    await call<Response>("set_site_process_settings", {
      site,
      idleTimeoutMinutes: patch.idleTimeoutMinutes ?? null,
      wakeOnShared: patch.wakeOnShared ?? null,
      resetIdleTimeout: patch.resetIdleTimeout ?? false,
      resetWakeOnShared: patch.resetWakeOnShared ?? false,
    }),
  );
}

function siteProcessDefaultsOf(r: Response, cmd: string): SiteProcessDefaultsState {
  if (r.type !== "site_process_defaults") throw new IpcError(`unexpected response to ${cmd}`);
  return { defaults: r.defaults, built_in: r.built_in };
}

/** The global site-process defaults and their built-in values. */
export async function getSiteProcessDefaults(): Promise<SiteProcessDefaultsState> {
  return siteProcessDefaultsOf(
    ensureOk(await call<Response>("get_site_process_defaults")),
    "get_site_process_defaults",
  );
}

/** Change the global defaults: fields in `reset` go back to their built-in
 *  values first, then every provided value is applied. */
export async function setSiteProcessDefaults(
  patch: Partial<SiteProcessDefaults>,
  reset: SiteProcessDefaultField[] = [],
): Promise<SiteProcessDefaultsState> {
  return siteProcessDefaultsOf(
    ensureOk(
      await call<Response>("set_site_process_defaults", {
        idleMinutes: patch.idle_minutes ?? null,
        holdSecs: patch.hold_secs ?? null,
        failureCooldownSecs: patch.failure_cooldown_secs ?? null,
        runTimeoutSecs: patch.run_timeout_secs ?? null,
        aliveSecs: patch.alive_secs ?? null,
        stopGraceSecs: patch.stop_grace_secs ?? null,
        wakeOnShared: patch.wake_on_shared ?? null,
        logMaxMb: patch.log_max_mb ?? null,
        reset,
      }),
    ),
    "set_site_process_defaults",
  );
}

// ── laravel rust ─────────────────────────────────────────────────────────────

/** Turn Yerd-managed serving of a Laravel Rust site on or off. Throws
 *  `not_found` for a site that isn't Laravel Rust, and `invalid_path` when
 *  turning on while another process already waits on the site's port. */
export async function setLaravelRustServer(site: string, enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_laravel_rust_server", { site, enabled }));
}

/** A Laravel Rust site's port, managed state, manual command and hint. */
export async function laravelRustStatus(site: string): Promise<LaravelRustStatus> {
  const r = ensureOk(await call<Response>("laravel_rust_status", { site }));
  if (r.type !== "laravel_rust_status") throw new IpcError("unexpected response to laravel_rust_status");
  return r.status;
}

// ── laravel go ───────────────────────────────────────────────────────────────

/** Turn Yerd-managed serving of a Laravel Go site on or off. Throws
 *  `not_found` for a site that isn't Laravel Go, and `invalid_path` when
 *  turning on while another process already waits on the site's port. */
export async function setLaravelGoServer(site: string, enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_laravel_go_server", { site, enabled }));
}

/** A Laravel Go site's port, managed state, manual command, hint and any Go
 *  problem. */
export async function laravelGoStatus(site: string): Promise<LaravelGoStatus> {
  const r = ensureOk(await call<Response>("laravel_go_status", { site }));
  if (r.type !== "laravel_go_status") throw new IpcError("unexpected response to laravel_go_status");
  return r.status;
}

// ── php versions ───────────────────────────────────────────────────────────

export async function listPhp(): Promise<PhpVersionsResponse> {
  return ensureOk(await call<Response>("list_php")) as PhpVersionsResponse;
}

export async function checkPhpUpdates(): Promise<PhpVersionsResponse> {
  return ensureOk(await call<Response>("check_php_updates")) as PhpVersionsResponse;
}

/** Query the distribution for installable versions (+ what's already installed). */
export async function availablePhp(): Promise<AvailablePhpResponse> {
  return ensureOk(await call<Response>("available_php")) as AvailablePhpResponse;
}

export async function installPhp(version: PhpVersion, confirmLegacy = false): Promise<void> {
  ensureOk(await call<Response>("install_php", { version, confirmLegacy }));
}

/** Start a streamed PHP install as a background job; returns the job id to poll. */
export async function installPhpStreamed(
  version: PhpVersion,
  confirmLegacy = false,
): Promise<string> {
  const r = ensureOk(await call<Response>("install_php_streamed", { version, confirmLegacy }));
  if (r.type !== "job_started") throw new IpcError("unexpected response to install_php_streamed");
  return r.job_id;
}

/**
 * Install a PHP version as a streamed job, delivering progress lines via
 * `onProgress`, and resolving only when it finishes. Throws (toast-worthy) on a
 * failed/cancelled job, so callers keep their existing try/catch around a
 * single awaited install. Pass `confirmLegacy` for an out-of-support legacy
 * minor (< 8.2); the daemon refuses a legacy install without it.
 */
export async function installPhpWithProgress(
  version: PhpVersion,
  onProgress?: (lines: string[]) => void,
  confirmLegacy = false,
): Promise<void> {
  const jobId = await installPhpStreamed(version, confirmLegacy);
  const final = await pollJobToEnd(jobId, (lines) => onProgress?.(lines));
  if (final.state !== "succeeded") {
    throw new IpcError(final.error || `PHP ${version} install ${final.state}`);
  }
}

export async function setDefaultPhp(version: PhpVersion): Promise<void> {
  ensureOk(await call<Response>("set_default_php", { version }));
}

/** `version === null` updates every installed version. */
export async function updatePhp(version: PhpVersion | null): Promise<void> {
  ensureOk(await call<Response>("update_php", { version }));
}

// ── self-update ────────────────────────────────────────────────────────────

/**
 * Check for a Yerd self-update. `channel` overrides the saved preference for
 * this check only; omit (undefined) to use the saved default. Tolerant of
 * network failure - the daemon serves its cache (`source: "cached"`), or
 * `source: "unverified"` when the manifest failed its signature check.
 */
export async function checkUpdates(channel?: UpdateChannel): Promise<UpdateStatusResponse> {
  return ensureOk(
    await call<Response>("check_updates", { channel: channel ?? null }),
  ) as UpdateStatusResponse;
}

/** Last persisted update-check result (no network) - pre-fills the UI on load. */
export async function cachedUpdateStatus(): Promise<UpdateStatusResponse> {
  return ensureOk(await call<Response>("cached_update_status")) as UpdateStatusResponse;
}

/** Persist the self-update channel preference. */
export async function setUpdateChannel(channel: UpdateChannel): Promise<void> {
  ensureOk(await call<Response>("set_update_channel", { channel }));
}

/**
 * Download + verify the latest update and launch the applier. The GUI quits so
 * its bundle can be swapped; the applier relaunches it when done. `channel`
 * overrides the saved preference for this apply only. The returned promise
 * typically never resolves (the app exits) - callers should show an "updating"
 * state before awaiting and treat a thrown error as a staging failure.
 */
export async function applyUpdate(channel?: UpdateChannel): Promise<void> {
  await call<void>("apply_update", { channel: channel ?? null });
}

/** Restart one version's FPM pool (stop + start). */
export async function restartPhp(version: PhpVersion): Promise<void> {
  ensureOk(await call<Response>("restart_php", { version }));
}

/** Restart every started (running or failed) FPM pool. */
export async function restartAllPhp(): Promise<void> {
  ensureOk(await call<Response>("restart_all_php"));
}

/**
 * Restart the daemon process in place. The daemon replies and then re-execs, so
 * the connection drops momentarily; the status poll reconnects on its own.
 */
export async function restartDaemon(): Promise<void> {
  ensureOk(await call<Response>("restart_daemon"));
}

// ── LAN ──────────────────────────────────────────────────────────────────────

/** Persist LAN mode. It takes effect when the daemon restarts. */
export async function setLanEnabled(enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_lan_enabled", { enabled }));
}

/** Mint a one-time remote-setup code for another device on the LAN. */
export async function mintRemoteSetupCode(): Promise<RemoteSetupCode> {
  const r = ensureOk(await call<Response>("mint_remote_setup_code"));
  if (r.type !== "remote_setup") throw new IpcError("unexpected response to mint_remote_setup_code");
  return {
    code: r.code,
    url: r.url,
    script_sha256: r.script_sha256,
    expires_in_secs: r.expires_in_secs,
  };
}

/** The sites open on the LAN, whether LAN mode is serving them now, and
 *  whether the daemon is running in LAN mode at all (even with no address). */
export async function listLanSites(): Promise<{ active: boolean; running: boolean; sites: LanSite[] }> {
  const r = ensureOk(await call<Response>("list_lan_sites"));
  return r.type === "lan_sites"
    ? { active: r.active, running: r.running, sites: r.sites }
    : { active: false, running: false, sites: [] };
}

/** Open a site on its own LAN port. Resolves to its URL, port and warnings. */
export async function openSiteOnLan(site: string): Promise<LanSite> {
  const r = ensureOk(await call<Response>("set_site_lan", { site, open: true }));
  if (r.type !== "lan_site") throw new IpcError("unexpected response to set_site_lan");
  return r.site;
}

/** Stop serving a site on the LAN and forget its port. */
export async function closeSiteOnLan(site: string): Promise<void> {
  ensureOk(await call<Response>("set_site_lan", { site, open: false }));
}

/** An SVG QR code (markup) for `text`, rendered by the bridge. */
export async function qrSvg(text: string): Promise<string> {
  return call<string>("qr_svg", { text });
}

/**
 * Uninstall a PHP version. Rejects (toast-worthy) when the version is in use by
 * a site, is the last version with sites remaining, or is the current default.
 * Returns the refreshed version list.
 */
export async function uninstallPhp(version: PhpVersion): Promise<PhpVersionsResponse> {
  return ensureOk(
    await call<Response>("uninstall_php", { version }),
  ) as PhpVersionsResponse;
}

/**
 * Merge global PHP ini settings and apply them to every installed version's FPM
 * pool. An empty-string value resets a setting to PHP's default. Returns the
 * refreshed version list (which carries the applied settings).
 */
export async function setPhpSettings(
  settings: Record<string, string>,
): Promise<PhpVersionsResponse> {
  return ensureOk(
    await call<Response>("set_php_settings", { settings }),
  ) as PhpVersionsResponse;
}

/**
 * Merge per-version overrides of the allowlisted settings for one installed
 * version and apply them to that version's FPM pool + CLI ini. An empty-string
 * value removes the override (the global default applies again). Returns the
 * refreshed version list.
 */
export async function setPhpVersionSettings(
  version: PhpVersion,
  settings: Record<string, string>,
): Promise<PhpVersionsResponse> {
  return ensureOk(
    await call<Response>("set_php_version_settings", { version, settings }),
  ) as PhpVersionsResponse;
}

/**
 * Merge free-form ini directives (e.g. `xdebug.mode`) for one installed
 * version. An empty-string value removes the directive. The daemon validates
 * names/values and rejects directives Yerd manages elsewhere. Returns the
 * refreshed version list.
 */
export async function setPhpDirectives(
  version: PhpVersion,
  directives: Record<string, string>,
): Promise<PhpVersionsResponse> {
  return ensureOk(
    await call<Response>("set_php_directives", { version, directives }),
  ) as PhpVersionsResponse;
}

/**
 * Merge FPM pool settings (currently only `max_children`) for one installed
 * version. These apply to the version's FPM pool only, never its CLI ini. An
 * empty-string value resets the setting to its built-in default. Returns the
 * refreshed version list.
 */
export async function setPhpPoolSettings(
  version: PhpVersion,
  settings: Record<string, string>,
): Promise<PhpVersionsResponse> {
  return ensureOk(
    await call<Response>("set_php_pool_settings", { version, settings }),
  ) as PhpVersionsResponse;
}

/**
 * Change the bundled Xdebug for one version: turn it on or off, and optionally
 * change its modes and start trigger. A `null` `enabled` and an omitted
 * `modes`/`start` keep the version's current value; a `null` version means the
 * default PHP. The bridge gives up after 120s; the daemon itself gives up on a
 * stuck download or probe after 90s and reports `xdebug_unavailable` with
 * nothing changed.
 */
export async function setXdebug(
  version: PhpVersion | null,
  enabled: boolean | null,
  modes?: XdebugMode[],
  start?: XdebugStart,
): Promise<PhpVersionsResponse> {
  return ensureOk(
    await call<Response>("set_xdebug", {
      version,
      enabled,
      modes: modes ?? null,
      start: start ?? null,
    }),
  ) as PhpVersionsResponse;
}

// ── php extensions ───────────────────────────────────────────────────────────

/** Registered custom extensions, keyed by version string (e.g. `"8.5"`). */
export type PhpExtensionsMap = Record<PhpVersion, PhpExtInfo[]>;

function extensionsOf(r: Response): PhpExtensionsMap {
  return r.type === "php_extensions" ? r.by_version : {};
}

export async function listPhpExtensions(): Promise<PhpExtensionsMap> {
  return extensionsOf(ensureOk(await call<Response>("list_php_extensions")));
}

/**
 * Register a custom extension for a version. The daemon load-probes the `.so`
 * first; a failure surfaces as a rejected command. Returns the refreshed map.
 */
export async function addPhpExtension(
  version: PhpVersion,
  path: string,
  zend: boolean,
  name?: string,
): Promise<PhpExtensionsMap> {
  return extensionsOf(
    ensureOk(
      await call<Response>("add_php_extension", {
        version,
        path,
        name: name ?? null,
        zend,
      }),
    ),
  );
}

export async function removePhpExtension(
  version: PhpVersion,
  name: string,
): Promise<PhpExtensionsMap> {
  return extensionsOf(
    ensureOk(await call<Response>("remove_php_extension", { version, name })),
  );
}

// ── services (databases / caches) ────────────────────────────────────────────

export async function listServices(): Promise<ServiceStatus[]> {
  const r = ensureOk(await call<Response>("list_services"));
  return r.type === "services" ? r.services : [];
}

// ── dev tools (composer / node / bun / pnpm) ─────────────────────────────────

export async function listTools(): Promise<ToolStatus[]> {
  const r = ensureOk(await call<Response>("list_tools"));
  if (r.type !== "tools") throw new IpcError("unexpected response", "internal");
  return r.tools;
}

/** Ask the daemon to check every installed tool for a newer release now, and
 *  return the refreshed tool list. */
export async function checkToolUpdates(): Promise<ToolStatus[]> {
  const r = ensureOk(await call<Response>("check_tool_updates"));
  if (r.type !== "tools") throw new IpcError("unexpected response", "internal");
  return r.tools;
}

/** Install (or update to latest) a dev tool by id. Slow - downloads + verifies. */
export async function installTool(tool: string): Promise<void> {
  ensureOk(await call<Response>("install_tool", { tool }));
}

export async function uninstallTool(tool: string): Promise<void> {
  ensureOk(await call<Response>("uninstall_tool", { tool }));
}

/** Install a dev tool as a streamed job; returns the job id to poll. */
export async function installToolStreamed(tool: string): Promise<string> {
  const r = ensureOk(await call<Response>("install_tool_streamed", { tool }));
  if (r.type !== "job_started") throw new IpcError("unexpected response to install_tool_streamed");
  return r.job_id;
}

// ── node versions ────────────────────────────────────────────────────────────

function versionParts(version: string): number[] {
  return version.split(".").map((p) => Number.parseInt(p, 10) || 0);
}

/** Newest first by numeric version, so `26.1.0` sorts above `24.22.3` and `9` below `10`. */
function newestFirst(a: NodeRelease, b: NodeRelease): number {
  const x = versionParts(a.version);
  const y = versionParts(b.version);
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    const d = (y[i] ?? 0) - (x[i] ?? 0);
    if (d !== 0) return d;
  }
  return 0;
}

/** Sorted here too, so every view lists newest first whichever daemon answered. */
function nodeReleasesOf(r: Response, cmd: string): NodeRelease[] {
  if (r.type !== "node_versions") throw new IpcError(`unexpected response to ${cmd}`);
  return [...r.installed].sort(newestFirst);
}

/** Installed Node releases, each with its default marker and uninstall effects. */
export async function listNode(): Promise<NodeRelease[]> {
  return nodeReleasesOf(ensureOk(await call<Response>("list_node")), "list_node");
}

/** The nodejs.org release index grouped by major, newest first. Network-bound. */
export async function availableNode(): Promise<MajorLine[]> {
  const r = ensureOk(await call<Response>("available_node"));
  if (r.type !== "available_node") throw new IpcError("unexpected response to available_node");
  return r.majors;
}

/**
 * Start a streamed Node install of `version` (a major, or an exact version) and
 * return the job id. `update` replaces the older patches of that major, moving
 * the global default and site preferences that named them onto the new patch.
 */
export async function installNodeStreamed(version: string, update: boolean): Promise<string> {
  const r = ensureOk(await call<Response>("install_node_streamed", { version, update }));
  if (r.type !== "job_started") throw new IpcError("unexpected response to install_node_streamed");
  return r.job_id;
}

/**
 * Install Node as a streamed job, delivering progress lines via `onProgress`,
 * and resolve only when the job ends. Polls to the end regardless of any modal
 * the caller shows; throws on a failed or cancelled job.
 */
export async function installNodeWithProgress(
  version: string,
  update: boolean,
  onProgress?: (lines: string[]) => void,
): Promise<void> {
  const jobId = await installNodeStreamed(version, update);
  const final = await pollJobToEnd(jobId, (lines) => onProgress?.(lines), undefined, 500, 5);
  if (final.state !== "succeeded") {
    throw new IpcError(final.error || `Node ${version} install ${final.state}`);
  }
}

/** Uninstall one exact Node release; returns the refreshed installed list. */
export async function uninstallNode(version: string): Promise<NodeRelease[]> {
  return nodeReleasesOf(
    ensureOk(await call<Response>("uninstall_node", { version })),
    "uninstall_node",
  );
}

/** Set the global default (`site === null`) or a site's saved Node preference. */
export async function setNodeVersion(version: string, site: string | null): Promise<void> {
  ensureOk(await call<Response>("set_node_version", { version, site }));
}

/** Remove a site's saved Node preference (idempotent). */
export async function clearNodeVersion(site: string): Promise<void> {
  ensureOk(await call<Response>("clear_node_version", { site }));
}

/** A site's effective Node version and where it comes from. */
export async function nodeSite(site: string): Promise<NodeSiteResponse> {
  const r = ensureOk(await call<Response>("node_site", { site }));
  if (r.type !== "node_site") throw new IpcError("unexpected response to node_site");
  return r;
}

/** Every site's Node resolution in one call, in router order. */
export async function nodeSites(): Promise<NodeSiteEntry[]> {
  const r = ensureOk(await call<Response>("node_sites"));
  if (r.type !== "node_sites") throw new IpcError("unexpected response to node_sites");
  return r.sites;
}

/** The running release's notes plus a few earlier stable releases. */
export async function releaseNotes(): Promise<ReleaseNotesResponse> {
  const r = ensureOk(await call<Response>("release_notes"));
  if (r.type !== "release_notes") throw new IpcError("unexpected response to release_notes");
  return r;
}

/** The human contributors to the Yerd repository, most contributions first. */
export async function contributors(): Promise<ContributorsResponse> {
  const r = ensureOk(await call<Response>("contributors"));
  if (r.type !== "contributors") throw new IpcError("unexpected response to contributors");
  return r;
}

/**
 * Poll a job to completion, delivering each batch of new log lines via
 * `onLines`. Resolves with the latest {@link JobProgressResponse} - either the
 * terminal one, or the last seen when `shouldContinue()` returns false (e.g. the
 * viewing modal closed). `onLines` is the only log-delivery channel; the
 * returned `.log` is just the final batch. `retries` tolerates that many
 * consecutive failed status reads (e.g. a daemon restart) before giving up, so a
 * blip doesn't report a still-running job as failed.
 */
export async function pollJobToEnd(
  jobId: string,
  onLines: (lines: string[]) => void,
  shouldContinue?: () => boolean,
  intervalMs = 500,
  retries = 0,
): Promise<JobProgressResponse> {
  let cursor = 0;
  let failures = 0;
  for (;;) {
    let r: JobProgressResponse;
    try {
      r = await jobStatus(jobId, cursor);
      failures = 0;
    } catch (e) {
      failures += 1;
      if (failures > retries) throw e;
      await new Promise((resolve) => setTimeout(resolve, intervalMs));
      continue;
    }
    if (r.log.length) onLines(r.log);
    // Advance unconditionally (the daemon may report a phase change with no new
    // log lines), so this client never re-fetches a window or stalls.
    cursor = r.next_cursor;
    if (r.state !== "running") return r;
    if (shouldContinue && !shouldContinue()) return r;
    await new Promise((resolve) => setTimeout(resolve, intervalMs));
  }
}

// ── tunnels (Cloudflare Tunnel integration) ──────────────────────────────────

/** Share a site through `provider` (the configured default when omitted);
 *  `randomUrl` makes an ngrok share ignore the static domain. Returns the
 *  refreshed tunnel list. */
export async function startQuickTunnel(
  site: string,
  provider?: TunnelProvider,
  randomUrl = false,
): Promise<TunnelsResponse> {
  return ensureOk(
    await call<Response>("start_quick_tunnel", { site, provider: provider ?? null, randomUrl }),
  ) as TunnelsResponse;
}

/** Stop a site's share through `provider`, or every per-site share of it when
 *  omitted; returns the refreshed tunnel list. */
export async function stopTunnel(site: string, provider?: TunnelProvider): Promise<TunnelsResponse> {
  return ensureOk(await call<Response>("stop_tunnel", { site, provider: provider ?? null })) as TunnelsResponse;
}

/** Live tunnels plus `cloudflared` install status. */
export async function tunnelStatus(): Promise<TunnelsResponse> {
  return ensureOk(await call<Response>("tunnel_status")) as TunnelsResponse;
}

/** Start the Cloudflare account login as a streamed job; returns the job id. */
export async function cloudflaredLogin(): Promise<string> {
  const r = ensureOk(await call<Response>("cloudflared_login"));
  if (r.type !== "job_started") throw new IpcError("unexpected response to cloudflared_login");
  return r.job_id;
}

/** Create a named tunnel on the logged-in account. */
export async function createNamedTunnel(name: string): Promise<void> {
  ensureOk(await call<Response>("create_named_tunnel", { name }));
}

/** Delete a named tunnel from the account and forget it locally. */
export async function deleteNamedTunnel(name: string): Promise<void> {
  ensureOk(await call<Response>("delete_named_tunnel", { name }));
}

/** The named tunnels recorded locally. */
export async function listNamedTunnels(): Promise<NamedTunnelsResponse> {
  return ensureOk(await call<Response>("list_named_tunnels")) as NamedTunnelsResponse;
}

/** Route a public hostname to a named tunnel (creates the DNS record). */
export async function routeTunnelDns(tunnel: string, hostname: string): Promise<void> {
  ensureOk(await call<Response>("route_tunnel_dns", { tunnel, hostname }));
}

/** Set (or clear, with `null`) a site's persisted public hostname. */
export async function setSiteTunnel(site: string, hostname: string | null): Promise<void> {
  ensureOk(await call<Response>("set_site_tunnel", { site, hostname }));
}

/** Set (or clear, with `null`) a site's share password. */
export async function setTunnelPassword(site: string, password: string | null): Promise<void> {
  ensureOk(await call<Response>("set_tunnel_password", { site, password }));
}

/** Every tunnel provider's readiness and settings, plus the default for new shares. */
export async function listTunnelProviders(): Promise<TunnelProvidersResponse> {
  return ensureOk(await call<Response>("list_tunnel_providers")) as TunnelProvidersResponse;
}

/** Save (or clear, with `null`) the ngrok authtoken. */
export async function setNgrokAuthtoken(authtoken: string | null): Promise<void> {
  ensureOk(await call<Response>("set_ngrok_authtoken", { authtoken }));
}

/** Save (or clear, with `null`) the ngrok static domain. */
export async function setNgrokDomain(domain: string | null): Promise<void> {
  ensureOk(await call<Response>("set_ngrok_domain", { domain }));
}

/** Enable Yerd's zrok environment with an account token. */
export async function enableZrok(token: string): Promise<void> {
  ensureOk(await call<Response>("enable_zrok", { token }));
}

/** Disable Yerd's zrok environment. */
export async function disableZrok(): Promise<void> {
  ensureOk(await call<Response>("disable_zrok"));
}

/** Set the provider new shares use by default. */
export async function setDefaultTunnelProvider(provider: TunnelProvider): Promise<void> {
  ensureOk(await call<Response>("set_default_tunnel_provider", { provider }));
}

/** Start the consolidated Named Tunnel if it is not running (idempotent). */
export async function startNamedTunnel(): Promise<TunnelsResponse> {
  return ensureOk(await call<Response>("start_named_tunnel")) as TunnelsResponse;
}

/** Stop the consolidated Named Tunnel. */
export async function stopNamedTunnel(): Promise<TunnelsResponse> {
  return ensureOk(await call<Response>("stop_named_tunnel")) as TunnelsResponse;
}

// ── site creation ──────────────────────────────────────────────────────────

/** Start scaffolding a new site; returns the job id to poll with {@link jobStatus}. */
export async function createSite(spec: CreateSiteSpec): Promise<string> {
  const r = ensureOk(await call<Response>("create_site", { spec }));
  if (r.type !== "job_started") throw new IpcError("unexpected response to create_site");
  return r.job_id;
}

/** Poll a job's progress. `cursor` is the number of log lines already held. */
export async function jobStatus(jobId: string, cursor: number): Promise<JobProgressResponse> {
  return ensureOk(await call<Response>("job_status", { jobId, cursor })) as JobProgressResponse;
}

/** Request cancellation of a running job. */
export async function jobCancel(jobId: string): Promise<void> {
  ensureOk(await call<Response>("job_cancel", { jobId }));
}

// ── git worktrees ────────────────────────────────────────────────────────────

/** The worktrees of `site`, or of every site, with the databases kept from
 *  removed ones and where new worktrees go. */
export async function listWorktrees(site?: string): Promise<WorktreesReply> {
  const r = ensureOk(await call<Response>("list_worktrees", { site: site ?? null }));
  if (r.type !== "worktrees") throw new IpcError("unexpected response to list_worktrees");
  return r;
}

/** Create a worktree of a Laravel site. With `wait: false` it returns at once,
 *  with the setup job to poll with {@link jobStatus}. */
export async function worktreeAdd(spec: WorktreeAddSpec): Promise<WorktreeProvision> {
  const r = ensureOk(await call<Response>("worktree_add", { spec }));
  if (r.type !== "worktree_provision") throw new IpcError("unexpected response to worktree_add");
  return r;
}

/** Wait for a worktree's setup, at most `timeoutSeconds` (1-1800). */
export async function worktreeWait(path: string, timeoutSeconds: number): Promise<WorktreeProvision> {
  const r = ensureOk(await call<Response>("worktree_wait", { path, timeoutSeconds }));
  if (r.type !== "worktree_provision") throw new IpcError("unexpected response to worktree_wait");
  return r;
}

/** Set up a worktree, or carry on with a setup that failed; returns the job id.
 *  An option left out keeps what the unfinished setup was asked for. */
export async function worktreeSetup(
  path: string,
  options: { build?: WorktreeBuild; db?: WorktreeDbMode; migrate?: boolean } = {},
): Promise<string> {
  const r = await call<Response>("worktree_setup", {
    path,
    build: options.build ?? null,
    db: options.db ?? null,
    migrate: options.migrate ?? null,
  });
  return jobId(ensureOk(r), "worktree_setup");
}

/** Switch a worktree's database; returns the job id. */
export async function worktreeSetDatabase(
  path: string,
  db: WorktreeDbMode,
  migrate?: boolean,
): Promise<string> {
  const r = await call<Response>("worktree_set_database", { path, db, migrate: migrate ?? null });
  return jobId(ensureOk(r), "worktree_set_database");
}

/** Remove a worktree Yerd created, with its site. Uncommitted changes reject
 *  with the code `worktree_dirty` unless `force` is set. */
export async function worktreeRemove(
  path: string,
  force: boolean,
  dropDatabase: boolean,
): Promise<WorktreeRemoved> {
  const r = ensureOk(await call<Response>("worktree_remove", { path, force, dropDatabase }));
  if (r.type !== "worktree_removed") throw new IpcError("unexpected response to worktree_remove");
  return r;
}

/** Choose where new worktrees go. */
export async function setWorktreeLocation(location: WorktreeLocation): Promise<void> {
  ensureOk(await call<Response>("set_worktree_location", { location }));
}

/**
 * Run PHP `code` once in a Laravel site's application context (Tinker);
 * returns the job id to poll with {@link jobStatus}.
 */
export async function runTinker(site: string, code: string): Promise<string> {
  const r = ensureOk(await call<Response>("run_tinker", { site, code }));
  if (r.type !== "job_started") throw new IpcError("unexpected response to run_tinker");
  return r.job_id;
}

/** Installable vs installed versions per service. Fetches the listing on demand. */
export async function availableServices(): Promise<ServiceAvailability[]> {
  const r = ensureOk(await call<Response>("available_services"));
  return r.type === "available_services" ? r.services : [];
}

/** WordPress core version branches with their PHP compatibility range, from
 *  the yerd repo's hand-maintained meta/wordpress-versions.json. Daemon-cached;
 *  see `available_services` for the equivalent for services. */
export async function availableWordPressVersions(): Promise<WordPressVersionInfo[]> {
  const r = ensureOk(await call<Response>("available_wordpress_versions"));
  return r.type === "wordpress_versions" ? r.versions : [];
}

/** Mint a short-TTL, single-use token for one-click, pre-authenticated
 *  WordPress admin login (the "WP Admin" site action). Rejects if `site`
 *  doesn't exist or isn't WordPress. */
export async function mintWordPressLoginToken(site: string): Promise<string> {
  const r = ensureOk(await call<Response>("mint_wordpress_login_token", { site }));
  if (r.type !== "wordpress_login_token") {
    throw new IpcError("unexpected response to mint_wordpress_login_token");
  }
  return r.token;
}

/** Toggle WordPress one-click admin login for a site, and set which admin
 *  user it signs in as. Pass `user: null` to fall back to the
 *  earliest-created administrator. */
export async function setWordpressAutoLogin(
  name: string,
  enabled: boolean,
  user: string | null,
): Promise<void> {
  ensureOk(await call<Response>("set_wordpress_auto_login", { name, enabled, user }));
}

/** Override a site's front-controller mode: `true` funnels every request through
 *  the site-root `index.php`; `false` executes named `.php` files directly. */
export async function setFrontController(name: string, enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_front_controller", { name, enabled }));
}

/** List a WordPress site's administrator accounts, for the auto-login user
 *  picker. Fetched on demand via `wp user list`. */
export async function wordpressAdminUsers(site: string): Promise<WordPressAdminUser[]> {
  const r = ensureOk(await call<Response>("wordpress_admin_users", { site }));
  return r.type === "wordpress_admin_users" ? r.users : [];
}

export async function changeServiceVersion(service: string, version: string): Promise<void> {
  ensureOk(await call<Response>("change_service_version", { service, version }));
}

/** Move an installed engine to the newest patch label on its release line. */
export async function updateService(service: string): Promise<void> {
  ensureOk(await call<Response>("update_service", { service }));
}

export async function uninstallService(
  service: string,
  version: string,
  purge: boolean,
): Promise<void> {
  ensureOk(await call<Response>("uninstall_service", { service, version, purge }));
}

export async function startService(service: string): Promise<void> {
  ensureOk(await call<Response>("start_service", { service }));
}

export async function stopService(service: string): Promise<void> {
  ensureOk(await call<Response>("stop_service", { service }));
}

export async function restartService(service: string): Promise<void> {
  ensureOk(await call<Response>("restart_service", { service }));
}

/** Persist a new port; takes effect on the next start/restart. `secondary`
 *  sets the engine's second port (ClickHouse's native port) instead. */
export async function setServicePort(service: string, port: number, secondary = false): Promise<void> {
  ensureOk(await call<Response>("set_service_port", secondary ? { service, port, secondary } : { service, port }));
}

/** A service instance's stored configuration overrides, keyed by directive name.
 *  Refused by the daemon for a service that accepts none. */
export async function serviceOverrides(service: string): Promise<Record<string, string>> {
  const r = ensureOk(await call<Response>("service_overrides", { service }));
  return r.type === "service_overrides" ? r.overrides : {};
}

/** Persist one configuration override; takes effect on the next start/restart.
 *  The daemon validates the name/value shape and refuses a directive it manages
 *  itself, so its message is what the UI shows. */
export async function setServiceOverride(
  service: string,
  key: string,
  value: string,
): Promise<void> {
  ensureOk(
    await call<Response>("set_service_overrides", { service, overrides: { [key]: value } }),
  );
}

/** Drop one configuration override - an empty value is the daemon's remove
 *  signal. Takes effect on the next start/restart. */
export async function unsetServiceOverride(service: string, key: string): Promise<void> {
  await setServiceOverride(service, key, "");
}

/** The last `lines` lines of a service's log file. */
export async function serviceLogs(service: string, lines: number): Promise<string[]> {
  const r = ensureOk(await call<Response>("service_logs", { service, lines }));
  return r.type === "service_logs" ? r.lines : [];
}

/** The last `lines` lines of a PHP version's FPM log for this daemon run. */
export async function phpLogs(version: string, lines: number): Promise<string[]> {
  const r = ensureOk(await call<Response>("php_logs", { version, lines }));
  return r.type === "php_logs" ? r.lines : [];
}

/** The installable service types for the "Add Service" dialog. */
export async function addableServiceTypes(): Promise<AddableServiceType[]> {
  const r = ensureOk(await call<Response>("addable_service_types"));
  return r.type === "addable_services" ? r.types : [];
}

/** Add a new service instance. Returns its wire id. Tauri maps camelCase JS args
 *  to the command's snake_case Rust params, so `type_id` is sent as `typeId`. */
export async function addService(args: {
  type_id: string;
  site: string | null;
  port: number | null;
  version: string | null;
  autostart: boolean;
}): Promise<string> {
  const r = ensureOk(
    await call<Response>("add_service", {
      typeId: args.type_id,
      site: args.site,
      port: args.port,
      version: args.version,
      autostart: args.autostart,
    }),
  );
  return r.type === "service_instance_id" ? r.id : "";
}

/** Remove a per-site service instance. */
export async function removeService(service: string, purge: boolean): Promise<void> {
  ensureOk(await call<Response>("remove_service", { service, purge }));
}

/** Set whether a service starts with Yerd. */
export async function setServiceAutostart(service: string, enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_service_autostart", { service, enabled }));
}

/** Re-link a per-site instance to a different site. Returns the new wire id. */
export async function setServiceSite(service: string, site: string): Promise<string> {
  const r = ensureOk(await call<Response>("set_service_site", { service, site }));
  return r.type === "service_instance_id" ? r.id : service;
}

export async function createDatabase(service: string, name: string): Promise<void> {
  ensureOk(await call<Response>("create_database", { service, name }));
}

/** The user databases in a running SQL service (system schemas filtered out). */
export async function listDatabases(service: string): Promise<DatabaseSummary[]> {
  const r = ensureOk(await call<Response>("list_databases", { service }));
  return r.type === "databases" ? r.databases : [];
}

/** Mint a single-use, 30-second Adminer login URL for a running SQL service,
 *  optionally landing in `database`. The caller opens it in the browser. */
export async function openAdminer(
  service: string,
  database: string | null,
): Promise<string> {
  const r = ensureOk(await call<Response>("open_adminer", { service, database }));
  if (r.type !== "adminer_url") {
    throw new IpcError("unexpected response to open_adminer");
  }
  return r.url;
}

/** Move a web tool (only `adminer` today) to another `.test` domain. Setting
 *  its default domain restores it. */
export async function setWebToolDomain(tool: string, domain: string): Promise<void> {
  ensureOk(await call<Response>("set_web_tool_domain", { tool, domain }));
}

export async function dropDatabase(service: string, name: string): Promise<void> {
  ensureOk(await call<Response>("drop_database", { service, name }));
}

/** Dump a database to a SQL file (the daemon streams the bundled dump tool);
 *  gzip-compressed when the path ends in `.gz`. */
export async function backupDatabase(
  service: string,
  name: string,
  path: string,
): Promise<void> {
  ensureOk(await call<Response>("backup_database", { service, name, path }));
}

/** Restore a database from a `.sql` or `.sql.gz` file. The daemon drops and
 *  recreates the database first, or creates it when missing. */
export async function restoreDatabase(
  service: string,
  name: string,
  path: string,
): Promise<void> {
  ensureOk(await call<Response>("restore_database", { service, name, path }));
}

function jobId(r: Response, command: string): string {
  if (r.type !== "job_started") throw new IpcError(`unexpected response to ${command}`);
  return r.job_id;
}

/** Start a gzip snapshot of a database; returns the job id. Named snapshots
 *  are never pruned. */
export async function createDbSnapshot(
  service: string,
  name: string,
  snapshotName?: string,
): Promise<string> {
  const r = ensureOk(
    await call<Response>("create_db_snapshot", { service, name, snapshotName: snapshotName ?? null }),
  );
  return jobId(r, "create_db_snapshot");
}

/** A database's snapshots, newest first, plus the global keep-count. */
export async function listDbSnapshots(
  service: string,
  name: string,
): Promise<Pick<DbSnapshotsResponse, "snapshots" | "keep">> {
  const r = ensureOk(await call<Response>("list_db_snapshots", { service, name }));
  if (r.type !== "db_snapshots") throw new IpcError("unexpected response to list_db_snapshots");
  return { snapshots: r.snapshots, keep: r.keep };
}

/** Restore a snapshot (drop, recreate, replay); returns the job id. */
export async function restoreDbSnapshot(service: string, name: string, id: string): Promise<string> {
  return jobId(ensureOk(await call<Response>("restore_db_snapshot", { service, name, id })), "restore_db_snapshot");
}

/** Delete one snapshot. */
export async function deleteDbSnapshot(service: string, name: string, id: string): Promise<void> {
  ensureOk(await call<Response>("delete_db_snapshot", { service, name, id }));
}

/** Import a `.sql` or `.sql.gz` file into a database, creating it when
 *  missing (an existing one is never dropped); returns the job id. */
export async function importDatabase(service: string, name: string, path: string): Promise<string> {
  return jobId(ensureOk(await call<Response>("import_database", { service, name, path })), "import_database");
}

/** Set how many unnamed snapshots to keep per database (1 or more). */
export async function setDbSnapshotKeep(keep: number): Promise<void> {
  ensureOk(await call<Response>("set_db_snapshot_keep", { keep }));
}

// ── S3 storage (versitygw) ───────────────────────────────────────────────────

/** Bucket names in the running S3 gateway, sorted by name. */
export async function listBuckets(): Promise<string[]> {
  const r = ensureOk(await call<Response>("list_buckets"));
  if (r.type !== "buckets") throw new IpcError("unexpected response to list_buckets");
  return r.buckets.map((b) => b.name);
}

export async function createBucket(name: string): Promise<void> {
  ensureOk(await call<Response>("create_bucket", { name }));
}

/** Delete a bucket and its objects; resolves with how many objects were removed. */
export async function dropBucket(name: string): Promise<number> {
  const r = ensureOk(await call<Response>("drop_bucket", { name }));
  if (r.type !== "bucket_dropped") throw new IpcError("unexpected response to drop_bucket");
  return r.objects_removed;
}

export async function bucketStats(name: string): Promise<BucketStats> {
  const r = ensureOk(await call<Response>("bucket_stats", { name }));
  if (r.type !== "bucket_stats") throw new IpcError("unexpected response to bucket_stats");
  return { objects: r.objects, bytes: r.bytes };
}

/** The gateway endpoint and access key; the secret only when `showSecret`. */
export async function s3Credentials(showSecret: boolean): Promise<S3Credentials> {
  const r = ensureOk(await call<Response>("s3_credentials", { showSecret }));
  if (r.type !== "s3_credentials") throw new IpcError("unexpected response to s3_credentials");
  const creds: S3Credentials = { endpoint: r.endpoint, access_key: r.access_key };
  if (r.secret_key !== undefined) creds.secret_key = r.secret_key;
  return creds;
}

// ── mail capture ─────────────────────────────────────────────────────────────

/** Captured email metadata, newest first. */
export async function listMails(): Promise<MailSummary[]> {
  const r = ensureOk(await call<Response>("list_mails"));
  return r.type === "mails" ? r.mails : [];
}

/** One captured email's full decoded content (headers + bodies). */
export async function getMail(id: string): Promise<MailDetail> {
  const r = ensureOk(await call<Response>("get_mail", { id }));
  if (r.type !== "mail") throw new IpcError("unexpected response", "internal");
  return r.mail;
}

/** Delete every captured email. */
export async function clearMails(): Promise<void> {
  ensureOk(await call<Response>("clear_mails"));
}

/** Delete a specific set of captured emails by id (e.g. one application's mail). */
export async function deleteMails(ids: string[]): Promise<void> {
  ensureOk(await call<Response>("delete_mails", { ids }));
}

/** Mark a specific set of captured emails as read by id. */
export async function markMailsRead(ids: string[]): Promise<void> {
  ensureOk(await call<Response>("mark_mails_read", { ids }));
}

/** Persist the mail-capture SMTP port; takes effect on the next daemon restart. */
export async function setMailPort(port: number): Promise<void> {
  ensureOk(await call<Response>("set_mail_port", { port }));
}

/**
 * Persist the rootless HTTP/HTTPS fallback ports; takes effect on the next
 * daemon restart. The daemon rejects values < 1024, equal ports, or a change
 * while ports are elevated (surfaced as a thrown IpcError).
 */
export async function setFallbackPorts(http: number, https: number): Promise<void> {
  ensureOk(await call<Response>("set_fallback_ports", { http, https }));
}

/** Set the embedded DNS responder port; takes effect on the next daemon restart. */
export async function setDnsPort(port: number): Promise<void> {
  ensureOk(await call<Response>("set_dns_port", { port }));
}

/** Enable/disable mail capture; takes effect on the next daemon restart. */
export async function setMailEnabled(enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_mail_enabled", { enabled }));
}

/** Enable/disable the proxy's symlink-escape protection; takes effect immediately. */
export async function setSymlinkProtection(enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_symlink_protection", { enabled }));
}

/** Enable/disable serving Yerd's tools to AI agents over MCP. Enabling reaches
 *  running agent sessions on their next tool call; disabling applies to sessions
 *  started afterwards. */
export async function setMcpEnabled(enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_mcp_enabled", { enabled }));
}

/** Persist a new interface language in the daemon. The bridge then switches
 *  the tray, the native menus and every window to it. */
export async function setLanguage(language: Language): Promise<void> {
  ensureOk(await call<Response>("set_language", { language }));
}

/** Pick the interface language during first-run onboarding. Unlike
 *  {@link setLanguage} it also works before the daemon is running: the app
 *  switches at once and the bridge saves the choice when the daemon comes up. */
export async function chooseLanguage(language: Language): Promise<void> {
  await call<null>("choose_language", { language });
}

/** The language the desktop app is rendering in (from the daemon's config, or
 *  the OS locale before the daemon has ever run). */
export async function clientLanguage(): Promise<string> {
  return call<string>("client_language");
}

/** Read the outbound-proxy settings and the proxy they resolve to (redacted). */
export async function getNetworkSettings(): Promise<NetworkSettings> {
  const r = ensureOk(await call<Response>("get_network_settings"));
  if (r.type !== "network_settings") throw new IpcError("unexpected response to get_network_settings");
  return r.settings;
}

/**
 * Save the outbound-proxy settings. An omitted field keeps the stored value; an
 * empty string clears it (an empty HTTPS URL falls back to the HTTP proxy). A
 * URL still carrying the redacted `***` password keeps the stored password.
 */
export async function setNetworkSettings(
  mode: OutboundProxyMode,
  httpProxy?: string,
  httpsProxy?: string,
  noProxy?: string[],
): Promise<NetworkSettings> {
  const r = ensureOk(
    await call<Response>("set_network_settings", { mode, httpProxy, httpsProxy, noProxy }),
  );
  if (r.type !== "network_settings") throw new IpcError("unexpected response to set_network_settings");
  return r.settings;
}

/** Re-detect the proxy and fetch Yerd's release manifest through it. */
export async function testNetwork(): Promise<NetworkTestResult> {
  const r = ensureOk(await call<Response>("test_network"));
  if (r.type !== "network_test") throw new IpcError("unexpected response to test_network");
  return r.result;
}

/** Open (or focus) the separate Mails viewer window. Host command, not daemon IPC. */
export async function showMailsWindow(): Promise<void> {
  await call<void>("show_mails_window");
}

/** Hide the tray quick panel. Host command, not daemon IPC. */
export async function hideTrayPanel(): Promise<void> {
  await call<void>("hide_tray_panel");
}

/** Hide the tray quick panel and show the main window, on `route` if given. Host command, not daemon IPC. */
export async function openMainFromPanel(route?: string): Promise<void> {
  await call<void>("open_main_from_panel", { route: route ?? null });
}

// ── status / doctor ────────────────────────────────────────────────────────

export async function status(): Promise<StatusReport> {
  const r = ensureOk(await call<Response>("status"));
  if (r.type !== "status") throw new IpcError("unexpected response", "internal");
  return r.report;
}

export async function diagnose(): Promise<Diagnosis[]> {
  const r = ensureOk(await call<Response>("diagnose"));
  return r.type === "diagnoses" ? r.items : [];
}

export async function doctorFix(): Promise<DoctorFixResponse["report"]> {
  const r = ensureOk(await call<Response>("doctor_fix")) as DoctorFixResponse;
  return r.report;
}

// ── daemon info / about ────────────────────────────────────────────────────

export async function daemonInfo(): Promise<InfoResponse> {
  return ensureOk(await call<Response>("daemon_info")) as InfoResponse;
}

export async function protocolVersion(): Promise<number> {
  return call<number>("protocol_version");
}

/** Host OS, e.g. `"linux"` / `"macos"` / `"windows"` - gates platform UI. */
export async function hostPlatform(): Promise<string> {
  return call<string>("host_platform");
}

// ── host helpers (Tauri plugins, NOT daemon IPC) ───────────────────────────

/** The user's home directory, for showing paths as `~/…`. Resolves `null` when
 *  the path API is unavailable, so callers fall back to absolute paths. */
export async function homeDirectory(): Promise<string | null> {
  try {
    const { homeDir } = await import("@tauri-apps/api/path");
    return await homeDir();
  } catch {
    return null;
  }
}

export async function openInBrowser(url: string): Promise<void> {
  const { openUrl } = await import("@tauri-apps/plugin-opener");
  await openUrl(url);
}

/** Save attachment bytes (standard base64) in the app cache; return the path. */
export async function saveMailAttachment(
  filename: string,
  data: string,
): Promise<string> {
  return call<string>("save_mail_attachment", { filename, data });
}

/** Reveal a file or directory in the OS file manager. */
export async function openPath(path: string): Promise<void> {
  const { revealItemInDir } = await import("@tauri-apps/plugin-opener");
  await revealItemInDir(path);
}

/** Open a file with the OS default app for its type (e.g. the user's editor). */
export async function openInEditor(path: string): Promise<void> {
  const { openPath } = await import("@tauri-apps/plugin-opener");
  await openPath(path);
}

/** Open a site's folder in its preferred editor. The host resolves the folder
 *  from the daemon's site list and the editor from the stored preferences, so
 *  only a site name travels. */
export async function openSiteInEditor(site: string): Promise<LaunchOutcome> {
  return call<LaunchOutcome>("open_site_in_editor", { site });
}

/** Open the preferred terminal at a project directory. */
export async function openInTerminal(path: string): Promise<LaunchOutcome> {
  return call<LaunchOutcome>("open_terminal", { path });
}

/** Returns the chosen directory, or null if the user cancelled. */
export async function pickDirectory(defaultPath?: string): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const picked = await open({ directory: true, multiple: false, defaultPath });
  return typeof picked === "string" ? picked : null;
}

/** Save-file dialog (for backups). Returns the chosen path, or null if cancelled. */
export async function pickSaveFile(defaultPath?: string): Promise<string | null> {
  const { save } = await import("@tauri-apps/plugin-dialog");
  const picked = await save({ defaultPath });
  return typeof picked === "string" ? picked : null;
}

/** Open-file dialog (for restores). Returns the chosen path, or null if cancelled. */
export async function pickOpenFile(): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const picked = await open({ directory: false, multiple: false });
  return typeof picked === "string" ? picked : null;
}

/**
 * Open-file dialog for a PHP extension. Returns the chosen path, or null if
 * cancelled.
 *
 * The filter is `.so` only: the daemon rejects any other extension outright, so
 * offering `.dylib` on macOS would only produce a guaranteed failure. There is
 * no `defaultPath` because nothing reports a version's `extension_dir`.
 */
export async function pickExtensionFile(): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const picked = await open({
    directory: false,
    multiple: false,
    filters: [{ name: t("dialogs.phpExtensionFilter"), extensions: ["so"] }],
  });
  return typeof picked === "string" ? picked : null;
}

/**
 * Run `yerd elevate <target>` under OS elevation (pkexec / osascript). Returns
 * when the elevated process exits; rejects with the helper's message on failure.
 */
export async function elevate(target: ElevateTarget): Promise<void> {
  await call<void>("elevate", { target });
}

/**
 * Run `yerd elevate` with no target under OS elevation - applies every step
 * (trust, resolver, ports) in one prompt.
 */
export async function elevateAll(): Promise<void> {
  await call<void>("elevate_all");
}

/**
 * Apply resolver + ports in a single OS-elevation prompt (macOS "Fix all" uses
 * this so the two root steps share one password prompt; trust is in-process).
 */
export async function elevateResolverPorts(): Promise<void> {
  await call<void>("elevate_resolver_ports");
}

/**
 * Ask the daemon whether the TLD could change to `tld`, with no side effects.
 * Rejects with the daemon's reason (`invalid_setting`, `tld_elevation_required`,
 * or `internal` where the daemon's platform can't change the TLD).
 */
export async function checkTld(tld: string): Promise<void> {
  ensureOk(await call<Response>("check_tld", { tld }));
}

/**
 * Change the TLD by running `yerd tld set <tld>` under OS elevation. Resolves
 * once the elevated CLI exits; the daemon has restarted onto the new TLD by then.
 * Rejects with `invalid_setting` for a name that can't be selected, and with
 * `internal` when the elevated CLI fails, including a daemon that couldn't
 * save the new TLD.
 */
export async function changeTld(tld: string): Promise<void> {
  await call<void>("change_tld", { tld });
}

/**
 * Revert `elevate` for `target` under the same OS elevation (`yerd unelevate
 * <target>`). On macOS, unelevating the resolver restores the pre-Yerd resolver
 * from its backup (or removes Yerd's file if none). `ports` is reversible on
 * macOS only - callers gate the button accordingly.
 */
export async function unelevate(target: ElevateTarget): Promise<void> {
  await call<void>("unelevate", { target });
}

/**
 * Trust the local CA for the current user, in-process (macOS only). Needs no
 * root and prompts as "Yerd". Rejects with the OS error message on failure
 * (e.g. cancelled, keychain locked).
 */
export async function trustCa(): Promise<void> {
  await call<void>("trust_ca");
}

/**
 * Remove the current user's trust of the local CA (macOS only). Resolves to
 * `true` if the CA is *still* trusted afterwards - i.e. a system-wide trust set
 * via the terminal remains, which the GUI can't remove without root.
 */
export async function untrustCa(): Promise<boolean> {
  return call<boolean>("untrust_ca");
}

// ── daemon lifecycle + autostart (host commands, NOT daemon IPC) ────────────

/**
 * Start the daemon. `nudge` (macOS) controls whether a pending Login-Items
 * approval auto-opens System Settings; pass `false` from a flow that enables
 * several login items so they don't each open it (the caller opens it once).
 */
export async function startDaemon(nudge = true): Promise<void> {
  await call<void>("start_daemon", { nudge });
}

export async function stopDaemon(): Promise<void> {
  await call<void>("stop_daemon");
}

/**
 * Gather diagnostics explaining why the daemon isn't up - service-manager
 * status, the daemon's rolling-log tail, binary/socket checks, and host-computed
 * hints. Pass the message a prior `startDaemon` threw (if any) so the
 * never-launched cases (missing binary, translocation, register failure) carry
 * their most actionable signal.
 */
export async function daemonDiagnostics(startError?: string): Promise<DaemonDiagnostics> {
  return call<DaemonDiagnostics>("daemon_diagnostics", { startError });
}

/**
 * macOS: the version of a *newer* registered daemon that this (older) GUI refused
 * to reconfigure/downgrade, or `null` when there's no conflict. Drives the
 * Overview "this Yerd is older than your daemon" banner.
 */
export async function daemonVersionConflict(): Promise<string | null> {
  return call<string | null>("daemon_version_conflict");
}

export async function getAutostart(): Promise<AutostartState> {
  return call<AutostartState>("get_autostart");
}

export async function setAutostartDaemon(on: boolean, nudge = true): Promise<void> {
  await call<void>("set_autostart_daemon", { on, nudge });
}

export async function setAutostartGui(on: boolean, nudge = true): Promise<void> {
  await call<void>("set_autostart_gui", { on, nudge });
}

export async function setAutostartGuiMinimized(on: boolean): Promise<void> {
  await call<void>("set_gui_minimized", { on });
}

/** The daemon start/stop-with-the-app preferences (no service-manager probe). */
export async function getAppLifecycle(): Promise<AppLifecycle> {
  return call<AppLifecycle>("get_app_lifecycle");
}

export async function setStartDaemonWithApp(on: boolean): Promise<void> {
  await call<void>("set_start_daemon_with_app", { on });
}

export async function setStopDaemonOnQuit(on: boolean): Promise<void> {
  await call<void>("set_stop_daemon_on_quit", { on });
}

export async function setGuiMaximized(maximized: boolean): Promise<void> {
  await call<void>("set_gui_maximized", { maximized });
}

/**
 * macOS: zoom the calling window, or restore it, with the native frame
 * animation. Tauri's own maximize animates a decorationless window's frame with
 * redraw suppressed, which reads as the window sliding to the screen corner at
 * its old size before snapping to full size.
 */
export async function toggleWindowZoom(): Promise<void> {
  await call<void>("toggle_window_zoom");
}

/** The editors and terminals detected on the host. Detects once per session;
 *  `rescan` forces a fresh scan. */
export async function getExternalApps(rescan: boolean): Promise<AppsView> {
  return call<AppsView>("get_external_apps", { rescan });
}

/** The stored editor and terminal preferences with whether each is installed. */
export async function getExternalAppPrefs(): Promise<PrefsView> {
  return call<PrefsView>("get_external_app_prefs");
}

/** Store the editor or terminal (with `site`, that site's editor override).
 *  `value` is null (auto, or the global choice for a site), `"system"`, or a
 *  catalogue id. */
export async function setExternalApp(
  kind: AppKind,
  site: string | null,
  value: string | null,
): Promise<void> {
  await call<void>("set_external_app", { kind, site, value });
}

/** macOS: pick any `.app` bundle and store it. Null when cancelled. */
export async function chooseAppBundle(kind: AppKind, site: string | null): Promise<PrefView | null> {
  return call<PrefView | null>("choose_app_bundle", { kind, site });
}

/** Linux: the installed application entries a custom app can be picked from. */
export async function listDesktopApps(): Promise<DesktopApp[]> {
  return call<DesktopApp[]>("list_desktop_apps");
}

/** Linux: store a listed application entry as the editor or terminal. */
export async function setDesktopApp(kind: AppKind, site: string | null, desktopId: string): Promise<void> {
  await call<void>("set_desktop_app", { kind, site, desktopId });
}

export async function getTrayIconVariant(): Promise<TrayIconVariant> {
  return call<TrayIconVariant>("get_tray_icon_variant");
}

export async function setTrayIconVariant(variant: TrayIconVariant): Promise<void> {
  await call<void>("set_tray_icon_variant", { variant });
}

export async function getTitleBarStyle(): Promise<TitleBarStyle> {
  return call<TitleBarStyle>("get_title_bar_style");
}

export async function setTitleBarStyle(style: TitleBarStyle): Promise<void> {
  await call<void>("set_title_bar_style", { style });
}

// ── onboarding / first-run ───────────────────────────────────────────────────

/** First-run decision inputs: has the journey run, and is Yerd already set up? */
export async function setupState(): Promise<SetupState> {
  return call<SetupState>("setup_state");
}

/** Mark the first-run welcome journey complete (persisted host-side). */
export async function markOnboarded(): Promise<void> {
  await call<void>("mark_onboarded");
}

// ── optional: install the bundled `yerd` CLI on PATH (macOS) ────────────────

/** Whether the bundled `yerd` CLI is linked onto PATH (`{data}/bin/yerd`). */
export async function cliPathStatus(): Promise<CliPathStatus> {
  return call<CliPathStatus>("cli_path_status");
}

/** Symlink the bundled `yerd` onto PATH and add `{data}/bin` to the shell rc. */
export async function installCliToPath(): Promise<void> {
  await call<void>("install_cli_to_path");
}

/** Remove the `{data}/bin/yerd` symlink. */
export async function removeCliFromPath(): Promise<void> {
  await call<void>("remove_cli_from_path");
}

/** Open System Settings → Login Items (macOS) to approve the background daemon. */
export async function openLoginItems(): Promise<void> {
  await call<void>("open_login_items");
}

/**
 * macOS: whether the launch-time daemon self-repair thread (`setup_app`) is
 * currently re-registering/kickstarting the daemon. Always false elsewhere -
 * no such thread runs on other OSes.
 */
export async function daemonSelfRepairBusy(): Promise<boolean> {
  return call<boolean>("daemon_self_repair_busy");
}

// ── dumps (Laravel telemetry) ────────────────────────────────────────────────

/** Page buffered dump events newer than `since` (0 = all). */
export async function listDumps(since: number): Promise<DumpsResponse> {
  const r = ensureOk(await call<Response>("list_dumps", { since }));
  if (r.type === "dumps") return r;
  return {
    type: "dumps",
    events: [],
    removed_ids: [],
    counts: emptyDumpCounts(),
    latest_id: 0,
    min_live_id: 0,
  };
}

/** Dump-server status (enabled, port, running, extension presence, counts). */
export async function dumpsStatus(): Promise<DumpsStatusResponse> {
  const r = ensureOk(await call<Response>("dumps_status"));
  if (r.type === "dumps_status") return r;
  return {
    type: "dumps_status",
    enabled: false,
    port: 2304,
    running: false,
    persist: false,
    extensions: [],
    counts: emptyDumpCounts(),
    features: {},
  };
}

export async function clearDumps(): Promise<void> {
  ensureOk(await call<Response>("clear_dumps"));
}

export async function deleteDump(id: number): Promise<void> {
  ensureOk(await call<Response>("delete_dump", { id }));
}

export async function setDumpsEnabled(enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_dumps_enabled", { enabled }));
}

export async function setDumpsPersist(persist: boolean): Promise<void> {
  ensureOk(await call<Response>("set_dumps_persist", { persist }));
}

export async function setDumpsPort(port: number): Promise<void> {
  ensureOk(await call<Response>("set_dumps_port", { port }));
}

export async function setDumpFeature(feature: string, enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_dump_feature", { feature, enabled }));
}

/** Open the standalone dumps viewer window. */
export async function showDumpsWindow(): Promise<void> {
  await call<void>("show_dumps_window");
}

function emptyDumpCounts(): DumpCounts {
  return { dumps: 0, queries: 0, jobs: 0, views: 0, requests: 0, logs: 0, cache: 0, http: 0 };
}

// ── insights (per-site request performance) ─────────────────────────────────

function expectInsights<T extends Response["type"]>(r: Response, type: T): Extract<Response, { type: T }> {
  const ok = ensureOk(r);
  if (ok.type !== type) throw new IpcError(`unexpected response, wanted ${type}`, "internal");
  return ok as Extract<Response, { type: T }>;
}

/** Recording sites, thresholds, the global capture switch and the open-issue count. */
export async function insightsStatus(): Promise<InsightsStatusResponse> {
  return expectInsights(await call<Response>("insights_status"), "insights_status");
}

/** Turn Insights recording on or off for one site. */
export async function setInsightsEnabled(site: string, enabled: boolean): Promise<void> {
  ensureOk(await call<Response>("set_insights_enabled", { site, enabled }));
}

/** Replace the issue-detection thresholds. */
export async function setInsightsThresholds(thresholds: InsightsThresholds): Promise<void> {
  ensureOk(await call<Response>("set_insights_thresholds", { thresholds }));
}

/** The Overview tab for one site and range. */
export async function insightsOverview(site: string, range: InsightsRange): Promise<InsightsOverview> {
  return expectInsights(await call<Response>("insights_overview", { site, range }), "insights_overview").overview;
}

/** Recorded requests for one site, newest or slowest first. A blank query is not sent. */
export async function listInsightsRequests(
  site: string,
  range: InsightsRange,
  sort: InsightsSort,
  limit: number,
  query?: string,
): Promise<InsightsRequestSummary[]> {
  const q = query?.trim() || null;
  return expectInsights(
    await call<Response>("list_insights_requests", { site, range, query: q, sort, limit }),
    "insights_requests",
  ).requests;
}

/** One recorded request's drill-in; `tsMs` is its start, which picks the hour file. */
export async function getInsightsRequest(site: string, id: string, tsMs: number): Promise<InsightsRequestDetail> {
  return expectInsights(
    await call<Response>("get_insights_request", { site, requestId: id, tsMs }),
    "insights_request",
  ).request;
}

/** Dismiss or restore one detected issue. */
export async function dismissInsightsIssue(site: string, key: string, dismissed: boolean): Promise<void> {
  ensureOk(await call<Response>("dismiss_insights_issue", { site, key, dismissed }));
}

/** Delete everything recorded for one site. */
export async function clearInsights(site: string): Promise<void> {
  ensureOk(await call<Response>("clear_insights", { site }));
}

// ── GUI diagnostic logs (host-only; no daemon IPC) ──────────────────────────

/** Append a line to the per-session GUI host log ({cache}/yerd-gui.log). */
export async function guiLog(level: string, message: string): Promise<void> {
  await call<void>("gui_log", { level, message });
}

/** The GUI session log + a tail of the daemon's own rolling log (Settings → Logs). */
export async function getGuiLogs(): Promise<GuiLogs> {
  return call<GuiLogs>("get_gui_logs");
}

/** A pretty-printed JSON diagnostics snapshot (paths, service config, ERROR
 * lines from the logs) for the Settings → Diagnostics button. */
export async function getDiagnostics(): Promise<string> {
  return call<string>("get_diagnostics");
}
