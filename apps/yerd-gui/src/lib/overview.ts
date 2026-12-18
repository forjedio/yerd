import type {
  Contributor,
  GroupsState,
  MailStatus,
  NodeRelease,
  PhpVersion,
  ReleaseNoteItem,
  ReleaseNotesEntry,
  ReleaseNotesResponse,
  ServiceStatus,
  SiteEntry,
  SiteFramework,
  StatusReport,
  ToolStatus,
} from "@/ipc/types";
import { t } from "@/i18n";
import { comparePhpVersions } from "@/lib/phpVersion";
import { isInstalled, statusWord } from "@/lib/services";
import { asciiLower, memberGroup } from "@/lib/sites";
import { foundButUnusable, NODE_TOOL, updatedVersion } from "@/lib/tooling";
import { humaniseUptime, runStateDotClass } from "@/lib/utils";

/**
 * Pure derivations behind the Overview screen. Everything here reads the daemon's
 * `StatusReport` (and site list) and decides what to display; nothing fetches or
 * mutates, so the cards stay thin and the rules are table-tested.
 */

/** Ports below this need privilege (or the macOS forwarder) to bind. */
const PRIVILEGED_PORT_CEILING = 1024;

/** The headline state of the status card. */
export type StatusKind = "serving" | "not-serving" | "ready";

/** Tone of one inset health row. */
export type HealthTone = "ok" | "warn" | "bad";

/** One chip of the environment strip's health row. */
export interface HealthRow {
  key: string;
  tone: HealthTone;
  text: string;
  /** In-app destination that fixes the row's problem. */
  link?: { label: string; to: string };
}

/** The status card's big headline. `showTld` appends the mono `.{tld}`. */
export interface SiteHeadline {
  text: string;
  showTld: boolean;
}

/** Keys of the first-run checklist steps, in order. */
export type SetupStepKey = "trust" | "php" | "park";

/** One first-run checklist step and whether it is already done. */
export interface SetupStep {
  key: SetupStepKey;
  done: boolean;
}

/** Display names for the frameworks the daemon recognises (`other` has none). */
export const FRAMEWORK_LABELS: Partial<Record<SiteFramework, string>> = {
  laravel: "Laravel",
  laravel_rust: "Laravel Rust",
  laravel_go: "Laravel Go",
  wordpress: "WordPress",
  symfony: "Symfony",
  statamic: "Statamic",
  craft: "Craft",
  drupal: "Drupal",
};

/**
 * Whether 80/443 are effectively served. Fails only when a privileged port fell
 * back to its rootless alternative and no port redirect carries it.
 */
export function portsReady(report: StatusReport): boolean {
  const fellPrivileged =
    (report.http.requested < PRIVILEGED_PORT_CEILING && report.http.fell_back) ||
    (report.https.requested < PRIVILEGED_PORT_CEILING && report.https.fell_back);
  return !fellPrivileged || report.port_redirect === true;
}

/** The status card's state: degraded when the web ports are unbound, else by site count. */
export function statusKind(report: StatusReport, siteCount: number): StatusKind {
  if (report.web_unbound) return "not-serving";
  return siteCount === 0 ? "ready" : "serving";
}

/** The headline for a status kind and site count. */
export function siteHeadline(kind: StatusKind, siteCount: number): SiteHeadline {
  if (kind === "ready") return { text: t("overview.status.noSites"), showTld: false };
  if (kind === "not-serving") {
    return { text: t("overview.status.noneServing", { count: siteCount }, siteCount), showTld: true };
  }
  return { text: t("overview.status.siteCount", { count: siteCount }, siteCount), showTld: true };
}

/** The mono meta line under the headline, as segments the template joins with ` · `. */
export function metaSegments(report: StatusReport): string[] {
  const out = [
    `yerdd ${report.daemon_version || t("overview.meta.unknownVersion")}`,
    t("overview.meta.uptime", { uptime: humaniseUptime(report.uptime_secs) }),
    `pid ${report.daemon_pid}`,
  ];
  const { rows, running } = serviceSummary(report.services ?? []);
  if (rows.length > 0) {
    out.push(t("overview.meta.servicesRunning", { running, count: rows.length }, rows.length));
  }
  if (report.php.length === 0) out.push(t("overview.meta.noPhp"));
  return out;
}

function doctorFix(): { label: string; to: string } {
  return { label: t("overview.health.fix"), to: "/doctor" };
}

/**
 * The environment strip's health chips. Each healthy CA or resolver check is
 * its own `ok` chip; each failing or unknown check gets a `warn` chip linking
 * to Doctor. A web-port or DNS-port bind failure is a `bad` chip linking to
 * Settings (an installed resolver is no comfort while the DNS port is unbound,
 * so its `ok` chip goes then); a privileged-port fallback without a redirect is
 * a `warn` chip linking to Doctor. Healthy ports add nothing.
 */
export function healthRows(report: StatusReport): HealthRow[] {
  const tld = report.tld;
  const healthy: HealthRow[] = [];
  const problems: HealthRow[] = [];

  const ca = report.ca.trusted_system;
  if (ca === true) healthy.push({ key: "trust", tone: "ok", text: t("overview.health.caTrusted") });
  else {
    problems.push({
      key: "trust",
      tone: "warn",
      text: ca === false ? t("overview.health.caUntrusted") : t("overview.health.caUnknown"),
      link: doctorFix(),
    });
  }

  const resolver = report.resolver_installed;
  const dnsUnbound = report.dns_unbound;
  if (dnsUnbound != null) {
    problems.push({
      key: "dns",
      tone: "bad",
      text: t("overview.health.dnsUnbound", { port: dnsUnbound, tld }),
      link: { label: t("overview.health.changePort"), to: "/general" },
    });
  } else if (resolver === true) {
    healthy.push({ key: "resolver", tone: "ok", text: t("overview.health.resolverInstalled", { tld }) });
  }
  if (resolver !== true) {
    problems.push({
      key: "resolver",
      tone: "warn",
      text:
        resolver === false
          ? t("overview.health.resolverMissing", { tld })
          : t("overview.health.resolverUnknown", { tld }),
      link: doctorFix(),
    });
  }

  if (report.web_unbound) {
    problems.push({
      key: "ports",
      tone: "bad",
      text: t("overview.health.webUnbound", {
        http: report.web_unbound.http,
        https: report.web_unbound.https,
      }),
      link: { label: t("overview.health.changePorts"), to: "/general" },
    });
  } else if (!portsReady(report)) {
    const ports = { http: report.http.bound, https: report.https.bound };
    problems.push({
      key: "ports",
      tone: "warn",
      text:
        report.foreign_web_listener === true
          ? t("overview.health.portsBusy", ports)
          : t("overview.health.portsNotForwarded", ports),
      link: doctorFix(),
    });
  }

  return [...healthy, ...problems];
}

/** One group block of the Pinned view: its starred sites out of all its sites. */
export interface PinnedGroup {
  name: string;
  starred: SiteEntry[];
  total: number;
}

/** The Pinned view: group blocks with at least one star, then ungrouped stars. */
export interface PinnedView {
  groups: PinnedGroup[];
  ungrouped: SiteEntry[];
}

function byName(a: SiteEntry, b: SiteEntry): number {
  return a.name.localeCompare(b.name);
}

/**
 * The starred sites under their groups, in the groups' stored order. Membership
 * matches a known group ASCII-case-insensitively, like the Sites list; a
 * membership naming a missing group counts as ungrouped. Groups without a
 * starred site are left out.
 */
export function pinnedView(sites: readonly SiteEntry[], groups: GroupsState): PinnedView {
  const known = new Set(groups.order.map(asciiLower));
  const groupOf = (s: SiteEntry): string | null => {
    const g = memberGroup(groups, s.name);
    return g && known.has(asciiLower(g)) ? asciiLower(g) : null;
  };
  const sorted = [...sites].sort(byName);
  const blocks = groups.order.map((name) => {
    const members = sorted.filter((s) => groupOf(s) === asciiLower(name));
    return { name, starred: members.filter((s) => s.favourite === true), total: members.length };
  });
  return {
    groups: blocks.filter((g) => g.starred.length > 0),
    ungrouped: sorted.filter((s) => s.favourite === true && groupOf(s) === null),
  };
}

/** How many sites the Recently added view lists. */
export const RECENT_LIMIT = 7;

/** The most recently added sites, newest first (ties by name); undated sites are left out. */
export function recentlyAdded(sites: readonly SiteEntry[], limit = RECENT_LIMIT): SiteEntry[] {
  return sites
    .filter((s) => s.added_at !== undefined)
    .sort((a, b) => (b.added_at ?? 0) - (a.added_at ?? 0) || byName(a, b))
    .slice(0, limit);
}

/** The Services card's installed rows and how many of them are running. */
export function serviceSummary(services: readonly ServiceStatus[]): {
  rows: ServiceStatus[];
  running: number;
} {
  const rows = services.filter(isInstalled);
  return { rows, running: rows.filter((s) => s.state === "running").length };
}

/** One row of the Runtimes & services card's RUNTIMES group. */
export interface RuntimeRow {
  key: string;
  name: string;
  version: string;
  state: string;
  tone: "normal" | "warn";
  /** Tailwind class for the status dot. */
  dot: string;
  /** In-app route the row's chevron opens. */
  to: string;
  /** The PHP version a PHP row restarts and selects; absent on tool rows. */
  php?: PhpVersion;
  restartable: boolean;
}

/** Tool rows have no process, so their dot is the neutral brand colour. */
const TOOL_DOT = "bg-brand";

const BUN_TOOL = "bun";
const GO_TOOL = "go";
const RUSTUP_TOOL = "rustup";

const STATE_JOIN = " · ";

/**
 * One row per installed PHP version, newest first. The state names the global
 * default, how many sites use the version (only once the site list has loaded,
 * so `null` never reads as "no sites"), a failed pool and an available update,
 * which turns the row amber. Restart applies to a running or failed pool.
 */
export function phpRows(report: StatusReport, sites: readonly SiteEntry[] | null): RuntimeRow[] {
  return [...report.php]
    .sort((a, b) => comparePhpVersions(b.version, a.version))
    .map((p) => {
      const parts: string[] = [];
      if (p.version === report.default_php) parts.push(t("overview.runtimes.default"));
      if (sites) {
        const count = sites.filter((s) => s.php === p.version).length;
        parts.push(t("overview.runtimes.sites", { count }, count));
      }
      if (p.state === "failed") parts.push(statusWord(p.state));
      if (p.update_available) parts.push(t("overview.runtimes.update"));
      return {
        key: `php:${p.version}`,
        name: `PHP ${p.version}`,
        version: p.installed_patch ?? "",
        state: parts.join(STATE_JOIN),
        tone: p.update_available ? "warn" : "normal",
        dot: runStateDotClass(p.state),
        to: "/php",
        php: p.version,
        restartable: p.state === "running" || p.state === "failed",
      };
    });
}

function toolRow(key: string, name: string, version: string, state: string, to: string): RuntimeRow {
  return { key, name, version, state, tone: "normal", dot: TOOL_DOT, to, restartable: false };
}

function nodeRow(nodeTool: ToolStatus | undefined, node: readonly NodeRelease[] | null): RuntimeRow | null {
  const current = node?.find((r) => r.default) ?? node?.[0];
  if (node && current) {
    const parts: string[] = [];
    if (current.default) parts.push(t("overview.runtimes.default"));
    if (node.length > 1) parts.push(t("overview.runtimes.more", { count: node.length - 1 }));
    return toolRow(NODE_TOOL, "Node", current.version, parts.join(STATE_JOIN), "/node");
  }
  if (nodeTool?.external) return toolRow(NODE_TOOL, "Node", "", t("overview.runtimes.external"), "/node");
  return null;
}

function pathToolRow(tool: ToolStatus | undefined, name: string): RuntimeRow | null {
  if (!tool || foundButUnusable(tool) || !(tool.installed || tool.external)) return null;
  return tool.installed
    ? toolRow(tool.id, name, tool.version ?? "", t("overview.runtimes.managed"), "/tooling")
    : toolRow(tool.id, name, tool.external_version ?? "", t("overview.runtimes.external"), "/tooling");
}

function rustRow(tool: ToolStatus | undefined): RuntimeRow | null {
  if (!tool?.installed) return null;
  return toolRow(RUSTUP_TOOL, "Rust", updatedVersion(tool) ?? "", t("overview.runtimes.rustup"), "/tooling");
}

/**
 * The language runtimes in use, in the order Node, Bun, Go, Rust: each only
 * when Yerd manages it or a usable copy is on the user's PATH. A `null` cache
 * (not loaded yet, or the fetch failed) yields no rows from it.
 */
export function toolRows(tools: readonly ToolStatus[] | null, node: readonly NodeRelease[] | null): RuntimeRow[] {
  const byId = (id: string): ToolStatus | undefined => tools?.find((tool) => tool.id === id);
  return [
    nodeRow(byId(NODE_TOOL), node),
    pathToolRow(byId(BUN_TOOL), "Bun"),
    pathToolRow(byId(GO_TOOL), "Go"),
    rustRow(byId(RUSTUP_TOOL)),
  ].filter((row): row is RuntimeRow => row !== null);
}

/** The Runtimes & services card's Mail capture row. */
export interface MailRow {
  version: string;
  state: string;
  dot: string;
  listening: boolean;
}

/** The Mail capture row while capture is on: its port and unread count, or "port busy". */
export function mailRow(mail: MailStatus | undefined): MailRow | null {
  if (!mail?.enabled) return null;
  if (!mail.listening) {
    return { version: "SMTP", state: t("overview.runtimes.portBusy"), dot: runStateDotClass("failed"), listening: false };
  }
  const unread = mail.unread ?? 0;
  const state =
    unread > 0 ? `:${mail.port}${STATE_JOIN}${t("overview.runtimes.unread", { count: unread })}` : `:${mail.port}`;
  return { version: "SMTP", state, dot: runStateDotClass("running"), listening: true };
}

/**
 * The card header's counts over rows with a process. An idle PHP pool counts
 * in neither (FPM starts on demand), a failed one counts as stopped; language
 * runtimes are not counted.
 */
export function panelSummary(report: StatusReport): { running: number; stopped: number } {
  const services = serviceSummary(report.services ?? []);
  const mail = report.mail?.enabled ? report.mail : null;
  const phpRunning = report.php.filter((p) => p.state === "running").length;
  const phpFailed = report.php.filter((p) => p.state === "failed").length;
  return {
    running: phpRunning + services.running + (mail?.listening ? 1 : 0),
    stopped: phpFailed + (services.rows.length - services.running) + (mail && !mail.listening ? 1 : 0),
  };
}

/** The contributor tiles to show and how many others the "+N more" tile counts. */
export function contributorTiles(
  list: readonly Contributor[],
  total: number,
  shown: number,
): { shown: Contributor[]; more: number } {
  const tiles = list.slice(0, shown);
  return { shown: tiles, more: Math.max(0, total - tiles.length) };
}

/** The What's new summary line: a lead item and the faint "and N more" tail. */
export interface ReleaseSummary {
  lead: string;
  more: string | null;
}

/** The first feature and how many more, else the first fix, else the entry's summary. */
export function releaseSummary(entry: ReleaseNotesEntry): ReleaseSummary {
  const pick = (items: readonly ReleaseNoteItem[], more: (count: number) => string): ReleaseSummary => ({
    lead: items[0]?.title ?? "",
    more: items.length > 1 ? more(items.length - 1) : null,
  });
  if (entry.features.length > 0) {
    return pick(entry.features, (count) => t("overview.releases.moreFeatures", { count }, count));
  }
  if (entry.fixes.length > 0) {
    return pick(entry.fixes, (count) => t("overview.releases.moreFixes", { count }, count));
  }
  return { lead: entry.summary, more: null };
}

/** The expanded release's mono footer segments: items, features, fixes and distinct authors. */
export function releaseStats(entry: ReleaseNotesEntry): string[] {
  const all = [...entry.features, ...entry.fixes, ...entry.others];
  const authors = new Set(all.map((i) => i.author).filter((a): a is string => !!a));
  return [
    t("overview.releases.pullRequests", { count: all.length }, all.length),
    t("overview.releases.features", { count: entry.features.length }, entry.features.length),
    t("overview.releases.fixes", { count: entry.fixes.length }, entry.fixes.length),
    t("overview.releases.contributors", { count: authors.size }, authors.size),
  ];
}

/** How many features the expanded NEW column lists. */
export const FEATURES_SHOWN = 6;

/** How many fixes the expanded FIXED column lists. */
export const FIXES_SHOWN = 4;

/** The first `cap` items and how many are left over. */
export function cappedList<T>(items: readonly T[], cap: number): { shown: T[]; more: number } {
  return { shown: items.slice(0, cap), more: Math.max(0, items.length - cap) };
}

/** Every release the notes hold, the running one first. */
export function releaseList(notes: Pick<ReleaseNotesResponse, "current" | "earlier">): ReleaseNotesEntry[] {
  return notes.current ? [notes.current, ...notes.earlier] : [...notes.earlier];
}

/** The first-run checklist, given the report and the number of parked roots.
 *  Parking is done once a folder is parked or any site is linked. */
export function setupSteps(report: StatusReport, parkedRoots: number): SetupStep[] {
  return [
    { key: "trust", done: report.ca.trusted_system === true },
    { key: "php", done: report.php.length > 0 },
    {
      key: "park",
      done: parkedRoots > 0 || report.sites.parked > 0 || report.sites.linked > 0,
    },
  ];
}

/**
 * Whether the checklist still belongs on Overview: until PHP is installed and
 * a folder is parked (or a site linked). It stays through the steps between,
 * so installing PHP doesn't hide the park step. Trust alone doesn't keep it up:
 * the health well already flags an untrusted CA with its own Fix link.
 */
export function setupPending(steps: readonly SetupStep[]): boolean {
  return steps.some((s) => s.key !== "trust" && !s.done);
}

/** The first step still to do, or `null` when every step is done. */
export function nextStep(steps: readonly SetupStep[]): SetupStepKey | null {
  return steps.find((s) => !s.done)?.key ?? null;
}

/** An RFC 3339 timestamp as `15 Aug 2026` (UTC), or `""` when unparseable. */
export function formatReleaseDate(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return "";
  return date.toLocaleDateString("en-GB", {
    day: "numeric",
    month: "short",
    year: "numeric",
    timeZone: "UTC",
  });
}
