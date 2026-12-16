import { t } from "@/i18n";
import type { SiteEntry, StatusReport } from "@/ipc/types";
import { healthRows, type HealthTone } from "@/lib/overview";
import { matchesSiteFilter } from "@/lib/siteFilter";

/**
 * Pure derivations behind the tray quick panel: the grouped site jump list, the
 * Recent list kept in `localStorage` under `yerd.trayPanel.recent` (a JSON array
 * of site names, newest first; a view convenience the daemon keeps none of, so a
 * missing or malformed entry reads as empty) and the one-line health strip.
 */

/** How many recently opened sites the panel remembers. */
export const RECENT_LIMIT = 5;

const RECENT_KEY = "yerd.trayPanel.recent";

/** Put `name` at the front of `list`, dropping an earlier copy and trimming to the limit. */
export function withRecent(list: readonly string[], name: string): string[] {
  return [name, ...list.filter((n) => n !== name)].slice(0, RECENT_LIMIT);
}

/** The stored Recent site names, newest first. */
export function loadRecent(): string[] {
  try {
    const raw = localStorage.getItem(RECENT_KEY);
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter((v): v is string => typeof v === "string").slice(0, RECENT_LIMIT);
  } catch {
    return [];
  }
}

/**
 * Record `name` at the front of the caller's current `list` and save it;
 * returns the new list. Saving is best-effort: if storage refuses it, the
 * returned list still applies for this session, so the caller keeps passing it
 * back in.
 */
export function rememberRecent(list: readonly string[], name: string): string[] {
  const next = withRecent(list, name);
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(next));
  } catch {
    return next;
  }
  return next;
}

/** One section of the jump list. */
export interface JumpGroup {
  key: "favourites" | "recent" | "sites";
  sites: SiteEntry[];
}

function byName(a: SiteEntry, b: SiteEntry): number {
  return a.name.localeCompare(b.name);
}

/**
 * The jump list for `query`: Favourites (by name), then Recent (in `recent`
 * order, favourites and unknown names skipped), then every other site (by name).
 * Filtering uses the Sites list's `matchesSiteFilter`; empty groups are dropped.
 */
export function buildJumpList(
  sites: readonly SiteEntry[],
  recent: readonly string[],
  query: string,
  tld: string,
  home?: string | null,
): JumpGroup[] {
  const matching = sites.filter((s) => matchesSiteFilter(s, tld, query, home));
  const favourites = matching.filter((s) => s.favourite === true).sort(byName);
  const others = matching.filter((s) => s.favourite !== true);
  const recentSites = recent
    .map((name) => others.find((s) => s.name === name))
    .filter((s): s is SiteEntry => s !== undefined);
  const rest = others.filter((s) => !recentSites.includes(s)).sort(byName);
  const groups: JumpGroup[] = [
    { key: "favourites", sites: favourites },
    { key: "recent", sites: recentSites },
    { key: "sites", sites: rest },
  ];
  return groups.filter((g) => g.sites.length > 0);
}

/** The groups' sites in display order, for keyboard selection. */
export function flatJumpList(groups: readonly JumpGroup[]): SiteEntry[] {
  return groups.flatMap((g) => g.sites);
}

/** The health strip: a tone, one line of text and the page it opens. */
export interface HealthStrip {
  tone: HealthTone | "down";
  text: string;
  to: string;
}

/**
 * Reduce the Overview's `healthRows` to one line: the daemon-down state when
 * there is no report, else the most severe problem (`bad` before `warn`, the
 * first in `healthRows` order on a tie), linking where its row links or else
 * Doctor, else all good.
 */
export function healthStrip(report: StatusReport | null): HealthStrip {
  if (report === null) {
    return { tone: "down", text: t("trayPanel.health.daemonDown"), to: "/overview" };
  }
  const rows = healthRows(report);
  const problem = rows.find((row) => row.tone === "bad") ?? rows.find((row) => row.tone === "warn");
  if (problem) {
    return { tone: problem.tone, text: problem.text, to: problem.link?.to ?? "/doctor" };
  }
  return { tone: "ok", text: t("trayPanel.health.allGood"), to: "/overview" };
}
