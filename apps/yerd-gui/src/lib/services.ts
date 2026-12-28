/**
 * Pure derivations for the Services screen. No I/O; inputs are the daemon's
 * `list_services`, `list_databases` and status replies.
 */
import type {
  AddableServiceType,
  ServiceRunState,
  ServiceStatus,
  SiteEntry,
  StatusReport,
} from "@/ipc/types";
import { t } from "@/i18n";

/** A per-site instance (Reverb) has no installed version, but it is still a
 *  configured, startable instance identified by its linked site. */
export function isPerSite(s: ServiceStatus): boolean {
  return !!s.site;
}

/** Whether the row is a configured instance (installed engine, or a per-site
 *  instance) rather than an uninstalled single-instance engine. */
export function isInstalled(s: ServiceStatus): boolean {
  return s.installed_versions.length > 0 || isPerSite(s);
}

/** Whether Start applies: a configured instance that is not running. */
export function canStart(s: ServiceStatus): boolean {
  return isInstalled(s) && s.state !== "running";
}

/** Whether Stop applies: running, or failed with a process to clean up. */
export function canStop(s: ServiceStatus): boolean {
  return s.state === "running" || s.state === "failed";
}

/** The version to show: the active/selected one, falling back to what's on disk. */
export function versionLabel(s: ServiceStatus): string {
  return s.selected_version ?? s.installed_versions[s.installed_versions.length - 1] ?? "-";
}

/** Order two dotted service versions numerically (`9.10.0` after `9.9.1`); a
 *  missing or non-numeric segment counts as 0, and a variant suffix (`-full`)
 *  is ignored, so `18.4-full` and `18.4` compare equal. Used for downgrade
 *  decisions. */
function compareNumeric(a: string, b: string): number {
  const pa = a.split(".").map((p) => Number.parseInt(p, 10) || 0);
  const pb = b.split(".").map((p) => Number.parseInt(p, 10) || 0);
  for (let i = 0; i < Math.max(pa.length, pb.length); i += 1) {
    const diff = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (diff !== 0) return diff;
  }
  return 0;
}

/** The text after the first `-`, or "" for a label with no variant. */
function variantOf(version: string): string {
  const dash = version.indexOf("-");
  return dash < 0 ? "" : version.slice(dash + 1);
}

/** Order two dotted service versions for display: numerically (`9.10.0` after
 *  `9.9.1`, a missing or non-numeric segment counts as 0), then a base build
 *  before its `-full` sibling. This deliberately differs from the daemon's
 *  ascending lists, which put the variant first. */
export function compareServiceVersions(a: string, b: string): number {
  const numeric = compareNumeric(a, b);
  if (numeric !== 0) return numeric;
  const va = variantOf(a);
  const vb = variantOf(b);
  if (va === vb) return 0;
  if (va === "") return -1;
  if (vb === "") return 1;
  return va < vb ? -1 : 1;
}

/** Order two installed versions the way the daemon's `ServiceVersion` does:
 *  numerically, then a variant (`-full`) below its base build, so the newest
 *  installed version matches the one the daemon starts. */
function compareDaemonOrder(a: string, b: string): number {
  const numeric = compareNumeric(a, b);
  if (numeric !== 0) return numeric;
  const va = variantOf(a);
  const vb = variantOf(b);
  if (va === vb) return 0;
  if (va === "") return 1;
  if (vb === "") return -1;
  return va < vb ? -1 : 1;
}

/** The last of `sortedAsc` with `variant`, else the last of all, else "". */
function newestOfVariant(sortedAsc: readonly string[], variant: string): string {
  const matching = sortedAsc.filter((v) => variantOf(v) === variant);
  return matching[matching.length - 1] ?? sortedAsc[sortedAsc.length - 1] ?? "";
}

/** The engines whose stored data an older version can't open (MySQL and
 *  MariaDB keep one shared datadir; PostgreSQL clusters are per major and an
 *  older version can't read a newer one), so the GUI never switches them down.
 *  MongoDB keeps a data directory per release line, so switching down is safe. */
const NO_DOWNGRADE = new Set(["mysql", "mariadb", "postgres"]);

/** Whether switching this engine to an older version is refused. */
export function blocksDowngrade(typeId: string): boolean {
  return NO_DOWNGRADE.has(typeId);
}

/** The version a Change replaces: the selected one, else the newest installed. */
export function currentVersion(s: ServiceStatus): string | null {
  if (s.selected_version) return s.selected_version;
  const sorted = [...s.installed_versions].sort(compareDaemonOrder);
  return sorted[sorted.length - 1] ?? null;
}

/** One option in the Change version picker. */
export interface VersionChoice {
  value: string;
  label: string;
  downgrade: boolean;
}

/**
 * The Change version picker: every offered version not already installed,
 * oldest first, each flagged when it is older than `current`. Engines that
 * can't move down (`blocksDowngrade`) don't list older versions at all, and
 * `olderHidden` says some were left out. The preselection is the newest
 * version newer than `current` with the same variant (`-full` or none), else
 * the newest newer one, or "" when only older ones exist so a downgrade is
 * never one click away.
 */
export function versionChoices(
  available: readonly string[],
  installed: readonly string[],
  current: string | null,
  typeId: string,
): { options: VersionChoice[]; preselect: string; olderHidden: boolean } {
  const have = new Set(installed);
  const all = available
    .filter((v) => !have.has(v))
    .sort(compareServiceVersions)
    .map((v) => ({
      value: v,
      label: `v${v}`,
      downgrade: current !== null && compareNumeric(v, current) < 0,
    }));
  const hide = blocksDowngrade(typeId);
  const options = hide ? all.filter((o) => !o.downgrade) : all;
  const newer = options.filter((o) => !o.downgrade).map((o) => o.value);
  return {
    options,
    preselect: newestOfVariant(newer, variantOf(current ?? "")),
    olderHidden: options.length < all.length,
  };
}

/** The Add service version picker: the daemon's newest patch of each line
 *  (falling back to every published label from an older daemon), oldest
 *  first, with the newest base build preselected. */
export function addableVersions(entry: AddableServiceType | undefined): {
  options: string[];
  preselect: string;
} {
  const options = [...(entry?.latest_versions ?? entry?.available_versions ?? [])].sort(
    compareServiceVersions,
  );
  return { options, preselect: newestOfVariant(options, "") };
}

function major(version: string): string {
  return version.split(".")[0] ?? version;
}

/** The `major.minor` release line of a version (`8.0.38` is `8.0`), or the
 *  major alone when there is no minor. */
function releaseLine(version: string): string {
  return version.split("-")[0]?.split(".").slice(0, 2).join(".") ?? version;
}

/** The note under the Change version picker, matching what the daemon does to
 *  the engine's data for this switch. */
export function changeVersionNote(
  typeId: string,
  name: string,
  current: string | null,
  target: string,
): { text: string; blocked: boolean } {
  if (!target) {
    return {
      text: blocksDowngrade(typeId)
        ? t("services.change.onlyOlderBlocked", { name })
        : t("services.change.onlyOlder"),
      blocked: true,
    };
  }
  const downgrade = current !== null && compareNumeric(target, current) < 0;
  if (downgrade && blocksDowngrade(typeId)) {
    return {
      text: t("services.change.downgradeBlocked", { name, current: current ?? "", target }),
      blocked: true,
    };
  }
  if (typeId === "meilisearch") {
    return {
      text: t("services.change.meilisearch"),
      blocked: false,
    };
  }
  if (typeId === "postgres" && current !== null && major(current) !== major(target)) {
    return {
      text: t("services.change.postgresMajor", {
        name,
        current,
        target,
        targetMajor: major(target),
        currentMajor: major(current),
      }),
      blocked: false,
    };
  }
  if (typeId === "elasticsearch" && current !== null && major(current) !== major(target)) {
    return {
      text: t("services.change.elasticsearchMajor", {
        name,
        current,
        target,
        targetMajor: major(target),
        currentMajor: major(current),
      }),
      blocked: false,
    };
  }
  if (typeId === "mongodb" && current !== null && releaseLine(current) !== releaseLine(target)) {
    const from = releaseLine(current);
    return {
      text: t("services.change.mongodbLine", { name, current, target, targetLine: releaseLine(target), from }),
      blocked: false,
    };
  }
  if (typeId === "clickhouse" && current !== null && releaseLine(current) !== releaseLine(target)) {
    const from = releaseLine(current);
    return {
      text: t("services.change.clickhouseLine", { name, current, target, targetLine: releaseLine(target), from }),
      blocked: false,
    };
  }
  return {
    text: t("services.change.default"),
    blocked: false,
  };
}

/** The version Uninstall removes, and the one its menu item and confirm name:
 *  the selected version when it is installed, else the newest installed. */
export function uninstallVersion(s: ServiceStatus): string {
  if (s.selected_version && s.installed_versions.includes(s.selected_version)) return s.selected_version;
  const sorted = [...s.installed_versions].sort(compareDaemonOrder);
  return sorted[sorted.length - 1] ?? "";
}

/** Whether this instance carries a version to show (engines do; app servers like
 *  Reverb run against a site's PHP and have none). */
export function hasVersion(s: ServiceStatus): boolean {
  return !isPerSite(s) && (!!s.selected_version || s.installed_versions.length > 0);
}

/** Mirror of the daemon's `validate_db_name` for instant feedback when *creating*
 *  a database (the daemon re-validates authoritatively). Drop, backup, and restore
 *  act on names that already exist and are not gated by this. */
export function isValidDbName(name: string): boolean {
  return /^[A-Za-z_]\w{0,62}$/.test(name);
}

/** The message shown under an invalid new database name. */
export function dbNameHint(): string {
  return t("services.databases.nameHint");
}

/** Whether this is the S3 storage gateway (versitygw). */
export function isS3(s: ServiceStatus): boolean {
  return (s.type_id ?? s.service) === "versitygw";
}

/** The list's groups, in display order. */
export type ServiceGroup = "databases" | "cache" | "storage" | "site";

/** One labelled group of installed services. */
export interface ServiceSection {
  group: ServiceGroup;
  label: string;
  items: ServiceStatus[];
}

function groupLabel(group: ServiceGroup): string {
  switch (group) {
    case "databases":
      return t("services.groups.databases");
    case "cache":
      return t("services.groups.cache");
    case "storage":
      return t("services.groups.storage");
    case "site":
      return t("services.groups.site");
  }
}

/** Whether this is MongoDB, a database engine without SQL databases to list. */
function isMongoDb(s: ServiceStatus): boolean {
  return (s.type_id ?? s.service) === "mongodb";
}

/** The group a service is listed under: per-site instances, S3 storage, SQL
 *  engines and MongoDB, then everything else (caches, search, any kind the GUI
 *  doesn't know yet). */
export function serviceGroup(s: ServiceStatus): ServiceGroup {
  if (isPerSite(s)) return "site";
  if (isS3(s)) return "storage";
  return s.supports_databases || isMongoDb(s) ? "databases" : "cache";
}

/** Installed services grouped for the list, in daemon order within a group and
 *  with empty groups left out. */
export function serviceSections(services: ServiceStatus[]): ServiceSection[] {
  const order: ServiceGroup[] = ["databases", "cache", "storage", "site"];
  return order
    .map((group) => ({
      group,
      label: groupLabel(group),
      items: services.filter((s) => isInstalled(s) && serviceGroup(s) === group),
    }))
    .filter((section) => section.items.length > 0);
}

/** The lowercase state word rows and the table show. */
export function statusWord(state: ServiceRunState): string {
  switch (state) {
    case "running":
      return t("services.state.running");
    case "stopped":
      return t("services.state.stopped");
    case "failed":
      return t("services.state.failed");
  }
}

function countNoun(s: ServiceStatus, count: number): string {
  return isS3(s)
    ? t("services.counts.buckets", { count }, count)
    : t("services.counts.databases", { count }, count);
}

/** A list row's second line: `running · :3308 · 16 databases`, or `6 buckets`
 *  for S3. The count shows only for a running engine whose databases or buckets
 *  have been listed. */
export function statusLine(s: ServiceStatus, dbCount: number | null): string {
  const parts = [statusWord(s.state), `:${s.port}`];
  if (s.state === "running" && dbCount !== null) parts.push(countNoun(s, dbCount));
  return parts.join(" · ");
}

/** The inspector header's status: `Running · PID 56020`, `Stopped` or `Failed`. */
export function headerStatus(s: ServiceStatus): string {
  if (s.state === "running") {
    return s.pid ? t("services.header.runningPid", { pid: String(s.pid) }) : t("common.running");
  }
  return s.state === "failed" ? t("services.header.failed") : t("common.stopped");
}

/** The linked site's address: its primary domain when the site has one set,
 *  else `{site}.{tld}` (`reverb.test`). "" for a single-instance engine with no
 *  site. */
export function siteDomain(s: ServiceStatus, tld: string, sites: readonly SiteEntry[] = []): string {
  if (!s.site) return "";
  const linked = sites.find((site) => site.name === s.site);
  return linked?.primary_domain ?? `${s.site}.${tld}`;
}

/** The configured loopback address; the daemon binds every engine to 127.0.0.1. */
export function address(s: ServiceStatus): string {
  return `127.0.0.1:${s.port}`;
}

/** The compact table's DETAILS cell. */
export function detailsCell(s: ServiceStatus, dbCount: number | null): string {
  if (isPerSite(s)) return "WebSockets";
  if ((s.supports_databases || isS3(s)) && s.state === "running" && dbCount !== null) {
    return countNoun(s, dbCount);
  }
  return "—";
}

/** The database a Laravel parallel-testing copy was made from: Laravel names its
 *  copies `{database}_test_{n}`. Null for any other name. */
export function testCopyBase(name: string): string | null {
  const m = /^(.+)_test_\d+$/.exec(name);
  return m?.[1] ?? null;
}

/** One row of the Databases card, with the test copies folded into it. */
export interface DatabaseRow {
  name: string;
  copies: number;
}

/** The Databases card's counts for its footer. */
export interface DatabaseCounts {
  shown: number;
  total: number;
  hiddenCopies: number;
}

function copyRoot(name: string, present: Set<string>): string | null {
  let base = testCopyBase(name);
  if (base === null || !present.has(base)) return null;
  let root = base;
  for (;;) {
    base = testCopyBase(root);
    if (base === null || !present.has(base)) return root;
    root = base;
  }
}

/**
 * The Databases card's rows. A name counts as a test copy only when the
 * database it was copied from is also listed, so a real `report_test_2` with no
 * `report` stays a row. With `hideCopies` the copies are left out and counted
 * against the database they came from; otherwise every name is a row. The
 * filter (case-insensitive substring) applies after grouping.
 */
export function groupDatabases(
  names: string[],
  opts: { hideCopies: boolean; filter: string },
): { rows: DatabaseRow[]; counts: DatabaseCounts } {
  const present = new Set(names);
  const copies = new Map<string, number>();
  let hiddenCopies = 0;
  const kept: string[] = [];
  for (const name of names) {
    const root = opts.hideCopies ? copyRoot(name, present) : null;
    if (root === null) {
      kept.push(name);
      continue;
    }
    hiddenCopies += 1;
    copies.set(root, (copies.get(root) ?? 0) + 1);
  }
  const all = kept.map((name) => ({ name, copies: copies.get(name) ?? 0 }));
  const q = opts.filter.trim().toLowerCase();
  const rows = q ? all.filter((r) => r.name.toLowerCase().includes(q)) : all;
  return { rows, counts: { shown: rows.length, total: all.length, hiddenCopies } };
}

/** The Databases card's footer: `Showing 12 of 22 · 214 test copies hidden`. */
export function databasesFooter(counts: DatabaseCounts, hideCopies: boolean): string {
  const base = t("services.databases.showing", { shown: counts.shown, total: counts.total });
  if (!hideCopies || counts.hiddenCopies === 0) return base;
  return `${base} · ${t("services.databases.copiesHidden", { count: counts.hiddenCopies }, counts.hiddenCopies)}`;
}

/** The database the Connect card starts on: the first that isn't a test copy. */
export function defaultConnectDb(names: string[]): string {
  const present = new Set(names);
  return names.find((n) => copyRoot(n, present) === null) ?? names[0] ?? "";
}

/** One line of a `.env` block; `strong` lines are the ones a user edits or checks. */
export interface EnvLine {
  text: string;
  strong: boolean;
}

function lines(texts: string[], strong: string[] = []): EnvLine[] {
  return texts.map((text) => ({ text, strong: strong.some((k) => text.startsWith(`${k}=`)) }));
}

/** The `.env` block for a SQL engine. Credentials mirror the daemon's: SQL
 *  engines bind localhost with no password (root for MySQL/MariaDB, postgres for
 *  Postgres). A blank database becomes the `your_database` placeholder. */
export function sqlEnv(typeId: string, port: number, database: string): EnvLine[] {
  const connection = typeId === "postgres" ? "pgsql" : typeId;
  const user = typeId === "postgres" ? "postgres" : "root";
  return lines(
    [
      `DB_CONNECTION=${connection}`,
      "DB_HOST=127.0.0.1",
      `DB_PORT=${port}`,
      `DB_DATABASE=${database.trim() || "your_database"}`,
      `DB_USERNAME=${user}`,
      "DB_PASSWORD=",
    ],
    ["DB_DATABASE"],
  );
}

/** The cache, session and queue block for Redis (Valkey). */
export function redisEnv(port: number): EnvLine[] {
  return lines([
    "REDIS_CLIENT=phpredis",
    "REDIS_HOST=127.0.0.1",
    "REDIS_PASSWORD=null",
    `REDIS_PORT=${port}`,
    "",
    "CACHE_STORE=redis",
    "SESSION_DRIVER=redis",
    "QUEUE_CONNECTION=redis",
  ]);
}

/** The Laravel Scout block for Meilisearch; a blank prefix becomes `your_app`. */
export function meilisearchEnv(port: number, prefix: string): EnvLine[] {
  return lines([
    "SCOUT_DRIVER=meilisearch",
    `SCOUT_PREFIX=${prefix.trim() || "your_app"}_`,
    `MEILISEARCH_HOST=http://127.0.0.1:${port}`,
    "MEILISEARCH_KEY=",
  ]);
}

/** The `mongodb/laravel-mongodb` block for MongoDB. The database is a fixed
 *  placeholder: MongoDB creates a database on first write. */
export function mongodbEnv(port: number): EnvLine[] {
  return lines(
    ["DB_CONNECTION=mongodb", `MONGODB_URI=mongodb://127.0.0.1:${port}`, "MONGODB_DATABASE=your_database"],
    ["MONGODB_DATABASE"],
  );
}

/** The generic ClickHouse block for its HTTP interface (user `default`, no
 *  password, as the daemon runs it). A blank database becomes `default`. */
export function clickhouseEnv(port: number, database: string): EnvLine[] {
  return lines(
    [
      "CLICKHOUSE_HOST=127.0.0.1",
      `CLICKHOUSE_PORT=${port}`,
      "CLICKHOUSE_USERNAME=default",
      "CLICKHOUSE_PASSWORD=",
      `CLICKHOUSE_DATABASE=${database.trim() || "default"}`,
    ],
    ["CLICKHOUSE_DATABASE"],
  );
}

/** Whether the engine takes a `.sql` import and opens in Adminer; ClickHouse
 *  does neither. */
export function supportsSqlImport(s: ServiceStatus): boolean {
  return (s.type_id ?? s.service) !== "clickhouse";
}

/** The file extension a database backup is saved with: ClickHouse writes its
 *  native `.zip` archive, every other engine a `.sql` dump. */
export function backupExtension(s: ServiceStatus): string {
  return (s.type_id ?? s.service) === "clickhouse" ? ".zip" : ".sql";
}

/** Whether the daemon refuses to drop or restore into this database:
 *  ClickHouse's `default`. */
export function isProtectedDatabase(s: ServiceStatus, name: string): boolean {
  return (s.type_id ?? s.service) === "clickhouse" && name === "default";
}

/** Where a browser reaches a site: host, scheme and port. */
export interface SitePublic {
  host: string;
  scheme: string;
  port: number;
}

/** The site's full public domain, scheme, and the port the browser actually
 *  uses, as `siteUrl` decides it: with an elevated-port redirect active
 *  (`port_redirect`) traffic reaches the default 443/80 even though the daemon
 *  bound 8443/8080; only a genuine rootless bind exposes the fallback port. */
export function reverbPublic(
  site: SiteEntry | null,
  siteName: string,
  report: StatusReport | null,
): SitePublic {
  const tld = report?.tld ?? "test";
  const host = site?.primary_domain ?? `${siteName}.${tld}`;
  const secure = site?.secure ?? false;
  const dflt = secure ? 443 : 80;
  const bound = secure ? report?.https.bound : report?.http.bound;
  const redirected = report?.port_redirect === true;
  const port = !redirected && bound && bound > 0 ? bound : dflt;
  return { host, scheme: secure ? "https" : "http", port };
}

/** A Reverb instance's two `.env` halves: the server (localhost) and the browser
 *  side (Echo), which reaches Reverb over the site's `/app` proxy. */
export interface ReverbEnv {
  server: EnvLine[];
  browser: EnvLine[];
  host: string;
}

/** The `.env` block for a Reverb instance. */
export function reverbEnv(port: number, pub: SitePublic): ReverbEnv {
  return {
    host: pub.host,
    server: lines(
      [
        "REVERB_APP_ID=my-app-id",
        "REVERB_APP_KEY=my-app-key",
        "REVERB_APP_SECRET=my-app-secret",
        "REVERB_HOST=127.0.0.1",
        `REVERB_PORT=${port}`,
        "REVERB_SCHEME=http",
      ],
      ["REVERB_PORT"],
    ),
    browser: lines(
      [
        'VITE_REVERB_APP_KEY="${REVERB_APP_KEY}"',
        `VITE_REVERB_HOST=${pub.host}`,
        `VITE_REVERB_PORT=${pub.port}`,
        `VITE_REVERB_SCHEME=${pub.scheme}`,
      ],
      ["VITE_REVERB_HOST"],
    ),
  };
}

/** The text Copy for .env puts on the clipboard. */
export function envText(env: EnvLine[] | ReverbEnv): string {
  if (Array.isArray(env)) return env.map((l) => l.text).join("\n");
  return [
    "# Reverb server - Yerd supervises this on localhost",
    ...env.server.map((l) => l.text),
    "",
    `# Laravel Echo (browser) - reaches Reverb over ${env.host} via Yerd's /app proxy`,
    ...env.browser.map((l) => l.text),
  ].join("\n");
}

/** Which `.env` block the Connect card shows, or `none` for a kind it has no
 *  snippet for. */
export type ConnectKind = "sql" | "redis" | "meilisearch" | "mongodb" | "clickhouse" | "s3" | "site" | "none";

/** The Connect card's block for a service. */
export function connectKind(s: ServiceStatus): ConnectKind {
  if (isPerSite(s)) return "site";
  const type = s.type_id ?? s.service;
  if (type === "mysql" || type === "mariadb" || type === "postgres") return "sql";
  if (type === "redis") return "redis";
  if (type === "meilisearch") return "meilisearch";
  if (type === "mongodb") return "mongodb";
  if (type === "clickhouse") return "clickhouse";
  if (type === "versitygw") return "s3";
  return "none";
}

/** The last segment of a POSIX or Windows path. */
export function fileName(path: string): string {
  return path.split(/[/\\]/).pop() ?? path;
}

/**
 * How a log line is painted: errors red, everything else plain. Covers service
 * logs and the PHP-FPM log, where PHP writes `PHP Fatal error:` in mixed case.
 */
export function logLineTone(line: string): "error" | "plain" {
  return /\b(ERROR|FATAL|PANIC)\b|\[ERROR\]|\bPHP (Fatal|Parse) error\b/.test(line) ? "error" : "plain";
}

/** The Uninstall confirm's body; `purge` is the "Also delete the stored data" choice. */
export function purgeCopy(name: string, dbCount: number | null, purge = false): string {
  if (purge) {
    if (dbCount === null) return t("services.uninstall.purgeData", { name });
    return t("services.uninstall.purgeDatabases", { name, count: dbCount }, dbCount);
  }
  if (dbCount === null) return t("services.uninstall.keepData", { name });
  return t("services.uninstall.keepDatabases", { name, count: dbCount }, dbCount);
}

/** Instant feedback for a new bucket name: the S3 length, character and
 *  start/end rules plus no `..`. The daemon re-validates authoritatively and
 *  alone enforces the reserved prefixes, suffixes and IP-address form. */
export function bucketNameError(name: string): string | null {
  if (!/^[a-z0-9.-]*$/.test(name)) return t("services.buckets.nameChars");
  if (name.length < 3) return t("services.buckets.nameShort");
  if (name.length > 63) return t("services.buckets.nameLong");
  if (!/^[a-z0-9]/.test(name) || !/[a-z0-9]$/.test(name)) return t("services.buckets.nameEnds");
  if (name.includes("..")) return t("services.buckets.nameDots");
  return null;
}

/** Whether a new bucket name passes the client-side rules in {@link bucketNameError}. */
export function isValidBucketName(name: string): boolean {
  return bucketNameError(name) === null;
}

/** The hint under the new-bucket field. */
export function bucketNameHint(): string {
  return t("services.buckets.nameHint");
}

const COUNT = new Intl.NumberFormat("en-US");

/** A byte size in decimal units with one decimal: `312.4 MB`, `512 B`. */
export function formatBytes(bytes: number): string {
  if (bytes < 1000) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes / 1000;
  let unit = 0;
  while (value >= 999.95 && unit < units.length - 1) {
    value /= 1000;
    unit += 1;
  }
  return `${value.toFixed(1)} ${units[unit]}`;
}

/** A bucket row's object count: `empty`, `1 object`, `1,284 objects`. */
export function objectsLabel(n: number): string {
  if (n === 0) return t("services.buckets.empty");
  return t("services.counts.objects", { count: COUNT.format(n) }, n);
}

/** The Buckets card's footer: `6 buckets · 5,535 objects · 4.0 GB`. */
export function bucketsFooter(count: number, objects: number, bytes: number): string {
  return [
    t("services.counts.buckets", { count }, count),
    t("services.counts.objects", { count: COUNT.format(objects) }, objects),
    formatBytes(bytes),
  ].join(" · ");
}

/** The masked stand-in for a secret the GUI hasn't fetched. */
export const SECRET_MASK = "•".repeat(16);

/** The Laravel `.env` block for S3 storage. A null secret is masked; a blank
 *  bucket becomes the `your_bucket` placeholder. */
export function s3Env(endpoint: string, accessKey: string, secret: string | null, bucket: string): EnvLine[] {
  return lines(
    [
      "FILESYSTEM_DISK=s3",
      `AWS_ACCESS_KEY_ID=${accessKey}`,
      `AWS_SECRET_ACCESS_KEY=${secret ?? SECRET_MASK}`,
      "AWS_DEFAULT_REGION=us-east-1",
      `AWS_BUCKET=${bucket.trim() || "your_bucket"}`,
      `AWS_ENDPOINT=${endpoint}`,
      "AWS_USE_PATH_STYLE_ENDPOINT=true",
    ],
    ["AWS_BUCKET"],
  );
}

/** The Uninstall confirm's purge checkbox label for S3. */
export function s3PurgeLabel(): string {
  return t("services.uninstall.s3PurgeLabel");
}

/** The Uninstall confirm's body for S3; `purge` deletes the buckets and keys. */
export function s3UninstallCopy(bucketCount: number | null, purge: boolean): string {
  if (purge) {
    if (bucketCount === null) return t("services.uninstall.s3PurgeAll");
    return t("services.uninstall.s3PurgeBuckets", { count: bucketCount }, bucketCount);
  }
  if (bucketCount === null) return t("services.uninstall.s3KeepAll");
  return t("services.uninstall.s3KeepBuckets", { count: bucketCount }, bucketCount);
}
