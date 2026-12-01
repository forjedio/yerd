import { describe, expect, it } from "vitest";

import { detailFixture, overviewFixture } from "@/components/insights/fixtures";

import type {
  InsightsEvent,
  InsightsIssue,
  InsightsLifecycle,
  InsightsOverview,
  InsightsRequestDetail,
  InsightsRequestSummary,
  SiteEntry,
} from "@/ipc/types";
import {
  THRESHOLD_FIELDS,
  breakdownBar,
  chartGeometry,
  nextSort,
  sortButtonLabel,
  ROUTE_SORT,
  type ColumnSort,
  type RouteSortKey,
  sortRows,
  formatHourMinute,
  doneLabel,
  filterTimeline,
  formatBytes,
  formatMs,
  groupTimeline,
  lifecyclePhases,
  phaseTimeline,
  markerLabel,
  phaseSegments,
  phpEndMs,
  timelineEndMs,
  rowCopyText,
  timelineMarker,
  timelineTag,
  isRange,
  issueChips,
  sitePickerGroups,
  issueDetail,
  issueFilter,
  parseThresholds,
  thresholdDraft,
  issueImpact,
  issueTitle,
  kpiTiles,
  rangeLabel,
  requestParts,
  requestSubline,
  splitMs,
  statusLine,
  statusText,
  timelineChips,
  timingOnly,
} from "./insights";

function overview(patch: Partial<InsightsOverview> = {}): InsightsOverview {
  return {
    range: "1h",
    kpis: {
      p50_ms: 68,
      p95_ms: 231,
      p50_delta_ms: -9,
      p95_spike_ms: 412,
      p95_spike_at_ms: new Date(2026, 0, 1, 10, 42).getTime(),
      requests: 1846,
      per_minute: 31,
      static_skipped: 412,
      failed_pct: 1.9,
      s5xx: 29,
      s4xx: 6,
      queries_avg: 14,
      queries_max: 212,
      queries_max_route: "GET /orders/{order}",
    },
    cold: 4,
    dropped_requests: 0,
    dropped_frames: 0,
    ext_seen: true,
    ext_available: true,
    series: [],
    breakdown: [],
    routes: [],
    queries: [],
    issues: [],
    ...patch,
  };
}

function issue(patch: Partial<InsightsIssue>): InsightsIssue {
  return {
    key: "00000000000000ff",
    kind: "n_plus_one",
    sql: "select * from items where order_id = ?",
    hint: "eager-load with ->with('items')",
    file: "/srv/acme/app/Http/Controllers/OrderController.php",
    line: 42,
    occurrences: 96,
    affected_requests: 2,
    impact_ms: 188,
    max_in_request: 48,
    ...patch,
  };
}

function summary(patch: Partial<InsightsRequestSummary> = {}): InsightsRequestSummary {
  return {
    id: "a".repeat(32),
    ts_ms: new Date(2026, 0, 1, 11, 2, 41).getTime(),
    method: "GET",
    path: "/orders/1042",
    route_label: "/orders/{order}",
    status: 200,
    duration_ms: 318,
    bytes: 49_357,
    content_type: "text/html; charset=UTF-8",
    traced: true,
    queries: 52,
    dumps: 2,
    logs: 0,
    ...patch,
  };
}

describe("formatting", () => {
  it.each([
    [68.4, { value: "68", unit: "ms" }],
    [1240, { value: "1.24", unit: "s" }],
    [0.4, { value: "0.4", unit: "ms" }],
    [undefined, { value: "-", unit: "" }],
  ])("splitMs(%s)", (ms, expected) => {
    expect(splitMs(ms)).toEqual(expected);
  });

  it.each([
    [512, "512 B"],
    [49_357, "48.2 KB"],
    [3 * 1024 * 1024, "3.0 MB"],
  ])("formatBytes(%i) is %s", (n, expected) => {
    expect(formatBytes(n)).toBe(expected);
  });

  it("formatMs joins value and unit", () => {
    expect(formatMs(92)).toBe("92 ms");
  });

  it("statusText adds a known reason", () => {
    expect(statusText(200)).toBe("200 OK");
    expect(statusText(299)).toBe("299");
  });

  it.each([
    ["5m", "previous 5 min"],
    ["1h", "previous hour"],
    ["24h", "previous 24 hours"],
  ] as const)("rangeLabel(%s)", (range, expected) => {
    expect(rangeLabel(range)).toBe(expected);
  });

  it("isRange accepts only wire ranges", () => {
    expect(isRange("1h")).toBe(true);
    expect(isRange("session")).toBe(false);
  });
});

describe("kpiTiles", () => {
  it("builds the five tiles from a populated overview", () => {
    const tiles = kpiTiles(overview());
    expect(tiles.map((t) => `${t.value}${t.unit}`)).toEqual(["68ms", "231ms", "1,846", "1.9%", "14avg"]);
    expect(tiles[0]).toMatchObject({ sub: "9 ms vs previous hour", subTone: "success", trend: "down" });
    expect(tiles[1]).toMatchObject({ sub: "412 ms · spike at 10:42", subTone: "warning" });
    expect(tiles[2]?.sub).toBe("31/min · 412 static skipped");
    expect(tiles[3]).toMatchObject({ sub: "29 × 5xx · 6 × 4xx", valueTone: "danger" });
    expect(tiles[4]).toMatchObject({ sub: "max 212 on GET /orders/{order}", subTone: "warning" });
  });

  it.each([
    [0, "0/min"],
    [0.04, "<1/min"],
    [0.99, "<1/min"],
    [1, "1/min"],
    [2.5, "2.5/min"],
    [31, "31/min"],
  ])("shows a rate of %f as %s", (perMinute, expected) => {
    const base = overview();
    const tiles = kpiTiles(overview({ kpis: { ...base.kpis, per_minute: perMinute } }));
    expect(tiles[2]?.sub.split(" · ")[0]).toBe(expected);
  });

  it("degrades without warm or extension data", () => {
    const tiles = kpiTiles(
      overview({
        kpis: {
          requests: 0,
          per_minute: 0,
          static_skipped: 0,
          failed_pct: 0,
          s5xx: 0,
          s4xx: 0,
          queries_max: 0,
        },
      }),
    );
    expect(tiles.map((t) => t.value)).toEqual(["-", "-", "0", "-", "-"]);
    expect(tiles[0]?.trend).toBeNull();
    expect(tiles[4]?.sub).toBe("Needs the Yerd PHP extension");
  });

  it("marks a slower median red with an up arrow", () => {
    const o = overview();
    o.kpis.p50_delta_ms = 12;
    expect(kpiTiles(o)[0]).toMatchObject({ subTone: "danger", trend: "up" });
  });
});

describe("statusLine and timingOnly", () => {
  it("reports a clean recording", () => {
    expect(statusLine(overview())).toEqual({
      cold: "4 cold requests set aside (first hit after an idle worker spawn)",
      dropped: "Every request recorded, 0 samples dropped",
      lossy: false,
    });
  });

  it("reports drops", () => {
    const s = statusLine(overview({ cold: 0, dropped_requests: 1, dropped_frames: 3 }));
    expect(s).toEqual({ cold: null, dropped: "1 request, 3 frames dropped", lossy: true });
  });

  it.each([
    [{ ext_seen: false, ext_available: true }, true],
    [{ ext_seen: true, ext_available: true }, false],
    [{ ext_seen: false, ext_available: false }, false],
  ])("timingOnly(%o) is %s", (patch, expected) => {
    expect(timingOnly(overview(patch))).toBe(expected);
  });
});

describe("chartGeometry", () => {
  const series = [
    { t_ms: 0, count: 2, p50_ms: 50, p95_ms: 100, errors: 0 },
    { t_ms: 60_000, count: 2, p50_ms: 60, p95_ms: 200, errors: 1 },
    { t_ms: 120_000, count: 0, errors: 0 },
    { t_ms: 180_000, count: 1, p50_ms: 40, p95_ms: 80, errors: 0 },
  ];

  it("scales to the box and breaks runs on missing data", () => {
    const g = chartGeometry(series, 300, 100, 60_000);
    expect(g.yMax).toBe(250);
    expect(g.p50.match(/M/g)).toHaveLength(2);
    expect(g.p95.match(/Z/g)).toHaveLength(1);
    expect(g.p50.startsWith("M0,")).toBe(true);
    expect(g.errors).toEqual([{ x: 100, y: 9, count: 1 }]);
    expect(g.spike).toEqual({ x: 100, y: 34.4, label: `p95 spike: 200 ms at ${formatHourMinute(60_000)}` });
    expect(g.ticks).toHaveLength(5);
    expect(g.ticks[4]?.x).toBe(300);
  });

  it("bridges gaps between runs and dots lone points", () => {
    const g = chartGeometry(series, 300, 100, 60_000);
    expect(g.p50Gaps).toBe("M100,80.3L300,86.9");
    expect(g.p95Gaps).toBe("M100,34.4L300,73.8L300,100L100,100Z");
    expect(g.dots).toEqual([{ x: 300, y: 86.9 }]);
    expect(g.p95Ticks).toEqual([{ x: 300, y: 73.8 }]);
  });

  it.each([
    ["a time without a point", 90_000],
    ["a point without warm data", 120_000],
    ["no spike", undefined],
  ])("has no spike marker for %s", (_name, at) => {
    expect(chartGeometry(series, 300, 100, at).spike).toBeNull();
  });

  it.each([
    ["one run", series.slice(0, 2), "", 0],
    ["two gaps", [...series, { t_ms: 240_000, count: 0, errors: 0 }, { t_ms: 300_000, count: 1, p50_ms: 30, p95_ms: 90, errors: 0 }], "MM", 2],
  ])("draws a bridge per gap with %s", (_name, pts, moves, dots) => {
    const g = chartGeometry(pts, 300, 100);
    expect(g.p50Gaps.replace(/[^M]/g, "")).toBe(moves);
    expect(g.p95Gaps.replace(/[^Z]/g, "")).toBe(moves.replace(/M/g, "Z"));
    expect(g.dots).toHaveLength(dots);
  });

  it("is empty without data", () => {
    const g = chartGeometry([], 300, 100);
    expect(g.p50).toBe("");
    expect(g.p95).toBe("");
    expect(g.p50Gaps).toBe("");
    expect(g.p95Gaps).toBe("");
    expect(g.dots).toEqual([]);
    expect(g.ticks).toEqual([]);
    expect(g.spike).toBeNull();
  });

  it("centres a single point", () => {
    const g = chartGeometry([series[0]!], 300, 100);
    expect(g.p50.startsWith("M150,")).toBe(true);
  });
});

describe("breakdownBar", () => {
  it("orders parts and keeps given shares", () => {
    const bar = breakdownBar([
      { part: "db", ms: 26, share: 0.38 },
      { part: "app", ms: 29, share: 0.42 },
      { part: "wait", ms: 0, share: 0 },
    ]);
    expect(bar.map((s) => [s.part, s.share])).toEqual([
      ["app", 0.42],
      ["db", 0.38],
    ]);
    expect(bar[0]?.label).toBe("PHP / application");
  });

  it("derives shares from milliseconds", () => {
    const bar = breakdownBar(requestParts(summary({ app_ms: 88, db_ms: 201, http_ms: 18, wait_ms: 7 })));
    expect(bar.map((s) => s.short)).toEqual(["App", "Database", "HTTP", "Queue wait"]);
    expect(bar[1]?.share).toBeCloseTo(201 / 314);
  });
});

describe("issues", () => {
  const issues = [
    issue({ key: "1" }),
    issue({ key: "2", kind: "duplicate" }),
    issue({ key: "3", kind: "slow_query", occurrences: 4, impact_ms: 400 }),
    issue({ key: "4", dismissed: true }),
  ];

  it.each([
    ["all", ["1", "2", "3"]],
    ["n_plus_one", ["1"]],
    ["slow_query", ["3"]],
    ["dismissed", ["4"]],
    ["large_read", []],
  ] as const)("issueFilter(%s)", (key, keys) => {
    expect(issueFilter(issues, key).map((i) => i.key)).toEqual(keys);
  });

  it("lists chips with counts, hiding empty kinds", () => {
    expect(issueChips(issues, "all").map((c) => `${c.key}:${c.count}`)).toEqual([
      "all:3",
      "n_plus_one:1",
      "duplicate:1",
      "slow_query:1",
      "dismissed:1",
    ]);
    expect(issueChips(issues, "large_read").some((c) => c.key === "large_read")).toBe(true);
  });

  it("describes an N+1", () => {
    const i = issues[0]!;
    expect(issueTitle(i)).toBe("select * from items where order_id = ?");
    expect(issueDetail(i)).toBe(
      "48× in one request · app/Http/Controllers/OrderController.php:42 · eager-load with ->with('items')",
    );
    expect(issueImpact(i)).toBe("+94 ms");
  });

  it("shows a slow query's mean and a too-many count", () => {
    expect(issueImpact(issues[2]!)).toBe("100 ms");
    expect(issueTitle(issue({ kind: "too_many_queries", max_in_request: 212 }))).toBe("212 queries in one request");
  });
});

describe("timeline", () => {
  const ev = (idx: number, category: InsightsEvent["category"], t: number, payload: Record<string, unknown>): InsightsEvent => ({
    idx,
    category,
    t_us: t,
    dur_us: 1000,
    payload,
  });
  const detail: InsightsRequestDetail = {
    summary: summary(),
    events: [
      ev(0, "cache", 3200, { event: "hit", key: "team:7:settings" }),
      ev(1, "query", 8900, { sql: "select * from orders where id = 1042" }),
      ev(2, "query", 21000, { sql: "select * from items where order_id = 1" }),
      ev(3, "query", 22000, { sql: "select * from items where order_id = ?", bindings: [2] }),
      ev(4, "query", 23000, { sql: "select * from items where order_id = 3" }),
      ev(5, "http", 186300, { method: "GET", url: "https://api.stripe.com/v1/charges", status: 200 }),
      ev(6, "request", 318000, { method: "GET" }),
    ],
    issues: [
      {
        kind: "n_plus_one",
        key: "00000000000000ff",
        event_indices: [2, 3, 4],
        count: 3,
        time_ms: 3,
        hint: "eager-load",
      },
    ],
  };

  it("groups N+1 events and synthesises the done row", () => {
    const rows = groupTimeline(detail);
    expect(rows.map((r) => r.type)).toEqual(["event", "event", "group", "event", "done"]);
    const group = rows[2];
    expect(group?.type === "group" && group.children.map((c) => c.event.idx)).toEqual([2, 3, 4]);
    expect(group?.type === "group" && group.tag).toBe("3× N+1");
    expect(group?.type === "group" && group.spanMs).toBe(3);
    expect(group?.type === "group" && group.children[1]?.text).toBe("bindings [2]");
    expect(rows[0]?.text).toBe("hit team:7:settings");
    expect(rows[3]?.text).toBe("GET https://api.stripe.com/v1/charges 200");
    expect(rows[4]).toMatchObject({ text: "200 OK · 48.2 KB · text/html", offsetMs: 318 });
  });

  it("counts chips without the request summary", () => {
    expect(timelineChips(detail.events).map((c) => `${c.key}:${c.count}`)).toEqual([
      "all:6",
      "query:4",
      "cache:1",
      "http:1",
    ]);
  });

  it("filters rows by chip, keeping groups under queries", () => {
    const rows = groupTimeline(detail);
    expect(filterTimeline(rows, "query").map((r) => r.type)).toEqual(["event", "group"]);
    expect(filterTimeline(rows, "cache")).toHaveLength(1);
    expect(filterTimeline(rows, "all")).toHaveLength(5);
  });
});

describe("requestSubline", () => {
  it("lists counts", () => {
    expect(requestSubline(summary({ ts_ms: new Date(2026, 0, 1, 11, 3, 12).getTime(), dumps: 1 }))).toBe(
      "11:03:12 · 52 queries · 1 dump",
    );
  });

  it("labels a cold request", () => {
    expect(requestSubline(summary({ cold: true }))).toBe("11:02:41 · cold start, not in stats");
  });
});

describe("parseThresholds", () => {
  const DEFAULTS = { n_plus_one_min: 5, duplicate_min: 2, slow_query_ms: 100, large_read_rows: 1000, max_queries: 50 };

  it("round-trips the defaults through the draft", () => {
    expect(parseThresholds(thresholdDraft(DEFAULTS))).toEqual({ ok: true, thresholds: DEFAULTS });
  });

  it("lists the five fields in the dialog's order", () => {
    expect(THRESHOLD_FIELDS.map((f) => f.key)).toEqual([
      "n_plus_one_min",
      "duplicate_min",
      "slow_query_ms",
      "large_read_rows",
      "max_queries",
    ]);
  });

  it.each([
    ["n_plus_one_min", "0"],
    ["duplicate_min", "1"],
    ["slow_query_ms", ""],
    ["large_read_rows", "2.5"],
    ["max_queries", "-3"],
    ["max_queries", "abc"],
    ["slow_query_ms", "4294967296"],
  ] as const)("rejects %s = %j", (key, value) => {
    const r = parseThresholds({ ...thresholdDraft(DEFAULTS), [key]: value });
    expect(r.ok).toBe(false);
    if (!r.ok) expect(Object.keys(r.errors)).toEqual([key]);
  });

  it("accepts the lower bounds and trims whitespace", () => {
    const r = parseThresholds({
      n_plus_one_min: " 1 ",
      duplicate_min: "2",
      slow_query_ms: "1",
      large_read_rows: "1",
      max_queries: "1",
    });
    expect(r).toEqual({
      ok: true,
      thresholds: { n_plus_one_min: 1, duplicate_min: 2, slow_query_ms: 1, large_read_rows: 1, max_queries: 1 },
    });
  });
});

describe("sitePickerGroups", () => {
  const site = (name: string, favourite?: boolean): SiteEntry => ({
    name,
    document_root: `/srv/${name}`,
    php: "8.5",
    secure: true,
    kind: "linked",
    favourite,
  });
  const names = (g: ReturnType<typeof sitePickerGroups>) => ({
    favourites: g.favourites.map((s) => s.name),
    others: g.others.map((s) => s.name),
  });

  it.each([
    { label: "no sites", sites: [], favourites: [], others: [] },
    { label: "no favourites", sites: [site("b"), site("a")], favourites: [], others: ["a", "b"] },
    {
      label: "favourites lead, both sorted",
      sites: [site("zeta", true), site("beta"), site("alpha", true), site("gamma", false)],
      favourites: ["alpha", "zeta"],
      others: ["beta", "gamma"],
    },
    { label: "all favourites", sites: [site("b", true), site("a", true)], favourites: ["a", "b"], others: [] },
  ])("$label", ({ sites, favourites, others }) => {
    expect(names(sitePickerGroups(sites))).toEqual({ favourites, others });
  });
});

describe("timelineTag and rowCopyText", () => {
  const rows = groupTimeline(detailFixture());
  const find = (pred: (r: (typeof rows)[number]) => boolean) => {
    const r = rows.find(pred);
    if (!r) throw new Error("row");
    return r;
  };

  it.each([
    { label: "query", pick: "query", short: "Q", name: "Query" },
    { label: "cache", pick: "cache", short: "C", name: "Cache" },
    { label: "dump", pick: "dump", short: "D", name: "Dump" },
    { label: "http", pick: "http", short: "H", name: "Outgoing HTTP" },
    { label: "log", pick: "log", short: "L", name: "Log" },
  ])("tags a $label row", ({ pick, short, name }) => {
    expect(timelineTag(find((r) => r.type === "event" && r.event.category === pick))).toEqual({ short, label: name });
  });

  it("tags the N+1 group and the done row", () => {
    expect(timelineTag(find((r) => r.type === "group"))).toEqual({
      short: "N+1",
      label: "N+1: the same query ran 48× with different bindings",
    });
    expect(timelineTag(find((r) => r.type === "done")).short).toBe("✓");
  });

  it("copies a query's raw SQL, with bindings when captured", () => {
    const d = detailFixture();
    const q = d.events.find((e) => e.idx === 1);
    if (!q) throw new Error("fixture");
    q.payload.sql = 'select *\n  from "orders" where "id" = ?';
    q.payload.bindings = [1042];
    const row = groupTimeline(d).find((r) => r.type === "event" && r.event.idx === 1);
    if (!row) throw new Error("row");
    expect(rowCopyText(row)).toBe('select *\n  from "orders" where "id" = ?\n-- bindings: [1042]');
  });

  it("copies the group's SQL and other rows' text", () => {
    expect(rowCopyText(find((r) => r.type === "group"))).toBe("select * from order_items where order_id = 1000");
    expect(rowCopyText(find((r) => r.type === "event" && r.event.category === "cache"))).toBe("hit team:7:settings");
  });
});

describe("timelineMarker", () => {
  it.each([
    { label: "no start", offset: null, dur: 1, want: null },
    { label: "no duration is instant", offset: 33, dur: null, want: { kind: "instant", left: 0.33, right: 0.33 } },
    { label: "too short to draw is a point", offset: 30, dur: 0.2, want: { kind: "point", left: 0.3, right: 0.302 } },
    { label: "drawable duration is a span", offset: 10, dur: 20, want: { kind: "span", left: 0.1, right: 0.3 } },
    { label: "exactly the minimum is a span", offset: 0, dur: 3, want: { kind: "span", left: 0, right: 0.03 } },
    { label: "clamps past the end", offset: 90, dur: 50, want: { kind: "span", left: 0.9, right: 1 } },
    { label: "clamps a negative start", offset: -5, dur: null, want: { kind: "instant", left: 0, right: 0 } },
  ])("$label", ({ offset, dur, want }) => {
    const got = timelineMarker(offset, dur, 100);
    if (want === null) expect(got).toBeNull();
    else expect(got).toEqual({ kind: want.kind, left: expect.closeTo(want.left, 6), right: expect.closeTo(want.right, 6) });
  });
});

describe("markerLabel", () => {
  it.each([
    { offset: null, dur: 1, want: "" },
    { offset: 35.5, dur: null, want: "at +35.5 ms" },
    { offset: 30.6, dur: 0.2, want: "+30.6 → +30.8 ms · 0.2 ms" },
    { offset: 30.6, dur: 0.04, want: "+30.6 → +30.6 ms · <0.1 ms" },
    { offset: 120, dur: 250, want: "+120 → +370 ms · 250 ms" },
  ])("$offset / $dur", ({ offset, dur, want }) => {
    expect(markerLabel(offset, dur)).toBe(want);
  });
});

describe("PHP timebase", () => {
  const ev = (t: number, dur: number): InsightsEvent => ({ idx: 0, category: "query", t_us: t * 1000, dur_us: dur * 1000, payload: {} });
  const detail = (patch: Partial<InsightsRequestSummary>, events: InsightsEvent[] = []): InsightsRequestDetail => ({
    summary: summary(patch),
    events,
    issues: [],
  });

  it.each([
    { label: "proxy duration without the extension", patch: {}, want: 318 },
    { label: "the extension's duration when present", patch: { ext_duration_ms: 290.5 }, want: 290.5 },
  ])("phpEndMs: $label", ({ patch, want }) => {
    expect(phpEndMs(summary(patch))).toBe(want);
  });

  it.each([
    { label: "ext smaller than proxy wins", patch: { ext_duration_ms: 250 }, events: [], want: 250 },
    { label: "an event past the end extends it", patch: { ext_duration_ms: 250 }, events: [ev(300, 20)], want: 320 },
    { label: "never below 1 ms", patch: { duration_ms: 0 }, events: [], want: 1 },
  ])("timelineEndMs: $label", ({ patch, events, want }) => {
    expect(timelineEndMs(detail(patch, events))).toBe(want);
  });

  it.each([
    { label: "proxy end without the extension", patch: {}, want: 318 },
    { label: "PHP end with the extension", patch: { ext_duration_ms: 300 }, want: 300 },
  ])("groupTimeline done offset: $label", ({ patch, want }) => {
    const rows = groupTimeline(detail(patch));
    expect(rows[rows.length - 1]).toMatchObject({ type: "done", offsetMs: want });
  });

  it.each([
    { label: "timing only", patch: {}, want: "Response sent at +318.0 ms" },
    { label: "traced", patch: { ext_duration_ms: 290.5 }, want: "PHP finished at +290.5 ms" },
    {
      label: "traced after a wait",
      patch: { ext_duration_ms: 290.5, wait_ms: 7 },
      want: "PHP finished at +290.5 ms · waited 7 ms before PHP started",
    },
  ])("doneLabel: $label", ({ patch, want }) => {
    expect(doneLabel(summary(patch))).toBe(want);
  });
});

describe("lifecycle phases", () => {
  const withLifecycle = (lifecycle?: InsightsLifecycle): InsightsRequestDetail => ({
    summary: summary(),
    events: [],
    issues: [],
    ...(lifecycle ? { lifecycle } : {}),
  });
  const full: InsightsLifecycle = { booted_us: 20_000, controller_us: 30_000, handled_us: 90_000 };

  it.each([
    {
      label: "full set",
      lifecycle: full,
      want: [
        ["boot", 0, 20],
        ["middleware", 20, 30],
        ["controller", 30, 90],
        ["terminate", 90, 100],
      ],
    },
    {
      label: "404 without a controller",
      lifecycle: { booted_us: 20_000, handled_us: 90_000 },
      want: [
        ["boot", 0, 20],
        ["middleware", 20, 90],
        ["terminate", 90, 100],
      ],
    },
    {
      label: "booted only",
      lifecycle: { booted_us: 20_000 },
      want: [
        ["boot", 0, 20],
        ["middleware", 20, 100],
      ],
    },
    {
      label: "controller only starts with startup",
      lifecycle: { controller_us: 30_000 },
      want: [
        ["startup", 0, 30],
        ["controller", 30, 100],
      ],
    },
    { label: "no lifecycle", lifecycle: undefined, want: [] },
    { label: "an empty lifecycle", lifecycle: {}, want: [] },
    {
      label: "a milestone past the end is clamped",
      lifecycle: { booted_us: 20_000, handled_us: 150_000 },
      want: [
        ["boot", 0, 20],
        ["middleware", 20, 100],
      ],
    },
  ])("lifecyclePhases: $label", ({ lifecycle, want }) => {
    const got = lifecyclePhases(withLifecycle(lifecycle), 100);
    expect(got.map((p) => [p.key, p.startMs, p.endMs])).toEqual(want);
    for (const p of got) expect(p.ms).toBeCloseTo(p.endMs - p.startMs, 6);
  });

  it.each([
    {
      label: "on a track as long as the request",
      total: 100,
      want: [
        [0, 0.2, "bg-muted-foreground/50"],
        [0.2, 0.3, "bg-sky-500/70"],
        [0.3, 0.9, "bg-brand"],
        [0.9, 1, "bg-muted-foreground/25"],
      ],
    },
    {
      label: "on a longer track",
      total: 200,
      want: [
        [0, 0.1, "bg-muted-foreground/50"],
        [0.1, 0.15, "bg-sky-500/70"],
        [0.15, 0.45, "bg-brand"],
        [0.45, 0.5, "bg-muted-foreground/25"],
      ],
    },
    {
      label: "clamped on a shorter track",
      total: 50,
      want: [
        [0, 0.4, "bg-muted-foreground/50"],
        [0.4, 0.6, "bg-sky-500/70"],
        [0.6, 1, "bg-brand"],
        [1, 1, "bg-muted-foreground/25"],
      ],
    },
  ])("phaseSegments: $label", ({ total, want }) => {
    const got = phaseSegments(lifecyclePhases(withLifecycle(full), 100), total);
    expect(got.map((g) => g.fill)).toEqual(want.map((w) => w[2]));
    got.forEach((g, i) => {
      expect(g.left).toBeCloseTo(Number(want[i]?.[0]), 6);
      expect(g.right).toBeCloseTo(Number(want[i]?.[1]), 6);
    });
  });
});

describe("phaseTimeline", () => {
  const detail = { ...detailFixture(), lifecycle: { booted_us: 24_000, controller_us: 32_000, handled_us: 290_000 } };
  const rows = groupTimeline(detail);
  const phases = lifecyclePhases(detail, 318);
  const shape = (items: ReturnType<typeof phaseTimeline>) =>
    items.map((i) => (i.type === "phase" ? `${i.phase.key}:${i.count}${i.collapsed ? "-" : ""}` : i.type));

  it.each([
    {
      label: "groups every row under its phase in time order",
      collapsed: [],
      showEmpty: true,
      want: ["boot:4", "event", "event", "event", "group", "middleware:3", "group", "controller:47", "group", "event", "event", "event", "terminate:0", "done"],
    },
    {
      label: "hides empty phases unless asked",
      collapsed: [],
      showEmpty: false,
      want: ["boot:4", "event", "event", "event", "group", "middleware:3", "group", "controller:47", "group", "event", "event", "event", "terminate:0", "done"],
    },
    {
      label: "a collapsed phase keeps its header and the response row",
      collapsed: ["boot", "terminate"],
      showEmpty: true,
      want: ["boot:4-", "middleware:3", "group", "controller:47", "group", "event", "event", "event", "terminate:0-", "done"],
    },
  ] as const)("$label", ({ collapsed, showEmpty, want }) => {
    expect(shape(phaseTimeline(rows, phases, new Set(collapsed), showEmpty))).toEqual(want);
  });

  it("returns the rows unchanged without phases", () => {
    expect(phaseTimeline(rows, [], new Set(), true)).toEqual(rows);
  });

  it("puts rows past the last phase into it", () => {
    const short = lifecyclePhases(detail, 250);
    const items = phaseTimeline(rows, short, new Set(), true);
    expect(shape(items).slice(-6)).toEqual(["controller:47", "group", "event", "event", "event", "done"]);
  });

  it("splits an N+1 group that crosses phases, keeping each query in its own phase", () => {
    const parts = phaseTimeline(rows, phases, new Set(), true).filter((i) => i.type === "group");
    expect(parts.map((g) => (g.type === "group" ? [g.children.length, g.offsetMs] : null))).toEqual([
      [1, 21],
      [3, 24.4],
      [44, 34.6],
    ]);
    expect(new Set(parts.map((g) => g.key)).size).toBe(3);
    expect(parts.reduce((n, g) => n + (g.type === "group" ? g.totalMs : 0), 0)).toBeCloseTo(48 * 3.4);
  });

  it("keeps an N+1 group whole when it sits in one phase", () => {
    const late = { ...detail, lifecycle: { booted_us: 2_000, controller_us: 4_000, handled_us: 290_000 } };
    const items = phaseTimeline(groupTimeline(late), lifecyclePhases(late, 318), new Set(), true);
    const groups = items.filter((i) => i.type === "group");
    expect(groups).toHaveLength(1);
    expect(groups[0]?.key).toBe(rows.find((r) => r.type === "group")?.key);
  });
});

describe("column sorting", () => {
  it.each([
    [{ key: "a", dir: "desc" }, "a", { key: "a", dir: "asc" }],
    [{ key: "a", dir: "asc" }, "a", { key: "a", dir: "desc" }],
    [{ key: "a", dir: "asc" }, "b", { key: "b", dir: "desc" }],
  ] as const)("nextSort(%o, %s) is %o", (current, key, expected) => {
    expect(nextSort<"a" | "b">(current, key)).toEqual(expected);
  });

  const rows = [
    { id: "x", n: 2 },
    { id: "y", n: 5 },
    { id: "z", n: 2 },
    { id: "w", n: 1 },
  ];
  const cols = { n: (r: { n: number }) => r.n };

  it.each([
    ["desc", ["y", "x", "z", "w"]],
    ["asc", ["w", "x", "z", "y"]],
  ] as const)("sortRows %s keeps ties in order", (dir, expected) => {
    expect(sortRows(rows, cols, { key: "n", dir }).map((r) => r.id)).toEqual(expected);
    expect(rows.map((r) => r.id)).toEqual(["x", "y", "z", "w"]);
  });

  it.each([
    [{ key: "a", dir: "desc" }, "a", "Alpha, sorted descending"],
    [{ key: "a", dir: "asc" }, "a", "Alpha, sorted ascending"],
    [{ key: "b", dir: "asc" }, "a", "Sort by alpha"],
  ] as const)("sortButtonLabel(%o, %s) is %s", (sort, key, expected) => {
    expect(sortButtonLabel<"a" | "b">(sort, key, "Alpha")).toBe(expected);
  });

  it("nextSort starts a new column at the given direction", () => {
    expect(nextSort<"a" | "b">({ key: "a", dir: "desc" }, "b", "asc")).toEqual({ key: "b", dir: "asc" });
  });

  it("sortRows compares strings by locale", () => {
    const named = [{ m: "PUT" }, { m: "GET" }, { m: "POST" }];
    expect(sortRows(named, { m: (r: { m: string }) => r.m }, { key: "m", dir: "asc" }).map((r) => r.m)).toEqual(["GET", "POST", "PUT"]);
  });

  const routes = overviewFixture().routes;
  const byRoute = (sort: ColumnSort<RouteSortKey>) => sortRows(routes, ROUTE_SORT, sort).map((r) => r.label);

  it.each([
    [{ key: "route", dir: "asc" }, ["/cart", "/checkout", "/dashboard", "/orders/{order}"]],
    [{ key: "route", dir: "desc" }, ["/orders/{order}", "/dashboard", "/checkout", "/cart"]],
    [{ key: "method", dir: "asc" }, ["/orders/{order}", "/dashboard", "/cart", "/checkout"]],
    [{ key: "requests", dir: "desc" }, ["/dashboard", "/orders/{order}", "/cart", "/checkout"]],
    [{ key: "latency", dir: "desc" }, ["/checkout", "/orders/{order}", "/dashboard", "/cart"]],
    [{ key: "queries", dir: "asc" }, ["/cart", "/checkout", "/dashboard", "/orders/{order}"]],
    [{ key: "share", dir: "desc" }, ["/orders/{order}", "/dashboard", "/checkout", "/cart"]],
  ] as const)("sorts routes by %o", (sort, expected) => {
    expect(byRoute(sort)).toEqual(expected);
  });
});
