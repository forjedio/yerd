import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h, nextTick } from "vue";

const invokeMock = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));
const emitMock = vi.fn(() => Promise.resolve());
vi.mock("@tauri-apps/api/event", () => ({
  emit: (...args: unknown[]) => emitMock(...(args as [])),
}));

import { INSIGHTS_POLL_MS, INSIGHTS_SITE_EVENT, INSIGHTS_SITE_KEY, type Insights, useInsights } from "./useInsights";
import type { InsightsOverview } from "@/ipc/types";

const OVERVIEW: InsightsOverview = {
  range: "1h",
  kpis: { requests: 1, per_minute: 0, static_skipped: 0, failed_pct: 0, s5xx: 0, s4xx: 0, queries_max: 0 },
  cold: 0,
  dropped_requests: 0,
  dropped_frames: 0,
  ext_seen: false,
  ext_available: true,
  series: [],
  breakdown: [],
  routes: [],
  queries: [],
  issues: [],
};

let recordingNow: string[] = ["blog"];

function stubIpc(): void {
  recordingNow = ["blog"];
  invokeMock.mockImplementation((cmd: string, args?: { site: string; enabled: boolean }) => {
    switch (cmd) {
      case "set_insights_enabled":
        if (args) recordingNow = args.enabled ? [...recordingNow, args.site] : recordingNow.filter((n) => n !== args.site);
        return Promise.resolve({ type: "ok" });
      case "insights_status":
        return Promise.resolve({
          type: "insights_status",
          sites: recordingNow,
          thresholds: { n_plus_one_min: 5, duplicate_min: 2, slow_query_ms: 100, large_read_rows: 1000, max_queries: 50 },
          capture_enabled: true,
          open_issues: 0,
        });
      case "insights_overview":
        return Promise.resolve({ type: "insights_overview", overview: OVERVIEW });
      case "list_insights_requests":
        return Promise.resolve({ type: "insights_requests", requests: [] });
      case "get_insights_request":
        return Promise.resolve({
          type: "insights_request",
          request: { summary: { id: "r1" }, events: [], issues: [] },
        });
      default:
        return Promise.resolve({ type: "ok" });
    }
  });
}

const mounted: VueWrapper[] = [];
const storage = new Map<string, string>();
vi.stubGlobal("localStorage", {
  getItem: (k: string) => storage.get(k) ?? null,
  setItem: (k: string, v: string) => void storage.set(k, v),
  removeItem: (k: string) => void storage.delete(k),
  clear: () => storage.clear(),
});

async function setup(): Promise<Insights> {
  let insights: Insights | null = null;
  const Host = defineComponent({
    setup() {
      insights = useInsights();
      return () => h("div");
    },
  });
  mounted.push(mount(Host));
  await flushPromises();
  if (!insights) throw new Error("insights not created");
  return insights;
}

function calls(cmd: string): unknown[][] {
  return invokeMock.mock.calls.filter((c) => c[0] === cmd);
}

async function advance(): Promise<void> {
  await vi.advanceTimersByTimeAsync(INSIGHTS_POLL_MS);
  await flushPromises();
}

beforeEach(() => {
  vi.useFakeTimers();
  invokeMock.mockReset();
  emitMock.mockClear();
  localStorage.clear();
  localStorage.setItem(INSIGHTS_SITE_KEY, "blog");
  stubIpc();
});

afterEach(() => {
  for (const w of mounted.splice(0)) w.unmount();
  vi.useRealTimers();
});

describe("useInsights", () => {
  it("restores the site and polls the overview on the Overview tab", async () => {
    const i = await setup();
    expect(i.site.value).toBe("blog");
    expect(i.recording()).toBe(true);
    expect(i.overview.value).toEqual(OVERVIEW);
    expect(calls("insights_overview")).toHaveLength(1);
    expect(calls("list_insights_requests")).toHaveLength(0);
    await advance();
    expect(calls("insights_overview")).toHaveLength(2);
  });

  it("polls the request list only on the Requests tab", async () => {
    const i = await setup();
    i.tab.value = "requests";
    await nextTick();
    await flushPromises();
    const before = calls("insights_overview").length;
    expect(calls("list_insights_requests")).toHaveLength(1);
    expect(calls("list_insights_requests")[0]?.[1]).toMatchObject({ site: "blog", sort: "recent" });
    await advance();
    expect(calls("list_insights_requests")).toHaveLength(2);
    expect(calls("insights_overview")).toHaveLength(before);
    expect(i.requestsLoaded.value).toBe(true);
  });

  it("fetches the slowest ten when the Overview's Requests panel is open", async () => {
    const i = await setup();
    i.routesTab.value = "requests";
    await nextTick();
    await flushPromises();
    expect(calls("list_insights_requests").slice(-1)[0]?.[1]).toMatchObject({ sort: "slowest", limit: 10 });
  });

  it("polls nothing but status on the Live feed tab", async () => {
    const i = await setup();
    i.tab.value = "live";
    await nextTick();
    await flushPromises();
    invokeMock.mockClear();
    await advance();
    expect(invokeMock.mock.calls.map((c) => c[0])).toEqual(["insights_status"]);
  });

  it("pauses recording but remembers the site, and resuming or stopping forgets it", async () => {
    const i = await setup();
    await i.pause();
    expect(calls("set_insights_enabled")[0]?.[1]).toEqual({ site: "blog", enabled: false });
    expect(i.paused.value).toBe(true);
    expect(i.pausedSites.value).toEqual(["blog"]);
    expect(localStorage.getItem("yerd.insights.paused")).toBe('["blog"]');
    await i.setEnabled(true);
    expect(i.paused.value).toBe(false);
    expect(i.pausedSites.value).toEqual([]);
    await i.pause();
    await i.setEnabled(false, "blog");
    expect(i.pausedSites.value).toEqual([]);
  });

  it("keeps a resumed site paused until the status shows it recording", async () => {
    const i = await setup();
    await i.pause();
    const stub = invokeMock.getMockImplementation();
    let releaseStatus: () => void = () => {};
    invokeMock.mockImplementation((cmd: string, args?: { site: string; enabled: boolean }) => {
      if (cmd !== "insights_status") return stub?.(cmd, args);
      return new Promise((resolve) => {
        releaseStatus = () => resolve(stub?.(cmd, args));
      });
    });
    const resuming = i.setEnabled(true);
    await flushPromises();
    expect(i.pausedSites.value).toEqual(["blog"]);
    releaseStatus();
    await resuming;
    expect(i.pausedSites.value).toEqual([]);
    expect(i.recording()).toBe(true);
  });

  it("keeps polling while the open site is paused", async () => {
    const i = await setup();
    await i.pause();
    invokeMock.mockClear();
    await advance();
    expect(calls("insights_overview")).toHaveLength(1);
  });

  it("restores paused sites and forgets one that records again", async () => {
    localStorage.setItem("yerd.insights.paused", '["blog","shop",7]');
    const i = await setup();
    expect(i.pausedSites.value).toEqual(["shop"]);
    expect(i.paused.value).toBe(false);
    expect(localStorage.getItem("yerd.insights.paused")).toBe('["shop"]');
  });

  it("keeps a pause when a status read from before the pause still shows the site recording", async () => {
    const i = await setup();
    const base = invokeMock.getMockImplementation();
    const gate: { release?: () => void } = {};
    invokeMock.mockImplementation((cmd: string, args: unknown) =>
      cmd === "insights_status" && !gate.release
        ? new Promise((resolve) => {
            const stale = base?.(cmd, args);
            gate.release = () => resolve(stale);
          })
        : base?.(cmd, args),
    );
    const poll = i.refresh();
    await flushPromises();
    await i.pause();
    gate.release?.();
    await poll;
    await flushPromises();
    expect(i.pausedSites.value).toEqual(["blog"]);
  });

  it("a site change resets the selection, persists and emits", async () => {
    const i = await setup();
    await i.select({ id: "r1", ts_ms: 5 });
    expect(i.detail.value?.summary.id).toBe("r1");
    expect(calls("get_insights_request")[0]?.[1]).toEqual({ site: "blog", requestId: "r1", tsMs: 5 });
    i.setSite("shop");
    expect(i.selectedId.value).toBeNull();
    expect(i.detail.value).toBeNull();
    expect(i.overview.value).toBeNull();
    expect(localStorage.getItem(INSIGHTS_SITE_KEY)).toBe("shop");
    expect(emitMock).toHaveBeenCalledWith(INSIGHTS_SITE_EVENT, "shop");
    await flushPromises();
    expect(calls("insights_overview").map((c) => c[1])).toContainEqual({ site: "shop", range: "1h" });
    expect(i.recording()).toBe(false);
  });

  it("still applies the status when the history lookup fails, and retries it", async () => {
    const base = invokeMock.getMockImplementation();
    let failing = true;
    invokeMock.mockImplementation((cmd: string, args?: { range?: string }) =>
      cmd === "insights_overview" && args?.range === "24h" && failing ? Promise.reject(new Error("boom")) : base?.(cmd, args),
    );
    const i = await setup();
    i.setSite("shop");
    await flushPromises();
    expect(i.status.value?.sites).toEqual(["blog"]);
    expect(i.overview.value).toEqual(OVERVIEW);
    expect(i.hasHistory.value).toBeNull();
    expect(i.error.value).toBeNull();
    failing = false;
    await advance();
    expect(i.hasHistory.value).toBe(true);
  });

  it("checks once whether an untracked site has anything stored, on any tab", async () => {
    const i = await setup();
    expect(i.hasHistory.value).toBeNull();
    i.tab.value = "live";
    i.setSite("shop");
    await flushPromises();
    expect(calls("insights_overview").map((c) => c[1])).toContainEqual({ site: "shop", range: "24h" });
    expect(i.hasHistory.value).toBe(OVERVIEW.kpis.requests > 0);
    const before = calls("insights_overview").length;
    await advance();
    expect(calls("insights_overview")).toHaveLength(before);
    await i.setEnabled(true);
    expect(i.hasHistory.value).toBeNull();
  });

  it("actions call the client for the selected site", async () => {
    const i = await setup();
    await i.setEnabled(false);
    await i.dismiss("00000000000000ff", true);
    await i.clear();
    expect(calls("set_insights_enabled")[0]?.[1]).toEqual({ site: "blog", enabled: false });
    expect(calls("dismiss_insights_issue")[0]?.[1]).toEqual({ site: "blog", key: "00000000000000ff", dismissed: true });
    expect(calls("clear_insights")[0]?.[1]).toEqual({ site: "blog" });
  });

  it("flags a dismissed or restored issue on the loaded request detail", async () => {
    const base = invokeMock.getMockImplementation();
    invokeMock.mockImplementation((cmd: string, args: unknown) =>
      cmd === "get_insights_request"
        ? Promise.resolve({
            type: "insights_request",
            request: { summary: { id: "r1" }, events: [], issues: [{ key: "00000000000000aa" }, { key: "00000000000000bb", dismissed: true }] },
          })
        : base?.(cmd, args),
    );
    const i = await setup();
    await i.select({ id: "r1", ts_ms: 5 });
    await i.dismiss("00000000000000aa", true);
    await i.dismiss("00000000000000bb", false);
    expect(i.detail.value?.issues.map((x) => [x.key, !!x.dismissed])).toEqual([
      ["00000000000000aa", true],
      ["00000000000000bb", false],
    ]);
    await i.dismiss("00000000000000cc", true);
    expect(i.detail.value?.issues).toHaveLength(2);
  });

  it("clearing the selection while a detail loads drops the loading flag", async () => {
    const i = await setup();
    const base = invokeMock.getMockImplementation();
    invokeMock.mockImplementation((cmd: string, args: unknown) =>
      cmd === "get_insights_request" ? new Promise(() => undefined) : base?.(cmd, args),
    );
    void i.select({ id: "r1", ts_ms: 5 });
    expect(i.detailLoading.value).toBe(true);
    await i.select(null);
    expect(i.detailLoading.value).toBe(false);
    expect(i.selectedId.value).toBeNull();
  });

  it("a detail that lands after a site change is dropped", async () => {
    const i = await setup();
    const base = invokeMock.getMockImplementation();
    let land: (v: unknown) => void = () => undefined;
    invokeMock.mockImplementation((cmd: string, args: unknown) =>
      cmd === "get_insights_request"
        ? new Promise((resolve) => {
            land = resolve;
          })
        : base?.(cmd, args),
    );
    const pending = i.select({ id: "r1", ts_ms: 5 });
    i.setSite("shop");
    expect(i.detailLoading.value).toBe(false);
    land({ type: "insights_request", request: { summary: { id: "r1" }, events: [], issues: [] } });
    await pending;
    await flushPromises();
    expect(i.detail.value).toBeNull();
    expect(i.detailLoading.value).toBe(false);
  });

  it("a superseded tick does not start a second loader", async () => {
    const i = await setup();
    const base = invokeMock.getMockImplementation();
    const held: ((v: unknown) => void)[] = [];
    invokeMock.mockImplementation((cmd: string, args: unknown) =>
      cmd === "insights_overview" ? new Promise((resolve) => held.push(resolve)) : base?.(cmd, args),
    );
    await vi.advanceTimersByTimeAsync(INSIGHTS_POLL_MS);
    expect(held).toHaveLength(1);
    void i.refresh();
    await flushPromises();
    expect(held).toHaveLength(2);
    held[0]?.({ type: "insights_overview", overview: OVERVIEW });
    await flushPromises();
    await advance();
    expect(held).toHaveLength(2);
    held[1]?.({ type: "insights_overview", overview: OVERVIEW });
    await flushPromises();
    await advance();
    expect(held).toHaveLength(3);
  });
});
