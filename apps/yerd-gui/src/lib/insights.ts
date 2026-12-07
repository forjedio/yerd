/**
 * Pure derivations for the Insights screen: number formatting, the KPI tiles,
 * the latency chart geometry, the time breakdown bar, the issue filters and the
 * request timeline. The daemon owns the statistics; this only shapes them for
 * display. No I/O.
 */
import type {
  DumpCategory,
  DumpEvent,
  InsightsEvent,
  InsightsIssue,
  InsightsIssueKind,
  InsightsOverview,
  InsightsPoint,
  InsightsQuery,
  InsightsRange,
  InsightsRequestDetail,
  InsightsRequestIssue,
  InsightsRequestSummary,
  InsightsRoute,
  InsightsThresholds,
  InsightsTimePart,
  SiteEntry,
} from "@/ipc/types";
import { basename, CATEGORY_LABEL, formatClock, projectRelative, rowBody, statusTone } from "@/lib/dumps";
import { t } from "@/i18n";
import type { ChipTone } from "@/lib/utils";

/** The range picker's options, in order. */
export const RANGE_OPTIONS: readonly { value: InsightsRange; label: string }[] = [
  { value: "5m", label: "5m" },
  { value: "1h", label: "1h" },
  { value: "24h", label: "24h" },
];

/** Whether `v` is a range the daemon accepts. */
export function isRange(v: unknown): v is InsightsRange {
  return v === "5m" || v === "1h" || v === "24h";
}

/** The previous window a range's delta compares against, e.g. "previous hour". */
export function rangeLabel(range: InsightsRange): string {
  switch (range) {
    case "5m":
      return t("insights.range.previous5m");
    case "1h":
      return t("insights.range.previous1h");
    default:
      return t("insights.range.previous24h");
  }
}

/** A number with thousands separators. */
export function formatCount(n: number): string {
  return Math.round(n).toLocaleString("en-US");
}

/** A millisecond figure split into value and unit: `68 ms`, `1.24 s`, `0.4 ms`. */
export function splitMs(ms: number | null | undefined): { value: string; unit: string } {
  if (ms == null || !Number.isFinite(ms)) return { value: "-", unit: "" };
  if (ms >= 1000) return { value: (ms / 1000).toFixed(2), unit: "s" };
  if (ms < 10 && ms > 0 && !Number.isInteger(ms)) return { value: ms.toFixed(1), unit: "ms" };
  return { value: String(Math.round(ms)), unit: "ms" };
}

/** A millisecond figure as one string, e.g. `68 ms`. */
export function formatMs(ms: number | null | undefined): string {
  const { value, unit } = splitMs(ms);
  return unit ? `${value} ${unit}` : value;
}

/** A byte count, e.g. `48.2 KB`. */
export function formatBytes(n: number): string {
  if (!Number.isFinite(n) || n < 1024) return `${Math.max(0, Math.round(n || 0))} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}

/** Wall-clock `HH:MM` of an epoch-ms instant. */
export function formatHourMinute(ms: number): string {
  const d = new Date(ms);
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
}

const REASONS: Record<number, string> = {
  200: "OK",
  201: "Created",
  204: "No Content",
  301: "Moved Permanently",
  302: "Found",
  304: "Not Modified",
  400: "Bad Request",
  401: "Unauthorized",
  403: "Forbidden",
  404: "Not Found",
  405: "Method Not Allowed",
  419: "Page Expired",
  422: "Unprocessable Content",
  429: "Too Many Requests",
  500: "Internal Server Error",
  502: "Bad Gateway",
  503: "Service Unavailable",
  504: "Gateway Timeout",
};

/** A status with its reason phrase when known, e.g. `200 OK`. */
export function statusText(status: number): string {
  const reason = REASONS[status];
  return reason ? `${status} ${reason}` : String(status);
}

/** The tone of a request's duration: amber past 250 ms, red past a second. */
export function durationTone(ms: number): ChipTone {
  if (ms >= 1000) return "danger";
  if (ms >= 250) return "warning";
  return "neutral";
}

/** The tone of an HTTP method tag. */
export function methodTone(method: string): ChipTone {
  switch (method.toUpperCase()) {
    case "GET":
    case "HEAD":
      return "success";
    case "DELETE":
      return "danger";
    case "PUT":
    case "PATCH":
      return "warning";
    default:
      return "brand";
  }
}

export { formatClock, statusTone };

/** One KPI tile. */
export interface KpiTile {
  key: string;
  label: string;
  value: string;
  unit: string;
  /** Tints the value (failed % above zero). */
  valueTone: ChipTone;
  sub: string;
  subTone: ChipTone;
  /** A leading arrow on the sub-line. */
  trend: "up" | "down" | null;
}

/**
 * The five KPI tiles: warm p50 with its change against the previous window,
 * warm p95 with the range's spike, requests with rate and static skips, failed
 * share with the 5xx/4xx split, and the average queries per request with the
 * worst request. `maxQueries` is the "too many queries" threshold, which tints
 * the worst-request line.
 */
export function kpiTiles(o: InsightsOverview, maxQueries = 50): KpiTile[] {
  const k = o.kpis;
  const p50 = splitMs(k.p50_ms);
  const p95 = splitMs(k.p95_ms);
  const delta = k.p50_delta_ms;
  const deltaShown = delta != null && Math.round(Math.abs(delta)) > 0;
  const spike =
    k.p95_spike_ms != null && k.p95_spike_at_ms != null && k.p95_ms != null && k.p95_spike_ms > k.p95_ms;
  const avg = k.queries_avg;
  return [
    {
      key: "p50",
      label: t("insights.kpi.p50"),
      value: p50.value,
      unit: p50.unit,
      valueTone: "neutral",
      sub: deltaShown
        ? t("insights.kpi.p50Delta", { delta: formatMs(Math.abs(delta)), range: rangeLabel(o.range) })
        : t("insights.kpi.p50Sub"),
      subTone: deltaShown ? (delta < 0 ? "success" : "danger") : "neutral",
      trend: deltaShown ? (delta < 0 ? "down" : "up") : null,
    },
    {
      key: "p95",
      label: t("insights.kpi.p95"),
      value: p95.value,
      unit: p95.unit,
      valueTone: "neutral",
      sub: spike
        ? t("insights.kpi.p95Spike", {
            ms: formatMs(k.p95_spike_ms),
            time: formatHourMinute(k.p95_spike_at_ms ?? 0),
          })
        : t("insights.kpi.p95Sub"),
      subTone: spike ? "warning" : "neutral",
      trend: spike ? "up" : null,
    },
    {
      key: "requests",
      label: t("insights.kpi.requests"),
      value: formatCount(k.requests),
      unit: "",
      valueTone: "neutral",
      sub: t("insights.kpi.requestsSub", {
        rate: formatRate(k.per_minute),
        skipped: formatCount(k.static_skipped),
      }),
      subTone: "neutral",
      trend: null,
    },
    {
      key: "failed",
      label: t("insights.kpi.failed"),
      value: k.requests ? k.failed_pct.toFixed(1) : "-",
      unit: k.requests ? "%" : "",
      valueTone: k.failed_pct > 0 ? "danger" : "neutral",
      sub: `${formatCount(k.s5xx)} × 5xx · ${formatCount(k.s4xx)} × 4xx`,
      subTone: "neutral",
      trend: null,
    },
    {
      key: "queries",
      label: t("insights.kpi.queries"),
      value: avg == null ? "-" : formatAvg(avg),
      unit: avg == null ? "" : t("insights.kpi.avg"),
      valueTone: "neutral",
      sub:
        k.queries_max > 0
          ? k.queries_max_route
            ? t("insights.kpi.queriesMaxOn", { max: formatCount(k.queries_max), route: k.queries_max_route })
            : t("insights.kpi.queriesMax", { max: formatCount(k.queries_max) })
          : avg == null
            ? t("insights.kpi.needsExtension")
            : t("insights.kpi.noQueries"),
      subTone: k.queries_max > maxQueries ? "warning" : "neutral",
      trend: null,
    },
  ];
}

function formatRate(perMinute: number): string {
  if (!Number.isFinite(perMinute) || perMinute <= 0) return "0";
  if (perMinute < 1) return "<1";
  return perMinute < 10 ? perMinute.toFixed(1).replace(/\.0$/, "") : formatCount(perMinute);
}

function formatAvg(avg: number): string {
  return avg < 10 ? avg.toFixed(1).replace(/\.0$/, "") : formatCount(avg);
}

/** The line under the KPI tiles: cold starts set aside and recording losses. */
export function statusLine(o: InsightsOverview): { cold: string | null; dropped: string; lossy: boolean } {
  const cold = o.cold > 0 ? t("insights.statusLine.cold", { count: o.cold }, o.cold) : null;
  const lossy = o.dropped_requests > 0 || o.dropped_frames > 0;
  const dropped = lossy
    ? t("insights.statusLine.dropped", {
        requests: t("insights.count.requests", { count: o.dropped_requests }, o.dropped_requests),
        frames: t("insights.count.frames", { count: o.dropped_frames }, o.dropped_frames),
      })
    : t("insights.statusLine.none");
  return { cold, dropped, lossy };
}

/** Whether to show the "timing only" hint: requests arrived, none carried
 *  extension data, and the site's PHP version can load the extension. */
export function timingOnly(o: InsightsOverview): boolean {
  return !o.ext_seen && o.ext_available && o.kpis.requests > 0;
}

/** A computed SVG for the latency chart. */
export interface ChartGeometry {
  width: number;
  height: number;
  /** The p50 line, possibly several `M` runs where warm data is missing. */
  p50: string;
  /** The filled area under the p95 line. */
  p95: string;
  /** Dashed p50 segments bridging minutes with no warm requests. */
  p50Gaps: string;
  /** Muted areas under the p95 line across the same gaps. */
  p95Gaps: string;
  /** p50 points with no neighbours, which a line can't show. */
  dots: { x: number; y: number }[];
  /** p95 values of points with no neighbours, which an area can't show. */
  p95Ticks: { x: number; y: number }[];
  errors: { x: number; y: number; count: number }[];
  /** The p95 spike marker: its position at the spike's p95 value, and hover text. */
  spike: { x: number; y: number; label: string } | null;
  /** Dashed gridline ys. */
  grid: number[];
  ticks: { x: number; label: string }[];
  yMax: number;
}

function niceCeil(v: number): number {
  if (v <= 0) return 10;
  const pow = 10 ** Math.floor(Math.log10(v));
  for (const step of [1, 2, 2.5, 5, 10]) {
    if (v <= step * pow) return step * pow;
  }
  return 10 * pow;
}

/**
 * The latency chart's paths in a `width` x `height` box: the p50 line, the area
 * under p95, a dot near the top for every point with errors, the spike marker,
 * three gridlines and five time ticks. Points without warm data break the line
 * and the area rather than dropping to zero; the gaps between runs are bridged
 * by a dashed line and a muted area, and a lone point gets a p50 dot and a p95
 * tick instead of a zero-width area.
 */
export function chartGeometry(
  series: readonly InsightsPoint[],
  width: number,
  height: number,
  spikeAtMs?: number,
): ChartGeometry {
  const pts = [...series].sort((a, b) => a.t_ms - b.t_ms);
  const first = pts[0]?.t_ms ?? 0;
  const last = pts[pts.length - 1]?.t_ms ?? 0;
  const span = last - first;
  const top = Math.max(0, ...pts.map((p) => p.p95_ms ?? p.p50_ms ?? 0));
  const yMax = niceCeil(top * 1.15);
  const plotTop = height * 0.18;
  const x = (ms: number): number => (span > 0 ? ((ms - first) / span) * width : width / 2);
  const y = (v: number): number => height - (Math.min(v, yMax) / yMax) * (height - plotTop);
  const r = (n: number): number => Math.round(n * 10) / 10;

  const runs = (pick: (p: InsightsPoint) => number | undefined): InsightsPoint[][] => {
    const out: InsightsPoint[][] = [];
    let cur: InsightsPoint[] = [];
    for (const p of pts) {
      if (pick(p) == null) {
        if (cur.length) out.push(cur);
        cur = [];
      } else cur.push(p);
    }
    if (cur.length) out.push(cur);
    return out;
  };

  const p50Runs = runs((p) => p.p50_ms);
  const p95Runs = runs((p) => p.p95_ms);
  const at50 = (p: InsightsPoint): string => `${r(x(p.t_ms))},${r(y(p.p50_ms ?? 0))}`;
  const at95 = (p: InsightsPoint): string => `${r(x(p.t_ms))},${r(y(p.p95_ms ?? 0))}`;
  const bridges = (rs: InsightsPoint[][]): [InsightsPoint, InsightsPoint][] =>
    rs.slice(1).flatMap((run, i) => {
      const prev = rs[i] ?? [];
      const from = prev[prev.length - 1];
      const to = run[0];
      return from && to ? [[from, to] as [InsightsPoint, InsightsPoint]] : [];
    });

  const p50 = p50Runs.map((run) => run.map((p, i) => `${i ? "L" : "M"}${at50(p)}`).join("")).join("");
  const p50Gaps = bridges(p50Runs)
    .map(([a, b]) => `M${at50(a)}L${at50(b)}`)
    .join("");
  const p95Gaps = bridges(p95Runs)
    .map(([a, b]) => `M${at95(a)}L${at95(b)}L${r(x(b.t_ms))},${height}L${r(x(a.t_ms))},${height}Z`)
    .join("");
  const dots = p50Runs
    .filter((run) => run.length === 1)
    .flatMap((run) => run.map((p) => ({ x: r(x(p.t_ms)), y: r(y(p.p50_ms ?? 0)) })));
  const p95Ticks = p95Runs
    .filter((run) => run.length === 1)
    .flatMap((run) => run.map((p) => ({ x: r(x(p.t_ms)), y: r(y(p.p95_ms ?? 0)) })));
  const p95 = p95Runs
    .filter((run) => run.length > 1)
    .map((run) => {
      const line = run.map((p, i) => `${i ? "L" : "M"}${r(x(p.t_ms))},${r(y(p.p95_ms ?? 0))}`).join("");
      const end = run[run.length - 1]?.t_ms ?? 0;
      const start = run[0]?.t_ms ?? 0;
      return `${line}L${r(x(end))},${height}L${r(x(start))},${height}Z`;
    })
    .join("");

  const errors = pts
    .filter((p) => p.errors > 0)
    .map((p) => ({ x: r(x(p.t_ms)), y: r(plotTop / 2), count: p.errors }));

  const spikePoint = spikeAtMs == null ? undefined : pts.find((p) => p.t_ms === spikeAtMs && p.p95_ms != null);
  const spike = spikePoint
    ? {
        x: r(x(spikePoint.t_ms)),
        y: r(y(spikePoint.p95_ms ?? 0)),
        label: t("insights.chart.spike", {
          ms: formatMs(spikePoint.p95_ms ?? 0),
          time: formatHourMinute(spikePoint.t_ms),
        }),
      }
    : null;

  const grid = [0.25, 0.5, 0.75].map((f) => r(plotTop + (height - plotTop) * f));
  const ticks = pts.length
    ? [0, 0.25, 0.5, 0.75, 1].map((f) => ({ x: r(f * width), label: formatHourMinute(first + span * f) }))
    : [];

  return { width, height, p50, p95, p50Gaps, p95Gaps, dots, p95Ticks, errors, spike, grid, ticks, yMax };
}

/** A sortable table column and its direction. */
export interface ColumnSort<K extends string> {
  key: K;
  dir: "asc" | "desc";
}

/** The accessible name of a sort button: its column and, when active, the direction. */
export function sortButtonLabel<K extends string>(sort: ColumnSort<K>, key: K, label: string): string {
  if (sort.key !== key) return t("insights.sort.by", { column: label.toLowerCase() });
  return sort.dir === "asc" ? t("insights.sort.ascending", { column: label }) : t("insights.sort.descending", { column: label });
}

/** The sort after clicking `key`'s header: the same column flips, a new one starts at `first`. */
export function nextSort<K extends string>(
  current: ColumnSort<K>,
  key: K,
  first: ColumnSort<K>["dir"] = "desc",
): ColumnSort<K> {
  if (current.key !== key) return { key, dir: first };
  return { key, dir: current.dir === "desc" ? "asc" : "desc" };
}

/** A sorted copy of `rows` by a column; strings compare by locale, ties keep their original order. */
export function sortRows<T, K extends string>(
  rows: readonly T[],
  columns: Record<K, (row: T) => number | string>,
  sort: ColumnSort<K>,
): T[] {
  const value = columns[sort.key];
  const sign = sort.dir === "desc" ? -1 : 1;
  return rows
    .map((row, i) => ({ row, i, v: value(row) }))
    .sort((a, b) => {
      const cmp =
        typeof a.v === "string" && typeof b.v === "string" ? a.v.localeCompare(b.v) : Number(a.v) - Number(b.v);
      return cmp === 0 ? a.i - b.i : cmp * sign;
    })
    .map((e) => e.row);
}

/** The Routes table's sortable columns. */
export type RouteSortKey = "route" | "method" | "requests" | "latency" | "queries" | "share";

/** How many routes and queries the overview carries at most: `TOP_ROWS` in
 *  crates/yerd-insights/src/pure/rollup.rs, picked by total time. */
export const INSIGHTS_TOP_ROWS = 50;

/** How each Routes column sorts. */
export const ROUTE_SORT: Record<RouteSortKey, (r: InsightsRoute) => number | string> = {
  route: (r) => r.label,
  method: (r) => r.method,
  requests: (r) => r.requests,
  latency: (r) => r.p50_ms ?? -1,
  queries: (r) => r.queries_per_request ?? -1,
  share: (r) => r.share,
};

/** The Queries table's sortable columns. */
export type QuerySortKey = "runs" | "total" | "mean";

/** How each Queries column sorts. */
export const QUERY_SORT: Record<QuerySortKey, (q: InsightsQuery) => number> = {
  runs: (q) => q.count,
  total: (q) => q.total_ms,
  mean: (q) => q.mean_ms,
};

/** The slowest-requests table's sortable columns. */
export type RequestSortKey = "status" | "time" | "queries";

/** How each slowest-requests column sorts. */
export const REQUEST_SORT: Record<RequestSortKey, (r: InsightsRequestSummary) => number> = {
  status: (r) => r.status,
  time: (r) => r.duration_ms,
  queries: (r) => r.queries,
};

/** The display name of a time breakdown part. */
export function partLabel(part: InsightsTimePart): string {
  switch (part) {
    case "app":
      return t("insights.part.app");
    case "db":
      return t("insights.part.db");
    case "http":
      return t("insights.part.http");
    case "wait":
      return t("insights.part.wait");
  }
}

/** The short name the drill-in's legend uses for a part. */
export function partShort(part: InsightsTimePart): string {
  switch (part) {
    case "app":
      return t("insights.partShort.app");
    case "db":
      return t("insights.part.db");
    case "http":
      return "HTTP";
    case "wait":
      return t("insights.partShort.wait");
  }
}

/** The fill class of each part's bar segment and legend swatch. */
export const PART_FILL: Record<InsightsTimePart, string> = {
  app: "bg-brand",
  db: "bg-warning",
  http: "bg-violet-400",
  wait: "bg-faint",
};

const PART_ORDER: readonly InsightsTimePart[] = ["app", "db", "http", "wait"];

/** One segment of the breakdown bar. */
export interface BarSegment {
  part: InsightsTimePart;
  label: string;
  short: string;
  fill: string;
  ms: number;
  /** Fraction of the bar, 0..1. */
  share: number;
}

/**
 * The breakdown bar's segments in app, db, http, wait order, dropping parts with
 * no time. A part's `share` is used as given, else derived from its share of the
 * summed milliseconds.
 */
export function breakdownBar(parts: readonly { part: InsightsTimePart; ms: number; share?: number }[]): BarSegment[] {
  const total = parts.reduce((s, p) => s + Math.max(0, p.ms), 0);
  return PART_ORDER.flatMap((part) => {
    const p = parts.find((x) => x.part === part);
    if (!p) return [];
    const share = p.share ?? (total > 0 ? Math.max(0, p.ms) / total : 0);
    if (share <= 0 && p.ms <= 0) return [];
    return [{ part, label: partLabel(part), short: partShort(part), fill: PART_FILL[part], ms: p.ms, share }];
  });
}

/** A request's own breakdown parts from its summary. */
export function requestParts(s: InsightsRequestSummary): { part: InsightsTimePart; ms: number }[] {
  const out: { part: InsightsTimePart; ms: number }[] = [];
  if (s.app_ms != null) out.push({ part: "app", ms: s.app_ms });
  if (s.db_ms != null) out.push({ part: "db", ms: s.db_ms });
  if (s.http_ms != null) out.push({ part: "http", ms: s.http_ms });
  if (s.wait_ms != null) out.push({ part: "wait", ms: s.wait_ms });
  return out;
}

/** The issue type's tag text. */
export function issueLabel(kind: InsightsIssueKind): string {
  switch (kind) {
    case "n_plus_one":
      return "N+1";
    case "duplicate":
      return t("insights.issueKind.duplicate");
    case "slow_query":
      return t("insights.issueKind.slowQuery");
    case "large_read":
      return t("insights.issueKind.largeRead");
    case "too_many_queries":
      return t("insights.issueKind.tooMany");
  }
}

/** The issue type's tag tone. */
export const ISSUE_TONE: Record<InsightsIssueKind, ChipTone> = {
  n_plus_one: "warning",
  duplicate: "brand",
  slow_query: "danger",
  large_read: "neutral",
  too_many_queries: "warning",
};

/** An issue filter chip key. */
export type IssueChipKey = "all" | InsightsIssueKind | "dismissed";

const ISSUE_CHIP_ORDER: readonly IssueChipKey[] = [
  "all",
  "n_plus_one",
  "duplicate",
  "slow_query",
  "large_read",
  "too_many_queries",
  "dismissed",
];

function issueChipLabel(key: IssueChipKey): string {
  switch (key) {
    case "all":
      return t("insights.issueChip.all");
    case "duplicate":
      return t("insights.issueChip.duplicates");
    case "slow_query":
      return t("insights.issueChip.slow");
    case "dismissed":
      return t("insights.issueChip.dismissed");
    default:
      return issueLabel(key);
  }
}

/** The issues a chip keeps: open ones of every kind (`all`), open ones of one
 *  kind, or the dismissed ones. */
export function issueFilter(issues: readonly InsightsIssue[], key: IssueChipKey): InsightsIssue[] {
  if (key === "dismissed") return issues.filter((i) => i.dismissed);
  const open = issues.filter((i) => !i.dismissed);
  return key === "all" ? open : open.filter((i) => i.kind === key);
}

/** The issue chips with their counts: All and Dismissed always, a kind only
 *  when it has open issues or is the active chip. */
export function issueChips(
  issues: readonly InsightsIssue[],
  active: IssueChipKey,
): { key: IssueChipKey; label: string; count: number }[] {
  return ISSUE_CHIP_ORDER.map((key) => ({ key, label: issueChipLabel(key), count: issueFilter(issues, key).length })).filter(
    (c) => c.key === "all" || c.key === "dismissed" || c.count > 0 || c.key === active,
  );
}

/** The site picker's rows: favourites first, then the rest, each by name. */
export function sitePickerGroups(sites: readonly SiteEntry[]): {
  favourites: SiteEntry[];
  others: SiteEntry[];
} {
  const sorted = [...sites].sort((a, b) => a.name.localeCompare(b.name));
  return {
    favourites: sorted.filter((s) => s.favourite === true),
    others: sorted.filter((s) => s.favourite !== true),
  };
}

/** A project-relative `file:line`, or "" without a file. */
export function callSite(file?: string, line?: number): string {
  if (!file) return "";
  const rel = projectRelative(file);
  return line ? `${rel}:${line}` : rel;
}

/** The issue row's headline: its SQL, or a count for "too many queries". */
export function issueTitle(i: InsightsIssue): string {
  if (i.kind === "too_many_queries")
    return t("insights.issue.queriesInOne", { count: formatCount(i.max_in_request) });
  return i.sql ?? i.hint;
}

/** The issue row's detail line: what happened, where, and the hint. */
export function issueDetail(i: InsightsIssue): string {
  const what = ((): string => {
    switch (i.kind) {
      case "n_plus_one":
        return t("insights.issue.timesInOne", { count: i.max_in_request });
      case "duplicate":
        return t("insights.issue.sameBindings", { count: i.max_in_request });
      case "slow_query":
        return t("insights.count.slowRuns", { count: i.occurrences }, i.occurrences);
      case "large_read":
        return t("insights.issue.readsWithoutLimit", { count: i.occurrences }, i.occurrences);
      default:
        return t("insights.count.requests", { count: i.affected_requests }, i.affected_requests);
    }
  })();
  const parts = [what, callSite(i.file, i.line), i.kind === "too_many_queries" ? "" : i.hint];
  return parts.filter(Boolean).join(" · ");
}

/** The issue row's cost: per-request added time, or a slow query's mean. */
export function issueImpact(i: InsightsIssue): string {
  const per = i.affected_requests > 0 ? i.impact_ms / i.affected_requests : i.impact_ms;
  if (i.kind === "slow_query") {
    const mean = i.occurrences > 0 ? i.impact_ms / i.occurrences : i.impact_ms;
    return formatMs(mean);
  }
  return `+${formatMs(per)}`;
}

/** The drill-in callout's headline for one request issue. */
export function requestIssueTitle(i: InsightsRequestIssue): string {
  switch (i.kind) {
    case "n_plus_one":
      return t("insights.requestIssue.nPlusOne", { count: i.count });
    case "duplicate":
      return t("insights.requestIssue.duplicate", { count: i.count });
    case "slow_query":
      return t("insights.requestIssue.slowQuery", { ms: formatMs(i.time_ms) });
    case "large_read":
      return t("insights.requestIssue.largeRead");
    default:
      return t("insights.requestIssue.tooMany", { count: i.count });
  }
}

/** The drill-in callout's detail line. */
export function requestIssueDetail(i: InsightsRequestIssue): string {
  const where = i.file ? (i.line ? `${basename(i.file)}:${i.line}` : basename(i.file)) : "";
  return [where, t("insights.requestIssue.ofRequest", { ms: formatMs(i.time_ms) }), i.hint].filter(Boolean).join(" · ");
}

/** The timeline chip keys. */
export type TimelineChipKey = "all" | DumpCategory;

const TIMELINE_CHIPS: readonly DumpCategory[] = ["query", "dump", "cache", "log", "http", "job", "view"];

function timelineChipLabel(key: DumpCategory): string {
  switch (key) {
    case "query":
      return t("insights.timelineChip.query");
    case "dump":
      return t("insights.timelineChip.dump");
    case "cache":
      return t("insights.timelineChip.cache");
    case "log":
      return t("insights.timelineChip.log");
    case "http":
      return "HTTP";
    case "job":
      return t("insights.timelineChip.job");
    case "view":
      return t("insights.timelineChip.view");
    case "request":
      return t("insights.tag.request");
  }
}

/** The timeline filter chips: All, then each category the request has, with counts. */
export function timelineChips(events: readonly InsightsEvent[]): { key: TimelineChipKey; label: string; count: number }[] {
  const shown = events.filter((e) => e.category !== "request");
  const chips: { key: TimelineChipKey; label: string; count: number }[] = [
    { key: "all", label: t("insights.issueChip.all"), count: shown.length },
  ];
  for (const key of TIMELINE_CHIPS) {
    const count = shown.filter((e) => e.category === key).length;
    if (count > 0) chips.push({ key, label: timelineChipLabel(key), count });
  }
  return chips;
}

/** One timeline event row. */
export interface TimelineEventRow {
  type: "event";
  key: string;
  event: InsightsEvent;
  tag: string;
  text: string;
  /** Start offset in ms from PHP start. */
  offsetMs: number | null;
  durMs: number | null;
}

/** A collapsed run of N+1 queries. */
export interface TimelineGroupRow {
  type: "group";
  key: string;
  issue: InsightsRequestIssue;
  tag: string;
  text: string;
  offsetMs: number | null;
  /** From the first event's start to the last event's end. */
  spanMs: number | null;
  totalMs: number;
  children: TimelineEventRow[];
}

/** The synthesised final row: status, size and content type. */
export interface TimelineDoneRow {
  type: "done";
  key: "done";
  tag: string;
  text: string;
  offsetMs: number;
}

/** A timeline row. */
export type TimelineRow = TimelineEventRow | TimelineGroupRow | TimelineDoneRow;

function asDumpEvent(e: InsightsEvent): DumpEvent {
  return { id: e.idx, category: e.category, ts_ms: 0, site: "", request_id: "", payload: e.payload };
}

function eventRow(e: InsightsEvent): TimelineEventRow {
  return {
    type: "event",
    key: `e${e.idx}`,
    event: e,
    tag: CATEGORY_LABEL[e.category],
    text: eventText(e),
    offsetMs: e.t_us == null ? null : e.t_us / 1000,
    durMs: e.dur_us == null ? null : e.dur_us / 1000,
  };
}

/** A grouped N+1 query's row: its bindings when captured, since the SQL is the
 *  same on every row of the group. */
function childRow(e: InsightsEvent): TimelineEventRow {
  const row = eventRow(e);
  const b = e.payload.bindings;
  return Array.isArray(b) && b.length > 0 ? { ...row, text: t("insights.timeline.bindings", { values: JSON.stringify(b) }) } : row;
}

/** One event's timeline text. Outgoing HTTP reads `METHOD url status`, cache
 *  `event key`. */
export function eventText(e: InsightsEvent): string {
  if (e.category === "http") {
    const p = e.payload;
    return [p.method, p.url, p.status].filter((v) => v !== undefined && v !== null && v !== "").join(" ");
  }
  if (e.category === "cache") {
    const ev = typeof e.payload.event === "string" ? `${e.payload.event} ` : "";
    return `${ev}${rowBody(asDumpEvent(e))}`.trim();
  }
  return rowBody(asDumpEvent(e)).replace(/\s+/g, " ");
}

/** When PHP finished, in ms from PHP start: the extension's own duration when
 *  it traced the request, else the proxy's. */
export function phpEndMs(s: InsightsRequestSummary): number {
  return s.ext_duration_ms ?? s.duration_ms;
}

/** The drill-in track's length in ms: PHP's end, stretched to any event that
 *  ends later. */
export function timelineEndMs(detail: InsightsRequestDetail): number {
  const ends = detail.events.map((e) => ((e.t_us ?? 0) + (e.dur_us ?? 0)) / 1000);
  return Math.max(phpEndMs(detail.summary), ...ends, 1);
}

/** The done row's hover label. Time before PHP started is in the breakdown
 *  bar's Queue wait, so it is only mentioned here, not drawn. */
export function doneLabel(s: InsightsRequestSummary): string {
  const end = phpEndMs(s).toFixed(1);
  const base = s.ext_duration_ms != null ? t("insights.timeline.phpFinished", { end }) : t("insights.timeline.responseSent", { end });
  return s.wait_ms != null && s.wait_ms > 0
    ? `${base} · ${t("insights.timeline.waited", { ms: formatMs(s.wait_ms) })}`
    : base;
}

/**
 * The drill-in timeline: every event in time order except the `request`
 * summary, with each N+1 issue's events collapsed into one group row at the
 * first event's place, then a synthesised `done` row where PHP finished.
 */
export function groupTimeline(detail: InsightsRequestDetail): TimelineRow[] {
  const groupOf = new Map<number, InsightsRequestIssue>();
  for (const issue of detail.issues) {
    if (issue.kind !== "n_plus_one" || issue.event_indices.length < 2) continue;
    for (const idx of issue.event_indices) if (!groupOf.has(idx)) groupOf.set(idx, issue);
  }
  const byIdx = new Map(detail.events.map((e) => [e.idx, e]));
  const placed = new Set<string>();
  const rows: TimelineRow[] = [];
  const ordered = [...detail.events].sort((a, b) => (a.t_us ?? 0) - (b.t_us ?? 0) || a.idx - b.idx);
  for (const e of ordered) {
    if (e.category === "request") continue;
    const issue = groupOf.get(e.idx);
    if (!issue) {
      rows.push(eventRow(e));
      continue;
    }
    if (placed.has(issue.key)) continue;
    placed.add(issue.key);
    const children = issue.event_indices
      .map((i) => byIdx.get(i))
      .filter((x): x is InsightsEvent => !!x)
      .sort((a, b) => (a.t_us ?? 0) - (b.t_us ?? 0))
      .map(childRow);
    const startMs = children[0]?.offsetMs ?? null;
    const lastChild = children[children.length - 1];
    const endMs = lastChild?.offsetMs != null ? lastChild.offsetMs + (lastChild.durMs ?? 0) : null;
    rows.push({
      type: "group",
      key: `g${issue.key}`,
      issue,
      tag: `${issue.count}× N+1`,
      text: children[0]?.event.payload.sql != null ? String(children[0].event.payload.sql) : children[0]?.text ?? "",
      offsetMs: startMs,
      spanMs: startMs != null && endMs != null ? endMs - startMs : null,
      totalMs: issue.time_ms,
      children,
    });
  }
  const s = detail.summary;
  rows.push({
    type: "done",
    key: "done",
    tag: t("insights.timeline.done"),
    text: [statusText(s.status), formatBytes(s.bytes), s.content_type?.split(";")[0] ?? ""].filter(Boolean).join(" · "),
    offsetMs: phpEndMs(s),
  });
  return rows;
}

/** How a timeline row marks its event on the request-wide track: `instant`
 *  for an event without a duration, `point` when the duration is too short
 *  to draw, `span` for a drawable bar. `left`/`right` are fractions of the
 *  request. */
export interface TimelineMarker {
  kind: "instant" | "point" | "span";
  left: number;
  right: number;
}

/** The narrowest span drawn as a bar, as a fraction of the track (about 4px
 *  on the drill-in's bar column). */
export const MIN_SPAN = 0.03;

/** A row's marker on a track of `totalMs`, or null without a start time. */
export function timelineMarker(offsetMs: number | null, durMs: number | null, totalMs: number): TimelineMarker | null {
  if (offsetMs == null) return null;
  const total = Math.max(totalMs, 1e-9);
  const left = Math.min(1, Math.max(0, offsetMs / total));
  if (durMs == null) return { kind: "instant", left, right: left };
  const right = Math.min(1, Math.max(left, (offsetMs + durMs) / total));
  return { kind: right - left >= MIN_SPAN ? "span" : "point", left, right };
}

function ms1(ms: number): string {
  return ms >= 100 ? ms.toFixed(0) : ms.toFixed(1);
}

/** The marker's hover label, e.g. `+30.6 → +30.8 ms · 0.2 ms` or `at +35.5 ms`. */
export function markerLabel(offsetMs: number | null, durMs: number | null): string {
  if (offsetMs == null) return "";
  if (durMs == null) return t("insights.timeline.at", { offset: ms1(offsetMs) });
  return `+${ms1(offsetMs)} → +${ms1(offsetMs + durMs)} ms · ${durMs < 0.1 ? "<0.1" : ms1(durMs)} ms`;
}

/** A Laravel lifecycle phase. `startup` stands in for `boot` when the boot
 *  milestone is missing. */
export type LifecyclePhaseKey = "startup" | "boot" | "middleware" | "controller" | "terminate";

/** One lifecycle phase, in ms from PHP start. */
export interface LifecyclePhase {
  key: LifecyclePhaseKey;
  label: string;
  hint: string;
  fill: string;
  startMs: number;
  endMs: number;
  ms: number;
}

/** A phase's span on a track, as fractions 0..1. */
export interface TrackSegment {
  left: number;
  right: number;
  fill: string;
}

function phaseLabel(key: LifecyclePhaseKey): string {
  switch (key) {
    case "startup":
      return t("insights.phase.startup");
    case "boot":
      return t("insights.phase.boot");
    case "middleware":
      return t("insights.phase.middleware");
    case "controller":
      return t("insights.phase.controller");
    case "terminate":
      return t("insights.phase.terminate");
  }
}

function phaseHint(key: LifecyclePhaseKey): string {
  switch (key) {
    case "startup":
      return t("insights.phaseHint.startup");
    case "boot":
      return t("insights.phaseHint.boot");
    case "middleware":
      return t("insights.phaseHint.middleware");
    case "controller":
      return t("insights.phaseHint.controller");
    case "terminate":
      return t("insights.phaseHint.terminate");
  }
}

const PHASE_FILL: Record<LifecyclePhaseKey, string> = {
  startup: "bg-muted-foreground/50",
  boot: "bg-muted-foreground/50",
  middleware: "bg-sky-500/70",
  controller: "bg-brand",
  terminate: "bg-muted-foreground/25",
};

/**
 * The request's Laravel phases from its lifecycle milestones, contiguous from
 * PHP start to `endMs` (the track end). A missing milestone merges two phases;
 * milestones past the end are clamped to it and empty phases are dropped.
 * Empty without milestones.
 */
export function lifecyclePhases(detail: InsightsRequestDetail, endMs: number): LifecyclePhase[] {
  const lc = detail.lifecycle;
  if (!lc) return [];
  const marks: { key: LifecyclePhaseKey; us: number | undefined }[] = [
    { key: "middleware", us: lc.booted_us },
    { key: "controller", us: lc.controller_us },
    { key: "terminate", us: lc.handled_us },
  ];
  const opened = marks.flatMap((m) => (m.us == null ? [] : [{ key: m.key, startMs: Math.min(Math.max(0, m.us / 1000), endMs) }]));
  if (!opened.length) return [];
  const bounds = [{ key: (lc.booted_us != null ? "boot" : "startup") as LifecyclePhaseKey, startMs: 0 }, ...opened];
  return bounds.flatMap((b, i) => {
    const end = bounds[i + 1]?.startMs ?? endMs;
    const ms = end - b.startMs;
    if (ms <= 0) return [];
    return [{ key: b.key, label: phaseLabel(b.key), hint: phaseHint(b.key), fill: PHASE_FILL[b.key], startMs: b.startMs, endMs: end, ms }];
  });
}

/** The phases placed on a track of `totalMs`. */
export function phaseSegments(phases: readonly LifecyclePhase[], totalMs: number): TrackSegment[] {
  const total = Math.max(totalMs, 1e-9);
  const frac = (ms: number) => Math.min(1, Math.max(0, ms / total));
  return phases.map((p) => ({ left: frac(p.startMs), right: frac(p.endMs), fill: p.fill }));
}

/** A lifecycle phase's header row in the grouped timeline. `count` is the
 *  events under it, each query of an N+1 group included, but not the response row. */
export interface TimelinePhaseRow {
  type: "phase";
  key: string;
  phase: LifecyclePhase;
  count: number;
  collapsed: boolean;
}

/** A row of the grouped timeline: a phase header or a timeline row. */
export type TimelineItem = TimelineRow | TimelinePhaseRow;

/** Split an N+1 group whose queries fall in more than one phase into one group
 *  per phase, each with its own queries, span and time. */
function splitGroup(g: TimelineGroupRow, phaseOf: (offsetMs: number) => number, start: number): [number, TimelineGroupRow][] {
  const parts = new Map<number, TimelineEventRow[]>();
  let at = start;
  for (const c of g.children) {
    if (c.offsetMs != null) at = phaseOf(c.offsetMs);
    parts.set(at, [...(parts.get(at) ?? []), c]);
  }
  if (parts.size <= 1) return [[at, g]];
  return [...parts].map(([idx, children]) => {
    const first = children[0]?.offsetMs ?? null;
    const last = children[children.length - 1];
    const end = last?.offsetMs != null ? last.offsetMs + (last.durMs ?? 0) : null;
    return [
      idx,
      {
        ...g,
        key: `${g.key}-${idx}`,
        offsetMs: first,
        spanMs: first != null && end != null ? end - first : null,
        totalMs: children.reduce((n, c) => n + (c.durMs ?? 0), 0),
        children,
      },
    ];
  });
}

/**
 * The timeline grouped under its lifecycle phases, in time order: each phase's
 * header, then (unless collapsed) the rows that start inside it. An N+1 group
 * whose queries cross a phase boundary is split so each query sits in its own
 * phase. A row without a start time stays with the row before it; the response
 * row closes the last phase. Phases with no rows are kept only when
 * `showEmpty`. Without phases the rows are returned as they are.
 */
export function phaseTimeline(
  rows: readonly TimelineRow[],
  phases: readonly LifecyclePhase[],
  collapsed: ReadonlySet<LifecyclePhaseKey>,
  showEmpty: boolean,
): TimelineItem[] {
  if (!phases.length) return [...rows];
  const phaseOf = (offsetMs: number): number => {
    const found = phases.findIndex((p) => offsetMs < p.endMs);
    return found < 0 ? phases.length - 1 : found;
  };
  const buckets: { row: TimelineRow; at: number }[][] = phases.map(() => []);
  let at = 0;
  let lastMs = 0;
  for (const r of rows) {
    if (r.type === "group") {
      for (const [idx, part] of splitGroup(r, phaseOf, at)) {
        buckets[idx]?.push({ row: part, at: part.offsetMs ?? lastMs });
        at = idx;
      }
      lastMs = r.offsetMs ?? lastMs;
      continue;
    }
    if (r.type === "done") at = phases.length - 1;
    else if (r.offsetMs != null) {
      at = phaseOf(r.offsetMs);
      lastMs = r.offsetMs;
    }
    buckets[at]?.push({ row: r, at: r.type === "done" ? Infinity : lastMs });
  }
  return phases.flatMap((phase, i) => {
    const inPhase = [...(buckets[i] ?? [])].sort((a, b) => a.at - b.at).map((e) => e.row);
    const count = inPhase.reduce((n, r) => n + (r.type === "group" ? r.children.length : r.type === "done" ? 0 : 1), 0);
    if (!count && !showEmpty && !inPhase.length) return [];
    const isCollapsed = collapsed.has(phase.key);
    const header: TimelinePhaseRow = { type: "phase", key: `p-${phase.key}`, phase, count, collapsed: isCollapsed };
    return [header, ...(isCollapsed ? inPhase.filter((r) => r.type === "done") : inPhase)];
  });
}

function shortTag(category: DumpCategory): { short: string; label: string } {
  switch (category) {
    case "query":
      return { short: t("insights.tag.queryShort"), label: t("insights.tag.query") };
    case "cache":
      return { short: t("insights.tag.cacheShort"), label: t("insights.tag.cache") };
    case "dump":
      return { short: t("insights.tag.dumpShort"), label: t("insights.tag.dump") };
    case "log":
      return { short: t("insights.tag.logShort"), label: t("insights.tag.log") };
    case "http":
      return { short: t("insights.tag.httpShort"), label: t("insights.part.http") };
    case "job":
      return { short: t("insights.tag.jobShort"), label: t("insights.tag.job") };
    case "view":
      return { short: t("insights.tag.viewShort"), label: t("insights.tag.view") };
    case "request":
      return { short: t("insights.tag.requestShort"), label: t("insights.tag.request") };
  }
}

/** A timeline row's one-character tag and its hover label. */
export function timelineTag(r: TimelineRow): { short: string; label: string } {
  if (r.type === "done") return { short: "✓", label: t("insights.tag.done", { text: r.text }) };
  if (r.type === "group") return { short: "N+1", label: t("insights.tag.group", { count: r.issue.count }) };
  return shortTag(r.event.category);
}

/** What a row's copy button copies: a query's raw SQL (with its bindings when
 *  captured), otherwise the row text. */
export function rowCopyText(r: TimelineRow): string {
  const e = r.type === "event" ? r.event : r.type === "group" ? r.children[0]?.event : undefined;
  const sql = e?.payload.sql;
  if (typeof sql !== "string") return r.text;
  const b = r.type === "event" ? e?.payload.bindings : undefined;
  return Array.isArray(b) && b.length > 0 ? `${sql}\n-- bindings: ${JSON.stringify(b)}` : sql;
}

/** The rows a timeline chip keeps: everything for All, else the category's
 *  events and groups (N+1 groups are queries). */
export function filterTimeline(rows: readonly TimelineRow[], key: TimelineChipKey): TimelineRow[] {
  if (key === "all") return [...rows];
  return rows.filter((r) => (r.type === "event" ? r.event.category === key : r.type === "group" && key === "query"));
}

/** The request list row's sub-line, e.g. `11:03:12 · 31 queries · 1 dump`. */
export function requestSubline(r: InsightsRequestSummary): string {
  const parts = [formatClock(r.ts_ms)];
  if (r.cold) {
    parts.push(t("insights.subline.cold"));
    return parts.join(" · ");
  }
  if (r.traced || r.queries) parts.push(t("insights.count.queries", { count: r.queries }, r.queries));
  if (r.dumps) parts.push(t("insights.count.dumps", { count: r.dumps }, r.dumps));
  if (r.logs) parts.push(t("insights.count.logs", { count: r.logs }, r.logs));
  if (r.aborted) parts.push(t("insights.subline.aborted"));
  return parts.join(" · ");
}

/** The drill-in's meta line: route name, action and start time. */
export function requestMeta(r: InsightsRequestSummary): string {
  return [r.route_name, r.route_action, formatClock(r.ts_ms)].filter(Boolean).join(" · ");
}

/** Text colour classes per tone, for figures and sub-lines. */
export const TONE_TEXT: Record<ChipTone, string> = {
  neutral: "text-muted-foreground",
  brand: "text-brand",
  success: "text-success",
  warning: "text-warning",
  danger: "text-destructive",
};

/** One issue-detection threshold field, in the settings dialog's order. */
export interface ThresholdField {
  key: keyof InsightsThresholds;
  label: string;
  hint: string;
  unit: string;
  min: number;
}

/** The five issue-detection thresholds, with the daemon's lower bounds, in the current language. */
export function thresholdFields(): ThresholdField[] {
  return [
    {
      key: "n_plus_one_min",
      label: t("insights.threshold.nPlusOne"),
      hint: t("insights.threshold.nPlusOneHint"),
      unit: t("insights.threshold.times"),
      min: 1,
    },
    {
      key: "duplicate_min",
      label: t("insights.threshold.duplicate"),
      hint: t("insights.threshold.duplicateHint"),
      unit: t("insights.threshold.times"),
      min: 2,
    },
    {
      key: "slow_query_ms",
      label: t("insights.issueKind.slowQuery"),
      hint: t("insights.threshold.slowQueryHint"),
      unit: "ms",
      min: 1,
    },
    {
      key: "large_read_rows",
      label: t("insights.issueKind.largeRead"),
      hint: t("insights.threshold.largeReadHint"),
      unit: t("insights.threshold.rows"),
      min: 1,
    },
    {
      key: "max_queries",
      label: t("insights.threshold.tooMany"),
      hint: t("insights.threshold.tooManyHint"),
      unit: t("insights.threshold.queries"),
      min: 1,
    },
  ];
}

/** The threshold inputs as typed, keyed by field. */
export type ThresholdDraft = Record<keyof InsightsThresholds, string>;

/** The thresholds as editable strings. */
export function thresholdDraft(th: InsightsThresholds): ThresholdDraft {
  return {
    n_plus_one_min: String(th.n_plus_one_min),
    duplicate_min: String(th.duplicate_min),
    slow_query_ms: String(th.slow_query_ms),
    large_read_rows: String(th.large_read_rows),
    max_queries: String(th.max_queries),
  };
}

/**
 * Validate the typed thresholds: each must be a whole number at or above its
 * field's minimum (duplicates need at least 2, since one query is not a
 * duplicate). Returns the parsed thresholds, or an error per bad field.
 */
export function parseThresholds(
  draft: ThresholdDraft,
): { ok: true; thresholds: InsightsThresholds } | { ok: false; errors: Partial<Record<keyof InsightsThresholds, string>> } {
  const errors: Partial<Record<keyof InsightsThresholds, string>> = {};
  const out: Partial<InsightsThresholds> = {};
  for (const f of thresholdFields()) {
    const raw = draft[f.key].trim();
    const n = /^\d+$/.test(raw) ? Number(raw) : Number.NaN;
    if (!Number.isSafeInteger(n) || n < f.min || n > 4_294_967_295) {
      errors[f.key] = t("insights.threshold.invalid", { min: f.min });
    } else {
      out[f.key] = n;
    }
  }
  if (Object.keys(errors).length > 0) return { ok: false, errors };
  return { ok: true, thresholds: out as InsightsThresholds };
}
