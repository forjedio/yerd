import { emit } from "@tauri-apps/api/event";
import { computed, onMounted, onUnmounted, ref, shallowRef, watch, type ComputedRef, type Ref, type ShallowRef } from "vue";

import { useToast } from "@/composables/useToast";
import { t } from "@/i18n";
import {
  clearInsights,
  dismissInsightsIssue,
  getInsightsRequest,
  insightsOverview,
  insightsStatus,
  IpcError,
  listInsightsRequests,
  setInsightsEnabled,
  setInsightsThresholds,
} from "@/ipc/client";
import type {
  InsightsOverview,
  InsightsRange,
  InsightsRequestDetail,
  InsightsRequestSummary,
  InsightsSort,
  InsightsStatusResponse,
  InsightsThresholds,
} from "@/ipc/types";
import { isRange } from "@/lib/insights";

/** The `localStorage` key holding the selected site, shared with the Dumps window. */
export const INSIGHTS_SITE_KEY = "yerd.insights.site";

/** Broadcast to the app's other windows when the selected site changes. */
export const INSIGHTS_SITE_EVENT = "yerd:insights-site-changed";

const RANGE_KEY = "yerd.insights.range";
const PAUSED_KEY = "yerd.insights.paused";

/** How often the visible tab's data is polled. */
export const INSIGHTS_POLL_MS = 2000;

/** The page's tabs. */
export type InsightsTab = "overview" | "requests" | "issues" | "live";

/** The Overview's bottom panel tabs. */
export type RoutesTab = "routes" | "requests" | "queries";

/** The action in flight, so its control can disable itself. */
export type InsightsBusy = "enabled" | "clear" | "thresholds" | `dismiss:${string}` | null;

/** The request list's row cap. */
export const REQUEST_LIMIT = 200;

/** The site last picked in Insights, or null. */
export function storedInsightsSite(): string | null {
  try {
    return localStorage.getItem(INSIGHTS_SITE_KEY) || null;
  } catch {
    return null;
  }
}

/**
 * Make `name` the Insights site: persist it for the next page mount and
 * broadcast it so an open Dumps window follows.
 */
export function rememberInsightsSite(name: string): void {
  store(INSIGHTS_SITE_KEY, name);
  void emit(INSIGHTS_SITE_EVENT, name).catch(() => undefined);
}

function storedRange(): InsightsRange {
  try {
    const v = localStorage.getItem(RANGE_KEY);
    if (isRange(v)) return v;
  } catch {
    return "1h";
  }
  return "1h";
}

function storedPaused(): string[] {
  try {
    const v: unknown = JSON.parse(localStorage.getItem(PAUSED_KEY) ?? "[]");
    return Array.isArray(v) ? v.filter((n): n is string => typeof n === "string") : [];
  } catch {
    return [];
  }
}

function store(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    return;
  }
}

/** The Insights state and actions. */
export interface Insights {
  site: Ref<string | null>;
  range: Ref<InsightsRange>;
  tab: Ref<InsightsTab>;
  routesTab: Ref<RoutesTab>;
  /** Whether the open site's recording is paused. */
  paused: ComputedRef<boolean>;
  /** Lowercased names of the paused sites: not recording, but kept as tabs. */
  pausedSites: Ref<string[]>;
  /** For an open site that is neither recording nor paused: whether anything
   *  is stored for it in the last 24 hours. Null until known or when tracked;
   *  a failed lookup leaves it null and is retried on the next poll. */
  hasHistory: Ref<boolean | null>;
  status: ShallowRef<InsightsStatusResponse | null>;
  overview: ShallowRef<InsightsOverview | null>;
  requests: ShallowRef<InsightsRequestSummary[]>;
  /** Whether `requests` has been loaded for the current site, range and filter. */
  requestsLoaded: Ref<boolean>;
  slowest: ShallowRef<InsightsRequestSummary[]>;
  query: Ref<string>;
  sort: Ref<InsightsSort>;
  selectedId: Ref<string | null>;
  detail: ShallowRef<InsightsRequestDetail | null>;
  detailLoading: Ref<boolean>;
  detailError: Ref<string | null>;
  error: Ref<IpcError | null>;
  busy: Ref<InsightsBusy>;
  /** Whether the selected site is recording. */
  recording: () => boolean;
  setSite: (name: string) => void;
  select: (request: { id: string; ts_ms: number } | null) => Promise<void>;
  /** Start or stop recording `name`, the open site by default. Stopping clears its pause. */
  setEnabled: (next: boolean, name?: string) => Promise<void>;
  /** Pause the open site's recording, keeping its tab and data. */
  pause: () => Promise<void>;
  clear: () => Promise<void>;
  dismiss: (key: string, dismissed: boolean) => Promise<void>;
  /** Save the thresholds; resolves whether the daemon accepted them. */
  setThresholds: (t: InsightsThresholds) => Promise<boolean>;
  refresh: () => Promise<void>;
}

/**
 * The Insights page's state. Every 2s it polls the status plus whatever the
 * visible tab shows: the overview on Overview and Issues (and the slowest ten
 * when the Overview's Requests panel is open), the request list on Requests.
 * The Live feed tab polls nothing here (the dumps stream does its own). A
 * paused site has recording turned off in the daemon but is remembered here,
 * so it keeps its tab. Stopping clears that at once; anything else clears it
 * only once the status shows the site recording (after a resume, or from the
 * CLI), so a resume never passes through an untracked state that would drop
 * the tab for a moment. Pausing refreshes, which discards any
 * status read still in flight from before the pause. Polling stops while
 * the window is hidden. The site is persisted and broadcast so the Dumps window
 * follows it; changing it drops the selection, the held data and any detail
 * still loading. A refresh hands the poll to its own tick, so a superseded tick
 * never frees the in-flight slot or schedules a second loader.
 */
export function useInsights(): Insights {
  const toast = useToast();
  const site = ref<string | null>(storedInsightsSite());
  const range = ref<InsightsRange>(storedRange());
  const tab = ref<InsightsTab>("overview");
  const routesTab = ref<RoutesTab>("routes");
  const pausedSites = ref<string[]>(storedPaused());
  const hasHistory = ref<boolean | null>(null);
  let historyFor: string | null = null;
  const paused = computed(() => {
    const name = site.value?.toLowerCase();
    return !!name && pausedSites.value.includes(name) && !status.value?.sites.includes(name);
  });
  const status = shallowRef<InsightsStatusResponse | null>(null);
  const overview = shallowRef<InsightsOverview | null>(null);
  const requests = shallowRef<InsightsRequestSummary[]>([]);
  const requestsLoaded = ref(false);
  const slowest = shallowRef<InsightsRequestSummary[]>([]);
  const query = ref("");
  const sort = ref<InsightsSort>("recent");
  const selectedId = ref<string | null>(null);
  const detail = shallowRef<InsightsRequestDetail | null>(null);
  const detailLoading = ref(false);
  const detailError = ref<string | null>(null);
  const error = ref<IpcError | null>(null);
  const busy = ref<InsightsBusy>(null);

  let timer: ReturnType<typeof setTimeout> | null = null;
  let inFlight = false;
  let disposed = false;
  let generation = 0;
  let owner = 0;
  let selectToken = 0;

  function recording(): boolean {
    const name = site.value?.toLowerCase();
    return !!name && !!status.value?.sites.includes(name);
  }

  async function load(): Promise<void> {
    const name = site.value;
    const gen = generation;
    const [st, data] = await Promise.all([insightsStatus(), name ? loadTab(name) : Promise.resolve(null)]);
    const key = name?.toLowerCase();
    const untracked = !!key && !st.sites.includes(key) && !pausedSites.value.includes(key);
    const history = untracked && historyFor !== name && name ? await storedHistory(name) : null;
    if (gen !== generation) return;
    status.value = st;
    for (const n of pausedSites.value.filter((p) => st.sites.includes(p))) markPaused(n, false);
    if (!untracked) {
      hasHistory.value = null;
      historyFor = null;
    } else if (history !== null) {
      hasHistory.value = history;
      historyFor = name;
    }
    data?.();
  }

  async function storedHistory(name: string): Promise<boolean | null> {
    try {
      return (await insightsOverview(name, "24h")).kpis.requests > 0;
    } catch {
      return null;
    }
  }

  async function loadTab(name: string): Promise<(() => void) | null> {
    const r = range.value;
    if (tab.value === "overview" || tab.value === "issues") {
      const wantSlowest = tab.value === "overview" && routesTab.value === "requests";
      const [o, slow] = await Promise.all([
        insightsOverview(name, r),
        wantSlowest ? listInsightsRequests(name, r, "slowest", 10) : Promise.resolve(null),
      ]);
      return () => {
        overview.value = o;
        if (slow) slowest.value = slow;
      };
    }
    if (tab.value === "requests") {
      const list = await listInsightsRequests(name, r, sort.value, REQUEST_LIMIT, query.value);
      return () => {
        requests.value = list;
        requestsLoaded.value = true;
      };
    }
    return null;
  }

  async function tick(): Promise<void> {
    if (inFlight || disposed) return;
    if (document.visibilityState === "hidden") {
      schedule();
      return;
    }
    inFlight = true;
    const mine = ++owner;
    try {
      await load();
      if (mine === owner) error.value = null;
    } catch (e) {
      if (mine === owner) error.value = e instanceof IpcError ? e : new IpcError(String(e));
    } finally {
      if (mine === owner) {
        inFlight = false;
        schedule();
      }
    }
  }

  function schedule(): void {
    if (disposed) return;
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => void tick(), INSIGHTS_POLL_MS);
  }

  async function refresh(): Promise<void> {
    if (timer) clearTimeout(timer);
    generation += 1;
    owner += 1;
    inFlight = false;
    await tick();
  }

  function onVisible(): void {
    if (document.visibilityState === "visible") void refresh();
  }

  onMounted(() => {
    document.addEventListener("visibilitychange", onVisible);
    void tick();
  });

  onUnmounted(() => {
    disposed = true;
    if (timer) clearTimeout(timer);
    document.removeEventListener("visibilitychange", onVisible);
  });

  function resetData(): void {
    generation += 1;
    hasHistory.value = null;
    historyFor = null;
    selectToken += 1;
    detailLoading.value = false;
    overview.value = null;
    requests.value = [];
    requestsLoaded.value = false;
    slowest.value = [];
    selectedId.value = null;
    detail.value = null;
    detailError.value = null;
  }

  function setSite(name: string): void {
    if (name === site.value) return;
    site.value = name;
    rememberInsightsSite(name);
    resetData();
    void refresh();
  }

  watch(range, (r) => {
    store(RANGE_KEY, r);
    generation += 1;
    overview.value = null;
    requestsLoaded.value = false;
    void refresh();
  });

  watch([tab, routesTab], () => {
    generation += 1;
    void refresh();
  });

  watch([query, sort], () => {
    generation += 1;
    requestsLoaded.value = false;
    void refresh();
  });

  function markPaused(name: string, on: boolean): void {
    const key = name.toLowerCase();
    const rest = pausedSites.value.filter((n) => n !== key);
    pausedSites.value = on ? [...rest, key] : rest;
    store(PAUSED_KEY, JSON.stringify(pausedSites.value));
  }

  async function select(request: { id: string; ts_ms: number } | null): Promise<void> {
    const token = ++selectToken;
    detailError.value = null;
    if (!request || !site.value) {
      selectedId.value = null;
      detail.value = null;
      detailLoading.value = false;
      return;
    }
    selectedId.value = request.id;
    if (detail.value?.summary.id === request.id) return;
    detail.value = null;
    detailLoading.value = true;
    try {
      const d = await getInsightsRequest(site.value, request.id, request.ts_ms);
      if (token === selectToken) detail.value = d;
    } catch (e) {
      if (token === selectToken) detailError.value = e instanceof Error ? e.message : String(e);
    } finally {
      if (token === selectToken) detailLoading.value = false;
    }
  }

  async function run(slot: Exclude<InsightsBusy, null>, title: string, action: () => Promise<void>): Promise<void> {
    if (busy.value) return;
    busy.value = slot;
    try {
      await action();
    } catch (e) {
      toast.error(title, e instanceof Error ? e.message : String(e));
    } finally {
      busy.value = null;
    }
  }

  function setEnabled(next: boolean, name: string | null = site.value): Promise<void> {
    if (!name) return Promise.resolve();
    return run("enabled", next ? t("insights.errors.start") : t("insights.errors.stop"), async () => {
      await setInsightsEnabled(name, next);
      if (!next) markPaused(name, false);
      await refresh();
    });
  }

  function pause(): Promise<void> {
    const name = site.value;
    if (!name) return Promise.resolve();
    return run("enabled", t("insights.errors.pause"), async () => {
      await setInsightsEnabled(name, false);
      markPaused(name, true);
      await refresh();
    });
  }

  function clear(): Promise<void> {
    const name = site.value;
    if (!name) return Promise.resolve();
    return run("clear", t("insights.errors.clear"), async () => {
      await clearInsights(name);
      resetData();
      await refresh();
    });
  }

  function dismiss(key: string, dismissed: boolean): Promise<void> {
    const name = site.value;
    if (!name) return Promise.resolve();
    return run(`dismiss:${key}`, dismissed ? t("insights.errors.dismiss") : t("insights.errors.restore"), async () => {
      await dismissInsightsIssue(name, key, dismissed);
      const d = detail.value;
      if (site.value === name && d?.issues.some((i) => i.key === key)) {
        detail.value = { ...d, issues: d.issues.map((i) => (i.key === key ? { ...i, dismissed } : i)) };
      }
      await refresh();
    });
  }

  async function setThresholds(thresholds: InsightsThresholds): Promise<boolean> {
    let saved = false;
    await run("thresholds", t("insights.errors.thresholds"), async () => {
      await setInsightsThresholds(thresholds);
      saved = true;
      await refresh();
    });
    return saved;
  }

  return {
    site,
    range,
    tab,
    routesTab,
    paused,
    pausedSites,
    hasHistory,
    status,
    overview,
    requests,
    requestsLoaded,
    slowest,
    query,
    sort,
    selectedId,
    detail,
    detailLoading,
    detailError,
    error,
    busy,
    recording,
    setSite,
    select,
    setEnabled,
    pause,
    clear,
    dismiss,
    setThresholds,
    refresh,
  };
}
